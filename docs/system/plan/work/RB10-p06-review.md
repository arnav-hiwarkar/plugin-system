# RB10 · AE029 / EC-R1 · Reject

**2026-12-13 16:24–16:31 UTC · Opus High · blind.** Row `~/.cache/lead-1213/p04rows/ec1.tsv`, byte-equal to `P06-effectcraft-gates/effectcraft.tsv:30`. **Measured:** 12 fields. FNV-1a (`xtask/src/joins.rs:631`) is `8cbaf1f649eb5d9f`, matching all four manifest lines. No app, render, decode or receipt was run. Cases are named C1–C5 and H, in row order.

**Verdict: reject.** The reference model is right and the seed can be satisfied. But the hard counterexample passes. So does a second wrong tiling host. E7 is also credited without three items the roadmap requires.

## (1) Reference model at the pin (source + paper)

**Source, EC `c365cc90aa69`.** `masked_source` applies the masks, then quantizes. Quantizing does nothing at 32 bpc (`color.rs:177–186`). `mul_mask` multiplies all four channels (`raster/lib.rs:241–247`). Mask opacity multiplies the coverage once (`masks.rs:327–333`). A 2D footage layer runs its effects in layer space; only shape layers run them in comp space (`eval.rs:294–297`). So the row's `X = mask × source`, then R, then the transform, matches EffectCraft's order. Ticks are 254,016,000,000 per second (`time/lib.rs:17`).

**Paper, one legal held draw.** u=25, v=27, s=0.37, w=0.70. Q's corner is (50,54), with L=2 at (49,53) and red 10 at (52,53). Left cluster: red 10 at (0,39), (1,39) and (1,40), plus red 2 at (1,41). That is 6 impulses.
- At (50,54), RGBA is (s/9, 0, 0, s/9) = 0.041111 on full mask and still 0.041111 on mask x<50. At w it is 0.37·0.4/9 = 0.016444. On edge x<49 it is 0. The source pixel sits in the diagonal tile.
- The impulse at w gives (1.416444, 0, 0, 0.704933).
- Clear (0,40) gets 0.37·28/9 = 1.151111 with alpha 1. Border (0,38) gets 0.74; clamp-to-edge would give 1.11.
- 0.041111 lies 1.1e−3 from a hundredth. Excluding 0.36 closes RV6's grid escape.
- Fixed values: C2's 2/9, 55/72, 91/144, 37/36 and 55/72; C1's 0.625; C3's 137 and 188 codes. All recomputed correctly.

## (2) Wrong implementations (paper)

| Wrong host or plugin | Outcome |
|---|---|
| Constant, pass-through or baked-only output; frame-keyed or strength-keyed output; lag-by-one; fixed halo; one-sided halo; max of excess; light rounded to hundredths; no alpha clamp; clamp-to-edge; error on lit border pixels only; Motion in the wrong order; forged input hash | **Fail.** C1 (25,24) needs 0.25 → 0.50 → 0.25 with a same-tick override. H's whole plane at 1e−5 catches the rest: off-grid s/9, cluster h>1.001, lit left border, dx=−1. The receipt rules catch the forged hash. |
| Mask applied after the effect, twice, or to alpha only; binary mask | **Fail.** C2 (25,24) gives 0 where 0.25 is expected, or 1/12 or 0.5 where 2/9 is expected. H gives (2w−1)s/9 at (m,j). |
| Cache keyed by layer key that ignores a mask change | **Fail.** C2's opacity change and H's opacity and edge edits require fresh dispatch and new values. |
| Tiled render that drops the single-pass seam halo | **Fail.** C1 (25,24) gives 0 where s is expected. H's corner gives 0 where s/9 is expected (diagonal tile). |
| **Two-pass seam: B's tile pads A's ring-2 input with zeros** but declares and hashes reach 2 | **Passes.** The only chain is C2 on the fixed N2 plate. There, no pixel with excess lies on ring 2 of any 25 px tile ((24,24) and (72,24) only ever fall on ring 1). The zeroed ring equals the clear source, so the verifier's input check passes. H has one placement. **Fix:** add a tiled A→B run on P_n, with red impulses at (m′−2,j′) and (m′−1,j′) beside a seam at m′. B(m′,j′) then carries s_B·s_A·(L−1)/81 ≥ 1.3e−3. |
| Same-stamp (size+mtime) cache misses an in-place rewrite | **Fails in preview.** C5's post-rewrite replay must match the fifth plate. |
| **Hard counterexample:** the EXR is written from a cached full-frame plane made before a same-size, same-mtime rewrite | **Passes.** C5 never says the post-rewrite replay is an export. C3 and C4 run before any rewrite. A warm hit has no dispatch, so the input check against an independent decode never runs. This is close to EffectCraft today: in-memory buffers are reused "without touching the disk", and disk entries check only the size and mtime stamp (`reads.rs:1–35`). **Fix:** after the rewrite, run preview, CLI and queue exports, warm and again after reopening. Each must dispatch fresh and decode to R(P′_n), or refuse with no file. The verifier hashes the current file itself and rejects any delivered lineage whose input hash differs. |
| GPU route claimed for CPU work; receipt hashed over one tile while the guest got another | **Fail.** Traces "never a toggle", capture of CPU reads, the in-memory Wasm capture and the echo guest. The resident GPU path exists at `gpu/walk.rs:295–334`. |
| Writer accepts a duplicate tile or a draft plane | **Not tested.** See (3). |

## (3) Gate credit (source: roadmap.md:75–79,191–201)

- **E4:** routes, halos and the undersized-halo refusal are present. Timing qualification is only in the comparison column, so state that it stays open.
- **E6:** the second-placement change is present. replaceSource covers the equal-size revision, and C5 adds the same-stamp one. Revoking before fill and after a warm hit is absent. Mark it open.
- **E7:** roadmap 198–201 is a coverage-fixture requirement. It feeds the earlier plane to the **direct writer**, then repeats with a **duplicate tile**, a stale attempt and **draft output**. The row has only the earlier plane and stale cases, through the CLI and queue. **E7/EC-R1 is credited without its required evidence:** add the three, or narrow the credit. Viewer, still, forced decline and revocation stay open.
- **E8:** the empty profile, UI, headless runs and frozen identities are present. Denial, missing digest and recovery are absent. Mark them open.

## (4) Classes

| Class | Finding |
|---|---|
| a | Two findings: the two-pass seam chain is tested only on a plate with an empty ring 2, and the rewrite runs on no writer path. |
| b, d, e | None. Dirt and `layers.layer` are kept to the uncredited wide cases. The scope needs no grant. Not blocked. |
| c (nit) | C1 uses `plan` and `Raster::kernels` (W8:104), but the operations column lists neither. |

Residual (hypothesis): a guest that handles red only passes, because R is red-only. Declare that domain as PR071 did. The 1e−5 EXR tolerance through the writer's decode round trip (`export/lib.rs:433–451`) is not measured.
