# CV24 · Round 15 confirmation

13 December 2026 UTC. Confirmation 1 of 2, Sol High. I checked the installed rows at plugins-home `37a6cf4`. The existing `xtask joins docs --hash` gave `15aa484dcf0c99e2` for PR071 and `aeff5667df916de1` for AE029. The catalogue SHA-256 is `c3b6d4bd6d99741b73376b0fbf24521092eb52a733c885b3153743b4572b0d0b`. Both rows fail the amended X70 pinned-host positive control. [PR071](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/filmcraft.tsv:71) · [AE029](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/effectcraft.tsv:30) · [X70r §5](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/X70r-convergence.md:204)

## Decision-changing findings

**PR071 · The correct N2 ProRes route supplies encoded f32 RGB.** [Conversion] says that N2 SDR export uses `Image::over_black_rgba8` with opaque alpha, then requires converter plates at the actual consumer. N2 selects software ProRes 4444 with `alpha:false`. ProRes sets `float_frames` even for SDR. The pinned `Pipeline::finish` takes the `srgb_floats` branch, returns an empty RGBA8 buffer and supplies three f32 lanes per pixel to the encoder. The 8-bit table branch is below that return. The pin has a test asserting this buffer shape for ProRes. At the reference guest's frame-0 red anchor (25,24) px, linear red is exactly 0.25. The pinned ProRes input is `0x3f097f4d` = 0.537098706 encoded units. The required 8-bit conversion gives 137, equivalent to 0.537254930 if normalized. A correctly observed ProRes consumer therefore fails the required live LUT export plate. A post-encode tolerance of 8 codes cannot satisfy an exact comparison at this earlier boundary.

FilmCraft `05825bc05f5a`, `crates/export/src/settings.rs:586–594`, `pipeline.rs:252–254,348–384,589–607`, `job.rs:787–797`, `ten_bit_tests.rs:114–138`. The row can keep the exact LUT plus alpha comparison on Program preview and specify the real `srgb_floats` plate on ProRes. The no-op guest leaves the anchor black. The covered guest supplies the float value above to the actual CPU writer. This uses the supplied-pixel `raster.effect` workflow, permission family none. [N2 export settings](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/N2-writer-path.md:126)

**AE029 · The required EXR channel RAM hit is absent in the picture-only positive.** [Tiers] requires one independently observed hit for EXR channel RAM on each sink, after eliminating the competing stores. The row's full RGBA footage plus Coverage guest uses the ordinary picture reader. The pin obtains a channel plan only for a file read by an enabled auxiliary-channel effect. After constructing the picture, `picture` drops every picture channel the project has no auxiliary reader for. With just R, G, B and A and no such reader, all four IDs are removed. `keep_only` removes the empty batch from RAM. The correct ordinary repeat can hit the converted footage image, read channel disk if enabled, or decode again. The isolated channel RAM read cannot happen in the serial positive fixture. The disk write cost controls do not change the RAM retention policy. The model printed four decoded, zero retained, and four retained in a separate explicit auxiliary-name control.

EffectCraft `c365cc90aa69`, `crates/media/src/pool.rs:714–723,1498–1506,1791–1814`, `exr_planes.rs:1457–1469,1500–1507,663–725`, `crates/engine/src/session/render.rs:231–259,265–277`. If channel RAM is credited, the row needs a named native auxiliary consumer, the exact channels it requests and a fixed fixture proving that consumer makes the hit. A cold-only consumer would still leave no qualifying hit. For the supplied-pixel `raster.effect` workflow, permission family none, the footage decode and the preview pack are separate seams. The dirt workflow is held outside this check. [Installed tier clause](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/effectcraft.tsv:30)

## Enumerated closures

Counts below come from the row language. The probe uses small models for the named boundaries. Geometry discrimination used a constructed lit cross and corner plate. The walk perturbations use the installed fixed replay's canonical geometry, with some values varied. The writer and cache findings above follow from the pins.

| Axis | Re-derived membership | Result |
|---|---|---|
| Padding shifts and orientations | 17 × 17 = 289 integer shifts, including (0,0), on each first-pass input. Identity, x-flip, y-flip and half-turn on each of 128×96 px and separately built 96×128 px. 9,248 PR071 and 11,560 AE029 plane requests for the four and five named inputs respectively, before route or sink repeats. | Complete as a geometry schedule. The lit-cross model had 10,336 active side-policy checks per input over the eight poses, with minimum change 0.009361112 linear. Each clear-line exception mapped to a zero witness. The four independent repeat/reflect choices at each corner were visible in all eight poses. Real cropped runner inputs remain unverified. |
| AE029 seam grids | `u,v ∈ {23,25,27,29,31}` px, 25 grids. Four touching corner pixels include both diagonals. Four more placements straddle straight seams on both axes, on both sides. Eight directions from a touching probe test reach one and two. The transpose swaps grid sides. | Complete for the stated grid and seam directions. The 1,600 direction × grid × pose tests had minimum second-ring delta 0.001468658 linear. Normalizing the faint crossing by one instead of nine changed it by 0.000119985 linear even at the directional minimum. |
| Value ramp | 43×32 = 1,376 sites at 3 px pitch. RGB endpoints and reference alpha zero enter the gap calculation. 14 five-milliunit intervals each supply two strengths, plus 0.25 and 0.50 give 30 plates per route. | Both meet δ = 0.01201 linear. Max RGBA gaps were (0.012000561, 0.001054585, 0.00069093704, 0.00072675943) for PR071 and (0.007637024, 0.001054585, 0.00069093704, 0.00072675943) for AE029. Narrower bands and unlisted multi-source sums have only explicit controls, as stated. |
| Cache-edit geometry | Seven binary classes give 448 single-edit edges across the subsets. The six covering states cover all four settings of each of the 15 pairs after excluding the tested class. Both signs of 1–3 px edge moves. Axis-only translations from the stated baseline. AE029 repeats with 2 px horizontal feather. | The schedule has the stated pair coverage. The reference calculation covers original and edited states, pre- and post-translation comparisons at their named boundaries, and the separate opacity-then-edge sequence by inspection. Three other classes together, general adjacency, and persistent small linear errors are uncredited in both rows. The probe measured a subset of the full walk geometry and no native edits. |
| PR071 bypass conversion | RGB indices 0–4095, 4,095 actual adjacent f32 boundary pairs, nominal midpoint triplets and representatives. Alpha codes 0–255 and 255 actual boundaries with parallel nominal tests, only on the alpha-carrying preview path. Signed zero, in-domain binade marks and adjacent inputs, coloured partial alpha, random plate. Compare selected bytes and opaque Program texture separately. | Fixed set and reference guest preview model pass bitwise. The fixture count covers every LUT quotient and alpha output code on the real preview operand. The required ProRes LUT path fails the source positive control above. |
| AE029 output encoding, preview pack and EXR | Signed gamma output transform separately from preview packing and EXR decoding/flooring. Exact signed half values and midpoint triplets through ±65,520, including subnormals. Both finite repair paths take all 65,536 raw words. Independent signed and alpha lanes, partial alpha and per-conversion random plates. EXR includes signs and the finite-limit neighbourhood. | Every half magnitude, sign and midpoint member tested in the integer packer against a separate binary64 midpoint-search oracle. Both raw finite rules agree. The packer has 253,952 scalar tests in the four-per-word schedule, extending beyond X70r's narrower 143,198-sample domain. The reference guest in the scalar EXR model differs from floored linear by at most 0.000000954. The frozen exponent, order, lane separation and actual consumed operand matter. Full native bit equality and file parsing remain unverified. |
| Cache tiers and provenance | PR071 has seven trials per route before task variations. AE029 names 18 tier/sink combinations per route. A tier has its own cold prime, same-consumer unchanged hit, rewrite and route-specific custody. Unlisted tiers and unforced time paths are uncredited. | AE029 channel RAM forcing fails the source positive control above. Other tiers were read as a specification. RN2 must bind composer, capture, first actual consumption and handoff to the same route and attempt. Both rows withhold provenance credit pending the X69 controls. No live custody claim passed this review. |

## Exact operands and the precision challenge

The bypass conversion fixtures start with known binary32 bits at the conversion call. A separate capture identity check catches a one-ULP nudge even when it packs to the same word. The known encoded triple gives `3800,3802,3800` in hex. The same values supplied as linear footage go through the gamma curve first and give `39ff,39ff,39ff` on the probe's target. On ordinary worked pixels, PR071 derives bytes from the live pre-conversion capture and AE029 derives the next encoding and pack from the live linear capture. These clauses leave space for legal differences in the upstream float calculation within 1e-5.

I reproduced the kind of precision flip in TA1 and RB74. For the opaque EffectCraft input `0x3e423d3b`, f32 `powf(1/2.4)` produced `0x3f001001` → half `3801`. Computing in f64 and casting produced `0x3f001000` → half `3800`. At the real packer operand both results pack correctly. Computing the expected word using the other precision would reject a correct packer. In round 15 the output transform explicitly freezes f32 and the packer ties bypass that transform. I found no residual FMA or ordering false rejection on these numerical comparisons under the pinned-operand reading. PR071 has a separate, actual consumer mismatch before ProRes. [TA1](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/TA1-tie-audit.md:100) · [RB74](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/RB74-tc-review.md:100)

## Stratified catalogue sample

I traced 91 IDs from all 30 named source groups. There were 49 plate and 42 host variations, split PR071 25/20 and AE029 24/22. The table states the row's failing clause for each sampled ID. Numeric families were checked with the probe or reduced to row anchors and stated gaps. The host cases are conditional checks on the requested driver observations. They are paper results pending RN2. The two `dim` samples use the source meaning “normalize by one instead of nine” because literally dividing the already normalized contribution by one is the identity. The catalogue descriptions should say which value is divided. [Catalogue](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/PX15-pixel-round15/catalogue.tsv) · [Original faint fault](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/CV17-gates-confirm.md:17)

| Source review | Sampled ID, named clause and kind | Discriminator |
|---|---|---|
| CV2-gates-confirm.md | `PR071-inclusive` Geometry (plate), `AE029-exclusive` Geometry (plate), `AE029-direct` Custody (host) | The specified strict edge changes one lit column; C4 separately demands writer refusal for the old plane. |
| CV4-gates-confirm.md | `PR071-ignore-2` Walk (host), `PR071-none` Custody (host), `AE029-thumbnail` Walk (host) | Omitting edge reuses a changed composite. Refusing an enumerated translation omits its required output. The grey move keeps aligned means equal while B input changes. |
| CV5-gates-confirm.md | `PR071-ignore-4` Walk (host), `PR071-ignore-5` Walk (host), `AE029-ignore-4` Walk (host), `AE029-ignore-6` Walk (host) | Single-class witness changes sentinel, grey location or feather with a strict composite delta. |
| CV6-gates-confirm.md | `PR071-no-hit` Custody (host), `PR071-other` Custody (host), `AE029-ignore-1` Walk (host) | A cold retry or another sink cannot supply the required handoff. The isolated B edit changes the reference. |
| CV7-gates-confirm.md | `PR071-short` Planes (host), `AE029-ignore-5` Walk (host) | The full adjustment entry comparison includes the hidden tail. The isolated post-placement delta exposes the ignored translation. |
| CV8-gates-confirm.md | `PR071-edge-1` Geometry (host), `PR071-edge-2` Geometry (host), `AE029-first-paint` Custody (host) | Two- and three-pixel moves check the untouched bands. The first stale paint fails the RN2 consumption requirement. |
| CV9-gates-confirm.md | `PR071-offset-x` Geometry (host), `AE029-offset-y` Geometry (host), `PR071-half-in` Planes (plate) | Moves of the omitted axis alone change the result. Fixed near-threshold and off-half levels expose narrowing. |
| CV10-gates-confirm.md | `PR071-in` Geometry (host), `PR071-out` Geometry (host), `AE029-undo` Walk (host), `PR071-kernel-1` Planes (plate) | Both signs of short edge edits are forced. The third edit result differs from the discarded result. Lit red in (1,1.5] must contribute. |
| CV11-gates-confirm.md | `PR071-adjacent` Geometry (host), `AE029-red-cap-0` Planes (plate), `AE029-damage` Geometry (host) | Opacity then edge is a required pair. Capping 10 at 4 changes the entry. Translated warm states require current fringes/bands. |
| CV12-gates-confirm.md | `PR071-red-out` Planes (plate), `PR071-red-cap-1` Planes (plate), `AE029-red-out` Planes (plate) | The signed output must survive. The opaque 16 source and its lit neighbours expose a cap of 10. |
| CV13-gates-confirm.md | `PR071-red-cap-2` Planes (plate), `PR071-red-cap-3` Planes (plate), `AE029-moved-fringe` Geometry (host) | 16 is above either cap. The forceable translated feather states require the whole current result. |
| CV14-gates-confirm.md | `AE029-feathered-x` Geometry (host), `AE029-feathered-y` Geometry (host) | Single-axis moves repeat from states with feather enabled. A cache omitting the edited axis cannot give the required placement. |
| CV15-gates-confirm.md | `PR071-cap-1-0` Planes (plate), `PR071-cap-1-1` Planes (plate), `PR071-kernel-9` Planes (plate), `AE029-signed-file` Conversion (plate) | P0 fixes green at 0.95. The faint red witness must stay above 1e-5 and EXR must floor the signed negative sample. |
| CV16-gates-confirm.md | `PR071-border-0-0` Padding (plate), `PR071-border-0-1` Padding (plate), `AE029-border-3-0` Padding (plate), `AE029-border-3-1` Padding (plate) | At zero shift the lit cross makes all four named repeat/reflect substitutions visible. |
| CV17-gates-confirm.md | `PR071-gpu` Custody (host), `AE029-blue-again` Conversion (plate), `AE029-dim--1--1` Geometry (plate) | Actual delivery must have the CPU ancestry. The partial-alpha control exposes double association. The NW faint response exposes the original review's normalization by one. |
| CV18-gates-confirm.md | `PR071-lead-0-0-0` Padding (plate), `AE029-transform` Planes (host) | Shift +1 on x produces the triggering clear leading column with the opposite edge still lit. Translated-AE source must enter the guest before placement. |
| CV19-gates-confirm.md | `AE029-half-0-0` Conversion (plate), `AE029-half-1-1` Conversion (plate), `PR071-warm-gpu` Custody (host) | Pack bracketing has above-midpoint inputs and negative subnormals. Path binding rejects a warm GPU composition. |
| CV20-gates-confirm.md | `PR071-mixed-0-0-0` Padding (plate), `AE029-dim--1-1` Geometry (plate) | Shift +2 on x and the surviving opposite edge expose mixed padding. The NE corner fixture exposes normalization by one. |
| CV21-gates-confirm.md | `PR071-bytes-0` Conversion (plate), `PR071-bytes-1` Conversion (plate), `PR071-bytes-2` Conversion (plate), `AE029-half-0-3` Conversion (plate) | Pinned preview table rows distinguish dither, power 2.2 and the continuous curve. A lower-even encoded tie distinguishes away rounding. |
| CV22-gates-confirm.md | `AE029-nudge-0-0` Conversion (host), `AE029-nudge-0-1` Conversion (host), `PR071-strip-0-0-1-1` Padding (plate), `PR071-opaque` Conversion (host) | Capture identity catches both nudges, even if the word stays equal. Layer after +1 x retains the reflection line. Selected RGBA includes nonopaque alpha. |
| CV23-gates-confirm.md | `AE029-half-0-2` Conversion (plate), `AE029-half-1-4` Conversion (plate), `AE029-raw-disk-minus` Tiers (host), `PR071-short-entry-cli` Tiers (host) | The packer must preserve smallest normals and upper-magnitude RNE ties. Compare raw disk words and exact entry length before repair. |
| PX15-pixel-round15/report.md | `PR071-corner-0-0` Padding (plate), `AE029-corner-127-95` Padding (plate), `AE029-linear-pack` Conversion (plate), `AE029-no-decode` Conversion (plate) | The four corner-policy choices expose the diagonal tap on 2×2 blocks. The encoded-vs-linear tie triple visibly separates pack inputs and gamma-encoded EXR requires decode. |
| RB1-p04-review.md | `PR071-dots` Planes (plate), `AE029-dots` Planes (plate) | Fixed highlights and the independent plate put light at pixels beyond the two painted dots. |
| RB2-p04-review.md | `PR071-lookup` Planes (host), `AE029-lookup` Planes (host) | In both rows replacement changes pixels at the same frame and strength. Replayed frozen pictures fail the plane. |
| RB9-p06-review.md | `PR071-boolean` Planes (plate), `PR071-twice` Planes (plate), `AE029-clock` Planes (host) | At F3 the reference is 137 codes and the named wrong mask results are 188 and 99. C2's shifted layer uses its own tick. |
| RB10-p06-review.md | `AE029-ring1--1--1` Geometry (plate), `AE029-ring2-1-1` Geometry (plate), `AE029-draft` Custody (host) | The isolated direction controls expose both missing rings. C4 requires draft refusal with otherwise correct bytes. |
| RC5-p04-confirm.md | `PR071-kernel-8` Planes (plate), `AE029-kernel-8` Planes (plate) | Transparent untouched pixels and clear neighbours have specified alpha, with the black partial-alpha sample as a second discriminator. |
| RC6-p04-confirm.md | `PR071-baked` Custody (host), `PR071-fixed` Planes (plate), `AE029-rebuild` Custody (host) | No live dispatch, fixed strength on the 0.25 frame, or changed module identity respectively violate the required evidence or plane. |
| RV8-p06-verify.md | `PR071-relabel` Custody (host), `AE029-relabel` Custody (host) | Eligibility also requires actual origin, request and consumer binding. |
| X70r-convergence.md | `AE029-carry-0` Conversion (plate), `AE029-carry-1` Conversion (plate), `AE029-low-nibble` Conversion (plate), `PR071-pair-0-2` Padding (plate) | The lower-odd tie and its upper neighbour expose rounding and sticky-bit faults. The exact 0x3f00000b hits the named pack predicate. A (+2,+2) crop still lights the opposite x edge. |

## Admission and reproducibility

The admission relation reads the stored fixture, the independent reference and the stated transition margins. Catalogue variants and candidate results are absent from it. Fix the post-freeze proposal sampler, draw independently and redraw each trial using only that relation. Conditional on each trial being admitted, the eight samples remain independent draws from the same restricted fixture law. The rows do not pin the complete joint proposal distribution or an admission rate. I exercised eight deterministic perturbations per row on the canonical geometry, with a minimum 0.002999999 PR071 and 0.011258215 AE029 linear change over the 448 transitions and tested Undo/third/return paths. Baseline crossed-band minima were 0.016222795 and 0.322339360. This establishes working arithmetic on these perturbations. The independence argument comes from the stated admission rule. It supplies neither eight complete native admissions nor a numerical eight-draw survival probability.

From the scratch directory, with rustc 1.99.1, run the dependency-free probe and failure controls as follows.

~~~sh
cd /home/ash/.cache/cv24-1213
bash verify.bash
~~~

~~~text
geometry: 289 shifts × 8 poses; 4 PR plates and 5 AE plates give 9248 / 11560 required fixtures
padding cross: 10336 active per-frame checks; minimum 0.009361112; 128 corner-policy checks
seams: 1600 direction-grid-orientation cases, smallest faint divisor error 0.000119985, second-ring delta 0.001468658
walk: 448 subset transitions; 15/15 other-class pairs get all four states
FilmCraft preview: 26560 RGB and 2431 alpha fixed samples, 4096 table bytes, 12288 random pixels; mutant disagreements [19665, 632, 1724, 136, 2424]
FilmCraft actual ProRes sample (25,24): srgb_floats=0.537098706 / 3f097f4d, specified byte=137 / normalized 0.537254930
EffectCraft pack: 253952 fixed scalar tests, 65536 raw words (2048 repaired), 164295 supplemental lane checks, mutant disagreements [8185, 8192, 31744, 31744, 4]
EffectCraft pack ties: [3800, 3802, 3800, 3c00]; linear footage after encode [39ff, 39ff, 39ff, 3c00]; EXR last finite input 5a214508; reference guest EXR error 0.000000954
EffectCraft EXR picture-only prime: 4 planes decoded, 0 retained for the channel RAM repeat; explicit named-channel control retains 4
Precision example: linear 3e423d3b; f32 encoded 3f001001→3801, wide encoded 3f001000→3800
Eight perturbations per row, modelled walk/Undo/return and baseline edge minima [PR walk, AE walk, PR band, AE band]: [0.0029999986, 0.011258215, 0.016222795, 0.32233936]
submodel positive 0
shift-zero 101
shift-corner 101
shifted-transpose 101
transpose-pose 101
tile-grid 101
back-diagonal 101
tile-direction 101
seam-pose 101
ring-pose 101
ramp-site 101
strength 101
walk 101
plate 101
rgb-transition 101
alpha-transition 101
half-tie 101
finite-word 101
bad-preview 101
bad-half 101
film-positive 101
ae-positive 101
full-positive 101
~~~

The membership checks enforce unique in-domain cases and an independent required cardinality for each finite family. Dropping a single member fails the count. The negative pack and preview controls fail the bit comparisons. The full mode on the installed row exits 101 and names both pinned-source contradictions. The zero exit is for the numerical and fixture submodel. No app, actual guest, codec, cache or RN2 runner was executed. No hardware half implementation was linked, and no positive delivery credit follows. [Probe](/home/ash/.cache/cv24-1213/src/main.rs) · [Numeric output](/home/ash/.cache/cv24-1213/run.log) · [Failure checks](/home/ash/.cache/cv24-1213/verify.log)

Verdict PR071: reject 15aa484dcf0c99e2
Verdict AE029: reject aeff5667df916de1
