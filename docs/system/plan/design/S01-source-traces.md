# S01 · Seven source traces for open design questions

> **Integrator note (Fable, 15 December 2026).** Task ST1 (Sol 6.2 High, Archbox), written 07:27 UTC. Seven bounded
> source traces the chapters left open. One toolkit blob and several craft-libs contents were not available on that
> machine, and it says where. Checked on receipt: no private paths, line lengths, links. Each trace feeds an existing
> register row; none is a design. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · Task ST1. EffectCraft (EC) `212e73e0a0af`, FilmCraft (FC) `9a5b06ca4b9f`, and PhotoCraft (PC)
`f488dbacd4bb`. This is source reading only; independent of the design chapters at `946c1c9d15de`.
Editor citations use these Git trees. The scheduling trace describes native desktop unless stated otherwise.

## 1. Generated media

EC already publishes generated PNG sequences beside a saved project and attaches them as normal footage.  
FC already writes generated stills and WAVs to a selected or project-related folder and explicitly imports them.

- **EffectCraft.** Content-Aware Fill defaults to `Fill/<sanitized-layer>_Fill_<n>/fill_<00000>.png` beside the saved
  project, or a temp `effectcraft-fill` root before save. It accepts a caller folder. Partial outputs are cleaned on
  failure. Successful work keeps its files, fills `Footage.path` and `Footage.sequence`, adds a Fill bin item, then
  places a layer above the source. This registration is what gives the files a project identity.
  `plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:139,341,521,647`.
- Queue outputs expand the composition/project/frame template and format extension. Relative outputs use the export
  preference, then the project folder, then the unsaved default. Still/movie proxy creation queues a reduced render with
  Set Proxy. On success the queue can attach the proxy, import the file/sequence, or import and replace comp uses. Save
  Frame PNG takes a path and only writes it. Solid items and text layers are stored in the project. Freeze Frame sets
  time remapping. Roto Freeze stores mattes in effect state. None of those three operations needs a new media file.
  `plugins-effectcraft/crates/engine/src/render_queue.rs:557,945`,
  `plugins-effectcraft/crates/engine/src/cmd/proxy.rs:146`,
  `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273`,
  `plugins-effectcraft/crates/engine/src/cmd/layer/create.rs:115`,
  `plugins-effectcraft/crates/engine/src/cmd/layer_time.rs:185`,
  `plugins-effectcraft/crates/engine/src/analysis/roto.rs:959`.
- Save serializes the project and its references. Collect copies listed primary footage/sequence files into `(Footage)`,
  rewrites a project copy and writes an `.ecproj` at the destination. The loop skips proxy-only references. Consolidate
  rewires duplicate-file items and drops those items. Replace/relink re-probes and updates existing records, including
  sequence matching where applicable. Project Delete removes items and dependent layers. The delete edit leaves media
  files on disk. Watch Folder is a separate explicit import route.
  `plugins-effectcraft/crates/engine/src/cmd/file.rs:113`,
  `plugins-effectcraft/crates/engine/src/cmd/file_more.rs:331,429,1117`,
  `plugins-effectcraft/crates/engine/src/cmd/relink_moved.rs:200`,
  `plugins-effectcraft/crates/engine/src/cmd/project_items.rs:189`,
  `plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:112`.
- A native recording writer is **not determinable**. `git grep -niE
  'recordAudio|audio.record|voice.over|microphone|capture_audio|cpal::.*Input' HEAD -- apps crates` found no capture
  writer.

- **FilmCraft.** Voice-over chooses an explicit `dir`, then trusted captured-media scratch, then the project parent,
  then a named subdirectory under the preferences or private temp root. `unique_wav_path` avoids item names and files.
  Stop writes numbered WAV and imports/places it in one undo step. Narration shares the destination and WAV helpers.
  Pasted PNG uses the same policy and `Pasted Image <n>.png`, then explicit import and optional placement.
  `plugins-filmcraft/crates/engine/src/voiceover.rs:407,507`, `plugins-filmcraft/crates/engine/src/narration.rs:203`,
  `plugins-filmcraft/crates/engine/src/paste_media.rs:19,68`.
- Movie export uses the chosen path or a sanitized sequence name and extension in the default export directory (project
  parent when saved). Export Frame writes the chosen or numbered `<name>.StillNNN.<ext>` beside the project, and imports
  only when requested. Proxy
  create reserves `<stem>_Proxy[<collision suffix>].<ext>` in an explicit/trusted captured folder or the source's
  `Proxies` subfolder. Verified attach updates the existing item's `proxy` and provenance. Native previews live in
  `FilmCraft Previews/<project stem>` with content-keyed names and a distinct cache/temp folder for untitled projects.
  Save can move previews to the saved location. Preview lookup is by segment, never by media-bin membership.
  `plugins-filmcraft/crates/engine/src/export_tools.rs:433,489`, `plugins-filmcraft/crates/engine/src/keyboard.rs:624`,
  `plugins-filmcraft/crates/engine/src/proxies.rs:690,725`, `plugins-filmcraft/crates/engine/src/previews.rs:297,610`,
  `plugins-filmcraft/crates/engine/src/lib.rs:1058`.
- A file-backed pool item has `MediaRef::File` and a separate optional proxy. Save rewrites paths relative to the
  destination where possible and keeps absolute fallbacks. Collect copies referenced files and optionally validated
  proxies/previews. Consolidate transcodes used time ranges with handles, shifts source times, and rewrites references
  in the new project. Relink opens and checks the candidate, then updates an existing item. Remove/clear drops project
  items. Make Offline can also delete an explicitly requested regular file whose recorded identity still matches. A
  stray file in a destination folder has no project item until imported.
  `plugins-filmcraft/crates/engine/src/doc_path.rs:132`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:183,336`,
  `plugins-filmcraft/crates/engine/src/relink.rs:541,712`, `plugins-filmcraft/crates/engine/src/clip_ops/common.rs:185`.
- Bars and tone, black, and color mattes use `MediaRef::Generator`; titles are graphic layers in graphic clips. Frame
  Hold edits clip timing or splits the clip. These cases store parameters and timing in the project.
  `plugins-filmcraft/crates/engine/src/commands.rs:1334,1967`, `plugins-filmcraft/crates/engine/src/graphics.rs:1027`,
  `plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:90`.

**Design consequence** — Publish to durable host-owned paths, then register ordinary project media in one edit.

## 2. Media-read gate

Each editor opens document assets through several independent paths.  
Decode, probes, scans, resource loads, and cache hits need an authorization boundary before they diverge.

- **EffectCraft.** Import/replace/sequence probes go via the `Importer` and its host media probe. Relink and
  watch-folder enumerate directories before probing. Reload also reads layered PSD and external-data bytes through
  `Services`. `plugins-effectcraft/crates/engine/src/cmd/file.rs:372`, `plugins-effectcraft/crates/host/src/lib.rs:21`,
  `plugins-effectcraft/crates/engine/src/footage/sequence.rs:254`,
  `plugins-effectcraft/crates/engine/src/cmd/relink.rs:27`,
  `plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:32`,
  `plugins-effectcraft/crates/engine/src/footage/footage_reload.rs:173`.
- Render and project thumbnail use the footage provider/pool. The pool opens streaming readers, bounded stills,
  proxies/sequences and conformed audio. Waveform and browser thumbnails add separate consumers and cache paths.
  Localizer copies and EXR decode may also open an original or localized file directly.
  `plugins-effectcraft/crates/engine/src/session/render.rs:87`,
  `plugins-effectcraft/crates/media/src/pool.rs:1171,1252,1276`, `plugins-effectcraft/crates/media/src/stream.rs:99`,
  `plugins-effectcraft/crates/media/src/exr_read.rs:146`, `plugins-effectcraft/crates/media/src/localize.rs:581`,
  `plugins-effectcraft/crates/ui-egui/src/panels/waveform.rs:87`,
  `plugins-effectcraft/crates/ui-egui/src/panels/media_panels.rs:31`.
- Text has independent font enumeration and face-byte opens. LUTs have independent file/cache loaders for utility color
  and OCIO, with GPU effects also using the utility loader. Relink, Collect and watcher metadata are separate path uses
  and should receive their own authority if exposed. `plugins-effectcraft/crates/text/src/fonts.rs:121,219`,
  `plugins-effectcraft/crates/effects/src/utility.rs:446`, `plugins-effectcraft/crates/effects/src/ocio/lut.rs:226`,
  `plugins-effectcraft/crates/gpu/src/fx_color.rs:180`, `plugins-effectcraft/crates/engine/src/cmd/file_more.rs:489`.

- **FilmCraft.** Provider/MediaPool resolves stored paths for video, audio, proxy, and render sources. `Input::open`
  opens a shared `Services::reader` or whole-file bytes. This covers recorded reads and normal opens, but `probe_file`,
  image-sequence frame reads and span-reader paths can use services directly. The standalone media opener also reads
  from the filesystem. Monitor thumbnails consume the frame server, waveforms use their own peak requests, and cached
  media can reach both without another open. `plugins-filmcraft/crates/engine/src/media_pool.rs:109,328,736,764,1032`,
  `plugins-filmcraft/crates/media/src/lib.rs:382`, `plugins-filmcraft/crates/ui-egui/src/app/textures.rs:88`,
  `plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:553`.
- Other boundary points are relink identity/probe and recursive scan, browser listing/probe, ingest's direct file copy,
  project-manager copy, caption-file import, font enumeration/face loading and LUT import. Imported LUT text becomes
  project data and the render LUT cache parses it without reopening the original.
  `plugins-filmcraft/crates/engine/src/relink.rs:261,642`,
  `plugins-filmcraft/crates/engine/src/media_browser.rs:936,1104`, `plugins-filmcraft/crates/engine/src/proxies.rs:783`,
  `plugins-filmcraft/crates/engine/src/project_manager.rs:365`, `plugins-filmcraft/crates/engine/src/captions.rs:63`,
  `plugins-filmcraft/crates/text/src/fonts.rs:238,295`, `plugins-filmcraft/crates/engine/src/color.rs:88`,
  `plugins-filmcraft/crates/render/src/luts.rs:142`.

- **PhotoCraft.** Open/place/batch use file-command byte reads or claimed native/streaming import. Probe includes
  independently opened bounded EXIF headers, RAW sidecars and video layers' bounded source reads. Recent-file thumbnails
  have a bounded preview path, while Layers thumbnails derive from resident document pixels. Linked smart-object source,
  Edit Contents, and link watching/relinking have their own document-relative path resolution and reload routes.
  `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/paths.rs:18`,
  `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/place_steps.rs:143`,
  `plugins-photocraft/crates/io/src/lib.rs:915`, `plugins-photocraft/crates/engine-core/src/cmd/photo_cmds.rs:294`,
  `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/raw_open.rs:30`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:436`,
  `plugins-photocraft/crates/ui-egui/src/home_recent_ui.rs:360`,
  `plugins-photocraft/crates/ui-egui/src/panels/layers_panel_ui.rs:106`,
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:17`,
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:242`,
  `plugins-photocraft/crates/engine-core/src/link_watch.rs:47`.
- Additional readers include SVG external assets and fonts, the text font collection, the Color Lookup filesystem
  list/loader, patterns and data-set imports. Color Lookup embeds the table in the layer.
  `plugins-photocraft/crates/io/src/svg.rs:108,214`, `plugins-photocraft/crates/text/src/fonts.rs:361`,
  `plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds.rs:110,332,358`,
  `plugins-photocraft/crates/engine-core/src/cmd/pattern_cmds.rs:365`,
  `plugins-photocraft/crates/engine-core/src/cmd/variables_cmds.rs:227`.
- A document-media waveform file opener is **not determinable**. Searched `git grep -niE
  'waveform|cpal|AudioDevice|build_output_stream' HEAD -- apps crates` and followed `video_cmds.rs` input and render
  paths. The cited video path reads footage and emits stills.

**Design consequence** — Authorize document item and asset handles before provider, cache or reader dispatch.

## 3. PhotoCraft clipboard

Native services read images, file lists and text, and write RGBA images. Egui also handles text copy/paste.  
Engine dispatch accesses the session clipboard. UI commands also reach the OS clipboard through several paths.

- **System reads and writes.** `import_os_clipboard` reads raster content, tracks its signature and imports it into the
  session `Clip`. It clears a stale imported mirror. `import_os_svg_clipboard` imports an SVG source for Paste As;
  `os_svg_now` reads SVG identity during image import. Desktop `clipboard_image` tries advertised file-list images,
  native bitmap and text-derived image input. Platform readers include Wayland and Windows EMF.
  `plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:37,104,190`,
  `plugins-photocraft/apps/photocraft/src/services.rs:535,614,628,1123`,
  `plugins-photocraft/apps/photocraft/src/services/corel_clipboard.rs:6`.
- `export_os_clipboard` reads the session surface, converts it to straight RGBA8 and writes via `set_os_clipboard_image`
  and the arboard service. Large copies convert on a worker and `poll_os_clipboard_export` writes the result if current.
  Successful Copy/Cut/Copy Merged and the completed Copy job trigger this when Export Clipboard is enabled.
  `plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:115,150,171`,
  `plugins-photocraft/apps/photocraft/src/services.rs:1110`,
  `plugins-photocraft/crates/ui-egui/src/app/commands.rs:514`, `plugins-photocraft/crates/ui-egui/src/jobs_ui.rs:805`.
- `services_text_reader` and `type_edit_clipboard_text` read/translate paste text. Shortcut handling also consumes egui
  Copy, Cut, Paste and PasteImage events. Menu and control text paste can enter before the ordinary engine edit route.
  Image import is also called by New Document sizing, menu paste handling and path-component paste.
  `plugins-photocraft/crates/ui-egui/src/input/shortcuts.rs:18,170`,
  `plugins-photocraft/crates/ui-egui/src/menus/invoke.rs:785,1121`,
  `plugins-photocraft/crates/ui-egui/src/control/dispatch.rs:1436`,
  `plugins-photocraft/crates/ui-egui/src/app/files.rs:926`,
  `plugins-photocraft/crates/ui-egui/src/tools/path_components.rs:284`,
  `plugins-photocraft/apps/photocraft/src/services.rs:1160`.
- Egui `copy_text` is used for Layer CSS/SVG, canvas-menu text, system info and panel registry copy. App calls establish
  the intent. The complete platform text-widget bridge is **not determinable** from the checked app source. Searched
  `git grep -nIE 'copy_text|copy_image|Event::(Paste|Copy|Cut)|clipboard_(get|set)'` in `apps crates` and tried
  `ls-tree`/local blob lookup at the pinned egui tree. Its egui-winit `lib.rs` blob
  `c78574fbec8b060a57bab596a7a61f5f13be3ae7` was absent from the inspected egui object store.
  `plugins-photocraft/crates/ui-egui/src/menus/invoke.rs:235`,
  `plugins-photocraft/crates/ui-egui/src/canvas/canvas_tool_menu.rs:2234`,
  `plugins-photocraft/crates/ui-egui/src/dialogs/credits.rs:128`,
  `plugins-photocraft/crates/ui-egui/src/panels/registry.rs:307`.

- **Internal reads and writes.** `copy`/`copy_now`/`plan_copy` and Copy/Cut result adoption set the session clip
  (pixels, editable layers, paths/shapes or SVG source, bounds, source selection and artboard context). `copy_mask` sets
  a mask clip. `paste`, `paste_to_target`, `new_from_clipboard`, `paste_into`/outside and Vector Paste read it.
  Vanishing Point can read its pixel surface. Purge size inspects it and purge clears the clip, style and paths.
  `plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:372,412,584,676,860,895`,
  `plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:423`,
  `plugins-photocraft/crates/engine-core/src/cmd/vector_clipboard.rs:194`,
  `plugins-photocraft/crates/engine-core/src/cmd/vp_cmds.rs:246`,
  `plugins-photocraft/crates/ui-egui/src/dialogs/vp_ui.rs:544`,
  `plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/purge.rs:17,41`.
- `channel_clip::{copy,paste,copy_colors,paste_colors}` share the clip for channel/coverage or color pixels. Copy/Paste
  Layer Style has its own style slot. Shape copy and paste have fill and stroke slots. Path
  `copy_components`/`paste_components` use a revision-tracked subpath slot with a pixel-clipboard override. Styled Type
  keeps text, style runs and character styles in the UI and matches against pasted plain text.
  `plugins-photocraft/crates/engine-core/src/channel_clip.rs:35,96,156,206`,
  `plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1347,1380`,
  `plugins-photocraft/crates/engine-core/src/cmd/vector_cmds/shape.rs:63`,
  `plugins-photocraft/crates/engine-vector/src/cmd/path_component_clipboard.rs:43,77`,
  `plugins-photocraft/crates/ui-egui/src/tools/type_tool/insertion_style.rs:201`.
- Direct `Session::execute` can run internal Edit commands without UI import/export. Conversely, app paste reads native
  data before engine dispatch, and focused type paste can run via shortcut, menu or control. Control's ordinary command
  authorization and these concrete clipboard reads are distinct decisions.
  `plugins-photocraft/crates/engine-core/src/session/execute.rs:14`,
  `plugins-photocraft/crates/ui-egui/src/app/commands.rs:243`,
  `plugins-photocraft/crates/ui-egui/src/menus/invoke.rs:545`,
  `plugins-photocraft/crates/ui-egui/src/control/dispatch.rs:203,1436`.

**Design consequence** — Require clipboard authority at both the OS bridge and internal clip access, including aliases.

## 4. FilmCraft mutation gate and undo

Command execution, job writeback, history and direct project writes all publish changes.  
FilmCraft has merged gestures and single-step edit groups. A universal gate requires a new publication seam.

- `execute` resolves/enables a spec, polls certain finished jobs at outer entry and invokes `spec.run`. UI menu,
  control, native startup, web, CLI and headless automation converge on some uses of this method. Nested engine calls go
  through it again. Graphics dispatch and keyboard marker-color dispatch also invoke spec functions directly.
  `plugins-filmcraft/crates/engine/src/lib.rs:1098,1156`, `plugins-filmcraft/crates/engine/src/graphics.rs:842,867`,
  `plugins-filmcraft/crates/engine/src/marker_color_commands.rs:92`.
- Undoable project edits replace the project through `edit_with_display_flag` or `edit_merged`. `edit_sequence_as`
  delegates to those paths. History panel Undo/Redo and value editor Cancel call history restoration directly. Undo,
  redo, revert-to-mark and group rollback swap in snapshots.
  `plugins-filmcraft/crates/engine/src/lib.rs:1322,1352,1447,1467,1499,1562`,
  `plugins-filmcraft/crates/ui-egui/src/panels/misc.rs:103`, `plugins-filmcraft/crates/ui-egui/src/value_edit.rs:54`.
  The public `Session.project` field itself permits direct writes. `plugins-filmcraft/crates/engine/src/lib.rs:625`.
- The UI polls `poll_persistence` (proxy/ingest, mask, scene detection, stabilizer, rereads, transcript and export
  queue) and media scanning. Those jobs have separate writeback paths. Media watcher updates items in place,
  stabilization can directly publish a project, graphic-template metadata can mutate in place, trim drag restores a
  baseline while previewing/settling, and multicam applies recorded switches with merged edits. Project
  new/open/recover/close and save bookkeeping can replace or mutate the project independently of the standard edit seam,
  even where their command wrapper normally enters `execute`. `plugins-filmcraft/crates/ui-egui/src/app.rs:366`,
  `plugins-filmcraft/crates/ui-egui/src/app/frame.rs:22`, `plugins-filmcraft/crates/engine/src/lib.rs:983`,
  `plugins-filmcraft/crates/engine/src/media_watch.rs:423,691`, `plugins-filmcraft/crates/engine/src/masks.rs:758`,
  `plugins-filmcraft/crates/engine/src/stabilizer.rs:560`, `plugins-filmcraft/crates/engine/src/transcript.rs:1199`,
  `plugins-filmcraft/crates/engine/src/graphic_templates.rs:1052`, `plugins-filmcraft/crates/engine/src/trim.rs:602`,
  `plugins-filmcraft/crates/engine/src/multicam.rs:963`, `plugins-filmcraft/crates/engine/src/commands.rs:5812,5904`,
  `plugins-filmcraft/crates/engine/src/clip_ops/file.rs:232`,
  `plugins-filmcraft/crates/engine/src/project_tools.rs:732`.
- `edit_group` checkpoints project/state/history and rolls back on error or panic. `one_undo_step` folds many edits into
  one snapshot and keeps partial successes. `one_undo_step_or_none` rolls back a returned error. `edit_merged` coalesces
  consecutive same-label/same-key edits; `revert_to` can withdraw a gesture. Grouping affects in-memory history. File
  side effects have their own lifetime, as the voice-over write shows.
  `plugins-filmcraft/crates/engine/src/lib.rs:1350,1372,1405,1427`,
  `plugins-filmcraft/crates/engine/src/voiceover.rs:513`.

**Direct production call-site index**

Join each group prefix and file name for the citation; commas list additional lines in the same file. The search was
`git grep -nIE '([.]execute[(]|Session::execute)' HEAD -- apps crates`, with test-only blocks and unrelated `execute`
methods filtered. The mutation search also checked `spec.run`, `Arc::make_mut`, `project =`, `mem::replace`,
`edit(_merged|_sequence_as)?`, `undo`, `redo` and `revert_to`.

```text
plugins-filmcraft/apps/
filmcraft-cli/src/main.rs:202,206,225 filmcraft-web/src/import.rs:98,176,256 filmcraft-web/src/lib.rs:238,247
filmcraft/src/main.rs:621,627,640
plugins-filmcraft/crates/automation/src/
server.rs:278
plugins-filmcraft/crates/engine/src/
captions.rs:702 clip_ops.rs:109 color.rs:221 commands.rs:1251,1283,2040,3402,3403,3407,3411,3508,4797 graphics.rs:915
keyboard.rs:134,681,797 lib.rs:1084 marker_find.rs:175,176,194 media_browser.rs:650,744,809 narration.rs:258
paste_media.rs:73,92,122 project_tools.rs:88,89,113,126,1443 script_commands.rs:1020,1021 sequence_extras.rs:204,276
source_monitor.rs:131,168,178,187,258,260 transcript_search.rs:350,351 trim.rs:270,450
plugins-filmcraft/crates/ui-egui/src/
app/files.rs:52,74,157,176,238 app/frame.rs:171 app/input.rs:126 app/keys.rs:25 app/playback.rs:77,151
control.rs:669 dock_ui.rs:497 menus.rs:368,587,870,1093,1182,1425,1533 sequence_tabs.rs:48,60,70
source_playback.rs:163,357,376,391 value_edit.rs:33
plugins-filmcraft/crates/ui-egui/src/panels/
audio_fx_editor.rs:685,696,745 caption_export.rs:119 caption_import.rs:22 clip_dialogs.rs:97,529 clip_mismatch.rs:75,115
color_dialogs.rs:49,72 custom_colors.rs:272,274 dialogs.rs:77,87 effect_controls.rs:153,155,157,196
effect_controls/graphs.rs:210,228,298,310 effect_controls/keys.rs:189,197,223,259,279
effect_controls/properties.rs:22,127,128 effect_controls/rows.rs:207,246,250,253,345 effect_controls/values.rs:321,326
effects.rs:219,265,283 essential_sound.rs:257 events.rs:42,64 export_mode/presets.rs:277,290,301
export_mode/preview.rs:35,38,54,205,216 export_mode/queue.rs:30,80 export_mode/quick.rs:104,206 eyedropper.rs:214
folder_recovery.rs:29 frame_export.rs:122 graphics/overlay.rs:58,274 graphics/properties.rs:482,490,900
graphics/text_properties.rs:27,33 graphics_templates.rs:246,251 graphics_templates/template_dialogs.rs:90,106,280
home/demo_poster.rs:33 info_dialogs.rs:103 interchange_export.rs:146 keyboard.rs:813,826,844,845,882
lumetri.rs:76,96,299,315,344,352,619 marker_properties.rs:255,305 markers_panel.rs:65,136,282
masks.rs:155,170,237,331,432,465,480,532,538,539,564 media_browser/columns.rs:145 media_browser/tree.rs:84
media_dialogs.rs:57,143,175,263,279,318,332,689,738,748,819,863 menu_commands.rs:125,134,156,182,198
menu_dialogs.rs:78,83,164,486 metadata.rs:123 misc.rs:150 mixer.rs:116,243 monitor_controls.rs:260
monitor_time.rs:178,319 monitor_transport.rs:150,151,173 multicam.rs:223,332,428,437,448,473,515 new_project.rs:44
palette_manager.rs:319 presets.rs:95,100,115,129,159,218 project.rs:1239,1251,1259,1418,1428,1431,1468,1478,1511,1514
project_dialogs.rs:216,232 project_forms.rs:14 project_settings.rs:34,217,224,229,243 recovery.rs:53 remix.rs:25,35
save_prompts.rs:176,179,187,189,280,306,316 script.rs:439,443 script/practice.rs:181,196,292,296,311,319,320,392,417,419
sequence_settings.rs:278,279,283 settings.rs:658,715,742,766,1010 speech_model.rs:138 text/captions.rs:301
text/search.rs:304 time_display.rs:66 timeline/drops.rs:524,542,544,546,548,552,671,691,698 timeline/edits.rs:130,142
timeline/menus.rs:109,116,121,134 timeline/toolbar.rs:56 track_dialogs.rs:25,54 transcript_export.rs:131
transform_handles.rs:305,315 transition_controls.rs:233,240,346,362,400 trim_monitor.rs:22,43,181,202,204
tts.rs:126,139,377 voiceover.rs:47,57,69,129,168,195,208
```

**Design consequence** — Make project storage private and authorize publication of every guest-originated edit.

## 5. PhotoCraft gesture undo

Brush commits one stroke. Free Transform keeps draft undo steps and applies its box as one document edit.  
Opacity/fill slider updates use one gesture key to fold document snapshots. Cancel semantics vary by tool.

- Brush `press` creates the stroke, records inputs and starts a live preview when applicable. `drag` adds samples;
  native live paint can move through the `live stroke` work loop. `release` adds the final point and calls
  `strokes::finish`; `commit_brush_stroke` makes the paint command once, optionally consuming the live result. The edit
  history stores the previous `Arc<Document>` and layer target, with visibility and symmetry bookkeeping. The live
  buffer/samples are gesture state. `plugins-photocraft/crates/ui-egui/src/canvas/paint_tool.rs:488,542,670`,
  `plugins-photocraft/crates/ui-egui/src/canvas/paint_thread.rs:120`,
  `plugins-photocraft/crates/ui-egui/src/canvas/strokes.rs:778,917`,
  `plugins-photocraft/crates/engine-core/src/session/execute.rs:413`, `plugins-photocraft/crates/ops/src/lib.rs:190`.
- Brush Escape commits Selection Brush and regular mouse Brush if the no-pen/no-build-up condition holds. Other
  cancellations drop the stroke. At the PC craft-libs pin, the Canvas ToolHost forwards a cancelled press to the claimed
  tool. The press-to-edit cancel conversion maps blur to `Blur`, so a focus-loss cancel takes the discard branch. Its
  host blob `e00090c1f2f5` was recovered from the sibling library object store.
  `plugins-photocraft/crates/ui-egui/src/canvas/paint_tool.rs:204,676`,
  `plugins-craft-libs/crates/ui-canvas/src/canvas/tool_host.rs:1690,1815`,
  `plugins-craft-libs/crates/behavior/src/value.rs:121`.
- Free Transform opens a staged session with the source document/preview. `apply_edits` forwards Begin/Update/
  Commit/Cancel. The shared session snapshots the draft box/frame, vertical skew and warp at Begin, updates it live,
  then records a resting draft step. Drag cancel restores the Begin draft. Apply runs the appropriate document command
  for target, and Escape/Cancel of the whole session discards its preview, cancels an in-flight apply or takes back a
  prepared temporary layer. `plugins-photocraft/crates/ui-egui/src/tools/transform_tool/begin.rs:132`,
  `plugins-photocraft/crates/ui-egui/src/tools/transform_tool.rs:126`,
  `plugins-photocraft/crates/ui-egui/src/tools/transform_tool/draw.rs:120`,
  `plugins-craft-libs/crates/draw/src/ui/transform/session.rs:161,389,477`,
  `plugins-photocraft/crates/ui-egui/src/tools/transform_tool/commit.rs:137,569`.
- Opacity/fill Begin has no landed value. Update and Commit dispatch landed values using the same `coalesce` gesture
  key; first edit records a before snapshot and subsequent matching edits fold into it. Cancel can land the original
  common value and fold that write into the same history step. It does not generally remove the step. A mixed value
  gives `landed()` no single value to restore. On a blur routed as Cancel, these are the same rules.
  `plugins-photocraft/crates/ui-egui/src/panels/layers_events.rs:569`,
  `plugins-photocraft/crates/ui-egui/src/history_keys.rs:10`,
  `plugins-photocraft/crates/engine-core/src/session/execute.rs:427`,
  `plugins-craft-libs/crates/behavior/src/value.rs:323`.

**Design consequence** — Claim the host gesture, stage document work, and publish one undoable edit on commit.

## 6. Shared-library pins

EC splits its craft-libs dependencies across five commits. FC and PC each resolve craft-libs to one commit.  
Common UI, media and format families have different pins across the three. Some relevant blobs are identical.

- **EC** `842aedc3b7fdd1500d095ba4fd62a7b60e8b04da` is the UI/behavior/automation, application support, document/CMS,
  PDF, GIF, SVG, WebP and related format group. `33be35625e252cc4f06aa375b3b428521faea37d` is
  timeline/time/color/audio/video/frame/media/media-source and the PSD/DPX/RAW/TIFF/HDR/JPEG/TGA group. `craft-exr`
  resolves twice, once at the media pin and once at `241ed3863a4a269b414ace0faa41d4ee7a6a48a5`. `craft-xml` resolves at
  the UI and media pins. Nightly is `1f6c3a21f85ed96f8fd4ddd5a959d4e1edbedb24`, linesweeper
  `98583a57b50716aad72aa03b3088c079f8971a6b`. `plugins-effectcraft/Cargo.toml:14,103,135,256`,
  `plugins-effectcraft/Cargo.lock:1480,1493,1641,1685,1899,2148,2158,5101`.
- **FC** `9ed0b22e4e4187e1327f2c9a7180e8b2f7967e8d` covers craft-libs UI/behavior, host/automation,
  media/media-source/frame/time/timeline/audio/video, fonts/color/imaging, project/PSD/PDF and other codecs. **PC**
  `a7dccb62a08887643d84b1e85b37834d6ffc2de0` covers its corresponding UI/behavior, host/automation, media/time/audio and
  imaging, raw/develop, format/codec, font and project families. PC resolves `craft-media` and uses local raster
  surfaces. `craft-media-source` and `craft-frame` are absent from its lock. `plugins-filmcraft/Cargo.toml:68,92,111`,
  `plugins-filmcraft/Cargo.lock:1956,2135,2262,2635`, `plugins-photocraft/Cargo.toml:15,27`,
  `plugins-photocraft/Cargo.lock:2034,2152,2565`.
- Toolkit pins also diverge. Egui is `b9770908e0f304896f9658d239a7b29cf8af1564` (EC),
  `c4550042e06a4bb43b2c453464b21e247e295dff` (FC), and `dab3e05b3ee4636814834c5d846e12ebcf133dc6` (PC). Winit is
  `a517b3846ee8457d84ee4975110bfda6797c44dc`, `3fd7ae64762f82a73b78bd24f453f82c4291067d`, and
  `60d49bec0ab21a0f085dd0f89587771d42fdeda4`, respectively. `plugins-effectcraft/Cargo.lock:3163,9706`,
  `plugins-filmcraft/Cargo.lock:3592,10984`, `plugins-photocraft/Cargo.lock:3311,10760`.
- Other shared Git groups: EC and FC cpal `46a1628163deed5c3304e042897cf061df6e6ab1`; all three AI integrations
  `d94a3593adcff504eaaad9e5aee4c84fd2f07a72`. EC uses FilmCraft media/interchange crates at
  `e7345f6e04a9bb921c2613a6aa92d162edf39b3b` and VectorCraft geometry/pathops at
  `6b3a6b8788ebcb420d69449199cbdf323888d27e`. FC and PC resolve two winprint source revisions
  `74f630be45b711594abf990c76f9c5fac0d61b00` and `ec99944368d268c88e65fa9372312e7d89b3db2a`.
  `plugins-effectcraft/Cargo.lock:1223,1299,3564,8635`, `plugins-filmcraft/Cargo.lock:1353,1475,2926,11042`,
  `plugins-photocraft/Cargo.lock:1421,2820,10819`.

Host-facing file comparison in `plugins-craft-libs/crates/`. Columns use each app's resolving pin for that family. For
`media-source`, `frame`, and `imaging` the PC or EC column marked † is a comparison tree only. IDs are 12-digit blob
prefixes from `git --no-lazy-fetch ls-tree <pin> -- <path>`. An asterisk marks a missing blob in the mirror (`git
--no-lazy-fetch cat-file -e <id>`). Equality is provable from the trees. The contents of starred blobs are **not
determinable** from that store. `absent` means no path at the pin.

```text
path                                                  EC             FC             PC
ui-patterns/src/patterns/form_dialogs/param.rs          87b77ad28e0e   037efef4025d   e1d68a3a3260*
ui-patterns/src/patterns/form_dialogs/properties.rs     a84e546f0e35   101425292041   101425292041
ui-widgets/src/value_drag/slider.rs                     a6a73206affa   defc05033303*  defc05033303*
ui-contract/src/contract/props.rs                       5130623b13ca   c2d9784596bf   c2d9784596bf
ui-contract/src/contract/steps/value.rs                 ceb49e352aa9   ceb49e352aa9   ceb49e352aa9
behavior/src/value.rs                                  ab5b556661f7   e93508bf1de9   e93508bf1de9
behavior/src/value_drag.rs                             4a69c6a4e0a2   e2968b7285b0   e2968b7285b0
automation/src/lib.rs                                  97a14d3103da   97a14d3103da   97a14d3103da
media/src/lib.rs                                       a0e2d0c06954*  a3eba30a4c04   a3eba30a4c04
media/src/source.rs                                    831c6b4651cc*  19629f4b4156   19629f4b4156
media-source/src/lib.rs                                909fdbaad121   200e9ae19ea1   200e9ae19ea1†
media-source/src/decoded.rs                            absent         2196ceec6031   2196ceec6031†
frame/src/lib.rs                                       4b843067dd4a*  0e6d922bad10   0e6d922bad10†
imaging/src/lib.rs                                     631f47adf405†  7573e871b1af   7573e871b1af
pcraft-format/src/lib.rs                               f35d95e90c85   f35d95e90c85   f35d95e90c85
pcraft-format/src/read.rs                              8e0876f2a68f   8e0876f2a68f   8e0876f2a68f
psd/src/lib.rs                                         5b84fcb91a8f   51347be3aec8   51347be3aec8
pdf/src/lib.rs                                         1652127c5b8a   45420263cddc   45420263cddc
svg/src/lib.rs                                         4a245de91936   4a245de91936   4a245de91936
```

**Design consequence** — Verify each adapter at its resolving pin and define independent ABI types.

## 7. Scheduling lanes

EC and FC separate normal viewer/export, decode and audio work. PC draws interactively and can defer canvas redraw.  
Synchronous panel or render work can stall UI at caller-thread seams. Slow audio production can starve playback.

- **EffectCraft.** **UI / viewer.** Eframe runs the UI and panel callbacks. `ec-frame-*` and `ec-preview-*` drain a
  priority queue with viewer work before speculative/background work. Urgent requests cancel superseded reads.
  `render_job` is the viewer render seam for a plugin. Save/Copy Frame can invoke render inline; a slow inline render or
  synchronous panel event holds the UI. In browser mode the app pumps frame work.
  `plugins-effectcraft/apps/effectcraft/src/main.rs:527`, `plugins-effectcraft/crates/ui-egui/src/app.rs:185`,
  `plugins-effectcraft/crates/ui-egui/src/frames.rs:909,1860,2126,2365`,
  `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273`.
- **Export / decode.** The render-queue worker takes a job snapshot and passes a progress/cancel callback through the
  exporter. A waiting export runs on its caller; encoding also has an `export-encode-*` pool. Decode submits FIFO on
  `ec-decode-*`, with foreground/urgent work selection upstream and cooperative request cancellation; conform-audio
  starts separate work. `plugins-effectcraft/crates/engine/src/render_queue.rs:439,781`,
  `plugins-effectcraft/crates/export/src/pipeline.rs:245`, `plugins-effectcraft/crates/media/src/pool.rs:497,589,1055`.
- **Audio / jobs / autosave.** `ec-audio-feed` fills an `AudioFeed` until stopped; the device callback consumes it and
  fills shortfall with silence. Audio processing placed on the feed lane can starve it. Native tasks have per-task
  threads, result polling and cooperative cancellation; analysis has its own workers. A guest job fits the task work
  closure and a host publication callback. Autosave keeps one pending native write, snapshots the project and checks its
  identity on completion. Its write has no cancel flag. `plugins-effectcraft/crates/ui-egui/src/audio.rs:82,280`,
  `plugins-effectcraft/apps/effectcraft/src/audio_out.rs:132`,
  `plugins-effectcraft/crates/engine/src/background/jobs.rs:120`,
  `plugins-effectcraft/crates/engine/src/analysis/job.rs:70`,
  `plugins-effectcraft/crates/engine/src/settings/autosave.rs:65`,
  `plugins-effectcraft/crates/engine/src/settings/session_settings.rs:437`.

- **FilmCraft.** **UI / viewer.** Eframe runs the panels. `filmcraft-frames-*` drains prioritized frame requests, drops
  obsolete requests and passes cancellation into running reads. Scrub uses priority zero and thumbnails get a serial
  background slot. Guest video render fits this frame-worker route. Direct still export invokes render on its caller;
  that and synchronous panel work can hold the UI. `plugins-filmcraft/crates/ui-egui/src/app.rs:532`,
  `plugins-filmcraft/crates/ui-egui/src/frames.rs:852,1010,1451,1536`,
  `plugins-filmcraft/crates/engine/src/keyboard.rs:659`.
- **Export / decode / jobs.** `filmcraft-export` starts a job thread, or runs on the caller for wait mode and waits for
  a separate shared or capped `filmcraft-export-*` Rayon pool. On macOS its pool starts at `QOS_CLASS_DEFAULT`; the job
  and export queue use cooperative progress/cancel flags. `decode-*` and `decode-wait` support decode; foreground source
  requests and background thumbnail reads have distinct contention/cancel treatment. Proxy/ingest, mask,
  scene/stabilizer and other work use named job threads; media operations with queue tickets wait FIFO and give up a
  ticket on cancel. A plugin job fits the job closure and session poll; a render plugin also participates in export
  frame computation. `plugins-filmcraft/crates/engine/src/export_tools.rs:570,1140`,
  `plugins-filmcraft/crates/export/src/run.rs:85`, `plugins-filmcraft/crates/platform/src/thread_priority.rs:16`,
  `plugins-filmcraft/crates/codecs/src/gop.rs:604,936`, `plugins-filmcraft/crates/engine/src/media_queue.rs:80`,
  `plugins-filmcraft/crates/engine/src/lib.rs:983`.
- **Audio / autosave.** The UI primes audio; `filmcraft-audio-mix` fills an SPSC ring. The device callback consumes
  without waiting for a mix, fills silence on underrun, and the producer stops on a flag. A slow mixer effect can delay
  initial prime and starve the ring. Voice-over uses a separate device input stream. `filmcraft-autosave` receives
  dirty/clean snapshot and flush messages, schedules saves/journaling via deadlines, and reports results; started writes
  have no edit-cancel flag. Explicit flush can wait. `plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:118,160`,
  `plugins-filmcraft/apps/filmcraft/src/audio.rs:109`, `plugins-filmcraft/apps/filmcraft/src/audio_in.rs:123`,
  `plugins-filmcraft/crates/engine/src/autosave.rs:939,991,1175`.

- **PhotoCraft.** **UI / viewer.** Eframe drives panels and interactive viewport composition. Native GPU rendering is
  driven from the canvas render path. Large deferred CPU redraw runs `canvas-redraw`, orders visible blocks first, sends
  blocks through a bounded channel and cancels/restarts obsolete work. The editor also has a `live stroke` worker and a
  filter-preview pool. A render plugin called at the compositor seams inherits the corresponding caller's lane.
  Synchronous preview and panel calls can hold the UI. `plugins-photocraft/crates/ui-egui/src/app.rs:301`,
  `plugins-photocraft/crates/ui-egui/src/canvas/gpu_canvas.rs:866`,
  `plugins-photocraft/crates/ui-egui/src/canvas/textures.rs:388`,
  `plugins-photocraft/crates/ui-egui/src/canvas/background_redraw.rs:645,720`,
  `plugins-photocraft/crates/ui-egui/src/canvas/paint_thread.rs:165`,
  `plugins-photocraft/crates/ui-egui/src/dialogs/filter_preview_worker.rs:41`.
- **Export / decode / jobs.** Background open and save use snapshot/source work on `photocraft-job-*`; still export
  composition/encoding happens in the selected export caller, and video render iterates still output. Decoding happens
  inside the import caller or open worker with codec-local parallelism (for example RAW). Jobs offer cooperative
  cancellation until commit and publish results via session/UI poll. A guest job fits that work seam, with a separate
  Apply. Caller-thread opens and exports can block their caller.
  `plugins-photocraft/crates/ui-egui/src/jobs_ui.rs:336,505`,
  `plugins-photocraft/crates/engine-core/src/jobs.rs:257,920,1395`, `plugins-photocraft/crates/io/src/lib.rs:1309`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687`,
  `plugins-photocraft/crates/raw/src/develop.rs:1285`.
- **Autosave / audio.** UI schedules recovery by document. Each `autosave-<key>` receiver drains newer queued snapshots
  before writing, with no per-write cancellation shown. A native audio playback/mix lane is **not determinable**.
  Searched `git grep -niE 'cpal|AudioDevice|AudioOutput|build_output_stream|audio.*play'` under `apps crates`, and
  followed the video import and frame render paths. `plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/save.rs:220`,
  `plugins-photocraft/crates/format/src/autosave.rs:108,216`,
  `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:436`.

Actual OS scheduler priorities outside the cited FC export hook are **not determinable**. Searched `git grep -niE
'set_qos|set_thread_priority|lower_current_thread|qos_class|setpriority|THREAD_PRIORITY' HEAD -- apps crates` in all
three. Queue priorities above are explicit application scheduling, including when OS policy is delegated.

**Design consequence** — Use cancellable guest handoffs. Device callbacks consume prepared audio.
