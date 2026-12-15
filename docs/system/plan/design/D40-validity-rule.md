# D40 · One validity rule for reuse and hand-off

> **Integrator note (Fable, 15 December 2026).** Task ELIG1, returned by 08:12 UTC. One validity rule for every plugin
> result: 16 hashed fields, with authority, exact pin, outcome and immutable backing checked at each hand-off.
> Reviewed in [R40](R40-validity-review.md): the rule is sound, but nothing enforces it yet. [Revision
> 2](D40-validity-rule-r2.md) answers the review; enforcement at output routes is [D47](D47-output-routes.md). This
> revision stays so that review citations keep resolving. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task ELIG1 · EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · home ed2af48.
Astra lead draft, not reviewed; source reading and arithmetic only. Draft inputs as supplied on that date.
Dates, pins, line references, schema names, task and phase IDs are identifiers. Quantities below are counts,
arithmetic or estimates. Every proposed outcome is a prediction. No route has passed.

## The rule

1. Authors declare ordinary inputs and write the effect. They write no cache keys, stamps or invalidation hooks.
2. The kit hashes the complete ordered guest input plus the resolved native work, per output sample or chunk.
3. Adapters rebuild values from the requested snapshot. Native producers attest what they actually supplied.
4. Admit reuse only for closed, reproducible inputs, a matching trusted result and independently valid parents.
5. Check current rights, exact pin, ticket, rendition and successful outcome on every use, even without an edit.
6. Check at lookup, insert, submission, Save and every pixel or data transfer through final commit.
7. Consume only the checked immutable view. Bind each conversion to its parents and verify the actual reader.
8. On mismatch, recompute under the requested pin if allowed, else name the occurrence and refuse.
9. Preserve editable state and clearly historical previews separately. Neither can stand in for a current result.

## One equality, with a live guard

Write D = SHA-256(canonical tuple below). Count 16 top-level fields. One definition for an effect, a native
prefix, a derived chunk, a composite and a conversion. Use the proper domain and explicit empty fields.
A hit is a candidate. The kit checks D rebuilt from the requested inputs against the producer's sealed D.
For a leaf, check expected selection against actual emission **before** accepting identity. For each parent
check its eligibility, then fold its D and selected output identity into the child in actual operand order.
Equality of two stale stored hashes proves nothing. Walk from the requested root, memoize within the immutable
snapshot and live guard, bound depth and total work, reject cycles and unknowns. No guest assertion of validity.

Use tagged length-delimited canonical binary with a schema domain, fixed-width little-endian scalars, exact float
bits, reduced rational times with positive denominators, exact string bytes, ordered arrays, sorted unique map
keys, explicit absent/error cases and no padding. Reject unknown fields or duplicate keys. Hash actual framed
bytes once in wire order, including headers and repeated messages. Semantic fields already in those bytes use
a typed reference to that occurrence. Large immutable payloads may use verified content roots. Never expose a
pointer, transient handle or uninitialised padding to the guest as a varying input.

### Suppliers and tuple, in order

K means the proposed kit defines and frames the value. A means the adapter selects it. N means native code
must supply or attest it. The three columns name source anchors in the register below. K alone means the
same new kit value for every editor, with no present native supplier. These are integration points.
The pinned editors do not yet emit these fields in this form.

| Field | Canonical contents and responsibility | EC | FC | PC |
|---|---|---|---|---|
| domain | K schema, ABI, processor profile revision, result kind, output port and payload schema | K | K | K |
| producer | K exact pinned package content root including assets and models, entry, kind and version. A native operation ID for host work | E1 | F1 | P1 |
| implementation | K engine build and numerical profile. A editor build. N kernel, decoder, colour, shaping and backend revisions actually used, device and driver class where relevant | E2 E4 | F2 F4 | P2 P3 |
| offer | K/A app, slot, feature answers, limits, entitlement values exposed and effective semantic options | E1 | F1 | P1 |
| demand | A stage, intent, quality, target sample or chunk range, canvas, output grid, origin, region, halo, scale, aspect and physical resolution | E2 | F2 | P2 |
| signal | N input and output dimensions, channel order, planes, depth, format, alpha, primaries, transfer, matrix, range, HDR white, ICC bytes and conversions | E2 | F2 | P2 |
| clock | A/N named bases, exact times, rates, indices, span, duration, shutter, fields, timecode, remap and edge rules exposed | E3 | F3 | P3 still only |
| controls | A full typed authored values including defaults, sampled values, lane structure, key times and expression answers delivered | E1 E3 | F1 F3 | P1 |
| state | K/A seed, RNG scheme and stream, authored state bytes, bound resource roles, blob roots and explicit initial history | E1 | F1 | P1 |
| program | K ordered declarations and rounds, graph topology, operations, arguments, stage cuts, layouts, tiling, dispatch partition and call order | K E3 | K F3 | K P3 |
| reads | A/N ordered port, resolved binding, requested basis/time, stage prefix, support, neighbour order, weights, method, transforms and overrides | E3 | F3 | P3 |
| sources | N source content root, track, interpretation, original/proxy, index revision, edit offsets, presentation interval and ordinal, coding ID, confirmed emitted row and quality, or exact still/tile root | E4 | F4 | P4 |
| resources | N actual file bytes, linked contents, font face bytes, variations and fallback chain, LUTs, model weights and shaping outputs used | E4 | F4 | P4 |
| parents | K/N ordered parent D, port, coverage, signal and output identity, including masks, selections, auxiliary planes, sound, nested results, probes, derived pages and predecessor chunks | E5 | F5 | P5 |
| composition | A/N native prefix and suffix recipes including visibility, blend, opacity, masks, transforms, effects, sampling, conversion and mix parameters | E5 | F5 | P5 |
| messages | K complete framed plan, probe and run inputs, including context, arguments, payload references, metadata, tiling headers, canonical absence and error answers | K | K | K |

**Source register.** Each cell above refers to the following file:line sites. Partial native values require
extension. No pinned editor supplies a closed guest protocol, trusted package pin or complete resource list.
For example a font parameter string cannot supply a face digest. Instrument actual resolution or disable reuse.
Use the stored producer descriptor for comparison, never as evidence of current installation.

| Site | EffectCraft | FilmCraft | PhotoCraft |
|---|---|---|---|
| E1 F1 P1 · entry and state | plugins-effectcraft/crates/project/src/props.rs:257 and plugins-effectcraft/crates/effects/src/plugin.rs:307 | plugins-filmcraft/crates/render/src/plan.rs:274 and plugins-filmcraft/crates/project/src/effect.rs:130 | plugins-photocraft/crates/doc/src/lib.rs:702 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:590 |
| E2 F2 P2 · request and signal | plugins-effectcraft/crates/engine/src/session/render.rs:24 and plugins-effectcraft/crates/render/src/cache.rs:962 | plugins-filmcraft/crates/render/src/plan.rs:37 and plugins-filmcraft/crates/render/src/plan.rs:322 | plugins-photocraft/crates/doc/src/lib.rs:1054 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:594 |
| E3 F3 P3 · time and stages | plugins-effectcraft/crates/effects/src/plugin.rs:326 and plugins-effectcraft/crates/render/src/fx_host.rs:170 and plugins-effectcraft/crates/project/src/layer.rs:715 | plugins-filmcraft/crates/render/src/vfx.rs:47 and plugins-filmcraft/crates/render/src/vfx.rs:55 and plugins-filmcraft/crates/render/src/lib.rs:726 | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:610 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:40 |
| E4 F4 P4 · backing and external inputs | plugins-effectcraft/crates/media/src/craft_source.rs:2501 and plugins-effectcraft/crates/media/src/pool.rs:1351 | plugins-filmcraft/crates/engine/src/media_pool.rs:855 and plugins-filmcraft/crates/codecs/src/gop.rs:894 | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:592 and plugins-photocraft/crates/engine-core/src/link_watch.rs:203 and plugins-photocraft/crates/engine-core/src/cmd/mode_cmds.rs:239 |
| E5 F5 P5 · composite and data | plugins-effectcraft/crates/render/src/pipeline.rs:1000 and plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:101 | plugins-filmcraft/crates/render/src/lib.rs:878 and plugins-filmcraft/crates/render/src/vfx.rs:216 and plugins-filmcraft/crates/render/src/plan.rs:683 | plugins-photocraft/crates/doc/src/lib.rs:645 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51 and plugins-photocraft/crates/compose/src/content.rs:82 |

For resources, capture selected faces at plugins-effectcraft/crates/text/src/fonts.rs:264,
plugins-filmcraft/crates/text/src/fonts.rs:301 and plugins-photocraft/crates/text/src/fonts.rs:204.
A font database generation can trigger a check. Compare the actual faces, including fallback runs.
The adapter obtains the editor build from its own build configuration. Kit fields without native sites are
new obligations at the boundary in D04-contract §1. No source line at these pins implements those guarantees.

### What must be reproducible

For the first reusable profile use a fixed host-reconstructible plan and packet layout, no guest host calls in
plan or run, fixed reservations, deterministic arithmetic and fresh isolated memory per invocation. Fix or hide
tile order, workers and growth outcomes. No residual tile state, relaxed numerical variation, wall time, locale,
ambient randomness, mutable package cache or observable cancellation/fuel. Abort on interruption. Disable
unreproducible expressions, session reads, feedback, guest-visible GPU readback and inference. Admit immutable
authored imports as data. No network. A new input needs a typed reconstruction rule or the profile rejects it.

A trusted fixed recipe can retain graph constants and kernel arguments derived solely from earlier equal packets
and the pinned deterministic program. Rebuild all external fields independently. Never read a recorded answer
as today's answer. If the host needs the guest to learn the plan, run planning again before lookup or decline
reuse. A dynamic plan, unknown profile or unprovable computation cannot serve absent-guest delivery. A supported
live-only route may run fresh with checked inputs and hand-off, without inserting a reusable result.
This deliberately drops D20 §2 general replay. See R20-capture-review §2 and §7, D38-simple-base §3.
R20 counts 38 channels, 21 misses. A digest of a hand-selected subset of delivered fields repeats that error.

### What stays outside D

- Placement ID, document incarnation, native object numbers and reference epoch locate the occurrence.
  Resolve references to semantic inputs. Hide these tokens from guest code. If exposed, bytes enter messages.
- Last issue, progress, Ready, display mirrors, receipt, cache bytes and output hash are consequences. Never
  serialize the whole filter into its own input. A parent's verified output may enter its child, never itself.
- Grant and install epochs, request revision, destination, retry, allocation generation, fence and cancellation
  govern permission and custody now. They are compared live, never reconstructed from a document. Including
  volatile epochs in D would make an unchanged reopen fail. Guest-visible licence answers still enter D.
- Keep scope = (incarnation, occurrence, pinned digest, never-reused evaluation revision, route, authority
  generation). A kit authority generation per binding covers install/remove, enable, grants, revoke and policy
  changes, including external dependencies. Bump even on same-ID replacement and grant restoration.
  The adapter advances evaluation revision on edits, replacement, undo, redo and invalidation. Allocate outside
  history, use a new incarnation on open, persist placement high-water on save and fail closed on exhaustion.
  A queued snapshot keeps its own revision and closure. Live authority still applies to it.
- Compare scope at commit under the same guard as publication. Recheck each reader's entry, binding and rights,
  producer status, all dependencies, active route, exact demand, successful completion and backing. A stale
  waiter cannot authorize another. A historical result, fallback, failed attempt or old Ready flag never promotes.
  A persistent candidate needs trusted issuer or local provenance binding D, recipe, rendition, successful
  outcome and actual output bytes. Verify those bytes on read. A self-consistent supplied file proves no issuer.
  Reauthorize into a new scope only after verification. Never restore a saved Ready or a saved grant.

## Which cache must change

The kit catches changed packets, support, resources, pin, authority, output class and parent results even when
a native edit trigger never fires. It cannot discover a substituted decode, omitted child or unreported font by
hashing what an adapter guessed. Native keys may stay coarse as lookup hints **only** behind independent checks.
For every fast path below, extend the key and carry the checked value, or bypass the path for affected inputs.
An outer digest must be rebuilt from the current closure even on a hit before planning.

### PhotoCraft

- Split authored filter projection from runtime metadata at
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:54. Currently all params enter.
  Hash canonical frame, resolved bindings and native blend fields. Include actual mask coverage, density,
  feather and enabled state where used, including the final mix. The special case at
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:57 covers Equalize only.
- Extend placed and native prefixes at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:40
  and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:602. Keep canvas, mode, depth,
  transform and bytes. Add DPI for physical units, raster ICC as well as SVG, host operations, actual fonts,
  linked content and embedded child roots before lookup. A missing face with retained pixels is historical.
  Check deepest hit at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:626, including
  every skipped prefix. Never cache a failed prefix as identity.
- Carry D through SmartObject.cache, nested outer surfaces, GPU cells and layer thumbs at
  plugins-photocraft/crates/doc/src/lib.rs:882, plugins-photocraft/crates/gpu/src/cells.rs:642 and
  plugins-photocraft/crates/ui-egui/src/panels/layers_tree.rs:1395. Recheck linked bytes on use across reopen.
  Separate historical resampling at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:184.
- Store the final mixed rendition beside authored state under manifest v2. Exclude it even when reading a
  nested document by projecting the child's inputs, then binding its verified output. Do not hash an embedded
  archive containing the very result being proved. On load resolve IDs first, rebuild D from authored data
  and native sources, verify the saved output independently. Writing a receipt leaves D unchanged. With A
  present and authorized an unchanged trusted save can hit after relaunch, else render fresh if possible.
  This fixes the circular rejection independently of the missing-package policy.

### EffectCraft

- An authored field visible to derived Debug already reaches normal layer and reachable comp hashing at
  plugins-effectcraft/crates/project/src/props.rs:257, plugins-effectcraft/crates/render/src/cache.rs:1025
  and plugins-effectcraft/crates/render/src/disk_cache.rs:2095. Preserve prefix cuts. Explicitly add canonical
  bindings, side tables, external authority and parent D to processed layers, nested comps and frame memoization
  at plugins-effectcraft/crates/ui-egui/src/frames.rs:610 and plugins-effectcraft/crates/ui-egui/src/frames.rs:629.
  Bind layer and frame disk entries at plugins-effectcraft/crates/render/src/disk_cache.rs:2072 and
  plugins-effectcraft/crates/render/src/disk_cache.rs:2145. Guard delayed writes and re-keying at
  plugins-effectcraft/crates/ui-egui/src/frames.rs:1515. Ignore legacy unsealed entries.
- Replace nominal decode identity and earlier-frame fallback at E4 and
  plugins-effectcraft/crates/media/src/craft_source.rs:2056. Bind every actual mix contributor at
  plugins-effectcraft/crates/render/src/pipeline.rs:1418. Carry bake source, scope and rendition to proxy
  attachment at plugins-effectcraft/crates/engine/src/render_queue.rs:952. An intentional snapshot stays frozen.
- Include nested reads in expression buffers at plugins-effectcraft/crates/expr/src/sample.rs:90, composition
  thumbnails at plugins-effectcraft/crates/engine/src/session/render.rs:162 and GPU work at
  plugins-effectcraft/crates/gpu/src/deferred.rs:224. Version analysis and Roto inputs at E5 and
  plugins-effectcraft/crates/engine/src/analysis/roto.rs:359. Reject legacy fallback on solve or reuse at
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:495. Recheck even if authored frame data match.

### FilmCraft

- Key original versus proxy, actual content and emitted row at F4 and
  plugins-filmcraft/crates/engine/src/media_pool.rs:317, plugins-filmcraft/crates/engine/src/media_pool.rs:462.
  No earlier substitute at plugins-filmcraft/crates/codecs/src/gop.rs:1097. Resolve temporal prefixes including
  skipped effects at plugins-filmcraft/crates/render/src/vfx.rs:47 or refuse. Include nested angle and media
  roots in stabilization at F5. Direct relink clears analysis at plugins-filmcraft/crates/engine/src/relink.rs:427.
  That misses an unchanged outer clip over a changed nest or plugins-filmcraft/crates/engine/src/media_watch.rs:423.
- Propagate through sequence items at F5, multicam at plugins-filmcraft/crates/render/src/multicam.rs:73,
  frame and thumbnail lookup at plugins-filmcraft/crates/ui-egui/src/frames.rs:61 and signal cache at
  plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:92. Extend segment identity at
  plugins-filmcraft/crates/render/src/preview.rs:307 and plugins-filmcraft/crates/render/src/preview.rs:322.
  A depth sentinel cannot prove a child. Verify stored segment bytes, relative offset and closure before
  plugins-filmcraft/crates/ui-egui/src/frames.rs:1620. Live captions are a subsequent composition.
- Carry checked output through GPU plans and prepared encoder input. Frame index and dimensions alone cannot
  key an attempt. See the export walk below. Raw source thumbs remain source-only when they have no live child.

### Sibling readers and records

EC reads a PC composite or individual cached layer at plugins-effectcraft/crates/media/src/pcraft.rs:109
and plugins-effectcraft/crates/media/src/pcraft.rs:124. FC reads a full composite at
plugins-filmcraft/crates/media/src/still/pcraft.rs:17. Bind member, bytes, profile conversion and originating
closure through their media, proxy, thumbnail and composite caches. Until they can verify it, refuse affected
live reads or import an explicitly baked independent image. A historical preview is never ordinary footage.
Require an envelope understood by every reader, including readers that extract a PNG without opening the
manifest. Withhold unqualified members. Roll out refusing readers first, then manifest v2 writers. If old
readers can bypass the floor, block that carrier until isolated. D08-photocraft-r2 §5.1 v1 loses this vote.

R22-derived-review “Survival through native entry points” gives a minimum count of six persistence joins.
Serialize the exact owner, reader edges, chunks, input recipe, seals and referenced pages with each snapshot.
Pin their closure through recovery, queue, history, rotation and collection, then validate on read.

| Editor | Save and load | Recovery |
|---|---|---|
| EC | plugins-effectcraft/crates/engine/src/cmd/file.rs:107 and plugins-effectcraft/crates/project/src/item.rs:372 | plugins-effectcraft/crates/engine/src/settings/session_settings.rs:369 |
| FC | plugins-filmcraft/crates/engine/src/commands.rs:5797 and plugins-filmcraft/crates/format/src/project_folder/editor.rs:689 | plugins-filmcraft/crates/engine/src/autosave.rs:706 and plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:212 |
| PC | plugins-photocraft/crates/format/src/convert.rs:261 and plugins-photocraft/crates/format/src/store.rs:460 | plugins-photocraft/crates/format/src/autosave.rs:223 |

Also guard old writers by expected head. Remap every edge on load, copy, import and restore, including
provenance-only readers. Keep an unresolved owner visibly unbound. Deletion cannot retarget by list position.
Protect hand edits with a baseline per adopted lane. Undo restores authored edges, never rewinds allocation
or silently swaps the committed analysis head. Checkpoint compares both input D and the expected record head
atomically. Cancel drops only uncommitted work. Reject holes, overlaps and missing predecessors.
An absent producer need not erase independently adopted authored data. Keep a saved data reader distinct
from a live effect. Permit a producer-free read only under an independently approved record policy with
trusted closed proof, exact producer pin in the record, verified current inputs and authorized reader.
Absent that policy, refuse live use. Never require executing a missing producer to open the document.
Source-only chunks exclude placement mapping unless exposed. Validate projection separately at the receiving
cut. A trim that changes no source inputs may still invalidate a span solve. No universal trim promise.

## Same ID, different bytes, no refresh

Fixture assumptions for each editor: enabled A produced a distinctive result. Remove A, install B under the
same ID, even grant B. Keep the document pinned to A. No other A installation. The authority generation and
evaluation revision change before the next read. The old result can remain visible only with a historical badge.
The following outcomes apply under the proposed initial policy. They do not describe successful tests.

### PC smart filter

Place A, resize, let A finish again. Save the mixed result. Swap builds. Registry replacement by ID is visible
at plugins-photocraft/crates/plugins/src/registry.rs:22. Stage purge at
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:100 leaves the materialised layer intact.
Both arms therefore check before reading that layer. The resident arm also rejects any attempted stage hit.
The purged arm cannot run A on a miss. B never runs for A.

| Sink | Stages resident | Stages purged | Boundary |
|---|---|---|---|
| ORA solo layer PNG | Refuse A before member write | Same refusal even with the old layer surface | plugins-photocraft/crates/io/src/ora.rs:602 |
| ORA merged and thumbnail | Reject affected flatten and whole archive | Same, no partial archive | plugins-photocraft/crates/io/src/ora.rs:685 and plugins-photocraft/crates/io/src/ora.rs:689 |
| Native Save | Preserve A, authored inputs and historical cache. Omit unqualified current previews and full composite | Same preservation even without stages. Never mint a new receipt | plugins-photocraft/crates/format/src/convert.rs:187 and plugins-photocraft/crates/io/src/lib.rs:1439 and plugins-photocraft/crates/io/src/lib.rs:1575 |
| PSD | Refuse before cached or unmixed layer and merged output | Same refusal. A filter-drop warning cannot authorize a bake | plugins-photocraft/crates/io/src/psd_export.rs:1256 and plugins-photocraft/crates/io/src/smart_map/export.rs:369 |

After relaunch with only B, preserve and refuse as above. With authorized A restored, verify the original
trusted result or rerun A. With explicit repin and consent to B, D changes, recompute the whole affected
prefix and all consumers. ORA and PSD still require an approved bake and format checks. An independent
destructive adoption already stored as authored pixels has no live A dependency.

### EC disk and FC export

- EC resident: the disk short circuit at plugins-effectcraft/crates/ui-egui/src/frames.rs:2156 must resolve
  the current pin before serving a frame. Refuse A even on a matching document memo and matching disk bytes.
  Reject in-flight writes, stale RAM and proxy aliases. Purged: layer lookup and render also need A, so refuse.
  File existence at plugins-effectcraft/crates/export/src/lib.rs:388 cannot skip the check. With an approved
  B repin render fresh and carry through plugins-effectcraft/crates/export/src/encode.rs:174 to drain.
- FC resident: check the queued snapshot's own A before export. A warm preview cannot qualify a writer.
  Discard prepared YUV at plugins-filmcraft/crates/export/src/encoders.rs:438 from another binding even at
  the same ordinal. Purged: CPU and GPU float at plugins-filmcraft/crates/export/src/pipeline.rs:250 and
  plugins-filmcraft/crates/export/src/pipeline.rs:350 cannot resolve A either. Refuse the complete publication
  including captions at plugins-filmcraft/crates/engine/src/export_tools.rs:509. Direct RGBA stays disabled
  for affected sequences at plugins-filmcraft/crates/export/src/pipeline.rs:288. A live B repin does not
  rewrite an A queue item. A newly queued B snapshot may render fresh through a qualified writer.

If A is still installed side by side, the A pin continues to select A after a fresh authority check.
A denied A refuses even if B has the same version string. Never infer a repin from registry order.

## Cost and hand-off choice

D20-saved-results §1 already includes everything exposed, even immaterial controls. With identical packets,
scope and profile, expected extra misses from replacing transcript comparison by its digest are zero by
construction, assuming collision resistance. Loss comes from wider packets and narrower supported profiles.
The following are scenario estimates against a successful selective D20 verifier, not measured hit rates.

| Workflow | Assumed counts | Incremental loss estimate |
|---|---|---|
| EC Smooth, edit a future key outside evaluated times | 100 earlier samples, no lane structure exposed, unchanged support | 0/100. If the adapter unnecessarily sends whole lanes where D20 exposed evaluated values only, 100/100 |
| FC trim, source-indexed track | 120 previously reusable source chunks still requested, span hidden from source producer | 0/120 source chunks. If span is newly exposed to all chunks, 120/120. Recompute cut projection separately |
| PC static filter over a dynamic probe child | 10 otherwise equal saves whose branch D20 could reconstruct, guest absent | 10/10 absent-guest hits lost under the fixed profile, even if every recorded probe would match |

Separate policy cost: with missing-guest delivery disabled, all otherwise eligible missing-guest deliveries
stop. Do not count them as cache misses. Measure real edit traces and refusal reasons per D10-evidence §2.

UHD arithmetic inputs: 3840 × 2160 pixels, four channels, five distinct full inputs, one output, tightly packed.
At two bytes/channel one plane is 66,355,200 B. Hashing all five inputs per output costs 331,776,000 B
(316.40625 MiB). With output add 66,355,200 B for 398,131,200 B. Four bytes/channel doubles those totals.
With trusted immutable identities, input pixel bytes rehashed on a hit count zero. Five SHA-256 roots feed
5 × 32 = 160 B plus actual framed metadata. Example estimate with 2,048 B of other canonical bytes is
2,208 B per output. This excludes source issuance, packet construction and custody checks. If each entering
plane needs one content pass, a sliding window adds 66,355,200 B per step after warm-up. Verify stored bytes
again at mutable boundaries. A paired terminal qualification over RGBA16F adds 2 × 66,355,200 = 132,710,400 B.
No bandwidth or latency claim. Charge native work, reservations and device visits separately under D04 §3.

**Decision: keep D21's ordered receipt graph with D33 custody at runtime.** Fold checked nodes into roots as
soon as their readers retire. No second durable graph or author API. A bare D38 sink tag can be copied onto
wrong backing, or survive a changed child after conversion. A move-only lease carrying the checked root is
enough at a qualified terminal only when its construction already enforced those parent checks.

The dispatcher fixes expected ticket, parents, recipe, target, part, attempt, pass, ordinal, destination and
encoder instance independently of cache selection. Each conversion seals its actual ordered parents and output
allocation, write generation, views, offsets, strides, signal and completion fence. Construct the call from
the verified borrow. On retry retire old prepared entries. Hold delayed views to matched completion. Reconcile
all members, acknowledgements and drains before a guarded commit. Opaque submission proves submission only.
Use paired independent observations of actual terminal bytes in qualification and retain byte checks across
mutable storage. See D23-lease-evidence “Verdict and amendment to D21”, D33-receipts-and-long-tail §2 and
D13a-temporal-r2 “Identity and native patch list”.

## Falsifiers

Count eight fixtures. Run each through its real reader, independently capture the selected operands, result,
producer call count and committed member set. A refusal must leave the prior destination intact.

| Fixture | Required observation | Cheapest wrong implementation rejected |
|---|---|---|
| Replace the build under the same id, then export with no refresh | Both cache arms above, plus relaunch. No A-as-current or silent B. Preserve the native document | Trust Ready or purge stages on install |
| PC unchanged save twice, reopen, then vary DPI, raster ICC, host build and font independently | Identical D on unchanged authorized control with verified reuse. Each relevant change misses even through a native prefix | Hash params including receipt, or trust placed_key |
| Swap a linked child under a nested PC smart object and an inner FC angle, hold outer IDs fixed | Invalidate outer surface, sibling footage, proxy, thumbnail, scopes and analysis. Reject an earlier decoded row | Hash only immediate source descriptor or requested time |
| EC warm layers, RAM, disk and delayed re-key. Revoke then restore during queue and undo branch | Old waiter and delayed write fail, new authorized request checks its own snapshot. Pin-only and grant-only arms differ | Rely on Debug or document revision alone |
| Closed profile packet mutations | Change only span, run args, LUT bytes, licence answer or tile schedule. Reject pooled history and variable memory outcomes | Hash only plan or the original selector list |
| FC equal-size wrong YUV after pending and retry, plus a terminal plane swap | Reject before acceptance, no caption escape. Require actual drain and all parts | Copy a sink tag or key prepared planes by index |
| Record-only page, checkpoint race, trim, delete, undo, duplicate and recovery through old rotation | Keep last committed head, reject stale writer, preserve covered source chunks and edited lane, deny unbound sibling entry | Trust partial settings, shared package rights or a session table |
| Replace stored pixels and recompute an untrusted digest, then try an old writer and a sibling reader | Reject forged current output, preserve original file and prevent extraction as live footage | Trust self-consistency or only bump the manifest number |

## Literal rule replacements

These are proposed edits to the named sections at ed2af48. Quoted blocks are replacement text.
The tuple and closed profile above are normative references. Keep independent evidence and resource limits.

**D04-contract §1, replace the eligibility bullet and Publish cell rule.**

> The kit decides eligibility using D40 at lookup, insertion, device submission and every hand-off, including
> Save and final commit. The editor supplies the requested snapshot and actual native inputs and holds the
> commit guard. Compare live authority generation, occurrence, exact package pin, evaluation revision, route,
> demand, open consumer and cancellation. Require a successful checked result for this binding. Publish once
> per authorized ticket or discard. Recompute an ineligible hit when allowed, otherwise refuse by name.

**D04-contract §2, replace the concluding rule and the cache instructions in §2 and §5.**

> Carry D40 through all dependent caches, including skipped prefixes and materialised results. Native keys
> locate candidates. Validate before consumption. Preserve editable state without the guest and mark retained
> historical views. Live delivery requires the exact authorized build. Explicitly adopted pixels are authored
> inputs. A missing live build stops delivery, including from saved results.

**D20-saved-results §1 decision, §2 eligibility and §§4–5 capture and verifier rules.**

> Reuse a saved sample only under the D40 closed profile. Persist the trusted producer binding, versioned
> reconstruction recipe, input digest, signal, coverage, outcome and output content root together. Rebuild
> every framed input and native dependency from the requested snapshot. Verify actual bytes and current
> authority independently. An unknown field, unresolved selector, untrusted issuer or unequal digest denies
> reuse. Recompute when possible. Preserve historical content otherwise. Missing-guest export is disabled.
> Dynamic observation replay remains experimental. Legacy hashes are lookup hints only.

**D21-receipts §2, replace the acceptance introduction and predicate with this rule, retaining D33 §2 checks.**

> Accept a part only when the independently issued binding matches the live scope, D40 input digest, exact
> expected reads, target and approved route. Require D33 custody and call checks on the sealed child, ordered
> ancestry, actual signal, views, part, attempt, pass, time and reader. A reuse binds the original verified
> result to this new use. Require paired byte evidence in qualification and across mutable boundaries, or
> refuse the byte claim. Qualified immutable readers may consume the checked lease. Submission alone never
> establishes completion. Publish only after exact set reconciliation and successful drain under current rights.

**D22-derived-data §4.1 RecordStamp and fingerprint meaning, §§4.4–4.6 validity and access, §6.3 reuse.**

> RecordStamp holds the D40 reconstruction recipe and input digest for the head. Each chunk carries its own
> recipe and digest in place of a settings fingerprint. Verify chunk bytes, coverage, parents, predecessors
> and current reader binding before use. Recompute validity on read. Missing coverage is Missing, changed
> input is Stale, absent permission is Denied. Validate source data separately from cut projection. Install
> atomically against both expected head and inputs. Keep committed checkpoints on cancellation. Every reader
> needs its own authorized entry and binding even within one package. A historical record cannot qualify a
> live delivery. Preserve owner edges, retained revisions and page closure through every native carrier.

## Ownership and release

D04-contract r2 §§1–2 and §5 assign native integration to editors. D11-release-plan §1 K-06 assigns key
content to the kit but rechecks only at publication. PC-P2 owns native stage repair. D08-photocraft-r2 §§3–6
lets engine preflight prove eligibility from stage keys. Resolve this by making the kit own the tuple, profile,
decision and authority generation. Adapters own complete input projection, trigger coverage and atomic hand-off.
Native producers own actual backing and emission evidence. D10-evidence §§2–3 owns independent measurements
and exact identity checks. A warm hit count or close pixels cannot establish validity.

Earliest blocked exit is D11 §2 P0, PC-P2 and X7, including missing/failing native effects with warm surfaces.
Native work can start independently. P1 K-06 is the first guest gate. P3 needs safe durable carriers, P4 needs
PC manifest v2 and refusing prior readers. P4 can ship preservation with refusal. K-16 and X6 must qualify
each saved-delivery route separately before any exception in P5 or P7.

Also revise D06-effectcraft-r2 §§3,7,10 per R06b “Cache identity, clocks and decode”, D08 §§4–7 per R08b
§§3–6, D11 §§1,2,5,6 and D38 §8's sink simplification. D20 §6 estimates and §8 probes need new measurements.
D22 §7 cannot infer consumer correctness from producer success. D33 §2 supersedes the original D21 lease
assumptions. Keep D13a-temporal-r2 emission requirements. No acceptance or version freeze follows from this draft.

**Owner decision.** Keep export blocked when the exact build is missing, or later allow an explicitly labelled
saved rendition after X6, trusted closed capture, matching inputs and independent permission to deliver saved
content? Recommend blocking initially. Any later exception authorizes only that verified saved output under
its own policy, never revoked rights, a new live evaluation or silent substitution by B.
