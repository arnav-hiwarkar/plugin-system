# MX3 · X67 as a checklist, scored against this week's first-round rejections

**13 December 2026, 19:41–19:46 UTC · Opus Medium · synthesis, paper only.** I read X67 with amendments (1)–(18) at
[README:65](../README.md#L65) and [LEDGER:491](../LEDGER.md#L491), [MX1](MX1-finding-classes.md) (19 classes),
[MX2](MX2-mx1-challenge.md), README "Evidence quality" ([README:214–239](../README.md#L214)) and nine of the ten
reviews named in the brief, at plugins-home `130ce8c`. No probe, app, guest or runner ran. Every mark below is
**paper**: my reading of the review text against the checklist wording.

**RB51 was not available.** At 19:41 UTC `work/RB51-lc-review.md` did not exist and [LEDGER:321](../LEDGER.md#L321)
lists RB51 as running. LightCraft LC082 is scored on RB50 alone. RB55 ([RB55:117](RB55-fg-review.md#L117)) and RB42
([RB42:135](RB42-mc-review.md#L135)) accept with no findings, so 7 of the 9 reviews contribute findings.

## Result

- **Can X67 be a short checklist?** Yes. The base text and all 18 amendments fit into **10 ordered items** (items
  2–11 below), each one testable sentence, with no obligation dropped (table 1). Item 1, a per-app trace, is
  **not in X67**. I propose it because of the counterexamples below.
- **Would it have pre-empted the faults?** About half of them. Of **45** first-round findings (44 unique, since RB53's
  one finding repeats RB52's first):
  - **17** (38%) are pre-empted by items 2–11 read literally, using only the row and X67 (class A).
  - **7** (16%) are named by an item, but meeting it needs a fact from app source, such as the pinned conversion
    function, the reader's consumed fields or the tile size (class B). A writer who applies the item honestly has
    to open that source anyway.
  - **8** (18%) are named by no X67 item and depend on app source that the writer had no reason to open (class C,
    the hard counterexample). Examples are the persisted Develop History restore, the past-end clip in the editor
    stage, the `colorSpaces` parser and the APNG numerator branch.
  - **13** (29%; 12 unique) are named by no item and need no app source. They are new row-design classes (class D).
    In 3 of them X67's own wording causes the fault: amendment (12) keeps two-valued classes out of the Undo fork, and
    the base "warm hit on each sink" cannot hold on a cold reopen or a package-absent reader.
- **With the trace (item 1),** A + B + C = **32 of 45** (71%) would be pre-empted, if the trace is as broad as item 1
  states. Without it, A + B = **24 of 45** (53%), and B only counts if the writer reads source the item points to.
- **No checklist closes the residue.** Thirteen class-D findings fall into 11 distinct new classes, close to one new
  class per finding. That matches README "Evidence quality": every review pair finds one to five new one-sentence
  faults. A checklist cuts the repeat faults, not the new ones.

**Sample caveat (paper).** Rows carried different X67 versions: AC116 round 1 carried (1)–(9) ([RB33:12](RB33-ac-review.md#L12)),
MN112 round 2 carried up to (13) ([RB41:19,62](RB41-mc-review.md#L19)), LC082 carried (1)–(14)
([LEDGER:348](../LEDGER.md#L348)) and TG174 carried (1)–(17) ([RB52:5](RB52-tc-review.md#L5)). Several class-A
findings, such as RB41's endpoint and flush witnesses, fall under amendments written after those rows. These marks
score **today's** checklist against those faults. They are not a prediction for the next app. Amendments (14)–(18)
were written from other reviews (CV14–CV21, RN1), so these marks are closer to out-of-sample than MX1's, but they
are still one reader's marks.

## The checklist

Apply these in order before a row goes to review. Each item is one sentence a reviewer can check against the row
and its report.

1. **Trace (proposed, not in X67).** Before writing any case, the report lists, with a file:line at the app pin, every route that can change each cached input (local command, peer message, history restore, reopen), every cache and its key, the producer, compositor and pinned conversion (function, settings, rounding) of every compared plane, every native history and reopen path, and every field each written file carries. Every later clause that names a route, conversion, field or tile size cites an entry of this list.
2. **Scope.** The row states its closed list of cached input classes, a fixed value for every other input (uncredited for cache coverage), a credited range for every input and channel, and a tolerance for every compared domain. It declares uncredited any error that never exceeds tolerance and any fault that needs three or more classes together or one edit straight after another.
3. **Admission.** A draw is admitted only if every reachable one-edit transition by a valid, in-range edit changes the independent reference by more than twice the tolerance. This covers the lattice and the off-lattice steps: isolated, third-value and return. Also, every geometric edit must change every band it crosses, each frame side's padding must differ from both edge repeat and reflection, and the walk order's last class must have a third value; otherwise the draw is redrawn.
4. **Draws and replay.** The runner executes eight independently admitted draws, all of which must pass, and replays each one from its recorded values (every drawn value and input hash, listed in the report's witness), never from a seed alone.
5. **Per-sink walk.** For each sink separately, restore the pre-walk inputs, then prime and receipt a warm hit on that sink's persisting consumer. Apply one valid edit at a time in seeded random order, keep each edit, and compare the whole output, including the first delivery after each restore, with the reference for the current inputs. A refusal or a missing output fails, receipts name their sink, and no other sink's hit counts.
6. **Reuse binding.** Every reuse binds the SHA-256 of the full current input bytes, in the coordinate and value domain the row states, and the verifier recomputes that hash.
7. **History and return.** After the last walk step, Undo once, then apply a different value of that class. Then run a reverse-order return pass that skips classes already at baseline, and require every other return step to change the output.
8. **Geometric and boundary witnesses.** Fixed witnesses include:
   - a dense lit row that every geometric edit crosses;
   - isolated steps of each small size in both directions, from the restored baseline and from five covering-array states that give every pair of classes all four value pairs;
   - every one-sided witness (padding strip, tile seam) on both sides, at every width the credited range allows;
   - a tile witness one sample before an interior tile corner;
   - every near-tolerance witness also across a tile boundary;
   - border checks repeated on an input whose leading column is transparent.
9. **Value witnesses.** Fixed witnesses include:
   - continuous levels that are not exact in reduced precision;
   - out-of-range inputs, admitted by their effect after storage;
   - every credited range endpoint in each channel;
   - for each output tolerance, one witness whose correct output lands just inside the band a flush or rounding fault would alter;
   - one sample per stated rounding rule that forces its tie.

   A sink whose writer legitimately floors or clamps is compared with the reference transformed the same way.
10. **Two-point delivery.** Every delivered frame is compared at two named points, cache hits included and after reopen. The pre-conversion capture is compared with the reference. The delivered bytes are compared with the named pinned conversion (function, settings, rounding mode) applied to that capture. The runner itself observes the producer or compositor and the stored format, bound to the same sink, frame and attempt.
11. **Written files.** Every field of a written file that the app's own reader consumes on reimport is bound by a clause, and the runner checks it on the closed file (`obs.file_fields`).

## Table 1 · Every X67 obligation mapped to an item

| X67 part | Obligation (short) | Item |
|---|---|---|
| Base | Walk on each sink after a primed, receipted warm hit; one edit at a time, kept, seeded order | 5 |
| Base | Closed list of cached inputs; other inputs held, uncredited | 2 |
| Base | Whole output compared after every step; refusal or missing output fails | 5 |
| Base | Every reuse binds SHA-256 of full current input bytes, recomputed by the verifier | 6 |
| (1) | Admit only draws where every reachable one-edit transition changes the reference by > 2× tolerance | 3 |
| (2) | Restore pre-walk inputs before each sink; receipts name the sink; no other sink's hit counts | 5 |
| (3) | Closed list of cached input classes; others held at stated values, uncredited | 2 |
| (4) | Replay from recorded values, not a seed; witness lists every drawn value | 4 |
| (5) | Geometric edit admitted only if every crossed band changes | 3 |
| (6) | First delivery after each restore compared | 5 |
| (7) | After the last step, Undo once, then a different value of that class | 7 |
| (8) | Eight independently admitted draws, all pass | 4 |
| (9) | Fixed witnesses: dense lit row; small steps of each size, both directions; continuous levels not exact in reduced precision; reverse-order return pass | 8 (row, steps), 9 (levels), 7 (return) |
| (10) | Small steps also from five covering-array states; 3-class and adjacency faults uncredited | 8, 2 |
| (11) | Plates present out-of-range input; row states credited range | 9, 2 |
| (12) | Order redrawn until the last class has a third value; return skips baseline classes; other return steps must change output | 3, 7 |
| (13) | Out-of-range witnesses admitted by effect after storage; endpoints are fixed samples; floor/clamp sinks use a transformed reference | 9 |
| (14) | Endpoints fixed in each channel; near-tolerance witness per tolerance; in-tolerance errors uncredited; row names the compositor of every compared plane | 9, 2, 10 |
| (15) | Padding distinct from edge repeat and reflection per side; near-tolerance witnesses across a tile boundary; runner observes compositor and stored format, bound to sink, frame and attempt | 3, 8, 10 |
| (16) | Every reader-consumed field of a written file bound and checked on the closed file | 11 |
| (17) | Two-point comparison, hits and reopen included; tile witness one sample before an interior corner; border checks on a transparent leading column | 10, 8 |
| (18) | Byte comparison names the pinned conversion function and settings; one-sided witnesses on both sides and every width; tie-forcing sample per rounding rule | 10, 8, 9 |

All 18 amendments and the four base obligations map to at least one item. Nothing maps only to item 1.

## Table 2 · Every first-round finding

**Classes.** A: an item names the obligation and a literal reading of the row is enough. B: an item names it, but
meeting it needs an app-source fact that the item points to. C: no X67 item names it, and it depends on app source
(the counterexample). D: no item names it and no source fact is needed: a new row-design class. "Runner" names the
X69 observable a gate would need in order to see the fault execute. "—" means the specification fix alone settles it.

| # | Review:line | Finding (one line) | Class | Item | Runner |
|---|---|---|---|---|---|
| 1 | [RB50:16–18](RB50-lc-review.md#L16) | Guest zeroes inputs with \|p\| < 0.125; no plate presents that band inside the credited [−0.75, 1.75] | D · N1 | — | none helps ([RB50:41](RB50-lc-review.md#L41)) |
| 2 | [RB50:39](RB50-lc-review.md#L39) | Reopen never calls `history.restore`; an adapter that drops the placement on a saved History step passes | C | (1) | `obs.native_state`, `obs.first_delivery` |
| 3 | [RB52:11](RB52-tc-review.md#L11) | Undo of a direction change leaves the stale gutter; direction has two values, so (12) never undoes it | D · N2 | — | `obs.native_state`, `obs.first_delivery` |
| 4 | [RB52:12](RB52-tc-review.md#L12) | Red alone decides whether RGB updates; the triple only ever changes as one class | D · N3 | — | `obs.handoff` |
| 5 | [RB52:13](RB52-tc-review.md#L13) | Faint dabs below 1/255 dropped; the 1-code coverage tolerance has no near-tolerance witness | A | 9 | `obs.delivered_plane` |
| 6 | [RB52:14](RB52-tc-review.md#L14) | Reflection below the first 64-row block passes; padding distinction is per side, not per block row | D · N4 | — | `obs.delivered_plane` |
| 7 | [RB52:34](RB52-tc-review.md#L34) | No control reaches an interior block corner | A | 8 | `obs.presented_frame` |
| 8 | [RB52:32–34](RB52-tc-review.md#L32) | Stated nearest-even pack differs from the native binary32 reciprocal order and half-up RGB lookup | B | 10 (with 1) | `obs.delivered_plane`, `obs.presented_frame` |
| 9 | [RB53:74–76](RB53-tc-review.md#L74) | Same as #3 (duplicate, independent) | D · N2 | — | as #3 |
| 10 | [RB54:9–15](RB54-fg-review.md#L9) | No winner for concurrent edits; an arrival-order adapter passes all serial steps | C | (1) | `obs.route_trace`, `obs.first_delivery` |
| 11 | [RB54:19](RB54-fg-review.md#L19) | SVG reference rounds the sum; native rounds local path and translation apart, so a correct writer fails | B | 10 (with 1) | `obs.file_fields` |
| 12 | [RB54:21–23](RB54-fg-review.md#L21) | SVG paint, groups, clips and other imported attributes are unchecked | B | 11 | `obs.file_fields` |
| 13 | [RB54:27–31](RB54-fg-review.md#L27) | Added pHYs halves placed size on reimport; pixels agree | B | 11 | `obs.file_fields` |
| 14 | [RB54:35–41](RB54-fg-review.md#L35) | Native save flattens inherited seed to an override; record completeness unchecked | B | 11 | `obs.file_fields`, `obs.native_state` |
| 15 | [RB54:39](RB54-fg-review.md#L39) | Row demands a warm hit and wasm on fresh-reopen and package-absent sinks; correct hosts cannot comply | D · N5 (X67-induced) | — | `obs.route_trace` |
| 16 | [RB54:45](RB54-fg-review.md#L45) | S height, P height, padding, size limits, export area and player scale lack held values | A | 2 | — |
| 17 | [RB54:47–49](RB54-fg-review.md#L47) | A fresh player per comparison hides stale retained consumers | A | 5 | `obs.first_delivery`, `obs.presented_frame` |
| 18 | [RB54:53](RB54-fg-review.md#L53) | Credited ranges sit in the report, not the row | A | 2 | — |
| 19 | [RB54:51–53](RB54-fg-review.md#L51) | Only 3 of 4 invalid target/value pairs tested; a main-only negative clamp slips | A | 9 | `obs.native_state` |
| 20 | [RB54:53](RB54-fg-review.md#L53) | Admission counts refusals as changed witnesses | A | 3 | — |
| 21 | [RB41:11–15](RB41-mc-review.md#L11) | Zero-weight shortcut; legal endpoint (1,0) never run | A | 9 | — |
| 22 | [RB41:17–23](RB41-mc-review.md#L17) | Flush below 2e−5 escapes; no near-tolerance output witness | A | 9 | `obs.delivered_plane` |
| 23 | [RB41:25–29](RB41-mc-review.md#L25) | Cache key rounds wA to 0.005; no draw places two values that close | D · N6 | — | `obs.handoff` |
| 24 | [RB41:31–39](RB41-mc-review.md#L31) | Route control cannot separate N; G2 has no second GPU op at the pin | C | (1), 10 | `obs.route_trace` |
| 25 | [RB41:43](RB41-mc-review.md#L43) | Case 4 needs a prior file that case 1 never writes | D · N7 | — | — |
| 26 | [RB41:43](RB41-mc-review.md#L43) | A literal `colorSpaces` string fails the app's parser | C | (1) | — |
| 27 | [RB41:45–47](RB41-mc-review.md#L45) | Held bakes skip the closed-file digest; extra channels open | A | 6, 11 | `obs.file_fields` |
| 28 | [RB33:16,79–95](RB33-ac-review.md#L79) | Seed per session; no save and reopen | A | 10 ("after reopen"), 11 | `obs.file_fields`, `obs.native_state` |
| 29 | [RB33:17,99–121](RB33-ac-review.md#L99) | Local-space contour plus a contour-blind cache; consumed bytes never change, hash not recomputed | B | 6 (space is SDK and app fact) | `obs.handoff` |
| 30 | [RB33:18,46–65](RB33-ac-review.md#L46) | Playback hook reports the intended frame | A | 10 | `obs.presented_frame` |
| 31 | [RB33:19,125–143](RB33-ac-review.md#L125) | Tick from the f32 rate; only fractional rates expose it | A | 9 (levels not exact in reduced precision) | — |
| 32 | [RB33:20,145–160](RB33-ac-review.md#L145) | Hash packing unstated; high seed bits can drop | D · N8 (X66 oracle) | — | — |
| 33 | [RB33:182](RB33-ac-review.md#L182) | Linear position under a tween assumed, never captured where T₀ ≠ 0 | D · N9 | — | `obs.handoff` |
| 34 | [RB33:198–199](RB33-ac-review.md#L198) | Row expects a white APNG background; the export defaults to none | C | (1) | `obs.file_fields` |
| 35 | [RB33:202–219](RB33-ac-review.md#L202) | Time ranges and endpoints missing: fps 1 and 240, frame 0, on-key frame, K₂, past-end playhead | A | 2, 9 | — |
| 36 | [RB34:20–22](RB34-ac-review.md#L20) | Past-end scrub: a correct stage clips to the last frame, so the row fails a correct host | C | (1) | `obs.presented_frame` |
| 37 | [RB34:24–28](RB34-ac-review.md#L24) | Clock skips playheads; look-ahead defeats the barrier; no forced jump | C | (1) | `obs.presented_frame`, `obs.first_delivery` |
| 38 | [RB34:30–34](RB34-ac-review.md#L30) | Report can diverge from paint; texture IDs not resolved to tile keys | A | 10 | `obs.presented_frame`, `obs.compositor_branch` |
| 39 | [RB34:36](RB34-ac-review.md#L36) | Last APNG delay extended; every checked start unchanged | D · N10 | — | `obs.file_fields` |
| 40 | [RB34:36–38](RB34-ac-review.md#L36) | 239.001 fps takes the native millisecond branch (numerator > 65,535) | C | (1) | `obs.file_fields` |
| 41 | [RB34:40–42](RB34-ac-review.md#L40) | Narrower input clamp passes; endpoints not hit; no per-band admission | A | 9, 3 | — |
| 42 | [RB34:44–46](RB34-ac-review.md#L44) | Injected seed bypasses ordinary placement creation | D · N11 | — | `obs.native_state` |
| 43 | [RB34:48–50](RB34-ac-review.md#L48) | Boil formula's integer scale implicit | D · N8 (X66 oracle) | — | — |
| 44 | [RB34:54](RB34-ac-review.md#L54) | Pixel 2-code tolerance has no fixed witness at the threshold | A | 9 | `obs.delivered_plane` |
| 45 | [RB34:56](RB34-ac-review.md#L56) | Stage fits one 512-px tile; no near-tolerance witness crosses a seam | B | 8 (tile size from source) | `obs.presented_frame` |

**Not counted.** Challenges a review tested and found already caught, such as RB50's six checks
([RB50:30–35](RB50-lc-review.md#L30)), RB52's five controls ([RB52:22–26](RB52-tc-review.md#L22)) and RB54's table
([RB54:61–64](RB54-fg-review.md#L61)). Also not counted:

- general "evidence is paper until the runner runs" conditions, which apply to every row
  ([RB50:41](RB50-lc-review.md#L41), [RB52:28,38](RB52-tc-review.md#L28), [RB53:80](RB53-tc-review.md#L80));
- RB41's seam-registry repair for the lead ([RB41:67](RB41-mc-review.md#L67));
- RB42's margin differences, which it does not treat as a counterexample ([RB42:131](RB42-mc-review.md#L131)).

### The count

| Class | Findings | Unique | Share of 45 |
|---|---:|---:|---:|
| A: X67 item, row alone | 17 | 17 | 38% |
| B: X67 item, needs a source fact | 7 | 7 | 16% |
| C: no item, app source (counterexample) | 8 | 8 | 18% |
| D: no item, new row-design class | 13 | 12 | 29% |
| **Pre-empted by items 2–11** (A + B) | **24** | 24 | 53% |
| **Pre-empted with item 1** (A + B + C) | **32** | 32 | 71% |

By app (A + B): LightCraft 0 of 2 (RB50 only), TextureCraft 3 of 7, FigCraft 9 of 11, MaterialCraft 3 of 7,
AniCraft 9 of 18. AniCraft's two rounds supply all of class C's time and playback cases. FigCraft's faults are
almost all file and scope gaps that items 2 and 11 name.

**The hard counterexample, counted separately: 8 findings (class C), plus 7 in class B that need source to meet an
item.** In C:

- the persisted History restore (`engine/src/cmd/develop.rs:1648–1682`, #2);
- the collaboration ordering (`collab/src/client.rs:626–667`, #10);
- the GPU device branch that leaves G2 no second operation (#24);
- the `colorSpaces` parser (#26);
- the APNG background default (`engine/src/anim.rs:353`, #34);
- the past-end stage clip (#36);
- the playback clock and look-ahead (#37);
- the APNG millisecond branch (#40).

They are the same kind as the brief's TIFF `RowsPerStrip` and FilmCraft 12-bit table: each depends on code the row
never names. Together B and C are **15 of 45 (33%)**. That argues for item 1 as a required first step. The item
does not guess the fault; it forces the writer to open the code paths that the row's sinks, caches, files and history
pass through.

### New classes (class D), with the smallest rule that would catch each

These are **proposed rules, not X67**. I list them so the lead can decide whether to add an amendment (19). Adding
all of them would push the checklist past 12 items.

| Class | Findings | Smallest catching rule (hypothesis) |
|---|---|---|
| N1 Interior band of the credited range never presented | #1 | Fixed inputs on both sides of zero and at the smallest magnitude per channel, not only at endpoints |
| N2 History fork excludes two-valued classes (caused by (12)) | #3, #9 | Undo, Redo, Undo once per cached class, including two-valued ones, with first-delivery checks |
| N3 Component of a vector class never varied alone | #4 | Change each component of a multi-value class alone and back |
| N4 Padding or seam distinction per side, not per block | #6 | Require the (15) distinction in every block row along each side |
| N5 Warm-hit or backend demand impossible on a cold or package-absent sink (caused by the base text) | #15 | Name each sink's kind, with stated exemptions for cold-reopen and fallback readers |
| N6 Quantized key on a continuous class | #23 | One near-collision pair per continuous cached class, below its smallest plausible grid |
| N7 A case depends on an artifact no earlier case writes | #25 | Each case names the earlier case that produced its prerequisites |
| N8 Oracle under-specified (X66, not X67) | #32, #43 | Already X66: oracle inline; check it with a second independent probe |
| N9 Reference depends on an unchecked host assumption | #33 | Capture the host's intermediate in each state where the assumption matters |
| N10 Fields of export-only files fall outside (16) | #39 | Bind every field of every written file, not only reader-consumed ones |
| N11 Test seam replaces the production path | #42 | Every injected value also has a run through the ordinary production path |

## Paste-ready paragraph for README "Add another host or another 100 products"

> 8. Before converting a caching row on a new app, apply the [X67 checklist](work/MX3-x67-checklist.md#the-checklist).
>    Its first step is a trace. With a file:line at the app pin, list every route that can change each cached input,
>    every cache and its key, the producer and pinned conversion of every compared plane, every history and reopen
>    path, and every field each written file carries. Items 2–11 restate X67 (1)–(18) without loss. On the newest
>    apps' first-round reviews they would have pre-empted 24 of 45 findings (17 from the row alone, 7 only with a
>    source read). The trace adds 8 more that depend on app code the row never named (MX3, paper). The other 13 were
>    new classes, so a checklist does not replace two blind reviews.

## Not verified

- RB51 was not delivered, so LC082 has one review here, not two.
- The A–D marks are one reader's judgment of review text. For A and B I asked one question: would a writer reading
  the item literally add a check that fails the named wrong implementation? I ran no probe to confirm any mark. The
  borderline marks are:
  - #17: does "warm hit" imply a persisting consumer?
  - #20: X67 (1) does not say "valid" in its admission sentence.
  - #28: item 10 only forces a reopen if the row claims saved state.
  - #31: is fps 29.97 a "continuous level"?

  Moving all four out of A gives 20 of 45 (44%) pre-empted without the trace.
- Item 1's catch count assumes the trace includes peer messages, history restore and export defaults. A narrower
  trace catches fewer C findings.
- Nothing here measures whether the checklist, applied, still leaves rows that two blind reviewers accept. Only
  the next round's first reviews can test that.
