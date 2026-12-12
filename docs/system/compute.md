# Compute

12 December 2026 · API 4 design · [System spine](00-spine.md) §§4–5

**Revision 2 · 12 December 2026.** Applies D37–D39, D51, D53–D54, D56, D58–D62, D65–D67, D72, D74,
D77–D80, D82–D86, D91, D93 and D96–D99. This is a design. Qualification and measurements are still due.
[Limits](limits.md) owns numeric budgets. [The SDK](sdk.md) owns the author API.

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

Measure the complete path, including staging, cold starts and interruption (§14). Use the
[engine study](research/engine-perf.md) to choose comparison cases. It supplies no qualification for this design.

Only `craft-ext build` calls `craft_descriptor`, once on the author's machine in the engine with no host calls
served. Without that export it reads `[[entry]]` rows from `Craft.toml`. The packer writes the static contract to
`plugin.json`. Hosts read that manifest. Install, inspection, binding and document open run no package code.
At the next evaluation only entries already on can run.

For graph Processors, `plan` resolves the work. Only custom CPU code needs `run`.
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
| Document channels | `cmyka32f`, `lab32f`, `gray32f` or ordered spot planes | Keep the profile, channel units, ink names, polarity and separate coverage where needed. |
| Sensor samples | `mosaic16` under `raw@1` | Unsigned 16-bit sensor codes, one per site. No association or transfer. |

An entry declares accepted `Layout` values in preference order. The default is `Layout::Rgba32f`.
`Layout::Cmyka32f` carries straight C, M, Y, K and alpha. `Layout::Lab32f` carries L*, a*, b* with a named white.
`Layout::Gray32f` carries one profiled intensity. `Layout::Spot(n)` carries n tints in declared ink order.
Match each input and output, including separate coverage for layouts without alpha. Prefer a direct match.
Otherwise insert explicit profile conversions only if the round trip preserves required channels and interpretation.
For example, an RGB-only effect on a spot document must refuse if returning RGB would lose a separation.
Name the incompatible channel or missing profile and offer a user-reviewed conversion. Never silently flatten.
Include layout, profiles, intent, coverage and ordered inks in the key. Apply the following RGB rules to RGBA only.

For RGBA colour, a straight value `(r,g,b,a)` enters as `(ar,ag,ab,a)`.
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

For example, a horizontal radius of 3 px followed by a vertical radius of 2 px turns demand `[64,128) × [8,24)`
into `[64,128) × [6,26)` then `[61,131) × [6,26)`. A second pointwise input still needs only the original rectangle.
At any fixed scale and quality, splitting or reordering work must give the same image under §12.
Across scales the same authored features occupy the same logical space. Sampling, anti-aliasing and the
available frequencies can change. A proxy is never evidence of exact final pixels.

### Time and stages

Use the Processor clock at 705,600,000 ticks/s. Preserve negative times and exact rational offsets.
The wire time context carries local, sequence and mapped source times, span, frame duration, shutter interval,
sample ordinal/count, field and a stable seed. The adapter resolves holds, reverse, speed, nesting and VFR.
A local offset and a source timestamp are different requests. Validate interpolation neighbours and clip handles.
At 200% EffectCraft stretch two composition frames advance one layer frame at equal rates.
A same-layer temporal read stops just before this placement at the requested time. A processed peer read
must pass the gate and cycle check. An adjustment can request history only if the host can replay its backdrop.

Deliver woven rows for an interlaced source. Preserve field order and the two sampling times across crops.
Key field parity to the full grid. A cropped first row does not reset it.

A `raster.generator` has an authored extent and no implicit image input. A `raster.effect` has its own input.
With `outputs@1` a raster plan may name typed coverage, ids, depth and motion outputs beside `main`.
Use `outputs.count` (16 named outputs). The slot chooses the stack output.
Another placement consumes a named output by reference, with its type,
producer, port and input identity checked before use. A `raster.effect` may return coverage alone.
A `raster.blend` receives placed foreground and a read-only backdrop. The host applies layer opacity once.
A `raster.transition` gets ordered endpoints on the same grid. With positive duration, progress is
`(t − start) / duration`. It starts at zero and stays below one inside the half-open span. Test the end separately.
Only a side declared empty can supply transparent black. Missing handles fail. Pending media waits. Never freeze.
At progress 0.5, a dissolve from opaque red to half-alpha blue gives premultiplied (0.5,0,0.25,0.75).

## 3. The plan

### Author surface

Each value has one producer. Copies of a typed handle share its result in this graph. The builder records
construction errors. The host validates the entire reply independently. Run `plan` once per distinct request
and set of probe answers. A kernel registration describes typed buffers. No function pointer crosses the wire.

```rust
use craft_plugin::prelude::*;
use craft_plugin::raster::*;

#[derive(Params)]
struct Settings {
    #[param(default = 18.0, range = 0.0..=128.0, unit = Unit::Px)]
    radius: f32,
}

struct Bloom;

impl Entry for Bloom {
    type Params = Settings;
    type Access = ();
    type Ext = ();
}

impl Raster for Bloom {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        let bright = g.highlights(src, 0.8);
        let soft = g.blur(bright, cx.px(cx.params().radius));
        g.output(g.add_light(src, soft, 1.0))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("bloom", Bloom)
}

craft_plugin::export!(plugin);
```

`Graph` is the builder, named `plan` in the signatures below. `cx.params()` gives resolved parameters.
`cx.quality()` selects declared switches. `cx.time()` uses the Processor tick clock in §2.
A controls-only effect uses `Graph::passthrough()`. The host removes its pixel pass.

### Declared inputs

The slot advertises each point it can deliver. Check authority, stage, grid, sample times and producer generation
before fetching. Include all of them in the key. An optional missing point is distinct from an empty plane.

- `Coverage::Selection` reads the active selection at its pinned epoch. `Coverage::Mask` reads the bound mask
  at its revision. Both give coverage on the input grid. A selection change invalidates even an unchanged layer.
  `Source::PreEffect` reads the layer before its effect stack. The ordinary source stops before this placement.
  An `IdMatte` pick carries the ID namespace and selected exact IDs. Resolve against the pinned ID and coverage
  planes. Reject an unrelated namespace.
- `raw@1` advertises mosaic, camera-linear and scene-linear points separately. `mosaic16` includes active area,
  repeating filter pattern, phase at the sensor origin, per-channel black and white levels, white balance,
  camera matrices, illuminants and process version. Require a defined site and white above black for each channel.
  Crops retain sensor phase. Refuse a missing calibration. Original file bytes require file authority and a raw
  decoder uses `io.codec`. `media.read` grants no originals.
- Under `sound@1`, `plan.sound(source, window)` binds a read-only planar f32 buffer. Resolve the half-open time
  window on the declared source clock. Include samples whose start falls inside it, using the exact rate and
  first sample time. Bind channel order, rate, start index, frame count and source revision. A pending decode
  leaves the plan pending. Require a valid range and an admitted buffer. A pixel pass cannot call the live mixer.
- Session code uses `tx.set_placement_data` for `placement.value` (16 MiB) and
  `tx.placement_blob(placement, name)` for larger data. `write_page` uses `blob.page` (1 MiB). `finish` seals
  content by digest. Apply `blob.bytes` (4 GiB per blob) and `data.document` (1 GiB per package per document,
  per item in a catalogue, user can raise). Use a native mask for painted coverage. Gate same-package edits
  under `common::OwnData` in `type Access` and check installation as well as package.
- `cx.data::<T>()` gives the versioned value. In `plan`, `cx.data_state()` gives `DataState::Fresh`,
  `DataState::Stale(StaleReason)` or `DataState::Missing`. The host badges the placement. Let the graph choose
  recomputation or a declared fallback. Never silently treat stale data as fresh. `plan.blob(name, range)`
  binds a read-only byte buffer. Resolve a checked half-open byte range against the pinned length, charge only
  the bound pages and visible span, and expose no bytes outside that range. Reject missing or invalid ranges.
  Session code uses `cx.blob(name)`, `len` and `read(range)`. No Processor performs a store lookup.

Key analysis by source time. The host stamps the rendition fingerprint, source range and time map.
A split shares immutable blob content. Trim, slip and move preserve covered source data. A retime preserves
source-keyed data when declared. Relink or an upstream change makes it stale. Commit analysis only if the
source stamp still matches at commit, even when unrelated edits changed the document revision.
Include state, reason, stamp, value digest and every bound blob digest and range in cache dependencies.

### Time dependencies

Under `temporal@1`, use `Temporal::at` or `Temporal::frame` for local reads and `Temporal::around` for source
brackets. Charge distinct resolved local frames, including interpolation neighbours, to `temporal.samples`
(32 frames per request) within `temporal.window` (±10 s). `plan.anchor(input, time)` instead binds an exact frame
anywhere in the clip under `temporal.anchors` (4 frames per step). It consumes no local sample.
A retime declares `time_map` from output ticks to source ticks, with segment boundaries and interpolation.
Resolve the map before scheduling, including reverse, holds and variable-rate brackets. Check the actual
support against that declaration. Anchor distant support explicitly. Do not clamp or remap an undeclared read.

`Op::LayerAtlas` packs one authorized layer and stage at `temporal.atlas` (32 times per atlas). Resolve each
time under the same sample or anchor rules. Share duplicate reads. Return ordered slices with grid, bounds
and time per slice. Sampling cannot bleed into another slice. Key the map, ordered times and resolved versions.
For a whole clip, use an ordered analysis Job with `common::OwnFrames` in `type Access`. The gate checks the same
package and installation and restricts it to inputs bound to the placement. Other media needs `media.read`.

### Wire form

The following is the logical schema of the binary plan reply. The wire registry assigns stable numeric tags
and generates both codecs. A list is count-prefixed and bounded before allocation. IDs refer to descriptor
tables. No paths, device objects, arbitrary shader source, executable closures or bulk arrays occur in a plan.

| Wire record | Fields or alternatives |
|---|---|
| Plan reply | Complete plan or probe round with inputs and reductions |
| Plan | Library revision, inputs, ordered passes, outputs, streams, optional `time_map` |
| Need | Port, source, stage, time reference, planes, region, edge policy. A buffer need carries a blob digest and byte range or a sound source and window |
| Time reference | Current, offset, absolute, bracket side or anchor, each with the applicable clock and rational time |
| Region | Demand, rectangle or whole |
| Reference | Input index, result pass and port, previous stream and lag, asset member, or placement value type, version and digest |
| Pass | Operation, reads, writes, arguments, mode and repeat count |
| Operation | Host kernel and revision, shader member and interface, kernel method and variant, `Op::LayerAtlas` with ordered times, `Op::Sort`, `Op::Bin`, `Op::Scan`, `Op::Entry` or `Op::Infer` |
| Read | Reference, footprint and sampler. A footprint is per-side reach, inverse map with support and displacement, whole input or a buffer range. Samplers fix filter, edge rules and mip range |
| Value | Image with grid, format, role, space and definition, buffer with layout and count, tensor with type and dimensions, or typed scalar |
| Argument | Typed literal bits, parameter ID, value reference or built-in field |
| Mode | Any, bands on an axis, frame, grouped items or block |
| Output | Port, reference and definition |
| Stream | ID, schema, clock, origin, step, history depth, initial value, next reference and checkpoint interval |

`variant` is the declared Wasm or native kernel implementation selected by the binding.
Ordinary services use `Host`. Inference has its own tag. A shader interface includes its stage and targets.
Intermediate grids are full, input-relative, rationally scaled or explicitly sized. An omitted scale means 1.
Validate each published grid against §2 before scheduling.
A repeat reads the prior iteration's corresponding targets through designated input slots, starting with
the listed sources. Require invariant types and sizes. Alternate separate allocations. Zero repeats are invalid.
The chosen quality is part of the request. Emit only the selected branch. Record the switch values in its fingerprint.

### Nested effects

Only raster kinds can use `nest@1`. Apply `nest.depth` (4 child levels) to each expanded path.
`Op::Entry` carries a stable child ID, a target (same-package raster entry
ID or host built-in effect ID and revision), typed input and output port mappings, parameter bindings and a
list of `Published` records. Each record maps a stable outer parameter ID to child ID and inner parameter ID.
Store the mapping in placement data. Show the inner schema as the placement's own. Resolve animation and
overrides once by stable ID. Reordering preserves bindings. A missing or incompatible target needs repair.

The host binds and expands each child under its own declared rights, intersected with the caller's available
inputs and grants. Check enabled state, slot, extensions, parameter types and port layouts. Reject a recursive
target even at another time, duplicate IDs or conflicting writers. Scope history by placement and child path.
Charge expanded work, probes, transfers and live bytes to the same request. Include child pins, parameters,
published mappings and the expanded graph in the key. Apply each child's declared failure policy as in §13.

### Content probes

An `Input` exposes `bounds()`, `grid()`, `format()`, `time_range()` and `rate()`. Use `plan.probe_bounds`,
`plan.probe_statistics`, `plan.probe_histogram` or `plan.probe_thumbnail` on an input or small graph of §4
host kernels. No custom code, feedback, nested probes or new authority. If a probe returns `None`, return
`plan.defer()`. The host validates, runs and caches the reduction, then calls the pure planner again.
Count all rounds together. At `probe.rounds` (2 rounds per plan) over-request a conservative region instead.
Another probe fails with `ProbeLimit`. Apply `probe.batch` (8 queries and 64 KiB of answers per round,
8 host nodes per probe graph). Within it use `probe.histogram` (1,024 bins) and `probe.thumbnail` (64 × 64 px).
Charge work, encoded answer bytes and device transfers before scheduling. A device result also respects
`device.readback` (64 KiB).
For an emitter, probe the source's alpha bounds. Pending media stops planning. Zero occupied pixels is valid.
Key by upstream content and include the answer digest in the next request.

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

Check `wire.frame` (256 KiB per control frame), `wire.depth` (32 levels of message nesting) and
`wire.spans` (64 spans per message) before decoding. Apply `plan.graph` (64 inputs, 512 nodes, 2,048 edges and
8 streams) per reply. Apply `plan.needs` (256 transitive needs, depth 8 across peer and time dependencies).
Apply `plan.repeat` (1–64 iterations per node). Bound fan-out, nesting and repeats together by
`plan.steps` (1,024 expanded logical steps before tiling). Count transitive needs, child visits and host
subpasses as steps. Stop expansion as soon as the bound is exceeded. Use checked products before allocating.
Tiling cannot multiply the parent deadline. Time-independent plans receive no changing clock or seed.

### Memory admission

Reserve the peak over the execution schedule before work starts. Count live inputs and outputs, concurrent
tiles and halos, idle and active instances, scratch, retained state, staging, validation and outstanding fences.
Count a shared allocation once while any reader holds it. Track device and RAM charges separately. On shared
memory hardware also enforce physical availability. Include already reserved bytes from other placements.

| Resource | Admission |
|---|---|
| Guest | `memory.declared` (`memory_max` up to 4 GiB for Processors, Jobs and audio). `call.memory` defaults to 128 MiB for preview and offline Processors, 256 MiB for a Job unit and a fixed allocation at arm for live audio. Keep 32-bit Wasm. |
| App | `memory.pool` (one quarter of RAM, at least 1 GiB and at most 16 GiB) or `memory.pool.web` (1 GiB). Retire idle instances before refusal. |
| Loan | `span.bytes` (64 MiB per span, declared whole-frame spans up to 1 GiB). The instance must hold all simultaneous loans. |
| Device | `device.step.alloc` (256 MiB new allocations per placement step, declared up to 2 GiB) and `device.array` (64 MiB per storage array, declared up to 1 GiB). Reserve within half the adapter memory budget and actual device limits. |
| Input | `device.texels` (268,435,456 input texels per step). Tile larger work on the host. Charge every plane, repeated tap and submission. |

Apply lower slot and user limits. Ask the user for a declared raise above a default with its size.
Reduce concurrency, tile eligible work and reuse released scratch before refusing. Never split an indivisible
frame or pretend a device allocation was freed before its fence. Refusals name the resource, requested and free
bytes, and a useful action. A declaration alone reserves nothing.

## 4. Host kernel library

Keep `HostKernel` as the tagged family in the wire registry. Generate SDK methods and host parameter checks
from the same records. Tables and geometry travel through typed buffers. The list below defines library 1.
Each revision declares valid domains and checked cost functions. Derive feasible sizes from the admitted work,
scratch and footprint. An advertised implementation must support the named operations.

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
| `blur` | image, Box or Gaussian, independent radii `kernel.radius` (0–512 px) → separable blur | S(2rx+2ry+2) rounded up per axis | CG | E/T |
| `resample` | image, grid, scale per axis `kernel.scale` (1/64–64), nearest, bilinear, bicubic, area or Lanczos3 → filtered image | S(kx+ky) separable | CG | E/T |
| `blend` | base, top, mode, amount [0,1] → weighted mix with blend result | P | CG | E/T |
| `curves` | image, `kernel.curve` (2–4,096 RGBA knots), domain → straight-channel linear lookup and reassociation | P | CG | E/T |
| `convolve` | image, odd separable X/Y taps or odd square kernel under `kernel.taps` (1,025 per axis or 31 × 31 taps), anchor centre → weighted sum | S(kx+ky) or S(k²) | CG | E/T |
| `warp` | source, signed XY map, per-axis amount and maximum shift `kernel.shift` (4,096 px), filter → displaced image | S(filter taps) | CG | E/T |
| `matrix` | image, four f32 rows of four coefficients → channel product, row major | P | CG | E/T |
| `to_linear` | sRGB image → linear RGB with mirrored negatives | P | CG | E/T |
| `to_srgb` | linear image → encoded RGB with mirrored negatives | P | CG | E/T |
| `transfer` | image, destination curve, mirrored or linear negatives → retagged image | P | CG | E/T |
| `brightness_curve` | image, max channel or working luma, table and positive range → scaled light | P | CG | E/T |
| `dither` | image, seed, global origin, output interval → seeded noise of at most one code step | P | CG | E/T |
| `light_alpha` | RGBA energy → coverage raised to clamped peak RGB, keep RGB | P | CG | E/T |
| `dilate` | plane, rectangular radii `kernel.radius` (0–512 px) → local maximum | S(2rx+2ry+2) | CG | E |
| `erode` | plane, rectangular radii `kernel.radius` (0–512 px) → local minimum | S(2rx+2ry+2) | CG | E |
| `directional_blur` | image, angle in radians, length `kernel.line` (0–1,024 px) → centred line integral | S(ceil(length)+1) bilinear | CG | E/T |
| `bilateral` | image, radius `kernel.bilateral` (0–32 px), positive range tolerance → spatial and range weighted mean | S((2r+1)²) | CG | E/T |
| `noise` | scale, `kernel.octaves` (1–12 octaves), seed, global origin → interpolated value noise | P × octaves | CG | E/T |
| `hsl_range` | hue arc, saturation and lightness intervals, softness → coverage times alpha | P | CG | E/T |
| `splat` | `kernel.splat` (65,536 ordered dabs, radius up to 256 px) with centre, colour, hardness and opacity → composited image | D, `kernel.pairs` (2²¹ dab/tile pairs) | CG | E/T |
| `flow` | two frames, `kernel.flow` (1–8 levels, radius 1–8 px, 1–8 refinements) → forward XY and confidence | G, sum over levels of Nₗ I (2r+1)² | CG | E/T |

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
| `channels` | one input per output channel, component selectors, scale, bias, output role → packed or split planes | P | CG | E for copies, E/T for math |
| `arithmetic` | equal grids or scalar broadcast, add, subtract, multiply, min, max, abs, clamp, mix or safe divide with zero value | P | CG | E/T |
| `composite` | ordered colour inputs, coverage, Porter–Duff clear, source, destination, over, in, out, atop, xor or reverse variants | P | CG | E/T |
| `radial_blur` | centre, arc in radians, `kernel.samples` (1–256 evenly spaced samples), shutter weights → rotated samples | S(k) bilinear | CG | E/T |
| `zoom_blur` | centre, endpoint scales `kernel.scale` (1/64–64), `kernel.samples` (1–256 samples), normalized weights → ray integral | S(k) bilinear | CG | E/T |
| `median` | plane or RGBA, `kernel.median` (radius 1–4 px), channel selection → per-channel middle rank | S(k²) reads, fixed sort network | CG | E |
| `guided` | signal, scalar guide, `kernel.guided` (radius 1–128 px), positive regularizer → local linear prediction | S(r) separable means, reach 2r | CG | E/T |
| `distance` | binary mask, signed flag, XY spacing, maximum distance → Euclidean distance and optional closest site | G, O(N) squared distance transforms | CG | E/T, exact site |
| `transform` | inverse 3×3, destination grid, filter, edge → affine or projective resampling | S(filter taps) | CG | E/T |
| `lens` | centre, focal scales, radial k1–k3, tangential p1,p2, direction, shift cap → distortion map | P × `kernel.lens` (8 inverse iterations) | CG | E/T |
| `mips` | plane, `kernel.mips` (1–16 total levels), filter, wrap, role → pyramid including base | G, O(ΣNₗ) for area | CG | E/T |
| `lut1d` | `kernel.lut1d` (2–65,536 samples per channel), input range, clamp or endpoint slope → mapped colour | P | CG | E/T |
| `lut3d` | `kernel.lut3d` (2–65 samples per cube edge), domain, trilinear or tetrahedral interpolation → mapped colour | S(8) or S(4) | CG | E/T |
| `colour_space` | source and destination tags, rendering intent, reference white, transform digest → converted image | P or S(8) | CG | E/T |
| `tone_map` | exposure stops, source and target peak, linear clip, Reinhard or fixed film curve → mapped RGB | P | CG | E/T |
| `screen_key` | straight screen colour, inner/outer chroma distance, bias → foreground matte | P | CG | E/T |
| `despill` | colour, matte, dominant channel, limit, strength, luminance restore → associated foreground | P | CG | E/T |
| `matte_levels` | coverage, black, white, gamma, invert → remapped coverage | P | CG | E/T |
| `fractal` | value, gradient or cellular basis, cells, XY periods, seed, `kernel.octaves` (1–12 octaves), lacunarity, gain, ridge flag | P × octaves | CG | E/T |
| `gradient` | linear, radial or angular coordinates, start, end, spread → scalar parameter | P | CG | E/T |
| `ramp` | scalar, `kernel.ramp` (256 ordered stops), constant, linear or smooth interpolation → colour or scalar | P × log₂ stops | CG | E/T |
| `edges` | plane, Sobel, Scharr or Laplacian, gain → magnitude and optional XY | S(9) | CG | E/T |
| `motion_vectors` | XY plane, original units, grid maps and time interval → canonical flow and validity | P | CG | E/T |
| `frame_blend` | two frames, fraction, optional paired flow and confidence, maximum motion → interpolated frame | S(4 bilinear samples per field pair plus colour) | CG | E/T |
| `motion_blur` | image, motion, shutter interval, maximum motion, `kernel.motion` (1–128 taps) → integrated samples | S(k) bilinear | CG | E/T |
| `fft` | real or complex plane, axes, forward or inverse, normalization → complex spectrum or signal | G, O(N log N) | CG | E/T |
| `frequency_convolve` | image, impulse response, anchor, linear or circular mode → FFT product and inverse crop | G, O(padded N log padded N) | CG | E/T |
| `histogram` | channel, range, `kernel.histogram` (2–65,536 bins), optional binary mask → u32 bins and under/overflow | G, O(N+bins) | CG | E |
| `statistics` | channels, mask, min/max, sum, mean, variance or histogram quantiles → typed summary | G, O(N+bins) | CG | E/T, exact count |
| `components` | binary, 4/8 connectivity, XY wrap → u32 labels and optional bounds | G, local union plus ordered border merge | CG | E |
| `flood_fill` | labels, seed texels and fill values → selected mask or mapped labels | G, O(N+seeds) | CG | E |
| `path_mask` | line and cubic contours, transform, fill rule or stroke, sample grid → coverage | D | CG | E/T |
| `text_mask` | shaped glyphs, font identity, transform, antialias mode → coverage | D | CG | E/T |
| `mask` | coverage pair, inversion, union, intersect, difference, feather radius → coverage | P plus S(r) feather | CG | E/T |
| `particles` | state, spawn table, seed, acceleration, drag, fixed dt, `kernel.particles` (1–16 substeps) → next state | G, O(count × substeps) | CG | E/T |
| `sprites` | instances, optional atlas, camera, size, tint, blend and depth sort → colour and optional depth | D plus stable sort | CG | E/T |
| `raster3d` | indexed triangles, instances, camera, lights, material, cull, depth → colour, Z and optional ID | D | CG | E/T, exact ID on fixed grid |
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

### Global kernels

The host divides blur pyramids, glow and flow into tiles on the full grid. Walk from output interiors back
through each scale using exact filter support and alignment. For flow include displacement, gradient windows
and every refinement. Finish a level before a dependent read. Exchange overlapping margins from neighbouring
tiles. Accumulate glow in fixed scale order and crop after the last consumer. Reuse temporary slots by last use.
For global statistics, merge ordered partials before the dependent wave. For distance and connectivity carry
scan state or merge boundary equivalences. Never solve independent local versions of a global problem.
If no legal schedule fits, refuse and show the peak. Verify seams against unsplit odd-sized references.

### Simulation operations

Under `gpu-compute@1` the host supplies the following operations over typed storage arrays. Validate lengths,
ranges, scratch and all arithmetic before dispatch. Keep intermediate counts on the device. A failed index
or overflow invalidates the step. Empty input gives empty records and zero counts.

| Node | Inputs and outputs | Fixture |
|---|---|---|
| `Op::Sort` | Equal-length u32 keys and records → stable ascending keys and permuted records. Break ties by original index. | Equal keys across workgroups retain input order. |
| `Op::Scan` | u32 counts → exclusive prefix sums of equal length and a total. Reject a total outside u32. | Include zeros, a partial workgroup and overflow. |
| `Op::Bin` | Cell ID per record and declared cell count → offsets with a final total and original indices in cell order. IDs start at zero. Preserve input order per cell. | Empty cells repeat an offset. Reject a cell ID equal to the count. |

Use the previous `feedback@1` array for neighbour reads and write the next array once per item (§7).
`asset.mesh` holds validated §8 geometry or a timed sequence. Resolve by tick on the declared clock.
Hold the preceding sample within its interval. Interpolate only when declared and topology and attributes match.
Include asset digest, time and sample revisions in the key. `asset.model` is reserved for inference weights.
`rays@1` is reserved. No plugin ray queries are offered.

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
| `draw@1` | Host vertex and fragment stages | Draw validated mesh buffers with the bound image, instance tint and depth state. |
| `surface` · material and paint | `fn craft_surface(s: CraftSurface) -> CraftTargets` | Fill typed material channels at a host shading point. |

### Surface interface

`material.node` and `paint.brush` may supply a `surface` shader where the viewport offers material shading.
It needs no `draw@1`. The host owns coverage, geometry, clipping, lighting, depth and picks. The input carries
world position, world unit normal, tangent, bitangent, texture coordinates and a unit view vector pointing
toward the camera. Use inverse transpose for the normal. Orthogonalize the transformed tangent to it.
The bitangent is the signed cross product of normal and tangent, including UV handedness and mirrored transforms.
Keep the mesh's outward normal on back faces. UV uses the mesh chart and its declared origin.

Generate `CraftTargets` from the ordered channel declarations. Base colour and emission are straight linear
RGB, normal is a unit tangent-space vector with positive Z out of the surface, height is signed in declared
units, and roughness, metallic, occlusion and opacity are unit-interval scalars. Check all required fields,
spaces, ranges and finite values. Use the host's flat material for unavailable or failed viewport shading,
including a degenerate basis. Leave painted maps and export data unchanged.

### Image and array invocations

`CraftPixel` has `xy: vec2<i32>` in global delivered coordinates and `uv: vec2<f32>` at the centre.
With `gpu-compute@1`, image compute IDs start at zero within the full output.
`image_xy(id)` adds the signed full origin.
Array dispatch uses `id.x` as a stable record index. Choose workgroup sizes within the qualified device profile.
Generated wrappers enforce strict ownership of output addresses.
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

`frame` carries full result `size` and `origin`, `scale`, local `seconds`, frame `index` and `seed`.
Compute the index by flooring local time divided by frame duration. Keep exact tick arithmetic in the planner.
Only declared varying fields are accessible. The wrapper alone sees demand and tile rectangles.
`plan` holds uniforms from `.set(name, value)`. Vary scheduling in qualification.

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
| Gradient, curve | Sampled table | A 256-texel RGBA32F or R32F strip. Charge a texture slot. |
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

A pass reading a source offset of (−2, 1) px declares at least 2 px left and 1 px bottom.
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
Use `targets(n)` and `run_all()` for multiple same-grid attachments. Check the aggregate device colour-byte limit.
A `gpu-compute@1` pass writes declared storage formats only. Check format usages first. Use explicit ordered
read and write passes when fixed-function blending would require an unsupported format feature.
A feedback image or array is read-only at step n and replaced by the validated next value for n+1.
No borrowed texture survives the step. The host owns the persistent content and checkpoints in §7.

For `draw@1`, keep the indexed draw and instancing semantics of archived `plugin-wgpu/src/draw.rs`.
Bind validated position, normal, UV, u32 indices, per-instance transform and tint.
Use column-vector transforms, clip Z in [0,w], depth clear 1, comparison Less, and declared front or back culling.
Use inverse transpose for normals. Refuse singular transforms when normals are required.
Expose resolved depth as a separate plane. Use read-only 3D textures for admitted LUTs.
With `gpu-compute@1` too, a compute pass can produce positions or instances before a draw. Validate them on device.
The kit owns vertex fetch, index ranges, viewport, scissor, clip, blend and depth state.

### Bounds and validation

Also apply §3 and any lower device or slot limits. The following shader bounds are per compiled interface.

| Resource | Limit |
|---|---|
| Source | `shader.module` (256 KiB per member, 64 functions, call depth 32, 32,768 IR expressions and 64 KiB private storage per invocation) |
| Loops | `shader.loops` (4,096 body entries per invocation, 65,536 in the explicitly offered extended profile). Require static bounds. |
| Static work | `shader.work` (65,536 weighted operations per invocation, 1,048,576 extended). Count a tap as 16 operations. |
| Bindings | `shader.bindings` (8 sampled textures including tables, 8 samplers, 4 write targets, 16 KiB uniforms and 4 author storage buffers). Storage requires `gpu-compute@1`. |
| Size | `shader.edge` (8,192 px per physical edge, 16,384 px after qualification). Tile larger logical images. |
| Dispatch | `shader.dispatch` (256 invocations per workgroup, 65,535 groups per axis and 16,384 submissions per step). Also check each device axis. |
| Draw | `device.instances` (1,048,576 instances per draw step), `device.triangles` (4,194,304 triangles after instancing), `shader.draw` (8 attributes and 64 million covered sample visits per submission) |
| Passes | `shader.passes` (16 custom nodes). Charge the combined expansion under §3. |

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

Probe a new digest/device pair on a small admitted region after enable. Charge it and discard its output.
Use `shader.inflight` (2 outstanding plugin submissions per device). Adapt batch size to completed work.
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

### Mip glow and feedback trail

For glow extract highlights before downsampling. Bind source and pyramid with `Sampling::Point` and
`Sampling::LinearMips`. Declare `Reach::Whole` for arbitrary fractional LOD. Clamp requested levels to the
actual chain. Mix near and far highlights, add light to RGB and raise coverage to the clamped added peak.

For a trail start transparent before the first local frame. Shift the previous image two samples to the right
and decay it under the current source. Declare left reach for the displaced read. Advance the complete output
even on a crop, using §7 history.

## 6. Data-only shaders

An `asset.shader` is an indexed WGSL member plus a `[[shader]]` table in `Craft.toml`. Pack a static descriptor
with ID, interface, kind, member, parameters, reach and time dependence. Installation indexes the asset at L0
without executing it. Binding uses the same identity. There is no Wasm module or additional loader.

| Interface | Entry and host action |
|---|---|
| `image` | `effect` or `generate` takes an integer pixel coordinate. `transition` also takes progress and gets `from_load`, `to_load`, `from_sample` and `to_sample`. Wrap the returned RGBA in a full-screen `craft_pixel` pass for the matching raster kind. |
| `canvas` | A view supplies a bounded drawing rectangle and the required non-shader drawing. |
| `surface` | `craft_surface` returns the typed channels in §5. The viewport supplies the mesh and the flat fallback. |

Progress is tracked independently of frame time. A generator has no source. For example, a transition can
multiply the linear dissolve's RGB by `1 + lift × 4 × progress × (1 − progress)`, keeping its alpha.
At both endpoints the gain is unity. No data-only shader submits geometry, writes storage or changes depth.

Use the [tooling parameter table](tooling.md#9-shader-authoring). Require stable IDs, typed defaults, finite
ranges and unique choice values. Validate names after WGSL escaping. Apply `shader.asset` (64 parameter fields
and 512 px symmetric reach, including filter taps) and §5's binding budget. No external media, history or
additional passes. Time reads require `time-dependent = true`.

## 7. CPU kernels and simulation

### One run

The [Raster contract](kinds.md) registers a method once in `kernels`. The plan references its stable name.
A kernel has its own method number, input layouts, constant types, output layout, mode and scratch bound.
Register a tile function in `Raster::kernels` with `k.tile`. Bind each `input(image, reach)` and the plain
`args` value on `g.kernel(name)`. The function receives `&RunCx<'_, E>`, `&[Tile<'_>]` and `&mut TileMut<'_>`
and returns `Result<()>`. Use `cx.args::<T>()` for the argument and `cx.scratch::<T>(count)` for zeroed scratch.
Fill `out.rect()` through `row_mut`. For reads, `get(x, y)` returns transparent black outside the input bounds.
An undeclared in-bounds tap is a fault. Read non-colour data through `plane::<T>()`.
[Engine §8](engine.md#8-buffers) checks float outputs with sampled canaries and a full finite scan.
Test with full canaries and poisoned histories. Sampled positions cannot prove every pixel was written.

1. Gather all temporal inputs and halos from the plan. Acquire one interchangeable instance on the compute pool.
   Use [engine loans](engine.md) for the entire synchronous call. Prepare capacity before lending any slices.
2. Pack control and aligned spans into guest memory. A producer writes directly through `Staging::fill`.
   Use distinct input, output and checked scratch arena spans. Only declared pointwise in-place calls take
   a single mutable span instead of a read/write pair. Initialize output. Zero requested scratch before use.
3. Enter `run` once. Guest code is single threaded. It cannot grow a loan, yield a pointer or poll a host import.
   The host parallelizes independent tiles, complete scan bands, or record groups. A `Frame` call stays indivisible.
4. Validate status, output ranges and finite values. Consume `Finished::output` synchronously or use `keep`
   and `chain` on the same instance. Drop views before re-entry. Discard failed instances. Warm reuse within
   an authority skips reset. Test against fresh instances to detect hidden dependencies on prior calls.

Shrink tile interiors until duplicated halos and scratch fit. A 256 × 256 px RGBA32F interior uses 1 MiB.
A 3,840 × 2,160 px plane needs 126.5625 MiB. A whole-frame kernel needs a raised span and enough declared
memory for state, stack, output, inputs and scratch together. Use §3 admission for every run.
`call.work` and `call.elapsed` are 100 ms and 250 ms for preview, 5 s and 15 s offline, within the parent
deadline. `call.host_calls` (0) applies to both Processor phases.
Advertise progress by completed interiors weighted by planned work. Check cancellation before each acquisition,
between passes and before publication. Split a long iterative method into bounded steps to improve responsiveness.
Normal cancellation abandons late results. The engine watchdog owns runaway handling (§14).

### Arithmetic

Use `craft-ext build` with `simd128` and `use craft_plugin as craft;`. `craft::simd::{F32x4,I32x4,U32x4}`
give four lanes, loads, splats, comparisons, selects and shuffles. Use one pixel per vector for RGBA,
four pixels for scalar planes. Never load a row tail through padding. Mask or finish it scalarly.
For finite lanes `min` and `max` lower to pseudo-min/max with the first operand on ties. Preserve this
rule for signed zero on every target. Relaxed SIMD and implicit fused multiply-add are outside the profile.

Use `craft::math` for versioned scalar and four-lane `exp2`, `log2`, `pow_positive`, `sin_cos` and `sqrt`.
Pin coefficients, range reduction and evaluation order. Require finite inputs in the documented domain.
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
A negotiated `gpu-compute@1` result for a later planning request uses `device.readback` (64 KiB).
Budget its transfer at completion.
There is no synchronous replanning inside a running pass.

### Seek equals play

Under `feedback@1` the host owns immutable image and array history. For example, declare
`plan.history_array::<[f32; 4]>("pool", 4096, Step::hz(60), Initial::Clear)` for a particle stream.
`plan.history_image` uses the image grid. The stream declares a schema, origin, positive rational step,
initial value, checkpoint interval and required lags within `feedback.history` (8 previous outputs).
`history.previous()` reads the most recent completed step. Use `history.at(lag)` for older results.
Wire reads carry positive lags. Before origin use the initial value.
`plan.advance(stream, next)` supplies exactly one replacement of the same layout and size.
Reject current-step reads and missing or duplicate writers. Storage shaders additionally need `gpu-compute@1`.
The host checks that the declared depth covers the greatest requested lag.
A checkpoint saves all required lags and the step's prefix. Guest memory and device handles cannot be history.
For step i compute `Hᵢ = digest(Hᵢ₋₁, i, planᵢ, parametersᵢ, inputsᵢ, path)`. Start with the placement,
stream schema, initial state, origin, clock, grid, quality, seed and package identity. Include all input revisions.
Cache a state only after every output of its step succeeds. Advance exactly once per integer step.

Seek to step n by finding the greatest valid checkpoint ≤n and replaying subsequent steps in order.
A cached state after n also needs its paired output to answer n. Otherwise start strictly earlier.
Evaluate fractional displays against immutable bracketing states or hold as declared. Never advance on a repaint,
shutter sample or cache lookup. Reverse playback uses the same forward replay. An edit at k retires k onward.
A crop cannot advance partial state. Serialize competing advances per prefix and share completed work.

Use `replay.interactive` (32 steps kept) or `replay.offline` (4,096 steps kept). Store checkpoints beyond
that window in the rebuildable project index under §10. The host owns checkpoint writes. Clearing the index
can require replay from origin. Never restart at the seek time. Continue long work in bounded Job units with
progress and cancellation. Persist cursor data through `cx.checkpoint(&cursor)` and read `cx.cursor::<T>()`
on an explicit resume. A document open cannot resume work.
After device loss rebuild from a compatible host snapshot or the origin. Record every path change as a new stream.

## 8. Other Processor domains

### Audio

[Engine §§10–11](engine.md#10-budgets-and-stopping) owns live deadlines, late output, bypass, trap counts,
the advisory meter, flush-to-zero and numerical agreement. Use its one generated event layout and ordering.
Offline render has no block deadline. Never reuse the image tolerance for audio. [SDK §5.9](sdk.md) owns
`Audio` and the bus API. A note input on an effect uses `AudioLayout::note_input()`. A side input on a note
effect uses `AudioLayout::side_input()`.

- `layout` describes ports at build. `prepare` resolves resources, latency and tail off-thread. Pre-grow,
  touch and seal the arena. Pin one instance per placement generation. Swap at a block boundary. Signal state
  stays in that memory. `reset` handles seeks and bypass. `restate` applies saved state at a block boundary.
- `process` consumes planar f32 audio and ordered events, including a possible empty block. Split at seeks and
  loop ends. Apply automation at sample offsets. Control outputs start next block. Reserve releases before
  new notes and track ownership through release. `voices` reports active voices.
- Never allocate, lock, wait, import, grow or enter the GPU queue in `process`. Use `craft::dsp` for fast
  `tanh`, `exp`, `sin`, FFT, partitioned convolution and oversampling. Under `streaming@1`, declare `StreamSlot`
  and use `block.request(slot, page)`. A host loader fills `stream.pool` (one quarter of RAM, at most 8 GiB)
  outside instance memory. `PageState::Ready` permits the read. On `PageState::Pending` fade the voice.
  `asset.bank` indexes preset banks.
- Use guarded desktop execution live and a metered AudioWorklet on web. Native adds one block of latency.
  Keep delay compensation and declared tails in bounce. Only qualified kit workers may run fast offline (§14).

### Geometry, materials, strokes and values

| Kind | Work and invariant |
|---|---|
| `vector.effect`, `vector.generator` | Read or emit bounded `path segments`. Preserve contour offsets, units, affine transform and stable IDs through local edits. Use §9 for robust intersections. A `vector.effect` may emit painted pieces. |
| `mesh.effect` | Indexed positions, normals, UVs and typed attributes with explicit vertex/corner/face domain. Use local f32 around an f64 origin, u32 indices. Validate topology and remaps before replacing a mesh. |
| `cad.feature` | Plan named exact modelling operations in the offered family. Host owns topology history, tolerances and body references. Never rebuild exact solids from preview triangles. |
| `material.node` | Resolve typed ports and each output's inherited dimensions, precision, addressing and seed before planning. Hash all of them. Cook with the same kernels as final maps. |
| `paint.brush` | Stroke smoothing then dab generation, either or both, over ordered sample batches. Host stamps the tip, blends and commits one undo step. Use fixed-step feedback where declared. |
| `motion.modifier` | Batch stable indices, bounds, base values and time. Return per-unit deltas in input order. |
| `table.function` | Pass ranges as typed columns with validity, per-cell errors and shape. Distinguish omitted, empty and zero. Vectorize independent formula calls. Host checks spill shape and conflicts. |
| `expr.function` | Typed argument arrays in, values or typed errors out. Only explicit time and seed. Batch equivalent calls. |

[MaterialCraft](apps/materialcraft.md) resolves `RelativeToInput`, `RelativeToParent` and `Absolute`
per axis. Check signed log₂ offsets before shifts. Quantize at U8, U16, F16 or F32 port boundaries even
when fusing. Preserve independent axis modes. A periodic source wraps lattice indices before hashing.
Test a seam against an unclipped repeated evaluation. First and last pixel centres are one sample apart.

The wire registry fixes these versioned layouts ([D22](decisions.md)).

| Layout | Contract |
|---|---|
| `path segments` | Ordered contours of f64 cubic anchors with in and out handles and anchor kind (corner, smooth or symmetric). One closed flag per contour. Fill rule, document space and stable id per path. Topology revision on the handle. The host converts lines and quadratics to cubics. Reserve f32 verbs for flattened display work |
| `colour values with space tag` | Each value in the array carries its own tag for named working RGB, profiled CMYK, spot ink identity and tint, or grey. A `color.transform` accepts pixels or these values |
| `mesh` | f32 positions around an f64 origin, normals, `mesh.uv` (8 UV sets), u32 indices, typed attributes per vertex, corner or face and optional stable vertex ids |

Use `curves64` for exact f64 lines, arcs, conics and rational splines. Preserve trimmed spline faces until
a requested tessellation tolerance is known. Under `entity@1` include generation with each entity ID.

For `material.node`, use Grey, Colour, Vector2, Vector3, Value, Label, Spline and Mesh.
Vector2 and Vector3 are signed float data. Never apply a colour transform to them.
Label preserves exact `r32uint` identities with nearest sampling, Spline uses `path segments`
and Mesh uses `mesh`. Declare input and parameter dependencies per output. Cook and invalidate only affected
outputs. Volume buffers wait for a fixture.

Run stroke and dab stages in compute. Accept optional tilt. End or cancel on overflow.
A brush carries explicit stroke state, including spacing residual and seed counter across batches.
Only `canvas-read@1` can obtain declared canvas tiles. Order overlapping dabs and expose earlier writes once.
Cancel discards staged changes. Replay from recorded samples, tip digest, source snapshot and seed.
Pure table and expression calls memoize typed arguments. Volatile functions receive the recalc instant
and seed explicitly and skip durable caching. The app owns dependency cycles and pending results.

## 9. Host services

Plan methods on `Graph` lower to §3 nodes. Session code uses `cx.services()` for shared operations and the
direct context methods below. Compute cannot call the host. Return large results by immutable handle and
page them into checked spans. Move long operations to a Job.
Service revisions, resource digests and parameters are dependencies. Count work and staging against the caller.
The costs below exclude output storage. N counts samples, K taps, G glyphs, E edges and J intersections.

| API on plan or session | Where and cost | Contract |
|---|---|---|
| `fft(x, axes, direction, norm)` | CPU/GPU O(N log N) | Complex f32 pairs, power-of-two axes with admitted scratch, inverse scaled by transform length by default. Cache twiddles. |
| `resample(image, grid, filter)`, `rate(audio, from, to, phase)` | CPU/GPU image, CPU audio O(NK) | §4 filters or 64-tap polyphase sinc, rational phase, explicit delay and drain. Preserve channel layout. |
| `convert(x, from, to, intent)` | CPU profile compiler, CPU/GPU O(N) | Tagged images or colour values. Cache matrices, curves and LUTs by profile bytes, intent, black-point rule and revision. |
| `decode_image(file)`, `encode_image(x, spec)` | Codec workers O(decoded work + bytes) | Validate dimensions before allocation. Return orientation, profile and alpha facts. Charge full decode when cropping late. |
| `decode_audio(stream, sample_range)`, `encode_audio(bus, spec)` | Codec workers O(decoded samples + bytes) | Planar f32, priming, sample rate, channels, exact start, padding and final flush. |
| `decode_video(stream, time, planes)`, `encode_video(frames, spec)` | Codec workers or offered hardware, cost of traversed frames | Seek to an earlier sync point, decode through reorder, preserve PTS, DTS, duration, colour and clean aperture. |
| `shape(text, runs, fonts, language)`, `raster(glyphs, transform, grid)` | CPU shaper, CPU/GPU masks, work in runs, glyphs and coverage | Pin fonts, variations, direction, fallback order, features and shaper. Return clusters and advances. Cap G and font work. |
| `boolean(a,b,op,tolerance)`, `offset(paths,d,join)` | CPU, O((E+J) log E) sweep plus curve subdivision | Adaptive exact orientation, bounded intersections, canonical winding and stable remaps. Fail unresolved degeneracy. |
| `flow(a, b)` | CPU/GPU, §4 pyramid | Cache ordered frame pair, grid and solver settings. Confidence travels with motion. |
| `plan.infer(model, inputs)` | CPU SIMD or wgpu, sum of admitted tensor operations | Fixed local model, named layouts, checked output shapes. No network. |
| `random(seed, stream, index)` | Inline CPU/WGSL O(1) | Pure counter sampling. No advancing shared generator. |
| `cx.recognise(raster) -> Vec<Word>` | Session, only where a local recognition model is offered | Return words in reading order with boxes on the raster grid and confidence. Pin model, language and source revision. Split oversized requests into regions. |
| `cx.fonts()` | Session font resolver | Resolve and match faces. Return handles, metrics and glyph outlines. Register validated `asset.font` faces for this session. Pin face digest, variation axes and fallback order. Math layout stays with the plugin. |
| `cx.render(graph) -> RasterSource` | Session, validated Processor graph | Use the same scheduler, input grants, precision and failure rules as a placement. |
| `cx.pixels(target, RenderSpec { region, scale, isolate, trim })` | Session, `media.read` | Return a pinned `RasterSource` or checked chunks. Preserve source coordinates after cropping. |
| `cx.stats(target, StatSpec)` | Session, `media.read` | Compute regional histograms, counts, means, extrema or contrast on the host over pinned versions. Return summaries only. |

### Render and statistics

Pin the node, group, item or region and all evaluation dependencies before the first tile. Resolve isolation
against that snapshot. Scale on the requested grid and trim against evaluated coverage. Keep the resulting
origin and report empty coverage separately. Pin every version in a multi-item request before reducing.
Key by ordered version IDs, regions, colour interpretation and statistic. Use §7 merge order and page summaries
with their region and version. Never combine revisions. Reject stale handles and recheck grants before delivery.
A screen-only `ui.preview(..)` passes no pixels to the entry and needs no media grant.

A `RasterSource` is host-owned, tiled and scoped to that revision. Session code can also write all interiors
through `cx.raster_writer(size, layout)`. Validate exact tile coverage, format and finite values before sealing.
Reject overlaps, holes, cancelled writes or a revision change. Reserve document storage for the finished tiles
and staging space before starting. Charge in-flight tiles under §3 and check `disk.reserve` (leave the smaller
of 5 GiB or 5 % free). New layers, pixel replacement, mask writes and channel creation take the sealed source
by reference. Only inline edit values count toward `draft.bytes` (8 MiB for a Command, View or Tool, 64 MiB
per Job unit). On abort release unpublished content. [Document edits](document-api.md) own commit and undo.

### Codecs

Codecs consume authorized immutable sources or package assets. Plan encoders produce bounded bytes only.
Only a session with a staged sink can publish. Keep the [`io.codec` contract](kinds.md) for incremental
seek, reset, timestamp reorder, channel maps, backpressure and end-of-stream drain. Never treat a short chunk
as EOF. Use the admitted span and charge
decompressed bytes, frames traversed and scratch before delivery. A codec or preview has session setup
followed by pure buffer work.

### Inference service

Any app with a compute context may offer `inference@1`. The contract is `nn.profile` (`craft-nn-1`) and
its fixtures. `plan.infer(model, inputs)` emits `Op::Infer` with the pinned model digest, profile, ordered
named tensor references and declared results. Bind image planes, audio windows or checked typed buffers
by name. Pack and unpack declared axes, channels and types explicitly. Preserve the §2 grid rule at the sink.
A session entry can use `cx.services().infer(model, inputs)` under the same offer and gate.
Both paths use the kit's scheduler and validator. Neither runs on live audio.
A plugin provides the speech model, tokenizer and decoding policy. There is no host speech recognizer.

`asset.model` names a licence, input and output schemas, dimension bounds and a graph with weights.
For `nn.weights` allow `package.member` (256 MiB for an embedded file) or `model.pack` (4 GiB for the
entire separate `.craftmodel`). The user installs a pack like a plugin. Match its content digest, schema,
licence and profile to the package's declaration. A missing pack leaves that consumer unavailable with a
local install action. No download, network, local service, executable operator or plugin device access.

Use [ONNX IR](https://onnx.ai/onnx/repo-docs/IR.html) version 8, default domain opset 17, as the import
format. An embedded `.onnx` must be self-contained. A pack may instead carry a graph and indexed weight
members. Restrict [external data](https://onnx.ai/onnx/repo-docs/ExternalData.html) to exact indexed member
names inside that verified pack. Require offset, length, element alignment, exact byte count and digest.
Resolve from sealed ranges only. Reject paths, aliases, overlapping slices, URLs and unlisted bytes.
Never hand a model loader a directory or let it reopen a name.

### Tensor rules for craft-nn-1

Use the [operator schemas](https://onnx.ai/onnx/operators/) effective at the imported opset, restricted below.
Only these rows are legal. Optional attributes outside this subset must have their schema defaults.
An omitted optional axis uses the schema default. Normalize negative axes against the relevant rank, reject out-of-range
or repeated axes and require permutations to cover the rank. Use dense row-major tensors with fixed rank.
`F` means f32 or f16. `Q` means signed i8. `I` means i32 or i64 indices. `D` means F, Q or I. Repeated type letters
agree within a row unless it gives a conversion. Outputs keep input type and shape unless stated otherwise.
Use finite floats. Check domains and outputs. Round f16 results once per logical node, nearest with ties to even.
Accumulate floating products, sums and normalization in f32. No implicit narrowing, saturation or reassociation
across a stored result. `B` broadcasts trailing axes of equal extent or extent one, padding leading ones.

Declare each dynamic dimension as a shared symbol with inclusive positive minimum, maximum and step.
A value is the minimum plus an integral multiple of the step, within range. Equal symbols bind identically.
Bound batch, image sides, sample and token counts this way. Channels, heads, features, weights, kernel sizes
and ranks are fixed. Shape arguments are constants except where a row explicitly allows inference from input
extents. A scalar has one element. Reject empty axes, unknown extents, data-dependent sizes and unbounded state.
Require the shape proof for the entire declared domain. Narrow the schema if divisibility or equality cannot
be proved. At dispatch substitute actual dimensions and check again before allocation.

For example, a speech encoder can declare input [batch,80,T] with T from 160 to 3,200 samples in
steps of 160 samples. A stride-two convolution with three taps and one sample of padding at each end
yields T/2 positions. Reject an input of 161 samples before binding. These are example model dimensions.

`X` means batch, channels, then one signal axis or two image axes. Apply spatial formulae per axis.
For extent n, kernel k, dilation d, stride s and explicit nonnegative pads l and r, let
`e = 1 + d(k−1)` and `p = floor((n+l+r−e)/s)+1`. Require positive k, d and s. No automatic padding.
Here l and r are the leading and trailing pads.
Convolution uses zero extension and cross-correlation. Pools use unit dilation, floor rounding and at least
one real sample per window. Group count g divides input channels C and output channels M.
Optional convolution bias is F[M]. Bracketed letters in the table denote dimensions.
Constant shape, split, pad, slice and axis input vectors are i64. Structural attributes use the imported schema.
Normalize with `(x − mean) / sqrt(variance + epsilon)` before scale and bias. Use a max-shifted softmax.

| Operator | Admitted tensors, shape and operation | Required fixture assertion |
|---|---|---|
| `Conv` | F X and F[M,C/g,k…] → X with M channels and sides p. Grouped and depthwise allowed. | A dilated depthwise impulse at an asymmetric pad reaches only its own channel and predicted taps. |
| `ConvTranspose` | F X and F[C,M/g,k…] → M channels, sides `(n−1)s+e−l−r+a`, output padding `0 ≤ a < s`. No output shape override. | With stride two, overlap adds and an odd final edge matches the cropped scatter reference. |
| `MaxPool` | F X → sides p, maximum over real taps, values only. | Negative edge windows never acquire padding zero. |
| `AveragePool` | F X → sides p, mean over real taps only. | A constant stays constant in a partial corner window. |
| `GlobalAveragePool` | F X → every spatial axis becomes one. | Unequal channel sums on an odd grid give independent means. |
| `BatchNormalization` | F X with fixed scale, bias, mean and nonnegative variance, each F[C]. Inference only, positive epsilon, one result. | Compare folded and explicit transforms with unequal means and zero variance. |
| `InstanceNormalization` | F X, F[C] scale and bias, positive epsilon. Population moments per batch and channel over space. | Two signals with different offsets normalize independently. |
| `LayerNormalization` | F of positive rank, scale and optional bias of the normalized suffix shape. Normalize from axis to end with positive epsilon and f32 statistics. One result. | A constant suffix gives the bias. A nonconstant suffix uses population variance. |
| `Resize` | F X, fixed positive f32 scales with batch and channel scales one. Sides `floor(n × scale)`. Linear half-pixel with edge replication or nearest asymmetric with floor. | Compare an odd ramp with a manual half-pixel interpolation and nearest index map. |
| `DepthToSpace` | F[N,C,H,W], positive block b dividing channels by b² exactly → F[N,C/b²,Hb,Wb]. DCR or CRD order. | Label every channel and check both permutations for multiple output channels. |
| `SpaceToDepth` | F[N,C,H,W], b divides H and W → F[N,Cb²,H/b,W/b]. | A labelled non-square image round-trips through DCR depth-to-space. |
| `Pad` | F X, constant nonnegative spatial pads, sides n+l+r. Constant scalar, edge or reflect without repeating the edge. Reflection pads smaller than n. | Distinguish reflection from replication on a ramp at both ends. |
| `MatMul` | F[…,M,K] and F[…,K,N] → F[…,M,N] with B on batch prefixes. | Broadcast a singleton head against distinct batches and verify every dot product. |
| `Gemm` | F matrices, optional transpose per operand, aligned inner dimension, optional F bias broadcast into result. Apply finite alpha and beta. | A transposed rectangular weight and row bias give the scaled affine result. |
| `Softmax` | F of positive rank along one axis. Subtract the slice maximum before exponentiation. | Large equal logits give equal probabilities and each slice sums to unity. |
| `Add` | F pair with B. | A channel bias changes only its channel across two batches. |
| `Sub` | F pair with B, left minus right. | A scalar left operand preserves subtraction order. |
| `Mul` | F pair with B. | A singleton spatial mask scales every matching channel. |
| `Div` | F pair with B, nonzero divisor. | Check signed quotients and reject a zero denominator. |
| `Relu` | F elementwise positive part. | Negative and zero inputs become zero and a positive input survives. |
| `LeakyRelu` | F elementwise, fixed finite negative-side slope. | Verify distinct slopes on opposite signs. |
| `Sigmoid` | F elementwise logistic. | Opposite inputs sum to unity and extreme finite inputs stay finite. |
| `Tanh` | F elementwise hyperbolic tangent. | Paired signs give opposite outputs and zero maps to zero. |
| `Erf` | F elementwise error function. | Match reference values on both sides of zero and in the tails. |
| `Exp` | F elementwise exponential. | Zero gives one and a negative input matches the reference. |
| `Log` | Positive F elementwise natural logarithm. | One gives zero and a nonpositive input fails. |
| `Sqrt` | Nonnegative F elementwise square root. | Check zero, a fractional square and rejection of negative input. |
| `Clip` | F, fixed ordered scalar F bounds. | Both outliers clamp and interior values survive. |
| `ReduceMean` | F over fixed nonempty axes. Drop axes or retain as ones. | Reduce nonadjacent axes with both output shapes and compare means. |
| `ReduceSum` | F over fixed nonempty axes. Drop axes or retain as ones. | Compare signed cancellation and independent batch totals. |
| `Reshape` | D, constant i64 shape, zero copies corresponding dimension, a single −1 may infer an exact quotient. Preserve element count and order. | Split a dynamic sequence into heads and reject a remainder. |
| `Transpose` | D, fixed permutation reorders axes. | Swap time and heads then invert and recover identical bits. |
| `Flatten` | D → matrix of products before and from the split axis. Empty product is one. | Split at the leading boundary and verify row order. |
| `Unsqueeze` | D, constant output axes insert singleton dimensions. | Unsorted insertion axes resolve against the output rank. |
| `Squeeze` | D, remove explicit constant singleton axes. | Reject an axis that can grow beyond one. |
| `Concat` | D inputs of equal rank, identical off the join axis. Sum joined extents. | Append distinct key blocks in input order and refuse mismatched heads. |
| `Split` | D on one axis with fixed positive lengths summing to its extent. | Uneven slices concatenate back exactly. |
| `Slice` | D, fixed starts, ends, axes and positive steps. Normalize negative bounds and clip to each extent. Output lengths count selected indices. | A strided suffix of an odd axis selects the expected last index. |
| `Gather` | D of positive rank and I indices. Replace the selected axis with the index shape. Normalize negative indices once. | Repeat a token, address the last row with −1 and reject an out-of-range ID. |
| `Cast` | f16 to f32 or f32 to f16, finite result. | Halfway values round to even and overflow fails. |
| `QuantizeLinear` | f32 → Q, same shape. Round x/scale to nearest even, add zero point and saturate to i8. | Check both saturation ends and signed halfway ties. |
| `DequantizeLinear` | Q → f32, same shape, `(x − zero point) × scale`. | Two channel scales and nonzero zero points give distinct exact reference values. |
| `ArgMax` | F of positive rank → i64 indices along one axis. Drop it or keep as one. First maximum wins. | A tied logit row selects the lowest index on both paths. |

Quantization requires a fixed positive finite f32 scale and explicit i8 zero point. Both are scalars or vectors
matching the same declared axis. Use explicit dequantization before float arithmetic. Charge expanded weights.
Constants are initializers. Reject unlisted operators, extra results, functions, subgraphs and training records.

For a depth, matte or segmentation head, join encoder features to resized decoder features. For denoise and
upscaling, use residual adds and a depth-to-space head. For text recognition, use a spatial encoder then a
sequence of logits. Speech can start with host spectral features and a signal convolution. For either sequence,
gather tokens and positions, project with matrix products and split into heads. Form attention with scaled
query times transposed key, an additive finite mask, softmax and a product with values. Residuals, layer
normalization and a feed-forward block with an error-function activation complete the layer. Pass masks and
positions as inputs. A Job owns bounded decoding steps and explicit key and value tensors between calls.
No hidden state, model loop or implicit truncation. Check the cost of growing context at each step.

### Model validation and admission

1. `craft-ext check` and the installer independently run the same bounded reader and shape checker over the
   actual bytes. Verify the content index, schema, licence declaration, version, sizes and digests before
   decoding arrays. Check a separate pack as its own artifact. Checking the referring plugin alone verifies
   only the reference and declared interface. Report the dependency as unresolved until the pack passes.
2. Limit the graph to `nn.nodes` (16,384 operators). Require unique producers, initialized reads, acyclic
   order, reachable outputs, exact types, known attributes and every shape rule above. Verify constant values
   and checked ranges. Bound decoded counts from remaining input before allocation. Reject malformed lengths,
   duplicate fields, sparse data, overflow and a shape proof that relies on input values. Stream the weight
   check. Preflight rank and shape metadata against available validation memory. Use interval and divisibility
   proofs over the graph instead of enumerating the Cartesian product of dynamic sizes.
3. For each tensor multiply dimension upper bounds by element bytes with checked arithmetic. Apply `nn.tensor`
   (1 GiB per tensor) to each logical tensor, including intermediates and initializers. A large image may
   be a tiled source for bounded model calls. Never use tiling to hide an oversized tensor in one call.
   Derive work from output extents, reduction lengths, taps and batches. Include recomputed overlaps.
4. Compute the maximum simultaneous bytes along the validated schedule. Keep each result through its last
   reader. Include packed and expanded weights while both live, inputs, outputs, alignment, padding, overlap,
   scratch, conversions, validation, copies and pending submissions. Count aliases once. Report weight bytes,
   largest tensor, work and peak RAM and device bytes for CPU and GPU schedules, including the minimum legal
   tile and the declared maximum shape. Label estimates with backend and tile assumptions. Neither check nor
   install executes the model or package. Recompute for the actual backend, shapes and concurrency at admission.
5. Reserve both pools using §3. A backend must bound private workspace too. If a full pass cannot fit, try
   legal tiles, then the permitted CPU path. Refuse with required and free bytes when neither fits.
   `nn.time` uses the caller's `call.elapsed` (250 ms for preview, 15 s for offline Processors, 5 s for ordinary
   Providers or Commands, 50 ms for per-keystroke Providers and 60 s per Job unit). Include queue-independent
   staging and validation. A slow preview returns pending or offers a Job. No tile resets a deadline.
   Check cancellation between tiles and decoding steps. Publish only complete validated results.

### Tiling and agreement

Declare tensor axis meanings, range, channel order, colour conversion, padding, output scale and coordinate
origin in the model schema. The host walks backwards from disjoint output interiors. For a convolution interval
`[a,b)` request `[as−l,(b−1)s−l+e)`. Compose these dependencies through strides, dilation, transposed kernels,
resampling and branches. Union skips, align starts to the full grid's stride and shuffle phase, and extend only
at real boundaries. The host fetches overlap, preserves global positional indices and discards halo outputs.
For example, two successive unit-stride three-tap convolutions with centred padding need two extra samples
on each side. Require the same result for odd edge tiles and a single full call.

A global statistic requires a shared reduction. For attention split queries only with all corresponding keys,
values, positions and mask columns available. Keep softmax over the entire key axis. Never normalize tiles
independently. Where the host cannot prove equivalence, run the full dependency or refuse. Windowing a long
recording is legal only when the declared model semantics specify those windows and how to join the results.

Use the GPU when qualified and admitted. Every offer includes the deterministic CPU fallback. Select before execution,
record profile, model, implementation, precision and backend in the key and receipt, and pin through export.
If the device fails, discard unfinished work. A retry on CPU starts from pinned inputs under a new key and
the path-change rule in §12. No silent switch during a run. Compare against the CPU reference after the
specified rounding, including f16. Require exact shapes, quantized values, indices
and discrete decisions. Any failed fixture disqualifies that backend for the profile.

Use §12's `compute.agreement` (maximum normalized error 0.001, RMS 0.0001) for every float tensor.
Each table row requires a versioned, independently calculated fixture with input bytes, attributes, expected
type, dimensions and values or refusal. Exercise each allowed precision and mode, both dynamic ends and an
invalid shape. Run through import, CPU, GPU and every legal tiled path. A new operator requires a new profile
and fixtures. For an app offer, also require a representative end-to-end model on the app's real inputs.
Include a depth or segmentation head, matte, denoiser, upscaler, speech recognizer and text recognizer in
the kit corpus. Check masks and token IDs as well as intermediate float outputs.

Leave the tensor execution library to the build. Compare candidate libraries and kit kernels on the same
image encoder and decoder, tiled super-resolution, signal encoder and masked text decoder. Include cold load,
warm latency, throughput, peak RAM and device bytes, transfers, cancellation and device loss on desktop and web.
Exclude candidates that fail fixtures, isolation, bounded workspace or CPU fallback. Among passing choices
prefer the lowest worst-case warm latency at the same admitted memory, with cold load as the tie-breaker.

### Repeatable seeds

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

Apply §3 to outstanding work. Evict cold unpinned results before shrinking concurrency. Never evict a live
loan. Keep frame ownership with the app. The app may impose a lower limit. Stream or skip oversized results.

For session storage use `cx.store(Scope::Project)`, `Scope::Library` or `Scope::User` as appropriate.
`.cache()` uses `store.cache` (1 GiB per package, at most 5 % of free disk). It is always evictable.
`.index()` uses `store.index` (256 MiB per package per project or library) or `store.index.user` (256 MiB
per package per app profile). The user can raise either. Declare expected size and whether the index is
rebuildable. Show quota and Clear. Never silently evict an index.
The store inherits sensitivity. Declare people-derived data, keep it only in the scoped store, clear it with
that scope and release it only through a reviewed action. Clearing checkpoints affects cost alone.

Stage new cache entries privately under the request generation. Publish only complete, validated results after
a final cancellation and grant check. Commit disk data by verified temporary write and atomic index replacement.
Abort drops provisional outputs. An earlier successful step can survive a later failed seek. Failed lookups,
fallback pictures and failure memos never satisfy a successful result key.

## 11. One frame

1. Snapshot the app request, intent, occurrence, slot, time mapping, parameters, cancellation generation and grants.
   Resolve the pinned manifest and path. Read the static description. Bind and plan on a worker.
2. Resolve probes, validate, compute fingerprints and check coverage in app and node caches. On a miss request
   only outstanding needs through the adapter. Return pending on unfinished decode. Release workers while waiting.
3. Lower compatible adjacent pointwise operations within the admitted program budget.
   Fold eligible resampling into a consumer as in `gpu.rs`. Preserve operation order,
   edge semantics, stores that round, colour barriers, fan-out and observable intermediate results.
4. Within the recorded placement choose resident storage, plan transfers, infer tiles backwards and allocate
   transient slots by last use. Share identical dependencies. A global reduction separates two waves of tiles.
5. Schedule ready work by live brush and visible playhead, then adjacent frames, offline work and speculative
   caches. Age queued offline requests to prevent starvation. Audio has separate reserved execution.
   Bound per-module checkouts by ready workers and memory. Adapt batch size to measured completion times.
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
`e = abs(actual−reference) / max(1,abs(reference))`. Apply `compute.agreement` (maximum e 0.001 and RMS e 0.0001)
per plane and frame, including alpha, or per float tensor for inference.
Require exact IDs, branch decisions affecting topology and event offsets.
Test long feedback sequences too. A path exceeding tolerance cannot claim that profile.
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
  `call.overruns` (3 consecutive budget overruns) pauses the entry. Cancellation abandons the frame.
- Final stops on execution, budget, capability and device failures. Only `Missing`, `Off` or `Denied` can use
  a slot's explicit `Warn` policy. List every substitution in the export result. Default to `Stop`.
  Derived output always stops on failure. Cancelled exports discard staged work.
- For live audio follow [engine §§10–11](engine.md#10-budgets-and-stopping). Offline bounce stops on faults.

## 14. Performance contract

Measure the following paths separately using [engine copy accounting](engine.md). Compare the same inputs,
quality, implementation, device and pinned workers. Record initialization, latency distributions, physical
device traffic, padding, waits and peak bytes. A resident edge can still be expensive. The
[study](research/engine-perf.md) suggests comparison cases. All release evidence remains to be collected.

| Path | Qualification comparison |
|---|---|
| Graph | Match the built-in pass trace and work. Require no extra pixel copies on resident edges. Include plan creation and validation separately. |
| Shader | Compare with the trusted equivalent, including guards and output validation. Separate first compile, creation and first draw. Keep compilation away from the UI and render threads. |
| Kernel | Compare native, guarded, fast, browser and replay on gain, glow, blur, LUT, gather, power and noisy scalar selections. Separate dispatch, warm allocation, loan copies and end-to-end latency. |
| Native | Compare the same body with and without helper exchange, wake and output validation. Include the [native bands](native.md) cases. |
| Inference | Use §9's model bench. Record time per output tile or token, including overlap, packing and transfer. |
| Scale | Separate cold compile, mapped module, first instance, warm checkout, open and first evaluation. Require zero guest execution on open. |
| Interruption | Measure cancellation during tile work and in-flight dispatch. Separate guarded, memory-touching and register-only runaways. |
| Audio | Use the roadmap DSP bench and §8. Compare native and portable EQ, convolution and synthesis with compensation, under load and offline. Require no callback allocations. |

Retain the following proposed qualification thresholds from the [engine study](research/engine-perf.md).
Use ratios of elapsed time to the matched trusted or native baseline. They govern qualification, never
per-call admission. Use the copy definitions in [engine §8](engine.md#8-buffers).

| Proposed limit | Value |
|---|---|
| `bench.plan` | 1 ms warm interactive planning and validation for a full graph, excluding probe execution |
| `bench.shader` | 1.10× with guards and output checks, no resident pixel readback |
| `bench.fast` | 1.15× median and 1.30× each for SIMD, 1.50× for comparable scalar SDK operations |
| `bench.guarded` | 2× in-cache SIMD and 1.5× DSP for blocks of at least 64 frames |
| `bench.browser` | 1.5× native for SIMD on matching machines |
| `bench.start` | 1 s/MB cold compile on four cores, 1 ms cached load plus digest check, 50 µs first instance, 100 ns bare call |
| `bench.open` | 50 ms warm plugin work for 30 modules and 200 placements |
| `bench.stop` | CPU p95 cancellation 10 ms, memory-touching fast loop 1 ms after watchdog on qualified platforms, guarded control within three configured ticks outside live audio |
| `bench.copies` | Desktop added payload copies per edge 0 for direct or same instance, 1 for keeper or different instance, 2 for isolated input and output together. Web per direction 2 to app memory, 1 to GPU staging, 0 for resident shaders. Native 0 direct frozen, 1 for output snapshot, 2 for private input and output together. |

Enable fast Wasmtime on a platform only after its memory-protection stop test passes there.
Only kit-owned workers running pixel tiles or offline audio may use it. Use guarded Wasmtime for every other
desktop Wasm call, including every thread the kit does not own and every call on an unqualified platform.
For a stuck fast call the watchdog protects linear memory. The next memory access traps. A register-only loop
cannot trap this way. Park its worker at idle priority, replace the worker and turn off the plugin. A second
such loop moves the package to the guarded engine permanently. Abandon the result, quarantine the instance
and keep resources charged until actual exit. Never lend it again. GPU work also lacks a hard interruption guarantee.

## 15. Qualification suite

Use `bench.repetitions` (at least 31 paired interleaved repetitions) in release mode on the same pinned core or adapter.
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
   duplicate writes and conflicting storage. Exercise every loop guard on every pixel. Record submission duration.
   Inject device loss and late fences. Verify no success receipt or stale texture.
7. Render DSP with 1, 32, 64, 128, 256, 512 and irregular splits. Compare bounce including tails, automation,
   note ownership and compensation. Compare subnormal cost, overload, seeks and bypass.
   Run eight tracks of ten inserts for ten minutes at 64 frames. Require zero underruns on reference systems.
8. Test 200 placements, cold and warm, including a serial chain and independent branches. Assert bounded
   checkouts, shared pipelines, cancellation fairness, cache isolation and a miss after changing any key field.
9. Force two register-only loops in the same package across re-enablement. Check worker priority, replacement,
   retained charges, initial disable and permanent guarded selection after the second loop. Check memory-access
   traps separately and assert guarded selection on app-owned workers.
10. Bind core fragment, compute-only, draw-only and combined fixtures against each extension set. Reject a
    storage-only bypass. Check zero intermediate readbacks, two transfers for GPU to CPU to GPU and one more
    for a CPU sink. Run the fragment fixture on a web profile with no compute support.
11. Reuse a cached probe, then change its input. Require a miss and a new plan. Reject excess probe rounds and a
    saved-slot grid change. Follow a named plane by reference and invalidate it after a placement data edit.

12. Change the selection epoch, mask revision, source stage, mosaic phase and spot order separately. Require
    a cache miss each time. Refuse a profile that loses an ink. Exercise transparent endpoints, missing sides,
    woven fields and the exact end of a transition.
13. Split an analysed clip, slip it, retime it and relink. Check the stamp and plan-visible reason at each
    step. Read an unaligned range spanning pages. Refuse out-of-range bytes, wrong installation and stale
    commit. Cancel a raster write after its last tile and verify no document mutation.
14. Exhaust local samples, then use a distant anchor. Check repeated atlas times, reversed maps, sound windows
    straddling a sample and an unauthorized layer. Reorder nested children while animating a published field.
    Reject recursion through a retime and charge all descendants to their parent.
15. Replay particle history after eviction, device loss and clearing the project index. Compare all retained
    lags to uninterrupted playback. Test rotated and mirrored tangent frames without a draw offer.
16. Apply every §9 fixture at each advertised precision. Reject a cyclic graph, oversized tensor, bad pack
    digest and an external location outside the pack at both gates. Compare predicted and observed peaks.
    Force a CPU admission, a refusal on both paths and a lost device mid-tile. Check that no partial tensor
    or stale statistics escape.

## 16. Eight worked entries

These recipes trace the data and expected results. For complete Rust entries see [SDK examples](sdk-examples.md).
Each fragment below uses the enclosing trait's typed arguments from [SDK §5](sdk.md).

### Multiscale glow · graph

Start with §3's Bloom. For a soft knee of width 0.3, implement §4's piecewise highlights rule. Blur at a
quarter, one and four times the authored radius. Tint the wide tail with a diagonal matrix. Add a horizontal
streak of length six times the radius. Weight core, middle, tail and streak by 0.35, 0.35, 0.2 and 0.1.
Apply `add_light` once. A zero gain must return the original associated colour. Check the wide halo across
tile boundaries and clip to the slot only at the end.

### Grain and halation · graph and `film.wgsl`

Change the grain seed once per local frame. Keep it fixed across subframes and tile cuts.
The fragment adds warm scatter from halo luminance and centred noise times coverage. Raise alpha to cover
new emission. The transparent margin outside the halo must stay clear.

```rust
let src = g.read(inputs.source);
let halo = g.blur(g.highlights(src, 0.75), cx.px(9.0));
let image = g.shader(shader!("film"))
    .input(src, Sampling::Point)
    .input(halo, Sampling::Point)
    .set("local_frame", cx.frame() as u32)
    .run();
g.output(image)
```

### Particle fountain · storage feedback and `fountain.wgsl`

Register a raster generator with `type Ext = (Req<Feedback>, Req<GpuCompute>)`. Use §7's `history_array`
of 4,096 XY and velocity records, initially clear. At 60 steps/s add gravity times the step to velocity,
then advance position by the updated velocity times the step. For a first spawn or a particle below the
frame, seed the new velocity from the placement, step and record index. Write one next record per invocation.
Advance the array once and render discs from that result with `sprites` in stable index order. Hold between
steps. Check a direct seek against playback. A planned indexed draw with depth would also require `draw@1`.

### Optical-flow retime · service and Wasm

Declare `time_map` and obtain the source brackets with `Temporal::around`. Return the first image for an exact
hit. Bind local frames with `Temporal::at` and distant brackets with `plan.anchor(input, time)`. Compute flow
in both directions. Register a tile kernel with `k.tile("warp", warp)`. Give each image 33 px reach for
32 px displacement and a bilinear neighbour. Both flow reads are pointwise.

```rust
let ab = g.flow(a, b);
let ba = g.flow(b, a);
let reach = Reach::uniform(33.0);
g.output(g.kernel("warp")
    .input(a, reach)
    .input(b, reach)
    .input(ab, Reach::None)
    .input(ba, Reach::None)
    .args(&near.weight)
    .run())
```

Read the weight t through `cx.args::<f32>()`. Clamp each motion component to the stated displacement.
Sample the first image at p − t × forward and the second at p − (1−t) × backward. Mix with weight t.
Blend from the unwarped dissolve to that result by the smaller confidence. Test unequal source intervals.

### Green key with spill suppression · `key.wgsl`

Register `Plugin::new().effect("key", Key).output("matte", Plane::Coverage)` with `Req<Outputs>`.
Use a core fragment with generated colour and coverage fields in that order. In straight RGB subtract the
larger of red and blue from green and take the positive part. Multiply input alpha by one minus a smooth ramp
of that excess. Remove 85 % of the excess from green. Reassociate with the new alpha. The coverage port must
equal the colour target's alpha exactly.

```rust
let [image, matte] = g.shader(shader!("key"))
    .input(g.read(inputs.source), Sampling::Point)
    .targets(2)
    .run_all();
g.named_output("matte", matte);
g.output(image)
```

### Median denoiser · SIMD kernel

Register `k.tile("median", median)` and use a one-pixel reach. For each destination load the nine neighbours
with `get` into RGBA vectors. Sort each lane by compare-exchange in fixed row order. Write the middle vector
to the destination row. Outside the input use transparent black. A lone bright pixel on a clear grid vanishes.
If the median alpha is zero, at least five samples had zero colour and each colour median must also be zero.

### Periodic material noise · graph

A `MaterialNode` declares a `Socket::Grey` height output. Start with a periodic gradient field of eight cells
on each axis. Double the lattice and period together for five octaves and halve the weight each time.
Wrap integer coordinates before hashing with `cx.seed()`. Deliver with `g.output_to(ports.height, field)`.
Invalidate on grid or seed changes. Compare with an unclipped repeat as in §8.

### Biquad equaliser · audio kernel

Use `Plugin::new().audio_effect("eq", Eq::default)`. Implement `Entry` with a wet parameter and `Audio` with
`AudioLayout::effect()`. In `prepare`, reject rates where the centre frequency reaches Nyquist. Reserve wet
values for `cx.max_frames()` and a pair of delay values per channel. For a peak at 1 kHz, Q of one and gain
of +6 dB, take A = 10^(6/40), w = 2π × 1 kHz divided by the sample rate and h = sin(w)/2.
Divide the numerator `(1+hA, −2cos(w), 1−hA)` and denominator `(1+h/A, −2cos(w), 1−h/A)` by `1+h/A`.
Return `Prepared { latency: 0, tail: Tail::Infinite }`.

In `process`, fill the reserved wet track and borrow `block.io(Port::MAIN)`. For each sample x compute
`y = b0 x + z0`, then `z0 = b1 x − a1 y + z1` and `z1 = b2 x − a2 y`. Write `x + wet × (y − x)`.
Return `Status::Continue`. Clear both delays on `reset`. Compare the impulse response for irregular splits,
including an empty block, and check dry output at zero wet.

## Open

- Which desktop builds can ship the software Vulkan adapter and pass the same shader qualification suite?
  Keep the software offer disabled on each platform until that test passes.
