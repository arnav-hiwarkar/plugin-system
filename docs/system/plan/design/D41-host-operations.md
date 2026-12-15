# D41 · The host operation catalogue

> **Integrator note (Fable, 15 December 2026).** Task HOPS1 (Astra co-lead seat), returned by 08:12 UTC. The host
> operation catalogue: 26 operations and one rule for defaults. Of the 106 no-code cases it finds 50 fully determined,
> 28 needing one explicit choice and 28 that must move up a rung. Reviewed in [R41](R41-host-operations-review.md): 22
> operations complete, 2 incomplete, 2 ambiguous, and three silent differences left (layer extent, half-resolution
> preview input, colour parameters). [R42](R42-signal-identity-review.md) lists seven conflicts with
> [D42](D42-signal-identity.md). A proposal. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task HOPS1 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d · plugins-home design/three-editor/medium-ed2af48.
Astra lead draft, a proposal, not reviewed; source reading and arithmetic only.

## Rule

A host operation is a pinned pure function on typed values with bounded reads and a priced evaluation.
Its ports say primaries, white, transfer, precision, range and alpha association in and out.
Its definition fixes equations, parameter units, support, edges, extent, preview sampling and clock.
Its write contract covers depth, rounding, range and what the next reader sees.
One `inspect` lists those facts, each pass, conversion, copy and refusal against the actual placement.
Default only what yields the same picture across editors for equal inputs at the same demand.
Write every unresolved interpretation in source. Missing choice is a type error. Missing evidence refuses binding.
No operation can discover a read, expand authority, wait on playback or use the network.

**Decision.** Of 106 candidates, 50 have a fixed interpretation, 28 require one word and 28 leave this set.
This counts expressibility of the basic slice only. No editor is qualified. No timing or implementation claim.
Dates, IDs, versions, bit formats, pins and locators are identifiers. Cardinalities and passes are counts.
Constants, settings, test inputs, equations, ratios and computed results are arithmetic. No timing estimates.

## Native evidence

EC = EffectCraft, FC = FilmCraft, PC = PhotoCraft. CPU examples only. Each cell inherits its column's
boundary unless it names a local transform. P means premultiplied, S straight. Scalar helpers take no alpha.
These are candidates for reuse behind tests. Equal names confer no equivalence.

| Boundary | Evidence |
|---|---|
| EC | Layer P RGBA f32 in project working values. Default unmanaged Bpc8, linearization off. Blend-only linearization leaves effects encoded. CPU quantizes after effects where applicable. plugins-effectcraft/crates/effects/src/plugin.rs:15, plugins-effectcraft/crates/project/src/settings.rs:206, plugins-effectcraft/crates/project/src/settings.rs:257, plugins-effectcraft/crates/render/src/pipeline.rs:900, plugins-effectcraft/crates/render/src/pipeline.rs:961 |
| FC | Sequence P linear f32, Rec.709 or HDR working primaries, HDR reference white 203 cd/m². RGB mapper skips alpha ≤ 1e−6, otherwise divides then reassociates. enc/dec apply sRGB with bounded decode input. plugins-filmcraft/crates/render/src/image.rs:1, plugins-filmcraft/crates/color/src/lib.rs:5, plugins-filmcraft/crates/render/src/image.rs:196, plugins-filmcraft/crates/color/src/spaces.rs:323, plugins-filmcraft/crates/color/src/transform.rs:3, plugins-filmcraft/crates/render/src/effects.rs:77 |
| PC | RGB examples in stored document values, S alpha last where present. Profile may be absent. Integer surface writer clamps and rounds half up at 255 or 65535, F32 copies words. plugins-photocraft/crates/plugins/src/apply.rs:12, plugins-photocraft/crates/doc/src/lib.rs:1057, plugins-photocraft/crates/raster/src/lib.rs:490 |

| Family | EC | FC | PC |
|---|---|---|---|
| Gaussian | P, three boxes per active axis above σ=.05, repeat or bounded loss. Separate unbounded variant. plugins-effectcraft/crates/raster/src/blur.rs:187 | Linear P, three boxes above .3, size cap, repeat flag. plugins-filmcraft/crates/render/src/effects.rs:838 | S→P→S with alpha, repeated edge, variance correction below 1 then sampled kernel or boxes. plugins-photocraft/crates/algo/src/blur.rs:34, plugins-photocraft/crates/algo/src/blur.rs:73, plugins-photocraft/crates/algo/src/blur.rs:154, plugins-photocraft/crates/algo/src/separable.rs:24, plugins-photocraft/crates/algo/src/blur.rs:314 |
| Threshold | Unassociate (black for a≤1e−6), compare working Y709 ≥ t/255, optional alpha threshold instead, blend back and reassociate. plugins-effectcraft/crates/effects/src/stylize2.rs:550, plugins-effectcraft/crates/effects/src/util.rs:290, plugins-effectcraft/crates/color/src/lib.rs:84 | Extract hard window uses strict interior on sRGB-encoded nonnegative straight linear Y709, retains alpha. plugins-filmcraft/crates/render/src/gpufx.rs:851 | RGB scalar decision uses .30/.59/.11 on stored S, rounded byte threshold even on float, distinct U8 and U16 ties. Lab uses L. plugins-photocraft/crates/compose/src/adjust/channels.rs:45 |
| Levels | Master on S working RGB then channel controls including separate alpha, clipping switches, returns P. plugins-effectcraft/crates/effects/src/color_fx.rs:309 | S sRGB normalized, clipped then power and output mapping, decode, alpha retained. plugins-filmcraft/crates/render/src/gpufx.rs:847 | S channel helpers, quantized intermediate levels versus signed float power outside unit range. Alpha outside scalar. plugins-photocraft/crates/compose/src/adjust/tone.rs:435, plugins-photocraft/crates/compose/src/adjust/tone.rs:487 |
| Curves | Natural master then channels on S, independent alpha, back to P. plugins-effectcraft/crates/effects/src/color2.rs:20, plugins-effectcraft/crates/effects/src/color2.rs:194 | S grading signal, HDR continues above white at unit slope, alpha retained. plugins-filmcraft/crates/render/src/effects.rs:1267, plugins-filmcraft/crates/render/src/effects.rs:1429 | Stored RGB channel then master LUT, F32 RGB extrapolation path, pencil map has constant ends, RGB only. plugins-photocraft/crates/compose/src/adjust/tone.rs:14, plugins-photocraft/crates/compose/src/adjust/tone.rs:30, plugins-photocraft/crates/compose/src/adjust/tone.rs:494 |
| Blend | Normal P over, other modes can clamp S before union coverage in supplied blend space. plugins-effectcraft/crates/color/src/blend.rs:376, plugins-effectcraft/crates/color/src/blend.rs:412 | Linear P normal, Multiply on sRGB S then decode into linear composite. plugins-filmcraft/crates/render/src/blend.rs:92, plugins-filmcraft/crates/render/src/blend.rs:282 | S over, optional Lab normal mix. Separate bounded and float Add helpers. plugins-photocraft/crates/compose/src/psblend.rs:214, plugins-photocraft/crates/color/src/blend.rs:243 |
| Transform and resample | Working P bilinear half-centres, clear or clamp samplers. plugins-effectcraft/crates/raster/src/warp.rs:286, plugins-effectcraft/crates/raster/src/lib.rs:119, plugins-effectcraft/crates/raster/src/lib.rs:141 | Inverse affine at half-centres, linear P bilinear, clear taps. plugins-filmcraft/crates/render/src/image.rs:126, plugins-filmcraft/crates/render/src/image.rs:67 | Document S, associated sampling, ordinary bilinear direct, crop reductions area-average. Resize associates rows then divides. plugins-photocraft/crates/algo/src/transform.rs:5, plugins-photocraft/crates/algo/src/transform.rs:200, plugins-photocraft/crates/algo/src/resample.rs:822, plugins-photocraft/crates/algo/src/resample.rs:857 |
| Matte | Luma key on S working 601, thin/feather then multiply P RGBA in normal view. plugins-effectcraft/crates/effects/src/keying.rs:137, plugins-effectcraft/crates/effects/src/keying.rs:54, plugins-effectcraft/crates/effects/src/keying.rs:24 | Key ramps encoded straight Y709. Track matte instead encodes luma of sampled P or uses alpha, scales all RGBA. plugins-filmcraft/crates/render/src/effects.rs:358, plugins-filmcraft/crates/render/src/vfx/color.rs:272 | Shape stroke merge composites S then multiplies only alpha by scalar mask. plugins-photocraft/crates/compose/src/composite.rs:663 |
| Conversion | RGB-only decode, optional XYZ-derived matrix, encode. Caller owns association. plugins-effectcraft/crates/color/src/space.rs:327, plugins-effectcraft/crates/color/src/space.rs:355 | RGB input table then working transform, potentially tone and gamut mapping. No alpha argument. plugins-filmcraft/crates/color/src/transform.rs:8, plugins-filmcraft/crates/color/src/transform.rs:367 | Colour object transform on colour channels alone clamps target values. No alpha mapping. plugins-photocraft/crates/color/src/convert.rs:20 |
| Noise | Time in ms XOR seed, add scaled by alpha in P working space, clip or wrap. plugins-effectcraft/crates/effects/src/misc.rs:566 | Frame seed, scaled cells, S sRGB noise then bounded decode even with clip off, returns P. plugins-filmcraft/crates/render/src/vfx/color.rs:346, plugins-filmcraft/crates/render/src/effects.rs:81 | Absolute coordinates and seed, uniform or Gaussian on stored S, skip clear, preserve alpha. plugins-photocraft/crates/algo/src/noise.rs:24 |
| Convolution | Unsharp uses repeated Gaussian on P, tests 255× absolute channel delta, floors RGB at zero, keeps alpha. plugins-effectcraft/crates/effects/src/misc.rs:140 | Linear P box unsharp, threshold multiplied by alpha, keeps alpha. plugins-filmcraft/crates/render/src/effects.rs:873 | Native 5×5 on selected stored channels, optional alpha weighting with absolute support, selectable edge, selected alpha clamped. plugins-photocraft/crates/algo/src/convolution.rs:111, plugins-photocraft/crates/algo/src/convolution.rs:141, plugins-photocraft/crates/algo/src/convolution.rs:174 |

## Catalogue and common arithmetic

The picture profile owns these 26 operations. Keep declaration of assets and shortcuts outside the pixel API.
One implementation per definition suffices. Reuse blur for unsharp and multiscale work, grade for channel
selection and monochrome, mix for masks and cuts. No open kernel, opaque model runner or arbitrary expression
inside a pixel. This is a small constructive cover of the retained rows, without a minimality proof.

- I = linear Rec.709 primaries, D65, unit diffuse white, finite signed RGBA32F P, alpha a in [0,1].
  Write (p,a), c=p/a for positive a, black at zero. Refuse nonblack hidden colour on import to this profile.
  S formulas preserve a and return (a·result,a). Y(c)=(.2126,.7152,.0722)·c. M = scalar F32 [0,1],
  independent of coverage. A constant fraction may broadcast to M. sat clamps to [0,1].
- All rows are identical by construction on these types, with zero internal format conversions.
  Inputs share a grid unless explicitly mapped. Point rows have zero reach. Same extent throughout,
  zero outside the full source unless a warp word says otherwise. Padding is an explicit larger demand.
  Preview uses actual per-axis raster/full scale s, centre x=(index+.5)/s in absolute full pixels (px).
  Evaluate maps there and sample at mapped position times s minus .5 by bilinear P, x then y.
  Scale σ per axis. No change to colours, threshold, grain pitch in full px, tap counts or seed.
  A scaled grid need not equal a downsampled final. No proxy substitution.
- Current before placement only, or explicit aligned From/To and named peers. Cut u is the clamped ratio
  (current−start)/(end−start) on a declared positive editor interval in rational ticks. Animated parameters
  bind their exact clock and sample. A still needs constants. No new frame read from a parameter.
- Dimensions, support and all coefficients must be bounded at declaration. Reject invalid domains, singular
  maps, nonfinite intermediates or out-of-contract outputs. In formulas, use listed order, row-major taps,
  RGB order, left folds, binary32 nearest even per primitive, no contraction, preserve subnormals, +0 on store.
  Elementary functions correctly rounded. Integer hashing wraps explicitly. Pin evaluation trees before offer.
- Pass column counts logical output sweeps per invocation, including intermediates, before fusion. Case column
  counts distinct basic IDs using that row, once even with repetition. No partial credit for rejected graphs.
  All gains, weights, slopes and fractions are dimensionless. RGB, Y, distances in colour and offsets to colour
  use linear white units. Angles are absent. Each argument after the typed ports is a saved parameter.

| Operation | Ports | Definition and parameters | Passes | Cases |
|---|---|---|---:|---:|
| grade | I→I | S result Ac+b, 3×3 gain matrix and RGB offset. | 1 | 23 |
| levels | I→I | S per channel o+(w−o)·sat((c−l)/(h−l))^(1/g), input l<h, output o,w, gamma g>0. | 1 | 1 |
| curve | I→I | S per channel join ≥2 strictly x-ordered (input,output) knots linearly, extend first and last slopes. | 1 | 19 |
| cube | I→I | S trilinear RGB table on [0,1]³, N≥2 samples per axis, interpolate R then G then B at c(N−1). Require Clamp or Extend (nearest end cell, unrestricted fraction). Table digest includes both spaces, here I straight RGB. | 1 | 4 |
| roll | I→I | S result c/(1+max(0,Y(c))/k), knee k>0. | 1 | 3 |
| bright | I→I | If a>0 and Y(c)≥t return input, else clear. Threshold t may exceed white. | 1 | 12 |
| band | I→M | At positive alpha use sat((r+f−d)/f), distance d to picked RGB (Euclidean) or absolute Y difference to a scalar, radius r≥0 and feather f>0. Clear yields 0. | 1 | 13 |
| spill | I→I | S reduce green by q·max(0,G−max(R,B)), q in [0,1]. | 1 | 1 |
| gate | I,M→I | Multiply all four P components by M. | 1 | 5 |
| over | I,I→I | Front A over B gives A+(1−aA)B on all four components. | 1 | 2 |
| mix | I,I,M→I | Convex combination (1−M)A+MB on all four components. Also M,M,M→M by the same rule. | 1 | 28 |
| sum | I,I→I | Add P RGB componentwise, take max coverage. For disjoint channel projections or signed residual reconstruction. | 1 | 2 |
| mod | I,I→I | S base times second P RGB, retain base alpha. Transparent dirt transmits zero. | 1 | 1 |
| light | I,I→I | Base A and spread B, gain g≥0. Inside gives (pA+aA·g·pB,aA). Halo gives (pA+g·pB,aA+(1−aA)aB) for g>0. Zero gain returns A. | 1 | 15 |
| blur | I→I | Separable P horizontal then vertical. Each axis σ≥0 px scaled to z=sσ. At z=0 identity, else normalize exp(−i²/(2z²)) over integer ±ceil(3z), including out-of-bounds taps in denominator. | 2 | 16 |
| soft | I→I | S bilateral on same rectangular support as blur, σ>0 px. Weight each tap by its alpha times exp(−.5(Σ(i/z)²+‖ci−c‖²/h²)), h>0 colour width. Divide weighted S sum by weight sum, keep centre alpha, clear centre stays clear. | 1 | 10 |
| detail | I,I,I→I | S source plus g(cFine−cCoarse), signed gain g, keep source alpha. Fine may be source. Supply blurs separately. | 1 | 4 |
| edge | I→M | Compute Y on P RGB. Right minus left and down minus up at one grid step give dx,dy. Return sat(sqrt(dx²+dy²)/h), contrast h>0. | 1 | 6 |
| line | I→I | Average n≥2 P samples at x+(j/(n−1)−.5)v, j=0…n−1, end-to-end vector v px. | 1 | 1 |
| ray | I→I | Average n≥2 P samples at x+(o−x)qj/(n−1), j=0…n−1, centre o px, fraction q in [0,1]. | 1 | 3 |
| warp | I or I,M,M→I | Sample at W(x)+((2Mx−1)dx,(2My−1)dy), absent offsets zero, amplitudes in px. Require Clear or Hold (clamp each tap to source extent) where outside is possible. W below. | 1 | 11 |
| ramp | →M | sat(.5+(dot(x−o,v)−b)/w), origin o px, unit direction v, shift b px and width w>0 px. | 1 | 5 |
| paint | M→I | Interpolate two constant P RGBA endpoints as mix. Clear endpoint has zero RGB. | 1 | 4 |
| field | →M | Bilinearly interpolate H at four surrounding lattice corners of (x−o)/d. Origin o px, pitch d>0 px and explicit seed. | 1 | 3 |
| grain | I→I | S add the same (2H−1)·A(Y(c)) to RGB, H at floor(x/d), d>0 px, seed, amplitude A by curve rule in white units. | 1 | 7 |
| steps | I→I | S per channel min(n−1,floor(sat(c)·(n−1)+H))/(n−1), n≥2 output levels, H shared at floor(x) with explicit seed. Clipping is intrinsic. | 1 | 1 |

All linear interpolations use (1−t)A+tB. Clamp only computed coverage and mask roundoff to [0,1].
At any zero output alpha canonicalize P RGB to black. For soft, a zero accumulated weight on a positive
centre is a numeric failure. At σ=0 blur still lists both logical stages even if the scheduler elides them.

W is an inverse homography (divide first two homogeneous coordinates by third) followed optionally by
o+(x−o)(1+k‖x−o‖²), o in px, k in px⁻², or its inverse on a declared strictly increasing radial interval.
For inverse take the unique radius solving r+kr³=distance, rounded once, centre fixed. Prove domains,
bound mapped rectangles including maximum offsets and bilinear neighbours, or refuse. No data-dependent fetch
outside those rectangles. Use the union of bounds across fixed branches. For line and ray include every tap.
A title explicitly on transparent padding fixes Clear. In all other warp rows bind the named edge once.

H(i,j,seed) uses signed lattice indices reduced mod 2³² and a u32 seed. Form u32
v = seed XOR (i·0x9e3779b1) XOR (j·0x85ebca77). In order, XOR v with v shifted right 16,
multiply by 0x7feb352d, XOR with itself shifted right 15, multiply by 0x846ca68b, XOR with itself
shifted right 16. Return (v >> 8)/16777216. Logical shifts. Static seed unless a declared clock supplies
a saved seed sequence. No native frame rounding. Screen retention is mix(1,0,band), then gate.
A mask need never be interpreted as display grey. An RGB sample picker returns straight I colour or refuses.

### Admission and return

For each input edge, identity costs 0 conversions. Otherwise show one full format sweep to unassociate if
needed, decode, transform primaries and white, associate, with the exact transform digest and operation order.
Similarly charge one return sweep in reverse order if needed. This assumes one fused converter each way.
List separate sweeps if split. All write-backs here require identical canonical I words after the next
stack read, across the offered output domain. Refuse a lossy or unknown transform, hidden-colour loss,
integer sink or an unproved round trip. A private conversion can check re-read in its return sweep if it
models actual storage exactly. A separate comparison costs another sweep. Never test by publishing first.
An explicit bounded edition would need its own output type, rounding and fixtures. It is outside this set.

For a tile, charge every expanded input rectangle, intermediate plane, repeated halo, transfer and output.
I uses 16 bytes/pixel, M uses 4. A blur costs (2ceil(3sxσ)+1)+(2ceil(3syσ)+1) taps per interior pixel,
soft costs their product. A bilinear tap reads up to 4 texels. Derive live bytes from overlapping lifetimes.
Report logical and physical sweeps separately, plus tile counts, copies, bytes and deadlines per route.
A fused route must preserve rounding at every logical boundary. No guest pixel copies on the resident host
path. Uploads, readbacks and staging depend on the route. Unknown bounds exclude live use. Admit only within
the consumer's limits, retire work off playback and show an unavailable preview on refusal.
See D14-gpu-memory.md §B and D04-contract.md §§1,3. No unbounded frame exception is assumed.

## Counting the basic cases

Joined D28-ladder.tsv by case_id to the committed cases.tsv ID set. Both sets have 300 members and empty
symmetric difference. Select basic_tier declared or recipe, then read the basic clause of each note.
The following are proposed witnesses, not reconstructions of a vendor look. Supplied values, port bindings,
seeds, clocks, assets and graph order are still author decisions. Count **additional interpretation choices**
after those inputs are fixed. No guessed native profile or implicit track. No credit for the hardest clause.

| Class | Declared | Recipe | Total | Exact outstanding interpretation |
|---|---:|---:|---:|---|
| D + F, fixed | 8 | 42 | 50 | D is metadata only. F fixes the picture by typed operations. |
| G + L + T, one required word | 0 | 10+14+4 | 28 | G Clear/Hold outside, L Inside/Halo coverage, T Clamp/Extend beyond table. One policy shared per graph. |
| X, move up | 0 | 28 | 28 | No complete witness here. Custom Node at minimum for missing pixel math, job or Program for wider duties. |
| Total | 8 | 98 | 106 | 50+28=78 without guest code after resolving choices. |

G and T can change visible RGB, L can change coverage even when RGB matches. No universal best choice
follows from the note. The words force intent where two variants share the same port types. PR062 explicitly
calls for spill on padded transparency, so its recipe spells Halo and Clear from the brief. F uses fixed
linear math even for a look. Where a camera is named in a look preset, require an I→I creative table,
never infer a raw sensor transform from a filename. X includes unavailable prerequisites. Moving up alone
cannot create those offers. No execution or budget qualification follows from this partition.

| Class | IDs | Operations used, deduplicated | Basic witness or missing work |
|---|---|---|---|
| D | AE084 AE085 AE087 PR020 PR074 PC069 PC115 | - | Pinned assets and exposed fields only. No placement, evaluation, thumbnail generation or import. |
| D | PR008 | - | Bind an existing command ID only. Invocation still checks its grant. |
| F | AE001 | band mix gate over | Screen cut, composite and progress mix. |
| F | AE003 | grade band mix gate | Cross-channel look with keyed transition. |
| F | AE002 | soft mix | Local restoration through an already supplied holdout. |
| G | AE006 PR012 | warp | Quad pin or punch-in. |
| G | AE007 | warp mix | Offset clone under a supplied patch mask. |
| G | PR022 | warp mix | Two moving layers at cut progress. |
| G | AE008 PC005 | warp | Radial map in both directions or combined with keystone. |
| F | AE009 PR054 | band mix gate | Straight screen distance with partial retention. No glass solver. |
| L | AE010 | grade mix blur light | Masked background correction and blurred background light on foreground. |
| F | AE012 | band grade mix | Picked colour family drives recolouring. |
| X | AE013 AE014 AE015 PR055 PR056 PC007 PC011 | - | Node for a specified bounded segmentation or depth model. No weights, tensor contract or budget here. |
| X | AE019 | - | Needs mesh, camera, lights and raster coverage. Require a scene profile before a Node. |
| X | AE028 | - | Live vector outline and reveal need a pinned path rasterizer and arc metric before Glow. |
| L | AE029 | bright blur grade mod light | Fixed scales, select each channel by matrix, modulate by supplied dirt and apply light repeatedly. |
| L | AE030 | bright blur light roll | Spread and compress highlights. |
| F | AE032 PR023 PR072 PC008 PC031 PC041 PC042 | grade curve | One fixed matrix and curve preset. PC042 chooses among saved parameter sets by explicit seed index. |
| F | AE033 | levels grade | Point controls and saturation matrix. |
| T | PC004 | cube curve grain | Film response, table and grain. |
| T | AE034 PR036 | cube grain | Stock table and grain. AE034 weights grain by exposure. PR036 composes camera and stock tables with shared policy and sets grain pitch. |
| F | AE035 PR042 PC015 PC117 | band soft mix | Skin range on current image, edge-aware smoothing and mix. No analysis command. |
| X | AE038 AE039 PR046 PR047 | - | Program for global flow or bounded Node with explicit neighbour schedule, flow estimator, occlusion or shutter integration. No implicit retime. |
| F | AE043 | soft mix edge detail blur | Edge-aware smoothing plus selected sharpening. |
| F | PR052 | soft mix | Edge-aware smoothing mixed by supplied region. |
| X | AE044 AE045 AE046 PC001 PC021 PC022 PC109 PC110 | - | Model or component solver outside set. Bound a Node or use a tiled job. No assumed inference pass. |
| G | AE047 | grade warp sum | Keyed exposure, shifted channel projections and recombination at one instant. |
| G | AE048 | field warp blur | Moving seeded field displaces the plate, then fixed zero-border softness. |
| X | AE052 | - | Node for endpoint-constrained bending. A global projective map fails rigidity. |
| X | PR027 PR028 | - | Text layout, coverage and font fallback need a pinned text profile. A pre-rendered title changes the input. |
| L | PR031 | bright blur ray light | Spread, radial flare and light. |
| L | PR032 | bright ray light mix | Radial flare over a cut. |
| F | PR035 | grade curve | Saved enum switches fixed orders on the same read. |
| X | PR037 | - | Two sensor domains require actual source encodings before working conversion and calibrated transforms. |
| L | PR038 PC104 | curve bright grade blur light grain | Red projection, spread, film response and grain. |
| X | PR039 | - | Node for chosen grading space needs a defined invertible pair and range. A linear-only curve misses the choice. |
| F | PR040 | curve | Independent channel curves. |
| F | PC017 | curve grain | Tone and grain. |
| L | PR058 | bright grade line light | Channel projections and crossed directional streaks. |
| F | PR059 | field paint edge mix | Layer seeded octaves by repeated mix, outline and dissolve by cut progress. |
| F | PR062 | ramp paint blur warp light | Padded transparent title fixes Clear and Halo. Sweep drives distortion and illumination. |
| G | PR063 | ramp warp over mix | Wipe with third track at its moving edge. Require that exact additional binding. |
| L | PR064 | ramp mix blur bright light | Fixed variants for soft wipe, blur or flash. |
| F | PR065 | grade ramp mix | Reveal grade over aligned opaque inputs. |
| F | PR067 | band curve mix | Protect a selected colour or Y interval through a film curve. |
| L | PR068 | grade mix bright light | Graded cut with keyed highlight gain. |
| F | PR069 | edge paint mix | Outline on paper and dissolve. |
| F | PC032 | edge paint blur | Soften outlines on paper. |
| L | PR071 PC037 | bright blur light | Threshold, spread and independent strength. |
| F | PR073 | edge detail mix band blur | Edge sharpening with tonal protection. |
| F | PC044 | edge detail mix blur | Masked edge sharpening. |
| F | PC003 | grade curve | Equal RGB rows for monochrome and fixed film curves. |
| F | PC010 PC016 | soft | Current image smoothing with profile parameters. |
| L | PC012 | curve grain light | Mix in a pinned leak plate as light. |
| X | PC014 | - | Bevel requires a distance metric and normal-to-light rule. No implicit global distance transform. |
| L | PC020 | bright ray light curve | Radial rays and look. |
| G | PC027 | warp field ramp mix | Reflected coordinates with waves and waterline. |
| F | PC030 | steps | Seeded dither and quantization. |
| F | PC038 PC113 | roll | Single float picture shoulder only. |
| F | PC040 | grade soft sum | Project neutral Y and residual RGB, filter separately, recombine. |
| F | PC043 | grade curve | White balance matrix and tone. |
| X | PC045 | - | A guided base needs local fit statistics and a second coefficient window. Bilateral is a different filter. |
| T | PC046 | cube curve | Pinned look table and curves. |
| F | PC108 | blur detail | Difference of scales added to source. |
| F | PC111 | band mix gate spill | Screen removal with green suppression. |
| F | PC123 | band grade mix | Picked band drives a target-shade matrix. |

Sensitivity to scope matters. R28-ladder-review.md §1 Table B correctly objects to AE085 as a placement
and AE002 as tracking. Counting those verbs moves both to Reducer, yielding 48/28/30 on that change alone.
PR063 requires a real third-track port even for the slice. AE047 does not move the source clock.
PC108 claims a difference-of-blurs band, never exact isolation of every other frequency.
PC042 selects a preset by a saved seed modulo a positive preset count. No ambient randomness.
These limits belong beside D28-authoring-ladder.md §§1–2 and the basic notes, not in a delivery tally.

## Glow, rewritten

Proposed author syntax. The function builds a closed recipe at packaging. Only data runs in the editor.
Here Linear709 is I with strict float return, current before placement and unchanged extent. The author
chooses Halo so spreading into clear pixels has coverage. A halo cannot enlarge this placement.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Glow {
    #[param(default = 24.0, range = 0.0..=200.0)]
    sigma: Px,
}

fn glow(source: Image<Linear709>, p: &Glow) -> Result<Image<Linear709>> {
    let bright = source.bright(0.8);
    Ok(source.light(bright.blur(p.sigma), 1.0, Halo))
}

craft_plugin::plugin! {
    effect "glow" => glow;
}
```

Count 13 nonblank lines, 4 authored after scaffolding. One visible parameter. Use a tagged float sample
for the first save. One `craft-ext inspect` with the target placements should expose the following together.
This is proposed output under the stated inputs, before any downstream display or blend.

```text
Glow   Current / BeforePlacement   same extent   no extra grants   exact next-read RGBA32F
Linear709 D65 white=1 linear P   clear outside   RGB signed finite   alpha [0,1]
bright  straight Y=.2126R+.7152G+.0722B >= .8 white   retain P or clear               1 pass
blur    normalized sampled Gaussian P, x then y, fixed denominator, zero edge         2 passes
        sigma 24 full px [0,200]   full reach 72 max 600   half sigma 12 reach 36 max 300
light   Halo gain 1   sum P RGB   alpha a+(1-a)b   no clipping or extent growth       1 pass
route   resident CPU reference   3 operations   4 sweeps   0 guest transfers   0 staging copies
```

| Placement | What the same listing must add | Format passes and outcome |
|---|---|---|
| EC default | Bpc8 unmanaged. Unknown transfer, primaries and white. Select a managed float composition. | Refuse before work, 0. Never assume sRGB. |
| EC matching linear Bpc32 | P, exact white and primaries. | Direct 0, total 4. |
| EC tagged encoded float P | Divide, decode, associate on entry. Divide, encode, associate on return. | Candidate 2, total 6 only with proof. Otherwise refuse. |
| FC Rec.709 linear float P | Equal white and grid at clip slot before Motion. | Direct 0, total 4. |
| FC HDR linear BT.2020 P | Require known white scaling and matrix both ways, no display mapping. | Candidate 2, total 6 only with proof. Otherwise refuse. |
| PC linear matching F32 S | Multiply by a, divide where positive on return, clear at zero. | Convert 2, total 6 for proven domains such as opaque input and opaque output. Refuse unproved fractional round trips. |
| PC tagged sRGB U8 S | Decode and associate, divide and encode then quantize would lose precision. | Refuse before work, 0. Proposed conversion alone would cost 2. |
| PC untagged or non-RGB | Missing source meaning or unsupported mode. | Refuse before work, 0. |

Half preview thresholds the supplied reduced image. Averaging a white and a black sample gives .5,
below .8, even though white alone passes. Show the scale and reduced-input badge. No claim of final equality.
At σ=0 an opaque white pixel yields RGB 2 with alpha 1. U8 would store white. Coverage .5 becomes 128/255.
Show the reason and offer a separate float workflow, never change the document under the user.
See PORT1-portability.md “Six traces”, R38-simple-base-review.md §6 and AU1-author-walk.md §1.3.

**Recount.** Keep AU1-author-walk.md §5's stage granularity and R09a-first-plugin-recount.md “Stage comparison”.
Setup 3 (package, ID, entry), edit/preview 7 (parameters, units, profile, host graph, Result, purity, dev pin),
tests 2 (golden and tiles), enablement 1, packaging 2 (inspect and version), installed use 1.
Add one edit concept for coverage policy, hence 3+8+2+1+2+1=17 versus 16. Under a finer rubric replace the
single graph concept by threshold metric, sampled kernel and boundary, then add sink fidelity separately.
17−1+3+1=20. The short source still requires learning these concepts. Preset values still count as
decisions. Keep ID setup, independent reference goldens at both scales, Enable and pack outside the save loop.
A failed golden cannot silently bless new output.

## Pin and failure

Follow D35-common-foundation.md §3 with R35-foundation-review.md “Negotiation trace” and “Byte-exact editing paths”.
The picture registry assigns each operation a stable ID and immutable semantic revision with canonical digest
over type, equation tree, constants, rounding, parameter domains, support, preview, write rules and dependencies.
Pin exact graph, policies, table bytes, assets, profile, clock and converter semantics with the package and
placement. Record separately the qualified host route, current cost proof and conformance suite revision.
A faster implementation may serve the old digest only with the old bit contract and fresh admission.
A changed coefficient, edge, output domain or order that changes words requires a new digest.
Offer explicit preview and undoable migration. Never upgrade a saved graph on open.

Validate syntax floor first. Solve the complete required graph and all reachable parameter branches jointly
against current offers before binding. On reopen recheck the saved binding, on changes invalidate dependents.
Missing operation, incompatible route or missing proof means preserve opaque bytes and placement, identify
the missing ID and revision, disable fresh render and block dependent delivery. Allow only clearly stale preview
where permitted. No identity substitution or auto-download. A missing producer cannot yield a valid receipt.
Use the sealed graph and actual resolved samples, parameters, scale and stage in cache identity. Recheck grants
and consumer eligibility at lookup, insertion, device submission and final handoff. See D04-contract.md §1.

## Proposed conformance fixtures

Compare canonical words at operation output and next read. Use independent reference arithmetic for goldens.
Each row names a cheap wrong implementation. These are designs, with no test results.

| ID | Input and required observation | Reject |
|---|---|---|
| A | P grey (.25,.25,.25,.25) at .8 passes unchanged. Opaque linear .7 fails. At exact measured Y equality pass. | Threshold P, encode before test or use strict greater. |
| B | Single opaque white pixel on clear, σ=1. Centre alpha ≈1/(Σ from −3 to 3 exp(−i²/2))²≈.159241. Compare also at picture corner and tile seam. | Three boxes, repeated border, missing halo or local normalization. |
| C | Opaque white impulse in opaque black, σ=1. Centre linear RGB ≈.159241, alpha 1 away from boundary. | Blur encoded values then decode. |
| D | Clear base, P spread (.25,0,0,.5), gain 1. Halo returns spread, Inside clear. Base alpha .5 gives Halo .75. | Add RGB with zero coverage or use max alpha. |
| E | σ=24 at half grid has support 36. A reduced .5 grey fails .8. Compare tile splits at negative origins. | Scale twice, threshold before reduction or use tile edge. |
| F | Opaque white at σ=0, PC U8 and unmanaged EC both refuse. Matching float returns RGB 2. Test half coverage separately. | Clamp, guess transfer or check only guest output. |
| G | PC straight (.5,0,0,.5) enters as (.25,0,0,.5). Verify exact return on this dyadic vector. Hidden red at zero refuses. | Double association, divide by zero or drop hidden colour silently. |
| H | Identity cube at red 2 gives 1 Clamp and 2 Extend. Warp one pixel beyond solid red gives clear or red by word. Missing words fail typing. | Native table clamp or inherited sampler. |
| I | Static seed 0 at lattice (0,0) gives H=0. Compare whole versus split and held frames, then change seed. Refuse absent third track. | Per-tile or frame RNG, implicit self read. |
| J | Reopen saved blur with only changed weights offered. Preserve bytes, block delivery. Repeat with old digest but insufficient halo budget. | Latest-version alias, skipped effect or playback wait. |

## Amendment text for review

**D04-contract.md r3, Declare and Admit, following D39-astra-r3-position.md “Request model and evidence”**

> A closed recipe supplies the declaration before any input resolution. Bind every operation and converter by
> exact semantic digest and prove the next-reader contract. Admit actual support, sweeps, copies, live storage
> and deadline against the consumer. An unresolved policy fails validation. A missing producer or unproved
> return fails the request. Preserve the same checks and publication duties on every execution route.

**D28-authoring-ladder.md §§1–2, replace the no-guest headline and qualify Recipe**

> Only a closed graph of qualified host operations counts as a no-code recipe. Count custom Nodes at their
> own tier. Of 106 basic candidates, D41 proposes 50 fixed, 28 requiring one explicit interpretation and
> 28 outside this catalogue. These counts apply to the named basic slices only. Grade companion edits,
> analysis and placement by the highest required entry. A refused binding earns no delivery credit.

**D38-simple-base.md §§4,6, replace Glow and its cost claim with the D41 listing above and this paragraph**

> Start with the tagged linear float sample. Sigma is in full pixels. Bright compares straight linear Y
> to diffuse white. Blur uses clear borders within fixed bounds. Write Inside or Halo to choose coverage.
> Inspect shows three operations, four logical sweeps and every placement conversion or refusal.
> Count seventeen concepts under the author walk rubric. Keep setup, tests and consent visible separately.

**Independent review request.** Rejoin both ID sets and rebuild the incidence counts without using my totals.
Try to express a rejected row exactly with fewer primitives, and invalidate a retained row using the original
basic clause, especially AE008 inverse bounds, PR062 padding, PR063 binding and PC108 frequency leakage.
Find a fractional straight-alpha round trip or fused evaluation that passes the proposed evidence but changes
one next-read word. Price worst-case halo overlap on the D14 route. Try a saved graph with one unoffered
inactive branch and a stale cached receipt. Report the first differing word, missing read or uncharged sweep.
Apply QUALITY.md “Keep the first plugin small” before adding another public knob.
