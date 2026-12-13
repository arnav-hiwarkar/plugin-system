# FR2 · Owner-readability review of the plan README

Reviewer: FR2 (Opus 5.5, medium). Written 13 December 2026, 19:49–19:52 UTC.

**Text reviewed.** `docs/system/plan/README.md` as read at 19:49 UTC, with the lead's X70 edit. It was uncommitted when
read and since committed unchanged as `168ccb4` (same hash). That is 277 lines, and its SHA-256 starts
`ab1cefe0fb5968a2`. A copy is at `~/.cache/FR2-1213/README.snapshot.md`. **Every line number below is from that
snapshot.** Lines from 68 on are one higher than at `b14a001`.

**Method.** I read the README alone first and answered the seven questions from it. Then I checked the linked files
(LEDGER.md, M1, W8, N2, roadmap.md, adapter.md, goals.md) for answers the README lacks. The style bar comes from
`.claude/rules/home-docs.md` and RULES.md: plain words, short sentences, numbers with units and sources. Sentence
lengths were counted with an inline awk/perl one-liner over the snapshot. Each table cell was split at `.`, `?`,
`!` and `;`. Counts are ±2 on cells that contain abbreviations. Nothing ran in any app or repo.

## Verdict

An owner who reads only the README can find what is blocked (4/5) and how to add a study (4/5). They cannot
easily find what was decided (2/5), what each app must change (2/5) or what decides acceptance (2/5). Five
things cause most of the cost:

1. **No summary at the top.** Lines 3–5 say nothing is proven. Then the reader meets 25 lines of commands
   (7–31) and a 2,300-character story of review rounds (32) before any decision.
2. **The decision log mixes statuses.** Rows that are decided, proposed, rejected, redundant and open sit together.
   They are not in id order (X3…X70, then X13, X26, X31, X18, X63, Q16; lines 38–74). One row, X67 at line 65,
   is 5,140 characters long.
3. **Gate names are never defined.** E0–E8, F0–F5, Base, Kit, Preserve, Trust and Text decide acceptance, but the
   README only uses them.
4. **Ids point to text that is not in the README.** X1, X22, X36, X39, X41, X53 and Package C exist only in
   LEDGER.md.
5. **Per-app changes live only in M1.** For 20 of the 22 hosts, the README gives a link and no content.

## The seven questions

The rating scale: 5 means answered directly in one place. 1 means not answered.

### 1. What was decided? · 2/5

**Where:** the decision log, lines 34–74. Also X24 and X41 at lines 87–90.

**Why it is hard:**
- Status is buried in the prose of each cell:
  - "Decided": X42, line 48.
  - "Proposed": X43, X67, X68, X69, X70 (lines 47, 65–68) and D1 (line 49).
  - "Open until the L2 recount": X7, line 50.
  - "Rejected": X48, line 53.
  - "Redundant": X47 and X49 (lines 52, 54).
- The rows are not in id order.
- X67 (line 65) holds 18 numbered amendments in one cell. The current rule cannot be told apart from its history.
- No line says how many decisions are final.

**Smallest edit.** Add this paragraph under `## Decision log`, before the table. The lead should confirm the
status lists against the current table.

> Status at a glance. **Decided:** X3, X4, X5, X9, X10, X12, X23, X33, X40, X42, X46, X54, X55, X57, X58, X60,
> X61, X62, X63, X64, X65, X66, X13, X26, X31, X18, Q16. **Proposed, not decided:** D1 (owner question 2), X43
> (question 5), X67, X68, X69, X70 (the gate-runner rules), X7 (open until the L2 recount). **Rejected or
> redundant:** X47, X48, X49. Each row's evidence and amendment history is in its linked report and in
> [LEDGER.md](LEDGER.md).

**Second edit.** Cut X67's cell (line 65) to the rule as it stands, in about six sentences. Move amendments
(1)–(18) to MX3 or the ledger and link them. Line 272 already says MX3 restates them "without loss".

### 2. What is blocked, and why? · 4/5

**Where:** lines 76–91. The table is direct.

**Why it is not 5:**
- The table cites X36, X39 and X41 (lines 80–82). None of them is a row in the decision log.
- The Owner column says "Package C" (lines 82–83), which the README never defines.
- The two biggest blocks are elsewhere:
  - All implementation waits on the owner (lines 125–139).
  - The EffectCraft and FilmCraft converted rows have not converged in 14 rounds (line 32, X70 at line 68).

**Smallest edit.** Add two rows to the table at line 78:

> | All implementation (batch 1 of W8) | The owner has not approved ADR 0003, reconciled API 4 with goals steps 0–9, or granted push and CI scope (see Before batch 1) | Owner |
> | EffectCraft AE029 and FilmCraft PR071 gates | 14 review rounds, each rejected with 1–5 new faults (CV2–CV23). X70 replaces row patching with symmetry-complete witnesses; round 15 (PX15) is being written | Lead, via the gate runner (X68) |

Also replace "Package C" with "SDK and author-tooling work (Package C in the ledger)".

### 3. What must each app change, and in what order? · 2/5

**Where:**
- Line 94 only links to M1.
- Lines 96–106 give the order for EffectCraft and FilmCraft, then the text pair.
- Line 103: "Later hosts are grouped by shared capability".
- Lines 107–112 give the RV2 recount.

**Why it is hard:**
- 20 of the 22 hosts get no sentence about what they retire, what they keep or what comes first.
- The groups after the text pair are not named.
- Line 103 is 60 words long.
- This is the hard counterexample below.

**Smallest edit.** Add this after line 96. It is condensed from M1 §What each host changes and §Sequence
(M1-adoption.md:7–38, 87–100):

> After the text pair, hosts go in four groups (M1 §Sequence): **image and motion** (PhotoCraft and AniCraft
> first, then LightCraft, VectorCraft, FigCraft); **surfaces and fabrication** (MaterialCraft before TextureCraft;
> CADCraft, SolidCraft, StencilCraft); **records, layout and workbench** (GridCraft, DeckCraft, PdfCraft with
> DesignCraft, MailCraft, NoteCraft, Craft Anything); **audio** (SoundCraft, then LoopCraft). Every host passes
> the same preservation test before old code goes: open a saved file with the plugin absent, edit, save, reopen,
> and show zero starts of retired code. What each host retires: EffectCraft, PhotoCraft, AniCraft, VectorCraft and
> FigCraft drop their wasmi loaders; SolidCraft and Craft Anything drop their Wasmtime WIT loaders; SoundCraft and
> LoopCraft retire CLAP/VST3 scanning only after an approved live and offline replacement; PdfCraft keeps form
> scripts under document trust. The others have no guest loader and gain kit entries only. Native macros, CLI
> batches and command replay stay in every host.

### 4. Which agents could work in parallel, and on what? · 3/5

**Where:**
- Lines 105–106: "At most three agents per batch: two writers … and one independent reviewer".
- Line 114: W8 has 45 packages, a critical path of 30 and parallel pairs.
- Lines 119–123: writer A versus writer B.

**Why it is not higher:**
- The README never lists the pairs.
- The cap appears in the middle of a 60-word sentence about DeckCraft (lines 103–105).
- The per-gate lanes in M1:91–100 are absent.

**Smallest edit.** Add this after line 114:

> W8's parallel pairs (W8:90): 01+02, 03+04, 05+06, 07+08, 09+10, 11+12, 13+14, 15+16, 17+18, 19+20, 21+22,
> 25+26, 31+32, 34+35 and 43+44. Every other package runs alone, so 45 packages take 30 batches. Each batch has
> at most three agents: writer A (kit manifests, locks, the EffectCraft pin, integration), writer B (disjoint
> files, including craft-libs) and one independent reviewer.

Also split line 103's sentence at "At most three agents per batch".

### 5. What gates and benchmarks decide acceptance? · 2/5

**Where:**
- Benchmarks: lines 141–147. These are clear: correct first, then complete and simple, then fast.
- Gates: named at lines 97–100 and 115 (E8, F0–F5, E0–F5, L1) and in Before batch 1. Never defined.
- Converted rows: lines 24–32 and 232–242.
- Owner question 4 (line 161): the cutover speed ceiling.

**Why it is hard:**
- A reader cannot tell what E3 or F2 checks without opening N2 or roadmap.md.
- "Converted row" (line 24) and the two-review rule are explained only as validator mechanics.
- No sentence says "a host is accepted when…".

**Smallest edit.** Add a short section before `## Benchmarks`. Its source is roadmap.md:60–73 and M1:91–93:

> ## Gates in order
>
> **Base** (clean and archived references recorded) → **Kit**, **Preserve** (old saved data survives),
> **Trust** (an install lands Off; consent before use) → EffectCraft **E1** package, **E2** off and code-free,
> **E3** guarded, **E4** compute, **E5** placement, **E6** stack and cache, **E7** every claimed writer, **E8**
> replay and freeze → FilmCraft **F0** off install and separate grant, **F1** save and history, **F2** clocks,
> scale and order, **F3** clip and adjustment, **F4** every writer, **F5** both hosts again on clean installed
> builds → **Text** (WordCraft, DesignCraft). A host is accepted for cutover when its gates pass in the app, its
> converted rows pass `--gates` with two accepting reviews, and BM1's verdicts hold: correct, then complete and
> ≤2,500 adapter lines, then fast enough against its own native control. None has passed (line 4).

### 6. What must the owner decide now? · 3/5

**Where:** lines 125–139 (Before batch 1) and 149–196 (14 questions).

**Why it is not higher:**
- Line 135 says "Decide questions 2, 5 and 10 below now".
- Questions 11–14 were added later (lines 189–196) and are not marked now or later.
- The largest decision is item 2, at line 131: reconcile API 4 with goals steps 0–9. It is not a numbered
  question.
- Question 9 (line 179) repeats Before-batch-1 item 4 (line 136).
- The goals deadlines are scattered:
  - Line 131 gives the serial 4 date (21 December 2026).
  - goals.md:16 says the signed catalogue expires 2026-12-28 05:34:59Z. The README does not say this.
- The recommendations average about 60 words. Item 9 opens with a 65-word sentence (line 179).

**Smallest edit.** Replace line 135 with this:

> Decide now, before batch 1: Before-batch-1 items 1 and 2, then questions 2, 5, 9 and 10. Decide at interface
> review: question 8 and X42's record. Decide before the gate that needs them: 1 (before any retirement), 4
> (before cutover), 6 and 7 (before release), 3 (after F5), 11–14 (before the gate credit of X26, VC010, FG062
> and AC116 counts). Deadlines: catalogue serial 4 by 21 December 2026; the current catalogue expires
> 2026-12-28 05:34:59Z ([goals](../../goals.md)).

### 7. How do you add another app, or another 100 products? · 4/5

**Where:** lines 244–276. The steps are concrete, with file paths and exit codes.

**Why it is not 5:**
- The recipe covers the planning study only: the join, seams and gating rows. Adopting the app is a separate
  path through an M1 row, an adapter level and gates. The README does not say so.
- Step 2 (lines 253–259) is six sentences long.
- "100 products" and "100 sequential workflow IDs" are used as if they were the same thing.
- Step 8 (lines 270–276) needs X66 and X67 to make sense.

**Smallest edit.** Add this after line 248:

> This adds a planning study: a 100-row join of the app's products to SDK operations, its seams, and its gating
> rows. It does not adopt the app. Adoption adds an M1 row (retire, keep, first test), picks an adapter level
> (L0–L3, [adapter §8](../adapter.md#8-levels-l0-to-l3)) and passes the gates above.

## Hard counterexample

**Question:** "What does PhotoCraft (or any host after FilmCraft) retire, what saved data must survive, and what is
its first falsifiable test?"

**Where the answer is:** only in [M1](M1-adoption.md), lines 15–38 (the table under §What each host changes). For
PhotoCraft, the README says only "Start PhotoCraft and AniCraft" at the suite stage, and only by implication through
the M1 link (line 94). For example, these facts are in M1 and not in the README:
- PhotoCraft must replace "wasmi 2.0.0 pixel and Smart Filters" and keep "native action playback, droplets and
  picker-owned SVG round trip".
- SoundCraft retires CLAP/VST3/AUv2 scanning only "after an approved replacement for live and offline work".

**README sentence to add:** the paragraph under question 3 above.

**Second counterexample:** "What is X1, which owner question 2 asks about?"
- Owner question 2 (line 156) asks about "X1 with D1".
- X1 is defined only at LEDGER.md:434: "First SDK is specified at final-system size (65 kinds, 46 extensions, 212
  limits). Ship a minimal core…".
- The same holds for X22 (question 3; LEDGER.md:452), X36 (question 1 and line 80; LEDGER.md:466), X39 (line 82;
  LEDGER.md:472), X41 (lines 81, 90; LEDGER.md:474) and X53 (line 104; LEDGER.md:486).

**README sentence to add** after line 36, the table header:

> Ids cited elsewhere on this page but kept only in the ledger: X1 (the first SDK was specified at full size; D1
> proposes a minimal core), X22 (browsers now list JSPI; D48 keeps web sessions closed), X36 (EffectCraft scripts
> and FigCraft already reach the network), X39 (`scene@1` withheld, 12 EffectCraft rows need it), X41 (live audio
> missed a 100 µs block, 2.87 ms max), X53 (DeckCraft and PdfCraft need up to 85 missing operations). See
> [LEDGER.md](LEDGER.md#outstanding-objections).

## Terms used before they are defined

The line is the term's first use. Each definition is one line, ready to paste into a short glossary after line 5.
Sources are in brackets.

| Line | Term | One-line definition to add |
|---|---|---|
| 1 | API 4 | The next plugin interface this plan designs. API 3 is goals step 5 (goals.md:35) |
| 4 | host delivery gate | A gate (E0–F5 and later) that passes only when the real app runs the plugin and the check passes |
| 22 | study, join | One host's table that maps 100 sampled products to SDK operations, seams, permissions and a test (joins/README.md) |
| 22 | null outcome | What a do-nothing plugin leaves, so the test can tell it from a working one |
| 23 | seam | A named place in an app's code, at a pinned commit, where the adapter connects |
| 24 | converted row | A join row whose test is rewritten as cases with exact inputs, outputs and a held draw; status ends `+converted` (joins/README.md:41) |
| 25 | gate manifest (`gates/<study>.tsv`) | The list of converted rows a gate needs, each with its line hash and two accepting reviews |
| 27 | oracle | The independent reference that computes the correct output for a case |
| 28 | post-freeze draw, held case | An input chosen after the row is frozen, so a plugin tuned to known inputs fails (X65) |
| 29 | cold receipt | A record, hashed by the runner, that output came from a fresh dispatch and not a cache |
| 32 | round, stop condition | One rewrite of a converted row and its two reviews; the stop condition is the point where reviews find no new fault class |
| 32 | observable (`obs.*`) | A fact the gate runner itself records in the app (which compositor drew a plane, which file fields were written) (RN1, X69) |
| 36 | X, D, Q ids | Decision and question ids from the ledger; worker reports use letters plus numbers (CV = pixel confirmation, RB = row review) |
| 49 | profile; `raster.effect`, `asset.preset`, `text.checker` | The three plugin kinds in the first kit; a profile is the qualified subset one host offers |
| 50 | L1, L2 (adapter levels) | How much of the kit an app wires: L0 slots and window, L1 processors and sinks, L2 document and commands, L3 elements (adapter.md:1736–1741) |
| 50 | E8, F5 | Last EffectCraft gate (replay and freeze) and last FilmCraft gate (both hosts on clean builds); see the gate list proposed under question 5 |
| 51 | Kit gate, Trust | The kit's own checks after Base, and the gate for install-lands-Off and consent (roadmap.md:68,70) |
| 57 | O12, O13, O17 | Owner items in the needs work: O12 network broker, O13 licence files, O17 licence policy (N3) |
| 63 | sink | Every place a plugin's output ends up: viewport, preview, export, saved file |
| 64 | receipt | A hashed record of an input and output that the verifier recomputes |
| 66 | gate runner | The proposed program that drives the app, draws held inputs and records observables, instead of row text (X68) |
| 82 | Package C | The SDK, author tooling and UI work package (LEDGER.md:86) |
| 97 | writer proof | One plugin's output written through each app's native file writers and read back |
| 101 | L1 slice, text pair | The first L1-level proof across EffectCraft and FilmCraft; WordCraft and DesignCraft as the second pair |
| 113 | batch | One step of W8's 30-step build order, with at most two writers and one reviewer |
| 131 | Tier 2 | EffectCraft's CI tier named in goals step 1 (goals.md:29) |
| 158 | D48, JSPI | D48 keeps web session entries closed; JSPI is a browser feature for suspending Wasm |
| 164 | Rule K | Plugin panels get no direct key, text or IME input (X43, proposed) |

I did not verify the O12/O13/O17 and Tier 2 definitions beyond the cited lines. The lead should check them
before pasting.

## Sentences over 40 words

**Prose: 12 sentences.**

| Line | Words | Opens with |
|---|---|---|
| 24 | 44 | "`--gates <study>` checks that every converted row…" |
| 32 | 55 | "CV16 and CV17 rejected round 11…" |
| 103 | 60 | "DeckCraft and PdfCraft keep their checker subsets…" |
| 108 | 45 | "What it proves does: EffectCraft's 100-case claim…" |
| 143 | 42 | "Order of verdicts: correct and installed first…" |
| 179 | 65 | "W8 owner gates before implementation…" |
| 195 | 42 | "AC116 (added 19:42 UTC): how is a placement's random seed…" |
| 196 | 45 | "**Recommend:** adopt that formula as a kit rule…" |
| 224 | 42 | "After the second rewrites, reviews still found…" |
| 226 | 43 | "So acceptance cells are drafts (X54)…" |
| 237 | 54 | "RN1r then found that 7 of those 8 observables…" |
| 271 | 42 | "With a file:line at the app pin, list every route…" |

**Table cells: at least 13 sentences.**

| Line | Words | Row and opening |
|---|---|---|
| 47 | 46 | X43, "Rule K, narrowed by S3…" |
| 51 | 47 | X46, "The Kit gate now checks it…" |
| 60 | 63 | X61, "Every host decoder of package or plugin bytes…" |
| 65 | 41 | X67, amendment (10) |
| 65 | 59 | X67, amendment (14) |
| 65 | 61 | X67, amendment (15) |
| 65 | 61 | X67, amendment (17) |
| 65 | 54 | X67, amendment (18) |
| 66 | 43 | X68, "Build now: …" |
| 67 | 69 | X69, "RN2r (second model) adds destination custody…" |
| 68 | 115 | X70, "A converted row closes a fault class by symmetry and completeness…" |
| 73 | 46 | X18, "FilmCraft `layers@1` reads only a host-picked clip…" |
| 214 | 105 | AP list, "AP2 host verdicts and second sources; then one second source per host…" |

The cheapest fixes:
- **Line 179:** split it into three questions: three-fork push, craft-libs push, and CI gate.
- **Line 68 (X70):** list the four rules as (a)–(d), one sentence each.
- **Line 214:** turn the AP list into a list: one host, source and verdict per item.
- **Line 32:** move the round-by-round story to the ledger. Keep: "SoundCraft SC038 gates. EffectCraft AE029 and
  FilmCraft PR071 have failed 14 rounds; X70 changes the approach; round 15 is being written (PX15)."

## Other readability faults

- **Repeated statements.** The X54 review rates appear three times: line 55, lines 224–226 and line 110. RV2's
  41/42/35 counts appear at lines 108–110 and in Blocked. Keep one copy and link to it.
- **Draft markers.**
  - Line 5 says the page is a draft until P5.
  - Line 151 says "(15:12 UTC)", inside a parenthesis that cuts the sentence apart.
  - Lines 189–195 carry "added HH:MM UTC" stamps.
  - The owner needs none of these to decide. The timestamps belong in the ledger.
- **Stale numbers.** Line 234 says "FilmCraft PR071 and EffectCraft AE029 are at round 13". Line 32 says round 14
  was installed and rejected.

## What I could not verify

- The decided/proposed sort for question 1 is my reading of each row's wording. The lead should confirm it.
- The definitions of O12/O13/O17, Tier 2, "sink" and "writer proof" are inferred from the cited files, not from
  an owner statement.
- The README changed while I worked: the lead added X70 at 19:49. Later edits may move the line numbers. Use the
  snapshot hash above.
