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
  The separate `--calls` run counted 1,554 `setPipeline` calls per POLICE frame and 3,017 per LOCATION 1300 frame on both adapters.
  The outline control suppressed 1,543 and 3,033 draws per frame in those two scenes, with the pipeline-setting calls still in place.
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
  Each cell below gives the main-pass reduction in ms.

  | Outline group | POLICE Radeon | POLICE RTX | LOCATION Radeon | LOCATION RTX |
  |---|---:|---:|---:|---:|
  | Ground | 6.22 | 0.38 | 8.07 | 0.93 |
  | Streamed | 0.61 | −0.15 | 0.10 | 0.05 |
  | Instanced | 5.12 | 0.05 | 23.00 | 0.68 |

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
