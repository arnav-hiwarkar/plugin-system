# FilmCraft

Design against `plugins-filmcraft` at `05825bc05f5a`. Nothing in this proposal is built yet.
FilmCraft is the second proof of the same Rust SDK and the same float glow package as [EffectCraft](effectcraft.md).
The defining test here is editorial. Trimming a clip must never turn an unavailable source frame into a plausible dissolve.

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

FilmCraft is a non-linear video editor. Source and Program monitors can display different targets and clocks.
`apps/filmcraft/src/main.rs:201,755` starts desktop and registers its export renderer.
`apps/filmcraft-cli/src/main.rs:305,369` registers headless rendering and MCP.
`apps/filmcraft-web/src/lib.rs:148` starts a canvas. The web filesystem publishes separately (`apps/filmcraft-web/src/fs.rs:411`).

- craft-libs including Craft UI 0.1.0 uses `51ae85bca957` (`Cargo.toml:106`, `Cargo.lock:2515`).
  egui 0.37.0 uses `c4550042e06a` (`Cargo.toml:178`, `Cargo.lock:3455`). wgpu is 30.0.1 (`Cargo.lock:10382`).
- 289 distinct literal command IDs by [source scan](../research/app-seams.md#counting-commands).
  `E/commands.rs:25,65,93–98` builds a static registry with name-based targets derived from parameter text.
  Generated camera actions such as `E/multicam.rs:56,67` illustrate why the live total needs enumeration.
- `P/lib.rs:87–95` and `P/track.rs:64,268,299` identify project items, clips, transitions and tracks.
  `P/effect.rs:58,91,106,200,962` defines parameters and instances backed by static definitions.
  A repeated effect has no independent general instance ID.
- `.fcproj` is typed JSON at schema 22 in pinned `crates/fcproj-format/src/lib.rs:18–22`.
  `F/lib.rs:110–143` validates and writes. `F/project_folder/checkpoint.rs:80,121` participates in folder history.
- `E/lib.rs:367,447,1238–1262,1283–1356` separates History and EditorState, merges gestures,
  checkpoints grouped edits and supports one undo step. Files and external callbacks are outside that checkpoint.
- `R/lib.rs:105–121,227–247` renders tracks directly. `R/plan.rs:283,409,706` also builds a plan for device or CPU execution.
  `R/audio.rs:35–50` and `R/mixer.rs:890` feed a separate mix graph.
- The preference placeholder at `E/settings/schema.rs:575–580` and preset translator at `E/prfpset.rs:8–19`
  provide no executable extension runtime. Built-in factories at `X/registry.rs:101,237` remain trusted app infrastructure.

## 2. Kinds hosted and slots

Use the [spine](../00-spine.md), [adapter](../adapter.md) and [kind contracts](../kinds.md).
Anchors locate native behavior or a branch to extend. S means presentation, M mapping, L cross-module changes and XL scheduling or fidelity.
L0 makes assets available. Executable uses wait for their own level and binding.

| Kind | User slot | Native anchor | Level | Grade and reason |
|---|---|---|---|---|
| `raster.effect` | Effects on clip or adjustment | P/effect.rs:962 and R/lib.rs:346,655 | L1 | XL · two renderers and multiple clocks |
| `raster.generator` | New Item, generated footage | crates/media/src/generators.rs:51,152 | L1 | L · seekable duration and proxies |
| `raster.transition` | video cut or single clip edge | P/vtransition.rs:125 and R/lib.rs:247 | L1 | XL · source handles, overlap and alpha |
| `raster.blend` | Opacity blend menu | R/blend.rs:262 and G/lib.rs:70 | L1 | XL · destination reads |
| `color.transform` | grade insert, LUT selector | R/colorman.rs:70 and E/color.rs:176 | L1 | L · working primaries and HDR |
| `motion.modifier` | title glyph motion or graphic copies | R/graphic_clip.rs:509 | L1 | L · cluster identity and timing |
| `audio.effect` | clip, track, submix or Mix insert | R/audio.rs:349 and R/mixer.rs:334,788 | L1 | XL · latency, layout, automation |
| `text.checker` | captions and transcript review | E/captions.rs:745 and E/transcript.rs:74 | L2 | M · word range remapping |
| `text.completion` | title or caption caret | E/captions.rs:745 | L2 | M · reject stale suggestions |
| `doc.checker` | offline-media or delivery report | E/export_tools.rs:545 | L2 | M · traverse nested sources |
| `geometry.snap` | Program monitor guides | U/panels/graphics/overlay.rs:69 | L2 | M · pixel aspect and transform |
| `asset.source` | Media Browser or template library | U/panels/media_browser.rs:285 and E/graphic_templates.rs:78 | L2 | M · paged thumbnails |
| `data.connector` | transcript logs and template data | E/transcript.rs:74 | L2 | M · validate time columns |
| `io.importer` | media, captions or interchange import | E/captions.rs:301 and E/interchange.rs:179 | L2 | L · staged project references |
| `io.exporter` | Export mode destination | E/export_tools.rs:661 | L2 | L · output set and queue |
| `io.codec` | source decoder and export format | R/lib.rs:696 and X/registry.rs:101,237 | L2 | XL · seeks, frame reordering and flush |
| `io.preview` | bin thumbnail or source poster | R/lib.rs:860 | L2 | M · bounded decode |
| `command` | menu, palette, keyboard or contextual edit | U/menu_model.rs:76 and U/menus.rs:402,454 | L2 | M · exact sequence and origin |
| `ui.panel` | docked or floating report | U/dock.rs:13 and U/dock_ui.rs:62,380 | L2 | L · saved identity |
| `ui.inspector` | selected entry detail | U/panels/effect_controls/properties.rs:147 | L2 | M · linked selection |
| `ui.param` | curve or color control | U/panels/effect_controls/values.rs:44,265 | L2 | M · native animation |
| `ui.page` | export or preferences page | U/panels/export_mode.rs:204 and U/panels/settings.rs:1094 | L2 | M · scoped settings |
| `ui.status` | scope or monitor status | U/panels/scopes.rs:161 | L2 | S · local indicator |
| `ui.overlay` | Program or Source guides | U/panels/monitor.rs:537 | L2 | L · two views |
| `ui.decorations` | track and clip badges | U/panels/timeline/model.rs:351,475 | L2 | S · visible item marks |
| `ui.lane` | track timing strip | U/panels/timeline/model.rs:295,351,475 | L2 | L · zoom, scrolling and trims |
| `tool.pointer` | tool rail and monitor handles | U/panels/tools.rs:30,45 | L2 | L · capture and drag preview |
| `job` | sync, analysis or output progress | E/multicam.rs:363 and E/export_tools.rs:798 | L2 | L · stale jobs |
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
| `asset.template` | graphics library | E/graphic_templates.rs:78,122 | L0 | L · controls and dependencies |
| `asset.theme` | Appearance | U/app.rs:326 | L0 | S · semantic colors |
| `asset.workspace` | Window layouts | U/dock.rs:49 | L0 | M · restore missing panels |
| `asset.keymap` | keyboard presets | U/dock.rs:138 | L0 | M · scoped chords |
| `asset.shader` | Effects and transitions | R/plan.rs:253,260 | L0 | L · validation before L1 |
| `asset.dictionary` | transcript vocabulary | E/transcript.rs:74 | L0 | S · bounded terms |
| `asset.snippet` | caption text insertion | E/captions.rs:745 | L0 | S · plain text |
| `asset.macro` | keyboard actions | E/commands.rs:93 | L0 | M · resolve allowed commands |
| `asset.model` | speech, tracking or reframing model | E/transcript.rs:1374 | L0 | L · local inference limits |
| `asset.locale` | language resources | U/panels/settings.rs:1094 | L0 | S · namespaced strings |

Exclude `vector.effect` and `vector.generator` until the graphic editor exposes an ordered vector operator stack.
Offer editable graphic paths through families. Exclude `mesh.effect`, `material.node`, `paint.brush` and `asset.brush`
because a monitor has no mesh, material graph or paint surface.
There is no general expression evaluator, workbook, note stream, citation database or interactive delivery widget here.
Exclude `expr.function`, `table.function`, `audio.instrument`, `note.effect`, `cite.source` and `element.widget`.

## 3. Document API

Publish [common model, families and app commands](../document-api.md) through the same gate.
Read selection, source monitor, active Program sequence, targeted tracks and focused panel together.
A second open sequence is never implicit authority to edit it.

| Node | Key properties | Reference edges |
|---|---|---|
| Project, bin and item | name, label, media status, interpretation, duration | parent, master, proxy |
| Sequence | size, aspect, rate, timecode start, sample rate, working color | active angles and nested sequence items |
| Track | kind, order, enabled, locked, targeted, sync lock, layout | routing, sends and submix |
| TrackItem | start, duration, source In, speed, reverse, frame hold, Hold Filters | media, link group, graphic, selected angle |
| Transition | start, duration, alignment, reverse, parameters | from and to ClipId, either explicitly empty when supported |
| Effect or insert | placement, enabled, stable parameter IDs, masks, interpolation | input handles and dependency pins |
| Marker | tick, duration, type, comment | owning source or sequence |
| Transcript word | text, speaker, source interval, mapped sequence occurrences | media and exact clip occurrence |
| Caption | text, style, language, interval | track, optional word anchors |
| Graphic | text runs, paths, transform, template controls | source graphic or instance override |
| Mixer channel | gain, pan, mute, solo, sends, automation | track, submix, output layout |

Use project IDs for durable ownership, session-bound handles for access and a separate placement ID for each effect.
Never address a repeated effect by the first matching string (`P/track.rs:222–227`).
Preserve occurrence identity through nesting. Distinguish an edit to a master from an edit to one use.

### Family edits

- **timeline** inserts, overwrites, splits, lifts, extracts, slips, slides, trims, rolls and sets transition spans.
  Accept sequence ranges as half-open ticks and explicit policies for targets, links, sync locks and collisions.
  Return surviving, created, removed and displaced IDs. Recalculate source requirements on every affected edge.
- **motion** edits clip transforms, effects and key interpolation. Use the effect clock, including on held media.
  Preserve pivots in sequence space when changing an anchor. Reject singular transforms.
- **image** binds masks, grades and clip references. Separate adjustment coverage from clip masks.
- **text** returns timed words and styled ranges. Replace a cue or split it at a word anchor without modifying the source transcript.
- **vector** edits graphic paths and tracked mask vertices. Keep control points in the owner's coordinate space.
- **audio** reads bounded windows and changes clip gain, channel mapping, routing and insert automation.
  Use exact sample positions for sync offsets. Report residual error when snapping a video edit to frames.

### App commands

Enumerate the initialized registry for each target, including delegated tables and generated camera commands.
Classify each as scoped read, draft edit, brokered media or output operation, or unavailable.
Generate typed arguments and result filters. Reject name resolution, implicit selected index and unknown parameter combinations.
Deny management, settings mutation, arbitrary command batches, control injection and direct path access.
`E/lib.rs:1023,1076` resolves names and catches panics today. Keep that general entry point private to trusted callers.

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

### Two sequences and a reviewed ripple

For a pancake edit, pin the source sequence, range and revision independently of the destination.
Preview an insert, overwrite or nested reference with explicit track mapping, rate conversion and audio mapping.
Copy with fresh clip and placement IDs. Keep a nest as a reference. Reject a nest cycle.
If either revision changes during review, discard the draft. Undo affects the destination once.

`E/transcript.rs:74,1119–1136` and `D/transcript.rs:68,225,299,313` project words and delete ranges.
The bulk helper can touch every unlocked A/V track. Do not expose it as a scoped command unchanged.

1. A panel reads a specific sequence's word occurrences under `document.read`.
   Use `document.propose` for a reviewed correction. Direct authoring commands need `document.edit`.
2. Resolve ranges on the host. Merge overlaps, snap once, then process from right to left in a candidate sequence.
   Include targeted tracks, linked members and sync-locked tracks. Include synced captions and preserve unsynced cues.
   Reject a locked linked member or any affected item outside the grant. Keep sequence markers at absolute ticks.
3. Show actual splits, removed spans, shifted clips, affected transitions and a duration delta.
   Acceptance is tied to project, sequence, revision, selection policy, grant and that exact change set.
4. Publish using `E/lib.rs:1283–1356` after validation. Buffer selection and events until success.
   Failure at change two or cancellation restores history, focus, editor state and both timelines.
5. Remove frames [10,12) and [20,23) from [0,32). Source spans [0,10), [12,20), [23,32)
   land at [0,10), [10,18), [18,27). A targeted item at 40 moves to 35.
   An untargeted, unsynced item at 40 stays put. Verify A/V link pairs, captions, transitions and one undo.

## 4. Compute integration

Use [compute](../compute.md) and [engine](../engine.md) for plan execution and isolation.
One binding snapshot travels from request to preview, export and cache publication.
Make a failed or pending result explicit before any code can infer success from an image or a nonempty byte vector.

### Picture stages

1. Resolve enabled placements before evaluating `P/track.rs:231–236` or `R/plan.rs:260–279`.
   Count an unavailable active placement as requiring processing. Keep the user's explicit bypass separate.
   A missing definition currently disappears from several filters and can wrongly select a fast path.
2. Route generators through `crates/media/src/generators.rs:51,152,167`.
   Publish size, duration, frame rate, alpha and optional sound independently. A still can have unbounded handles.
   Define continuous time for generators and preserve the requested sequence-to-source mapping.
3. `R/lib.rs:580–646` chooses scale, graphic direct drawing, plain media or a base layer.
   Suppress direct graphics and plain-media return whenever a stack requires work.
   For normal footage resolve source/proxy, field interpretation, color and interpolation in `R/lib.rs:696–738`.
4. Insert `raster.effect` and `color.transform` in the ordered non-intrinsic stack at `R/lib.rs:655–662`.
   Use one checked dispatcher in place of the void outcome in `R/effects.rs:118–130,508`.
   Run an enabled placement exactly once despite a repeated definition. Preserve native effects on either side.
5. `R/mask.rs:170–209` mixes each masked result with its original on all four channels.
   Apply opacity masks afterwards, then Motion placement and layer opacity.
   Supply mask geometry separately only when requested. A guest never reapplies host coverage.
6. For `raster.blend` intercept destination blending in `R/blend.rs:262–279` and the device blend path in `G/lib.rs:70`.
   Use the placed premultiplied layer and a read-only snapshot below it. Eliminate neither input as opaque.
7. In `R/lib.rs:346–391` an adjustment sees the composite below in sequence space.
   Its current FxCtx has no environment. Offer only explicitly resolved inputs. Do not invent a source item.
   Read halos outside the transformed adjustment region before applying opacity, mask and transformed frame coverage.
   Normal replaces the underlying result by weight. Other modes composite the weighted effect over the original.
8. Recurse into nests and multicam using `R/lib.rs:327–335,743–792`.
   Key each chosen angle by source, camera-to-track map and occurrence. Detect cycles before recursion.
   A child failure must reach the parent even if the current guard could return an empty canvas.
9. For `motion.modifier` evaluate title glyph or graphic-copy transforms before drawing in `R/graphic_clip.rs:509–516`.
   Both direct-vector and rasterized graphic routes use the same sampled geometry.
   Keep caption burn and delivery overlays at their native output stage.

### Clocks

`crates/time/src/lib.rs:4` defines 254,016,000,000 ticks per second.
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

Preserve video source timestamps for variable-rate media. Never infer the second sample from a nominal frame index alone.
`source_time_at` explicitly ignores remapping keys. Require a validated map for any nonconstant remap or refuse it.
Treat reversed source playback and reversed transition progress independently.
For a two-second hold compare four clocks at its start, middle and end with Hold Filters both ways.

### Transition admission and dispatch

Use one host resolver below preview, apply, default transitions, trim and render.
`E/commands.rs:5346,5431,5446` and `E/sequence_extras.rs:130,149,195` cover different entry points.
`D/transitions.rs:60,100,120,167` constrains span and alignment. Timeline occupancy alone does not guarantee spare media.

1. Resolve ordered endpoint ClipIds, track, adjacency, lock state, alignment, cut and half-open span.
   Require a positive frame-aligned span and reject conflicting replacements unless previewed in the transaction.
2. Resolve bounds using `E/lib.rs:1678–1706`. A restricted subclip starts at its In and ends at its Out.
   Walk parents with cycle detection. Distinguish finite, intentionally unbounded, offline, pending and unknown.
   A missing parent must not inherit the unlimited semantics of a still.
3. Map every needed sample, including any additional temporal and interpolation reads.
   Validate the source range even outside the visible clip interval. For nonmonotonic maps validate interior extrema too.
   A missing handle rejects the operation. Offer a shorter validated span as a separate user choice.
   Never freeze, wrap, silently shorten the sequence or substitute black to hide insufficient media.
4. Allow one intentionally empty side only if the binding supports it. A failed decode is a distinct error.
   Refuse a disabled required endpoint. A pending web decode can resume against the same snapshot.
5. Obtain each endpoint after its effects, Motion and opacity on the same output grid.
   An adjustment endpoint samples the same backdrop for both evaluations (`R/lib.rs:247–278`).
   Pass progress (t − start) / duration as in `P/track.rs:290`. Reverse swaps surfaces and complements progress.
6. Dispatch the bound transition before string lookup in `R/transitions.rs:49–72`.
   An unknown ID currently falls through to an ordinary mix. That fallback is forbidden for unavailable placements.
   Two sides composite normally. Preserve the surviving blend mode for a valid single-sided fade.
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
Drawing A and then B at half opacity yields (0.75,0,0.25,1).
Compare the direct mix in `R/transitions/legacy.rs:18–34,95` with `R/plan.rs:466–474,706–737,771–784`.
Use an explicit two-input operation. Refuse the opacity shortcut for a plugin dissolve.

### Pixel and spatial contract

- `R/image.rs:1–46` supplies linear premultiplied RGBA32F without a color tag.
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
  Preserve actual width and height, signed origin, row stride, independent sampling ratios and the native placement matrix.
  Existing placement and mask scale derive from width. Only effect size caps its ratio at 16.
- `crates/frame/src/lib.rs:282–305` uses power-of-two decimation through 16.
  A full-size 101×99 frame at half scale becomes 50×49. Graphic and nested images can be 51×50.
  Test either side of the threshold with non-square pixels. Derive ROI from actual allocation.
- Inverse-map the output crop, expand by declared halos and sample support, round outwards and clip to available source.
  Start with fixed output bounds. Allow growth only after Motion, masks, compositing and caches carry the signed extent.
  Refuse a required expansion if the receiving stage cannot hold it.
- No general camera, light, depth, motion-vector or Cryptomatte input is present in `R/vfx.rs:47–79`.
  An explicit depth clip needs `media.read`. Motion can be estimated by graph flow.
  Add typed auxiliary planes at decode for EXR before advertising raw ID, coverage, manifest or velocity access.
  Never put ID bits through color or interpolation. A title's local perspective does not expose a scene camera.

### Temporal and accelerated execution

Use the source, upstream stack and track distinctions in `R/vfx.rs:47–55,85,153–159`.
A self-read ends immediately before the current placement at the requested time.
Resolve referenced clips or tracks with `media.read` even when hidden. Include them in dependency checks.
Use bounded frame windows, unique-frame limits, pixel budgets and cycle detection across nests and adjustments.
Adjustment history requires a verified earlier backdrop. Otherwise its offer excludes that read.
Key `R/vfx/temporal.rs:681` CorrectedCache by actual decoded sample and correction history.
For simulations checkpoint by placement, occurrence, step, seed, implementation, state schema and cumulative upstream inputs.
Restore the last matching predecessor on seek. Missing history triggers bounded replay or an explicit failure.
A preview quality checkpoint never initializes final output.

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
Native codecs or solvers require the contained desktop helper and `native`. No web native binding.
A cancelled partial canvas (`R/lib.rs:239–243`) or zero-sized failed allocation is never a completed frame.

### Monitor, preview and delivery coverage

| Consumer or bypass | Admission and publication |
|---|---|
| U/frames.rs:24–42,80–110 and U/panels/monitor.rs:537 | separate Source item, clip, Program sequence and live-alpha requests |
| U/frames.rs:1539–1580 and R/multicam.rs:93,129 | validate camera-grid pages and angle thumbnails individually, never cache the missing-image 1×1 substitute as a good frame |
| U/frames.rs:1496–1557 | keep captions separate from flattened preview content, verify one overlay in both planned and direct display |
| U/frames.rs:44–56 | distinguish smaller bin, timeline and Media Browser thumbnails from playback and scope requests |
| R/lib.rs:792,860 | render_clip and render_item must honor the target's own scope, never inherit unrelated Program effects |
| U/frames.rs:1215,1397–1462 | nearest, prefetch, worker and cooperative rendering reject old generations |
| U/frames.rs:1496–1563 | both plan_job and render_job may take encoded preview first, gate before lookup |
| E/previews.rs:476,530,638,704 | segment memo, decoder, render selection and In-to-Out writers use the same dependency set |
| E/proxies.rs:238 | proxy creation preserves source interpretation and codec pin, avoid baking clip effects into a source twice |
| E/keyboard.rs:573,624 and U/menus.rs:365 | Export Frame chooses monitor, time and original full-resolution provider explicitly |
| E/color.rs:506 and E/graphic_templates.rs:602 | validate direct PNG stills and template posters outside the queue |
| E/export_tools.rs:509,545,565–573,661 | preflight before caption sidecar, quick export, direct and asynchronous paths |
| E/export_tools.rs:798,1008,1143 | check enqueue, pump and retry independently against frozen settings |
| X/run.rs:76,113,139,206 and X/lib.rs:22–27,85 | cover synchronous, threaded, movie, MKV, MXF, sequence, GIF, still and audio-only output |
| X/pipeline.rs:254,288–350,388,416 | direct RGBA8, GPU float and CPU enter the same result check before placement, overlay and encode |
| X/job.rs:163,205 and apps/filmcraft-web/src/fs.rs:411 | browser steps pin one snapshot and recheck before Blob publication |
| X/registry.rs:101,237 and X/audio_out.rs:236 | approved encoder factories consume validated frame and channel layouts, drain before success |
| E/interchange.rs:179 and E/aaf_omf.rs:411,444 | interchange reports unrepresentable placements and requires explicit bake or cancellation |
| E/captions.rs:466 and E/transcript_export/mod.rs:148 | standalone timed text preserves sequence origin, speaker and selected tracks |
| E/project_tools.rs:852,874 and E/color.rs:176 | selection, ALE and LUT outputs revalidate source set and representability |
| E/graphic_templates.rs:444 and E/export_tools.rs:1407 | template and preset writers retain declared dependencies without grants |

Before publication require complete coverage, current grants, successful codec flush and a staged set of all sidecars and outputs.
On revoke, error or cancel discard the set. A preexisting delivery remains intact.
A browser pending decoder may resume asynchronously. Do not publish placeholder black frames.

### Cache and audio paths

- Live images and plans key by target, frame, size, revision and draft (`U/frames.rs:60–72,394–421`).
  Add binding generation, proxy identity, actual samples, precision, transform, scale, crop and view mode.
- `E/previews.rs:476–530` memoizes segment lists against the project. Also key on the binding and dependency generation.
  Version persistent hashes in `R/preview.rs:49,112–134,161–198,301–376,540–555`.
  Fold digest, placement, parameters, clock dependence, masks, read windows, nested sources and camera mapping.
  Include absolute time where required even when a segment moves unchanged.
  Change a disabled matte track or remap the chosen angle with unchanged visible tracks. Both must miss.
- Encoded previews flatten over black. Bypass them for alpha, analysis requiring linear floats, and mismatched quality.
  Gate existing disk results before display as well as new completions. Preserve useful cold caches across undo by content.
- Clip processing enters `R/audio.rs:213,305,349–358` after gain and before intrinsic volume, channel and pan stages.
  Preserve varispeed, pitch-preserving stretch, transition gains and nested audio.
  Bind track, submix and master effects in `R/mixer.rs:334,389,567,788,890`.
  Retain send order, live overrides and sample-accurate automation. Never drop animated insert values during strip construction.
- Feed planar f32, sample rate, channel order and sample-offset events. Keep 5.1 L/R/C/LFE/Ls/Rs distinct.
  Qualify each additional discrete layout separately. Mix down only after inserts.
  Use an AudioWorklet for web playback and the browser worker for offline jobs.
  Pre-grow block state, compensate declared latency at parallel joins and drain tails once at output.
  Use no allocations or host calls on the audio thread. Invalidate stream state on seek, input change or new automation.
- Playback and scrub at `U/audio.rs:55,68` route through `E/previews.rs:375,410–460`.
  Exercise cached audio, partial live fill and full graph mix. Key disk audio by inserts, layouts, route, automation and history.
  Cover meters (`U/panels/meters.rs:89`), waveforms (`U/panels/timeline/waveforms.rs:184`),
  rendered audio (`E/previews.rs:752`) and `X/audio_out.rs:236` for offline and muxed output.
  Test AAC, MP3, WAV, AIFF and FLAC paths independently. A missed live deadline signals bypass, final output fails.

## 5. UI integration

Use [UI](../ui.md) for the shared Plugins window, views and input.
Expose install and per-entry state in Home and Settings. Keep active and unavailable contributions distinguishable.

- `U/panels/effects.rs:87,296` merges owned descriptors with native search, favorites and presets.
  Drag a clip effect onto a clip and a transition onto a cut. Show proposed sources and missing handle lengths before drop.
  A package with one unsupported transition can still supply an applicable grade.
- `U/panels/effect_controls.rs:161` and `U/panels/effect_controls/rows.rs:55,82–91,144`
  render a missing row even when definition lookup fails. Retain saved identity, reason, bypass, locate and remove.
  Keep setup, mask and animation sections. Replace index-based graph identity with placement and stable parameter ID.
- `U/panels/effect_controls/values.rs:44,265` and `graphs.rs:73` there share host interpolation with `P/keyframe.rs:162`.
  Convert time through `effect_time_at` for add, move, toggle and curve display.
  For many-to-one holds show the shared key explicitly. Do not offer arbitrary expressions.
  A procedural modifier or baked keys handles repeatable motion. Mixer values use their automation clock.
- Use the processor's session-side `overlay` for its own point controls and `ui.overlay` for independent guides.
  Keep Program points in sequence units, Source points in source units and effect handles in pre-Motion owner space.
  Compose display scaling, letterbox, pixel aspect, Motion, reframe and proxy-to-source transforms.
  Invert the exact displayed transform for pointer events. Freeze its revision for a gesture.
  Cancel on monitor switch, seek that changes the target, lost focus or a singular transform.
- Add rail tools at `U/panels/tools.rs:30,45`. Offer clip and track context commands at
  `U/panels/timeline/menus.rs:149,476` with the clicked object and selection separately.
  A lane receives only visible rows, zoom, scrolling and time bounds. Draw transient cut ghosts outside project history.
- Support stacked sequence views with independently pinned source/destination selection and playhead.
  Preserve host transport shortcuts and text focus in floats. One completed drag commits once through native history.
- Add dock panels at L2. At L3 extend controls after a group, the Media Browser toolbar, Timeline badges and Export sections.
  Allow `ui.replace` for Info first at `U/dock_ui.rs:79,542,611`.
  Qualify Effects and Scopes later by testing native search, unavailable rows and scope refresh independently.
  Restore the native body without loading guest code. Retain chrome, queue controls, monitor transport, consent and save dialogs.
  Hidden bodies make no idle calls. Give each projection its own scroll, focus and image leases.

## 6. Persistence

Use [persistence](../persistence.md) and the [paired format trace](../../redesign/pair/formats.md).
A typed EffectInstance currently stores a definition string and keyed parameters.
Unknown fields can disappear on rewrite. Neither optional analysis nor an extra map entry protects authored state.

1. Add `v22_to_v23` in craft-libs. Check schema before projecting into native structs.
   Existing built-ins keep their wire shape. Add a discriminated live variant that cannot decode as the old required string.
   Keep schema-22 readers from accepting a new live project. Test an actual old read and save attempt.
2. Allocate numeric placement IDs independently of ClipId in `P/lib.rs`.
   Include them in maximum ID, next ID, serialization, equality, dirty state, copy, split and collision checks.
   Trimming preserves identity. A duplicated clip gets fresh IDs. On split retain the left identity and remap the right.
   Preserve source-time keys across both sides. Recalculate instance-local state and downstream links.
3. Store records at the owning ordered effect or insert, including Transition.effect, track, submix, sequence master audio,
   source graphic and adjustment. Attach generated source data to its project item and imported codec identity to the media source.
   Remap copies at `E/commands.rs:4795,4829,4876`. Preserve opaque state through cut and paste.
   Keep one template definition with explicit per-clip overrides. Do not duplicate values in a global placement table.
4. Keep package and entry IDs, kind version, saved-state version, package version and digest with native animation and masks.
   Store typed links, opaque bytes and fallback with that placement.
   Protect stable choice IDs across labels and locale changes. Preserve unknown segments unchanged.
   Presets in `E/presets.rs:537,685,744,816` retain pins, map key origins and allocate new placement IDs.
5. `F/project_folder/overlay.rs:12,54` can replace arrays without unique numeric IDs.
   `editor.rs:318` can emit typed records. Make opaque preservation independent of overlays.
   Include placement equality in checkpoint reuse and record transfer. Advance folder layout to 3 at `mod.rs:120`.
6. Check both live and historical versions before extracting items in `F/project_folder/recovery.rs:111–140,189–241`.
   Reject a newer historical cut under an older live envelope before restoration or checkout.
   Upgrade both through the format chain or leave everything untouched. Cover backup, move and recovery copies.
7. Replace empty-on-error encoding with checked staged writes for `E/commands.rs:5634,5749`,
   `E/autosave.rs`, `E/project_manager.rs`, `E/project_tools.rs` and folder checkpoints.
   Reject duplicate keys before conversion, over-limit expansion and ID exhaustion. Keep originals on failed validation.
8. Open inertly. A changed digest remains unavailable pending explicit approval and migration of a copy.
   Preview missing effects with labeled bypass, titles with a matching baked fallback and transitions with a marked cut.
   Never publish those diagnostic substitutes as clean output. Rebind in one undoable transaction.

## 7. Required changes

S <200, M 200–799, L 800–2,499, XL ≥2,500 handwritten lines per item including its tests.
Target 2,300 handwritten lines for the adapter through L2, with 1,100 for the first L1 mappings ([adapter estimates](../adapter.md)).
Measure engine, format and test changes separately.
The kit owns gates, descriptors, plan execution, stream state, plugins UI, conformance and provider lifetime.

### Changes to make once in craft-libs

1. **L · format, fcproj-format, doc and atomic.** Reuse the shared record codec, add migration 23 and header-only inspection.
   Test v22 upgrade, refusal of newer records and interrupted staged output.
2. **M · time, timeline and key bridge.** Share typed animation and stable identity conversions.
   Round-trip fractional frame rates, negative offsets and channel automation without moving keys.
3. **L · frame, gpu and audio.** Reuse typed color, stride, scale, channel layout and lease checks.
   Reject an invalid plane, mislabeled view and late fence. Compare 5.1 channel impulses.
4. **L · behavior, ui-panels, ui-contract, menu, keymap and automation.**
   Reuse keyed panel slots, command exposure and input origin from EffectCraft.
   Restore a missing float and reject synthesized consent at FilmCraft's actual pin.

### Changes in this app

1. **M · Cargo.toml, crates/plugin-adapter, apps/filmcraft*, E/lib.rs.**
   Inject one immutable offer and binding generation per session into interactive, CLI and browser paths.
   Enable the EffectCraft glow without sharing EffectCraft's grants or changing package or module digest.
2. **M · E/settings/schema.rs:575–580, E/autosave.rs:187, U/panels/settings.rs and U/panels/home.rs.**
   Replace the restart placeholder and retire any developer preference as an activation mechanism.
   Keep `E/prfpset.rs` as a data translator only. Unknown third-party IDs stay reported and inert.
   Verify local install, offline restart, disable and a preset that attempts to select unavailable code.
3. **L · P/effect.rs, P/track.rs, E/commands.rs:471,5106 and E/presets.rs.**
   Resolve exact bindings and generated descriptors without global strings.
   Apply twice, reorder, animate the second and delete the first. Verify the surviving graph and mask.
4. **L · P/lib.rs, P/sequence.rs, P/graphic_design.rs, F/lib.rs and E/commands.rs.**
   Add schema, stable placements, copy and split semantics. Compare save/reopen with absent package and unknown state.
   Force ID exhaustion and a duplicate on import. Preserve the original.
5. **XL · F/project_folder, E/autosave.rs, E/project_manager.rs and E/project_tools.rs.**
   Advance folder layout and guard mixed revisions, transfer, checkpoint and recovery.
   Change A while B contains unknown bytes. Verify B survives restore, old checkout refusal and a failed write.
6. **L · R/lib.rs, R/effects.rs, R/mask.rs and R/colorman.rs.**
   Wire graph and kernel on decoded clips, then adjustments. Replace silent skips with explicit results.
   Compare the paired impulse, masked edge and half-covered adjustment. Fail an omitted tile and a cancelled frame.
7. **XL · R/plan.rs, G/lib.rs, G/fx, G/export_renderer.rs and X/pipeline.rs.**
   Qualify CPU layers, whole-frame fallback, resident graph and shader operations.
   Compare live, planned CPU, GPU float and direct byte export. Force device loss and disabled fast paths.
8. **L · U/frames.rs, E/previews.rs, E/proxies.rs, R/preview.rs and R/vfx/temporal.rs.**
   Version all image, audio, segment and analysis keys and enforce current authorization on reads.
   Warm both worker branches. Change a matte, angle map and digest separately, revoke and reject late results.
9. **XL · D/transitions.rs, E/commands.rs, E/sequence_extras.rs, R/transitions.rs and R/plan.rs.**
   Add the shared endpoint resolver and explicit two-input operation.
   Test all four coded pairs, translucent midpoint, reverse, VFR, restricted media and multi-cut atomic failure.
10. **L · R/vfx.rs, R/lib.rs, crates/media and crates/frame.**
    Supply exact temporal prefixes, declared reference clips and typed auxiliary views.
    Compare reverse seeking to sequential playback. Reject missing Z, a recursive matte and a damaged EXR manifest.
11. **L · crates/media/src/generators.rs, R/graphic_clip.rs, R/graphics.rs and R/blend.rs.**
    Wire generated sources, title modifiers and destination blends.
    Compare direct and rasterized glyph placement and a saturated nested wide-gamut swatch.
12. **XL · R/audio.rs, R/mixer.rs, U/audio.rs, E/previews.rs and X/audio_out.rs.**
    Support inserts and sample-offset automation on clip, track, submix and master.
    Compare live and offline impulse position, bus latency, seeks, tail and cached audio with a changed send.
13. **L · E/export_tools.rs, E/keyboard.rs, X/run.rs, X/job.rs and web fs.rs.**
    Guard every queue, still, browser and direct writer in §4. Stage sidecars with the principal file.
    Revoke after queue admission and again before publication. Verify zero partial or replaced outputs.
14. **XL · X/registry.rs, crates/media, E/interchange.rs, E/aaf_omf.rs and E/graphic_templates.rs.**
    Offer import, stream decode, encoder, preview, interchange and template providers.
    Test random seek, nonmonotonic timestamps, encoder drain, unsupported translation and interrupted bundle export.
15. **L · E/commands.rs, E/lib.rs, E/transcript.rs, D/transcript.rs and E/captions.rs.**
    Generate a classified registry and checked ripple operation. Run the two-pause fixture including a locked linked partner.
    Verify no selection, transcript or history drift on rejection.
16. **L · E/multicam.rs, D, E/lib.rs and U/panels/timeline.**
    Add cross-sequence insert, synchronization and reviewed angle cuts.
    Compare audio alignment within one sample and video alignment within the declared rounding rule. Reject stale source.
17. **L · U/panels/effects.rs, U/panels/effect_controls*, U/panels/timeline_automation.rs and U/menus.rs.**
    Generate controls, shortcuts and key projections. Compare keyboard, pointer and command edits during a held frame.
18. **L · U/dock*, U/panels/tools.rs, U/panels/monitor.rs and U/panels/timeline.**
    Bind panels, lanes, overlays and tools. Prove correct inverse coordinates on two monitors and rollback after focus loss.
19. **L · E/previews.rs, E/export_tools.rs, E/captions.rs and U/panels/media_browser.rs.**
    Wire checkers, asset sources, jobs, data, hooks and local watches via `E/media_watch.rs:202`.
    Route FC008 and FC009 through host clipboard confirmation and folder reveal. A changed image or expired bookmark cancels the action.
    Cancel a watched import on folder revocation and ignore a late transcript finding after a cue split.
20. **XL · P/graphic_design.rs, E/graphic_templates.rs, U/dock_ui.rs and R/graphic_clip.rs.**
    Add L3 live titles, fields, charts, transfer and panel extension or replacement.
    Reopen a reused title without its owner. Check poster, native restore, user-approved transfer and unsupported export refusal.

There is no separate executable loader to preserve in the surveyed FilmCraft paths.
Do not add effect-library scanning, foreign code in preset imports or an executable MOGRT bridge.
Bind the kit at existing media and encoder factories so a provider cannot outlive its approved session.

## 8. Reference plugins

Use the [inventory](../../redesign/apps/filmcraft.tsv) and [paired cases](../../redesign/pair/fc.tsv).
Each row evaluates an original equivalent workflow. A named codec class requires an independently available implementation.
The table does not promise vendor libraries, bitstream rights or service accounts.
The pancake comparison uses FC032's cross-sequence assembly. The LUT and export preset comparisons share existing rows.

R = `document.read`, E = `document.edit`, P = `document.propose`, M = `media.read`, F = `files`,
B = `background`, N = `native`. Use selection scope unless the operation needs a sequence or dependency graph.
Split grants by entry. A dash means no document API. Session is control work.

| ID and workflow | Kinds | Compute by part | Document | Grants | Earliest level or limit |
|---|---|---|---|---|---|
| FC001 Excalibur | ui.panel, command | session search and dispatch | app commands | R E | L2 |
| FC002 Watchtower | hook.timer, job, io.importer | session diff, host import | common model | B F R E | L2 |
| FC003 Grave Robber | command | session flatten, host remap | timeline | R E | L2 |
| FC010 Compass and export presets | asset.preset, ui.page, command | session settings, host output | app commands | R F | L2 |
| FC013 Animation Composer packs | asset.template, ui.panel, command | host thumbnails, session insert | timeline | R E | L2 |
| FC014 BeatEdit | job, command | graph FFT, kernel beats, session markers | timeline, audio | R M E | L2 |
| FC015 Captioneer | command, asset.template | session word mapping, host shaping | text, timeline | R E | L2 |
| FC016 Drag Zoom | tool.pointer, ui.overlay | session rectangle to Motion keys | motion | R E | L2 |
| FC017 Motion Tracker | job, command, ui.overlay | graph flow, kernel fit, session keys | motion, vector | R M E | L2 |
| FC021 Easify | ui.panel, command | session interpolation edits | motion | R E | L2 |
| FC022 PlumePack | job, io.exporter | session dependencies, host trim and transcode | timeline | R M F | L2 |
| FC023 AutoPod Multi-Camera | job, command | kernel speech activity, session angle cuts | app commands | R M E | L2 |
| FC025 AutoPod Jump Cut | job, command | kernel silence, session ripple | timeline, audio | R M E | L2 |
| FC026 FireCut | job, command | host inference, session reviewed cuts | timeline, text | R M E | L2 |
| FC028 Frame.io review | data.connector, command | session deduplicated markers | timeline | R E F | Partial · local snapshot only |
| FC032 prEdit and pancake assembly | ui.panel, command | session selects excerpts and inserts | timeline, text | R E | L2 |
| FC033 Transcriptize | io.exporter | session speaker and time translation | text, timeline | R F | L2 |
| FC035 Text-Based Editing | ui.panel, doc.checker | session propose timed extractions | text, timeline | R P | L2 |
| FC036 Auto Reframe | job, command | host inference, kernel smoothing, session keys | motion | R M E | L2 |
| FC037 Neat Video | ui.param, raster.effect | session profile, kernel statistics, graph filtering | common model | R E | L2 |
| FC042 Lenscare | raster.effect | graph depth, shader aperture | — | M | L1 |
| FC045 FxFactory transition packs | asset.preset, raster.effect, raster.generator, raster.transition | graph filters, shader generation and wipes | — | none | L1 |
| FC047 Mercalli | job, raster.effect | kernel solve, shader rolling warp | motion | R M E | L2 |
| FC053 RSMB | raster.effect | graph flow and integration | — | none | L1 |
| FC054 Twixtor | raster.effect | graph bidirectional interpolation | — | none | L1 |
| FC056 Red Giant Magic Bullet Looks | ui.panel, color.transform, asset.lut | session grade editor, graph color | image | R M E | L2 |
| FC059 FilmConvert Nitrate | color.transform, asset.lut, raster.effect | graph profile, shader grain | — | none | L1 |
| FC061 Dehancer | color.transform, raster.effect | graph film response and halation | — | none | L1 |
| FC062 Boris FX Continuum Lens Flare Dissolve | raster.transition | shader flare, graph progress blend | — | none | L1 |
| FC063 Boris FX Sapphire Builder | ui.panel, raster.effect, raster.transition | session stack design, graph and shader passes | common model | R E | L2 |
| FC071 Continuum Title Studio | element.object, ui.panel, motion.modifier | session scene, host shaping, kernel motion | text, motion | R E | L3 |
| FC073 Mocha Pro | tool.pointer, job, raster.effect | kernel planar fit, shader screen insert | vector, motion | R M E | L2 |
| FC076 Red Giant Universe | raster.transition, raster.generator, asset.template | shader transitions and title treatment | — | none | L1 |
| FC077 NewBlue Titler and MOGRT-style titles | asset.template, element.object, ui.inspector | session editable graph, host layout, shader styling | text, motion | R E | L3 |
| FC080 BRAW Studio class | io.importer, io.codec, ui.inspector | native raw decode, graph color | image | F R E N | L2 · qualified desktop decoder |
| FC082 AfterCodecs | io.exporter, io.codec, asset.preset | session settings, native encoder | timeline | R F N | L2 · qualified helper |
| FC084 ProEXR | io.importer, io.codec, io.exporter | kernel channel pack and unpack, host image I/O | image | F E | L2 · auxiliary views required |
| FC088 AudioDenoise | audio.effect | graph FFT, kernel suppression | — | none | L1 |
| FC098 Film Impact | asset.preset, raster.effect, raster.transition | graph treatment, shader transitions | — | none | L1 |
| FC100 Syncaila | job, command | graph correlation, kernel match, session alignment | timeline, audio | R M E | L2 |


### All 100 cases

Assign each ID once by the first level that covers the stated local workflow.
Count packaged data at its first usable level in that workflow. A qualified native implementation counts on desktop only.
Numbers below are FC suffixes. Partial means a useful subset and blocked means no defining action.

| Result | Count | Inventory numbers |
|---|---:|---|
| L1 | 41 | 38–40, 42–45, 48–50, 52–55, 57–62, 64–70, 72, 76, 78, 86–95, 98 |
| L2 | 54 | 1–27, 31–37, 41, 46–47, 51, 56, 63, 73–75, 79–85, 96–97, 99–100 |
| L3 | 2 | 71, 77 |
| Partial | 3 | 28–30 |
| Blocked | 0 | — |

Cumulative complete totals are 41, 95 and 97.
FC008 uses `clipboard` and a host-confirmed image snapshot. FC009 uses a host reveal action on a granted folder
after a direct gesture. Neither grants arbitrary shell access. Recheck the clipboard content or bookmark on acceptance.
FC028–030 allow imported review notes and local music or stock previews. Online accounts, synchronization and
licensed downloads remain unavailable while the network gate is closed.
FC080–085 evaluate the decoder, encoder and delivery mechanisms with independently supported formats.
A requirement for a particular proprietary implementation remains outside those counts.

## 9. First five plugins to prove

1. **Float glow, FC064.** Verify package and entry module digests against EffectCraft.
   Repeat the same threshold 1, radius one delivered sample, strength 0.5 impulse.
   A center of (10,0,0,1) gives (10.5,0,0,1) and a clear neighbor gives (0.5,0,0,0.5).
   Exercise clip and adjustment, mask once, two placements, Hold Filters, undo, reopen, reverse seek and export.
   Remove only the second placement's dependency in a negative fixture with distinct pins. Reject stale previews.
2. **Cut flare, FC062.** Use the coded [22,26) cut, reverse progress, one-sided fade and translucent midpoint.
   Refuse a bad trim before committing. Compare monitor, Export Frame and decoded sequence output.
3. **Dialogue cut panel, FC035.** Perform the reviewed ripple in §3 using existing words without a media grant.
   Change sequence, lock a linked track and revoke independently. Every failed acceptance leaves the edit unchanged.
4. **Dialogue cleanup, FC088.** Check sample offsets, stateful seek, live mix, preview cache and export with a parallel dry bus.
   Confirm exact impulse alignment and a single tail. Reject a layout the entry cannot process.
5. **Delivery preset and encoder, FC082.** Select a local destination, encode timestamps and six channel labels,
   cancel after starting the sidecar, then retry successfully. Compare CLI and GUI and reject unsupported browser execution.

## 10. Risks and open questions

1. **Transferability.** Compare exact package and module hashes plus independent float oracles at identical input grids.
   Any app-specific guest variation fails the second-host proof.
2. **Hidden render branches.** Record route selection and reject intentionally incomplete results in every §4 sink.
   A green test with zero executions of its named backend is invalid.
3. **Handle math.** Property-test randomized trim, hold, VFR, speed and alignment combinations against frame-coded samples.
   A committed transition must have every required sample.
4. **Latency.** Measure p95 scrub and playback cost, dropped frames and audio underruns against matched built-ins.
   Advertise real-time support only for qualified layouts and backends.
5. **Color and memory.** Compare mixed-gamut nests and 4K float intermediates before display. Measure peak GPU and CPU allocation.
   Reject unbounded halo requests before allocating.
6. **Editorial scope.** Diff the exact previewed and committed affected sets under randomized locks and links.
   Any unrelated shift or residual event blocks exposure.
7. **History.** Round-trip cross-version folder restoration with missing packages and stale checkpoints.
   Require byte retention or explicit refusal before touching the destination.
8. **Host size.** Compare handwritten adapter work with domain refactoring, fixtures and deletions.
   Extract shared timing and execution helpers if adapter code exceeds the second-host budget.

## Spine change requests

- Expose the [compute](../compute.md) distinction between an empty endpoint, missing handles and pending decode to timeline edits.
  FC096 needs that distinction before an edit can commit.
- Specify seek, timestamp reordering, channel layout and flush for `io.codec` with bounded streaming buffers.
  FC080–085 require them on both preview and delivery routes.
