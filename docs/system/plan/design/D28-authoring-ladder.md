# D28 · Declared reads first: the authoring ladder against 300 cases

> **Integrator note (Fable, 15 December 2026).** Task D28 (fresh Fable 5.2 High, Mac), written 07:37 UTC. The
> authoring ladder tested on all 300 cases, with the per-case table in [D28-ladder.tsv](D28-ladder.tsv). Verdict:
> "declared-first D04", with `plan` optional. It reports that the ladder saves no pixel copy, only the `plan` call and
> one crossing. Checked on receipt: no private paths, line lengths, links. Written before the owner's 07:27 UTC
> direction on simplicity; task D38 tests removal against the same workflows. No reviewer is assigned yet.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D28 · pins: plugins-home `946c1c9` (D04 r2, D03-merge, D03-fable, D03-astra, D13a, D14, D15,
D17, LIMITS, `cases.tsv`, `sdk.md`), EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`,
all three clean; private drafts R03 (FR1), R10 (PQ1), D05a (CA2), D22 · independent architecture draft, not reviewed;
source reading and arithmetic only.

## 0. Inputs, one deviation, method

- **Deviation from the brief.** The frozen sample is at `docs/system/plan/design/cases.tsv` in `946c1c9`, not at
  `docs/system/plan/cases.tsv`. It is the only `cases.tsv` in that commit (301 lines, 100 ids per source app) and I
  used it unchanged. Every other checked input matched.
- Nothing ran. Labels: **(A)** arithmetic, **(C)** a count over `ladder.tsv` or the listings here, **(E)** an
  estimate. The listings compile nowhere. EC, FC, PC = EffectCraft, FilmCraft, PhotoCraft.
- A tier is credited only for what it can *say*. No row is delivery credit: every grade in `cases.tsv` stands,
  model packs are unqualified (L-018), and neither design has run.
- **Expressed at a tier** means within its default limits at the D14 reference sizes (UHD 32F video, 16K stills).
  A route that needs a declared whole-frame exception does not count; it is the L-014 route.

## 1. The tiers, defined to classify against

Order for "lowest tier": declared < recipe < node < reducer < program. Declared, recipe, node and `plan` are the
render axis; declared, reducer and pinned instances the session axis. A case is graded by its highest entry and the
note names the companions. "The ladder" is R03 section 4; E1 to E6 are defined in section 3.

- **Declared** (D15 tier T0, plus assets). *Writes:* the `Params` schema, handles (`Point`, `Radius`, `Rect`, `Quad`,
  `Mesh`, `Path`, `Points`), a canvas declaration (trigger, cursor, buttons, modes, sample policy), shortcuts,
  assets. *Guest runs:* never; the host evaluates it on the UI thread every frame. *Host knows first:* everything.
  *Saved:* parameter values. *Cannot say:* a pixel, an edit beyond a parameter or key, a custom hit test or hover.
- **Recipe.** *Writes:* a graph of host kernels (`sdk.md` section 6.2) over declared ports, with arguments that are
  expressions over parameters, clocks, the seed and an enum `switch`. My reading adds that a recipe may name the
  package's own Nodes and that lengths are unit-typed. *Guest runs:* never. *Host knows first:* graph, reads, reach,
  the layouts each kernel needs, cache key, admission. *Saved:* pin and parameters. *Cannot say:* repeat,
  pixel-derived scalars, a read set that depends on data or on a parameter, earlier outputs, state.
- **Node.** *Writes:* one WGSL function or one Wasm tile kernel; on the builder, each port's basis (`Local(k)`,
  `Source(k)`, `SourceAt(t)` with `t` a parameter expression or declared time map), constant range, stage, edge and
  reach (may be a parameter expression). *Guest runs:* the kernel, in Run, over lent tiles; a shader Node runs no
  guest code. *Host knows first:* every read, the dependency closure, taps per pixel, planes, cache key. *Cannot
  say:* a frame count or layer list set by a parameter, a read chosen from content, a content statistic, feedback,
  state, a pass count that depends on data.
- **Reducer.** *Writes:* `fn(event, snapshot, state) -> marks + next state or proposal`, and the set it edits. A
  tool, command, panel and job share the shape; a job returns `More(cursor, progress)` or `Done(proposal)`. *Guest
  runs:* per event or step; it reads the immutable snapshot in as many rounds as it likes and holds nothing between
  calls. *Host knows first:* event, snapshot identity, state bytes, edit set; not the reads. *Saved:* host-held
  state, proposals as undo steps, derived records. *Cannot say (as R03 wrote it):* an edit that depends on the
  committed result of its own earlier edit, output larger than one reply, per-block audio state, decoder state.
- **Program** (`plan`, and pinned instances). *Writes:* D04 r2 as it stands: `plan` builds the graph per request
  with a basis, stage and edge per read, may probe twice, may use `Feedback`, `Nest` and compute passes; pinned
  instances are `Audio::process` and the stream providers. *Guest runs:* in Declare for every changed request, then
  in Run. *Host knows first:* the ticket only. *Cannot say:* network, devices, native code.
- **Blocked.** No tier: the route is an owner decision on a refused permission family, or an outside supply.

## 2. All 300 cases

`ladder.tsv` in this folder has 301 lines and six columns; its ids equal the frozen sample's (checked by `diff`).
The forcing feature explains the hardest tier whenever that tier needs guest code.

| Tier (C) | AE basic | PR basic | PS basic | All basic | AE hardest | PR hardest | PS hardest | All hardest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| declared | 3 | 3 | 2 | 8 | 0 | 0 | 0 | 0 |
| recipe | 29 | 32 | 37 | 98 | 5 | 18 | 12 | 35 |
| node | 18 | 11 | 6 | 35 | 18 | 11 | 15 | 44 |
| reducer | 42 | 33 | 52 | 127 | 54 | 39 | 60 | 153 |
| program | 4 | 8 | 0 | 12 | 17 | 18 | 8 | 43 |
| blocked | 4 | 13 | 3 | 20 | 6 | 14 | 5 | 25 |

- 106 basic workflows need no guest code (declared or recipe); 141 are declared, recipe or node (C).
- 12 basic workflows need the program tier. Only 2 need `plan` (AE016, AE021: simulation state); the other 10 are
  live audio (5) and stream codecs (5) (C).
- 43 hardest workflows need the program tier: 27 on the render side (`plan`), 16 on the session side (C).
- 203 cases have one tier for both workflows; 18 rows carry their canvas interaction on a T0 handle (C).

**Forcing features, ranked (C).** document edits 66 · custom maths 44 · long job 36 · custom UI 27 · network policy
16 · file or clipboard io 15 · canvas gesture 9 · user-edited graph 8 · stream codec state 8 · state across frames
5 · parameter-dependent read set 5 · live audio 5 · content reduction 4 · device input policy 4 · read-after-write
edits 3 · data-dependent reads 3 · other policy 3 · feedback 2 · vendor SDK 2. Hardest tier needs no guest code: 35.

**Two-round analysis forces nothing.** No case's render needs a second probe that depends on the first. Where two
dependent questions occur (find the face, then measure inside it) they sit in a one-shot command, and a Reducer
reads the snapshot in as many rounds as it likes. This is the observation R03 verdict 1 asked for.

**Thirty samples (basic → hardest, forcing feature).**

- **AE001** recipe → program (user-edited graph). The key and transition are fixed kernel graphs; a builder of
  "reusable effects" walks a child graph the user saved (D129), which no static declaration can list.
- **AE004** reducer → program (data-dependent reads). The track is a job; removal reads clean frames the solve picks.
- **AE010** recipe → program (parameter-dependent read set). The "private stack" is a layer list of user-set length.
- **AE016** program → program (state across frames). Host `particles` is state → next state: it needs a stream.
- **AE029** recipe → recipe. Highlights, a fixed maximum of blur scales, `add_light` and a declared dirt layer.
- **AE036** node → program (parameter-dependent read set). The time radius sets how many frames the kernel reads.
- **AE038** recipe → node (custom maths). The bracket comes from a declared time map (`.time_map` exists today) and
  `flow` plus `frame_blend` are host kernels; occlusion handling is one kernel. Retime is not a program here.
- **AE049** node → program (feedback). Seeded block displacement is pure; the mosh smear reads the previous output.
- **AE072** node → node (custom maths). A pure motion modifier samples the value at `t − delay × index`.
- **AE083** reducer → program (read-after-write edits). Its branches test the document after its own edits.
- **PR012** recipe → reducer (canvas gesture). A T0 `Rect` handle on a transform recipe gives the punch-in with no
  guest code; keying native motion from the box is a tool proposal. FC draws no such handle today.
- **PR024** reducer → reducer (file io). Import parses cues into a hold-keyed text parameter; burn-in is a
  `text_mask` recipe. A `plan` would simply look the cue up in placement data, so the ladder is less direct here.
- **PR026** reducer → program (user-edited graph). One text object is a recipe; a variable set of objects is data.
- **PR027** recipe → program (feedback). The entrance is a keyed `text_mask`; trails accumulate from the output.
- **PR034** node → node (custom maths). Six point taps on a mip at a parameter frame offset are static reads.
- **PR041** reducer → reducer (document edits). A command profiles a T0 patch; the Node has a constant window.
- **PR061** reducer → program (content reduction). One-shot Analyse is a command; a live estimate needs a histogram.
- **PR063** recipe → recipe. `FromTo` plus a declared third track port; D17 FC6's partial grade is a host limit.
- **PR077** program → program (live audio). Model and envelope state cross 64-sample blocks (R03 4.4 concedes it).
- **PR084** program → program (stream codec state). A decoder keeps reference frames between calls.
- **PC003** recipe → reducer (canvas gesture). Control points are T0 `Points`; their on-canvas sliders are guest marks.
- **PC008** recipe → program (user-edited graph). One filter is a recipe; a user-ordered masked stack is a graph.
- **PC019** reducer → program (content reduction). One-shot auto is a command; a live smart filter needs a histogram.
- **PC035** node → node (custom maths). Selection is a coverage port, reach is wide; the native job (M5) earns nothing.
- **PC052** reducer → reducer (document edits). Masks are kernel pixels written by proposal; preview needs a modal page.
- **PC068** reducer → reducer (canvas gesture). `fn(sample, state) -> samples`; latency across a runner is unmeasured.
- **PC077** reducer → program (stream codec state). A small EXR fits one step; a large one needs staged output.
- **PC097** reducer → blocked (network policy). Local fill is a job with sealed choices (L-018); a service is refused.
- **PC101** reducer → program (read-after-write edits). One variant is one proposal; a batch must commit and go on.
- **PC113** recipe → program (content reduction). `tone_map` is a recipe; a custom operator needs log-average luma.

## 3. The 43 program cases, by forcing feature

| Group | Cases (C) | Extension | Moves | Host cost |
|---|---:|---|---|---|
| User-edited graph | 8 | E5 recipe as placement data | 8 to reducer | High |
| Stream codec state | 8 | E6 staged step output | 3 still formats to reducer | Low; 5 video codecs stay |
| State across frames | 5 | E3 declared state stream | 4; AE021 needs E5 as well | Low: already designed |
| Parameter-dependent read set | 5 | E1 keyed read set | 5 | Low |
| Live audio | 5 | none | 0 | Stays on pinned `Audio` |
| Content reduction | 4 | E2 declared reduction | 4 | Low to medium |
| Read-after-write edits | 3 | E6 step proposals | 3 to reducer | Low |
| Data-dependent reads | 3 | E4 reads keyed by a record | 3 to reducer | Medium; needs D22 |
| Feedback | 2 | E3 declared feedback port | 2 to node | Low |

- **E1 keyed read set.** A port's frame range, offsets or layer list is a host-evaluated parameter expression with
  a declared ceiling: `.frames("src", Basis::Source, radius.map(|r| -r..=r), max = 8)`. The host knows the
  parameters at capture, so it admits the actual set. Cost: one declared form, the evaluated set in the cache key.
- **E2 declared reduction.** `.reduce("src", Reduce::Histogram(256))` delivers a named value to the grammar or the
  kernel arguments. Cost: one host pass per reduction and picture, 1 of the 32.36 visits a pixel allowed at UHD
  (A), cacheable and host-recorded, which is what D20 needs. Loss: a second question that depends on the first,
  which no sampled case needs. It replaces D17 PC4's whole-frame route (1,392 to 1,519 MiB of planes, D04 section 3).
- **E3 declared feedback and state.** `.feedback("prev", depth = 1, Initial::Transparent)` and a named state array.
  `sdk.md` section 5.1.5 already declares the stream on the entry, so replay and checkpoints are the mechanism
  `plan` needs anyway. Cost: it ships with Node, not later; each depth adds a resident plane (126.56 MiB, A).
- **E4 reads keyed by a record.** A port's time list is a channel of a derived record with a host-readable schema
  (D22 section 4.6), within `temporal.anchors` (4). Without D22 these three cases stay on `plan`.
- **E5 recipe as placement data.** A designer panel edits a saved recipe that the host validates and evaluates.
  Cost: the grammar and kernel revisions become a document format, and D129's published parameters need dynamic
  native lanes, against R03 section 2.6. It moves the largest group; I would not take it before the first freeze.
- **E6 step proposals and staged output.** `More(cursor, progress)` may carry a proposal or an output chunk that
  commits inside the run's undo group, as `sdk.md` section 5.14 checkpoints do today. Cost: none new; a fill job
  must return sealed choices instead (M3).

After E1, E2, E3 and E6: 43 − 5 − 4 − 6 − 6 = 22 program cases remain (A on C). After all six, 10 remain and none
is `plan`: five live audio, five video codecs. By cases moved: E5 eight (nine with AE021), E3 six, E6 six, E1 five,
E2 four, E4 three.

## 4. Admission before guest code, three worked effects

Limits: `device.texels` 268,435,456 input texel visits per placement step, "fixed across tiles and submissions,
including repeated taps"; `device.step.alloc` 256 MiB of new device bytes per step (declared up to 2 GiB). UHD has
N = 8,294,400 pixels, so the cap is 268,435,456 ÷ 8,294,400 = 32.36 visits per output pixel (A; R03 rounds to
32.4). One plane is H = 63.28 MiB at 16F, F = 126.56 MiB at 32F (A).

**A declared Node's device admission is one multiplication: frames × footprint taps ≤ 32.** One frame allows 32
taps (5 × 5 fits at 25, 7 × 7 at 49 does not), three frames 10 each, five frames 6 each (A).

| Effect | Declaration | Visits (A) | Of cap | Device result |
|---|---|---:|---:|---|
| 3 × 3 spatial | `src`, `Local(0)`, reach 1 | 9N = 74,649,600 | 27.8% | admitted |
| Five-frame mean | `src`, `Source(-2..=2)`, reach 0 | 5N = 41,472,000 | 15.5% | admitted |
| Five-frame 3 × 3 | `src`, `Source(-2..=2)`, reach 1 | 45N = 373,248,000 | 139.1% | refused; 104,812,544 over |
| Two-input composite | `src` and `other`, reach 0 | 2N = 16,588,800 | 6.2% | admitted |

- **(a) 3 × 3.** With D14's conservative input copy and output stage the demand is 11N = 91,238,400, 34.0% of the
  cap (A). Device bytes at 16F: 2H = 126.56 MiB, or 4H = 253.13 MiB cold with staging, 2.88 MiB under the default;
  at 32F two textures alone are 253.13 MiB, so a cold run tiles its staging or uses resident inputs (A). Kernel
  route: (258² + 256²) × 16 = 2,113,600 bytes a worker; at most 137.1 MiB staged in over 135 tiles, 126.56 out (A).
- **(b) Five frames.** The mean is admitted. The 3 × 3 version is refused at 45 visits, and a declared Node hears it
  at placement, with the number, before any decode; a five-tap cross fits at 25. D14's "fits as a revisioned host
  kernel" (144,428,400) rests on a reading of `device.texels` that R10 says limits.md does not give, and author
  WGSL cannot use that lowering anyway (no shared variables). Six cold 16F planes are 379.69 MiB, over the default
  (D04 section 3): known at placement. Kernel route: 6F = 759.38 MiB of host planes plus 6.00 MiB a worker at reach
  0 (6.64 with an 8-pixel halo, D04); copies 632.81 MiB in and 126.56 out per frame (A). On export a constant
  window lets the host fetch t+3 and retire t−2 without asking the guest.
- **(c) Two inputs.** Device bytes 3H = 189.84 MiB at 16F (66.16 under the default when cold), 3F = 379.69 MiB at
  32F (over it when cold); kernel route 3.00 MiB a worker (A). Known before guest code: the peer dependency and its
  cycle check; that `media.read` is needed, so consent is asked at enable; and that a two-port result cannot be
  delivered as separate layers, so the A1-O1 refusal is a preflight fact.
- **No longer expressible.** A window the user sets, or "every layer below me" (both E1); skipping a neighbour
  across a detected cut (the kernel reads it and weights it zero); a read at a time computed from pixels.

**What the host gains, and what it does not.**
- Earlier: read set, dependency closure, taps per pixel, planes and permission needs at placement, and a static
  bound `craft-ext offers` can print. Under D04 r2 these exist only after Declare, and a budget refusal comes
  after Resolve has bound (and possibly decoded) the inputs.
- Saved per changed frame: one guest `plan` call with its marshalling and, under runner option (b), one process
  crossing; with E2, the second `plan` call a probe round costs today. A shader Node runs no guest code at all.
  **No pixel copy is saved**: tile and plane copies are identical in both designs, as R03 section 4.3 says.
- Unknown: every time. Call, crossing and copy costs are unmeasured (R10: 149 of 383 hot-path cells absent).

## 5. First-plugin test: glow with one radius

| Step | D04 r2 | Ladder (Recipe) |
|---|---|---|
| Write | 24 lines of Rust, a Wasm toolchain, a first build | 3 lines of data and `Craft.toml`; no build |
| Preview | Dev channel, loader and the runner decision per editor | Slot binding and a developer switch only |
| Animate | Nothing to write; FC keys limited, PC static | The same |
| Save | Stops in EC: the placement record is not frozen (M1) | **The same stop** |
| Reopen | Guest instantiated, plan run; absent package shows missing | No guest; absent package still missing |
| Export | Driver path, four rechecks | Driver path; no guest work to revoke |
| Disable | Switch; export stops and names the placement | The same |
| Upgrade | New digest, one `[[migration]]` row per prior digest | The same pin rule |

First concept the author has not been taught, per editor:

- **EC.** Both designs: at save (development digest, freeze gate; R03 section 5). The record is tier-independent.
- **FC.** D04 r2: at preview, because no guest runtime is linked and the developer switch is unwired. Ladder: still
  at preview, but only host binding is missing. A recipe or shader Node needs no guest runtime, so the owner's
  runner decision (D04 section 4) leaves the first plugin's path.
- **PC.** D04 r2: at write, because a colour effect must state its meaning on a CMYK or Lab document and F1-O1 has
  no syntax. Ladder: the host derives layouts from the kernels the recipe names (`highlights` needs a luminance,
  `blur` does not) and converts or refuses with the reason. The first stop moves to preview: which of three slots.
- **Newly asked of the author:** the expression grammar, and at the second plugin the choice between a recipe line
  and a kernel. **No longer asked:** `Entry` and its three types, `PlanCx`, per-read arguments, the kind name.
- **Upgrade.** The host could compare two recipes' parameter schemas and offer the upgrade when they are equal.
  That is a proposal, proves schema compatibility only, and gives a kernel Node nothing.

## 6. Three effects, written twice

Listings follow `sdk.md` sections 1.3, 5.1.4, 5.1.5 and 5.14, D13a, D22 section 6.5 and R03 section 4. The recipe
notation is mine; R03 gives only the expression.

### 6.1 Glow with one animated radius

D04 r2 (`sdk.md` section 1.3 with the per-read arguments D04 section 1 requires):

```rust
use craft_plugin::prelude::*;
#[derive(Params)]
struct GlowParams {
    #[param(range = 0.0..=200.0, default = 24.0, unit = Unit::Px)]
    radius: f32,
}
struct Glow;
impl Entry for Glow {
    type Params = GlowParams;
    type Access = ();
    type Ext = ();
}
impl Raster for Glow {
    type Inputs = Source;
    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source, Sample::Current, Stage::BeforePlacement, Edge::Require)?;
        let soft = g.blur(g.highlights(src, 0.8), cx.px(cx.params().radius));
        g.output(g.add_light(src, soft, 1.0))
    }
}
fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow)
}
craft_plugin::export!(plugin);
```

Ladder, `glow.recipe`. Animation costs nothing in either design: parameters animate by default.

```text
effect "glow"
param radius: Px = 24 in 0..=200
out = add_light(src, blur(highlights(src, 0.8), radius), 1.0)
```

### 6.2 Five-frame temporal denoise

Parameters and kernel body are shared. In the ladder the signature is `(cx: &Cx<'_, DenoiseParams>, src:
&Frames<'_>, out: &mut TileMut<'_>)` and the centre frame is `src.at(0)` instead of `src[2]`.

```rust
#[derive(Params)]
struct DenoiseParams {
    #[param(range = 0.0..=1.0, default = 0.5)]
    amount: f32,
    #[param(range = 0.0..=0.5, default = 0.05)]
    gate: f32,
}
fn denoise_tile(cx: &RunCx<'_, Denoise>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()> {
    let (amount, gate) = (cx.params().amount, cx.params().gate);
    let r = out.rect();
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let c = src[2].get(x, y);
            let near = src.iter().map(|f| f.get(x, y)).filter(|p| dist(*p, c) <= gate);
            let (sum, n) = near.fold(([0.0; 4], 0.0), |(s, n), p| (add(s, p), n + 1.0));
            out.row_mut(y)[(x - r.x0) as usize] = lerp(c, scale(sum, 1.0 / n), amount);
        }
    }
    Ok(())
}
```

D04 r2, the rest (composed; R03 notes that no chapter shows it end to end):

```rust
use craft_plugin::prelude::*;
struct Denoise;
impl Entry for Denoise {
    type Params = DenoiseParams;
    type Access = ();
    type Ext = Req<Temporal>;
}
impl Raster for Denoise {
    type Inputs = Source;
    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let _temporal = cx.require::<Temporal>();
        let mut node = g.kernel("denoise");
        for k in -2..=2 {
            let f = g.read(inputs.source, Sample::SourceOrdinal(k), Stage::Source, Edge::RepeatBoundary)?;
            node = node.input(f, Reach::None);
        }
        g.output(node.run())
    }
    fn kernels(k: &mut Kernels<Self>) {
        k.tile("denoise", denoise_tile);
    }
}
fn plugin() -> Plugin {
    Plugin::new().effect("denoise", Denoise)
}
craft_plugin::export!(plugin);
```

Ladder, the rest:

```rust
use craft_plugin::prelude::*;
fn plugin() -> Plugin {
    Plugin::new()
        .node("denoise", denoise_tile)
        .params::<DenoiseParams>()
        .frames("src", Basis::Source, -2..=2, Edge::Repeat)
}
craft_plugin::export!(plugin);
```

### 6.3 A tracker that analyses a clip and drives a second effect

D04 r2 as in force has no foreign reader for placement data (D22 finding F1); its only route is to write keys onto
the second effect. This listing therefore uses D22's proposed record, a private draft: D22 section 6.5 in the
`sdk.md` trait forms.

```rust
use craft_plugin::prelude::*;
use craft_plugin::records::{Track2d, TrackSample};
#[derive(Params)]
struct TrackParams {
    #[param(point)]
    start: Point2,
    #[param(range = 8.0..=256.0, default = 64.0, unit = Unit::Px)]
    search: f32,
}
struct Tracker;
impl Entry for Tracker {
    type Params = TrackParams;
    type Access = (common::OwnFrames, common::OwnData);
    type Ext = ();
}
impl Job for Tracker {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, p: &TrackParams) -> Result<JobEnd> {
        let me = cx.target().ok_or_else(|| Error::user(t!("track.no-target")))?;
        let rec = me.record::<Track2d>("track")?;
        for range in cx.record_plan(&rec)?.invalid() {
            let mut at = p.start;
            let mut draft = cx.records().draft(&rec, range)?;
            let page = match cx.media().frames(&me.input(), range.frames())? {
                ReadState::Ready(page) => page,
                ReadState::Pending => return Err(Error::new(ErrorCode::NotReady, t!("track.retry"))),
                _ => return Err(Error::user(t!("track.missing"))),
            };
            for frame in page.iter() {
                let (next, confidence) = match_patch(frame, at, p.search)?;
                draft.push(TrackSample { key: frame.source_time(), at: next, confidence })?;
                at = next;
            }
            draft.finish()?;
            cx.progress(range.end_fraction(), t!("track.progress"));
            cx.checkpoint(&range.end)?;
        }
        Ok(JobEnd::Done)
    }
}
#[derive(Params)]
struct FollowParams {
    #[param(record = "craft.track2d@1")]
    track: RecordRef<Track2d>,
    #[param(range = 1.0..=512.0, default = 64.0, unit = Unit::Px)]
    radius: f32,
}
struct Follow;
impl Entry for Follow {
    type Params = FollowParams;
    type Access = ();
    type Ext = ();
}
impl Raster for Follow {
    type Inputs = Source;
    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source, Sample::Current, Stage::BeforePlacement, Edge::Require)?;
        match cx.record(&cx.params().track, Sample::Current)? {
            RecordRead::Valid(s) => {
                let spot = g.ramp(Ramp::radial(cx.to_pixels(s.at), cx.px(cx.params().radius)));
                g.output(g.multiply(src, spot))
            }
            RecordRead::Stale(_) | RecordRead::Missing => g.output(src),
        }
    }
}
fn plugin() -> Plugin {
    Plugin::new()
        .job("track", Tracker)
        .record::<Track2d>("track", Dependence::Pointwise { reach: 1 })
        .effect("follow", Follow)
}
craft_plugin::export!(plugin);
```

Ladder: a stepped Reducer, then `follow.recipe`, a consumer with no guest code.

```rust
use craft_plugin::prelude::*;
use craft_plugin::records::Track2d;
#[derive(Params)]
struct TrackParams {
    #[param(handle = Handle::Point(Space::Layer))]
    start: Point2,
    #[param(range = 8.0..=256.0, default = 64.0, unit = Unit::Px)]
    search: f32,
}
#[derive(Data, Clone, Default)]
struct Cursor {
    at: Option<Point2>,
}
fn track(cx: &Cx<'_, TrackParams>, page: &Frames<'_>, cur: &Cursor) -> Result<Step<Cursor, Track2d>> {
    let mut at = cur.at.unwrap_or(cx.params().start);
    let mut out = Track2d::chunk();
    for frame in page.iter() {
        let (next, confidence) = match_patch(&frame, at, cx.params().search)?;
        out.push(&frame, next, confidence);
        at = next;
    }
    Ok(Step::more(Cursor { at: Some(at) }, out))
}
fn plugin() -> Plugin {
    Plugin::new()
        .job("track", track)
        .pages("clip", Basis::Source, 16)
        .writes::<Track2d>("track", Dependence::Chain)
        .recipe("follow", recipe!("follow.recipe"))
}
craft_plugin::export!(plugin);
```
```text
effect "follow"
param radius: Px = 64 in 1..=512
record track: craft.track2d@1
out = multiply(src, ramp(radial(track.at, radius)))
```

The host pages the clip, calls `track` only for invalid ranges with the cursor stored at the preceding chunk
boundary, stamps each sample's key from the frame it lent, installs chunks and ends the job when pages run out. A
stale or missing record is host state on the consumer: badge, blocked export, no author branch.

### 6.4 Counts

| Effect | Design | Lines (C) | Type names (C) | Concepts | Mistakes that compile and misbehave |
|---|---|---:|---:|---:|---:|
| Glow | D04 r2 | 24 | 12 | 14 (R03) | 3 |
| Glow | Ladder | 3 | 1 | 7 (R03) | 0 |
| Denoise | D04 r2 | 46 | 18 | 27 (R03) | 6 |
| Denoise | Ladder | 28 | 8 | 11 (R03) | 3 |
| Tracker | D04 r2 + D22 | 72 | 27 | about 24 (E) | 6 |
| Tracker | Ladder | 35 | 15 | about 12 (E) | 2 |

Lines are non-blank listing lines; both denoise rows include the 20 shared lines. Type names are SDK names in the
source, counted by hand. Glow and denoise concepts are R03's; the tracker's are mine on R03's basis.

- **Glow, D04 r2 (3).** `radius` passed without `cx.px` (the look changes at half resolution and on a proxy);
  `Stage::Source` for `BeforePlacement` (masks and earlier effects vanish); `SourceOrdinal(0)` for `Current`
  (differs under frame blending, per the M2 vote). **Ladder (0):** the unit is typed; the port has one default.
- **Denoise, D04 r2 (6).** `LocalFrame(k)` where `SourceOrdinal(k)` was meant (an echo under reverse, speed and
  hold); stages that differ among the five reads; `Edge::Transparent` (the end frames darken); inputs bound so that
  `src[2]` is not the centre; `Reach::None` on a kernel that reads neighbours (seams); a kernel that is not
  tiling-invariant. A seventh, the name string that must match in `k.tile` and `g.kernel`, fails loudly at the
  first plan. **Ladder (3):** the wrong basis and the wrong edge, each written once, not five times; tiling variance.
- **Tracker, D04 r2 + D22 (6).** `at = p.start` inside the range loop, so a mid-clip invalid range restarts at the
  first point (**present in D22's own sample**); the target acquired once before the loop, against "acquire the
  target again after every checkpoint" (`sdk.md` section 5.14; **also in D22's sample**); a key taken on the wrong
  clock (D22 NF-1); a forgotten `checkpoint`; `g.output(src)` on `Stale`, a clean-looking frame wherever the host
  badge is missing (the F1-O3 class); hidden state outside the cursor. **Ladder (2):** `Dependence::Pointwise`
  declared for a chain, and hidden state outside the cursor.

Two of those six mistakes sit in an unreviewed design sample. That is this report's strongest evidence that the
hand-written loop is the wrong place for range, cursor and target handling.

## 7. Verdict

**Adopt a named hybrid, "declared-first D04" (D04 r3-DF).** The ladder becomes the default authoring surface and
lives *inside* D04's seven-state ticket, not beside it. Declare is satisfied by a static declaration for Declared,
Recipe, Node and Reducer entries. `plan` stays as the optional program tier on the render side; pinned instances
stay for live audio and stream codecs. E1, E2, E3 and E6 join the default tiers now; E4 follows D22; E5 waits until
after the first freeze.

- **Not the plain ladder.** As R03 wrote it, 43 hardest and 12 basic workflows fall out, and 16 of the 43 are
  session cases that `plan` never served.
- **Not D04 r2 as is.** Of 143 basic workflows on the render axis, 141 need no guest call in Declare and 106 need
  no guest code at all (C). Its per-read vocabulary costs 15 decisions in one plan (R03) for one builder line.
- **Unchanged.** The ticket from Resolve to Publish, the consumer table, the memory figures, the runtime options,
  and D13a's wire `Need`: a port compiles to the same needs (`Local(k)` → `LocalFrame(k)`, `Current` at zero;
  `Source(k)` → `SourceOrdinal(k)`; `SourceAt(t)` → `SourceTime(t)`, or `Anchor(t)` on a port marked exact).

**Amendments to D04, replace-this-with-that.**

1. Section 1, first paragraph. Replace "Both pass through the same states and the same final recheck." with "Both
   pass through the same states and the same final recheck. Declare runs guest code only for an entry that exports
   `plan`. A change request from a Reducer is snapshot, proposal, commit: the host owns the state, the
   compare-and-swap and the re-run on conflict. A Job step may return a proposal that commits inside the run's undo
   group, an output chunk, or sealed choices."
2. Declare row, "Who acts". Replace "Kit runs guest `plan`, or reads a cached plan" with "Kit reads the entry's
   static declaration and evaluates its parameter expressions against the ticket's snapshot. Only an entry that
   exports `plan` runs guest code here, or reuses a cached plan".
3. Declare row, "What is fixed there". Replace "The graph and every read the guest asks for, each with a temporal
   basis, stage and edge rule" with "The graph and every read, each bound to a declared port with basis, range,
   stage, edge and reach. For a declared entry the read set, the reductions and the state streams are known before
   any guest code runs". Keep "**No input is resolved before this**".
4. Declare row, "Can fail with". Replace "Undeclared read, bad plan" with "Undeclared read, bad plan, an evaluated
   range above its declared ceiling".
5. Resolve row. Replace "A plan that needs to see data before it can declare more gets **bounded probe rounds**,
   each with its own admission and checked leases" with "A declared reduction (bounds, statistics or histogram of a
   declared port) is resolved here with its input and delivered as a named value. Only an entry that exports `plan`
   may ask for **bounded probe rounds**, each with its own admission and checked leases".
6. Admit row, append to "What is fixed there": "For a declared entry the kit also computes a static bound at
   placement and in `craft-ext offers`: device visits per output pixel, resident planes and new device bytes at the
   editor's reference sizes. A declaration that can never fit is refused there, with the number."
7. Section 3, after "smaller tiles do not reset that cap." insert: "The cap is 32.36 input visits per output pixel
   at UHD. A declared Node's demand is frames × footprint taps: 9 for a 3 × 3 filter, 5 for a five-frame mean, 45
   for five-frame 3 × 3, which is refused; five frames allow at most 6 taps each."
8. Section 5, first bullet. Replace from "a pure node with named inputs" to "adds author-facing surface." with "a
   Recipe (host kernels and parameter expressions, no guest code); a Node (one shader or kernel whose ports declare
   basis, range, stage, edge and reach, with optional keyed ranges, declared reductions and state streams); a
   Reducer (event, snapshot and state in, marks and state or a proposal out; a Job is the same function in steps);
   and, as the program tier, `plan` with a basis, stage and edge per read, and pinned instances for live audio and
   stream codecs. The declared tiers are the default. r3 removes per-read arguments from them and adds one surface:
   the expression grammar."
9. Section 5, second bullet. Replace "resolve inputs after the guest declares them" with "resolve inputs after the
   declaration is evaluated, or for `plan` after the guest declares them".
10. Section 6, add a row: "D28-O1 · D28 · The declared tiers need an expression grammar and a recipe evaluator in
    the kit. If the grammar gains loops or pixel-derived scalars beyond declared reductions it becomes a second
    `plan`. · Withdrawn when the grammar is frozen as arithmetic, clocks, parameters, seeded noise, enum switch,
    declared reductions and record channels, and the twelve SDK examples are rewritten against it with a tier
    recorded for each."

**What stays irreversible.** The placement record (M1), unchanged here; the tier must not be saved in it, because
an entry may move between Recipe and `plan` across digests. Declared port ids, since D19's binding map keys on
`PortId`. The derived record's saved shape (D22), which E4 and section 6.3 depend on. With E5 only, the recipe
grammar would enter documents, which is why it waits. The builder vocabulary (three bases, the E1 to E3 forms) lives
in the manifest and is reversible per package digest.

**Objections in the merge record.**

- **Narrowed, not withdrawn.** A3-O1: for declared entries the needs exist before capture; the stale-result
  fixtures are still owed. A3-O2: a static declaration is the literal schedule input; the checked peak is still
  owed. A3-O3 and F1-O2: recipes and shader Nodes run no guest code, so the runner measurement gates kernels,
  reducers and `plan` only. F1-O1: layouts are derived for recipes; Nodes still declare them. A1-O1: the refusal
  becomes a preflight fact for two-port entries.
- **Untouched.** A1-O3, A2-O1 (one port at two stages becomes two ports), A2-O2, F1-O3, X1, X3, M1, M3, M4, M5.
- **Reopened.** M2's author spelling: the vote agreed five bases with a required stage and edge on every read. The
  wire keeps all five; the author sees three on a port, and Astra's point that `SourceOrdinal(0)` can differ from
  `Current` survives as `Source(0)` against `Local(0)`. The probe decision (D8): probes become program-tier only,
  which F1 proposed and no vote recorded. D04 section 5's "nothing in r2 adds author-facing surface", which the
  per-read arguments already contradicted. X2 only in that port ids become saved identity.
- **New.** D28-O1, and the cost of two declaration vocabularies in the author guide.

**Smallest experiment that would overturn this.** On paper, one worker, one day: a second classifier grades a
random 60 of the 300 (20 an app) from section 1 without seeing `ladder.tsv`, and writes the port lines for the 30
samples of section 2 in the frozen grammar. The verdict falls if more than 9 of the 60 basic workflows need `plan`
on the render side (I count 2 of 300), or more than 3 of the 30 need a construct outside the grammar, or agreement
with my basic tier is under 80%. When something may run, the deciding measurement is R03's: a `plan` call for glow
under 1% of a 41.67 ms frame, crossing included, removes the performance half of this verdict.

## 8. What this draft could not judge

- Each case was graded from its one-line task and public product knowledge, not the per-case joins. The recipe and
  node split rests on the kernel names in `sdk.md` section 6.2; I checked only `particles` further.
- Whether the grammar stays closed; whether 64 KiB of state and a per-sample call serve PC068 and PC074; any time,
  copy cost or runner figure; whether `device.texels` charges host kernels as author shaders (R10 and D14 differ).
