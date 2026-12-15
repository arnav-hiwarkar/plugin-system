# D21 · Output receipts and writer evidence

> **Integrator note (Fable, 15 December 2026).** Task A5, Astra 6.3 High, last written 06:55 UTC. A lead draft, not
> independently reviewed. Its header names home commit `f39d383` as input. The integrator read the FilmCraft encoder
> lines it cites and confirms the main finding: planes prepared ahead are stored by frame index and accepted when only
> their lengths match (`crates/export/src/encoders.rs` near 438 to 462 and 476 to 487 at `9a5b06ca4b9f`). That is a
> place where a wrong picture could be encoded; no wrong encode has been observed. The digest costs assume 5 GB/s and
> are estimates. Task D23 is the independent challenge it asks for, renumbered because D22 was already taken by
> derived data. New objections A5-O1 and A5-O2 are in the [queue](QUEUE.md) and rows L-001 and L-035 of the
> [register](LIMITS.md).

**Draft A5 · 15 December 2026 · design only.** Home f39d383. EffectCraft 212e73e0a0af,
FilmCraft 9a5b06ca4b9f and PhotoCraft f488dbacd4bb. No editor or guest ran. No route is qualified.

**Decision proposed.** Extend the kit's host-only `Plane<M>` and `Guarded` with one `OutputReceiptV1`.
Record what the registered consumer actually took. Join that observation to the sealed demand and, for
files, to the independently reconciled publication. A successful render, submission and publication answer
three different questions. A receipt for any one of them cannot stand in for the other two.

## 1. Observations at the pins

### EffectCraft

- `FileExporter` passes the queue job to export and returns path, counts, dimensions, audio, log, overflow
  and timing. Skip support excludes a custom sink, web and storage overflow. The sequence loop filters by
  existence before rendering, advances progress over the whole interval and can redirect each new file.
  See plugins-effectcraft/crates/host/src/lib.rs:35, plugins-effectcraft/crates/host/src/lib.rs:76 and
  plugins-effectcraft/crates/export/src/lib.rs:388. A memory sink returns no acknowledgement. File finish
  flushes and reads length. The writer supports seek. See plugins-effectcraft/crates/export/src/out.rs:10,
  plugins-effectcraft/crates/export/src/out.rs:38 and plugins-effectcraft/crates/export/src/out.rs:70.
- RGB H.264 can take packed GPU YUV instead of normal image conversion. The accelerator path excludes
  deferred, non-progressive, non-8-bpc, resized, cropped and mismatched dimensions. The device kernel
  requires positive width divisible by eight and even positive height. It composites over the composition
  background and makes limited-range BT.709 8-bit 4:2:0. Fallback converts on the host. Both meet where
  `p.slices` forms the actual `YuvFrame` at `try_encode`. The first batch encodes before the file opens.
  Codec flush, mux finish and file finish follow. See plugins-effectcraft/crates/export/src/encode.rs:406.
  See plugins-effectcraft/crates/export/src/encode.rs:394, plugins-effectcraft/crates/export/src/pipeline.rs:889,
  plugins-effectcraft/crates/export/src/pipeline.rs:941, plugins-effectcraft/crates/gpu/src/yuv.rs:62,
  plugins-effectcraft/crates/gpu/src/shaders/yuv.wgsl:35, plugins-effectcraft/crates/export/src/encode.rs:89,
  plugins-effectcraft/crates/export/src/encode.rs:170 and plugins-effectcraft/crates/export/src/encode.rs:533.
- Create Proxy selects Draft and a resolution, then post-render probes a path and can set the proxy on the
  current queue item's composition. See plugins-effectcraft/crates/engine/src/cmd/proxy.rs:172 and
  plugins-effectcraft/crates/engine/src/render_queue.rs:945. PSD and EXR share isolation. It renders a
  composite, excludes adjustments among others, solos each layer and changes blend and opacity.
  PSD reverses order. EXR uses another HDR path. See plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50,
  plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:119 and
  plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:169.

### FilmCraft

- CPU and GPU float feed `finish`. The direct renderer checks size and byte count, applies the enabled
  byte limiter and returns before `finish`. Float output may also carry RGBA8 for alpha.
  See plugins-filmcraft/crates/export/src/pipeline.rs:250, plugins-filmcraft/crates/export/src/pipeline.rs:288,
  plugins-filmcraft/crates/export/src/pipeline.rs:350 and plugins-filmcraft/crates/export/src/registry.rs:19.
- **A second substitution point exists after that return.** Render workers can prepare pictures even in
  a batch that returns pending. H.264 stores prepared YUV by frame index and takes a matching-size entry
  in preference to converting the supplied picture. The codec sees these slices. First-pass analysis
  can flush and restart at the same index with a new encoder. This is a source trace, no observed misencode.
  See plugins-filmcraft/crates/export/src/job.rs:125, plugins-filmcraft/crates/export/src/job.rs:796,
  plugins-filmcraft/crates/export/src/encoders.rs:476, plugins-filmcraft/crates/export/src/encoders.rs:438,
  plugins-filmcraft/crates/export/src/encoders.rs:381 and plugins-filmcraft/crates/export/src/job.rs:607.
- Preview lookup selects a segment hash, file and relative offset, then decodes. Live captions follow.
  Stills render item or sequence and write independently. GIF thresholds alpha at 128 when retained and
  supplies a delay. Numbered pictures use a separate parallel encoder and writer.
  See plugins-filmcraft/crates/engine/src/previews.rs:530, plugins-filmcraft/crates/ui-egui/src/frames.rs:1620,
  plugins-filmcraft/crates/ui-egui/src/frames.rs:1638, plugins-filmcraft/crates/engine/src/keyboard.rs:663,
  plugins-filmcraft/crates/export/src/run.rs:241 and plugins-filmcraft/crates/export/src/run.rs:262.
- The caption file is written before job creation. MXF can finish several files. EDL, XML, OTIO, AAF,
  OMF and per-track lists project structure. See plugins-filmcraft/crates/engine/src/export_tools.rs:509,
  plugins-filmcraft/crates/engine/src/export_tools.rs:565, plugins-filmcraft/crates/export/src/mxf_out.rs:213,
  plugins-filmcraft/crates/interchange/src/lib.rs:582 and plugins-filmcraft/crates/interchange/src/lib.rs:606.

### PhotoCraft

- Native save prepares 256 and 1024 previews, optionally a bounded full-size composite, and profiles,
  then encodes via cache or direct save. The full PNG can be omitted even after a failed encode. See
  plugins-photocraft/crates/io/src/lib.rs:1378, plugins-photocraft/crates/io/src/lib.rs:1437,
  plugins-photocraft/crates/io/src/lib.rs:1515, plugins-photocraft/crates/format/src/store.rs:96 and
  plugins-photocraft/crates/format/src/store.rs:115.
  Composition can read a materialised smart surface at plugins-photocraft/crates/compose/src/content.rs:286.
- ORA and PDF branch early. PSD/PSB can return a model for later serialization. Layered TIFF has its
  own route. Flat mode-specific output can precede renderer selection. Streamed PNG can push bands and
  abandon the attempt on transparency. Scratch checks can still discard an encoded result.
  See plugins-photocraft/crates/io/src/lib.rs:1420, plugins-photocraft/crates/io/src/lib.rs:1460,
  plugins-photocraft/crates/io/src/lib.rs:1501, plugins-photocraft/crates/io/src/flat.rs:1969,
  plugins-photocraft/crates/io/src/flat.rs:2379 and plugins-photocraft/crates/io/src/lib.rs:1356.
- Layers to Files encodes and writes each isolated copy. Batch may resolve the original extension to PSD,
  writes after a checkpoint and has a separate no-replace path and error log.
  See plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:165,
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:284,
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:545,
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:581 and
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:666.

**Inference.** Hooking `finish`, one export command, a successful dispatch, file length or the outer
encoder trait misses at least one path. Hashing bytes in write-call order also fails for seek and backpatch.
A valid draft, a valid old output and a successful analysis pass can all be wrong for the current sink.

## 2. One host contract proposed

Refine plugins-home/docs/system/adapter.md:1368 and plugins-home/docs/system/compute.md:1553.
Keep engine call telemetry, this host record, the guest-visible broker projection and the operator's
qualification record separate. See plugins-home/docs/system/engine.md:2193, plugins-home/docs/system/sdk.md:2443
and plugins-home/docs/system/roadmap.md:342. No new author method or guest-supplied evidence.

### Data

Type notation. H is a 32-byte SHA-256 digest. `Ref<T>` is H over a typed, versioned canonical record T.
Names in angle brackets denote checked references. ID is an unsigned 64-bit number scoped to one attempt.
Zero is reserved for absent optional IDs. Use D13a's exact clocks, occurrences, supports and needs
(plugins-home/docs/system/plan/design/D13a-temporal.md:15). Reuse the actual D04 admission record, including
all transitive authorities and the checked probe transcript (plugins-home/docs/system/plan/design/D04-contract.md:25).

```text
Seal { ticket: Ref<Ticket>, plan: H, probes: H, closure: H, pins: H, generations: H,
       expectedReads: Ref<Vec<Read>>, targets: Ref<Vec<Target>>, budget: H, profile: H }
Ticket { snapshot: H, root: H, generation: ID, consumer: H, occurrence: H, demand: H, intent: Intent }
Read { need: Need, resolved: ResolvedInput, samples: Vec<Ref<SampleId>> }
SampleId = Decoded { sourceRevision: H, stream: ID, picture: Picture, decodeId: ID, decoder: H }
         | Native { owner: H, revision: H, region: H, content: H }
         | Edge { reason: H, policy: Edge } | Upstream { output: H, seal: H }
Target { item: ID, member: ID, sink: ID, stream: ID, pass: ID, ordinal: u64, pts: ExactTime,
         duration: ExactTime, occurrence: H, port: H, region: H, mapping: H, signal: Ref<Signal> }
Signal { planes: Vec<LayoutRow>, primaries: H, transfer: H, matrix: H, range: H, siting: H,
         icc: H?, alpha: Alpha, matte: H?, conversion: H, metadata: H }
LayoutRow { channels: H, sample: H, width: u32, height: u32, activeRowBytes: u64, rows: u32 }
Alpha = Absent | Straight | Premultiplied | Coverage | Flattened | Binary
Intent = Draft | Derived | Delivery | NativeCopy
Route { hostBuild: H, path: H, device: H, transforms: H, codec: H, settings: H, mux: H,
        quality: H, cacheSource: H?, fallback: H?, review: H? }
View { allocation: ID, generation: ID, offset: u64, stride: u64, length: u64, fence: ID }
Node { orderedParents: Vec<Ref<Node>>, source: Ref<SampleId>?, callback: ID?, operation: H, params: H,
       regionMap: H, signal: Ref<Signal>, views: Vec<View>, producerBytes: H? }
Observed { target: Ref<Target>, route: Ref<Route>, views: Vec<View>, signal: Ref<Signal>,
           instance: ID, pass: ID, partRegion: H, acceptedTime: ExactTime, completion: ID }
Scope { nonce: H, consumerOrPublication: H, attempt: ID, destinationGeneration: ID, expectedSet: H }
OutputReceiptV1 { magic: u32, major: u16, kind: u8, flags: u8,
                  attempt: ID, ticket: ID, item: ID, member: ID, sink: ID, ordinal: u64, part: ID,
                  seal: Ref<Seal>, actualReads: Ref<Vec<Read>>, produced: Ref<Node>,
                  accepted: Ref<Observed>, acceptedBytes: H?, scope: Ref<Scope> }
kind = Lease | Bytes | Structure
```

`scope` binds a unique run nonce, publication or transient consumer identity, attempt, destination
generation and preflight set digest. Join ticket IDs through the seal. Never alias attempts after restart.
Supply typed records for all references and fixture inputs for content digests in qualification.
Opaque native fields use their pinned host schema. Refuse unknown mappings. Include parameter bit patterns,
key identities, clocks, blend weights, source rendition, proxies, masks, grid, content revision and ordered
ports in the closure. A decode ID identifies the indexed source sample independently of presentation time.
Join its actual callback token to the allocation generation in the source node. Index and token have
different lifetimes. Seal the required identity before Run. Record what acquisition actually returned.
Reject an ambiguous match, loading frame, missing operand, unapproved proxy or changed source before use.
Repeated reads of one picture retain multiplicity, stage and weight. Include probe dependencies too.

A target identifies one logical output and its required ordered ancestry. `mapping` binds that ancestry
and exact output coordinates to the sealed graph. A part is a disjoint interior, channel group, layer or
band within that target. A full frame with three YUV planes can be one part. Define stream clocks and spans
for audio, channel order, precision, rate and delay in its typed signal metadata. Use one zero-duration
document-clock target for an untimed object. Structure uses a byte layout, explicit inapplicable colour
codes and a native closure or projection report as its root. It cannot satisfy any rendered target.
A derived edit has a separate native commit. Adopted pixels subsequently enter as Native sources.

`Signal` describes the actual handoff. Bind channel order, significant bits, storage order, row direction,
subsampling, crop, profile or explicit untagged state, transfer, range, colour matrix, alpha association,
background, rounding, dither and conversion revision. Record output container tags independently and compare.
Compute byte digests over a length-framed ordered list of active plane rows in declared storage order,
including plane and row lengths. Keep exact float bits. Exclude inaccessible padding. Check offsets, strides,
bounds and non-overlap against the actual views. Hash all bytes for a serialized object. No pointer in evidence.

```text
Drain { instance: ID, pass: ID, stream: ID, receipts: H, count: u64, packets: H,
        timeline: H, completed: bool, codecStatus: H, muxStatus: H }
Member { id: ID, role: H, targetSet: H, destination: H, prior: H, stageObject: H,
         length: u64, finalBytes: H, drains: Vec<Ref<Drain>>, components: H }
SetRecord { scope: Ref<Scope>, expectedSet: H, actualSet: Ref<Vec<Member>>, coverage: H,
            policy: Publish, publication: H, handoff: H, outcomes: H }
```

One receipt per successful terminal consumption. `Drain` folds them by target, part and pass, including
the stream's exact packet order, sizes, digests, PTS, DTS, durations and track mapping where applicable.
A completed still or document uses serializer close with no packets and explicit inapplicable mux status.
A display has a consumption acknowledgement and fence, no fictitious publication. `components` commits to
logical subobjects, declared absences, warnings and associated receipt roots inside a file. A movie can
reference multiple stream drains. A sidecar has its own member, with its own serializer input and drain.
Reuse `Publish` and per-file outcomes from plugins-home/docs/system/sdk.md:2440. Failures have a stage,
scope, target, cause and observed evidence so far. They mint no corresponding successful receipt.

### Produce, check and reconcile

The core acceptance predicate for each successful part is

```text
receipt.scope == currentScope && receipt.seal == ticket.seal
&& receipt.actualReads == seal.expectedReads && target in seal.targets
&& actualOrderedAncestry(produced, observed.partRegion) == requiredMapping(target, observed.partRegion)
&& produced.views == observed.views && produced.signal == observed.signal == target.signal
&& approved(observed.route, target, seal) && matchesAttemptInstancePassTimeAndPart(receipt, observed, target)
&& ((kind == Lease && leaseAllowed(target) && acceptedBytes == None)
    || (kind == requiredByteKind(target) && acceptedBytes != None && produced.producerBytes == acceptedBytes))
```

Compare the sealed read set for the unit, including its required probes, with actual acquisitions.
Check ancestry separately for each part. Request-wide read equality cannot catch two swapped output ports.
For a structural unit seal the native walk instead of a render plan. Never call a guest on recovery.

1. **Before consuming.** Derive an expected set from the approved request, independent of what the writer
   later enumerates. Include every module, frame and layer, exact track intervals, roles, sidecars,
   allowed optional absences, substitutions and destination rules. Bind a generated name before staging.
   Reject aliases. Freeze required coverage per sealed plan before that unit runs. For streaming, freeze
   the schedule first, then append each resolved seal before its unit. A missing unit must leave a gap.
2. **At each producer.** Only the kit constructs immutable planes from checked leases. Derive a node from
   the ordered views actually supplied to each transform, including composition, limit, conversion and
   fallback. Carry logical parents across fusion. Couple the node and view in a private move-only value.
   Reuse requires a new checked ticket and fresh submission. Share immutable backing across eligible tickets.
   Close each independently. Cache hits recheck authority and transitive identity on lookup and insertion.
3. **At the last adapter that can select input.** Take the plane, compare actual predecessors, views,
   regions, signal, ticket and pass to the required target. Check live authority and cancellation under
   the submission guard. Construct codec arguments only from that borrow. For Bytes, compare the digest
   made when the final producer sealed its output with an independent digest over these actual arguments.
   Both must match exactly, even when a different implementation may round differently. Structure does the
   same over serializer input and verifies the projection separately. Lease proves restricted provenance
   for immutable buffers in a trusted backend, including resident textures. It earns no byte comparison.
   Require Bytes for the two direct CPU-addressable encoder handoffs below and the first writer proof.
   Never download resident working pixels solely to upgrade a Lease claim. Withhold unsupported claims.
4. **On successful acceptance only.** A registered consumer issues the receipt using its own observation,
   including the actual instance and acceptance token. Failure, pending or queue admission alone earns none.
   For a deferred API keep a provisional row until its documented completion. Retain storage through the
   last reader or fence. If an accepted stream fails later, preserve its history and reject its drain.
   After cancel close new submission and publication, retire outstanding work and discard private output.
   Never append a retry to an uncertain stream. Use a fresh stage and attempt.
5. **Before opening the publication guard.** Drain the same encoder and mux, including delayed frames.
   Reconcile presentation coverage independently of packet emission order, accounting for reorder, priming,
   trim, timing and any approved frame mapping. No assumption of one packet per submission. Compare every
   required target against the observed ancestry and accepted parts exactly once, excluding input halos.
   Refuse duplicate, wrong pass, gap, extra member, failed close or unapproved route change. Check finalized
   file lengths, type, tags and digest in file order after all seeks. Reopen the private stage to verify
   membership and stream structure. For qualified muxes independently demux and match packet payloads
   to the drain under the pinned framing and edit-list rules. An unsupported mapping withholds that claim.
   Compare the writer's finalized byte image and the broker's independent read of the same sealed stage.
   No writable alias survives. A stream-only backend without equivalent
   evidence cannot offer this grade.
6. **Commit and recovery.** Recheck the exact queued snapshot's dependencies, all current grants, target
   guards, consumer, cancellation and review under the broker's handoff ordering. Live edits alone need
   not cancel a frozen export. Persist the set, prior identities and stages before the first move.
   Default to one file or a new folder. Existing folder requires the guarded journal, backup, rollback
   and recovery contract. PerItem needs prior review and keeps each item's full set together. Never
   promise simultaneous visibility for multiple moves. Reconcile each actual destination object, version,
   length and digest to the journal. Only confirmed Published for every required member earns delivered.
   On unknown or uncertain durability retain stages and backups, block affected destinations and reconcile
   by original publication, with no rerender or blind retry. A later revoke cannot undo a won handoff.
   See plugins-home/docs/system/persistence.md:906 and plugins-home/docs/system/permissions.md:974.

A normal run keeps bounded coverage and evidence roots. A qualification run over admitted synthetic inputs
also retains the typed records needed to recompute each root, including failed attempts and earlier producer
digests. The independent checker reconstructs demands from the fixture and settings, joins real submission
observations to immutable lease histories, replays conversions, compares the final input bytes, verifies
drains, reads published members and decodes them independently. Compare a predeclared full-plane oracle
and timing limits at the claimed precision. Use an independently instrumented sink on the actual route.
A self-reported digest copied twice is no test. Missing evidence yields unverified, never a pass.

## 3. Adapter obligations proposed

### EffectCraft

Carry set identity through `FileExporter` and all output modules. Redirect custom sinks, overflow, logs
and ordinary writes to declared private stages, or refuse unsupported destinations.
Assign the logical sink before frame zero. Link early packets to the actual stage when it opens. A void callback may
report a requested copy only. Disable existence skipping on affected sequences. Future resume must verify
prior publication, object identity, bytes, exact current effective demand and dependency closure for every
member. Stage a verified copy under a new ticket with an explicit reuse record referencing prior evidence.
Never invent a new encoder call. Until qualified, rebuild or refuse a conflicting target before publication.

**Direct YUV remains closed to bound compositions.** First prove the existing eligibility predicates
including device size limits, nested and off-time placements, exact sample identities and all relevant
colour operations. Bind GPU command, validated texture generation, fence and packed readback to the actual
walk. Check Y then U then V, lengths `W×H` and twice `ceil(W/2)×ceil(H/2)`, strides and index-derived PTS
at `try_encode`. Compare independent reference composition over a nonblack background, chroma impulses,
near-transparent edges and rounding ties. Require exact handoff bytes and separately agreed conversion
tolerances. Existing hardware tests allow sparse one-level differences
(plugins-effectcraft/crates/gpu/src/yuv.rs:198). Force unsupported sizes, depth, crop, resize, device loss,
wrong chroma, late revoke and CPU fallback. Require equivalent qualified output under a fresh route or stop.

Confirm all proxy members first. Attach separately, once, with queue operation, source revision, current
composition identity, time range, scale, Draft intent and exact file identities rechecked. Preserve an
unattached publication on conflict. Never double-apply the baked stack or promote a draft proxy to Final.
For PSD and EXR require separate full and isolated targets, channel/name mapping, blend, opacity and order,
independent recomposition and an edit test for each claimed editable projection. Otherwise offer an explicit
bake or refuse before staging. Unary input count grants no exception.

### FilmCraft

CPU, GPU float and direct bytes all carry the same contract. Keep both float RGB and the actual alpha
source where used. Check the real codec's chosen view after any conversion, including the separate
10-bit input at plugins-filmcraft/crates/export/src/encoders.rs:410.
Replace index-only preparation with a sealed value keyed by scope, batch generation, pass, encoder, index,
parent node and conversion. On pending discard the entire speculative batch. A miss may recompute from
the checked input. An incompatible hit must never supply the frame. Count analysis separately and bind
its statistics to the matching final pass. Only final-pass drains can cover delivery.

**Direct RGBA8 remains closed for any reachable binding or export entry.** Prove detection before shortcut
selection. Verify SDR 8-bit over black, no preserved alpha, no required overlay, matching geometry and
all other direct predicates. Compare controlled CPU, GPU float through `finish` and direct output after
the byte limiter. Include captions, nested sequences, reversed transitions, variable-rate neighbours,
proxy changes, a limiter that clips only one channel and odd edges. Observe the exact RGBA8 parent and,
for H.264, the prepared or synchronous YUV slices immediately entering `try_encode`. Capture both byte
comparisons for that qualification. Test wrong prepared data, pending retry, two passes, device loss,
denied dependencies and revoke after preparation. Reject or complete a separately qualified fallback.
No success by quietly returning the uneffected CPU picture.

On preview write bind segment, exact range, scale, quality and dependencies. On hit verify current
authority, member digest, decoded sample and relative offset before live caption composition. A miss
replans or marks unavailable. Keep Draft separate. Drive sequence stills, including nested item targets.
Record GIF's post-threshold pixels, palette policy and delays, and each numbered picture's converted input
and actual name. Stage caption cues with the selected interval, time origin and report alongside media.
Reopen each interchange projection, including every nonempty per-track list and linked media. Require
retained semantics or a reviewed bake with handles and changed references. Otherwise block before writing.

### PhotoCraft

NativeCopy preserves the editable document and objects independently of guest availability. Compare the
reopened structure and dependencies. Treat thumbnail, composite preview and full composite as separate
optional Draft components with dimensions, profile bytes, accepted inputs and actual member digests.
Check manifest flags and omissions independently. If a live surface lacks current provenance, omit affected
components and report why. Invalidate stale cache and directory entries. Never block preservation solely
for missing guest output. Retained historical imagery must be identified as such wherever it can appear.

For PSD/PSB observe the model, resources, layer/mask identities and composite through final serialization.
Check layered TIFF, ORA and PDF including requested plates independently. Require reopened edit semantics
where claimed. For flat codecs record actual prepared rows after profile, depth and alpha changes.
An abandoned RGB PNG stream contributes zero rows to its RGBA retry. Apply the same rule to single-layer
copy, palette, renderer fallback and scratch failure. Layers to Files needs a reviewed member plan including
omissions. Batch binds the actual format and final name per item, with cancellation ordered against the
broker. Keep any separately approved failure log outside the success claim for failed items.

### A4-O2 and loss

A receipt describes a past consumption. A saved graph digest cannot tell which graph a missing planner
would choose today. Block dynamic rendition delivery pending D20, including resume and cached final routes.
A future host-only validator must reconstruct all decision inputs, including negative reads, probe choices,
time mappings, quality, coverage and current authority, then reject a changed dependency before reuse.
Record a verified reuse as its own route. A fresh ticket cannot manufacture an old guest execution.
An explicitly adopted native bake has its own identity and needs no guest for its frozen pixels.

For lossy codecs require exact input evidence, configuration, timeline, drain and exact published file
identity. Decoded pixels meet only a separately specified codec-quality test. Two different inputs can
quantize identically. Even a lossless codec needs the claimed layout, tags and alpha semantics checked.

## 4. Cost model and competing design

**Paper estimates only.** Packed receipt size is 8 + 7×8 + 6×32 = 256 bytes, with an all-zero absent
digest slot and a presence flag. One per frame at 60 fps is 15,360 B/s or 55,296,000 B/hour before
referents. Five read references add 4 + 5×32 = 164 bytes. Each view adds 48 bytes. For a one-part
YUV frame, those references and three accepted views with a count add 312 bytes to the 256, totalling
568 bytes before the rest of the records. Share the D04 graph. Count additional serialized records once
per distinct digest, including source mappings, producer views, routes, packet lists and file records.
These subtotals exclude allocator, codec, queue and journal storage. Never retain all rows by default.

For F frames, P parts per frame and N outstanding frames, reserve 256×N×P bytes for live rows plus
referents, exact coverage and reorder storage. Eight one-part frames need 2,048 bytes for rows.
Fold completed ordered rows into a length-bound running root. Bound out-of-order windows at admission.
Stream full qualification records to private bounded storage or withhold evidence. Reject overflow.
For a tiled image, accumulate verified interiors into one immutable frame before submission when possible.
A band writer accepting 135 parts instead needs 34,560 bytes of rows per frame before folding.

Lease checks visit the actual edges and parts, with zero added pixel copies, downloads or fences.
At a hypothetical 100 ns per checked reference or part, 40 checks cost 4 µs, excluding metadata hashing,
scheduler and wait time. At a hypothetical sustained 5 GB/s per serial digest pass, two full observations
of B bytes cost `2B / 5,000,000,000` seconds. These are sensitivity assumptions, no device measurements.

| 3840 × 2160 terminal input | Bytes once | Two digest passes | Serial time |
|---|---:|---:|---:|
| YUV420 8-bit | 12,441,600 | 24,883,200 | 4.98 ms |
| RGBA8 | 33,177,600 | 66,355,200 | 13.27 ms |
| RGB32F | 99,532,800 | 199,065,600 | 39.81 ms |
| RGBA32F | 132,710,400 | 265,420,800 | 53.08 ms |

The FilmCraft dual checkpoint costs 91,238,400 digest bytes or 18.25 ms serially, already over a
60 fps frame before rendering. Limit that double checkpoint to qualification. Production byte evidence
covers the terminal codec input. Fuse the producer hash with its existing write where possible. This
saves a separate memory traversal, not the hash work. Charge original transfers separately, including
EC's 12,441,600-byte GPU readback and FC's 33,177,600-byte direct readback where used. For finalized
file bytes S add two stage digests and a destination verification, up to 3S digest bytes in this model,
plus packet hashing, actual I/O, close, durable journal, sync and reopen. Divide file work by F only
for amortized throughput. Report finalization stalls separately. Measure peak overlapping leases, copies,
backpressure, drain and cancellation against the same native sink with and without instrumentation.
Apply D10 per route. If costs fail, withhold speed credit or restrict the profile to offline use.

**Strong competitor.** Decode every staged output with an independent reader and compare against a
second reference render before publication. It catches an encoder ignoring a valid submission, swapped
tracks, bad tags and bad mux timing that input evidence misses. It adds another render, decode, I/O and
comparison. It cannot distinguish equal-looking stale sources or lossy collisions, recover dropped editable
structure from a flattened image, or prove which lease a codec took. Use it as a qualification control
alongside the receipt. Require independent semantic reopen for structural claims.

**Limits.** A receipt cannot prove correct effect math, complete planning, honest instrumentation,
correct codec internals, monitor appearance, future file integrity or entitlement to reuse. A trusted adapter
could submit the wrong computation with internally consistent records. A hash cannot authenticate that
adapter. Independent references, observed operands, fault injection and destination checks remain essential.
Without a retained packet, a bounded summary alone cannot reconstruct every frame.

## 5. Falsifiers, version boundary and exit

Proposed negative fixtures. First run the valid control, then change one thing at the indicated boundary.

- **EffectCraft.** Two frames share luma and differ in one asymmetric coloured patch. Both render correctly.
  Replace only packed U and V for the second with the first after producer sealing. A dispatch, shape or
  luma check passes. The actual slice check must fail before submission. No movie or proxy attachment.
  Separately preseed a same-size wrong numbered file and require replacement under review or refusal.
- **FilmCraft.** Supply correct limited RGBA8 on retry. Inject the earlier pending batch's same-index,
  same-size YUV in the ready map. A correct pipeline digest and outer `EncoderFrame` witness both pass.
  Reject the old prepared parent before `try_encode`. No success or escaped caption file. Repeat with the
  correct key but substituted backing to test the byte comparison independently.
- **PhotoCraft.** Keep the current document, thumbnail and 1024 preview. Substitute the previous full PNG
  after a masked filter edit on shared smart contents. A thumbnail and manifest-presence check passes.
  Detect the mismatch against the separately sealed full component. Rebuild or omit it with accurate status.
  Reopen the editable save without the guest. A flattened delivery from that stale surface must stop.

**Version proposal.** V1 is private kit evidence, independent of API 4, placement payload and native
carrier versions. Encode the fixed row in field order, little endian, magic ASCII `COUT`, major 1, kinds
1 to 3 in listed order. Flag bit 0 means accepted bytes present, all others zero. Use a fixed-width digest
slot even for Lease. Domain-separate by schema name, major and role. Use u32 counts and lengths, fixed
tag registries, ordered vectors, canonical typed host payloads and explicit presence bytes elsewhere.
Reject unknown mandatory semantics, duplicate keys, overflow and trailing data. Freeze vectors and exact
registries before any cross-build consumption. A change to identity, signal, evidence strength, coverage
or acceptance semantics needs a new major. A separate ignorable diagnostic block may evolve independently.
Invalidate old cache evidence. Never reinterpret an unresolved journal. Keep its reader through reconciliation
or block the affected destinations. Persist no raw planes, grants, private prompts or paths in portable output.

Freeze the semantic checks for the disposable paired proof first. Freeze the journal reader and rollback
rules before any recoverable handoff, even if no placement file exists yet. Require independent source and
cost review, installed writer controls, staged corruption, revoke on both sides of handoff and restart
between member moves. A failed direct gate leaves that route closed. A qualified alternate may proceed only
under its own receipt. No document review grants delivery credit.
