# D19 · Placement record (revision 2)

> **Integrator note (Fable, 15 December 2026).** Astra lead pass A8, written 07:42 UTC. Revision 2 of
> [D19](D19-placement-record.md): Astra votes for native lanes plus a stub in all three editors and **withholds
> acceptance of durable writes** until an independent review and installed-reader tests. 88 dispositions: 55 accepted,
> 21 accepted with change, 5 rejected, 7 open. It rejects the claim in [D27](D27-native-lanes.md) that lanes convert
> to an opaque record without loss; the independent check [R27](R27-storage-review.md) reaches the same conclusion
> separately. New objection A8-O1. Revision 1 stays in place so that review citations keep resolving. Checked on
> receipt: no private paths, line lengths, links. Fable's vote is owed. Not yet reviewed as a whole. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task A8 · EffectCraft (EC) 212e73e0a0af, FilmCraft (FC) 9a5b06ca4b9f,
PhotoCraft (PC) f488dbacd4bb, kit 7c9c70be34e1, plugins-home 572b6c3.
Astra lead draft, revision 2, not reviewed; source reading and arithmetic only.

I withhold acceptance of durable writes. This replaces r1 as my proposal. No implementation, installed test, capacity or
compatibility is credited. All quantities below are **arithmetic**, including proposed bounds, fixture inputs and
counts. No performance estimates. Versions, type widths, row IDs, pins and locators are labels. Source observations
describe the pins. All instructions and types describe proposed changes.
## 1. Decision and independent checks
Vote **L in EC, L in FC, L in PC**. Give each value one home. Keep the editor's native evaluator and edit commands. Add
a bounded stub for what survives uninstall, a host slot for every non-lane edge and, only when used, a document table
for shared results. A gain effect needs a declared scalar and processing code. The host supplies its default, control,
slot, pin, save and missing row. No author codec, migration callback, record API or extra permission for that example.
Repeat in PC with static gain. Disable, reopen without the package, restore exact bytes and edit again. Include blob
examples only on a qualified managed destination.

P (r1) duplicates key semantics and needs live projections even during offload. N (R03) leaves opaque edges, no
missing-lane value home and no carrier rule. Repairing those holes gives L. L still needs native work for each offered
representation, but removes a portable evaluator, per-edit projection and second key store. Keep no binding map for
fixed ports, widget writes, measured fallback, issue log or saved success flag here. Defer portable animated presets to
their own exchange contract. No automatic conversion of replaced plugins.

### What the lanes actually hold
My D27 row checks use these definitions and evaluation branches directly.

- EC E = plugins-effectcraft/crates/keyframe/src/value.rs:303 and :356 (hold versus interpolate).
  plugins-effectcraft/crates/project/src/props.rs:60 saves value, keys, expression, UI and flags.
- FC F = plugins-filmcraft/crates/project/src/keyframe.rs:12 and :97, with evaluation at
  plugins-filmcraft/crates/project/src/keyframe.rs:286. Map at plugins-filmcraft/crates/project/src/effect.rs:133.
- PC J = plugins-photocraft/crates/doc/src/lib.rs:702, plugins-photocraft/crates/format/src/convert.rs:600. JSON
  survives as values. That alone proves neither typing nor exact number transport.

| D27 | EC | FC | Offer decision |
|---|---|---|---|
| 1 | E304 scalar f64 | F13 float f64 | Finite only, require bit round trip. |
| 2 | E304 | F13 | Integral domain through ±2^53. 2^53+1 aliases, use decimal text for full i64. |
| 3 | E309 bool | F20 bool | Hold. |
| 9a | E305 Vec2 | F18 Vec2 | FC null becomes Auto NaN. Reject in Craft lanes before native repair. |
| 9b | E306 Vec3 | absent | EC native, FC held constant only. |
| 14 | E308 straight f64 | F19 f32 | Fixed space and alpha per lane. Refuse out-of-domain or lossy import. |
| 16 | E316 gradient | absent | E362 pairs by position and count. No animated stop identity credit. |
| 17 | absent | F24 curve | FC holds, no promised knot editing by ID. EC constant if codec exists. |
| 20 | E311 enum | F21 choice | Index alone changes meaning on reorder. Freeze ID list or use text IDs. |
| 23 | E317 Str | F22 Text | Hold and bound UTF-8. |
| 34 | E317 | F22 | Decimal text for u64 seed parameters, independent of placement seed. |

Row 26 exception. EC's Layer at plugins-effectcraft/crates/keyframe/src/value.rs:315 is a real native edge. Both base
and keys remap at plugins-effectcraft/crates/engine/src/cmd/project_items.rs:253. Preserve None and NO_LAYER separately
(plugins-effectcraft/crates/project/src/item.rs:35). FC has no ClipId lane. PC clones J without walking references. Use
typed host fields for those two and all other remappable kinds, including ParamRef and asset selectors. A file picker
stores a logical binding, never ambient file authority.

PC exception. Use a checked map inside the Craft variant of the existing params position. Reject duplicate keys before
serde_json::Value, wrong tags, noncanonical integers and hidden IDs. Use decimal and bit strings even for constants.
Validate replacements at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:181. Extend
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51 beyond command and params. No animation,
links or expression capability follows from the bag. Buttons persist nothing in any editor.

**Dissent on lossless L → P.** FC EaseIn and EaseOut are different stored modes. The incoming handle can depend on the
previous key's mode, even with identical following keys. See plugins-filmcraft/crates/project/src/keyframe.rs:127 and
plugins-filmcraft/crates/project/src/keyframe.rs:380. Bezier and ContinuousBezier can evaluate alike but differ on edit.
P has Hold, Linear, Cubic and flags, with no FC mode discriminator. More decisively, L can hold an independent
source-owned transcript with two readers after emitter deletion. PlacementV1 has no such owner or reader grammar. See
plugins-home/docs/system/plan/design/D19-placement-record.md:128. In reverse, FC lacks EC mute and roving, PC lacks
keys. Withdraw dissent after host-only L → specified P → L preserves all modes, edit behaviour, UID links, orphaned
source record and readers without an unspecified side channel. Reopen the L vote if a required animated transfer or
first-effect edit fails the native fixtures and a simpler projection passes.

### Twelve events and the least storage they force
| Event | Required witness or refusal |
|---|---|
| First save | Reopen exact pin, native defaults, keys and state. No invented persistent key ID. |
| Old autosave | Disjoint names and roots survive old rotation and discard. |
| Old open | Native floor blocks editing before any rewrite. Footage is a separate read. |
| Duplicate | New owner, copied owned records and remapped internal readers. |
| Other document | Approved fragment, fresh namespace map, external peer unbound or refused. |
| Extract | Reach peer through host edge, exclude unrelated private bytes. |
| Undo joint edit | Restore lanes and private state together, recompute derived validity. |
| Replace package | Direct lane migration or refusal. Keep retired fields. |
| Missing package | Inert row with display name, exact bytes, bypass, delete and restore. |
| Expression | EC resolves real property in editor and worker. Refuse unsupported modes elsewhere. |
| PC renumber | Rewrite all typed layer edges before any lookup. |
| Second reader | Resolve table revision without producer code, subject to schema and authority. |
## 2. Proposed grammar
One logical four-field frame per ordered owner. Reserve a fresh record_version (candidate 2 for StubV1) to avoid the r1
payload meaning. No number reserved. Native variants below specify the wire embedding. Id = nonzero u64, V = nonzero
u32, H = SHA-256, B = BLAKE3, Bytes = bounded octets, ? = nullable, Map = unique ordered keys, Set = sorted unique
array. Names and pin text use plugins-home/docs/system/persistence.md:296. Other ID aliases below use Name unless
explicitly numeric.
```text
StoredPlacement { id: Id, bypass: bool, record_version: V, payload: Bytes }
Profile { id: Name, version: V }
KindVersion { name: KindName, version: V }
EntryPin { package_id: PackageId, entry_id: EntryId, kind: KindVersion,
           package_version: SemVerText, package_digest: H }
StubV1 { pin: EntryPin, entry_state_version: V, semantic_profile: Profile, lanes: Profile, seed: u64,
         retired: Set<ParamId>, held: Map<ParamId,Constant>, opaque_state: State,
         display: Text, extensions: Map<Name,Bytes> }
Constant { type: Name, value: CanonicalValue }
State = Inline(Bytes) | Detached
Slot { craft_plugin: StoredPlacement, constraint: Profile, refs: Map<RefId,Target>,
       records: Map<Name,Id>, state_object: Member?, blobs: Map<Name,Blob> }
Target = Node(scope: Scope, key: NativeKey, contract: Profile)
       | Param(placement: Id, param: ParamId, contract: Profile)
       | Asset(key: NativeKey, digest: H, role: Name) | External(digest: H, role: Name, label: Text)
       | Record(id: Id, contract: RecordType, channel: Name?) | Unbound(contract: Profile, label: Text)
Scope = Composition(Id) | Sequence(Id) | Document
NativeKey = Layer(Id) | Clip(Id) | Track(Id) | Item(Id) | Contents(Id) | Asset(Id)
Member { digest: H, length: u64, object: NativeObjectKey }
Blob { length: u64, pages: Vec<H>, digest: H }
Root { namespace: Namespace, placement_high: u64, record_high: u64, records: Map<Id,Record>,
       members: Map<H,Member>, provenance: Map<NativePath,Adoption> }
Namespace = 16 random bytes
```
Root is optional until first use. Serialize namespace as lowercase hex. Fresh independent file lineage gets a fresh
namespace. Snapshots carry their origin. Never join open files on that field alone. NativeObjectKey is the destination's
checked content key, never a path supplied by a guest. NativePath is a typed native owner chain plus stable field IDs,
never a vector position. Require stable keys. Encode NativePath map keys as base64 of canonical path bytes. For a
content-hash-only asset use a host-assigned Asset ID mapped to its digest, or withhold that binding.

Keep canonical payload rules at plugins-home/docs/system/persistence.md:387, including every fixed field, byte-sorted
keys, no whitespace, finite normalized binary64 hex, decimal strings for wide integers and standard padded base64 for
bytes including the outer payload. Use its ParamValue grammar at plugins-home/docs/system/persistence.md:407 for
Constant, excluding references recursively. Only registered constant schemas qualify. Tag new unions with snake-case
`type` and `value` (null for unit, named fields as objects, single unnamed argument as its value). Numeric map keys are
shortest decimal strings. Native lanes keep their native encoding. Check raw tokens before typed decode. Reject
duplicate fields and trailing data. Unknown ignorable extensions contain no edges. Change record_version for critical
payload shape, profile version for meaning or lane mapping, carrier for any new reference, object, required field or
owner grammar.

Require state_object exactly for Detached. Inline is empty if absent. Index all objects in members. No host IDs, paths,
remappable edges or result caches in state, held or extensions. Guests address host resources by declared logical names.
Host walkers find all dependencies without interpreting payload bytes. Keep members by digest with exact length and
object verification. The referencing field fixes the role. Hash each decoded page and hash canonical {length,pages} for
Blob. Same bytes may have several roles, checked separately.

**Pin.** Use plugins-home/docs/system/engine.md:402. SHA-256 over `craftplugin/1`, a zero octet, u32 LE file count, then
regular files sorted by path bytes, each u32 LE path length, canonical UTF-8 path, u64 LE uncompressed size and raw
SHA-256 of its content. Verify membership and bytes including plugin.json. Repacking does not change the pin. Compare
full version including build, digest, entry and kind. Check external pack digest separately. No local grant, decoder,
kernel version or bit-exact output is implied.

**Lane profile.** Materialize defaults including hidden ones. Freeze mapping, unit, precision, domain, ordered choice
IDs, allowed animation and companion names per entry schema and profile. Use ParamId as EC match ID or FC key, reserve
`$` prefix outside author grammar for host companions, e.g. `$size.x`. Look up exact IDs, never presentation aliases.
Preserve one home through retirement. A held constant is allowed only for a missing native kind with an offered constant
codec. PC uses J instead. Missing codec, unsupported structure or required animation means no offer. Do not encode an
evaluator in a string. Retired IDs keep their original lanes, keys and references inert, never reused. Preserve
references to retired inputs as unresolved. Hosts resolve links, overrides and expressions before serving values.

Address native keys within a snapshot by owner, lane and exact native tick. Require unique times. Treat retiming as a
lane edit with expected old revision. Withhold stable-key handles across edits unless the native profile supplies them.
This narrows A6. Use full authored lane hashes for changes to structure. For evaluation seal the actual resolved values
and their dependencies at each observed time. Include underlying keys only when observed, e.g. a key query. Publication
checks the same occurrence, pin, profiles, revision, consumer and current grants. A queued snapshot keeps its own
immutable closure and rechecks grants.

**Limits, arithmetic.** Proposed tighter profile under plugins-home/docs/system/persistence.md:486. Count before
allocation, edit and save. Smallest applicable bound wins. No simultaneous capacity guarantee.

- Stub ≤256 KiB including base64 subfields. Inline private bytes ≤64 KiB decoded, whole private state ≤1 MiB
  on managed storage. Larger than inline requires Detached. No large-frame escape for held. Name display ≤256 UTF-8
  bytes, text ≤64 KiB, ≤64 extensions each ≤256 KiB before aggregate check.
- Each inline owner or record ≤16 MiB including native lanes and framing. All added inline data together ≤64 MiB per
  document including edges, record table, proofs and expansion. Enforce both decoded and actual serialized sizes. 16 MiB
  alone in base64 costs 22,369,624 B, so the raw allowance is smaller. Each added structure depth ≤32. ≤16,384
  placements and ≤16,384 records per document.
- ≤512 lane IDs including retired and companion IDs, ≤512 refs per use including native ones. ≤32,768
  keys total per placement, also bound by native limits and byte fit. No bytes-per-key promise.
- Head ≤1 MiB, detached typed analysis ≤16 MiB, each blob or record body ≤1 GiB logical. Pages 1 MiB except
  final short page. Distinct managed bytes ≤1 GiB per package per document including retained revisions. Same separate
  bound for host objects. Reserve scratch, backups and both generations.
- FC flat and reconstructed project ≤256 MiB (plugins-filmcraft/crates/format/src/lib.rs:69). PC manifest ≤256 MiB,
  object ≤1 GiB, total decoded objects ≤16 GiB under a7dccb62a088
  (plugins-craft-libs/crates/pcraft-format/src/limits.rs:50). Enforce item and nesting limits. ZIP ≤4,294,967,295 B
  and ≤65,535 entries with headers (plugins-photocraft/crates/format/src/store.rs:41). No inferred EC whole-file
  capacity. Require a bounded native read and measured operation budget.
- Flat EC and FC admit self-contained inline state and small record heads only. No detached dependencies until managed
  storage qualifies through recovery, transfer and collection. FC folder and PC ZIP/directory are candidates. Refuse
  before edit with route and needed storage named if a mandatory route cannot fit.
## 3. Ownership, copying and native seams
Live key = open incarnation, immutable revision, nested occurrence path, placement ID, port, evaluation generation and
route. Same nested definition means one authored owner and possibly many evaluations. Persist only document-scoped IDs.
EC and FC placement_high is a projection of the existing allocator (highest reserved, next strictly greater), PC
persists both marks independently. Raise checked marks past all retained, imported and restored IDs, including skipped
branches. Exhaustion refuses allocation. Move keeps identity. Snapshot clones preserve IDs. Every independent insertion
gets fresh IDs, even if the source was cut. Continuing split side keeps IDs, the other gets new ones. Validate before
evaluation or commit, including scripted edits, then on save. A missed copy path must fail before any visible result.

**Duplicate on load.** Open read-only and offer a reviewed repaired copy. Example: two filters share ID x and a camera
has only x as producer. Reordering before save defeats first-wins. Show both owners, allocate fresh IDs to all ambiguous
owners, retain payload bytes, remap provably local edges, explicitly unbind or ask to resolve every ambiguous edge and
invalidate affected proof. Refuse repair if hidden associations, conflicting object claims or missing evidence prevent a
safe copy. Revalidate and reopen separately. Never overwrite the original. No notice-only editable repair. A valid
duplicate command must never need it.

**One walker per editor.** Capture ordered roots from one immutable revision. Close over inactive and retired edges,
lane values and keys, expressions and overrides, native sources, masks, nested contents, transition handles, records,
provenance, profiles and exact objects. Track visited namespace and ID, retain cycles without scheduling them. Show
extra inclusions and external media needed. Require permission to copy sensitive state and added dependencies. Build
from empty by allowlist, including root metadata. Exclude unrelated history, diagnostics, paths, grants, installations,
model packs and private candidates. Allocate the entire destination map first, separately per paste target. Then rewrite
every typed edge, including record history, before lookup. Never substitute a matching number. Preserve an intentional
shared source in scope. Missing peers become Unbound where legal or the operation stops. Unknown closure blocks subset,
pruning and remap. Reject dynamic expression transfers whose dependencies cannot be proved.

Copy uses a versioned native fragment with origins, lanes, profiles, clocks and closure. No guest access to the raw
fragment. Cross-document drag copies first, removal separate. A standalone extracted document may keep local numbers
under a fresh namespace, deriving marks from the exported set. Cross-editor v1 permits only a qualified static
projection, e.g. unary EC gain to PC at identical stage, units, signal, mask and profile. Carry exact pin, seed, values
and authorized compatible state. Reject any unrepresentable retired data, reference, record, expression, clock, keyed
track or transition. Offer deliberate native bake separately. Missing code may travel inert within a known lossless
profile. Redo uses saved data only.

### EC · candidate schema 3, including compact and XML
- Add `GroupKind::Craft { slot: Slot }` at plugins-effectcraft/crates/project/src/props.rs:192. Allocate at
  plugins-effectcraft/crates/project/src/item.rs:221. Ordered PropGroup children are Property lanes. UID is placement ID
  and enabled is inverse bypass. Encode matching frame mirrors from those fields, reject disagreement. Child UID is
  native, ParamId remains stable. Layer refs live once in Value::Layer. Scope peers to composition. Other edges in Slot.
  Extend exact effect lookup beyond aliases at plugins-effectcraft/crates/expr/src/host.rs:290. Preserve Essential
  targets at plugins-effectcraft/crates/project/src/props.rs:198.
- Check JSON schema before plugins-effectcraft/crates/project/src/item.rs:398 repairs, also after XML extraction at
  plugins-effectcraft/crates/engine/src/interchange/xml_project.rs:248. Reject duplicate XML members before :203 inserts
  and validate :93 output. Include Root in counter and equality at plugins-effectcraft/crates/project/src/item.rs:330
  and :346. Check all writes at plugins-effectcraft/crates/engine/src/cmd/file.rs:107 and
  plugins-effectcraft/crates/project/src/item.rs:372. Replace empty-on-error at
  plugins-effectcraft/crates/project/src/item.rs:385. Include autosave at
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:369 and recovery at :474, queue and offload at
  plugins-effectcraft/crates/engine/src/render_queue.rs:756 and
  plugins-effectcraft/crates/engine/src/background/offload.rs:755. Require release read-back.
- Return old → new UID map from plugins-effectcraft/crates/project/src/props.rs:589. It currently changes descendants
  without rewriting override lists. Fix group duplicate at plugins-effectcraft/crates/engine/src/cmd/prop_groups.rs:312
  and effect duplicate, capture and paste at plugins-effectcraft/crates/engine/src/cmd/effect.rs:939, :1076 and :1158.
  Replace foreign-ID clearing at plugins-effectcraft/crates/engine/src/doc_state.rs:202 with explicit fragment bindings.
- Layer reid, duplicate, property paste, link paste, layer paste, split and work-area tail at
  plugins-effectcraft/crates/engine/src/cmd/edit.rs:101, :157, :412, :549, :638, :703 and :813. Also visit
  plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:145,
  plugins-effectcraft/crates/engine/src/cmd/app_more.rs:651 and
  plugins-effectcraft/crates/engine/src/cmd/footage_panel.rs:172. Composition copy, including dangling matte, at
  plugins-effectcraft/crates/engine/src/cmd/project_items.rs:240. Re-scope precompose, delete, copied layer sets and
  unprecompose at plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:236, :505, :541 and :606. Recheck links
  inside and outside each moved set.
- Import both items and roots at plugins-effectcraft/crates/engine/src/cmd/import_project.rs:72. Replace unchecked
  reliance on offset saturation at plugins-effectcraft/crates/project/src/essential.rs:847. Preserve NO_LAYER across
  :866. Gate templates and presets at plugins-effectcraft/crates/engine/src/cmd/essential.rs:839 and :972 and
  plugins-effectcraft/crates/engine/src/cmd/animation.rs:93 and :291. Refuse incomplete projections.

### FC · candidate schema 23, folder layout 3 and separate checkpoint version
- `EffectUse = Native(EffectInstance) | Craft { slot: Slot, params: Map<ParamId,Param>, masks: Vec<Mask> }` at
  plugins-filmcraft/crates/project/src/track.rs:87 and :270. Native mask and transition geometry stay native. No masks
  on transitions unless offered. Read clock at plugins-filmcraft/crates/project/src/track.rs:202 including Hold Filters.
  Keep endpoints chronological. For from_to@1 supply From, To, progress and direction. Node alone applies reverse as
  (B,A,1−p) including metadata. EC stack binds input, peer and native controls. One writer per port. Visit inserts
  at plugins-filmcraft/crates/project/src/track.rs:318 and plugins-filmcraft/crates/project/src/sequence.rs:159 but
  withhold activation pending routing qualification. Use owned dynamic definitions alongside
  plugins-filmcraft/crates/project/src/effect.rs:58.
- Allocate via plugins-filmcraft/crates/project/src/lib.rs:181, include placements in max at :191 and duplicate at :271.
  Extend plugins-filmcraft/crates/project/src/sequence.rs:264 and :320. Scope clips and tracks to sequence, source
  ItemId to project. Never retain unmatched peer IDs as at :300.
- Gate flat decode and validate before repairs at plugins-filmcraft/crates/format/src/lib.rs:115 and :143. Make :110
  fallible. Include Root after path rebasing at plugins-filmcraft/crates/engine/src/commands.rs:5797 and :5975. Gate
  folder read, pack and unpack at plugins-filmcraft/crates/format/src/project_folder/mod.rs:57, :122, :215 and :231.
  Include all members in plugins-filmcraft/crates/format/src/project_folder/editor.rs:127, :317 and :689 and
  plugins-filmcraft/crates/format/src/project_folder/retention.rs:371. Rewrite complete tagged vectors instead of
  relying on array overlay (plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18). Gate checkpoint
  write/load, item spans and metadata at plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:80, :121, :212
  and :229. Bind journal and ring at plugins-filmcraft/crates/engine/src/autosave.rs:1243 and :1319. For managed
  dependencies use a complete managed recovery generation or refuse, never a flat snapshot missing pages.
- Split and copy clips plus transitions at plugins-filmcraft/crates/edit/src/lib.rs:114, :659 and :701. Move at :614
  keeps identity. Visit frame hold at plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:141, multicam
  flatten at plugins-filmcraft/crates/edit/src/multicam.rs:228 and :251, audio copies at
  plugins-filmcraft/crates/engine/src/commands.rs:1719. Copy, cut range, paste and nest at :4901, :4974, :5001 and
  :5076. Nest may leave sound behind and copy it (:5130). Remap both transition endpoints. Paste Attributes clones each
  effect per target at plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:316. Revalidate retimed lanes. Gate
  presets at plugins-filmcraft/crates/engine/src/presets.rs:685 and :744.
- Extend plugins-filmcraft/crates/engine/src/project_import.rs:18 through FragmentIds at
  plugins-filmcraft/crates/interchange/src/lib.rs:645, :721 and :737 beyond LUT text. Extend closure, replace
  clone-and-prune and check export at plugins-filmcraft/crates/engine/src/project_tools.rs:764, :840 and :851. Apply to
  extraction, rescue, restore and editor cut at plugins-filmcraft/crates/format/src/project_folder/recovery.rs:110,
  :164, :189, :291 and :317. Gate raw history too. XML, EDL and OTIO need an explicit qualified projection, bake or
  preflight refusal (plugins-filmcraft/crates/interchange/src/lib.rs:582). No compatibility inferred from a string ID.

### PC · candidate manifest 2
- `FilterUse = Native(SmartFilter) | Craft { slot: Slot, params: Map<ParamId,Constant>, blend: BlendMode, opacity:
  UnitF32 }`. Use in both vectors at plugins-photocraft/crates/doc/src/lib.rs:634 and
  plugins-photocraft/crates/format/src/manifest.rs:350. Visibility reflects inverse bypass. Stack switch, transform and
  filter mask belong to SmartObject. Share contents where intentional, never placement identity.
- Validate raw manifest at plugins-photocraft/crates/format/src/store.rs:319 before typed reconstruction at :338 and
  :460. Extend both conversions at plugins-photocraft/crates/format/src/convert.rs:187, :261, :600 and :670. Persist
  Root in DocM. Counter at plugins-photocraft/crates/doc/src/lib.rs:57 is process-wide. Placement and record marks stay
  document-local. With preservation requested, max−probe >10,000,000 forces remap at
  plugins-photocraft/crates/format/src/convert.rs:825. Smaller IDs can repeat across files. Join layer and contents maps
  at :438 and :444 after traversal like variables at :754. Include ownership, provenance and stamp ports. An absent
  target stays missing even if its old integer now exists.
- Collect and verify pages in plugins-photocraft/crates/format/src/store.rs:1140, :1160, :1168, :1252 and :1256. Bind
  autosave snapshot and recovery at plugins-photocraft/crates/format/src/autosave.rs:223 and :435. Extend collection
  roots at plugins-photocraft/crates/format/src/store.rs:1416.
- Feed destination allocation and map through plugins-photocraft/crates/doc/src/lib.rs:893 and :898. Include all nine
  direct callers. Clipboard capture, paste and duplicate at
  plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:425, :773 and :936. Cross-document scratch and new-document
  copies at plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:387, :452 and :649. Also
  plugins-photocraft/crates/engine-core/src/cmd/ops.rs:227,
  plugins-photocraft/crates/engine-core/src/cmd/frame_cmds.rs:555,
  plugins-photocraft/crates/engine-core/src/cmd/vector_clipboard.rs:220,
  plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:620 and independent contents at
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:428. Pixel-only copies are bakes.
- **A8-O1.** Those callers miss direct transfer at
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:339. Single and whole-stack copies clone into the
  destination at :353. Even move refreshes at :357 before source removal at :362. Build final topology before refresh.
  Allocate for copy only, keep IDs on move, recheck mask and stage. A zero-ID fix in Layer::duplicate or late edit
  commit alone cannot protect this path.
- Whole-image and history copy reidentify layers independently at
  plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:112 and :1690 and
  plugins-photocraft/crates/engine-core/src/cmd/history_cmds.rs:105. Remap typed edges there. Treat embedded import as
  its own namespace at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:339. On unpack import the
  full closure before taking layers or fixing collisions at
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:50 and :305. Gate bake at :284.

Contents maps also change at plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:250 and :670. Replace
Contents changes source identity at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:267. On child
commit at :353 check each parent occurrence. On admission at
plugins-photocraft/crates/engine-core/src/session/documents.rs:241 never key cross-file caches by DocId alone.
## 4. Mixed versions, publication and recovery
Raise the floor at the first required feature, including retained history, records, provenance or objects. Keep it for
that lineage even after deleting the last visible use. Gate every independently readable head, fragment, checkpoint,
extracted item and ancestor before typed migration, repair, resume or collection. Reject false low headers and partial
tags. Pinned floors are checked at plugins-craft-libs/crates/ecproj-format/src/lib.rs:83 (842aedc3b7fd) and
plugins-craft-libs/crates/fcproj-format/src/lib.rs:134 (9ed0b22e4e41). A new reader maps genuine old native objects to
Native without executing or upgrading legacy plugins. Keep the older format on untouched old lineages. A below-floor
editor must demonstrably reject open-to-edit, import and resave. A carrier-aware reader with an unknown payload, profile
or missing package preserves all original bytes, inert lanes and referenced objects. Allow only provably independent
edits. Unknown outer grammar, malformed known data or ambiguous binding means read-only inspection or refusal. Preserve
damaged originals, never zero-fill missing pages.

On open, recovery and native save do metadata work only. Show occurrence-local pending, missing exact digest, disabled,
denied, unsupported, stale or failed reason and remedy. Re-evaluate locally. Discard diagnostics on reopen. Bypass is an
authored edit. Local disable and revocation leave saved intent alone. Permit native save while affected delivery stops.
Use marked stale previews only in eligible displays.

An already-open old writer cannot be governed by a new lock. FC can save straight through at
plugins-filmcraft/crates/engine/src/commands.rs:5833 and plugins-filmcraft/crates/engine/src/autosave.rs:1351. PC
serializes directory saves but can collect new objects at plugins-photocraft/crates/format/src/store.rs:1250 and :1416.
EC's stamp at plugins-effectcraft/crates/engine/src/cmd/file.rs:120 is insufficient. Require exclusive Save As into a
fresh disjoint destination for incompatible conversion. Retain verified original and disable write-through, including
autosave. Concurrent mixed editing unsupported. Refuse overwrite or collection if ownership, aliases or lineage
uncertain. No promise against deliberate old Save As over another file. Preserve an independent recovery generation.

Stage immutable snapshot plus all required members. Independently reopen and compare ordered owners, raw bytes, lane
values and key fields, clocks, edges, marks, object lengths and digests. Verify native and kit keys. Publish under
expected previous head with operation ID, journal and verified prior generation. On interruption before switch retain
old head, after switch distinguish confirmed, uncertain and unknown. Keep both generations on ambiguity, block blind
retry and pruning. Only confirmed current primary clears dirty. Recovery, queue, clipboard, history and readers pin
exact members until released.

**Arithmetic for rollback exposure.** Old-readable primary or colliding stem, shared directory and enough dirty writes
suffice in normal order. EC overwrites 5 slots × 20 minutes, FC rotates 20 × 5 minutes, both 100 minutes. Smaller
caps or dirty replacement can accelerate loss. See plugins-effectcraft/crates/engine/src/settings/prefs/sections.rs:78,
plugins-filmcraft/crates/engine/src/autosave.rs:66. One carrier-aware path constructor reserves document and session
storage before mutation, including custom, network and untitled locations, temp files and pointers. Enumerate both
generations for recovery, label unsupported candidates, never rotate or discard across generations. Scan new roots even
without a sentinel.

- EC `AutoSave-v3/<doc>/<session>/*.ecproj3` and separate `session-v3/<session>.lock`. Legacy matcher, stale removal and
  sentinel consumption at plugins-effectcraft/crates/engine/src/settings/autosave.rs:100, :192, :240 and :266. Old
  launch alone can hide the prompt.
- FC `AutoSave-v23/<doc>/<session>/*.fcproj23` including dirty replacement at
  plugins-filmcraft/crates/engine/src/commands.rs:6128. Matcher at plugins-filmcraft/crates/format/src/autosave.rs:128.
  Put journals, pointers and checkpoint pages in a sibling `Recovery-v2` outside old scan and Discard at
  plugins-filmcraft/crates/engine/src/autosave.rs:706 and :773. Old scan removes unlocked sessions without
  snapshot.fcproj. Existing pointer avoids that sweep. Rotation at
  plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:105 is session-local.
- PC separate `Recovery-v2` at plugins-photocraft/apps/photocraft/src/services.rs:237. Use committed metadata at
  plugins-photocraft/crates/format/src/autosave.rs:478. The constructor alone does not isolate paths. Ordinary
  unreadable entries survive. Old orphan sweep at :580 can remove sidecarless unreadable bundles after 24 hours. Keep
  all new temporary files outside :626 too.

### PC as footage
Choose manifest 2 on first need, including a bypassed placement. Manifest 1 plus `$ext` allows a typed old writer to
lose root fields and regenerate previews. An epoch detects some damage only afterwards. The old migration gate is
plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25 at a7dccb62a088. Old PC loses editable access to
upgraded files and pinned EC loses whole and layered footage. Preserve a separate legacy original. Offer an explicit
authorized flat export for old consumers.

EC at plugins-effectcraft/Cargo.lock:1433 uses 842aedc3b7fd. Its rendition read rejects newer envelopes at
plugins-craft-libs/crates/doc/src/pcraft.rs:136 and :161 and can choose preview at :164 on old files. FC at
plugins-filmcraft/Cargo.lock:1758 uses 9ed0b22e4e41. The same file at :171 allows newer envelopes.
plugins-filmcraft/crates/media/src/still/pcraft.rs:17 checks full-member origin. A6-O1 needs a named full_composite, a
parseable envelope and stale pixels. The optional full setting at
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:118 alone proves nothing about freshness.

F1. Name and emit neither composite nor full_composite unless the exact canvas passes same-revision flat export
preflight including nested and baked sources. Initially omit both for affected work until qualified. Require fresh Ready
for that route or independently qualified reuse. Never run on save to obtain either. A thumbnail is UI only. No export
from the reduced preview as full footage. Apply even to legacy unknown commands when a new producer saves. Old producer
plus old reader remains outside this guarantee.

F2. Keep outside raw document. B is 32 bytes, lowercase hex. For each vouched output propose this native receipt.
```text
Footage { v: V, producer: Text, document: B, members: Map<EntryPath,B>, caches: Map<NativePath,B>,
          uses: Map<NativePath,Use>, seal: H, route: H }
Use { pin: EntryPin, state: Ready | Qualified }
```
Hash the exact emitted document JSON slice and final encoded member bytes. Bind each eligible layer cache to its ordered
verified tile manifest and stage. Check actual tiles. Require complete occurrence coverage, trusted capture, matching
dimensions, profile, current authority and D21 handoff. Digests prove consistency only. Regenerate after preview
failure, ZIP size fallback and recovery metadata injection at plugins-photocraft/crates/format/src/store.rs:705, :1221
and :1266. Recount final receipt too. Unknown version, mismatch, absent evidence or unproved dependency means offline or
marked preview only. Allow native-only legacy footage on its existing terms after positive classification. Revalidate on
final use even with unchanged file stamp. Recheck proxies. Include plugins-effectcraft/crates/media/src/pcraft.rs:33 and
:117, plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:134 and nested PC at
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222. Old consumers cannot recheck grants. Where
downstream policy requires that check, expose no legacy member even after producer qualification.
## 5. Derived results and undo
Keep D22's third result, using the guarded change request. A source transcript needs no placement. An inline-only
attachment cannot independently survive producer deletion and reader-only transfer without an ownership mechanism. Use a
document table only for this need. No authoritative second copy in the stub.
```text
Record { owner: Placement(Id) | Source(NativeKey) | Document, producer: EntryPin?, record_type: RecordType,
         dependence: Dependence, key_clock: KeyClock, tier: Saved | Rebuildable,
         generation: u64, current: H?, revisions: Map<H,Revision> }
Revision { stamp: Stamp, head: Inline(Bytes) | Object(Member) | Absent, chunks: Vec<Chunk> }
Stamp { authored: H, settings: H, upstream: H, producer: H, inputs: Map<PortId,Support> }
Support { target: Target, stage: Profile, samples: H, domain: Vec<KeyRange>, observed_map: H? }
Chunk { range: KeyRange, fingerprint: H, body: Blob }
Adoption { record: Id?, revision: H, time_map: H, world: H, wrote: Map<NativePropPath,H> }
```
Use RecordType, Dependence, KeyClock and half-open KeyRange at
plugins-home/docs/system/plan/design/D22-derived-data.md:190. Revision key hashes canonical Revision including head
content digest and length in place of physical storage. Root map key is record ID. Slot.records is the placement's
ownership index, checked bijectively against owners. Reader uses Target.Record. Visit stamp edges and retained revisions
too. Rehash remapped revisions and update every referring hash, or refuse. Rebuildable bodies stay local. Serialize
saved heads and pages with Root through every §3 route. Reject gaps in claimed coverage, overlapping or unordered
chunks. No cached Valid bit. Refuse missing identity. Verify producer, entry, type, schema, settings, authored inputs,
actual ordered samples including repeated nested paths, stage, proxy, timing and weights. Include time map only if
observed by producer. Preserve KeepSuperset domain on shrink. Changed lookup alone changes consumer mapping. Invalidate
span-sensitive solves. Missing support stays Missing. Propagate directed corrections to the next anchor, not nearest
anchor. Retest changed same-path media, nested FC relink and PC failed refresh at
plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:101, plugins-filmcraft/crates/engine/src/relink.rs:427 and
plugins-photocraft/crates/engine-core/src/link_watch.rs:203.

Keep an immutable revision store and monotone marks outside whole-document history swaps. Snapshot capture joins
authored bindings to a specific revision set. Record-only install compares expected head, generation, stamp and
authority, validates coverage and switches once outside authored undo. Cancelled drafts stay invisible. No partial head
publication. Couple adoption or input edits in one native undo transaction. On undo/redo restore bindings and exact
adopted content, rejoin compatible retained heads, otherwise stale. Never rewind marks, mutate queued snapshots or lose
installed revisions on a branch. Recheck at plugins-effectcraft/crates/engine/src/session/edit.rs:164 and :185,
plugins-filmcraft/crates/engine/src/lib.rs:1560 including trim restore
(plugins-filmcraft/crates/engine/src/transcript.rs:1222), and
plugins-photocraft/crates/engine-core/src/session/history.rs:22 and :90.

Before removal find live readers and provenance-only consumers. Explicitly re-own as Document with verified dependencies
or unbind and keep historical baselines. Missing producer inputs preclude live use. Retain undo roots. Visit
plugins-effectcraft/crates/engine/src/cmd/effect.rs:857, plugins-filmcraft/crates/engine/src/commands.rs:3916 and :4295
and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:287. Private reads require bound owner and
authorized producer entry. Foreign reads require published schema, explicit scope and consent. No permission by digest
equality. Recheck on hit. Update only unchanged per-consumer paths, hashing entire camera lanes, caption
identity/style/timing or mask pixels and metadata. Warn on stale adoption, retain edits. Check
plugins-effectcraft/crates/engine/src/cmd/prop.rs:669, plugins-filmcraft/crates/engine/src/captions.rs:745 and
plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1366. Public schema gates remain open.
## 6. Upgrade and rollback
Install side by side. No automatic rebinding. Require reviewed direct source row keyed by whole old pin, owner
continuity, entry-state version, semantic and lane profiles, typed versions and slot. Validate new permissions
separately. Kit emits keep, rename, affine, add default, retire and move-to-held operations. Allow only proved
transformations. No flattening keyed data. Retain removed IDs and original bytes for undo. Only an authorized bounded
pure target converter sees changed private data. No implicit chains. Different owner requires reviewed replacement with
host values only. Show affected links and losses. Recheck whole batch on commit, otherwise discard. Invalidate old
analysis and proofs, never retag them.

- EC plugins-effectcraft/crates/engine/src/session/edit.rs:12. Keep UID, update aliases and override links. Halving
  diameter halves speeds and spatial deltas. Refuse untranslatable expressions. Undo exact old tree.
- FC plugins-filmcraft/crates/engine/src/lib.rs:1493. Convert map and every key on native clock, preserve influences,
  masks and transition geometry. Undo old cut. Keep old folder and checkpoint reader available.
- PC plugins-photocraft/crates/engine-core/src/session/execute.rs:315. Replace checked constants and state together,
  invalidate stack and footage. Undo old stack and bindings. Preserve the old ZIP or directory.
- After history expires, require verified backup or separately qualified reverse conversion. Old installs cannot edit
  raised carriers. Bakes cannot restore lost keys, deleted media, discarded choices or grants. Rollback never recovers
  edits made only after the backup. Keep the newer reader and recovery roots.

PC adoption at plugins-photocraft/crates/engine-core/src/jobs.rs:2401 takes only the selected sealed candidate. Store
intrinsic raster on authorized support, zero outside even unmasked, plus editable coverage mask once. For alpha 0.8 use
actual GRAY8 coverage 128/255, expect 26,317/65,535 after rounding, within one output step. True half gives 0.4.
Widening cannot recover half. Reject premultiplied-by-selection inputs for this route. See
plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:608. Keep inert generation metadata (pin,
model digests, profile, seed, source, coverage and accepted hashes), prompt only by choice.
## 7. Suite boundary and impact
Apply plugins-home/docs/system/plan/design/FOUNDATIONS.md:11. Common kit owns frame and stub validation, pin resolution,
grants, budgets, cancellation, profile dispatch and one outcome. Sound, vector, text and animation could reuse
StoredPlacement, StubV1, State, Member and Blob unchanged. Bypass means authored inactivity. No dummy pixels or clocks.
Optional derived contract owns Record, typed support and adoption. Native editor owns Slot, Root, keys, transactions and
recovery. Adapter translates scopes, profile operations, consumer and actual evaluation identity. No duplicated
scheduler. Shared envelope codec stays plugin-independent. Raster-specific here are raster.node@1, color and alpha,
image stages, peer layer sampling, masks, blends, transition geometry and reverse, grid, tile caches, footage and pixel
adoption. None is required by the frame. Test omission of raster with a protected text edit refused after target change.
No other host is qualified.

Against r1 delete portable keys, mirrored controls, author records, fallback and diagnostics from payload. Narrow live
paste and flat storage. Raise carrier conditionally. Repair only by reviewed copy. Fable to flag these stale conclusions
against 572b6c3 and supplied drafts, then require a fresh independent joint replay.

| Owner | Reconcile before credit |
|---|---|
| D04 r3 / Fable | Native evaluation and guarded record-only publication, saved-result and bake preflight. |
| D06r2 / RH1 | No opaque lane copy. Test UID, expression and Essential targets in offload and templates. |
| D07 / RH2, D24 | Replace canonical keys, check actual hold clock, copy, checkpoint and folder history. |
| D08r2 / R08b, PX1 | Drop manifest-1 epoch and automatic repair. Test transfer and nested footage. |
| D11 / PH1 | First escape precedes release. Require isolated recovery, managed route and backup gates. |
| D20 / RD20 | No fallback in stub. Derive closed observation proof from seal including context and files. |
| D21 / Astra, D23 | Snapshot-scoped key identity, actual resolved reads, record revisions and final members. |
| D22 / R22 | Replace shared-on-copy ID, blanket map hash and 4 GiB. Specify schemas and undo joins. |

D27/R27, D09/D28, SU1 and Atlas inherit the changed examples. Keep D10 calibration separate (A6-O3). Saved delivery
stays withheld pending RD20's complete deterministic transcript and current authority checks. A new D21 consumption
receipt must bind original seal and route. A digest or stale acknowledgement cannot qualify.
## 8. Dispositions
A = accepted, C = accepted with change, R = rejected, O = open. B rows index R19b by section. Repeated corrections are
cross-indexed. Storage verdicts cover every editor in §3 and §5. Acceptance is design only.

| Input | Vote | Decision or deciding evidence |
|---|---|---|
| R19 D1 | A | Isolate every ring before activation. |
| R19 D2 | C | Pointer protects FC from sweep, Discard remains. PC orphan window only. |
| R19 D3 | A | Fresh exclusive destination, old writer cannot be bound. |
| R19 D4 | C | Conditional renumber plus ordinary cross-file alias. |
| R19 D5 | A | Fresh copied owner and record IDs before refresh. |
| R19 D6 | A | PC document marks. |
| R19 D7 | A | Scoped peers, explicit missing target. |
| R19 D8 | A | Build allowlisted subsets. |
| R19 D9 | C | Byte limits dominate, no fixed minimum key size. |
| R19 D10 | A | Gain example first. Bulk gated. |
| R19 D11 | C | Detach large state and pages, bound remaining item rewrites. |
| R19 D12 | C | FC accepts newer rendition envelopes (§4). |
| R19 D13 | C | Match actual coverage at selection depth. |
| R19 D16 | A | Session rotation differs from root scan. |
| B1 FC ring | A | Dirty ticks rotate by name. |
| B1 FC replace | A | Include replacement rotation. |
| B1 FC journal / correction 5 | A | No snapshot sweep and unlabelled discard separated. |
| B1 FC checkpoint | A | Session private. |
| B1 FC undo | A | In-memory snapshots still pin revisions. |
| B1 EC slots / correction 2 | A | Five, plus stale delete. |
| B1 EC sentinel | A | Isolate before first crash. |
| B1 EC pending | A | In-process only, bind snapshot until settled. |
| B1 PC entries | A | Keep unreadable entries. |
| B1 PC sweep | A | Separate sidecarless recovery. |
| B1 PC temps | A | Fence partial writes too. |
| B1 sequences | C | Same-stem unrelated files also suffice. |
| B2 / correction 6 | A | Gap test and repeated preserved IDs. |
| B3 duplicates | C | Add stack transfer outside recursive copy. |
| B4 Q1 | A | EC launch consumes marker before open. |
| B4 Q2 / correction 3 | A | Widened selection still quantized. |
| B4 Q3 | A | Warning only at plugins-photocraft/crates/io/src/smart_map/export.rs:364. |
| B4 Q4 | A | FC paste and import need distinct walks. |
| B4 Q5 | A | Selection export excludes unrelated roots. |
| B5 EC | C | UID yes, fix override and sentinel offset. |
| B5 FC | A | Allocated placement ID and scoped ClipId. |
| B5 PC | A | Separate placement counter. |
| B6 A / correction 1 | C | Profile alone misses adjacent rings. Wire actual app root. |
| B6 B | A | Reject legacy suffixes and sentinel. |
| B6 C | R | Sidecar alone leaves old ring deletion intact (§4). |
| B6 D | R | Save-first loses unsaved edits before first save (§4). |
| B7 / correction 4 | C | Keep container ceilings, tighter encoded aggregate and stub. |
| B8 writers | A | Include untitled, sentinel, replacement. |
| B8 owner | A | Keep document scopes and ZIP bounds. |
| B8 pin | A | No new evidence, retain digest rule. |
| B8 recovery | A | Block escape. |
| B8 transfer | A | Test effective coverage. |
| B8 cost | A | Measure FC append separately. |
| B8 freeze | A | Add matcher, sentinel and cross-document tests. |
| B9 correction 7 | A | Source answers Q1–Q4 only to stated scope. |
| B10 PSD | O | PC lead compare encoded layer pixels to filtered oracle after dropped descriptor. |
| B10 Essential | O | EC lead duplicate overridden child and edit original, compare copied target. |
| B10 residual | O | FC lead pack, retain, restore, old concurrent save with sole page. |
| D27 L → P | R | FC edit modes and source-only ownership have no guaranteed inverse (§1). |
| D27 D19.1 | C | StubV1, host holds object and record edges. |
| D27 D19.2 | A | Native refs only. |
| D27 D19.3 | A | Group UID and children. |
| D27 D19.4 | A | Native FC map. |
| D27 D19.5 | C | Checked JSON and direct transfer map. |
| D27 D19.6 | A | Constant overflow and retired lanes. |
| D27 D19.7 | C | Bound encoded stub and native key count too. |
| D27 D19.8 | C | Reviewed copy, no first-owner assumption. |
| D27 D19.9 | A | Native operations with preconditions. |
| D27 D19.10 | C | Static projection still requires semantic equivalence. |
| D27 D19.11 | C | Table yes, fresh owned ID on copy. |
| D27 D04.1 | A | Native resolver. |
| D27 D04.2 | C | Hash observed key structure too when queried. |
| D27 D04.3 | A | Recheck lane profile. |
| D27 D04.4 | A | Enumerate, resolve, apply. |
| R22 serialization | A | Root plus member closure. |
| R22 recovery | A | Snapshot joins and fenced pages. |
| R22 old rewrite | A | Carrier and separate destination. |
| R22 duplication | A | New owned identity, shared immutable pages. |
| R22 transfer | A | Include readers, historical rescue and scratch copies. |
| R22 undo | A | Retain immutable revisions across swaps. |
| R22 renumber | A | Walk stamp and provenance edges. |
| R22 deletion | A | Re-own or unbind including adoption-only readers. |
| R22 consumers | A | Per-path baselines. |
| R22 stamps | A | Actual support and observed mapping. |
| R22 camera | O | D22 owner round-trip variable focal, holes, ground and distortion field by field. |
| R22 transcript | O | D22 owner preserve cross-chunk word, speaker dictionary and exact ticks. |
| D34 F1 | C | Omit both until qualified, including nested sources. |
| D34 F2 | C | Bind actual final member set, trusted capture and cache manifest. |
| D34 F3 | C | Floor persists beyond last placement. |
| D08 O1 | A | Fresh Ready or qualified reuse, cover bakes. |
| D08 O2 | R | Manifest 1 allows destructive typed resave, FC reads newer envelopes (§4). |
| D08 O3 | R | First wins can silently reassign a camera after reorder (§3). |
| A8-O1 | O | PC lead test single and stack transfer before refresh (§9). |
| A6-O1 | O | W2 and PC lead prove no stale delivery from new saves, full PNG requested or off. |

## 9. First durable-write gate and assignments
Before any restart-surviving save, autosave, clipboard, checkpoint, queue, preset or collection, freeze the offered
grammar, profiles, canonical vectors, limits, marks, roots, closures and migrations with both leads and format owners.
Compare the original owner walk to fresh installed-reader output. Any mismatched lane bit, ID, binding, pin, member,
missing refusal or unrelated private byte fails the route. Require independent correctness and cost review. Continue
only disposable work before qualification.

- EC twin labels and digest twins, different private sentinels, keyed Layer and parent overrides. Reorder, duplicate,
  precompose, paste, undo, XML, compact, offload and recover absent package and future payload.
- FC transition, held clip, sole matte edge and private decoy cut. Split, nest, export, rescue and restore beside
  colliding IDs. Compare membership. Over 20 trims require zero rewrites of unchanged detached state.
- PC force max = probe + 10,000,001, repeat low IDs across documents. Test every copy route, nested unpack, missing
  model, selection ramp, ZIP and directory. Swap PNG, raw document and cache independently.
- Require old matchers to reject every new name. Fill both default rings, run old ticks to wrap, lower caps, launch,
  discard and exit. Age a sidecarless PC bundle 25 hours. Recover every new digest. Force old save after conversion.
  Interrupt both sides of switch. Try false headers, exhausted IDs and each limit plus one. Upgrade, revoke, undo and
  branch. Prove refusal before partial writes and successful unchanged controls.
- For shared results require a second entry reading after producer uninstall, delete/undo, racing installs, transfer,
  page collection and queued export. A6-O2 and A6-O4 need independent trim and directed replay. Correction at 70 must
  preserve 0–69 and stale only 70–99 in NF-2. No schema, no offer. Withdraw A4-O2 only with D20's amended negative
  controls.

Ranked requests through Fable, no dispatch here.

1. PC and W2 trace old and repinned readers through actual sink including late ZIP omission, proxy and equal-stamp
   reload. Inject a stale full PNG as failing control. If real saves leak, use new member names only.
2. Host leads challenge L via D27 X-L1 plus direct copies. Withdraw A8-O1 only when single and stack move, copy,
   cancellation and undo show no transient alias even inside refresh, with distinct record readers.
3. D22 and FC compare table versus attachment through retained cut, source-only transcript, producer deletion and undo
   after install. Prefer attachment if equal closure and independent identity cost less across hosts.
