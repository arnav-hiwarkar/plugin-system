# R36 · The probes against the common foundation

> **Integrator note (Fable, 15 December 2026).** Task SY1 (Opus 5.5 High, Archbox), returned 07:51 UTC. The five
> probes and the life-cycle test set against [D35](D35-common-foundation.md). The probes find 10 "cannot host" cells
> where D35 has none; every app checked ships a browser build that neither D35 nor D04 mentions. Its reading of
> request kinds ("two ideas, not four") is one input to D04 revision 3. Checked on receipt: no private paths, line
> lengths, links. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task SY1 · pins confirmed by command at 07:40 UTC, all matching the brief: plugins-soundcraft
`5497ed5a0b3b`, wordcraft `26fd9123a6e3`, plugins-anicraft `3466648aa806`, plugins-vectorcraft `c1f389a794fb`,
plugins-materialcraft `589e1e10fc4d`, plugins-lightcraft `b752b5f0501d`; committed docs from plugins-home `572b6c3`
(FOUNDATIONS.md, D04-contract.md r2). Draft D35 sha256
`a2fc4506aec817f82335e664479fb8e9a76610b1aa4946ca2a8b63787c3bfa24`. Evidence: D36a (SoundCraft), D36b (WordCraft),
D36c (AniCraft), D36d (VectorCraft), D36e (MaterialCraft and LightCraft) and D37 (life cycle). **Comparison of
independent reports; source read only to settle disagreements.** Nothing was built or run. Every number is *arith*
(counted or computed here) or *est* (judged).

**D36e changed during this task.** At the start it was complete (34,063 bytes, ends at its §9). It was rewritten at
07:40:33 UTC (33,748 bytes). This report compares the version read at the start. At 07:50 UTC the revised file was
checked: its §2 classes and counts, §5 first failures, §7 lists and §8 demands are word-for-word what is used here.
Only §1.7 and §6 were reformatted.

## 0. Findings in brief

1. Over 89 comparable cells (six hosts, D35's 15 areas): 45 agree, 35 disagree on substance, 9 disagree only by
   definition (S against A, or "no time" against `key.still`/`key.flow`), 1 has no probe row *(arith)*. 60 of the
   89 pairs are D35 columns that D35 marks unverified. In 31 of the 44 disagreements the probe finds more work
   than D35 shows *(arith)*.
2. The probes report 10 **cannot host** cells in these six columns. D35 has none there *(arith)*. Six of the 10
   come from one gap D35 does not mention anywhere: **browser builds.** Every app checked ships one, the three
   primary editors included (§7).
3. Of 23 demanded changes, D35 already contains 2, has 4 in a different form, covers 7 in part and lacks 10
   *(arith)*.
4. The demand for a third request kind (D36a), the demand for a change ticket (D36b) and D37's families are one
   idea at different sizes. D35's profiles are a separate idea, and D35 mixes one set of request duties into a
   key profile (§3).
5. Four places where D35 puts something in the core that its own core test or another document keeps out (§5).

## 1. Cell by cell

**Normalisation.** Each probe item is mapped to one D35 area (table 1a). A cell's probe class is the most severe
class among its mapped items, in the order S < P < A < N < X (D35's own rule: "the dominant work the host still
owes"). A cell counts as n/a only when every mapped item is n/a. Policy exclusions that apply to every host (no
guest network, no arbitrary scripts) are not counted. Probe items that D35 treats as core (life cycle, placement
states) are left out, because D35 puts the core in every cell. Class letters are mapped to D35's: D36a C, D36b X,
D36c B and D36e X → X; D36c A and D36d A → S; D36c W and D36d D → A; D36a X, D36c X and D36d Ø → n/a.

**1a. Area mapping** (item numbers are the probes' own; D36c and D36d rows are named because they are unnumbered).

| D35 area | D36a items | D36b items | D36c rows | D36d seams | D36e rows |
|---|---|---|---|---|---|
| 1 Entry kinds | 1, 2 | 1, 2, 3 | one-input raster entry; motion modifier; paired transition (n/a); depth, notes (n/a) | entry kinds; package availability | entry kinds |
| 2 Reads | 3, 4, 5 | 5 | read stage; previous-drawing sampling (B); session reads | structurals and read stages | reads |
| 3 Results | 6, 7 | 6, 13 | raster formats and result; live rig/geometry result (B) | geometry result and stack; raster stage I/O | results |
| 4 Time | 9 | 7 | time; sub-frame pose (B) | static basis; temporal (Ø) | time |
| 5 Colour, sample format | 10 | none | inside raster formats | format and units | formats |
| 6 Placement, identity | 11, 12 | 9, 10 | placement ownership; durable identity | native placement identity | placement and identity |
| 7 Undo | 14 | 11, 12 | undo semantics; private change, undo, recovery | undo boundary | undo |
| 8 Save, recovery | 15 | 8, 14 | private change, undo, recovery | persistence | save and recovery |
| 9 Consumers, writers | 16–22 | 15–21 | viewer/onion drivers; thumbnails; every writer | canvas, thumbnails; structural writers; raster sinks | consumers and writers |
| 10 UI, tools | 23 | 22, 23 | views and mounts; tools | views and panels; path tools | UI and tools |
| 11 Jobs | 24 | 24 | queued vs live; Jobs | jobs; immutable queued jobs | jobs |
| 12 Permissions | 25 | 25 | permissions | permission identity | permissions |
| 13 Runtime placement | 26 | 26, 27 | runtime mount; browser compute (B) | runtime placement; shader-only (X) | runtime placement |
| 14 Memory, admission | 27 | 28 | admission and leases; memory accounting | geometry admission | memory and admission |
| 15 Receipts | 28 | 29 | writers and receipts | receipt coverage | receipts |
| (16) Derived records | 8 | none | saved and adoptable derived data | saved dependency form | none |
| (17) Parameters, automation | 13 | none | none | none | none |
| (18) Player, event replies | none | none | Test Movie replies (B) | none | none |

**1b. The comparison.** Cell = D35 class → probe class, then the mark: `=` agree; `≠` disagree on class; `~`
disagree by definition only; `∅` area missing on one side. `*` = D35 column unverified at the pin (AC, VC, MC, LC).

| Area | SC (D36a) | WC (D36b) | AC* (D36c) | VC* (D36d) | MC* (D36e) | LC* (D36e) |
|---|---|---|---|---|---|---|
| 1 Entry kinds | P:a → P = | P:t → N ≠ | P:r,v,n → P = | P:v,r → A ≠ | P:n,m → P = | P:r → P = |
| 2 Reads | P:a → N ≠ | P:t → P = | P:r → X ≠ | P:v → P = | P:n → P = | P:r → P = |
| 3 Results | P:a → P = | P:t → N ≠ | P:r → X ≠ | P:v → N ≠ | P:n → N ≠ | P:r → S ≠ |
| 4 Time | P:sm → P = | P:fl → n/a ~ | P:tl → X ≠ | P:st → P = | P:st → P = | P:st → n/a ~ |
| 5 Colour, sample | P:pcm → P = | n/a → none ∅ | P:dc → P = | P:dc → P = | P:sc → A ≠ | P:sc → A ≠ |
| 6 Placement, identity | N2 → N = | N2 → N = | N1 → N = | N1 → N = | N1 → N = | N1 → N = |
| 7 Undo | A → S ~ | A → X ≠ | A → N ≠ | A → S ~ | A → S ~ | N12 → N = |
| 8 Save, recovery | N5 → N = | N8 → N = | N5 → N = | N5 → N = | N5 → N = | N5 → N = |
| 9 Consumers, writers | N3 → X ≠ | A → N ≠ | A → N ≠ | N3 → N = | N3 → N = | A → N ≠ |
| 10 UI, tools | A → N ≠ | N6 → A ≠ (D35 holds) | N6 → N = | A → N ≠ | A → A = | A → A = |
| 11 Jobs | A → S ~ | A → A = | A → N ≠ | A → A = | A → S ~ | A → S ~ |
| 12 Permissions | S → S = | S → P ≠ | S → S = | S → S = | S → S = | S → P ≠ |
| 13 Runtime placement | N7 → X ≠ | S → X ≠ | N13 → X ≠ | N13 → A ≠ (D35 holds) | S → X ≠ | S → X ≠ |
| 14 Memory, admission | P:a → P = | S → P ≠ | P:r → A ≠ | P:v → P = | P:n → P = | P:r → N ≠ |
| 15 Receipts | A → A = | A → S ~ | A → N ≠ | A → P ≠ | A → A = | A → A = |
| (16) Derived records | ∅ → S | ∅ | ∅ → N | ∅ → P | ∅ | ∅ |
| (17) Parameters, automation | ∅ → N | ∅ | ∅ | ∅ | ∅ | ∅ |
| (18) Player, event replies | ∅ | ∅ | ∅ → X | ∅ | ∅ | ∅ |

**1c. Counts** *(arith)*.

| Host | Agree | Disagree (substance) | Disagree (definition) | Missing in probe | Rows D35 lacks | D35 unverified |
|---|---:|---:|---:|---:|---:|---:|
| SoundCraft | 9 | 4 | 2 | 0 | 2 | 0 |
| WordCraft | 4 | 8 | 2 | 1 | 0 | 0 |
| AniCraft | 6 | 9 | 0 | 0 | 2 | 15 |
| VectorCraft | 9 | 5 | 1 | 0 | 1 | 15 |
| MaterialCraft | 10 | 3 | 2 | 0 | 0 | 15 |
| LightCraft | 7 | 6 | 2 | 0 | 0 | 15 |
| **Total** | **45** | **35** | **9** | **1** | **5** | **60** |

D35 marks no cannot-host cell in these six columns; the probes mark 10 (SC 2, WC 2, AC 4, MC 1, LC 1). D35 marks
21 native cells there; the probes 32 *(arith)*. Area 6 (identity) and area 8 (save) agree in all six hosts. Area 13
(runtime) disagrees in all six.

**1d. Settling the disagreements.** "Source" = read here at the pin; "cited" = the probe's citation, not re-read.

- **SC 2 Reads → N (D36a holds, source).** No key routing exists: no sidechain or key-input symbol in
  `plugins-soundcraft/crates/mix/src`; the only sidechain is an internal filter
  (`plugins-soundcraft/crates/dsp/src/plugins/dynamics.rs:58`). D35's P:a covers a track's own input only.
- **SC 7 Undo (definition; D35's A holds, source).** `mix.insert_state` is "Not undoable and not journaled"
  (`plugins-soundcraft/crates/engine/src/cmd/plugin_state.rs:12-21`), so instance state needs work. D36a's S
  judges only the contract text and lists the gap itself (F6).
- **SC 9 and 13 → X (D36a holds, on D35's own text).** A guest in the live monitor needs a callback-safe runtime
  placement. D35 §9 says no measurement exists and leaves the choice to the owner. D35's N7 cell assumes an
  undecided outcome. Record the cell as X until the decision.
- **SC 10 → N (D36a holds, source).** `Panel` is a closed six-member enum
  (`plugins-soundcraft/crates/ui-egui/src/docking.rs:24-31`). D35's evidence cell (`crates/engine/src/lib.rs:628`)
  is the command `execute`, not UI. D35's own N6 ("fixed panels") fits.
- **WC 1 → N (D36b holds, source).** `InlineObject::Field` is a host type evaluated by name
  (`wordcraft/crates/doc/src/para/inline_object.rs:86`); no plugin-owned variant exists. D35's own step W7 assumes
  a plugin element, which is native.
- **WC 3 → N (D36b holds, source).** `new_revision` reuses any record with the same kind, author and timestamp
  second (`wordcraft/crates/engine/src/cmd.rs:205-221`), so a plugin edit merges into the user's revision.
- **WC 7 → X (D36b holds, source).** Undo is a whole-document snapshot (`wordcraft/crates/engine/src/session/
  history.rs:9-20`), and a long-running integration checkpoints once at its first edit
  (`wordcraft/crates/zotero/src/bridge.rs:173-178`). Job units cannot be grouped around interleaved user edits.
- **WC 9 → N (D36b holds, cited and in part source).** Paste reads text, HTML and RTF only
  (`wordcraft/crates/ui-egui/src/system_clipboard.rs:165-175`), so there is no flavour that carries a record.
  Macro replay records any command id (`wordcraft/crates/engine/src/session/run.rs:379`, cited).
- **WC 10 → N (D35 holds, source).** `Pane` is a closed 12-variant enum (`wordcraft/crates/ui-egui/src/
  panes.rs:46-59`). D36b's A undercounts. D35 contradicts itself: its matrix says N6, but its step W3 is marked A,
  and its evidence cell says "Chapter; not verified".
- **WC 12, LC 12 → P (probes hold; design, cited).** Text scopes and opt-in layers (D36b §4). Location privacy is
  enforced natively at export (`plugins-lightcraft/crates/engine/src/export/prepare.rs:71-73`, source).
  D35 marks permissions S in 21 of 22 columns.
- **WC 13, AC 13, MC 13, LC 13 → X (probes hold, source).** Each ships a browser build that depends on its
  engine: `wordcraft/apps/wordcraft-web/Cargo.toml:17`, `plugins-anicraft/src/web.rs:62-92`,
  `plugins-materialcraft/apps/materialcraft-web/Cargo.toml:17`, `plugins-lightcraft/apps/lightcraft-web/
  Cargo.toml:16`. D04 §4 has only desktop options.
- **WC 14 → P (D36b and D37 hold).** The structured-edit admission unit is input and output length plus time (D37 §6).
  D35's S holds only if its amendment 8 is adopted. Even then, the unit is the family's, not the core's.
- **AC 2, 3, 4 → X (D36c holds; time from source).** Evaluation takes `frame: u32`
  (`plugins-anicraft/crates/doc/src/eval.rs:335`), and loop modes fold integer offsets
  (`plugins-anicraft/crates/doc/src/lib.rs:568-572`). D35 assigns AniCraft `key.timeline@1` (exact rational time,
  D13a's five bases). D36c shows that `SourceOrdinal` cannot mean "previous authored drawing" across holds, gaps
  and cycles.
- **AC 7, 9, 11, 15 and VC 3, 10, 15 (probes hold, cited).** All are D35 cells from older chapters. D35's VC
  results cell P:v conflicts with its own §5 rule 2 and its §4.1 VC walk, which both need appearance-stack changes.
- **VC 13 (D35's N holds, cited).** The old in-process loader exists (`plugins-vectorcraft/crates/plugins/src/
  runtime.rs:1`), and D36d's own patch list carries native lines for the cutover. D36d's "A" covers only binding
  the runner.
- **MC 3 → N (D36e holds, source).** `PortKind` is `Gray | Color | Any | Value`
  (`plugins-materialcraft/crates/nodes/src/port_kind.rs:3-9`). D35's MC column also lacks `raster@1` in area 1,
  although the nodes are image nodes.
- **LC 9 → N (D36e holds, source).** View keys hash develop settings with no package or grant generation
  (`plugins-lightcraft/crates/engine/src/media/session.rs:393-397`).
- **LC 7 (agree, source).** D35's N12 matches `CatalogError::PartlyApplied` (`plugins-lightcraft/crates/catalog/src/
  lib.rs:84`). This is the only unverified D35 code that names the exact native fault the probe found.
- **Not settled (A against P, low stake):** VC 1, AC 14, MC 5, LC 3, LC 5, LC 14. The probes cite their seams; D35
  cites nothing for these columns.

## 2. Demanded changes before a freeze

Coverage: **has** = D35 already contains it; **other form** = D35 has it in a different form (compatible or not);
**part** = D35 covers part of it; **lacks**.

| # | Demand | Source | D35 | Compatibility and what is missing |
|---|---|---|---|---|
| a1 | Stream request: armed once, stateful, reset on discontinuity, latency and tail fixed at prepare, one-compare publish per block, output independent of block cuts, rule for several instances per placement | D36a §9.1 | other form | Amendment 10 "Stream schedule", §5 rule 1 (epoch, preroll), U1–U5. Compatible. Lacks: several instances per placement (FilmCraft builds fresh chains, `plugins-filmcraft/crates/render/src/mixer.rs:20-23`, source) and a latency change as a new generation |
| a2 | Name live-audio runtime placement; stop finer than a period; memory admitted per declared instance | D36a §9.2 | lacks | §9 defers to the owner; §5 rule 12 gives only the per-block recheck |
| a3 | Audio consumer rows for FC and SC with a substitute disposition; ids, not slot positions; parameters at content time on an absolute grid; a time grid that divides every accepted rate | D36a §9.3 | part | Has: amendment 11 (FC and EC rows), N2, amendment 12 (integer sample index). Lacks: SC rows, the substitute disposition, the absolute parameter grid |
| b1 | Separate change ticket: document id, base revision, anchors, tracking policy, protection generation, principal; Check = diff validation; Publish = conflict or remap | D36b §9.1 | part | §5 rule 3 and W5–W6 give the anchor and base revision. Lacks the ticket fields and the Check rule |
| b2 | Owners may be host anchors; Animation, SourceStamp, SavedRendition optional by profile; text fallback | D36b §9.2 | has | Amendments 3, 5, 6; W0–W1 |
| b3 | Principal on every published change; Job undo on snapshot-history hosts (lease, separate steps or refusal) | D36b §9.3 | lacks | §5 rule 8 covers records only. Its row "tracked-change … author" must not block a kit principal (§5) |
| c1 | Typed sampling domains: authored, occurrence, source, player; discrete and continuous projections; phase and cycle; previous frame vs previous drawing | D36c | other form, **conflicts** | D35 gives AniCraft `key.timeline@1`, and amendment 2 makes `KeySpace` a closed four-variant enum (§5) |
| c2 | Typed ports and stages, mask, crop and colour, definitions vs uses, opaque retention and receipts on every route | D36c | other form | Shape per port, stage and edge sets, fallback per Shape. Compatible. Lacks the scope of a definition vs a use |
| c3 | Bounded interaction: host-evaluated tool declaration, ordered batches, pen-up processor, one-shot adoption, budgets for interactive vs offline work | D36c | lacks | No tool or gesture section in D35 |
| d1 | Typed artifacts and demands in capture, resolve, admit and check; static dependencies; geometry coverage; per-kind work; a narrow contour profile | D36d | has | Amendments 8–10; `path@1`. D36d's narrower contour profile refuses FigCraft's shared edges, which `path@1` claims |
| d2 | Ownership, stamps and fallback for static and nested occurrences; typed writer hand-off that proves delivery; census | D36d | part | Amendments 3, 5, 11. Lacks receipt coverage through changes of representation |
| d3 | Reconcile D15 and SDK tools: host hit, handle, snap and key declarations; sequence-bounded drafts; one atomic commit | D36d | lacks | Same gap as c3 |
| e1 | Producer-result read basis; typed missing propagation; no caching downstream of a non-ready placement; typed Check per port; dependency sets per output | D36e §8.1 | part | `Need<P>` and Shape-typed Check (amendments 9, 10). Lacks the producer basis, missing propagation and the downstream-cache rule |
| e2 | `Edge { node, port }`; stable graph and node identity; typed last-known shell; host pipeline version and reference units in the profile | D36e §8.2 | part, **conflicts** | Amendment 4 (ports of constraints) is compatible with `Edge`. Placing a host process version in the profile breaks D35's "names no host" rule (§5) |
| e3 | Sealed request = one placement × evaluation, caps per sealed request; a browser tier or recorded refusal | D36e §8.3 | lacks | D35 never mentions browser builds |
| f1 | Every request belongs to one family; arm once, then run to publish per unit | D37 §6 | other form | Profiles plus `schedule: Pull \| Stream`. Compatible, but duties sit inside `key.stream@1` |
| f2 | Declare includes a write scope | D37 | lacks | |
| f3 | Wait and reduce scope only where the family allows it | D37 | lacks | |
| f4 | Run on a thread the family permits | D37 | part | §5 rule 12 (no lock or allocation on the audio thread) |
| f5 | A check over an empty demand fails | D37 | lacks | FOUNDATIONS names the same ambiguity |
| f6 | One atomic hand-off; a refusal by the host inside it ends the request | D37 | lacks | W5 implies it; not stated as an outcome |
| f7 | End once per request **and per arming**; nothing fresh-looking on failure | D37 | lacks | |
| f8 | Host duties: name the real-time threads; check targets itself; a clamp is not a check | D37 | part | X2 test; §5 rule 12 |

Tally *(arith)*: has 2 (b2, d1) · other form 4 (a1, c1, c2, f1), one of them conflicting (c1) · part 7 (a3, b1, d2,
e1, e2, f4, f8), one of them conflicting (e2) · lacks 10 (a2, b3, c3, d3, e3, f2, f3, f5, f6, f7).

## 3. Request kinds: one idea or four

They are two ideas, not four.

- **Idea A: request duties vary by kind.** D36a's stream (arm once, run per block), D36b's change ticket (base
  revision, write scope, principal, check by diff) and D37's families (raster tiles, audio blocks, structured edits,
  each with its own demand, wait rule, completeness, hand-off and undo) all say that one table of states cannot carry
  one set of duties. D37 is the general form. D36a and D36b each name one family.
- **Idea B: data shape.** D35's profiles on three axes (medium, key, signal) say what flows through a port. They are
  silent on waiting, the hand-off, undo and partial results. D35 does carry part of idea A, but in two awkward places:
  duties such as causal state, latency and tail live in `key.stream@1`, and a closed `schedule: Pull | Stream` sits in
  the core binder.

**The smallest set that satisfies all four** (assembled from parts already in the documents, not new design):

1. **One life cycle** with D37's five clauses: freeze, bound, validate, hand off, end once.
2. **Schedule: Once | Armed.** Armed means capture to admit run once, with an arming generation; run, check and
   publish then repeat per unit. Covers D36a's stream, D36e's progressive render and D36c/D36d's gestures.
3. **Result: Evaluation | Change.** These are D04's existing two kinds. Change brings D36b's ticket fields, a write
   scope, one undo step and a hand-off the host may refuse. Evaluation never enters undo.
4. **Shape:** D35's profiles, kept to data, with the duties moved to the families.

D37's three families are then (Once, Evaluation, raster), (Armed, Evaluation, audio stream) and (Once, Change, text).
A tool gesture is (Armed, Change). Each family's duty table (D37 §6) belongs to the schedule-and-result pair, not to a
medium.

**What an author who writes only a picture effect sees:** parameters and one function over tiles. Once and Evaluation
are defaults and are never written. The Shape can come from the types the function takes (`Tile<Rgba32f>` gives
`raster@1 × signal.scene-rgba@1`), and the key from whether the code reads `cx.key()`. D35's Grain example writes
`shape = [raster@1 * (key.timeline@1 | key.still@1) * signal.scene-rgba@1]` by hand. That puts three profile names
on the first-use path, which FOUNDATIONS asks to justify ("Explain any new concept on the first-use path").

## 4. First failures where the same host appears twice

| Host, plugin | D35 says | Probe or test says | Verdict |
|---|---|---|---|
| SC, Tilt EQ / gain-and-filter | **Admit and run** (D04 §4 runner has no deadline rule) | D36a: **Hear** (arming against the mixer), after an adapter-only Place step. D37: **Capture** (no per-block ticket), then Admit | **Disagree.** At the pin, the first failing step is **Place**: `mix.insert` refuses an unknown id through `plugin_info` (`plugins-soundcraft/crates/engine/src/cmd/mix.rs:462`). Against D04 r2 text it is **Capture** (D37). D35 names the third failure |
| FC, Tilt EQ | **Declare** (`Need` has no sample span) | D36a walks no FC step; it reports pull chains with preroll (`plugins-filmcraft/crates/render/src/mixer.rs:20-23`) | **Agree** on the step. D36a adds a later fault that D35 lacks: several instances per placement |
| WC, Grain vs Tidy names | **Bind** (no picture slot) | D36b: **Bind** (`common` not offerable); importer fails at Bind on the result type. D37 (change request): Capture on paper, first unsafe step Check | **Agree** for binding. D37 tests contract text for a different request kind; no conflict |
| VC, Grain vs tint | **Declare**: "a live effect is a closed native id" (`layers.rs:7`) resolved by a native table | D36d: **Capture/Resolve**: no raster lease or working-layout policy for a path/paint stack input | **Disagree; D36d holds.** The effect record is `Effect { id: String, params: Value, visible }` (`plugins-vectorcraft/crates/doc/src/appearance/layers.rs:7-14`): an open string id with JSON params. Legacy Wasm effects already resolve by id (`plugins-vectorcraft/crates/plugins/src/effect.rs:406`). The id is open but has no pin, so save still fails later (carrier N1) |

AniCraft, MaterialCraft and LightCraft have probe first failures (Glow: install or offer, then bind; MC and LC colour
operation: Capture at the pin) but no D35 walk. EffectCraft and PhotoCraft have D35 walks but no probe walk. D37 Walk
C reports that every D04 row fits an EffectCraft raster render. Summary *(arith)*: 4 overlaps, 2 agree, 2 disagree.
In both disagreements D35 mixes "at the pin" with "against the contract". The amendment is to state both, per walk.

## 5. Must-not-absorb, merged

**Merged list** (where it lives · who says it). Mixer topology and delay compensation, with the core carrying only
reported latency · each host's mixer · D36a. Note events, MIDI · audio kinds' wire · D36a. Musical time and tempo
maps · a named clock in a profile · D36a. Speaker sets, ambisonics · audio format profile · D36a. Automation modes ·
host UI · D36a. Dither, loudness · exporters · D36a. Foreign plugin formats, device access · host · D36a, D35 §9.
Foreign-format grammars (OOXML parts, content controls, SBS, MaterialX) · host writers or craft-libs · D35, D36b,
D36e. Index paths and byte offsets · adapter projection; text profile for graphemes · D35, D36b. Tracked-change kinds
and coalescing · host and a text profile · D35, D36b. Lines, pages, glyphs, convergence algorithm · host layout ·
D35, D36b. Styles, numbering, citations, mail-merge rules · host or plugin · D35, D36b. Protection, locks · host
command path · D35, D36b, D37. Snapshot-undo mechanics · host · D35. Exposure and cel editing, loop modes, onion,
bones, skins, palette substitution, player state · AniCraft · D36c, FOUNDATIONS. Topology, boolean tolerances,
shape constructors, symbol overrides, snapping, tessellation, format lowering · VectorCraft · D36d. Graph
scheduling, size inheritance, 256-reference units, seed inheritance, `Any` ports, missing shells · MaterialCraft
and the `graph-node` profile · D36e. Process versions and stage order, the catalogue model · LightCraft · D36e.
Scene, mesh, BVH, lights · renderer · D36e. Draft stand-in policy · host, under "never unmarked" · D36e. Shading
language · not yet · D36e.

**Conflicts: one document puts it in the core, another forbids it.**

| # | Item | Put in the core by | Forbidden or contradicted by | Settlement |
|---|---|---|---|---|
| K1 | A **deadline** resource class in the core admission ledger | D35 amendment 8 ("core ledger over … guest memory, deadline"), which also says "`key.stream@1` adds the deadline class" | D36a §7.1 (device deadlines are a profile and adapter matter); D37 (the deadline is a per-family duty row) | D35 contradicts itself in one sentence. The core ledger names resource classes generically; the armed audio family defines the deadline |
| K2 | A closed `KeySpace = Still \| Time \| Stream \| Flow` in the D22 record frame | D35 amendment 2 (a frame D35 lists as core) | D35 §1's own core test ("adding a profile changes none of its bytes"); D36c (authored and player domains); D36e (producer-result basis) | Make it a `ProfileRef`. Otherwise every new key domain is a core major |
| K3 | A closed `schedule: Pull \| Stream \| Either` in the core binder types | D35 §3 (`PortReq`, `SlotOffer`) | D36e (progressive publication), D36c and D36d (gesture batches); FOUNDATIONS ("optional family contract") | Use Once \| Armed (§3), which is open to families |
| K4 | The host's **process version** in the saved semantic profile | D36e §8.2 | D35 §1 (a profile is required "without naming a host"; "constraint = place") | Put it in the host-owned slot constraint; the Shape stays free of host names |
| K5 | A principal on published changes vs no tracked-change author | D36b §7.2 item 2 (core) | D35 §6 must-not-absorb row ("author, date") | Compatible if the principal is defined as kit authority (entry, digest), not the visible author |
| K6 | Render as "a pure node" | D37 §6 keeps the phrase in the life cycle | D36a §9.1 ("stop defining render as a pure node") | Compatible through D35 §4.2: state is host-owned per (occurrence, epoch); the guest is pure given that state |

## 6. The fourth host

| Host | Raw probe items: X + N / total | Share | Area cells X + N of 15 | Core items challenged (of D35's 12, est) |
|---|---|---:|---:|---:|
| SoundCraft | 2 + 5 / 28 | 25.0% | 6 | 5: life cycle, admission, states, frame, records |
| WordCraft | 2 + 6 / 30 | 26.7% | 8 | 5: gate, life cycle, admission, states, frame |
| **AniCraft** | 6 + 8 / 32 | **43.8%** | **11** | 5: binder, life cycle, frame, records, receipts |
| VectorCraft | 2 + 6 / 26 | 30.8% | 6 | 6: binder, life cycle, admission, frame, records, receipts |
| MaterialCraft | 1 + 4 / 15 | 33.3% | 5 | 6: binder, gate, life cycle, admission, states, frame |
| LightCraft | 1 + 5 / 15 | 40.0% | 6 | 6: binder/versions, gate, life cycle, admission, states, frame |

Shares and cell counts are *arith* from the probes' own tallies and table 1b. AniCraft stresses the foundation most by
cells (11 of 15 at X or N, 4 of them cannot host). By core items the hosts are close (5 or 6, *est*). The graph and
pipeline hosts are the only ones that break the **binder**.

**What a different fourth host would have exposed that WordCraft did not.**

- **AniCraft:** `key.timeline@1` does not fit discrete authored frames, cycles and holds (K2, c1). One shared symbol
  can have two occurrences. Stateful simulation runs across a cycle wrap. Interactive tool streams. Event replies to
  a player. FOUNDATIONS already names AniCraft as the proposed fourth-host exercise and asks for a non-raster edit
  *in addition*. D35 did only the second half.
- **MaterialCraft:** a graph-node slot (`Edge { node, port }`), a producer-result read basis, dependency sets per
  output, typed value results, the granularity of admission caps, and authority for shared library graphs that no
  open document owns.
- **LightCraft:** stage points bound to a process version (K4), privacy reads scoped by field, and one ledger shared
  with native export admission.

WordCraft remains a good choice for the change side. Its own probe found faults D35's worked section missed: Job undo
across user edits is X, plugin and user revisions coalesce, macros and MCP replay plugin commands, the clipboard has
no record flavour, the browser build exists, and the pane enum is closed.

## 7. What nobody tested, ranked by risk to the freeze

Risk ranks by how soon a wrong answer becomes durable bytes or ABI *(est)*.

1. **Browser builds.** Every app checked ships `apps/*-web` with its engine: EffectCraft, FilmCraft, PhotoCraft,
   SoundCraft, VectorCraft, WordCraft, MaterialCraft, LightCraft, TextureCraft, DesignCraft, FigCraft (all `apps/`
   listings, source), and AniCraft (`plugins-anicraft/src/web.rs:62`). That is 12 hosts *(arith)*. D04 §4 has no
   browser option; D35 does not mention one. Three probes flagged four hosts, and nobody read a browser runner design.
   It touches runtime ABI and the matrix row for all three primary editors.
2. **The primary editors have one reader each.** EC, FC and PC columns are verified by D35 alone; no probe re-read
   them. FOUNDATIONS reports 55 of 116 primary seam rows in changed files.
3. **Version negotiation against a real older reader.** D35 §3 is paper. No probe traced an older build, a dropped
   profile major or a rollback (FOUNDATIONS, D179 list).
4. **Collaboration and peer merge (FigCraft N10).** No probe. Affects core frame semantics.
5. **Receipts.** D35 found none in five verified columns; every probe classes them as adapter or profile work on
   paper. The receipt frame is a core item with no seam observed anywhere.
6. **Runtime measurement.** No runner round trip, no interpreter under a callback deadline (D37 U2, D36a §8).
7. **Scale.** Many instances across documents, interactive work against export, memory pressure (FOUNDATIONS
   "Versioning and scale"). No document tested it.
8. **Recompute hosts (GridCraft, SolidCraft N9).** Unread. SolidCraft has 90 of 122 seam rows in changed files
   (FOUNDATIONS).
9. **Foreign-container hosts beyond WordCraft** (PdfCraft 26 of 32 rows changed, NoteCraft) and **MailCraft's**
   synced payload. Unread.
10. **A real 3D scene host.** None exists at these pins (D36e §0). LoopCraft has no source.

## 8. Amendments

**8a. D35.**

| # | Amendment | Supported by | Opposed by |
|---|---|---|---|
| 1 | Add a browser runtime arm, or an explicit refusal per host; mark area 13 X:platform where a browser build exists until decided | D36b, D36c, D36e; source (§7 item 1) | None. D04 §4 is silent |
| 2 | Core types reference profiles instead of closed enums: `KeySpace` → `ProfileRef`; `schedule` → Once \| Armed | D35 §1 core test; D36c; D36e; D37 | D35 amendment 2 and §3 as written |
| 3 | Split request duties (families: schedule × result, D37 table) from data profiles; move causal state, latency and tail out of `key.stream@1` | D37; D36a; D36b; FOUNDATIONS | D35 §1 (three axes only) |
| 4 | Move AniCraft off `key.timeline@1`: a discrete-frame key, or refusal of fractional reads; authored-neighbour and cycle reads as an extension | D36c; FOUNDATIONS ("no loop modes in the common kit") | D35 matrix, AC column |
| 5 | Add a principal (entry, digest) on published changes and a Job-undo rule for snapshot-history hosts; mark WC undo X until chosen | D36b; D37; D36e (LC PartlyApplied) | D35 WC undo A; D35's author row unless reworded (K5) |
| 6 | Add an interaction family: declared host tools, sequence-bounded drafts, one atomic commit | D36c; D36d | None; D35 silent |
| 7 | Add the graph-node slot shape: `Edge { node, port }`, producer basis, outputs, missing propagation, cap granularity | D36e | None; compatible with amendment 4 |
| 8 | Correct the matrix per §1d: SC 2, 9, 10, 13; WC 1, 3, 7, 9, 12, 13, 14; AC 2–4, 7, 9, 11, 13, 15; VC 3, 10, 15; MC 3, 13 and raster in area 1; LC 9, 12, 13, 14. Keep WC 10 at N, and fix step W3 to N | D36a–e; source read here | D35 matrix |
| 9 | Permissions: profile-scoped reads (text scopes, opt-in layers, sensitive fields) | D36b §4; D36e | D35 (S in 21 of 22); D36a, D36c, D36d, D36e MC (S for their hosts) |
| 10 | Census rows: clipboard, macro, MCP and control-channel replay, mail merge, OS thumbnails, Test Movie, library previews, meters, live monitor; add a substitute disposition | D36a; D36b; D36c; D36d; D36e | None |
| 11 | Resolve K1: the core ledger names classes; the armed family defines the deadline | D36a; D37 | D35 amendment 8 wording |
| 12 | Process version and reference units go in the slot constraint, not the Shape | D35 §1; D36e (needs a home) | D36e §8.2 wording |
| 13 | Stack legality: allow later geometry stages on sibling vector operands and affine stages on the raster island; refuse raster-only operands | D36d | D35 §5 rule 2 ("never back") |
| 14 | State whether several instances may serve one placement, with preroll, and treat a latency change as a new generation | D36a; FC source (§2 a1) | SDK D9 "one instance pinned" (cited by D36a) |
| 15 | Give each first failure twice, at the pin and against the contract; SC = Place / Capture; VC = Capture/Resolve | D36a; D37; source (§4) | D35 §4 tables |
| 16 | Add AniCraft (raster stage) beside WordCraft as worked hosts | FOUNDATIONS; D36c | D35 §6 choice |
| 17 | Re-estimate adapter sizes: WC 1,500 against D36b's 2,300; AniCraft 4,350–6,900 in total; VC 2,280 adapter plus 6,200 native (all *est*) | D36b; D36c; D36d | D35 §6 (about 1,500, *est*) |

**8b. D04 §1.**

| # | Amendment | Supported by | Opposed by |
|---|---|---|---|
| 1 | Replace §1 with D37 §6: families, arming, the five clauses and the duty table, with the three families written as schedule × result | D37; FOUNDATIONS; D36a; D36b; D35 amendment 10 | None found; D04 r2 as is |
| 2 | Change ticket: document id, base revision, target and anchors, write scope, tracking policy, protection generation, principal; Check by diff; Publish = conflict or remap | D36b; D37; D35 §5 rule 3 | None |
| 3 | A check over an empty demand fails; Check is typed per family and port kind | D37; D36e; D36d; FOUNDATIONS | None |
| 4 | Admit: waiting and reduced scope only where the family allows; admission at arming for armed families | D37; D36a | None. r2's "wait, shrink tiles" stays for raster only |
| 5 | Run names its thread per family; no waits, allocation or host calls on real-time threads | D37; D36a; D35 §5 rule 12 | None |
| 6 | Reword "a pure node for pixels or samples" as output for one consumer, with host-owned state per (occurrence, epoch) | D36a; D35 §4.2, §5 rule 1 | D37 keeps "pure node" (K6; compatible) |
| 7 | Discard reasons gain "refused by host"; every request and arming ends once; no fresh-looking substitute; a substitute disposition for live consumers | D37; D36a | None |
| 8 | Output does not depend on how the consumer cuts blocks or tiles; several instances per placement allowed with declared preroll | D36a; FC source; D35 U1; D36c | SDK D9 (via D36a) |
| 9 | A sealed request is one placement × evaluation; cumulative caps apply per sealed request | D36e | None; D04 §3's five-frame case fits |
| 10 | Resolve gains a producer-result basis beside "which decode" | D36e; D36c (authored input lease) | None |
