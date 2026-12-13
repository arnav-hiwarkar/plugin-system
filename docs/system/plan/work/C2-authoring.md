# C2 · Authoring forms and the IR decision (X9)

Worker C2, Package C, 13 Dec 2026. Design research. Evidence tags: **paper** (this repo's design docs),
**source** (code read), **public** (public vendor docs, accessed 2026-12-13), **measured** (run here),
**hypothesis** (proposal not yet tested). No GPL code or competitor SDK internals were read.

## 0. Answer

1. **X9: no.** The compute wire `Plan` (compute.md §3 "Wire form") is not the right author-facing
   chain or graph IR. It is a lowered, per-request instance. Quality branches are already chosen
   ("Emit only the selected branch"), pixel lengths are already resolved through `cx.px`, probes arrive
   as separate rounds and admission data (needs, footprints and regions) is host-derived. It has no
   stable author IDs, no names and no parameter expressions. MC106 (a typed port rewrite with stale-patch
   rejection) cannot be expressed against it. **paper**
2. **Shared typed IR: yes, but one level up, with a narrow scope.** It is a *Recipe*: a typed acyclic
   dataflow graph of the same host operations, with stable node IDs, parameter bindings kept as bindings,
   declared feedback streams, at most one probe level and no loops or side effects. A chain is surface
   syntax that lowers into a Recipe. The single source of truth is the host-kernel registry
   (compute.md §4 already generates SDK methods and host checks from it). The wire Plan and the Recipe
   are two projections of that registry, not one type. **hypothesis, probe-backed**
3. **The first SDK ships code only, plus a read-only plan view.** No chain or graph author form ships
   in the first SDK. The stronger alternative, code-first with a generated graph *view* of the lowered
   plan, gives most of the debugging value of a graph for every effect at near-zero contract cost. The
   Recipe arrives later as data, alongside the existing data forms (D129 `Compound`, D94 `asset.macro`,
   material `asset.template`), and is interpreted by one host entry that calls the same `Graph` builder.
4. **Code-only:** the stateful point-pick guide tool (`tool.pointer`). Gesture phases, cancel-restores-base,
   live state, hover coalescing, ordered side effects and compare-and-swap records are sequencing, not
   dataflow. Its "remember the last mode" requirement belongs to the host as a tool option (`Params`),
   not to plugin state.
5. **Probe (measured):** a dependency-free Rust crate defines the Recipe and Chain types and a canonical
   text form. Its 8 tests pass. Two mutations show that the falsifiable test fails: ignoring topological
   order fails 5 of 8 tests, and a printer that drops one binding fails 2 (§9).

## 1. Evidence base

| Source | What it fixes for this study | Tag |
|---|---|---|
| sdk.md §1.3, §5.1.2 | `plan(cx, inputs, g)` builds a graph with `Graph` methods and touches no pixels; handles are copyable | paper |
| sdk.md §5.1.5 | `Feedback::history(g, back, initial)` and `keep(g, image)`, declared with `.feedback(origin, step, depth, interval)`; limit `feedback.history` (8) | paper |
| sdk.md §5.1.6, compute.md §3 "Content probes" | A probe returns `None` in its first round and the plan calls `g.defer()`; `probe.rounds` = 2; no custom code or nested probes | paper |
| sdk.md §5.1.7 | `.optional_input("mask", Coverage::Mask)`, `cx.input(name)` returns `Option<Input>` | paper |
| sdk.md §5.13, ui.md options bar, kinds.md `tool.pointer` State | A tool's `Params` are its options, shown by the host; tool state is session state; gesture state is discarded on cancel | paper |
| compute.md §3 "Wire form" and "Admission" | Plan = library revision, inputs, ordered passes, outputs, streams; argument = literal bits, parameter ID, value reference or built-in; only the selected quality branch; no same-step feedback; cycle detection | paper |
| compute.md §4 | "Generate SDK methods and host parameter checks from the same records" (`HostKernel` tagged family) | paper |
| sdk.md §5.1.5 `Compound` (D129), kinds.md `asset.macro` (D94), `material.node` and `asset.template` | Three data-form author IRs already exist: a nested-entry graph, a typed command chain and a host material graph | paper |
| W07-challenge.md, roadmap.md:115-117 | The graph path measured 1.01 to 1.015× direct host code (guest plan) | paper, cites measured |
| W08-allocation.md:61-64, LEDGER X9 | Narrow P4 to one decision: is the wire graph the author chain IR? Use MC106 and one EffectCraft case | paper |
| products/proofs.md:29 (MC106), video/ae.tsv AE029 (Deep Glow 2) | Port rewrite with signature, fan-out and cycle checks plus stale-patch rejection; multiscale HDR glow with border reach | paper |
| Blender manual, Simulation Zone | Frame-to-frame state is a bounded *zone* with explicit input and output state, not a free cycle | public: https://docs.blender.org/manual/en/latest/modeling/geometry_nodes/simulation/simulation_zone.html |
| Unreal docs, Nodes and Functions | Two pin kinds: execution pins set order, data pins carry values. Pure nodes re-evaluate for each consumer | public: https://dev.epicgames.com/documentation/en-us/unreal-engine/nodes-in-unreal-engine, https://dev.epicgames.com/documentation/en-us/unreal-engine/functions-in-unreal-engine |
| Max tutorial 5 and `trigger` reference | Message order follows layout (right to left, bottom to top). `trigger` exists to force order | public: https://docs.cycling74.com/learn/articles/basicchapter05, https://docs.cycling74.com/api/latest/max8/refpages/trigger |
| Shadertoy practice, ISF primer ch. 7 | A buffer that reads its own previous output is the standard feedback idiom; ports ping-pong two textures | public: https://docs.isf.video/primer_chapter_7 (Shadertoy's own docs were not found; forum and blog only) |

## 2. Task A: temporal glow with a mask and an animated radius

Definition: extract highlights, gate them by an optional mask, blur at `radius` (keyframed by the user,
which the host resolves per frame), add `persistence` × last frame's glow (a trail), keep that for the next
frame, then add it as light over the source. Its nearest catalogue case is AE029 (Deep Glow 2): HDR
energy before tone mapping and halo continuity across tiles.

### 2.1 Code (Rust against the SDK)

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct TrailGlowParams {
    #[param(range = 0.0..=200.0, default = 24.0, unit = Unit::Px)]
    radius: f32,
    #[param(range = 0.0..=1.0, default = 0.8)]
    threshold: f32,
    #[param(range = 0.0..=0.99, default = 0.6)]
    persistence: f32,
    #[param(range = 0.0..=4.0, default = 1.0)]
    strength: f32,
}

struct TrailGlow;

impl Entry for TrailGlow {
    type Params = TrailGlowParams;
    type Access = ();
    type Ext = Req<Feedback>;
}

impl Raster for TrailGlow {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        let lit = g.highlights(src, p.threshold);
        let lit = match cx.input("mask") {
            Some(mask) => g.mask(lit, g.read(mask)),
            None => lit,
        };
        let soft = g.blur(lit, cx.px(p.radius));
        let feedback = cx.require::<Feedback>();
        let previous = feedback.history(g, 1, Initial::Transparent);
        let trail = g.add_scaled(soft, previous, p.persistence);
        feedback.keep(g, trail);
        g.output(g.add_light(src, trail, p.strength))
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("trail-glow", TrailGlow)
        .optional_input("mask", Coverage::Mask)
        .feedback(Origin::PlacementStart, Step::Frame, 1, 8)
}

craft_plugin::export!(plugin);
```

The `.feedback` builder placement, `Initial::Transparent` and the `add_scaled(a, b, k)` argument order are
inferred from sdk.md §5.1.5 and §6.2 and are not confirmed. **paper, signatures partly hypothesis**

### 2.2 Ordered operation chain (canonical text; the probe parses this exact listing)

```
chain 1
param radius px 24.0
param threshold 0.8
param persistence 0.6
param strength 1.0
input source
input mask optional
stream trail 1
step prev history back=1.0 stream=:trail
step src read input=:source
step - highlights threshold=$threshold
step - mask_if_bound coverage=:mask
step - blur radius=px($radius)
step mix add_scaled b=#prev k=$persistence
step - keep stream=:trail
step - add_light base=#src strength=$strength
```

Rules: each step's `in` defaults to the last *image-producing* step. A sink (`keep`) or analysis step
(`statistics`) does not become the current image. `#label` names an earlier step, `$p` binds a parameter
and `:name` names an input or stream. The optional input needs a primitive the code form gets from
`match`: `mask_if_bound` passes `in` through when nothing is bound. Two steps (`mix`, `add_light`) need a
second operand, so the chain needs labels. A chain with labels is a graph with an implicit main edge.

### 2.3 Node graph (JSON-like; the probe's `recipe 1` text is the same content)

```json
{ "recipe": 1, "kind": "raster.effect@1", "library": 1,
  "params":  [{"id":"radius","type":"f32","unit":"px","default":24},
              {"id":"threshold","default":0.8},{"id":"persistence","default":0.6},{"id":"strength","default":1}],
  "inputs":  [{"id":"source","type":"image"},{"id":"mask","type":"coverage","optional":true}],
  "streams": [{"id":"trail","type":"image","step":"frame","depth":1,"initial":"transparent"}],
  "nodes": [
    {"id":"src",    "op":"read@1",          "args":{"input":":source"}},
    {"id":"lit",    "op":"highlights@1",    "args":{"in":"#src","threshold":"$threshold"}},
    {"id":"masked", "op":"mask_if_bound@1", "args":{"in":"#lit","coverage":":mask"}},
    {"id":"soft",   "op":"blur@1",          "args":{"in":"#masked","radius":"px($radius)"}},
    {"id":"prev",   "op":"history@1",       "args":{"stream":":trail","back":1}},
    {"id":"mix",    "op":"add_scaled@1",    "args":{"in":"#soft","b":"#prev","k":"$persistence"}},
    {"id":"keep",   "op":"keep@1",          "args":{"stream":":trail","in":"#mix"}},
    {"id":"out",    "op":"add_light@1",     "args":{"base":"#src","in":"#mix","strength":"$strength"}}],
  "output": "out",
  "layout": {"src":[0,0],"lit":[180,0],"masked":[360,0],"soft":[540,0],"prev":[540,140],
             "mix":[720,60],"keep":[900,140],"out":[900,0]} }
```

`layout` is presentation, outside canonical semantics: it is excluded from the evaluation digest but kept
in the file. The radius animation lives in none of the three forms. It is a keyed parameter, and the host
resolves it per time before `plan`. Here the forms agree.

## 3. Task B: point-pick tool that places guides and remembers its last mode

Definition: Crosshair cursor, snapping to points and guides. Press and drag previews the guide lines and
release commits them. Mode `Horizontal | Vertical | Both` decides which guides are created, and the last
mode is still selected next time.

### 3.1 Code

```rust
#[derive(ParamEnum, Clone, Copy, PartialEq, Default)]
enum GuideMode { #[default] Horizontal, Vertical, Both }

#[derive(Params)]
struct GuidePickOptions {
    mode: GuideMode,
}

#[derive(Default)]
struct GuidePick {
    live: Option<Point2>,
}

impl Entry for GuidePick {
    type Params = GuidePickOptions;
    type Access = GuideEdits;
    type Ext = ();
}

impl GuideMode {
    fn axes(self) -> &'static [Axis] {
        match self {
            GuideMode::Horizontal => &[Axis::Y],
            GuideMode::Vertical => &[Axis::X],
            GuideMode::Both => &[Axis::X, Axis::Y],
        }
    }
}

impl Tool for GuidePick {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, tx: &mut GestureTx<'_, Self>) -> Result<()> {
        match g.phase() {
            Phase::Begin | Phase::Update => self.live = Some(g.latest()),
            Phase::Cancel => self.live = None,
            Phase::Commit => {
                let Some(at) = self.live.take() else { return Ok(()) };
                let owner = g.target_owner()?;
                for &axis in cx.params().mode.axes() {
                    tx.create(owner.slot("guides"), GuideInit { axis, offset: at.along(axis) })?;
                }
            }
        }
        Ok(())
    }

    fn overlay(&mut self, cx: &ToolCx<'_, Self>, view: &Viewport, marks: &mut Marks<'_>) {
        let Some(at) = self.live else { return };
        for &axis in cx.params().mode.axes() {
            marks.guide_line(axis, at.along(axis)).stroke(Stroke::hairline(Ink::Accent));
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .tool("guide-pick", GuidePick::default)
        .cursor(Cursor::Crosshair)
        .snap(SnapPolicy::points().guides())
        .samples(Samples::Latest)
}
```

`GuideEdits`, `g.target_owner()`, `owner.slot("guides")`, `GuideInit` and `marks.guide_line` are
placeholders. The document API has `tx.create` and the `motion.guide { axis, offset }` record
(document-api.md:751, :770), but not a tool-facing guide helper. **hypothesis**

**"Remembers its last mode."** The correct design is that the plugin remembers nothing. `mode` is a tool
option (`Params`), and the host shows, saves and restores it. If the plugin held it in `self`, the
mode would die with the instance and two windows would disagree. kinds.md says tool state is session state
and says nothing about whether options outlive the app session. That is open item O-3.

### 3.2 Chain form (an event-handler list)

```
tool guide-pick
option mode enum(horizontal, vertical, both) = horizontal   remembered-by=host
on update   : set live = gesture.latest                      <- needs a mutable variable
on cancel   : clear live
on commit   : for axis in axes($mode)                        <- needs a loop over a param-derived set
                create motion.guide axis=axis offset=along(live, axis)   <- ordered side effect
overlay     : for axis in axes($mode) line axis at along(live, axis)
```

This is no longer an operation chain. It is a small imperative language with events, variables, loops and
effects: the O4 script tier (tooling.md, Rhai proposal), which the plan defers. The only honest chain form is
a **command macro** (`asset.macro`, D94): "Add guides" with a typed *pick a point* stop and a `mode` argument.
That is a command, not a tool. It has no live preview or hover, and each run is one undo step.

### 3.3 Graph form (Blueprint-style, exec and data pins)

```json
{ "nodes": [
  {"id":"onCommit","op":"event.commit","exec_out":["loop"]},
  {"id":"axes","op":"mode.axes","data_in":{"mode":"$mode"}},
  {"id":"loop","op":"for_each","data_in":{"items":"#axes"},"exec_out":{"body":["make"]}},
  {"id":"make","op":"tx.create_guide","data_in":{"axis":"#loop.item","offset":"#along"}},
  {"id":"along","op":"point.along","data_in":{"p":"#live","axis":"#loop.item"}},
  {"id":"live","op":"state.get","data_in":{"name":"live"}},
  {"id":"onUpdate","op":"event.update","exec_out":["setLive"]},
  {"id":"setLive","op":"state.set","data_in":{"name":"live","value":"#gesture.latest"}} ] }
```

This needs two edge kinds (Unreal's exec and data pins), mutable state nodes and a loop. Where order
is left implicit, results depend on layout (Max's right-to-left rule). Unreal's pure node re-evaluates
for each consumer. Here `along` reads `live` once per loop iteration. That is harmless, but the author must
know the rule. **public**

### 3.4 Verdict: code-only

The tool must stay code-only. A chain or graph would need events, variables, loops and ordered effects,
which is a general programming language and so the deferred script tier. It would also have to reproduce
the gesture contract (restate-from-base on each update, cancel writes nothing, one undo step at Commit,
coalesced hover) and the compare-and-swap record pattern of the Ruler example (sdk-examples (i)). A
visual form for it would be a second, weaker ABI. The macro form covers the non-interactive need.

## 4. Hard counterexample: feedback edge and analysis-dependent step

| Case | Code | Chain | Graph | Wire Plan |
|---|---|---|---|---|
| **Feedback edge**: glow uses last frame's output | `feedback.history(g,1,..)` plus `keep(g, trail)`, declared stream | `history` step plus `keep` step on a declared stream. A literal back-reference to a *later* step is rejected (labels resolve only backwards) | A **cycle edge is rejected** (`Cycle`). Feedback is a `history` source node plus a `keep` sink on a named stream, so the cycle runs through time, not the graph. This matches Blender's simulation zone and the Shadertoy self-buffer | `Stream` record (`previous stream and lag` reference). Admission rejects "same-step feedback" |
| Measured | — | `history back=2` on a depth-1 stream → `HistoryTooDeep`. Two `keep`s on one stream → `KeepCount` | `b=#out` creating mix → out → mix → `Cycle([...])` | — |
| **Analysis-dependent step**: exposure gain = target ÷ mean luma of an earlier step | `let Some(stats) = g.probe_statistics(src) else { return g.defer() };` arbitrary Rust on `stats` | `step st statistics` then `step - exposure gain=div($target,#st.mean_luma)`. Analysis steps do not replace the current image | A `statistics` node has type `Stats`. Only a scalar expression can read it (`#st.mean_luma`), never an image port. Each probe level costs one plan round | Not one plan: **two replies** (probe round, then plan). The wire has no "probe then use" edge |
| Measured | — | One level → `rounds = 2`, output term `exposure(gain=div(0.18,probe[statistics(in=read(...))].mean_luma), in=read(...))`. Nested level → `ProbeRounds(3)` rejected. `blur in=#st` → `WrongType` | Same IR | — |

These two cases separate the forms. Code expresses both freely, but its probe arithmetic is unrestricted
Rust, so a code-to-graph converter cannot capture it. A Recipe expresses both, with typed restrictions. The
wire Plan cannot express the analysis case as one value, because it is two round trips. That alone means
the wire Plan cannot be the author IR.

## 5. Comparison

| Dimension | Code (Rust) | Chain | Graph (Recipe) | Evidence |
|---|---|---|---|---|
| Expressiveness | Everything: loops that build N blur levels from a parameter, helpers, enums, probe arithmetic, kernels, shaders, tools, views | Linear image pipelines. Needs labels for any second operand, and loses linearity at the second branch | Any acyclic image pipeline over host operations, with declared streams and one probe level. No loops or user functions | §2, §4; probe |
| Ergonomics | Best for programmers: types, IDE, tests and docs. Hardest for artists. W07 counts 16 concepts and about 36 names for glow | Best for short look-dev ("add a step") and macros. Reads top-down | Best for branching material work (MC, TC: 123 graph products in products/nodes.md and generators.md, zero code plugins) | paper |
| Determinism | Plan must be pure. The SDK cannot stop `HashMap` iteration or a global from leaking into node order. Wire admission and caching catch only part of it | Order is the file order and is explicit | Order is derived: canonical topological order, ties broken by stable ID. Measured: 500 shuffles give one canonical text | probe; compute.md §3 |
| Dataflow vs sequencing | Both, so the author can mix them up | Sequencing that pretends to be dataflow. Fails at the first fan-in | Pure dataflow. Effects are restricted to `keep` and named outputs. No exec pins | public (Unreal, Max) |
| State and time | `history`/`keep` and placement data. Tools hold `self` state | Stream declarations plus `history`/`keep` steps | Same. Time-shifted reads (`temporal.frame`) are ops with a time argument | sdk §5.1.5 |
| Feedback loops | Through `Feedback`. A same-step cycle cannot be built, because handles exist only after creation | Backward labels only, so cycles cannot be written | Cycles are detectable and rejected. Feedback goes through streams | probe |
| Versioning | SDK semver plus the wire registry. Code recompiles against new op revisions | Op revision per step (`blur@1`) | Op revision per node, recipe format version and stable IDs. Migration is an ID-keyed patch | tooling §11 |
| Diff and merge | Git line diffs of code. A semantic merge is up to the reader | Line per step, but inserting a step renumbers unlabeled `s<n>` IDs, so label everything that is referenced | Canonical text gives one line per node, sorted by dependency order then ID. A one-port rewrite (MC106) is a one-line diff. Layout lives in a separate block | probe |
| Diagnostics | Compile errors plus `craft-ext check`. Plan errors point to the `plan` function, not the call | Per-step position. Errors name the step | Per node and argument: `MissingArg{node,arg}`, `WrongType{node,arg}`, `Cycle[ids]`, `HistoryTooDeep(stream)`, `ProbeRounds(n)` | probe error enum |
| Debugging | Breakpoints in `plan` show the graph *being built*, not pixels. Needs a plan view | Step preview (the result after step k) is natural | Node preview selects an intermediate under the same authority (compute.md §3 nested effects already specifies a "preview of an intermediate node") | paper |
| Authority | Entry grants (`Access`, extensions) are checked at compile, build and host | A chain is data run by a host entry that holds no grants beyond the ops it lists | Same as chain. A Recipe can hold *no* authority beyond what its ops derive (`layers.layer` derives `media.read`). Install consent shows the op list | sdk §5.1.5, D129 |

## 6. The IR decision

### 6.1 Why the wire Plan is not the author IR

| Wire Plan property (compute.md §3) | Why an author IR cannot have it |
|---|---|
| One reply per request, with quality, time, scale and probe answers fixed | An author edits one recipe that serves every request |
| "Emit only the selected branch" | Authors need both branches stored |
| Arguments are literal bits, a parameter ID or a value reference. Derived values (`cx.px(radius)`) are already computed | `px($radius)` must remain a binding, or scale changes break it. The probe's "baked binding" falsifier shows this |
| Probe answers arrive in a second reply | An analysis step is one node, not two documents |
| Indices into descriptor tables, count-prefixed, with no names | MC106 needs stable IDs, names and revisions to reject a stale patch |
| Needs, footprints, regions and repeat expansion | Host-derived. Authors should never write them |
| Registry appends only (`wire_min`) | A document format must migrate saved recipes, not only append |

### 6.2 What is shared

One registry record per host operation (`HostKernel` family, compute.md §4) generates four things: the SDK
`Graph` method, host parameter checks, the wire tag, and (new) the **Recipe op signature** (ports, types
and scalar arguments). That is the only shared type. The lowering is shared code too. A host entry
`org.craft.recipe` is a `raster.effect` whose `plan` walks the Recipe in canonical order and calls the
*same* `Graph` builder a Rust author calls. Recipe and code therefore produce wire plans through one path.
They can be compared byte for byte in the qualification suite, and no second plan implementation exists.

### 6.3 Typed sketch (design; the probe implements a reduced version)

```rust
pub struct Recipe {
    pub format: u16,
    pub kind: KindRef,
    pub library: LibraryRevision,
    pub params: Vec<ParamDecl>,
    pub inputs: Vec<InputDecl>,
    pub streams: Vec<StreamDecl>,
    pub nodes: Vec<RecipeNode>,
    pub outputs: Vec<(OutputName, NodeId)>,
    pub layout: Layout,
}

pub struct NodeId(Box<str>);

pub struct RecipeNode {
    pub id: NodeId,
    pub op: OpRef,
    pub args: BTreeMap<ArgName, Arg>,
    pub quality: Option<Quality>,
}

pub enum OpRef {
    Host { kernel: HostKernelId, revision: u16 },
    Shader { member: PackageMember },
    Kernel { member: PackageMember },
    Entry { target: Nested },
    History { stream: StreamId, back: u8 },
    Keep { stream: StreamId },
    Probe(ProbeKind),
}

pub enum Arg {
    Port(NodeId),
    Input(InputId),
    Scalar(ScalarExpr),
}

pub enum ScalarExpr {
    Lit(f64),
    Param(ParamId),
    Builtin(Builtin),
    ProbeField(NodeId, ProbeField),
    Px(Box<ScalarExpr>),
    Unary(UnaryFn, Box<ScalarExpr>),
    Binary(BinaryFn, Box<ScalarExpr>, Box<ScalarExpr>),
}

pub enum PortType { Colour, Grey, Coverage, Vector2, Vector3, Label, Spline, Mesh, Stats }

pub struct Layout {
    pub positions: BTreeMap<NodeId, [f32; 2]>,
    pub groups: Vec<Group>,
    pub notes: Vec<Note>,
}
```

`PortType` reuses the D22/D96 socket list so `material.node` graphs and raster recipes share one type set.
`Builtin` is time, frame, scale, seed or quality. `UnaryFn` and `BinaryFn` take their definitions from
`craft::math` (`min`, `max`, `clamp`, `exp2`, `log2`, `pow_positive`, `sin_cos`), so evaluation is identical
on every machine.

### 6.4 Where the IR stops (hard edges)

1. **No loops or recursion.** A fixed repeat maps to the wire's `repeat` (1–64). A parameter-dependent count
   (N pyramid levels from radius) stays in code.
2. **No user functions.** Reuse is a sub-recipe instance (`asset.template`) with published ports, which means
   inlining with stable instance IDs.
3. **One probe level** (`probe.rounds` = 2), with probe fields usable only in `ScalarExpr`.
4. **Effects limited to `keep`, outputs and named outputs.** No document edits, records, UI or I/O.
5. **Opaque members.** Shaders, kernels and models are referenced by package member and digest. Their
   bodies are not part of the IR.
6. **Processor kinds only**: `raster.*`, `material.node` and later `mesh.effect` and audio graphs. Tools,
   commands, views, jobs and hooks are out of scope (§3.4). Commands already have `asset.macro`.
7. **No authority of its own.** The op list derives grants, and consent shows that list.

### 6.5 The stronger alternative, and why it wins first

*Code-first with a generated graph view.* Every effect, whatever its form, produces a wire Plan per
request. A developer tool (`craft-ext plan --view`, plus an in-app "plan" panel) can decode the plan and
draw it as a read-only node graph. It would show the selected branch, resolved pixel radii, reach, CPU or
GPU placement, fused groups and per-node cost. Debug builds can attach a source location to each `Graph`
call (`#[track_caller]` on builder methods; **hypothesis**), so each node links to `file:line`. That gives
code authors the graph's best property, inspectable dataflow with per-node preview, with no new author
contract, no format to version and no round-trip promise. It cannot edit, so it does not compete with the
Recipe. The Recipe earns its place only when non-programmers must *create* effects: MaterialCraft and
TextureCraft graph packs (123 products, zero code), EffectCraft compound presets (D129) and templates.

**Recommendation:** the first SDK ships the code form and the plan view. Reserve `Recipe` format 1 on paper,
and build it when the first graph host (MC or TC, Package B3) needs plugin-shipped graphs. At that point
fold D129 `Compound` into it as a Recipe restricted to `OpRef::Entry` nodes, so there is one graph data
form, not two (**hypothesis**; it needs a D129 owner check).

## 7. Round-trip boundaries

| Path | What survives | What cannot |
|---|---|---|
| Chain → Graph | Everything. Lowering is total for a valid chain. Measured: chain-lowered and hand-written graphs evaluate identically in 3 environments | Unlabeled step identity (`s3`) is positional, so label any step another step references |
| Graph → Chain | Graphs that are a spine plus backward references. Always possible with labels, but a wide graph becomes an unreadable label soup | Layout, groups and notes (no place in chain text unless kept as a sidecar) |
| Graph → Code | Always: emit straight-line Rust with one `let` per node in canonical order, `match` for optional inputs, `let Some(..) else defer` per probe and `feedback.history`/`keep` | Layout and notes (they could become a sidecar). Exact reproduction of node IDs needs generated names |
| Code → Graph | Only plans in the *recipe subset*: straight-line builder calls whose arguments are params, literals, `cx.px` and the `ScalarExpr` functions, plus `match` on `cx.input` and `cx.quality()` | Loops with data-dependent counts (they unroll per request: that is the *plan view*, not a recipe). Helper functions, closures and traits (inlined, so structure is lost). Arbitrary probe arithmetic. Any other use of `self`, statics or `cx.data`. Error and user messages. Anything outside `plan` |
| Code → Graph → Code | Only for subset code, as alpha-equivalent code: names may change, comments and formatting are lost, helpers are inlined | Everything in the row above |
| Graph → text → Graph | Exact: `parse(print(canonical(g))) == canonical(g)`, idempotent. Measured over 500 permutations | Layout is kept, but outside the digest |

Converting code to a graph is therefore *analysis*, not a supported round trip. Do not promise it. A
"convert to graph" action may exist only as a best-effort import that refuses outside the subset and names
the construct it refused.

## 8. Path to a later visual builder (no implementation)

1. **Plan view first** (§6.5). It needs the wire decoder, which exists anyway, plus a host graph widget.
   ui.md already lists `ui.node_graph(&mut ui::Graph)` with typed ports, connect and disconnect.
2. **Recipe as inert content.** Ship recipes as `asset.template` package members, validated and indexed
   without evaluation (as products/nodes.md proposes for MaterialCraft). The `org.craft.recipe` entry
   evaluates them. Install consent shows the derived op list.
3. **Builder = the host's existing graph editor over Recipe.** The palette comes from registry records
   (op signature, port types, units, ranges, locale). Drag and drop creates a node with a fresh stable ID.
   A wire is accepted only when port types match, which encodes the type check in the UI. Every edit is
   a typed patch (`SetArg{node, arg, value, base_revision}`, `AddNode`, `RemoveNode`), which is MC106's model.
   It is validated by the same `check` + `canonical` before commit, with stale-revision rejection.
4. **Templates** are sub-recipes with published ports and parameters (D129 `Published` semantics:
   stable `PublishedId`, multiple destinations, one sampled lane).
5. **Preview** of a node = evaluate the Recipe with that node as the temporary output under the same
   authority and a private cache key (compute.md §3 already states this rule for nested intermediates).
   Chain step preview is the same with the node = step k.
6. **Export to code** (§7) is the escape hatch when a recipe outgrows the IR. It is one-way, with a note.

## 9. Probe (measured)

Location: `~/.cache/craft-plan/C2/probe` (`src/lib.rs` 606 lines, `tests/round_trip.rs` 176 lines, no
dependencies). Command:

```
cd ~/.cache/craft-plan/C2/probe
CARGO_TARGET_DIR=~/.cache/craft-plan/C2/target TMPDIR=~/.cache/craft-plan/C2/tmp cargo test --offline -j 1
```

Result on this machine, 2026-12-13, rustc 1.99.1: built in 10.6 s, `test result: ok. 8 passed; 0 failed`.

| Test | What it proves |
|---|---|
| `authored_order_is_not_evaluation_order` | A graph saved in GUI order (sinks first) fails a listed-order evaluator with `UseBeforeDefinition`, so canonical order is required |
| `graph_text_round_trip_preserves_order_and_bindings` | `parse(print(canonical))` equals the canonical form and is idempotent. Evaluations match at scale 1, 0.5 and 0.25, with and without the mask (radius 40 → `20.0` at half scale; unbound mask bypassed) |
| `chain_round_trip_and_equivalence_with_graph` | Chain text round-trips. The chain lowers to a recipe that evaluates identically to the hand-written graph |
| `every_node_permutation_has_one_canonical_text` | 500 seeded shuffles of node order produce one canonical text (property test, built-in LCG) |
| `falsifier_reordering_canonicalizer_is_caught` | Sorting nodes by ID instead of topologically, or sorting chain steps by op, changes the evaluation and is detected |
| `falsifier_dropped_or_baked_binding_is_caught` | Dropping `k` gives `MissingArg`. Replacing `$strength` by its current literal value changes the evaluation under a non-default environment |
| `feedback_cycle_is_rejected_but_history_is_admitted` | A cycle gives `Cycle`. `history` deeper than the stream gives `HistoryTooDeep`. Two `keep`s give `KeepCount` |
| `analysis_dependent_step_costs_a_probe_round_and_nesting_is_bounded` | One analysis level = 2 rounds. A nested level gives `ProbeRounds(3)`. Using `Stats` as an image gives `WrongType` |

**Mutation check (measured; the mutants were run in a scratch copy, then deleted).** M1: a canonicalizer that
picks the lowest ID instead of a ready node → 5 of 8 tests fail. M2: a printer that omits the `k` binding →
2 of 8 fail (both round-trip tests). The falsifiable test is live: canonicalization that changes evaluation
order or drops a parameter binding fails it.

Limits: evaluation is symbolic (term strings), not pixels. It shows order and binding preservation, not
numeric equivalence with the host kernels. The op set is the 10 operations of the two tasks.

## 10. Smallest viable author API

For the first SDK (agrees with W07's minimal core):

- **Code only.** `Raster::plan` plus the W07 node calls (`read`, `output`, `blur`, `highlights`,
  `add_light`, `add`, `multiply`, `constant`, `empty`), with `mask` and `add_scaled` added if the trail
  glow is a fixture. `Feedback` and probes stay behind extensions and are not needed for the first proof.
- **One devtool:** `craft-ext plan <package> --entry <id> --at <time> --scale <s> [--view]`, which prints or
  draws the decoded wire plan with node source locations. No new runtime contract.
- **Reserved, not shipped:** the `Recipe` format number and the rule that registry records will generate
  Recipe op signatures. Writing this into compute.md §4 now costs one sentence. It prevents a second op
  vocabulary from appearing later in MaterialCraft.

Nothing about chains ships. A chain is Recipe syntax and arrives with the Recipe. For commands it already
exists as `asset.macro`.

## 11. The two named cases

**MC106 (MaterialCraft port rewrite).** Swap two compatible inputs, reject a stale patch and leave untouched
branches cached. On a Recipe the swap is `SetArg{node:"blend", arg:"a", value:#n7, base:rev}` plus the mirror
patch, one transaction. The checks are the probe's `check` (signatures and types), `canonical` (cycle
freedom) and the downstream closure from the canonical order (dirty set; the diamond case is handled because
the closure is a set). The canonical diff is two lines. On the wire Plan none of this is possible, because
it has no stable IDs and no revision, and it is regenerated per request. **This case decides X9.**

**EffectCraft AE029 (Deep Glow 2).** Multiscale HDR glow with per-channel radii and lens dirt. Fixed scale
counts (compute.md §16 "Multiscale glow": quarter, one and four times the radius, plus a streak) fit the
Recipe as four `blur` nodes with `mul($radius, 0.25)` and similar. Channel-specific radii are three blurs
and a channel merge. A *user-chosen* number of scales, as in the product's quality slider, does not fit the
Recipe. It needs code, or a closed `quality` switch over pre-built branches. Lens dirt is `layers@1`, an op
whose authority (`media.read`) is derived and shown at consent. Verdict: core look fits the Recipe; the
product as shipped needs code. That is the expected split.

## 12. Open items

| # | Item | Owner |
|---|---|---|
| O-1 | Confirm `.feedback(..)` builder placement, `Initial` variants and `add_scaled` argument order in sdk.md | SDK editor |
| O-2 | Does a tool-facing guide creation helper exist, or is it `tx.create` on `motion.guide` only? Which access type? | document-api owner |
| O-3 | Do tool options (`Params`) persist across app sessions and windows, and per document or per app? kinds.md says only "Session" | UI and persistence owners |
| O-4 | Add one sentence to compute.md §4: registry records also generate Recipe op signatures (reserved) | Package C |
| O-5 | Fold D129 `Compound` into Recipe (`OpRef::Entry`) when Recipe lands, or record why two graph data forms are kept | D129 owner |
| O-6 | `#[track_caller]` source locations on `Graph` methods: cost in Wasm debug builds and whether locations may enter a plan reply (they must not enter the fingerprint) | SDK and engine |
| O-7 | Numeric equivalence: build one recipe and one Rust plan for the trail glow and compare wire bytes and pixels in the qualification suite | Package B3 when MC or TC starts |
| O-8 | Whether a chain surface is worth shipping at all next to the Recipe graph and `asset.macro`. Evidence so far: chains break at the first fan-in | Revisit with B3 user tests |
