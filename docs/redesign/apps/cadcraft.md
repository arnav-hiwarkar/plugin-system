# CADCraft (CC): plugin research and host design

Lane: CADCraft, measured against AutoCAD and its extension ecosystem. Focus areas: drafting, persistent custom
entities, precision, geometry, plotting and where macros stop. The companion table is [cadcraft.tsv](cadcraft.tsv)
(100 rows, CC001 to CC100).

Everything below is a **proposal**. None of it is built, and nothing here claims compatibility with AutoCAD, its file
formats beyond what CADCraft already reads and writes, or any third-party extension.

## 1. Inputs and limits

- **App source.** Read-only from `../main/cadcraft` at `47d9d01f98f5899a59e757d0621e01e032b28f7e`
  (2026-12-11, "Docs: correct Launcher and LoopCraft links (#4089)"). There is no `plugins-cadcraft` mirror in this
  workspace, so `git -C plugins-cadcraft show storytold/main:…` could not be used.
- **Plugin docs.** CADCraft does not appear in `plugins-home` (`STATUS.md`, `docs/NEXT-WORK.md` or
  `reference/designs/D-SUITE.md`). This lane uses D-SUITE's vocabulary: `CoreHost`, profile traits, DOC-CORE `DocEdit`
  and `Schema`, and the `wasmtime`/`wasmi`/`helper` backends. It then adds a CAD profile, which D-SUITE does not have.
- **Owner direction inside the app.** `docs/gaps.md` row **E4** says: "Plug-in API (owner decision: Rust/WASM plug-ins
  rather than ObjectARX/.NET)". Row **E1** lists what AutoLISP still lacks: ActiveX `vlax-`/`vla-`, DCL, reactors and
  a Startup Suite. Row **E5** is CUI customisation.
- **Clean room.** Sources are public vendor product pages, end-user help, vendor blogs, trade press and directory
  listings. No SDK reference, headers, samples, GPL code or installs were read. CC046 cites a product overview and CC100 a vendor migration guide.
- **Fetch status (2026-12-12).** Most URLs returned HTTP 200 to a plain client. Some returned 403 to scripted fetches
  because of bot blocking: autodesk.com product pages, knowledge.autodesk.com, landfx.com, hexagon.com, esri.com and
  cadhatch.com. Search engines index them with matching content. `jtbworld.com` (bare domain) showed a hosting
  "not available" page, but the JTB Rebar help path (CC075) loads. Popularity was not ranked, and no download or
  user counts are claimed.

## 2. What the 100 rows are

| Kind | Rows | What they are |
|---|---|---|
| suite | 14 | Autodesk's seven toolsets (CC001–CC007), Express Tools (CC009), ToolPac, GeoTools, CADPower, CADWorx, CADprofi and Carlson |
| plugin | 23 | Independent commercial add-ins: Land F/X, Transoft, Spatial Manager, point-cloud tools, HVAC, fire and electrical tools, purge tools |
| module | 17 | Named Express Tools commands (CC010–CC026). Each is a distinct small extension, useful as a stress case for the API |
| script | 17 | Named free AutoLISP programs from one author, Lee Mac (CC050–CC066). They stand for the macro layer and its reactor patterns |
| builtin | 18 | AutoCAD features that third parties replicate or hook into: action macros, VBA, scripts, plot styles and plotter configs, proxies, dynamic blocks, sheet sets and similar |
| integration | 7 | Autodesk and partner bridges: ScriptPro, Automation API, Desktop Connector, Vault, Reference Manager, ArcGIS and Bluebeam |
| asset | 1 | A hatch pattern library (CC099) |
| adjacent | 3 | Advance Steel (CC008), F/X CAD (CC079) and BricsCAD application migration (CC100). Each is labelled as a stress case, not as a target |

The real independent third-party extensions are the plugin and suite rows outside Autodesk, about 31. Lee Mac's 17
scripts are real, named and distinct, but they come from one author, so the table does not treat them as 17 vendors.
The ecosystem is very large; the Autodesk App Store lists thousands of AutoCAD apps. I chose rows to cover every
architectural pressure point (custom entities, reactors, batch, plotting, data, point clouds, GIS), not to rank
market share.

Source quality, best first:
1. Autodesk help pages: Express Tools reference, action macros, proxy objects, plot styles, dynamic blocks and
   geolocation.
2. Vendor product pages: DotSoft, Lee Mac, Transoft, Spatial Manager, Leica, FARO, Design Master, Bluebeam and
   CADprofi.
3. Vendor blogs and trade press: GeoTools/CADPower (CIMdata), Undet (GIM International) and purge apps (Autodesk
   blog).
4. Directory listings: HydraCAD (SourceForge), and Batch Script Runner and TL Text Along Curve (Autodesk Marketplace).
   These are the weakest sources.

Key sources:
- [Express Tools reference](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-CC626232-DC3A-45E1-B3C8-DF3F79186DE2.htm)
- [Custom and proxy objects](https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-LT/files/GUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38.htm)
- [Action macros](https://help.autodesk.com/cloudhelp/2025/ENU/AutoCAD-Customization/files/GUID-6F3A7AB7-C85B-4331-BBC4-D9A75E5D1C99.htm)
- [Plotter configs and plot styles](https://help.autodesk.com/cloudhelp/2025/ENU/AutoCAD-Customization/files/GUID-1FB1C1F5-82CD-4912-8549-84FF7DD91EBB.htm)
- [Lee Mac programs index](https://lee-mac.com/programs.html)
- [Specialized toolsets](https://www.autodesk.com/blogs/autocad/whats-new-autocad-2019-specialized-toolsets/)

## 3. What CADCraft has today (preserve it)

CADCraft already has the building blocks of a plugin host. It has no plugin loader.

| Area | Where | What to keep |
|---|---|---|
| Command spine | `crates/engine/src/cmd.rs:79` `CommandSpec { id, label, menu, shortcut, aliases, params, enabled, run, undoable, interactive, transparent }`; `find_command` `:234`; `resolve_alias` | About 477 `CommandSpec::new` rows. Ids are AutoCAD command names in lower case. Built-in names win over aliases, as the LISP `c:` rule does |
| Execute and undo | `crates/engine/src/session/execute.rs:11` `Session::execute` → `execute_guarded` | `catch_unwind` around the command and the passes after it, which restores `Arc<Drawing>` and the selection on panic. `refuse_non_finite` (`finite.rs:22`) rejects NaN and infinite results. One `Snapshot { label, doc: Arc<Drawing>, selection }` per changed command (`doc_state.rs:5`). `UndoCtl` marks and groups (`undoctl.rs:27`). LISP routines fold into one step (`lisp.rs:816` `lisp_groups_undo`) |
| Prompt machines | `crates/engine/src/prompt.rs:354` `trait Interactive { prompt, input, begin, cancelled, preview, preview_objects, live_value, live_factor, highlight, highlight_all, drag, text_editor, display_only }`; `Input { Point, Deferred, Keyword, Text, Pick, Enter, Cancel }` | The interactive contract plugin tools must match, including rubber band, `drag` transform preview and Dynamic Input values |
| Model | `crates/doc/src/entity.rs:13` `Entity { handle, common, kind }`; `:85` closed `EntityKind` (31 variants, including `Unknown { dxf_type, tags, graphics }`); `Prim` decomposition for snap, trim and render | `Unknown` is CADCraft's existing missing-application behaviour |
| Proxy graphics | `crates/doc/src/entity/proxy.rs` decodes ACAD_PROXY_ENTITY graphics into read-only entities, with hard caps (`MAX_BYTES` 16 MiB, `MAX_ENTITIES` 100k, `MAX_MATRICES` 64) | The template for "plugin missing" rendering |
| Foreign data | `crates/doc/src/foreign.rs` `Foreign { classes, objects, dictionary, entities: ForeignExtra { xdict, reactors, xdata, … }, class_order, handles }` | Round-trips other applications' custom objects, persistent reactors and dictionaries (gaps FF1) |
| Xdata | `crates/doc/src/entity/xdata.rs` `MAX_XDATA_GROUPS` 16 384, `MAX_XDATA_STRING` 255, `RESERVED_XDATA_APPS` (`CADCRAFT`, …), `check_xdata_groups` | Hostile-input checks that plugin writes must also go through |
| Store | `crates/doc/src/store.rs:29` chunked `EntityStore` with `Arc` chunks and hash shards | Cheap snapshots, which make per-edit undo affordable |
| Precision | `crates/engine/src/units.rs` `format_distance(v, lunits, luprec)`, `format_angle`, `parse_distance`; f64 throughout `cadcraft_geom` | One formatter for LUNITS and LUPREC. Plugins must not reimplement it |
| Snaps | `crates/engine/src/snap.rs` `SnapHit`, `SnapSource`; `assoc.rs:186` `SnapIndex` | Snap candidates come from `Prim`, so custom entities snap if they yield prims |
| Plotting | `crates/doc/src/plotter.rs` `PlotterConfig` (`*.plotter.json`; `.pc3` is not read); `crates/engine/src/cmd/file.rs:34` `PlotHook = fn(&Drawing, &Space, &Value) -> Result<Vec<u8>, String>`; `crates/io/src/plotter.rs` PDF, PNG and SVG; `crates/doc/src/plotstyle.rs` `PlotStyleTable` | One function-pointer hook, installed by the app |
| Macros | `crates/engine/src/lisp/*` and `docs/autolisp.md`: APPLOAD, `acad.lsp`/`acaddoc.lsp`, `entget/entmod/entmake` with `-3` xdata, `ssget`, `vlax-curve-*`; no ActiveX `vla-`, DCL or reactors | Keep LISP host-native. Plugins sit beside it, not inside it |
| Automation | `crates/mcp/src/tools.rs` `execute` tool; `crates/ui-egui/src/control.rs`; `crates/engine/src/file_access/commands.rs:514` `refusal` | Every command is reachable headless and is gated by the read and write roots (AGENTS rule 18) |
| Rules | `unsafe_code = "forbid"` in the workspace; layering L0 `geom` … L5 `ui-egui`/`mcp` (`cargo xtask layers`); `cadcraft-web` is a wasm build | The plugin runtime must run on the web (`wasmi`), and the native helper sits outside the process |

Built-in commands already cover several of the rows:
- `burst` (`cmd/blocks/burst.rs`) and `flatten` (`cmd/modify2.rs`) for CC013 and CC015
- `count` (`cmd/inquiry.rs`) for CC042
- data extraction (`cmd/blocks/extract.rs`) for CC032
- `publish` (`cmd/exchange.rs`) for CC035
- drawing compare (`cmd/file/compare.rs`) for CC044
- `txt2mtxt` (`engine/src/cmd.rs` registers `txt2mtxt::specs()`) for CC011

For these, a plugin should be able to reproduce the built-in, and that reproduction is the conformance test. The
built-in is not replaced.

## 4. Gaps the rows expose

1. **No dynamic command registry.** `CommandSpec` is `&'static` with `fn` pointers, and `find_command` scans a
   `static` table.
2. **No persistent custom entity.** `EntityKind` is closed. `Unknown` is read-only and carries raw tags only.
   CC001, CC004, CC006, CC019, CC080, CC081 and CC085 all need objects that keep their own data, draw themselves,
   offer grips and survive save.
3. **No observers.** LISP has no reactors (gaps E1). CC052 to CC056, CC062 and CC063 are reactor patterns.
   `after_command` (`session/interactive.rs:642`) is the natural event point, but nothing outside the engine can
   subscribe to it.
4. **No per-drawing plugin data.** Only raw xdata (255-byte strings, 16 KB total) and foreign dictionaries exist,
   and the reserved `CADCRAFT` application blocks the obvious namespace.
5. **The plot pipeline is a single function pointer.** There are no plot-time decorations (stamps), no
   per-object plot-style override hooks and no extra output writers (CC033 to CC035, CC094).
6. **No batch-over-files job.** CC030, CC045, CC051, CC058, CC064 and CC096 need a headless per-file session with
   timeout and a log. `cadcraft-cli run` works on one file per call.
7. **No geometry service surface.** Offset, intersect, region booleans, projection and closest point exist inside
   `cadcraft_geom` and the engine, but no wire exposes them. Without one, plugins would each ship divergent
   geometry.
8. **No asset-only extension.** Pattern files (CC040, CC099), linetypes (CC020) and symbol libraries (CC002, CC089)
   should install without code.

## 5. Proposed host and adapter changes

### 5.1 A CAD profile

This adds a `cad` profile to D-SUITE §2.3. It has no default methods, so an adapter that omits a method fails to
compile:

```rust
pub trait CadHost: DocHost {
    fn units(&self) -> Units;
    fn format(&self, q: Quantity) -> String;
    fn parse(&self, s: &str, kind: QuantityKind) -> Option<f64>;
    fn geom(&self, q: GeomQuery) -> Result<GeomAnswer, GeomError>;
    fn spatial(&self, space: SpaceRef, area: Bounds2, filter: KindFilter, page: Page) -> EntityPage;
    fn tables(&self, t: TableKind) -> Vec<TableRecord>;
    fn plot(&self) -> &dyn PlotRegistry;
    fn classes(&self) -> &dyn ClassRegistry;
}

pub struct Units { pub lunits: LinearUnits, pub luprec: u8, pub aunits: AngularUnits, pub auprec: u8, pub insunits: InsUnits, pub eps: f64 }
pub enum Quantity { Distance(f64), Angle(f64), Area(f64), Point(Vec2) }
pub enum GeomQuery {
    Intersect { a: CurveRef, b: CurveRef, extend: Extend },
    Offset { curve: CurveRef, distance: f64, gap: GapType },
    ClosestPoint { curve: CurveRef, to: Vec2 },
    PointAtDist { curve: CurveRef, dist: f64 },
    Area { region: RegionRef },
    Boolean { op: BoolOp, a: Vec<RegionRef>, b: Vec<RegionRef> },
    Boundary { seed: Vec2, space: SpaceRef },
    Project { entities: Vec<Handle>, onto: Plane },
}
pub enum CurveRef { Entity(Handle), Inline(Curve) }
```

Rules for the profile:
- **Numbers.** World coordinates are `f64` everywhere. JSON keeps them exact through `serde_json`'s shortest
  round-trip formatting.
- **Bulk geometry.** Bulk geometry, such as `spatial` pages and the custom-entity graphics cache, uses the D-SUITE
  §2.7 fixed-layout path: `#[repr(C)]` vertex arrays in guest memory.
- **Non-finite values.** The kit's schema check refuses non-finite values before the adapter sees them. The existing
  `refuse_non_finite` stays as the second line of defence.
- **Units and formatting.** `format` and `parse` call `units.rs` and nothing else. This covers CC053, CC065, CC072
  and CC093. Plugins never see LUNITS rules.
- **Geometry.** `geom` is computed by the host and is deterministic. It returns `GeomError::Degenerate` and
  `GeomError::NoSolution` rather than panicking, so CC010, CC024, CC038 and CC073 share one implementation.

### 5.2 Commands: from a static table to a registry

```rust
pub enum CommandRef<'a> { Builtin(&'static CommandSpec), Plugin(&'a PluginCommand) }
pub struct PluginCommand { pub id: CmdId, pub plugin: PluginId, pub label: String, pub menu: Vec<String>,
    pub aliases: Vec<String>, pub params: ParamSchema, pub undoable: bool, pub interactive: bool, pub transparent: bool }
pub struct CmdId(String);
```

How the registry behaves:
- **Names.** The registered id is always `vendor.plugin:name`. A bare typed name and any aliases are added only if
  they do not collide with a built-in command, a user alias or another plugin. A collision does not register, and the
  manager window reports it.
- **Lookup.** `find_command` becomes `Registry::find(&self, id) -> Option<CommandRef>`. Built-ins stay a `static`
  table, so they cost nothing.
- **Execute.** `execute_guarded` keeps its order: roots refusal, `enabled`, block-editor refusal, guarded run,
  `after_command`, `refuse_non_finite`, undo push. It gains one branch: a `Plugin` command runs through the kit, and
  its `DocEdit` is applied inside the same guard.
- **Automation.** MCP `execute`, the control channel, scripts and LISP `(command "vendor.plugin:name" …)` all reach
  plugin commands with no further work. `cargo xtask parity` would still count only built-ins.
- **Interactive tools.** These follow `trait Interactive` call for call: `prompt`, `input`, `preview` and `drag`.
  - `preview` is called at most once per frame with a hard 4 ms budget. If it misses the budget, the last preview
    stays on screen and the prompt shows "preview slow".
  - Plugins should prefer `drag(transform)`, which the UI draws from geometry it uploaded once, and `preview_objects`
    returning plain `EntityKind`s.
  - `live_value` and `live_factor` go through `format` so Dynamic Input matches built-ins.
  - Rows that rely on this: CC050, CC080 and CC098.

### 5.3 Persistent custom entities

This is the core addition. Proposed model:

```rust
pub enum EntityKind { /* … existing 31 … */ Plugin(PluginEntity) }
pub struct PluginEntity {
    pub class: ClassKey,
    pub data: Arc<[u8]>,
    pub data_version: u32,
    pub graphics: Arc<Vec<Entity>>,
    pub grips: Arc<Vec<Grip>>,
    pub refs: Vec<Handle>,
    pub stale: bool,
}
pub struct ClassKey { pub plugin: PluginId, pub name: String }
pub trait ClassRegistry { fn class(&self, k: &ClassKey) -> Option<ClassCaps>; }
pub struct ClassCaps { pub explode: bool, pub transform: TransformCaps, pub grips: bool, pub snaps: bool, pub max_data: u32 }
```

The plugin implements these class calls, each run in Wasm with fuel:
- `regen(data, ctx) -> Graphics { entities, grips, snap_points }`
- `transform(data, Mat3) -> data`
- `grip_moved(data, grip, to) -> data`
- `explode(data) -> Vec<EntityKind>`
- `refs_changed(data, changes) -> Option<data>`

How the host treats a plugin entity:
- **Never drawn by calling the plugin.** Render, snap (via `Prim` from `graphics`), extents, selection and plot all
  read the cached `graphics`. The plugin runs only when `data` or a referenced handle changes. A 200k-entity
  drawing (the size `doc_state.rs` was timed on) therefore costs no plugin calls per frame.
- **Regeneration.** It runs on the engine thread inside the command's `DocEdit`, so the new graphics land in the same
  `Snapshot`. Undo and redo just swap `Arc<Drawing>` and never call the plugin.
- **Edits without the plugin.** MOVE, ROTATE, SCALE and MIRROR on a plugin entity call `transform` when the plugin
  is loaded. Otherwise:
  - If `ClassCaps.transform` declared `Affine`, the host transforms the cached `graphics` and sets `stale = true`.
  - If not, the edit is refused with a message.
- **Plugin missing or failing.** This is the CC036 behaviour and generalises today's `Unknown` and proxy path. The
  entity:
  - draws its cache, which is read-only like proxy graphics;
  - keeps `data` byte for byte;
  - stays on its layer;
  - shows "Needs plugin X (not installed)" in Properties and in `audit`.

  ERASE, layer changes and COPY are allowed, the last because the data is opaque bytes. Everything else is refused.
- **Saving.** The native format keeps `PluginEntity` through serde. DXF and DWG mapping is out of scope for the first
  unit. It must not invent an interchange claim. The safe first step for DXF is to write the cached graphics as
  plain entities in an anonymous block and keep `data` in an extension dictionary XRECORD under a non-reserved
  application name. That needs a decision before it is built, and the exact names are not proposed here.
- **Limits.**
  - `max_data` is declared by the class and capped at 1 MiB.
  - Graphics are capped at the existing `proxy.rs` limits: 100k entities and 1M vertices.
  - Every `EntityKind` in `graphics` passes the same finite and xdata checks as user edits.

Hardest rows traced through this model:
- **ARCTEXT (CC019)** and **TL Text Along Curve (CC098).** The class data holds the string, the style name and
  `refs = [arc]`. When the arc changes, `refs_changed` lays out the glyphs again using host fonts (`crates/fonts`).
  The plugin never loads font files. Plain text in `graphics` means plotting and PDF text need nothing new.
- **AutoTURN (CC080).** A path entity holds a vehicle id and control points. A drag preview runs `regen` at reduced
  sampling under the 4 ms budget, and the committed entity is regenerated at full sampling. The vehicle library is
  an asset folder in the bundle, read-only.
- **ParkCAD (CC081).** A layout entity has `refs = [boundary, exclusions…]`. Moving the boundary goes through
  `refs_changed`, the layout regenerates and the stall count updates, all in one undo step. The reports are a plugin
  command that writes a `Table` entity.
- **MEP and plant runs (CC004, CC006, CC085, CC087).** Connectivity across entities lives in per-drawing plugin data
  (§5.5) as a graph keyed by handle. Each fitting is a `PluginEntity`. A grip edit on one segment returns a `DocEdit`
  that updates its neighbours, and the edit is applied atomically.

### 5.4 Observers, the reactor boundary

```rust
pub enum CadEvent {
    CommandStarted { id: CmdId },
    CommandEnded { id: CmdId, ok: bool },
    Changed(ChangeSet),
    DocReplaced { reason: Replace },
    BeforeSave { path: SafePath },
    BeforePlot { job: PlotJobId },
}
pub struct ChangeSet { pub added: Vec<Handle>, pub modified: Vec<Handle>, pub erased: Vec<Handle>, pub by: Actor }
pub enum Replace { Undo, Redo, Open, Revert, BlockEditor }
```

How observers behave:
- **Computing changes.** `ChangeSet` is computed in `after_command` by comparing the old and new `EntityStore`. Chunks
  are compared by `Arc` pointer first, so the diff costs proportional to the changed chunks, not to the drawing.
- **Reacting with edits.** An observer may answer with one `DocEdit`. The host folds it into the same `Snapshot`, so
  one U undoes both. Reaction depth is 1. A plugin never receives a `ChangeSet` that contains only its own reaction.
  A reaction that touches handles outside what the plugin declared is refused. This is what CC052, CC054 and CC055
  need. It is stricter than AutoCAD reactors, by design.
- **Vetoes.** `CommandStarted` may return `Veto(reason)` only for handles the plugin owns or has locked
  (CC056 Object Lock), and only if the plugin was granted `doc.veto`. The command then fails with the reason.
  This is the same path the block editor refusal uses today.
- **No edits on undo.** Undo and redo deliver `DocReplaced { reason: Undo }`, and the observer must not edit. It
  should only rebuild in-memory caches.
- **Ordering.** Events are delivered in order, after the command, on the engine thread, with a per-event fuel cap.
  An observer that exhausts its budget is suspended for the session, and the status bar says which one.

### 5.5 Persistence

| Scope | Store | Notes |
|---|---|---|
| Per entity, small | Typed xdata under application `CCP.<plugin-id>` | Uses `check_xdata_groups` limits; it may not use any `RESERVED_XDATA_APPS` name |
| Per entity, large | `PluginEntity.data` or a DOC-CORE `SetData { node: Some(handle) }` | Opaque bytes with a version number; the plugin migrates its own data |
| Per drawing | DOC-CORE `SetData { node: None, key }` stored as a named-object-dictionary entry owned by CADCraft | Graph data for CC003, CC006, CC077 and CC086; geodata for CC039 and CC071 |
| Per user | Plugin settings through `CoreHost` | Never stored in the drawing |
| Assets | Bundle folders `patterns/`, `linetypes/`, `blocks/`, `plotstyles/`, `plotters/` | Registered read-only through `register_drawing_patterns`-style host calls. A pure-asset `.craftplugin` (CC099) has no code and needs no runtime |

### 5.6 Plotting

The single `PlotHook` becomes a registry. The current PDF, PNG and SVG writers become its first entries:

```rust
pub trait PlotRegistry {
    fn writers(&self) -> Vec<WriterInfo>;
    fn decorate(&self, job: &PlotJob) -> Vec<Entity>;
    fn style_override(&self, job: &PlotJob, e: &Entity) -> Option<PlotStyle>;
}
pub struct PlotJob { pub id: PlotJobId, pub space: Space, pub page: PageSetup, pub device: PlotterConfig, pub sheet: Option<SheetRef> }
pub enum PlotOutput { DisplayList { sheet_mm: Vec2, items: Vec<PlotItem> }, Bytes(Vec<u8>) }
```

How each piece works:
- **`decorate`.** Plot stamps and watermarks become paper-space entities, added only for this job and never saved.
- **`style_override`.** It is called once per object per job, never per frame. Its result is cached per
  `(job, handle)`.
- **Writer plugins.** A writer (the codec family: CC017 in reverse, CC094) receives a **host-built display list in
  millimetres** after plot styles and lineweights are applied, and returns bytes. The writer never sees the drawing,
  so it cannot change it.
- **Destinations.** Output goes only to a path the user chose, inside the write root.
- **Printer drivers.** These stay OS work and are not plugin-reachable.
- **Background plots.** Publish and batch jobs keep `managers.rs` `plot_window_resume`'s progress and cancel
  behaviour.

### 5.7 Macro boundaries

| Layer | Who | Boundary |
|---|---|---|
| Command-line scripts (CC029), action macros (CC027) | Host | Replay JSON `{id, params}` journals. Plugin commands must accept full params with no hidden state, which the kit enforces because `ParamSchema` is required |
| AutoLISP (CC050 to CC066) | Host interpreter (`crates/engine/src/lisp`) | LISP may call plugin commands through `(command …)`. A plugin may export pure functions as LISP builtins `(vendor:fn …)` with typed args. Plugins **cannot** evaluate LISP strings, because that would let them escape their capabilities |
| Reactors (CC052 to CC056) | §5.4 observers | Implemented through plugins, not added to LISP. LISP reactors stay out of scope (gaps E1) |
| VBA and ActiveX (CC028) | None | Deliberately not replicated. It is the counter-example: an unsandboxed object model with OS access |
| DCL dialogs | Shared kit forms | The D-SUITE §2.11 node-description widgets, shown in the shared plugin window |
| Batch (CC030, CC045, CC064, CC096, CC097) | New host `BatchJob` | One headless `Session` per file, inside the automation roots. Per-file timeout and fuel. Failures go to the log and the next file runs. A backup is kept as QSAVE's `.bak` does. Plugins submit batch jobs and never open files themselves |

### 5.8 UI

- Plugin panels (CC031, CC042, CC048, CC065, CC078) use the shared plugin window and panel slots. Colours come from
  `theme::Tokens`. Every control has a role and a label (AGENTS rule 21), and every action routes through
  `app.run(id, params)` so it is reachable headless (rule 14).
- Menus come from `PluginCommand.menu`. The ribbon and CUI wait for gaps E5.
- A suggestion UI (CC041, CC043) may only propose. Committing is a user command.

### 5.9 Safety and access

These are capabilities declared in the manifest and granted at install:

| Capability | Covers |
|---|---|
| `doc.read.selection` | The current selection only |
| `doc.read.all` | The whole drawing |
| `doc.write` | Edits through `DocEdit` |
| `doc.veto` | Vetoing commands on owned or locked handles |
| `files.read:<picker>` | Only files the user picks |
| `files.write:<picker>` | Only files the user picks |
| `batch` | Submitting batch jobs |
| `plot.writer` | Registering a plot output writer |
| `plot.decorate` | Adding plot-time decorations |
| `lisp.export` | Exporting functions to LISP |
| `native` | Running in the native helper |

Further rules:
- **Network.** There is no network capability. GIS, imagery and vault rows (CC046 to CC048, CC083, CC084) work only
  on local files. Their online halves are deferred, as the brief requires.
- **Hostile input.** Every plugin write is treated as hostile input. It goes through the kit schema check, then the
  xdata and finite checks, then the existing `catch_unwind` and restore.
- **Native helper.** Native plugins (CC090 to CC092, for out-of-core point clouds) run in the D-SUITE `helper`
  backend. They share only read-only display buffers and send edits back through the same `DocEdit` wire.
  A helper crash costs the plugin, never the drawing.

### 5.10 Threads, performance and failure

Threads:
- Commands, class calls and observers run on the engine thread. They block it, under fuel budgets: 50 ms for a
  command step, 4 ms for preview, 20 ms for an observer, and 200 ms per regen batch.
- Batch, plot writers and long analyses run as kit tasks on worker threads against an `Arc<Drawing>` snapshot. Their
  edits apply only if the revision is unchanged. If the drawing moved on, the task returns `Conflict` and does not
  merge silently.

Reads:
- `spatial` uses the host index. Plugins never scan model space, and pages are capped at 10k handles.

Failures:
- **Trap mid-edit.** Nothing is applied, because the `DocEdit` is atomic. The status says which plugin failed.
- **Regen failure.** The old graphics are kept, `stale = true`, and audit lists the entity.
- **Plugin removed with entities in open drawings.** The missing-plugin path in §5.3 applies.
- **Data version newer than the installed plugin.** The entity stays read-only and is never downgraded.
- **Web build.** It runs the same Wasm under `wasmi`. Native plugins report "not available on the web" and do not
  half-load.

## 6. Families mapped to architecture

| Family | Rows | Host surface |
|---|---|---|
| action | CC009, CC025, CC061, CC067, CC074, CC079, CC095 | Registry rows, `DocEdit`, purge plan as preview then apply |
| tool | CC021, CC043, CC050 | Interactive prompt machine, preview budget, snaps |
| vector | CC002, CC010, CC013, CC015, CC020, CC024, CC037, CC038, CC040, CC057, CC073, CC081, CC089, CC099 | `GeomQuery`, `PluginEntity`, asset tables |
| text | CC011, CC012, CC018, CC019, CC023, CC026, CC053, CC058, CC069, CC072, CC098 | Text read and write, host fonts, `format`, field-like regen |
| data | CC005, CC014, CC016, CC022, CC032, CC039, CC047, CC049, CC051, CC059, CC060, CC068, CC070, CC071, CC075, CC076, CC082, CC083, CC093 | Typed xdata, per-drawing data, table writer, picker files |
| graph | CC003, CC006, CC077, CC086, CC087, CC088 | Per-drawing graph data, atomic multi-entity edits, calc tasks |
| scene | CC001, CC004, CC008, CC036, CC080, CC085, CC090, CC091, CC092, CC100 | `PluginEntity`, missing-plugin path, native helper for point clouds |
| observer | CC044, CC052, CC054, CC055, CC056, CC062, CC063 | `CadEvent`, depth-1 reactions, veto |
| panel | CC031, CC042, CC048, CC065, CC078 | Shared plugin window, commands behind every control |
| raster | CC007, CC041, CC084 | Image entity pixel access as a task, offline only |
| codec | CC017, CC033, CC034, CC035, CC094 | `PlotRegistry` writers, import codecs returning `DocEdit` |
| automation | CC027, CC028, CC029, CC030, CC045, CC046, CC064, CC066, CC096, CC097 | Journal replay, `BatchJob`, startup load lists |

The table does not use the timeline, audio or brush families.

## 7. Creative uses this enables

- **Live checks.** A drafting-standards observer flags non-standard layers or text heights as they are drawn, using
  `Changed` events and a panel. This is a live version of the CAD Standards checker.
- **Associative dimensions.** "Smart dimension" custom entities can measure across plugin entities through `refs`,
  re-measuring when either end moves.
- **Plot sanity.** A plot `decorate` hook adds a revision block from sheet data, and a `style_override`
  greys out demolition layers for one job only.
- **Design-option tooling.** ParkCAD-style stored iterations become a generic per-drawing data plus a command, with
  no core change.

## 8. Proof scenarios

Each scenario is a kit conformance case or an app integration test, run headless through `cadcraft-cli` or MCP
unless marked as needing the window. They are written as relations, following AGENTS rule 28.

1. **Arc text round trip (CC019).**
   - Create the entity, move its arc, and check that the text baseline stays on the arc.
   - Undo once and check the text is back.
   - Save, reopen and check the entity is intact.
   - Uninstall the plugin and reopen: the entity draws the same extents, is read-only, and Properties names the
     plugin.
   - Reinstall: it becomes editable, and its data is byte-equal.
2. **Reactor loop guard (CC054 with a hostile twin).**
   - Install a second plugin that edits the same frame on every change.
   - Check that edits settle at depth 1, a single U restores the original, and the second plugin is reported.
3. **Veto (CC056).**
   - A locked object refuses MOVE through the UI, MCP `execute` and LISP `(command)`, all with the same message.
   - ERASE by another plugin without `doc.veto` is not blocked.
4. **Precision (CC072 and CC093).**
   - Traverse a boundary with coordinates near 1e7 m. Check that closure error equals the host `geom` area check
     within `eps`.
   - Check that formatting under LUNITS 4 at LUPREC 8 matches `format_distance` exactly.
   - Check that a plugin returning NaN in a vertex is refused and the drawing is unchanged.
5. **Plot writer isolation (CC094 or a toy writer).**
   - The writer gets a display list whose sheet size matches the page setup.
   - A writer that traps produces no file and leaves the drawing revision unchanged.
   - A stamp from `decorate` appears in the output and is absent from the saved drawing.
6. **Batch failure (CC096).**
   - Run ten files, one corrupt and one whose plugin loops.
   - Eight are purged with `.bak` files, the corrupt one is logged, and the looping one hits its fuel limit and is
     logged.
   - Nothing outside the write root is touched.
7. **Preview budget (CC080), window only.**
   - A slow preview keeps the last frame and shows "preview slow".
   - Esc cancels the command, and `cancelled` runs.
8. **Web parity.** Scenarios 1 to 4 pass on `cadcraft-web` under `wasmi`. A native plugin reports that it is
   unavailable, and that is the only difference.
9. **Asset-only bundle (CC099).**
   - Installing adds hatch patterns that HATCH lists.
   - Removing the bundle leaves existing hatches drawing from their stored definitions.

## 9. Order of work (suggested, not scheduled)

1. Registry enum and plugin `DocEdit` execution inside `execute_guarded`. Proof: a plugin command reachable from
   MCP and LISP.
2. `CadHost` `units`, `format`, `parse` and `geom` (read-only).
3. Asset-only bundles (patterns, linetypes, plot styles, plotters).
4. `CadEvent` observers with depth-1 reactions.
5. `EntityKind::Plugin`, with the missing-plugin path built first.
6. `PlotRegistry` (decorate, then writers).
7. `BatchJob`.
8. Native helper rows last, after D-SUITE's helper and benchmark units.

Steps 1 to 3 need no format decision. Step 5 needs a decision on the DXF mapping before it writes interchange files.
