# D37 · The common life cycle, tested on text and sound

> **Integrator note (Fable, 15 December 2026).** Task LC1 (Opus 5.5 High, Archbox), written 07:34 UTC. The request
> life cycle in [D04](D04-contract.md) §1 walked literally with a protected WordCraft edit and a live SoundCraft
> block. Checked on receipt: no private paths, line lengths, links. Spot check by Fable: the WordCraft protection
> check compares the document before and after the command (`wordcraft/crates/engine/src/cmd/protect.rs:445`), as the
> report says. This is the main input to D04 revision 3. Seven points stay undecided (U1 to U7). Not reviewed.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task LC1 · pins: wordcraft `26fd9123a6e3`, plugins-soundcraft `5497ed5a0b3b`, plugins-effectcraft
`212e73e0a0af`, design docs at plugins-home `edb3285` (D04 r2, FOUNDATIONS, D13b, D15, R03, LIMITS). Design test, not
reviewed; source reading and arithmetic only. No code ran. Numbers are marked *(src)* when read from source,
*(arith.)* when derived from those, *(est.)* when judged.

## 0. Inputs confirmed

All three HEADs matched the brief. `edb3285` resolves to a commit and all six design files were read from it with
`git show`. The four source anchors exist at the cited lines. One anchor reads differently from the brief:
`wordcraft/crates/engine/src/cmd/protect.rs:445` is a **post-hoc** check (before vs after document), called from
`wordcraft/crates/engine/src/session/run.rs:270`, not a pre-check. That matters for Publish (walk A).

## 1. D04 §1 as written, with medium-bound words marked

Marks: **[img]** only makes sense for pictures; **[time]** for timed media; **[plc]** only where a placement exists;
**[gpu]** for an accelerator. Unmarked text is medium-neutral.

- **Capture** · editor, own thread · ticket: immutable document snapshot, root authority (package digest, grant
  generation), request generation, placement occurrence **[plc]**, the one consumer, output demand (region **[img]**,
  scale **[img]**, quality **[img]**, layout **[img]**). Parameters read from the snapshot at effect time **[plc]** ·
  fails: not hosted here, off, denied.
- **Declare** · kit runs guest `plan` or a cached plan · graph and every read, each with temporal basis **[time]**,
  stage **[img]** and edge rule **[time]**. No input resolved before this · fails: undeclared read, bad plan.
  *Silent on:* any write scope.
- **Resolve** · editor via temporal host **[time]** · actual input per read: which picture **[img]**, from which
  decode **[img]**, at which stage **[img]**; bounded probe rounds with own admission and leases · fails: unsupported
  basis **[time]**, missing input, probe limit.
- **Admit** · kit, with memory and device **[gpu]** limits · sealed request: expanded graph, transitive dependencies,
  actual sample identities **[time]**, peak live bytes on CPU and device **[gpu]**, cumulative device work **[gpu]**,
  worker count · fails: over budget: wait, shrink tiles **[img]**, or refuse; never a silent lower quality.
  *Silent on:* whether waiting is allowed at all.
- **Run** · kit workers; host kernels and shaders **[gpu]**; custom kernels over lent tiles **[img]** · a private
  result · fails: trap, timeout, device loss **[gpu]**, cancel. *Silent on:* which thread may run it.
- **Check** · kit · result layout **[img]**, extent **[img]**, finiteness, coverage of every requested tile **[img]**
  · fails: invalid output. *Silent on:* what is checked when the demand names no tiles (passes vacuously).
- **Publish** · editor, commit path · recheck grant generation, occurrence still present with the same pin **[plc]**,
  snapshot still the one the consumer wants, not cancelled, consumer open; then hand over once · fails: stale,
  revoked, cancelled. *Silent on:* checks the host performs inside the hand-off, and a hand-off the host refuses.
- Prose: "pixels or samples"; "a marked stale preview" **[img]**; "a render tile never enters undo" **[img]**.

Count *(arith.)*: 17 marked phrases, 11 of them **[img]**. Neutral core left: snapshot, authority, request
generation, one consumer, declared reads, bounded probes, budgets, private result, finiteness, recheck, once.

## 2. Walk A · protected sentence replacement in WordCraft, sibling inserted meanwhile

Setup: a protected document (`readOnly` with a permission exception). The target sentence lies in paragraph *k*;
its first half is inside the exception, its second half is protected. A plugin session entry (change request)
proposes a replacement. While the guest runs, the user presses Enter in an editable paragraph before *k*.

- **Capture** (editor thread). Native facts to freeze: document identity `Session::document_id`
  (`wordcraft/crates/engine/src/session/query.rs:74`), revision `Session::rev`, "bumped by every change"
  (`…/query.rs:69`, bumped in `…/query.rs:114`), the target as two `Pos` = story, path, offset
  (`wordcraft/crates/doc/src/position.rs:60`), the target text, and the author, because protection depends on who
  edits (`wordcraft/crates/engine/src/cmd/protect.rs:447`). Consumer: this document's one history. **Dummies forced:**
  region/scale/quality/layout; placement occurrence (a session entry on a document has none).
- **Declare.** Reads: text of the range and context. **Write scope:** the range. D04 has no slot for a write scope
  (D13b `document.edit` has an edit scope, `D13b-runtime-permissions.md` §document.edit). **Dummies:** temporal basis,
  stage, edge rule per read.
- **Resolve.** Copy the range text from the frozen snapshot. The table's "which picture, which decode, which stage"
  says nothing here. No probe rounds needed.
- **Admit.** Bounds: input and output length (native `text.insert` caps at 10,000 lines *(src)*,
  `wordcraft/crates/engine/src/cmd/text.rs:27`), guest time within D15's `call.elapsed` 500 ms *(src, D15 §2.6)*.
  Waiting in the turn queue is harmless. **"Shrink tiles" here would mean a partial edit: forbidden.** Device bytes:
  dummy zero. An early refusal is possible: `perm_ranges` (`…/protect.rs:516`) shows the range crosses protected
  text before the guest runs. The table has no place for that eligibility check.
- **Run.** The guest returns {base revision, target range, replacement text}. Private; no host calls needed.
- **Check.** What is needed: a valid string within the bound, an ordered range in one story, paragraph breaks only
  if declared. What the table checks: layout, extent, finiteness, tile coverage. With zero tiles the coverage rule
  is **vacuously true**: the table as written passes any text proposal. *First silent hazard.*
- **Publish.** The user's Enter ran first, through the same `Session::run` (`…/session/run.rs:82`), so `rev` moved
  and paragraph *k* is now at path *k+1*. Recheck: grant generation; same document; revision. If the adapter relied
  on the native position step, `select.range` clamps (`wordcraft/crates/engine/src/cmd/caret.rs:547-550`) and
  `Document::clamp` keeps any path that still exists (`wordcraft/crates/doc/src/document.rs:330-333`): path *k* now
  names the **new sibling**, and the replacement would land there silently. **The native position step is a clamp,
  not a staleness check;** the adapter must compare the frozen revision (or target text) itself. Result: `Conflict`,
  zero history, notice (D15 §2.6). A name search found no general position mapper to rebase with (U1).
- **Publish without the race.** Apply = `Session::run`; a mutating command takes one undo checkpoint
  (`…/run.rs:217-223` → `wordcraft/crates/engine/src/session/history.rs:9-25`). Protection runs twice inside the
  apply: `check_before` (`…/protect.rs:330`, called at `…/run.rs:148`) and, after the handler, `outside_unchanged`
  (`…/protect.rs:445`, at `…/run.rs:266-273`). The protected half changed, so the command becomes `Disabled` and is
  rolled back whole, history included (`…/run.rs:342-365`); the message goes to `status` (`…/run.rs:372`).
  **The decisive eligibility check lives inside the host's hand-off.** D04's "recheck, then hand over once" misses
  that a hand-off itself can refuse.
- **Owner of the final apply:** WordCraft `Session::run`. **User sees on refusal:** "only the editable regions of
  this protected document can change" (`…/run.rs:272`) or the D15 Conflict notice; document unchanged; no undo step;
  no partial edit. Side effect to avoid: an apply built as `select.range` + `text.insert` is two runs and moves the
  user's selection even when the insert is refused (U6).

Where A first breaks: **Capture** (dummy demand and occurrence). First unsafe gap: **Check** (vacuous pass), then
**Publish** (silent on host refusal inside the hand-off; "snapshot still wanted" undefined for text).

## 3. Walk B · one live audio block in SoundCraft, looped playback, sample-rate change

Engine facts *(src)*: engine block `BLOCK` = 512 frames (`plugins-soundcraft/crates/playback/src/lib.rs:46`); one
render is `quantum.clamp(1, BLOCK)` (`plugins-soundcraft/crates/playback/src/callback.rs:675`), shortened to the
loop end, down to 1 frame (`…/callback.rs:686-687`); quantum = ceil(device frames × step), step = session rate /
device rate × speed (`…/callback.rs:431-433`, `:836`), speed clamped 0.1–4 (`…/callback.rs:417`). Device buffers
offered: 32–8192 frames; rates 44.1–192 kHz (`plugins-soundcraft/crates/playback/src/devices.rs:10-12`).

Deadline per device callback = buffer frames / device rate *(arith.)*, in ms:

| Buffer | 44.1 kHz | 48 kHz | 96 kHz | 192 kHz |
|---:|---:|---:|---:|---:|
| 32 | 0.726 | 0.667 | 0.333 | 0.167 |
| 128 | 2.902 | 2.667 | 1.333 | 0.667 |
| 512 | 11.610 | 10.667 | 5.333 | 2.667 |
| 8192 | 185.760 | 170.667 | 85.333 | 42.667 |

That budget is shared by every track and every `render_next` in the callback. Renders per callback =
ceil(frames × step / 512) *(arith.)*: 8192 frames at equal rates and speed 4 → 64 renders. D13b's epoch tick is
1 ms *(src, D13b §1.3)*, longer than any 32-frame callback at 48 kHz or above *(arith.)*: an epoch trap cannot
enforce this deadline.

Rate change path *(src)*: the UI thread runs `Side::prepare`, which forgets every instance and recreates each at
the new rate with `BLOCK` as maximum (`…/callback.rs:1256-1266`, `:1279`), then sends `Cmd::Session(snapshot,
instances)` (`plugins-soundcraft/crates/playback/src/lib.rs:131`). The callback drains with `try_recv`
(`…/callback.rs:284`), swaps in a new engine at the new rate, ships the old plugins to a garbage thread
(`…/callback.rs:332-336`) and adopts the prepared instances (`:337`; `plugins-soundcraft/crates/mix/src/lib.rs:235`).

- **Capture.** Cannot be D04's per-request ticket on the callback. Frozen **at arming**, on the UI thread: package
  digest, grant generation, instance key (track, slot), session rate, max block, channels. Per block, only counters:
  engine generation, position, n frames, loop round. **Dummies:** region/scale/quality/layout; "immutable document
  snapshot" per block (the callback already holds an `Arc<Session>`, `…/callback.rs:346`; cloning per block is
  forbidden work).
- **Declare.** At arming only. Reads: the strip's in-place channels (`&mut [Vec<f32>], frames`,
  `plugins-soundcraft/crates/mix/src/strip.rs:128`); declared latency and tail. No plan call on the callback.
- **Resolve.** At arming: which bus feeds the slot. Per block: the input is already in the buffer. No decode.
- **Admit.** At arming: guest linear memory grown to its declared maximum, worst-case work per frame, max block.
  Per block: a non-blocking yes/no (armed for this engine generation and grant generation). **"Admission can wait"
  on the callback means no samples by the deadline: an underrun for every track, not just this one.** "Shrink
  tiles" maps to nothing; the host already sizes blocks.
- **Run.** Inside `mix.render` on the callback (`…/callback.rs:721`), external instances (`:226`). Only an
  in-process instance can run here synchronously; a runner (D04 §4 option b) needs a non-blocking ring and at least
  one block of added latency (U2).
- **Check.** O(n), no allocation: exactly n frames per channel written, all finite. On failure, the block takes the
  declared fallback. Tile coverage maps to "every frame written".
- **Publish.** Into `pending` (`…/callback.rs:721-723`), then the device. Recheck = two atomic loads (grant
  generation, engine generation). The consumer is the next stage of the mix, not an editor commit path.
- **Stale blocks.** No queue exists today: render is synchronous. Any asynchronous design must tag each result with
  engine generation and position: the old rate's results die with the old engine (`:333-334`); a loop wrap only
  resets the position (`…/callback.rs:676-681`), while `mix.reset()` runs only on Play, Stop, Locate (`:363`, `:371`,
  `:383`), so results computed past the loop end expire at the wrap. A bounded queue holds at most a declared number
  of blocks (proposal: 2 *(est.)*).
- **Underrun.** Nothing in `fill` detects a missed deadline; the device simply glitches. The design: a guest that
  misses its slice gets the declared fallback (dry or silence) for that block, a lock-free miss counter is published
  like meters (`try_lock`, `…/callback.rs:746`), and after a declared count the placement goes `failed`. Never repeat
  the previous block as a "stale preview".
- **Never on the callback:** waiting (blocking lock, channel receive, IPC reply), allocation (including Wasm
  `memory.grow`, instantiation, compilation), host calls into the editor or document, logging. Baseline observed:
  `try_recv`, `try_lock` (`:284`, `:734`, `:746`), retired instances dropped elsewhere (`:396-400`,
  `plugins-soundcraft/crates/mix/src/lib.rs:245-249`, "Does not allocate"). Observed exceptions already on the
  callback: the rate change builds an engine (`:333`, `new_engine` with `Vec::with_capacity` at `:223-225`) and a
  channel-count change allocates (`:341`, `:714`). A plugin design may add none.

Where B first breaks: **Capture** (a per-request ticket cannot be built per block), then **Admit** ("wait" is an
underrun). Five of seven states must move to arming; only Run, Check and Publish run per block.

## 4. Walk C · the control, an EffectCraft raster sample render

1. Capture: comp, time, region, scale, quality; key today lacks grant generation
   (`plugins-effectcraft/crates/ui-egui/src/frames.rs:2154-2155`, D04 §2).
2. Declare and Resolve: frames at a temporal basis and stage, decoded after the plan (D04 §1, D13a).
3. Admit: peak bytes CPU and GPU, cumulative texels; wait for a release, shrink tiles, or refuse (D04 §3).
4. Run and Check: tiles over lent planes; layout, extent, finiteness, every tile covered.
5. Publish: grant, occurrence pin, snapshot, cancel, consumer open, then the viewer gets it once
   (`plugins-effectcraft/crates/engine/src/session/render.rs:9` `Session::render`). Every row of D04 fits.

## 5. The narrower common guarantee, tested and amended

| Clause | Raster (C) | Text edit (A) | Audio block (B) | Amendment |
|---|---|---|---|---|
| Freeze | holds | holds; revision = `rev` + target text | only at arming | at capture, or at arming |
| Bound | holds | holds | at arming; per block yes/no | family units; no wait if forbidden |
| Validate, recheck | holds | host refuses inside hand-off | two atomic loads | atomic hand-off; host checks count |
| End once | holds | holds | per block and per arming | no fresh-looking substitute |

Amended wording, the five lines that become common:

1. **Freeze:** before any guest input exists, fix authority, the one consumer and the revision that consumer will
   accept; a family may fix them once per arming and then carry only an arming generation per unit.
2. **Bound:** every input and all work are bounded in the family's units before use; where the family forbids
   waiting, a request that does not fit is refused or takes its declared fallback, never delayed.
3. **Validate:** the result is checked against its family type, and a check over an empty demand fails.
4. **Hand off:** eligibility is rechecked on the consumer's own path, and the hand-off applies the whole result or
   nothing; a refusal by the host inside it is a terminal outcome, not an error after success.
5. **End once:** every request and every arming ends exactly once, with one reason; failure never yields a result
   that looks fresh.

## 6. Replacement for D04 §1 (paste-ready)

> ## 1. Two kinds of request, one life cycle
>
> A **render request** asks a pure node for output for one consumer. It never touches undo. A **change request**
> lets a session entry propose an edit; a published change is one host transaction and one undo step. Every request
> belongs to exactly one **family** (raster tiles, audio blocks, structured edits) that gives the states below
> their units. A family may run Capture to Admit **once per arming** and Run to Publish **per unit**; the arming
> generation is then part of the revision.
>
> ```text
> capture ─► declare ─► resolve ─► admit ─► run ─► check ─► publish once
>    └──────────┴──────────┴─────────┴────────┴───────┴──► discard
>                  (stale · denied · cancelled · failed · over budget · refused by host)
> ```
>
> - **Capture** · host, on its own thread. The **ticket** fixes authority (package digest, grant generation),
>   request or arming generation, the one consumer, the revision that consumer will accept, and the demand in the
>   family's units. *Ends with:* not hosted, off, denied.
> - **Declare** · kit (guest `plan`, or a cached or static declaration). Every read and every write scope is
>   declared before any input is bound. *Ends with:* undeclared access, bad plan.
> - **Resolve** · host. Each declared read is bound to immutable input at the frozen revision; any probe is
>   bounded and admitted. *Ends with:* unsupported, missing input, probe limit.
> - **Admit** · kit, with the host's limits. Inputs and work are bounded in the family's units before use.
>   Waiting only where the family allows it; reduced scope only where the family allows it and the result says
>   so; never a silent lower quality. *Ends with:* over budget, naming the number needed.
> - **Run** · kit, on a thread the family permits. A private result; no host state changes. *Ends with:* trap,
>   timeout, cancel, lost resource.
> - **Check** · kit. The result has its family's type and is complete by the family's rule. A check over an empty
>   demand fails. *Ends with:* invalid result.
> - **Publish** · host, on the consumer's path. Recheck authority, consumer, revision, not cancelled; then one
>   atomic hand-off of the whole result. A host check inside the hand-off that refuses ends the request.
>   *Ends with:* stale, revoked, cancelled, refused by host.
>
> Every request and every arming ends exactly once with one reason. A discarded request supplies nothing that looks
> fresh: only the family's declared fallback, marked where the consumer can show marks.
>
> | Duty | Raster tiles (EC, FC, PC) | Audio blocks | Structured edits |
> |---|---|---|---|
> | Demand | Region, scale, quality, layout | Frames, channels, rate | Target range, write scope |
> | Revision | Snapshot, sample ids, occurrence pin | Engine gen., position, loop round | Doc id, revision, target |
> | Reads | Basis, stage, edge rule (D13a) | Strip channels; latency, tail | Target text and context |
> | Resolve | Picture, decode, stage; probes | At arming; per block in place | From the frozen snapshot |
> | Admit unit | CPU and device bytes, device work | Memory at arming; work/frame | Input, output length; time |
> | May wait | Yes, for a release (D04 §3) | Never live; offline bounce may | Yes, in the turn queue |
> | Reduce scope | Shrink tiles | Host-sized blocks only | Never |
> | Run thread | Kit workers; lent tiles | Callback, in process | Kit actor or runner |
> | Complete | Layout, extent, finite, all tiles | n frames per channel, finite | Valid text, range, in scope |
> | Hand-off | Editor commit path | Mix, next stage | Editor command run |
> | Deadline | Consumer's (export: none) | Buffer frames / device rate | Turn limit (`call.elapsed`) |
> | Partial | Never published | Declared fallback, counted | Never: whole edit or nothing |
> | On failure | Marked stale preview, export stops | Dry or silence, then `failed` | Unchanged doc, notice |
> | Undo | Never | Never | One step; none on refusal |
>
> EC, FC, PC: EffectCraft, FilmCraft, PhotoCraft. Raster host kernels and shaders keep running host code; guest
> kernels run over lent tiles. Structured-edit protection runs inside the editor's command run.
>
> **Host duties, every family:** own the source truth and its revision counter; route every consumer (D04 §2);
> own the final apply, undo and protection; name the real-time threads and keep waits, allocation and host calls
> off them; show a state per occurrence, evaluation generation and route; check positions and targets itself and
> never retarget silently (a clamp is not a check).
>
> The A3 rules below stand unchanged for the raster family; the four recheck points are its instance of the
> Publish and cache rules.

**Nothing the three primary editors rely on is weakened.** Each r2 phrase has one home:

| D04 r2 phrase | New home |
|---|---|
| Immutable snapshot, digest, grant generation, request generation, one consumer | Common Capture |
| Placement occurrence; parameters read at effect time | Raster Revision ("occurrence pin"); D04 placement states |
| Region, scale, quality, layout | Raster Demand |
| Temporal basis, stage, edge rule; no input before declare | Raster Reads; common Declare |
| Which picture, decode, stage; bounded probe rounds | Raster Resolve; common Resolve |
| Sealed request: graph, dependencies, sample ids, bytes, device work, workers | Raster Admit unit, Revision |
| Wait, shrink tiles, refuse; never silent lower quality | Raster May wait, Reduce scope; common Admit |
| Kit workers, host kernels, lent tiles; trap, timeout, device loss, cancel | Raster Run thread; common Run |
| Layout, extent, finiteness, every tile covered | Raster Complete |
| Recheck grant, occurrence pin, snapshot, cancel, consumer; hand over once | Common Publish + raster Revision |
| Render never in undo; change is one transaction and one undo step | Common prose; Undo row |

Added for all three (stricter, not weaker): declared write scope, failing empty-demand check, host refusal inside
the hand-off as an outcome, "refused by host" as a discard reason.

## 7. Reject list

Each entry: design · rule that rejects it · test.

1. **Dummy tiles to carry an edit through raster Check** · Check: an empty demand fails; one family per request ·
   a text proposal sent with zero tiles through the raster family is refused at Capture; document bytes and history
   length are unchanged.
2. **A simulated document edit per block to carry audio** · render requests never touch undo; audio Undo = never ·
   loop 1,000 blocks *(est. count)* with the entry armed; history length and `Session` revision are unchanged.
3. **A call back into the editor from the audio callback** · Run thread: no host calls on real-time threads · an
   audio entry that imports a host-call or document interface is refused at arming by an import check, before any
   block runs.
4. **Admission that waits on the callback** · May wait: never live · a budget-exhausted fixture makes that block
   take the fallback; the callback returns; the miss counter rises by one.
5. **Repeating the last block as a stale preview** · On failure: dry or silence · a trap forced mid-loop gives
   dry input (or zeros) for that block, never a copy of the previous block.
6. **Retargeting a stale position by clamp** · host duty: a clamp is not a check · capture at revision r, insert
   a sibling before the target, publish: `Conflict`, and the sibling paragraph is unchanged.
7. **Applying the editable half of a protected range** · Partial: never · a half-protected range ends `Disabled`
   with whole rollback and zero undo steps (native, `wordcraft/crates/engine/src/session/run.rs:266-273`).
8. **Any new allocation or wait on the callback for plugins** · host duty: real-time threads · an allocation and
   lock probe on the callback across a looped rate change counts nothing beyond the rate-switch baseline (U4).

## 8. Undecided, and the smallest check

- **U1 Text revision rule.** Exact `rev` equality refuses after any keystroke anywhere; a target-local check needs
  a native mapper. Check: read `record_edit_location` (`wordcraft/crates/engine/src/session/history.rs:38`), which
  maps Find results across undo, and decide whether it can rebase a pending range.
- **U2 Where live guest audio runs.** In-process on the callback vs D04 §4's runner with a ring and at least one
  block of added latency. Check: D10 runner round-trip p99 against 0.667 ms *(arith., 32 frames at 48 kHz)*; owner
  decides if it misses.
- **U3 Fallback per block.** Dry, silence, or latency-aligned dry. Check: read how the mix treats a third-party
  instance that fails `process` (`plugins-soundcraft/crates/mix/src/strip.rs`, not traced here).
- **U4 Rate-switch baseline.** The callback already allocates on a rate or channel change (`callback.rs:333`, `:341`,
  `:714`). Check: owner rules whether that baseline is accepted or moved off the callback first.
- **U5 Loop seam.** Instances are not reset at the wrap (`callback.rs:676-681`). Check: read how `mix.render`
  treats a backwards position jump, to decide whether a guest is told of the seam.
- **U6 Atomic text apply.** `select.range` + `text.insert` is two runs and moves the selection. Check: search the
  command registry for one command taking a range, a base revision and text; if none, it is a WordCraft change.
- **U7 Edge rule meaning.** Marked **[time]** from its D13a context; D13a was not reread here. Check: one read of
  D13a's edge rule definition.
