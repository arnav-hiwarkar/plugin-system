# Compute

12 December 2026 · API 4 design · [System spine](00-spine.md) §§4–5

This specification describes a proposed kit. No API 4 implementation or app performance result exists yet.
Limits are initial qualification targets. Measurements refer to the [engine study](research/engine-perf.md)
on one Linux i5-8350U with Wasmtime 51.0.0, release builds and one pinned core unless stated otherwise.
Ratios divide elapsed time by native elapsed time. Smaller is better.

## 1. Compute in one page

Choose a path **per pass**. First ask where the input already lives and who needs the result next.

| Path | Use it for | What crosses the boundary |
|---|---|---|
| Graph | The operation exists in §4 or §9. Start here for a glow, warp, key, grade or flow field. | A plan. The host runs its own CPU or GPU implementation. |
| Shader | Custom parallel work near textures, including particles and feedback. | A reference to packaged WGSL plus bindings. The host records the pass on its wgpu device. |
| Kernel | Custom CPU logic, irregular access, geometry, DSP or exact portable arithmetic. | One Wasm call over a tile, band, frame, range or block with lent buffers. |
| Native | A required library cannot target Wasm or a measured kernel misses its budget. | The same kernel contract in a qualified desktop helper with shared memory and a separate grant. |

For a lens repair effect, run a graph reduction over a small tracking mask. Fit the centres in a Wasm kernel.
A licensed calibration library in a native pass turns those centres into a table of lens coefficients.
A shader reads the table and warps the original texture. A graph composite restores the untouched area.
Only the reduction and coefficients need cross the device boundary. A profile that requires the library
is unavailable without it. A portable version must be chosen explicitly if it changes the picture.

**Where the time went.** In [§§2.1–2.5 of the study](research/engine-perf.md#2-measurements),
a 1080p SIMD glow took 28.41 ms in fast Wasm and 29.40 ms native. The same pixel count in 32 cache-sized
tiles took 12.3–13.1 ms and 12.4 ms respectively. These are kernel timings with resident data.
The measured fast SIMD range was 0.96–1.14×. A bare call cost about 30 ns. A new store, instance and first
small call took 7.8 µs. Copying a 4K float frame in and out took 18.7 + 19.2 ms, more than a 27.8 ms gain pass.
A 64-frame stereo biquad took 669 ns guarded, 572 ns fast and 523 ns native. No GPU or helper ratio was measured.
The release criteria in §14 include transport, cold starts and failure handling as separate measurements.

Only `craft-ext build` calls `craft_descriptor`, once on the author's machine in the engine with no host calls
served. Without that export it reads `[[entry]]` rows from `Craft.toml`. The packer writes the static contract to
`plugin.json`. Hosts read that manifest. Install, inspection, binding and document open run no package code.
At the next evaluation only entries already on can run.

A Processor has at most two runtime phases. `plan` resolves the work. Only custom CPU code needs `run`.
Neither can issue a host call. A graph node requesting a service is data the host resolves after validation.
The only session part of a Processor, `interact@1`, can edit a parameter through the ordinary draft machinery.
It never sees a live tile.

- [Engine](engine.md) owns the ABI, lanes, loans, instance reuse and interruption. Use its binary
  `craft_call` and deny `craft.host_call` throughout compute. Do not implement the study's alternative ABI.
- [Kinds](kinds.md) owns ports, slot requirements and fallback. [Adapter](adapter.md) §5 owns the app call order.
- `craft-plugin-wire` owns the schemas. `craft-plugin` exposes typed builders. `craft-plugin-compute`
  owns validation, scheduling within a request, host kernels, shaders and services.
- The app owns the document graph, media interpretations, clocks, frame priority and output sinks.
  A plugin gets neither the app's device nor a callable reference to another plugin.

## 2. Images at the boundary

### Planes and colour

Every image has a grid and one or more named planes. A plane has a role, layout revision, channel order,
sample type, association, colour tag, valid rectangle and byte stride. A device view additionally has
format, subresource range, usage, owner and device generation. A CPU slice cannot describe a GPU allocation.

| Role | Layout at the Processor | Rule |
|---|---|---|
| Main colour, foreground, backdrop | `rgba32f`, 16 bytes per texel, RGBA, linear premultiplied | Finite signed RGB. Preserve negatives and values over 1. Alpha is coverage in [0,1]. |
| Internal colour | `rgba32float` or explicit `rgba16float` | Arithmetic in f32. A half store rounds once. Refuse overflow and an insufficient precision profile. |
| Matte, selection, opacity | `coverage32f` or negotiated `coverage8` | One linear channel in [0,1]. Decode bytes as n/255. |
| Depth | `r32float` plus validity mask | Name units, positive axis, projection and near/far. Missing depth has a clear validity bit. |
| Motion | `rg32float` plus confidence | Destination minus source in named grid pixels over two exact times. State direction explicitly. |
| Normal, height, roughness | `rgba32float`, `rg32float` or `r32float` by role | Data. Preserve handedness, tangent basis and range. |
| Labels and object IDs | `r32uint`, paired with separate coverage when ranked | Nearest only. Retain manifest identity and all bits, including float encodings of IDs. |
| Document channels | Explicit `cmyka32f`, `laba32f` or ordered f32 planes with channel descriptors | Opt-in document profile. Keep ink polarity, white, units and straight alpha. |

For main colour, a straight value `(r,g,b,a)` enters as `(ar,ag,ab,a)`.
Unassociate by division for positive alpha. At zero use black. A valid colour output at zero alpha has zero RGB.
A `Straight` kernel gets explicit unassociation and reassociation steps. An app preserving hidden straight colours
retains its original separately for untouched pixels.
A glow spreads energy beyond the opaque source. Give that light coverage before returning it.
Intermediates that carry pure emission or signed filter sums use a data role until composed into valid colour.
Never clamp RGB to alpha in the float path. Validate finite values before conversion and after storage.

A slot supplies working primaries, white point, transfer, range, reference white in cd/m² when absolute,
scene or display interpretation and the transform identity. The default is linear light in those primaries.
An entry can require a particular space, for example linear Rec.2020 D65. The kit converts each colour input
and colour parameter to that space before use and converts the result back. It transforms straight RGB,
then associates. It never applies a transfer to alpha or a `ColourTag::Data` plane.
A `color.transform` declares both sides. Apply its output tag before deciding whether any conversion remains.
Unknown required colour facts fail binding. No guessed Rec.709 profile. Display proofing stays downstream.

The adapter reports the actual app layout. The kit supplies the conversion and can fold it into a producer
or consumer only if the result still passes the same precision tests. Keep the following barriers.

- [EffectCraft](apps/effectcraft.md#4-compute-integration) uses `Rgba32Float` in `crates/gpu/src/context.rs:114`.
  Its `crates/render/src/color.rs:47–108` can keep encoded working pixels, including an unmanaged curve.
  Honour footage interpretation and Preserve RGB first. Decode the selected working curve for the plugin.
  Restore the app encoding before `pipeline.rs:961–965` quantizes each integer-depth effect result.
  At 8 and 16 bpc use the app's 255 and 32,768 intervals and alpha-first rounding. At 32 bpc retain HDR.
- [FilmCraft](apps/filmcraft.md#4-compute-integration) has linear float CPU images in `crates/render/src/image.rs`.
  `colorman.rs:69–93` interprets the source. Float footage skips transfer decoding. HDR white is 203 cd/m²
  in `crates/color/src/transform.rs:3–18`. Keep PQ and HLG encoding out of plugin arithmetic.
  `crates/gpu/src/lib.rs:53–70` accumulates in `Rgba16Float` and resolves to gamma-encoded `Rgba8Unorm`.
  Enter before resolve. A half accumulator cannot recover previously clipped highlights by widening.
- [PhotoCraft](apps/photocraft.md#4-compute-integration) supplies straight document samples and ICC identity.
  Widen U8/U16 using 255/65,535, then convert. Native ink and Lab slots require an explicit matching layout.
  An RGB-only entry cannot silently round-trip a print document. The host applies selection, transparency
  lock, filter mask and mix once at their proper stages. A selection read as data does not transfer that duty.

### Grids, extent and demand

Rectangles are half-open `[x0,x1) × [y0,y1)` in signed coordinates. X increases right, Y down.
The sample at integer `p` has centre `p + 0.5`. The full extent is the output grid at the delivered scale.
Allocation origin locates the first stored texel, even when negative. The valid rectangle excludes padding.
A tile owns an interior write rectangle. An input can have another origin, dimensions, stride and halo.
Check each dimension and all products in widened arithmetic before narrowing. For nonempty CPU planes require
`stride ≥ width × bytes_per_texel` and `stride × height ≤ span_len` with stride a multiple of 16.
An empty intersection schedules no call. A failed nonempty allocation cannot become an empty result.

Keep authored extent, actual delivered size, independent rational X/Y scales and pixel aspect (width/height).
For an axis-aligned logical extent starting at `a`, sample centre `p` maps to
`a + (p + 0.5 − grid_min) / scale`. A crop changes the allocation origin only.
Use the supplied affine or projective map between grids. Account for aspect exactly once in physical distances.
A ten-unit horizontal radius in square display units spans five native samples at aspect 2 and full scale.
Pixel lengths in local units follow the two scales. A delivered-sample radius explicitly stays one sample.
FilmCraft can decode 101×99 to 50×49 while a nested graphic yields 51×50. Use each actual map.

The **region of definition** is where an output can exist. The **region of interest** is what one input
must supply for requested output pixels. Follow the [rendering precedent](research/prior-art.md#openfx).
A fixed-bounds glow may read a halo. An expanding glow also enlarges the definition before downstream cropping.
A saved, re-evaluated slot keeps the requested pixel grid. Bounds may grow only by a declared reach within
the slot's margin. Resolution changes belong to commands, exporters and export-only slots. Only an export-only
`raster.effect` slot may offer `extent@1` for a different output grid. Internal resolution changes stay local.

1. Intersect requested writes with each named definition. Outside the definition the result is transparent
   or the role's declared empty value. A missing input is an error unless explicitly optional.
2. Walk backwards from each required output. Map the outer edges of the rectangle to the source grid.
   Expand by per-side reach, reconstruction support and proven displacement bounds. Round outwards.
3. Split repeat and mirror at the real input boundary. Clamp replicates the nearest edge sample.
   Transparent contributes zero outside. Mirror uses period 2N with repeated end texels. Treat each axis separately.
4. Union the needs of consumers at the same time and stage. Fetch only authorized regions.
   If a transform crosses a pole or displacement is unbounded, require the whole eligible input or refuse.
5. Supply halos across tile boundaries. Crop only writes. A neighbourhood never clamps at a worker boundary.

For example a horizontal radius 3 followed by a vertical radius 2 turns demand `[64,128) × [8,24)`
into `[64,128) × [6,26)` then `[61,131) × [6,26)`. A second pointwise input still needs only the original rectangle.
At any fixed scale and quality, splitting or reordering work must give the same image under §12.
Across scales the same authored features occupy the same logical space. Sampling, anti-aliasing and the
available frequencies can change. A proxy is never evidence of exact final pixels.

### Time and stages

Use a named clock with 705,600,000 ticks/s. Preserve negative time and exact reduced rational offsets
through time mapping.
`TimeContext` carries local, sequence and mapped source times, span, frame duration, shutter interval,
sample ordinal/count, field and a stable seed. The adapter resolves holds, reverse, speed, nesting and VFR.
A local offset and a source timestamp are different requests. Validate interpolation neighbours and clip handles.
At 200% EffectCraft stretch two composition frames advance one layer frame at equal rates.
A same-layer temporal read stops just before this placement at the requested time. A processed peer read
must pass the gate and cycle check. An adjustment can request history only if the host can replay its backdrop.

A `raster.generator` has an authored extent and no implicit image input. A `raster.effect` has its own input.
With `outputs@1` a raster plan may name typed coverage, ids, depth and motion outputs beside `main`.
The slot chooses the stack output. Another placement consumes a named output by reference, with its type,
producer, port and input identity checked before use. A `raster.effect` may return coverage alone.
A `raster.blend` receives placed foreground and a read-only backdrop. The host applies layer opacity once.
A `raster.transition` gets ordered endpoints on the same grid and progress from the exact interval.
A declared empty side is valid. An unavailable handle fails. A pending decode keeps the request pending.
At progress 0.5, a dissolve from opaque red to half-alpha blue gives premultiplied (0.5,0,0.25,0.75).

## 3. The plan

Keep `Plan` and `PlanPass` from archived `plugin-sdk/src/wire.rs`. Replace mutable scratch indices,
`src/aux/out`, untyped `f/u` vectors, floating seconds and the optional host/draw combination.
Each value now has exactly one producer. Edges name a producer and output port. State reads name a prior step.
The author never allocates a target. Retire `Effect::layout`, implicit identity `render` and the string switch in
`Effect::pass` from `plugin-sdk/src/effect.rs`. The [archive audit](research/kit-audit.md#5-compute) explains why.

### Author surface

Use the [kind traits](kinds.md) and [registration decision D2](decisions.md).
Handles are typed indices local to one graph.
The SDK remembers invalid construction and returns it with the plan. The host independently validates all bytes.
A copied handle shares one result. The builder interns repeated reads of the same port at the same time.

```rust
use craft_plugin::prelude::*;
use craft_plugin::raster::*;
#[derive(Params)]
pub struct Settings {
    #[param(default = Length::px(18.0), range = Length::px(0.0)..=Length::px(128.0))]
    radius: Length,
}
pub struct Bloom;
impl Raster for Bloom {
    type Params = Settings;
    type Inputs = Source;
    type Ext = ();
    fn plan(&self, cx: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let src = g.source();
        let bright = g.highlights(src, 0.8);
        let soft = g.blur(bright, cx.params().radius);
        let out = g.add_scaled(src, soft, 1.0);
        g.output(out)
    }
}
fn plugin() -> Plugin {
    Plugin::new().effect("bloom", Bloom)
}
craft_plugin::export!(plugin);
```

The build extracts the entry, parameters, declared input capabilities, shader interfaces, kernel registrations
and stream declarations from `plugin()`. At attach read only the verified manifest. `g.source()` is shorthand
for `g.input(cx.inputs().source, Reach::uniform(0.0))` with further input demand inferred from consumers.
`plan` runs once per distinct request and set of probe answers, never once per output pixel.
`cx.params()` supplies effective typed values. Length objects keep units until lowered for the destination grid.
`cx.quality()` selects declared switches. `cx.time()` requires time dependence.
With `temporal@1`, `g.input_at(offset)` names local time relative to the current input.
`g.port(id, at)` names a declared port.
`g.named_output(id, value)` binds an additional result. `g.output(value)` binds the main result.
A kernel registration names a method with a typed buffer signature. No function pointer crosses the wire.

### Wire form

The following is the logical schema of the binary plan reply. The wire registry assigns stable numeric tags
and generates both codecs. A list is count-prefixed and bounded before allocation. IDs refer to descriptor
tables. No paths, device objects, arbitrary shader source, executable closures or bulk arrays occur in a plan.
Placement data is a typed, versioned blob of at most 16 MiB. Only session entries of the same package may
write it in a transaction. Pass the reference and digest as an immutable plan input. Processor phases can read
the data, for example a denoise profile, through that input.

```text
PlanReply    Complete(Plan) | Probe([Query])
Query        { need, reduce:Reduction }
Reduction    ContentBounds | Statistics | Histogram | Thumbnail | SmallGraph
Plan         { library, inputs:[Need], passes:[PlanPass], outputs:[Output], streams:[Stream] }
Need         { port, stage, at:TimeRef, planes:[Plane], region:Region, edge:Edge2 }
TimeRef      Current | Offset(clock,rational) | At(clock,rational) | Bracket(clock,rational,side)
Region       Demand | Rect(min,max) | Whole
Ref          Input(index) | Result(pass,port) | Previous(stream) | Asset(member) | PlacementData(type,version,digest)
PlanPass     { op:Op, reads:[Read], writes:[Value], args:[Arg], mode:Mode, repeat:u16 }
Op           Host(kernel,revision) | Shader(member,interface) | Kernel(method,variant)
Read         { source:Ref, footprint:Footprint, sampler:Sampler }
Footprint    Local(left,top,right,bottom) | Map(inverse,support,displacement) | Whole
Sampler      { filter, edge_x, edge_y, first_mip, last_mip }
Value        Image(grid,format,role,space,definition) | Buffer(layout,count) | Scalar(type)
Arg          Literal(type,bits) | Param(id) | Value(Ref) | Builtin(field)
Mode         Any | Bands(axis) | Frame | Items(group) | Block
Output       { port, value:Ref, definition }
Stream       { id, schema, clock, origin, step, initial, next:Ref, checkpoint_interval }
```

`variant` is the declared Wasm or native kernel implementation selected by the binding.
Services use `Host` with their own typed registry entries. A shader interface includes its stage and targets.
Intermediate grids are full, input-relative, rationally scaled or explicitly sized. An omitted scale means 1.
Validate each published grid against §2 before scheduling.
A repeat reads the prior iteration's corresponding targets through designated input slots, starting with
the listed sources. Require invariant types and sizes. Alternate separate allocations. Zero repeats are invalid.
The chosen quality is part of the request. Emit only the selected branch. Record the switch values in its fingerprint.

A diagnostic rendering of Bloom at full scale with radius 18 has these values. Defaults expand before hashing.

```text
input 0 = source.before(current, demand, transparent)
pass 0 = highlights@1(input 0, threshold=0.8) -> emission32f
pass 1 = blur@1(pass 0.0, gaussian, radius=[18,18], reach=[18,18,18,18]) -> emission32f
pass 2 = add_light@1(input 0, pass 1.0, strength=1) -> rgba32f
output main = pass 2.0 within source.definition
```

### Content probes

Every `plan` call gets `InputFacts` for each input through `cx.facts(input)`. These give bounds, pixel grid,
format, time range and rate. `PlanReply` holds either a complete plan from `plan.output` or a probe round.
When facts alone cannot determine the footprint, return `plan.probe(&[Query::new(input, reduction)])`.
The closed `Reduction` set covers content bounds, statistics, a histogram, a bounded thumbnail and the result
of a small graph. The host validates needs, computes and caches reductions, then calls the same pure planner
with typed answers available through `cx.answer(input, reduction)`. Allow two probe rounds. A third probe
fails the placement with `ProbeLimit`. Over-request a conservative region if necessary. Charge all rounds together.
Limit each round to eight queries and 64 KiB of results, including thumbnails up to 64² RGBA32F within that cap.
Allow up to eight §4 nodes in a probe graph, no custom code, feedback, nested probes or new authorities.
For example probe alpha bounds on the source before planning an emitter. Cache by upstream content and include
the answer digest in the next request. Pending media stops planning. Zero occupied pixels is a valid answer.

### Admission

1. Reject bad framing, unknown tags, duplicate IDs, stale binding, unsupported profiles and undeclared needs.
   Only descriptor-authorized capabilities enter the plan. Gate every extra layer, asset and scene input.
2. Require producer-before-consumer order, exact layouts, initialized reads, no same-step feedback,
   unique outputs and a writer for every required result and next state. Reject unreachable work.
3. Infer footprints and work for host kernels. Verify declared custom footprints, target definitions,
   required planes, timing, sampler support, quality and placement compatibility. Reject non-finite constants.
4. Resolve transitive dependencies with a stack of occurrence, placement, stage, output and time.
   Detect cycles. Bound distinct requests even when changing time defeats a simple cycle check.
5. Expand repeats and host subpasses for cost. Reserve checked peak live bytes, scratch, transfers,
   checkpoints, validation and output. Reject before fetching pixels or recording a pass on failure.
6. Return a validated driver plan with `needs()`, `covers()`, `varies()`, `backend()` and `fingerprint()`.
   Only that type can reach `execute`. Resolve immutable input identities before probing a result cache.

Use the tighter of the offer, [resource limits](permissions.md#13-resource-limits) and these initial ceilings.
A plan has at most 256 KiB of control including its envelope, 64 inputs, 128 nodes, 512 edges,
16 named outputs and 8 streams.
Keep the archived 128-pass capacity for large host pyramids. Limit custom shader nodes to 16.
Allow 1–64 repeats per node and 1,024 expanded logical steps total before tiling. Bound actual submissions too.
Start with 32 distinct temporal samples within ±10 local seconds per placement, 256 transitive needs,
depth 8 across temporal or peer requests and 268,435,456 requested input texels per evaluation step.
Count extra planes and repeated reads by bytes too. Ordinary ordered stack length uses the app graph budget.
State replay has its own cumulative cap (§7). No limit multiplies a parent deadline.
Time-independent plans receive no changing clock or seed. Plan caching is specified in §10.

## 4. Host kernel library

Move `plugin-host/src/kernels/{mod,pointwise,flow,fuse,gpu,program}.rs` and
`plugin-wgpu/src/shaders/plugin_kernels.wgsl` into `craft-plugin-compute`.
Keep `HostKernel` as the tagged family in the wire registry. Generate SDK methods and host parameter checks
from the same records. Tables and geometry travel through typed buffers. The list below defines library 1.
Availability is a design requirement for an advertised implementation. No row asserts measured parity.

**Cost per requested output** uses P for one bounded point operation per pixel, S(k) for k taps per pixel,
G for a global operation with a barrier and D for work proportional to primitives plus covered samples.
N is the full element count, r the radius, k the side or tap count, L the number of levels, I iterations.
A cost expression is for scheduling. Each implementation also supplies checked upper bounds on bytes,
samples and dispatches. A linear-time global pass can still require the whole image.

**Execution** uses C for CPU and G for GPU. CG requires both. C requires explicit CPU placement.
**Agreement** uses E for exact bytes, T for the float tolerance in §12 and E/T for exact CPU with
tolerance on GPU. Mixed outputs state any exact fields. All typed IDs and counts are exact.
A CPU reference uses fixed evaluation order and portable math. GPU availability includes qualified software.
Every image read takes the edge policy from §2. Defaults are transparent for colour and clamp for data.

### The archived 21

These names come from `plugin-sdk/src/kernels.rs:25–101,200–224`. Retain their useful bounds.
Values here describe the new revision. API 3 packages do not load.

| Kernel | Inputs and arguments → result | Cost | Runs | Agreement |
|---|---|---|---|---|
| `blur` | image, Box or Gaussian, independent radii 0–512 → separable blur | S(2rx+2ry+2) rounded up per axis | CG | E/T |
| `resample` | image, grid, scale per axis 1/64–64, nearest, bilinear, bicubic, area or Lanczos3 → filtered image | S(kx+ky) separable | CG | E/T |
| `blend` | base, top, mode, amount [0,1] → weighted mix with blend result | P | CG | E/T |
| `curves` | image, 2–4,096 RGBA knots, domain → straight-channel linear lookup and reassociation | P | CG | E/T |
| `convolve` | image, odd separable X/Y taps ≤1,025 each or odd square ≤31, anchor centre → weighted sum | S(kx+ky) or S(k²) | CG | E/T |
| `warp` | source, signed XY map, per-axis amount and maximum shift ≤4,096 px, filter → displaced image | S(filter taps) | CG | E/T |
| `matrix` | image, four f32 rows of four coefficients → channel product, row major | P | CG | E/T |
| `to_linear` | sRGB image → linear RGB with mirrored negatives | P | CG | E/T |
| `to_srgb` | linear image → encoded RGB with mirrored negatives | P | CG | E/T |
| `transfer` | image, destination curve, mirrored or linear negatives → retagged image | P | CG | E/T |
| `brightness_curve` | image, max channel or working luma, table and positive range → scaled light | P | CG | E/T |
| `dither` | image, seed, global origin, output interval → seeded noise of at most one code step | P | CG | E/T |
| `light_alpha` | RGBA energy → coverage raised to clamped peak RGB, keep RGB | P | CG | E/T |
| `dilate` | plane, rectangular radii 0–512 → local maximum | S(2rx+2ry+2) | CG | E |
| `erode` | plane, rectangular radii 0–512 → local minimum | S(2rx+2ry+2) | CG | E |
| `directional_blur` | image, angle in radians, length 0–1,024 px → centred line integral | S(ceil(length)+1) bilinear | CG | E/T |
| `bilateral` | image, radius 0–32, positive range tolerance → spatial and range weighted mean | S((2r+1)²) | CG | E/T |
| `noise` | scale, 1–12 octaves, seed, global origin → interpolated value noise | P × octaves | CG | E/T |
| `hsl_range` | hue arc, saturation and lightness intervals, softness → coverage times alpha | P | CG | E/T |
| `splat` | ≤65,536 ordered dabs with centre, radius ≤256, colour, hardness and opacity → composited image | D, ≤2²¹ dab/tile pairs | CG | E/T |
| `flow` | two frames, 1–8 levels, radius 1–8, 1–8 refinements → forward XY and confidence | G, sum over levels of Nₗ I (2r+1)² | CG | E/T |

Gaussian uses σ = radius/3. Box includes fractional edge weights `clamp(r+1−abs(i),0,1)`.
Normalize each axis over ±ceil(r) before edge extension. Radius zero is identity.
Use the existing tap builder with pinned exponential approximation. Any running sum resets on canonical
grid boundaries with the same prologue regardless of tile cuts. Do not start the sum afresh at each tile.
Define bicubic as Catmull–Rom. Widen the filter for minification and normalize against its full support.

Keep Over, Add, Subtract, Multiply, Screen, Overlay, Darken, Lighten, Difference and ScreenHdr.
Over is `top + base × (1−top.a)`. Add and Subtract on energy are component arithmetic.
ScreenHdr on energy is `b + t × (1−clamp(b,0,1))`. Standard colour modes use the straight blend
function on overlap plus both non-overlapping premultiplied contributions, with union alpha.
Interpolate from base to that result once by amount. For additive light on colour use `add_light`.
Implement `to_linear` and `to_srgb` as constant specializations of `transfer`. Keep one transfer implementation.

### Additional image and simulation operations

| Kernel | Inputs and arguments → result | Cost | Runs | Agreement |
|---|---|---|---|---|
| `highlights` | colour, threshold, knee width → per-channel positive excess times alpha | P | CG | E/T |
| `add_light` | base, emission, nonnegative gain → base RGB plus scaled light, alpha max of base and clamped added peak | P | CG | E/T |
| `channels` | up to four inputs, component selectors, scale, bias, output role → packed or split planes | P | CG | E for copies, E/T for math |
| `arithmetic` | equal grids or scalar broadcast, add, subtract, multiply, min, max, abs, clamp, mix or safe divide with zero value | P | CG | E/T |
| `composite` | ordered colour inputs, coverage, Porter–Duff clear, source, destination, over, in, out, atop, xor or reverse variants | P | CG | E/T |
| `radial_blur` | centre, arc ≤2π, 1–256 evenly spaced angles, shutter weights → rotated samples | S(k) bilinear | CG | E/T |
| `zoom_blur` | centre, endpoint scales [1/64,64], 1–256 samples, normalized weights → ray integral | S(k) bilinear | CG | E/T |
| `median` | plane or RGBA, radius 1–4, channel selection → per-channel middle rank | S(k²) reads, fixed sort network | CG | E |
| `guided` | signal, scalar guide, radius 1–128, positive regularizer → local linear prediction | S(r) separable means, reach 2r | CG | E/T |
| `distance` | binary mask, signed flag, XY spacing, maximum distance → Euclidean distance and optional closest site | G, O(N) squared distance transforms | CG | E/T, exact site |
| `transform` | inverse 3×3, destination grid, filter, edge → affine or projective resampling | S(filter taps) | CG | E/T |
| `lens` | centre, focal scales, radial k1–k3, tangential p1,p2, direction, shift cap → distortion map | P × ≤8 inverse iterations | CG | E/T |
| `mips` | plane, 1–16 total levels, filter, wrap, role → pyramid including base | G, O(ΣNₗ) for area | CG | E/T |
| `lut1d` | 2–65,536 samples per channel, input range, clamp or endpoint slope → mapped colour | P | CG | E/T |
| `lut3d` | cube edge 2–65, domain, trilinear or tetrahedral interpolation → mapped colour | S(8) or S(4) | CG | E/T |
| `colour_space` | source and destination tags, rendering intent, reference white, transform digest → converted image | P or S(8) | CG | E/T |
| `tone_map` | exposure stops, source and target peak, linear clip, Reinhard or fixed film curve → mapped RGB | P | CG | E/T |
| `screen_key` | straight screen colour, inner/outer chroma distance, bias → foreground matte | P | CG | E/T |
| `despill` | colour, matte, dominant channel, limit, strength, luminance restore → associated foreground | P | CG | E/T |
| `matte_levels` | coverage, black, white, gamma, invert → remapped coverage | P | CG | E/T |
| `fractal` | value, gradient or cellular basis, cells, XY periods, seed, 1–12 octaves, lacunarity, gain, ridge flag | P × octaves | CG | E/T |
| `gradient` | linear, radial or angular coordinates, start, end, spread → scalar parameter | P | CG | E/T |
| `ramp` | scalar, ≤256 ordered stops, constant, linear or smooth interpolation → colour or scalar | P × log₂ stops | CG | E/T |
| `edges` | plane, Sobel, Scharr or Laplacian, gain → magnitude and optional XY | S(9) | CG | E/T |
| `motion_vectors` | XY plane, original units, grid maps and time interval → canonical flow and validity | P | CG | E/T |
| `frame_blend` | two frames, fraction, optional paired flow and confidence, maximum motion → interpolated frame | S(≤4 bilinear samples per field pair plus colour) | CG | E/T |
| `motion_blur` | image, motion, shutter interval, maximum motion, 1–128 taps → integrated samples | S(k) bilinear | CG | E/T |
| `fft` | real or complex plane, axes, forward or inverse, normalization → complex spectrum or signal | G, O(N log N) | CG | E/T |
| `frequency_convolve` | image, impulse response, anchor, linear or circular mode → FFT product and inverse crop | G, O(padded N log padded N) | CG | E/T |
| `histogram` | channel, range, 2–65,536 bins, optional binary mask → u32 bins and under/overflow | G, O(N+bins) | CG | E |
| `statistics` | channels, mask, min/max, sum, mean, variance or histogram quantiles → typed summary | G, O(N+bins) | CG | E/T, exact count |
| `components` | binary, 4/8 connectivity, XY wrap → u32 labels and optional bounds | G, local union plus ordered border merge | CG | E |
| `flood_fill` | labels, seed texels and fill values → selected mask or mapped labels | G, O(N+seeds) | CG | E |
| `path_mask` | line and cubic contours, transform, fill rule or stroke, sample grid → coverage | D | CG | E/T |
| `text_mask` | shaped glyphs, font identity, transform, antialias mode → coverage | D | CG | E/T |
| `mask` | coverage pair, inversion, union, intersect, difference, feather radius → coverage | P plus S(r) feather | CG | E/T |
| `particles` | state, spawn table, seed, acceleration, drag, fixed dt, 1–16 substeps → next state | G, O(count × substeps) | CG | E/T |
| `sprites` | instances, optional atlas, camera, size, tint, blend and depth sort → colour and optional depth | D plus stable sort | CG | E/T |
| `raster3d` | indexed triangles, instances, camera, lights, material, cull, depth → colour, Z and optional ID | D | CG | E/T, exact ID on fixed grid |
| `ray_cast` | mesh, bounded ray batch, distance interval, cull → nearest triangle and barycentrics | G, BVH build and bounded traversal | C | E |
| `quantize` | plane, U8/U16/F16 or named host barrier, rounding rule → stored grid | P | CG | E |

`highlights` at zero knee evaluates `max(straight−threshold,0) × alpha`.
For knee width w > 0, replace positive part of d between ±w/2 by `(d+w/2)²/(2w)`.
`add_light` raises coverage only from new emission. At zero gain the base survives exactly.
Never infer an output colour role from an arbitrary four-channel result.

Use fixed-order ties. Closest sites and component roots prefer the smallest row-major index.
Reserve label zero for background and number a component by one plus its root index.
Merge cross-tile and wrapped equivalences before flood fill. Compare depth by depth then instance and primitive ID.
Use fixed subpixel coverage for exact ID maps. A hardware depth tie without a defined winner cannot produce one.
Exact float comparisons use canonical zero and a finite input profile. Offer CPU only if a device loses those bits.

`flow` starts with the archived `flow_steps` coarse-to-fine schedule. Form a luminance pyramid,
upsample vectors in pixel units, solve the regularized local gradient system and refine for a fixed count.
Invalidate ill-conditioned windows. Reverse the ordered pair for backward flow. For motion interpolation,
reduce confidence at a forward/backward mismatch and fall back to the declared temporal mix on zero confidence.
Pin all coefficients, border choices and thresholds. Vendor flow quality is not implied.

### Revisions

The manifest fixes the library revision, each used operation revision and shader prelude revision.
The package digest therefore fixes the set even when parameters choose different branches.
Resolve a saved placement by its [four pins and semantic profile](persistence.md). Do not add an independent
editable kernel pin. Include resolved revisions in receipts and keys. If support ends, report unavailable.
A different blur footprint, negative transfer rule, seed hash, approximation or blend formula requires a
new revision. Preserve the old implementation or offer an explicit reviewed upgrade or bake.

To add an operation, register its stable tag, typed signature, ranges, output roles, footprint function,
work and scratch bound, reference implementation, device requirements and determinism test in one change.
Generate SDK, validator, inspector and offer data. Add independent goldens, adversarial sizes, tile splits,
fusion comparisons and a benchmark in an actual consuming app. Advertise each backend only after it passes.
CPU-only services remain explicit. Never handle a missing tag with an identity operation.

## 5. Plugin shaders

### Who owns the pass

The core shader profile admits only full-screen fragment passes. It has no compute stage, author storage
buffers, vertex entry point or depth attachment. `gpu-compute@1` adds compute passes and storage buffers.
`draw@1` adds draws of host-owned vertex, index and instance buffers with a depth attachment. The two
extensions are independent. A plan that computes instances and then draws them needs both.

Both video apps lock wgpu and naga 30.0.1. Share the app's device and queue through `Startup::gpu`.
Retain the archived `Recorder` boundary, `PluginGpu::warm`, source-line remapping in `prelude.rs` and
the completion flag in `guard.rs`. Replace `GpuProgram` with a lowering of the validated plan.
The old group 0 held parameters, src, aux, one storage image and one read-only float buffer.
The new layout is generated per declared interface. No dummy full-frame auxiliary images.

The three interfaces are `image` for plan pixels, `canvas` for a view with a required non-shader drawing,
and `surface` for material shading in a lit viewport. Canvas restricts resources to authorized view content.
All use the same validator. An interface alone confers no extension.
An author declares a packaged member, stage, ordered inputs, footprints, target roles, formats and sizes,
optional storage records, workgroup shape and state edges. `shader!("name")` is a compile-time reference
to `shaders/name.wgsl`. The macro contributes a member descriptor. The graph builder supplies the typed
interface, checked against the entry's finite declared variants at pack and again before execution.
The kit generates resource declarations, helper functions, stage attributes and entry points.
Authors supply ordinary WGSL functions. The host never accepts driver binaries.

| Stage | Author function | Invocation |
|---|---|---|
| Full-screen fragment · core | `fn craft_pixel(p: CraftPixel) -> vec4<f32>` | One covered sample of a host full-screen triangle. Replace one colour. |
| Full-screen fragment, multiple targets · core | `fn craft_pixel(p: CraftPixel) -> CraftTargets` | Return the generated fields in target order, for example `colour: vec4<f32>` and `matte: f32`. |
| Compute · `gpu-compute@1` | `fn craft_compute(id: vec3<u32>)` | One logical item. The wrapper offsets tiled dispatches and removes padded invocations. |
| Mesh fragment in a planned draw · `draw@1` | `fn craft_surface(s: CraftSurface) -> vec4<f32>` | Host vertex stage supplies perspective-correct world position, normal, UV, tint and flat instance ID. |

`CraftPixel` has `xy: vec2<i32>` in global delivered coordinates and `uv: vec2<f32>` at the centre.
With `gpu-compute@1`, image compute IDs start at zero within the full output.
`image_xy(id)` adds the signed full origin.
Array dispatch uses `id.x` as a stable record index. Defaults are 8×8×1 for images and 64×1×1 for arrays.
Provide the old 16×16 shape where admitted. Generated wrappers enforce strict ownership of output addresses.
One invocation owns one element of each declared output. Return every attachment or store each required
element exactly once. Store helpers update a private written mask. The wrapper flags missing or duplicate stores.
Scattered drawing goes through ordered host bins, sprites or a reduction. No arbitrary contested stores.

### Generated prelude

Group 0 carries frame, parameters and per-input descriptors. Group 1 contains only the declared sampled
views and samplers. Group 2 exists only with `gpu-compute@1` for storage views and record arrays.
Group 3 is reserved for host status. It exposes no storage binding to the author.
Render attachments are separate. Binding numbers are dense in descriptor order inside each group.
The host ring allocates aligned uniform slices using device offset limits. Reuse only after the submission fence.
The interface digest covers layout, source, stage, helper revision, sampler choices and compiled feature set.

```wgsl
struct CraftPixel {
    xy: vec2<i32>,
    uv: vec2<f32>,
}

struct CraftFrame {
    size: vec2<u32>,
    origin: vec2<i32>,
    region_min: vec2<i32>,
    region_end: vec2<i32>,
    tile_min: vec2<i32>,
    tile_end: vec2<i32>,
    scale: vec2<f32>,
    authored_size: vec2<f32>,
    time: f32,
    delta: f32,
    pixel_aspect: f32,
    progress: f32,
    frame_index: i32,
    seed: u32,
    pass_index: u32,
    iteration: u32,
    sample_index: u32,
    sample_count: u32,
    step_index: u32,
    reference_white: f32,
}
```

`frame` is a uniform of this type. `size` and `origin` describe the full pass result.
`region` is demand, `tile` the write window. These fields drive addressing and clipping only.
`scale` is delivered samples per authored unit. `time` and `delta` are local seconds and step duration.
`frame_index` is floor of local time divided by frame duration. Reject overflow when used.
`progress` is transition progress. `reference_white` is cd/m² or zero for a relative-only profile.
Undeclared varying fields are inaccessible. Exact time arithmetic stays in the planner.
The SDK hides execution-local fields from author expressions that affect values. Vary scheduling in tests.

Generate `var<uniform> params: Params` from stable fields in descriptor order.
Compute offsets with the [WGSL memory layout rules](https://www.w3.org/TR/WGSL/#memory-layouts).
Give each field a 16-byte slot with explicit padding and zero unused bytes. Matrices use column slots.
Generate a matching host packer and verify every offset with naga. Lower from the same effective values
as CPU parameters. Never cast a Rust parameter struct into a uniform.

| Parameter | WGSL type | Mapping |
|---|---|---|
| Float, percent, angle, length | `f32` | Plain value, fraction, radians, delivered X samples respectively. Use scale ratio for Y. |
| Integer, bool, choice | `i32`, `u32`, `u32` | Signed value, 0/1, stable declared option value. |
| Point, scene point | `vec2<f32>`, `vec3<f32>` | Delivered global point after one space conversion, or scene units. |
| Colour | `vec4<f32>` | Linear and associated in the declared working space. |
| Gradient, curve | Sampled table | 256×1 RGBA32F or 1,024×1 R32F. Charge a texture slot. |
| Image, depth, LUT, records | Generated accessor | A typed binding. Storage records need `gpu-compute@1`. No raw handle, path, string or guest offset. |

The following functions form the author interface. Generate only the overload-free names that the pass needs.
Here `i` is a constant u32 input index. `p` is a signed texel address and `uv` a normalized coordinate.

| Name | Meaning |
|---|---|
| `frame_uv(p)` | `(vec2<f32>(p−frame.origin)+0.5)/vec2<f32>(frame.size)` on the full grid. |
| `craft_load(i,p)`, `src_load(p)`, `aux_load(i,p)` | Exact input-grid texel. Source is slot 0, auxiliary index 0 is slot 1. |
| `craft_sample(i,uv)`, `src_sample(uv)` | Sample the full input at normalized UV using the declared filter and edge mode. |
| `craft_sample_lod(i,uv,lod)` | Explicit f32 level on a declared pyramid. Interpolate adjacent levels for fractional LOD. |
| `input_size(i)`, `input_origin(i)` | Full input-grid size and origin. Never report a clipped allocation as the grid. |
| `load_id(i,p)`, `load_depth(i,p)`, `sample_cube(i,uvw)` | u32 label, depth with validity, or read-only 3D LUT sample. |
| `store(p,c)`, `store_NAME(p,v)` | `gpu-compute@1` output at the owned coordinate, checked against role and format. |
| `read_NAME(index)`, `write_NAME(index,record)` | `gpu-compute@1` storage records. Index must be in range and writes must match the invoking item. |
| `hash(p,seed)`, `luma(rgb)` | Stable unit float from two u32 words and a seed, or working-space luminance. |
| `premultiply(c)`, `unpremultiply(c)` | Apply §2 association to a vec4, including zero alpha. |

Use [WGSL texture operations](https://www.w3.org/TR/WGSL/#texture-builtin-functions).
For normalized sampling compute `q = uv × size − 0.5` relative to the input origin.
Nearest chooses `floor(q+0.5)`. Linear uses floor and its successor independently on each axis.
Apply edge rules per tap. Use `textureSampleLevel` with the matching sampler only for a fully covered,
filterable view with equivalent edge behaviour. Use explicit loads and interpolation otherwise.
In particular [WebGPU float32 filtering](https://www.w3.org/TR/webgpu/#float32-filterable) is optional.
Never reduce a 32-bit source to half to obtain a sampler. Keep integer views unfiltered.

### Footprints and multiple passes

A pass that reads `src_load(p + vec2<i32>(−2,1))` declares at least two left and one bottom.
For linear sampling include support even at a tile corner. Transform footprints use full-grid coordinates.
For each invocation the generated accessor checks the **declared support for that point** before translating
to the resident input rectangle. A larger resident tile must never mask an undeclared sample.
After legitimate edge handling, a missing resident tap raises a status bit and returns a safe dummy.
The entire pass then fails. No arbitrary texture access can bypass the accessor.

Generate each mip from its predecessor over the global grid. Level dimensions are `max(1,floor(size/2))`
per axis. Area integration includes odd final rows and columns. Stop once both axes reach one.
For demand at LOD 2.25, bound sampling at levels 2 and 3 and propagate their filter supports to the base.
Use independently addressed level views for partial pyramids or a complete resident chain.
Never build a pyramid by shrinking an isolated tile. Cap LOD at the final declared level in the caller.
A request beyond the declared range is a fault. Normals renormalize after filtering. Labels cannot use mips.

Each pass writes fresh targets. Subsequent passes can read any compatible earlier result.
A fragment pass has up to four same-size outputs within the device's aggregate colour-byte limit.
A `gpu-compute@1` pass writes declared storage formats only. Check format usages first. Use explicit ordered
read and write passes when fixed-function blending would require an unsupported format feature.
A feedback image or array is read-only at step n and replaced by the validated next value for n+1.
No borrowed texture survives the step. The host owns the persistent content and checkpoints in §7.

For `draw@1`, keep the indexed draw and instancing semantics of archived `plugin-wgpu/src/draw.rs`.
Bind validated position, normal, UV, u32 indices, per-instance transform and tint.
Use column-vector transforms, clip Z in [0,w], depth clear 1, comparison Less, and declared front or back culling.
`CraftSurface` fields are `world: vec3<f32>`, `normal: vec3<f32>`, `uv: vec2<f32>`, `tint: vec4<f32>`
and `instance: u32`. Use world space and unit length for normals. Transform normals by inverse transpose.
Refuse singular transforms when normals are required.
Expose the resolved depth as a separate plane. Use a read-only 3D texture up to 65³ for LUTs.
With `gpu-compute@1` too, a compute pass can produce positions or instances before a draw. Validate them on device.
The kit owns vertex fetch, index ranges, viewport, scissor, clip, blend and depth state.
`forge-3d/src/forge.wgsl` uses both extensions for an instance transform pass, `craft_surface` and a graph Over.
This avoids the archive's unflagged loop path for helpers reachable from a vertex entry point.

### Bounds and validation

| Resource | Initial ceiling, subject to lower device and offer limits |
|---|---|
| WGSL | 256 KiB per member, 64 functions, 32 call depth, 32,768 IR expressions, 64 KiB private storage per invocation |
| Loops | 4,096 body entries total per invocation, up to 65,536 only in an explicitly offered extended profile |
| Static work | 65,536 weighted operations per invocation by default, 1,048,576 extended. Count an image tap as 16. |
| Views | 8 sampled textures including tables and 3D inputs, 8 samplers, 4 write textures and 4 author storage buffers with `gpu-compute@1` only |
| Size | 8,192 px per physical 2D edge by default. Offer up to 16,384 after qualification. Larger logical images tile. |
| Storage | 16 KiB total uniforms, ≤256 MiB new device allocations per placement step by default. With `gpu-compute@1`, 64 MiB per storage array |
| Dispatch · `gpu-compute@1` | ≤256 invocations per workgroup, device axis caps, ≤65,535 groups per dispatch axis, ≤16,384 submissions per step |
| Draw · `draw@1` | 8 attributes, ≤1,048,576 instances, ≤4,194,304 triangles after instancing, ≤64 million covered sample visits per submission |
| Passes | 16 custom shader nodes, ≤64 repeats each, §3 combined expansion and memory limits |

1. Bound source bytes and syntax complexity before expensive work. Generate the interface from checked types.
   Parse with [naga](https://docs.rs/naga/30.0.1/naga/) and validate with all validation flags and
   only capabilities in the profile. Check both the declared interface and the final transformed module.
   Reject a compute stage or storage buffer without bound `gpu-compute@1`, even for an image-only dispatch.
   Reject a planned draw or depth attachment without bound `draw@1`. The host alone supplies vertex code.
2. Distinguish generated declarations by trusted IR identity. Reject any author binding, entry point,
   capability directive, override, diagnostic suppression, resource alias or use of a reserved helper name.
   Check every reachable function. Ban raw sampling, stores, atomics, barriers, shared variables,
   pointer escape, discard, derivatives, subgroup operations, timing and pipeline queries.
3. Require bounded arrays and workgroup dimensions. Expand the acyclic call cost, including repeated calls,
   branches, large value copies and loop continuing blocks. Reject overflow or excessive static straight-line work.
   Reserve a conservative bound per loop trip including called straight-line code. Charge nested trips separately.
4. Extend `guard.rs::cap_loops`. Insert a private saturating counter shared by all loops and callees per invocation.
   Charge the weighted budget as well. At exhaustion set a host-only atomic status flag and break.
   Suppress later stores and skip remaining loops. Reject any stage lacking the required status writes.
   Keep [wgpu runtime checks](https://docs.rs/wgpu/30.0.1/wgpu/struct.ShaderRuntimeChecks.html)
   including bounds, integer division and forced loop bounding. Use checked `create_shader_module` only.
5. Reject read/write overlap, mismatched layouts, uninitialized reads, bad offsets, strides, counts,
   usages, depth formats and out-of-range indices. Zero padding, flags and new storage. Bind exact ranges.
   Bound draw overdraw by primitive screen bounds, splitting batches before recording.
6. Compile on a worker after enable. Capture diagnostics in
   [device error scopes](https://docs.rs/wgpu/30.0.1/wgpu/struct.Device.html)
   and report original member, line and column. Include the precise interface mismatch.
   For the browser emit checked WGSL from the transformed IR and revalidate the emitted module.

### Completion, loss and software execution

Probe a new digest/device pair on at most 64×64 pixels after admission. Charge it and discard its output.
Use conservative initial limits for array and draw work. Aim for ≤10 ms per submission, adapting between
batches using completed work. Keep at most two plugin submissions outstanding per device by default.
Timing guides scheduling only. A probe cannot predict later data-dependent work.

A completion needs the fence, status read, finite-output check and a current generation.
Keep status and validation results on the device between passes. Read the combined status only at completion.
No readback between GPU passes. The transfer rule for a CPU consumer is in §7.
Check stored float bits with a separate trusted pass over raw words, including half encodings, before
publication. Charge any texture-to-buffer copy. Do not rely on a shader comparison with NaN.
The [WGSL finite math assumption](https://www.w3.org/TR/WGSL/#floating-point-accuracy)
means intermediate exceptional arithmetic can also yield finite unspecified results. Test numeric domains.

On timeout stop admission, invalidate the frame and retain in-flight charges until retirement.
A submitted dispatch cannot be recalled by cancelling a future. A driver hang can still lose the device.
On device loss retire its generation, pipelines, transient views and pending state. Recreate through the app
outside the render callback. Quarantine implicated shader digests for that device profile pending user retry.
Report ambiguous attribution when several submissions were outstanding. A compile failure never records a pass.
No fallback Rust function runs because a shader failed.

For CPU-only desktop and headless qualification use a pinned
[SwiftShader Vulkan ICD](https://swiftshader.googlesource.com/SwiftShader/+/HEAD/README.md)
through wgpu. Request a [fallback adapter](https://docs.rs/wgpu/30.0.1/wgpu/type.RequestAdapterOptions.html)
and verify the actual adapter identity, capabilities and reference results. The flag alone proves none of these.
Offer this path only on tested builds. Web uses the browser's WebGPU device, including a qualified software
adapter if exposed. A web build or software device without compute support offers the fragment core and omits
`gpu-compute@1`. Offer `draw@1` independently only where qualified. An entry requiring an absent extension
does not bind. No device means `Unsupported`. Export uses the same WGSL and prelude.
The archive's Halo and Retro needed separate Rust pixel logic. The new author writes one shader.
A distinct CPU algorithm is an explicit profile change, never an automatic requirement.

### Complete shader effect A · mip glow

The graph extracts highlights before downsampling. The final shader samples two scales with explicit LOD.
`mips` requests at most six levels. `last_lod` is generated from the actual bound view.
The example uses a whole pyramid for arbitrary fractional samples, so a device must admit that footprint.

```rust
use craft_plugin::prelude::*;
use craft_plugin::raster::*;
#[derive(Params)]
pub struct MipSettings {
    #[param(default = 0.8, range = 0.0..=4.0)]
    threshold: f32,
    #[param(default = 0.6, range = 0.0..=2.0)]
    gain: f32,
}
pub struct MipGlow;
impl Raster for MipGlow {
    type Params = MipSettings;
    type Inputs = Source;
    type Ext = ();
    fn plan(&self, cx: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let src = g.source();
        let light = g.highlights(src, cx.params().threshold);
        let chain = g.mips(light, 6, Filter::Area);
        let out = g.fragment(shader!("mip-glow"))
            .read(src, Read::point())
            .read(chain, Read::whole().linear().clamp())
            .colour();
        g.output(out)
    }
}
fn plugin() -> Plugin {
    Plugin::new().effect("mip-glow", MipGlow)
}
craft_plugin::export!(plugin);
```

```wgsl
fn craft_pixel(p: CraftPixel) -> vec4<f32> {
    let base = src_load(p.xy);
    let last = f32(last_lod(1u));
    let near_light = craft_sample_lod(1u, p.uv, min(1.5, last)).rgb;
    let far_light = craft_sample_lod(1u, p.uv, min(4.5, last)).rgb;
    let light = params.gain * (0.65 * near_light + 0.35 * far_light);
    let peak = max(light.r, max(light.g, light.b));
    return vec4<f32>(base.rgb + light, max(base.a, clamp(peak, 0.0, 1.0)));
}
```

### Complete shader effect B · feedback trail

The previous result starts transparent immediately before the first local frame. Shift by two delivered samples.
At every step a shifted, decayed copy goes under the current source. The access declaration includes the shift.
The complete output becomes the next state even if the viewer asks for a crop.

```rust
use craft_plugin::prelude::*;
use craft_plugin::raster::*;
#[derive(Params)]
pub struct TrailSettings {
    #[param(default = 0.82, range = 0.0..=0.99)]
    decay: f32,
}
pub struct Trail;
impl Raster for Trail {
    type Params = TrailSettings;
    type Inputs = Source;
    type Ext = (Req<Feedback>,);
    fn plan(&self, _: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let src = g.source();
        let history = g.history_image("history", Step::LocalFrame, Initial::Clear);
        let out = g.fragment(shader!("trail"))
            .read(src, Read::point())
            .read(history.previous(), Read::halo(2).transparent())
            .colour();
        g.advance(history, out);
        g.output(out)
    }
}
fn plugin() -> Plugin {
    Plugin::new().effect("trail", Trail)
}
craft_plugin::export!(plugin);
```

```wgsl
fn craft_pixel(p: CraftPixel) -> vec4<f32> {
    let now = src_load(p.xy);
    let old = aux_load(0u, p.xy - vec2<i32>(2, 0));
    return now + old * (params.decay * (1.0 - now.a));
}
```

## 6. Data-only shaders

An `asset.shader` is one indexed WGSL member and a `[[shader]]` table in `Craft.toml`.
`craft-ext pack` generates the descriptor, parameter interface and fixed one-pass plan.
Installation indexes the asset at L0. An L1 binding exposes the declared raster kind under the same entry identity.
There is no Wasm module, execution during install, second consent decision or additional loader.

```toml
[[shader]]
id = "cross-light"
name = "Cross Light"
kind = "raster.transition"
file = "shaders/cross-light.wgsl"
reach = 0
time-dependent = false
params = [
  { id = "lift", name = "Lift", type = "float", default = 0.2, range = [0.0, 1.0] }
]
```

```wgsl
fn transition(p: vec2<i32>, progress: f32) -> vec4<f32> {
    let v = mix(from_load(p), to_load(p), progress);
    let gain = 1.0 + params.lift * 4.0 * progress * (1.0 - progress);
    return vec4<f32>(v.rgb * gain, v.a);
}
```

Use `fn effect(p: vec2<i32>) -> vec4<f32>` for `raster.effect` and `fn generate(p: vec2<i32>) -> vec4<f32>`
for `raster.generator`. A transition alone receives progress and `from_load`, `to_load`, `from_sample`, `to_sample`.
Progress is a distinct tracked input even with frame time disabled. Generators receive no source.
The host wraps the function in a core full-screen fragment pass with one full-size colour output.
A data-only shader cannot request a compute pass, storage buffers or a draw.
These are `image` assets. A viewport using a `surface` material supplies its own draw and binds only
`craft_surface`. The asset cannot submit geometry or change depth state.
A view offering `canvas` supplies a bounded drawing rectangle and the fallback drawing from §5.

Use the [tooling parameter table](tooling.md#9-shader-authoring) with at most 64 fields and 8 total textures.
Allow float, int, bool, choice, angle, percent, length, point, colour, gradient and curve.
Require stable IDs, typed defaults, finite ranges and unique choice values. Validate names after WGSL escaping.
`reach` is a symmetric delivered-sample bound from 0 to 512 inclusive. Filter taps count against it.
No external media, auxiliary targets, history, user storage, additional passes or variable workgroup size.
Time reads require `time-dependent = true`. Use a Rust plan for richer interfaces.
All shader limits, diagnostics and completion checks in §5 still apply.

## 7. CPU kernels and simulation

### One run

The [Raster contract](kinds.md) registers a method once in `kernels`. The plan references its stable name.
A kernel has its own method number, input layouts, constant types, output layout, mode and scratch bound.
These are the image signatures for the examples in §16.

```rust
pub type TileKernel<E> = fn(&TileCx<'_, E>, &[Tile<'_>], &mut TileMut<'_>) -> Result<()>;
impl<'a, E> TileCx<'a, E> {
    pub fn pixels(&self) -> Pixels;
    pub fn scalar(&self, index: usize) -> Result<f32>;
    pub fn scratch<T: Plain>(&self, count: usize) -> Result<Scratch<'_, T>>;
}
```

`pixels` yields global addresses owned by this call. `load` and `linear` use the declared sampler and
fail on an undeclared tap. The latter takes continuous index coordinates with integer sample centres.
`store` checks the destination. Typed row views give a branch-free interior and a checked remainder.
[Engine §8](engine.md#8-buffers) checks float outputs with sampled canaries and a full finite scan.
Test with full canaries and poisoned histories. Sampled positions cannot prove every pixel was written.

1. Gather all temporal inputs and halos from the plan. Acquire one interchangeable instance on the compute pool.
   Use [engine loans](engine.md) for the entire synchronous call. Prepare capacity before lending any slices.
2. Pack control and aligned spans into guest memory. A producer writes directly through `Staging::fill`.
   Use distinct input, output and checked scratch arena spans. Only declared pointwise in-place calls take
   a single mutable span instead of a read/write pair. Never rely on cleared output or scratch.
3. Enter `run` once. Guest code is single threaded. It cannot grow a loan, yield a pointer or poll a host import.
   The host parallelizes independent tiles, complete scan bands, or record groups. A `Frame` call stays indivisible.
4. Validate status, output ranges and finite values. Consume `Finished::output` synchronously or use `keep`
   and `chain` on the same instance. Drop views before re-entry. Discard failed instances. Warm reuse within
   an authority skips reset. Test against fresh instances to detect hidden dependencies on prior calls.

Start at 256² and shrink the interior to fit including duplicated halos. A 256² RGBA32F interior is 1 MiB.
A 4K plane is 126.56 MiB and exceeds the 64 MiB span cap. A full-frame-only kernel cannot take it.
The default instance gets 128 MiB including module state, stack, scratch and all loans. Preview limits per call
are 100 ms work and 250 ms elapsed. Offline units get 5 s work and 15 s elapsed within the parent deadline.
Advertise progress by completed interiors weighted by planned work. Check cancellation before each acquisition,
between passes and before publication. Split a long iterative method into bounded steps to improve responsiveness.
Normal cancellation abandons late results. The engine watchdog owns runaway handling (§14).

### Arithmetic

Use `craft-ext build` with `simd128` and `use craft_plugin as craft;`. `craft::simd::{F32x4,I32x4,U32x4}`
give four lanes, loads, splats, comparisons, selects and shuffles. Use one pixel per vector for RGBA,
four pixels for scalar planes. Never load a row tail through padding. Mask or finish it scalarly.
For finite lanes `min` and `max` lower to pseudo-min/max with the first operand on ties. Preserve this
rule for signed zero on every target. Relaxed SIMD and implicit fused multiply-add are outside the profile.

[Study §0](research/engine-perf.md#0-was-the-83-number-a-fair-measure-of-wasmtime) measured 0.917 ms native
versus 9.10 ms Wasm on a noisy 256² threshold using scalar `f32::max`. Unpredictable branches dominated.
SIMD pseudo-max gave 0.336 versus 0.350 ms fast and 0.429 ms guarded.
[Study §2.1](research/engine-perf.md#21-full-frame-kernels-19201080-rgba32f) measured `powf` on 512²
at 6.51 ms native and 56.68 ms fast. A desktop math library also gave different bits.

Use `craft::math` for versioned scalar and four-lane `exp2`, `log2`, `pow_positive`, `sin_cos` and `sqrt`.
Pin coefficients, range reduction and evaluation order. Require finite inputs in the documented domain.
For positive colour powers target relative error ≤2e−5 on [1/4096,16] with exponent [0.25,4].
Handle zero and negative values by the declared transfer rule. A sampled curve works for repeated fixed powers.
Portable exact kernels must avoid observing NaN payloads even in intermediates. Cross-engine tests check this.

### Mixed placement and reductions

Mixed CPU/GPU plans and CPU sinks pay one explicit, budgeted transfer per crossing in the physical plan.
A GPU producer feeding Wasm needs a readback into staging, a completion dependency, mapping and a copy
into guest memory. A following GPU pass needs an upload.
Deduplicate identical reads, coalesce adjacent regions, charge row padding and hold staging through completion.
Report actual transfer bytes and wait time separately from sandbox copies. A full 4K round trip moves
253.125 MiB of useful pixels. Prefer CPU neighbours when the recorded profile permits choosing them at bind.
Reject a crossing in a resident-only slot, without copy usage, above the transfer or working-set offer,
or when a required synchronous read conflicts with render-thread ownership. Never stall the UI to map a buffer.

For auto-levels, collect 4,096 luminance bins over the full definition once. Use fixed 64×64 leaves
indexed from the full origin. Merge integer counts in a balanced tree by leaf index with overflow checks.
Select the first bins reaching 1% and 99% of valid samples. Empty or coincident bounds give identity.
Bind the two scalars to a later levels node. The consumer can still tile. Keep GPU results on-device.
Float reductions also fix the within-leaf order. A custom reducer declares leaf, merge and final methods.
A negotiated `gpu-compute@1` result for a later planning request is capped at 64 KiB, validated and keyed.
Budget its transfer at completion.
There is no synchronous replanning inside a running pass.

### Seek equals play

Replace archived Ember's private memo with immutable host checkpoints. A stream has an explicit initial
value immediately before its origin, positive rational step and versioned state layout.
For step i compute `Hᵢ = digest(Hᵢ₋₁, i, planᵢ, parametersᵢ, inputsᵢ, path)`. Start with the placement,
stream schema, initial state, origin, clock, grid, quality, seed and package identity. Include all input revisions.
Cache a state only after every output of its step succeeds. Advance exactly once per integer step.

Seek to step n by finding the greatest valid checkpoint ≤n and replaying subsequent steps in order.
A cached state after n also needs its paired output to answer n. Otherwise start strictly earlier.
Evaluate fractional displays against immutable bracketing states or hold as declared. Never advance on a repaint,
shutter sample or cache lookup. Reverse playback uses the same forward replay. An edit at k retires k onward.
A crop cannot advance partial state. Serialize competing advances per prefix and share completed work.

Default to a checkpoint every ten steps as in Ember, plus the latest completed state. Eviction changes cost only.
Admit at most 4,096 replay steps per offline unit and 32 per interactive slice under the parent job budget.
Continue a long preview on a worker with progress. Report exhaustion explicitly. Never restart at the seek time.
After device loss rebuild from a compatible host snapshot or the origin. Record every path change as a new stream.

## 8. Other Processor domains

### Audio

[SoundCraft §§3–4](apps/soundcraft.md) owns ports, event schemas, transport, voice ownership and suspension.
Off-thread activation resolves buses, sidechains, event routes, prepared resources, latency and tail before playback.
`audio.effect` consumes and produces planar f32 audio. `audio.instrument` consumes notes and owns voices.
`note.effect` transforms timestamped events and must pair outgoing note identities through release.

- Prepare off-thread, pre-grow, touch and seal the arena, warm the entry and restore its prepared state.
  Pin one instance per placement generation. Its signal state lives in its own memory and is never checkpointed.
  Swap generations only at a block boundary. Preserve delay compensation.
- One `run` maps to one `process` on the rendering audio thread, 1 through the negotiated maximum frames.
  Split at seeks and loop ends. Never allocate, lock, wait, import, log, grow memory or enter the GPU queue.
  Link FFT, oversampling and resampling from `craft::dsp`. Stream through prepared bounded rings only.
- Use separate input and output planes, fixed patches and event storage. Offsets satisfy 0 ≤ offset < B.
  At equal offsets order tempo, signature, parameter, modulation, note off, choke, note on, expression, MIDI.
  Apply automation at sample offsets. Control outputs take effect at the next block start. Reserve note releases
  before admitting new notes. Cap outstanding notes at 1,024 per track in the SoundCraft profile.
- Restore IEEE subnormal handling on Wasm entry and the caller's flags on exit. Explicitly flush tiny DSP
  feedback with the same SDK operation on live and bounce. Reset signal state on seeks. Render declared tails.
- Use guarded desktop execution live. Offline audio can use fast Wasm only on qualified kit-owned workers (§14).
  Tick epochs off the audio core. Count each missed block deadline. Only interrupt a runaway.
  The runaway deadline is `ceil(period / 1 ms) + 1` ticks. A budget miss is counted separately from a trap.
  The default slot policy suspends after three overruns in 10 s or one over twice the graph budget.
  See §14 for gate values.
- Web requires install-time metering and a prepared AudioWorklet. Native adds exactly one block of latency
  through [the helper](native.md). The callback consumes only the expected generation and sequence, without waiting.
  Bounce must reproduce compensated output. Never substitute a different block algorithm offline.

### Geometry, materials, strokes and values

| Kind | Work and invariant |
|---|---|
| `vector.effect`, `vector.generator` | Read or emit bounded `path segments`. Preserve contour offsets, units, affine transform and stable IDs through local edits. Use §9 for robust intersections. A `vector.effect` may emit painted pieces. |
| `mesh.effect` | Indexed positions, normals, UVs and typed attributes with explicit vertex/corner/face domain. Use local f32 around an f64 origin, u32 indices. Validate topology and remaps before replacing a mesh. |
| `cad.feature` | Plan named exact modelling operations in the offered family. Host owns topology history, tolerances and body references. Never rebuild exact solids from preview triangles. |
| `material.node` | Resolve typed ports and each output's inherited dimensions, precision, addressing and seed before planning. Hash all of them. Cook with the same kernels as final maps. |
| `paint.brush` | Stroke smoothing then dab generation, either or both, over ordered sample batches. Host stamps the tip, blends and commits one undo step. Target ≤1 ms per 16 samples and under one frame to display. |
| `motion.modifier` | Batch stable indices, bounds, base values and time. Return per-unit deltas in input order. Target ≤1 µs per unit. |
| `table.function` | Pass ranges as typed columns with validity, per-cell errors and shape. Distinguish omitted, empty and zero. Vectorize independent formula calls. Host checks spill shape and conflicts. |
| `expr.function` | Typed argument arrays in, values or typed errors out. Only explicit time and seed. Batch equivalent calls. Target ≤2 µs per scalar call for both value kinds. |

[MaterialCraft](apps/materialcraft.md) resolves `RelativeToInput`, `RelativeToParent` and `Absolute`
per axis. Check signed log₂ offsets before shifts. Quantize at U8, U16, F16 or F32 port boundaries even
when fusing. Preserve independent axis modes. A periodic source wraps lattice indices before hashing.
Test a seam against an unclipped repeated evaluation. First and last pixel centres are one sample apart.

The wire registry fixes these versioned layouts ([D22](decisions.md)).

| Layout | Contract |
|---|---|
| `path segments` | Ordered contours of f64 cubic anchors with in and out handles and anchor kind (corner, smooth or symmetric). One closed flag per contour. Fill rule, document space and stable id per path. Topology revision on the handle. The host converts lines and quadratics to cubics. Reserve f32 verbs for flattened display work |
| `colour values with space tag` | Each value in the array carries its own tag for named working RGB, profiled CMYK, spot ink identity and tint, or grey. A `color.transform` accepts pixels or these values |
| `mesh` | f32 positions around an f64 origin, normals, up to eight UV sets, u32 indices, typed attributes per vertex, corner or face and optional stable vertex ids |

For `material.node`, Label preserves exact `r32uint` identities with nearest sampling, Spline uses `path segments`
and Mesh uses `mesh`. Declare input and parameter dependencies per output. Cook and invalidate only affected
outputs. Volume buffers wait for a fixture.

A brush carries explicit stroke state, including spacing residual and seed counter across batches.
Only `canvas-read@1` can obtain declared canvas tiles. Order overlapping dabs and expose earlier writes once.
Cancel discards staged changes. Replay from recorded samples, tip digest, source snapshot and seed.
Pure table and expression calls memoize typed arguments. Volatile functions receive the recalc instant
and seed explicitly and skip durable caching. The app owns dependency cycles and pending results.

## 9. Host services

A plan uses typed methods on `Plan` lowering to §3 host nodes. Session code uses `cx.services()` with the
same argument records and gated handles. Compute never calls this object. Session calls returning large
data yield immutable result handles, paged into checked spans. Move long operations to a `job`.
Service revisions, resource digests and parameters are dependencies. Count work and staging against the caller.
The costs below exclude output storage. N counts samples, K taps, G glyphs, E edges and J intersections.

| API on plan or session | Where and cost | Contract |
|---|---|---|
| `fft(x, axes, direction, norm)` | CPU/GPU O(N log N) | Complex f32 pairs, power-of-two axes up to 16,384, inverse scaled by transform length by default. Cache twiddles. |
| `resample(image, grid, filter)`, `rate(audio, from, to, phase)` | CPU/GPU image, CPU audio O(NK) | §4 filters or 64-tap polyphase sinc, rational phase, explicit delay and drain. Preserve channel layout. |
| `convert(x, from, to, intent)` | CPU profile compiler, CPU/GPU O(N) | Tagged images or colour values. Cache matrices, curves and LUTs by profile bytes, intent, black-point rule and revision. |
| `decode_image(blob, page, rect)`, `encode_image(x, spec)` | Codec workers O(decoded work + bytes) | Validate dimensions before allocation. Return orientation, profile and alpha facts. Charge full decode when cropping late. |
| `decode_audio(stream, sample_range)`, `encode_audio(bus, spec)` | Codec workers O(decoded samples + bytes) | Planar f32, priming, sample rate, channels, exact start, padding and final flush. |
| `decode_video(stream, time, planes)`, `encode_video(frames, spec)` | Codec workers or offered hardware, cost of traversed frames | Seek to an earlier sync point, decode through reorder, preserve PTS, DTS, duration, colour and clean aperture. |
| `shape(text, runs, fonts, language)`, `raster(glyphs, transform, grid)` | CPU shaper, CPU/GPU masks, work in runs, glyphs and coverage | Pin fonts, variations, direction, fallback order, features and shaper. Return clusters and advances. Cap G and font work. |
| `boolean(a,b,op,tolerance)`, `offset(paths,d,join)` | CPU, O((E+J) log E) sweep plus curve subdivision | Adaptive exact orientation, bounded intersections, canonical winding and stable remaps. Fail unresolved degeneracy. |
| `bvh(mesh)`, `raycast(tree,rays)` | CPU build O(N log N), CPU traversal up to N triangles per ray | Pin topology, coordinate basis, tie order, face IDs and barycentrics. Budget actual visits. |
| `flow(a,b,spec)` | CPU/GPU, §4 pyramid | Cache ordered frame pair, grid and solver settings. Confidence travels with motion. |
| `infer(model, tensors)` | CPU SIMD or wgpu, sum of admitted tensor operations | Fixed local model, named layouts, checked output shapes. No network. |
| `random(seed, stream, index)` | Inline CPU/WGSL O(1) | Pure counter sampling. No advancing shared generator. |

Codecs consume authorized immutable sources or package assets. Plan encoders produce bounded bytes only.
Only a session with a staged sink can publish. Keep the [`io.codec` contract](kinds.md) for incremental
seek, reset, timestamp reorder, channel maps, backpressure and end-of-stream drain. Never treat a short chunk
as EOF. Limit chunks to 8 MiB and charge decompressed bytes, frames traversed and scratch before delivery.

For `inference@1` accept `asset.model` with licence, tensor schema and one self-contained
[ONNX](https://onnx.ai/onnx/repo-docs/IR.html) file, IR 8 and default-domain opset 17.
Use a restricted importer in `craft-plugin-compute` and lower into its own tensor executor. This preserves
the same work accounting, devices and math on web and desktop. No custom libraries or external tensor files.
Accept static dense f32 tensors up to rank 4 and constant integer shapes. Support Conv, Add, Mul, Relu,
Clip, Concat, Reshape, Transpose, MaxPool, MatMul and bilinear Resize with half-pixel coordinates.
Reject other attributes or operations, dynamic shapes, training, recursion and invalid broadcasting.
Start at 128 MiB weights, 512 operators, 64 MiB per tensor, 256 MiB total live and 8 billion multiply-adds
per invocation under the tighter parent limits. Check shape products and intermediate costs before unpacking.
Use NCHW images with explicit range, transfer, channels and padding. Tile only when dependency analysis
proves a finite halo and stride alignment. Fixed accumulation gives E on CPU. Qualify GPU with T on the
whole model and exact discrete outputs. Pin model, executor and backend. Fail unsupported models at binding.

Derive a placement seed once and save its u64 value. Derive each u32 stream seed from the low little-endian
word of SHA-256 over the wire tuple (seed, stream ID, declared clock sample). Omit time for static streams.
For `hash((x,y),s)` apply `mix32(mix32(s xor x) xor y)` with wrapping u32 arithmetic.
`mix32` xors with a right shift by 16, multiplies by 0x7feb352d, xors with a shift by 15, multiplies by
0x846ca68b and xors with a shift by 16. Convert the top 24 bits to f32 and divide by 2²⁴.
Use global coordinate bits or stable item and draw indices. Never seed from a worker, tile or wall clock.

## 10. Caching and invalidation

Use length-delimited canonical wire records and domain-separated SHA-256. Recheck authority before every hit.
A lookup includes the permission partition and current grant epoch. No sharing between unrelated documents
with private media. A decoded buffer's address, texture ID or filename is never a content identity.

| Cache | Required key and retained value |
|---|---|
| Plan | Package digest, entry and kind versions, binding and offer, library, resolved parameters and placement data, visible input metadata, time and seed if visible, grid, region, requested ports, quality, path and probe answers → validated plan. |
| Probe and node | Relevant plan fields, operation revision, arguments, interface digest, ordered input identities with times, regions and edge modes, working colour transforms, precision, device profile, seed and state prefix → immutable typed tiles, scalar or array. |
| Step | Stream and prefix from §7, output set and exact implementation → complete checkpoint and associated results. |
| Frame | App upstream identity plus plan fingerprint, identities of every resolved need, stage, output, time, grid, covered region, quality and path → app-owned result and receipt. |

The driver contributes a 32-byte fingerprint per [adapter §5](adapter.md#5-the-render-contract).
Hash every value observable to custom code. Drop unused parameters only for proven host subgraphs.
A new gain can reuse a blur. A source edit invalidates the touched region expanded by downstream reach,
all dependent global reductions and affected temporal prefixes. A moving mask invalidates old and new bounds.
A new device generation drops all views. Disk results require a compatible recorded profile and intact checksum.

Use the smaller of 1 GiB and one eighth of available desktop RAM for outstanding work, including idle instances,
GPU allocations, in-flight copies and retained nodes. Initially cap evictable compute memory at one quarter
of that pool. Evict cold unpinned entries before shrinking concurrency. Never evict a live loan.
Private derived disk cache has 64 MiB per entry and 256 MiB per installation. Stream oversized results or skip
retention. Keep frame ownership and media disk quotas with the app. Never duplicate a whole frame by default.

- EffectCraft folds the fingerprint into its layer, stack prefix and RAM/disk frame keys.
- FilmCraft includes clip, timeline and segment revisions. An alpha-flattened preview cannot answer a final sink.
- PhotoCraft charges tiles against its 768 MiB desktop or 256 MiB web pool. MaterialCraft charges intermediates
  against its 256 MiB graph cache. The tighter active limit governs. Other adapters use the same key extension.

Stage new cache entries privately under the request generation. Publish only complete, validated results after
a final cancellation and grant check. Commit disk data by verified temporary write and atomic index replacement.
Abort drops provisional outputs. An earlier successful step can survive a later failed seek. Failed lookups,
fallback pictures and failure memos never satisfy a successful result key.

## 11. One frame

1. Snapshot the app request, intent, occurrence, slot, time mapping, parameters, cancellation generation and grants.
   Resolve the pinned manifest and path. Read the static description. Bind and plan on a worker.
2. Resolve probes, validate, compute fingerprints and check coverage in app and node caches. On a miss request
   only outstanding needs through the adapter. Return pending on unfinished decode. Release workers while waiting.
3. Lower compatible adjacent pointwise operations with archived `fuse.rs`, at most 14 operations and two
   external inputs per group. Fold eligible resampling into a consumer as in `gpu.rs`. Preserve operation order,
   edge semantics, stores that round, colour barriers, fan-out and observable intermediate results.
4. Within the recorded placement choose resident storage, plan transfers, infer tiles backwards and allocate
   transient slots by last use. Share identical dependencies. A global reduction separates two waves of tiles.
5. Schedule ready work by live brush and visible playhead, then adjacent frames, offline work and speculative
   caches. Age queued offline requests to prevent starvation. Audio has separate reserved execution.
   Bound per-module checkouts by ready workers and memory. Split toward 2 ms CPU tiles and ≤10 ms GPU submissions.
6. Cancel obsolete generations before dispatch. Detach one cancelled waiter without cancelling another valid
   consumer. Await fences asynchronously. Validate, settle, publish and return a receipt to the app.

For 200 placements using 30 modules, opening executes zero guest calls. Share compiled modules by digest and
engine configuration. Checkout is lazy and authority-scoped. With eight workers admit at most eight simultaneous
CPU calls, fewer under pressure. A serial stack of 200 still has 200 dependencies. Reuse its unchanged prefix
and pipeline independent regions. Never allocate 200 frame buffers up front. Pinned live audio units instead
reserve one instance each before activation and reject the routing change if they cannot all meet the deadline.

Aggregate engine receipts by occurrence and output. Record digest, entry, generation, plan and input hashes,
quality, path, kernel and shader revisions, adapter identity, cache hits, calls, CPU and queue time, device time
when available, peak bytes, copies, transfer bytes, completed coverage, fault and fallback. Keep no raw pixels.

## 12. Preview and final

Persist the render path per project and placement, including variants, kernel revisions, precision, shader
interface, profiles and allowed quality switches. Preview and export invoke the same planner. A Draft switch
may shorten a pyramid or reduce samples. Final uses authored counts and scale. Receipts expose the difference.
A full-quality preview at final scale must match final before presentation or encoding. Export never reuses
a draft or a stale state prefix. Pin frame range, input snapshots, model and font digests for the entire job.

E requires equal finite bytes across CPUs, tiles, thread counts and Wasm engines. T targets repeatable bytes
on the same adapter and driver. Across qualified GPUs compare every linear channel with
`e = abs(actual−reference) / max(1,abs(reference))`. Require max e ≤0.001 and RMS e ≤0.0001
per plane and frame, including alpha. Require exact IDs, branch decisions affecting topology and event offsets.
Test long feedback sequences too. A path exceeding tolerance cannot claim that profile.
These are [study §9 targets](research/engine-perf.md#9-determinism-and-precision), still unmeasured.

Preflight every farm worker. A shader job can use a qualified software wgpu device within the recorded profile.
If exact driver repeatability is required, match that driver or refuse. A missing shader feature, native triple
or pinned service stops the job before output. A change of implementation requires an explicit project choice,
new cache keys and revalidation. Do not silently pick a different path to finish an export.

## 13. Failure

Apply [driver settlement](adapter.md#56-cancellation-and-failure) once. Record the first causal failure with
placement, pass, member, time, region, budget and generation. Cancel dependants and retire affected resources.
Treat malformed replies, traps, invalid samples, missed writes detected by the host and shader flags as `Failed`.
Budget and timeout faults are `OverBudget`. Lost devices are `DeviceLost`. Never publish partially rendered tiles.

- Preview marks the placement and viewport. Show the kind's documented fallback, such as the unchanged source
  for a filter or a missing generator tile. Clear non-finite diagnostic samples to zero and count them in Health.
  Three consecutive execution failures suspend the placement. A cancellation simply abandons the frame.
- Final stops on execution, budget, capability and device failures. Only `Missing`, `Off` or `Denied` can use
  a slot's explicit `Warn` policy. List every substitution in the export result. Default to `Stop`.
  Derived output always stops on failure. Cancelled exports discard staged work.
- Faulted live effects ramp to latency-matched dry over 64 samples. Instruments ramp to silence and release
  owned notes. Clear outgoing note ownership on a note fault. Keep declared delay. Offline bounce stops.

## 14. Performance contract

M means measured in [study §§0–2, 8](research/engine-perf.md). T means a qualification target.
The table separates warm resident work from transport. Charge each logical edge once, summing tiled bytes.
Use the [engine](engine.md) copy counters. Count added full-payload copies relative to the direct host route.
Also report initialization, physical device traffic, padding and waits. Zero added copies can still be expensive.

| Path or quantity | M · baseline evidence | T · release criterion | Guard |
|---|---|---|---|
| Graph | No ratio measured | Same host kernel, 1× work, zero extra pixel copies on resident edges | Matched built-in graph and pass trace |
| Plan | Unmeasured | ≤1 ms warm interactive plan, excluding probe evaluation | 128-node builder and validation |
| Shader | Unmeasured | ≤1.10× trusted equivalent pass including guards and output checks, zero pixel readback while resident | Identical shader, grid, format, backend and warm pipelines |
| Shader cold | Unmeasured | No compilation on a render or UI thread | Trace first validation, pipeline creation and first draw |
| Kernel fast SIMD | 0.96–1.14× | Median ≤1.15×, each ≤1.30× | Gain, glow, blur, LUT, gather and power |
| Kernel fast scalar SDK | 0.76–1.20× | ≤1.50× for comparable scalar code | Noisy max, clamp, select and math |
| Kernel guarded | SIMD 1.3–1.9× | ≤2× in-cache SIMD, ≤1.5× DSP at ≥64 frames | Same suite plus synth |
| Browser | Unmeasured | ≤1.5× native for SIMD | Chromium and Firefox on matching machines |
| wasmi replay | 9–30× | Verification only | Cross-engine hashes |
| Native | Unmeasured | Same native body plus one helper exchange per batch | End-to-end comparison including wake and validation |
| Desktop copies | Archive two plus clear, about 38 ms for two 4K copies | Direct producer/consumer 0, same instance 0, different instance or keeper edge 1, isolated input plus output ≤2 | Byte counters and loan lifetimes |
| Web copies | Unmeasured | Per direction 2 to app memory, 1 to GPU staging, 0 for resident shaders | Bridge counters |
| Native copies | Unmeasured | 0 direct frozen, 1 output snapshot, 2 private input and output | [Native §5](native.md) four-band test |
| Cold compile | 539 KB in 675 ms on one core | ≤1 s/MB on four cores at first enable | Uncached release module |
| Cached module | 0.14 ms mapped | ≤1 ms plus digest check | Cold process, warm artifact |
| New instance | 7.8 µs through first small call | ≤50 µs | Lazy checkout |
| 30 modules, 200 placements | Unmeasured together | ≤50 ms plugin work on warm open, zero guest executions | Real document open and first evaluation separately |
| Call | 30 ns bare, 3.7 ns fast import | ≤100 ns bare, zero imports during compute | Empty dispatch, header decode separately |
| Warm allocations | Zero host allocations in 100,000 calls | Zero host allocations during warm kernel dispatch, zero on audio thread | Counting allocator, sealed growth test |
| Normal cancellation | 0.05–0.9 ms measured tile work | CPU p95 ≤10 ms, GPU no new submission after cancellation observed | Random cancellation during tiled 4K |
| Fast runaway | 57–66 µs after protection returned in four Linux trials | ≤1 ms after watchdog for memory-touching loop on qualified systems | Memory and register-only loops separately |
| Guarded runaway | Unmeasured | Control within three configured ticks, audio per §8 | Epoch and worklet meter fixtures |
| Stereo EQ 64 frames | Native/fast/guarded 523/572/669 ns | At 48 kHz period 1,333 µs, graph 667 µs, node 2 + 5 µs | Fixed work plus DSP |
| Stereo EQ 128 frames | 1,098/1,146/1,340 ns | Period 2,667 µs, graph 1,333 µs, node 2 + 10 µs | Same sweep |
| Stereo EQ 256 frames | Unmeasured | Period 5,333 µs, graph 2,667 µs, node 2 + 20 µs | Same sweep |
| Native audio | Unmeasured | One block added, ready p99.9 <75% of period, max <period, zero misses | One hour per configuration under load |
| Output | Selected CPU hashes equal on one machine | E and T per §12 | Cross-platform fixtures and farm replay |

Enable fast Wasmtime on a platform only after its memory-protection stop test passes there.
Only kit-owned workers running pixel tiles or offline audio may use it. Use guarded Wasmtime for every other
desktop Wasm call, including every thread the kit does not own and every call on an unqualified platform.
For a stuck fast call the watchdog protects linear memory. The next memory access traps. A register-only loop
cannot trap this way. Park its worker at idle priority, replace the worker and turn off the plugin. A second
such loop moves the package to the guarded engine permanently. Abandon the result, quarantine the instance
and keep resources charged until actual exit. Never lend it again. GPU work also lacks a hard interruption guarantee.

## 15. Qualification suite

Run at least 31 paired interleaved repetitions in release mode on the same pinned core or adapter.
Gate relative medians and exact counters in CI. Record absolute latency distributions and qualify absolute
targets on named reference hardware. Cover Linux and Windows x86-64, macOS arm64 and both browsers.
Require software GPU tests per change and hardware Vulkan, Metal and DX12 nightly. A skipped backend earns no claim.

1. Use independent float references and frozen images per revision. Include HDR, negatives, zero alpha,
   odd sizes, translated grids, interlaced time, non-square pixels, wide gamut, masks and exact IDs.
   A red (10,0,0,1) impulse on transparent black, threshold 1, radius-one box and gain 0.5 gives
   (10.5,0,0,1) at centre and (0.5,0,0,0.5) on each of eight neighbours.
2. Compare full frame, bands, 64², 256², irregular crops and randomized tile order with 1, 2 and 4 workers.
   Test transparent, clamp, wrap, mirror, odd mip chains, inverse maps, halo corners and fusion on/off.
3. Compare every advertised CPU/GPU pair and software adapter against §12. Check the actual post-conversion
   output of every app sink. Test preview at final scale, proxy feature positions and old sealed revisions.
4. Compare 1,000 sequential state steps to random seeks, reverse, repeated crops, subframes, edits, eviction
   and cold restart. Force cancellation during the last write. Check no pending state or partial hit escapes.
5. Poison pooled memory, globals, tables, padding and scratch. Alternate authorities and sizes. Inject traps,
   revoked grants, stale replies, span overflow, malformed layouts and NaNs. Compare with fresh instances.
6. Reject hostile shaders with hidden bindings, nested loops, escaping pointers, excess work, invalid taps,
   duplicate writes and conflicting storage. Exercise every loop guard on every pixel. Target submissions
   ≤40 ms in this stress test. Inject device loss and late fences. Verify no success receipt or stale texture.
7. Render DSP with 1, 32, 64, 128, 256, 512 and irregular splits. Compare bounce including tails, automation,
   note ownership and compensation. Test subnormals within 5% of normal cost, overload, seeks and bypass.
   Run eight tracks of ten inserts for ten minutes at 64 frames. Require zero underruns on reference systems.
8. Test 200 placements, cold and warm, including a serial chain and independent branches. Assert bounded
   checkouts, shared pipelines, cancellation fairness, cache isolation and a miss after changing any key field.
9. Force two register-only loops in the same package across re-enablement. Check worker priority, replacement,
   retained charges, initial disable and permanent guarded selection after the second loop. Check memory-access
   traps separately and assert guarded selection on app-owned workers.
10. Bind core fragment, compute-only, draw-only and combined fixtures against each extension set. Reject a
    storage-only bypass. Check zero intermediate readbacks, two transfers for GPU to CPU to GPU and one more
    for a CPU sink. Run the fragment fixture on a web profile with no compute support.
11. Reuse a cached probe, then change its input. Require a miss and a new plan. Reject a third probe and a
    saved-slot grid change. Follow a named plane by reference and invalidate it after a placement data edit.

## 16. Eight worked entries

The Rust blocks in this section form one library in order. Each WGSL block is the entire named shader member.
The SDK generates bindings from the registered interface. All examples target the proposed API.
The [EffectCraft render trace](research/effectcraft-audit.md) shows the migration boundary. Lumen Glow's
`gpu.rs` already plans host passes. Keep its pyramid strategy for large radii. Plasma Beam's `render.rs`
rebuilds paths for drawing. Resolve them once as geometry, then feed `path_mask` and the glow graph.

### Multiscale glow · graph

Extract HDR excess once with a soft knee. Blur independently at three scales, tint the wide tail and add a
directional streak. Preserve the input coverage where the new light is dim. The slot clips to the source.

```rust
use craft_plugin as craft;
use craft::prelude::*;
use craft::raster::*;
use craft::simd::F32x4;
use craft::material::{Grey, Node, NodeCx, Ports};
use craft::audio::{AudioDescription, AudioEffect, AudioEntry, AudioParams, Block, Prepare,
    PrepareError, Prepared, Reserve, Status, Tail};
#[derive(Params)]
struct GlowParams {
    #[param(default = 0.85, range = 0.0..=8.0)]
    threshold: f32,
    #[param(default = 24.0, range = 1.0..=64.0)]
    radius: f32,
    #[param(default = 1.2, range = 0.0..=8.0)]
    gain: f32,
}
struct Glow;
impl Raster for Glow {
    type Params = GlowParams;
    type Inputs = Source;
    type Ext = ();
    fn plan(&self, cx: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let p = cx.params();
        let src = g.source();
        let hot = g.soft_highlights(src, p.threshold, 0.3);
        let core = g.blur(hot, Length::px(p.radius * 0.25));
        let mid = g.blur(hot, Length::px(p.radius));
        let far = g.blur(hot, Length::px(p.radius * 4.0));
        let tail = g.tint(far, [1.0, 0.68, 0.35]);
        let ray = g.directional_blur(core, 0.0, Length::px(p.radius * 6.0));
        let sum = g.weighted_sum([(core, 0.35), (mid, 0.35), (tail, 0.2), (ray, 0.1)]);
        let out = g.add_scaled(src, sum, p.gain);
        g.output(out)
    }
}
```

### Grain and halation · graph and `film.wgsl`

The grain seed changes once per local frame. The blurred excess drives red scatter. Grain is centred on zero
and fades with coverage. `tint` and `weighted_sum` above lower to matrix and arithmetic nodes.

```rust
#[derive(Params)]
struct FilmParams {
    #[param(default = 0.035, range = 0.0..=0.25)]
    grain: f32,
}
struct Film;
impl Raster for Film {
    type Params = FilmParams;
    type Inputs = Source;
    type Ext = (Req<Temporal>,);
    fn plan(&self, _: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let src = g.source();
        let hot = g.highlights(src, 0.75);
        let halo = g.blur(hot, Length::px(9.0));
        let out = g.fragment(shader!("film")).frame_seed()
            .read(src, Read::point()).read(halo, Read::point()).colour();
        g.output(out)
    }
}
```

```wgsl
fn craft_pixel(p: CraftPixel) -> vec4<f32> {
    let c = src_load(p.xy);
    let r = max(luma(aux_load(0u, p.xy).rgb), 0.0) * 0.22;
    let n = (hash(bitcast<vec2<u32>>(p.xy), frame.seed) - 0.5) * params.grain;
    let rgb = c.rgb + vec3<f32>(r, 0.18 * r, 0.04 * r) + vec3<f32>(n * c.a);
    return vec4<f32>(rgb, max(c.a, min(r, 1.0)));
}
```

### Particle fountain · storage feedback and `fountain.wgsl`

Each of 4,096 records holds normalized XY and velocity per second. The compute pass and storage buffers
require `gpu-compute@1`. The host `sprites` kernel draws soft discs in index order. This is a graph operation.
Replacing it with an indexed shader draw and depth attachment would also require `draw@1`.
At 60 fixed steps/s update velocity before position. Respawn below the frame. Hold between steps.

```rust
struct Fountain;
impl Raster for Fountain {
    type Params = ();
    type Inputs = ();
    type Ext = (Req<Feedback>, Req<GpuCompute>);
    fn plan(&self, _: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let state = g.history_array::<[f32; 4]>("pool", 4096, Step::hz(60), Initial::Clear);
        let next = g.compute(shader!("fountain")).items(4096)
            .records("old", state.previous()).write_records::<[f32; 4]>("next");
        let image = g.discs_xy(next, Length::px(2.5), [0.8, 0.48, 0.16, 0.8]);
        g.advance(state, next);
        g.output(image)
    }
}
```

```wgsl
fn craft_compute(id: vec3<u32>) {
    let s = read_old(id.x);
    let dt = 1.0 / 60.0;
    var v = s.zw + vec2<f32>(0.0, 1.4 * dt);
    var q = s.xy + dt * v;
    if (frame.step_index == 0u || q.y >= 1.0) {
        let k = vec2<u32>(id.x, frame.step_index);
        q = vec2<f32>(0.5, 0.94);
        v = vec2<f32>(hash(k, frame.seed) - 0.5, -0.7 - 0.8 * hash(k, frame.seed ^ 1u));
    }
    write_next(id.x, vec4<f32>(q, v));
}
```

### Optical-flow retime · service and Wasm

Use the mapped source time, including unequal VFR intervals. `bracket` coalesces exact hits.
The kernel uses one inverse-warp estimate and blends back to a dissolve at low confidence.
Bound XY motion to 32 delivered samples. The extra sample covers bilinear reconstruction.

```rust
struct Retime;
impl Raster for Retime {
    type Params = ();
    type Inputs = Source;
    type Ext = (Req<Temporal>,);
    fn kernels(&self, k: &mut Kernels<Self>) {
        k.tile("warp", Self::warp);
    }
    fn plan(&self, cx: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let pair = cx.require::<Temporal>().bracket(cx.time().source())?;
        let a = g.source_at(pair.left);
        if pair.left == pair.right { return g.output(a); }
        let b = g.source_at(pair.right);
        let spec = Flow::new(4, 3, 3);
        let ab = g.flow(a, b, spec);
        let ba = g.flow(b, a, spec);
        let reach = Read::halo(33).linear().clamp();
        let out = g.kernel("warp").scalar(pair.fraction())
            .read(a, reach).read(b, reach)
            .read(ab, Read::point()).read(ba, Read::point()).colour();
        g.output(out)
    }
}
impl Retime {
    fn warp(cx: &TileCx<'_, Self>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()> {
        let t = cx.scalar(0)?;
        for p in cx.pixels() {
            let f = src[2].motion(p)?;
            let b = src[3].motion(p)?;
            let a0 = src[0].load(p)?;
            let b0 = src[1].load(p)?;
            let a1 = src[0].linear(p.shift(f.xy.clamp_axes(32.0) * -t))?;
            let b1 = src[1].linear(p.shift(b.xy.clamp_axes(32.0) * (t - 1.0)))?;
            let w = f.confidence.min(b.confidence);
            out.store(p, a0.lerp(b0, t).lerp(a1.lerp(b1, t), w))?;
        }
        Ok(())
    }
}
```

### Green key with spill suppression · `key.wgsl`

The matte preserves source coverage. Suppress excess green in straight colour before reassociating.
The second target is independently routable as coverage. The fragment pass needs only the shader core.
Exposing its matte to other placements requires `outputs@1`.

```rust
struct Key;
impl Raster for Key {
    type Params = ();
    type Inputs = Source;
    type Ext = (Req<Outputs>,);
    fn plan(&self, _: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let src = g.source();
        let (image, matte) = g.fragment(shader!("key")).read(src, Read::point()).colour_matte();
        g.named_output("matte", matte)?;
        g.output(image)
    }
}
```

```wgsl
fn craft_pixel(p: CraftPixel) -> CraftTargets {
    let c = unpremultiply(src_load(p.xy));
    let excess = max(c.g - max(c.r, c.b), 0.0);
    let a = c.a * (1.0 - smoothstep(0.04, 0.32, excess));
    let clean = c.rgb - vec3<f32>(0.0, 0.85 * excess, 0.0);
    return CraftTargets(vec4<f32>(clean * a, a), a);
}
```

### Median denoiser · SIMD kernel

Sort nine samples in parallel across RGBA. Each compare-exchange has a fixed lane order.
The median of alpha is zero only when at least five samples also have zero RGB.

```rust
struct Median;
impl Raster for Median {
    type Params = ();
    type Inputs = Source;
    type Ext = ();
    fn kernels(&self, k: &mut Kernels<Self>) {
        k.tile("median", Self::filter);
    }
    fn plan(&self, _: &PlanCx<'_, Self>, g: &mut Plan<'_>) -> Result<PlanReply> {
        let src = g.source();
        let out = g.kernel("median").read(src, Read::halo(1).mirror()).colour();
        g.output(out)
    }
}
impl Median {
    fn filter(cx: &TileCx<'_, Self>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()> {
        for p in cx.pixels() {
            let mut v = [F32x4::splat(0.0); 9];
            for i in 0..9 {
                v[i] = src[0].load(p.offset((i % 3) as i32 - 1, (i / 3) as i32 - 1))?;
                for j in (1..=i).rev() {
                    let (a, b) = (v[j - 1], v[j]);
                    v[j - 1] = a.min(b);
                    v[j] = a.max(b);
                }
            }
            out.store(p, v[4])?;
        }
        Ok(())
    }
}
```

### Periodic material noise · graph

The output inherits the parent grid. Each octave doubles its cell count and period together.
The named height socket is part of the material contract. It depends on the parent grid and seed alone.

```rust
#[derive(Ports)]
struct NoisePorts {
    #[output(id = "height")]
    height: Grey,
}
struct Noise;
impl Node for Noise {
    type Params = ();
    type Ports = NoisePorts;
    fn plan(&self, cx: &NodeCx<'_, Self>, g: &mut Plan<'_>) -> Result<()> {
        let basis = Fractal::gradient([8, 8]).period([8, 8]).octaves(5, 2, 0.5);
        let field = g.fractal(cx.grid(), cx.seed(), basis);
        g.named_output("height", field)
    }
}
```

### Biquad equaliser · audio kernel

A stereo peak at 1 kHz, Q 1, gain +6 dB with sample-accurate wet mix. Prepare the normalized coefficients
once. `main` borrows disjoint buses together. This profile requires rates ≥8 kHz and blocks ≤512.
Declare an infinite IIR tail. The host's bounce limit governs termination.
Only the build-time descriptor export calls `AudioEntry::describe` for the static bus and rate limits.
At run time the host reads them from the manifest before preparation.

```rust
#[derive(AudioParams)]
struct EqParams {
    #[param(id = "wet", range = 0.0..=1.0, default = 1.0, automate)]
    wet: f32,
}
#[derive(Default)]
struct Eq {
    coeff: [f32; 5],
    state: [[f32; 2]; 2],
}
impl AudioEntry for Eq {
    type Params = EqParams;
    type State = ();
    type Patch = ();
    fn describe() -> AudioDescription {
        AudioDescription::stereo().min_rate(8000).max_frames(512)
    }
    fn prepare(s: &Prepare, _: &(), _: &mut Reserve) -> core::result::Result<Prepared<Self>, PrepareError> {
        let (sin, cos) = craft::math::sin_cos(core::f32::consts::TAU * 1000.0 / s.sample_rate as f32);
        let a = 1.4125376;
        let h = sin * 0.5;
        let d = 1.0 + h / a;
        let coeff = [(1.0 + h*a)/d, -2.0*cos/d, (1.0 - h*a)/d, -2.0*cos/d, (1.0 - h/a)/d];
        let processor = Eq { coeff, ..Eq::default() };
        Ok(Prepared { processor, latency: 0, tail: Tail::Infinite })
    }
    fn reset(&mut self) { self.state = [[0.0; 2]; 2]; }
}
impl AudioEffect for Eq {
    fn process(&mut self, block: &mut Block<'_, Self>) -> Status {
        let n = block.frames();
        let mut wet = [0.0; 512];
        block.params().fill(EqParamsId::Wet, &mut wet[..n]);
        let (input, mut output) = block.main();
        let [b0, b1, b2, a1, a2] = self.coeff;
        for ch in 0..2 {
            let z = &mut self.state[ch];
            let dst = output.channel_mut(ch);
            for (i, &x) in input.channel(ch).iter().enumerate() {
                let y = b0*x + z[0];
                z[0] = craft::dsp::flush(b1*x - a1*y + z[1]);
                z[1] = craft::dsp::flush(b2*x - a2*y);
                dst[i] = x + wet[i]*(y - x);
            }
        }
        Status::Continue
    }
}
fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).effect("film", Film).generator("fountain", Fountain)
        .effect("retime", Retime)
        .effect("key", Key).output("matte", Plane::Coverage)
        .effect("median", Median)
        .material_node("noise", Noise).audio_effect("eq", Eq::default)
}
craft_plugin::export!(plugin);
```

## Open

- Which desktop builds can ship the software Vulkan adapter and pass the same shader qualification suite?
  Keep the software offer disabled on each platform until that test passes.

## Spine change requests

D37 settles fast worker ownership and runaway handling in §14. D38 settles GPU residency and transfer costs
in §§5 and 7. No requests remain.
