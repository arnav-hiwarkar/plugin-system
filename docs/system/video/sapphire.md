# What would it take to build a suite like Sapphire?

[Every effect, input, route and proof](sapphire.tsv) · [Host differences and exceptions](sapphire-hosts.md) · [Engineering sequence](changes.md) · [Video plan](README.md)

**Design against the Sapphire 2027 Adobe manual, retrieved 13 December 2026.** Start with one shared
image library and an author-facing graph. Add two timed input ports for cuts. Keep tracking, custom
designers and end-user graph editing in separate, optional entries. An artist can then render a saved
look without starting its editor or authorizing another analysis pass.

## What was counted

I compared the [Adobe alphabetical index](https://borisfx.com/documentation/sapphire/ae/name-index/),
the [introduction](https://borisfx.com/documentation/sapphire/ae/intro/) and the
[summary](https://borisfx.com/documentation/sapphire/ae/summary-index/). The alphabetical list
and the set of effect links from its grouped navigation contain the same **298 distinct pages**.
The grouped navigation lists SwishPan and Swish3D twice. Use the first category for each.
The introductory category table at the [manual root](https://borisfx.com/documentation/sapphire/ae/)
lacked [Halation](https://borisfx.com/documentation/sapphire/ae/halation/) and
[MultiTone](https://borisfx.com/documentation/sapphire/ae/multitone/) in the retrieved copy.
Do not use a rounded marketing count to fill or discard rows.

I fetched each page in that index, checked its effect heading against the name, extracted input labels
and checked the parameter list for a Mocha Project control. The two builders place action buttons
after the input list and need an explicit stop at Load Preset. The `inputs` column records the manual's
vocabulary including optional and default inputs. It does not grant access. `listed` occurred on **207**
pages. Absence of the literal control does not prove absence of all tracking functionality.
The inventory has 229 non-builder pages outside the transition groups, two builders and 67 unique
transition pages. The transition builder is the 68th two-picture authoring case.

This is a census of **documented page-level effects**. Modes, host variants, brush styles, presets,
parameter combinations and retired names are separate questions. For example, the same
[bolt page](https://borisfx.com/documentation/sapphire/ae/ultrazap/) describes a spline mode,
a tracked mode and a path/text mode explicitly unavailable in Premiere. The same
[retime page](https://borisfx.com/documentation/sapphire/ae/retime/) groups six controls for mapping
time. The vendor's [supported hosts](https://borisfx.com/products/sapphire/supported-hosts/) do
not establish which controls work in each host. See the [host audit](sapphire-hosts.md) for
contradictions and release notes. No product, external SDK or binary was used to make these plans.

[SP001–112](sapphire-optics.md) revisits five grades and checks the input defaults, masking stages,
frequency ranges and secondary controls behind these [additional tests](sapphire-optics.md#second-checks).
[SP113–199](sapphire-synthesis.md) revisits fourteen grades and separates local projection,
connected guides and live contours in [87 further tests](sapphire-synthesis.md#second-checks).

## How to read a result

The unit is the current **method and proof** in the row. Judge the full authoring experience
separately. Compare the proposed [EffectCraft](../apps/effectcraft.md) and
[FilmCraft](../apps/filmcraft.md) offers at design revision `fe0fa21`. No adapter is qualified.

| EffectCraft | FilmCraft | Pages | Interpretation |
|---|---|---:|---|
| core | core | 229 | A bounded version of this operation fits both designs. A shader or substantial algorithm work may still be needed. |
| core | binding | 34 | EffectCraft has a route. FilmCraft needs a typed reference to a clip or track for a defining secondary input. |
| gap | binding | 9 | Both need the route work below. FilmCraft also needs the second-input binding. |
| gap | gap | 26 | Both need further design, bounded substitutes or a product decision on a defining behavior. |

A **core** entry uses the placed image, attached coverage, declared parameters and explicit inputs
required by the test. A default transparent or same-source backdrop is sufficient only for a test that
does not require a separate plate. An optional independent backdrop, matte, reflection or guide adds
the same binding requirement to **any** row. Never silently choose a default after a user bound a source.
On FilmCraft a **binding** result cannot turn green by treating a decoded color stream as a scene plane.
A **gap** includes missing author controls, data rights, unconstrained ranges, unspecified quality and
semantic mismatches even if an image approximation is easy. This conservative assessment does not
imply 229 complete product recreations. For example SP001 does not qualify editable tracking, all its
composite modes, a vendor preset browser or numerical identity with any proprietary glow.

## Author implementation by route

Labels below are reading aids for [the table](sapphire.tsv). The package declares existing
[entry kinds](../kinds.md) and negotiated extensions. It never asks for an effect-specific privilege.
Per-row methods are independent design suggestions. The examples prescribe observable behavior for
our own implementations, including deterministic behavior where the vendor permits variance.

| Route | Shared implementation and first limit to expose | Adverse case |
|---|---|---|
| graph | `raster.effect` plan over typed host kernels. Compose channel and coverage operations with transfer, levels, morphology, blur or transform. Use a custom pass for missing tap profiles. | Test straight color at tiny alpha and HDR values above one before a host quantization boundary. |
| map | Use the same plan with a packaged, checked image shader or bounded CPU kernel. Inverse-map in full image coordinates, preserve pixel aspect, derive gradients and sample footprint. Seed by placement, absolute coordinate and time. | Compare a full frame with offset crops and odd-sized tiles. Reject understated support or untrusted dynamic indexing. |
| global | Use distance fields for SP004/008 and merged components for SP147/163/164. Accumulate SP170 by destination. Other rows need global ownership of ties and line ordering. | Sort across a tile seam with identical keys. Charge segmented scans and all merges. No independent per-tile sort. |
| stroke | Generate stable mark IDs, bin by bounds, then use ordered `splat` or a qualified equivalent. SP183 generates nine candidate marks per pixel directly. SP233 needs ordered marks on each side before the mix. | Above the dab budget require a validated lower-cost version or reject. Do not drop late marks. |
| aperture | Start with `convolve`, `frequency_convolve` or a fixed bounded gather. Kernel inputs need an origin, energy policy, grid, border and support. Spatially varying bokeh needs a separate quality test. | Try an off-center kernel larger than a tile, then a zero-sum kernel under normalization. |
| plane | SP011/025/090/091 and SP134–136 take an explicit normal or depth input. The last three interpolate filtered copies. SP112 needs two source-depth pairs. | Cross two translucent moving depth ramps, reverse the depth sense, then remove one depth producer. |
| asset | Use read-only package content or import once via picker, parse in isolation, seal data and digest. LUT mixing, arbitrary color configurations and calibrated astronomical content have different data requirements. | Remove a referenced transform or change the source catalog. Reopen must retain the prior digest or report the missing dependency. |
| designer | `ui.page` plus native parameter rows, private draft and saved element collection. A scene light requires a separate typed sampled projection. | Edit two elements sharing a name, cancel one drag, reopen and render without loading the page. |
| curve | SP119 samples `cx.params_at` across the shutter under `temporal@1`. SP195 uses local knots. SP161 needs a live, versioned contour. SP162 can project its own coordinates without a host camera. | Reject an unbound path or topology change at a subframe rather than connecting arbitrary points. |
| track | SP016 ranks preblurred peaks per frame. Persistent identity and SP293 need an analysis job, explicit selected source, editable results and freshness checks. | Trim or change tracking side before completion. Old analysis must fail to attach. |
| time | Resolve local brackets or exact anchors at the correct upstream stage. Cut detection, arbitrary continuous retimes and long windows need extra work detailed below. | A read beyond the admitted span fails even if the decoder has that frame. |
| field | Carry field order, source cadence and exact per-field time before weaving or reversing. Distinguish progressive and unknown. | An odd-height interlaced clip on a reverse hold exposes row and field swaps. |
| scan | Enumerate only the authorized clip range as a cancellable job and persist a compact index or reduced plate. A short shuffle may use anchors directly if the admitted range is known. | Include a valid match in the last chunk and invalidate it on relink. |
| history | Use `feedback@1` with explicit initialization, immutable checkpoints and serial state publication. Recoverable output in arbitrary request order is a stronger requirement than some manuals describe. | Render 10, 9, 10, 10 and compare with sequential replay after changing frame 3. |
| probe | Combine typed statistics with a host capture action and an undoable saved reference. Sampling in a plan cannot edit the project. | No weight, invalid denominator, stale reference or missing channel leaves the old target untouched. |
| builder | Compose named child nodes, declared ports, pinned built-ins and same-package entries. Edit topology using a private graph draft. | Reject a proposed cycle, undeclared child, incompatible link or removal of an animated control before committing. |
| mix | `raster.transition` with chronological sides, two maps and explicit progress. Reuse the parent effect algorithm at the selected stage. SP233 requires ordered strokes. | Reverse on asymmetric plates. Check both cut boundaries, missing handles and one-sided disabled input. |
| wipe | Evaluate a scalar rank or signed distance on the output grid, derive feathered coverage and composite the two plates. Keep spatial movement separate from progress. | Inspect partial coverage on floating alpha with reverse direction and a non-square grid. |
| cuttime | Stage bounded reads for each side independently. A transition cannot inherit the single-effect history offer. Prefer baked flow or an acyclic sampled window. | A hold before the available incoming handle is a refusal, not an implicit freeze. |
| cutsort | First composite, then segment and stably sort the mixed image in full line, circle or radial domains. | Central pixels and the polar seam must have exactly one owner. |

## What the shortcuts would miss

### Source and coverage

Treat a **mask** that limits final mixing separately from a **matte** that controls a contribution,
a **lens** that drives coordinates, a **kernel** that supplies weights and a **depth** or **normal**
input that carries data. The manual's label alone cannot determine the operation. For example compare
[Glow](https://borisfx.com/documentation/sapphire/ae/glow/), [TimeDisplace](https://borisfx.com/documentation/sapphire/ae/timedisplace/)
and [Convolve](https://borisfx.com/documentation/sapphire/ae/convolve/). Move the very same narrow
mask across a highlight with wide blur. A prefilter matte removes its contribution everywhere, while
a final mask only limits where the already computed spill is shown. Run both tests with an inverted matte.
A generic “apply mask to final” switch fails the first test.

Keep each port's interpretation, grid mapping, order of operations and selected component with the
saved instance. A scalar data plane bypasses the viewing transform. Decode a supplied normal map
using an explicit encoding, handedness and coordinate basis. Reject a degenerate normal under the
declared invalid-sample policy. A second color clip does not acquire calibrated geometry by its name.

### Different kinds of time

- **Sample other moments.** SP205–208, SP211 and SP214 can use local times or anchors.
  The design allows 32 distinct resolved local frames in ±10 seconds, four exact long-range anchors
  per step and 32 atlas layers. Interpolation neighbors count. A full-range continuous SP212 needs
  source-time mapping and optical flow. Temporal access alone cannot lengthen the host clip, move
  audio, close a gap or change composition duration. Those require a separate reviewed edit.
- **Read a whole range.** SP200's automatic Find Cut is analysis. SP209 needs a per-pixel
  minimum across the requested sample set. Pair a distance and an original source index to make
  tie breaking independent of chunk order. SP210 needs source bounds and deterministic segment
  selection. A long SP215 moving average needs a bounded running sum and outgoing sample or a job.
  SP215 tests ten frames and needs neither. SP216–217 cannot silently collapse a 100-frame selection
  into 32 layers. Offer a smaller explicit span or a baked result.
- **Carry state.** SP077 and SP201–203, SP219–220 must key prior state by resolved dependencies,
  cadence and policy, including any changing displacement plate. The [Feedback page](https://borisfx.com/documentation/sapphire/ae/feedback/)
  documents reset on nonconsecutive requests. Preserve seek-independent project output. Treat a
  reset boundary as authored data instead of deriving it from the order of render requests. The
  same applies to seeds in [DissolvePixelMosh](https://borisfx.com/documentation/sapphire/ae/dissolvepixelmosh/).
  The user may opt into an explicitly labeled approximation for preview, never for export by accident.

### Selection and capture

[Match](https://borisfx.com/documentation/sapphire/ae/flickermatch/) measures another image.
[Remove](https://borisfx.com/documentation/sapphire/ae/flickerremove/) measures the current one.
Rectangular coverage and a weighted matte need distinct measurement paths. For SP222–229 build
the reduction once. For valid samples accumulate weight, weighted luma or RGB and valid count in
fixed order. Specify how zero coverage, black and negative channels are handled. A held correction
uses reference/current, while a transferred variation uses current-reference-plate/saved-reference-plate.
Check a twofold brightness change yields reciprocal ratios. Never let a render write its own baseline.
See [capture and authority](changes.md#capture-a-statistic).

### Families that look like individual effects

A complete suite includes reusable editors, local presets, animations, help and debug views. The
[Builder](https://borisfx.com/documentation/sapphire/ae/effect/) needs a graph and constraints on
published controls. The [flare editor](https://borisfx.com/documentation/sapphire/ae/lensflare/)
needs a typed optical element list and ordered preview. [MochaWhip](https://borisfx.com/documentation/sapphire/ae/mochawhip/)
needs a selectable analysis side and a cutout independent of the main wipe. Assign them separate
proofs and grants. Never count an effect's availability as proof of its editor, bundled presets,
external tracking, expression compatibility or a matching proprietary algorithm.

## Checks on borderline grades

The first independent recount caught two cases where a second source was hidden in the test.
[DropShadow](https://borisfx.com/documentation/sapphire/ae/dropshadow/) uses an independent
matte before generating the shadow. [PixelMosh](https://borisfx.com/documentation/sapphire/ae/pixelmosh/)
can use an alternate motion map. Both now require a FilmCraft binding. Apply the same rule to the
occlusion plates in SP015–016 and the moving external mattes in SP228–229. Host opacity masks
after the effect cannot supply these inputs.

Conversely, SP162 tests the [two-endpoint mode](https://borisfx.com/documentation/sapphire/ae/zap/).
It does not depend on the optional 3D or path modes. SP215 tests ten equally weighted images
including the present one. SP201–203 and SP219–220 test a bounded one-step recurrence and
[deterministic replay](../needs/checks/motion-contract.md). Their feasible core behavior
excludes implicit traversal-dependent restarts. SP203 still needs its lens image. SP216–217 test
spans deliberately beyond the small atlas limit. Shorter windows can work independently.

## Modes behind the same name

In the same 298 downloaded pages I checked the parameter blocks headed **Mode**. In the
retrieved markup, 28 pages have this exact selector with 89 listed choices in total.
The count excludes other selectors such as Style and all preset values. Check each row against
its page in [the census](sapphire.tsv). These are additional checks on the bounded methods above.
The count is neither a count of new plugins nor an assertion that every mode works in both apps.
The inverse also occurs. SP030–031 describe two treatments within Brush and SP039–042 describe
four within Kaleido. Page-level and plugin-binary counts are different.

| Pages | Choices per page | What switching mode must preserve or change |
|---|---:|---|
| SP012, SP253 | 2 | Hold the projected origin fixed. Swap bright and dark emitters on a card with the same silhouette. Test in a transition as well as a plain effect. |
| SP015 | 2 | Manual coordinates work in both editors. For scene coordinates track two selected lights through camera motion and test foreground occlusion. Gate scene mode where sampling, light IDs or depth are missing. |
| SP032 | 2 | Distinguish additive light chalk on dark paper from dark ink on white. Keep directional placement fixed under polarity reversal. |
| SP053 | 2 | A parametric shape cannot silently replace a tracked matte. Store separate mode-specific controls, invalidate a stale track and restore the old geometric radius on return. |
| SP061 | 3 | Compare a constant-luma hue edge, a neutral luma step and primary-channel changes. Derive edge strength from the declared domain. |
| SP074 | 2 | Compare color and monochrome reception on saturated bars. Preserve the same timing seed. |
| SP078, SP251 | 3 | Share line, ray and circle sorting. For the dissolve, sort after combining the sources. Fix polar tie ownership and avoid repeated center samples. |
| SP082 | 3 | Distinguish a single optical facet from a row or radial array. Reuse the reference binding and check the maximum active sample count before dispatch. |
| SP107 | 2 | The guide distinguishes two edge treatments without specifying the exact second algorithm. Use semitransparent, subpixel and out-of-frame edges. Treat comparative quality as unresolved. |
| SP108 | 24 | Give each blend a stable ID, reference domain, alpha equation and zero handling. Include channel arithmetic, ordering, contrast and component-replacement cases. Do not infer all 24 from the presence of a blend operation. |
| SP115, SP120, SP130 | 2 | Use a saturated impulse with a separable, motion and aperture filter respectively. Check mono and multichannel results separately from alpha. |
| SP119 | 2 | A translated curved shutter path changes the final pose only in the combined mode. Compare centroid and smear separately. |
| SP129 | 2 | Compare shared and channel-specific median settings on independent impulse patterns. Test unequal radii under the negotiated limits. |
| SP142 | 2 | Scrub a manually frozen setting and compare it with procedural time evolution. Only the latter should move without keys. |
| SP161 | 3 | Distinguish an authored spline, external path or text, and a tracked outline. Neither a mask preview nor flattening the text establishes live contour access. |
| SP162 | 3 | Choose endpoints, local 3D or a bound path. With local 3D, change the internal zoom and keep the result independent of the host camera. |
| SP174 | 2 | Compare Cells with Bubbles. The [three profiles](sapphire-synthesis.md#synthesis-bounds) require separate distance tests. |
| SP195 | 2 | Compare a locally edited spline with a referenced path. Deleting the referenced object never reconnects by name. |
| SP197 | 2 | Manual phase and date-derived phase are separate values. Save the date and model identity. Never infer a different day from the rendering machine clock. |
| SP199 | 2 | Only the city selector needs a location lookup. Both routes need the star catalog. Render after changing the machine timezone and deny any network lookup. |
| SP204 | 3 | Distinguish unchanged cadence, five interlaced inputs to four film outputs and one output per field. The latter two need an admitted target duration and cadence. A filter alone cannot create new display times. |
| SP212 | 6 | Distinguish playback speed, additional duration, duration scale, target rate, target frame count and keyed source position. Preserve which control the user authored. |
| SP287 | 2 | Compare shutter integration and channel separation in the same projected move. The second path must split a neutral landmark by channel. |
| SP295 | 2 | Compare moving finite panels with growing full-height bands. Check the upper and lower border independently. |

**Worked example for SP212.** Take 120 progressive frames at 24 fps with a five-second
half-open source span. At 50% speed the intended span is ten seconds. A 50% **increase**
in length instead gives 7.5 seconds. Scaling the duration **to** 50% gives 2.5 seconds.
A requested output count of 180 at the original rate also gives 7.5 seconds. Given an explicit
preserve-duration resampling policy, 30 fps gives 150 output slots over the same five seconds.
Playback reinterpretation is a separate choice. For keyed source positions, visit indices
0, 50, 50, 10 in order. The hold and reverse require real source timestamps and cannot be
reconstructed by fitting a single rate. Reject missing bracketing media before modifying duration.
The [product manual](https://borisfx.com/documentation/sapphire/ae/retime/) motivates these
distinct controls. The numeric cases above specify original Craft behavior.
