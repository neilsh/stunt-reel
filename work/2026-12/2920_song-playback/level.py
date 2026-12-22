"""The music level against the effects, from a game recording of FARMWAR.FLM and from ours.

Usage: level.py --recording REC.wav --film-start S --music SONG.wav --archive FARMWAR.ALL [--gain G]

REC.wav is DOSBox-X's mixed output (game audio: keep it out of the repository), S the second of
it at which film time 0 falls. SONG.wav is `stuntreel music-wav --song 0xC004 --volume 81`.
Prints the RMS, mean removed, of the song alone and of the looped effect 0xC306 alone in both,
their ratios, and the gain for our rendered song that makes our ratio the recording's.
"""

from __future__ import annotations

import argparse
import array
import math
from pathlib import Path

from stunt_reel.all_archive import archive_chunks

#: Film seconds: the effect alone, and the song alone (the song's cue is at 6.8 s).
EFFECT = (2.8, 6.7)
MUSIC = (6.9, 9.8)
SONG_CUE_S = 6.8
#: The effect is cued at ticks 132 and 134, so its loop runs from the second.
EFFECT_CUE_S = 2.68
#: The web player's sample rate (`stunt_core::sound::SAMPLE_RATE_HZ`).
SAMPLE_HZ = 13_889


def rms(values: list[float]) -> float:
    mean = sum(values) / len(values)
    return math.sqrt(sum((v - mean) ** 2 for v in values) / len(values))


def read_wav(path: Path) -> tuple[int, list[float]]:
    """The first channel as -1..1; the data chunk runs to the file's end, since DOSBox-X
    leaves the header's lengths unwritten when stopped."""
    raw = path.read_bytes()
    channels = int.from_bytes(raw[22:24], "little")
    rate = int.from_bytes(raw[24:28], "little")
    at = 12  # past `RIFF <length> WAVE`; another chunk's bytes may hold `data`
    while raw[at : at + 4] != b"data":
        if at + 8 > len(raw):
            raise ValueError(f"{path}: no data chunk")
        size = int.from_bytes(raw[at + 4 : at + 8], "little")
        at += 8 + size + size % 2
    body = raw[at + 8 :]
    samples = array.array("h", body[: len(body) - len(body) % (2 * channels)])
    return rate, [s / 32768 for s in samples[::channels]]


def window(rate: int, samples: list[float], start: float, end: float) -> list[float]:
    return samples[round(start * rate) : round(end * rate)]


def decibels(value: float) -> float:
    return 20 * math.log10(value)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--recording", type=Path, required=True)
    parser.add_argument("--film-start", type=float, required=True)
    parser.add_argument("--music", type=Path, required=True)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--gain", type=float, help="our music gain; default: the one that matches")
    args = parser.parse_args()

    rate, recording = read_wav(args.recording)
    original = {
        name: rms(window(rate, recording, a + args.film_start, b + args.film_start))
        for name, (a, b) in (("music", MUSIC), ("effect", EFFECT))
    }

    rate, song = read_wav(args.music)
    music = rms(window(rate, song, MUSIC[0] - SONG_CUE_S, MUSIC[1] - SONG_CUE_S))
    chunk = dict(archive_chunks(args.archive.read_bytes()))[0xC306]
    if chunk[0] != 0:
        raise SystemExit("0xC306 is not raw PCM")
    loop = [(b - 128) / 128 for b in chunk[1:]]
    # Gain 1.0: both cues carry the loudest volume step.
    first, last = (round((t - EFFECT_CUE_S) * SAMPLE_HZ) for t in EFFECT)
    effect = rms([loop[i % len(loop)] for i in range(first, last)])

    wanted = original["music"] / original["effect"]
    gain = args.gain if args.gain is not None else wanted * effect / music
    ours = {"music": music * gain, "effect": effect}
    for label, levels in (("recording", original), ("ours", ours)):
        ratio = levels["music"] / levels["effect"]
        print(
            f"{label}: music {levels['music']:.5f} ({decibels(levels['music']):.2f} dBFS), "
            f"effect {levels['effect']:.5f} ({decibels(levels['effect']):.2f} dBFS), "
            f"ratio {ratio:.4f} ({decibels(ratio):+.2f} dB)"
        )
    print(f"our rendered song RMS before gain {music:.5f}, peak {max(map(abs, song)):.4f}")
    print(f"gain {gain:.4f}; matching gain {wanted * effect / music:.4f}")
    print(f"ratio error {decibels(ours['music'] / ours['effect'] / wanted):+.2f} dB")


if __name__ == "__main__":
    main()
