# R41 · Review of the host operation catalogue

> **Integrator note (Fable, 15 December 2026).** Task R41, returned by 08:20 UTC. Independent review of
> [D41](D41-host-operations.md). All 72 source locations opened (70 exact). Its plain answer: the first plugin can
> stay short and honest only if `inspect` prints, per editor, the extent, the refusals and the preview input. It
> counts 18 concepts for the Glow. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R41 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d · plugins-home design/three-editor/medium-ed2af48.
Opus Medium independent review; source reading and arithmetic only. Pins and every named input confirmed by
command before reading. Nothing was built or run. Locator numbers below are D41's locators in reading order (1–72).

## 1. Native evidence

D41 cites 72 locators (counted by pattern, 72 distinct, no repeats). I opened all 72: the 36 even-numbered ones
first, then the 36 odd-numbered ones, because every family row backs a claimed disagreement.

| Result | Count | Locators |
|---|---:|---|
| Exact (line is the cited fact, or its doc comment within 2 lines) | 70 | all others |
| Moved | 1 | 47 `plugins-filmcraft/crates/render/src/image.rs:126` is the bounds set-up; the inverse is at :113 and sampling at :138–143 |
| Wrong (cited line contradicts the cell) | 1 | 18 `plugins-photocraft/crates/algo/src/blur.rs:73` (doc at :72): "Samples outside `src` are transparent", against the cell's "repeated edge" |

Claimed disagreements, checked against the code:

| Family | Verdict | Reason from the code |
|---|---|---|
| Gaussian | Confirmed, PC cell wrong | EC boxes above σ .05 (`plugins-effectcraft/crates/raster/src/blur.rs:189`), FC above .3 with a size cap (`plugins-filmcraft/crates/render/src/effects.rs:847-849`). PC uses the sampled kernel up to σ 4 with transparent outside (`plugins-photocraft/crates/algo/src/blur.rs:72-73`) and boxes above 4 with repeated edges (`plugins-photocraft/crates/algo/src/blur.rs:189`, :313-314). PC therefore disagrees with itself at σ 4. PORT1 "Six traces" B repeats the error |
| Threshold | Confirmed | EC `luminance` 709 on straight working values, `>=` (`plugins-effectcraft/crates/effects/src/stylize2.rs:555`, :565); clear pixels returned untouched (:558), not blackened. FC strict `l > lo && l < hi` on sRGB-encoded Y709 (`plugins-filmcraft/crates/render/src/gpufx.rs:854-857`). PC U8 `>` with −50 bias, U16 `>=`, F32 against the rounded byte level (`plugins-photocraft/crates/compose/src/adjust/channels.rs:52-54`) |
| Levels | Confirmed | FC encodes, clips, then `powf(g)` (`plugins-filmcraft/crates/render/src/gpufx.rs:849`); PC float uses signed `powf(1/g)` without clip (`plugins-photocraft/crates/compose/src/adjust/tone.rs:489`); EC master then channels plus alpha (`plugins-effectcraft/crates/effects/src/color_fx.rs:316-331`) |
| Curves | Confirmed | EC master then channel (`plugins-effectcraft/crates/effects/src/color2.rs:192-193`); PC channel record then master (`plugins-photocraft/crates/compose/src/adjust/tone.rs:30-31`); FC slope-1 continuation above HDR white (`plugins-filmcraft/crates/render/src/effects.rs:1432-1434`) |
| Blend | Confirmed | FC non-normal modes encode to sRGB, blend, clamp, decode (`plugins-filmcraft/crates/render/src/blend.rs:281-285`); EC clamps straight values for non-HDR modes (`plugins-effectcraft/crates/color/src/blend.rs:414-416`) |
| Transform | Confirmed, FC cell incomplete | Both EC and FC sample at −.5 half-centres. The cell omits FC's 2× box downsample before sampling when minification ≥ 2 (`plugins-filmcraft/crates/render/src/image.rs:118-121`) |
| Matte | Confirmed | EC luma key uses 601 (`plugins-effectcraft/crates/effects/src/keying.rs:142`); FC encodes straight Y709 and scales all four (`plugins-filmcraft/crates/render/src/effects.rs:366-377`); FC track matte takes luma of the P sample (`plugins-filmcraft/crates/render/src/vfx/color.rs:279`) |
| Conversion | Confirmed | No alpha argument in any of the three (space.rs:355, transform.rs:367, convert.rs:20) |
| Noise | Confirmed | EC ms XOR seed, wrap when unclipped (`plugins-effectcraft/crates/effects/src/misc.rs:571`, :590-593); FC grain cell scales with `px_scale` and `dec` clamps even with clip off (`plugins-filmcraft/crates/render/src/vfx/color.rs:353`, `plugins-filmcraft/crates/render/src/effects.rs:82`) |
| Convolution | Confirmed | FC threshold times alpha (`plugins-filmcraft/crates/render/src/effects.rs:879`); EC 255× delta (`plugins-effectcraft/crates/effects/src/misc.rs:146`); PC absolute support (`plugins-photocraft/crates/algo/src/convolution.rs:176-180`) |

Two facts the evidence table misses and the catalogue depends on: FC `map_rgb` skips `a ≤ 1e-6` and so keeps hidden
colour (`plugins-filmcraft/crates/render/src/image.rs:205-206`), which the import rule "refuse nonblack hidden
colour" will meet often; EC comps carry `pixel_aspect` (`plugins-effectcraft/crates/project/src/comp.rs:83`), and
D41 never mentions pixel aspect.

## 2. The 26 operations

The common rules are strong: binary32 round-to-nearest per primitive, no contraction, correctly rounded
elementary functions, left folds, row-major taps, zero outside, canonical black at zero alpha, per-axis preview
scale. Two gaps cut across every row and stop "identical canonical words" from holding today:

- **Evaluation trees are deferred** ("Pin evaluation trees before offer", Catalogue bullet 4). For any row with
  more than one primitive two engineers can round differently. That makes every row word-unproven, not wrong.
- **Non-square pixels are absent.** σ, offsets, pitches, ramp widths and radial k are in "px" with no pixel-aspect
  rule. On a 2:1 EC comp a 24 px blur is elliptical on screen in one editor and round in another.

Judged on semantics, with those two gaps set aside:

| Operation | Verdict | Missing or ambiguous |
|---|---|---|
| grade, levels, curve, roll, spill, gate, over, mix, mod, paint, sum | Complete | levels clips by `sat` above `h`, a stated loss for HDR; sum may leave RGB above alpha, allowed by signed I |
| bright | Complete | ≥ at threshold stated; clear on fail |
| band | Complete | both metrics and `d = r+f` edge fixed by `sat` |
| light | Complete | Inside, Halo and zero gain defined |
| soft | Complete | outside taps have zero alpha weight by the zero-outside rule; say so in the row |
| detail | Complete | straight division of low-alpha coarse input amplifies error; defined but should be fixtured |
| line, ray | Complete | out-of-source taps are zero by the global rule; tap order and 1/n tree unpinned |
| warp | Complete | Clear/Hold and inverse radial root fixed; refusal at w ≤ 0 is by proof only |
| field, grain, steps | Complete | hash fully specified; floor at exact lattice values fixed |
| cube | Incomplete | index at c = 1 (cell N−1 has no upper neighbour) and whether Clamp clamps the coordinate or the result |
| ramp | Incomplete | "unit direction" for a saved or animated vector: normalise, tolerance, or refuse |
| blur | Ambiguous | "normalize" can mean dividing each weight first or dividing the accumulated sum; words differ |
| edge | Ambiguous | "right minus left at one grid step" reads as (x+1)−(x−1) or (x+1)−x; per-grid-step gradient roughly doubles at half preview with `h` unscaled, so the mask changes with scale |

**Count: 22 complete, 2 incomplete (cube, ramp), 2 ambiguous (blur, edge)**; all 26 still lack pinned trees and a
pixel-aspect rule. Kernel truncation (±ceil(3z)) and premultiplied versus straight arithmetic are stated for
every row. Out-of-range values are stated for every row except cube's boundary cell.

## 3. Blind recount

Joined `D28-ladder.tsv` with the committed `cases.tsv`: 300 and 300 ids, empty symmetric difference; 106 basic
(8 declared, 98 recipe). I took every third basic id in ladder order from the first, stopping at 30. I decided
from the basic clause, the task text and the 26 definitions, then opened D41's class column. I had already read
D41 once, so this is blind to the column, not to the draft.

| Ids | Mine | D41 | Note |
|---|---|---|---|
| AE001 AE009 PC008 PC016 PR023 PR054 PR067 | F | F | AE009 ignores the foreground sample; PR067 uses RGB distance, not a hue range |
| AE006 AE048 PR012 | G | G | punch-in still reaches outside at bilinear edge taps |
| AE030 PC037 PR031 PR058 PR071 | L | L | |
| AE034 PC004 PR036 | T | T | |
| AE013 AE019 AE039 AE045 PC021 PR039 PR046 | X | X | |
| AE085 PR074 | D | D | AE085 is sensitive to the placement reading D41 itself notes |
| PC012 | L+G | L | a pinned leak plate has its own pixel size; mapping it to a variable document grid needs warp and its edge word: two words, not one |
| PC030 | X | F | the basic clause says "quantize and dither kernels". `steps` is hash noise. Neither ordered (matrix) nor error-diffusion kernels are expressible |
| PR063 | X | G | the clause says the third-track binding is partial in FC (D17 FC6). D41 says X "includes unavailable prerequisites", then keeps PR063 in G |

**Agreement 27 of 30 on class; 28 of 30 on rung** (PC012 stays without code). Extrapolated by thirds this suggests
the 50/28/28 split is near 47–48/28–29/29–30, before R28's AE085 and AE002 objections. Every class and operation
tally in D41 reproduces exactly from its own table (8/42/10/14/4/28; incidence matches all 26 Cases cells).

## 4. Eight attempts to break equality

| Attempt | Result | Why |
|---|---|---|
| 8-bit document | Refused | EC Bpc8 and PC U8 are integer sinks; EC quantizes after effects (`plugins-effectcraft/crates/render/src/pipeline.rs:965-966`) |
| Unmanaged comp | Refused | EC default has no working space (`plugins-effectcraft/crates/project/src/settings.rs:257-259`); "never assume sRGB" |
| 32-bit value above 1 through `bright` or `light` | Same | no clamp in either; equal I words in EC linear Bpc32, FC Rec.709 linear and opaque PC linear F32. FC HDR BT.2020 needs a binary32 matrix round trip that is not exact, so it refuses in practice. A native FC Multiply downstream clamps (`plugins-filmcraft/crates/render/src/blend.rs:285`): outside the claim, worth saying in `inspect` |
| Layer smaller than the comp, blur at its edge | **Differs silently** | "same extent, zero outside the full source" never says what the extent is per editor: EC layer buffer, FC clip frame before Motion, PC surface whose `content_bounds` can be tight (`plugins-photocraft/crates/doc/src/comps.rs:76`). The same visible layer gets its glow cropped at different rectangles. `inspect` prints "same extent", not the rectangle |
| Half-resolution preview | **Differs, badged** | `bright` thresholds "the supplied reduced image", and the reduced image comes from each editor's own downsampler (FC box-halves, `plugins-filmcraft/crates/render/src/image.rs:118-121`). The badge says "reduced input", not that two editors' reduced inputs differ |
| Alpha edge through a colour operation | Same or refused | EC and FC direct P agree. PC fractional alpha refuses (unproved round trip), and FC/PC hidden colour refuses on import. Correct but wide: most antialiased PC layers refuse |
| Non-sRGB profile | Refused, with one gap | a wide-gamut or untagged profile refuses. "Matching" a linear Rec.709 profile is undefined: ICC colorants are D50-adapted s15Fixed16, so recognition needs a stated tolerance or exact-tag rule |
| Colour parameter | **Differs silently** | paint endpoints and band picks are I values, but D41 gives no literal type for a colour in source, no rule for each editor's picker space, and no interpolation space for animated colour keys ("bind their exact clock and sample" leaves keyframe interpolation native) |

**Three attempts differ without refusal** (extent, preview input, colour parameter); five are same or refused.

## 5. The Glow

AU1 §5 counts 16 (setup 3, edit 7, tests 2, enable 1, pack 2, installed 1). D41 adds coverage policy (Halo): 17.
My recount at AU1's granularity is **18**: D41's 17 plus *placement eligibility*. The glow now refuses on an EC
default project, an 8-bit or untagged PC document and fractional-alpha PC layers; the author must know their
effect is unusable on defaults and the user must change a project setting. AU1 assumed conversion, not refusal.
At D41's finer rubric (threshold metric, kernel, boundary, sink fidelity) the same addition gives 21.

"13 lines, 4 authored" is confirmed (13 non-blank: use, derive, struct, param, field, brace, fn, let, Ok, brace,
macro, entry, brace). It still hides **one result-affecting choice: the extent**. Halo chooses coverage inside the
extent; nothing in source chooses whether the halo may grow past it, and D41 forbids growth ("A halo cannot
enlarge this placement"). That is AU1's "glow cropped at the layer edge", now fixed by rule rather than chosen,
and it lands on different rectangles per editor (§4). The threshold metric, kernel and white are determined, not
hidden. Logical passes: bright 1 + blur 2 + light 1 = 4; with entry and return conversions 6, as D41 states.

`inspect` must print, per editor and placement:

| Field | EC | FC | PC |
|---|---|---|---|
| Profile and white | working space, linearize, bit depth; refusal reason on Bpc8 or no space | working space, 203 cd/m² white scaling if HDR | profile digest or "untagged"; mode and depth |
| Conversion | digest and sweeps each way, or "direct" | same | ×a on entry, ÷a on return, and the proof domain (opaque only) |
| Extent | the actual rectangle in full px and whether halo is cropped | clip frame rectangle | layer rectangle and how it is derived |
| Pixel aspect | comp pixel aspect and how σ maps | sequence pixel aspect | 1 |
| Preview | scale per axis, who downsampled the input, reach at that scale | same, plus the effect-size cap if any | zoom route |
| Sink | Bpc32 float words, or refusal | float | F32 or refusal; hidden-colour refusal count |
| Downstream | layer blend mode and whether it clamps | track blend mode and whether it clamps | layer blend mode |

## 6. Versioning

Conflict: `blur` pins ±ceil(3z) truncation with a fixed denominator. A later fix (wider support, or a GPU route
that cannot reproduce correctly rounded `exp` word for word) changes words, so it needs a new digest. D41 says
(Pin and failure): old documents keep their digest; "Never upgrade a saved graph on open"; an explicit preview
and undoable migration; a missing revision preserves bytes, disables fresh render and blocks delivery.

What the draft does not say, and must: (a) how long a host must keep offering a revision, so an old document is
not blocked by a routine update; (b) which revision a new placement of an old package binds; (c) whether a
correctness defect can withdraw a revision, and what the old document shows then; (d) that preview sampling is
inside the digest, so improving preview fidelity re-versions all 26 operations at once. Without (a) the pin
protects the picture by making the document unrenderable, which is the conflict in its plainest form.

## 7. Is 26 the right size?

Removable or mergeable without losing a case:

- **line + ray → one path-average operation** (n bilinear taps along an affine step: translate or scale about o).
  Saves one definition; both already share the tap and bounds rule.
- **gate** is `mix(clear, A, M)` where the clear input is `paint` with clear endpoints. Keep it only if the extra
  pass matters; semantically redundant.
- **steps** carries one case, PC030, which §3 moves up. If that holds, steps has no case.
- levels (1 case) is not a special curve: the gamma power is not piecewise linear. mod, spill and sum each carry
  cases no other row reproduces.

Absence that forces most cases up a rung (cases from D41's incidence, re-derived): mix 28, grade 23, curve 19,
blur 16, light 15, band 13, bright 12, warp 11, soft 10. One addition would pull a case down: a named transfer
pair (encode/decode with declared range) for PR039. 24 operations would cover the same cases; 26 is defensible,
but the size argument should be the incidence table, not "a small constructive cover".

## 8. Verdicts

| Section | Verdict | Exact change |
|---|---|---|
| Rule | Accept | add "including extent and pixel aspect" to "same demand" |
| Native evidence | Revise | PC Gaussian: "transparent outside up to σ 4 (sampled kernel), repeated edge above (boxes)"; FC transform: add the 2× pre-downsample at minification ≥ 2; EC threshold: "clear pixels unchanged"; fix one moved line |
| Catalogue | Revise | define blur normalisation order, edge stencil and its preview scaling, cube's last cell and Clamp, ramp's direction rule; add a pixel-aspect rule; pin the evaluation trees or say no word equality is claimed yet |
| Admission and return | Revise | define profile "matching" (exact tags or stated tolerance); name the extent rectangle per editor |
| Counting | Revise | move PC030 and PR063 to X (or state why an unavailable binding stays in G); split PC012's two words or allow two; state 47–48/28–29/29–30 as the sensitivity range |
| Glow | Revise | count 18 with placement eligibility; add the extent and pixel-aspect rows to `inspect` |
| Pin and failure | Block until | retention period for revisions and new-placement binding rule are stated |
| Fixtures | Accept | add: B at a layer smaller than the comp in each editor; E with each editor's own reduced input; a colour parameter keyed in two editors |
| Amendments | Revise | carry the corrected counts and concept total |

Three required changes:

1. **Name the extent.** Each placement's evaluation rectangle in full px, per editor, printed by `inspect`, with a
   fixture that compares the same visible layer across editors. Without it the Glow differs silently.
2. **Close the four definition gaps and pin trees** (blur normalisation, edge stencil and scale, cube boundary,
   ramp direction), add a pixel-aspect rule, and type colour parameters with a declared space and interpolation.
3. **State revision retention and new-placement binding**, so pinning does not turn an update into a blocked
   document.

**Plain answer.** Yes, the first plugin can stay 13 lines with 4 authored and be honest, but only if `inspect`
carries the honesty: the source cannot show the extent, the refusals or the preview input, so the listing must,
per editor. As drafted it is short and almost honest; the extent is the one hidden result-affecting fact left.
