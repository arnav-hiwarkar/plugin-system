# R10 · Independent performance and QA check

> **Integrator note (Fable, 15 December 2026).** Task PQ1, Opus 5.5 High, last written 07:01 UTC. An independent
> check, not a measurement and not a lead position. Its verdicts are revise for D10, D04 sections 3 and 4, D14 and the
> runner memory model. Two findings change the [register](LIMITS.md): the five-frame UHD schedule in D14 fits the
> device cap only if taps read from workgroup memory are not counted, which is a ruling the owner or both leads must
> make (L-014); and the two times ceiling for custom kernels is already exceeded by the closest earlier figure
> (L-026). Astra, who wrote D10, answers in task A6.

15 December 2026 · task PQ1. Read at plugins-home `7c1762d`: QUALITY.md (section "Performance review packet"),
D10-evidence.md (whole), D04-contract.md sections 3 and 4, work/W09-runtime.md, work/M2-runtime.md,
work/BM1-benchmarks.md, docs/system/limits.md (sections 3 to 5) and docs/system/compute.md (section 14). Private
drafts, read-only and unversioned, as found on 15 December: C2 `D14-gpu-memory.md` and C1
`D13b-runtime-permissions.md`. Spot checks at EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f` and PhotoCraft
`f488dbacd4bb`. Independent check, not a lead position; nothing here is a measurement. No code ran, other than
a throwaway arithmetic and order-statistics script outside every repository.

Cell and claim labels: **P** a proposed target written by the authors · **E** an estimate or arithmetic in the
texts · **M** an isolated measurement (source and platform cited) · **A** absent · **—** not applicable.
Anything marked **R10-prop** is my proposal, not a team target.

## 0. Findings in brief

- Every arithmetic result in §1 (about 80) reproduces to the stated precision. None fails as arithmetic.
- Six results don't reproduce as *claims*, because their premise is wrong or not stated: the D13f "fits"
  verdict, the D13b T1 copy table against its own 18P, the D13b "M3 = 24% for a 4K frame" citation, the D13b
  "on-demand per frame is affordable" inference, the D13b p95/p99 decision rule at its sample size, and
  D10's custom ≤2× end-to-end ceiling against the only end-to-end-like measurement (2.544×).
- **D13f fits only under a reading of `device.texels` that limits.md does not give.** Limits counts "input
  texel visits ... including repeated taps". Under that text the shared-preload ledger becomes 1,907,712,000
  (search plus gather) or at least 373,248,000 (gather alone). Both are over 268,435,456.
- The hot-path table has 420 cells: 37 are not applicable and 383 apply. **149 of the 383 are absent
  (38.9%).** The only measurements are 21 Linux module-compile cells. None comes from macOS, an installed
  editor or a GPU.
- No text gives a measured host pipeline time, so the plugin's share of 41.67, 33.33 or 16.67 ms is unknown.
- Verdicts: D10 **revise** · D04 §3 **revise** · D04 §4 **accept as a hypothesis, revise one sentence** ·
  D14 **revise** · runner memory model (D13b §2.2 and §9) **revise**.

## 1. Recomputation

Constants: N = 3840 × 2160 = 8,294,400 px. H (RGBA16F) = 8N = 66,355,200 B = 63.28125 MiB.
F = P (RGBA32F) = 16N = 132,710,400 B = 126.5625 MiB. S = 16384² × 8 = 2,147,483,648 B = 2,048 MiB.
Cap = 2^28 = 268,435,456. MiB = 1,048,576 B.

### 1.1 D04 section 3 (all reproduce)

| Row | Recomputed | Status |
|---|---|---|
| 1 frame 16F / 32F | 66,355,200 B = 63.28125 MiB; 132,710,400 B = 126.5625 MiB | ok |
| 6 × 16F | 6 × 63.28125 = 379.6875 → 379.69 | ok |
| 6 × 32F | 759.375 → 759.38 | ok |
| 11 × 32F | 1,392.1875 MiB = 1.3596 GiB ("1.36 GiB") | ok |
| 12 × 32F | 1,518.75 MiB = 1.4832 GiB ("1.48 GiB") | ok |
| Tile set | (5 × 272² + 256²) × 16 = (369,920 + 65,536) × 16 = 6,967,296 B = 6.64453 MiB | ok |
| 6F + 4 sets | 759.375 + 26.578 = 785.953 | ok |
| + 4 staging sets | 785.953 + 26.578 = 812.531 | ok |
| Tiles | ceil(3840/256) × ceil(2160/256) = 15 × 9 = 135; last row 2160 − 8 × 256 = 112 px | ok |
| Direct 5-frame 3×3 | 5 × 9 × 8,294,400 = 373,248,000 > 268,435,456 (over by 104,812,544) | ok |
| 6 × 16F vs 256 MiB | 379.69 > 256 | ok |

Inputs not stated in D04 §3: the 8-pixel halo behind 272² (a 3×3 filter needs 1; D14 uses 2, giving 260²);
the four workers; why tiles are 32F while the six-plane row is 16F; and that the 12-plane row assumes W = 1.

### 1.2 D14 · D13f ledger rebuilt from its inputs

Stated inputs: 5 frames t−2…t+2, opaque RGBA16F, UHD, motion δ ∈ [−1,1]², 3×3 gather, 8×8 workgroups,
256² interiors with a 2-pixel halo (260²), CPU-backed inputs, one mapped output stage, no cache hits.

| Line | Calculation (mine) | D14 | Status |
|---|---|---:|---|
| Direct gather | 5 × 9 × N | 373,248,000 | ok |
| Direct search + gather | (5 t-cross + 4 × 9 × 5 + 45) = 230 × N | 1,907,712,000 | ok |
| Preload reach | δ ±1 plus tap ±1 = 2 → 8 + 4 = 12 | 12² | ok |
| Shared preload | 480 × 270 × 5 × 144 = 129,600 × 720 | 93,312,000 | ok |
| Upload copies | 5 × (3840 + 4 × 15) × (2160 + 4 × 9) = 5 × 3,900 × 2,196 | 42,822,000 | ok |
| Output stage | N | 8,294,400 | ok |
| Total | 93,312,000 + 42,822,000 + 8,294,400 | 144,428,400 | ok |
| Stress | + 42,822,000 + 8,294,400 | 195,544,800 | ok |
| Headroom | 268,435,456 − 144,428,400; − 195,544,800 | 124,007,056; 72,890,656 | ok |
| Lane loads | ceil(5 × 144 / 64) = ceil(11.25) | 12 | ok |
| Scratch | 5 × 144 × 16 B | 11,520 B | ok, but 16 B/texel for half input is unstated (8 B gives 5,760) |
| Weights | spatial sum 22; temporal sum 10; minor 1×8 − 2×2 = 4 | as stated | ok |
| Denominator | min 8 × 4 = 32 (centre always admitted); max 220 | [32, 220] | ok |
| Numerator, SAD | 220 × 1024 = 225,280; 5 × 2048 = 10,240 | as stated | ok |

**The premise fails, not the arithmetic.** limits.md §5 (`device.texels`): "input texel visits per placement step
... including repeated taps". compute.md line 431: "Include every plane, filter tap, halo and repeat. Count actual
lowered work". The ledger charges a texel once when it enters workgroup memory and charges the 180 search taps
and 45 gather taps per pixel nothing. It also counts buffer-to-texture copies and the output stage (writes and
copies, not input reads) as visits. That is conservative in one direction and lenient in the other. D14 flags
this ("If reviewers interpret the cap as charging each shared-array lookup ... even the 45 gather taps alone
fail") yet still says "fits". Under the text as written, the profile does not fit: 1,907,712,000 is 7.1 times
the cap. The fit needs an amendment to limits.md, which is an owner decision, not a derivation.

Backings and transfers (D14 B): 5 × 260² × 8 = 2,704,000; output 256² × 8 = 524,288; upload rows
260 × 8 = 2,080 → 2,304 (9 × 256), 5 × 260 × 2,304 = 2,995,200; mapped 256 × 2,048 = 524,288; uniform 256. The
13 backings total 6,748,032 B = 6.43542 MiB: ok. Transfers 42,822,000 × 8 = 342,576,000 B and N × 8 =
66,355,200 B: ok. Sum 408,931,200 B/frame. **E (mine)**: at 24, 30 and 60 fps that is 9.81, 12.27 and
24.54 GB/s of copy traffic before CPU fill and assembly. No text prices it in time.

### 1.3 D14 named backing, custody, PC, D13a, W09 (all reproduce)

2H 132,710,400; 3H 199,065,600 (189.84375); 2^28 − 3H = 69,369,856 (66.15625); 2H + 128 MiB = 266,928,128
(254.5625); 6H 398,131,200; 6H − 2^28 = 129,695,744 (123.6875); 6H + 128 MiB = 532,348,928 (507.6875); 6F
796,262,400; 2F 265,420,800, 2^28 − 2F = 3,014,656; 2S 4,294,967,296; 2S + 128 MiB = 4,429,185,024 (4,224);
helper 32 + 2 + 1 = 35 MiB = 36,700,160; cold single 4H 265,420,800, +H = 331,776,000 > 2^28; row 30,720 =
120 × 256; 11F 1,459,814,400; 12F 1,592,524,800; 768 MiB = 805,306,368; 805,306,368 − 6F = 9,043,968 (8.625);
5F + 768 MiB = 1,468,858,368 (1,400.8125); 6F + 768 MiB = 1,601,568,768 (1,527.375); band 8,388,608 / 16,384 =
512 rows, × 16 = 134,217,728; 2S + 4 MiB = 4,299,161,600 (4,100); 16384² × 16 = 4,294,967,296; 8H = 530,841,600
(506.25); 6F + 2 × 256² × 16 = 798,359,552 (761.375); 13F = 1,725,235,200 (1,645.3125); 13H = 862,617,600
(822.65625); 6F + 6,967,296 = 803,229,696 (766.0195); 6F + 128 MiB = 930,480,128 (887.375); 32H = 2,123,366,400
(2,025); 3 × 256² × 8 = 1,572,864; 8 × 7680 × 4320 = 265,420,800, ninth 298,598,400; 4 × 8192² = 2^28.
W09: 26,932,785 / 11,367,143 = 2.3694; 1.10 × 11,367,143 = 12,503,857.3; difference 14,428,927.7. All ok.

Not stated: the 768 MiB worker maximum (a choice); "one Wasm worker" in the PC rows; the fact that the
"ratio" for W09 M5 is a ratio of medians, not the paired median D10 requires.

### 1.4 D13b runner memory (section 9) and copies (section 2.2)

| Claim | Recomputed | Status |
|---|---|---|
| D04 12P | 5 host in + 1 host out + 6 linear = 12 × 126.5625 = 1,518.75 MiB | ok |
| T1 18P | 6 editor + 6 region + 6 linear = 18 × 126.5625 = 2,278.125 MiB | arithmetic ok |
| T2 7P | 5 region + 1 output window + 1 destination = 885.9375 MiB | arithmetic ok |
| W = 4 under T1 | 4 × 12P = 48P = 6,075 MiB (5.93 GiB), plus 6P editor | ok, inputs below |
| CoW | up to +5P per worker | ok |

Premises that fail or are unstated:
1. The §2.2 table counts T1 as 1 input copy, but 18P only arises if the producer writes an editor plane that is
   then copied into a region (§9 item 1). For n = 5 that is 2 × 5 + 2 = 12 plane copies, not 5 + 2 = 7. The table
   and the memory count describe different T1 schedules.
2. 7P assumes zero guest heap, zero CoW faults, a producer that writes straight into the regions, and a
   private CoW map of an XPC region that works on macOS. D13b marks the last one unverified (§2.1).
3. "Export runs several frames at once" and W = 4 are not in limits.md. At the default pool (RAM/4), 6,075 MiB
   needs at least 24 GiB of RAM before editor planes.
4. §2.2 cites "W09 M3 meas: copies = 24% of kernel" on a 4K-frame row. M3 staged one 272² tile in and one 256²
   tile out (1,183,744 B and 1,048,576 B) in one process on Linux. It is not a frame and not a runner.

### 1.5 D10 and D13b citations of earlier measurements

| Claim | Source value | Status |
|---|---|---|
| Glow 1.212× native | W09 M4 paired median 1.212×; ratio of medians 462,642 / 383,979 = 1.2049 | ok (paired) |
| Staging 24.116% | W09 M3 paired median | ok |
| PNG 1.393×, 2.142×; batch 1.228× | M2 G6, G7 | ok |
| Hand-fused 1.094×, tiled 1.707×, staged Wasm 2.544× | BM1 table rows G1a to G1c (measured in B2) | ok, source is B2 |
| Epoch over no checks 1.03×–1.52× | LUT 689,987 / 670,802 = 1.0286; box 339,136 / 222,687 = 1.5229 | ok (of medians) |
| Epoch 1.21× glow, 1.62× box | 1.2049; 339,136 / 209,660 = 1.6176 | ok |
| On-demand 21.6 µs, pooled 11.1 µs | W09 M2 21.643, 11.100 | ok |

Unreported in either text: W09's native LUT (899,335 ns) is slower than the unguarded Wasm LUT (670,802 ns),
which is 0.746× native. Native scalar branches are 0.897×. The epoch kernel is 0.767× native on LUT and 0.958×
on branches. A guarded Wasm kernel that beats "native" means those native controls were not full-vector optimal.
That weakens the 1.03× to 1.52× epoch range as evidence for or against a 10% promise.

## 2. Hot paths: routes by workload

Routes: **G** host-kernel graph (host inference service for row 6) · **S** validated shader · **W** custom
Wasm kernel in a runner · **N** native helper. The D13b draft reserves the `native` family and refuses to bind
it, while D14 and BM1 still price it.

### 2.0 Rows common to all seven workloads (each counted 7 times)

| Item | G | S | W | N |
|---|---|---|---|---|
| Process launch | A (plan is guest code) | A (plan is guest code) | P ≤300 ms first frame (D13b) | A |
| Module compile | M 38.6 ms cold (B2 G2a, Linux) | M 38.6 ms cold (B2 G2a) | M 38.6 ms; cached 1.575 ms | — |
| Shader compile | A | A | — | — |
| Over budget | P wait/refuse; 3 overruns pause | P same (D14 refusal text) | P same; kill after 500 ms | P same |
| Cancel latency | P p95 ≤10 ms (bench.stop) | A (submitted GPU work runs on) | P p99 ≤5 ms (D13b) | P p95 ≤10 ms |

The compile measurement is a 243,549 B module from B2, reported by BM1 on Linux x86. Its cached load fails
the 1 ms screen. "Over budget" combines D04 §3 (wait at admit, refuse with the needed number), D14 ("Waiting
for render memory" / "Over budget") and limits §3 (`call.overruns` = 3).

### 2.1 Interactive knob edit, one UHD frame (16F single per D14)

| Item | G | S | W | N |
|---|---|---|---|---|
| Native control | P fused native (D10) | P same shader, trusted | P full-vector native | P same body in process |
| p50 ceiling, n | P ≤1.10×, 3 × 32 pairs | P ≤1.10× pass + e2e | P ≤2× custom tier | P ≤1.10× (BM1 H) |
| p95 ceiling, n | P ≤1.10×, ≥400/side | P ≤1.10× (§1 rule) | P ≤2×, deadline binds | P p95 ratio (BM1 H) |
| p99 ceiling, n | A | A | A | A (metric only, BM1 N) |
| Copies/frame | E 0 boundary (D14) | E 1 up, 1 rb, 2 fills | E T1 3P · T2 1P | E 1 in + 1 snapshot |
| Process crossings | E ≥1 plan call (D04 §4) | E ≥1 plan call | P 1 call/frame/worker | A |
| Readbacks | E 0 | E 1 (CPU sink), P 0 resident | E 0 | E 0 |
| Peak live bytes | E 126.6 MiB (2H) | E 189.8 MiB dev (3H) | E 254.6 MiB (2H + 128) | E 161.6 MiB (2H + 35) |
| CPU/GPU overlap | A | A | A | A |
| Export throughput | — | — | — | — |

The 161.6 MiB figure is my sum of D14's 2H and its 35 MiB helper example.

### 2.2 Long five-frame temporal sequence (D13f profile, UHD)

| Item | G | S | W | N |
|---|---|---|---|---|
| Native control | P CPU oracle, no editor fx | P CPU oracle (D14) | P full-vector native | P same body in process |
| p50 ceiling, n | P ≤1.10×, 3 × 32 | P ≤1.10× | P ≤2× | P ≤1.10× |
| p95 ceiling, n | P ≤1.10×, ≥400 | P ≤1.10× | P ≤2× | P p95 ratio |
| p99 ceiling, n | A | A | A | A |
| Copies/frame | E 0 | E 5 up + 1 rb per tile | E 6 (D14) · T1 7–12 · T2 1 | E 5 in + 1 snapshot |
| Process crossings | E ≥1 plan call | E ≥1 plan call | P 1 call/frame/worker | A |
| Readbacks | E 0 | E 135 tile rb | E 0 CPU, 5 if GPU-held | E 0 CPU, 5 if GPU-held |
| Peak live bytes | E 379.7 16F / 759.4 32F | E 379.7 host + 6.4 dev | E 766–1,518.75 · T1 2,278 | E 6F > 512 MiB |
| CPU/GPU overlap | A | E none: 1 slot, 1 fence | A | A |
| Export throughput | A | A (409 MB moved/frame, E) | A | A |

### 2.3 Masked high-bit-depth image, PC (16K RGBA U16 dense per D14)

| Item | G | S | W | N |
|---|---|---|---|---|
| Native control | P masked Smart Filter (BM1) | P same (BM1 PC fixture) | P same | P same |
| p50 ceiling, n | P ≤1.10× | P ≤1.10× | P ≤2× | P ≤1.10× |
| p95 ceiling, n | P ≤1.10×, ≥400 | P ≤1.10× | P ≤2× | P p95 ratio |
| p99 ceiling, n | A | A | A | A |
| Copies/frame | E 0 | E 1 rb per band + map | E n + 1 per tile | E 1 in + 1 snapshot |
| Process crossings | E ≥1 plan call | E ≥1 plan call | P 1 call/worker | A |
| Readbacks | E 0 | E 1 per band (D14) | E 0 | E 0 |
| Peak live bytes | E 4,100 MiB (2S + 4) | E 2S > 2 GiB: cold fail | E 4,224 MiB (2S + 128) | E 2S + 35 MiB |
| CPU/GPU overlap | A | A | A | A |
| Export throughput | — | — | — | — |

### 2.4 GPU-resident effect chain (EC GpuFx, FC GPU chain)

| Item | G | S | W | N |
|---|---|---|---|---|
| Native control | P fused native | P same shader, device (BM1 G) | P full-vector native | P same body in process |
| p50 ceiling, n | P ≤1.10× | P ≤1.10× checked pass | P ≤2× | P ≤1.10× |
| p95 ceiling, n | P ≤1.10× | P ≤1.10× | P ≤2× | P p95 ratio |
| p99 ceiling, n | A | A | A | A |
| Copies/frame | E 0 resident | E 0 if usages match | E n rb + 1 up + n + 1 fills | E n rb + 1 up + bridge |
| Process crossings | E ≥1 plan call | E ≥1 plan call | P 1 call/frame/worker | A |
| Readbacks | P 0 resident (compute §14) | P 0 resident (D10) | E n per crossing | E n per crossing |
| Peak live bytes | E 2H dev, 3H with check | E 189.8 MiB with check | E + 1P rb buffer/plane | A |
| CPU/GPU overlap | A | A | A | A |
| Export throughput | — | — | — | — |

### 2.5 Memory-constrained fallback

| Item | G | S | W | N |
|---|---|---|---|---|
| Native control | A | A | A | A |
| p50 ceiling, n | A | A | A | A |
| p95 ceiling, n | A | A | A | A |
| p99 ceiling, n | A | A | A | A |
| Copies/frame | E 0, no GPU (D14) | E 5 up + 1 rb per tile | E n + 1 per tile | A |
| Process crossings | E ≥1 plan call | E ≥1 plan call | P 1 call/frame/worker | A |
| Readbacks | E 0 | E 1 per tile | E 0 | A |
| Peak live bytes | E 379.70 MiB (D14 CPU) | E 6H host + 6.44 MiB dev | E 6F + 6.64 MiB/worker | A |
| CPU/GPU overlap | A | E none (1 slot) | A | A |
| Export throughput | — | — | — | — |

No text names a control or a ceiling for the fallback itself. The route gates presumably apply, but nothing
says so.

### 2.6 Background model inference

| Item | G (host service) | S | W | N |
|---|---|---|---|---|
| Native control | P same model, trusted (D10) | P same model, trusted | P same model, trusted | P model + precision |
| p50 ceiling, n | P ≤1.10× completed set | A | A | P ≤1.10× (BM1 H) |
| p95 ceiling, n | P required, no value | A | A | A |
| p99 ceiling, n | A | A | A | A (no helper ceiling) |
| Copies/frame | A | A | A | A |
| Process crossings | E ≥1 plan call | E ≥1 plan call | P 1 call | A |
| Readbacks | A | A | A | A |
| Peak live bytes | A (weights uncounted) | A | A | A |
| CPU/GPU overlap | A | A | A | A |
| Export throughput | A | A | A | A |

### 2.7 Final export

| Item | G | S | W | N |
|---|---|---|---|---|
| Native control | P EC/FC glow writers (BM1) | P same | P same | P same |
| p50 ceiling, n | P ≤1.10× | P ≤1.10× | P ≤2× | P ≤1.10× |
| p95 ceiling, n | P ≤1.10× | P ≤1.10× | P ≤2× | P p95 ratio |
| p99 ceiling, n | A | A | A | A |
| Copies/frame | E 0 + 1 rb (FC GPU export) | E 1 rb + 1 materialise | E T1 / T2 per frame | E n + 1 snapshot |
| Process crossings | E ≥1 plan call | E ≥1 plan call | P 1 call/frame/worker | A |
| Readbacks | E 1/frame (GPU export) | E 1/frame | E 0 (CPU sink) | E 0 (CPU sink) |
| Peak live bytes | E 506.25 MiB (8H window) | E 506.25 MiB + device | E 6,075 MiB (T1, W = 4) | A |
| CPU/GPU overlap | A | A | A | A |
| Export throughput | A (D10 Job row only) | A | A | A |

### 2.8 Count (mechanical, from the tables above)

| Block | Cells | Not applicable | Applicable | Absent |
|---|---:|---:|---:|---:|
| 2.0 common rows × 7 workloads | 140 | 21 | 119 | 42 |
| 2.1 knob edit | 40 | 4 | 36 | 9 |
| 2.2 five-frame sequence | 40 | 0 | 40 | 12 |
| 2.3 PC masked high-bit-depth | 40 | 4 | 36 | 9 |
| 2.4 GPU-resident chain | 40 | 4 | 36 | 10 |
| 2.5 memory-constrained fallback | 40 | 4 | 36 | 23 |
| 2.6 background inference | 40 | 0 | 40 | 30 |
| 2.7 final export | 40 | 0 | 40 | 14 |
| **Total** | **420** | **37** | **383** | **149 (38.9%)** |

Of the 234 cells that are not absent, the only measurements (M) are the 21 module-compile cells (3 routes × 7
workloads, one Linux B2 module). Every other filled cell is a proposed target (P) or an estimate (E). Not one
cell holds a measurement on macOS, in an installed editor or on a GPU. All seven p99 rows are absent for every
route.

## 3. Frame budget

| Rate | Whole host | Measured host pipeline in the texts | Left for a plugin |
|---:|---:|---|---|
| 24 fps | 41.67 ms | **absent** | 41.67 − T_host, unknown |
| 30 fps | 33.33 ms | **absent** | 33.33 − T_host, unknown |
| 60 fps | 16.67 ms | **absent** | 16.67 − T_host, unknown |

No text measures a host pipeline time for EC, FC or PC. W09's "5% of 41.7 ms" is a screen share, not a remainder.
FilmCraft already counts exported frames (`crates/gpu/src/export_renderer.rs:59`, `add_frame` at :171 and :203,
at `9a5b06ca4b9f`), but no document quotes a time from it.

**E (mine), from stated isolated numbers on W09's Linux i5-8350U, one logical CPU, ×135 tiles:**

| Item per UHD frame | Serial | Ideal 4 workers | Share of 16.67 ms (4 workers) |
|---|---:|---:|---:|
| Pooled instance per tile (M2b) | 1.499 ms | 0.375 ms | 2.2% |
| Same at the 5% screen, 60 fps | limit 0.833 ms | — | M2b fails at 60 fps (1.499 > 0.833) |
| Native glow (M1) | 51.84 ms | 12.96 ms | 78% |
| Epoch glow (M1) | 62.46 ms | 15.62 ms | 94% |
| Staged epoch glow (M3 sum) | 73.84 ms | 18.46 ms | 111% |
| Dirty first touch, 128 MiB (M2c × 32) | 50.4 ms per worker | 50.4 ms | 302% |

Only M2b fits as a share; per tile at 60 fps the screen allows 6.17 µs against 11.1 µs measured. Even native
glow on that machine uses 78% of a 60 fps frame at UHD with perfect 4-way scaling, so "plugin time is what is
left" may leave nothing at 60 fps. The dirty-page row extrapolates M2c (1,575 µs per 4 MiB) linearly and is an
estimate. It contradicts D13b §1.2 "on-demand allocation is affordable".

**Missing input, and the experiment that supplies it (R10-prop "H0").** For each editor and the target Mac,
measure demand-to-presentation and demand-to-verified-sink for UHD preview at 24, 30 and 60 fps, and export,
with the slot bound to a host identity node through the same driver. Record per-stage wall time, CPU and GPU
busy intervals, queue depth and dropped frames. Use n ≥ 400 frames per side per batch, 3 batches, and an A/A
run first. T_host is then the paired p95 of the identity arm. Do not add the p95 of each stage to get it.

## 4. Statistical soundness of D10 §2

Order statistics (exact binomial, 95%; my script):

| n per side | Nearest-rank p95 | Beyond p95 | 95% range of the true level that rank estimates | p99 support |
|---:|---:|---:|---|---|
| 32 | rank 31 | 1.6 | p87.5 to p100 | none |
| 150 (D13b: 30 × 5) | rank 143 | 7.5 | p91.3 to p98.0 | none (1.5 beyond) |
| 400 | rank 380 | 20 | p92.75 to p97.0 | p98.0 to p99.75 (4 beyond) |
| 2,000 | rank 1,900 | 100 | p94.0 to p95.95 | p98.55 to p99.4 |
| 20,000 | — | 1,000 | p94.7 to p95.3 | p99.9: p99.855 to p99.94 |

- **32 pairs support a median only.** At n = 32 a "p95" is the second-highest value. D10 doesn't claim a p95
  from 32, but its §1 gates pair "median and p95" without saying that the p95 needs 12.5 times more frames.
- **What 400 buys depends on spread.** For a lognormal side with σ = 0.1, the p95 half-width per side is 2.1%
  and about 3.0% on the ratio. At σ = 0.2 it is 4.3% and 6.2%; at σ = 0.3, 6.6% and 9.4%. A 10% margin is
  resolvable at n = 400 only when frame times vary by about 20% or less. UHD frames with decode and GPU waits
  can vary more. R10-prop: require the per-batch p95 confidence interval on the ratio to lie below 1.10.
- **Independence.** 400 consecutive frames from one process are autocorrelated (thermal state, caches,
  scheduler). compute §14 separates "paired trials" from "raw event count" but gives no effective sample size.
  R10-prop: block bootstrap by pair and require 400 per side *within* the independent unit count.
- **Pairing.** It helps medians, but tails are compared unpaired: one quantile per side. So pairing doesn't
  narrow the tail interval. D13b §7 compares V2 p95 with V1 p95 at n = 150. That supports neither a 1.05×
  nor a 1.15× decision.
- **A/A.** compute §14 takes the noise floor as the largest absolute A/A difference across batches. With three
  batches the expected maximum |N(0, σ)| is 1.33σ, and its 5th to 95th percentile spans 0.48σ to 2.39σ: a
  five-fold spread from one calibration. A floor from a noisy A/A can make every result "inside noise", so
  nothing ever fails. R10-prop: report A/A σ and refuse to calibrate if the floor exceeds a third of the
  10% margin.
- **Percentiles from different samples.** D10 and QUALITY both forbid adding them. D14 and D13b obey that
  rule. Nobody yet defines how a frame p95 *is* formed (it needs the whole-frame clock).
- **Warm-up.** 8 pairs can't reach thermal steady state on a fanless or thin laptop, where throttling sets in
  after tens of seconds to minutes (not from the texts; no Mac thermal data exists in them). Alternating AB
  and BA removes linear drift from medians but not from absolute deadlines. D10 says "match ... power", W09
  ran with intel_pstate powersave and sibling load, and no protocol names AC versus battery, Low Power Mode,
  core class (Apple P versus E cores and QoS) or a sustained soak. R10-prop: record power source, thermal
  pressure level and core class per batch; run a sustained 10-minute arm for export.
- **"Every batch must pass".** With three batches and a batch-level standard deviation s on the ratio, the
  false-reject rate for a candidate truly below 1.10 is 1 − Φ((1.10 − r)/s)³:

| True ratio r | s = 0.02 | s = 0.03 | s = 0.05 |
|---:|---:|---:|---:|
| 1.00 | 0.0% | 0.1% | 6.7% |
| 1.05 | 1.9% | 13.7% | 40.4% |
| 1.08 | 40.4% | 58.2% | 71.8% |

The rule is conservative by design, but at realistic noise it makes the gate effectively about 1.03 to 1.05.
Nobody states that. The "1.10" margin itself is borrowed: BM1 H says "The 10% margin borrows sensitivity
from compute:1645, which defines regression only". It isn't derived from perception or feasibility.

## 5. Contradictions

1. **D10 1.10× for shared routes against the measurements.** W09 M5 measured the unfused graph at 2.369×,
   B2 the tiled graph at 1.707× and the full graph at 2.389×, all on Linux. Only a hand-fused recipe passed,
   at 1.094×, which is 0.6% inside the gate on one machine. A host-kernel graph meets 1.10× only if fusion
   becomes mandatory. D10 lists that only as a conditional design change ("result 1"). W09 glow at 1.212× is a
   custom route, so it doesn't bear on 1.10×, but it shows the guard alone costs 20%.
2. **D10's custom ≤2× end-to-end ceiling against epoch and staging.** Box with epoch is 1.618× native
   (in-cache). Adding M3's 24.1% staging gives about 2.0×. B2's staged Wasm was 2.544× and its calls 1.839×
   against a fused control. The only end-to-end-like custom figure already fails ≤2×. D10 calls 2× a
   "proposed" end-to-end ceiling while compute's `bench.guarded` 2× is an *in-cache kernel* gate. The texts
   use the same number for two different measurements.
3. **Runner and graph or shader routes.** D04 §4: "their **planning is guest code** and is charged to this
   choice too". D13b §7 fallback (1): "graph and shader routes are host code and unaffected". They conflict.
   With planning in a runner, each evaluation pays at least one crossing, and a cold runner pays launch and
   compile (A). W09's 9.004 ns plan time was measured in-process and cannot be carried over.
4. **Runner copy counts against in-process.** No text says "equal" literally. D13b §2.2 says T2 (1P) beats
   in-process staged (2P), and §9 says 7P is "below D04's in-process figure". Both compare the runner's best
   case with in-process *staged*. The in-process best case is 0 boundary copies with a direct producer and a
   synchronous loan (D14 copy derivation; BM1 "Desktop direct producer or consumer ... 0"). The runner's floor
   is 1, because its output must be snapshotted (D13b §2.1, native §5). A runner can't reach in-process copy
   counts. It can only approach in-process *staged*.
5. **D13b decision rule against D10 D13b.** Both use 1.05× on custom warm p95. D13b adds a 1.15× flip and an
   export-only middle band, while D10 says "try bounded batching once ... otherwise withhold". D13b runs a
   stand-in harness ("not the real editors"); D10's arms are the unchanged signed editor. Samples differ too:
   D13b uses 30 frames × 5 rounds, D10 uses 3 × 32 pairs and 400 per side for p95.
6. **Fresh instance per call.** D13b §1.2 says on-demand per frame is affordable, citing M2's 21.6 µs. M2c
   measured 1,575 µs for 4 MiB of dirty pages. A runner call touching 128 MiB scales to about 50 ms (E).
   D13b T2's `with_host_memory` also forbids pooling (D13b §2.1), and pooling was the only M2 pass.
7. **D13f fits against limits.md.** See §1.2. D04 §3 says smaller tiles "do not reset that cap". D14's preload
   ledger lowers the count through reuse within a workgroup, which limits.md §5 allows only as "Charge shared
   work once", and that sentence is about shared work within an evaluation, not about repeated taps.
8. **Halo.** D04 uses 272² (halo 8), D14 uses 260² (halo 2), and D13b's experiment uses halo 8. The tile
   payloads differ by (272² − 260²) / 260² = 9.4% per input.
9. **Inference ceilings.** D10 asks for ≤1.10× on completed sets, while BM1 N says "No separate helper latency
   ceiling". D04 says the kit counts model weights; no text gives a number.
10. **Evidence platform.** D10 §4 calls the measurements "isolated Linux results", yet D13b and D14 use them to
    argue for macOS placement and copy costs (§2.2 "meas"). The target is macOS arm64, and nothing has been
    measured there.

## 6. Cheapest way to pass each gate while slow or wrong, and the tightening

Each line: gate · cheapest false pass · tightening (R10-prop).

- **≤1.10× graph** · Control is unfused or scalar, so the ratio looks good (W09 LUT native was slower than Wasm) ·
  *Control is the shipping editor path at shipping flags; report absolute ms; require control ≤ best known native*.
- **≤1.10× shader** · Pipeline or shader cache warm; compile outside the clock · *Cold arm with emptied caches;
  record cache key state; time first validated pixel*.
- **Zero readbacks** · Readback moved after the clock stops, or a fence not awaited · *Clock stops at verified
  consumption after fence signal; counters from the driver layer*.
- **≤2× custom** · 256² in-cache case passes; UHD with dirty scratch fails · *Score only end-to-end UHD with dirty
  scratch, five inputs, real sink*.
- **p95** · Tail pooled across batches, or 400 correlated frames from one process · *p95 per batch; effective n by
  block bootstrap; CI below the gate*.
- **Every batch passes** · Retry until three passes; drop "noisy" batches · *Predeclare batches; keep all; count
  retries as failures*.
- **A/A noise** · Noisy A/A widens the floor so nothing fails · *Cap floor at a third of the margin; else reject the
  bench host*.
- **Deadline** · Ratio passes at 24 fps while 60 fps drops · *Each rate separately; drops and misses in the
  denominator*.
- **Copy counts** · Count bulk copies only; skip mapped-to-owned and validation scans · *Per-edge counters in the
  allocator; bytes moved, not copies named*.
- **Peak bytes** · Editor RSS only; runner and GPU missing; shared pages counted once · *Physical footprint of both
  processes plus device allocation, sampled at fences*.
- **`device.texels`** · Count preload, not taps (D13f) · *Settle the clause in limits.md before any profile is
  offered*.
- **Cancel latency** · Time to reply, not to release; GPU work runs on · *Cancel to last worker release and last
  fence; report max*.
- **Cold start** · Prewarmed runner at document open hides launch · *Cold arm: no runner, no compiled cache, fresh
  boot of the editor*.
- **Planning ≤1 ms** · Plan timed in-process (9 ns) · *Plan through the real runner channel, cold and warm*.
- **Correctness** · Fast but wrong output, or a cache hit counted as compute · *Changing seeded inputs; output
  digest checked inside the run; no-op plugin control must fail*.
- **Thermal** · Short burst on a cool laptop on AC power · *Sustained arm; record power source, thermal pressure and
  core class*.

## 7. Verdicts

- **D10 §1 table, §2 protocol** · **Revise.** Name both 2× gates, require fusion or withdraw graph 1.10×, state
  frame-p95 formation, add CI rule. *Deciding experiment:* A/A on the target Mac, installed editor, UHD knob edit, 3
  batches × ≥400 frames per side: gives the batch σ that sets the real false-reject rate at 1.10×.
- **D10 D13b plan** · **Revise.** Reconcile with the C1 rule; set n ≥ 400 per side for p95. *Deciding experiment:*
  Signed runner on the target Mac: identity copy and box at UHD, V1 against V2, 3 × 400 frames, cancel to release.
- **D04 §3** · **Revise.** Subtotals are right; add W, transport, halo and the `device.texels` reading. *Deciding
  experiment:* five-frame 32F export at W = 1 and W = 4, in-process and runner T1: physical footprint of both
  processes against 12P, 18P and 48P.
- **D04 §4** · **Accept (b) as a hypothesis only.** Keep "planning is guest code"; strike D13b's "unaffected"
 . *Deciding experiment:* planner round trip through a signed runner, cold and warm, against in-process, n ≥ 400.
- **D14 A (D13f)** · **Revise.** Arithmetic correct; "fits" depends on a reading limits.md does not give. *Deciding
  experiment:* no experiment decides it: an owner ruling on taps from workgroup memory. Then time the 135-slot
  schedule on the Mac GPU.
- **D14 B** · **Revise.** Correct sums; add time for 409 MB per frame of copies and the serial single fence
 . *Deciding experiment:* D14-T1 on the target Mac at UHD: per-frame time with 1 slot against 2 slots.
- **Runner memory D13b §2.2, §9** · **Revise.** 18/12/7 reproduce, but T1's copy table conflicts with 18P, and T2
  rests on unverified CoW. *Deciding experiment:* map an XPC shared region copy-on-write into a custom linear memory;
  run one UHD tile-list call; measure footprint and 128 MiB first touch.

**Three numbers the design depends on that nobody has measured:**

1. **T_host**: the host pipeline p95 per UHD frame, without a plugin, in each editor on the target Mac. Every
   plugin budget at 24, 30 and 60 fps is that number subtracted from the frame. (Experiment H0, §3.)
2. **Runner overhead per frame on signed macOS arm64**: crossing plus staging plus first touch for one UHD
   tile-list call, V2 or V3 against V1. It decides option (b) and whether a custom tier is interactive.
3. **Batch-to-batch σ of the p95 ratio on the target Mac** (A/A). It decides whether a 1.10× gate is even
   resolvable, and what the "every batch passes" rule really demands.

Runner-up: the `device.texels` calibration (D14-T3), which has no measured provenance.
