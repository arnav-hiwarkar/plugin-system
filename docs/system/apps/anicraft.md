# AniCraft

> **Revision 2, pass RV2, 13 December 2026.** Applies revision-2 §7: one offer in two tables (D95, D105), X39
> (`geometry@1` and `scene@1` withheld), X-103 (no editable points on `ui.overlay`), host obligations mapped to
> modules at the pin, a recount against the installed A1 join
> ([joins/anicraft.tsv](../plan/joins/anicraft.tsv), installed 5335e49), GAPS §6 inventory additions and
> ordered work packages. The workspace checkout `plugins-anicraft` is at HEAD `3466648aa806` (branch
> `plugin-system`), the same commit as this pin. Details: [RV2](../plan/work/RV2-app-plans.md).

Design against `plugins-anicraft` at `3466648aa806`. Nothing in this proposal is built yet.
The first pose proof changes one exposure of one symbol instance. See [exact source pins](../needs/checks/video-contract.md#source-pins).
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
The two tables below are the whole offer. Each row is offered at the level shown or it is not offered (D95).
The generated files are `offers/anicraft.desktop.json` and `offers/anicraft.web.json` (D105). The web file
includes only [qualified web routes](../engine.md#123-browser) within `memory.pool.web`; it omits native code,
`inference@1` and unqualified sinks.
Anchors locate the native behavior to mirror. S is presentation, M mapping, L cross-module and XL scheduling or fidelity.
L0 accepts asset data. Invocation still requires the relevant level and binding.

### 2.1 Kinds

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
| `hook.event` | selection or player event | E/lib.rs:878–922 and E/player.rs:251 | L2 | L · separate player authority |
| `hook.timer` | periodic local check | src/app.rs:1543,5286 | L2 | M · background budget |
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
| `asset.font` | text and field font list | crates/text/src/lib.rs:466,527 `Fonts`, `families` | L0 | M · family and style identity |

Not offered: `raster.transition` (exposures have no paired cut with media handles), `mesh.effect` and
`material.node` (armatures deform 2D content without a mesh or material stack), `cad.feature`, `asset.lut`,
`asset.mesh`, `asset.bank`, `table.function`, `audio.instrument`, `note.effect` and `cite.source` (no graded LUT
browser, 3D geometry, sampler, worksheet formulas, note sequencer or citation library). This matches the host
columns of kinds.md §6 and §2.13, with one addition: kinds.md lists no AniCraft host for `asset.font`. AniCraft
has text blocks and fields (D/eval.rs:1290) over a session font registry (`Fonts`), so this plan offers it at L0
(revision 2 follow-up for all app plans).

`ui.overlay` is passive here: stage guides and onion ghosts only, with no hits, capture or keys (X-103). Editable
joints, handles and pose drags belong to `tool.pointer` (§5).

### 2.2 Extension offers

Each row is offered at its level on every slot listed, or not at all (D95). `inference@1` is desktop only:
the web offer file omits it rather than offering it conditionally.

| Extension | Offered on | Level | Native source and limit |
|---|---|---|---|
| `anim@1` | every slot whose entry has parameters | L1 | native keyable fields on `Keyframe` (D/lib.rs:1298) and ease tables (D/easing.rs:151 `Easing`); `placement.track.keys` (262,144) |
| `layers@1` | `raster.effect`, `raster.generator`, `raster.blend` | L1 | another layer of the same timeline at the same frame under `media.read` (R/lib.rs:470 `filtered_runs`) |
| `temporal@1` | `raster.effect`, `raster.generator` | L1 | earlier stages of the same stack at other frames, bounded with onion and nested sampling; `temporal.samples` (32), `temporal.window` (±10 s) |
| `feedback@1` | `raster.effect`, `raster.generator` | L1 | state checkpointed by occurrence, loop policy, frame and seed (§4); `feedback.history` (8) |
| `preview@1` | `command` | L2 | the private snapshot of `execute_command` (E/lib.rs:819) |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | L2 | `Publisher::run_all` (E/publish.rs:428,509) with item checks |
| `inference@1` | `job`, `command` on the desktop target | L2 | session calls only; `asset.model` packs within `model.pack` (4 GiB). No plan node: no raster model route is qualified here |
| `show@1` | `element.widget` in Test Movie | L3 | `PlayerState` and `Event` (D/player.rs:179,291); audience events only, no frame hook |

Not offered, and why:

- `geometry@1`. Withheld in the SDK (`sdk.md:420`, X39). Vector processors still receive their own bound paths
  through the `vector.effect` and `vector.generator` contracts; extra paths, glyph outlines or other layers'
  shapes are not offered.
- `scene@1` and `aux-channels@1`. The stage camera is a 2D transform. There is no sampled Z, light, depth or ID
  plane (§4). `scene@1` is also withheld (`sdk.md:421`).
- `interact@1`. kinds.md lists no AniCraft host. Pose handles are `tool.pointer` gestures, never `ui.overlay`
  (X-103).
- `sound@1`, `clip@1`, `taps@1`, `telemetry@1`, `sidechain@1`, `spatial@1`. No audio window as a pixel-plan input
  and no clip editor or bus taps. A sound insert is one `audio.effect` per voice (§4).
- `gpu-compute@1`, `draw@1`, `view3d@1`, `outputs@1`, `nest@1`. Not hosted by kinds.md for AniCraft. A shader
  fragment from `asset.shader` and a compute dispatch have different admission requirements.
- `scripts@1`, `reactor@1`, `workspace@1`, `live@1`, `inline@1`, `async@1`, `prompts@1`, `entity@1`,
  `baseline@1`, `shared@1`, `chain@1`, `extent@1`, `raw@1`, `canvas-read@1`, `pick3d@1`, `mesh-maps@1` and the
  remaining audio extensions. Frame scripts are replaced by typed player replies (§4), not a script runtime (D94,
  O4).

Check [model dependencies](../compute.md#inference-service). L0 installation alone offers no recognition.
For AC066 require a speech-to-pose model or timed phoneme alignment and a checked mapping into this
symbol's labels. A transcript cannot supply those timings. Withhold generation if alignment is missing.
Keep manual mouth keys editable after model removal.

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
| `rig.bake` · Job, L2 (X62) | cmds_bone.rs:547 `edit_pose`, :492 `set_spring`; D/spring.rs:104 `sprung_pose` | sample every frame on one pinned revision, then write all keys and turn the springs off in one publication; refuse if the layer changed; waits for the Job host |
| `rig.restore` · Edit, L2 (X62) | bake record | restores the prior keys and springs in one undo step, as `animation.restore` (document-api.md:2451) |
| `rig.capture-drawing` · Edit, L2 (X62) | D/skin.rs:250 `skin::deform` | one frame's bent outline becomes a plain drawing; equals `skin::deform` at that frame exactly |
| `sound.place` | cmds_sound.rs:37 | library item |
| `sound.lip_sync` | cmds_audio_keys.rs:42 | approved voice and graphic |
| `sound.analyse` | cmds_audio_keys.rs:50 | bounded media samples |
| `actions.set` | cmds_actions.rs:21 | approved typed targets only |

Stage the complete transaction privately. `E/lib.rs:1123–1138` and `E/history.rs:26–43` exclude
provisional cut and recording state from Snapshot. Refuse a conflicting session or isolate those effects
until acceptance.
Validate all generated nodes, references, reply and grant before publication.
Reject the second operation of a multi-layer pose and verify no first edit, event, clipboard effect or history remains.

### Exposure edits

Expose the following versioned operations through [typed app bindings](../document-api.md#8-app-commands)
under `app.anicraft`. Resolve a target from scene, ordered instance path, timeline owner, layer, exposure,
element and definition generation on the captured revision. A repeated symbol is not a unique occurrence.
Definition edits require review of the affected references. For one-use changes inside a shared definition,
detach the necessary ancestor path with fresh definitions and remap the selected edges or refuse. Do not
detach just to set a graphic's playback mode on its parent.

| Operation | Inputs and result | Refusal or invariant |
|---|---|---|
| `library.copy` edit | Read-only source snapshot, definition roots, one destination, collision choices by id → reference map | Copy each reachable definition once. Reject cycles, unknown linkage or a changed destination |
| `layer.set_properties` edit | Layer ids, expected types and explicit guide, outline or color values → changed layers | Validate every guided link and lock before applying the subset of `E/cmds_layer.rs:53–57` |
| `library.symbol_frames` query | Definition and cursor → frame numbers, labels and thumbnail references | Reject a stale definition. Labels can repeat. Avoid first-match selection (`E/cmds_symbol_frames.rs:41–85`) |
| `element.set_loop` edit | Target, parent frame, mode, child frame and whole-key or split-at-frame policy → affected exposure ids | Range-check before `E/cmds_draw.rs:802–833`. Only the UI uses one-based numbers |
| `timeline.move_spans` edit | Owner, ordered exposure ids, expected spans and signed deltas → final spans | Check all collisions before the inclusive, overwriting helper at `E/cmds_timeline.rs:625–705`. Keep unrelated holds intact |
| `symbol.edit` action and return | Occurrence and parent frame → displayed child, cycle and return token | Follow the stored parent on exit. Refuse a stale stack. `E/editing.rs:610–631` can open non-graphics at zero. Do not promise a displayed frame without its clock |
| `bone.pose` edit | Rig occurrence, local frame, joint ids and angles → checked native pose | Resolve controller edges by id, solve limits together and reject a changed joint. Never key a spring's evaluated lag as its authored pose |
| `camera.set`, `layer.set_depth`, `layer.set_attached` edits | Scene camera and frame with transform, or scene layer with depth in pixels, explicit key flag and frame, or explicit attachment bool → affected key and layer ids | Show the actual holding key and any implicit frame-zero key. Refuse unintended flattening, locked, camera, folder or guide targets for depth and attachment |
| `actions.set` edit | Exact key start or button trigger, typed action list and stable target links → saved binding | A covering hold alone cannot fire (`E/cmds_actions.rs:56–78`). Require a distinct reviewed split for an interior frame |

For A5, `D/library.rs:411–424` duplicates a single item. Build the dependency graph on the
authorized snapshot first. Include bitmaps, sounds, controller targets and masks. Resolve each conflict
by keeping both with a fresh name and id, or explicitly replacing a compatible destination definition
after showing all its users. Preserve the destination id on replacement. Validate the complete namespace,
linkage, parent graph and remapped edges before one destination transaction. Check that two branches
still share one copied child, a copied slider moves only the copied arm and undo restores the previous
destination users. Never write back to the source.

For AC088 select graphic A in a plain [3,11) hold and set SingleFrame at frame 6 through a
private picker draft. Split the whole key into [3,6) and [6,11). Keep the prefix id, give the
tail a fresh id and preserve contiguous element identities. `E/cmds_timeline.rs:450–488` copies
elements. An untouched looping sibling B starting at zero with length four would restart at zero.
Rebase each untouched graphic's first frame to `old_mode.local_frame(6−3, old_first, length)`.
B must show 3,0,1,2,3 on the tail. Keep movie clip continuity. Keep labels, triggers and sound
starts only at their original boundaries. Reject changed streaming duration, unsupported groups,
springs or tweens unless the native split proves preservation. Compare the whole affected interval
after undo, redo, recovery, package removal and linear export. A failed second edit creates no tail.

For A6 use `E/cmds_camera.rs:20–43,230–295`. Evaluate the keyed camera and layer depth, then
compose camera view × rig space × artwork. An attached layer substitutes identity for the camera
view. Preserve the native mask stack and depth order. Cull a layer passed by the camera
(`D/camera.rs:133–136,275–293`, `D/eval.rs:993–1021`). Verify a foreground label stays fixed
through a later zoom and a detached copy follows the new view. Keep native tracks editable.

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
### Sampled easing

On explicit Apply after enable, bind the [pure function](../sdk.md#58-exprfunction-and-tablefunction)
and freeze the scalar arguments. Preserve the grid at `crates/plugins/src/runtime.rs:27–35,323–352`
without executing at discovery. Evaluate `t = i/256` for i = 0 through 256 as one budgeted batch.
Require finite f64 results within ±10, endpoints within 0.001 of 0 and 1. Pin those two exactly,
round once to f32 and adopt all 257 values together. Validate before `D/easing.rs:961–979` can
thin, clamp or repair. Existing native tables may have 2–1,025 samples. Interpolate adjacent values
at clamped progress (`D/easing.rs:999–1009`). Preserve overshoot.

`ease.set` names the owning exposure and classic property group, complete shape span or motion
property segment (`E/cmds_ease.rs:69–88,125–148`). Save the table natively. An optional author
record can keep control points, steps, constants, digest and source span. Mark it detached on a
conflicting native edit. Require explicit reapplication. A sampled table cannot recover exact handles
or a discontinuity. Use exposure boundaries for stepped changes. A live modifier requires its own
binding. No `ExpressionPlan` slot follows from this bake.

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
| E/cmds_file.rs:367–384,736–755 | PNG, SVG and sprite sheet, including trim, pivot and blank frames |
| E/cmds_file.rs:856,884,971,1006 | video with temporary sound, raster and SVG sequences |
| E/cmds_file.rs:1052,1074,1116 and R/html.rs:1056 | Lottie, HTML and GIF need independent feature checks |
| E/anim.rs:341–411 and E/cmds_sound.rs:606 | advance every temporal step before coalescing equal APNG or WebP frames. Check standalone sound too |
| E/publish.rs:176,428–463,751 | per-format steps and ZIP assembly must retain cancellation and dependencies |
| E/plugin_export.rs:95,125,155,268 and src/plugin_export_ui.rs:86 | replace one-result JSON exporter with bounded streams and staged desktop or browser sinks |

Extend scene and view keys with binding generation, package digest, entry, placement, evaluated parameters,
nested dependencies, camera, frame, draft, skin, actual crop, scale, output format and device identity.
Recheck grants on reuse and publication. Invalidate cached symbol thumbnails on child edits and package changes.

### Audio and playback

- `E/cmds_audio_keys.rs:248–298` resolves the heard interval, sample rate, looping and trimmed PCM.
  Use `D/sound.rs:456–458` at both boundaries on the same origin. Round nonnegative
  `frame × rate / stored_fps` once, half up. Convert an inclusive end to its successor once.
  Sharing the exact boundary table matters. At 66 fps and 11,025 Hz frame 11 starts at 1,838.
  Multiplying by a precomputed period gives 1,837 (`crates/audio/src/analysis.rs:88–95`).
  Scope analysis to heard PCM with `media.read`. At 48 kHz the centered analysis window at
  :264–267,368–395 can span 3,072 samples, more than a 24 fps frame. Pad outside approved
  ranges with silence. Pin loop order, symbol labels, trim and pose mapping before writing native
  graphic keys. Separate the native five-shape spectral estimate from timed speech alignment.
- Attach `audio.effect` per voice before summation in `crates/audio/src/mix.rs:159`.
  Convert to planar f32 with sample-offset events. Pre-grow state, compensate latency, preserve event tails and stream wraps.
  Cover `src/sound.rs:188–219,251–264`, `E/cmds_sound.rs:526` and movie audio at `E/cmds_file.rs:884`.
  Require D120 admission and retirement for live playback, including any qualified AudioWorklet.
  Use a fresh cancellable instance in a worker for offline processing.
  No session calls in the callback. Compare scrub and render after a seek to the middle of a loop.

### Test Movie

Replace the synchronous script invocation at `E/player.rs:51–55,122–142` with a suspendable
host step. A [StepEntered hook](../sdk.md#515-hooks) runs only on an explicit Test Movie demand.
Keep editor scrub, thumbnails, linear rendering and exported behavior separate.

1. Seed a fresh player. Settle initial entry without advancing. On a timed step advance active
   timelines, deliver enter-frame listeners, settle entered frames, then process input in order.
   Between-frame input does not increment the tick (`D/player.rs:419–458`). Collect sound starts
   before key-start handlers on eligible root and movie clip layers, top first (:909–969).
   A graphic or button has no independent frame-script clock.
2. At a bound handler pause only that player. Keep playheads, pending entries, random state,
   occurrence-local variables, diagnostics and sound starts in the candidate. Queue subsequent
   input in order within budget. Stamp the continuation with player generation, operation and
   dispatch serials, occurrence generation, exposure, key start, revision and exact authority.
   A jump can revisit the same frame within one operation. Never identify a reply by frame or tick.
3. Accept the current reply once. Validate every target, argument and remaining budget before
   applying in order. A jump queues the next entry. Share [player.reply and player.step](../limits.md)
   across all handlers and jumps (`crates/actions/src/lib.rs:24`, `D/player.rs:36–56,316`).
   Keep the native work and script bounds as well. Bind the loop count to this handler and occurrence.
   A canceled reply cannot increment it. Expire the generation on seek, restart, scope change or rebind.
4. Publish state, events, pixels and sound together only after settlement. Timeout, excess input,
   bad action, stale authority or jump exhaustion discards the candidate and pauses with the last
   committed state and a diagnostic. A late or duplicate delivery cannot affect a later operation.
   Test two instances at the same frame and two pointer events at the same tick. No document undo.

The first reply profile covers local transport and a loop counter. Existing native actions, authored
source and validated snippets remain distinct. Keep unsupported source inert. Before purging the
old extension path also prove scoped parity for its player-state query, target paths, adjacent frames,
scene changes, trace and property overrides (`crates/actions/src/lib.rs:184–240`). These need additional
typed player projections and reply variants. Until then the replacement gate stays closed.

### Delivery from one frozen revision

- Freeze scene order, root range, rates, camera, nested paths, pins and grants. For each requested
  frame resolve the same §4 pose and layers as the stage without onion, selection or guide overlays.
  Resolve prior feedback by D130 before evaluating the next frame. Route every writer above through
  that check. Invalidate all outstanding results on cancel or authority loss. Require a complete
  staged archive or fresh directory, validated references and one publication. A supplied exporter
  sink confers no additional file reads.
- **Sprite sheet.** Give each selected frame a stable index, original size, trim, pivot and exact
  duration, including blanks. A shared texture may represent several distinct times. At 60 fps the
  centisecond minimum at `E/cmds_file.rs:786–844,1039–1046` can turn 60 frames into 1.2 seconds.
  Keep the source rate and frame counts. Stage pixels and metadata together. A part atlas also
  needs hierarchy, mask, tint and attachment samples. Withhold it without that projection.
- **SVG sequence.** Use the native vector writer on evaluated lists at `E/cmds_file.rs:1006–1031`.
  Convert [a,b) to inclusive [a,b−1] once. Keep one-based filenames and a manifest mapping each to
  the scene, frame, time and duration. Verify order across the 16-frame batch edge. Inspect editable
  paths, winding, pivots and clipping. `R/svg.rs:172–193,221` can rasterize warps or omit overflow.
  Refuse those losses for AC100. A guest exporter needs a typed evaluated vector scene before it
  can replace this native writer.
- **Movie.** Feed `Streams` in presentation order with sound windows from the same boundary table.
  Drain delayed packets and check the last frame and sample before sealing. No launch of a companion
  encoder. On web require supported sinks (`src/platform.rs:672,1296–1312`), never infer desktop
  video support from an archive download.
- **Interactive.** Keep a named portable subset of local Play, Stop and frame jumps on frame or button
  triggers. Resolve labels to stable targets. Compare ordered input, paths, frames and terminal states
  in an independent target player before claiming parity. `R/html.rs:126–134,930–935` records skipped
  plugins. Report unreachable features before writing. Block a required active hook or unsupported
  source unless the user chooses a separate linear bake with explicit loss. Web files are output data
  only (D98). No installed module, launcher or evaluation of generated files.

## 5. UI integration

Use [UI](../ui.md). Install Craft UI on both targets, route raw input unconditionally at `src/app.rs:5183`,
distinguish injected clicks and preserve the unsaved-document decision and `src/gpu_stage.rs:197` frame guard.
Add a persistent Extensions panel to `src/dock.rs:19,41`, Window, layout parsing, reset and floating dispatch.
At L3 extend Properties, Library and Timeline. Qualify Frame Picker and then Library for user-selected body replacement after the two Info proofs
under `ui.replace` at `src/dock_ui.rs:865,947`. Keep array-preview guards, native menu, restore and consent outside the body.

- In `src/panels.rs:840,3458` generate object, filter and tool rows. Key only properties supported by the native span.
  Reuse easing and motion tracks. Offer sampled functions in Ease. No general expression evaluator is implied.
- Map screen points through stage pan, zoom, camera, editable parent and symbol inverse.
  Editable joints and handles are `tool.pointer` gestures with capture and keys. A passive `ui.overlay` draws
  independent guides and onion ghosts only (X-103). No processor interaction extension.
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

Follow [persistence](../persistence.md). `E/format.rs:293–313` builds shared paths, writes a typed document
and sanitizes after reading. Unknown fields risk loss through `D/lib.rs:2056` DocumentFile.
`crates/actions/src/lib.rs:488,641` stores plugin script ID and entry without an exact implementation pin.

1. Add envelope 7 for live placements and durable IDs. Check before typed projection and before `version_for` can return 6 early.
   Keep existing lowest-compatible versions for documents without new data. Readers through 6 reject version 7.
2. Put records on the owning element, exposure, filter, sound, player binding or publish profile.
   Preserve native tracks once, stable parameter IDs, typed links, bounded opaque bytes and fallback.
   Record package and entry IDs, kind version, saved-state version, package version and digest.
   Keep sampled eases and baked ordinary poses readable without executing code. Store the exact
   player entry and its typed trigger on the exposure. Discard pending replies and counters on close.
3. Include records in equality, history, symbol duplication, path-table rebuild, file save and `src/autosave.rs:30,140,184`.
   Copy fresh placement IDs and remap references. Reject unknown unsafe remaps and invalid values before repair can conceal them.
4. Opening never executes or enables anything. Missing entries keep their bytes and show a reason and verified fallback.
   Refuse silent output loss. Preserve old script references inertly. An explicit approved pure migration commits once or leaves the original.

## 7. Required changes

S <200, M 200–799, L 800–2,499, XL ≥2,500 handwritten lines per item with tests.
Keep the runtime, gate, views, plan execution, bounded storage and conformance in the kit.
The new adapter module supplies mappings and host callbacks. Use the [adapter estimates](../adapter.md) of 840
handwritten lines at L1, 1,920 through L2 and 2,180 through L3 with shared helpers, under `adapter.lines` (2,500).
A1 prices the unshared estimate at 2,175 through L2 and 2,515 through L3 from 28 seams (0 S, 19 M, 9 L)
([A1-coverage](../plan/work/A1-coverage.md)); L3 lands only with the shared helpers. Paper arithmetic, unmeasured.
The app owns exposure and player semantics.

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
    Remove startup discovery (`src/app.rs:1091`), configurable folder registry, ABI 1, `plugin_may_call`, install/run/reload commands and startup preview.
    Retire `crates/plugins/src/runtime.rs:16,78–104` and `registry.rs:53,134,167` together after all four replacements pass.
    Port command refusal, sampled ease, frame budgets and export tests. Old folders and binaries must cause zero execution.
    Preserve native document actions and explicit source text. No legacy executable migration.


### Where the revision 2 obligations land

One row per obligation. The port is the adapter seam of [adapter.md](../adapter.md) sections 2 to 5. Paths are at
`3466648aa806`; D, E and R as in §1, `src/` at the repository root. "Change" is the app item above.

| Obligation | Contract | App module or type | Port | Level | Change |
|---|---|---|---|---|---|
| Paged reads (D57) | `query.project::<T>()`, `query.page()`, `Page<T>` | D/lib.rs:580,588,1679 `Symbol`, `Layer`, `Timeline`; E/cmds_symbol_frames.rs:68 `frames` | `DocumentPort` | L2 | 3, 4 |
| List edits (D57) | `tx.set_many`, `tx.keys_shift`, `tx.move_rows` | E/cmds_timeline.rs:655 `move_across_layers` (overwrites; check every collision first); E/cmds_layer.rs:162 `set_properties` | `DocumentPort` | L2 | 3, 4 |
| One draft, one publication | private snapshot, one undo step | E/lib.rs:819 `execute_command`; E/history.rs:26,130 `Snapshot`, `History` | `DocumentPort` | L2 | 3 |
| Job units (D58) | `cx.checkpoint(&cursor)`, `cx.cursor::<T>()`, `JobEnd` | no general background runner at the pin: a new Job host; analysis at E/cmds_audio_keys.rs:740,768 `lip_sync` and analysis; E/plugin_export.rs:87 `Job` is retired | `DocumentPort`, `ShellHost` | L2 | 7, 11 |
| Placement data and blobs (D59) | `tx.set_placement_data`, `tx.placement_blob`, `cx.data::<T>()` | records on the owning exposure or element (D/lib.rs:1298 `Keyframe`); envelope 7 in E/format.rs:27 `version_for`; D/lib.rs:2056 `DocumentFile` | `PlacementHost`, writes through `DocumentPort` | L1 read, L2 write | 2 |
| Own data and own frames (D60) | `common::OwnData`, `common::OwnFrames` | the placement's own element at its evaluated occurrence (D/eval.rs:358 `evaluate_shown`); own sound frames from D/sound.rs:325 `FrameSound` | `PlacementHost`, `MediaHost<M>` | L1 gate, L2 session use | 2, 7 |
| Source stamps (D61) | `cx.data_state()`, `DataState` | E/render_service.rs:382 `frame_key` extended with binding generation, digest and occurrence | `PlacementHost` | L1 | 6 |
| Memory (D62) | `memory.declared`, `memory.pool` | E/render_service.rs:738 `RenderService` tile caches; the 4,096² pixel limit in R/lib.rs | `Medium` | L1 | 6 |
| Range reads and saved locations (D63, D64) | `FileRef::read(range)`, saved `Location`, `FolderRef::list(page)` | E/cmds_file.rs:223 `import`; Library packs at src/library.rs:458 | `ShellHost::pick`, kit broker | L2 | 10, 11 |
| The store (D65) | `cx.store(Scope::{User, Project})` | kit-owned store; src/autosave.rs:184 `write_now` is the model for a project-scope write that never runs code | session | L2 | 11 |
| Inference (D66) | `inference@1` session calls, `asset.model` | desktop Jobs only; the native five-shape estimate in E/cmds_audio_keys.rs stays native | session | L2 | 7 |
| Sampled ease (D70 is not offered) | `expr.function` batch of 257 samples | D/easing.rs:151 `Easing`; E/cmds_ease.rs:69 `ease_target`; crates/plugins/src/runtime.rs retired | `ParamBridge` | L1 | 5 |
| Pixels in and out (D77) | `RasterSource`, `cx.render(graph)` | D/eval.rs:358 `evaluate_shown` to a display list; R/lib.rs:470 `filtered_runs` | raster driver | L2 | 6 |
| Publication (D76) | `Publication`, `Receipt`, `const PUBLISH: Publish` | E/publish.rs:428,509 `Publisher`, `run_all`; E/anim.rs:342 `export`; E/cmds_file.rs:374 `render_png_noting` | every `Guarded` sink | L1 | 10 |
| Joined output (D72) | exporter input `Streams`, result `MuxPlan` | movie writer in E/cmds_file.rs with crates/audio/src/mix.rs | `OutputHost` | L2 | 10 |
| Bound pages and host preview (D78, D102) | `cx.open_page(page, Bind::Draft(..))`, `ui.preview(..)` | src/dialogs.rs and src/plugin_export_ui.rs pages; src/frame_picker.rs:74 `FramePicker` thumbnail budget | `ShellHost` | L2 | 8 |
| Render on request (D79) | `cx.pixels(target, RenderSpec { .. })` | E/render_service.rs:738 `RenderService` | `MediaHost<M>` | L2 | 6 |
| Tool additions (D81) | `PointerEvent::Hover`, `Hit { part }` | src/stage.rs:1919 `snap_draw`; E/cmds_bone.rs:547 `edit_pose` | `ShellHost` | L2 | 8 |
| Temporal and feedback (D82, D83) | `temporal@1` samples, `feedback@1` history | R/lib.rs:470 `filtered_runs`; E/render_service.rs:382 `frame_key` | `TemporalHost<M>` | L1 | 6 |
| Placement editor (D78, D102) | `Bind::Placement(id)`, `cx.bound()` | src/panels.rs:840 `properties` generated rows; src/plugins_ui.rs:156 `control` is retired | `ShellHost`, `ParamBridge` | L2 | 8 |
| Player replies (D19, D133) and `show@1` | typed replies, `ShowEvent` | E/player.rs:251 `step`; D/player.rs:179,291 `PlayerState`, `Event` | player bridge in `AppHost` | L3 | 9 |
| Fonts (D91) | `cx.fonts()`, `asset.font` | crates/text/src/lib.rs:466,527 `Fonts`, `families` | session service | L2, L0 for the asset | 11 |
| Withheld inputs (X39) | refuse `geometry@1` and `scene@1` at binding | R/lib.rs:470, the only place a filter run takes inputs | `ProcessorHost<M>` | L1 refusal | 6 |
| Offers (D95, D105) | `offers/anicraft.desktop.json`, `offers/anicraft.web.json` | new adapter module, not at the pin; crates/plugins/src/manifest.rs:17 is retired by change 13 | `AppHost::offer` | L0 | 1 |

Not offered here: `Coverage::Selection`, `IdMatte`, stroke targets other than the brush's own stroke, `pick3d@1`,
`cx.edit_in`, `Scope::Library`, `ExpressionPlan` and layouts other than `Layout::Rgba32f`.

## 8. Reference plugins

The [100 workflows](../../redesign/apps/anicraft.tsv) include historical tools and built-in reference features.
Classify the equivalent authoring result in AniCraft. No foreign runtime or binary compatibility is assumed.
R = `document.read`, E = `document.edit`, M = `media.read`, F = `files`, U = `ui.replace`.
Limit reads to selection unless the operation needs the library graph or a full timeline.
Session means control work. A dash means no document API. Each entry receives only its own grants.
A supplied export stream and sink need no additional file grant. Request M only for further media reads.

| ID and workflow | Kinds | Compute by part | Document | Grants | Earliest level or limit |
|---|---|---|---|---|---|
| AC001 Flanimate Power Tools | ui.panel, command, tool.pointer | session tools, kernel pose solve | motion | R E | L2 |
| AC002 Smart Magnet Rig | ui.panel, command | session joint graph edits | motion | R E | L2 |
| AC004 KineFlex | tool.pointer, command; passive ui.overlay for the chain guide | kernel IK, session drag through the tool (X-103) | motion | R E | L2 |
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
| AC062 Frame Jumper | command, ui.panel | session editor navigation | app commands | R | Partial · no Test Movie transport |
| AC065 Convert to Ns | command | host pose sampling, session cadence | timeline | R E | L2 |
| AC066 SmartMouth | job, command | offline inference, mapped pose keys | audio, motion | R M E | Partial · no qualified alignment |
| AC073 Sync Symbols to Timeline | command | session loop offsets | timeline | R E | L2 |
| AC075 EaseCaddy | ui.panel, command, optional expr.function | sampled curves, session reuse | motion | R E | L2 |
| AC076 MotionSketch | tool.pointer, command | kernel fit, session path | vector, motion | R E | L2 |
| AC080 FrameSync | ui.lane, command | host audio, session label mapping | audio, timeline | R M E | L2 |
| AC087 Unim / Canim | io.exporter | kernel sheet, proposed part metadata | motion, image | R | Partial · reconstruction |
| AC088 Keyframe Caddy Pro | ui.panel, command | host thumbnails, session exposure edit | timeline | R E | L2 standalone, L3 with U for replacement |
| AC089 Snap.svg Animator | io.exporter | session paths, transforms and assets | vector, timeline | R | Partial · evaluated scene |
| AC091 Swiffy-style HTML banner | io.exporter, doc.checker | session action validation and HTML | timeline | R | Partial · unsupported scripts |
| AC092 DragonBones DesignPanel | ui.panel, io.exporter | kernel sheet, proposed skeleton | motion, vector | R | Partial · weights and hierarchy |
| AC093 Ruffle | io.preview | foreign movie execution unavailable | — | F | Blocked · no SWF player |
| AC096 Actions wizard | ui.panel, command | session typed action creation | app commands | R E | L2 |
| AC098 HTML5 Canvas publish | io.exporter, asset.preset | session portable scene and action bundle | timeline, vector | R | Partial · typed subset |
| AC099 Generate Sprite Sheet | io.exporter | host raster, kernel packing, session pivots | timeline | R | L2 |
| AC100 SVG Sequence | io.exporter | native writer, proposed vector stream | vector, timeline | R | Partial · editable paths |


### All 100 cases

Use the [individual checks](../needs/checks/anicraft-workflows.md) for the required output and failure case.
The earlier estimate over the [AC inventory](../../redesign/apps/anicraft.tsv) read L1 1, L2 88, L3 1, Partial 9,
Blocked 1: 90 of 100 attachable. A target level did not establish coverage, and no row had a null outcome. That
estimate is withdrawn.

The count after revision 2 uses A1's installed join [joins/anicraft.tsv](../plan/joins/anicraft.tsv) over
the corrected product set of [illustration.md](../products/illustration.md): AC001, AC045–AC095 and AC101–AC152.
It folds the Flanimate modules AC002–AC043 into AC001 and leaves out the assets AC044 and AC062, AC087, the
adjacent player AC093, the built-ins AC096–AC100 and, by [exclusions](../products/exclusions.tsv), AC113. Every
unblocked row has a `null:` outcome. No independent meaning review of it has landed (X45), so the counts
are provisional.

| Result after revision 2 | Count | Join rows | Rule |
|---|---:|---|---|
| Buildable | 35 | AC045–048, 051, 052, 057, 060, 061, 064, 066, 067, 070, 072, 073, 075–078, 081, 084, 085, 088, 103, 104, 116, 120, 130, 133, 135, 138, 142, 143, 147, 152 | `paper` |
| Buildable with a stated loss | 63 | 48 rows with a `missing:` operation; 15 conditional rows (AC001, 079, 082, 086, 089, 090, 091, 101, 106, 114, 119, 125, 140, 149, 151) | `partial` |
| Blocked | 2 | AC115 (user script execution, D94, O4), AC118 (network review, D67) | `blocked` |

Buildable falls from 90 to 35, 55 rows or 61.1% of the earlier claim. The most frequent missing operations are
`exposure.selection`, `movie.decode` and `symbol.wrap` (3 rows each), then `symbol.expand`, `instance.relink` and
`exposure.bake` (2 each). Each is an `app.anicraft` operation that §3 does not yet define; adding one to §3 and to
the generated binding moves its rows. AC066 is `paper` in the join, but the product check could not confirm its
alignment route (GAPS §6) and §2.2 withholds generation without qualified alignment. Treat AC066 as a stated loss
until a meaning review settles it.

AC044 is usable as an L0 data template. AC091 exports a supported banner locally but cannot translate arbitrary
legacy scripts. AC093 requires a legacy SWF runtime and stays outside the set.

### Checked product rows after revision 2

The [ten studies](../needs/material-texture-ani.md) and their [check](../needs/checks/material-texture-ani.md) are
the checked product rows. A row moves only where a named contract in a shared chapter backs it. Design verdicts;
nothing is built.

| | Rows | Buildable | Buildable with a stated loss | Blocked |
|---|---:|---:|---:|---:|
| Earlier plan | 10 | 5 | 5 | 0 |
| RV2 against the A1 join | 10 | 4 | 6 | 0 |

| Study | Before | After | Decision and contract | Closing proof or remaining loss |
|---|---|---|---|---|
| A1 Rig | Buildable | Buildable | §3 remap and `bone.pose` (`app.anicraft`, document-api §8) | Use a private constrained drag. Bake native keys and check the copied arm without its controller package. AC001 is conditional in the join with no missing operation |
| A2 Tween Manager | Loss | Loss | D133 sampled tables | Original editable handles and exact discontinuities need a retained source curve and conflict detection |
| A3 Shortcuts | Buildable | Loss | Layer flags, holds and occurrence navigation | Tween 2 Keys (AC050) needs `exposure.bake`, which no shared chapter or §3 defines. AC046–047 and AC051–052 stay `paper` |
| A4 Automatic lip sync | Loss | Loss | D123 offline Job | Five native shape estimates cannot prove the twelve-viseme task. Needs qualified alignment, label mapping and review of repeated cues |
| A5 Library | Buildable | Buildable | `library.copy` with both conflict choices | Reopen the destination with the original closed and verify the shared child and media. AC057 is `paper`; replace-by-import (AC068) is a separate row with `missing:library.replace` |
| A6 Camera | Buildable | Buildable | §3 `camera.set`, `layer.set_depth`, `layer.set_attached` | A fixed overlay survives later camera changes. No join row, so no null outcome yet. Runtime scripting belongs to A9 |
| A7 Sprite sheet | Buildable | Buildable | D76 publication of one staged group | Check trim, pivot, duration, deduplication and empty frames. AC103 and AC104 are `paper`; AC112 needs `sheet.layout` |
| A8 Game atlas | Loss | Loss | — | Part identities, timed transforms, swaps and a separately installed compatible importer |
| A9 HTML5 Canvas | Loss | Loss | D19, D133 typed replies | Portable action subset only. No arbitrary authored JavaScript or automatic translation of step handlers |
| A10 Video | Loss | Loss | D72 `Streams`, `MuxPlan` | Local encode and drain. The guest cannot launch or queue a companion encoder |

Add separate inventory cases for library conflicts, camera attachment, atlas reconstruction and joined video
delivery. Keep automatic alignment distinct from AC066.

### Recommended inventory additions

The inventories under `docs/redesign/` are not edited here. These rows come from
[needs/GAPS.md](../needs/GAPS.md) section 6.

| Add or change | Rows | Why |
|---|---|---|
| Add | Automatic dialogue mapping | A4 needs its own case apart from AC066 |
| Add | Library conflicts at authoring time | A5's keep-both and replace choices have no inventory row |
| Add | Camera attachment and parallax | A6 has no inventory row and no join row |
| Add | Atlas reconstruction in a game engine | A8 needs part identities and timed transforms tested on their own |
| Add | Video handoff | A10 joined picture and sound |
| Add | JavaScript event parity | A9 portable action subset against an input trace |
| Flag | AC066 and AC091 as history | The check could not confirm AC066's status |

## 9. First work packages

Section 9 was "First five plugins to prove". The five plugins remain as the proofs of packages 3 to 7. AniCraft
starts after the EffectCraft → FilmCraft writer proof (E8, F5) and the text pair, in the image-and-motion batch of
[M1](../plan/work/M1-adoption.md) with one reviewer. It reuses, unchanged, what EffectCraft packages 1 to 4
qualify: the offer generator and Plugins window, `ParamBridge`, `Medium` and `ProcessorHost` for `raster.effect`,
`Guarded` sinks with `Publication`, the placement record codec and blob page store in craft-libs, and the bound
page frames. It does not reuse EffectCraft's motion projection: exposures, occurrences and player replies are
AniCraft's own (§3). Neither the lock nor the clean kit pin (`crates/ext-core`, `crates/ext-store` only) carries
the API 4 kit yet. A file install lands off and no test path may enable it without the consent route (X46). Each
package closes only on its proof.

1. **Version 7 and the offer (L0).** Envelope 7, durable scene, exposure and placement ids, and
   `offers/anicraft.{desktop,web}.json` from §2: change items 1 and 2, craft-libs item 1. *Proof:* unknown
   placement bytes survive save, autosave, recovery and a shared-path rewrite; a version-6 reader refuses the file.
   Install a palette and a font package off, enable each by a trusted action, restart offline. No code runs at
   discovery. *Null:* a do-nothing package leaves the swatch and font lists unchanged.
2. **Snapshot transaction and command policy (L2).** Classify the 435 scanned ids, wrap `execute_command` in one
   private draft and one undo step: change item 3. *Proof:* a two-layer pose whose second edit fails leaves no
   first edit, event, clipboard effect or history entry. A saved macro rechecks each step; management through a
   macro is refused.
3. **Ease shelf, AC075 (L1).** Sampled `expr.function` into the native table: change item 5. *Proof:* install,
   apply to a tween, remove the package, reopen and compare all 257 samples of every inbetween. A malformed table
   is refused before it enters history. *Null:* an identity function leaves the inbetweens linear.
4. **Pose picker, AC088 (L2).** `element.set_loop` and the hold split of §3: change items 4 and 8. *Proof:* pick
   the second of two equal placements on a held parent frame using only the keyboard; the AC088 frame-coded case of
   §3 holds through undo, redo and reopen; a split inside unsupported motion is refused.
5. **Rig handle, AC004 (L2).** `tool.pointer` with `PointerEvent::Hover` and `bone.pose`: change items 4 and 8.
   *Proof:* drag a constrained joint through a moving camera; one undo, escape rollback and stale-tab refusal. The
   passive overlay receives no pointer event (X-103).
6. **Filters on every route (L1).** The reused raster driver on the §4 route table: change item 6. Plugin: a glow
   on a nested symbol. *Proof:* tile and full render agree under a moving mask; a sibling instance of the same
   symbol is unchanged; revoke after preview and before export and expect no publication. A plan asking for
   `geometry@1` or `scene@1` is refused at binding.
7. **Sprite sheet, AC099 (L1 publication).** `io.exporter` with `Publication`: change item 10. *Proof:* trim,
   pivots, durations and empty-frame metadata in one staged group; cancel after texture generation and keep the
   prior bundle. Reserve the atlas case (GAPS §6) for a later package with part identities.
8. **Dialogue poses, AC066 (L2 Job).** The new Job host with `cx.checkpoint` and `common::OwnFrames` over the
   placement's own sound: change item 7. *Proof:* map a trimmed looping sound to labelled mouth keys on the exact
   boundary table of §4; cancel during analysis and expect no keys; an absent label needs an explicit resolution.
   Generation stays withheld until a qualified alignment model passes (§2.2).
9. **Player replies (L3).** Typed replies under D19 and D133 in place of frame scripts: change item 9. *Proof:* two
   instances at the same frame and two pointer events at the same tick replay identically; a late reply cannot
   change a later operation.
10. **Retire the old system.** Change item 13 after packages 1 to 9 and the Test Movie gate. *Proof:* old folders,
    binaries and ABI 1 modules cause zero execution; native actions and source text still load.

## 10. Risks and open questions

1. **Pose drift.** Property-test loop, PlayOnce, SingleFrame, key splits and movie-clip continuity against native evaluation.
2. **Latency.** Compare p95 first thumbnail and scrub-to-ghost time with the native picker at identical zoom and library size.
3. **Pixel parity.** Compare CPU, GPU and browser tiles under nested opacity, luminance masks and expanded filter support.
4. **Player determinism.** Replay a seeded event trace with delayed replies. Compare actions and clip paths step for step.
5. **Publication loss.** Exercise each target with an unknown handler and a revoked asset. Require refusal or explicit accepted bake.
6. **Recovery.** Reopen a version-7 autosave with a missing owner and test a version-6 reader on the same bytes.
7. **Coverage claims.** The 100-case count fell from 90 to 35 buildable when the A1 join replaced the level
   estimate (§8). Rows move up only when their `app.anicraft` operation is defined in §3 and the generated binding,
   and an independent meaning review of the join agrees (X45).

The remaining player replacement work is listed under [Test Movie](#test-movie). D19 and D133
supply ordered replies. Missing behaviors still block retirement.
