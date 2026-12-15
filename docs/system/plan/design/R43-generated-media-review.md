# R43 · Review of the generated-media store

> **Integrator note (Fable, 15 December 2026).** Task R43, returned by 08:27 UTC. Independent review of
> [D43](D43-generated-media.md). 77 source locations checked, no arithmetic mismatch. Blocks sections 3 and 5 and
> release qualification. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is
> in the [queue](QUEUE.md).

15 December 2026 · task R43 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb`, Craft Libs `51a9d4eea55d`, committed case table `ed2af48`.
Sol Medium independent review; source reading and arithmetic only. Verified the four HEADs and required
inputs before review. No editor, fixture or encoder ran.

## 1. Source claims at the pins

Opened all 70 cited locations in §1 and all 20 in §4 (77 unique locations across both).
**Exact** means the cited code or its immediate body supports the claim. **Moved** means a better anchor
at this pin. **Wrong** marks a claim that needs correction. Absences below are bounded search results.

### EffectCraft

- **Queue and Pre-render — exact** for path precedence, segment names, importing and replacing comp uses.
  **Wrong** if “free default name” means an unused disk path. The naming loop avoids protected paths and queue
  collisions. It can leave an existing unrelated output name in place.
  `plugins-effectcraft/crates/engine/src/render_queue.rs:557`,
  `plugins-effectcraft/crates/engine/src/render_queue.rs:598`,
  `plugins-effectcraft/crates/engine/src/render_queue.rs:945`,
  `plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:984`,
  `plugins-effectcraft/crates/engine/src/output_guard.rs:1060`.
- **Fill — exact with a cleanup qualifier.** Saved and untitled default paths and 8-bit PNG match. Drop makes
  a best-effort attempt to remove new files before the writer calls Keep. The completed sequence carries ordered
  paths, rate and duration, and the layer points to its footage item. Save As serializes without promoting the
  untitled media. Narrow “the job cleans partial frames on failure” to the pre-Keep writer failure.
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:133`,
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:139`,
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:341`,
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:521`,
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:647`.
- **Proxy, preview and still — exact**, except one anchor. Session settings choose the disk cache. The thumbnail
  key comment at `plugins-effectcraft/crates/engine/src/session/render.rs:157` is indirect. **Moved** the disk-frame
  key and lookup citation to `plugins-effectcraft/crates/ui-egui/src/frames.rs:2155`. Create Proxy queues a native
  proxy output, and Set Proxy edits an existing item. The direct preview and frame saves write delivery files.
  The clipboard sender writes a bitmap to the OS. Engine Paste dispatch handles editor payloads and text, with a
  separate SVG-to-shapes route. No bitmap-to-media writer surfaced on the checked Paste route.
  `plugins-effectcraft/crates/engine/src/cmd/proxy.rs:56`, `plugins-effectcraft/crates/engine/src/cmd/proxy.rs:146`,
  `plugins-effectcraft/crates/engine/src/settings/session_settings.rs:204`,
  `plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009`,
  `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273`,
  `plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:5`,
  `plugins-effectcraft/crates/engine/src/cmd/edit.rs:597`.
- **Solids, titles and freezes — exact.** The solid anchor covers solids. Cite the text constructor separately.
  Freeze Frame still needs source media. Roto Freeze puts the matte payload on the effect. A search of engine
  and UI capture/record entry points found no native media recording route.
  `plugins-effectcraft/crates/engine/src/cmd/layer/create.rs:115`,
  `plugins-effectcraft/crates/engine/src/cmd/layer/create.rs:200`,
  `plugins-effectcraft/crates/engine/src/cmd/layer_time.rs:185`,
  `plugins-effectcraft/crates/engine/src/analysis/roto.rs:959`.
- **Save As, Collect and relink — exact.** The copy loop includes all listed frames, reads each file before writing,
  ignores proxy slots, and puts destination strings in the copy even on reported errors. In-place relink remaps the
  frame list and can find peers. Replace Footage can inspect the substitute. Project deletion removes items/uses.
  `plugins-effectcraft/crates/engine/src/cmd/file.rs:104`,
  `plugins-effectcraft/crates/engine/src/footage/doc_path.rs:146`,
  `plugins-effectcraft/crates/engine/src/cmd/file_more.rs:429`,
  `plugins-effectcraft/crates/engine/src/cmd/file_more.rs:499`,
  `plugins-effectcraft/crates/engine/src/cmd/relink_moved.rs:200`,
  `plugins-effectcraft/crates/engine/src/cmd/file_more.rs:1117`,
  `plugins-effectcraft/crates/engine/src/cmd/project_items.rs:189`.

### FilmCraft

- **Movie export and Export Frame — exact** for movie naming and optional still import. **Wrong** if “default
  directory” in the still row means the movie export default. An untitled Export Frame uses an empty parent
  (a bare relative filename), whereas the movie helper uses its own fallback.
  `plugins-filmcraft/crates/engine/src/export_tools.rs:433`,
  `plugins-filmcraft/crates/engine/src/export_tools.rs:489`, `plugins-filmcraft/crates/engine/src/keyboard.rs:624`,
  `plugins-filmcraft/crates/engine/src/keyboard.rs:650`, `plugins-filmcraft/crates/engine/src/keyboard.rs:680`.
- **Pre-rendered playback and proxy — exact.** The preview cache moves files out of the temp/cache roots when
  saved. Save As from an already saved project can select a different cache directory without moving the old
  preview files. Video and audio publish temporary files via rename. Proxies attach a separate ref and original
  identity. An engine/repo search found no named Render and Replace command or writer.
  `plugins-filmcraft/crates/engine/src/previews.rs:1`, `plugins-filmcraft/crates/engine/src/previews.rs:94`,
  `plugins-filmcraft/crates/engine/src/previews.rs:243`, `plugins-filmcraft/crates/engine/src/previews.rs:610`,
  `plugins-filmcraft/crates/engine/src/previews.rs:709`, `plugins-filmcraft/crates/engine/src/previews.rs:833`,
  `plugins-filmcraft/crates/engine/src/lib.rs:1058`, `plugins-filmcraft/crates/engine/src/proxies.rs:690`,
  `plugins-filmcraft/crates/engine/src/proxies.rs:725`.
- **Voice-over and pasted PNG — exact. Narration — incomplete.** For a narration edit without an explicit
  directory, the old narration's approved parent wins before the shared directory helper. PNG paste passes no
  explicit directory to the helper. It writes a new PNG before grouped import and optional placement. Voice-over
  writes a WAV before grouping import and placement. Optional narration preview WAV is a separate delivery path.
  `plugins-filmcraft/crates/engine/src/voiceover.rs:407`, `plugins-filmcraft/crates/engine/src/voiceover.rs:426`,
  `plugins-filmcraft/crates/engine/src/voiceover.rs:507`, `plugins-filmcraft/crates/engine/src/narration.rs:165`,
  `plugins-filmcraft/crates/engine/src/narration.rs:188`, `plugins-filmcraft/crates/engine/src/narration.rs:203`,
  `plugins-filmcraft/crates/engine/src/paste_media.rs:19`, `plugins-filmcraft/crates/engine/src/paste_media.rs:68`.
- **Generators, titles and Frame Hold — exact.** The generator's parameters and graphic clip contents are
  document values. Frame Hold retains the source. The title command declaration points to graphic clip creation.
  `plugins-filmcraft/crates/engine/src/commands.rs:1334`, `plugins-filmcraft/crates/engine/src/commands.rs:1967`,
  `plugins-filmcraft/crates/engine/src/graphics.rs:101`, `plugins-filmcraft/crates/engine/src/graphics.rs:1027`,
  `plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:90`.
- **Save As, collect, consolidate and relink — exact** with a qualifier. Standard and folder saves take different
  routes. Collect copies one named file per media item, so sequence siblings are excluded. Consolidate changes
  the selected rendition and times. Relink updates the existing item. Make Offline's identity check is local.
  **Wrong** if “validated proxies/previews” implies per-preview validation. The proxy copy checks source and
  copy identity where a record exists. Preview copy walks a folder and skips symlinks.
  `plugins-filmcraft/crates/engine/src/commands.rs:5797`, `plugins-filmcraft/crates/engine/src/doc_path.rs:132`,
  `plugins-filmcraft/crates/engine/src/doc_path.rs:204`, `plugins-filmcraft/crates/engine/src/folder_edit.rs:75`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:183`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:363`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:389`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:425`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:478`,
  `plugins-filmcraft/crates/engine/src/commands.rs:1093`, `plugins-filmcraft/crates/engine/src/relink.rs:541`,
  `plugins-filmcraft/crates/engine/src/relink.rs:712`.

### PhotoCraft

- **Raster paste/storage — exact after moving the OS bitmap anchor.** Line 37 imports SVG, possibly with a raster
  mirror. **Moved** the bitmap import citation to lines 190 and 249. Paste applies pixels to a selected target
  or creates a raster layer. A native bundle carries content-addressed surface tiles and native fill/text.
  Linked smart objects keep the path string and cache. The relink command edits the source of the existing object.
  `plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:37`,
  `plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:190`,
  `plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:249`,
  `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:676`,
  `plugins-photocraft/crates/format/src/convert.rs:104`, `plugins-photocraft/crates/format/src/convert.rs:126`,
  `plugins-photocraft/crates/format/src/convert.rs:182`, `plugins-photocraft/crates/format/src/store.rs:1168`,
  `plugins-photocraft/crates/format/src/store.rs:1252`, `plugins-photocraft/crates/engine-core/src/doc_path.rs:43`,
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:332`.
- **Native video, its export and Package — exact.** Embedded frame surfaces and FPS live in the bundle. GIF and
  frame exports write separate files. Package copies importable links, reports missing ones, and writes destination
  strings in the native copy. PSD/PSB uses the build copies for embedding. No recording or proxy writer on this path.
  `plugins-photocraft/crates/format/src/convert.rs:116`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:720`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:752`,
  `plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1737`,
  `plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1847`.
- **Omitted native precedents.** Content-Aware Fill edits the original, a new layer or a duplicate in one
  edit. Its workspace previews use the same fill computation. Optional thumbnail and composite PNGs are
  separate native bundle members from the layer tiles. These are useful boundaries for the adoption rule.
  `plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:86`,
  `plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:590`,
  `plugins-photocraft/crates/format/src/store.rs:97`.

### Additional §4 citations

- **Exact carriers.** EffectCraft's footage item carries the sequence. FilmCraft's MediaClip holds its media
  ref. Streamed import probes and records the file before adding a media item. The current sequence stores its
  first file as the item path. Adjacent paste, relink and serialization anchors above agree.
  `plugins-effectcraft/crates/project/src/footage.rs:201`, `plugins-effectcraft/crates/project/src/item.rs:48`,
  `plugins-filmcraft/crates/project/src/item.rs:65`, `plugins-filmcraft/crates/engine/src/commands.rs:1087`,
  `plugins-filmcraft/crates/engine/src/commands.rs:1126`.
- **Exact route anchors**, both read-side precedents. PhotoCraft Place reads the source and video import decodes
  frames. Neither line is the native “keep pixels” edit. Paste and Content-Aware Fill have the direct precedents.
  `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/place_steps.rs:143`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:436`.

## 2. Arithmetic

Inputs printed by the recomputation: 3840 × 2160; RGBA (4 channels); f16 (2 B/channel); 30 fps;
durations 10 and 60 s; no audio, mux or filesystem overhead; decimal sink rate 500,000,000 B/s;
assumed achieved H.264 rate 50,000,000 bit/s and encode throughput 15 frame/s; 8 bit/B.
GB and MB use powers of 1,000. GiB and MiB use powers of 1,024. Sink times are for one sequential write.

| Metric and computation | 10 s | 60 s |
|---|---:|---:|
| Frames, duration × 30 | 300 | 1,800 |
| Raw bytes/frame, 3840 × 2160 × 4 × 2 | 66,355,200 | 66,355,200 |
| Raw bytes, frames × bytes/frame | 19,906,560,000 | 119,439,360,000 |
| Raw GB / GiB | 19.90656 / 18.53943 | 119.43936 / 111.23657 |
| Raw sink seconds, bytes ÷ 500,000,000 | 39.81312 | 238.87872 |
| Raw real-time B/s, bytes/frame × 30 | 1,990,656,000 | 1,990,656,000 |
| Raw GB for four candidates before copies | 79.62624 | 477.75744 |
| One f16 channel, raw bytes | 4,976,640,000 | 29,859,840,000 |
| H.264 bytes, duration × 50,000,000 ÷ 8 | 62,500,000 | 375,000,000 |
| H.264 MB / MiB | 62.5 / 59.60464 | 375 / 357.62787 |
| H.264 sink seconds | 0.125 | 0.75 |
| H.264 encoding seconds, frames ÷ 15 | 20 | 120 |

Still inputs: 10,000 × 10,000 pixels, 4 channels, 8/16/32 bits **per channel**, packed raw, same sink rate.
Bytes are 100,000,000 × 4 × bits ÷ 8. Formats, layers, working copies and compression can change actual usage.

| Bits/channel | Bytes | MB | MiB | One write (s) | Four candidates (bytes) |
|---:|---:|---:|---:|---:|---:|
| 8 | 400,000,000 | 400 | 381.46973 | 0.8 | 1,600,000,000 |
| 16 | 800,000,000 | 800 | 762.93945 | 1.6 | 3,200,000,000 |
| 32 | 1,600,000,000 | 1,600 | 1,525.87891 | 3.2 | 6,400,000,000 |

No numeric mismatch in §6. “One quarter” requires equal sample width. Four candidates and two queued units per
output are proposed limits. At the quoted UHD layout, two units hold 132,710,400 B and eight hold 530,841,600 B
before encoder and device allocations. The 4 GiB work ceiling is 4,294,967,296 B, at most 64 such raw frames
before overhead. It also excludes even one full 10 s UHD f16 plane if that plane is staged uncompressed.
Confirmed 300 rows and 300 unique case IDs by loading the committed IDs into a set. Counted eight fixtures,
F1–F8, and three owner choice rows. IDs, source lines, pins and dates were treated as identifiers.

## 3. Twelve sequences against D43

Assume the promised native adapters are in place. EC/FC refer to external kept media. PC refers to embedded stills.

| # | Steps and end state | Classification |
|---|---|---|
| 1. Save As elsewhere | Generate and Keep A in the old folder → Save As in the new folder → reopen. EC/FC still reference A in the old folder, with a rebase when possible. PC has pixels in the new native save. | **Safe** with the original asset available. Save As alone gives EC/FC a shared reference. |
| 2. Move folder | Close → move a project with its adjacent media tree intact → reopen. Collected relative refs resolve. First-save generated paths need an explicit portable relative rule for both normal and recovery saves. Moving a standalone Save As or an override without its media gives a missing item, recoverable by Relink if bytes survive. PC moves the complete native bundle. | **Undefined** for the general move guarantee, including which location wins with an old FC fallback. **Safe** for complete relative collects. |
| 3. Collect | Select an independent destination → copy and verify each managed asset → switch refs in the new document → hide originals → open the collected project. EC copies full sequence, FC ships single-file only, PC's native copy carries tiles. A midway copy failure leaves original playable. D43 says to fail EC's managed copy, but never specifies cleanup/publication of the package as a whole. | **Safe** on success. Failed Collect can **leave orphans** (partial copies), with no rule for recovery. |
| 4. Second machine without plugin | Move the verified Collect package or PC bundle → open with a qualified native reader → play/export. Kept media renders and provenance can show unavailable regeneration. Other dependencies of the document still have their own validity rules. | **Safe** for kept assets; a project-only copy with missing EC/FC files hits ordinary relink. |
| 5. Uninstall | Keep → uninstall → reopen/play/export. Adopted bytes and item/layer remain. Regeneration requires an authorized compatible installation. Any pending unkept result still needs the live guard. | **Safe** for kept media. |
| 6. Regenerate after upstream edit | A becomes stale/unknown and remains playable → run a new authorized Job → Keep B with a fresh asset ID. A's bytes are kept. D43 allows a requested clip change, but leaves the default bin/timeline/layer selection and prior active references undefined. If no active ref remains, A may outlive all saved/history refs. | **Undefined** which version is placed; can **leave orphans** when users retire A. No overwrite is specified. |
| 7. Undo adoption | Keep and place → Undo once → remove the bin/placement edit or restore the former raster state. Redo history may hold A. External adopted bytes survive Undo and history pruning indefinitely until explicitly deleted. PC needs only native history after Keep. | **Safe** while redo holds the reference. **Leaves orphans** if all references later expire. |
| 8. Redo after cleanup | Undo → automatic scratch cleanup → Redo normally succeeds because A stays. If the user explicitly deletes A in between → Redo can restore the path/ID but cannot recreate the file. The draft does not specify the offline redo/invalidation check. PC can restore pixels while its redo snapshot survives. | **Loses data** after explicit deletion of the only EC/FC copy. Redo's offline behavior is **undefined**; no host cleanup may delete A. |
| 9. Crash during staging | Crash after partial write and before rename → no item → startup recovers the receipt and takes the lock → removes only an abandoned partial. The receipt must already exist. A crash after rename and before edit instead leaves a complete candidate the user can recover; a lost edit after commit can do the same. | **Safe** for identifiable pre-publish scratch. **Leaves orphans** after publish or if a partial predates discoverable receipt state. |
| 10. Disk full during encode | Hit ENOSPC while encoding/finalizing → stop and close → discard the job's partial and release its charge if removed → no final item or file, retry as new Job. Failed removal needs a receipt and ongoing accounting. | **Safe** for existing content. Can **leave orphans** pending cleanup. |
| 11. Two documents share A | Keep in doc 1 → Save As or reference A from doc 2 → undo/remove/close one → reopen the other. Both resolve A when referenced. An explicit deletion from either document can offline both. The proposed warning neither establishes nor changes ownership. | **Safe** until explicit deletion; **loses data** if that deletes the only copy. Collect creates independence. |
| 12. Cancel at 99% | Request Cancel → if it wins before the guarded edit, dismiss the result and clean scratch. If the edit wins, Undo is available. If rename wins but the edit has not run, D43 leaves the successful cancellation's custody of the published asset unspecified. PC has no corresponding rename if it commits a native surface directly. | **Undefined** in the rename-before-edit window; can **leave orphans**. A percent is progress, not the commit point. |

## 4. Undo ownership

- **EffectCraft.** Undo, redo and retained branches hold `Arc<Project>`; a snapshot's `Footage` holds path and
  sequence strings. Undo/redo swap project states and refresh auxiliary references. Native post-render import and
  Fill add the footage and optional usage in one project edit. Undo never unlinks the render or PNGs.
  Keep resolved paths in in-memory snapshots or carry a stable anchor. Rebasing serialized paths after Save As
  must not change what historical states resolve.
  `plugins-effectcraft/crates/engine/src/history.rs:27`, `plugins-effectcraft/crates/engine/src/session/edit.rs:164`,
  `plugins-effectcraft/crates/project/src/footage.rs:201`, `plugins-effectcraft/crates/engine/src/render_queue.rs:961`,
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:676`.
- **FilmCraft.** `HistoryStep` holds `Arc<Project>`. Import assigns a `MediaRef::File`. History restore swaps the
  project and can remove departed items from the media pool and refresh relink status. Pool removal drops sources
  and proxies from memory. It leaves the file. The voice-over and paste examples group undo, but
  `one_undo_step` explicitly keeps partial edits on failure. D43 needs a single atomic native edit or a
  rollback-capable transaction with event buffering and pool invalidation. Grouping by itself is insufficient.
  `plugins-filmcraft/crates/engine/src/lib.rs:386`, `plugins-filmcraft/crates/engine/src/lib.rs:1409`,
  `plugins-filmcraft/crates/engine/src/lib.rs:1429`, `plugins-filmcraft/crates/engine/src/lib.rs:1559`,
  `plugins-filmcraft/crates/engine/src/lib.rs:1590`, `plugins-filmcraft/crates/engine/src/media_pool.rs:593`,
  `plugins-filmcraft/crates/engine/src/commands.rs:1148`.
- **PhotoCraft.** The history record holds `Arc<Document>` and layer targets. Undo/redo swap documents including
  embedded surfaces and any linked paths. Undo drops the raster edit or placed object from the active document.
  It leaves any external source file alone. Embedded redo needs the retained native snapshot, so committed
  staging bytes can disappear once the native pixels are independently owned.
  `plugins-photocraft/crates/ops/src/lib.rs:32`, `plugins-photocraft/crates/engine-core/src/session/history.rs:22`,
  `plugins-photocraft/crates/engine-core/src/session/history.rs:90`,
  `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:726`.

D43's retention rule fits all three undo models. Redo restores the authored edit and never reruns a Job. If an
external asset is missing or changed, redo must restore the same ID as offline or unverified, with ordinary
relink available. An adopted file's lifetime cannot be tied to just the visible document or the current history.

## 5. Validity and the change of authority

The boundary is the successful **native adoption commit** from the exact authorized pin into an authored owner,
after a checked terminal hand-off. Encoding, final rename, thumbnail display, user selection and digest creation
are each too early. Through the commit, hold the D40 guard and prove the checked backing is the one consumed:
authority generation, pin, snapshot/dependency equality, receipt/root, completion and cancellation. A complete
file orphaned before commit still needs that validation for a resumed plugin Keep. Explicit user import of a
file, if offered, must be a separately authorized ordinary import without verified generated-origin claims.

D40's “Literal rule replacements” and R40's Rasterize finding agree with independently adopted authored pixels.
D43 §3.3 expressly tests approval and binding for a chosen candidate, but omits the exact pin and live authority
generation, and never expressly places a direct single-output Keep behind the same checked borrow. §3.6's D40
reference points the right way. It needs an operative rule for **both** paths. Otherwise cached or pending output
can become authored media by the exact Rasterize loophole: warm cache hands back A after revocation, and a
cache miss can refresh B under A's ID. The checked pin/accessor must also gate native conversion.
`plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085`,
`plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:216`,
`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:167`.

After commit, ordinary playback/export/save can consume the authored artifact without the producer. The historical
pin is provenance. Regeneration needs authorization. A claim of a **current** source-bound matte is a separate
D40 result use. Equality and coverage alone in §3.6 are insufficient without the live guard or D40's approved
producer-free record policy, closed proof and authorized reader. Optional origin on a native item fits A8-3 only
as authored provenance. If it is reused as an authoritative current Result, A8-3 requires the durable Result
record in the table. SINK1's conversion/file terminals and D34's sibling-document/flattened preview distinction
place the check at terminal consumption. They do not turn an unchecked file into a checked result.

## 6. Disk and privacy

Saved EC/FC jobs use a host-private unique sibling at the approved destination on the target volume. The host
cleans rejected, cancelled, expired and abandoned scratch under a receipt/lock. Adopted bytes persist until
explicit deletion. §3.2 confines staging to the approved directory, §3.4 allows private untitled staging before
a durable location is chosen, and §5 requires a sibling on that destination volume. Define each stage and volume,
or require destination selection before writable staging. PC's native-pixel route needs an explicit ownership
rule for decoding/charging temporary pixels and releasing scratch at the native edit. It need not publish an
external still as a permanent asset.

The 4 GiB combined staging/output limit is a proposal, with a raised job ceiling and an unspecified hard cap.
Charge uncommitted file data, pending candidates, sidecars, extra copies, failed cleanup and outstanding encoder
allocations to the applicable budgets before allocation/write. Reserve per volume before work and enforce a
minimum free-space floor during growth, alongside atomic reservations across processes. A plugin can fill a
volume within a valid byte declaration if there is less free space than its permitted write. Snapshot checks and
ENOSPC handling alone do not enforce headroom. Repeated successful Keep can also exhaust storage cumulatively.

“Private” needs a host-private directory and owner-only scratch permissions/ACL at creation, with a restrictive
receipt and scoped diagnostics. A unique name or symlink check does not keep rendered pixels out of other users'
reads or shared/synced destination folders. Keep secrets and source paths out of guest offers, collectable
provenance and receipts. Display labels must never confer filesystem authority.

## 7. Coverage and author surface

Counted 200 physical data rows per TSV. A case join uses unique IDs from the committed table and preserves
target/case row distinctions. No `blocker` cell names generated media or L-019 in either TSV. Semantic check:
a row qualifies for full coverage only if the recorded success condition can pass with the adoption route
and the row's remaining requirements. **Fully routed by D43: EC 0, FC 0.** Three distinct FC IDs need a generated
clip (PR098–PR100, five physical rows due to PR099/PR100 repeats). D43 supplies an offline asset hand-off
for all three, while their actual remote workflows remain blocked. EC's AE013/AE015 motivate matte/depth output
but still require model and live-result validity. PR007 still needs the clipboard guard. PR074 already starts
with a prerendered pack asset. AE079 concerns preview snapshot delivery. Optional bakes and exports earn no
end-to-end coverage credit. This follows D18r2's distinction between substitutions and the original rows.

**Six author concepts** for the direct single-clip route, grouping orthogonal fields into one descriptor:
(1) typed Job/output intent, (2) clip signal/profile, (3) clock/range and source alignment when relevant,
(4) bounded frame/PCM stream and backpressure, (5) finish/offer for user Keep, (6) cancellation/refusal.
A multi-candidate result adds (7) sealed choice. Codecs, quota accounting, directories, receipts, digesting and
native edits belong to the host. One author-facing `return_media(profile, stream)` can combine offer and finish
over the existing Job context, with a bounded producer behind it. D38 §3's small author surface is compatible
with D40's receipt graph remaining internal. One call must still give the host separate admission and commit
points and preserve streaming.

## 8. Section verdicts and required changes

| D43 section | Verdict | Exact disposition |
|---|---|---|
| 1. Native behavior | Revise | Fix free-name wording, Export Frame fallback, narration edit destination, preview-copy qualification and the two citation anchors. Add PhotoCraft's native fill. |
| 2. Cases | Revise | Label clip output as a partial offline substitution for PR098–PR100. Distinguish direct cases, suggested bakes and blocked full workflows. |
| 3. Job rule | Block | Make direct and sealed Keep consume the same pin-bound checked terminal borrow at commit. Specify distinct native authored and current-result reads. |
| 4. Adapters | Revise | Require rollback-capable adoption, stable path resolution for history and recovery, and full asset verification before preserving provenance. Gate FC folder mode on its save/recovery round-trip too. |
| 5. Failure/recovery | Block | Specify a receipt before writable staging, cancel vs commit, recovery of rename-before-edit, partial Collect cleanup, and redo after explicit deletion. |
| 6. Arithmetic | Accept | Arithmetic as stated, with equal channel width for the quarter-size comparison. |
| 7. Fixtures | Revise | Add deterministic revoke/swap before Keep, cancel after rename, placement failure, redo with the only file deleted, and near-full volume/concurrent reservation cases. |
| 8. Choices/release | Block release | Choose actual writer/reader profiles, hard budgets and the free-space floor. Require platform qualification before credit. Retain these as owner choices during design. |

Three required changes:

1. Put both Keep paths and native cache-to-authored conversions behind checked immutable terminal access.
   Consume the live exact-pin guard at the single native commit. Distinguish origin from current Result validity.
2. Specify complete transaction and custody behavior from receipt creation to durable publish, guarded native
   edit, recovery, cancel and redo. Use atomic native adoption, stable portable refs, explicit new-version
   placement behavior, and all-or-fail managed Collect. Define PC's scratch release at embedded ownership.
3. Set concrete storage policy. Use private scratch, per-volume reservations and a free-space floor,
   hard limits including partials and copies, and platform-qualified profiles. Add race and fault fixtures
   with exact surviving item/file states before claiming L-019.
