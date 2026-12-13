# W11 · Existing runtimes, EffectCraft output and consent

13 December 2026. Read-only inventory, no builds, launches or test execution. See [the inventory](W11-runtimes.tsv) for the repository, revision, mechanisms and test leads. Tests are source witnesses only.

## Findings and boundaries

**source** · Reviewed 21 host trees and one paper-only host. Seven trees implement Wasm plugin execution. Five use wasmi (EffectCraft, AniCraft, PhotoCraft, VectorCraft, FigCraft). Two use Wasmtime components (SolidCraft and opt-in Craft Anything). This count does not imply seven distributed builds have it enabled. Cargo.lock line numbers for those packages in that order are 8833, 7409, 9768, 9208, 8465, 8326 and 9129. Versions are locked resolutions. Each TSV entry supplies the implementation witness. StencilCraft separately pulls wasmi through VectorCraft. No direct guest call was found there.

**source** · Two hosts have production Boa bindings. EffectCraft's script and expression crates depend on Boa (crates/script/Cargo.toml:20, crates/expr/Cargo.toml:21, Cargo.lock:677). PdfCraft uses it for PDF and XFA JavaScript (Cargo.lock:696). AniCraft's Boa dependency is under dev-dependencies (crates/render/Cargo.toml:25–28, Cargo.lock:910). Its HTML player tests evaluate JavaScript (crates/render/src/html_tests.rs:169–179). VectorCraft runs its own vectorcraft-js (Cargo.lock:8684). SolidCraft uses Rhai for package generators (Cargo.lock:5313). GridCraft's Python cells retain source and cached values, with changed code blocked. The sandbox launcher call found outside the sandbox crate is the CLI self-check.

**paper** · Scope follows plugins-home docs/system/apps/README.md and RULES.md:5–16 at cd78a9fddd26. LoopCraft has no local checkout. Its two TSV rows cite the study file at that home revision. The reported app revision is ecb7062f08ea. Do not count its runtime as source-verified.

**source · search S** · In each local root listed in the TSV I searched Rust file names for plugin, plug-in, script, wasm, jsfl, vst, clap, extension, macro, js, action_set and automation, then ran this case-insensitive content scan. I checked Cargo.toml and Cargo.lock, then followed positive results into handlers, persistence and tests. The initial scan limited displayed line length. Follow-ups included CLI argument searches, macros, editor launchers, LISP, user-defined functions, JS, shaders and native loading.

```sh
rg -i -n ./ -e '\bplugin|plug.in\b|javascript|run_?script|execute_?script|\bmacros?\b|\.jsx?\b|\.wasm\b|vst3|wasmtime|wasmi|load_extension|dynamic_library|libloading::|\blua\b|\brhai\b|\bpython\b|\bjsx\b|boa_engine|\bwasm_plugin|user_script|eval_script|\.lsp\b' -g '*.rs' -g '!**/{vendor,vendored,third_party,external,third-party}/**' -M 250
```

The TSV groups entries sharing a runtime and grant model. It includes command files, document languages and adjacent external editor integrations so their costs remain visible. A host exposing commands to automation, built-in file codecs, ordinary imported artwork, project media and an egui framework Plugin implementation alone do not establish a loadable guest. A negative is a search result, never a guarantee. Relative repository paths start at the plugin-system workspace. Within a TSV row, crate shorthand such as engine/foo.rs means crates/engine/src/foo.rs at that row's revision. A bare line reference uses the named file or entry file. Only U2 traces all requested sinks. Other rows state the observed point of application, with later saves or exports of baked edits distinct from re-executing the guest.

## U2 · EffectCraft

**source** · All paths here are in plugins-effectcraft at `c365cc90aa69`. Paths beginning with a crate name expand to `crates/<name>/src/`. Arrows denote calls or queued work. These are reachable paths for enabled ordinary picture effects on a cache miss.

**No end-to-end coverage in a fresh CLI process.** The compositor can execute a registered module in preview and queue export, including GPU compositions. The CLI creates a loader but skips the desktop registration step. The effect lookup drops unknown IDs. Matching output for an unmodified project would prove nothing.

### Registration and dispatch

- Desktop `apps/effectcraft/src/main.rs:572,579–590` creates the host session, scans config/Plug-ins with `effect.plugins.load` and asks `library.loadInstalled` to load packages. The folder must exist. `host/lib.rs:102–114` supplies the native callback only when Wasm is available. `engine/cmd/effect.rs:37–60` reads each file and calls it. Library path and installed index are in `engine/system/library.rs:188–194,539–587`.
- `plugin/lib.rs:41–63` loader → load_wasm → WasmPlugin::new (`plugin/wasm.rs:121`) → register_plugin (`effects/plugin.rs:504–531`). Registration installs a process slot and a non-GPU EffectSpec whose function pointer selects that slot. The project keeps the effect string and property tree (`project/props.rs:171–195`). Opening a tree does not provide its module.
- Shared dispatch **D** is `render/pipeline.rs:820,909–923,954–963` run_effect_stack → filter enabled groups → filter_map(find) → CPU target for this spec. `effects/lib.rs:805–806,1311` searches built-ins then registered specs and calls spec.render → `effects/plugin.rs:530–531,706–733` trampoline → run_slot → render_v2 → `plugin/wasm.rs:334–350,164,206` ABI 1 or ABI 2. A missing spec falls out of the iterator. A render error records the error and returns the previous buffer. Neither branch proves the desired pixels reached the file. `render/cache.rs:799` checks temporal reads only.
- Ordinary CPU frame **C** is `render/pipeline.rs:624–636,654–682,695,734,759–776` comp_frame → comp_frame_noting_gpu_loss → comp_frame_with → comp_frame_cpu → draw_comp → `render/layers.rs:607,641,67–68` draw_layer → styled → `render/pipeline.rs:1650–1673,799–812` content_buf_timed → apply_effects_timed → effect_space_stack → **D**. Adjustment layers use `render/layers.rs:617,786` → `render/pipeline.rs:793–794`. Wireframe explicitly exits at `render/layers.rs:609–611`.
- GPU frame **G** uses `gpu/lib.rs:227–230,256–265,294,393–424` display, composition or YUV → `gpu/walk.rs:29–41,76,216–227,300–333,420,459` walk, draw layer, resident effects or adjustment → `render/accel.rs:386–396` → **D**. `gpu/effects.rs:203` implements the CPU callback on a GPU target. The plain picture shortcut excludes active effects (`gpu/walk.rs:366`). A declined accelerator can return to **C**. This trace does not certify every 3D, draft, cache or collapsed-layer case.

### Consumers

| Sink | Source path and result |
|---|---|
| Interactive desktop | `ui-egui/app/viewer_frames.rs:206–217,242–253` → `ui-egui/frames.rs:1611–1647,1999,2097–2100,2180–2260` request, worker miss, render_guarded → render_job → render_display **G** or comp_frame_cpu / comp_frame_scoped / comp_frame **C/G** → **D**. A disk hit can reuse pixels at :2041. |
| Desktop queue | `ui-egui/panels/render_queue.rs:610` → `engine/cmd/render_queue.rs:1304,837–855` renderQueue.render → `engine/render_queue.rs:705,772–790` start_render_with → run_work inline or spawned thread in the same process → :429,496–497 exporter.export_async → `host/lib.rs:47–76` → export below. Registered slots remain visible. |
| Native export worker | `export/lib.rs:241–248,311–325` export_async → export_with → image sequence :376–390, GIF :505–536, WebM `export/webm.rs:321`, AV1 `export/webm_av1.rs:81` or movie `export/encode.rs:396` → `export/pipeline.rs:597–607,845–866,585–587` frames → frame_on → frame_async_on → render_at → `render/passes.rs:86–110` → **C/G** → **D**. Both field times can render. H.264 packed planes at `export/pipeline.rs:889–911,928–949` take comp_frame_yuv420 → **G** before conversion. WAV/AIFF bypass picture effects by design (`export/lib.rs:323–324`). |
| Direct layered export | PSD/EXR `engine/cmd/frame_export.rs:220–236,116,165,50–80,33–45` → isolate full and per-layer frames → render_with → comp_frame → **C/G** → **D**. |
| CLI render and --queue | `apps/effectcraft-cli/src/main.rs:1016–1033,1097–1109` → session :522–546 → `host/lib.rs:136–142,102–114` → file.open or demo → optional renderQueue.add → renderQueue.render → same queue/export chain. **Bypasses automatic registration.** No desktop scan, no library load in wired_session, no preload argument there. --gpu only supplies an accelerator. --bridge is rejected for render at :1018–1019. Executing commands against a live desktop or loading in a persistent session is a different case. |
| CLI single PNG | `apps/effectcraft-cli/src/main.rs:865` → `automation/backend.rs:255–264,326–351` → headless render_rgba8_alpha or bridge render.frame (`ui-egui/control.rs:849–866`) → `engine/session/render.rs:189–196,73–77,9–18` → **C/G** → **D**. Only the owning process's slots count. |
| Save Current Preview | `engine/cmd/render_queue.rs:1009–1039` → exporter.export → `host/lib.rs:43–47,76` → same export_async chain. |
| Plug-in Library sample | `engine/system/library.rs:974–992` → `host/lib.rs:113` → `plugin/lib.rs:77–105` → `plugin/wasm.rs:334–335`. **Bypasses registration and D.** It constructs a temporary module, supplies default parameters and sample pixels and omits real neighboring frames. |
| Browser export worker | **Bypasses desktop loading.** `apps/effectcraft-web/src/app.rs:178–198` leaves plugin_loader at `engine/lib.rs:427` None. `engine/render_queue.rs:751–765` sends project JSON, footage and queue items. `apps/effectcraft-web/src/worker.rs:164–173,228–244,273` uses an independent Session → `engine/background/offload.rs:475–490` → `engine/render_queue.rs:407–426` → run_work → same export frame path. No module transfer or worker registration found. The native host activates Wasm only off wasm32 (`crates/host/Cargo.toml:23–25`). |

**source** · The queue's allowMissing branch checks footage at `engine/render_queue.rs:713–718`. `engine/system/library.rs:1093` can report missing effects separately (test `crates/host/tests/it/library.rs:236`). It does not register them at the CLI entry. A library sample or a successful queue status is insufficient evidence for a project render.

**hypothesis** · A discriminating test places an unmistakable channel swap in a saved comp, compares unmodified and processed pixels in fresh preview, CPU and GPU queues, and a new CLI process, then removes or corrupts the module and repeats. Require a missing-entry report before publication. Include a cache-warm run and a temporal neighbor. Existing witnesses at `crates/host/tests/it/plugins.rs:239,277,410` and `crates/plugin/src/tests.rs:158,305,455` cover loading, failure, determinism and neighbors. They do not establish this cross-process result.

## U8 · Input origin

**source** · Input kind is observable. Genuine human intent is not authenticated by the frame.

1. At egui `b9770908e0f3` and `f5025284445e`, `crates/egui-winit/src/lib.rs:2255,2869,2882,2065` filters a synthetic keyboard press, pushes AccessKit and pointer events and takes RawInput. The Wayland clipboard origin at :180–188,2074–2078 is batch-scoped for clipboard claims. It cannot attest an approval button. At local egui `9b9b66208b8c` compare :320,450–453,864–880 and `crates/eframe/src/native/wgpu_integration.rs:700`, `epi_integration.rs:423,349` (mutable app input hook and UI run).
2. Every inspected git pin below has public RawInput.events in `crates/egui/src/data/input/raw_input.rs:61` and `crates/egui/src/response.rs:188–189,433` combines synthetic activation with primary pointer click and allows focus requests. At b9770908e0f3 `crates/egui/src/context.rs:1339,1865–1876` exposes input mutation and sets FAKE_PRIMARY_CLICKED for focused keyboard activation or AccessKit click where enabled. At f5025284445e see :1319,1845–1856. Focus alone does not click. A pointer-only check still accepts indistinguishable injected pointer events and excludes keyboard users.
3. Craft UI at `842aedc3b7fd`, `crates/ui-contract/src/runtime/egui/input.rs:29–34,71–89,211–212,241–242`, drains and restores events, can hold them for later, and maps pointer, access focus and click. The sibling `fixture.rs:735` constructs the AccessKit event directly. `crates/ui-widgets/src/buttons/button.rs:92–124` turns keyboard/access activation into a count of one. This is evidence of constructibility, not a claim an existing isolated guest already controls the input queue.

**hypothesis · design consequence** · Reserve a host-owned approval surface with exclusive hit testing, focus, accessibility tree and input routing. Never let plugin views cover it, supply raw events, invoke consent through commands or replay a held press into it. Bind a new interaction after showing the prompt to its host window, exact package digest and grants, consume once and cancel on focus or request change. Keep trusted accessibility and keyboard routes. Use a separate protected host window/context if the shared frame cannot enforce those properties. Drawing an ordinary modal above guest content is insufficient. A separate window alone cannot establish physical origin against OS-wide injection or unrestricted in-process native code.

**source** · For the two registry pins I checked the locally cached egui and egui-winit 0.37.0 archives against both lockfile SHA-256 values (prefixes bec9144f49b7 and e4e449f4c4a2). The same public events and merged activation appear in src/data/input/raw_input.rs:61, src/response.rs:189,433 and src/context.rs:1764,1771. The bridge pushes both input kinds at egui-winit src/lib.rs:867,880 and filters synthetic key presses at :453. SolidCraft patches to vendor/egui (Cargo.toml:453 onward). Its paths below are under vendor/egui/crates/egui/src.

### Pin audit

**source** · Host revisions as in TSV. Columns give Cargo.lock package line @ commit, egui first, craft-ui second. All egui entries are 0.37.0 except the LoopCraft study. For Craft pins the three witness lines are input.rs Action::Click, fixture.rs synthetic request and button.rs output constructor as above. A star means the exact egui context.rs and egui-winit/src/lib.rs blobs were missing offline. RawInput and Response were checked at those pins. Craft sources read from local git objects of main/craft-libs `f7f1d8674d8f`, plugins-craft-libs `10b2df659eae` or the Cargo git object store by tree blob ID.

| Host | egui | craft-ui | Witness lines |
|---|---|---|---|
| EffectCraft | 3161@b9770908e0f3 | 1897@842aedc3b7fd | 242, 735, 108 |
| FilmCraft | 3455@c4550042e06a ∗ | 2515@51ae85bca957 | 310, 996, 108 |
| AniCraft | 2646@861d60a65c50 ∗ | 2007@75cec4842c5d | 306, 985, 108 |
| PhotoCraft | 3230@c4550042e06a ∗ | 2490@fe49a1892664 | 310, 996, 108 |
| LightCraft | 3247@07c20531f897 ∗ | 2405@cbb530cb7ab9 | 261, 985, 108 |
| VectorCraft | 2984@c81dc5608eb5 ∗ | 2312@6eb5aad6c738 | 310, 996, 108 |
| FigCraft | 2685@c4550042e06a ∗ | 1972@6086036ba1ad | 307, 996, 108 |
| MaterialCraft | 2243@079906a4e03f ∗ | 1595@038a272f9c08 | 306, 992, 108 |
| TextureCraft | 2271@c4550042e06a ∗ | 1607@6086036ba1ad | 307, 996, 108 |
| SoundCraft | 2441@c4550042e06a ∗ | 1790@33da5638d006 | 310, 996, 108 |
| DesignCraft | 2964@6efc317490d9 ∗ | 1902@586aec6c0f36 | 306, 996, 108 |
| WordCraft | 2950@c4550042e06a ∗ | 2231@823197fcff9e | 307, 996, 108 |
| DeckCraft | 2987@07c20531f897 ∗ | 2023@c7f3ca30aba6 | 261, 985, 108 |
| PdfCraft | 3123@f5025284445e | 2320@9888a585552d | 233, 616, 101 |
| GridCraft | 2172@b9770908e0f3 | 1526@842aedc3b7fd | 242, 735, 108 |
| MailCraft | 1944@registry | absent | registry context.rs 1764,1771 and response.rs 189 |
| NoteCraft | 1499@registry | absent | registry context.rs 1764,1771 and response.rs 189 |
| Craft Anything | 3194@399fc6e0ea65 ∗ | 2187@763a806e44bc | 306, 985, 108 |
| CADCraft | 2506@c81dc5608eb5 ∗ | 1877@85856141f162 | 310, 996, 108 |
| SolidCraft | 2150@path | absent | vendor/egui context.rs 1796,1803 and response.rs 189 |
| StencilCraft | 2353@14c39fed1817 ∗ | 1774@351401b89f3a | 306, 985, 108 |
| LoopCraft | paper · 0.36.2 registry | absent per study | apps/loopcraft.md:32 |

## Purge cost and document boundaries

**hypothesis** · Each row gives the capability to demonstrate before retirement and the failure to test, based on the source witnesses in the corresponding TSV rows. The cost describes the work qualitatively. Preserving unavailable records does not authorize an old plugin to execute. Command scripts, language semantics and external applications need an explicit scope decision if their entry points double as plugin hosts. No compatibility runtime is proposed.

| Host | Required replacement or boundary | Affected documents and failure mode |
|---|---|---|
| EffectCraft | Prove animated parameters, time and layer sampling, helper isolation, package discovery, preview and every output route above. Cover panels, startup and script actions separately from expressions. | A project keeps IDs and animated values even when lookup omits the effect. A rendered file may look plausible but omit pixels. Preserve expressions and opaque property groups through save. |
| FilmCraft | Preserve headless sequential edits, failure status and export completion. No guest loader identified. | External JSONL jobs can fail on removed command IDs. Lined scripts in projects are authored content. |
| AniCraft | Separate command undo, Test Movie frame actions, exporter bytes and sampled ease curves. Keep the AS3 subset and macro semantics. | Frame plugin ID and entry need an unavailable state. A sampled ease keeps values. Preserve unsupported script text and linkage. HTML already reduces plugin actions to markers. |
| PhotoCraft | Replace selection, alpha lock, channels, preview scaling, Smart Filter re-evaluation, actions, event triggers and droplets. Keep external SVG saves under host control. | Raster edits survive as pixels. Smart objects can silently skip plugin.run with missing id/params on recompute. Saved actions can lose a step. |
| LightCraft | Keep CLI script/control behavior and explicit external editor handoff. No guest VM identified. | Catalogue edits and external photos survive. Removing command or editor mappings breaks repeat jobs. |
| VectorCraft | Cover geometry and painted output, generation and regeneration, import/export, panels/events, grants, JS filters, Startup Scripts and ScriptUI. | Live effects can fall back to the original path. Generated groups keep their art but lose regeneration. Keep per-ID pluginData, transforms and params. Exporters may see all pluginData. |
| FigCraft | Replace directory installs and change approval, command restrictions, panel callbacks, widget input and timers, synced data and file-save requests. Resolve HTTP policy before promising parity. | Preserve figcraft.widget, figcraft.widget.state, layer metadata and document stores. Existing shapes alone cannot provide interactivity. |
| MaterialCraft | Keep batch execution and optional save. Replace the unsupported manager UI when introducing a real registry. | No persisted guest ID found. Test external batch files and saved package contents. |
| TextureCraft | Preserve headless project edits, baking, rendering and batch output guards. No guest loader identified. | External jobs depend on command IDs. No stored executable reference found. |
| SoundCraft | Demonstrate instruments and inserts, live preparation, state restoration before audio, transport, latency, automation, native editor behavior and offline bounce. Treat OS-native authority separately. | Sessions can lose their sound even if track layout opens. Retain plugin ID, parameter map and opaque state, including unknown or refused state. |
| LoopCraft (paper) | Verify a checkout first. Cost likely includes instrument and mixer slots, native UI, rescan, realtime scheduling, offline bounce and command scripts. | Hosted state and silent/pass-through fallback are reported only. Verify actual channel IDs, web behavior and offline output. |
| DesignCraft | Keep references to step results and one-step rollback for document edits. | External scripts can break on removed commands. No stored plugin ID established. |
| WordCraft | Keep session macro recording and CLI jobs distinct from field integration. Preserve citation round trips. | Removing the bridge strands citation and bibliography fields and preferences. Retain opaque macro-bearing document parts without assuming VBA execution. |
| DeckCraft | No loader removal supported by search S. Guard macro-bearing input. | Check original pptm remains intact on editing and Save As. No executable ID established. |
| PdfCraft | Keep event ordering, form calculations, validation, XFA snapshot semantics, disabled scripting and controlled viewer requests. | Embedded scripts are document semantics. Removing engines changes values, visibility, validation and printing. Exercise forms before save and after reopening. |
| GridCraft | Preserve typed macros, recorder/debugger, separate Automate script trust checks, formula lambdas, cached Python data and command files. | Workbook JSON, hidden names, formulas and cached cells are distinct records. Neither trust nor execution should follow merely from a successful parse. |
| MailCraft | No loader removal supported by search S. Keep message HTML inert. | No executable guest reference found. Do not reinterpret message content as an extension. |
| NoteCraft | No loader removal supported by search S. Preserve offline links and URL checks. | No executable guest reference found. Keep links as document data. |
| Craft Anything | Replace optional tools and checks plus discovery, consent and evidence semantics for external tools. Keep instrumentation and remote authority outside ordinary guests. | Settings and saved workflows can name vanished tools. Check failures currently produce a passing result. A required check must distinguish missing evidence from a passing verdict. |
| CADCraft | Preserve support-directory startup, LISP user commands, prompt interaction, entity access, undo, file roots and CLI .scr playback. | Existing entities survive. Routines defining commands and dependent external scripts stop working. Avoid executing sidecars merely because a drawing opens. |
| SolidCraft | Replace WIT entry worlds, file grants, import refresh and export, events, live face screens, tool declarations, themes, WGSL and generator packages. | Keep plugin files byte-for-byte, importer identity, screen face targets and generator metadata. Test a missing package on reopen, refresh and re-save before assuming a geometry dependency. |
| StencilCraft | Audit the embedded session and pinned dependency when replacing VectorCraft. No direct runtime entry found. | No direct ID confirmed. Test imported art with foreign fields and compare saved geometry and print/cut output. |

### Evidence that changes the removal order

- **source** · EffectCraft loose load uses a service read. Installed Library modules use three checked path components, a full read and a digest check (`crates/engine/src/system/library.rs:551–578@c365cc90aa69`). Fetch and install caps are not proof of bounded, no-follow startup reads. The script Socket bridge checks the file-write preference and can perform TCP operations (`crates/script/src/socket.rs:1–29@c365cc90aa69`). FigCraft grants HTTP explicitly (`crates/plugin/src/sandbox.rs:677@3edf3755897f`, `crates/engine/src/extensions/plugins.rs:566–585@3edf3755897f`). Under RULES 2 and 16 these network capabilities need an owner decision. Do not silently forward them.
- **source** · VectorCraft ordinary geometry falls back to the original path (`crates/effects/src/geometry.rs:576@98524ed58d7e`). Generated art runs only on request (`crates/engine/src/cmd/plugin_generated.rs:5–14,147,207@98524ed58d7e`). Whole-document exporters can read other plugins' stored data (`crates/doc/src/plugin_data.rs:4–8@98524ed58d7e`). In FigCraft, store changes synchronize and undo with the file (`crates/engine/src/extensions/plugin_store.rs:1–4@3edf3755897f`). Preserve ownership and access boundaries along with the bytes.
- **source** · SoundCraft's model re-exports the shared wire schema (`crates/model/src/lib.rs:1–7@6d26c3317e52`). At the actual craft-libs pin, `crates/scraft-format/src/mixer.rs:434–449@33da5638d006` stores plugin, params and state. `crates/mix/src/instances.rs:114–126@6d26c3317e52` excludes real third-party instantiation under cfg(test). Use the per-format integration witnesses in the TSV, including fixture state restoration, when planning a live test.
- **source** · Craft Anything's check error branch sets passed to true (`crates/ai/src/rebuild/kinds/plugin_check.rs:52–61@b8be97a8ce47`). Preserve useful check behavior without accepting this failure mode. Its component loader uses metadata followed by a path read. A pre-read size check alone does not bind the opened file.
- **source** · StencilCraft's VectorCraft pin differs from the writable mirror. The `crates/engine/src/lib.rs@6b3a6b8788eb` blob was unavailable in main/vectorcraft (HEAD `99fd2e891906`) but present in the local Cargo git store. Lines 124–129 include plugin session state. StencilCraft wraps that session. No direct installation path surfaced in its own code. This remains a dependency boundary, not an eighth verified host loader.

**hypothesis · next proof** · Run the EffectCraft cold-process comparison first. For each later host, open a saved fixture with the entry missing, save a copy, compare foreign records and output, then confirm that no retired code ran. Scope automatic approvals separately from document compatibility. Nothing here demonstrates parity in a running binary.
