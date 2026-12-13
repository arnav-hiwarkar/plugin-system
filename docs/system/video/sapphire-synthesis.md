# Lenses, geometry and synthesis · SP113–199

[Recipes and host grades](sapphire.tsv) · [Manuals and second checks](#second-checks) · [Host audit](sapphire-hosts.md)

**68 of these 87 tasks fit both proposed hosts.** Sixteen more need a FilmCraft binding.
Three lack essential inputs in both designs. The grades cover the primary tests at small
sizes. The bounds, tie rules and numerical examples here specify Craft fixtures. The linked
manuals establish the controls, without specifying all the math.

## Fourteen changes to the assessment

| IDs | New result | What makes the primary test possible |
|---|---|---|
| SP113, 121, 130 | core/core | A finite pupil, including source-dependent clipping or channel weights, needs no scene. |
| SP122, 123, 131 | core/binding | Read a selected kernel crop or independent plates through EffectCraft layers. |
| SP134–136 | core/binding | Interpolate two or three filtered pictures using valid depth. SP134 also needs a kernel. |
| SP147, 163, 164 | core/binding | Merge connected regions on the complete guide before a bounded CPU pass. |
| SP183, 195 | core/core | Generate marks locally or animate six points. Neither primary test follows a host path. |

Five cases move from gap/gap and nine from gap/binding. SP125–126, 137–140
and 170 still need independent guides. Use [layers and media.read](../apps/effectcraft.md)
for selected peers and [aux-channels](../compute.md#planes-and-colour) for eligible depth.
[FilmCraft](../apps/filmcraft.md#22-extension-offers) still needs the
[clip or track binding](changes.md#bind-an-image-without-pretending-every-document-has-layers).
Reorder two identically named clips, then revoke access. Reading a new neighbor or switching
to a default would give a plausible wrong frame.

## Which samples count

All 87 manuals start on the current layer. The other 100 slots start at None. Eighty
pages list Mocha Project. SP122, 131, 134–136, 146 and 160 omit that control.
Keep these input roles distinct from the host's final coverage.

| IDs | Input experiment |
|---|---|
| SP114–118, 125–127, 133 | SP114 with face restriction off gives full coverage, skin key, external matte or their product. SP125–126 use the source for an unassigned guide. In SP115–118, 126–127 and 133 exclude masked-out contributors and retain excluded destinations. Normalize selected taps, returning the original on zero weight. SP133 has two mix controls. Zero on both need not disable softening. |
| SP113, 121, 124, 128–130, 132, 141 | All except SP141 mix the finished result, even though SP132 calls the port Matte. SP141 uses alpha or mask to open holes **before** stacking. Test a transparent center and a transparent surround in opposite stacking orders. |
| SP119–120, 137–140, 143–158 except 146 | Scale the shutter spread or displacement per destination. At half strength a four-pixel shift should reach a white sample at two between black endpoints. SP137, 145, 151 and 154 also list pre/post masking, initially post. Their precedence is unclear. Test source clipping and result mixing separately. In SP137 masking the lens itself can create a gradient at an otherwise flat edge. |
| SP161–164, 171–173 | Gate SP161–162 emission before glow. SP163 weights eligible targets, SP164 scales lengths. In SP171 switch between brightness, occlusion and flicker. With flicker selected a black region should stop variation without deleting dust. SP172–173 apply RGB or alpha to sites before spreading rays. Frequency controls scale, Sparkle Speed controls time. |
| SP174–194 | Use a source-free [generator](../sdk.md#52-rastergenerator-rastertransition-rasterblend) only for independent output. Nineteen pages default output opacity to Copy From Input. SP179 and 185 omit that menu. Use an effect on the current plate when its alpha matters, even with generated RGB. Compare identical colors over opposing alpha ramps. SP182 restricts emboss, SP192 and 194 scale the warp. |

## Footprints and clocks

**SP113, 121 and 130.** For each candidate source pixel, rotate the offset into the
pupil, weight covered taps and normalize before clipping. In SP113 positive optical
vignette trims the inward side of an off-axis highlight and negative trims the outward
side. Use the source point's distance from frame center, even across tiles. Renormalizing
after clipping would erase the darkening. SP121 can reuse one RGBA fetch for three
half-pixel-wide rings of radii 1, 2 and 3. Use opaque test plates. SP130 can use a
centered 7×7 [convolution](../compute.md#the-archived-21) with an identity at zero.
Custom iris art, signed highlights and wide, varying apertures need separate proofs.

**SP116, 124, 129 and 132.** Preserve zero RGB at zero alpha after filtering.
For SP124 compare 255 times adjacent differences on a normalized gray ramp without
quantizing the image. For SP129 use separate [median](../compute.md#additional-image-and-simulation-operations)
calls. Nine hot samples dominate a 3×3 window and lose in a 5×5 window. The
manual Size range reaches 40. The host radius limit of four does not establish
subpixel or large-window support. For SP132 dilate a strong-edge mask to cover
every center whose sharpening kernel crosses that edge.

**SP122, 123 and 134.** Turn automatic centering off. For a point at p, tap j about anchor a
stamps at p + j − a, so output x reads x + a − j. With the anchor inside a 3×3
crop allow up to two samples per side, four at double spacing. Declare the crop on
the separate kernel image, including its own origin. Threshold before normalization.
In color mode on SP122–123, sums (2, 1, 0.5) give (1, 0.5, 0.25) under
maximum-channel scaling. Independent scaling gives (1, 1, 1). Luma sum, nonzero
count and crop area are other divisors. Refuse zero divisors. Use unequal nonzero
plate scales in SP123 and the convolution-only combine mode. In Add mode composite
the sharp front over the filtered back before adding the filtered front.

**SP131 and 134–136.** SP131 uses three widths, with front and middle alpha unless
separately overridden. Filter associated color and coverage together. Red over green
over blue at alpha ½, ¼ and 1 yields (½, ⅛, ⅜) inside uniform patches. Swapping
the first two gives (⅜, ¼, ⅜). SP134–136 instead offer 2–50 depth layers, initially
five. For a normalized white-near guide use d = 1 − z to get near zero, far one.
Pin component, projection, range and validity. At focus 0.5 and width 0.2 the
sharp zone spans 0.4 to 0.6. In interpolation mode blend adjacent filtered levels
by d. In SP134–135 use depths 0, ½, 1 and zero focus width. For SP136
put focus and width at zero. Halfway between identity and a 5×5 box a unit point
gives 13/25 at center and 1/50 at each neighbor. Test far-to-near compositing
separately on an occluding edge. Mixing copies cannot recover hidden detail.

**SP119 versus SP120, 145 and 154.** Only the first needs shutter-time
`cx.params_at` under [temporal@1](../sdk.md). For duration one frame sample
t − ½, t, t + ½. At 24 fps a half-frame shift adds 14,700,000 ticks to each.
On a four-pixel-per-frame pan the centroid moves two pixels. For offsets 0, 4, 0
in combined mode equal weights give centroid 4/3. Blur Only removes the current
pose. The other three interpolate spatial poses on one picture. SP120 at offsets
0 through 4 with weights 1 through 5 gives centroid 8/3, reversed weights 4/3.
Keep SP159 blur off for its seeded pose test. Seek using local time. For SP162
and 183 freeze jitter at zero, otherwise seed by floor(local frame / interval).
At interval two, frames −1 and 0 belong to different groups.

**SP137–160.** Preblur of radius r followed by a central difference needs r + 1 guide
pixels per side, independent of the displaced source reach. For SP139 use eight
integer offsets with filter off on a horizontal guide ramp. White balance constrains
unwarped colors and does not imply invariant luma at an edge. For SP142 follow
Manual Amount's detailed End fade description over the conflicting generic mode
summary. For SP146 pin a rectangle to (0,0), (8,0), (6,4), (2,4) in cyclic order.
The center maps to (4,8/3). Corner averaging gives (4,2). Exclude Bulge because the
listed default, neutral value and range conflict. SP156 specifies an inner onset
and rotation at the edge. SP160's input is already widened by 4/3. A forward scale of ¾ on
its central half leaves ⅝ of output width for the two outer quarters, slope 5/4.

## Geometry without a new permission

The [processor rules](../kinds.md#32-additions-and-the-extension-list) withhold
`scene@1` and `geometry@1` in both apps. A local projection can use its own
parameters. SP146, 150, 155, 168 and 192 can invert a planar transform. Check
winding, determinant and the sign of the homogeneous divisor over the requested
rectangle. Refuse a pole for these finite tests. Expand mapped bounds by the
filter footprint and [split wrap at real borders](../compute.md#grids-extent-and-demand).
For curved maps with no tighter proof reserve the whole eligible source or refuse.
SP127 computes its own tilted focus map. SP162's swivel, tilt and zoom and SP171's
perspective box work in local space. Moving a document camera must leave all these
fixtures unchanged. A camera-linked mode would require sampled identity and transforms.

- **SP161, 162, 195.** Store start, four optional interior [Point2 controls](../sdk.md#42-every-parameter-type)
  and end with stable IDs. Disable point three as well for SP162's two-endpoint test.
  For SP195 interpolate enabled knots with a cubic per span, 16 chords per cubic.
  Skip degenerate chords and reject zero total length. Parameterize color by cumulative length, break nearest-chord
  ties by ordinal and displace with one animated swirl. In a 640×360 test, exhaustive
  evaluation takes at most 18,432,000 chord comparisons. The Aurora menu lists local
  spline and Follow Path despite its 3D summary.
- **SP161 stays gap/gap.** [Four expressions](scene-inputs.md#titles-and-path-binding) miss an appended segment. The manual also
  distinguishes a single path, all masks, current text and tracked outlines. Its AE
  path/text choice excludes Premiere. Reverse the contour order on two visually identical
  masks, or reshape a ligature. The starting point, traversal and glyph association matter
  even if a coverage bitmap matches. A live read needs [timed contours or shaped runs](../needs/checks/effectcraft-workflows.md#bindings-that-still-need-evidence)
  with source, topology, space and transform. Refuse a stale binding. A tracked copy needs
  [separate analysis](sapphire-hosts.md) and cannot follow a later edit.
- **SP147, 163, 164.** Use four-connected `components` with no wrap and
  [ordered border merges](../compute.md#global-kernels). Consume labels in a single
  `KernelMode::Frame` pass in first-pixel order. Use at most two objects and refuse
  excess. A 129×65 fixture with four RGBA32F surfaces and two u32 planes costs
  603,720 payload bytes before padding, copies and scratch. For SP147 put unit peaks
  at columns 63 and 65. At threshold 0.6 a bridge of 0.6 leaves two regions, 0.75
  makes one centered at 64 with total light 2.75. The manual starts at 20 centers.
- **Edges versus area.** For SP163 take the closest eligible facing edge per shape,
  breaking ties in row order. For SP164 choose pixel area as size. Rectangles 8×8 and
  24×8 have area ratio 1 to 3 but perimeter ratio 1 to 2. Allocate eight starts by
  area and space each share around its own perimeter. Use straight segments and no
  branches for the allocation test. The published maxima of 500 targets and 2,000
  outgoing bolts remain untested. For SP170 accumulate one ray per height sample in
  source order. Offset by a scaled height gradient and round to the nearest cell.
  Landing columns 62, 64, 64, 64, 66 give counts 1, 0, 3, 0, 1 before
  blur. The 1–5 density control gives no exact ray count.

## Synthesis bounds

Use full-grid coordinates and stable cell IDs. For the small procedural tests use up
to four octaves per field, a fixed seed and local seconds. Low-pass before the projected
frequency reaches half a cycle per delivered sample. Keep that filter fixed across crops.
SP165–169 need at most five ramp stops, six weighted sites, two radial stops, two line
families or five shape points respectively. For SP166 use weights 1 / (1 + (distance / size)²).
For a sharper boundary raise the weights to a higher power before normalizing
across enabled points. Reject a collapsed gradient or zero weight sum. In SP172–173
use one glint per cell with rays shorter than one pitch. Count the home cell and eight
neighbors even at tile edges.

**SP174.** The [product description](https://borisfx.com/products/sapphire/) links
Bubbles to three profiles. The manual specifies nearest distance, squared nearest
distance and an average over neighbors. For equal weights and orbits within ¼ of
unit pitch the home site is at most √0.5 + ¼ away. Outside the surrounding 3×3,
every site is at least 1.25 away. Nine candidates suffice for the first two.
Variable weights or the average profile need a different bound.

**SP183.** Place one seeded capsule in each 16×16 cell. At its center evaluate
noise and four neighboring samples to find the gradient. Use its perpendicular for
positive length, its direction for negative length and a fixed axis on flat patches.
With half-length 10 and radius 3, the reach of 13 cannot cross a whole neighboring
cell. Composite the nine candidate marks in global cell order. At 640×360 and four
octaves this costs at most 41,472,000 octave evaluations before post-sharpening.
Compare short and long marks at fixed centers as well as the sign change. This
bounded procedure uses synthetic noise and no source-dependent placement or bristles.
It leaves [SP027 and the brush tests](sapphire-optics.md#five-changes-to-the-assessment) open.

**SP175–194.** Count nested evaluations. SP175's twelve spectral taps over three
octaves require 36 octave evaluations per pixel if computed directly. SP185's
four passes of three octaves cost twelve. Weights at gain 0.8 sum to 2.952.
At the maximum use eight weighted calls of eight octaves each, within the
[12-octave limit per call](../compute.md#additional-image-and-simulation-operations). SP178 starts in Difference,
so request Comp for ordering. SP190 derives independent channels from one seed.
SP191 exposes a separate color seed. SP192 and 194 use the half-warp checks below.

**SP196–199.** Manual position is the initial SP196 mode. Test automatic flight
over ten local frames, refusing zero duration for this division. In SP198 choose
an isolated pulse inside the repeat window and a linear three-frame decay. The
manual describes flash decay without specifying a separate plume lifetime.
SP197 and 199 remain **gap/gap**. Their data and calibration have no verified
source here. Use a rights-cleared relief map for the Moon and a versioned catalog
and city table for the sky. For a small reference, shade a unit hemisphere with
light (sin θ, 0, −cos θ) and disable ambient effects. At 0° the center is dark,
at 180° fully lit. For up to 64 stars use hour angle equal to Greenwich sidereal
angle plus east longitude minus right ascension. Rotate to the observer's horizon
using latitude and declination, then into the view. Clip behind the camera before
perspective division. At fixed UTC, 15° east adds 15° to hour angle.
A magnitude cutoff of 6 includes fainter stars than 2 despite conflicting wording.
For both date modes compare 1 January 00:30 at UTC+1 with 31 December 23:30 UTC of the preceding year.
Keep the date model, offset and data digests with the placement. Never infer them
from wall time or fetch missing data.

## Work per placement

The [device ceiling](../limits.md#5-device-gpu) is 268,435,456 texel visits across the
step. These counts include only the named reads. Add validation, halos, resampling
and other passes before admission. Use 1920×1080 and 3840×2160 respectively.

| Direct evaluation | Visits per pixel | HD | UHD |
|---|---:|---:|---:|
| SP113 or 121, one shared 9×9 gather | 81 | 167,961,600 | 671,846,400 |
| SP119 or 154, three bilinear samples | 12 | 24,883,200 | 99,532,800 |
| SP139, eight bilinear samples plus four lens reads | 36 | 74,649,600 | 298,598,400 |
| SP145, default 15 bilinear samples | 60 | 124,416,000 | 497,664,000 |
| SP175, twelve bilinear samples of precomputed noise | 48 | 99,532,800 | 398,131,200 |

Even at HD three independent 9×9 channel gathers cost 503,884,800 visits. At UHD
eight bilinear taps leave just 3,014,656 visits, too few for one extra full image.
Tiling cannot reduce that sum. Price a qualified CPU route separately or refuse.
Never change a saved radius, shutter or number of layers to make a render fit.

## Second checks

Each link points to the Adobe user manual. Fix other controls and test on the indicated
pass before outer mixing. These additional probes can require ungraded modes or extra
bindings. The [primary ledger](sapphire.tsv) defines the scope of each grade.

### Lenses and filtering

| Manual | Second proof | Failure control |
|---|---|---|
| [SP113 AdvancedDefocus](https://borisfx.com/documentation/sapphire/ae/advanceddefocus/) | With vignette off rotate a pentagon and compare its vertices with the shape preview | Rotating a circular pupil must leave the spread unchanged |
| [SP114 Beauty](https://borisfx.com/documentation/sapphire/ae/beauty/) | Combine a 0.6 skin key and 0.5 external matte to show 0.3 coverage | Disabling detection leaves only the supplied 0.5 |
| [SP115 Blur](https://borisfx.com/documentation/sapphire/ae/blur/) | Switch a saturated impulse to mono and check that all three channels agree | A hot pixel outside a hard matte must contribute nothing inside |
| [SP116 BlurChannels](https://borisfx.com/documentation/sapphire/ae/blurchannels/) | Blur alpha alone and observe a wider coverage edge | Changing only red gain leaves the alpha footprint fixed |
| [SP117 BlurChroma](https://borisfx.com/documentation/sapphire/ae/blurchroma/) | Set chroma scale to zero and compare a neutral field with original luma | A neutral ramp cannot acquire a color fringe from chroma blur alone |
| [SP118 BlurDirectional](https://borisfx.com/documentation/sapphire/ae/blurdirectional/) | Shift only red along a vertical blur and measure its centroid against green | With no shift and equal weights the impulse stays centered |
| [SP119 BlurMoCurves](https://borisfx.com/documentation/sapphire/ae/blurmocurves/) | Shift a one-frame shutter by half a frame on a linear pan and advance the smear centroid | At a fixed nonzero shift the blur-only result stays in place without smear |
| [SP120 BlurMotion](https://borisfx.com/documentation/sapphire/ae/blurmotion/) | In mono, bias exposure toward the last pose and require all three channels to peak there | Replace adjacent frames with flashes and require identical output |
| [SP121 DefocusPrism](https://borisfx.com/documentation/sapphire/ae/defocusprism/) | Increase ring thickness at fixed separation and measure a broader red band | Set blue gain to zero and require no blue halo |
| [SP122 Convolve](https://borisfx.com/documentation/sapphire/ae/convolve/) | Normalize colored taps separately and recover equal channel sums from unequal totals | With autocenter on, moving the manual anchor must have no effect |
| [SP123 ConvolveComp](https://borisfx.com/documentation/sapphire/ae/convolvecomp/) | At unit gamma a half-covered red plate over black gives 0.5 red for either declared association | Applying the matte twice would give 0.25 and must fail |
| [SP124 Deband](https://borisfx.com/documentation/sapphire/ae/deband/) | Grow protected edges and compare the wider exclusion zone in the edge view | A flat field must produce no edge signal |
| [SP125 EdgeBlur](https://borisfx.com/documentation/sapphire/ae/edgeblur/) | With the guide unassigned compare the edge view with a deliberate copy of the source | A flat bound guide must suppress every source edge in that view |
| [SP126 EdgeAwareBlur](https://borisfx.com/documentation/sapphire/ae/edgeawareblur/) | Enable alpha edges on a black guide with an alpha jump to block flow across it | A mismatched guide grid must fail the declared same-size test |
| [SP127 FreeLens](https://borisfx.com/documentation/sapphire/ae/freelens/) | Inspect the generated depth map as the focal offset moves | A matte-excluded highlight cannot brighten an included neighbor |
| [SP128 GrainRemove](https://borisfx.com/documentation/sapphire/ae/grainremove/) | Raise the edge threshold to remove speckles from the protection view | Zero smoothing leaves the original texture intact |
| [SP129 Median](https://borisfx.com/documentation/sapphire/ae/median/) | With equal 3×3 windows switch between shared and channel controls and compare outputs | A lone hot pixel must not survive either mode |
| [SP130 RackDefocus](https://borisfx.com/documentation/sapphire/ae/rackdefocus/) | Darken the center of the aperture and inspect the hole on a single bright point | A source mix of one must restore the same point at any radius |
| [SP131 RackDfComp](https://borisfx.com/documentation/sapphire/ae/rackdfcomp/) | Replace the middle alpha with a supplied matte and inspect its defocused boundary | Hiding the middle cannot change an opaque foreground interior |
| [SP132 Sharpen](https://borisfx.com/documentation/sapphire/ae/sharpen/) | Raise the threshold past a previously protected step and expose sharpening there | A uniform patch must stay constant at positive gain |
| [SP133 SoftFocus](https://borisfx.com/documentation/sapphire/ae/softfocus/) | Place a bright excluded point next to a masked dark patch and observe the point stays sharp | The dark patch must receive no spill from that point |
| [SP134 ZConvolve](https://borisfx.com/documentation/sapphire/ae/zconvolve/) | Change the kernel crop and check that the kernel preview shrinks while the focus zone stays fixed | A missing kernel must not silently become a circular pupil |
| [SP135 ZDefocus](https://borisfx.com/documentation/sapphire/ae/zdefocus/) | At focus 0.5 and width 0.2 the focus overlay selects 0.41 and excludes 0.61 | Invert the depth encoding and its polarity together and require the same overlay |
| [SP136 ZBlur](https://borisfx.com/documentation/sapphire/ae/zblur/) | Increase far fog only on constant-color patches and measure the depth ramp | A near patch with zero near fog must keep its color |
| [SP137 Distort](https://borisfx.com/documentation/sapphire/ae/distort/) | Rotate the warp direction by 90 degrees and compare orthogonal landmark shifts | A uniform lens with lens masking off cannot shift the image |
| [SP138 DistortBlur](https://borisfx.com/documentation/sapphire/ae/distortblur/) | Increase warp at fixed blur and move the streak centroid without lengthening it | A constant guide must leave a crisp impulse |
| [SP139 DistortChroma](https://borisfx.com/documentation/sapphire/ae/distortchroma/) | With unequal spectral colors turn white balance on and test a flat lens over white | Any remaining tint on that unwarped patch fails the balance check |
| [SP140 DistortRGB](https://borisfx.com/documentation/sapphire/ae/distortrgb/) | Give all channels equal displacement and compare with the single warp | A neutral edge must show no fringing when all gains match |
| [SP141 InfiniteZoom](https://borisfx.com/documentation/sapphire/ae/infinitezoom/) | In No Spiral mode a twist of one adds 30 degrees per level | With zero twist the same landmarks must recur after doubling zoom |

### Warps, contours and light

| Manual | Second proof | Failure control |
|---|---|---|
| [SP142 ParallaxStrips](https://borisfx.com/documentation/sapphire/ae/parallaxstrips/) | Manual amount zero with End fade restores the source | Automatic mode must ignore Manual Amount |
| [SP143 WarpBubble](https://borisfx.com/documentation/sapphire/ae/warpbubble/) | Shift Start offsets the entire field at zero speed | Changing the seed has no effect at zero amplitude and unit zoom |
| [SP144 WarpBubble2](https://borisfx.com/documentation/sapphire/ae/warpbubble2/) | At equal speed identical fields double the offset on a coordinate ramp | Disable B and its seed changes must disappear |
| [SP145 WarpChroma](https://borisfx.com/documentation/sapphire/ae/warpchroma/) | With neutral colors and unit brightness zero warp restores the plate | Changing only the adjacent frames cannot recolor the streak |
| [SP146 WarpCornerPin](https://borisfx.com/documentation/sapphire/ae/warpcornerpin/) | Pin four distinct corner labels and check their winding and destinations | Reject three collinear destinations before sampling |
| [SP147 WarpDrops](https://borisfx.com/documentation/sapphire/ae/warpdrops/) | Double the area of a uniform patch about a fixed centroid and double its local wave offset | A bound black guide produces no wave even over a bright source |
| [SP148 WarpFishEye](https://borisfx.com/documentation/sapphire/ae/warpfisheye/) | A reflected edge reveals a reversed border glyph outside the source | With alpha preserved, samples fully beyond an unwrapped border must be transparent |
| [SP149 WarpMagnify](https://borisfx.com/documentation/sapphire/ae/warpmagnify/) | Turning an elongated lens by 90 degrees exchanges the long and short coverage axes | Turning a circular lens with equal gains must leave the field unchanged |
| [SP150 WarpPerspective](https://borisfx.com/documentation/sapphire/ae/warpperspective/) | Above a visible horizon enable repetition separately from tiled sampling below | Tiling alone must leave the upper region clear |
| [SP151 WarpPolar](https://borisfx.com/documentation/sapphire/ae/warppolar/) | A periodic source closes cleanly with two repeats but a half extra repeat can leave a seam | Reject equal radii before dividing by band width |
| [SP152 WarpPuddle](https://borisfx.com/documentation/sapphire/ae/warppuddle/) | A quarter turn exchanges the crest extents on an ellipse | Rotation must have no effect with unit relative height |
| [SP153 WarpPuff](https://borisfx.com/documentation/sapphire/ae/warppuff/) | Rotate the offset by 90 degrees on a vertical step with row markers | Zero distortion must recover sharp markers despite guide blur |
| [SP154 WarpRepeat](https://borisfx.com/documentation/sapphire/ae/warprepeat/) | Pre-mask a single dot to repeat it at three sites, then restrict the result to one site with post-masking | With zero warp and no mask all exposures must coincide with the original |
| [SP155 WarpTransform](https://borisfx.com/documentation/sapphire/ae/warptransform/) | Apply tilt to a grid and vary perspective to change convergence | With tilt and swivel zero, perspective alone must have no effect |
| [SP156 WarpVortex](https://borisfx.com/documentation/sapphire/ae/warpvortex/) | Increasing the inner radius suppresses central twist at zero offset | At zero twist and speed the remaining offset must rotate all radii equally |
| [SP157 WarpWaves](https://borisfx.com/documentation/sapphire/ae/warpwaves/) | Advance by one wavelength and recover the field on a static plate | Setting phase speed to zero must stop motion without keys |
| [SP158 WarpWaves2](https://borisfx.com/documentation/sapphire/ae/warpwaves2/) | Reverse both speeds and time on opposing waves and recover the original field | At zero amplitude for A its phase changes cannot move B |
| [SP159 Shake](https://borisfx.com/documentation/sapphire/ae/shake/) | Shift only red phase on a horizontal wave to separate a white marker by channel | With independent RGB noise off and phases and gains equal the marker stays neutral |
| [SP160 StretchFrameEdges](https://borisfx.com/documentation/sapphire/ae/stretchframeedges/) | Shift a labeled edge off center and compare exposed borders under tile and reflection | No wrap must expose black instead of another copy |
| [SP161 UltraZap](https://borisfx.com/documentation/sapphire/ae/ultrazap/) | With jitter and wiggle off move a short lit span along a local spline | Changing the local spline cannot redirect a selected external contour |
| [SP162 Zap](https://borisfx.com/documentation/sapphire/ae/zap/) | A bolt cut by a hard matte still casts glow beyond the edge | A black matte must suppress all emission even inside the glow radius |
| [SP163 ZapTo](https://borisfx.com/documentation/sapphire/ae/zapto/) | Shorten maximum distance until the farther target loses all strikes | A black eligibility mask must leave no targets even on strong edges |
| [SP164 ZapFrom](https://borisfx.com/documentation/sapphire/ae/zapfrom/) | With spacing variation off, starts trace a rectangle at regular intervals | A black matte must remove bolts without erasing the guide edge view |
| [SP165 Gradient](https://borisfx.com/documentation/sapphire/ae/gradient/) | Enable a contrasting middle stop and inspect the interior hue | After disabling the stop its color must have no influence |
| [SP166 GradientMulti](https://borisfx.com/documentation/sapphire/ae/gradientmulti/) | Reducing softness narrows the mixed band between equal points | A disabled sixth point must leave no trace even at maximum test size |
| [SP167 GradientRadial](https://borisfx.com/documentation/sapphire/ae/gradientradial/) | Swap end colors on a two-stop gradient without moving its center | At unit aspect rotating the ramp cannot move the transition |
| [SP168 Grid](https://borisfx.com/documentation/sapphire/ae/grid/) | Increase horizontal width only and compare isolated cross sections away from crossings | Spacing zero must disable all extra major line weight |
| [SP169 Shape](https://borisfx.com/documentation/sapphire/ae/shape/) | Raise pointiness above one and count five spikes on the star | At pointiness zero and full roundness changing point count cannot alter a circle |
| [SP170 Caustics](https://borisfx.com/documentation/sapphire/ae/caustics/) | A flat height map gives uniform density and a localized ridge redistributes energy | Losing a bound height map must refuse rendering without switching to procedural bumps |

### Procedural textures and sky

| Manual | Second proof | Failure control |
|---|---|---|
| [SP171 Dust](https://borisfx.com/documentation/sapphire/ae/dust/) | Move focus from near to far and swap which speck is sharp | With blur off, refocusing changes neither radius nor centroid |
| [SP172 Sparkles](https://borisfx.com/documentation/sapphire/ae/sparkles/) | Place one center inside a narrow white matte and follow its rays outside | Cover only the ray tips and no new glint should appear |
| [SP173 SparklesColor](https://borisfx.com/documentation/sapphire/ae/sparklescolor/) | On neutral glints, switch a red opaque matte from RGB to alpha and recover white rays | Changing only matte RGB in alpha mode cannot tint those rays |
| [SP174 TextureCells](https://borisfx.com/documentation/sapphire/ae/texturecells/) | For nearest distance 0.5, inspect 0.5 in Round and 0.25 in Puffy before coloring | Do not average neighbors in either nearest profile |
| [SP175 TextureChromaSpiral](https://borisfx.com/documentation/sapphire/ae/texturechromaspiral/) | Move the center onto an isolated peak and keep all twelve taps there | Reject a two-step request below the documented minimum of three |
| [SP176 TextureFlux](https://borisfx.com/documentation/sapphire/ae/textureflux/) | Advance morph time and watch stationary contours change shape | At zero morph speed a seek alone cannot move the field |
| [SP177 TextureFolded](https://borisfx.com/documentation/sapphire/ae/texturefolded/) | Increase only fold frequency and count finer bends against a fixed carrier | With fold speed zero, replay at a later time must retain the folds |
| [SP178 TextureLoops](https://borisfx.com/documentation/sapphire/ae/textureloops/) | Switch from Add to Screen for two overlapping 0.5 gray rings and measure 1 then 0.75 | A disabled third set cannot change either value |
| [SP179 TextureMicro](https://borisfx.com/documentation/sapphire/ae/texturemicro/) | Increase detail and measure more high-frequency energy before thresholding | With both shift and boil stopped the grain cannot crawl |
| [SP180 TextureMoire](https://borisfx.com/documentation/sapphire/ae/texturemoire/) | Enable signed rings and inspect alternating lobes before display clipping | With unit relative width, rotating a ring set cannot change it |
| [SP181 TextureNeurons](https://borisfx.com/documentation/sapphire/ae/textureneurons/) | Change the arm count from three to five and count crossings on a small circle | With arms and glow off no radial strands may survive |
| [SP182 TextureNoiseEmboss](https://borisfx.com/documentation/sapphire/ae/texturenoiseemboss/) | Raise the bump cutoff and widen flat regions before lighting | Zero bump scale must erase relief even with a moving light |
| [SP183 TextureNoisePaint](https://borisfx.com/documentation/sapphire/ae/texturenoisepaint/) | Set jitter to two and compare held sites at frames 0 and 1 with new sites at 2 | Jitter zero must keep placement stable across reverse seeks |
| [SP184 TexturePlasma](https://borisfx.com/documentation/sapphire/ae/textureplasma/) | Raise threshold and measure thinner lines before glow | At fixed phase and zero speed no line may drift |
| [SP185 TextureRidges](https://borisfx.com/documentation/sapphire/ae/textureridges/) | Reverse the inversion threshold and compare narrow bright and dark bands | With one outer pass its frequency multiplier cannot shift any ridge |
| [SP186 TextureSpots](https://borisfx.com/documentation/sapphire/ae/texturespots/) | At positive warp gain moving the warp changes spot offsets | With gain zero neither warp frequency nor speed can move a spot |
| [SP187 TextureTiles](https://borisfx.com/documentation/sapphire/ae/texturetiles/) | Rotate a linear morph gradient by 90 degrees and swap the axis of shape change | At zero gradient the gradient angle must have no effect |
| [SP188 TextureWeave](https://borisfx.com/documentation/sapphire/ae/textureweave/) | Increase only vertical frequency and count more vertical strands | Spacing between horizontal strands must stay fixed when only vertical frequency changes |
| [SP189 Clouds](https://borisfx.com/documentation/sapphire/ae/clouds/) | Enable boiling with fixed shift and see detail evolve in place | With boiling off, changing boil detail cannot alter the image |
| [SP190 CloudsColorSmooth](https://borisfx.com/documentation/sapphire/ae/cloudscolorsmooth/) | Translate the texture and recover the same displacement in all channels | Returning to the original seed must restore every channel after a seek |
| [SP191 CloudsMultColor](https://borisfx.com/documentation/sapphire/ae/cloudsmultcolor/) | Increase color frequency to produce finer chroma on fixed cloud forms | At zero tint strength changing color octave count cannot add detail |
| [SP192 CloudsPerspective](https://borisfx.com/documentation/sapphire/ae/cloudsperspective/) | Compare a half mask to the field sampled at half the projected displacement | A final dissolve of two dark endpoint samples misses a bright midpoint |
| [SP193 CloudsPsyko](https://borisfx.com/documentation/sapphire/ae/cloudspsyko/) | Animate color phase with shift and boiling off to recolor fixed patches | Freezing phase speed too must stop all color changes |
| [SP194 CloudsVortex](https://borisfx.com/documentation/sapphire/ae/cloudsvortex/) | At a ring with 90 degrees of twist a half mask selects the 45-degree sample | A midpoint peak must survive even with dark samples at 0 and 90 degrees |
| [SP195 Aurora](https://borisfx.com/documentation/sapphire/ae/aurora/) | Restore swirl and animate color phase along the saved curve after reopening | Changing a disabled point cannot deform the band |
| [SP196 LaserBeam](https://borisfx.com/documentation/sapphire/ae/laserbeam/) | Enable timed motion and compare a middle frame with one past the duration | With time off, changing start time cannot move the manual segment |
| [SP197 Luna](https://borisfx.com/documentation/sapphire/ae/luna/) | In date mode two local times with matching UTC and date rollover give the same phase | Manual phase must ignore edits to the date and offset |
| [SP198 MuzzleFlash](https://borisfx.com/documentation/sapphire/ae/muzzleflash/) | Compare a direct seek into the fading interval with sequential rendering | In Always mode changing repeat spacing cannot insert a dark frame |
| [SP199 NightSky](https://borisfx.com/documentation/sapphire/ae/nightsky/) | Raise the magnitude limit from 2 to 6 and admit a magnitude-4 star beside a magnitude-0 star | With twinkle and flicker off the brighter star must stay fixed |
