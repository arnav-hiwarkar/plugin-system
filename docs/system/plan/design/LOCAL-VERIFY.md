# EffectCraft local optical comparison

15 December 2026 · Apple M5, 24 GiB, macOS 27.2.1, arm64. All timings come from one Mac. No builds or other benchmark sessions ran concurrently. These are samples from synthetic charts, with one process per case at each resolution.

## What ran

* [EffectCraft 0.26.0](https://github.com/storytold/effectcraft/releases/tag/v0.26.0), the official stable macOS universal CLI at the time of the run. SHA-256 of the published ZIP verified as `07bab56824ada3801cefee396beb901b275196fcbe9da80dc967744dc1703a90`. The installed app was untouched.
* The official CLI loaded only [CRTCraft 1.0.0](https://plugincraft.vercel.app/plugins/crtcraft-30f695) and [GlowCraft 1.0.1](https://plugincraft.vercel.app/plugins/glowcraft-ccbf4c) into throwaway processes. Both reported API 1. The two import-free modules matched the reviewed inputs. No JSX, installs or persistent approvals. Each CLI ran inside a deny-by-default sandbox with local fixture and system reads, private output and profile directories, and no network.
* Website archive digests were `fe9e2239b0b6dee596b13274d0c8346a1d9729fee6f363290973a70cd8f1aad5` for CRT and `00dd4c4ea977b20021755d36b362d5c5945a5f843eeb2c51f1140eccb9d4a3c1` for Glow. Module SHA-256 values were `c432e99c1c5d54dd588651106900ccb7e791a73362346ba10e6d1adb88e98444` and `88a5f23d7275f68dae56b75cf49e154387534c7681e16618247ee787b8d7a3a7`.
* Local EffectCraft 0.26.0 used the dev build, kit `7be6982` and editor `0154e085c` for the first pass. The editor's optimized render profile and opt-level 3 overrides for craft-field, craft-plugin-lab and craft-pixel-gpu were enabled. Both processes had four Rayon threads. Local projects stored a reviewed native Optical Stack. No legacy loader ran in the local build.
* One 24 fps, 8-bit non-linear composition per resolution, a solid with a gradient ramp and checkerboard, frame zero, scale one, opaque PNG output. 1080 means 1920 × 1080 and 2160 means 3840 × 2160. Each local fixture imported one explicitly named example Off, enabled only the selected synthetic layer, compared a repeated private preview, applied, undid, redid and reopened the native project with no package in the session. This exercises the engine. It does not verify a human consent click.

## Matching and limits

The two effect-off images match byte for byte at both resolutions. All 26 local package outputs and all eight website outputs changed pixels. Each produced one identical PNG across four same-frame saves. None of the four effect pairs matches pixel for pixel. Keep the following controls and algorithm differences with any performance results.

* **LinePair.** CRTCraft scanlines 55, grid 3, noise, sharpness, glow, glitches, TV borders, curvature, vignette, chroma, flicker and grain size off. Other website controls at defaults. The local recipe uses a two-pixel pitch at 55% scan, zero grille and split. The original has its own style processing and sampling.
* **LumaVeil.** GlowCraft glow mode 1, blend mode 1, radius 12, exposure 1, threshold 50, smooth 0, scene gamma 1 and intensity 100. Other controls at defaults. Local threshold 0.5, radius 12, hard knee and unit gain use a linear-light rolling box. Matching these settings does not reproduce the original light response.
* **Airwave and SoftPrism.** Stress workloads alongside the two originals at defaults. The local CRT chain lacks the full TV distortion and noise model. The four-level local bloom differs in radius, tone and falloff. These have no matched speed ratio.
* **Other examples.** Standalone local checks only. The same synthetic chart does not measure real footage, decoding, motion, playback, GPU throughput or interactive latency.

## Original and local outputs

Mean absolute error, root mean square error and peak error compare the original to the first local build on decoded 8-bit RGB. Units are channel values from 0 to 255. No rescaling or alpha matching. The second local build is checked separately below.

| Height | Example | Mean absolute | RMS | Peak | Pixels differing |
|---:|---|---:|---:|---:|---:|
| 1080 | Airwave | 60.67 | 79.04 | 251 | 2,073,600 |
| 1080 | LinePair | 23.39 | 29.66 | 80 | 2,073,600 |
| 1080 | LumaVeil | 38.00 | 44.91 | 89 | 2,073,430 |
| 1080 | Off | 0.00 | 0.00 | 0 | 0 |
| 1080 | SoftPrism | 18.90 | 21.72 | 47 | 2,073,600 |
| 2160 | Airwave | 56.91 | 76.49 | 251 | 8,294,389 |
| 2160 | LinePair | 22.42 | 29.60 | 76 | 6,912,000 |
| 2160 | LumaVeil | 33.68 | 43.26 | 89 | 7,960,739 |
| 2160 | Off | 0.00 | 0.00 | 0 | 0 |
| 2160 | SoftPrism | 20.04 | 23.09 | 52 | 8,294,400 |

## Same-frame output with and without cache reuse

Times in milliseconds. First measures a fresh process through the first PNG timestamp. The official process loads the website module, applies it and sets controls. The local process opens a previously baked project. Startup differs, and OS caches were not flushed. Repeated saves are the median interval across the next three outputs, including PNG encoding and writes. The fresh column is a separate four-save session that clears the editor memory cache between saves and reports the median of those three intervals. Peak RSS in MiB is for the first session from macOS time -l. Empty cells indicate unmeasured runs. The unusually high initial local Off time is retained. Same-frame cache hits cannot stand in for effect throughput.

| Height | Process | Example | First | Repeated | Fresh | Peak RSS |
|---:|---|---|---:|---:|---:|---:|
| 1080 | Official | Off | 96.29 | 8.74 | 13.23 | 90.5 |
| 1080 | Local A | Off | 2231.74 | 25.80 | 31.15 | 104.4 |
| 1080 | Local B | Off | 49.22 | 26.95 | 30.54 | 104.5 |
| 1080 | Official | LinePair | 1208.33 | 9.78 | 1163.73 | 220.4 |
| 1080 | Local A | LinePair | 178.63 | 36.99 | 163.61 | 136.8 |
| 1080 | Local B | LinePair | 89.78 | 37.93 | 73.36 | 137.1 |
| 1080 | Official | LumaVeil | 11574.86 | 14.05 | 11558.57 | 345.0 |
| 1080 | Local A | LumaVeil | 213.84 | 64.55 | 195.2 | 137.8 |
| 1080 | Local B | LumaVeil | 131.70 | 73.14 | 116.11 | 138.2 |
| 1080 | Official | Airwave | 4171.84 | 16.42 |  | 244.9 |
| 1080 | Local A | Airwave | 210.31 | 48.85 |  | 137.6 |
| 1080 | Local B | Airwave | 123.69 | 53.01 |  | 138.0 |
| 1080 | Official | SoftPrism | 11892.39 | 16.06 |  | 344.1 |
| 1080 | Local A | SoftPrism | 228.77 | 54.11 |  | 137.5 |
| 1080 | Local B | SoftPrism | 144.69 | 59.79 |  | 137.9 |
| 2160 | Official | Off | 54.53 | 19.02 | 38.46 | 304.1 |
| 2160 | Local A | Off | 116.32 | 75.58 | 98.34 | 318.1 |
| 2160 | Local B | Off | 122.30 | 75.68 | 97.93 | 318.4 |
| 2160 | Official | LinePair | 4700.32 | 23.88 | 4713.78 | 814.1 |
| 2160 | Local A | LinePair | 646.89 | 121.84 | 623.93 | 446.1 |
| 2160 | Local B | LinePair | 287.18 | 122.05 | 263.3 | 446.5 |
| 2160 | Official | LumaVeil | 16890.12 | 33.97 | 16304.08 | 852.9 |
| 2160 | Local A | LumaVeil | 690.88 | 133.23 | 661.03 | 448.0 |
| 2160 | Local B | LumaVeil | 339.20 | 144.56 | 317.75 | 448.4 |
| 2160 | Official | Airwave | 16793.17 | 57.38 |  | 895.9 |
| 2160 | Local A | Airwave | 738.20 | 138.66 |  | 448.9 |
| 2160 | Local B | Airwave | 386.28 | 152.12 |  | 449.4 |
| 2160 | Official | SoftPrism | 17429.35 | 43.33 |  | 847.0 |
| 2160 | Local A | SoftPrism | 863.44 | 167.90 |  | 452.4 |
| 2160 | Local B | SoftPrism | 474.76 | 178.77 |  | 452.8 |

## Local transfer optimization

A uses the serial transfer. B uses editor `d2333aa0b` and the existing EffectCraft worker pool for decoding and encoding at 65,536 pixels and above. Kit 3f07cfe processes the private decoded allocation in place. Both use the same original input, working-space conversion, CPU optical kernels and cancellation rules. The native CLI bench command at time 0 and scale 1 captured five uncached CPU renders per case. Medians in milliseconds exclude startup and PNG output. The official CLI can run this command on the effect-off chart only because it loads the modules in a separate session. Those controls were 6.25 ms and 23.78 ms.

| Example | 1080 A | 1080 B | 2160 A | 2160 B |
|---|---:|---:|---:|---:|
| Off | 6.52 | 8.03 | 25.34 | 26.57 |
| LinePair | 127.46 | 36.32 | 504.84 | 150.13 |
| LumaVeil | 134.31 | 44.10 | 537.38 | 184.23 |
| Airwave | 145.00 | 57.00 | 582.81 | 229.65 |
| SoftPrism | 159.76 | 69.59 | 640.51 | 286.39 |
| ColdPress | 161.44 | 72.78 | 640.52 | 290.57 |
| Chisel | 146.86 | 59.37 | 588.17 | 231.99 |

## Additional local fixtures

Each A/B pair produced identical PNG bytes at both resolutions, including the effect-off controls and the 13 recipes. The following unpaired examples report local B only. The change column is mean absolute RGB byte difference from the corresponding local Off image.

| Height | Example | First ms | Repeated ms | Peak MiB | Change |
|---:|---|---:|---:|---:|---:|
| 1080 | Afterlight | 132.75 | 72.06 | 138.3 | 6.34 |
| 1080 | Chisel | 129.74 | 58.74 | 138.0 | 16.37 |
| 1080 | ColdPress | 159.10 | 73.51 | 138.6 | 34.74 |
| 1080 | Etch | 85.32 | 29.06 | 136.6 | 9.85 |
| 1080 | Halation | 148.11 | 72.12 | 139.0 | 10.03 |
| 1080 | LightMap | 137.06 | 57.63 | 137.9 | 23.60 |
| 1080 | Nightwire | 263.98 | 189.13 | 159.3 | 35.67 |
| 1080 | Phosphor | 231.05 | 171.08 | 157.3 | 22.95 |
| 1080 | Scanline | 191.50 | 141.15 | 155.5 | 25.06 |
| 2160 | Afterlight | 340.24 | 144.70 | 448.6 | 5.41 |
| 2160 | Chisel | 377.74 | 132.06 | 448.0 | 10.39 |
| 2160 | ColdPress | 513.69 | 208.08 | 458.5 | 22.00 |
| 2160 | Etch | 263.99 | 79.18 | 445.2 | 5.01 |
| 2160 | Halation | 431.60 | 168.52 | 451.9 | 9.07 |
| 2160 | LightMap | 460.14 | 184.97 | 450.7 | 13.38 |
| 2160 | Nightwire | 991.16 | 733.75 | 526.5 | 25.17 |
| 2160 | Phosphor | 841.92 | 638.85 | 519.8 | 21.43 |
| 2160 | Scanline | 707.23 | 541.23 | 513.8 | 25.06 |

## Interpretation and files

The optimized transfer reduced each of the six measured effect medians at both sizes. At 4K the Off control rose by 1.23 ms. Local PNG cache hits were slower than the official binary. Different build profiles, startup paths and visuals prevent attributing a timing ratio to the plugin system alone. Even the fastest measured local 4K effect remains above a 24 fps frame budget of 41.7 ms. Recheck animated input, real footage and memory pressure before choosing a playback path.

The local Mac directory `/tmp/craft-phase1-1444.gQtWpP/matrices` holds the matching inputs and outputs. Use `measured1-results.json` for all 38 original sessions, `fresh1-results.json` for memory purges, `perf1-*.bench` and `perf2-*.bench` for renderer breakdowns, and `measured2-*.metrics`, `fresh2-*.metrics` and `after.log` for updated byte checks. These are temporary local files. No third-party modules or application binaries are checked into this repository. The 26 project fixtures contain native data only.

## 22:48 UTC · line screen and soft glow

Kit `d866b4e`, editor `7716cef21`, same local B build settings and unchanged chart projects. Each case again had one identical PNG across four saves, and both Off images matched the original host exactly. Every local project survived the private preview, one edit, Undo, Redo and native reopen sequence. The first column of timings excludes PNG encoding. The next two include it. RSS is for the four-save process.

| Height | Local case | Uncached median ms | First ms | Warm ms | Peak MiB |
|---|---|---:|---:|---:|---:|
| 1080 | Off | 8.57 | 46.09 | 24.88 | 104.55 |
| 1080 | Telecast | 36.05 | 83.65 | 33.11 | 136.88 |
| 1080 | Radiance | 55.31 | 155.50 | 85.52 | 140.89 |
| 1080 | Monitor | 44.62 | 156.27 | 97.81 | 141.92 |
| 1080 | Twilight | 61.58 | 133.93 | 58.39 | 138.02 |
| 2160 | Off | 26.07 | 120.55 | 76.43 | 318.27 |
| 2160 | Telecast | 149.91 | 277.80 | 106.45 | 445.84 |
| 2160 | Radiance | 228.94 | 403.75 | 160.69 | 450.30 |
| 2160 | Monitor | 184.87 | 452.78 | 254.98 | 466.00 |
| 2160 | Twilight | 250.15 | 524.05 | 262.09 | 470.38 |

Telecast uses 360 lines, 0.495 depth and 1.04 gain. Radiance uses a radius-12 tent, 0.214041 linear threshold and 0.85 gain. Compare to the original subset settings above. These recipes were adjusted after looking at this chart. The figures measure that fit only. Monitor and Twilight are standalone.

| Height | Local / original settings | Mean absolute byte error | RMS | Max | Changed pixels |
|---|---|---:|---:|---:|---:|
| 1080 | Telecast / CRT LinePair | 1.54 | 1.98 | 5 | 1,854,720 |
| 2160 | Telecast / CRT LinePair | 1.30 | 1.77 | 4 | 6,614,399 |
| 1080 | Radiance / Glow LumaVeil | 14.59 | 19.51 | 81 | 2,073,175 |
| 2160 | Radiance / Glow LumaVeil | 11.53 | 16.75 | 80 | 7,971,174 |

At a private 384-pixel preview width Telecast matched the CPU exactly on GPU. All six glow comparisons fell back to CPU at peak differences of 1.192–2.384 × 10⁻⁷ in linear values before Strength. All eight adopted previews matched the CPU bytes. Studio's separate RGB8 samples matched for all four. See `v3-results.json`, `v3-preview.tsv`, `perf3-*.bench` and `measured3-*.metrics` in the same temporary directory.

## Diffusion on the original chart

Kit `efe7337`, EffectCraft `f6cd54347`, same host profile as the previous local measurements. Aureole uses perceptual diffusion at radius 12, threshold 0.5 and gain 2. Firelight stacks two linear passes. Four saves per case produced identical bytes. Both Off images matched the official CLI. The First and Warm columns include PNG encoding and use the same method as above.

| Height | Local case | Uncached median ms | First ms | Warm ms | Peak MiB |
|---|---|---:|---:|---:|---:|
| 1080 | Off | 8.35 | 46.16 | 24.97 | 104.55 |
| 1080 | Aureole | 71.82 | 165.36 | 78.55 | 140.70 |
| 1080 | Firelight | 70.74 | 143.75 | 57.66 | 138.11 |
| 2160 | Off | 26.18 | 122.11 | 76.42 | 318.42 |
| 2160 | Aureole | 292.15 | 508.94 | 203.62 | 456.09 |
| 2160 | Firelight | 290.74 | 511.01 | 205.34 | 463.38 |

| Height | Local / original settings | Mean absolute byte error | RMS | Max | Changed pixels |
|---|---|---:|---:|---:|---:|
| 1080 | Aureole / Glow LumaVeil | 0.372 | 0.735 | 19 | 943,333 |
| 2160 | Aureole / Glow LumaVeil | 0.322 | 0.684 | 20 | 3,234,266 |

These errors describe a chart used to select the response. The different colors and checker sizes in the next experiment were held out. Firelight has no matched original. The 384-pixel editor comparisons all retained CPU results. Peak linear differences before Strength were 1.431 × 10⁻⁶ for Aureole and 3.576 × 10⁻⁷ for Firelight. Studio independently matched its 15 RGB8 examples across CPU and GPU after sharing the transfer table. See `v4-results.json`, `v4-preview.tsv`, `perf4-*.bench` and `measured4-*.metrics` in the same temporary location.

## Second chart with settings frozen

Kit `09c8ac8`, EffectCraft `643c216fd`, same official host and plugins. A cool radial ramp and narrow blue checks replace the warm gradient and white squares. Settings were frozen before creating the second input. The two hosts agreed exactly with effects off. There was one distinct frame across four PNG saves in each of the 12 sessions. The original modules ran only in the restricted official CLI.

| Height | Local / original subset | Mean absolute byte error | RMS | Max | Changed pixels |
|---|---|---:|---:|---:|---:|
| 1080 | Aureole / Glow LumaVeil | 0.227 | 0.635 | 6 | 430,460 |
| 2160 | Aureole / Glow LumaVeil | 0.142 | 0.482 | 8 | 1,275,999 |
| 1080 | Telecast / CRT LinePair | 0.856 | 1.230 | 5 | 1,675,006 |
| 2160 | Telecast / CRT LinePair | 0.816 | 1.234 | 4 | 5,371,311 |

| Height | Host | Case | First ms | Warm ms | Peak MiB |
|---|---|---|---:|---:|---:|
| 1080 | Official | Off | 118.80 | 12.98 | 91.3 |
| 1080 | Official | LinePair | 1254.50 | 14.10 | 221.2 |
| 1080 | Official | LumaVeil | 5694.22 | 13.96 | 342.8 |
| 1080 | Local | Off | 2325.63 | 49.96 | 105.4 |
| 1080 | Local | Telecast | 108.05 | 57.99 | 138.0 |
| 1080 | Local | Aureole | 140.42 | 58.33 | 138.7 |
| 2160 | Official | Off | 69.11 | 32.20 | 307.6 |
| 2160 | Official | LinePair | 4845.62 | 35.32 | 818.7 |
| 2160 | Official | LumaVeil | 10916.53 | 35.51 | 844.9 |
| 2160 | Local | Off | 191.58 | 153.24 | 321.7 |
| 2160 | Local | Telecast | 329.54 | 169.55 | 450.8 |
| 2160 | Local | Aureole | 455.88 | 174.11 | 454.2 |

First includes process startup, any module load and PNG output. The first local Off run was an outlier after rebuilding the binary. Warm measures repeat saves of the same frame. These observations do not establish a playback speedup or equivalence on footage. Neither package reproduces all settings of the original. See `holdout.log`, `holdout-results.json` and `hold-*.metrics` in the temporary directory.

## Shared diffusion on four CPU workers

Compare EffectCraft `643c216fd` (kit `09c8ac8`) with `96602e531` (kit `e0ed960`) on the original chart. Both CLIs used identical development and kernel optimization flags and four Rayon workers. Three independent CLI processes per case and build ran five uncached frames each. The process order alternated. Columns show the median of three frame medians and the median peak process RSS. No encoding in this timing. Each new four-save series matched the original serial PNG hash. An independent kit test compares every float bit, including fractional alpha, signed and HDR values and partial bands.

| Height | Case | Serial ms | Parallel ms | Serial MiB | Parallel MiB |
|---|---|---:|---:|---:|---:|
| 1080 | Off | 6.47 | 8.08 | 94.38 | 94.39 |
| 1080 | Aureole | 71.83 | 52.54 | 128.03 | 128.14 |
| 1080 | Firelight | 71.01 | 59.30 | 127.91 | 128.09 |
| 2160 | Off | 26.03 | 26.00 | 284.23 | 284.20 |
| 2160 | Aureole | 296.45 | 212.72 | 415.31 | 415.39 |
| 2160 | Firelight | 300.21 | 245.83 | 415.23 | 415.38 |

The two effects had lower medians. The 1080 Off control varied by 1.61 ms between builds. None of these effects achieved 24 fps at native resolution. The kit schedules independent rows and the final transfer in batches up to 65,536 pixels, preserving vertical recurrence order and scratch limits. This experiment measures EffectCraft only. See `sweep-comparison.json`, `sweep-*.bench` and `sweep-*.metrics` in the temporary directory.

## Lens and grain · 15 December 23:42 UTC

Mac local EffectCraft a664b0d72 with 0bb467b kit. Same chart, same development build flags, no simultaneous builds. Four independent optics workloads. No website counterpart was measured here. Each uncached value is the median of five renders at scale 1. First and warm saves include PNG encoding in a separate process. Peak is process memory in that save run. Every repeat gave one output digest per case. Off decoded identically to the stable Off chart. All eight active outputs differed from Off.

| Height | Case | Uncached ms | First PNG ms | Warm PNG ms | Peak MiB |
|---|---|---:|---:|---:|---:|
| 1080 | Off | 8.09 | 47.96 | 25.73 | 104.45 |
| 1080 | Porthole | 62.95 | 122.85 | 44.92 | 137.20 |
| 1080 | SilverDust | 37.94 | 116.39 | 63.92 | 140.44 |
| 1080 | Glasshouse | 81.84 | 216.37 | 121.79 | 154.56 |
| 1080 | Darkroom | 60.78 | 165.09 | 91.09 | 142.14 |
| 2160 | Off | 26.06 | 122.15 | 76.79 | 318.23 |
| 2160 | Porthole | 260.26 | 423.40 | 134.23 | 446.64 |
| 2160 | SilverDust | 155.16 | 407.28 | 229.25 | 472.95 |
| 2160 | Glasshouse | 334.91 | 781.76 | 427.67 | 503.84 |
| 2160 | Darkroom | 246.11 | 578.24 | 315.74 | 482.55 |

Separate private previews verified Apply, undo, redo and project reopening. All eight float comparisons retained the CPU result. The largest absolute difference before Strength was 4.172e-7. Studio's signed odd-size tiles also kept CPU in six comparisons, with peak 1.907e-6. RGB8 comparison can report a match when float results differ. No claim of GPU acceleration for these native renders. Local raw measurements are under matrices/v5-results.json and matrices/v5-preview.tsv in the scratch directory above.

## Parallel lens and grain · 23:50 UTC

EffectCraft a664b0d72 against 8bbb9da2a. Both use the same toolchain, dev flags and four Rayon workers. Only the Lens and Grain schedule changed from kit 0bb467b to 4e632c7. Three pairs of processes alternated first position by round and resolution on each saved project. Each value is the median across the three process medians of five uncached scale-one renders. Memory is the median process peak for these renders. The additional save run matched the earlier PNG SHA-256 for every case. The raw data is in matrices/bands-comparison.json.

| Height | Case | Earlier ms | Banded ms | Earlier MiB | Banded MiB |
|---|---|---:|---:|---:|---:|
| 1080 | Off | 6.61 | 6.63 | 94.42 | 94.16 |
| 1080 | Porthole | 62.71 | 44.81 | 126.45 | 127.25 |
| 1080 | SilverDust | 38.68 | 37.76 | 126.41 | 126.20 |
| 1080 | Glasshouse | 82.61 | 63.24 | 128.41 | 128.20 |
| 1080 | Darkroom | 62.64 | 60.71 | 128.25 | 128.11 |
| 2160 | Off | 26.42 | 26.08 | 284.28 | 283.98 |
| 2160 | Porthole | 261.65 | 184.54 | 411.30 | 412.02 |
| 2160 | SilverDust | 160.35 | 152.16 | 411.08 | 410.97 |
| 2160 | Glasshouse | 340.39 | 263.18 | 415.72 | 416.53 |
| 2160 | Darkroom | 252.63 | 249.64 | 415.56 | 415.30 |

The largest reductions were on the lens workloads. Small differences on grain and Off could reflect run variance. Only SilverDust at 1080 came in below 41.67 ms among active cases. An uncached synthetic frame alone cannot establish playback rate.

## 16 December · gradient contours and the final transfer comparison

These runs use the same Apple M5 and local EffectCraft 0.26.0 dev profile as the other paired CLI runs. The previous revision is d84ba011b with kit 46ee405. The final revision is 178a694cb with kit bc3b24d. Both have the contour pass. This comparison measures local changes only. The editor CLI was built alongside the GPU-enabled desktop. The uncached CPU composition benchmark uses four Rayon workers and one frame, at time zero, scale one.

The title control TypeOff shows editable text. Cutline follows its alpha contour. The chart control Off has the ramp and checkerboard. Textured adds a SilverDust optical stack before a second TraceLight stack on that chart. Linear cases use a separate project with sRGB working space and linearization switched on, still at 8 bits per channel. They do not measure HDR playback.

### Gradient frames before the transfer change

The separate save command starts a process and writes four PNGs. First includes process startup. Warm is the median interval between subsequent writes of that same frame, which can include cache reuse. Peak includes the save process. The author-combined Grit example is separate from the 123 packaged templates.

| Height | Project | First ms | Warm ms | Peak MiB | Pixels changed vs control |
|---|---|---:|---:|---:|---:|
| 1080 | Off | 46.62 | 25.65 | 104.3 | 0 |
| 1080 | TraceLight | 85.44 | 27.98 | 136.5 | 2,073,600 |
| 1080 | NeonWeave | 212.44 | 120.33 | 143.2 | 2,073,600 |
| 1080 | Grit | 172.87 | 95.84 | 144.0 | 2,073,449 |
| 1080 | TypeOff | 45.67 | 25.26 | 119.3 | 0 |
| 1080 | Cutline | 74.89 | 28.86 | 187.0 | 131,038 |
| 2160 | Off | 122.01 | 76.98 | 318.2 | 0 |
| 2160 | TraceLight | 264.86 | 78.62 | 445.2 | 8,294,400 |
| 2160 | NeonWeave | 776.27 | 443.55 | 493.8 | 8,294,400 |
| 2160 | Grit | 572.97 | 307.64 | 481.2 | 8,289,842 |
| 2160 | TypeOff | 113.25 | 83.55 | 378.9 | 0 |
| 2160 | Cutline | 219.63 | 93.26 | 638.9 | 507,834 |

### Final paired frame timings

The initial attempt to combine input reads, decoding and validation made encoded Porthole slower at 4K, from 191.37 to 204.02 ms. A second trial kept the indexed reader for linear inputs and restored row conversion for encoded inputs. The final encoded path reuses a conversion only within runs of up to 16 pixels that match bit for bit, including signed zero. Timing a chart with many flat patches favors that shortcut. The title and grain cases check two other patterns.

Three paired processes alternate order by cycle and resolution. Each time is the median of the three process medians of five uncached full-frame renders. Each memory figure is the median of three process peaks. Each save column comes from a separate four-PNG process. No other builds or benchmark workloads ran concurrently.

| Height | Project | Prior ms | Final ms | Prior MiB | Final MiB | First save ms | Warm save ms |
|---|---|---:|---:|---:|---:|---:|---:|
| 1080 | LinearOff | 24.40 | 23.19 | 94.47 | 94.23 | 62.44 | 40.64 |
| 1080 | LinearTraceLight | 33.81 | 32.26 | 126.44 | 126.28 | 75.36 | 45.06 |
| 1080 | LinearSilverDust | 28.51 | 27.07 | 126.53 | 126.34 | 105.44 | 78.19 |
| 1080 | Textured | 75.24 | 68.58 | 126.59 | 126.39 | 149.03 | 63.68 |
| 1080 | Off | 6.54 | 6.67 | 94.45 | 94.16 | 46.45 | 25.80 |
| 1080 | Porthole | 46.49 | 36.43 | 127.58 | 127.33 | 100.18 | 44.95 |
| 1080 | SilverDust | 38.68 | 28.95 | 126.58 | 126.28 | 108.20 | 62.84 |
| 1080 | TraceLight | 44.06 | 34.56 | 126.50 | 126.20 | 77.10 | 27.89 |
| 1080 | NeonWeave | 86.65 | 74.74 | 128.30 | 128.00 | 205.39 | 117.72 |
| 1080 | Grit | 64.31 | 54.59 | 128.45 | 128.30 | 168.70 | 95.45 |
| 1080 | TypeOff | 5.87 | 6.03 | 109.23 | 109.20 | 46.42 | 24.91 |
| 1080 | Cutline | 28.64 | 30.69 | 176.92 | 176.86 | 76.52 | 29.06 |
| 1080 | Glasshouse | 66.37 | 55.37 | 128.45 | 128.23 | 192.20 | 120.25 |
| 1080 | Darkroom | 64.19 | 53.04 | 128.36 | 128.12 | 153.95 | 87.98 |
| 2160 | LinearOff | 95.38 | 96.22 | 284.36 | 284.08 | 185.63 | 148.24 |
| 2160 | LinearTraceLight | 141.21 | 132.43 | 411.20 | 411.14 | 234.80 | 155.68 |
| 2160 | LinearSilverDust | 116.84 | 111.60 | 411.36 | 411.16 | 375.86 | 297.89 |
| 2160 | Textured | 318.29 | 281.61 | 411.36 | 411.12 | 522.89 | 222.52 |
| 2160 | Off | 27.17 | 27.03 | 284.28 | 283.98 | 124.74 | 77.49 |
| 2160 | Porthole | 195.08 | 157.17 | 412.34 | 412.08 | 339.16 | 132.63 |
| 2160 | SilverDust | 159.89 | 119.18 | 411.31 | 411.03 | 368.36 | 230.20 |
| 2160 | TraceLight | 181.11 | 115.14 | 411.23 | 411.02 | 227.54 | 84.72 |
| 2160 | NeonWeave | 341.47 | 299.77 | 415.56 | 415.30 | 766.98 | 440.39 |
| 2160 | Grit | 268.94 | 225.32 | 416.81 | 417.52 | 562.70 | 306.20 |
| 2160 | TypeOff | 14.51 | 14.74 | 344.23 | 344.03 | 113.19 | 83.09 |
| 2160 | Cutline | 104.93 | 110.60 | 604.06 | 603.98 | 226.18 | 93.13 |
| 2160 | Glasshouse | 271.75 | 229.65 | 416.77 | 416.59 | 683.30 | 424.26 |
| 2160 | Darkroom | 254.83 | 213.61 | 415.62 | 415.39 | 560.96 | 307.45 |

Every final PNG hash matched the earlier full-resolution fixture. Both linear and textured projects have prior-build reference renders. For older charts the reference is the saved v5 or v6 fixture. Most active cases were faster. Cutline went from 28.64 to 30.69 ms at 1080p and 104.93 to 110.60 ms at 4K. Its transparent title has the largest 4K process peak, about 604 MiB. Profile sparse alpha and per-pixel validation separately before changing this path again. No active 4K case fits 41.67 ms. A repeated still does not establish playback speed.

The final local CLI replayed Off, Aureole and Telecast on the second chart at both sizes. All six matched the earlier local PNG hashes. This preserves the reported errors against the frozen official results without rerunning the third-party modules. Both Off controls matched exactly. The two optical recreations remain approximations. No website binary was used for the gradient outline, motion or simulation cases.

The Mac [measurement folder](../../../../../phase1-local/measurements) has the raw data. See indexed-comparison.json for the rejected attempt, linear-comparison.json for the intermediate path, flat-comparison.json for the final paired runs, final-saves.json for process startup and output and final-holdout.json for the second chart. The [interactive comparison](../../../../../phase1-local/results.html) shows the encoded projects. The GPU preview probes are separate. Small float differences triggered CPU fallback on the v6 gradient probes. No throughput credit goes to a discarded candidate.
