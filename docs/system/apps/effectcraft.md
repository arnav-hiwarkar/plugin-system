# EffectCraft

> **12 December 2026.** Apply [the latest decisions](../decisions.md) including D127–130
> for motion, builders and feedback, and D131 for two-port timing. Use the [motion review](../needs/checks/motion-contract.md)
> for operation coverage and [the paired checks](../needs/checks/video-contract.md) for exact source
> pins, glow arithmetic and the transition fixture.
>
> **Revision 2 pass RV2, 13 December 2026.** Applies X39 (`scene@1` and `geometry@1` withheld at `sdk.md:420–421`,
> so both leave the offer), the F1 join with null outcomes ([joins/effectcraft.tsv](../plan/joins/effectcraft.tsv)),
> X7 (adapter about 2,260 lines), X-071 for EC059, the placement-editor seam and the plan's first-proof order
> ([plan/README.md](../plan/README.md)). Details and the recount: [RV2](../plan/work/RV2-app-plans.md).

Design against `plugins-effectcraft` at `c365cc90aa69`. Nothing in this proposal is built yet.
EffectCraft is the first app to adopt the system. Start with one floating-point glow that cannot disappear between
the viewer and output. The same package must then survive [FilmCraft](filmcraft.md) without an author change.

## 1. Snapshot

Paths use the following roots under `crates/`. A bare manifest or lockfile is at the repository root.

| Prefix | Directory | Role |
|---|---|---|
| P | project/src | project graph and property trees |
| E | engine/src | session, edits, commands, queues |
| R | render/src | evaluation and compositing |
| F | effects/src | effect specifications and implementations |
| G | gpu/src | accelerated composition and effect chains |
| U | ui-egui/src | desktop and browser editor |
| X | export/src | frames, mix and encoding |
| K | keyframe/src | keys, eases and typed values |

EffectCraft is a layer compositor with nested compositions, expressions, animated masks and a render queue.
`apps/effectcraft/src/main.rs:382,576–600` creates the desktop host and starts discovery and recovery.
`crates/host/src/lib.rs:102,136` constructs interactive and headless sessions.
`apps/effectcraft-cli/src/main.rs:527,874` covers rendering and MCP.
`apps/effectcraft-web/src/app.rs:241,275` starts WebRunner. Browser frames and long jobs use separate workers in
`apps/effectcraft-web/src/frames.rs:91` and `apps/effectcraft-web/src/worker.rs:59`.

- Craft UI and ecproj-format use `842aedc3b7fd`. The lock also has craft-time and craft-timeline at
  `33be35625e25` (`Cargo.lock:1463–65,1872–83,1897–99`). Check [each dependency](../needs/checks/video-contract.md#source-pins)
  independently. The compositor's own `crates/time/src/lib.rs:17` uses 254,016,000,000 ticks/s.
- egui 0.37.0 uses `b9770908e0f3` (`Cargo.toml:263`, `Cargo.lock:3161`). wgpu is 30.0.1 (`Cargo.toml:127`,
  `Cargo.lock:9117`).
- 706 distinct literal command IDs by the [source census](../research/app-seams.md#counting-commands).
  `E/cmd.rs:105,175–179` collects static specifications once. Live totals depend on generated and conditional
  entries.
- `P/lib.rs:60–74`, `P/item.rs:27–30` and `P/props.rs:60,171,258` give Project, item and layer IDs, `Property`,
  `GroupKind` and `PropGroup`. Compositions own ordered layers whose property groups carry effect strings. Nested
  source items form references across the tree.
- `K/lib.rs:24,44,67` defines `Interp`, `Ease` and `Keyframe`. A key has two interpolation sides, an ease list per
  side, spatial tangents, roving and a label. It has no stable identity today. `P/settings.rs:275` defines `Marker`
  with a duration and a `protected` flag, also without an identity.
- `.ecproj` is typed JSON with a flattened view. The pin defines schema 2 in `crates/ecproj-format/src/lib.rs:66`.
  `P/item.rs:372–400` checks schema on save and rereads in debug builds.
- `E/session/edit.rs:12,52–77,164` edits a project draft, synchronizes dependent state and records native undo.
  `E/history.rs:27` supports merging. Editor selection lives separately (`E/doc_state.rs:63`).
- `E/session/render.rs:10` enters `R/pipeline.rs:624–695`. The compositor selects acceleration, walks layers,
  runs masked sources through effects and blends styled content. Audio mixes separately (`R/audio.rs:50,293`).
- `P/render_queue.rs:1213,1446,1560` defines `OutputModule`, `RenderStatus` and `RenderQueueItem`.
  `E/render_queue.rs:110,698,854` holds the `Exporter` trait, `start_render` and `poll_render`.
- `E/background/jobs.rs:25,120,326` gives `TaskCtl`, `spawn_task` and `collapse_undo` for background work.
  `E/analysis/models.rs:51` and `crates/segment/src/lib.rs:44,108` hold the app's own tracking and matte models.

### What the archive changes about this design

The [audit](../research/effectcraft-audit.md) compares `archive/pre-redesign-20261212` at `fd39adc29334` with its
own base. Its 4,357 adapter Rust lines and 494 policy rows omit 1,538 lines of document projection elsewhere.
The broader diff outside the adapter and examples covered 498 files, including unrelated work.
Count adapter, domain changes, testing and removals separately.
The 17 packages supplied 22 effects and ten panels. They give test cases, never executable compatibility
requirements.

| Archived seam | Keep the behavior | Change the owner |
|---|---|---|
| `crates/plugin/src/effects.rs:349–371` | grid, comp and layer time, shutter, pixel aspect | kit prepares validated buffers from one host snapshot |
| `crates/plugin/src/effects.rs:578–622,984–1004` | deferred reads | renderer resolves declared reads before compute, with broker handles for files |
| `crates/plugin/src/panels.rs:153–193,900–939` | gestures and retained widgets | kit session schedules asynchronously, engine publishes drafts once |
| `crates/plugin/src/gate.rs:154–232` | inspect parameter-dependent authority | kit gate consumes typed operation metadata, no wildcard command table |
| `crates/plugin/src/stamp.rs:4–44` | resource invalidation | immutable content identities survive equal size and mtime |
| `crates/plugin/src/manage.rs:239–246` | detect obsolete state | user accepts a loss report before any migration |
| `plugins/ember/src/lib.rs:103–141` | seekable simulation | host checkpoints in the store replace package-specific replay machinery (D83) |

## 2. Kinds hosted and slots

Use the [spine](../00-spine.md#appendix-a-kind-names-version-1), [kinds](../kinds.md) and [adapter](../adapter.md).
The two tables below are the whole offer. Each row is offered at the level shown or it is not offered (D95).
The generated files are `offers/effectcraft.desktop.json` and `offers/effectcraft.web.json` (D105). The web file
includes only [qualified web routes](../engine.md#123-browser) within `memory.pool.web`. Omit native,
live guest DSP and queue slots lacking a qualified encoder or destination. Anchors identify native behavior to mirror or the branch to extend.
The grade measures integration difficulty. S is a projection, M a mapping, L crosses subsystems and XL changes
scheduling or fidelity. An asset can install at L0. A dependent processor still needs L1, a macro needs its
exposed commands, and a panel body extension needs L3.

### 2.1 Kinds

| Kind | User slot | Anchor | Level | Grade and reason |
|---|---|---|---|---|
| `raster.effect` | layer or adjustment, Effects & Presets | F/lib.rs:679,741,950 | L1 | XL · reorder, halo, temporal and GPU routes |
| `raster.generator` | New Layer, procedural source | R/pipeline.rs:980 | L1 | L · dimensions and transparent extent |
| `raster.transition` | overlapping layers, incoming layer with outgoing source | R/fx_host.rs:170 | L1 | L · two clocks and explicit pairing |
| `raster.blend` | layer mode | R/layers.rs:708–736 | L1 | XL · destination reads and matte ordering |
| `color.transform` | working-space effect | R/color.rs:47–108 | L1 | L · precision and display separation |
| `vector.effect` | Contents, path operator | R/shapes.rs:182,272 | L1 | L · animated copies |
| `vector.generator` | Contents, new path | R/shapes.rs:190 | L1 | M · typed segments |
| `motion.modifier` | text animator or shape copies | R/text.rs:142,176 and R/shapes.rs:210 | L1 | L · selection units and ordering |
| `expr.function` | expression editor function list | crates/expr/src/lib.rs:84,127 | L1 | L · bounded nested evaluation |
| `audio.effect` | layer Audio stack | F/audio_fx.rs:192 and R/audio.rs:293 | L1 | XL · preroll, interpolation and tails |
| `text.checker` | text-layer review | E/cmd/layer.rs:225 | L2 | M · styled ranges |
| `text.completion` | text editing caret | E/cmd/layer.rs:225 | L2 | M · reject old caret |
| `doc.checker` | project or queue preflight | E/render_queue.rs:716 | L2 | M · reachable compositions |
| `geometry.snap` | composition viewer guides | U/panels/viewer/tools.rs:81 | L2 | M · projected distances |
| `asset.source` | Project import browser, local folders and bundled content | E/footage/media_browser.rs:40,150 | L2 | M · paged local items |
| `data.connector` | template row source | E/cmd/essential.rs:828 | L2 | L · type-check substitutions |
| `io.importer` | Import as Footage or Composition | E/cmd/file.rs:665,711 | L2 | L · staged graph, media and stream identity |
| `io.exporter` | Render Queue output module | X/lib.rs:317 and E/render_queue.rs:110 | L2 | L · staged output sets, joined picture and sound |
| `io.codec` | source decoder or encoder | R/pipeline.rs:1373 and X/encode.rs:104 | L2 | XL · seek and streaming |
| `io.preview` | Project item thumbnail | E/session/render.rs:110 | L2 | M · bounded preview |
| `command` | menu, palette, context, shortcut, user toolbar button | U/menus/bar.rs:33 and U/panels/dialogs.rs:846 | L2 | M · contextual targets |
| `ui.panel` | Window, floated or docked | U/dock.rs:17,61 and U/dock_ui.rs:341 | L2 | L · saved layout and focus |
| `ui.inspector` | entry inspector, Properties extension at L3 | U/panels/properties.rs:60 | L2 | M · projection identity |
| `ui.param` | custom effect row | U/panels/effect_controls/rows.rs:114 | L2 | M · native key buttons |
| `ui.page` | `settings`, `export` (output module), `import`, `welcome`, `dialog` and `workspace` | U/panels/settings.rs:1119, U/panels/render_queue.rs:996 and U/panels/dialogs.rs:846 | L2 | L · bound drafts, host preview, full-window frame |
| `ui.status` | timeline footer | U/panels/timeline.rs:5237 | L2 | S · local status |
| `ui.overlay` | passive composition guides | U/panels/viewer_overlays.rs:190 | L2 | L · camera and clipping |
| `ui.decorations` | layer and key badges | U/panels/timeline.rs:2286 | L2 | S · batch marks for visible rows |
| `ui.lane` | timing row beneath layer | U/panels/timeline.rs:2099,2286 | L2 | L · virtualized time and keys |
| `tool.pointer` | tool strip and options | U/header.rs:62,228 | L2 | L · capture and gesture |
| `job` | tracker, solve, batch progress | E/background/jobs.rs:120 and E/analysis/job.rs:29 | L2 | L · units, checkpoints and revalidation |
| `hook.event` | selection, save and queue notifications | E/session/edit.rs:64 and E/render_queue.rs:122 | L2 | M · deliver after commit |
| `hook.timer` | periodic project checks | crates/script/src/tasks.rs:30–34 | L2 | M · background scope |
| `hook.check` | save, close or output review | E/cmd/file.rs:113 and E/render_queue.rs:716 | L2 | M · bounded decision |
| `element.object` | editable generated layer or rig | P/props.rs:258 | L3 | XL · owned content and bake |
| `element.field` | data-bound source text | E/cmd/layer.rs:225 | L3 | L · reversible text fallback |
| `element.chart` | data graphic layer | R/shapes.rs:259 | L3 | L · static drawing fallback |
| `asset.preset` | effect and animation presets | F/lib.rs:950 | L0 | M · key alignment |
| `asset.lut` | color effect lookup | R/color.rs:47 | L0 | M · declared domain |
| `asset.palette` | fill and stroke swatches | R/shapes.rs:131 | L0 | S · color values |
| `asset.gradient` | gradient fill | R/shapes.rs:569 | L0 | M · stops and alpha |
| `asset.pattern` | repeating fill source | R/pipeline.rs:980 | L0 | M · bounded tiles |
| `asset.template` | composition templates and animation fragments | E/cmd/essential.rs:828 and E/cmd/anim_presets.rs:202 | L0 | L · nested references |
| `asset.theme` | Appearance | U/theme.rs:49 | L0 | S · semantic colors |
| `asset.workspace` | Window workspace | U/dock.rs:61 | L0 | M · missing panels |
| `asset.keymap` | keyboard presets | U/menus/shortcuts.rs:185 | L0 | M · conflicts |
| `asset.shader` | effect, source or transition browser | G/effects.rs:13 | L0 | L · execution waits for qualified L1 |
| `asset.dictionary` | text review vocabulary | E/cmd/layer.rs:225 | L0 | S · scoped words |
| `asset.snippet` | expression insertion | E/cmd/prop.rs:1605 | L0 | S · insert as text |
| `asset.macro` | Actions menu | E/cmd.rs:175 | L0 | M · check every invocation |
| `asset.model` | inference weights for `inference@1`, shown in the Plugins window | E/analysis/models.rs:51 | L0 | L · model packs and budget |
| `asset.mesh` | 3D model item, static or a timed sequence | crates/model/src/lib.rs:534 and E/cmd/model3d.rs:426 | L0 | L · topology digest per frame |
| `asset.font` | font menu of text layers | E/fonts.rs:3,76 | L0 | M · family and style identity |
| `asset.locale` | language resources | U/panels/settings.rs:1119 | L0 | S · namespace strings |

Not offered: `mesh.effect`, `material.node` and `cad.feature` (no editable mesh stack, material graph or solid
model; a mesh drawn by a generator needs none of them), `paint.brush` and `asset.brush` (no shared dab surface on
timed paint strokes), `table.function`, `cite.source` and `element.widget` (no spreadsheet, bibliography or
interactive delivery surface), `audio.instrument`, `note.effect` and `asset.bank` (layer audio supplies samples,
never a note stream). This matches the host columns of kinds.md.

`ui.page` slots follow [ui.md](../ui.md) section 6. Designers such as a flare, look or particle designer are a
`ui.page` in `workspace` bound to a placement, never a docked `ui.panel` (X-062). The `import` page and the
`workspace` frame need the shared Craft UI frames in §7 before the L2 offer is generated.

### 2.2 Extension offers

| Extension | Offered on | Level | Native source and limit |
|---|---|---|---|
| `anim@1` | every slot whose entry has parameters | L1 | native `Property` tracks (P/props.rs:60); `placement.track.keys` (262,144), `placement.keys` (1,048,576) |
| `temporal@1` | `raster.effect`, `raster.generator`, `raster.transition` | L1 | R/fx_host.rs:112, R/pipeline.rs:1694; `temporal.samples` (32), `temporal.window` (±10 s), `temporal.anchors` (4), `temporal.atlas` (32) |
| `feedback@1` | `raster.effect`, `raster.generator` | L1 | replace R/cache.rs:778 input hint with complete history stamps; `feedback.history` (8) |
| `layers@1` | raster kinds | L1 | R/fx_host.rs:70,170 |
| `aux-channels@1` | raster kinds | L1 | R/fx_host.rs:122, crates/raster/src/channels3d.rs:33; planes depth, motion, normals, position, object id, `IdMatte` |
| `outputs@1` | raster kinds | L1 | R/layers.rs:607; `outputs.count` (16) |
| `gpu-compute@1` | raster effects, generators and transitions | L1 | G/context.rs:114, G/effects.rs:109; `device.readback` (64 KiB), `device.array` (64 MiB) |
| `draw@1` | `raster.effect`, `raster.generator` at L1. At L2 also `ui.page` and `ui.panel` paired with `view3d@1` for their own graph | L1, L2 | G/effects.rs:165–212; `device.instances` (1,048,576), `device.triangles` (4,194,304) |
| `inference@1` | `raster.effect`, `raster.generator`, `raster.transition`, `job`, `text.checker`, `text.completion`, `doc.checker` | L1 for plan nodes, L2 for session calls | kit `craft-nn-1` runtime; `model.pack` (4 GiB) |
| `nest@1` | raster kinds | L1 | revisioned subset of F/lib.rs:741 built-ins; `nest.depth` (4) |
| `sound@1` | pixel Processors | L1 | R/fx_host.rs:100 |
| `telemetry@1` | raster kinds and `audio.effect` | L1 | drop-oldest records to the entry's own views |
| `interact@1` | Processor kinds in the composition viewer | L2 | U/panels/effect_controls/viewer.rs:326 |
| `preview@1` | `command` | L2 | E/session/edit.rs:52 private draft |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | L2 | E/cmd/batch.rs:132, E/cmd/watch_folder.rs:57 |
| `chain@1` | `io.exporter` | L2 | X/lib.rs:317 staged output |
| `taps@1` | `ui.panel`, `ui.page`, `ui.status`, `ui.lane` | L2 | U/frames.rs:2097, U/audio.rs:454 |
| `view3d@1` | `ui.page` in `workspace` and `dialog`, `ui.panel`, `tool.pointer`, `geometry.snap`; on `ui.overlay` projection only, with no handles or picks (X-103) | L2 | R/three_d/camera.rs, U/panels/viewer/tools.rs:32 |

Not offered, and why:

- `scene@1` and `geometry@1`. Both are withheld in the SDK (`sdk.md:420–421`, X39): there is no typed per-sample
  camera, light, path, mesh or glyph binding for a processor. They are not offered at any level until the
  [missing bindings](../needs/checks/effectcraft-workflows.md#bindings-that-still-need-evidence) exist. The native
  sources a later offer would use are R/fx_host.rs:35–58, R/three_d/camera.rs, R/three_d/light.rs (scene) and
  R/fx_host.rs:89,187, R/frames.rs:242, crates/model/src/lib.rs:534 (geometry). An app-side renderer hook alone
  cannot satisfy an offer. Session reads of the `scene` and `vector` families stay available and cannot substitute
  for a plan input. F1 counts the cost: `sampled-camera`, `sampled-light`, `sampled-mask`, `sampled-glyphs`,
  `sampled-outlines` and `live-contour` in 14 join rows (AE001, AE002, AE016–AE024, AE026–AE028), 12 of them
  for camera or light.

- `extent@1`. EffectCraft has no export-only effect slot. An enlargement is a pre-render that a Job writes and the
  project adopts (§3.2, D77).
- `rays@1` is reserved (D83). Shadows and occlusion use shadow maps and screen-space passes under `draw@1`.
- `raw@1`, `canvas-read@1`, `pick3d@1`, `mesh-maps@1`, `entity@1`, `baseline@1`, `shared@1`, `show@1`: no
  develop pipeline, canvas brush, painted mesh, block model, inline text flow or show mode.
- The audio extensions other than `telemetry@1` (`sidechain@1`, `multi-out@1`, `note-expression@1`, `spatial@1`,
  `clip@1`, `control-out@1`, `modulation@1`, `streaming@1`). The layer Audio stack is one stereo insert chain.
  Modulation links in visual apps are not in version 1 (D103).
- `scripts@1`, `prompts@1`, `reactor@1`, `workspace@1`, `live@1`, `inline@1`, `async@1`. Plugin entries do not run
  user scripts here (D94, O4).

Apply [shared eligibility](../kinds.md#32-additions-and-the-extension-list) before qualifying a slot.

## 3. Document API

Use the [document API](../document-api.md). The common model projects containment once.
Return typed handles for reference edges so following a source never duplicates or recursively expands a
composition. Every list read returns a `Page<T>` through `query.project::<T>()` and `query.page()` within
`query.page.handles` (512 handles) or `query.page.rows` (4,096 rows or 1 MiB) (D57). No read returns a whole
composition, key track or queue in one reply.

### 3.1 Projection

| Node | Properties and references | Identity rule |
|---|---|---|
| Project, folder, footage | name, parent, kind, dimensions, rate, interpretation, proxy status, stream identities and timestamps | ItemId and document generation, no source path |
| Composition | dimensions, aspect, duration, rate, work area, background, shutter | ItemId and instance path for evaluated reads |
| Layer | kind (footage, composition, solid, null, shape, text, camera, light, adjustment, audio), source, start, in and out, stretch, remap, flags, name, comment, label, parent, matte, transform | LayerId independent of stack index |
| Group, effect, mask | stable kind id, display name, enabled, mode, path, feather, order, placement, the child kinds it accepts | persistent full group UID |
| Property | stable kind id, value type, dimensions, units, limits, static value, animatable, expression eligible, keys, expression | UID with stable parameter ID |
| Key | `Key<T>` including both sides, indexed label and mute from `Keyframe` (K/lib.rs:67–101) | persist a key generation and issue a leased `KeyId` and inert `SavedKey` (D127) |
| Marker | owner, time, duration, label, cue text, protected range (P/settings.rs:275) | new persisted MarkerId |
| Text and contents | runs, paragraph attributes, selectors, ordered shape contents, paths, copies | group identity plus revision-bound range |
| Pin group | source mesh revision, pins with rest and animated position, attachment, weight (E/cmd/puppet.rs:152–562) | pin id inside the group UID |
| Camera and light | world transform, lens, cone, type, color, intensity | layer and sample time |
| Template control | exposed property, type, default, range, group, order (P/essential.rs:26,36) | control id, never a display name |
| Queue row | queue id, submitting revision, composition snapshot, span, render preset, outputs, status, progress, optional run stamp | pin the snapshot and both preset versions at `tx.enqueue` commit; start resolves inputs from that pin; destination shown as a label only |

Selection reads state their order. `selected_properties` follows the captured property list order.
`selected_keys` follows property order then local time. Layers return in stack order, top first.
The stable kind id is the language-independent name of a group or property. The display name is separate and
editable. A group read lists the child kinds it accepts, so a tool can test an insertion before it stages one.

### 3.2 Family operations

Expose these family operations as typed edits. Signatures are the kit's ([document-api.md](../document-api.md)
section 7). The native column names what carries each one.

| Operation | Native carrier in EffectCraft | Rule |
|---|---|---|
| `doc.motion()?.layers(comp)`, layer and property pages | E/cmd/query.rs:216–224 (`comp.info`, `layer.tree`) over P/comp.rs:80, P/layer.rs:598 | Page in stack order. A layer names its kind. Follow a source by typed handle |
| `tx.set_many` on name, comment, label, start, in, out, static values | E/cmd/prop.rs:1584, E/cmd/layer_time.rs | One step per list. Start, in and out move independently, so a stagger never trims the source |
| `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove` | K/lib.rs:748 `set_key`, E/cmd/prop.rs:1593, E/cmd/key_transform.rs:156 | Convert composition to layer ticks once. Recompute auto and roving neighbors in the draft (K/lib.rs:471) |
| `motion.ease_many(&patches)` including one side | K/lib.rs:44,431 `Ease`, `side_ease` | One side only. The offer publishes the admissible influence interval and precision of `Ease` |
| `motion.layer`, `motion.parent(.., compensate)` | E/cmd/layer.rs:48–67,145 | Return the made handle. Reject a descendant parent or a singular inverse |
| Ordered contents: create, duplicate, move, delete at any depth | E/cmd/layer.rs:216, E/cmd/prop_groups.rs:366, R/shapes.rs:182 | Page children in render order. Refuse a split that changes an operator's input set |
| Path, shape and text keys | K/value.rs:8,303 `ShapePath`, `Value`; K/text_doc.rs:418 `TextDoc` | Hold across incompatible topology, discrete styles and text |
| `motion.marker`, marker update and delete | E/cmd/markers.rs:357 (`markers.set`, `markers.delete`) | Move a marker independently of keys and layer times |
| Pins as children of a pin group | E/cmd/puppet.rs:152,444,526 | The host owns deformation. Reject a changed attachment on remesh |
| `set_expression`, `clear_expression`, `enable_expression` | E/cmd/prop.rs:1605, crates/expr/src/lib.rs:127,246 | §3.3 |
| `motion.expose(property, slot)` | P/essential.rs:36 `EgControl`, E/cmd/essential.rs:828 | Stable id, type, default, range, group and order. Validate protected spans on export |
| `tx.apply_fragment(fragment, remap)` | E/cmd/anim_presets.rs:202, E/cmd/edit.rs:359,412 | Resolve every slot, clock and digest before applying. Fit scales only unprotected intervals |
| `tx.duplicate_tree(roots, CopyMode) -> IdMap` | E/cmd/project_items.rs:282, P/essential.rs:795 | Rule below |
| `tx.relink(asset, input, expected)`, `tx.add_asset` | E/cmd/relink.rs:188 (`file.relinkFootage`), E/cmd/file.rs:665 | Recheck digest and every use. Mark placement analysis stale (D61) |
| `doc.motion()?.queue()`, `tx.enqueue(RenderRequest)` | P/render_queue.rs:1560, E/cmd/render_queue.rs:1237, E/render_queue.rs:698 | §3.4 |
| `cx.pixels(target, RenderSpec { .. })`, `cx.stats(target, StatSpec)` | E/session/render.rs:110, crates/expr/src/sample.rs:124 | `media.read`. A pending decode never becomes black pixels |
| `cx.render(graph)`, `cx.raster_writer(size, layout)` | E/session/render.rs:10, E/cmd/frame_export.rs:45 | `Layout::Rgba32f` only. A Job writes an enlarged pre-render and adopts it with `tx.add_asset` |

**Native changes for D127.** Replace time-based key selection (`E/doc_state.rs:5–9,79`) on every
writer. Save generations with curves, including muted keys, and keep allocation independent of history
branches (`E/history.rs:26–44`). Restore before and after selection with project history in
`E/session/edit.rs:52–65,164–178`. Project and selection must publish together. Keep layer ticks exact.
At 150% stretch, 3 → 4 → 2 by truncated round trip (`P/layer.rs:715–725`). A local key read must return 3.
Reject an inexact conversion into another clock unless rounding was explicitly selected.

Do not route a full-record edit through `set_key`. Equal-time writes preserve old sides there. The native
transform at `E/cmd/key_transform.rs:58–109` snaps, skips locked layers and discards collisions. Build
the final set by id before solving, then recheck the endpoints and neighbours (`K/lib.rs:471–525`),
permissions and selection. Reject invalid roving or silent flag changes. Map feather evidence per path
key (`K/value.rs:8–30,127–163`). Hold on a closure change even at equal vertex count.

On composition or layer creation bind exact duration and per-layer remap eligibility before seeding.
Use the [family rules](../document-api.md#fragments-and-copies) for first detach, restore and promotion.
Replace regenerated instance ids and time-zero snapshots (`P/essential.rs:304–350,487–514`). Persist the
pair identity and resolve inherited values at sample time. Replace the partial push-back at
`E/cmd/essential.rs:758–795`. A 200% stretch taking two instance seconds to one master second doubles
a signed speed of 3 to 6 with unchanged influence. An unmappable expression must prevent relinking.
Save captured property sets as project fragments through the generated store and open operations.

The other families keep their earlier scope.

- **timeline** reads layer spans, trims, slips and precomposes. It offers no track ripple.
- **image** binds effect inputs, masks, mattes and named outputs. Change order using adjacent placement handles.
- **vector** inserts cubic paths, splits segments with tangent preservation and edits shape groups.
- **text** replaces ranges at valid boundaries, preserves untouched styles and creates per-word layers.
  `cx.fonts()` lists families and styles from `E/fonts.rs:3–25` (D91). Recognition (`cx.recognise`) is not offered.
- **scene** reads projected cameras, every active light and material reads of 3D layers (D98), and creates solved
  cameras and nulls. Keep arbitrary mesh mutation out.
- **audio** exposes bounded layer and mix windows and keyable levels. Separate metadata reads from sample grants.

`tx.rows_write`, `tx.items_patch` and `tx.move_rows` are not offered: EffectCraft has no table or library family.
`cx.edit_in`, `tx.link_range` and Replace Contents are not offered in this plan.

Duplicate a nested composition in topological order. Allocate all destination IDs first.
Copy a shared child once, rewrite edges inside the copy, preserve external references by explicit choice.
Rewrite parents, mattes, controls and pin attachments through the returned `IdMap`. Apply the
`Deep(CopyOptions)` policy to expression targets and every instance hop.
Never rewire the source graph temporarily as the archived Organiser did.
Reject a cycle, locked destination, name-only reference or unresolved internal edge before publishing.

### 3.3 Expressions

The slot publishes grammar id `effectcraft.expr` and its version, taken from `crates/expr` (D70).
`ExpressionPlan { source, bindings, enabled }` is stored beside the native expression text.
`motion.expression(property, instance)` pins the occurrence. Validate each `Binding::Input` path,
clock and source link. Offer selector context only while evaluating the matching text unit (D127).

| Contract | Native carrier | EffectCraft rule |
|---|---|---|
| `expr.authored()` | P/props.rs:60 `Property`, U/expression_diagnostics.rs | Return base value or curve, saved plan, grammar, status and diagnostics without running it |
| `expr.evaluated(time)`, `expr.sample(times)` | crates/expr/src/lib.rs:127 `evaluate`, :233 `eval_property` | One pinned revision per batch. Keep each failure beside its sample |
| Set, clear, enable | E/cmd/prop.rs:1605 (`prop.setExpression`), E/cmd/expr_tools.rs:398 | Validate even when disabled. Preserve base and keys |
| `PropertyRef::Created(DraftRef)` | E/session/edit.rs:52 private draft | Resolve draft slots, then check both ends. Persist typed links with instance path |
| Bound inputs | crates/expr/src/host.rs, crates/expr/src/rewrite.rs | A plan set by a plugin compiles in bound mode: only its `bindings` resolve. Layer lookups by name, dynamic lookups and undeclared times are rejected |
| `expr.function` | crates/expr/src/lib.rs:84 | Pure typed arguments. Charge nested sampling to the host evaluator budget as well as the kit budget |
| Missing function package | P/props.rs:60 plus the stored fragment | Keep the plan. Return the last baked value with `baked` set, or `Missing`. Never substitute zero |
| Bake | E/cmd/keys_more.rs:240, E/cmd/expr_tools.rs:398 | Sample, write keys and disable together. Link every property to the stored record through `authored()?.bake`. Restore after reopen only if all evidence still matches |

A property reports whether it accepts an expression. An expression typed by the user in the native editor keeps the
native language, including name lookups. Only a plan written through the family is held to bound mode. Reading such
a native expression returns its source and diagnostics with no bindings, and a plugin cannot round-trip it as a
plan.

### 3.4 Render queue

`doc.motion()?.queue()` pages immutable rows built from `RenderQueueItem`. `tx.enqueue(RenderRequest)` stages a new
row through the native `renderQueue.add` path against the resulting composition and pins the revision at commit
(D72). Pin the render preset separately from the first output. Map `P/render_templates.rs` by preset class
and revision. An `io.exporter` with settings can replace only the output preset. The
destination is a saved `Location` with a relative name, checked by `OutputGuard` (`E/output_guard.rs:133`).

- Start stays a host action. `E/render_queue.rs:698` runs only after the user confirms, or inside the exact
  reviewed `batch@1` run. A later edit cannot change the queued output.
- Adapt `ItemUpdate` (`E/render_queue.rs:181`) and `poll_render` (:854) to the [SDK notice](../sdk.md#710-the-render-queue).
  Pin the request's optional batch token, composition revision, queue version, row and unique run.
  Keep the terminal stamp even with no files. Page output statuses under `doc.motion()?.runs()?` separately from publisher receipts. Reject a late progress update to an old run.
- Offer [§8 queue operations](../document-api.md#motion-host-operations) through typed wrappers. A
  versioned patch, copy or removal needs an admitted inactive row and document edit. Rebind every new
  destination. Confirm settings saves, starts and encoder handoffs in the host. Batch coverage excuses
  only its exact start. Pause, resume and stop need the live stamp and host approval. Never expose worker
  controls. Withhold encoder targets without reviewed host integration and terminal receipts.
- Queue access grants no stream reads and no worker control. Post-render import, replacement and proxy actions
  (`E/render_queue.rs:945`) run only after a successful publication.

### 3.5 What the operation census changes

[needs/ae-ops.md](../needs/ae-ops.md) counts 234 operations that session tools of this ecosystem perform. Its
Part 4 scored the early decisions alone. Use the [revised check](../needs/checks/motion-contract.md) for current boundaries. Most misses are nouns the shared
decisions leave to the app: which layers, groups, fields and values exist. This section supplies them. The table
states who answers each ranked group.

| Census group | Answer in this plan | Status |
|---|---|---|
| L01, L02, P01, P02: walk a composition and the project tree with kinds and identities | §3.1 Project, Composition and Layer rows, paged | Supplied by the projection |
| V01, V02, V07, V08, V09, F04: walk groups, stable kind, type, units, limits, typed static values, enable | §3.1 Group and Property rows, `tx.set_many` | Supplied by the projection |
| V03, V04, V17: test an insertion, insert a child, reacquire a sibling | accepted child kinds on the group, `Made` handles, UIDs independent of order | Supplied by the projection |
| V10: capture selected layers and properties in a stated order | §3.1 selection rule | Supplied |
| L11, L12, L14, L20, L21: names, parent with compensation, transforms, trims, source start | §3.2 `tx.set_many`, `motion.parent` | Supplied |
| L15: convert a point between layer and composition space | `motion.space`, `doc.transform` and `Map::point` with the instance and time | Supplied as data |
| C19: read or seek the current time | captured time in every snapshot; `app.effectcraft.viewer.seek` (D98) | Supplied |
| X01: does a target accept expressions | §3.1 Property row | Supplied |
| K10 to K15: two-sided interpolation, ease by dimension, auto and continuity flags, spatial tangents, roving | `Interpolation`, `SpatialTangents`, `Ease` and validated final-set edits under D127 | Supplied; the offer publishes the influence interval |
| V15, V16, X02 to X08: expressions on new targets, authored and evaluated reads | §3.3 | Covered by D70 |
| X09, X10: bake and restore | §3.3 Bake row; the bake fragment owns exactly the keys it wrote | Supplied |
| S05, M09: free paths and pins | §3.2 path keys and existing pin rows under `E/cmd/puppet.rs` | Supported rotation only where the native pin has that field |
| T02: replace source text and keep the styled document | text family range edits over `TextDoc` | Supplied |
| T03: edit mixed character runs | `text::StylePatch` preserves omitted attributes | Partial. No range patch for stroke or pair kerning |
| G04 to G07: template instance overrides | D127 linked overrides and §8 restore or reviewed promotion | Proposed |
| Q01, Q02, Q13, Q17: read rows, enqueue, start with confirmation, events | §3.4 | Covered by D72 |
| Q03 to Q08, Q11: edit, enable, duplicate, remove, retemplate or redirect an existing row | D128 versioned patches on inactive rows with checked output bindings | Proposed |
| Q16, Q19: row states and version-to-file match | `RenderStatus` (P/render_queue.rs:1446) plus D186 run stamp with pinned version, output id and scoped file outcome | New host state required |
| O04, O05: pick files and folders, read and write data files | `files` with host pickers, `FileRef::read(range)`, saved `Location` | Covered by D63, D64 |
| F06: opaque effect data | Retain sealed bytes through load, copy and save | Partial. No replacement |
| F01, O03: installed effects and numeric dispatch | Offer catalogue and declared commands only | Full inventory and raw menu dispatch excluded |
| O08, O09, O10, O11, U07: system commands, sockets, running script files, scheduled script tasks, global key binding | refused (D67, D94) | Never offered |

Three combined cases from the census are proofs in §9: an ease transfer that needs K10 to K15 together, a live limb
that needs a draft target, pins, path keys, diagnostics and a reversible bake, and a version render whose stamped
file outcomes must match the rendered version.

### 3.6 Command exposure

Scan the initialized registry on each target and diff against the 706-ID source list.
Require explicit classification for generated commands and aliases before publishing the offer.
Bind reviewed operations by versioned `app.effectcraft` id. Native ids below identify carriers only.
A query returns a filtered snapshot under `document.read`. A draft edit requires `document.edit`.
Sampling another item also requires `media.read`. File-valued operations require picker handles and `files`.
Deny management, arbitrary preferences, raw automation, script evaluation, undo, arbitrary batch strings,
raw queue start and unclassified operations. The [generated §8 operations](../document-api.md#motion-host-operations)
are separate reviewed offers, including renderer and preview preferences and confirmed queue requests. Classify nested parameter values against the current draft. A property changed to a file
slot cannot accept a path string.
Keep `Session::execute` (`E/session/dispatch.rs:10`) as an app caller. Generate typed wrappers around the admitted
operations. A user toolbar button stores one exposed command id, its version and validated arguments in the host
profile (D98). The host rechecks binding, grants and target on each press.

| Priority app command | Registration under E/cmd/ | Restriction or use |
|---|---|---|
| `comp.new` | comp.rs:292 | exact duration and frame rate |
| `layer.newText` | layer.rs:48 | staged styled text |
| `layer.newSolid` | layer.rs:56 | bounded solid source |
| `layer.newNull` | layer.rs:57 | controller creation |
| `layer.newShape` | layer.rs:59 | shape rig |
| `layer.newAdjustment` | layer.rs:67 | finishing stack |
| `layer.addItem` | layer.rs:78 | approved project item |
| `layer.replaceSource` | layer.rs:87 | prevent composition cycles |
| `layer.setTrackMatte` | layer.rs:137 | explicit peer |
| `layer.setParent` | layer.rs:145 | reject descendant |
| `layer.precompose` | layer.rs:188 | remap child references |
| `layer.addShapeItem` | layer.rs:216 | operator in explicit group |
| `layer.setText` | layer.rs:225 | preserve runs |
| `mask.new` | mask.rs:758 | layer-space paths |
| `mask.setVertex` | mask.rs:760 | validate segment revision |
| `effect.apply` | effect.rs:1305 | resolve exact active binding |
| `prop.set` | prop.rs:1584 | enforce type, range and lock |
| `prop.addKey` | prop.rs:1593 | explicit tick |
| `puppet.addPin` | puppet.rs:152 | pin on the current mesh revision |
| `viewer.seek` | time.rs, viewer_cmds.rs | captured clock; edits nothing and grants no samples |

`prop.setExpression` and `renderQueue.add` are no longer exposed as app commands. The motion family carries them
(§3.3, §3.4) with typed bindings and a pinned revision.

### 3.7 One draft, one publication

Capture project generation, revision, selection, clicked target, selected key identities and time together.
A session can propose multiple changes against that snapshot. Apply to one private draft within `draft.steps`
(1,000 steps) and `draft.bytes` (8 MiB, or 64 MiB in a Job unit). A list edit is one step and reports the failing
index. No prefix commits.
Validate reply shapes and result references before `E/session/edit.rs:52` publishes.
Emit one change set, invalidate dependent trackers once, then notify listeners.
On conflict, grant loss or failure at operation two, leave editor state, revision, history, queue and events
unchanged. A later undo restores the original graph and key selection. Gesture coalescing never crosses a user
edit.

A Job runs in units (D58). `cx.checkpoint(&cursor)` commits the transaction and cursor together within
`job.cursor` (1 MiB). Tag each history entry with its run. Fold only the run's contiguous entries since its
baseline into one step. Never fold across another entry. On any user edit during the run, close the group, stop
the run and invalidate the cursor before recording the edit. Undo of unfinished work also stops the run. A
baseline trimmed by the undo limit is an error, never a silent skip. Refuse an unsafe overlap with `Conflict`
before publishing a unit. Keep speculative tracking private. At the pin `collapse_undo`
(`E/background/jobs.rs:326–333`) truncates the whole later suffix, user entries included, and returns silently
when the baseline was trimmed (X26, [D26](../plan/work/D26-ec-negatives.md), [D26V](../plan/work/D26V-ec-check.md)).
Release the write lock between units. A checkpointing Job has no total time cap. `job.concurrent` (2) Jobs run per
installation. Reopening a project never resumes a Job.

case: Start with empty history and room for eight entries. Checkpoint A opacity keys at frames 0, 1 and 2
(10%, 20%, 30%). Between units 2 and 3, use native `mask.setVertex` to move B's vertex 0 from (8,8) to (12,8) px.
Expect history [Job, mask edit], oldest first, and no unit 3. Track (key count, vertex x in px) through both undos
and both redos: (2,12) → (2,8) → (0,8) → (2,8) → (2,12). Require the original key values on redo. The pinned
helper yields only (3,12) → (0,8). Repeat with the user setting the frame-1 key to 50%: expect [Job, key edit],
cursor 2. Repeat with no user edit and an undo limit of 2: expect one Job step (the pin leaves two unit steps).
Repeat with unit 3 writing the path with its unit 2 stamp. Expect `Conflict`, cursor 2, two keys and the user's
vertex at 12 px. A no-op Job leaves only the mask entry.

## 4. Compute integration

Use [compute](../compute.md) for plan validation and [engine](../engine.md) for calls and budgets.
The host resolves one immutable binding snapshot for a render. Each output carries success or a reason tied to the
exact placement. Check authorization again before cache use, presentation, side effects and final publication.

### Ordered stack

1. Before collapse, cache lookup or pruning, walk reachable enabled placements and determine declared inputs.
   Preserve an enabled effect as a collapse barrier even if it is an identity or missing.
   A user bypass explicitly changes the stack. A disabled entry with an enabled placement is unavailable.
   For a controls entry, `plan` returns `g.passthrough()`. Keep its parameters and omit its
   pixel pass. Account for planning and dependent evaluations (D71, D165).
2. In `R/pipeline.rs:788–820,852–866,905–916`, replace the static tuple and `filter_map` with ordered, owned descriptors.
   Carry the original group index across audio groups and disabled rows.
   A missing descriptor creates a visible failure at that index.
3. Enter at `R/pipeline.rs:1469,1650–1674` after source masks and the conversion into effect space.
   Feed each plan its evaluated group and the previous result. Preserve independent effect coverage and mix once.
   Return to the existing style, matte, transform and composite stages in `R/layers.rs:67,121,607,708–736`.
4. Generate sources inside `source_with` before masking. Give the source its authored dimensions, aspect and
   duration. Empty input is intentional here. An unavailable generator needs a matching bake or a marked empty
   fallback.
5. Place a transition at an explicit layer pair and interval. Resolve both pre-transition inputs on one comp grid.
   First admit adjacent ordinary Normal 2D layers. Reject adjustments, track mattes, preserve transparency,
   backdrop-dependent styles and double use. At the same composition tick independently resolve each
   layer's source, masks, stack, transform and opacity onto transparent black. Do not use a peer-layer
   shortcut (`R/fx_host.rs:70–86,170–184` resolve different stages). Replace both contributions with
   the single mix at the incoming position over the unchanged backdrop. Check an upper sentinel.
   Use [chronological progress and direction](../compute.md#time-and-stages). This pair slot requires
   both layers. Outside the interval resume ordinary composition. Exercise the endpoint independently.
6. Blend entries receive a flattened destination at the native blend operation and the transformed foreground
   with its coverage. Disable opaque-layer elimination when destination reads are declared. Weight opacity exactly
   once.
7. For adjustments use the current backdrop in `R/layers.rs:774–817`.
   Expand the requested backdrop before the adjustment mask crops it. Keep unrelated layers above out of the
   input. An adjustment cannot use the ordinary layer's temporal self-read. Reject until prior backdrop replay is
   offered.
8. For collapsed children carry the full instance path through `R/pipeline.rs:350–453`.
   Respect Essential Property overrides, parent transforms and shutter samples.
   Exercise visible content outside a child canvas with the parent effect active, missing and bypassed.
9. For 3D cards map layer pixels through `R/three_d.rs:30` and the sampled camera.
   Classic runs (`R/three_d/compose.rs:501`), advanced runs (`R/three_d/adv.rs:210,340`) and sky (:1167 in
   compose) must either apply the plan at their supported input or reject the placement.
   A flat image effect on a rendered precomposition is valid. Never treat an extrusion, glyph mesh or sky as a
   flat card by default.
10. For [nested effects](../compute.md#nested-effects) bind each child id to a declared same-package
    effect or an exact host offer. Restrict selection to built-ins at `F/lib.rs:741` and execute the
    pinned spec at :1310. The registry at :805 includes plugins and :950 builds properties. Admit at most four child levels. Save the `Compound` mapping in the recipe and
    the keyed lanes as outer native properties. A preset import remaps the recipe and controls together.
    Validate the expanded graph against the same snapshot and charge it to the outer placement.

### Time, channels and state

`P/layer.rs:715–725` maps comp ticks to layer ticks using (comp time − start) × 100 / effective stretch.
Use the native mapping for playback. For edits use exact rational conversion (§3.2) and retain the original tick. At 200% two comp frames advance one layer frame at equal
rates. Native stretch truncates toward zero. At 150%, layer tick 1 maps to comp tick 1 and back to 0.
Keep the original local tick for a hold (`R/fx_host.rs:147–153`). `R/eval.rs:144–171` prioritizes
time remap, then protected nested timing, then ordinary layer time. Floor to a child frame only for
preserved nested rate. Apply D131 once to the resulting source request before bracketing. Key both
authored and evaluated expression samples by occurrence and clock. Never infer the local tick from
a rounded Processor value.
Carry rational composition and footage rates, current Tick, layer span, duration, shutter angle, phase and sample
index. Use `R/frames.rs:9,82,136` for field parity, fractional positions and frame windows. An interlaced source
with a progressive interpretation delivers woven rows with field order and field times intact (D98).
Do not snap to integer viewer frames on a fractional key, reverse, freeze or nested rate change.
Generate deterministic seeds from placement and requested sample identity. The existing 32-bit seed at
`R/pipeline.rs:959` is inadequate for identity.

| Plan input | Contract | Native source | Admission and result |
|---|---|---|---|
| Same layer at other times | `temporal@1` samples | R/fx_host.rs:112 and R/pipeline.rs:1694 | Stop immediately before this group. At most `temporal.samples` (32) inside `temporal.window` (±10 s) |
| Same layer anywhere in the clip | `temporal.anchor(g, input, time)` | R/fx_host.rs:112, R/frames.rs:136 | At most `temporal.anchors` (4) per step, beside the samples. Each anchor is a full source read with its own cache key |
| One layer at many times | `Op::LayerAtlas` | R/fx_host.rs:70, R/frames.rs:82 | At most `temporal.atlas` (32) times, built by the host, charge each distinct frame to the local or anchor budget. Cache by layer, stage, times, grid and tile size |
| Retimed source | declared `time_map` | P/layer.rs:715–725 | The host maps each output time to source times before it resolves samples. The window is centred on the mapped source time |
| Other layer at comp time | `layers@1` | R/fx_host.rs:70,170 | `media.read`, choose raw or through masks and effects, refuse recursive processed self |
| Raster mask | `Coverage::Mask` | R/fx_host.rs:89,187 and R/frames.rs:242 | The rasterized mask only, with inversion, feather and origin. Cubic control points need `geometry@1`, withheld (X39) |
| Input before this stack | `input::Source::PreEffect` | R/pipeline.rs:1469 | The layer source after masks and before the first effect. Refuse on an adjustment layer |
| Animated parameters | `anim@1` | R/fx_host.rs:126–156 | Sample only declared properties. Return keys sorted in the requested clock |
| Sound | `sound@1`, `sound.sound(g, source, window)` | R/fx_host.rs:100 | A window of samples as a buffer input with rate and channels. `media.read` outside the placement's own layer |
| Auxiliary planes | `aux-channels@1`, `IdMatte` | R/fx_host.rs:122 and crates/raster/src/channels3d.rs:33 | Select named planes, aliases and manifests before EXR decode. An `IdMatte` parameter keeps the namespace, picked with the host's picker |
| Camera and lights | none: `scene@1` withheld (X39) | R/fx_host.rs:35–58, R/three_d/light.rs | Refused at binding. A private camera or light authored as the entry's own keyed parameters is the only route |
| Meshes | `asset.mesh` read by the entry itself; `geometry@1` withheld (X39) | crates/model/src/lib.rs:534 | The packaged or placement-blob mesh at the sample time with topology digest, within `mesh.vertices` (16,000,000). No mesh of another layer |
| Placement data | `cx.data::<T>()`, `g.blob(name, range)`, `cx.data_state()` | P/props.rs:258 placement record | Supplied input, no host call. The plan sees `DataState::{Fresh, Stale(StaleReason), Missing}` |
| Model | `inference.infer(g, &model, inputs)` | kit `craft-nn-1` runtime | `Op::Infer` node, tiled with host overlap. Offer a separate Job for longer work. Refuse when no legal schedule fits |

`Coverage::Selection` is not offered: EffectCraft has no pixel selection. Require `document.read` for external
scene or path inspection. Host-supplied own inputs need no grant.
Resolve the plan against a bounded acyclic graph of placement, input stage, time and instance path within
`plan.graph` (64 inputs, 512 nodes, 2,048 edges, 8 streams). The native depth guard of eight
(`R/fx_host.rs:60`) stays as an app check under it.
A transparent sample outside an explicitly empty interval differs from a failed decode.
Resolve velocity units, direction and time base from the source mapping. Otherwise require graph optical flow or
refuse. Keep Z units and invalid-depth convention. Preserve Cryptomatte ID bits, rank pairs, coverage and manifest
hashes. Never color-convert IDs or smooth them like RGB. Sample categorical IDs discretely.
Expose named matte and depth results to explicitly bound consumers through `outputs@1` (`outputs.count`, 16).
A consumer cannot request a channel its plan omitted.

For feedback, simulate from the declared origin on the layer clock.
The existing `F/util.rs:662–760` SimCache illustrates seeking. The kit owns stream state and memory limits.
Keep the effect result before outer coverage. `feedback.history` limits the lag to eight steps (D130).
A recursive stream may depend on every earlier input.
Checkpoint only complete steps. Retain up to `replay.interactive` (32) or `replay.offline` (4,096)
recent steps under admission. Save older snapshots in the rebuildable host partition of `store.index`
when they fit. A user can clear them. Fold the prior checkpoint identity with each step's upstream pixels, parameters,
camera, auxiliary planes, seed and timing. Include placement, digest, state schema and quality.
The optional input key at `R/cache.rs:778–807` cannot stand in for this prefix. Rebuild on a miss from
origin if needed. Do not truncate the request at the legacy simulation ceiling (`F/util.rs:714`).
Use cancellable bounded units for long seeks. Keep private previews and committed streams separate.
Seek to the nearest verified predecessor. Serialize dependent steps and parallelize independent streams.
Invalidate from the first affected sample. A changed key at five can change an earlier interpolated
sample. A change only to post-effect coverage keeps the stream but invalidates the displayed result.
Cold seek, reverse traversal and parallel output must agree with forward playback. A timeout never restarts from
empty state.

GPU simulation uses `gpu-compute@1` (D83). `Op::Sort`, `Op::Bin` and `Op::Scan` are host operations on storage
buffers, so neighbor search needs no atomics or contested stores. Buffers stay within `device.array` (64 MiB, or up
to 1 GiB when declared) and one step within `device.step.alloc` (256 MiB, or up to 2 GiB when declared). `draw@1`
draws host-owned vertex, index and instance buffers with a depth attachment. A plan that needs more than
`memory.pool` allows is tiled by the host or refused before allocation (D62).

### Nested placements

For each supported host child pin a schema and evaluator revision from the built-in registry
(`F/lib.rs:741`). The lookup paths at :805 and :920 also handle plugins or aliases. Instantiation
at :950 alone cannot authorize a child. Resolve declared package targets under the placement pin.
Evaluate each child once per graph request before parent recombination. Validate named image ports
and place lane animation into the child parameter block. Apply outer mask and mix only at the
stack boundary. A child preview is a private result of the admitted graph. Gate it on the bound page
and its draft generation. See [compute](../compute.md#nested-effects) and [the walkthrough](../needs/checks/motion-contract.md#building-one-effect).

### Pixels, color and bounds

- `crates/raster/src/lib.rs:3,27,34–52` stores premultiplied floats. The default unmanaged project is 8 bpc
  with working gamma 2.2 (`P/settings.rs:120–127,254–270`). Working encoding need not be linear.
- Follow `R/color.rs:47–108,293–300`. Distinguish Preserve RGB, source profile, working curve, linear blending and
  display. Offer the kit linear premultiplied `Layout::Rgba32f` and no other layout (D93). Decode the selected
  working curve around the pass when necessary.
  Transform unassociated RGB with defined zero-alpha handling and restore premultiplication.
  Keep primaries and reference white explicit. Reject uncharacterized input for color-critical plans.
- Restore host effect encoding and quantize at each native barrier (`R/pipeline.rs:892–902,961–965`).
  Round alpha first on 255 or 32,768 intervals, then constrain RGB to it. At 32 bpc preserve negatives and
  superwhite. Validate finite color before rounding. A graph fusion cannot move work past a rounding boundary.
- Separate logical layer bounds, signed allocation origin, actual sample dimensions, row stride, view crop and
  pixel aspect. The buffer offset locates layer zero. Translate point controls by scale and offset exactly once.
  At 200% placement a radius of ten layer units on footage reaches twenty composition pixels.
  A shape already evaluated in composition space keeps ten. Apply inverse projection for viewer tools.
- Walk requested output rectangles backwards. Expand each by its actual read halo and transform outward.
  Disable cropped footage rows (`R/pipeline.rs:1290,1406`) when the source support cannot be bounded.
  A fixed-output glow may read beyond the tile. An expanding glow also changes the allocation and downstream
  bounds.
- Respect the app's cover and padding checks in `F/lib.rs:282–314,350–381,499–514` and `R/pipeline.rs:843–866`.
  These are native facts of the pin, checked beside the kit limits: cover can decline above 16,384 pixels on a
  side, the area ceiling is the larger of 16,777,216 pixels and four times the input area, and the side ceiling is
  30,000 pixels. A 1,024-pixel square allocation can grow symmetrically by 1,536 pixels each side under that area
  ceiling. Refuse a required 1,537 pixels before allocation. Never advertise the old 4,096-pixel request cap as
  guaranteed space.

### Execution routes

Use a graph for common operations, shader for custom resident passes and kernel for custom CPU tiles or
simulation steps. Native remains a contained desktop option after qualification and an explicit `native` grant.
Accelerated working textures are premultiplied `Rgba32Float` (`G/context.rs:114`). Keep integer-depth barriers in
the device chain. Graph CPU and GPU implementations share one validated plan. A shader needs real or software wgpu.
A backend decline before execution can replan to a qualified equivalent. A trap is a failed placement.
Preserve original input until the entire plan and its completion checks succeed.

| Route that can bypass ordinary processing | Required wiring and failure check |
|---|---|
| E/session/render.rs:10,110 and R/frames.rs:218 | pass snapshot through synchronous, item and convenience rendering, fail closed without one |
| U/frames.rs:2097,2146,2180–2260 | cover retained display texture, CPU composition with GPU effects, scoped readback and pure CPU retry |
| G/walk.rs:76,109,157,191 | qualify 3D, split and collapsed runs with the same snapshot as ordinary layers |
| G/walk.rs:222,300,365,400 | check resident effects, picture shortcut and precomp recursion before accepting accelerated content |
| G/walk.rs:446,481,522 | apply adjustment, blend and track matte once in the accelerated walk |
| G/lib.rs:393 and G/effects.rs:109,165–212 | record contiguous compatible operations, preserve resident buffers, download only at CPU boundaries |
| R/pipeline.rs:624–695 | carry binding through Auto timing probes and retries, discard failed device generation |
| R/pipeline.rs:1568–1625 | distinguish raw source viewer, blended layer, evaluated content and solo 3D |
| E/background/remote.rs:230,293,466 | mirror dependency identity with project deltas, reject stale worker frames |
| E/background/offload.rs:55 and apps/effectcraft-web/src/worker.rs:59 | resolve approved local bindings inside job context, never serialize grants into project JSON |
| apps/effectcraft-web/src/frames.rs:91 | attach per frame worker, reject unsupported worker modes before dispatch |
| E/cmd/frame_export.rs:45 and E/cmd/comp_more.rs:273 | Save Frame must request final quality even with a warm viewer |
| U/control.rs:849,1048 | distinguish screenshot of UI from requested composition PNG, validate the latter |
| E/render_queue.rs:122,716 and apps/effectcraft-cli/src/main.rs:527,1016 | same preflight for interactive, watched and headless output, independent of missing-footage waiver |
| E/render_queue.rs:116,407,429,945 | require a matching result identity before skipping existing frames, run post-render import, replacement or proxy only after success |
| X/lib.rs:233,241,317–325 | synchronous and asynchronous exports, movies, image sequences, GIF, WebM and audio |
| X/pipeline.rs:597,616,653,722,840–854 | parallel frames, timing probes and browser async rendering use one snapshot and ordered results |
| X/pipeline.rs:889–952 | direct YUV420 and H.264 must consume the plan or decline before rendering, then crop and resize once |
| X/encode.rs:104,336 | refuse incomplete frames or sound before mux and final file publication |
| E/cmd/timeline.rs:160, E/cmd/lottie.rs:9, E/cmd/blender.rs:60 | report unsupported live features, require explicit bake or cancel |
| E/cmd/aep.rs:27,104 and E/cmd/file.rs:485 | rekey imported groups, report unsupported placements before AEP output |
| E/cmd/watch_folder.rs:57,106 | revalidate every project in the polling session and report failure before writing success status |
| E/cmd/comp_more.rs:294 and E/cmd/edit.rs:359,412 | guard frame copy and remap property placements on paste. Guest clipboard use needs `clipboard` and carries plain text only, within `clipboard.text` (1 MiB) |
| E/cmd/essential.rs:828 | reusable template includes exact dependencies and fallback, never authority |
| E/session/render.rs:110 for `ui.preview(..)` | the host preview uses the plan an export would use, with overrides applied to a copy (`P/essential.rs:736`), and gives the entry no pixels |

Before the first output file validate all active dependencies and sink capabilities.
Stage the full output set including sidecars and sequences on the destination volume. Recheck every result and
authorization, then publish as one `Publication` (D76). Default to `Publish::AllOrNone` with
[guarded recovery](../permissions.md#output). Only a declared `Publish::PerItem` batch may keep independent
finished items. Keep each item's sidecars together. Return a `Receipt` per file, including skipped, restored
and uncertain outcomes. The host's "show in folder" button sits on the receipt (D99).
On cancellation, revoke, missing frame or encoder error, discard stages awaiting handoff.
Preserve an admitted set for broker recovery. Reconcile uncertain moves before retry.
Do not certify a rendered frame merely because an image exists. Output files have no size cap (`output.file`).
The host keeps `disk.reserve` free.

An exporter takes `Streams`, with picture and sound in presentation order from `X/pipeline.rs:597` and
`R/audio.rs:293`, or returns a `MuxPlan` of encoded packets for the host container writer (`X/encode.rs:336`,
`X/out.rs`) (D72). An importer reports stream identities and timestamps, which `Footage` (`P/footage.rs:201`)
keeps so a later export can preserve them. An exporter may read back its own staged output by range (D103).

### Other processors

- In `R/shapes.rs:182–210,259–272` insert vector generators into the live path arena and run operators on the
  declared set. Preserve winding and per-copy transforms. Bound emitted segments by `vector.segments`
  (1,000,000, or up to 16,000,000 when declared) before committing to the arena.
- Run motion modifiers at the existing selector evaluation in `R/text.rs:142–186` or the corresponding shape copy.
  Supply glyph cluster and character mapping, normalized selection, stable copy index and sampled motion.
  A ligature must not duplicate edits to the source text.
- Resolve `expr.function` within `crates/expr/src/lib.rs:84,127`. Use pure typed arguments and declare all
  dependencies. Account recursion and nested sampling against the host evaluator budget as well as the kit budget.
- Route audio groups separately in `R/audio.rs:85,141–145,293–328`.
  Convert interleaved stereo to planar f32, preserve sample-rate and sample offsets, map animation on the layer
  clock. Apply before layer gains. Align nested mixes, preroll, latency and tail with the requested output range.
  Test web pictures and offline sound in dedicated workers. Withhold live blocks pending engine §11.6.
  Pre-grow state off the audio thread. A live block makes no host calls, allocates nothing and runs no graph (D9,
  D85). Spectral work in an `audio.effect` uses the `craft::dsp` transform inside the pinned instance.
  Exercise playback and scrub (`U/audio.rs:454,474`), sound-to-keys (`E/cmd/keys_more.rs:85`) and export
  (`X/encode.rs:336`). Keep completed live output even after `audio.deadline`. Show the overload and peak and
  p99 cost. A helper that misses its slot gives dry audio for that slot. A trap or `audio.stop` bypasses the
  placement visibly (D109). Verify both cases on nested mixes. Offline rendering must complete or fail.

### Caches

| Existing key | Additional identity or check |
|---|---|
| R/cache.rs:764–807,888–1025 | digest, entry/version, placement, exact evaluated values, actual declared input identities and relevant times |
| R/layers.rs:414–421 | instance path, overrides, sampled camera and lights, nested and motion dependencies |
| R/pipeline.rs:576,695,759,1650,1705 | clipped region, prefix boundary, halo, full-frame versus partial validity |
| U/frames.rs:190–220,627–648 | RAM frame equality can ignore revision, so add binding and availability generation |
| R/disk_cache.rs:181,2047,2072–2153 | bump renderer version and fold transitive content into persistent frame keys |
| G/effects.rs:109,183 | shader digest, interface, formats, device and pipeline generation |
| placement data and blobs | data version, content digests, read ranges and `DataState` |
| anchors, atlases, sound windows | source rendition fingerprint, the exact times or sample span, tile size |
| preview with overrides | kept apart from the canvas cache and from every reusable frame cache |

Include working transform, precision, quality, draft, scale, field, shutter, seeds, state and output channel
wherever they affect output. Cache immutable content separately from permission to show it. A hit still requires a
current binding and resource grants. Reject stale completions before storing. Keep diagnostic preview images out of
reusable successful caches.

## 5. UI integration

Use [UI](../ui.md) for painting, trees, canvas, focus and recovery.
Mount Plugins from the host menu and Home (`U/menus/entries.rs:19`, `U/panels/home.rs:205`).
Build Effects & Presets, menu rows, context actions, shortcut lookup and palette from the same active descriptors.
Show package and version for duplicate display names. Keep missing placements selectable and explain why they
cannot run.

- Generate controls at `U/panels/effect_controls/panel.rs:161,304`. Keep host bypass, reset, stopwatch and
  expression actions. Reuse the same property UID and stable parameter ID in compact Properties, the graph editor
  and Essential Properties. Enums store stable choices. Key only animatable types. Show unsupported saved values
  read-only. The group header carries the host's stale-data badge when `cx.data_state()` is `Stale` or `Missing`
  (ui.md section 8.5).
- Editable points on the composition belong to a tool or to `interact@1`, never to `ui.overlay` (X-103). A
  processor that lists `interact@1` draws handles bound to its own parameters. The host moves a bound handle with
  no plugin call. A passive `ui.overlay` draws guides and tooltip regions only.
  A custom curve row emits a proposed value through the same validated edit as keyboard input.
  One drag has one draft. Escape, lost capture, project change or disable discards it.
  Resolve the property again on release. Compare exactly with `prop.set` for a numeric nudge.
- `U/panels/effect_controls/viewer.rs:326` and `U/panels/viewer/tools.rs:32,81` supply point and axis behavior.
  Convert logical UI points through viewport scale, pan, pixel aspect, crop, camera and layer inverse.
  Use the forward transform for drawing and a screen-space hit tolerance. Refuse singular inverses.
  Preserve press, release and cancel order when coalescing move events.
  `Tool::hover` receives a gesture with `PointerEvent::Hover` and the host's path hit on mask and
  shape paths (D81). Stroke targets, rest ticks and `pick3d@1` are not offered: no brush kind is hosted.
- `U/panels/timeline.rs:2099,2286,4583,5237` hosts virtual lanes, badges, key actions and local status.
  Send visible time range and target IDs together. A selection change with the same key count invalidates the
  view. Badges are `ui.decorations` answered as data.
- A `ui.page` opens in `dialog` or `workspace` unbound, bound to a command's draft with
  `cx.open_page(page, Bind::Draft(draft.id()))`, or bound to a placement with `Bind::Placement(id)` (D78). The page and
  the composition viewer show the same pending state. OK, or Done in a workspace, commits once. Cancel, a changed
  base, revoke or a trap discards it. A command opens its bound page as its last act and the host holds the
  pending transaction until OK or Cancel (D102).
- `ui.preview(&Preview { source, overrides, region, scale })` shows the host's own render of
  `PreviewSource::{Placement, Entry, Stack}` inside a page or panel. Add `Child` only for an active
  child on its bound page. `Item` and `Plan` sources are not offered: no
  catalogue and no family plan. The pixels go to the screen and never to the plugin, so a preview needs no
  permission. A mount shows at most `ui.preview.full` (4) full-scale previews and `ui.preview.thumbs` (64)
  thumbnails of at most `ui.preview.thumb` (256 lp), which is the budget of a preset grid.
- `view3d@1` in a `workspace` or `dialog` page: `.orbit()` on a `Placement` or `Entry` preview of a same-package
  entry that draws with `draw@1` gives a host-owned orbit camera. The host passes it to that plan as the view
  camera for the preview only. The composition camera is untouched.
- At L2 add keyed dock and floating panels. At L3 extend Effect Controls after each group, Properties below
  selection, Timeline after a layer and Render Queue inside output settings. Start replacement with Info under
  `ui.replace`. Register saved keys before reconciliation, including focused and maximized references.
  The first Info replacement reads the admitted single selection name. Disclose loss of pixel, timing
  and keyframe readouts. Do not sample the viewer on its behalf. See the [locked UI paths](../research/ui-audit.md#settled-input-and-saved-places).
  Offer Effects & Presets and Effect Controls later, once search, missing rows and key navigation
  pass native parity tests. Keep dock chrome, native warning rows, recovery, consent, Plugins, save prompts,
  output confirmation and the render start confirmation host-owned.
  An inactive panel is a placeholder. A hidden idle panel schedules no guest calls.
- The Plugins window shows, per package, own-data and own-frame use as plain lines at consent (D60), plugin data per
  project with Clear (`data.document`, 1 GiB), saved locations, store usage, model packs and licence state.

## 6. Persistence

Follow [persistence](../persistence.md) and the [paired format trace](../../redesign/pair/formats.md).
Unknown JSON members can disappear on typed rewrite. Unknown enum tags can fail during deserialization.
The current reader checks schema after projection (`P/item.rs:398–400`).
The session's skipped template identities (`P/lib.rs:74`) cannot identify a saved placement.

Test both schema-2 lines in the [reader matrix](../research/persistence-review.md#reader-examples).
Capture archived project and layer `plugin_data` by owner before typed decode, including projects
with no effects. Retain `plugins`, `plugin_refs`, `plugin_files` and unresolved IDs inertly.
Never reconstruct them from the installed store or relink their paths. Include every saved byte
and asset reference in `Project::same_content` or equivalent checked equality. Change only a
private byte and verify dirty state, undo and autosave. Repeat the same set and expect no edit.

1. Introduce schema 3 in craft-libs and check the header before constructing Project.
   Retain the historic effect-space conversion cutoff at 2. Keep built-in repair in
   `E/session/edit.rs:249,333–378` away from live records. Write schema 3 for projects containing placements, key
   or marker identities, or expression plans. Older schema-2 apps must refuse the new version or unknown variant.
2. Store a distinct placement variant at the ordered `PropGroup` position in `P/props.rs:258`.
   Use the full UID. Put generator ownership on its source, blend on the layer and operator or modifier on its
   group. Store a transition's partner and interval once on the incoming group. Keep expression dependencies with
   the expression, as typed links with instance path, never as names or ordinals.
3. Project the frame's lanes into native Property tracks by stable parameter ID. Edit through
   that projection and persist each lane once. Include both easing sides, mute and indexed labels.
   Keep package and entry IDs, kind version, saved-state version, package version and digest outside editable
   leaves. Store bounded opaque segments, typed links and fallback with this record.
   Preserve unknown segments exactly. Refuse unsafe remaps or unknown outer structures before writing.
4. Placement data is one typed value per placement within `placement.value` (16 MiB).
   Store it as a managed asset. Keep its type, version, asset key, digest and stamp in the frame (D59).
   Named blobs live beside the project in the managed store of the checked writer, in `blob.page` (1 MiB) pages up
   to `blob.bytes` (4 GiB) each, referenced from the record by digest. `data.document` (1 GiB per package per
   project) bounds the total and `placement.records` (16,384) the count. Only commit switches a named reference.
   History and autosave keep the bytes they still refer to. Collect Files copies referenced blobs.
5. Each analysed input carries a host-written source stamp: rendition fingerprint, source range and time map
   (D61). Samples are keyed by source time.

   | Edit | Effect on stored analysis |
   |---|---|
   | Split layer | Copy the placement and share the blob. Each side resolves its own source times |
   | Trim, slip, move, reorder | Keep covered samples at their source times. A newly exposed time is `Missing` |
   | Stretch or time remap | Keep when the entry declares source-keyed data. Otherwise `Stale(StaleReason)` |
   | Relink, reinterpret footage, change an upstream effect or mask | `Stale` with the cause |
   | Clear data, absent blob | `Missing` |
   | Duplicate, precompose, copy and paste | Copy the record and share the blob by digest |

   A Job that commits analysis compares the stamp at commit with the stamp at start. A changed stamp rejects the
   result, whatever else was edited. Unrelated edits do not.
6. Opening resolves data only. Missing, off or changed packages never cause installation, grant restoration or
   execution. A missing effect permits a labeled preview bypass. A generated layer uses a verified bake or marked
   absence. An expression that calls a function of a missing package keeps its plan and shows the last baked value
   with a diagnostic. Block final output with unresolved required content. Preserve unrelated edits, removal and
   explicit host bypass. The Opened event reaches a hook at the first admitted demand of a session (D99).
7. Migrate a copy under the target grant by a pure conversion. Preview dropped keys and remaps.
   Commit once on acceptance. Undo restores the old bytes and pin. A late install cannot silently replace the
   digest.
8. Use one checked writer for `E/cmd/file.rs:107–143`, autosave in `E/settings/session_settings.rs:369`, collect
   in `E/cmd/file_more.rs:429`, Essential templates, background offload and queue snapshots.
   Reject XML duplicate names before insertion in `crates/interchange/src/xml_project.rs`.
   Validate encoding, bounded size, nested references and reread in release too. Preserve the previous destination
   on error.
9. Saved locations (`cx.location(name)`, D64) and the store (`cx.store(Scope::User)`, `cx.store(Scope::Project)`,
   D65) live in the host profile and beside the project. Neither is written into `.ecproj`. `Scope::Library` is
   not offered. The store holds caches within `store.cache` (1 GiB) and indexes within `store.index` (256 MiB),
   both disposable.

## 7. Required changes

Size estimates count handwritten changed lines per item, including the indicated tests.
S <200, M 200–799, L 800–2,499, XL ≥2,500. These are planning estimates.
The kit owns package validation, binding, sessions, the gate, UI painting, compute, checkpoints, diagnostics and
conformance. Keep `crates/plugin-adapter` limited to offer registration and domain conversions. Its files are those
of [adapter.md](../adapter.md) section 12. Its estimate is 250 lines at L0, 1,110 through L1, 2,180 through L2 and
2,450 through L3, under `adapter.lines` (2,500 lines). S2 recomputed desktop L2 with shared helpers and 200
unassigned lines from the 42 seams at about 2,260 lines (X7, paper arithmetic); the two estimates differ in scope.
Use X7 for L2 and this table for L3 until code exists.

### Changes to make once in craft-libs

1. **L · format, ecproj-format, doc.** Add bounded opaque records, schema 3 header inspection, the persisted
   `StableIds` allocator for keys, markers and template instances, and the blob page store.
   Test unknown bytes through read/edit/write and rejection by the schema-2 reader.
2. **M · time, timeline and property bridge.** Supply exact clock, key and choice conversions plus persistent node
   identifiers. Test fractional rates, reversed keys and duplicate labels with distinct IDs.
3. **L · behavior, ui-panels, ui-contract, menu and keymap.** Own dynamic slot identity, placeholders, body restore
   and input origin. Add the import page frame and the full-window `workspace` frame of ui.md section 13.1.
   Test a missing floating panel, focus restoration and one activation after repeated layout.
4. **M · command metadata and automation.** Generate typed exposure flags and origin-preserving dispatch.
   Fail the fixture on a new unclassified command or synthesized approval.
5. **L · frame, gpu, audio and atomic.** Validate signed grids and typed views and stage output sets as one
   `Publication`. Test invalid stride, stale device completion and cancellation after file two. No kit dependency.

### Changes in this app

1. **M · Cargo.toml, crates/plugin-adapter, crates/host, apps/effectcraft* and E/session.**
   Build a per-session offer for each build target and install an immutable generation in every renderer before
   opening projects. Compare desktop, CLI, private profile and web eligibility. A private profile must still
   exercise consent.
2. **M · U/menus, U/panels/home.rs, E/system and settings.**
   Mount the shared Plugins window, file installation, activity, safe mode and missing-entry lookup.
   Install a two-entry package. Enable the pure effect alone, deny the panel, restart offline and verify
   independence.
3. **L · F/lib.rs, F/migrate.rs, E/cmd/effect.rs and U/panels/effect_controls.**
   Replace borrowed process-lifetime specifications with owned descriptors pinned for a job.
   Apply two equal labels by distinct identity. Reload while rendering and prove old descriptors release after
   completion.
4. **L · P/lib.rs, P/props.rs, P/item.rs, E/session/edit.rs and E/cmd/prop.rs.**
   Add placement variants, typed parameter projection, placement data and checked copies. Preserve native keys and
   overrides. Change a locale, reorder choices, duplicate a nested comp and verify every target after undo and
   reopen.
5. **L · E/cmd/file*, E/settings/session_settings.rs, E/background, E/cmd/essential.rs and interchange.**
   Route normal, recovery, XML, worker and template writers through schema checks.
   Inject duplicate fields and a failed write. Verify original bytes, recovery pointer and unknown state.
6. **L · R/pipeline.rs, R/layers.rs, R/color.rs and F/lib.rs.**
   Execute the first graph on a masked 32-bpc layer and propagate errors through all callers.
   Compare the impulse below, an odd tiled crop, two depth barriers and an intentionally omitted tile.
7. **L · R/cache*, R/disk_cache.rs, U/frames.rs and E/background/remote.rs.**
   Invalidate complete, partial and prefix caches by actual reads and grant generation.
   Warm a nested frame, revoke, restart without purge and reject the old image and a late worker reply.
8. **XL · G/effects.rs, G/lib.rs, R/accel.rs, U/frames.rs and X/pipeline.rs.**
   Bridge resident chains, shader and software wgpu execution, storage buffers, draws, display and YUV.
   Force each route and device loss. Compare the output before display and after delivery conversion.
9. **L · E/render_queue.rs, E/output_guard.rs, E/cmd/frame_export.rs, E/cmd/comp_more.rs, U/control.rs, X and CLI.**
   Add admission, staged outputs, publication, receipts and final validation for every branch in §4.
   Revoke between frames before first handoff on each writer. No new file, sidecar or success may appear.
   Repeat after the first move. Reconcile the admitted set and stop later items.
10. **L · R/fx_host.rs, R/pipeline.rs, R/cache.rs, R/frames.rs and F/util.rs.**
    Map bounded temporal reads, anchors, the layer atlas, declared time maps and checkpoint history. Prove reverse
    200% playback, a feedback seek and prefix invalidation. Refuse a cycle and an over-budget preroll.
11. **XL · R/layers.rs, R/three_d, R/fx_host.rs, crates/raster/src/channels3d.rs, crates/model and G.**
    Add scene, auxiliary, mesh and named-output access, adjustment support and projection.
    Compare a masked halo, two lights, velocity units and multipart Cryptomatte IDs on CPU and GPU with one upload
    per plane.
12. **L · P/layer.rs, R/pipeline.rs and R/layers.rs.**
    Wire paired transitions, generators, blend modes, controls entries and nested entries. Test outgoing
    suppression, a third layer, clipped backdrop and a nested built-in effect with a keyed published parameter.
13. **L · R/shapes.rs, R/text.rs, crates/expr and U/panels/timeline.rs.**
    Add vector operators, glyph modifiers, expression functions and bound mode for expression plans.
    Compare ligatures, a repeater and a nested expression cycle with independent expected bounds.
14. **XL · R/audio.rs, F/audio_fx.rs, U/audio.rs and X/encode.rs.**
    Connect inserts to scrub, playback and offline mix, and serve `sound@1` windows to pixel plans. Compare seeked
    and continuous impulses plus latency and tail.
15. **L · E/cmd.rs, E/session/dispatch.rs, E/session/edit.rs, E/doc_state.rs and E/cmd/query.rs.**
    Generate command bindings, paged projections and a single draft transaction for common model, families and app
    commands. Force a bad second parent edge and an indirect file property. Assert no history, event or file read.
16. **L · K/lib.rs, P/settings.rs, E/cmd/key_transform.rs, E/cmd/markers.rs, E/cmd/puppet.rs and E/cmd/prop_groups.rs.**
    Add key and marker identities, list edits, ordered contents and pin children for the motion family.
    Shift 5,000 keys in one step. Reject a list with one repeated id and prove nothing changed.
17. **L · U/dock*, U/panels, U/header.rs, U/menus and U/panels/timeline.rs.**
    Register session surfaces, parameter widgets, lanes, body switches, bound pages and user command buttons.
    Float, hide, replace and revoke with a captured pointer. Verify native recovery by keyboard.
18. **L · U/panels/viewer*, U/panels/effect_controls, E/session/render.rs and E/background.**
    Wire tools, `interact@1` handles, host preview with overrides, the orbit camera, tracking Jobs and evaluated
    geometry. Verify half-scale handles, stale selection and cancellation during solve.
19. **L · E/cmd/file.rs, E/render_queue.rs, E/footage, X and crates/host.**
    Offer import, preview, data, codec and export providers plus event and check hooks, range reads, saved
    locations and stream identities. Test a failing decoder, refused export, save recovery and a cancelled folder
    watch with revoked handles. A check hook gets `hook.check.each` (250 ms) and all checks of one event share
    `hook.check.total` (2 s).
20. **L · E/cmd/essential.rs, P, R and U/panels/properties.rs.**
    Add live objects, fields, charts and typed transfer. Test an imported text rig with an unavailable owner and
    valid baked fallback.
21. **XL · crates/plugin, F/plugin.rs, crates/helper-host, crates/host and desktop startup.**
    Delete ABI 1/2, WAT intake, Rust registration, leaked slots and legacy effect-helper discovery.
    Replace `crates/helper-host/src/lib.rs:137` registration with kit-contained execution for new entries only.
    Separate app-owned hardware media services from arbitrary helper discovery.
    Port temporal, crash, quarantine and retry tests. Old binaries and helper search paths must be inert.
22. **L · E/system/library.rs, E/cmd/effect.rs:35–193, E/menus.rs:1038, settings and automation/confine.rs.**
    Remove Plug-in Library, catalog fetch, folder install, startup scan and load commands together.
    Move offline listing, compatibility, approved previews, update, uninstall and missing lookup to the kit.
    Recheck [pre-install preview and discovery](../research/delivery-review.md#which-old-behavior-needs-a-new-test).
    Keep cutover open while parity is missing. Never run code during inspection.
    Verify management cannot run through MCP, scripts, menu automation or a guest. No network dependency.
23. **XL · E/cmd/scripts.rs, E/scriptui.rs, crates/script, U/panels/scriptui_view.rs and apps/effectcraft*.**
    Remove installed script discovery, restored executable panels, lifecycle scripts and unattended extension
    callbacks. Replace with entries, hooks and host forms. Keep explicit user scripts separate from plugin authority
    and keep document expressions. Reopen a legacy profile. No startup code runs. Compare an explicit user action
    and a denied management call.

Retire displaced paths together with their proved replacements. No parallel loader, old executable migration or
compatibility shell. Run the [audit fixtures](../research/effectcraft-audit.md#seventeen-reference-packages) as new
SDK behaviors, including data-only, denied file inputs and a trapped native helper on a qualified platform.

### Where the revision 2 obligations land

One row per obligation. The port is the adapter seam of [adapter.md](../adapter.md) sections 2 to 5. The module or
type is what carries it in this app. "Change" is the app item above.

| Obligation | Contract | App module or type | Port | Level | Change |
|---|---|---|---|---|---|
| Paged reads (D57) | `query.project::<T>()`, `query.page()`, `Page<T>` | E/cmd/query.rs:216–224; P/props.rs:60,258 | `DocumentPort` | L2 | 15 |
| List edits (D57) | `tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove` | E/cmd/prop.rs:1584,1593; E/cmd/key_transform.rs:156; K/lib.rs:748 | `DocumentPort` over `SnapshotDraft` | L2 | 16 |
| Job units (D58) | `cx.checkpoint(&cursor)`, `cx.cursor::<T>()`, `JobEnd::{Done, DoneWith(report), Partial(result)}` | E/background/jobs.rs:25,120,326 `TaskCtl`, `spawn_task`, `collapse_undo`; E/analysis/job.rs:29 | `DocumentPort`, `ShellHost` | L2 | 15, 18 |
| Placement data and blobs (D59) | `tx.set_placement_data`, `tx.placement_blob`, `cx.data::<T>()`, `cx.blob(name)`, `g.blob(name, range)` | P/props.rs:258 placement record; checked writer E/cmd/file.rs:107–143; E/system/storage.rs for usage | `PlacementHost`, writes through `DocumentPort` | L1 read, L2 write | 4, 5 |
| Own data and own frames (D60) | `common::OwnData`, `common::OwnFrames` | bound input of the placement at R/fx_host.rs:112; E/analysis/frames_key.rs | `PlacementHost`, `MediaHost<M>` | L1 gate, L2 session use | 4, 18 |
| Source stamps (D61) | `cx.data_state()`, `DataState`, commit when the stamp is unchanged | R/reads.rs `FileStamp` replaced by content identity; P/layer.rs:715–725 time map; E/cmd/relink.rs:188; E/footage/footage_reload.rs | `PlacementHost` and input resolution | L1 | 4, 7 |
| Memory (D62) | `memory.declared` (up to 4 GiB), `memory.pool` (¼ of RAM) | R/memory.rs:164 `Accountant` | `Medium` | L1 | 7 |
| Range reads (D63) | `FileRef::read(range)`, `FileError::Changed`, `FileRef::snapshot()` | E/footage/media_browser.rs:40 `Browser`; E/footage/availability.rs:157 | `ShellHost::pick`, kit broker | L2 | 19 |
| Saved locations (D64) | saved `Location`, `cx.location(name)`, `FolderRef::list(page)` | E/output_guard.rs:133 `OutputGuard`; E/footage/media_browser.rs:150 | `ShellHost::pick`, guarded output | L2 | 19 |
| The store (D65) | `cx.store(Scope::{User, Project})`, `.cache()`, `.index()` | R/disk_cache.rs:181 `DiskIndex` eviction; E/system/storage.rs | session; `Medium` for host checkpoints | L2, L1 for checkpoints | 7, 10 |
| Inference (D66) | `inference@1`, `inference.infer(g, &model, inputs)`, `asset.model`, `.craftmodel` | plan node at R/pipeline.rs:1469; pack list beside `Models` at E/analysis/models.rs:51. The app's own `MaskModel` and `ObjectTracker` (crates/segment/src/lib.rs:44,108) stay native and are not exposed | `ProcessorHost<M>`, session | L1 nodes, L2 session | 6, 8 |
| Licences (D68) | `cx.entitlement()`, `.craftlicence` | Plugins window | `AppHost` | L0 | 2 |
| Expressions (D70) | `ExpressionPlan`, `expr.authored()`, `expr.evaluated(time)`, `expr.sample(times)`, `DraftRef`, `expr.function` | crates/expr/src/lib.rs:84,127,233,246; crates/expr/src/rewrite.rs; E/cmd/prop.rs:1605; U/expression_diagnostics.rs | value driver and `ParamBridge` at L1, `DocumentPort` at L2 | L1, L2 | 13, 15 |
| Keys (D71) | `Key { .. }`, `motion.ease_many` | K/lib.rs:24,44,67 `Interp`, `Ease`, `Keyframe`; a new persisted key generation (no type at the pin) | `DocumentPort` | L2 | 16 |
| Contents, path and text keys (D71) | ordered `contents`, contour and text values | P/props.rs:171 `GroupKind`; E/cmd/layer.rs:216; K/value.rs:8; K/text_doc.rs:418 | `DocumentPort` | L2 | 16 |
| Markers (D71, D98) | marker id, protected range | P/settings.rs:275 `Marker`; E/cmd/markers.rs:357 | `DocumentPort` | L2 | 16 |
| Pins (D71) | pin group with pins as children | E/cmd/puppet.rs:152–856 | `DocumentPort` | L2 | 16 |
| Controls entry (D71) | `raster.effect` whose `plan` returns `g.passthrough()` | descriptor walk at R/pipeline.rs:788–820 | `ProcessorHost<M>`, `ParamBridge` | L1 | 12 |
| Fragments (D71) | `tx.apply_fragment(fragment, remap)` | E/cmd/anim_presets.rs:202; E/cmd/edit.rs:359,412 | `DocumentPort` | L2 | 15 |
| Relink and deep copy (D71) | `tx.relink`, `tx.duplicate_tree(roots, CopyMode) -> IdMap` | E/cmd/relink.rs:188; E/cmd/project_items.rs:282; P/essential.rs:795 | `DocumentPort` | L2 | 15 |
| Template slots (D71, D98) | `motion.expose(property, slot)` | P/essential.rs:26,36 `EssentialGraphics`, `EgControl` | `DocumentPort` | L2 | 20 |
| Render queue (D72) | `doc.motion()?.queue()`, `tx.enqueue(RenderRequest)`, `RenderNotice` | P/render_queue.rs:1560 `RenderQueueItem`; E/cmd/render_queue.rs:1237; E/render_queue.rs:181,698,854 | `DocumentPort`, `OutputHost` | L2 | 9, 15 |
| Joined output and stream identity (D72) | exporter input `Streams`, result `MuxPlan` | E/render_queue.rs:110 `Exporter`; X/pipeline.rs:597; X/encode.rs:104,336; P/footage.rs:201 | `OutputHost` | L2 | 9, 19 |
| Sound in pixel plans (D72, X-063) | `sound@1`, `sound.sound(g, source, window)` | R/fx_host.rs:100 `audio` | `ProcessorHost<M>` | L1 | 14 |
| Publication (D76) | `Publication`, `Receipt`, `const PUBLISH: Publish` | E/output_guard.rs:133,895–900; E/render_queue.rs:90 `ExportResult`, :945 | every `Guarded` sink | L1 | 9 |
| Pixels in and out (D77) | `RasterSource`, `cx.render(graph)`, `cx.raster_writer(size, layout)` | E/session/render.rs:10,110; E/cmd/frame_export.rs:45 | raster driver, `DocumentPort` | L2 | 9, 18 |
| Bound pages (D78, D102) | `cx.open_page(page, Bind::Draft(draft.id()))`, `Bind::Placement(id)` | U/panels/dialogs.rs:846; craft-libs `workspace` frame; E/session/edit.rs:52 | `ShellHost`, `DocumentPort` | L2 | 17 |
| Host preview (D78, D104) | `ui.preview(&Preview { source, overrides, region, scale })` | E/session/render.rs:110; P/essential.rs:736 `with_overrides`; U/frames.rs:2097 | `ShellHost`, preview render path | L2 | 18 |
| 3D in pages (D78) | `view3d@1`, `.orbit()` | R/three_d/camera.rs; R/fx_host.rs:35–58; U/panels/viewer/tools.rs:32 | `ShellHost` | L2 | 18 |
| Render on request (D79) | `cx.pixels(target, RenderSpec { .. })`, `cx.stats(target, StatSpec)` | E/session/render.rs:110; crates/expr/src/sample.rs:124 | `MediaHost<M>` | L2 | 18 |
| New inputs (D80) | `Coverage::Mask`, `input::Source::PreEffect`, `IdMatte` | R/masks.rs; R/pipeline.rs:1469; crates/raster/src/channels3d.rs:33 | `ProcessorHost<M>`, `Medium`, `ParamBridge` | L1 | 11 |
| Tool additions (D81) | `PointerEvent::Hover`, `Hit { part }` | U/panels/viewer/tools.rs:81; U/panels/viewer_overlays.rs:190 | `ShellHost` | L2 | 18 |
| Anchors, atlas, time map (D82) | `temporal.anchor(g, input, time)`, `Op::LayerAtlas`, declared `time_map` | R/fx_host.rs:70,112; R/frames.rs:82,136; P/layer.rs:715–725 | `TemporalHost<M>`, `Medium` | L1 | 10 |
| Whole-clip analysis (D82) | a Job pages the bound clip in order under `common::OwnFrames` | E/analysis/frames_key.rs; E/background/jobs.rs:120 | `MediaHost<M>` | L2 | 18 |
| GPU simulation (D83) | `Op::Sort`, `Op::Bin`, `Op::Scan`, `feedback@1` history, store checkpoints | G/context.rs:114; G/effects.rs:109; R/cache.rs:778; F/util.rs:662–760 retired | compute driver, `TemporalHost<M>` | L1 | 8, 10 |
| Meshes (D83) | `asset.mesh`, timed sequences | crates/model/src/lib.rs:320,534 `Mesh`, `Model`; E/cmd/model3d.rs:426 | `AppHost` catalog, `Medium` | L0 install, L1 read | 11 |
| Nesting (D84) | `Op::Entry`, `Published` | revisioned F/lib.rs:741 subset; P/props.rs:258 | `ProcessorHost<M>`, `ParamBridge`, `PlacementHost` | L1 | 12 |
| Fonts (D91) | `cx.fonts()`, `asset.font` | E/fonts.rs:3–76 | session service | L2, L0 for the asset | 19 |
| Layouts (D93) | `Layout::Rgba32f` only | crates/raster/src/lib.rs:34–52 | `Medium` | L1 | 6 |
| Small operations (D98) | user button with arguments, `app.effectcraft.viewer.seek`, protected ranges, woven rows, light and material reads | U/header.rs:62; E/cmd/time.rs; P/settings.rs:275; R/frames.rs:9; R/three_d/light.rs | `ShellHost`, `CommandHost`, `DocumentPort` | L2 | 15, 17 |
| Placement editor (D78, D102) | `Bind::Placement(id)`, `cx.bound()`, host stale badge from `cx.data_state()` | U/panels/effect_controls/panel.rs (generated controls); U/panels/effect_controls/viewer.rs (viewer handles); E/session/edit.rs (one draft, one publication) | `ShellHost`, `ParamBridge`, `DocumentPort` | L2 | 17 |
| Withheld inputs (X39) | refuse `scene@1` and `geometry@1` at binding | R/fx_host.rs (the only place a plan input is resolved) | `ProcessorHost<M>` | L1 refusal | 11 |
| Offers (D95, D105) | `offers/effectcraft.desktop.json`, `offers/effectcraft.web.json` | new adapter module, not at the pin; the old crates/plugin is deleted by change 21 | `AppHost::offer` | L0 | 1 |

## 8. Reference plugins

Use the [per-ID checks](../needs/checks/effectcraft-workflows.md), [100 workflows](../../redesign/apps/effectcraft.tsv), [paired refusals](../../redesign/pair/ec.tsv) and
[earlier scorecard](../../AE-PLUGINS.md). These are independent implementations of the named workflows.
The Keylight comparison shares EC035's row. Product names do not imply binary support or identical algorithms.

Document columns name the highest needed level. A dash means no document API.
Access shorthand is R = `document.read`, E = `document.edit`, M = `media.read`, F = `files`,
P = `document.propose`, T = `transfer`, OD = `common::OwnData`, OF = `common::OwnFrames`. Scope R to selection
unless the operation crosses the graph. Access listed together is split across entries. Processors receive only
host-resolved inputs. “Session” and “job” denote control work without a pixel pass.

| ID and workflow | Kinds and extensions | Compute by part | Document | Access | Attachment target or limit |
|---|---|---|---|---|---|
| EC001 Sapphire finishing pack | raster.effect, raster.transition, asset.preset | graph glow, shader distortion, graph two-input blend | — | none | L1 |
| EC002 Sapphire Effect builder | ui.page (workspace), raster.effect, nest@1 | workspace edits a branched `Op::Entry` graph with animated published lanes | — | OD | L2 |
| EC003 Sapphire Transition builder | ui.page (workspace), raster.transition, nest@1 | one effect branch per endpoint, parent mixes by progress | — | OD | L2 |
| EC004 Sapphire LensFlare designer | ui.page (workspace), raster.effect, interact@1 | page bound to placement, flare centre as an own keyed parameter with an `interact@1` handle. Following a scene light by identity is not possible | — | OD R | L2 · scene and geometry reads withheld (X39) |
| EC006 Sapphire Glow | raster.effect | graph threshold, convolution and composite | — | none | L1 |
| EC008 Sapphire Feedback | raster.effect, feedback@1 or temporal@1 | unmasked recursive state or bounded source trail as [separate recipes](../needs/checks/motion-contract.md#temporal-history) | — | none | L1 |
| EC014 Sapphire DissolveGlow | raster.transition | graph glow and progress blend | — | none | L1 |
| EC024 Mocha subject masking | tool.pointer, job, command, inference@1 | qualified Job needs propagation across frames, editable spline fitting and keys. A still-image mask alone loses tracking | image | OF OD E | L2 |
| EC025 Continuum repair and particles | raster.effect, raster.generator, raster.transition, gpu-compute@1, layers@1 | graph key, sorted and binned simulation, shader sprites | — | M | L1 |
| EC026 Mocha Pro | ui.page (workspace), tool.pointer, job, command, raster.effect | graph pyramid, kernel planar solve into a placement blob, session corner pins | motion, vector | OF OD E | L2 |
| EC028 Silhouette | ui.page (workspace), tool.pointer, raster.effect, nest@1 | session node canvas, kernel strokes, graph key | image | OF OD E | L2 |
| EC029 SynthEyes | job, command | kernel feature solve, session camera creation | scene | R M E, F for file route | L2 |
| EC030 CrumplePop | audio.effect | `craft::dsp` transform and suppression inside the instance | — | none | L1 |
| EC031 Trapcode Particular and Trapcode Form | raster.generator, raster.effect, ui.page (workspace), feedback@1, gpu-compute@1, draw@1, temporal@1, layers@1, sound@1, asset.mesh | sorted and binned particle state, layer atlas sprites, sound window, instanced draws | — | R M F OD | L1, designer at L2 · scene and geometry reads withheld (X39) |
| EC032 Red Giant Universe | raster.effect, raster.generator, raster.transition | shader stylization, graph transition | — | none | L1 |
| EC033 Magic Bullet Looks | ui.page (workspace), raster.effect, nest@1 | graph grade with display preview, no private scopes | — | OD | L2 |
| EC034 Supercomp | raster.effect, layers@1 | graph layer light wrap and edge mix | — | M | L1 |
| EC035 Primatte and Keylight-class keyers | raster.effect, outputs@1, tool.pointer, job | host color pick or classified samples, graph screen difference, kernel spill and matte | — | OF OD for samples | L1, classified strokes at L2 |
| EC039 Redshift passes | io.importer, raster.effect, aux-channels@1 | kernel EXR unpack, graph composite | image | F E | Partial · no external renderer |
| EC041 Element 3D | raster.generator, ui.page (workspace), asset.mesh, io.importer, draw@1, outputs@1, view3d@1 | mesh from the asset or a placement blob, shader instanced depth and screen-space occlusion | — | OD R F | L2 · scene and geometry reads withheld (X39) |
| EC042 Optical Flares | ui.page (workspace), raster.effect, interact@1, layers@1 | page bound to the placement, shader occlusion and lens | — | OD R M | L2 · scene and geometry reads withheld (X39) |
| EC043 Saber | raster.effect | kernel distances from the bound alpha or a raster mask, graph glow. Path order and glyph outlines are not available | — | none | L1 · path reads withheld (X39) |
| EC044 FX Console | ui.panel, command | session search, host snapshot | app commands | R E M F | L2 |
| EC047 Twixtor | raster.effect, temporal@1, interact@1 | declared time map, graph flow and warp, guide handles | — | none | L1, guides at L2 |
| EC048 RSMB | raster.effect, temporal@1 | graph motion estimation and integration | — | none | L1 |
| EC053 Plexus | raster.generator, ui.page (workspace), gpu-compute@1, draw@1, temporal@1, asset.mesh | binned adjacency, shader facets, editable object data | — | OD R F | L1, object editor at L2 · scene and geometry reads withheld (X39) |
| EC054 Stardust | ui.page (workspace), raster.generator, feedback@1, gpu-compute@1, draw@1, layers@1, asset.mesh | session graph design, sorted state, shader draws | — | OD R M F | L2 · scene and geometry reads withheld (X39) |
| EC055 Deep Glow | raster.effect | graph multiscale blur and tone, shader dirt | — | none | L1 |
| EC058 Lenscare | raster.effect, aux-channels@1 | graph depth sampling, shader aperture | — | none | L1 |
| EC059 Neat Video | raster.effect, job, ui.page (dialog), temporal@1, gpu-compute@1 | Job reads the bound clip with `cx.media().frames(&input, range)` under `common::OwnFrames` and writes the noise profile with `tx.set_placement_data` under `common::OwnData` (X-071); page with host preview; graph temporal denoise. No `media.read`, no other layer | — | OF OD | L2 |
| EC063 ProEXR Cryptomatte | raster.effect, aux-channels@1, outputs@1 | `IdMatte` parameter with the host picker, kernel bit match, graph matte | — | none | L1 |
| EC064 Lockdown | tool.pointer, job, raster.effect, layers@1 | kernel tracking mesh into a placement blob, shader pinned warp | motion, vector | OF OD M, E for pins | L2 |
| EC065 Newton | job, command | kernel rigid-body solve, session key bake by list edits | motion | R E | L2 |
| EC069 Duik | command, ui.panel, expr.function, motion.modifier, tool.pointer, preview@1 | session rig and controllers on draft targets, pure IK function, sampled bake | motion | R E | L2 |
| EC070 Rubberhose | vector.generator, command, expr.function | kernel bend geometry, session controllers, path-key bake | motion, vector | R E | L2 |
| EC071 Overlord | command, asset.source | session typed transfer and mapping | text, vector | T E | L3 |
| EC075 Motion Studio | ui.panel, command | session align, anchor, nulls, keys and eases by list edits | motion | R E | L2 |
| EC083 Bodymovin | command or Job with a picked writer | read supported shapes and keys, report unsupported expressions | motion, vector | R F | Partial · no timed vector stream for the exporter |
| EC087 Templater | data.connector, job, command, batch@1 | session parse rows, one `tx.enqueue` per row, scoped file outcomes by run stamp and output | motion | R E F | L2 |
| EC095 PreFlight | doc.checker, hook.check | session dependency checks and proposed fixes | common model | R P | L2 |
| EC099 Animation Composer | asset.template, ui.panel, command | packaged `ImageHandle::asset` thumbnails, reviewed `tx.apply_fragment` with a remap | motion | R E | L2 |

### All 100 cases

The earlier attachment estimate counted each EC suffix of the [EC inventory](../../redesign/apps/effectcraft.tsv)
at its first proposed level: L1 39, L2 49, L3 1, Partial 10, Blocked 1. It read 89 of 100 as attachable. That
estimate is withdrawn. It credited `scene@1` and `geometry@1`, which are withheld (X39), and it had no null outcome
for any row (X38).

The binding count is the installed join [joins/effectcraft.tsv](../plan/joins/effectcraft.tsv), rewritten by F1
with a `null:` outcome in every unblocked row and 74 `missing:` operations in 50 rows. It uses the AE inventory of
[AE-PLUGINS.md](../../AE-PLUGINS.md), not the EC inventory, so the two lists overlap but are not the same 100.
Paper verdicts only. Nothing is built.

| Result after revision 2 | Count | Join rows | Rule |
|---|---:|---|---|
| Buildable | 41 | AE003, 005–012, 025, 029–031, 033–036, 039, 041, 043, 047–049, 052, 055, 057, 058, 060–063, 066, 068, 070, 071, 074, 079, 087, 093, 095, 100 | `paper`: every operation is defined in a shared chapter and none is withheld. Covers the sampled workflow only |
| Buildable with a stated loss | 54 | 45 rows with a `missing:` operation; 9 conditional rows (AE013–015, 037, 059, 064, 084, 096, 097) | `partial` |
| Blocked | 5 | AE083 (user programs, D94, O4), AE088, AE089, AE091 (network, D67), AE098 (guest process allocation) | `blocked` |

Buildable falls from 89 to 41, 48 rows or 53.9% of the earlier claim. The largest causes are live camera and light
reads (12 rows), sampled masks and glyphs (11) and bounded user programs (7)
([F1](../plan/work/F1-acceptance.md#recurring-missing-operations)). A `paper` row in the join covers the sampled
workflow. The product verdicts below can be stricter for the same product: Joysticks 'n Sliders (AE055), Ray Dynamic
Color (AE061), True Comp Duplicator (AE063), Font Manager (AE071), Bodymovin (AE093) and AfterCodecs (AE095) are
`paper` in the join and keep a stated loss as products.

EC039, 040 and 062 can exchange scenes or passes and render a subset locally. EC076 and 077 get user command buttons
with saved arguments (D98); installed scripts are excluded. EC088–090, 092 and 098 can enqueue rows and observe
stamped notices; start needs the user's confirmation or a reviewed `batch@1` run. EC097 needs a remote farm and
stays refused (D67).

### Checked product rows after revision 2

The needs studies checked 56 product rows against the design: 28 render products
([check](../needs/checks/ae-render.md)) and 28 session products ([check](../needs/checks/ae-session.md)).
A row moves here only where a named contract in a shared chapter now backs it. These are design verdicts. No row
has been built or run. The session verdicts also depend on §3.1 shipping as written, because the census in §3.5
shows the shared decisions alone do not supply the projection.

| Study | Rows | Buildable | Buildable with a stated loss | Blocked |
|---|---:|---:|---:|---:|
| Render, after the check | 28 | 13 | 13 | 2 |
| Render, after D130 review | 28 | 12 | 16 | 0 |
| Render, pass 20 | 28 | 11 | 17 | 0 |
| Session, after the check | 28 | 0 | 18 | 10 |
| Session, after D130 review | 28 | 6 | 17 | 5 |
| Session, pass 20 | 28 | 5 | 18 | 5 |
| Render, RV2 against the F1 join | 28 | 11 | 17 | 0 |
| Session, RV2 against the F1 join | 28 | 5 | 18 | 5 |

RV2 checked every buildable product row against the F1 join. Fourteen of the 16 map to a `paper` join row:
P08 AE003, P10 AE029, P12 AE039, P16 AE009, P19 AE025, P20 AE011, P23 AE008, P24 AE034, P25 AE049, session 5
AE057, 6 AE058, 7 AE060, 12 AE062 and 26 AE074. P15 (the Keylight comparison) and P22 (Cryptomatte) have no join
row; they stay buildable on `outputs@1` and `IdMatte` (D80, `sdk.md`) but are unverified by a null outcome. No
loss or blocked row moved: each still names a withheld input, a `missing:` operation or D67. The product counts
therefore stand at 16 buildable, 35 with a stated loss and 5 blocked of 56. Under X1's narrow first SDK (owner
pending) only rows that need `raster.effect` with no extension and no session family could ship first; by this
plan's reading that is P10 and P24 (hypothesis, not checked against the D1 stub).

Both tables start with the independent check. The After column supersedes the intervening grades.
For the [twelve scene and geometry cases](../needs/checks/effectcraft-workflows.md#bindings-that-still-need-evidence),
require a raster binding before crediting that part. P10 and P12 retain the check's 4K scope.
For larger grids check cumulative [device work](../research/performance-review.md) independently of
resident memory. Tiling does not reset `device.texels`. P13 explicitly tests a wider 8K window.

| Row | Before | After | Decision and contract | Loss that remains |
|---|---|---|---|---|
| P01 Particular (EC031) | Loss | Loss | D82 atlas, D83 sorted and binned simulation | 32 atlas times, 1,048,576 instances per draw and linear substeps. Missing sampled scene and emitter projection |
| P02 Form (EC031) | Loss | Loss | D83 mesh sequences, D82 atlas, D72 sound | A supplied model and audio can drive the grid. No live camera or layer contour projection |
| P03 Element 3D (EC041) | Loss | Loss | D78 viewer, D83 mesh, D59 blobs | No sampled scene projection or ray-traced shadows. Eight texture bindings require atlasing |
| P04 Optical Flares (EC042) | Buildable | Loss | Bound occlusion layer and interactive centre | No complete identified light set at the shutter sample. Switching the first light must not rebind the flare |
| P05 Saber (EC043) | Buildable | Loss | Endpoint handles, distance field and glow | No live shaped glyph or mask contours. An alpha edge cannot recover path order |
| P06 Sapphire (EC001–003) | Loss | Loss | D129 [worked graph](../needs/checks/motion-contract.md#building-one-effect), animated lane and transition | Image children cannot independently request times, carry feedback state or return extra outputs. Parent history is separate |
| P07 Continuum (EC025) | Loss | Loss | D83 | Same simulation limits as P01. Learned tools need the package's own models |
| P08 Universe (EC032) | Buildable | Buildable | Separate shader effect, generator and paired transition with keyed mix | — |
| P09 Looks (EC033) | Buildable | Loss | D129 image graph and workspace preview | No scopes over an unpublished grade. D119 excludes a guest tap of a private draft |
| P10 Deep Glow 2 (EC055) | Buildable | Buildable | D62 tiled multiscale convolution, composite and dirt input | — |
| P11 Twixtor (EC047) | Loss | Loss | D82 declared time map and anchors | Embedded sound does not follow the retime. Learned mode needs an admitted model |
| P12 RSMB (EC048) | Buildable | Buildable | D62 tiled flow and bounded shutter integration with displacement halo | — |
| P13 Neat Video (EC059) | Loss | Loss | D60 profile and bounded five-frame processing | Nine 8K frames already exceed one device step at one read per pixel. No complete wider-window plan |
| P14 Mocha Pro (EC026) | Loss | Loss | D58 units, D59 blobs, D61 stamps, D78 workspace, D82 whole-clip Job | Four anchors beyond the live window. Bake longer removals in a Job |
| P15 Keylight comparison (EC035) | Buildable | Buildable | Host screen picker, despill, fractional diagnostic matte via outputs | — |
| P16 Primatte (EC035) | Buildable | Buildable | D60 bound input and placement data, classified strokes and histogram at L2 as below | — |
| P17 Plexus (EC053) | Loss | Loss | D83 binning, D129 published parameters | Missing transformed mask, text and camera reads at each shutter sample |
| P18 Stardust (EC054) | Loss | Loss | D83 store checkpoints | Missing scene reads, no volumes larger than `device.array` and no volume file import (D22) |
| P19 Newton 4 (EC065) | Buildable | Buildable | Job solves rigid bodies, command bakes typed keys in one draft | — |
| P20 Lockdown (EC064) | Loss | Buildable | D58 tracking units, D59 mesh pages, D61 stamps, bound artwork | — |
| P21 Depth Scanner 2 | Blocked | Loss | D66 inference, D82 whole-clip Job, D59 | Only a model that fits `craft-nn-1` and `model.pack` (4 GiB). No vendor weights |
| P22 Cryptomatte (EC063) | Loss | Buildable | D80 `IdMatte` and bit-exact matching on the selected channel | — |
| P23 Lens Distortion Matcher (EC038) | Buildable | Buildable | D60 calibration Job, stamped fit and inverse warp | — |
| P24 FilmConvert (EC060) | Buildable | Buildable | Camera and film tables, seeded grain and convolution for halation | — |
| P25 Data Glitch (EC067) | Buildable | Buildable | Seeded block offsets and bounded temporal frame reads | — |
| P26 Neural Enhancement | Blocked | Loss | D66, D77 raster writer and asset adoption | Enlarged output is a Job pre-render. No live grid change. Own model only |
| P27 AutoFill 2 | Loss | Loss | D83 propagation, D62 admission | No live mask bridge paths. On disconnected letters a speed map alone cannot specify a hidden bridge |
| P28 3D Stroke | Buildable | Loss | Draw and shade a supplied curve | No sampled ordered mask curves with the matching camera |

For P16 capture the input identity, tick and revision with the pointer stroke. A bound Job reads that
original input under OF and commits the ordered samples and correction class under OD in one step.
Undo just the last foreground correction. Cancel or change the input before commit and retain the prior
classifier. An automatic fit uses a distribution over the same input. Never train from the preview.

Session rows. Numbers are the check's sheet numbers.

| Row | Before | After | Decision and contract | Loss or block that remains |
|---|---|---|---|---|
| 1 Duik (EC069) | Blocked | Loss | D70 draft targets and sampling; D71 | Rigs use bound-mode expressions only. No script execution |
| 2 RubberHose (EC070) | Loss | Loss | D70; D71 path keys, pins | Unbake restores only rigs baked through the family |
| 3 Joysticks 'n Sliders | Blocked | Loss | D70 authored inputs | Unbind restores the stored extremes only |
| 4 Limber | Loss | Loss | D71 pins and contents | Pin fields follow the native pin group |
| 5 Flow | Loss | Buildable | D127 convert normalized handles to per-segment speeds and apply `ease_many` | — |
| 6 EaseCopy (EC074) | Loss | Buildable | D127 [facing sides and full-record value edits](../needs/checks/motion-contract.md#editing-keys) | — |
| 7 Rift | Loss | Buildable | D57 `tx.set_many`; D71 `tx.keys_shift`, markers | — |
| 8 Motion (EC075) | Loss | Loss | D57; D71 | No download of tools (D67) |
| 9 KBar (EC077) | Loss | Loss | D98 user button | No script buttons (D94) |
| 10 Expressionist and iExpressions | Blocked | Loss | D70 | The native expression field is not replaceable. Plans written by a plugin use bound mode |
| 11 Ray Dynamic Color | Blocked | Loss | D70; D71 controls entry | No palette sync between projects without a user action |
| 12 Explode Shape Layers | Loss | Buildable | D71 ordered contents, move the complete operator group with `tx.move_to` and preserve its transform | — |
| 13 True Comp Duplicator | Loss | Loss | D71 deep copy with shared children, depth limit and typed expression remap | §3.2 rejects name-only references. Two equal names cannot establish which controller the copy should use |
| 14 Project cleaners | Loss | Loss | D57; D63; D64 | Name-only references inside native expressions are not traced |
| 15 Animation Composer (EC099) | Loss | Loss | D71 `tx.apply_fragment` and packaged thumbnails | No live template render or online acquisition (D67) |
| 16 Font tools | Loss | Loss | D91 `cx.fonts()`, `asset.font` | No system-wide font activation |
| 17 Overlord (EC071) | Blocked | Blocked | — | Live push needs a local service, refused by D67 |
| 18 AEUX file route | Loss | Loss | D57; D71 | File route only; the companion exporter runs in another vendor's app |
| 19 Bodymovin (EC083) | Loss | Loss | Read supported motion fields in a scoped session and stage a local file | No exporter input carrying ordered editable paths and keys over time. No upload or hosted preview (D67) |
| 20 AfterCodecs | Loss | Loss | D72 `Streams`, `MuxPlan`; D63 | No hardware encoder access from a plugin |
| 21 GifGun (EC068) | Loss | Loss | D72 enqueue and staged exporter | One-click unattended repeat needs a reviewed batch or fresh confirmation. File reveal stays with the host receipt |
| 22 Templater and Bot (EC087) | Loss | Loss | D72; `batch@1` | No network data sources and no unattended daemon |
| 23 Template authoring | Blocked | Loss | D71 `motion.expose`; D98 protected ranges | A consumer app needs compatible offers. No third-party template format |
| 24 Automation Blocks | Blocked | Blocked | — | Needs user scripts; `scripts@1` is not offered (D94, O4) |
| 25 Background render managers | Blocked | Blocked | — | Queue access grants no worker control (D72) |
| 26 Subtitles | Loss | Buildable | D71 held styled text keys including blank intervals, markers | — |
| 27 Frame.io | Blocked | Blocked | — | Needs network (D67) |
| 28 AI assistance | Blocked | Blocked | — | Needs a network service (D67) |

### Recommended inventory additions

The inventories under `docs/redesign/` are not edited here. These rows come from
[needs/GAPS.md](../needs/GAPS.md) section 6.

| Add or change | Rows | Why |
|---|---|---|
| Add (render) | AutoFill 2; Trapcode 3D Stroke; Depth Scanner 2 with a second temporal model fixture; a detail-preserving upscale row | Checked products with no inventory row |
| Change (render) | Split EC031 into Particular and Form; split EC035 into the color-picker keyer and the trained keyer; expand EC047 and EC048 | One row hides two different contracts |
| Keep as history (render) | EC057; EC027 as the bundled baseline | Not current products |
| Add (session) | EC101 Limber 2; EC102 Flow; EC103 AEUX; EC104 Explode Shape Layers 3; EC105 True Comp Duplicator; EC106 Rift; EC107 AfterCodecs; EC108 Font Manager; EC109 Motion Graphics Template authoring; EC110 project cleaners; EC111 Frame.io V4 panel; EC112 AI-assist panels; EC113 subtitle import and export; EC114 Ray Dynamic Color; EC115 AEJuice Pack Manager | Checked products with no inventory row |
| Flag (session) | The EC075 split is unsupported; MoBar and Kease were not torn down | The check could not confirm them |

## 9. First work packages

Section 9 was "First five plugins to prove". The five plugins remain as the proofs of packages 2, 5, 6, 10 and 11.
Complete packages 1–4 in order for the FilmCraft handoff. The later packages use the
[rollout dependencies](../roadmap.md#other-work-in-the-first-hosts). Each closes only on
its own proof. AniCraft can reuse the qualified kit pieces after the text pair.

Before package 1, qualify the schema and placement reader from package 4 against [persistence §14](../persistence.md).
Round-trip opaque records through every writer, including templates and recovery, and prove the old reader refuses
new files. Before the first save in package 2, enable the typed placement writer for that tested envelope. Package
4 completes blob and source-stamp support. Keep packages 2–4 private until [both hosts and the target](../roadmap.md#first-dependency-graph) qualify.

**Order against the plan (RV2).** The first proof is the [writer path](../plan/work/N2-writer-path.md): native
EffectCraft Render Queue to numbered float RGBA OpenEXR, then FilmCraft Program export to an independently decoded
ProRes MOV, gates E0–E8 then F0–F5. Packages 1–4 below are the EffectCraft half of E0–E8. Three facts bound them.
The dependency half of Base is resolved for both pins ([LEAD-base-resolution](../plan/work/LEAD-base-resolution.md)),
but neither lock contains the kit. The clean kit pin `7c9c70be34e1` holds only `crates/ext-core` and
`crates/ext-store`, so E1 (`craft-ext pack`) and every L1 package wait for the API 4 kit profile of D1
(`raster.effect`, `asset.preset`, pure `text.checker`). And the desktop L2 adapter is about 2,260 handwritten lines
against `adapter.lines` (2,500) (X7, paper arithmetic),
counted apart from domain changes, deletions and tests; package 13's deletions do not buy adapter room. A file
install lands off and no test path may enable it without the consent route (X46). The recount in §8 does not change
this order, because the coverage glow of package 2 is a `paper` join row (AE029 Deep Glow class), but it changes
what the order proves: the first proof qualifies one of 41 buildable join rows, not 89.

1. **Offer and install (L0).** `AppHost::offer` writes `offers/effectcraft.desktop.json` from §2. Mount the
   Plugins window. Exercise the [migration](../migration.md) blur fixture as an inert install smoke test.
   *Proof:* account for every withheld row. Install off. Enable a supported code-free preset by a
   verified action. The effect stays unavailable at L0. Restart offline and check both states.
2. **First graph on a layer (L1).** `ParamBridge`, `Medium` and `ProcessorHost` for `raster.effect` on a masked
   32-bpc layer, change items 3, 4 and 6. Enable the pure effect separately in an isolated L1
   candidate. Test the EC006 coverage fixture in distinct graph and custom
   entries. Keep the full Lumen Glow port separate. Prove the [draft gate](../roadmap.md#first-dependency-graph) before editing.
   Use the [paired reference](../../redesign/pair/README.md) with threshold 1 and a one-delivered-sample box
   radius. *Proof:* at strength 0.5 a transparent surround and center (10,0,0,1) yield center (10.5,0,0,1) and
   neighbor (0.5,0,0,0.5). Key strength, undo, save, reopen, disable and compare a warm cache with cold output.
3. **Every route and every sink (L1).** The route table of §4 and `Guarded` sinks with `Publication`: change items
   7 and 9 plus the display, conversion and routing parts of item 8. Use the [paired CPU paths](../roadmap.md#what-the-video-comparison-must-show).
   Qualify resident plugin graphs, shaders and draws separately after E8. *Proof:* break one tile
   deliberately and detect the fault in viewer, CLI, still and queue. Revoke between frames
   before broker handoff. No destination, sidecar or stale success appears. After handoff run
   the [recovery cases](../roadmap.md#cases-the-caller-must-exercise) even if no file has moved.
   Exercise `X/pipeline.rs:889–944` separately with a progressive 8-bit sentinel at matching dimensions,
   no crop, resize or deferred work. Require actual direct YUV dispatch and forced decline. An HDR frame
   skips this path. Reject old frames left by `X/lib.rs:388` skip-existing behavior.
4. **Placement record, data and stamps (L1).** Schema 3, the placement variant, placement data, blobs and source
   stamps: craft-libs item 1 and change items 4 and 5. *Proof:* unknown bytes survive read, edit and write and the
   schema-2 reader refuses the file. A blob written in `blob.page` pages reads back by range. Split, trim, stretch
   and relink give the states of the table in §6 item 5. After packages 1–4 pass the complete E8
   exercise, freeze the [handoff](../roadmap.md#what-the-video-comparison-must-show) for FilmCraft.
5. **Time and state (L1).** `temporal@1`, anchors, `Op::LayerAtlas`, declared time maps and `feedback@1` with
   store checkpoints: change item 10. Use [EC008](../needs/checks/motion-contract.md#temporal-history).
   Compare cold seek, sequential play and parallel export at frames 15 and 16. Require the two recipes to diverge at 16. Change a hold key at frame five. The prefix is reused and
   the suffix rebuilt, also at negative stretch. A plan at frame 900 reads an anchor at frame 0. A 32-time atlas
   shares repeated reads without bypassing the sample budget.
6. **Simulation, draws and sound (L1).** `gpu-compute@1` with `Op::Sort`, `Op::Bin` and `Op::Scan`, `draw@1`,
   `sound@1` and `asset.mesh`: change items 8, 11 and 14. Plugin: Particle field, EC031, with private lights only.
   *Proof:* checkpointed motion, two lights authored as the entry's own keyed parameters, occlusion and instancing
   agree across cold seeks, reverse playback and a software device. A sound window drives emission identically in
   viewer and export. An out-of-budget render is refused before allocation. A plan that asks for `scene@1` or
   `geometry@1` is refused at binding (X39) and renders nothing.
7. **Nesting and controls (L1 render, L2 editor).** `Op::Entry`, `Published` and the controls entry: change item 12. *Proof:* a
   builder entry nests a host built-in blur and a same-package glow. A published parameter keys, saves and reopens.
   A fifth nesting level is refused. Test [both branches, the shared lane, the transition and replay](../needs/checks/motion-contract.md#building-one-effect).
   Key a control read by a downstream rig. Require the dependent result to change on edit
   and return on undo. Trace planning and parameter reads with zero pixel dispatches or
   transfers attributable to the controls entry.
8. **Document reads and list edits (L2).** `DocumentPort` over `SnapshotDraft`, paged projections and list edits:
   change items 15 and 16. *Proof:* a 10,000-key property takes at least 20 pages under `query.page.handles`. Shifting 5,000 keys is one
   step and one undo. A list with one bad row reports its index and changes nothing. Key ids survive retime, undo,
   save and reopen.
9. **Motion family and expressions (L2).** §3.2 and §3.3: change items 13, 15 and 16. *Proof:* the four acceptance
   cases of the session check. One draft creates two controls and a bone and binds an IK expression to the new
   targets. The authored and evaluated reads differ at one tick, and bake then unbake restores the original keys. A
   two-effect fragment fits two layer spans with separate remaps. A user button runs a trusted command with saved
   arguments. An ease-only copy preserves values, untouched sides and spatial tangents. Test a separate
   full-record edit for interpolation, continuity, spatial tangents and roving after the native solve.
10. **Jobs, own frames and blobs (L2).** Job units, `common::OwnFrames`, `common::OwnData` and commit by stamp:
    change item 18. Plugin: Planar pin, EC026. *Proof:* solve a known track from the bound clip with no
    `media.read` grant. Write the result as a blob and return cubic masks and corner keys through the apply
    command. Delete or relink the source before completion and prove zero writes. Cancel after a checkpoint and
    verify only committed work remains. In a separate run pause, resume by user action and undo once.
11. **Pages, preview and 3D (L2).** Bound pages, `ui.preview(..)`, `interact@1` and `view3d@1`: change items 17
    and 18. Deny an eligible panel and verify the enabled effect still works after restart.
    *Flare designer proof, EC004.* A `workspace` page bound to the placement and the viewer show
    the same pending state. Drag a handle through a half-resolution nested view, cancel once, then commit one undo.
    The entry holds no `media.read` and receives no pixels. An orbit in the page leaves the composition camera
    unchanged. Revoke while the page is open.
12. **Queue and joined output (L2).** `tx.enqueue`, stamped notices, file outcomes, `Streams` and
    `MuxPlan` cover items 9 and 19. Validate required plan inputs against the pinned row before dispatch.
    Resolve Source and Masked explicitly through one resolver for viewer and queue at either time. Include
    stage, occurrence and sample time in cache identity. Refuse an unsupported required stage before pixel delivery.
    Withhold live sampled lights until both routes resolve and cache all supported lights by ID and
    transform at each shutter sample. Refuse a missing required light before dispatch or publication.
    Offer explicit bake or manual input where supported (X31, [D26](../plan/work/D26-ec-negatives.md),
    [D26V](../plan/work/D26V-ec-check.md)).

    case: Under `batch@1`, enqueue three data rows. Use the same comp for rows A and B, enqueue A on red,
    change the solid to green, then enqueue B. Then change the Movie render template to Half and the output
    template to PNG. Before confirmation expect no output. Decode A as red and B as green at frame 0, both at
    full size in EXR, with distinct run stamps naming their enqueue revisions. At the pin both read green.
    A no-op submitter leaves the queue and files unchanged.

    case: At frame 0 in Classic 3D, light a white card (accepts lights, 100% ambient) with active red and
    green ambient lights at 25% and 50%, red first, and a blue ambient light at 12.5% placed first. A separate
    black probe patch writes the sum of sampled lights. Require both patches to give linear RGB
    (0.25,0.50,0.125) within 1/1024 in the viewer buffer and decoded float EXR at the same revision. Use
    full-resolution linear CPU renders with draft and blur off. Reverse the light order and expect the same
    color and IDs. Restore order, warm the cache and change green to 12.5%. Expect (0.25,0.125,0.125). The
    pinned adapter keeps only the first light; a host summing the first two fails the blue-first order.
    While withheld, require a refusal with no guest dispatch or output file. A no-op probe leaves black.

    case: At frame 0, bind a static 200 × 100 px opaque green peer with an unfeathered Add rectangle
    80 × 80 px centered at (50,50) px and an Invert effect after masks. Match the probe and peer grids.
    At (50,50) and (150,50) px, both read routes give Source alpha (1,1) and Masked alpha (1,0).
    Both give green inside. One probe reads Source then Masked of the same peer in the same frame, then in
    reverse order. Encode (sample alpha, sample green, 0) as opaque markers over black. Compare
    viewer and decoded queue markers. Repeat requesting frame 1 while rendering frame 0, with a warm cache.
    The pinned timed false branch gives Source alpha (1,0). Withhold any stage that cannot meet the contract.
    A no-op probe leaves black.

    The exporter receives picture and sound in presentation order. Cancel after staging file two but before
    handoff of the set and expect no publication. Repeat during a switch with an outside replacement and require
    [guarded recovery](../permissions.md#output).
13. **Retire the old systems.** Change items 21, 22 and 23 after
    [replacement checks](../roadmap.md#retirement-and-deferrals). *Proof:* a legacy profile opens with no startup plugin code
    run. Old binaries, helper search paths and installed scripts are inert. A management call from a guest, script
    or MCP is denied.

## 10. Risks and open questions

1. **Render gaps.** Instrument each route in §4 with a placement-specific output sentinel.
   A skipped invocation without a verified cache result fails that route.
2. **Precision.** Measure maximum channel error before and after each 8/16/32-bpc barrier and compare transformed
   exports. Require exact integer grid behavior and the compute contract's float tolerance.
3. **Temporal cost.** Record peak memory and p95 seek time over the same feedback and particle sequence at two
   scales. An anchor is a full source decode far from the playhead; record its cost on long-GOP footage.
4. **Accelerator parity.** Compare graph, software wgpu and device execution on a real HDR and Cryptomatte fixture.
   Require the GPU run to report actual dispatch and plane upload counts.
5. **Compatibility.** Round-trip every writer with missing entries and unknown segments, then open with the old
   reader. A successful lossy rewrite blocks schema rollout.
6. **Legacy retirement.** Compare the replacement capability matrix against the archive and current upstream
   separately. Require passing replacement evidence for each displaced behavior. Record exclusions as gaps.
7. **Adapter growth.** Report handwritten adapter lines separately from domain, deletion and test changes.
   The estimate leaves 50 lines under `adapter.lines` at L3. The motion and expression mappings in `document.rs`
   carry the most uncertainty. Move repeated projection, checkpoint or view code into the kit before FilmCraft
   duplicates it.
8. **Key and marker identity.** `Keyframe` and `Marker` have no identity today. Adding one touches every key
   writer, copy and import path. Until it lands, no key list edit can be offered.
9. **Bound-mode expressions.** A plugin-written plan and a user-typed expression use one evaluator with two lookup
   rules. Prove that a bound plan cannot reach a layer by name through any library function.
10. **Projection size.** §3.5 makes this plan supply most of the session nouns. If the projection does not fit the
    L2 line estimate, the session verdicts of §8 fall back to their checked values.
11. **Coverage claims.** The 100-case count fell from 89 to 41 buildable when the F1 join replaced the attachment
    estimate (§8). Count only join rows with a `null:` outcome. A row moves up only when its `missing:` operation
    is defined in a shared chapter and an independent meaning review of the rewritten row agrees (X45).

Still open for the lead:


- Volumes. Dense volume inputs and volume file import stay deferred (D22). P18 carries the loss.
- Queue row edits. D72 makes rows immutable. Render-manager tools that retarget or reorder existing rows stay
  partial by design; confirm that this is intended.
