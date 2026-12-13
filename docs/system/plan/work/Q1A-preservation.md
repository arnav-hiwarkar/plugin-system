# Q1A · Saving a placement the host cannot interpret

13 December 2026 · Q16, U7, X16, X28, X29 and the layout boundary in X34. Design only.

**Recommendation — `hypothesis`.** Put a bounded, versioned, byte-preserving **value in the native ordered slot**. Its four fields are a persistent placement ID, bypass, record version and opaque payload. Put the codec and a fallible check of ownership and retained members in **craft-libs**. The app gives an occurrence its identity and decides which edits are safe. The kit understands the payload when it can. Saving works with no plugin store, guest or live instance.

The minimum proof has two parts. Each accepted edit accounts for each old occurrence and every newly created one. Each writer reproduces the accepted revision, including its dependencies. Checking only the second part could save a project that had already lost a placement during load, repair or duplication.

This narrows [W10 §5](W10-base.md#5-u7--project-readers-and-preservation) using [persistence §§2, 11, 13–14](../../persistence.md) and [PlacementHost](../../adapter.md#29-placementhost-persistence-hooks). It proposes no new guest API or format numbers beyond those chapters. `source` denotes pinned source or a cited prior source investigation. `measured` denotes the isolated experiment below. All interfaces, estimates and test requirements are `hypothesis`. No app or delivery gate was run.

## 1. Try to avoid changing the model first

The strongest competing design keeps the original document and overlays the delta between its typed projection and the edited model. FilmCraft (FC) and craft-libs have related implementations. EffectCraft (EC) needs the same protection. Given two equal visible effects with different hidden bytes, doing nothing and swapping them have identical typed before/after images. No merger of those images can produce both correct answers. Even with unique IDs, inserting a fresh ID could mean “duplicate A” or “create an independent effect”. The merger needs the edit's intent or the data carried by the new element.

### Experiment · measured

The probe calls the actual `overlay::merge` from FC and `NewerFile::{compare,restore_into}` from craft-libs. Each of four synthetic rows has the same effect name, a distinct visible radius and an unknown `future` value tied to that radius. Permute just the typed rows. Repeat with distinct numeric top-level `id` fields. Radius is the test oracle only. Neither algorithm gets a radius-based matching rule.

| Input | FC folder merge | Shared newer-file helper |
|---|---|---|
| 24 anonymous permutations, identity included | Only the unchanged order retained the fields. All 23 changed orders lost all four fields. | 23 wrong orders, 72 wrong attachments across 96 positions. Every lost-field report was empty. |
| Same 24 permutations with numeric IDs | 24 correct | 24 correct |
| Two visibly identical anonymous rows, swapped | Returned original order of hidden values | Outside this test |
| One keyed row copied to a fresh ID, then separately tried with a repeated ID | Fresh ID lacked the hidden field. Repeated ID received a second copy of the field. | Outside this test |

`source` FC `crates/format/src/project_folder/overlay.rs:12–57` compares typed equality first, then tries numeric IDs on raw and old lists. It never proves uniqueness in the new list. `editor.rs:318–340` can fall back to a typed write with stored paths. Both craft-libs pins have blob `0a3141606e7932b2ab9d4257663366645fb15edc` at `crates/format/src/newer.rs`. Its `vanished`, `surviving_anchor`, `Positions::find` and `apply` at 315–463 allow name or unchanged-length index matches. An empty loss report cannot certify ownership. This is an experiment on two functions, with no claim that EC or FC calls the shared helper.

Scratch in `~/.cache/q1a-1213/probe` uses offline `serde_json = 1.0.157`, copied pinned `newer.rs`, `newer_tests.rs`, the `Newer` declaration from `format/src/lib.rs:106–114` and FC overlay blob `c6e45b97b7e3d3c5e9e0094f66c6dae98015321c`. An initial setup missed the separate test module. After including it, the full run in a fresh target directory was

```sh
cd "$HOME/.cache/q1a-1213/probe" && TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/check-target" timeout 115s cargo test --offline --locked -j 1 --lib -- --nocapture --test-threads=1
```

**20 passed, 0 failed**, 7.13 s build, 0.05 s tests. The run included 16 existing tests and four new probes. The probes assert the observed failures above. `framed_snapshot_model` round-trips two IDs and a synthetic base64 string through JSON, delete and snapshot restore. It tests only the ownership example. Real V1 decoding, ID allocation, asset validation and host writers remain untested.

### Choices · hypothesis

| Choice | Reorder, delete, duplicate and undo | Autosave and recovery | New required data | Host cost |
|---|---|---|---|---|
| A `#[serde(flatten)]` map on every struct | Moves with an intact struct and its undo image. Rebuilding it can drop fields. Clone copies IDs and hidden references too. Unknown enum variants still fail. A JSON tree can change raw numeric bytes and collapse duplicate keys. | Works only on paths carrying every augmented type, including outer envelopes, migrations and snapshots. No membership rule for external data. | Cannot distinguish ignorable fields from required semantics. Needs a separate guard. | One bag per extensible type, all constructors and conversions, plus the same ID and writer work. |
| Kit-owned envelope with plugin ID, version, bytes and digest | Value follows the element and history. Two uses of the same build can have identical bytes. A digest identifies content, so an occurrence ID and copy rule are still needed. | Can work if all writers use the codec without lookup. Requires every pre-L0 reader, recovery tool and format library to understand or mirror the kit wrapper. | A protected native schema is still needed. Parsing a future header can itself fail. | One tagged slot per owner family, same IDs and writer work, plus kit coupling or duplicate wire definitions. |
| Whole-document raw overlay | Keyed reorder and deletion can work. Copy needs provenance. Untagged equal rows are undecidable. Undo must restore the matching raw base and edit history. | Carry raw state, assets and correspondence through every generation, even when converting folder to flat or XML. | Needs a separate guard. An unknown required change may make even a faithful field merge unsafe. | Small for unedited JSON. Safe edits add tracking for each list, copy and history path. |
| **Chosen refinement of the envelope** | Each occurrence stores one frame. Move carries it, deletion removes it, copy explicitly rekeys, history restores it. | The native snapshot owns the same bytes on every path. Shared checks work before kit integration. | Freeze the outer frame and distinguish native requirements from inert payload semantics. | One format implementation across hosts, one native attachment and audited writer paths per host. |

**Change budget per app, estimated production Rust lines touched.** Count an added or replaced logical line once. Scope is the first effect stacks, namespace attachments, IDs, routing to preservation checks and the listed reader/writer paths. Excludes shared libraries, tests, rendering, UI, a new asset backend and general atomic-writer work. These are planning ranges, with no measured implementation diff.

| Work | EC | FC |
|---|---:|---:|
| Tagged model, identity, edit/copy/undo and owner walk | 150–300 | 250–500 |
| Read gate, legacy capture, normal and alternate saves | 150–300 | 150–300 |
| Recovery, folder history and retention wiring | 50–100 | 200–400 |
| **Chosen total** | **350–700** | **600–1,200** |

The estimates allow tens of lines per independent path below, more for FC's split/transfer and folder reconstruction. For comparisons use these totals as the common work for safe rewrites, replacing the slot representation as appropriate. Kit-only storage has roughly the same host cost if all readers link it. Flatten adds roughly 2–4 lines per covered type and 1–3 per constructor or conversion beyond that, plus raw capture for unsupported variants. A safe overlay still needs stable IDs and explicit copy/delete history. Allow another 20–50 lines per independently reconstructed collection or snapshot to carry that correspondence. These incremental estimates have no upper bound for unknown variants. For scale, a lexical count in `crates` and `apps` over Rust files excluding `**/tests/**` and `*test*.rs` found 68 EC matches for `\bPropGroup\s*\{`, 31 FC matches for `\bEffectInstance\s*\{` and 20 FC `filmcraft_format::encode(_with_view)?\(` calls (`measured`). Matches include declarations, return types and inline tests. They indicate the review surface only. No size of unkeyed overlay satisfies the swap case.

## 2. Contract · hypothesis

**craft-libs, `crates/format/src/foreign.rs` in `craft-format`.** Add this alongside `newer`. Keep permissive restoration away from protected data. Re-export the relevant types in each native format crate. This is a proposed Rust surface, with private fields and signatures shown without bodies.

```rust
use std::io::{Read, Write};
use std::num::{NonZeroU32, NonZeroU64};
use std::sync::Arc;

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub struct PlacementId(NonZeroU64);

#[derive(Clone, Eq, PartialEq)]
pub struct StoredPlacement {
    id: PlacementId,
    bypass: bool,
    record_version: NonZeroU32,
    payload: Arc<[u8]>,
}

pub enum Carrier { Json, Xml, Binary }
pub enum PreserveError {
    Io(std::io::Error), InvalidFrame, Limit, DuplicateId, DuplicateSlot,
    AmbiguousOwner, ChangedRecord, ChangedMember, UnsupportedRequired,
}

impl PlacementId {
    pub fn new(value: NonZeroU64) -> Self;
    pub fn get(self) -> NonZeroU64;
}

impl StoredPlacement {
    pub fn id(&self) -> PlacementId;
    pub fn bypass(&self) -> bool;
    pub fn record_version(&self) -> NonZeroU32;
    pub fn payload(&self) -> &[u8];
    pub fn write(&self, carrier: Carrier, out: &mut impl Write) -> Result<(), PreserveError>;
}

pub struct FrameBudget {
    records_left: u32,
    bytes_left: u64,
}

impl FrameBudget {
    pub fn new(remaining_native_bytes: u64) -> Self;
    pub fn read(&mut self, carrier: Carrier, field: &mut impl Read)
        -> Result<StoredPlacement, PreserveError>;
    pub fn frame(&mut self, id: PlacementId, bypass: bool, version: NonZeroU32,
                 payload: Arc<[u8]>) -> Result<StoredPlacement, PreserveError>;
}
```

Use one budget per bounded decode or construction pass, shared across nested records. `read` gets a reader limited to the exact native field, checks size before allocation and rejects trailing content. `frame` applies the same limits to in-memory creation. Charge the entire candidate again at commit, including cloned values. Use [the existing limits](../../limits.md) for frame length, count, depth and combined storage, with stricter native limits winning. Check encoded sizes and overflow independently. No unbounded `Deserialize` path. At the native parser, reject duplicate keys and invalid links **before** conversion to a map or typed repair.

Use [the four-field encoding](../../persistence.md#canonical-bytes) unchanged. JSON `craft_plugin` carries a decimal-string ID, Boolean bypass, nonzero u32 version and standard padded base64. EC XML transports that JSON object. Direct XML uses the specified namespace. Binary uses little-endian u64, one Boolean byte, u32 version, u32 length and exactly that many bytes. Keep the original decoded payload even for known records. V1 contains the package and entry pin, package digest, versions, parameters, keys, refs, private bytes and fallback. The package digest identifies the build. A member hash checks integrity. Neither is an occurrence key. A second copy of pin metadata outside the payload would create conflicting authorities.

**One shared check.** The following is a transient view of one revision. The app enumerates the native owners, including hidden slots, directly from the snapshot. There is no separately saved index to reconcile.

```rust
use std::collections::BTreeMap;

#[derive(Eq, PartialEq)]
pub struct Member {
    pub length: u64,
    pub sha256: [u8; 32],
}

pub struct ForeignRecords<'a, Owner, Key> {
    slots: BTreeMap<(Owner, u64), &'a StoredPlacement>,
    members: BTreeMap<Key, Member>,
}

impl<'a, Owner: Ord, Key: Ord> ForeignRecords<'a, Owner, Key> {
    pub fn checked(
        slots: impl IntoIterator<Item = (Owner, u64, &'a StoredPlacement)>,
        members: impl IntoIterator<Item = (Key, Member)>,
    ) -> Result<Self, PreserveError>;
    pub fn verify(&self, actual: &ForeignRecords<'_, Owner, Key>)
        -> Result<(), PreserveError>;
}
```

- `Owner` is the typed durable parent and slot family within this document. The u64 is its **current position among all siblings**, including built-ins. Position checks saved order. It never selects a prior element. Require a unique native owner walk, unique slot coordinates and unique placement IDs across the revision. Equal IDs in successive history snapshots are normal. Check each snapshot separately.
- `Key` distinguishes owner-qualified named attachments and dependency edges, including logical asset identity and role. It also names retained unreferenced members when required. Stream and verify lengths and SHA-256 against actual content via the native container or `craft-document-bundle`. Reject repeated keys before insertion. Share physical immutable pages by digest while retaining both logical edges. Compare complete maps, including exact frame bytes, and reject extra rows too. Check raw bag/legacy bytes directly in their native codec alongside this inventory. Native gates and asset validation must succeed before constructing it.
- For recognized records walk every saved reference, manifest, page and rendition. For an unknown payload with unenumerable dependencies retain its entire possible owner/asset space, preserving IDs, available bytes and unresolved links. Forbid an edit, garbage collection, transfer or conversion if it could invalidate that space. If retention is impossible, refuse the write. Never infer an empty dependency set from a failed projection. A missing asset stays visibly unresolved. No complete bundle receipt until verified. A flat route without managed assets must use a verified bundle or refuse.
- Root and node [data bags](../../persistence.md#10-plugin-owned-data-on-nodes-and-documents) remain owner-local typed namespaces with opaque values. Include owner, package, entry, digest and key in the comparison even with zero placements. A named bag is independent of the general-purpose flatten technique. Bound and preserve legacy bytes before migration. For arbitrary same-schema unknown fields outside the tagged grammar, carry a proven owner-local raw value or refuse editable rewrite. If the owner is anonymous and the association cannot be established, preserve the original source read-only. No inference from array length.

**Kit.** `craft-plugin-wire` validates known record versions. `craft-plugin-adapter` projects missing status, typed dependencies and checked copy/remap plans. The boundary can be as small as

```rust
pub enum Projection<T> { Known(T), Inert }
pub fn inspect(version: NonZeroU32, payload: &[u8])
    -> Result<Projection<PlacementV1>, InvalidRecord>;
```

A valid V1 with no installed package is still structurally known. A future version or unrecognized critical semantics stays inert. A malformed known field fails validation. The app retains every valid frame regardless of projection availability and uses a generic placeholder if it cannot even read the pin. No guest calls, inferred upgrades or store substitution during open, undo, save or recovery. Use inert carriage before L0. Only expose operations requiring V1 interpretation after validation is available. Keep the kit and craft-libs independent for this feature.

**Each app.** Compare source inventory with the loaded snapshot before allowing edits. After every proposed edit, derive the expected inventory from the prior accepted one plus the authorized operations. Validate the resulting native snapshot against it before commit. An unmentioned deletion, second use of an ID or change of owner is a failure. Keep the inventory derived or cached per immutable revision. Reuse validated immutable subtrees and member hashes when their identity and content are guarded. No full-document JSON clone is needed. Saving compares that revision with an independently reopened stage, never with a second serialization of the same potentially lossy projection.

## 3. Identity under duplication and undo · hypothesis

Use a checked document allocator above every live, referenced and reserved ID. Keep the high-water mark outside reversible snapshots, persist its maximum on save and reconcile it across retained roots on recovery. Refuse exhaustion and duplicate input IDs. Never silently renumber a damaged file. A snapshot clone preserves IDs. A user copy goes through a separate fallible remap of the complete selected fragment. Moving within an ordered list carries the frame intact.

Assume a V1 effect whose package is absent, with opaque private bytes P, no references needing rebinding, and asset M. The native parent is L. Allocation gives 7 then 8.

| Accepted step | Ordered live frames on L | Ownership |
|---|---|---|
| Load | 7(P) | 7 owns one reference to M |
| Duplicate 7 | 7(P), 8(P) | 8 independently owns its copy. P and M can share immutable storage |
| Delete 7 | 8(P) | History retains 7(P) and its asset lease |
| Undo delete | 7(P), 8(P) | Restore 7 at its original position. Leave 8 unchanged |
| Save and reopen | 7(P), 8(P) | Exactly two occurrences. Later replacement of 8 cannot mutate 7 |

The two **placement IDs cannot collide** on an accepted path. Never use a template instance ID as a placement ID. For runtime work use a fresh open epoch, placement ID and live generation. Advance the generation on deletion, replacement and restore. Reject stale results even if the restored bytes are equal. Undoing the duplicate and branching to a fresh copy must issue a third ID. Redo restores the recorded ID when that branch still exists.

X29 concerns EC's `essential::InstanceIds` (`project/src/essential.rs:307–353`, `engine/src/session/edit.rs:247–254`, `source`). They identify template layers by comp and layer, are reset on replacement and can be shared as context by two effects on that layer. They cannot distinguish these placements. FC's `EffectSel::of/index` (`engine/src/lib.rs:425–443`) counts same-name predecessors. Reorder can retarget it.

**Harder variant.** If the payload itself is unknown and may contain its own ID or a reference that must change, refuse duplication before minting a visible copy or adding an undo group. Allow it only with proof of unaffected references or an intact nested identity space. For known V1, remap typed IDs and references in one transaction when needed, preserving private and extension bytes exactly. Never parse or patch private bytes. A kind with stricter copy policy keeps it. Reordering an intact unknown frame within its original owner remains possible when references and dependencies survive.

## 4. Native changes in dependency order

`source` paths below start at each repo's `crates/` unless marked `apps/`. The changes are `hypothesis`. Pins follow [W10 locks](W10-locks.tsv). Target the active craft-libs repo. The plugins-craft-libs mirror is history only. Merge the shared change before updating consumer pins. Reserve the next versions with the format owners and qualify old readers before enabling writes.

**Shared first.** Add the common code above and fallible native envelope helpers. An unsupported **native requirement** means no editable open, autosave, migration or cleanup, even when present only in history. Bump the native version for every required change old writers cannot preserve. Unknown mandatory flags inside a supported header also refuse. A new required **payload** field instead raises the record version. An older frame-aware host can preserve it without executing it. A surprise field in a known payload freezes the record. Reject malformed known data, disguised pre-feature tags and ambiguous owners. A higher `savedBy` alone is insufficient evidence either way.

### EffectCraft `c365cc90aa69` with craft-libs `842aedc3b7fd`

1. **Read and migrate.** In `ecproj-format/src/lib.rs:66–83,92–158` gate schema 3. Call `Head::read` ahead of typed decode in `project/src/item.rs::from_json_repaired:398`, then capture legacy fields before `fix_next_id`, `repair_item` and `engine/src/session/edit.rs::upgrade_effects:333`. Preserve the schema-2 effect-space threshold. In `engine/src/interchange/xml_project.rs:189–204` reject duplicate members before `Map::insert`. Test `from_xml` and `to_xml` separately. Keep archived project and layer plugin maps with their distinct owners.
2. **Own the slot.** Add a tagged plugin group to `project/src/props.rs::GroupKind/PropGroup:171,258` under the layer effects group. Use its UID as the single placement identity after checking uniqueness document-wide. Derive the native UID and enabled view from the frame ID and bypass, or reject disagreement at the boundary. No second editable set of values. Include attached bytes in `Project::same_content` (`item.rs:346`) and `Session::edit_inner` (`session/edit.rs:52`), including bag-only changes. Check `Project::alloc/fix_next_id` for exhaustion and reserve IDs across `undo/redo/replace_project:164–254`.
3. **Edit.** In `engine/src/cmd/effect.rs::find_fx:314` give placement lookup an exact ID path. Its current number can fall back to an ordinal. Audit `remove/reorder/duplicate/paste:857–1165`, `PropGroup::reassign_uids:589`, layer and comp copies in `cmd/edit.rs:104` and `cmd/project_items.rs:248`, and `essential::offset_ids:795` on import. Carry plugin frames through the same checked remap. Missing-definition filtering in [W05](W05-effectcraft.md) and X24 must never define the persistence walk.
4. **Write and recover.** Make `to_file_json_with_view:372` and a fallible compact variant feed the same verified writer. `item.rs:385–391` currently defaults serialization errors to empty strings. Replace both `autosave_write` calls in `engine/src/settings/session_settings.rs:386,395`, including the background job. Guard `commit_autosave/autosave_wait`, `settings/autosave.rs::begin/update`, rotation and recovery with verified generation identity. Cover `cmd/file.rs::file_text/save_to`, `cmd/file_more.rs::save_copy/collect_files:117,507`, `home/templates.rs::save_as:843–900`, `render_queue.rs::start_render_with:705–756` and `apps/effectcraft-web/src/persist.rs::snapshot/restore:188–209`. Refuse unsupported carriers. X28 stays open until both autosave routes and normal recovery pass.

### FilmCraft `05825bc05f5a` with craft-libs `51ae85bca957`

1. **Read and write flat.** Append a 22→23 migration in `fcproj-format/src/lib.rs::MIGRATIONS`. Keep `detect_bytes/check_supported` ahead of conversion, guard `ProjectRecords::split` in `records.rs:87` before map creation, and replace `encode`'s `unwrap_or_default` with a propagated failure. Connect `format/src/lib.rs::decode/validate_loaded/encode_with_view:103–145` and `engine/src/commands.rs::open_project/write_project:5795,5634` including Save As, save-copy and backup. Keep records out of the optional view.
2. **Own the slot.** Add a tagged native-or-plugin element to the ordered lists using `project/src/effect.rs::EffectInstance:106`, `track.rs::TrackItem/Track:87,318` and `sequence.rs::Sequence::master_effects:159`. Give each plugin occurrence a project ID. Preserve native elements with extras by keyed capture or refuse unsafe edits to anonymous lists. Include submix and source-graphic owners where present. Extend `Project::max_id/alloc_id`, `format/src/lib.rs::next_id:221` and `Sequence::reassign_ids:264`. Resolve plugin selection by ID. X16's `TrackItem::has_standard_effects:234`, `render/src/plan.rs::gpu_chain:260` and `render/src/lib.rs::item_layer_ex:580` must see an explicit missing row. Never count saved rows via `EffectInstance::def:200`.
3. **Edit and restore.** Rekey copied descendants in `edit/src/lib.rs::split_track_item:111` and `copy_items:631`. The right half currently starts from a clone. Keep the continuing left identity. Apply the same rule in `engine/src/commands.rs::paste:4876`, `presets.rs::instantiate/put_effects:744,816` and folder transfers. Validate `effects.remove` at 3899 against the targeted occurrence. Keep IDs, bytes and member leases in `engine/src/lib.rs::checkpoint/roll_back/undo/redo:1350–1472`.
4. **Folders and independent history.** In `format/src/project_folder/` gate layout 3 in `mod.rs::check_manifest:120`, `pack/unpack` and `revisions.rs::save_records/commit`. Gate every cut, even when the live one is clean. In `editor.rs::FolderSnapshot::open/save_transfers`, `put_edit`, `save_item` and `save_metadata`, carry the tagged frame as typed bytes. For protected data forbid fallback to `with_stored_paths` after an unfaithful merge. Verify unchanged reused records too. Gate both headers before `recovery.rs::extract/restore_copy:110,189` projects historical items. Remap a restored copy. Version `checkpoint.rs::CheckpointStore::write/CheckpointFile::append/load_checkpoint:80,212,121` independently. Reject repeated item IDs before insertion at 135–136. Include member leases in retention and `clean_up`.
5. **Recovery.** In `engine/src/autosave.rs::write_journal:1162` publish snapshot and metadata for one verified generation. Isolate `recovery_root/scan_candidates/load_candidate:684–730` from old recursive cleanup. Validate `commands.rs::recover:5822` before adoption. `auto_save:1208–1252` writes a dated copy and optionally the primary. Give each its own check, relative-path projection and receipt. Cover F-31 and F-32 together in [W06](W06-filmcraft.md).

**All hosts.** Keep the last good generation and the first incompatible-save backup. Stage immutable members, reread via the actual reader and compare against the captured revision before a guarded switch. If the live revision advances, a prior completion cannot mark it clean. Before-switch failures preserve the prior head, dirty state and recovery roots. After a possible switch distinguish uncertain durability or unknown outcome from refusal. Keep both generations and reconcile by operation ID before retry or pruning. Apply [the carrier matrix](../../persistence.md#14-per-app-format-work) to every additional host, including detached sidecars and web storage. A route unable to meet the contract remains read-only or offers a lossless copy.

**X34 is a different owner.** Preserve the layout's stable place key and tab order with an inert placeholder, independent of the project frame or runtime mount. See [C1 P1–P2](C1-ui-journey.md) for EC `sync_panels` and FC `read_saved`. A project round trip cannot certify layout recovery.

## 5. Property suite required before L0 · hypothesis

Run a shared model test in `craft-format` and the same generated traces through each host's public edit and storage routes. Use [R01–R08, U01 and F01–F04](../../research/persistence-review.md#acceptance-matrix) as fixed regressions. Record the pin, seed, shrunk input, commands, observed raw artifact and receipt for every failure.

1. **Generate** a small forest of ordered native stacks with built-ins interleaved, repeated labels and identical visible twins. Assign independent oracle tokens to occurrences. Mix valid V1 missing, disabled and known entries, different digests for the same version, bounded future payloads including non-UTF8, duplicate byte strings under distinct IDs, root/node namespaced values, shared and private pages, hidden history-only assets and legacy unknown fields. Generate near-limit lengths, count, depth, ID exhaustion and absent, corrupt or ambiguous members separately. Include future bytes `AP8=` at V2 and the same invalid V1 as opposite controls.
2. **Drive** save → close → load → random edits → save → close → load again. Interleave title-only and known-sibling edits, reorder, move, insert, duplicate, delete, split, paste twice, bypass when allowed, undo, redo, branch, Save As, autosave, crash/recovery and compaction. Vary the second carrier. Include the exact 7/8 trace, same-length delete/insert, a restore while a late result targets the deleted generation and a save overtaken by an edit. Shrink by removing operations while preserving token dependencies, then owners, siblings, bytes and assets.
3. **Oracle** keeps an ordered sequence of token, durable placement ID, owner, full slot position, bypass, version, original bytes and dependency edges per revision, plus bags and retained member bytes. It updates by edit intent without calling the production merge, ID matcher or encoder. Observe newly allocated IDs and assert freshness. Compare an independent raw walk of the artifact and a normal reopen against that oracle. Every surviving token occurs exactly once with its expected owner, order and bytes. Only an authorized delete removes one. Only a successful copy adds one descendant per copied occurrence. Undo restores the exact prior relation, redo the exact successor. Check the full relation, since even a perfect multiset of hashes can hide a swap.
4. **Refusal is constrained.** Valid supported unrelated edits, keyed moves, known missing-plugin duplicates with no affected references and ordinary saves must succeed. Classify unsafe operations in advance. Invalid associations, unsupported required native fields, malformed known records, unprovable remaps or inadequate capacity must fail before a destructive step. A refused edit makes no undo entry. A refused save leaves original and previous recovery bytes intact and retains the accepted dirty edit. Inject faults at backup, member write, validation, switch, acknowledgement and cleanup. Verify the separate post-switch outcomes above. Require zero guest calls.
5. **Negative controls.** Exercise the exact old EC schema-2 and FC schema-22 readers, FC layout 1/2 readers and detached checkpoints against protected artifacts. Require refusal or read-only inspection and unchanged source and recovery hashes. Reproduce current same-schema loss first. Then mutate a stage by swapping payloads, deleting one row, adding an extra row with a fresh ID, repeating an ID, changing only bypass, losing a page, or mixing snapshot and journal generations. Each must be caught independently. A writer that always refuses, a test comparing only typed state and a reader that silently drops both sentinels must all fail this suite.

**Open proof.** D-read still needs the pinned native loss controls and old-reader runs. Preserve still needs the proposed host traces through real recovery and publication. The isolated permutation result rules out two shortcuts. It grants no implementation credit.
