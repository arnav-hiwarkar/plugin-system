# REC1 · Decision table for contract revision 3

> **Integrator note (Fable, 15 December 2026).** Task REC1, returned by 08:12 UTC. A table of 31 questions for
> contract revision 3 across the inputs: 10 agreed, 20 in conflict, 1 unanswered. It records positions; it decides
> nothing. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task REC1 · Opus Medium independent reconciliation; reading only. Baseline: D04 revision 2 and
R03 at plugins-home `design/three-editor/medium-ed2af48` (committed, read with `git show`). Proposals read in full:
D38-simple-base, D39-astra-r3-position (sha256 prefix f79d417e1f5f, checked), D37-common-life-cycle,
R36-probes-vs-foundation, D35-common-foundation with R35-foundation-review, D28-authoring-ladder with R28-ladder-review.
Supporting files read in part: D13a-temporal-r2, R08b, R06b, R20-capture-review, R09a-first-plugin-recount. Nothing was
built or run. No winner is recommended. Quotes are at most 25 words; `…` marks an omission inside a quote. A review
(R35, R28) is cited beside its draft but is never counted as the draft's position.

Status words: **Agree** (no proposal argues against; count of explicit supporters given), **Conflict** (two or more
explicit positions that cannot both be written), **Unanswered** (raised, not answered). "silent" means the proposal
takes no position on that question.

## 1. Decision table

Columns D38 to D28 hold each proposal's position. Sections are the proposal's own (§, item, merge or vote number).

| # | Question | D38 | D39 | D37 | R36 | D35 (+R35) | D28 (+R28) | Status | At stake | Cheapest settling test | Chapters that change either way |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Life cycle: how many steps, which common | "The host life cycle is three steps" (prepare, run, hand off) §3.1 | Seven states kept; common clauses Capture, Declare and resolve, Admit and run, Check and publish, Settle §1 | Seven states; five common clauses; "Capture to Admit once per arming" §5–6 | "One life cycle with D37's five clauses" §3 | "Unchanged and already neutral: D04's seven states" §7 | Ladder "lives inside D04's seven-state ticket" §7 | Conflict (D38 vs five) | Whether Declare, Resolve, Admit stay separate failure points with their own discard reasons | Map D39's 20-row conservation table and D37 walks A and B onto three steps; every r2 obligation needs one home | D04 §1, D13a `Need`, D20 §2, D21 `Seal`, D13b plan charging, sdk §5.1.2 |
| 2 | Request kinds | Function, Change, Job are three of six base ideas; carried state opt-in (Answer, §3.1) | "Two kinds by consequence, evaluation and change. Two evaluation schedules, pull and prepared stream" | Render request and change request §6 | "Schedule: Once \| Armed" × "Result: Evaluation \| Change" §3 | Evaluation request "on schedule `Pull` … or `Stream`" §7 item 10 | Reducer change; "a Job is the same function in steps" §7 am. 8 | Conflict (Job as a base idea, D38) | Whether a Job has its own life cycle and permission path | D39 F2 with independent consumers and a reset: split a kind only if settlement cannot be represented | D04 §1, D15, sdk §5.14 |
| 3 | What a family is; which at first release | silent (per-kind columns renders · edits and jobs · live audio, §3.1) | "Raster tiles, pull evaluation", "Audio blocks, prepared evaluation", "Structured edits, change" §1 | "raster tiles, audio blocks, structured edits" §6 | Duties belong "to the schedule-and-result pair, not to a medium" §3 | Duties sit in profiles: `key.stream@1` carries "causal state; latency, tail"; five profiles at release §1 | silent | Conflict | Whether a new host (gesture, progressive render) is a core edit or a new pair; where deadlines live | Classify D36c gesture and D36e progressive render under each axis; count core edits needed | D04 §1, D35 §1 and §3, D24, D32, D36a |
| 4 | Probe rounds against a declared statistic | Probes cut; "a declared statistic restores PC4" (A19) | "Only explicit programs can request bounded probe rounds" (D28 vote 5) | Resolve: "any probe is bounded and admitted" §6 | silent | silent | Probes program-tier only; E2 `Histogram(256)` §3, §7 | Conflict (D38 vs D39, D37, D28) | Adaptive region needing bounds then a histogram; whether a program tier exists at all | D38 §9 item 6: over-request bytes on the adaptive case; R28 PR101 row profile at UHD | D04 §1 Resolve, D20 probe channel, sdk §5.1.2, limits |
| 5 | `plan` as a step | Guest call before resolve only where "A body may pick frames in its window" §2 | "Static evaluation against frozen parameters by default, optional exported plan" (D28 vote 2) | Declare: "guest `plan`, or a cached or static declaration" §6 | silent | silent | "Declare runs guest code only for an entry that exports `plan`" am. 1 | Agree (4) | One guest call per frame; when the host knows reads | D39 F4 and F5: static Glow and TemporalGlow against explicit plan, equal graph, reads and cost trace | D04 §1 and §5, sdk, D13b |
| 6 | Read bases: five or three | Three, wire included: "five bases … → three bases" §8 am. 5 | Three on ports; "Preserve all five wire bases and quotas" (R03 vote 2) | silent | silent | "five bases included" as `key.timeline@1` §7 item 9 | "The wire keeps all five; the author sees three on a port" §7 | Conflict (wire) | Source(0) against Current; anchor quota; exactness | RT13a: reversed held clip splits Local and Source; exact and bracket ports at one time; one anchor cap per ticket | D13a, D21 `Read`, D17 sketches |
| 7 | Stage, edge, reach | On the port; edge "no default", build error if absent (A22, §5.1) | "specify stage and edge once per port and make exactness visible" | silent | silent | On the port in Grain: `stage = BeforePlacement, edge = Transparent, reach = 0` §4.1 | Port declares "basis, range, stage, edge and reach" am. 3; R28: denoise omits stage | Agree on per port (4); default open | A defaulted stage changes output (R28: four extra stack renders) | R35 asymmetric border texel, Transparent against Clamp, per sink; R28 denoise stage default | D13a, sdk, D28 listings |
| 8 | Validity proof | "One digest over every message the kit frames to the guest"; observation proof cut §2 | Guest-absent delivery only, closed profile, per-sample message digest; "Do not tax ordinary preview" (R20 vote) | silent | silent | Saved rendition used "only if the rendition's input digest and quality verify" §5; R35 adds binding digest to D22 stamp | silent | Conflict | Reuse after an edit the guest never saw; hashing cost on every preview; durable capture format | R20 §7 arms (span trim, file overwrite, font, run argument, pooled order) refuse; D38 §9 item 4 refusal count | D20, D21, D22 §4.1, L-031, D04 cache keys |
| 9 | Receipts: graph or sink tag | "a tag on each buffer checked at its sink" §8 am. 7 | "require a positive list and branch-specific receipts" (R03 vote 4, reject) | silent | Receipt frame is core "with no seam observed anywhere" §7 | Receipt frame in core §1; "a receipt per write" W8 | silent | Conflict | After-the-fact ancestry of a delivered frame | FC5 poisoned prepared plane on three export branches, plus revoke between cache hit and writer (D38 §9 item 5, D39 F6) | D21 §2–4, D23, D04 §2, L-001, L-035 |
| 10 | Consumer census and four rechecks in r3 | Kept "until their tests pass"; replacement is "for after those tests" §3.2, §8 | "Reject replacing checks and the census with native parity" | Four recheck points stand for raster §6 | Add rows (clipboard, macro, MCP …) and a substitute disposition 8a item 10 | Four rechecks "Unchanged"; "Every consumer of a result" §7 | "Unchanged … the consumer table" §7 | Agree (5, D38 deferring) | Bypass routes; revoke races | D39 F6: shared preview and queued export, revoke at each gate | D04 §2, D06–D08 |
| 11 | Saved placement | Effect instance plus "a stub holding the exact pin and State"; binding map cut (H15) | "Keep native lanes plus stub … No change to the D19 r2 wire grammar" | silent | silent | Native lanes §7 item 6 plus saved `shape: BoundShape` §7 item 1 | "the tier must not be saved in it"; port ids saved §7 | Conflict (what else is saved) | Durable bytes | D39 F7: preference reversal, removed conversion, copied stack, absent-package lane | D19 §2, §4, §5; D22 §6.2 |
| 12 | Private state against result data; key space | "State is authored and undoable. Result data is derived, stamped and never undone." merge 2 | "D22 uses a versioned key space with typed points and extents" (D35 vote 2) | silent | "`KeySpace` → `ProfileRef`" 8a item 2 | Closed `KeySpace = Still \| Time \| Stream \| Flow` §7 item 2 | E4 reads keyed by a record, needs D22 §3 | Conflict (closed or open key space) | A new key domain as a core major | AniCraft held drawing: previous exposure against previous drawing keyed in each form | D22 §4, D19, sdk §4.7 |
| 13 | Profiles and negotiation | Named input profile on the signature (`Image<LinearRgb>`); negotiation "keep as named profiles" (H36) | One registered complete result contract; "Per-port greedy choice fails" (D35 vote 6) | silent | Profiles "kept to data"; Shape from function types §3 | Three axes, 14 names; first offered Shape per port §3 rule 3; R35: solve jointly | "the host derives layouts from the kernels the recipe names" §5 | Conflict | Wrong binding of linked ports; silent conversion | D39 B/B case (input prefers A then B, output B only, equal signals) and R35 U8 round trip | D35 §3, D19, D16, kinds |
| 14 | Authoring ladder, declared-first entry | Rust signatures, three body forms, one `plugin!` list; "C is one model" §3.5 | "Adopt declared-first … Reopen the vote on the blind classification test" | silent | "parameters and one function over tiles" §3 | Shape written in `#[port(…)]` by hand §4.1 | Declared < recipe < node < reducer < program §1 | Conflict (recipe data vs one code model) | Two vocabularies in one guide; grammar creep | Blind classifier on a random 60 (D28 §7); fresh-author test in three editors (D38 §9 item 5) | sdk §1, §3, §5; tooling §1; D15 §6; D09 |
| 15 | Permissions: families, approval | Six, derived from capability parameters; "the user approves it at Enable" §3.1 | "Six active families … retain exact operation scopes, split directions" (R03 vote 9) | silent | "profile-scoped reads (text scopes, opt-in layers, sensitive fields)" 8a item 9 | Families listed in `Requirement`; S in 21 of 22 columns §2–3 | Derived from ports; "consent is asked at enable" §4 | Conflict (granularity) | Over-broad reads on text and location data | WordCraft text-scope read and LightCraft location field against six families | D13b §4, permissions, D15 |
| 16 | Development loop and digest review | Dev placement "follows each staged build and carries a badge" §4.2 | "A new digest is reviewed separately from Preview" (Glow) | silent | silent | silent | Preview needs "Slot binding and a developer switch only" §5 | Conflict | Save-to-preview without an upgrade step against review of every new digest | Dev loop with a rebuild that adds one access request: is it previewed before review? | tooling §1, D13b §5, M1 |
| 17 | Change ticket and conflict | Change names snapshot revisions; on change "the host returns `Conflict`, commits nothing" §5.2 | "Conflict ends the ticket. A new invocation needs fresh intent." (D28 vote 1) | Write scope declared; host refusal inside hand-off is terminal §5–6 | Ticket fields incl. anchors, write scope, protection generation, principal 8b item 2 | Findings "dropped when either moved" §5 item 3 | "the host owns … the compare-and-swap and the re-run on conflict" am. 1 | Conflict (re-run) | Silent retarget after an automatic retry | D39 F3 and D37 reject 6: sibling inserted at the old index with identical text | D15 §2.6, D13b `document.edit`, D04 §1 |
| 18 | Jobs and long work | Ends "in a Change, Result data or sealed choices"; "a checkpoint never commits" (A38) | "Refuse grouped incremental mutation without isolation and rollback" | silent | Job-undo rule for snapshot-history hosts 8a item 5 | Jobs "A" in all 22 columns §2 | E6: chunk "commits inside the run's undo group" §3 | Conflict | Undo of interleaved user work | WordCraft long job with an interleaved user edit, then undo (D36b WC 7); AE097 | sdk §5.14, D15, D22, D36b |
| 19 | Carried state for live audio | Carried state opt-in; "Arm, preallocate, off the callback" §3.1 | "No waiting, allocation, locks, host calls, guest RPC or unbounded work on a live callback" | Arm once, run per unit §6 | "Armed means capture to admit run once" §3 | State "belongs to (occurrence, stream epoch)" §5 item 1 | Pinned instances for live audio §7 | Agree (6) | Underruns; stale state after a seek | D39 F2 late audio; D35 U1 block cuts 64, 480, 4,096 equal | D04 §1, D24, D32, D36a |
| 20 | Where live audio guest code runs | silent | Replace "Callback, in process" with "Qualified bounded host path or already-ready admitted output" | Audio "Run thread … Callback, in process" §6; U2 open | Live-audio runtime placement "lacks" a2 | "No measurement exists" §9 | silent | Conflict (D37 vs D39) | Deadline 0.167 ms at 32 frames, 192 kHz | D37 U2: runner p99 against 0.667 ms; zero-allocation 64-sample trace (D38 §9 item 7) | D04 §4, D13b, D36a |
| 21 | Runner or interpreter for guest code | "the interpreter in process for bodies and session functions, the runner as the kernel speed tier" §8 am. 10 | Open: "Choose topology per qualified route. Recipes need no guest runner." | U2 only | Untested §7 item 6 | Owner decision §9 | Runner "gates kernels, reducers and `plan` only" §7 | Conflict (D38 vs r2's "Both leads recommend (b)") | Signing change; kernel speed on macOS | Signed timing of one body call against 1 ms (D38 §9 item 2); plan call under 1% of 41.67 ms (D28) | D04 §4, D13b §1, §2, §7, §9, L-007 |
| 22 | Admission unit and early refusal | One reservation; `device.texels` cap "undecided" (H41) | "Refuse a specific demand on proven impossibility. Recompute actual live overlap" (D28 vote 6) | Family units; wait only where the family allows §6 | Core ledger names classes, family defines deadline 8a item 11 | Core ledger incl. "deadline" class §7 item 8 | "A declaration that can never fit is refused there" am. 6 | Conflict | Refusal at placement on a static bound against at admission | D39 assignment 3: paired cold and resident ledger for Glow and TemporalGlow; 45-tap against 49-tap timing | D04 §3, limits, D13f, D14 |
| 23 | Tool and gesture model | Declared handles kept small; panel staging cut, "the host holds a draft Change" (A32–A35) | silent | silent | "A tool gesture is (Armed, Change)"; add an interaction family | silent (R36: "No tool or gesture section") | Reducer `fn(event, snapshot, state) -> marks + …` §1 | Conflict | Pointer latency; 30 MiB/s state copies at 240 events/s (R28) | Press, drag, release with the guest stopped (RU1 §8) | D15 §0, §2, §6; sdk §5.13 |
| 24 | Browser builds | silent | silent | silent | "D04 §4 has no browser option; D35 does not mention one" §7 | silent | silent | Unanswered | Runtime ABI for 12 hosts with web builds | Read one `apps/*-web` build; record a runner arm or a refusal per host | D04 §4, D13b, D35 area 13 |
| 25 | Native helper tier | Cut (H43) | "Cut third-party native execution from this offer" (R03 vote 10) | silent | silent | silent | Program "Cannot say: network, devices, native code" §1 | Agree (3) | PR084 codec stays unavailable | None needed for r3 | D13b, sdk compute paths |
| 26 | Failure output and exports | "An error is never pixels; export stops." §7 | "A fallback is distinct from success and never counts as fresh evidence" | "supplies nothing that looks fresh" §6 | "no fresh-looking substitute" 8b item 7 | K8: "every registered sink shows failure, none shows the input" §8 | Disable: "export stops and names the placement" §5 | Agree (6) | Plausible wrong finals | Existing D04 fixtures | D04 §1 |
| 27 | One change, one undo step | "One Change, one undo step, all or nothing." §7 | "Conflict, refusal or invalidation leaves no change or history entry" | Partial: "Never: whole edit or nothing" §6 | Change brings "one undo step" §3 | "one proposal, one transaction, one undo step" §6 | Reducer: "proposals as undo steps" §1 | Agree (6) | Partial edits | D39 F3 valid twin undoes once | D04 §1, D15 |
| 28 | Pin and upgrade | "The exact pin; upgrade is a user action." §7 | "No automatic pin replacement or inherited extra access" | silent | silent | "A host never re-binds to another Shape on its own" §3 | Upgrade: "The same pin rule" §5 | Agree (4) | Silent retarget (L-002) | Package B with A's id (D38 §2 table) | D19 |
| 29 | Placement state and diagnostics | "Keep the live tuple, not a saved one"; saved `LastIssue` cut §2 | "Persist no diagnostic as truth" (R03 vote 5) | State per occurrence, generation and route §6 | silent | Per occurrence, generation and route "unchanged" §7 | silent | Agree (4) | Viewer ready while export fails | D39 F6 | D04 §1, D19 §4 |
| 30 | Empty demand; host refusal in hand-off | silent | "No vacuous coverage"; hands over "once or refuses" §1 | "a check over an empty demand fails" §5 | 8b items 3 and 7 | silent | silent | Agree (3) | Vacuous pass of a text proposal | D37 reject 1: zero-tile text proposal refused at Capture | D04 §1 |
| 31 | What stays explicit to the author | 14 items: profile, clock, edge, stage, reach, units … §7 | Defaults are "inspectable choices even when supplied as defaults" (Glow recount) | silent | "The Shape can come from the types the function takes" §3 | Shape spelled out in Grain §4.1 | Layouts derived from kernels §5; R28 asks every hidden choice explicit | Conflict | Threshold or alpha meaning changing per editor | Same `highlights(src, 0.8)` on EC 32F linear, PC 8-bit sRGB and CMYK: equal result or refusal (R28 §5) | sdk, D09, D28, QUALITY guide |

**Counts (arithmetic over the 31 rows).** Agree 10 (rows 5, 7, 10, 19, 25 to 30). Conflict 20. Unanswered 1 (row
24). Cells marked silent: 46 of 186 (31 × 6). By column: D38 4, D39 2, D37 16, R36 10, D35 7, D28 7
(4 + 2 + 16 + 10 + 7 + 7 = 46). D37 and R36 are silent most often because they test the life cycle and the
foundation, not authoring. A thin position (D35 "Jobs A", D37 "U2 only") is scored as a position, not as silence.

## 2. Conflicts ranked by how much of the contract they change

1. **Life-cycle shape (row 1).** Rewrites D04 §1 and every chapter keyed to a state name.
   - D38 §8 item 1: "two request kinds, seven states and probe rounds → three steps, a guest call before resolve only
     for bodies that pick frames, and declared statistics".
   - D39 conservation check: "The exclusive plan-or-cache mechanism goes away for static Glow only after the same
     expanded graph, reads, eligibility and cost trace compare equal."
2. **Saved binding and profiles (rows 11, 13).** Durable bytes; changes D19 and D35 §3.
   - D35 §3: "beside the pin: the kind, the constraint reference, `BoundShape` (chosen Shape and conversion per port,
     result-affecting features on)".
   - D39 D35 vote 1: "Compute BoundShape at binding. Do not serialize an arbitrary new map now. A digest alone cannot
     tell which host choice won."
3. **Axis of request duties (row 3).** Decides what a new host costs the core.
   - D37 §6: "Every request belongs to exactly one **family** (raster tiles, audio blocks, structured edits) that
     gives the states below their units."
   - R36 §3: "Each family's duty table (D37 §6) belongs to the schedule-and-result pair, not to a medium."
4. **Validity proof (row 8).** Decides D20, the D22 stamp and every cache key.
   - D38 §2 merge 1: "One digest over every message the kit frames to the guest, with pixels bound by identity".
   - D39 R20 vote: "For guest-absent delivery only, require a qualified closed deterministic profile, fixed
     reservation, fresh state per call".
5. **Receipts (row 9).** Decides D21 and the writer hand-offs in three editors.
   - D38 §8 item 7: "receipts → a tag on each buffer checked at its sink, and a list of qualified routes."
   - D39 R03 vote 4: "A native differential control can skip the same writer branch. … require a positive list and
     branch-specific receipts".
6. **Authoring surface (row 14).** Decides sdk §1, §3, §5 and the tooling.
   - D28 §7: "The ladder becomes the default authoring surface and lives *inside* D04's seven-state ticket, not
     beside it."
   - D38 §3.5: "C is one model, not a default tier beside the old one".
7. **Probe rounds (row 4).** Decides whether a program tier with rounds exists.
   - D38 §2: "No probe rounds: a body that needs bounds and then a histogram inside them over-requests (R03 §2.1)."
   - D39 D28 vote 5: "Only explicit programs can request bounded probe rounds. All rounds debit the same parent."
8. **Change conflict and long edits (rows 17, 18).** Decides the change family and Job undo.
   - D28 am. 1: "the host owns the state, the compare-and-swap and the re-run on conflict."
   - D39 D28 vote 1: "Conflict ends the ticket. A new invocation needs fresh intent."
9. **Read bases on the wire (row 6).** Decides D13a's wire type and quotas.
   - D38 §8 item 5: "five bases with stage and edge per read → three bases, stage and edge on the port, edge
     required."
   - D39 R03 vote 2: "Preserve all five wire bases and quotas." "Source ordinal zero may differ from Current."
10. **Where guest code runs (rows 20, 21).** Decides D04 §4 and signing.
    - D37 §6 table, audio column: "Run thread … Callback, in process".
    - D39 D37 vote: replace it with "Qualified bounded host path or already-ready admitted output."
    - D38 §8 item 10 also departs from D04 r2 §4 ("Both leads recommend (b)"): "the interpreter in process for bodies
      and session functions, the runner as the kernel speed tier."

Below the ten: admission and early refusal (22), tool model (23), development digest review (16), permission
granularity (15), explicit defaults (31), Job as a base idea (2), key space (12).

## 3. Agreements strong enough to write now

At least four of six explicit and none against (row in brackets):

1. Every request settles once; a failure never yields pixels or anything that looks fresh, and affected exports stop
   and name the placement (26; six of six).
2. A change is one host transaction and one undo step, all or nothing; a refusal leaves no change and no history
   entry (27; six of six).
3. Live audio is armed once off the live path and runs, checks and publishes per unit with a generation compare; no
   wait, allocation or host call on the callback. It is a schedule, not a third request kind (19, 2; six of six).
4. A guest `plan` call is optional; an entry with a static declaration is declared by the kit without guest code
   (5; D38, D39, D37, D28).
5. Stage, edge and reach are declared once per port, not per read (7; D38, D39, D35, D28). The default is open.
6. The consumer census stays a positive list and all four eligibility rechecks stay in r3 (10; D39, D37, R36, D35,
   D28; D38 defers its replacement until the bypass and revoke tests pass).
7. The pin is exact; a host never rebinds or upgrades on its own (28; D38, D39, D35, D28).
8. Placement state is held per occurrence × evaluation generation × route and aggregated live (29; D38, D39, D37,
   D35). Only D38 and D39 say no diagnostic is saved.

Near agreements, three explicit and none against: the native helper tier is cut (25); a check over an empty demand
fails and a host refusal inside the hand-off is a terminal outcome (30).

## 4. Unanswered questions and unsupported shared claims

**No proposal answers:**

1. Browser builds: R36 §7 item 1 counts 12 hosts with web builds; no runtime arm or per-host refusal exists.
2. Pointer latency of a tool call through a runner (R03 §3.2 item 6); D28's reducer and D38's handles are uncosted.
3. How host kernels are charged against `device.texels` (D28 §8, R28 §10; R10 and D14 differ).
4. The text revision rule: exact revision equality or a target-local mapper (D37 U1). D39 demands "stable anchors"
   and names no mapper.
5. The clock and space of a record read on a consumer that is retimed or scaled (R28 §5, second missed mistake).
6. One port-id rule across tiers, so a recipe's `src` survives into code (R28 §7).
7. Collaboration and merge on a peer without the plugin (R36 §7 item 4; D35 §9 leaves it to the owner).
8. Scale: many placements across documents, preview against export, memory pressure (R36 §7 item 7).
9. Version negotiation against a real older reader and a package rollback (R36 §7 item 3; R35 gives a rule only).
10. The edge and stage default rule, if any default is allowed (row 7).

**Claims made by more than one proposal without evidence:**

| Claim | Made by | Missing evidence |
|---|---|---|
| Fewer first-plugin concepts make authoring easier | D38 §4.3, D39 recount, D28 §6.4 | The QUALITY fresh-author test in three editors; all three concede it |
| A static declaration reaches the same sealed execution as `plan` | D28 §4, D39 vote, D38 §3.3 | Paired cold and resident ledger (D39 assignment 3); R28 found over-fetch on fixed windows |
| One interpreted guest call per frame is cheap enough | D38 §8 item 10, D28 §7 | Signed timing against 1 ms or 1% of 41.67 ms |
| Types or declarations can derive manifest, permissions and shape | D38 §3.1, R36 §3, D28 §4, D39 Glow | A stable-toolchain prototype (D38 §9 item 1) |
| A declared statistic or reduction covers adaptive analysis | D38 §2, D28 §3 E2 | Adaptive-region over-request bytes; PR101 row profile (R28 §3) |
| Copy bills are identical between designs | D38 §3.3, D28 §4 | Any measured copy; R10 reports 149 of 383 hot-path cells absent (cited by D28) |
| Duty tables or profiles cover unlike hosts | D37 §6, D39 §1, D35 §1, R36 §3 | A live callback trace; R35's carrier-unaware foreign-writer test (marked blocked) |
| A sink tag, or a receipt, catches every bypass | D38 §8 item 7; D39 R03 vote 4 | FC5 poisoned plane on three branches; neither side has run it |

## 5. Contradictions inside one proposal

- **D38.** §2 says "Nothing broke in the 18 for … H04", but its own removal table lists "Probe rounds (A19, H04)"
  breaking PC4. §3.5 picks C, which replaces the census and receipts (amendments 7, 8), while §8 says both "are
  proposals for after those tests, not before"; the pick and the timing are stated in different places.
- **D39.** None found in this reading. Its vote tallies (5/21/2/1 = 29) and recount totals (9/7, 8/7, 9/9) check.
- **D37.** Walk B says "Five of seven states must move to arming; only Run, Check and Publish run per block"; seven
  less three is four. Its duty table fixes audio's run thread as "Callback, in process" while U2 leaves that open.
- **R36.** §0 item 1 lists 45 + 35 + 9 + 1 = 90 cells "over 89 comparable cells"; table 1c totals 90. §3 places duties
  on schedule × result "not … a medium", while amendment 8b item 1 adopts D37 §6, whose columns are media (it adds
  "written as schedule × result").
- **D35.** Amendment 8 puts "deadline" in the core ledger and says "`key.stream@1` adds the deadline class" (R36 K1).
  Amendment 2's closed `KeySpace` enum breaks its own §1 test "Adding a host or a profile changes none of its bytes"
  (R36 K2). Step W3 is marked A while the matrix marks WC UI N6 (R36). §7 calls the seven states "unchanged" while
  amendment 10 replaces "publish once" with one publish per block under `Stream`. R35: the `uses` prose both bans and
  permits result-changing features.
- **D28.** Amendment 1's "re-run on conflict" contradicts E6 steps that commit (R28 §6). Amendment 8's "adds one
  surface: the expression grammar" omits the E1 to E3 port forms (R28 §8). "Only 2 need `plan`" fails its own §1
  on PR101 (R28 §3). §0 excludes whole-frame exception routes, yet 30 rows rest on global host kernels (R28 §4.3).
  Its D04 tracker listing carries the `Pointwise` mistake it charges only to the ladder (R28 §5).

## 6. First-plugin comparison

| Source | Task counted | Concepts | Steps or actions | Author lines | Counts | Leaves out |
|---|---|---:|---:|---|---|---|
| R03 / R09a baseline | Ten-parameter colour effect | 14 | 11 | 24 non-blank (SDK Glow) | Setup, edit, locale, test, dev, enable, pack, validate, install, enable | Nothing hidden; R09a adds 14 choice slots |
| D38 | Ten-parameter colour; Glow has "the same eight concepts" | 8 | 8 | 4 typed of 13 | Install, new, dev, edit, enable, pack, install, enable; profile and Enable kept | Locale edit, `validate`, a separate test step (runs on save); nine editor duties; on an SDK that does not exist |
| D39 | Glow and a matched colour control | 9 | 7 | 2 (recipe text) | Template once, profile, schema, calculation, preview, fixture, enable, digest packaging, install | Starts "on a configured host … local enablement and preview target already set"; defaults counted as inspectable choices, not concepts; no literal CLI |
| D28 | Glow, recipe tier | 7 (R03 method) | not staged; "no build" | 3 data lines plus `Craft.toml` | Write, preview, animate, save, reopen, export, disable, upgrade (workflow checks) | Test, enablement and packaging (R28 §5); four unstated defaults: port stage, edge, threshold metric, alpha |
| D35 | Grain, not Glow | not counted | not counted | 19 non-blank (my count) | R35: Grain "directly exposes five" profile concepts | No stage count; three profile names on the first-use path (R36 §3) |
| D37 | none | silent | silent | none | n/a | n/a |
| R36 | none | silent | silent | none | n/a | n/a |

**Comparing fairly.** On the narrow edit-and-preview loop: D38 counts 3 concepts and 2 steps (parameters, profile,
body; dev, edit), D39 counts 4 and 2 (it scores the preview target as a concept), R09a's minimum is 4. The full-flow
gap of one concept between D38 (8) and D39 (9) is definitional: D38 counts "id" and "where it runs"; D39 counts
"preview target", "digest packaging" and "install". D38's eight steps include two setup and two installed-use
actions that D39 folds into one each. D28's 7 is not staged and omits test, enablement and packaging, so it is not
comparable to 8 or 9 until recounted by R09a's stages. No count is observed learning; each author says so.
