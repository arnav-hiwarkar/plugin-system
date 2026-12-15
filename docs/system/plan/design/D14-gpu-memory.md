# D14 · GPU, memory and performance routes

> **Integrator note (Fable, 15 December 2026).** Task C2, Sol 6.2 High. Recorded as delivered. All 43 repository-
> qualified citations resolve at the pins (mechanical check). Every number is being recomputed by the independent
> performance checker (PQ1); until that returns, treat the figures as the author's arithmetic. Verdicts returned: D13f
> fits **on paper, only as a revisioned host kernel** (144,428,400 device image visits against a cap of 268,435,456);
> X3 **revise** (delete `Op::LayerAtlas` only after ordinary resolved reads and a revisioned packer pass the sparse
> sprite test). Nothing was measured.

15 December 2026 · task C2 · draft, not reviewed. Inputs are RULES, D01/D03/D04/D13a, the spine, compute,
limits, decisions, W09, M2 and BM1 at plugins-home 919f5175d62d, plus the editor and kit pins below.

**Scope.** A small, extensible, permissioned, Wasmtime-first SDK for original equivalents of the full range
of After Effects, Premiere Pro and Photoshop workflows. Design EC, FC and PC native changes and adapters
together. Optimize measured native-relative cost. Guest networking and distribution are outside scope.

**Observation · provenance.** HEADs verified: EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb, craft-libs
51a9d4eea55d, kit 7c9c70be34e1. Home HEAD was 66db6e5300b1. Home chapter citations use 919f5175d62d.
The kit pin has only ext-core and ext-store (plugins-craft-extensions/Cargo.toml:1). Its historical GPU source
is at 68bd8c3e27f5, cited explicitly. D10 is open at the pin. A3-O2 and the eleven-plane figure are inputs from
the task brief. All new results here are source observations, arithmetic, inferences or proposals.

## A · D13f · five pictures and real motion compensation

**Observation.** The charge covers all lowered device image reads in one placement evaluation, including halos,
repeated taps, validation and transitive work. Retiling preserves the total budget. The cap is 268,435,456 = 2^28.
It bounds image demand independently of allocation and submission count. The earliest checked compute chapter
states the number without calibration (plugins-home at 20eb875, docs/system/compute.md:285). It equals four full
8192² reads, or permits eight 7680×4320 reads (265,420,800) with 3,014,656 visits left. The ninth reaches
298,598,400. That is a scale interpretation. No measured watchdog, latency or bandwidth provenance was found
for the number. Limits explicitly calls these unmeasured design defaults. Keep the cap. See
plugins-home/docs/system/limits.md:6,10,111,122 and
plugins-home/docs/system/compute.md:425,431.

**Proposal · D14-T1.** Five exact authorized frames t−2 through t+2 on the same full grid and working color space.
Each is opaque RGBA16F with RGB exactly q/256, integer q in [−1024,1024]. Canonicalize output zero. This defines
a bounded original filter whose direct, shared and CPU implementations produce identical output bits. General
RGBA16F, longer reach and fractional warp are separate profiles. Bind one declared resolved stage, admit only
single contributors already resolved to these pixels, require all temporal neighbors, and clamp spatial taps
on the global grid. An authorized hold may legitimately alias inputs.

1. For each of four non-center pictures, find a displacement δ in [−1,1]² per output pixel. Minimize the sum
   of five absolute R-code differences on the center plus four axial neighbors, compared with t's cross.
   Try (0,0) first, then lexicographic (dy,dx). First minimizer wins. Center δ is zero.
2. In chronological order gather a 3×3 patch around p+δ. Spatial weights are [[1,2,1],[2,8,2],[1,2,3]].
   Temporal weights are [1,2,4,2,1]. Include a tap iff its R code differs from the undisplaced t center
   by ≤64. Accumulate weighted RGB integers and surviving weight. Divide with signed nearest-even integer
   rounding, then store q/256 and alpha 1 in half.
3. The R-dependent motion search and rejection use the actual images. Even with all taps accepted the
   spatial kernel is non-separable (upper-left minor 1×8−2×2 = 4).

**Derivation.** Motion SAD ≤5×2048 = 10,240. Spatial weight sum is 22 and temporal sum is 10, so the denominator
is in [32,220] and |numerator| ≤220×1024 = 225,280. Every admitted q/256 is exactly representable in half.
Use the same arithmetic in all three lowerings. No float accumulation order or sampler interpolation enters.

**Derivation · lowered ledger.** N=3840×2160=8,294,400. Bound visits without cache hits. Inputs for this schedule
are exact CPU-backed planes. Add any actual upstream device work to the same placement ticket.

| Operation | Calculation | Device image visits |
|---|---|---:|
| Direct 45-tap gather alone | 5×9×N | 373,248,000 |
| Direct search plus gather | (5 + 4×9×5 + 45)×N | 1,907,712,000 |
| Shared preload, five pictures | (3840/8)×(2160/8)×5×12² | 93,312,000 |
| Input buffer→texture copies, included conservatively | 5×(3840+4×15)×(2160+4×9) | 42,822,000 |
| Private output→raw mapped staging | N | 8,294,400 |
| Required raw-bit output check | CPU reads N while assembling | 0 |
| Conservative total | 93,312,000 + 42,822,000 + 8,294,400 | 144,428,400 |
| Stress allowance for extra input/output scans | Add 42,822,000 + 8,294,400 | 195,544,800 |

The direct search ledger reuses the t cross in registers. Even the gather alone exceeds the cap by
104,812,544. Shared headroom is 124,007,056 visits, or 72,890,656 with the extra scans. Preload counts
both workgroup overlap and repeated clamped edge loads. Tile upload overlap is charged again at both
axes. Motion search uses the same preload with no separate flow image. Validate input during staging.
For a CPU sink validate all stored output half words while copying from the mapped buffer, after the
fence. Device-only validation needs a separate qualified usage and expanded ledger.

**Proposal · smallest host remedy.** The author shader profile forbids shared variables and barriers
(plugins-home/docs/system/compute.md:771,778). Add one revisioned trusted host-kernel lowering with CPU
twin. Use 8×8 workgroups. Cooperatively load five 12×12 patches into disjoint workgroup addresses, then
take a single uniform barrier before any lane reads. Assign preload strides of 64, so each lane loads at
most ceil(720/64)=12 texels. After the barrier, per lane there are 4×9×5 SAD terms and exactly
45 gather terms. The host can unroll these fixed extents. Charge this structure separately from
the image ledger and qualify the emitted IR. Every valid lane unconditionally writes one private
output. Prove initialization and checked footprints. Local accesses still count as work along with address
arithmetic, branches, weighted sums and synchronization. Workgroup loads are separate from the device
image reads specified in compute.md:431. If reviewers interpret the cap as charging each shared-array
lookup as an image visit, explicitly settle that clause before offering this route. Under that reading
even the 45 gather taps alone fail. Keep the cap and the ban on author-supplied shared WGSL.

**Derivation · backing and transfers.** Stage 256² interiors with two-pixel halos, 15×9 tiles. The
last row is 112 px, divisible by eight. Workgroup scratch is 5×12²×16=11,520 B (0.010986 MiB), 64 lanes.
Check the device's actual storage, binding and format limits. One reusable slot takes one submission
per tile with five input copies, a dispatch and an output copy, and holds one fence at a time.
The largest dispatch is 32×32 groups. Five sampled inputs, one write target and 135 submissions
are within the published shape limits. Only apply this schedule after checking device features.

- Five 260² half textures = 2,704,000 B (2.578735 MiB); output = 524,288 B (0.5 MiB).
- Five padded upload buffers = 5×260×2304 = 2,995,200 B (2.856445 MiB), rows 2080 rounded to 2304.
  Mapped output = 256×2048 = 524,288 B (0.5 MiB). Uniform slot = 256 B (0.000244 MiB).
- Total for 13 named device-side backings, conservatively including staging, is 6,748,032 B
  (6.435425 MiB) before actual backend padding or shadow buffers. Reuse only after fence retirement.
- Useful input transfers are 42,822,000×8 = 342,576,000 B (326.705933 MiB). Output transfers are
  8,294,400×8 = 66,355,200 B (63.28125 MiB). These are cumulative without row padding.
- One CPU fill per uploaded input tile and one CPU output assembly per output tile. Validation shares
  that traversal. Five host inputs and a private output are 398,131,200 B (379.6875 MiB). Plan-instance
  maximum, decoder surfaces, other jobs and retirement are separate charges.
- Matched CPU fallback uses the same resolved inputs, tie rules, clamped coordinates and rounding.
  No GPU transfer or guest pixel copy. Scratch is 11,520 B per worker if it uses the same preload.
  With one worker peak payload is 398,142,720 B (379.698486 MiB). A direct scalar CPU reference can
  read the planes in place. CPU admission and deadline still apply; bind a qualified variant explicitly.

**Independent pixel fixture · required before offer.** A reviewer implements a direct per-pixel
CPU oracle from the equations without the tile planner. Use a 19×17 grid and set
R_f(x,y)=7(x−dx_f)+9(y−dy_f) in q codes, with displacements in temporal order
[(−1,1),(0,−1),(0,0),(1,0),(1,−1)]. All pixels ≥2 px from edges must recover these offsets.
G and B carry moving asymmetric impulses, signed samples and distinct time labels.
For an analytic control set R=B=0 everywhere; put one G impulse q=220 in the first picture at
offset (+1,+1) from an interior pixel. Zero motion wins every tie; expected center G is 3/256.
Move it to (−1,−1) and expect 1/256. Keep alpha at 1. Compare all half bits on both the odd image
and seeded UHD, with shuffled tile order, alternate tile shapes, edges, seam impulses, motion ties,
gates at ±64 and ±65, positive and negative rounding ties. Replace a neighbor by a wrong time or
stage at unchanged dimensions. Revoke after submission, poison an unwritten output and force a late
fence. Require correct coverage and refusal of stale or invalid results, with no successful cache entry.

**D13f verdict.** The trusted tiled GPU schedule fits its paper budget at unchanged quality within
this profile. Guest WGSL alone cannot express this lowering at the pin. The direct shader fails
admission. Wide/fractional motion, different plane domains and expanded contributor sets need
their own equivalent lowering and ledger. A qualified CPU variant can be selected explicitly.
The artist sees the placement, unavailable route or domain, failing limit and requested/available
amounts. There is no app, timing or pixel-equivalence test result from this paper pass.

## B · Pipeline placement, copy edges and memory

**Proposal · route ticket.** Graph carries typed host kernel+revision, shader a packaged
member+interface, Wasm and native CPU a named bounded method. All bind at the same native slots.
Resolve stage, revision, time, region, layout and authority before taking leases. A lease may feed
multiple scoped consumers. Guest never receives a native device. Reserve a plan instance when needed,
retire before admitting pixel workers where lifetimes exclude one another, and record actual routing.

### Where the four routes enter

**EC · observation and proposed wiring.** Put the CPU graph, Wasm and helper in the layer/effect-space
CPU slot. Put the device graph and validated shader in GpuFx after footage interpretation and before
placement. Bind before choosing the speculative walk. Keep native mask, integer-depth quantization,
style, offset and color behavior. Require resident is set on the isolated arm (matte or Preserve
Transparency). On CPU need there it declines and can restart on original CPU pixels. Non-isolated
mix can download, run a CPU step and upload. Cover/align can blit textures. On cold
FootagePicture.conversion the uploader makes one CPU clone for conversion and then uploads it;
an unconverted miss avoids that clone, and a hit does neither. GPU download is one staging transfer
plus one mapped-host copy. Native GPU is 32F. Legacy ABI 1 makes four CPU pixel movements (serialize,
write, read, deserialize); ABI 2 names current/prev/next. Wire both walks, preview cache, CPU writer
and GPU YUV queue, including alternate renditions.
plugins-effectcraft/crates/render/src/pipeline.rs:32,795,1210;
plugins-effectcraft/crates/gpu/src/walk.rs:94,105,297,337,364,385;
plugins-effectcraft/crates/gpu/src/effects.rs:189,212,223;
plugins-effectcraft/crates/gpu/src/context.rs:1781,1806,2272,2343;
plugins-effectcraft/crates/plugin/src/wasm.rs:163,203;
plugins-effectcraft/crates/export/src/pipeline.rs:925,941.

**FC · observation and proposed wiring.** CPU graph, Wasm and helper go after base_layer in item_layer_ex
before Motion/opacity and track blend. Device graph and shader enter the GPU chain via push_item before
shortcuts and native lookup. Transitions need the real two endpoints at each sequence walk; binding
must precede fallback. Eligible clips can import resident NV12; unsupported color transforms or temporal
interpolation can force the CPU path. A CPU-rendered clip wraps its vector as a frame and then uploads
for GPU composition. The direct RGBA8 writer skips finish. GPU export reads back once into staging
and materializes once into owned CPU bytes, half accumulator to float for the float branch or RGBA8
for the direct branch. FramePlan::Image can already contain CPU pixels, including a float clone on
return. GPU export owns its context; viewer textures have no default cross-device lease. Qualify
CPU, float and direct byte writer paths separately.
plugins-filmcraft/crates/render/src/lib.rs:598,677,761;
plugins-filmcraft/crates/render/src/plan.rs:245,527,598,669;
plugins-filmcraft/crates/gpu/src/lib.rs:639,1435,1473,1557,1592;
plugins-filmcraft/crates/gpu/src/export_renderer.rs:120,153,181;
plugins-filmcraft/crates/export/src/pipeline.rs:288,350;
plugins-filmcraft/crates/export/src/job.rs:796.

**PC · observation and proposed wiring.** CPU graph, Wasm and helper enter private Apply/Smart Filter
bands before selection settlement. GPU graph/shader enter the relevant live layer stage before
page-cell composition, or feed it receipted CPU tiles. All live flatten/write paths need the same
decision. Old wasmi bands decode floats and clone orig_full, copy into and out of Wasm, produce
cropped/selection-blended floats, encode and merge by tile copy. Three same-layout movements through
the clone/runtime per input band plus tile merges. Decode, encode and mask blend are transformed writes.
Native GPU has prefix/cell copies and presents without CPU readback. GPU composition used by a CPU
sink stages chunks and widens into float bands. Canvas format is size-dependent (can use 8-bit display
backing for large high-bit documents). Preserve straight native samples, profiles, channels, selection,
off-canvas extents and undo independently of display.
plugins-photocraft/crates/plugins/src/apply.rs:105,143,167,226;
plugins-photocraft/crates/plugins/src/runtime.rs:43,301;
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:161,242;
plugins-photocraft/crates/compose/src/render.rs:250;
plugins-photocraft/crates/gpu/src/lib.rs:18; plugins-photocraft/crates/gpu/src/cells.rs:281,311;
plugins-photocraft/crates/gpu/src/context.rs:91,384; plugins-photocraft/crates/gpu/src/readback.rs:156,276,316;
plugins-photocraft/crates/ui-egui/src/canvas/gpu_canvas.rs:951,1013,1050.

### Transfer and backing schedule

**Derivation · copy counts per output at the slot.** Let n=1 or 5 distinct inputs. Count host payload
moves separately from device transfers, transformed writes, validation scans and same-device blits.
Whole composite counts depend on active layers, hits, source format, writer and retries. These are
defined schedules with specified crossings. See plugins-home/docs/system/engine.md:1441 and
plugins-home/docs/system/compute.md:902.

- Graph, CPU→CPU or same-device→same-device: zero boundary moves or crossings with compatible direct
  leases. Count actual intermediate writes and blits. A residency change costs the relevant crossing.
- Shader, CPU→CPU: n uploads and one readback, plus n CPU upload fills and one mapped→owned move
  with separate staging and result. Same device→same device: zero bulk crossings and pixel boundary
  copies when usages match. Count raw-bit validation (possible output→buffer blit) and status read.
- Wasm, CPU→CPU: n+1 movements (2 or 6 with full spans, more bytes with overlapped tiles) when inputs
  are already host-backed and output needs an owned copy. Direct producer fill or synchronous output
  loan removes its corresponding move. Device→device: n readbacks + one upload, with n mapped→linear
  moves and one linear→upload fill. Add any runner mapping and bridge copy actually required.
- Native helper, CPU→CPU on proposed Mac path: n disposable input copies plus one private snapshot;
  remove input moves only with direct producer fill, and output only with qualified immutable handoff.
  Device→device adds n readbacks + one upload and any separate bridge staging. Shared mapping counts
  once per physical backing. A mapping and guest linear memory are distinct unless the lease proves alias.
- Applying to apps: EC mixed CPU step pays one readback and one upload per crossed image, with the
  mapped copy and staging fill. Its isolated CPU restart avoids that readback but can discard GPU work
  and still upload its result. FC CPU-clip→GPU has one upload per such clip and GPU export adds one
  output readback and one CPU materialization. PC CPU filter→GPU canvas uploads changed pages.
  GPU filter→document requires one band readback per output band and a mapped materialization.

**Derivation · named backing.** MiB = bytes/1,048,576. Let H=3840×2160×8=66,355,200 B (63.28125 MiB),
F=2H=132,710,400 B (126.5625 MiB), S=16384²×8=2,147,483,648 B (2048 MiB; PC dense native RGBA U16).
The same byte count for half and U16 does not establish equivalent samples. PC beyond RGBA adds channel
planes, selection, ICC work and history. For Wasm the default color loan is 32F. Half is an internal
profile or requires an explicitly admitted compatible layout (plugins-home/docs/system/compute.md:58).

- **UHD 16F single.** CPU graph uses 2H=132,710,400 B (126.5625 MiB). A device graph/shader has the
  same two planes; with an H validation buffer it uses 3H=199,065,600 B (189.84375 MiB), leaving
  69,369,856 B (66.15625 MiB) of default new device allocation. One example Wasm schedule retains
  2H host and reserves a 128 MiB worker, 266,928,128 B (254.5625 MiB) with 32F tile spans inside it.
- **UHD 16F five.** CPU graph uses 6H=398,131,200 B (379.6875 MiB) before scratch. A cold shader with
  6H new is over by 129,695,744 B (123.6875 MiB). Already resident inputs can cost zero new allocation
  but remain in peak device accounting. D14-T1 uses reusable tiles. Wasm keeps 6H host and reserves a
  128 MiB worker, 532,348,928 B (507.6875 MiB) before staging and other owners.
- **UHD 32F five / whole.** CPU graph uses 6F=796,262,400 B (759.375 MiB) before scratch. Whole device
  equivalent is also 6F before validation and fails cold default. Two F of new device backing take
  265,420,800 B (253.125 MiB), leaving 3,014,656 B (2.875 MiB); a third full-size validator fails.
  Whole guest pixel payload and actual instance reserve follow below.
- **PC 16K RGBA U16.** Dense CPU source+private result cost 2S=4,294,967,296 B (4096 MiB) before scratch.
  Two full planes exceed even the 2 GiB declared device ceiling if cold. One 16384² device read reaches
  the visit cap alone; another full traversal for output validation fails even with memory available.
  One Wasm worker + 2S = 4,429,185,024 B (4224 MiB); use exact 256² tiles for local operations, with
  two 1,048,576 B (1 MiB) 32F spans inside the reserve before halo and scratch. Whole guest loan fails.
- **Native helper across these profiles.** Add maps and private allowance to host planes of the same
  schedule. A local 256² 32F call with no halo has two 1 MiB mappings, and one optional separate 1 MiB
  snapshot. Example declared 32 MiB private helper reserve gives 35 MiB = 36,700,160 B including maps
  and snapshot. Snapshot written directly into private destination needs no third band backing.
  Five whole 32F inputs plus output alone occupy 6F and exceed the helper's default 512 MiB.

**Derivation · cold single-frame example.** With one H input upload and one H output readback on disjoint
staging buffers at peak, there are two host planes, two textures and two staging backings. Host payload
is 2H=132,710,400 B (126.5625 MiB), and the device reservation including both stages is
4H=265,420,800 B (253.125 MiB). Combined 6H=398,131,200 B (379.6875 MiB). At width 3840 the
half row, 30,720 B, is already 256-byte aligned. A separate fifth H for device-side validation
would fail the new allocation default. Use mapped output validation for a CPU sink, or a bounded
device validator with an explicitly priced backing. A resident shader can avoid both bulk stages.

**Derivation · whole-frame custody (A3-O2).** Five host inputs plus six linear spans in one backing
give 11F=1,459,814,400 B (1,392.1875 MiB) in six allocations. It is the peak if downstream consumes
validated output synchronously before loan release, or one source backing actually retires before
private host output allocation. With all five host inputs and an owned output, 12F=1,592,524,800 B
(1,518.75 MiB) across seven allocations. Set a conditional 768 MiB declared worker maximum
(805,306,368 B), leaving 9,043,968 B (8.625 MiB) above the six spans for control, heap, padding and
stack. Reserve totals become 1,468,858,368 B (1,400.8125 MiB) and 1,601,568,768 B (1,527.375 MiB).
The reserve replaces 6F; it does not add the same pages twice. Add runner mappings, concurrently
live plan instance, runtime data, decoder, other outputs and history.

**Derivation · PC bands.** Compose targets 8,388,608 pixels per band. At 16,384 wide this is 512 rows
and one float band at 134,217,728 B (128 MiB). Two such bands fill 256 MiB before scratch. One such
band fills the 128 MiB default Wasm instance before heap. Use tighter bands/tiles where semantically
legal. Two 256² 32F textures plus two staging allocations total 4,194,304 B (4 MiB). With CPU source
and private output, 4,299,161,600 B (4100 MiB) is the combined named payload before compositor, caches
or history. Budget any resident extra output verification. One full RGBA32F conversion backing alone
is 4,294,967,296 B (4096 MiB). A dense destructive edit can dirty every tile despite COW. A streaming
writer may avoid a second whole document surface when exact disjoint ranges enter private durable
storage and the writer publishes atomically.

**Proposal · retirement.** Count distinct backing IDs, including input, output, retirement, stage,
history and decode backing, then reserve complete schedule before allocating. Retire t−2 after its
last actual reader once no outstanding preview, export, prefix, decode/cache owner or fence can
retain it. In serial export release by t publication if those readers are gone. Keep t−1…t+2, acquire
t+3, then start the next output. Writer-held t and prefetched t+3 can add two H to the nominal six,
for 530,841,600 B (506.25 MiB). Until fences signal and mapped ownership ends, cancellation only
closes delivery. Release published output after consumer drain and recheck authority and target
before cache insertion or handoff. Count cumulative new allocations and reserved device peak
separately. Reuse retired backing rather than allocating an identically sized replacement per tile.

### Independent recomputation of D13a

**Derivation.** D13a's four 32F payload estimates reproduce (plugins-home/docs/system/plan/design/D13a-temporal.md:183).

- CPU graph: 6F+2×256²×16 = 798,359,552 B (761.375 MiB), one reusable pair of intermediates.
- Resident shader: 6F=796,262,400 B (759.375 MiB), with no extra validation or conversion backing.
- Cold shader: 6 host + 6 device + 1 reusable transfer plane = 13F=1,725,235,200 B (1,645.3125 MiB).
  At half this is 862,617,600 B (822.65625 MiB). A single transfer backing requires verified
  direction-compatible reuse or a schedule that proves direction-specific buffers never overlap.
- Tiled Wasm: 16×(5×272²+256²)=6,967,296 B (6.64453125 MiB). Add 6F for 803,229,696 B
  (766.01953125 MiB). 15×9=135 tiles. With one 128 MiB worker maximum in place of the loan
  payload this becomes 930,480,128 B (887.375 MiB), before non-linear-memory costs.

**Inference.** The sums are correct for named payload. The rows omit decoder and original formats,
temporal brackets/prefix expansion, actual instance maxima, runner mappings, padding, color conversions,
coverage/finite validation, writer/cache/history retention, and retiring work. The advice below the
table names some of these but does not reserve them. Five resolved needs can reference more than five
backings. Keep read-only validation, decoder work and staging in the cost even when they share a copy.

### Shader guard, refusal and D10

**Observation · candidate author surface.** A packaged WGSL member supplies a declared typed interface,
bounded control and parameters. Host code generates the stage and bindings. Naga parses and validates
source and final transformed IR with all flags and only admitted capabilities. Admit core fragments,
compute/storage with gpu-compute@1, and host-owned geometry plumbing with draw@1. Limits: 256 KiB/module,
64 functions, depth 32, 32,768 IR expressions, 64 KiB private storage/invocation. Per pass: at most 8
sampled textures including tables, 8 samplers, 4 write targets, 16 KiB uniforms, 4 author storage
buffers with the extension. Default 4096 loop body entries and 65,536 weighted operations per invocation.
One sample tap costs 16 operations. Count all reachable calls, loops/continuing blocks, repeated taps,
filter and mip support, overdraw and validation. Generated accessors enforce the footprint before
translation or edge handling. Require exact nonoverlapping views. Deny authored bindings, raw sampling
and stores, shared variables, barriers, atomics, escaping pointers and diagnostic suppression.
Completion takes a fence, status, validity checks on raw stored words, and a current generation.
plugins-home/docs/system/compute.md:713,725,752,771,796; plugins-home/docs/system/limits.md:311.

**Inference · soundness.** Naga/WGSL yields typed IR and profile checks. The kit must establish
authorization, static expanded resource costs, spatial access and a private result independently.
The device watchdog, complete coverage, numerical domain and output intent need other evidence.
Finite outputs can still be wrong. Cancellation can close admission and publication, while submitted
GPU work can remain live. The Wasmtime limiter cannot account for embedder allocations.
Public references accessed 15 December 2026:
[WGSL barriers and uniformity](https://www.w3.org/TR/WGSL/#sync-builtin-functions),
[Naga Validator](https://wgpu.rs/doc/naga/valid/struct.Validator.html),
[WebGPU limits](https://www.w3.org/TR/webgpu/#limits),
[Wasmtime ResourceLimiter](https://docs.wasmtime.dev/api/wasmtime/trait.ResourceLimiter.html).

**Observation · historical kit.** plugin-wgpu borrows the app device via Recorder, uses fixed RGBA32F,
prelude bindings with two sampled image inputs per compute pass, host kernels, scratch/draws and
pipeline caching. It rewrites Naga loops with an aggregate private counter capped at 1<<20 plus a
4-byte mapped flag. The caller checks the flag and can disable a capped digest. Vertex-reachable
functions lack flag writes, and preview can have a pending check after showing the frame. The rewrite
breaks the current loop but does not establish static expanded work, declared per-output spatial
footprints, aggregate validated tap cost or raw-bit coverage before publication. Historical CPU fallback
needs its own logic. Retain the recorder shape as evidence, with a stricter guard and ABI for API 4.
All following paths are plugins-craft-extensions at 68bd8c3e27f5.
crates/plugin-wgpu/src/lib.rs:19,38,79,112,182; crates/plugin-wgpu/src/prelude.rs:1,12;
crates/plugin-wgpu/src/run.rs:47,83,167; crates/plugin-wgpu/src/guard.rs:11,96,135,193,205,256.

**Proposal · refusal visible before publication.**

- Default span is 64 MiB (67,108,864 B), declared whole ≤1 GiB. Default Processor reserve is 128 MiB
  (134,217,728 B), helper cap 512 MiB, CPU pool RAM/4 clamped to 1–16 GiB subject to lower offers.
  Whole UHD 32F first fails at 132,710,400 > 67,108,864 B. Six spans then fail the instance default.
  PC's historical 512 MiB wasmi cap does not set the new Processor default. PC whole U16 exceeds the
  declared span ceiling. Show needed and offered bytes with the placement, and suggest tiles or an
  admitted alternative only when equivalent. If a requested overlap can fit later within the deadline,
  show “Waiting for render memory”; impossible admission shows “Over budget.”
- GPU new allocation defaults to 256 MiB (268,435,456 B), with a declared ceiling up to 2 GiB subject
  to half adapter budget, current reservations and actual availability. Report device vs host shortage
  and separate texel/dispatch/capability failures. Cold whole PC first fails allocation; with previously
  resident input, a full shader plus trusted full-device validation can still fail its visit budget.
- An absent temporal stage, plane, required precision or qualified runtime route shows “Unavailable”
  and names the missing requirement. A compiler failure names the WGSL member and location. A footprint
  or validation failure names the violated check. On device loss report “GPU render interrupted”; on
  revocation show “Permission revoked.” Keep the last permitted result marked stale where applicable,
  or show a placeholder if no valid result may be displayed. Do not credit a substitute as success.
- Refuse any affected live writer before final publication and name the placement. Destructive apply
  leaves the original pixels. A late or cancelled job leaves no partial output. A valid saved frozen
  result stays usable under the explicit route in D04.
  plugins-home/docs/system/limits.md:46,97,111; plugins-home/docs/system/plan/design/D04-contract.md:21,65.

**Inference · residency and fusion.** Both are options the design must qualify, with the need decided
per native control. A single matched warm pass might meet p95 with ordinary copies. W09's three-pass CPU
graph took 26,932,785 ns vs 11,367,143 ns fused (2.369×). To reach 1.10× needs ≤12,503,857.3 ns,
a reduction of at least 14,428,927.7 ns. Planning alone was 9.004 ns. W09's staged copies were 24.116%
of the guarded kernel by paired median. M2 decode was 1.393× or 2.142× by content. These are historical
microbenchmarks. They establish neither a lease speedup nor editor p95. Preserve exact rounding, format,
authority, dependencies and output settlement when fusing. Predeclare BM1 end-to-end controls; measure
native versus equivalent host graph with fusion and lease toggled independently. Demand through verified
consumption p95 ≤1.10× plus the preview deadline is the proposed D10 target. Record cold start separately,
actual crossings, waits, peak bytes, quality, dropped frames and cancellation. Use matched producers,
consumers, builds, target and device. Qualify the custom routes separately.
plugins-home/docs/system/plan/work/W09-runtime.md:65,105,121;
plugins-home/docs/system/plan/work/M2-runtime.md:18,24;
plugins-home/docs/system/plan/work/BM1-benchmarks.md:27,116,126;
plugins-home/docs/system/plan/design/D04-contract.md:97.

## C · X3 · replace a wire tag with a host packing kernel

**Verdict · revise.** Remove the unshipped Op::LayerAtlas tag after the generic replacement demonstrates
ordered per-cell demand and resident leases through packing and draw. Preserve temporal.atlas as an SDK
convenience, offer discovery and quotas. Use ordinary resolved reads and a revisioned host packing kernel
with a typed cell map, precise cell bounds, per-cell sampling and edge rules, duplicate logical cells and
deduplication of actual reads only when scope and identity agree. Cost every expansion, halo and destination
mapping. Carry the full dependency receipt into cache and retain the backing through the final fence.
Keep D82's other consumers on the existing time map, anchors, 32 local samples and ordered clip Jobs.
No tag migration is implied for historical files or for any released protocol.

**Observed consumers · pin audit.** Home sources below are under plugins-home/docs/system. Line
references to the old kit use its archived pin, while app source uses each clean HEAD listed above.

- **Wire/API and conformance.** decisions.md:101; compute.md:307,328; kinds.md:398,1738; limits.md:136,415;
  sdk.md:380,994,1061; adapter.md:797,1275; revision-2.md:60; migration.md:330,471,548;
  plan/design/D03-astra.md:180; plan/design/D03-merge.md:25,59. Round-trip order, duplicate inputs, exact
  per-cell read footprint and dimensions, no 33rd time and no 5th distant anchor. Lower into the existing
  host-kernel family. Update normative references and preserve lineage of prior evidence.
  Seed existing checks from compute.md:1736, needs/GAPS.md:448, needs/CONTRADICTIONS.md:198,226 and
  needs/checks/ae-render.md:154,310,329.
- **EC atlas and sprites.** apps/effectcraft.md:168,533,703,891,986,1025,1120,1121,1250,
  needs/ae-render.md:1129 and needs/checks/effectcraft-workflows.md:134. Flare/sprite uses
  AE001/AE016 in plan/joins/effectcraft.tsv:2,17, plan/work/F1-acceptance.md:121 and
  plan/work/R2-effectcraft-review.md:44. Historical join lineage at effectcraft.tsv:2,17 within F1/N1 and
  PX15–PX19 work directories, R2-effectcraft-review.tsv:2, W05-effectcraft-join.tsv:17. Compare actual
  sprite IDs, cell geometry, stage, frame order and scoped inputs, with duplicated frames and overrides.
- **FC clip atlas.** apps/filmcraft.md:147,501,502,519,832,910,1050,1053,1055. Run reversed and held clips
  with repeated source IDs and distinct slot times. Time maps, crop analysis and ordered Jobs do not need
  a packed image; their readiness needs the actual referenced time/stage receipts.
- **Other D82 dependencies.** decisions.md:149,150; compute.md:6; persistence.md:6; document-api.md:5;
  kinds.md:1429; migration.md:780,781; apps/effectcraft.md:987,1130,1133,1140;
  apps/anicraft.md:558; apps/figcraft.md:550; apps/lightcraft.md:469; apps/photocraft.md:531;
  apps/vectorcraft.md:441; plan/design/D03-astra.md:212. Test that temporal anchors, source mapping,
  replay checkpoints and analysis still bind without packing. video/pr.md:137 and video/scene-inputs.md:53
  refuse a fifth distant donor. video/sapphire-time.md:59 and video/sapphire.md:126 still place 64/100
  times outside the quota. AniCraft's game-atlas delivery (apps/anicraft.md:672,689) needs persisted part
  IDs/pivots/transforms, a delivery format rather than a live D82 texture.
- **Contact sheets.** plan/work/AP4-second-sources/summary.md:23 and its effectcraft.tsv:8 (NK007).
  One source range is expressible as ordered cells. Multiple layer occurrences require separate permitted
  reads and a stable ordered selection; editable variable lists require a binding offer independent of
  temporal packing. Compare selected order and missing permission with PC's native custom list:
  plugins-photocraft/crates/engine-core/src/cmd/automate_cmds.rs:999,1029.
- **ID mattes and per-layer AOVs.** apps/effectcraft.md:553,895,1042,1141 uses D80 exact aux reads.
  Require exact plane/occurrence/stage and native isolation, preserving ID bits, manifests, validity,
  rank, depth and coverage. Challenge with two IDs that collide under half, and mismatched rank or view.
  Reject isolation that cannot reproduce recomposition. Packing RGBA color cannot replace typed AOV
  bindings. Observe plugins-effectcraft/crates/effects/src/channel3d.rs:571,670 and
  plugins-effectcraft/crates/render/src/disk_cache.rs:1888. PC EXR part selection is independent:
  plugins-photocraft/crates/engine-core/src/cmd/exr_cmds.rs:30,44.
- **Old code.** No dedicated tag or atlas symbol in pinned EC, FC, PC, craft-libs or kit, or archived
  kit 68bd8c3e27f5. That archive has Plan::source_at and time-layer input slots with distinct reads.
  See plugins-craft-extensions at 68bd8c3e27f5, crates/plugin-sdk/src/wire.rs:1338,
  crates/plugin-host/tests/it/main.rs:3587 and crates/plugin-wgpu/src/run.rs:204.
  Old EC peer reads and clocks are at plugins-effectcraft/crates/render/src/fx_host.rs:70,112
  and FC temporal reads at plugins-filmcraft/crates/render/src/vfx.rs:122.

**Deciding case.** Draw with an ordered sprite sheet at times [A,B,A] and a sparse crop. Bind one layer
and stage, with mask values animated so B differs from A. Exercise opposite cell edges with mip/filter
reach. Exclude one A cell from demand. A request for an unauthorized different stage must fail.
Derive exact input/tile demand from the consumer's per-cell footprint. Compare with a direct per-sprite
reference and record which device tiles remain resident across packing and draw. Repeat with two
time identities sharing a decoded picture, a revoke between resolve and submit, and one tap crossing
a cell boundary. A correct-pixel route that materializes the full atlas or forces a readback fails
the residency test. For example, fully packing 32 UHD half cells would itself take
32H=2,123,366,400 B (2025 MiB) before any inputs. Three demanded 256² half tiles instead take
3×256²×8=1,572,864 B (1.5 MiB), before halo, validation and cell metadata. The resident schedule
must be demonstrably partial rather than simply allocating the full definition behind a view.
Retain the old tag until the generic route can state and pass this case.

## Gaps and deciding tests

- **D14-T1 · exact bounded GPU temporal filter.** First failure is author shader validation (SDK
  operation) and native stage/identity offer (host change). L1 trusted lowering with CPU twin in EC/FC.
  Exit on exact fixture, read ledger and retirement test. Artist sees unavailable before qualification.
  PC temporal offer, general WGSL reuse and GPU speed remain unqualified.
- **D14-T2 · wider or fractional motion.** First failure is lack of a costed equivalent footprint
  within the device cap (SDK operation). L1+ bind a separate finite profile, compare against direct
  spatial reference and prove static visit bound before considering amendment. Artist sees unoffered
  motion/precision profile. Wider search remains unsupported here.
- **D14-T3 · historical numeric cap provenance.** First failure is absence of calibration (missing
  information). D10 sweep actual supported devices under matching load and verify deadline/retirement
  alongside the cap. Artist sees the effective visit limit. 2^28 remains the cap.
- **D14-M1 · whole-frame custom.** First fails span, then simultaneous instance/pool (policy/hardware).
  L1+ explicit UHD declaration plus preservation and overlap test. PC uses matched local tiles or needs
  a separate out-of-core native offer. Artist sees exact budget shortage. Global PC still route withheld.
- **D14-M2 · overlap retirement.** First fails complete app backing and reader receipts (host change).
  L1 exercise decode/runner/preview/writer overlap and delayed fences. Assert refund only after last
  reference and recovery afterward. May lower concurrency or wait/refuse with the relevant resource.
- **D14-R1 · every writer.** First fails native shortcuts/caches that may bypass the binding (host
  change). L1 exercise every D04 sink with changed pixels, revoke and a failed readback; demand a receipt
  from the real consumer. Artist sees named placement and export refusal. Unqualified sinks stay closed.
- **D14-R2 · warm ≤1.10× and deadline.** First fails absence of matched app timing (missing information).
  D10 test matched sink and quality with four fusion/lease permutations. The artist never gets a silent
  low-quality output. No near-native claim pending real measurements.
- **D14-R3 · signed runner/helper.** First fails qualified signed target and mapping/cancel receipt
  (policy/hardware). Foundation/L1 run signed Mac runner and helper separately; show no stale exposure
  after reap and exact validated output. Route remains unavailable on an unqualified host.
- **D14-X3 · remove tag.** First fails generic proof of sparse ordered demand/residency (SDK operation).
  L1 pass sprite fixture plus contact-sheet order and exact ID controls before schema freeze. Preserve
  tag pending qualification. Show missing ordered binding/AOV explicitly if it cannot be resolved.

**Requested investigations**

1. Can EC and FC resolve five exact permitted planes without substitution or hidden contributor expansion?
   Delivery and cost depend on it. Inputs D13a, app pins and D14-T1. Exit with ordered receipts, exact CPU/GPU
   outputs from preview and writers, and rejection of a wrong bracket. Suggested model Sol High.
2. Can generic pack retain sparse sprite demand and resident tile leases? X3 depends on this result.
   Inputs D82, D03, sprite and contact-sheet traces and deciding case. Exit with exact pixels, seams,
   no unauthorized lookup and counted backing retirement. Suggested model Opus High.
3. Which lease/fusion combinations satisfy D10? Inputs BM1, W09 and each native consumer here. Exit with
   matched p95 and preview cutoff, byte counters and cancellation data from four independently toggled
   combinations; compare exact pixel coverage. Suggested model Astra High.
4. Which Mac targets admit the bounded GPU path and signed Wasmtime runner? Inputs D04, app pins, actual
   adapter features and T1 schedule. Exit with observed mapping/fence lifetimes, capability and budget
   sweeps, and a device-feature refusal. Suggested model Sol High.
