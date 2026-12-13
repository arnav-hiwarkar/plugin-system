# RB63 · MaterialCraft MN112 round 3, independent recomputation

**Reject MG1 and MG2.** Every number I was asked to check reproduces exactly. That covers both sinks' phase minima, the 16.5× resampling margin, cases 6 and 7 and the (1,0) endpoint. The case 6 witness survives every pinned downscale phase. But case 7's ladder fails to catch two kinds of weight-key cache that serve planes more than 1e−5 off on credited inputs. The first keeps one entry per placement and rounds the key to 1e−3; that is the brief's own C1 key. The second rounds the key to 5e−5 or finer. A five-step ladder catches every key I tried, with either cache shape (finding 1). Separately, draws 7 and 8 do not appear in the report, although it says all eight are printed (finding 2).

**Scope · 13 December 2026, 19:57–20:10 UTC.** plugins-home at `9d159d9`. `tools/xtask/target/debug/xtask joins docs --hash materialcraft MN112 docs/system/plan/work/P12-materialcraft-gates` printed `401d830f1b2cc796`, which matches the manifest ([gates-materialcraft.tsv](P12-materialcraft-gates/gates-materialcraft.tsv)). I read the row ([materialcraft.tsv:40](P12-materialcraft-gates/materialcraft.tsv#L40)) and wrote my probe before reading `~/.cache/p12c-1213/`. I took draws 1–6 from [report.md:204–251](P12-materialcraft-gates/report.md#L204). I looked at `~/.cache/p12c-1213/run-all.txt` (SHA-256 `3a0133ab…2147`, matching the report) only after that, to get draws 7 and 8. Host facts come from source reads at plugins-materialcraft `66008fcf601f` with `git --no-lazy-fetch show`. Nothing ran in MaterialCraft.

## Probe

- **Source:** `~/.cache/rb63-1213/probe/src/main.rs`, SHA-256 `b5652d25d0f48aef7066aecb7f1128f83646e723a704902cffb1bcf7197ed745`. It is dependency-free Rust and has no comments (`grep -c //` prints 0).
- **Build:** `TMPDIR=~/.cache/rb63-1213/tmp CARGO_TARGET_DIR=~/.cache/rb63-1213/target cargo build --release -j 3 --offline`.
- **Modes:**
  - `rb63probe all` (18 s, output `~/.cache/rb63-1213/run-all.txt`, SHA-256 `346995ce…9a2c`).
  - `rb63probe gate7 [no-third]`.
  - `rb63probe fine`.
  - `rb63probe proposed` (output `~/.cache/rb63-1213/proposed.txt`).
- **Reference:** the row's f64 formula at the current S, using the recorded f32 values. The phase step is `pA − (k·aA)/S` evaluated in f32. A second pass also stores every input plane as f32.

### Draws: every writer figure reproduces (measured)

| Figure | Writer | RB63 | Where |
|---|---:|---:|---|
| Preview phase minimum, draw 1 | 2.663230528e−4 | **2.663230528e−4** | state 1111110, k −1, x 124 |
| Preview phase minimum, draw 2 | 2.648783445e−4 | **2.648783445e−4** | state 0010110, k −1, x 5 |
| Bake phase minimum, draw 1 | 1.732380e−4 (state 1001101, −1 px) | **1.732380469e−4**, state 1001101, k −1 | bake S 128/256 |
| Smallest resampling margin, all four downscale phases plus box, both directions | 3.307649e−4, draw 6 | **3.307649e−4**, draw 6 | bake, down, reconnect and exchange applied, nearest (1,0), on D. 3.307649e−4 / 2e−5 = 16.5 |
| Draw 1 resampling margin, round 3 rule | 1.664525e−3 | 1.664525e−3 | |
| Upscale-only margins, draws 1 and 2 | 1.470523e−2, 1.428333e−2 | 1.470523e−2, 1.428333e−2 | |
| Phase minima, draws 3–6 (round-2 print) | 1.915575e−4 (3, bake), 8.294431e−5 (4, bake), 1.898710e−4 (5, preview), 7.398039e−5 (6, bake) | identical, same state and step | |
| Draws 7 and 8 (run-all.txt only) | preview 6.387047e−5 (7), bake 6.440385e−5 (8). Resampling 1.090806e−3, 1.395204e−3 | identical | |

Every phase and resampling minimum on all eight draws is above 2e−5 on both sinks (`probe result: PASS`). Storing the input planes as f32 moves the phase minima by at most 1.4e−8 (draw 8 preview 9.442091e−5 against 9.443459e−5). So the row's f32 phase-step rule is what pins the 10-digit figures, and the stored-input variant does not change any decision.

### Cases (measured unless marked)

- **Case 6, near tolerance.** In my host f32 model the pixel processor gives 1.499999962e−5 left of S/2 (c1, bits `0x377ba882`). N copies it exactly under all seven f32 operation orders I tried. D4 goes through the pinned Switch code (ops.rs:369–387: flush, multiply, fused multiply-add) and is off by at most 3.7e−9. Both witnesses lie strictly inside (1e−5, 2e−5) at S 64 and 128. A guest that flushes N misses by 1.500e−5, and a writer that flushes D4 misses by 1.499e−5.
  - **Note on D4's value, not a fault.** D4 is 1.500546932e−5 when c2 is the nearest f32 to the real number −1/6 + 2e−5 (the writer's figure). It is 1.4994e−5 (host f32 1.4990568e−5) when the processor evaluates −1/6 + 2e−5 in f32 (bits `0xbe2aa56d`). Both are inside the band, and the row compares against the captured inputs, so either reading passes.
- **Hard counterexample, case 6 under resampling.** The witness survives.
  - The bake never resamples G4. Export sets `graph.size` on a temporary copy, and every node in G4 has the default size mode (`RelativeToInput`; generators fall back to the graph size, core/src/size_mode.rs:6–14). Output nodes become `RelativeToParent` (material_options.rs:91–112). So the pixel processor is re-evaluated at 128. The source read is `source`; I did not run it.
  - Under the row's pinned convention, the four nearest downscale phases and the box mean, from 128 to 64, all return N = 1.4999999621e−5 and D4 = 1.4990568161e−5 at the witness pixels. Both halves are constant, and S/2 is even, so each 2×2 source block lies inside one half. Nearest upscale also preserves the witness.
  - Bilinear upscale would cross the boundary (N −4.17e−2). It is neither a host operation nor applied to G4, so it does not bear on feasibility.
  - Nothing near the witness is subnormal in f32, so the host's subnormal flushes (input_resize.rs PatternBackground, the Switch `flush_subnormal`) do not touch it.
- **Case 3 at (1,0) and (0,1).** All seven IEEE f32 orders return port A, or port B, bit-exactly for inputs in {−0.5, 1.5}. The R1 shortcut (B whenever either weight is zero) misses by 2. The writer's C2 (return A when wB is exactly 0, else blend) misses by 0.
  - **C2 argument checked; it holds.** With wB = 0 (or −0) and a positive total, wA·A/wA = A, so A is the correct answer on every legal input and C2 is a correct implementation.
  - **Note (hypothesis).** WGSL allows `x/y` an error of 2.5 ULP. A conforming GPU could return 1/1 = 0.99999988, which gives N = 1.49999976 at A = 1.5. That is within 1e−5, but not "exactly". Real `rcp(1)` is exact, so I do not count this as infeasible. "Within 1e−5" would still fail R1, which misses by 2, so the word "exactly" buys nothing.
- **Case 7, weight ladder.** f32(0.25025) = `0x3e8020c5`, f32(0.25125) = `0x3e80a3d7`, f32(0.2503) = `0x3e802752`. The references at A = 1.5, B = −0.5 differ pairwise by 1.4977e−3, 7.4927e−5 and 1.4228e−3, which matches the writer's 7.492652662e−5. With retained entries, keys rounded to 0.01 or 0.005 fail at 0.25125, and keys rounded to 1e−3 (round or floor), binary16, bfloat16, 5e−4, 2.5e−4, 2e−4 or 1e−4 fail at 0.2503.
- **Falsifiable test from the brief.** `rb63probe gate7` exits 0: the exact-key host passes and the 1e−3 cache is caught at 0.2503. `rb63probe gate7 no-third` exits 1: with the third step removed, the 1e−3 cache passes. So the third step is what catches C1, in the retained-cache shape.

## Findings

### 1. Case 7 misses a 1e−3 key in a one-entry cache, and every key finer than 1e−4 (decision-changing)

The ladder catches a coarse key only when two requested weights collide while the first one's entry is still cached. Two plausible caches avoid that (`rb63probe proposed`):

- **One entry per placement.** Step 0.25125 evicts the 0.25025 entry before 0.2503 arrives. This shape lets the 1e−3, binary16, bfloat16 and 1e−4 keys through. The brief's C1 is one of them. The walk cannot catch them either, because its weight values are at least 0.05 apart.
- **Finer grids.** A key rounded to 5e−5, 1e−5 or 1e−6, or a reuse when |Δw| < 2e−5, does not collide on the ladder at all.

These are wrong implementations, not uncredited errors. The row credits weights in [0,1] with a positive total. On those inputs, `rb63probe fine` gives:

- 5e−5 key, wA 0.25 → 0.25002 at wB 0.75: the plane is off by 2.9995e−5.
- 1e−5 key, wA 0.01 → 0.010004 at wB 0.01: the plane is off by 1.9996e−4.
- |Δw| < 2e−5 reuse: the plane is off by 2.85e−5.

All of these exceed the 1e−5 tolerance. Yet the row's null says "one whose key rounds a weight reuses a plane with other weight bits in case 7".

**Fix (one sentence).** In case 7, set wA in this order: f32(0.25025), f32(0.2503), the next two f32 values above f32(0.2503) (`0x3e802753`, `0x3e802754`), then f32(0.25125). After each set, require a fresh dispatch whose receipt carries exactly the requested bits.

The ulp steps change the reference by only about 1e−7, so they are decided by the receipt-bits rule the row already holds, not by the plane comparison. With this order, every key in the table is caught in both cache shapes: 0.01, 0.005, 1e−3 (round and floor), binary16, bfloat16, 1e−4, 5e−5, 1e−5, 1e−6, and |Δw| < 2e−5 or < 1e−7 (`rb63probe proposed` exits 0). The reason is that any grid coarser than one ulp puts at least one adjacent pair of the three consecutive values in the same cell. Under X70 (4), this is also a cache tier (one entry per placement against retained entries) that the row must name.

### 2. Draws 7 and 8 cannot be replayed from the report

[report.md:38](P12-materialcraft-gates/report.md#L38) says the eight draws "are printed in full in the round-2 section below". That section ([report.md:204–251](P12-materialcraft-gates/report.md#L204)) prints only draws 1–6. Yet the round-3 margin table ([report.md:40–53](P12-materialcraft-gates/report.md#L40)) cites draw 7 for the output-change, node-change and preview phase minima, and draw 8 for the bake phase minimum. Their values appear only in scratch `~/.cache/p12c-1213/run-all.txt:55–71`. From that file they reproduce exactly (table above).

**Fix.** Print the draw 7 and draw 8 blocks from run-all.txt:55–71 in the report.

## What I did not verify

- **No host ran.** No MaterialCraft cook, export, EXR decode, GPU dispatch, kit cache, route trace or receipt ran. The cache shapes in finding 1 are models (`hypothesis` for the host's actual shape; the clean kit has no MN112 cache).
- **Not recomputed:** the 1,024-transition output and node changes, the quantizer, clamp and reduced-writer guests, the third-value and path-step margins, and case 8. I did not rerun the writer's 34 implementations.
- **Case 8 (source read only):** N2, a second placement fed twice from D, is legal as far as the graph model goes. Its route evidence is an RN1 obligation that has not been built.

Verdict MN112: reject 401d830f1b2cc796
