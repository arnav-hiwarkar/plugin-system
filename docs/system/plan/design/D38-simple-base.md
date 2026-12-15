# D38 · The simplest base that keeps the hard workflows

> **Integrator note (Fable, 15 December 2026).** Task D38 (fresh Fable 5.2 High, Mac), returned 07:50 UTC. A clean-
> sheet base of six ideas, twelve removals and a first-plugin guide. Its counts (8 steps, 8 concepts, Glow in 13
> lines) are the writer's own. Two independent checks have returned since: [R38](R38-simple-base-review.md) finds two
> removals unsafe and two undecided and says the Glow as written hides two colour passes; [AU1](AU1-author-walk.md),
> an unfamiliar author, counts 16 concepts. This is a proposal for [D04](D04-contract.md) revision 3, not a decision.
> Checked on receipt: no private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D38 · plugins-home `572b6c3` (committed chapters), EffectCraft `212e73e0a0af`, FilmCraft
`9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit `7c9c70be34e1` · architecture draft, not reviewed; reading and
arithmetic only. Every checked input matched before reading. Nothing was built or run, and no paper design here
is credited as working. D04 r2 stays the authoritative baseline until both leads vote (QUALITY, "When a shared
decision changes"). Private drafts are cited by their path under `w4/`.

Number labels: **(count)** counted in the cited text, **(arith)** arithmetic on cited numbers, **(est)** my
estimate. The hard workflows are the 18 of D17 (EC1–EC6, FC1–FC6, PC1–PC6). Code blocks are proposed syntax and
compile nowhere.

**Answer.** The base can be six ideas: a pure function of declared inputs, a change, a job, a grant, one
hand-off and a pinned placement. On my inventory, authors go from 56 rows to 26 and host implementers from 43
to 29 (arith on section 1). No hard workflow changes grade, because the 4 unavailable and 7 partial ones (count,
D17 verdict table) break in native code, not in the base. I pick the clean sheet for the author contract and the
life cycle, and keep D04 r2's safety rules under fewer names. The price: over-requests in place of probe rounds,
narrower reuse of saved results, no after-the-fact ancestry of a delivered frame, and a rewrite of the SDK
examples.

## 1. Inventory

Who: every A row is met by an author (U marks rows the user also meets); every H row is built by a host
implementer. When: 1st first plugin, tmp temporal, edit, tool, job, exp expert, upg upgrade. "Needs it" is the
one hard workflow that depends on the row. The last column is the result of the removal trial in section 2:
**cut**, **merge→row**, **host** (kept, never shown to authors) or **keep**.

| # | Concept an author can meet (source) | When | Needs it | Trial result |
|---|---|---|---|---|
| A01 | Package manifest: id, name, description, licence (sdk §3.4) | 1st | PC1 | keep; the template writes it |
| A02 | Entry id as the saved identity (sdk §3.2) | 1st | PC1, PC5 | keep; template writes it, never changes |
| A03 | `Entry` trait with three associated types (sdk §3.3) | 1st | none | cut; the signature declares |
| A04 | Kind names, 28 table rows (count, sdk §5.0) | 1st | FC2 | cut for authors; slot rule H27 |
| A05 | Nine shapes (sdk §5) | 1st | none | cut (merge item M4) |
| A06 | Slot and offer (sdk §1.1) U | 1st | PC1 | keep as `inspect` output only |
| A07 | Extension tokens `Req<..>`, `require` (sdk §3.6) | tmp | FC1 | cut; an input type implies it |
| A08 | Access set type (sdk §3.3) | edit | PC5 | merge→A30, a capability parameter |
| A09 | `Plugin` builder and `export!` (sdk §1.3) | 1st | none | merge→A01, one `plugin!` list |
| A10 | `Params`: types, ranges, units (sdk §4) | 1st | all | keep; units become types |
| A11 | Animation and lane coverage per editor (`w4/D27` §5) U | 1st | EC2 | keep as `inspect` output only |
| A12 | State version, migration, retired ids (sdk §4.5) | upg | PC1 | keep; opt-in when a parameter changes |
| A13 | Layout, alpha, colour model (D03-merge F1-O1) U | 1st | PC4 | keep explicit: named input profile |
| A14 | `plan` step: `PlanCx`, `Graph`, `read`, `output` | 1st | EC4 | merge→A15; the body is the plan |
| A15 | Body: host operations, shader or kernel (R03 §2.10) | 1st | PC4 | keep; three forms |
| A16 | Kernel named by string in two places (R03 §1.1b) | exp | none | cut; pass the function |
| A17 | `Tile`, `TileMut`, `RunCx`, tiling invariance | exp | PC4 | keep: tile and reach |
| A18 | Reach per input | exp | PC4 | merge→A17 |
| A19 | Probe rounds (D04 §1) | exp | PC4 | cut; a declared statistic restores PC4 |
| A20 | Five temporal bases (D13a) | tmp | FC1, EC4 | keep three, named on the port |
| A21 | Stage, one of four per read (D13a) | tmp | EC1 | keep, on the port |
| A22 | Edge, one of three per read (D13a) | tmp | FC1 | keep, on the port, no default |
| A23 | Four clocks in `Clocks` (D13a) | tmp | EC2 | merge→A20; each frame carries its time |
| A24 | Limits: 32 samples, ±10 s, 4 anchors, 256, depth 8 | tmp | EC4 | host; authors see one diagnostic |
| A25 | Second read vocabulary (R03 §1.1b row 21) | tmp | none | cut |
| A26 | Feedback beside temporal (R03 §1.1b row 22) | exp | EC5 | merge→A44, carried state |
| A27 | Binding grammar, slot constraint, profile (D19 §2) | exp | FC2, FC6 | cut; a second registration line |
| A28 | Layer and peer reads, `LayerStage` | exp | EC1 | merge→A21; input bound by a reference |
| A29 | Sound, draw, inference, scene inputs (sdk §5.1.5) | exp | EC5, PC3 | keep as input types; scene withheld |
| A30 | Command and `edit(label, tx)` (sdk §5.10) U | edit | PC5 | keep: a Change and a capability |
| A31 | Snapshot → proposal → commit, `Conflict` | edit | PC5, PC2 | merge→A30 |
| A32 | Panel staging: stage, commit, cancel (sdk §5.12) | tool | EC3 | cut; the host holds a draft Change |
| A33 | View: panel, page, parameter cell (D15 §2.4) | tool | EC3 | keep |
| A34 | `Canvas`, `Gesture`, `GestureTx`, `Marks` (D15 §2.3) | tool | PC2 | keep; samples carry a typed space |
| A35 | Declared handles, cursor, buttons, modes (D15 §2.2) | tool | PC2 | keep, small (`w4/RU1` §8) |
| A36 | Four UI tiers T0–T3 (D15 §2.1) | tool | PC2 | host; authors see declared and code |
| A37 | SessionRecord, Overlay, Handles, ParamEditor, Lane | tool | none | cut (D15 §6.5) |
| A38 | Job: units, checkpoint, cursor, `JobEnd` (sdk §5.14) | job | PC3 | keep; a checkpoint never commits |
| A39 | Sealed choices and adoption (merge item M3) U | job | PC3 | merge→A38, one of three job ends |
| A40 | Launcher entry `.starts_jobs` (R03 §1.1e) | job | none | cut |
| A41 | Four private channels (D19 §2) | edit | PC2 | merge→A42, as State |
| A42 | Data: authored State and derived Result (D22) | job | D22 NF-1 | keep; the two stay distinct |
| A43 | Saved rendition and plan classes (D20 §2) | exp | PC1 | host; one input digest |
| A44 | Audio prepare, process, reset (sdk §5.9) | exp | FC3 | keep as carried state, opt-in |
| A45 | Thirteen permission families (D13b §4.2) U | edit | PC5, FC4 | merge→A30; six, derived |
| A46 | Reason text, Enable, consent, picker grants U | edit | PC5 | keep explicit |
| A47 | Seven placement states (D04 §1) U | 1st | PC1 | host; an author returns `Err` |
| A48 | `needs` table above defaults (sdk §3.4) | exp | PC4 | keep; opt-in, with the numbers |
| A49 | Model pack and operator profile (R03 §1.1e) | job | PC3 | merge→A29 |
| A50 | Provider, Hook and Element shapes (sdk §5.0) | exp | FC4 | keep importer; hook, element reserved |
| A51 | Nine `craft-ext` verbs (tooling §1, D03-fable) | 1st | none | keep five: new dev test pack inspect |
| A52 | Fixture, golden and tile tests (tooling §1) | 1st | all | keep; the template writes them |
| A53 | Dev profile, developer mode, enable (R03 §1.1a row 14) | 1st | none | merge→A46 |
| A54 | SDK, API, registry and wire versions (D19 §6) | upg | PC1 | host; one `inspect` line |
| A55 | Locale file and `t!` (sdk §1.3) | 1st | none | keep; labels default from names |
| A56 | `[licence]`, `[store]`, signature states (sdk §3.4) | exp | none | cut; local packages only (brief) |

| # | Mechanism a host must build (source) | Needs it | Trial result |
|---|---|---|---|
| H01 | Seven-state life cycle with discard (D04 §1) | all | keep as three steps: prepare, run, hand off |
| H02 | Ticket: snapshot, authority, consumer, demand (D04 §1) | A3-O1 | keep |
| H03 | Guest declare before resolve; cached plan (D04 §1) | EC4 | keep only for bodies that pick frames |
| H04 | Probe rounds, each admitted and leased (D04 §1) | none of 18 | cut |
| H05 | Admission and the sealed request (D04 §3) | PC4 | keep as one reservation |
| H06 | Read leases, released at the last reader (D04 §3) | FC1 | merge→H05 |
| H07 | Result check: layout, extent, finite, coverage | PC4 | keep |
| H08 | Publish once, with a recheck (D04 §1) | PC5 | keep: the hand-off |
| H09 | Four eligibility rechecks (D04 §1) | FC5 | merge→H08, plus generations in keys |
| H10 | Consumer table: 31 rows (count, R03 §1.2), 4 dispositions | FC5 | keep as seam binding and a bypass list |
| H11 | State per occurrence × generation × route (D04 §1) | PC1 | keep, live only |
| H12 | Saved `LastIssue` per occurrence and route (D19 §4) | none | cut |
| H13 | `PlacementV1`: 14 fields (count, D19 §2) and a key model | PC1 | keep as a stub (`w4/D27` design L) |
| H14 | `LaneLink` projection in three editors (D19 §2) | EC2 | cut; native lanes |
| H15 | Saved binding map, constraint, profile (D19 §2) | FC2 | cut; store a slot rule name and version |
| H16 | `TemporalHost`: 5 × 4 × 3, six support forms (D13a) | FC1 | keep with three bases and port policy |
| H17 | Picture identity with a content digest (D13a) | L-005 | keep provenance; hash pixels in tests only |
| H18 | Prefix dependency graph for off-time reads (D13a) | EC1 | keep |
| H19 | Observation proof: 7 query forms (count, D20 §5) | PC1 | merge→H20 |
| H20 | Cache keys with pin and grant generation (D04 §2) | L-004 | keep: the input digest |
| H21 | Receipts: 19 type definitions (count, D21 §2) | FC5 | keep as a tag checked at each sink |
| H22 | Drain, member and set records (D21 §2) | L-035 | cut from this base; native export work |
| H23 | `DerivedRecord`: 13 fields, 5 stamps (count, D22 §4.1) | D22 NF-1 | keep small: owner, digest, chunks |
| H24 | Dependence `Chain` and `Causal` (D22 §4.1) | D22 NF-2 | cut from version 1 |
| H25 | Three private stores: 1 MiB, 16 MiB, paged (D19 §2) | PC2 | merge→H23 |
| H26 | Runner process, shared regions, framing (D13b §1–2) | PC4 | keep as a later speed tier |
| H27 | Kind registry, about 60 kinds (R03 §2.8) | FC2 | keep about ten slot rules |
| H28 | Limiter, epoch deadline, watchdog, pool (D13b §3) | PC4 | keep |
| H29 | `Gate::check` and the grant store (D13b §4.1) | PC5 | keep |
| H30 | Thirteen permission families (D13b §4.2) | PC5 | keep six; seven reserved |
| H31 | Package life cycle, install to remove (D13b §5) | PC1 | keep; no store, no signature |
| H32 | Development path through the same gate (D13b §5) | N-dev | keep |
| H33 | Declaration evaluator and host drafts (D15 §2.1) | PC2 | keep, small (`w4/RU1` §8) |
| H34 | Transaction bridge and undo unit (D15 §2.7) | PC5, EC3 | keep: the Change |
| H35 | Job lane: custody, adoption, model host (R03 Â§1.2) | PC3 | keep |
| H36 | Layout negotiation (D03-merge F1-O1) | PC4 | keep as named profiles |
| H37 | Stage, reopen and compare on every save (D19 §4) | L-002 | keep one verified backup |
| H38 | Closure walk: copy, subset, interchange (D19 §5) | FC5 | keep |
| H39 | Canonical JSON, hex floats, base64 payload (D19 §2) | none | cut; stub bytes opaque, lanes native |
| H40 | Queued export snapshot against live revision (D04 §1) | FC5 | keep |
| H41 | `device.texels` visit cap (R03 §3.1 item 8) | FC1 | undecided (section 9) |
| H42 | Tail protocol, 20,000 per side (R03 §3.1 item 7) | none | cut from the base; evidence plan |
| H43 | Native helper tier (R03 §2.10) | none of 18 | cut |

## 2. Removal trials

**Method.** Delete the row, then walk the hardest of the 18 workflows that names it. Three outcomes: nothing
breaks (cut); a named workflow breaks (state the smallest explicit addition); safety or correctness breaks (keep
it in the host, out of author sight). The table lists every trial where something broke.

| Deleted | Walked on, and what broke | Smallest addition, or where it stays |
|---|---|---|
| `plan` step (A14, H03) | EC4: the anchor time is keyed; reads unknown early | A body may pick frames in its window |
| Probe rounds (A19, H04) | PC4: gain needs the maximum of the whole frame | A declared statistic, one host pass |
| `Local` basis (A20) | FC1: a trail on a reversed clip reads wrong frames | `Local` and `Source` stay, on the port |
| Stage (A21) | EC1: raw, masked and effected peer pixels differ | On the port, explicit |
| Edge (A22) | FC1: the first and last two frames change silently | On the port, required |
| Layout (A13) | PC4, PC1: a luminance threshold on CMYK or Lab is wrong | A named input profile in the source |
| Private data (A41, A42) | D22 NF-1: a track must outlive a 12-frame trim | State and Result data, owner and digest |
| Audio state (A44) | FC3: a biquad loses its delay line between blocks | Carried state, an opt-in |
| Declaration tier (A35, H33) | PC2: a press while the guest stalls is not claimed | Five in-pass answers as data |
| Receipts (H21) | FC5: a plane prepared ahead reaches the encoder (L-001) | A tag on each buffer, checked by the sink |
| Consumer table (H10) | FC5: the direct RGBA8 branch skips the stack | Seam binding, bypass list, preflight refusal |
| Picture digest (H17) | EC4: a substituted frame needs an identity (L-005) | Index revision and decoder ordinal |
| Exact pin (H13) | PC1: package B with A's id replaces it silently (L-002) | The stub keeps the digest |
| Route in the state (H11) | PC1: viewer ready, export failed, reads as success | Keep the live tuple, not a saved one |
| Runner (H26) | PC4: speed only; interpreted kernels are slower on macOS | A later speed tier; shaders unaffected |

Nothing broke in the 18 for A03, A05, A07, A16, A25, A27, A32, A37, A40, A56, H04, H12, H14, H15, H24, H39,
H42 and H43, or for three of the four rechecks once keys hold pin and grant generation (H09).

**What each removal costs.**

- No probe rounds: a body that needs bounds and then a histogram inside them over-requests (R03 §2.1). The other
  lead votes to keep bounded probes for adaptive regions (`w4/A6` V7 item 1), so this cut is contested.
- No `plan` step: reads that depend on pixel data cannot be expressed; reads that depend on values still can.
- No key model or binding grammar in the record: an animated placement does not paste between editors
  (`w4/D27` §6), and one algorithm in FilmCraft's transition slot and EffectCraft's stack is two entry ids.
- No saved `LastIssue`: a failure badge returns at the first evaluation after reopen, not before it.
- No observation proof: an edit inside the declared window stops reuse even if the guest never looked there.
- No receipt graph: no after-the-fact ancestry for a delivered frame, only the tag check and route tests.
- No `Chain` or `Causal`: a mid-span roto correction (D22 NF-2) or a simulation edit recomputes the whole span.
- No runner at first, no native helper: custom CPU kernels run interpreted on macOS until the speed tier is
  qualified, and a codec that misses twice native in guarded Wasm has no route (R03 §2.10).
- Seven families reserved: AE088 and PC093 to PC095 stay blocked, as `cases.tsv` grades them today (R03 §2.9).
- Labels from identifiers, no drain records: a package is untranslated until a locale file exists, and a failed
  multi-file publication (L-035) stays a native export defect.

**Merges. Each line is one concept after the merge.**

1. **Input digest** = cache key (H20) + saved-result proof (H19) + record stamp (H23) + receipt seal (H21). One
   digest over every message the kit frames to the guest, with pixels bound by identity (`w4/RD20` §7 rule).
2. **State and Result data** = opaque state, placement data, blobs, author records (A41) + derived record (A42)
   + saved rendition (A43). State is authored and undoable. Result data is derived, stamped and never undone.
3. **Carried state** = feedback (A26) + audio instance state (A44) + D20's stateful class.
4. **Three bases** = `Current` into `Local(0)`; `SourceTime` and `Anchor` into `SourceAt` (`w4/RT13a`).
5. **Three steps** = capture, declare, resolve, admit into prepare; run and check into run; publish into hand-off.
6. **The signature** = access set (A08) + extension set (A07) + families (A45) + `needs.layouts` (A13).
7. **A Change** = command edit (A30) + proposal (A31) + panel staging (A32) + gesture result + job commit (A39).
8. **A slot rule** = kind (A04) + shape (A05) + port binding and constraint (A27).
9. **A reservation** = admission (H05) + leases (H06).
10. **An input bound by a reference** = layer extension, peer port, extra inputs (A28).
11. **Tool verbs** = `validate` into `pack`; `offers` and `check` into `inspect`; `build` into `dev`.

**Counts (arith on the section 1 tables).** Authors: 56 rows before; 26 keep, 12 cut, 13 merged, 5 moved to the
host. Rows marked 1st: 17 before, 10 after. Host: 43 rows before; 29 keep, 9 cut, 4 merged, 1 undecided. The
host shrinks less than the author surface. Of its 29 kept rows, 15 are kept in a smaller form (H01, H03, H05,
H10, H11, H13, H16, H17, H21, H23, H27, H30, H31, H33, H37) and 14 as designed.

## 3. Clean sheet against smallest repair

### 3.1 The clean sheet (C), from nothing

1. **Function.** An entry is a pure function from declared inputs to one typed result: an image, an audio
   block or data. It makes no host calls. Its body is host operations, a shader or a kernel over tiles.
2. **Inputs.** Values (parameters, kept in the editor's own lanes), media (a port with clock, range, edge and
   stage declared on it) and data (State or Result data). The host resolves them and hashes what it sends.
3. **Change.** A session function reads a snapshot and returns one Change. The host commits it once, as one
   undo step, if its targets and grant still hold. Otherwise nothing commits.
4. **Job.** A session function that runs long, off the UI thread, with progress and cancel. It ends in a Change,
   Result data or sealed choices.
5. **Grant.** A capability parameter in a signature is the request. The build derives the list, the user
   approves it at Enable, and one gate in the editor checks at use and at hand-off.
6. **Hand-off.** Every result stays private until the editor hands it to one consumer after rechecking the
   pin, the grant generation, the snapshot and cancellation. A failure is an error, never pixels.

The placement is the editor's own effect instance plus a stub holding the exact pin and State. The host life
cycle is three steps. FOUNDATIONS ("Challenge the common lifecycle") already states them as the narrower common
guarantee: freeze authority and revision, bound inputs and work, validate the result, recheck at hand-off, end
once.

| Step | Renders | Edits and jobs | Live audio (carried state) |
|---|---|---|---|
| Prepare | Snapshot, pin, grant, resolve, digest, reserve | Snapshot and gate | Arm, preallocate, off the callback |
| Run | Operations, shader or kernel; then check the result | Build a Change | One block inside its deadline |
| Hand off | Recheck; give to one consumer with its tag | Validate, commit once | Deliver or flag a bypass; never wait |

### 3.2 The smallest repair (R)

D04 r2 with the changes both leads have already voted or drafted: values in native lanes and a stub
(`w4/D27`), `plan` optional, stage and edge defaulted on ports, the census and four rechecks kept until their
tests pass (`w4/A6` V7), three bases (`w4/RT13a`), six families (D13b §4.2), the smaller declaration tier
(`w4/RU1`), the capture rule of `w4/RD20`, and D21 and D22 as written. The author API stays sdk.md's `Entry`
and kind traits.

### 3.3 Three identical workloads

(a) Glow as one effect. (b) A five-frame custom median at 3840 × 2160, RGBA32F, reach 0. (c) "Shift the selected
layer", with one denied access and one stale target.

| Author effort | R | C |
|---|---|---|
| (a) files edited after scaffolding | 3: source, `Craft.toml`, locale (R03 §1.1a row 1) | 1 |
| (a) non-blank Rust lines | 25 (count, D15 §6.3) | 13, of which 4 typed (count, §4) |
| (a) concepts, R03 method | 14 (count, R03 §1.1a) | 8 (count, §4) |
| (a) choices typed | Kind (two fit a colour effect), layout, slot | None; the profile is visible |
| (b) concepts | 26 (arith: R03's 27 less one vocabulary) | 12 (count, §5) |
| (b) functions written | `plan`, kernel registration, `run` | One kernel and its median |
| (b) decisions per read in code | 5 bases, or 15 as written (R03 §1.1b) | 0; one port declaration |
| (c) concepts | 16 (est, my count of sdk §3.3 and §5.10) | 10 (count, §5) |
| (c) conflict paths written | 0 | 0 |

| Runtime cost on the proposed route | R | C |
|---|---|---|
| (a) guest calls per changed frame | 1 plan call | 1 call of the body |
| (a) host passes; boundary copies when resident | 3 operations; 0 (R10 §2.1) | Same |
| (a) guest pixel loops; host calls per pixel | 0; 0 | 0; 0 |
| (b) guest calls per frame, W workers | 1 plan + W (R03 §4.3) | W |
| (b) planes copied in and out | 5 + 1 = 759.375 MiB (arith, D04 §3) | Same |
| (b) full passes beside the kernel | 5 in, 1 out, 1 check | Same |
| (b) pictures decoded, N sequential frames | N + 4 (`w4/RT13a`, cost table) | Same |
| (b) host calls per pixel | 0 | 0 |
| (c) guest calls; host calls | 1; 2 reads and 1 or 2 writes | 1; 2 reads and 1 Change |
| (c) denied at Enable | Entry not callable | Same |
| (c) grant revoked while running | Refused at the `edit` call | Refused at the read or at commit |
| (c) stale target | Commit refused, 0 undo entries | Same |

C saves one guest call per frame on (b) and nothing else at run time. The (b) copy bill is identical and is the
real cost: 759.375 MiB moved per frame, half of that at RGBA16F. The same median as a shader makes 5 taps per
pixel, 41,472,000 visits (arith: 5 × 8,294,400), under the 268,435,456 cap, with no boundary copy when inputs
are resident (est). Neither design may call the kernel route fast.

| Native change per editor | R | C |
|---|---|---|
| Carrier, format bump, lanes | Stub and native lanes | Same |
| Consumers | 13, 12 and 6 rows, a fixture each (count, R03 §1.2) | Seam binding, bypass list, a fixture per route |
| Rechecks | Four points | Keys and the hand-off |
| Temporal resolver | Three bases | Same |
| Per editor | EC: three lane changes; FC: a runtime, prefixes, the ramp map; PC: static lanes, no frames | Same |
| Saved results | Trace capture and verifier | Digest compare |
| Writers | A receipt at each hand-off (D21 §3) | A tag check at each sink |
| Records | A table of 13-field records | A table of owner, digest and chunks |

**Compatibility with the chapters.** C keeps merge items M1 to M5 and X1, the stub of `w4/D27`, three bases,
the gate, six families and package life cycle of D13b, the session traits of D15 in the smaller form, and the
capture rule of `w4/RD20`. C replaces the D04 §1 state table, D19 §2, D20 §5, D21 §2 and D22 §4.1, and it makes
the author surface of sdk.md §1, §3 and §5 stale (the chapter is 4,764 lines; count). R replaces D19 §2 and the
D13a proposal and leaves sdk.md standing. C is the larger edit.

### 3.4 Against the 18 hard workflows

Neither design changes a grade. The 4 unavailable (EC5, EC6, FC1, PC6) and the 7 partial ones first break at a
native seam or a missing offer (D17), and both designs need the same native work. Three differ in route only:

- **PC4.** C reads the frame maximum as a declared statistic and runs a pointwise kernel in tiles. R needs a
  whole-frame call with two image loans, 253.125 MiB together (D17 PC4). C wins the route, not the output.
- **EC4.** C needs its one remaining guest-before-resolve call here, because the anchor time is a keyed value.
- **FC3.** C's pure function does not cover a live filter. It needs carried state, an opt-in that R has as
  `prepare`, `process` and `reset`. This is the case where the clean sheet loses its own first idea.

C cannot express two things R can: a read set chosen from pixel data in a second round, and reuse of a saved
result after an edit to an input the guest never observed. None of the 18 needs either.

### 3.5 Pick

**C**, for the author contract and the three-step life cycle, built on R's host rules where safety needs them
(ticket, reservation, limits, gate, pin, route-aware state). Reasons: C is one model, not a default tier beside
the old one; it roughly halves the author concepts on (b) and (c); it removes four host mechanisms that exist to
answer paper objections (probe rounds, the observation proof, the receipt graph, the saved issue) while keeping
a cheap check for each hazard; and it costs no pass, copy or grant on the three workloads.

**Evidence that would reverse the pick.**

1. A sample case whose second read set depends on pixels and where over-requesting exceeds the reservation.
2. An interpreted body call above 1 ms median on a signed build (the R03 §6 verdict 7 threshold).
3. A bypass that a receipt catches and that the tag check plus a per-route differential fixture does not.
4. A common artist edit where the conservative digest refuses a reuse that D20's trace would have allowed.
5. A fresh author who fails more often with the section 4 guide than with sdk §1.3 (QUALITY's own test).
6. A stable-toolchain prototype showing that signatures cannot produce the manifest (section 9, item 1).

## 4. First-plugin guide candidate

### 4.1 The guide

**Before you start (setup, once).** Install the tool, then run `craft-ext new glow`. It writes six files:
`Craft.toml` (id `com.example.glow`, name, description, licence), `Cargo.toml`, `rust-toolchain.toml`,
`src/glow.rs`, `tests/glow.rs` and `locales/en.toml`. You edit one of them.

**1. Preview.** Run `craft-ext dev --app effectcraft`. It builds, runs the template tests, stages the build into
the editor's development profile and opens the sample composition with Glow applied. The first time, the editor
asks you to turn the package on. From then on every save updates the preview.

**2. Edit `src/glow.rs`.** Lines marked `+` are the four you write. The template wrote the rest.

```rust
  use craft_plugin::prelude::*;

  #[derive(Params)]
  struct Glow {
+     #[param(default = 24.0, range = 0.0..=200.0)]
+     radius: Px,
  }

  fn glow(source: Image<LinearRgb>, p: &Glow) -> Result<Image<LinearRgb>> {
+     let bright = source.highlights(0.8);
+     Ok(source.add_light(bright.blur(p.radius), 1.0))
  }

  craft_plugin::plugin! {
      effect "glow" => glow;
  }
```

One visible parameter (`radius`), one calculation (the two body lines), one preview action (save). `Px` is a
length: the host scales it to the preview resolution, so a half-size preview blurs by half as many pixels.
`Image<LinearRgb>` is the named input profile: linear-light RGB, premultiplied alpha, float. Change it only if
you mean to; it changes the output.

**3. Inspect the contract.** `craft-ext inspect` prints what the build derived (illustrative). Nothing is typed twice.

```text
com.example.glow/glow   effect   development build
  input   source   Image<LinearRgb>   this frame, before this effect, reach up to 3 × radius
  param   radius   Px 0..200, default 24   keys: EffectCraft yes, FilmCraft yes, PhotoCraft constant
  output  Image<LinearRgb>
  access  none beyond its own input
  runs    EffectCraft layer and adjustment effects · FilmCraft clip effects
          PhotoCraft filter and smart filter on RGB documents (converted to linear light and back)
  cost    3 host operations, 0 guest pixel loops, 1 body call per changed frame   (computed, not measured)
```

**4. If the picture mode does not fit.** On a CMYK document PhotoCraft shows this before any guest code runs:
"Glow can't run here. It needs RGB pixels in linear light and this document is CMYK, 8 bits. Nothing was
changed. Convert a copy to RGB to use it."

**5. Package.** `craft-ext pack` validates, writes `glow-0.1.0.craftplugin` and prints the same contract. A user
installs the file and turns Glow on.

### 4.2 Who supplies what

- **The author writes** four lines: one parameter attribute and field, and two body lines.
- **The template supplies** the identity, the `plugin!` registration, the parameter struct, the profile on the
  signature, default labels and four tests: golden at two scales, tile invariance, determinism, and the CMYK
  refusal with zero guest calls.
- **The kit supplies** the SDK, the three host operations on CPU and device, the runtime and its limits, the
  gate, the digest, the package reader, the fake host for tests and `craft-ext`.
- **The editor must implement** nine things: the carrier (its own effect instance plus the stub); `radius` as a
  native lane; the body call and graph execution in its renderer; pin and generation in its cache keys; the
  hand-off recheck; a state badge on the placement; the profile check and its message; the Enable switch; a
  development channel. These are the same rows R03 §1.2 lists for a first slider. None is removed; four shrink.
- **The user approves** one thing: turning the package on. No permission sheet appears, because the contract
  asks for nothing. The slot shows its standard controls (on or off, reset, presets, keys).

In the development profile a placement is pinned to "development build", follows each staged build and carries
a badge. Such a document is disposable and no release profile will run it (merge item M1). That is how the
preview follows a save without an upgrade step (R03 §3.2 item 7), and it is a visible state, not a hidden one.
The standard controls come from the slot, not from the package. In PhotoCraft the user chooses between a filter,
which saves pixels and needs no plugin later, and a smart filter, which needs the plugin to re-render.

### 4.3 Counts by stage, and R03's recounted

R03 §1.1(a) counts 14 concepts and 11 steps for a ten-parameter colour effect, setup and packaging included.
The split of R03's own lists into stages is mine. The right-hand columns recount the same task under C: ten
parameters are twenty typed lines plus the body.

| Stage | R03 steps | C steps | R03 concepts (its rows) | C concepts |
|---|---|---|---|---|
| Setup | 2: install, new | 2: install, new | 2: rows 1, 2 | 2: package, id |
| Edit and preview loop | 3: edit, locale, dev | 2: dev, edit | 9: rows 3–8, 10–12 | 3: parameters, profile, body |
| Tests | 1: test | 0 more; run on save | 1: row 13 | 1: fixture |
| Enablement and consent | 1: enable | 1: enable, no sheet | 1: row 14 | 1: enable |
| Packaging | 2: pack, validate | 1: pack | 1: row 9 | 1: where it runs |
| Installed use | 2: install, enable | 2: install, enable | 0 | 0 |
| **Total** | **11** | **8** | **14** | **8** |

Removed concepts: the `Entry` trait (3), the kind choice (4), `Inputs = Source` (5), the empty extension set
(10), the empty access set (11) and the builder (12). Removed steps: the locale edit (labels default from names),
`validate` (inside `pack`) and a separate `test` (runs on every save and stays available for CI). Not removed:
the profile (R03 row 8) and Enable (row 14), because hiding them would change output or authority. The Glow
guide has the same eight concepts and four typed lines. Type names in the source: 5 against R03's "about 12"
(count: `Params`, `Px`, `Image`, `LinearRgb`, `Result`). This is a recount on an SDK that does not exist, so it
is not an improvement until a fresh author follows the guide in each editor. Section 1 keeps ten first-path
rows: seven of these concepts plus lane coverage (a report line), tool verbs (steps) and default labels.

## 5. The expert path, same project

Identity, tests, grants and the three steps stay as they are. Each addition is one line in `plugin!` and one new
source file.

```rust
craft_plugin::plugin! {
    effect "glow" => glow;
    effect "smooth" => smooth;
    command "shift" => shift, reason = "Moves the selected layer";
}
```

### 5.1 A five-frame custom algorithm (`src/smooth.rs`)

The author adds the reads, the clock, the edge rule and the computation, and nothing else.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Smooth {
    #[param(default = 0.5, range = 0.0..=1.0)]
    amount: f32,
}

#[derive(Ports)]
struct Around {
    #[port(clock = Source, frames = -2..=2, edge = Repeat)]
    frames: Frames<LinearRgb>,
}

fn smooth(i: &Around, p: &Smooth, out: &mut Tile<LinearRgb>) -> Result<()> {
    out.fill(|x, y| {
        let mut v = [Rgba::ZERO; 5];
        for (slot, frame) in v.iter_mut().zip(i.frames.iter()) {
            *slot = frame.get(x, y);
        }
        i.frames.at(0).get(x, y).lerp(median(&mut v), p.amount)
    });
    Ok(())
}

fn median(v: &mut [Rgba; 5]) -> Rgba {
    Rgba::from_fn(|c| {
        let mut s = v.map(|px| px[c]);
        s.sort_by(f32::total_cmp);
        s[2]
    })
}
```

`frame.get` reads guest memory that the host lent for this tile. It is not a host call. Reach is 0, so tiles
need no border. `Ports` is one of the five derive macros sdk §2 already lists.

| New concept and its opt-in | Diagnostic | Stated cost |
|---|---|---|
| Frames window: `frames = -2..=2` | "PhotoCraft has no frames input; not offered there" | 5 inputs; N + 4 decodes |
| Clock: `clock = Source` or `Local` | "On a reversed clip Source and Local read different frames" | None |
| Edge: `Repeat`, `Transparent`, `Require` | Build error if absent: "say what happens at the ends" | `Require` refuses |
| Kernel: a function that fills a `Tile` | Tile test: "read at x + 3 is outside reach 0" | 6 planes copied; W calls |

No new consent: the frames are the entry's own input at other times. On a speed-ramped FilmCraft clip the
placement shows "Unavailable: speed ramps are not supported for frame reads yet" and export stops (L-008).
Concepts (count): the eight of section 4, plus window, clock, edge and tile, is 12.

### 5.2 An undoable structured edit (`src/shift.rs`)

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Shift {
    #[param(default = 10.0)]
    by: Px,
}

fn shift(doc: &Snapshot, layers: Edit<Layers>, p: &Shift) -> Result<Change> {
    let target = doc.selection().one::<Layer>()?;
    let mut change = layers.change();
    change.translate(target, Offset::x(p.by))?;
    Ok(change)
}
```

| New concept and its opt-in | Diagnostic | Stated cost |
|---|---|---|
| Session function: `command` in `plugin!` | "shift is a command; it runs once per action" | 1 guest call per action |
| Snapshot: a `&Snapshot` parameter | "Select one layer first", from `one` | 2 host reads here |
| Capability: an `Edit<Layers>` parameter | Build error: "translate needs Edit<Layers>" | A consent line at Enable |
| Change: the return value | "The document changed; Shift was not applied" | 1 undo step, or none |
| Reason: `reason = ".."` | Build error when a capability has no reason | One sentence users read |

**New consent, explained.** At Enable the user sees: "Shift wants to change layers in the open document: Moves
the selected layer. It cannot read files, other documents or the network." A pure effect never shows this.

**Denied.** If the user declines, the command is shown disabled with the reason, and the function is not
called. If the grant is revoked while it runs, the commit is refused as `Denied`. In both cases nothing changes.

**Stale target.** The Change names the snapshot revision of everything it touches. If the layer changed or went
away before commit, the host returns `Conflict`, commits nothing, adds no undo entry and tells the user. A
Change is validated whole: if one operation fails, none applies. The template test for a command asserts zero
history entries in both the denied and the stale case. PhotoCraft has the native control for the recheck at
plugins-photocraft/crates/engine-core/src/jobs.rs:2401 (it discards a job result when the document changed).

Concepts (count): package, id, parameters, snapshot, capability, Change, reason and consent, the two refusal
outcomes, fixture, where it runs: 10. The command is offered where the document has layers (EffectCraft,
PhotoCraft). FilmCraft reports "not hosted: this document has clips, not layers".

## 6. Diagnostics and cost

**Ten likely first mistakes.** Each message has a code, a place and a fix (tooling, toolchain rules).

| # | Mistake | Shown | Message |
|---|---|---|---|
| 1 | Parameter without a default | Build | "radius: a `Px` parameter needs `default = ..`" |
| 2 | Plain number where a length is wanted | Build | "blur takes a length. Use `Px`; the host scales it to preview" |
| 3 | Profile the document cannot give | Before run | The CMYK message of section 4.1 step 4 |
| 4 | Kernel reads past its reach | Tile test | "read at x + 3 with reach 0: tile seams would show. Set reach to 3" |
| 5 | NaN or infinite output | Run | "glow produced a non-finite value at (12, 40). Nothing was shown" |
| 6 | Renamed or removed parameter | `dev`, `pack` | "radius is gone, size is new: saved files lose radius. Add `was`" |
| 7 | Clock, file or random call in an effect | Build | "effects are pure. Use the time input or a `Seed` parameter" |
| 8 | Frames window without an edge rule | Build | "say what happens at the clip's first and last frames" |
| 9 | Edit without a capability | Build | "translate needs `Edit<Layers>` in the signature; users are asked once" |
| 10 | More memory than the default | `inspect` | "759 MiB a frame, 128 MiB default: tiled; whole-frame needs `needs`" |

**How an author sees cost.** `craft-ext inspect --cost` prints, per entry and fixture size, what the contract
implies. It is labelled as computed. `dev` adds measured milliseconds on the author's machine beside it.

```text
smooth   UHD RGBA32F   kernel route
  reads     5 frames per output frame; sequential export decodes N + 4 pictures
  copies    5 planes in, 1 out: 759 MiB a frame          a shader body would copy 0 when inputs are resident
  calls     1 per frame per worker, 0 per pixel
  memory    6 planes named: 759 MiB peak before scratch   runs in 135 tiles; default 128 MiB is enough per call
  speed     custom kernel tier: interpreted on macOS until the runner is qualified
```

The 135 tiles and 759.375 MiB are arithmetic on D04 §3 (15 × 9 tiles of 256 pixels; 6 × 126.5625 MiB).

**Plan for a matched native comparison.** A plan earns no release credit (QUALITY, performance packet).

- **Glow.** Control: the same three host operations called by the editor with no plugin path, at equal radius,
  threshold and working format, on a UHD knob edit. Report p50 and p95 with sample counts, passes and copies.
- **Smooth.** Control: the same median as an in-process native function, on five source frames at 32F and 16F,
  in sequence and in scrub. Report time, planes copied and peak bytes, kernel and shader bodies apart.
- **Shift.** Control: the editor's own nudge command. Report commit time, undo entries, the denied and stale cases.

## 7. What simplicity must not remove

Each stays explicit because hiding it would change output, authority, saved meaning or cost.

1. **Input profile** (colour model, alpha, light). Prevents a threshold run on CMYK or doubled premultiplying.
2. **Clock of a frame read.** Prevents the wrong neighbours under reverse, hold or speed change (merge item M2).
3. **Edge rule.** Prevents silently changed first and last frames.
4. **Stage of a peer read.** Prevents missing masks or effects on the other layer (EC1, A2-O1).
5. **Reach.** Prevents tile seams.
6. **Units as types.** Prevents a preview at half size that differs from the final.
7. **Capability, reason and Enable.** Prevents ambient authority, the `load_for_session` defect (D13b §0).
8. **State against Result data.** Prevents an undo that erases analysis, or analysis that goes stale silently.
9. **Carried state as an opt-in.** Prevents a scrubbed frame that differs from the exported one.
10. **An error is never pixels; export stops.** Prevents a plausible wrong final (L-001, L-003).
11. **The exact pin; upgrade is a user action.** Prevents a silent retarget to another build (L-002).
12. **Per-editor differences in `inspect`.** Prevents a keyed value sampled to a constant without notice.
13. **Cost-raising opt-ins** (whole-frame call, `needs`, kernel instead of shader). Prevents hidden slow playback.
14. **One Change, one undo step, all or nothing.** Prevents a partial edit on a stale target.

## 8. Amendments, ranked by value

Each item: replace this, with that; what it makes stale; the test that reconciles them.

1. **D04 §1** two request kinds, seven states and probe rounds → three steps, a guest call before resolve only
   for bodies that pick frames, and declared statistics. Stale: D13a `Need`, D20 §2, D21 `Seal`, D13b plan
   charging, R10 route rows, sdk §5.1.2. Test: QUALITY's worked example, plus EC4's keyed anchor.
2. **D19 §2** `PlacementV1` and its key model → the stub and native lanes of `w4/D27`. Stale: D19 §2, §4, §5;
   D20 §5; D22 §6.2; tasks PS1, PS2. Test: the twelve events of `w4/D27` §3 and one eased key round trip.
3. **sdk §3.3** `Entry`, kinds, builder, access and extension sets → signatures, capability parameters and one
   `plugin!` list. Stale: sdk §1, §3, §5; D15 §6; D22 §6.5; `w4/D27` §5; tooling §1; tasks D09, D28. Test: the
   fresh-author test of QUALITY in three editors.
4. **D20 §5** proof, the D22 stamp and cache keys → one input digest over framed messages. Stale: D20 §2, §4
   to §6, §8; D22 §4.1, §4.4; L-031. Test: the arms of `w4/RD20` §7 (a span trim, a file overwrite and a probe
   change refuse; no change reuses).
5. **D13a** five bases with stage and edge per read → three bases, stage and edge on the port, edge required.
   Stale: the D13a proposal and rules, D17's sketches, D21 `Read`. Test: `w4/RT13a` (reverse splits Local from
   Source; exact and bracket ports differ at one time; one anchor cap per ticket).
6. **D19 private channels and the D22 record** → State and Result data owned by a placement, a source or the
   document. Stale: D22 §4, D19 §2 private values, sdk §4.7. Test: D22 NF-1 to NF-5.
7. **D21 §2** receipts → a tag on each buffer checked at its sink, and a list of qualified routes. Stale: D21 §2
   to §4, task D23, the owners of L-001 and L-035. Test: FC5 with a poisoned prepared plane and an existing
   file, and a revoke between cache hit and writer.
8. **D04 §2** census as contract and four rechecks → seam binding, a bypass list and one differential fixture
   per route. Stale: D04 §2, the D06 to D08 inventories, RH1 to RH3, L-022. Test: the fixture against a native
   effect on every output route, and a revoke barrier.
9. **D15** four tiers → declared attributes, five in-pass answers and a typed space on samples. Stale: D15 §0,
   §2, §6. Test: a press, drag and release with the guest stopped (`w4/RU1` §8).
10. **D04 §4** runner first → the interpreter in process for bodies and session functions, the runner as the
    kernel speed tier. Stale: D13b §1, §2, §7, §9; L-007. Test: signed timing of a body call against 1 ms.
11. **Nine tool verbs** → new, dev, test, pack, inspect. Stale: tooling §1. Test: the section 4 guide, cold.

Amendments 7 and 8 contradict a recorded vote: `w4/A6` V7 item 4 keeps the census and checks until the bypass
and revoke tests pass. They are proposals for after those tests, not before.

## 9. What I could not decide

| # | Open question | Smallest independent check |
|---|---|---|
| 1 | Can signatures produce the manifest on stable Rust (sdk §2)? | A 30-line trait prototype on the kit's toolchain |
| 2 | Is one interpreted body call per changed frame cheap enough? | Time Glow's body, signed build, against 1 ms |
| 3 | How slow is an interpreted kernel; when must the runner arrive? | The D13b experiment; needs the owner's go |
| 4 | Does the conservative digest refuse too often? | Replay one edit session on Smooth; count refusals |
| 5 | Does a tag at the sink catch every bypass a receipt would? | FC5's poisoned plane on three export branches |
| 6 | Do declared statistics replace probes for adaptive regions? | The other lead's adaptive case; over-request bytes |
| 7 | Does carried state fit a live audio deadline? | Trace one 64-sample block; zero allocations |
| 8 | Is the `device.texels` cap the right bound (H41)? | Time a 45-tap and a 49-tap shader |
| 9 | Do EffectCraft's lanes hold every first parameter type? | One independent reading of the property code |
| 10 | Can one function serve a transition slot and an effect stack? | One wipe, reversed once, with a peer layer |

On item 9, `w4/D27` §1.3 says yes with three small changes; that draft is not independently reviewed.

## Checks made at source

Read at the pins, clean worktrees: plugins-effectcraft/crates/effects/src/plugin.rs:706 (`run_slot` returns the
earlier buffer on error at :728 and clears the error kept per plugin id at :730);
plugins-filmcraft/crates/project/src/track.rs:194 (`source_time_at` ignores time remapping keys);
plugins-filmcraft/crates/export/src/pipeline.rs:288 (`frame`, GPU first, then the CPU reference);
plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164 (a missing or failing plugin yields `None`);
plugins-photocraft/crates/engine-core/src/jobs.rs:2401 (stale job results are discarded);
plugins-photocraft/crates/plugins/src/apply.rs:16 (`format_code`). Everything else is cited from the chapters.
I did not census the 300 cases, use the web, or read D06 to D08, D14, D16, D18 or D23.
