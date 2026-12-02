---
title: "Find why TRAINTNL 243's train and track sit about 10 px off the capture's"
started: 2026-12-02
issue: 1547
outcome: "The offset is the camera: our look-at lerp against PLAYONE's per-word angle lerp in a fast turn (up to 2.13 degrees); an approximating switch fixes TRAINTNL and BALLOON 232 to 254 but fails the per-frame guard on TRAINTNL 221; fix in #1556."
---

# Find why TRAINTNL 243's train and track sit about 10 px off the capture's

The train and track offset on TRAINTNL 232 to 254 (and BALLOON 232 to 254) is the camera's slice interpolation, not the train's placement: [journal](journal.md), finding in `research/parity/framing-and-actors.md` § 5.
#1553's 12-bit angle words are too small to explain it (0.37 px at most).
Handoff: #1556 makes the per-word camera from the raw slot words and sweeps it; the approximating switch is [`switches/DBG_CAM_PERWORD.diff`](switches/DBG_CAM_PERWORD.diff) and its figures [`sweeps/camera-per-word.toml`](sweeps/camera-per-word.toml).
