# D18 · Gap resolutions, pass 1

> **Integrator note (Fable, 15 December 2026).** Task GR1, Opus 5.5 High, last written 07:02 UTC. Recorded as
> delivered, not reviewed. It reports three gaps closed on paper and online services blocked by policy. "Closed on
> paper" is not capability: task R18 is trying to break each closure. The integrator read one cited passage and
> confirms it: EffectCraft's layered EXR export writes each layer's image with no opacity or blend applied
> (`crates/engine/src/cmd/frame_export.rs` near 196 at `212e73e0a0af`). That defect exists without any plugin.
> Objections GR1-O1 to GR1-O5 are in the [queue](QUEUE.md). Licence questions go to task RL1.

15 December 2026 · task GR1 (gap resolution architect) · **draft, not reviewed.** Inputs: plugins-home
`919f5175d62d` (`RULES.md`; design `README`, `BRIEF`, `PARALLEL`, `D01`, `D03-merge`, `D04`, `D13a`, `cases.tsv`;
`00-spine`, `limits`, `decisions`, `kinds`, `document-api`, `sdk`), EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`. All three app HEADs were verified. The plugins-home checkout is at
`66db6e5300b1`, which differs from `919f517` only by adding `QUALITY.md` and 4 lines in `PARALLEL.md`, so home files
are cited at `919f517`. Nothing was built or run. Public sources were read on 15 December 2026.

Paths are repository-relative. EC = plugins-effectcraft, FC = plugins-filmcraft, PC = plugins-photocraft, H =
plugins-home at `919f517`. A statement marked *inference* was not read directly at source.

Other streams own these topics, and their findings bound the answers here: runtime placement and the native helper
(C1), GPU budgets and D13f (C2), EffectCraft stage fidelity, A2-O1 (H1), FilmCraft speed ramps and decoded identity,
A2-O2 (H2), and local model jobs, D13c (J1).

## 0. Verdicts

- **G1** (AE001, AE003, AE085, PR059, PR068, PR069; D13d; A1-O1): **closed by design** (expressible on paper,
  experiment named). The barrier is missing information plus a host capability; arity does not decide it. The native
  pair occurrence is deferred, not blocked.
- **G2** (AE092–AE095, PR083–PR087, PC077–PC083, PC112): open formats are **closed by design** (experiment named).
  Vendor SDK formats (PR083, PR087) are **blocked on an external dependency, preserved**. No host registry can hold
  an entry today. Patents and licences fall on the author.
- **G3** (AE053–AE083, AE097–AE100, PR001–PR017, PC075, PC101, PC118, PC121): the first-twenty slice is
  **closed by design** (experiment named). The full registry is **open, decisive experiment specified**. Native
  commands have no effect class, and FC has no transaction.
- **G4** (PC097, PC098, PR089–PR100, AE086, AE088, AE089, AE091, AE098): **blocked by policy, preserved** (RULES 16,
  D67, O12). A manual round trip is a separate claim, closed by design.

## 1. G1 · A result that depends on two layers, delivered in layers

**Claim and history.** X1 binds the second input as a layer parameter and defers a native pair occurrence (H
`plan/design/D03-merge.md:57`). A1-O1 asks for exact layered delivery or a refusal before writing (`:72`). D04 says
"Driver per layer for one-input effects. Two-input results: refuse or bake" (H `plan/design/D04-contract.md:50`).
Astra's A3 noted that isolation changes solo, opacity and blend and excludes adjustment layers.

**Evidence, EC `212e73e0a0af`.**
- **Isolation.** `isolate` renders the full frame, then each layer alone
  (`crates/engine/src/cmd/frame_export.rs:50-84`).
  - It excludes adjustment, guide and environment layers and follows solo (`:57`).
  - On a clone it solos the target (`:66`) and forces blend to Normal (`:71`).
  - It forces opacity to 100 and drops keys and expression (`:72-76`).
- **PSD.** Modes Photoshop lacks become Normal (`:91-97`). Opacity is stored in 8 bits (`:137`).
- **EXR.** `layered_exr` writes each layer's pixels without blend or opacity (`:196-199`), so a 50% layer arrives at
  100%. This is a native defect that predates any plugin.
- **Peer lookups ignore solo.** `FxHost::layer` (`crates/render/src/fx_host.rs:70-86`) calls `EvalCtx::layer`
  (`crates/render/src/eval.rs:172-174`), which calls `Comp::layer` over all layers
  (`crates/project/src/comp.rs:237-239`). The plugin path reads the layer named by a parameter
  (`crates/effects/src/plugin.rs:665-667`). Track mattes resolve the same way (`crates/render/src/layers.rs:741-742`).
- **The drawn list does apply solo** (`crates/render/src/accel.rs:309-316`).
- **Backdrop-dependent drawing.** A consecutive 3D run is drawn as one depth-sorted pass
  (`crates/render/src/pipeline.rs:761-773`). Preserve Transparency and non-Normal modes composite against the backdrop
  (`pipeline.rs:460-471`, `layers.rs:544`).

**First failing step.** `frame_export.rs:57` drops adjustment layers, and `:71-76` drop blend and opacity. Neither
depends on arity. A two-input effect bound by layer parameter never fails isolation: A's isolated render already
holds what it read from B, because the peer lookup ignores solo.

**Chain of causes.**
1. Layered delivery is correct when recomposing the delivered layers in the target format's model gives the
   composite. EC never checks that relation (`frame_export.rs:115-141`, `:165-209`).
2. Recomposition fails when a layer's contribution depends on its backdrop (adjustment, Preserve Transparency,
   non-Normal mode) or on a 3D scene (shadows, intersections). It also fails when the format cannot state the
   operation: a mode PSD lacks, or any mode or opacity in EXR.
3. A peer read or matte makes A′ depend on B, not on the backdrop. Under Normal-over, comp = A′ over B = recomposed.
   Only downstream editability is lost: editing B elsewhere does not update A′.
4. The actionable cause is an export route with no *delivery units* and no recomposition check. That is missing
   information plus a host capability, not a guest contract.

**Minimal local fix (EC, about 80 lines).**
- Bake opacity into the premultiplied EXR layer pixels; for Normal this is exact.
- Refuse before writing when an adjustment layer, Preserve Transparency, an unstated mode or a lit 3D run is present,
  and name the layer. The cost: every comp with an adjustment layer is refused.

**General solution: delivery units and a recomposition certificate.** It treats native and plugin layers the same.

```rust
enum Coupling {                // why a layer cannot be delivered on its own
    Backdrop,                  // adjustment, Preserve Transparency, collapsed precomp with matte or mode
    Format(BlendMode),         // mode the target format cannot state (PSD: no key; EXR: any non-Normal)
    Scene,                     // member of a 3D run with lights, shadows or intersections
}
enum Dependency { Peer { from: LayerId, to: LayerId, stage: Stage }, Matte { from: LayerId, to: LayerId } }
struct Unit { bottom: usize, top: usize, members: Vec<LayerId>, why: Vec<(LayerId, Coupling)> }
struct LayeredPlan { format: LayeredFormat, units: Vec<Unit>, deps: Vec<Dependency> }
struct Certificate { tolerance: Tolerance, max_error: f32, units: Vec<Digest>, composite: Digest }
enum LayeredOutcome {
    Written { plan: LayeredPlan, cert: Certificate },
    Merged { plan: LayeredPlan, cert: Certificate, merged: Vec<Unit> },   // user accepted fewer layers
    Refused { unit: Unit, max_error: f32 },                                // certificate failed: write nothing
}
```

How the planner works:
1. Walk the drawn list from bottom to top.
2. `Backdrop` and `Format` merge the layer with everything beneath it. `Scene` merges the contiguous 3D run the walk
   draws.
3. Peers and mattes become `Dependency` and do **not** merge. A plugin placement adds one `Peer` per D13a `Need`
   whose port binds another layer (H `plan/design/D13a-temporal.md:24-40`).
4. Each unit renders its members soloed, keeping their own modes and opacities.
5. A single-member unit keeps today's path: PSD carries mode and opacity, and EXR bakes opacity.
6. The certificate recomposes in host code and compares against the full render. Tolerance is 1/255 per straight
   channel plus opacity rounding for PSD, and `compute.agreement` for EXR (H `limits.md:310`).
7. If the certificate fails, nothing is written and the unit is named.
8. Unit and dependency names go into layer names and attributes, under the existing naming rules
   (`frame_export.rs:144-162`).

The user sees: "11 layers will be delivered as 8: *Glow* and everything beneath it merge because *Glow* is an
adjustment layer. *Wipe* reads *Plate B* (dependency, not merged)." The user can accept or cancel.

**What a native pair occurrence would add.** Under the planner, the X1 binding is already exact. A pair adds
declarative span ownership (the lower endpoint hidden only during the transition) and endpoints after their own
transform and opacity; `FxHost::layer` returns content without placement (`D03-merge.md:23`). An additive
`Stage::Placed` gives the second more cheaply. It draws the peer alone into comp space through
`draw_layer` (`crates/render/src/layers.rs:607`), as `Renderer::solo_3d` already does for 3D
(`pipeline.rs:1621-1636`). Keep the pair deferred. If it is ever built, a pair is one unit by definition.

**App symbols to change.**
- **EC.**
  - In `frame_export.rs`, `isolate` becomes `plan_units`, `render_units` and `certify`.
  - `layered_psd` and `layered_exr` take a `LayeredPlan`, and EXR bakes opacity.
  - `comp.saveFrameAsPsd` and `comp.saveFrameAsExr` (`:239`, `:248`) return `LayeredOutcome`.
  - `fx_host.rs` and the `plugin.rs` host report their peer bindings.
  - `Stage::Placed` goes through `draw_layer`, as a D13a amendment.
- **PC.**
  - `SmartFilter` (`crates/doc/src/lib.rs:702-709`) has no peer input, and `apply_smart_filter` sees only the smart
    object's surface (`crates/engine-core/src/cmd/smart_cmds/rendering.rs:242`).
  - Add `inputs: Vec<FilterInput { port, layer: LayerId, stage }>`. Put the peer revision in the stack cache key and
    refuse cycles.
  - The PSD writer already stores cached filtered pixels and a `filterFX` descriptor
    (`crates/io/src/psd_export.rs:846-851`). For a plugin filter, write the cached pixels as a frozen rendition
    without a foreign descriptor, and warn (D04 "frozen").
  - No unit planner is needed: the PC document is already the layered structure.
- **FC.**
  - A transition is already a native pair: `Transition { effect, from, to, reverse }`
    (`crates/project/src/track.rs:268-280`), applied by `apply_timed` (`crates/render/src/transitions.rs:55`) inside
    `seq_canvas` (`crates/render/src/lib.rs:247`).
  - There is no layered picture export. Track-only renders serve multicam and effect reads (`lib.rs:240-243`).
  - Layered delivery means interchange (`crates/engine/src/commands.rs:2051-2089`), under D04's preflight.
  - A bake renders a transition span as one unit holding both endpoints, through `item_layer_ex`
    (`crates/render/src/lib.rs:598`).

**Cost.**
- EC: about 300–450 lines with tests. Render count stays at or below today's N+1 (`frame_export.rs:52,80`), plus
  one CPU recomposition.
- PC: about 250 lines, plus a `serde(default)` field (pattern in H `plan/design/D01-source-map.md:65`).
- FC: no new consumer.

**Capability gained.** Two-input effects and their dependencies are delivered to PSD and EXR with a stated
certificate. EXR opacity becomes correct.
**Failure and rollback.** A failed certificate writes nothing. The document gains no new state, so reverting to
`isolate` loses only the merge option.

**Author example.**
```rust
#[derive(Params)] struct Wipe { to: LayerRef, progress: Keyed<f32> }
fn plan(p: &Wipe, cx: &mut PlanCx) -> Plan {
    let a = cx.read(Need::current(Port::MAIN));
    let b = cx.read(Need::layer(&p.to).stage(Stage::Masked));  // recorded as Dependency::Peer, no merge
    cx.graph().mix_wipe(a, b, p.progress.at(cx.time()))
}
```

**Discriminating experiment: the A1-O1 sentinel.** An EC comp at 640 × 360, rendered at 8 and 32 bpc:

| Case | Comp | Expected |
|---|---|---|
| (a) | Wipe on A reads visible B (70%, Normal) beneath; A′ partly transparent | 3 units; certificate passes, both |
| (b) | Add Overlay on the top layer | PSD keeps it; EXR merges it down |
| (c) | Add a mode PSD lacks | Merges down in PSD |
| (d) | Add an adjustment layer | Everything beneath it merges |
| (e) | Add a Preserve Transparency layer | Merges down |
| (f) | Add a 3D pair with a shadow-casting light | One unit |

Two more checks. Swapping A and B in the stack leaves (a) exact, and reversing the wipe swaps the endpoint marks. As
a negative control, perturb one pixel of the full render: the certificate must fail.

Each cheapest wrong implementation fails a named case:

| Wrong implementation | Fails at |
|---|---|
| "Refuse if any placement has two inputs" | (a) |
| Today's `isolate` | (a) in EXR, and (d) |
| "Merge on any coupling" | The PSD unit count in (b) |
| A certificate that recomposes from the buffers it checks | The negative control |

In the other hosts:
- **PC:** edit a two-input filter's peer, then save. The frozen PSD rendition is current, or the save warns.
- **FC:** export OTIO with a plugin transition. Preflight names it, and the bake covers both endpoints.

**Phase.**
- **Foundation (native groundwork):** the planner, the certificate and the EXR fix. This changes the D04 row.
- **Advanced media:** `Dependency::Peer`, `Stage::Placed`, PC `SmartFilter.inputs` and the FC transition bake.

**Consequences for other hosts.** Other layered hosts reuse `Coupling`. `Format` is stated per writer, so ORA, TIFF
and PSB each declare their own mode table.

**Remaining loss.**
- Editing B elsewhere does not update A′. The dependency is recorded, not solved.
- Pair span ownership stays deferred.

Only Astra can withdraw A1-O1. The proposed condition: cases (a)–(f) and the negative control pass on an installed EC
build.

## 2. G2 · Third-party formats and codecs

**Claim and cases.**
- **After Effects:** AE092 (Matroska footage), AE093 and AE094 (web animation), AE095 (MOV with sound).
- **Premiere Pro:** PR083 (BRAW, blocked), PR084 (multi-stream), PR085 (alpha and separate audio), PR086 (GXF in,
  MOV out), PR087 (Daniel2 with NVIDIA hardware, blocked).
- **Photoshop:** PC077 and PC078 (layered EXR), PC079–PC081 (PNG, WebP, DDS/KTX), PC083 (layer export), PC112 (SVG
  round trip).

**Is the family expressible?** Yes, on paper: `io.importer@1` (H `kinds.md:1062-1087`), `io.exporter@1`
(`:1089-1125`), `io.codec@1` (`:1127-1160`: Provider setup, pure ring buffers, a seek plan, presentation order, flush,
raw `mosaic16`), `io.preview@1` (`:1162`), D21, D72, D80 and D99 (H `decisions.md:29,91,99,118`) and the Provider
shape (H `00-spine.md:122`). The first failure is in the hosts.

**Where each editor decodes.**
- **FC.**
  - Byte openers are `fn` pointers (`crates/media/src/lib.rs:347`), tried before the built-ins (`:351-378`).
  - `open_path` reads the whole file (`:382-386`).
  - Reader openers are also `fn` pointers. They get a 64 KiB head and range reads
    (`crates/media/src/reader.rs:315-345`) and live in a `RwLock<Vec<fn>>` (`crates/codecs/src/lib.rs:163-175`)
    filled by `register_reader_opener` (`:187`).
  - An unknown MP4 sample entry is reported as undecodable (`codecs/lib.rs:150-155`).
- **EC.**
  - `open_source` tries the craft-libs source, then FilmCraft's reader openers
    (`crates/media/src/stream.rs:171-184`).
  - FilmCraft is linked by a git pin that is not FC's HEAD (`Cargo.toml:116-117`).
  - Both apps link craft-libs `craft-media-source` (EC `Cargo.toml:104`, FC `Cargo.toml:93`).
- **PC.** The closed `Route` enum (`crates/io/src/lib.rs:1086-1102`) is chosen by craft-libs `craft-file-formats`
  detection (`:1106-1120`; `Cargo.toml:29`).

**Where each editor writes.**
- **FC.**
  - `VideoEncoder` (`crates/export/src/registry.rs:35-69`) receives straight sRGB RGBA8 or encoded R′G′B′ floats
    (`:19-29`) and emits MP4 sample entries (`:37`).
  - Its factories are `fn` pointers keyed by the closed `Format` enum (`registry.rs:93-99`;
    `crates/export/src/format.rs:9`).
- **EC.** A closed `OutputFormat` enum is saved in the project (`crates/project/src/render_queue.rs:517-531`).
- **PC.** An if-chain on the file extension in `export_stages_with_renderer` (`crates/io/src/lib.rs:1395-1437`).

**Chain of causes.**
1. Every host registry is either a closed enum or a `fn` pointer. Neither can carry a digest, an entry, a grant
   generation or a pending state.
2. FC has no codec-level hook. A foreign codec inside a known container is claimed by the built-in container opener
   and then rejected (`codecs/lib.rs:150-155`). The alternative, a plugin opener for the whole container, would
   hijack native formats.
3. EC and FC share decode through a pinned app crate, not a library, so a registration in one app does not reach the
   other.
4. Encoders receive display-referred pixels, and the muxer speaks MP4 sample entries. A plugin that writes any other
   container has to be an `io.exporter` that writes bytes.
5. What a decoder needs, against what exists:
   - range reads exist (`reader.rs:315`);
   - seeking and colour tags exist in the contract only;
   - variable frame rate needs H2's presentation index, because `VideoFrame.pts` is informational
     (`D13a-temporal.md:138-141`);
   - audio comes through `MediaSource::audio(start, frames, rate)` (`crates/media/src/lib.rs:275`);
   - sidecars have no route: each linked file needs its own `files` grant (H `kinds.md:1078-1079`).

**Minimal local fix (FC, about 200 lines).** Make the `fn` types at `media/lib.rs:347`, `reader.rs:324`,
`codecs/lib.rs:163` and `registry.rs:93` into `Arc<dyn …>`, and add `Format::Entry(EntryKey)`. EC and PC still lack
a hook, and the container hijack remains.

**General solution.** Put the registry in craft-libs `craft-media-source`, which both video editors already link. The
kit stays free of craft-libs (D-SUITE 7), so each adapter maps the registry onto `io.codec`.

```rust
pub trait SourceOpener: Send + Sync {
    fn key(&self) -> OpenerKey;                          // Builtin(&'static str) | Entry { digest, entry, generation }
    fn claims(&self, name: &str, head: &[u8]) -> Claim;  // manifest magic only; never runs guest code
    fn open(&self, name: &str, src: SharedBytes, cx: &OpenCx) -> Result<SharedSource, MediaError>;
}
pub trait SampleDecoder: Send + Sync {                  // codec level, consulted by container openers
    fn key(&self) -> OpenerKey;
    fn accepts(&self, fourcc: [u8; 4], config: &[u8]) -> bool;
    fn decoder(&self, cx: &OpenCx) -> Result<Box<dyn FrameDecoder>, MediaError>;
}
pub enum Claim { No, Magic, UserChose }
pub struct DecoderPin { key: OpenerKey, version: String }  // saved on the media item, unknown fields kept
```

**Rules.**
- **Precedence.** When both claim by magic, the built-in wins. An entry wins on `UserChose`, or when no built-in
  claims. A container opener asks the `SampleDecoder` registry about an unknown sample entry before rejecting it.
- **Reopen without the entry.** The media item keeps its `DecoderPin` and shows FC's offline slate
  (`crates/media/src/lib.rs:389-412`) with "decoder unavailable". It never substitutes another decoder (H
  `00-spine.md:37`).
- **PC.** `Route::Entry(OpenerKey)` goes ahead of `Route::Flat`, and an entry export target goes ahead of the
  extension chain.
- **EC and FC.** `OutputFormat::Entry` and `Format::Entry`, preserving unknown variants on save.
- **Sidecar set (new).** The manifest declares sidecar suffixes. With the user's pick, the broker opens same-stem
  siblings with those suffixes read-only, without listing the folder.

**Capability scope.** A Provider session plus pure buffer work. The picked file and its declared siblings. No devices
(H `00-spine.md:346`). Native code only in the helper (C1).

**Failure and rollback.**
- A trap or an invalid frame marks the item failed.
- Revocation invalidates outstanding buffers (H `kinds.md:1150-1152`).
- Rollback means unregistering. Saved pins stay as inert fields, and their items show as unavailable.

**Author example.**
```rust
Plugin::new().codec("ppm-seq", PpmSeq).formats(&[Format::magic(b"P6").ext("ppm")]);
impl Codec for PpmSeq {
    fn open(&mut self, cx: &mut ProviderCx, src: &FileRef) -> Result<StreamInfo> { /* header by range */ }
    fn decode(&mut self, io: &mut Rings) -> Step { /* packets in, frames out; full ring returns OutputFull */ }
}
```

**What licensing and patents block, whatever the design.**
- **AVC.** Patent licences attach to whoever ships the encoder or decoder. Via LA lists per-unit royalties after the
  first 100,000 units a year per legal entity
  ([fees](https://www.via-la.com/licensing-2/avc-h-264/avc-h-264-license-fees)). A Wasm AVC or HEVC codec makes its
  author the distributor, and the host's licence does not pass through.
- **ProRes.** Apple licenses and certifies third-party implementations
  ([authorized products](https://support.apple.com/118584)). An uncertified plugin encoder is a compatibility and
  legal risk for its author.
- **BRAW.** Blackmagic describes its SDK as free and documented
  ([SDK](https://www.blackmagicdesign.com/developer/products/braw/sdk-and-software)), but it ships as a native binary,
  so PR083 needs the helper tier (C1). Its bundled redistribution terms were not read (R2).
- **Daniel2 (PR087).** It needs Windows NVIDIA hardware, which no guest can reach (D69).
- **Hardware encode.** It stays host-only (`registry.rs:58-68`). A plugin may only choose an offered target (H
  `document-api.md:2470`).

**Discriminating experiment: the container hijack.**
1. Build a `.mov` whose video sample entry has an unregistered fourcc and frame-labelled pictures.
2. With the entry installed, FC and EC both decode it through `SampleDecoder`, while the built-in MP4 opener keeps the
   container and the audio.
3. Without the entry, both show "decoder unavailable", and the project reopens with the pin intact.
4. Add a variable-rate variant (H2's index), a seek-equals-sequential check, and fuzzed truncations, none of which may
   trap.

Cheapest wrong implementations it rejects:
- a whole-container opener registered first: an ordinary MOV must still decode natively;
- an extension-only claim registered last: the built-in takes the file and rejects it.

**Phase.**
- Importers and exporters: Editor extensions.
- `SampleDecoder` and playback decode: Specialized workloads (perf class P, H `kinds.md:1156`; C1).
- The craft-libs registry PR lands before the app pins. Every `io.codec` host (H `kinds.md:1131`) inherits it.

**Remaining loss.** Vendor formats wait on the helper and on vendor licences. Hardware encode stays a host preset.

**Verdicts.** Open formats: **closed by design, experiment named**. PR083: **blocked on the C1 helper and an
external SDK, preserved**. PR087: **blocked on a dependency and hardware, preserved**.

## 3. G3 · Scripts and automation in the Session context

**Claim.** A plugin reads and edits layers, keys, sequences, selection and the render queue deeply, in one undo step,
under permissions that mean something.

**Already on paper.** The Session context (H `00-spine.md:201`) and document API (`:276-303`); `Descriptor` and
`OpKind` with per-operation effect resolvers (H `document-api.md:2301-2330`); the motion host operations
(`:2423-2479`) and classification plan (`:2481-2513`); limits (H `limits.md:58`, `:157-166`) and D72
(H `decisions.md:91`). The gap is native.

**Evidence.**
- **No effect class.** Every native `CommandSpec` carries only `params: &str` and `journal: bool`: EC
  `crates/engine/src/cmd.rs:105-120`, FC `crates/engine/src/commands.rs:25-37`, PC
  `crates/engine-core/src/registry.rs:16-28`.
- **One undo step.**
  - EC `engine.batch` folds its steps into one undo step (`crates/engine/src/cmd/batch.rs:123`) and rolls back a
    snapshot on failure (`:70`, `:102-108`).
  - PC consolidates history through `action_history::begin` and `finish`
    (`crates/engine-core/src/action_history.rs:57,207`).
  - FC only merges consecutive edits with the same key and label (`crates/engine/src/lib.rs:1352-1357`).
- **Denylists, not allowlists.**
  - EC's batch refuses only itself and the script runners (`batch.rs:14,82`; `cmd/scripts.rs:34-35`), and runs any
    other id (`batch.rs:86`).
  - EC's script runtime has TCP sockets, gated by a preference (`crates/script/src/socket.rs:1-6`).
  - Native commands take raw paths. `frame_args` reads `path` (`frame_export.rs:212`), and `save_psd` writes it
    (`:223`).
- **Gate points.**
  - PC admit hooks run on every command (`crates/engine-core/src/session/execute.rs:98-121`).
  - EC dispatches through `execute_checked`. FC dispatches through `execute` (`crates/engine/src/lib.rs:1098`).

**First failing step.** A plugin `tx` that lowers to native commands cannot tell an edit from a file write or a
script launch (`cmd.rs:105-120`). In FC it also cannot group several commands into one undo step (`lib.rs:1352`).

**Chain of causes.** A permission means something only if every operation it reaches declares its effects. The
registries hold 706, 289 and 708 ids (H `document-api.md:2489-2491`). Four changes are actionable:
1. a generated `HostOp` table that is an allowlist by construction;
2. a transaction primitive in each host;
3. brokered replacements for every command that takes a path;
4. script runtimes unreachable from any plugin principal.

**Minimal local fix (EC, about 400 lines).** A `PluginTx` that wraps `engine.batch`'s fold and rollback over a fixed
allowlist of the twenty operations below. It covers EC only.

**General solution.**
```rust
pub enum Effect { ReadDoc, ReadSelection, EditDoc, EditSelection, History, Output(BrokerSink), UiOnly, Forbidden }
pub struct HostOp { id: &'static str, version: u16, kind: OpKind, args: SchemaRef, result: SchemaRef,
                    effects: fn(&Value, &Snapshot) -> EffectSet }       // generated; unknown ids are Forbidden
pub trait HostTransaction {                                            // the adapter implements one per app
    fn begin(&mut self, label: &str, revision: Revision) -> Result<TxId>;
    fn apply(&mut self, tx: TxId, op: &HostOp, args: Value) -> Result<Value>;   // inside one history group
    fn commit(&mut self, tx: TxId) -> Result<Revision>;                         // exactly one undo step
    fn abort(&mut self, tx: TxId);                                              // restore snapshot, drop events
}
```

**Per host.**
- **EC** lifts `fold` and its snapshot restore out of `batch.rs:66-122`.
- **PC** combines `action_history` with `History::rollback` (`crates/engine-core/src/session/history.rs:134`).
- **FC** gets a new `Session::transaction` that snapshots the way EC's batch does and generalises `edit_merged`.

**Effects and permissions.**
- Script-runner ids and path-taking ids are `Forbidden`. `Effect::Output` exists only for brokered variants.
- `document.read` admits the read effects.
- `document.edit` admits the edit effects inside a `tx`.
- `files` is reached only through broker sinks.
- A rejected effect fails before the first native call and aborts the whole `tx`.

**First twenty operations per editor.**
- EC sites are under `crates/engine/src/cmd/`, and FC sites are in `crates/engine/src/commands.rs`.
- PC sites are lines of `crates/engine/src/install/command_ids.txt` (*ids*), the registry order file, not handlers.
- "n.l." means not located by name. That is a lead for R3, not a proven absence.

| # | Operation | EC | FC | PC |
|---:|---|---|---|---|
| 1 | Read document | `comp.info` query.rs:222 | `project.items` project_panel.rs:1081 | `document.inspect` ids:49 |
| 2 | Set selection | `layer.select` layer.rs:96 | `timeline.select` :3511 | `layer.select` ids:16 |
| 3 | Select region | `keys.select` prop.rs:979 (site?) | `edit.selectAll` :2418 | `select.rect` ids:10 |
| 4 | Create | `layer.create` create.rs:288 | `timeline.place` :3481 | `layer.new.layer` ids:11 |
| 5 | Delete | `edit.clear` edit.rs:1031 | `timeline.delete` :3497 | `layer.delete` ids:15 |
| 6 | Duplicate | `edit.duplicate` edit.rs:1033 | n.l. | `layer.duplicate` ids:14 |
| 7 | Rename | `layer.rename` layer.rs:126 | `clip.rename` :2530 | `layer.setProps` ids:17 |
| 8 | Reorder or move | `layer.arrange` layer.rs:186 | `timeline.move` :3551 | `layer.arrange.*` ids:18 |
| 9 | Timing or size | `layer.timeStretch` layer_time.rs:247 | `timeline.trim` :3560 | `image.canvasSize` ids:423 |
| 10 | Split or mask | `edit.splitLayer` edit.rs:1041 | `timeline.razor` :3766 | `layerMask.revealSelection` ids:26 |
| 11 | Group or nest | `layer.precompose` layer.rs:188 | `clip.nest` :2780 | `layer.groupLayers` ids:13 |
| 12 | Parent or link | `layer.setParent` layer.rs:145 | `clip.link` :2644 | `layer.createClippingMask` ids:22 |
| 13 | Read property | `prop.get` prop.rs:1582 | n.l. | `document.inspect` ids:49 |
| 14 | Set property | `prop.set` prop.rs:1584 | `effects.setParam` :3956 | `layer.setAdjustment` ids:34 |
| 15 | Set key or text | `keys.set` anim.rs:595 | `effects.setKeyframe` :4272 | `type.edit` ids:228 |
| 16 | Move keys or adjust | `keys.move` prop.rs:1642 | `effects.moveKeyframes` :4254 | `…curves` ids:58 |
| 17 | Expression or contents | `prop.setExpression` prop.rs:1605 | none | `smartObjects.replaceContents` ids:604 |
| 18 | Apply effect | `effect.apply` effect.rs:1305 | `effects.apply` :3855 | `plugin.run` ids:1035 |
| 19 | Import or place | `file.import` file.rs:915 | `file.import` :2023 | `file.placeEmbedded` ids:490 |
| 20 | Queue output | `renderQueue.add` render_queue.rs:1237 | `file.exportMedia` :2232 | `…automate.batch` ids:495 |

**Further sites.**
- EC: `keys.setEase` anim.rs:607, `effect.reorder` effect.rs:1341, `comp.addMarker` comp.rs:315,
  `renderQueue.setOutputModule` render_queue.rs:1265, `renderQueue.render` :1304.
- FC: `timeline.rateStretch` :3753, `sequence.applyVideoTransition` :2901, `markers.add` :3268.
- PC: `file.export.layersToFiles` ids:502. In the table, the PC ids `layerMask`, `newAdjustmentLayer` and
  `smartObjects` drop their `layer.` prefix; `…curves` is `layer.newAdjustmentLayer.curves` and `…automate.batch` is
  `file.automate.batch`.

Rows 19 and 20 take paths natively. A plugin gets only the brokered form (D72 `tx.enqueue`), and the host confirms
the start. FC has no expression language. In the PC column, image operations replace timeline operations.

**Cost.**
- The `HostOp` generator and its CI diff (`document-api.md:2497-2513`): about 600 lines.
- `HostTransaction`: about 150 lines in EC, 200 in PC and 350 in FC.
- Classification: about one review day per host for the first twenty.
- Budgets: a Command gets 1 s of work, 5 s elapsed and 128 host calls (H `limits.md:58`). `draft.steps` is 1,000,
  and a list edit counts as one step (`:161`). Longer runs are Jobs whose units group into one undo step (H
  `00-spine.md:208-212`).

**Capability gained.** Deep, undoable automation whose grants mean what they say.

**Failure and rollback.**
- A failed `apply` aborts: the snapshot is restored and events are dropped, as `batch.rs:102-108` already does.
- A stale revision at commit discards the transaction.
- Rollback means removing the plugin principal from the dispatcher. Native commands stay unchanged.

**Author example: an original stagger tool.**
```rust
fn run(cx: &mut SessionCx, p: &Stagger) -> Result<()> {
    let sel = cx.doc()?.selection().layers()?;                    // ReadSelection
    let mut tx = cx.tx("Stagger layers")?;
    for (i, l) in sel.iter().enumerate() {
        tx.call(ops::layer::shift_time(l, p.step * i as i64))?;   // EditDoc
    }
    tx.commit()                                                   // one undo step
}
```

**Discriminating experiment.**
1. Run three tools: stagger 200 layers (EC), move sequence markers to clips (FC, PR010), and rename layers by pattern
   (PC, PC121).
2. Each leaves exactly one undo entry, and Undo restores the prior revision bit for bit.
3. A deliberately failing seventh step leaves the revision unchanged.
4. Inside a `tx`, `comp.saveFrameAsPsd` with a path, `script.run` and `renderQueue.setOutput` with a raw path are all
   refused before any native call.

The cheapest wrong implementation is `engine.batch` behind a denylist. It passes the undo checks and fails step 4.

**Phase and spread.**
- Phase: Editor extensions. EC goes first. FC needs `Session::transaction` before its F5 track.
- Spread: document-api §8 already counts every host. What this adds is `HostTransaction` and the rule that native
  script runtimes are `Forbidden` to plugins, which bears on the RULES 1 scripting disposition (H `RULES.md:8`).

**Remaining loss.**
- FC has no expressions.
- Operations outside the classified ids stay `Forbidden`.
- AE083's visual programming waits for the later script tier (H `00-spine.md:185-186`).

**Verdicts.** The first-twenty slice is **closed by design, experiment named**. The full registries are **open,
with the decisive experiment specified**: the CI registry diff of `document-api.md:2497-2513`, with zero
unclassified ids per host.

## 4. G4 · Service-backed features under the no-network policy

**Policy that stands.** RULES 16 (H `RULES.md:46`). "No guest networking, including local services" (H
`plan/design/README.md:10`). `network`, `local-service` and `devices` are reserved (H `00-spine.md:344-346`), and
binding refuses even an optional declaration (`:355`). D67 fixes the broker and refuses it (H `decisions.md:86`); O12
is closed (`:246`); the network limits are withdrawn (H `limits.md:239-241`). Nothing here is actionable inside the
design.

**Original claims, recorded separately.**
- **G4-a.** Generative fill through a local service (PC097, PC098). **Blocked by policy (local-service), preserved.**
- **G4-b.** Restyling or enhancing a timeline clip in the cloud (PR098–PR100). **Blocked by policy, preserved.**
- **G4-c.** Online licence activation and floating seats. **Blocked.** Offline `.craftlicence` files cover trials and
  features only (D68; H `sdk.md:4749`).
- **G4-d.** Remote stock, asset libraries and map tiles (AE086, AE089, AE091, PR089–PR093). **Blocked, preserved.**
- **G4-e.** Review, collaboration, managed storage and remote monitoring (PR095–PR097, AE098). **Blocked, preserved.**
- **G4-f.** Push between apps (AE088). Craft-to-Craft is covered by `transfer` (H `00-spine.md:347`). Third-party
  apps stay **blocked**.

**What local equivalents cover.**
- **G4-a and G4-b.** An offline model job with sealed candidates and a single adoption (M3, D13c). This is J1's work
  and is not redone here. It meets the artist's workflow when a usable local model exists. It does not establish
  PC097 or PC098, which are integrations with particular backends.
- **G4-c.** Offline licence files.
- **G4-d.** Asset packages installed from files, browsed through `asset.source` and indexed in `store.index`. Their
  size is capped by L1.
- **G4-e.** Review files read through `io.importer` and written through `io.exporter` (H `kinds.md:1926`).

**Does a user-driven hand-off change anything honestly?** Only as a new claim, **G4-H · manual round trip**. It is a
host feature, not a plugin privilege.

```rust
struct HandoffRecord { id: Nonce, document: DocumentId, target: LayerId, crop: IRect, revision: Revision,
                       profile: ColorProfileId, created: Timestamp, sent: Vec<ReceiptId> }
enum HandoffState { Open, Adopted { layer: LayerId, digest: Digest }, Expired, Cancelled }
```

How it works:
1. **Export.** "Export for external work" writes the crop, the mask and a sidecar (nonce, crop, profile; no paths or
   names) to a folder the user picks, through the output broker. The document records `Open`.
2. **Import.** The user picks the result. The host matches the nonce or the user's choice, checks size and profile,
   and places a new layer at the crop with the mask. This is one undo step, with provenance "external file,
   unverified, digest".
3. **Plugins.** A plugin may supply an `io.exporter` for a backend job description and an `io.importer` for result
   sets. It never gets network or process authority (`00-spine.md:355-356`).
4. **Per host.** PC reuses its fill adoption path (M5, `D03-merge.md:17`). EC and FC export a frame range and import
   the result above the source.

**What G4-H does not change.** There is no in-app loop from prompt to result, no progress or cancel, and the host
cannot verify model or seed. Data leaves only because the user moves files. PC097 and PC098 stay blocked.

**G4-H experiment.** Export, edit the file outside, and import. Expect one undo step and exact placement at 8 and 16
bits. A mismatched profile, size or nonce must be refused. The cheapest wrong implementation places the result by
name at the origin, and the crop-offset assertion fails it. Phase: Editor extensions.

**What a future owner decision must specify.** This is not a recommendation to open the network.
1. **Recipients.** Per package and host (D67). Whether loopback is its own phase. How a local service is
   authenticated.
2. **Data that may leave.** Only host-staged artifacts: crop, mask and prompt. No ambient document reads during a
   networked call.
3. **Credentials.** Kept in the host keychain. The guest never reads a token.
4. **Consent.** What is sent, to whom and at what size. Confirmed per send or once.
5. **Bounds.** Body size, rate and streaming. The old figures are withdrawn.
6. **Accountability.** Receipts in the local activity log. Behaviour on revocation mid-request and when offline.
7. **Persistence.** Accepted pixels are saved (M3) and never re-fetched on reopen.
8. **Provenance and terms.** Provenance on adopted output (service, model, time). Who bears the service's terms.
9. **Scope.** Web builds and shared documents.

**Remaining loss.** All service integrations. The local equivalents are partial (J1). G4-H is manual.

## 5. Three limits with the largest downstream effect that no stream owns

**L1 · Package size.**
- **Limit.** `package.archive` 512 MiB, `package.member` 256 MiB and `package.module` 64 MiB, all fixed
  (H `limits.md:379`, `:199`, `:382`). Model packs alone get 4 GiB (`:200`).
- **Effect.** Template, transition, sound and brush libraries above 512 MiB cannot ship (AE084–AE086, AE090, PR020,
  PR021, PR074, PC115). Actual pack sizes are unverified (R5).
- **Cause.** A framing limit sized for code.
- **Fix.** Minimal: raise the limit for code-free packages. General: a code-free `.craftpack` under the model-pack
  rules (content index, streamed verification, paged members, 4 GiB, no code). A code package may require a pack
  digest.
- **Experiment.** A synthetic 3 GiB pack verifies under a fixed RAM ceiling, then enables. The cheapest wrong fix
  raises every package's limit: a code package over 512 MiB must still be refused.
- **Phase.** Editor extensions, the same in all three hosts.

**L2 · Preview overruns pause the entry.**
- **Limit.** A preview Processor gets 100 ms of work and 250 ms elapsed (H `limits.md:55`). Three consecutive
  attributable overruns pause the entry (`:94-95`).
- **Effect.** A heavy UHD CPU effect that is fine offline gets switched off during scrubbing, not degraded (AE016,
  AE019, AE022, PC001).
- **Cause.** One state, Paused, means both faulty and slow.
- **Change.** `enum PreviewState { Live, Degraded { scale: Ratio, reason: Overrun }, Pending, Paused(Fault) }`.
  An overrun leads to `Degraded`: a lower scale, or the last good frame marked stale. Only faults count toward
  `call.traps` (`:397`).
- **Experiment.** A 180 ms UHD kernel shows `Degraded` and never `Paused`, and its export matches. A trapping
  variant still pauses. The cheapest wrong fix just raises the budget; the trapping variant and the D04
  no-silent-quality rule (H `D04-contract.md:23`) reject it, because `Degraded` is shown on the placement.
- **Boundary.** C1 and C2 own the speeds. This changes only the state machine. Phase: First portable preview.

**L3 · The default span is smaller than one UHD float frame.**
- **Limit.** `span.bytes` defaults to 64 MiB (H `limits.md:104`).
- **Effect.**
  - One UHD RGBA32F frame is 132,710,400 bytes, 126.5625 MiB (H `D04-contract.md:71`), so the most common
    whole-frame CPU span needs a declaration. RGBA16F fits with 0.72 MiB spare; 8K RGBA16F needs 253.1 MiB.
  - `memory.declared` stops at 4 GiB (`:101`). A 30,000 × 20,000 RGBA16 PhotoCraft document is 4.47 GiB and must be
    tiled. PC already works in 4 MiB bands (`D01-source-map.md:44`).
- **Cause.** A constant that ignores the slot's frame.
- **Change.** Default to one admitted frame at the slot's layout, charged to `memory.pool`. Whole-document PC work is
  tiled only. The ceiling is unchanged.
- **Experiment.** An undeclared UHD 32F blur is admitted in EC and FC. On a PC document of 30k × 20k it is offered
  tiles or refused with the number. The cheapest wrong fix, 1 GiB everywhere, fails the pool reservation at 8
  concurrent placements.
- **Phase.** Foundation. C2 confirms the device-side counterpart.

## 6. Phase graph

Increments are from H `plan/design/BRIEF.md:71-81`.

| Increment | Added by this pass | Depends on |
|---|---|---|
| Foundation · private | EC unit planner, certificate and EXR opacity fix; L3 default | D04 §2 row change |
| First portable preview | L2 `Degraded` state | C1 numbers |
| Image preview (PC) | Nothing. PC peer input waits for Advanced media | |
| Advanced media | `Dependency::Peer`, `Stage::Placed`, PC `SmartFilter.inputs`, FC transition bake | H1 |
| Editor extensions | `HostOp` and three `HostTransaction`s; importers, exporters and sidecar sets | craft-libs PR |
| Editor extensions (cont.) | craft-libs media registry; G4-H round trip; L1 packs | |
| Specialized workloads | `SampleDecoder` playback decode; vendor SDK codecs | C1, H2, J1 |

## 7. Objections to the current candidate

- **GR1-O1.** D04's layered row (`D04-contract.md:50`) is wrong on both halves. One-input effects are not safe
  (`frame_export.rs:57,71-76,197-199`). Two-input layer-parameter results are exact under Normal-over
  (`fx_host.rs:70-86`, `eval.rs:172`). *Withdrawn when* the row cites a unit planner and certificate.
- **GR1-O2.** `io.codec` lists EC, FC and PC at L2 (H `kinds.md:1131`), yet no host has a codec-level hook, and FC
  rejects unknown sample entries (`codecs/lib.rs:150-155`). *Withdrawn when* the hijack experiment passes in two hosts.
- **GR1-O3.** EC's `engine.batch` is a denylist bridge (`batch.rs:14,82,86`), and EC scripts carry sockets
  (`socket.rs:1-6`); neither may become a plugin path. *Withdrawn when* plugins reach only generated `HostOp` ids.
- **GR1-O4.** `call.overruns` conflates slowness with faults (H `limits.md:94-95`). *Withdrawn when* the L2 split is
  adopted or rejected with reasons.
- **GR1-O5.** A raw clip with a sidecar needs two pickers (H `kinds.md:1078-1079`). *Withdrawn when* the
  permissions owner rules on sidecar sets.

## 8. Requested fresh independent rechecks (the leads dispatch them)

- **R1 · G1 · Sol 6.2 High.** Find a configuration where peer reads or mattes delivered as separate units break
  recomposition. Inputs: the EC pin, the files cited in §1, and §1 without verdicts. Exit: a counterexample at
  file:line, or a trace showing that peer and matte lookups ignore solo in both the CPU and GPU walks.
- **R2 · G2 · Opus 5.5 High.** List every decode and encode registration point in the three hosts and any codec-level
  hook. Give the BRAW SDK redistribution terms from the primary text. Exit: a symbol table with file:line, and quoted
  clauses with URLs.
- **R3 · G3 · Sol 6.2 High.** Give a definition site for every cell of the twenty-operation table, including the PC
  handlers, the FC duplicate and property-read operations, and a selection query. Exit: a definition file:line, or
  "absent" with the search shown, in every cell.
- **R4 · G4 · fresh Fable 5.2 High.** Does G4-H imply or leak a network exception? Does the owner list miss any D67
  element? Inputs: H `decisions.md:86`, `permissions.md` and §4. Exit: a named leak or omission, or "none" with
  reasons.
- **R5 · limits · Sol 6.2 High for figures, Opus 5.5 Medium for the survey.** Recompute L3, find 10 sourced pack
  sizes, and judge whether L2's `Degraded` state breaks D04's rule against silently lower quality. Exit: the
  recomputed figures, the 10 sizes and a verdict.
