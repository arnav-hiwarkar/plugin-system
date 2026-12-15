# D19 · Placement record (revision 3)

> **Integrator note (Fable, 15 December 2026).** Task D19-r3 (Astra co-lead seat), returned by 08:12 UTC. Revision 3
> of the placement record after [R19c](R19c-d19r2-review.md): ids from session-owned allocators that survive undo,
> timeless private State, a list of copy routes per editor. Reviewed in [R19d](R19d-d19r3-recheck.md): all six earlier
> breaks closed on paper; sections 3 and 9 blocked; the storage choice is not ready for a two-lead vote. A revision 4
> delta is running. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D19-r3 · EffectCraft (EC) 212e73e0a0af · FilmCraft (FC) 9a5b06ca4b9f ·
PhotoCraft (PC) f488dbacd4bb · design ed2af48d7617.
Astra lead draft, revision 3, not reviewed; source reading only.

All gates remain closed. Quantities are counts unless marked arithmetic or estimate.
Dates, pins, versions, widths, identifiers, references and locators are labels. Limits are proposed arithmetic.
Source citations locate existing seams. All behavior required below is proposed.

## 1. The record in one page

**For the author** — declare gain and its default, then process the value. State is saved for you.
The editor supplies the control, animation where offered, history, save, missing row and exact restore.
A static PC filter needs the same declaration. Neither example needs storage code or a file grant.
Only authors publishing analysis need to describe a Result, its owner, observed inputs, support and schema.

**For the editor** — keep each editable value in its native lane. Add a small stub on the same ordered owner.
Keep every link the host may have to rewrite outside opaque bytes. A document root carries identity and,
when needed, an index of managed objects and a table of durable Results. No saved success flag or grant.

| Editor | Owner and value home | Native carrier |
|---|---|---|
| EC | Craft PropGroup in the layer effect stack. Group UID is placement ID, enabled is inverse bypass. Children hold values, keys and expressions. plugins-effectcraft/crates/project/src/props.rs:258 and plugins-effectcraft/crates/project/src/props.rs:60 | Project including Root in JSON, compact and XML |
| FC | Tagged Craft entry alongside native EffectInstance in clip or transition. New occurrence ID, native Param map and masks where offered. Definition string and row are unsuitable IDs. plugins-filmcraft/crates/project/src/track.rs:87, :270 and plugins-filmcraft/crates/project/src/effect.rs:130 | Project including Root in flat or folder envelope, cuts and checkpoints joined to their own root |
| PC | Tagged Craft entry in SmartObject filter vector with new occurrence ID, checked static params, blend and opacity. Visibility is inverse bypass. Stack switch, transform and mask belong to object. plugins-photocraft/crates/doc/src/lib.rs:624, :702 | DocM with Root and filter vector in ZIP, directory and recovery. plugins-photocraft/crates/format/src/manifest.rs:350 |

On missing code, show saved name and exact missing pin. Preserve lanes, links, State and objects without execution.
Allow explicit bypass, delete and exact reinstall. Local disable, denial or failure leaves authored intent intact.
Show reason and remedy per occurrence. Recompute status locally. Editable preservation never qualifies delivery.

## 2. Minimum contract and limits

Logical fields below. Encode each once, projecting native identity and switches into the frame where present.
Use nonzero u64 IDs in distinct types, nonzero u32 versions, unique maps and bounded byte strings.
Use a fresh frame version for this stub. No assigned wire numbers. Freeze carrier codecs before the relevant gate.

```text
Frame = {id, bypass, record_version, payload: Bytes}
Stub = {pin, entry_state_version, semantic_profile, lane_profile, seed: u64, retired: Set<ParamId>,
        state: Inline(Bytes) | Detached, display}
Pin = {package_id, entry_id, kind_and_version, full_package_version, package_digest}
Slot = {frame, constraint_profile, refs: Map<Port,Target>, state_object: Member?, blobs: Map<Name,Blob>}
Target = Node(scope,key,contract) | Param(placement,param,contract) | Asset(key,digest,role)
       | External(digest,role,label) | Record(id,contract,channel?) | Unbound(contract,label)
Root = {namespace, placement_high, record_high, records: Map<RecordId,Record>, members: Map<Digest,Member>}
Member = {digest, length, native_object_key}
Blob = {length, ordered_page_digests, digest}
```

Payload holds the stub. Keep its exact octets across unchanged writes and copies, including typed hops.
No canonical private JSON, portable key store, held values, extension bag or general provenance map.
Use the carrier's binary transport. Check raw tokens for duplicates, required fields, lengths and trailing input
before typed decode. Change carrier for owner, edge or member grammar, frame version for payload shape,
profile (name and version) for semantics or lane mapping. Keep these independent of entry State version.
Only Detached has state_object. Use empty inline bytes for absent State. Host keys address verified members.
Hash decoded pages with SHA-256 and hash framed length and ordered digests for the blob. Check role separately.
Scope layers to composition, clips and tracks to sequence, items, contents and assets to document.
External labels confer no file access. Use typed host asset IDs where native keys are absent or decline the port.

Pin by SHA-256 over `craftplugin/1`, zero octet, u32 LE file count, then regular files sorted by path bytes.
Each contributes u32 LE UTF-8 path length, canonical path bytes, u64 LE raw size and raw SHA-256 of content.
Check complete membership including plugin.json, build metadata, entry and kind. Verify external packs separately.
Repacking preserves the pin. Installed version order cannot choose a substitute.

Freeze ordered declarations in the exact entry and lane profile. Include stable IDs, companions, kind, unit,
space, alpha, precision, range, choice order and allowed animation. Materialize hidden defaults. Use exact
ParamId as EC match ID or FC key, reserve $ for host companions. Preserve retired IDs and lanes inert forever.
Missing declaration blocks dependent edits. Unknown profile allows only byte-preserving independent operations.
Validate lane coverage before reads. Native ticks address keys within a snapshot. Reject duplicate times.
Hash whole lanes for structural edits. For evaluation observe resolved values and dependencies, keys when queried.
See R27-storage-review.md §§1–5 and D40-validity-rule.md §One equality, with a live guard.

- Require finite bit round trips. Integer via f64 only through ±2^53 inclusive (arithmetic). Use decimal text
  for wider integers and seed parameters. Freeze choice IDs, hold bool and text. FC null Auto is invalid here.
  EC color f64 and FC f32 require exact domain checks. Offer only representable native kinds.
  plugins-effectcraft/crates/keyframe/src/value.rs:303, plugins-filmcraft/crates/project/src/keyframe.rs:12.
- EC Layer base and keys are native edges. Preserve None versus NO_LAYER at
  plugins-effectcraft/crates/project/src/item.rs:35. FC clip and PC layer links live in typed refs.
  PC validates tagged JSON constants before Value conversion, exact decimal integers and float bit strings,
  no hidden refs, expressions or keys. Validate both merge and replacement before refresh.
- Defer unsupported vectors, gradients, curves and ink. No automatic lossless portable conversion.
  FC interpolation modes affect later edits even when current samples agree
  (plugins-filmcraft/crates/project/src/keyframe.rs:127, :380). Placement-only transfer loses source-only owners.

**Time.** Private State and its blobs are timeless authored data. No frame samples, clock offsets, host IDs,
paths, links or cached outputs. Time-varying controls use lanes. Tracks and transcripts use §5.
Require an explicit timeless contract for transferable private bytes. Opaque semantics cannot be inferred.
Refuse undeclared or time-bearing State on placement or transfer. No guest retimer. Check author conformance
with changed clocks and independent sample oracles. A false declaration cannot be detected by a byte scan.

- EC Paste Effects converts to comp offsets from the earliest key, adds destination playhead and converts to
  layer time, retiming ease too. At 50% stretch a 4-tick offset becomes 8 layer ticks (arithmetic).
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:1084, :1092, :1144.
- FC Paste Attributes explicitly admits selected Craft entries even without a built-in definition. For each
  target map media offsets from source-in to target-in, scaling by target/source span with native rounding
  when enabled and source span positive. Map mask keys too. A midpoint 5 of 10 becomes 2 of 4 (arithmetic).
  plugins-filmcraft/crates/engine/src/clip_ops/common.rs:194, :208.
- Preserve timeless bytes in both. Refuse overflow, collapsed keys or unprovable bindings for the whole edit.
  Revalidate Result support and consumer projection separately. Never retag a tracker as freshly solved.

**Limits (arithmetic).** Check before allocation, edit and save. Apply the smallest applicable bound.
Stub ≤256 KiB, inline State ≤64 KiB, total State ≤1 MiB. Detach above inline. Display ≤256 UTF-8 bytes, text ≤64 KiB.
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

## 3. Identity and one landing operation

**The session owns the allocator.** Give every admission a fresh incarnation independent of file path and DocId.
Create Root on first protected use with a fresh random 16-byte namespace. A fork gets a fresh namespace.
A persisted ID means (lineage, kind, number) in its captured snapshot. Live lookups also require incarnation,
immutable revision and, for evaluation, nested occurrence path, port, generation and consumer. A repeated nested
definition has one authored owner. Never merge two independently opened roots on a namespace match.

- Each incarnation owns a serialized reservation service with placement and record maxima outside history.
  Reserve strictly above the respective maximum, checked for exhaustion. Burn cancelled reservations.
  Seed from validated Root marks and all retained IDs including historical and recovery roots. Raise on
  import or restore before allocating. Reconcile both marks independently. Missing required evidence blocks
  continuation. Snapshots contain evidence only. No snapshot assignment writes the allocator.
- EC shares the placement reservation stream with all native UIDs. Raise above every allocated native ID,
  floor next_id at high + 1 (arithmetic) before any allocation, including local batches, and reserve before
  exposure. FC keeps native item allocation separate from placement and record IDs. PC keeps both independent
  of process layer IDs. See plugins-effectcraft/crates/project/src/item.rs:221 and
  plugins-filmcraft/crates/project/src/lib.rs:181.
- Save, queue and recover the maximum of service, captured and retained marks per stream. Serialize reservations
  and durable capture under the same session boundary. Prevent an older completion from lowering a durable head.
  On crash, scan committed generations before admitting a writer. Discard uncommitted work and old tickets.
  A number lost only in RAM has no surviving reader in the new incarnation. An external fragment or job
  always carries its own snapshot and must pass import or revalidation. Recover uncertain branches as new
  lineages. Never infer continuity from a copied file. Keep the raised format floor outside undo too.
- Whole-snapshot restore keeps identities. Undo and redo restore bindings and lanes together. Rejoin §5.
  Recheck after swaps at plugins-effectcraft/crates/engine/src/session/edit.rs:164, :185,
  plugins-filmcraft/crates/engine/src/lib.rs:1560, plugins-filmcraft/crates/engine/src/trim.rs:670 and
  plugins-photocraft/crates/engine-core/src/session/history.rs:39, :90.

**Only `place_copy(destination, fragment, mode)` may land an occurrence.** New placement is a fresh template.
Snapshot sharing never grants insertion rights. Keep constructors and live vectors private. Give move a consumed
source token and copy an immutable fragment. Clone can produce only detached data. Admission decodes into staging.
Reorder, true move and continuing split side preserve IDs. Every additional survivor, paste after cut, duplicate,
import, extracted copy or Restore as Copy gets fresh destination identities. Cross-document removal is separate.

1. Capture selected roots at one revision. Walk native owners, inactive and retired lanes, keys, masks,
   expressions, overrides, peers, transitions, sources, nested contents, State objects and §5 dependencies.
   Track visited scoped identities. Show extra inclusions. Require authority for sensitive bytes. Build an
   allowlist from empty, excluding unrelated records, history, local paths, grants, installations and diagnostics.
2. Reserve the complete map per destination and paste target first. Fork each copied owner's records once.
   Keep deliberately reused sources and their records. Remap typed edges, including retained support, before
   any lookup. Rehash remapped manifests and update referring hashes. Preserve missing peers as typed Unbound
   where legal, otherwise refuse. Unknown closure blocks pruning and remap. Keep fragments versioned and inert.
3. Finish all removals, insertions, lane edits, clock changes and masks privately. Validate unique nonzero IDs
   across all definitions, one owner per record, complete typed edges, profiles, companions, limits and members.
   Compare inserted IDs to the reservation map too. A lone stale foreign handle can pass a uniqueness scan.
4. Only this check produces a readable immutable revision. Require it before derived sync, refresh, evaluation,
   cache lookup or insertion, job publication, history admission, commit and save, including scripts.
   Reuse the check on the identical frozen revision. Mutation invalidates it. Check the expected base again
   on commit. Failure or cancellation discards staged output. Gesture ghosts have no live identity.

**A8-O1 becomes this rule in every editor.** PC has a transient alias. FC risks lasting copied handles.
EC shows no transient native alias, but fresh UIDs alone do not fix internal expression targets.
For duplicate IDs on load, isolate read-only. Offer a separate reviewed copy assigning all ambiguous owners
fresh IDs and remapping provable links only. Resolve or explicitly unbind ambiguous reads and invalidate proof.
Refuse unsafe repair. Reordering before save makes first-wins unsound. Never overwrite the original.

### EC · schema 3 candidate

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
- Include repeated Duplicate, header reorder, Cut then Paste and viewer Alt-drag at
  plugins-effectcraft/crates/engine/src/cmd/edit.rs:118, :233,
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:918,
  plugins-effectcraft/crates/ui-egui/src/panels/viewer.rs:1228.
  Capture surviving project-switch clipboard at plugins-effectcraft/crates/engine/src/session/edit.rs:287.
- Map child UIDs in Essential overrides. Resolve internal expression edges to copied lanes and verify after rename,
  reorder and reparent. Retain explicit external links only in proven scope. Refuse ambiguous text, dynamic
  namesakes or unrepresentable rewrites. Validate before plugins-effectcraft/crates/engine/src/session/edit.rs:61.
  Check native resolution at plugins-effectcraft/crates/expr/src/host.rs:290. Check each publication of value,
  reversed key and link paste even with merged undo at plugins-effectcraft/crates/engine/src/cmd/edit.rs:424, :450,
  :559 and plugins-effectcraft/crates/engine/src/cmd/anim.rs:134. Recompute after stretch, reverse and trim.

### FC · schema 23, folder layout 3 and new checkpoint version candidates

- Extend sequence duplicate, ID walks and max checks at plugins-filmcraft/crates/project/src/lib.rs:191, :271
  and plugins-filmcraft/crates/project/src/sequence.rs:264, :300, :320. Cover Alt-drag, overwrite and insert
  splits including other surviving clips at plugins-filmcraft/crates/edit/src/lib.rs:141, :349, :664.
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
  :164, :189, :291 and :317. Gate raw history too.
- Timeline clipboard resets on project change at plugins-filmcraft/crates/engine/src/lib.rs:514. Use saved
  project import. Fix Paste and Remove Attributes eligibility at
  plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:287, :314, :362. Check before project swap at
  plugins-filmcraft/crates/engine/src/lib.rs:1521. Re-read keys, trim, speed, reverse, Hold Filters and replacement
  from plugins-filmcraft/crates/project/src/track.rs:202 and plugins-filmcraft/crates/engine/src/clip_ops/replace.rs:72.
- Rescue and Restore as Copy must join the historical Root before extraction. The three SIDECARS at
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:15, :215 omit Results. At :205 preserve opaque
  bytes through ProjectItem. At :209 merge live, historical and session placement_high and record_high separately
  alongside native next_id. At :317 fork Source(Item(sequence)), occurrence records, readers and pages into
  the new cut. Publish item, Root and sidecars under the expected folder revision or leave all untouched.
- Keep native transition geometry. Chronological endpoints, reverse once in node as (B,A,1−p) (arithmetic).
  Withhold insert activation at plugins-filmcraft/crates/project/src/track.rs:318 until routing qualifies.

### PC · filter and layer landings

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
The destination session creates Root and reserves IDs before layer duplication into New Document, including
the empty undo baseline. Check before plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:682
even without an edit. Include group and multi-layer commands at
plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:116 and
plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:592. For stack moves detach first,
clear vacated masks and preserve existing destination mask before either refresh. Check reordered and replaced
params, relink, transform and stage before plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:719.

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

Save-first leaves untitled edits exposed before the first save. Fence recovery before the first protected edit.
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

### Required writer changes

- Check JSON schema before plugins-effectcraft/crates/project/src/item.rs:398 repairs, also after XML extraction at
  plugins-effectcraft/crates/engine/src/interchange/xml_project.rs:248. Reject duplicate XML members before :203 inserts
  and validate :93 output. Include Root in counter and equality at plugins-effectcraft/crates/project/src/item.rs:330
  and :346. Check all writes at plugins-effectcraft/crates/engine/src/cmd/file.rs:107 and
  plugins-effectcraft/crates/project/src/item.rs:372. Replace empty-on-error at
  plugins-effectcraft/crates/project/src/item.rs:385, :389–391. Include autosave at
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:369 and recovery at :474, queue and offload at
  plugins-effectcraft/crates/engine/src/render_queue.rs:756 and
  plugins-effectcraft/crates/engine/src/background/offload.rs:755. Require release read-back.
  Both paths at plugins-effectcraft/crates/engine/src/settings/session_settings.rs:385, :395 must return
  serialization errors before writing or advancing the ring. Bind PendingWrite to immutable snapshot, closure,
  marks, epoch, revision, destination and slot until settled. Serialize rotations. Ignore stale completions.
- Gate flat decode and validate before repairs at plugins-filmcraft/crates/format/src/lib.rs:115 and :143. Make :110
  fallible. Include Root after path rebasing at plugins-filmcraft/crates/engine/src/commands.rs:5797 and :5975. Gate
  folder read, pack and unpack at plugins-filmcraft/crates/format/src/project_folder/mod.rs:57, :122, :215 and :231.
  Include all members in plugins-filmcraft/crates/format/src/project_folder/editor.rs:127, :317 and :689 and
  plugins-filmcraft/crates/format/src/project_folder/retention.rs:371. Rewrite complete tagged vectors instead of
  relying on array overlay (plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18). Gate checkpoint
  write/load, item spans and metadata at plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:80, :121, :212
  and :229. Bind journal and ring at plugins-filmcraft/crates/engine/src/autosave.rs:1243 and :1319. For managed
  dependencies use a complete managed recovery generation or refuse, never a flat snapshot missing pages.
- Validate raw manifest at plugins-photocraft/crates/format/src/store.rs:319 before typed reconstruction at :338 and
  :460. Extend both conversions at plugins-photocraft/crates/format/src/convert.rs:187, :261, :600 and :670. Persist
  Root in DocM. Counter at plugins-photocraft/crates/doc/src/lib.rs:57 is process-wide. Placement and record marks stay
  document-local. With preservation requested, max−probe >10,000,000 forces remap at
  plugins-photocraft/crates/format/src/convert.rs:825. Smaller IDs can repeat across files. Join layer and contents maps
  at :438 and :444 after traversal like variables at :754. Include owners, adoption edges and support ports. An absent
  target stays missing even if its old integer now exists.
- Collect and verify pages in plugins-photocraft/crates/format/src/store.rs:1140, :1160, :1168, :1252 and :1256. Bind
  autosave snapshot and recovery at plugins-photocraft/crates/format/src/autosave.rs:223 and :435. Extend collection
  roots at plugins-photocraft/crates/format/src/store.rs:1416.

## 5. State, durable Results and history

Adopt A8-3-table-or-attachment.md §Exact replacement rules for D22, subject to §§2–3 and the gates below.
Authored State lives on its native owner. Every durable plugin Result has one authoritative Root table entry.
Rebuildable analysis stays local. Keep native transcripts, solves, proxies, surfaces and thumbnails in place.
A saved cache gives no authority. A second attachment scheme still needs identity, indexing and immutable heads.

- Key by independent record ID. Store stable owner (placement, scoped source or document), exact producer pin,
  type, schema, contract, generation and head reference. Source transcripts need no producer occurrence.
  Equal input proofs can name distinct results. Share verified immutable bytes only. Resolve bindings once per
  captured request and read ranges directly. Derive owner indexes. No second authoritative slot list.
- D22-derived-data.md §§4.1–4.5 owns revision encoding, half-open coverage, clock, directed dependencies,
  checkpoints, proof and publication. Reject gaps in claimed ranges and overlaps. Rebuild D40 evidence over
  actual ordered samples, stages, observed maps, settings, model, predecessor and weights. Validate parents.
  Project verified source subsets through the consumer map. Recompute exact-span solves on span change.
  Propagate corrections to the declared restart boundary. Missing proof or support cannot qualify.
- Stage a complete immutable revision outside undo. Check expected head, generation, ticket, inputs, member
  contents and authority together. Publish once via guarded change. Result-only install has no authored undo
  step. Couple authored changes atomically. Capture bindings with a pinned revision set. On undo rejoin only
  compatible revisions or mark unavailable. Never roll back the service, installed builds or queued snapshots.
- D22 §§4.6–4.8 owns access, adoption and retention. Require bound owner and authorized entry for private use,
  published schema, scope and consent for peers. Recheck even on hits. Uninstall preserves verified data.
  Deleting the producer leaves independently owned results. Before owner deletion, re-own with verified support
  or unbind readers. Keep historical evidence. Collect only after the last live, history, transfer, recovery,
  queued or in-flight root releases. Serialize only the authorized durable closure.
- Adoption, when offered, writes native values and typed consumer provenance together. Retain revision,
  projection, world and baseline per complete lane. Preserve hand edits on update. Warn on stale provenance.
  PC uses intrinsic pixels on authorized support, zero outside and one editable coverage mask.
  Arithmetic for GRAY8 coverage and alpha 0.8 gives round(65535 × 0.8 × 128/255) = 26317.
  Reject double application at plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:608.

## 6. Footage and export

**Single manifest decision for D08, D19 and D34** — PC manifest 2 on first protected use, including bypass,
retained dependencies, nested or uncertain plugin content. Keep that floor through removal and recovery.
Leave positively native-only legacy files alone. Apply §4 on conversion. No epoch exception.
Old editable PC refuses at plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25 (a7dccb62a088).
Pinned EC rejects newer envelopes. Pinned FC and both 51a9d4eea55d repins can read newer flattened pictures.
EC also takes reduced previews. FC requires full origin. Neither flag proves currency.
See plugins-effectcraft/crates/media/src/pcraft.rs:33, plugins-filmcraft/crates/media/src/still/pcraft.rs:17
and A8-1-footage-readers.md §Readers and selection.

- F1 always omit both legacy declarations composite and full_composite and both corresponding entries
  composite/preview.png and composite/full.png for protected work. Thumbnails are UI only.
  Initially emit no footage. Later use only a new field and allowlisted path, proposed protected_full and
  footage/full.png, for a qualified full canvas. Update plugins-craft-libs/crates/pcraft-bundle/src/lib.rs:250.
  No guest on save. Missing module plus resize can cache pass-through and encode a fresh PNG from wrong pixels
  at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:684 and
  plugins-photocraft/crates/io/src/lib.rs:1437. Require same-revision flat delivery proof including nested
  and baked inputs. A full request or cache hit is insufficient.
- F2 finalize a versioned receipt outside document bytes after actual ZIP omissions, directory writes and
  recovery metadata at plugins-photocraft/crates/format/src/store.rs:705, :1221, :1266. Bind trusted producer,
  exact document slice, final rendition inventory and encoded digests, complete occurrence pins and eligibility,
  canvas, profile, verified layer tile manifests, stages, seal and route. Exclude receipt from its own hash.
  Recount limits. Remove claim on omission. Verify actual bytes, parent proofs and current rights through use.
- Require the same evidence for outline/layer import, nested sources, warm decodes, thumbnails, proxies,
  sequence previews, queues and final export. EC can export the selected proxy. FC uses original for export.
  Check the opened source actually feeding pixels even at equal size and mtime. Sampled ends and manual
  attachment records cannot qualify a proxy. Bind decisions into cache keys and recheck live guards.
  See plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:134,
  plugins-filmcraft/crates/engine/src/export_tools.rs:568 and D40-validity-rule.md §The rule.
  Unknown, missing, corrupt or stale evidence permits at most marked preview. Block final delivery with reason,
  including empty layers or offline slates. Names fence cold reads only. Old warm readers remain uncontrolled.

**Export rule** — refuse before writing if the requested format cannot carry any included placement or
required dependency, even bypassed. Includes PSD, XML interchange, EDL, OTIO and incomplete presets.
Warning and omission at plugins-photocraft/crates/io/src/smart_map/export.rs:364, :369 fails this rule.
See plugins-filmcraft/crates/interchange/src/lib.rs:582. A separate explicit authorized bake may produce
a plugin-free native copy after exact filtered output verification. Never bake implicitly. Ordinary rendered
delivery consumes checked pixels and makes no editable transfer claim. Refuse cross-editor live paste.

## 7. Upgrade and chapter impact

Install side by side. Require reviewed direct migration keyed by exact old pin, owner, entry State version,
profiles and slot. Recheck permissions. Permit keep, rename, proven affine transform, add default and retire.
Keep old lanes on retype or split. Preserve key ease, spatial deltas, overrides, masks and geometry or refuse.
Only an authorized bounded pure converter sees changed private data. Apply the batch atomically, invalidate
proofs and retain the old tree for undo. After history expires require verified backup or qualified reverse
conversion. Preserve the newer reader. A backup cannot restore subsequent edits.

| Owner | Required amendment |
|---|---|
| D04-contract.md §1 | Retain render and change requests. Add Result publication to change. Capture checked revision and native reads. Recheck profiles, consumer, pin, generation, grant and cancellation at handoff. |
| D06 | Carry EC UID and child maps through expressions, templates, Essential and offload. Make compact writers fallible. |
| D07 | Replace portable keys with native media clocks, typed variants and joined cut history. |
| D08 | Replace commit-time repair with checked landing. Apply §6 through nested refresh. |
| D22-derived-data.md §§0, 4–6, 10 | Own §5 semantics, schemas and proof replay. Replace shared-on-copy IDs and larger body cap. Use D40 and D20 final verification. |
| D34-cross-editor-footage.md §§6–8 | Adopt §6 here including new names, persistent floor and warm reader limitations. |
| D38-simple-base.md §§2, 8 | Keep common frame, grants, budgets, profile dispatch and outcome in kit. Editor owns lanes, Root, history and storage. Raster, clocks and Result profiles optional. |
| Release plan D11 | Gate first persistent escape per feature, including recovery, transfer, queues and cleanup. No shipping claim from this design. |

## 8. Dispositions

Counts by grouped decision row (26 A, 5 C, 1 R, 4 O). A accepted, C accepted with change, R rejected, O open.
R = R19c-d19r2-review.md in the input column. Earlier row numbers refer to D19-placement-record-r2.md §8.

| Input | Vote | Resolution or owner and deciding check |
|---|---|---|
| R §1 EC-1 | A | §2 timeless State, §3 map Param and child references. |
| R EC-2, §7 change 1 | A | §3 independent session marks, §5 immutable revision join. |
| R EC-3, earlier 22 B1 pending | A | §4 bind PendingWrite and fail both serializers before rotation. |
| R EC-4 | A | §3 re-scope both sides of precompose. |
| R FC-1 | A | §3 historical Root, source records and both marks before typed copy. |
| R FC-2 | A | §§2–3 per-target eligibility, retime and allocation. |
| R FC-3 | A | §3 fork remaining audio copy only. |
| R FC-4 | C | §§4, 6 require refusal for lossy interchange. |
| R PC-1 | A | §3 all layer and direct filter copies. |
| R PC-2 | A | §3 destination session owns admission before first snapshot. |
| R PC-3 | A | §3 unpack imports child closure independently of layer collisions. |
| R PC-4, earlier 31 B4 Q3 | C | §6 refuse PSD. Pixel comparison belongs to separate bake. |
| R §2 earlier 40 B6 D save-first | R | §4 first unsaved edit can be lost before Save. |
| R §2 earlier 52 B10 residual | O | FC format lead, F9 sole-page retention and old concurrent save. |
| R §2 earlier 64 attachment | A | §5 table for all durable Results. |
| R §2 earlier 79 camera and transcript | O | D22 owner, F10 field-exact round trips. |
| R §2 other sampled rows including correction 7 | A | Retain scoped source conclusions in §§1–7. No extra execution credit. |
| R §3, §7 change 2 | A | A8-O1 converted to checked revision rule before any reader. |
| R §4 cold readers, open writers, rotation | A | §§4, 6 disjoint roots, floor and omission. |
| R §5 payload, held, extensions, provenance, presets | A | §§2, 5–6 cut unused grammar and defer adoption. |
| R §5 receipt deferral | C | §6 mandatory omission now, receipt only for positive handoff. |
| R §6 section votes and split, §7 change 3 | A | §§2–7 close design gaps. §9 separates evidence. |
| A8-1-footage-readers.md selection, damage, A–C | A | §6 full before reduced, reduced fallback risk, late omission and stale injection tested in F11. |
| A8-1 sinks, D, equal stamps and reload | A | §6 verify actual supplying bytes through warm caches and proxy choices. |
| A8-1 E, producer leak, F1–F3 | A | §6 persistent floor, new fields and paths, final inventory. |
| A6-O1 installed delivery | O | PC and sibling leads, F11–F12 cold and warm sentinel matrix. |
| A8-2-native-editing.md EC moves, copies, links and history | A | §3 distinguish clipboard from live copies. Reject unprovable internal targets. |
| A8-2 EC cancellation and inherited Essential concern | O | EC lead, F2 Escape then release and edit original after overridden copy. |
| A8-2 FC moves, splits, eligibility, timing, import and history | A | §§2–3 distinguish lasting handle risk from staging. |
| A8-2 PC transfer, layer copies, jobs, masks and lanes | A | §3 detach and validate before refresh, including admission. |
| A8-2 objections and edit boundary | C | Universal rule. No claim of observed physical lane sharing. |
| A8-3-table-or-attachment.md native behavior and cost | A | §5 preserve native data. Attachment needs the same index and joins. Cost estimates remain unmeasured. |
| A8-3 retained cut and source-only sharing | A | §5 projection by support, independent IDs even on equal proofs. |
| A8-3 uninstall, deletion, undo and branch | A | §5 re-own or unbind, retain pinned revisions. |
| A8-3 carrier losses, transfer, authority, publication and baselines | A | §§3–5 verified closure, guarded switch, per-consumer history. |
| A8-3 D22 replacements and fixtures | C | §§5, 9 stage adoption separately and apply D40. |

## 9. Release gates and proposed fixtures

Both leads and format owners must freeze each offered codec, bounds, migrations and refusal behavior.
Require independent review and installed read-back against the original owner walk including raw bytes,
edges, member inventory, marks and exclusion of private decoys. Measure cost. Run history, failure and
unchanged controls on each offered route. Until its gate passes, keep that feature disposable.

- G1 stub, native lanes, inline State, copy and disjoint recovery. F1–F7 including refusal of later features.
  Cover all R break cases here with unsupported records refused. Always enforce §6 omission.
- G2 adds detached State and durable Results after G1. Repeat F1–F7 with real records, then F8–F9 and F10 schema checks.
- G3 adds qualified footage and adoption after G1, plus G2 for Result dependencies. F10 adoption checks,
  F11–F12 for footage. Require D20 replay and current authority for any saved final use.

| Fixture | Required observation | Cheapest wrong implementation rejected |
|---|---|---|
| F1 gain | All editors, keyed where offered, twin labels and digest twins. Rename, disable, save, recover missing package and future payload, reinstall, upgrade and undo. Compare bytes and attachments. | Typed rewrite drops opaque data or picks latest. |
| F2 EC | Exercise §3 routes including Escape, Cut, Alt-drag, precompose, foreign namesake, Essential override and named self. Change original. Compare before sync, XML, compact and offload. | Escape release commits or fresh UID leaves old child target. |
| F3 clocks | Both §2 examples, reversed keys, trim, stretch, mask, hold and replacement. Paste twice on one clip and onto three. Reject collapsed times and undeclared tracker bytes. | Copies private timeline or skips unknown FC entry. |
| F4 FC | Alt-copy, overwrite through effected clip, split, nest video only, sequence duplicate, transition and matte, import and historical rescue. Cancel preview. Compare both survivors and roots. | Renumbers clips alone or registers ghost. |
| F5 PC | All §3 landings, low ID twins, gap 10,000,001, unpack, single and stack move/copy with masks. Fail second refresh, cancel, omit required param. Observe every refresh and compare warm/cold after transform, relink and mask change. | Late commit repair or shared contents as owner. |
| F6 identity | Duplicate, install if enabled, undo, duplicate again, redo on intact branch, crash and reopen older snapshot beside queue. Check both streams and old readers. Require zero guest calls on invalid revisions. Inject duplicate IDs and exhaustion. | Snapshot rewinds allocator or first duplicate wins. |
| F7 carriers | Force EC foreground/background serialization errors. Wrap old rings, discard, age orphan 25 hours, interrupt switch both sides, test false floors, limits plus one (arithmetic), old writers and PSD/OTIO refusal. | Empty newest slot, shared sweep or warning-only export. |
| F8 Results | Share transcript across three readers, retain either half, competing equal-input IDs, nested relink, transfer reader alone, save/reopen with authorized second entry and absent producer, uninstall, delete, revoke on hit, race heads and cancel. | Keys by input, copies decoy or publishes partial revision. |
| F9 FC retention | Restore as Copy beside colliding marks, pack, retain, collect, restore sole historical page while old writer saves. Check 20 trims rewrite zero unchanged detached bodies. | Copies only sidecars or sweeps last page. |
| F10 schemas and adoption | Preserve signed ticks, timebase, label, punctuation, confidence, nullable speakers, dictionary and spanning word. Check variable focal, holes, optics, ground, poses, points and timing. Edit one lane then update. PC selection ramp and failed linked refresh. | Pose-only solve, shared baseline or twice-masked alpha. |
| F11 cold footage | Native control and qualified full, missing-module resize full on/off, nested bake, old resave, late ZIP drop, dangling declaration, damaged thumbnail, swapped document, tiles and stale valid PNG. Compare pinned, repinned and protected readers. | Version, PNG origin or CRC alone qualifies. |
| F12 warm footage | Same size and mtime with changed ends then middle only. Force reload, relink and reopen. Check proxies made before change and manually attached, viewer, thumbnail, EC layer and queue, FC original export. | Stamp, sampled identity or proxy badge qualifies. |
