# A8-3 · Derived data: table or attachment

> **Integrator note (Fable, 15 December 2026).** Task A8-3 (Sol 6.2 Medium, Archbox), returned 08:00 UTC. Astra's
> third assignment from [D19 revision 2](D19-placement-record-r2.md) section 9. Recommendation: authored state on its
> native owner, every durable result in the document table, rebuildable data in local caches. Its native-change counts
> are estimates. Checked on receipt: no private paths, line lengths, links. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task A8-3 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`,
design `ed2af48d7617` · Sol Medium, not reviewed; source reading only.

## Decision

Use the document table for every durable Result record. Keep authored State on its native owner, and keep evictable
analysis in local caches. Native ownership determines lifetime. A stable Result ID determines identity.
FilmCraft's source transcript already demonstrates this combination. Attachment can match it with a stable ID,
indexed lookup, dependency walk and a revision store outside authored history. It then adds carrier integration
without removing the shared work. Keep the existing native data where it is until an adapter can round-trip it.

Dates, pins, rule and schema names, source identifiers and citation line numbers are literals. Quantities are labelled
as counts, arithmetic or estimates. FC, EC and PC refer to FilmCraft, EffectCraft and PhotoCraft.

## Native behavior at the pins

**FilmCraft**

| Data and storage | Validity and lifetime under edits |
|---|---|
| Waveform peaks in UI `PeakCache`, by item and audio stream. Nested sequence peaks use a sound-content key memoized per session revision. plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:158 | Active source identity includes the resolved audio file, pool generation and media/proxy records. Missing source hides cached peaks. Cut and paste copy clips, remap occurrence IDs and keep the source, so source peaks are reused if identity matches. Deleting the occurrence stops demand. Undo restores demand, and can hit a resident matching cache. Opening a project clears the UI peak cache. plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:225, plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:268, plugins-filmcraft/crates/ui-egui/src/panels/timeline.rs:75, plugins-filmcraft/crates/engine/src/commands.rs:2264, plugins-filmcraft/crates/engine/src/commands.rs:5019 |
| Thumbnail frame and texture caches. Key is item, frame, width and revision. plugins-filmcraft/crates/ui-egui/src/app/textures.rs:78 | Revision/content changes cause a miss, with an older texture allowed as a UI placeholder. Copy, split and cut only change requests. Delete removes demand and undo can reuse matching entries. No timeline clipboard thumbnail payload. A poster-time choice is separate native metadata (plugins-filmcraft/crates/engine/src/keyboard.rs:57). plugins-filmcraft/crates/ui-egui/src/app/textures.rs:103, plugins-filmcraft/crates/ui-egui/src/app/textures.rs:138, plugins-filmcraft/crates/engine/src/commands.rs:4916, plugins-filmcraft/crates/project/src/item.rs:325 |
| Media proxy `MediaRef` and `proxy_made_from: FileRecord` on `MediaClip`. Proxy file lives externally. plugins-filmcraft/crates/project/src/item.rs:65 | Compare origin with the current original record. Legacy proxies without an origin never mark stale. Clips share the source through split/copy/cut/delete and undo. Bin item duplication clones the proxy reference. Attach/detach are edits. Removing the media item removes its project reference, without deleting the proxy file through that path. plugins-filmcraft/crates/project/src/item.rs:229, plugins-filmcraft/crates/project/src/lib.rs:271, plugins-filmcraft/crates/engine/src/proxies.rs:705, plugins-filmcraft/crates/engine/src/proxies.rs:964, plugins-filmcraft/crates/engine/src/clip_ops/common.rs:185 |
| Timed words and speaker dictionary in `Project.transcripts: BTreeMap<ItemId, Arc<Transcript>>`, in source time. Folder carrier has source sidecar handling. Local recognition cache separately keys content, duration, model and options. plugins-filmcraft/crates/project/src/lib.rs:111, plugins-filmcraft/crates/project/src/transcript.rs:66, plugins-filmcraft/crates/format/src/project_folder/editor.rs:526, plugins-filmcraft/crates/engine/src/transcript_cache.rs:9 | Job install verifies media and transcript revisions. Already-saved words are read by source ID in the projection, without a content-stamp comparison there. Split/copy/cut/delete of clips changes their views only, and undo restores views. Bin duplicate does not copy the separate transcript map entry. Remove Items leaves that map alone in this helper. Explicit Delete Transcript removes its entry as an undoable edit. Selection export prunes transcripts by included items. plugins-filmcraft/crates/engine/src/transcript.rs:1081, plugins-filmcraft/crates/engine/src/transcript.rs:1199, plugins-filmcraft/crates/edit/src/transcript.rs:68, plugins-filmcraft/crates/edit/src/lib.rs:111, plugins-filmcraft/crates/project/src/lib.rs:271, plugins-filmcraft/crates/engine/src/clip_ops/common.rs:185, plugins-filmcraft/crates/engine/src/transcript.rs:1329, plugins-filmcraft/crates/engine/src/project_tools.rs:843 |
| Authored `Caption` and `CaptionTrack` in sequence time. plugins-filmcraft/crates/project/src/caption.rs:122, plugins-filmcraft/crates/project/src/sequence.rs:231 | Copy/cut uses its own clipboard. Paste reissues IDs. Razor splits a cue, delete/ripple edits cues, and history restores the sequence. They have no transcript freshness check. Derived word projection and native cue values can diverge. plugins-filmcraft/crates/edit/src/captions.rs:57, plugins-filmcraft/crates/edit/src/captions.rs:281, plugins-filmcraft/crates/engine/src/captions.rs:356, plugins-filmcraft/crates/engine/src/captions.rs:388, plugins-filmcraft/crates/engine/src/lib.rs:1560 |
| `StabilizerAnalysis` on the effect instance, with packed base64 motion. plugins-filmcraft/crates/project/src/effect.rs:146 | Clip copy clones the effect. Cut/delete drops the live occurrence. Split clones effects but changes sampled span and invalidates the old key. Direct relink sweeps affected clips, including resolved subclips. A nested outer clip or same-path watcher refresh can retain a matching old clip key. Rendering also checks method/detail/rate/step count and bounds. Install patches compatible undo snapshots. plugins-filmcraft/crates/engine/src/commands.rs:4919, plugins-filmcraft/crates/edit/src/lib.rs:111, plugins-filmcraft/crates/render/src/vfx.rs:216, plugins-filmcraft/crates/render/src/vfx/temporal.rs:407, plugins-filmcraft/crates/engine/src/relink.rs:377, plugins-filmcraft/crates/engine/src/relink.rs:474, plugins-filmcraft/crates/engine/src/media_watch.rs:423, plugins-filmcraft/crates/engine/src/stabilizer.rs:637, plugins-filmcraft/crates/engine/src/stabilizer.rs:671 |

**EffectCraft**

| Data and storage | Validity and lifetime under edits |
|---|---|
| Waveform `Summary` in UI cache by footage item ID, optional disk peaks by path, size, mtime and resolution. plugins-effectcraft/crates/ui-egui/src/panels/waveform.rs:21, plugins-effectcraft/crates/engine/src/footage/media_cache.rs:12 | Layer maps its visible time to source bins. Split/copy/cut/undo preserve footage ID, so no waveform is copied and surviving layers share the cache. Removing source/layer stops demand. A disk lookup sees changed file metadata, but the in-memory hit here has no such check. plugins-effectcraft/crates/ui-egui/src/panels/waveform.rs:34, plugins-effectcraft/crates/ui-egui/src/panels/waveform.rs:54, plugins-effectcraft/crates/ui-egui/src/panels/waveform.rs:77, plugins-effectcraft/crates/engine/src/cmd/edit.rs:337, plugins-effectcraft/crates/engine/src/cmd/edit.rs:688, plugins-effectcraft/crates/engine/src/cmd/project_items.rs:189, plugins-effectcraft/crates/engine/src/session/edit.rs:164 |
| Project-panel thumbnail textures, derived from item and render inputs. plugins-effectcraft/crates/ui-egui/src/panels/project.rs:132 | Comp key includes content and time. Footage key uses item and descriptor. Both include size and reload generation. Copy/cut/delete/undo change native items and thumbnail demand, with reuse on a matching cache entry rather than saved thumb bytes. plugins-effectcraft/crates/engine/src/session/render.rs:162, plugins-effectcraft/crates/ui-egui/src/panels/project.rs:188 |
| `Item.proxy: Option<Box<Proxy>>`, footage descriptor and enable flag. plugins-effectcraft/crates/project/src/item.rs:48 | Set, remove and switch proxy through project edits. No original-content comparison in this attachment. Layers using the same item share it through copy/split/cut and undo. Project-item duplicate builds a fresh item from kind, label and parent, so the enclosing proxy does not ride along. Source deletion drops dependent layers and the live descriptor. Undo restores the descriptor, subject to file availability. plugins-effectcraft/crates/engine/src/cmd/proxy.rs:56, plugins-effectcraft/crates/engine/src/cmd/proxy.rs:81, plugins-effectcraft/crates/engine/src/cmd/proxy.rs:95, plugins-effectcraft/crates/engine/src/cmd/project_items.rs:189, plugins-effectcraft/crates/engine/src/cmd/project_items.rs:273, plugins-effectcraft/crates/engine/src/session/edit.rs:164 |
| Camera Tracker tracks/solve JSON and keys on an effect `PropGroup`. Warp analysis/key also on its group. Native point tracking writes feature/attach/confidence keys in layer time. Roto Brush uses an optional disk store and a freeze payload. plugins-effectcraft/crates/effects/src/camera_tracker.rs:36, plugins-effectcraft/crates/engine/src/analysis/warp.rs:310, plugins-effectcraft/crates/engine/src/analysis/tracking.rs:291, plugins-effectcraft/crates/effects/src/roto.rs:259 | Layer/effect copy clones values and reissues IDs on paste; split clones the layer with new bounds. The edit checks camera/warp input keys and clears invalid output, and syncs roto's input and freeze keys. Those camera frame signatures can miss equal-descriptor byte changes. Native point keys and adopted camera keys remain authored. Delete removes live owner data; undo swaps the project, restoring earlier attached values. Roto reuse depends on the chain/freeze key and available cache. plugins-effectcraft/crates/engine/src/cmd/edit.rs:337, plugins-effectcraft/crates/engine/src/cmd/edit.rs:628, plugins-effectcraft/crates/engine/src/cmd/edit.rs:688, plugins-effectcraft/crates/engine/src/cmd/effect.rs:857, plugins-effectcraft/crates/engine/src/cmd/effect.rs:1122, plugins-effectcraft/crates/engine/src/session/edit.rs:66, plugins-effectcraft/crates/engine/src/session/edit.rs:164, plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:119, plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:274, plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:567, plugins-effectcraft/crates/engine/src/analysis/roto.rs:359 |
| Layer label, comment and markers are native authored fields. No source transcript or caption track found in the traced project model. plugins-effectcraft/crates/project/src/layer.rs:598, plugins-effectcraft/crates/project/src/item.rs:48 | Layer copy and split clone metadata, then assign fresh IDs. Cut copies then deletes; undo restores fields with the layer. Slipping changes layer start while layer-time markers follow the source. Text layers and markers offer authored values without transcript identity or freshness. plugins-effectcraft/crates/engine/src/cmd/edit.rs:337, plugins-effectcraft/crates/engine/src/cmd/edit.rs:577, plugins-effectcraft/crates/engine/src/cmd/edit.rs:688, plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:107, plugins-effectcraft/crates/engine/src/session/edit.rs:164 |

**PhotoCraft**

| Data and storage | Validity and lifetime under edits |
|---|---|
| Saved `SmartObject.cache: Option<Surface>` on the layer, in the bundle as surface tiles. Separate process stage cache uses actual bytes, placement/format and applicable profile, then filter prefix and mask. plugins-photocraft/crates/doc/src/lib.rs:624, plugins-photocraft/crates/format/src/convert.rs:179, plugins-photocraft/crates/format/src/convert.rs:585, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:587 | Link watcher checks stat and refresh installs rendered pixels on success. Failed refresh leaves the old cache. Whole-layer copy carries the cache and linked sources and paste assigns fresh layer IDs; ordinary duplication keeps shared contents identity and New Smart Object via Copy forks it. Pixel cut clears the pixels in the target edit. Layer delete drops the owner; undo restores the document snapshot and its surfaces. plugins-photocraft/crates/engine-core/src/link_watch.rs:203, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:703, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:429, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:769, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:1463, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:428, plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:528, plugins-photocraft/crates/engine-core/src/session/history.rs:22 |
| Layers thumbnails derived from surface and UI presentation; render proxy downsamples the working document and smart-object cache. plugins-photocraft/crates/ui-egui/src/panels/layers_tree.rs:1392, plugins-photocraft/crates/compose/src/proxy.rs:94 | Thumbnail revision includes the relevant surface generation and rendering inputs. Preview resampling follows the working layer snapshot. Object copy/cut/delete/undo changes rows or surfaces and demand; no independent copy of a thumbnail or persistent media proxy attachment follows those actions. plugins-photocraft/crates/ui-egui/src/panels/layers_tree.rs:1377, plugins-photocraft/crates/ui-egui/src/panels/layers_tree.rs:1392, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:429, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:1463, plugins-photocraft/crates/engine-core/src/session/history.rs:22 |
| Layer label, XMP, PSD blocks and `FillCache`; label and XMP are authored, with compatibility bytes carried through the manifest. plugins-photocraft/crates/doc/src/lib.rs:775, plugins-photocraft/crates/doc/src/lib.rs:812, plugins-photocraft/crates/format/src/convert.rs:230 | Saved fill pixels reused only for equal fill. Whole-layer copy includes XMP and PSD blocks and refreshes native IDs; PSD layer ID is cleared. Pixel-only copy/cut carries pixels, not layer metadata. Owner delete removes its metadata and undo restores the layer. plugins-photocraft/crates/compose/src/content.rs:57, plugins-photocraft/crates/doc/src/lib.rs:893, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:429, plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:528, plugins-photocraft/crates/engine-core/src/session/history.rs:22 |
| Still analysis precedent: Select Subject's working cache and adopted `Document.selection`. PC video uses saved frame stacks and an active frame surface. No source transcript, caption track, waveform or stabilizer lane found in these models. plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:128, plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1214, plugins-photocraft/crates/doc/src/video.rs:20 | Select Subject checks target and pixels; a linked refresh leaves an existing adopted selection in place. A video layer copy clones its stack, frame deletion edits it, layer deletion removes it and undo restores the snapshot. PC's tracks are projections with clips starting at the first frame, so the retained audio cut is traced in EC instead. plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1214, plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1366, plugins-photocraft/crates/doc/src/lib.rs:893, plugins-photocraft/crates/doc/src/video.rs:118, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:49, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:206, plugins-photocraft/crates/engine-core/src/session/history.rs:22 |

## Scenario traces

Both columns below use repaired designs. The table indexes by document-scoped Result ID, with a secondary source
or owner index. Attachment puts an ID-bearing head reference on the source, slot or document and uses immutable
members. A runtime owner/ID index and detached heads are required to make attachment comparable. Inline bodies in
mutable native owners are the cheaper attachment variant considered separately.

For the byte arithmetic, **P** is the encoded transcript body including its dictionary, **Q** a different
revision's encoded body, **M** the per-result manifest with its pin, support and member list, **A** a native
attachment locator, **T** a table owner locator, and **E** an explicit reader or provenance edge. Storage totals
are logical increments before compression, excluding existing media/native state and container overhead. Each
content-addressed member is written once per file or object store. The live save keeps live heads and revisions
needed by durable readers or persisted history. Process-only undo, redo, clipboard, jobs and queues pin members
while held. A save without durable history need not serialize undo-only bodies. Collection waits for the last root.
In all rows a second plugin can read a valid, bound published result with an offered schema and current scoped
grant. A private result, a revoked grant and a provenance-only mark convey no live read.

| Scenario and native route | Document table | Native attachment |
|---|---|---|
| Retain either half of a whole-source transcript. FC razor keeps the old ID on the left and advances the right source-in for forward playback; sequence projection uses midpoint selection and clips cue boundaries. EC Split Layer reissues the right ID and adjusts bounds, with layer/source timing maintained for the supported footage map. plugins-filmcraft/crates/edit/src/lib.rs:111, plugins-filmcraft/crates/edit/src/transcript.rs:78, plugins-effectcraft/crates/engine/src/cmd/edit.rs:688, plugins-effectcraft/crates/project/src/layer.rs:715 | Source owns Result R. Neither the split nor deleting one half changes R or its whole-source support. The surviving reader resolves R with its own map. Unsupported maps withhold the projection. The removed half stops rooting its edge when history/clipboard release it. The source keeps R. Bound peers read it. Arithmetic: P + M + T + E for one persisted reader. | Source attachment owns R on FC's media item or EC's footage item. The surviving reader uses the same source and resolves R, with identical projection, collection and peer-read rules. Arithmetic: P + M + A + E. A clip/effect attachment would need forked IDs or links across halves and can strand the kept right half. |
| Source-only transcript and three clips (count) from the same file, including a resolved subclip in FC; EC layers refer to the same footage item. plugins-filmcraft/crates/project/src/source.rs:74, plugins-filmcraft/crates/edit/src/transcript.rs:78, plugins-effectcraft/crates/ui-egui/src/panels/waveform.rs:34 | The source owns R even before any clip exists. Each clip may bind R and project independently. Removing all clips leaves R alive while the source owns it. Removing the source requires verified promotion or unbind for remaining readers. Arithmetic: P + M + T + 3E for three explicit readers, or no E for native discovery. Two transcriptions coexist under different IDs even with equal input digests. | Source owns its keyed attachment set. A single property indexed by media fingerprint would overwrite the other transcription. A set keyed by R gives the same reads and retention. Arithmetic: P + M + A + 3E, or no E for native discovery. Three separately imported source objects would need explicit binding or consolidation in either design; content equality alone gives no authority. |
| Producer uninstalled, then save, reopen and reinstall. Also test deleting the producing occurrence. FC removes an effect from the clip; EC removes the effect group. plugins-filmcraft/crates/engine/src/commands.rs:3916, plugins-effectcraft/crates/engine/src/cmd/effect.rs:857 | Registry removal leaves R, its source owner and immutable pin intact. Reopen can verify and authorize a peer read without running the producer. Explicit producer occurrence deletion also leaves source-owned R. For slot-owned R, promote to document with complete verified support in the same edit, or unbind and retain historical/adoption roots. Save keeps referenced payload and marks. Exact reinstall permits re-analysis with current grant. Newer build needs explicit rebind. Arithmetic: P + M + T + E for a retained head/read, zero body bytes after all roots release. | Source-owned R behaves identically with arithmetic P + M + A + E. Slot attachment survives uninstall only if its inert envelope serializes independent of installed code. Deleting that slot loses an inline-only head. A detached document attachment must carry the stable ID plus verified support or leave the peer Unbound. Collection, reinstall and read conditions match the table. |
| Undo authored inputs that produced Q, after a newer plugin build is installed. In FC use a transcript input edit plus caption adoption; in EC a producer input edit plus camera/key adoption or transcript consumer. Both restore whole project snapshots. plugins-filmcraft/crates/engine/src/lib.rs:1560, plugins-filmcraft/crates/engine/src/transcript.rs:1222, plugins-effectcraft/crates/engine/src/session/edit.rs:164 | Undo restores older inputs, occurrence pin, ownership edges and adopted values. Rejoin the compatible revision P by ID and support, or leave the result unavailable. Do not substitute the newer digest. If undo removes a newly created R binding, a peer in that restored snapshot has no live edge to it. Redo or a queued snapshot can still pin Q. After branch and last root release, collect Q. Arithmetic: P + M + T + E for one current head, plus Q and its revision manifest if a durable root needs it. | Restore the source/slot's attachment binding from history, join the same immutable revisions via a store outside the history swap, and apply the same read and collection rules. Arithmetic is the same with A in place of T. Inline-only history clobbers the live head at swap or requires patching snapshots, as FC's native stabilizer does. Installing a build changes available code, while explicit upgrade changes a saved occurrence pin. |

A source projection promises the old result viewed on a retained support subset. It does not promise an equivalent
fresh solve or transcription over that subset. FC's native constant-rate forward word mapping is the control.
Apply D32 §4 for authored cue adoption and explicit format losses. Verify supported EC source time maps
independently. A changed upstream stage or replaced bytes can invalidate a result even if the retained intervals
match. A missing exact sample identity prevents proving freshness. See R22, “Head trim” and “Relink”, and D34 §6
for linked PhotoCraft pixel qualification.

For comparison, FC's native stabilizer packs four binary32 components per motion step (count). For n frames,
the base64 body is 4 × ceil(16 × (n − 1) / 3) bytes (arithmetic), before JSON framing. A record carrier can
share unchanged body bytes across cut revisions but the reduced span may need a new exact stabilization result.
See plugins-filmcraft/crates/project/src/effect.rs:146 and plugins-filmcraft/crates/render/src/vfx/temporal.rs:420.

## Comparison and native change count

R22's “Survival through native entry points” describes nine event families (count). For the requested six loss
points (count), the table below groups the direct save, autosave, old writer, transfer, undo and deletion failures.
Duplicate and load remapping, and per-consumer hand-edit baselines, are covered explicitly as additional safeguards.

| Criterion or loss point | Repaired table | Repaired native attachment | Inline attachment alone |
|---|---|---|---|
| Closure on copy to another document | Owner seeds or explicit reader edges carry reachable record revisions, support, managed members and provenance. Authorize and map all IDs before insertion. Missing scope yields explicit Unbound. | Equivalent with recursion through the owner and detached heads, plus the same reader edge walk and remap. | Owner-only copies miss reader-only edges and may miss external pages; blind owner copy can leak unrelated private records. |
| Independent identity | Separate IDs may share bytes or identical input proofs; copied owners fork identity while reused owners retain it. | Equivalent if each carrier holds a set of independent IDs with a single authoritative head each. | A single type/input slot loses competing results; cloning an ID aliases the original. |
| Saved size and render lookups | Arithmetic P + M + T + E for the example. Count estimate: one record resolution per binding per captured request, then range/page access. Zero global table lookups per tile after binding; keep authority checks. | Arithmetic P + M + A + E. Same lookup count with a runtime ID index; source-local access can use the resolved owner directly. No per-tile owner search. Detached members avoid rewriting the body with owner edits. | Inline clones can accumulate an additional P per owner (arithmetic). FC checkpoint item rewrites can include unchanged P. A direct field read saves little if verified peer reads need an index anyway. |
| Save and reopen | Removed by native format encoding, manifest membership and verified join. | Removed for inline owner bytes by serialization; external members and detached heads still need the verified join. | Only inline owner-present bytes ride save. |
| Autosave and recovery | Removed by capturing and retaining the same closure in isolated checkpoint/recovery namespaces. | Same, with native owner snapshots seeding attachment reachability. | Only inline owner-present bytes ride the snapshot; namespace and GC loss remain. |
| Old open/save and already-open writer | Removed by format floors and atomic writer exclusion or a fenced new carrier. | Same. | Remains. Unknown optional fields can vanish. |
| Transfer and historical restore | Removed by closure walk, pruning, authorization and remap before commit. | Same with detached reader-only heads. | Remains for detached dependencies, collisions and private decoys. |
| Undo after install | Removed by immutable revision roots and authored binding restore. | Same with external revision store and owner/ID lookup. | Remains at native snapshot swap without history patching. |
| Producer deletion | Removed by source ownership or verified promote/unbind and rooted history. | Source/document attachments survive deleting the producer occurrence. Slot attachments require the detach rule. | Remains for slot-owned data with external readers. |
| Duplicate/load-ID and hand-edit safeguards | Allocate on copy, preserve reuse, remap all host-readable edges, and keep baselines by consuming occurrence and lane. | Same; clone does not implement identity mapping. | Native cloning and shared revision baselines misbind or overwrite. |

Cost unit is a native integration group, an estimate rather than a file count. Both designs need these groups
per editor (count: seven): carrier/version, recovery/retention, transfer/remap, history join, owner-delete handling,
input/support resolver, and consumer binding/adoption. The native adapter can share a walker within each editor.
With a table the carrier group adds a root index and joins existing owners. The equally capable attachment adds
native owner carriers for source and slot as separate integration groups alongside the detached/document path.
FC's existing source transcript map is a sidecar keyed by ItemId. Count it as a reusable table reader/storage
precedent for an ID-keyed carrier. Count a separate EC layer carrier
for a native layer-owned track in the attachment design and a separate PC layer carrier for a layer-owned depth
map. FC's clip-level attachment can reuse the slot/clip carrier group. Estimates omit SDK work and schema codecs
shared between designs, and count filesystem pathways inside their editor's integration group.

| Editor | Table estimate | Attachment estimate | Carrier and transfer paths driving the delta |
|---|---:|---:|---|
| EC | 7 | 10 | Root JSON/XML, autosave, layer/effect clipboard and project import, versus adding footage item, layer and effect-slot carriers. plugins-effectcraft/crates/engine/src/cmd/file.rs:107, plugins-effectcraft/crates/engine/src/settings/session_settings.rs:369, plugins-effectcraft/crates/engine/src/cmd/import_project.rs:72 |
| FC | 7 | 9 | Flat, folder cut, checkpoint and historical extraction, versus adding media-item and clip/effect-slot carriers. plugins-filmcraft/crates/engine/src/commands.rs:5797, plugins-filmcraft/crates/format/src/project_folder/editor.rs:689, plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:212, plugins-filmcraft/crates/format/src/project_folder/recovery.rs:205 |
| PC | 7 | 10 | ZIP/directory/recovery, source transfer and loader ID remap, versus adding smart contents, layer and smart-filter carriers. plugins-photocraft/crates/format/src/store.rs:1140, plugins-photocraft/crates/format/src/autosave.rs:223, plugins-photocraft/crates/format/src/convert.rs:438, plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:387 |

**Author surface.** For State, write an ordinary checked change to native/app-local or private placement State.
For a durable Result, declare owner, schema, support and observed input stages, then publish through the same
guarded change request. For a rebuildable result, use the same declaration with evictable storage. A reader
declares a typed Result binding and demand. The author must know lifetime, sharing, projection and validity
semantics. The host supplies record IDs, storage carrier, remapping, pins and permission checks. See D04 §1,
D38 §§2 and 8, D19 r2 §5 and D35 §7 with R35 “Core and profile version independence”.

## Exact replacement rules for D22

**Replace §0 and the storage decision in §5.**

> State is authored and belongs to the native owner or placement. Result data is computed from declared inputs
> and has an independently addressable, immutable revision. The guarded change request can publish a Result,
> a native change, or both atomically. A Result-only publication adds no authored undo step. Durable Result
> records use a single authoritative document table. A native owner may index its records by ID. Evictable
> bodies remain local. Authored State and native adopted values keep their ordinary history behavior.

**Replace §§4.1–4.3.**

> Allocate a monotone document-scoped Result ID independently of owner, producer, schema and input proof.
> A record holds its owner, exact producer entry pin, type/schema, bound contract, tier, install generation and
> current revision reference. An immutable revision carries verified support, coverage and canonical member
> identities and lengths. Record bytes may be shared by digest. IDs and permissions remain distinct.
> Owner is a stable native object or the document. A source record needs no producer placement. Keep the
> original source record when another occurrence reuses that source. Duplication of the owner allocates a new
> ID for each copied result. Verify a copied or remapped revision and update each incoming reference atomically.
> Removing a producer installation leaves records and their pins intact. Before deleting an owning object,
> account for live readers, native provenance and history. Explicitly re-own a result with verified support or
> unbind affected live readers. Keep provenance as historical and mark it when the result or projection changes.
> Serialize only the required closure through each normal and recovery carrier, with bounds and member validation.
> Apply D19 r2 §2's smallest applicable cap, including the head, typed analysis, record-body and package totals.
> Refuse any route that cannot carry required pages within those caps. Require a critical carrier version and
> isolate recovery rotation. Where an older open writer cannot participate in the commit guard, require a new
> destination or namespace before publishing. Verify the expected durable head before replacing a guarded carrier.
> Collect members after every live, historical, clipboard, recovery, queued or in-flight root releases them.

**Replace §§4.4–4.5.**

> Use one canonical input proof digest per independently validated unit. Commit to the framed host-verifiable
> observations behind that digest. Include exact entry and bound contract, model/settings and authored inputs
> observed, plus ordered, resolved sample identity, rendition, stage and any observed map, timing, weights and
> predecessor or reduction dependencies. A consumer projection has its own map and demand. Changing only that
> projection leaves verified source support intact. Declare whether a result is a projection of original support
> or an exact answer over the demanded span. Reuse the former only on covered verified samples. Recompute the
> latter when its support changes. A missing proof, unsupported projection or gap cannot qualify as fresh.
> Define support through the offered profile's key space and explicit directed relationships. A correction
> propagates along the declared dependency path to a declared restart boundary. Reject cycles and undeclared reads.
> Stage a complete candidate revision privately, reusing verified members. At each publication compare expected
> head, install generation, authoritative support and current authority, and check type, ranges and members.
> Publish the entire revision once. A later cancelled or conflicting draft leaves the last committed head visible.

**Replace §§4.6–4.8.**

> Readers resolve Result IDs through a declared, authorized binding. Private access requires the bound owner and
> authorized producer entry. Foreign access requires an offered published schema, explicit scope and current
> consent. Recheck grant and policy on cache hits and at use, including queued jobs. Producer absence alone does
> not invalidate verified bytes. Revocation denies affected uses. Reinstallation requires exact pin and current
> authorization for execution. An explicit rebind to a newer build changes the expected producer proof.
> Adopted native values are authored. Store revision, projection and world identity where applicable, and a
> per-consumer baseline for every complete lane written. A selective update preserves independently edited lanes.
> Undo restores authored bindings and adopted values, then rejoins compatible immutable retained revisions.
> Installed builds, revision store and allocator high-water marks are outside authored history swaps. An evicted
> revision visibly requires recomputation. A queued snapshot holds its own closure and rechecks current authority.
> Transfer walks both owners and reader/provenance edges, including support and retained revisions needed by the
> fragment. Include authorized required dependencies with remapped IDs, or make the unresolved live reader Unbound.
> A copy never resolves a bare old document ID in the destination.
> Fresh final output consuming Result data must satisfy D20 §5. Bind the exact resolved revision, demanded
> support, carrier members, projection and replayable observations into the proof. The digest commits to that
> evidence. Missing, stale, denied or computing inputs cannot qualify as fresh final output. A marked preview or
> an explicitly authorized and receipted bake is a separate route. Stale adopted content keeps its authored
> values and shows a provenance warning.

**Replace §6.3 and §10's durable-write gate.**

> The D22 input proof can feed D20's per-demand verifier. A digest by itself cannot replace proof replay,
> issuer verification or current authority. Expose a public schema only after field-exact native round trip and
> named failure controls. Transcript validation preserves signed ticks and timebase, original source label,
> punctuation, nullable speaker indices, the shared dictionary, confidence and words crossing chunk boundaries.
> Camera solve validation preserves focal, solved holes, optics, ground and timing as well as poses and points.
> Before durable use, independently review carrier, remap, legacy writer fencing and both schemas. A qualified
> tracker result must drive an authorized second entry after save/reopen with the producer absent, transfer and
> undo at each offered native carrier. Until then the work stays disposable.

## Proposed fixtures

Each fixture describes a rejecting control. No fixture was executed.

| Fixture | Expected result and cheapest wrong implementation rejected |
|---|---|
| Retained cut and support | Keep either half, including a boundary-spanning word. FC and EC compare actual projected words and ticks to an independent source-time oracle, with zero producer calls (count). Add same-descriptor replacement and FC nested relink with unchanged outer key; require stale on changed samples and keep a byte-identical move valid. Reject clip-owned data, blanket trim staleness and path-only stamps. |
| Source-only and independent IDs | Bind three clips/layers (count) to one source record, add another result with the same input proof, copy a reader to another document with colliding numeric IDs and an unrelated private sentinel. Verify distinct results, exact dictionary/ticks and one shared body for the first result (count); copy only authorized closure or Unbound. Reject overwrite-by-input, cloning payload per occurrence and blind root copy. |
| Producer removal and durable routes | Uninstall and delete producer occurrence. Save/recover through EC compact/XML and autosave, FC flat/folder/checkpoint/historical restore, PC ZIP/directory/recovery with a still result. Read from an authorized peer, deny a revoked peer on hit, reinstall exact digest and preserve an adopted hand edit. Corrupt a result-only member, try an old writer and assert the latest verified closure survives. Reject tables outside snapshots, plugin-dependent decoding, silent page loss and shared adoption baselines. |
| Undo, install and branch | Install a newer build, undo with an exact older pin, redo, branch and collect. Queue an earlier closure through the edits. Require compatible retained bytes or explicit unavailable status and unchanged queued bytes. Reject whole-project head rollback and treating installed latest as the bound producer. |
| Publication race and cancellation | Stage competing results on the same inputs and expected head. Publish one (count), cancel or reject the other, and check live, queued and saved views including gaps and overlaps. Reject compare-input-only and exposure of private drafts or partially published bodies. |
| Published camera schema and PC still control | Round-trip variable focal, a solved hole, ground and distortion; update only the untouched consumer lane. On PC refresh a linked object after changing same-shape pixels and then force failed decode. Refuse the live depth read on old-cache pixels while leaving the adopted mask. Reject pose-only schema, revision-wide adoption baseline and a saved surface treated as proof. |
