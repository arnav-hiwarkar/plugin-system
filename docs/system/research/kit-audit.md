# Kit audit: what the owner already built

Audit of the 11 crates of `plugins-craft-extensions` at `archive/pre-redesign-20261212`, for the redesign.
Read-only work. Nothing was built or run. Every claim cites `path:line` at that ref.

Path shorthand (all at the archive ref of the kit unless marked):

| Short | Full path |
|---|---|
| `sdk/` | `crates/plugin-sdk/src/` |
| `host/` | `crates/plugin-host/src/` |
| `adapter/` | `crates/plugin-adapter/src/` |
| `ui/` | `crates/plugin-ui/src/` |
| `wgpu/` | `crates/plugin-wgpu/src/` |
| `helper/` | `crates/plugin-helper/src/` |
| `cli/` | `crates/cli/src/` |
| `store/`, `core/`, `market/`, `manager/` | `crates/ext-store/src/`, `ext-core`, `ext-market`, `ext-manager` |
| `ec:` | `plugins-effectcraft` at the same archive ref |
| `home:` | `plugins-home` working tree, branch `plugin-system` |

Marks: **[U]** = not verified by me in the code (taken from a doc, or only outlined).

---

## 1. Map

Non-test lines = lines of `src/**` before the inline `#[cfg(test)] mod tests`, without `tests.rs`, `testing*`,
`conformance.rs`, `fake.rs`. Support = `testing*`, `conformance.rs`, `fake.rs`. Counted with `git show | awk`.

| Crate (package) | Non-test | Support | Tests | Purpose | Depends on |
|---|---|---|---|---|---|
| plugin-sdk (`craft-plugin`) | 9,595 | 0 | 2,767 | What authors write against: `Plugin`, `Effect`, `Panel`, `Tool`, `Task`, manifest, wire types, C ABI, `doc`, `doc_core`, `ui`, math | serde, serde_json, semver |
| plugin-host (`craft-plugin-host`) | 8,632 | 2,728 | 14,993 | Load and run: Wasmtime, helper client, gate, banding, host kernels, tasks, lanes, lifecycle, panel `Retained` | sdk, ext-store, ext-core, ext-market, plugin-helper, wasmtime 51, rayon, sha2, rustix |
| plugin-adapter | 509 | 597 | 1,086 | Helpers an app adapter uses: `AccessTable`, `SavedRefs`, `Guarded`, `DataBag`, `Slots`, `UndoGroup`, 7-case conformance | sdk, host |
| plugin-ui | 1,929 | 790 | 1,064 | egui painter for the widget tree, forms, lists, overlay marks, pen; 42-case conformance | sdk, host, egui 0.37 fork |
| plugin-wgpu | 2,779 (1,176 are WGSL) | 0 | 330 | Runs a lowered `GpuProgram` on wgpu: plugin kernels behind a loop guard, draw passes, host kernels | host, wgpu/naga 30, pollster |
| plugin-helper | 785 | 29 | 533 | Native plugin process, its wire, OS sandbox, the compiled-wasm cache | sdk, libloading, landlock, seccompiler, wasmtime |
| cli (`craft-ext`) | 2,300 | 0 | 1,491 | Author tool: new, build, check, pack, render, bench, dev, pin, store | sdk, host (testing), ext-core, ext-market, ext-store, zip, toml_edit |
| ext-store | 2,317 | 0 | 1,042 | Installed set, digest folders, per-app consent, leases, quarantine, `.craftplugin` unpack, presets | ext-core, sdk, zip, sha2, semver |
| ext-core | 1,124 | 0 | 555 | Catalogue index types, Ed25519 signatures, ids, tiers, versions, theme palette | serde, ed25519-dalek |
| ext-market | 551 | 0 | 347 | Fetch and verify the signed index with system curl, snapshot cache, release choice | ext-core, ext-store, sdk |
| ext-manager | 2,055 | 145 | 941 | The Plugins window: model, job runner, store backend, egui view | sdk; optional egui, ext-store, ext-market |

Total non-test: about 32,600 lines. The runtime core (sdk + host + adapter + ui + wgpu + helper) is 24,229.
The distribution side (ext-* four crates) is 6,047. The CLI is 2,300.

Workspace facts: edition 2024, `unsafe_code = "forbid"` with a few `#![allow(unsafe_code)]` files
(`sdk/abi.rs`, `helper/abi.rs:1`, `helper/native.rs:1`, `helper/sandbox/linux.rs:1`, `helper/sandbox/macos.rs:1`).

Public surface per crate, shortest useful form:

- **sdk**: modules at `sdk/lib.rs:1-19`, re-exports `sdk/lib.rs:21-34`, `prelude` `sdk/lib.rs:36-48`, `log!`
  `sdk/lib.rs:50-64`, `export!` `sdk/lib.rs:66-109`.
- **host**: `Plugin`, `Limits`, `PluginError`, `Memo`, `validate`; the host traits; `Lifecycle`, `AppAdapter`,
  `Options`; `Tickets`; `Retained`; `AppQueue`, `Lanes`, `Bound`; `kernels::{steps, lower, GpuProgram}`;
  `Counters`; `LogLine` (`host/lib.rs:1-69`). It re-exports the store as `registry` (`host/lib.rs:21`).
- **adapter**: `adapter/lib.rs:10-15`.
- **ui**: `draw`, `draw_panel_menu`, `paint_icon`, `draw_form`, `param_button`, `draw_marks`, `filled_polygon`,
  `Images`, `PenSource`, `Theme`, `Host` (`ui/lib.rs:18-143`).
- **wgpu**: `PluginGpu`, `Recorder`, `Inputs`, `EffectKey`, `Ran`, `Counted`, `LoopFlag`, `LoopCheck`, `PRELUDE`,
  `COMMON_WGSL`, `FORMAT` (`wgpu/lib.rs:13-104`).
- **helper**: `main`, `launch::{spawn, Launched}`, `wire`, `wasm_cache` (`helper/lib.rs:3-26`).

---

## 2. Author experience

### 2.1 Entry point

One macro. It exports five C symbols and keeps the plugin in a `static OnceLock` (`sdk/lib.rs:66-109`):

```rust
craft_plugin::export!(plugin);   // fn plugin() -> Plugin
```

`Plugin` is a builder (`sdk/plugin.rs:103-199`):

```rust
pub fn effect(mut self, effect: impl Effect) -> Self
pub fn panel(mut self, id: &str, title: &str, panel: impl Panel) -> Self
pub fn panel_each<P: Panel>(mut self, id: &str, title: &str, make: impl Fn() -> P + Send + Sync + 'static) -> Self
pub fn command(self, id: &str, title: &str, run: impl Fn() -> Result<()> + Send + Sync + 'static) -> Self
pub fn command_on<R: Serialize>(mut self, id: &str, title: &str, run: impl Fn(&Invoke) -> Result<R> + Send + Sync + 'static) -> Self
pub fn on(mut self, topics: &[Topic], run: impl Fn(&Invoke) -> Result<()> + Send + Sync + 'static) -> Self
pub fn every(mut self, name: &str, ms: u32, run: impl Fn(&Invoke) -> Result<()> + Send + Sync + 'static) -> Self
pub fn task(mut self, id: &str, title: &str, run: impl Fn(&Task) -> Result<serde_json::Value> + Send + Sync + 'static) -> Self
pub fn tool(mut self, id: &str, name: &str, tool: impl Tool) -> Self
pub fn hook(self, kind: HookKind, run: impl Fn(&str) -> Result<HookReply> + Send + Sync + 'static) -> Self
pub fn hook_files(mut self, kind: HookKind, run: impl Fn(&str, &[String]) -> Result<HookReply> + Send + Sync + 'static) -> Self
```

Modifiers apply to "the last thing added": `icon`, `place`, `size`, `keys`, `help`, `menu`, `context`, `toolbar`,
`options`, `shortcut` (`sdk/plugin.rs:171`, `222-270`). A modifier in the wrong place is recorded as `misuse` and
reported when the host asks for `Describe`, so it fails at load, not at compile time (`sdk/plugin.rs:91-100`,
`217-220`, `301-304`).

Error type is a string: `Error(pub String)`, `Result<T>` (`sdk/plugin.rs:16-19`).

### 2.2 Effect

```rust
pub trait Effect: Send + Sync + 'static {            // sdk/effect.rs:16-51
    fn spec(&self) -> EffectSpec;
    fn layout(&self, _cx: &Cx) -> Layout { Layout::whole_frame() }
    fn render(&self, _cx: &Cx, frame: &mut Frame) -> Result<()>;
    fn input(&self, _cx: &Cx, out: Rect) -> Rect { out }
    fn controls(&self, _instance: u64, _param: &str, _value: &mut String, _ui: &mut Ui) {}
    fn pass(&self, _cx: &Cx, pass: &Pass, _out: &mut Frame) -> Result<()>;
    fn overlay(&self, _cx: &Cx, _overlay: &mut Overlay) {}
    fn drag(&self, _cx: &Cx, _key: &str, _to: [f64; 2], _value: &mut String) {}
    fn migrate(&self, _from: u32, _values: &mut BTreeMap<String, Value>) {}
    fn button(&self, press: &Press) -> Result<()>;
}
```

- `EffectSpec` fields: id, name, category, params, time_dependent, reads, `shader: Option<String>`, designer,
  presets, version, identity (`sdk/wire.rs:386-407`). Builders `.shader(wgsl)` `sdk/wire.rs:598`,
  `.designer(panel)` `:603`, `.identity_when` `:613`.
- `Cx(RasterCx, Band)` derefs to `RasterCx` (`sdk/effect.rs:95-103`). String-keyed readers `f`, `px`, `bool`,
  `index`, `list`, `point`, `point3`, `color`, `gradient`, `text`, `curve`, `curves` (`sdk/effect.rs:119-209`).
  Host reads: `layer` `:211`, `file` `:216`, `layer_at` `:220`, `source_at` `:224`, `masks` `:228`,
  `mask_coverage` `:232`, `aux` `:238`, `recall`/`remember` `:246-252`, `at` `:254`, `cancelled` `:266`,
  `param_history` `:270`, `scene`/`scene_at` `:274-280`, `layer_data` `:282`, `placement` `:286-292`.
- `RasterCx`: params, scale, layer_size, offset, size, instance, float, space, `time: Option<TimeCx>`, seed,
  pixel_aspect, adjustment (`sdk/wire.rs:979-999`).
- `Frame<'a> { width, height, origin, pixels, input: Rows, drawn }` with `rows_mut`, `rows_in_place`, `rows`,
  `map`, `at`, `drawn(rect)` (`sdk/effect.rs:313-383`). `Image` with `pixels`, `at`, bilinear `sample`
  (`sdk/effect.rs:385-409`). `Rows` (`sdk/effect.rs:69-87`). `Aux` (`sdk/effect.rs:411-442`).
- `Pass<'a> { kernel, f, u, src: Rows, aux: Option<Rows>, out_size }` (`sdk/effect.rs:59-66`).
- `Layout { padding, reach, gpu: Option<Plan>, cpu, maps_input, ignores_input }` (`sdk/wire.rs:1113-1126`), made
  with `whole_frame`, `pointwise`, `neighbourhood`, `padded`, `maps_input`, `ignores_input`, `gpu`, `passes`
  (`sdk/wire.rs:1141-1184`).
- Pixel type is fixed: `Pixel = [f32; 4]`, 16 bytes, premultiplied RGBA (`sdk/wire.rs:15-18`).

### 2.3 Params

- `ParamKind`: Slider, Percent, Angle, Checkbox, Point, Point3, Color, Text, Custom, Layer, Mask, Gradient, Curve,
  Button, Choice, Int, File (`sdk/wire.rs:702-771`). Conditional rows `When`/`Is` (`sdk/wire.rs:652-692`).
- `Value` is untagged: Bool, Number, List, Text, File, Gradient (`sdk/wire.rs:948-955`).
- `params!` generates a struct, `IDS`, `params()` and `read(cx)`; groups and `as "id"` are supported
  (`sdk/typed.rs:437-481`). `MAX_PARAMS = 512` (`sdk/typed.rs:235`). Type mismatches give a custom compile error
  through `#[diagnostic::on_unimplemented]` (`sdk/typed.rs:319-423`).
- `options!` does the same for tool and plugin options (`sdk/options.rs:35-58`).

### 2.4 Manifest

`plugin.json` (`sdk/manifest.rs:8`), API 3 (`sdk/manifest.rs:11`). `validate` refuses both newer and older API
(`sdk/manifest.rs:200-253`).

```rust
pub struct Manifest {                     // sdk/manifest.rs:14-46
    id, name, version, author, description,
    entry: Entry, contributes: Contributes,
    permissions: BTreeSet<Permission>, api: u32,
    apps: BTreeMap<String, String>,       // app id -> semver range
    reasons, license, source, help, changes, strings, settings,
}
pub struct Entry { wasm: Option<String>, native: BTreeMap<String, String> }   // :76-83, key "{OS}-{ARCH}" :305
pub struct Contributes { presets, luts }                                       // :52-59, data-only content
pub enum RunMode { Sandboxed, Unsandboxed }                                    // :85-89
pub enum Permission { DocumentRead, DocumentWrite, FilesRead, FilesWrite, Clipboard }   // :91-103
```

- Five permissions only. No network permission exists; a test feeds `"network"` as an unknown one
  (`sdk/manifest.rs:415`).
- `supports(app_id, app_version)` checks the `apps` range (`sdk/manifest.rs:262-271`). `mode(unsandboxed_chosen)`
  picks the run mode (`sdk/manifest.rs:289-295`).
- Code contributions are **not** in the manifest. The host learns effects, panels, commands, tasks and tools by
  calling `Describe` in the loaded module (`sdk/plugin.rs:272-287`, `sdk/wire.rs:184-211`). The reply is cached
  per digest so a later start need not load the module (`host/plugin.rs:283-318`, `helper/wasm_cache.rs:59-72`).

### 2.5 Kernels and plans

- `Plan { images, buffers: Vec<PlanData>, textures, layers, sources, passes }` (`sdk/wire.rs:1224-1236`).
- `PlanPass { kernel, src, aux, out, f, u, draw: Option<Draw>, reach, aux_reach, host: Option<HostKernel> }`
  (`sdk/wire.rs:1253-1271`). `PlanPass::new(kernel, src, out)` names the plugin's own kernel; the rest are host
  kernel constructors (`sdk/wire.rs:1488-1666`).
- `PlanImage { Source, Output, Scratch, Texture, Layer, SourceAt }` (`sdk/wire.rs:1670`).
- Limits: 128 passes, 32 scratch images, 96 floats and 16 uints per pass, 64 buffers, 16 textures
  (`sdk/wire.rs:1211-1221`).

### 2.6 Document editing

Two APIs live side by side.

- `doc_core` is generic. `Schema { app, version, kinds, time, families, reserved_data }` (`sdk/doc_core.rs:20-33`),
  `KindSpec` `:73`, `PropSpec` `:124`, `PropType` `:165-182`, `NodeRef(u64)` `:16`, `DocValue` `:247-261`.
  Reads: Root, Active, Own, Children, Parent, Get, Keys, Find, Selection, Data, Catalogue (`:282-320`).
  Ops: Create, Delete, Move, Duplicate, Set, SetKeys, RemoveKeys, Select, SetData, Command (`:383-394`).
  `read(Vec<DocRead>)` `:397`. `edit(DocEdit) -> Vec<DocMade>` is one undo step, all or none (`:402`, `:417-432`).
- `doc` is the typed, motion-shaped layer: `CompId`, `LayerId` (`sdk/doc.rs:13-18`), `LayerKind` `:108-117`,
  `Key`, `Ease` `:121-153`, reads Project, Comp, Layers, Props, Keys, Selection, Markers, Effect (`:236-245`),
  ops NewLayer, ApplyEffect, SetValue, SetKeys, RemoveKeys, SetExpression, SetMarker, SetMask, Rename, Remove,
  Parent, Command (`:338-351`), builder `Edit` `:457-526`, `edit(label, build)` `:557-562`.
- `doc` is lowered onto `doc_core` through the `motion` family (`sdk/doc/remote.rs:82-110`,
  `sdk/doc_core/motion.rs:23-36`, `52-140`).

### 2.7 UI

```rust
pub trait Panel: Send + 'static { fn ui(&mut self, ui: &mut Ui); }      // sdk/ui.rs:10-12
```

The author writes immediate-mode code. `Ui` builds a `Vec<Widget>` and reads the events of the last frame.
Methods (`sdk/ui.rs:44-547`): `label` `:106`, `heading` `:110`, `weak` `:114`, `error` `:122`, `button`,
`checkbox`, `slider`, `number`, `text_edit`, `popup`, `color`, `row`/`column`/`group`, `keyed` `:246`, `canvas`
`:273`, `image` `:290`, `scroll`, `collapsing`, `tabs`, `progress`, `tooltip`, `grid`, `drop_target`,
`drag_source`, `list`/`list_with`/`table` `:371-394`, `icon_button`, `toggle`, `radio`, `text_area`, `menu`,
`context_menu`, `panel_menu`, `split`, `curve`, `gradient`, `gap`, `name`, `focus`, `frame` `:60`, `on(Topic)`
`:66`, `every`/`after` `:73-79`, `key(chord)` `:52`.

- Widget ids are an FNV hash of scope + key + occurrence (`sdk/ui.rs:24-29`, `87-92`).
- `Canvas { size, pointer, pointers, keys, context, opened, shapes }` draws line, bezier, rect, circle, text,
  polygon, image (`sdk/ui.rs:659-697`). `Shape` has those seven kinds plus `Unknown` (`sdk/wire.rs:2771-2812`).
  Colours are theme tokens or RGBA: `Paint` (`sdk/wire.rs:2816-2830`).
- `Menu` builder (`sdk/ui.rs:611-657`). `Form { title, fields: Vec<Param> }`, at most 64 fields, shown by
  `host::form` (`sdk/wire.rs:1823-1889`, `sdk/host.rs:21-171`).
- Panel placement: `PanelPlace { Bottom, Float, Status, Bar, Side }` (`sdk/wire.rs:1699`). There is **no** way
  to replace an app panel; no such field or call exists in `sdk/wire.rs`, `sdk/plugin.rs` or `sdk/ui.rs`.

### 2.8 Viewer

```rust
pub trait Tool: Send + 'static {                                        // sdk/viewer.rs:261-271
    fn icon(&self) -> Vec<Shape>;
    fn cursor(&self) -> Cursor;
    fn event(&mut self, event: &ToolEvent, overlay: &mut Overlay) -> Result<()>;
}
```

- `Overlay` draws `line`, `circle`, `rectangle`, `text` and handles `point`, `angle`, `radius`, `rect`, `custom`
  with caps of 4,096 marks, 4,096 points, 256 handles (`sdk/viewer.rs:51-177`, `62-65`).
- `Bind { Point, Angle, Radius, Rect, Custom }` ties a handle to a param (`sdk/viewer.rs:24-30`).
- `ToolEvent { kind, comp, layer, layer_id, modifiers, pressure, scroll, key, zoom, time, pen }`
  (`sdk/viewer.rs:227-248`). `Space { Layer, Comp }` (`sdk/viewer.rs:9`).

### 2.9 Three real examples

**A. Smallest effect** — `ec:plugins/cookbook/src/tint.rs:1-30`:

```rust
params! {
    struct Settings {
        amount: f64 = percent("Amount", 100.0),
        tint: [f32; 4] = color("Tint", [1.0, 0.55, 0.25, 1.0]),
    }
}
pub struct Tint;
impl Effect for Tint {
    fn spec(&self) -> EffectSpec {
        EffectSpec::new("tint", "Tint", "Cookbook").params(Settings::params())
            .preset("Cold", [("tint", Value::List(vec![0.4, 0.7, 1.0, 1.0])), ("amount", Value::Number(80.0))])
    }
    fn layout(&self, _cx: &Cx) -> Layout { Layout::pointwise() }
    fn render(&self, cx: &Cx, frame: &mut Frame) -> Result<()> {
        let settings = Settings::read(cx);
        let mix = (settings.amount / 100.0) as f32;
        let gain = cx.space.of_srgb(settings.tint).map(|tint| 1.0 + (tint - 1.0) * mix);
        frame.map(|[r, g, b, a]| [r * gain[0], g * gain[1], b * gain[2], a]);
        Ok(())
    }
}
```

Elegant: 30 lines, typed params, one closure per pixel, `Layout::pointwise()` gives bands for free.
Clumsy: the preset names params by string and by raw `Value::List`, bypassing the typed struct it sits beside.
The manifest is a second file that repeats id, name and version (`ec:plugins/cookbook/plugin.json:1-11`).

**B. A panel** — `ec:plugins/presets/src/panel.rs:29-61`:

```rust
impl Panel for PresetsPanel {
    fn ui(&mut self, ui: &mut Ui) {
        let library = self.library.get_or_insert_with(open);
        ui.heading("Preset Pack");
        let mut chosen = None;
        ui.grid(COLUMNS, |ui| {
            for (at, preset) in library.presets.iter().enumerate() {
                ui.keyed(&thumbnail_key(at), |ui| {
                    ui.column(|ui| {
                        let picture = ui.image(&thumbnail_key(at), [WIDTH as f32, HEIGHT as f32]);
                        if ui.button(&preset.name) || picture { chosen = Some(at); }
                    });
                });
            }
        });
        if let Some(preset) = chosen.and_then(|at| library.presets.get(at)) { self.said = Some(apply(preset)); }
        ...
    }
}
```

Elegant: reads like egui; state is a plain struct; `if ui.button(..)` works across the sandbox.
Clumsy: images are uploaded out of band by string key with `host::upload_image` and then named again in
`ui.image` (`ec:plugins/presets/src/panel.rs:22`, `:39`). Ids come from label text unless the author remembers
`ui.keyed` (`sdk/ui.rs:24-29`). First-open work happens inside the draw call (`:31`).

**C. A document command and a task** — `ec:plugins/cookbook/src/nulls.rs:5-21`,
`ec:plugins/cookbook/src/measure.rs:12-24`:

```rust
pub fn add_rig() -> Result<()> {
    let comp = open_comp()?;                         // doc_core::read(vec![DocRead::Active])
    let mut edit = DocEdit::new("Add Rig");
    for name in ["Rig Root", "Rig Aim"] {
        edit.step(motion::new_layer(comp.into(), &LayerKind::Null, name));
    }
    doc_core::edit(edit)?;
    Ok(())
}

pub fn measure(task: &Task) -> Result<serde_json::Value> {
    let frames = task.args()["frames"].as_u64().unwrap_or(10).max(1);
    ...
    for n in 0..frames {
        task.progress(n as f64 / frames as f64, &format!("Frame {} of {frames}", n + 1))?;
        let image = host::frame(FrameRequest { scope: Some(comp), time: n as f64 / fps, scale: 0.25, ..Default::default() })?;
        ...
    }
    Ok(json!({ "brightness": total / frames as f64 }))
}
```

Elegant: one `DocEdit` is one undo step, all or none (`sdk/doc_core.rs:402`). A task is a plain blocking
function; `progress` doubles as the cancel point.
Clumsy: the example imports three document modules at once (`doc::LayerKind`, `doc_core`, `motion`;
`ec:plugins/cookbook/src/nulls.rs:1-2`). Reads return a positional `Vec<DocInfo>` that is matched by hand
(`:6-9`). Task args and results are untyped JSON. The panel polls the task with a 100 ms timer
(`ec:plugins/cookbook/src/measure.rs:35-47`); there is no completion event.

A fourth note, on GPU: a plugin kernel is written twice, once in WGSL and once in Rust
(`ec:plugins/cookbook/src/kernel.rs:3-11` and `:32-41`). Without the Rust copy the CPU path fails with an error
(`sdk/effect.rs:34-40`).

---

## 3. ABI and wire

### 3.1 Exported symbols (C ABI 1)

`ABI: u32 = 1` (`sdk/wire.rs:15`). Exports from `export!` (`sdk/lib.rs:71-107`):

| Symbol | Signature |
|---|---|
| `craft_plugin_abi` | `extern "C" fn() -> u32` |
| `craft_plugin_alloc` | `extern "C" fn(len: usize) -> *mut u8` |
| `craft_plugin_free` | `unsafe extern "C" fn(ptr: *mut u8, len: usize)` |
| `craft_plugin_call` | `unsafe extern "C" fn(ctx: usize, request: *const u8, request_len: usize, pixels: *mut u8, pixels_len: usize, out: *mut [usize; 2])` |
| `craft_plugin_init` (native only) | `extern "C" fn(host: HostFn)` |

Import: wasm module `craft`, function `host_call` (`sdk/abi.rs:14-18`). Native gets the same function as a
pointer: `HostFn = unsafe extern "C" fn(ctx, request, request_len, bulk, bulk_len, out: *mut [usize; 4])`
(`sdk/abi.rs:10`). The host links only `craft.host_call`; no WASI (`host/runtime/wasm.rs:160-171`). It checks
the exports `memory`, `craft_plugin_abi`, `craft_plugin_call`, `craft_plugin_alloc`, `craft_plugin_free` and that
the ABI numbers are equal (`host/runtime/wasm.rs:173-190`).

### 3.2 Messages

Every call is one JSON request plus one optional byte blob. JSON is serde with tagged enums.

- `Call { Core, Raster }` (`sdk/wire.rs:23-26`).
- `CoreCall`: Describe, Panel, Command, Event, Timer, Task, Controls, Tool, Migrate, Hook (`sdk/wire.rs:31-75`).
- `RasterCall`: Layout, Render, Input, Pass, Overlay, Drag, Button (`sdk/wire.rs:80-88`).
- Reply: `Outcome<T>` = `{"ok": ..}` or `{"err": ..}` (`sdk/wire.rs:160-163`).
- A panic in the plugin is caught, logged as `LogLevel::Panic` and returned as `Outcome::Err`
  (`sdk/abi.rs:211-228`, `255-258`).
- `Invoke { from: Trigger, scope, selected, keys, time, args }` is what a command or listener receives
  (`sdk/wire.rs:96-103`).

### 3.3 Host calls

`HostCall { Core, Doc, Raster, TimeReads, Scene }` (`sdk/wire.rs:1907-1913`).

- `CoreHostCall`, 27 variants: Log, Notify, Command, ReadFile, WriteFile, ListFiles, CacheGet/Put/Remove/Has,
  Start, Task, Cancel, Progress, PickFile, UploadImage, RemoveImage, ClipboardRead/Write, DataGet/Set, Form,
  ShowPanel, ClosePanel, CommandState, Locale, Cancelled (`sdk/wire.rs:1917-1945`).
- `DocHostCall { Read, Edit }` (`sdk/wire.rs:1949`). `RasterHostCall` `:1956-1962`. `TimeReadsHostCall`
  `:1966-1972`. `SceneHostCall` `:1976-1980`.
- File roots: `Root { Bundle, Data, User }` (`sdk/wire.rs:2076`).

A host call is a **synchronous, re-entrant import**. The guest calls `craft.host_call` in the middle of
`craft_plugin_call`. The host copies request and bulk out of guest memory, serves the call through a scoped
thread-local host, allocates the reply in the guest with `craft_plugin_alloc` and copies it in
(`host/runtime/wasm.rs:319-366`). Time spent in the host call is added back to the epoch deadline
(`host/runtime/wasm.rs:339-346`).

Answers that need the user or the app thread are parked:

- The app returns `Answer::Later(Ticket)` (`host/host.rs:65-82`).
- On a lane thread the kit blocks on `Tickets::wait`, a condvar that rechecks every 10 ms
  (`host/tickets.rs:9`, `51-66`; `host/runtime/serve.rs:485-500`).
- On a blocking dispatch a `Later` is an error (`host/runtime/serve.rs:485-500`).
- A task thread cannot touch the app. Calls that need it are forwarded to the app thread and served by
  `Engine::pump(host)` (`host/runtime/serve.rs:174-191`, `219-224`; `host/runtime/tasks.rs:82`, `101-202`;
  `host/runtime/mod.rs:397-426`).

### 3.4 How pixels move

Wasm, one band call (`host/runtime/wasm.rs:260-298`):

1. Copy the input pixels into guest memory (`:266-272`).
2. Zero-fill the target region in guest memory (`:273-275`).
3. Write the JSON request (`:277-281`) and call.
4. Copy the JSON reply out (`:289`).
5. Copy the output pixels back to the host (`:291-296`).

So: **two pixel copies and one zero fill per band call**, plus one JSON encode and decode. The guest pixel
buffer is kept between calls (`host/runtime/wasm.rs:300-314`). In the SDK, a pointwise in-place band has no
separate input; a non-pointwise band is "spread" (native only, an address table of three slices) or split from
one packed buffer (`sdk/plugin.rs:310-332`, `sdk/abi.rs:138-161`).

Extra host-side copies:

- The pointwise in-place path keeps a rollback copy of the frame (`host/plugin.rs:569-607`).
- The general path renders into a pooled output buffer (`host/plugin.rs:636-673`, pool `:31-126`).
- The failure memo hashes the context, layout, area and **all pixel bytes** before every render
  (`host/plugin.rs:495-501`).

Native helper, one call: write pixels to the socket (`host/runtime/helper.rs:303-308`), read them into a new
`Vec` in the helper (`helper/native.rs:52-53`), write the result back (`helper/native.rs:69`), read it in the
host (`host/runtime/helper.rs:312-315`). **Four copies through a Unix socket**, and calls are serial.

### 3.5 Bands and passes

- Bands: `MIN_BAND_ROWS = 64` (`host/plugin.rs:27`). Pointwise full-width renders run bands in place with rayon
  `par_chunks_mut` (`host/plugin.rs:569-607`). Each band is its own guest call on a pooled instance
  (`host/runtime/mod.rs:308-322`).
- `maps_input` effects get an `Input` call first to learn the source rectangle (`host/plugin.rs:636-643`).
- CPU plan runner: `run_passes` checks the plan, fetches other-time sources, fuses pointwise host passes, runs
  host kernels natively and calls the guest for plugin kernels (`host/plugin.rs:732-846`). A plugin pass is
  banded only when it declares `reach` (`host/plugin.rs:863`).
- A plan with draw passes, buffers, textures or layers runs only on the GPU (`sdk/wire.rs:1358-1362`).

### 3.6 Tasks, timers, events

- Task: own thread `craft-plugin-task-{id}`, own fresh wasm instance, `Headless` host
  (`host/runtime/mod.rs:334-379`). At most 4 running, 500 ms grace on cancel, 16 finished kept
  (`host/runtime/tasks.rs:11-13`). The 60 s work limit applies through `slot.overdue()`
  (`host/runtime/wasm.rs:235-244`) **[U: exact rule for long tasks]**.
- Timers: plugin-level `every(name, ms)` and panel-level `ui.every`/`ui.after`. `MIN_TIMER_MS = 16`
  (`sdk/wire.rs:2256`). A timer fires at most once per poll and not while its call runs (`host/idle.rs:32-73`).
- Events: `Topic { Selection, Time, Comp, Project, Edit, Unknown }` and `AppEvent` (`sdk/wire.rs:2224-2242`).
  The app pushes them; `Retained::notify` coalesces them per panel (`host/panel.rs:278-291`).
- Hooks: BeforeSave, BeforeExport, AfterOpen, BeforeClose, AfterRender (`sdk/wire.rs:131-137`); reply
  `Continue` or `Veto { reason }` (`sdk/wire.rs:142-145`). Each hook runs on a fresh instance
  (`host/runtime/mod.rs:296`).

---

## 4. Host runtime

### 4.1 Lifecycle and consent

- `Lifecycle<A: AppAdapter>` owns the loaded set (`host/lifecycle.rs:289`). States: Running, NeedsApproval,
  Disabled, Quarantined, Unavailable, Failed (`host/lifecycle.rs:97`).
- `AppAdapter` (`host/lifecycle.rs:166-190`):

```rust
pub trait AppAdapter: Send + Sync + 'static {
    fn app(&self) -> AppId;
    fn raster(&self) -> Option<&dyn RasterRegistry>;
    fn time_reads(&self) -> Option<&dyn Offer>;
    fn scene(&self) -> Option<&dyn Offer>;
    fn doc(&self) -> Option<&dyn Offer>;
    fn runs_native(&self) -> bool;
    fn check_data(&self, _bundle: &Bundle) -> Result<(), String>;
    fn register_data(&self, bundle: &Bundle) -> Result<(), String>;
    fn unregister_data(&self, _plugin: &str);
}
```

- A file install lands as `NeedsApproval`; a data-only bundle is approved at once (`host/lifecycle.rs:763-793`,
  `:777`). `approve(id, digest, installation)` `:795`. `set_sandboxed` `:809`. `disable`/`uninstall` `:824-830`.
- Consent is stored per app, per plugin, by digest: `Consent { enabled, granted, unsandboxed, approved }`
  (`store/registry.rs:329-338`), `Approved { version, digest }` (`:353-356`).
- The load check re-reads the consent under the store lock, checks enabled, quarantine, revocation, digest
  folder and file digest, and takes a lease (`store/registry.rs:1138-1188`).
- Grants are all or nothing. A consent covers a manifest only when every permission is granted
  (`store/registry.rs:343-345`); the grant handed to the runtime is the whole manifest set
  (`store/registry.rs:1187`). A user cannot grant some permissions and refuse others.
- A wider manifest after an update is refused as `Refusal::Wider` (`store/registry.rs:1160-1162`, `1173-1175`).
- **Dev path hole**: `load_for_session(dir)` grants `manifest.permissions.clone()` with no consent, forced
  sandboxed (`host/lifecycle.rs:388`, `844-862`). Native is refused there (`:848`).
- A crash while unsandboxed plugins run turns them off at next start through a run marker
  (`host/lifecycle.rs:414`, `649-685`; `store/registry.rs` `recover`, `mark_running`, `end_run`).
- The store is polled once a second for changes (`host/lifecycle.rs:22`, `488-524`).
- App commands for management: `plugin.list/install/load/approve/setSandbox/disable/uninstall/restart/report/
  reload/log` (`host/lifecycle.rs:894-923`).

### 4.2 Instances and pooling

`Kind { Wasm { module, main, tool, pool }, Helper, Static }` (`host/runtime/mod.rs:79-90`).

| Call | Instance | Source |
|---|---|---|
| Describe, Panel, Controls, Command, Event, Timer, Button, Migrate | `Main`: one kept guest behind a `Mutex` | `host/plugin.rs:1110-1134`, `host/runtime/mod.rs:297-307` |
| Tool | `Tool`: one kept guest of its own | same |
| Hook | fresh guest per call | `host/runtime/mod.rs:296` |
| Layout, Input, Render, Pass, Overlay, Drag, Task | `Pooled`: pop or instantiate; returned while the pool is below the rayon thread count and memory allows | `host/runtime/mod.rs:308-322` |

So panel state and render state live in different instances. A plugin `static` set by a panel is not seen by a
render band. `ADAPTING.md:74-79` describes a compatibility mode for old plugins that share one instance.

Modules load lazily (`host/runtime/mod.rs:38-77`) from a compiled cache `.compiled` (`:32`), signed with a
per-install HMAC key (`helper/wasm_cache.rs:33-57`, `119-185`).

### 4.3 Gate and permission checks

`gate::access(call, host, plugin, origin)` decides each host call (`host/runtime/gate.rs:7-94`):

- Frame and Audio: refused during a render; else need `document.read` (`:13-21`).
- DataSet: refused in a render (`:22`). DataGet/DataSet need `document.read`/`document.write` (`:34-35`).
- PickFile and Form: only from an interactive origin (`:36-42`). A picked path is then free (`:52-58`).
- Clipboard needs `clipboard` (`:80-82`).
- Command: the app decides through `CoreHost::access(id, params)` (`:83`).
- Doc: reads of the catalogue are free; an edit needs `document.write` plus the access of each nested command
  (`host/runtime/doc.rs:7-28`).
- Files: User root needs `files.read`/`files.write`; Bundle root is read-only; Data root is free (`:85-89`).
- `document.write` implies `document.read` (`:144`).
- A render that reads something its `EffectSpec.reads` did not declare is refused (`:96-128`).
- Doc reads and edits are checked against the app's `Schema` before the app sees them
  (`host/doc_check.rs:194-246`, `host/runtime/doc.rs:31-71`).
- File paths: protected app paths are refused; paths are opened component by component with NOFOLLOW
  (`host/runtime/serve.rs:511-574`).

### 4.4 Failure memo, caches, journal

- Failure memo: keyed `(effect, instance)`; a render that failed with the same inputs is not run again. Not
  remembered for Cancelled or TimeLimit (`host/plugin.rs:485-522`, `:515`).
- Per-plugin byte cache: 1 GiB budget, LRU, keys up to 1,024 bytes (`host/cache.rs:5-115`). A generation counter
  marks writes outside a render (`:53`).
- Uploaded images: 256 MiB budget, side at most 8,192 px (`host/images.rs:5-6`).
- Journal: last 512 log lines, 64 KiB total, 4 KiB per line (`host/journal.rs:8-10`).
- Counters for tests and benches: pixels and bytes to and from the plugin, plan steps, fused passes,
  instantiations, module compiles, helper spawns (`host/measure.rs:47-76`).

### 4.5 Limits

| Limit | Value | Source |
|---|---|---|
| Interactive call | 2 s | `host/plugin.rs:222-231` |
| Work call (render, task) | 60 s | same |
| Epoch tick | 50 ms, one clock thread | `host/runtime/wasm.rs:23`, `129-151` |
| Guest memory | 3 GiB each, 4 GiB shared total; idle guests kept only while total ≤ half | `host/runtime/wasm.rs:24-25`, `35-115` |
| Reply size | 64 MiB | `host/runtime/wasm.rs:26` |
| Tables | 4 tables, 65,536 elements | `host/runtime/wasm.rs:27-28` |
| Fuel | none; epochs only | `host/runtime/wasm.rs:129-151` |
| Plugin data | 16 MiB per value, 256 MiB per plugin, 1,024 keys | `sdk/wire.rs:1891-1894` |
| Aux read | 256 MiB | `sdk/wire.rs:492` |
| Helper crashes | 4, then quarantine | `host/runtime/helper.rs:23-24`, `258-264` |

### 4.6 Lanes and the app queue

- `Lane { Ui, Viewer, Command }`: one worker thread per plugin per lane, named `craft-plugin-{id}-{lane}`,
  started on first use (`host/forward.rs:208-222`, `288-381`).
- `AppQueue<S>`: workers `ask` the app thread; the app thread `serve`s within a frame budget. Polls at 500 µs
  and 10 ms (`host/forward.rs:15-16`, `48-154`).
- `run_blocking` spawns a thread per call and pumps the queue (`host/forward.rs:120-154`).
- `Bound<L> { loaded, project, surface: Weak<()> }` drops a reply when the plugin load, the project or the
  panel surface went away (`host/forward.rs:157-204`).
- `Retained` holds the last widget tree, pending events, gestures, topics, timers. It asks the plugin again only
  on input, a topic or a timer. Backlog 64 events, 64 views (`host/panel.rs:8-9`, `20-45`, `230-264`).
  `unanswered(id)` stops an old reply from overwriting newer user input (`host/panel.rs:200`).

---

## 5. Compute

### 5.1 Host kernels (21)

`HostKernel` (`sdk/kernels.rs:25-101`). Names `sdk/kernels.rs:200-224`.

| Class | Kernels | CPU | GPU entry |
|---|---|---|---|
| Pointwise (11) | Blend, Curves, Matrix, ToLinear, ToSrgb, Transfer, BrightnessCurve, Dither, Noise, HslRange, LightAlpha | `host/kernels/pointwise.rs:14-43` | generated `craft_pointwise` (`host/kernels/gpu.rs:327-367`) |
| Neighbourhood (10) | Blur, Convolve (separable, full), Resample, Warp, Dilate, Erode, DirectionalBlur, Bilateral, Splat, Flow | `host/kernels/mod.rs:113-197` | `craft_convolve_x/y`, `craft_convolve_full`, `craft_resample`, `craft_warp`, `craft_morphology`, `craft_directional_blur`, `craft_bilateral`, `craft_splat`, `craft_flow_*` (`wgpu/shaders/plugin_kernels.wgsl:5-428`) |

`BlendMode` has 10 modes (`sdk/kernels.rs:164-175`, `host/kernels/pointwise.rs:88-101`). CPU kernels run native
with rayon rows and a `Stop` check per row (`host/kernels/mod.rs:204-221`).

### 5.2 Plan model and fusion

- The effect returns a `Plan` from `layout`. The same plan runs on CPU (`host/plugin.rs:732-846`) or is lowered
  for the GPU (`host/kernels/program.rs:78-150`).
- Fusion: up to 14 consecutive pointwise host passes of one size, with at most 2 inputs, become one step
  (`host/kernels/fuse.rs:7-8`, `61-106`). On CPU it is one row loop with per-row temporaries
  (`host/kernels/fuse.rs:108-134`). On GPU it is one generated WGSL shader, cached by shape in a process-wide
  `static SHADERS` (`host/kernels/gpu.rs:195-260`, `:305`).
- A resample followed by a fused group folds into that group's shader (`host/kernels/gpu.rs:45-51`, `:180`).
- `GpuProgram { padding, images, buffers, textures, layers, sources, passes }`; `GpuPass.host` is `Some(wgsl)`
  for a host step and `None` for the plugin's own shader (`host/kernels/program.rs:9-46`).
- The `program.rs` in this crate is this GPU lowering, not an interpreter. There is no pointwise expression
  language a plugin can send; "pointwise program" today means "a chain of host pointwise kernels".

### 5.3 plugin-wgpu

- The kit does not own a device. The app passes a `Recorder` (its encoder and image pool) and the input images;
  `PluginGpu::run` records into it and returns `Ran::Done { output, flag }`, `Declined(why)` or `Stopped(why)`
  (`wgpu/lib.rs:40-60`, `79-88`, `182-195`). `warm` builds pipelines ahead (`wgpu/lib.rs:198-201`).
- All images are `Rgba32Float` (`wgpu/prelude.rs:12`). Draw passes render to `Rgba16Float` with a `Depth32Float`
  buffer and are resolved (`wgpu/draw.rs:17-19`).
- Fixed bind group for every compute kernel: 0 uniform params, 1 `src`, 2 `aux`, 3 `out` storage texture,
  4 read-only storage buffer (`wgpu/lib.rs:129-147`). Group 1 is the loop flag (`wgpu/guard.rs:28-48`).
- Dispatch is always 16×16 workgroups over the output (`wgpu/run.rs:192`).
- Loop guard: plugin WGSL is parsed with naga; every loop gets a counter; past `1 << 20` iterations the loop
  breaks and raises an atomic flag in a storage buffer (`wgpu/guard.rs:11`, `193-281`). The flag is copied back
  after submit; a raised flag puts the shader's digest in a `Stopped` set and later frames are declined to the
  CPU until the WGSL changes (`wgpu/guard.rs:87-132`). `LoopCheck` reads flags later without blocking
  (`wgpu/guard.rs:137-186`).
- Shader caches: one module per effect id and revision, at most 256 kernels per effect; host modules LRU of 64
  (`wgpu/shaders.rs:9-11`, `62-152`). Compile errors are re-numbered to the plugin's own line numbers
  (`wgpu/prelude.rs:18-53`).
- Device errors are caught with error scopes and `catch_unwind` (`wgpu/prelude.rs:55-75`).
- Limits checked before a run: image fits the device, buffers ≤ 256 MiB, attribute layouts
  (`wgpu/run.rs:211-224`, `wgpu/draw.rs:13-16`, `137-205`).

### 5.4 Can a plugin ship its own shader today?

**Yes.** `EffectSpec::shader(wgsl)` carries WGSL source (`sdk/wire.rs:598`). It is compiled after the kit prelude
`common.wgsl` + `plugin.wgsl` (`wgpu/prelude.rs:3-7`, `wgpu/shaders.rs:70`). A pass names an entry point:
`PlanPass::new("posterize", Source, Output)` (`ec:plugins/cookbook/src/kernel.rs:28`). Compute kernels use the
prelude helpers `texel`, `store`, `pass_f`, `pass_u`, `inside_out`, `sample_uv` (`wgpu/shaders/plugin.wgsl:10-55`).
Draw passes use `vs_<kernel>` and `fs_<kernel>` entry points with plugin vertex, index and instance buffers,
depth, blend and cull (`wgpu/draw.rs:226-290`, `sdk/wire.rs:1274-1311`).

Cost and limits:

- Compute only reads `src`, `aux` and one float buffer, and writes one `out`. No samplers, no own bind groups,
  no mip chains, no 3D textures (`wgpu/lib.rs:129-147`).
- Every pass allocates full `Rgba32Float` images; a new uniform buffer per dispatch (home:`docs/BUGS.md` EG-4
  **[U]**).
- The app must implement `Recorder` and call the executor from its own compositor. Only EffectCraft does.
- A loop past the cap turns the whole effect's GPU path off (`wgpu/guard.rs:87-94`).
- The CPU fallback needs the same kernel again in Rust (`sdk/effect.rs:34-40`).

### 5.5 Can a plugin ship its own CPU kernel today?

**Yes, as wasm.** Either `Effect::render` (whole effect) or `Effect::pass` for a named plan pass
(`sdk/effect.rs:23`, `34`; dispatch `sdk/plugin.rs:344-371`; host `host/plugin.rs:828`, `848-883`).

Cost: wasm speed with SIMD (`cli/build.rs:11`), two copies and a JSON round trip per band
(`host/runtime/wasm.rs:260-298`), and bands only when the pass declares `reach` (`host/plugin.rs:863`).
No native-speed CPU kernel exists except by shipping a native build, which runs out of process, serial, with
four socket copies (section 6).

---

## 6. Native

### 6.1 Process model

- One helper process per native plugin, started on first call (`host/runtime/helper.rs:98-107`, `149-167`).
- The binary is `craft-plugin-helper` beside the app executable (`host/runtime/helper.rs:197-206`). The
  `CRAFT_PLUGIN_HELPER` override works only when the host is built with feature `helper-override`
  (`host/runtime/helper.rs:199`, `204-206`). The CLI enables that feature.
- Launch arguments: `--craft-plugin-helper <entry> <bundle> <data> <parent pid>`, environment cleared, cwd =
  data folder, stdin = the socket (`host/runtime/helper.rs:155-164`, `helper/native.rs:126-136`).
- All helpers are spawned from one long-lived thread so Linux `PR_SET_PDEATHSIG` means "the app died"
  (`helper/launch.rs:16-63`, `helper/native.rs:92-99`). A watcher thread polls the parent pid every 250 ms as
  the fallback and the only mechanism on macOS (`helper/native.rs:83`, `109-124`).
- The helper loads the library with `libloading` after the sandbox is applied, checks the ABI, calls
  `craft_plugin_init` (`helper/native.rs:26-43`, `139-142`).
- One call at a time. A single owner thread holds the process; others wait or fail
  (`host/runtime/helper.rs:118-147`). No parallel bands.
- A dev folder runs from a private snapshot copy checked against its digest (`host/runtime/helper.rs:50-68`).
- Four crashes (trap or time limit) quarantine the plugin (`host/runtime/helper.rs:111-114`, `258-264`).
- On a time limit the process is dropped, which kills it (`host/runtime/helper.rs:111-113`,
  `helper/launch.rs:43-47`).

### 6.2 IPC

- Unix socket pair (`host/runtime/helper.rs:154`).
- Frame: 9-byte header = kind (1), JSON length (u32 LE), bulk length (u32 LE); then JSON; then bulk
  (`helper/wire.rs:38-70`). Kinds: Ready, LoadError, Call, Reply, HostCall, HostReply (`helper/wire.rs:7-14`).
  Limits 64 MiB JSON, 3 GiB bulk (`helper/wire.rs:3-4`).
- Host calls are nested on the same socket: the helper sends `HostCall`, the host answers `HostReply`, then the
  helper finishes with `Reply` (`helper/native.rs:74-81`, `host/runtime/helper.rs:309-320`).
- No shared memory. Pixels cross the socket both ways (section 3.4).

### 6.3 Sandbox per OS

| OS | What is enforced | Source |
|---|---|---|
| Linux | Close inherited fds; new user + network namespaces (warning if refused); Landlock ABI V3, hard requirement: bundle read-only, data read-write without execute, `/lib`, `/usr/lib` read; seccomp denies socket, exec, fork, ptrace, mount, bpf, kill, chmod, chown, xattr and more; clone only as threads | `helper/sandbox/linux.rs:9-124` |
| macOS | `sandbox-exec` with a deny-default profile: read bundle and system libs, read-write data. In the helper itself only fds are closed | `host/runtime/helper.rs:213-236`, `helper/sandbox/macos.rs:6-17` |
| Windows | Nothing. `Engine::open` returns an error for an unsandboxed plugin | `host/runtime/mod.rs:125` |

### 6.4 What is missing

- No Windows support at all.
- macOS relies on `sandbox-exec`, a deprecated tool, and on a 250 ms poll for parent death.
- No CPU, memory, thread or disk budget on the helper (home:`docs/BUGS.md` RT-6 **[U]**).
- A failed native call leaves the pixels it wrote (RT-6 **[U]**).
- No shared memory and no parallel calls; a WIP branch measured about 10× slower than wasm (RT-9 **[U]**).
- Helper start waits on the spawner reply with no deadline (`helper/launch.rs:24`; RT-3).
- "Unsandboxed" is the name of the mode (`sdk/manifest.rs:85-89`), yet the helper is in fact sandboxed on Linux
  and macOS. The name misleads users and designers.

---

## 7. UI

### 7.1 Model

- Plugin side: immediate mode (section 2.7).
- Wire: a retained tree. `PanelReply` carries `Vec<Widget>`, topics, timers, menu (`sdk/wire.rs:2281`).
  `UiInput` carries events, size, keys, instance (`sdk/wire.rs:2193-2213`).
- Host side: `Retained` keeps the last tree and redraws it every frame with **zero** plugin calls while idle
  (`host/panel.rs:20-45`; test rule in `ADAPTING.md` step 3).
- App side: a painter is one function from a tree to events:
  `draw(ui, widgets, theme, scope, host) -> Vec<UiEvent>` (`ui/panel.rs:18-22`).
- Versioning: `UI_LEVEL = 2` (`sdk/wire.rs:213`); an unknown widget parses as `Widget::Unknown` and is skipped,
  so a newer plugin still draws in an older app (`sdk/wire.rs:2437-2624`).

### 7.2 Controls

`Widget` has 37 kinds plus `Unknown` (`sdk/wire.rs:2437-2624`):

Label, Button, Checkbox, Slider, Number, TextEdit, Popup, Color, Row, Column, Group, Separator, Space, Canvas,
Image, Scroll, Collapsing, Tabs, Progress, Tooltip, Grid, DropTarget, DragSource, List, IconButton, Toggle,
Radio, TextArea, Text, Menu, Split, Curve, Gradient, Gap, Name, Focus, Frame.

Painter dispatch: `ui/panel.rs:139-265`. Controls with keyboard handling: `ui/controls.rs:32-320`.

- **Lists**: virtual rows (`MAX_LIST_ITEMS = 1024`, `LIST_WINDOW = 128`, `sdk/wire.rs:2374-2375`), trees with
  disclosure, multi-select, rename with F2, drag reorder, sortable column headings, keyboard navigation
  (`ui/list.rs:50-190`, `190-562`). Rows are followed by `Item.key` (`host/panel.rs:115-140`).
- **Forms**: `draw_form(ui, form, values, scope, host) -> Option<Answer>` draws a `Form` of `Param`s as a modal
  (`ui/form.rs:14-92`). `param_button` draws a `ParamKind::Button` row (`ui/form.rs:92`).
- **Marks**: `draw_marks` paints overlay marks and handles in the viewer; concave polygons are triangulated by
  an app-supplied function (`ui/marks.rs:8-88`).
- **Pen**: `PenSource` carries pressure, tilt and rotation from the app's tablet hook into `ToolEvent.pen`
  (`ui/pen.rs:15-66`).
- **Images**: `Images` turns uploaded plugin images into egui textures and prunes them (`ui/images.rs:7-36`).
- **Theme**: 11 colour tokens, 8 series colours, heading font, text sizes (`ui/lib.rs:26-57`). Plugins use
  tokens, so they follow the app theme (`ui/lib.rs:85-102`).
- **App seam**: `ui::Host` with `tr`, `register` (automation ids), `texture`, `triangulate`, `drag`, `dropped`,
  `accept_files`, and optional `icon`, `curve`, `gradient`, `color`, `frame`, `combo_box` (`ui/lib.rs:105-143`).

### 7.3 Panels

- `PanelSpec` fields include id, title, place, size, icon, multiple (`sdk/wire.rs:1680-1695`).
- Places: Bottom, Float, Status, Bar, Side (`sdk/wire.rs:1699`). Sizes Small, Medium, Large map to fixed pixel
  sizes (`ui/lib.rs:68-83`).
- `panel_each` gives one panel state per instance (`sdk/plugin.rs:134-140`).
- A custom param row is a small panel: `Effect::controls` (`sdk/effect.rs:32`). An effect can name a
  `designer` panel (`sdk/wire.rs:603`).
- Open and close from code: `host::show_panel`, `close_panel` (`sdk/host.rs:21-171`), served by
  `CoreHost::panel` (`host/host.rs:92`).

### 7.4 Conformance

`ui/conformance.rs` holds 42 cases (`ui/conformance.rs:386-733`). Each drives a painter with real pointer and
key input and compares literal events (`ui/conformance.rs:145-213`). They cover buttons, toggles, radio by
keyboard, text areas, unknown widgets, menus and submenus, context menus, splits, list select, scroll windows,
tree keys, shift ranges, rename, drag reorder, column sort, and three stale-reply cases
(`ui/conformance.rs:687-717`). Any second painter (for the craft UI framework) must pass the same cases
(`crates/plugin-host/ADAPTING.md:113-120`).

### 7.5 Limits of the UI today

- Custom drawing is a 2D shape list. No GPU canvas, no shader in a panel, no direct access to the app painter.
- No way to replace or wrap an app panel (section 2.7).
- Only the last pointer event of a frame reaches a canvas; pointer events lack modifiers (BUGS SDK-19 **[U]**).
- Canvas hover costs one plugin call per mouse move (BUGS UI-6 **[U]**).
- Ids hashed from label text lose a click when the label changes in the same call (BUGS UI-9 **[U]**;
  mechanism at `sdk/ui.rs:24-29`).
- The painter is plain egui (`ui/panel.rs:1-5`), not the Craft UI framework from craft-libs. A second painter
  for it lives on a craft-libs branch (`ADAPTING.md:113-116` **[U]**).

---

## 8. Adapter kit

### 8.1 Helpers (`plugin-adapter`, 509 lines)

- **`AccessTable`** (`adapter/access.rs:44-132`). A TSV of `command<TAB>decision`, exact rows and `prefix*`
  rows. Classes: Query, EditDocument, WriteFiles, RunsCode, OpensApps, Refused (`:11-18`). A command with no
  row is refused (`:86-88`). `undecided(commands)` lets an app test fail when a new command has no row
  (`:97-99`). `access` maps a class to a permission (`:102-111`). `run` undoes and refuses a command classed
  Query that changed the document revision (`:115-131`).
  Weak points: `access` ignores `_params` (`:102`); a row written as `files.read` becomes `WriteFiles` and so
  needs `files.write` (`:36`, `:106`); `class_within` expects a command list in the manifest, which the
  manifest does not have (`:90-94`, `sdk/manifest.rs:14-46`).
- **`SavedRefs`** (`adapter/saved.rs:43-111`). What a document records about plugins: `PluginUse { id, version,
  digest, name }` and item references `plugin/item@version`. `item` reads new and legacy ids (`:68-85`),
  `record` writes them on save and keeps unreadable ones (`:89-101`), `missing` lists plugins not installed as
  saved (`:104-110`). `Kept` holds a missing plugin's params and keys untouched (`:28-41`).
- **`Guarded`** (`adapter/guarded.rs:26-58`). The one writer for save and export. Export can be vetoed; a save
  always goes ahead and returns the objection (`:41-57`).
- **`DataBag`** (`adapter/data.rs:9-46`). Plugin data per place of a document, `{plugin: {key: base64}}`, with
  the kit's size limits. Hand-written base64 (`:48-100`).
- **`Slots`** (`adapter/slots.rs:1-66`). Open plugin panels or tools, named `plugin.<owner>.<item>`; ids are
  never reused.
- **`UndoGroup`** (`adapter/undo.rs:2-8`): `fn group<R>(&mut self, label, edits) -> Result<R, Self::Error>`.

### 8.2 Host traits (`host/host.rs`)

```rust
pub trait CoreHost {                                                       // :85-101
    fn access(&self, command: &str, params: &Value) -> Access;
    fn command(&mut self, id: &str, params: Value) -> Answer<Value>;
    fn notify(&mut self, message: &str);
    fn pick_file(&mut self, request: &PickFile) -> Answer<Option<PathBuf>>;
    fn form(&mut self, form: &Form) -> Answer<Option<BTreeMap<String, craft_plugin::Value>>>;
    fn command_state(&mut self, command: &str, enabled: bool, checked: Option<bool>) -> Result<(), String>;
    fn panel(&mut self, panel: &str, instance: Option<&str>, open: bool) -> Result<(), String>;
    fn project_closed(&self) -> Option<Arc<AtomicBool>>;
    fn cancel(&self) -> Option<Arc<AtomicBool>>;
    fn clipboard(&mut self) -> Result<String, String>;
    fn set_clipboard(&mut self, text: &str) -> Result<(), String>;
    fn data(&mut self, plugin: &str, place: Place, key: &str) -> Result<Option<Vec<u8>>, String>;
    fn set_data(&mut self, plugin: &str, place: Place, key: &str, value: Option<Vec<u8>>) -> Result<(), String>;
    fn revision(&self) -> u64;
}
pub trait DocHost {                                                        // :105-114
    fn schema(&self) -> &Schema;
    fn kind_of(&self, node: NodeRef) -> Option<String>;
    fn read(&mut self, reads: &[DocRead]) -> Result<Vec<DocInfo>, String>;
    fn edit(&mut self, edit: &DocEdit) -> Result<Vec<DocMade>, String>;
}
pub trait RasterHost {                                                     // :117-131
    fn effect(&self) -> &EffectSpec;
    fn layer(&mut self, param: &str) -> Option<Pixels>;
    fn file(&mut self, param: &str) -> Result<Vec<u8>, String>;
    fn masks(&mut self) -> Vec<MaskPath>;
    fn mask_coverage(&mut self, mask: Option<u32>, rows: Option<[u32; 2]>, size: Option<[u32; 2]>) -> Result<Option<Coverage>, String>;
    fn aux(&mut self, channels: &[Channel], rows: Option<[u32; 2]>, size: Option<[u32; 2]>) -> Result<Option<AuxPlanes>, String>;
    fn read_key(&mut self, read: &Read) -> u64;
    fn finish(&mut self, written: &mut [Pixel]);
    fn finish_writes(&self) -> bool;
}
pub trait TimeReadsHost {                                                  // :148-154
    fn layer_at(&mut self, param: &str, comp_time: f64) -> Option<Pixels>;
    fn source(&mut self, layer_time: f64) -> Option<Pixels>;
    fn params_at(&mut self, layer_time: f64) -> Option<ParamsAt>;
    fn frame(&mut self, request: &FrameRequest) -> Result<Pixels, String>;
    fn audio(&mut self, request: &AudioRequest) -> Result<Samples, String>;
}
pub trait SceneHost {                                                      // :157-161
    fn scene(&mut self) -> Option<Scene>;
    fn scene_at(&mut self, comp_time: f64) -> Option<Scene>;
    fn placement(&mut self, param: &str, comp_time: Option<f64>) -> Option<LayerPlacement>;
}
pub trait CoreCallHost: CoreHost { fn doc(&mut self) -> Option<&mut dyn DocHost>; fn time(&mut self) -> Option<&mut dyn TimeReadsHost>; }   // :164-168
pub trait RasterCallHost: CoreHost + RasterHost { fn time(..); fn scene(..); }                                                              // :171-174
```

Other seams an app implements:

- `ParamValues`, `Offer`, `RasterRegistry { supports(&ParamKind); register(&Arc<Loaded>); unregister(&str) }`,
  `admit` (`host/app.rs:7-30`).
- `AppAdapter` (section 4.1). Profiles are `AppCap { Raster, TimeReads, Scene, Doc, MaskDetail }`
  (`sdk/wire.rs:448-454`). A plugin that needs a profile the app lacks is refused at load
  (`host/lifecycle.rs:193-217`).
- `Headless` is a host that refuses everything, used by tasks (`host/host.rs:178-246`).
- `CallHost { Core, Raster }` routes a host call; doc is refused during a render, scene exists only for raster
  (`host/host.rs:249-313`).
- `forward::Live`, `Queued` for lanes (`host/forward.rs:22`, `245-254`).
- `ui::Host` and `Theme` (section 7.2). `wgpu::Recorder` (section 5.3).

### 8.3 Adapter conformance

Seven cases (`adapter/conformance.rs:116-131`): one plugin edit is one undo step and a failing one leaves the
document unchanged; refused commands stay refused; plugin data survives save, load, duplicate, undo; plugins
are asked at every hook point; an undeclared read is refused and a declared read changes the cache key; panels
open and commands receive their context; every claimed profile answers every call. The app implements
`Subject` (18 methods, `adapter/conformance.rs:45-113`) and the suite drives a probe plugin
(`adapter/conformance.rs:150-181`).

### 8.4 How thin is the adapter really

EffectCraft's adapter crate is 4,357 lines plus a 494-row command census
(`ec:crates/plugin/src/*`: effects 1,148, panels 1,218, manage 638, gate 554, viewer 236, hooks 192, data_only
127, presets 75, forms 58, locale 44, stamp 44, lib 23; `ec:crates/plugin/src/gate/census.tsv`). More lives in
the engine (home:`docs/architecture.md:13` **[U]**). `ADAPTING.md` lists seven steps for a new app
(`crates/plugin-host/ADAPTING.md:38-106`). "Thin" is not true today. A 22-app suite needs most of that code in
the kit.

---

## 9. CLI `craft-ext`

Usage text: `cli/main.rs:20-28`. Dispatch: `cli/main.rs:89-106`.

| Command | What it really does | Source |
|---|---|---|
| `new <name> [--template effect\|gpu-effect\|panel\|tool\|task\|data]` | Writes a Cargo plugin crate from a template with the kit pinned by git rev, or a data-only bundle. Refuses a kit rev that is not on a remote branch unless `--allow-unpublished` | `cli/new.rs:95-128`, `cli/kit.rs:12-39` |
| `build [dir]` | `cargo build --release --lib --target wasm32-unknown-unknown` with `+simd128,+bulk-memory,+nontrapping-fptoint`; finds the artifact from cargo's JSON messages | `cli/build.rs:10-11`, `53-70` |
| `check [--bless] [dir]` | Parses the manifest; needs a wasm entry; stages a copy; loads it sandboxed in the real host; requires SIMD; validates contributions; refuses a shared id; compares or blesses fixture frames; smoke-renders every effect without a fixture; runs a time check; prints warnings (placeholder id, no description, no licence, package over 32 MiB) | `cli/check.rs:14-108` |
| `pack [dir] [--native] [--out DIR]` | Builds and zips the bundle to `<id>-<version>.craftplugin` | `cli/pack.rs:54-118` |
| `render [dir] ...` | Renders one effect to a PNG with `--set`, `--in`/`--pattern`, `--size`, `--time`, `--scale`, `--rounds`; `--compare` checks against a stored frame within 1/255; `--native` uses the helper | `cli/render.rs:13-63`, `165` |
| `bench [dir]` | Times each effect at 1080p and 4K over N rounds and prints the machine load | `cli/render.rs:14`, `65-98`, `194` |
| `dev [dir] [--bridge PORT]` | Polls source file stamps every second; rebuilds into `target/craft-dev/<id>`; sends `plugin.load` to a running app over a local TCP port (default 9877); prints the plugin log by `plugin.log` | `cli/dev.rs:14-17`, `105-199` |
| `pin --check [dir]...` | Fails when kit pins in `Cargo.toml` and `Cargo.lock` files disagree or are not full commits | `cli/pin.rs:21-99` |
| `pin <rev> [dir]` | Rewrites every kit dependency to `rev` with `toml_edit`; lists stale lock files | `cli/pin.rs:27-40`, `99-215` |
| `store index keygen\|build\|sign\|verify` | Makes an Ed25519 seed, builds and signs a catalogue index, verifies one | `cli/store.rs:11-18`, `131-268` |
| `store install\|list\|enable\|disable` | Installs a file or catalogue id into a suite folder; lists; approves by digest with optional `--full-access`; disables | `cli/store.rs:278-340`, `109-121` |

Notes:

- The kit URL is hard-coded to the owner's fork (`cli/pin.rs:10`).
- `check` cannot test a native-only plugin (`cli/check.rs:23-25`).
- `dev` polls; it does not watch (`cli/dev.rs:15`, `189-198`).
- The test harness the CLI uses is the host's own `testing` module: `TestPlugin`, `Render`, `PanelTest`,
  `Picture`, `Pattern`, `FakeDoc` (`host/testing.rs:34-117`, `726-942`, `977-1091`). Authors use the same types
  in their own unit tests.

---

## 10. Verdict

### 10.1 Table

KEEP = carry over as is. PORT = keep the idea and most code; rename or reshape. DROP = do not carry.

| Module / file group | Verdict | Reason |
|---|---|---|
| `sdk/lib.rs` `export!`, `sdk/abi.rs` | PORT | Five-symbol C ABI is small and works for wasm and native; replace JSON-per-call for the hot path |
| `sdk/plugin.rs` builder | PORT | Good shape; make modifier misuse a compile error; split effects out of the core |
| `sdk/effect.rs` (`Effect`, `Cx`, `Frame`, `Rows`, `Image`) | PORT | Clean raster API; move to a raster capability module; drop string-keyed readers in favour of `params!` |
| `sdk/typed.rs`, `sdk/options.rs` (`params!`, `options!`) | KEEP | Typed params with good compile errors |
| `sdk/manifest.rs` | PORT | Keep `plugin.json`, `Entry`, `apps` ranges; widen `Permission`; add declared contributions |
| `sdk/wire.rs` core calls, `Invoke`, `Outcome`, specs | PORT | Keep the call set; rename motion-shaped enums; binary framing for pixels |
| `sdk/wire.rs` `Widget`, `Shape`, `Paint`, `UiEvent`, `Item`, `MenuItem` | KEEP | Versioned, app-independent widget tree with `Unknown` fallback |
| `sdk/wire.rs` `Plan`, `PlanPass`, `Draw`, `sdk/kernels.rs` | PORT | Strong idea; trim rarely used kernels; make it one capability, not core wire |
| `sdk/ui.rs` (`Ui`, `Canvas`, `Menu`, lists) | KEEP | Immediate-mode authoring over a retained wire; fix ids |
| `sdk/viewer.rs` (`Tool`, `Overlay`, `Handle`) | PORT | Keep overlay and handle binding; remove `comp`/`layer` naming |
| `sdk/doc_core.rs` | KEEP | The generic document protocol; the right base for 22 apps |
| `sdk/doc.rs`, `sdk/doc/remote.rs` | DROP | Motion-shaped duplicate of `doc_core`; becomes an optional typed family crate |
| `sdk/doc_core/motion*.rs` | PORT | Move out of the SDK into a per-family crate |
| `sdk/host.rs` free functions | KEEP | Simple call surface |
| `sdk/saved.rs` | KEEP | Stable saved references and missing-plugin policy |
| `sdk/words.rs` | KEEP | `@key` localisation |
| `sdk/math.rs`, `curve.rs`, `gradient.rs`, `mask.rs` | KEEP | Deterministic f32 math shared by CPU and GPU paths |
| `host/runtime/wasm.rs` | PORT | Limits, epochs, shared memory total are right; cut the copies |
| `host/runtime/mod.rs` instances and pool | KEEP | Clear instance policy per call kind |
| `host/runtime/gate.rs`, `runtime/doc.rs`, `doc_check.rs` | PORT | One gate for every host call; extend to finer permissions and params |
| `host/runtime/serve.rs` | PORT | Path safety and picked-file pinning are solid; large file, split it |
| `host/runtime/tasks.rs`, `tickets.rs` | PORT | Model is right; replace the 10 ms rechecks with real wakeups |
| `host/runtime/helper.rs` | PORT | Lease, crash count, snapshot are good; needs shared memory and Windows |
| `host/runtime/pixels.rs` | PORT | Follows the pixel transport redesign |
| `host/plugin.rs` render, bands, `run_passes` | PORT | Banding and plan runner work; 1,238-line file; drop the pixel-hashing memo |
| `host/kernels/*` | KEEP | Native kernels, fusion, GPU lowering, with 968 lines of tests |
| `host/cache.rs`, `images.rs`, `journal.rs`, `idle.rs`, `measure.rs` | KEEP | Small, bounded, tested |
| `host/panel.rs` (`Retained`) | KEEP | Zero idle calls, stale-reply protection, gesture grouping |
| `host/forward.rs` (`AppQueue`, `Lanes`, `Bound`) | PORT | Keep `Bound` and lanes idea; fewer threads; no polling |
| `host/lifecycle.rs` core (load, states, approve) | PORT | Keep states and consent flow; cut store polling, revocations, report URL |
| `host/lifecycle/migrate.rs`, legacy store paths | DROP | Migration from a pre-release layout nobody has |
| `host/host.rs` traits | PORT | Keep `CoreHost`, `DocHost`; make raster, time, scene optional capability crates |
| `host/testing.rs`, `testing/doc.rs` | KEEP | Author and adapter test harness; the CLI depends on it |
| `host/unavailable.rs`, `locale.rs`, `files.rs`, `data.rs`, `mask.rs` | KEEP | Small; make the locale non-global |
| `adapter/access.rs` | PORT | Allow-list census is the right safety net; honour params and read vs write |
| `adapter/saved.rs`, `guarded.rs`, `data.rs`, `slots.rs`, `undo.rs` | KEEP | Small, correct, app-independent |
| `adapter/conformance.rs` | KEEP | The contract every adapter must pass; extend per capability |
| `ui/panel.rs`, `controls.rs`, `list.rs`, `form.rs` | PORT | Re-target to the Craft UI framework; keep behaviour |
| `ui/conformance.rs` | KEEP | 42 literal-event cases define the painter contract |
| `ui/marks.rs`, `pen.rs`, `images.rs` | KEEP | Small and needed |
| `wgpu/guard.rs` | KEEP | The naga loop cap is the only shader safety there is |
| `wgpu/lib.rs`, `run.rs`, `shaders.rs`, `prelude.rs`, `shaders/*.wgsl` | PORT | Works; make the stopped set per device; relax the fixed binding model |
| `wgpu/draw.rs` | PORT | Keep behind a capability; few plugins need it |
| `helper/native.rs`, `abi.rs`, `wire.rs`, `launch.rs` | PORT | Process model is sound; add shared memory, budgets, Windows |
| `helper/sandbox/linux.rs` | KEEP | Landlock + seccomp + namespaces, hard requirement |
| `helper/sandbox/macos.rs` + profile in `host/runtime/helper.rs` | PORT | Works today; move off `sandbox-exec` risk; put the profile in one place |
| `helper/wasm_cache.rs` | KEEP | HMAC-signed compiled-module and Describe cache |
| `cli` new, build, check, pack, render, bench, dev | KEEP | Complete author loop |
| `cli` pin | PORT | Needed while the kit is a git dependency; drop when it is a published crate |
| `cli` store index * | DROP | Catalogue signing is out of scope |
| `cli` store install, list, enable, disable | PORT | Keep as local install commands |
| `store/package.rs` | KEEP | Safe `.craftplugin` unpack with size, path and symlink checks |
| `store/registry.rs` | PORT | Keep digest folders, consent, leases, quarantine; cut origins, store updates, rollback, legacy |
| `store/compat.rs`, `location.rs`, `presets.rs` | KEEP | Small and needed |
| `ext-core` id, version, text | PORT | Fold into the SDK or store |
| `ext-core` catalogue, signature, tier, palette | DROP | Marketplace; out of scope |
| `ext-market` | DROP | Marketplace; out of scope |
| `ext-manager` model, runner, ui | PORT | Keep the window for installed plugins and consent; cut Discover and catalogue |

### 10.2 Fifteen strengths to preserve

1. **One tiny C ABI for wasm and native.** Five exports, one import (`sdk/lib.rs:71-107`, `sdk/abi.rs:10-18`).
2. **No WASI.** The only door out of a guest is `craft.host_call`, and every call passes one gate
   (`host/runtime/wasm.rs:160-171`, `host/runtime/serve.rs:304-305`).
3. **Declared reads.** An effect that reads what it did not declare is refused, and declared reads key the
   cache (`host/runtime/gate.rs:96-128`, `adapter/conformance.rs:125`).
4. **Consent by digest with a lease.** The files approved are the files run (`store/registry.rs:1138-1188`).
5. **Immediate-mode authoring over a retained wire** with zero plugin calls while idle (`sdk/ui.rs:10-22`,
   `host/panel.rs:20-45`).
6. **Stale-reply protection** in panels (`host/panel.rs:200`, `ui/conformance.rs:687-717`).
7. **Forward-compatible wire.** `Widget::Unknown`, `Topic::Unknown`, `Shape::Unknown`, `ui_level`
   (`sdk/wire.rs:213`, `2224`, `2437-2624`, `2771-2812`).
8. **Host kernels with fusion on both CPU and GPU** from one plan (`host/kernels/fuse.rs:85-106`,
   `host/kernels/gpu.rs:38-178`).
9. **Plugin WGSL with a naga loop cap** and a CPU fallback when it trips (`wgpu/guard.rs:193-281`).
10. **Generic document protocol with a schema check in the kit** and one undo step per edit
    (`sdk/doc_core.rs:20-33`, `402`; `host/doc_check.rs:194-246`).
11. **Allow-list command census** with a test that fails on a new undecided command, and the "query that wrote
    is undone" guard (`adapter/access.rs:86-131`).
12. **Two conformance suites** (painter, adapter) that define the contract by behaviour
    (`ui/conformance.rs:386`, `adapter/conformance.rs:116-181`).
13. **Typed params with readable compile errors** (`sdk/typed.rs:319-481`).
14. **A complete author loop**: scaffold, build, check with golden frames, render, bench, hot reload, pack
    (`cli/main.rs:20-28`), on the same harness authors use in tests (`host/testing.rs:726-942`).
15. **Bounded everything.** Memory, time, reply size, plan size, data size, overlay marks, list rows, journal
    (`host/runtime/wasm.rs:23-28`, `sdk/wire.rs:1211-1221`, `1891-1894`, `sdk/viewer.rs:62-65`).

Also worth keeping: staleness tokens on every reply (`host/forward.rs:157-204`); missing-plugin round trip
(`adapter/saved.rs:28-41`); Linux sandbox as a hard requirement (`helper/sandbox/linux.rs:25-44`).

### 10.3 Fifteen defects and limits to fix

1. **File read hole (S1).** A plugin with only `document.write` sets a File param path through a doc edit; the
   render then reads any file through `RasterHost::file` (home:`docs/architecture.md:32-33`; trait method at
   `host/host.rs:122`). File params must carry a host-issued grant, not a path.
2. **Dev load grants everything without consent** (`host/lifecycle.rs:388`).
3. **Permissions are five coarse flags, granted all or nothing** (`sdk/manifest.rs:91-103`,
   `store/registry.rs:343-345`, `1187`). No network, no per-folder files, no per-command scope. `files.read`
   commands are gated as `files.write` (`adapter/access.rs:36`). Command params are ignored
   (`adapter/access.rs:102`).
4. **Pixel transport.** Two copies and a zero fill per band, JSON per band, a rollback copy, and a hash of all
   pixels per render (`host/runtime/wasm.rs:266-296`, `host/plugin.rs:495-501`, `569-607`).
5. **Native is slow and unbounded.** Four socket copies, serial calls, no CPU or memory budget, no Windows
   (`host/runtime/helper.rs:118-147`, `303-315`; `host/runtime/mod.rs:125`; BUGS RT-6, RT-9 **[U]**).
6. **Polling instead of wakeups.** 10 ms ticket recheck (`host/tickets.rs:9`), 500 µs and 10 ms queue polls
   (`host/forward.rs:15-16`), 1 s store poll (`host/lifecycle.rs:22`), 250 ms parent poll
   (`helper/native.rs:83`), 50 ms cancel poll (`host/runtime/helper.rs:25`), 1 s dev poll (`cli/dev.rs:15`).
7. **Host callbacks are not interruptible** and are outside the time limit (BUGS RT-5 **[U]**; deadline
   extension at `host/runtime/wasm.rs:339-346`).
8. **The runtime hard-depends on distribution.** `host` imports ext-store, ext-core and ext-market
   (`host/lib.rs:21`, `host/lifecycle.rs:11-13`), with a hard-coded issues URL (`host/lifecycle.rs:23`).
9. **Process-wide statics.** Locale (`host/locale.rs:7`), fused shader cache (`host/kernels/gpu.rs:305`),
   helper spawner and children (`helper/launch.rs:9-11`), the Wasmtime engine and clock thread
   (`host/runtime/wasm.rs:129-151`). Hard to test and wrong for two documents with two locales.
10. **Builder misuse is a load error, not a build error** (`sdk/plugin.rs:91-100`; BUGS SDK-12). String-keyed
    param readers return zero for a misspelt id (`sdk/effect.rs:119-209`; BUGS SDK-13 **[U]**).
11. **Two document APIs and duplicated types** (`sdk/doc.rs` 600 lines vs `sdk/doc_core.rs` 465 lines).
12. **Every GPU kernel must be written twice** (`sdk/effect.rs:34-40`, `ec:plugins/cookbook/src/kernel.rs`).
    The binding model is fixed (`wgpu/lib.rs:129-147`).
13. **UI gaps.** No panel replacement, shape-list canvas only, ids from label text, last-pointer-only canvas
    input (`sdk/wire.rs:1699`, `sdk/ui.rs:24-29`, `659-697`; BUGS UI-9, SDK-19 **[U]**).
14. **Thread cost and leaks.** Three lane threads per plugin, a thread per blocking call that can outlive its
    deadline, up to four task threads (`host/forward.rs:120-154`, `288-381`; `host/runtime/tasks.rs:11`;
    BUGS RT-18 **[U]**).
15. **Dead and stale surface.** `RasterHost::read_key` is called only by a test helper
    (home:`docs/architecture.md:34-36`; `host/host.rs:127`, `135-145`). `class_within` has no manifest field
    behind it (`adapter/access.rs:90-94`). Legacy wire forms and store migration for layouts that never shipped
    (`sdk/wire.rs:2293-2315`, `store/registry.rs:55-66`, `host/lifecycle/migrate.rs`). Kit README and AGENTS
    describe an older two-crate repo (project learnings **[U]**).

Known holes from the docs that are outside the kit code but matter to the design **[U, from
home:`docs/BUGS.md`]**: missing plugin kinds (transitions, multi-output, audio effects, importers, exporters,
network; SDK-18); CI on the kit does not run on its working branch (TP-1); the manager and the CLI approve by
different paths (ST-9); the digest walker skips symlinks instead of refusing them (ST-10).

### 10.4 Ten places where the code is more general or more app-specific than the suite needs

Too app-specific (EffectCraft or motion-graphics shaped):

1. **`sdk/doc.rs` and `sdk/doc_core/motion*.rs` inside the SDK.** Comps, layers, keys, markers, expressions for
   every author of every app (`sdk/doc.rs:13-18`, `108-153`, `338-351`; `sdk/doc_core/motion.rs:23-140`).
2. **`Topic` and `AppEvent`.** Selection, Time, Comp, Project, Edit (`sdk/wire.rs:2224-2242`). A photo or audio
   app must map to "its nearest equivalents" (`crates/plugin-host/ADAPTING.md:86-87`).
3. **`Context { Layers, Timeline, Viewer }` and `Place { Project, Layer(u64), OwnLayer }`**
   (`sdk/wire.rs:1736`, `1898`).
4. **`RasterCx`, `TimeCx`, `ToolEvent`, `Space`.** `layer_size`, `adjustment`, comp time, `comp`/`layer`
   coordinates (`sdk/wire.rs:979-1015`, `sdk/viewer.rs:9`, `227-248`).
5. **Wording and ids.** Permission summaries say "compositions, layers, keyframes" (`sdk/manifest.rs:119-127`);
   `validate` reserves the `ec.` prefix (`host/plugin.rs:138`).
6. **Reads, hooks and the scene profile.** `Read::{Scene, Aux, Masks, ParamHistory, Geometry}`,
   `HookKind::AfterRender`, `SceneHost` with a 3D camera (`sdk/wire.rs:131-137`, `418-429`,
   `host/host.rs:157-161`). These are compositing features in the core wire.
7. **Contribution kinds.** Effect, panel, command, task, tool, hook, listener, timer only
   (`sdk/plugin.rs:103-114`). Data-only content is presets and LUTs only (`sdk/manifest.rs:52-59`). Nothing for
   file formats, brushes, nodes, generators, audio, text.

More general than a local-install suite needs:

8. **The store.** Multi-version digest folders, origins, store updates, rollback, revocations, quarantine
   records, tiers, legacy layouts (`store/registry.rs:35-66`, `133-162`, and the `install_from_store`,
   `update_from_store`, `roll_back`, `import_release` family). With ext-core, ext-market and most of
   ext-manager that is about 6,000 lines for a marketplace that is out of scope.
9. **The draw-pass rasteriser and niche kernels.** Vertex, index and instance buffers, depth, cull, blend
   (`sdk/wire.rs:1274-1311`, `wgpu/draw.rs` 548 lines), plus optical `Flow` and `Splat`
   (`host/kernels/flow.rs`, `host/kernels/mod.rs:78-109`). Each serves one or two reference plugins **[U: which
   ones]**.
10. **Compatibility layers for pre-release versions.** `ui_level` and `event_level` branches, the bare-list
    `PanelReply`, legacy saved ids, shared-instance mode for old plugins (`sdk/wire.rs:2293-2315`,
    `sdk/saved.rs:61`, `crates/plugin-host/ADAPTING.md:74-79`, `88-91`). No third-party plugin exists yet, so
    the redesign can reset the baseline once.

---

## Not verified

- Anything marked **[U]**. BUGS.md is dated 2026-11-28 and its line numbers predate the archive ref; I used its
  ids, not its lines.
- Read in outline only (signatures and constants, not bodies): `host/kernels/flow.rs`, `host/testing/doc.rs`,
  `host/lifecycle/migrate.rs`, `ui/list.rs` bodies, `wgpu/draw.rs` bodies, `wgpu/run.rs` bodies,
  `manager/*`, `market/*`, `core/*`, most of `store/registry.rs` beyond `Bundle`, `Consent`, `approved`.
- The EffectCraft adapter (`ec:crates/plugin/src/*`) was sized, not read.
- No performance number here was measured by me.
