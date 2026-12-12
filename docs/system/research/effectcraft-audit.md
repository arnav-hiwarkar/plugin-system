# EffectCraft adapter audit

**Decision for the next host** — Keep the effect planner, typed document batches and host-painted panels. Move the call machinery out of the app. The decisive seams are the shared renderer registry, native undo transaction and workspace identity. See `crates/render/src/pipeline.rs:915-940`, `crates/engine/src/cmd/batch.rs:130` and `crates/ui-egui/src/dock.rs:212-218` plus the traces below.

## Scope and evidence

- Unprefixed paths refer to plugins-effectcraft at `archive/pre-redesign-20261212`, commit `fd39adc293340429a4c176f92d5149ff43e3ce28`.
- B/ denotes EffectCraft `archive/main-20261212`, commit `143a8357dac34f965a5a6f594d8b3be80cb14069`, also the merge base. Use B for deleted files.
- U/ denotes the checked-out EffectCraft snapshot `c365cc90aa69966e73eee78e0e95263078dd5b40`. It is distinct from B.
- K/ denotes plugins-craft-extensions at `archive/pre-redesign-20261212`, commit `68bd8c3e27f517fb432c9d9da2d6b9fc75b38d95`.
- The app pins `85982bbafa479eb0733e019fcd71c276dabb961c` at `Cargo.toml:64-73`. Comparing that pin to K changes only `K/.config/nextest.toml:1` and `K/.github/workflows/run-gate.yml:1`.
- To shorten citations, P/ expands to `crates/plugin/src/`, E/ to `crates/engine/src/`, R/ to `crates/render/src/`, UI/ to `crates/ui-egui/src/`.
- H/ expands to `K/crates/plugin-host/src/` and S/ to `K/crates/plugin-sdk/src/`. Paths inside plugin rows are relative to the package named there.
- Reproduce a citation with `git -C plugins-effectcraft show archive/pre-redesign-20261212:crates/plugin/src/effects.rs | cat -n` and substitute ref, repo and path as needed.
- Static audit only. All runtime outcomes, performance, packaging, native isolation, build health and tests remain unverified. Test citations identify intended checks.
- Measured counts come from Git trees and diffs. File anchors locate the evidence. Counts cover entire files or diffs, even where one anchor is given.
- Recommendations and friction assessments are design judgments. No external ecosystem equivalence is inferred.

## Cost outside the adapter

`git -C plugins-effectcraft diff --numstat archive/main-20261212...archive/pre-redesign-20261212 -- . ':!crates/plugin' ':!plugins'` gives the ledger at the end. Every row belongs to one area. Cases, fixtures and unrelated work stay in their owning area unless separated below. This is branch cost. A signing pin, nightly profile correction and entire roadmap change are poor measures of adapter work (`.github/nightly-signing-policy.json:7`, `apps/effectcraft/src/profile_root.rs:163`, `ROADMAP.md:1`).

| # | Area | Files | Added | Removed | Net |
|---|---|---:|---:|---:|---:|
| 1 | Build and CI | 14 | 1519 | 296 | 1223 |
| 2 | App entry points | 13 | 484 | 69 | 415 |
| 3 | GPU benchmark | 1 | 50 | 0 | 50 |
| 4 | Interchange and automation | 9 | 83 | 62 | 21 |
| 5 | Effects and color | 59 | 1465 | 1150 | 315 |
| 6 | Engine jobs and analysis | 10 | 121 | 24 | 97 |
| 7 | Engine commands and transactions | 45 | 648 | 429 | 219 |
| 8 | Document protocol | 2 | 1538 | 0 | 1538 |
| 9 | Session and menus | 8 | 438 | 88 | 350 |
| 10 | References, hooks and export | 7 | 931 | 9 | 922 |
| 11 | Session, settings and legacy library | 13 | 257 | 1486 | -1229 |
| 12 | Engine tests | 16 | 1722 | 46 | 1676 |
| 13 | Export pipeline | 6 | 14 | 8 | 6 |
| 14 | Expressions | 5 | 101 | 21 | 80 |
| 15 | GPU execution | 13 | 674 | 769 | -95 |
| 16 | GPU checks | 20 | 926 | 50 | 876 |
| 17 | GPU residency | 2 | 23 | 12 | 11 |
| 18 | Helpers and platform host | 14 | 57 | 2431 | -2374 |
| 19 | Keyframes, Lottie and media | 5 | 62 | 30 | 32 |
| 20 | Helper executable | 2 | 20 | 0 | 20 |
| 21 | Project and persistence | 12 | 244 | 69 | 175 |
| 22 | Raster primitives | 3 | 105 | 30 | 75 |
| 23 | Renderer and caches | 15 | 1025 | 250 | 775 |
| 24 | Render checks and light data | 22 | 767 | 159 | 608 |
| 25 | Script bridge | 3 | 97 | 5 | 92 |
| 26 | UI, frames and dock | 28 | 1549 | 321 | 1228 |
| 27 | Menus and shortcuts | 10 | 655 | 93 | 562 |
| 28 | Controls and panels | 15 | 775 | 204 | 571 |
| 29 | Manager, tools and panel runtime | 12 | 3699 | 0 | 3699 |
| 30 | Viewer and other panels | 16 | 471 | 395 | 76 |
| 31 | Workspace and widgets | 6 | 271 | 28 | 243 |
| 32 | UI fixtures and integration checks | 21 | 728 | 24 | 704 |
| 33 | Documentation | 26 | 5722 | 844 | 4878 |
| 34 | Retired examples | 9 | 0 | 406 | -406 |
| 35 | Packaging | 23 | 310 | 34 | 276 |
| 36 | Developer tools | 13 | 1080 | 7 | 1073 |
| | **Outside total** | **498** | **28631** | **9849** | **18782** |

- UI areas 26–32 sum to 108 files, +8,148 / −1,065. Engine areas 6–12 sum to 101 files, +5,655 / −2,082. See ledger.
- A narrower estimate uses only `apps/**/*.rs` and `crates/**/*.rs`, excluding `crates/plugin`, `**/tests/**`, `**/tests.rs`, `**/*_tests.rs` and `**/examples/**`. That filter leaves 258 files, +11,116 / −5,887. It includes inline tests and legacy deletions. It misses shaders, dependency changes and distribution.
- Separately `git diff --shortstat B...A -- crates/plugin` gives 54 files, +12,100 / −985 including fixtures. A here means the unprefixed archive.
- The adapter source below totals 4,357 Rust lines plus 494 policy rows. The document projection alone adds 1,538 lines elsewhere (`E/docs.rs:1-749`, `E/docs/edit.rs:1-789`).
- The old adapter already occupied the crate name. Its Wasm and test files disappeared (`B/crates/plugin/src/wasm.rs:1-368`, `B/crates/plugin/src/tests.rs:1-488`).

## Adapter anatomy

Each number is the physical file length at A. Includes blank lines and inline tests.

| Source | Lines | Contract and work |
|---|---:|---|
| `P/lib.rs:1-23` | 23 | Module boundary. Reexports kit UI, pixels, task state and app handles. |
| `P/manage.rs:47-141,221-247,428-456,591-625` | 638 | Ec implements Offer, RasterRegistry and AppAdapter. Plugins implements the engine's PluginSide. It attaches shared or private stores, safe mode, lifecycle, command forwarding and recovery. |
| `P/effects.rs:31-82,186-237,559-713,973-1148` | 1148 | Engine implements Offer. Placed implements ParamValues. RenderHost and HeldRender both implement CoreHost, RasterHost, TimeReadsHost, SceneHost and RasterCallHost. |
| `P/gate.rs:75-116,249-343,379-435,462-545` | 554 | SessionHost implements UndoGroup, CoreHost, TimeReadsHost, DocHost and CoreCallHost. It binds a loaded plugin, mutable session, schema and bounded media jobs. |
| `P/gate/census.tsv:1-494` | 494 | AccessTable input. 333 document writes, 35 reads, 91 refused, 33 writes and two reads with both file permissions. These are rows including wildcards. |
| `P/panels.rs:142-224,298-426,471-492,555-597,701-718,1110-1185` | 1218 | Remote implements CoreHost, TimeReadsHost, RasterHost, SceneHost, DocHost, CoreCallHost and RasterCallHost. Posted implements Queued. Also gestures, event diffs and reply ownership. |
| `P/forms.rs:11-58` | 58 | Pending defaults and answer tickets keyed to a project close token. Discards closed requests. Validates submitted values. |
| `P/hooks.rs:15-45,107-165` | 192 | ReadHost implements CoreHost, TimeReadsHost and CoreCallHost. Maps five lifecycle events, collects vetoes and logs failures. |
| `P/viewer.rs:18-68,136-236` | 236 | Extends Panels. Caps overlays, checks continued drags, converts coordinates, dispatches tools and retires overlays. |
| `P/presets.rs:11-75` | 75 | SuitePresets implements engine UserPresets. Resolves owner, converts values and protects bundled names from deletion. |
| `P/data_only.rs:8-35,60-127` | 127 | Checks contributed presets against app types and LUT file boundaries. Registers and removes by owner. 256 MiB LUT limit. |
| `P/locale.rs:6-44` | 44 | Converts language tags. A changed locale triggers plugin.reload. |
| `P/stamp.rs:4-21,27-44` | 44 | Recursively combines path, length and mtime. Silently skips failed metadata. Includes a large-directory regression case. |

### Where the kit ran out
- Runtime wiring knows both the engine's PluginSide and the concrete Plugins object. Recovery requires an Any downcast at `P/manage.rs:361-363,623-625` and `E/plugin_hooks.rs:40-55`.
- The registry claims every parameter kind. The actual conversion omits generic layer and mask writes and stores curves as text (`P/manage.rs:85-88`, `P/effects.rs:165-167,189-200`).
- The app implements many refusals on the render lane, then repeats interfaces on a held snapshot. HeldRender rebuilds a renderer to borrow a context for each access (`P/effects.rs:578-612,984-1004,1008-1148`).
- File confinement imports the automation package. The app resolves indirect paths through project.summary and renderQueue.list. Both file permissions in the manifest widen roots (`P/gate.rs:139-152,234-246`).
- The generic AccessTable.access ignores parameters (`K/crates/plugin-adapter/src/access.rs:101-110`). The adapter looks up property types, clipboard contents, substitutions and earlier batch shape changes (`P/gate.rs:154-217,219-232`).
- The census test checks coverage. It cannot establish that the classification matches every parameter combination (`P/gate.rs:548-554,86-116`).
- Frame requests cap a side at 16,384 and bytes at 1 GiB. Audio has a separate sample-rate interval and frame bound (`P/gate.rs:27-31,451-465,524-544`).
- UI input, snapshot identity and history surgery live together. Subsequent command writes can be refused after an intervening edit. Previous successful calls are already visible (`P/panels.rs:153-193,210-220`).
- Store refresh upgrades live effects. It logs lost animation and toasts retained data. Treat loss as a migration outcome requiring a user-visible decision (`P/manage.rs:239-246`).
- The command route toggles plugin_writes. This skips the enabled-state test while still refusing button writes (`P/gate.rs:368-375`, `E/cmd/prop.rs:74-92`). Model these rights explicitly.
- A private store cannot open the shared manager. Development activation accepts manifest grants. A private probe therefore cannot establish consent behavior (`UI/panels/plugin_store.rs:28-29`, `H/lifecycle.rs:376-396`).

### Persistence and lifecycle
- Project records include owner information and plugin data. Engine conversion duplicates kit reference records (`crates/project/src/lib.rs:75-105`, `crates/project/src/plugin_data.rs:1-41`, `E/plugin_refs.rs:25-51`).
- Serialization recomputes owner references and reads referenced files. It clones the project only if those records change (`E/cmd/file.rs:134-147`).
- On open, report installed differences, search the project folder for moved files and notify plugins (`E/cmd/file.rs:48-73,113-120`, `E/plugin_refs.rs:53-78,179-264`).
- Render refusal lists missing effects and names explicit overrides. A changed version on open and a missing effect at export are different checks (`E/plugin_refs.rs:53-78,111-150`).
- A save veto becomes a warning. Export can be refused. Open, close and render notifications have separate paths (`E/plugin_hooks.rs:90-152,170-189`).
- A hook error logs and contributes no veto. A broken access table skips the hook round (`P/hooks.rs:147-165`). Never treat advisory plugins as enforcement.
- Plugin management is protected separately from plugin-origin command policy. Script runs cannot invoke the listed management commands (`E/cmd/plugin.rs:6-33`).
- Saving calls guarded.save and displays objections. Timeline export preflights both destination and planned movies. The queue reports rendered paths (`E/cmd/file.rs:151-158`, `E/cmd/timeline.rs:211-214`, `E/render_queue.rs:675,823`).
- The adapter serializes representable values for migration, removes dropped keys and rejects incompatible replacements (`P/effects.rs:301-313`). Keep the unmodified original until conversion succeeds.

### Remaining crate files
All paths here are under `crates/plugin/`. The integration root at `tests/it/main.rs:1-55` declares the suites and builds a private probe session.
- `Cargo.toml:12-36` links host, adapter, store, market, automation and engine. `examples/gpu_bench.rs:1-12` brings the fixture builder into a renderer benchmark.
- `tests/support/build_plugin.rs:6-10` builds guests. `tests/support/native_helper.rs:4-29` stages the helper. `tests/support/process_dir.rs:11-36` allocates process scratch.
- `tests/fixtures/doc-probe/src/lib.rs:1-10` exercises typed motion. `tests/fixtures/native-lanes-probe/src/lib.rs:4-18` contributes an overlay and tool. See `tests/fixtures/doc-probe/Cargo.toml:1`, `tests/fixtures/doc-probe/Cargo.lock:1`, `tests/fixtures/native-lanes-probe/Cargo.toml:1` and `tests/fixtures/native-lanes-probe/Cargo.lock:1`.
- `tests/it/aux.rs:1`, `controls.rs:1`, `params.rs:1`, `state.rs:1`, `data.rs:1` and `data_only.rs:1` cover channels, controls, conversion, state and contributed data.
- `tests/it/docs.rs:1`, `gate.rs:1`, `hooks.rs:1`, `trust.rs:1` and `media.rs:1` cover document, policy, lifecycle, trust and media boundaries.
- `tests/it/panels.rs:1`, `viewer.rs:1` and `conformance.rs:1` cover interaction and protocol behavior.
- `tests/it/forge.rs:1`, `gpu.rs:1`, `lumen.rs:1`, `reference.rs:1` and `render.rs:1` cover execution and examples. Bare filenames in these four bullets share the first directory.
- Historical artifacts have no source line numbers. See `tests/it/legacy/legacy.rs:1`, `tests/it/legacy/legacy.toml:1` and the provenance entries for `legacy.wasm`, `probe-before-regions.wasm` and `lumen-glow-before-host-kernels.wasm` in `ATTRIBUTION.md:71-72,96`.

## Frame trace — Halo on one visible 2D layer

Assume a full-width uncached frame, no adjustment, no styles and no occluding layer. Follow CPU composition with an optional accelerated effect chain. The other branches below are explicitly labeled. Halo itself has no OBJ input (`plugins/halo/src/lib.rs:14-53`, `plugins/forge-3d/src/lib.rs:49-60`).

1. Installation supplies the session's Effects Arc. Ec registers each contribution. The adapter builds a qualified ID and captures loaded handles in render, plan, margin and migration closures (`P/manage.rs:85-96,428-440`, `P/effects.rs:24-26,37-82`).
2. effect.apply looks up the descriptor and instantiates a property group per target (`E/cmd/effect.rs:11-39`). Session.render builds a renderer over project, footage, registry, expressions, cache and accelerator and calls comp_frame (`E/session/render.rs:9-22`).
3. The frame path tries the active accelerator when eligible. Ordinary CPU composition may still accelerate individual runs. Scoped fallback removes the accelerator (`R/pipeline.rs:614-668`).
4. comp_frame_cpu builds the canvas, checks the static frame key and records file reads around finish_frame. A hit can bypass the whole effect (`R/pipeline.rs:681-758`).
5. finish_frame calls draw_comp. It can reuse a static bottom portion. draw_layers directs an ordinary uncollapsed layer to draw_layer (`R/pipeline.rs:786-858`).
6. draw_layer asks styled for content. content_buf_timed checks the whole key and possibly a shown-region key. It avoids keeping a partial footage read as the whole layer (`R/layers.rs:431-447,50-55`, `R/pipeline.rs:1669-1702`).
7. layer_cache_key passes raster scale, draft and motion blur. The key includes dependencies, plugin layer data, values, time when relevant, scene when needed and effect revisions (`R/pipeline.rs:915-918`, `R/cache.rs:954-960,1011-1023,1034-1089`).
8. A revision mixes the loaded revision with a rotated stamp. The stamp includes cache generation and recursive bundle/data metadata cached for 500 ms (`crates/effects/src/lib.rs:1753-1757`, `P/effects.rs:21-22,107-126`, `P/stamp.rs:4-21`).
9. This can miss an immediate rewrite or a same-size edit preserving mtime. Use immutable resource identities. No timing claim is measured here (`P/stamp.rs:10-15`).
10. File-valued parameters are evaluated and stamped as dependencies. The stack also records them for disk reuse (`R/reads.rs:15-41,69-88`, `R/cache/dependencies.rs:33-45`, `R/pipeline.rs:959-968`).
11. On a miss, get masked_source, convert into effect space and create CpuFx. run_effect_stack resolves registered video effects in order and computes visibility downstream (`R/pipeline.rs:1703-1711,926-940,1011-1025`).
12. effect_params and layer_env supply evaluated properties, bounds, rate and shutter. Each step has an effect index, host and instance. CPU gets layer time, seed, quantization and input state (`R/pipeline.rs:865-912,1034-1051,1065-1077`).
13. The adapter rounds ints, resolves choices, constructs file references, maps points by scale plus offset and scales z separately. It uses layer-relative defaults and drops values that fail fit (`P/effects.rs:203-236,315-338`).
14. RasterCx carries padded grid, instance, depth flag, time pair, shutter, duration, span, seed and pixel aspect. Unsupported working spaces fall back to Rec.709. HDR white is absent (`P/effects.rs:349-391`).
15. The app can expose prior source, other layers, masks, auxiliary channels and parameter history. Source reads stop before the current effect, avoiding self-recursion (`P/effects.rs:430-451,476-505`, `R/fx_host.rs:101-129,182-203`, `R/pipeline.rs:1714-1725`).

### GPU branch
16. The scheduler groups consecutive supported specs. CpuFx replaces its buffer only on successful acceleration (`R/pipeline.rs:1027-1065`, `R/accel.rs:201-215`).
17. The GPU accelerator calls run_chain. For a synchronous CPU-backed chain the main image uploads once and downloads at the end. Additional inputs can cost more (`crates/gpu/src/lib.rs:484`, `crates/gpu/src/effects.rs:82-131,306-312`, `crates/gpu/src/fx_plugin.rs:89-111`).
18. fx_plugin checks identity, combines the revision and WGSL in the program key, then asks the captured closure for a frame plan (`crates/gpu/src/fx_plugin.rs:11-26,56-60`, `P/effects.rs:46-58`).
19. The closure stages layout with Memo, gates plan support, constructs GpuProgram and keeps memo for frame planning. A warm-up is distinct (`P/effects.rs:854-876,765-774`, `crates/gpu/src/fx_plugin.rs:62-75`).
20. SDK dispatch calls Halo.layout. It packs settings and occlusion, then emits one pointwise halo_render pass with float and integer uniforms (`S/plugin.rs:305`, `plugins/halo/src/lib.rs:14-26`, `plugins/halo/src/spec.rs:112`).
21. The app warms the program, bounds padding, fits extra sources and supplies Inputs. The encoder retains resources and delegates to PluginGpu.run (`crates/gpu/src/fx_plugin.rs:26-42,78-111`, `crates/gpu/src/context.rs:2077-2085`, `K/crates/plugin-wgpu/src/lib.rs:182-198`).
22. Done with a valid build replaces the texture and retains the loop flag. Stopped records the cause. Decline returns no output. The CPU scheduler then tries the first step individually (`crates/gpu/src/fx_plugin.rs:41-53`, `R/pipeline.rs:1054-1078`).
23. A resident GPU stack instead keeps Held buffers and crosses to CPU on demand. Do not budget every effect as an upload/download pair (`crates/gpu/src/effects.rs:203-217,242-285`).

### CPU branch and pixel return
24. The CPU call resolves registered identity or invokes its render closure. Layout cancellation returns input. Another layout error records a reason and substitutes default layout (`crates/effects/src/lib.rs:1770-1775`, `P/effects.rs:805-818`).
25. After padding, recompute grid and RasterCx. Convert visible bounds by rounding outward. Select CPU-capable passes or the guest pixel path (`P/effects.rs:795-803,818-837`).
26. For Lumen Glow, a shared plan can execute native fused or single kernels. Custom passes can call the guest. The kit frees dead scratch buffers and commits staged results (`plugins/lumen-glow/src/lib.rs:21-28`, `H/plugin.rs:732-762,775-845`).
27. For Halo the GPU-only plan has a separate Rust render. The kit checks dimensions, pixel count, identity and clipped area. Band count is bounded by rows and Rayon threads (`plugins/halo/src/lib.rs:23-45`, `H/plugin.rs:540-569`).
28. The full-width pointwise path backs up affected rows, exchanges each band in place with a host per band and shares a work deadline. Failure restores those rows (`H/plugin.rs:567-606`).
29. For non-pointwise effects, reach, mapping and ignored input determine copied rows. The protocol distinguishes region, draw-only and separate input windows (`H/plugin.rs:608-673`).
30. The kit serializes calls as JSON, bounds remaining time and routes to a helper or Wasm instance (`H/plugin.rs:938-956,994-1017`, `H/runtime/mod.rs:250-315`). In the Wasmtime backend the kit resolves ABI, alloc, call and free exports. It stages pixels in guest memory, writes the request, calls the export and bounds-checks the reply and output (`H/runtime/wasm.rs:173-189,246-299`).
31. SDK dispatch reconstructs the band. Halo applies a half-pixel offset, evaluates flare at global coordinates and composites into each row (`S/plugin.rs:306-341`, `plugins/halo/src/lib.rs:34-45`).
32. finish quantizes each completed band. The kit crops drawn regions. The adapter repairs offsets and pads back to the union with requested bounds, using a 1×1 empty image if necessary (`P/effects.rs:426-428,658-662,827-836`, `H/plugin.rs:588-606,1035-1050`).
33. For guest render failures the kit remembers inputs per effect and instance. The comparison includes serialized context, layout, region, cache generation and pixel bytes. Cancellation and time limit are excluded (`H/plugin.rs:494-528`).
34. The adapter reports layout, execution or stopped-GPU errors and returns a buffer. A buffer by itself does not certify successful plugin output (`P/effects.rs:838-851,393-396`).
35. The renderer keeps layer output with the read set, composites into the canvas, converts output color as needed and returns Image (`R/pipeline.rs:1703-1711,805-826,728-736`, `R/layers.rs:446-469`).

### File read on the same planning interface
- Select Gem in Forge 3D. A mesh cache miss reads `assets/gem.obj` via Root::Bundle. Parse failure logs and substitutes a star (`plugins/forge-3d/src/lib.rs:29-61`).
- The kit checks origin and grants, resolves only normal relative components under the canonical bundle root and returns bulk bytes (`H/runtime/gate.rs:85-93,139-151`, `H/runtime/serve.rs:305,350-361,536-557`).
- Vertex and index bytes are cached by model ID. The plan references those buffers, supplies instances and depth, then composites the result. Failed storage omits the plan (`plugins/forge-3d/src/lib.rs:38-46,139-169`).
- A file parameter takes a different route. Read::File must name the parameter. RasterHost reads the current nonempty string path directly (`H/runtime/gate.rs:96-100,130-138`, `H/runtime/serve.rs:328`, `P/effects.rs:615-622`).
- Require the same resource handle for authorization, bytes and cache identity. A path checked for metadata and reopened later can identify different bytes (`R/reads.rs:37-41`, `P/effects.rs:617-621`).

## Command trace — Cookbook Add Rig

1. The guest registers add-rig. Its manifest asks for document.write (`plugins/cookbook/src/lib.rs:17-31`, `plugins/cookbook/plugin.json:9-10`).
2. Invoke plugin.run with that plugin ID and command. The engine checks scripting rules, then forwards through PluginSide (`E/cmd/plugin.rs:18-39,72-75`).
3. The adapter tries lifecycle commands first, resolves the running plugin and builds an automation Invoke unless one was supplied (`P/manage.rs:591-605,546-560`).
4. Check runnable state, bind the request to the project, create a command gesture and run the app queue to a deadline (`P/panels.rs:48-73,147-151`).
5. A Remote with schema, queue and tickets hosts CoreCall::Command on the plugin lane. The SDK invokes the callback (`P/panels.rs:555-586`, `S/plugin.rs:395-400`).
6. The callback reads Active, requires a composition and submits a single DocEdit labeled Add Rig with two null creations, Rig Root and Rig Aim (`plugins/cookbook/src/nulls.rs:5-20`, `S/doc_core.rs:397-405`).
7. Host requests pass gate::check. Document write includes read. Render origin cannot make this edit. An embedded command would add its own access needs (`H/runtime/serve.rs:305,477-480`, `H/runtime/gate.rs:83-85,139-150`, `H/runtime/doc.rs:7-28`).
8. Validate reads against schema and verify reply order. Active maps to the active comp node (`H/runtime/doc.rs:31-45`, `P/panels.rs:384-401`, `P/gate.rs:403-414`, `E/docs.rs:707`).
9. Check edit operations and references, call the host and validate result kinds afterwards. A bad result reported here would come after app mutation (`H/doc_check.rs:194-205`, `H/runtime/doc.rs:65-70`).
10. Remote posts to the app queue. Gesture admission rejects intervening project changes after an earlier write. SessionHost supplies data handling and calls engine docs::edit (`P/panels.rs:210-221,398-401,153-169`, `P/gate.rs:416-424`).
11. The engine snapshots project, history, editor state and event mark. Each step can reference earlier results. Failure identifies the step (`E/docs/edit.rs:776-789`, `E/cmd/batch.rs:130-143`).
12. Create resolves the parent and selects motion layer creation. Null lowers to layer.newNull. Verify the returned layer belongs to the requested comp (`E/docs/edit.rs:653-656,525,423-431,459-467`).
13. execute_checked invokes the ordinary command. new_simple performs a session edit and inserts a null (`E/docs/edit.rs:54-56`, `E/cmd/layer.rs:57`, `E/cmd/layer/create.rs:289-304`).
14. The session records changed state, increments revision and publishes ProjectChanged. The atomic fold combines undo records. It does not coalesce the event list (`E/session/edit.rs:62-78,95-105`, `E/cmd/batch.rs:145-160`).
15. Failure restores snapshots, truncates new events, sanitizes the editor and bumps revision again. Prior events survive (`E/cmd/batch.rs:116-126,183-205`).
16. Gesture.fold preserves a single existing record or joins further edits. Undo restores a project snapshot. Panel notifications are derived on a later tick (`P/panels.rs:171-193,803-811`, `E/session/edit.rs:142-158`).
17. The rig uses typed creates. It does not call the raw command gate for each lowered operation. Compare `H/runtime/doc.rs:16-23` with `E/docs/edit.rs:54-56,431`.
18. Raw host::command instead queries access and expands batch requirements. It refuses waiting and dangerous classes before property and path checks (`H/runtime/gate.rs:83`, `P/gate.rs:86-116,264-269,300-302,368-375`).
19. AccessTable.run wraps only queries in UndoGroup and rejects revision changes (`K/crates/plugin-adapter/src/access.rs:115-131`). The atomic document batch and the gesture have different scopes (`P/gate.rs:249-257,300-302`, `E/session/edit.rs:388-409`).
20. Verify with a forced failure on creation two, an intervening user edit and one undo after success. Check layer IDs, selection, events and revision independently.

## Panel trace — Glide

1. Glide shares state between a singleton panel, a selection listener and five command callbacks (`plugins/glide/src/lib.rs:25-49`).
2. Ec publishes panel contributions except status and bar items. The engine builds a dynamic Window action carrying plugin and panel IDs (`P/manage.rs:320-334,437-440`, `E/menus.rs:175-182,1424`).
3. The frontend translates window.pluginPanel into show, float or close. The adapter rejects invalid placement and instance requests (`UI/menus/frontend.rs:172-182`, `P/manage.rs:475-487`).
4. The view allocates a slot for plugin, panel and optional instance. Bottom anchors to Timeline. Other placements prefer Effects & Presets. A previously hidden panel can recover its placement (`UI/panels/plugin_view.rs:445-487`).
5. PanelKind::Plugin stores a slot. Workspace serialization replaces slots with names and reverses that on restore (`UI/dock.rs:59,212-218,250-254,279-288`, `UI/workspace_state.rs:140,213`).
6. The app ticks the plugin view. Panels drops unloaded owners, hides unused slots, compares snapshots, notifies listeners and schedules timers (`UI/app/frame.rs:254`, `UI/panels/plugin_view.rs:35-48`, `P/panels.rs:785-813`).
7. The dock dispatches the plugin body. A missing owner gets recovery UI. A live one builds a scoped child and Surface::Panel (`UI/dock_ui.rs:357-364`, `UI/panels.rs:271,309`, `UI/panels/plugin_view.rs:291-305,505-514`).
8. show resolves the contribution, resets changed owners, invalidates for a new project and asks retained state for size, events and timing. It waits against a four-millisecond frame deadline (`P/panels.rs:24-25,749-759,900-939`).
9. The queued request runs CoreCall::Panel with Remote and tickets. SDK dispatch locks the singleton panel and passes a Ui builder (`P/panels.rs:555-582,961-969,983-987`, `S/plugin.rs:372-391`).
10. Glide loads user presets, follows selection, draws its curve editor, fields, buttons and grids, then publishes its current curve (`plugins/glide/src/panel.rs:165-180,229-269,333-347`).
11. Completed replies are checked for staleness. Retained state gets widgets and new topics. A stale reply is abandoned (`P/panels.rs:997-1012,1034-1061`).
12. The view paints through craft_plugin_ui::draw with theme tokens, scope and an AppHost. Host callbacks integrate app widgets, automation and frame images (`UI/panels/plugin_view.rs:357-372,691-707,728-740,847-851`, `K/crates/plugin-ui/src/panel.rs:18`).
13. Focus and blocked windows gate typed text. Holding a pointer marks a gesture. Events return through submit to retained input (`UI/panels/plugin_view.rs:299-311,51-55`, `P/panels.rs:838-850`).
14. Selection events carry layers, properties and a key count. The adapter compares actual key refs too. Edit events compare project and layer pointers in the active comp (`P/panels.rs:1120-1137,1150-1185`).
15. A separate listener gets Invoke with actual KeyTargets, time, scope and selected layers. A click outside selection substitutes that layer. Key targets still come from session selection (`P/panels.rs:31-45,826-835`, `E/docs.rs:536-546`).
16. Glide's listener stores the keys. The panel uses the event count to decide whether to read them. Initial delivery order and rapid same-count selection changes need a live proof (`plugins/glide/src/lib.rs:34-42`, `plugins/glide/src/panel.rs:182-199`).
17. Apply gathers adjacent pairs, measures spatial paths where needed and emits SetKeys with replace false. It preserves original key values while changing shape (`plugins/glide/src/apply.rs:44-82,130-145,159-173`).
18. Closing removes the slot. The SDK distinguishes singleton and per-instance state. Persist placement separately from mutable guest state (`P/panels.rs:942-950`, `S/plugin.rs:372-391`).

The keyframe branch lowers SetKeys directly. It converts composition times to layer ticks, preserves playback fields, then replaces matching keys or inserts in order (`E/docs/edit.rs:706-730`). Typed operations therefore need enforcement on the domain operation itself. A command census cannot cover every mutation (`E/docs/edit.rs:54-61,706-730`).

## Seventeen reference packages

For each row the directory is `plugins/<name>/`. Other filenames in that row are under `src/`. Each listed manifest declares API 3 and only a Wasm entry. W means exactly `document.write`, ∅ means an empty permissions array. A request is distinct from an approved grant (`H/lifecycle.rs:376-396`).
Count physical lines in every `src/**/*.rs` including inline and source-tree tests. Exclude examples, separate check crates, binaries and integration tests. Additional standalone WGSL lines follow +. GPU describes an authored path or host plan eligibility. Device support, actual selection, visual parity and throughput are unverified. No kernel means no explicit PlanPass host kernel in this source. Preset means a declared effect preset. A preset browser, local look choice or JSON file is named separately. Registered commands exclude menu buttons that just call functions.

| Package | Entry kinds and work | SDK and host kernels | Permission | Rust + WGSL | GPU and friction | Archive evidence |
|---|---|---|---|---:|---|---|
| cookbook | 8 effects, 3 panels, command, task, Pin tool, Cold preset. Tint, blur, glow, posterize, matte, edges, gamma and spotlight. | LayerParam, neighborhood, memo, overlay, typed creates, topic events, frame reads. Blur, resample, blend. | W | 756 | Host plans and custom WGSL. Posterize duplicates a Rust pass. A single rig grants the whole package write scope. | `plugins/cookbook/plugin.json:5-10`, `lib.rs:17-33`, `tint.rs:16`, `blur.rs:18`, `glow.rs:26-30`, `kernel.rs:3-42`, `matte.rs:16-24`, `edges.rs:16-24`, `memo.rs:27-31`, `handle.rs:34`, `measure.rs:18-19`, `pin.rs:15-17`, `follow.rs:12-15` |
| curves | Effect, custom controls and preset panel. Per-channel tone curves. | Frame.map, custom string, LUTs, DocOp::Set, upload_image. No kernel. | W | 916 | CPU. Per-instance editor state behind a mutex. Presets serialize curves as text. | `plugins/curves/plugin.json:5-10`, `lib.rs:17-53`, `presets.rs:107-109,141-143` |
| ember | Particle effect with masks, alpha emitters and camera. | Cx.at, history, scene, memo, simulation checkpoints and draw lists. No kernel. | ∅ | 1829 | CPU. Alpha needs whole input. Other emitters prepare during layout. Own replay and cache logic. | `plugins/ember/plugin.json:5-10`, `lib.rs:24-76,103-141,187-215,235-259`, `spec.rs:109` |
| forge-3d | Effect. Replicated 3D primitives or bundled Gem. | Scene, bundle read, mesh cache, indexed instanced draw with depth and composite. No stock kernel. | ∅ | 753 + 80 | WGSL. Model choice hardcodes one OBJ. No guest CPU override. Default render copies input. | `plugins/forge-3d/plugin.json:5-10`, `lib.rs:11-30,34-61,117,139-174`, `forge.wgsl:1-80`, `S/effect.rs:19-25` |
| generate | 3 effects. Ramp, field and soft dots. | ignores_input, frame origin, coverage rect. Noise and matrix. | ∅ | 222 | Field uses a shared plan. Ramp and dots use CPU rows. Author computes bounds and scaled positions. | `plugins/generate/plugin.json:5-10`, `lib.rs:10`, `dots.rs:22-59`, `field.rs:20-30`, `ramp.rs:26-48` |
| glide | Easing panel, 5 commands and selection listener. | Invoke.keys, canvas, user preset files, motion key conversion, SetKeys. No kernel. | W | 1555 | No GPU. Key count and key identities arrive separately. Author handles spatial distance and nonadjacent keys. | `plugins/glide/plugin.json:5-10`, `lib.rs:25-46`, `panel.rs:99-110,165-209,333-347`, `apply.rs:44-81,135-166` |
| halo | Flare effect, look presets and overlay. | Pointwise layout, occluder layer image, point and radius handles, packed uniforms. No stock kernel. | ∅ | 1054 + 232 | WGSL plus CPU flare. Both paths must agree on position, occlusion and pack layout. | `plugins/halo/plugin.json:5-10`, `lib.rs:14-50`, `settings.rs:132-140`, `spec.rs:110-122`, `halo.wgsl:1-232` |
| lumen-glow | Multiscale glow effect. | Padded context, scratch pyramid, transfer, brightness curve, resample, convolution, matrix, blend, dither, light alpha. | ∅ | 844 | Shared CPU/GPU passes. Author plans sizes, taps, mixing, color and opacity. No custom shader needed. | `plugins/lumen-glow/plugin.json:5-10`, `lib.rs:16-33`, `gpu.rs:10-61,92-116,137`, `settings.rs:58-84` |
| organiser | Panel. File assets into folders and duplicate nested comps. | Project reads, Create, Move, Duplicate and Set. No kernel. | W | 464 | No GPU. Walks innermost first, rewires originals temporarily, duplicates and restores links. Needs graph copy semantics. | `plugins/organiser/plugin.json:5-10`, `lib.rs:14`, `panel.rs:53-56`, `organise.rs:44-56`, `duplicate.rs:38-75` |
| palette | Panel and open command. Search and run commands, effects and presets. | Shortcut, keys, show_panel, recent files, catalogue, typed edits and host::command. No kernel. | W | 589 | No GPU. Knows effect and text preset ID conventions. Cross-plugin dispatch conflicts with the gate. | `plugins/palette/plugin.json:5-10`, `lib.rs:20-27`, `items.rs:31-40`, `run.rs:5-59`, `P/gate/census.tsv:399` |
| plasma-beam | Beam effect with two-point overlay or mask paths. | Pointwise padded layout, mask reads, look choice and own glow rasterizer. No stock kernel. | ∅ | 1768 | CPU. Constructs paths for layout and draw. Handles appear only for the two-point source. | `plugins/plasma-beam/plugin.json:5-10`, `lib.rs:23-55`, `spec.rs:82-92`, `render.rs:48-90`, `glow.rs:146-172` |
| presets | Animated preset browser panel. No manifest preset contribution. | Bundle enumeration, JSON, thumbnail upload, selection, catalogue, apply_effect, Set and set_keys. No kernel. | W | 471 | No GPU. Checks effect availability and offsets each key by the layer in-point. | `plugins/presets/plugin.json:5-10`, `lib.rs:14`, `preset.rs:67-82`, `panel.rs:22-29`, `apply.rs:12-49` |
| pulse | Panel and Analyse Audio task. Audio energy to slider keys. | start, task, cancel, progress, audio, motion create and set_keys. Own DSP. No kernel. | W | 445 | No GPU. Two-second chunks, window overlap and hardcoded ec.control.slider. | `plugins/pulse/plugin.json:5-10`, `lib.rs:13`, `panel.rs:40-52,81-98`, `analyse.rs:9-13,41-59,96-99` |
| retro | CRT Display and Neon Outline effects. | Shared CRT passes, separable convolution, custom emit/display, neighborhood and explicit reaches. | ∅ | 1010 + 225 | WGSL with Rust pass or render. Separate Neon path. CRT author tracks main and auxiliary reach. | `plugins/retro/plugin.json:5-10`, `lib.rs:10-53`, `crt.rs:274-290`, `neon.rs:136-166`, `retro.wgsl:1-225` |
| stroke | Tapered mask stroke effect. | Read::Masks, mask selector, path segments and own raster. No kernel. | ∅ | 440 | CPU. Zero means no mask. Other values index the current list from one. Author computes segments per render. | `plugins/stroke/plugin.json:5-10`, `lib.rs:74-100`, `path.rs:1-35`, `raster.rs:92-124` |
| timewarp | Retiming effect. Nearest, blend and motion interpolation. | Other frames, history, Cx.at and cache. Matrix, bidirectional flow, warp and blend. | ∅ | 193 | Host plan. Guest integrates speed, limits samples and encodes cached totals by hand. GPU execution of individual kernels unverified. | `plugins/timewarp/plugin.json:5-10`, `lib.rs:39-57,62-99` |
| tracker | Stabilization effect, panel, point tracking task and overlay. | FrameRequest, progress, layer data, motion keys and custom matching. No kernel. | W | 686 | CPU. Reads full source frames, stores JSON on the source layer and samples shifted pixels. Missing track passes through. | `plugins/tracker/plugin.json:5-10`, `lib.rs:12`, `track.rs:96-124`, `panel.rs:32-53,76-91`, `stabilise.rs:26-56` |

### What carried the examples
- Summing the rows gives 13,995 Rust lines and 537 standalone WGSL lines. Cookbook embeds shader text in Rust (`plugins/cookbook/src/kernel.rs:3-23`).
- The registry calls above total 22 production effects in 12 packages, 10 panels in eight, seven commands in three, three tasks and one standalone tool. Exclude test-only Smear and Crash (`plugins/cookbook/src/lib.rs:32-33`).
- All eight panel packages request document.write. All nine others ask for no manifest permission. Read access follows write. Bundle reads and data files have separate rules (`H/runtime/gate.rs:85-93,143-149` and the manifests in every row).
- Seven packages author plans. Cookbook, Generate, Lumen Glow, Retro and Time Warp use stock operations. Cookbook, Forge, Halo and Retro supply custom shader code. These sets overlap. See the row sources and `P/effects.rs:89-105`.
- Typed motion operations carry the rig, curve presets, easing, organization, palette, preset application, audio keys and tracking. A common write API still needs per-host authoring semantics (`E/docs/edit.rs:423-467,706-730` and the eight W rows).
- The catalogue exposes plugin commands with owners. Palette calls plugin.run for them. The wildcard plugin.* is refused and there is no exact exception (`E/docs.rs:659-666`, `plugins/palette/src/run.rs:38-42`, `P/gate/census.tsv:399`, `K/crates/plugin-adapter/src/access.rs:80-88`, `P/gate.rs:90-98`).
- A CLI caller invoking plugin.run and a guest invoking the same string have different authority. Publish runnable actions per caller and target (`E/cmd/plugin.rs:30-39`, `P/panels.rs:224-233`).
- No direct production registration of hook, hook_files, panel_each, global Plugin::every, menu, context, toolbar or options was found in the package sources. These builders exist at `S/plugin.rs:134,164,189-194,248-264`.
- No direct clipboard, picker, host form, auxiliary-plane or Read::File request was found in that scan. Those interfaces exist (`H/runtime/gate.rs:36-42,80-99`). This is source evidence, not expanded-macro coverage.
- Recheck absence with Git grep across `plugins/*/src/*.rs` for those builder and call names. Inspect matches manually. ui.every in `plugins/pulse/src/panel.rs:85` and `plugins/tracker/src/panel.rs:83` is panel polling.
- None of the manifest entries exercises a native-only or code-free installation. Dedicated fixtures are necessary for those cases (`crates/plugin/tests/it/data_only.rs:1`, `crates/plugin/tests/fixtures/native-lanes-probe/src/lib.rs:1-18`).
- No cross-app execution or native-speed conclusion follows from this corpus. Qualify the same artifact in two hosts.

## What the current upstream snapshot already does

Every U/ citation uses the checked-out commit above. These are source capabilities. Availability of remote services and behavior of a distributed binary were not checked.

### Effects, Wasm and helpers
- session installs a loader and previewer conditionally, plus helper hooks, scripts and expression services. headless_session adds memory policy (`U/crates/host/src/lib.rs:101-141`).
- Desktop startup scans the configured Plug-ins folder and loads installed library packages before building menus. It separately checks optional helpers and starts scripts before opening the project (`U/apps/effectcraft/src/main.rs:572-602`).
- The command surface offers effect.plugins.list, load and install. Explicit paths allow Wasm or WAT. Folder load sorts .wasm files and returns successes and errors (`U/crates/engine/src/cmd/effect.rs:35-71,1367-1390`).
- Installation also accepts a folder with .jsx panels. Existing filenames are refused. A failed module load attempts cleanup (`U/crates/engine/src/cmd/effect.rs:85-96,129-193`).
- Native Rust EffectPlugin API 2 and Wasm ABI 2 have separate version numbers. Native code can request padding, layer input, parameter samples and key times (`U/crates/effects/src/plugin.rs:14-32,43-55,396-420,660-702`).
- Native API 2 includes point3, layer, text and hidden types. Wasm rejects all four even for ABI 2 (`U/crates/effects/src/plugin.rs:17-21`, `U/crates/plugin/src/wasm.rs:139-144`).
- The registry has 1,024 global OnceLock slots, static leaked descriptors and generated function trampolines. Requested padding caps at 4,096 pixels (`U/crates/effects/src/plugin.rs:52-55,424-440,504-534,591,706-713`).
- On plugin failure run_slot records an error by ID and returns the pre-padding buffer (`U/crates/effects/src/plugin.rs:706-729`).
- The Wasm feature uses wasmi. Imports are rejected. Exports include memory, ec_api_version, ec_manifest_ptr, ec_manifest_len and an eight-byte-aligned ec_alloc (`U/crates/plugin/src/lib.rs:3-28`, `U/crates/plugin/src/wasm.rs:121-145`).
- ABI 1 ec_render accepts five i32 values for pixels, width, height, params and count, then f64 time and scale. Status zero means success (`U/crates/plugin/src/lib.rs:10-19`).
- ABI 2 ec_render2 adds previous pointer/time, next pointer/time and validity bits. Missing neighbors get zero buffers. Host samples at adjacent layer times (`U/crates/plugin/src/lib.rs:15-22`, `U/crates/plugin/src/wasm.rs:330-347`).
- Parameters are little-endian f64 slots. Pixels are in-place row-major premultiplied RGBA f32. Point values use frame coordinates (`U/crates/plugin/src/lib.rs:17-22`, `U/crates/effects/src/plugin.rs:14-23`).
- Per store, the limits are one memory up to 1 GiB, one instance and four tables of up to 65,536 elements. Manifest limit is 1 MiB (`U/crates/plugin/src/wasm.rs:12-19,88-96,134-139`).
- Fuel is 50 million plus 20,000 per pixel, counting three frames for ABI 2. An idle instance pool supports reuse (`U/crates/plugin/src/wasm.rs:12-13,145-153,171-172,225-226`).
- Separate native helpers use a shared exchange file, protocol v1 and request/reply lines. Caps include 256 MiB per line and 2²⁸ pixels (`U/crates/helper-host/src/lib.rs:3-23`, `U/crates/helper-host/src/protocol.rs:16-32,174-185`).
- Helper listing, scanning, retry and load are separate commands. Preserve crash recovery and blocklisting. Hardware video helpers have a distinct role (`U/crates/engine/src/cmd/effect.rs:1391-1414`, `U/crates/helper-host/src/lib.rs:12-21`).

### Plug-in Library
- Settings exposes the library. The implementation uses a schema-1 catalog, GitHub HTTPS host restrictions, curl, SHA-256 verification and local test catalogs (`U/crates/engine/src/settings/prefs/dialog.rs:389`, `U/crates/engine/src/system/library.rs:1-20,34-47,447-470`).
- Limits are 4 MiB catalog, 64 MiB module and 10,000 packages. Versions live under Plug-ins/Library with installed.json and cached catalog.json (`U/crates/engine/src/system/library.rs:11-15,42-47`).
- Refresh, offline list, compatibility filtering, preview, missing lookup, installation, update, uninstall and startup loading are distinct operations. Loaded removals wait for restart (`U/crates/engine/src/system/library.rs:389,740-751,813-817,1093,1132-1168`).
- There is a dedicated response to a missing default catalog. The repository does not establish live availability (`U/crates/engine/src/system/library.rs:34-37,463-464`).
- Replace discovery, installation and activation together. Keep preview and missing-effect lookup. Never infer user approval from a successful hash comparison.

### Scripts and ScriptUI
- Boa scripting exposes project, item, layer, property, key, expression, import, render queue, settings, scheduling and undo APIs. Mutations use engine commands (`U/crates/script/src/lib.rs:3-31`).
- Installed files, dockable panels, alphabetical startup/shutdown hooks and panel restoration form another extension path. Panel state has a separate settings file (`U/crates/engine/src/cmd/scripts.rs:1-15,26-47`).
- The CLI runs script files or inline code via script.run. Script windows support modal interaction, palettes and custom drawing (`U/apps/effectcraft-cli/src/main.rs:568-578`, `U/crates/script/src/lib.rs:35-52`).
- egui sends live changes, clicks, mouse events and close commands. Script controls register automation IDs (`U/crates/ui-egui/src/panels/scriptui_view.rs:1-9`).
- Project-folder file reads and opt-in writes/network belong to script policy. TCP sockets exist. Do not inherit that preference as a plugin grant (`U/crates/script/src/lib.rs:32-34,47-48`).
- Boa sets a 200 million loop iteration limit and recursion limit 2,000. Parser bracket depth is capped at 96 (`U/crates/script/src/runtime.rs:576-577,811,976-977`).
- Scheduling caps pending tasks at 64 with a 50 ms minimum repeat. Startup/shutdown files cap at 16 MiB (`U/crates/script/src/tasks.rs:30-34,60-69`, `U/crates/engine/src/cmd/scripts.rs:36-40`).
- Absorb installed extensions, panel contributions and lifecycle triggers into the kit. Keep explicit user script execution subject to its own authority. Do not allow it to install or approve entries.

### Automation and expressions
- The CLI exposes exec, run, render, replay, script and mcp. Tools share headless, desktop bridge and launcher-aware live backends (`U/apps/effectcraft-cli/src/main.rs:105,145-162,874-878,897-947`, `U/crates/automation/src/lib.rs:5-16`).
- MCP uses newline JSON-RPC 2.0 on stdio, tools, resources and cancellation. Supported revisions include 2025-06-18, 2025-03-26 and 2024-11-05 (`U/crates/automation/src/server.rs:1-16`).
- Headless MCP requires scoped roots. Confinement separately handles plugin load paths and rejects install, script UI callbacks and library mutations (`U/docs/mcp.md:15-28`, `U/crates/automation/src/confine.rs:52-79,108`).
- Desktop control uses loopback JSON lines and a launch-token handshake. It caps request lines at 4 MiB and open connections at 16 (`U/apps/effectcraft/src/control_server.rs:1-28`).
- Control dispatch distinguishes engine.execute from ui.menu.invoke. The protocol specifies a 60-second timeout and UI-thread scheduling between frames (`U/crates/ui-egui/src/control.rs:321,346-370`, `U/docs/control-protocol.md:19-28`).
- Expressions use a separate Boa property evaluator, legacy vector arithmetic, seeded functions and memoized reads. They can sample properties at other times (`U/crates/expr/src/lib.rs:1-29,84`).
- Limits include depth 16, 2,000 passes, 20,000 script runs and a five-second evaluation budget. The runtime cache has a 4,096-script limit (`U/crates/expr/src/lib.rs:48-59,162,201`, `U/crates/expr/src/runtime.rs:18,303,356-391`).
- Preserve expression evaluation as a document service. Feed its dependencies into render identity. Keep MCP, control and CLI as callers with origin-specific grants.

## Twelve decisions for FilmCraft

These are proposals. They do not assert that FilmCraft already has these interfaces.

1. Install one registry per session before loading projects. Give previews, background jobs, CLI and export the same immutable generation. Prove all render the same effect (`E/session/render.rs:15-21`, `E/render_queue.rs:675,823`).
2. Use owned, replaceable descriptors. Drop the last old snapshot after its final job. Repeated reload must release obsolete schemas. The archive still leaks newly materialized specs (`crates/effects/src/dynamic.rs:146-147,182-202,222-231`).
3. Require explicit CPU, GPU or dual capability. Refuse a GPU-only entry on an unsupported device. Compare accelerated, forced CPU and declined paths with known pixels (`plugins/forge-3d/src/lib.rs:160-171`, `S/effect.rs:23-25`).
4. Let the timeline own clip time, sequence time, rate, shutter and transforms. Test reverse, fractional rate, cut boundaries, scale and expanded origins (`P/effects.rs:315-337,349-371`, `plugins/timewarp/src/lib.rs:39-52`).
5. Bind cache identity to resolved inputs, dependencies and approved generation. Invalidate on held layer data and changed assets. Try a same-size replacement and stale preview (`R/cache.rs:1011-1012,1085-1089`, `P/stamp.rs:4-21`).
6. Use approved resource handles and identical authorization for developer and installed loads. Development historically took every requested permission (`H/lifecycle.rs:376-396,844-855`). Test revocation during work.
7. Expose typed clip operations and narrowly authorized actions. Derive discoverability from the executable policy. Check nested parameters and a denied action through every caller (`P/gate.rs:86-116,159-200`, `plugins/palette/src/run.rs:38-59`).
8. Stage edits against a revision. Publish once with one native undo record and one change set. Discard the draft on cancellation, conflict or invalid replies (`E/cmd/batch.rs:116-159`, `P/panels.rs:153-193`).
9. Deliver selected clips, properties, key IDs, time and clicked target together. Test two different selections with identical counts and a project change mid-drag (`P/panels.rs:31-45,1120-1168`).
10. Register host-painted bodies under stable workspace IDs. Share focus, retained state, gesture ownership and recovery. Test close, float, reload and modal input (`UI/panels/plugin_view.rs:291-305,445-487`, `UI/workspace_state.rs:140,213`).
11. Bound frame and audio jobs. Attach project, entry and cancellation tokens. Test late task output after deleting a clip or closing a project (`P/gate.rs:451-490,524-544`, `plugins/tracker/src/track.rs:96-124`).
12. Round-trip unavailable entries, preserve unknown values and version references, and guard every export destination. Test disabled, changed and missing owners before writing (`E/plugin_refs.rs:45-78,136-150`, `E/cmd/render_queue.rs:710-711`, `E/output_guard.rs:893-917`).

### Services to supply once in the kit
- Extend Lifecycle with versioned registration batches, invalidation and owner leases. Keep catalog transport optional (`P/manage.rs:221-246,320-356`).
- Provide explicit lane capabilities, queue proxies, cancellation and deadline handling. Remove per-app dummy host methods (`P/effects.rs:559-613`, `P/panels.rs:210-426`).
- Supply a typed action registry with parameter-aware policy, nested batch validation and origin checks. Include a coverage test generator (`P/gate.rs:75-116,548-554`).
- Supply a checked edit builder, result validator, gesture token and stale-revision protocol. The engine owns final atomic publication (`H/runtime/doc.rs:66-70`, `E/cmd/batch.rs:130-143`).
- Supply shared parameter codecs, coordinate conversion, preset validation, state migrations and resource identities (`P/effects.rs:128-237,267-338`, `P/presets.rs:50-75`).
- Extend render planning with reusable CPU/GPU selection, dependency recording, budgeted scratch, precise completion status and comparison fixtures (`P/effects.rs:805-876`, `H/plugin.rs:732-845`).
- Supply a Craft UI binding for named dock slots, themed widgets, command menus, input, image handles, forms and accessible automation IDs (`UI/panels/plugin_view.rs:291-305,691-728`, `UI/menus/plugin_commands.rs:25-79`).
- Share viewer capture, pressure and overlays. The app supplies coordinate transforms and tool priority (`UI/panels/effect_controls/plugin_overlay.rs:51-64,96-113`). Pin creates a null on pointer down (`UI/panels/plugin_tools.rs:87-103,136-173`, `plugins/cookbook/src/pin.rs:12-32`).
- Supply saved-reference encoding, missing-owner reports, lifecycle outcome policy and export preflight (`E/plugin_refs.rs:25-78`, `E/plugin_hooks.rs:107-146`).
- Supply a conformance driver with denied grants, stale replies, rollback, preview/export parity and reload cases (`crates/plugin/tests/it/gate.rs:6-44,115-168`, `crates/plugin/tests/it/panels.rs:759-777`).

### Proposed Rust boundary
Illustrative signatures only. Named domain types stand for kit contracts. This sketch was not compiled. Use separate bindings for document, video and window support. A headless host never constructs a window binding. Let the app call the kit from existing render and UI loops. Keep mutable session access on the app thread.

```rust
trait CraftHost {
    type Snapshot: DocumentSnapshot + Send + Sync + 'static;
    type Draft: NativeDraft;
    fn capabilities(&self) -> HostCapabilities;
    fn attach(&mut self, entries: ApprovedEntries) -> Result<Registration, AttachError>;
    fn snapshot(&self) -> Self::Snapshot;
    fn begin(&mut self, base: Revision, intent: EditIntent) -> Result<Self::Draft, Conflict>;
    fn publish(&mut self, draft: Checked<Self::Draft>) -> Result<Commit, Conflict>;
}
trait DocumentSnapshot {
    fn revision(&self) -> Revision;
    fn selection(&self) -> Selection;
    fn schema(&self) -> &Schema;
    fn read(&self, requests: &[Allowed<Read>]) -> Result<Vec<Answer>, ReadError>;
}
trait NativeDraft {
    fn apply(&mut self, op: Allowed<Operation>) -> Result<Made, EditError>;
}
trait VideoHost {
    fn describe(&self, at: Placement) -> Result<FrameContext, RenderError>;
    fn resolve(&self, input: Allowed<Input>) -> Result<LeasedInput, RenderError>;
    fn gpu(&mut self) -> Option<&mut dyn GpuRecorder> { None }
}
trait GpuRecorder {
    fn record(&mut self, plan: Checked<GpuPlan>, target: Target) -> Result<Fence, RenderError>;
}
trait WindowHost {
    fn place(&mut self, id: SurfaceId, hint: DockHint) -> Result<Slot, DockError>;
    fn view(&self, slot: Slot) -> Result<ViewContext, Closed>;
    fn invalidate(&self, slot: Slot);
}
```

Allowed and Checked require private kit constructors. Bind them to entry digest, host, document, revision, grants and expiry. Recheck at publication and resource use.
Registration owns all contributions for an activation. Dropping it withdraws future calls. Existing work must return a matching generation before the host accepts output.
Draft is private state. Dropping it has no observable document or history effect. Commit returns the new revision, changed IDs and undo identity.
VideoHost resolves typed temporal, layer, scene, mask, file and audio inputs. LeasedInput includes immutable identity, extent, color and lifetime. The kit owns Wasm memory and band execution.
Derive GPU availability from the recorder at dispatch. A CPU-only host uses the default. Never silently return source for unsupported work.
WindowHost deals in slots and geometry. The kit paints through the host's qualified Craft UI integration. The guest receives widget and input data only.
The practical size target is the measured domain mapping plus small host bindings. Count changes across app crates and fixtures separately before setting a line budget.

## Complete outside-file ledger

Area numbers refer to the totals above. Each anchor is a changed hunk in A, or in B for deletion-only rows. The purpose summarizes the file's change. Counts are inserted and deleted physical lines from the three-dot diff. A file with both additions and deletions appears once.

| Area | File and line | Added | Removed | Purpose |
|---:|---|---:|---:|---|
| 1 | `.config/nextest.toml:5` | 15 | 0 | Test profiles |
| 1 | `.github/actions/rust/action.yml:1` | 47 | 0 | Rust check action |
| 1 | `.github/dependabot.yml:6` | 2 | 0 | Dependency update policy |
| 1 | `.github/nightly-signing-policy.json:7` | 3 | 3 | Signing tooling pin |
| 1 | `.github/workflows/freebsd.yml:32` | 18 | 1 | Reusable build and nightly workflows |
| 1 | `.github/workflows/nightly-sign.yml:37` | 16 | 2 | Reusable build and nightly workflows |
| 1 | `.github/workflows/nightly.yml:25` | 2 | 2 | Reusable build and nightly workflows |
| 1 | `.github/workflows/pluginkit.yml:1` | 190 | 0 | Kit workflow |
| 1 | `.github/workflows/run-gate.yml:1` | 149 | 0 | Integration gates |
| 1 | `AGENTS.md:79` | 2 | 1 | Unsafe policy |
| 1 | `ATTRIBUTION.md:71` | 25 | 2 | Fixture credits |
| 1 | `Cargo.lock:113` | 842 | 85 | Dependency resolution |
| 1 | `Cargo.toml:63` | 14 | 6 | Adapter and kit dependencies |
| 1 | `ROADMAP.md:1` | 194 | 194 | Roadmap revision |
| 2 | `apps/effectcraft-cli/Cargo.toml:18` | 5 | 0 | CLI adapter dependency |
| 2 | `apps/effectcraft-cli/src/main.rs:15` | 99 | 19 | CLI startup and missing effect policy |
| 2 | `apps/effectcraft-cli/src/template.rs:87` | 2 | 1 | Template preflight with registry |
| 2 | `apps/effectcraft-cli/tests/it/cli.rs:10` | 31 | 3 | CLI isolation and fixtures |
| 2 | `apps/effectcraft-cli/tests/it/main.rs:3` | 14 | 0 | CLI isolation and fixtures |
| 2 | `apps/effectcraft-cli/tests/it/qa_template.rs:11` | 5 | 7 | CLI isolation and fixtures |
| 2 | `apps/effectcraft-web/src/frames.rs:353` | 2 | 1 | Worker renderer registry |
| 2 | `apps/effectcraft/Cargo.toml:15` | 5 | 1 | GUI adapter dependency |
| 2 | `apps/effectcraft/src/file_dialogs.rs:136` | 15 | 0 | File picker callback |
| 2 | `apps/effectcraft/src/mac_tablet.rs:1` | 175 | 0 | Tablet pen capture |
| 2 | `apps/effectcraft/src/main.rs:3` | 27 | 36 | Desktop startup and services |
| 2 | `apps/effectcraft/src/plugin_clipboard.rs:1` | 28 | 0 | Clipboard bridge |
| 2 | `apps/effectcraft/src/profile_root.rs:163` | 76 | 1 | Nightly profile file checks |
| 3 | `bench/gpu-baseline.json:1` | 50 | 0 | GPU measurements |
| 4 | `crates/aep/src/export/effects.rs:622` | 3 | 3 | AEP built-in lookup |
| 4 | `crates/aep/src/export/fx_defs.rs:752` | 1 | 1 | AEP built-in lookup |
| 4 | `crates/aep/src/import/effects.rs:86` | 2 | 2 | AEP built-in lookup |
| 4 | `crates/aep/src/import/puppet.rs:54` | 2 | 2 | AEP built-in lookup |
| 4 | `crates/aep/tests/it/export/repairs.rs:225` | 2 | 2 | AEP built-in lookup |
| 4 | `crates/aep/tests/it/import/effects.rs:77` | 4 | 4 | AEP built-in lookup |
| 4 | `crates/automation/src/confine.rs:14` | 19 | 35 | Confine automation commands |
| 4 | `crates/automation/src/tests.rs:2130` | 42 | 11 | Dynamic effect confinement cases |
| 4 | `crates/automation/src/tools.rs:260` | 8 | 2 | Effect labels in automation |
| 5 | `crates/color/src/lib.rs:92` | 2 | 0 | Color inlining |
| 5 | `crates/effects/Cargo.toml:14` | 1 | 0 | Host dependency |
| 5 | `crates/effects/src/audio_fx.rs:751` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/blur2.rs:796` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/card3d.rs:324` | 50 | 2 | Scene projection data |
| 5 | `crates/effects/src/catalog.rs:12` | 18 | 8 | Session catalog |
| 5 | `crates/effects/src/channel.rs:511` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/channel2.rs:468` | 1 | 1 | Built-in lookup in tests |
| 5 | `crates/effects/src/channel3d.rs:24` | 61 | 73 | Resolve requested auxiliary planes |
| 5 | `crates/effects/src/channel3d/tests.rs:288` | 6 | 6 | Built-in lookup in tests |
| 5 | `crates/effects/src/color2.rs:24` | 26 | 13 | Quantization during color mapping |
| 5 | `crates/effects/src/color2/tests.rs:2` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/color3.rs:442` | 2 | 2 | Registry LUT resolution |
| 5 | `crates/effects/src/color_fx.rs:191` | 15 | 10 | Quantize in color pass |
| 5 | `crates/effects/src/color_fx/tests.rs:20` | 4 | 4 | Built-in lookup in tests |
| 5 | `crates/effects/src/contributed.rs:1` | 110 | 0 | Contributed LUTs and presets |
| 5 | `crates/effects/src/display_names.rs:2` | 6 | 6 | Built-in display names |
| 5 | `crates/effects/src/distort.rs:546` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/distort2.rs:925` | 4 | 4 | Built-in lookup in tests |
| 5 | `crates/effects/src/distort3/tests.rs:10` | 4 | 4 | Built-in lookup in tests |
| 5 | `crates/effects/src/distort4.rs:677` | 1 | 1 | Built-in lookup in tests |
| 5 | `crates/effects/src/dynamic.rs:1` | 272 | 0 | Dynamic effect registry |
| 5 | `crates/effects/src/dynamic/tests.rs:1` | 136 | 0 | Registry tests |
| 5 | `crates/effects/src/file_cache.rs:349` | 6 | 2 | LUT invalidation |
| 5 | `crates/effects/src/generate2/tests.rs:6` | 4 | 4 | Built-in or empty registry tests |
| 5 | `crates/effects/src/generate3/tests.rs:6` | 3 | 3 | Built-in or empty registry tests |
| 5 | `crates/effects/src/keying.rs:704` | 2 | 2 | Built-in or empty registry tests |
| 5 | `crates/effects/src/keylight.rs:612` | 4 | 4 | Built-in or empty registry tests |
| 5 | `crates/effects/src/lib.rs:24` | 355 | 59 | Registry, effect context and dispatch |
| 5 | `crates/effects/src/matte.rs:324` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/migrate.rs:19` | 102 | 46 | Upgrade saved effect properties |
| 5 | `crates/effects/src/misc.rs:31` | 31 | 28 | Blur margins and fused quantization |
| 5 | `crates/effects/src/noise.rs:858` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/noise3.rs:565` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/obsolete.rs:197` | 1 | 1 | Built-in lookup in tests |
| 5 | `crates/effects/src/ocio.rs:53` | 1 | 1 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/ocio/effects.rs:232` | 1 | 2 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/ocio/lut.rs:223` | 27 | 23 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/ocio/program.rs:3` | 3 | 3 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/ocio/tests.rs:530` | 3 | 3 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/ocio_config.rs:50` | 2 | 2 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/ocio_config/tests.rs:469` | 1 | 1 | Registry-aware OCIO transforms |
| 5 | `crates/effects/src/paint/tests.rs:2` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/perspective.rs:477` | 3 | 3 | Built-in lookup in tests |
| 5 | `B/crates/effects/src/plugin.rs:1` | 0 | 726 | Remove old plugin interface |
| 5 | `crates/effects/src/puppet/tests.rs:3` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/quantize_output_tests.rs:1` | 88 | 0 | Quantized output checks |
| 5 | `crates/effects/src/roto.rs:2214` | 1 | 1 | Built-in lookup in tests |
| 5 | `crates/effects/src/sim/tests.rs:119` | 8 | 8 | Built-in lookup in tests |
| 5 | `crates/effects/src/sim2/tests.rs:54` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/sim3/tests.rs:49` | 3 | 3 | Built-in lookup in tests |
| 5 | `crates/effects/src/stylize2.rs:764` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/textfx.rs:1089` | 2 | 2 | Built-in lookup in tests |
| 5 | `crates/effects/src/transition.rs:647` | 4 | 4 | Built-in lookup in tests |
| 5 | `crates/effects/src/utility.rs:427` | 52 | 46 | Registry LUT utilities |
| 5 | `crates/effects/tests/it/gen_golden.rs:18` | 3 | 3 | Built-in golden fixtures |
| 5 | `crates/effects/tests/it/particle_golden.rs:10` | 2 | 2 | Built-in golden fixtures |
| 5 | `crates/effects/tests/it/sim_golden.rs:24` | 2 | 2 | Built-in golden fixtures |
| 5 | `crates/effects/tests/it/timewarp_golden.rs:9` | 2 | 2 | Built-in golden fixtures |
| 6 | `crates/engine/Cargo.toml:24` | 2 | 0 | SDK dependencies |
| 6 | `crates/engine/src/analysis/camera_track.rs:101` | 4 | 1 | Analysis registry and frame keys |
| 6 | `crates/engine/src/analysis/frames_key.rs:526` | 8 | 1 | Analysis registry and frame keys |
| 6 | `crates/engine/src/analysis/mask_track.rs:191` | 4 | 2 | Analysis registry and frame keys |
| 6 | `crates/engine/src/analysis/roto.rs:259` | 23 | 11 | Analysis registry and frame keys |
| 6 | `crates/engine/src/analysis/tracking.rs:188` | 16 | 3 | Analysis registry and frame keys |
| 6 | `crates/engine/src/analysis/warp.rs:90` | 4 | 1 | Analysis registry and frame keys |
| 6 | `crates/engine/src/background/offload.rs:513` | 3 | 0 | Worker registry and remote checks |
| 6 | `crates/engine/src/background/remote.rs:260` | 4 | 1 | Worker registry and remote checks |
| 6 | `crates/engine/src/background/remote/tests.rs:32` | 53 | 4 | Worker registry and remote checks |
| 7 | `crates/engine/src/cmd.rs:14` | 5 | 2 | Expose atomic edits |
| 7 | `crates/engine/src/cmd/aep.rs:111` | 2 | 1 | AEP export guard |
| 7 | `crates/engine/src/cmd/align.rs:30` | 4 | 2 | Evaluation registry |
| 7 | `crates/engine/src/cmd/anim.rs:9` | 24 | 5 | Key timing and editing |
| 7 | `crates/engine/src/cmd/anim_presets.rs:141` | 2 | 2 | Preset built-ins |
| 7 | `crates/engine/src/cmd/animation.rs:156` | 8 | 7 | Upgrade saved preset paths |
| 7 | `crates/engine/src/cmd/app_more.rs:156` | 2 | 1 | Serialize XML with registry |
| 7 | `crates/engine/src/cmd/autotrace.rs:111` | 1 | 0 | Autotrace renderer |
| 7 | `crates/engine/src/cmd/batch.rs:100` | 50 | 13 | Atomic rollback |
| 7 | `crates/engine/src/cmd/blender.rs:66` | 3 | 2 | Blender export guard |
| 7 | `crates/engine/src/cmd/content_fill.rs:345` | 4 | 1 | Fill renderer |
| 7 | `crates/engine/src/cmd/create.rs:62` | 2 | 2 | Built-in 3D instance |
| 7 | `crates/engine/src/cmd/edit.rs:385` | 1 | 1 | Property copy context |
| 7 | `crates/engine/src/cmd/effect.rs:13` | 150 | 316 | Apply registered effects and retire old routes |
| 7 | `crates/engine/src/cmd/essential.rs:878` | 4 | 4 | Template read with registry |
| 7 | `crates/engine/src/cmd/expr_tools.rs:5` | 25 | 2 | Nested effect paths and parameter state |
| 7 | `crates/engine/src/cmd/file.rs:45` | 66 | 7 | Project open, upgrade and save |
| 7 | `crates/engine/src/cmd/file_more.rs:120` | 8 | 4 | Save copy hooks |
| 7 | `crates/engine/src/cmd/focus.rs:70` | 1 | 0 | Focus evaluation |
| 7 | `crates/engine/src/cmd/frame_export.rs:43` | 1 | 0 | Export renderer |
| 7 | `crates/engine/src/cmd/import_project.rs:65` | 3 | 2 | Upgrade imported effects |
| 7 | `crates/engine/src/cmd/key_transform.rs:63` | 2 | 0 | Key timing |
| 7 | `crates/engine/src/cmd/keys_more.rs:85` | 10 | 3 | Audio evaluation |
| 7 | `crates/engine/src/cmd/layer/parent.rs:249` | 1 | 0 | Transform evaluation |
| 7 | `crates/engine/src/cmd/layer/transform.rs:85` | 1 | 0 | Transform evaluation |
| 7 | `crates/engine/src/cmd/layer_time.rs:201` | 1 | 0 | Transform evaluation |
| 7 | `crates/engine/src/cmd/liquify.rs:31` | 2 | 2 | Built-in liquify |
| 7 | `crates/engine/src/cmd/lottie.rs:43` | 2 | 1 | Lottie registry |
| 7 | `crates/engine/src/cmd/mask_interp.rs:182` | 1 | 0 | Tracking registry |
| 7 | `crates/engine/src/cmd/paint.rs:287` | 2 | 2 | Built-in paint |
| 7 | `crates/engine/src/cmd/path_nulls.rs:89` | 2 | 0 | Path evaluation |
| 7 | `crates/engine/src/cmd/paths.rs:381` | 1 | 1 | Path evaluation |
| 7 | `crates/engine/src/cmd/plugin.rs:1` | 98 | 0 | Plugin command definitions |
| 7 | `crates/engine/src/cmd/prop.rs:43` | 78 | 16 | Property and key edits |
| 7 | `crates/engine/src/cmd/puppet.rs:48` | 4 | 2 | Puppet evaluation |
| 7 | `crates/engine/src/cmd/quick_offset.rs:12` | 3 | 1 | Key gesture handling |
| 7 | `crates/engine/src/cmd/relink.rs:270` | 1 | 1 | Relink key test |
| 7 | `crates/engine/src/cmd/render_queue.rs:710` | 14 | 1 | Missing plugin policy |
| 7 | `crates/engine/src/cmd/rig3d.rs:43` | 7 | 5 | Rig evaluation |
| 7 | `crates/engine/src/cmd/roto_cmds.rs:253` | 6 | 5 | Built-in roto |
| 7 | `crates/engine/src/cmd/scene_detect.rs:22` | 4 | 1 | Detection renderer |
| 7 | `crates/engine/src/cmd/three_d.rs:434` | 4 | 0 | 3D evaluation |
| 7 | `crates/engine/src/cmd/timeline.rs:110` | 35 | 14 | Timeline, prerender and multi-file veto |
| 7 | `crates/engine/src/cmd/track.rs:449` | 1 | 0 | Tracking worker |
| 7 | `crates/engine/src/cmd/watch_folder.rs:64` | 2 | 0 | Watch render registry |
| 8 | `crates/engine/src/docs.rs:1` | 749 | 0 | Schema, identity and reads |
| 8 | `crates/engine/src/docs/edit.rs:1` | 789 | 0 | Typed edit lowering |
| 9 | `crates/engine/src/footage/lut_reload.rs:76` | 1 | 1 | LUT lookup test |
| 9 | `crates/engine/src/home/demo.rs:62` | 2 | 2 | Demo built-ins |
| 9 | `crates/engine/src/home/templates.rs:496` | 8 | 8 | Thumbnail renderer |
| 9 | `crates/engine/src/interchange/keyframe_text.rs:68` | 6 | 6 | Key text evaluation |
| 9 | `crates/engine/src/interchange/psd_import.rs:478` | 7 | 7 | PSD built-ins |
| 9 | `crates/engine/src/lib.rs:16` | 49 | 38 | Session plugin services |
| 9 | `crates/engine/src/menus.rs:14` | 148 | 26 | Dynamic menu population |
| 9 | `crates/engine/src/menus/tests.rs:239` | 217 | 0 | Menu checks |
| 10 | `crates/engine/src/output_guard.rs:893` | 26 | 4 | Export veto |
| 10 | `crates/engine/src/plugin_hooks.rs:1` | 254 | 0 | Hook dispatch and veto handling |
| 10 | `crates/engine/src/plugin_presets.rs:1` | 25 | 0 | Preset contract |
| 10 | `crates/engine/src/plugin_refs.rs:1` | 264 | 0 | Plugin references and compatibility |
| 10 | `crates/engine/src/plugin_refs/tests.rs:1` | 347 | 0 | Reference checks |
| 10 | `crates/engine/src/render_queue.rs:26` | 14 | 4 | Export context and lifecycle |
| 10 | `crates/engine/src/rq_tests.rs:283` | 1 | 1 | Exporter test interface |
| 11 | `crates/engine/src/session.rs:13` | 1 | 1 | Group and upgrade exports |
| 11 | `crates/engine/src/session/comps.rs:268` | 10 | 4 | Saved view |
| 11 | `crates/engine/src/session/edit.rs:180` | 116 | 9 | Undo groups and effect recovery |
| 11 | `crates/engine/src/session/render.rs:17` | 16 | 11 | Render registry |
| 11 | `crates/engine/src/settings/autosave.rs:197` | 8 | 3 | Autosave filtering |
| 11 | `crates/engine/src/settings/config.rs:61` | 7 | 0 | File store reads |
| 11 | `B/crates/engine/src/settings/prefs/dialog.rs:59` | 0 | 15 | Remove library preference routes |
| 11 | `B/crates/engine/src/settings/prefs/document.rs:322` | 0 | 1 | Remove library preference routes |
| 11 | `crates/engine/src/settings/session_settings.rs:309` | 37 | 4 | Dynamic shortcut settings |
| 11 | `crates/engine/src/settings/shortcuts.rs:156` | 60 | 4 | Plugin command bindings |
| 11 | `B/crates/engine/src/system.rs:2` | 0 | 1 | Remove legacy library |
| 11 | `B/crates/engine/src/system/library.rs:1` | 0 | 1431 | Remove legacy library |
| 11 | `crates/engine/src/system/perf.rs:123` | 2 | 2 | Built-in performance scene |
| 12 | `crates/engine/src/tests.rs:17` | 2 | 0 | Test modules and shared fixtures |
| 12 | `crates/engine/src/tests/blender.rs:19` | 1 | 1 | Test modules and shared fixtures |
| 12 | `crates/engine/src/tests/crypto_pick.rs:223` | 1 | 0 | Evaluation context |
| 12 | `crates/engine/src/tests/disk_cache.rs:114` | 12 | 12 | Registry cache keys |
| 12 | `crates/engine/src/tests/docs.rs:1` | 1258 | 0 | Document protocol coverage |
| 12 | `crates/engine/src/tests/effect_ranges.rs:164` | 1 | 1 | Effect lookup and migration checks |
| 12 | `crates/engine/src/tests/effects.rs:593` | 2 | 24 | Effect lookup and migration checks |
| 12 | `crates/engine/src/tests/export_overwrite.rs:348` | 84 | 0 | Export overwrite cases |
| 12 | `crates/engine/src/tests/greyed_params.rs:1` | 93 | 0 | Conditional parameters |
| 12 | `crates/engine/src/tests/lut_files.rs:90` | 1 | 1 | LUT invalidation |
| 12 | `crates/engine/src/tests/rig3d.rs:49` | 13 | 1 | Evaluation fixtures |
| 12 | `crates/engine/src/tests/roto.rs:658` | 13 | 3 | Evaluation fixtures |
| 12 | `crates/engine/src/tests/session.rs:821` | 1 | 1 | Restored view |
| 12 | `crates/engine/src/tests/settings.rs:11` | 214 | 2 | Settings and recovery |
| 12 | `crates/engine/src/tests/three_d.rs:438` | 1 | 0 | Evaluation context |
| 12 | `crates/engine/src/tests/timeline.rs:245` | 25 | 0 | Timeline checks |
| 13 | `crates/export/src/encode.rs:322` | 3 | 1 | Carry registry to export |
| 13 | `crates/export/src/lib.rs:153` | 1 | 0 | Carry registry to export |
| 13 | `crates/export/src/pipeline.rs:559` | 5 | 2 | Carry registry to export |
| 13 | `crates/export/tests/it/banding.rs:33` | 2 | 2 | Export test interfaces |
| 13 | `crates/export/tests/it/h264_gpu_yuv.rs:76` | 1 | 1 | Export test interfaces |
| 13 | `crates/export/tests/it/render_settings.rs:575` | 2 | 2 | Export test interfaces |
| 14 | `crates/expr/src/host.rs:342` | 1 | 0 | Propagate evaluation registry |
| 14 | `crates/expr/src/lib.rs:172` | 1 | 0 | Propagate evaluation registry |
| 14 | `crates/expr/src/sample.rs:29` | 6 | 2 | Sample cache identity |
| 14 | `crates/expr/src/tests.rs:55` | 91 | 17 | Expression effect cases |
| 14 | `crates/expr/src/tests/ae_layer_order.rs:13` | 2 | 2 | Expression effect cases |
| 15 | `crates/gpu/Cargo.toml:21` | 3 | 1 | Kit GPU dependencies |
| 15 | `crates/gpu/src/adv3d.rs:30` | 11 | 4 | 3D pipeline creation |
| 15 | `crates/gpu/src/context.rs:6` | 178 | 77 | Kit context and counters |
| 15 | `crates/gpu/src/counters.rs:1` | 153 | 0 | GPU accounting |
| 15 | `crates/gpu/src/effects.rs:4` | 132 | 33 | Mixed effect execution |
| 15 | `crates/gpu/src/fx_color.rs:201` | 2 | 2 | Registry LUTs |
| 15 | `crates/gpu/src/fx_depth.rs:320` | 1 | 0 | Upload accounting |
| 15 | `crates/gpu/src/fx_key.rs:96` | 18 | 9 | Fitted layer inputs |
| 15 | `crates/gpu/src/fx_plugin.rs:1` | 111 | 0 | GPU program execution |
| 15 | `crates/gpu/src/inpaint.rs:56` | 3 | 1 | Inpaint uniforms |
| 15 | `crates/gpu/src/lib.rs:60` | 57 | 8 | GPU plugin support |
| 15 | `crates/gpu/src/particles.rs:63` | 5 | 1 | Shared shader prelude |
| 15 | `B/crates/gpu/src/shaders/common.wgsl:1` | 0 | 633 | Remove local shader prelude |
| 16 | `crates/gpu/src/tests.rs:59` | 56 | 18 | GPU test wiring |
| 16 | `crates/gpu/src/tests/adjust.rs:140` | 32 | 0 | Adjustment checks |
| 16 | `crates/gpu/src/tests/adv3d.rs:123` | 6 | 4 | Evaluation context |
| 16 | `crates/gpu/src/tests/crypto_bench.rs:48` | 1 | 1 | Built-in test effect |
| 16 | `crates/gpu/src/tests/deferred.rs:72` | 20 | 0 | Deferred plugin pass |
| 16 | `crates/gpu/src/tests/footage_share.rs:76` | 4 | 4 | Upload counters |
| 16 | `crates/gpu/src/tests/fx_depth.rs:106` | 5 | 5 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_key.rs:238` | 1 | 1 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_lut.rs:153` | 1 | 1 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_noise.rs:288` | 4 | 4 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_pixel2.rs:76` | 2 | 2 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_sim.rs:28` | 2 | 2 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_stylize.rs:55` | 3 | 3 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_tone.rs:210` | 1 | 1 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_vr.rs:26` | 1 | 1 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/fx_warp.rs:91` | 1 | 1 | Effect fixtures and GPU accounting |
| 16 | `crates/gpu/src/tests/init.rs:139` | 6 | 1 | Initialization tests |
| 16 | `crates/gpu/src/tests/mixed_stacks.rs:1` | 122 | 0 | Mixed stack coverage |
| 16 | `crates/gpu/src/tests/particles.rs:61` | 1 | 1 | Built-in test effect |
| 16 | `crates/gpu/src/tests/plugin.rs:1` | 657 | 0 | Plugin GPU checks |
| 17 | `crates/gpu/src/walk.rs:292` | 4 | 7 | Resident pass walk |
| 17 | `crates/gpu/src/yuv.rs:15` | 19 | 5 | YUV pipeline metrics |
| 18 | `crates/helper-host/Cargo.toml:3` | 1 | 2 | Retire generic effect helper path, keep video support |
| 18 | `crates/helper-host/src/blocklist.rs:12` | 4 | 2 | Retire generic effect helper path, keep video support |
| 18 | `B/crates/helper-host/src/client.rs:1` | 0 | 686 | Retire generic effect helper path, keep video support |
| 18 | `crates/helper-host/src/lib.rs:83` | 1 | 179 | Retire generic effect helper path, keep video support |
| 18 | `crates/helper-host/src/protocol.rs:1` | 4 | 160 | Retire generic effect helper path, keep video support |
| 18 | `B/crates/helper-host/src/serve.rs:1` | 0 | 240 | Retire generic effect helper path, keep video support |
| 18 | `crates/helper-host/tests/it/main.rs:1` | 9 | 294 | Retire generic effect helper path, keep video support |
| 18 | `B/crates/host/Cargo.toml:20` | 0 | 8 | Remove old host dependencies |
| 18 | `crates/host/src/app_dirs.rs:1` | 27 | 2 | App directories |
| 18 | `crates/host/src/lib.rs:73` | 7 | 29 | Drop old loading and forward export registry |
| 18 | `crates/host/src/tests.rs:343` | 4 | 2 | Export job fixture |
| 18 | `B/crates/host/tests/it/library.rs:1` | 0 | 385 | Remove legacy integration suite |
| 18 | `B/crates/host/tests/it/main.rs:9` | 0 | 2 | Remove legacy integration suite |
| 18 | `B/crates/host/tests/it/plugins.rs:1` | 0 | 440 | Remove legacy integration suite |
| 19 | `crates/keyframe/src/lib.rs:396` | 1 | 1 | Expose effective easing |
| 19 | `crates/lottie/src/import.rs:9` | 18 | 6 | Registry-aware Lottie import |
| 19 | `crates/lottie/src/tests.rs:63` | 40 | 20 | Registry-aware Lottie import |
| 19 | `crates/media/src/exr_planes/tests.rs:2241` | 1 | 1 | Built-in media fixtures |
| 19 | `crates/media/src/reads/tests.rs:146` | 2 | 2 | Built-in media fixtures |
| 20 | `crates/plugin-helper-bin/Cargo.toml:1` | 17 | 0 | Kit helper executable |
| 20 | `crates/plugin-helper-bin/src/main.rs:1` | 3 | 0 | Kit helper executable |
| 21 | `crates/project/Cargo.toml:20` | 1 | 0 | MIME dependency |
| 21 | `crates/project/src/build.rs:957` | 1 | 0 | Layer data default |
| 21 | `crates/project/src/comp.rs:5` | 3 | 1 | Temporal dependency tracking |
| 21 | `crates/project/src/dirty.rs:7` | 21 | 18 | Temporal dependency tracking |
| 21 | `crates/project/src/essential.rs:499` | 1 | 0 | Default state version |
| 21 | `crates/project/src/item.rs:127` | 5 | 0 | Plugin reference default |
| 21 | `crates/project/src/layer.rs:4` | 21 | 8 | Layer data and temporal reads |
| 21 | `crates/project/src/lib.rs:14` | 34 | 1 | Plugin records and data |
| 21 | `crates/project/src/plugin_data.rs:1` | 41 | 0 | Namespaced payloads |
| 21 | `crates/project/src/props.rs:9` | 54 | 2 | Parameter UI and state version |
| 21 | `crates/project/src/settings.rs:36` | 11 | 8 | Saved composition view |
| 21 | `crates/project/src/tests.rs:242` | 51 | 31 | Project persistence checks |
| 22 | `crates/raster/src/blur.rs:14` | 37 | 15 | Reuse blur output |
| 22 | `crates/raster/src/channels3d.rs:31` | 6 | 0 | Auxiliary plane names |
| 22 | `crates/raster/src/lib.rs:21` | 62 | 15 | Pixel operations and exports |
| 23 | `crates/render/src/accel.rs:6` | 10 | 8 | Accelerator contract |
| 23 | `crates/render/src/audio.rs:26` | 32 | 16 | Audio evaluation |
| 23 | `crates/render/src/cache.rs:24` | 161 | 73 | Layer cache identity |
| 23 | `crates/render/src/cache/dependencies.rs:4` | 43 | 31 | Dependency hashing |
| 23 | `crates/render/src/cache/value_hash.rs:1` | 220 | 0 | Value hashing |
| 23 | `crates/render/src/color.rs:24` | 2 | 17 | Color processing |
| 23 | `crates/render/src/disk_cache.rs:2065` | 18 | 12 | Disk identity |
| 23 | `crates/render/src/eval.rs:41` | 2 | 1 | Evaluation registry |
| 23 | `crates/render/src/footage.rs:155` | 6 | 0 | Cancellation |
| 23 | `crates/render/src/fx_host.rs:1` | 110 | 1 | Effect host reads |
| 23 | `crates/render/src/layers.rs:237` | 4 | 2 | Layer keys |
| 23 | `crates/render/src/lib.rs:33` | 4 | 1 | Renderer registry |
| 23 | `crates/render/src/masks.rs:25` | 92 | 23 | Mask rendering |
| 23 | `crates/render/src/pipeline.rs:8` | 303 | 57 | Frame and stack execution |
| 23 | `crates/render/src/reads.rs:71` | 18 | 8 | External file dependencies |
| 24 | `crates/render/src/shapes/tests.rs:356` | 3 | 1 | Layer keys |
| 24 | `crates/render/src/tests.rs:18` | 129 | 23 | Render fixture wiring |
| 24 | `crates/render/src/tests/audio_fx.rs:11` | 8 | 6 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/auto.rs:45` | 1 | 1 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/aux_channels.rs:44` | 2 | 2 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/collapse.rs:105` | 10 | 9 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/color.rs:241` | 2 | 2 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/footage_size.rs:125` | 42 | 1 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/frame_blend.rs:279` | 1 | 1 | Audio, acceleration and cache fixtures |
| 24 | `crates/render/src/tests/frame_cache.rs:1` | 210 | 0 | Frame reuse checks |
| 24 | `crates/render/src/tests/layer_keys.rs:1` | 237 | 0 | Layer key checks |
| 24 | `crates/render/src/tests/mask_feather.rs:125` | 2 | 2 | Built-in effect fixtures |
| 24 | `crates/render/src/tests/motion_tile.rs:34` | 4 | 4 | Built-in effect fixtures |
| 24 | `crates/render/src/tests/paint.rs:28` | 2 | 2 | Built-in effect fixtures |
| 24 | `crates/render/src/tests/quantize_fusion.rs:1` | 56 | 0 | Quantization fusion checks |
| 24 | `crates/render/src/tests/raster_clip.rs:283` | 4 | 4 | Render fixtures and cache keys |
| 24 | `crates/render/src/tests/stretch_limits.rs:14` | 6 | 3 | Render fixtures and cache keys |
| 24 | `crates/render/src/tests/time.rs:31` | 37 | 93 | Render fixtures and cache keys |
| 24 | `crates/render/src/text/tests.rs:202` | 2 | 2 | Render fixtures and cache keys |
| 24 | `crates/render/src/three_d/adv/tests.rs:822` | 4 | 0 | Render fixtures and cache keys |
| 24 | `crates/render/src/three_d/light.rs:17` | 3 | 1 | Serializable lighting |
| 24 | `crates/render/tests/motion_blur_probe.rs:59` | 2 | 2 | Built-in probe effect |
| 25 | `crates/script/src/model.rs:59` | 8 | 5 | Script effect lookup |
| 25 | `crates/script/src/tests.rs:781` | 88 | 0 | Script restrictions and behavior tests |
| 25 | `crates/script/src/tests/ui_more.rs:231` | 1 | 0 | Evaluation context |
| 26 | `crates/ui-egui/Cargo.toml:28` | 7 | 0 | Kit UI dependencies |
| 26 | `crates/ui-egui/examples/cache_bench.rs:25` | 72 | 1 | Scrub benchmark |
| 26 | `crates/ui-egui/examples/plugin_panels_bench.rs:1` | 77 | 0 | Panel benchmark |
| 26 | `crates/ui-egui/examples/snapshot.rs:98` | 1 | 0 | Snapshot installation |
| 26 | `crates/ui-egui/src/app.rs:43` | 5 | 1 | Workspace store |
| 26 | `crates/ui-egui/src/app/frame.rs:229` | 16 | 4 | Locale and lifecycle pump |
| 26 | `crates/ui-egui/src/app/gpu.rs:1` | 10 | 5 | GPU integration |
| 26 | `crates/ui-egui/src/app/screenshot.rs:84` | 1 | 1 | Panel identifiers |
| 26 | `crates/ui-egui/src/app/viewer_frames.rs:124` | 101 | 55 | Viewer cache and scheduling |
| 26 | `crates/ui-egui/src/audio.rs:453` | 17 | 7 | Audio registry |
| 26 | `crates/ui-egui/src/audio/live_tests.rs:48` | 1 | 0 | Audio registry |
| 26 | `crates/ui-egui/src/automation.rs:15` | 3 | 0 | Automation element metadata |
| 26 | `crates/ui-egui/src/color_picker.rs:76` | 123 | 0 | Color editor support |
| 26 | `crates/ui-egui/src/control.rs:326` | 39 | 9 | Control and layout routing |
| 26 | `crates/ui-egui/src/display_gpu.rs:27` | 7 | 2 | GPU display sources and checks |
| 26 | `crates/ui-egui/src/display_gpu/tests.rs:585` | 43 | 0 | GPU display sources and checks |
| 26 | `crates/ui-egui/src/dock.rs:58` | 146 | 10 | Dynamic panel identity |
| 26 | `crates/ui-egui/src/dock_ui.rs:37` | 127 | 30 | Dock placement |
| 26 | `crates/ui-egui/src/expression_diagnostics.rs:31` | 8 | 1 | Diagnostics evaluation |
| 26 | `crates/ui-egui/src/frames.rs:38` | 213 | 45 | Frame workers and cache checks |
| 26 | `crates/ui-egui/src/frames/tests.rs:67` | 350 | 93 | Frame workers and cache checks |
| 26 | `crates/ui-egui/src/header.rs:32` | 6 | 2 | Tool strip |
| 26 | `crates/ui-egui/src/hooks.rs:89` | 1 | 0 | Pen input hook |
| 26 | `crates/ui-egui/src/i18n.rs:23` | 6 | 40 | Localized UI and effects |
| 26 | `crates/ui-egui/src/i18n/effects.rs:132` | 16 | 15 | Localized UI and effects |
| 26 | `crates/ui-egui/src/i18n/ui.rs:10496` | 1 | 0 | Localized UI and effects |
| 26 | `crates/ui-egui/src/icons.rs:129` | 147 | 0 | Tool icons |
| 26 | `crates/ui-egui/src/lib.rs:75` | 5 | 0 | Pen exports |
| 27 | `crates/ui-egui/src/menus.rs:20` | 5 | 0 | Dynamic menu entries |
| 27 | `crates/ui-egui/src/menus/bar.rs:181` | 1 | 1 | Dynamic menu entries |
| 27 | `crates/ui-egui/src/menus/entries.rs:63` | 12 | 7 | Dynamic menu entries |
| 27 | `crates/ui-egui/src/menus/frontend.rs:74` | 42 | 23 | Route frontend events |
| 27 | `crates/ui-egui/src/menus/invoke.rs:5` | 45 | 12 | Panel invocation |
| 27 | `crates/ui-egui/src/menus/plugin_command_tests.rs:1` | 319 | 0 | Command routing checks |
| 27 | `crates/ui-egui/src/menus/plugin_commands.rs:1` | 90 | 0 | Command context |
| 27 | `crates/ui-egui/src/menus/shortcuts.rs:103` | 64 | 4 | Dynamic shortcuts |
| 27 | `crates/ui-egui/src/menus/tests.rs:964` | 14 | 44 | Menu behavior checks |
| 27 | `crates/ui-egui/src/native_menu.rs:401` | 63 | 2 | Native menu invalidation |
| 28 | `crates/ui-egui/src/panels.rs:41` | 50 | 1 | Panel registration |
| 28 | `crates/ui-egui/src/panels/dialogs.rs:734` | 8 | 6 | Dialog integration |
| 28 | `crates/ui-egui/src/panels/effect_controls.rs:41` | 2 | 0 | Overlay module |
| 28 | `crates/ui-egui/src/panels/effect_controls/editors.rs:242` | 1 | 1 | Curve editing |
| 28 | `crates/ui-egui/src/panels/effect_controls/panel.rs:198` | 73 | 9 | Render errors and controls |
| 28 | `crates/ui-egui/src/panels/effect_controls/plugin_overlay.rs:1` | 192 | 0 | Custom effect overlay |
| 28 | `crates/ui-egui/src/panels/effect_controls/rows.rs:246` | 197 | 27 | Parameter widgets |
| 28 | `crates/ui-egui/src/panels/effect_controls/viewer.rs:54` | 8 | 2 | Viewer effect resolution |
| 28 | `crates/ui-egui/src/panels/effects_presets.rs:661` | 5 | 4 | Preset browser |
| 28 | `crates/ui-egui/src/panels/forms.rs:515` | 46 | 39 | Forms |
| 28 | `crates/ui-egui/src/panels/fx_editors.rs:25` | 75 | 18 | Curve and gradient editors |
| 28 | `crates/ui-egui/src/panels/fx_widgets.rs:349` | 16 | 12 | Curve and gradient editors |
| 28 | `crates/ui-egui/src/panels/gradient_editor.rs:325` | 98 | 85 | Curve and gradient editors |
| 28 | `crates/ui-egui/src/panels/layer_panel.rs:113` | 2 | 0 | Layer and audio evaluation |
| 28 | `crates/ui-egui/src/panels/misc.rs:385` | 2 | 0 | Layer and audio evaluation |
| 29 | `crates/ui-egui/src/panels/plugin_store.rs:1` | 242 | 0 | Plugin manager |
| 29 | `crates/ui-egui/src/panels/plugin_tools.rs:1` | 199 | 0 | Viewer tool dispatch |
| 29 | `crates/ui-egui/src/panels/plugin_tools/tests.rs:1` | 736 | 0 | Tool tests |
| 29 | `crates/ui-egui/src/panels/plugin_view.rs:1` | 1045 | 0 | Panel runtime |
| 29 | `crates/ui-egui/src/panels/plugin_view/app_tests.rs:1` | 238 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/controls_tests.rs:1` | 169 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/frame_tests.rs:1` | 234 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/glide_tests.rs:1` | 98 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/input_tests.rs:1` | 336 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/list_tests.rs:1` | 58 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/panel_tests.rs:1` | 100 | 0 | Panel, context, input and placement tests |
| 29 | `crates/ui-egui/src/panels/plugin_view/places_tests.rs:1` | 244 | 0 | Panel, context, input and placement tests |
| 30 | `crates/ui-egui/src/panels/properties.rs:73` | 2 | 0 | Evaluation registry |
| 30 | `crates/ui-egui/src/panels/roto_tool.rs:114` | 2 | 0 | Evaluation registry |
| 30 | `crates/ui-egui/src/panels/settings.rs:1049` | 5 | 269 | Remove library UI |
| 30 | `crates/ui-egui/src/panels/text_panels.rs:66` | 52 | 1 | Text target handling |
| 30 | `crates/ui-egui/src/panels/timeline.rs:9` | 43 | 20 | Timeline context menus |
| 30 | `crates/ui-egui/src/panels/timeline/tests.rs:492` | 3 | 3 | Timeline context menus |
| 30 | `crates/ui-egui/src/panels/viewer.rs:202` | 34 | 7 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer/frame.rs:193` | 1 | 0 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer/geometry.rs:20` | 3 | 0 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer/shapes.rs:241` | 1 | 0 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer/tests.rs:200` | 136 | 0 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer/view.rs:14` | 33 | 55 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer_drop.rs:64` | 1 | 1 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewer_tools.rs:421` | 19 | 10 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/viewers.rs:25` | 128 | 24 | Viewer input, coordinates and texture handling |
| 30 | `crates/ui-egui/src/panels/waveform.rs:164` | 8 | 5 | Audio fixtures |
| 31 | `crates/ui-egui/src/prefs_live.rs:90` | 2 | 0 | Package drops |
| 31 | `crates/ui-egui/src/state.rs:696` | 11 | 0 | UI state |
| 31 | `crates/ui-egui/src/widgets.rs:191` | 22 | 1 | Parameter sliders |
| 31 | `crates/ui-egui/src/workspace_state.rs:8` | 40 | 5 | Workspace persistence and ID migration |
| 31 | `crates/ui-egui/src/workspace_state/legacy.rs:85` | 63 | 0 | Workspace persistence and ID migration |
| 31 | `crates/ui-egui/src/workspace_state/tests.rs:2` | 133 | 22 | Workspace persistence and ID migration |
| 32 | `crates/ui-egui/tests/fixtures/invoke-probe/Cargo.lock:1` | 122 | 0 | Invocation fixture |
| 32 | `crates/ui-egui/tests/fixtures/invoke-probe/Cargo.toml:1` | 13 | 0 | Invocation fixture |
| 32 | `crates/ui-egui/tests/fixtures/invoke-probe/src/lib.rs:1` | 36 | 0 | Invocation fixture |
| 32 | `crates/ui-egui/tests/fixtures/modal-key-probe/Cargo.toml:1` | 13 | 0 | Modal key fixture |
| 32 | `crates/ui-egui/tests/fixtures/modal-key-probe/src/lib.rs:1` | 19 | 0 | Modal key fixture |
| 32 | `crates/ui-egui/tests/it/main.rs:81` | 1 | 0 | Recovery module |
| 32 | `crates/ui-egui/tests/it/shared_docking_ui.rs:331` | 1 | 1 | Panel identity and automation checks |
| 32 | `crates/ui-egui/tests/it/ui_accessibility_audit.rs:164` | 2 | 2 | Panel identity and automation checks |
| 32 | `crates/ui-egui/tests/it/ui_agent_audit.rs:116` | 5 | 3 | Panel identity and automation checks |
| 32 | `crates/ui-egui/tests/it/ui_effect_controls.rs:1650` | 321 | 0 | Dynamic effect controls |
| 32 | `crates/ui-egui/tests/it/ui_fx_editors.rs:28` | 103 | 1 | Editors in session |
| 32 | `crates/ui-egui/tests/it/ui_locked_color.rs:40` | 15 | 8 | Color lock |
| 32 | `crates/ui-egui/tests/it/ui_menus.rs:78` | 1 | 1 | Favorites lookup |
| 32 | `crates/ui-egui/tests/it/ui_panel_focus.rs:209` | 1 | 1 | Panel identity |
| 32 | `crates/ui-egui/tests/it/ui_recovery.rs:1` | 61 | 0 | Autosave recovery |
| 32 | `crates/ui-egui/tests/it/ui_scrolling.rs:432` | 1 | 1 | Panel identity |
| 32 | `crates/ui-egui/tests/it/ui_viewer.rs:355` | 1 | 1 | Frame content key |
| 32 | `crates/ui-egui/tests/it/ui_viewers.rs:105` | 2 | 1 | Viewer and panel identity |
| 32 | `crates/ui-egui/tests/it/ui_visual_review.rs:34` | 2 | 2 | Viewer and panel identity |
| 32 | `crates/ui-egui/tests/it/ui_web_gpu_storage.rs:42` | 2 | 1 | Worker registry fixtures |
| 32 | `crates/ui-egui/tests/it/ui_web_offload.rs:34` | 6 | 1 | Worker registry fixtures |
| 33 | `B/docs/adr/0001-external-effect-helpers.md:1` | 0 | 73 | Remove helper ADR |
| 33 | `docs/agents.md:705` | 4 | 4 | Plugin, helper and control documentation |
| 33 | `docs/architecture.md:21` | 13 | 7 | Plugin, helper and control documentation |
| 33 | `docs/control-protocol.md:123` | 2 | 0 | Plugin, helper and control documentation |
| 33 | `B/docs/external-helpers.md:1` | 0 | 101 | Plugin, helper and control documentation |
| 33 | `docs/gaps.md:78` | 10 | 16 | Plugin, helper and control documentation |
| 33 | `docs/gpu-bench.md:1` | 60 | 0 | GPU benchmarking |
| 33 | `docs/plugin-build/decisions.tsv:1` | 160 | 0 | Build decisions, gaps and performance |
| 33 | `docs/plugin-build/known-issues.md:1` | 172 | 0 | Build decisions, gaps and performance |
| 33 | `docs/plugin-build/playbook.md:1` | 304 | 0 | Build decisions, gaps and performance |
| 33 | `docs/plugin-build/roadmap.md:1` | 81 | 0 | Build decisions, gaps and performance |
| 33 | `docs/plugin-build/speed.md:1` | 67 | 0 | Build decisions, gaps and performance |
| 33 | `docs/plugin-capabilities.md:1` | 64 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-cookbook.md:1` | 734 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-gpu.md:1` | 478 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-helper.md:1` | 401 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-quickstart.md:1` | 242 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-reference.md:1` | 1228 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-sdk.md:1` | 1405 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugin-system.md:1` | 267 | 0 | Capability, author and runtime guides |
| 33 | `docs/plugins.md:1` | 3 | 285 | Legacy publishing, settings and parity revisions |
| 33 | `docs/preferences.md:324` | 7 | 0 | Legacy publishing, settings and parity revisions |
| 33 | `B/docs/publishing-plugins.md:1` | 0 | 348 | Legacy publishing, settings and parity revisions |
| 33 | `docs/scripting-parity.md:8` | 5 | 5 | Legacy publishing, settings and parity revisions |
| 33 | `docs/target-app-parity.md:147` | 4 | 4 | Legacy publishing, settings and parity revisions |
| 33 | `docs/testing.md:5` | 11 | 1 | Test instructions |
| 34 | `B/examples/plugin-catalog/README.md:1` | 0 | 52 | Remove catalog sample and validator |
| 34 | `B/examples/plugin-catalog/example-entry.json:1` | 0 | 21 | Remove catalog sample and validator |
| 34 | `B/examples/plugin-catalog/index.json:1` | 0 | 1 | Remove catalog sample and validator |
| 34 | `B/examples/plugin-catalog/schema.json:1` | 0 | 54 | Remove catalog sample and validator |
| 34 | `B/examples/plugin-catalog/scripts/validate.sh:1` | 0 | 113 | Remove catalog sample and validator |
| 34 | `B/examples/plugin-catalog/validate.yml:1` | 0 | 47 | Remove catalog sample and validator |
| 34 | `B/examples/plugins/posterize-bands/Cargo.lock:1` | 0 | 7 | Remove posterize example |
| 34 | `B/examples/plugins/posterize-bands/Cargo.toml:1` | 0 | 18 | Remove posterize example |
| 34 | `B/examples/plugins/posterize-bands/src/lib.rs:1` | 0 | 93 | Remove posterize example |
| 35 | `nix/package.nix:112` | 3 | 1 | Linux and shared helper packaging |
| 35 | `packaging/env.sh:44` | 3 | 0 | Linux and shared helper packaging |
| 35 | `packaging/helper.sh:1` | 11 | 0 | Linux and shared helper packaging |
| 35 | `packaging/linux/flatpak-bundle.sh:61` | 2 | 1 | Linux and shared helper packaging |
| 35 | `packaging/linux/flatpak/ai.storyteller.effectcraft.bundle.yml:52` | 1 | 0 | Linux and shared helper packaging |
| 35 | `packaging/linux/flatpak/ai.storyteller.effectcraft.yml:59` | 2 | 1 | Linux and shared helper packaging |
| 35 | `packaging/linux/nfpm.yaml:74` | 3 | 0 | Linux and shared helper packaging |
| 35 | `packaging/linux/nightly-arch-cli-launch.sh:1` | 4 | 0 | Linux and shared helper packaging |
| 35 | `packaging/linux/nightly-arch-tar-test.sh:20` | 7 | 1 | Linux and shared helper packaging |
| 35 | `packaging/linux/nightly-arch-tar.sh:16` | 4 | 1 | Linux and shared helper packaging |
| 35 | `packaging/linux/nightly.sh:25` | 3 | 0 | Linux and shared helper packaging |
| 35 | `packaging/linux/package.sh:72` | 15 | 5 | Linux and shared helper packaging |
| 35 | `packaging/macos/Info.plist.in:80` | 31 | 1 | App declarations |
| 35 | `packaging/macos/entitlements-helper.plist:1` | 11 | 0 | macOS helper packaging and signing checks |
| 35 | `packaging/macos/nightly-lib.sh:6` | 9 | 4 | macOS helper packaging and signing checks |
| 35 | `packaging/macos/nightly-sign.sh:113` | 2 | 1 | macOS helper packaging and signing checks |
| 35 | `packaging/macos/nightly.sh:36` | 5 | 2 | macOS helper packaging and signing checks |
| 35 | `packaging/macos/nightly_sign_tests.py:4` | 86 | 5 | macOS helper packaging and signing checks |
| 35 | `packaging/macos/package.sh:61` | 9 | 5 | macOS helper packaging and signing checks |
| 35 | `packaging/nightly-archive-tests.py:35` | 2 | 1 | Nightly helper inclusion and tests |
| 35 | `packaging/nightly-archive.py:36` | 2 | 2 | Nightly helper inclusion and tests |
| 35 | `packaging/nightly-common.sh:39` | 3 | 1 | Nightly helper inclusion and tests |
| 35 | `packaging/nightly-release-tests.py:43` | 92 | 2 | Nightly helper inclusion and tests |
| 36 | `xtask/Cargo.toml:12` | 4 | 0 | Tool dependencies |
| 36 | `xtask/src/affected.rs:318` | 4 | 3 | Affected checks |
| 36 | `xtask/src/bench.rs:17` | 6 | 0 | Plugin benchmarks and CLI |
| 36 | `xtask/src/bench/plugins.rs:1` | 609 | 0 | Plugin benchmarks and CLI |
| 36 | `xtask/src/main.rs:1` | 13 | 4 | Plugin benchmarks and CLI |
| 36 | `xtask/src/readmes.rs:1` | 77 | 0 | README checks |
| 36 | `xtask/tests/check-fixture/Cargo.lock:1` | 122 | 0 | Check fixture |
| 36 | `xtask/tests/check-fixture/Cargo.toml:1` | 18 | 0 | Check fixture |
| 36 | `xtask/tests/check-fixture/plugin.json:1` | 10 | 0 | Check fixture |
| 36 | `xtask/tests/check-fixture/src/lib.rs:1` | 48 | 0 | Check fixture |
| 36 | `xtask/tests/it/bench_plugins.rs:1` | 102 | 0 | Tool integration checks |
| 36 | `xtask/tests/it/main.rs:5` | 2 | 0 | Tool integration checks |
| 36 | `xtask/tests/it/plugins.rs:1` | 65 | 0 | Tool integration checks |
