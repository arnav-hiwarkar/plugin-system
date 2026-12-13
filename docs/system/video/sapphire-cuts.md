# Builders and transitions · SP230–298

[Primary proofs](sapphire.tsv) · [Second checks](#second-checks) · [Host evidence](sapphire-hosts.md)

**67 of these 69 tasks fit both designs on paper.** The two gaps are an editable
parameter link with scaling and offset (SP230) and a Job bound to one side of a cut (SP293).
The shared cases comprise the transition builder and 66 ordinary transitions.
The manual links below document controls. The algorithms, sample policies and
refusal tests are proposed Craft behavior.

## Five changes to the assessment

Use 64×64 progressive plates, 24 fps, unit speed and exact samples. All five
move from gap/gap to core/core for the following tests only.

| ID | What the parent can do | Limit |
|---|---|---|
| SP231 | Run a pinned image child per side, mix by progress, run a third on the result. Key one gain. | The parent owns timing. No child replay. |
| SP233 | Sample each ramp on a 16×16 lattice, quantize from 16 levels to 4 and back, then composite ordered round dabs of radius 2→1→2 before mixing. Disable jitter for the color count. | Count colors at opaque dab centers before the mix. The manual puts **minimum** brush size at midpoint. The earlier largest-stroke test was wrong. No bristle claim. |
| SP238 | For local step i and period N=1…20, freeze selected blocks from the mix at j = i − (i mod N). Evaluate both plates and the mix weight at j. | Use a fixed linear mix. At most four pictures including the current pair. N=1 is live. Zero is listed without a cadence rule. Decline it. |
| SP250 | At a manual trigger use previous and current A for one flow field and previous and current B for another. Warp each by its own block vectors before mixing. | Start after one step. Require all four pictures, directional confidence and bounded displacement. Automatic pulse timing and cross-device pixel identity stay open. |
| SP251 | Mix first, split each row into above-threshold runs and stably sort by red within each run. Use complete scan bands in the CPU reference. | Disable restarts. Radial and circular ownership are [separate tests](sapphire-optics.md#four-checks-that-separate-similar-results). |

[Temporal reads](../compute.md#time-dependencies) and [host kernels](../compute.md#the-archived-21)
cover the bounded operations. Require the exact earlier step on each port. For SP238 at i=3,
N=2 on the cut below, the damaged block uses A28 and B8 at ½. Applying ¾ to those
same frozen pictures changes the block. Neither test reads a previous output. API 4 limits feedback to effects and generators.

## Builder operations

The [Boris FX guide for Adobe](https://borisfx.com/documentation/sapphire/ae/general-info/) distinguishes
a host mask or background wired inside Effect from a Transition with two branches,
a dissolve and downstream processing. A final mask cannot replace a mask feeding a blur.
The guide describes parameter ramps and movable peaks separately from publication.
It warns about excess published controls, excludes popup publication and nested widgets,
and names Retime and TimeWarpRGB as excluded nodes. The [product history](https://borisfx.com/products/sapphire/)
advertises all 30 time effects in both builders. The [2024 demonstration](https://borisfx.com/videos/sapphire-2024-look-creator-in-builder/)
also advertises temporal nodes. Availability by mode and build remains unresolved.
The guide’s sequential warning names Feedback and Trails and conflicts with its
[2024 render-order account](sapphire-time.md#analysis-and-replay). It establishes
no general sequential restriction on these 69 entries.

1. **Edit.** Use [D129](../needs/checks/motion-contract.md#building-one-effect).
   Duplicate a unary child with a fresh ID, connect it downstream, fork its output,
   preview just that child and bypass it. One enabled occurrence computes once.
   Cancel must restore the original graph and lanes. Apply commits one validated
   revision. Undo and fork again without recycling a published ID. A disabled
   unary node forwards its input. An unavailable active node fails.
2. **Publish.** PR031 needs one threshold. D129 also fans one sample out unchanged
   to identical schemas. SP230 asks for the [proposed mapping](changes.md#build-a-designer-without-another-scripting-language), including
   a scale and offset on the second destination. At x=0.4, identity and 0.5x+0.1
   yield 0.4 and 0.3. A second application gives 0.25. Check both bounds for
   negative scale. Changing the mapping changes the binding. Retire its old lane,
   preserve keys and reject unresolved links. The [512-ID limit](../persistence.md#3-parameters-and-state-evolution)
   counts static, active and retired parameters. It is a Craft limit.
3. **Mix.** For SP231 double x, pass y unchanged, blend linearly and square.
   At x=¼, y=¾, p=¼ expect 81/256. Squaring before mixing gives 84/256.
   Swapping processed branches alone gives 121/256. Test reversal separately
   with the asymmetric kernel below. A thumbnail cannot prove writer order.
4. **Transfer.** Boris documents portable editable presets and warns that importing
   a Premiere project into AE can leave builders empty. For a [Craft preset](../persistence.md#9-presets)
   match entry, pin and profile. Carry typed graph and bindings in state, lane
   values and chosen keys in values. Merge preserves wiring and requires identical
   addressed bindings. Replace remaps foreign child IDs, edges, layout, lanes and
   keys together. Reject an opaque edge or unavailable child before modifying the
   destination. Rebind external inputs locally. Exclude named tracking blobs.
   Preview a different topology as a private draft. D193 value overrides cannot
   change edges. At 24→30 fps, elapsed frame 4 maps to 5 and frame 1 to 1¼.
   Refuse the latter on a whole-frame-only lane without an agreed conversion.

## Four clocks and real handles

Of 67 transition pages, 66 list direction and automatic timing. All 66 list Auto Trans as off.
Manual fields are Dissolve Percent (34), Wipe Percent (28), Amount (SP288, 290,
296) and Trans Amount (SP295). On SP286–290, 293 and 295–298 the automatic
description names a different field. SP295 lists 0.5 yet describes automatic
animation by default. SP291 counts frames instead. Preserve explicit mode and
units. A keyed plateau can hold the reveal while both sources keep moving.
For SP291 index the authored runs by exact frame ordinal. Keep the optional
inversion cycle independent. A seek must recover the same run and inversion
even when the two periods differ.

- **Placement.** [EffectCraft](../apps/effectcraft.md#4-compute-integration)
  requires both overlapping Normal 2D contributions. Outside the interval resume
  ordinary composition. [FilmCraft](../apps/filmcraft.md#transition-admission-and-dispatch)
  binds chronological A and B after effects, Motion and opacity. At 24 fps,
  cut 24, span [22,26), A starts at source 4 on timeline 0 and B at 8 on 24.
  Read A26–29, B6–9 at p=0,¼,½,¾. At 26 present B10 alone. Probe p=1 separately.
- **Pictures and keys.** Reverse only B with a 12-frame duration and read
  B21,20,19,18. The moving clock is one native tick below each next boundary.
  Hold B10 instead. Its keys follow the moving clock unless Hold Filters is on.
  Neither operation reverses the cut. Seek 25,22,24,23,25,25,23,22 cold and
  compare ordered source IDs, ticks, keys, weights and output against play.
- **Treatment.** Keep spatial direction, keyed progress, playback and
  [D131 reversal](../compute.md#time-and-stages) separate. For a reversed
  asymmetric kernel swap complete ports and complement p exactly once inside
  the parent. With A=3, B=7 and weight p² expect 6 at halfway. Reversing
  again gives 4. Linear interpolation misses the error. Determine membership
  before rounding. The last native tick can round to 1 in binary32. Cap an
  interior value and its complement at the largest float below one.
- **Support.** At the [FilmCraft pin](sapphire-hosts.md#craft-evidence-at-the-pins)
  (paths relative to `crates/`), `edit/src/transitions.rs:60–72,120–140` checks
  timeline geometry.
  `engine/src/lib.rs:1678–1707` can return the same absent duration for a
  missing parent and a still. Walk the actual chain. Reject restricted B In=7
  or A exclusive Out=29 independently. With timestamps 0,2,5,8 and requests
  0,3,2,0, the second needs 2 and 5 at weight ⅓ toward 5. Removing 5 from
  the authorized range fails even though both ends pass. Require decoded
  samples through [writer consumption](../adapter.md#what-reached-the-writer).
  The native reverse step and failed-neighbor fallback in `render/src/lib.rs:268–277,729–736`
  would invalidate these controls if reused.

[Adobe](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/clip-handles-settings.html)
describes both warned repetition and refused cuts. A [single edge](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/apply-single-sided-transitions.html)
is a separate placement. Of the 67 manual input descriptions, SP232, 235, 237,
239, 248, 250, 252, 257, 259, 260, 263, 269, 288, 292 and 294 specify transparency
when Background is omitted. SP261 reuses Source. The other 51 give no such
rule. None licenses substituting a missing required handle. FilmCraft needs
a declared empty edge and `.empty_sides()` for transparency.

## Tracking one side

SP293 alone lists Mocha Project here. Its selector defaults to To. The
[guide](https://borisfx.com/documentation/sapphire/ae/general-info/) warns that
Premiere 2025 may show both clips for From or omit the second in a UI, and a
trim can require retracking. The guide also reports black renders on the wrong
track. Test a legitimately black plate with correct provenance separately.

Use [the proposed selector](changes.md#analyze-one-side-of-a-cut). The
[Job surface](../sdk.md#514-job-and-placement-data) has a singular input.
Under `common::OwnFrames` the host checks the bound input at delivery. The proposed
selector would narrow that binding without creating another consent family.
Bind To on a moving triangle and put a circle on From.
Change only the circle. The isolated analysis input must remain identical,
even if the changed pair invalidates the Job. Reverse the reveal and switch
monitors without redirecting the triangle. Deny From, the monitor composite
and the first sample outside the selected interval. After a trim, side switch,
relink or correction reject stale pages and late adoption. Reacquire after a
checkpoint. Verify the cutout moves independently of the background and lands
on the chosen subject. Rendering an existing contour proves no read authority.

## Other transition workflows

At t=7, a clip [0,12), overlap [4,12) and authored transition [6,10) give
7/12, 3/8 and 1/4 under half-open arithmetic. These distinguish timing choices.
These fractions are test inputs. The manuals leave endpoint sampling open.

| Workflows | Evidence and failure control |
|---|---|
| AE003, PR034 | [Universe](https://help.maxon.net/uni/en-us/Content/html/spectralicious-transition.html) distinguishes keyed Mix and a chosen B layer from timeline alignment. For PR034 offset only the spectrum by +1. At frame 25 require A30 and B10 for color while A29 and B9 still supply the visible pair. Reject a deficient A tail. |
| AE085, PR021 | [Motion Bro](https://motionbro.com/help/differences-between-overlap-transitions-and-cut-transitions/?mobrowser=true) distinguishes selected overlapping clips from adjustment layers affecting everything below. A lower sentinel must survive the overlap path. [Timing repair](https://motionbro.com/blog/updates/new-tool-for-adjusting-transition-timing-in-premiere/) rebuilds a compatible pack from the current selection. Reject a stale source or insufficient handle before replacement. |
| PR022, PR059 | For [Gal](https://premieregal.com/buytoolkit) freeze the pan direction and shake seed, then shift the cut. For [FxFactory Pro](https://fxfactory.com/info/fxfactorypro/) hold A while the generator advances. Reject an animation tied to the held picture. |
| PR032, PR068 | [Continuum](https://borisfx.com/documentation/continuum/bcc-lens-flare-dissolve-1/) distinguishes clip, transition and keyed timing. Hold the flare phase through a moving pair. For [VitaScene](https://www.prodad.com/Video-Effects-Transitions/VitaScene-V5-PRO-103685%2Cl-us.html) change a light key without retiming the input grades. |
| PR063 | [Wipology](https://fxfactory.com/help/wipology/69E7B329-F896-4391-A5A6-C010EDCC0393.localized/49461AA3-F7C6-4A01-9AA1-C789B9D2BC39.localized/) transfers settings across hosts. Trim only the object [track](https://fxfactory.com/help/wipology/topics/parameter-image-premierepro.html) or [layer](https://fxfactory.com/help/wipology/topics/parameter-image-aftereffects.html) short. Reject the required third read outside overlap. |
| PR064 | Pixelan places preset keys within a selected [AE overlap](https://pixelan.com/dissolvemaster/help-adobe-after-effects.htm). Its [Premiere guide](https://www.pixelan.com/dissolvemaster/help-adobe-premiere.htm) plots keys over the transition duration. Reject a transfer that silently uses clip length. |
| PR066, PR069 | Inspect the back of the [fold](https://www.pixelan.com/3d/intro.htm) with asymmetric letters. Reverse the treatment without reversing footage. For the [historical pencil transition](https://helpx.adobe.com/premiere/desktop/use-premiere-with-other-apps/plug-ins.html) swap perpendicular strokes between plates. A static edge overlay fails. |

[Premiere replacement](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/copy-and-paste-transitions.html)
preserves duration and alignment but resets settings. Test it separately from
preset Merge. [Edge direction and start/end values](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/change-transition-settings.html)
also vary independently of Reverse.

## Second checks

Each row pairs one manual with an additional Craft test. Reject a result
showing the fault in the last column. Hold unrelated controls fixed.

| Manual | Perturbation | Failure control |
|---|---|---|
| [SP230 Effect](https://borisfx.com/documentation/sapphire/ae/effect/) | Duplicate and rename the driven node | A new writer silently inherits the old keys |
| [SP231 Transition](https://borisfx.com/documentation/sapphire/ae/transition/) | Preview the post-mix square then cancel | The saved graph retains a trial edge |
| [SP232 Dissolve](https://borisfx.com/documentation/sapphire/ae/dissolve/) | Run the quadratic blend backward at ½ | Double reversal returns 4 instead of 6 |
| [SP233 DissolveAutoPaint](https://borisfx.com/documentation/sapphire/ae/dissolveautopaint/) | Set jitter cadence to two and seek 3,2,1,2 | Steps 2 and 3 use different site positions |
| [SP234 DissolveBlur](https://borisfx.com/documentation/sapphire/ae/dissolveblur/) | Zero the outgoing blur only | The incoming radius also collapses |
| [SP235 DissolveBubble](https://borisfx.com/documentation/sapphire/ae/dissolvebubble/) | Change the sign of the second warp amplitude | The outgoing grid reverses too |
| [SP236 DissolveDefocus](https://borisfx.com/documentation/sapphire/ae/dissolvedefocus/) | Rotate a triangular iris on a single impulse | The aperture stays circular |
| [SP237 DissolveDiffuse](https://borisfx.com/documentation/sapphire/ae/dissolvediffuse/) | Reflect X and tile Y near a numbered corner | The opposite X edge leaks in |
| [SP238 DissolveDigitalDamage](https://borisfx.com/documentation/sapphire/ae/dissolvedigitaldamage/) | Set freeze period to one | An older marker remains inside a damaged block |
| [SP239 DissolveDistort](https://borisfx.com/documentation/sapphire/ae/dissolvedistort/) | Turn the warp direction 90° on a linear ramp | Displacement remains parallel to the ramp gradient |
| [SP240 DissolveEdgeRays](https://borisfx.com/documentation/sapphire/ae/dissolveedgerays/) | Move the ray origin on a mixed edge | A constant mixed field still emits edge rays |
| [SP241 DissolveFilm](https://borisfx.com/documentation/sapphire/ae/dissolvefilm/) | Raise gamma on a dark and a bright patch | The change is a uniform gain including endpoints |
| [SP242 DissolveFlashbulbs](https://borisfx.com/documentation/sapphire/ae/dissolveflashbulbs/) | Set one flash and vary its decay over held steps | The source picture freezes with the flash |
| [SP243 DissolveGlare](https://borisfx.com/documentation/sapphire/ae/dissolveglare/) | Mix equal complementary ramps before thresholding | Glares survive where the sum is uniformly below threshold |
| [SP244 DissolveGlint](https://borisfx.com/documentation/sapphire/ae/dissolveglint/) | Enable just one diagonal ray pair | A perpendicular pair remains |
| [SP245 DissolveGlintRainbow](https://borisfx.com/documentation/sapphire/ae/dissolveglintrainbow/) | Tint just the incoming glint on white | Outgoing rays acquire that tint |
| [SP246 DissolveGlow](https://borisfx.com/documentation/sapphire/ae/dissolveglow/) | Set outgoing glow width to twice incoming | Both points keep equal spread |
| [SP247 DissolveLensFlare](https://borisfx.com/documentation/sapphire/ae/dissolvelensflare/) | Rotate only the flare rays | The entire hotspot path rotates |
| [SP248 DissolveLightLeak](https://borisfx.com/documentation/sapphire/ae/dissolvelightleak/) | Stop one leak element with its speed control | Every other moving element stops |
| [SP249 DissolveLuma](https://borisfx.com/documentation/sapphire/ae/dissolveluma/) | Compare difference and signed subtraction on reversed ramps | Swapping A and B changes absolute difference order |
| [SP250 DissolvePixelMosh](https://borisfx.com/documentation/sapphire/ae/dissolvepixelmosh/) | Hold the manual flow trigger and vary pulse interval | Automatic timing moves the manual trigger |
| [SP251 DissolvePixelSort](https://borisfx.com/documentation/sapphire/ae/dissolvepixelsort/) | At ½ mix [¼,¾] with [¾,¼] then sort above zero | The output is [¼,¾] instead of two halves |
| [SP252 DissolvePuddle](https://borisfx.com/documentation/sapphire/ae/dissolvepuddle/) | Set inner and outer radii with a narrow ripple band | A marker well inside the central hole moves |
| [SP253 DissolveRays](https://borisfx.com/documentation/sapphire/ae/dissolverays/) | Swap dark and light ray modes on a flat field with one dark line | Both select the bright field |
| [SP254 DissolveShake](https://borisfx.com/documentation/sapphire/ae/dissolveshake/) | Disable random motion and vary only X wave phase | A Y displacement appears |
| [SP255 DissolveSpeckle](https://borisfx.com/documentation/sapphire/ae/dissolvespeckle/) | Double vertical noise frequency only | Horizontal grain spacing also halves |
| [SP256 DissolveStatic](https://borisfx.com/documentation/sapphire/ae/dissolvestatic/) | Split the final grid into unequal tiles | Static restarts at each tile origin |
| [SP257 DissolveTiles](https://borisfx.com/documentation/sapphire/ae/dissolvetiles/) | Set incoming scramble to zero | An incoming tile changes position |
| [SP258 DissolveUltraGlow](https://borisfx.com/documentation/sapphire/ae/dissolveultraglow/) | Expand the threshold region using positive bias | Only the final image gain changes |
| [SP259 DissolveVortex](https://borisfx.com/documentation/sapphire/ae/dissolvevortex/) | Reverse the second vortex multiplier | First-plate landmarks reverse their spin |
| [SP260 DissolveWaves](https://borisfx.com/documentation/sapphire/ae/dissolvewaves/) | Turn displacement 90° relative to wave travel | Crests retain longitudinal compression only |
| [SP261 DissolveZap](https://borisfx.com/documentation/sapphire/ae/dissolvezap/) | Omit the optional background on a layer and suppress bolt emission | An unintended fade to transparency appears |
| [SP262 WipeBlobs](https://borisfx.com/documentation/sapphire/ae/wipeblobs/) | Offset only the visible border | The underlying blob coverage changes |
| [SP263 WipeBubble](https://borisfx.com/documentation/sapphire/ae/wipebubble/) | Halve edge width around a warped grid | Distortion persists beyond the narrowed band |
| [SP264 WipeCells](https://borisfx.com/documentation/sapphire/ae/wipecells/) | Switch from growing to shrinking cells at fixed seed | Cell sites are regenerated |
| [SP265 WipeChecker](https://borisfx.com/documentation/sapphire/ae/wipechecker/) | Stretch before a 45° rotation | Long axes remain screen aligned |
| [SP266 WipeCircle](https://borisfx.com/documentation/sapphire/ae/wipecircle/) | Rotate a noncircular ellipse about its center | The center translates |
| [SP267 WipeClock](https://borisfx.com/documentation/sapphire/ae/wipeclock/) | Separate opening and closing angles by 180° | Only one edge moves |
| [SP268 WipeClouds](https://borisfx.com/documentation/sapphire/ae/wipeclouds/) | Freeze translation and vary the timing gradient | The noise pattern itself drifts |
| [SP269 WipeDiffuse](https://borisfx.com/documentation/sapphire/ae/wipediffuse/) | Suppress diffusion and keep the band width | Random offsets survive near the edge |
| [SP270 WipeDots](https://borisfx.com/documentation/sapphire/ae/wipedots/) | Shift the dot lattice half a period | Coverage stays fixed at old centers |
| [SP271 WipeDoubleWedge](https://borisfx.com/documentation/sapphire/ae/wipedoublewedge/) | Rotate the two wedges by 90° | The new mask repeats the original at a partial reveal |
| [SP272 WipeFlux](https://borisfx.com/documentation/sapphire/ae/wipeflux/) | Animate morph with fixed translation | A single rigid translation explains every contour |
| [SP273 WipeFourWedges](https://borisfx.com/documentation/sapphire/ae/wipefourwedges/) | Change aspect on a four-wedge X | The four arms move as one rigid rotation |
| [SP274 WipeLine](https://borisfx.com/documentation/sapphire/ae/wipeline/) | Feather an oblique line across a tile seam | The ramp restarts at the seam |
| [SP275 WipePixelate](https://borisfx.com/documentation/sapphire/ae/wipepixelate/) | Increase clustering while keeping the block grid | Fractional blocks appear at worker boundaries |
| [SP276 WipeRectangle](https://borisfx.com/documentation/sapphire/ae/wiperectangle/) | Rotate a nonsquare rectangle by a quarter turn | Horizontal and vertical reaches fail to exchange |
| [SP277 WipeRings](https://borisfx.com/documentation/sapphire/ae/wiperings/) | Add a radial timing gradient | All radii still cross together at equal ring phase |
| [SP278 WipeStar](https://borisfx.com/documentation/sapphire/ae/wipestar/) | Vary pointiness at fixed tip count | New tips appear at full resolution |
| [SP279 WipeStripes](https://borisfx.com/documentation/sapphire/ae/wipestripes/) | Shift stripes by half a period | The angle or spacing changes |
| [SP280 WipeTiles](https://borisfx.com/documentation/sapphire/ae/wipetiles/) | Rotate the sides of a diamond tile | Cell spacing jumps at a tile seam |
| [SP281 WipeWedge](https://borisfx.com/documentation/sapphire/ae/wipewedge/) | Rotate a single wedge through the angle origin | A second sliver opens across the seam |
| [SP282 WipePlasma](https://borisfx.com/documentation/sapphire/ae/wipeplasma/) | Stop phase and vary only the plasma gradient | The colors of both input plates change |
| [SP283 WipePointalize](https://borisfx.com/documentation/sapphire/ae/wipepointalize/) | Vary stroke alignment near an edge | All polygons remain isotropic |
| [SP284 WipeWeave](https://borisfx.com/documentation/sapphire/ae/wipeweave/) | Move horizontal strands alone | Vertical texture travels with them |
| [SP285 WipeMoire](https://borisfx.com/documentation/sapphire/ae/wipemoire/) | Change only the B ring frequency | A ring spacing changes in the isolated A field |
| [SP286 SwishPan](https://borisfx.com/documentation/sapphire/ae/swishpan/) | Overlap opaque half-gray strips with blur off | The screened overlap is ½ instead of ¾ |
| [SP287 Swish3D](https://borisfx.com/documentation/sapphire/ae/swish3d/) | Select chroma warp on a neutral moving bar | All channel centroids coincide despite nonzero split |
| [SP288 CardFlip](https://borisfx.com/documentation/sapphire/ae/cardflip/) | Add a spin with zero slide and no shadow | The projected pivot translates |
| [SP289 FilmBurnTransition](https://borisfx.com/documentation/sapphire/ae/filmburntransition/) | Turn off the leader and keep the flash seed | A leader glyph remains |
| [SP290 FilmRoll](https://borisfx.com/documentation/sapphire/ae/filmroll/) | Set damage to zero and vary border height | Changing the border reverses roll direction |
| [SP291 FlutterCut](https://borisfx.com/documentation/sapphire/ae/fluttercut/) | Two cycles of AA and BB with one C after each run except the last | Anything other than AACBBCAACBB |
| [SP292 HyperPull](https://borisfx.com/documentation/sapphire/ae/hyperpull/) | Offset the outgoing projection center | The incoming center follows it |
| [SP293 MochaWhip](https://borisfx.com/documentation/sapphire/ae/mochawhip/) | Track To and style only the outgoing background | The tracked contour switches to From |
| [SP294 HyperPush](https://borisfx.com/documentation/sapphire/ae/hyperpush/) | Disable incoming rotation only | The outgoing spin disappears |
| [SP295 ParallaxStripsTransition](https://borisfx.com/documentation/sapphire/ae/parallaxstripstransition/) | Show strips and leave an exposed corner at maximum size | A coverage repair reports success while the corner leaks |
| [SP296 StripSlideTransition](https://borisfx.com/documentation/sapphire/ae/stripslidetransition/) | Replay a seeded random order from the last strip backward | Request order changes the first strip to exit |
| [SP297 TVChannelChange](https://borisfx.com/documentation/sapphire/ae/tvchannelchange/) | Switch dead time from black to static over dissolve | The mixed picture disappears under partial static |
| [SP298 WhipLash](https://borisfx.com/documentation/sapphire/ae/whiplash/) | Shift red only with the split enabled | Green and blue centroids also move |
