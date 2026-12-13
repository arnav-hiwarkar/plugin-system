# R2 · EffectCraft join meaning review

**Falsified: 7 of 19 sampled rows (37 %) have an acceptance test that an implementation would pass while passing its input through, applying no effect or ignoring its main parameter. That is 7 of the 14 non-blocked rows (50 %), well above the 15 % threshold.**

## Sample

Inputs: `plan/joins/effectcraft.tsv` (100 rows), `video/ae.tsv`, `video/sapphire.tsv`, the E-* seams and `sdk.md`. No manuals were opened; the product facts come from the project's cached public-manual evidence and from common product knowledge, noted per row.

Seed: `python3 random.seed(1213); random.sample(pool, 12)`, where the pool is the 100 IDs minus AE001, AE004 and the 5 blocked rows. It drew AE011, AE022, AE027, AE038, AE045, AE053, AE066, AE068, AE072, AE074, AE076 and AE081. AE001, AE004 and the blocked AE083, AE088, AE089, AE091 and AE098 were added, for 19 rows. AE019 is one extra out-of-sample counterexample and is not counted.

Checks: operations, ui, acceptance (pass-through) and comparison on every row, plus blocked-reason on the 5 blocked rows: 81 checks.

| verdict | checks | share |
|---|---|---|
| ok | 53 | 65.4 % |
| doubtful | 15 | 18.5 % |
| wrong | 13 | 16.0 % |

- **Rows:** 9 of 19 rows have at least one `wrong` check (AE001, AE004, AE011, AE022, AE045, AE053, AE068, AE076, AE081). 5 rows are fully ok (AE072, AE074, AE088, AE089, AE091).
- **Error rate (seed 1213):** wrong checks are 16.0 %, and wrong plus doubtful reaches 34.6 %.
- **By check:**
  - Acceptance is the weakest column: 7 wrong and 2 doubtful of 19.
  - Operations: 3 wrong and 4 doubtful.
  - UI: 2 wrong and 5 doubtful. The usual miss is an on-comp handle surface or a dock panel.
  - Comparison is mostly fair: 1 wrong (AE011 names a native mesh tracker that does not exist).
- **Blocked rows:** 3 of the 5 blocks are real policy (network, third-party IPC). AE083 is a design gap. AE098 hides a native host gap.

### Pattern

The acceptance tests were written to prove refusals and invalidation: bake offers, stale fits, locked targets and cycle rejection. Those parts are good. But for 7 rows they are the only assertions, and a plugin that does nothing passes every negative test. Each acceptance needs at least one **positive, numeric assertion on the product's core output**. AE027, AE038 and AE072 already do this well.

## Worst three errors, with corrected cells

### 1. AE068 Workflower: a no-op implementation satisfies the expected value

Squaring white (1.0) per member leaves it unchanged, so the expected 0.5 is also what you get when no effect is applied.

- acceptance (corrected): `A 0.6 grey member at 50 % opacity over black, plus an unselected 0.6 grey layer. Square linear colour on the group. The member pixel must be 0.18. Squaring after the composite gives 0.09; no effect gives 0.30. The unselected layer stays 0.6. Lock an added member and reject the entire refresh. Repeat after the controller is renamed.`

### 2. AE001 Sapphire: the operations miss the suite's core, and the acceptance has no pixel assertion

- **The core is missing.** 207 of 298 Sapphire effects list a Mocha Project mask. 78 take a Matte or Background port. 21 are Time Effects (`video/sapphire.tsv`).
- **The acceptance covers bookkeeping only.** A Builder whose children are identity kernels passes it.
- operations (corrected): `raster.effect,raster.transition,nest@1,nest.entry,layers.layer,temporal.at,temporal.atlas,job,interact@1,asset.preset,ui.page,ui.preview,missing:child-feedback,missing:sampled-mask`
- ui (corrected): `workspace (Builder, Flare Designer) + inspector + viewer handles + preset browser`
- acceptance (corrected): keep the current text and add: `A Glow child at zero strength is bit-identical to its input, and at strength 1 a fixed over-white point gains halo energy without clipping. A Dissolve at t=0.5 equals 0.5A+0.5B within 1/1024. A child restricted by a planar mask changes no pixel outside the mask. A Trails child reads the previous frame: a cold seek and a sequential render give the same frame 10.`

### 3. AE081 Expressionist: only the failure path is tested

A panel that never writes an expression passes, because the old expressions stay intact.

- acceptance (corrected): `Target two unlocked properties. Both receive the same bound plan and evaluate to the expected value at an interior tick. An evaluator error reports its line and column. Then lock one target and check that the offending target is shown and both old expressions stay intact. Compare the authored sources without evaluating the rejected draft.`

Close runners-up:
- **AE004 Mocha:** no step checks track accuracy or patch pixels, and the row omits exporting corner-pin keys and masks to the host.
- **AE053 Duik:** IK is never checked numerically.
- **AE045 ScaleUp:** a bilinear resize passes.

## Strongest counterexample

**AE019 Video Copilot Element 3D** is not sampled but was found while checking the recurring gaps. Its defining workflow is rendering 3D models locked to the comp's 3D camera, usually from a 3D camera track. The row lists only `missing:sampled-light`, and its acceptance asserts that "the composition camera stays fixed". `scene@1` is withheld ("No typed per-sample camera and light binding", sdk.md:421), so the join's operations cannot express Element 3D's core use.

Corrected cells:
- operations: add `missing:sampled-camera`
- acceptance: add `Drive the comp camera from a 60-frame track; a model placed on a tracked ground point stays within 0.5 px of it on every frame, or the binding is refused.`

The same gap caps Particular, Form, 3D Stroke, Stardust, FreeForm and Nebulosity (7 rows). None of them is falsely marked full, but Element 3D's row hides it.

## Missing SDK operations that recur

| Gap | Rows naming it | Sampled rows that need it but omit it |
|---|---|---|
| Sampled host camera and light (`scene@1`, withheld) | 7 `sampled-camera`, 4 `sampled-light` | AE019 (camera), AE022 (light) |
| Sampled host geometry as processor input: masks, contours, glyphs, outlines, guides, bridges, mask pairs, painted bounds | 8 (`sampled-mask`, `live-contour`, `sampled-outlines`, `sampled-glyphs`, `sampled-guides`, `sampled-bridges`, `live-mask-pairs`, `live-painted-bounds`) | AE001 (Mocha masks on 207 effects), AE038 (Twixtor Pro mattes) |
| Bounded user-program execution (fuel-metered, one transaction) | 6 (`user-program`, `user-loop`, `script-file`, `script-button`, `script-action`, `executable-widget`) | AE083 block (design gap) |
| Network, peer and remote access | 7 (`remote-*`, `federated-search`, `geocoding-and-tiles`, `account-download`, `live-peer-session`) | policy, correctly blocked |
| Adopting generated media as a project asset (`tx.add_asset`) | 3 | AE045 |
| Ordered selection (click order) | 2 | AE053 |
| `extent@1` for `raster.effect` (output larger than input) | not tagged | AE045 detours through job and file adoption |
| Analysis write-back to host animation and masks (track → keys, spline → mask) | `animation.bake` 1 | AE004 omits `tx.keys_set` and the mask write; it is an existing operation, not an SDK gap |

On-comp handles (`interact@1`) exist in the SDK. Rows AE011, AE022 and AE053 omit them from operations or UI, so this is a row error, not an SDK gap.

## Scope notes

- No commits, builds or network access.
- The products' current manuals were not reopened. Product-workflow claims for Lockdown, FreeForm, Twixtor Pro, Duik, Zorro and Element 3D rest on common product knowledge and should be checked against their public pages before the cells are changed.
- Sapphire figures come from `video/sapphire.tsv`.
