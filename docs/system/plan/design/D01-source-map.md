# D01 · Where output comes from today

**15 December 2026 · current heads, read-only.** EffectCraft `212e73e0a0af` (old pin `c365cc90aa69`, 18 commits
on). PhotoCraft `f488dbacd4bb` (old pin `6f2c920b2f23`, 5,219 commits on). FilmCraft `9a5b06ca4b9f` (old pin
`05825bc05f5a`), traced by Sol 6.2 High in task S1 and condensed here by Fable. Every row is an observation at
that head unless marked inference or proposal. No app ran and no pixels were measured. Back to the
[queue](QUEUE.md) and the [baseline](BASELINE.md).

## EffectCraft

### The plug-in surfaces that exist on clean main

| Surface | Where | Observed behaviour | For the new adapter |
|---|---|---|---|
| Wasm loader | `crates/plugin/src/{lib,wasm}.rs` | wasmi 2 interpreter. No imports allowed. Fuel 50,000,000 plus 20,000 per pixel. 1 GiB memory cap. The module is **executed at load** to read its manifest (`ec_api_version`, `ec_manifest_ptr`). Instances pooled per plug-in | Remove. Its load-time execution breaks "install never runs code" |
| Native effect trait | `crates/effects/src/plugin.rs`: `EffectPlugin`, `PluginHost`, `register_plugin`, `run_slot` | A registered plug-in becomes an ordinary `EffectSpec` (`gpu: false`, `float: true`), so inspector, keys, expressions and scripting need nothing new. 1,024 process-wide static slots, leaked specs, **no unregister**. `PluginHost` gives the input at another layer time, another layer by parameter, parameters at another time, key times, frame range and a stable instance key | Keep the idea (an entry is an ordinary effect). Replace the static slot table with a session-owned registry that can unload |
| External helpers | `crates/helper-host/src/lib.rs` | Child processes register effects through the same trait and exchange frames through a shared file. A crashing helper is restarted, a repeat offender is blocklisted | A host feature. Not a guest tier of the new SDK. Decide separately whether it stays |
| Loader hooks | `crates/host/src/lib.rs:111`, `crates/engine/src/lib.rs:224` (`plugin_loader`, `plugin_previewer`), `crates/engine/src/cmd/effect.rs`, `crates/engine/src/system/library.rs` | The engine holds two function pointers. The Plug-in Library installs, previews and lists through them | The seam the adapter replaces. Preview must not run unapproved code |

### Failure is quiet

`run_slot` (`crates/effects/src/plugin.rs:706`) returns the **unchanged input** when a plug-in fails, logs once, and
stores the error under the plug-in id. A later success from any placement clears it. So the error is per plug-in,
not per placement, and a frame with a failed effect is a plausible frame. Whether the export path consults the
stored error was not traced (open, EC-Q1).

### What moved since the old pin

Six of 42 seam files changed. All 18 commits are GPU residency and multi-view work, not plug-in work.

| Seam | Change | Behaviour changed for a plug-in? |
|---|---|---|
| E-10, E-27 `crates/render/src/pipeline.rs` | `FootagePicture` now carries an optional colour conversion, so converted footage can stay shared | No. A plug-in still sees the converted buffer |
| E-12 `crates/gpu/src/{walk,effects}.rs` | `GpuFx::require_resident`: a speculative GPU run of the stack now **declines as a whole** when any step needs the CPU, and restarts on the CPU buffer. A sampled small Gaussian moved to the GPU | Yes for cost. A `gpu: false` effect anywhere in a stack sends the whole stack to the CPU. A plug-in pass that could stay on the device would avoid that |
| E-11, E-29 `crates/render/src/cache.rs` | Costly layers are retained across repeated cache scans (81 lines added) | Identity unchanged. Retention means a stale plug-in result can live longer (inference). The key still has no grant or package generation |
| E-13 `crates/ui-egui/src/frames.rs` | Every pane of a 2- or 4-view layout renders, side panes in the background | More concurrent renders of one placement. Instances must be safe to run in parallel |

## PhotoCraft

### The plug-in surfaces that exist on clean main

| Surface | Where | Observed behaviour | For the new adapter |
|---|---|---|---|
| Wasm host | `crates/plugins/src/{runtime,apply,manifest,registry}.rs` | wasmi 2 interpreter. No imports. Fuel in 20,000,000 slices with a 60 s wall clock per run. 512 MiB per instance, 2 GiB per run. A fresh instance per 4 MiB band. Pixels are `f32` in the document's colour model with a format word (depth, alpha flag, colour mode). Selection blend and edge clamp are done by the host. Process-wide registry with a revision counter | Remove the runtime. Keep the banding, selection blend and format word as host behaviour the adapter must match |
| Commands | `crates/engine-core/src/cmd/plugin_cmds.rs`: `plugin.run`, `plugin.install`, `plugin.list`, `plugin.remove`, `plugin.reload`, preference folder sync | `plugin.run` works on a pixel layer, a targeted channel, or a smart object. On a smart object it is saved as a smart filter with command id `plugin.run` and re-run on re-render | The destructive route and the live route already share one entry point. Old documents carry `plugin.run` records and need a safe read path |
| Menu | `crates/ui-egui/src/menus/plugin_ui.rs` | Lists the registry and runs through the session | Replace with the kit's generated entries |

### Failure is quiet here too

`apply_to_surface` (`plugin_cmds.rs:164`) returns `None` when the plug-in is missing **or fails**
(`plugin.apply(..).ok()`). `apply_smart_filter` (`smart_cmds/rendering.rs:242`) then keeps the input pixels
(`None => cur.clone()`). A missing filter is reported through `unapplied_filters` and
`unapplied_filter_warning`. A filter that is installed but fails at render time is not (inference from the two
call sites; open, PC-Q1).

### What moved since the old pin

Eighteen of 28 seam files changed. Read so far: PC-01, PC-04, PC-06. The rest is queued for an adapter
investigator.

| Seam | Change | Behaviour changed for a plug-in? |
|---|---|---|
| PC-01 `smart_cmds/rendering.rs` | New `with_source_context` carries the document path and a render authorization into previews. `apply_smart_filter` first calls `jobs::authorize_render_command`. New `unapplied_filter_warning` text. Stack cache keys gained depth and decode path | Yes, usefully. PhotoCraft now has a native authorization check on the smart-filter render path and a `JobCtx` cancel check. The adapter can sit behind the same gate instead of adding one |
| PC-04 `session/execute.rs` | More per-command preconditions, and `registry::hooks().admit` runs on every command | Yes. An admit hook list is the native place to refuse a plug-in command whose grant was revoked |
| PC-06 `format/manifest.rs` | Three new optional fields, all `serde(default)` and skipped when empty | No. Same pattern an unknown-record field would use |
| PC-03, 05, 08, 13, 27 and nine more | Not read yet | Queued |

## FilmCraft

From task S1. Paths are relative to `plugins-filmcraft`. S1 reproduced 31 changed primary seam references out of
46. One old supplementary blob (`export/src/registry.rs` at the old pin) was missing from the local object
stores; its current source and history were readable.

**In one line.** FilmCraft exports a fresh render of the sequence snapshot through its own full-resolution source
provider. Program playback can instead show a decoded render preview. The Source monitor and ordinary media
thumbnails work on the source item, so they never see a clip's effect stack.

### There is no executing plug-in surface

No guest runtime is linked. Preferences keep a Plugins row and an unwired `PluginPrefs::developer_mode`
(`crates/engine/src/settings/schema.rs:578`). The project file can carry an effect id string it does not know,
as inert data.

### Edit to output

| Output | Route at `9a5b06ca4b9f` |
|---|---|
| Edit to working picture | `effects.apply` appends an `EffectInstance` through `Session::edit_sequence` (`crates/engine/src/commands.rs:3855`). A `TrackItem` names an occurrence by `ClipId` and its source by `ItemId`. `source_time_at` gives media time and `effect_time_at` gives key time, which can advance during a hold (`crates/project/src/track.rs:194`). `item_layer_ex` (`crates/render/src/lib.rs:598`) takes a decoded, colour-managed picture, applies the ordered native stack through `mask::apply_effect`, then opacity masks, Motion and reframe, then opacity and blend. `seq_canvas` composites tracks |
| Program viewer and playback | `monitor::prepare_picture` picks `Target::Sequence`, `SequencePlan` or `SequenceLive` (`crates/ui-egui/src/panels/monitor.rs:62`). Workers call `try_monitor_rgba8` for CPU pictures and `plan_frame` for `FramePlan::{Layers, Composite, Image}` (`crates/ui-egui/src/frames.rs:1629`, `crates/render/src/plan.rs:527`). `push_item` can sample source textures directly, build a native `LayerFx`, or materialise a CPU layer |
| Source monitor, thumbnails, scopes | `Target::Item` → `render_item`: source scope, no occurrence effects. Multicam angle thumbnails render an angle track and can include its effects. SDR scopes read cached Program RGBA8. PQ scopes do a separate working-space render (`crates/ui-egui/src/panels/scopes.rs:82`) |
| Render previews and proxies | `previews::render` writes full-resolution SDR ProRes segments and `PreviewStore::frame` serves them by content hash **before** live planning (`crates/engine/src/previews.rs:530,638`). A proxy is made from a synthetic sequence of the media item, without the occurrence stack, and `PoolProvider::source` substitutes it upstream of the live clip effects (`crates/engine/src/proxies.rs:141`, `crates/engine/src/media_pool.rs:1189`) |
| Direct, quick, queue and web export | All converge on `spawn_export` with `full_res_provider().own_sources().recording()` (`crates/engine/src/export_tools.rs:545,1095`). Queue items keep the project as it was when queued. GIF and numbered pictures go through `Pipeline` (`crates/export/src/run.rs:130`). Program Export Frame and CLI `render` are separate still routes (`crates/engine/src/keyboard.rs:624`) |
| Render to encoder to decoded file | `Pipeline::frame` (`crates/export/src/pipeline.rs:288`) maps the output index through the output rate. **Eligible opaque SDR 8-bit frames can return GPU `render_rgba8` bytes early and skip `finish`.** Other routes feed `finish` for placement, overlays, conversion, alpha and limiter. `Exporter::encode` hands frames to the chosen `VideoEncoder` (`crates/export/src/job.rs:580`) |

### What moved since the old pin

| Seam | Verdict |
|---|---|
| F-11 | Stack and mask order kept. New cancel-aware `try_monitor_rgba8`, timed transition dispatch. `effects::curve_param` now reads a keyed value and one native effect changed its weighting, so **native pixels can differ** although the seam is stable |
| F-12 | Behavioural. Device-resident NV12 decode on eligible paths, with a CPU re-decode after failed readback (`crates/render/src/plan.rs:604`, `crates/gpu/src/lib.rs:639`) |
| F-16 | Unchanged apart from NV12 eligibility. **The guest boundary belongs on working premultiplied pixels before display conversion** |
| F-27 | Capability initialisation only. `Pipeline::frame` and `finish` unchanged |
| F-28 | Behavioural for audio alignment (fractional starts) and reporting (actual encoder id). Picture order unchanged |
| F-01 | Preferences v3 migration and new session identity fields. Preference round-trips leave project bytes alone. **An older reader can drop a new optional placement field on resave** |
| F-42 | Import now reports offline video for an audio-capable link. Old FCP7 and OTIO files were removed. XML gained sign normalisation for selected native effects |

### Where an effect can be lost, bypassed or doubled

1. **Stack admission.** CPU and GPU both filter through native `def()`. An unknown id disappears before dispatch. Plain-media and graphic shortcuts on the CPU, and empty-chain, tight-graphic, nest and multicam shortcuts on the GPU, can bypass a stored placement. `RenderOptions.effects = false` is an intentional analysis bypass.
2. **Transitions and nests.** The CPU path renders both endpoints with effects, Motion and opacity and calls `apply_timed`. The GPU path uses isolated inputs for some transitions and **opacity shortcuts for dissolves and dips, which differ from a two-input mix when the outgoing side has partial alpha**. An unknown transition id falls back to a native mix. A plug-in transition needs precedence over that fallback and one owner for reversal.
3. **Cached and baked pictures.** `FrameKey` has target, frame, size, revision and draft. The preview hash serialises the clip after clearing its identity. Neither can see a changed plug-in generation or a dependency outside the native snapshot. A baked picture attached as a proxy while its live placement stays would apply the effect twice.
4. **Output boundaries.** The direct GPU RGBA8 branch skips `finish`. A GPU renderer can return an already CPU-rendered image that the pipeline counts as a GPU frame. Device fallback and two-pass encoding can evaluate a frame more than once. Caption sidecars are written before the movie job.
5. **Interchange (F-42).** XML, EDL and OTIO export can drop or substitute a placement in the delivered edit while the open project stays intact. `file.exportSelectionProject` writes a native project subset and needs the dependency closure of selected placements.

### Smallest host change (S1 proposal)

Add a versioned placement payload to the existing `EffectInstance` (`crates/project/src/effect.rs`) with distinct
clip-raster and video-transition variants. Keep `TrackItem.effects` order and `Transition.effect` ownership
(`crates/project/src/track.rs`). Dispatch the unary slot in `item_layer_ex` before Motion and the binary slot in
`seq_canvas` after the endpoints exist. In `crates/render/src/plan.rs`, detect bindings **before** native
filtering and shortcut selection, materialise a CPU clip layer for the GPU compositor, and force a full CPU frame
for the first typed transition. Unsupported bindings show a marked preview and fail delivery preflight.

### Deciding fixture (S1 proposal)

Extend PR071's 25 fps plate. Baked frames 0 to 2, live frames 3 to 5 at strengths 0.25, 0.50, 0.25, source
handles, and an asymmetric two-input wipe across frames 6 and 7 with distinguishable endpoint marks and partial
alpha. Require the halo anchor on the live frames, full-plane agreement with the reference, and input and output
plane hashes tied to the **accepted encoder input**. Raw substitution fails the baked half. A live bypass fails
the live half. A double application fails the plane comparison. Reversing the transition swaps the regions. A
native Gaussian Blur on the same occurrence is the control: if its halo also disappears the consumer bypassed the
whole stack, and if only the typed halo disappears the fault is binding or dispatch.

### Highest remaining risk

The direct-byte GPU writer can encode a bypassed plane and still report GPU use. Force three receipted routes
from one fixture (CPU, ProRes 4444 GPU composition with float handoff, eligible opaque SDR 8-bit direct bytes),
then repeat after warming a render preview and toggling the proxy.

### Remaining changed references by adapter risk

First: F-04 and F-14 (parameter compatibility, timed transitions), F-05, F-06, F-07, F-31 (history and render
revisions, recovery, typed load repair), F-23 and F-34 (playback scheduling, cache identity), F-25, F-36, F-39
(media generations, slates, copy and transcode identity), F-26 and F-43 (export failure, renderer wiring). Next:
F-02, F-20, F-35, F-22, F-46, F-30, F-40. Later: F-17, F-33, F-41, F-44.

## Disputed assumptions so far

1. **"The hosts have no plugin system worth keeping."** Wrong for the slot shape. EffectCraft's "a plug-in is an
   ordinary effect spec" and PhotoCraft's "a plug-in run is a smart filter command" are the two native binding
   points. The new adapters should bind there and replace what is behind them.
2. **"Wasmtime replaces Wasmtime-like cost."** Both hosts run an interpreter today. Any honest speed comparison
   for the old route is against wasmi, and for the goal it is against native effects.
3. **"A missing plug-in is the hard case."** Both hosts already warn or keep records for a missing one. The
   quiet case is a plug-in that is present and fails.
4. **"Preview and export run the same path."** Not in FilmCraft. Render previews, proxies, the direct-byte GPU
   branch and source-scope thumbnails are four separate consumers. Each needs its own row in the adapter's
   output table, and three of them can show or write a plausible frame without the effect.
5. **"One slot per host."** EffectCraft's slot is the effect spec, PhotoCraft's is the smart-filter command,
   FilmCraft's is the `EffectInstance` on a clip plus `Transition.effect`. Three native shapes, one kit contract.
