# D43 · Generated media

> **Integrator note (Fable, 15 December 2026).** Task G2X, returned by 08:16 UTC. Where plugin-made clips and stills
> live: staged by the host, adopted in one undoable edit, reusing each editor's own media type. Reviewed in
> [R43](R43-generated-media-review.md): sections 3 and 5 blocked; undo, cancel and crash can leave orphans or an
> offline document; 0 crosswalk rows fully routed by it. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task G2X · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`
· design inputs pinned at `ed2af48` where committed.
Sol Medium draft, not reviewed; source reading and arithmetic only.

## 1. What the desktop editors own today

L-019 is a gap in plugin delivery. Native commands below establish where to attach the proposed Job result.
They establish zero plugin capability. S01-source-traces.md §1 supplied the first trace. The tables distinguish
export destinations, durable document references and disposable previews. The word “move” includes reopening
on a machine where the original path is unavailable.

### EffectCraft

| Native operation | Where the bytes live and what names them | Saved owner, transfer and recovery |
|---|---|---|
| Queue render and Pre-render | Absolute chosen output, or template expanded against export preference, project parent, then the unsaved export fallback. Pre-render defaults to `[compName]_prerender.[fileExtension]` and finds a free default name. Segmented renders can produce numbered movie files or sequence folders. | A delivery render can leave only an output file. Post-render can import ordinary footage or import and replace uses of the comp with the new footage item ID. plugins-effectcraft/crates/engine/src/render_queue.rs:557, plugins-effectcraft/crates/engine/src/render_queue.rs:598, plugins-effectcraft/crates/engine/src/render_queue.rs:945, plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:984 |
| Content-Aware Fill | Chosen folder, or `Fill/<sanitized-layer>_Fill_<n>/fill_<00000>.png` by the saved project. Untitled native defaults to a temp `effectcraft-fill` root. The writer emits 8-bit PNG and the job cleans partial frames on failure. | Success puts the ordered paths, rate and duration on an ordinary footage item in the Fill bin, then inserts a layer referencing its ID. Save As does not promote files out of temp. plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:133, plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:139, plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:341, plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:521, plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:647 |
| Proxy, disk preview and stills | Create Proxy queues reduced movie/still output with Set Proxy. The disk frame cache uses the configured or platform cache folder. Save Current Preview writes a movie to the chosen path. Save Frame writes PNG to the supplied path. | A proxy is a separate footage descriptor on its existing item. Cache entries use render content keys. The two explicit saves write delivery files. Copy Frame to Clipboard sends a bitmap to the OS. No native bitmap-paste media writer was found in the checked engine and UI dispatch. plugins-effectcraft/crates/engine/src/cmd/proxy.rs:56, plugins-effectcraft/crates/engine/src/cmd/proxy.rs:146, plugins-effectcraft/crates/engine/src/settings/session_settings.rs:204, plugins-effectcraft/crates/engine/src/session/render.rs:157, plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009, plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273, plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:5 |
| Solids, titles, freezes and recording | Solid and text are project items/layers. Freeze Frame edits time mapping. Roto Freeze saves a matte payload on the effect. No native recording writer was found by S01's capture-symbol search. | The native document carries the values, with the usual font dependency for text. Freeze Frame still needs its source footage. The Roto Freeze payload belongs to its effect. plugins-effectcraft/crates/engine/src/cmd/layer/create.rs:115, plugins-effectcraft/crates/engine/src/cmd/layer_time.rs:185, plugins-effectcraft/crates/engine/src/analysis/roto.rs:959 |
| Save As, Collect, move, relink | Save As serializes the project in JSON or XML, keeping current footage strings. Open resolves document-relative paths against the file and leaves absolute paths tied to their locations. Collect copies primary files and listed frames into `(Footage)`, suffixing collisions with a numbered prefix. | Collect writes destination strings as built, so with an absolute destination the collected document still stores absolute references. A post-Collect move can require relink. The loop omits proxy-only references and reports copy errors alongside the saved copy. Relink updates the existing ID and remaps its frames, and can locate other missing items moved together. Replace Footage can re-probe a substitute. Removing a project item drops uses and leaves files. plugins-effectcraft/crates/engine/src/cmd/file.rs:104, plugins-effectcraft/crates/engine/src/footage/doc_path.rs:146, plugins-effectcraft/crates/engine/src/cmd/file_more.rs:429, plugins-effectcraft/crates/engine/src/cmd/file_more.rs:499, plugins-effectcraft/crates/engine/src/cmd/relink_moved.rs:200, plugins-effectcraft/crates/engine/src/cmd/file_more.rs:1117, plugins-effectcraft/crates/engine/src/cmd/project_items.rs:189 |

### FilmCraft

| Native operation | Where the bytes live and what names them | Saved owner, transfer and recovery |
|---|---|---|
| Movie export and Export Frame | Chosen filename or sanitized sequence name plus codec extension in the default export directory. Saved default is the project parent. Frame export uses chosen path or `<name>.StillNNN.<ext>` under the default directory. | Export writes delivery files. An explicit Export Frame option adds a still to the project. plugins-filmcraft/crates/engine/src/export_tools.rs:433, plugins-filmcraft/crates/engine/src/export_tools.rs:489, plugins-filmcraft/crates/engine/src/keyboard.rs:624 |
| Pre-rendered playback and proxies | Native previews use `FilmCraft Previews/<project stem>/`, or untitled cache/temp. Video is `<hash>.mov` or `<hash>-<off>-<len>.mov`, audio `<hash>.wav`. Preview writes stage before rename. Proxies reserve `<stem>_Proxy[<collision suffix>].<ext>` in chosen/trusted captured storage or the source's `Proxies` subfolder. | Preview segments resolve by render key and Save can move their cache. Proxy attach updates the existing item with a separate proxy ref and the original's file record. No separate Render and Replace writer located in the checked engine. plugins-filmcraft/crates/engine/src/previews.rs:1, plugins-filmcraft/crates/engine/src/previews.rs:94, plugins-filmcraft/crates/engine/src/previews.rs:610, plugins-filmcraft/crates/engine/src/lib.rs:1058, plugins-filmcraft/crates/engine/src/proxies.rs:690, plugins-filmcraft/crates/engine/src/proxies.rs:725 |
| Voice-over, narration, pasted image | Explicit directory if allowed by the command, then trusted Captured scratch, then project parent, then a named app data/private temp folder. Names are numbered `<base> <n>.wav` and `Pasted Image <n>.png`, avoiding collisions. | Voice-over stop writes and imports/places in one undo step. Narration reuses the storage helpers. Pasted PNG goes through the explicit import path, with placement optional. The project owns a bin item and ordinary clips referring to it. plugins-filmcraft/crates/engine/src/voiceover.rs:407, plugins-filmcraft/crates/engine/src/voiceover.rs:426, plugins-filmcraft/crates/engine/src/voiceover.rs:507, plugins-filmcraft/crates/engine/src/narration.rs:203, plugins-filmcraft/crates/engine/src/paste_media.rs:19, plugins-filmcraft/crates/engine/src/paste_media.rs:68 |
| Generators, graphics, freeze | Bars and tone, black and color matte live as generator parameters. Titles live in graphic clips. Frame Hold changes clip timing or splits the clip and retains access to its source. | Saved in document as generator refs, graphic layers or clip timing. No generated byte file to transfer for those operations. plugins-filmcraft/crates/engine/src/commands.rs:1334, plugins-filmcraft/crates/engine/src/commands.rs:1967, plugins-filmcraft/crates/engine/src/graphics.rs:1027, plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:90 |
| Save As, collect, consolidate, move, relink | Standard Save As rewrites file/proxy paths relative to the new project where possible and keeps absolute fallbacks. Open tries them in the Find Media preference order. Folder-project saves use their own manifest path. Project Manager copies referenced files and optional validated proxies/previews. Consolidate transcodes selected used A/V intervals with handles and shifts source times in the new copy. | Moving a collected single-file asset with the project can resolve at the new relative path. A sequence item records its first numbered frame and discovers siblings, while the Collect file-copy loop copies one named path per item. Relink checks a candidate then updates the item ID in place. Make Offline can explicitly delete a regular file matching the recorded identity, which alone does not establish exclusivity across projects. plugins-filmcraft/crates/engine/src/commands.rs:5797, plugins-filmcraft/crates/engine/src/doc_path.rs:132, plugins-filmcraft/crates/engine/src/doc_path.rs:204, plugins-filmcraft/crates/engine/src/folder_edit.rs:75, plugins-filmcraft/crates/engine/src/project_manager.rs:183, plugins-filmcraft/crates/engine/src/project_manager.rs:363, plugins-filmcraft/crates/engine/src/project_manager.rs:425, plugins-filmcraft/crates/engine/src/commands.rs:1093, plugins-filmcraft/crates/engine/src/relink.rs:541, plugins-filmcraft/crates/engine/src/relink.rs:712 |

### PhotoCraft

| Native operation | Where the bytes live and what names them | Saved owner, transfer and recovery |
|---|---|---|
| Raster paste, solids and titles | Native clipboard image becomes a session Clip, then pixels on the paste target or a raster layer. The `.pcraft` document stores surfaces by tile coordinates and content hashes. Fills and text serialize as layer payloads. | Native Save As carries embedded pixels. Move the complete native file or native directory bundle. Embedded pixels require no relink. Linked smart objects keep a stored path and cached appearance. Native save serializes that string, so a relative link depends on the containing document's location. Relink to File changes the existing smart object. plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:37, plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:676, plugins-photocraft/crates/format/src/convert.rs:104, plugins-photocraft/crates/format/src/convert.rs:126, plugins-photocraft/crates/format/src/convert.rs:182, plugins-photocraft/crates/format/src/store.rs:1168, plugins-photocraft/crates/format/src/store.rs:1252, plugins-photocraft/crates/engine-core/src/doc_path.rs:43, plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:332 |
| Video frames and output | Native video-layer frame surfaces serialize in the document, with optional originals, source metadata and FPS. Render Video writes `<stem>.gif` or `<stem>_<0000>.<ext>` frames to its export destination. No recording or proxy-to-pool writer was identified on this path. | The native timeline uses its saved frames. Output exports do not attach themselves as media. Package makes a document copy and copies importable external smart-object links to `Links/`, resolves collisions and reports missing links. The native copy points at the built destination strings, so moving the package can require relink. The PSD/PSB package route embeds these sources. plugins-photocraft/crates/format/src/convert.rs:116, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:720, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:752, plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1737, plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1847 |

## 2. Case targets

The committed cases.tsv has 300 distinct IDs, treated as a set. Scope is a durable generated artifact adopted by the
editor. The first row in each applicable category identifies direct case evidence. “Bake” means a proposed variation
of the case. The frozen case wording often asks for an effect, mask or export without asking for an imported copy.

| Artifact | Matching case IDs and scope |
|---|---|
| One still | PR007 copies and pastes a frame. PC029 generates planets/textures, PC031 authors seamless textures, and PC109 produces a starless working layer. PC097/PC098 target generated pixels through existing integrations. Their proposed offline stand-ins can commit to a raster layer under the same Job rule. |
| One clip | PR098 restyles and imports the duration-matched clip, PR099 requests a generated clip edit and PR100 places an enhanced clip. AE051 and AE023 are bake candidates for an animated still or background, as is PR059 for the nebula component. |
| Sequence aligned to a source | AE013 soft matte and AE015 depth are derived outputs until adopted as footage. AE004/PR033 clean-plate patches and AE005 roto/paint can be baked. PR044/PR045 stabilization, AE038/PR046 retiming and AE042/PR050 deinterlacing can produce a baked sequence or movie with an explicit time map. AE037/PR041 profile then denoise. A noise profile itself is derived data; a denoised plate or time-aligned rendered noise plate is media. |
| Audio | PR077 and PR079–PR081 motivate offline rendered dialogue copies. PR078 motivates an offline kept stem. The original cases include live inserts. The set has no standalone sound-synthesis target. Use a deterministic synthetic WAV as a fixture. |
| Many candidates, user keeps one | PC097/PC098 are the nearest case IDs for a proposed multi-candidate offline Job. The case rows do not claim a sealed-choice protocol. PC101 produces multiple mockup variants, with no single-winner requirement. PR090 is audition of existing library audio. |

AE079's snapshot gallery also makes stills. Adoption as project media is a separate step. AE095–AE099, PR085–PR087,
PR102 and PC062/PC079–PC084 are delivery or export workflows. PR082 concerns collect/consolidate, PR083 proxies and
PR074 existing prerendered assets. Editable titles and keyframes are document edits. Search/index results, noise
profiles, numeric motion and masks kept for live application use D22. The cloud and loopback cases motivate local
tasks only. The integration and model blockers remain in D13c-model-jobs.md §6 and D29-model-coverage.md §§2–3.

## 3. One rule for a Job that makes media

**Keep final media by importing the verified host-written asset in one native edit.** The undo unit registers the
bin item and optionally places it, or writes the native pixel owner in PhotoCraft. It may change a user's clip
only if that edit was expressly requested. Plain media is playable immediately with the normal reader. Its origin
is metadata, and playback, export, thumbnails, transfer and relink all use the imported-media route.

1. The host admits an output set with format class, dimensions, color/alpha/channel meaning, rational timebase,
   range and maximum count, audio rate/layout if applicable, destination authority and byte budget. A generated
   plate's time map binds source ID, source decoded timestamps and covered range to output frame times, including
   any retime, sampling convention or handles. The document's permission is separate from permission to read inputs.
2. A guest returns bounded typed CPU/device frames or PCM blocks on the Job lane. The host validates shape, timing,
   counts and size, applies backpressure, and encodes locally with a host codec. The guest gets scoped handles and
   a display label. Filesystem paths, encoders, raw container-byte injection and deletion stay host-side. A user
   approves the destination via native UI. The host confines staging/publishing to that directory using exclusive
   creation and handle-relative operations that refuse substituted links or directories.
3. One finished result can be handed over directly or as a sealed choice under D38-simple-base.md §3 and
   D39-astra-r3-position.md §1. A chosen result is rechecked against the Job binding, current document, approval,
   budget, cancellation and review generation. Consume the seal once. A stale or expired choice requires a new
   review or Job. Bound the total scratch for all candidates and reclaim unselected bytes on keep, dismiss,
   expiry or startup recovery. Candidate thumbnails have the same scope. A late cancel cannot roll back a commit
   that won the race. Undo handles an adopted result.
4. Use `<project stem> Media/Generated/<host-issued asset id>/<safe label>.<ext>` beside the saved document
   by default. A sequence gets a private numbered-frame directory under that ID. A chosen durable location can be
   used instead. For an untitled document, stage privately and ask for a durable location or first save before
   adoption. Use a fresh asset ID for regeneration so the previous version and its undo/recovery references retain
   their bytes. Save As keeps existing asset paths valid and rebases them when possible. Collect makes independent
   copies and stores paths relative to the collected project. The paired folder or Collect is the portability unit.
5. Save the native item ID and its ordinary media ref (file or fully specified sequence) or PC layer and pixels.
   Optional host-generated origin metadata belongs to that item or adopted layer. Record operation/schema,
   exact package and local model/weight digests when applicable, canonical bounded replay parameters including seed,
   D40 input/dependency digest and decoded coverage, generation/backend identity where relevant, and an encoded
   artifact content digest or ordered frame hashes and count. Keep bounded replay data separate from guest secrets.
   A digest verifies identity. Regeneration needs separately authorized inputs, compatible local pins, and
   replayable parameters. If inputs or runtime differ, offer a new version. Exact cross-device output is unpromised.
6. D40-validity-rule.md §§“One equality, with a live guard” and “Cost and hand-off choice” governs reuse and
   hand-off using actual identities. For adopted media, source edits mark the origin stale or unknown and leave the
   baked bytes playable. A source-bound consumer requesting a current matte must verify coverage and equality;
   a stale range cannot satisfy it. “Use as ordinary footage” is a deliberate authored choice. For forced relink
   to different playable bytes, break the generated-origin verification or mark it unverifiable. When the plugin
   is uninstalled or disabled, regeneration can be unavailable while the saved clip continues to play.
7. No purge or automatic deletion of adopted files, even if the bin item is removed, history is pruned or plugin
   removed. The host removes its private scratch and uncommitted partials. Users can inspect size/location,
   cancel before keep, collect before moving, and explicitly remove a disk file with a warning that other projects
   and recovery copies may depend on it. Enforce limits on job duration/dimensions, decoded bytes/pixels per unit,
   queued units, candidate count and aggregate encoded plus scratch bytes. Show destination, charged bytes and
   free space before work and again before Keep. Initial proposal for measurement: up to four candidates, two
   queued frame units per output, 4 GiB combined output/staging normal ceiling with higher one-job approval
   within host hard caps. Count concurrent reservations per volume and include any extra copy and sidecars.
   Abort cleanly when the output exceeds the admitted bound or the filesystem refuses a write.

Adopted origin belongs to a native media owner under A8-3-table-or-attachment.md “Decision”. A reusable tracking
or noise analysis record may stay in the D22 table with independent validity. A thumbnail or playback proxy may
stay in its usual cache. D19-placement-record-r2.md §§3–5 and R19b-recovery-review.md §§1 and 6 govern owners
and recovery snapshots. A media reference therefore cannot depend on a transient placement ID or a guest object.
D34-cross-editor-footage.md §6 applies if the actual source dependency is a sibling document. A kept native
exported file crosses the editor boundary as ordinary media, with its playback bytes independent of that producer.

## 4. Minimal changes at native boundaries

| Area | Proposed changes against the pinned source |
|---|---|
| EffectCraft | Introduce a host adoption entry point reusing ordinary `ItemKind::Footage` and project edit, following the Fill apply and render queue post-action patterns. Save the complete `Footage.sequence` plus optional media-item origin, including in compact JSON and XML. Scope relative-path serialization/rebase to the new managed paths initially in `file.rs` and `footage/doc_path.rs`. Teach Collect to stream/copy the full managed asset into relative paths, fail its managed copy on partial failure and preserve origin on exact copies. Use existing relink/replace and add manifest/digest validation for keeping verified origin. plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:647, plugins-effectcraft/crates/engine/src/render_queue.rs:945, plugins-effectcraft/crates/project/src/footage.rs:201, plugins-effectcraft/crates/project/src/item.rs:48, plugins-effectcraft/crates/engine/src/cmd/file.rs:104, plugins-effectcraft/crates/engine/src/cmd/file_more.rs:429, plugins-effectcraft/crates/engine/src/cmd/relink_moved.rs:200 |
| FilmCraft | Write through a host sink, then import/place using the existing file source and one undo step, modeled on recorded/pasted media. Add optional `MediaClip` origin and use existing relative/absolute fallback, ordinary Save and folder manifest serializers. First ship portable single-file media. Before shipping native image-sequence outputs, store and enforce a bounded frame manifest, extend Project Manager copies and relink to verify the full set/rate and keep the same item ID. Re-encoding or trimming in Consolidate makes a new rendition and cannot carry the old artifact digest as verified. In Make Offline, route generated file deletion through the explicit shared-file warning. plugins-filmcraft/crates/engine/src/paste_media.rs:68, plugins-filmcraft/crates/engine/src/commands.rs:1087, plugins-filmcraft/crates/engine/src/commands.rs:1126, plugins-filmcraft/crates/project/src/item.rs:65, plugins-filmcraft/crates/engine/src/doc_path.rs:132, plugins-filmcraft/crates/engine/src/folder_edit.rs:75, plugins-filmcraft/crates/engine/src/project_manager.rs:183, plugins-filmcraft/crates/engine/src/relink.rs:541, plugins-filmcraft/crates/engine/src/relink.rs:712 |
| PhotoCraft | First adopt the kept still as native raster pixels or a supported native mask edit, with optional provenance on the adopted layer/owner, using the existing history and tile serializer. Use the document format's native pixel bounds. Defer linked-file or clip adoption until there is user demand through the native place/video path. plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:676, plugins-photocraft/crates/engine-core/src/cmd/file_cmds/place_steps.rs:143, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:436, plugins-photocraft/crates/format/src/convert.rs:126 |
| Kit | Shared Job output descriptor and bounded buffer/PCM protocol, staging and cancellation state machine, admission/charging, sealed choices, origin and digest rules and conformance fixtures. Host adapters choose encoders, grant destination capability, publish through native document edits and own asset I/O, Save, Collect, relink and diagnostics. No global media database or placement-owned file store is needed. |

## 5. Failure and recovery

| Event | Result and recovery |
|---|---|
| Cancel halfway, or disk fills | Stop producing/encoding and close the sink. No final path or item appears. Remove only this Job's staging or leave it marked for cleanup if removal fails. Report limiting volume and estimated/charged bytes. Retry is a fresh Job. Scratch admission never assumes a disk check will prevent ENOSPC. |
| Crash during write or finalization | Stage in a private uniquely named sibling on the destination volume. Validate complete payload, finalize codec, flush/sync files and staging directory, then atomically publish the file or asset directory without replacement and sync the parent where supported. Only after durable install may the single document edit be visible to save/autosave. Use a bounded pending receipt and exclusive lock so startup cleans provably abandoned private partials. Crash after rename and before edit may leave a complete orphan. Surface it for user adoption or explicit cleanup after verification. Never infer that a complete file is disposable from the current project alone. |
| Crash after edit but before manual save | Existing editor recovery rules decide which document state survives. Recovered refs must point to complete assets, including in historical checkpoints. A project with no restored edit can still import the verified orphan. Do not replay a placement blindly or as a second undo step. |
| Move project without the media folder | Ordinary missing-media UI shows asset name and expected path. Use Relink to choose the asset/folder and validate original digest/coverage, or explicitly accept replacement. Preserve item IDs and placements even if the original plugin and source inputs are absent. Recovery and portable copies use the same path resolution. |
| Two documents reference one file | Sharing is legal, including Save As. Each ref is local to its own document. Undo, Remove, Close, uninstall and cache cleanup leave the bytes. Even filesystem identity cannot prove that a closed or moved project has no ref. Explicit deletion can affect both projects. Collect an independent copy if that is unwanted. |

## 6. Ten seconds of UHD

Assumed 3840 × 2160, 30 progressive frames/s, 300 frames, no audio, mux overhead or filesystem overhead. Raw master
is linear RGBA with 16-bit float per channel. Delivery comparison is opaque SDR H.264 at a typical-for-this-example
target of 50 Mbit/s, with average achieved bitrate assumed to match. These are inputs, not measured codec performance.

| Output | Size | Estimated sequential sink time |
|---|---|---|
| Raw RGBA f16 | 3840 × 2160 × 4 × 2 = 66,355,200 B/frame. × 300 = 19,906,560,000 B = 19.91 GB = 18.54 GiB. | At 500 MB/s decimal sustained, 39.81 s for one write and 1.99 GB/s required to keep up in real time. |
| H.264 delivery | 50,000,000 bits/s × 10 s ÷ 8 = 62,500,000 B = 62.5 MB = 59.60 MiB. | At the same sink, 0.125 s of output I/O. At an assumed 15 encoded frames/s, 20 s of encoding. Streaming can overlap writes and encode. |

These estimates exclude inference, decode, readback and fsync. Four full-size raw candidates would be 79.63 GB
before any copies. A bounded streaming sink avoids keeping a whole clip in RAM. Do not default to raw, and avoid
silently baking alpha, HDR or data planes into opaque delivery H.264. Default to a qualified native compressed
editing format for ordinary clips. Use lossless PNG for compatible bounded integer stills/mattes, WAV PCM for audio,
and a verified alpha/HDR or EXR path when required. A single-channel float plane is one quarter of the RGBA raw size,
before lossless compression. Clip codec availability and color/alpha round-trips need tests on each shipping target.

## 7. Fixtures and cheapest wrong implementation rejected

| Fixture | Wrong implementation it rejects |
|---|---|
| F1. A generated clip survives save, reopen and relink in EC and FC. Save As to a new folder, collect, hide originals, move collected folder, open, then remove the asset and relink a relocated copy. Verify item ID, duration, frame identity and export. | Session-only registration, absolute-only generated paths, or a relink that creates a second item. |
| F2. Removing the plugin leaves the clip playable. Render after uninstall and reopen on an installation without the package. Repeat with kept raster pixels in PC. | Plugin-owned storage or decode, or a package check in ordinary playback. |
| F3. Cancel mid-stream and inject ENOSPC before flush. Seed a same-named user file and attempt a redirected destination. Verify no item, intact user bytes, and released reservations. | Direct guest path writes, early import, destructive overwrite, or quota enforced only after finalize. |
| F4. Crash separately during staging, after publish and after edit with recovery enabled. Restart twice and verify partial cleanup, intact complete orphan or recovered reference, and no duplicate placement. | Startup prunes every unreferenced file, publishes a partial, or replays a commit twice. |
| F5. Share the file via Save As. Undo/remove in one doc, purge caches, then reopen the closed sibling and render. | Automatic deletion based on a local reference count. |
| F6. Offer several candidates, change the source bytes under the same ID, try old Keep, then keep a fresh choice once. Verify losers and stale handles expire. | A review seal keyed only by ID, leaking candidate scratch, or repeated hand-off. |
| F7. Collect an indexed matte sequence with a nonzero start and multiple frames. Relink exact copy, then substitute one frame under identical names. Verify bounds, rate and stale status; a kept movie remains playable after source trim/relink. | First-frame-only collect/digest or a staleness rule that gates ordinary media playback. |
| F8. Stream a known premultiplied-linear alpha/HDR ramp and a nontrivial PCM block through selected format paths. Check channel/alpha/color interpretation, exact time and negotiated refusal on an unsupported codec. | Silent H.264 fallback, flattening alpha or dropping audio channels/timestamps. |

## 8. Owner choices and release impact

| Choice | Options and draft pick |
|---|---|
| Formats | Start with PCM WAV, a lossless still, and one qualified compressed editing movie per editor or a common one if qualified. Consider ProRes-family intermediates when encoders/decoders and alpha round-trip qualify. Offer H.264 as explicit opaque delivery. Gate linear/data precision and alpha on tested profiles, with EXR-sequence adoption later where transfer is complete. |
| Default location | Prefer the visible project-adjacent media folder, with a user-selected durable volume override. A packaging-only embedding option could suit small assets. An application cache default would erode transfer and make eviction dangerous. For untitled work choose a durable destination or save before Keep. |
| Limits and cleanup | Choose the 4 GiB shared work ceiling with per-job raise and conservative disk headroom, or lower limits with greater constraint on high-quality video. Decide the system hard cap and default candidate count from low-disk and slow-machine tests. Prefer explicit cleanup of adopted files with warning over even a best-effort orphan collector. |

- **D04 revision 3** · Add a Job outcome that carries one or more host-owned media offers, and one authorized
  final native adoption. Specify destination and bounds at Admit, eligibility at Publish, and consume-once seals.
  The media offer is a specialization of existing change/choice hand-off, with ordinary playback after adoption.
- **D13c-model-jobs.md §§4.1–4.4, 5.3–5.4** · Replace the placement-owned cache with native media adoption and a
  recipe/coverage stamp. Retain the temporal schedule, frame identity, cancel boundary and unopened local model
  blockers. A live effect frozen via D20 and a deliberately adopted media file carry different playback duties.
- **D22-derived-data.md §§4.2–4.8, 6.1–6.4** · Keep derived queries and analysis in the A8-3 document table.
  Native adopted media owns optional origin; an analysis entry may point to it but cannot control its lifetime.
  D20-saved-results.md §§2, 5 continue to govern saved live-placement results.
- **Release plan** · Run F1–F6 with deterministic sources first, including the EC relative Collect path and the
  FC single-file route. Qualify actual codecs and input/permission boundaries before claiming L-019 for the
  tested shapes. Gate aligned sequences and additional formats on F7–F8. Schedule model-backed workflows
  separately after executable Job, output, model-operator, license and machine-budget checks. Nothing has run.
