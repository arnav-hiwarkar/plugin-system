# AniCraft

Design against `plugins-anicraft` at `3466648aa806`. Nothing in this proposal is built yet.
The first authoring proof changes one exposure of one symbol instance.
A sibling using the same library symbol must keep its pose, keys and appearance.

## 1. Snapshot

AniCraft is a 2D animation editor with scenes, symbols, tweens, armatures and a Test Movie player.
D, E and R below mean `crates/doc/src`, `crates/engine/src` and `crates/render/src`.
UI paths start at repository `src/`. Other paths are literal.

- `Cargo.toml:107` and `src/main.rs:293` locate the desktop app. `src/web.rs:62,92` boots WebRunner.
  The app owns its editor shell. `crates/cli/src/lib.rs:507` and `src/main.rs:269` expose automation callers.
- craft-libs including Craft UI 0.1.0 uses `75cec4842c5d` (`Cargo.toml:62`, `Cargo.lock:2007`).
  Direct Craft UI integration is native-only. egui 0.37.0 uses `861d60a65c50` (`Cargo.toml:222`, `Cargo.lock:2646`).
  wgpu resolves to 30.0.1 (`Cargo.toml:65`, `Cargo.lock:7667`).
- The [source scan](../research/app-seams.md#counting-commands) finds 435 distinct literal IDs.
  `E/lib.rs:147,168,243` builds and searches CommandSpec values with a mutates flag.
- `D/lib.rs:1298,1382,1679,1871,1983,2009` defines Keyframe, Layer, Timeline, Symbol, Scene and Document.
  Shared subtrees make snapshots practical. The stage stores f32 fps (`D/lib.rs:1952–1961`).
- `.anicraft` uses versioned JSON with a shared path table. Baseline 3 supports named scenes.
  Versions 4–6 add mixed armatures, extended paths and timing boundaries (`E/format.rs:13–38`).
- `E/lib.rs:429,810,850–910` snapshots mutating commands and restores failed edits.
  `E/history.rs:130,168` exchanges snapshots. Groups, previews and gestures have distinct rules (`E/lib.rs:967,1092,1107`).
- `D/eval.rs:239–307` evaluates a timeline into a DisplayList. CPU rendering uses Rayon (`R/lib.rs:22,139–151`).
  `E/render_service.rs:46,430–518` schedules and caches tiles. `crates/gpu/src/lib.rs:69,182` owns accelerated frames.
- `crates/plugins/src/manifest.rs:17–33` already distinguishes commands, frame scripts, exporters and eases.
  Replace all four paths. Keep authored animation, sampled curves and player actions usable independently of package code.

## 2. Kinds hosted and slots

Follow [kinds](../kinds.md), [spine](../00-spine.md) and [adapter](../adapter.md).
Anchors locate the native behavior to mirror. S is presentation, M mapping, L cross-module and XL scheduling or fidelity.
L0 accepts asset data. Invocation still requires the relevant level and binding.

| Kind | User slot | Native anchor | Level | Grade and reason |
|---|---|---|---|---|
| `vector.generator` | procedural shape on stage | D/eval.rs:1096 | L1 | L · evaluated paths and bounds |
| `vector.effect` | object path operator | D/eval.rs:367,610 | L1 | L · topology and tween order |
| `motion.modifier` | pose, tween or repeated element | D/eval.rs:358,430 | L1 | L · separate clocks |
| `expr.function` | sampled ease function | D/easing.rs:927,961 | L1 | M · pure bounded table |
| `paint.brush` | Brush tool stroke | E/cmds_brush.rs:245,261 | L1 | L · pressure and editable vector result |
| `raster.effect` | object or layer filter stack | D/filter.rs:149,297 and R/lib.rs:535 | L1 | XL · tiled isolation and masks |
| `raster.generator` | generated bitmap symbol | D/eval.rs:1096 | L1 | L · nested playback and fallback |
| `raster.blend` | group blend selector | R/lib.rs:385 | L1 | XL · destination-dependent tiles |
| `color.transform` | color effect | R/paint.rs:61 | L1 | L · encoded versus linear channels |
| `audio.effect` | placed sound insert | E/cmds_sound.rs:37,526 | L1 | XL · player, scrub and mix parity |
| `text.checker` | text and field review | D/eval.rs:1290 | L2 | M · ranges |
| `text.completion` | editing caret | D/eval.rs:1290 | L2 | M · stale text |
| `doc.checker` | publish compatibility report | E/publish.rs:176 | L2 | M · reachability |
| `geometry.snap` | joints and stage guides | src/stage.rs:1919,1950 | L2 | M · nested coordinates |
| `asset.source` | Library packs | src/library.rs:458 | L2 | M · paging |
| `data.connector` | data binding | D/data.rs:49,57 | L2 | M · validate rows |
| `io.importer` | Import to Stage or Library | E/cmds_file.rs:408,660 | L2 | L · symbol relinking |
| `io.exporter` | Export and Publish Settings | E/publish.rs:176 and E/plugin_export.rs:95 | L2 | L · bundle staging |
| `io.codec` | bitmap or sound library format | E/cmds_file.rs:711 and E/cmds_sound.rs:19 | L2 | L · bounded decode |
| `io.preview` | symbol or import thumbnail | src/frame_picker.rs:196 | L2 | M · viewport budget |
| `command` | menu, shortcut or search | src/menus.rs:12 and src/dialogs.rs:292 | L2 | M · active timeline |
| `ui.panel` | dock or float | src/dock.rs:19,41 and src/dock_float.rs:96 | L2 | L · custom layout |
| `ui.inspector` | rig or pose details | src/panels.rs:840 | L2 | M · exposure target |
| `ui.param` | custom curve or pose slider | src/plugins_ui.rs:156 | L2 | M · ordered preview |
| `ui.page` | preferences or publish options | src/dialogs.rs:420 and src/plugin_export_ui.rs:172 | L2 | M · validate profile |
| `ui.status` | stage footer | src/panels.rs:475 | L2 | S · progress |
| `ui.overlay` | stage guide or onion ghost | src/lasso.rs:220 | L2 | M · clipping |
| `ui.decorations` | layer and depth badges | src/layer_depth.rs:105 | L2 | S · visible layer marks |
| `ui.lane` | exposure and viseme strips | src/timeline.rs:521 | L2 | L · holds and scroll |
| `tool.pointer` | Tools and options | src/app.rs:14 and src/panels.rs:79,106 | L2 | L · capture |
| `job` | trace, analyze or publish | E/cmds_audio_keys.rs:248 and E/publish.rs:58 | L2 | L · revision and cancel |
| `hook.event` | selection or player event | E/lib.rs:910 and E/player.rs:251 | L2 | L · separate player authority |
| `hook.timer` | periodic local check | src/app.rs:4785 | L2 | M · background budget |
| `hook.check` | save or publish check | E/format.rs:293 and E/publish.rs:176 | L2 | M · bounded reply |
| `element.object` | live rig symbol | D/lib.rs:1871 | L3 | L · baked pose fallback |
| `element.field` | bound text | D/eval.rs:1290 | L3 | L · static value |
| `element.widget` | interactive button | D/player.rs:231,241 | L3 | XL · exported behavior |
| `element.chart` | animated data symbol | D/data.rs:57 | L3 | L · offline paths |
| `asset.preset` | ease and filter library | E/filter_library.rs:21,34 | L0 | M · native limits |
| `asset.palette` | Swatches | D/lib.rs:2009–2039 | L0 | S · colors |
| `asset.gradient` | gradient stops | D/lib.rs:202 | L0 | M · interpolation |
| `asset.brush` | brush presets | E/cmds_brush.rs:213 | L0 | M · pressure bounds |
| `asset.pattern` | bitmap fill | R/paint.rs:99 | L0 | M · size |
| `asset.template` | starter rigs | D/lib.rs:1871 | L0 | L · remap hierarchy |
| `asset.theme` | Appearance | src/app.rs:849 | L0 | S · tokens |
| `asset.workspace` | layouts | src/dock.rs:41 | L0 | M · restore floats |
| `asset.keymap` | shortcuts | src/keymap.rs:120,162 | L0 | M · conflicts |
| `asset.shader` | filter or bitmap generator | R/lib.rs:356 | L0 | L · L1 device checks |
| `asset.dictionary` | field vocabulary | D/eval.rs:1290 | L0 | S · words |
| `asset.snippet` | action templates | E/cmds_actions.rs:21 | L0 | M · validated actions |
| `asset.macro` | saved commands | E/cmds_macro.rs:40,56 | L0 | M · recheck steps |
| `asset.model` | speech or tracing model | E/cmds_audio_keys.rs:50 | L0 | L · inference budget |
| `asset.locale` | language resources | src/dialogs.rs:420 | L0 | S · namespace |

At L2 propose `inference@1` only for desktop Jobs with an admitted compute context, scoped source
and [model dependencies](../compute.md#inference-service). L0 installation alone offers no recognition.
For AC066 require a speech-to-pose model or timed phoneme alignment and a checked mapping into this
symbol's labels. A transcript cannot supply those timings. Withhold generation if alignment is missing.
Keep manual mouth keys editable after model removal.

Exclude `raster.transition` because exposures have no paired cut with media handles.
Exclude `mesh.effect` and `material.node` because armatures deform 2D content without a mesh or material stack.
No graded LUT browser, worksheet formulas, note sequencer or citation library is offered.
Exclude `asset.lut`, `table.function`, `audio.instrument`, `note.effect` and `cite.source`.

## 3. Document API

Use [document API](../document-api.md) handles over the common model.
A library definition and a placement of it are separate targets. Never derive identity from the selected row.

| Node | Key properties and links |
|---|---|
| Document, stage, scene | dimensions, fps, background, stable scene ID, movie range |
| Library folder, symbol | name, SymbolId, graphic/movie clip/button, timeline, registration |
| Timeline and layer | scene or symbol owner, LayerId, parent, mask, guide, locked, depth |
| Exposure | stable key ID, start, duration, label, sound, pose, tween, action |
| Element | ElementId, transform, fill, stroke, filter chain, text or symbol link |
| Instance | definition, first frame, loop mode, name and occurrence path |
| Armature | bones, parent joints, limits, weights and keyed pose |
| Sound and bitmap | library identity, duration or size, placement and trim |
| Publish profile | selected formats, ranges, options and dependencies, no ambient path |

Use `D/lib.rs:580–592` IDs. Add durable scene and exposure identities. Scope repeated element IDs by timeline, layer and exposure.
Read authored holds separately from the evaluated pose. Return a pinned occurrence path, child frame, cycle and stage transform.
Copy a symbol graph in dependency order. Remap each internal edge once, retain shared children and refuse cycles.

- **motion** sets pose angles, keys, ease tables, motion paths and constraints. Validate joint limits and weights.
- **timeline** splits holds, moves spans, changes cadence, enters a symbol and returns to its specific parent occurrence.
- **vector** edits cubic paths, converts strokes to fills and traces selected bitmaps. Preserve compound winding and guide links.
- **image** binds bitmap fills, masks and filters. **text** splits shaped lines while preserving style and registration.
- **audio** reads bounded sound windows and places cues. **scene** exposes the 2D camera and transforms only.
- **table** exposes supported rows and typed columns in `D/data.rs:49–105` for data-driven artwork.

Classify the 435 scanned IDs and all runtime additions as scoped query, staged edit, brokered operation or denied.
The mutates bit cannot decide file access, playback effects or automation safety.
Generate typed bindings. Reject arbitrary scripts, management, raw macros, path strings and implicit selection expansion.
The priority operations below require explicit targets even where the UI provides defaults.

| App command | Anchor under E/ | Principal check |
|---|---|---|
| `library.items` | cmds_library.rs:19 | scoped listing |
| `library.new_symbol` | cmds_library.rs:21 | fresh definition |
| `library.rename` | cmds_library.rs:30 | folder collision |
| `library.duplicate` | cmds_library.rs:32 | remap references |
| `library.symbol_frames` | cmds_symbol_frames.rs:25 | paged labels |
| `element.set_loop` | cmds_draw.rs:38 | actual child length |
| `timeline.insert_frame` | cmds_timeline.rs:12 | affected span |
| `timeline.insert_keyframe` | cmds_timeline.rs:14 | hold versus motion |
| `timeline.move_spans` | cmds_timeline.rs:18 | no overlap |
| `timeline.create_motion_tween` | cmds_timeline.rs:19 | compatible element |
| `motion.set_key` | cmds_motion.rs:33 | track type |
| `motion.set_path` | cmds_motion.rs:37 | path timing |
| `ease.set` | cmds_ease.rs:30 | finite curve |
| `bone.add` | cmds_bone.rs:26 | parent cycle |
| `bone.bind` | cmds_bone.rs:39 | point ownership |
| `bone.pose` | cmds_bone.rs:48 | joint limits |
| `sound.place` | cmds_sound.rs:37 | library item |
| `sound.lip_sync` | cmds_audio_keys.rs:42 | approved voice and graphic |
| `sound.analyse` | cmds_audio_keys.rs:50 | bounded media samples |
| `actions.set` | cmds_actions.rs:21 | approved typed targets only |

Stage the complete transaction against one Snapshot including editor and cut state.
Validate all generated nodes, references, reply and grant before publication.
Reject the second operation of a multi-layer pose and verify no first edit, event, clipboard effect or history remains.

## 4. Compute integration

Use [compute](../compute.md) and [engine](../engine.md). Build one plan at the evaluated occurrence and requested time.
Keep the distinction between authoring, linear movie rendering and interactive playback throughout the adapter.

### Timing and geometry

1. Convert movie frame to scene and local frame with `D/lib.rs:2172–2176`.
   Use zero-based frames and half-open [start,start+duration) exposures (`D/lib.rs:1298,1352`).
   Preserve the stored finite fps when deriving sample boundaries. Avoid accumulating rounded duration per frame.
2. Resolve a hold, guide, tween and displayed elements at `D/eval.rs:335–367`.
   Apply a sampled ease at progress evaluation (:430). Keep classic/shape and motion spans mutually exclusive.
   A motion modifier gets the resulting per-element pose before world transform and display-list emission.
3. Graphics use local offset from the key start plus first frame (`D/lib.rs:568`, `D/eval.rs:1236–1248`).
   Loop takes modulo length, PlayOnce clamps and SingleFrame fixes the pose.
   A movie clip outside the player uses `instance_start` (:859) across contiguous keys holding the same element and symbol.
   Inside Test Movie use the path-specific playhead or button state (`D/player.rs:225–246`).
4. Example with a four-frame child, first frame zero, consecutive keys at 3 and 8 and the same instance.
   At parent frame 9 the looping graphic shows 1. The movie clip shows (9 − 3) mod 4 = 2 outside Test Movie.
   Breaking continuity before 8 resets the movie clip. Enter and exit must preserve the chosen occurrence and cycle.
5. Emit generator paths and run vector effects in `D/eval.rs:1096` after tween evaluation but before flattening.
   Keep cubic controls, winding, text outlines, registration and clip chains. Bound added segments and symbol depth against
   `D/eval.rs:14–48,132`. Treat exhausted work as incomplete. A truncated drawing cannot pass final export.
6. A brush receives bounded sample positions, pressure and tip settings in `E/cmds_brush.rs:139,185,245–261`.
   Compute a kernel stroke, then let the host commit editable geometry with the native paint order and region.
   Store normal paths for baked strokes. Do not require the brush package to redraw them.
7. For a pure ease, evaluate the function on the host's sampling grid once when chosen.
   Validate count, finite range and endpoints before `D/easing.rs:961`. Save SampledEase and use :999 during evaluation.
   A live motion modifier instead retains a placement and participates in scheduling.

### Picture and state

`D/lib.rs:70` defines straight sRGB. `R/paint.rs:10,49–61` premultiplies and supports linear gradient interpolation.
`R/lib.rs:41,62,74` distinguishes premultiplied float Pixmap, straight RGBA8 and premultiplied RGBA8.
Unassociate encoded RGB, decode sRGB, then premultiply into linear RGBA32F for the kit. Reverse on return.
Define transparent black at zero alpha. Validate before host clipping. Avoid a second gradient transfer.
The stage camera is an animated 2D transform. Layer depth affects placement. It supplies no sampled Z plane.
Offer no 3D lights, motion vectors, depth or Cryptomatte. A job can derive motion from evaluated poses.

- Generate bitmap sources before object filters. Apply raster and color passes at the isolated filter run
  (`R/lib.rs:356–411,470,535`). A blend reads the correct group backdrop.
  Preserve mask and group order, including luminance coefficients (`D/lib.rs:1471,1504`) and group opacity once.
- Transform requested stage tiles into local coordinates, expand by halo and signed growth, round outwards and clip.
  Reuse the native full-scene fallback when an isolated run cannot be tiled. Respect `R/lib.rs:25`'s 4,096² pixel limit.
  Reject required growth outside budget. Compare a filtered edge across a tile seam with a full render.
- Graph runs stock filters. Kernel handles custom CPU paths and motion. Shader uses qualified real or software wgpu.
  Native requires the contained desktop helper and explicit grant. A failed device discards outstanding textures and stale replies.
- Plan prior frames only against an earlier stack stage. Other layers or sound require `media.read`.
  Bound onion, temporal and nested sampling together. Reject cycles and never treat an onion image as a source.
  For stateful passes checkpoint by full occurrence, loop policy, frame, seed, state schema and cumulative input identity.
  Seek from a verified predecessor. Do not reuse Test Movie state for linear publication.

| Route | Required coverage |
|---|---|
| D/eval.rs:239–307 | scene, arbitrary timeline, camera, player and nested symbol evaluation |
| E/render_service.rs:77–172,277–298 | preview tiles, prepared lists, reference video, in-place editing and parent onion |
| E/render_service.rs:363–424,430–518 | scene, view, single, batch and tile caches |
| src/stage.rs:63–101,277,326 and src/gpu_stage.rs:197 | playback, pasteboard, retained GPU tiles and device failure |
| src/library.rs:993 and src/frame_picker.rs:136–141 | thumbnails using direct evaluation must include the same dependencies |
| R/lib.rs:139–151,411 | direct CPU, cut-aware rendering and prepared GPU scenes |
| E/cmds_file.rs:367–384,730–755 | PNG, SVG and sprite sheet, including trim, pivot and blank frames |
| E/cmds_file.rs:856,884,971,1006 | video with temporary sound, raster and SVG sequences |
| E/cmds_file.rs:1052,1074,1116 and R/html.rs:1056 | Lottie, HTML and GIF need independent feature checks |
| E/publish.rs:176,428–463,751 | per-format steps and ZIP assembly must retain cancellation and dependencies |
| E/plugin_export.rs:95,125,155,268 and src/plugin_export_ui.rs:86 | replace one-result JSON exporter with bounded streams and staged desktop or browser sinks |

Extend scene and view keys with binding generation, package digest, entry, placement, evaluated parameters,
nested dependencies, camera, frame, draft, skin, actual crop, scale, output format and device identity.
Recheck grants on reuse and publication. Invalidate cached symbol thumbnails on child edits and package changes.

### Audio and playback

- `E/cmds_audio_keys.rs:248–298` resolves the heard interval, sample rate, looping and trimmed PCM.
  Use the host frame-start calculation at both boundaries. Convert a chosen inclusive end to its next boundary once.
  Analyze only authorized samples. A lip-sync job returns labeled poses and confidence, never a replacement sound.
- Attach `audio.effect` per voice before summation in `crates/audio/src/mix.rs:159`.
  Convert to planar f32 with sample-offset events. Pre-grow state, compensate latency, preserve event tails and stream wraps.
  Cover `src/sound.rs:188–219,251–264`, `E/cmds_sound.rs:526` and movie audio at `E/cmds_file.rs:884`.
  Use an AudioWorklet for web playback and a browser worker for offline processing.
  No session calls in the callback. Compare scrub and render after a seek to the middle of a loop.
- Test Movie runs typed actions separately. Replace synchronous `E/player.rs:51–55` script calls with a bounded
  `hook.event` at an explicit player step. Pause only that player's advancement while the session reply is pending.
  Keep the UI responsive. Validate the entire proposed action list against the original player path and step.
  Allow only player actions, share one step budget and reject late replies or jump loops. No document edits.
- Keep authored actions and the supported source subset in `E/cmds_script.rs:1–11` separate from package execution.
  Preserve unsupported text inertly. Export portable actions only after target validation.
  Bake selected visual frames or report loss when an output cannot represent interactivity. Never embed an installed module.

## 5. UI integration

Use [UI](../ui.md). Install Craft UI on both targets, route raw input unconditionally at `src/app.rs:5183`,
distinguish injected clicks and preserve the unsaved-document decision and `src/gpu_stage.rs:197` frame guard.
Add a persistent Extensions panel to `src/dock.rs:19,41`, Window, layout parsing, reset and floating dispatch.
At L3 extend Properties, Library and Timeline. Qualify Frame Picker and then Library for user-selected body replacement after the two Info proofs
under `ui.replace` at `src/dock_ui.rs:865,947`. Keep array-preview guards, native menu, restore and consent outside the body.

- In `src/panels.rs:840,3458` generate object, filter and tool rows. Key only properties supported by the native span.
  Reuse easing and motion tracks. Offer sampled functions in Ease. No general expression evaluator is implied.
- Map screen points through stage pan, zoom, camera, editable parent and symbol inverse.
  Run an attached processor's `overlay` in the session. Use `ui.overlay` for independent guides.
  Draw ghosts in stage space, hit-test with screen tolerance and cancel on noninvertible transforms.
  Snap joints before proposing a pose. Release capture on tab change, closure or disable.
- A lane at `src/timeline.rs:521` draws holds, planned mouth shapes and key markers over visible frames only.
  A Frame Picker panel can pin multiple symbols for browsing. Resolve the edit target separately on every pick.
  Use paged labels and visible thumbnails. Existing limits are six thumbnails and eight milliseconds per pass
  (`src/frame_picker.rs:28–41`). Draft ghosts stay separate from playback caches.
- Factor `E/cmds_draw.rs:802–829` into an explicit single-instance operation.
  Split an interior hold only when preserving the prefix. Reject invalid child frames and unsupported motion splits.
  Keep ordered pick and release events. Coalesce absolute scrub moves. One accepted pick creates one undo record.

## 6. Persistence

Follow [persistence](../persistence.md). `E/format.rs:293–315` builds shared paths, writes a typed document
and sanitizes after reading. Unknown fields risk loss through `D/lib.rs:2056` DocumentFile.
`crates/actions/src/lib.rs:488,641` stores plugin script ID and entry without an exact implementation pin.

1. Add envelope 7 for live placements and durable IDs. Check before typed projection and before `version_for` can return 6 early.
   Keep existing lowest-compatible versions for documents without new data. Readers through 6 reject version 7.
2. Put records on the owning element, exposure, filter, sound, player binding or publish profile.
   Preserve native tracks once, stable parameter IDs, typed links, bounded opaque bytes and fallback.
   Record package and entry IDs, kind version, saved-state version, package version and digest.
   Keep sampled eases and baked ordinary poses readable without executing code.
3. Include records in equality, history, symbol duplication, path-table rebuild, file save and `src/autosave.rs:30,140,184`.
   Copy fresh placement IDs and remap references. Reject unknown unsafe remaps and invalid values before repair can conceal them.
4. Opening never executes or enables anything. Missing entries keep their bytes and show a reason and verified fallback.
   Refuse silent output loss. Preserve old script references inertly. An explicit approved pure migration commits once or leaves the original.

## 7. Required changes

S <200, M 200–799, L 800–2,499, XL ≥2,500 handwritten lines per item with tests.
Keep the runtime, gate, views, plan execution, bounded storage and conformance in the kit.
`crates/plugin-adapter` supplies mappings and host callbacks. Target 800 handwritten lines at L1 and 1,900 through L2. The app owns exposure and player semantics.

### Changes to make once in craft-libs

1. **M · anicraft-format, format and doc.** Add header checks and opaque record support for version 7.
   Test an old reader and unknown payload through a shared-path rewrite.
2. **M · timeline, time and parameter bridge.** Supply stable node IDs, sampled curves and exact frame-to-sample boundaries.
   Test 23.976 fps, negative overshoot and duplicate labels without drift or remapping.
3. **L · ui-shell, ui-panels, ui-contract and keymap.** Share embedding, panel placeholders, trusted input and command exposure.
   Test web and desktop focus, repeated layout, missing floats and simulated approval.
4. **M · frame, audio and atomic.** Share typed views and staged multi-file sinks.
   Cancel a sprite sheet after texture creation and verify no new sidecar or destination.

### Changes in this app

1. **M · Cargo.toml, src/app.rs, src/web.rs, src/platform.rs and E/lib.rs.**
   Mount the kit and file installer per app session. Show one eligible entry and one incompatible entry without running either.
2. **L · D/lib.rs, D/easing.rs, E/format.rs, E/history.rs and src/autosave.rs.**
   Persist scene, exposure and placement IDs through copy, undo and recovery.
   Verify a missing package through versions 3–7 and reject duplicate IDs and invalid private state.
3. **L · E/lib.rs, E/cmds_macro.rs, E/cmds_draw.rs and E/cmds_symbol_frames.rs.**
   Generate the command policy and snapshot transaction. Recheck a saved macro step by step.
   Refuse management through a macro and a hold split that would change earlier motion.
4. **L · D/eval.rs, E/cmds_bone.rs, E/cmds_library.rs and E/cmds_timeline.rs.**
   Expose pose, occurrence and graph-copy operations. Test sibling isolation, cycles and a failed second joint edit.
5. **L · D/easing.rs, D/eval.rs, E/cmds_ease.rs and E/cmds_brush.rs.**
   Wire sampled ease, motion, vector and brush plans. Compare equal-duration spans and verify a baked stroke after removal.
6. **XL · D/filter.rs, R/lib.rs, crates/gpu, E/render_service.rs and src/stage.rs.**
   Execute filters, generated bitmaps, color and blends on every §4 route.
   Compare tile and full render under a moving mask and revoke after preview but before export.
7. **L · E/cmds_audio_keys.rs, E/cmds_sound.rs, crates/audio and src/sound.rs.**
   Add analysis windows and sound inserts. Verify trim, loop, event tails and an exact viseme boundary after resampling.
8. **L · src/dock*, src/panels.rs, src/frame_picker.rs, src/timeline.rs, src/stage.rs and src/menus.rs.**
   Bind panels, controls, lanes, overlays and tools. Test keyboard selection, lost capture and restoration from a crashed float.
9. **L · E/player.rs, D/player.rs, E/cmds_actions.rs and crates/actions.**
   Replace frame-script execution with checked player events and actions.
   Test two independent nested playheads, a late reply, a loop and an illegal authoring operation.
10. **XL · E/publish.rs, E/cmds_file.rs, E/plugin_export.rs, R/html.rs and src/plugin_export_ui.rs.**
    Add import, codec, exporter and publisher integration. Move web export off the UI thread.
    Test a multi-file atlas, unsupported action, stale worker, path collision and cancellation without publication.
11. **L · E/cmds_data.rs, E/cmds_text.rs, src/library.rs and E/publish.rs.**
    Supply data, checkers, asset browser, previews, hooks and tracing jobs.
    Change the selected scene during a job and verify zero cross-scene edits or stale thumbnails.
12. **L · D/lib.rs, D/field.rs, D/player.rs and src/dock_ui.rs.**
    Add L3 live rig, field, chart and button fallbacks, transfer and panel switches.
    Reopen an absent rig, restore native Frame Picker and verify transferred symbols have new IDs.
13. **XL · crates/plugins, E/cmds_plugin.rs, E/plugin_export.rs, src/plugins_ui.rs and src/platform.rs:736.**
    Remove manifest discovery, configurable folder registry, ABI 1, `plugin_may_call`, install/run/reload commands and startup preview.
    Retire `crates/plugins/src/runtime.rs:16,78–104` and `registry.rs:53,134,167` together after all four replacements pass.
    Port command refusal, sampled ease, frame budgets and export tests. Old folders and binaries must cause zero execution.
    Preserve native document actions and explicit source text. No legacy executable migration.

## 8. Reference plugins

The [100 workflows](../../redesign/apps/anicraft.tsv) include historical tools and built-in reference features.
Classify the equivalent authoring result in AniCraft. No foreign runtime or binary compatibility is assumed.
R = `document.read`, E = `document.edit`, M = `media.read`, F = `files`, U = `ui.replace`.
Limit reads to selection unless the operation needs the library graph or a full timeline.
Session means control work. A dash means no document API. Each entry receives only its own grants.

| ID and workflow | Kinds | Compute by part | Document | Grants | Earliest level or limit |
|---|---|---|---|---|---|
| AC001 Flanimate Power Tools | ui.panel, command, tool.pointer | session tools, kernel pose solve | motion | R E | L2 |
| AC002 Smart Magnet Rig | ui.panel, command | session joint graph edits | motion | R E | L2 |
| AC004 KineFlex | tool.pointer, ui.overlay, command | kernel IK, session drag | motion | R E | L2 |
| AC006 Smart Magnet Joint | geometry.snap, tool.pointer | session candidate search, host snap | motion | R E | L2 |
| AC009 Set Registration Point | command | session pivot compensation | vector, motion | R E | L2 |
| AC011 Create IK Objects | command | session bones and constraints | app commands | R E | L2 |
| AC012 Move / Solve | tool.pointer, command | kernel constrained solve, session pose | motion | R E | L2 |
| AC013 SMRize Parented | command | session parent traversal and rig edits | motion | R E | L2 |
| AC017 Smart Graphic Control | ui.panel, command | host thumbnails, session choose | timeline | R E | L2 |
| AC019 TransPoser | ui.panel, motion.modifier, command | kernel pose interpolation, session keys | motion | R E | L2 |
| AC022 Sound Sync | ui.lane, command | host scrub, session pose alignment | audio, motion | R M E | L2 |
| AC023 Tween Manager | ui.panel, command | session span edits | timeline, motion | R E | L2 |
| AC026 Create Motion Guide | command | kernel path fit, session link | vector, motion | R E | L2 |
| AC029 Timeline Block To Symbol | command | session hierarchy remap | timeline | R E | L2 |
| AC030 Stagger Tween | command | session span shift | timeline | R E | L2 |
| AC032 Effects Tween | motion.modifier, command | kernel parameter interpolation, session keys | motion | R E | L2 |
| AC034 Duplicate Symbol Recursive | command | session graph copy | common model | R E | L2 |
| AC036 Convert To Keyframe Advanced | command | session span split and rig binding | timeline, motion | R E | L2 |
| AC044 Giskard reusable character | asset.template | host hierarchy insertion | — | none | L1 · includes L0 template |
| AC045 Timing Chart | ui.lane, command | session spacing, host key moves | motion | R E | L2 |
| AC050 Tween 2 Keys | command | host sampled poses, session holds | motion, timeline | R E | L2 |
| AC051 FrameEDIT | command | session child clock resolution | timeline | R | L2 |
| AC056 Trace Sequence | job, command | kernel contour fit, session vector keys | vector, timeline | R M E | L2 |
| AC060 Frame Extender | command | session duration edits | timeline | R E | L2 |
| AC062 Frame Jumper | command, ui.panel | session player ranges | app commands | R | L2 |
| AC065 Convert to Ns | command | host pose sampling, session cadence | timeline | R E | L2 |
| AC066 SmartMouth | job, command | offline inference, mapped pose keys | audio, motion | R M E | Partial · no qualified alignment |
| AC073 Sync Symbols to Timeline | command | session loop offsets | timeline | R E | L2 |
| AC075 EaseCaddy | expr.function, ui.panel, command | kernel samples, session reuse | motion | R E | L2 |
| AC076 MotionSketch | tool.pointer, command | kernel fit, session path | vector, motion | R E | L2 |
| AC080 FrameSync | ui.lane, command | host audio, session label mapping | audio, timeline | R M E | L2 |
| AC087 Unim / Canim | io.exporter | kernel atlas, session attachment metadata | motion, image | R M F | L2 |
| AC088 Keyframe Caddy Pro | ui.panel, command | host thumbnails, session exposure edit | timeline | R E | L2 standalone, L3 with U for replacement |
| AC089 Snap.svg Animator | io.exporter | session paths, transforms and assets | vector, timeline | R M F | L2 |
| AC091 Swiffy-style HTML banner | io.exporter, doc.checker | session action validation and HTML | timeline | R F | Partial · unsupported scripts |
| AC092 DragonBones DesignPanel | ui.panel, io.exporter | kernel weights and atlas, session skeleton | motion, vector | R M F | L2 |
| AC093 Ruffle | io.preview | foreign movie execution unavailable | — | F | Blocked · no SWF player |
| AC096 Actions wizard | ui.panel, command | session typed action creation | app commands | R E | L2 |
| AC098 HTML5 Canvas publish | io.exporter, asset.preset | session portable scene and action bundle | timeline, vector | R M F | L2 |
| AC099 Generate Sprite Sheet | io.exporter | host raster, kernel packing, session pivots | timeline | R M F | L2 |


### All 100 cases

Count once at the earliest complete level. AC suffixes below identify each decision.
These estimates include native edits and baked results when those satisfy the workflow.

| Result | Count | Inventory numbers |
|---|---:|---|
| L1 | 1 | 44 |
| L2 | 95 | 1–19, 21–43, 45–65, 67–90, 92, 94–100 |
| L3 | 1 | 20 |
| Partial | 2 | 66, 91 |
| Blocked | 1 | 93 |

Cumulative complete totals are 1, 96 and 97. AC044 is usable as an L0 data template and included by L1.
Count AC020 as L3 for persistent live controller objects. AC019 can map existing bindings to ordinary pose keys.
AC042 can change its own tool settings only. The Plugins window retains activation.
AC091 exports a supported banner locally but cannot translate arbitrary legacy scripts.
AC093 requires a legacy SWF runtime. The proposed player executes only the host's supported action model.

## 9. First five plugins to prove

1. **Ease shelf, AC075.** Install a sampled function, apply it to a tween and remove the package.
   Reopen and compare every inbetween. Reject a malformed sample table before it enters history.
2. **Pose picker, AC088.** Choose the second of two equal placements on a held parent frame using only the keyboard.
   Compare prefix, sibling and nested child after undo, redo and reopen. Reject a split inside unsupported motion.
3. **Dialogue poses, AC066.** Map a trimmed looping sound to labeled mouth keys using real frame boundaries.
   Cancel during analysis and verify no keys. Repeat with an absent label and require an explicit resolution.
4. **Rig handle, AC004.** Drag a constrained joint through a moving camera. Verify one undo, escape rollback and stale-tab refusal.
5. **Game atlas, AC087.** Publish a sprite sheet with stable attachment points, tint, trim and empty-frame metadata.
   Compare independent stage frames and cancel after texture generation without replacing a prior bundle.

## 10. Risks and open questions

1. **Pose drift.** Property-test loop, PlayOnce, SingleFrame, key splits and movie-clip continuity against native evaluation.
2. **Latency.** Compare p95 first thumbnail and scrub-to-ghost time with the native picker at identical zoom and library size.
3. **Pixel parity.** Compare CPU, GPU and browser tiles under nested opacity, luminance masks and expanded filter support.
4. **Player determinism.** Replay a seeded event trace with delayed replies. Compare actions and clip paths step for step.
5. **Publication loss.** Exercise each target with an unknown handler and a revoked asset. Require refusal or explicit accepted bake.
6. **Recovery.** Reopen a version-7 autosave with a missing owner and test a version-6 reader on the same bytes.

## Spine change requests

Specify a bounded player-event reply for `hook.event`, including target paths, ordered actions and cancellation at a player step.
If hooks are notification-only, keep frame-script replacement blocked until the shared contract can express this behavior.
