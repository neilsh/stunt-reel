---
title: "Build view and actor rotations from PLAYONE's 12-bit angle lookup"
started: 2026-12-02
issue: 1553
outcome: "Adopted: view and actor rotations build from the angle words with their low 4 bits cleared, at each slice keyframe (every film up, seven-film mean SSIM 0.9314 to 0.9449). Of the 103 frames that fall, 93 are the mask applied to keyframes instead of to the per-word blend; #1556 moves it there (switch: mean 0.9514); 10 small falls (at most 0.019 under that switch) remain open."
---

# Build view and actor rotations from PLAYONE's 12-bit angle lookup
