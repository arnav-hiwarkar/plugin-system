# R04c · Review of the contract revision 3 candidate

> **Integrator note (Fable, 15 December 2026).** Task R04c (Opus Medium), file written 08:44 UTC. Independent review
> of the [contract candidate](D04-contract-r3.md): not ready for a vote. Coverage is blocked; removals, votes and
> reversal conditions are accepted; everything else needs revision. Five required changes. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R04c · pins confirmed by command before reading: plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`, plugins-craft-extensions `7c9c70be34e1`,
plugins-craft-libs `51a9d4eea55d` · Opus Medium independent review; document and source reading only. I wrote no
part of the candidate. Nothing was built or run. Every listed input was present.

Labels: **(count)** counted by me in the cited text or source, **(arith)** arithmetic on printed inputs, **(est)** my
estimate. A number in a table is a count unless labelled. "The candidate" is D04-contract-r3.md, cited as §n; other
documents by file and section. Read in full or by every section used: the candidate, REC1, R38, AU1, D41, R41,
D13b r3, R13e, D06 r2, D07 r3, D08 r3, D11, R11, D39, R44; by decision, verdict and Glow sections: D40 r2, R40, D42,
R42, D47, D28 r2, A9-1; GAP1's package table for section 7.

## 0. Answer

The candidate is a real simplification: seven author ideas, three legal request forms and a common guarantee of five
clauses. It keeps every protection R38 found unsafe to remove. It is not ready for a vote. Five problems:

- **It is stale against drafts delivered the same day.** Its six sockets are filled by D41, R41, D40 r2, R40, D42,
  R42, D47, D19 r3 and r4, D13b r3 and D44 with R44, which contradict it in at least 14 places (count, sections 3, 9).
- **The Glow is not one picture.** Its listing says the extent grows; D41 says it cannot. It drops D41's coverage
  word and prints one cost line where its own F4 demands one per editor.
- **Reversal condition 1 is met on paper.** Two of the five recheck points (lookup, insertion) have no step, and
  the discard reason "missing" has two homes (section 2).
- **The coverage estimate cannot be repeated.** R44 finds 13 to 23 rows (count) of package 1 expressible, not 70,
  and the 67.5 % multiplier is a sample share GAP1 says not to extrapolate (section 7).
- **The release mapping misplaces two phases.** P0 needs no vote; saved reuse is P5 to P7, not P3; the first
  release cannot offer structured edits (section 4).

## 1. SDK examples

The candidate holds four code listings (count): the Glow (§0), `Port` (§3.1), `ChangeTicket` (§5.1) and the `inspect`
output (§8.3).

### 1.1 Glow (§0)

**Names.** 12 non-blank lines and 4 typed (count). Both confirmed. Defined by the candidate: `SceneLinear` (§8.3),
`upstream.transparent` (§3.1), `Luma709` (§8.2), `Px` (§3.2). Undefined: `highlights`, `blur`, `Gaussian::sigma`,
`add_light`, `Params`, `param`, `effect`, `Result`'s error type (count 8). The candidate hands the first four to
HOPS1. But HOPS1 has delivered (D41), and its Glow uses other names and other semantics: `bright(0.8)` on relative
white, `blur(p.sigma)` with σ as the parameter, and `light(.., 1.0, Halo)` (D41 "Glow, rewritten"). The candidate's
listing is the only one in the run with `highlights`, `add_light` and `radius / 3`.

**Would two engineers get the same pixels?** No. Each item below changes output words, and each is open or
contradicted:

| # | Fact | Candidate | Delivered text | Result if engineers differ |
|---|---|---|---|---|
| 1 | Extent | "extent grows by reach" (§8.3) | "A halo cannot enlarge this placement" (D41) | Glow cropped or not at layer edge |
| 2 | Alpha in clear pixels | PC "zero alpha → transparent" (§8.3) | `Halo`: alpha a+(1−a)b (D41); D39: preserve source alpha | Halo present or absent |
| 3 | Outside value | preset "outside transparent" | D39 "clamp spatial edges"; D41 zero edge (R42 C3) | Border brightness |
| 4 | Threshold measure | `Luma709(0.8)` (§8.2) | D41: straight Y709 ≥ .8 of white | Same only if "straight" is stated |
| 5 | Blur normalisation | silent | R41: "normalize" is ambiguous in D41 | Word differences |
| 6 | Evaluation trees | silent | R41: unpinned for all 26 operations | Rounding per primitive order |
| 7 | Pixel aspect | silent | R41: absent; EC comps carry `pixel_aspect` | Elliptical on 2:1 comps |
| 8 | Preview input | silent | R41: each editor downsamples its own way | Half-res thresholds differ |
| 9 | `radius = 0` | range allows 0.0; σ = 0 | D41 defines σ = 0 | Undefined Gaussian |

**What it hides.** (a) Extent and pixel aspect: no port field carries them, so idea 2's "nothing is implied"
fails on what R41 calls "the one hidden result-affecting fact left". (b) Which parameter `input =` binds; a second
image input is ambiguous. (c) The output port id `out`, a saved identity (§8.1) the source never writes.
(d) Conversions: EC's "linear working space, 0 conversions" checks no primaries or white; FC's line ignores HDR
BT.2020 sequences (2 conversions with proof, or refusal, in D41); PC's "2 conversions" names no proof domain, though
D41 and D08 r3 §8 admit only proven domains and R42 §5 has the check failing on 7.95 % of fractional float pixels.
(e) The refusal on defaults, printed but not visible in source: EC defaults to `Bpc8`, `linearize: false`,
`working_space: None` (`plugins-effectcraft/crates/project/src/settings.rs:257-259`), and PC hands plugins straight
alpha (`plugins-photocraft/crates/plugins/src/apply.rs:12`), so the Glow refuses on both defaults, as §8.3 admits.

### 1.2 `Port` (§3.1)

- Names undefined: `Cut`, `Fit(rule)`, `RefId`, `SignalRef` (a socket). `Record(RefId, basis, space)` keeps the
  revision-2 word "basis" that three selectors retired.
- `precision` is "outputs only" but sits on every port. No extent, coverage, pixel aspect or preview-scale field,
  and all four decide pixels (R41 §§4–5).
- Two implementations agree only when D42 fills `signal`, and R42 lists 7 D42/D41 conflicts (count) still open.

### 1.3 `ChangeTicket` (§5.1)

- Missing: the authority and request generations G1 requires (`policy_generation` covers protection, tracking and
  locks), and the incarnation, selection and review generation that D07 r3 J1 and D44 bind (R44 attempt 9 needs
  incarnation to reject a reopened document).
- `anchors` holds "every value read to decide", known only after Run, yet the ticket is fixed at Freeze (section 2).
- `ops: [Op]` gives no ordering rule. R44 change 3: say whether a later op applies to the base or the candidate.
- `Outcome` has 6 variants (count) and lacks `Cancelled`, `Revoked` and a Run failure, so G5's "one named reason"
  has no name for those endings.

### 1.4 `inspect` (§8.3)

The listing prints one `cost` line, "4 compute passes + 1 check scan", for all three editors. F4 demands "passes and
copies per editor". D41 gives 4 direct and 6 with conversion; R42 C1 adds the scan: 5 and 7. R41 §5's required
rows (extent rectangle, pixel aspect, preview input, sink, downstream clamp) are absent: 5 of 7 rows (count).

### 1.5 First-plugin concepts, recounted

I used AU1's granularity:

| Stage | Concepts | Count |
|---|---|---|
| Setup | package, id, entry name | 3 |
| Edit and preview | parameters, units, signal preset, port preset, operation body and its catalogue, `Result`, purity, development pin, placement eligibility | 9 |
| Tests | fixture or golden, tile and scale invariance | 2 |
| Enable | Enable and the dev-digest rule | 1 |
| Packaging | `inspect` contract, version | 2 |
| Installed use | PC filter or smart filter | 1 |
| **Total** | | **18** |

So 18, against the candidate's 17 (AU1's 16 plus the port preset) and AU1's 16; it matches R41 §5 and D28 r2. The
candidate drops placement eligibility, which R41 added because the Glow refuses on defaults. Coverage (D41's `Halo`)
and extent (R41) are still hidden; made visible, the count is 20 (arith). On R09a's stages its 11 and 9 steps stand.
Its `test --bless` contradicts D28 r2 ("No bless-from-current-output shortcut") and D41.

## 2. Runtime walks

### 2.1 Three requests through the four steps

| Step | Evaluation, Once (Glow preview, EC) | Armed Evaluation (live insert; stroke) | Change, Once (rename) |
|---|---|---|---|
| Freeze: checked | hosted, on, granted, present; ticket with digest, authority gen, revision, demand | once per arming: pinned chain per continuity domain, authority | ticket: base revision, scope, principal, anchors, policy gen |
| Freeze: fails | not hosted, off, denied, missing | same, plus unsupported rate | denied, not hosted |
| Freeze: state on death | ticket in memory only; nothing lost | nothing durable; stream stops | nothing durable |
| Bound: checked | static declaration (0 guest calls, rung 1), bind immutable decode at stage, admit bytes | latency, tail, pre-roll fixed; all memory preallocated (D13b r3: 16 MiB fixed) | projection of snapshot; input bytes, expansion |
| Bound: fails | undeclared read, range, cycle, over budget (may wait) | over budget, unbounded recovery (refuse at arm) | over budget, scope invalid |
| Bound: state on death | reservations in memory, released with the process | same | same |
| Run: checked | trap, timeout, device loss, cancel; layout, extent, finite, coverage | per unit: deadline, trap; carried state advances only on accept | trap, timeout; typed diff inside scope |
| Run: state on death | private planes lost; no cache entry | ring blocks lost; next launch re-arms | private proposal lost |
| Hand off: checked | authority, pin, revision, demand, open consumer, cancel, validity | per unit: bounded lock-free claim against generations | anchors, expected values, protection, authority inside native apply |
| Hand off: fails | stale, revoked, cancelled, refused, ineligible | late, revoked, rate change; aligned dry or silence | Conflict, Denied, RefusedByHost, Empty |
| Hand off: state on death | preview: none. Export: **staged members of a durable set, no rule** | submitted frames are irrevocable; nothing durable | native swap is all or nothing in memory; autosave holds pre- or post-swap |

What can go wrong that the candidate does not cover:
- **Death during a durable hand-off.** G4 hands over "the whole durable set" but never says what an interrupted set
  leaves or who resolves it on relaunch (D11 P5, R11: journal, earlier reader, old-reader fence, L-035). End-once is
  in memory, so a ticket that dies in Hand off ends with no reason at all.
- **Native apply is not all or nothing everywhere.** FC's `one_undo_step` "takes nothing back when part of `f`
  fails" (`plugins-filmcraft/crates/engine/src/lib.rs:1405-1408`); EC's batch rollback bumps the revision
  (`plugins-effectcraft/crates/engine/src/cmd/batch.rs:108`), so a refusal makes every pending ticket conflict.
  The adapter must use `edit_group` or `one_undo_step_or_none` and must not bump on refusal (R44 change 3).
- **Rung 1 has no guest to trap.** Trap, timeout and isolation claims need a rung 2 entry (section 4).

### 2.2 Obligations with two homes or none

| Obligation | Homes under four steps | Source |
|---|---|---|
| Recheck at **lookup** (cache or saved hit) | none: a hit skips Bound and Run; no step names it | §2.2 row 13 "all four"; D13b r3 §1; D08 r3 §3 |
| Recheck at **insertion** into a reusable cache | none: Hand off names the consumer, not the cache | same |
| Recheck at **submission** (before guest dispatch or device submit) | two: admit (Bound) or Run's entry | same |
| Discard reason **missing** | two: Freeze ends with "missing", Bound with "missing input" | §2.1 table |
| Discard reason **cancelled** | two: Run "cancel", Hand off "cancelled" | §2.1 table |
| **Write scope** declared before any read | two: `ChangeTicket.scope` (Freeze) and G2 (Bound) | §5.1, §1.1 |
| **Expected values** read to decide | wrong home: the ticket (Freeze) holds values only Run discovers | §5.1 |
| **Re-admission after a live miss** | two: Bound "once per arming" vs §6 Recover "new continuity generation" | A9-1 Recover; D13b r3 §5 "fresh admitted lineage" |
| **Review generation** at Job adoption | none: not in `ChangeTicket` | §6; D07 r3 J1 |
| **Child ticket** with at most caller rights (`scratch_for`) | none | D08 r3 §3 |
| **Crash resolution** of a staged durable set | none | D11 P5; R11 |

By the candidate's own condition 1 this restores seven states, unless the table gains rows. The fix is cheap. Make
the seven revision-2 names plus the five check points normative gates. Give each gate exactly one discard reason.
Keep the four steps as a grouping.

### 2.3 Limits, isolation and runner against D13b r3

- **Limits agree** with D13b r3 §5 (128 MiB default, whole-frame exception, UHD arithmetic). A rung 1 body runs no
  guest, so D41's declaration bounds carry its admission; the candidate should say so.
- **The live audio deadline disagrees.** The candidate cites 0.167 ms at 32 frames and 192 kHz (§6). D13b r3 §5
  proposes a fixed desktop offer at 48 kHz and 128 frames, with a 2.000 ms worker cutoff, and says "first miss
  closes the lineage… no automatic resume". The candidate's Recover rule (resume under a new continuity generation)
  is A9-1's. The two texts must pick one.
- **Isolation and runner disagree three ways.** The candidate leaves the runner open (§9 "Refused", REC1 row 21).
  D13b r3 §5 proposes lazy runners per placement, partitioned by incarnation and class, with quarantine after 2
  abnormal exits (count). D11 commits P1 to the interpreter in process and has no runner tier at P6. A contract
  that is "topology-neutral" still has to name the interim profile that P1 to P6 test.
- **The permission socket is stale.** D13b r3 exists. Its scopes (selection, placement owner, document) do not match
  the candidate's `Edit<Layers>`, which names an object kind. "Reinstall or pin change requires new consent" also
  conflicts with §7's development-digest rule (section 6, item 4).
- **Name collisions.** D13b r3 uses "Freeze" for track freeze and removes a consent called "Once". Calling step 1
  "Capture", revision 2's name, avoids one clash and keeps every chapter that cites it.

## 3. Hosts

### 3.1 The four steps on each adapter

| Step | EC (D06 r2) | FC (D07 r3) | PC (D08 r3) |
|---|---|---|---|
| Freeze | queue snapshot must add registry state, footage generation, accelerator route (§6) | `Authorized<Command>` admission at `commands.rs:21`, `:35`; `lib.rs:1098` (Admission) | pin resolved at `plugin_cmds.rs:102`, `:168`; `scratch_for` child tickets (§3) |
| Bound | kit step at the effect seam replaces `run_slot` (P3); `stage_at` temporal host (P4) | P2a checked consumers, P1g private raster; Time table selectors | F: bounded bands and halos (§12) |
| Run | interpreter in process (D11); GPU walk blocked (§9) | P1g private raster; P6b live worker at `play_ahead.rs:126` | desktop CPU only (§0) |
| Hand off | consumer rows R1–R29 with the key rule (§3) | W01–W82 writer index, G guards (Outputs) | checked view at `doc/src/lib.rs:882`, destructive boundary (§6), E sinks |
| Change apply | none written (no clone verb, no anchors) | J1 per D44 (P9) | §6 destructive boundary only; "later kinds and jobs stay outside release" (§0) |
| Armed | U14 "SDK operation, host change" | P6a offline, P6b live (P7+) | none |

### 3.2 Adapter statements the candidate makes stale

**EC, D06 r2.**
1. §3 key rule: "each key gains … the activation and grant generation". Under §4.1 and D40 r2 the authority
   generation sits in scope, is compared live and is never hashed. The renderer version belongs only in native D
   (R40 change 3).
2. §4 "Two bases, stated", with `LocalFrame` and `Anchor`. These are revision-1 base names; §3.1 has three selectors.
3. §10 P3 "runner per D13b". §9 leaves the runner open, and D11 picks the interpreter.
4. §7 says "Duplicate allocates new group and parameter UIDs" but names no allocator outside history. §5.1 item 9
   requires one, and R44 attempt 4 shows EC ids rewind on undo.

**FC, D07 r3.**
1. "D47 is in progress"; D47's `Checked<'use, T>` is delivered, so the candidate's SINK1 socket is the stale one.
2. FC-P0 depends on "K-04 exact-digest enablement". §7 keeps approval across new development digests.
3. J1 binds "incarnation, revision, selection, … review generation". `ChangeTicket` lacks three of them (count).
4. Contract decision P4, "D13a must settle who certifies emitted identity". §4.4 states attestation rules but no
   issuer type (R40 §6 `Emitted<T>`).

**PC, D08 r3.**
1. §2 keeps explicit fields in inspect "per D38-simple-base.md §7"; repoint it to §3.2 and §8.3.
2. §2 cites "D19-placement-record-r3.md §§3–6" as settled; the candidate keeps placement revision 3 a socket.
3. §0 "Later kinds and jobs stay outside release" and §6 "Durable Result adoption remains deferred". §1.4 offers
   structured edits, and §5.2 walks PC023, which adopts evaluated pixels as layers.
4. §8, "Admit proven straight path or explicitly conditional associated path". §8.3 prints PC float as plain
   "2 conversions".

### 3.3 Native abilities assumed but found missing by reviews

| Assumption in the candidate | Missing, per | Editors |
|---|---|---|
| Host-owned anchors with stable ids; target-local conflict | R44 §2: no per-scope revision; EC and FC have no selection generation | EC, FC, PC |
| Exact base-revision fallback "until it has them" | R44 §4: revision moves on render-queue status (EC), layer click (PC), playhead selection (FC). Jobs then livelock | EC, PC, FC |
| Refused change leaves the document as it was | `plugins-effectcraft/crates/engine/src/cmd/batch.rs:108` bump; `plugins-filmcraft/crates/engine/src/lib.rs:1405-1408` keeps prefix | EC, FC |
| One undo step, whole | R44 attempt 5: PC undo carries visibility forward when visibility is not undoable | PC |
| Id allocator outside history | R44 attempt 4: EC and FC `next_id` rewinds; PC `NEXT_ID` is process-global (`plugins-photocraft/crates/doc/src/lib.rs:57`) | all |
| Off-time peer stage, decoded picture identity | D06 §0: A2-O1 and D13e fail at the pin | EC |
| Native skip paths become typed failures | `plugins-effectcraft/crates/effects/src/plugin.rs:728`, `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164-169`, `plugins-filmcraft/crates/export/src/pipeline.rs:319` | all |
| Content roots for sources and resources | R40 §0: every native identity is a stamp (size and mtime; FC head and tail) | all |
| "PC RGB 32-bit float, linear" is recognisable | R41 §4: matching a linear ICC profile is undefined | PC |
| Extent is one rectangle per placement | R41 §4: EC layer buffer, FC clip frame, PC `content_bounds` | all |

The candidate says it did not read D06 to D08 (§0 header). Every row above comes from those chapters or their reviews.

## 4. Release gates

**Does P0 still stand?** Yes. X7 drives a native fault-injection effect through every route with no guest code, and
§4.3's three skip paths are what it exists to catch. But §13's "outcome and consumer identity first block P0 route
evidence" ties P0 to the vote; D11 rightly puts the vote at P1's entry, and P0 can use revision 2's reason names.

**Phase exits that change.**

| Phase | Change under the candidate |
|---|---|
| P0 | None to the exit. Remove the block on the vote in §13. Add F6 as X7's written form |
| P1 | The Glow is rung 1: zero guest calls (count). X1a (interpreter in signed EC) and "a trap gives a refusal on every route" need a rung 2 entry in the exit test. Add F1, F4 (EC rows), F7, F12. The §7 dev-digest rule changes K-04 |
| P2 | X14 compares the same digest "against native controls". D41 shows native Glow, blur and threshold differ in all three editors, so X14 must compare against the catalogue reference |
| P3 | The candidate says "saved reuse blocks P3". D11's P3 is durable placements. Saved-result reuse is X6 (P5) and K-16 (P7). F10 and the D19 fixtures belong here |
| P4 | Precision `Exact` by default refuses all 28 PC basic rows (count, R42 §3). The exit must state the user's repair: a 32-bit document or R42's registered finish |
| P5 | F6 and F7 at every writer. The census gate must cover each editor's own route index, not only SINK1 (section 5, row R2) |
| P6 | "First supported subset" is a unary raster effect. §1.4's first-release table must say structured edits are defined but not offered |
| P8 | The structured-edit family lands here (D11 P8; D07 r3 J1 is P9). F3 belongs here |
| P9 | Live armed evaluation (F2), as §13 says. The offline bounce is P7 |

**The twelve fixtures by phase.**

| Fixture | Phase | Note |
|---|---|---|
| F1 missing tile | P1 | guest or host result check |
| F2 late audio block | P9 (live), P7 (bounce parity) | agree the text now |
| F3 stale edit | P8 | needs R44's scope-level fixture: a job lands under an unrelated edit |
| F4 Glow conversions | P1 EC, P2 FC, P4 PC | add R41's extent fixture across editors |
| F5 same-id reinstall | P1 (live), P3 (relaunch), P5 (export) | add R40: reinstall, then Rasterize |
| F6 producer that did not run | P0 native, P5 writers | |
| F7 independent consumers | P1 preview and queue, P5 writer gate | |
| F8 time identity | P7 | |
| F9 write-back | P4 | add R42's soft-edged PC F32 layer |
| F10 duplicate, undo, duplicate | P3 | |
| F11 chained statistic | P7 | global work is not in P0 to P6 |
| F12 growth keeps identity | P1 (static vs plan), P7 (kernel on the runner tier) | |

R11 blocks P1 and P3 to P6 as written. The candidate unblocks none of them.

## 5. The twelve removals

| # | Removal | Strongest reason to keep | Verdict |
|---|---|---|---|
| 1 | Seven states → four steps | Lookup and insertion rechecks and two reasons lose their single home (section 2.2) | **Safe with condition:** normative gate list, one reason per gate |
| 2 | Mandatory `plan` | A static bound can over-fetch on fixed windows (REC1 §4) | Safe with condition: F12 equal ledger on cold and resident routes; picks read State, Result and keys only |
| 3 | Five bases → three selectors | Source ordinal zero differs from Current (D39 R03 vote 2) | Safe with condition: `Exact` or `Bracket` required, anchor cap kept, F8 |
| 4 | Portable key model | Cross-editor paste loses animation | Safe with condition: refuse or bake visibly; referent saved; R19c changes before any durable write |
| 5 | Observation proof → closed profile | S4 stays open: no content-root issuer (R40 §1) | Safe with condition: R40's three changes, not only the five amendments |
| 6 | Saved `LastIssue` | Badge missing after reopen | Safe with condition: every writer and batch preflight re-evaluates |
| 7 | `Entry` trait, kinds, shapes | Slot rules need "pointwise"; one algorithm must not become two ids | Safe with condition: reach 0 marks pointwise; transition port; `input =` names its parameter |
| 8 | Native helper tier | FC4 long-GOP decode, PR084, AE095 | Safe: a scope cut. Tell the owner which rows lose |
| 9 | Seven families reserved | Over-broad `Edit` for proposers | Safe with condition: `Propose` apart (adopted); names map onto D13b r3 scopes |
| 10 | Panel staging, UI tiers, raw streams | Pointer latency is uncosted (REC1 unanswered 2) | Safe with condition: press, drag, release with the guest stopped, and a measured stroke latency |
| 11 | Canonical rules for opaque stub bytes | Stub bytes enter D's `state`; non-canonical bytes refuse valid reuse | Safe with condition: hash raw bytes as written; settle before P3 |
| 12 | Store, signatures, distribution | none against the owner's local-install rule | Safe |

Count: safe 2, safe with condition 10, unsafe 0 (count).

**R38's two unsafe removals are reversed.** The receipt graph stays (§4.1 ancestry, amendment 3, §9 "Refused"), as
D47 also keeps "D40's parent receipts". The census stays (§4.3). One weakness: §4.3 lets census rows be simplified
once F6 and F7 pass "on every route SINK1 lists". SINK1 left 21 FC routes uncovered (count, D07 r3 Outputs), and
R11's sentinel reaches EC 18/23/3, FC 14/24/3, PC 9/22/4 (reached, not reached, unknown; count). Name each editor's
full index (D06 R1–R29, D07 r3 W01–W82, D08 r3 census) and require a second trace that finds nothing new (D06 U16).

## 6. The lead differences

Positions are the candidate's (Fable lead) and D39's (Astra), plus Astra's later drafts where they moved.

**1. Seven states.** *Candidate:* four steps and end-once, with revision-2 names as gates (§2.1). *Astra:* seven
states stay normative; "a spelling change is no proof of equivalence" (D39 conservation check). *Test:* map table
2.2 and D37 walks A and B both ways; every obligation and reason gets exactly one home. *Evidence:* section 2.2 finds
two obligations with no home and three with two. It favours **Astra on what is normative**: gates and reasons.
The candidate's grouping is still useful as prose.

**2. Family.** *Candidate:* a family is a medium; schedule and result are core axes. *Astra:* a family names medium
and schedule together ("Raster tiles, pull evaluation"). *Test:* classify the D36c gesture and the D36e progressive
render, then count core edits (REC1 row 3). *Evidence:* not run. The candidate's Armed rules (§6) use audio words
(loop round, latency, tail, pre-roll) that a stroke lacks, and D13b r3 fixes audio-only limits: a slight lean to
Astra. **No decision on evidence.**

**3. Rung 1 form.** *Candidate:* one language; the build traces an operations body into static data. *Astra (D39):*
recipe data in a small grammar. *Test:* F12, blind classification of a random 60, a fresh author, a toolchain
prototype. *Evidence:* Astra's own later drafts write the Glow in Rust, and "the function builds a closed recipe at
packaging" (D41; also D28 r2). R41's blind recount agrees with D41's classes on 27 of 30 (count). This favours
**the candidate's form**, conditional on the prototype that no one has built.

**4. Dev-build digests.** *Candidate:* a new digest keeps approval while it asks for no new access (§7). *Astra:* "a
new digest is reviewed separately from Preview" (D39 Glow). *Test:* a rebuild that adds one access. *Evidence:* D13b
r3 ("pin change requires new consent"), D07 r3 (K-04 exact-digest enablement) and R38 S1 (a dev pin that follows
each build accepts a same-id swap) favour **Astra** for anything that survives the session. The candidate's rule is
safe only inside D11's disposable dev profile, and only if each staged digest bumps the authority generation.

**5. Chained reductions.** *Candidate:* a host-side chain of at most 3 (count) closed reductions, with rounds as an
opt-in. *Astra:* declared reductions, plus bounded rounds for explicit programs only. *Test:* F11. *Evidence:* the
bytes equal three rounds (284.765625 MiB, arith, R38 §4). But "histogram → threshold box" needs a value step (a
percentile, then a threshold) outside the closed list, so the chain hides an expression grammar; PC015 needs a skin
mask, a raster operation. **The evidence favours neither**; with rounds kept, the chain is a second mechanism.

**6. The `Working` class.** *Candidate:* flagged for the owner; offer only after D42 names it. *Astra:* "Reject CMYK,
Lab and any unqualified RGB mapping." *Test:* the same `highlights` on EC Bpc32 linear, PC 8-bit sRGB and CMYK
(REC1 row 31). *Evidence:* R42 §3 counts 151 of 300 cases (count) refused at defaults, including all 28 PC basic
rows. R41 holds "never assume sRGB" for EC unmanaged. R42 change 2 offers a third way: host-registered integer
finishes, chosen visibly per placement. This favours **Astra plus R42**: no `Working` class, a registered finish
for PC integer documents, and a one-step "use a managed float composition" repair in EC.

## 7. Honest coverage

The candidate's arithmetic is right (70 + 24 = 94; 94 × 0.675 = 63.45; arith). Its inputs are not:

- **Package 1 is not "expressible as written".** §10 leaves "per-app verbs to D06–D08". R44 §5: 75 rank-1 rows,
  53 after GAP1's deferral screen, 23 covered by offered verbs, 13 of D44's 19 claims surviving (count). Jobs there
  livelock under the whole-revision fallback §5.1 keeps for hosts without anchors (R44 §4).
- **The 67.5 % share is the wrong factor.** It is a first-obstacle share in a 40-row EC and FC sample (count); GAP1
  says "Do not extrapolate these proportions to targets or PC", and package 1 is 35 of 75 PC rows (count). Packages
  are already sorted by first intervention, so applying the share again counts that sort twice.
- **Package 3 is unreviewed.** It rests on D46 (peer binding owner in D07 r3 and D13b r3) and on EC host changes
  U1, U5 and U6 that fail at the pin (D06 §12).

Restated: an interface is named for 13 to 47 gap rows (arith: R44's 13 surviving claims; up to 23 covered plus all
24 of package 3, unchecked). Reversal condition 9 (fewer than 30 rows) is already in reach.

**Tell the owner:** "Revision 3 names an interface for perhaps 13 to 47 of 406 gap rows (estimate); no row becomes
a working route until its editor chapter is rewritten and checked, and 0 capabilities work today."

## 8. Simplicity

**Yes, one page is enough**, if the page is for the author and the host contract lives elsewhere. Family, ticket,
gates and the validity digest are host words that an author never writes.

1. Your plugin is a function: it receives only the inputs it declares and returns a picture, a block of sound or a
   proposed edit, and it can reach nothing else.
2. Each input and output names what it carries and where it comes from through a named preset, and `craft-ext
   inspect` prints what that means, and what each editor converts or refuses.
3. The editor asks for a result once, or prepares your function once and calls it per block for live sound; an
   edit you return is applied whole, as one undo step, or not at all.
4. Any other access, such as editing layers or reading a file, is a typed parameter like `Edit<Layers>`, approved
   by the user when they turn your plugin on and checked by the editor on every use.
5. Nothing you produce is shown, saved or exported until the editor has checked it, and a failure appears as a named
   refusal, never as a wrong picture.

**What could still be removed.** Chained reductions, until F11 shows rounds or a weighted statistic cannot do the
job. The `Working` class: do not add it. `Record(RefId, basis, space)` until D22 is rewritten to A8-3. `Fit(rule)`
for peers until a peer case needs it. An open `Bracket(method)` set: one named interpolation suffices at first.
"Family" and "Pin and data" from the author's seven ideas: authors never act on them, so five ideas remain.

## 9. Verdicts

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| §0 One page | Revise | Glow and promises per D41: names, `Halo`, no growth, `sigma`; idea 2 "nothing implied" needs `input` to name its parameter and an output port id |
| §1 Guarantee and families | Revise | G4 adds durable-set crash resolution. §1.4 says structured edits are not offered before P8. Armed rules state which words are audio-only |
| §2 Requests | Revise | Make the step table normative gates: five check points and every r2 reason, one home each (section 2.2) |
| §3 Ports | Revise | Add extent and pixel aspect to port or preset. Drop "basis". Price `Exact` by default with R42's refusal count |
| §4 Validity | Revise | Adopt D40 r2's 7-field guest and 16-field native D. Add R40's `Emitted<T>` and content-root issuer. Replace SINK1 with D47 `Checked`. Name the full route indexes in the census gate |
| §5 Change | Revise | R44 changes 1 and 3: scope-level freshness with no whole-revision fallback for Jobs, op ordering, no bump on refusal. Ticket gains authority, incarnation, review generation. Outcome gains Cancelled, Revoked, Failed |
| §6 Jobs and carried state | Revise | Settle Recover against D13b r3's "fresh admitted lineage" and its 48 kHz offer |
| §7 Grants | Revise | Dev-digest rule only inside the disposable dev profile, with a bump per digest. Capabilities map onto D13b r3 scopes. Socket renamed to D13b r3 |
| §8 Authoring | Revise | Count 18, or 20 with coverage and extent. Drop `--bless` for independent reference goldens. Per-editor cost, extent, PAR and preview rows in `inspect` |
| §9 Removals | Accept with conditions | Section 5 |
| §10 Coverage | **Block** | Replace with R44's row checks and an unreviewed package 3 range; drop the 67.5 % factor |
| §11 Decisions and votes | Accept | Row 16 and row 31 notes as in section 6 |
| §12 Fixtures | Revise | Add the job-under-unrelated-edit, refusal-leaves-revision, reinstall-then-Rasterize, extent-across-editors and soft-edged PC F32 fixtures |
| §13 Trickle-down | Revise | Phase mapping per section 4. P0 is not blocked by the vote |
| §14 Reversal conditions | Accept | Condition 1 is triggered until §2 is fixed; condition 9 is close |

**Five changes required before a two-lead vote.**

1. **One home per obligation.** Turn §2.1 into a normative gate table. It covers dispatch, lookup, insertion,
   submission and hand-off, every revision-2 reason, armed re-admission after a miss, child tickets and Job review
   generation. Complete `ChangeTicket` and `Outcome` to match G1 and G5.
2. **Rebase the Glow and `inspect` on D41, R41 and R42.** Use the same operation names and semantics, a fixed extent,
   the `Halo` coverage word and per-editor cost and conversion lines that include the scan. Add extent, pixel aspect
   and preview input rows, and the PC proof domain. Use independent goldens, not `--bless`. Recount concepts at 18
   to 20.
3. **Replace sockets with the delivered drafts and reconcile with them.** That means D40 r2 with R40, D47, D42 with
   R42, D19 r3 and r4, D44 with R44's scope-level freshness, and D13b r3. Align the dev-digest rule or carve it out,
   and state the interim runtime that P1 to P6 test (D11: interpreter in process).
4. **Restate coverage** from R44's per-row checks and an explicit package 3 range, without the 67.5 % multiplier.
   Revisit reversal condition 9.
5. **Fix the release mapping.** P0 proceeds without the vote. The first release offers raster Once × Evaluation
   only, with Change at P8 and Armed live at P9. P1's exit includes a rung 2 guest entry. X14 compares against the
   catalogue reference. Each fixture has a phase.

**Questions only an installed-editor experiment can settle.**
- Does one rung 1 Glow give equal words in EC Bpc32 linear, FC Rec.709 linear and a linear-tagged PC F32 document,
  and on which rectangle in each (X14 plus R41's extent fixture)?
- Under X7, which routes still pass the earlier buffer after the three skip paths become typed failures?
- How often does each editor's revision move in ordinary work (R44 §4), and can a two-minute Job land?
- What does PC undo do to a two-layer change with the visibility preference off?
- Interpreter and kernel timing in a signed EC (X1a); stroke latency; a live insert's 2.000 ms cutoff at 48 kHz.
- What share of real PC documents refuse at default depth and alpha, and how long does the artist's repair take?
- Same-id reinstall, then Rasterize or Convert to Layers, with warm and cold caches (R40).
