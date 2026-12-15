# D47 · Closing the output routes

> **Integrator note (Fable, 15 December 2026).** Task D47 (Astra co-lead seat), returned by 08:27 UTC. How the editors
> make an unchecked plugin result impossible to publish: one host type that only the kit can issue, applied over the
> 272 routes of the [census](SINK1.md). 15 patches, nine of them plain hardening of today's editors; no new SDK
> concept. No reviewer is assigned yet. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D47 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d.
Astra Medium design draft; source reading only; unreviewed.

Dates, pins, lines, row numbers, format names and draft IDs are identifiers. Route totals come from SINK1.
All groupings, policy splits, type, patch and fixture counts are my counts from reading. Sizes are judgments.

## Decision

Keep plugin results opaque from production through consumption.
Only the kit may issue a checked borrow after verifying authority, exact pin, outcome and immutable backing here.
Resolve every required occurrence from the requested snapshot before lookup, including nested work.
Give only the selected sink a borrow bound to its operation and destination, and consume it under the live guard.
Check each new consumer, including adoption into an edit, even if a previous consumer succeeded.
When proof fails, withhold the result and apply the route policy below.

## What enforces it

One new host type `Checked<'use, T>` in the kit, no new guest types. Reuse D40's candidate, evidence, ticket,
guard and error. Keep D40's parent receipts. A tag on the last successful buffer misses a skipped stage (R38).
Make Checked private-field, non-cloneable, non-serializable, scoped to a fresh guard lifetime and consumed by
value. No public dereference, bytes, handle, extraction, generic map, user callback or unchecked constructor.
A lifetime alone permits copying pixels. Keep the payload and raw operations together inside the trusted adapter.
Compile the trusted sink implementations inside the kit boundary as private modules. No externally implementable
sink trait. Host-specific services there receive only the committed output for their fixed destination.
Bind the selected operation, recipient and concrete target in the ticket. Never take a second payload or path
beside Checked. A valid thumbnail cannot open a writer for an arbitrary image.

Three private operations per editor, each taking only Checked for its payload, returning status or opaque work.
P publish covers presentation, device submission, files, replies, clipboard and worker transfer.
A adopt owns the document swap, including derived edits. K reuse owns cache insertion and checked retrieval.
The table assigns the primary call. Follow every subsequent edge too, e.g. K → P → A for a rendered proxy.
At K lookup, fetch an opaque candidate first. On acceptance allow only a scoped read by the chosen operation.
An async queue carries candidates. Reissue at dequeue, submission and commit. Retain backing through the fence.
Guard the irreversible enqueue, swap or rename against revocation and edits. Never hold the guard across an await.
A submitted device block cannot be recalled. Invalidate pending work and stop further submission on revocation.

Move raw rendering, conversions and private staging behind that boundary. Each transformation consumes checked
parents and returns an opaque candidate with actual emission evidence. The kit compares the complete ordered
plan to successful emissions, including native prefixes. A missing branch cannot declare its own empty plan.
Only the host planner may classify original media or structural work as independent. Unknown dependency refuses.
A scratch raster stays derived. Only explicit successful A may detach authored pixels. Live copies retain pins.
Keep decoded documents, cache fields, history and GPU handles private. Public models expose IDs and edit intents.
Remove raw result overloads and raw writer callbacks. Separate ordinary file I/O from result access by module
visibility. No UI, command, worker or codec client gets both a raw result and an arbitrary destination.
Serialized data re-enters as untrusted candidates. No valid provenance means recompute or refuse.
Types cannot prove truthful native emission, adequate planning or honest privileged code. Audit those small
modules. Compile-fail fixtures guard the public boundary. Keep unmigrated paths closed for affected work.

## Failure policy

The question mark in the atlas marks every SINK1 unknown. Counts below are EC / FC / PC, then total.
Apply the same policy to known failures, including the census's 119 wrong-result routes.

| Code | Unknowns | Decision and reason |
|---|---|---|
| R | 20 / 18 / 69 = 107 | Refuse delivery, adoption, print, capture, analysis or transfer. Preserve the old target and history. A partial answer changes the work. |
| V | 5 / 6 / 6 = 17 | Interactive display only. Hold an authorized last frame with its actual time and a persistent stale badge. Otherwise clear and mark unavailable. Never feed it to samplers, scopes computation, captures or export. |
| M | 0 / 0 / 0 = 0 | Live audio only. Submit host silence and flag the gap to keep time. No affected samples in the device queue. Offline audio uses R. |
| S | 2 / 5 / 3 = 10 | Save or recover editable data and exact pins. Omit failed derived parts, mark previews unavailable, quarantine historical bytes. Refuse if the format cannot preserve the edit. |
| K | 13 / 4 / 0 = 17 | Discard failed cache writes, treat invalid reads as misses. Recompute if eligible. If needed synchronously, the requesting route decides failure. |
| O | 0 / 0 / 0 = 0 | Never silently deliver without the effect. Only an explicit undoable bypass produces a new request, visibly marked in the editor. |

V requires a fresh check for historical display of that exact backing. Revocation or missing pin clears it.
Show unavailable for numerical readouts. An interactive worker may return only qualified frames or an error.
S applies to native saves even through automation. R applies to promised exports including layered formats.
Preserving editable child layers cannot silently drop required outer filters. Refuse or obtain an explicit edit.
Pure source transfers need only their actual dependencies. Treat uncertain contributions such as LUT export as R.
A failed status report may state failure. Never publish success, a sidecar or a partial linked set on failure.

## Route atlas

SINK1 counts 96 EC, 74 FC and 102 PC routes, including 80 without specific coverage. My primary gate counts
(P / A / K) are EC 60 / 12 / 24, FC 54 / 9 / 11, PC 65 / 32 / 5. IDs follow TSV data order.
Read “8 KK?” as route 8, reuse gate, cache policy, formerly unknown. Names follow SINK1.

I count 196 distinct current handoff functions by path and function, including 26 shared ones. Each row below
gives a representative line inside the function or its service signature. I grouped common calls where traced.
For intermediate routes the exit is to the next consumer, including a returned buffer, decision or job.
These are implementation sites, not 196 validators. No existing function enforces the rule across an editor.
“!” names all 170 standalone handoffs outside the shared groups at this cut. Move each behind its indicated
operation or disable it. Standalone does not imply its downstream job never reaches a shared writer.

EC queue requests converge at run_work on native execution. Browser offload and worker return remain separate.
Out::finish is too late for disk. Stage before plugins-effectcraft/crates/export/src/out.rs:26 and
plugins-filmcraft/crates/export/src/output.rs:46, including reserved handles. Check existing and overflow files
before skip. Group timeline renames at plugins-effectcraft/crates/engine/src/cmd/timeline/staging.rs:83
with the timeline. FC movie planes flow to plugins-filmcraft/crates/export/src/job.rs:655. Stage captions before
plugins-filmcraft/crates/engine/src/export_tools.rs:565. Drain all streams before releasing the group.
FC ordinary EDL uses plugins-filmcraft/crates/engine/src/interchange.rs:209. Per-track returns bytes separately.
PC write_file covers native command branches. Alternate callbacks at
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:185 and
plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687 also require P, as do UI write and write_new
at plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:1467. Bind screenshots to actual presented
surfaces or refuse. Recheck every worker receiver and browser download. Use private staging and atomic group
replacement or refuse unsupported destinations. Never reopen a staged print file by unchecked path.

### EC · 66 functions · 11 shared · 55 standalone
| Function and handoff | SINK1 routes in file order within function |
|---|---|
| `run_next` plugins-effectcraft/crates/ui-egui/src/frames.rs:2187 | 1 PV Composition viewer CPU · 2 PV? Composition viewer GPU · 8 KK? Desktop frame cache hit · 9 KK Desktop frame cache insert |
| `thumbnail_job` plugins-effectcraft/crates/engine/src/session/render.rs:116 | 3 PV? Composition thumbnail · 4 PV? Footage thumbnail |
| ! `scope_frame` plugins-effectcraft/crates/engine/src/cmd/panels_cmds.rs:166 | 5 PV Scopes |
| ! `take_snapshot` plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:169 | 6 KK Take Snapshot |
| ! `get_for_viewer` plugins-effectcraft/crates/ui-egui/src/frames.rs:1193 | 7 PV Locked viewer / stand-in |
| ! `get_frame` plugins-effectcraft/crates/render/src/disk_cache.rs:1308 | 10 KK? Frame cache packed read |
| ! `put_frame` plugins-effectcraft/crates/render/src/disk_cache.rs:1361 | 11 KK? Frame cache packed write |
| `worker_frame` plugins-effectcraft/apps/effectcraft-web/src/frames.rs:474 | 12 PV Browser viewer frame reply · 62 KK Browser worker frame disk put |
| ! `sample_image` plugins-effectcraft/crates/expr/src/sample.rs:128 | 13 AR Expression sampleImage result |
| ! `run` plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:119 | 14 AR Auto-trace |
| ! `analyse` plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:65 | 15 AR? Scene detection |
| ! `input_frame` plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:195 | 16 AR? Camera analysis |
| ! `render` plugins-effectcraft/crates/engine/src/analysis/roto.rs:538 | 17 AR? Roto analysis |
| `write_output_with` plugins-effectcraft/crates/engine/src/output_guard.rs:906 | 18 PR Save Frame As PNG · 29 PR Layered PSD export · 30 PR Layered EXR export · 31 PR Lottie / dotLottie export · 34 PR? Essential Graphics poster · 41 PR Control render.frame PNG file · 50 PR CLI render-frame · 52 PR MCP headless render.frame to file · 56 PR? Timeline interchange: timeline · 60 PR MCP Contact Sheet file · 78 PR? Collect Files: referenced renders |
| `run_work` plugins-effectcraft/crates/engine/src/render_queue.rs:497 | 19 PR Queue Save Frame As · 21 PR Create Proxy: movie bake · 48 KK? Queue cache shared by modules · 49 PR CLI render / queue · 58 PR Watch Folder queue |
| ! `copy_image` plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:7 | 20 PR Copy Frame |
| `post_render_action` plugins-effectcraft/crates/engine/src/render_queue.rs:953 | 22 AR? Set Proxy After Render · 61 AR Pre-render: import and replace · 84 AR Queue post-render import |
| `Out::finish` plugins-effectcraft/crates/export/src/out.rs:38 | 23 PR Queue movie: CPU/host conversion · 24 PR? Queue H.264: direct GPU YUV · 25 PR Queue picture sequence · 26 PR Queue GIF · 27 PR? Queue WebM · 68 PR Queue audio-only WAV/AIFF |
| `frame_exists` plugins-effectcraft/crates/export/src/pipeline.rs:1036 | 28 PR Queue Skip Existing · 90 PR Native queue overflow file |
| ! `render_thumb` plugins-effectcraft/crates/engine/src/home/templates.rs:499 | 32 KK? Template browser thumbnail |
| ! `save_as` plugins-effectcraft/crates/engine/src/home/templates.rs:902 | 33 PR? Save as Template poster |
| ! `puppet_eval` plugins-effectcraft/crates/engine/src/cmd/puppet.rs:32 | 35 PV? Puppet overlay geometry |
| ! `apply_plan` plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:521 | 36 AR? Content-Aware Fill adopted layer |
| ! `persist_missing` plugins-effectcraft/crates/ui-egui/src/frames.rs:1388 | 37 KK? Idle-time frame persistence |
| ! `carry_disk` plugins-effectcraft/crates/ui-egui/src/frames.rs:1480 | 38 KK Disk frame re-key |
| ! `source_with` plugins-effectcraft/crates/render/src/pipeline.rs:1012 | 39 KK Read composition proxy |
| ! `render_frame` plugins-effectcraft/crates/ui-egui/src/control.rs:855 | 40 PR Control render.frame reply |
| `save_screenshot` plugins-effectcraft/crates/ui-egui/src/control.rs:968 | 42 PR Control screenshot reply · 43 PR Control screenshot file |
| ! `start_render_with` plugins-effectcraft/crates/engine/src/render_queue.rs:751 | 44 PR? Browser render queue offload |
| ! `analysis` plugins-effectcraft/crates/engine/src/background/offload.rs:617 | 45 PR? Browser analysis worker replies |
| ! `insert` plugins-effectcraft/crates/render/src/cache.rs:338 | 46 KK Disk layer cache insert |
| ! `get` plugins-effectcraft/crates/render/src/cache.rs:294 | 47 KK? Disk layer cache lookup |
| ! `render_frame` plugins-effectcraft/crates/automation/src/tools.rs:423 | 51 PR MCP headless render.frame reply |
| ! `save_current_preview` plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009 | 53 PR Save Current Preview |
| ! `placed` plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:495 | 54 KK Saved track / solve result reuse |
| `Services::write_file` plugins-effectcraft/crates/engine/src/services.rs:42 | 55 PR AEP export · 71 PR? Blender camera solve script |
| ! `commit` plugins-effectcraft/crates/engine/src/cmd/timeline/staging.rs:38 | 57 PR Timeline interchange: picture sidecars |
| ! `contact_sheet` plugins-effectcraft/crates/automation/src/tools.rs:478 | 59 PR MCP Contact Sheet reply |
| ! `store_layers` plugins-effectcraft/apps/effectcraft-web/src/frames.rs:507 | 63 KK Browser worker layer disk put |
| ! `prefetch_layers` plugins-effectcraft/apps/effectcraft-web/src/frames.rs:490 | 64 KK? Browser worker layer prefetch |
| ! `start_audio` plugins-effectcraft/crates/ui-egui/src/app/playback.rs:73 | 65 PM Audio playback device |
| ! `scrub_audio` plugins-effectcraft/crates/ui-egui/src/app/playback.rs:118 | 66 PM Audio scrub device |
| ! `conform` plugins-effectcraft/crates/media/src/pool.rs:1058 | 67 KK? Source audio conform cache |
| ! `audio_step` plugins-effectcraft/crates/export/src/encode.rs:319 | 69 PR Movie audio mux |
| ! `store` plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:324 | 70 PR? Content-Aware Fill intermediate PNGs |
| ! `render` plugins-effectcraft/crates/helper-host/src/client.rs:542 | 72 PR? Legacy effect helper exchange |
| ! `send_image` plugins-effectcraft/crates/helper-host/src/client.rs:598 | 73 PR? Legacy effect helper peer reply |
| ! `flush_downloads` plugins-effectcraft/apps/effectcraft-web/src/files.rs:199 | 74 PR Browser render download / ZIP |
| ! `capture_thumbnail` plugins-effectcraft/crates/ui-egui/src/panels/home.rs:162 | 75 KK? Home recent-project thumbnail |
| ! `write` plugins-effectcraft/crates/engine/src/settings/autosave.rs:182 | 76 PS? Autosave project / recovery data |
| ! `recovery` plugins-effectcraft/crates/ui-egui/src/panels/settings.rs:1379 | 77 AS? Crash recovery open |
| ! `composite` plugins-effectcraft/crates/media/src/pcraft.rs:38 | 79 KK PhotoCraft flattened footage |
| ! `decode` plugins-effectcraft/crates/media/src/pcraft.rs:126 | 80 KK PhotoCraft individual layer footage |
| ! `build_comp` plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:134 | 81 AR PhotoCraft as Composition |
| ! `get_frame_f16` plugins-effectcraft/crates/render/src/disk_cache.rs:1313 | 82 KK? Desktop half-float disk frame read |
| ! `put_frame_f16` plugins-effectcraft/crates/render/src/disk_cache.rs:1323 | 83 KK? Desktop half-float disk frame write |
| ! `pump` plugins-effectcraft/apps/effectcraft-web/src/audio.rs:86 | 85 PM Browser AudioWorklet |
| ! `create_from_solve` plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:405 | 86 AR? Create Camera from solved track |
| ! `thumbnail` plugins-effectcraft/crates/ui-egui/src/panels/project.rs:188 | 87 KK? Project panel thumbnail texture |
| `add_output` plugins-effectcraft/apps/effectcraft-web/src/files.rs:56 | 88 PR Custom render-queue sink · 95 PR Browser queue returned file |
| ! `screenshot` plugins-effectcraft/crates/automation/src/tools.rs:601 | 89 PR MCP screenshot reply |
| ! `video_preview` plugins-effectcraft/crates/ui-egui/src/prefs_live.rs:241 | 91 PV Video Preview window |
| ! `finish` plugins-effectcraft/crates/ui-egui/src/frames.rs:2222 | 92 KK Composition viewer RAM result |
| ! `write_status` plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:53 | 93 PR? Watch Folder status |
| ! `draw_frame` plugins-effectcraft/crates/ui-egui/src/panels/viewer_tools.rs:521 | 94 PV? Show Snapshot |
| ! `post_store` plugins-effectcraft/apps/effectcraft-web/src/worker.rs:145 | 96 PR? Browser worker fill file |

### FC · 57 functions · 5 shared · 52 standalone
| Function and handoff | SINK1 routes in file order within function |
|---|---|
| ! `run_job` plugins-filmcraft/crates/ui-egui/src/frames.rs:1525 | 97 PV Program monitor CPU frame |
| ! `prepare_picture` plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:62 | 98 PV? Program monitor GPU draw |
| ! `playing_recent` plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:804 | 99 PV Program monitor warm playback stand-in |
| ! `show` plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:613 | 100 PV Source Monitor: nested / generated |
| ! `picture` plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:50 | 101 PV Trim A/B monitors |
| ! `frame` plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381 | 102 PV? Bin / icon thumbnail |
| ! `tile_frame` plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245 | 103 PV? Timeline clip thumbnail |
| `Services::write_file` plugins-filmcraft/crates/engine/src/lib.rs:205 | 104 PR Source still · 105 PR Export Frame / Program still · 122 PR? Export caption sidecar · 135 PR AAF/OMF processed clip WAV · 137 PR? AAF interchange payload · 138 PR? OMF interchange payload · 139 PR? FCP7 XML / FCPXML · 141 PR? OTIO export · 142 PR? Native selection project · 143 PR? Save as Template · 144 PR? ALE source log · 160 PR? Export Captions |
| ! `cli_render` plugins-filmcraft/apps/filmcraft-cli/src/main.rs:610 | 106 PR CLI still |
| ! `render_angle` plugins-filmcraft/crates/render/src/multicam.rs:73 | 107 PV Multicam grid |
| ! `each_pass` plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:317 | 108 PV? Edit Cameras thumbnails |
| ! `apply_match` plugins-filmcraft/crates/engine/src/color.rs:517 | 109 AR Apply Match from clip and reference |
| ! `frame_signal` plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82 | 110 PV? SDR scopes |
| ! `scope_signal_of` plugins-filmcraft/crates/engine/src/scopes.rs:33 | 111 PV HDR scopes |
| ! `render` plugins-filmcraft/crates/engine/src/previews.rs:704 | 112 KK Write rendered video preview |
| ! `frame` plugins-filmcraft/crates/engine/src/previews.rs:530 | 113 KK Read rendered video preview |
| ! `render_audio` plugins-filmcraft/crates/engine/src/previews.rs:813 | 114 KK Write rendered audio preview |
| ! `mix_layout` plugins-filmcraft/crates/engine/src/previews.rs:445 | 115 KK Read rendered audio preview |
| ! `transcode_with_file` plugins-filmcraft/crates/engine/src/proxies.rs:141 | 116 PR? Create Proxy |
| ! `attach_checked` plugins-filmcraft/crates/engine/src/proxies.rs:690 | 117 AR? Attach Proxy |
| `frame` plugins-filmcraft/crates/export/src/pipeline.rs:319 | 118 PR Export movie: CPU conversion · 120 PR? Export movie: direct GPU RGBA8 |
| ! `finish` plugins-filmcraft/crates/export/src/pipeline.rs:350 | 119 PR? Export movie: GPU float |
| ! `encode` plugins-filmcraft/crates/export/src/encoders.rs:443 | 121 KK? H.264 prepared plane substitution |
| `write_output` plugins-filmcraft/crates/export/src/output.rs:93 | 123 PR Export numbered frames · 124 PR Export GIF |
| `Out::finish_path` plugins-filmcraft/crates/export/src/output.rs:61 | 125 PR Export MXF file set · 131 PR Audio-only export · 167 PR MP3 audio export · 168 PR Quicktime or MP4 audio mux |
| ! `cli_export` plugins-filmcraft/apps/filmcraft-cli/src/main.rs:522 | 126 PR CLI movie/queue export |
| ! `start_audio` plugins-filmcraft/crates/ui-egui/src/app/playback.rs:217 | 127 PM Playback audio device |
| ! `scrub_grain` plugins-filmcraft/crates/ui-egui/src/scrub.rs:177 | 128 PM Scrub audio device |
| ! `start_source_audio` plugins-filmcraft/crates/ui-egui/src/source_playback.rs:274 | 129 PM Source audio device |
| ! `peaks_for` plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:238 | 130 PV? Timeline waveform |
| ! `clip_loudness` plugins-filmcraft/crates/engine/src/essential_sound.rs:289 | 132 AR Essential Sound loudness / analysis |
| ! `track` plugins-filmcraft/crates/engine/src/masks.rs:668 | 133 AR? Raw mask tracking |
| ! `normalize_mix` plugins-filmcraft/crates/engine/src/sequence_extras.rs:242 | 134 AR Normalize Mix Track |
| ! `mixdown` plugins-filmcraft/crates/engine/src/aaf_omf.rs:365 | 136 PR AAF/OMF video mixdown |
| ! `export_edl_per_track` plugins-filmcraft/crates/interchange/src/lib.rs:606 | 140 PR? EDL / per-track EDL |
| ! `execute` plugins-filmcraft/crates/engine/src/project_manager.rs:423 | 145 PR Project Manager: copy previews |
| `render_frame` plugins-filmcraft/crates/automation/src/server.rs:456 | 146 PR MCP app-mode Render Frame · 147 PR MCP headless Render Frame |
| ! `ui_screenshot` plugins-filmcraft/crates/automation/src/server.rs:582 | 148 PR Automation window screenshot |
| ! `decode` plugins-filmcraft/crates/media/src/still/pcraft.rs:17 | 149 KK? PhotoCraft footage |
| ! `preview_column` plugins-filmcraft/crates/ui-egui/src/panels/export_mode/preview.rs:132 | 150 PV Export mode preview |
| ! `scrub_mix` plugins-filmcraft/crates/ui-egui/src/source_playback.rs:63 | 151 PM Source monitor scrub device |
| ! `pump` plugins-filmcraft/apps/filmcraft-web/src/audio.rs:132 | 152 PM Browser AudioWorklet |
| ! `write_file` plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365 | 153 PR? Browser download / virtual writer |
| ! `flush` plugins-filmcraft/apps/filmcraft-web/src/host.rs:182 | 154 PR? Embedded web host file handoff |
| ! `tick` plugins-filmcraft/apps/filmcraft-web/src/recovery.rs:91 | 155 PS? Browser recovery snapshot |
| ! `start` plugins-filmcraft/apps/filmcraft-web/src/lib.rs:238 | 156 AS? Browser recovery adoption |
| ! `write_journal` plugins-filmcraft/crates/engine/src/autosave.rs:1243 | 157 PS? Desktop recovery journal |
| ! `load_candidate` plugins-filmcraft/crates/engine/src/autosave.rs:762 | 158 AS? Desktop recovery candidate |
| ! `restore_copy` plugins-filmcraft/crates/format/src/project_folder/recovery.rs:189 | 159 AS? Restore as Copy |
| ! `store` plugins-filmcraft/crates/engine/src/transcript_cache.rs:135 | 161 KK? Transcript cache |
| ! `store_analysis` plugins-filmcraft/crates/engine/src/stabilizer.rs:643 | 162 AR? Stabilizer analysis stored on clip |
| ! `source` plugins-filmcraft/crates/engine/src/media_pool.rs:1190 | 163 KK? Read source proxy |
| ! `write_png` plugins-filmcraft/crates/ui-egui/src/app/control.rs:205 | 164 PR Automation window screenshot file |
| ! `append` plugins-filmcraft/crates/export/src/mix_store.rs:66 | 165 KK Audio loudness prepass: temp PCM store |
| ! `read` plugins-filmcraft/crates/export/src/mix_store.rs:95 | 166 KK Audio loudness prepass: temp PCM reuse |
| ! `recent` plugins-filmcraft/crates/ui-egui/src/frames.rs:947 | 169 KK Program RAM frame cache |
| ! `request_sequence` plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:268 | 170 PV Nested sequence waveform |

### PC · 73 functions · 10 shared · 63 standalone
| Function and handoff | SINK1 routes in file order within function |
|---|---|
| ! `render_content_with` plugins-photocraft/crates/compose/src/content.rs:84 | 171 PV Canvas CPU |
| ! `sync` plugins-photocraft/crates/gpu/src/cells.rs:644 | 172 PV Canvas GPU |
| ! `render` plugins-photocraft/crates/ui-egui/src/panels/layers_tree.rs:1426 | 173 PV? Layers thumbnails |
| ! `render` plugins-photocraft/crates/ui-egui/src/app/thumbs.rs:33 | 174 PV? History thumbnails |
| ! `layer_m` plugins-photocraft/crates/format/src/convert.rs:188 | 175 PS Native save: smart cache |
| `export_stages_with_renderer` plugins-photocraft/crates/io/src/lib.rs:1439 | 176 PS Native save: thumbnail · 177 PS Native save: composite preview · 178 PS Native save: full composite · 179 PR? Flat image export · 183 PR? Layered TIFF |
| ! `stream_png_with_renderer` plugins-photocraft/crates/io/src/flat.rs:2326 | 180 PR? Streamed PNG |
| ! `emit` plugins-photocraft/crates/io/src/psd_export.rs:1256 | 181 PR PSD/PSB smart layer pixels |
| ! `filter_fx` plugins-photocraft/crates/io/src/smart_map/export.rs:369 | 182 PR? PSD/PSB smart filter descriptor |
| ! `pixels` plugins-photocraft/crates/io/src/ora.rs:602 | 184 PR OpenRaster layer PNGs |
| `export` plugins-photocraft/crates/io/src/ora.rs:685 | 185 PR OpenRaster merged image · 186 PR OpenRaster thumbnail |
| ! `export_with_icc` plugins-photocraft/crates/io/src/pdf.rs:317 | 187 PR? PDF export |
| `write_file` plugins-photocraft/crates/engine-core/src/cmd/file_cmds/paths.rs:44 | 188 PR? Batch and droplets · 190 PR? Export Data Sets as Files · 191 PR? Layers to Files · 192 PR? Artboards to Files · 193 PR? Artboards to Files: web-format encoder · 194 PR? Artboards to PDF · 195 PR? Quick Export · 196 PR? Save for Web · 197 PR? Share · 198 PR? Generate Image Assets · 199 PR? Render Video: GIF · 200 PR? Render Video: image sequence · 203 PR? Export Color Lookup Tables · 230 PR? Export Smart Object Contents · 235 PR? Layer Export As (command) · 256 PR? Print to PDF |
| ! `run_processor_formats_with` plugins-photocraft/crates/engine-core/src/cmd/file_cmds/processing.rs:451 | 189 PR? Image Processor |
| `render_and_spool` plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1199 | 201 PR? Print / Print One Copy · 271 PR? Native Windows print · 272 PR? PDF print spool |
| ! `contact_sheet` plugins-photocraft/crates/engine-core/src/cmd/automate_cmds.rs:1029 | 202 AR? Contact Sheet II |
| `plan_copy` plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:467 | 204 PR? Copy Merged · 205 PR? Copy Layer |
| ! `set_os_clipboard_image` plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:171 | 206 PR? OS clipboard image mirror |
| ! `new_from_clipboard` plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:916 | 207 AR? New from Clipboard |
| ! `stamp_visible` plugins-photocraft/crates/engine-paint/src/cmd/stamp_cmds.rs:80 | 208 AR? Stamp Visible |
| ! `stamp_down` plugins-photocraft/crates/engine-paint/src/cmd/stamp_cmds.rs:89 | 209 AR? Stamp Down |
| ! `merge_down` plugins-photocraft/crates/engine-core/src/cmd/ops.rs:241 | 210 AR? Merge Down |
| ! `merge_visible` plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:969 | 211 AR? Merge Visible |
| ! `merge_layers` plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:341 | 212 AR? Merge Layers |
| ! `merging` plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:354 | 213 AR Flatten Image |
| ! `rasterize_content` plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1084 | 214 AR Rasterize Smart Object |
| ! `prepare_profile_smart_layers` plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:1725 | 215 AR Convert to Profile: rasterize placed |
| ! `flatten_for_conversion` plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:1738 | 216 AR? Flatten for mode or profile |
| ! `sample_color_at` plugins-photocraft/crates/engine-core/src/cmd/sample_cmds.rs:203 | 217 PV? Eyedropper / sampler |
| ! `apply_image` plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:47 | 218 AR? Apply Image |
| ! `calculations` plugins-photocraft/crates/engine-core/src/cmd/channel_cmds/calc.rs:195 | 219 AR? Calculations |
| ! `apply` plugins-photocraft/crates/engine-paint/src/cmd/brush_cmds/mixer_live.rs:104 | 220 AR? Mixer Brush |
| ! `gray_values` plugins-photocraft/crates/engine-core/src/cmd/analysis_cmds.rs:808 | 221 PV? Image analysis |
| ! `sample_rgba8` plugins-photocraft/crates/engine-core/src/cmd/selection_cmds.rs:144 | 222 AR? Composite-based selection |
| ! `render_vibrance_backdrop` plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:1432 | 223 AR? Vibrance backdrop |
| ! `render_smart_contents` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315 | 224 AR? Convert to Smart Object |
| ! `via_copy` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:430 | 225 AR? New Smart Object via Copy |
| ! `commit_child` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:374 | 226 AR? Save edited smart contents to parent |
| ! `apply_link_stamps` plugins-photocraft/crates/engine-core/src/link_watch.rs:231 | 227 AR? Linked file refresh |
| ! `refresh_layer_in` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:706 | 228 KK Smart layer refresh |
| ! `render_in_with_source` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:644 | 229 KK Smart Filter stage cache |
| ! `package` plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1695 | 231 PR? Package linked media |
| `write_export_file` plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:1464 | 232 PR? File Export As · 234 PR? File Export As: multiple scales |
| ! `preview_sync` plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:957 | 233 PV? File Export As: preview |
| ! `write_layer_file` plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:1564 | 236 PR? Layer Export As (dialog) |
| ! `write_quick_pngs` plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:540 | 237 PR? Quick Export Layer PNG (UI) |
| `convert_to_layers` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:284 | 238 AR? Convert to Layers: retain Filters · 239 AR? Convert to Layers: preserve children |
| ! `paste_layers` plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:769 | 240 AR? Paste copied smart layer |
| ! `preview_document_for_target` plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:2085 | 241 PV? Filter dialog preview |
| ! `land_copies` plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:580 | 242 AR? Copy or drag layer to another document |
| ! `duplicate_to_new_document` plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:682 | 243 AR? Duplicate Layer to New Document |
| ! `undo_step` plugins-photocraft/crates/engine-core/src/session/history.rs:66 | 244 AS? Undo / Redo cached snapshot |
| ! `worker` plugins-photocraft/crates/format/src/autosave.rs:223 | 245 PS? Autosave snapshot |
| ! `recover` plugins-photocraft/crates/format/src/autosave.rs:435 | 246 AS? Crash recovery restore |
| ! `flattened_source` plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:222 | 247 KK Nested linked PSD or native source |
| `render_preview` plugins-photocraft/crates/automation/src/server.rs:1050 | 248 PR? Automation render preview · 261 PR? MCP app-mode Preview |
| ! `write_render` plugins-photocraft/crates/automation/src/headless.rs:538 | 249 PR? Automation render preview to file |
| `save` plugins-photocraft/crates/automation/src/headless.rs:436 | 250 PR? Automation Save / Export · 254 PR? CLI run then save · 255 PR? CLI batch |
| `finish_captures` plugins-photocraft/crates/ui-egui/src/app/control.rs:83 | 251 PR? Automation screenshot reply · 252 PR? Automation screenshot file |
| ! `convert` plugins-photocraft/apps/photocraft-cli/src/document.rs:62 | 253 PR? CLI convert |
| ! `print` plugins-photocraft/apps/photocraft/src/print_portal.rs:36 | 257 PR? Print portal staged PDF |
| ! `dialog` plugins-photocraft/apps/photocraft/src/print_portal.rs:115 | 258 PR? Print portal spool handoff |
| ! `build_package` plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1866 | 259 PR? Package relinked document |
| ! `flatten_all_effects` plugins-photocraft/crates/engine-core/src/cmd/file_cmds/processing.rs:640 | 260 AR Flatten All Layer Effects |
| ! `crop_to` plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:679 | 262 AR Export As area precompose |
| ! `run` plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:140 | 263 AR Direct plugin filter Apply |
| ! `write_encoded_atomic` plugins-photocraft/apps/photocraft/src/services.rs:120 | 264 PR? Save PSD/PSB streamed model |
| ! `picture` plugins-photocraft/crates/ui-egui/src/dialogs/file_ui/print.rs:566 | 265 PV Print dialog thumbnail |
| ! `store` plugins-photocraft/crates/compose/src/prefix.rs:247 | 266 KK Composition prefix cache put |
| ! `lookup` plugins-photocraft/crates/compose/src/prefix.rs:228 | 267 KK Composition prefix cache hit |
| ! `stamp_selected` plugins-photocraft/crates/engine-paint/src/cmd/stamp_cmds.rs:151 | 268 AR Stamp selected layers |
| ! `render_video` plugins-photocraft/crates/automation/src/headless.rs:720 | 269 PR? Headless automation Render Video |
| ! `merge_group` plugins-photocraft/crates/engine-core/src/cmd/ops.rs:291 | 270 AR Merge Group |

## R40 replay under the proposed API

- **Rasterize and Convert to Layers.** Remove raw smart access at plugins-photocraft/crates/doc/src/lib.rs:882.
  Resolve A before reading the layer, child composite or stage. A revoked resident cache fails. A miss requires
  the same authorized pin. Replace the ignored refresh and take at
  plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085 and the bake at
  plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:216 with A. A failed bake must abort
  before the child fallback at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:284.
  Swap all selected layers together. No raster exists for later ORA export on failure. Closed by design.
- **ID replacement.** Record the selected pin at plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:113.
  Remove executable lookup by ID at plugins-photocraft/crates/plugins/src/registry.rs:34. Require the resolved
  binding at plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:167, EC slot dispatch and FC planning.
  Pin recorded actions too. B cannot run for A. Unpinned legacy records require explicit rebinding. Closed by design.
- **Skip and fallback.** Missing EC slot or failed run, unknown required FC insert and PC rerun failure terminate
  that branch. No earlier buffer, empty sample or transparent substitute counts. Retry CPU only as a fresh
  approved plan with its own evidence. Reconcile before cache insert and final P or A. Closed if all native
  paths propagate failure, including audio and plugins-effectcraft/crates/expr/src/sample.rs:128.
- **Request as output.** FC exact hits return the stored emission. Nearest earlier keeps its actual identity
  (plugins-filmcraft/crates/codecs/src/gop.rs:1097). Correlate submission at
  plugins-filmcraft/crates/platform/src/videotoolbox.rs:316 with actual callback timing. Reject missing EC PTS
  and unproved stand-ins at plugins-effectcraft/crates/media/src/craft_source.rs:2056. Only D40 Emitted may
  enter the check. A mismatched row fails before K. Open until native issuers prove actual identity.

## Ordered patches

My count is 15 editor patches, 5 per editor, 9 plain hardening (H). Land H independently before kit work.
Then integrate the shared Checked API and migrate all listed sites by gate. Last patch per editor closes access.

| Order | Owner | Size | Blocks |
|---|---|---|---|
| EC a H | plugins-effectcraft/crates/media/src/craft_source.rs:2512 | medium | Invented timestamps and stand-ins |
| EC b H | plugins-effectcraft/crates/effects/src/plugin.rs:707 | large | Absent slot, return-before at line 728, skipped lookup at plugins-effectcraft/crates/render/src/pipeline.rs:914 and swallowed analysis errors |
| EC c H | plugins-effectcraft/crates/export/src/out.rs:38 | large | Early file creation, partial modules and false success |
| EC d | plugins-effectcraft/crates/ui-egui/src/frames.rs:2156 | large | Resolve pins before disk and slots, K for RAM, disk, worker, proxy and solve |
| EC e | plugins-effectcraft/crates/engine/src/render_queue.rs:945 | large | A for imports and edits, P for all devices, views, files and bridges |
| FC a H | plugins-filmcraft/crates/platform/src/videotoolbox.rs:127 | medium | Submitted time substituted at line 136 and request-derived hits at plugins-filmcraft/crates/codecs/src/gop.rs:992 |
| FC b H | plugins-filmcraft/crates/render/src/effects.rs:508 | large | Missing inserts, DSP omissions, transparent upload at plugins-filmcraft/crates/gpu/src/lib.rs:674 and unchecked retry at plugins-filmcraft/crates/export/src/pipeline.rs:319 |
| FC c H | plugins-filmcraft/crates/export/src/output.rs:61 | large | Truncation, early sidecars and partial MXF |
| FC d | plugins-filmcraft/crates/engine/src/previews.rs:530 | large | Plan pinned occurrences, K for segments, RAM, prepared planes and PCM |
| FC e | plugins-filmcraft/crates/engine/src/lib.rs:205 | large | P for monitor, devices, browser, exports and automation, A for edits and restore |
| PC a H | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:255 | medium | Failed plugin treated as unknown and cached at line 644 |
| PC b H | plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085 | medium | Ignored refresh, empty raster and failed retain becoming discard |
| PC c H | plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:1417 | large | Partial scale sets and lost precompose failures |
| PC d | plugins-photocraft/crates/doc/src/lib.rs:882 | large | Pin resolution and K for private smart, prefix and child caches including plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384 |
| PC e | plugins-photocraft/crates/io/src/lib.rs:1395 | large | P for UI, codecs, CLI, automation and print, A before any conversion, paste or edit |

## Regression fixtures proposed, count 12

| Route | Injection | Required observation |
|---|---|---|
| All P/A/K public APIs | Raw bytes, forged Checked, retained borrow or wrong target | Construction, extraction and escape fail compilation. Dynamic target mismatch refuses before write |
| PC Rasterize → ORA | Revoke A with warm and purged caches | No raster, undo entry or ORA output |
| PC Convert to Layers | B replaces A, retain on single child and multiple children | No B calls, no child fallback, original layers intact |
| PC Export As and print portal | Linked grandchild changed, then staged PDF replaced | No scale files or Print call |
| PC save and restore | Missing A with historical composite | Pins survive, current previews absent, restored cache cannot seed PSD |
| EC viewer and capture | Slot fails after good frame, then revoke | Badged hold, capture refuses, revocation clears view |
| EC queue → proxy/import | Old overflow member and failed last module | No skip credit, replacement, import or success status |
| EC scene detection | Missing PTS or missing frame | No default signature, cuts or cache insert |
| FC GOP and VideoToolbox | Wrong cached row or reordered callback with contradictory timing | No exact hit or admitted frame |
| FC movie and captions | GPU unavailable, substitute transparent or swap equal-size planes | No mux acceptance, caption or final file |
| FC playback and audio export | Missing insert on live and offline mix | Marked silence live, no PCM reuse or MP3 |
| Browser worker and download | Revoke between enqueue and receipt | No cache hit, downloadable bytes or success reply |

## Author and owner

Zero new SDK concepts by my count. The host reports route, occurrence, expected build, failure reason and remedy
in the UI and structured job error. Example — “Export stopped at Sky / Glow. Restore the pinned build or
explicitly bypass Glow.” Do not retry under another build.

- Permit historical display after revocation? Recommend clearing immediately.
- Allow incomplete file sets on destinations without atomic group publication? Recommend refusal.
- Auto-bind legacy ID-only records? Recommend explicit user selection with a new recorded pin.

I checked pins and read source and selected passages of the supplied drafts and reviews. No build or fixture ran.
I did not prove all dynamic call chains, device timing, browser callbacks, atomic filesystem support or issuer
correctness. No claim beyond the census, including external video output, outbound OS drag or LUT contribution.
