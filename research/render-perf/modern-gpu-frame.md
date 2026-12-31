---
summary: "Modern-look frame timing on the Radeon 610M and RTX 4070, with separate Chrome WebGPU render-pass timings and CPU queue-pacing controls."
sidebar_label: "Modern-look GPU frame"
---

# Render Perf: GPU Time of a Modern-Look Frame

## Method

`[Bounded Observation]` These measurements cover one Windows laptop at player build `4889c48ba`.
Chrome renders the films with the open models at 1280×960 and seeks while paused.
Each timing run warms the scene with the same 100 ticks it then measures.
The two adapters are the Radeon 610M (`0x164e`) and RTX 4070 Laptop GPU (`0x2860`).

The GPU runs use a WebGPU timestamp at the beginning and end of every render pass and wait for submission to complete each frame.
The span runs from the earliest to the latest timestamp.
The union counts overlapping pass intervals once.
The difference captures time between render-pass timestamps, including any work Chrome executes in that interval and gaps between submissions.
The span excludes work before the first timestamp and after the last one.

The CPU runs measure the page callback and elapsed time without timestamp queries.
The callback includes WebGPU calls that can block behind earlier work.
The control with `--serial` waits after each frame, while the unthrottled run waits at the end of each sample pass.
Chrome trace thread time is elapsed time in tasks, including waits.
These measures can overlap.

_Source: [POLICE WebGPU smoke and controls](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-police-webgpu-smoke-and-controls)._

## POLICE smoke and pacing controls

`[Bounded Observation]` The initial Standard smoke used ticks `0:500:5`.
Each adapter reported 100 frames with hardware timestamps and zero uncaptured WebGPU errors.

In separate untimestamped runs the Radeon callback averaged 28.82 ms unthrottled and 5.00 ms with serialization.
Its `writeBuffer` calls averaged 16.00 ms unthrottled and 1.01 ms with serialization.
The RTX callback averaged 4.37 ms unthrottled and 4.83 ms with serialization.
The matching elapsed times were 39.70 and 45.35 ms on the Radeon and 5.32 and 11.54 ms on the RTX.

_Source: [POLICE WebGPU smoke and controls](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-police-webgpu-smoke-and-controls)._

## GPU pass grid

`[Bounded Observation]` The two rounds cover POLICE, LOCATION at 1300 and 2350, BALLOON and SZ3 at Standard and High with film sun and dusk.
Each cell gives round one / round two means in ms/frame.
A dash marks a pass absent from that round.
Sun-map cascades share one label and are summed.
The lamp scene copy falls between timestamps and has no separate measurement.
The final composite is `fs_finish`, labeled `stunt_post_pass`.

### Radeon 610M

**Frame and scene**

| Workload | Wall | Callback | GPU span | Union | Gap | Main | Sun maps |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| POLICE, Standard, film sun | 44.089 / 45.162 | 4.119 / 4.432 | 34.436 / 35.159 | 34.039 / 34.708 | 0.397 / 0.451 | 28.810 / 29.372 | — / — |
| POLICE, Standard, dusk | 50.179 / 50.869 | 4.099 / 3.627 | 40.908 / 42.023 | 40.110 / 41.157 | 0.798 / 0.866 | 34.490 / 35.254 | — / — |
| POLICE, High, film sun | 48.685 / 49.889 | 3.684 / 3.804 | 39.602 / 38.469 | 38.491 / 37.157 | 1.111 / 1.312 | 36.461 / 35.184 | 0.207 / 0.188 |
| POLICE, High, dusk | 57.597 / 59.449 | 4.620 / 3.982 | 45.347 / 45.363 | 43.821 / 43.804 | 1.525 / 1.560 | 41.048 / 40.960 | 0.287 / 0.403 |
| POLICE, High + AO, film sun | 120.536 / 138.238 | 4.604 / 4.684 | 99.631 / 110.297 | 90.006 / 95.073 | 9.625 / 15.224 | 82.991 / 86.619 | 0.178 / 0.213 |
| POLICE, High + AO, dusk | 122.005 / 121.939 | 4.104 / 4.113 | 106.421 / 107.764 | 92.928 / 98.206 | 13.492 / 9.557 | 81.964 / 86.553 | 0.437 / 1.303 |
| LOCATION 1300, Standard, film sun | 78.145 / 70.782 | 7.162 / 6.300 | 63.629 / 58.038 | 63.363 / 57.781 | 0.267 / 0.258 | 61.287 / 55.786 | — / — |
| LOCATION 1300, Standard, dusk | 91.895 / 90.770 | 6.362 / 7.338 | 77.863 / 71.235 | 77.268 / 70.620 | 0.596 / 0.615 | 74.573 / 67.913 | — / — |
| LOCATION 1300, High, film sun | 84.600 / 78.346 | 7.488 / 6.823 | 70.257 / 64.407 | 69.112 / 63.250 | 1.145 / 1.157 | 66.932 / 61.248 | 0.251 / 0.284 |
| LOCATION 1300, High, dusk | 95.996 / 99.521 | 6.589 / 6.615 | 79.628 / 83.365 | 77.943 / 82.061 | 1.685 / 1.304 | 74.828 / 78.798 | 0.348 / 0.257 |
| LOCATION 1300, High + AO, film sun | 206.218 / 155.808 | 6.907 / 7.537 | 182.589 / 135.075 | 161.777 / 126.735 | 20.811 / 8.340 | 144.867 / 110.350 | 0.327 / 0.342 |
| LOCATION 1300, High + AO, dusk | 145.363 / 227.528 | 7.605 / 7.862 | 128.331 / 202.964 | 123.013 / 187.125 | 5.318 / 15.840 | 105.033 / 164.416 | 0.474 / 0.475 |
| LOCATION 2350, Standard, film sun | 53.871 / 56.684 | 4.122 / 3.809 | 38.823 / 44.087 | 38.677 / 43.904 | 0.146 / 0.182 | 37.006 / 41.983 | — / — |
| LOCATION 2350, Standard, dusk | 62.533 / 61.096 | 3.715 / 3.643 | 50.041 / 49.237 | 49.248 / 48.486 | 0.794 / 0.751 | 42.842 / 42.763 | — / — |
| LOCATION 2350, High, film sun | 65.760 / 64.166 | 3.706 / 3.773 | 51.493 / 51.433 | 50.430 / 50.370 | 1.063 / 1.063 | 47.551 / 48.371 | 0.088 / 0.090 |
| LOCATION 2350, High, dusk | 72.173 / 77.249 | 4.263 / 3.758 | 57.450 / 64.572 | 55.968 / 62.935 | 1.482 / 1.637 | 49.621 / 55.295 | 0.609 / 0.566 |
| BALLOON, Standard, film sun | 46.119 / 47.303 | 2.703 / 2.758 | 36.990 / 38.490 | 36.743 / 38.189 | 0.247 / 0.300 | 34.598 / 35.633 | — / — |
| BALLOON, Standard, dusk | 53.451 / 53.485 | 2.784 / 2.728 | 44.331 / 44.295 | 43.499 / 43.500 | 0.831 / 0.795 | 40.705 / 40.636 | — / — |
| BALLOON, High, film sun | 53.633 / 56.431 | 2.851 / 3.200 | 44.909 / 45.225 | 43.544 / 43.750 | 1.365 / 1.474 | 41.808 / 41.950 | 0.156 / 0.154 |
| BALLOON, High, dusk | 64.232 / 62.541 | 3.228 / 2.974 | 54.061 / 53.485 | 52.191 / 51.601 | 1.870 / 1.884 | 49.136 / 48.630 | 0.582 / 0.658 |
| SZ3, Standard, film sun | 54.502 / 51.885 | 1.825 / 1.605 | 46.761 / 45.324 | 46.132 / 44.722 | 0.629 / 0.602 | 43.197 / 41.719 | — / — |
| SZ3, Standard, dusk | 57.297 / 58.540 | 1.673 / 1.773 | 50.866 / 51.782 | 50.110 / 51.144 | 0.756 / 0.638 | 47.134 / 48.048 | — / — |
| SZ3, High, film sun | 59.844 / 59.311 | 1.616 / 1.611 | 53.274 / 52.951 | 52.509 / 52.271 | 0.765 / 0.681 | 49.826 / 49.230 | — / — |
| SZ3, High, dusk | 67.255 / 66.764 | 1.751 / 1.717 | 59.888 / 59.610 | 58.193 / 58.026 | 1.696 / 1.583 | 54.793 / 52.313 | 1.219 / 3.288 |

**Shadow and lamps**

| Workload | Shadow mask | Blur | Composite | Lamp light | Apply | Glow |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| POLICE, Standard, film sun | 3.384 / 3.384 | 0.022 / 0.030 | 0.015 / 0.016 | — / — | — / — | 0.154 / 0.184 |
| POLICE, Standard, dusk | 3.381 / 3.385 | 0.021 / 0.023 | 0.018 / 0.016 | 0.078 / 0.103 | 0.479 / 0.536 | 0.179 / 0.196 |
| POLICE, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.166 / 0.154 |
| POLICE, High, dusk | — / — | — / — | — / — | 0.110 / 0.088 | 0.427 / 0.549 | 0.229 / 0.186 |
| POLICE, High + AO, film sun | — / — | — / — | — / — | — / — | — / — | 0.272 / 0.335 |
| POLICE, High + AO, dusk | — / — | — / — | — / — | 0.273 / 0.199 | 0.566 / 0.451 | 0.940 / 1.253 |
| LOCATION 1300, Standard, film sun | 0.199 / 0.194 | 0.001 / 0.001 | 0.001 / 0.001 | — / — | — / — | 0.338 / 0.243 |
| LOCATION 1300, Standard, dusk | 0.181 / 0.205 | 0.001 / 0.001 | 0.001 / 0.001 | 0.336 / 0.263 | 0.427 / 0.547 | 0.374 / 0.262 |
| LOCATION 1300, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.352 / 0.242 |
| LOCATION 1300, High, dusk | — / — | — / — | — / — | 0.284 / 0.357 | 0.620 / 0.531 | 0.273 / 0.379 |
| LOCATION 1300, High + AO, film sun | — / — | — / — | — / — | — / — | — / — | 0.545 / 0.362 |
| LOCATION 1300, High + AO, dusk | — / — | — / — | — / — | 0.303 / 0.413 | 0.441 / 0.439 | 3.200 / 0.547 |
| LOCATION 2350, Standard, film sun | — / — | — / — | — / — | — / — | — / — | 0.320 / 0.353 |
| LOCATION 2350, Standard, dusk | — / — | — / — | — / — | 4.025 / 3.572 | 0.533 / 0.453 | 0.400 / 0.315 |
| LOCATION 2350, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.368 / 0.370 |
| LOCATION 2350, High, dusk | — / — | — / — | — / — | 3.538 / 4.290 | 0.500 / 0.610 | 0.328 / 0.581 |
| BALLOON, Standard, film sun | 0.453 / 0.423 | 0.001 / 0.001 | 0.001 / 0.001 | — / — | — / — | 0.230 / 0.248 |
| BALLOON, Standard, dusk | 0.448 / 0.443 | 0.002 / 0.001 | 0.001 / 0.001 | 0.143 / 0.130 | 0.527 / 0.702 | 0.174 / 0.165 |
| BALLOON, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.202 / 0.200 |
| BALLOON, High, dusk | — / — | — / — | — / — | 0.154 / 0.132 | 0.655 / 0.525 | 0.202 / 0.192 |
| SZ3, Standard, film sun | 0.333 / 0.332 | 0.002 / 0.002 | 0.002 / 0.002 | 0.213 / 0.269 | 0.571 / 0.576 | 0.393 / 0.337 |
| SZ3, Standard, dusk | 0.334 / 0.333 | 0.002 / 0.002 | 0.002 / 0.002 | 0.228 / 0.213 | 0.643 / 0.554 | 0.384 / 0.484 |
| SZ3, High, film sun | 0.328 / 0.332 | 0.002 / 0.003 | 0.002 / 0.002 | 0.242 / 0.236 | 0.322 / 0.686 | 0.375 / 0.342 |
| SZ3, High, dusk | — / — | — / — | — / — | 0.163 / 0.166 | 0.313 / 0.598 | 0.313 / 0.350 |

**Occlusion and finishing**

| Workload | AO depth | Search | Average | Ink depth | Bloom | Final composite | Credits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| POLICE, Standard, film sun | — / — | — / — | — / — | 0.007 / 0.011 | 0.272 / 0.325 | 1.212 / 1.219 | 0.162 / 0.166 |
| POLICE, Standard, dusk | — / — | — / — | — / — | 0.007 / 0.017 | 0.243 / 0.255 | 1.052 / 1.210 | 0.162 / 0.162 |
| POLICE, High, film sun | — / — | — / — | — / — | 0.007 / 0.013 | 0.280 / 0.264 | 1.208 / 1.190 | 0.162 / 0.164 |
| POLICE, High, dusk | — / — | — / — | — / — | 0.012 / 0.009 | 0.287 / 0.248 | 1.258 / 1.198 | 0.162 / 0.162 |
| POLICE, High + AO, film sun | 1.487 / 1.921 | 2.200 / 2.300 | 1.300 / 1.674 | 0.009 / 0.145 | 0.287 / 0.392 | 1.119 / 1.311 | 0.163 / 0.162 |
| POLICE, High + AO, dusk | 2.138 / 2.511 | 2.264 / 2.368 | 1.538 / 1.688 | 0.488 / 0.080 | 0.376 / 0.294 | 1.775 / 1.338 | 0.171 / 0.168 |
| LOCATION 1300, Standard, film sun | — / — | — / — | — / — | 0.020 / 0.016 | 0.366 / 0.270 | 1.150 / 1.270 | — / — |
| LOCATION 1300, Standard, dusk | — / — | — / — | — / — | 0.010 / 0.012 | 0.241 / 0.289 | 1.124 / 1.127 | — / — |
| LOCATION 1300, High, film sun | — / — | — / — | — / — | 0.015 / 0.012 | 0.278 / 0.241 | 1.283 / 1.223 | — / — |
| LOCATION 1300, High, dusk | — / — | — / — | — / — | 0.017 / 0.020 | 0.253 / 0.307 | 1.321 / 1.412 | — / — |
| LOCATION 1300, High + AO, film sun | 9.856 / 9.564 | 2.723 / 2.749 | 1.682 / 1.657 | 0.021 / 0.021 | 0.394 / 0.364 | 1.364 / 1.326 | — / — |
| LOCATION 1300, High + AO, dusk | 7.447 / 14.222 | 2.741 / 2.973 | 1.687 / 1.836 | 0.027 / 0.026 | 0.309 / 0.334 | 1.352 / 1.443 | — / — |
| LOCATION 2350, Standard, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.286 / 0.358 | 1.065 / 1.211 | — / — |
| LOCATION 2350, Standard, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.259 / 0.244 | 1.189 / 1.140 | — / — |
| LOCATION 2350, High, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.313 / 0.337 | 2.109 / 1.202 | — / — |
| LOCATION 2350, High, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.241 / 0.363 | 1.131 / 1.230 | — / — |
| BALLOON, Standard, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.265 / 0.324 | 1.195 / 1.559 | — / — |
| BALLOON, Standard, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.293 / 0.240 | 1.207 / 1.182 | — / — |
| BALLOON, High, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.270 / 0.264 | 1.108 / 1.182 | — / — |
| BALLOON, High, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.245 / 0.244 | 1.217 / 1.221 | — / — |
| SZ3, Standard, film sun | — / — | — / — | — / — | 0.011 / 0.019 | 0.300 / 0.262 | 1.111 / 1.204 | — / — |
| SZ3, Standard, dusk | — / — | — / — | — / — | 0.013 / 0.030 | 0.299 / 0.304 | 1.072 / 1.175 | — / — |
| SZ3, High, film sun | — / — | — / — | — / — | 0.012 / 0.010 | 0.289 / 0.317 | 1.112 / 1.113 | — / — |
| SZ3, High, dusk | — / — | — / — | — / — | 0.011 / 0.010 | 0.273 / 0.247 | 1.109 / 1.055 | — / — |

### RTX 4070 Laptop GPU

**Frame and scene**

| Workload | Wall | Callback | GPU span | Union | Gap | Main | Sun maps |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| POLICE, Standard, film sun | 9.420 / 10.095 | 3.545 / 3.878 | 2.395 / 2.663 | 2.386 / 2.654 | 0.009 / 0.010 | 1.420 / 1.592 | — / — |
| POLICE, Standard, dusk | 9.817 / 11.367 | 3.693 / 4.218 | 2.521 / 2.864 | 2.496 / 2.836 | 0.025 / 0.028 | 1.504 / 1.726 | — / — |
| POLICE, High, film sun | 9.681 / 12.543 | 3.561 / 4.092 | 2.366 / 2.363 | 2.316 / 2.311 | 0.050 / 0.052 | 2.155 / 2.150 | 0.006 / 0.006 |
| POLICE, High, dusk | 10.383 / 10.033 | 3.896 / 3.540 | 2.574 / 2.514 | 2.498 / 2.439 | 0.076 / 0.075 | 2.302 / 2.250 | 0.015 / 0.015 |
| POLICE, High + AO, film sun | 17.689 / 16.361 | 6.580 / 4.656 | 2.966 / 2.940 | 2.891 / 2.854 | 0.075 / 0.085 | 2.401 / 2.354 | 0.006 / 0.006 |
| POLICE, High + AO, dusk | 13.662 / 12.712 | 4.230 / 5.056 | 3.143 / 3.187 | 3.046 / 3.094 | 0.098 / 0.093 | 2.528 / 2.570 | 0.015 / 0.015 |
| LOCATION 1300, Standard, film sun | 14.628 / 16.421 | 5.875 / 7.260 | 3.685 / 3.689 | 3.673 / 3.677 | 0.012 / 0.012 | 3.483 / 3.485 | — / — |
| LOCATION 1300, Standard, dusk | 15.716 / 16.305 | 6.332 / 6.680 | 4.100 / 4.096 | 4.065 / 4.063 | 0.034 / 0.033 | 3.815 / 3.815 | — / — |
| LOCATION 1300, High, film sun | 17.941 / 17.739 | 6.703 / 7.187 | 4.090 / 4.097 | 4.039 / 4.043 | 0.051 / 0.055 | 3.859 / 3.862 | 0.011 / 0.011 |
| LOCATION 1300, High, dusk | 16.528 / 16.585 | 6.515 / 6.686 | 4.497 / 4.502 | 4.426 / 4.431 | 0.070 / 0.071 | 4.174 / 4.179 | 0.024 / 0.024 |
| LOCATION 1300, High + AO, film sun | 19.336 / 22.812 | 8.142 / 7.346 | 5.146 / 5.332 | 4.855 / 5.030 | 0.291 / 0.302 | 3.955 / 4.104 | 0.011 / 0.011 |
| LOCATION 1300, High + AO, dusk | 24.904 / 21.086 | 8.368 / 7.557 | 5.597 / 5.556 | 5.287 / 5.245 | 0.310 / 0.311 | 4.304 / 4.279 | 0.025 / 0.024 |
| LOCATION 2350, Standard, film sun | 15.737 / 13.901 | 4.140 / 3.713 | 3.415 / 3.415 | 3.409 / 3.409 | 0.006 / 0.006 | 3.240 / 3.239 | — / — |
| LOCATION 2350, Standard, dusk | 16.541 / 16.245 | 4.410 / 4.392 | 4.081 / 4.082 | 4.054 / 4.055 | 0.027 / 0.027 | 3.423 / 3.427 | — / — |
| LOCATION 2350, High, film sun | 14.340 / 14.262 | 3.679 / 3.586 | 3.895 / 3.901 | 3.853 / 3.858 | 0.042 / 0.043 | 3.682 / 3.687 | 0.001 / 0.001 |
| LOCATION 2350, High, dusk | 15.646 / 17.132 | 3.947 / 4.472 | 4.593 / 4.589 | 4.526 / 4.521 | 0.067 / 0.068 | 3.879 / 3.873 | 0.014 / 0.014 |
| BALLOON, Standard, film sun | 10.475 / 11.961 | 2.743 / 2.987 | 3.073 / 3.525 | 3.062 / 3.514 | 0.011 / 0.012 | 2.890 / 3.315 | — / — |
| BALLOON, Standard, dusk | 13.649 / 10.575 | 3.092 / 2.642 | 3.587 / 3.250 | 3.557 / 3.222 | 0.031 / 0.028 | 3.334 / 3.019 | — / — |
| BALLOON, High, film sun | 10.582 / 10.034 | 2.661 / 2.683 | 3.303 / 3.041 | 3.262 / 3.003 | 0.041 / 0.038 | 3.125 / 2.873 | 0.010 / 0.009 |
| BALLOON, High, dusk | 12.071 / 10.733 | 3.236 / 2.769 | 3.724 / 3.350 | 3.660 / 3.289 | 0.065 / 0.061 | 3.457 / 3.101 | 0.029 / 0.026 |
| SZ3, Standard, film sun | 7.478 / 8.186 | 1.414 / 1.411 | 2.184 / 2.203 | 2.163 / 2.182 | 0.021 / 0.022 | 1.906 / 1.923 | — / — |
| SZ3, Standard, dusk | 7.745 / 8.194 | 1.477 / 1.568 | 2.304 / 2.279 | 2.282 / 2.259 | 0.021 / 0.021 | 2.026 / 2.001 | — / — |
| SZ3, High, film sun | 8.402 / 7.873 | 1.574 / 1.454 | 2.372 / 2.393 | 2.351 / 2.372 | 0.021 / 0.021 | 2.096 / 2.105 | — / — |
| SZ3, High, dusk | 8.220 / 8.312 | 1.438 / 1.603 | 2.635 / 2.625 | 2.577 / 2.568 | 0.058 / 0.057 | 2.331 / 2.323 | 0.076 / 0.076 |

**Shadow and lamps**

| Workload | Shadow mask | Blur | Composite | Lamp light | Apply | Glow |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| POLICE, Standard, film sun | 0.844 / 0.925 | 0.003 / 0.003 | 0.003 / 0.004 | — / — | — / — | 0.035 / 0.039 |
| POLICE, Standard, dusk | 0.847 / 0.941 | 0.004 / 0.005 | 0.003 / 0.004 | 0.019 / 0.020 | 0.016 / 0.018 | 0.022 / 0.029 |
| POLICE, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.045 / 0.045 |
| POLICE, High, dusk | — / — | — / — | — / — | 0.018 / 0.018 | 0.021 / 0.020 | 0.032 / 0.028 |
| POLICE, High + AO, film sun | — / — | — / — | — / — | — / — | — / — | 0.046 / 0.047 |
| POLICE, High + AO, dusk | — / — | — / — | — / — | 0.020 / 0.020 | 0.021 / 0.021 | 0.030 / 0.030 |
| LOCATION 1300, Standard, film sun | 0.023 / 0.023 | 0.001 / 0.000 | 0.002 / 0.002 | — / — | — / — | 0.057 / 0.058 |
| LOCATION 1300, Standard, dusk | 0.023 / 0.023 | 0.001 / 0.001 | 0.002 / 0.002 | 0.050 / 0.050 | 0.022 / 0.022 | 0.044 / 0.043 |
| LOCATION 1300, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.059 / 0.059 |
| LOCATION 1300, High, dusk | — / — | — / — | — / — | 0.050 / 0.050 | 0.023 / 0.023 | 0.044 / 0.044 |
| LOCATION 1300, High + AO, film sun | — / — | — / — | — / — | — / — | — / — | 0.059 / 0.062 |
| LOCATION 1300, High + AO, dusk | — / — | — / — | — / — | 0.050 / 0.049 | 0.024 / 0.023 | 0.045 / 0.044 |
| LOCATION 2350, Standard, film sun | — / — | — / — | — / — | — / — | — / — | 0.065 / 0.065 |
| LOCATION 2350, Standard, dusk | — / — | — / — | — / — | 0.450 / 0.450 | 0.022 / 0.022 | 0.052 / 0.050 |
| LOCATION 2350, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.065 / 0.065 |
| LOCATION 2350, High, dusk | — / — | — / — | — / — | 0.448 / 0.448 | 0.024 / 0.024 | 0.053 / 0.052 |
| BALLOON, Standard, film sun | 0.033 / 0.039 | 0.000 / 0.000 | 0.002 / 0.002 | — / — | — / — | 0.046 / 0.052 |
| BALLOON, Standard, dusk | 0.037 / 0.033 | 0.001 / 0.001 | 0.002 / 0.002 | 0.031 / 0.030 | 0.020 / 0.018 | 0.033 / 0.030 |
| BALLOON, High, film sun | — / — | — / — | — / — | — / — | — / — | 0.043 / 0.043 |
| BALLOON, High, dusk | — / — | — / — | — / — | 0.030 / 0.030 | 0.022 / 0.020 | 0.033 / 0.032 |
| SZ3, Standard, film sun | 0.087 / 0.087 | 0.002 / 0.002 | 0.001 / 0.001 | 0.028 / 0.029 | 0.015 / 0.016 | 0.053 / 0.053 |
| SZ3, Standard, dusk | 0.087 / 0.089 | 0.002 / 0.001 | 0.001 / 0.001 | 0.029 / 0.028 | 0.016 / 0.016 | 0.053 / 0.053 |
| SZ3, High, film sun | 0.087 / 0.087 | 0.001 / 0.001 | 0.001 / 0.001 | 0.029 / 0.033 | 0.016 / 0.017 | 0.052 / 0.058 |
| SZ3, High, dusk | — / — | — / — | — / — | 0.029 / 0.029 | 0.018 / 0.017 | 0.052 / 0.051 |

**Occlusion and finishing**

| Workload | AO depth | Search | Average | Ink depth | Bloom | Final composite | Credits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| POLICE, Standard, film sun | — / — | — / — | — / — | 0.001 / 0.001 | 0.033 / 0.037 | 0.042 / 0.047 | 0.005 / 0.005 |
| POLICE, Standard, dusk | — / — | — / — | — / — | 0.001 / 0.001 | 0.033 / 0.038 | 0.041 / 0.048 | 0.005 / 0.005 |
| POLICE, High, film sun | — / — | — / — | — / — | 0.001 / 0.001 | 0.045 / 0.045 | 0.057 / 0.057 | 0.006 / 0.007 |
| POLICE, High, dusk | — / — | — / — | — / — | 0.001 / 0.001 | 0.044 / 0.043 | 0.057 / 0.056 | 0.006 / 0.006 |
| POLICE, High + AO, film sun | 0.154 / 0.164 | 0.111 / 0.109 | 0.064 / 0.064 | 0.001 / 0.001 | 0.045 / 0.045 | 0.057 / 0.057 | 0.006 / 0.006 |
| POLICE, High + AO, dusk | 0.153 / 0.154 | 0.108 / 0.110 | 0.062 / 0.064 | 0.001 / 0.001 | 0.044 / 0.045 | 0.056 / 0.058 | 0.006 / 0.006 |
| LOCATION 1300, Standard, film sun | — / — | — / — | — / — | 0.002 / 0.002 | 0.046 / 0.047 | 0.060 / 0.060 | — / — |
| LOCATION 1300, Standard, dusk | — / — | — / — | — / — | 0.002 / 0.002 | 0.047 / 0.046 | 0.060 / 0.060 | — / — |
| LOCATION 1300, High, film sun | — / — | — / — | — / — | 0.002 / 0.002 | 0.048 / 0.048 | 0.061 / 0.061 | — / — |
| LOCATION 1300, High, dusk | — / — | — / — | — / — | 0.002 / 0.002 | 0.047 / 0.047 | 0.063 / 0.063 | — / — |
| LOCATION 1300, High + AO, film sun | 0.504 / 0.512 | 0.133 / 0.138 | 0.084 / 0.087 | 0.002 / 0.002 | 0.047 / 0.050 | 0.061 / 0.064 | — / — |
| LOCATION 1300, High + AO, dusk | 0.508 / 0.495 | 0.134 / 0.133 | 0.084 / 0.084 | 0.002 / 0.002 | 0.048 / 0.048 | 0.063 / 0.063 | — / — |
| LOCATION 2350, Standard, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.048 / 0.048 | 0.057 / 0.057 | — / — |
| LOCATION 2350, Standard, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.049 / 0.048 | 0.058 / 0.058 | — / — |
| LOCATION 2350, High, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.048 / 0.048 | 0.058 / 0.057 | — / — |
| LOCATION 2350, High, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.049 / 0.050 | 0.059 / 0.059 | — / — |
| BALLOON, Standard, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.041 / 0.047 | 0.051 / 0.059 | — / — |
| BALLOON, Standard, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.044 / 0.040 | 0.054 / 0.049 | — / — |
| BALLOON, High, film sun | — / — | — / — | — / — | 0.000 / 0.000 | 0.038 / 0.035 | 0.046 / 0.042 | — / — |
| BALLOON, High, dusk | — / — | — / — | — / — | 0.000 / 0.000 | 0.041 / 0.037 | 0.049 / 0.044 | — / — |
| SZ3, Standard, film sun | — / — | — / — | — / — | 0.002 / 0.002 | 0.030 / 0.030 | 0.038 / 0.039 | — / — |
| SZ3, Standard, dusk | — / — | — / — | — / — | 0.002 / 0.002 | 0.029 / 0.029 | 0.038 / 0.037 | — / — |
| SZ3, High, film sun | — / — | — / — | — / — | 0.002 / 0.002 | 0.030 / 0.030 | 0.038 / 0.038 | — / — |
| SZ3, High, dusk | — / — | — / — | — / — | 0.002 / 0.002 | 0.031 / 0.031 | 0.038 / 0.038 | — / — |

In POLICE Standard with film sun, the Radeon elapsed time outside the main pass was 15.28 and 15.79 ms across the two rounds.
Subtracting the main pass from the GPU timestamp span leaves 5.63 and 5.79 ms on Radeon.
The same calculation gives 0.98 and 1.07 ms on RTX, against 8.00 and 8.50 ms of wall time outside the main pass.
The elapsed time outside the timestamp span includes page work, Chrome GPU-process work, pacing and work before the first or after the last timestamp.
The measurements leave its full attribution open.

The Radeon Standard LOCATION 2350 dusk runs spent 4.96 and 4.34 ms in the lamp passes.
Adding the increased between-pass gap over the film-sun controls yields a ceiling of about 9% and 8% of the respective wall times. [Lamp draw-list prototype](https://github.com/neilsh/stunt-reel/issues/3881).
The repeated POLICE Standard soft-shadow bucket has its own [mask prototype](https://github.com/neilsh/stunt-reel/issues/3882).

_Source: [Standard and High GPU pass grid](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-standard-and-high-gpu-pass-grid)._

## Chrome GPU-process tasks

`[Bounded Observation]` On the Radeon, `CrGpuMain` spent 66.14 ms per frame in tasks in the 74.96 ms unthrottled POLICE trace.
In the serial trace that dropped to 4.37 ms of tasks in 100.50 ms of wall time.
The separate untimestamped serial control next to the trace spent 96.63 ms per frame waiting for queue completion.
The RTX's unthrottled and serial traces gave 8.96 and 13.01 ms of `CrGpuMain` tasks in 9.38 and 21.85 ms of wall time.
The explicit queue wait accounts for most of the elapsed time in the Radeon serial control.
The Radeon LOCATION 1300 serial control likewise spent 65.97 of 73.16 ms per frame waiting for queue completion.
The unthrottled browser task intervals overlap page work and contain an unknown amount of waiting.
The unthrottled POLICE CPU profiles measured 27.90 ms per frame of self time in `writeBuffer` on Radeon and 1.39 ms on RTX.

_Source: [Chrome GPU-process tasks and queue waits](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-chrome-gpu-process-tasks-and-queue-waits)._

## Untimestamped wall time

`[Bounded Observation]` The two unthrottled CPU-grid rounds on POLICE Standard gave 34.71 and 34.67 ms wall on Radeon, of which 25.17 and 25.10 ms was the page callback.
The corresponding RTX wall means were 5.79 and 5.32 ms, with callbacks of 4.72 and 4.24 ms.
The Radeon spent 17.21 and 17.12 ms in `writeBuffer` calls and a further 6.71 and 6.79 ms per measured frame draining the queue at the end of each 100-tick pass.
The RTX had 0.97 and 0.94 ms in `writeBuffer` and 0.09 and 0.08 ms in the tail drain.
The lower unthrottled wall measurements are consistent with page and GPU work overlapping and with the serial submission fences adding elapsed time.

_Source: [Untimestamped CPU and wall grid](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-untimestamped-cpu-and-wall-grid)._

## High with ambient occlusion

`[Bounded Observation]` The alternate High build enables ambient occlusion.
On the Radeon, the depth pass took 1.49–2.51 ms on POLICE and 7.45–14.22 ms on LOCATION at tick 1300.
On the RTX it took 0.15–0.16 ms on POLICE and 0.50–0.51 ms on LOCATION.
The Radeon LOCATION dusk wall means were 145.36 and 227.53 ms across the two rounds.

_Source: [High with ambient occlusion](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-high-with-ambient-occlusion)._

## LOCATION frame pacing on Radeon

`[Bounded Observation]` Across three rounds at LOCATION ticks `2700:2800:1`, unthrottled p50 was 2.0–2.8 ms and p95 was 54.4–160.2 ms.
The end-of-pass GPU drain cost 31.0–87.8 ms per frame when spread over the preceding 100 seeks.
The p95-to-p50 ratio was at most 1.6 with serial waits or Chrome throttling.
Pacing tightened the interval distribution relative to its median, with some paced p95 readings higher in absolute milliseconds.
The largest single interval in the unthrottled runs was 500.7 ms.
Peak p95 was 160.2 ms unthrottled, 112.2 ms with serial waits and 165.7 ms with Chrome throttling.

_Source: [LOCATION frame pacing on Radeon](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-location-frame-pacing-on-radeon)._

## Main-pass draw groups

`[Bounded Observation]` Skipping draws at Standard with film sun gave the following main-pass reductions in ms against adjacent unskipped controls.

Each draw-group cell gives the main-pass reduction in ms and the mean suppressed draws per frame.
A negative reduction indicates a slower pass.
Zero suppressed draws leave the timing change as a control reading.

| Draw group | POLICE Radeon | POLICE RTX | LOCATION 1300 Radeon | LOCATION 1300 RTX |
| --- | ---: | ---: | ---: | ---: |
| Flat ground | +11.24 / 736.95 | +0.51 / 736.95 | +5.69 / 1425.62 | +0.72 / 1425.62 |
| Ground outlines | +6.22 / 1462.72 | +0.38 / 1462.72 | +8.07 / 2849.24 | +0.93 / 2849.24 |
| Streamed world | +1.68 / 11.51 | +0.04 / 11.51 | +0.26 / 28.27 | +0.06 / 28.27 |
| Streamed outlines | +0.61 / 11.09 | -0.15 / 11.09 | +0.10 / 28.27 | +0.05 / 28.27 |
| Instanced fills | +2.23 / 82.38 | -0.18 / 82.38 | +5.68 / 152.78 | +0.53 / 152.78 |
| Instanced outlines | +5.12 / 44.66 | +0.05 / 44.66 | +23.00 / 89.33 | +0.68 / 89.33 |
| Decals | +0.37 / 54.98 | +0.03 / 54.98 | -3.95 / 134.00 | +0.01 / 134.00 |
| Decal outlines | +0.39 / 24.40 | -0.14 / 24.40 | -5.77 / 66.00 | +0.01 / 66.00 |
| Actors and props | +0.29 / 4.00 | +0.08 / 4.00 | -3.71 / 6.00 | +0.02 / 6.00 |
| Sprites | -0.44 / 0.00 | +0.03 / 0.00 | -6.08 / 0.00 | +0.00 / 0.00 |
| Sky | +0.03 / 1.00 | -0.00 / 1.00 | +0.66 / 1.00 | +0.01 / 1.00 |
| Particles, smoke and rotors | -0.38 / 0.00 | -0.32 / 0.00 | +2.46 / 1.00 | +0.10 / 1.00 |

The unskipped main-pass controls and their max-minus-min spread are in ms.

| Workload | First | Middle | Last | Spread |
| --- | ---: | ---: | ---: | ---: |
| POLICE · Radeon 610M | 29.253 | 28.719 | 29.276 | 0.556 |
| POLICE · RTX 4070 Laptop GPU | 1.428 | 1.576 | 1.407 | 0.169 |
| LOCATION 1300 · Radeon 610M | 55.152 | 52.462 | 52.339 | 2.813 |
| LOCATION 1300 · RTX 4070 Laptop GPU | 3.473 | 3.474 | 3.470 | 0.004 |

Skips expose previously hidden draws, so the deltas need not add up to the main pass.
Skipping flat ground also exposes the sky.
The compact-segment ceiling includes the pixels removed by the instanced-outline skip.

_Source: [Main-pass draw skips and shader rewrites](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-30-main-pass-draw-skips-and-shader-rewrites)._

## Instanced outline early exit

`[Bounded Observation]` On the Radeon 610M, leaving a back-facing instanced outline segment before reading its second end or lighting its corner cut the main pass by a median 1.72 ms on LOCATION 1300 and 0.33 ms on POLICE.
Timed on `ac4b76ace` in the web player, 1280×960, Standard, film sun, 100 warm and 100 measured frames a run, five rounds with a control before and after each variant, on `amd rdna-2 0x164e`.

| Variant | POLICE median | POLICE rounds | LOCATION 1300 median | LOCATION 1300 rounds |
| --- | ---: | --- | ---: | --- |
| Instanced outlines skipped | +4.507 | +4.507, +4.490, +4.600, +4.570, +4.493 | +21.737 | +21.737, +21.568, +21.788, +21.626, +21.948 |
| Point at once, no reads | +4.388 | +4.492, +3.946, +4.434, +4.388, +4.332 | +20.722 | +20.722, +20.740, +20.794, +20.600, +20.341 |
| All work, then a point | +1.248 | +1.158, +1.341, +1.323, +1.186, +1.248 | +5.194 | +5.217, +5.063, +5.194, +5.119, +5.372 |
| A, early exit | +0.325 | +0.325, +0.331, +0.359, +0.240, +0.271 | +1.715 | +1.715, +1.484, +1.768, +1.825, +1.559 |
| B, both ends' positions | +0.365 | +0.376, +0.365, +0.243, +0.294, +0.388 | +1.264 | +1.264, +1.252, +1.312, +1.336, +1.206 |

Saving in ms is the mean of the two bracketing controls less the main pass; rounds in order.
Bracketing controls differed by at most 0.342 ms (POLICE) and 0.331 ms (LOCATION 1300); A's 0.247 and 0.161 ms.
A met [#3887](https://github.com/neilsh/stunt-reel/issues/3887)'s bar (LOCATION median >= 1 ms, above control spread, saved all five rounds, POLICE <= 0.5 ms slower; B only if it beat A every round): faster on POLICE; B saved all five but less than A in each.
All 84 stills (28 each film sun, dusk and game-shape, on local lavapipe) were byte-identical to `ac4b76ace`.

_Source: [Instanced outline early exit timing and stills](../../work/2026-12/3887_modern-outline-perf/journal.md#2026-12-31-instanced-outline-early-exit-timing-and-stills)._

## Ruled out

1. **Opaque-fill rewrite as a 5% saving in these tests.** Its largest main-pass reduction was 2.77% of wall on Radeon LOCATION.
2. **Standard shader specialization as a 5% saving in these tests.** Its largest positive reading was 1.13% of wall on Radeon POLICE, and both LOCATION variants regressed in the first round.

_Source: [Main-pass draw skips and shader rewrites](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-30-main-pass-draw-skips-and-shader-rewrites)._

3. **Lamp bind-group creation as a material CPU cost in the sampled cases.** `createBindGroup` in `lamps::encode` accounted for 0.006–0.008 ms per frame of sampled self time across the four unthrottled profiles, including 0.007 ms on Radeon LOCATION 1300.

_Source: [Chrome GPU-process tasks and queue waits](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-chrome-gpu-process-tasks-and-queue-waits)._

## Open questions

1. Measure the net benefit of shared opaque depth against High + AO on LOCATION. The existing occlusion depth and ink depth form a ceiling before paying for the new pass. [#3883](https://github.com/neilsh/stunt-reel/issues/3883).
2. Isolate compact-segment and fills-then-edges savings while preserving pixel coverage. The back-facing early exit settled 1.72 ms of the LOCATION 1300 saving; whether ground outlines come after all fills stays open. The skip controls leave pipeline calls in place and alter pixel coverage. Screen-space outlines stay with [#3600](https://github.com/neilsh/stunt-reel/issues/3600).
3. Explain the older Radeon 390–700 ms p95 and resolve the remaining host-side time outside GPU timestamps. The pacing controls characterize the current build and the trace includes overlapping task time.
