# D04 · Shared contract (revision 3 candidate)

> **Integrator note (Fable, 15 December 2026).** Task D04r3, file written 08:28 UTC. **A candidate, not in force.**
> Revision 3 of the contract: a base in seven lines, four steps (Freeze, Bound, Run, Hand off) with end-once, twelve
> removals, twelve fixtures, nine reversal conditions and six stated differences from Astra. Reviewed in
> [R04c](R04c-contract-r3-review.md): not ready for a vote, five required changes. Astra's votes are in
> [A10](A10-astra-votes-r3.md). Its estimate that 60 to 94 of 406 gap rows gain a named interface is disputed by the
> review (13 to 47). [Revision 2](D04-contract.md) stays the contract. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D04-r3 · pins: plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f,
plugins-photocraft f488dbacd4bb, plugins-soundcraft 5497ed5a0b3b, wordcraft 26fd9123a6e3, plugins-craft-extensions
7c9c70be34e1, design baseline plugins-home ed2af48. Fable lead candidate, to be checked by the coordinator and voted
by Astra; not reviewed; source reading and arithmetic only; nothing built or run.

Labels: **(count)** counted in the cited text or source, **(arith)** arithmetic on printed inputs, **(est)** my
estimate. EC, FC, PC are EffectCraft, FilmCraft, PhotoCraft. Code blocks are proposed syntax and compile nowhere.
No design on this page is working. D04 revision 2 stays the baseline until both leads vote (QUALITY, "When a shared
decision changes"). **SOCKET** marks a place a running task fills: HOPS1 (host operations), D42 (signal identity),
R40 (review of the validity rule), SINK1 (output routes), placement revision 3, permissions revision 2.

Read whole: REC1, D38, D39, R38, AU1, GAP1, D40, A9-1, D04 r2, QUALITY, FOUNDATIONS. Read by section: D37 §5–8,
D13a r2, R13d, D15 r2, A8-3, D19 r2, R19c, D25 §3, D33 §4, R36 §3 and §8, D35 §1, R35, D28 §1 and §7, R28, PORT1,
R09a, D36a §9, D36b §3 and §9, R20 §7, R08b §0. Not read: QUEUE, LIMITS, D06 to D08, D20 to D23 in full. The kit at
its pin holds two crates (count, by listing) and no plugin runtime, so "the kit" below means the design chapters.
Numbers of ideas, steps, rungs, rows and fixtures in this page's own lists are counts of those lists. Limits
quoted from chapters (128 MiB, 256 px tiles, depth 3 or 8) are proposed settings, cited as counts.

## 0. One page

**The base in seven ideas.**
1. **Entry.** A package holds entries. An entry is a function of declared inputs. It has no ambient access.
2. **Port.** Every input and output is a port. A port says what flows through it and what it means: signal, time,
   stage, edge, reach. It says so once, in a named preset. Nothing is implied by leaving a word out.
3. **Request.** The host asks an entry for one of two results. An *evaluation* is a result for one consumer and
   never enters undo. A *change* is a proposed edit, applied as one transaction. A request runs on one of two
   schedules: *once*, or *armed* (prepared once, then run per unit).
4. **Family.** A family gives the common guarantee its units for one medium: raster tiles, structured edits,
   audio blocks. It says what a demand is, what complete means, whether work may wait, and who hands off.
5. **Grant.** A capability parameter in a signature is the request for access. The user approves it when turning
   the package on. One gate checks it at every use and again at hand-off.
6. **Hand-off.** A result stays private until it is checked and still wanted. One consumer gets one outcome.
7. **Pin and data.** A placement names the exact package bytes. Authored state lives on the editor's own object
   and undoes with it. Results are derived, stamped and never undone. Caches can always be rebuilt.

Not base ideas: a Job and a tool gesture (both are compositions of requests, section 6), `plan` (optional),
rounds (opt-in), profiles (a profile is the name of a port preset).

**What an author writes for a first effect.** One file. The lines marked `+` are typed; the template wrote the rest.

```rust
  use craft_plugin::prelude::*;

  #[derive(Params)]
  struct Glow {
+     #[param(default = 24.0, range = 0.0..=200.0)]
+     radius: Px,
  }

  #[effect(input = upstream.transparent)]
  fn glow(source: Image<SceneLinear>, p: &Glow) -> Result<Image<SceneLinear>> {
+     let bright = source.highlights(Luma709(0.8));
+     Ok(source.add_light(bright.blur(Gaussian::sigma(p.radius / 3.0)), 1.0))
  }

  craft_plugin::plugin! { effect "glow" => glow; }
```

Twelve non-blank lines, four typed (count). Two preset names carry every fact that can change the picture:
`SceneLinear` (colour, alpha, number format) and `upstream.transparent` (which stage, which time, what lies
outside). `craft-ext inspect` expands both and prints every conversion per editor (section 8).

**What the system promises the artist.**
- A qualified result or a refusal. An error is never delivered as a picture, a sound or an edit.
- A refusal names the placement and the reason, and leaves the document as it was. Affected exports stop.
- One change is one undo step, all or nothing. A refused change leaves no history entry.
- The same plugin bytes that made a result are the ones named in the document. Nothing upgrades by itself.
- A plugin can do only what was approved when it was turned on. No network. Removing access takes effect at once.
- Playback never waits for a plugin. A late sound block is replaced by the declared dry signal or silence.

## 1. The common guarantee, and the families that fill it in

### 1.1 Five clauses, no medium word

- **G1 Freeze.** Before any guest input exists, the host issues one **ticket** for one consumer. The ticket fixes
  the entry and its exact package digest, the principal and authority generation, the revision that consumer will
  accept, the target identity, the demand in the family's units, and a request or arming generation.
- **G2 Bound.** Declare before bind, bind before admit, admit before use. Every read and every write scope is
  declared before any input is bound. The host binds only immutable inputs inside that scope. Every input and all
  work are bounded and charged in the family's units before use. Where the family forbids waiting, a request that
  does not fit is refused or takes its declared fallback. Quality and scope are never reduced silently.
- **G3 Run and validate.** Work runs privately on a thread the family permits and changes no host state. A trap,
  timeout, lost resource or cancellation bars success. The result is checked against its family type and must be
  complete for an explicit demand. A check over an empty demand fails.
- **G4 Hand off.** On the consumer's own path the host rechecks authority, pin, revision, demand, open consumer,
  cancellation and validity (section 4) in one atomic step, then applies the whole result once or nothing. A
  refusal by the host inside the hand-off is a terminal outcome, not an error after success.
- **G5 End once.** Every ticket and every arming ends exactly once with one named reason. Shared work settles
  each waiter separately. Cancellation closes the hand-off at once; charges retire when the work retires. A failure
  never yields anything that looks fresh. A fallback is marked and never counts as evidence.

### 1.2 Two core axes

The core owns two small rule sets. A family does not redefine them; it names the pairs it offers.

| Axis | Value | Rule the core enforces |
|---|---|---|
| Result | Evaluation | Delivered to the one consumer on the ticket, or to one linked group all or nothing. Never touches history |
| Result | Change | A whole typed diff inside one native transaction. One undo step for its authored part, none on refusal. The principal is recorded |
| Schedule | Once | G1 to G5 per request |
| Schedule | Armed | G1 and G2 once per arming, off any live path. G3 and G4 per unit. Each unit carries the arming and continuity generations, its position and a sequence number. Carried state advances only on an accepted unit. The arming ends once; each unit ends once |

Legal forms: (Once, Evaluation), (Armed, Evaluation), (Once, Change). There is no armed change: nothing mutates a
document in a stream. A tool gesture is an armed evaluation into a host-held private draft, settled by one change.

### 1.3 What a family must define

Fourteen duties (count): demand; revision; what a read means (the port fields of section 3); cost units and
admission classes; whether work may wait; whether scope may shrink; run thread; completeness; hand-off path and
its atomic unit; deadline; fallback on failure and how it is marked; undo; which validity fields it fills
(section 4); the result and schedule pairs it offers. A family ships a conformance suite in which every test names
the cheapest wrong adapter it rejects. A family is added with zero core edits or it is a core major. A host may
omit a family and then carries none of its types or workers (FOUNDATIONS, "Start with an artist outcome").

### 1.4 The set at first release

| Family | Pairs | Status in revision 3 |
|---|---|---|
| Raster tiles | Once × Evaluation | Defined in full below. Offered in EC, FC, PC |
| Structured edits | Once × Change | Defined in section 5. Offered where the editor has stable anchors and one atomic apply |
| Audio blocks | Armed × Evaluation (live), Once × Evaluation (bounce) | Defined at proof level (section 6). The live offer is withheld per route until qualified |

Named, not defined here, each owed to a chapter: geometry (D36d), timed text and cues (D31, D32), scene snapshot
(D36e §4), graph node (D36e §8), stream provider (D18 §2). A reserved name carries no promise.

### 1.5 The three families side by side

| Duty | Raster tiles | Audio blocks | Structured edits |
|---|---|---|---|
| Demand | Region, scale, quality, planes, signal | Frames, channels, rate, grid | Target anchors, write scope; an insertion has a point demand |
| Revision | Immutable snapshot, placement occurrence, exact pin, actual sample identities | Arming and continuity generation, content position, loop round, sequence | Document, base revision, anchors with expected values, policy generation |
| Reads | Ports: signal, time base, stage, edge, reach (section 3) | Strip channels; latency, tail, pre-roll fixed at arming | Authorized projection of the frozen snapshot |
| Cost units | Peak live CPU and device bytes, new bytes, cumulative device visits, workers | Memory at arming; bounded work per block; share of the deadline | Input bytes, proposal expansion, time, history cost |
| May wait | Yes, for a release | Never live. A bounce may | Yes, in the turn queue, off live paths |
| Shrink scope | Retile without losing coverage or resetting cumulative charges | Host-sized blocks only | Never |
| Run thread | Kit workers. Host kernels and shaders run host code. Guest kernels see lent tiles | Not prescribed: a qualified bounded host path, or already-ready admitted output (D39) | Kit actor, one bounded turn |
| Complete | Valid layout and extent, finite values, every requested tile and plane | Exactly the requested finite frames per channel; equal output across legal block cuts | Whole typed diff valid: ranges, references, lengths, actual effects inside scope |
| Hand-off | Editor commit path, to the named consumer | Mix hand-off under a bounded lock-free claim | Inside the editor's native apply |
| Deadline | The consumer's. Export: none | Buffer frames ÷ device rate | Turn limit |
| On failure | Marked stale preview where the consumer allows marks. Exports stop | Latency-aligned dry signal or silence, counted, reported off-thread, never certified for bounce | Unchanged document and a notice |
| Undo | Never | Never | One step; none on refusal, conflict or empty diff |

**Raster rules kept from revision 2.** A changed decode invalidates every dependent result, even at the same
timestamp. A live edit does not cancel a queued export, which revalidates its own closure and current authority
when it runs. A writer's final commit is the guarded hand-over of the whole durable set, sidecars included.
Parameter values are read from the snapshot at effect time. D04 r2 §3's memory arithmetic and admission stand.

**Host duties in every family.** Own the source truth and its revision counter. Route every consumer (D04 r2 §2
stays a positive list, extended by SINK1). Own the final apply, undo and protection. Keep waits, allocation and
guest calls off real-time threads. Hold a state per occurrence × evaluation generation × route, live only:
ready, pending, failed with reason, missing, off, denied, stale. Never retarget silently.

## 2. Requests

### 2.1 Decisions on REC1 conflicts 1 and 3

**Conflict 1, life-cycle shape.** The life cycle is **four steps and one invariant**, the same five things as
G1 to G5. The seven revision-2 state names survive as ordered **gates** inside the steps and as the prefix of every
discard reason. A chapter keyed to a state name keeps resolving.

| Step | r2 gates inside it, in order | Who acts | Armed schedule | Ends with |
|---|---|---|---|---|
| Freeze | capture | Host, on its owning thread | Once per arming | not hosted, off, denied, missing |
| Bound | declare → bind (r2 "resolve") → admit; repeated per round | Kit declares and admits; host binds | Once per arming; a unit binds only preallocated views | undeclared access, bad plan, range above ceiling, unsupported, missing input, cycle, round limit, over budget with the number needed |
| Run | run → check | Kit, family thread | Per unit | trap, timeout, cancel, lost resource, invalid result, empty demand |
| Hand off | publish | Host, consumer path | Per unit | stale, revoked, cancelled, refused by host, ineligible |
| (invariant) End once | discard or settle | Both | Per unit and per arming | exactly one reason |

Not D38's three: Freeze is the one step the host runs alone before any guest input exists, and it fixes
authority. Not seven: the armed split falls on a step boundary (Freeze and Bound per arming, Run and Hand off per
unit), and no revision-2 obligation needs declare, bind and admit as separate *states*, only as ordered gates.

**Astra's position (D39 §1).** Seven states kept, in five clauses: Capture; Declare and resolve; Admit and run;
Check and publish; Settle. "A spelling change is no proof of equivalence." The obligations are the same on both
pages; we differ on grouping and on whether seven states stay normative. **Settling test:** map table 2.2 and D37
walks A and B onto both. If an obligation has two homes or none under four steps, or a fixture must branch on a
state that a step merges, seven states stay.

**Conflict 3, what a family is.** A family is a **medium**; schedule and result are core axes (1.2). D37 puts
all duties in the medium and R36 puts them on the schedule-and-result pair. Each is half right: "never wait on a
live path" is a schedule rule, the same for any armed medium; "every tile covered" is a medium rule. Split this
way, a new medium on an existing pair costs zero core edits, and a new schedule or result is a core major.

**Astra's position.** A family names medium and schedule together ("Raster tiles, pull evaluation"), and "a
schedule answers when". **Settling test (REC1 row 3):** classify D36c's gesture and D36e's progressive render
under each axis and count the core edits. My prediction, not a result: both are armed evaluations and need zero.

### 2.2 Conservation table

Old obligations are D39's twenty rows (count), which restate D04 r2 §1. "Proof" is the workflow or fixture
(section 12) that shows the disposition is safe. A Job, a tool gesture and a Result publication are built from
the three legal forms; none has its own life cycle or permission path.

| # | r2 obligation | Disposition | Proof |
|---|---|---|---|
| 1 | Pure render, no undo; change through a session entry | Kept: result rules (1.2) | F3 valid twin undoes once |
| 2 | Capture thread, authority, generation, one consumer | Kept: Freeze | F7 |
| 3 | Snapshot, occurrence, demand, effect-time values | Kept: Freeze; units moved to raster Demand and Revision | A keyed radius differs at adjacent times |
| 4 | Guest plan or cached plan; no input before declare | Kept: Bound, declare gate. **Removed:** the *mandatory* guest plan; a static declaration satisfies the gate | F12: static and explicit plan seal the same request |
| 5 | Graph, basis, stage, edge per read; actual decode; probes | Moved to raster ports (section 3), once per port. Rounds kept as an opt-in of Bound | F8, F11 |
| 6 | Sealed request: closure, sample identities, all budgets | Kept: Bound, admit gate; units moved to raster | D39 F5: split tiles share the cap |
| 7 | Wait, shrink tiles, refuse; no silent lower quality | Common part kept in G2; wait and shrink moved to raster | Export cannot drop a border |
| 8 | Kit workers, host kernels and shaders, lent tiles | Moved to raster Run thread | A trapped tile stays private |
| 9 | Private run; trap, timeout, device loss, cancel | Kept: Run | Lost device hands over nothing |
| 10 | Layout, extent, finite, every tile covered | Moved to raster Complete, checked in Run | F1 |
| 11 | Recheck grant, pin, occurrence, snapshot, cancel, open consumer; once | Kept: Hand off | F7 deleted placement loses the race |
| 12 | A changed dependency invalidates descendants | Kept: validity rule, `parents` field (section 4) | F6, F8 replaced decode |
| 13 | Checks at lookup, insertion, submission, publication | Kept: all four, plus every later transfer (D40) | F7 revoke after lookup |
| 14 | Live revision against queued snapshot | Kept: the ticket's revision is the queue item's own | Live trim leaves a queued cut intact |
| 15 | Shared execution, independent settlement | Kept: End once | F7 closing preview keeps export alive |
| 16 | Durable output set; reviewed Job choice generation | Kept: Hand off (linked group) and section 6 | D39 F8 lost sidecar stops |
| 17 | Cancel now, reclaim later; accepted work survives | Kept: End once | Device loan charged past worker exit |
| 18 | Stale marking; no fresh derivative; exact recipient | Kept: End once; marking moved to raster On failure | Stamp cannot consume a stale canvas |
| 19 | One transaction and undo step; no tile in undo | Kept: result rules | F3 |
| 20 | Placement state per occurrence × generation × route | Kept as host duty, live only. **Removed:** saved `LastIssue` | Every writer and batch preflight re-evaluates for its own route (R38 row 8) |
| + | Added, stricter | Declared write scope (Bound); empty demand fails (Run); host refusal is terminal (Hand off); an arming ends once | F3, D37 reject 1 |

Two mechanisms are removed (rows 4 and 20) and one is narrowed to an opt-in (rounds, row 5). No protection goes.

## 3. Inputs and ports

### 3.1 What a port declares

```text
Port { id: Name,                    // saved identity; stable across rungs (section 8)
       dir: In | Out,
       signal: SignalRef,           // SOCKET D42: one registered, versioned, complete signal contract
       time: Ordinary | Local(range) | Source(range) | SourceAt(expr, Exact | Bracket(method)),
       stage: Cut,                  // which point of the native stack, in which space
       edge: { temporal: Require | Repeat | Transparent, outside: Transparent | Clamp | Mirror | Require },
       reach: derived | Px expr,    // spatial support beyond the output region
       grid: SameAsOutput | Fit(rule),
       bind: Own | Peer(RefId) | Record(RefId, basis, space) | Asset(RefId),
       precision: Exact | Lossy(named result semantics) }        // outputs only
```

- **Time base** is D13a revision 2: three selectors on exact rational clocks, with `Local(0)` equal to the
  ordinary input. `SourceAt` must say `Exact` or `Bracket`; no default (R38 row 3, R13d). The wire carries the
  same three: Astra reversed the five-base vote in D13a r2. A processed anchor, a composite ordinal, a missing cut
  and an inaccessible backdrop are refused, never approximated.
- **Stage and edge** are written once per port, not per read (REC1 agreement 5). The temporal edge and the
  spatial outside value are separate facts (PORT1, "Grid and support").
- **Signal. SOCKET D42.** Fixed here: a port binds one complete, versioned signal; the host never infers a
  profile from bit depth; each conversion direction is a named transform, counted and printed.
- **Output precision.** `Exact` means the next stage re-reads the canonical words that were written, or the
  placement is refused before any copy. A lossy result is a named choice. PORT1's four silent cells (count: 4 of
  18, all 8-bit PC write-back) then refuse with "Requires float results".
- **Presets.** A named, versioned bundle of port fields, defined by the family. `upstream.transparent` is: own
  input, ordinary time, the stage just before this placement, outside value transparent. The name is visible in
  the source and `inspect` expands it. Presets keep the first plugin short without hiding anything.

### 3.2 When a default is allowed

**Rule.** A field may be left out only when leaving it out cannot make the picture differ between editors:
either the slot defines it the same way everywhere, or the default can only refuse.

| Field | Default | Why it is safe, or why there is none |
|---|---|---|
| Signal | None | A threshold on CMYK, straight alpha or another gamut is a different picture (R28 §5, PORT1) |
| Time | `Ordinary` | A port with no time clause reads the slot's ordinary input. A still filter learns no time concept |
| Window range, `Exact` or `Bracket` | None | Each changes which pictures are read |
| Stage | Own input on a stack slot: just before this placement. Peer: none | The slot defines the first; raw, masked and effected peer pixels differ (EC1) |
| Temporal edge | None when the port reads another time | First and last frames change silently otherwise |
| Outside value | None when reach > 0 | EC pads layers; PC clamps at the document (R38 §6 item 5, AU1 §1.3) |
| Reach | Derived for operation bodies. Declared for kernels and enforced: an out-of-reach read fails the tile test and the run | The catalogue knows each operation's reach; a kernel's is unknowable |
| Grid | `SameAsOutput` for the own input. Peer: none | The slot defines the first; a peer needs a fit rule |
| Precision | `Exact` | It can only refuse |
| Lengths | Typed (`Px`), scaled once by the host | A bare number at half-size preview is a different blur |

### 3.3 Peer inputs

A peer port is bound by a saved reference (`Slot.refs`, D19 r2 §2) to one **occurrence**, with its own stage,
time base, grid rule and authority. The host seals the recursive closure per output and rejects a cycle,
including a self-edge (GAP1 assignment 4: AE003 and PR063 share this binding). A missing or unauthorized referent
is `Missing` or `Denied`, never an empty image. A stage the engine cannot supply is refused; a real empty image
at an available stage is a result (R13d, EC5). A transition's two endpoints are two peer ports admitted as one
linked group (D13a r2, F-F). A cross-editor paste of a bound placement refuses or bakes visibly.

### 3.4 Statistics, rounds and `plan`

R38 §4 decides this. Case A (the region is a given mask): a declared statistic with a weight input is exact, one
pass fewer than rounds, at 158.203125 MiB read against 63.28125 MiB (arith, R38 §4, UHD RGBA32F). Case B (the
region is found from pixels): a single declared statistic either changes the picture (a box quantized to 256 px
tiles) or forces a whole-frame call of 253.125 MiB (arith), above the 128 MiB default.

**Decision.**
1. **Declared reductions are the default.** A closed list (bounds, min and max, moments, histogram(n), log-mean,
   row and column profile, per-tile histogram) over a declared port and frame window, each with an optional
   weight port. Each is charged and admitted before it reads, then delivered as a named value. No guest call.
2. **Reductions may chain.** A reduction may take an earlier reduction's value as an argument, as a host-side
   graph of depth at most 3 (count, proposed). Case B becomes histogram → threshold box → histogram in box: three
   host passes, 284.765625 MiB read (arith, R38 §4), zero guest calls, exact output.
3. **Rounds stay, as an opt-in.** An entry that exports `plan` may ask for bounded rounds when guest logic must
   choose between reads. Each round declares before binding, has its own admission, and debits the same parent.
4. **No silent stand-in.** A per-tile histogram is its own named reduction. It never replaces an exact one.

Rounds leave the contract only when PC015, PR033 and auto levels inside a selection are exact under chained
reductions within the same budget (F11). Astra's D39 vote on D28 item 5 reads the same; the chained form is new.

**`plan` is optional** (REC1 agreement 4). A static declaration evaluated against the frozen snapshot satisfies
the declare gate. Only an entry that exports `plan` gets a guest call before binding, for a read set that depends
on values or on rounds. The call may read State, Result data and keyed values, inside the declared window and
anchor cap (R38 row 2). An evaluated range above its declared ceiling, counted in frames, is refused.

## 4. Validity and hand-off

### 4.1 Decision: adopt D40, with five amendments

D40's rule stands: one digest **D** over what a result is a function of, compared against a digest rebuilt from
the requested snapshot; and a **scope** of live facts that are compared at every use and never hashed. D has 16
top-level fields (count, D40). Authority, pin, outcome and backing are checked at every hand-off even when nothing
was edited. Runtime receipt ancestry is kept. Review R40 is running: **SOCKET R40**; nothing here is frozen.

| Part | Contents | Who fills it |
|---|---|---|
| D, common fields (10, count, my split) | domain, producer (exact package content root, dev builds too), implementation, offer, controls, state, program, parents, messages, resources | Kit frames; native producers attest resources |
| D, family fields (6, count, my split) | demand, signal, clock, reads, sources, composition | Family defines; adapter rebuilds; native code attests |
| Scope, live only | document incarnation, occurrence, pinned digest, never-reused evaluation revision, route, authority generation per binding | Compared at commit under the same guard as the hand-off |

Amendments:
1. **Minimal framing.** A field enters a guest message only if the entry's declaration names it. An undeclared
   span or lane structure is not framed, so a trim elsewhere cannot refuse every frame (R38 R2, R3).
2. **Canonical codes.** Errors and absences are framed as codes, never as localized text (R38 R4).
3. **Expected ancestry.** The expectation is built from the snapshot, not from what ran. A sink accepts a result
   only when its actual ordered parents equal the placements the snapshot expects, with their pins. A native path
   that skips or fails an effect emits a typed failure; passing the earlier buffer on is a contract breach.
4. **Job answers.** Every host answer a Job receives is framed into the input proof of the Result it publishes
   (R38 S7; A8-3).
5. **No tax where nothing is reused.** A live-only route may run fresh with checked inputs and a checked hand-off
   and insert no reusable result. Pixel bytes are bound by trusted identity and hashed only in tests and across
   mutable storage. Astra's R20 vote holds: ordinary preview and the live callback are not taxed.

### 4.2 R38's cases, in principle

**Stale accept.** A stale result can be accepted only when something the result depends on is missing from D,
or is in D as an adapter's guess. Each of R38's eight has a home:

| R38 case | Closed by |
|---|---|
| S1 same-id reinstall | `producer` is the installed content root; scope's authority generation bumps on any install (F5) |
| S2 file overwritten, S3 font substituted | `resources`: actual file bytes and face bytes, attested by the code that opened them |
| S4 source replaced under one descriptor | `sources`: content root and decoder-confirmed row. A native identity that survives a byte change is a native defect to fix, or reuse is off for that source |
| S5 carried state, S6 engine channels | The closed profile: fresh instance per call, fixed reservation, fixed tile order, canonical NaN. A result of a carried-state entry is never reused from D |
| S7 Job host answers | Amendment 4 |
| S8 two entries, different grants | Authority generation is per binding and compared live on every hit |

**Valid refuse.** A valid result is refused when the rule cannot prove independence. That cost is accepted where
proof would need the observation replay D20 proposed (R1: an edit inside the window the guest never read). It is
not accepted where it comes from framing too much: R2 to R4 close by amendments 1 and 2, R5 by per-binding
generations, R6 and R7 because D, receipts and placement ids stay outside D. A refusal recomputes under the
requested pin when the build is present and allowed; otherwise it names the occurrence and stops.

### 4.3 What stays until tests pass

The consumer census stays a positive list and all four rechecks stay (REC1 agreement 6). D38's sink tag is
rejected as a replacement: R38 traced 15 routes (count), of which 3 pass on an earlier buffer, 8 cross a
byte-typed boundary and 4 are unbound. I read the first three at the pins:
`plugins-effectcraft/crates/effects/src/plugin.rs:728` returns `before` on a render error;
`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164` returns `None` for a missing or failing plugin
and the filter is skipped; `plugins-filmcraft/crates/export/src/pipeline.rs:319` falls back to the CPU reference
renderer.

A census row or receipt may be simplified only after F6 and F7 pass on every route SINK1 lists. **SOCKET SINK1.**
Delivery of a saved result with the build missing stays blocked (owner decision in D40; I recommend blocking).

### 4.4 What "attested" must mean

A native statement counts as attested only when all four hold. (1) It is issued by the code that actually
produced or opened the value: the decoder for the emitted row, the shaper for the face, the writer for the bytes
it accepted. (2) It is bound to that specific output: identity, extent and write generation. (3) It is compared
with an expectation computed independently from the snapshot. (4) Its absence is unknown, and unknown refuses
reuse and final delivery. An adapter's reconstruction of what native code probably did is a guess, not an
attestation. A stored hash equal to another stored hash proves nothing. A guest never asserts validity.

## 5. Change

### 5.1 The smallest ticket

```text
ChangeTicket { document, base_revision,
               scope: WriteScope,                  // exact operation scope, declared before any read
               principal: { entry, package_digest, user },
               anchors: [ { id: HostAnchor, expected: Value } ],   // every target and every value read to decide
               policy_generation }                 // protection, tracking, locks
Change       { label, ops: [ Op ] }                // typed host verbs over anchors and local handles
Outcome      = Committed(one undo step) | Conflict | Denied | RefusedByHost(reason) | Invalid | Empty
```

1. **All or nothing.** The host validates the whole diff against scope, then applies it inside one native
   transaction. One failing operation applies none. `Empty` adds no history.
2. **Conflict is target-local.** At apply the host compares, again, every anchor and every expected value. Equal
   base revision is the fast path. If the revision moved, the change still commits when each anchor resolves by
   identity and each expected value is unchanged. Anchors are host-owned ids, never indices or paths. There is no
   positional remap, no clamp and no guest re-run. A host without stable anchors for a target uses exact
   base-revision equality for that target (D36b §3.2 option a) until it has them.
3. **One undo step,** with redo from native state and no guest. The principal goes into native history and
   change records ("made by <plugin> for <user>", D36b §3.1).
4. **Host policy can refuse inside the apply.** Protection is checked before and after; forced tracking applies.
5. **Local handles.** An operation may name an object a previous operation of the same change creates. It cannot
   read a value computed by an earlier operation. That is the only read-after-write in revision 3.
6. **Clone is a host verb.** `clone(subtree, remap)` runs the editor's one copy walker (R19c change 2) with a
   declared reference rule: inside the copy → the copy, outside → kept or `Unbound`.
7. **`Propose<T>` is not `Edit<T>`.** A proposal waits for the user's review; an edit commits on invocation.
8. **A Result revision** may be published by a change, alone or with an authored edit (A8-3); alone, no undo step.
9. **Ids and counters live outside undo** (R19c changes 1 to 3, adopted). Placement and record ids come from one
   monotone allocator per document incarnation, outside history, saved as a high-water mark and raised on load.
   Undo never rewinds it. Id uniqueness is checked on every revision before any evaluation, refresh or commit; an
   aliased revision makes zero guest calls. Copies go through one `place_copy` constructor. Private state is
   clock-free unless it declares a key clock; then a retimed paste moves it with the lanes or refuses.

### 5.2 Four walks, on paper (GAP1 assignment 1)

| Case | The change | Stale case | What is still missing |
|---|---|---|---|
| AE063 duplicate a diamond comp tree | One `clone` verb with an inside-to-copy rule, then `rename`. Fresh ids from the allocator | A comp in the tree changed: its anchor's expected value differs → `Conflict`, nothing cloned | An EC clone verb that remaps expressions; expression targets as anchors (package 11) |
| PR010 move a note across a cut, delete the original | Two typed operations on two owners in one change | The note moved meanwhile → `Conflict`, both clips unchanged | FC lacks an atomic cross-owner copy and delete (GAP1, D18 §3): native. Until then FC refuses this offer |
| PC023 split into tone and texture layers | A raster evaluation makes two planes (`Exact` precision); one change adds two layers holding them, via local handles | The source layer changed → `Conflict`, no layers added, no undo entry | PC adoption of evaluated pixels as authored layers at the document's depth |
| Text: replace a protected sentence (D37 walk A) | One replace on a story anchor with expected text | A sibling is inserted at the old index with identical text: anchor identity differs → `Conflict` | WordCraft has no host anchor for arbitrary ranges (D36b §3.2): exact revision equality at first |

In all four a stale-anchor rejection undoes nothing, because nothing was applied. On paper only.

## 6. Jobs and carried state

**Job.** An orchestration over requests with one parent budget, progress, cancellation and a review generation.
Its steps stage chunks privately. It ends in exactly one of: a change, a Result revision, or sealed choices the
user reviews. A checkpoint never commits. Adoption rechecks the review generation and current authority. A Job
commits once, at the end, and its change conflicts only target-locally, so unrelated user edits made meanwhile
are preserved. On a snapshot-history host that cannot preserve them, the Job needs an unchanged base revision or
the offer is refused (D36b §9 item 3). Astra's D39 text reads the same. D28's chunk commits (E6) are not adopted.

**Sealed choices and generated media. SOCKET.** Offline inference needs a local job profile: pinned weights,
rights, tensor layout, cost, provenance and adoption, failing closed when a pack is absent (GAP1 package 5).
Revision 3 fixes only the frame: weights are `resources` in D, the Job is a composition, adoption is a change.

**Carried state.** Opt-in. An entry that carries state runs on the armed schedule. The rules A9-1 requires:
1. **Arm** off the live path: one pinned chain per placement and consumer continuity domain. Rate, layout, grid,
   latency, tail, pre-roll, reset anchors, deadline, failure limit and fallback are fixed and all memory is
   preallocated. A latency change is a new arming.
2. **Identify** each unit: arming, authority and continuity generations, content start and length, loop round,
   sequence, predecessor. The same content position in the next loop round is a different unit.
3. **Order** acceptance and invalidation at the device hand-off by one bounded lock-free claim. A late block
   never waits and never wins by arriving. A miss, stop, edit, revoke or rate change that wins closes the old
   lineage first. Frames already submitted are irrevocable.
4. **Recover** by advancing the cursor with the aligned fallback, starting a new continuity generation, and
   resetting with bounded replay for a future unit. If no legal recovery fits, fail the placement.
5. **Callback contract:** no allocation, lock, try-lock, wait, guest call, logging or last-owner drop.
6. **Parity:** a healthy live run equals a bounce with the same resets and events, before device conversion. A
   span that used the fallback loses its parity claim. A bounce evaluates wet or fails.

The deadline for 32 frames at 192 kHz is about 0.167 ms for the whole callback (arith, D39). Where live guest
code runs is not prescribed: I adopt Astra's wording over D37's "Callback, in process". A stateless entry is the
same schedule with nothing carried. A result of a carried-state entry is never reused from D.

## 7. Grants

- **One gate.** Every host call that reads or writes outside the entry's own bound inputs passes one check that
  sees the operation, its parameters, its direction and the binding's authority generation.
- **Derived request.** Capability parameters in the signature (`Edit<Layers>`, `Propose<Text>`, `Read<Files>`)
  are the request. The build derives the list. A capability without a reason sentence is a build error.
- **Approval at Enable,** per exact package digest and per entry. In a development profile a new digest keeps its
  approval only while it asks for no new access; new access is reviewed before it previews (REC1 row 16).
  Development builds pass the same gate. There are no ambient development grants.
- **The denial path, as the author meets it.** Declined at Enable: the entry is shown disabled with its reason
  and is never called; sibling entries keep their own approval. Revoked while running: the next gated call
  returns `Denied` and the hand-off refuses. Either way nothing changes and no history entry is made. The author
  writes no denial code and cannot catch a denial to retry. The template test asserts zero history entries.
- **No network; local install only.** Six permission families are active; the rest are reserved, binding refused
  (D13b §4.2; Astra's R03 vote 9). **SOCKET permissions revision 2:** scoped reads, split directions, exact scopes.

## 8. Authoring

### 8.1 Declared-first, with rungs as growth

One source language. An author starts at the lowest rung that says what they need and moves up by adding, never
by rewriting identity.

| Rung | The author adds | Guest code runs | The host knows before any guest code |
|---|---|---|---|
| 0 Declared | Parameters, handles, host widgets | Never | Everything |
| 1 Operations | A body of catalogue operations over ports | Not per frame, if the build can ship the body as a static declaration; else one bounded call in the declare gate. `inspect` prints which | Graph, reads, reach, cost |
| 2 Kernel or shader | One function over tiles, or one shader | In Run, over lent tiles | Every read, closure, taps |
| 3 Picks | An exported `plan`; optional rounds | In the declare gate | The ticket only |
| Session | `command` (a change), tool or panel (D15 r2), Job | Per action, span or step | Snapshot identity and write scope |
| Armed | Carried state: prepare, reset, process | Per unit | The arming |

Rules that hold across rungs (R28 §7, required change 3): the **port id is the declared port name** and is the
saved identity, so `source` stays `source`; a higher rung reuses the same port declarations and may only refine
them; permissions are derived the same way at every rung and printed by `inspect`, so a step up cannot widen
access without review; tests are black-box against the entry id and survive every step; no document saves a rung.

**Where Astra differs (REC1 row 14).** D39 and D28 make rung 1 recipe data in a small expression grammar
("describe simple work as data"), with zero guest calls by construction. D38 and this page keep one language and
ask the build to trace an operations body into the same data. Astra's concern is fair: a traced body that
branches on a value is no longer static. **Settling tests:** F12; the blind classification of a random 60 cases
(D28 §7); a fresh author in three editors; a prototype on the kit toolchain showing that a body traces or fails
the build with a clear message. If tracing cannot be shown, recipe data is the rung-1 form.

### 8.2 Host operations. SOCKET HOPS1

AU1's biggest obstacle: "the host operations are not specified anywhere." The catalogue is HOPS1's to write.
Revision 3 fixes the rule each entry must meet before the operation can be offered:
**No operation may choose colour, alpha or edges silently.** A catalogue entry states the maths (formula,
coefficients, order, rounding), the measure (which luminance weights, on straight or premultiplied colour, with
what knee), the alpha result including the zero-alpha case, the signals it accepts, the output extent (kept or
grown), reach as a function of its arguments, its passes and taps, and a version. The outside value comes from
the port or is a required argument. An intensity argument is typed (`Luma709(0.8)`), so a threshold cannot mean
one thing on scene-linear float and another on 8-bit sRGB (R28 §5). The operation version is part of D. Any body
may take ports: `frames.at(-1)` is an offset from this evaluation in the declared time base, never an index.

### 8.3 The Glow, with every conversion printed

`craft-ext inspect --cost` output, illustrative. Values marked `catalogue` are HOPS1's to fix.

```text
com.you.glow/glow   effect   rung 1 (static declaration, 0 guest calls per frame)   development build 9f3a…
  port  source  in   SceneLinear@1: Rec.709 primaries, D65, linear, premultiplied, binary32, white 1.0
                     upstream.transparent@1: own input, this evaluation, just before this effect, outside transparent
  port  out     out  SceneLinear@1, precision Exact, extent grows by reach (catalogue)
  ops   highlights@1(Luma709 0.8)   blur@1(Gaussian sigma = radius/3, reach = ceil(3 sigma))   add_light@1(1.0)
  cost  4 compute passes (threshold, blur x, blur y, add) + 1 check scan; 0 boundary copies when resident
  access none beyond its own input
  EffectCraft  linear working space       0 conversions
               no working space (default) REFUSED "Glow needs linear light; this comp has no working space"
  FilmCraft    Rec.709 linear working     0 conversions
  PhotoCraft   RGB 32-bit float, linear   2 conversions (premultiply in, unpremultiply out), zero alpha → transparent
               RGB 8-bit or 16-bit        REFUSED "Requires float results" (or build the quantized edition)
               CMYK, Lab                  REFUSED before any guest code
  radius       keys: EffectCraft yes, FilmCraft yes, PhotoCraft constant
```

Pass counts are D39's Glow count (count). EC's default is unmanaged: `linearize: false` and `working_space: None`
at `plugins-effectcraft/crates/project/src/settings.rs:258`. PC hands plugins straight alpha
(`plugins-photocraft/crates/plugins/src/apply.rs:12`). So the honest first Glow refuses in EC's default comp and
in an 8-bit PC document. `craft-ext dev` opens a sample document where it runs.

**Owner call, flagged not decided.** A second signal class, `Working`, would mean "the document's own working
signal, no conversion, no promise of equal results across editors", printed as such. It would let a first plugin
run in EC's default comp. It is declared and visible, so it breaks no rule here. Astra's Glow text allows no
unqualified mapping. I recommend offering `Working` only after D42 names it.

### 8.4 The first plugin, counted honestly

| Method | What it includes | Baseline | D38 claimed | Revision 3 (count, my enumeration) |
|---|---|---|---|---|
| R09a stages (things the guide makes the author meet) | Setup, edit, preview, test, enable, package | 14 (R03 colour task) | 8 | 11: package, id; parameters, units, signal preset, port preset, operations body; dev build; fixture; enable; inspect contract |
| AU1 (everything needed to choose correctly) | The above plus entry name, operation semantics, purity and errors, tile and scale invariance, version, PC filter or smart filter | n/a | AU1 counted 16 | 17: AU1's 16 plus the port preset, now visible |
| Edit and preview loop only | Configured host | 4 (R09a minimum) | 3 | 4: parameters, signal preset, port preset, operations |
| Steps, one editor | Hand actions | 11 (R03) | 8; AU1 counted 10 | 9: install, `new --id`, `dev`, enable, edit, `test --bless`, `pack`, install file, enable |

Revision 3 does not have fewer concepts than AU1 counted. What it changes is the guesses: AU1 had to guess eight
result-affecting facts (count, integrator note on AU1; its §1.3 lists six assumptions). Each now has a place it is
written: the signal preset, the port preset, the catalogue entry, or an `inspect` line. Zero guesses is a target,
not a result, until a fresh author walks the guide in each editor. `pack` refuses a placeholder id. Goldens come
from `test --bless` and a person looks at them. A failing test does not stop the preview; it stops `pack`.

## 9. What revision 3 removes, and what it refuses to remove

| # | Removed from | What | Safety argument | R38 verdict |
|---|---|---|---|---|
| 1 | r2 §1 | Seven states as a normative machine → four steps, names kept as gates | Conservation table 2.2; armed split on a step boundary | Not judged; D38's three steps reviewed "revise" |
| 2 | r2 §1 | Mandatory guest `plan` | Static declaration seals the same request (F12); `plan` kept for value picks | Safe with condition (pick reads State, Result, keyed values only) |
| 3 | r2, D13a r1 | Five bases with stage and edge per read → three selectors, stage and edge per port | R13d: no promised case needs a fourth selector, over 14 + 14 + 6 cases (count); exact or bracket required | Safe with condition (no default on `SourceAt`) |
| 4 | D19 r1 | Portable key model, lane projection, binding map → native lanes plus stub | D19 r2 vote L in all three editors; paste across editors refuses or bakes visibly | Safe with condition (a by-reference input saves its referent) |
| 5 | D20 §5 | Observation proof and general replay → D40's closed profile | Section 4.2; the eight stale cases have homes | Safe with five digest rules, all adopted |
| 6 | D19 §4 | Saved `LastIssue`, saved success flag | Writers and batch preflight re-evaluate per route | Safe with that condition |
| 7 | sdk §3, §5 | `Entry` trait, kind choice, shapes, builder, empty access and extension sets | The signature declares; slot rules stay host-side | Safe with condition (reach 0 marks pointwise; a two-input transition port) |
| 8 | r2 offer | Third-party native helper tier | Agreed by D38, D39, D28; FC4 stays Partial and says so | Undecided: test a UHD long-GOP decode in guarded Wasm |
| 9 | D13b | Seven of thirteen permission families → reserved, binding refused | Graded rows are already blocked or host-only | Safe with condition (`Propose` apart from `Edit`), adopted |
| 10 | D15 r1 | Panel staging API, four UI tiers, raw sample streams → host draft, spans, one change | D15 r2 bounded queue: at most two spans (count) | Not judged |
| 11 | D19 r2 §2 | Canonical payload rules for opaque stub bytes; `held`, `extensions`, `provenance` deferred | R19c §5: no first target plugin needs them | Not judged by R38; R19c "revise" |
| 12 | Kit design | Store, signature states and distribution from the base | Owner: local install only | Not judged |

**Refused.**
- **The receipt graph for a sink tag.** R38: unsafe as written. A tag cannot see a producer that did not run.
- **The census for seam binding.** R38: unsafe now. R08b found six missed routes (count), two exporting pixels.
- **Rounds outright.** R38: undecided. Kept as an opt-in until F11 decides.
- **The four rechecks,** the exact pin, route in the placement state, the edge rule, the input signal, units.
- **The runner decision.** Neither removed nor made; it waits for a signed measurement per route (D04 r2 §4).

## 10. Coverage against GAP1's sixteen packages

E: expressible in revision 3 as written. F: needs a named family or chapter. N: a native feature defines the
package. P: policy. Row counts are GAP1's (count): total, of which gaps G and native-change N.

| # | Package | Rows (G, N) | Mark | What revision 3 gives, and what it leaves |
|---|---|---|---|---|
| 1 | Structured edits and undo | 75 (70, 5) | E | Section 5. Leaves per-app verbs to D06–D08 and D18 §3; FC grouped rollback is native |
| 2 | Raster fidelity and global work | 58 (32, 26) | E with sockets | Signal, precision, reductions, exact pin. Leaves D42, the limits chapter for global work, and the PC raw hook (native) |
| 3 | Peers and nested inputs | 32 (24, 8) | E | Section 3.3. Leaves EC paired stacks and scoped backdrops (native) |
| 4 | Panels, gestures and actions | 59 (46, 13) | F | D15 r2, as a composition. Action replay with fresh grants is permissions revision 2 |
| 5 | Offline inference | 39 (39, 0) | F | Socket in section 6: a local job profile |
| 6 | Time, state and cels | 33 (17, 16) | N, F | Time bases are here; FC ramp integral and PC exposure are native; cels need a drawing family |
| 7 | Text, graphics and cues | 32 (24, 8) | F, N | D31, D32 family work |
| 8 | Formats and delivery | 31 (31, 0) | N, F | Stream provider chapter (D18 §2) and native codec dispatch |
| 9 | Paths and shapes | 28 (28, 0) | F | Geometry family (D36d) |
| 10 | Reusable analysis | 25 (25, 0) | E with chapter | Record ports and Result publication are here; D22 must be rewritten to A8-3 |
| 11 | Expressions and editable graphs | 25 (24, 1) | F | Graph node (D36e §8); typed output address |
| 12 | Scene, camera and particles | 21 (21, 0) | F | Scene snapshot (EC only) |
| 13 | Combined placement | 19 (13, 6) | N | FC source handles and overlap ownership; then one change |
| 14 | Audio processing | 12 (12, 0) | F | Audio family defined at proof level; live withheld |
| 15 | Network services | 37 | P | No network |
| 16 | External integration | 28 | P | No scripts, bridges, devices, daemons |

**The honest count (est).** Inputs: gap rows by package 70, 32, 24, 46, 39, 17, 24, 31, 28, 25, 24, 21, 13, 12,
sum 406 (arith, matches GAP1). Packages 1 and 3 are expressible as written: 70 + 24 = 94 gap rows (arith). GAP1's
sample found a missing contract interface to be the first obstacle in 67.5% of 40 sampled EC and FC case gaps, and
warns the share does not extend to targets or PC. Applied anyway as the only number available: 94 × 0.675 = 63.45.
So revision 3 moves an estimated **60 to 94 rows** from "no interface" to "interface named, route still to be
written and reviewed". With D42, the limits chapter and D22 filled, packages 2 and 10 add up to 57 more
(32 + 25, arith): at most 151. The other 255 gap rows (406 − 151, arith) wait for a family, a chapter or native
work, and 65 are policy. **Ordinary paper routes stay at 30 (count) today.** No row becomes an ordinary route
until its editor chapter is rewritten and its check is reviewed. Working capabilities stay at 0 (count, GAP1).

## 11. Decisions and votes

### 11.1 REC1's 31 questions

| # | Question | Candidate | Astra's position | Status | Settling fixture |
|---|---|---|---|---|---|
| 1 | Life cycle | Four steps and end-once; r2 names as gates | Seven states, five clauses | Open on form; obligations agree | Table 2.2 mapped both ways; F1–F3 |
| 2 | Request kinds | Evaluation, Change × Once, Armed; three legal forms; Job is a composition | The same | Agreed | F2 with independent consumers and a reset |
| 3 | Family | A medium; schedule and result are core axes; three families | Medium and schedule together | Open | Classify gesture and progressive render; count core edits |
| 4 | Probe rounds | Chained declared reductions first; rounds opt-in | Reductions; rounds for explicit programs only | Agreed; chained form new | F11 |
| 5 | `plan` | Optional | Optional | Agreed | F12 |
| 6 | Read bases | Three selectors, exact or bracket, wire included | D39 kept five on the wire; D13a r2 reverses to three | Agreed after D13a r2 | F8 |
| 7 | Stage, edge, reach | Per port, by preset; default rule 3.2 | Once per port, exactness visible | Agreed; default rule new | F4, F8 |
| 8 | Validity proof | D40 with five amendments | D40 is Astra's draft | Agreed pending R40 | F5, F6 |
| 9 | Receipts | Runtime ancestry kept; no bare tag | Positive list, branch-specific receipts | Agreed | F6 |
| 10 | Census, four rechecks | Kept | Kept | Agreed | F7 |
| 11 | Saved placement | Lanes plus stub with R19c's changes; no shape map saved | The same; no grammar change | Agreed | F10; D39 F7 |
| 12 | State, result, key space | A8-3; key space not closed in the core | Versioned key space, typed points | Agreed in direction | AniCraft held drawing in both forms |
| 13 | Profiles, negotiation | One registered complete contract per port; joint solve; saved exactly; never reranked. SOCKET D42 | The same (D35 votes 1 and 6) | Agreed | D39 B/B case; PORT1 F9, F10 |
| 14 | Authoring | Declared-first; one language; rungs | Declared-first; recipe data | Open | F12; blind classifier; fresh author |
| 15 | Permissions | Six active, derived, per entry; `Propose` apart from `Edit`. SOCKET | Six active, exact scopes, split directions | Agreed; granularity to revision 2 | WordCraft text-scope read |
| 16 | Dev loop, digest | Preview follows saves while the access set is unchanged; new access is reviewed first | A new digest is reviewed apart from Preview | Open, narrow | A rebuild that adds one access |
| 17 | Change conflict | Target-local; anchors and expected values; no re-run | Conflict ends the ticket; no implicit remap | Agreed if "preconditions" means anchors and expected values | F3, plus an unrelated edit elsewhere still commits |
| 18 | Jobs | Commit once at the end; no grouped increments | The same | Agreed | D36b WC 7; AE097 |
| 19 | Carried state | Armed evaluation, A9-1 rules | The same | Agreed | F2 |
| 20 | Where live audio runs | Not prescribed | "Qualified bounded host path or already-ready admitted output" | Agreed | D37 U2 measurement |
| 21 | Runner or interpreter | Open; contract is topology-neutral | Open | Agreed open | Signed D13b comparison |
| 22 | Admission, early refusal | Report bounds at placement; refuse there only on proven impossibility; admit on actual | The same (D28 vote 6) | Agreed | D39 assignment 3 ledger |
| 23 | Tool and gesture | A composition (D15 r2); host owns capture and keys | V3 accepts C3-O1 | Agreed | Press, drag, release with the guest stopped |
| 24 | Browser builds | Unanswered. Per-host refusal recorded; an evaluation-only arm per D33 V1 | D33 V1 | Open | Read one web build |
| 25 | Native helper | Cut from this offer | Cut | Agreed | None |
| 26 | Failure output | Never pixels; exports stop | The same | Agreed | F1, F6 |
| 27 | One change, one undo | Yes | Yes | Agreed | F3 |
| 28 | Pin and upgrade | Exact; a user action | The same | Agreed | F5 |
| 29 | Placement state | Live tuple; nothing saved | The same | Agreed | F7 |
| 30 | Empty demand; host refusal | Fails; terminal | The same | Agreed | D37 reject 1 |
| 31 | Explicit to the author | Presets visible, `inspect` prints all; `Working` class to the owner | Defaults are inspectable choices; no unqualified mapping | Agreed; `Working` open | F4, F9 |

Tally (count, this table): agreed 25, of which 8 carry a stated condition; open 5 (rows 1, 3, 14, 16, 24); agreed
to leave open 1 (row 21). REC1's unanswered list, answered here: 4 (text revision rule, 5.1 item 2), 5 (record
read basis and space, 3.1), 6 (port id, 8.1), 10 (defaults, 3.2). Still unanswered: 1, 2, 3, 7, 8, 9.

### 11.2 Votes

**Astra's V1 to V10 (D25 §3).**
- V1, V2, V4 accept. V1's three withdrawn claims carry no weight here; V2 is a research cap with no contract
  effect; V4's atlas stays pending D14 C and no port here needs it.
- V3 accept. Host-claimed press, hits and cursor are what D15 r2 and section 1.2 build on.
- V5 accept, as A8-3 amends it: one document table; publication is part of a change, not a third request.
- V6 accept all five. O3's host-operation-only traces match typed verbs in a change.
- V7 accept items 1, 3 to 6, 8 to 10; item 2 is overtaken by Astra's own reversal in D13a r2; item 7 stays open.
- V8 accept. Every repeated visit is charged; the ticket total survives a tile split.
- V9 accept, as D40 narrows it: equality suffices only under a closed deterministic profile.
- V10 accept. Removal waits for the web route; it is REC1's unanswered row 24.

**The five votes in D33 §4.**
- V1 accept. An import-free worker for planning and kernels fits the closed profile; sessions stay absent there.
- V2 accept. All seven EC routes join the census; cutover as written is rejected.
- V3 accept. Inference rows have no qualified graph; section 6 keeps a socket, not a promise.
- V4, V5 accept. Evidence corrections and research method; distribution terms are the owner's.

**D39's amendments.**
- To D37, both: accept. "Callback, in process" prescribed a runtime nobody measured; table 2.2 uses D39's rows.
- To D28, items 1, 2, 4, 6, 7, 9: accept. No re-run on conflict; ceilings in frames; only an exact schedule admits.
- To D28, items 3 and 5: accept, with the default rule of 3.2 and chained reductions ahead of rounds.
- To D28, items 8 and 10: accept the tiers and keep D28-O1 open; I differ on rung 1's form (8.1). A test decides.
- To D35, items 1, 4, 6: accept. One registered contract per port, solved jointly, never reranked; no opaque edges.
- To D35, items 2, 3, 5: accept 2 and 3 in direction; agree with rejecting 5, which omits authority and custody.

**Lanes plus stub (D19 r2).** Accept the direction and the wire grammar. Require R19c's three changes before any
durable write, take its deferrals (table 9 row 11), and split the write gate in three as it proposes.

## 12. Fixtures to agree before any chapter is rewritten

Twelve (count). None has run. Each keeps a positive twin and is observed at the real consumer.

| # | Fixture | Required observation | Cheapest wrong implementation it rejects |
|---|---|---|---|
| F1 | A missing tile still fails | Duplicate the penultimate tile in place of the last; same count and byte length. Incomplete coverage refused; no cache entry, no output | Length-only validation |
| F2 | A late audio block never waits | Hold the worker past the deadline at a loop wrap, change rate, return the old block. Aligned fallback sounds, the gap is counted, no stale state after restart | A blocking receive; repeat-last; accept by arrival order |
| F3 | A stale edit commits nothing | Insert a sibling at the old index with identical text while a proposal waits; also half-protected and denied arms. Zero history, zero partial edit; the valid twin undoes once; an unrelated edit elsewhere still commits | Index lookup; clamp; protection checked only on entry; whole-revision lock |
| F4 | The Glow in one file, every conversion printed | One file, four typed lines, one preview. `inspect` matches the traced passes and copies per editor: EC unmanaged, PC straight alpha, 8-bit, CMYK. Equal to the explicit graph on translucent borders | A hidden decode and encode; "3 operations" printed everywhere; a generated grant |
| F5 | The same-id reinstall refuses | Remove A, install B under A's id, grant B, export with no refresh, then relaunch. No A-as-current, no silent B; the document is preserved | Trusting Ready; keying by id; purging stages on install |
| F6 | A producer that did not run | Force a failure on the three native skip paths of 4.3 with warm caches. Every sink refuses or shows failure; none shows the input | A tag that marks only poison; passing the earlier buffer |
| F7 | Independent consumers, revoke at each gate | Share a preview and a queued export, close one, edit live, revoke at lookup, insert, submit and hand-off in separate runs. Only the eligible cut survives | One shared cancel flag; a cache-key-only gate |
| F8 | Time identity | Reverse a held clip; `Local` and `Source` windows differ; an `Exact` port rejects an off-row time that a `Bracket` port blends; a replaced decode at the same time misses | Stepping on layer time; nearest timestamp; identity by timestamp |
| F9 | Write-back equality | A key that makes half coverage on an 8-bit PC document refuses; on a float document the re-read words equal the written ones | Rounding alpha; treating premultiplied as straight; inferring a profile from depth |
| F10 | Duplicate, undo, duplicate | The second duplicate gets a new placement id in all three editors; an aliased revision makes zero guest calls | An allocator inside history |
| F11 | Chained statistic | Region found from pixels, histogram inside it, at UHD. Chained reductions and three rounds give equal words within the budget; a per-tile stand-in is rejected | Tile-grid histograms served as exact |
| F12 | Growth keeps identity | Glow as a static declaration and as an explicit `plan` seal the same graph, reads, cost and validity digest. Moving it to a kernel keeps port ids, derived permissions and a saved placement | Renaming `src` to `source`; re-consent that widens; a static bound called admission |

## 13. Trickle-down

QUALITY's four steps: identify, trace consumers, order, reconcile.

**Step 1, identify.** Each row pins the old and the proposed guarantee. **Step 2, trace.**

| Changed guarantee | Now stale | Earlier evidence that stays valid | Independent check |
|---|---|---|---|
| Life cycle: steps, axes, families | D04 §1 state table; D13a `Need` wording; D20 §2; D21 `Seal`; sdk §5.1.2; life-cycle, waiter and writer diagrams | Every source path in D04 §2; memory arithmetic §3; A3 rules | A fresh reader maps table 2.2 both ways and runs D37 walks A and B; F1–F3 |
| Ports: three selectors, presets, default rule, precision | D13a r1; D17 sketches; D21 `Read`; sdk port examples; D28 and D38 listings; PORT1's assumed profiles | R13d's 55 arithmetic checks (count); D13a r2 worked cases | F8, F9; PORT1's F1–F10 against the D42 text |
| Validity rule | D20 §§1–8; D21 §2 predicate; D22 §4; D08 r2 §§3–7 eligibility; D11 K-06; L-031; every cache-key note in D06–D08 | R20's channel census; R08b's route traces; R38 §3's 15 routes | R40, then F5, F6, F7 at each SINK1 route |
| Change ticket | D15 §2.6; D13b `document.edit`; D18 §3; D36b §3 wording; command and Job undo diagrams | Native command observations in all editors | F3 before freeze; the four walks of 5.2 by an editor reader |
| Jobs and armed evaluation | D04 §4 audio wording; D24; D32 §2; D36a §4; sdk §5.9, §5.14; the universal callback diagram | Period arithmetic; A9-1's native traces | F2; A9-1's six fixtures at the real hand-off |
| Authoring surface | sdk §1, §3, §5 (4,764 lines, count, D38); tooling §1; D09; D28 §6 listings; the twelve SDK examples | R09a's baseline; AU1's walk as a method | A fresh-author walk per editor on the new guide; F4, F12 |
| Ids outside undo; uniqueness | D19 r2 §3 and §5; placement revision 3 (SOCKET) | D19 r2 §2 wire grammar; R19c's break attempts | F10; R19c's EC-2, PC transfer and FC paste fixtures |
| Grants | D13b §4, §5; permissions chapter (SOCKET revision 2) | Six-family list | Denied and revoked arms of F3 and F7 |

**Saved formats.** None changes by this page alone; the stub gains nothing. Verify that before carrying D19's
conclusions forward (QUALITY worked example). The package descriptor changes (ports, derived access, operation
versions), versioned per digest. Capture, receipt and record formats are D40's and A8-3's to version.

**Release phases** (D39's propagation queue; D11 owns the edits). Outcome and consumer identity first block P0
route evidence. Static declaration, binding, and change and Job isolation first block P1 claims. The armed
schedule blocks P9 for a live offer. Saved reuse blocks P3.

**Step 3, order of work.**
1. Both leads vote on this page. The coordinator records votes and dissent on the upstream queue row.
2. Agree the twelve fixtures as text. Nothing else moves first.
3. Fill the sockets against this candidate pin: D42, HOPS1, R40, SINK1, placement revision 3, permissions
   revision 2. They are independent of each other.
4. In parallel, against one pinned example each: kit chapters (D04 §1–2, D13a, D20–D22), editor chapters
   (D06–D08, D18), the guide (sdk, D09, tooling). Running workers are told which guarantee changed.
5. Reconcile one end-to-end case per family (Glow; the stale edit; the late block) before any release promise.
6. Regrade the crosswalk rows of packages 1 and 3 with reviewed per-row checks, replacing section 10's estimate.

**Step 4, reconcile.** A fresh reader checks each changed guarantee on the same revision, negative cases
included. If it loses, revision 2 is restored, candidate-only results are marked superseded and history is kept.

**Unaffected.** Product rankings and the ranked lists; `cases.tsv` ids; crosswalk row ids and statuses until
regraded; D04 r2 §3 arithmetic; D04 r2 §4's option table; the census rows of §2 (kept and extended); D19 r2's
wire grammar; D10's evidence standard; the source maps.

## 14. Reversal conditions, and what to attack

**I withdraw this candidate, in whole or in the named part, if:**
1. The conservation mapping finds an obligation with two homes or none under four steps. Then seven states stay.
2. F2, with independent consumers and a reset, cannot be settled as an armed evaluation. Then kinds reopen.
3. A real host needs a schedule rule that differs by medium. Then Astra's family definition stands.
4. A static declaration cannot be produced on the kit toolchain, or seals a different request than the explicit
   plan (F12). Then rung 1 is recipe data, as Astra proposes.
5. A fresh author guesses more, or fails more often, with this guide than with sdk §1.3 or D39's recipe.
6. R40 or SINK1 show expected ancestry cannot be attested at a required sink in an editor without a change the
   editor will not make. Then that route is withheld; if most routes fail, section 4.1 amendment 3 is withdrawn.
7. One of AE063, PR010 or PC023 needs an untyped escape verb or a read of a computed value mid-change.
8. A replayed edit session shows the closed profile refusing so often that reuse is worthless for a first
   target plugin. Then one observation class reopens.
9. After the editor chapters are rewritten, reviewed checks move fewer than 30 rows (est, half the lower bound
   of section 10) in packages 1 and 3. Then the base did not widen and the port and change sections reopen.

**Five questions for an independent reviewer.**
1. Does the Bound step hide an ordering bug? Find a round in which binding precedes declaration, or a discard
   reason that four steps cannot report where seven states could.
2. Is a family really only a medium? Bring a host whose deadline or wait rule is not expressible as a core
   schedule rule: a field re-evaluated inside a layout loop, a progressive render, a gesture.
3. Can expected ancestry be attested across byte-typed boundaries (FC's `Vec<u8>` branch, EC's disk frames, PC's
   saved smart-object cache), or does it collapse into trusting the adapter?
4. Find an edit where every anchor and expected value holds and the meaning still changed: a reparent, a
   reorder, a duplicate with identical content. Does target-local conflict then commit the wrong thing?
5. Does honesty make the first plugin useless? The Glow refuses in EC's default comp and in 8-bit PC documents.
   Is that the right default, or does the rule of 3.2 need the `Working` class from the first release?
