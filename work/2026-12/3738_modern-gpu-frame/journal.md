# Journal

## 2026-12-29: POLICE WebGPU smoke and controls

- **Question** — Can the Windows player measure its own modern-look WebGPU render passes on both laptop adapters?
- **Method** — `main` at `4889c48ba59d0fbe1e70a6e37c5f71a05cb60922`, `mise run site`, then `mise run site-preview` on port 4322.
  Chrome `159.0.8154.113` on AC power, with an AMD Ryzen 7 7745HX, AMD driver `32.0.21045.16010` and NVIDIA driver `32.0.16.2140`.
  The window system and Orca stayed open.
  The installed local `playone-dist` repacked with the repository's `build_zip` function matched the SHA-256 and length in `manifests/public-assets.toml`.
  The benchmark loaded local films as scripts with open models, and the Sound button stayed off.

  | Film | Local script SHA-256 |
  |---|---|
  | POLICE | `e090ba6b3256952470d66e21305e283d0ec98d02923a11930b1c5b91183a9035` |
  | LOCATION | `577e8ae24b7322b4a57799d04917e568b264444e6dac2bc2d13201aee39fbe20` |
  | BALLOON | `e09ef7b1e8c4c5d522b2ed15d285898730f77de33aae2142c29840ca41bf7b65` |
  | SZ3 | `4ccd099d5b749a8c5381f350551e80530560354ff4c784c866ef2e53fc9b5615` |

- **Commands** — With Node `24.22.1`, Playwright `1.60.0` and the #3739 profiling harness, run `node prof.cjs --url http://localhost:4322/stunt-reel/player/ --film <data root>/corpus/siarchive/Films/FLMOnly/POLICE.FLM --ticks 0:500:5 --mode gpu --passes 1 --quality standard --out <file>`.
  Use `--gpu nvidia` for the RTX 4070 and the default adapter for the Radeon 610M.
  The first 100 seeks warm the renderer.
  The next 100 seeks measure it, waiting for GPU completion after each seek in GPU mode.
- **Result** — The [`run summaries`](runs.csv) hold the measured values.
  Both expected PCI device IDs reported `timestamp-query` support, 1280×960, 100 measured frames and zero uncaptured WebGPU errors.
  The table reports mean milliseconds per measured frame.

  | Adapter | Wall | Page callback | GPU span | GPU union | Main GPU pass |
  |---|---:|---:|---:|---:|---:|
  | Radeon 610M | 46.41 | 4.36 | 36.68 | 36.48 | 30.63 |
  | RTX 4070 Laptop GPU | 9.65 | 3.83 | 2.40 | 2.39 | 1.40 |

  Repeating the unskipped GPU run after the draw control gave a 29.05 ms main pass on the Radeon and 1.58 ms on the RTX.
  The draw control used `--skip stunt_instanced_edge_pipeline`, which skipped 44.66 draws per frame on each adapter.
  Its main pass averaged 24.68 ms on the Radeon and 1.64 ms on the RTX.
  The control verifies that the skip reaches renderer draws.
  The single bracket leaves the size of its timing effect unresolved.

  Independent CPU runs used `--mode cpu --passes 5`, first unthrottled and then with `--serial`.

  | Adapter | Unthrottled wall | Serial wall | Unthrottled callback | Serial callback | Unthrottled `writeBuffer` | Serial `writeBuffer` |
  |---|---:|---:|---:|---:|---:|---:|
  | Radeon 610M | 39.70 | 45.35 | 28.82 | 5.00 | 16.00 | 1.01 |
  | RTX 4070 Laptop GPU | 5.32 | 11.54 | 4.37 | 4.83 | 0.61 | 1.04 |

  The film smoke cases use the tick spans in [`run.py`](run.py).

  | Film and first tick | Radeon wall / GPU span | RTX wall / GPU span |
  |---|---:|---:|
  | LOCATION 1300 | 71.04 / 57.95 | 20.86 / 5.60 |
  | LOCATION 2350 | 50.83 / 38.28 | 16.91 / 3.84 |
  | BALLOON 1080 | 58.51 / 46.75 | 12.41 / 3.53 |
  | SZ3 5500 | 54.25 / 46.24 | 9.23 / 2.28 |

- **Verdict** — These smoke runs establish the measurement path at the recorded revision.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).

## 2026-12-29: Standard and High GPU pass grid

- **Question** — How much of each frame lies in the main pass, elsewhere in the timestamped span, and outside the span?
- **Method** — Run [`run.py`](run.py) `gpu --rounds 2` with 100 Standard or High frames per case, after 100 warm-up frames.
  The two rounds cover five spans, both lighting settings and both adapters.
  The second round reverses the order of the first.
  The renderer labels the sun-map cascades with the same name, so their intervals are summed in the pass column.
  The ink depth, bloom, final composite and credits have separate labels.
- **Result** — All 80 cases passed the adapter, tick, size and timestamp checks.
  [`runs.csv`](runs.csv) records each case's pass timings, wall time, page callback, GPU span, union and gap.

Each cell gives round one / round two means in ms/frame.
A dash marks a pass absent from that round.
Sun-map cascades share one label and are summed.
The lamp scene copy falls between timestamps and has no separate measurement.
The final composite is `fs_finish`, labeled `stunt_post_pass`.
The tables also include the 16 alternate High + AO runs.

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

### POLICE and LOCATION comparisons

For POLICE Standard with film sun, Radeon wall minus main was 15.28 and 15.79 ms.
GPU span minus main was 5.63 and 5.79 ms and wall minus GPU span was 9.65 and 10.00 ms.
RTX wall minus main was 8.00 and 8.50 ms.
GPU span minus main was 0.98 and 1.07 ms and wall minus GPU span was 7.03 and 7.43 ms.
The Standard soft-shadow passes on POLICE took 3.42 and 3.43 ms on Radeon and 0.85 and 0.93 ms on RTX.
The Standard LOCATION 2350 dusk lamp passes took 4.96 and 4.34 ms on Radeon.
The estimated lamp budget, adding the positive dusk-versus-film gap difference, was 5.6 and 4.9 ms, or 8.96% and 8.03% of the timestamped run's wall time.

- **Verdict** — The main pass and other timestamped passes make up most of the Radeon elapsed time in the current POLICE grid.
  Most of the RTX elapsed time lies outside the timestamped span.
  [#3881](https://github.com/neilsh/stunt-reel/issues/3881) carries the lamp prototype and [#3882](https://github.com/neilsh/stunt-reel/issues/3882) carries the soft-shadow mask prototype.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).

## 2026-12-29: LOCATION frame pacing on Radeon

- **Question** — Does queue pacing explain the large frame-interval percentiles reported for LOCATION at tick 2700?
- **Method** — Run [`run.py`](run.py) `pacing --rounds 3` on the Radeon at Standard quality.
  Seek `2700:2800:1` with `--mode cpu --passes 3` in unthrottled, serial and throttled modes, reversing order in the second round.
  Each row in [`runs.csv`](runs.csv) excludes the interval across successive sample passes before calculating percentiles.
- **Result** — Each cell gives p50 / p95 in ms for one 300-frame run.

  | Sun and pacing | Round 1 | Round 2 | Round 3 |
  |---|---:|---:|---:|
  | Film sun, unthrottled | 2.3 / 112.1 | 2.0 / 54.9 | 2.0 / 54.4 |
  | Film sun, serial | 87.2 / 112.2 | 51.3 / 61.2 | 52.0 / 65.9 |
  | Film sun, throttled | 45.1 / 64.4 | 45.7 / 65.9 | 45.6 / 71.6 |
  | Dusk, unthrottled | 2.4 / 160.2 | 2.2 / 74.8 | 2.8 / 73.9 |
  | Dusk, serial | 73.2 / 100.0 | 69.0 / 84.7 | 72.2 / 89.9 |
  | Dusk, throttled | 129.8 / 165.7 | 61.8 / 91.5 | 63.7 / 83.2 |

  The longest unthrottled interval was 500.7 ms at dusk in round one.
  Excluding warm-up, waiting for the queue at the end of each 100-tick unthrottled pass averaged 31.0–87.8 ms per frame of that pass.
  The paced rows put p95 within 1.6 times p50 across the three rounds.
- **Verdict** — The low unthrottled medians alongside a long drain show that the harness could queue frames much faster than it finished them.
  The p95 from the older 390–700 ms report remains unexplained at this revision.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).

## 2026-12-29: High with ambient occlusion

- **Question** — How much GPU time lies in the occlusion depth, search and average passes?
- **Method** — Build `wasm-player` from the same revision in a scratch checkout with [`ao.patch`](ao.patch).
  The generated JavaScript glue matched the stock build byte for byte.
  The scratch preview on port 4323 used the stock site's files with the alternate WASM substituted in both player WASM URLs.
  The alternate WASM SHA-256 was `8a2d9d4a0ca06129557af8b99644ad7c75fe17146681f63447a8eec467bfe9a`.
  Run [`run.py`](run.py) `ao --rounds 2`, reversing case order in the second round.
  All 16 cases passed the adapter and timestamp checks and drew the occlusion depth pass.
- **Result** — The [`run summaries`](runs.csv) hold the individual pass timings.
  Each pair lists round one and round two means in ms/frame.

  | Adapter and scene | Wall | GPU span | Occlusion depth | Occlusion search | Occlusion average |
  |---|---:|---:|---:|---:|---:|
  | Radeon POLICE film sun | 120.54 / 138.24 | 99.63 / 110.30 | 1.49 / 1.92 | 2.20 / 2.30 | 1.30 / 1.67 |
  | Radeon POLICE dusk | 122.00 / 121.94 | 106.42 / 107.76 | 2.14 / 2.51 | 2.26 / 2.37 | 1.54 / 1.69 |
  | Radeon LOCATION 1300 film sun | 206.22 / 155.81 | 182.59 / 135.08 | 9.86 / 9.56 | 2.72 / 2.75 | 1.68 / 1.66 |
  | Radeon LOCATION 1300 dusk | 145.36 / 227.53 | 128.33 / 202.96 | 7.45 / 14.22 | 2.74 / 2.97 | 1.69 / 1.84 |
  | RTX POLICE film sun | 17.69 / 16.36 | 2.97 / 2.94 | 0.15 / 0.16 | 0.11 / 0.11 | 0.06 / 0.06 |
  | RTX POLICE dusk | 13.66 / 12.71 | 3.14 / 3.19 | 0.15 / 0.15 | 0.11 / 0.11 | 0.06 / 0.06 |
  | RTX LOCATION 1300 film sun | 19.34 / 22.81 | 5.15 / 5.33 | 0.50 / 0.51 | 0.13 / 0.14 | 0.08 / 0.09 |
  | RTX LOCATION 1300 dusk | 24.90 / 21.09 | 5.60 / 5.56 | 0.51 / 0.50 | 0.13 / 0.13 | 0.08 / 0.08 |

- **Verdict** — The depth pass took more time on both LOCATION 1300 lighting presets than on POLICE on each adapter.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).

## 2026-12-29: Chrome GPU-process tasks and queue waits

- **Question** — How do Chrome's page and GPU-process timings change when the benchmark waits after every frame?
- **Method** — Run [`run.py`](run.py) `trace` from the same build at Standard quality with the film's sun.
  GPU-process task time comes from the union of complete events on `CrGpuMain` in a separate Chrome trace pass.
  Its wall time comes from that pass.
  Callback and queue waits come from the adjacent pass without Chrome tracing.
  The first broad trace exceeded Node's string-length limit.
  The verified trace retains top-level task intervals and process and thread metadata and writes JSON in batches.
- **Result** — The table records means in ms/frame from [`runs.csv`](runs.csv).

  | Run | Wall without trace | Page callback | Per-frame wait | Final drain per frame | Trace wall | `CrGpuMain` tasks |
  |---|---:|---:|---:|---:|---:|---:|
  | POLICE Radeon unthrottled | 74.05 | 51.96 | 0.00 | 16.00 | 74.96 | 66.14 |
  | POLICE Radeon serial | 102.07 | 4.55 | 96.63 | 0.00 | 100.50 | 4.37 |
  | POLICE RTX unthrottled | 7.82 | 6.97 | 0.00 | 0.09 | 9.38 | 8.96 |
  | POLICE RTX serial | 19.17 | 4.42 | 14.66 | 0.00 | 21.85 | 13.01 |
  | LOCATION 1300 Radeon unthrottled | 117.05 | 88.80 | 0.00 | 27.37 | 141.66 | 89.10 |
  | LOCATION 1300 Radeon serial | 73.16 | 7.04 | 65.97 | 0.00 | 79.09 | 5.81 |
  | LOCATION 1300 RTX unthrottled | 10.97 | 9.41 | 0.00 | 0.75 | 8.19 | 5.83 |
  | LOCATION 1300 RTX serial | 25.21 | 8.98 | 16.11 | 0.00 | 19.42 | 7.02 |

  [`profiles.csv`](profiles.csv) records the sum of the Chrome sampler's `timeDeltas` in microseconds by function or inclusive stack across 500 unthrottled frames per run.
  On POLICE, sampled `writeBuffer` self time per frame was 27.90 ms on Radeon and 1.39 ms on RTX.
  On LOCATION 1300, the Radeon sampled 50.02 ms per frame in `lamps::encode`, including 49.96 ms in `drawIndexed` and 0.007 ms in `createBindGroup`.
  The RTX LOCATION profile sampled 0.67 and 0.62 ms per frame in `lamps::encode` and `drawIndexed` respectively.
  These are unthrottled elapsed samples, and `drawIndexed` can block on the browser GPU queue.
  Sampled self time for `createBindGroup` inside `lamps::encode` was 0.006–0.008 ms per frame across the four profiles.
  On RTX, `writeBuffer` self time was 1.39 ms on POLICE and 2.15 ms on LOCATION 1300, and `WorldInstances::partition` took 0.44 and 0.95 ms respectively.
  These were the two largest named functions by sampled self time on both RTX workloads.
  The separate `--calls` run counted 1,554 `setPipeline` calls per POLICE frame and 3,017 per LOCATION 1300 frame on both adapters.
  The outline control suppressed 1,543 and 3,033 draws per frame in those two scenes.
  The skip wrapper leaves pipeline-setting calls in place, and `--calls` was disabled for the outline control, so those control rows carry no pipeline-call count.
- **Verdict** — The Radeon serial run spent most of its elapsed time explicitly waiting for the browser's GPU queue to complete.
  The unthrottled task intervals include concurrent execution and waits.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).

## 2026-12-29: Untimestamped CPU and wall grid

- **Question** — How much elapsed time lies inside the page callback during repeated unthrottled runs?
- **Method** — Run [`run.py`](run.py) `cpu --rounds 2` without GPU timestamps, in both qualities with the film's sun on each adapter.
  Each case uses `--mode cpu --passes 5` and warms up first.
  The two rounds cover 40 cases and 20,000 measured frames.
- **Result** — Means in ms/frame by round from [`runs.csv`](runs.csv).

  | Standard film-sun case | Wall | Page callback | Page `writeBuffer` | Queue drain per frame |
  |---|---:|---:|---:|---:|
  | POLICE Radeon | 34.71 / 34.67 | 25.17 / 25.10 | 17.21 / 17.12 | 6.71 / 6.79 |
  | POLICE RTX | 5.79 / 5.32 | 4.72 / 4.24 | 0.97 / 0.94 | 0.09 / 0.08 |
  | LOCATION 1300 Radeon | 57.93 / 59.70 | 45.43 / 46.74 | 13.35 / 14.00 | 11.41 / 11.93 |
  | LOCATION 1300 RTX | 9.89 / 7.48 | 8.49 / 6.46 | 1.78 / 0.83 | 0.22 / 0.07 |

  The GPU grid uses per-frame waits and readback, and these timings use one queue drain after each pass of 100 seeks.
  The CSV records `finish` and `submit` call timing inside the page callback.
- **Verdict** — This CPU grid provides the separate unthrottled wall reference for the timestamped grid and trace controls.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).

## 2026-12-30: Main-pass draw skips and shader rewrites

- **Question** — Which draw groups dominate the main pass, and do the proposed shader rewrites clear 5% of wall time in two rounds?
- **Method** — Run [`run.py`](run.py) `skips` and `shaders --rounds 2` on POLICE and LOCATION 1300, Standard with film sun, on each adapter.
  Compare each skip with the mean of the two adjacent unskipped controls.
  For shaders, subtract the variant main pass from the same round's unmodified main pass and divide by the unmodified timestamped wall time.
  The [opaque rewrite](../3739_modern-cpu-frame-prep/opaque-fill.json) also affects streamed terrain.
  The [specialization rewrite](specialized.json) fixes the sun-shadow, cloud and occlusion tests at their Standard settings and leaves detail enabled.
- **Result** — [`runs.csv`](runs.csv) contains 60 skip cases and 24 shader cases.
  The full benchmark contains 276 validated runs and 52,000 measured frames, excluding warm-up and the additional traced frames.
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

Flat-ground suppression changed the main pass by 11.24 ms on Radeon POLICE and 5.69 ms on Radeon LOCATION.
It exposes the sky and other draws that were hidden behind the ground.
The particle/smoke/rotor control skipped zero draws on POLICE and one draw per frame on LOCATION.
The sprite control skipped zero draws in both scenes.
The unskipped Radeon LOCATION main-pass controls varied from 52.34 to 55.15 ms.

| Shader test | POLICE Radeon | POLICE RTX | LOCATION Radeon | LOCATION RTX |
|---|---:|---:|---:|---:|
| Opaque fill, reduction as share of wall | 0.42% / 1.33% | 0.48% / 2.07% | 2.77% / 2.34% | 0.48% / 0.47% |
| Standard specialization, reduction as share of wall | 0.97% / 1.13% | −3.48% / 0.34% | −7.77% / 1.09% | −7.05% / 0.82% |

The opaque and specialization rewrites matched in both rounds.
POLICE Radeon specialization warm-up was about 4.0 s in both rounds, against 4.2 s for stock.
LOCATION specialization warm-up moved in opposite directions between rounds on both adapters.

- **Verdict** — Both rewrite ideas missed the two-round 5% threshold.
  The outline skips change coverage and leave state-setting calls in place, so they cannot resolve the gains from compact segments, fills-then-edges or screen-space outlines.
  These outline measurements belong with [#3600](https://github.com/neilsh/stunt-reel/issues/3600).
  Shared opaque depth has a prototype follow-up based on the two High + AO dusk depth budgets for LOCATION. [#3883](https://github.com/neilsh/stunt-reel/issues/3883).
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md).
