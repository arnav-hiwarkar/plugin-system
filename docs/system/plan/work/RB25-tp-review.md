# RB25 · Blind review of WC002 round 4 and DC063 round 3 (editing and layout)

**Reviewer.** RB25, Opus High. **Time.** 18:19 to 18:27 UTC on 2026-12-13 (`date -u`).
**Scope.** IME, tracked changes, Undo and Redo, selection and grant lifetimes, protected ranges, RTL,
threaded reflow, overset, failed-draft rollback, warm retry and reopen.

**Rows reviewed.**

| Row | File | Hash printed by `xtask joins docs --hash` |
|---|---|---|
| WC002 round 4 | `P07-wordcraft-gates/wordcraft.tsv` | `6fadf82b1c720cc7` (matches the brief) |
| DC063 round 3 | `P08-designcraft-gates/designcraft.tsv` | `5dc3418d6756f33f` (matches the brief) |

I read each row in full before its report. Pins: WordCraft `286aa1442625`, DesignCraft `3352c3c78dcb`,
read with `git --no-lazy-fetch show`.

## Result

Both rows are rejected. Each admits at least one wrong implementation that passes every case, held
clause and null.

| ID | Row | Wrong implementation that passes | Clause it slips past | Evidence tag |
|---|---|---|---|---|
| F1 | WC002 | IME composition is located with tracked deletions dropped from the offsets | I and the H IME copies: no IME fixture has a tracked deletion | source plus hypothesis |
| F2 | WC002 | Checker exclusion and language are read from direct run properties, not resolved through styles | N, Hh, Y and G all use direct formatting. X holds styles fixed | source |
| F3 | DC063 | A language-role cache is keyed on (StoryId, `Story::rev`). Undo restores the counter | X: Undo and a second value run only on the final class A | source |

The Unicode, byte and feasibility claims I checked all hold (see "Measured"). Every wrong
implementation listed by RB15 and RB16 is now rejected by a clause in the row itself (see "Earlier
findings").

## F1 (WC002). IME over a tracked deletion is never exercised

**Source.** WordCraft keeps two coordinate systems for IME text.
- The model uses stored offsets.
- The IME surface uses visible logical text with tracked deletions hidden. See
  `crates/doc/src/ime_text.rs:491–503` (`tracked_deletions_are_hidden_and_offsets_still_map`:
  stored 5 maps to visible 2) and `crates/ui-egui/src/keys/ime.rs:177–178` ("The counts are over the
  visible logical text: tracked deletions are hidden").
- Without a tracked deletion before the composition, the two systems give equal numbers.

**Wrong implementation (hypothesis about adapter design; the coordinate split is source).** The host
reads the composing range in visible coordinates and compares it with the check window and the
approval evidence as if it were in stored coordinates.

**Why it passes.** Every IME fixture lacks a tracked deletion in its paragraph:
- I uses `the the end` and does not set the tracking state.
- H runs its IME copies "with native tracking off for the entire preedit" on fixed `the the`.
- W1 and X-A use tracking but have no composition ("active composition off").

So the visible and stored offsets are equal on every IME input, and the wrong mapping yields the same
deferral, `Busy` and `Retired` outcomes.

**Failing input the row lacks.** Take stored text `zz ` + an existing tracked deletion `XXXXXXXX`
(8 bytes, prior author) + `the the end`. Select the check window [11,18) (`the the`). Start a
replacement preedit over the first `the`: stored [11,14), visible [3,6). The wrong host maps it to
stored [3,6). That lies inside the deleted run and outside the window. It then dispatches during
composition and lets a current approval for [14,18) through the IME guard. The row requires a
deferred check and `Busy`.

**Answer to the brief's first counterexample.** Yes: a host that mishandles composition when tracked
changes are present is never exercised. The row does not say so.
- The refusal column says "live IME" without qualification.
- O says "Defer a window that intersects composition" without qualification.
- H's open list (shipping parity, .wcraft, L0, V1/V2, moved cells, DesignCraft, full pair) omits it.

Turning tracking off fixed RB15 F2b's contradictory commit expectation. Deferral, `Busy` and the cancel
branch do not need a commit expectation, so they can run with tracking on.

**Minimal text fix.** Add to H: "On a separate fresh IME copy with tracking on, put an existing tracked
deletion by another author of 4–12 drawn bytes before the window. Check the window [d+3, d+10) of
`zz ` + deletion + `the the end`. Start a replacement preedit over the first `the`. Require zero
dispatch, `Busy` at the guard for a current approval of the second overlap, and `Retired` on cancel.
Run the cancel branch only." If the lead prefers a declared limit instead, add "IME in paragraphs
with tracked changes" to H's open list. Also scope O and the refusal column to paragraphs without
tracked changes.

## F2 (WC002). Exclusion and language are never tested through styles

**Source.** `crates/layout/src/para/proof.rs:3–5` says a run's language is "resolved through the
styles: the document default, paragraph and character styles, direct formatting". Lines 13–23 build
`skip = no_proof || hidden || link` from `doc.styles.resolve_char_in(style, table, c)`, not from the
run's own `CharProps`. `crates/engine/src/cmd/tools/actions.rs:36–71` edits `lang` and `noProof` on
runs, and with `default: true` it edits `styles.default_chr.lang` and the Normal style instead.

**Wrong implementation.** The adapter computes exclusion and roles from the run's direct `CharProps`
only (`c.no_proof || c.hidden || c.link`, `c.lang`).

**Why it passes.**
- X N uses `review.language noProof`. That is a direct run property.
- Hh uses a native hidden run and Y a native hyperlink. Both are direct.
- G changes the second word's role directly.
- Nothing applies a character or paragraph style that sets `noProof`, hidden or `lang`.
- X says "Hold exact … fonts, layout and styles", and every input outside the closed list is uncredited.

So a cold paragraph whose character style carries noProof is checked by the guest. WordCraft's own
proofing skips that paragraph.

**Cache form, the brief's third counterexample.** Paragraph equality (`para.rs:45–54`) and the
paragraph change counter (`Paragraph::rev`, `para.rs:41–43`) both ignore `doc.styles`. So a
per-paragraph checker or projection cache keyed on either one goes stale after a style-definition
edit that turns on noProof. A noProof toggle on a neighbouring run in the same paragraph is caught by
X N, because it changes `runs`. A style-definition change is not caught: it is held fixed, and H's
open list does not name it. DC063's open list does name "style-definition … edits"; WC002's does not.

**Minimal text fix.**
1. Add to O: "WordCraft exclusion and roles use the style-resolved run properties of
   `proof_runs`." This makes the cold rule normative in the row.
2. Add an X class `St`: on a separate `the the` whose second word carries a character style, change
   only that style definition's noProof from false to true. Paragraph bytes and runs stay unchanged.
   Expect `the ` with (true,false) and []. Add `St` to the closed list.
3. Alternatively, keep `St` out of the walk but add one cold case with a style-applied noProof, and
   name style-definition edits in H's open list.

## F3 (DC063). Undo plus a second value runs only on the final class

**Source.** `crates/doc/src/story.rs:569–586` (`format_chars`) changes character formats and then
`self.rev = self.rev.wrapping_add(1)`. That is a per-story +1 counter. The row asserts that Undo
restores it: X-A says "the two committed adoptions reach the same story counter r0+1 from restored
r0 on the same StoryId", and D3 relies on the same fact.

**Wrong implementation.** The host keeps the bytes and the tracked omissions fresh. It caches the
per-story language-role map keyed on (StoryId, `Story::rev`).

**Why it passes.**
- **A.** Both tracked branches share uniform en-US roles over the same underlying source bytes,
  because a tracked deletion keeps the bytes. The stale role map at r0+1 is identical to the correct
  one, and A's byte, omission and layout checks still catch every byte-cache collision.
- **G.** G runs once forward: en-US to the drawn fr-FR or de-DE, at a new counter rg+1. It is never
  undone. Each draw's other language value is unused; the report's draw table shows one "G new role"
  per draw.
- **The failing walk.** G with Undo (back to rg), then the other language (rg+1 again), would
  dispatch the stale role. The row's own rule "A language change counts at actual dispatch" would
  fail it.

This is MX1 class "Undo restores a counter and the alternative is missing or collides"; MX1 notes
that "other histories remain possible". The rows meet X67 amendment (9) to the letter: "The walk ends
with an Undo followed by a different value of the undone class." They do not answer the brief's
second counterexample. The Undo-then-other-value step exists for A only, not for every edit class.

On the other parts of that counterexample:
- **Frame relink** is frozen and declared uncredited ("Freeze F1–F3 frame chain … Other layout
  inputs … stay uncredited"). That is acceptable.
- **The overset edge** is crossed both ways under A: Accept clears it and Undo restores it, on the
  base and tail plates.
- **Direction.** D1 fixes overlap 1 then 2. The reverse comes only from the seed: draws a, c, f and g
  choose 2 first. I found no direction-dependent wrong implementation.

**WC002 is not affected by this mechanism.**
- `Paragraph::rev` comes from a global `fetch_add` (`crates/doc/src/para/run.rs:27–28`), so a new
  edit after Undo never reuses a value.
- `Session::undo` calls `touch()`, which advances `Session::rev` (`session/history.rs:229–254`,
  `session/query.rs:101–104`).
- The natural WordCraft counters therefore do not collide.

**Minimal text fix.** In X on both DesignCraft routes, after G's kept edit also run "Undo G, compare
the first delivery, then apply the other language value and compare the actual dispatched role over
[4,7)". More generally, apply Undo plus a different value to every pre-final class whose native edit
advances `Story::rev` by one (W, S, G, M). For M, add a third drawn canary length.

## The brief's third counterexample on DC063

DC063 has no native noProof. N and K are "frozen scoped adapter" inputs. Hh uses `condition.options`,
which leaves the story bytes unchanged; X Hh fails a story-byte-keyed cache on the forward edit. Its
open list names style-definition edits. I found no passing wrong implementation here.

## Earlier findings (RB15, RB16) against the row text

| Earlier wrong implementation | Rejecting clause, now in the row |
|---|---|
| Projection joins through a tracked deletion (RB15 F2a) | O hard-gap sentence; W1, D1 and X-A fresh check after Accept and Undo |
| IME commit expectation contradicts O (RB15 F2b) | H tracking off. This closes the contradiction but leaves F1 |
| noProof, hidden or protection ignored (RB15 F3) | X N, Hh, K (and Y in WC002) |
| Flags and window cache (RB15 F3) | C3's nine warm calls, X F and V |
| Language-role and Undo collisions (RB15 F3, F1 layout) | X G forward; X-A; DC063 D1, D3 and F2 start s+8 versus s+4. G's own Undo is still missing (F3) |
| Previous token alone folded (RB16) | C1 `the THE the` |
| Flags checked only at both ends (RB16) | C3's two one-sided windows |
| 129-word preflight (RB16) | C4's 775-byte page of 130 words |
| Unicode simple fold (RB16) | H `aς aσ` → [] |
| Display-only substitution (RB16) | R's second display negative |
| Same-position separator cache (RB16) | X S |
| Retained DesignCraft asset (RB16) | D2 pinned icon asset on P4 |

## Measured

**Probe.** A dependency-free Rust probe at `~/.cache/rb25-1213/probe`, built with
`cargo run --offline -j 3`, rustc 1.99.1, `char::UNICODE_VERSION` (17, 0, 0). It implements O as
written. Results:
- All C1 positives and empties match, including `ᾳ ᾳ` (0,4,9), both Hangul forms, decomposed and
  mixed `café` → [] (U+0301 is not alphanumeric), and the four whole lists.
- There are 24 non-U+0020 whitespace scalars, and C2's three lists hold for all of them.
- C3's nine pieces give the stated flags and lists.
- C4: 773 bytes and 128 tuples ending (762,767,773); 779 bytes with a 129th tuple; 775 bytes with
  130 words and 128 tuples ending (764,769,775).
- C5: [(7,10,14)] and [(4,6,9)].
- Hidden twin: [(0,2,5)].
- H shifts for p, q in 1–12: emoji gives p+5. Decomposed `é` gives q+4. I checked from the row's
  bytes that its `é the the` is U+0065 U+0301.
- X results: W, N, V and F lists; M gives [] and [(1,4,8)]; both A cuts give [].
- D1: (8,11,15), (12,15,19). D5: [(0,2,5)] and [(4,7,11)].

No disagreement with Rust's `char::is_whitespace` or `char::is_alphanumeric`.

**Feasibility.** I spot-checked all eight draws in both reports against H's joint constraints and
found no violation:
- p+5 ≠ q+4;
- accented pairs differ in exact bytes, and each second word has an ASCII capital;
- canaries are 4–12 bytes with different lengths;
- the IME word is distinct from the triple and the canaries;
- tags are 4–12 digits, and the style digits are permutations;
- DC063 prefix and tail words are disjoint, with s = 4 or 8 and F1 = 6(s+4)+3 pt = 51 or 75.

I did not rerun the writer's 41,000-comparison X admission sweep.

**Gate-time executability (nit, not decision-changing).** The report itself says a manual gate review
"would exceed a practical session" (248 kept edits in WC002 alone). The clauses can be executed only
by an automated driver with transcripts. Consider the split the report proposes.

## Not verified

- No installed kit route, EffectCraft slot, WordCraft or DesignCraft adapter, IME, history, writer,
  layout, PDF or reopen run.
- F1's adapter coordinate mistake is a hypothesis about an unwritten adapter. The two coordinate
  systems are source facts.
- `Story::rev` restore on Undo is taken from the row's own A and D3 text. I did not trace
  DesignCraft's Undo code.
- Whether DesignCraft's IME surface hides tracked deletions: at the pin `ime_text_context`
  (`crates/engine/src/tooling.rs:649–676`) exposes the stored `story.text`. So I found no
  DesignCraft analogue of F1.
- Whether WordCraft's G fixture takes en-US from styles or from direct formatting: the row does not
  say.

Verdict WC002: reject 6fadf82b1c720cc7
Verdict DC063: reject 5dc3418d6756f33f
