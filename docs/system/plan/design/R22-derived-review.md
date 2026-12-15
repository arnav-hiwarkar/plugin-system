# R22 · Skeptic review of derived records

> **Integrator note (Fable, 15 December 2026).** Task R22 (Sol 6.2 High, Archbox), written 07:20 UTC. Skeptic review
> of [D22](D22-derived-data.md): 5 citation mismatches of 40 locations; accept §0, revise §§1 to 3 and 5 to 9, block
> §§4 and 10. Checked on receipt: no private paths, line lengths, links. D22 revision 2 is queued; the storage part
> goes to Astra in A8. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in
> the [queue](QUEUE.md).

15 December 2026 · task R22 · EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb,
design 946c1c9, draft SHA-256 prefix f13b292683d4 · independent review, not a lead position; source reading only.

Pins and draft length/hash matched. Counts and calculations are arithmetic. Dates, pins, section names, versions,
source constants and line numbers are literal inputs. EC, FC and PC abbreviate the editors. Survival failures
describe the smallest insertion of D22's proposed table at each native boundary. No fixture was run.

## Citation audit

Arithmetic: 40 distinct locations, 43 mentions counting repeated locations, 5 mismatched locations across
4 claims. Nearby lines within the cited implementation count as corroboration. These are all the mismatches.

- plugins-filmcraft/crates/project/src/effect.rs:146 — Stored size. The packed motion is four binary32
  components per *step* (arithmetic 16 bytes). The span is steps plus the initial frame, and the saved field is base64
  plus metadata. Arithmetic for n frames is 4 × ceil(16 × (n − 1) / 3) encoded bytes before metadata. See
  plugins-filmcraft/crates/project/src/effect.rs:154 and plugins-filmcraft/crates/render/src/vfx/temporal.rs:420.
- plugins-filmcraft/crates/project/src/script.rs:474 — The comment supports stable item IDs. The inference
  about direct relink is wrong. The relink transaction clears the matching effect before it can use the key. See
  plugins-filmcraft/crates/engine/src/relink.rs:423 and plugins-filmcraft/crates/engine/src/relink.rs:474.
- plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:398 and
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:567 — Only explicit Create Camera rewrites an existing
  camera. Create Text/Null/etc. reuses it. The writer replaces specific tracks and settings (Position, Orientation,
  Zoom, rotations, auto-orient, focus value and point of interest), so unrelated keys can survive. Hand edits on
  rewritten lanes are lost. See those functions through their camera branches.
- plugins-effectcraft/crates/effects/src/roto.rs:3 — The file supports reuse on a matching key. “Never see
  stale mattes” overstates what the ordinary Roto Brush key proves. Its input key can match changed file bytes under the
  old descriptor. See plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:86 and
  plugins-effectcraft/crates/engine/src/analysis/roto.rs:359. The separate Object Matte path has extra checks.

The other 35 locations (arithmetic) support their local claims. The repeated locations are FC clip_key, EC
analysis_key and EC SegStore. Precision only: the snapshot write is at
plugins-filmcraft/crates/engine/src/stabilizer.rs:671 and export measurement at
plugins-filmcraft/crates/export/src/job.rs:592. Their cited adjacent lines describe or enter those operations.
The camera solve key also includes angle of view and distortion settings. The transcript cache also keys by
duration. See plugins-effectcraft/crates/effects/src/camera_tracker.rs:90 and
plugins-filmcraft/crates/engine/src/transcript_cache.rs:9.

## Relink and the identity the host must stamp

**FC stabiliser · wrong for direct relink and resolved subclips, true for an outer nested-sequence occurrence.**
The key hashes the media item, duration, in, constant speed, reverse and hold. Media relink resolves each
sequence clip through Media/Subclip, edits the same item, clears the Warp Stabilizer flag and analysis on
each affected occurrence, cancels their jobs, clears the render cache and installs the reopened source.
Timecode alignment can also change source-in. The renderer requires stored analysis and checks key, method,
detail, sample rate, step count and numerical bounds. Under a nest (including an angle rendered from a
nested sequence), resolve_media returns no media root for the outer occurrence. Stabilize accepts the
sequence's picture and samples it through base_layer. Replacing an inner file changes that picture and need
not touch any field in the outer clip key. With unchanged outer sampling and otherwise usable stored data,
the old path is accepted. Same-path file refresh is another route, updating media revision/source without
the relink sweep. A same-length direct relink fixture alone would pass with no content identity.
plugins-filmcraft/crates/render/src/vfx.rs:216, plugins-filmcraft/crates/engine/src/relink.rs:377,
plugins-filmcraft/crates/engine/src/relink.rs:427, plugins-filmcraft/crates/engine/src/relink.rs:474,
plugins-filmcraft/crates/engine/src/stabilizer.rs:206, plugins-filmcraft/crates/project/src/source.rs:74,
plugins-filmcraft/crates/project/src/source.rs:102, plugins-filmcraft/crates/engine/src/stabilizer.rs:264,
plugins-filmcraft/crates/render/src/vfx.rs:234, plugins-filmcraft/crates/render/src/lib.rs:761,
plugins-filmcraft/crates/render/src/vfx/temporal.rs:407, plugins-filmcraft/crates/render/src/vfx/temporal.rs:504,
plugins-filmcraft/crates/engine/src/media_watch.rs:423.

FC stamp: bind the ordered identities of the actual analysed samples, including resolved nested cut/angle
and selected original or proxy, exact presentation/bracket/weight, interpretation and sampled stage, along
with sequence sampling, span and analysis settings. Compare on install and read. Test direct and nested
relink, plus detected same-path overwrite, holding outer fields fixed. Control a byte-identical path move.

**EC camera tracker · clears on a changed source signature. An equal signature can keep stale data.**
Replace Footage probes and writes the same item, retargets layers, then Session::edit calls
camera_track::invalidate. A changed footage path or hashed descriptor changes tracksKey, clears track and
solve JSON and their keys, and queues analysis. Solve-only settings clear the solve. The signature contains
path, sequence names, format and interpretation metadata, timing, masks, effect prefix and precomp structure.
Equal descriptors can conceal new bytes. Reload can clear decoder/render caches without changing that key.
The adopted camera still has plain keys. The separate point tracker also stores featureCenter, confidence
and attachPoint as layer-time keys, outside this invalidator. These remain after replace as authored values.
plugins-effectcraft/crates/engine/src/cmd/file_more.rs:1117,
plugins-effectcraft/crates/engine/src/cmd/file_more.rs:1162,
plugins-effectcraft/crates/engine/src/session/edit.rs:65,
plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:119,
plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:160,
plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:101,
plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:274,
plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:287,
plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:304,
plugins-effectcraft/crates/engine/src/analysis/tracking.rs:291.

EC stamp: bind the admitted decoded sample set and upstream prefix, with nested media identities and the
relevant stage, grid and timing. Track identity adds detailed settings. Solve identity adds exact tracks
revision, shot, angle, method, deleted point identities and distortion setting. Adoption separately stamps
world placement and consumer time projection. Test distinct-path and same-path/same-descriptor replacements
with changed pixels, and verify both old keys remaining on the camera and its required provenance warning.
plugins-effectcraft/crates/effects/src/camera_tracker.rs:90,
plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:494.

**PC Select Subject · a pixel-changing refresh invalidates the cache; adopted selection persists.**
Link watching uses a changed stat to call refresh. Rendering rereads bytes into a placed-stage key with
geometry, format and applicable profile. Filters extend it with the sampled prefix and parameters.
refresh_layer_in replaces SmartObject.cache on success. Layer::surface returns that cache. Select Subject
samples it or the composite, compares target and same_pixels, and recomputes on the next call after pixel
change. Pixel-edit hooks also clear the cache. apply has already written Document.selection as an edit,
which the refresh leaves in place. Equal stat can skip refresh; failed refresh leaves the old surface.
plugins-photocraft/crates/engine-core/src/link_watch.rs:203,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:587,
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:703, plugins-photocraft/crates/doc/src/lib.rs:877,
plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:128,
plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1214,
plugins-photocraft/crates/engine-core/src/damage.rs:329, plugins-photocraft/crates/engine-core/src/install.rs:187.

PC stamp the Still sample against immutable source bytes, decode/profile, geometry, actual stage/mask,
model and settings. Test changed bytes at the same path/shape, manual refresh after equal stat, and failed
decode with old pixels present. A saved surface can serve display even when the derived result is stale.

## Survival through native entry points

Arithmetic 27 entries. Owner and edge edits participate in authored history; analysis revisions remain
available to retained snapshots and queued readers. Keep record IDs monotone across undo branches. Undo of
deletion needs the old ownership edge and record even when no current live consumer remains.

### EffectCraft

- **Save and reopen.** file_text omits a session-only table at Project serialization (JSON or XML). An inline
  index still needs pages staged and validated before save_to and bindings checked at from_json_repaired.
  plugins-effectcraft/crates/engine/src/cmd/file.rs:107, plugins-effectcraft/crates/project/src/item.rs:372.
- **Autosave and recovery.** autosave_write loses a separate table at raw to_json_compact. Old next_slot and
  plan_in replace by filename. Isolate slots and pin the page closure of the snapshot the sentinel recovers.
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:369,
  plugins-effectcraft/crates/engine/src/settings/session_settings.rs:474,
  plugins-effectcraft/crates/engine/src/settings/autosave.rs:144.
- **Old open and save.** Same-schema unknown root drops at typed from_json_repaired; save_to makes it durable.
  A raised schema or critical tag gates opening; already-open writers still need an expected-head guard.
  plugins-effectcraft/crates/project/src/item.rs:398, plugins-effectcraft/crates/engine/src/cmd/file.rs:113.
- **Duplicate owner.** effect::duplicate clones a group and allocates new native UIDs, leaving the logical
  record link copied and the table owner old. project_items::duplicate additionally remaps native comp links only. Copy
  the owned record identity once, share immutable pages, remap the internal readers.
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:932,
  plugins-effectcraft/crates/engine/src/cmd/project_items.rs:240.
- **Transfer.** Effect paste regenerates UIDs from a clipboard of groups. Import Project offsets native IDs,
  then imports only sub.items. The first omissions are clipboard capture or ID offset and item-only insertion. A
  retained numeric link can find the destination's unrelated record. Test both owner-plus-reader and reader-only.
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:1122,
  plugins-effectcraft/crates/engine/src/cmd/import_project.rs:72,
  plugins-effectcraft/crates/engine/src/cmd/import_project.rs:81.
- **Undo/redo across install.** Session::undo/redo replace the whole Project. The first swap restores the
  old table or head if the installer merely adds a Project field. Undo and redo must resolve against kept revisions and
  native owner bindings, without dropping the just-installed revision on the next new edit.
  plugins-effectcraft/crates/engine/src/session/edit.rs:164, plugins-effectcraft/crates/engine/src/session/edit.rs:185.
- **Load IDs.** from_json_repaired fixes the native high-water mark and repairs items, rather than doing a
  PC-style whole-tree rename. A separate stored record counter overlooked at repair first collides on the next
  allocation. Native UID remaps still apply on comp duplication/import. Test with a loaded RecordId above all native
  IDs. plugins-effectcraft/crates/project/src/item.rs:330, plugins-effectcraft/crates/project/src/item.rs:398.
- **Producer deleted.** effect::remove removes the group; a separate live reader or authored camera
  survives. The first orphan is retain on the effect children. Resolve reverse readers before that edit, including
  provenance-only camera adoption. Preserve revision and write baselines through undo/redo.
  plugins-effectcraft/crates/engine/src/cmd/effect.rs:857, plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:398.
- **Two consumers, one hand-edited.** add_key mutates the receiving camera property; any baseline shared by
  record ID first misclassifies the untouched camera at update. Hash the full owned lane, including times, interpolation
  and static value. Verify both updates independently after a Zoom key on one camera.
  plugins-effectcraft/crates/engine/src/cmd/prop.rs:669,
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:555.

### FilmCraft

- **Save and reopen.** write_project serializes typed flat Project; folder metadata explicitly destructures
  it. A session-only table disappears at encoding. The folder compiler forces a field decision at metadata, while page
  hashes need explicit manifest membership and retention roots. FolderSnapshot::open must rejoin them.
  plugins-filmcraft/crates/engine/src/commands.rs:5797, plugins-filmcraft/crates/engine/src/commands.rs:5975,
  plugins-filmcraft/crates/format/src/project_folder/editor.rs:689,
  plugins-filmcraft/crates/format/src/project_folder/mod.rs:139.
- **Autosave and recovery.** Worker snapshot encodes flat Project or calls CheckpointStore::write. The
  checkpoint append writes separate native items and metadata. A page held only by the table is lost at
  snapshot/checkpoint capture unless the carrier pins the object closure. Same-stem rotation removes entries by name,
  and scan_candidates deletes stale directories lacking the old snapshot filename.
  plugins-filmcraft/crates/engine/src/autosave.rs:706, plugins-filmcraft/crates/engine/src/autosave.rs:1253,
  plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:212,
  plugins-filmcraft/crates/format/src/autosave.rs:144.
- **Old open and save.** With old schema, typed flat decode drops an unknown Project field and write_project
  commits the loss. The new floor should gate flat decode and new folder manifests. An already-open old flat writer can
  replace the primary directly, even via “save current project” autosave.
  plugins-filmcraft/crates/format/src/lib.rs:101, plugins-filmcraft/crates/format/src/project_folder/mod.rs:122,
  plugins-filmcraft/crates/engine/src/commands.rs:5820, plugins-filmcraft/crates/engine/src/autosave.rs:1351.
- **Duplicate owner.** Project::duplicate_item clones native data and reassigns contained IDs, leaving a
  separate index behind and copied links pointing to original owners. A reused media source should retain the shared
  source record; a duplicated placement needs a fresh identity. Neither rule follows from clone.
  plugins-filmcraft/crates/project/src/lib.rs:269.
- **Transfer.** Selection export's closure ignores record edges and project_subset clones all root metadata.
  That first misses required producer items, and can leak unrelated private table entries at prune. Historical extract
  follows native source edges and prunes only known sidecars. Restore copy then brings in only the known item and
  sidecars, dropping historical records or binding copied IDs to live records. Raw rescue can leak the entire old table.
  Test all routes with record-only dependencies and a private sentinel elsewhere.
  plugins-filmcraft/crates/engine/src/project_tools.rs:805, plugins-filmcraft/crates/engine/src/project_tools.rs:830,
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:110,
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:205,
  plugins-filmcraft/crates/engine/src/folder_recovery.rs:30.
- **Undo/redo across install.** restore_history_step swaps the whole Project. The first swap loses a newly
  installed root field. Native store_analysis explicitly patches compatible snapshots. Dynamic trim has another pre-edit
  restore; transcript poll already waits for it. Keep the record store through both swaps.
  plugins-filmcraft/crates/engine/src/lib.rs:1560, plugins-filmcraft/crates/engine/src/stabilizer.rs:671,
  plugins-filmcraft/crates/engine/src/transcript.rs:1222.
- **Load IDs.** Restore-as-copy is the native renumbering case, rather than a PC-style normal open.
  recovered_item only remaps native item/contained IDs. After its allocation, stale logical or native owner/port IDs can
  resolve to the live sequence. Compare all binding edges, including a retained revision.
  plugins-filmcraft/crates/format/src/project_folder/recovery.rs:317,
  plugins-filmcraft/crates/project/src/sequence.rs:300.
- **Producer deleted.** effects.remove removes a stabiliser or other producer from the clip. A surviving
  reader still targets the old record; an index-based owner could instead name the next effect. Source delete requires a
  corresponding source owner transaction. Test both with undo and an adopted caption track.
  plugins-filmcraft/crates/engine/src/commands.rs:3916, plugins-filmcraft/crates/engine/src/commands.rs:4295.
- **Two consumers, one hand-edited.** captions.setText changes one native caption. The first subsequent
  projection/adoption that uses the record revision as sole baseline loses that edit or falsely marks the other track.
  Track anchor, language/format, per-cue identity, text, styling and timing separately.
  plugins-filmcraft/crates/engine/src/captions.rs:745, plugins-filmcraft/crates/edit/src/transcript.rs:439.

### PhotoCraft

- **Save and reopen.** save_zip/save_dir share prepare_inner → doc_m → object collection; adding only a
  Document field first loses it at doc_m or loses its pages at collection. load_manifest → Loader::document must
  reconstruct the content and remap the host edges before publication.
  plugins-photocraft/crates/format/src/store.rs:1140, plugins-photocraft/crates/format/src/convert.rs:261,
  plugins-photocraft/crates/format/src/store.rs:460.
- **Autosave and recovery.** worker save_recovery_dir on the captured Arc<Document> goes through the same
  conversion, with an additional snapshot-capture join. recover reuses the bundle reader. An old orphan sweep may delete
  an unreadable newer sidecarless bundle after its age threshold. Fence the namespace.
  plugins-photocraft/crates/format/src/autosave.rs:223, plugins-photocraft/crates/format/src/autosave.rs:435,
  plugins-photocraft/crates/format/src/autosave.rs:580.
- **Old open and save.** Same-version unknown data first drops at typed read_manifest_bytes; the manifest
  floor should refuse open. An already-open old directory writer can publish the old object set and remove newer pages
  at object GC. Test competing writers on ZIP and directory routes. plugins-photocraft/crates/format/src/store.rs:319,
  plugins-photocraft/crates/format/src/store.rs:1416.
- **Duplicate owner.** Layer::duplicate clones smart filters and refreshes layer IDs recursively.
  A cloned filter's logical placement and record IDs would still alias the original. New Smart Object via Copy also
  takes this path. Allocate new placement and record IDs while preserving intended shared contents.
  plugins-photocraft/crates/doc/src/lib.rs:893, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:428.
- **Transfer.** copy_to_document creates a scratch Document, copies layers and linked sources. The first
  loss is scratch construction plus owner-only copy; a stale copied index can match destination RecordId.
  Selected-pixels-only is a raster copy and should drop live links deliberately. The new-document duplicate is a
  separate caller. plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:387,
  plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:429,
  plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:617.
- **Undo/redo across install.** undo_step replaces DocState.doc with an older Arc, and redo_step restores
  another. A newly installed root field disappears at the swap. Retain the external record root across both, including
  adoption baselines and any named snapshot depending on it.
  plugins-photocraft/crates/engine-core/src/session/history.rs:22,
  plugins-photocraft/crates/engine-core/src/session/history.rs:90.
- **Load IDs.** Loader::document can decline ID preservation. Loader::id and contents_id then map layers
  and shared contents and mint a new document ID. An unremapped source owner, stamp port, native target or provenance
  path can land on the wrong layer with the same old integer. Remap host edges together; opaque IDs require preserved
  scope or refusal. Separate persisted allocator for record/placement IDs.
  plugins-photocraft/crates/format/src/convert.rs:438, plugins-photocraft/crates/format/src/convert.rs:670,
  plugins-photocraft/crates/format/src/convert.rs:743, plugins-photocraft/crates/format/src/convert.rs:820.
- **Producer deleted.** delete_filter removes a vector element before a record join. Owner by index can
  switch to the next filter; owner by stable ID becomes an orphan. Test re-own/Unbound with another filter as consumer,
  then undo. plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:287.
- **Two consumers, one hand-edited.** Two hypothetical adoptions into masks use the native LayerMask lane.
  The first selective update after changing one mask must preserve that whole changed lane and update its peer. A common
  stamp or a digest of only mask pixels misses a hand change of mask metadata.
  plugins-photocraft/crates/engine-core/src/cmd/smartselect_cmds.rs:1366.

## Native precedent and scope of the trim rule

- **FC transcripts.** Stored per source item and authored in history by apply_transcripts; partial runs splice
  by word midpoint with clamping and speaker remap. Trim/slip reproject through source-in and midpoint clipping.
  Positive constant speed remaps; reverse, hold and nonpositive speeds are skipped. Projection ignores ramp keys. Relink
  leaves the committed transcript at the same media ID; shift_media_time rebases native placements and Script marks,
  with no transcript rebase. In-flight Basis checks and the reusable cache protect different boundaries. D22 chooses
  explicit content staleness and an outside-history computed revision. It needs a separate authored transcript
  correction lane (manual words, speaker names, imported transcript).
  plugins-filmcraft/crates/engine/src/transcript.rs:1080, plugins-filmcraft/crates/engine/src/transcript.rs:1199,
  plugins-filmcraft/crates/edit/src/transcript.rs:68, plugins-filmcraft/crates/project/src/lib.rs:455.
- **FC stabiliser.** Press and completed analysis can share a step. Later installation changes the current
  project without a new history entry and patches compatible undo and redo snapshots. Trim, slip and changed constant
  speed invalidate via clip_key; ramps need independent mapping validation. Relink behavior is above. Whole-span framing
  reads the worst correction over the retained path. D22 explicitly chooses retained revisions plus WholeSpan/Stale, for
  a result including the span-wide crop. plugins-filmcraft/crates/engine/src/stabilizer.rs:643,
  plugins-filmcraft/crates/engine/src/stabilizer.rs:671, plugins-filmcraft/crates/render/src/vfx.rs:216,
  plugins-filmcraft/crates/render/src/vfx/temporal.rs:664.
- **EC roto.** Strokes, span and base are authored. RotoData::chain_keys hashes from the base in both
  directions, chaining strokes through later frames on the same branch. SegStore is optional disk backing. Freeze writes
  an authored undo step, with a whole frozen key checked as a unit. Trim, slip, stretch/remap and descriptor-changing
  relink change the global Input Key, so sync clears freeze/tracking and the old cache misses. With that seed held
  constant, a correction on one branch only changes that branch downstream. Native chain keys keep the predecessor at
  correction strokes. D22's nearest-anchor restart rule and ranged Freeze differ. It never explains the changed anchor
  semantics. Final matte refinement can also sample neighboring segments, so the cache unit in NF-2 needs an explicit
  stage. plugins-effectcraft/crates/track/src/roto.rs:201, plugins-effectcraft/crates/effects/src/roto.rs:946,
  plugins-effectcraft/crates/effects/src/roto.rs:1214, plugins-effectcraft/crates/engine/src/analysis/roto.rs:359,
  plugins-effectcraft/crates/engine/src/analysis/roto.rs:959.
- **EC solved camera.** Source trim, slip, stretch or remap invalidates native tracker analysis by changing
  the input signature; relink as above. The separate camera's keys stay in its own layer clock in each case. Camera
  placement has no revision/time-map mark. D22 explicitly chooses a stale provenance badge and selective update.
  Unmarked static text is justified only for pure time projection with unchanged world fit. A new ground solve or target
  geometry can make it outdated too. plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:223,
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:567,
  plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:398.

## Schema comparison

**craft.camera_solve@1.** D22 names the contract and estimates a per-frame payload. It supplies no field
definitions, so no round trip or actual field invention can be verified. Every field below is unaccounted
for in the wire proposal; a pose-only reading would demonstrably omit the non-pose groups.

- CameraSolve has version, size, start, frame_duration, shot, method_used and average_error.
  Frame data is rot (world-to-camera axis-angle), center, focal in layer pixels and solved. Points are id, pos, error,
  first and last (inclusive). Ground is optional origin, normal and x_axis. Distortion is optional k1, k2 and radius.
  Target is a separate derived center, normal and size. plugins-effectcraft/crates/track/src/camtrack.rs:113,
  plugins-effectcraft/crates/track/src/camtrack.rs:256, plugins-effectcraft/crates/track/src/camtrack.rs:284,
  plugins-effectcraft/crates/track/src/camtrack.rs:298, plugins-effectcraft/crates/track/src/camtrack.rs:309,
  plugins-effectcraft/crates/track/src/camtrack.rs:320.
- Paired CameraTracks has version, size, start, frame_duration, frames, factor, detailed and tracks
  (id, start, pts). SolveSettings has shot, hfov, method, deleted, lens_distortion. Effect state also has tracksKey,
  solveKey and the created-camera link. Those are separate dependencies or adoption state and must be mapped there for
  full tracker portability. Placed adds world similarity, scale, exact comp times and comp_size. D22's source clock and
  rational keys are proposed adapter metadata, not native solve fields. Its TrackSample confidence has no
  per-observation counterpart in CameraTracks. Define units, holes, representable time mapping and independent
  ground/optics extensions before claiming losslessness. plugins-effectcraft/crates/track/src/camtrack.rs:63,
  plugins-effectcraft/crates/track/src/camtrack.rs:84, plugins-effectcraft/crates/track/src/camtrack.rs:242,
  plugins-effectcraft/crates/effects/src/camera_tracker.rs:36,
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:452.

**craft.transcript@1.** “FC's Transcript shape” covers language, source, speakers[].name and
words[].{text, start, end, speaker, confidence}. Keep exact signed native Tick bounds and their timebase,
exclusive end, nullable speaker index, punctuation and default confidence. No payload field is shown lost or
invented under literal adoption of that shape. Source item ID lives in the map key and should map to the
record owner, while the generator/import/manual source string must survive independently of producer hash.
SeqWord's times, clip/item/index/track and resolved speaker name are projected fields. D22 invents the
envelope and chunking contract, which still needs word boundary and shared speaker dictionary rules.
Splice/normalize mutates data, so decoding or chunking through it can lose exact fields and speaker indices.
Tests: preserve an edited/imported transcript with a custom speaker label, absent speaker, non-default
confidence, punctuation and a word crossing a chunk edge; preserve exact bounds and source label.
plugins-filmcraft/crates/project/src/transcript.rs:17, plugins-filmcraft/crates/project/src/transcript.rs:66,
plugins-filmcraft/crates/project/src/transcript.rs:79, plugins-filmcraft/crates/project/src/transcript.rs:121,
plugins-filmcraft/crates/project/src/transcript.rs:186, plugins-filmcraft/crates/edit/src/transcript.rs:31.

## Head trim by 12 frames (arithmetic fixture input)

Measure exactness against the declared result. A view of an old analysis and a fresh solve over the shorter
span can both be useful and give different numbers. Separate analysis support from presentation demand.

- **Point tracks.** Exact lookup/remap of retained source observations with the same seed and sample identity.
  Regeneration from retained images may need an earlier template or state. A new seed at the cut is stale.
- **Planar track.** Exact lookup/composition of saved homographies in the retained reference plane; exact
  rebase via inverse of a retained nonsingular reference transform. A changed plane fit or absent anchor needs
  recomputation. Track coordinates alone do not certify a new fit.
- **Camera solve.** Exact lookup of retained poses in the old solve's gauge, if actual samples and stage match.
  A smaller-span bundle adjustment can change geometry, lens and gauge, hence stale for a claim of a new fit. Preserve
  whole fit identity even for a slice; D22's NF-1 asserts the lookup contract only.
- **Whole-span-crop stabiliser.** The old exact result is stale for the shorter span. Recompute crop from the
  subset of corrections if they are fixed. Full-span smoothing/trajectory policy can require recomputing those
  corrections too. Crop-only and complete stabilisation need distinct validity.
- **Transcript.** Exact projection of the retained source words with midpoint and boundary clipping.
  Transcribing the shorter excerpt can change context, labels and word segmentation. Declare source projection.
- **Loudness measurement.** Old integrated loudness is stale. Exactly recomputable from surviving suitably
  aligned block energies with correct filter state and both gates reapplied, or from audio with defined reset/ pre-roll.
  One aggregate or ordinary scalar series is insufficient. No cross-cut reuse for mixed output without a complete
  stage-dependent closure. plugins-filmcraft/crates/export/src/audio_out.rs:125.
- **Optical-flow cache.** Exact reuse for retained ordered pairs with identical sample IDs and solver options.
  Newly adjacent pairs or changed sampling need local recomputation. Boundary pairs can be absent. A flow demand need
  not advance through a causal prefix.
- **Roto chain.** Exact retained segment reuse if the original base and predecessor support remain available,
  including hidden preroll as needed. Removing required support or changing a base makes the affected branch stale.
  Recomputing from a new anchor requires an explicitly defined restart. Final refinement can widen the affected set.

**Expressiveness failure.** A span stabiliser with a reusable motion-step lane and an exact crop reduced over
the current support needs range-local transforms plus a whole-span reduction, with an explicit subset
reduction rule. No single Dependence/ShrinkRule expresses this. WholeSpan/KeepSuperset falsely blesses the crop,
WholeSpan/Stale discards usable motion, Pointwise misses the global dependency. Split into typed records
with a host-verifiable reduction edge. Specify range- and stage-aware binding and reject dependency cycles. A
bidirectional pair cache also needs ordered pair identities;
reach alone over-invalidates. The example tracker carries state through its loop and resets to p.start at
every invalid island despite Pointwise. Test occlusion after an unchanged prefix and compare incremental
against uninterrupted tracking, including producer read counts and cross-island boundaries.

## Cheapest wrong consumer implementations that pass the stated fixtures

- **W1 native position/corner pin and third-layer reader.** Implement only NF-1's camera fixture.
  Destructive point-key copy and a demo-only follower pass. Test a planar peer and a hand-edited lane on reopen.
- **W2 camera, static text/null and emitter.** Hard-wire the emitter to source index and spare just Zoom.
  NF-1 never changes the world fit. Add a new ground fit, another hand-edited lane and distinct reader maps.
- **W3 roto and downstream matte reader.** Hard-code the suffix and count copied mattes. NF-2 checks flags
  and counts. Check pixel sentinels on both sides of the base, a restart anchor and a downstream matte consumer.
- **W4 stabiliser.** Mark all trims stale. NF-1 never verifies a fresh shorter crop or pure timeline move.
  Remove the worst-crop frame and compare recomputed pixels; move in a control and require a hit.
- **W5 retime effect, peer and export.** Key flow by frame ordinal and blend at export. No flow fixture.
  Use different plates with the same ordinal and demand pair-cache hits on unchanged inputs after retime.
- **W6 emitters, preview and export.** Share only a frontier and resume separate solvers after it clears.
  NF-4 checks status before settling. Verify mutual interaction after recompute, plus queued export of the old cut.
- **W7 text panel, search, edits, captions, sidecar, kinetic type and burned export.** Feed NF-3's expected words
  to the sidecar and use stale data for the other readers. Exercise each reader after ripple and manual cue edit.
- **W8 normalisation, preflight and markers.** Report pass with unrelated loudness. No fixture checks changed
  source or mix. Test measured pass/fail, an audio-only mix edit and stale scene cuts, with receipt and marker checks.
- **Permissions and PC.** Authorize in plan and cancel the demo export. Ordinary cache hits can still use
  another entry's data. Test distinct grant generations on cached and queued reads. Run the blocked Still fixture
  through two smart filters, ID remap and linked refresh.

## The inline alternative in the same nine events

A single emitter is a poor lifetime owner for shared data. A host-owned source attachment models a transcript;
a document attachment models a solver. Either can use an immutable external head and derive staleness. That
gives record publication semantics even with inline payload bytes. The lifetime objection is sound; it does
not decide where to store the bytes. Per-event comparison follows.

- **Save/reopen.** EC groups, FC effects and PC smart filters carry inline bytes once serialized. Source
  attachments still need native carriers. Every format still needs page ownership and GC.
- **Autosave/recovery.** Inline data rides native snapshots. FC journal can rewrite the containing item;
  EC and PC still need page closure and isolated namespaces. Measure small edits with a large inline record.
- **Old writer.** All three typed decoders can erase optional fields. Fence carrier version and recovery paths.
- **Duplicate.** EC/FC remap native IDs; PC clones filter identity. All need fresh logical IDs for owned data
  and preserved sharing for reused source attachments. Inline copies bytes and risks duplicate owners.
- **Transfer.** EC/PC owners and FC historical items bring inline data. Reader-only edges and managed pages
  still need closure, authorization and remap on each route or an explicit Unbound state.
- **Undo/redo.** Inline installs join snapshot history or require FC-style patching. An external head avoids
  rollback in all three and must retain revisions for the same readers.
- **Load remapping.** EC/FC transfer and PC load still need a host-visible map; opaque inline edges risk misbinding.
- **Producer delete.** Erases its only placement owner in EC/FC/PC. Source/document attachments can survive
  the placement. Retention and re-own still need a transaction that accounts for readers.
- **Two hand-edit baselines.** Each editor needs a baseline per consuming object and property in either layout.

## Verdicts and smallest deciding tests

- **§0 Decision — accept the result model.** “Third result kind, not third request kind.” A single sealed
  Job stages a record and an adoption, then cancel immediately before publication. Prior state and undo survive
  together. Record-only Job adds no undo step. Use D04's guarded change request for either output.
- **§1 Precedents — revise.** Direct versus nested FC relink with unchanged outer clip key; compare camera
  and rotor after same-descriptor EC replace. Separate key identity from media identity and undo behavior.
- **§2 Workflows — revise.** Use the same source frame twice with different animated prefixes and check
  that source-keyed consumers cannot alias. Add a hand transcript correction across a subsequent splice.
- **§3 Failure taxonomy — revise.** Attach an immutable result with a foreign edge; cancel a replacement.
- **§4 Proposed design — blocked at the carrier and public schema freeze.** Smallest gates per subsection:
  **4.1** decode a variable-focal camera with a solved-frame hole and distortion; compare every native field. **4.2**
  delete a producer with a provenance-only reader, undo, branch, and assert no ID reuse. **4.3** autosave and reopen a
  single record-only page through old-build rotation and GC. **4.4** compare stamps for same source and different frame
  routes, then trim while the decoded samples are identical. Raw range/time-map in every chunk hash would falsely stale
  valid lookups. **4.5** finish one checkpoint, cancel the next, and race two drafts based on the same input stamp.
  Specify visible last committed head, compare install generation as well as input stamp, and test overlap and holes.
  The current text also says both “committed chunks stay” and “previous revision stays current.” **4.6** use two entries
  with different grants from the same digest; deny the unbound entry on cache hit. **4.7** update two adopted cameras
  after a hand edit in one; track independent time versus world dependency. **4.8** restore a historical FC cut into a
  live cut with a colliding ID, then queue export and change the live head. Pin the old closure and recheck authority.
  An accepted stale preview cannot qualify as valid final data under D04/D19/D20. A deliberate substitution needs its
  own authorized, receipted output semantics.
- **§5 Alternative — revise.** Compare inline source attachment and central table with the same ownership,
  page and undo semantics. Use a source-only transcript, a removed emitter and a checkpoint rewrite.
- **§6 Consequences — revise.** Run resolve/admit/publish against an immutable queued table while a live
  install races it. Bind the effective record proof closure, not just one fingerprint, for D20. D19's current
  typed-value cap and D22's smaller head need a large/chunked transcript conversion test. Rerun the example tracker's
  second invalid island to expose its reseeding and undeclared predecessor read.
- **§7 Fixtures — revise.** Compare payload or pixels against an independent oracle for each claimed Valid
  range and assert zero producer calls. Add the escape cases above, including corruption and old-reader paths.
- **§8 Partial/blocked — revise.** Split unsupported ramp projection from source record validity, test one
  new aliasing sample, and distinguish missing identity from changed identity on VFR reopen. DR-03's quota gate is a
  size calculation, while clean cache eviction needs an independent cold export test.
- **§9 Refusals — revise.** Scrub a cold optical-flow cache with one pair available and compare the
  independent pair result. Refuse an unproven causal simulation suffix separately.
- **§10 Exit — blocked.** L-027 requires a tracker result to drive a second entry after save/reopen. Prove that
  with producer absent, then undo, transfer and validate the same record-only edge in each editor. Freeze only after a
  native carrier, old-reader behavior, ownership remapping and both public schemas are specified.

Used pinned D04, D13a, D16, D19, D20 and L-027. External Sources were outside scope.
