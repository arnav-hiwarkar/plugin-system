# MaterialCraft · procedural materials

Revision 2 · 12 December 2026 · D22, D39, D56–D68, D76–D81, D83, D95–D96, D99, D102 and D105–D106, plus D108.
Design only. No implementation or measurements yet.

An author should be able to ship ten linked graphs, a new noise operator and a graph layout tool
in one `.craftplugin`. Installing the graphs must never activate the tool.

## 1. Snapshot

MaterialCraft is a procedural material graph editor. The reference ecosystem is Substance 3D Designer.
Evidence at `plugins-materialcraft` revision `66008fcf601f`.
Paths start at that repository. C, E, V, N, F, R and U abbreviate
`crates/{core,engine,eval,nodes,formats,render,ui-egui}/src` respectively.
The [seam survey](../research/app-seams.md) and [slot survey](../research/ui-audit.md) give the wider call paths.

| Area | Source evidence |
|---|---|
| Desktop and browser | `apps/materialcraft/src/main.rs:261` and `apps/materialcraft-web/src/web.rs:18,58` launch the editor. The latter uses WebRunner. |
| Workspace | `Cargo.toml:64,68,105,171` selects the UI, wgpu and the egui fork. The seven package names follow `materialcraft-<directory>` in each crate’s `Cargo.toml:2`. |
| Lock | `Cargo.lock:1595–1597,2243–2245,7281–7282` locks craft-ui 0.1.0 from craft-libs `038a272f9c08`, egui 0.37.0 `079906a4e03f` and wgpu 30.0.1. `craft-gpu` comes from a separate `b8c299587211` at `Cargo.lock:1214–1216`. |
| Commands | `E/commands.rs:12,50,107` defines static `CommandSpec`, the list and dispatch. I count 137 distinct literal IDs in engine source using the seam survey method. |
| Document | `C/package.rs:8–27` contains graphs, folders, resources and linked packages. `C/graph.rs:16,34–66` shares GraphData by Arc. `C/node.rs:10–35` stores a definition string, bindings, functions, base and position. |
| Identity | `C/node_id.rs:4` and `E/session.rs:70,266` give local NodeId and selection. `C/package.rs:68,76` looks up graphs by index or name. |
| Storage | `F/project.rs:13–21,83,113–160` reads a ZIP with one root SBS XML and referenced members. `E/file_cmds.rs:249,359` also supports loose documents. |
| Undo | `E/document_history.rs:6,13` and `E/session.rs:282–318,346,431` provide snapshots, gesture merging, groups and cancellation. |
| Cook | `N/catalog.rs:5`, `N/node_definition.rs:5–22` and `N/lib.rs:42–43` register static definitions with a function pointer. `V/graph_calls.rs:118–127` drives synchronous and sliced work. |
| Preview | `R/lib.rs:3–5,26–36` exposes CPU scene rendering and a native blur executor. `V/node_execution.rs:37–40` supplies a magenta error image. |
| Plugins | `U/plugin_manager.rs:10–29` shows an unsupported manager. Replace the stub. There is no executable entry route in that dialog. |

Do not infer browser shader support from the wgpu lock.
Bind the [engine](../engine.md) to a worker for browser sessions and advertise only tested execution paths.
Keep the CLI usable without a window.

## 2. Kinds hosted and slots

Generate `offers/materialcraft.desktop.json` and `offers/materialcraft.web.json` from the [adapter](../adapter.md).
Both targets offer the rows below except where the table names a target. Levels are the first adoption step.
Grades estimate integration difficulty, from local S to cross-pipeline XL.
See [kinds](../kinds.md) for contracts.

| Kind | Slot | Native counterpart  | Level | Work and reason |
|---|---|---|---|---|
| `asset.preset@1.0` | Graph preset picker | E/graph_cmds.rs:46 | L0 | S · check exposed IDs |
| `asset.pattern@1.0` | Library pattern inputs | E/node_library.rs:213 | L0 | M · repeat and scale |
| `asset.gradient@1.0` | Gradient property | N/atomic/gradient_map.rs:7–15 | L0 | S · validate stops |
| `asset.palette@1.0` | Color property swatches | U/docking.rs:370 | L0 | S · tag color space |
| `asset.lut@1.0` | Color node lookup | N/atomic/gradient_map.rs:30 | L0 | M · domain and interpolation |
| `asset.template@1.0` | New graph and editable packs | E/file_cmds.rs:54 | L0 | M · copy closure |
| `asset.snippet@1.0` | Insert graph fragment | E/edit_cmds.rs:17 | L0 | M · remap wires |
| `asset.model@1.0` | Local inference weights | Plugins window | L0 | M · validate profile and memory |
| `asset.mesh@1.0` | 3D model chooser | E/view_cmds.rs:54 | L0 | M · mesh limits |
| `asset.shader@1.0` | Raster filter, generator or viewport material | U/graph/add_node_menu.rs:2, R/preview.rs | L0 | L · validate interface before use |
| `asset.theme@1.0` | Theme picker | U/theme.rs:95 | L0 | S · semantic colors |
| `asset.workspace@1.0` | Window layouts | U/docking.rs:85,121 | L0 | M · protect Graph |
| `asset.keymap@1.0` | Graph shortcuts | U/commands.rs:23 | L0 | S · reserve chords |
| `asset.locale@1.0` | Translated library labels | U/i18n.rs:48,70 | L0 | S · namespace strings |
| `material.node@1.0` | Add Node and wire search | N/catalog.rs:5, U/graph/node_search.rs:37 | L1 | XL · nested typed outputs |
| `raster.effect@1.0` | One-input image filter | V/node_execution.rs:511 | L1 | L · halo and precision |
| `raster.generator@1.0` | Image source | N/node_definition.rs:19 | L1 | M · inherit graph size |
| `raster.blend@1.0` | Two images and a mask | N/atomic/blend.rs:10 | L1 | M · port roles |
| `color.transform@1.0` | Color conversion node | N/cook_context.rs:50 | L1 | M · forbid data inputs |
| `expr.function@1.0` | Function operator search | V/parameter_function.rs:21 | L1 | L · pure typed evaluation |
| `mesh.effect@1.0` | Displace preview mesh into maps | R/preview.rs:27,65 | L1 | XL · geometry buffers and determinism |
| `vector.generator@1.0` | Path source or operation | F/lib.rs:29, E/resource_commands.rs:11 | L1 | L · add spline values |
| `vector.effect@1.0` | Path source or operation | F/lib.rs:29, E/resource_commands.rs:11 | L1 | L · add spline values |
| `asset.source@1.0` | Library collection | E/node_library.rs:140,213 | L2 | M · lazy thumbnails |
| `doc.checker@1.0` | Graph findings | E/graph_property_commands.rs:10 | L2 | M · resolve wire fixes |
| `io.importer@1.0` | Import image, path or mesh | F/lib.rs:4–8,23 | L2 | L · bounded decoding |
| `io.exporter@1.0` | Export Outputs profile | E/material_bake.rs:102 | L2 | L · staged group |
| `io.codec@1.0` | Map output encoding | F/lib.rs:23,27 | L2 | M · byte validation |
| `io.preview@1.0` | Library thumbnail | U/preview_disk_cache.rs:62 | L2 | M · isolate preview |
| `command@1.0` | Tools, graph context and shortcut | U/menus.rs:48, U/graph/context_menu.rs:17 | L2 | M · check target again |
| `ui.panel@1.0` | Window menu dock | U/docking.rs:29,41,361 | L2 | M · persistent keys |
| `ui.inspector@1.0` | Selected node detail tab | U/docking.rs:370 | L2 | M · selection changes |
| `ui.param@1.0` | Custom parameter editor | U/docking.rs:370 | L2 | M · shared draft |
| `ui.page@1.0` | Export or Preferences page | U/export/mod.rs:63, U/preference/mod.rs:40 | L2 | M · protected actions |
| `ui.decorations@1.0` | Node diagnostics | U/graph/canvas.rs:131,372 | L2 | M · visible nodes only |
| `ui.status@1.0` | Cook status | U/toolbar.rs:29 | L2 | S · latest revision |
| `ui.overlay@1.0` | Graph and map guides | U/graph/canvas.rs:30, U/view2d/viewport.rs:315 | L2 | M · coordinate transforms |
| `tool.pointer@1.0` | Curve pen and viewport gizmos | U/view2d/viewport.rs:288, U/view3d/tool.rs:3 | L2 | L · capture and rollback |
| `job@1.0` | Bake or export queue | E/session.rs:500 | L2 | L · pinned snapshots |
| `hook.event@1.0` | Graph or output changed | E/session.rs:346, V/graph_calls.rs:127 | L2 | M · accepted results only |
| `hook.timer@1.0` | Library refresh | E/node_library.rs:135 | L2 | S · coalesce work |
| `hook.check@1.0` | Before publish or save | E/material_bake.rs:66, E/file_cmds.rs:430 | L2 | M · bounded decisions |
| `element.object@1.0` | Live graph annotation | C/graph.rs:47–51 | L3 | L · retain drawing and anchors |

Install inert shader data at L0. Shading starts at L1.
At L3 add the panel extensions in section 5 and reviewed material archive exchange.

### Extension offers

| Extension | Kinds and slots | Level |
|---|---|---|
| `outputs@1.0` | `raster.effect`, `raster.generator`, `raster.blend` in the graph | L1 |
| `mesh-maps@1.0` | `material.node`, `mesh.effect` | L1 |
| `gpu-compute@1.0` | `material.node`, `raster.effect`, `raster.generator` on desktop | L1 |
| `inference@1.0` | `job` in the material queue | L2 |
| `preview@1.0` | `command` with a staged edit | L2 |
| `batch@1.0` | `io.importer`, `io.exporter`, `command`, `job` on reviewed items | L2 |
| `view3d@1.0` | `tool.pointer`, passive `ui.overlay`, `ui.panel`, `ui.page` in the scene view | L2 |

The tables are exhaustive. The browser offer targets a cross-origin isolated build with a blocking session
worker. It uses host kernels and fragment passes, with no compute shader extension or native helper.
Desktop adds the compute extension and uses the kit gate for contained native variants. The host draws the
scene in both builds. No slot accepts `draw@1`, `rays@1`, `nest@1` or executable scripts. The network,
local-service and device brokers are refused (D67). A local `asset.source` can page bundled content or a
picked collection and hand a typed drop to the native importer.

## 3. Document API

Use the [common model, families and app commands](../document-api.md).
Use [Graph §7.8](../document-api.md#78-graph) for shared graph operations. Keep evaluator handles private.
A MaterialCraft `Package` below is an authoring document. The installed plugin package has a separate identity.

| Common node | Properties and children |
|---|---|
| Document | Name, revision, folders, resource descriptors and graph roots |
| Folder | Name, description, child order |
| Material graph | Stable key, identifier, width, height, seed, format, tile axes, outputs and exposed inputs |
| Function graph | Argument types, local variables, result type and operation nodes |
| Pattern graph | Root, bounded subdivision, switch and iteration nodes |
| Node | Definition, placement, label, position, disabled flag, base values and parameter children |
| Parameter | ID, type, literal, inheritance mode, binding or function reference and evaluated value |
| Port | ID, direction, order, type, required flag, usage, color and sampling |
| Connection | Source and destination port references, owned by graph |
| Graph instance | Referenced graph, pinned linked resource and per-instance overrides |
| Resource | Digest, role, dimensions, space and source availability |
| Frame, comment, pin | Bounds, text, target and display order |
| Scene | Preview mesh, camera and assigned output roles |

Expose containment once. Represent wires, dependencies and parameter links as references.
Use document, persistent graph key and local NodeId together. Return scoped handles to plugins.
Include nested invocation context for resolved values. Selecting a definition differs from selecting its caller.
Allocate new keys on paste and remap internal references. Reject a dangling external link unless resolved explicitly.

### Family operations

- `graph` reads topology, ordered ports, node extents, upstream dependencies and operation signatures in pages.
- Use [graph §7.8](../document-api.md#78-graph) for add, connect and disconnect. Lower the
  corresponding native commands through the same validation. A replacement disconnects and reconnects
  in one draft. Use scoped common edits for duplication and deletion.
- Use the §3 app commands for layout, exposed values, functions and extraction. Do not promise frame
  creation or output-role changes without a classified binding.
- Validate direction, cardinality, type and graph-wide cycles on the finished draft.
- `image` offers bounded map reads and resolved metadata. No editable layer stack.
- `scene` offers mesh, UV sets, camera and material assignments for a selected preview or bake.
- `vector` offers typed paths and bounded sampling for imported art and authored curves.
- Keep model-specific publish rules, pattern operators and resource linking in app commands.

### Revision 2 adapter boundaries

Use the [adapter ports](../adapter.md) and [shared limits](../limits.md). These are proposed changes at the
source sites in section 1. The kit owns the grants, workers and storage policy.

| Level | Native owner | Obligation |
|---|---|---|
| Before L0 | `F/project.rs` and `C/graph.rs` | Gate the format before recovery. Copy unknown placement frames and referenced content unchanged. |
| L0 | `U/plugin_manager.rs` | Mount kit installation, offline `.craftlicence` import and entitlement display. Separate `asset.mesh` from model weights. |
| L1 | `C/node.rs`, `V/cache_key.rs`, `F/project.rs` | Attach typed data and blob digests to the owner. Stamp the resolved inputs, range and time map. Share immutable blobs on copy. Mark changed inputs stale and bind requested ranges via `g.blob(name, range)`. |
| L1 | `V/node_execution.rs`, `V/gpu_work.rs`, `R/preview.rs` | Lend buffers and the compute context, validate dependencies per output and keep device reservations through completion. Route all section 4 outputs through `Guarded`. |
| L2 | `C/graph.rs`, `E/session.rs`, `E/connection_commands.rs` | Pin revision for `query.project::<T>()` and `query.page()`. Release unpinned handles on page change. Check `tx.set_many` against the complete draft before one swap. |
| L2 | `E/material_bake.rs`, `E/document_history.rs`, `U/export` | Bind each Job run to one undo group. Commit units with `cx.checkpoint(&cursor)`. Show pause, cancel and explicit Resume. Reacquire handles and compare input stamps on resume and commit. |
| L2 | `E/session.rs`, `E/node_library.rs` and `U/plugin_manager.rs` | Map project, library and user identities to `cx.store`. Separate evictable thumbnails from the durable index. Expose quota, inherited sensitivity and Clear. Check `common::OwnData` and ownership for `tx.set_placement_data` and `tx.placement_blob`. |
| L2 | `U/native_dialogs.rs`, `E/file_cmds.rs` and `U/web_files.rs` | Page picked roots with `FolderRef::list(page)`. Stop on `FileError::Changed` from `FileRef::read(range)`. Resolve a saved `Location` by name on user start. Desktop uses the broker ledger. Web uses picked files. A reviewed archive download is a user copy with no saved folder or verified file receipt. |
| L2 | `V/graph_calls.rs`, `E/material_bake.rs` | Serve `cx.pixels` and `cx.stats` over pinned, isolated regions under `media.read`. Attach a tiled `RasterSource` from `cx.render(graph)` or a tile writer by reference to a map resource. Reject stale or incomplete tiles. |
| L2 | `E/material_bake.rs`, `R/compute` | Route photo reconstruction Jobs to the kit's `craft-nn-1` service with validated `asset.model` weights or a user-installed `.craftmodel`. Admit tensors and overlap. Compare tiled GPU and CPU fallback results. |
| L2 | `U/export`, `U/graph/canvas.rs`, `R/preview.rs` | Bind the page and canvas to one draft or placement and render `ui.preview` on the host. Route hover, hit parts, rest ticks and brush or colour changes to the active tool. |
| L2 | `E/file_cmds.rs`, `E/material_cmds.rs` | Freeze names and identities for one `Publication`. Return file receipts only through the broker. |

A command ends its turn with `cx.open_page(page, Bind::Draft(draft.id()))`. The host keeps the draft until OK,
Cancel or a conflicting change (D102). A placement page uses `Bind::Placement(id)`. A `Preview` supplies a source,
overrides, region and scale. Showing the result grants no pixel read. `ui.overlay` only draws guides.
A cancelled Job can offer `JobEnd::Partial(result)` from completed units. Keep incomplete map groups private.
A resumed run starts a new instance and reads `cx.cursor::<T>()` once. Opening never starts a Job or recipe.
Use a render thread for scopes. The UI only submits requests and displays completed previews (D108).

### First 20 app commands

Generate signatures from typed metadata beside `CommandSpec`. Parameter help text cannot authorize a call.
Classify argument variants as Query, Edit or Job. Mark host-only actions separately and declare brokered I/O effects.
Strip source paths from reads. Convert file arguments to picker handles at the gate.
Keep save, close, history, raw clipboard and library reconfiguration host-only.
Diff the initialized registry on desktop, browser and headless targets against the classification.
Fail closed on new IDs, nested unclassified actions or unavailable targets.

| # | Current ID | Proposed exposure | Declaration |
|---|---|---|---|
| 1 | `graph.properties` | Read size and inheritance | `E/graph_property_commands.rs:10` |
| 2 | `graph.node.info` | Read typed sockets | `E/node_info_commands.rs:10` |
| 3 | `graph.node.parameterInfo` | Read ranges and bindings | `E/parameter_function_commands.rs:32` |
| 4 | `graph.function.variables` | Read visible variables | `E/function_variable_commands.rs:9` |
| 5 | `material.info` | Read interface without evaluating | `E/material_bake.rs:17` |
| 6 | `graph.node.add` | Stage definition and initial position | `E/node_cmds.rs:16` |
| 7 | `graph.node.move` | Stage many positions | `E/node_cmds.rs:24` |
| 8 | `graph.connect` | Stage a typed edge | `E/connection_commands.rs:10` |
| 9 | `graph.disconnect` | Stage target disconnection | `E/connection_commands.rs:18` |
| 10 | `graph.node.param` | Stage checked value | `E/node_cmds.rs:28` |
| 11 | `graph.node.base` | Stage inheritance change | `E/node_cmds.rs:37` |
| 12 | `graph.exposed.add` | Stage a new public input | `E/exposed_input_commands.rs:21` |
| 13 | `graph.node.bind` | Stage binding by input ID | `E/parameter_function_commands.rs:30` |
| 14 | `graph.function.set` | Stage checked function DAG | `E/function_commands.rs:8` |
| 15 | `graph.pattern.set` | Stage bounded pattern tree | `E/pattern_graph_commands.rs:8` |
| 16 | `graph.instance.add` | Stage a resolved child | `E/graph_instance_commands.rs:23` |
| 17 | `graph.createFromSelection` | Stage extraction and relinking | `E/graph_cmds.rs:52` |
| 18 | `graph.preset.apply` | Stage exposed override set | `E/graph_cmds.rs:46` |
| 19 | `material.cook` | Job over pinned inputs | `E/material_bake.rs:26` |
| 20 | `file.export` | Brokered job to a chosen destination | `E/file_cmds.rs:37` |

Use `E/session.rs:282` once to adopt the private graph.
Check the complete result schema and current revision before the swap.
A failed final edge must leave selection, history, linked resources and scheduled cooks untouched.
Publish one change event after adoption. Emit output events only after current results arrive.
CLI, control and MCP preserve caller origin through `U/control.rs:75,115` and `apps/materialcraft-cli/src/main.rs:392`.
A plugin cannot invoke an automation transport or impersonate a keyboard activation.

## 4. Compute integration

### Admission and viewport shading

Declare `memory_max` under `memory.declared` (up to 4 GiB for a desktop Wasm Processor or Job).
Admit live buffers against `memory.pool` (one quarter of RAM by default, clamped to 1–16 GiB) or
`memory.pool.web` (1 GiB). Declare `device.step.alloc` (256 MiB by default, up to 2 GiB) and
`device.array` (64 MiB by default, up to 1 GiB). Admit steps against half the adapter budget, including scratch
and simultaneous branches. Prompt before a raise. Tile host kernels first. Refuse an indivisible step with the
requested and free bytes before dispatch. The core shader path is fragment only. Only declared desktop slots
can use compute passes, storage arrays, `Op::Sort`, `Op::Bin` and `Op::Scan`. Jobs submit graphs through `cx.render`.

Use the [surface interface](../compute.md) on `material.node`. The host supplies world position and normal,
a signed tangent basis, texture coordinates and view direction.
The shader returns typed material channels.
The viewport owns geometry, lighting, clipping, depth and picks. A missing shader, failed validation or
degenerate basis gives a labelled flat material. Preserve the selection and maps. The flat preview cannot
satisfy final output. Compare wrap seams with an unclipped repeated evaluation, one sample between edge centres.

Use the [shared compute paths](../compute.md). Keep the document graph separate from the plan for one cook.
A graph can contain hundreds of placements while a requested output touches only a few.

### Definition and resolution

1. Merge built-ins from `N/catalog.rs:5–11`, linked graph interfaces and owned entry descriptions in a session snapshot.
2. Qualify each definition by source and stable ID. Reserve built-in IDs. Fail a conflicting registration as a unit.
3. Store immutable input and output order, primary input, bypass input, generator flag, schema, defaults and help.
4. Resolve `Node.def` against the placement pin. The displayed label never selects the implementation.
5. Hand one snapshot to inspector, graph validation, nested calls, preview, export and automation.
6. Hold old descriptions only while leased. Revoke dispatch and discard late results on disable.

Extend `N/port_kind.rs` and `C/value_type.rs` to expose all [material sockets](../kinds.md) at L1.

| Socket | Boundary |
|---|---|
| Colour, Grey | Scene-linear premultiplied RGBA f32 or single f32. Mark non-colour maps `ColourTag::Data`. |
| Vector2, Vector3 | Signed float data with exact arity and no colour conversion. |
| Value | Match the declared type without truncation. |
| Label | Nearest-sampled `r32uint` identity, including across node and cache boundaries. |
| Spline | `path segments` with f64 cubic anchors, handles, kinds, contour order, closure and fill rule. |
| Mesh | `mesh` with origin, positions, normals, indices and typed attributes. Validate UVs and tangent sign. |

Resolve a native polymorphic port to a concrete socket before planning. Each `MaterialNode` output declares
a conservative set of dependencies as in [SDK §5.5](../sdk.md#55-materialnode).
Validate transitive reads before dispatch. When colour and height both use a mask, changing it must
invalidate both. A curvature-only output that cannot observe the mask stays reusable. A `mesh-maps@1`
binding must match the baked mesh, UVs, basis, map role and coverage before any cache lookup.
Volume buffers remain outside the offer. Treat a disconnected optional input distinctly from a connected black plane.
Fail incompatible edges before starting the evaluator. A temporary diagnostic image cannot satisfy an input.

### Size, precision and sampling

Reuse `V/node_execution.rs:128–162,202–230` and `V/resolved_base_parameters.rs:7–65`.
Resolve parent overrides, primary wired input, node base functions and parameter functions before calling plan.
Respect `RelativeToInput`, `RelativeToParent` and `Absolute` in `C/size_mode.rs:6–35`.
For relative sizes add signed per-axis log2 offsets. Preserve exponent underflow through one-texel intermediates.
An input-free generator uses the parent. Cap preview allocation after resolving authored dimensions.
Pass both requested extent and actual raster extent, pixel ratio and physical pixel size.
Use the existing inheritance resolver for format, including the U16 generator default in `C/output_format.rs:6–13`.
Retain U8, U16, F16 and F32 as storage semantics. Promote working planes before dispatch.
Quantize once on storage via `V/node_execution.rs:522–526`. A declared intermediate precision boundary prevents fusion
across it.
Test two successive U8 rounds against a float-only chain with values straddling a quantization boundary.
Resolve seed as u32 with parent-relative wrapping. Do not derive it from scheduling order.
Require Repeat support at graph edges. Read both wrap flags from the resolved base. `N/cook_context.rs:62` resolves
them separately.
The aggregate tile flag at `V/node_execution.rs:230` loses single-axis repeats.

### Planning and execution

- Attach `material.node` where `V/node_execution.rs:511` calls the built-in cook.
- Adapt `raster.generator`, `raster.effect`, `raster.blend` and `color.transform` to fixed node interfaces.
- Resolve `expr.function` in `V/parameter_function.rs:21` with typed arguments and bounded pure evaluation.
- For pixel functions compile the function DAG once, then evaluate vectors over a region. Never call the session per
  pixel.
- Execute path generators and modifiers before rasterization. Flatten curves at the requested output scale.
- Execute `mesh.effect` on a resolved mesh buffer. Feed its result through host UV rasterization.
- `crates/geom/src/gbuffer.rs:16–32` supplies triangle indices and barycentrics. Preserve uncovered texels explicitly.
- A bake Job freezes meshes, cage, basis and roles for native baking or bounded CPU work. It has no ray service.
- Build acceleration data once per mesh digest. Stage related normal, AO and curvature maps together.
- A `graph` plan handles standard blur, warp, compositing, noise, distance and resampling.
- A `shader` implements a bounded pixel program, scatter or ray march on a host device.
- A `kernel` handles custom SIMD tile math or exact component labeling.
- A `native` pass requires a qualified helper and separate grant. Decline unavailable variants during binding.

Start from the requested port and region in `V/prepared_graph.rs:17–44`.
Walk backward through each pass, expanding the read rectangle by filter reach in source coordinates.
Split wrapped regions at each enabled axis. Clamp or pad only per the declared sampler.
Use full-image coordinates for noise and splats. Assign random numbers by seed, cell and stable instance ordinal.
For an unbounded warp require the whole source or reject the job before allocation.
Crop writes to the owned interior. Verify region coverage and byte stride before accepting a tile.

For global flood fill, label local components first.
Collect border equivalences, including wrapped edges, in canonical order.
Use the kit’s `components` rule. Reserve zero for background and use one plus the minimum row-major index.
Reject a grid whose largest possible label exceeds u32, even when individual tiles fit.
Use a barrier before downstream per-cell reductions. Reject work that exceeds retained-label budgets.
For depth splats use a stable instance tie break. For iterative erosion use separate input and output per iteration.
Bound iterations, fan-out and total scratch across the whole plan.

### Subgraphs, scheduling and caching

Resolve linked and nested calls via `V/graph_instance.rs:5,20,44`.
Reject recursive references across documents, functions and referenced graph packs.
Expose a child input once with stable ID, range, units, default, group and description.
The parent binds by ID. Apply instance overrides in the caller's context and retain each output's resolved base.
A preset stores parameters, optional state and stages. Apply `PresetMode::{Merge, Replace}`. An unknown ID survives a
save and requires review before conversion.

Preserve focus and downstream cost ordering at `V/branch_schedule.rs:16,49,110`.
Use observed cost when available. Estimate first-run work from plan dimensions and passes.
Reserve instance memory, halo, scratch and output bytes before dispatch. Avoid a nested worker pool per branch.
The sliced path yields between bounded batches. Cancel the engine call on deadline and release its leases.
A failed branch marks dependent outputs failed. Independent previews may still complete.

Extend `V/cache_key.rs:12,30` and `V/node_execution.rs:279–321` before any reuse.
Include package digest, entry, schema, semantic profile, resolved values and dependency digests by output.
Include child interface, parent extent, seed, axis wrapping, channel semantics, sampler, region, quality and output
storage.
Use content digests across sessions. Allocation identity is valid only within a live immutable allocation.
Partition private drafts, thumbnails and deliverable results. Check binding generation on every hit.
Charge intermediates alongside the native `V/cache.rs:44` default of 256 MiB.
An 8192 × 8192 px RGBA32F surface alone takes 1 GiB. Stream or refuse if a full buffer is indispensable.

Account for host submissions in `V/gpu_work.rs:16`.
Validate WGSL bindings and resource limits in the kit. Keep resident passes together.
Key pipelines by device capabilities, shader digest, layout and formats. Invalidate on device loss.
Match integer labels exactly and compare floating shader output against the declared tolerance.
For strict deterministic delivery require the pinned deterministic path and compare repeated output bytes.
Never substitute a different algorithm after device failure. A qualified software device may run the same shader.

### Output paths

For M9 and MC092, page `doc.graph()?.ports(node)?` on the resolved instance. Match enabled,
connected outputs to the chosen material definition by declared usage and compatible type.
One output can feed several roles. Report unmapped roles and require a reviewed choice on collisions.
Read raster outputs through `cx.pixels` on the admitted port target with `media.read`. Preserve
units, colour and normal conventions. Reject an empty mapping, stale result or missing required map
before publishing XML with its referenced files. The existing `material.cook` summary cannot
supply this input. MC100 requires editable graph exchange. Report the first unsupported node,
unit conversion or edge. Never replace the requested graph with a bake without a new review.

| Path | Required integration |
|---|---|
| Image collection | `E/file_cmds.rs:453,464` checks each requested output before encoding. Preserve depth, role, transfer, alpha and normal orientation. |
| Map profiles | `E/material_bake.rs:92,102,201` covers collected and streaming delivery, plain maps, OpenPBR roles and MaterialX sidecars. |
| Directory | `E/file_cmds.rs:499–520` stages names and publishes files. Reserve the complete normalized name set first. |
| Save 2D image | `U/native_dialogs.rs:406–410` checks provenance before encoding EXR as F32 or requesting U16 for other formats. |
| Control screenshot | `U/control.rs:215,784` identifies preview PNGs. Preserve missing-node warnings in the response. |
| Queued and browser | `U/export/mod.rs:254,277,390,457` and `U/web_files.rs:160–169` take the immutable export snapshot. Verify the complete archive before offering a host download. Omit group publication without a qualified sink. |
| Material | `E/material_cmds.rs:12–25,44–54` and `F/material/archive.rs:12,31` publish a root and its closure. Validate every nested dependency. |
| Transfer | Keep `file.sendToTextureCraft` a host action. Review archive export and import separately. No guest material transfer without a bilateral typed profile and [adoption receipt](../persistence.md#11-copy-drag-and-transfer). |
| Display | `E/display_cmds.rs:13–23,83,114,135` covers 2D copy, rendered pixels and OBJ. Check the captured scene revision and provenance separately. |
| External callers | CLI, MCP and headless material cooks use the same dependency checks and named failures. No UI override by default. |

Cook requested mips separately for procedural exports. A 1×1 mip needs an internal size request beyond the ordinary
file export range at `E/file_cmds.rs:41`.
For variants freeze the graph once, bind each parameter vector independently and group maps per variant.
An `io.exporter` writes into one broker `Publication` for the entire texture set and sidecars (D76).
Stage on the destination volume. Review file count, estimated bytes and overwrites. Check free space through commit.
Move a new folder or archive atomically. Require [guarded recovery](../permissions.md#output)
for `Publish::AllOrNone` in an existing folder. Reconcile interrupted moves before reuse. Only an explicitly declared
`Publish::PerItem` batch can keep independent finished items. Each set stays intact. Issue a `Receipt` per file.
A separate document edit commits before publication. A file failure leaves it undoable.
For `.mcmat` v3 allow representable native graphs only. Offer explicit baking into bitmap inputs when necessary.
Show which controls baking freezes. A foreign engine needs its own consumer to edit a procedural material.

## 5. UI integration

Use the [shared UI](../ui.md) for layout, accessibility, events and parameter drafts.

- Keep the central Graph protected under `U/docking.rs:7,29`. Extend Library search and Add Node together.
- Filter wire insertion by compatible ports. Revalidate the captured wire before inserting or reconnecting.
- In `U/graph/canvas.rs:30,99` reserve a clipped body between host ports for a thumbnail or custom keyed controls.
- The host owns port positions, title, error badge, hit routing and zoom thresholds. Offer keyboard equivalents in
  Properties.
- Add an outline panel with frames, search results and wire endpoints. Keep selection synchronized by identity.
- `U/graph/toolbar.rs:18` hosts layout preview. `U/graph/context_menu.rs:17` hosts replace and duplicate analysis.
- Show geometry drafts in graph coordinates. Reproject on pan and zoom without a worker round trip.
- In 2D convert logical points through `U/view2d/viewport.rs:232,275,377` to image pixels and normalized UV.
- Keep the repeat index separate from fractional UV. Map physical stretch before testing handles.
- In 3D project model points through the host camera. Use `view3d@1` for host picks and projected handles.
- Keep camera gestures and depth clipping native. Cancel a gizmo on a changed mesh, lost focus or Escape.
- Generate parameter controls at L1. L2 adds custom controls and standalone inspectors. No keyframe lane.
- At L3 append validation rows to Properties and collection filters to Library. Let users replace either body.
- Keep Graph, recovery, History, save, export confirmation, Plugins and consent host-owned.
- Persist floating positions by workspace and entry. Restore native content and focus on disable or trap.
- Keep the selected node, clicked target and current graph revision together across keyboard and menu dispatch.

## 6. Persistence

Use the [shared placement record](../persistence.md).
The current reader builds a temporary file map and returns reachable packages at `F/project.rs:93–160`.
`F/project/project_files.rs:18–27,75,145` reconstructs files. Unreferenced ZIP members have no general retention path
here.
`F/sbs/write.rs:10–19` emits a typed document. Arbitrary XML round trips remain unproved.

1. Introduce `.mcraft` layout 2. Require root `package.craft.xml` and layout metadata. Keep linked dependencies under
   resources.
2. Put no SBS at the ZIP root. The existing reader requires exactly one at `F/project.rs:113–116`, so an older editor
   refuses it.
3. Persist graph keys and node IDs in native XML. Store one framed placement on each live node in the Craft XML
   namespace.
4. Preserve ordered port descriptors, usage, bindings, function references and fallback asset references with the
   owning node.
5. Use `C/missing_node.rs:4–18` for the visible shell. Its comma-delimited port list cannot carry the full schema.
6. Round-trip unknown framed bytes and reachable resources through Save As, autosave, backup, copy and undo.
7. Reject duplicate keys, malformed frames, traversal and expansion over the existing per-member and aggregate limits.
8. Open without executing entries. Show a cached thumbnail or explicit missing marker. Permit unrelated edits.
9. Require exact current output coverage for a final fallback. Otherwise stop with the graph, node, output and missing
   digest.
10. Offer explicit bake or conversion on a copy. Keep the previous record for undo. Reject lossy loose SBS saves.
11. Continue loading legacy ZIP and loose SBS. Upgrade only when needed and test refusal with a previous binary.
12. Route recovery through `U/autosave.rs:43` and `U/autosave_versions.rs:58` with the same format gate.
    Use a disjoint layout-2 recovery root. The [legacy pruner](../research/persistence-review.md#reader-examples)
    checks ZIP footers and can discard a copy its editor cannot decode. Retain the previous
    complete generation until the new one passes closure and durability checks. Verify
    interleaved saves of the same named document by both builds with retention set to one.

## 7. Required changes

Grades describe effort from local wiring to changes across pipelines.
Track domain changes separately from the adapter. The [EffectCraft audit](../research/effectcraft-audit.md)
found 4,357 adapter Rust lines plus policy rows. Avoid duplicating the gate and render host in each lane.

### Changes to make once in craft-libs

1. **M · format, document-bundle and doc.** Carry framed opaque records and inspect dependencies without activation.
   Round-trip an unknown record and reject a duplicate or truncated member before typed decoding.
2. **M · texture and gpu.** Validate stride, role, alpha, storage and halo for host texture views.
   Send a padded gray crop and a mislabeled ID plane through the same validator.
3. **M · ui-contract, menu and keymap.** Add owned command descriptors with exposure metadata and input origin.
   Reload while a menu is open and reject both an obsolete shortcut and a synthetic approval.
4. **L · behavior, ui-panels and ui-canvas.** Preserve foreign dock keys, clipped bodies, capture and placeholders.
   Float the outline, disable it and restore it without moving Graph.
5. **M · parameter and identity support.** Bridge typed values and persistent document-local keys.
   Round-trip a curve and duplicate it without aliasing its original owner.
6. **M · atomic and web-host.** Stage grouped outputs and match browser replies to requests.
   Cancel after encoding the final map and observe no published group.

### Changes in this app

The kit owns package handling, bindings, guest calls, budgets, parameter UI, grant checks, cache primitives and
conformance.
Keep only offer construction and domain conversions in `crates/plugin-adapter`. Use `adapter.lines` (2,500 handwritten
non-test Rust lines) for the adapter.

1. **M · Cargo manifests, desktop, web, CLI and plugin-adapter.** Qualify both craft-libs pins and attach one session
   registry.
   Compare generated offers on all targets and reject a second egui identity.
2. **S · U/plugin_manager.rs and U/windows.rs.** Replace the disabled dialog with the kit window.
   Install a local pack before opening a document. Verify no module executes.
3. **M · E/node_library.rs and linked_packages.rs.** Index templates, patterns, license metadata and snippets lazily.
   Open the 155-node fixture, search by category and evict a removed pack without a dangling menu.
4. **L · C/graph.rs, node.rs and missing_node.rs.** Add stable graph identities, placement owners and typed missing
   ports.
   Copy a nested instance twice and prove independent IDs and preserved fan-out.
5. **L · F/project.rs, project/project_files.rs, sbs and U/autosave*.** Implement the archive split and recovery.
   Reopen, edit elsewhere and compare opaque bytes. Test an old reader and an interrupted save.
6. **L · N/catalog.rs, E/node_cmds.rs and V/prepared_graph.rs.** Join dynamic and static descriptions.
   Reject duplicate IDs and an incompatible last socket. Release obsolete descriptions after the last job.
7. **L · V/node_execution.rs, resolved_base_parameters.rs and graph_instance.rs.** Lower the resolved context to a plan.
   Cook the same child at two sizes and precisions in reversed order and compare isolated results.
8. **L · V/branch_schedule.rs, graph_calls.rs and cache*.** Charge workers, propagate failure and version cache entries.
   Revoke a warm hit. Ensure a second independent branch can finish after cancellation.
9. **L · R/compute, V/gpu_work.rs and node_execution.rs.** Record validated shader work and handle device loss.
   Compare a wrapped blur across tiled, full and software-device runs and check submission counts.
10. **L · N/function, V/parameter_function.rs and E/function_commands.rs.** Bind pure expression operators and pixel
    graphs.
    Reject a recursive call and verify a vector expression over an odd-width image.
11. **XL · C, N, V and crates/geom.** Add path, mesh and exact label values plus bounded raster and bake services.
    Compare transformed curves and mirrored UVs, then join a cell across a wrapped tile corner.
12. **M · E/session.rs, commands.rs and automation.** Stage graph edits and expose audited command variants.
    Fail the last edge in a 200-node layout and compare history, selection and output events.
13. **L · U/docking.rs, graph, property, toolbar.rs and both viewers.** Add panel keys, custom bodies and overlays.
    Drag in a repeated tile, cancel, switch target and verify the stale result never applies.
14. **L · E/material_bake.rs, file_cmds.rs, display_cmds.rs, U/export and web_files.rs.** Share output checks across
    sinks.
    Inject one missing nested node after preview. Every affected sink must report it before publication.
15. **M · F/material/archive.rs and E/material_cmds.rs.** Freeze portable interfaces and validate TextureCraft archive exchange.
    Compare maps on import and refuse a missing operator or unsupported version.
16. **M · E/session.rs and U/control.rs.** Route accepted events, checks, jobs and refresh through kit session dispatch.
    Disable between cook and callback. Verify no late publish or second edit.
17. **M · C/graph.rs and U/graph/canvas.rs.** Bind live annotations and cached graphics.
    Remove a referenced node. Preserve a visible orphan with repair controls on reopen.

## 8. Reference plugins

[Earlier study](../../redesign/apps/materialcraft.md) · [100 cases](../../redesign/apps/materialcraft.tsv) ·
[surface fixtures](../../redesign/pair/adapters-surface.md)

The [product study](../needs/material-texture-ani.md) and its
[independent check](../needs/checks/material-texture-ani.md)
supply ten product rows here. These are design judgements for local rewrites. The older inventory IDs identify
fixtures only. A supported algorithm still needs admission and proof on the requested grid.

**After revision 2, 4 buildable, 4 buildable with a stated loss, 2 blocked.** The checked split was 3, 5 and 2.

| Row | Result | Contract and remaining boundary |
|---|---|---|
| M1 · Dete operators | Buildable | L1 `material.node` with host blends and per-port results. The L0 example adds no operators. |
| M2 · Flood fill | Buildable, moved from loss | D22, D96 and D62. [Compute](../compute.md) supplies `components` with bounds and ordered border merge. Exact Label ports keep IDs above 2²⁴. Tile the mapping and admit the global reduction separately. |
| M3 · Shared child graph | Buildable | Copy a reviewed template closure and use native graph instances. D84 confines `Op::Entry` to raster kinds. |
| M4 · Editable pixel function | With loss | A command builds a native function graph. A custom node cannot accept a new sampling program or an unbounded gather. |
| M5 · Subscription library | Blocked | D67 refuses accounts and downloads. Local imports only. |
| M6 · Photo to material | With loss | D66 adds a local reconstruction Job for a conforming licensed model. Procedural maps work independently. Direct send to an outside app is absent. |
| M7 · Tangent provider | With loss | D96 exposes the mesh. A standalone bake can use its own basis. The scene family has no replacement for the stock baker's basis. |
| M8 · Automation | With loss | D58 and D76 cover reviewed local variants and output. No arbitrary project lifecycle, external runtime cooking or unrestricted scripts. |
| M9 · MaterialX exchange | Buildable | Baked-output profile only (§4). D76 publishes the description and maps together. MC100 remains a separate requirement. |
| M10 · Live link | Blocked | D67 excludes the receiving service. An export cannot regenerate the material inside another program. |

The [material review](../needs/checks/material-workflows.md#materialcraft-inventory)
traces the 100 inventory tasks separately from these ten product rows.

### Recommended inventory additions

| Add | Distinguishing check |
|---|---|
| Reusable child graph and editable pixel function | Separate definition edits from instance overrides and packaged code. |
| Single-photo material and tangent-provider bake | Compare learned and procedural channels. Check mirrored UVs and basis replacement. |
| Large graph stress | Cross the exact float integer range and report peak bytes and refusals. |
| Local library and account service as separate cases | Browse while offline and refuse sign-in. |
| Amend MC034 and MC066 | Flag legacy model-graph input and recheck current availability before counting a sale. |

## 9. First five plugins to prove

1. **Utility shelf, MC049.** Install an inert pack, insert a linked graph and preserve copied content after removal.
2. **Seeded tile source, MC062.** Match UI and headless output at two parent sizes. Reopen with the operator missing.
3. **Cell labels, MC057.** Compare global component IDs across worker counts, wrap modes and a one-pixel bridge.
4. **Graph Navigator, MC001 and MC005.** Preview layout, rewire, undo once, reject an invalid last wire and restore
   Properties.
5. **Mip publisher, MC012.** Compare each level with direct cooking. Revoke during compression and leave no final file.

## 10. Risks and open questions

1. **Coordinate drift.** Compare cursor picks and raster locations after non-square stretching and repeated UV zoom.
2. **False cache hits.** Reverse evaluation order for two child overrides and replace a same-length resource without
   changing mtime.
3. **Peak memory.** Graph scratch, VRAM and live guest bytes for a forked 8K chain against native blur.
4. **Device differences.** Measure maximum and RMS error on hardware and software shaders. Reject divergent label IDs.
5. **Archive compatibility.** Open each new save and recovery variant in the previous editor and verify refusal before
   editing.
6. **GPU-only web entries.** Cancel a long browser cook, replace its worker and check stale cache publication.
7. **Interchange fidelity.** Ask TextureCraft to load every proposed material role and compare decoded raw planes.
8. **Large packs.** Compare first search, retained bytes after unload and p95 input-to-thumbnail with the built-in
   library.

## 11. First work packages

Reuse EffectCraft's offer generator, permission gate, missing-record fixture, headless runner, tiled driver and
guarded output harness after its first proof. Measure peak retained bytes, preview latency and output digests
against the corresponding native cook in each package.

1. **Archive and library.** Gate layout 2 before L0. Save an unknown child and compare its bytes after recovery.
   Require old-reader refusal. Insert a template after checking dependency redistribution and remove the pack.
2. **First live node.** At L1 run the same seeded operator in two child instances. Corrupt one output deliberately.
   Require the UI, CLI and exporter to reject that branch. Disable the child, reopen and preserve the other branch.
3. **Exact labels.** Run `components` at 4096 × 4096 px and request 8192 × 8192 px. Record admission or a byte
   refusal. Reverse tile order, cross a wrap corner and compare every admitted ID. A colour change must reuse labels.
4. **Graph edits and analysis.** At L2 cancel a bound layout page, then fail a final wire. Neither changes history.
   Resume a photo Job with fresh handles. Reject a changed source and undo a successful run once.
5. **Delivery.** Publish a mip chain and linked material. Fail the last move over an existing folder and verify
   restored bytes. Repeat with a flush failure after replacement. Reconcile by identity before retry.
   Decode every lane in TextureCraft and compare receipts. At L3 remove a panel replacement
   and reopen an orphan annotation with its fallback.
