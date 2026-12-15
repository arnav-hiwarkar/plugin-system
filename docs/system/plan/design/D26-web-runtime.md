# D26 · Plug-ins in the PhotoCraft web build

> **Integrator note (Fable, 15 December 2026).** Task WB1, Opus 5.5 High, last written about 07:14 UTC. Recorded as
> delivered, not reviewed. The author could not open web pages, so every browser fact is from a search excerpt and is
> marked so; those facts need a primary-page check before any decision. The source trace of today's web path is first-
> hand. Its recommendation (guest modules in the browser's own engine in a Worker for filters, saved results shown and
> marked for everything else) goes to owner decision 7 with its deciding experiment. Its thresholds are the author's
> proposals.

15 December 2026 · task WB1 · pins: PhotoCraft `plugins-photocraft` `f488dbacd4bb`, EffectCraft `212e73e0a0af`,
FilmCraft `9a5b06ca4b9f` (all clean), kit `plugins-craft-extensions` `7c9c70be34e1` (old kit `68bd8c3e27f5`),
design docs at `plugins-home` `e837f7e`. **Draft, not reviewed; source reading, public pages and arithmetic only.**
Nothing was built, run or measured.

**Web access.** I could not open web pages directly in this run. Every public claim below comes from search-result
excerpts of the cited page, so each is **excerpt only**. The webassembly.org features table did not render in the
excerpt (it loads its table by script), so per-feature support there is **unknown**.

Labels: **[O]** observed at source · **[I]** inference · **[P]** proposal · **[B]** browser fact from a public page
(excerpt only) · **cited / arithmetic / estimate** on every number. Short file names mean PhotoCraft files:
`runtime.rs`, `apply.rs` and `registry.rs` are `plugins-photocraft/crates/plugins/src/…`; `plugin_cmds.rs` is
`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs`. D-numbers are `plugins-home` design chapters at
`e837f7e`; R08 is the RH3 review draft.

## 0. Answer

[O] The web build runs plug-ins today, with **wasmi compiled into the app's own WebAssembly** and run **on the
browser's main thread**. No browser engine, Worker or shared memory is involved. It has fuel and a memory cap. It has
no wall clock, no cancel, no persistence of installs, and no working file-picker install.
[P] Recommendation: **option (a)**. Run Processor entries (filters, smart filters, pure-compute jobs) in the browser's
own engine, in one dedicated Worker per package. `Worker.terminate()` is the cancel. Packages are stored by digest in
origin storage. Every entry that is not runnable on the web gets the **(d)** treatment: its saved result is shown,
marked, and never silently passed through.
Loss: panels and commands (session entries needing synchronous host calls), the CPU-budget determinism of fuel,
and shader routes on browsers without WebGPU. Deciding experiment: §6.3.

## 1. The present web path, traced

### 1.1 PhotoCraft

Each item: question · answer · source (paths under `plugins-photocraft/` unless named).

- **Web crate and target** · `photocraft-web`, eframe web runner with wgpu (WebGPU, WebGL2 fallback), wasm32-only
  deps · `apps/photocraft-web/Cargo.toml:2,32-39`.
- **Build** · Trunk, `wasm-release` profile, feature `heif`, `wasm-opt -z` · `apps/photocraft-web/index.html:7`,
  `apps/photocraft-web/Trunk.toml:1-6`. Packaged start: a boot module fetches gzip parts and streams them to the
  app loader · `apps/photocraft-web-boot/src/main.rs:1-20`.
- **How plug-ins reach it** · web deps → `photocraft-ui-egui` and `photocraft-engine` → `engine-core` →
  `photocraft-plugins` · `apps/photocraft-web/Cargo.toml:22,26`; `crates/engine-core/Cargo.toml:42`;
  `crates/ui-egui/Cargo.toml:31`.
- **Runtime** · wasmi 2.0 interpreter, `portable-dispatch`, compiled **into the app's own Wasm** (not the browser's
  engine) · `crates/plugins/Cargo.toml:3,21`.
- **Bytes arrive** · `plugin.install {"data": base64}` only; path and folder are refused on wasm32 ·
  `crates/engine-core/src/cmd/plugin_cmds.rs:181-211,239-242`.
- **Picker install** · Browse… asks the picker (`crates/ui-egui/src/dialogs/filter_dialog.rs:528-531`); the web
  picker answers with contents, not a path (`apps/photocraft-web/src/web.rs:616-643`); the dialog takes only
  `first_path()`, which is empty for contents (`crates/ui-egui/src/file_dialog.rs:118-125`,
  `crates/ui-egui/src/dialogs.rs:539-544`). So the field stays empty [I].
- **Other routes** · a typed `data` row, or a recorded action or script step carrying `plugin.install`
  (`plugin_cmds.rs:281`; `crates/engine-core/src/param_schema.rs:76`). Whether the dialog draws an editable `data`
  row is **unknown** (craft-libs rendering not read).
- **Validation** · size ≤ 32 MiB (cited), `\0asm`, code-section guard, wasmi strict limits, **any import refused** ·
  `crates/plugins/src/runtime.rs:47,192-214`.
- **Install runs guest code** · yes: instantiates, runs the start function, `pc_abi_version`, `pc_manifest` ·
  `runtime.rs:215-224,259-270`.
- **What the guest can call** · nothing: the linker is empty and imports are refused · `runtime.rs:208-214,267-268`.
- **Memory cap** · 512 MiB per instance via `StoreLimits` (cited); 1 memory, 4 tables, 1 instance ·
  `runtime.rs:48,261-263`.
- **CPU cap** · fuel 50,000,000 + 4,000 per sample per call, handed out in 20,000,000 slices (cited) ·
  `runtime.rs:17,51-52,274-297,324`.
- **Wall clock** · **none on wasm32**; the `Deadline` carries no time on the web · `runtime.rs:38-40,89-102,113-118`.
- **Cancel** · none from the user; the abort flag is set only by a failing sibling band · `runtime.rs:104-108`;
  `crates/plugins/src/apply.rs:136-142`.
- **Threads** · serial bands (`group = 1`), no rayon on wasm32 · `crates/plugins/Cargo.toml:23-25`;
  `apply.rs:145-156`.
- **Which thread** · `plugin.run` runs synchronously inside `Session::edit` (`plugin_cmds.rs:118-159`); on wasm,
  jobs run inline or in ~8 ms cooperative slices on the page thread (`crates/engine-core/src/jobs.rs:14-18,
  774-788`). So a run blocks the UI for its whole length [I].
- **Teardown** · a fresh wasmi instance per band · `runtime.rs:299-304`; `apply.rs:167-187`.
- **Failure** · errors become strings (`plugin_cmds.rs:25-27`); a smart-filter re-render maps absence **or
  failure** to `None`, which is pass-through (`plugin_cmds.rs:161-170`; `crates/engine-core/src/filters.rs:233-236`).
- **Panics** · `catch_unwind` guards a band (`apply.rs:185-187`), but on the web "a panic aborts the module"; the
  page shows "PhotoCraft stopped", and changes since the last save are lost [I] ·
  `apps/photocraft-web/src/web.rs:280-283,291-302`; `apps/photocraft-web/index.html` (`#photocraft_stopped`).
- **Stored where** · installs live in a process-wide in-memory map, **lost on reload** [I]
  (`crates/plugins/src/registry.rs:14-27`). Preferences are in `localStorage`, presets in IndexedDB
  (`apps/photocraft-web/src/web.rs:79,666-674`); there is **no plug-in storage**.
- **Saved record** · smart filter `{command:"plugin.run", params:{id, params}}`, with no digest or version ·
  `plugin_cmds.rs:145-154`.
- **Web smart cache** · stage cache budget 256 MiB on wasm32, 768 MiB native (cited) ·
  `crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:32-35`.
- **Hosting headers** · no CSP, no COOP/COEP; "PhotoCraft doesn't use SharedArrayBuffer"; cross-origin iframe
  embeds supported · `packaging/web/_headers:1-31`; `packaging/web/README.md:138-143,209-215`.
- **Public promise** · "One `.wasm` file works on macOS, Windows, Linux and the web" ·
  `docs/plugins.md:3-5,23-26,35-37`.

Present path in five lines:
1. Bytes come in as base64 through `plugin.install`. The picker and folder routes do not reach it on the web.
2. wasmi, compiled into the app's Wasm, validates the module. It refuses all imports and runs the guest once at install.
3. `plugin.run` runs synchronously on the page thread, one 1024 × 256 band at a time, with a fresh instance per band.
4. Limits: 512 MiB per instance and fuel per band. There is no wall clock and no user cancel.
5. Installs are not stored and vanish on reload. A smart filter whose plug-in is missing or fails renders as
   pass-through.

### 1.2 Worst-case cost of the present path at 4K (arithmetic)

- N = 3840 × 2160 = 8,294,400 px. RGBA8 plane = 33,177,600 B = 31.64 MiB. RGBA32F plane P = 132,710,400 B =
  126.56 MiB (arithmetic; P matches `plugins-home` D04 §3).
- Band width: `min(4 MiB, 512/2 MiB) / (256² × 4 ch × 4 B = 1,048,576 B)` = 4 tiles = 1024 px (`apply.rs:109-112`,
  arithmetic). Bands: ceil(15/4) = 4 per tile row × ceil(2160/256) = 9 rows = **36** (arithmetic).
- Fuel ceiling per band: 50,000,000 + 4,000 × (1024 × 256 × 4 = 1,048,576 samples) = 4,244,304,000. For 36 bands
  that is 152,794,944,000 instructions (arithmetic, upper bound; the edge bands are smaller). At an assumed
  100–500 M wasmi instructions/s inside a browser (estimate, unmeasured), a guest that stays just under budget
  holds the page thread for **about 5 to 25 minutes**, with no cancel (estimate).
- Pixel movements per run, counted from source: decode to f32 (`apply.rs:170`), `orig_full` clone (`:184`), into
  guest memory (`runtime.rs:316-319`), out of guest memory (`:330-334`), blend (`apply.rs:191-217`): 5 f32 passes.
  Then a tile copy, `write_region` and the merge copy (`apply.rs:158-160,226-236`): 3 native-format passes.
  - 4K 8-bit: 5 × 126.56 + 3 × 31.64 = **727.73 MiB moved** (arithmetic).
  - 4K 32F: 8 × 126.56 = **1,012.50 MiB moved** (arithmetic). Whether `surface.clone()` (`apply.rs:99`) is deep was
    not checked, so it is excluded.
- Transient resident memory per band: input 4 + clone 4 + guest ≥ 4 + blended output 4 + encoded tiles 1 (8-bit)
  or 4 (32F) = **17–20 MiB**, plus the output surface (arithmetic). wasmi's guest memory is heap inside the app's
  own linear memory. A hostile guest can grow it to 512 MiB, and **a Wasm memory never shrinks** [B4], so the tab
  keeps that footprint until reload [I].

### 1.3 EffectCraft and FilmCraft

- [O] **EffectCraft has a web build** (`plugins-effectcraft/apps/effectcraft-web/Cargo.toml:3`, which names OPFS,
  IndexedDB, Web Worker renders and a `window.effectcraft` API). Plug-ins are **compiled out** there:
  `effectcraft-plugin` gets its `wasm` feature (wasmi) only on non-wasm32 targets
  (`plugins-effectcraft/crates/host/Cargo.toml:23-25`). `load_wasm` then returns "WebAssembly plug-ins are not
  available in this build" (`plugins-effectcraft/crates/plugin/src/lib.rs:47-57,109-113`).
- [O] Precedent for option (a): EffectCraft's web build already runs renders in **independent Web Workers without
  shared memory**. Each worker instantiates the page's compiled module and may own a WebGPU device
  (`plugins-effectcraft/apps/effectcraft-web/src/worker.rs:1-19`). Cross-origin isolation is optional for the
  shipped build, and a shared-memory build "would require cross-origin isolation on every deployment"
  (`plugins-effectcraft/docs/web.md:25-31,222-227`).
- [O] **FilmCraft has a web build** (`plugins-filmcraft/apps/filmcraft-web/Cargo.toml:3`) and a wasm32 check and
  build in xtask (`plugins-filmcraft/xtask/src/main.rs:5,251,280`). No crate in it depends on a plug-in runtime
  (no `plugin`, `wasmi` or `wasmtime` in any `crates/*/Cargo.toml`, by search). No plug-ins on the FilmCraft web
  build.
- [O] Kit: `ext-core` "builds for `wasm32-unknown-unknown`" with no file system, network or clock
  (`plugins-craft-extensions/crates/ext-core/src/lib.rs:1-4`). `ext-store` unpacks to disk with `std::fs` and
  SHA-256 (`crates/ext-store/src/unpack.rs:11,14,140-160`), so a web store needs a non-file variant [I]. The
  old kit's host is Wasmtime 51 with Cranelift (`68bd8c3e27f5:crates/plugin-host/Cargo.toml:42`), which has no
  browser target [I, as D08 PC-G1].

So **only PhotoCraft loses something** when the old path goes. The design choice still binds EffectCraft and
FilmCraft if either web build ever offers plug-ins.

## 2. Desktop contract requirements against a browser tab

Desktop requirements come from `plugins-home` D04 §3-4, D13b §1-4 and D14 B. Browser facts were read
15 December 2026 (excerpt only); references are in §8.

Each item: desktop requirement · what a tab can provide · gap.

- **CPU budget** (epoch interrupt, 1 ms tick, D13b §3) · No interrupt or instruction budget for a running Wasm call
  was found in the JS API excerpt [B14]: **unknown, treated as absent**. A Worker can be killed from outside:
  `terminate()` "immediately" stops it [B2]. Fuel exists only if we interpret (wasmi) or instrument the module at
  install [I] · gap: wall clock and kill on the web, epoch on desktop.
- **Memory cap per instance** (`ResourceLimiter`) · `WebAssembly.Memory` takes `initial` and `maximum` in 64 KiB
  pages, at most 65,536 pages = 4 GiB on wasm32 [B3]. A module that defines its own memory sets its own maximum,
  so the host must refuse a module with no declared maximum, or one over the cap, at install, or else require an
  imported, host-made memory [I] · gap: an install-time check instead of a limiter callback.
- **Tab memory as a whole** · Chrome caps wasm32 at 4 GiB [B5]. A third-party report says about 500–700 MB in
  practice on 32-bit mobile Chrome [B5b]. Memory cannot shrink [B4]. A Worker's memory goes when the Worker ends
  [I] · gap: guest memory must live outside the app's linear memory.
- **No ambient capabilities** · A core module gets only what the import object passes, and core Wasm has no
  environment access of its own [B14] · no gap if the import object is empty or holds only `craft.host_call`.
- **Network barrier** · (1) No imports means no fetch (above). (2) CSP `connect-src` limits script fetches [B12].
  A Worker loaded from a URL obeys the CSP sent with its own script, while `blob:` workers inherit the page's
  [B13]. Compiling Wasm from bytes under a CSP needs `'wasm-unsafe-eval'` [B12]. Today the app sends **no CSP**
  (`plugins-photocraft/packaging/web/_headers`) · gap: defence in depth needs a CSP on the worker script.
- **Deterministic refusal** · Admission refusals (declared maximum, span, module shape) are deterministic in any
  engine [I]; a CPU refusal by wall clock is not · gap: budget refusals can differ between runs.
- **Per-call teardown** · A fresh `WebAssembly.Instance` per call gives a fresh memory; the old one is reclaimed by
  garbage collection at an unspecified time [I]. `terminate()` releases everything [B2, I] · gap: peak memory needs
  a worker recycle policy.
- **Plane loans without extra copies** (D13b §2.1-2.2, 0 in / 1 out) · `postMessage` transfer moves an ArrayBuffer
  without copying and detaches the sender's [B7]. A guest's own memory cannot adopt a transferred buffer, so there
  is at least one copy in and one out [I]. `SharedArrayBuffer` needs `COOP: same-origin`, `COEP: require-corp` and a
  secure context [B6] · gap: 4 copies per call without isolation, 2 with it.
- **GPU routes** (D14 shader, host kernels) · WebGPU in Chrome and Edge, Safari 26, Firefox 141 on Windows and 145
  on Apple-silicon Macs; Linux, Android and Intel Macs still pending on 25 Nov 2025 [B8]. Workers have
  `navigator.gpu` [B11]. Defaults: `maxBufferSize` 256 MiB, `maxStorageBufferBindingSize` 128 MiB [B9].
  `float32-filterable` is optional [B10]. PhotoCraft falls back to WebGL2
  (`plugins-photocraft/apps/photocraft-web/Cargo.toml:2`; `packaging/web/README.md:138-139`), which has no compute
  [I] · gap: shader route absent on WebGL2 browsers.
- **Permission gate in the host** (D13b §4.1) · The gate is host code and compiles into the app; `ext-core`
  already builds for wasm32 (§1.3) · no gap for the gate. The `files` family degrades to picker-lent bytes and
  downloads (`plugins-photocraft/crates/ui-egui/src/file_dialog.rs:118-125`).
- **Package pinning by content hash** · Origin storage (IndexedDB, OPFS) can hold bytes keyed by digest. Quota is
  per origin, and the browser may **evict** an origin's data unless storage is persistent [B15] · gap: a pinned
  package can vanish, so the placement must show "missing".
- **Kill is a certain stop** (D13b §1.3) · `terminate()` [B2] · same shape; respawn plus compile cost is unknown.
- **One Call per frame with a tile list** (D13b §2.3) · one `postMessage` per call; a transfer list moves several
  buffers [B7] · same shape.

## 3. Options

Common figures (arithmetic): 4K RGBA8 plane 31.64 MiB; 4K RGBA32F plane P = 126.56 MiB. "Copies" counts whole-plane
moves of guest input and output across the host–guest boundary only. Decode, encode and blend are the adapter's own
transformed writes, the same in every option, and are counted once in §1.2. Bands are 4 MiB as today unless stated.

### 3.1 (a) Guest module run by the browser engine in a dedicated Worker

- **Shape [P].** One Worker per installed package per tab, served from a same-origin URL with its own CSP
  (`default-src 'none'; script-src 'self' 'wasm-unsafe-eval'`; no `connect-src`) [B12, B13]. The Worker compiles
  the module bytes it is sent. For each call it creates an instance with an import object that is **empty** for
  Processors, gets bands as transferred buffers, and replies with transferred buffers. The page side is a
  cooperative job (`jobs.rs:14-18`) that polls the reply, so the UI stays responsive. Cancel is `terminate()` plus
  a respawn.
- **Artist gets.** Filters and smart filters at compiled speed, a responsive tab, a working Cancel and
  installs that survive reload (stored by digest).
- **Breaks.** Wall-clock budget only (no fuel), so a budget refusal is not reproducible. Session entries need
  synchronous host calls from the Worker, which need `SharedArrayBuffer` + `Atomics.wait` (cross-origin isolation
  [B6], against today's cross-origin embed support) or an async host-call ABI. JSPI support is **unknown**.
- **Copies.** Page memory → transfer buffer (1) → guest memory (1) → transfer buffer (1) → page memory, fused with
  check and blend (1) = **4 per call**. 8-bit with an RGBA8 layout negotiated (D08 §0): 4 × 31.64 = **126.56 MiB**.
  8-bit under today's f32 ABI, or 32F: 4 × 126.56 = **506.25 MiB** (arithmetic). With cross-origin isolation and a
  host-made shared memory imported by the guest: 2 copies, 63.28 / 253.13 MiB (arithmetic), at the cost of
  `COEP: require-corp` on every deployment.
- **Memory.** Per Worker in flight: transfer in 4 + guest in 4 + guest out 4 + transfer out 4 = **16 MiB** at
  4 MiB bands (arithmetic), plus the module, compiled code and the engine (unknown). With W Workers it is 16 W MiB.
  Guest memory lives **outside** the app's linear memory, so it is returned on terminate [I].
- **Cancel latency.** `terminate()` is "immediate" [B2]; the time to a responsive page is not measured.
  Respawn plus recompile of a ≤ 32 MiB module: **unknown**, estimate 50–500 ms.
- **Security.** The guest runs in the browser's own Wasm sandbox inside the renderer process, with no imports.
  A guest escape would be a browser bug and would reach that renderer process: the tab's documents and origin
  storage [I]. The network barrier is layered: no imports, the worker's CSP, and no API surface in the worker
  script.
- **First failing case.** A panel or command entry that calls `craft.host_call` and expects a synchronous answer,
  in a deployment without cross-origin isolation. Second: a guest declaring memory with no maximum is refused at
  install, though desktop would accept it under its limiter [I].

### 3.2 (b) An interpreter inside the app's own Wasm (today's route, moved to the kit ABI)

- **Shape [P].** Keep wasmi in `photocraft-web`, swap the ABI for the kit's, and slice calls by fuel into
  cooperative job steps with `call_resumable` (`runtime.rs:274-297`), checking a cancel flag between slices.
- **Artist gets.** What works today, plus a Cancel that responds within one slice and deterministic CPU
  refusals.
- **Breaks.** Interpreter speed: about 10–100× slower than native per instruction (cited, `docs/plugins.md:178`,
  native wasmi; the in-browser factor is unmeasured). Guest memory comes from the app's linear memory, which never
  shrinks [B4]. A 512 MiB guest raises the tab's footprint for good, and on mobile it risks the
  "PhotoCraft stopped" trap with unsaved work lost [B5b, I]. Bands run serially on the page thread.
- **Copies.** 2 per call (in and out of wasmi memory, `runtime.rs:316-334`): 8-bit with RGBA8 layout 63.28 MiB,
  8-bit f32 or 32F **253.13 MiB** (arithmetic).
- **Cancel latency.** One fuel slice of 20,000,000 instructions (cited, `runtime.rs:17`). At an assumed 100–500 M
  instructions/s, that is **40–200 ms** (estimate) once slicing exists; today it is the whole run.
- **Security.** Two sandboxes deep: the wasmi checks inside the app's Wasm inside the browser sandbox. A wasmi bug
  reaches the app's linear memory, meaning documents in the tab, but not other origins [I]. No imports, so no
  network.
- **First failing case.** Any heavy custom kernel at 4K. At 200 instructions per sample: 33,177,600 samples × 200 =
  6.64 × 10⁹ instructions (arithmetic), **13–66 s** at the assumed rate (estimate). Second: a guest growing to
  512 MiB on a mobile browser (estimate from [B5b]).
- **Variant (b-W) [P].** Run the interpreter in a Worker, as EffectCraft already runs its engine in Workers
  (§1.3). This adds terminate and memory return to (b) and keeps fuel, at 4 copies per call like (a).

### 3.3 (c) Shader-only and host-kernel-only tier, no custom CPU kernels

- **Shape [P].** The web accepts only entries whose plan is **static data**: a host-kernel graph, or packaged WGSL
  validated by Naga in the app (D14 "Shader guard"). No guest code runs at all. D04 §4 says planning is guest code,
  so this needs a declared "static plan" property in the SDK [I].
- **Artist gets.** Graph and shader effects on WebGPU browsers, with no CPU-code risk.
- **Breaks.** Every entry with a CPU kernel or code planning. The whole route is absent on WebGL2-fallback browsers
  (Firefox on Linux, Android and Intel Macs were still pending on 25 Nov 2025 [B8]). It also depends on desktop
  shipping the shader route first.
- **Copies.** Upload 1 + readback 1 when the layer is not GPU-resident: 63.28 MiB (8-bit) or 253.13 MiB (32F,
  arithmetic). A 4K 32F plane of 126.56 MiB fits the default 128 MiB storage binding with **1.44 MiB to spare**
  (134,217,728 − 132,710,400 B = 1,507,328 B; arithmetic, [B9]). A halo pushes it over.
- **Cancel latency.** Unsubmitted passes are dropped; submitted ones run to their fence (D13b §2.4). The device
  watchdog behaviour is **unknown**.
- **Security.** Naga validation plus the browser's own WebGPU validation; no guest code.
- **First failing case.** The PhotoCraft reference Invert written as a CPU kernel: today's only example plug-in
  (`plugins-photocraft/examples/plugins/invert-rs`) has no web path under (c).

### 3.4 (d) Reduced web offer: view saved results, no execution

- **Shape [P].** The web build has no runtime, install or run. It opens documents with `ext.filter` placements and
  shows the saved `SmartObject.cache` as the result of the pinned placement, marked "made on desktop". It refuses
  or offers "bake with saved result" for any operation that would re-render (Image Size, rotate, transform, mask
  edit, Replace Contents, Data Sets: D08 §2.2, R08 (c)). This needs D08 P1–P3: a typed failure, no cached
  pass-through, and the `rendition` record.
- **Artist gets.** Faithful viewing, printing and export of desktop work on the web; editing everything else.
- **Breaks.** Every plug-in edit on the web; any geometry change on a filtered smart object needs a bake.
- **Copies 0, memory 0, cancel n/a, security: nothing runs.** First failing case: Image Size on a document holding a
  live placement must refuse or bake, never re-render.

### 3.5 (e) No plug-ins on the web

- **Shape.** Compile the runtime out on wasm32, as EffectCraft does today (§1.3).
- **Artist gets.** Nothing plug-in related. Breaks: the documented promise (`docs/plugins.md:3-5`); a RULES 2
  regression per D08 PC-G1. Copies, memory and cancel: none.
- **First failing case.** After D08 P8, `ext.filter` is an unknown command on the web, so `unapplied_filters`
  lists it and `restore_unrendered` keeps and **scales** the saved cache through Image Size (D08 §2.4). The
  placement then shows resampled filter output with no mark [I]. (e) still needs (d)'s marking to avoid stale
  display.

### 3.6 Summary

| | Runs guest CPU code | Cancel | Copies 8-bit / 32F (MiB) | Fuel | Page thread free | Cost (estimate) |
|---|---|---|---|---|---|---|
| today | yes, wasmi | none | 727.73 / 1,012.50 moved in total | yes | no | — |
| (a) | yes, browser engine | terminate | 126.56 (RGBA8) or 506.25 / 506.25 | no | yes | 4–6 engineer-weeks |
| (b) | yes, wasmi | ≤ 1 slice, 40–200 ms est. | 63.28 or 253.13 / 253.13 | yes | sliced | 2–3 engineer-weeks |
| (b-W) | yes, wasmi in Worker | terminate | as (a) | yes | yes | 3–5 engineer-weeks |
| (c) | no | fence | 63.28 / 253.13 | n/a | yes | after desktop shader route, 4–8 weeks |
| (d) | no | n/a | 0 | n/a | yes | 1–2 weeks beyond D08 P3 |
| (e) | no | n/a | 0 | n/a | yes | days, plus (d)'s marking |

Costs are estimates for one engineer and exclude D08 P1–P3, which every option needs. The today row counts all
movements (§1.2); the other rows count boundary copies only.

## 4. Parity with the desktop, per entry kind PhotoCraft hosts

Under the recommended (a) + (d). Desktop availability follows D08 §6, §9 and D13b §4.2.

Each item: entry kind · web against desktop · how or why · cause class.

- **Filter (destructive, Processor)** · **degraded** · Same ABI and pixels expected. The budget is wall clock, not
  epoch; 4 copies instead of 0–2; bands serial per Worker · external dependency (browser API).
- **Smart filter** · **degraded** · As filter. Re-render is async. A placement whose package is absent or evicted
  shows its saved result, marked, never pass-through (§5) · external dependency, host change.
- **Live preview in a filter dialog** · **degraded** · Async preview through the same Worker; proxy factor as today
  (`plugin_cmds.rs:61-98`) · host change.
- **Job with private choices (held result)** · **degraded** · Pure-compute candidates run in the Worker. Held
  results do not survive reload unless stored. Jobs that read other layers need host calls, which are absent ·
  host change, external dependency.
- **Panel (session entry)** · **absent** · Needs synchronous `craft.host_call` from a Worker: `SharedArrayBuffer`
  and `Atomics` under cross-origin isolation [B6], or an async ABI · external dependency, policy (embedding).
- **Command (`document.edit`)** · **absent** · Same host-call cause · external dependency, policy.
- **Tool on canvas** · **same (absent on both)** · Desktop gap PC-G5 until P10 · host change.
- **Import format** · **same (absent on both)** · PC-G6 until P10. Bytes-in entries fit the Worker model later [I] ·
  host change, shared.
- **Export format** · **same (absent on both)** · PC-G6 · host change, shared.

Counts: **same 3** (all three absent on both), **degraded 4**, **absent 2** of 9 rows. Of the 8 kinds named in the
brief (filters, smart filters, jobs with choices, panels, tools, commands, import, export): same 3, degraded 3,
absent 2. Under (b) the counts match, but "degraded" adds interpreter speed. Under (c) filters and smart filters
are degraded to static-plan entries only. Under (d) and (e) every runnable kind is absent.

## 5. Saved documents across desktop and web

The record and rendition are D08's proposal: `SmartFilter.command = "ext.filter"`, with a `$ext` pin (placement,
package digest, entry, version, layout, state) inside the opaque `params`, plus `ContentM::Smart.rendition`
(D08 §2.1, §2.3). Rules [P]:

**Desktop → web.**
1. On open, recompute the rendition chain. If it matches, show the saved cache as a **qualified** result. Nothing
   runs.
2. If the pinned digest is in the web store and the entry is web-runnable (Processor, no host calls, layout
   offered), re-render only when the user or an operation asks, through the Worker.
3. If the package is absent, evicted [B15] or not web-runnable, set the placement state to **unavailable** with the
   reason ("not installed in this browser", "panel entries run on desktop only"). Keep showing the saved cache with
   a stale mark. Refuse or offer "bake with saved result" for every re-rendering operation (D08 §2.2 list, R08 (c)).
   Never store a pass-through stage (D08 P2).
4. **Never retarget.** The same id at another digest is not used silently. "Use installed version X" is an explicit
   user action that writes a new pin and is one undo step.
5. On save, preserve `$ext` and its unknown fields verbatim, and keep `rendition` unless this session re-rendered
   it. The rendition key is package, parameters, layout and source, **not runtime**. Add a producer runtime class
   to the placement state for audit [P]. Equality across runtimes is the claim §6.3 tests.

**Web → desktop.** The same rules apply in reverse: a digest installed on the web but not on desktop is
"unavailable", never pass-through.

**Legacy records.** Documents saved by today's web build carry `plugin.run` records with no digest
(`plugin_cmds.rs:145-154`). After P8 both sides take D08 §2.4's legacy read path. Before P8 there is a
**web-specific hazard**: installs vanish on every reload (`registry.rs:14`), so every plug-in smart filter is
"missing" after reload, and Image Size or rotate silently writes pass-through (D08 §2.2). This happens more on the
web than on desktop, which has a preference folder (`plugin_cmds.rs:216-242`) [I].

## 6. Recommendation for the owner sheet

### 6.1 Option

**(a) for Processor entries, (d) for everything else.** Browser-engine guests run in one dedicated Worker per
package: no imports, a same-origin worker script under its own CSP, terminate as the cancel, packages stored by
digest in origin storage, and placements that cannot run shown with their saved result and a mark.
Why not (b): it keeps fuel but keeps the guest inside the app's linear memory, which cannot shrink [B4], and on the
page thread. Why not (c) alone: it drops today's only example plug-in. Why not (e): it breaks a documented promise
and still needs (d)'s marking.

### 6.2 Cost and loss

- **Cost (estimate, one engineer).** 4–6 weeks:
  - Worker host shim and worker script; install-time checks (imports, memory maximum ≤ cap, exports); the
    cooperative-job bridge.
  - A store on IndexedDB or OPFS with `navigator.storage.persist()` requested [B15]; a non-file `ext-store`
    variant.
  - A picker install that uses picked contents (§1.1); a CSP on the worker script and a hosting note.
  - D08 P1–P3 are prerequisites, not counted.
- **Loss.** Panels and commands on the web (2 of 8 kinds). Deterministic CPU refusals. Shader routes on non-WebGPU
  browsers. Parallel bands unless several Workers are run. 4 copies per call instead of the desktop's 0–2.

### 6.3 Smallest deciding experiment (two to three days, one engineer, proposal)

1. **Build.** A throwaway web page in the PhotoCraft web build or a scratch copy (not merged). Two arms: (a) a
   browser-engine Worker, and (b-W) wasmi in a Worker, beside today's main-thread wasmi path as control.
2. **Inputs.** Two guests: the existing Invert (`examples/plugins/invert-rs`) and a 5 × 5 box blur. Images:
   4K RGBA8 and 4K RGBA32F.
3. **Measures.**
   - Pixel equality, bit for bit, against the desktop wasmi run of the same module and inputs.
   - End-to-end time per run.
   - The longest page frame during a run.
   - Time from Cancel to the next page frame, and to tab memory back at baseline.
   - Respawn plus compile time.
   - Peak tab memory, including after a hostile guest that grows memory to 512 MiB and loops forever.
4. **Browsers.** Chrome, Safari 26 and Firefox current. Record cross-origin isolation off.
5. **Decision rule.**
   - Take (a) if pixels are equal, the longest page frame is ≤ 50 ms, Cancel-to-frame is ≤ 100 ms and respawn
     is ≤ 500 ms.
   - Else take (b-W) if its per-run time stays within 2× of (a) at 4K 8-bit.
   - Else ship (d) and record the owner decision.

The rule's thresholds are proposals, not citations.

### 6.4 What must be true before the existing web path is removed (D08 P8)

1. A web replacement installs a package from picked file contents and keeps it across reload. Failing that, the
   loss is shown to the user at install.
2. L-024's test passes: one entry gives the same pixels in the web build and on desktop under the same declared
   limits (§6.3, step 3).
3. D08 P1–P3 are active in the wasm32 build too: a typed failure, no pass-through stage, and the rendition record.
   A web-saved document with legacy `plugin.run` records opens with its saved cache marked, and Image Size neither
   passes through nor scales it unmarked.
4. Desktop-to-web and web-to-desktop documents follow §5. A fixture with an absent package shows "unavailable" and
   refuses a re-render on both sides.
5. The owner decision on the web loss of panels and commands (and on cross-origin isolation, which would recover
   them) is recorded in `plugins-home` STATUS and LIMITS L-024.
6. `docs/plugins.md:3-5` and `packaging/web/README.md` say what the web offers. If (a) ships, the hosting note
   names the worker script's CSP.

## 7. Open items and requested investigations

- **I-1 Picker reachability (source and a click).** Confirm whether the Install dialog draws an editable `data` row
  on the web, and whether Browse… leaves the field empty there (§1.1). R08 marked picker parity untested.
- **I-2 Browser interrupt APIs.** Find a primary page on any engine-level instruction budget or interrupt for
  running Wasm, and on JSPI support. Either would change the fuel and host-call rows.
- **I-3 Guest-declared memory maximum.** Check that the kit's install validation can read and cap a module's
  declared maximum, and decide whether to require an imported memory instead (§2, §3.1).
- R08's other findings on D08 (stale stage, Image Size pass-through) apply to the web unchanged. They are not
  repeated here.

## 8. Public references (read 15 December 2026, excerpt only)

- [B1] webassembly.org feature table: https://webassembly.org/features (table not rendered in excerpt: unknown)
- [B2] MDN, Worker: terminate(): https://developer.mozilla.org/docs/Web/API/Worker/terminate
- [B3] MDN, WebAssembly.Memory() constructor:
  https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Memory/Memory
- [B4] WebAssembly design issue 1397 (no way to shrink memory): https://github.com/WebAssembly/design/issues/1397
- [B5] V8 blog, up to 4 GB of memory in WebAssembly: https://v8.dev/blog/4gb-wasm-memory
- [B5b] WebKit bug quoting the Chrome mobile practical limit (third-party claim):
  https://www2.webkit.org/show_bug.cgi?id=269937
- [B6] web.dev, COOP and COEP: https://web.dev/articles/coop-coep ; Chrome, SharedArrayBuffer updates:
  https://developer.chrome.com/blog/enabling-shared-array-buffer
- [B7] MDN, Transferable objects: https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects
- [B8] web.dev, WebGPU is now supported in major browsers (25 Nov 2025):
  https://web.dev/blog/webgpu-supported-major-browsers
- [B9] MDN, GPUSupportedLimits: https://developer.mozilla.org/en-US/docs/Web/API/GPUSupportedLimits
- [B10] Unity manual, WebGPU device features (float32-filterable as optional):
  https://docs.unity3d.com/Manual/webgpu-device-filter-limits-features.html
- [B11] MDN, WorkerNavigator: gpu: https://developer.mozilla.org/en-US/docs/Web/API/WorkerNavigator/gpu
- [B12] MDN, Content-Security-Policy: https://developer.mozilla.org/docs/Web/HTTP/Headers/Content-Security-Policy/ ;
  W3C CSP Level 3: https://www.w3.org/TR/CSP3/
- [B13] Chromium change "[CSP] Fix dedicated worker inheritance":
  https://chromium.googlesource.com/chromium/src/+/f7c475b89dc0281b63133497efefa6b6cc007c64
- [B14] W3C WebAssembly JavaScript Interface:
  https://www.w3.org/TR/2026/CRD-wasm-js-api-2-20260331/
- [B15] MDN, Storage quotas and eviction criteria:
  https://developer.mozilla.org/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria ; WebKit storage
  policy: https://webkit.org/?p=14403
