# W07 · Architecture challenge to API 4

Worker W07, 13 December 2026. Review only. No code built, no probe run, no file but this one written.
Reviewer stance: I must ship EffectCraft and FilmCraft first, then one text checker in WordCraft and DesignCraft.

## Evidence tags used here

| Tag | Meaning in this file |
|---|---|
| `paper` | Read in `docs/system` at the working tree on 13 December 2026, cited as file:line |
| `probe-old` | A measurement already recorded in this repository |
| `excerpt` | A web search result, URL listed, accessed 2026-12-13. **The page itself was not opened.** The integrator should open it before promoting the row to `public` |
| `hypothesis` | My unverified proposal or inference |

No row here is `measured` or `source`. All file paths are relative to `plugins-home/docs/system/`.

## 0. Verdict in five lines

1. The architecture is sound at its core: data-only manifests, host-run graphs, host-owned edits. Keep those.
2. The *first* SDK and kit are specified at the size of the *final* system. 65 kinds, 46 extension rows,
   212 limits, 13 permission families and 4 compute paths all gate the first glow. That is the main risk.
3. A text checker does not need host calls, a session actor or a transaction. Making it a pure call
   removes the hardest kit work from the first two proofs.
4. "One package, many hosts" holds for Processors and for one narrow Provider. It does not hold for
   Commands, Tools, Jobs, Hooks or Elements. The docs should say so.
5. Three runtime choices are premature for the first hosts: pinned wasmi replay, the native helper and
   guest WGSL. Defer them behind named measurements.

## 1. Complexity

### 1.1 Surface size, counted

| Surface | Count | Where | Tag |
|---|---:|---|---|
| Kinds in version 1 | 65 (17 Processor, 12 Provider, 1 Command, 7 View, 1 Tool, 1 Job, 3 Hook, 4 Element, 19 Asset) | `00-spine.md:483-493` | paper |
| Extension rows in the SDK table | 46 (41 live, 5 withheld, deferred or reserved) | `sdk.md:378-424` | paper |
| Builder rows (one kind each, some rows hold two methods) | 41 | `sdk.md:173-215` | paper |
| Builder modifiers | 28 | `sdk.md:221-250` | paper |
| `pub trait` declarations in sdk.md | 32 | `sdk.md` | paper |
| `pub struct/enum/trait/type/fn` in sdk.md | 280 | `sdk.md` | paper |
| Named limits | 212 | `limits.md` | paper |
| Permission families | 13 plus "none" | `00-spine.md:337-352` | paper |
| Document families | 12 plus the common node model and app commands | `00-spine.md:279-291` | paper |
| `craft-ext` commands | 13 | `00-spine.md:74`, D5 `decisions.md:13` | paper |
| Decisions and owner questions | 196 and 18 | `decisions.md` | paper |
| Words in sdk, document-api, permissions and engine | 137,186 | `wc -w` on those four files | paper |

The SDK says it has "Ten concepts" (`sdk.md:29-42`). The counts above are what a kit team must build
and keep consistent. No host has passed a delivery gate (`README.md:8`).

### 1.2 Concepts an author must learn: glow

Source: `sdk-examples.md:14-68`, `sdk.md:78-118`.

| # | Concept | Needed by glow? | Can go from the first SDK? |
|---:|---|---|---|
| 1 | Package id, name, licence in `Craft.toml` | Yes | No |
| 2 | Locale keys `entry.<id>.name`, `param.<id>.name` | Yes (`sdk-examples.md:10-11`) | Make optional: fall back to the Rust identifier |
| 3 | `#[derive(Params)]` with `range`, `soft`, `default`, `unit`, `static` | Yes | No |
| 4 | `Entry` trait | Yes | Yes: fold `Params` into the kind trait |
| 5 | `type Access = ()` | Boilerplate | Yes: a Processor never has access (`sdk.md:279`) |
| 6 | `type Ext = ()` | Boilerplate | Yes: express extensions as typed inputs (D2 below) |
| 7 | `Raster` kind trait | Yes | No |
| 8 | `type Inputs = Source` | Yes | Keep. It is the natural home for extensions |
| 9 | `PlanCx<'_, Self>` and `cx.params()` | Yes | No |
| 10 | `cx.px()` unit conversion | Yes | No |
| 11 | `Graph` and 9 node calls (`read`, `output`, `multiply`, `highlights`, `constant`, `empty`, `add`, `blur`, `add_light`) | Yes | No |
| 12 | `Plugin::new().effect(id, e).category(..)` | Yes | No |
| 13 | `export!` | Yes | No |
| 14 | `craft-ext build` then `pack` | Yes | Merge into one `craft-ext pack` |
| 15 | Kind, slot, offer and binding, to debug "not hosted here" | Yes | No, but one plain message suffices |
| 16 | Premultiplied linear `rgba32f`, reach, tile seams | Yes (`sdk-examples.md:70-72`) | No |

**16 concepts and about 36 API names. Four can go** (4, 5, 6, 14) and one can soften (2). Glow is
already close to minimal. The cost is not in the author's file. It is in the kit behind it. `paper`

### 1.3 Concepts an author must learn: text checker

Source: `sdk-examples.md:433-513`, `sdk.md:2197-2212`, `kinds.md:895-922`.

| # | Concept | Needed for DoubledWords? | Can go? |
|---:|---|---|---|
| 1-3 | Package, locale, `t!` messages | Yes | No |
| 4 | `Entry` with `Params`, `Access`, `Ext` | Yes | Fold into the kind trait |
| 5 | `Access = (text::SelectedText, Propose<text::ReplaceRange>)` | Yes | **Yes.** The kind already fixes the permissions: `document.read` and `document.propose` (`kinds.md:915`) |
| 6 | Feature flag `doc-text` | Yes (`sdk-examples.md:9`) | Yes when the checker uses only its paragraph |
| 7 | `TextChecker` trait with `check`, `resolve`, `learn` | Yes | Keep `check`. Defer `resolve` and `learn` |
| 8 | `ProviderCx<'_, Self>` | Yes | Shrink to params and locale |
| 9 | `Paragraph`: `text`, `starts_paragraph`, `ends_paragraph`, `anchor` | Yes | No. Edge evidence is the D190 safety rule |
| 10 | UTF-8 byte offsets inside one paragraph | Yes | No |
| 11 | `TextFinding::new(evidence, rule, message).fix(..)` | Yes | No |
| 12 | `cx.fix(label, \|tx\| ..)` closure | Yes | **Yes.** Replace with data (D3 below) |
| 13 | `Tx`, `tx.text()?`, `.replace(anchor, Fragment)` | Yes | **Yes.** A fix is "a list of text edits" (`kinds.md:904`) |
| 14 | `text::Fragment::plain` | Yes | Yes: a `String` for plain replacement |
| 15 | `Error::new(ErrorCode::TooLarge, ..)` and `fix.findings` = 128 | Yes | Keep the error. Let the host truncate and report |
| 16 | Stateful constructor `Fn() -> impl TextChecker` and `&mut self` | Yes (`sdk.md:191`) | **Yes.** It conflicts with D117 (C2 below) |
| 17 | Consent at enable for read and propose | Yes | No, but one kind-level line |
| 18 | Stale revision and exposed-edge semantics | Yes | No. The host enforces them |
| 19 | `RewriteRange` with `RewritePiece::Keep` for mixed styles | Second checker | Keep as a second `Fix` variant |

**19 concepts. Seven can go** (5, 6, 12, 13, 14, 16 and most of 8) **without losing a stated capability**,
because the host already owns application, staleness and tracked changes (`kinds.md:904-906`, `kinds.md:918-919`). `paper`

### 1.4 Minimal core: what ships in the first SDK

The first SDK hosts three kinds: `raster.effect@1`, `text.checker@1` and `asset.preset@1`.
Modules are import-free (`00-spine.md:175` already allows this). No host calls exist in version 0.

```rust
pub use craft_plugin_macros::{Params, ParamEnum};

pub trait Params: Clone + Default + Send + Sync + 'static {}

pub struct Plugin { }

impl Plugin {
    pub fn new() -> Self;
    pub fn effect<E: RasterEffect>(self, id: &'static str, effect: E) -> Self;
    pub fn text_checker<C: TextChecker>(self, id: &'static str, checker: C) -> Self;
    pub fn name(self, text: &'static str) -> Self;
    pub fn category(self, path: &'static str) -> Self;
}

pub trait RasterEffect: Send + Sync + 'static {
    type Params: Params;
    type Inputs: InputSet;
    fn plan(&self, cx: &PlanCx<'_, Self::Params>, inputs: Self::Inputs, g: &mut Graph) -> Result<Image>;
}

pub struct Source { pub source: Image }

pub trait InputSet: Sized { }
impl InputSet for Source { }

pub struct PlanCx<'a, P> { }

impl<'a, P: Params> PlanCx<'a, P> {
    pub fn params(&self) -> &P;
    pub fn px(&self, layer_pixels: f32) -> f32;
    pub fn time(&self) -> Ticks;
    pub fn info(&self, image: Image) -> ImageInfo;
}

#[derive(Clone, Copy)]
pub struct Image { }

pub struct Graph { }

impl Graph {
    pub fn empty(&mut self) -> Image;
    pub fn constant(&mut self, colour: Colour) -> Image;
    pub fn add(&mut self, a: Image, b: Image) -> Image;
    pub fn multiply(&mut self, a: Image, b: Image) -> Image;
    pub fn highlights(&mut self, src: Image, threshold: f32) -> Image;
    pub fn blur(&mut self, src: Image, radius_px: f32) -> Image;
    pub fn add_light(&mut self, base: Image, light: Image, strength: f32) -> Image;
}

pub trait TextChecker: Send + Sync + 'static {
    type Params: Params;
    fn prepare(&self, params: &Self::Params) -> Result<Prepared> { Ok(Prepared::empty()) }
    fn check(&self, cx: &CheckCx<'_, Self::Params>, para: &Paragraph<'_>) -> Result<Vec<Finding>>;
}

pub struct CheckCx<'a, P> { }

impl<'a, P: Params> CheckCx<'a, P> {
    pub fn params(&self) -> &P;
    pub fn prepared(&self) -> &[u8];
    pub fn language(&self) -> Option<&str>;
}

pub struct Paragraph<'a> { }

impl<'a> Paragraph<'a> {
    pub fn text(&self) -> &'a str;
    pub fn start(&self) -> Edge;
    pub fn end(&self) -> Edge;
    pub fn anchor(&self, bytes: core::ops::Range<usize>) -> Result<Anchor>;
}

pub enum Edge { ParagraphBoundary, Cut }

pub struct Anchor { }

pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub message: Text,
    pub evidence: Anchor,
    pub fixes: Vec<Fix>,
}

pub enum Severity { Error, Warning, Information, Hint }

pub enum Fix {
    Replace { label: Text, at: Anchor, with: String },
    Rewrite { label: Text, target: Anchor, pieces: Vec<Piece> },
}

pub enum Piece { Keep(Anchor), Replace(Anchor, String) }

pub struct Error { pub code: ErrorCode, pub message: Text }
pub enum ErrorCode { InvalidInput, TooLarge, Unsupported }
pub type Result<T> = core::result::Result<T, Error>;
```

Macros: `export!`, `t!`. Derives: `Params`, `ParamEnum`. Nothing else. `hypothesis`

**What the kit must build for this core** (`hypothesis`, sized against `00-spine.md:63-74`):

| Crate | First-core content | Deferred |
|---|---|---|
| wire | 3 kind schemas, param schema, plan IR with 8 nodes, finding and fix schema, `plugin.json` | 62 kinds, 46 extensions, family schemas |
| engine | Package verify, guarded Wasmtime, `InstancePre`, pool per (module, authority), budget of memory, work time, output size | Session actor, mailbox, host-call port, Job units, streams, live audio, native and replay runtimes |
| host | Two drivers, install store, per-entry enable, placement record | Gate beyond the two kinds' fixed reads, grants with scopes, store, blobs, locations |
| compute | CPU kernels for the 8 nodes, then GPU twins of the same 8 | Shader runner, validator, inference, FFT, optical flow |
| ui | Generated inspector, Plugins window, one consent line per kind | View runtime, canvas, overlays, replace |
| craft-ext | `new`, `pack` (build and pack), `inspect`, `test`, `run` | `offers`, `pin`, `bench`, `doc`, `dev`, `validate` merge later |

**Later layers, by name** (each is additive to the wire and needs no change to the first core):

| Layer | Adds | First consumer |
|---|---|---|
| `session` | The host import, the serial actor, `document.read` scopes, `command`, `ui.panel`, `ui.page`, D78 designer pages | EffectCraft designer, keyframe assistants |
| `data` | Placement data, blobs, the private store, `job` with units | Stabilise, tracker |
| `families` | Common node model and `motion`, `timeline`, `image`, … one at a time | `motion` in EffectCraft (`00-spine.md:306`) |
| `gpu-guest` | `asset.shader`, WGSL passes, `gpu-compute@1`, `draw@1` | Ripple, particles |
| `audio` | Pinned streams, live timing, `streaming@1` | SoundCraft keyed EQ |
| `native` | The helper and native variants | After an OS containment proof |
| `elements` | Elements, transfer, panel replacement | DesignCraft fields, FigCraft widgets |

## 2. Runtime choices

| Choice | Current text | Verdict | Evidence | Measurement that would overturn it |
|---|---|---|---|---|
| Wasmtime guarded with epochs on desktop, for all Wasm (D115) | `decisions.md:134`, `engine.md:611-653` | **Holds** | Epoch checks cost 1.28× on a 9-tap SIMD glow, 1.35-1.85× on tight SIMD loops (`research/engine-perf.md:147-160`) `probe-old`. Wasmtime docs describe epoch interruption as cheaper than fuel, about 10% slowdown, non-deterministic ([docs.wasmtime.dev/examples-interrupting-wasm](https://docs.wasmtime.dev/examples-interrupting-wasm.html)) `excerpt` | Shipping-config EffectCraft 4K export where custom-kernel effects exceed 1.5× native *and* the graph path cannot express them. Only then add an unguarded lane |
| Epochs, not fuel | `engine.md:623` | **Holds, weakly** | The local probe found fuel and epochs cost the same on vector loops (`research/engine-perf.md:156-160`, `:194-195`) `probe-old`. Public guidance says epochs are cheaper for scalar code `excerpt` | If fuel ≤ epoch +5% on the pinned Cranelift for the reference kernels, use fuel everywhere and gain deterministic replay in the same engine (see D5 below) |
| On-demand allocation, no pooling allocator | `engine.md:616`, `:630` | **Holds for now** | 7.3 µs `InstancePre` empty call (`engine.md:643`) `probe-old`. Wasmtime documents the pooling allocator with copy-on-write images as its fast-instantiation path ([docs.wasmtime.dev/examples-fast-instantiation](https://docs.wasmtime.dev/examples-fast-instantiation.html)) `excerpt` | Fresh-instance rate under C3 below. If per-tile or per-selection instantiation exceeds 5% of frame or check time, enable pooling with CoW |
| Pinned wasmi for replay and migration | `engine.md:2048`, `00-spine.md:165` | **Premature** | wasmi took 10.2× native on a 64-frame biquad (`research/engine-perf.md:168-170`) `probe-old`. wasmi 2.0 exists on docs.rs and an aggregator reports a 2.2× speed-up; I found no first-party release note ([docs.rs/crate/wasmi/2.0.0](https://docs.rs/crate/wasmi/2.0.0)) `excerpt`. A third engine adds a third parity target | A divergence class that Wasmtime with fuel cannot reproduce but wasmi can. Until one appears, replay on Wasmtime with fuel |
| Browser engine in a dedicated worker, Processors | `engine.md:2058-2110` | **Holds** | Fixed-width SIMD is in every major engine since Safari 16.4 ([caniuse.com/wasm-simd](https://caniuse.com/wasm-simd)) `excerpt` | A determinism-corpus mismatch between guarded Wasmtime and any browser for the same module |
| Browser, synchronous host calls for session entries | `00-spine.md:204-206`, D48 `decisions.md:56` | **Premature** | JSPI shipped in Chrome 137; Safari not supported; Firefox status conflicting ([caniuse.com/wf-wasm-jspi](https://caniuse.com/wf-wasm-jspi)) `excerpt`. The other route, `Atomics.wait` on a shared buffer, needs a cross-origin isolated page `hypothesis` | A wait or suspension path that passes on Chromium, Firefox and WebKit on the deployed page |
| `craft-wasm-1` excludes memory64 | `00-spine.md:178-181`, D3 `decisions.md:11` | **Holds** | SpiderMonkey reports memory64 as slower because of explicit bounds checks ([spidermonkey.dev 2025-01-15](https://spidermonkey.dev/blog/2025/01/15/is-memory64-actually-worth-using.html)) `excerpt`. Safari does not ship it ([caniuse.com/wf-wasm-memory64](https://caniuse.com/wf-wasm-memory64)) `excerpt` | An entry that needs more than 4 GiB of guest heap after tiling and blobs |
| Excludes threads and shared memory | `00-spine.md:180` | **Holds** | One thread already saturated memory bandwidth on full-frame glow bands (`research/engine-perf.md:162-165`) `probe-old` | A custom kernel whose per-tile work cannot be split by the host |
| Excludes relaxed SIMD | `00-spine.md:180` | **Holds** | A changed operation order already changed 17,044 of 196,608 values (`research/performance-review.md:44-58`) `probe-old` | None needed. Bit-exact output is a product promise |
| Custom core ABI, no component model | `00-spine.md:174-183` | **Holds** | WASI 0.3 was ratified in June 2026; browsers run components only through transpilation ([wasi.dev/releases/wasi-p3](https://wasi.dev/releases/wasi-p3), [bytecodealliance.org/articles/WASI-0.3](https://bytecodealliance.org/articles/WASI-0.3)) `excerpt` | Revisit when components run natively in all three browser engines, or when WIT bindgen would replace the wire codegen at equal call cost |
| Declarative host kernels (graph path) | `00-spine.md:239`, `:246` | **Holds, strongest choice** | Guest plan C was 1.01× of direct host code; guest pixels B were 8.3× (`research/performance-review.md:15`) `probe-old` | Graph planning plus validation above 5% of a 4K frame budget |
| Guest WGSL as a first-class core path | `00-spine.md:240`, `:253-256`, `:455` | **Premature** | WebGPU in Firefox started on Windows, with Linux still in progress ([web.dev/blog/webgpu-supported-major-browsers](https://web.dev/blog/webgpu-supported-major-browsers)) `excerpt`. Glow needs no guest shader `paper` | A first-two-host effect that host GPU kernels cannot express |
| Native helper | `00-spine.md:166`, `:457` | **Premature** | It stays off until each OS passes containment (`00-spine.md:457`). SIMD glow ran at 1.0-1.6× native (`research/engine-perf.md:150-153`) `probe-old` | A reference effect that misses its frame budget on guarded Wasm by more than 2× after tiling |

## 3. "One package, many hosts"

### 3.1 First proofs across 22 hosts

Source: `apps/README.md:56-128`, `roadmap.md:229-248`, `apps/lightcraft.md:633`. `paper`

| Reused bytes | Hosts whose first proof reuses them | Count |
|---|---|---:|
| Glow `raster.effect` (fixture or Lumen port) | EffectCraft, FilmCraft, PhotoCraft, LightCraft, VectorCraft, FigCraft, DesignCraft, DeckCraft | 8 |
| DoubledWords `text.checker` | WordCraft, MailCraft, NoteCraft (DesignCraft already counted) | 3 |
| Audio package | SoundCraft, LoopCraft | 2 |
| `material.node` package | MaterialCraft, TextureCraft | 2 |
| VectorCraft offset and SolidCraft nesting "where compatible" | StencilCraft | 1 |
| **No reuse in the first proof** | AniCraft (`expr.function` ease), GridCraft (`table.function`), PdfCraft (`doc.checker`), Craft Anything (`doc.checker`), CADCraft (hatch asset, snap), SolidCraft (sole `cad.feature` host, D100) | 6 |

**16 of 22 first proofs (73%) plan to reuse bytes.** Every reuse is a Processor or the narrow text
Provider. No first proof reuses a Command, Tool, Job, Hook, View or Element across hosts. `paper`

Four of the eight glow rows are weaker than "unchanged":

- VectorCraft runs a *painted* glow at two resolutions (`apps/README.md:73`). The source is rasterized vector art.
- DesignCraft compares glow "on screen and in PDF" (`apps/README.md:96`). Print may need CMYK. The entry
  defaults to `rgba32f` (`sdk.md:335`); the host converts or refuses (D93 `decisions.md:112`).
- LightCraft runs a separate `lumen-glow` port at the scene stage (`apps/lightcraft.md:628-633`).
- FigCraft compares desktop and browser (`apps/README.md:74`). That is two runtimes, so it is a
  cross-engine proof, not only a cross-host proof.

### 3.2 Where it fails

| Shape | Why one binary does not travel | Evidence |
|---|---|---|
| Command, Tool, Job | They call families or app commands. The SDK already has `cx.app::<effectcraft::App>()` returning `None` elsewhere and `.apps(&[..])` | `sdk.md:347-353` `paper` |
| Element | Layout, fallback metrics and print routes are per app | `00-spine.md:378-379`, D20 `decisions.md:28` `paper` |
| Session Provider with `workspace@1` | Reads beyond the paragraph depend on each document model | `kinds.md:907-908` `paper` |
| Families | Twelve families plus per-app commands; `motion` alone is the "first full family" | `00-spine.md:285-291`, `:306` `paper` |

**Recommendation.** State in the spine: one *package* is the distribution unit for all kinds. One
*binary behaving the same* is promised only for Processors and for projection-only Providers
(`text.checker`, `doc.checker` without workspace). Everything else is "same package, per-host entry". `hypothesis`

## 4. Contradictions that change an implementation decision

| # | Side A | Side B | Decision it changes |
|---:|---|---|---|
| C1 | The engine "Knows no kind and no app" (`00-spine.md:67`); new kinds do not change the engine (`00-spine.md:37-38`) | The engine owns stream areas for `streaming@1` (`engine.md:672`, `engine.md:781`), Job units (`engine.md:1832`) and live audio timing (`engine.md:1881`) | Which crate owns streams, units and audio deadlines. Put them in `craft-plugin-host` drivers or accept that the engine knows shapes |
| C2 | Providers are "constructed per document and may keep state between calls" (`sdk.md:2200-2201`); checker state is "Session (rule engine, caches)" (`kinds.md:913`) | Mutable guest state binds to an exact authority, including "a selected region"; a one-shot input uses a disposable instance (`engine.md:691-705`, D117 `decisions.md:136`) | Whether a selection change rebuilds the checker's rule engine. Resolve with D4 below: no guest state, host-cached `prepare` output |
| C3 | Pools reuse instances only for "identical admitted input scope"; a narrower tile grant needs a fresh instance (`engine.md:745-751`) | Authority includes narrower bindings such as "a selected region" (`engine.md:693-695`) | If a tile region counts as scope, every tile instantiates fresh. Rule: tile, time and channel are *work*, not *authority* |
| C4 | The non-blocking session protocol "makes the same protocol work in a browser worker" (`00-spine.md:204-206`) | Web session entries need a worker that can block or they bind as not hosted (D48 `decisions.md:56`); "Host calls need a tested wait or suspension path" (`00-spine.md:165`) | Whether FigCraft, MailCraft or NoteCraft web builds can host any session kind. Today: no, until C4's measurement passes |
| C5 | "One mechanism per need" (`00-spine.md:29-30`) | Four compute paths (`00-spine.md:235-242`), a code-free shader kind (`00-spine.md:497-498`), three runtimes plus a replay engine (`engine.md:2046-2048`) | How many execution paths the first kit qualifies. Answer: graph plus custom Wasm kernel only |
| C6 | A shader "needs a qualified device … No CPU twin is required" (`00-spine.md:247`) | Every output path, including the headless runner and CLI, goes through the same driver (`00-spine.md:474`); view canvases require a non-shader fallback (D6 `decisions.md:14`) | Whether a shader-only effect can export on a GPU-less CI runner. Either require a CPU twin or mark such entries "preview only" |
| C7 | Target 2,500 handwritten adapter lines (`00-spine.md:406-409`, `limits.md:284`) | EffectCraft and FilmCraft exceed it at L2; EffectCraft is estimated at 2,510 even with shared helpers (`adapter.md:1840-1843`) | The target is already missed on paper for both first hosts. Either raise it or shrink L2 (the minimal core above has no L2) |
| C8 | Step 2 of the plan: prove the video pair, *then* the checker (`README.md:26-28`) | The text gate requires F5 (`roadmap.md:86`) and runs the common provider through the EffectCraft text-layer slot with its L2 prerequisites (`roadmap.md:178`) | The checker waits for the whole video pair *and* EffectCraft L2. With a pure checker (D4 below) it can start after E3 |
| C9 | The SDK has "Ten concepts" (`sdk.md:29`) | Glow uses 16, DoubledWords 19 (§1.2, §1.3) | Documentation and onboarding. Count from a compiled example, not a table |

## 5. Ten decisions to reverse or simplify

Each row: current text, change, evidence, risk, refusal test. The refusal test must fail if the
simplified design loses a stated capability.

### D1. Ship three kinds, not 65

- **Current.** 65 kinds in nine shapes are "fixed for all chapters" (`00-spine.md:480-493`); D16 adds more (`decisions.md:24`).
- **Change.** The version-0 wire registry holds `raster.effect@1`, `text.checker@1` and `asset.preset@1`.
  Other kinds stay as design text under `kinds.md`, not as wire schemas, until a host starts its proof.
- **Evidence.** No host is qualified (`README.md:8`). The first four proofs need only these kinds (`README.md:24-28`). `paper`
- **Risk.** A later kind needs a wire change. D4 and D31 already make additions versioned (`decisions.md:12`, `:39`).
- **Refusal test.** Add `raster.transition@1` later. The diff touches only the registry, one driver and the
  SDK trait. The engine crate and the three existing schemas stay byte-identical, and old packages still bind.

### D2. Remove `Entry`; put extensions in `Inputs`

- **Current.** Every code entry implements `Entry { Params, Access, Ext }` (`sdk.md:266-283`, D51 `decisions.md:59`).
- **Change.** Each kind trait carries `type Params`. Processors have no `Access`. Processor extensions that
  add inputs (`temporal`, `aux-channels`, `sound`, `layers`) become input types, e.g. `type Inputs = (Source, Frames)`.
  Session kinds keep a typed `Access` when they arrive.
- **Evidence.** `Access` is always `()` for a Processor (`sdk.md:279`). Stable Rust lacks associated-type defaults
  (`sdk.md:128`), so every glow pays two dead lines. Most raster extensions are input forms (`sdk.md:380-387`). `paper`
- **Risk.** Non-input extensions (`interact@1`, `outputs@1`) need another spelling. Use builder modifiers that already exist (`sdk.md:241`, `:245`).
- **Refusal test.** An entry using a frame at another time without declaring it fails to compile. A slot
  without `temporal@1` reports "not hosted here: needs temporal@1" from the manifest alone.

### D3. Fixes are data, not transaction closures

- **Current.** A fix is built with `cx.fix(label, |tx| tx.text()?.replace(..))` (`sdk-examples.md:466-468`); D30 calls it a staged transaction (`decisions.md:38`).
- **Change.** `Fix::Replace { at, with }` and `Fix::Rewrite { target, pieces }`. The host turns an accepted
  fix into its own transaction.
- **Evidence.** The kind contract already says "each a list of text edits" and "the entry never commits it" (`kinds.md:904-905`). `paper`
- **Risk.** Structural fixes for `doc.checker` (tag-tree repair) need more variants. Add them with that kind.
- **Refusal test.** "teh cat" with a bold noun gives one tracked change to the article only. A fix whose
  first word changed is refused with `StaleRevision`. Both pass with no `Tx` type in the checker crate.

### D4. A text checker is a pure call with prepared state

- **Current.** Provider session entries are stateful per document (`sdk.md:2199-2212`) and run in the
  package session (`00-spine.md:122`, `:201`), under the actor of `engine.md:715-731`.
- **Change.** `check(&self, cx, para)`. Heavy state (dictionary, compiled rules) comes from `prepare(params)`,
  which the host caches by digest and params, exactly as a Processor's cached state (`engine.md:758`). No host calls.
- **Evidence.** The host already pushes admitted slices and owns staleness (`kinds.md:901-906`, `:918`).
  Authority-scoped instances make per-document state unreliable anyway (C2). `paper`
- **Risk.** A checker that learns a word in-session needs a host-owned word list. The host owns user lists already (`kinds.md:913`).
- **Refusal test.** Change the selection between two checks. The instance is retired. The second check
  returns identical findings and costs no more than the first warm check plus one instantiation.

### D5. Replay and migration on Wasmtime with fuel; defer wasmi

- **Current.** `ReplayRuntime` is wasmi pinned to one version (`engine.md:2048`, `00-spine.md:165`).
- **Change.** Run captures and pure migration on Wasmtime with `consume_fuel(true)`. Keep the wasmi slot in
  the trait but ship no implementation.
- **Evidence.** Fuel and epochs cost the same on the measured kernels (`research/engine-perf.md:156-160`,
  `:194-195`) `probe-old`. wasmi is 10.2× native on the audio probe (`research/engine-perf.md:170`) `probe-old`.
  Browsers already give two independent engines for parity (`engine.md:2393`) `paper`.
- **Risk.** A Cranelift bug replays identically and hides itself. The browser corpus still catches it for web targets.
- **Refusal test.** The determinism corpus is byte-equal between guarded Wasmtime, fuelled Wasmtime and
  one browser engine. A deliberately divergent capture is flagged at its first differing `sequence`.

### D6. Native helper out of the first kit

- **Current.** "Designed in full, off until each OS passes its containment tests" (`00-spine.md:457`); O14 on (`decisions.md:248`).
- **Change.** Keep `native/<target>` as a reserved archive path. No helper crate in the first kit milestones.
- **Evidence.** Guarded SIMD glow is 1.0-1.6× native and memory-bound on full frames (`research/engine-perf.md:150-165`) `probe-old`.
- **Risk.** A heavy third-party port (denoise) waits. Inference through the host service covers part of it (D66 `decisions.md:85`).
- **Refusal test.** A package with a native variant installs, shows "native code is not supported here",
  and its Wasm entries still enable and render.

### D7. Guest WGSL after the video pair

- **Current.** Plugin WGSL shaders are a first-class path (`00-spine.md:240`, `:455`, D39 `decisions.md:47`).
- **Change.** Host kernels run on GPU from day one. Guest shaders and `asset.shader` join in the `gpu-guest` layer.
- **Evidence.** Glow needs none (`sdk-examples.md:43-61`). Browser WebGPU coverage is partial on Linux ([web.dev](https://web.dev/blog/webgpu-supported-major-browsers)) `excerpt`. C6 is unresolved `paper`.
- **Risk.** Shader-only authors wait. Their entries are an `asset` kind that can be added without SDK changes.
- **Refusal test.** Glow runs fully on GPU with zero readback between passes (`00-spine.md:193-195`) and matches
  the CPU twin within the kind tolerance.

### D8. One implementation per slot in version 0

- **Current.** Keep eligible implementations per entry and slot, seal one per use (`00-spine.md:101-102`,
  D164 `decisions.md:183`, D196 `decisions.md:215`).
- **Change.** Without native or shader variants an entry has one implementation. Drop candidate selection
  until a second variant exists.
- **Evidence.** D196 exists only to decide whether two incomplete implementations can qualify a slot. `paper`
- **Risk.** Retrofitting selection later changes the placement pin. Reserve the variant field in the pin now.
- **Refusal test.** A saved placement records digest and variant `wasm`. Reopening on a machine with a
  hypothetical second variant never switches implementation silently.

### D9. Start the text pair after E3, not after F5

- **Current.** Text gate requires F5 (`roadmap.md:86`) and EffectCraft L2 (`roadmap.md:178`).
- **Change.** Run the checker in WordCraft and DesignCraft once Kit and E3 (guarded execution, isolation) pass.
  Drop the EffectCraft text-layer route from the gate.
- **Evidence.** With D3 and D4 the checker needs no session, gate, family or transaction from the video work. `hypothesis`
- **Risk.** Two app teams load the kit at once. The kit surface for a pure checker is the same as for a Processor.
- **Refusal test.** The checker passes every case in `roadmap.md:179-186` (clipped "the theater", stale fix,
  tracked undo, protected run) in both editors while FilmCraft is still before F0.

### D10. No common document model in the first SDK

- **Current.** Every app exposes a typed node tree; plugins can walk, query, watch and edit any app's
  document (`00-spine.md:281-284`); twelve families follow (`00-spine.md:285-290`).
- **Change.** Version 0 exposes only per-kind projections: image inputs for effects, paragraph slices for
  checkers. Add the common model with the `session` layer, starting from one family.
- **Evidence.** The roadmap already says the text pair need not wait for a full family (`00-spine.md:306-309`).
  Adapter L2 cost is what breaks the 2,500-line target (C7). `paper`
- **Risk.** Families designed one at a time drift apart. Keep the registry review that D178 already requires (`decisions.md:197`).
- **Refusal test.** Both first proofs pass with an adapter that implements no `doc` trait. A checker or
  effect that asks for a node handle fails to compile.

## 6. What is lost by this minimal core

This is a sequencing proposal, not a scope cut. It conflicts on its face with the owner's
"full capability, no deferrals" line (`../../goals.md`, trade-off 3, owner 2026-11-18). Stated plainly:

| Lost until its layer lands | Did API 3 have it? | Layer that restores it |
|---|---|---|
| Panels, tools, commands, tasks, hooks | Yes (`../../architecture.md`, Plugins row) | `session`, `data` |
| GPU passes written by the plugin | Yes, guarded (`00-spine.md:455`) | `gpu-guest` |
| Native code in the helper | Yes, partial containment (`00-spine.md:457`) | `native` |
| Designer pages, audio, elements, transfer | No | `session`, `audio`, `elements` |

No capability is removed from the design. The 17 API 3 reference packages stay on API 3 until their layer
lands, so no shipped behaviour is lost. Retirement already waits for equivalent replacements
(`README.md:170-173`). The owner should confirm that order: correct and proven in app come before
capability, and no API 4 host is yet proven (`README.md:8`). `paper`

## 7. Tests to run next

| Test | Settles | Tag |
|---|---|---|
| Compile glow and DoubledWords against a stub of §1.4 on stable Rust | Whether the signatures hold | hypothesis |
| Fuel vs epoch on the pinned Wasmtime for the five kernels of `research/engine-perf.md:147-153` | D5 | hypothesis |
| Fresh-instance count per 4K frame under the C3 rule | Pooling allocator need | hypothesis |
| Chromium, Firefox and WebKit wait path in a worker on the deployed page | C4 | hypothesis |
| Count real adapter lines for EffectCraft L1 with the minimal core | C7 | hypothesis |
