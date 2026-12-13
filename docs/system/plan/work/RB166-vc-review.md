# RB166 · VectorCraft VC010 round 8 correctness

**Reject.** The new substitution block closes RB119's deletion cache, and the other four RB119 findings are closed too. But the same gap remains in the scale class. Only a walk that ends in scale applies a second scale factor to the same input. A cache that records only whether the object is scaled passes every fixed block. It survives eight admitted draws with probability **(72/96)⁸ = 0.100112915**. A cache that floors the scale factor to 0.1 passes all eight recorded walks and survives with about **0.794**. The offset class has a similar gap: an offset key with 0.10 pt cells survives with about **0.843**.

**Scope, 13 December 2026, 22:22–22:40 UTC.** I checked [VC010, line 11](P10-vectorcraft-gates/vectorcraft.tsv#L11) and [P10i, round 8](P10-vectorcraft-gates/report.md#L1) at plugins-home `c432622`. From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` printed `8fa5e4b8dfb67f56`. This matches [VG3/VC-R1](P10-vectorcraft-gates/gates-vectorcraft.tsv#L2). I split the acceptance cell at `. ` and numbered the pieces. "s<n>" below refers to that split (410 pieces). I used [amended X70](X70r-convergence.md#L208), whose stop rule is a pass probability above 0.05 outside the declared residuals, and [X71](X71r-review.md#L35). Source paths are relative to `plugins-vectorcraft@98524ed58d7e/crates/`. I read no writer scratch files.

## Finding 1 · The scale class is never substituted on a fixed input

**Row text.** Uniform scale is one of the five credited cached classes (s220). The six prestates use only scale 1 and scale 1.10 (s242–s243). The walk applies s once (s343). The third value s′ is applied only when scale is the undone, last class (s355). The return writes the exact pre-scale geometry, which is not a new factor (s358). No other sentence scales. Round 8 fixed RB119's deletion case with a fixed sequence on one live placement (s300–s315). It did not do the same for scale. The comparison column declares cache-key limits only for S1 anchor cells of 0.10 pt or less.

**Wrong host.** A host caches the offset of a scaled object under its exact pre-scale input, the exact parameters and fill rule, and one extra field. In the coarsest form that field is just "scaled or not". Native saves bake the scaled anchors as the pin does. Receipts are honest. Every other path is correct.

- In the prestates, scale 1.10 and scale 1 get different keys. The 480 anchor steps and 450 storage moves change the pre-scale input, so their keys differ too.
- In the walk, the scale edit leaves the unscaled key, so it misses and recomputes. Undo, Redo, the jumps, the copy from state and the returns revisit states that are already cached exactly.
- Only the third value s′ after Undo of s meets the s entry under the same key. The host then serves the s result.

**Is it caught when it fires?** Yes. Admission compares the third value with the undone value for every allowed last class. It requires a flipped grid row in every present subpath with |D−d| > 2 eps + 0.002 pt on both sides (s378, s380–s381). The stale s result therefore fails oracle (2) at that row. The reuse lineage (s370–s372) also fails, but only on that hit.

**Probability.** Admission checks all 96 legal orders, so the drawn order is independent of admission. Scale is last in 24 of 96 orders. The flag key fails exactly then, so it survives eight draws with (72/96)⁸ = **0.100112915**. That is above 0.05. Recorded draw 7 ends in scale (s=1.081, s′=1.120), so that key fails the recorded paper replay. Keys that fail on fewer s/s′ pairs pass all eight recorded walks. For these rows I enumerated the generator's s and s′ (202 legal values of s, then each legal s′ at least 20 thousandths away). I assumed the s/s′ pair is independent of admission. That assumption is unverified. The flag-key bound does not depend on it.

| Scale key | P(s, s′ share a key) | Eight-draw survival | Recorded draws that catch it |
|---|---:|---:|---|
| scaled or not | 1 | 0.100113 | 7 |
| direction only (s<1 or s>1) | 0.393623 | 0.436605 | 7 |
| nearest 0.1, ties even | 0.375264 | 0.454706 | 7 |
| **floor to 0.1** | 0.113547 | **0.794232** | none |
| nearest 0.05 | 0.063723 | 0.879439 | 7 |
| nearest 0.04 | 0.050634 | 0.903107 | none |
| nearest 0.02 | 0.000243 | 0.999514 | none |

**Falsifier.** Take recorded attempt 6 (s=1.079, s′=1.116) with the legal order offset, anchor, fill, deletion, scale. This is a permutation the row already admits, because admission ran all 96 orders. Undo the scale and apply s′=1.116. The flag key and the 0.1-floor key (both cells 11) serve the s=1.079 result. The admitted third-value flip then fails. This is the same structure as RB119's deletion fault, which round 8 accepted and fixed.

**Repair.** Add a fixed scale substitution on one live placement per sink, as s300–s315 does for deletion. For example, from F0 at d=3.7 pt apply 1.10, Undo, 1.12, Undo, 0.90, Undo, 0.92, Undo, 1.06, Undo, each with Redo, all about the same origin. That crosses direction, 0.02 pt steps and 0.1 cell edges. Check the first delivery each time. Alternatively, issue s, Undo and s′ on every draw regardless of order. Then declare scale keys finer than the smallest fixed step uncredited, as s263 does for anchors.

## Finding 2 · Offset keys finer than the fixed history gaps

**Row text.** Each draw puts two offset pairs on one base: d to d′ on A (s198) and d to d″ in the walk (s343). d‴ is added only when offset is last (s355). The four ticks are at least 0.05 pt apart (s176). The fixed live histories use 3.7023, 4.8177 and 4.0471 pt (s242–s243, s335–s339). Their smallest gap is 0.3448 pt. The six rounding controls are "a separate input" each (s32). The row does not require one live placement for them.

**Wrong host.** A cache key rounds the offset to the nearest 0.10 pt and keeps everything else exact. 3.7, 4.8 and 4.0 stay distinct, so every fixed history passes. In a draw it fires only when two issued offsets on one base share a cell. It then serves a result at least 0.05 pt away, which oracle (1) rejects (eps 0.001 pt). Monte Carlo over the offset stream (2,000,000 draws, d‴ checked in one draw in four) gives per-draw catch 0.021119 and eight-draw survival **0.8430**. With 0.20 pt cells it is 0.4644, with 0.30 pt cells 0.2439, and with 0.34 pt cells 0.1785. None of the eight recorded draws catches a 0.10 pt key. A 0.04 pt key can never fire, because of the 0.05 pt separation. These figures treat offsets as independent of admission (unverified).

**Repair.** Run the six rounding controls, and 4.8177 and 4.818359375 pt, on one live placement in a fixed order, with Undo between them and the cache kept live. That catches every offset key whose cell merges two of those values. Then declare finer offset keys uncredited, in the same way the anchor cells are declared.

## Finding 3 · Writer tie plates use only the polygon route

**Source.** `svg/src/export/output.rs:461–497` `basic_shape` turns one closed, all-straight subpath of three or more anchors into `polygon` with `points` written by `crate::push_num`. `path_d` at `output.rs:406–445` writes `d` for several contours with the same `push_num`. So at the pin both routes round each component the same way. Round 8 now requires polygons for both tie plates and the random plate (s82, s118–s147). This fixes RB119's positive control.

**Gap.** Every real offset return has several contours and is written through `d`. The only exact ties on that route are the four 4.8125 pt cardinals (s112–s115): x 99.1875 and 108.8125, y 209.1875 and 218.8125 SVG units. A host writer that rounds ties half up only inside `d`, and only below 64 or at 256 and above, passes every plate and every scheduled delivery. Its pass probability is 1. Line s136 credits "writer tie and neighbour faults" on [8,628] with no route qualifier. s329 limits plate credit to faults depending on one coordinate's axis and value, and s330 names only pair and neighbour faults as credited only at scheduled deliveries. Route is in neither list.

**Repair.** Add one multi-contour bypass (for example, each tie plate split into two closed contours, which forces `d`), or state that `d`-route tie faults are credited only at the four 4.8125 pt ties. This is wording-level, but as written it is outside the declared residuals.

## RB119's five findings

| RB119 finding | Round 8 | My check |
|---|---|---|
| Count-keyed deletion cache, 0.100 | s300–s317 | Closed. See below. |
| Separated Redo (S2+S5, S3+S5) | s297–s299, s317–s318, s393 | Closed. All six pairs are run, with Redo compared at first delivery. A Redo that drops a separated trailing run keeps S5 beside S4 and leaves (150,150) empty where it must fill. |
| Case 8 raw `d` versus polygon | s81–s84, s118–s125, s394 | Closed at source. 14 vertices + (64,64) give `12.0625,24.3125` → `12.062,24.312` and `12.1875,24.4375` → `12.188,24.438`, matching s125. The 4-point rect branch cannot apply. |
| y ties above 384 | s134–s135, s162–s164, s395 | Closed. The transposed plate puts every odd sixteenth in (8,628) on y with both neighbours. The fifth reader file covers y in [512,628]. |
| Rounding admission filter | s177–s182 | Closed. See the admission section. |

## Brief checks

**1 · Deletion cache keys.** I modelled the five F0 states, the 13-target sequence S4,S5,S2,S3,S2,S4,S2,S5,S3,S4,S3,S5,S4 with delete, Undo, Redo and Undo, the prime and warm hit, and the final clear. Both baselines z=(40,150) and z=(40,308) were included. The sequence has all 12 ordered pairs as adjacent targets. A colliding entry is therefore always the most recent reduced entry when its partner first arrives. Witness truth (S2 witness, z+(3.6,0), ring (165,150), centre (150,150)) was computed from circle distances and winding, at d=3.7 pt.

| Key | Colliding reduced sets (z=150 / z=308) | Wrong deliveries per sequence, unbounded / LRU 2 / LRU 3 / FIFO 4 / clear at fifth key |
|---|---|---|
| subpath and anchor counts (RB119) | −S4,−S5 / −S4,−S5 | 6 / 4 / 6 / 6 / 6 on each baseline |
| subpath count + bounds | −S3,−S5 / −S4,−S5 | 6 / 4 / 6 / 6 / 6 |
| + first anchor of the path | −S3,−S5 / −S4,−S5 | 6 / 4 / 6 / 6 / 6 |
| subpath and anchor counts + bounds | none / −S4,−S5 | 0 / 6 on z=308 |
| set of subpaths, order ignored | none | 0. All five sets differ, so it equals the exact key here |
| anchors and handles, closure ignored | none | 0 |

The ring point decides −S4 against −S5 (filled with S4 alone, D−d=+1.3 pt with S5 alone). The centre and z+(3.6,0) decide −S3 against −S5. The writer did not name that second pair. The 0 rows never serve a wrong input. Capacity 1 never hits, but it fails the required warm hit and S4-to-S5 retention (s302, s310–s311). The ablation with one fresh cache per deletion gives 0 wrong deliveries for every key, which matches the report's ablation. A process-wide, set-keyed cache could reuse across the storage layout files. Geometry is order-invariant there, so only the producer-input lineage of s370–s372 would see it.

**2 · History (X71).** The pin's history surface is as follows:

- `edit.undo` and `edit.redo` (`engine/src/cmd/edit.rs:131–132`, 826–904).
- `edit.clearHistory` (133–141, 926–934).
- `edit.newDocumentFromState` (142–150).
- `edit.undoGroup.begin` and `edit.undoGroup.end` (151–168).
- History panel aliases `ui.history.stepBackward` and `ui.history.stepForward` (`ui-egui/src/panels/history.rs:257–283`).
- Row selection, which loops single commands (238–249).
- Panel-menu Clear History and New Document from State (169–177).
- Script `app.undo()` and `app.redo()`, which run the same two commands only when a step exists (`engine/src/script/dom.rs:1172–1190`).
- Touch gestures mapped to the same two commands (`ui-egui/src/touch.rs:59–60`).
- `file.revert` and close, which drop history (`engine/src/script/mod.rs:680`).

A new edit clears the redo branch (`engine/src/history.rs:340`). Undo, Redo, both jumps, copy from state and clear are issued and compared at first delivery. Groups and revert are excluded and declared (s324–s325). The aliases need no separate credit.

The separated Redo is closed. Redo after a different edit cannot be issued at the pin, because Redo is disabled when the redo branch is empty. A host that keeps the abandoned branch never delivers wrongly in the schedule. It shows only in the stacks: after the substitution sequence, the redo stack would hold 13 steps instead of 1. s314 states the expected stacks, but s315 reads "cleared count equal to the previous sum of stack lengths", which an observed 14 also satisfies. Nit: write "cleared = 2".

History-panel jumps run only in the walk and cross one deletion. Jumps across the substitution or double-deletion files are declared unscheduled (s323–s325).

**3 · Rounding.** I computed guest offset rounding against eps 0.001 pt on the 17 guest-run fixed offsets and on all 30,001 ticks. 4.8125 pt is excluded because it uses a known-good test return, not the guest. Per draw I counted d, d′ and d″, plus d‴ with probability 1/4.

| Guest | Fixed offsets that catch it | Tick pass rate | Eight-draw survival |
|---|---|---:|---:|
| 0.01 grid | 4.375, 4.4921875, 4.5078125, 4.8177, 4.818359375, 3.7023, 4.0471 | 0.2100 | 0 |
| 0.005 grid | 4.4921875, 4.5078125, 4.8177, 4.818359375, 3.7023, 4.0471 | 0.4200 | 0 |
| binary16 | 4.49, 4.51, 4.8177, 4.818359375 | 0.6757 | 0.000042 |
| 0.005 grid on [5,6] only | none | 0.8067 | 0.003878 |
| binary16 on [5,6] only | none | 0.8379 | 0.010292 |
| 0.0025 grid | none | 0.8400 | 0.010989 |
| 0.0023 grid | 4.5, 7 | 0.9130 | 0.094392 (but caught by fixed) |
| 0.0022 grid | none | 0.9546 | 0.299006 |
| 0.01 grid only above 6 pt | none | 1 | 1 |

- The credited quantizers fail deterministically.
- The 0.0022 grid errs by 0.0011 pt on 1 tick in 22 and survives with 0.299. s181–s182 say held offsets give no rounding discrimination, and the comparison column leaves unlisted distances uncredited, so I count it as declared. Naming quantizers other than 0.01, 0.005 and binary16 as uncredited would make that explicit.
- Above 6 pt the credited samples 7, 8.5 and 9 are exact on these grids, so such a guest is correct on every credited input.
- Writer ties have no other dyadic cases. A three-place decimal tie is exactly an odd sixteenth (s133).
- Credited geometry stays inside [8.3,620] × [8.3,376] SVG units by my bound: the case 7 plates and C reflected about x=250 reach about 568 on x. So values above 628 are outside every credited delivery.
- y ties are closed by the transpose.

**4 · Case 8 polygon.** Closed on the hashed line (s82, s125). See the table above.

**Hard counterexample (closure-blind anchor key).** It does not fire. Deleting S3 leaves 16 anchors and deleting S4 leaves 14, because S3 has two coincident anchors. Their coordinates differ too. In my model no pair among the five states collides under an anchors-and-handles key without closure. No scheduled edit toggles closure, and closure is not a credited cache class (s220–s221). If it did collide with −S5, as count+bounds does, the substitution block catches it: (150,150) must fill and z+(3.6,0) must empty.

## Admission and draw domain (amended X70(7), AX1, AX2)

The retries are:

- the 0.05 pt offset separation (s176–s177);
- legal vectors, deletions and scales (s193);
- fill not last (s195);
- the r5 range (s183, s188).

These are class a. The discards in s184 and the flip margins in s377 and s381 compare R at visited states. That is class b in [AX2's](AX2-admission-confirm.md#L13) sense. s178–s179 remove the residue and binary16 filters that RB119 found. [AX1](AX1-admission-audit.md#L23) quotes the round 7 sentence, which round 8 deleted.

**Measured.** My own generator, written from report steps 1–8 with no rounding filter, regenerated all **368 of 368** non-witness integer fields of the eight admitted records from seed `0x12130b10`. It consumed attempt 4 in full. That confirms the stream is unfiltered. I did not re-run geometric admission, the attempt 4 discard or the S2 witnesses. RB167 covers recomputation. The seed's fields are feasible as recorded.

## X67 (10)–(13) and MX1

- (10) The six prestates give all four values in each of the six column pairs (checked by hand).
- (11) Out-of-range values are admitted by effect with fixed endpoints: 3 and 9 pt, and S3 at −52, 552 and −52, 308 pt.
- (12) The order redraw retries only when fill is last, so the 96 orders are uniform.
- (13) Writer-transformed references go through T, three-place nearest-even and f32. The route gap is Finding 3.

Under [MX1](MX1-finding-classes.md#L20), Findings 1 and 2 are cache-key faults in a class whose substitution only a random order exercises. They are images of RB119's deletion finding in two more classes, as X70r's prediction expects. Finding 3 is a conversion-route image of RB119's tag finding. Observables (s227–s239) still need [RN2](RN2-runner-contract.md#L33). A paper probe cannot verify them.

## Trace and limits

A user scales a live-offset path, undoes and scales again by a different factor, then exports. That workflow uses [`vector.effect@1`](../../kinds.md#L517) with permission `none`. The seams are the walk's scale edit and the cache at `plugins/src/effect.rs:126–163`. The null guest leaves the input path (`effects/src/geometry.rs:571–576`), so z+(d−0.1,0) stays empty.

My probe models:

- membership at four witnesses;
- cache keys and eviction over the fixed sequence;
- key collision rates from the generator's distributions;
- guest offset error against eps.

It does not run the app, a guest, a real cache, native files, SVG export or the runner. I did not rerun the 480 anchor steps, the 450 storage moves, the plates' 14,880 vertices or the six prestates' witnesses. These are gate counterexamples, not live app defects.

**Reproduction.** In `~/.cache/rb166b-1213/probe/` I ran `TMPDIR=$PWD/../tmp CARGO_TARGET_DIR=$PWD/target RUSTUP_TOOLCHAIN=1.100.0 cargo build --release --offline -j 3`, then `./target/release/rb166b-probe` with no dependencies.

- Sources `src/*.rs`, concatenated in filename order: SHA-256 `96aeb2ba70cbde2e67b252e1c9d8dfaa0a7c9d1addf0aab4a3d3f8903d8f6dc7`.
- `probe.log`: `9c71fbb1875907557708e75585d26feb5066d29c88a72e87250f6e00357d7271`.
- `recorded.txt` (report lines 115–122): `5c0eb8e6e8e9abe45ed6834fa563474bba29f134fa957c0c1dc67cf0a68f1cc0`.
- The acceptance split is `~/.cache/rb166b-1213/acc-lines.txt`.

Verdict VC010: reject 8fa5e4b8dfb67f56
