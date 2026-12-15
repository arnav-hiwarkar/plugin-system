# ATL2 · Atlas board specifications

> **Integrator note (Fable, 15 December 2026).** Task ATL2, returned by 08:12 UTC. Specifications for six atlas
> boards, written to fix the 25 stale or ambiguous statements found by [RA1](RA1-atlas-check.md). The boards in
> [Atlas.figcraft](Atlas.figcraft) are not redrawn yet. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task ATL2 · Opus Medium, not reviewed; drawn from reports, nothing run. Inputs: the Atlas file
read with `figcraft-cli info` and `export` only (7 frames, 486 nodes; present boards 01, 03, 04 and 05 exported
to PNG beside this file), RA1, committed reports at plugins-home `1ee6f19`, drafts in the w4 scratch folders.
Every board below carries the footer line **"Design on paper. Nothing here has been built or run."**

## How to read this file

- Box bodies are at most 22 words; titles at most 6. Arrows read `n -> m: label`. At most 16 boxes per board.
- Marks on boxes: **[D]** decided (both leads, or a committed rule) · **[P]** proposed, not accepted · **[O]** open
  or disputed. A number carries its source report in brackets.
- Page marks assume nine frames after the redraw (seven present plus boards 08 and 09). If RA1's proposed boards
  08 to 13 are also drawn, renumber every mark to the final count. Board 08 here replaces RA1's proposed board 09.
- Board text uses names, not ids, where it can. Each id used below, spelled out once:

| Id | Meaning |
|---|---|
| RA1 | Atlas check, task ATL1: 83 board statements, 46 correct, 28 stale, 9 ambiguous |
| D04 | The request contract; revision 2 is in force until both leads vote |
| D11 · R11 | Release plan (task PH1), phases P0 to P9 · its independent challenge (Sol High) |
| D19 r2 | Placement record revision 2, Astra lead pass (task A8) |
| D24 | One time map for pictures and sound |
| D25 | Cross-contract decisions, Astra (task A6); its votes are cited as V1, V7, V8 |
| D27 · R27 | Where parameter values live: native lanes plus a stub · its independent check |
| D28 · R28 | The authoring ladder against 300 cases · its independent check |
| D36a | Portability probe of the contract on SoundCraft (task SUP-A) |
| D37 | The common life cycle tested on text and sound (task LC1) |
| D38 | The simplest base that keeps the hard workflows: six ideas, first-plugin guide |
| D39 | Astra's co-lead position on contract revision 3 (task A9) |
| R03 | Simplification review of the merged contract; source of the "14 concepts, 11 steps" count |
| R06 · R06b | Review of the EffectCraft chapter · recheck of its revision 2 |
| R08b | Recheck of the PhotoCraft chapter revision 2 |
| R20 | Review of the saved-results capture rule |
| R36 | The six portability probes compared with the common foundation (task SY1) |
| A3, A3-O1 | Astra's contract review pass, and its open objection 1 |
| R19-O1 | Open objection 1 of the placement-record review R19 |
| L-nnn | A row in the limits register, LIMITS.md |
| QUEUE · LIMITS | The dispatch queue and the limits register, both in the design folder |
| PARALLEL · PROMPTS | Team rules and the model and effort routing table, read at plugins-home `1ee6f19` |

---

## Board A · "08 One life cycle for every medium" (new)

**Purpose.** Show the one guarantee every request keeps, what each family of media adds, the three fixtures that
test it, and the open dispute over how many request kinds there are.

**Header:** "Craft extensions · Life cycle, proposed · 15 Dec 2026 · 08 / 09". **Title:** "One life cycle for
every medium". **Subtitle:** "Five promises hold for every request. Each family adds its own units, waiting and
hand-off rules."

1. **Freeze** [P] · Before any guest input exists, fix authority, the one consumer and the revision it accepts.
   Once per request, or per arming. (D37 §5)
2. **Bound** [P] · Bound every input and all work in the family's units before use. Where waiting is forbidden:
   refuse or fall back. (D37 §5)
3. **Validate** [P] · Check the result against its family's type. A check over an empty demand fails, never passes.
   (D37 §5)
4. **Hand off** [P] · Recheck on the consumer's own path; apply the whole result or nothing. A host refusal inside
   the hand-off ends the request. (D37 §5)
5. **End once** [P] · Every request and every arming ends exactly once, with one reason. A failure never yields
   anything that looks fresh. (D37 §5)

6. **Raster tiles adds** [P] · EffectCraft, FilmCraft, PhotoCraft. Region, scale, quality. May wait for memory, may
   shrink tiles. Complete means every requested tile. (D37 §6)
7. **Audio blocks adds** [P] · Prepared once at arming, then run per block. Never waits live. A miss plays dry or
   silence, counted. No undo. (D37 §6)
8. **Structured edits add** [P] · Base revision, target, write scope. Whole edit or nothing, one undo step, none on
   refusal. A clamp is not a check. (D37 §6)

9. **A missing tile still fails** [P] · Send the second-to-last tile twice; tile count and byte length unchanged.
   Must fail: no cache entry, no output. (D39 fixture 1)
10. **A late audio block never waits** [P] · Worker misses the mix deadline at a loop end. The block takes a counted
    fallback; the callback returns on time. (D39 fixture 2)
11. **A stale edit commits nothing** [P] · Insert a paragraph before the target while the proposal waits. Result:
    conflict, document unchanged, no undo step. (D37 §7 item 6)
12. **Three kinds: Probe on SoundCraft** [O] · Render, change, and a third: a prepared, pinned, stateful stream for
    live sound. (D36a item 1)
13. **Two kinds: Astra, co-lead** [O] · Two kinds by consequence: evaluation and change. Two schedules: pull and
    prepared stream. Split only if a fixture forces it. (D39)
14. **Comparison: no new kind** [O] · One life cycle, a schedule (once or armed), a result (evaluation or change),
    data profiles for shape. (R36 §3)
15. **Clean sheet: six ideas** [O] · Pure function, change, job, grant, one hand-off, pinned placement. Three steps:
    prepare, run, hand off. (D38 §3.1)
16. **Standing** [D] · Contract revision 2 stays in force until both leads vote. None of the five reports above is
    reviewed or accepted. (QUEUE; D38 header)

- **Arrows:** `1 -> 2: then` · `2 -> 3: then` · `3 -> 4: then` · `4 -> 5: then` · `6 -> 1: adds units to` ·
  `7 -> 1: adds units to` · `8 -> 1: adds units to` · `9 -> 6: tests` · `10 -> 7: tests` · `11 -> 8: tests` ·
  `12 -> 14: folded into` · `13 -> 14: compatible with` · `15 -> 5: keeps all five as`.
- **Grouping and reading order:** a dark bar across the top holds 1 to 5 (read left to right). Under it three blue
  columns, each family (6, 7, 8) above its fixture (9, 10, 11) in a dashed white box. A narrow amber column on the
  right holds 12 to 15, headed "Open: how many request kinds". Box 16 is the footer bar beside the paper line.
- **Legend:** dark bar = common promise · blue = family duty · dashed white = fixture definition, no result ·
  amber = open dispute, both sides shown · [D] [P] [O] as above.
- **Status line:** "15 December 2026 · proposed in D37, positions D36a, D39, R36, D38 · none reviewed or voted."

Changed from the present board: new board; no RA1 statement maps to it. It carries the split that RA1 1.8, 4.2
and 4.9 ask for, so boards 01 and 04 can point here instead of repeating it.

---

## Board B · "01 System" (corrected)

**Purpose.** One page that says what a plugin is, who checks it, where it runs, what each editor keeps and where the
design stands today.

**Header:** "Craft extensions · Design proposal · 15 Dec 2026 · 01 / 09". **Title:** "One package, three native
editors" (kept). **Subtitle:** "A plugin describes the work. Each editor controls the document, the trusted controls
and the final output." (kept, one word plainer)

1. **Author: Rust SDK** [P] · Typed entries and parameters. Fixture, preview, local file. One versioned .craftplugin.
   Author surface under revision (D38).
2. **Host: enable, then check** [P] · Off until enabled in this editor. Identity, scope and cost bound. Rechecked at
   every hand-off. (D04 §1)
3. **Execution: bounded work** [O] · Interpreted guest or host kernels; runtime open. Validated GPU plan where
   qualified. Private output, scoped handles. (L-007; D11 owner decision 5)
4. **Common guarantee** [P] · Freeze authority, bound the work, validate, recheck at hand-off, end once. Each
   family adds its steps; see board 08. (D37 §5)
5. **EffectCraft** [P] · Layers, masks and keyframes. Viewer and native queue writer. Save and recover: phase P3,
   blocked by objection R19-O1. (L-002, L-032)
6. **FilmCraft** [P] · Timeline, retiming, transitions. Playback and float export; direct byte export closed.
   Speed ramps refused until the general time map. (D11 P2; D24 §7)
7. **PhotoCraft** [P] · Layer, channel and selection. Reopen keeps the saved look; export from a saved result
   refuses until qualified. (D11 P4; L-031, L-033)
8. **Trust boundary** [D] · A stale, denied or failed request delivers nothing new: a named state, never old pixels
   shown as fresh. (D25 V1; D04 §1)
9. **Where we stand** [D] · All chapters are drafts; 0 accepted. Nothing has run in an installed editor. Three
   earlier claims withdrawn by both leads. (QUEUE; LIMITS)

10. **Storage** [P] · Native lanes plus a small stub: both leads' drafts agree. Independent check: lossless return
    to a record untrue as written. (D27; D19 r2; R27)
11. **Life cycle** [O] · One common guarantee plus family duties. Number of request kinds still disputed. (D37;
    D39; board 08)
12. **Release** [P] · Phases P0 to P9, 78 patches; P0 ships no plugin code. Challenge: P1 and P3 to P6 blocked as
    written. (D11; R11)
13. **Saved results** [P] · Principle kept: reuse only if every observed value matches. Review: 21 of 38 channels
    missed. (R20)
14. **First plugin** [P] · Proposed 8 concepts and 8 actions, against 14 and 11 today. Co-lead counts 9 and 7.
    Board 09. (D38; D39; R03)

- **Arrows:** `1 -> 2: package goes to` · `2 -> 3: enabled entry runs as` · `3 -> 4: every request keeps` ·
  `4 -> 5: editor hands off` · `4 -> 6: editor hands off` · `4 -> 7: editor hands off`.
- **Grouping and reading order:** top row 1, 2, 3 left to right; dark bar 4 under them; editor row 5, 6, 7; dark trust
  bar 8; then a thin strip with 9 on the left and 10 to 14 as equal cells. Read top to bottom.
- **Legend:** teal = host policy · white = author and runtime · blue = editors · dark = rule every editor keeps ·
  strip cells tagged [D], [P] or [O].
- **Status line:** "15 December 2026 · contract revision 2 in force · 0 chapters accepted."

Changed from the present board:

| RA1 | Was | Fixed in box |
|---|---|---|
| 1.1 S | Page mark "01 / 03" | Header "01 / 09" |
| 1.6 S | "Wasmtime guest or host kernels" | 3 |
| 1.8 S | Five-step shared contract | 4, pointing to board 08 |
| 1.9 A | "Save, replay and recover" | 5 |
| 1.10 S | "Playback + direct export paths" | 6 |
| 1.11 S | "Smart filter + flattened export" | 7 |
| 1.12 S | "must leave the previous result intact" | 8 |
| RA1 §5 | Proposed "what changed" strip for this board | 9 to 14 |

Also changed (not in RA1): box 2 title was "Approve each entry". D38 §4.2 has the user turn the package on once,
with consent per capability; "each entry" overstates the approval unit. Box 1 adds the revision note, because the
whole author surface is proposed for replacement (D38 amendment 3).

---

## Board C · "03 Design team" (corrected)

**Purpose.** Show who designs, on which machine, with which model, and how a draft becomes accepted.

**Header:** "Craft extensions · Rolling · 15 Dec 2026, [time of redraw] UTC · 03 / 09". **Title:** "Two leads, two
machines, about 20 to 25 agents". **Subtitle:** "About 10 on the second machine, 10 to 15 on the first; short extra
tasks counted apart. Writer and reviewer are always different agents."

1. **Lead: Fable, High effort** [D] · Coordinator and sole file integrator. Dispatches every task. Owns the
   contract text, author guide, limits register and this Atlas.
2. **Co-lead: Astra, Medium effort** [D] · Equal co-lead and equal vote. Independent architecture, synthesis and
   research. Objections block named claims; there is no veto.
3. **Fable limit: two** [D] · At most two Fable agents across both machines, the lead included. A second only for
   one named hard decision. (PARALLEL)
4. **Astra and Sol, Medium** [D] · Most of the work. Astra: architecture and synthesis. Sol: source traces,
   calculations, consumer coverage, verification. (PROMPTS routing table)
5. **Opus, Medium** [D] · Focused design, author experience, writing and independent critique. (PROMPTS routing
   table)
6. **First machine: Mac** [D] · 10 to 15 agents. Leads, architecture, chapters, product research, integration.
   Web reading allowed.
7. **Second machine: Archbox** [D] · About 10 agents. Source reviews and traces, read by commit. No web on this
   machine.
8. **Memory on Archbox** [D] · 4,875 MiB was free with six running, at 07:10. Checked again at each checkpoint.
   (QUEUE)
9. **Short extra tasks** [D] · Counted apart from the standing team. Single-source checks, disproofs, missing
   consumers, diagram checks. (PARALLEL)
10. **Different writer and reviewer** [D] · The reviewer is named before a draft is sent, and is a different agent.
    A lead vote is never a review.
11. **One question, one owner** [D] · Each task answers one question, with checked inputs and a named reviewer.
12. **Private draft** [D] · Written in the owner's scratch folder; not yet in the design branch.
13. **Delivered** [D] · Checked by the lead and committed. Delivered is not accepted.
14. **Independent review** [D] · A different agent reviews the exact revision: accept, revise or blocked.
15. **Accepted** [D] · After review and both lead votes. Accepted so far: 0 chapters. (QUEUE)
16. **Work now** [D] · Copy from the queue's live seats at redraw; do not keep task lists on this board.
    (see note below)

- **Arrows:** `11 -> 12: owner writes` · `12 -> 13: lead checks and commits` · `13 -> 14: reviewer tests` ·
  `14 -> 15: both leads vote` · `14 -> 12: revise` · `1 -> 13: commits` · `2 -> 15: votes` · `1 -> 15: votes`.
- **Grouping and reading order:** two equal teal cards on top (1, 2); a row of three model cards (3, 4, 5); a row of two
  machine cards (6, 7) with 8 as a small note under 7 and 9 under 6; dark pipeline bar 11 to 15; footer cards 10 and
  16. Model name and effort sit on the card title line, never on a line of their own (RA1 §3 legibility).
- **Legend:** teal = leads · white = models · blue = machines · dark bar = how a draft moves · one count style
  throughout.
- **Status line:** "15 December 2026 · team rules at plugins-home 1ee6f19 · counts from the owner's brief, 07:58 UTC."

Changed from the present board:

| RA1 | Was | Fixed in box |
|---|---|---|
| 3.1 S | Stamp 07:15, mark "03 / 07" | Header, restamped |
| 3.2 A | "over twenty agents" | Title |
| 3.3 S | Subtitle without the extra-task rule | Subtitle, 9 |
| 3.6 A | "Equal vote and veto" | 2 |
| 3.8 S | Mac architecture task list | 16 (lists removed) |
| 3.9 S | Mac design task list | 16 (lists removed) |
| 3.12 S | Archbox source task list | 16 (lists removed) |
| 3.13 S | Pipeline without "delivered" | 11 to 15 |
| 3.14 S | "Mac 11 to 13, Archbox 10" | 6, 7 |
| 3.16 S | "4.9 GiB was free" | 8 |

Also changed (not in RA1): the present co-lead card says "Astra 6.3 High"; the routing rules at `1ee6f19` and the
brief give Astra Medium, Fable High, and a two-Fable limit, which the board does not show (3, 4, 5). RA1's own
replacements for 3.8 and 3.9 ("D28 running") went stale within the hour: D28 was delivered at 07:37 (D28 note).
That is why box 16 points to the queue instead of naming tasks. If the lead wants named work on the board, use only
"delivered, unreviewed" and "reviewed" lists, each stamped.

---

## Board D · "04 Request life cycle" (corrected)

**Purpose.** Show the raster family's seven steps as the current contract states them, and where the common
guarantee and the open proposals change them.

**Header:** "Craft extensions · Contract revision 2, raster family · 15 Dec 2026 · 04 / 09". **Title:** "Common life
cycle, raster family shown". **Subtitle:** "No input is resolved before it is declared. A render never enters undo.
A change is one undo step." (kept)

1. **Editor: Capture** [D] · Immutable snapshot. Authority, occurrence. One consumer. (D04 §1)
2. **Guest: Declare** [P] · Name every read: basis, stage, edge. Guest plan step optional, proposed. (D04 §1;
   D25 V7.1; D28)
3. **Editor: Resolve** [D] · Actual pictures. Bounded probe rounds. (D04 §1)
4. **Kit: Admit** [D] · Seal the request. Peak bytes, device work. Wait or refuse. (D04 §1)
5. **Workers: Run** [D] · Host kernels, shaders or guest tiles. Result stays private. (D04 §1)
6. **Kit: Check** [D] · Layout, extent, finite. Every tile covered: a raster rule. An empty demand fails (proposed).
   (D04 §1; D37 §5)
7. **Editor: Publish once** [D] · Recheck authority, target, snapshot and cancel. (D04 §1)
8. **Discard from any step** [D] · Stale, denied, cancelled, failed, over budget; proposed: refused by host. No fresh
   result; the occurrence shows its state. (D04 §1; D37 §6)

9. **Identity fixed before running** [D] · Package digest and grant generation, occurrence and pin, snapshot, graph,
   sample identities, region, scale, quality, one consumer.
10. **Nothing lands on a stale target** [D] · Rechecked at cache lookup, cache insertion, device submission and
    publication. A queued export keeps its own snapshot.
11. **Occurrence × generation × route** [D] · Ready, pending, failed, missing, off, denied, stale. Today both
    shipping editors return the unchanged input on failure.
12. **Common to every family** [P] · Freeze, bound, validate, hand off, end once. Audio and edits add other steps:
    board 08. (D37 §5)
13. **Dispute: probe rounds** [O] · Clean sheet cuts probe rounds for a declared statistic. Co-lead keeps them, only
    for explicit programs. (D38 §2; D39)
14. **Dispute: seven steps or three** [O] · Clean sheet merges into prepare, run, hand off. Co-lead keeps seven,
    with family duties. (D38 §2; D39)
15. **Key** [D] · Text: contract section 1, revision 2, after Astra's review (task A3). Open: objection A3-O1,
    until stale expression, thumbnail and smart-surface checks fail.

- **Arrows:** `1 -> 2: hands snapshot to` · `2 -> 3: declared reads` · `3 -> 4: actual inputs` · `4 -> 5: sealed
  request` · `5 -> 6: private result` · `6 -> 7: checked result` · `1 -> 8: any step may end in` · `7 -> 8: recheck
  fails` · `12 -> 1: raster instance of` · `13 -> 3: would change` · `14 -> 1: would merge 1 to 7`.
- **Grouping and reading order:** step row 1 to 7 left to right; dark discard bar 8; three blue cards 9 to 11; under
  them the new strip, 12 in teal, 13 and 14 in amber; key bar 15. Step text at least 16 px (RA1 §3 legibility).
- **Legend:** owner label per step (editor, guest, kit, workers) · teal = common · amber = open dispute · green
  fill on step 7 = the only step that changes what the user sees.
- **Status line:** "15 December 2026 · revision 2 in force · revision 3 drafted (D37), not reviewed or voted."

Changed from the present board:

| RA1 | Was | Fixed in box |
|---|---|---|
| 4.1 S | Mark "04 / 06" | Header |
| 4.2 S | "One request, seven steps, one publish" | Title, 12 |
| 4.5 A | Declare with no note on the plan step | 2 |
| 4.9 S | "Every tile covered" as a general rule | 6, 12 |
| 4.15 S | "revised after Astra's third pass" | 15 |

---

## Board E · "05 Where pixels leave" (corrected)

**Purpose.** List every path that shows, samples or writes a picture in each editor, its disposition, and how much of
the list is still unconfirmed.

**Header:** "Craft extensions · Contract revision 2 · Positive list, census open · 15 Dec 2026 · 05 / 09".
**Title:** "Where pixels leave each editor" (kept). **Subtitle:** "Every path takes one of four dispositions.
A path missing here is a design defect, and some are known missing."

1. **Driver** [D] · Runs through the request path.
2. **Frozen** [D] · Saved at adoption, or historical.
3. **Refuse** [D] · Marked, or the operation stops. Includes paths closed for bound placements.
4. **Source scope** [D] · Works on the source by definition.
5. **EffectCraft compositions** [D] · Ten rows, kept from the present board except the queue row: see the change
   table. (D04 §2)
6. **FilmCraft sequences** [D] · Ten rows, kept except direct 8-bit export, now Refuse, not a fifth tag. (D04 §2)
7. **PhotoCraft documents** [D] · Ten rows, kept except layered and flat export. Cache-key rows carry a warning
   mark. (D04 §2; R08b)
8. **Known missing paths** [O] · EffectCraft: seven unlisted (R06), more sinks (R06b). PhotoCraft: at least six,
   two exporting (R08b). FilmCraft: 387 in review.
9. **One test cannot reach all** [O] · A native test effect reaches, misses, unknown: EffectCraft 18, 23, 3;
   FilmCraft 14, 24, 3; PhotoCraft 9, 22, 4. (R11)
10. **PhotoCraft key gap** [O] · The saved receipt changes its own cache key; a swapped build under one id still
    reads as current. (R08b findings 1, 2)
11. **Dispute: census or fixtures** [O] · Clean sheet: bypass list plus one test per route. Co-lead: keep the census
    until bypass and revoke tests pass. (D38 §8; D25 V7)
12. **Rule** [D] · Saved pixels keep a document correct without the plugin. A live placement's export stops rather
    than write a plausible frame.

Rows inside boxes 5 to 7 are table rows, not boxes. Changed rows:

| Editor | Row | Was | Now |
|---|---|---|---|
| EffectCraft | Queue, direct GPU YUV to encoder | DRIVER | DRIVER, receipt per route (L-001) |
| FilmCraft | Export: direct GPU 8-bit bytes | CLOSED for now | REFUSE (closed for bound placements) |
| PhotoCraft | Layered and flat export, batch | FROZEN or DRIVER | FROZEN, DRIVER or REFUSE |
| PhotoCraft | Canvas from cached smart surface | DRIVER + key | DRIVER + key, marked "key gap: box 10" |
| PhotoCraft | Smart-filter stack render | DRIVER + key | DRIVER + key, marked "key gap: box 10" |

- **Arrows:** `5 -> 8: unlisted paths` · `6 -> 8: unlisted paths` · `7 -> 8: unlisted paths` ·
  `9 -> 8: why a test alone misses` · `10 -> 7: weakens two rows` · `11 -> 8: two ways to close`.
- **Grouping and reading order:** legend row 1 to 4; three editor columns 5, 6, 7; a strip of 8, 9, 10, 11 in amber;
  rule bar 12. Tag text at least 13 px; Refuse tags with a darker red outline for contrast (RA1 §3).
- **Legend:** the four disposition colours of boxes 1 to 4 · amber = open, census not complete · warning mark = row
  whose key is in question.
- **Status line:** "15 December 2026 · positive list, not a census (L-022) · three chapter rechecks say revise."

Changed from the present board:

| RA1 | Was | Fixed in box |
|---|---|---|
| 5.1 S | Mark "05 / 06" | Header; census still open (L-022) |
| 5.2 S | "A path missing here is a design defect" alone | Subtitle, 8 |
| 5.5 A | EffectCraft queue to encoder: DRIVER | 5, change table |
| 5.8 S | PhotoCraft export: FROZEN or DRIVER | 7, change table |

Also changed (not in RA1): "CLOSED for now" used Refuse pink as an undeclared fifth tag (RA1 §3; fixed in 3 and 6).
The PhotoCraft "+ key" rows read as safe, but R08b shows the key cannot qualify a saved result and misses the
package build (box 10).

---

## Board F · "09 The first plugin" (new)

**Purpose.** Show the Glow effect as one source file, who supplies what, what must stay explicit, the disputed
counts, and how the same project grows to a temporal effect and an undoable edit.

**Header:** "Craft extensions · First plugin, proposed · 15 Dec 2026 · 09 / 09". **Title:** "The first plugin".
**Subtitle:** "Glow: one file, four typed lines. Proposed; an independent author walk and its review are still
running."

1. **Glow in one file** [P] · One parameter, radius in pixels. Body: take highlights, blur by radius, add as light.
   The template writes the rest. (D38 §4.1)
2. **Today: 14 and 11** [D] · 14 concepts, 11 actions for a ten-parameter colour effect, setup and packaging
   included. (R03 count)
3. **Proposed: 8 and 8** [P] · 8 concepts, 8 actions on the same task. A recount on an SDK that does not exist yet.
   (D38 §4.3)
4. **Co-lead count: 9 and 7** [O] · Same task counted per guide operation: 9 concepts, 7 actions. Defaults are
   inspectable choices, not removed concepts. (D39)
5. **Not yet confirmed** [O] · An independent author walk and a review are running. No count is an improvement
   until a fresh author succeeds. (brief; D38 §4.3)
6. **Eight author actions** [P] · Install tool, new, dev, edit, enable, pack, install the file, enable it. Tests run
   on every save. (D38 §4.3)
7. **Template supplies** [P] · Identity, registration, parameter block, input profile, default labels, four tests:
   two scales, tile seams, repeatability, CMYK refusal. (D38 §4.2)
8. **Kit supplies** [P] · SDK, three host operations, runtime and limits, permission gate, digest, package reader,
   fake host for tests, command-line tool. (D38 §4.2)
9. **Editor must build nine** [P] · Stub, native lane, body call, pin in cache keys, hand-off recheck, state badge,
   profile check, enable switch, dev channel. (D38 §4.2)
10. **User approves once** [P] · Turn the package on. No permission sheet: Glow asks for nothing beyond its input.
    (D38 §4.2)
11. **Stays explicit** [P] · Input profile, units as types, enable, an error is never pixels, exact pin. Hiding
    them changes output or authority. (D38 §7)
12. **Wrong document, plain message** [P] · On a CMYK PhotoCraft document: "Glow can't run here… Nothing was
    changed." Shown before any guest code runs. (D38 §4.1)
13. **Grow: temporal effect** [P] · Add a five-frame window, clock, edge rule, tile kernel: 12 concepts. Not
    offered in PhotoCraft; ramped FilmCraft clips refuse. (D38 §5.1)
14. **Grow: undoable edit** [P] · Add a command: snapshot, layer-edit capability, reason, one change. 10 concepts.
    Denied or stale: nothing commits. (D38 §5.2)
15. **Dispute: the plan step** [O] · Clean sheet drops it except for bodies that pick frames. Co-lead keeps a
    bounded planning call until traces show equivalence. (D38 §2; D39)
16. **Cost, computed not measured** [P] · Three host operations, no guest pixel loops, one body call per changed
    frame. Measured comparison is planned only. (D38 §4.1, §6)

- **Arrows:** `7 -> 1: writes around` · `8 -> 1: runs` · `1 -> 9: needs from each editor` · `1 -> 6: built by` ·
  `6 -> 10: ends with` · `1 -> 12: refused politely` · `2 -> 3: proposed cut` · `4 -> 3: counts differently` ·
  `5 -> 3: must confirm` · `1 -> 13: add one port` · `1 -> 14: add one command` · `15 -> 1: would change`.
- **Grouping and reading order:** centre, box 1 as a code card (show the source with the four typed lines marked);
  left column 7, 8 (supply) and 9 (editor duty); right column 6, 10, 12; top-right a count panel 2, 3, 4, 5 with 3
  outlined as proposed and 4, 5 in amber; bottom row 11, 13, 14; amber 15 and grey 16 as footer cards. Read the code
  card first, then supply, then counts, then growth.
- **Legend:** code card = proposed syntax, compiles nowhere · white = supplied by kit or template · blue = editor
  duty · amber = disputed or unconfirmed · [P] on every number from D38.
- **Status line:** "15 December 2026 · first-plugin guide proposed in D38 · author walk and review running · not
  accepted."

Changed from the present board: new board; no RA1 statement maps to it. RA1 held it back because the author guide
and ladder were not delivered; the ladder (D28) and its check (R28) now are, and D38 gives a guide, so it can be
drawn with every count marked proposed.

---

## Not fixed here, and other findings

- RA1 stale statements on boards 02, 06 and 07 (2.1, 6.7, 7.3, 7.4, 7.6, 7.10, 7.11) and ambiguous 2.3, 2.4, 2.6, 7.8
  are outside this task's six boards. Their RA1 replacements still apply, except 7.11, which went stale with D28's
  delivery at 07:37.
- Board 04 keeps "Bounded probe rounds" and seven steps as revision 2 states them, with the disputes beside them.
  Removing them would pick a side.
- Misleading on present boards, missed by RA1: board 01 "Approve each entry" (approval is per package); board 03
  "Astra 6.3 High" (Medium in the routing rules) and no Fable limit; board 05 PhotoCraft "+ key" rows (R08b); and
  no board carries the "nothing built or run" line, though board 01's header says only "Design proposal".
