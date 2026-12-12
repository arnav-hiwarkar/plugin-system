# MaterialCraft (MC): plugin research and host design

Reference product: a node-based procedural material designer such as Substance 3D Designer. Rows: [materialcraft.tsv](materialcraft.tsv) (100 rows, MC001 to MC100).

This is research for the new Rust Craft plugin engine: local `.craftplugin` files, Wasmtime first, an optional isolated native helper, no plugin network, marketplace deferred, and a shared plugin window. Nothing here claims an implementation, or compatibility with any other product's plugins or file formats.

## 1. What was selected and why

The reference product's extension ecosystem has three layers. They need different host contracts, so they are kept apart:

| Layer | What it is | Rows | Host contract it needs |
|---|---|---|---|
| **Code plugins** | Python modules loaded through the editor's Plugin Manager ([plugin basics](https://helpx.adobe.com/substance-3d-designer/scripting/plugin-basics.html)) | MC001-MC019 (18 `plugin`, plus the MC016 integration) | Typed graph edits, commands, panels, tools, hooks, exporters |
| **Node and asset packs** | `.sbs`/`.sbsar` graphs sold or shared as nodes. They contain no code: they are graphs of built-in nodes | MC025, MC046-MC047, MC049-MC074 (29 `asset`) | A package-node library, determinism, cost hints, licence metadata, missing-node placeholders |
| **Automation** | The headless toolkit, BW Tools graph layout and agent bridges | MC020-MC024, MC026-MC035 (1 `suite`, 10 `module`, 4 `script`) | A headless session, command parity, deterministic output |
| **Consumers and interchange** | Engine and DCC integrations that load published materials | MC036-MC045, MC048 (11 `integration`) | A stable published interface, output usage tags, exporters |
| **Built-in reference features** | Editor features that set the bar plugins must reach | MC075-MC094 (20 `builtin`) | Each names the slot it implies (baker, exporter, spline type, SDF) |
| **Adjacent stress cases** | Other tools and specs, labelled as such | MC095-MC100 (6 `adjacent`) | Importer and exporter edge cases only |

**Genuine extension count.** 18 rows are third-party or first-party code plugins for the editor. Another 5 automation rows are scripts and modules from outside Adobe: MC020 to MC024. The code-plugin ecosystem is small and old. Several plugins target 2018-2021 versions: GraphAutoLayout lists 2018.2 to 2019 ([repo](https://github.com/csprance/GraphAutoLayout)), and Mesh Importer launched for 2018.3.1+ ([CG Channel](https://www.cgchannel.com/2019/02/xolotl-studio-releases-mesh-importer-for-substance-designer/)).

Most of the ecosystem's real extension value is in **node packs**, which are graphs rather than code. So the rows lean on named third-party node packs, as the brief asked. Each of the 26 named packs (MC049 to MC074) has a different job, verified from its listing. No popularity ranking is implied. Prices and licences change, and the search snapshots showed several listings as unavailable.

**Not padded.** The two forks of one GUI are a single row (MC021). The deprecated MV Substance nodes II (MC066) and its successor (MC067) have separate rows only because the deprecation and node-replacement flow is itself a host requirement.

## 2. Source quality and limits

- **Strong sources: vendor manuals and release notes.** Plugin basics, the Plugin Manager, packaging, the Python editor and VS Code debugging ([scripting](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/scripting/scripting)). Automation toolkit pages for each tool ([command-line tools](https://helpx.adobe.com/substance-3d-sat/command-line-tools.html)). Release notes:
  - 13.0: Spline and Path nodes; model graphs dropped ([13.0](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/release-notes/version-13-0)).
  - 15.0: USD scene export with layers and a new renderer ([15.0](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/release-notes/version-15-0)).
  - 16.0: OpenPBR and 3D SDF nodes; MDL and Iray removed; Python 3.13 ([16.0](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/release-notes/version-16-0)).
  - 16.1 (2026-12-08): MaterialX export and Illustrator artboard import ([16.1](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/release-notes/version-16-1)).
- **Medium sources: public repository pages and store listings.** GitHub, Codeberg, PyPI, Gumroad, ArtStation, Fab and Superhive. These prove that a product exists and what it does, not how well it works. I did not read any plugin's code, and installed nothing (clean room, RULES 15).
- **Weaker sources: secondary press.** 80.lv, CG Channel and Polycount were used where a product has no stable page of its own: MC004, MC010, MC062, MC071, MC073 and MC074.
- **Limits.**
  - All research came from web-search result summaries. No page was fetched in full, so details such as the Node Snippets toolbar buttons and exact baker lists are as the summaries described them.
  - MC074 (a dirt generator) is known only from an article title, and its author is not named.
  - MC016 (AYON) and MC015 (a tracker toolkit) need a network to be useful.
  - The MCP bridges (MC017 to MC019) are recent and unaudited.

## 3. MaterialCraft today (code evidence)

I read the code from `storytold/main` at **66008fcf601feea8c2913f68875b58180c5b115a**, with `git -C plugins-materialcraft show`. The previous mirror at `e78378a` is archived.

| Area | Paths and symbols | What it means for plugins |
|---|---|---|
| Plugin UI | `crates/ui-egui/src/plugin_manager.rs` `show()` | A placeholder dialog: "MaterialCraft does not load plugins yet". Refresh, Install and Browse are disabled. **There is no old plugin system to purge**, only this stub to replace. |
| Node definitions | `crates/nodes/src/node_definition.rs` `NodeDefinition { id: &'static str, …, generator, atomic, cook: Cook }`; `lib.rs` `type Cook = fn(&CookContext) -> CookResult` | Definitions are static and compiled in, and `catalog()` returns `&'static [NodeDefinition]`. Plugin nodes need owned definitions and a cook that is not a bare `fn`. |
| Cook input | `crates/nodes/src/cook_context.rs` `CookContext { w, h, seed, format, input_formats, tile, inputs: &[Option<Image>], params, resource, vars }` | This is the natural data shape for a plugin cook request. |
| Graph model | `crates/core/src/node.rs` `Node { def: String, params, bindings, functions, base, disabled }`; `graph_kind.rs` `GraphKind::{Material, Function}`; `value_type.rs` | The node's `def` is already a string, so a plugin id fits without a format change. |
| Missing nodes | `crates/core/src/missing_node.rs` `MISSING_NODE`, `missing_ports()`; `engine/src/session.rs:659` | A placeholder that keeps its ports already exists. Reuse it for an uninstalled plugin. |
| Evaluation | `crates/eval/src/graph_calls.rs` `cook()`; `prepared_graph.rs`; `node_execution.rs` `error_image()` | Nested graph calls run on a heap stack. An error turns into an error image instead of a panic. |
| Scheduling | `crates/eval/src/branch_schedule.rs` `workers()`, `estimated_cost()` (from `CookObserver::previous_ms`), `Rank { focused, downstream_cost }`, `PARALLEL_PIXELS`, `CONCURRENT_PIXELS = 3*2048*2048` | A branch-parallel scheduler with focus priority. Plugin nodes must be safe to run in parallel and need a cost hint for their first cook. |
| Cache | `crates/eval/src/cache.rs` `Cache` (256 MiB by default, 8192 entries); `cache_key.rs` `variable_key()`, `graph_tree_hash()`, using `DefaultHasher` | Content-keyed reuse. A plugin's identity and module digest must be part of the key. |
| Cancel and GPU | `crates/eval/src/options.rs` `Options { cancel: Option<&AtomicBool>, blur_executor, device_work, max_size, only }`; `gpu_work.rs` `GpuWork` | Cancel is checked only between nodes, so a plugin cook also needs a timeout inside the cook (Wasmtime epochs). |
| Commands | `crates/engine/src/commands.rs` `CommandSpec { id, label, menu, shortcut, params, enabled, run }`, `execute()`, `list()` | One command registry serves the menus, shortcuts, CLI, control channel and MCP. Plugin commands should join this registry. |
| Undo | `crates/engine/src/session.rs` `Session::edit(label, f)`, `edit_merged`, `begin_group`; `document_history.rs` `DocumentHistory` (snapshot based) | A plugin edit batch maps to one `Session::edit` step. |
| Library | `crates/engine/src/node_library.rs` `NodeLibrary::load/entries`, `library_source.rs`, `linked_packages.rs` | Package graphs from SBS files are lent to the library. This is where node packs land. |
| Export and bake | `crates/engine/src/material_bake.rs` `export_to(…, emit: &mut dyn FnMut(Exported))`, `encode_maps`; `export_request.rs` `ExportRequest` | The exporter seam: an emitter of `Exported` maps. |
| Geometry | `crates/geom/src/gbuffer.rs` `UvGBuffer`, `surface_at`; `unwrap.rs` `auto_unwrap`; `formats/src/mesh.rs` `load_mesh` (OBJ and glTF, 4M-triangle cap) | Inputs for baker and mesh plugins. |
| Interchange | `crates/formats/src/sbs/*` (reader, writer, warnings); `formats/src/material/archive.rs`; `project.rs` | Reads and writes SBS, with documented incomplete parity (ROADMAP: 494 of 546 measured roots exact). |
| Automation | `crates/automation/src/{headless,rpc,security,budgets}.rs`, `server/material_craft_mcp.rs`; `MAX_REQUEST_BYTES = 8 MiB`, `MAX_BATCH_STEPS = 256`, token-gated loopback | MaterialCraft already has the MCP and headless features that MC017 to MC021 add to the reference product. |

**Behaviour to keep while adding plugins:**
- Deterministic content-keyed caching.
- Focus-first branch scheduling.
- Cancellation between nodes.
- Previews capped by `max_size`.
- Error images instead of failures.
- Missing-node placeholders that keep their ports.
- Snapshot undo with merge keys.
- Command parity across the UI, CLI, RPC and MCP.
- Workspace-confined automation and its budgets.
- The web (wasm32) build. Plugins are native-only at first, and the web build must say so, not crash.

## 4. Gaps and exact host changes

### 4.1 Node registry (families: graph, raster)
Rows: MC002, MC005, MC008, MC049-MC074 and MC082-MC089.

Replace `catalog()` and `find()` with a session-owned `NodeRegistry`. Built-in definitions stay static, and plugin definitions are owned:

```rust
pub enum NodeSource { Builtin, Package { uri: Arc<str> }, Plugin { id: PluginId, version: Version, module: ModuleDigest } }
pub struct NodeDef { id: NodeDefId, label: Arc<str>, category: Arc<str>, inputs: Vec<PortDefinition>, outputs: Vec<PortDefinition>,
                     params: Vec<ParameterDefinition>, generator: bool, source: NodeSource, cook: CookFn, cost: CostHint }
pub enum CookFn { Native(Cook), Plugin(PluginNodeHandle) }
pub struct CostHint { per_megapixel_ms: f32, parallel_safe: bool, needs_gpu: bool }
```

- **Ids.** Plugin node ids are namespaced as `plugin:<plugin-id>/<node-id>`, which fits in `Node.def: String`. Saving writes `{ plugin, version }` into the node, so a document opened without the plugin shows `MISSING_NODE` with the saved ports (`missing_ports`).
- **Call sites.** Every `materialcraft_nodes::find(&node.def)` call goes through `session.registry()`. There are about 12 call sites in `engine/src/*` (for example `node_cmds.rs:54` and `inspect.rs:49`).
- **Plugin cook ABI.**
  - The plugin receives `CookRequest { w, h, seed, tile: [bool;2], format, inputs: [PlaneRef], params: ParamBlock }` and returns `CookReply { outputs: [PlaneOut] }`.
  - The host passes planes through shared linear memory, as f32 gray or RGBA. Half and integer formats are applied by `output_precision::apply` on the host, never by the plugin.
- **Determinism contract.** The same request must produce the same bits. Plugins get no clock, no RNG other than `seed`, and no file or network access. Wasm float NaN canonicalization is on. `craft-ext check` cooks every node twice and fails on a mismatch.
- **Cache key.** In `cache_key.rs`, every plugin node also hashes `(PluginId, Version, ModuleDigest)`, so upgrading a plugin invalidates exactly its nodes. `graph_digest::hash` does the same for package digests.

### 4.2 Scheduling and threads
- **Instances.** The scheduler (`branch_schedule::run`) may call a plugin node from several workers at once. The runtime keeps one Wasmtime instance per worker per plugin, pooled with a cap.
- **Memory.** Instance memory counts toward a per-cook budget (the kit's K9 per-run total) next to `Cache::set_limit`.
- **First cook.** `estimated_cost` falls back to `CostHint.per_megapixel_ms × area` when `previous_ms` has no entry.
- **Cancel and timeouts.** Cancellation keeps the `Options.cancel` check between nodes. Inside a plugin cook, the host bumps the epoch when `cancel` flips. A wall-clock cap per cook gives a `Timeout` error image.
- **Preview size.** Plugins never see `max_size`. They get the final preview size and must not branch on preview versus final, because the conformance test compares a downscaled final with the preview.
- **GPU.** No raw device access in the first phase. A later `GpuProgram` (kit WGSL) runs through the same queue as `blur_executor` and is recorded in `GpuWork`.

### 4.3 Graph edits, commands and undo (families: graph, action, data)
Rows: MC001-MC005, MC011, MC022 and MC028.

```rust
pub enum GraphEdit { AddNode { def: NodeDefId, pos: [f32;2], params: Vec<(ParamId, Value)> }, Connect { from: PortRef, to: PortRef },
                     Disconnect(PortRef), SetParam { node: NodeRef, param: ParamId, value: Value }, MoveNodes(Vec<(NodeRef,[f32;2])>),
                     Delete(Vec<NodeRef>), Rewire { from: PortRef, to: PortRef }, AddFrame { .. } }
pub struct EditBatch { graph: GraphRef, label: String, edits: Vec<GraphEdit> }
```

- **Where edits run.** `doc.apply(EditBatch)` runs inside one `Session::edit(label, …)`, which gives one undo step. Edits are checked against the registry at the boundary, and a bad port or type rejects the whole batch.
- **Refs.** `NodeRef` and `PortRef` are opaque handles, which stops plugins from depending on `NodeId` reuse.
- **Read side.** `GraphQuery` returns topology, definitions, params, node extents and the content digest for MC005.
- **Function-graph builder (MC002, MC022).** Uses the same batch over `GraphKind::Function`, with an op catalogue query over the 85 function ops.
- **Plugin commands.** They become dynamic `CommandSpec` entries. `commands.rs` changes from a static slice to a registry with `id: Arc<str>`, and `Run` becomes `enum Run { Native(fn), Plugin(handle) }`. They then show up in the menus, shortcuts, palette, CLI, RPC and MCP without extra wiring. Plugin command ids are namespaced, and a command declares its required capabilities in the manifest.

### 4.4 Panels, tools and events (families: panel, tool, observer)
Rows: MC004, MC010 and MC076.

- **Plugin manager.** The shared kit plugin window replaces `plugin_manager.rs` (install a local `.craftplugin`, enable, consent, remove). The panels, the 2D-view tools with handles and pen input, and the status bar come from the kit UI painter.
- **Events.** Plugins get `SelectionChanged`, `GraphChanged { revision }`, `OutputsCooked { graph, outputs: [(id, digest)] }`, `BeforeSave`, `AfterSave` and `BeforeExport`. They are delivered on the plugin's own instance (hooks get a separate instance, kit K3) and are coalesced by revision.

### 4.5 Exporters, importers and codecs (family: codec)
Rows: MC012, MC013, MC036-MC048, MC081, MC091-MC093 and MC098-MC100.

```rust
pub struct ExportJob { graph: GraphRef, outputs: Vec<CookedOutput>, model: MaterialModel, request: ExportRequest, target: GrantedDir }
pub struct CookedOutput { identifier: String, usage: String, color_space: ColorSpace, image: PlaneRef, format: OutputFormat }
```

- **Exporters.** An exporter plugin receives `ExportJob` from the `material_bake::export_to` emitter and writes only inside `GrantedDir`, a folder the user picked for this job. It returns a written-file list for the export report.
- **Mip export (MC012).** Needs `CookRequest` at several sizes, so an exporter may ask the host for extra cooks through `cook(graph, output, size)`. That request is budgeted.
- **Frame export (MC013).** Needs a parameter sweep: a host batch cook with `overrides` per frame (`Options.overrides`).
- **Importers.** They return a `Package` fragment or resources, are checked by the same limits as `formats` (`MAX_RESOURCE`, the mesh caps), and never touch the session directly.
- **Material model (MC094).** `MaterialModel` (OpenPBR-style usages) becomes graph metadata, so exporters such as MaterialX (MC092) and remappers (MC048) check usage tags in one place.

### 4.6 Geometry (family: scene)
Rows: MC006, MC008, MC032, MC034 and MC089-MC091.

- **Bakers.** A baker plugin reads `MeshView { positions, normals, uvs, indices, material }` and `UvGBuffer` (shared, read-only, via `geom::gbuffer`) and returns planes. The host owns mesh decoding (`formats::mesh::load_mesh`, its limits and `auto_unwrap`), so plugins never parse mesh files.
- **Geometry in graphs.** A geometry port kind (`PortKind::Geometry`) is a later phase for MC008 and MC034. It needs a mesh value in the cache and a deterministic mesh-to-map raster node. Model graphs were dropped in the reference product at 13.0, so this is opportunity, not parity.
- **SDF (MC089).** Fits the function graph: SDF ops as function ops, plus a raymarch render node with a step budget.

### 4.7 Automation and safety (family: automation)
Rows: MC007, MC015-MC024 and MC026-MC035.

- **No plugin sockets.** Agent bridges in the reference product are plugins that open sockets (MC017 to MC019). In MaterialCraft the host already owns the transport (`automation::security` tokens, loopback, budgets), so plugins get **no sockets** (RULES 16). Agents reach plugin features because plugin commands live in the same registry.
- **Consent.** `CommandSpec` gains `destructive: bool` and `capabilities: CapSet`, so MCP listings can show them and ask for consent (MC018).
- **No code injection.** Running arbitrary code sent by an agent (MC019) is refused by design.
- **Headless.** `Headless` loads enabled plugins from the local store, with the same consent record as the UI. A headless cook with a missing plugin node fails with a named error (`MissingPlugin { id, version }`), never a silent error image in exported files.
- **Network-only workflows.** MC007, MC015 and MC016 stay out of scope until the owner lifts RULES 16. Their file-only halves (a drop folder, save hooks) work now.

### 4.8 Node packs (family: raster, data)
Rows: MC025, MC046, MC047 and MC049-MC074.

Node packs are graphs, not code. The host needs:
- Local package folders that `NodeLibrary::load` indexes, beside `assets/sbs`.
- Fast lazy indexing for large packs (MC055).
- `licence` and `source` fields shown in the library (MC047, MC070).
- A node-replacement map for deprecated packs (MC066 to MC067).
- Cost hints learned from `previous_ms`.

A pack can ship inside a `.craftplugin` as data only, with no module and no capabilities, so installing it needs no code consent. How faithfully they cook depends on SBS parity (ROADMAP): a pack that uses unsupported built-ins shows `missing_node` entries, not wrong pixels.

## 5. Family to architecture map

| Family | Rows | Host seam |
|---|---|---|
| raster | MC031, MC049-MC074, MC083-MC086, MC097 | `NodeRegistry` + `CookFn::Plugin`, determinism, cache key, scheduler |
| graph | MC001-MC003, MC005, MC022, MC028, MC082, MC095, MC096 | `GraphQuery`, `EditBatch` in `Session::edit`, function builder |
| automation | MC007, MC015-MC021, MC023, MC024, MC026, MC027, MC029, MC030, MC035, MC045, MC078, MC079 | Dynamic `CommandSpec`, headless plugin load, capability flags |
| codec | MC012, MC013, MC036-MC044, MC048, MC081, MC092, MC098, MC099 | `ExportJob`, importer slot, `GrantedDir` |
| data | MC011, MC014, MC025, MC033, MC046, MC047, MC077, MC080, MC094, MC100 | Resources, packages, project plugin list, `MaterialModel` |
| scene | MC006, MC008, MC032, MC034, MC089-MC091 | `MeshView` + `UvGBuffer`, baker slot, geometry port (later) |
| vector | MC009, MC087, MC088, MC093 | Spline value and port kind, curve raster helpers |
| panel, tool, action | MC004, MC010, MC075, MC076 | Kit UI: plugin window, panels, 2D-view tool, manifest entry |

## 6. Deep traces of hard cases

**MC012, mip exporter.**
1. The user picks Export with the "DDS with mips" target.
2. The host builds `ExportJob`. The plugin asks for `cook(graph, "basecolor", 2048)`, then 1024 and so on down to 1.
3. The host runs each request through `graph_calls::cook` with `Options { max_size: None, overrides }` and the shared `Cache`. Every request counts toward the job budget.
4. The plugin compresses in Wasm, which is slow. BC encoding at 4K may need the native helper. The plugin writes `name.dds` into `GrantedDir`.
5. Failure cases:
   - Cancel during level 3: no partial file is left, because the host writes to a temp file and renames it.
   - The budget is exceeded: a named error appears in the export report.

**MC008, mesh tools in a graph.** This needs `PortKind::Geometry`. Mesh values are hashed by content into the cache key. The mesh-to-height raster must be deterministic: fixed triangle order and no GPU atomics, or a CPU fallback that matches bit for bit. Phase 2 at the earliest. Proof: the same graph gives the same digest on two machines.

**MC005, remove duplicates.**
1. `GraphQuery` returns each node's content digest (the same value as `variable_key` plus the input digests).
2. The plugin groups nodes with equal digests and builds one `EditBatch` of `Rewire` and `Delete` edits.
3. It is a single undo step. A dry run returns the plan without applying it.

**MC019 to MC018, agent control.** The safe shape already exists in MaterialCraft: MCP calls `commands::execute`. Plugin commands join the same registry, flagged as `destructive`. The risk to block is plugins that open their own transport.

**MC064, iterated blur pack (data-only).** It cooks with built-in blurs only. The risk is speed: the first cook has no cost history, so the scheduler may put its long chain last. The fix is a `CostHint` per package graph, kept from earlier sessions in library cache prefs (`library_cache_prefs.rs`).

## 7. More creative uses
- Data-only node packs as the first plugin kind: no code, no consent, easy to test for determinism.
- A plugin that bakes the graph into a reusable package of built-ins, so it can be published without plugin nodes (MC081 publish check).
- Exporters for engine-specific channel packing, driven by `MaterialModel` usage tags.
- A layout plugin used by agents. MCP-generated graphs are unreadable today, and MC028 shows the need.
- Cross-app: a TextureCraft mesh-map input (which already exists via `.mcmat`) feeding a plugin baker.

## 8. Proof scenarios (including failure)
1. **Install and cook.** Install a local `.craftplugin` with one gray generator node. Add it, cook it, save, reopen, then export through the CLI headless. The digest is the same in the UI and headless.
2. **Missing plugin.** Uninstall the plugin and reopen the file. The node is `MISSING_NODE` with its ports and plugin id kept. Saving round-trips it unchanged. Headless export fails with `MissingPlugin`.
3. **Determinism gate.** `craft-ext check` cooks each node twice and at two worker counts, and fails a plugin that reads uninitialized memory or uses a hidden RNG.
4. **Cancel and timeout.** A plugin that loops forever: the UI stays responsive, the cook ends with a `Timeout` error image, and other branches still finish.
5. **Undo.** A layout command moving 200 nodes is one undo step. A failing `EditBatch` changes nothing.
6. **Upgrade.** Replace the plugin with a new module digest. Only its nodes and their downstream nodes re-cook, which the cache hit counts show.
7. **Capability refusal.** An exporter tries to write outside `GrantedDir` and gets an error. Nothing is written.
8. **Web build.** The wasm32 app shows the plugin window as "not available in the browser" and opens documents that contain plugin nodes as missing nodes.

## 9. Order (suggested)
1. Registry and data-only packs.
2. Plugin cook nodes (CPU) with the determinism gate.
3. `EditBatch` and dynamic commands.
4. Exporter slot.
5. Baker slot.
6. GPU programs.
7. Geometry ports.
8. The native helper for heavy codecs.

Each step goes through the kit first and is shared with the other apps (RULES 3). MaterialCraft holds only the registry wiring, the command registry change and the export and bake seams.
