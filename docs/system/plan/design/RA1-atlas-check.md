# RA1 · Atlas boards against the latest claims

> **Integrator note (Fable, 15 December 2026).** Task ATL1 (Opus 5.5 Medium, Mac), delivered 07:41 UTC. A check of
> the seven [Atlas](Atlas.figcraft) boards at home `572b6c3` against the documents: 83 statements, 46 correct, 28
> stale, 9 ambiguous. It also specifies the next six boards. Checked on receipt: no private paths. Fable redraws
> boards 01, 03, 04 and 05 from this list. Tracked in the [register](LIMITS.md) section D.


15 December 2026 · task ATL1 · Atlas and design documents read at plugins-home commit `572b6c3` (branch plugin-system).
Newer private drafts read from the w4 scratch folders: D25 (A6), D27, D24, D11 (PH1), R20 (RD20), D36b, D36c. Every
input in the brief was confirmed by command before reading: the commit exists, `figcraft-cli` reports 0.18.1, all nine
committed documents and seven drafts are present. Reader used: `info` and `export` only, on a private copy.
Nothing was edited, built or run. Review, not a lead position. Verdicts: **C** correct · **S** stale (replacement
given, sized for the same box) · **U** unsupported (no document says this) · **A** ambiguous.

## 1. Frames found

`info` reports one page, 486 nodes in the file (485 on the page), 7 top-level frames, each 1440 × 920. `info` gives
no per-frame node count; the count below is the number of drawn layers in each frame's SVG export (text is outlined,
one layer per text or shape), so it is an approximation.

| Id | Frame (file order) | Layers drawn | Page mark on board | PNG |
|---|---|---:|---|---|
| 2 | 01 System | 52 | 01 / 03 | png/01.png |
| 54 | 02 Workflows | 55 | 02 / 03 | png/02.png |
| 375 | 04 Request life cycle | 82 | 04 / 06 | png/04.png |
| 376 | 05 Where pixels leave | 120 | 05 / 06 | png/05.png |
| 692 | 03 Design team | 75 | 03 / 07 | png/03.png |
| 693 | 06 Where guest code runs | 41 | 06 / 07 | png/06.png |
| 694 | 07 First reviews | 60 | 07 / 07 | png/07.png |

Frames sit in the file in the order 01, 02, 04, 05, 03, 06, 07, not by number. Full transcriptions are in the
companion file ATL1-transcripts.md in the same folder (one row per
statement, board text quoted). Below, correct statements are grouped per board with their source.

## 2. Statements and verdicts

Sources by short name: LIM = LIMITS.md, Q = QUEUE.md, F = FOUNDATIONS.md, D04 = D04-contract.md, all at `572b6c3`;
D25, D27, D24, D11, R20, D36b, D36c = drafts. "Brief" = the checked facts in the ATL1 brief, 07:38 UTC.
Entry format: number and verdict, board text → current truth with source · "replacement text" for the same box.

### 01 System · "One package, three native editors"

- **1.1 S** Page mark "01 / 03" → Atlas has 7 frames (Q § Atlas) · "01 / 07"
- **1.6 S** Execution: "Wasmtime guest or host kernels" → Runtime open (LIM L-007, Q owner decision 5); D11 OD5 proposes
  interpreter for P1–P6 · "Interpreted guest or host kernels (runtime open)"
- **1.8 S** Shared contract: "Snapshot and time → plan and reserve → render or propose an edit → validate → adopt once
  or discard" → Life cycle being split: common part plus per-family parts (F "Challenge the common lifecycle"; D36b
  §9.1) · "Common: freeze authority → bound → validate → recheck → end once. Families add steps."
- **1.9 A** EC / AE029 "Layers, masks and keyframes · Viewer + native queue writer · Save, replay and recover" → AE029
  (Deep Glow 2) is a gate case, not EC's whole offer; "Save … recover" is P3, not yet designed safe (LIM L-002, L-032) ·
  "Save and recover: P3, blocked by R19-O1"
- **1.10 S** FC / PR071 "Timeline, retiming and transitions · Playback + direct export paths · Decode and compare final
  frames" → Direct-byte export is closed for bound placements (D04 §2; D11 P2); ramps refused until the general map (D24
  §7 #1) · "Playback + float export; direct bytes closed"
- **1.11 S** PC / PC035 "Layer, channel and selection · Smart filter + flattened export · Undo and reopen without
  plugin" → Export from a saved result stops until X6 qualifies it (D11 P4; LIM L-031, L-033) · "Reopen keeps saved
  look; export refuses until qualified"
- **1.12 S** Trust boundary: "A stale target, lost permission or failed render must leave the previous result intact." →
  Withdrawn claim 2 (LIM Claims withdrawn; both leads, D25 V1). D04 §1: old result only as a marked stale preview, never
  delivery · "A stale, denied or failed request delivers nothing new: a named state, never old pixels as fresh."
- **Correct (5):** 1.2 All chapters are drafts, 0 accepted; 1.3 F layer table: native editor owns source truth, undo,
  persistence; 1.4 D11 P1 author line: write a pure node in Rust, pack, `craft-ext dev`; 1.5 D11 P1; 1.7 D04 §1 Run row.

### 02 Workflows · "Follow the result all the way out"

- **2.1 S** Page mark "02 / 03" → "02 / 07"
- **2.3 A** AE001 Composite: "Build a reusable transition → Bind foreground and background; Map keys, masks and graph
  edges → Swap two inputs: only the chosen instance changes" → cases.tsv AE001: "keyed composite and two-input
  transition", grade partial; withdrawn claim 1 says no single entry covers it end to end yet · add "partial (D17)"
- **2.4 A** PR041 Denoise: "Use five neighboring frames → Map clip time through a retime; Bound memory and cancellation
  → Trim while previewing: no stale result reaches the export" → Five-frame UHD fit withdrawn (D25 V8; LIM L-014);
  retime refused on animated speed today (LIM L-008; D24 §7 #1) · add "UHD fit unproven (L-014)"
- **2.6 A** Offline fill: "Choose a generated variation → Run a host-owned local model; Keep drafts outside the document
  → Accept once, then reopen: one editable layer, no network" → No qualified model (LIM L-018, D17); choices are L-010;
  phase P9 (D11) · add "no qualified model yet (L-018), P9"
- **Correct (3):** 2.2 F "A menu entry proves only discovery"; 2.5 cases.tsv PC035; 2.7 cases.tsv: local ComfyUI / SD
  backends, blocked.

### 03 Design team · "Two leads, two machines, over twenty agents"

- **3.1 S** Header "Rolling · 15 Dec 2026, 07:15 UTC", mark "03 / 07" → Facts changed after 07:15 (brief 07:38) ·
  restamp at redraw
- **3.2 A** Title "… over twenty agents" → Standing team about 20 to 25; short extra tasks counted separately (brief) ·
  "Two leads, two machines, about 20 to 25 agents"
- **3.3 S** Subtitle "About 10 to 15 agents on the Mac and about 10 on Archbox, counted separately." → Matches Q 07:04
  owner line and D25 §5, but omits the new rule · "About 10 on Archbox, 10 to 15 on the Mac; short extra tasks counted
  apart."
- **3.6 A** Co-lead "Astra 6.3 High / Mac · Feasibility and cross-contract decisions · Equal vote and veto." → Q: "equal
  lead"; "veto" is in no document. Objection protocol (Q) gives a block on named claims, not a veto · "Equal vote;
  objections block named claims"
- **3.8 S** Mac · Architecture: "D27 Where values live (Fable High), D28 Authoring ladder (Fable High), D24 One time map
  (Opus High)" → D27 and D24 drafts now exist, not reviewed (draft headers) · "D27 drafted: lanes plus stub · D24
  drafted · D28 running"
- **3.9 S** Mac · Design: "D08 revision 2, PH1 Release plan, D29 Learned models, all Opus High. Delivered 07:15: web
  build, EffectCraft trace" → PH1 drafted D11 (78 patches, P0–P9); D26 at 07:14 and R06 at 07:16 (Q Delivered) · "D11
  drafted · D08r2, D29 running · D26 07:14, R06 07:16"
- **3.12 S** Archbox · Source: "PS2 Recovery, ids · RD20 Saved results · PX1 PhotoCraft surface · ST1 Seven traces ·
  Opus High and Sol High · No web" → RD20 delivered R20 (draft) · "RD20 done: 21 of 38 channels missed"
- **3.13 S** Pipeline "One question, one owner → private draft → independent check → two lead votes → commit on the
  integration branch" → Q: Fable commits a checked draft as "delivered" first; review and both votes then make it
  "accepted" · "private draft → checked, committed (delivered) → independent review → both votes (accepted)"
- **3.14 S** Machines: "Mac 11 to 13 agents, Archbox 10" → Q: Mac 10 at 07:20 refilling to 13; owner target 10 to 15 ·
  "Mac 10 to 15, Archbox about 10"
- **3.16 S** "4.9 GiB was free with six running; memory is checked at each checkpoint." → Q: 4,875 MiB available, which
  is 4.76 GiB (arithmetic) · "4,875 MiB was free with six running"
- **Correct (8):** 3.4 Q How work moves 3; 3.5 Q seat F; 3.7 Q seat A6; 3.10 Q seats T1b, T3b; 3.11 Q Archbox table;
  3.15 Q Live seats; 3.17 Q How work moves 1–2; 3.18 Q How work moves 1.

### 04 Request life cycle · "One request, seven steps, one publish"

- **4.1 S** Header "D04 R2 · 15 Dec 2026", mark "04 / 06" → Q § Atlas flags the mark · "04 / 07"
- **4.2 S** Title "One request, seven steps, one publish" → Seven steps are the raster family's; split into common and
  per-family parts (F; D36b §9.1) · "Common life cycle, raster family shown"
- **4.5 A** 02 Guest Declare "Name every read · Basis, stage, edge" → D04 §1 (kit runs guest plan); D25 V7.1 proposes
  the plan be optional · add "plan optional (proposed)"
- **4.9 S** 06 Kit Check "Layout, extent, finite · Every tile covered" → Tile coverage cannot check an edit (F; D36b
  §9.1) · "Raster: layout, extent, tiles. Edits: diff check"
- **4.15 S** Key "D04 section 1, revised after Astra's third pass." → r2 took Astra's review in task A3, not a third
  pass (D04 header) · "revised after Astra's review (task A3)"
- **Correct (11):** 4.3 D04 §1; 4.4 D04 §1 Capture row; 4.6 D04 §1 Resolve row; 4.7 D04 §1; 4.8 D04 §1 Run row; 4.10 D04
  §1 Publish row; 4.11 D04 §1; 4.12 D04 §1 Capture and Admit rows; 4.13 D04 §1 rules from A3; 4.14 D04 §1 Placement
  states; 4.16 D04 §6 A3-O1.

### 05 Where pixels leave · "Where pixels leave each editor"

- **5.1 S** Header "D04 R2 · Positive list, census open", mark "05 / 06" → "05 / 07"; census still open (LIM L-022)
- **5.2 S** "A path missing here is a design defect." → True as a rule, but R06 already found seven unlisted EC paths
  and FC's inventory has 387 paths in review (Q backlog, seat RH2) · add "7 EC paths known missing (R06)"
- **5.5 A** EC "Queue, direct GPU YUV to encoder: DRIVER" → D04 says driver with receipt on the accepted plane; LIM
  L-001 says the writer can bypass · add "receipt per route (L-001)"
- **5.8 S** PC "Layered and flat export, batch: FROZEN or DRIVER" → Live filter renders or the export stops;
  saved-result export refuses until X6 (D04 §2; D11 P4; L-033) · "FROZEN, DRIVER or REFUSE"
- **Correct (5):** 5.3 D04 §2; 5.4 D04 §2 EC rows. Tracking, render-queue variants and structural vector export; 5.6 D04
  §2 FC rows; 5.7 D04 §2 PC rows; 5.9 D04 §2 rule.

### 06 Where guest code runs · "Where guest code runs on macOS"

- **6.7 S** Option C "Review says start here · No signing change · What both shipping hosts do today · Slower, ratio
  unknown · Enough for plan and first increments" → Now also D25 V7.7 and D11 OD5: interpreter for P1–P6, runner tier
  only at P7 · label "Release plan starts here (proposed)"
- **Correct (8):** 6.1 Q owner decision 5; 6.2 D04 §4; 6.3 D04 §4; 6.4 LIM Claims withdrawn; 6.5 D04 §4 option; 6.6 D04
  §4; 6.8 LIM L-007, L-026; 6.9 Sources exist at `572b6c3`.

### 07 First reviews · "What the first reviews found"

- **7.3 S** D21, D23: "H.264 takes planes prepared ahead by frame index and size only. Fix: a checked lease per route."
  → D23 split by route: lease or paired terminal digests, X5 decides (Q backlog; D11 P5) · "Fix: lease or paired
  digests, per route (X5)"
- **7.4 S** R08: "24 of 103 citations were off. Stale pass-through can be cached. Web build has no runtime option." →
  R08 header (24 of 103) correct; D26 now proposes a browser worker tier for owner decision 7 · "Web: D26 proposes a
  worker tier (OD7)"
- **7.6 S** R03: "Too many concepts. Nine of ten verdicts say revise. Proposes reads declared on ports and values in
  native property lanes." → Nine revise plus one partial reject (R03 note); D27 verdict: lanes plus stub, not reviewed ·
  "D27: lanes plus stub (not reviewed)"
- **7.8 A** D18, R13c "Three gaps close on paper: layered delivery, open formats, first twenty script operations" (white
  = holds on paper) → GR1-O1 says D04's layered row is wrong on both halves; R13c contradicted two codec statements; R18
  running (Q) · recolour amber
- **7.10 S** D20: "Reuse only if every value the guest saw was recorded and still matches. Today all three editors must
  refuse." → R20: principle accepted, 21 of 38 channels missed; final delivery stays blocked · add "R20: 21 of 38
  channels missed"
- **7.11 S** In work: "D25, D27, D28, D24, D08 r2, D26 web build, D11 release plan, D29, ten source reviews" → D25, D27,
  D24, D11 drafted, not reviewed; D26 delivered 07:14 · "Drafted, unreviewed: D25 D27 D24 D11 · Running: D28 D08r2 D29"
- **Correct (6):** 7.1 Q Honest state; 7.2 Q R19-O1; 7.5 R10 §0; 7.7 LIM Honest state, L-018; 7.9 LIM L-017; 7.12 Q.

### Verdict counts

| Board | C | S | U | A | Total |
|---|---:|---:|---:|---:|---:|
| 01 System | 5 | 6 | 0 | 1 | 12 |
| 02 Workflows | 3 | 1 | 0 | 3 | 7 |
| 03 Design team | 8 | 8 | 0 | 2 | 18 |
| 04 Request life cycle | 11 | 4 | 0 | 1 | 16 |
| 05 Where pixels leave | 5 | 3 | 0 | 1 | 9 |
| 06 Where guest code runs | 8 | 1 | 0 | 0 | 9 |
| 07 First reviews | 6 | 5 | 0 | 1 | 12 |
| **All** | **46** | **28** | **0** | **9** | **83** |

"Veto" (3.6) is the one phrase no document supports; it is counted ambiguous because the rest of its box is right.
The brief's phrase "all three performance claims" maps to the three rows of LIM Claims withdrawn; only the third is
a speed claim. D25 V8 separately withdraws the five-frame UHD fit (L-014). Boards should say "three claims".

## 3. Legibility, from the PNGs

- **Page marks disagree:** 01/03, 02/03, 03/07, 04/06, 05/06, 06/07, 07/07. One scheme ("/ 07") throughout.
- **03:** the "Hard choices" list alternates task and model lines in the same style, so "Fable High" reads as a task.
  Put the model on the task line. "Delivered 07:15: web build, / EffectCraft trace" wraps mid-phrase.
- **03 and 07:** the header and the subtitle give different team counts from the bottom box (10–15 vs 11–13).
- **04:** step text is about 13 px on a 1440 frame; legible at 100 %, not on a projected or phone view. The three
  lower cards leave a third of their height empty; the space could take the common/per-family split.
- **05:** tag text in the right column is about 11 px bold caps; the pale pink REFUSE tags on white have the weakest
  contrast on the Atlas. "CLOSED for now" uses REFUSE pink but is a fifth, undeclared disposition.
- **07:** the "In work now" line wraps with a bullet stranded at the end of line one.
- **01:** the three connectors from the shared contract stop at the card edges and carry no labels; acceptable. No
  arrow ends nowhere on any board. No text overflows a box. Dark bars use teal labels with good contrast.

## 4. The next six boards

Marks: **[D]** decided (both leads or a committed rule) · **[P]** proposed, not reviewed · **[O]** open.

### 08 Four layers, one example row

Boxes:
1. Common kit [P] · "Package, version, permission checks · Budgets, cancel, borrowed lifetimes · One end per request"
2. Optional family [P] · "Typed inputs, outputs, units · Valid operations and checks · Raster tiles, audio blocks,
edits"
3. App adapter [P] · "Maps host ids, clocks, UI intent · Offers only what native can honour · No grant logic here"
4. Native editor [D] · "Source truth, undo, persistence · Rendering and deadlines · Exposes missing primitives"
5. Example row, AE029 glow in EffectCraft [P] · "Kit: digest, grant, budget · Raster: tiles in, tile out · Adapter:
   layer occurrence; EC: lanes, undo, export"
Arrows: 1 → 2 "family contract"; 2 → 3 "offer"; 3 → 4 "native entry and return, incl. rejection"; 4 → 3 "refuse".
Take-away: a host can omit a family without carrying its data model or worker costs.
Sources: F layer table; F "Challenge the common lifecycle"; D36c freeze demands.

### 09 Request life cycle: common part against per-family parts

Boxes:
1. Common [P] · "Freeze authority, consumer, revision · Bound inputs and work · Recheck at hand-off, end once"
2. Raster render [D as r2 text] · "Capture → declare → resolve → admit · Run → tile check → publish once"
3. Edit / change [P] · "Ticket: base revision, anchors, principal · Check: diff validation · Publish: conflict or remap"
4. Audio block [O] · "Deadline per block · No waits or allocs on callback · Underrun rule not written"
5. Discard [D] · "stale · denied · cancelled · failed · over budget · Named state, no fresh result"
Arrows: 1 → 2, 1 → 3, 1 → 4 "family adds steps"; 2, 3, 4 → 5 "any step".
Take-away: only five guarantees are common; "every tile covered" is a raster rule, not a suite rule.
Sources: D04 §1; F; D36b §9.1; D36c freeze demand 3; D25 V7.1 (plan optional, [P]).

### 10 Where parameter values live: lanes plus stub

Boxes:
1. Verdict [P, not reviewed] · "Design L: native lanes plus a small stub · All three editors · Sol skeptic R27 ready"
2. EffectCraft [P] · "Values, keys, expressions: Property lanes · Layer refs: Value::Layer · 16 hold, 19 change, 4 not"
3. FilmCraft [P] · "Values and keys: native Param map · Refs in Slot.refs · 13 hold, 19 change, 7 not"
4. PhotoCraft [P] · "Values: params JSON, constant · Refs added to id_map · 35 hold, 2 change, 2 not"
5. Stub [P] · "Pin, private state · Static values with no lane · No key model, no refs in bytes"
6. Why L first [P] · "L → P later: host-only, lossless · P → L: lossy in FC and PC"
Arrows: 1 → 2, 3, 4 "lane profile"; 2, 3, 4 → 5 "what lanes cannot hold"; 6 → 1 "keeps both doors open".
Take-away: storage is the choice both leads call irreversible, and the draft picks the reversible side.
Sources: D27 §0, §1.3, §6; D25 V7.6 (Astra accepts native lanes); D11 LD2.

### 11 One time map for pictures and sound

Boxes:
1. TimeMap [P] · "One per occurrence · Pieces: Rate, Ramp, Hold, Native · Exact rational ticks"
2. Honest answers [P] · "Held, Many, OutOfMedia, Bracket · Never a plausible single instant"
3. FilmCraft [P] · "General keyed-speed map · Facade first: no change to old projects · Fixes L-008"
4. EffectCraft [P] · "Small bridge fix · Sound vs remap: owner decision"
5. PhotoCraft [D] · "No temporal offer"
6. Transition offer [P] · "Picture and sound sides · Own span, alignment, progress · Refused as a unit (L-009)"
Arrows: 1 → 2 "when not one instant"; 1 → 3, 4 "adopt"; 1 → 6 "both sides read it".
Take-away: previews, export, audio, handles and transitions read one map or they will disagree.
Sources: D24 §0, §4, §7; LIM L-008, L-009; D11 P7 (D24 accepted is an entry condition).

### 12 Saved results: when reuse is allowed

Boxes:
1. Principle [D, D25 V9 with D20] · "Reuse only if every observed value is recorded and still matches"
2. Gap [P, R20] · "21 of 38 channels missed · 13 cannot be re-evaluated without the guest"
3. Proposed rule [P, R20 §7] · "Closed profile only · Digest of every framed message · Rebuild and compare"
4. Refused [D] · "Missing regenerator or changed answer · Dynamic final delivery · Bake or Freeze only"
5. Today [D] · "All three editors withhold delivery · PC export from a saved result stops (P4)"
Arrows: 1 → 3 "made checkable by"; 3 → 4 "any field fails"; 2 → 1 "why it is not enough yet".
Take-away: a saved result is a record of what the guest saw, and is refused the moment one value cannot be rebuilt.
Sources: LIM L-031, L-033; D25 V9; R20 §0, §7; D11 P4, P5.

### 13 Release phases P0 to P9 and the critical path

Boxes (all [P], D11 draft, sizes estimates):
1. P0 Honest native · "No guest code · Fault-injection effect on every route · 14–18 ew"
2. P1 EC private seam · "Interpreter in process · Dev profile, disposable · 25–35 ew"
3. P2 FC replays package · "Same digest, matched outputs · 12–18 ew"
4. P3 First escape from disposable storage · "Save, autosave, recovery keep placements · 15–22 ew"
5. P4 PhotoCraft · "Smart filters; saved-result export stops · 15–20 ew"
6. P5 Qualified delivery · "Receipts per route · 18–26 ew"
7. P6 First supported subset · "Desktop EC, FC, PC · Legacy loaders gone · 10–14 ew"
8. P7–P9 · "Advanced media · Editor extensions · Specialised (size open)"
9. Critical path · "K-01 → K-02 → K-06 → EC-P3 → FC-P1g → FC-P2 → FC-P8 → K-19 → EC-P8 · about 27 ew"
Arrows: P0 → P1 → P2 → P3 → P4 → P5 → P6 → P7–P9; OD9 → P0 "authorise installed runs"; OD7 → P4 "PC slack 6 ew".
Take-away: the first increment ships no plugin code; it proves every route fails closed, and P0–P6 is 110–155 ew.
Sources: D11 §0, §1.7, §2, §8 (78 patches: kit 20, shared 6, EC 16, FC 20, PC 16).

Not drawn (seventh candidate, held): the first plugin. D11 P1 gives author and user steps, but D09 (author guide)
and D28 (authoring ladder) are not delivered, so most labels would be [O].

## 5. What changed this hour · strip for board 01

One row, five cells, each "was → now · source":

| Topic | Was on the boards | Now | Status |
- Team: Mac 11–13, Archbox 10; "over twenty" · About 10 + 10 to 15 standing; short extra tasks counted apart · Owner,
  brief
| Proof | — | Nothing has run in an installed host. 0 accepted | Decided (LIM, Q) |
- Speed: "Tenfold" removed on 06 only · All three withdrawn claims, both leads; UHD five-frame fit also withdrawn ·
  Decided (D25 V1, V8)
| Storage | One opaque placement record | Native lanes plus a small stub | Proposed, not reviewed (D27) |
| Life cycle | One seven-step pipeline | Common part plus per-family parts | Open (F, D36b, D36c) |
| Release | Freeze order only | Phases P0–P9, 78 patches; P0 is native-only | Proposed, not reviewed (D11) |
| Saved results | "Must refuse today" | Principle kept; 21 of 38 channels missed | Review (R20) |

Strip footer: "Drafts above are private and unreviewed until committed and checked. Atlas checked at 572b6c3."
