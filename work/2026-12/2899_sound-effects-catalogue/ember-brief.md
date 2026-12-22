# Task: waveform feature extractor for 313 short game sound samples

Write ONE Python script `/home/user/stunt-reel/build/scratch/snd/features.py` and run it. Do not touch anything else in the repository (do not run git, do not edit tracked files).

Input: `/home/user/stunt-reel/build/scratch/snd/wav/*.wav`: 313 files named `<chunk id hex>.wav` (e.g. `C302.wav`), 8-bit unsigned mono PCM, 13,889 Hz, 0.1 to 3 seconds. Read them with the stdlib `wave` module and numpy (numpy is available through `mise exec -- uv run python`; scipy is NOT installed; use only stdlib + numpy). Convert to float with `x = (data.astype(float) - 128) / 128`, then remove the mean (`x -= x.mean()`) for every feature except `peak` and `dc`.

Output: `/home/user/stunt-reel/build/scratch/snd/features.csv`, one row per file sorted by id, columns exactly:

id, seconds, peak, dc, rms_db, crest, zcr_hz, centroid_hz, rolloff85_hz, flatness, band_lt300, band_300_1k, band_1k_3k, band_gt3k, attack_ms, t_peak_frac, decay_half_ms, env_early, env_mid, env_late, pitch_hz, pitch_strength, am_hz, am_depth, onsets, onset_period_ms, loop_jump, loop_xcorr

Definitions (all numbers rounded to 3 significant figures; empty string when undefined):
- seconds: len/13889. peak: max|x_raw|. dc: mean of the raw (x_raw = (data-128)/128). rms_db: 20*log10(rms(x)). crest: peak(x)/rms(x).
- zcr_hz: zero crossings per second of x.
- Spectrum: Hann-window the whole sample (zero-pad to next power of two), rfft power spectrum P. centroid_hz = sum(f*P)/sum(P). rolloff85_hz = frequency below which 85% of power lies. flatness = geometric mean / arithmetic mean of P over bins 1..N/2 (add 1e-12). band_*: fraction of total power in 0-300, 300-1000, 1000-3000, >3000 Hz.
- Envelope: e = |x| smoothed with a 10 ms moving average. attack_ms = time for e to first reach 90% of its max. t_peak_frac = argmax(e)/len(e). decay_half_ms = time from the envelope max until e first drops below half its max (empty if never). env_early/mid/late = mean of e over the first/middle/last third divided by the max of e.
- pitch_hz, pitch_strength: autocorrelation (via FFT) of the middle half of the sample; the largest normalized peak for lags between 1/1000 s and 1/60 s; pitch_hz = 1/lag, pitch_strength = the normalized value (0..1).
- am_hz, am_depth: take e (10 ms smoothed), remove its mean, FFT it; the largest peak between 2 and 40 Hz gives am_hz; am_depth = that peak's amplitude divided by the mean of e (empty if the sample is under 0.3 s).
- onsets, onset_period_ms: smooth |x| with a 5 ms moving average, count rising crossings through 50% of its max that are at least 40 ms apart (a rising crossing is where it goes from below to above); onset_period_ms = median spacing between those onsets (empty when fewer than 3 onsets).
- loop_jump: |x_raw[0] - x_raw[-1]|. loop_xcorr: Pearson correlation between the first 50 ms and the last 50 ms of x (empty when the sample is under 0.2 s).

After writing the CSV print: the row count, and for the 10 longest files the id and seconds. Keep the script simple and readable; it is a throwaway analysis tool. Report problems rather than guessing.
