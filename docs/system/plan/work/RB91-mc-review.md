# RB91 · MaterialCraft MN112 round 4

**I found no passing wrong implementation outside the row's declared residuals.** RB62's three findings and RB63's ladder finding are closed. Draws 7 and 8 are printed. The earlier closures are kept. The one-ulp weight case has a named runner witness. It is not credited without one. Four new mutants pass, and each sits inside a residual the row declares. Under the X70 stop condition they go to the catalogue without a new round (section 5). The seed is feasible on paper. The bypass cost is not measured.

**Scope, 13 December 2026, 20:25–20:45 UTC.** At plugins-home `fb209cb`, and again at `c1da98275c7d`, `tools/xtask/target/debug/xtask joins docs --hash materialcraft MN112 docs/system/plan/work/P12-materialcraft-gates` printed `ce17b55c2be46448`. Both manifest lines bind that hash. I read the row ([materialcraft.tsv:40](P12-materialcraft-gates/materialcraft.tsv#L40)) and wrote down my own findings before opening [report.md](P12-materialcraft-gates/report.md). I did not read RB92. Source claims cite `plugins-materialcraft@66008fcf601f` and come from `git --no-lazy-fetch show`. Nothing ran in MaterialCraft.

**Probe (measured).** `~/.cache/rb91-1213/probe/src/main.rs` (SHA-256 `deeab333…d447`) is dependency-free Rust and has no comments (`grep -c //` prints 0). I built it with `cargo build --release -j 3 --offline`, with `TMPDIR` and `CARGO_TARGET_DIR` under `~/.cache/rb91-1213/`. It ran in 0.09 s. Its output is `~/.cache/rb91-1213/run.txt` (SHA-256 `86fcc297…a68f`). It models keys, pair sets, resampling and fixed-plate magnitudes in f64 and f32. It does not model any host.

## 1. The three wrong implementations in the brief

### 1.1 Key enumeration: closed (enumeration plus one general rule)

| Key or policy | Result and deciding clause |
|---|---|
| All 150,036 rules from the writer (10,000 decimal steps × 5 arithmetic paths × 3 roundings, plus 10 binary grids and binary16 and bfloat16 × 3 roundings) | **Fail at every LRU capacity from 1 to 8 (measured: 0 escapes).** 145,388 rules collide on the first edit. Times three capacities, that is 436,164, the writer's figure. Case 7: "each new value dispatches on first delivery", plus the predecessor-word check. |
| **General rule (measured, and stronger than the writer's).** Take any non-decreasing per-port key. If it does not give three distinct keys on the words `0x3e802752`, `0x3e802753` and `0x3e802754`, two adjacent requests collide. Adjacent in the ladder, this is caught at every capacity of 1 or more. | Among the 150,036 rules, none gives three distinct keys. In a scan of floor grids, the coarsest step that does is 5.15e−8. A reuse under that step is at most 7.7e−8 off at \|B−A\| = 2, which is below the 1e−5 tolerance. So every monotone per-port quantizer is either caught or numerically harmless. |
| LRU with capacity 3 to 6, or above 7 | **Fail.** Each enumerated key has an adjacent collision. The previous entry is always the most recent one in any LRU. Measured: 0 escapes at capacities 3 to 8. |
| Key that rounds only one port | **Fail.** The A ladder and the B ladder each vary one port with the other fixed at 0.75 (case 7). |
| Key that hashes the JSON text of the weight | **Exact, so not a fault.** `core/src/value.rs:103–122` narrows `as_f64()` to f32. Shortest round-trip text is injective on f32 values. |
| Key on the f32 normalized share t | **Fail on the A ladder.** All three consecutive words map to t = `0x3f3ff142` (measured). The B ladder alone misses the f64-rounded variant. |
| Key on the ratio wA/wB, in f32 or f64 | **Escapes both ladders (measured).** It is not wrong in value: the normalized mean depends only on the ratio. The only defect is lineage. A hit would carry other weight bits. The row declares "Other key reductions and replacement policies are uncredited". This goes to the catalogue (section 5). |

### 1.2 Geometry: closed for the credited extents

- **Sizes that are not powers of two cannot be reached.** `engine/src/graph_cmds.rs:149–162` stores the graph size as a log2 exponent. The row credits preview 64/128 and bake 128/256 only.
- **Downscale phase only on bake.** The bake does not resample G1–G4. `material_options.rs:91–112` resizes a temporary copy and cooks it again. A wrong bake that renders at twice the size and box-filters down fails at the kinks of T in case 2 and in the held G2 walk.
  - Case 10's fixed admission reproduces exactly (measured). Minimum gap on preview: N 3.90625e−3, D 2.9296875e−3. On bake: N 9.765625e−4, D 7.32421875e−4. This covers nearest and bilinear upscale, both nearest downscale phases on the varying axis, and box. Reflection leaves T(16u)² unchanged, because T is even and has period 1.
- **Last column on preview but interior on bake.** The flat G4 plates put ±1.5e−5 on every pixel at each credited extent and on both producers. So any flush tied to a position fails on N's own plate or on D4's.
  - A fault tied to a position and also to a value band misses the δ-net. The δ-net covers only x ≤ 61 and y ≤ 37. The row declares this residual: "off-slice joint triggers … are uncredited".
  - For bands wider than about 1e−3, G2's last column covers N in [5.6e−4, 1] on every draw. So those faults fail anyway.
- **Transforms.** The orientations permute whole pixel centres exactly, and the source is built in the new coordinates. The reference values are therefore permuted copies, and the admission margins do not change (6.387047203e−5, as RB62 and RB63 replayed). This is paper reasoning plus their replay. I did not rerun the draws.

### 1.3 Underflow and small totals: closed, except one exact code the row declares

- **f64 computed from the f32-narrowed JSON number.** This is not a fault. The runner supplies exact f32 values widened to JSON. `value.rs:105` narrows with `x as f32`, which is the identity on those values. So the "original words" and the narrowed words are the same.
- **The 2⁻¹⁴⁸ boundary is covered.** I rebuilt case 9's set. It has **6,426** pairs, **2,187** of them below a total of 0.125 (measured, matching the writer). It includes (2⁻¹⁴⁹, 0) in both orders, (2⁻¹⁴⁹, 2⁻¹⁴⁸) and (2⁻¹⁴⁹, 2⁻¹⁴⁹).
  - An f32 multiply-first guest fails the flat 0.25 at 140 pairs.
  - A monotone refusal threshold above 2⁻¹⁴⁹ refuses (2⁻¹⁴⁹, 0).
  - A host that flushes subnormal weights refuses (2⁻¹⁴⁹, 2⁻¹⁴⁹).
- **A negative-zero weight is never sampled (measured).** The pinned host accepts −0. `x as f32` keeps the sign, and `node_cmds.rs:185–209` applies no range clamp.
  - A guest that refuses a weight with the sign bit set (`is_sign_negative`) fails at (−0, 1), where the reference selects B.
  - A host that tests the zero total by bits fails at (−0, −0). It returns NaN where a refusal is required.
  - The row declares this: "unsampled exact codes are uncredited except for the explicit endpoint … checks", and its endpoint checks use +0. This goes to the catalogue.

## 2. The hard counterexample: the one-ulp gap of 4.467667047e−8

**The case has a witness. It rests on observations that RN2 lists as Blocked for this app, so it stays under two reviews. That is how the row states it.**

- **The gap reproduces (measured).** It is 4.4676673e−8 between adjacent words at \|B−A\| = 2, on both ladders. No plane comparison can see a gap 224 times smaller than 1e−5. The returned-plane hash cannot see it either on gpu-plan.
  - On the A ladder, the device argument f32(t) is `0x3f3ff142` for all three consecutive words (measured).
  - The input bytes are also identical. So a correct device produces identical bytes three times.
  - On the B ladder the device words differ: `0x3e801d7b`, `0x3e801d7c` and `0x3e801d7d`.
- **What a correct host must produce.** Case 7 requires "each new value dispatches on first delivery". The held custody clause binds "actual dispatch, cold fill, lookup, return and each use … with … arguments". X69's [`obs.route_trace@1`](RN2-runner-contract.md#L36) records "the executable and entry actually invoked, arguments … per occurrence" and distinguishes "a Wasm plan builder … and device execution".
  - So a correct host must show the runner three entry invocations, each carrying its own words. On gpu-plan this is the plan builder's invocation, because the device invocations look the same.
- **How a mutant hit fails.** [`obs.handoff@1`](RN2-runner-contract.md#L34) requires "an observed lookup, fill and use with the exact eligible predecessor". The runner recorded that predecessor's entry arguments as the neighbouring word, so the hit fails.
  - Host-issued receipts do not decide this: "A label has no evidentiary force".
- **Status.** RN2 marks MaterialCraft [#4 (route) and #5 (route and handoff on hits)](RN2-runner-contract.md#L103) as **Blocked**. Only #26 holds. The row says "These controls stay under two reviews pending a live reference and historical-fault test", which matches X70 (5).
- **Wording nit, not decision-changing.** Case 7 says the finer keys are exercised "through receipt bits". It should name the runner-recorded entry arguments: obs.route_trace@1 on each dispatch and obs.handoff@1 on the hit's predecessor. On gpu-plan it should name the plan-builder occurrence, since the device's f32(t) cannot separate the A-ladder words.

## 3. Closures of RB62 and RB63

| Finding | Status | Deciding clause or measurement |
|---|---|---|
| RB62 §1, a 0.0005 key with f32 division and ties to even | **Closed** | f32(0.25027) is followed immediately by f32(0.25032). They share key 501 and are caught at every capacity (included in the 0-escape count). |
| RB62 §2, a flush at x = S−16 | **Closed** | The flat G4 plates put each sign of ±1.5e−5 on every pixel at preview 64/128 and bake 128/256, on N and on D4. |
| RB62 §3, refusing a positive total below 0.125 | **Closed** | 2,187 of the 6,426 case 9 pairs are below 0.125, and every positive total must succeed (measured). |
| RB62, local resolution error at the origin | **Closed** | Case 10 on an unstamped axis. Minimum gaps are listed in 1.2, at least 7.3e−4, which is 36 times 2e−5. |
| RB63 §1, one-entry caches and keys of 5e−5 or finer | **Closed** | 0 escapes at capacity 1. The three consecutive words collide for any monotone key coarser than about 5.2e−8. |
| RB63 §2, draws 7 and 8 not printed | **Closed** | [report.md:136,145](P12-materialcraft-gates/report.md#L136) prints both seeds and blocks. |
| RB41 1–5 and RB42 | **Kept** | Case 3 keeps both zero endpoints and the signed stamps. Case 4 keeps refusal before staging into an occupied target. Case 8 keeps N2. Every bake checks the closed file. The ordered ports, the eight-class walk and Undo/return are unchanged. The diff against round 3 (`~/.cache/p12d-1213/r3.tsv`) only adds text to the held clause and removes the mutant filters from admission. |

## 4. Closure tables

### MX1's 19 classes

| Class | How MN112 r4 closes it (or declares it) |
|---|---|
| Known fixtures admit a lookup or painted dots | Eight fresh, unfiltered draws, compared on the full plane on both routes and both sinks |
| Key omits a dependency or uses a weaker identity | Walk classes 1–8, case 5 rebuild, case 7 ladder (section 1.1), case 12 tiers. Other key reductions are declared |
| Partial refresh, or one direction skipped | Full-plane comparison at every step, return pass, case 10 in both directions |
| Undo restores a counter | Undo followed by a third value, with each third value more than 2e−5 from both earlier ones |
| History boundaries collapse, or a failed draft poisons the next action | `edit.finish` after each gesture. **Recovery after a refusal is not sampled.** The native host does not cache errors (`eval/src/cook_reuse.rs:66`, `graph_execution.rs:149`), but a kit negative cache is not tested. Declared ("No credit for unsampled conditional combinations"). Catalogue item, section 5 |
| A hit returns damaged bytes hidden by the final mix | Two comparisons at every delivery; obs.handoff@1 |
| A legal edit or clock change has no observable effect | Admission: every step and transition moves D_ref and N_ref by more than 2e−5 |
| Input or derived value already on the rounding grid | Weights 0.0005 or more from any multiple of 0.005, not exact in binary16; separate fixed G2 base |
| Wrong arithmetic passes a tolerance, including loss of zero sign | Case 6 near-tolerance plates; bypass of every word including ±0. Flush thresholds in (1e−5, 1.499e−5] are declared (section 5) |
| Missing side, seam, endpoint, block or limit | Case 3 endpoints, 2⁻¹⁴⁹ through 2, both stamp extremes, flat plates at every pixel. A −0 weight is declared |
| Declaration or relabelled bytes stand in for consumption | X69 custody; "A label has no evidentiary force" |
| A guard ignores one identity, stage or value | Receipts bind sink, route, placement, attempt, module and both words; RN2 #4 and #5 are Blocked |
| Wrong sink, route or reopen source, or missing positive run | Both sinks and routes on every case, case 8 route control, reference guest positive control; no reopen claim |
| Payload agrees while a header field is unchecked | obs.file_fields@1 checks the header and attributes against an independent encode |
| Gate exercises an operation absent from its surface | **Open registry issue (inherited).** MC-22 names `move_nodes` although the walk calls `set_param`. The function edit, reconnect and swap still lack seam IDs. The writer records this |
| Oracle or receipt obligations outside the reviewed line | Named in row text with the RN2 numbers |
| No replayable joint witness, or rounded evidence | Draws 1–8 are printed. Words are recorded. Bypass seed and digest are recorded |
| Contradictory expected behaviour or units | The gpu-plan "actual arguments" wording, section 2 (nit) |
| Fixtures cannot separate two algorithms | Fixed G2 base, case 2 at 0.3/0.7, case 9 grid. The ratio-keyed cache matches the correct output, so it is lineage only |

### Amended X70 rules

| Rule | Status for MN112 r4 |
|---|---|
| (1) Geometry | Eight orientations, every power-of-two seam and corner as logical checks, flat plates at every pixel. No scheduling-grid claim, which is declared |
| (2) Values | Endpoints close monotone refusal thresholds (measured). The 1/128 and 1/64 δ-net is declared, and narrower bands are uncredited. The flush window in section 5 falls there |
| (3) Conversions | All 2,126,512,130 words in [−0.5, 1.5]. Identity and triple replication have no tie. Cost not measured (section 6) |
| (4) Cache tiers | Native in-cook, strong, weak and kit tiers are forced. Disk and wall-clock tiers are declared uncredited |
| (5) Provenance | Kept under two reviews in the row's own text |
| (6) Positive control | The reference guest on the pinned host must pass first, or the gate blocks |
| (7) Typed catalogue, no admission filter | "Do not filter draws by any mutant". Plate mutants die on fixed plates (case 2, 3, 6, 9, 11 and fixed G2) |

## 5. New mutants for the catalogue (not decision-changing)

Each of these passes, but only inside a residual the row declares. Each has a one-sentence fix.

1. **Flush near the tolerance.** A guest that sets \|N\| < θ to zero, for any θ in (1e−5, 1.4990568e−5], passes.
   - Every modelled fixed sample above 1e−5 is at least 1.4990568161e−5 (measured: cases 1–3, 6, 9, 10 and the fixed G2 base cells).
   - Held G2 keeps N at 5.6e−4 or more outside the reserved cells, and D at 0.08 or more. The cells hit this band with negligible probability.
   - Errors reach 1.499e−5, above the 1e−5 tolerance. The row declares the band through "narrower … bands … are uncredited".
   - The writer flush is already killed by the case 11 bypass.
   - Fix: add flat N plates at ±f32(1.001e−5). That closes every θ above 1.001e−5.
2. **Negative-zero weight.** A guest that refuses (−0, 1) or (1, −0), or a host that tests the zero total by bits and returns NaN at (−0, −0), passes. Fix: add (−0, 1), (1, −0), (−0, −0) and (−0, +0) to cases 3 and 4.
3. **Sticky refusal.** A kit that keeps the zero-total failure for a placement after the weights become valid passes. Nothing cooks a positive pair on a placement after it was refused, and case 9 may use fresh placements. Fix: at the end of case 4, set (0.5, 0.5) on the same placement on each sink and route. Require a fresh dispatch returning 0.5, and require that `Session::cook_failures` (`engine/src/session.rs:654`) no longer lists N.
4. **Ratio-keyed or share-keyed kit cache.** Its output is correct, because the mean depends only on wA/wB. But a hit would carry other weight bits. As a runner historical-fault control, reuse (0.25, 0.5) at (0.5, 1.0) and require a fresh dispatch.

## 6. Feasibility and cost

**Feasible on paper.**

- Case 10's fixed admission holds (section 1.2).
- The reserved-cell bounds hold for every legal draw.
  - Cell 0 gives D at most 0.45 × 0.6 − 0.275 = −0.005.
  - Cell 1 gives D at least 0.18 + 0.825 = 1.005.
- Case 3 exactness is feasible, because a one-zero pair selects a port with no division.
- The fixed G2 base mutants miss by a wide margin. This is by inspection: binary16 input rounding alone can be off by 2⁻¹² in [0.5, 1).

**Cost not measured (hypothesis).** The case 11 bypass streams 2,126,512,130 words. That is 129,792 plates of 128 × 128 per sink, and about 25 GB of raw RGB float EXR payload per sink, before compression. That is several times the 15-minute bound for a single command, so it must be split across runs. The writer records this as a limit.

## Capability trace

A user wires a two-port grey average node, edits its weights, previews it and bakes a raw height EXR.

- **SDK.** `material.node` with `g.mix`, guest permission `none`.
- **App seam.** `plugins-materialcraft@66008fcf601f` `crates/eval/src/node_execution.rs:511` (`cook_node`). Preview runs through `Session::cook` (`crates/engine/src/session.rs:572–584`). Bake runs through `export_to` (`crates/engine/src/material_bake.rs:102–119`).
- **Falsifiable test.** Sticky refusal (item 3) gives a test with a null. After a (0, 0) refusal, (0.5, 0.5) on G1 must return 0.5. A do-nothing plugin leaves port A, which is 0. A sticky kit refuses.

## What I did not verify

- No MaterialCraft cook, adapter, guest, kit cache, GPU, EXR writer or decoder, or runner ran.
- I did not replay the eight draws or the 1,024 transitions. The draws and their admission rules match round 3, minus the mutant filters; RB62 and RB63 replayed those draws independently.
- I did not recompute the 34 earlier wrong implementations.
- The general key rule covers monotone per-port keys only. Non-monotone keys, such as a truncated hash, are declared uncredited.
- The flush window comes from the fixed plates I modelled. Case 12 twins (0.25) and the case 11 random plate are outside the band, or have no guest.
- "Plausible" for the sticky-refusal and −0 mutants is my judgement (hypothesis).

Verdict MN112: accept ce17b55c2be46448
