# R28 · Independent check of the authoring ladder

> **Integrator note (Fable, 15 December 2026).** Task R28 (Opus 5.5 High, Archbox), returned 07:53 UTC. Blind
> reclassification of 45 cases from [D28](D28-authoring-ladder.md): 36 of 45 basic and 32 of 45 hardest agree; a third
> `plan` case; 30 rows are conditional on a host kernel doing whole-frame work. Verdict: accept three sections, revise
> six. Checked on receipt: no private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in
> the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R28 · committed documents at plugins-home `572b6c3` · draft D28 sha256 `98bcca28b717…`
(full `98bcca28b7174cb2e62daab218c994dee90e08a487a6835ca8956cd971761296`), table sha256 `4e7419791f4d…`, 301 lines ·
independent review; classification from case text only. Nothing ran. Labels: **(C)** a count, **(A)** arithmetic
on stated figures, **(E)** an estimate. AE, PR, PC = After Effects, Premiere Pro and Photoshop cases.

Inputs checked first: the draft checksum matches; the table has 301 lines; the draft pins `946c1c9`, an ancestor of
`572b6c3`, and `cases.tsv` and `D04-contract.md` are byte-identical between the two (no diff). D22, R03 and the new
QUALITY section exist only at `572b6c3`. The table's tier and forcing-feature counts reproduce section 2 exactly (C).

## Verdict per section of D28

- **§0 Inputs and method: accept.** No change.
- **§1 Tier definitions: revise.** Add: a host kernel doing global work (infer, flow, motion vectors, fft,
  pyramid, tone_map) credits a lower tier only if admitted without a whole-frame exception (D04 §3); until then
  the row is *conditional*. State the default stage and reach of a port.
- **§2 All 300 cases: revise.** Apply the highest-entry rule and the one-shot-versus-live rule uniformly; regrade
  the 14 rows of R28 table B; mark 30 rows conditional (R28 §4.3); count PR101 as a basic `plan` case.
- **§3 Program cases, E1 to E6: revise.** E1 moves 4, not 5 (AE047 is already a Node); E2 needs a closed list of
  reductions; E6's cost is not "none".
- **§4 Admission arithmetic: accept.** Every figure recomputed and correct. Add the over-fetch cost of a
  fixed-window Node (R28 §4.3).
- **§5 First-plugin test: revise.** Count test, enablement and packaging as QUALITY and R09a require; list the
  colour, alpha and time facts the three-line recipe leaves unsaid.
- **§6 Effects written twice: revise.** The denoise listings are not equivalent (stage and reach omitted on the
  port); the D04 tracker listing itself has the `Pointwise`-for-a-chain mistake charged only to the ladder.
- **§7 Verdict and amendments: revise.** Accept 4 of 10 amendments as written, revise 6 (R28 §8). The hybrid
  "declared-first D04" stands.
- **§8 Could not judge: accept.** Add host-kernel admission of global work and the default port stage.

## 1. Blind sample against the table

**Method.** Before opening the table I drew 45 cases from `cases.tsv`: the 5th, 25th, 45th, 65th and 85th row of
each app's 100 (15 cases), plus ten per app I judged hardest from the task text (30 cases). I graded each from the
task text with D28 sections 1 and 2 only. Section 2 prints 30 sample placements; none of my 45 ids is among them,
but two of mine have printed analogues (PR033 ~ AE004, PR046 ~ AE038), so those two are not fully blind.

### Table A · the 45 (basic → hardest; R = reducer, P = program, B = blocked)

| Case | Mine | D28 | Match | Case | Mine | D28 | Match |
|---|---|---|---|---|---|---|---|
| AE005 | recipe → P | R → P | b ✗ | AE039 | node → node | recipe → recipe | b ✗ h ✗ |
| AE025 | R → R | R → R | ✓ | AE040 | node → node | node → node | ✓ |
| AE045 | recipe → node | recipe → R | h ✗ | AE041 | node → node | node → node | ✓ |
| AE065 | R → R | R → R | ✓ | AE050 | R → P | node → R | b ✗ h ✗ |
| AE085 | R → R | declared → R | b ✗ | AE053 | R → R | R → R | ✓ |
| PR005 | R → R | R → R | ✓ | PR015 | R → R | R → R | ✓ |
| PR025 | R → R | R → R | ✓ | PR018 | R → R | R → R | ✓ |
| PR045 | R → R | R → R | ✓ | PR033 | R → P | R → P | ✓ |
| PR066 | node → node | node → node | ✓ | PR044 | R → R | R → R | ✓ |
| PR086 | P → P | P → P | ✓ | PR046 | recipe → node | recipe → node | ✓ |
| PC005 | recipe → node | recipe → R | h ✗ | PR049 | node → P | node → P | ✓ |
| PC027 | recipe → node | recipe → node | ✓ | PR075 | R → R | R → R | ✓ |
| PC047 | node → node | node → node | ✓ | PR076 | R → R | R → R | ✓ |
| PC076 | R → R | R → R | ✓ | PR081 | P → P | P → P | ✓ |
| PC107 | R → P | R → R | h ✗ | PR082 | R → P | R → R | h ✗ |
| AE002 | R → P | recipe → P | b ✗ | PC007 | R → R | recipe → R | b ✗ |
| AE011 | R → P | R → R | h ✗ | PC018 | R → R | R → R | ✓ |
| AE017 | node → P | node → node | h ✗ | PC031 | recipe → P | recipe → P | ✓ |
| AE019 | P → P | recipe → R | b ✗ h ✗ | PC034 | R → R | R → R | ✓ |
| AE021 | P → P | P → P | ✓ | PC038 | recipe → P | recipe → R | h ✗ |
| PC074 | R → R | R → R | ✓ | PC102 | R → R | R → R | ✓ |
| PC105 | recipe → B | R → R | b ✗ h ✗ | PC114 | R → P | R → R | h ✗ |
| PC120 | recipe → node | R → R | b ✗ h ✗ | | | | |

**Agreement (C).** Basic 36 of 45 (80.0%); hardest 32 of 45 (71.1%); both workflows 28 of 45; all judgements 68
of 90 (75.6%). Systematic 15: 25 of 30 judgements (83%); hardest 30: 43 of 60 (72%). D28's own overturn rule
("agreement with my basic tier under 80%") sits exactly on its threshold here.

**Direction (C).** Of 22 disagreements the draft is lower than me in 16 and higher in 6. After reading the draft's
notes I concede 8 of mine: AE005 basic (an articulated roto needs a tool), AE045 hardest (a model past
`call.elapsed` is a job), AE011 hardest and AE050 hardest (a derived record or a baked map is a job, not `plan`),
PC005 hardest, PC105 basic, PC120 both (a smart-object replacement is a document edit). **All 14 disagreements I
keep place the case lower in the draft than the case text supports.** The systematic sample keeps 2 of 30
judgements (AE085, PC107); the hard sample keeps 12 of 60. The error is concentrated where it matters most.

### Table B · the 14 kept disagreements, with reasons

- **AE002 basic, recipe → reducer.** "Tracked holdout" is in the task and the note says "track is a job"; §1's
  highest-entry rule makes the basic a reducer.
- **AE085 basic, declared → reducer.** Placing a preset across two layers is an edit; declared "cannot say an
  edit beyond a parameter". The credit rests on a host apply-transition feature nobody cites.
- **AE017 hardest, node → program.** D17 EC5 grades AE017 *unavailable*: it needs `Feedback` (particle history)
  and a scene camera that SDK §3.6 withholds; the note calls the camera a "declared port".
- **AE019 both, recipe/reducer → program.** `raster3d` is not a host kernel in any input I can see, and meshes
  the user imports are file io, not package assets. A missing host primitive at best.
- **AE039 both, recipe → node, conditional.** `motion_vectors` is optical flow, which D04 §3 says "cannot tile"
  and admits only as a multi-pass or checkpointed *plan*.
- **AE050 basic, node → reducer.** The draft's own note: "geodesic reveal as a pure node needs a global solve
  each frame".
- **PC007 basic, recipe → reducer.** `infer(sky mask)` at 16K is as heavy as AE045's upscale, which the draft
  sends to a job. One rule for both.
- **PR082 hardest, reducer → program.** Lossless trimming of long-GOP media is stream codec work with output far
  above one reply; PC077's rule ("large needs staged output") makes it program. "Container byte access" is also
  a missing host primitive.
- **PC038, PC107, PC114 hardest, reducer → program.** PC019 and PC113 grade the live version of an automatic
  analysis as program (E2); these three grade only the one-shot command. Same rule, opposite result.
- **PC105 hardest, reducer → blocked.** The task is a *stock* object; the note says "the cloud catalogue is
  blocked" yet grades the local viewer.

**Estimated effect on headline counts (E).** On ordinary rows the table is close to my reading. On hard rows it
understates: the 43 hardest-program cases become about 48 to 53, and the 30 rows in §4.3 are conditional.

## 2. The 20 basic and 25 hardest blocked cases

- **Network, 16 (C):** AE075 h, AE086 h, AE089, AE091, PR089, PR090, PR091, PR092, PR093, PR095, PR096, PR098,
  PR099, PR100, PC097 h, PC098 h. Policy (L-017 and the owner's scope). Program "cannot say network": no.
- **Device input, 4 (C):** PR008 h, PC093, PC094, PC095. Policy (devices family); the host serves them natively
  today. Program: no.
- **Other policy, 3 (C):** AE088 (bridge to another app), AE098 (process spawn and network), PR097 (local
  service). Program: no.
- **Vendor or hardware, 2 (C):** PR083 (licensed native decoder), PR087 (proprietary codec, hardware encoder).
  Outside supply. A host primitive (host-linked decoder or host encoder) would move them to a pinned stream
  provider; program alone cannot, since it "cannot say native code".

16 + 4 + 3 + 2 = 25 (C); "h" marks the five whose basic workflow is not blocked. **None is blocked by the ladder
itself.** One inconsistency: AE089, AE091, PR083, PR093 and PR099 name a local or partial sub-workflow (local
folder, offline tile pack, settings panel, relink, sketch tool) yet grade basic as blocked, while AE075, AE086,
PC097 and PC098 grade the local sub-workflow as basic. That makes the 20 basic-blocked count conservative by up to
5 (C); it does not flatter the ladder. AE098's "parallel background renders" half is a missing host render queue.

## 3. Is there a third basic workflow that needs `plan`?

Yes, by the draft's own section 1, without extensions:

- **PR101 RE:Vision DEFlicker**, "Remove drifting bands without dimming a fixed stripe". The note says "band-wise
  row statistics … over a fixed frame window". A row statistic is a content statistic, which a Node "cannot say".
  As a direct Node it reads a full row per output pixel: 3,840 taps at UHD, 118.7 times the 32.36 visit cap; with
  a five-frame window 19,200 taps (A). It needs a reduction delivered before the kernel, which is `plan` today and
  E2 only if E2 gains a per-row profile (E2 as written offers `Histogram(256)`).
- **PR061 FxFactory Auto Balancer** is a second, depending on what "basic" means. The task is an *effect* that
  "estimates black and white points across a frame"; on video its basic use is per-frame. The draft's basic
  workflow is a one-shot Analyse command, a different product. Live, it needs E2 or `plan`.
- **PR051 RE:Fill** (content-dependent reach: a hole's size sets how far pull-push must reach) is not `plan` in
  the draft because it assumes "host-tiled pyramid kernels"; without that host primitive it is `plan` or refused.

Checked and not `plan`: AE065 and AE069 (content-dependent size or bounds, but run as commands or host expressions),
AE036/PR043 (zonal means from a mip fit a Node), PR063 (a host binding chooses the third track). **Revised claim:
2 firm, 3 to 4 (E) basic workflows need `plan` on the unextended ladder.** That stays far under the draft's
overturn line of 9 in 60, so the verdict survives; the "only 2" sentence does not.

## 4. Hidden cost in the shorter versions

### 4.1 Counts (C for lines, my recount; E for concepts and choices)

| Effect | Version | Non-blank lines (C) | Concepts | Meaningful choices (E) | Choices left to an unstated default |
|---|---|---:|---:|---:|---|
| Glow | D04 r2 | 24 | 14 (R03) | 13 | none |
| Glow | Recipe | 3 | 7 (R03) | 6 | port stage, edge, threshold metric, alpha |
| Denoise | D04 r2 | 46 | 27 (R03) | 17 | none |
| Denoise | Node | 28 | 11 (R03) | 11 | **stage and reach of `src`** |
| Tracker | D04 r2 + D22 | 72 | about 24 (E) | 25 | none |
| Tracker | Reducer + recipe | 35 (31 + 4) | about 12 (E) | 13 | record read clock and space |

The draft's line counts are right (C). Choices count values that change output, authority, saved meaning or cost
(R09a's rule). The lower tiers halve choices by *defaulting* several, and QUALITY says "keep an explicit choice
when hiding it could change output … or cost". Two of the defaulted choices do (4.2).

### 4.2 What the host must do for the shorter version

- **Glow.** Recipe and `plan` build the same three-kernel graph: highlights, blur, add_light. Same passes, same
  copies. Saved: one guest `plan` call per changed frame (cost unmeasured). No hidden cost.
- **Denoise.** Same five reads and the same copies, 632.81 MiB in and 126.56 MiB out per UHD 32F frame on the
  kernel route (A, draft figures), **if** the port's omitted stage is `Source`, as D04's listing writes. If the
  port defaults to `BeforePlacement`, the host must render the upstream effect stack at four extra times per
  scrubbed frame (C: 4 reads), and the output changes (masks and earlier effects enter the window). D17 FC1 calls
  the two stage choices "a different workflow". The two listings are not equivalent until the default is stated.
- **Tracker.** `.pages("clip", Basis::Source, 16)` lends 16 frames per step: 16 × 126.56 = 2,024.96 MiB at UHD
  32F, 1,012.48 MiB at 16F (A) unless lent lazily. Calls: ⌈240 ÷ 16⌉ = 15 per 240-frame clip against 1 per invalid
  range (A). The D04 listing's page is the whole invalid range, 240 × 126.56 = 30,374.4 MiB if eager (A), so the
  ladder is cheaper in memory as written and dearer in calls; crossing cost is unmeasured (R10).

### 4.3 Where a lower tier costs more than the program tier

- **Fixed-window Nodes over-fetch.** AE041's "window up to two frames each side chosen by an enum" must declare
  the widest window. At the narrow setting it reads 5 frames where `plan` reads 3: +2 planes, 253.13 MiB at 32F
  (126.56 at 16F), and +2N = 16,588,800 visits, +6.2 points of the device cap, per frame (A). R03's keyed echo
  over-fetches up to 30 frames: 30 × 126.56 = 3,796.88 MiB at 32F (A). E1 removes this; without E1 `plan` is
  cheaper. The draft's "no pixel copy is saved" is true; "none is added" is not.
- **Cap-forced splits are design-neutral.** Five-frame 3 × 3 (45N) is refused in both designs. A recipe of two
  Nodes (temporal, then spatial) is 14N = 116,121,600 visits (43.3%) plus one 126.56 MiB intermediate plane (A);
  `plan` with compute passes pays the same. The output is a separable approximation, not the joint filter.
- **Reducer brushes.** R03: up to 64 KiB of state in and out per event. At 240 pen events a second (E) that is
  240 × 128 KiB = 30 MiB/s of copies (A), plus unmeasured snapshot reads for canvas-sampling brushes (PC068, PC074).
- **Conditional placements.** 30 rows (C) sit at recipe or node *only* because a host kernel does global work:
  AE013-015, AE038, AE039, AE041, AE044-046, AE050, AE051, PR046-049, PR051, PR055, PR056, PR101, PC001, PC007,
  PC010, PC011, PC021, PC022, PC026, PC038, PC109, PC110, PC113. D04 §3 admits global work only as a multi-pass or
  checkpointed plan, D28 §0 excludes routes that need a whole-frame exception, and D28 §8 concedes R10 and D14
  disagree on how host kernels are charged. Their tier is a host-kernel promise, not an authoring fact.

## 5. Mistakes that compile and misbehave

The six D04 denoise mistakes, by tier:

- **`LocalFrame(k)` for `SourceOrdinal(k)`.** Impossible only at declared. Easier at Node and recipe (written
  once on the port). Still possible at program, five times.
- **Stages differ among the five reads.** Impossible at Node and recipe (one port, one stage). Program only.
- **`Edge::Transparent` darkens the end frames.** Easier at Node and recipe (once). Possible at every code tier.
- **`src[2]` is not the centre.** Impossible at Node (`src.at(0)` indexes by offset). Program; and it is
  **reintroduced** on the Node → program step (§7).
- **`Reach::None` on a kernel that reads neighbours.** Impossible at recipe (host kernels know their reach).
  At Node only if the tile accessor refuses out-of-reach reads, which nothing specifies.
- **A kernel that is not tiling-invariant.** Impossible at recipe and shader-free Nodes. At a kernel Node only
  loud if `craft-ext test` runs two tile sizes, which nothing specifies.

Tracker: the stepped reducer makes the first four impossible (the host owns ranges, target, key stamps and
checkpoints); a recipe consumer makes the fifth impossible (no author branch on `Stale`); hidden state outside the
cursor stays possible everywhere. **Correction:** D28's D04 listing registers the tracker record as
`Dependence::Pointwise { reach: 1 }`, copied from D22 §6.5 line 68. That is the mistake D28 charges only to the
ladder, so the D04 listing carries 7, three of them present in D22's sample (C). The ladder listing writes bare
`Dependence::Chain`, but D22 §4.1 defines `Chain { anchors: ParamId }`; it does not match D22's type.

**Two mistakes the list misses** (both compile at every tier, both silent):

1. **Threshold meaning changes with the document.** `highlights(src, 0.8)` means one thing on EffectCraft's
   scene-linear 32F, another on an 8-bit sRGB still and nothing defined on Lab or CMYK. The host "converts or
   refuses" a layout; it does not convert a threshold. Same recipe, different glow per editor. R09a lists the
   "threshold metric" as unsaid. No tier prevents it; a typed intensity unit in the grammar would.
2. **A record read on the consumer's clock and space.** In `follow.recipe`, `track.at` is keyed by the tracked
   clip's source time in its layer space. Placed on a second layer that is retimed, offset or scaled, the recipe
   reads the wrong sample and puts the spot in the wrong place. The D04 listing (`Sample::Current`, `to_pixels`)
   has the same class. A record port that must declare basis and space would make it impossible.

A third, for alpha: `multiply(src, ramp(...))` on premultiplied RGBA also scales alpha, so the "spotlight" cuts
the layer out unless `multiply` is defined as RGB-only. The recipe hides which one it is.

## 6. The extensions

- **E1 keyed read set · revise.** Checked AE010, AE036, AE037, AE047, PR043 (C). Adds a range expression and a
  ceiling: a new author choice plus a host admission and cache-key change. AE047's time-offset burst is one
  `SourceAt(t)` at a seeded parameter expression, already a Node, so E1 moves 4. The example
  `radius.map(|r| -r..=r)` is a Rust closure, i.e. guest code; it must be a grammar expression. `max = 8` does not
  say whether it bounds the radius (17 frames, so 1 tap each) or the frame count. AE010's layer list makes port
  ids variable, which touches saved identity (X2).
- **E2 declared reduction · revise.** Checked PR049, PR061, PC019, PC113, plus PR101. Adds `reduce(port, kind)`
  and a named value: a new kind of value for authors, one host pass each. `Histogram(256)` serves PR061 and
  PC019; PC113 needs a log-mean, PR049 moments, PR101 a row profile. A live PR061 needs reductions over a window
  of frames, or the estimate flickers. Make the list closed.
- **E3 feedback and state · revise the cost.** Checked AE002, AE013, AE016, AE049, PR027, PR055: all fit. Adds
  `feedback` and named state, an author concept, and host replay and checkpoints. "Low: already designed" omits
  seek-by-replay and the scene camera D17 EC5 calls withheld; recurrent matting state may exceed a small limit (E).
- **E4 reads keyed by a record · accept, conditional on D22.** Checked AE004, AE005, PR033. AE004 and PR033 fit.
  AE005's timed paint can have more strokes active at one frame than `temporal.anchors` (4) allows (E); above
  that it stays `plan`.
- **E5 recipe as placement data · reject before the freeze.** Checked AE001, AE032, PC008, PC031, PR026. Mostly a
  host and saved-format change: the grammar becomes a document format. The draft defers it; agreed. It is the
  step that would make grammar creep irreversible.
- **E6 step proposals and staged output · revise.** Checked AE083, AE097, PC077, PC080, PC101. A small author
  concept and a host commit-semantics change. PC077, PC080 and PC101 fit. AE083 is a user-authored visual
  program: E6 fixes read-after-write, not the interpreter, so it stays program. AE097 must await a render inside
  a step. A committed step cannot be re-run, which contradicts amendment 1's "re-run on conflict".

**D28-O1, grammar creep.** The stop rule (amendment 10) names a boundary: arithmetic, clocks, parameters, seeded
noise, enum switch, declared reductions, record channels. It does not answer the objection yet. The boundary
already leaks in the draft itself (E1 written as a closure; reductions not enumerated; record reads without
basis or space), and the withdrawal test is "twelve SDK examples rewritten", not the cases that need the grammar.
Change: freeze the grammar as a written closed list with a conformance check: every recipe row in the table and
the 35 no-guest-code hardest rows must compile in it, and any new form must name the cases it moves.

## 7. Growth path: glow from recipe to Node to program

- **Entry identity.** Survives both steps if the author keeps "glow"; M1 saves no tier, which is right.
- **Port id (saved, D19).** Recipe's implicit `src` equals the Node's `.frames("src")`. At the program step it
  **breaks**: D04's `type Inputs = Source` binds `inputs.source`, and no rule maps `src` to `source`.
- **Parameters and saved values.** Survive if id and unit match. The recipe text has no `version`; Rust
  `#[params(version)]` has; each step is a new digest with its `[[migration]]` row anyway.
- **Granted permissions.** Recipe and Node derive them from ports. The program step needs `type Ext =
  Req<Temporal>` and `type Access` by hand; nothing says the derived and declared sets are identical, so
  re-consent or silent widening is possible.
- **Test scaffolding.** Not shown at any tier; R03 counts a "fixture" for the recipe, but no harness is specified.
- **Author code.** Recipe → Node is a rewrite (text to Rust or WGSL). Node → program edits the kernel body
  (`Cx<Params>`, `Frames`, `src.at(0)` become `RunCx<Entry>`, `&[Tile]`, `src[2]`, so mistake 4 returns) and adds
  26 wiring lines for denoise (C).
- **New saved data.** None, unless the Node adopts E3 state.

**Verdict: revise.** One port-id rule across tiers; the program tier reuses the declared ports and may only
refine them; permissions derived the same way at every tier and shown by `craft-ext offers`; tests written
black-box against the entry id so they survive every step.

## 8. The ten amendments to D04

1. **Revise.** Keep, and add: "a Job step that has committed is not re-run; a conflict after it ends the run,
   keeping the committed steps as one undo group or rolling the group back". Decides: AE097.
2. **Accept.** Glow's recipe and the denoise Node need no guest call in Declare.
3. **Revise.** Add "stage and reach are explicit on every port, or default from the basis by a published rule".
   Decides: PR041 and D17 FC1, where the two stages are different workflows.
4. **Revise.** "an evaluated range above its declared ceiling, counted in frames". Decides: AE036.
5. **Revise.** Name the reductions: histogram, moments, min/max and bounds, log-mean, row and column profile,
   over a declared frame window. Decides: PC113, PR101.
6. **Revise.** Report the static bound at the ceiling but refuse at placement only when the smallest setting can
   never fit; report host-kernel global work as "not bounded" until D13f settles it. Decides: AE036 at radius 1,
   AE039.
7. **Accept.** Checked: 268,435,456 ÷ 8,294,400 = 32.36, and 32.36 ÷ 5 = 6.47, so 6 taps (A). Scope it to author
   Nodes until host-kernel charging is settled. Decides: PR041.
8. **Revise.** "adds one surface: the expression grammar" is false. Write: "adds the expression grammar, the port
   forms of E1 to E3 and step results; the author guide carries two declaration vocabularies". Decides: the
   denoise Node, which names `Basis`, `Edge` and `Frames`.
9. **Accept.** Wording only.
10. **Revise.** Withdraw O1 only when the closed grammar compiles every recipe row and the 35 no-guest-code
    hardest rows, with typed intensity units and record ports carrying basis and space. Decides: glow's `0.8`
    and `follow.recipe`.

## 9. The three changes I require

1. **Regrade with stated conditions.** Apply the highest-entry rule and the one-shot-versus-live rule to every
   row; regrade the 14 rows of Table B; mark the 30 global-kernel rows conditional; count PR101 (and PR061 if its
   basic is per-frame) among the `plan` basics, and say "2 firm, 3 to 4 (E)".
2. **Make every hidden choice explicit in the declared tiers.** Stage and reach on each port (or a published
   default), a typed intensity metric, alpha semantics per kernel, basis and space on record reads, E1 as a grammar
   expression with a frame-count ceiling, E2 as a closed reduction list. Then recount the listings as equivalents.
3. **Make the growth path and E6 safe.** One port-id rule across tiers, the program tier built on the same port
   declarations, permissions derived identically, black-box tests by entry id, and E6 commits defined against the
   compare-and-swap re-run.

## 10. What this review could not judge

- Which host kernels exist and how `device.texels` charges them (R10 and D14 differ); I relied on D04 §3.
- Model run times, crossing cost, state sizes for recurrent models, and whether 64 KiB of state serves brushes.
- My hard-case picks are a judgement; a second blind classifier on a random 60 remains the draft's own test.
