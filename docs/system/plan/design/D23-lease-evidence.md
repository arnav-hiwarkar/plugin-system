# D23 · Lease evidence at the writer hand-off

> **Integrator note (Fable, 15 December 2026).** Task D23, Sol 6.2 High, last written about 07:08 UTC. An independent
> challenge of D21's cost model and of D20 at delivery; source reading and arithmetic only. Verdict: split by route. A
> checked lease can replace two full digests for writers the host fully controls; two digests stay for first
> qualification and for hand-offs where the buffer is visible and writable; platform encoders prove only which surface
> was submitted. Its 4 microsecond figure is an estimate. It reports that all three editors must withhold delivery of
> a saved result today. Astra answers for D21.

15 December 2026 · Task D23 · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb.
Contract 7c1762d. This is an independent challenge, not a lead position; source reading and arithmetic only.

## Finding

Split by route. A trusted, immutable **terminal** allocation can establish which views the registered consumer took, if
that consumer constructs the arguments from the lease and independently checks their association to the sealed demand.
The source lease alone cannot do this. Keep two exact terminal observations for first qualification and for CPU-visible
boundaries where an independently committed image can be substituted or mutated. Withhold internal-plane credit on RGB
hardware encode. File identity, packet/timing reconciliation, structure and D20 eligibility remain separate
obligations. None of the pinned paths implements the proposed D23 receipt.

D04 captures demand and authority before execution and rechecks before hand-off. D13a supplies occurrence, clock,
ordered contributors, stage, exact ROI/halo and last-use rules. D19 separates durable placement and adoption from
ephemeral leases. D10 and QUALITY require matched native controls and route-specific proof. The trace covers
host-visible storage from the final picture through consumption. Driver internals are opaque.

## Citation audit

Checked all 60 distinct editor file:line anchors in D21. Three locate a different operation from the one they are used
to support. The underlying behavior has another source anchor in each case.

- plugins-effectcraft/crates/export/src/encode.rs:406 locates the first-batch comment, and supports first-batch
  timing. The inline attribution to the actual H.264 slice hand-off belongs at
  plugins-effectcraft/crates/export/src/encode.rs:170 and plugins-effectcraft/crates/export/src/encode.rs:174.
- plugins-photocraft/crates/io/src/lib.rs:1378 invokes the scoped interrupt callback. Preview preparation and
  save routing are at plugins-photocraft/crates/io/src/lib.rs:1437, and full-size rendering starts after
  plugins-photocraft/crates/io/src/lib.rs:1515.
- plugins-photocraft/crates/compose/src/content.rs:286 is an emptiness test on the surface. Actual composition
  reads the materialized smart surface at plugins-photocraft/crates/compose/src/content.rs:82 and
  plugins-photocraft/crates/doc/src/lib.rs:877.

Other anchors support their claims directly or in context (21 EffectCraft, 22 FilmCraft, 17 PhotoCraft). Two
qualifications outside the citation count matter. FilmCraft's standard H.264 retry normally **overwrites** its own
index in the same encoder map before re-encoding because the parallel collection has joined. The stale-hit fixture
needs a late/substituted value or a path that omits the write. FilmCraft's ordinary second pass makes a fresh map, and
its jobs have distinct encoder instances. These are defenses in the pin, not evidence of a cross-pass or cross-job
misencode. D21 also leaves hardware RGB entry points, several codecs and flat export forks out of its pin observations.
Those are coverage omissions, independent of line accuracy.

## EffectCraft writer routes

**Queue and render boundary.** Detached `Work.items` contains ordered item groups and output module/path pairs. The
worker uses its project snapshot, a chosen renderer and a renderer cache per backend, shared as configured across
modules. Compositor-native layer/prefix/footage caches select by render keys, including time/stage and source, rather
than output ticket. Cache producers insert/evict independently of export. Cx selects frame time from the item index,
then crops/resizes and applies channel, matte, depth/quantization and dither choices. Parallel owned frame vectors are
positional in requested index order. Deferred rendering waits for its pass readbacks. The render and `Beside` encode
pools schedule work, and do not establish pixel identity.
- plugins-effectcraft/crates/render/src/cache.rs:792

**H.264.** Ordinary image → owned RGBA8 → separate Y/U/V byte Vecs in `Yuv420::Planes`. The direct branch requires
RGB/progressive/8-bpc/same-size/no crop, resize or deferred route. The accelerator renders a `GpuImage`; its working
texture pool is keyed by dimensions with an encoder-owner subpool and an open-encoder release watermark. The encoder is
the writer while recording. Reuse across ordered work or after submission depends on the pool's ownership and
retirement rules. The pool's discard generation prevents pre-discard textures returning. That generation is different
from the proposed per-write generation.
- plugins-effectcraft/crates/export/src/pipeline.rs:889
- plugins-effectcraft/crates/gpu/src/context.rs:219

`comp_frame_yuv420` takes the texture, passes dimensions/background via a per-dispatch uniform, and binds a fresh
packed `yuv420 out` storage buffer. Compute writes limited BT.709 Y then U then V, even height and width divisible by
eight. The same command copies to fresh `yuv420 staging`; submit, wait/map and copy mapped bytes into owned `Vec<u8>`,
then retire the map/staging. Readback tracking uses a device-local ticket plus the submission, with
failure/cancellation settlement. This staging buffer has no size-keyed free-list in `yuv::record`. On unavailable
direct conversion, the renderer supplies a new ordinary frame. A failed direct attempt contributes no accepted planes.
`Pixels::Yuv420` selects packed or planar views, `p.slices` forms actual strided `YuvFrame` arguments, and `try_encode`
takes those at index-derived PTS. No app-level hardware encoder on this path. CPU-owned inputs release after
synchronous consume; delayed packets drain separately. The graphics device is used for composition/conversion,
including the packed readback.
- plugins-effectcraft/crates/gpu/src/yuv.rs:80
- plugins-effectcraft/crates/gpu/src/yuv.rs:146
- plugins-effectcraft/crates/export/src/encode.rs:170

**Other MOV/MP4.** ProRes creates fresh `Frame` with 10-bit-in-u16 Y/Cb/Cr (422/444), optionally A, filled on the
encode thread then borrowed by `enc.encode`. HEVC and AV1 reuse per-instance u16 `Planes`, fill 4:2:0 on each call,
then borrow the views in `encode`; the next call may overwrite the vectors. Raw Uncompressed creates an output packet
Vec with aligned rows, RGB order or alpha-first ARGB. All routes hold first/current and next `Vec<Pixels>` in batch
order with positional indices, pending packets before opening the mux, then packet Vecs through write. Mux assigns
tracks, durations and composition offsets, flushes delayed packets, finalizes, and flushes seekable `Out::File` or
`Out::Mem`. The latter is a cursor and ends at a void sink callback. Destination routing keys by resolved module/path
and quota; neither the file length nor callback proves where the final bytes landed.
- plugins-effectcraft/crates/export/src/encode.rs:264
- plugins-effectcraft/crates/export/src/hevc_av1.rs:49
- plugins-effectcraft/crates/export/src/hevc_av1.rs:100
- plugins-effectcraft/crates/export/src/hevc_av1.rs:158
- plugins-effectcraft/crates/export/src/uncompressed.rs:75

**WebM and GIF.** VP9 holds an ordered RGBA batch. Synchronous per-picture conversion creates distinct YUV triplets for
color and optional alpha-as-luma, consumed by two persistent encoders in a Rayon join. Index gives millisecond time.
Encoded `Vec<Frame>` keyed by track/time feeds a cluster Vec, then the file; audio adds separate blocks; seek
backpatches segment size. AV1 WebM uses its own ordered RGBA batches, AV1 reusable planes, ready packet `Block`s by
timestamp and a short-lived cluster Vec, then flush/backpatch. GIF workers convert nondithered RGBA to owned
`PreparedFrame`s (palette/indexed picture), ordered by batch index; `AnimationWriter::write_prepared_frame` consumes
each with cumulative rounded delay. The encoder writes directly to the job's Out. Encoded blocks/prepared frame storage
drops after consumption.
- plugins-effectcraft/crates/export/src/webm.rs:320
- plugins-effectcraft/crates/export/src/webm_av1.rs:43
- plugins-effectcraft/crates/export/src/lib.rs:535

**Sequences and immediate PNG.** Sequence workers hold frame Image plus converted data per retained ordinal. EXR builds
linear float RGBA (premultiplied, matted RGB or coverage), then the EXR writer selects half/float and scanline
compression. JPEG strips to RGB; PNG/TIFF/Targa pass RGBA8, RGB8 or grey to their writers (TIFF seeks). Per-worker
encoded cursor Vec → numbered/path-routed Out → `write_all`/finish. The existing file check precedes rendering;
filename existence gives zero consumption evidence. The immediate Save Frame branch holds local Image, converted RGBA8
over composition background or straight, PNG Vec, then `Session::write_output`. Its queue flag sends a one-frame item
through the queue route.
- plugins-effectcraft/crates/export/src/lib.rs:376
- plugins-effectcraft/crates/export/src/lib.rs:429
- plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273

**Layered file.** `isolate` renders a full Image and a Vec of per-layer Images by composition, time and visible
LayerId, using a cloned project with solo and normalized opacity/blend. PSD crops to alpha bounds, converts to straight
pixels in per-layer Vecs, reverses layer order in `WDoc`, stores opacity/mode and the full composite, then serializes
to bytes. EXR linearizes and splits full and isolated Images into planar Float32 channels; name set/suffix map
disambiguate the channel names. The channels are sorted for EXR, serialized into a cursor, then both commands write
returned Vecs. Storage lasts through model conversion and serializer consumption. The edited isolation graph can change
appearance, so seal each target and verify editable recomposition separately.
- plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50
- plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:169

**Proxy.** Create Proxy queues a Draft/scale module (movie or sequence). The worker publishes an outcome and the
session drains an `ItemUpdate` queue to a local `(item id,path)` list. `post_render_action` looks up the current queue
item, probes the file/first sequence member, sets its current composition proxy. The queue worker holds the old project
while attachment reads the live one. Check the original composition and closure revision, member identities,
range/scale and Draft role at attach. A correct baked file can still be an incorrect attachment.
- plugins-effectcraft/crates/engine/src/cmd/proxy.rs:172
- plugins-effectcraft/crates/engine/src/render_queue.rs:857
- plugins-effectcraft/crates/engine/src/render_queue.rs:945

## FilmCraft writer routes

**Common movie producer.** The queued project Arc, sequence and range feed `Pipeline`. CPU Image or GPU float Image
passes placement/resizing, overlays, color/output signal and alpha choice in `finish`. Float output carries RGB32F and
may also need RGBA8 for alpha. Direct GPU RGBA8 checks geometry/length, then applies the byte limiter, bypassing
`finish`. The GPU renderer works from a per-frame plan and prepared operands. Pooled renderer supplies device-local
accum/backdrop/output/transition textures keyed by size and an upload map keyed by buffer identity/dimensions, which
retains source backing. Export workers checkout a renderer from a mutex free list and return it after each frame; a
failed pool can retire to CPU. Separate staging slots are capacity-keyed, reused after successful unmap, dropped on
failure. The direct shader returns owned compact RGBA8; float readback decodes f16 into f32 Image storage from the
length-keyed pool. `finish` explicitly recycles that storage after color/alpha conversion (CPU or GPU parent). Bind the
actual finished or limited parent and its ordered source reads.
- plugins-filmcraft/crates/engine/src/export_tools.rs:565
- plugins-filmcraft/crates/export/src/pipeline.rs:67
- plugins-filmcraft/crates/export/src/pipeline.rs:350
- plugins-filmcraft/crates/gpu/src/lib.rs:87
- plugins-filmcraft/crates/frame/src/pool.rs:108

`render_batch` workers produce ordered Vec of RGBA8/float pairs; `Ahead` owns an optional next Vec keyed by first
frame; a Rayon scope returns an overlap slot, joined before the caller advances. Audio pending can prevent reaching
video encode after preparations. Encode wraps each pair without a copy in `EncoderFrame` with index `f - f0 + k`.
Software H.264 workers write fresh Y/U/V Vecs to encoder-local `ready`, indexed only by frame index, even in an
eventually pending render batch. Consumption removes that index and purges older keys, uses the tuple on length match,
or converts synchronously into the encoder's mutable reusable y/u/v. High 10 skips preparation, rewrites reusable
y16/u16/v16 and calls `encode16`. The 8-bit route calls `try_encode` on the chosen views. First pass drains and
transfers statistics to a fresh encoder, resetting index; delivery queues and mux must exclude analysis. Replace the
map with prepared planes in the owned batch frame where feasible; retaining a lookup requires the full identity check
specified below.
- plugins-filmcraft/crates/export/src/job.rs:607
- plugins-filmcraft/crates/export/src/job.rs:685
- plugins-filmcraft/crates/export/src/encoders.rs:438
- plugins-filmcraft/crates/export/src/encoders.rs:476

**Other software.** MJPEG converts RGBA8 to a local RGB Vec consumed by the shared 4:4:4 JPEG encoder. ProRes and DNx
use per-call `Frame`-owned 10-bit u16 Y/Cb/Cr, with A on qualifying ProRes, then synchronous `enc.encode`. DNx rescales
to coded depth internally. APV creates an owned 444/4444, 422 or luma-only Frame; for luma only it reuses `cb422/cr422`
scratch, which never supplies the codec input. Its `encode_raw_au` consumes the Frame and yields one packet. No
substitute map in these call sites.
- plugins-filmcraft/crates/export/src/mjpeg.rs:4
- plugins-filmcraft/crates/export/src/encoders.rs:300

**VideoToolbox, macOS H.264/HEVC SDR.** Host RGBA8 is swizzled into pitched BGRA, or reusable host Y/U/V (software
conversion) are copied/interleaved into pitched NV12. `new_buffer` takes a retained `CVImageBuffer` from a session
format/size-specific `CVPixelBufferPool` or allocates directly. The CPU has the write lock during fill; the framework
holds the asynchronous input reference until its last read. `encode_picture` passes that buffer, index-derived PTS and
duration. The callback copies compressed output into a session-local Mutex Vec; drain takes it, checking output status.
First frame completion obtains config; later callbacks can be delayed. The first RGB rejection can replace the session
and re-run that frame through planar input. RGB conversion inside VideoToolbox is outside app control.
- plugins-filmcraft/crates/platform/src/hardware_encode.rs:269
- plugins-filmcraft/crates/platform/src/videotoolbox_encode.rs:391
- plugins-filmcraft/crates/platform/src/videotoolbox_encode.rs:766

**NVENC, Windows/Linux H.264/HEVC and Windows AV1.** Host packs RGBA into ABGR-format input, or converts into
encoder-owned reusable Y/U/V then fills pitched NV12/P010, interleaving UV and shifting 10-bit codes into high bits.
`Session.slots` pairs driver input and bitstream buffers. Host writer locks/fills/unlocks one free slot, passes slot
handle and index timestamp to the driver, then enqueues its slot number. Free stack and pending FIFO are encoder-local;
reading the oldest output returns the pair to free. Packet output carries PTS plus synthesized DTS. RGB→420 happens in
the driver. Driver internals stay opaque after submit; a recycled numeric slot requires generation and completion
identity.
- plugins-filmcraft/crates/platform/src/nvenc/export.rs:115
- plugins-filmcraft/crates/platform/src/nvenc.rs:662
- plugins-filmcraft/crates/platform/src/nvenc/session.rs:579

**AMF, Windows H.264/HEVC.** The registered config matches H.264/HEVC only at this pin despite AV1 types and
decode/config plumbing. Encoder-owned planar Vecs are overwritten next call. Host fills pitched planes in a fresh AMF
host surface per picture (NV12/P010, UV interleave and code shift), assigns PTS and duration and submits. Driver
pressure triggers output polling/retry using the same surface. App releases its surface ref after submit; component
owns pending work and provides compressed buffers via QueryOutput. They are copied and released on poll. Terminal seal
belongs at SubmitInput with the populated surface.
- plugins-filmcraft/crates/platform/src/amf/export.rs:78
- plugins-filmcraft/crates/platform/src/amf/export.rs:238
- plugins-filmcraft/crates/platform/src/amf/session.rs:306

**Containers, stills and sequence.** Movie `queued` packet Vec and per-batch packets reach the selected MP4/MOV, MKV or
MXF writer. Track mapping, config, final flush, seeking/faststart and multiple MXF deliverables are later boundaries.
Output may use a file, reserved caller file or bytes/sink, depending on route. Still command renders Source item or
Program sequence, checks pending, then `still::encode` prepares depth/layout and writes its Vec. Numbered
PNG/TIFF/BMP/JPEG/TGA/DPX/EXR uses each worker's `encode_still_with` output by ordinal and a direct write. Per-format
RGB stripping, packing or float expansion occurs there, and encoded cursor Vecs die after each write. GIF holds an
ordered RGBA batch, thresholds alpha for retained transparency, wraps owned RgbaImage/frame with timing and passes it
to the palette/codec implementation, then publishes the accumulated `SharedBuf`. The sequence/GIF loop at this pin has
no per-frame pending check corresponding to the still command or movie batch. Check before admitting those frames.
Captions write a sibling before the movie job. Interchange outputs project structure and is outside the pixel routes;
no direct editable layered pixel writer identified.
- plugins-filmcraft/crates/export/src/output.rs:93
- plugins-filmcraft/crates/engine/src/keyboard.rs:657
- plugins-filmcraft/crates/export/src/still_encode.rs:22
- plugins-filmcraft/crates/export/src/run.rs:215
- plugins-filmcraft/crates/engine/src/export_tools.rs:565

**Proxy and preview.** Proxy/transcode queues are ticket-ordered. Each task opens an independently held original media
source and captures the opened source's identity/read counter. A synthetic one-item sequence with proxy detached feeds
the normal movie pipeline; the provider only answers the synthetic ItemId. The reserved file is preserved on success;
job-owned `Vec<JobOutput>` keyed by the original item contains path, origin and duration. Poll drains in queue order,
checks document epoch, file/path/duration/origin and reconciles source reads before attach. Media lookup has its own
current/stale check. Native source identity is useful; it supplies neither final plugin ancestry nor independent output
bytes. Render previews are a different cache. Frozen snapshot/own full-resolution source handles → SDR ProRes `.part`
via movie pipeline → rename and index. Lookup by segment hash, relative offset/length and filename; open/decode caches
outlive a render until invalidation and captions are added live after lookup. Require decoded sample, stage and
publication identity, or use only as marked preview.
- plugins-filmcraft/crates/engine/src/proxies.rs:245
- plugins-filmcraft/crates/engine/src/proxies.rs:497
- plugins-filmcraft/crates/engine/src/proxies.rs:566
- plugins-filmcraft/crates/engine/src/previews.rs:530

## PhotoCraft writer routes

**Materialized rendition.** `render_in_with_source` resolves source bytes (or supplied snapshot), authorizes each
visible enabled command even on cache hit, chooses display bytes and forms placement key from source/transform, format,
canvas, warp/perspective/stack/sampling, filename/SVG and profile where SVG. Recursive filter keys add prior stage,
command/params/blend/opacity and enabled Equalize mask data. `STAGES` is a bounded mutex LRU of Stage { Surface, extent
}; renderer inserts, readers clone shared tiles, and replacement, budget, or purge retire entries. Deepest hit bypasses
prior filter work. Apply remaining filters, then blend the outer filter mask with placed pixels. `refresh_layer_in`
writes the post-mask `Surface` to `SmartObject.cache`; `refresh_in` replaces the owning layer's content. Managed tiles
and this cache travel separately from filter records on save/reopen. This cache is keyed by smart layer ownership, with
no writer demand/observation proof. CPU composition reads `Layer::surface` into scratch-pool-backed bands then applies
masks/blending. A cloned or persisted surface can outlive the mutation that made it stale. Tile/scratch ownership is
scoped to actual readers, and scratch-health failure discards provisional output.
- plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:587
- plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:30
- plugins-photocraft/crates/io/src/lib.rs:1342

**Flat.** `FlatSource` selects direct single-layer Surface or composes native/RGBA bands. CPU/GPU bands are ordered by
rectangle. GPU residents key by layer/role/cell and effect maps by layer/cell, within current doc; chunk caches key by
rectangle. Map per-round staging chunks (rectangle/pitch), compact to owned f32, unmap and drop. Document
switch/eviction retires residents. Renderer failure may discard an attempt and restart on CPU. Full-buffer branch
gathers an owned Image, applies mode/profile/depth, matte/alpha, channel and metadata transforms, then `encode_image`
calls the selected format codec and holds encoded bytes. Indexed/duotone and native mode paths can branch early, with
their own palette/channel and quantized buffers. Streamed PNG creates a new bytes Vec and `PngRows`, pushes prepared
Image bands, drops each band after push and abandons the whole RGB stream if transparency invalidates it. RGBA retry
has a fresh output/coverage set.
- plugins-photocraft/crates/io/src/flat.rs:1761
- plugins-photocraft/crates/io/src/flat.rs:2377
- plugins-photocraft/crates/gpu/src/readback.rs:234
- plugins-photocraft/crates/gpu/src/lib.rs:74

**Layered and print.** PSD/PSB walks layer order to build `PsdFile`. Layer/channel IDs and rectangles key gathered
planes, including mask and compatibility composite; banded worker scratch and encoded channel storage are recycled
after their readers, with encoded channels optionally staged on scratch. Smart resources map source UUID and placed
IDs, preserve eligible old filter data or rebuild; an unfiltered surface map by LayerId can supply mask reconstruction.
`Encoded::Psd` serializes that model, via seekable writer, after tile reads are done. Layered TIFF builds a related PSD
layer model and image-source tag payload, converts endian/order, handles matte/alpha/extras, and gives TIFF the visible
image plus tags. ORA crops/encodes individual layer planes to PNG, indexes them by generated member name in the layer
tree, and independently encodes merged and thumbnail PNG before ZIP close. PDF makes page-keyed `PrintImage` Vecs over
paper plus separate plate and vector records, sometimes using isolated artboard clone; page buffers stay until PDF
assembly. Seal per channel/page/member, including omissions and projection semantics.
- plugins-photocraft/crates/io/src/psd_export.rs:1256
- plugins-photocraft/crates/io/src/psd_export/banded.rs:117
- plugins-photocraft/crates/io/src/tiff_layers.rs:360
- plugins-photocraft/crates/io/src/pdf.rs:224

**Publication variants.** Native ZIP/directory saves hold manifest, content-addressed tiles/assets and distinct preview
buffers by member role. Thumbnail/composite/full are encoded to PNG, with profile, and optional full can be omitted on
allocation/encode/budget failure. The per-document mutex writer caches tile/blob hashes by Arc identity, compressed
blobs by bundle path and directory verification by signature. Last cache drop or budget retires payloads; the directory
save removes unreferenced objects. Cached signatures give limited evidence. Native copy retains placement, while its
appearance components need their own proof or omission/status. Ordinary save can pass model or byte Vec into atomic
stream/file writer. Layers to Files clones an isolated document for each planned member, applies format-dependent matte
and writes by name. Batch runs file-specific isolated edits, encodes Vec, checks write checkpoint, publishes via
replace/no-replace and writes a separate error log. Camera Raw Save Images develops an isolated doc and uses the same
flat encoder (JPEG size retry) before publication. No native movie proxy or temporal attach route identified.
- plugins-photocraft/crates/format/src/store.rs:581
- plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:165
- plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:581

**Render Video.** Clone base doc; store altered playhead Surface into the layer's frame Vec before stepping. For each
requested f, clone base, set current f and sync each layer from its clamped altered/original Surface Vec. GIF flattens
to f32, thresholds alpha, builds visible samples/palette and indices; ordered `gframes` owns all indexed frames with
delays through animated encode. Sequence uses per-index doc, applies PNG matte to a separate Surface before export, and
sends each encoded Vec to the writer by relative ordinal/name before progress can stop. It also admits layered frame
formats through the normal exporter. Bind source timeline f and output ordinal independently. Native timeline output
gives no D20 temporal plugin coverage.
- plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:49
- plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687
- plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:905

**Other exports.** Quick/Save for Web, share and assets can flatten a resized/profile-converted document and use the
web optimizer. The prepared RGB/matted or indexed/palette buffers go to the codec, then the encoded Vec to file/caller.
Save for Web can carry separately keyed slices and markup. Layer/board export isolates by ID, may rescale or apply
background/border, and writes per planned member. Artboard PDF keeps ordered page JPEG or zlib RGB Vecs and optional
soft masks until assembly; the direct PDF route above has different input. Smart Export Contents writes source bytes
as-is or decodes and re-exports the contents doc; it does not select the owner's post-filter rendition. LUT bake uses
synthetic lattice render(s) and row order at the CUBE sink.
- plugins-photocraft/crates/engine-core/src/cmd/web_cmds/optimizer.rs:215
- plugins-photocraft/crates/engine-core/src/cmd/web_cmds/save_web.rs:239
- plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:1331
- plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:1475
- plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:1187
- plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:285
- plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:465

## Lease and attempts to break it

Take a move-only token when the host finishes and seals an allocation. Its identity contains allocator/device epoch,
allocation ID and a monotonic per-write generation; carry the exact plane offsets, active lengths, strides, format and
protected lifetime. No writable alias, overlapping write, unsafe raw handoff or return to free list while held. A fresh
demand independently specifies snapshot/occurrence, request and attempt, stage/part/target, route and signal, encoder
instance/pass and index/time. Compare the actual lease + ancestry to that expectation atomically with cancel/authority
checks at the **last selector**, and derive the codec arguments from that same borrow. Do not compare fields sourced
only from the candidate. Retire after synchronous last borrow, or matching completion/fence. Release the parent after
conversion's last read; child evidence keeps a reference to its identity, not its pixels.

Each trusted conversion consumes ordered checked parents and mints a **different** immutable generation. Bind actual
views, conversion revision/params, alpha/matte, type, color, exact region and output mapping to the child. Worker
messages own the whole value; their results commit with the batch. GPU sealing binds the actual resources, write
ownership, submission and completion in the current device epoch, including staging-copy/map results. Capturing a
pointer or attaching today's metadata to an older completion invalidates the chain. For in-place conversion, use
exclusive ownership, close all reads and advance generation. A correct hash of the wrong derived allocation is still
self-consistent. Even a full hash of BGRA/ABGR cannot attest internal hardware YUV. Host-visible final layouts can be
qualified at actual input; opaque color conversion needs separately scoped platform/decoded evidence.

1. **Pool reuse.** Hold A, release, recycle the numeric slot for B, submit an old reference. The true lease blocks
   overwrite while held. A detached reference needs expected generation and allocation at the actual borrow.
2. **Pending.** Prepare A for k, sibling pending, abandon batch, then let a valid k see A. Bare lease passes.
   Move child with the batch, or require batch generation + expected parent/attempt/encoder/index.
3. **Retry.** Retry k with B and inject late A or skip preparing B. Bare lease passes. New attempt, batch and
   parent/recipe reject A. The pinned regular retry joins and overwrites before consumption.
4. **Second pass.** New encoder asks k; inject first-pass result or receipt. Bare lease and even byte equality
   can pass. Require pass plus encoder nonce and stats binding. The pin makes a fresh map.
5. **Device loss.** Old device dies, new device reuses a handle, late map from the old device arrives. Bare lease
   is insufficient. Require device epoch, submit/fence token and expected route. New attempt for fallback.
6. **Cancel/restart.** Cancel after enqueue, restart at k=0 and deliver late callback. Bare lease passes.
   Compare attempt/consumer, instance/completion and publication generation under cancel guard.
7. **Two snapshots.** Queue X and Y, both k; shared cache hands X's valid picture to Y. Bare lease passes.
   Check expected request, snapshot/occurrence and parent/ordered reads. Index alone passes.
8. **Attachment.** Bake X, edit to Y, then attach or reopen old pixels. Bare lease passes. Check live target,
   source closure and file identity at attach, or replay D20 proof in the frozen delivery snapshot.

A substitution with intact metadata **inside** a trusted implementation is different. Swap a localized U/V patch after
seal or attach the correct child record to the wrong opaque backing. Typed handles and checked actual views reject
swapped allocations. A hidden write to the same storage requires an independently committed full terminal-byte
observation to detect arbitrary changes before acceptance; sparse fixed lattices can miss a small patch off lattice and
random samples only give a detection probability. Neither hash reveals an identical-byte wrong association, incorrect
pre-seal math, a lying producer, or an opaque codec that ignores the buffer.

## UHD cost and evidence ceiling

A = arithmetic, E = estimate; no measurements. UHD (A) 3840×2160 = 8,294,400 samples per full plane. Let B be actual
active terminal bytes; rows/layer/channel sets add their B values. A values in bytes for YUV420/NV12 8-bit, YUV420/P010
u16, RGB8, RGBA/BGRA8, YUV422 u16, YUV444 u16 with A, RGB32F and RGBA32F respectively are 12,441,600 / 24,883,200 /
24,883,200 / 33,177,600 / 33,177,600 / 66,355,200 / 99,532,800 / 132,710,400. Mono u16 is 16,588,800 A; 444 u16 without
A 49,766,400 A. Layout width and padding affect live storage; they do not add active bytes to the digest.

| Design | Pixel hash bytes A | Extra copies A | Serial added time E |
|---|---:|---:|---|
| D21 paired terminal SHA | 2B | 0 | 4.98 / 9.95 / 9.95 / 13.27 / 13.27 / 26.54 / 39.81 / 53.08 ms in layout order |
| D21 FC direct RGBA8 plus H.264 qualification | 91,238,400 | 0 | 18.25 ms |
| Checked CPU terminal lease | 0 | 0 | 4 µs per assumed 40 checks |
| Checked GPU lineage through host terminal | 0 | 0 | 4 µs per assumed 40 checks, plus actual fence wait |
| Checked async platform input | 0 | 0 | 4 µs per assumed 40 checks, plus backpressure |
| Durable attach/reopen versus recorded final digest | S file bytes | 0 | S / 5 GB/s plus I/O |

Paired terminal SHA holds 64 B A in two digest values, or 128 B A for both FC checkpoints. Pixel views stay through
observation and last reader; matching only establishes byte equality. CPU movie/still/sequence/GIF and model
channels/bands use a 256 B A fixed receipt plus refs, B already live through the synchronous read. EC packed YUV, FC
direct RGBA8 and PC GPU bands use the same row, pin staging through fence/map and terminal B through consumption. Both
lease grades lack independent byte comparison and conversion truth. Platform input adds retention of B active bytes per
occupied slot until completion, with only submission credit for RGB. Durable proof may stream its verification of S,
and cannot prove the saved pixels still apply.

Zero extra copies assume reusable backing can stay pinned; deferred retention over the native lifetime can cost up to B
A per delayed reader/slot (or up to one B-size copy A if the API permits copying into owned storage). Budget N×B for N
in flight, or fail admission. Baseline copies still happen: EC device→staging→host at 12,441,600 active B per movement
(A), FC direct readback at 33,177,600 A, and platform pitched buffer fill by layout. Hash throughput 5 GB/s E and check
cost 100 ns E exclude framing, metadata and waits. D21 final stage/destination hashes can add up to 3S A, plus packet
work, separately. D20 replay may add decode/probe work with no fixed ms. Measure on named Mac and named Windows/Linux
GPU systems with OS/driver/build, identical algorithm, settings, quality/sink and matched native control. Warm up, pair
batches, report p50/p95/p99 and counts, peak backing, copy/readback/fence, dropped frames, cancellation and
finalization separately, following D10.

## D20 actual delivery

There is no existing common saved-result writer hook. The single concrete hook below is per fixture route. At intake,
resolve ordered proof selectors from the frozen snapshot, authenticate the crop/asset/content, compare exact old and
current observations and propagate the verified proof/child association to that hook.

- EC `H264::encode_yuv420` sees planes, layout and index. It lacks the snapshot, precise prefix/clock, probe
  trace, proof asset identity and live authority. Qualified replay accepts both equal arms, refuses changed
  marker at 910 (B902 replaces A898). plugins-effectcraft/crates/export/src/encode.rs:170
- FC `H264Encoder::encode` sees the frame, codec state and ready map. It lacks sealed snapshot, precise
  samples/handles/probe, authority and proof of the chosen child. Accept both equal arms, refuse changed 910
  before a prepared result can be submitted. plugins-filmcraft/crates/export/src/encoders.rs:438
- PC `stream_png_with_renderer` at `PngRows::push` has document/source and rows/layout, lacks authenticated
  smart occurrence, prefix/outer mask, selector replay and verified band lineage. Accept unchanged and
  unsampled edit, refuse a changed qualified off-ROI probe. plugins-photocraft/crates/io/src/flat.rs:2388

All three must withhold all three arms today. Those accept/accept/refuse outcomes describe the proposed checks after
qualification. Each hook may compare a verified proof token from upstream rather than replay probes per row.

Use the five-frame capture around output 900 for EC/FC; restore exact guest and disable reuse for ordered identities
and byte oracle. PC uses a static spatial analogue only if off-ROI observation was authorized and captured. Old
selected A's hash stays equal in the relevant arm; whole-document hash fails the unused-key arm. Missing eligibility
fails final output at admission or final guard. Live grants, exact asset bytes and real receipt must agree at
publication. Repeat each arm on reopen. Other direct routes above need corresponding final guards.

## Verdict and amendment to D21

Keep paired observations in first qualification. Promote checked lease-only production per trusted route after the
terminal reader and release rule are proved. Split opaque hardware into qualified submission and independent output
claims. Keep byte evidence where an independently sealed terminal image crosses mutable or untrusted storage; if its
actual bytes are unavailable, withhold the stronger claim.

Smallest overturning experiment. Use two different UHD pictures with a one-patch chroma delta at the same index. Run
actual FilmCraft H.264 with a correct limit and current parent, inject the old ready result after seal, and compare a
fully guarded lease with paired exact terminal digests. If the lease accepts wrong slices while digests refuse, retain
two observations for that route until the specific mutation seam is removed. Capture the actual codec arguments and
drain, independently of the producer and stored receipt.

1. Distinguish runtime provenance, exact terminal bytes, platform submission and final publication.
2. Bind a move-only terminal lease to checked current scope, target, ancestry and actual argument views.
3. Transfer prepared output with the batch frame; retire it on pending, retry, pass or session change.
4. Mint a child per real conversion and bind readiness to device epoch and exact job completion.
5. Compare span, stride, layout and signal; use the verified borrow to construct the call.
6. Hold delayed inputs through matched completion; prohibit successful receipts on enqueue alone.
7. Require paired terminal-byte qualification, including a same-key wrong-backing control.
8. Keep Bytes across mutable boundaries; when unverifiable, withhold that claim.
9. Platform RGB input claims only submitted surface identity; qualify internal signal and output separately.
10. At attach or saved delivery revalidate source and proof; at publication reconcile members and drains.
