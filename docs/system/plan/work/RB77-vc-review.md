# RB77 · VectorCraft VC010 round 5

13 December 2026 UTC · Opus 5.5 High · independent correctness review of `P10-vectorcraft-gates/vectorcraft.tsv:11`

**Reject VG3/VC-R1.** Round 5 closes RB56's interval guest, and the narrowed offset credit is stated in case 7. A wrong host still passes with probability 1. Its cache key rounds anchor x to 0.25 pt and keeps y exact. Every scheduled anchor edit either moves y or moves at least 0.5 pt, so the host never serves a stale result in the gate. A real user's 0.10 pt horizontal nudge gets the old offset. This is the X70 rule 1 mirror of RB23's one-sign escape. Two smaller passing faults follow from X70 rules 2 and 3. The product column still reads as if any user-chosen distance were credited.

**Measured.** From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` printed `acba408cb638692a`. This matches the manifest line `VG3/VC-R1 VC010 acba408cb638692a RB77-vc-review.md,RB78-vc-review.md`. [Row](P10-vectorcraft-gates/vectorcraft.tsv#L11) · [Manifest](P10-vectorcraft-gates/gates-vectorcraft.tsv#L2)

## Finding 1 · A cache blind to short horizontal moves passes

**Paper.** Take any passing host. Change its effect cache key so that each anchor and handle x is stored as `round(4x)` while y keeps its exact `f64` bits. Hash and equality both use the rounded value. Everything else stays correct, including truthful receipts. This is a one-class fault in the anchor class. The row leaves only three-class and edit-adjacency faults uncredited, so this fault is in scope. The pinned key hashes exact bits for both axes (`plugins-vectorcraft@98524ed58d7e:crates/plugins/src/effect.rs:150-157`, equality at `:215`). The wrong host differs from it in one expression.

**Why it passes.** The key changes whenever y changes. If y is unchanged, it changes whenever x moves by 0.5 pt or more, because `round(4(x+0.5)) = round(4x)+2`. Every anchor edit in the row has one of those two properties:

| Scheduled anchor edit | Deciding property |
|---|---|
| 36 fixed small steps: signed `dy` in {±0.05, ±0.10, ±0.20} pt on the top S1 anchor from six prestates | y changes |
| History fork: (0, −0.10) pt | y changes |
| Case 4: (1, 0) pt with the provider removed | x moves 1 pt, and no dispatch happens |
| Held walk `v` and third value `v′`: 0.01 pt grid, length in [0.5, 2] pt | y changes, or x moves at least 0.5 pt |
| Return pass and Undo of an anchor edit | The same vectors reversed |
| Scale walk step, prestate scale 1.10 and the scale return | Every S1 anchor's y changes, because no scale origin lies on all five vertex rows |
| Coordinate plates (S3 at −52, 552 pt in x or −52, 308 pt in y) | Moves of 92 to 512 pt |

The pass probability is therefore exactly 1 over all eight draws, for every seed. A user who nudges the top S1 anchor right by 0.10 pt keeps the old key. The host then draws the pre-edit offset. Near the tip, D changes by up to 0.0911 pt at sample points, which is 91 times eps. The right-band grid centre (63.75, 24.50) pt is filled in the reference and empty in the stale result.

**Measured.** The probe models F0's pentagram near the top tip, with D as the distance to the five chords and a nonzero or even-odd inside test. It reproduces the row's fixed `dy` witnesses for prestates 0000 and 1000 exactly. All 24 listed centres are eligible, and the weakest nine-sample clearance is 0.002669253 pt, the same value as the P10e report. It then checks the wrong host against 40 scheduled anchor transitions, including the eight recorded draws' `v`, `v′` and their reversals from `~/.cache/p10e-1213/recorded-values.tsv`, both unscaled and at 1.10. The key changes in all 80 cases. Over every 0.01 pt grid vector with length in [0.5, 2] pt, at 400 anchor positions, the key changed in all 47,121,600 checks. For the 0.10 pt horizontal nudge the key is unchanged and the stale result fails the witness. The probe exited 0. [Probe](/home/ash/.cache/rb77-1213/probe/src/main.rs) · [Output](/home/ash/.cache/rb77-1213/probe.log)

**Minimal fix (measured feasible).** From each of the six prestates, also issue each signed `dx` in {±0.05, ±0.10, ±0.20} pt on the top S1 anchor, under the same rules: restore the prestate, prove a warm hit, check the first delivery, use both admitted bands and the full current-input SHA-256. Use the row's existing admission rule unchanged. The probe found an admitted left and right centre for all 36 new transitions. The weakest nine-sample clearance is 0.002708135 pt, above the 0.002669253 pt of the existing `dy` controls. For prestates 0000 and 1000 the left centres are −0.20:(56.25,24.00), −0.10:(56.25,24.50), −0.05:(56.25,24.50), +0.05:(55.50,27.00), +0.10:(56.50,24.00) and +0.20:(56.50,24.00) pt. For these horizontal moves the right band is the left band of the opposite sign, mirrored to 120−x. The full table is in the probe output. Add one null: "A warm host whose key or dirty check ignores sub-0.5 pt horizontal anchor moves fails the `dx` rows." Under X70 rule 1 this is the general form: every fixed translation step runs on each document axis with both signs.

**A narrower variant.** A dirty check that skips sub-0.25 pt moves of any anchor except the top S1 anchor also passes with probability 1. Fixed small steps touch only that anchor, and walk moves are at least 0.5 pt. This is an identity-dependent fault. It belongs to the same class: no fixed small step reaches a second anchor. Moving the drawn vertex k as well, with the same six signed steps on each axis, would close it. I did not measure admission for drawn vertices (hypothesis: the same rule applies because each vertex has the same local tip geometry).

## Finding 2 · A stale saved rendition adopted on reopen with the provider present

**Paper.** Case 4 makes the session stop drawing a stale rendition after the (1, 0) pt anchor move. V6 then "marks the rendition stale or drops it". No case reopens V6, or any file whose rendition fails to match its input, while the package is installed. Every file the walk reopens was saved with a current rendition. Consider a host that, on open with the provider installed, primes its cache from the saved rendition under the object's current input. It ignores the stale mark and the rendition's bound input hash. This host passes every scheduled reopen with probability 1. A user who reopens V6 with the package installed sees the stale offset until their next edit of that object. The row claims renditions are "used only when they match the request" (V15, `apps/vectorcraft.md:347-350`), and case 4 says the stale rendition "is no longer drawn". This is the tier X70 rule 3 asks to force.

**Fix.** Add to case 4: reopen V6 in the native profile with the package installed. The first canvas delivery must come from a fresh dispatch on V6's current input, captured by `obs.first_delivery@1` and `obs.handoff@1`. It must pass the case 1 oracle for the moved input, and its receipt must bind that input's SHA-256. The stale rendition must never reach a sink. The case holds whether V6 marked or dropped the rendition.

## Finding 3 · The writer's tie plate covers two of seven binades

**Paper.** Case 8 fixes four decimal ties: x=99.1875 and 108.8125, y=209.1875 and 218.8125 SVG units. They cover both parities on both axes, but only the binades [64,128) and [128,256). The credited geometries project to roughly [8.3, 619.7] SVG units: the x=−52 plate's disk starts at 8.3, and the x=552 plate's disk ends at 619.7. That range spans binades [8,16) through [512,1024). An exact three-decimal tie is an odd multiple of 1/16. Offsets computed from trigonometry or offset curves almost never land on one. The only scheduled ties are the four designed ones at d=4.8125 pt. Consider a writer that rounds ties away from zero only at or above 256 units, for example through a separate large-value path. It passes with probability near 1, which is hypothesis, not measured. The row compares raw coordinates exactly with the rounded reference. So this is a claimed property, not an error the within-tolerance clause leaves uncredited.

**Fix (X70 rule 2).** Add one fixed known-good return with exact ties of both parities on both axes in every binade the credited projection reaches: [8,16) through [512,1024). Place it at the F0 and coordinate-plate S3 sites. The four existing ties already show that the frozen writer profile and oracle can express this.

## The three requested checks

| Wrong implementation | Result | Deciding clause |
|---|---|---|
| 1a. Guest wrong only on the west or south side of S3 at 3.25, 7 or 8.5 pt (for example 8.25 pt westward at d=8.5) | **Fails** | Case 7 runs the inner witnesses z±qu and outer witnesses z±(d+0.55)u on both axes. It also compares both endpoints of both axial intervals. At d=8.5, (31.60,150) pt fills in R and is empty for the guest. At d=3.25 southward, a radius of 3.125 pt leaves (40,153.20) empty. The whole oracle also runs at every plate. Oracle (1) puts the shifted boundary 0.25 or 0.125 pt from D=d, far beyond 0.051 pt. |
| 1b. Guest wrong only on inward-facing boundaries at those distances (the S5 hole and the star's concave corners) | **Fails** | "At every plate the whole oracle … pass." The S5 hole shrinks to radius 6.75, 3, 1.5 and 1 pt at 3.25, 7, 8.5 and 9 pt. Oracle (1) checks every hole segment, and oracle (2) checks the centre (150,150) pt, with D−d of at least 1 pt. A negative distance (inset) is declared uncredited. |
| 1c. Wrong only on one axis of a fixed small step | **Passes** (Finding 1) | The fixed controls issue only `dy`. The walk issues only moves of at least 0.5 pt. |
| 2. Does any step admit an offset that is not a plate, and is it credited? | Yes. Credited only at its exact value | The held draws admit d, d′, d″ and d‴ on the 0.0001 pt grid in [3,6] pt. Fixed controls use 3.7, 3.7023, 4.0471, 4.8125, 4.8177 and 4.818359375 pt. Case 7 says "Credit the fixed samples and exact realized draws in the prescribed geometries" and "Between scheduled inputs, arbitrary piecewise errors in offset or coordinate remain uncredited". No clause credits [3,6] or [3,9] pt as an interval. RB56's guest stays caught by the 8.5 pt plate, and faults in other sub-intervals are declared uncredited. The interval fault does not reopen as a credited claim. The wording issues are below. |
| 3a. Writer emits correct raw coordinates and `preserveAspectRatio="none"` | **Fails** | Case 8: "Require absent preserveAspectRatio or the explicit default xMidYMid meet." With the exact viewBox the transform is still the identity, so only this clause catches it. It is a consumed field that `obs.file_fields@1` reads from the closed XML. |
| 3b. Writer emits a viewBox off by one decimal, for example `0 0 628 384.1` | **Fails** | Case 8 fixes `viewBox='0 0 628 384'` and binds root dimensions from the actual XML. The reader also consumes it. Under meet, the scale is 384/384.1 = 0.99974, which moves reimported points by up to about 0.16 pt at x≈620. That fails the reimport geometry comparison and the artboard [0,628]×[0,384]. Off by one decimal in the width or height instead fails "width=628, height=384". |

## Hard counterexample: the product claim

**No.** The row does not meet the product claim of a live offset at a user-chosen distance. The installed joins row lists `vector.effect,interact@1` on the Appearance row: the user sets the distance, and `interact@1` drag handles are the dragging route. `apps/vectorcraft.md:493` maps VC010 to "Drag effect controls". The candidate credits 12 fixed offsets (3, 3.25, 3.7, 3.7023, 4.0471, 4.8125, 4.8177, 4.818359375, 6, 7, 8.5 and 9 pt) plus each draw's four realized values, and only in the prescribed geometries. A user who types 5 pt or 8 pt, or drags to any other value, gets an uncredited result. The narrowing is stated only inside case 7. The comparison column's "Open and not credited" list does not mention it, the status reads plain `paper+converted`, and the evidence column says only "sampled offset coverage".

**Exact wording.** Put this at the start of the comparison column's list, so it reads: "Open and not credited: offset distances other than 3, 3.25, 3.7, 3.7023, 4.0471, 4.8125, 4.8177, 4.818359375, 6, 7, 8.5 and 9 pt and each draw's realized d, d′, d″ and d‴, and geometries other than F0, its coordinate plates and the drawn fixtures, so a user-chosen distance is not credited; signed insets; interact@1 drag handles, …". In the evidence column, change "subset VC-R1 (geometry offset arm only," to "subset VC-R1 (geometry offset arm at the sampled distances only,". The status token can stay `paper+converted`, because its grammar has no qualifier.

**Wording inside case 7.** "Arbitrary piecewise errors" can be read as leaving non-piecewise errors between samples credited. Write "Any error at an unscheduled offset or coordinate remains uncredited." Also, "points beyond these limits are uncredited" follows both the offset limits and the coordinate limits. By contrast it can suggest that offsets inside (3,9) pt are credited. Write "coordinates beyond these limits".

## RB56 closure

| RB56 finding | Round 5 | Check |
|---|---|---|
| Interpolating guest in (8,9) pt | Closed | At d=8.5 the reference east boundary is at 48.50 pt and the guest's at 48.25 pt. (48.40,150) pt fills in R only. The probe was not rerun for this, because the paper arithmetic is exact. The P10e control log reports exit 1 for the mutant (not rerun by me). |
| The same fault in (3,3.5) and (6,8) pt | Closed for the named mutants. Other sub-intervals are declared uncredited | The radii are 3.125 and 6.50 pt, so the witnesses at q=3.20 and 6.90 pt fail. |
| Group transform instead of baked coordinates | Closed | Case 8 compares raw absolute coordinates with the rounded T(x,y)=(x+64,y+64) and allows no art transform. |
| Changed root `preserveAspectRatio` | Closed | The explicit clause (check 3a). |
| Stroke defaults, `xml:space`, retained extras | Closed | Resolved no-stroke, empty retained extras, and "inert only when they leave all consumed fields at the fixture values". |
| Stale result after a sub-0.25 pt move in scaled geometry | Closed for y. **Open for x** | Finding 1. |
| Dates, title and view state on a correct host | Closed | Case 3 fixes created and modified to 1800000000, the stem VC010, and frozen view, layer rows and grid. |

RB57's stale round-4 hash paragraph is gone from the round-5 section. The report says it is corrected, and the round-5 header and manifest agree with the live hash.

## X70 rules

| Rule | Status in round 5 | Gap |
|---|---|---|
| 1. Symmetry closure of every fixed geometric witness, and every translation step on each axis | Met for the case 7 plates, coordinate plates, precision witnesses, fork witnesses and writer ties | **Not met for the fixed small steps** (Finding 1). Reader ties: the row's two files carry the tie in x only. The P10e report says "Each midpoint is tested in both axes", and its probe has a y control (`checks/control-binary-tie-y-up.log`), but the hashed row does not. Add a y-tie file or correct the report. Normally both axes go through the same cast in the pinned importer, so this is a minor gap. |
| 2. A complete conversion plate per value conversion | Partly met | The native f64 offset read-back samples [2,4), [4,8) and [8,16), every binade of the credited offsets. The reader ties sit in one binade [64,128). The writer ties sit in two of seven binades (Finding 3). |
| 3. Every cache tier forced and confirmed from outside | Partly met | The memory tier is primed, and a proven warm hit is required per sink through receipts and `obs.handoff@1`. The saved-rendition tier is forced only with the provider absent (case 4). **Its provider-present stale path is never forced** (Finding 2). |
| 4. A wrong-implementation catalogue as an admission filter | Not adopted in the row | The report's 54 negative controls are probe evidence, and the row does not bind them. Most kills in VC010 are deterministic fixed cases, not draw-dependent, so the effect is small. X70 is still proposed (trial PX15), so this is a note, not a finding. |

## X67 (10)–(13) as applied to vector geometry

- **(10) Covering-array states.** Six four-bit prestates give all four pair values in each of the six column pairs, with the anchor as the varied edge. The varied edge moves on one axis only (Finding 1).
- **(11) Out-of-range input with fixed endpoints and a stated credited range.** Fixed offset limits are 3 and 9 pt, and the signed coordinate plates sit at −52 and 552 pt in x and −52 and 308 pt in y. All of them lie inside the artboard [−64,564]×[−64,320] pt, so no writer clipping is involved. The row now credits a sample set instead of a range. That is sound. It meets (11) in form only if the lead records that a stated sample set counts as the credited range. Otherwise (11) needs an amendment.
- **(12) Order redraw.** The fill rule cannot be the last class. The third value differs from both earlier values. The return pass skips a class only when it is already at baseline.
- **(13) Writer-transformed references.** Case 8 projects through T, rounds to three decimals with ties to even, then models the f32 reader. Both stored reads compare against that projection, with the extra 0.000751 pt allowance.

## MX1 classes

| Class | Round 5 |
|---|---|
| Known fixture lookup | Reduced by eight post-freeze geometries. A finite fixed family can be recognised, and credit is limited to it. |
| Key omits a dependency or weaker identity | **Open.** Rounded x passes (Finding 1). Settings-only keys, A2 aliasing and full-input hashes are covered. |
| Partial refresh or skipped direction | **Open on the x axis** (Finding 1). Both y signs and both bands are covered. |
| Undo counter or missing alternate | Covered by the third value and the equal-depth fill fork. |
| Collapsed history or poisoned draft | Covered by case 3 Undo/Redo and the held Undo and returns. No draft route. |
| Damaged hit hidden by the final mix | Whole return captured before clipping (`obs.handoff@1`). |
| Invisible legal edit or clock | Per-transition admission. Dates frozen. |
| Quantizer-grid coincidence | Off-grid draws, binary16 control and midpoint at 4.818359375 pt. |
| Arithmetic within tolerance, signed zero | Declared uncredited inside the comparator. Writer tie parity is outside it (Finding 3). |
| Missing side, seam, endpoint or limit | Plates on both signs and axes. **The fixed small steps are one-axis** (Finding 1). |
| Declaration stands in for consumption | Captures at frozen operand seams. The test guest's readback is a cross-check. |
| Guard ignores an identity or stage | The receipt envelope names package, entry, occurrence, object, sink and attempt. |
| Wrong sink, route or reopen source | **Open for provider-present reopen of a stale rendition** (Finding 2). Otherwise first delivery per sink. |
| Unchecked file fields | Native envelope and decoded document, and XML profile with retained extras. |
| Route outside the declared surface | `vector.effect@1`, permission none. UI drag, Bake and PDF are uncredited. |
| Normative text outside the row | The y reader tie lives only in the probe and the report. |
| No replayable witness | Recorded ticks with exact replay (below). |
| Ambiguous domain or units | Points, SVG units and f32 conversion are named. The product-column wording is the remaining ambiguity. |
| Sampling cannot separate algorithms | Named interpolation, clamp and rounding mutants are killed. Unsampled offsets are uncredited. |

## Capability trace

A user applies a live offset, edits the source path, saves and exports. That uses `vector.effect@1`, permission none. The app seam is `plugins-vectorcraft@98524ed58d7e:crates/effects/src/geometry.rs:543-576` (dispatch, with failure returning the input). The cache key is `crates/plugins/src/effect.rs:126-163`, the anchor edit is `crates/engine/src/cmd/addons/pathtools.rs:558-586`, and the SVG bake is `crates/svg/src/export.rs:42-46`. The falsifiable test is the proposed `dx` rows. The null, a do-nothing guest, leaves the input outline, so the right-band centre (63.75,24.50) pt stays empty in both states and no row flips. The anchor-key mutation is my construction (hypothesis about likely bugs). The source lines are as read at the pin.

## Reproduction and limits

**Measured.** In `~/.cache/rb77-1213/probe` I ran `TMPDIR=../tmp CARGO_TARGET_DIR=../target cargo build -j 3 --offline`, then `../target/debug/rb77-probe`. It has no dependencies, and it exited 0. [Output](/home/ash/.cache/rb77-1213/probe.log)

**Measured seed replay.** I copied P10e's `replay-trace.tsv` and `recorded-values.tsv` into `~/.cache/rb77-1213/replay`. From there I ran the writer's prebuilt `~/.cache/p10e-1213/target/release/vc010-round5 replay replay-trace.tsv recorded-values.tsv`. It took about 7 minutes and exited 0, ending in `FINAL 8 admitted`. Every draw printed `pass=true`, for attempts 2–9. The inputs stayed byte-identical to the originals. The seed is feasible under the reference model. [Replay log](/home/ash/.cache/rb77-1213/replay/replay.log)

**Not verified.** No VectorCraft build, Wasm dispatch, real cache, native or SVG file, or importer ran. My tip model covers only the S1 neighbourhood of the top anchor. It agrees with the row's 24 fixed `dy` witnesses and with the report's minimum clearance. Finding 2 is paper reasoning about the proposed V15 adapter, which does not exist at the pin. Finding 3's pass probability is a hypothesis. I did not run RB56's or P10e's mutant controls.

**Summary.** I wrote one file and one scratch probe. There are three passing wrong implementations: one measured at pass probability 1 and two on paper. For the three requested checks, the one-sided plate guest and both SVG root faults fail, and the narrowed credit holds at the exact draw values. The hard counterexample gets exact wording for the comparison and evidence columns. I tabled 7 RB56 items, 4 X70 rules, X67 (10)–(13) and 19 MX1 classes.

Verdict VC010: reject acba408cb638692a
