# R03 · Fresh architecture and simplification review at 7c1762d

> **Integrator note (Fable, 15 December 2026).** Task FR1, a fresh Fable 5.2 High with no part in the earlier
> chapters, last written 07:04 UTC. An independent architecture and simplification review of D03 r2 and D04 r2 at home
> `7c1762d`. It did not read D06 to D17. It gives nine revise verdicts and one partial reject, and a competing design
> with less guest code. Nothing in it is adopted yet. Both leads answer each verdict (Astra in task A6, Fable in D04
> r3). Its two largest changes are tested by tasks D27 (where parameter values live) and D28 (the authoring ladder
> against all 300 cases).

15 December 2026 · task FR1 · plugins-home revision `7c1762d` · independent review, not a lead position.

Labels: **O** observation (read in a document or at source), **I** inference, **P** proposal. Nothing ran. I built
nothing, measured nothing and did no web research; public facts quoted from D04 and D10 are theirs, not re-read.

## 0. What I read and checked

- In order: BRIEF, spine, D04, D13a, D19, D10, then D03-merge, D03-fable, D03-astra, QUEUE. Also D01, QUALITY,
  `cases.tsv`, `sdk.md` sections 1 to 5.2, 5.13, 5.14, 9 to 13, `tooling.md` sections 1, 3 (`dev`, `run`), 4, 7, 11
  and "Saved schema inputs", `limits.md` rows named below, and the slot tables of `apps/filmcraft.md` and
  `apps/photocraft.md`. All nineteen files I cite are byte-identical to `7c1762d`.
- **O** The working tree holds newer untracked chapters (D06 to D08, D13b, D13c, D14 to D17). They are not in
  `7c1762d`. I did not read them, so "no document says" below means "no document at this revision".
- Source spot checks at the pins, all matching the documents:
  `plugins-effectcraft/crates/effects/src/plugin.rs:296`, `:305`, `:419` and `:706` to `:734` (`run_slot` returns
  the saved input on error, and a later success clears the one error kept per plugin id);
  `plugins-filmcraft/crates/project/src/track.rs:194`; `plugins-filmcraft/crates/render/src/vfx.rs:122`;
  `plugins-filmcraft/crates/render/src/vfx/temporal.rs:38`; `plugins-filmcraft/crates/export/src/pipeline.rs:288`;
  `plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:427` and `:592`;
  `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164`;
  `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:255`; the three
  `packaging/macos/entitlements.plist` files (two empty, FilmCraft microphone only).

## 1. Is this design small?

**Short answer: no.** The simplest effect is small on the page (sdk §1.3 is 31 lines). Everything past it is not, and
the design run has made it larger while stating that it added no author surface (D04 §5).

Classes: **E** essential to the workflow, **A** accidental (ceremony or duplicated mechanism), **H** the host's
business reaching the author.

### 1.1 Author counts

**(a) Ten-parameter colour effect.** Sources: sdk §1.1, §1.3, §3.3, §3.4, §4.1, §5.1.7, §5.3; tooling §1.

| # | Concept, type or step the documents require | Class |
|---|---|---|
| 1 | Package: `Craft.toml` id, name, description, licence, plus a default locale file | E, locale A |
| 2 | Entry id as the saved identity | E |
| 3 | `Entry` with three associated types, two of them `()` | A |
| 4 | Kind: `.effect` or `.color_transform`. Two kinds fit a colour effect | H |
| 5 | `Raster` with `type Inputs = Source` | A for one input |
| 6 | `#[derive(Params)]`, ten fields, attributes, units | E |
| 7 | Plan: a graph built now and run later (`PlanCx`, `Graph`, `Image`) | E on the graph path |
| 8 | Layout and alpha: `rgba32f` premultiplied by default, PhotoCraft may hold CMYK or Lab | E |
| 9 | Slot and offer, read through `craft-ext offers` | H |
| 10 | Extension set, present even when empty | H |
| 11 | Access set, present even when empty | H |
| 12 | `Plugin` builder and `export!` | A |
| 13 | Fixture and golden test | E |
| 14 | Development profile, developer mode, turning the entry on | H |

14 concepts: 6 E, 3 A, 5 H. About 12 type names in source. 11 mandatory steps (install tool, new, edit, locale,
test, dev, enable, pack, validate, install from file, enable). sdk §1.1 says ten concepts; F1 says five. Both
undercount, because `Entry` forces 10 and 11 on every author and layout is unavoidable for colour work.

**(b) Five-frame temporal effect.** Adds to (a). Sources: sdk §3.6, §5.1.4, §5.1.5; D13a; D04 §1, §3.

| # | Added | Class |
|---|---|---|
| 15 | `Req<Temporal>` in `Ext`, then `cx.require::<Temporal>()` to get a handle | A |
| 16 | Basis: one of five per read | E for two, A for three here |
| 17 | Stage: one of four per read | H |
| 18 | Edge rule: one of three per read | E once, A per read |
| 19 | Three clocks: `cx.time()`, `input.source_time()`, the parameter clock | E one, H two |
| 20 | Limits: 32 samples, ±10 s, 4 anchors, 256 transitive needs, depth 8 | H |
| 21 | Two vocabularies for one read: `Temporal::frame/at/around/anchor` and D13a's `Sample` | A |
| 22 | Temporal (earlier inputs) against Feedback (earlier outputs) | A |
| 23 | Choice of compute path | E |
| 24 | Kernel named by string in two places (`k.tile("x")`, `g.kernel("x")`) | A |
| 25 | Reach per input | E |
| 26 | `Tile`, `TileMut`, `RunCx` and the tiling-invariance rule | E |
| 27 | Resource needs: `needs.memory_max`, `device.texels`, whole-frame exception | H |

27 concepts, and 15 decisions inside one plan (basis, stage and edge for each of five reads). **O** No document
shows this source end to end: sdk §5.1.5 has the old `Time`-based calls and A1 §2 has a four-argument `read` with
no body. Section 4.1 lists the types it would name.

**(c) Transition.** Adds to (a): `FromTo` ports (E); `progress` in `0.0..1.0`, never 1 (E); `direction`, which the
author must apply "once" although FilmCraft already swaps native inputs (H; A1 §1 cites `transitions.rs:55`);
`.empty_sides()` (E); slot constraint `from_to@1` and a separate semantic profile (H; D19 §2); in EffectCraft the
peer arrives without placement and opacity (H; A1 §1); layered export refuses (H). **21 concepts.** Whether the
author registers once or twice is not settled in author terms: sdk §3.1 has `.transition`, merge X2 has one entry.

**(d) Tool with on-canvas interaction.** Sources: sdk §5.1.8, §5.13; sdk-examples (i).

Package, entry id, `Entry` (A), the stateful-constructor rule (A), `Tool` with four methods (E), `ToolCx` (E),
`Gesture` (E), `Phase` (E), `PointerEvent` beside `Phase` (A), restate-from-base (E), `GestureTx` and transactions
(E), the Access set and its derived permission (E), consent on enable (H), `Marks` (E), `Space` (E), `Viewport`
(E), snap policy (E), `Samples` mode (A), the document model or `OwnData` (E), a choice among four on-canvas routes
(`handle =`, `interact@1`, `ui.overlay`, `tool.pointer`) (A), a `SessionRecord` with author-handled revision and
retry when a panel shares the data (H), slot and offer (H), builder and `export!` (A), test harness (E).
**24 concepts.** Example (i) spends about a third of its tool body on record revisions and retry.

**(e) Generative fill job.** Sources: sdk §5.14, §5.1.5 (`Inference`); A1 §2 and §3; D19 §5; BRIEF PhotoCraft row.

Package, entry id, `Entry`, `Job`, `JobCx`, units with checkpoint and cursor (H here: a checkpoint commits, so the
author must know to avoid it; A1 §3), `JobEnd` (no candidate result exists; A1 §3), a second entry to launch it
with `.starts_jobs` (A), prompt and seed parameters (E), selection and context-crop reads with their access (E),
`RasterSource` and `CoverageSource` (E), the inference handle (E), `asset.model` and a separately installed model
pack (E), the `craft-nn-1` operator profile (H), tensor inputs (E), `LayerCandidate` (E), `offer_choices` and a
review generation (E), adoption as one layer plus mask (E), the provenance record and prompt retention (E),
progress and cancel (E), memory needs (H), the rule that accepted pixels are saved (E), three permissions (E), the
Job's own approval (H). **About 25 concepts.** Four of them have only an "illustrative" signature at this revision.

### 1.2 What each editor must implement

Sources: D04 §1, §2, §5; D13a; D19 §1 to §5; spine §10; D01.

| Obligation | EffectCraft | FilmCraft | PhotoCraft |
|---|---|---|---|
| Native carrier and format bump | schema 3, new group kind | schema 23, layout 3, checkpoints | manifest 2 |
| Refuse or preserve in every older reader, autosave, recovery, cleanup | yes | yes, four roots | yes |
| Lanes: project the frame's keys into native properties | `LaneLink` | new evaluator or withhold | static only |
| Consumer rows to route, each with a stale-result fixture | 13 | 12 | 6 |
| Package and grant generation in every cache key | yes | yes, plus preview hash | yes, stage keys |
| State per occurrence × generation × route, saved `LastIssue` | yes | yes | yes |
| Four eligibility rechecks (lookup, insert, device, publish) | yes | yes | yes |
| `TemporalHost` (capture, resolve, acquire) | 5 bases, 4 stages | 5 bases, ramp integral missing | none offered |
| Presentation index and decode receipt (A2-O2) | new | new | no |
| Recursive prefix dependency graph for off-time reads | extend | replace `ItemEnv::frame` | no |
| Save protocol: stage, reopen through the reader, compare, journal | new | strengthens `commands.rs:5824` | new |
| Closure walk for copy, subset and interchange | yes | yes, F-42 | yes |
| Session side: document projection, transactions, tool routing | L2 | L2 | L2 |
| Job lane, candidate custody, adoption, model host | no | no | yes |

**I** For workflow (a) alone, rows 1 to 7, 11 and 12 are needed in every editor before one slider can be saved.
The documents give one size number, `adapter.lines` of 2,500 (limits.md:284), and the previous EffectCraft adapter
was about 4,400 lines for a much smaller contract (workspace architecture page). I cannot count more than that.

## 2. What can be removed

**2.1 Seven-state life cycle, late resolution, probe rounds (D04 §1). Simplify.**
The spine of it is right and fixes real defects: one ticket, a private result, checks, publish once with a recheck.
Three parts are heavier than they need to be.

- **P** Split it. A render request keeps capture, resolve, admit, run, check, publish. A change request is
  snapshot → proposal → commit (F1's own wording). Forcing a keyframe edit through "admit: peak device bytes" buys
  nothing. No workflow lost.
- **P** Late resolution only for entries that export `plan`. Where reads are declared statically on ports (section
  4), the host resolves before any guest code runs and "declare" disappears for those entries.
- **P** Replace probe rounds by declared reductions: an entry lists "bounds, statistics or histogram of input X" and
  receives them as plan inputs in the one plan call. F1 proposed cutting probes; D04 r2 kept them and no vote
  records why. **Lost:** a plan whose second question depends on the first answer (bounds, then a histogram inside
  those bounds). It over-requests instead.
- **P** Four recheck points become one. Put package digest and enable generation in the cache key, so lookup and
  insertion are correct by construction, and recheck at publish. A pure effect holds no grant (spine §1), so three
  of the four checks guard nothing an artist could see. **Lost:** a revoked shader finishes its bounded device
  step before being discarded.

**2.2 Five bases plus stage plus edge per read (D13a). Simplify.**
The local-against-source distinction is essential and verified at `track.rs:194`. The rest is over-general.

- **P** Three bases: `Local(k)`, `Source(k)`, `SourceAt(t)`. `Current` is `Local(0)`. `Anchor` is `SourceAt` with an
  exact hit; which quota it draws from is the host's business.
- **P** Stage belongs to the port declaration, not to each read. The SDK already models it that way
  (`input::Source::PreEffect`, `Coverage::Mask`, `LayerStage`; sdk §5.1.5, §5.1.7). D13a adds a second, per-read
  spelling of the same thing. Then "source bases bind `Source` only" becomes one rule about a port.
- **P** Edge belongs to the port too, with one default.
- **Lost:** one port read at two stages or with two edge rules in a single plan. The author declares two ports.
- 60 combinations per read (5 × 4 × 3) become 3 bases on a declared port. D13a itself withholds most of the 60.

**2.3 Ports with versioned slot constraints (merge X2). Simplify.**
Keep typed ports on the entry; the `Inputs` struct already is that. Do not persist a general binding grammar.

- **O** D19 §2 stores `ports: Map<PortId, Binding>` with seven binding forms, slot-provided lanes "materialized only
  for a Lane binding", a constraint version and a separate semantic profile, in every saved placement.
- **I** That is a durable format commitment made to save one registration line. A constraint name is the kind name
  moved from the entry to the slot.
- **P** A slot constraint is a host-owned, named, fixed rule. The record stores its name and version only. The
  EffectCraft "transition on a layer" use is a second registration with ordinary parameters (`to: NodeRef<Layer>`,
  `progress: Percent`) calling the same plan function.
- **Lost:** one entry id live in both FilmCraft's transition slot and EffectCraft's stack. D19 §5 already refuses
  that paste ("reject collapsing ... transitions to unary effects"), so the single id buys author convenience only.

**2.4 Four dispositions and a per-editor consumer census (D04 §2). Simplify.**
The census is honest audit work, and the FilmCraft direct-byte branch is a real hazard. As a contract it cannot be
finished: it is a positive list (L-15), and it asks for 31 fixtures.

- **P** Make it structural. Bind at the seam where native effects already run (D01 "disputed assumptions" 1 and 5:
  the effect spec, `EffectInstance`, the smart-filter command). Every consumer that shows a native effect then
  shows the plugin effect. Keep a short negative list: shortcuts that skip the stack or filter by native `def()`
  (D01 FilmCraft list, items 1 to 4), and keys that lack plugin identity.
- **P** One differential fixture per editor, run on every output route, with a native effect on the same occurrence
  as the control. S1 already designed it (D01, "Deciding fixture").
- **Lost:** behaviour stricter than native on a consumer. The named case is EffectCraft post-effect expression
  sampling, where a failed plugin must propagate instead of returning input. That one row stays explicit.

**2.5 State per occurrence × evaluation generation × route. Simplify.**
Per-placement failure is essential (verified: `run_slot` keeps one error per plugin id). The other two axes and the
saved `LastIssue` (D19 §4) are not.

- **P** A failed evaluation returns an error and no pixels, ever. The error travels on the ticket to the consumer
  that asked. The badge on a placement is the union of live errors for the current generation. Nothing about
  failures is written into the document; the route and occurrence path are fields of the error report.
- **Lost:** on reopen, a badge for a failure from an earlier session before anything is evaluated. The first
  evaluation restores it.

**2.6 Placement record as in D19. Simplify, hard.**
Keep inline ownership (Astra's case against a document-level table is sound), the digest pin, a stable id, opaque
preserved bytes, and the rule that an older reader never rewrites a newer carrier.

- **O** `PlacementV1` has 14 fields. It carries its own key model (`StoredKey`, two ease vectors, roving, mute,
  spatial tangents) and native properties become projections (`LaneLink`, "without a second stored value").
- **I** This gives up the best property of both shipping hosts, recorded in D01 and F1: a plugin is an ordinary
  effect, so "inspector, keys and scripting come free". It forces a richer evaluator in FilmCraft and withholds
  animation in PhotoCraft (D19 §2). It also sets limits of 64 MiB a frame and 1,048,576 keys a placement; D19
  notes that three such frames already exceed FilmCraft's 256 MiB file limit after base64.
- **P** Authored values, keys and expressions live in each editor's native lanes. The payload holds: pin, constraint
  name and version, seed, refs, one versioned private value, blob references, display name, extensions. Cut from
  version 1: `retired_params` (undo already keeps the old bytes), `author_records` (no three-editor consumer),
  `fallback` rendition and measurement (D19 §4 refuses to use it for dynamic graphs until D20), the binding map,
  `LastIssue`, and one of the two small private channels (`opaque_state` beside `placement_data`). A portable key
  model belongs in the preset file (sdk §4.6), which is exchanged, not in every document.
- **Lost:** animating a structured parameter (gradient, curve, list) in an editor with no native lane for it. It is
  static there. D19 withholds the same cases today.

**2.7 Separate runner process on macOS (D04 §4). Keep, and phase it.**
The observation is sound and I verified the entitlement files. The recommendation is reasonable. Two changes.

- **P** Do not gate the first increments on it. Graph, shader and session work need no compiled guest code; both
  shipping hosts interpret today (F1). Start with Wasmtime's interpreter in process. The runner becomes the gate
  for the custom-kernel tier only. A second signed executable is a signing change, which the space rules hold for
  audit, so this also removes an owner dependency from the first preview.
- **P** Decide one topology per platform set. A runner on macOS and in-process compilation elsewhere doubles the
  cancellation, kill and reclamation matrix. D04 does not say which it intends.
- **Lost if the runner were cut outright:** custom Wasm kernels at near-native speed on macOS (film grain, a custom
  five-frame filter). That lowers the end goal, so it is not cut.

**2.8 Nine shapes and about sixty kinds (spine §3, appendix A). Simplify.**
Both leads agree shapes are not dispatch (M4). Follow through.

- **P** Three author concepts: a pure node, a session entry with a trigger (command, view, tool, job), an asset.
  The registry mechanism stays, so other apps add contracts later. For the three editors register about ten
  contracts, not 65. Everything else is a reserved name that fails binding.
- **Lost:** nothing in the three editors if the audio effect contract stays registered for FilmCraft. Kinds for
  other Craft apps (instrument, text checker, CAD feature) are deferred with their design text kept.

**2.9 Thirteen permission families. Simplify to six.**
`document.read`, `document.propose`, `document.edit`, `media.read`, `files`, `clipboard`. `background` joins when a
hook ships.

- **O** Three families exist only to be refused (`network`, `local-service`, `devices`; spine §8). `native`,
  `transfer` and `ui.replace` have no three-editor consumer (F1's cut table, never put to a vote).
- **I** Fewer families means fewer operation-to-family mappings to get wrong. The previous kit mapped file reads to
  the write family (workspace learnings), so this is a live class of defect, not a tidiness point.
- **Lost:** AE088 (push layers between apps) needs `transfer`; PC093 to PC095 (hardware dials) need `devices`. They
  are graded blocked and host-only in `cases.tsv` today.

**2.10 Four compute paths. Cut one, keep three.**
Cut the native helper tier from the design, not merely "off". Present the other three as one idea: a plan is a
list of nodes, and a node is a host kernel, the author's shader, or the author's kernel function.

- **I** The shader path matters more than the documents say: it gives custom pixels at device speed with no
  code-generation entitlement and keeps a stack resident (D01 E-12: one CPU step drops the whole stack to CPU).
- **Lost by cutting native:** a workload where guarded Wasm SIMD misses its 2× ceiling and no shader or host
  lowering exists. PR084 (third-party codec decode) is the candidate; M2 measured PNG decode at 1.39× and
  2.14× (D10 §4).

## 3. Whose problem is being solved?

### 3.1 Requirements that answer a checker, not an artist or author

1. **Decoded-picture identity stronger than native effects have (A2-O2, L-02).** `Picture` carries an index
   revision, ordinal and content digest; both video editors need a presentation index and decode receipt first.
   Native temporal effects use the same decoder with none of this. **I** If `content: Digest` is a pixel hash, it
   also adds one full read pass per input picture.
2. **Four recheck points for entries that hold no grant** (2.1).
3. **A saved `LastIssue` per occurrence and route with an evaluation hash** (2.5).
4. **Thirty-one consumer rows, each with a substitution fixture** (2.4).
5. **Read-back comparison on every save** (D19 §4). One verified backup before the first incompatible overwrite is
   cheap and protects users. A second full decode on every save and autosave is a cost no native save pays today.
6. **Canonical JSON with hex-bit floats inside base64** (D19 §2), and **the evidence rule** (D10 §3: generator
   words per attempt, X69 to X71). They serve hashing and paper gates. They change no author source and no pixel.
7. **The tail protocol** (D10 §2): 20,000 observations per side per batch for p99.9, in every host × build ×
   machine × workload × slot × route × intent × sink cell. This is a measurement programme larger than the product.
8. **A self-made limit.** `device.texels` is 268,435,456 visits per step, fixed across tiles (limits.md:117). At
   UHD that is 32.4 visits per output pixel. The five-frame 3 × 3 case needs 45, so it is refused (L-05) and a task
   was commissioned to find "a legal schedule". **I** A single-frame 7 × 7 gather (49) fails the same way. The
   refusal an artist sees comes from an unmeasured number in our own table. Bound device time, not tap count.

**I** There is a structural cause. Twelve objections are open, most "withdrawn when" a fixture passes or a
measurement exists, and the run may not execute anything. D04 §6 says so itself: "text does not withdraw it". The
only available reply to an objection is more specification. That is how a contract that "adds no author surface"
gained three arguments on every read.

### 3.2 Real risks the vocabulary hides

1. **Nothing has run, and the document set is growing toward a format freeze.** "Agreed", "accepted" and
   "delivered as a design" describe two models agreeing in text. The previous kit was built, passed CI and was
   never shown working in the app (workspace goals page). The largest risk is repeating that at greater size.
2. **A source-basis denoiser reads ungraded pixels.** "Source bases initially bind `Source` only" (D13a) means a
   five-frame denoiser placed after a grade sees raw neighbours, and its own centre frame must be raw too. An
   artist will see the grade ignored or doubled. The text records it as a withheld projection.
3. **Plugin parameters become second-class in the editor's own animation tools** (2.6). Artists touch keys more
   than anything else in this system.
4. **Bytes moved per frame are unbudgeted.** D04 §3 counts resident bytes. **I** For the custom-kernel five-frame
   case, 135 tiles × 5 inputs × 272² × 16 bytes is about 762 MiB staged in and 127 MiB out per UHD RGBA32F frame
   (an upper estimate; edge tiles are smaller). That is about 0.87 GiB of copying before the kernel does any work,
   and a runner staging copy would roughly double it. BM1's staged result of 2.544× (D10 §4) points the same way.
   The one-memory ABI makes one copy in structural.
5. **One CPU plugin anywhere drops an EffectCraft stack off the device** (D01 E-12). The documents file this under
   "route". The artist sees playback fall off a cliff.
6. **Pointer latency.** With the runner, a tool call crosses a process and returns a restated edit per sample. D10
   sets a one-frame target. Nothing estimates it.
7. **The development loop does not update what is on screen.** tooling §1: after a rebuild, "2 placements still
   pinned" to the old digest. The author must upgrade or re-apply the effect on each save (section 5).
8. **Cuts get lost in merges.** F1's cut table (probes, native tier, five permission families, Element, transfer)
   has no row in the merge votes, and D04 r2 kept probes. The process records additions better than removals.

## 4. One competing design: declared nodes and reducers

**P** Three artifacts. The host owns everything else.

1. **Recipe** (data, no code). A graph of host kernels with parameter expressions. Glow is one line:
   `add_light(src, blur(highlights(src, 0.8), px(radius)), 1.0)`. No guest code runs, so no runtime question.
2. **Node** (code, pure). One WGSL function or one Wasm kernel function. Its inputs are declared statically on the
   builder: port, basis and range, stage, edge, reach. The host resolves, admits and builds the cache key before any
   guest code runs. There is no plan call, no probe and no extension token.
3. **Reducer** (code, pure with respect to writes). `fn(event, snapshot, state) -> (marks, next state or proposal)`.
   It may read the immutable snapshot through the gate. It never holds a transaction or handle between calls. The
   host owns state, does the compare-and-swap, and re-runs the function on a conflict. A job is the same function
   called in steps: return `More(cursor, progress)` or `Done(proposal)`. A fill job returns candidates as its
   proposal and the host adopts one.

Parameters live in native lanes; the record is the short one of 2.6; permissions are the six of 2.9.

### 4.1 Author source for (b), a five-frame temporal smooth

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Smooth {
    #[param(range = 0.0..=1.0, default = 0.5)]
    amount: f32,
}

fn smooth(cx: &Cx<'_, Smooth>, src: &Frames<'_>, out: &mut TileMut<'_>) -> Result<()> {
    let k = cx.params().amount;
    out.fill(|x, y| {
        let mean = src.iter().map(|f| f.get(x, y)).sum::<Rgba>() / src.len() as f32;
        src.at(0).get(x, y).lerp(mean, k)
    });
    Ok(())
}

fn plugin() -> Plugin {
    Plugin::new()
        .node("smooth", smooth)
        .frames("src", Basis::Source, -2..=2, Edge::Repeat)
}

craft_plugin::export!(plugin);
```

The current documents need about 18 named types for the same effect (`Entry` and its three types, `Raster`,
`Source`, `PlanCx`, `Graph`, `Req`, `Temporal`, `Sample`, `Stage`, `Edge`, `Kernels`, `Reach`, `RunCx`, `Tile`,
`TileMut`, `Plugin`), a plan function, a kernel function and a kernel registration. This source names 10.

### 4.2 Author source for (d), the ruler tool of example (i)

```rust
use craft_plugin::prelude::*;

#[derive(Data, Clone, Default)]
struct Lines {
    lines: Vec<(Point2, Point2)>,
}

fn ruler(ev: &ToolEvent<'_>, saved: &Lines, marks: &mut Marks<'_>) -> Result<Option<Lines>> {
    marks.space(Space::Document);
    for (from, to) in saved.lines.iter().copied().chain(ev.drag()) {
        marks.line(from, to).stroke(Stroke::hairline(Ink::Accent));
        marks.hud(to, |ui| ui.label(t!("ruler.length", pixels = (to - from).length())));
    }
    Ok(ev.released().map(|(from, to)| {
        let mut next = saved.clone();
        next.lines.push((from, to));
        next
    }))
}

fn plugin() -> Plugin {
    Plugin::new()
        .tool("ruler", ruler)
        .state::<Lines>(Scope::Canvas)
        .cursor(Cursor::Crosshair)
        .shortcut("R")
}
```

A tool that edits the document returns a proposal instead of state and declares `.edits::<image::Layers>()`.

### 4.3 Counts, as far as the documents allow

| Measure | Current, as documented | Competing |
|---|---|---|
| (a) author concepts | 14 | 7 (package, id, params, input, recipe, layout, fixture) |
| (a) guest calls and runner crossings per changed frame | 1 plan | 0 |
| (b) author concepts | 27 | 11 |
| (b) per-read decisions in code | 15 | 0, declared once |
| (b) guest calls and runner crossings per frame, W workers | 1 plan + W | W |
| (b) pixel copies per UHD 32F frame | about 762 MiB in, 127 MiB out | the same |
| (b) full-frame passes beside the kernel's own six | 5 in, 1 out, 1 check | the same |
| (d) author concepts | 24 | 10 |
| (d) state copies per event | 0 | 1 in, 1 out, at most 64 KiB |
| (d) conflict paths the author writes | 3 (`record_result`, revision, retry) | 0 |
| Saved-result validity with the guest gone (D20) | open | answered for nodes and recipes: reads are static data |
| Editor code: temporal resolver | 5 bases × 4 stages × 3 edges, 6 support forms | 3 bases per declared port |
| Editor code: lanes | new projection in three editors | existing native properties |
| Kit code added | none | recipe evaluator, expression grammar, reducer state store |

### 4.4 Where it clearly loses

1. **Plans that are programs.** Example (d) Retime picks `at` or `anchor` by clamp and one of three blends. D129
   compound effects walk a user-edited child graph. AE002 emits particles along an animated contour with a variable
   number of passes. A recipe language grows `select`, `repeat` and scalar dataflow until it is a worse `plan`. The
   competing design must keep `plan` as a second tier, and for those entries it is no smaller.
2. **Read sets that depend on keyed values.** An echo with a keyed count over-fetches up to 30 frames, or the
   declaration grows a count form.
3. **Straight-line interactive commands.** Example (g) Distribute asks typed questions mid-run. A reducer turns
   that into a hand-written state machine and gives up rule R4.
4. **Live audio.** A compressor carries envelope state across 64-sample blocks. Round-tripping state through the
   host each block loses to the current pinned instance. The path to SoundCraft is weaker.
5. **Two-round content probes** (2.1), and **brushes that sample the canvas per dab** (`canvas-read@1`), where
   state and snapshot traffic per event is higher.

### 4.5 Where it wins

No guest code, no runner and no plan call for the common effect. Admission, cache identity and dependency
description are computed without the guest, which answers D20 for those entries. The author surface for (b) and
(d) roughly halves. Conflicts, retries and stale replies become the host's work because a pure function can be
re-run. **My reading:** the current design should absorb its static declarations and reducer-style tools as the
default tier and keep `plan` and stateful sessions as the second tier. It should not be replaced by it.

## 5. The first plugin test

Could an unfamiliar developer write, preview, diagnose, save, disable and upgrade a simple effect, from the text?

| Step | EffectCraft | FilmCraft | PhotoCraft |
|---|---|---|---|
| Write | Yes: sdk §1.3, §3.4, tooling §1 | Same source | **Stops**: layout for a colour effect |
| Preview | Yes on paper: tooling §1, §4 | **Stops** | Stops: which of three slots |
| Diagnose | Yes: tooling §4 errors, §7 | Not reached | Not reached |
| Save | **Stops** | Not reached | Not reached |
| Disable | Partly | Not reached | Not reached |
| Upgrade | Stops | Not reached | Not reached |

- **EffectCraft, first stop: save.** tooling §4 says saving records the development digest and warns once. D19 §7
  and merge M1 say no write may leave disposable storage before a freeze gate that needs installed-reader tests.
  The developer cannot tell whether Save works, or what an autosave does, in the first increments.
- **EffectCraft, a caution at write.** sdk §5.1.2 has `g.read(input)`. D04 §1 requires a basis, stage and edge on
  every read and a declared layout, and X2 renames the kind. D04 §5 says nothing changed for authors. The developer
  who reads both does not know which to type. The author guide D09 does not exist at this revision.
- **EffectCraft, disable.** The switch is documented (spine §3). The consequence is split across D04 §2 (exports
  stop) and D19 §4 ("shows the local switch"). No text tells the user to bypass the placement to export.
- **EffectCraft, upgrade.** `[[migration]]` needs one row per prior digest with the old package file as a build
  input; "missing source rows mean no upgrade from that digest" (tooling, "Saved schema inputs"). A bug-fix rebuild
  with identical parameters is a new digest, so every placement stays on the old build until an explicit upgrade.
  In the development loop the text says "use an explicit undoable upgrade" and names no command or control.
- **FilmCraft, first stop: preview.** No guest runtime is linked and the developer switch is unwired (D01). The
  only slot table is `apps/filmcraft.md` §2, written against an older pin and graded XL for `raster.effect`. Also
  unanswered: D19 §2 says FilmCraft's keys cannot hold every ease, so step 5 of F1's first hour ("add
  `#[param(animated)]`") has no defined result there.
- **PhotoCraft, first stop: write.** A colour effect must say what it means on a CMYK or Lab document. sdk §5.1.7
  has `needs.layouts`; merge F1-O1 replaced the idea with "declared channel semantics, alpha treatment, auxiliary
  preservation and supported conversions" and gave no syntax. Then preview: three slots (filter menu, smart filter,
  adjustment layer) with different save behaviour, and D19 §2 admits static lanes only.

**I** So the honest answer is: one host, three of six steps and part of a fourth, on paper.

## 6. Verdicts

Each line: decision, verdict, then the smallest observation that would change my mind.

1. **Life cycle, late resolution, probes: revise.** One sample case whose plan needs a second probe round that
   over-request cannot serve within budget.
2. **Five bases, stage and edge per read: revise.** One effect that must read one port at two stages in one plan,
   where two declared ports cannot express it.
3. **Ports with versioned slot constraints: revise.** One sample case that needs a single saved placement live in
   both FilmCraft's transition slot and EffectCraft's stack.
4. **Dispositions and consumer census: revise.** A bypass that a census row catches and the differential fixture
   against a native control does not.
5. **State per occurrence × generation × route: revise.** An artist task that needs a past session's failure shown
   on reopen before any evaluation.
6. **D19 placement record: revise; reject keys in the payload.** A first-increment parameter that no native lane in
   EffectCraft can hold, or a sample case needing cross-editor paste of animated placements.
7. **Runner on macOS: accept for the kernel tier; revise its scope.** An interpreted plan call above 1 ms median on
   a representative plan, which would move all guest code to the runner from the start.
8. **Nine shapes, sixty kinds: revise.** A three-editor sample case in the first increments that needs a contract
   outside node, session entry and asset.
9. **Thirteen permission families: revise.** A sample case not graded blocked or host-only that needs `transfer`,
   `ui.replace` or `native`.
10. **Four compute paths: reject the native tier; accept three.** A sample workload where guarded Wasm SIMD misses
    2× and neither a shader nor a host lowering exists.

### Three changes I would make first

Ranked by how much each shrinks the design without losing a workflow in `cases.tsv`.

1. **Keep authored values and keys in native lanes and cut the placement record to its pin and private data**
   (2.6, with 2.3 and 2.5). It removes a cross-host key model, a projection layer in three editors, FilmCraft's
   richer evaluator, the binding grammar, the saved diagnostic and five record fields. It is also the one choice
   both leads call irreversible, so it is the one to shrink before anything is written. Loses: animated structured
   parameters where an editor has no lane, which D19 withholds anyway.
2. **Declare reads on ports; make `plan` optional** (2.1, 2.2, section 4). Three bases, stage and edge on the port,
   reductions declared instead of probed, no extension token for core reads. Workflow (b) drops from 27 concepts to
   about 11, the declare state vanishes for most entries, and D20 gets an answer for them. Loses nothing, because
   `plan` remains for entries that need a program; the cost is two tiers of declaration to document.
3. **Bind at the native effect seam; replace the census, the state matrix and three of four rechecks with one
   differential fixture per editor and "an error is never pixels"** (2.4, 2.5, 2.1). Thirty-one fixtures become
   three plus a short bypass list. Loses only behaviour stricter than native, kept as one explicit row.

A fourth, nearly free: put F1's cut table to a recorded vote (2.8, 2.9, 2.10), so the removals cannot be dropped
by the next merge.

## 7. What I could not judge from the documents

- Whether the newer untracked chapters already answer any of this. They are outside the reviewed revision.
- Lines of editor code for either design, and whether 2,500 adapter lines is reachable.
- Any timing: interpreter plan cost, runner crossings, copy cost, pointer latency. My copy figures are arithmetic
  on D04's own tile numbers.
- Whether `device.texels` charges host kernels as well as custom shaders. I read one row of limits.md.
- Which code-generation entitlement a signed build needs. The public reports D04 cites disagree; I did not re-read.
- Whether each of the 300 cases survives each cut. I checked case text and grades, not the per-case joins. The
  12 rows that mention audio decide whether `audio.effect` belongs in the first registry.
- Whether EffectCraft's native properties can hold every first-increment parameter type. That is the check that
  would confirm or sink change 1, and it needs a reading of `props.rs` I did not do.
