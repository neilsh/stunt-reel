"""Waveform feature extractor for the short game sound samples."""
import csv
import math
import wave
from pathlib import Path

import numpy as np

BASE = Path(__file__).parent
WAV_DIR = BASE / "wav"
OUT = BASE / "features.csv"

COLUMNS = [
    "id", "seconds", "peak", "dc", "rms_db", "crest", "zcr_hz",
    "centroid_hz", "rolloff85_hz", "flatness", "band_lt300", "band_300_1k",
    "band_1k_3k", "band_gt3k", "attack_ms", "t_peak_frac", "decay_half_ms",
    "env_early", "env_mid", "env_late", "pitch_hz", "pitch_strength",
    "am_hz", "am_depth", "onsets", "onset_period_ms", "loop_jump", "loop_xcorr",
]


def fmt(v):
    if v is None or (isinstance(v, float) and not math.isfinite(v)):
        return ""
    return f"{v:.3g}"


def moving_avg(a, sr, ms):
    w = max(1, int(round(sr * ms / 1000.0)))
    if w == 1:
        return a.copy()
    return np.convolve(a, np.ones(w) / w, mode="same")


def pearson(a, b):
    a = a - a.mean()
    b = b - b.mean()
    d = math.sqrt((a @ a) * (b @ b))
    if d == 0:
        return None
    return float((a @ b) / d)


def features_for(path):
    with wave.open(str(path), "rb") as wf:
        sr = wf.getframerate()
        nch = wf.getnchannels()
        width = wf.getsampwidth()
        raw = wf.readframes(wf.getnframes())
    if nch != 1 or width != 1:
        raise ValueError(f"{path.name}: expected mono 8-bit, got ch={nch} width={width}")

    data = np.frombuffer(raw, dtype=np.uint8)
    n = len(data)
    x_raw = (data.astype(float) - 128) / 128
    x = x_raw.copy()
    x -= x.mean()
    seconds = n / sr

    peak = float(np.max(np.abs(x_raw))) if n else 0.0
    dc = float(x_raw.mean()) if n else 0.0
    rms = float(np.sqrt(np.mean(x ** 2))) if n else 0.0
    rms_db = 20 * math.log10(rms) if rms > 0 else None
    crest = float(np.max(np.abs(x)) / rms) if rms > 0 else None
    zcr_hz = float(np.count_nonzero(np.diff(np.signbit(x))) / seconds) if seconds > 0 else None

    # Spectrum: Hann window over the whole sample, zero-padded to next pow2.
    nfft = 1 << int(math.ceil(math.log2(max(n, 1)))) if n > 1 else 1
    spec = np.fft.rfft(x * np.hanning(n), n=nfft) if n else np.array([])
    power = (spec.real ** 2 + spec.imag ** 2)
    freqs = np.fft.rfftfreq(nfft, d=1.0 / sr)
    total = power.sum()
    if total > 0:
        centroid = float((freqs * power).sum() / total)
        cum = np.cumsum(power) / total
        rolloff = float(freqs[int(np.argmax(cum >= 0.85))])
        seg = power[1:] + 1e-12  # bins 1..N/2
        flatness = float(np.exp(np.mean(np.log(seg))) / np.mean(seg))
        bands = [
            float(power[freqs < 300].sum() / total),
            float(power[(freqs >= 300) & (freqs < 1000)].sum() / total),
            float(power[(freqs >= 1000) & (freqs < 3000)].sum() / total),
            float(power[freqs >= 3000].sum() / total),
        ]
    else:
        centroid = rolloff = flatness = None
        bands = [None, None, None, None]

    # Envelope.
    e = moving_avg(np.abs(x), sr, 10)
    emax = float(e.max()) if n else 0.0
    if emax > 0:
        idx_max = int(np.argmax(e))
        attack_ms = int(np.argmax(e >= 0.9 * emax)) / sr * 1000
        t_peak_frac = idx_max / len(e)
        below = np.where(e[idx_max:] < 0.5 * emax)[0]
        decay_half_ms = float(below[0] / sr * 1000) if len(below) else None
        third = len(e) // 3
        envs = [
            float(e[:third].mean() / emax) if third else None,
            float(e[third:2 * third].mean() / emax) if third else None,
            float(e[2 * third:].mean() / emax) if third else None,
        ]
    else:
        attack_ms = t_peak_frac = decay_half_ms = None
        envs = [None, None, None]

    # Pitch: FFT autocorrelation of the middle half.
    pitch_hz = pitch_strength = None
    if n >= 4:
        mid = x[n // 4: n - n // 4]
        if len(mid) > 2:
            m = len(mid)
            size = 1 << int(math.ceil(math.log2(2 * m)))
            f = np.fft.rfft(mid, n=size)
            ac = np.fft.irfft(f * np.conj(f), n=size)[:m]
            if ac[0] > 0:
                acn = ac / ac[0]
                lo = max(1, int(math.ceil(sr / 1000.0)))
                hi = min(m - 1, int(math.floor(sr / 60.0)))
                if hi >= lo:
                    lag = lo + int(np.argmax(acn[lo:hi + 1]))
                    pitch_hz = sr / lag
                    pitch_strength = float(min(1.0, max(0.0, acn[lag])))

    # AM: largest FFT peak of the envelope between 2 and 40 Hz.
    am_hz = am_depth = None
    if seconds >= 0.3 and emax > 0 and e.mean() > 0:
        e0 = e - e.mean()
        espec = np.abs(np.fft.rfft(e0))
        efreq = np.fft.rfftfreq(len(e0), d=1.0 / sr)
        mask = (efreq >= 2) & (efreq <= 40)
        if np.any(mask):
            idxs = np.where(mask)[0]
            k = idxs[int(np.argmax(espec[mask]))]
            am_hz = float(efreq[k])
            am_depth = float((2.0 * espec[k] / len(e0)) / e.mean())

    # Onsets: rising crossings of 50% of smoothed |x| max, >=40 ms apart.
    s = moving_avg(np.abs(x), sr, 5)
    onsets = 0
    onset_idx = []
    if len(s) and s.max() > 0:
        thr = 0.5 * s.max()
        min_gap = int(round(0.04 * sr))
        last = -10 ** 9
        for i in range(1, len(s)):
            if s[i - 1] < thr <= s[i] and i - last >= min_gap:
                onset_idx.append(i)
                last = i
        onsets = len(onset_idx)
    onset_period_ms = None
    if onsets >= 3:
        onset_period_ms = float(np.median(np.diff(onset_idx)) / sr * 1000)

    loop_jump = float(abs(x_raw[0] - x_raw[-1])) if n else None
    loop_xcorr = None
    if seconds >= 0.2:
        k = int(round(0.05 * sr))
        loop_xcorr = pearson(x[:k], x[-k:])

    row = {
        "id": path.stem,
        "seconds": fmt(seconds),
        "peak": fmt(peak),
        "dc": fmt(dc),
        "rms_db": fmt(rms_db),
        "crest": fmt(crest),
        "zcr_hz": fmt(zcr_hz),
        "centroid_hz": fmt(centroid),
        "rolloff85_hz": fmt(rolloff),
        "flatness": fmt(flatness),
        "band_lt300": fmt(bands[0]),
        "band_300_1k": fmt(bands[1]),
        "band_1k_3k": fmt(bands[2]),
        "band_gt3k": fmt(bands[3]),
        "attack_ms": fmt(attack_ms),
        "t_peak_frac": fmt(t_peak_frac),
        "decay_half_ms": fmt(decay_half_ms),
        "env_early": fmt(envs[0]),
        "env_mid": fmt(envs[1]),
        "env_late": fmt(envs[2]),
        "pitch_hz": fmt(pitch_hz),
        "pitch_strength": fmt(pitch_strength),
        "am_hz": fmt(am_hz),
        "am_depth": fmt(am_depth),
        "onsets": fmt(float(onsets)),
        "onset_period_ms": fmt(onset_period_ms),
        "loop_jump": fmt(loop_jump),
        "loop_xcorr": fmt(loop_xcorr),
    }
    return row, seconds


def main():
    paths = sorted(WAV_DIR.glob("*.wav"), key=lambda p: p.stem)
    rows = []
    lengths = []
    for p in paths:
        row, seconds = features_for(p)
        rows.append(row)
        lengths.append((row["id"], seconds))

    with open(OUT, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=COLUMNS)
        w.writeheader()
        w.writerows(rows)

    print(f"rows: {len(rows)}")
    print("10 longest:")
    for fid, sec in sorted(lengths, key=lambda t: t[1], reverse=True)[:10]:
        print(f"{fid} {sec:.3g}")


if __name__ == "__main__":
    main()
