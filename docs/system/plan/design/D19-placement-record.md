# D19 · Placement record and version boundaries

**Draft A4 · 15 December 2026.** M1 proposal against plugins-home `919f5175d62d`. No format reservation,
implementation, runtime result or independent approval. Observations below are source readings at EffectCraft
`212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb` and old kit `7c9c70be34e1`.
Shared format citations use each app's locked revision, specified below. All design sections are proposals.

**Integrator note (Fable).** Recorded as Astra wrote it in task A4. "Proposal H1, H2, H3" and the fixtures of the
same names in section 7 are this chapter's per-editor proposals, not the queue's task IDs H1 to H3. Fable sampled
four citations at the pins (FilmCraft checkpoint cleanup and overlay merge, PhotoCraft coverage multiply,
EffectCraft `Property`) and all four matched. Fable accepts this as the working draft. It is not independently
reviewed. Open objections A4-O1, A4-O2 and A4-O3 are in the [queue](QUEUE.md#open-objections); a persistence and
recovery skeptic (PS1) and question D20 are queued against it.

## 1. Start with the writers

### EffectCraft

**Observed.** A composition layer owns a property tree. The Effects group holds ordered groups identified by
UID. A native effect kind stores an effect string. A property has a UID, value, keys and optional expression.
See plugins-effectcraft/crates/project/src/layer.rs:641, plugins-effectcraft/crates/project/src/props.rs:60,
plugins-effectcraft/crates/project/src/props.rs:192 and plugins-effectcraft/crates/project/src/props.rs:258.
Paste reassigns subtree UIDs at plugins-effectcraft/crates/engine/src/cmd/effect.rs:1149 and
plugins-effectcraft/crates/project/src/props.rs:589. Essential overrides refer to child UIDs at
plugins-effectcraft/crates/project/src/props.rs:198.

`file_text` uses `Project::to_file_json_with_view` and optionally XML. The read-back there is debug-only.
`from_json_repaired` constructs a typed Project before checking schema, then repairs IDs and items.
Raw pretty and compact serializers can return an empty string. Autosave also uses compact project JSON.
See plugins-effectcraft/crates/engine/src/cmd/file.rs:107, plugins-effectcraft/crates/project/src/item.rs:372,
plugins-effectcraft/crates/engine/src/interchange/xml_project.rs:93 and
plugins-effectcraft/crates/engine/src/settings/session_settings.rs:369.
At `842aedc3b7fd` the format accepts up to schema 2
(plugins-effectcraft/Cargo.lock:1463, plugins-craft-libs/crates/ecproj-format/src/lib.rs:66,
plugins-craft-libs/crates/ecproj-format/src/lib.rs:82).

**Proposal H1.** Candidate schema 3. In `Layer.props → effects → children[i] → Node::Group(PropGroup)`
add `GroupKind::Craft { slot: Slot, lanes: Map<ParamId, LaneLink> }`. Require group UID = frame ID.
`LaneLink { uid: Uid, expr: Option<Expression> }` anchors native links and overrides without a second
stored value. Retain retired links inert. Project temporary child Properties from the frame. Native group
label and display name survive. Expose enabled as the inverse of bypass and reject conflicting mirrors.
Extend effect traversal, UID accounting, reachability, expression targets, paste and the essential override map
together. Gate raw JSON before typed repair and after XML extraction. Make every serializer fallible, including
queue snapshots and background work (plugins-effectcraft/crates/engine/src/render_queue.rs:756,
plugins-effectcraft/crates/engine/src/background/offload.rs:755).

### FilmCraft

**Observed.** Preferences v3 and the developer switch are independent of project storage. See
plugins-filmcraft/crates/engine/src/settings.rs:49, plugins-filmcraft/crates/engine/src/settings/prefs.rs:455
and plugins-filmcraft/crates/engine/src/settings/schema.rs:754. `Project` contains the item graph.
`TrackItem` distinguishes ClipId from source ItemId and owns an effects vector. `Transition` owns one
EffectInstance, cut range, optional endpoints, alignment and reverse. The effect's optional stabilizer analysis
explicitly tolerates old builds dropping it. See plugins-filmcraft/crates/project/src/lib.rs:95,
plugins-filmcraft/crates/project/src/track.rs:64, plugins-filmcraft/crates/project/src/track.rs:87,
plugins-filmcraft/crates/project/src/track.rs:268 and plugins-filmcraft/crates/project/src/effect.rs:130.

Save rebases media and calls `encode_with_view`. The view is disposable. The 256 MiB loader types and repairs
the project. At `9ed0b22e4e41` the format writes schema 22 and checks the header before typed decode.
See plugins-filmcraft/crates/engine/src/commands.rs:5820, plugins-filmcraft/crates/format/src/lib.rs:69,
plugins-filmcraft/crates/format/src/lib.rs:103, plugins-filmcraft/crates/format/src/lib.rs:143,
plugins-filmcraft/Cargo.lock:1860, plugins-craft-libs/crates/fcproj-format/src/lib.rs:16 and
plugins-craft-libs/crates/fcproj-format/src/lib.rs:63.

Folder layouts 1 and 2 are accepted. The overlay replaces an edited array if it cannot match numeric IDs
on every element. A checkpoint rebuilds a flat envelope from independent spans. Historical rescue follows
`visit_source_items`. Restore as copy types and renumbers the cut. See
plugins-filmcraft/crates/format/src/project_folder/mod.rs:123,
plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18,
plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:121,
plugins-filmcraft/crates/format/src/project_folder/recovery.rs:138 and
plugins-filmcraft/crates/format/src/project_folder/recovery.rs:205.

**Inference.** A new optional field on today's EffectInstance can vanish on an older flat resave.
Even preserving unknown fields on keyed folder objects misses a reordered effect array. A nested decimal
string frame ID cannot satisfy the overlay's top-level numeric ID test.

**Proposal H2.** F-01 needs candidate schema 23, folder layout 3 and a separately gated checkpoint index
and recovery directory. Existing cleanup enumerates checkpoint files for removal without decoding the
document (plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:104). A newer flat schema by
itself cannot protect recovery. Change the element type at `TrackItem.effects` and `Transition.effect` to
`EffectUse = Native(EffectInstance) | Craft { slot: Slot, masks: Vec<Mask> }`. Read pre-feature objects
as Native through the native migration. Require the tag in the new grammar. A transition has no outer
effect masks unless its offer defines them. Preserve transition geometry and chronological ClipIds once,
in Transition. Bind progress to its native clock and apply direction once. No synthetic native effect name.
Visit track and master inserts too (plugins-filmcraft/crates/project/src/track.rs:318,
plugins-filmcraft/crates/project/src/sequence.rs:159). Keep those slots closed until routing and fader
semantics qualify separately. Preserve unsupported framed uses inert. Make storage independent of preferences.

### PhotoCraft

**Observed.** `Layer.id` owns layer content. Ordinary duplicates share SmartObject.contents_id.
SmartObject owns its filter stack, rendered cache, stack switch and mask. SmartFilter stores command,
JSON params, blend, opacity and visibility. See plugins-photocraft/crates/doc/src/lib.rs:624,
plugins-photocraft/crates/doc/src/lib.rs:702 and plugins-photocraft/crates/doc/src/lib.rs:758.
`ContentM::Smart` stores the vector. Conversion clones it both ways and saves the cache separately.
`prepare_inner` builds the manifest and collects tiles and blobs. Layer decoding reconstructs typed layers.
See plugins-photocraft/crates/format/src/manifest.rs:350, plugins-photocraft/crates/format/src/convert.rs:187,
plugins-photocraft/crates/format/src/convert.rs:600, plugins-photocraft/crates/format/src/store.rs:1140
and plugins-photocraft/crates/format/src/store.rs:319. At `a7dccb62a088` the current manifest is v1.
See plugins-photocraft/Cargo.lock:2150, plugins-craft-libs/crates/pcraft-format/src/lib.rs:52 and
plugins-craft-libs/crates/pcraft-format/src/migrate.rs:25.

**Proposal H3.** Candidate manifest 2. Change both smart filter vectors to
`FilterUse = Native(SmartFilter) | Craft { slot: Slot, blend: BlendMode, opacity: UnitF32 }`.
Filter visibility projects inverse bypass. Stack switch, filter mask and transform stay on SmartObject.
Independent filter edits belong to the layer occurrence even on shared contents. Keep embedded source
documents in their own ID spaces. The rendered cache supplies no placement identity or delivery proof.
Carry required objects through collection, verification and retention on ZIP, directory and recovery writes
(plugins-photocraft/crates/format/src/store.rs:1168, plugins-photocraft/crates/format/src/store.rs:1252).

## 2. One durable owner, many evaluations

Keep D25 and the four-field frame from plugins-home/docs/system/persistence.md:111.
Revise the raster kind comparison under X2 (plugins-home/docs/system/plan/design/D03-merge.md:58).
One common raster contract, proposed `raster.node@1`, plus versioned native slot constraints.
The frame stays opaque to the format library. The kit validates a known payload. The host joins it to its
own slot and verifies ownership. The following is type notation. V = NonZeroU32, Id = NonZeroU64,
Hash = SHA-256, Map = ordered map, ? = nullable. All frame and payload field names are literal.

```text
Slot { constraint: ProfileVersion, ports: Map<PortId, Binding>, craft_plugin: StoredPlacement }
Binding = StackInput | From | To | Progress | Direction | Ref(RefId) | Lane(ParamId)
StoredPlacement { id: Id, bypass: bool, record_version: V, payload: RecordBytes }
ProfileVersion { id: Name, version: V }
KindVersion { name: KindName, version: V }
EntryPin { package_id: PackageId, entry_id: EntryId, kind: KindVersion,
           package_version: SemVerText, package_digest: Hash }
PlacementV1 {
  pin: EntryPin, entry_state_version: V, semantic_profile: ProfileVersion, seed: u64,
  params: Map<ParamId,SavedParam>, retired_params: Map<ParamId,SavedParam>,
  refs: Map<RefId,SavedRef>, opaque_state: StateBytes, placement_data: SavedPlacementData?,
  placement_blobs: Map<Name,SavedPlacementBlob>, author_records: Map<StoredAuthorKey,AuthorWrite>,
  fallback: Fallback, display: MissingDisplay, extensions: Map<ExtensionId,RecordBytes>
}
SavedParam { value: ParamValue, animation: Animation? }
Animation { clock: ClockId, keys: Vec<StoredKey> }
StoredKey { id: Id, time: RationalTime, value: ParamValue, ease_in: Vec<Ease>, ease_out: Vec<Ease>,
            interpolation: Interpolation, roving: bool, label: KeyLabel?, muted: bool }
Ease { speed: f64, influence: f64 }
Interpolation { incoming: Mode, outgoing: Mode, continuous: bool, auto: bool, spatial: SpatialTangents? }
SpatialTangents { incoming: Delta, outgoing: Delta, continuous: bool, auto: bool }
Mode = Hold | Linear | Cubic
SavedRef = Node { id, contract } | Asset { id, digest, role } | External { digest, role, label }
         | Unbound { contract, label }
SavedPlacementData { data_type, version, asset, digest, source_stamp?, stale_reason? }
SavedPlacementBlob { digest, source_stamp?, stale_reason? }
SourceStamp { inputs: Map<PortId, SourceStampInput> }
SourceStampInput { rendition: Hash, source_range: SourceRange, time_map: TimeMap }
AuthorWrite { write: WriteId, value: StateBytes? }
Fallback { rendition: SavedRendition?, measured: MeasuredFallback? }
SavedRendition { content, coverage, inputs_digest: Hash, quality }
MeasuredFallback { size, baseline, ascent, descent, accessible_text }
MissingDisplay { name, icon }
```

Use the exact subtypes and canonical encoding in plugins-home/docs/system/persistence.md:175,
plugins-home/docs/system/persistence.md:387 and plugins-home/docs/system/document-api.md:858.
V1 payload is canonical UTF-8 JSON with byte-sorted keys, all fields present, decimal strings for 64-bit
integers, normalized finite binary64 as hex bits and padded base64 for bytes. Outer JSON uses base64 payload.
Reject duplicate keys before materializing maps. Preserve untouched payload bytes, including unknown ignorable
extensions. Unknown critical semantics are inert. A critical payload shape change takes a new record version.

Slot lives in the tagged native owner. Encode bindings as objects with `type` in snake case and `id` only for
`ref` or `lane`. Unknown binding grammar needs a new native envelope. Unknown constraints stay inert.
The constraint defines legal port types, stages, clocks and ownership, including fixed host inputs. For example
`from_to@1` binds a → From, b → To, t → Progress, d → Direction. FC supplies chronological A, B and p.
Only the effect maps a reverse to (B, A, 1−p), once, including metadata and temporal ports. Retain exact
span and endpoint rules from plugins-home/docs/system/compute.md:186. An EC stack constraint can bind
a → StackInput, b → Ref(peer), t → Lane(progress) and d → Lane(direction). Declare the latter two as
slot-provided controls with stable schemas, materialized only for a Lane binding. Disallow two writers.
An FC-to-EC change in ownership needs an explicit clock and stage projection or a refused live paste.
The semantic profile fixes the result-affecting choices including layout semantics, time basis and edge rules.
Reject mappings that change the profile. Persist authored recipes only, never transient plans or leases.

**Author example.** Declare a gain lane, a peer port, a typed analysis and a named blob. A permitted session
edit stages the analysis with `tx.set_placement_data` and the blob with `tx.placement_blob`, `write_page`
and `finish`. The host installs the new references together. The processor uses `cx.data_state()` and
`cx.data::<T>()` on committed data. A relink makes the analysis stale even when the media filename matches.
The author must request fresh analysis or decline the dependent result. See
plugins-home/docs/system/persistence.md:245 and plugins-home/docs/system/persistence.md:307.

**Identity.** The durable address is (native document identity space, frame.id). Persist allocator high-water
marks for placement and key IDs in the Project or DocM root, using existing checked counters where compatible.
Advance past all retained history, imports and restored copies. Never repair duplicates by position.
EC includes lane UIDs in its counter and equality walk (plugins-effectcraft/crates/project/src/item.rs:343).
Move keeps ID. Duplicate, independent paste and the new side of a split allocate fresh IDs. The continuing
side keeps its ID. Trim and split preserve source clocks, recheck stamps and invalidate stale analysis.
Undo restores exact IDs and references, without rewinding allocation.

For D13a, derive (open-document incarnation, immutable revision, nested occurrence path, placement, port).
Two uses of one shared composition have one saved placement and two evaluations. Independent copied stacks
have two placements even on identical media. Each edit, undo, redo and reopen changes the live generation.
Queued export retains its own immutable cut, including referenced pages and exact pins, and checks current
authority again at use and publication. Neither a session handle nor an approval is persistent identity.

**Host values.** Materialize all defaults by stable ID, including hidden lanes. ParamValue is tagged by type,
with typed booleans, integers, scalars, points, colors, choices, text, structured values, references or unset.
One authored lane feeds UI, script, expression base and evaluator. Save exact reduced signed rational seconds
on a named clock before SDK projection. EC uses property keys and expressions as projections. FC uses the
clip effect clock and native Param/Keyframe where lossless (plugins-filmcraft/crates/project/src/keyframe.rs:162).
Its outgoing interpolation and influences alone cannot encode every two-sided ease, mute or stable key ID.
Require a richer evaluator or withhold that mode. PC initially admits static lanes. Never sample a whole
track to one value on paste. Unsupported lanes stay intact and inert. Editing one lane validates the whole
candidate and replaces the frame in the native transaction. Retired IDs cannot be reused.

**Private values.** Enforce plugins-home/docs/system/persistence.md:486 before allocation. Opaque state is
one whole replacement up to 1 MiB decoded, empty if undeclared, readable only by the admitted exact entry
or an authorized conversion. Typed analysis is a separate versioned asset up to 16 MiB. Named bulk data
uses immutable 1 MiB pages, last page possibly short. SHA-256 each decoded page and the canonical ordered
manifest of length and page digests. Enforce 4 GiB per blob and the default 1 GiB distinct-page quota per
package and document. No hidden remappable identities in private bytes. All guest references use logical IDs.
The editor maps those to typed native refs. Include selected model digests and roles, never pack bytes or paths.

Count 64 MiB per decoded frame including encoded subfields, depth 32, 16,384 records, 512 active plus retired
lanes total, 262,144 keys per track, 1,048,576 keys total per placement and 512 refs. Apply tighter container
and whole-operation budgets too. Three 64 MiB payloads alone expand to over 256 MiB in base64, already above
FC's file limit. Measure actual serialized lengths before committing an edit to a native-only destination.
Reserve old and new generations, validation and backups. Reuse immutable bytes across history.

## 3. What the pin promises

**Observed precedent.** The old unpacker checks member size and SHA-256
(plugins-craft-extensions/crates/ext-store/src/unpack.rs:166). That check alone cannot identify this placement.

**Proposal.** Use plugins-home/docs/system/engine.md:402 verbatim for package identity. SHA-256 over
`craftplugin/1` followed by one zero byte, file count as u32 LE, then all regular files in path-byte order.
Each contributes u32 LE path length, canonical UTF-8 path, u64 LE uncompressed size and 32 raw SHA-256 bytes
of uncompressed content. Include plugin.json itself, modules, shaders, models present, presets and assets.
Verify index membership and all member bytes. Recompression preserves identity. A one-byte manifest change
or same-version rebuild changes it. Require exact IDs, full version including build text, digest and entry.
An external pack needs its own verified digest. Content identity conveys no authority.

This pins the whole implementation package. It does not freeze decoders, host kernels or device math.
Record the selected implementation, kernel revision, dependency versions and actual input identities on the
execution receipt. Require the saved profile on subsequent routes. A different backend needs qualification
for that profile. A bit-exact archival requirement needs accepted native media or a verified matching rendition.

**Upgrade.** Installation can coexist with old digests and never rewrites a placement. User selects exact
target and scope. Require one direct source row per old digest, entry, kind, profile, entry state and typed
data version or absence. Check owner continuity independently, source schema and new slot eligibility.
Host maps IDs, links, units, keys and tangents. A diameter-to-radius conversion halves signed speeds too.
Retain removed tracks. Get explicit review for loss, new permissions and release of private values.
Only a declared pure target converter sees the changed private channel, once per channel in a bounded draft.
No old executable required. No implicit chains. Show differences, recheck the whole batch, adopt once or
discard all. Undo restores original bytes even if the old code is gone. Different owners require explicit
replacement with reviewed host values only. No conversion of legacy plugin records. See
plugins-home/docs/system/persistence.md:591. Never bind by name or version proximity.


## 4. Read, save and recover

**Two distinct older readers.** A build below the native carrier floor must refuse editable open and every
resave, import-to-edit, autosave replacement and recovery cleanup for that carrier. A separate inspection
reader may show a validated preview. A build that knows the carrier but lacks the payload version, slot
semantics, SDK or exact package preserves the frame verbatim on unrelated saves. Treat unknown fields
outside ignorable extensions as unsupported. Keep all possible assets and owner identities if the closure
is opaque. Permit only edits proved independent. Block pruning, renumbering and subset writes when in doubt.
An invalid frame length, duplicate owner, ambiguous association or malformed known value blocks editable
load. Detect feature tags under a falsely old header before migration. Retain pre-kit data, including
`plugin.run`, as inert native history. No legacy code executes.

**Status.** Opening, layout restoration, autosave and recovery perform metadata checks only.
Keep a bounded native diagnostic beside the document's saved status, separate from authored payload bytes.
Proposed `LastIssue { placement: Id, path: NativePath, route: RouteId, evaluation: Hash, reason: IssueCode }`.
Keep the last unresolved issue per occurrence and route within the native budget. On overflow retain a
per-placement unresolved marker and require fresh preflight. Include diagnostics in native remapping.
Use host codes only. This refines F1-O3 without making local grants portable.

- Missing exact content or a different build shows the required digest and local restore action.
- Disabled shows the local switch. Denied or revoked names the refused resource or permission and review action.
- Unsupported contract, unknown bytes and invalid dependencies show a specific incompatibility or repair action.
- Failed retains a last-failure badge. Re-resolve locally on reopen. Retry on a new admitted evaluation.
  A success elsewhere cannot clear it. Clear only a matching successful retry or supersede on an edited input.
- Authored bypass is undoable. Disabling a package changes no authored bit. Preserve all lanes in both cases.

Show an admissible saved preview with status or an explicit unavailable preview. An unresolved active
dependency blocks affected delivery unless the host can independently verify authorized final coverage,
quality, stage, layout, profile and effective input fingerprint. A stale preview never qualifies.
The expanded D04 graph is known only after planning. A stored digest alone cannot reconstruct dynamic reads
when code is gone. Initially refuse that shortcut for dynamic graphs. Require a host-verifiable dependency
description or an explicit native bake. Preserve the user's native save even when delivery is blocked.
See plugins-home/docs/system/persistence.md:747 and plugins-home/docs/system/persistence.md:802.

**Commit protocol.** One native transaction owns payload, links and referenced objects. Edit commits differ
from file saves. Stage the complete immutable revision, reopen through the destination reader independently
and compare owner paths, order, IDs, raw frames, refs and all required object lengths and digests against
the source walk. Keep a verified backup before the first incompatible overwrite. Switch under the expected
old head with operation ID and recoverable journal. Refuse before switch on missing backup or invalid stage.
After switch, distinguish confirmed save, uncertain durability and unknown outcome. Keep both generations
and block pruning and blind retry on ambiguity. Clear dirty only for a confirmed current primary revision.
Retain objects through undo, redo, recovery, queued exports and outstanding readers. See
plugins-home/docs/system/persistence.md:1466. This strengthens the conditional backup at
plugins-filmcraft/crates/engine/src/commands.rs:5824 and the stamp check at
plugins-effectcraft/crates/engine/src/cmd/file.rs:120.

Use native managed assets with a revision-bound manifest. For each managed dependency store
`Member { digest: Hash, length: u64, role: AssetRole, object: NativeObjectKey }`. PC maps SHA-256
to the existing BLAKE3 storage keys and checks both (plugins-photocraft/crates/format/src/convert.rs:2).
FC folder revisions must include these objects in their integrity and retention walk. Flat EC or FC with
bulk dependencies requires an atomically managed bundle. Until qualified, allow self-contained flat frames
only and refuse bulk-dependent edits on that route before commit. An adjacent unmanaged directory fails
on rename and transfer. An already damaged source with missing pages keeps unresolved references and
its original generation. Never synthesize zeroes or claim a complete collected copy.

## 5. Transfer, output and native adoption

**One dependency traversal per editor.** Seed selected owners in an immutable revision. Walk to a fixed point
over native sources, peers, nests, transition handles, overrides, expression links, placed documents, inactive
and retired refs, masks, typed assets, blob manifests and pages, color profiles and fallback content. Track
visited identities including document namespace. Preserve a dependency cycle without scheduling it to render.
Separate embedded objects from external declarations. Report any external media still needed. Never transfer
installations, permissions, private drafts or model packs. Check limits and display additions beyond selection
before inclusion. Reject an unapproved expansion. Filter the object table to exactly the authorized closure.

**F-42.** `file.exportSelectionProject` calls `closure`, `project_subset`, rebases and encodes a flat file
(plugins-filmcraft/crates/engine/src/project_tools.rs:764, plugins-filmcraft/crates/engine/src/project_tools.rs:813,
plugins-filmcraft/crates/engine/src/project_tools.rs:830, plugins-filmcraft/crates/engine/src/project_tools.rs:851).
Extend both the walk and pruning. Reuse that traversal for historical extraction and restore. A standalone
subset can preserve IDs in a new document namespace. Restore into a current cut needs a single fresh remap.
If external references cannot be expressed or a bulk attachment cannot travel, stop before writing.
Separate XML, EDL, OTIO and per-track exports at plugins-filmcraft/crates/interchange/src/lib.rs:582 and
plugins-filmcraft/crates/interchange/src/lib.rs:606 have no assumed equivalent for a live slot. Native sign
normalization at plugins-filmcraft/crates/interchange/src/timeline_model.rs:1027 is no guest conversion.
Require a proved projection with reopen evidence, or offer a deliberate bake with handles and remove the
live use from the derived cut. Otherwise name affected placements and refuse before sidecars. The same
applies to layered EC and PC outputs where isolated recomposition changes the result.

**Copy.** Native Copy captures a versioned fragment containing slot-ordered owners, frames, links, clock and
unit definitions, dependency closure and optional appearance. Paste validates the entire fragment and maps
native IDs, placements, keys, refs and expressions together. Allocate again on repeated paste. A peer outside
the fragment is included by consent or becomes explicitly Unbound if supported. Never resolve by coincident
integer. An unknown payload requiring remap blocks live paste unless its whole identity space stays nested.
Cross-editor paste needs a qualified bilateral projection. For example a static unary EC use can target a
PC smart filter only at equivalent stage, layout, units and mask semantics. Preserve pin and private bytes
only for an approved representation with compatible data contracts. Reject collapsing animated lanes to constants or
transitions to unary effects. Offer accepted pixels as a separate choice. Missing code can leave a representable
placement inert. A native move within one document keeps IDs. Cross-document drag copies first and requires
a separate confirmed removal. Guest clipboard and brokered transfer carry no raw placement fragment
(plugins-home/docs/system/persistence.md:1268). One paste, upgrade or adoption gives one undo step.
Redo restores stored data and pixels without running the guest. Recheck current eligibility for subsequent use.

**PC adoption.** Observed new-layer fill multiplies alpha by coverage at
plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:608.
Job application checks document and snapshot identity at plugins-photocraft/crates/engine-core/src/jobs.rs:2401.
For D13c let only a single host-selected sealed candidate cross into the current authorized snapshot.
Commit a new `LayerContent::Raster(Surface)` with original intrinsic alpha and a separate editable
`Layer.mask` carrying selection coverage, with geometry, profile and placement in document coordinates.
Persist both with native tiles (plugins-photocraft/crates/doc/src/lib.rs:725,
plugins-photocraft/crates/format/src/convert.rs:213). Apply coverage exactly once. Restrict candidate pixels
to authorized support. Explicitly define revealed content under a disabled mask. Require a pipeline supplying
unmasked authorized pixels or withhold editable-mask credit. Never divide by zero to reconstruct lost color.

Add optional, inert `LayerM.generated` and its Layer counterpart with
`GenerationV1 { pin: EntryPin, model_digests: Map<Name,Hash>, profile: ProfileVersion, seed: u64,
source_digest: Hash, coverage_digest: Hash, accepted_digest: Hash, retained_prompt: Text? }`.
Digests describe adoption, independent of later paint. Retain prompt only on explicit choice. Save no other
candidate, cursor, grant or runnable dependency. Cancellation or stale selection publishes nothing.
Deleting the model cannot disable adopted pixels. Destructive apply likewise saves native pixels.


## 6. SDK compatibility and competing design

Keep D179, plugins-home/docs/system/engine.md:125, plugins-home/docs/system/engine.md:181 and
plugins-home/docs/system/tooling.md:1685. Amend the single raster kind match for X2 only. Validate the
common contract major, typed ports, versioned slot constraint and semantic profile together. Other kinds
keep their own rules. No released identifier changes meaning.

1. SDK crate major covers breaking Rust or ABI changes. Minor adds backward-compatible features. Patch fixes
   preserve contracts. Compile old examples with the newer compatible SDK and compare descriptor and fixtures.
   Recompilation creates a new pin if bytes changed. An SDK semver alone never authorizes loading.
2. Read the exact package format, app range and API. Proposed API 4 loads 4 only. Verify each present
   module's exact (API, descriptor revision) pair, initially (4,1). Only appending to the descriptor can
   take a revision. A changed call meaning takes another ABI major. Data-only entries need no code revision.
   Never probe an earlier runtime for compatibility.
3. Registry 4.x is append-only. A newer reader knows prior declarations. An older reader refuses a higher
   `wire_min` even for an unknown optional reference. Compute that floor over all transitive declarations.
   A known optional operation absent from the offer can report unavailable. A missing required operation,
   selected authored behavior, layout, permission, resource or profile cannot silently degrade.
4. Optional new capability uses a versioned extension. Required changed semantics take a new major. Only
   defaulted compatible additions to open records can raise the contract minor. A new layout gets a new code.
   Keep the major in the pin and recover exact minor requirements from its verified package. Unsupported
   majors stay inert on disk. Development major zero has no stable interpretation or durable release route.
5. Test archived package on new reader and new package on old reader, both with and without an optional
   operation. Assert zero guest calls on incompatible loads, exact save retention and explicit refusal codes.
   Keep O2 as an owner proposal only. Two SDK minors and twelve months before major-only removal, and
   24 months of host support after a kind successor, remain unapproved. Record preservation outlives execution.

**Strong alternative.** A document-level table keyed by stable placement ID with required native links
allows lazy reads, compact deltas and cheap scanning without walking every property tree. It works if every
serializer, subtree operation and historical cut includes the table in the same transaction. FC's independent
cut extraction and PC's cloned smart filters make a stale or missing join particularly easy. Reordering alone
can pass while a restored copy aliases the old record. Prefer inline ownership and a rebuildable summary.
Inline ownership costs larger manifests, full tree validation and native type changes. It still fails when
an unknown payload hides edges needed for a subset. Preserve the entire bounded identity space or refuse.
Reconsider detached required links if measured carrier limits or save allocations defeat realistic documents.
Keep bulk bytes detached within managed storage either way.

## 7. Falsifiers and freeze gate

These are proposed negative fixtures. A cheap implementation can pass each ordinary control.

- **H1, ordinal association.** Control saves one EC effect. Instead put two identical names and package
  labels with distinct digests, private sentinels and key IDs on a shared nested composition. Override one
  lane differently in two parent paths. Reorder, paste into a copied group, undo and redo, compact-save,
  XML-save and restore autosave without packages. Compare ordered UID, lane, override target and raw frame
  tuples. A package summary or positional join swaps the sentinels. Re-enable each exact build and compare
  the two parent outputs. A future opaque payload must survive an unrelated rename byte for byte.
- **H2, missing edge.** Control flat-saves one FC clip. Instead take a cut with two reordered effects, a
  transition and a matte item referenced only by one placement. Put its only analysis page in managed storage
  and an unrelated page elsewhere. Export selection, rescue history and restore a copy beside the live cut.
  Require the matte, correct remapped endpoints and exact analysis page, absent unrelated page, or explicit
  refusal before publication where packaging cannot carry them. A visitor following clips alone loses the matte.
  Repeat with a plugin-free head and placement-bearing history. A prior reader must reject folder and checkpoint
  edits independently. An injected same-schema optional field is the deliberately lossy control.
- **H3, convincing cache.** Control reopens a PC preview. Instead duplicate shared smart contents and change
  one filter's opaque bytes. Adopt a separate generated layer with alpha 0.8 and coverage 0.5 on a transparent
  field. Save ZIP and directory, remove package and model, discard caches, recover and reopen. Require two
  distinct filter identities and raw payloads, unresolved live badges and a delivery block on those live uses.
  Isolate the accepted layer. Expect alpha 0.4 with mask and 0.8 without it within depth quantization.
  Baking coverage twice yields 0.2. Re-edit the mask without a guest call. No unselected candidate survives.

**Before the first non-disposable write.** Include autosave, checkpoints, temporary recovery that survives
restart, queued snapshots, clipboard and collection wherever another reader can adopt them. Freeze the owner
and ID maps, slot and profile vocabulary, canonical vectors and limits, digest domain, private state boundary,
upgrade authorization, closure walk, copied identity rules, diagnostic semantics and fallback eligibility.
Require source and destination byte fixtures, wrong-digest twins, limit and limit-plus-one inputs, interrupted
save on both sides of replacement, stale undo work and old cleanup against each independent root.
Verify archive and recovery membership separately. Reserve actual carrier numbers with format owners against
merged dependency pins only after prior-reader tests in W8 packages 14 and 16, with an equivalent PC gate
(plugins-home/docs/system/plan/work/W8-implementation-order.md:117). Rollback keeps the newer reader available
or opens a verified prior backup separately. Never rewrite a newer file through the rolled-back editor.

D11 owns ordering, H1–H3 own native readers, writers and recovery, C1 owns admission and D09 owns author tests.
The shared frame codec destination still needs owner agreement. Keep it plugin-independent and keep typed
projection in the kit. No durable write until independent correctness and cost reviews and installed-reader
tests pass for that carrier. Authoring, local disposable proof and recording an unqualified gap remain separate.

