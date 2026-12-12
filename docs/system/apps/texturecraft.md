# TextureCraft · painting across surfaces

Design only. Nothing in this proposal is built yet.
A brush should paint one continuous seam over several UV tiles.
Undo should remove the entire stroke, and the exported material should survive removal of the brush.

## 1. Snapshot

TextureCraft paints multiple material channels on meshes. The reference ecosystem is Substance 3D Painter.
Source revision `plugins-texturecraft` at `9db7c11ba5a5`.
C, E, P, V, B, R, F and U abbreviate `crates/{core,engine,paint,compose,bake,render,formats,ui-egui}/src` respectively.
The eight package names follow `texturecraft-<directory>` in each crate’s `Cargo.toml:2`.
See [app seams](../research/app-seams.md) and [UI audit](../research/ui-audit.md) for neighboring consumers.

| Area | Current behavior and evidence |
|---|---|
| Builds | Desktop at `apps/texturecraft/src/main.rs:442`, CLI at `apps/texturecraft-cli/src/main.rs:4` and WebRunner at `apps/texturecraft-web/src/web.rs:15,64`. |
| Lock | `Cargo.toml:73,111` and `Cargo.lock:1607–1609,2271–2273,7421–7422` select craft-ui 0.1.0 from craft-libs `6086036ba1ad`, egui 0.37.0 `c4550042e06a` and wgpu 30.0.1. |
| Commands | `E/commands.rs:14,110,189,198,243` describes static commands, enabled checks and dispatch. The seam survey scan reproduced 251 distinct literal IDs. |
| Project | `C/project.rs:82,126–158,614` defines texture sets, UV layout and project. `C/layer.rs:93,110,172,254` defines LayerId, layer types and projections. |
| History | `E/session.rs:25–37,608,621,898–963` stores copy-on-write pixels, replay, maps and resources. Edit failure restores document state. Account for transient selection separately. |
| File | `F/project_file/mod.rs:1–20,135–146` writes a ZIP with project.json, UVs, mesh and sparse paint. `C/project.rs:16–22,652,671` supports through v4. A save can use v3. |
| Paint | `E/painting.rs:221,619–647,696,968–992` starts, continues and finishes strokes. `P/commit.rs:288–311,391–415` stages touched pixels, masks and coverage. |
| Evaluation | `V/eval.rs:4702–4773` has ordinary, cached, projector and linear composition routes. `R/lib.rs:29–47` lists separate GPU bake, brush, composite, flatten, stencil and tracing modules. |
| Baking | `B/bake_request.rs:7–18` binds mesh, BVH, material, settings, high poly, cage, correction paint and tiles. `U/bake_job.rs:6` holds the job. |
| Extension surface | `U/menus.rs:131` marks Plugins and Python Console unavailable. `E/filter_lib.rs:27,49,114` supplies a static filter library. |

Do not expose GPU paths on a target just because the module appears in the tree.
Use the [engine](../engine.md) worker on web and reject features that cannot meet its budget.

## 2. Kinds hosted and slots

This target offer extends the first adapter slice. Advertise each binding only after its host tests pass.
Generate `offers/texturecraft.json` from the [adapter](../adapter.md).
Grades run from S for local wiring to XL for changes across pipelines.
Native sites identify integration points. Levels follow the [spine](../00-spine.md) and [kind contracts](../kinds.md).

| Kind | Slot | Native counterpart  | Level | Work and reason |
|---|---|---|---|---|
| `asset.brush` | Brush shelf and stencil presets | E/brush_preset_cmds.rs:17,37 | L0 | M · validate tips and channels |
| `asset.preset` | Export templates, smart masks and materials | E/preset_cmds.rs:164,185, E/smart_masks.rs:113,192, E/project_cmds.rs:39 | L0 | M · check dependencies |
| `asset.template` | New project choices | U/new_project_advanced.rs:75 | L0 | M · UV mode and schema |
| `asset.pattern` | Fill and alpha shelf | V/tile_pattern.rs:186 | L0 | M · physical scale |
| `asset.gradient` | Gradient control | C/layer.rs:1853 | L0 | S · check stops |
| `asset.palette` | ID swatches | U/dock.rs:1708 | L0 | M · stable IDs |
| `asset.lut` | Color filter lookup | E/filter_lib.rs:49 | L0 | M · declared domain |
| `asset.shader` | Raster shelf and viewport material | E/filter_lib.rs:27, R/lib.rs:5–11 | L0 | L · device requirements |
| `asset.model` | Project mesh selector | E/file_cmds.rs:249 | L0 | M · validate mesh |
| `asset.snippet` | Layer subtree insert | C/layer.rs:172 | L0 | M · remap anchors |
| `asset.macro` | Saved action sequence | E/commands.rs:110 | L0 | M · typed steps only |
| `asset.theme` | Display theme | U/lib.rs:518 | L0 | S · semantic tokens |
| `asset.workspace` | Per-mode layouts | U/docking.rs:94,154 | L0 | M · reconcile panels |
| `asset.locale` | Translated shelf labels | U/i18n.rs:117,128 | L0 | S · scope names |
| `asset.keymap` | Tool shortcuts | U/keymap.rs:118 | L0 | S · conflict check |
| `paint.brush` | Paint tool engine | E/painting.rs:619,633 | L1 | XL · ordering and replay |
| `material.node` | Procedural fill or mask | C/layer.rs:2185, V/eval.rs:4773 | L1 | XL · multi-plane dependencies |
| `raster.effect` | Content and mask filters | E/filter_lib.rs:49, C/layer.rs:1402 | L1 | L · neighbor invalidation |
| `raster.generator` | Layer generator | C/layer.rs:2185 | L1 | L · bake provenance |
| `raster.blend` | Layer channel blend | V/eval.rs:4795 | L1 | L · coverage and precision |
| `color.transform` | Color-only stack adjustment | C/channel.rs:117 | L1 | M · reject data |
| `mesh.effect` | Mesh preparation preview | E/file_cmds.rs:917 | L1 | XL · reviewed reproject |
| `doc.checker` | Set and map health | C/project.rs:953 | L2 | M · propose fixes |
| `asset.source` | Assets collection | U/docking.rs:30 | L2 | M · lazy previews |
| `io.importer` | Import resources | E/resource_cmds.rs:82,218 | L2 | M · roles and limits |
| `io.exporter` | Export Textures target | E/file_cmds.rs:415 | L2 | L · staged group |
| `io.codec` | Map encoders | F/export/mod.rs:376 | L2 | L · mip chain and alpha |
| `io.preview` | Shelf thumbnail | E/thumbs.rs:133 | L2 | M · preview isolation |
| `command` | Layer context and menu | U/menus.rs:303, U/dock.rs:1335 | L2 | M · current target |
| `ui.panel` | Window views | U/docking.rs:28,655 | L2 | M · mode-aware mounts |
| `ui.inspector` | Selected layer or tool details | U/dock.rs:1708,1970 | L2 | M · typed selection |
| `ui.param` | Pressure curve editor | U/dock.rs:1755 | L2 | M · cancel drafts |
| `ui.page` | Export and Settings pages | U/export_window.rs:1881, U/settings_window.rs:54 | L2 | M · keep footer |
| `ui.decorations` | Layer and mask warnings | U/dock.rs:394 | L2 | M · reuse row identity |
| `ui.status` | Bake and tile status | U/toolbar.rs:575 | L2 | S · progress only |
| `ui.overlay` | Seam or cage guides | U/viewport.rs:804 | L2 | L · depth and split view |
| `ui.lane` | Layer list row | U/dock.rs:394 | L2 | M · virtualized identity |
| `tool.pointer` | Projection and mask tools | U/toolbar.rs:44,272, E/session.rs:234 | L2 | L · capture and cancel |
| `job` | Baking or batch queue | U/bake_job.rs:6 | L2 | XL · stale map rejection |
| `hook.event` | Commit and publish notifications | E/session.rs:903 | L2 | M · order after commit |
| `hook.timer` | Asset refresh | E/resource_cmds.rs:138 | L2 | S · coalesce work |
| `hook.check` | Before export or save | E/file_cmds.rs:856,982 | L2 | M · bounded checks |
| `element.object` | Editable surface-attached guide | C/layer.rs:254, U/frame_gizmo.rs:83 | L3 | L · retain anchors |

Closed kinds are `cad.feature`, `raster.transition`, `vector.effect`, `vector.generator`, `motion.modifier`, `expr.function`, `table.function`, `audio.effect`, `audio.instrument`, `note.effect`, `text.checker`, `text.completion`, `geometry.snap`, `cite.source`, `data.connector`, `element.field`, `element.widget`, `element.chart`, `asset.dictionary`.
There is no timeline, text editor, sound graph, generic constraint solver or tabular document in this offer.
Use painted paths as host stroke inputs. Keep formula code inside bounded material plans.
At L0 store and validate macros and shader data. Typed actions require L2 and shader execution requires L1.
Keep exact solid features outside this surface editor.
At L3 allow panel extension, chosen replacements and explicit material transfer.

## 3. Document API

Use the [three document API levels](../document-api.md).
Separate painted content, the material evaluation graph and the mesh it covers.

| Common node | Properties and references |
|---|---|
| Project | Revision, scene basis, unit scale, texture sets, mesh and resources |
| Mesh | Geometry digest, UV revision, material slots, groups and bounds |
| Texture set | Stable key, channels, assigned mesh materials, UV mode and default resolution |
| UV tile | Classic or UDIM number, actual pixel extent, atlas transform and bake exclusion |
| Channel | Semantic role, storage format, default, blend rules and availability |
| Layer | LayerId, type, visibility, order, opacity, parent and instance source |
| Effect | Effect ID, enabled state, ordered inputs, parameters, output anchors and placement |
| Mask | Owner, background, inversion, effect stack and painted coverage |
| Resource | Immutable digest, encoding, size, role and stale status |
| Bake slot | Role, map digest, source tuple, correction planes and validity |
| Projection | Frame, physical size, bounds, mode, warp points and stencil |
| Path | Control points, surface references, phase and replay identity |
| Camera | Projection, view transform and viewport revision |

Never pass a texture set index as authority.
Resolve document, persistent set key, layer or effect, surface, channel and region together.
A handle to a layer in set A cannot authorize a shared instance in set B.
Query the complete affected set before a shared edit. Offer a local copy if the grant covers only one consumer.

### Families

- `image` reads ordered layers, masks, coverage and channel metadata. Insert, move, group, instance or remove.
- Change visibility, blend, fill, mask sequence, projection and selected channel format in typed operations.
- `graph` reads ordered material inputs, anchors and bake dependencies. Connect, disconnect or change an override.
- `scene` reads mesh, UV, tangent, transform and camera data. Propose an explicit UV replacement with correspondence.
- Use app commands for layer instancing policy, material links, bake settings, per-tile sizes and stroke adoption.
- Validate provisional references and locks before publishing. An anchor must refer to an available earlier result.
- An instance loop or incompatible final channel rejects the whole transaction.
- Use one private draft and publish through `E/session.rs:903`. Preserve prior selection on any error.
- Recheck project generation, set membership, permissions and history capacity before publication.
- On success publish one native undo record, one change set and affected plane identities.

### First 20 app commands

Classify each argument variant as Query, Edit or Job. Mark host-only actions separately and declare brokered I/O effects.
Keep file paths, save, close, undo, synthetic input, manager actions and arbitrary dispatch behind the host.
Generate schemas from checked declarations. `E/commands.rs:33,57` shortcut eligibility alone cannot authorize a call.
Check the native enabled predicate with resolved parameters. Reject unknown nested macro steps before starting.
Reconcile initialized IDs per target with typed classifications. Fail any new unclassified exposure.
Preserve CLI, automation and control origin through `U/control.rs:72,150` and `crates/automation/src/server.rs:334–374`.

| # | Existing ID | Proposed exposure | Declaration |
|---|---|---|---|
| 1 | `textureSet.inspect` | Read channels and availability | `E/set_cmds.rs:21` |
| 2 | `textureSet.uvTiles` | Read actual surfaces | `E/uv_tile_cmds.rs:31` |
| 3 | `textureSet.tile.resolution` | Stage tile resize | `E/uv_tile_cmds.rs:22` |
| 4 | `textureSet.channel.add` | Stage typed channel | `E/set_cmds.rs:38` |
| 5 | `textureSet.meshMap.set` | Stage map binding | `E/meshmap_cmds.rs:18` |
| 6 | `layer.list` | Read ordered stack | `E/layer_cmds.rs:157` |
| 7 | `layer.add.paint` | Stage new paint target | `E/layer_cmds.rs:43` |
| 8 | `layer.add.fill` | Stage fill | `E/layer_cmds.rs:45` |
| 9 | `layer.move` | Stage stack move | `E/layer_cmds.rs:119` |
| 10 | `layer.instance` | Stage shared source | `E/instance_cmds.rs:14` |
| 11 | `layer.fill.projection` | Stage frame and mode | `E/layer_cmds.rs:148` |
| 12 | `effect.add.anchor` | Stage an output reference | `E/mask_cmds.rs:94` |
| 13 | `effect.add.filter` | Stage typed filter | `E/mask_cmds.rs:76` |
| 14 | `effect.add.generator` | Stage a generator | `E/mask_cmds.rs:58` |
| 15 | `mask.smart.apply` | Stage a remapped subtree | `E/smart_masks.rs:21` |
| 16 | `material.apply` | Stage a material group | `E/project_cmds.rs:39` |
| 17 | `bake.settings` | Read or stage scoped settings by variant | `E/bake/mesh_map_command.rs:44` |
| 18 | `bake.run` | Job to checked map slots | `E/bake/mesh_map_command.rs:35` |
| 19 | `export.plan` | Read resolved outputs | `E/file_cmds.rs:113` |
| 20 | `file.exportTextures` | Brokered job to approved directory | `E/file_cmds.rs:95` |

## 4. Compute integration

Use [compute](../compute.md) for plan validation, scheduling, worker pools, shader limits and scratch allocation.
TextureCraft owns hit testing, permitted targets, compositing order, history, UV mapping and final delivery.

### Addressing and precision

Three different grids meet at a stroke.

1. Mesh UV addresses a classic surface or a set-qualified UDIM.
2. A UV tile occupies an atlas block. A lower-resolution tile occupies its top-left portion.
3. Sparse paint storage uses 64×64 texel blocks. Compute regions may span several such blocks.

Use `C/project.rs:134–158` and its native `udim_at`.
For mesh V increasing downward, column is floor(U) and row is minus floor(V).
Accept columns 0–9 and rows 0–99. The number is 1001 + column + 10 × row.
For example (1.5, −0.5) selects 1012. Check actual membership even when the number is valid.
Classic UV has separate addressing. Never invent a missing surface or paint unused atlas space.
Resolve actual dimensions per tile. The source range is 128 to 8192 per side.
Apply explicit seam adjacency when a brush crosses islands. UV proximity alone is insufficient.

| Data | Compute boundary | Storage and delivery |
|---|---|---|
| Color | Linear f32 RGB with explicit alpha association | Convert sRGB only at a declared boundary |
| Scalar | Single f32, range 0–1 | Preserve mask and roughness separately |
| Signed | Single f32 with scale | Encode signed height via `P/commit.rs:14–20` |
| Normal | Decoded signed unit vector, tangent basis and orientation | Renormalize once and pack components into 0–1 |
| ID | Exact integer label with palette | Nearest sampling, no filtering or gamma |
| Coverage | Independent scalar validity and island index | Never infer coverage from black color |
| Geometry | Indexed positions, tangent sign, normals, UV and material | Carry unit scale and transform digest |
| Bake | Dense f32 data planes with role and valid region | Include source space, range and generation |

`C/channel.rs:117–129,580–600` distinguishes four kinds, 72 channel entries and nine storage formats.
An advertised output needs a matching channel kind even if both buffers have three components.
Tag row stride, origin, allocated extent and writable interior. Refuse non-finite output or incomplete coverage.
The kit converts raster color to scene-linear premultiplied RGBA f32. Use `ColourTag::Data` for all other maps.
Use grey or RGBA f32 for `material.node`. Preserve vector arity in data planes. Keep exact labels in host storage and expose derived masks.
Keep the existing u16 sparse paint encoding distinct from composite precision and the dense bake format.

### Brush engines and dabs

The optional stroke stage maps samples to ordered samples. The optional dab stage maps samples to dabs.
Supply native behavior for an omitted stage. The host checkpoints declared state at accepted sample boundaries. Discard it at stroke end.
At `E/painting.rs:619,633` resolve a `paint.brush` binding before capture.
The Processor receives its target inputs from the host. It has no document API or session calls.
The separate `tool.pointer` entry can edit a path or a projection through a session transaction.

| Phase | Host responsibility | Entry input or output |
|---|---|---|
| Press | Capture project, save revision, set, layer or mask, channel subset, transforms, seed and grant generation | Resolved dynamics, declared sample source and scratch limit |
| Sample | Pick using `P/stroke.rs:13–29`, interpolate accepted samples in order and record misses | Time offset, pressure, tilt, rotation, speed, UV, world position, normal, tangent frame, triangle and symmetry lineage |
| Plan | Reserve bounded passes and staging before preview | Dabs or tile work with footprint and source reads |
| Preview | Draw local cursor immediately and reproject current private tiles | Ordered dab centers, radius, angle, opacity, channel values and tip |
| Release | Drain accepted work, validate all output and publish once | Final sequence and materialized result |
| Cancel | Retire capture, discard private planes and late replies | No document delta |

The existing public begin and continue signatures expose pressure. Add tilt and timing end to end.
Use normalized pressure in [0,1], tilt as two signed angles in radians and monotonic offsets from press.
Include availability flags. A mouse must not look like a pen reporting genuine zero pressure.
Keep sample order even when two events have equal timestamps. Split the path at surface misses.
Measure spacing in model units or declared texels. Accumulate residual phase through each batch.
For a stitch of fixed pitch across two resolutions, recompute radius in each destination grid.
Seed variation by stroke, dab ordinal and symmetry branch. The host duplicates and clips mirrored hits.
Never permit a dab to select an arbitrary layer or set.

Use a `graph` for tip, spacing, pressure curves, transform and host blend.
Use a `kernel` for bristle dynamics or custom scatter. Use a `shader` to rasterize validated stamps.
For particles integrate a fixed time step, emit stable IDs and cap active particles, age and emitted dabs.
Keep the particle state in host-owned stroke scratch. Compare different input batching against the same sample stream.
Require `canvas-read@1` for direct tile feedback. For clone, read a frozen source. For wet pickup or smudge, read the preceding private draft after a barrier.
Treat composite, painted layer and display sample as separate sources. Require `media.read` for unrelated pixels.
Limit read neighborhoods and carried pigment. Bound total radius, affected tiles and pending bytes.
Reserve room for end and cancel. On overflow cancel visibly instead of silently dropping accepted samples.
A contained `native` kernel can run only on a qualified desktop with a separate grant.

### Commit, replay and failure

Stage through `P/commit.rs:288–311`. Keep opacity, coverage, erase, stencil and carried channels in the host blend.
Commit layer, mask or coverage through `P/commit.rs:391–415` only after complete result validation.
Include GPU pending tiles and replay records in the same decision.
The two routes converge at `E/painting.rs:992`.

- `U/paint_release.rs:262–302` can call `end_stroke` directly on web or when preparation is unavailable.
- `E/painting/released_paint.rs:17–23` excludes stencil and pickup from prepared release.
- Its `finish_paint_release` at lines 56–80 checks stroke and save revision before calling `end_stroke_with`.
- At that shared adoption site check target, project, revision, stroke, binding, grant and accepted sequence.
- Reject before materializing any externally visible pixels. Preserve the native stale-release checks.
- On cancel clear dependent save and bake requests with explicit status. An unrelated job retains its own outcome.
- A no-op stroke creates no history. A multi-channel, multi-tile stroke creates one undo record.
- Verify bit-exact replay from the recorded samples at the original resolution before admitting an engine.
- Retain exact resolved dabs for host-replayable stamps, including source identities and dynamics version.
- For custom pixel feedback retain committed pixels. Flag resize as resampling until exact replay can be proved.
- `E/stroke_replay.rs:9–20` owns archived targets and replay. Reopening painted pixels requires no guest.

### Layer stack, filters and generators

Bind dynamic descriptions next to `E/filter_lib.rs:27,49,121`.
Persist live effects beside `C/layer.rs:1402,2185,2426`. Avoid a new enum case per installed filter.
Keep one binding snapshot for defaults, UI, planning and evaluation.
At `V/eval.rs:4745,4795` resolve requested stack prefixes and channel subsets before tile execution.

| Processor | Attach at | Reads and writes |
|---|---|---|
| `raster.effect` | Ordered content or mask effect | Read prior value plus halo, write same role |
| `raster.generator` | Fill or mask source | Read declared mesh maps, seed and parameters, write coverage or a channel |
| `material.node` | Procedural group | Read typed upstream outputs and produce several named channels |
| `raster.blend` | Per-channel layer merge | Read below, source, opacity and mask, return combined content |
| `color.transform` | Color adjustment | Transform linear color only, preserving coverage |
| `mesh.effect` | Detached mesh preparation | Emit candidate mesh, normals and UV correspondence before review |

Reuse the [MaterialCraft](materialcraft.md) node interface on matching ports.
Validate `.mcmat` via `F/mcmat.rs:13` before resolving a linked material.
Reject unsupported operators or an incompatible normal orientation before showing a successful preview.
A smart material is a data template with groups, masks, anchors, channels and required bake slots.
Allocate fresh subtree IDs and remap internal anchors. Keep shared links only by explicit choice.
A smart mask declares a scalar result. Missing curvature leaves the mask unresolved.
Reject forward anchors, cycles and implicit cross-set reads. Retain explicit links where authorized.

Extend `V/below.rs:26,105` and `V/field_cache_key.rs:7`.
Hash provider digest, entry, parameters, seed, role, set, UV tile, resolution, projection, quality and region.
Include source pixels, anchor results, bake provenance and upstream dependencies by output.
Expand dirty sets by declared reach, inverse projection and seam neighbors before deriving upload work.
Propagate changes through instances. An unrelated bake must leave clean channels reusable.
Use `E/session.rs:47` for set cache integration. Track dirty, settle and upload separately.
Require the same plan on ordinary, cached, projector, linear and GPU composition.
Validate device results before making cache entries visible. Discard obsolete generations.
Check `V/eval.rs:5402,5727,5869` for mask reads and destructive layer and folder flattening.
Treat flatten as an explicit transaction after complete rendering. Never flatten an error marker.

### Projection

Freeze the camera, depth, stencil transform and visibility policy at stroke start.
For screen projection use depth-tested front hits and clip the footprint to covered faces.
For tri-planar projection blend axis samples by normalized normal weights in one declared space.
Transform normal detail back to the target tangent basis, including mirrored UV handedness.
For a warped decal store an editable control grid and reject inverted cells unless explicitly supported.
Retain the color and data interpretations of each stencil plane. Use the same projection at release.
On mesh reimport compare topology and UV fingerprints. Require a reviewed remap or retain old pixels.

### Bakers as jobs

A `job` selects slots, plans passes, reports progress and returns a checked map group.
Keep ray queries, acceleration data and device queues in the host.
Extend `B/bake_request.rs:7–18`, `B/lib.rs:8–25` and `R/lib.rs:29` with immutable input identities.
Resolve low and high groups, optional cage, per-texel offsets, skew, excluded tiles, basis and dimensions.
Show ambiguous or unmatched groups before scheduling. Respect each tile's actual size.
Bound sample count, distance, memory, iterations and outstanding work per job.

| Bake | Computation | Check |
|---|---|---|
| Normal from high poly | Graph cage rays, shader hit evaluation and tangent conversion | A mirrored triangle flips the expected axis. Misses carry explicit coverage |
| Ambient occlusion | Seeded hemisphere rays with fixed distance and occluder set | Compare a flat patch with a recessed corner |
| Curvature | Kernel signed differential of geometry or a named normal source | Preserve sign across seams and mark boundary convention |
| ID | Kernel exact mapping from material or group IDs | Palette remap leaves untouched groups unchanged |
| Position and orientation | Graph transform in declared bounds or world frame | Reject degenerate normalization range |
| Thickness | Bounded opposing rays with declared distance scale | Separate misses from measured zero |

Cache by full mesh, UV, cage, correction, role, settings, algorithm and output digests.
Reuse acceleration structures independently of the output map key.
A changed skew region invalidates the mapped footprint and halo. Recompute globally when locality is unproved.
Compare regional and complete results before enabling incremental updates.
Commit all requested slots with their provenance in one transaction.
Cancellation, stale mesh, lost grant or incomplete output keeps old maps and editable corrections intact.

### Export paths

Freeze selected sets, group visibility overrides, anchors, map roles, tiles, dimensions and mip policy.
A preset describes component routing, inversion, normal convention, color, padding and filename tokens.
For one engine pack occlusion, roughness and metallic into RGB. For another use one minus roughness in alpha.
Keep scalar lanes linear. Dilate covered islands before downsampling without crossing unrelated islands.
Renormalize normal mips and keep holes absent. Validate wildcard expansion and all names before writing.

| Sink | Enforce the plan at |
|---|---|
| Buffered, streamed and directory textures | `E/file_cmds.rs:403–432,474,982` |
| Preview and GUI queue | `E/file_cmds.rs:560`, `U/export_window.rs:428,508,515`. Preview bytes never satisfy a final job |
| Layered PSD and isolated groups | `F/export/layered_psd.rs:1`. Preserve layer order, names, coverage and alpha |
| Mask and mesh maps | `E/mask_export.rs:36,81`, `U/dock.rs:1231` and per-role bake reads |
| OBJ, MTL, GLB and USD | `E/file_cmds.rs:162–225,1110,1467,1512–1518`, `F/mesh_export/usd.rs:65`. Cover normal recomputation and sidecars |
| Material, mask and template | `E/material_lib.rs:193`, `E/smart_masks.rs:207`, `E/template_cmds.rs:303`. Include the transitive asset manifest |
| Resource and brush files | `E/resource_cmds.rs:331`, `E/brush_preset_cmds.rs:329`. Verify each requested digest |
| Resource, brush and preset | `U/shelf_menu.rs:443,463`, `U/export_templates.rs:819`. Write originals under their own grants |
| Browser | `U/web_files.rs:343–405`. Validate the whole collection before offering its ZIP |
| CLI, control and automation | Route the same checked export operation through `E/commands.rs:243` |

Extend `F/export/mod.rs:376,1114` and `F/export/staged_export.rs:12`.
Resolve Unicode and case collisions, include sidecars and reject unauthorized destinations.
Use atomic group promotion or report exact partial completion from a recoverable journal.
Never claim success from the first emitted file. A changed plan needs a new review.
An exporter supplies bytes. The trusted host owns filenames, file handles and publication.

## 5. UI integration

Use [UI](../ui.md) and the [surface plan](../../redesign/pair/adapters-surface.md).
Keep the viewport fixed at `U/docking.rs:8,28`. Preserve Assets and AssetsSecond as separate projections.

- Add Plugins to `U/menus.rs:131,152,213,303` and trusted dialogs at `U/windows.rs:231`.
- In Painting expose pressure controls, tip selection, active channel badges and a tool shelf.
- In Baking expose map-specific settings, pair diagnostics and read-only progress in the baking log.
- In Rendering offer camera and material preview controls. Never retain an unavailable paint tool across modes.
- Add layer rows and context actions using `U/dock.rs:394,1335` and `U/layer_toolbar.rs:102`.
- Mount the generated inspector at `U/dock.rs:1708,1755,1970`. Custom controls share the same parameter draft.
- Put a node palette in a dedicated material panel. Limit wires to local fills, authorized anchors and bake sources.
- Show port roles, unresolved links, thumbnail and bounded custom node controls. Do not expose arbitrary shader code editing.
- Use `U/viewport.rs:75–93` to distinguish 2D, 3D and split views. Each view has its own clip and transform revision.
- Convert logical points to surface UV, UDIM-local texels and atlas positions on the host.
- Resolve 3D camera rays to mesh hits. Project seams and tangent arrows with host depth clipping.
- Expose stencil frame handles via `U/frame_gizmo.rs:83,420` with numeric keyboard equivalents.
- Show immediate host cursor feedback. Coalesce hover events separately from ordered stroke samples.
- At L3 extend Layers with health badges and Properties with brush settings. Allow user replacement of the Properties body in Painting.
- Keep native chrome, focus, activation, tool cancellation, Export, recovery, manager and consent controls.
- On disable restore Properties and the previous built-in tool. Release capture in every floating projection.

## 6. Persistence

Use [shared persistence](../persistence.md). The current decoder explicitly skips unknown archive members
at `F/project_file/decoded_entry.rs:126–145`. Unknown bake roles mark recovery.
`F/project_file/mod.rs:235–242` writes a typed Project. Extra JSON keys have no general preservation guarantee.

1. Reserve `.tcraft` v5 for durable set identities, live effects, placements and extended replay.
2. Update the shared `craft_tcraft` version and app version calculation together.
3. Enforce v5 before decode. `F/project_file/mod.rs:526–533` rejects newer versions before recovery.
4. For old projects assign unique set keys on load. Persist them when writing the new representation.
5. Keep each placement under its owning effect, material link or surface element in `project.json`.
6. Keep opaque frames inline in the owning JSON slots. Store referenced fallback media as ordinary archive assets. Leave TCTX unchanged.
7. Pin public parameters, input roles, anchor keys, resource hashes and exact package digest.
8. A paint stroke materialized into pixels needs no live brush. Keep optional provenance separate from a dependency.
9. Record editable paths, replay mode and required source data. On resize disclose a pixel-only resample.
10. A missing filter keeps its original slot and parameters. Show the last valid preview with an explicit status.
11. Stop dependent export or flatten unless exact final coverage exists or the user explicitly bakes an available result.
12. Cover `F/project_file/mod.rs:366,396,560`, including smart material loading and parallel decode.
13. Route save tasks through `E/file_cmds/save_task.rs:24,42` and autosave through `U/lib.rs:1342`.
14. Keep the same committed revision in project metadata, pixels, replay, maps and the placement collection.
15. Reopen with no guest calls. Reject a malformed collection before recovery can discard live content.

## 7. Required changes

S under 200 production lines, M under 800, L under 2,500, XL above 2,500.
The [EffectCraft audit](../research/effectcraft-audit.md) shows how much UI and scheduling duplicated the kit.
Count changes to composition and paint separately from the adapter.

### Changes to make once in craft-libs

1. **M · tcraft format, document-bundle and doc.** Carry opaque placement records and detect v5 before recovery.
   Test a future placement in a valid envelope and refusal by the previous reader.
2. **M · texture and gpu.** Share image layout, role, stride and interior validation with MaterialCraft.
   Reject a scalar plane presented as a display color and a tile with a short last row.
3. **M · ui-canvas and behavior.** Preserve pressure, optional tilt, timestamp, pointer identity and input origin.
   Replay equal timestamps and lost capture. Assert ordered samples and one cancel.
4. **L · ui-panels, ui-contract, menu and keymap.** Add mode-aware foreign keys, body restore and classified actions.
   Float Properties, change modes and inject an approval click. Verify native focus and denied approval.
5. **M · format and parameter support.** Supply persistent keys and typed parameter codecs.
   Copy a subtree with an unknown parameter and verify fresh owners and unchanged bytes.
6. **M · atomic and web-host.** Share multi-file staging, normalized name checks and canceled download handling.
   Fail the last file and verify the manifest remains incomplete.

### Changes in this app

The kit supplies lifecycle, bindings, buffers, limits, grants, view drawing, job scheduling and processor drivers.
Target under 2,500 handwritten lines in `crates/plugin-adapter`. The following items include native features beyond that crate.

1. **M · manifests, desktop, web, CLI and plugin-adapter.** Attach one offer per target.
   Compare generated entries and reject unavailable shader, native and viewport actions on headless targets.
2. **S · U/menus.rs and windows.rs.** Replace the disabled Plugins action with the shared window.
   Install before opening a document. Keep the unavailable Python console out of the execution path.
3. **M · E/brush_preset_cmds.rs, preset_cmds.rs and U/shelf_menu.rs.** Absorb package presets into existing data readers.
   Preserve user brushes and reject an oversized or conflicting contribution without changing the library.
4. **L · C/project.rs, layer.rs and E/session.rs.** Persist set keys, effect owners and anchor resolution.
   Reorder two sets sharing 1001. Undo and prove no cross-set alias.
5. **L · F/project_file, E/file_cmds/save_task.rs and stroke_replay.rs.** Implement v5 and empty-store recovery.
   Reopen a pending-save fixture and compare committed pixels, replay and unknown placement bytes.
6. **M · E/commands.rs and session.rs.** Stage macro steps, selection and provisional subtree IDs.
   Reject an instance cycle in the last step with no history or notifications.
7. **L · E/painting.rs, P/stroke.rs and U/viewport.rs.** Normalize hits, timing and tilt, with symmetry and pressure.
   Compare a physical-pitch stroke in both views across unequal adjacent tiles.
8. **XL · P/commit.rs, E/painting.rs and R/gpu_brush.** Stage dab, smudge, stencil and particle work privately.
   Inject a cross-set dab, excessive radius and queue overflow. Verify zero committed blocks.
9. **L · E/painting/released_paint.rs, painting.rs and U/paint_release.rs.** Unify direct and prepared adoption checks.
   Revoke after the final sample with a deferred save. Both routes must cancel without a saved stroke.
10. **L · E/stroke_replay and F/project_file.** Persist host dabs, materialized pixels and resize policy.
    Remove the brush and compare reopened exports. Flag unsupported exact resizing.
11. **XL · V/eval.rs, below.rs, field_cache_key.rs and R/gpu_composite.** Integrate planned channel operations at all evaluators.
    Compare isolated tile and full output through a seam after changing only one upstream anchor.
12. **L · E/filter_lib.rs, C/layer.rs and F/mcmat.rs.** Bind dynamic filters, smart subtrees and procedural materials.
    Reuse a two-output MaterialCraft node and prove a changed second input preserves the first result.
13. **L · V/eval.rs and R/gpu_flatten.** Apply dependency validation to mask reads, layer and folder flatten.
    Disable a warm filter before flattening and reject replacement of the original stack.
14. **XL · B/bake_request.rs, region_bake.rs, R/gpu_bake and U/bake_job.rs.** Support map jobs with provenance.
    Compare regional and full cage correction, cancel late and undo a successful bake with all sources restored.
15. **L · U/docking.rs, dock.rs, toolbar.rs, frame_gizmo.rs and viewport.rs.** Add mode-aware UI, guides and tools.
    Validate a `surface` shader against a rotated mesh normal. Keep depth, clipping and picks native. Check unchanged export bytes.
    Switch modes during projection and verify immediate loss of capture and no late edit.
16. **L · E/file_cmds.rs, mask_export.rs, F/export and U/web_files.rs.** Enforce output dependencies and group staging.
    Decode an asymmetric packed map and fail a filename collision before publishing.
17. **L · E/file_cmds.rs, F/mesh_export and U/windows.rs.** Validate UV replacement, sidecars and scene export.
    Change topology mid-review. Refuse stale surface associations and preserve the original mesh.
18. **M · E/session.rs, U/control.rs and automation.** Publish revision events and keep independent batch sessions.
    Close a project while a linked job completes. Verify only its matching session can receive the result.
19. **M · C/layer.rs and U/frame_gizmo.rs.** Persist editable guide objects and fallback drawings.
    Reopen after remeshing and require repair for an ambiguous surface anchor.

## 8. Reference plugins

[Earlier study](../../redesign/apps/texturecraft.md) · [100 cases](../../redesign/apps/texturecraft.tsv) · [paint work packages](../../redesign/pair/studio.md)

Grades assume the changes in section 7. Each measures the inventoried workflow recreated in Rust.
“Session” means ordinary session work. “Data” means inert content. Graph, shader, kernel and native identify compute paths.
An em dash in the API column means the host supplies all inputs. “Common” uses the common model. Named families and app commands add domain access.
R means `document.read`, E `document.edit`, P `document.propose`, M `media.read`, F `files`, B `background`, N `native` and T `transfer`.
Limit each grant to the stated target. Grant letters describe the entries doing that work. Pure Processors have no document grant.
A file destination belongs to the invoking export action. A Provider returns bytes or proposals and cannot publish by itself.

TC077 covers dynamic dabs. Particle integration is an additional stress test, with no separate inventory count.
Asset presets rely on the user's native apply or export action for actual publication.

| Case and workflow | Kinds | Work by part | Document API | Grants | Earliest result |
|---|---|---|---|---|---|
| TC002 VG ID map | `command`, `job` | Graph coverage, kernel labels | image | R E M | L2 |
| TC003 ID Color Swap | `command` | Session palette remap | image | R E | L2 |
| TC008 VG Collections | `command`, `asset.template` | Data subtree, session binding | image | R E | L2 |
| TC009 Batch Apply | `job` | Session per project | app commands | F R E | L2 |
| TC012 SurF textures | `ui.panel`, `job` | Session selectors, graph pack | app commands | R M F | L2 |
| TC013 SurF mesh maps | `io.exporter` | Graph role conversion | image | R M F | L2 |
| TC015 Null Importer | `io.importer`, `command` | Session match and insert | image | F R E | L2 |
| TC017 AutoMap | `command` | Session match by set and role | app commands | R E F | L2 |
| TC019 AutoBaker Pro | `job` | Graph rays, session staging | scene + app commands | F R E | L2 |
| TC020 Folder Exporter | `job`, `io.exporter` | Graph isolated passes | image | R M F | L2 |
| TC021 Photoshop Export | `io.exporter` | Graph layers, kernel encode | image | R M F | L2 |
| TC022 DDS Exporter | `io.codec`, `asset.preset` | Data routing, kernel compression | — | F | L2 |
| TC023 KHR Extensions | `io.exporter` | Session glTF, graph pack | scene | R M F | L2 |
| TC029 ASK Turntable | `job` | Session camera, graph render | scene | R M F | L2 |
| TC030 PikoBrush | `tool.pointer`, `paint.brush` | Session pick, graph dabs | image | R E M | L2 |
| TC036 Renderer live link | `hook.event`, `job` | Session manifest, graph maps | app commands | R M F B | P external listener |
| TC042 ABN Painterly Normals | `material.node` | Shader direction and normals | — | none | L1 |
| TC043 Anisotropy conversion | `material.node` | Kernel vector conversion | — | none | L1 |
| TC044 Crack Brush pack | `asset.brush` | Data tip and channels | — | none | L0 |
| TC045 WoodDetail stencil | `asset.brush` | Data stencil and scale | — | none | L0 |
| TC046 Dynamic Stitch | `paint.brush` | Kernel phase, graph dabs | — | none | L1 |
| TC048 Paint Skew | `tool.pointer`, `paint.brush`, `job` | Session target, graph correction | scene + app commands | R E M | L2 |
| TC050 Paint Buffer | `tool.pointer`, `ui.overlay` | Shader projection, session commit | image + scene | R E M | L2 |
| TC051 Mari node graph | `material.node`, `ui.panel` | Graph evaluation, session editing | graph | R E | L2 |
| TC057 Cross-tile UV brush | `paint.brush` | Graph clipped dabs | — | none | L1 |
| TC061 Layer Instancing | `command` | Session shared link | app commands | R E | L2 |
| TC063 Smart Materials | `asset.template` | Data subtree | — | none | L0 |
| TC064 Smart Masks | `asset.preset` | Data with required bake roles | — | none | L0 |
| TC066 Mask Builder | `raster.generator` | Graph bake fusion | — | none | L1 |
| TC068 Tri-planar | `material.node` | Shader axis blend | — | none | L1 |
| TC069 Warp Projection | `tool.pointer`, `ui.overlay` | Session grid, shader warp | image + scene | R E | L2 |
| TC071 Paint Brush | `paint.brush` | Graph pressure and channel dabs | — | none | L1 |
| TC073 Smudge | `paint.brush` | Kernel ordered feedback | — | none | L1 |
| TC074 Projection Tool | `tool.pointer`, `paint.brush` | Session frame, shader stencil | image + scene | R E M | L2 |
| TC077 Dynamic Strokes, including particle variation | `paint.brush` | Kernel dynamics, shader dabs | — | none | L1 |
| TC079 Normal Baker | `job` | Graph rays, shader tangent conversion | scene | R E | L2 |
| TC081 AO Baker | `job` | Graph visibility, kernel reduction | scene | R E | L2 |
| TC082 Curvature Baker | `job` | Kernel signed gradient | scene | R E M | L2 |
| TC088 Unreal packed | `asset.preset` | Data RGB routing | — | none | L0 |
| TC089 Unity metallic | `asset.preset` | Data inversion and alpha | — | none | L0 |

### Coverage of all 100 cases

Each case appears once at the first level that covers its workflow. Numbers are the suffixes of the inventory IDs.
The cumulative column includes earlier levels. P means a useful subset. B means the central operation is blocked.

| Result | New cases | Cumulative full | Inventory numbers |
|---|---:|---:|---|
| L0 | 10 | 10 | 44–45, 63–64, 86, 88–91, 96 |
| L1 | 12 | 22 | 42–43, 46, 57, 66–68, 71, 73, 77–78, 97 |
| L2 | 66 | 88 | 1–27, 29–32, 34, 41, 47–53, 56, 58–62, 65, 69–70, 72, 74–76, 79–85, 87, 92–95, 99 |
| L3 | 0 | 88 | — |
| P | 11 | — | 28, 33, 35–40, 54–55, 100 |
| B | 1 | — | 98 |

Treat TC041 as approved commands through host automation and TC092 as a local exchange artifact.
No sampled workflow requires replacement or a document-owned guide for full coverage.
TC028 can request a backup after a completed save. Rotation and recovery policy stay with the app.
TC033, 035–040, 054–055 and 100 can produce or consume local artifacts.
Studio tracking, foreign application actions and live subscriptions require a separate consumer.
TC097 runs a `surface` interface `asset.shader` on the world normal supplied by the viewport. It needs no document grant.
TC098 would own autosave timing and recovery. Keep this function exclusively in trusted code.

## 9. First five plugins to prove

1. **Crack stamps, TC044.** Install without running code and paint distinct height, normal and opacity samples.
2. **Seam stitches, TC046.** Preserve pressure, tilt and pitch across mixed sizes. Revoke on both release routes.
3. **Painterly normals, TC042.** Drive a live normal filter from albedo and test selective anchor invalidation.
4. **Cage baker, TC019.** Bake normals, AO and curvature together. Cancel, retry, undo and verify source identity.
5. **Packed folder exporter, TC020 and TC088.** Isolate groups without visible changes and verify staged bytes in desktop and browser output.

## 10. Risks and open questions

1. **Input delay.** Compare p50 and p95 sample-to-cursor and sample-to-pixel times against native strokes at 2K and 4K.
2. **Coverage leakage.** Paint two sets sharing 1001, a hole at 1002 and a lower-resolution 1003. Compare every untouched block.
3. **Feedback ordering.** Repeat particle and wet strokes with different batch sizes. Compare dab IDs and final bytes.
4. **Memory pressure.** Measure peak copy-on-write blocks, GPU scratch and retained history under simultaneous brush and bake.
5. **Tangent handling.** Compare angular error on mirrored islands in CPU, hardware and software-device paths.
6. **Save races.** Inject disable between device completion and adoption. Check both release routes and all deferred requests.
7. **Replay loss.** Remove the package, resize a pixel-only layer and verify disclosure and unchanged original pixels on cancel.
8. **Output fidelity.** Decode every mip of a sparse material after a canceled attempt. Compare channel ordering, padding and filenames.

## Spine change requests

- Specify ordered stroke state, optional tilt and fixed-step feedback for `paint.brush`, including an end or cancel on overflow.
- Define shared material roles and exact labels for MaterialCraft and TextureCraft.
- Define the spaces and orientation of normal inputs for the `surface` shader interface.
