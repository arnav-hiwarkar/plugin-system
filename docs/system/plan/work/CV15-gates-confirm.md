# CV15 · Round 10 confirmation of PR071 and AE029

**13 December 2026, 18:38–18:52 UTC · Review 2 of 2 · Opus High.** Both rows are rejected.

- **Both rows:** the third wrong implementation in the brief passes. A guest that is exact except that it flushes outputs within 2e-5 of zero passes PR071 in 0.978 of eight-draw runs and AE029 in 0.359. Neither row presents a fixed output between 1e-5 and 2e-5.
- **PR071 also has two text faults.**
  - Round 10's new green ceiling of 0.95 is a drawn bound, not a fixed witness. That reopens CV13's finding 3 at that end: a guest that caps green at 0.94 passes in 0.466 of runs.
  - The row does not say which compositor the preview sink uses. FilmCraft's GPU compositor works in half precision, so a correct host fails the 1e-5 comparison on the clip frames whenever a hardware GPU is present.

The first two wrong implementations in the brief fail. FilmCraft floors nothing on PR071's CPU paths. CV12's and CV13's findings are closed in the text, except CV13's finding 3 at PR071's green ceiling. Each fault has a one-sentence fix. **The X68 stop condition is not met.**

**Sources and hashes.**
- plugins-home is at `7caca4d`. The rows last changed in `b51e488`, which adds exactly the five round-10 sentences listed in the brief (word diff against `b51e488~1`).
- `tools/xtask/target/debug/xtask joins docs --hash` prints `dcd0262fe346d2cc` for PR071 ([filmcraft.tsv](../joins/filmcraft.tsv)) and `76e5a5fb9d84a659` for AE029 ([effectcraft.tsv](../joins/effectcraft.tsv)).
- App pins: plugins-filmcraft `05825bc05f5a`, plugins-effectcraft `c365cc90aa69`. I read them with `git --no-lazy-fetch show` and ran no cargo in any app checkout.
- Reference: [Coverage v1](../../../redesign/pair/README.md#L39-L50).
- History: [CV13](CV13-gates-confirm.md), [CV12](CV12-gates-confirm.md), [CV11](CV11-gates-confirm.md), [CV9](CV9-gates-confirm.md), [CV10](CV10-gates-confirm.md), [CV7](CV7-gates-confirm.md), [CV8](CV8-gates-confirm.md), [RB15](RB15-tp-review.md), [CV5](CV5-gates-confirm.md), [CV6](CV6-gates-confirm.md), [CV4](CV4-gates-confirm.md).

## Finding 1 · A guest that flushes outputs within 2e-5 of zero passes both rows (decision-changing for both)

**The guest.** It is exact everywhere, except that any output sample v with |v| < 2e-5 becomes 0. A realistic form is an early-out that skips halo below 2e-5. Its error is |v|, so it breaks the 1e-5 tolerance only where the reference output lies in (1e-5, 2e-5).

**The clause it slips past.**
- PR071: "every entry plane … equals R of the plane it consumed within 1e-5 at every pixel".
- AE029: "Compare every RGBA sample against independent untiled Coverage v1 … within 1e-5".

Both clauses hold only if some draw presents such an output, and neither row requires one.

**Why outputs near zero are rare.**
- *PR071.* The entry's input is never scaled before threshold: the clip entry reads S_i, and the adjustment entry reads B = T(S_i), with the mask mixed in afterwards. A clear neighbour of an isolated impulse reads h = s(L−1)/9. That lands in (1e-5, 2e-5) only when the excess L−1 is about 2.3e-4 to 5.5e-4. The "(1,1.5)" level hits that window with probability about 6e-4 per plate and strength, and a level in (1,10] about 3e-5. Lit-row neighbours sum three excesses in (0,0.5], so they almost never come that small.
- *AE029.* Under opacity w in [0.60,0.80], the lit row's masked red wL−1 crosses zero continuously. So small halos above and below the lit row occur more often. AE029's impulse levels are on a 0.5 grid, so their masked excess is at least 0.2.

**Measured (probe, model below).**

| Row | Eight-draw runs passing | Draws exposing the guest |
|---|---:|---:|
| PR071 | 19,567 of 20,000 (**0.978**) | 439 of 160,000 |
| AE029 | 1,794 of 5,000 (**0.359**) | 4,862 of 40,000 |
| PR071 with the witness below | 0 of 20,000 | 160,000 of 160,000 |
| AE029 with the witness below | 0 of 5,000 | 40,000 of 40,000 |

**Minimal fix (both rows, one sentence).**

> On plate 0 one impulse has level f32(1 + 1.35e-4/s_0) and no other non-clear sample within Chebyshev distance 2, so its clear neighbours read 1.5e-5 at s_0 and between 1.25e-5 and 1.80e-5 at every allowed strength; a guest that flushes or skips outputs below 2e-5 fails.

- In AE029 the witness is an exception to the 0.5 grid. It is read in the full-mask runs of P0, which C5 delivers on every sink. Under opacity below 1 its masked level is below threshold and it is clear.
- The probe checks the halo range over all 28 × 28 legal strength pairs: [1.2511e-5, 1.7982e-5].
- **Residual (state it as uncredited).** No finite witness can tell an error just above 1e-5 from one at 1e-5. A cut-off below the witness's halo, or a threshold raised by less than about 3.4e-4, errs by at most 1.8e-5. Add "an output error that never exceeds 2e-5 is uncredited" beside the credited range.

## Finding 2 · PR071's green ceiling 0.95 is a drawn bound (decision-changing for PR071, same class as CV13 finding 3)

Round 10 changed PR071's range to "green in [−0.5,0.95]", following CV13. The lower end now has a fixed witness: −0.5 on plate 0. The upper end does not:
- Only the opaque greys present green above 0, drawn 1–3 per plate in [0.1,0.95].
- Impulses, the lit row and the blacks have green 0.

A guest that caps green inside the credited range passes unless some grey lands above its cap.

| Guest | Eight-draw runs passing (20,000 runs, 4 plates of 1–3 greys) |
|---|---:|
| min(green, 0.945) | 0.689 |
| min(green, 0.940) | **0.466** |
| min(green, 0.930) | 0.221 |
| min(green, 0.900) | 0.021 |

These guests are as contrived as CV13's red clamps: a green-only cap below 1 matches no real pipeline. A cap on all colour channels is caught at once by red. I flag it only because CV13 rejected round 9 on exactly this class. AE029 is not affected on my reading: its range "runs from −0.5 to the largest level the row presents", which is a hull, so a clamp below the largest presented green is caught at that sample. If that sentence means one range for all channels, AE029 has the same gap.

**Minimal fix.** "On plate 0 one of the opaque greys is exactly 0.95." The alternative is to state the green ceiling as the largest green the draw presents. Also state "blue in [0,0.95]": the greys present blue, and the range sentence names only red and green (CV13 noted this as a nit).

## Finding 3 · PR071 does not fix the preview compositor, and FilmCraft's GPU compositor is half precision (feasibility, decision-changing for PR071)

**Source (plugins-filmcraft `05825bc05f5a`).**
- The windowed app creates the GPU compositor whenever the adapter is not a software rasterizer (`crates/ui-egui/src/app/gpu.rs:5-29`, `crates/ui-egui/src/gpu.rs:10-22`). There is no user setting for preview.
- The compositor accumulates in `Rgba16Float` (`crates/gpu/src/lib.rs:5,54`). It converts every `RgbaF32` layer to half before upload (`crates/gpu/src/lib.rs:273,641-650`).
- A clip whose effect has no GPU implementation is rendered on the CPU and then "drawn by the GPU as a pre-rendered canvas image" (`crates/render/src/plan.rs:257-280,665-668`).
- A masked adjustment sends the whole frame to the CPU instead (`plan.rs:320-345`). So PR071's walk frames stay f32, but its clip frames do not.

**The clash.** PR071's held clause runs the live clip with the entry before Motion "on each of the plan and Wasm Raster::kernels routes … (F2 render …)". It then requires "every writer-input linear plane equals the reference composite C within 1e-5 at every pixel (on the clip C is T applied to R(S_i,s) …)". In a GPU-composited preview, no f32 composite exists; the composite exists only in half precision.

The row's own witnesses ensure that a correct host fails:
- In 20,000 drawn lit rows, every row has a sample whose binary16 error exceeds 1e-5. The smallest per-row maximum is 4.5e-4.
- The level drawn in [9,10] errs by at least 1e-3 by construction.

The F3 fixed case already says "GPU work is credited only where a receipt names it", so the row knows both backends exist, but the held clause does not choose one.

**Readings.** If "F2 render" means the headless CLI `render` (`apps/filmcraft-cli/src/main.rs:593-610`, CPU `render_at_playhead`), the clip frames are f32 and the clause is feasible. The walk text says "F2 preview", and FilmCraft's preview is the windowed viewer. EffectCraft has no such problem: AE029 fixes "32 bpc software", and the 32 bpc viewer renders signed f32 with `skip_hdr_step` (`crates/engine/src/cmd/viewer_cmds.rs:164-165`). Its viewer converts to half only for display, after the compared plane.

**Minimal fix (PR071).**

> Every linear-plane comparison within 1e-5 reads a CPU-composited plane: the preview sink runs with the CPU compositor, and a GPU-composited delivery (Rgba16Float accumulator, gpu/src/lib.rs:54) is compared only by decoded codes and its receipt.

## The three wrong implementations in the brief

| # | Implementation | PR071 | AE029 | Deciding clause |
|---|---|---|---|---|
| 1a | Host preview floors colour at 0; export keeps the pinned behaviour | **Fails, p = 1** | **Fails, p = 1** | AE029: "in-memory planes and preview keep the signed comparison". C5 delivers full-mask P "independently for preview". Plate 0's green is exactly −0.5 and gets no halo, so the floored preview errs by 0.5. PR071: on adjustment frames C.red = B.red + c·h ≤ R(B,s).red, which admission puts below −2e-5 "in every walk state". The clause "after every walk step on every sink the writer-input linear plane equals … C within 1e-5" then fails. A red-only preview floor in AE029 is caught for certain only if "returned red" is read as including B's plane (B's red is at least A's, so admitting on B is the stronger condition). The negative-green sample catches the usual all-channel floor anyway. |
| 1b | Host export floors; preview keeps signs | Same as 1a: **fails, p = 1** | That is the pinned host, which passes as intended | PR071 compares the writer-input plane, which is signed on FilmCraft's CPU export (`crates/export/src/pipeline.rs:368-379`, before `srgb_floats` and `over_black_rgba8`). AE029's floored EXR reference matches the writer, which floors straight colour and re-premultiplies (`crates/export/src/lib.rs:435-445`). For alpha above 0 that equals flooring the premultiplied channels. Measured f32 error of the writer's chain against x·a, over x in [0,17] and 8 alphas: at most 4.77e-6. |
| 1c | Host EXR writer keeps negatives | n/a (PR071 has no host EXR on the held path) | **Fails, p = 1, by design** | "For every EXR export the reference colour channels are first floored at 0": plate 0's green −0.5 is then off by 0.5. A future signed writer would need a row change, not a fix. |
| 2 | FilmCraft floors on a compared path | **No floor found on the CPU paths** | n/a | EXR import keeps signed f32, maps NaN to 0, clamps colour to ±65504 and alpha to [0,1] (`crates/media/src/still/exr.rs:14-17,198-200,255-257`). Float frames are copied as they are at decimation 1 (`crates/frame/src/lib.rs:400-411`). Colour management skips the table for float frames. For linear Rec.709 into a Rec.709 working gamut the pixel stage is empty: no matrix, compression or desaturation (`crates/render/src/colorman.rs:69-90`, `crates/color/src/transform.rs:306-336`). The `max(0.0)` calls in `color/src/transform.rs` sit in tone-mapping, gamut and display stages this path does not take. CV13's finding 1 does not transfer to PR071. The GPU path quantises instead of flooring: Finding 3. |
| 3 | Guest exact except within 2e-5 of zero, flushed to 0 | **Passes, 0.978** | **Passes, 0.359** | Finding 1 |

## Closure table

| Earlier finding | Round 10 text | Result |
|---|---|---|
| CV13 F1 · AE029's EXR comparison contradicted the writer's floor | "For every EXR export the reference colour channels are first floored at 0 … while in-memory planes and preview keep the signed comparison" | **Closed.** CV13's unverified preview half is now verified: the 32 bpc viewer renders without the HDR step, and the colour curves keep the sign (`crates/color/src/space.rs:107-130`). Margin: 4.77e-6 against 1e-5 (probe). |
| CV13 F2 · PR071 never put a partly transparent pixel beside halo | One black per plate at alpha [0.10,0.90], distance 1 from an impulse above threshold | **Closed, with a gap that does not change the decision.** The text does not require h < 1 there. The additive-alpha guest escapes only if every plate's witness black gets h ≥ 1. That needs two large impulses beside it on all four plates (paper estimate, not measured). E8 still catches it across rows. |
| CV13 F3 · credited ranges ended at drawn bounds | Plate 0: red exactly 16 (PR071), red and green exactly −0.5 (both); impulse in [11,16]; green range stated | **Closed except PR071's green ceiling** (Finding 2). Caps on red at any c < 16 err by (16−c)(1+s/9) at plate 0's impulse. Floors above −0.5 err at plate 0's samples. |
| CV12 · weak draw lets an output-red floor pass both rows | Admission: the reference's returned red at the negative-red sample is below −2e-5 on every plate and in every walk state | **Closed.** The floor's error there is then above 2e-5, which exceeds the 1e-5 tolerance. In AE029, A's red is at most B's, so either reading covers A. |
| CV12 · input cap at 10 passes PR071 (impulse at 10 + 2⁻²⁰) | Above-10 impulse in [11,16], plate 0 at 16 | **Closed.** A cap at 10 errs by at least 1 at that impulse. |
| CV12 · signed EXR path owed | Floored EXR reference | **Closed** (CV13 F1 row) |
| CV11 F1 · comp-space damage host | Edge steps from five covering states | **Closed** (CV13, unchanged text) |
| CV11 F2 · no negative sample; PR071 never above 10 | Negatives per plate, fixed endpoints, [11,16] impulse | **Closed** |
| CV9 · near-binary16 draw; sharp-only short steps; fixed axis pairing; return step at baseline | Unchanged round-9 text | **Closed** (CV13) |
| CV10 · one-direction repaint; 0.5-grid levels | Unchanged | **Closed** |
| CV7 · AE029 admission on B's plane; reused PR071 entry plane hidden by mask | Unchanged | **Closed** |
| CV8 · first column only; admission after translation; first delivery after restore; null at current edge | Unchanged | **Closed** |
| RB15 · Undo restores a revision counter | Unchanged | **Closed** |
| CV5 · draw admission | Adds one admission (negative red below −2e-5) | **Closed (paper).** I did not build an admitted round-10 draw. CV12's main draws already put −0.5 beside a level-4 impulse with returned red near −0.27 (PR071) and −0.05 (AE029), so the new rule is satisfiable. Plate 0's 16 replaces CV12's 12.5. The witnesses proposed here are local and fit the same layouts. |
| CV6 · W1–W5 | Unchanged | **Closed (paper)**; W5 stays a declared scope limit |
| CV4 · edge-blind mix, T refusal, Q identity, sentinel, B thumbnail | Unchanged | **Closed (paper)** |

## X68 stop condition

**Not met.** The declared uncredited classes are:
- faults that depend on three or more other classes, or on one edit immediately following another;
- the stated fixed inputs;
- host compositor caches;
- saturation or clamping outside the credited range.

Three items lie outside those classes:
- the near-zero flush guest in both rows (Finding 1);
- PR071's green-ceiling clamp (Finding 2);
- PR071's preview-compositor ambiguity (Finding 3), which makes a correct host fail rather than letting a wrong one pass.

All three are one-sentence fixes and need no new walk, state or sink. After them, plus the residual sentence in Finding 1, I found nothing else outside the declared classes.

## Reproduction and limits

**Probe.** [~/.cache/cv15-1213/src/main.rs](/home/ash/.cache/cv15-1213/src/main.rs): dependency-free Rust, no comments. Output: [run.log](/home/ash/.cache/cv15-1213/run.log).

```sh
cd ~/.cache/cv15-1213
TMPDIR=$PWD/tmp cargo build --release --offline -j 3
./target/release/cv15 20000
```

```text
PR071 flush-near-zero guest: eight-draw runs passing 19567 of 20000 (0.9784); draws exposing it 439 of 160000
PR071 with fixed near-zero witness: eight-draw runs passing 0 of 20000 (0.0000); draws exposing it 160000 of 160000
AE029 flush-near-zero guest: eight-draw runs passing 1794 of 5000 (0.3588); draws exposing it 4862 of 40000
AE029 with fixed near-zero witness: eight-draw runs passing 0 of 5000 (0.0000); draws exposing it 40000 of 40000
witness L=f32(1+1.35e-4/s_0): clear-neighbour halo over all strength pairs in [1.2511e-5, 1.7982e-5]
FilmCraft GPU preview Rgba16Float: lit rows (128 samples in (1,1.5]) with every sample within 1e-5 of binary16: 0 of 20000; smallest per-row max error 4.513e-4; admitted [9,10] level stored error at least 1.000e-3
EffectCraft EXR writer chain dec(max(0,P/a))*a against x*a for x in [0,17], 8 alphas: max error 4.768e-6 at x=12.71481 a=0.9
PR071 guest min(green, 0.940): eight-draw runs passing 9326 of 20000 (0.4663)
```

**Model (hypothesis), PR071.**
- Strengths on the legal 0.001 grid (28 values).
- Each plate holds 6–9 impulses: level 2, one in (1,1.5), one in [9,10], one in [11,16] (16 on plate 0), and the rest in (1,10].
- Each plate is seen at its own strength and at s′, and at a third strength with probability 1/5. Q counts as a fourth plate.
- Every small-excess impulse is treated as isolated. That favours detection, so 0.978 is if anything low.

**Model (hypothesis), AE029.**
- One lit row of P_n, run through A then B with x < m and x < m−e, at opacities {w, w″} and strengths {a, a″} × {b, b″}, plus third values with probability 1/5 each.
- Q's lit row at w with one pass. Full-mask passes as well.
- Red and alpha of both A's and B's planes are checked.

**Unverified.**
- No app, guest, cache, receipt, CLI, queue, ProRes or EXR run took place.
- Finding 3 rests on source reading at the pin. I did not run FilmCraft's preview, and I did not check whether its preview scale is 1 for a 128×96 sequence.
- I did not trace how FilmCraft's integer-offset Motion resamples.
- The CV13 F2 escape estimate is on paper.

I wrote only this report and scratch under `~/.cache/cv15-1213/`.

Verdict PR071: reject dcd0262fe346d2cc
Verdict AE029: reject 76e5a5fb9d84a659
