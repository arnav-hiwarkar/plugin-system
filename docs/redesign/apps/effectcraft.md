# EffectCraft (EC): After Effects plugin landscape for the new Craft plugin engine

Research lane for EffectCraft, mirroring After Effects. Data: [effectcraft.tsv](effectcraft.tsv), 100 rows (EC001 to
EC100). Deep dives cover Sapphire, high-end rendering and motion automation. This is a research document. It claims
no implementation and no compatibility with any product named here. Product names are planning references only, and
anything we ship gets our own names (RULES 15).

## 1. Evidence base

| What | Ref | Notes |
|---|---|---|
| Upstream app | `storytold/main` at `c365cc90aa69966e73eee78e0e95263078dd5b40` (2026-12-11) | Read with `git -C plugins-effectcraft show`. 874 commits past our merge base `3137db1ed`. |
| Our pre-redesign EffectCraft | `archive/pre-redesign-20261212` at `fd39adc293340429a4c176f92d5149ff43e3ce28` | Pins kit `85982bb` (`Cargo.toml:63-72`). |
| Our kit | `plugins-craft-extensions` `archive/pre-redesign-20261212` at `68bd8c3e27f517fb432c9d9da2d6b9fc75b38d95` | 11 crates. |
| Prior map | `plugins-home/docs/AE-PLUGINS.md` (2026-11-28) | Written against EC `b4db6c32` and kit pin `df49f49`. |
| Rules and scope | `plugins-home/RULES.md`, `STATUS.md` (owner decision 2026-12-03: local core only), `docs/NEXT-WORK.md` | |

No build, test or app run was made. Every path below is a path in the tree named beside it: `M:` is
`storytold/main`, `A:` is the archive branch and `K:` is the kit.

## 2. How the rows were chosen

- **Selection.** The list covers the major independent After Effects extensions in the brief's three deep-dive areas,
  plus the effect, keying, tracking and 3D classes every serious AE user meets. No popularity ranking was used. A
  product is in only if a public vendor page, a vendor manual or a directory page confirms it exists.
- **Counts by kind:**
  - Independent third-party products: 69 rows (39 plugin, 3 suite, 21 script, 5 integration, 1 asset).
  - Sapphire modules: 23 rows (EC002 to EC024). These are named effects or builders inside one suite, documented on
    their own vendor manual pages. They are the Sapphire deep dive, not padding.
  - Adjacent stress cases: 6 rows (SynthEyes, CrumplePop, Redshift, OctaneRender, nexrender, Deadline). Each is
    labelled `adjacent`, and each shows a boundary such as a native renderer, network or farm.
  - Host built-ins used as a baseline: 2 rows (Mocha AE, aerender).
- **Counts by family:** raster 41, automation 17, scene 8, timeline 6, panel 5, tool 5, codec 3, graph 3, vector 3,
  action 2, data 2, text 2, audio 1, brush 1, observer 1. Raster dominates because AE's market is mostly effects.
  Automation is high because of the brief's motion-automation focus.
- **Overlap with AE-PLUGINS.md.** That file's 100 entries are mostly here under their real names. It also has
  generic "-class" entries (such as "Script launchers"), which this file replaces with named products (KBar3 EC077,
  FX Console EC044, Motion Tools Pro EC076). Entry #20 (Sapphire) is now expanded into EC001 to EC024.

### Source quality and limits

- **Strongest sources.** Boris FX's own per-effect manual pages for Sapphire (for example
  https://borisfx.com/documentation/sapphire/ae/feedback/), the
  [summary index](https://borisfx.com/documentation/sapphire/ae/summary-index/) and the product pages. All of these
  answered HTTP 200 on direct fetch on 2026-12-12. Maxon, RE:Vision, Mettle, Frischluft, FilmConvert, Battle Axe,
  Rowbyte, Superluminal, Dataclay, Mister Horse and LottieFiles pages also fetched directly.
- **Search-confirmed only.** aescripts.com returns 403 to non-browser clients, so every `aescripts.com` URL was
  confirmed through web-search results that returned that exact product URL and title. The same applies to
  neatvideo.com (HTTP 418) and the helpx.adobe.com aerender page (HTTP 403).
- **Weaker sources.** Video Copilot pages render with JavaScript. Saber and FX Console are cited through the vendor's
  own blog posts. `videocopilot.net/products/element2/` returned 200 where wrong slugs returned 404, but the page
  text was not readable.
- **Possibly stale.** The fnord ProEXR row cites the vendor blog's 2018 index. Where a page showed a version, that is
  the only version claim made.
- **Gaps in coverage.**
  - No feature counts are claimed beyond what a page states. Sapphire's "270-plus" comes from vendor marketing on the
    product page.
  - Lockdown, GEOlayers, AEUX and Keyframe Wingman could not all be confirmed directly. Only Lockdown is in the TSV.
  - The search engine did not return canonical pages for Explode Shape Layers, Ray Dynamic Color or Rift, so they
    were left out.
- **Clean room.** Only end-user pages and manuals were read: no SDK, no GPL code and no installs.
  - ProEXR is GPL-licensed (per CG Channel and fnord's announcement). Only its public description is used.
  - Upstream EffectCraft's own docs mention an OpenFX host behind its helper protocol (`M:docs/external-helpers.md`).
    No OpenFX material was read, and hosting third-party binaries is not proposed (section 5.4).

## 3. Reconciliation: AE-PLUGINS.md, our archive and current upstream

### 3.1 What upstream `storytold/main` has today (the thing RULES 1 replaces)

| Area | Upstream code | What it does | Preserve in the kit? |
|---|---|---|---|
| Wasm effect loader | `M:crates/plugin/src/lib.rs` (`load_wasm`, `loader`, `preview`), `M:crates/plugin/src/wasm.rs` (368 lines), Cargo feature `wasm` = wasmi | ABI v1/v2 effect modules with no imports, deterministic floats, fuel per frame, 1 GiB memory. `preview` renders default params at several times. | Yes, as behaviour. Kit Wasmtime must match: no ambient imports, a deterministic option, a per-frame budget, and a preview without registering. |
| Plugin registry | `M:crates/effects/src/plugin.rs`: `PLUGIN_API_VERSION` 2 (:43), `MAX_PLUGINS` 1024 static `OnceLock` slots (:52, :424), `PluginHost` (:296), `EffectPlugin` (:395), `register_plugin` (:504) | Leaks `&'static EffectSpec` into the engine's fn-pointer effect table (`RenderFn = fn(&EffectCtx, Buf) -> Buf`, `M:crates/effects/src/lib.rs:677`). | No. Replace with the adapter's own registry (`A:crates/plugin/src/effects.rs`). Keep the guarantees: stable id, missing-plugin placeholder, per-effect last error. |
| Native helpers | `M:crates/helper-host` + `M:docs/external-helpers.md` + ADR `M:docs/adr/0001-external-effect-helpers.md` | Child process, JSON lines, shared exchange file in `/dev/shm`, callbacks `input_at`/`layer_input`/`params_at` nested up to 16 deep, `key_times`, `frame_range`. A crashed helper restarts; 3 crashes put the effect on a blocklist; opt-in by scan or env var. | Yes, as behaviour, in the kit's isolated native option (`K:crates/plugin-helper`): crash containment, blocklist with retry, restart on next render, nested callbacks, no auto-start. Upstream's `video/` sub-module stays (STATUS F-E0). |
| Plug-in Library and publishing guide | `M:docs/publishing-plugins.md`, `M:crates/engine/src/cmd/effect.rs:32-94` | Install `.wasm` next to settings and list it. | Only the local-install half (owner 2026-12-03). The Library UI becomes the kit's shared plugin window. |
| Scripts, ScriptUI, tasks, socket | `M:crates/script` (`tasks.rs` `MIN_REPEAT_MS` 50 at :30; `socket.rs` gated by "Allow Scripts to Write Files and Access Network"), `M:docs/plugins.md` | An ExtendScript-style object model, dockable ScriptUI panels, Startup/Shutdown scripts and timers. Today this is where AE's motion-automation scripts would run. | Pending owner decision D-SUITE §4.8 (scripting split, TCP socket). Kit plugins must at least match it: panels, timers, one-undo edits, shortcuts. |
| Agent automation | `M:crates/automation` (MCP server, `tools.rs` `catalogue()` :94, 36 tools), `M:docs/mcp.md`, `M:docs/agents.md` | Headless or bridged control: `engine.batch` (one undo, `$N` refs, rollback; `M:crates/engine/src/cmd/batch.rs:66`), `script.run`, `scriptui.*`. | Not a plugin system. It is the app's command surface, which plugin commands should join (section 5.6). |
| Undo | `M:crates/engine/src/history.rs:27` `History` (whole-project `Arc<Project>` snapshots, branching) | One command or one batch is one node. | Plugin document edits map onto one `engine.batch`, so they become one node. |
| High-end render seams | `M:crates/gpu/src/lib.rs` (wgpu compositor, Advanced 3D PBR, IBL, shadow maps, iris DOF, motion-blur sub-samples), `EffectHost::aux` / `comp_scene` / `particles` (`M:crates/effects/src/lib.rs:534-640`), `psim::ParticleSim` (`M:crates/effects/src/psim.rs:81`), `CompScene` (`M:crates/effects/src/card3d.rs:337`), `EffectEnv.shutter` / `working_space` / `layer_span`, OCIO (`M:crates/effects/src/ocio/`), `file_cache.rs` | Built-ins get depth, IDs, normals, Cryptomatte, camera and light, comp shutter, colour space, source span and a GPU particle backend. | Plugins need the same seams through the kit (section 5). |
| Built-ins overlapping the market | `transition.rs` and `transition2.rs` (identity at 0 % completion), `mocha_shape.rs` (Tracked Shape Matte from JSON), `keylight.rs`, `sim*/` particles, `ocio/` | Several rows are partly built in already: EC027, EC035, EC063. | A plugin must beat or complement the built-in; say so per row. |

### 3.2 What our archive branch did and how it relates

- **Upstream's loader and helpers removed.** `A:` removed upstream's Wasm loader, Plug-in Library and helper effect
  hosting (`267b56c92`, "Replace the plug-in system with the Craft Plugin Kit"). It kept `helper-host/src/video/`.
- **Adapter crate.** `A:crates/plugin/src` is about 4,400 lines:
  - `effects.rs` (1,148 lines), with `render_cx` at :349 and `RenderHost` at :402. It answers `layer`, `masks` (:632),
    `layer_at`, `scene` and `scene_at`.
  - `panels.rs` (1,218), `manage.rs` (638), `gate.rs` (554 plus `census.tsv`), `viewer.rs` (236), `hooks.rs` (192),
    `data_only.rs`, `presets.rs`, `forms.rs` and `locale.rs`.
- **Reference plugins.** `A:plugins/` holds 17 workspaces: cookbook, curves, ember, forge-3d, generate, glide, halo,
  lumen-glow, organiser, palette, plasma-beam, presets, pulse, retro, stroke, timewarp and tracker.
- **Status.** Per STATUS 2026-12-02, nothing is proven in the app. The EffectCraft Run gate has never been green
  (cryptomatte GPU pair, EXR race). A plugin with only `document.write` could read any file through a File param
  (S1 to S3).
- **Consequence.** The archive is history, not a base (RULES 4). The redesign keeps what it learned: the typed
  `EffectHost` answers, one-undo document edits and the reference-plugin set. The security findings become proof
  scenarios (section 8).

### 3.3 What changed since AE-PLUGINS.md

| Item | AE-PLUGINS.md (11-28) | Now |
|---|---|---|
| Pin | EC pins kit `df49f49`, without D1 or M1 | The archive pins `85982bb` (API 3, DOC-CORE, masks), but the archive is frozen and the redesign restarts from `storytold/main`. |
| Counts "Can today 34 / Partly 58 / Cannot 8" | Measured against that pin | Not reproducible. Every row here is rated against the *proposed* engine, not a build. |
| Distribution (catalogue, public store, signing) | Assumed | Deferred. This design includes the local Plugins window and host-initiated file download. Rows that are marketplaces (Adobe Exchange) were dropped, and licence-server value (Animation Composer's online library) is marked excluded. |
| Upstream helpers | Not covered | Upstream gained a full external-helper protocol (§3.1). Its containment ideas are the native option's baseline. |
| Upstream automation | Not covered | MCP plus `engine.batch` exist upstream. Plugin commands should be agent-visible (section 5.6). |
| Gap codes | DOC-EC, MSK-EC, PERF, INV, C1, ML, OUT, BIG, PRM, GLY, TRN, NAT-Win, GEO, ARND, IO, TEXF, FILEP, GPUC, SRC4, CAT, SHOP, PROC, PAD, EXPF | Reused below with the same names. New in this lane: SEQ (ordered frame state), CHAIN (sub-effect graphs), RQ (render-queue operations), PWIN (plugin window) and REGION (region statistics and the param write-back button). |

## 4. Family to architecture map

| Family | Rows | Host seam (kit side, then EC adapter side) |
|---|---|---|
| raster | EC001, EC004-010, EC013-023, EC025, EC032, EC034-036, EC038, EC042-043, EC045-046, EC048-050, EC052, EC055, EC057-061, EC063, EC067 | Kit: `Effect::render` with CPU bands and GPU plans. EC: `RenderHost` answering layer, other-time, aux, scene and mask reads; the cache key comes from declared reads (`M:crates/render/src/cache.rs:764` `layer_key`). |
| timeline | EC011-012, EC047, EC051, EC073-074 | Other-time reads with correct stretched time (C1); key and tangent edits through DocOp. |
| graph | EC002-003, EC054 | PWIN node canvas plus CHAIN (a graph saved as typed instance data). |
| tool | EC024, EC026-027, EC037, EC064 | Viewer tools, background tasks over frames, long track data (BIG), mask and key writes in one undo. |
| scene | EC029, EC031, EC039-041, EC053, EC056, EC062 | `Scene` camera and lights, aux channels, GPU draw and instancing, a depth output for the comp's 3D, model files (FILEP), float textures (TEXF). |
| brush | EC028 | Pressure viewer tool plus per-frame stroke data. |
| audio | EC030 | Audio effect role (A1) and render-time audio (ARND). |
| vector, text | EC070-071, EC078, EC081-082 | DocOp on shapes, masks and text; glyph metrics (GLY); code-editor widget. |
| action, panel | EC033, EC044, EC075-077, EC099-100 | `CommandSpec` (menus, toolbar, shortcuts), `Invoke` with selection (I1e), catalogue read (CAT), panels. |
| automation, data, observer | EC065-066, EC069, EC072, EC079-080, EC085-098 | Document API, Invoke, timers, hooks (H1e), render-queue ops (RQ), FILEP data, app-owned headless jobs. |
| codec | EC068, EC083-084 | Exporter module (X1) fed rendered frames, with scoped `files.write`. |

## 5. Host and adapter changes

Paths are the proposed shapes, sized to the kit's rules: types first, one wire addition per capability, and the kit
validates while the app translates. Names are ours.

### 5.1 Effect declaration: one typed spec carries every read

The cache stays correct only if an effect declares what it reads. This is the rule that already walls off audio and
the document while rendering (AE-PLUGINS §6.3).

```rust
pub struct EffectSpec {
    pub id: EffectId,
    pub role: Role,
    pub params: Vec<ParamSpec>,
    pub reads: Reads,
    pub outputs: Vec<OutputSpec>,
    pub state: FrameState,
    pub growth: Growth,
}

pub enum Role { Filter, Generator, Transition { incoming: ParamId } }

pub struct Reads {
    pub other_times: TimeWindow,
    pub layers: Vec<ParamId>,
    pub scene: bool,
    pub aux: AuxSet,
    pub own_masks: MaskDetail,
    pub geometry: Vec<ParamId>,
    pub audio: Option<AudioWindow>,
}

pub enum FrameState { Stateless, Sequential { checkpoint_every: NonZeroU32, max_preroll: NonZeroU32 } }
pub enum Growth { None, Fixed(u32), PerFrame }
```

- `Role::Transition` replaces convention (T1). Completion is a host-owned param, and the host checks that 0 % is the
  identity in conformance (the same rule as `M:crates/effects/src/transition.rs`).
  - Rows: EC003, EC014, EC025, EC032.
- `Reads::aux` exposes `AuxChannels` (depth, object IDs, normals, Cryptomatte, named EXR channels) from
  `M:crates/effects/src/lib.rs` `EffectHost::aux`, keyed by source.
  - Rows: EC021, EC034, EC039, EC048, EC058, EC063.
- `Reads::geometry` (GEO) lets an effect read another layer's masks, shape paths or text outlines at render time. The
  read is keyed on those paths.
  - Rows: EC015, EC043, EC053.
- `FrameState::Sequential` (SEQ) is new. Sapphire Feedback (EC008) is documented to reinitialise "whenever any
  non-consecutive frame is processed" (vendor page). The host can do better:
  - It keeps state checkpoints per instance every N frames, keyed by `param_history`.
  - On random access it pre-rolls from the nearest checkpoint, bounded by `max_preroll`.
  - Render, preview and export therefore agree.
  - The state lives in the kit's cache with a memory budget (D-PERF P9). It is never stored in the project.
  - Rows: EC008, EC031, EC054.
- `Growth` replaces the fixed `MAX_PADDING` 4096 (`K:crates/plugin-sdk/src/wire.rs:1186`) with a budget-checked
  value. This is the PAD gap.
  - Rows: EC005, EC021, EC022, EC055.

### 5.2 Render context (C1 finished)

`RenderCx` gains `seed`, `shutter: Option<Shutter { angle, phase, samples }>`, `working_space: ColorSpaceId`,
`linear`, `float_depth`, `pixel_aspect`, `layer_span` and `comp_time`. EC fills these from `EffectEnv`
(`M:crates/effects/src/lib.rs` `EffectEnv`: `shutter`, `working_space`, `working_linear`, `layer_span`), which
already holds every field.

`Cx::source_at` must use comp time on stretched layers. This is the fix that sits on `wip/ae-cx`, and it is what
Retime (EC011), GetFrame (EC012), Twixtor (EC047) and FieldsKit (EC051) need.

### 5.3 Typed params, write-back and plugin windows

Params add `Choice { id }` saved by id, `Int`, `Hidden` (P1), and `File { extensions }` saved as a path plus digest
with a project-scoped read grant (FILEP, which fixes S1 to S3).

Controls events are new (REGION):

```rust
pub enum ControlEvent { Button(ControlId), Pick { at: Point, layer: Option<ParamId> } }
pub struct ControlReply { pub edits: Vec<ParamEdit>, pub label: String }
pub fn region_stats(&self, input: InputRef, rect: Rect, time: CompTime) -> Result<RegionStats, HostError>;
```

The host applies `edits` as one undo step named `label`. `region_stats` is a host kernel that returns mean, min, max
and a histogram. It is allowed in controls origin, not in render.
- Rows: EC009 Set Match Level, EC010 Set Hold Level, EC035 Primatte sampling, EC059 noise profile, EC063 Cryptomatte
  pick.

The plugin window (PWIN) is the shared UI's floating window owned by one effect instance. It can hold a viewer
showing the instance's output at the current frame (`Preview::render(params)`), a node canvas and a list editor.
- It runs on the UI thread through the kit painter and never blocks render.
- Edits batch into one undo on Apply. Cancel restores the original.
- Rows: EC002 to EC004, EC026, EC028, EC033, EC042, EC054.

### 5.4 Native and high-end rendering

**Wasmtime first.** Effects compile to Wasm with SIMD and run as CPU bands or as GPU plans through
`K:crates/plugin-wgpu`.

Rendering needs three additions:
- **GPUC.** `PlanData::Storage { size, keep: Option<StateKey> }`, a read/write storage buffer kept per instance like
  SEQ state. FFT convolution (Glare EC005, DefocusPrism EC021), PixelSort EC019 and GPU particles EC031 depend on it.
- **TEXF.** `upload_image` accepts RGBA16F and RGBA32F, with sides beyond 8192 (`K:crates/plugin-sdk/src/host.rs:136`)
  under the memory budget.
- **Depth output into comp 3D.** `OutputSpec { name, kind: Depth }` lets EC's Advanced 3D (`M:crates/gpu`)
  depth-composite a plugin's 3D render with other 3D layers, instead of stacking it flat.
  - Rows: EC041, EC053, EC056.

**Isolated native option.** `K:crates/plugin-helper` is a separate process with shared memory and no network
(namespace and seccomp on Linux, a deny-by-default profile on macOS). Windows still needs a named-pipe transport and a
job-object sandbox (NAT-Win).

From upstream's helper protocol it adopts:
- restart on the next render;
- a blocklist after 3 crashes, with explicit retry;
- a 30 s idle ping;
- nested callbacks with a depth cap;
- an exchange file that is unlinked after open;
- per-step timeouts.

It is for third-party *Craft* native plugins only: our own ABI, not OpenFX or AE binaries. Rows that need it:
EC047, EC050, EC059 (speed), EC062 (an adjacent renderer) and EC024 (ML) when the host inference service is absent.

**ML (N-ML).** `HostCall::Infer { model: ModelRef, inputs: Vec<Tensor> }`, with the model coming from the bundle or a
picked file (no network). It is allowed in task origin only and has a per-plugin memory budget. EC can answer it with
the candle stack it already ships (`M:crates/sam2`, `M:crates/segment`).

### 5.5 Document, undo and the render queue

Typed `DocRead`/`DocOp` already exist in the kit (`K:crates/plugin-sdk/src/doc.rs:236,338`). EC answers them by
turning one `DocEdit` into one `engine.batch` (`M:crates/engine/src/cmd/batch.rs:66`). That gives one `History` node
(`M:crates/engine/src/history.rs:27`) and rolls back on failure.

New operations:

```rust
pub enum DocOp {
    QueueRender { comp: CompRef, settings: RenderPresetId, output: OutputTarget },
    DuplicateComp { comp: CompRef, deep: bool },
    ReplaceFootage { item: ItemRef, file: FileGrant },
}
pub enum DocRead { Catalogue, RenderQueue, Selection }
```

- `OutputTarget` is a folder the user granted to the plugin, never a free path.
- `RenderEvent { job, progress, Done | Failed(msg) }` reaches panels and listeners.
- Rows: EC066, EC087, EC088, EC090 to EC094, EC096.

**Hooks (H1e).** Before save and before render, a hook gets a real read host. Upstream has no plugin hooks. The
archive already had a read-only host for hooks (`A:crates/plugin/src/hooks.rs` `ReadHost`, built on
`effectcraft_engine::plugin_hooks::PluginVeto`), which should be kept: it reads the project, renders frames and runs
read-only commands. A hook may veto with a message. Rows: EC095.

### 5.6 Invocation and automation

`Invoke { command, args, target: Selection, origin: Menu | Shortcut | Toolbar | Palette | Agent | Timer }` (I1e),
`Plugin::on(topic)` and `Plugin::every(ms ≥ 50)`. The minimum interval matches upstream script tasks
(`MIN_REPEAT_MS`).

Plugin commands marked `agent_visible` join the MCP tool catalogue (`M:crates/automation/src/tools.rs:94`). Their
access tier and consent come from the plugin's grants, so an agent can drive a plugin exactly as a user does. Agents
confined by `--automation-read-root` / `--automation-write-root` stay confined.

Rows: EC044, EC065, EC069, EC072 to EC081, EC085, EC086.

### 5.7 Thread, persistence, safety, performance and failure contracts

**Threads**
- Render runs on EC's render workers, with any number of instances under a live-instance cap and the memory budget.
- Controls, windows and panels run on the UI thread and must answer within a frame budget, or move the work to a
  task.
- Tasks run on a kit worker. Document writes are queued to the engine thread.
- SEQ state is single-writer per instance: one pre-roll at a time, and other renders wait or receive the previous
  frame's checkpoint.

**Persistence**
- Params live in the project as properties. Hidden blobs live in `PluginData`, with caps raised by B1 to 16 MiB per
  value and 256 MiB per plugin.
- SEQ and GPUC state, analysis caches and thumbnails go to the kit cache, never the project.
- A missing plugin keeps its params and data verbatim and renders a placeholder.

**Safety**
- No network (RULES 16).
- File reads only through FILEP grants or picked files. Writes only to granted output folders.
- `doc.write` is scoped by origin: `own layer`, `selection` or `project`, chosen at consent.
- The native option is opt-in per plugin, the same as upstream's helper scan.

**Performance**
- Declared reads keep caches valid. The GPU plan path is the default for raster rows.
- SEQ pre-roll is bounded.
- Thumbnails render in tasks at preview scale.

**Failure**
- A render error leaves the frame as it was and shows ⚠ on the effect, which matches upstream.
- A trap or budget overrun fails that frame only. Three native crashes block the plugin.
- A `DocEdit` failure rolls back the whole batch.
- An exporter failure deletes partial output.

## 6. Deep traces

**EC002 / EC003 Sapphire Effect and Transition builders.** The vendor describes these as combining "multiple Sapphire
effects" and loading "presets from any effect".

Mapping:
- The graph is plugin-internal. Every node is an effect of the same plugin package, so no cross-vendor calls are
  needed.
- Needs: PWIN canvas; the graph as a typed hidden blob (P1 hidden plus B1); `ParamLink` so chosen inner params appear
  as outer rows that can be keyframed and given expressions; one undo per Apply.

Hard part: an inner param exposed outside must keep its identity when the graph is edited, or projects lose their
keyframes. So `ParamLink` ids are stable UUIDs, not positions.

Optional extension: chaining EC *built-in* effects inside a plugin node (CHAIN, `Cx::run_effect(EffectRef, ParamSet,
Image)`). This needs a declared-read rule so the cache keys on the inner effect's version. It is deferred unless the
owner wants it.

**EC004 LensFlare + Flare Designer.**
- The hotspot and pivot are viewer handles (the existing `Effect::overlay`/`drag`).
- The flare can follow a comp light through `Reads::scene`.
- Flare Designer is a PWIN with its own preview viewer and an element list (a typed hidden param).
- "Ignore Atmosphere" per element is just data.
- Proof: the designer edits apply as one undo, and Cancel leaves the project byte-identical.

**EC008 Feedback.** SEQ is the whole problem. Proof that the host beats the vendor's own documented limitation:
render frames 10 to 20 in order, then jump to frame 15 from a cold cache. The result must be bit-equal, because
pre-roll from the checkpoint at frame 10 reproduces it.

**EC009 FlickerMatch / EC010 FlickerRemove.**
- A button samples a rect of the match layer (FlickerMatch) or of the source itself (FlickerRemove) at the current
  time, using `region_stats`.
- It writes `match_level` as one undo step.
- The render then reads the match layer's region mean at each frame. This is a declared `Reads::layers` entry, so the
  region mean comes from host statistics and is cached per frame.

**EC024 AI masking via Mocha.**
- A click in the viewer starts a task.
- The task runs `Infer` on frames of the layer (N-ML), tracks the shape and writes a Bézier mask with keys
  (`DocOp::SetMask`, M1e).
- The vendor's "Apply Mask before or after the effect" is a mask-placement choice for the effect, from the declared
  own-mask read.
- Without ML, the same plugin falls back to a native plugin in the helper.
- Without either, the effect refuses the action with a clear message and keeps rendering.

**EC031 Particular / EC054 Stardust (high-end particles).**
- Needs C1 shutter and seed, SEQ for simulation state across random access, GPUC to keep particles on the GPU, and
  instanced sprites from layers.
- EC's own `psim::ParticleSim` already does a CPU-oracle and GPU-accelerator split. Plugins should get the same rule:
  the CPU result is the reference, and the GPU path must match within a tolerance in conformance tests.

**EC041 Element 3D / EC062 OctaneRender (3D renderers).**
- Element-class rendering fits Wasm plus GPU plans: model files through FILEP, PBR on plan passes, float environment
  maps (TEXF) and a depth output into comp 3D.
- Octane-class progressive path tracing is an adjacent stress case. It belongs in the native helper with GPU access,
  cancel per sample pass and a deadline.
- Both prove the depth output: a plugin teapot must sit correctly between two EC Advanced 3D layers.

**EC069 Duik (rigging).**
- One command builds bones, IK controllers, parenting and expressions.
- That is one `DocEdit` holding about 40 ops, so it becomes one `engine.batch`, one `History` node, and a rollback
  leaves no orphan layers.
- It is invoked with the current selection (I1e).

**EC087 / EC088 Templater (data to versions).**
- A FILEP data param (CSV or JSON) feeds a loop: `DuplicateComp` per row, then `SetValue` on bound props, then
  `QueueRender`.
- The Bot watches a granted folder with `every(…)` and has no network sources.
- Headless runs go through the app CLI or MCP, the same jobs that upstream's `effectcraft-cli` and nexrender-style
  servers (EC089) drive.

**EC090 BG Renderer MAX.** Background rendering belongs to the app (PROC is not planned for plugins). A plugin panel
only shows `RenderEvent`s.

**EC095 PreFlight.** A before-render hook walks the project (missing footage, disabled effects, missing plugins) and
can veto with a report.

## 7. Creative extra uses the engine enables

- One FlickerMatch-style region sampler drives any param. For example, an audio-free "beat" from a strobe in
  footage, through `region_stats` plus an expression link.
- SEQ plus the cache yields deterministic datamosh and feedback that scrub correctly. Upstream built-ins and the
  vendor's own effects reset instead.
- Agent-visible plugin commands let an MCP agent run a rig builder or a Templater-style batch with the same
  one-undo guarantees as a user.
- Depth outputs let a plugin 3D render feed Lenscare-style DOF (EC058) in the same comp.

## 8. Proof scenarios (in the app, RULES 21)

| # | Scenario | Pass condition | Failure path checked |
|---|---|---|---|
| P1 | Glow-class Wasm effect (EC006) on a 4K float layer, GPU plan | Matches the CPU path within tolerance; plugin versus built-in time recorded | A GPU device that refuses falls back to CPU with no visible difference |
| P2 | Transition role (EC014) between two layers | 0 % equals the outgoing layer and 100 % the incoming one, bit-exact | A missing incoming layer renders the outgoing layer and shows ⚠ |
| P3 | Feedback with SEQ (EC008) | Cold jump to frame 15 equals the in-order render | Pre-roll over budget reports an error on the frame and does not hang |
| P4 | FlickerMatch button (EC009) | One undo step; undo restores the old level | Button pressed with no match layer: message, no edit |
| P5 | Flare designer PWIN (EC004) | Apply is one undo; Cancel leaves the project unchanged | Window closed mid-edit does not change the project |
| P6 | Rig builder (EC069), 40 ops | One History node; undo removes everything | An op failing at step 30 rolls back, with no orphan layer |
| P7 | Data versions (EC087), 5 rows | 5 comps queued and rendered to the granted folder | Writing outside the grant is refused; malformed CSV row is reported and nothing is half-made |
| P8 | Native denoise (EC050/EC059) in the helper | Same output as Wasm; speed ratio recorded | Helper killed mid-render: frame unchanged, ⚠, restart next render; three kills block it |
| P9 | File param security (FILEP) | Plugin reads only its own picked LUT after reopen | Plugin with `document.write` tries another path or a FIFO: refused, render not hung (S1 to S3) |
| P10 | 3D depth output (EC041) | Plugin object occludes correctly between two Advanced 3D layers | Missing model file: placeholder geometry and ⚠, project still saves |
| P11 | Agent drives a plugin command over MCP (EC077-class) | Same result and undo as the menu | Agent confined to read roots cannot trigger a write command |

## 9. Gaps and limits

- **Out of scope by rule or owner:**
  - Network: live links (Overlord EC071's live mode), cloud libraries, farm managers (EC097).
  - Marketplace and licence servers.
  - Loading AE, OpenFX or other third-party binaries or scripts as plugins.
  - Proprietary scene formats.
- **Not designed before this file:** SEQ, CHAIN, REGION, PWIN, RQ, and the depth output into comp 3D. Also GEO, GLY,
  TEXF, FILEP, GPUC, ML, NAT on Windows, ARND and EXPF, all from AE-PLUGINS §3a.
- **Owner decisions still open** (D-SUITE §4):
  - The scripting split and TCP socket (decision 8). This decides whether upstream's ExtendScript-style scripts stay
    an app feature beside kit plugins.
  - Whether CHAIN may call built-in effects.
- **Limitations of this research:**
  - No code was run.
  - aescripts and helpx sources were confirmed by search result, not by direct fetch.
  - Sapphire behaviour is described only from Boris FX's public manual pages.
  - Row "needs" are proposals against the current kit, not measured gaps.
