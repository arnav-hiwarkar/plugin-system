# What a frame needs from a scene

[AE tasks](ae.tsv) · [Premiere tasks](pr.tsv) · [Sapphire](sapphire.md) · [Evidence and experiments](reviews.md#09--compositing-and-scene-input)

**Keep the smallest representation that survives the artist’s next edit.** A keyer needs
samples, a trail needs isolated ink, a reveal needs ordered points and a shadow needs
depth in the light’s view. A flattened preview can look right in all four cases.

These 30 checks use [API 4](../sdk.md) at `fe0fa21`. The 22 AE, seven Premiere and one
Sapphire IDs refer to existing tests. The linked manuals establish controls and workflows.
The fixtures, limits analysis and proposed changes are ours. Source paths below start at
`crates/<name>/src` in [EffectCraft c365cc90aa69](../apps/effectcraft.md#1-snapshot)
or [FilmCraft 05825bc05f5a](../apps/filmcraft.md#1-snapshot). No editor ran.

Start with the existing raster, Job and placement calls. Where they fail,
test these narrow additions before expanding the [withheld offers](../apps/effectcraft.md#22-extension-offers).
They are advisory. Each projection belongs to the current plan and its admitted
target. No processor can enumerate the document or carry a lease into another call.

| Author request | Smallest reply to test | Refuse before drawing |
|---|---|---|
| Read an animated second picture | A declared timed port resolved to `Input` on either host | Changed stage, missing bracket or expired media grant |
| Use a whole-shot correction | Host comparison against the exact support of this solve | A covered tick with a changed active span |
| Emit from a title or curve | Selected ink as timed coverage, or an immutable ordered contour buffer for traversal | Changed layout, stale topology or unsupported space |
| Match the composition view | EffectCraft projects a point or supplies the required view and selected light at the scheduled sample | Unrepresentable depth, unknown light kind or missing camera |

## Three changes to the assessment

| ID | Change | What decides the grade |
|---|---|---|
| AE005 | Partial → Full | [Silhouette’s paint history](https://borisfx.com/documentation/silhouette-2026.0/Silhouette-2026/Tutorials-Paint.html) records, edits and replays strokes inside the effect. A placement editor can own that history. The task never asks for native brush dabs. |
| AE011 | Partial → Full | [Lockdown 4](https://aescripts.com/lockdown/) exports deforming geometry. The plugin already owns the solved vertices. A command can write a short fixed-rate mesh sequence without a render queue or a host scene read. |
| PR044 | Full → Partial | [Mercalli’s Premiere guidance](https://www.prodad.com/FAQ-115369%2Cl-us.html) distinguishes analysis resolution from later playback and calls for analysis after a length change. Covered source data can stay fresh after a trim while the crop becomes wrong. The raster author lacks a guaranteed active-range check. |

## A solve that survives editing

Use a [placement Job](../sdk.md#514-job-and-placement-data) with `OwnFrames` and
`OwnData`. Start with forward, progressive, constant-rate media. Read only ready
frames in order, reacquire after each checkpoint and compare the seam sample.
Store a reference tick, coordinate basis, valid intervals, per-sample values and
correction revision. Commit only on the same placement generation, source stamp
and settings. For noncausal fits invalidate both directions to the next independent
constraints. Leave a failed interval explicit. Never start a solve from rendering.

**AE004 and PR033 · Mocha Pro.** The [2026.5 Remove guide](https://borisfx.com/documentation/mocha/2026.5.0/)
limits donor search by absolute and relative ranges. A step can skip a usable plate.
Intersect the windows before subsampling. Rank remaining candidates by *which holes
they fill*. Five candidates need not cost five live reads. If each hole needs one donor, four holes
can always be covered by four or fewer of the five candidates when a cover exists.

Force the real limit at frame 245 of a 24 fps shot. Five disjoint 64×64 squares
each have exactly one clean donor in frames 0 through 4. All five are more than
10 s away. [D82](../compute.md#time-dependencies) allows four distant anchors per
step. Moving the fifth donor to frame 5 makes it local. Otherwise offer a visible
bake of just the fifth patch if it remains valid under the intended edits. Preserve
the plane transform and validity with it. A corrected reference or altered donor
requires rebuilding the patch. Both rows stay partial for five independent **live**
reads in one step. A longer shot alone does not require a derived clip.

On a 512×128 RGBA32F plate, 16 frames use 16 MiB. Reading up to 16 new frames
per unit takes 16 units for 246 frames when all are ready. A packed 4 KiB header, 246 transform records
of 64 bytes and even five patches fit a 347,520-byte cursor. In the last draft
write one 65,536-byte patch into a [declared blob](../persistence.md#named-placement-blobs).
Reserve open, flush and finish plus the other calls. Bind its range with `g.blob`
as a kernel buffer. Discard an incomplete draft. Use only input eligible for this
retention. With the base, four donors, output, patch, 8 MiB scratch and two 64 KiB
control areas the modeled processor footprint is 14,876,672 bytes. Charge any
additional live copies, host staging and elapsed work separately.

**AE005 · Silhouette.** On a [bound page](../ui.md#81-pages-bound-to-a-placement-or-a-commands-draft)
edit an articulated puppet’s cubic splines and timed stroke groups. Store each donor
mode, source transform, destination track, holdout, brush state and sequence number
with the event. A 512-byte header, three 64-byte curve records and
128 point samples of 32 bytes each take 4,800 bytes before framing. Stage
`placement.set_data` and commit once. Generate coverage during
render. A native painted mask remains a separate edit. Cloning 0→1 then 1→2 from
the previous result on RGB gives RRR. Sampling both from the original gives RRG.
Deleting the first gives RGG. Protecting pixel 2 gives RRB. Copy selected strokes
to other frames once, skip the original frame and rebuild in order on reverse seek.
Keep external clone footage behind its own media grant.

**AE011 · Lockdown.** Fit a marked fabric swatch. Keep vertex correspondence,
triangle winding and reference UVs fixed while positions change. On a fold, resolve
the visible face before sampling the chosen artwork. Refuse a collapsed triangle
where inversion is required. For an explicit [folder export](../sdk.md#78-files-clipboard-media),
read the placement’s own mesh pages under `OwnData`, pick a new output folder under
`files::Save`, call `stage_folder`, then create, write and finish each numbered OBJ.
Submit the whole stage once after verifying every frame and the original solve.
A missing frame or stale edit leaves no partial sequence for review.

[Cinema 4D’s OBJ guide](https://help.maxon.net/c4d/en-us/Content/html/FOBJIMPORT2-OBJIMPORTOPTIONS_GROUP_ANIMATION.html)
describes sequence import. Specify the matching rate and step one. For frames i = 0,1,2,
vertices (0,0,0), (4,0,0), (0,4,4i) and UVs (0,0), (1,0), (0,1), weights (¼,¼,½)
give (1,2,2i) and constant UV (¼,½). Check that on reimport in order 2,0,1.
This exports sampled mesh motion. Camera, background, subframe interpolation and
Alembic parity remain outside the task. [Camera blur](https://video-copilot.gitbook.io/element2/render-settings/motion-blur)
can conceal missing intermediate mesh motion. Repeat with the camera still.

### Crop and rolling shutter

PR044 needs two validity checks. Keep [D61](../persistence.md) measurements at their
actual source times. Derive the crop over the active sequence of samples using
full-resolution row coordinates, scan direction, readout and smoothing settings.
For example, evaluate a top-down row at frame start + (y + ½) × readout / height.
Reverse that fraction for a bottom-up sensor. A tile must use the original row.
For horizontal shifts [0,2,1,12], a centered crop loses 12 pixels per side.
Trim the last frame and it loses two, even at the same first tick.

The Job sees `placement.span()`. The [wire](../compute.md#time-and-stages)
also carries a span. [PlanCx](../sdk.md#511-the-trait) sees
`Input::time_range()`, with no guarantee it excludes source handles or represents
the active edit. On a continuous unit-rate clip first test whether that range
equals the active source interval. Require a slot guarantee before relying on it.
For general maps test a host comparison of the saved and current ordered support,
including repeats and gaps. Return a match result to the plan. A mismatch keeps
eligible observations, blocks the old crop and offers an explicit new Job.
No new document read is needed. [Adobe](https://helpx.adobe.com/premiere/desktop/use-premiere-with-other-apps/plug-ins.html)
names V2 Pro. The FAQ does not identify that version. Test reduced paused resolution
with full playback, then swap them. Lowering preview quality after a full solve
must preserve that solve.

FilmCraft `engine/stabilizer.rs:181–201` checks native readiness against clip key
and duration. `render/vfx/temporal.rs:537–556` targets widths 480 or 960. Require
a separate full-resolution input for this test. Two packed 1080p float frames
leave only 753,664 bytes in a 64 MiB span. For 1,080 pairs of f32 row offsets
plus one i64 tick per frame and a 4 KiB header, 120 frames fit the 1 MiB cursor,
121 fail. Prefer compact motion coefficients where the row model permits them.

**Cache witness.** In isolated FilmCraft code, replacing a middle translation in
place left the memoized identity unchanged for 385 and 512 packed steps. The
direct digest changed. At 384 steps both changed. Above 8,192 bytes
`render/vfx/temporal.rs:460–493` uses address, length and edge words.
Key reusable analysis by verified immutable content at adoption. This probe
does not establish that a normal editor action performs the in-place edit.

PR045 uses rotations in the panorama’s own basis. At width 1,920, interpolate
columns 1,919 and 0 across the seam. Their midpoint wraps to 1,919½. A linear
average lands at 959½. No composition camera or rectangular crop is required.

## Particle time and scene projection

**AE016 · Particular.** The [layer emitter](https://help.maxon.net/rg/en-us/Content/html/19-Trapcode-Particular-emitter-layer-emitter.html)
can sample at birth or now. [Sprite playback](https://help.maxon.net/rg/en-us/Content/html/24-Trapcode-Particular-particle-sprite-controls.html?TocPath=Particles+and+3D%7CTrapcode+Particular%7C_____24)
has its own clock and supports separate front and back layers. Emit at steps 0 and 2
as red changes to blue. At step 3 birth colors are red and blue, current colors
both blue. Equal-rate movies started at birth need frames 3 and 1. Common playback
needs 3 twice. Flip a card and seek cold. Preserve particle ID, birth step, seed
and sampled attributes in [fixed-step history](../compute.md#7-cpu-kernels-and-simulation).
An extra shutter view must never advance the simulation. Separate display-only
camera changes from forces. A camera used to aim emission belongs in the
simulation prefix as well.

A generator has `Inputs = ()`. [Layers::layer](../sdk.md#515-extensions-other-times-other-layers-sound-nesting-models-files)
returns an `Image`. The atlas requires `Input`. Use a current emitter and baked
sprites, or an effect’s own timed source for one movie. Two independently timed
faces justify resolving a [picked picture](changes.md#bind-an-image-without-pretending-every-document-has-layers)
to a **plan-local Input** before reading. Require the declared timed role and
`media.read` on each stage. Keep arbitrary graph images ineligible. Charge exact
brackets once per port and stage across all atlases. At 24 fps, 17 half-frame
queries starting at ½ stride one require 18 frames. Stride two requires 34,
beyond the 32 local reads even though the atlas has only 17 cells. With
two free anchors try the last pair explicitly. At 19 disjoint pairs even
32 local plus four anchors cannot serve all 38 samples.

EffectCraft `render/fx_host.rs:70–96,170–195` reads ordinary peer footage without
masks through `layer(false)` but includes masks through `layer_at(false)`.
Compare both at the same instant with a white source behind a zero mask. An
explicit Source must remain white and Masked must be empty. FilmCraft must bind
the exact clip or track occurrence and stage before enabling either timed mode.
A decoded clip alone supplies no composition transform.

**AE019 · Element 3D.** Keep [object animation within a group](https://video-copilot.gitbook.io/element2/animating-3d-objects/3d-object-groups)
separate from the group transform. A supplied mesh and private lights can use
`draw@1`. For [mapped shadows](https://video-copilot.gitbook.io/element2/render-settings/shadows)
start with one parallel or spot light. Require the actual light and camera at
each shutter sample. Do not discard an invisible caster. In an x,z section,
caster (−3,1) and receiver (0,4) both have light coordinate x−z = −4.
Their distances along x+z are −2 and 4. A camera near plane of 2 hides the
caster while its shadow still reaches the receiver.

**EffectCraft adapter.** Bind layer identity before `render/three_d/light.rs:119–132`
flattens the list. `render/fx_host.rs:35–57` retains the first light and collapses
spot and point to the same tag. Key the actual renderer, parent occurrence,
sample time, layer-to-world transform and effective view. Collapsed layers use
outer lights in `render/three_d/adv/scene.rs:1098–1136`. Ask only for a projected
point for AE026, direction for a parallel day/night light in [AE024](https://www.videocopilot.net/orb/)
or camera and typed light parameters for shading. [AE027](https://help.maxon.net/rg/en-us/Content/html/13-Real-Lens-Flares_effects-controls-panel.html)
distinguishes following the top light from targeting a named one. On reorder
recompute an explicitly ordered choice. Keep a picked light bound through rename
and refuse its deletion. Reject ambiguous name resolution at selection.

A tested camera looks along +Z from (1,0,0) at zoom 512 on 2048×1024.
(0,0,4) and (−1,0,8) both project to (896,512). The pixel projection gives
depth 1 for both. Advanced 3D gives reversed depths ¼ and ⅛. For this perspective
matrix use clip z′ = w−z to get ¾ and ⅞ under [Less with clear 1](../compute.md#5-plugin-shaders).
In f32, 1−1/z rounds to clear at z = 2²⁵ and 2²⁶. Require a bounded range that
preserves order or refuse. Test orthographic views separately. With three samples
at 24 fps, 180° shutter and −90° phase resolve offsets −1/96, 0, +1/96 s.
Neither an orbit preview nor one center-time matrix describes that exposure.

Even a valid light can lose its shadow. At UHD, EffectCraft’s non-draft
`render/three_d/adv/raster.rs:438–504` assigned 2,048 and 4,096 to two
single-map lights in order. With 100 requests only 99 got a map. Include the
effective size and caster set in reuse checks. This native 26-million-texel
storage budget is independent of the plugin’s cumulative texture visits.

**FilmCraft adapter.** Keep [scene, depth draw and 3D viewport withheld](../apps/filmcraft.md#22-extension-offers).
For [PR070](https://fxfactory.com/info/nodes/) project owned labels and lines locally.
Clip a line at the near plane before projecting endpoints. At a depth tie use a
stable local ID and verify order after reopening. No host scene read follows.

### What fits one step

Use [device limits](../limits.md#5-device-gpu) and [shader bounds](../compute.md#bounds-and-validation)
together. These are arithmetic checks on hypothetical layouts. No timing or GPU admission follows.

- **AE019.** Across 256² cells draw nine overlapping 7×7 cards each. That is
  589,824 instances, 1,179,648 triangles and 28,901,376 covered samples at one
  sample per pixel. Four separate bilinear maps cost 462,422,016 visits.
  Even folding constant alpha leaves 346,816,512, beyond 268,435,456 per step.
  Splitting submissions solves neither that sum nor [transparency order](https://video-copilot.gitbook.io/element2/render-settings/render-order-and-opacity-maps).
  Pack coincident linear channels with identical sampling in a resident 3×3
  RGBA atlas of 8×8 cells. Keep every four-tap footprint in its cell.
  Two triangle boxes per card bound reads at 231,211,008. Regrouping cards
  by material changed every one of the 49 local pixels. Charge any additional
  work, including validation. A 128-byte instance record still needs 72 MiB,
  above the default 64 MiB array. Two 36 MiB spatial batches preserve the order
  within each disjoint cell. Recheck total allocation and live history.
  Sorting by mean depth also fails on crossing transparent triangles. At the
  same orthographic footprint, depths (2,8,8) against (4,4,4) give 3.2
  versus 4 at weights (0.8,0.1,0.1) and 6.8 versus 4 at (0.2,0.4,0.4).
  Restrict this batching proof to noncrossing cards.
- **AE021.** [Stardust’s volume guide](https://superluminal.tv/user-guide)
  distinguishes the second input to a Boolean operation. For fields {0,1}
  and {1,2}, subtraction gives {0} or {2} depending on port order. Include
  ordered edges and voxel pitch in the simulation prefix. One dense f32 field
  at 256³ exactly fills 64 MiB. At 257³ it needs 67,898,372 bytes. Halving
  pitch at fixed extent from 256³ gives 512³. Two new fields then need 1 GiB,
  above the default 256 MiB per step even if split. Offer explicit lower
  resolution or require larger declarations and actual admission. Never
  coarsen a field silently when small particles could disappear.
- **AE017, AE022, AE023.** Keep grid identity through a silent
  [frequency band](https://help.maxon.net/rg/en-us/Content/html/28-Form-audio-react.html).
  A zero band should restore the rest positions. Stretch a [smaller height map](https://www.mettle.com/ffpro/Complete%20User%20Guide%20for%20FreeForm%20Pro%20and%20ShapeShifter%20AE.pdf#page=61)
  by layer bounds even if the outer texels have zero alpha. For a masked
  [noise volume](https://aescripts.com/nebulosity/) at 1920×1080, 16 steps
  with eight taps each cost 265,420,800 visits. One extra nearest mask read
  per ray fits that count. A bilinear mask exceeds it. None supplies a live camera.

## Titles and path binding

**Resolve the requested output before offering geometry.** Bind owner occurrence,
source generation, clock, transform and stage. Recheck topology when correspondence
matters. Host changes invalidate dependent samples, including cached subframes.
A reordered survivor keeps its reference. A replacement needs a fresh choice.

| Task | Smallest input and distinguishing failure |
|---|---|
| PR027 | [Motype 2](https://fxfactory.com/help/motype2/83FE6A97-AD60-48B9-9B17-009900EEAF76.localized/EA9D1ADD-B526-4B90-A1B0-8268CB5AC4C8.localized/) can use underlining as an invisible trail selector. Ask FilmCraft for timed coverage of the selected clusters **after** shaping and movement, **before** other letters cover them. Fixed-tint union trails need only that plane. Additive overlapping emitters need multiplicity. A manually mirrored title can drift after reflow. |
| AE020 | For [Plexus](https://docs.rowbyte.com/plexus/geometry_objects/paths_object/) threshold links, request transformed points and the chosen subdivision policy. Adding a midpoint to a long segment can introduce two edges. The original-vertex mode must retain neither. |
| AE018, AE028 | [3D Stroke](https://help.maxon.net/rg/en-us/Content/html/04-3D-Stroke-interface-overview.html) and [Saber](https://www.videocopilot.net/blog/2016/03/new-plug-in-saber-now-available-100-free/) motivate ordered contours with start, direction, holes, closure and transformed handles. Reverse traversal while preserving ink. A coverage plane cannot identify the new start. |
| AE040 | [RE:Flex](https://revisionfx.com/products/reflex/after-effects/) supports vertex matching. Keep open guides open. Reverse one guide with three asymmetric anchors and require correspondence repair before interpolation. |
| PR029 | Bake the travel route on the graphic’s clock. Replace one vertex and invalidate the attachment. A rendered closed polygon cannot uniquely recover authored points. |
| SP161 | [UltraZap](https://borisfx.com/documentation/sapphire/ae/ultrazap/) separates its own spline, AE paths or text, and tracked outlines. Premiere excludes the AE mode. Recheck the external contour even when the first segment stays identical. |

**Try existing expressions first.** For a single affine 2D cubic in EffectCraft,
bind four expression-enabled Point2 parameters in one scoped edit. Use
[Binding::Input and path_parts](../document-api.md#expressions) on the mask’s
evaluated geometry at zero offset in the named occurrence. Map p₀, p₀+out₀,
p₁+in₁, p₁ as points. For (0,0), (0,8), (8,8), (8,0) the midpoint moves
from (4,6) to (4,9) when the first handle’s y doubles. Appending another
anchor leaves all four values unchanged. Without a one-segment guard that
blocks invalid output this cannot meet [SP161’s topology test](sapphire.md).
It stays gap/gap. A saved `PathValue` control alone gives no live mask read.

**Four source checks** used extracted Rust and minimal types. They constrain
the adapters without establishing end-to-end editor behavior.

- EffectCraft `project/build.rs:125–135` and `render/text.rs:659–674,955–964`
  use a one-based mask choice. On [11,12,13], choice 2 moves from 12 to 13
  after deleting 11 with the choice unchanged. Resolve the intended mask
  before translating to the current ordinal.
- EffectCraft `render/text.rs:799–800` remaps by character index. Synthetic
  transforms [5,7,11] at [0,0,2] give [7,7,0,11] on [0,0,1,2].
  Resolve cluster membership against a frozen layout, then distinguish glyphs
  within it. Revalidate after shaping. No actual font produced this fixture.
- FilmCraft `project/graphic.rs:46–77` and `project/graphic_design.rs:263–309,342–355`
  reuse a free UID. Pin x=30 to label 1 at 20. Reordering and moving the label
  to 25 yields 35. Deleting it yields 30. A replacement at 200 allocated 1
  yields 210 with the old pin. Keep generation with the UID through undo.
- FilmCraft `render/graphic_clip.rs:110–127` and `text/raster.rs:56–72,177–229`
  collapse a repeated first point on a triangle. Two supplied points on a
  20×10 shape with zero corner radius produce a rectangle. Require the original
  geometry for live editing.

## Keying and local corrections

Capture coordinates through the bound viewer transform. Use a separate Job on
the original authorized plate for pixel samples. Stage stroke mode, time and
source revision together. Changing placement before release cancels the stroke.
A preview of pending settings never supplies readback.

| ID | Second check |
|---|---|
| AE006 | [King Pin](https://help.maxon.net/rg/en-us/Content/html/King-Pin-Tracker.html) maps an interior art quad onto a tracked sign. With source x in [¼,¾], the center still samples ½. The left edge must sample ¼. Reject crossed corners. |
| AE007 | [Spot Clone](https://help.maxon.net/rg/en-us/Content/html/Spot-Clone.html) separates offset and independent donors. Moving the target 10→13 takes a relative donor 8→11. A fixed independent donor stays at 8. |
| AE008 | [Lens Distortion Matcher](https://help.maxon.net/rg/en-us/Content/html/Lens-Distortion-Matcher.html) motivates an off-center fit. Perturb only the return center. Test the inserted line as well as the original grid so bypass cannot pass. |
| AE009 | [Primatte Keyer](https://help.maxon.net/rg/en-us/Content/html/Primatte-Keyer.html?TocPath=Unmult%7CPrimatte+Keyer%7C_____0) distinguishes point samples and 3×3 median sampling. Place one green pixel in eight red neighbors. Keep restoring fractional detail separate from removing spill. |
| AE010 | Reorder two translucent contributors in [Supercomp](https://help.maxon.net/rg/en-us/Content/html/03-Supercomp_layers.html). Preserve separate input identities even if they share an asset. A half-red layer over half-blue gives premultiplied (½,0,¼,¾). The reverse swaps red and blue. |
| AE012 | [Composite Brush](https://aescripts.com/composite-brush/) uses positive and negative samples and describes ignoring earlier effects. For the base test place it first. For original-source sampling, change an upstream blur and expect the same sharp key. Bake that blur into a new input and invalidate the samples. Withhold that variant without a verified original input. Identical fabric and sky colors require a spatial holdout. |
| PR054 | [ROBUSKEY](https://www.robuskey.com/video-plugin/en/) motivates translucent glass. At straight intensity ½ and alpha ¼ require ⅛ over black and ⅞ over white. Multiplying twice produces 1/32 and 25/32. Both pairs differ by ¾, so checking only alpha misses the defect. |
