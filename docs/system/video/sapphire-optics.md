# Optics, stylization and color · SP001–112

[Primary recipes and host grades](sapphire.tsv) · [Second checks by ID](#second-checks) · [Host constraints](sapphire-hosts.md)

The manuals describe controls. The numerical rules and failure cases below are proposed Craft
fixtures. They do not establish an exact vendor formula or a working renderer.

## Five changes to the assessment

Three rows move from gap/binding to core/binding. Two move from gap/gap to core/core.
For these 112 tests the split is **86 core/core, 17 core/binding, 2 gap/binding and 7 gap/gap**.

- **SP011** needs two bands of emission. With [EffectCraft](../apps/effectcraft.md) depth,
  split the highlights before blurring. For unit emission and normalized square boxes of
  radius 1 and 3, two pixels from the point expect 0 and 1/49. Dim detail stays sharp.
  The manual offers 2–50 bands, initially five. [Lenscare](https://www.frischluft.com/lenscare/)
  AE031/PR057 instead blurs scene detail by focus depth. Its constant-radius variant proves
  neither operation. [FilmCraft](../apps/filmcraft.md) still needs an identified depth clip.
- **SP015 and SP020** each need one editable design. Give two elements stable IDs in a
  placement-bound [workspace draft](../ui.md#39-preview). Reorder, cancel a drag, then commit
  a different drag as one undo and reopen with the page closed. Render one planar ghost stack
  or ring-and-ray pattern. Only SP015 tests a separate occluder. Keep multi-design galleries
  and identified 3D lights outside these grades.
- **SP016** can position flares afresh per frame. Track defaults to the background. Bind a
  different plate, put a brighter decoy on the background and use two separated peaks above
  0.6 after preblur. Raise the one-hotspot default to two. Compare neighbors across tile edges,
  own each maximum once, then merge the best two per tile by descending light and ascending
  global row and column. A discarded candidate already ranks below two retained peaks.
  Use a [fixed reduction](../compute.md#mixed-placement-and-reductions) with no later suppression.
  Apply occlusion **after** ranking, starting with alpha. With color pickup off, changing only
  occluder hue must leave visibility unchanged. [Optical Flares](https://www.videocopilot.net/products/opticalflares)
  also distinguishes luminance tracking from layer occlusion and AE lights. Neither this
  reduction nor a saved point establishes persistent identity or solves AE026's scene link.
- **SP070** can apply three packaged cubes with [lut3d](../compute.md). The two space menus
  default to sRGB and strengths to 0.5, 1, 1. For our linear test, interpolate straight RGB
  toward each result in order, then reassociate once. Invert, square, halve at full strength
  maps 0.2 to 0.32. Skipping the middle gives 0.4. Use six knots per axis so 0.8 lands on
  a knot. Three file dialogs and SP101's external configuration remain separate work.

The nine remaining EffectCraft gaps include SP078 and SP112 below. SP027/030/031/034
need bounded mark counts, shapes and ordering. A [splat](../compute.md#the-archived-21)
admits 65,536 dabs, radius 256 and 2²¹ dab/tile pairs. A round dab alone cannot specify an
oriented bristle. SP083 needs ownership of shared corners and cracks through relaxation.
For SP077 bind a [motion plane](../compute.md#planes-and-colour) with direction, confidence
and both times. An alternate clip cannot implicitly supply those vectors. SP101 needs the
configuration and all referenced transforms pinned. A warning on configuration change
does not recover the previous mapping.

## Where the mask enters

Every first input uses the current layer. The other 138 slots start at None. SP001–010 and
SP018–020 explicitly reuse Source for absent Background, SP082 for absent Reflection.
SP022/107/108/111 use foreground coverage without a matte. SP090/091 describe black for absent
depth. Losing a saved binding is an error in every case. Keep [declared mask data](../sdk.md)
separate from final host coverage. An independent plate adds the [binding requirement](changes.md#the-adapter-boundary).

| Pages | Distinguishing input check |
|---|---|
| SP001–010, 012–014, 018–021, 023, 026, 030–031 | Isolate emission or paint before spreading it. SP014 scales source before selection. SP021 samples at the light center. SP023 restricts flash placement. SP026 calls the color input Mask. |
| SP025, 057, 076 | Half coverage fades the processed result. In SP076 retain whole block size. |
| SP039–044, 048, 058 | Pre-masking a motif repeats the window. Post-effect, the selector default, leaves one window. SP043–044 also describe amplitude scaling, with unclear precedence. For SP048/058 fix a four-pixel displacement. Half amplitude samples white at offset two between black endpoints. A final crossfade gives black. |
| SP065–068, 070, 075, 101 | Vary relief independently of effect coverage. Exclude outside contributions in SP070/101. SP075 distinguishes blur exclusion from stamp cropping. A stamp 60% inside survives whole with crop off and clips with crop on. |
| SP077, 078, 082, 083 | Compare flow gating with a hard result mask, eligibility with source masking, reflection shape with output coverage, and alpha-defined tile area with luma. For SP082 select Mask Only as the shape source. |

Of 65 Mask inputs, 58 describe result interpolation. The seven exceptions are SP026, 043,
044, 070, 077, 082 and 101. Use opposing alpha and luma ramps. Mask Use starts at luma
except Flow in SP077. Matte Type starts at color in SP014. Matte Use starts at alpha on
SP022, 083, 107, 108, 110 and 111. Count repeated SP107 labels once. Of 105 pages with
Combine Masks, only SP087 starts at intersection. Its inputs omit a separate mask, so the
selector alone cannot establish a second port. SP107 describes both flash gains in the same
direction. Check each isolated plate view before assigning the gains.

## Four checks that separate similar results

**SP024.** Inspect Threshold, Edges and Halation Only separately before Screen or Add.
A linear level of 1 cannot drive the default threshold of 1.7. On a level-2 edge vary inner
softness, edge width and halo width separately. Clamping first destroys the test.
[Dehancer](https://www.dehancer.com/learn/article/halation) PR038 separates source cutoff
from the range of receiving tones. Vary one side of the step at a time with bloom off.
[Hazy](https://www.filmconvert.com/plugin/hazy) PR071 varies diffusion spread and intensity.
A wider neutral halo alone cannot demonstrate colored edge spill.

**SP078.** Disable downsampling, restarts, matte blur and threshold smoothing. Use red keys
0.8, 0.4, 0.6 and threshold 0.3. With binary coverage 1, 0, 1 the middle break leaves
two singletons. Sorting ascending first and restoring the middle incorrectly changes the ends.
With half coverage on the middle, pre-effect multiplication gives 0.2 there. The default
post-threshold path retains key 0.4 and weights its eligibility. Inspect both diagnostic maps.
For a linear reference, tag each run by the inclusive sum of start flags. Stable-sort
eligible records by key then by run ID. Gather into original run positions. For descending
order negate finite keys to preserve ties.
[API 4 sorting](../compute.md#simulation-operations) leaves angular ownership, restart boundaries
and center collisions to the author. Keep the three-path test open. Radial spans 360° by
default, circular 270°. Zero start variation for the quarter-arc control. [Pixel Sorter 4](https://pixelsorter.studio/support/docs/pixelsorter4)
separates interval trigger and sort key. Its layer-driven keys and mask constraint are AE-only.
Compare a brightness-selected strip ordered by red. This comparator stays outside both samples.

**SP112.** With opaque A at 0.2 and B at 0.8, A wins by default. SP011/090/091 read
white as near, reversing that choice. Define physical near/far once per input. For Craft,
let d = normalized B depth minus normalized A depth, increasing away from camera.
At positive width w use A weight clamp(0.5 + d/w, 0, 1). At w = 0.2 and d = −0.05, 0,
0.05 expect 0.25, 0.5, 0.75. At zero width choose the closer plate and give exact ties
to A. The manual specifies a depth interval, leaving the curve and tie policy open.
[AuxChannels::plane](../sdk.md) cannot identify a peer's depth by itself. Require two
source-depth pairs with matching grids, clocks, validity and projection. Relinking B alone
must invalidate the old pairing. Two color pictures cannot establish this.

**SP096, 108–109.** At threshold 0.5 the zero-knee highlights kernel maps opaque
(1, 0.75, 0.5) to (0.5, 0.25, 0). A common factor of 0.5 instead preserves ratios at
(0.5, 0.375, 0.25). For foreground A = 0.75 over B = 0.25, test Layer subtraction
at −0.5 and MathOps subtraction at +0.5 before display clamping. MathOps lists 17
operations. Absolute difference cannot catch reversed operands. Bit encoding and division
by zero need separate definitions.

## Frequency and work limits

- SP001/003/010/012/013/015/016 list atmosphere frequency 0.1–20. SP032 stroke frequency
  is 1–500. SP074 separates interference 0–500, stripe frequency 1–40 and dropout Y 0–50.
  SP084/085 start at 50 with minimum 1. SP088/089 operate on **brightness**, starting at
  4 and 3 cycles with minimum 0.01. A tone ramp and a rotated spatial grid distinguish them.
- SP006/010/055/074/080/107/110/111 expose octave counts 1–10. For SP055 the tenth
  has 512 times the base frequency and 1/512 amplitude. For a Craft base of 1/128 cycle
  per pixel, octave seven reaches Nyquist and ten reaches four cycles per pixel. Low-pass
  before sampling, accounting for proxy scale. The [kernel](../compute.md) limit of 12 octaves cannot prevent aliasing.
- SP069 uses two independent widths. For normalized Gaussian taps at integer offsets −r to r,
  σ = r/3, subtract radius 12 from radius 6. Unit-gain responses on periodic horizontal
  cosines at 0, 1/128, 1/16 and 1/4 cycles per pixel are 0, 0.0140, 0.4456 and 0.0067
  before bias. Sorting widths erases the sign test. The two separable passes cost 76 reads
  per pixel, or 630,374,400 at UHD before subtraction.
- SP068 and SP082 allow 3–100 spectral steps, initially 5 and 12 respectively. Even one
  full UHD 12-step bilinear gather costs 398,131,200 visits. Three tetrahedral cubes
  at 8K cost as many. Both exceed [device.texels](../limits.md#5-device-gpu) at 268,435,456
  before other work. Charge the actual footprint and reject an excessive plan before dispatch.
  Tiling cannot reset this count.

## Second checks

Each ID links to its Adobe manual. Hold unrelated controls neutral and seeds fixed. Isolate the
named pass, with no outer mix. Additional checks can require optional inputs or modes beyond
the graded recipe. SP052 combing needs the next frame under temporal@1. Reject a missing
neighbor under strict sampling. For SP072 anchor the hold at frame zero. The meaning of
interval zero is unclear, so use one to disable it.

### Lighting

| Manual | Second proof | Failure control |
|---|---|---|
| [SP001 Glow](https://borisfx.com/documentation/sapphire/ae/glow/) | Widen red alone and measure broader red spill around white | In Add mode zero gain preserves source and coverage |
| [SP002 GlowAura](https://borisfx.com/documentation/sapphire/ae/glowaura/) | Reverse twist and observe reversed spiral handedness | Freeze phase speed and static spokes must stop cycling |
| [SP003 GlowDarks](https://borisfx.com/documentation/sapphire/ae/glowdarks/) | Raising threshold admits a second, lighter shadow emitter | Zero darkness leaves both patches unchanged |
| [SP004 GlowDist](https://borisfx.com/documentation/sapphire/ae/glowdist/) | Two unequal peaks above threshold produce equally bright outer edges | Uniform bright field has no interior contour |
| [SP005 GlowEdges](https://borisfx.com/documentation/sapphire/ae/glowedges/) | Change source hue and retain the selected rim color | Raising edge threshold excludes a faint contour |
| [SP006 GlowNoise](https://borisfx.com/documentation/sapphire/ae/glownoise/) | With spread stopped, two-frame jitter repeats noise in pairs | Zero noise amplitude makes different seeds agree |
| [SP007 GlowOrthicon](https://borisfx.com/documentation/sapphire/ae/gloworthicon/) | Wider protection lifts inner fringe while outer shadow remains | Raise threshold past peak and darkening disappears |
| [SP008 GlowRainbow](https://borisfx.com/documentation/sapphire/ae/glowrainbow/) | Double frequency and count more spectral cycles across fixed width | Zero phase speed freezes colors on stationary edges |
| [SP009 GlowRings](https://borisfx.com/documentation/sapphire/ae/glowrings/) | Increase red thickness and widen only the red annulus | Subthreshold pinlights produce no rings |
| [SP010 UltraGlow](https://borisfx.com/documentation/sapphire/ae/ultraglow/) | Increase glow bias and expand the hot region | Disable both spreads and verify zero gain removes core enhancement |
| [SP011 ZGlow](https://borisfx.com/documentation/sapphire/ae/zglow/) | Invert depth polarity and exchange the broad and narrow halos | Remove required depth and refuse the render |
| [SP012 Rays](https://borisfx.com/documentation/sapphire/ae/rays/) | Increase Reverse Rays at positive length to extend beams inward | With reverse disabled an isolated emitter casts outward only |
| [SP013 EdgeRays](https://borisfx.com/documentation/sapphire/ae/edgerays/) | Increase edge thickness and widen the isolated emitter ridge | Zero ray brightness leaves the isolated beam pass empty |
| [SP014 Streaks](https://borisfx.com/documentation/sapphire/ae/streaks/) | Reverse exposure bias to exchange the brighter endpoint | Changing adjacent frames cannot alter this spatial streak |
| [SP015 LensFlare](https://borisfx.com/documentation/sapphire/ae/lensflare/) | Restore two edited ghost offsets after reopening the placement | Cancel a second edit and retain both offsets |
| [SP016 LensFlareAutoTrack](https://borisfx.com/documentation/sapphire/ae/lensflareautotrack/) | At limit one, the brighter of two separated peaks wins | Delete bound tracking plate and refuse background substitution |
| [SP017 LightLeak](https://borisfx.com/documentation/sapphire/ae/lightleak/) | Moving one leak center shifts only that lobe | Disabling every element leaves the leak pass empty |
| [SP018 Glint](https://borisfx.com/documentation/sapphire/ae/glint/) | Preblur suppresses a speck before a broad bright patch | Zero size still brightens cores without extending rays |
| [SP019 GlintRainbow](https://borisfx.com/documentation/sapphire/ae/glintrainbow/) | Shift the spectrum outward and measure displaced spike peaks | Equal zero channel shifts remove dispersion on white |
| [SP020 Glare](https://borisfx.com/documentation/sapphire/ae/glare/) | Rotate asymmetric rays without changing the circular halo radius | Cancel a ray edit and recover the saved pattern |
| [SP021 BokehLights](https://borisfx.com/documentation/sapphire/ae/bokehlights/) | Three sides and zero roundness give a triangular light | Rotation cannot change an ideal circle with noise disabled |
| [SP022 DropShadow](https://borisfx.com/documentation/sapphire/ae/dropshadow/) | Zero foreground opacity reveals the complete independent shadow | Missing bound matte must block foreground alpha substitution |
| [SP023 Flashbulbs](https://borisfx.com/documentation/sapphire/ae/flashbulbs/) | Increase decay rate at fixed hold and brighten the tail | Zero hold removes persistence after an isolated flash |
| [SP024 Halation](https://borisfx.com/documentation/sapphire/ae/halation/) | Increase color spread and raise green relative to red | Linear white at one stays below threshold 1.7 |
| [SP025 Light3D](https://borisfx.com/documentation/sapphire/ae/light3d/) | Flip normal X and exchange left and right diffuse responses | Reject mismatched grids without a declared registration |
| [SP026 SpotLight](https://borisfx.com/documentation/sapphire/ae/spotlight/) | With both lights on, moving one aim leaves the other cone stationary | Disabling both cones leaves ambient light on a flat plate |

### Paint and patterns

| Manual | Second proof | Failure control |
|---|---|---|
| [SP027 AutoPaint](https://borisfx.com/documentation/sapphire/ae/autopaint/) | Switch edge alignment from parallel to perpendicular on straight stripes | Zero jitter preserves stroke locations on repeated still frames |
| [SP028 Sketch](https://borisfx.com/documentation/sapphire/ae/sketch/) | Rotate pencil strokes across a boundary by switching sketch style | Zero line strength leaves only the configured paper color |
| [SP029 Etching](https://borisfx.com/documentation/sapphire/ae/etching/) | Increase line width and preserve spacing on a flat patch | Zero warp and wave leave straight lines straight |
| [SP030 Brush:Oil](https://borisfx.com/documentation/sapphire/ae/brushoil/) | Increase surface roughness and brighten ridges at fixed stroke positions | Reject 65,537 dabs in a single splat operation |
| [SP031 Brush:Chalk](https://borisfx.com/documentation/sapphire/ae/brushchalk/) | Increase blending and reveal underlying marks through overlapping strokes | Zero position variation keeps stroke centers on a regular grid |
| [SP032 Crosshatch](https://borisfx.com/documentation/sapphire/ae/crosshatch/) | Switch to chalk and reveal white strokes on dark ground | Zero stroke strength leaves no hatching with outlines disabled |
| [SP033 Cartoon](https://borisfx.com/documentation/sapphire/ae/cartoon/) | Recolor the ink and preserve interior fill hues | Disabling outlines retains the smoothed fill |
| [SP034 CartoonPaint](https://borisfx.com/documentation/sapphire/ae/cartoonpaint/) | Change the seed and move brush texture within the same outline | Disable edge strength and retain the brush texture |
| [SP035 Posterize](https://borisfx.com/documentation/sapphire/ae/posterize/) | Quantize luminance alone and retain chroma on equal-luminance swatches | Advancing color phase one full cycle restores all boundaries |
| [SP036 HalfTone](https://borisfx.com/documentation/sapphire/ae/halftone/) | Rotate the lattice and preserve dot spacing | A centered square lattice repeats after a quarter turn on uniform gray |
| [SP037 HalfToneColor](https://borisfx.com/documentation/sapphire/ae/halftonecolor/) | Switch cyan, magenta and yellow on white to RGB on black | Aligned RGB screens keep neutral patches free of fringes |
| [SP038 HalfToneRings](https://borisfx.com/documentation/sapphire/ae/halftonerings/) | Advance phase and move bands within stationary cells | Translating by one lattice period restores the interior pattern |
| [SP039 Kaleido:Triangles](https://borisfx.com/documentation/sapphire/ae/kaleidotriangles/) | Shifting the source moves motifs inside fixed triangles | Zero distortion restores the asymmetric source without reflections |
| [SP040 Kaleido:Squares](https://borisfx.com/documentation/sapphire/ae/kaleidosquares/) | Rotating the mirror grid tilts square boundaries | Rotating only the source leaves boundaries axis aligned |
| [SP041 Kaleido:Diamonds](https://borisfx.com/documentation/sapphire/ae/kaleidodiamonds/) | Moving the center translates the whole diamond lattice | An internal shift must leave diamond vertices fixed |
| [SP042 Kaleido:Oct](https://borisfx.com/documentation/sapphire/ae/kaleidooct/) | Increasing outer distance shrinks the octagonal repeat | Inner zoom alone must preserve the repeat spacing |
| [SP043 KaleidoPolar](https://borisfx.com/documentation/sapphire/ae/kaleidopolar/) | Raising the source moves rings radially outward | Five repeats can expose a seam on mismatched borders |
| [SP044 KaleidoRadial](https://borisfx.com/documentation/sapphire/ae/kaleidoradial/) | At 4.5 slices one sector is partial | Zero inner speed freezes a still across unkeyed frames |
| [SP045 FlysEyeCircles](https://borisfx.com/documentation/sapphire/ae/flyseyecircles/) | Maximum overlap chooses the brighter of two gray patches | Minimum chooses the darker patch at that same overlap |
| [SP046 FlysEyeHex](https://borisfx.com/documentation/sapphire/ae/flyseyehex/) | Soft edges blend contrasting hexagons across shared boundaries | Zero softness restores sharp joins without moving centers |
| [SP047 FlysEyeRect](https://borisfx.com/documentation/sapphire/ae/flyseyerect/) | Zero overall distance repeats identical content in every rectangle | Unit distances and zero rotation restore the source |
| [SP048 TileScramble](https://borisfx.com/documentation/sapphire/ae/tilescramble/) | At zero rotation disabling horizontal scramble preserves source columns | Zero scramble restores every displaced landmark |

### Film and edges

| Manual | Second proof | Failure control |
|---|---|---|
| [SP049 FilmBurn](https://borisfx.com/documentation/sapphire/ae/filmburn/) | An isolated linear flash travels at constant speed | Zero motion fixes its center through brightness flicker |
| [SP050 FilmEffect](https://borisfx.com/documentation/sapphire/ae/filmeffect/) | Raising print exposure darkens mids while raising negative exposure brightens them | Disabling correction suppresses both exposure responses |
| [SP051 FilmDamage](https://borisfx.com/documentation/sapphire/ae/filmdamage/) | Longer hair persistence reduces replacements over a fixed sequence | Zero scratch opacity preserves hairs while hiding scratches |
| [SP052 VHSDamage](https://borisfx.com/documentation/sapphire/ae/vhsdamage/) | With combing alone alternate rows use the next frame | Disabling combing removes every future row |
| [SP053 Vignette](https://borisfx.com/documentation/sapphire/ae/vignette/) | With positive blur invert its region to soften the center | Zero blur leaves both regions equally sharp |
| [SP054 BleachBypass](https://borisfx.com/documentation/sapphire/ae/bleachbypass/) | Zero saturation neutralizes a colored patch with grain disabled | Zero effect amount recovers the colored source |
| [SP055 Grain](https://borisfx.com/documentation/sapphire/ae/grain/) | Two-frame jitter holds one pattern per pair | Zero jitter freezes the pattern across distant frames |
| [SP056 GrainStatic](https://borisfx.com/documentation/sapphire/ae/grainstatic/) | Monochrome noise alone gives equal channel residuals on gray | Zero amplitudes leave every pixel intact |
| [SP057 UltraGrain](https://borisfx.com/documentation/sapphire/ae/ultragrain/) | Match channel settings in mono for equal residuals on gray | Double only red grain gain and red residuals diverge |
| [SP058 Diffuse](https://borisfx.com/documentation/sapphire/ae/diffuse/) | Zero vertical diffusion keeps alternating horizontal stripes intact | Vertical diffusion alone must mix those rows |
| [SP059 VintageColor2Strip](https://borisfx.com/documentation/sapphire/ae/vintagecolor2strip/) | Red strip preview isolates red as a monochrome record | Changing only cyan dye leaves that record untouched |
| [SP060 VintageColor3Strip](https://borisfx.com/documentation/sapphire/ae/vintagecolor3strip/) | Complementary masks distinguish saturated primaries before printing | Amount zero restores the source in result view |
| [SP061 EdgeDetect](https://borisfx.com/documentation/sapphire/ae/edgedetect/) | Chroma mode suppresses neutral steps while retaining isoluminant hue edges | Mono must suppress the same hue edge |
| [SP062 EdgeDetectDouble](https://borisfx.com/documentation/sapphire/ae/edgedetectdouble/) | First-pass preview reveals one ridge before doubling | Second-pass brightness alone cannot alter that preview |
| [SP063 EdgesInDirection](https://borisfx.com/documentation/sapphire/ae/edgesindirection/) | Bidirectional mode equalizes opposing step responses | Disabling it restores polarity sensitivity along the chosen axis |
| [SP064 EdgeColorize](https://borisfx.com/documentation/sapphire/ae/edgecolorize/) | Rotating colors 180 degrees exchanges opposite edge colors | Flat regions must retain their selected background color |
| [SP065 Emboss](https://borisfx.com/documentation/sapphire/ae/emboss/) | Reversing light swaps the lit flank of a bump | Equal-luma hue changes in bumps leave shading unchanged |
| [SP066 EmbossShiny](https://borisfx.com/documentation/sapphire/ae/embossshiny/) | Changing light direction moves a specular peak around a dome | Zero highlight brightness retains only diffuse shading |
| [SP067 EmbossDistort](https://borisfx.com/documentation/sapphire/ae/embossdistort/) | Negative distortion reverses displacement at fixed bump polarity | Zero distortion retains shading on an unbent grid |
| [SP068 EmbossGlass](https://borisfx.com/documentation/sapphire/ae/embossglass/) | Unequal spectral warps split a white line across sloped relief | Matching warps realign channels under neutral lighting |

### Stylization

| Manual | Second proof | Failure control |
|---|---|---|
| [SP069 BandPass](https://borisfx.com/documentation/sapphire/ae/bandpass/) | Swapping blur widths reverses deviations from midgray | Equal widths leave only the chosen gray offset |
| [SP070 ColorFuse](https://borisfx.com/documentation/sapphire/ae/colorfuse/) | Half-strength inversion alone maps a linear gray ramp to midpoint | Reject a missing required cube before mixing |
| [SP071 DogVision](https://borisfx.com/documentation/sapphire/ae/dogvision/) | Rotating a yellow-blue palette changes both chromatic poles | Unit original mix restores all three primaries |
| [SP072 DigitalDamage](https://borisfx.com/documentation/sapphire/ae/digitaldamage/) | At interval four, frames 3 and 5 hold frames 0 and 4 respectively | Interval one removes holds while preserving other damage |
| [SP073 JpegDamage](https://borisfx.com/documentation/sapphire/ae/jpegdamage/) | With errors enabled zero jitter repeats the error pattern | At zero error rate changing seed has no effect |
| [SP074 TVDamage](https://borisfx.com/documentation/sapphire/ae/tvdamage/) | Activating monochrome removes chroma from saturated bars | Zero reception strength removes ghosts while retaining enabled scanlines |
| [SP075 Grunge](https://borisfx.com/documentation/sapphire/ae/grunge/) | Background alpha mode preserves a translucent ramp beneath stamps | Removing an active third stamp preserves the other two |
| [SP076 Mosaic](https://borisfx.com/documentation/sapphire/ae/mosaic/) | Stronger preblur reduces contrast between neighboring blocks | Full source mix restores detail inside every block |
| [SP077 PixelMosh](https://borisfx.com/documentation/sapphire/ae/pixelmosh/) | Flow masking permits displaced blocks across a hard edge | Unblurred alpha masking must confine both pulse and flow |
| [SP078 PixelSort](https://borisfx.com/documentation/sapphire/ae/pixelsort/) | Pre-effect masking halves the red key on a half-covered stripe | Post-threshold masking changes eligibility but preserves the raw key |
| [SP079 PseudoColor](https://borisfx.com/documentation/sapphire/ae/pseudocolor/) | Source scaling darkens low tones at fixed hue frequency | With scaling disabled, changing its amplifier leaves brightness unchanged |
| [SP080 PsykoBlobs](https://borisfx.com/documentation/sapphire/ae/psykoblobs/) | Moving the noise shifts blobs independently of source landmarks | Zero phase speed freezes colors on a static seeded field |
| [SP081 PsykoStripes](https://borisfx.com/documentation/sapphire/ae/psykostripes/) | Increasing stripe magnitude adds cycles across a flat patch | With zero magnitude, rotating the stripe direction changes nothing |
| [SP082 PrismLens](https://borisfx.com/documentation/sapphire/ae/prismlens/) | In Shape mode a mask-only cutout moves with the reflection | An output mask must stay fixed as the reflection moves |
| [SP083 RomanTile](https://borisfx.com/documentation/sapphire/ae/romantile/) | Enabling alpha cropping trims tiles at the opaque boundary | Maximum cracking leaves a constant patch intact |
| [SP084 ScanLines](https://borisfx.com/documentation/sapphire/ae/scanlines/) | A full line shift reproduces the pattern without noise | Zero sharpness removes stripes even when channel shifts differ |
| [SP085 ScanLinesMono](https://borisfx.com/documentation/sapphire/ae/scanlinesmono/) | Change the bright endpoint to amber and inspect tinted peaks | Noise frequency changes nothing with noise disabled |
| [SP086 Solarize](https://borisfx.com/documentation/sapphire/ae/solarize/) | At unit brightness, threshold zero inverts midtones | Keep unit brightness at threshold one to preserve in-range colors |
| [SP087 StripSlide](https://borisfx.com/documentation/sapphire/ae/stripslide/) | Reverse strip order to expose the opposite edge first | Zero blur and zero progress hide the background behind opaque strips |
| [SP088 Zebrafy](https://borisfx.com/documentation/sapphire/ae/zebrafy/) | More cycles give tighter bands on a smooth ramp | Default phase speed leaves a held frame unchanged |
| [SP089 ZebrafyColor](https://borisfx.com/documentation/sapphire/ae/zebrafycolor/) | Raise blue frequency alone to increase blue crossings | Zero saturation removes colored fringes despite unequal channel frequencies |
| [SP090 ZFogExponential](https://borisfx.com/documentation/sapphire/ae/zfogexponential/) | White depth fogs less than black at default polarity | Complementing depth and reversing polarity must reproduce the same haze |
| [SP091 ZFogLinear](https://borisfx.com/documentation/sapphire/ae/zfoglinear/) | Opposed luma and alpha ramps reverse fog when switched | Equal near and far amounts must erase depth variation |

### Adjustments and compositing

| Manual | Second proof | Failure control |
|---|---|---|
| [SP092 ChannelSwitcher](https://borisfx.com/documentation/sapphire/ae/channelswitcher/) | Blue mapped from constant one ignores varying input blue | With premultiplication enabled, zero output alpha must clear RGB |
| [SP093 ClampChroma](https://borisfx.com/documentation/sapphire/ae/clampchroma/) | Lower the luma ceiling to darken a bright gray | An unsaturated gray below both limits must stay unchanged |
| [SP094 DuoTone](https://borisfx.com/documentation/sapphire/ae/duotone/) | Move the threshold and track the two-color midpoint | Narrowing softness must sharpen the transition without moving its center |
| [SP095 Gamma](https://borisfx.com/documentation/sapphire/ae/gamma/) | Gamma above one brightens a positive midtone | Matching input and output gamma restores it at unit gain |
| [SP096 Hotspots](https://borisfx.com/documentation/sapphire/ae/hotspots/) | Raising the red threshold suppresses marginal red spots | Black threshold offset preserves their original selection |
| [SP097 HueSatBright](https://borisfx.com/documentation/sapphire/ae/huesatbright/) | With luma preservation enabled a partial hue turn retains luminance | At zero saturation equal-luma patches agree with preservation on |
| [SP098 Invert](https://borisfx.com/documentation/sapphire/ae/invert/) | Enabling red inversion alongside luma and chroma restores red | Alpha stays fixed unless independently inverted |
| [SP099 Monochrome](https://borisfx.com/documentation/sapphire/ae/monochrome/) | Halving all weights preserves the normalized result on color bars | Reject zero-sum weights before normalization in the proposed kernel |
| [SP100 MultiTone](https://borisfx.com/documentation/sapphire/ae/multitone/) | Disable six interior colors to leave a two-color ramp | Editing a disabled color must leave the ramp unchanged |
| [SP101 OCIOTransform](https://borisfx.com/documentation/sapphire/ae/ociotransform/) | Reverse an invertible transform and recover the original chart | Reject a substituted LUT when resolving a pinned transform |
| [SP102 QuadTone](https://borisfx.com/documentation/sapphire/ae/quadtone/) | Reduce upper interval softness to sharpen only the highlights | Sharpening highlights must leave both lower intervals unchanged |
| [SP103 Threshold](https://borisfx.com/documentation/sapphire/ae/threshold/) | Raising red threshold delays red onset on a gray ramp | Green and blue transitions must keep their original positions |
| [SP104 Tint](https://borisfx.com/documentation/sapphire/ae/tint/) | Zero source saturation leaves only the selected tint colors | Neutral tints and unit saturation must preserve source hue |
| [SP105 TriTone](https://borisfx.com/documentation/sapphire/ae/tritone/) | Moving the middle anchor shifts where its color appears | Changing lower softness must leave the upper interval intact |
| [SP106 ShowBadColors](https://borisfx.com/documentation/sapphire/ae/showbadcolors/) | Matte output marks both classes white and valid pixels black | Inverting the matte leaves the ordinary warning view unchanged |
| [SP107 EdgeFlash](https://borisfx.com/documentation/sapphire/ae/edgeflash/) | Isolated foreground shows spill from the hidden background | Zeroing both flash amplitudes must eliminate cross-edge spill |
| [SP108 Layer](https://borisfx.com/documentation/sapphire/ae/layer/) | Multiplying by opaque white preserves an opaque background | Screen with white foreground must produce white instead |
| [SP109 MathOps](https://borisfx.com/documentation/sapphire/ae/mathops/) | Adding 0.2 and 0.6 with A gain two gives 1.0 | Swapping inputs must yield 1.4 before display clipping |
| [SP110 MatteOps](https://borisfx.com/documentation/sapphire/ae/matteops/) | Two-frame jitter holds a noisy edge for a pair | Zero jitter freezes that texture across frames |
| [SP111 MatteOpsComp](https://borisfx.com/documentation/sapphire/ae/matteopscomp/) | Switching a hard external matte from alpha to luma changes occlusion | An omitted matte uses foreground alpha. A broken binding blocks output |
| [SP112 ZComp](https://borisfx.com/documentation/sapphire/ae/zcomp/) | At zero blend width black depth wins over white by default | Reversing depth sense must swap the winner at unequal depths |
