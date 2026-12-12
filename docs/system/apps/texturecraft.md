# TextureCraft · painting across surfaces

Revision 2 · 12 December 2026 · D22, D39, D56–D68, D76–D81, D83, D95–D96, D99, D102 and D105–D106, plus D108.
Design only. No implementation or measurements yet.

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

Generate `offers/texturecraft.desktop.json` and `offers/texturecraft.web.json` from the [adapter](../adapter.md).
Both targets offer the rows below except where the table names a target. Levels are the first adoption step.
Grades run from S for local wiring to XL for changes across pipelines.
Native sites identify integration points. Levels follow the [spine](../00-spine.md) and [kind contracts](../kinds.md).

| Kind | Slot | Native counterpart  | Level | Work and reason |
|---|---|---|---|---|
| `asset.brush@1.0` | Brush shelf and stencil presets | E/brush_preset_cmds.rs:17,37 | L0 | M · validate tips and channels |
| `asset.preset@1.0` | Export templates, smart masks and materials | E/preset_cmds.rs:164,185, E/smart_masks.rs:113,192, E/project_cmds.rs:39 | L0 | M · check dependencies |
| `asset.template@1.0` | New project choices | U/new_project_advanced.rs:75 | L0 | M · UV mode and schema |
| `asset.pattern@1.0` | Fill and alpha shelf | V/tile_pattern.rs:186 | L0 | M · physical scale |
| `asset.gradient@1.0` | Gradient control | C/layer.rs:1853 | L0 | S · check stops |
| `asset.palette@1.0` | ID swatches | U/dock.rs:1708 | L0 | M · stable IDs |
| `asset.lut@1.0` | Color filter lookup | E/filter_lib.rs:49 | L0 | M · declared domain |
| `asset.shader@1.0` | Raster shelf and viewport material | E/filter_lib.rs:27, R/lib.rs:5–11 | L0 | L · device requirements |
| `asset.model@1.0` | Local inference weights | Plugins window | L0 | M · validate profile and memory |
| `asset.mesh@1.0` | Project mesh selector | E/file_cmds.rs:249 | L0 | M · validate mesh |
| `asset.snippet@1.0` | Layer subtree insert | C/layer.rs:172 | L0 | M · remap anchors |
| `asset.macro@1.0` | Saved action sequence | E/commands.rs:110 | L0 | M · typed steps only |
| `asset.theme@1.0` | Display theme | U/lib.rs:518 | L0 | S · semantic tokens |
| `asset.workspace@1.0` | Per-mode layouts | U/docking.rs:94,154 | L0 | M · reconcile panels |
| `asset.locale@1.0` | Translated shelf labels | U/i18n.rs:117,128 | L0 | S · scope names |
| `asset.keymap@1.0` | Tool shortcuts | U/keymap.rs:118 | L0 | S · conflict check |
| `paint.brush@1.0` | Paint tool engine | E/painting.rs:619,633 | L1 | XL · ordering and replay |
| `material.node@1.0` | Procedural fill or mask | C/layer.rs:2185, V/eval.rs:4773 | L1 | XL · multi-plane dependencies |
| `raster.effect@1.0` | Content and mask filters | E/filter_lib.rs:49, C/layer.rs:1402 | L1 | L · neighbor invalidation |
| `raster.generator@1.0` | Layer generator | C/layer.rs:2185 | L1 | L · bake provenance |
| `raster.blend@1.0` | Layer channel blend | V/eval.rs:4795 | L1 | L · coverage and precision |
| `color.transform@1.0` | Color-only stack adjustment | C/channel.rs:117 | L1 | M · reject data |
| `mesh.effect@1.0` | Mesh preparation preview | E/file_cmds.rs:917 | L1 | XL · reviewed reproject |
| `doc.checker@1.0` | Set and map health | C/project.rs:953 | L2 | M · propose fixes |
| `asset.source@1.0` | Assets collection | U/docking.rs:30 | L2 | M · lazy previews |
| `io.importer@1.0` | Import resources | E/resource_cmds.rs:82,218 | L2 | M · roles and limits |
| `io.exporter@1.0` | Export Textures target | E/file_cmds.rs:415 | L2 | L · staged group |
| `io.codec@1.0` | Map encoders | F/export/mod.rs:376 | L2 | L · mip chain and alpha |
| `io.preview@1.0` | Shelf thumbnail | E/thumbs.rs:133 | L2 | M · preview isolation |
| `command@1.0` | Layer context and menu | U/menus.rs:303, U/dock.rs:1335 | L2 | M · current target |
| `ui.panel@1.0` | Window views | U/docking.rs:28,655 | L2 | M · mode-aware mounts |
| `ui.inspector@1.0` | Selected layer or tool details | U/dock.rs:1708,1970 | L2 | M · typed selection |
| `ui.param@1.0` | Pressure curve editor | U/dock.rs:1755 | L2 | M · cancel drafts |
| `ui.page@1.0` | Export and Settings pages | U/export_window.rs:1881, U/settings_window.rs:54 | L2 | M · keep footer |
| `ui.decorations@1.0` | Layer and mask warnings | U/dock.rs:394 | L2 | M · reuse row identity |
| `ui.status@1.0` | Bake and tile status | U/toolbar.rs:575 | L2 | S · progress only |
| `ui.overlay@1.0` | Seam or cage guides | U/viewport.rs:804 | L2 | L · depth and split view |
| `ui.lane@1.0` | Layer list row | U/dock.rs:394 | L2 | M · virtualized identity |
| `tool.pointer@1.0` | Projection and mask tools | U/toolbar.rs:44,272, E/session.rs:234 | L2 | L · capture and cancel |
| `job@1.0` | Baking or batch queue | U/bake_job.rs:6 | L2 | XL · stale map rejection |
| `hook.event@1.0` | Commit and publish notifications | E/session.rs:903 | L2 | M · order after commit |
| `hook.timer@1.0` | Asset refresh | E/resource_cmds.rs:138 | L2 | S · coalesce work |
| `hook.check@1.0` | Before export or save | E/file_cmds.rs:856,982 | L2 | M · bounded checks |
| `element.object@1.0` | Editable surface-attached guide | C/layer.rs:254, U/frame_gizmo.rs:83 | L3 | L · retain anchors |

Install inert shader data at L0. Shading starts at L1. Replay typed macros at L2.
At L3 add the panel extensions in section 5. For [MaterialCraft](materialcraft.md) review
archive export and import separately, validate versions and maps, and adopt as one native
edit with fresh IDs. A failed import leaves the exported file. Withhold guest transfer
until both hosts offer the same typed profile and [receipt protocol](../persistence.md#11-copy-drag-and-transfer).

### Extension offers

| Extension | Kinds and slots | Level |
|---|---|---|
| `canvas-read@1.0` | `paint.brush` on private stroke tiles | L1 |
| `pick3d@1.0` | `paint.brush` on paint targets | L1 |
| `pick3d@1.0` | `tool.pointer` in the mesh viewport | L2 |
| `mesh-maps@1.0` | `material.node`, `mesh.effect` and all three raster slots | L1 |
| `gpu-compute@1.0` | `material.node`, `raster.effect`, `raster.generator` on desktop | L1 |
| `inference@1.0` | `job` in the bake queue | L2 |
| `preview@1.0` | `command` with a staged edit | L2 |
| `batch@1.0` | `io.importer`, `io.exporter`, `command`, `job` on reviewed items | L2 |
| `view3d@1.0` | `tool.pointer`, passive `ui.overlay`, `ui.panel`, `ui.page` in the scene view | L2 |
| `view3d@1.0` | `element.object` on a surface | L3 |

The tables are exhaustive. The browser offer targets a cross-origin isolated build with a blocking session
worker. It uses host kernels and fragment passes, with no compute shader extension or native helper.
Desktop adds the compute extension and uses the kit gate for contained native variants. The host draws the
scene in both builds. No slot accepts `draw@1`, `rays@1`, `nest@1` or executable scripts. The network,
local-service and device brokers are refused (D67). A local `asset.source` can page bundled content or a
picked collection and hand a typed drop to the native importer.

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

- `image` reads ordered layers, masks, coverage and channel metadata. Use shared image edits for
  supported targets and §3 app commands for fill layers, instance creation and projection. Bind
  each command to the captured set, stack revision and affected IDs. Withhold unclassified policy edits.
- `graph` reads ordered material inputs, anchors and bake dependencies. Connect, disconnect or change an override.
- `scene` reads mesh, UV, tangent, transform and camera data. Keep UV replacement and reprojection in a reviewed host
  action.
- Use app commands for layer instancing policy, material links, bake settings, per-tile sizes and stroke adoption.
- Validate provisional references and locks before publishing. An anchor must refer to an available earlier result.
- An instance loop or incompatible final channel rejects the whole transaction.
- Use one private draft and publish through `E/session.rs:903`. Preserve prior selection on any error.
- Recheck project generation, set membership, permissions and history capacity before publication.
- On success publish one native undo record, one change set and affected plane identities.

### Revision 2 adapter boundaries

Use the [adapter ports](../adapter.md) and [shared limits](../limits.md). These are proposed changes at the
source sites in section 1. The kit owns the grants, workers and storage policy.

| Level | Native owner | Obligation |
|---|---|---|
| Before L0 | `F/project_file` and `C/project.rs` | Gate the format before recovery. Copy unknown placement frames and referenced content unchanged. |
| L0 | `U/windows.rs` | Mount kit installation, offline `.craftlicence` import and entitlement display. Separate `asset.mesh` from model weights. |
| L1 | `C/layer.rs`, `V/field_cache_key.rs`, `F/project_file` | Attach typed data and blob digests to the owner. Stamp the resolved inputs, range and time map. Share immutable blobs on copy. Mark changed inputs stale and bind requested ranges via `g.blob(name, range)`. |
| L1 | `V/eval.rs`, `R/gpu_composite`, `U/viewport.rs` | Lend buffers and the compute context, validate dependencies per output and keep device reservations through completion. Route all section 4 outputs through `Guarded`. |
| L2 | `C/project.rs`, `E/session.rs`, `E/layer_cmds.rs` | Pin revision for `query.project::<T>()` and `query.page()`. Release unpinned handles on page change. Check `tx.set_many` against the complete draft before one swap. |
| L2 | `U/bake_job.rs::BakeJob`, `B/bake_request.rs`, `E/session.rs` | Bind each Job run to one undo group. Commit units with `cx.checkpoint(&cursor)`. Show pause, cancel and explicit Resume. Reacquire handles and compare input stamps on resume and commit. |
| L2 | `E/session.rs`, `E/resource_cmds.rs` and `U/windows.rs` | Map project, library and user identities to `cx.store`. Separate evictable thumbnails from the durable index. Expose quota, inherited sensitivity and Clear. Gate `tx.set_placement_data` and `tx.placement_blob` by ownership or edit grant. |
| L2 | `U/export_window.rs`, `E/file_cmds.rs` and `U/web_files.rs` | Page picked roots with `FolderRef::list(page)`. Stop on `FileError::Changed` from `FileRef::read(range)`. Resolve a saved `Location` by name on user start. Desktop uses the broker ledger. Web uses picked files. A reviewed archive download is a user copy with no saved folder or verified file receipt. |
| L2 | `V/eval.rs`, `P/commit.rs`, `E/meshmap_cmds.rs` | Serve `cx.pixels` and `cx.stats` over pinned, isolated regions under `media.read`. Attach a tiled `RasterSource` from `cx.render(graph)` or a tile writer by reference to a layer, mask or channel. Reject stale or incomplete tiles. |
| L2 | `U/bake_job.rs`, `R/gpu_bake` | Route map analysis Jobs to the kit's `craft-nn-1` service with validated `asset.model` weights or a user-installed `.craftmodel`. Admit tensors and overlap. Compare tiled GPU and CPU fallback results. |
| L2 | `U/export_window.rs`, `U/dock.rs`, `U/viewport.rs` | Bind the page and canvas to one draft or placement and render `ui.preview` on the host. Route hover, hit parts, rest ticks and brush or colour changes to the active tool. |
| L2 | `F/export/staged_export.rs::StagedExport`, `E/file_cmds.rs` | Freeze names and identities for one `Publication`. Return file receipts only through the broker. |

A command ends its turn with `cx.open_page(page, Bind::Draft(draft.id()))`. The host keeps the draft until OK,
Cancel or a conflicting change (D102). A placement page uses `Bind::Placement(id)`. A `Preview` supplies a source,
overrides, region and scale. Showing the result grants no pixel read. `ui.overlay` only draws guides.
A cancelled Job can offer `JobEnd::Partial(result)` from completed units. Keep incomplete map groups private.
A resumed run starts a new instance and reads `cx.cursor::<T>()` once. Opening never starts a Job or recipe.
Use a render thread for scopes. The UI only submits requests and displays completed previews (D108).

### First 20 app commands

Classify each argument variant as Query, Edit or Job. Mark host-only actions separately and declare brokered I/O
effects.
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

### Admission and viewport shading

Declare `memory_max` under `memory.declared` (up to 4 GiB for a desktop Wasm Processor or Job).
Admit live buffers against `memory.pool` (one quarter of RAM by default, clamped to 1–16 GiB) or
`memory.pool.web` (1 GiB). Declare `device.step.alloc` (256 MiB by default, up to 2 GiB) and
`device.array` (64 MiB by default, up to 1 GiB). Admit steps against half the adapter budget, including scratch
and simultaneous branches. Prompt before a raise. Tile host kernels first. Refuse an indivisible step with the
requested and free bytes before dispatch. The core shader path is fragment only. Only declared desktop slots
can use compute passes, storage arrays, `Op::Sort`, `Op::Bin` and `Op::Scan`. Jobs submit graphs through `cx.render`.

Use the [surface interface](../compute.md) on `material.node` and `paint.brush`.
The host supplies world position and normal, a signed tangent basis, texture coordinates and view direction.
The shader returns typed material channels.
The viewport owns geometry, lighting, clipping, depth and picks. A missing shader, failed validation or
degenerate basis gives a labelled flat material. Preserve the selection and maps. The flat preview cannot
satisfy final output. Compare wrap seams with an unclipped repeated evaluation, one sample between edge centres.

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
Resolve actual dimensions per tile. The source range is 128 to 8192 px per side.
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
At L1 expose every `material.node` socket in [kinds §2.3](../kinds.md). Colour and Grey use raster layouts.
Vector2 and Vector3 preserve signed data and arity. Value keeps its declared type. Label carries nearest-sampled
`r32uint` identities. Spline uses f64 `path segments` and Mesh uses `mesh` with typed attributes. Declare input
and parameter dependencies per output. Resolve Repeat at graph edges separately from UV island adjacency.
For layer filters lend `input::Source::PreEffect`, `Coverage::Mask` and `Coverage::Selection` at the corresponding
stack point. Include selection epoch in the key. The L2 image draft stages mask writes and channel creation.
Keep the existing u16 sparse paint encoding distinct from composite precision and the dense bake format.

### Brush engines and dabs

The optional stroke stage maps samples to ordered samples. The optional dab stage maps samples to dabs.
Both stages run in compute. Keep typed state in order from press to release. Discard it at stroke end.
Use host behaviour for an omitted stage. Keep a deliberate gap distinct from omission in the replay fixture.
The host names `StrokeTarget::{Layer, Mask, Channel, Selection}` and checks the selected surface and role.
At `E/painting.rs:619,633` resolve a `paint.brush` binding before capture.
The Processor receives its target inputs from the host. It has no document API or session calls.
The separate `tool.pointer` entry can edit a path or a projection through a session transaction.

| Phase | Host responsibility | Entry input or output |
|---|---|---|
| Press | Capture project, save revision, set, layer or mask, channel subset, transforms, seed and grant generation | Resolved dynamics, declared sample source and scratch limit |
| Sample | Pick using `P/stroke.rs:13–29`, interpolate accepted samples in order and record misses | `Sample` carries time offset from press, position, pressure, optional tilt, rotation, speed and availability flags |
| Plan | Reserve bounded passes and staging before preview | Dabs or tile work with footprint and source reads |
| Preview | Draw local cursor immediately and reproject current private tiles | Ordered dab centres, size, angle, flow, colour and tip |
| Release | Drain accepted work, validate all output and publish once | Final sequence and materialized result |
| Cancel | Retire capture, discard private planes and late replies | No document delta |

For a 3D brush `pick3d@1` supplies the ordered [SDK hits](../sdk.md#56-paintbrush).
Bind each sample and fixed step to a part, topology revision, position, normal, UV and tile.
Require an actual material assignment in the selected set. Never authorize an unresolved hit by
falling back to set zero. Reproject smoothed samples against the frozen viewport. Test seven steps
with dabs at three and six. An empty batch at step four must leave the gap intact.
Keep triangle, tangent frame, visibility and symmetry lineage in host projection state. No brush can request
secondary rays. Use `tool.pointer` for editable path and stencil handles. Its `view3d@1` hits and `pick3d@1`
surface query share the same viewport revision. A tool can read an authorized mesh and stage a paint edit.
The existing public begin and continue signatures expose pressure. Add tilt and timing end to end.
Use normalized pressure in [0,1], tilt as two signed angles in radians and monotonic offsets from press.
Include availability flags. A mouse must not look like a pen reporting genuine zero pressure.
Keep sample order even when two events have equal timestamps. Split the path at surface misses.
Measure spacing in model units or declared texels. Accumulate residual phase through each batch.
For a stitch of fixed pitch across two resolutions, recompute radius in each destination grid.
Seed variation by stroke, dab ordinal and symmetry branch. The host duplicates and clips mirrored hits.
Never permit a dab to select an arbitrary layer or set.

Use ordered stroke math for smoothing and dab math for dynamics. The host stamps, blends and composites.
For particles integrate a fixed time step, emit stable IDs and cap active particles, age and emitted dabs.
Keep the particle state in host-owned stroke scratch. Compare different input batching against the same sample stream.
Require `canvas-read@1` for direct tile feedback. For clone, read a frozen source. For wet pickup or smudge, read the
preceding private draft after a barrier.
Treat composite, painted layer and display sample as separate sources. Require `media.read` for unrelated pixels.
Limit read neighborhoods and carried pigment. Bound total radius, affected tiles and pending bytes.
Reserve room for end and cancel. On overflow `End` commits the accepted part or `Cancel` discards everything. Never
silently drop samples.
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
Use `asset.snippet` for a copied material subtree with groups, masks, anchors, channels and required
bake slots. Reserve this app's `asset.template` for a new project. Bind `mesh-maps@1` through the
[shared port contract](../sdk.md#55-materialnode). Keep an unverified imported map visible as
user content. A required current bake must fail until its source and coverage can be proved.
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
For TC037, TC099 and the extended TC100 test keep the incoming mesh detached. Pin scale, orientation,
set assignments, UV revision and stroke space. Remap a UV stroke by chart correspondence and a
3D stroke by surface correspondence. A reused triangle number proves neither. Show unresolved
strokes and reject an ambiguous remap without touching the existing set. Only a reviewed host action
can replace the mesh, retire dependent maps and adopt reprojected paint together. Preserve the old
mesh and maps for undo. The base TC100 handoff supplies no automatic project creation or stroke edit.
For screen projection use depth-tested front hits and clip the footprint to covered faces.
For tri-planar projection blend axis samples by normalized normal weights in one declared space.
Transform normal detail back to the target tangent basis, including mirrored UV handedness.
For a warped decal store an editable control grid and reject inverted cells unless explicitly supported.
Retain the color and data interpretations of each stencil plane. Use the same projection at release.
On mesh reimport compare topology and UV fingerprints. Require a reviewed remap or retain old pixels.

### Bakers as jobs

A `job` selects slots, plans passes, reports progress and returns a checked map group.
Only native bakers own rays, acceleration data and queues. Jobs invoke the classified bake command.
Extend `B/bake_request.rs:7–18`, `B/lib.rs:8–25` and `R/lib.rs:29` with immutable input identities.
Resolve low and high groups, optional cage, per-texel offsets, skew, excluded tiles, basis and dimensions.
Show ambiguous or unmatched groups before scheduling. Respect each tile's actual size.
Bound sample count, distance, memory, iterations and outstanding work per job.

| Bake | Computation | Check |
|---|---|---|
| Normal from high poly | Host cage intersections and tangent conversion | A mirrored triangle flips the expected axis. Misses carry explicit coverage |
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
For TC020 and T9, `export.plan` takes a scoped set and ordered folder IDs. Return one pass per
folder with the resolved isolated stack, authorized dependencies, actual tiles and normalized file
names. Never toggle document visibility. Bind `file.exportTextures` to this reviewed revision and
destination. Reject a changed anchor, missing isolation or duplicate output before publication.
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
All chosen sets, tiles, mips and sidecars form one `Publication` with `Publish::AllOrNone` (D76). Review count,
bytes and exact overwrites. Check free space including backups. Stage on the destination volume. Move a new
folder or archive atomically. For an existing folder require [guarded recovery](../permissions.md#output).
Preserve externally replaced maps and block disputed targets. Issue a `Receipt` per file. Only a separate long
batch declaring `Publish::PerItem` can keep finished items, each a complete set. Document edits commit first
and remain undoable independently of file outcomes.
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
- Show port roles, unresolved links, thumbnail and bounded custom node controls. Do not expose arbitrary shader code
  editing.
- Use `U/viewport.rs:75–93` to distinguish 2D, 3D and split views. Each view has its own clip and transform revision.
- Convert logical points to surface UV, UDIM-local texels and atlas positions on the host.
- Resolve 3D camera rays to mesh hits. Project seams and tangent arrows with host depth clipping.
- Expose stencil frame handles via `U/frame_gizmo.rs:83,420` with numeric keyboard equivalents.
- Show immediate host cursor feedback. Coalesce hover events separately from ordered stroke samples.
- At L3 extend Layers with health badges and Properties with brush settings. Allow user replacement of the Properties
  body in Painting.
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
6. Keep opaque frames inline in the owning JSON slots. Store referenced fallback media as ordinary archive assets.
   Leave TCTX unchanged.
7. Pin public parameters, input roles, anchor keys, resource hashes and exact package digest.
8. A paint stroke materialized into pixels needs no live brush. Keep optional provenance separate from a dependency.
9. Record editable paths, replay mode and required source data. On resize disclose a pixel-only resample.
10. A missing filter keeps its original slot and parameters. Show the last valid preview with an explicit status.
11. Stop dependent export or flatten unless exact final coverage exists or the user explicitly bakes an available
    result.
12. Cover `F/project_file/mod.rs:366,396,560`, including smart material loading and parallel decode.
13. Route save tasks through `E/file_cmds/save_task.rs:24,42` and autosave through `U/lib.rs:1342`.
14. Keep the same committed revision in project metadata, pixels, replay, maps and the placement collection.
15. Reopen with no guest calls. Reject a malformed collection before recovery can discard live content.

## 7. Required changes

Grades describe effort from local wiring to changes across pipelines.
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
   Fail the last move and verify restoration of the reviewed originals.

### Changes in this app

The kit supplies lifecycle, bindings, buffers, limits, grants, view drawing, job scheduling and processor drivers.
Use `adapter.lines` (2,500 handwritten non-test Rust lines) for the adapter. The following items include native
features beyond that crate.

1. **M · manifests, desktop, web, CLI and plugin-adapter.** Attach one offer per target.
   Compare generated entries and reject unavailable shader, native and viewport actions on headless targets.
2. **S · U/menus.rs and windows.rs.** Replace the disabled Plugins action with the shared window.
   Install before opening a document. Keep the unavailable Python console out of the execution path.
3. **M · E/brush_preset_cmds.rs, preset_cmds.rs and U/shelf_menu.rs.** Absorb package presets into existing data
   readers.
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
   Inject a cross-set dab, excessive radius and overflow with Cancel. Verify zero committed blocks.
9. **L · E/painting/released_paint.rs, painting.rs and U/paint_release.rs.** Unify direct and prepared adoption checks.
   Revoke after the final sample with a deferred save. Both routes must cancel without a saved stroke.
10. **L · E/stroke_replay and F/project_file.** Persist host dabs, materialized pixels and resize policy.
    Remove the brush and compare reopened exports. Flag unsupported exact resizing.
11. **XL · V/eval.rs, below.rs, field_cache_key.rs and R/gpu_composite.** Integrate planned channel operations at all
    evaluators.
    Compare isolated tile and full output through a seam after changing only one upstream anchor.
12. **L · E/filter_lib.rs, C/layer.rs and F/mcmat.rs.** Bind dynamic filters, smart subtrees and procedural materials.
    Reuse a two-output MaterialCraft node and prove a changed second input preserves the first result.
13. **L · V/eval.rs and R/gpu_flatten.** Apply dependency validation to mask reads, layer and folder flatten.
    Disable a warm filter before flattening and reject replacement of the original stack.
14. **XL · B/bake_request.rs, region_bake.rs, R/gpu_bake and U/bake_job.rs.** Support map jobs with provenance.
    Compare regional and full cage correction, cancel late and undo a successful bake with all sources restored.
15. **L · U/docking.rs, dock.rs, toolbar.rs, frame_gizmo.rs and viewport.rs.** Add mode-aware UI, guides and tools.
    Validate a `surface` shader against a rotated mesh normal. Keep depth, clipping and picks native. Check unchanged
    export bytes.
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

[Earlier study](../../redesign/apps/texturecraft.md) · [100 cases](../../redesign/apps/texturecraft.tsv) ·
[paint work packages](../../redesign/pair/studio.md)

The [product study](../needs/material-texture-ani.md) and its
[independent check](../needs/checks/material-texture-ani.md)
supply ten product rows here. These are design judgements for local rewrites. The older inventory IDs identify
fixtures only. A supported algorithm still needs admission and proof on the requested grid.

**After revision 2, 5 buildable, 3 buildable with a stated loss, 2 blocked.** The checked split was 4, 4 and 2.

| Row | Result | Contract and remaining boundary |
|---|---|---|
| T1 · Stamp pack | Buildable | L0 tips and reusable patterns. The host commits native pixels. |
| T2 · Dynamic stitch | With loss | D17 and D81 give ordered phase and first hits. The shared dab has colour and tip, without independent material channels per dab. Use host tip channels. |
| T3 · Physical particles | With loss | Keep the check's tool route. Read mesh chunks and intersect in session code, then stage paint. D81 supplies pointer hits only. No secondary collisions in a shelf brush or native dab replay for the tool. |
| T4 · Smart materials | Buildable | Copy a local preset or snippet and remap anchors. |
| T5 · Stylised generators | Buildable | `material.node` reads baked position and normals via `mesh-maps@1`. |
| T6 · Painterly Filter | Buildable | Process colour and normals on distinct typed ports in one material group. |
| T7 · AutoBaker and projection | With loss | D58 and D76 cover current-project work. No disposable project per item or typed adoption of painted ray corrections. |
| T8 · Lit world normals | Blocked | D96 supplies geometry and typed outputs. [Compute §5](../compute.md) gives no painted-channel samplers or light list to the shader. A geometric normal display cannot reproduce this result. |
| T9 · Folder Exporter | Buildable, moved from loss | D63, D64 and D76. A user-started desktop run uses a saved destination, host-resolved grouping and one reviewed folder publication with file receipts. No plugin paths. |
| T10 · Live sync | Blocked | D67 refuses continuous transport and receiver control. A snapshot is a separate workflow. |

The [surface review](../needs/checks/material-workflows.md#texturecraft-inventory)
distinguishes all 100 inventory tasks from these product rows.

### Recommended inventory additions

| Add | Distinguishing check |
|---|---|
| Physical particle presets and a stamp pack | Separate secondary surface collisions from ordinary tip stamping. |
| Stylised material pack and Painterly Filter | Check baked inputs and colour plus normal results. |
| Local preview connection and online Assets dock | Exercise both broker refusals separately from offline shelf content. |
| Amend TC019, TC048 and TC049 | Automation of built-in bakers differs from the two outside-app correction examples. |
| Amend TC097 and TC098 | Require painted normals for the lit shader. Keep autosave and recovery under host control. |

## 9. First five plugins to prove

1. **Crack stamps, TC044.** Install without running code and paint distinct height, normal and opacity samples.
2. **Seam stitches, TC046.** Preserve pressure, tilt and pitch across mixed sizes. Revoke on both release routes.
3. **Painterly normals, TC042.** Drive a live normal filter from albedo and test selective anchor invalidation.
4. **Cage baker, TC019.** Bake normals, AO and curvature together. Cancel, retry, undo and verify source identity.
5. **Packed folder exporter, TC020 and TC088.** Isolate groups without visible changes and verify staged bytes in
   desktop and browser output.

## 10. Risks and open questions

1. **Input delay.** Compare p50 and p95 sample-to-cursor and sample-to-pixel times against native strokes at 2K and 4K.
2. **Coverage leakage.** Paint two sets sharing 1001, a hole at 1002 and a lower-resolution 1003. Compare every
   untouched block.
3. **Feedback ordering.** Repeat particle and wet strokes with different batch sizes. Compare dab IDs and final bytes.
4. **Memory pressure.** Measure peak copy-on-write blocks, GPU scratch and retained history under simultaneous brush
   and bake.
5. **Tangent handling.** Compare angular error on mirrored islands in CPU, hardware and software-device paths.
6. **Save races.** Inject disable between device completion and adoption. Check both release routes and all deferred
   requests.
7. **Replay loss.** Remove the package, resize a pixel-only layer and verify disclosure and unchanged original pixels
   on cancel.
8. **Output fidelity.** Decode every mip of a sparse material after a canceled attempt. Compare channel ordering,
   padding and filenames.

## 11. First work packages

Reuse EffectCraft's offer and consent harness, record round trip, guarded sinks, tile comparisons and revocation
fixture. Reuse the first MaterialCraft node without changing its package. Record input latency, peak live bytes,
preview and final digests against native equivalents.

1. **Format and shelf.** Gate v5 before L0. Preserve a future placement and its media after recovery. Require
   old-reader refusal. Paint a static stamp over a hole and compare untouched tiles after removal.
2. **Stroke and release.** At L1 replay the same stitch in batches of 1, 7 and 64 samples across unequal tiles.
   Check an empty interval, spacing and a surface miss. Revoke before both release routes. Compare End with Cancel.
   Require one undo on success and unchanged pixels on cancellation. A second-surface hit is a separate tool proof.
3. **Material group.** Change roughness alone on a mirrored mesh. Verify untouched outputs stay cached. Inject
   an invalid normal and require every affected sink to reject it. Remove the shader and compare committed maps.
4. **Bake and tools.** At L2 pin the cage and mesh. Change a source mid-run and refuse adoption. Resume a valid
   checkpoint and undo once. Exercise the particle tool against two islands and disclose its replay loss.
5. **Delivery and recovery.** Export 21 sets of five maps each. Fail the last move and verify rollback.
   Repeat with an externally replaced map. Keep the replacement and block retry until reconciled.
   Decode every packed lane after a successful retry. Compare the browser archive without issuing a
   publication receipt for a download request. At L3 disable a replacement
   during a drag and verify native focus and the saved guide fallback.
