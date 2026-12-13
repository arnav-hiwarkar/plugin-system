# FilmCraft

> **12 December 2026.** Apply [the latest decisions](../decisions.md), especially D120–123
> on audio and models, D127–130 on motion and D131–132 on cut sampling and edits.
> [Source checks and paired calculations](../needs/checks/video-contract.md) give the proof inputs.
>
> **Revision 2 pass RV2, 13 December 2026.** Refuses `geometry@1` outright (withheld, `sdk.md:420`, X39; D95
> allows no conditional offer), recounts against the A1 join
> ([joins/filmcraft.tsv](../plan/joins/filmcraft.tsv), installed 5335e49),
> states X7 (adapter about 2,515 lines, over `adapter.lines`), adds the placement-editor seam
> and the writer-proof order of [plan/README.md](../plan/README.md). Details: [RV2](../plan/work/RV2-app-plans.md).

Design against `plugins-filmcraft` at `05825bc05f5a`. Nothing in this proposal is built yet.
FilmCraft is the second proof of the same Rust SDK and the same float glow package as
[EffectCraft](effectcraft.md). The defining test here is editorial. Trimming a clip must never turn an unavailable
source frame into a plausible dissolve.

## 1. Snapshot

Paths below use these roots under `crates/`. Root manifests and `apps/` are literal.

| Prefix | Directory | Responsibility |
|---|---|---|
| P | project/src | tracks, media, effects and keys |
| D | edit/src | sequence operations |
| E | engine/src | session, commands and output coordination |
| F | format/src | project and folder readers and writers |
| R | render/src | timeline, picture, audio and plans |
| G | gpu/src | device execution |
| U | ui-egui/src | monitors, tools and editor |
| X | export/src | rendering and encoding |
| M | media/src | readers, stream probes, decoders and generators |

FilmCraft is a non-linear video editor. Source and Program monitors can display different targets and clocks.
`apps/filmcraft/src/main.rs:201,755` starts desktop and registers its export renderer.
`apps/filmcraft-cli/src/main.rs:305,369` registers headless rendering and MCP.
`apps/filmcraft-web/src/lib.rs:148` starts a canvas. The web filesystem publishes separately
(`apps/filmcraft-web/src/fs.rs:364–396`, `apps/filmcraft-web/src/host.rs:168–213`).

- craft-libs including Craft UI 0.1.0 uses `51ae85bca957` (`Cargo.toml:106`, `Cargo.lock:2515`).
  egui 0.37.0 uses `c4550042e06a` (`Cargo.toml:178`, `Cargo.lock:3455`). wgpu is 30.0.1 (`Cargo.lock:10382`).
- 289 distinct literal command IDs by [source scan](../research/app-seams.md#counting-commands).
  `E/commands.rs:25,65,93–98` builds a static registry with name-based targets derived from parameter text.
  Generated camera actions such as `E/multicam.rs:56,67` illustrate why the live total needs enumeration.
- `P/lib.rs:87–95` and `P/track.rs:64,268,299` identify project items, clips, transitions and tracks.
  `P/effect.rs:58,91,106,200,962` defines parameters and instances backed by static definitions.
  A repeated effect has no independent general instance ID.
- `P/effect.rs:127` stores one kind of analysis on an effect instance today, the stabilizer's. `E/stabilizer.rs:33,435`
  runs it as a pending job that `E/lib.rs:716,830` pumps.
- `P/item.rs:65,101,112` defines `MediaClip`, `MediaIdentity` and `FileStamp`. `E/relink.rs:35,63,541` fingerprints
  a file from its size, head and tail and relinks by that identity.
- `M/reader.rs:15,315` reads media through `ByteReader` and `read_range`. `M/lib.rs:170–193` describes optional
  video and up to 64 audio streams in file order. See [exact pins](../needs/checks/video-contract.md#source-pins).
- `.fcproj` is typed JSON at schema 22 in pinned `crates/fcproj-format/src/lib.rs:18–22`.
  `F/lib.rs:110–143` validates and writes. `F/project_folder/checkpoint.rs:80,121` participates in folder history.
- `E/lib.rs:367,447,1238–1262,1283–1356` separates History and EditorState, merges gestures,
  checkpoints grouped edits and supports one undo step. Files and external callbacks are outside that checkpoint.
- `R/lib.rs:105–121,227–247` renders tracks directly. `R/plan.rs:283,409,706` also builds a plan for device or CPU
  execution. `R/audio.rs:35–50` and `R/mixer.rs:890` feed a separate mix graph.
- `E/export_tools.rs:718,798` holds the export queue (`QueueItem`, `pump_queue`). `X/registry.rs:10,35,64` defines
  `EncodedPacket`, `VideoEncoder` and `AudioEncoder` for the built-in encoder factories.
- The preference placeholder at `E/settings/schema.rs:575–580` and preset translator at `E/prfpset.rs:8–19`
  provide no executable extension runtime. Built-in factories at `X/registry.rs:101,237` remain trusted app
  infrastructure.

## 2. Kinds hosted and slots

Use the [spine](../00-spine.md), [adapter](../adapter.md) and [kind contracts](../kinds.md).
The two tables below are the whole offer. Each row is offered at the level shown or it is not offered (D95).
The generated files are `offers/filmcraft.desktop.json` and `offers/filmcraft.web.json` (D105). The web file
includes only [qualified web routes](../engine.md#123-browser) within `memory.pool.web`. Omit native,
live guest DSP and unverified file sinks.
Anchors locate native behavior or a branch to extend. S means presentation, M mapping, L cross-module changes and
XL scheduling or fidelity. L0 makes assets available. Executable uses wait for their own level and binding.

### 2.1 Kinds

| Kind | User slot | Native anchor | Level | Grade and reason |
|---|---|---|---|---|
| `raster.effect` | Effects on clip or adjustment; export stage | P/effect.rs:962, R/lib.rs:346,655 and X/pipeline.rs:254 | L1, export stage at L2 | XL · two renderers and multiple clocks |
| `raster.generator` | New Item, generated footage | M/generators.rs:51,152 | L1 | L · seekable duration and proxies |
| `raster.transition` | video cut or single clip edge | P/vtransition.rs:125 and R/lib.rs:247 | L1 | XL · source handles, overlap and alpha |
| `raster.blend` | Opacity blend menu | R/blend.rs:262 and G/lib.rs:70 | L1 | XL · destination reads |
| `color.transform` | grade insert, LUT selector; export stage | R/colorman.rs:70 and E/color.rs:176 | L1, export stage at L2 | L · working primaries and HDR |
| `motion.modifier` | title glyph motion or graphic copies | R/graphic_clip.rs:509 | L1 | L · cluster identity and timing |
| `audio.effect` | clip, track, submix or Mix insert | R/audio.rs:349 and R/mixer.rs:334,788 | L1 | XL · latency, layout, automation |
| `text.checker` | captions and transcript review | E/captions.rs:745 and E/transcript.rs:74 | L2 | M · word range remapping |
| `text.completion` | title or caption caret | E/captions.rs:745 | L2 | M · reject stale suggestions |
| `doc.checker` | offline-media or delivery report | E/export_tools.rs:545 | L2 | M · traverse nested sources |
| `geometry.snap` | Program monitor guides | U/panels/graphics/overlay.rs:69 | L2 | M · pixel aspect and transform |
| `asset.source` | Media Browser, local folders and template library | U/panels/media_browser.rs:285, E/media_browser.rs:217 and E/graphic_templates.rs:78 | L2 | M · paged thumbnails |
| `data.connector` | transcript logs and template data | E/transcript.rs:74 | L2 | M · validate time columns |
| `io.importer` | media, captions or interchange import | E/captions.rs:301 and E/interchange.rs:179 | L2 | L · staged project references, stream identity |
| `io.exporter` | Export mode destination | E/export_tools.rs:661 | L2 | L · output set, queue, joined picture and sound |
| `io.codec` | source decoder and export format | R/lib.rs:696, M/reader.rs:15 and X/registry.rs:101,237 | L2 | XL · seeks, frame reordering and flush |
| `io.preview` | bin thumbnail or source poster | R/lib.rs:860 | L2 | M · bounded decode |
| `command` | menu, palette, keyboard, contextual edit, user toolbar button | U/menu_model.rs:76 and U/menus.rs:402,454 | L2 | M · exact sequence and origin |
| `ui.panel` | docked or floating report | U/dock.rs:13 and U/dock_ui.rs:62,380 | L2 | L · saved identity |
| `ui.inspector` | selected entry detail | U/panels/effect_controls/properties.rs:147 | L2 | M · linked selection |
| `ui.param` | curve or color control | U/panels/effect_controls/values.rs:44,265 | L2 | M · native animation |
| `ui.page` | `export`, `settings`, `import`, `welcome`, `dialog`, `workspace` and `clip-editor` | U/panels/export_mode.rs:204 and U/panels/settings.rs:1094 | L2 | L · bound drafts, host preview, full-window frame |
| `ui.status` | scope or monitor status | U/panels/scopes.rs:161 | L2 | S · local indicator |
| `ui.overlay` | passive Program or Source guides | U/panels/monitor.rs:537 | L2 | L · two views |
| `ui.decorations` | track and clip badges | U/panels/timeline/model.rs:351,475 | L2 | S · visible item marks |
| `ui.lane` | track timing strip; `clip-editor` lane under one clip | U/panels/timeline/model.rs:295,351,475 | L2 | L · zoom, scrolling and trims |
| `tool.pointer` | tool rail and monitor tools | U/panels/tools.rs:30,45 | L2 | L · capture and drag preview |
| `job` | sync, analysis or output progress | E/lib.rs:716,830, E/multicam.rs:363 and E/export_tools.rs:798 | L2 | L · units, checkpoints, stale results |
| `hook.event` | post-edit and queue notifications | E/lib.rs:1238 and E/export_tools.rs:798 | L2 | M · publish once |
| `hook.timer` | watched bin refresh | E/media_watch.rs:177,202 | L2 | M · suspend offscreen polling |
| `hook.check` | project save and delivery preflight | E/commands.rs:5634 and E/export_tools.rs:545 | L2 | M · deadline and refusal |
| `element.object` | live title or graphic clip | E/graphic_templates.rs:154,444 | L3 | XL · reuse and offline render |
| `element.field` | bound lower-third text | E/graphic_templates.rs:154 | L3 | L · fallback text |
| `element.chart` | generated data graphic | R/graphic_clip.rs:509 | L3 | L · snapshot and scale |
| `asset.preset` | Effects or Export presets | E/export_tools.rs:1316,1407 | L0 | M · validate target schema |
| `asset.lut` | color look browser | E/color.rs:176 | L0 | M · input domain |
| `asset.palette` | title swatches | R/graphics.rs:23 | L0 | S · managed colors |
| `asset.gradient` | graphic fill | R/graphic_clip.rs:509 | L0 | M · stops |
| `asset.pattern` | graphic texture | R/graphic_clip.rs:509 | L0 | M · extent |
| `asset.template` | graphics library, effect and key presets | E/graphic_templates.rs:78,122 and E/presets.rs:537 | L0 | L · controls, dependencies, protected ranges |
| `asset.theme` | Appearance | U/app.rs:326 | L0 | S · semantic colors |
| `asset.workspace` | Window layouts | U/dock.rs:49 | L0 | M · restore missing panels |
| `asset.keymap` | keyboard presets | U/dock.rs:138 | L0 | M · scoped chords |
| `asset.shader` | Effects and transitions | R/plan.rs:253,260 | L0 | L · validation before L1 |
| `asset.dictionary` | transcript vocabulary | E/transcript.rs:74 | L0 | S · bounded terms |
| `asset.snippet` | caption text insertion | E/captions.rs:745 | L0 | S · plain text |
| `asset.macro` | keyboard actions | E/commands.rs:93 | L0 | M · resolve allowed commands |
| `asset.model` | inference weights for `inference@1`, shown in the Plugins window | E/speech_models.rs:83 | L0 | L · model packs and budget |
| `asset.font` | title and caption font list | crates/text/src/fonts.rs and E/graphics.rs:1 | L0 | M · family and style identity |
| `asset.locale` | language resources | U/panels/settings.rs:1094 | L0 | S · namespaced strings |

Not offered: `vector.effect` and `vector.generator` (the graphic editor exposes no ordered vector operator stack;
editable graphic paths go through families), `mesh.effect`, `material.node`, `cad.feature`, `paint.brush`,
`asset.brush` and `asset.mesh` (a monitor has no mesh, material graph or paint surface), `expr.function`,
`table.function`, `audio.instrument`, `note.effect`, `asset.bank`, `cite.source` and `element.widget` (no general
expression evaluator, workbook, note stream, citation database or interactive delivery widget). This matches the
host columns of kinds.md.

The export stage is one export-only slot between the sequence render and output placement
(`X/pipeline.rs:254,288–350`). It hosts `raster.effect` and `color.transform`. Caption burn and delivery overlays
stay at their native stage after it.

### 2.2 Extension offers

| Extension | Offered on | Level | Native source and limit |
|---|---|---|---|
| `anim@1` | every slot whose entry has parameters | L1 | native keys through `effect_time_at` (P/track.rs:202, P/keyframe.rs:162); `placement.track.keys` (262,144) |
| `temporal@1` | `raster.effect`, `raster.generator`, `raster.transition` | L1 | R/vfx.rs:47–55,85,153–159; `temporal.samples` (32), `temporal.window` (±10 s), `temporal.anchors` (4), `temporal.atlas` (32) |
| `feedback@1` | `raster.effect`, `raster.generator` | L1 | store checkpoints; `feedback.history` (8) |
| `layers@1` | raster kinds | L1 | `layers.layer` reads a picked clip at the current sequence tick only (X18, [D18](../plan/work/D18-layers-scope.md), pair-checked by [D18V](../plan/work/D18V-layers-check.md)). Bind sequence occurrence, track ID and `ClipId` at a pinned revision (P/track.rs:64–81,299–303); pin each read independently of the saved reference. Admit peers only as current-time images; enforce origin and time at plan admission, including named and child ports. Require `media.read` for the stage and every mapped sample, and key cached work by stage. Refuse ungranted predecessors. A track identifies the clip's owner only; never resolve by position (R/vfx.rs:121–159, R/lib.rs:247–281). Native Track Matte Key keeps following the track's occupant (R/vfx/color.rs:260–285); track-following plugin mattes have no L1 route. Prove at F3 before publishing. |
| `outputs@1` | raster kinds | L1 | named mattes to bound consumers; `outputs.count` (16) |
| `gpu-compute@1` | raster effects, generators and transitions | L1 | R/plan.rs:692–742, G/lib.rs:53–70; `device.readback` (64 KiB) |
| `inference@1` | `raster.effect`, `raster.generator`, `raster.transition`, `job`, `text.checker`, `text.completion`, `doc.checker` | L1 for plan nodes, L2 for session calls | kit `craft-nn-1` runtime; `model.pack` (4 GiB) |
| `nest@1` | raster kinds | L1 | R/effects.rs:118–130 for host built-ins; `nest.depth` (4) |
| `sound@1` | pixel Processors | L1 | R/audio.rs:213,305 clip audio at the mapped source time |
| `telemetry@1` | raster kinds and `audio.effect` | L1 | U/panels/meters.rs:89, U/panels/scopes.rs:161 |
| `sidechain@1` | `audio.effect` | L1 | R/mixer.rs:334,389 sends and `AudioLayout::key_input()` |
| `spatial@1` | `audio.effect` | L1 | layouts mono, stereo and 5.1 only (L/R/C/LFE/Ls/Rs); no ambisonic orders or object beds |
| `clip@1` | `audio.effect`, `ui.lane`, `job`. A `clip-editor` page binds through the placement | L1 for the effect, L2 for editors and Jobs | R/audio.rs:349–358, E/sync.rs:136; data follows splits, moves and copies |
| `extent@1` | `raster.effect` in the export stage | L2 | X/pipeline.rs:254,288–350; the stage may return a grid that differs from the sequence grid |
| `interact@1` | Processor kinds in the Program and Source monitors | L2 | U/panels/monitor.rs:537 |
| `preview@1` | `command` | L2 | E/lib.rs:1283–1356 candidate edit |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | L2 | E/export_tools.rs:798, E/media_watch.rs:202 |
| `chain@1` | `io.exporter` | L2 | X/output.rs:36–67,93–114 requires staging |
| `taps@1` | `ui.panel`, `ui.page`, `ui.status`, `ui.lane` | L2 | U/frames.rs:24–42, U/audio.rs:55; needs `media.read` |

Not offered, and why:

- `geometry@1`. Withheld in the SDK (`sdk.md:420`, X39): no typed path, mask or glyph projection for a processor.
  A raster mask reaches a plan as `Coverage::Mask` (R/mask.rs:170–209). Title glyph outlines
  (R/graphic_clip.rs:509–516) stay native. Not offered at any level.
- `aux-channels@1` and `scene@1`. This confirms kinds.md (X-052). `R/vfx.rs:44–79` supplies no camera, light,
  depth, motion-vector or ID plane, and the EXR reader (`M/still/exr.rs`) decodes the main picture only. Depth
  comes as an explicit clip through `layers@1`. One named EXR layer becomes a clip through a decoder source option
  (§4). A title's local perspective exposes no scene camera.
- `draw@1`, `rays@1` and `view3d@1`. No 3D layer space. Titles that need depth draws carry that loss (§8).
- `raw@1`. Camera raw is an `io.codec` with source options, not a develop point inside an effect.
- `multi-out@1`, `note-expression@1`, `control-out@1`, `modulation@1`, `streaming@1`. The mixer has no extra
  output buses, note streams or control routing. Modulation links in visual apps are not in version 1 (D103).
- `canvas-read@1`, `pick3d@1`, `mesh-maps@1`, `entity@1`, `baseline@1`, `shared@1`, `show@1`, `scripts@1`,
  `prompts@1`, `reactor@1`, `workspace@1`, `live@1`, `inline@1`, `async@1`.

Each row above is offered at its level on every slot listed (D95). `spatial@1` is offered for the three layouts
listed and no other. Shared eligibility of [kinds §3.2](../kinds.md#32-additions-and-the-extension-list) still
applies per entry; a slot whose mandatory route is missing on a target is left out of that target's offer file,
not offered conditionally.

## 3. Document API

Publish [common model, families and app commands](../document-api.md) through the same gate.
Read selection, source monitor, active Program sequence, targeted tracks and focused panel together.
A second open sequence is never implicit authority to edit it. Every list read returns a `Page<T>` through
`query.project::<T>()` and `query.page()` within `query.page.handles` (512 handles) or `query.page.rows`
(4,096 rows or 1 MiB) (D57).

| Node | Key properties | Reference edges |
|---|---|---|
| Project, bin and item | name, label, media status, interpretation, duration, stream identities and timestamps, decoder source options | parent, master, proxy |
| Sequence | size, aspect, rate, timecode start, sample rate, working color | active angles and nested sequence items |
| Track | kind, order, enabled, locked, targeted, sync lock, layout | routing, sends and submix |
| TrackItem | start, duration, source In, speed, reverse, frame hold, Hold Filters | media, link group, graphic, selected angle |
| Transition | start, duration, alignment, reverse, parameters | from and to ClipId, either explicitly empty when supported |
| Effect or insert | placement, enabled, stable parameter IDs, masks, interpolation, placement data state | input handles and dependency pins |
| Key | `Key { id, time, value, ease_in, ease_out, interpolation, roving, label }` on the effect clock | owning parameter |
| Marker | id, tick, duration, type, comment, protected range | owning source or sequence |
| Transcript word | text, speaker, source interval, mapped sequence occurrences | media and exact clip occurrence |
| Caption | text, style, language, interval | track, optional word anchors |
| Graphic | text runs, paths, transform, template controls | source graphic or instance override |
| Mixer channel | gain, pan, mute, solo, sends, automation | track, submix, output layout |
| Queue row | queue id, submitting revision, sequence snapshot, span, render preset, outputs, status, progress, optional run stamp | immutable snapshot, destination shown as a label only |

Use project IDs for durable ownership, session-bound handles for access and a separate placement ID for each
effect. Never address a repeated effect by the first matching string (`P/track.rs:222–227`).
Preserve occurrence identity through nesting. Distinguish an edit to a master from an edit to one use.

### Family edits

- **timeline** inserts, overwrites, splits, lifts, extracts, slips, slides, trims, rolls and sets transition
  spans. Accept sequence ranges as half-open ticks and explicit policies for targets, links, sync locks and
  collisions. Return surviving, created, removed and displaced IDs. Recalculate source requirements on every
  affected edge. Use [timeline operations](../document-api.md#72-timeline) for insert, split, trim, retime,
  transition and extract. Other edits require typed app bindings with explicit effects. Withhold until
  available. `tx.set_many` cannot solve linked timing or grant an edit to another track.
  `timeline.split` keeps the left id and returns the right. A template can protect intro and outro spans from
  stretching (D98).
- **motion** edits clip transforms, effects and keys. Use the effect clock, including on held media.
  `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale` and `tx.keys_remove` map to `E/keyframe_move.rs` and
  `E/commands.rs:4237,4246`. Keys and markers get persisted ids. `tx.apply_fragment(fragment, remap)` applies a
  stored effect-and-key fragment through `E/presets.rs:537,685`. Preserve pivots in sequence space when changing an
  anchor. Reject singular transforms. FilmCraft offers no expressions, ordered shape contents, pins or
  `tx.duplicate_tree`.
- **image** binds masks, grades and clip references. Separate adjustment coverage from clip masks.
- **text** returns timed words and styled ranges. Replace a cue or split it at a word anchor without modifying
  the source transcript. `cx.fonts()` lists title fonts (D91).
- **vector** edits graphic paths and tracked mask vertices. Keep control points in the owner's coordinate space.
- **audio** reads bounded windows and changes clip gain, channel mapping, routing and insert automation.
  Use exact sample positions for sync offsets. Report residual error when snapping a video edit to frames.
- **assets** pages bins with `doc.assets(folder)`. `tx.add_asset` and `tx.relink(asset, input, expected)` map to
  `E/relink.rs:541` and check the old digest, the replacement stamp, stream mapping and every use.

The export queue is read with `doc.motion()?.queue()` and extended with `tx.enqueue(RenderRequest)`, where the
composition is a sequence (D72). The row maps to `QueueItem` (`E/export_tools.rs:718`). Bind the render preset
independently from the output preset or `io.exporter` with settings. The destination is a saved `Location`. The host starts a row only after
the user confirms, or inside the exact reviewed `batch@1` run. [Render notices](../sdk.md#710-the-render-queue)
carry the run stamp, typed progress and terminal outcomes. An entry cannot edit, reorder, remove or cancel an existing row.

A Job runs in units (D58). `cx.checkpoint(&cursor)` commits the unit's transaction and cursor together within
`job.cursor` (1 MiB). Give committed units a run-scoped undo identity.
`E/lib.rs:1283–1365` groups synchronous work only. Never leave a group open across a yield or fold
an intervening user edit into a Job. For analysis checkpoint private results, then apply one
validated final draft. Withhold incremental project writes until isolated undo is proved. A checkpointing Job has no total time cap, so analysis of a long clip is not cut short.
`job.concurrent` (2) Jobs run per installation.

### App commands

Enumerate the initialized registry for each target, including delegated tables and generated camera commands.
Classify each as scoped read, draft edit, brokered media or output operation, or unavailable.
An exposed command is named `app.filmcraft.<native id>`.
Generate typed arguments and result filters. Reject name resolution, implicit selected index and unknown parameter
combinations. Deny management, settings mutation, arbitrary command batches, control injection, queue start and
direct path access. `E/lib.rs:1023,1076` resolves names and catches panics today. Keep that general entry point
private to trusted callers. A user toolbar button stores one exposed command id with validated arguments (D98).

| Priority command | Registration under E/ | Required check |
|---|---|---|
| `source.insert` | commands.rs:3454 | explicit source range, patch and destination |
| `clip.speedDuration` | commands.rs:2559 | remap interpolation and handles |
| `clip.link` | commands.rs:2636 | complete link set |
| `clip.audioGain` | commands.rs:2760 | audio target and range |
| `clip.frameHold` | commands.rs:2769 | Hold Filters policy |
| `clip.nest` | commands.rs:2772 | graph cycle check |
| `sequence.addEdit` | commands.rs:2837 | targeted split |
| `sequence.extract` | commands.rs:2872 | reviewed ripple scope |
| `sequence.applyVideoTransition` | commands.rs:2891 | validate both sides |
| `sequence.setTransition` | commands.rs:2909 | recompute after drag |
| `markers.add` | commands.rs:3251 | sequence or source clock |
| `effects.apply` | commands.rs:3838 | exact binding and attachment |
| `effects.setParam` | commands.rs:3939 | stable placement and parameter |
| `effects.moveKeyframes` | commands.rs:4237 | collision and interpolation |
| `effects.setInterpolation` | commands.rs:4246 | supported value kind |
| `clip.synchronize` | multicam.rs:141 | sample offset and selected sources |
| `multicam.switchAngle` | multicam.rs:170 | valid camera map at tick |
| `captions.add` | captions.rs:693 | track language, limits and interval |
| `captions.setText` | captions.rs:745 | current cue and speaker |
| `transcript.removePauses` | transcript.rs:1456 | expose only after checked extraction below |

### Speed, synchronization and linked edits

Offer `app.filmcraft.clip.speedDuration` with sequence, primary clip, explicit linked members, positive
finite speed, reverse, ripple and pitch policy. Resolve durations using native source spans in
`D/lib.rs:1278–1350`. For ripple shift later items once by the largest **signed** duration change,
from each member's old end on its track and the primary's old end on sync-only tracks. Apply the
native caption mapping and recompute fades and cuts. Show any gaps. Reject duplicate tracks, locked
dependencies, incidental clamps, unsupported pitch or ambiguous stream mapping. Reordering the
member list cannot change the primary. A picture effect never invokes this operation.

For FC023 and FC100, page each approved stream under `document.read` and `media.read`. A single
`clip@1` grant cannot span microphones. Pin stream identity, channel labels, sample rate, occurrence,
offset and map. A Job checkpoints per-window scores privately. Report ties, drift and residuals.
Stage `clip.synchronize` with a reference, ordered takes and one signed sample offset per accepted
take. Keep the reference fixed, report any video snap and preserve the audio residual. An ambiguous
take stays unplaced. Reject an unavailable exact offset, unsupported drift, or a changed take on
acceptance. Stage picture-only `multicam.switchAngle` by sequence, occurrence, angle and tick
without interrupting the mix. Review one bounded edit, including all displaced items. Reject a list
too large for that draft. A separate picked-file import must rebind every source and show omissions.

### Two sequences and a reviewed ripple

For a pancake edit, pin the source sequence, range and revision independently of the destination.
Preview an insert, overwrite or nested reference with explicit track mapping, rate conversion and audio mapping.
Copy with fresh clip and placement IDs. Keep a nest as a reference. Reject a nest cycle.
If either revision changes during review, discard the draft. Undo affects the destination once.

`E/transcript.rs:74,1119–1136` and `D/transcript.rs:68,225,299,313` project words and delete ranges.
The bulk helper can touch every unlocked A/V track. Do not expose it as a scoped command unchanged.

1. Read the named sequence under `document.read`. Bind a word to the transcript revision, stream,
   clip occurrence, source interval and mapped sequence span. `D/transcript.rs:68–107` skips reversed
   and held clips and can suppress a lower track's word at its midpoint. An apparent gap proves no
   silence. Require complete evidence for the selected speaker and intervals or refuse.
2. A `doc.checker` uses `cx.fix` with `Propose` and `document.propose`. A panel can show the result.
   An editing command instead needs `document.edit` and a reviewed draft. Snap padded pauses inward
   and selected spoken words outward to frame **indices** then use `tick_of` at each boundary.
   Discard empty pause candidates. Do not add a rounded frame duration (`D/transcript.rs:197–244`).
3. Submit `tx.timeline()?.extract(sequence, &tracks, &spans)`. Follow the [closure and refusal
   rules](../document-api.md#72-timeline). Keep synced caption text across surviving pieces
   (`D/captions.rs:332–354`). Preview every shift, split, cue, transition and duration delta. Pin
   acceptance to the complete diff, project, sequence, revision, grant and track policy.
4. Validate privately before native publication. Buffer selection and events until success. Failure
   at change two or cancellation leaves history, focus, editor state and both sequences intact.
5. Remove frames [10,12) and [20,23) from [0,32). Source spans [0,10), [12,20), [23,32)
   land at [0,10), [10,18), [18,27). A targeted item at 40 moves to 35.
   An untargeted, unsynced item at 40 stays put. A synced cue [9,24) becomes [9,19).
   Verify A/V link pairs, captions, transitions and one undo.

## 4. Compute integration

Use [compute](../compute.md) and [engine](../engine.md) for plan execution and isolation.
One binding snapshot travels from request to preview, export and cache publication.
Make a failed or pending result explicit before any code can infer success from an image or a nonempty byte
vector.

### Picture stages

1. Resolve enabled placements before evaluating `P/track.rs:231–236` or `R/plan.rs:260–279`.
   Count an unavailable active placement as requiring processing. Keep the user's explicit bypass separate.
   A missing definition currently disappears from several filters and can wrongly select a fast path.
2. Route generators through `M/generators.rs:51,152,167`.
   Publish size, duration, frame rate, alpha and optional sound independently. A still can have unbounded handles.
   Define continuous time for generators and preserve the requested sequence-to-source mapping.
3. `R/lib.rs:580–646` chooses scale, graphic direct drawing, plain media or a base layer.
   Suppress direct graphics and plain-media return whenever a stack requires work.
   For normal footage resolve source/proxy, field interpretation, color and interpolation in `R/lib.rs:696–738`.
   An interlaced source that the user interprets as progressive delivers woven rows on the source grid at full
   scale, untouched, with field order and field times in the frame facts (D98). The effect sees them before Motion.
4. Insert `raster.effect` and `color.transform` in the ordered non-intrinsic stack at `R/lib.rs:655–662`.
   Use one checked dispatcher in place of the void outcome in `R/effects.rs:118–130,508`.
   Run an enabled placement exactly once despite a repeated definition. Preserve native effects on either side.
   A nested entry (`Op::Entry`, D84) is a node of the outer plan: an entry of the same package or a host built-in
   effect, at most `nest.depth` (4) deep. Its `Published` parameters appear as the outer placement's own, with
   stable ids kept in the typed `Compound` and host-owned lanes (D129).
5. `R/mask.rs:170–209` mixes each masked result with its original on all four channels.
   Apply opacity masks afterwards, then Motion placement and layer opacity.
   Withhold mask geometry from the Processor under D180. A guest never reapplies host coverage.
6. For `raster.blend` intercept destination blending in `R/blend.rs:262–279` and the device blend path in
   `G/lib.rs:70`. Use the placed premultiplied layer and a read-only snapshot below it. Eliminate neither input as
   opaque.
7. In `R/lib.rs:346–391` an adjustment sees the composite below in sequence space.
   Its current FxCtx has no environment. Offer only explicitly resolved inputs. Do not invent a source item.
   Read halos outside the transformed adjustment region before applying opacity, mask and transformed frame
   coverage. Normal replaces the underlying result by weight. Other modes composite the weighted effect over the
   original.
8. Recurse into nests and multicam using `R/lib.rs:327–335,743–792`.
   Key each chosen angle by source, camera-to-track map and occurrence. Detect cycles before recursion.
   A child failure must reach the parent even if the current guard could return an empty canvas.
9. For `motion.modifier` evaluate title glyph or graphic-copy transforms before drawing in
   `R/graphic_clip.rs:509–516`. Both direct-vector and rasterized graphic routes use the same sampled geometry.
   Keep caption burn and delivery overlays at their native output stage.
10. The export stage runs once per output frame after the sequence render and before output placement
    (`X/pipeline.rs:254,288–350`). With `extent@1` it may return another grid, which becomes the frame that
    placement, overlays and the encoder receive. Freeze the [negotiated grid](../compute.md#grids-extent-and-demand)
    before encoding. A later frame with another size fails the stage. It never runs in the monitors.

### Clocks

`crates/time/src/lib.rs:10` re-exports the pinned clock of 254,016,000,000 ticks per second.
Keep the exact host timestamp and sample identity even when projecting to Processor ticks at
705,600,000 per second. One Processor tick spans 360 native ticks.
Use native rational FrameRate and Tick through resolution. Drop-frame is display numbering only.
Convert to normalized progress or seconds at the last operation that needs it.

| Clock | Mapping | Counterexample |
|---|---|---|
| Sequence | presentation tick, sequence rate, work range and timecode origin | trimming an earlier clip changes absolute-time effects |
| Clip elapsed | sequence tick minus TrackItem.start | source In can be nonzero |
| Moving media | P/track.rs:210–220, rounded absolute speed × elapsed plus source In | reverse starts one tick below the exclusive source end |
| Shown media | P/track.rs:194 plus R/lib.rs:708–714 | reverse aligns to media frame, a hold overrides moving media |
| Effect and Motion | P/track.rs:202 | Hold Filters on freezes keys at held media time, off lets keys advance |
| Interpolated sample | R/lib.rs:726–738,812–857 | source rate differs from sequence, next sample can cross a handle |
| Audio | sequence sample index and rate, then clip mapping | a frame boundary can fall between samples |

Preserve video source timestamps for variable-rate media. Never infer the second sample from a nominal frame index
alone. `source_time_at` explicitly ignores remapping keys. Require a validated map for any nonconstant remap or
refuse it. Treat reversed source playback and reversed transition progress independently.
Apply [D131](../compute.md#time-dependencies) once to the host source instant. Hold Filters affects
keys independently. Track the original occurrence and branch through reverse and repeated time.
For a two-second hold compare four clocks at its start, middle and end with Hold Filters both ways.
Require an exact presentation bracket or a declared finite exposure. `R/lib.rs:729–736,830–838`
can return the first picture after a failed second read or skip the next at source Out. For a required
pair fail instead. Preserve timestamps through proxy selection, cold seek, stepped replay and export.

### Transition admission and dispatch

Apply the [shared progress and missing-side rules](../compute.md#time-and-stages) under D98
and D131, including the binary32 interior bound.
Use one host resolver below preview, apply, default transitions, trim and render.
`E/commands.rs:5346,5431,5446` and `E/sequence_extras.rs:130,149,195` cover different entry points.
`D/transitions.rs:60,100,120,167` constrains span and alignment. Timeline occupancy alone does not guarantee spare
media.

1. Resolve ordered endpoint ClipIds, track, adjacency, lock state, alignment, cut and half-open span.
   Require a positive frame-aligned span and reject conflicting replacements unless previewed in the transaction.
2. Resolve bounds using `E/lib.rs:1678–1706`. A restricted subclip starts at its In and ends at its Out.
   Walk parents with cycle detection. Distinguish finite, intentionally unbounded, offline, pending and unknown.
   A missing parent must not inherit the unlimited semantics of a still.
3. Map every needed sample, including any additional temporal and interpolation reads.
   Validate the source range even outside the visible clip interval. For nonmonotonic maps validate interior
   extrema too. A missing handle rejects the operation. Offer a shorter validated span as a separate user choice.
   Never freeze, repeat a frame, wrap, silently shorten the sequence or substitute black to hide insufficient
   media.
4. A missing side is valid only when the entry declares that side empty, at a single clip edge. A failed decode is
   a distinct error. Refuse a disabled required endpoint. A pending web decode can resume against the same
   snapshot and returns `Pending` to an edit that needs it.
5. Obtain each endpoint after its effects, Motion and opacity on the same output grid.
   An adjustment endpoint samples the same backdrop for both evaluations (`R/lib.rs:247–278`).
   Pass progress (t − start) ÷ duration as in `P/track.rs:290`: 0 on the first frame and never 1 inside the span.
   Keep SDK sides chronological. For reverse, pass the direction to the entry. Only the asymmetric
   kernel swaps complete ports and complements progress, matching the native treatment at
   `R/lib.rs:268–277`. Do not also reverse in the planner or reverse the clip clocks.
6. Dispatch the bound transition before string lookup in `R/transitions.rs:49–72`.
   An unknown ID currently falls through to an ordinary mix. That fallback is forbidden for unavailable
   placements, which show a marked cut. Two sides composite normally. Preserve the surviving blend mode for a valid
   single-sided fade.
7. Validate again after a trim, slip, speed change, source replacement, angle switch or proxy relink.
   Reject an invalidating edit atomically or include explicit transition removal in the reviewed change set.

**Frame-coded proof.** At 24 fps cut at 24 with span [22,26), A starts at sequence 0 and source 4.
B starts at sequence 24 and source 8. The resolver must produce this table on every backend.

| Sequence frame | A source | B source | Forward progress |
|---:|---:|---:|---:|
| 22 | 26 | 6 | 0 |
| 23 | 27 | 7 | 0.25 |
| 24 | 28 | 8 | 0.5 |
| 25 | 29 | 9 | 0.75 |

Frame 26 belongs to B alone. Test the mathematical endpoint 1 separately.
Set B's restricted In to 7. Frame 22 now rejects the original span without altering history.
Test a missing A tail, reverse speed, held B, VFR and a failed interior decode.

**Alpha proof.** At halfway between opaque red and half-alpha blue on transparent black expect (0.5,0,0.25,0.75).
Drawing A at full opacity and then B at half opacity yields (0.75,0,0.25,1).
Compare the direct mix in `R/transitions/legacy.rs:18–34,95` with `R/plan.rs:466–474,706–737,771–784`.
Use an explicit two-input operation. Refuse the opacity shortcut for a plugin dissolve.

### Pixel and spatial contract

- `R/image.rs:1–46` supplies linear premultiplied RGBA32F without a color tag. Offer `Layout::Rgba32f` only (D93).
  Obtain actual transform metadata from `R/colorman.rs:20–34,69–93`.
  A float source already linear skips transfer decoding.
- `crates/color/src/transform.rs:3–18` maps 1 to SDR white or HDR reference white at 203 cd/m².
  PQ and HLG working modes still deliver linear pixels here.
  Resolve primaries from the full pipeline, including wide-gamut SDR (`crates/color/src/spaces.rs:418–424`).
  Keep highlights, negative values and alpha until the requested output conversion.
- `R/graphics.rs:23–35`, `R/graphic_clip.rs:509–516` and `crates/captions/src/burn.rs:21–32,68`
  linearize graphic colors. Require explicit conversion into the receiving primaries before mixing.
  Verify saturated BT.2020 child content in a BT.709 parent. Reject unqualified mixed spaces.
- Map source pixels through pixel aspect, Motion, reframe and output scale (`R/lib.rs:472–545,590–646`).
  The longest basis vector times output scale requests between 1/64 and 1. The decoder can return another size.
  Preserve actual width and height, signed origin, row stride, independent sampling ratios and the native
  placement matrix. Existing placement and mask scale derive from width. Only effect size caps its ratio at 16.
- `crates/frame/src/lib.rs:282–305` uses power-of-two decimation through 16.
  A full-size 101×99 frame at half scale becomes 50×49. Graphic and nested images can be 51×50.
  Test either side of the threshold with non-square pixels. Derive ROI from actual allocation.
- Inverse-map the output crop, expand by declared halos and sample support, round outwards and clip to available
  source. Start with fixed output bounds. Allow growth only after Motion, masks, compositing and caches carry the
  signed extent. Refuse a required expansion if the receiving stage cannot hold it.
- No camera, light, depth, motion-vector or ID plane is supplied: `aux-channels@1` and `scene@1` are not offered
  (§2.2). An explicit depth clip is a `layers@1` reference and needs `media.read`. Motion can be estimated by graph
  flow. A decoder source option selects which named EXR layer a clip shows; that layer then travels as ordinary
  picture. An ID or coverage layer must be resolved to a matte clip by the decoder, never put through color or
  interpolation as raw bits.
- A plan that needs more than `memory.pool` allows is tiled by the host or refused before allocation (D62). An
  entry declares its need under `memory.declared` (up to 4 GiB).

### Temporal and accelerated execution

Use the source, upstream stack and track distinctions in `R/vfx.rs:47–55,85,153–159`.
A self-read ends immediately before the current placement at the requested time.
Resolve referenced clips or tracks with `media.read` even when hidden. Include them in dependency checks.
A plan reads at most `temporal.samples` (32) samples inside `temporal.window` (±10 s) of the mapped source time,
plus at most `temporal.anchors` (4) frames anywhere in the clip through `temporal.anchor(g, input, time)` (D82).
`Op::LayerAtlas` gives one clip at up to `temporal.atlas` (32) times, charged once. A retime entry declares its
`time_map`, and the host resolves the source times each output needs before it validates handles. Clip duration
stays a host edit.
Detect cycles across nests and adjustments. Adjustment history requires a verified earlier backdrop. Otherwise its
offer excludes that read.
Key `R/vfx/temporal.rs:681` CorrectedCache by actual decoded sample and correction history.
For simulations state travels in `feedback@1` history and the host checkpoints in the store by placement,
occurrence, step, seed, implementation, state schema and cumulative upstream inputs (D83).
Restore the last matching predecessor on seek. Missing history triggers replay from an earlier valid state or origin.
`replay.interactive` (32) and `replay.offline` (4,096) bound recent retention. A distant cold seek can
require bounded continuation with cancellation ([D130](../compute.md#7-cpu-kernels-and-simulation)).
A preview quality checkpoint never initializes final output.

`sound@1` gives a pixel plan `sound.sound(g, source, window)`: a window of the clip's own audio at the mapped source
time, from `R/audio.rs:213,305`, as a buffer input. Audio of another clip or track needs `media.read`.

Whole-clip analysis is a Job, not a plan. Under `common::OwnFrames` it pages every frame of the clip its placement
sits on, in order, with no `media.read` (D60, D82). It writes its result under `common::OwnData` as placement data
or a blob (§6). The native stabilizer (`E/stabilizer.rs:33`, `R/vfx.rs:234`) is the model for this route.

| Planner branch | Implementation decision |
|---|---|
| R/plan.rs:248–279 | test transition and chain eligibility against every binding before filtering |
| R/plan.rs:283–320,334–400 | route unsupported adjustment to whole-frame CPU composition |
| R/plan.rs:409–498 | check both sides and nested dependencies before flattening |
| R/plan.rs:526–595 | first clip proof materializes a CPU layer for the device compositor |
| R/plan.rs:692–742,771 | execute the same resolved operation in CPU plan playback |
| G/lib.rs:53–70 | distinguish RGBA16Float accumulation and gamma-encoded RGBA8 display from canonical float input |
| G/export_renderer.rs:155,181 | qualify float and direct RGBA8 independently, including alpha |

Prefer graph kernels for the glow, flow and resample. A custom kernel uses tiled CPU buffers.
Keep shader chains resident and include device capabilities, precision and shader interface in the program key.
Run shader-only plans on real or software wgpu. Decline unsupported device paths before any output is accepted.
If half precision cannot meet a pass's range or error contract, run a qualified higher-precision path or fail.
Native codecs or solvers require the contained desktop helper and `native`, within `helper.memory` (512 MiB) and
`helper.threads` (1 by default, up to half the cores and at most 8 when declared). No web native binding.
A cancelled partial canvas (`R/lib.rs:239–243`) or zero-sized failed allocation is never a completed frame.

### Media, streams and delivery

- **Range reads (D63).** An `io.importer` or `io.codec` reads a picked or linked source through
  `FileRef::read(range)`, served by `ByteReader` (`M/reader.rs:15,315`), at most `file.read` (4 MiB) per read and
  with no cap on file size. A camera original of any length is never copied to be opened. The host checks
  identity, size and modification stamp against `MediaIdentity` and `FileStamp` (`P/item.rs:101,112`) on every
  read and returns `FileError::Changed` on a mismatch. `FileRef::snapshot()` is for small sidecars only, within
  `file.snapshot` (512 MiB).
- **Stream identity (D72).** An importer reports every stream it finds: id, kind, clock, layout and timestamps.
  Keep the existing list at `M/lib.rs:170–193`. Add stable ids and presentation timing on the
  project media and map `R/audio.rs:250`'s ordinal through those ids. `P/source.rs:64–87` describes
  availability. Reject an ambiguous reorder on relink. Rebuild affected proxies and waveforms. The codec entry demuxes its own container from the
  ranges it reads. The host does not need to know the container.
- **Decoder source options.** A codec's generated parameters are stored on the media master, as raw settings are
  today (`M/raw.rs:26`, `E/raw_settings.rs:86`). Proxies, thumbnails, waveforms and caches key on them. Changing
  one marks dependent proxies and placement analysis stale.
- **Joined output (D72).** An `io.exporter` takes `Streams`: picture and sound together in presentation order from
  `X/pipeline.rs:254` and `X/audio_out.rs:236`. Or it returns a `MuxPlan` of encoded packets, shaped like
  `EncodedPacket` (`X/registry.rs:10`), for the host container writers (`X/mkv_out.rs`, `X/mxf_out.rs`). Stream
  ids, clocks and timestamps from import are preserved. Output files have no size cap (`output.file`). The host
  keeps `disk.reserve` free. An exporter may read back its own staged output by range (D103).
- **Publication (D76).** Stage every file on the destination volume, then publish as one `Publication`.
  Default to `Publish::AllOrNone` with [guarded recovery](../permissions.md#output). A declared
  `Publish::PerItem` batch may keep finished items. Each item includes its sidecars.
  Each file gets a `Receipt`. The host's "show in folder" button sits on the receipt and nowhere else (D99).
- **Saved locations (D64).** A watched folder, a LUT folder or a delivery root is a saved `Location`
  (`cx.location(name)`) that survives closing the project. `FolderRef::list(page)` pages it within `folder.page`
  (1,000 entries per page).
- **Clipboard (D99).** A plugin reads and writes plain text only, within `clipboard.text` (1 MiB) per gesture.
  FilmCraft offers no image clipboard format to plugins. Copying a monitor frame and pasting an image stay the
  app's own commands (`E/paste_media.rs:19`).

### Monitor, preview and delivery coverage

| Consumer or bypass | Admission and publication |
|---|---|
| U/frames.rs:24–42,80–110 and U/panels/monitor.rs:537 | separate Source item, clip, Program sequence and live-alpha requests |
| U/frames.rs:1539–1580 and R/multicam.rs:93,129 | validate camera-grid pages and angle thumbnails individually, never cache the missing-image 1×1 substitute as a good frame |
| U/frames.rs:1496–1557 | keep captions separate from flattened preview content, verify one overlay in both planned and direct display |
| U/frames.rs:44–56 | distinguish smaller bin, timeline and Media Browser thumbnails from playback and scope requests |
| R/lib.rs:792,860 | render_clip and render_item must honor the target's own scope, never inherit unrelated Program effects |
| U/frames.rs:1215,1397–1462 | nearest, prefetch, worker and cooperative rendering reject old generations |
| U/frames.rs:1496–1563 | gate both encoded preview shortcuts before provider selection. Apply captions exactly once |
| E/previews.rs:476,530,638,704 | segment memo, decoder, render selection and In-to-Out writers use the same dependency set |
| E/proxies.rs:238 | proxy creation preserves source interpretation, decoder source options and codec pin, avoid baking clip effects into a source twice |
| E/keyboard.rs:573,624 and U/menus.rs:365 | Export Frame chooses monitor, time and original full-resolution provider explicitly |
| E/color.rs:506 and E/graphic_templates.rs:602 | validate direct PNG stills and template posters outside the queue |
| E/export_tools.rs:509,545,565–573,661 | preflight before caption sidecar, quick export, direct and asynchronous paths |
| E/export_tools.rs:798,1008,1143 | check enqueue, pump and retry. A renamed retry destination needs a new review and run stamp |
| X/run.rs:76,113,139,206 and X/lib.rs:22–27,85 | cover synchronous, threaded, movie, MKV, MXF, sequence, GIF, still and audio-only output |
| X/pipeline.rs:254,288–350,388,416 | direct RGBA8 can return before finish. Decline it whenever required float processing or an export stage would be skipped. Force each route independently |
| X/job.rs:163,205 and apps/filmcraft-web/src/host.rs:168–213 | pin exact staged bytes by publication ID. Two writes to one path before flush must never deliver the second payload twice. Neither queueing nor a page handoff proves file publication |
| X/registry.rs:101,237 and X/audio_out.rs:236 | approved encoder factories consume validated frame and channel layouts, drain before success |
| E/interchange.rs:179 and E/aaf_omf.rs:411,444 | interchange reports unrepresentable placements and requires explicit bake or cancellation |
| E/captions.rs:466 and E/transcript_export/mod.rs:148 | standalone timed text preserves sequence origin, speaker and selected tracks |
| E/project_tools.rs:852,874 and E/color.rs:176 | selection, ALE and LUT outputs revalidate source set and representability |
| E/graphic_templates.rs:444 and E/export_tools.rs:1407 | template and preset writers retain declared dependencies without grants |
| R/lib.rs:792 for `ui.preview(..)` | the host preview uses the plan an export would use, with overrides applied to a private copy, and gives the entry no pixels |

Before publication require complete coverage, current grants, successful codec flush and a staged set of all
sidecars and outputs. Before handoff, revoke, error or cancel discards the affected set
and leaves earlier deliveries intact. After handoff, [reconcile](../permissions.md#output)
the whole winning set including sidecars. Stop later items and block retry on uncertainty.
A browser pending decoder may resume asynchronously. Do not publish placeholder black frames.

### Cache and audio paths

- Live images and plans key by target, frame, size, revision and draft (`U/frames.rs:60–72,394–421`).
  Add binding generation, proxy identity, actual samples, precision, transform, scale, crop and view mode.
- `E/previews.rs:476–530` memoizes segment lists against the project. Also key on the binding and dependency
  generation. Version persistent hashes in `R/preview.rs:49,112–134,161–198,301–376,540–555`.
  Fold digest, placement, parameters, clock dependence, masks, read windows, nested sources and camera mapping.
  Fold placement data version, blob digests, read ranges and `DataState`.
  Include absolute time where required even when a segment moves unchanged.
  Change a disabled matte track or remap the chosen angle with unchanged visible tracks. Both must miss.
- Encoded previews flatten over black. Bypass them for alpha, analysis requiring linear floats, and mismatched
  quality. Gate existing disk results before display as well as new completions. Preserve useful cold caches across
  undo by content.
- Clip processing enters `R/audio.rs:244–253,347–351,369–373` before clip gain and intrinsic
  Volume and pan. Check with a nonlinear insert so reversing the stages changes the result. Preserve
  varispeed, pitch-preserving stretch, transition gains and nested audio. Check `R/audio.rs:398–446`
  for speed clamping and pitch fallback before promising a joined edit.
  Bind track, submix and master effects in `R/mixer.rs:334,389,567,788,890`.
  Retain send order, live overrides and sample-accurate automation. Never drop animated insert values during strip
  construction.
- Feed planar f32, sample rate, channel order and sample-offset events. Keep 5.1 L/R/C/LFE/Ls/Rs distinct.
  Qualify each additional discrete layout separately. Mix down only after inserts.
  Withhold web live DSP pending §11.6 of the engine. Test offline jobs separately in a worker.
  Pre-grow block state, compensate declared latency at parallel joins and drain tails once at output.
  A live block makes no host calls, allocates nothing and runs no graph (D9, D85). Spectral work in an
  `audio.effect` uses the `craft::dsp` transform inside the pinned instance (X-105). A learned insert must independently meet the DSP
  limits with its own compiled arithmetic. `inference@1` serves audio only in separately admitted Jobs,
  never in an insert, even during export. See the [audio cases](../needs/checks/model-contract.md#workflow-checks).
  Invalidate stream state on seek, input change or new automation.
- With `clip@1` a Job scans only bound source ranges. The effect reads prepared results by source tick and keeps
  per-clip placement data that follows splits, moves and copies (D86). Its editor is a `ui.lane` or `ui.page` in
  `clip-editor`, in clip time.
- Playback and scrub at `U/audio.rs:55,68` route through `E/previews.rs:375,410–460`.
  Exercise cached audio, partial live fill and full graph mix. Key disk audio by inserts, layouts, route,
  automation and history. Cover meters (`U/panels/meters.rs:89`), waveforms
  (`U/panels/timeline/waveforms.rs:184`), rendered audio (`E/previews.rs:752`) and `X/audio_out.rs:236` for
  offline and muxed output. Test AAC, MP3, WAV, AIFF and FLAC paths independently. A completed block past
  `audio.deadline` is retained for an open destination and marked on the peak and p99 meter (D120).
  Retire the batch on a missed handoff. Substitute dry input for a missing helper slot, preserving bus alignment. A trap or `audio.stop` bypasses the placement visibly. Final output
  waits for complete processing or fails. A live dropout never enters an offline render cache.

## 5. UI integration

Use [UI](../ui.md) for the shared Plugins window, views and input.
Expose install and per-entry state in Home and Settings. Keep active and unavailable contributions
distinguishable.

- `U/panels/effects.rs:87,296` merges owned descriptors with native search, favorites and presets.
  Drag a clip effect onto a clip and a transition onto a cut. Show proposed sources and missing handle lengths
  before drop. A package with one unsupported transition can still supply an applicable grade.
- `U/panels/effect_controls.rs:161` and `U/panels/effect_controls/rows.rs:55,82–91,144`
  render a missing row even when definition lookup fails. Retain saved identity, reason, bypass, locate and remove.
  Keep setup, mask and animation sections. Replace index-based graph identity with placement and stable parameter
  ID. The row header carries the host's stale-data badge when `cx.data_state()` is `Stale` or `Missing`.
- `U/panels/effect_controls/values.rs:44,265` and `graphs.rs:73` there share host interpolation with
  `P/keyframe.rs:162`. Convert time through `effect_time_at` for add, move, toggle and curve display.
  For many-to-one holds show the shared key explicitly. Do not offer arbitrary expressions.
  A procedural modifier or baked keys handles repeatable motion. Mixer values use their automation clock.
- Editable points in a monitor belong to a tool or to `interact@1`, never to `ui.overlay` (X-103). A processor
  that lists `interact@1` draws handles bound to its own parameters. A passive `ui.overlay` draws guides and
  tooltip regions only.
  Keep Program points in sequence units, Source points in source units and effect handles in pre-Motion owner
  space. Compose display scaling, letterbox, pixel aspect, Motion, reframe and proxy-to-source transforms.
  Invert the exact displayed transform for pointer events. Freeze its revision for a gesture.
  Cancel on monitor switch, seek that changes the target, lost focus or a singular transform.
- Add rail tools at `U/panels/tools.rs:30,45`. Offer clip and track context commands at
  `U/panels/timeline/menus.rs:149,476` with the clicked object and selection separately.
  A lane receives only visible rows, zoom, scrolling and time bounds. Draw transient cut ghosts outside project
  history.
- A `ui.page` opens in `dialog` or `workspace` unbound, bound to a command's draft with
  `cx.open_page(page, Bind::Draft(draft.id()))`, or bound to a placement with `Bind::Placement(id)` (D78). The page and
  the Program monitor show the same pending state. OK commits once. A command opens its bound page as its last
  act (D102).
- `ui.preview(&Preview { source, overrides, region, scale })` shows the host's own render of
  `PreviewSource::{Placement, Entry, Stack}`. The pixels go to the screen, never to the plugin, so a preview needs
  no permission. Start with `Overrides::none()` and call `set` for each typed value. Preview the bound
  placement or use [an entry reference](../ui.md#39-preview) on the chosen clip or cut. Allow at most
  `ui.preview.thumbs` (64) thumbnails and `ui.preview.full` (4) full-scale previews per mount. `Item` and `Plan`
  sources are not offered.
- Support stacked sequence views with independently pinned source/destination selection and playhead.
  Preserve host transport shortcuts and text focus in floats. One completed drag commits once through native
  history.
- Add dock panels at L2. At L3 extend controls after a group, the Media Browser toolbar, Timeline badges and
  Export sections. Allow `ui.replace` for Info first at `U/dock_ui.rs:79,542,611`.
  Decode missing-provider keys before `U/dock.rs:265–269` skips unreadable layouts. Preserve the native
  Info key. Offer the same single selected name as EffectCraft, with separate consent. Disclose loss of
  media and sequence detail. See the [locked UI paths](../research/ui-audit.md#settled-input-and-saved-places).
  Qualify Effects and Scopes later by testing native search, unavailable rows and scope refresh independently.
  Restore the native body without loading guest code. Retain chrome, queue controls, the export start
  confirmation, monitor transport, consent and save dialogs.
  Hidden bodies make no idle calls. Give each projection its own scroll, focus and image leases.

## 6. Persistence

Use [persistence](../persistence.md) and the [paired format trace](../../redesign/pair/formats.md).
A typed EffectInstance currently stores a definition string and keyed parameters.
Unknown fields can disappear on rewrite. Neither optional analysis nor an extra map entry protects authored state.

1. Add `v22_to_v23` in craft-libs. Check schema before projecting into native structs.
   Existing built-ins keep their wire shape. Add a discriminated live variant that cannot decode as the old
   required string. Keep schema-22 readers from accepting a new live project. Test an actual old read and save
   attempt.
2. Allocate numeric placement IDs independently of ClipId in `P/lib.rs`.
   Include them in maximum ID, next ID, serialization, equality, dirty state, copy, split and collision checks.
   Trimming preserves identity. A duplicated clip gets fresh IDs. On split retain the left identity and remap the
   right. Preserve source-time keys across both sides. Recalculate instance-local state and downstream links.
3. Store records at the owning ordered effect or insert, including Transition.effect, track, submix, sequence
   master audio, source graphic and adjustment. Attach generated source data to its project item and imported
   codec identity, stream ids and decoder source options to the media source.
   Remap copies at `E/commands.rs:4795,4829,4876`. Preserve opaque state through cut and paste.
   Keep one template definition with explicit per-clip overrides. Do not duplicate values in a global placement
   table.
4. Keep package and entry IDs, kind version, saved-state version, package version and digest.
   Evaluate the frame's single set of keyed lanes through native animation. Keep native masks. Store typed links, opaque bytes and fallback with that placement.
   Protect stable choice IDs across labels and locale changes. Preserve unknown segments unchanged.
   Presets in `E/presets.rs:537,685,744,816` retain pins, map key origins and allocate new placement IDs.
5. Placement data is one typed value per placement within `placement.value` (16 MiB).
   Store it as a managed asset. Keep its type, version, asset key, digest and stamp in the frame (D59).
   Named blobs live in the project folder's managed store, in `blob.page` (1 MiB) pages up to `blob.bytes`
   (4 GiB) each, referenced by digest. `data.document` (1 GiB per package per project) bounds the total. Folder
   checkpoints and history keep the bytes they still refer to. The native `StabilizerAnalysis`
   (`P/effect.rs:127`) keeps its own field.
6. Analysis validity (D61). Each analysed input carries a host-written source stamp: rendition fingerprint from
   a verified immutable source version or content digest, stream, source ranges and time map.
   `MediaIdentity` narrows candidates only. A same-size edit in the middle must invalidate the result.
   Charge source verification to ingest or a cancellable Job. Withhold reuse without evidence. Samples are keyed by source time, never by sequence time. The plan
   reads `cx.data_state()` and the host badges the placement.

   | Edit | Effect on stored analysis |
   |---|---|
   | Split, razor, Add Edit | Copy the placement to the right side and share the blob. Each side resolves its own source times |
   | Trim, ripple trim, roll | Keep covered samples. A source time newly exposed by the trim is `Missing` until analysed |
   | Slip | Keep. The clip now shows other source times; uncovered ones are `Missing` |
   | Move, slide, lift, extract, track change | Keep. Sequence position is not part of the key |
   | Speed, reverse, frame hold, time remap | Keep when the entry declares source-keyed data. Otherwise `Stale(StaleReason)` |
   | Relink to other media, replace footage, new interpretation or decoder source option | `Stale` with the cause |
   | Attach or detach a proxy, switch the monitor to proxies | Keep. Analysis reads the original when it is online and the stamp names the rendition analysed |
   | Change an upstream effect or mask that the analysis read through | `Stale` with the cause |
   | Nest, copy and paste, duplicate, multicam flatten | Copy the record and share the blob by digest |
   | Clear data, absent blob | `Missing` |

   A Job that commits analysis compares the stamp at commit with the stamp at start. A changed stamp rejects the
   result. Require the same placement generation, pin and live authority at adoption, even if undo restored
   the same input. An unrelated edit elsewhere in the sequence can leave these dependencies intact.
7. `F/project_folder/overlay.rs:12,54` can replace arrays without unique numeric IDs.
   `editor.rs:318` can emit typed records. Make opaque preservation independent of overlays.
   Include placement equality in checkpoint reuse and record transfer. Advance folder layout to 3 at `mod.rs:120`.
8. Check both live and historical versions before extracting items in
   `F/project_folder/recovery.rs:111–140,189–241`. Reject a newer historical cut under an older live envelope
   before restoration or checkout. Upgrade both through the format chain or leave everything untouched. Cover
   backup, move and recovery copies.
9. Replace empty-on-error encoding with checked staged writes for `E/commands.rs:5634,5749`,
   `E/autosave.rs`, `E/project_manager.rs`, `E/project_tools.rs` and folder checkpoints.
   Reject duplicate keys before conversion, over-limit expansion and ID exhaustion. Keep originals on failed
   validation. Before the first incompatible save preserve a verified source copy. Never
   let the autosave option to update the original bypass this step. Report the timestamped
   backup, recovery generation and primary save [independently](../persistence.md#save-outcomes).
   Put new recovery generations outside the old scanner's tree. Switch one guarded pointer
   to a verified snapshot and its matching metadata. A checkpoint can be read outside the
   folder manifest. Gate its index and embedded schema, reject duplicate item IDs before
   map insertion and resolve a failed publish acknowledgement before reclaiming its spans.
10. Open inertly. A changed digest remains unavailable pending explicit approval and migration of a copy.
    Preview missing effects with labeled bypass, titles with a matching baked fallback and transitions with a
    marked cut. Never publish those diagnostic substitutes as clean output. Rebind in one undoable transaction.
11. Saved locations and the store (`cx.store(Scope::User)`, `cx.store(Scope::Project)`) live in the host profile
    and beside the project folder, never inside `.fcproj`. The store holds caches within `store.cache` (1 GiB) and
    indexes within `store.index` (256 MiB). `Scope::Library` is not offered.

## 7. Required changes

S <200, M 200–799, L 800–2,499, XL ≥2,500 handwritten lines per item including its tests.
The adapter estimate from [adapter.md](../adapter.md) section 11 is 230 lines at L0, 1,160 through L1, 2,150
through L2 and 2,420 through L3, under `adapter.lines` (2,500 lines). S2 recomputed desktop L2 from the 46 W06
seams with shared helpers and 200 unassigned lines at about 2,515 lines (X7, paper arithmetic), 15 lines over
`adapter.lines`. Before L2 lands, move the repeated projection, checkpoint and page-frame code named in the "From
EffectCraft" column below into the kit or craft-libs, and count again from code. An adapter over the limit does not
land.
Measure engine, format and test changes separately.
The kit owns gates, descriptors, plan execution, stream state, plugins UI, conformance and provider lifetime.

### Changes to make once in craft-libs

1. **L · format, fcproj-format, doc and atomic.** Reuse the shared record codec, `StableIds` and blob page store
   from EffectCraft. Add migration 23 and header-only inspection.
   Test v22 upgrade, refusal of newer records and interrupted staged output.
2. **M · time, timeline and key bridge.** Share typed animation and stable identity conversions.
   Round-trip fractional frame rates, negative offsets and channel automation without moving keys.
3. **L · frame, gpu and audio.** Reuse typed color, stride, scale, channel layout and lease checks.
   Reject an invalid plane, mislabeled view and late fence. Compare 5.1 channel impulses.
4. **L · behavior, ui-panels, ui-contract, menu, keymap and automation.**
   Reuse keyed panel slots, the import and `workspace` frames, command exposure and input origin from EffectCraft.
   Add the `clip-editor` frame shared with SoundCraft.
   Restore a missing float and reject synthesized consent at FilmCraft's actual pin.

### Changes in this app

1. **M · Cargo.toml, crates/plugin-adapter, apps/filmcraft*, E/lib.rs.**
   Inject one immutable offer per build target and one binding generation per session into interactive, CLI and
   browser paths. Enable the EffectCraft glow without sharing EffectCraft's grants or changing package or module
   digest.
2. **M · E/settings/schema.rs:575–580, E/autosave.rs:187, U/panels/settings.rs and U/panels/home.rs.**
   Replace the restart placeholder and retire any developer preference as an activation mechanism.
   Keep `E/prfpset.rs` as a data translator only. Unknown third-party IDs stay reported and inert.
   Verify local install, offline restart, disable and a preset that attempts to select unavailable code.
3. **L · P/effect.rs, P/track.rs, E/commands.rs:471,5106 and E/presets.rs.**
   Resolve exact bindings and generated descriptors without global strings.
   Apply twice, reorder, animate the second and delete the first. Verify the surviving graph and mask.
4. **L · P/lib.rs, P/sequence.rs, P/graphic_design.rs, F/lib.rs, D/lib.rs and E/commands.rs.**
   Add schema, stable placements, placement data, source stamps, copy and split semantics. Compare save/reopen
   with absent package and unknown state. Force ID exhaustion and a duplicate on import. Preserve the original.
5. **XL · F/project_folder, E/autosave.rs, E/project_manager.rs and E/project_tools.rs.**
   Advance folder layout and guard mixed revisions, transfer, checkpoint, recovery and the blob store.
   Change A while B contains unknown bytes. Verify B survives restore, old checkout refusal and a failed write.
6. **L · R/lib.rs, R/effects.rs, R/mask.rs and R/colorman.rs.**
   Wire graph and kernel on decoded clips, then adjustments and nested entries. Replace silent skips with explicit
   results. Compare the paired impulse, masked edge and half-covered adjustment. Fail an omitted tile and a
   cancelled frame.
7. **XL · R/plan.rs, G/lib.rs, G/fx, G/export_renderer.rs and X/pipeline.rs.**
   Qualify CPU layers, whole-frame fallback, resident graph and shader operations, and the export stage.
   Compare live, planned CPU, GPU float and direct byte export. Force device loss and disabled fast paths.
8. **L · U/frames.rs, E/previews.rs, E/proxies.rs, R/preview.rs and R/vfx/temporal.rs.**
   Version all image, audio, segment and analysis keys and enforce current authorization on reads.
   Warm both worker branches. Change a matte, angle map and digest separately, revoke and reject late results.
9. **XL · D/transitions.rs, E/commands.rs, E/sequence_extras.rs, R/transitions.rs and R/plan.rs.**
   Add the shared endpoint resolver and explicit two-input operation.
   Test all four coded pairs, translucent midpoint, reverse, VFR, restricted media and multi-cut atomic failure.
10. **L · R/vfx.rs, R/lib.rs, R/audio.rs, M and crates/frame.**
    Supply exact temporal prefixes, anchors, the clip atlas, declared time maps, declared reference clips, sound
    windows and woven rows. Compare reverse seeking to sequential playback. Reject a recursive matte and a read
    past a handle.
11. **L · M/generators.rs, R/graphic_clip.rs, R/graphics.rs and R/blend.rs.**
    Wire generated sources, title modifiers and destination blends.
    Compare direct and rasterized glyph placement and a saturated nested wide-gamut swatch.
12. **XL · R/audio.rs, R/mixer.rs, U/audio.rs, E/previews.rs and X/audio_out.rs.**
    Support inserts, side inputs, clip access and sample-offset automation on clip, track, submix and master.
    Compare live and offline impulse position, bus latency, seeks, tail and cached audio with a changed send.
13. **L · E/export_tools.rs, E/keyboard.rs, X/run.rs, X/job.rs and web fs.rs.**
    Guard every queue, still, browser and direct writer in §4. Stage sidecars with the principal file and publish
    as one item. Verify revocation before broker handoff leaves previous bytes intact. Revoke after handoff
    and require reconciliation from the broker journal. Never overwrite an outside replacement.
14. **XL · X/registry.rs, X/mkv_out.rs, X/mxf_out.rs, M, P/item.rs, E/interchange.rs, E/aaf_omf.rs and
    E/graphic_templates.rs.**
    Offer import, range-read stream decode with stream lists and source options, joined encoders, preview,
    interchange and template providers. Test random seek, nonmonotonic timestamps, a source with three audio
    streams, encoder drain, unsupported translation and interrupted bundle export.
15. **L · E/commands.rs, E/lib.rs, E/transcript.rs, D/transcript.rs and E/captions.rs.**
    Generate a classified registry, paged projections, list edits and the checked ripple operation. Run the
    two-pause fixture including a locked linked partner. Verify no selection, transcript or history drift on
    rejection.
16. **L · E/multicam.rs, D, E/lib.rs and U/panels/timeline.**
    Add cross-sequence insert, synchronization and reviewed angle cuts.
    Compare audio alignment within one sample and video alignment within the declared rounding rule. Reject stale
    source.
17. **L · U/panels/effects.rs, U/panels/effect_controls*, U/panels/timeline_automation.rs and U/menus.rs.**
    Generate controls, shortcuts and key projections. Compare keyboard, pointer and command edits during a held
    frame.
18. **L · U/dock*, U/panels/tools.rs, U/panels/monitor.rs and U/panels/timeline.**
    Bind panels, lanes, passive overlays, `interact@1` handles, tools, bound pages and host preview. Prove correct
    inverse coordinates on two monitors and rollback after focus loss.
19. **L · E/lib.rs:716, E/stabilizer.rs, E/previews.rs, E/export_tools.rs, E/captions.rs, E/media_watch.rs and
    U/panels/media_browser.rs.**
    Wire Job units, own-frame analysis, checkers, asset sources, data, hooks, saved locations and local watches
    via `E/media_watch.rs:202`. A check hook gets `hook.check.each` (250 ms) and all checks of one event share
    `hook.check.total` (2 s). Cancel a watched import on folder revocation and ignore a late transcript finding
    after a cue split.
20. **XL · P/graphic_design.rs, E/graphic_templates.rs, U/dock_ui.rs and R/graphic_clip.rs.**
    Add L3 live titles, fields, charts, transfer and panel extension or replacement.
    Reopen a reused title without its owner. Check poster, native restore, user-approved transfer and unsupported
    export refusal.

There is no separate executable loader to preserve in the surveyed FilmCraft paths.
Do not add effect-library scanning, foreign code in preset imports or an executable template bridge.
Bind the kit at existing media and encoder factories so a provider cannot outlive its approved session.

### Where the revision 2 obligations land

One row per obligation. The port is the adapter seam of [adapter.md](../adapter.md) sections 2 to 5. "Change" is
the app item above. "From EffectCraft" names what is reused unchanged.

| Obligation | Contract | App module or type | Port | Level | Change | From EffectCraft |
|---|---|---|---|---|---|---|
| Paged reads (D57) | `query.project::<T>()`, `query.page()` | E/commands.rs:25,65 registry queries; P/track.rs:64,268 | `DocumentPort` | L2 | 15 | generated family dispatch |
| List edits (D57) | `tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove` | E/keyframe_move.rs; E/commands.rs:4237; D/lib.rs:370,937,1104 | `DocumentPort` | L2 | 15 | key bridge in craft-libs |
| Job units (D58) | `cx.checkpoint(&cursor)`, `cx.cursor::<T>()`, `JobEnd` | E/lib.rs:716,830 `Job`, `pump_jobs`; grouped checkpoint E/lib.rs:1283–1356 | `DocumentPort`, `ShellHost` | L2 | 19 | kit Job runner |
| Placement data and blobs (D59) | `tx.set_placement_data`, `tx.placement_blob`, `cx.data::<T>()`, `cx.blob(name)`, `g.blob(name, range)` | placement record beside P/effect.rs:106,127; the F/project_folder/ store (a directory at the pin) | `PlacementHost`, writes through `DocumentPort` | L1 read, L2 write | 4, 5 | `PlacementTable`, blob page store |
| Own data and own frames (D60) | `common::OwnData`, `common::OwnFrames` | the clip the placement sits on: R/vfx.rs:44 `FxEnv::source_frame`; E/stabilizer.rs:33 as model | `PlacementHost`, `MediaHost<M>` | L1 gate, L2 session use | 4, 19 | gate rule |
| Analysis validity (D61) | `cx.data_state()`, `DataState`, recheck stamp, target generation, pin and authority | P/item.rs:101 `MediaIdentity`; E/relink.rs:35,541; D/lib.rs:95,370 split; E/slip.rs:29; E/trim.rs:38 | `PlacementHost` and input resolution | L1 | 4, 8 | stamp format |
| Memory (D62) | `memory.declared`, `memory.pool` | M/cache.rs:23 `FrameCache` budget | `Medium` | L1 | 8 | — |
| Range reads (D63) | `FileRef::read(range)`, `FileError::Changed`, `FileRef::snapshot()` | M/reader.rs:15,315 `ByteReader`, `read_range`; P/item.rs:112 `FileStamp` | `ShellHost::pick`, kit broker | L2 | 14 | broker |
| Saved locations (D64) | saved `Location`, `cx.location(name)`, `FolderRef::list(page)` | E/media_watch.rs:177,202; E/media_browser.rs:39,217 | `ShellHost::pick`, guarded output | L2 | 19 | Plugins window page |
| The store (D65) | `cx.store(Scope::{User, Project})` | E/transcript_cache.rs:43,100,135 as model; E/previews.rs:476 | session; `Medium` for checkpoints | L2, L1 for checkpoints | 8 | store quota UI |
| Inference (D66) | `inference@1`, `inference.infer(g, &model, inputs)`, `asset.model` | plan node at R/lib.rs:655; pack list beside E/speech_models.rs:83. The built-in transcriber stays native | `ProcessorHost<M>`, session | L1 nodes, L2 session | 6, 19 | `craft-nn-1` runtime |
| Keys, markers, fragments (D71) | `Key { .. }`, marker ids, `tx.apply_fragment` | P/keyframe.rs:162; E/marker_edit.rs; E/presets.rs:537,685 | `DocumentPort` | L2 | 15, 17 | `StableIds` |
| Relink (D71) | `tx.relink(asset, input, expected)` | E/relink.rs:541 | `DocumentPort` | L2 | 15 | — |
| Queue (D72) | `doc.motion()?.queue()`, `tx.enqueue(RenderRequest)`, `RenderNotice` | E/export_tools.rs:718,798 `QueueItem`, `pump_queue` | `DocumentPort`, `OutputHost` | L2 | 13 | queue mapping shape |
| Joined output (D72) | exporter input `Streams`, result `MuxPlan` | X/registry.rs:10,35,64; X/pipeline.rs:254; X/audio_out.rs:236; X/mkv_out.rs; X/mxf_out.rs | `OutputHost` | L2 | 14 | `Guarded` sinks |
| Stream identity (D72) | importer stream ids, clocks, timestamps | M/lib.rs:149,174; P/source.rs:64; P/item.rs:45,65 | `OutputHost`, `DocumentPort` | L2 | 14 | — |
| Sound in pixel plans (D72) | `sound@1`, `sound.sound(g, source, window)` | R/audio.rs:213,305 | `ProcessorHost<M>` | L1 | 10 | driver input |
| Publication (D76) | `Publication`, `Receipt`, `const PUBLISH: Publish` | X/output.rs:36–67,93–114, X/run.rs:262,276 and apps/filmcraft-web/src/host.rs:168 | every `Guarded` sink | L1 | 13 | `Guarded<A>` |
| Pixels in and out (D77) | `RasterSource`, `cx.render(graph)`, `cx.raster_writer(size, layout)` | R/lib.rs:792,860; E/keyboard.rs:573 | raster driver, `DocumentPort` | L2 | 13 | raster driver |
| Bound pages (D78, D102) | `cx.open_page(page, Bind::Draft(draft.id()))`, `Bind::Placement(id)` | U/panels/export_mode.rs:204; craft-libs frames; E/lib.rs:1283 | `ShellHost`, `DocumentPort` | L2 | 18 | page frames |
| Host preview (D78) | `ui.preview(&Preview { source, overrides, region, scale })` | R/lib.rs:792 `render_clip`; U/frames.rs:44–56 thumbnail requests | `ShellHost`, preview render path | L2 | 18 | preview mount |
| Render on request (D79) | `cx.pixels(target, RenderSpec { .. })`, `cx.stats(target, StatSpec)` | R/lib.rs:792,860; U/panels/scopes.rs:161 | `MediaHost<M>` | L2 | 18 | — |
| New inputs (D80) | `Coverage::Mask`, `input::Source::PreEffect` | R/mask.rs:170–209; R/vfx.rs:44 `source_frame` | `ProcessorHost<M>` | L1 | 6 | — |
| Tool additions (D81) | `PointerEvent::Hover`, `Hit { part }` | U/panels/monitor.rs:537; U/panels/graphics/overlay.rs:69 | `ShellHost` | L2 | 18 | — |
| Temporal (D82) | `temporal.anchor(g, input, time)`, `Op::LayerAtlas`, declared `time_map` | R/vfx.rs:47–55,85; R/lib.rs:726–738; P/track.rs:210–220 | `TemporalHost<M>` | L1 | 10 | temporal driver |
| Simulation state (D83) | `feedback@1` history, store checkpoints, `Op::Sort`, `Op::Bin`, `Op::Scan` | R/vfx/temporal.rs:681; G/lib.rs:53–70 | compute driver | L1 | 7, 10 | compute driver |
| Nesting (D84) | `Op::Entry`, `Published` | R/effects.rs:118–130,508 | `ProcessorHost<M>`, `ParamBridge`, `PlacementHost` | L1 | 6 | — |
| Live audio and clips (D85, D86) | no graph in a block, `clip@1`, `AudioLayout::key_input()` | R/audio.rs:349–358; R/mixer.rs:334,788; E/sync.rs:136 | `AudioHost`, `ShellHost` for editors | L1, L2 | 12, 18 | `AudioDriver` |
| Fonts (D91) | `cx.fonts()`, `asset.font` | crates/text/src/fonts.rs; E/graphics.rs:1 | session service | L2 | 19 | — |
| Small operations (D98) | progress and missing side, woven rows, protected ranges, user button | P/track.rs:290; R/lib.rs:696–738; E/graphic_templates.rs:154; U/menus.rs:402 | `ProcessorHost<M>`, `DocumentPort`, `ShellHost` | L1, L2 | 9, 10, 17 | — |
| Clipboard and reveal (D99) | plain text only; "show in folder" on a `Receipt` | host receipt view; E/paste_media.rs:19 stays native | `ShellHost` | L2 | 13 | receipt view |
| Placement editor (D78, D102) | `Bind::Placement(id)`, `cx.bound()`, host stale badge from `cx.data_state()` | U/panels/effect_controls.rs with effect_controls/properties.rs and values.rs (generated controls); U/panels/transform_handles.rs and U/panels/monitor.rs (monitor handles); E/lib.rs:1283–1356 (one candidate edit) | `ShellHost`, `ParamBridge`, `DocumentPort` | L2 | 18 | placement editor frame |
| Withheld inputs (X39) | refuse `geometry@1`, `scene@1` and `aux-channels@1` at binding | R/vfx.rs:44 `FxEnv`, the only source of extra plan inputs | `ProcessorHost<M>` | L1 refusal | 6 | refusal rule |
| Offers (D95, D105) | `offers/filmcraft.desktop.json`, `offers/filmcraft.web.json` | new adapter module, not at the pin | `AppHost::offer` | L0 | 1 | offer generator |

Not offered here: `Coverage::Selection`, `IdMatte`, stroke targets, `pick3d@1`, `cx.recognise`, `cx.edit_in`,
layouts other than `Layout::Rgba32f`, `Scope::Library`, expressions, pins and `tx.duplicate_tree`.

## 8. Reference plugins

Use the [inventory](../../redesign/apps/filmcraft.tsv) and [paired cases](../../redesign/pair/fc.tsv).
Each row evaluates an original equivalent workflow. A named codec class requires an independently available
implementation. The table does not promise vendor libraries, bitstream rights or service accounts.
The pancake comparison uses FC032's cross-sequence assembly. The LUT and export preset comparisons share existing
rows.

R = `document.read`, E = `document.edit`, P = `document.propose`, M = `media.read`, F = `files`,
B = `background`, N = `native`, OD = `common::OwnData`, OF = `common::OwnFrames`. Use selection scope unless the
operation needs a sequence or dependency graph. Split access by entry. A dash means no document API. Session is
control work. F covers an additional file or location. Supplied streams and staged export sinks
need no separate F. For FC017 use M for a selected clip. A bound analysis of the effect's own input
can instead use OF with OD for its private placement result.

| ID and workflow | Kinds and extensions | Compute by part | Document | Access | Earliest level or limit |
|---|---|---|---|---|---|
| FC001 Excalibur | ui.panel, command | session search and dispatch of exposed commands | app commands | R E | L2 |
| FC002 Watchtower | hook.timer, separate job | bounded polling, user-started rescan of a saved location | assets | B F R E | Partial · no automatic Job after overflow |
| FC003 Grave Robber | command | session flatten, host remap | timeline | R E | Partial · nest expansion binding |
| FC010 Compass and export presets | asset.preset, ui.page (export), command | session settings, `tx.enqueue` to a saved location | motion (queue) | R E F | L2 |
| FC013 Animation Composer packs | asset.template, ui.panel, command | packaged `ImageHandle::asset` thumbnails, reviewed `tx.apply_fragment` | timeline, motion | R E | L2 |
| FC014 BeatEdit | job, command | job transform and beats over clip audio, session markers | timeline, audio | R M E | L2 |
| FC015 Captioneer | command, asset.template | session word mapping, host shaping, protected ranges | text, timeline | R E | Partial · title refresh |
| FC016 Drag Zoom | tool.pointer | session rectangle to Motion keys | motion | R E | L2 |
| FC017 Motion Tracker | job, command, raster.effect, interact@1 | job flow and fit into placement data, session keys | motion, vector | R M E | L2 |
| FC021 Easify | ui.panel, command | session interpolation edits by key lists | motion | R E | L2 |
| FC022 PlumePack | job, io.exporter, batch@1 | session dependencies, range copies or re-encode, relinked project copy | timeline | R M F | L2 · no stream-copy trim |
| FC023 AutoPod Multi-Camera | job, command | scoped microphone comparison, reviewed angle cuts | app commands | R M E | Partial · long assemblies |
| FC025 AutoPod Jump Cut | job, command | job silence, session reviewed ripple | timeline, audio | R M E | L2 |
| FC026 FireCut | job, command, inference@1 | job inference with the package's model, session reviewed cuts | timeline, text | R M E | L2 |
| FC028 Frame.io review | data.connector, command | session deduplicated markers | timeline | R E F | Partial · local snapshot only |
| FC032 prEdit and pancake assembly | ui.panel, command | session selects excerpts and inserts | timeline, text | R E | L2 |
| FC033 Transcriptize | io.exporter | session speaker and time translation | text, timeline | R | L2 |
| FC035 Text-Based Editing | ui.panel, doc.checker | session propose timed extractions | text, timeline | R P | L2 |
| FC036 Auto Reframe | job, command, inference@1 | job inference, kernel smoothing, session keys | motion | R M E | Partial · derived sequence |
| FC037 Neat Video | raster.effect, job, ui.page (dialog), temporal@1, gpu-compute@1 | job statistics over the clip into placement data, page with host preview, graph filtering | — | OF OD | L2 |
| FC042 Lenscare | raster.effect, layers@1 | graph depth from a referenced clip, shader aperture | — | M | L1 |
| FC045 FxFactory transition packs | asset.preset, raster.effect, raster.generator, raster.transition | graph filters, shader generation and wipes | — | none | L1 |
| FC047 Mercalli | job, raster.effect | whole-clip job solve into a blob, shader rolling warp | — | OF OD | L2 |
| FC053 RSMB | raster.effect, temporal@1 | graph flow and integration | — | none | L1 |
| FC054 Twixtor | raster.effect, temporal@1 | declared time map, graph bidirectional interpolation | — | none | L1 |
| FC056 Red Giant Magic Bullet Looks | ui.page (workspace), raster.effect, asset.lut, nest@1 | page bound to the placement, preset grid in host preview, graph color | — | OD | L2 |
| FC059 FilmConvert Nitrate | color.transform, asset.lut, raster.effect | graph profile, shader grain | — | none | L1 |
| FC061 Dehancer | color.transform, raster.effect | graph film response and halation | — | none | L1 |
| FC062 Boris FX Continuum Lens Flare Dissolve | raster.transition | shader flare, graph progress blend | — | none | L1 |
| FC063 Boris FX Sapphire Builder | ui.page (workspace), raster.effect, raster.transition, nest@1 | session stack design, `Op::Entry` chain, published parameters | — | OD | L2 |
| FC071 Continuum Title Studio | element.object, ui.panel, motion.modifier | session scene, host shaping, kernel motion | text, motion | R E | L3 · no depth draws |
| FC073 Mocha Pro | ui.page (workspace), tool.pointer, job, raster.effect, outputs@1 | job planar fit into a blob, shader screen insert | vector, motion | OF OD M E | L2 |
| FC076 Red Giant Universe | raster.transition, raster.generator, asset.template | shader transitions and title treatment | — | none | L1 |
| FC077 NewBlue Titler and template titles | asset.template, element.object, ui.inspector | session editable graph, host layout, shader styling | text, motion | R E | L3 · no depth draws |
| FC080 BRAW Studio class | io.importer, io.codec, ui.inspector | range-read raw decode, source options on the media master, graph color | image | F R E N | L2 · qualified desktop decoder, open formats only |
| FC082 AfterCodecs | io.exporter, io.codec, asset.preset | session settings, encoder on `Streams` | motion (queue) | R N | L2 · no hardware encoder |
| FC084 ProEXR | io.importer, io.codec, io.exporter | kernel channel pack and unpack, one named layer per clip | image | F E | L2 · no raw ID planes to effects |
| FC088 AudioDenoise | audio.effect | `craft::dsp` transform and suppression inside the instance | — | none | L1 |
| FC098 Film Impact | asset.preset, raster.effect, raster.transition | graph treatment, shader transitions | — | none | L1 |
| FC100 Syncaila | job, command | scoped stream comparison, reviewed offsets with residuals | timeline, audio | R M E | Partial · drift and exchange |

### All 100 cases

The earlier estimate over the [FC inventory](../../redesign/apps/filmcraft.tsv) read L1 41, L2 42, L3 2, Partial
15, Blocked 0: 85 of 100 attachable. That estimate had no null outcome per row and is withdrawn.

A1's join, installed by the lead at 5335e49 during this pass,
[joins/filmcraft.tsv](../plan/joins/filmcraft.tsv), normalizes the W06 study over the Premiere-class
PR inventory (100 rows, PR001–PR103 with gaps). Every unblocked row has a `null:` outcome. No independent meaning
review of it has landed (X45), so these counts are provisional.

| Result after revision 2 | Count | Join rows | Rule |
|---|---:|---|---|
| Buildable | 42 | PR012, 013, 017, 020, 022, 023, 028, 031, 034–041, 043, 045, 047, 048, 051, 052, 054, 058, 059, 061, 062, 064–074, 080, 101–103 | `paper` |
| Buildable with a stated loss | 44 | 34 rows with a `missing:` operation; 10 conditional rows (PR001, 014, 026, 046, 055, 056, 077, 079, 081, 084) | `partial` |
| Host-only | 1 | PR007: a full-resolution image clipboard capture stays the app's own command (D99, `permissions.md` §`clipboard`) | not a plugin row |
| Blocked | 13 | PR083, 087 (no qualified decoder or hardware codec provider); PR089–093, 095–100 (network, subscription or cloud service, D67) | `blocked` |

Buildable falls from 85 to 42, 43 rows or 50.6% of the earlier claim. The two inventories overlap but are not the
same 100. The W06 study it normalizes graded 43 supported on paper, 43 partial, 13 blocked and 1 host-only.

- FC008 copies a monitor frame and pastes an image. A plugin has plain-text clipboard access only, so both steps
  stay the app's own commands. The plugin part is the import and placement that follows the user's paste.
- FC009 opens bookmarked production folders. A bookmark is a saved `Location` whose contents the panel can list
  and import. Opening the system file manager is the host's "show in folder" button on a `Receipt`, never a plugin
  action, and only for a destination that receipt names.
- FC028–030 allow imported review notes and local music or stock previews. Online accounts, synchronization and
  licensed downloads remain unavailable: plugins get no network (D67).
- FC080–085 evaluate the decoder, encoder and delivery mechanisms with independently supported formats.
  A requirement for a particular proprietary implementation remains outside those counts.

### Checked product rows after revision 2

The [needs study](../needs/film.md) and its [check](../needs/checks/film.md) tested 30 products. A row moves here
only where a named contract in a shared chapter now backs it. These are design verdicts. No row has been built or
run.

| | Rows | Buildable | Buildable with a stated loss | Blocked |
|---|---:|---:|---:|---:|
| After the check | 30 | 4 | 20 | 6 |
| Before pass 08 | 30 | 14 | 14 | 2 |
| After pass 08 | 30 | 10 | 18 | 2 |
| After pass 20 | 30 | 8 | 20 | 2 |
| RV2 against the A1 join | 30 | 5 | 23 | 2 |

RV2 mapped the eight pass-20 buildable rows to the A1 join by product name. Five stay buildable on a `paper`
row: P02 PR031, P04 PR034, P06 PR041, P08 PR036 (also PR037, PR071) and P09 PR038. P11 (PR042) and P12 (PR044)
are `partial` with a named missing operation and move to a stated loss. P05 (PR035) is `paper` in the join for its
sampled workflow, but the product keeps the scope gap that EffectCraft P09 states for the same product, so it moves
to a stated loss. No blocked row moved. FilmCraft's P06 is buildable on its checked scope; EffectCraft's P13 keeps
the 8K nine-frame loss.

Before refers to the independent check. For P02, P04 and P05 use D129 stable lanes, pin both
cut inputs where applicable, save realized random choices and show private overrides only on
the draft surface. Reorder two identical entries and reopen to detect accidental index binding.
For P12 preserve per-frame measurements on an eligible trim but recompute whole-span crop.
For P23 restrict each timer to its own admitted work on the approved root and bin. After overflow mark
the view incomplete. Require an independent user start for a long rescan. Reconcile by stable identity
and digest. Reject a changed file between discovery and import. For P27 test two equally timed cues
with different outlines. A committed text box cannot establish the final burn bounds.

| Row | Before | After | Decision and contract | Loss or block that remains |
|---|---|---|---|---|
| P01 Continuum (FC062, FC070–072) | Loss | Loss | D78 preview with overrides; D83 | Extruded titles need depth draws; `draw@1` is not offered |
| P02 Sapphire (FC063–069) | Loss | Buildable | D84 `Op::Entry`, `Published`; D78 | — |
| P03 Film Impact (FC098) | Loss | Loss | D98 progress and missing side | No repeated-frame handles. A transition needs real handles or a declared empty side |
| P04 Universe (FC076) | Loss | Buildable | D78 bound page at L2, typed overrides for 23 styles, frozen random choices and both cut inputs | — |
| P05 Looks (FC056) | Loss | Loss | D78; RV2 aligns with EffectCraft P09 | No scopes over an unpublished grade: D119 excludes a guest tap of a private draft (F1 AE032 `missing:draft-statistic`) |
| P06 Neat Video (FC037) | Loss | Buildable | D60; D59; D61; D62 | — |
| P07 Twixtor (FC054) | Loss | Loss | D82 declared `time_map` | Clip duration stays a host edit. Embedded sound follows the host speed, not the plugin's map |
| P08 FilmConvert (FC059) | Buildable | Buildable | Package camera tables and grain. Export only the pointwise transform as a LUT | — |
| P09 Dehancer (FC061) | Buildable | Buildable | Bundle local profiles, render halation spatially and preview the diagnostic output separately | — |
| P10 Mocha (FC073–075) | Loss | Loss | D58; D59; D61; D82 whole-clip Job | A live clean-plate reads at most `temporal.anchors` (4) frames outside the window; longer removals are a Job that writes a derived clip |
| P11 Beauty Box | Buildable | Loss | Probe a skin range, retain a picked sample and smooth locally. No face recognition assumed | No automatic skin estimate: A1 PR042 `missing:qualified-automatic-skin-estimator`. The picked sample is the only route |
| P12 Mercalli (FC047) | Loss | Loss | D58 units; D61; D82 | No certified crop over a revised rolling-shutter coverage: A1 PR044 `missing:certified-crop-over-revised-rolling-shutter-coverage` |
| P13 Syncaila (FC100) | Loss | Loss | §3 approved stream windows and reviewed offsets | Constant offset only. Nonuniform drift correction and round-trip interchange remain unqualified |
| P14 Captioneer (FC015) | Loss | Loss | D98 protected ranges and native titles | Missing conflict-aware refresh of overridden titles after transcript edits |
| P15 AutoCut (FC027) | Loss | Loss | D57; D58 | Its cloud features are unavailable (D67) |
| P16 Excalibur (FC001) | Loss | Loss | D98 user button | Only exposed commands. No enumeration of every host command, by design |
| P17 Frame.io (FC028) | Blocked | Blocked | — | Needs network (D67) |
| P18 BRAW Studio (FC080) | Blocked | Blocked | D63 and source options back the route for open raw formats | No qualified decoder for the named format |
| P19 AfterCodecs (FC082) | Blocked | Loss | D72 `Streams`, `MuxPlan`; D63 no output cap | No hardware encoder access; the encoder is plugin code |
| P20 LUT Manager | Loss | Loss | D64 saved locations and D78 preview | Chosen roots do not authorize automatic discovery of other applications' libraries |
| P21 AudioDenoise (FC088) | Loss | Loss | D120 and D123 | No host model service in a live block. The insert must qualify its own DSP under the device and CPU limits |
| P22 Animation Composer (FC013) | Loss | Loss | D71 `tx.apply_fragment`; D98 | No live template render or online acquisition (D67) |
| P23 Watchtower (FC002) | Loss | Loss | D63–64 paged listing, bounded bin refresh and a separate rescan | D152 forbids timer delegation. No automatic long ingest or typed import-date edit |
| P24 PlumePack (FC022) | Blocked | Loss | D63 range reads with no copy cap; D76; D98 new-document destination | Trimmed media is copied whole or re-encoded. No stream-copy trim of long-GOP sources |
| P25 FieldsKit (FC052) | Loss | Loss | D98 woven rows | Same-rate deinterlace only. No frame-per-field output, which would change the clip rate |
| P26 NewBlue Titler (FC077) | Loss | Loss | D98 protected ranges | No depth draws; `draw@1` is not offered |
| P27 EZTitles (FC079) | Buildable | Loss | Import SRT cues on the sequence clock and burn once | No projected safe-area test against final styled cue bounds or global correction with refreshed findings |
| P28 Influx (FC081) | Blocked | Loss | D72 stream identity; D63 | The codec entry demuxes and decodes in its own code at software speed. No hardware decode |
| P29 AutoPod (FC023) | Loss | Loss | §3 scoped microphone windows and picture-only switches | One clip cannot cover simultaneous mics. A long show can exceed one atomic draft |
| P30 Transcriber | Blocked | Loss | D123 offline Job | Qualify the exact graph and vocabulary, deduplicate overlap and stamp words against original audio. No live transcription |

### Recommended inventory additions

The inventories under `docs/redesign/` are not edited here. These rows come from
[needs/GAPS.md](../needs/GAPS.md) section 6.

| Add or change | Rows | Why |
|---|---|---|
| Add | Motion Bro; Motion Array; editable title packs; Tracking Callouts | Checked template and pack workflows with no inventory row |
| Add | Transcriber with a caption validation case; Color Finale LUT Manager | Checked products used as comparisons only |
| Add | An OpenFX portability case | Tests that one package serves two hosts |
| Add | Variable frame rate conform, proxy relink and multistream import tests | Host behaviors the codec and analysis rules depend on |
| Add | Camera-original archive with proxies | Exercises range reads and analysis validity together |
| Change | Split FC080 into decode, source controls and proxy regeneration | One row hides three contracts |

## 9. First work packages

Section 9 was "First five plugins to prove". The five plugins remain as the proofs of packages 2, 5, 6, 8 and 10.
Inventory and private Rust attachment start alongside EffectCraft. FilmCraft's package work starts
after [E8](../roadmap.md#first-dependency-graph) closes EffectCraft packages 1 to 4. It reuses the kit pieces they prove: the offer
generator, the Plugins window, `Driver<M>`, `Sampled<A>`, `Guarded<A>`, `PlacementTable`, the blob page store,
`StableIds` and the page frames. Each package closes only on its proof.

Before package 1, take the reader and preservation tests from package 4 through flat files, folders, history
and recovery. Check unknown bytes and old-reader refusal under [persistence §14](../persistence.md). Enable the
typed placement writer before the first reopen proof in package 2. Complete stamps and editing in package 4.
Withhold public L1 until packages 2–4, the F5 repeat in both hosts and target qualification pass.

**Order against the plan (RV2).** FilmCraft's half of the first proof is gates F0–F5 of the
[writer path](../plan/work/N2-writer-path.md): first import EffectCraft's numbered float RGBA OpenEXR and export a
closed ProRes MOV that an independent decoder reads, then run the unchanged package live on a clip through F5. A
baked-only MOV can pass while FilmCraft drops every enabled external effect, so package 2 is not closed by F1 alone.
The FilmCraft CLI flattens over black and its numbered EXR writer receives byte RGBA (W06 writer trace); keep the
handoff on the EffectCraft side and read it here as footage. FilmCraft's dependency graph resolves under its lock
([LEAD-base-resolution](../plan/work/LEAD-base-resolution.md)) but the lock has no kit, and the clean kit pin holds
only `crates/ext-core` and `crates/ext-store`. A file install lands off and no test path may enable it without the
consent route (X46). The adapter must come back under `adapter.lines` before L2 (§7, X7).

1. **Offer and install (L0).** `AppHost::offer` writes `offers/filmcraft.desktop.json` from §2: change items 1
   and 2. *Proof:* every offered row has a target proof. Explain each withheld §2 row. The package EffectCraft handed
   over installs off with the same package and module digests and none of EffectCraft's grants.
   Activate the preset alone, disable it and reopen offline. Check that no code ran.
2. **Same glow, second host (L1).** `ParamBridge`, `Medium` and `ProcessorHost` on clips and adjustments: change
   items 3 and 6. Plugin: Float glow, FC064. *Proof:* threshold 1, box radius one delivered sample, strength 0.5. A
   center of (10,0,0,1) gives (10.5,0,0,1) and a clear neighbor gives (0.5,0,0,0.5). Exercise clip and adjustment,
   mask once, two placements, Hold Filters, undo, reopen, reverse seek and export. Remove only the second
   placement's dependency in a negative fixture with distinct pins. Reject stale previews.
3. **Planner, routes and sinks (L1).** Every branch and consumer of §4 with `Guarded` sinks and `Publication`:
   change items 8 and 13 plus the CPU, fallback and direct delivery paths of item 7.
   Test [both paired entries](../roadmap.md#what-the-video-comparison-must-show) through every sink.
   Qualify resident plugin graphs and shaders separately. *Proof:* reject an intentionally incomplete result
   in every sink. Revoke after queue admission but before broker handoff. No new or replaced outputs.
   After handoff check [recovery](../roadmap.md#cases-the-caller-must-exercise) before and after the first move.
4. **Placement ids, data and stamps (L1).** Schema 23, folder layout 3, placement data, blobs and the validity
   table of §6: craft-libs item 1 and change items 4 and 5. *Proof:* split, trim, slip, move, speed change, relink
   and proxy toggle each give the state in the table. A v22 reader refuses the project. Unknown bytes in sequence B
   survive an edit to sequence A and a folder restore.
5. **Transitions (L1).** The shared endpoint resolver and the two-input operation: change item 9. Plugin: Cut
   flare, FC062. *Proof:* the coded [22,26) table on every backend, reverse progress, one declared empty side and
   the translucent midpoint. Refuse a bad trim before committing. Compare monitor, Export Frame and decoded
   sequence output.
6. **Audio inserts (L1).** `AudioHost` on clip, track, submix and master with `sidechain@1` and `clip@1`: change
   item 12. Plugin: Dialogue cleanup, FC088, with its transform inside the instance. *Proof:* sample offsets,
   stateful seek, live mix, preview cache and export with a parallel dry bus. Exact impulse alignment and a single
   tail. A layout the entry cannot process is rejected. No host call occurs in a block.
7. **Time, sound and whole-clip analysis (L1, L2).** `temporal@1`, anchors, `sound@1`, Job units and
   `common::OwnFrames`: change items 10 and 19. *Proof:* a stabilizer-class Job analyses a 4,320-frame clip in
   units with no `media.read` grant and commits one undo step. Cut the sequence elsewhere during the run: the
   result still commits. Relink the clip during the run: it does not. A denoise profile survives a razor cut on
   both sides.
8. **Document reads, lists and the reviewed ripple (L2).** `DocumentPort`, paged projections and list edits:
   change items 15 and 16. Plugin: Dialogue cut panel, FC035. *Proof:* the two-pause fixture of §3 using existing
   words without a media grant. Change sequence, lock a linked track and revoke independently. Every failed
   acceptance leaves the edit unchanged.
9. **Pages and preview (L2).** Bound pages, `ui.preview(..)` with overrides and `interact@1`: change items 17 and
   18. *Proof:* a look browser shows 64 preset thumbnails on the user's own frame with no `media.read` and no
   pixels in any reply. A page bound to a placement and the Program monitor show the same pending state. Cancel
   restores it.
10. **Media and delivery (L2).** Range reads, stream lists, source options, the queue and joined output: change
    items 13 and 14. Plugin: Delivery preset and encoder, FC082. *Proof:* a codec entry opens a source larger than
    `file.snapshot` by range with no copy, and a changed file returns `FileError::Changed`. A source with three
    audio streams keeps their ids through relink and export. The exporter receives picture and sound in
    presentation order, encodes timestamps and six channel labels, is cancelled after starting the sidecar, then
    retries successfully. Compare CLI and GUI and reject unsupported browser execution.
11. **Titles and replacement (L3).** Change item 20. *Proof:* a reused title reopens without its owner with its
    poster, native restore and a refused unsupported export.

## 10. Risks and open questions

1. **Transferability.** Compare exact package and module hashes plus independent float oracles at identical input
   grids. Any app-specific guest variation fails the second-host proof.
2. **Hidden render branches.** Record route selection and reject intentionally incomplete results in every §4
   sink. A green test with zero executions of its named backend is invalid.
3. **Handle math.** Property-test randomized trim, hold, VFR, speed and alignment combinations against
   frame-coded samples. A committed transition must have every required sample. Anchors and declared time maps add
   source reads the resolver must validate too.
4. **Latency.** Measure p95 scrub and playback cost, dropped frames and audio underruns against matched built-ins.
   Advertise real-time support only for qualified layouts and backends.
5. **Color and memory.** Compare mixed-gamut nests and 4K float intermediates before display. Measure peak GPU and
   CPU allocation. Reject unbounded halo requests before allocating.
6. **Editorial scope.** Diff the exact previewed and committed affected sets under randomized locks and links.
   Any unrelated shift or residual event blocks exposure.
7. **History.** Round-trip cross-version folder restoration with missing packages, shared blobs and stale
   checkpoints. Require byte retention or explicit refusal before touching the destination.
8. **Host size.** The estimate leaves 80 lines under `adapter.lines` at L3. Compare handwritten adapter work with
   domain refactoring, fixtures and deletions. Extract shared timing and execution helpers if adapter code exceeds
   the second-host budget.
9. **Stream identity.** Reorder two identically encoded audio streams on relink. Resolve by identity or refuse.
10. **Analysis stamps.** Change only the middle of a file while preserving metadata. Warm reuse must fail.

Additional limits:

- `extent@1` has FilmCraft's export stage and LightCraft as hosts. If LightCraft's plan refuses it, the extension
  has one host.
- Image clipboard. D99 puts other formats behind the offer, but no shared chapter defines a call for them. This
  plan therefore offers none. FC008 stays partial until one exists.
