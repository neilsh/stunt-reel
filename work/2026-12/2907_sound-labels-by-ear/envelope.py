"""RMS envelope of effects in 25 ms windows, from their WAV previews.

Usage: envelope.py WAV_DIR [ID ...], for example C412; the three explosions without an ID.
"""

import sys
import wave
from pathlib import Path

for cid in sys.argv[2:] or ("C409", "C43F", "C441"):
    with wave.open(str(Path(sys.argv[1]) / f"{cid}.wav")) as clip:
        rate, data = clip.getframerate(), clip.readframes(clip.getnframes())
    step = int(rate * 0.025)
    envelope = []
    for start in range(0, len(data), step):
        part = data[start : start + step]
        rms = (sum((v - 128) ** 2 for v in part) / len(part)) ** 0.5
        envelope.append(f"{start / rate:.2f}:{rms:.0f}")
    print(cid, len(data), "samples", rate, "Hz")
    print(" ".join(envelope))
