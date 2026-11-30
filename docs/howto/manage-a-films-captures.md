# Manage a film's captures

A film has one capture of each kind, and the commands below replace, derive from or segment it; a film's `.ALL` is [made separately](make-a-films-archive.md).

A successful `capture-video` replaces the old one by swap.
A successful `capture-ref` also replaces the stored frame capture by swap, unless that capture hashes to the film's `references.toml` pin: the default run then exits 2 before launching and names `--out <data root>/bench/<film>/recapture`, and `--replace` overrides it.
A stored capture that matches no pin is replaced by swap as before.
`--out` writes anywhere else, replaces nothing and refuses a directory that already holds a capture or other files (the rasters and palettes of a run that died before `meta.json` are cleared first).
`mise run video-derive` writes a video capture's `derived.json` beside its `meta.json` (local only, never archived, so a rule change repins nothing), checks the video against the film's pinned frame capture, compares two recordings, tests ADR 0057's pairing rule on a recording's run-end frames, tests whether the stream's per-frame composed flag predicts a whole AVI frame ([`video-capture.md`](../../research/playone-exe/video-capture.md)), and derives a pinned capture's previous-frame slot words from the video log into a copy (`prev-words --out`) or into the capture store in its place (`prev-words --replace`); it needs `ffmpeg`; `reference-check --stream`, `pairing --stream` and `whole` read a recording's `stream.mkv`, `pairing --drop-held` pairs the AVI on the run ends the stream's `stream.json` does not hold, and `replay` compares the `stream.json` hashes of two recordings that both have one.
`mise run stream-encode -- <dir>` turns a `capture-video --stream` directory's `stream.log` into a lossless `stream.mkv` and `stream.json` after a bit-exact round trip; it needs `ffmpeg`.
`capture-video --stream --out <dir> --stream-segment N` (N frames, at least 100) replays a film too long for one script in segments, one emulator run each, and merges their pictures into the same `stream.log`.
