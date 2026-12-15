# D01 · Where output comes from today

**15 December 2026 · current heads, read-only.** EffectCraft `212e73e0a0af` (old pin `c365cc90aa69`, 18 commits
on). PhotoCraft `f488dbacd4bb` (old pin `6f2c920b2f23`, 5,219 commits on). FilmCraft `9a5b06ca4b9f` is task S1 and
lands in its own section. Every row is an observation at that head unless marked inference. No app ran. Back to
the [queue](QUEUE.md) and the [baseline](BASELINE.md).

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

## Disputed assumptions so far

1. **"The hosts have no plugin system worth keeping."** Wrong for the slot shape. EffectCraft's "a plug-in is an
   ordinary effect spec" and PhotoCraft's "a plug-in run is a smart filter command" are the two native binding
   points. The new adapters should bind there and replace what is behind them.
2. **"Wasmtime replaces Wasmtime-like cost."** Both hosts run an interpreter today. Any honest speed comparison
   for the old route is against wasmi, and for the goal it is against native effects.
3. **"A missing plug-in is the hard case."** Both hosts already warn or keep records for a missing one. The
   quiet case is a plug-in that is present and fails.
