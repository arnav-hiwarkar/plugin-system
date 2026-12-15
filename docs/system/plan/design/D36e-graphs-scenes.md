# D36e · Portability probe: MaterialCraft and LightCraft

> **Integrator note (Fable, 15 December 2026).** Task SUP-G (Opus 5.5 High, Archbox), written 07:40 UTC. Independent
> probe of the shared contract against MaterialCraft `589e1e10fc4d` and LightCraft `b752b5f0501d`. **The brief was
> wrong about LightCraft**: at this pin it is a photo library and raw developer, not a 3D scene editor, so the 3D
> verdicts have no scene host behind them. Checked on receipt: no private paths, line lengths, links. The probe did
> not see the common-foundation draft (D35), by design. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task SUP-G · pins: plugins-materialcraft `589e1e10fc4d`, plugins-lightcraft `b752b5f0501d`
(comparison: plugins-texturecraft `8d5f47c70996`, plugins-effectcraft `212e73e0a0af`); design docs read only at
plugins-home `edb3285`. Independent probe, not reviewed; source reading and arithmetic only. No build, no run, no
guest. Numbers are marked (arith) when derived here or (est) when estimated. Citations are
`<repo>/<path>:<line>`. After a file's first full citation, "same file" or a bare `file.rs:line` means the same
repo and path.

## 0. Premise correction (read first)

The brief describes LightCraft as "a 3D scene with lights, cameras, materials and a renderer". At the pin it is
not. Its README says "Photo library and raw development" (plugins-lightcraft/README.md:24); its document is a
photo catalogue (plugins-lightcraft/crates/catalog/src/model.rs:337); its renderer is a raw develop pipeline
(plugins-lightcraft/crates/pipeline/src/lib.rs:1-23); its `scenes` crate makes procedural demo photographs
(plugins-lightcraft/crates/scenes/src/lib.rs:1-6). The earlier chapter agrees: "the Craft photo library and RAW
developer" (docs/system/apps/lightcraft.md:20).

What I did instead:

- I probed LightCraft as what it is: a fixed, process-versioned develop pipeline over a catalogue. That is a
  third host shape, neither a stack nor a graph.
- The only 3D scene at these pins is MaterialCraft's preview: one mesh, eight material maps, image-based
  lighting, two point lights and an orbit camera (plugins-materialcraft/crates/render/src/preview.rs:27-36,
  65-72,225-281). I judged section 4 against that viewport and against the contract text. These verdicts are
  about the contract, not about a scene host.
- Pins and docs matched the checked inputs.

## 1. Each editor at the pin

### 1.1 MaterialCraft: document model

- **Package.** An SBS package with graphs and linked dependencies
  (plugins-materialcraft/crates/formats/src/project.rs:1-2,157-171).
- **Graph.** `Graph(Arc<GraphData>)`, with copy-on-write snapshots
  (plugins-materialcraft/crates/core/src/graph.rs:13-31). It holds nodes, connections, log2 size, an output size
  function, format, seed and seed mode, tiling, exposed inputs and their values, presets and `next_id`
  (graph.rs:34-101).
- **Node.** `Node { id, def: String, instance, label, pos, params, bindings, functions, input_values, base,
  disabled }` (plugins-materialcraft/crates/core/src/node.rs:10-36). `def` is a catalogue string.
- **Definition.** Static: `NodeDefinition { id: &'static str, inputs, outputs, params, generator, atomic, cook }`
  (plugins-materialcraft/crates/nodes/src/node_definition.rs:5-23).
- **Ports.** `PortKind::{Gray, Color, Any, Value}` (plugins-materialcraft/crates/nodes/src/port_kind.rs:3-9).
  Connections name ports by string; `connect` refuses cycles (graph.rs:253-258).
- **Variadic inputs.** Only `fx_map`, `pixel_processor` and `value_processor` number their image inputs
  (plugins-materialcraft/crates/nodes/src/image_input.rs:3-9).
- **Exposed inputs.** `GraphData.exposed`. A node parameter binds to one by id through `Node.bindings`
  (node.rs:24-26).
- **Parameter functions.** Function graphs per parameter, compiled by the host to a program and to WGSL
  (plugins-materialcraft/crates/nodes/src/function/compile.rs:23; function/gpu_function.rs:1-20).
- **Instances.** `GraphInstance { package, graph, inputs, outputs }` keeps the **last known typed interface**
  (plugins-materialcraft/crates/core/src/graph_instance.rs:4-18).
- **Missing shell.** `missing_node` keeps ports as comma-separated text with a grey flag only
  (plugins-materialcraft/crates/core/src/missing_node.rs:6-22).
- **Environment.** `{ time_seconds: f32, uv_tile, normal_format }` (plugins-materialcraft/crates/core/src/
  evaluation_environment.rs:6-11). **3D view:** `View3d` settings (crates/geom/src/view/view3d.rs:13-43).

### 1.2 MaterialCraft: evaluation end to end

1. `PreviewCook::with_slices` cooks the open graph and each material source. The browser polls it across
   frames (plugins-materialcraft/crates/engine/src/preview_cook.rs:31-66).
2. `cook_with_slices` calls `cook_with_digests`, then `GraphCalls::drive`, which runs nested cooks on a heap
   stack (plugins-materialcraft/crates/eval/src/graph_calls.rs:93-150).
3. `cook_graph` (plugins-materialcraft/crates/eval/src/graph_execution.rs:22):
   - resumes an incremental plan (:47-56);
   - builds a Kahn topological order filtered to the roots (plugins-materialcraft/crates/eval/src/
     prepared_graph.rs:18-23; plugins-materialcraft/crates/core/src/graph_index.rs:41-64);
   - decides device or host at the root (:67-78) and prunes inactive switch branches (:85-114).
4. Scheduling uses branch workers on desktop and one worker on wasm (graph_execution.rs:115-160;
   plugins-materialcraft/crates/eval/src/branch_schedule.rs:16,120). Otherwise it walks sequentially, with a
   checkpoint and cancel check per node and focus ordering (:166-215).
5. `cook_node` (plugins-materialcraft/crates/eval/src/node_execution.rs:31):
   - gathers inputs and their keys (:67-135);
   - resolves size, format, tiling and seed (:137-170) and caps the preview size (:170);
   - keys on def, parameters, size, seed, tiling, format and input keys (:320-355), then looks up (:379);
   - dispatches GPU functions, device passes and built-ins, or fails with `unknown node` (:410-1042).
6. A failure returns a magenta image **and** an error (:27-29,173-183).
7. Results without an error enter a byte-bounded LRU with `DEFAULT_MIB = 256` (graph_execution.rs:218-229;
   plugins-materialcraft/crates/eval/src/cache.rs:15-44).
8. Keys are `u64` and memory-only. The graph digest excludes layout
   (plugins-materialcraft/crates/eval/src/graph_digest.rs:51). Input pixels are fingerprinted per live buffer
   (plugins-materialcraft/crates/eval/src/cache_key.rs:12-63).

- **Resolution.** Sizes are relative to the parent or input, in log2 steps. Spatial parameters are in units of a
  256-pixel reference side (plugins-materialcraft/crates/nodes/src/atomic/blur.rs `resolved_passes`; warp.rs
  `REFERENCE_SIDE`). A graph is resolution-independent until a size is fixed.
- **Tiling.** Whole-image planes per node, with wrap per axis.
- **GPU.** wgpu compute passes. Outputs stay resident and materialise lazily (node_execution.rs:528,766;
  plugins-materialcraft/crates/eval/src/node_output.rs:8-21).
- **Progressive refinement.** None. The 3D view renders whole frames with fixed supersampling and can be
  cancelled (preview.rs:816-830).

### 1.3 MaterialCraft: undo, save, export, commands, extension

- **Undo.** Whole-package snapshot stacks with gesture merge and cancel
  (plugins-materialcraft/crates/engine/src/document_history.rs:6-70).
- **Save.** SBS XML, or a `.mcraft` ZIP (project.rs:15-19); resources create-new (project.rs:175-208). The writer
  refuses any def without a native mapping (plugins-materialcraft/crates/formats/src/sbs/sbs_writer.rs:418); a
  missing shell writes back its raw parameters (sbs_writer.rs:341-362).
- **Export.** Maps or a MaterialX profile (plugins-materialcraft/crates/engine/src/material_bake.rs:102-130). The
  bake re-cooks at the export size (plugins-materialcraft/crates/engine/src/material_options.rs:80-108), refuses
  on any node error (:127-129), then stages and publishes (plugins-materialcraft/crates/engine/src/
  file_cmds.rs:514-540).
- **Commands.** `CommandSpec { id, label, menu, shortcut, params, enabled, run }`. One `execute` serves menus,
  CLI, control channel and MCP (plugins-materialcraft/crates/engine/src/commands.rs:1,12-23,107).
- **Extension.** Data only. SBS library graphs appear as nodes (plugins-materialcraft/crates/engine/src/
  node_library.rs:111-140), and function graphs compile to WGSL. These are native features, not plugin
  capability.

### 1.4 LightCraft: document model

- **Photo.** `Photo { id, source, kind, meta, rating, flag, label, develop: Arc<DevelopSettings>, versions,
  history, history_cursor, … }` (model.rs:337-372). `MediaKind::{Image, Raw, Video}` (model.rs:42-47).
- **Versions and history.** `Version { name, settings, auto }` and history steps each hold whole settings
  (model.rs:320-334).
- **Recipe.** `DevelopSettings` uses `#[serde(default)]` and has no unknown-field map
  (plugins-lightcraft/crates/develop/src/settings.rs:184-236).
- **Process.** Processes V1 to V19, 16 variants by count (settings.rs:81-160). Stage order depends on the process.
- **Store.** Journal format `lightcraft-catalog`, version 17 (plugins-lightcraft/crates/catalog/src/
  journal.rs:124-127). An older build refuses a newer library
  (plugins-lightcraft/crates/catalog/src/lib.rs:10-11,78).

### 1.5 LightCraft: evaluation end to end

1. The session builds a `RenderJob` through `render_job`, `preview_job`, `thumb_job` or `export_job`
   (plugins-lightcraft/crates/engine/src/media/session.rs:32,39,185,717).
2. `RenderJob::run` catches panics (plugins-lightcraft/crates/engine/src/media/render.rs:292).
3. `develop_image` tries the GPU, then falls back to the CPU with a reason (render.rs:700-723). On screen it may
   return a texture (:736-756).
4. `render_cached` calls `render_impl` (pipeline lib.rs:897,987): `effective()` renders disabled sections at
   defaults (:995-996); `plan` (:562); `prepare_cpu` (:923) does geometry, white balance, spots, noise reduction
   and lens blur; `StageCache` keeps planes per stage (:375-400), and during a drag stale wide planes "stand in"
   (:969); then `finish` or `finish_deep`, histogram and overlay (:1010-1048).
5. Quality is `Draft` or `Full` (lib.rs:183-189). A draft has its own key (render.rs:182-187): the progressive
   path is draft while dragging, then full.
6. Spatial parameters are relative to the long edge (lib.rs:17-18). `PixelWindow` renders zoomed windows
   (lib.rs:228-240).
7. The source is `Rgb32f`, scene-linear Rec.2020, with three channels and no alpha (lib.rs:3-4).

### 1.6 LightCraft: undo, save, export, commands, extension

- **Undo.** `Session::commit(label, Op)` is one undo step (plugins-lightcraft/crates/engine/src/lib.rs:968-1045).
  A batch that cannot roll back whole is `PartlyApplied` (catalog lib.rs:860-896). It is journaled, and its undo
  step finishes the rollback.
- **Save.** A journal with snapshots (journal.rs:459), plus XMP sidecars
  (plugins-lightcraft/crates/engine/src/sidecar.rs:791).
- **Export.** `prepare_batch`, then `PreparedExport::run` (plugins-lightcraft/crates/engine/src/export/
  prepare.rs:231,382), renders, or copies an Original or DNG with edits in XMP and no developed pixels
  (`Work::File`, prepare.rs:308,408). Lanes are gated by `export_gate` (plugins-lightcraft/crates/engine/src/
  memory.rs:191).
- **Commands.** `CommandSpec` with `journal`, `explicit_targets` and `read_only`
  (plugins-lightcraft/crates/engine/src/cmd.rs:63-86). An MCP crate exists.
- **Extension.** No code path. Presets, LUTs, DCP profiles and mask-effect files are data (lightcraft.md:57).

### 1.7 Seam rows whose files changed

I re-read the named symbol for each of the 31 listed rows.

| Row | Verdict | Evidence at the pin |
|---|---|---|
| MC-03 | True | Magenta `error_image`, warp and blur paths stay (node_execution.rs:27,969-1008); ref :511 stale |
| MC-04 | True | Sliced checkpoints (graph_calls.rs:62-91); the editor now also measures device work (:143-146) |
| MC-05 | True | Shape, bits and integer sampling, memoised per live buffer (cache_key.rs:12-63) |
| MC-06 | True | Absent images skipped (file_cmds.rs:479-511); node errors refused earlier (material_options.rs:127) |
| MC-10 | Changed | Create-new resources, 1 GiB cap (project.rs:19,175-208); placeholder error (sbs_writer.rs:355) |
| MC-18 | True | Exhaustive destructuring, layout excluded (graph_digest.rs:51) |
| MC-19 | True | Size from `output_size_function` and environment (graph_execution.rs:11-20) |
| MC-20 | Changed | `NodeOutput` adds `Device` and `DeviceValue` (node_output.rs:8-21) |
| MC-24 | True | Traversal with inactive edges (prepared_graph.rs:141-153) |
| MC-26 | Changed | GPU distance pass, power-of-two sizes only (crates/nodes/src/atomic/distance.rs:41) |
| MC-27, MC-28, MC-31, MC-32 | True | Refactors into helpers; same conventions |
| MC-30 | True | Key carries seed, node and depth (crates/nodes/src/pattern/stamp_cache.rs:177-180) |
| MC-33 | Changed | Device-resident inputs now pass into the child (crates/eval/src/graph_instance.rs:110-115) |
| MC-34 | Changed | The library also registers package dependencies (node_library.rs:173) |
| LC-01 | True | `history_cursor` added (model.rs:367-371) |
| LC-03 | Changed | Partly applied batches are journaled and the remainder becomes the undo step (lib.rs:968-1045) |
| LC-06 | Changed | Latest process is V19, not V18; 16 variants (settings.rs:160) |
| LC-07 | True | Stages as in 1.5; the curve position moves from V18 (pipeline lib.rs:15) |
| LC-09, LC-13 | True | Render, Original and DNG paths (prepare.rs:79-83,382-420); `export_job` (session.rs:717) |
| LC-10 | True | `write_file_durable` (export/place.rs:16); `write_file_new` added (:24) |
| LC-11 | Changed | `read_only` added (cmd.rs:84) |
| LC-16, LC-17 | True | `edit_copy`, capped at 50 (cmd/convert.rs:386-391); `commit_gps` (cmd/map.rs:58-70) |
| LC-19, LC-23 | True | `find_candidates` (cmd/missing.rs:295); `source_facts` (media/cache.rs:219) |
| LC-24, LC-26 | True | `revalidate_add` (import/job.rs:139); `remap` (pipeline/src/mask_space.rs:208) |

**Result.** 8 changed (MC-10, MC-20, MC-26, MC-33, MC-34, LC-03, LC-06, LC-11); 23 still true; 0 not found.
MC-03 is true, but the chapter's line reference is stale.

## 2. Contract areas against each host

Classes: **S** shared as is · **P** shared through a profile · **A** adapter work (lines est) · **N** native
change · **–** not applicable · **X** cannot host (cause class).

- **Entry kinds.**
  - MC **P**: `material.node@1` needs a graph-node profile with typed ports and a dependency set per output
    (kinds.md §2.3). D19's binding grammar `StackInput | From | To | Progress | Direction | Ref | Lane` has no
    edge from a (node, port) pair, which blocks it.
  - LC **P**: a raster stage at a named stage point. The profile must name points per process. Blocked: D19's
    semantic profile "fixes … layout semantics, time basis and edge rules", not the host's process version.
- **Reads.**
  - MC **P**: a read is an upstream node result on an input port. D04 Resolve names only "which picture, from
    which decode, at which stage". A graph needs a producer-result basis (node, port, evaluation generation).
  - LC **P**: D04 fits as written. The profile names stages, masks and mattes (pipeline lib.rs:128).
- **Results.**
  - MC **N**: ports carry Value, Label and Vector, and many outputs. D04 Check's "coverage of every requested
    tile" does not apply to a Value. `PortKind` must gain Label and Vector (port_kind.rs:3-9).
  - LC **S**: "A published render goes to exactly the consumer on its ticket." There is one plane per stage.
- **Time.** MC **P**: one instant, `time_seconds: f32` (evaluation_environment.rs:7), mapped to a D13a basis
  with no neighbours. LC **–** for stills; `MediaKind::Video` exists (model.rs:46), no video develop path traced.
- **Formats.** MC **A, about 150 lines (est)**: U8–F32 storage quantised per node (node_execution.rs:1023-1027);
  Grey planes against the kit's `Rgba32f`. LC **A, about 80 lines (est)**: `Rgb32f`, no alpha; add and strip it.
- **Placement and identity.**
  - MC **N**: a dynamic definition registry in place of the static `catalog()`, a framed record on `Node`, and a
    stable graph key (graphs are found by name and index today).
  - LC **N**: `DevelopSettings` has no extension field. Identity must cover photo × version × virtual copy ×
    history step (model.rs:320-371).
- **Undo.**
  - MC **S**: "A published change is one host transaction and one undo step. A render tile never enters undo."
    Snapshot undo fits (document_history.rs:13).
  - LC **N**: a single-photo edit fits `commit`. A batch can be `PartlyApplied` (catalog lib.rs:896), which breaks
    "one host transaction".
- **Save and recovery.**
  - MC **N**: the SBS writer refuses unknown defs (sbs_writer.rs:418). The chapter proposes a `.mcraft` layout 2
    carrier.
  - LC **N**: a serialized field means a journal format bump, which is already gated (catalog lib.rs:10-11). XMP
    sidecars read through serde defaults drop the record silently.
- **Consumers and writers.**
  - MC **N**: the key has no package or grant generation (node_execution.rs:320). Consumers to route:
    - preview cook and 3D maps;
    - library preview (crates/engine/src/library_preview.rs:55);
    - parameter inspection (crates/engine/src/parameter_target.rs:65);
    - resource worker (crates/engine/src/cook_resources.rs:117);
    - map and MaterialX export, and the MCP cook.

    None is in D04 §2.
  - LC **N**: render and preview keys hash the settings (session.rs:231,393-402). They need generations, as
    LC-08 notes. Routes: view, loupe, region, thumbnail, variant, face, export, Edit In copy, print and merge
    inputs. Original and DNG exports must be source scope or refuse.
- **UI and tools.** MC **A, about 200 lines (est)**: generated parameters, host-drawn ports. LC **A, about 200
  lines (est)**: a develop-panel section that works with the drag draft.
- **Jobs.** MC **S**, LC **S**: "A private Job choice has its own review generation and is revalidated at adoption."
- **Permissions.**
  - MC **S**: `material.node` declares "Permissions. None" (kinds.md §2.3).
  - LC **P**: `document.read` must be scoped by field. Location privacy is enforced natively at export
    (prepare.rs:69-73). D13b §4.2 has no sensitive-field class.
- **Runtime placement.**
  - MC and LC **X on the web build** (cause: policy, external dependency). Both cook in the browser
    (preview_cook.rs:31; `apps/lightcraft-web`), and D04 §4 has no browser option (L-024). Desktop fits D04 §4
    option (b).
- **Memory and admission.**
  - MC **P**: whole-image planes up to 8192² (`MAX_SIZE_LOG2 = 13`, graph.rs). The profile needs a whole-surface
    exception, and plugin planes must be charged to the 256 MiB node cache.
  - LC **N**: `export_gate` weights (memory.rs:191) and kit admission must be one ledger, or the same bytes are
    admitted twice. One 60 MP `Rgb32f` plane is 60,000,000 × 12 = 720,000,000 B (686.6 MiB). As `Rgba32f` it is
    960,000,000 B (915.5 MiB) (arith).
- **Receipts.** MC **A, about 100 lines (est)**: staged map files (file_cmds.rs:530-537). LC **A, about 120
  lines (est)**: `Exported` with sidecars (prepare.rs:8-24).

| Host | S | P | A | N | – | X |
|---|---:|---:|---:|---:|---:|---:|
| MaterialCraft | 3 | 4 | 3 | 4 | 0 | 1 |
| LightCraft | 2 | 3 | 3 | 5 | 1 | 1 |

Adapter lines named here total about 450 (MaterialCraft) and 400 (LightCraft) (est). These are partial
figures; adapter.md's L1 figures are 700 and 750. This is not a recount.

## 3. A plugin as a node

**Mapping in five lines.**
1. Placement = a node instance: (document, stable graph key, NodeId), plus the instance path, evaluation
   generation and route.
2. Reads = input ports. Results = output ports, each with its own dependency set.
3. The host graph schedules. The guest plans one node and never sees the graph.
4. Cache key = the host key (def, parameters, size, seed, tiling, format, input keys) plus package digest, entry,
   profile and grant generation. Invalidation is per output.
5. Resolution = the node's resolved base. Parameters are in 256-reference units, so the result stays defined at
   any size until a bake fixes the size.

**Placement.** D19: "Two uses of one shared composition have one saved placement and two evaluations." A node
in a graph instanced twice is the same case. MaterialCraft also has library graphs that no open document owns
(node_library.rs:132-135); there the record's owner and the grant holder differ (CF1).

**Reads and results.** Wiring fixes the reads before the plan runs; the plan can only narrow them (region, unused
ports). A probe ("the result of a small graph of host nodes", kinds.md §2.1) must not name document nodes, or it
can create a cycle (CF3). Many outputs already fit: results are a vector checked against the port count
(node_execution.rs:1048-1064). Value ports have no tiles, so Check needs a typed rule per port kind.

**Variadic inputs.** Built-ins number them from a parameter (image_input.rs:3-9). kinds.md forbids run-time
description ("no call describes an entry at run time"), so a plugin's input count must be a host-evaluated
parameter.

**Scheduling.** The host owns it: Kahn order, branch workers, focus ordering (graph_execution.rs:115-170). The kit
admits per node request. FOUNDATIONS: "Duplicating grant logic, a scheduler or the editor's document model here
is a design smell."

**Caching.** Keep the host LRU and extend its key. Never cache a result computed downstream of a non-ready
placement (CF6).

**Resolution.** Preview is capped by `max_size` (node_execution.rs:170); a bake re-cooks every node at a new size
(material_options.rs:91-108). The profile must give the guest `scale = side / 256`, never a layer-space length.
kinds.md's D12 rule, "Only commands, exporters and export-only slots change resolution", does not describe this
host: every bake changes every node's grid. That is safe only if outputs are defined in reference units.

**Missing plugin node.** Natively: magenta plus an error (node_execution.rs:173-183); export refuses
(material_options.rs:127); save refuses (sbs_writer.rs:418). Model the shell on `GraphInstance`'s typed interface
(graph_instance.rs:4-18), not on `missing_node`'s comma text. Downstream nodes must see "missing", not magenta.

**Stack or graph.** A stack is a linear graph: one image edge per placement plus side references (D19
`StackInput`, `Ref`, `Lane`). A graph is not a stack: ports, variadic inputs, many outputs and value wires do not
fit. Keep one request contract and **two slot profiles**, `stack@1` and `graph-node@1`, over a D19 grammar
extended with `Edge { node, port }`. They stay separate because resolution differs (render scale against
reference units) and Check differs (tiles against typed values). LightCraft's pipeline is a third profile,
`stage-point@1`; it is not a stack, because the process version owns its order.

## 4. A plugin in a 3D scene

No scene host exists at these pins (section 0); verdicts use MaterialCraft's viewport and the contract text.

- **Procedural texture node feeding the viewport: possible through `graph-node@1`.** Outputs reach the viewport by
  usage tag (preview.rs:40-60).
  - First failure at the pin is Capture: `unknown node` (node_execution.rs:1042).
  - On paper it is Save: the SBS writer refuses the node (sbs_writer.rs:418).
- **Surface shader per fragment: needs a host primitive, a shading-language entry with view, normal and tangent
  inputs.**
  - The viewport shader is fixed (crates/render/src/gpu_viewport/shade.wgsl), and so is the CPU ray renderer
    (preview.rs:824).
  - kinds.md gives material kinds a `surface` interface that "falls back to a flat material". D04 has no such
    entry.
  - First failure: Declare. No plan node exists, and the CPU twin used by the web build has no hook.
- **Geometry generator: needs geometry results in D04.** kinds.md defines a `mesh` layout, but D04 Check names only
  layout, extent, finiteness and tile coverage.
  - First failure: Check. FOUNDATIONS: "The table leaves the non-image checks unspecified."
  - After that the host builds a BVH from the mesh (preview.rs:74-86).
- **Light or camera rig: only as a command that edits view settings.**
  - There are exactly two lights, `lights: [Option<Light>; 2]` (preview.rs:271), and an orbit camera
    (preview.rs:289-300).
  - First failure: Publish. `View3d` is view state, not a document change in undo, and has no clock beyond
    `time_seconds`.
- **Render pass or denoiser: needs progressive results and named auxiliary channels (L-030).**
  - The renderer outputs display sRGB8 (preview.rs:816).
  - First failure: Reads, since there is no scene-linear beauty, normal or albedo pass. Then Publish, since D04
    publishes once per ticket.
- **Ray queries: cannot host.** The chapter: "No slot accepts `draw@1`, `rays@1`", and the bake Job "has no ray
  service". First failure: Declare.

## 5. One unchanged plugin: a simple colour operation

The package is `raster.effect@1` on `default@1`, written for the three primary editors: pointwise, in linear
working space, premultiplied `Rgba32f`, with reach 0.

**What the offer must say:** accepted layouts (`Rgba32f`, `Gray32f`); colour ports only, data ports refused
(normal, height, roughness); reach 0 with Draft equal to Final; no length parameters; the alpha convention; for
LightCraft, the stage point and its space (scene-linear before tone mapping, or display-referred after).

**MaterialCraft, as a node.**
- At the pin the first failure is Capture (`unknown node`, node_execution.rs:1042).
- On paper the first contract failure is the **offer match on colour tagging**. Ports say only Gray, Color, Any or
  Value, and whether a wire is colour or data shows only at the final output's usage (crates/eval/src/
  graph_output.rs:4-10). The host cannot refuse the operation on a normal-map chain, as "forbid data inputs"
  requires (materialcraft.md §2).
- Next: a Grey port needs an expansion convention fixed in the offer.

**LightCraft, as a develop stage (the nearest analogue to a post-process).**
- At the pin the first failure is Capture: `render_impl` has a fixed stage list with no dispatch point
  (pipeline lib.rs:987-1048).
- On paper the first contract failure is **placement identity against process version**. "After tone curve" moves
  at V18 (lib.rs:15), and the D19 profile has no field for the host's process.
- Next: the missing alpha (`Rgb32f`). This is adapter work, not a contract break.

**Verdict.** The same digest places in both on paper only if the offer gains a colour/data tag per port and the
profile carries the host's process identity. Neither D04 nor D19 has either today.

## 6. Combined-feature failures (each feature works alone; the pair breaks)

**CF1 · A plugin node inside an instanced library or linked graph.**
- An instance keys on its subgraph's content digest plus interface (node_execution.rs:306-316).
- That digest includes `def` strings, not pins or grants (graph_digest.rs:51), and library packages are shared by
  the whole process (node_library.rs:132-135).
- Two documents with different grants therefore share one entry. D19's "one native transaction owns payload" has
  no owning transaction for a library graph.
- Break: authority crosses documents.

**CF2 · Bake at a different resolution from preview.**
- The preview is capped (node_execution.rs:170). The bake rewrites sizes (material_options.rs:91-108).
- One 8192² `Rgba32f` plane is 8192 × 8192 × 16 = 1,073,741,824 B (1,024 MiB). That is 8 × the 128 MiB
  Processor default and 4 × the node cache (arith).
- A 3 × 3 device read at 8192² is 9 × 67,108,864 = 603,979,776 visits, over the `device.texels` cap of
  268,435,456. At 4096² it is 150,994,944, under the cap; but two such nodes in one sealed request make
  301,989,888, over it (arith).
- Break: a material previews, then is refused at export. D04 does not say whether the cap counts per node or per
  graph.

**CF3 · A cycle through a plugin node.**
- `connect` refuses cycles (graph.rs:253-258), but a loaded or merged file bypasses `connect`.
- Kahn order then drops the cycle silently (graph_index.rs:41-64): the node is never cooked or reported.
- Export skips absent outputs silently unless all of them are absent (file_cmds.rs:486-509).
- A plugin probe naming document nodes cycles at plan time, which no edit-time check can see. Graph-instance
  self-reference is caught only at cook (graph_calls.rs:38-40).

**CF4 · A progressive render cancelled while a plugin holds a result.**
- LightCraft: stale planes stand in during a drag (pipeline lib.rs:969), and the draft has its own key
  (render.rs:182-187). Revoke mid-drag and the plugin's plane keeps standing in, unmarked. D04 allows a stale
  preview "only where the consumer allows a marked stale preview".
- LightCraft's GPU-to-CPU fallback (render.rs:705-713) is what kinds.md forbids: "never a silent fallback".
- MaterialCraft: lazy device planes (node_execution.rs:528) are preferred live on a hit (cache.rs:113-121). Guest
  shader work that retires after a cancel can still be served.

**CF5 · An exposed plugin parameter driven from another app's link.**
- MaterialCraft binds parameters to exposed inputs (node.rs:24-26). Automation passes values as `overrides`,
  outside the document (material_options.rs:124). TextureCraft also hosts `material.node` (kinds.md §6).
- D04 reads parameters "from the snapshot". An override is not in it, and the other app evaluates the same pin
  under its own grants and slot.
- LightCraft's analogue: a sidecar from another app enters through `commit_keeping_wb` (lib.rs:984-986). The serde
  default drops an unknown plugin record, and the next sidecar write erases it.

**CF6 · Failure plus caching.**
- A failed plugin node returns magenta with the **same key** it has when it later succeeds
  (node_execution.rs:1063).
- Downstream nodes cook on magenta with no error and are cached (graph_execution.rs:228).
- Re-enable the plugin and the downstream keys match, so magenta-derived results are served.
- This is latent today because native failures are deterministic. I did not trace whether a library reload clears
  the cache.

**CF7 · A process update with a plugin stage.** "Update to Current Process" (settings.rs:73) moves the curves at
V18 (pipeline lib.rs:15), so a stage anchored by position changes meaning. Versions keep the old process
(model.rs:320), so one photo can carry the stage at two points.

**CF8 · Original or DNG export with a plugin stage.** `Work::File` copies bytes and writes edits to XMP
(prepare.rs:308,408). The output omits the stage, and the record leaks to other readers. This must refuse with
the placement named, or be declared source scope.

## 7. What the core must not absorb, and what it lacks

**Must not absorb (each stays where named):**
- graph scheduling, topological order, focus ordering and branch workers: host-tuned (branch_schedule.rs:16,120).
  They stay in MaterialCraft's evaluator; the kit admits per node;
- size inheritance and the 256-reference unit: medium semantics. They go in the `graph-node@1` profile and the
  adapter;
- seed inheritance and wrapping: graph semantics. The profile owns them; the kit gives a per-placement seed only;
- port polymorphism (`Any`) and missing shells: native editor concepts. They stay in the MaterialCraft adapter, on
  `GraphInstance`;
- SBS and MaterialX interchange: a third-party format duty for MaterialCraft's native writers;
- process versions and stage order: they change rendering by design (settings.rs:81-160). They stay native; the
  profile names the points;
- the catalogue model (albums, stacks, versions, keywords, GPS): an app family, `app.lightcraft.library@1`;
- scene, mesh, BVH, image-based light and camera: renderer-owned. The kit lends maps only;
- the draft stand-in policy: host interaction design, under a kit rule that plugin output never stands in
  unmarked;
- a shading language: no second host needs one. It waits for a material-family profile once a scene host exists.

**What the core lacks (general, not graph-only):**
1. a producer-result read basis (node, port, evaluation generation) beside "decode";
2. a rule for request granularity (per node or per graph), and so for where cumulative caps apply;
3. typed non-tile results in Check, and dependency sets per output;
4. reference-unit resolution semantics, since "render scale" assumes a layer space;
5. typed missing propagation, and no caching downstream of a non-ready placement;
6. authority for placements inside shared definitions that no open document owns;
7. the host pipeline version in the semantic profile;
8. a browser runtime tier, or an explicit refusal. Both hosts ship web builds, so L-024 is a suite issue;
9. field-scoped sensitive reads (location, faces) in `document.read`;
10. progressive publication (several publishes, rising quality, one final), needed once a renderer or denoiser
    is hosted.

## 8. Three contract changes to demand before a freeze

1. **D04 Resolve and Check.** Add a producer-result read basis with typed missing propagation, and forbid caching
   downstream of a failed, denied or stale placement. Make Check typed per port kind, with dependency sets per
   output.
2. **D19 Slot.** Add `Edge { node, port }` to the binding grammar, a stable graph and node identity with the
   instance path, and a typed last-known shell. Add the host pipeline version and a reference-unit scale to the
   semantic profile.
3. **D04 §3 and §4.** Define a sealed request as one placement × evaluation, and apply cumulative caps per sealed
   request. Add a browser tier, or record the owner's refusal, for every host with a web build: MaterialCraft,
   LightCraft and PhotoCraft.

## 9. Limits of this probe

Source and docs only; nothing compiled or ran. Rows in unchanged files were not reasoned through again. The 3D
verdicts have no scene host behind them. Adapter lines are estimates. Clean room: no other product's plugin
interface is described; third-party names appear only as format names already in the source.
