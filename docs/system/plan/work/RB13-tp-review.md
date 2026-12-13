# RB13 · Blind review of the text-pair rows WC002 and DC063 (editing and layout side)

**Reviewer.** RB13, Opus High. **Time.** 17:16 to 17:26 UTC on 2026-12-13 (`date -u`).
**Objects.** WC002 round 2 in [P07 wordcraft.tsv](P07-wordcraft-gates/wordcraft.tsv) and DC063 round 1 in
[P08 designcraft.tsv](P08-designcraft-gates/designcraft.tsv). I read each row before its report. Then I read
RB11, RB12, the X66 status row in [joins/README.md](../joins/README.md), `roadmap.md` "The text pair" and
`document-api.md` §6 and §7.5. Pins were read with `git --no-lazy-fetch show`: WordCraft `286aa1442625` and
DesignCraft `3352c3c78dcb`.

**Hashes (measured).** `xtask joins docs --hash wordcraft WC002 …/P07-wordcraft-gates` printed
`80af48d69403dabf`. `--hash designcraft DC063 …/P08-designcraft-gates` printed `2189aa47b0cc9a6c`. Both exited 0.
These match the two manifests. DC063 binds a report block by SHA-256. That block runs from line 59
(`## Acceptance contract`) to line 290 of P08 `report.md`. I recomputed its digest as `e9b58931…95f7e7`, which
matches the row. The block in turn binds the round-1 P07 report at `plugins-home@a5b1559a0157`. I recomputed that
digest as `508a7ca2…25287ad`, which also matches.

## Verdicts in brief

- **WC002: reject.** Clause W3 does not pin the state after the first Redo. It also never undoes after the two
  Redos. So a host that merges a Redo into the typing step passes (F1). This is the lead's second
  counterexample. Every RB11 and RB12 item is now rejected by a clause in the row itself (table below). Every
  Unicode and arithmetic claim I measured is correct. The seed meets every held constraint. With F1 fixed, I
  expect to pass WC002.
- **DC063: reject.** It fails on F1 too. There are four more DC063-only findings:
  - The row and the report never edit the same story in the same session after the injected mid-reflow
    error. So a layout cache keyed on story revision alone, poisoned by the failed draft, passes (F2). This is
    the lead's first counterexample, in the form that actually slips through.
  - The row does not state its oracle, draw or receipts inline, as X66 requires (F3).
  - The inherited P07 round-1 oracle says fixture hits "stay under 128 findings". DC063's own boundary page has
    128 findings (F4).
  - Two frozen font digests in the seed are 65 hex characters, so no file can match them (F5).

## Hard counterexample 1: a layout cache keyed on story revision only (DesignCraft)

**Does DC063 force a style-only edit? Yes, in effect.** At the pin, a tracked deletion is a formatting-only
change:

- `mark_deleted_reporting` calls `Story::format_chars(.., change = Deleted)` and removes no bytes
  (`crates/engine/src/cmd/changes.rs:11–31`).
- Composition hides runs marked Deleted (`crates/compose/src/shape.rs:501–503`,
  `crates/doc/src/lib.rs:266–273`).

So every Accept in DC063 is a style-only edit with no text change. A host whose cache key misses formatting
changes (for example a text-only revision) keeps the warm F3 at `elm fir` with overset at byte 28. Case 1
rejects that host: "Actual warm F3 changes from 'elm fir' to 'fir yew' and overset from byte 28 to none."

**The literal variant, keyed on `Story::rev` alone, passes DC063.** `format_chars` bumps `rev`
(`crates/doc/src/story.rs:586`), so a rev-only key does see the Accept. `rev` is a per-story wrapping counter
stored in the snapshot (`story.rs:161–162`, `wrapping_add(1)` at 486, 545, 586 and 598). A discarded private
draft and the next live edit therefore get the same value, R0+1, for different content. The native cache is safe
because it keys on `Arc` identity and keeps the `Arc`s alive (`crates/compose/src/cache.rs:1–12,47–61`). A host
or adapter cache keyed on `(StoryId, rev)` is not safe. That is F2.

## Hard counterexample 2: Accept closes typing, but a following Redo merges into it (WordCraft)

At the pin, native Redo closes typing and pushes one entry (`crates/engine/src/session/history.rs:266–283`).
So a merge would come from the adapter: for example, an adoption Redo replayed through `run` with
`join_next_undo` (lines 57–59). This host passes W3 as written. That is F1.

## Findings

### F1 · Both rows: Redo merged into the typing step (decision-changing)

**Wrong implementation.** Accept closes the typing group and records its own step. So Undo, Undo works.
After those two Undos there are two variants:

- (a) The first Redo restores typing and Accept together, and the second Redo is a no-op.
- (b) The two Redos run separately, but the Accept entry is joined into the restored typing entry.

In both variants, one later Undo removes "z" and the deletion together.

**Slips past.**

- **WC002 W3.** The clause requires "Two Redos reach the adopted model and selection". Both variants meet it.
  The clause never names the state after the first Redo, and never undoes after the Redos. "The real typing
  step and Accept occupy two distinct history entries in both runs" names no observation point. The only
  history observation it names is "Observe the open flag and top undo entry", which happens before Accept, and
  both variants pass there.
- **DC063.** The row names only "typing join". The bound block's typing branch says "Two Redos restore both
  actions" (report.md, "Adopt, history and failure"). That has the same gap.

The roadmap gate needs history to be exact: "undo once, redo and reopen. Compare … history"
(`roadmap.md`, WordCraft and DesignCraft rows).

**Minimal text fix (W3, and the same sentence in DC063).** "After both Undos, one Redo gives exactly the
post-typing, pre-accept document and selection with 'notez' present, and the redo stack holds exactly the
Accept entry. A second Redo gives the adopted model and selection. One further Undo again gives the post-typing,
pre-accept snapshot, and one Redo gives the adopted model. Check the two distinct history entries after every
step."

### F2 · DC063: a poisoned layout cache survives the mid-reflow failure (decision-changing)

**Wrong implementation.**

- The host composes the private draft through a shared layout cache keyed on `(StoryId, rev)`.
- The injected error fires after F1 is composed and before F3. The cache keeps the draft's partial or reused
  entry under R0+1.
- The live state rolls back exactly: document, selection, history, committed layout, events, journal and
  redo sentinel all match.
- On the next Accept in the same session, the new draft is also R0+1. The host serves the cached entry, so F3
  still shows `elm fir` with `yew` overset while the text holds the deletion.

**Slips past.**

- DC063's fault case says to "retry without injection on a fresh baseline". The seed table says "one
  independent fresh positive retry".
- The sentinel replay touches only the footer story.
- No clause edits the main story in the same session after the failure.
- The block claims "Reflow-only caches and partial annotations cannot survive". But no observation can see a
  cache entry under a future key. As written, a gate-time reviewer cannot test that claim.

The same host is correct on every other DC063 action. Undo and Redo restore whole snapshots. Both overlaps
yield the same final layout. Reopen starts cold.

**Minimal text fix (fault case).** "After the injected error, in the same process and session with caches warm,
take a fresh current review of the same overlap and Accept it without injection. Then compare every warm composed
frame, ordered line and overset with the cold reference for the adopted model: F3 is `fir yew` and nothing is
overset. Repeat on the second layout plate: F3 is `fir yew` and the overset is `dog` from byte 32."

### F3 · DC063: oracle, draw and receipts are not inline (decision-changing under X66)

X66 says: "The row itself states its oracle, draw constraints and receipt chain: the manifest hash binds only the
row, so normative text left in a report is not part of the gate."

DC063's row states none of these:

- **Oracle.** The row has no whitespace or alphanumeric predicates, no ASCII fold, no flag rule, no two-scalar
  minimum and no tuple fields (rule, severity, message). The rule name `doubled-word` appears only in the P07
  round-1 report, two digests away.
- **Draw.** The held clause says "Force every input in the bound report".
- **RB11/RB12 discriminators.** The row lists only categories ("case/space/punctuation/Unicode controls", "all
  flag combinations"). The forcing inputs live only in the report block:
  - two-letter and numeric positives (RB11 F1);
  - the multibyte one-scalar negative (F2);
  - outer-edge tab, U+00A0 and U+3000 (F3);
  - U+2009 between the words (RB12 item 2);
  - interior `" the the "` with both flags false (RB12 item 3).

The digest chain is mechanically sound: I recomputed both digests. But it is the alternative RB12 offered
*before* X66 was written as it now stands. WC002 shows that the inline form fits in one row.

**Fix.** Inline O, S, R and H as WC002 does. Or get the owner or lead to amend X66 so that a row-held SHA-256 of
a stable report block counts as inline. Either way, F4 and F5 then need fixing in the bound text.

### F4 · DC063: the inherited oracle contradicts the 128-finding page (decision-changing: ambiguous held constraint)

- The bound P07 round-1 oracle, step 2, says: "All fixture hits have legal endpoints and stay under 128
  findings" (`a5b1559a0157:…/P07-wordcraft-gates/report.md:78–79`).
- DC063's held list and seed require "All 128 findings on the 773-byte page".
- The DC block says its requirements "add" to P07. It does not say they replace it.

So read literally, the joint constraint is infeasible, and a reviewer must guess which sentence governs.

**Fix.** "DC063's boundary pages replace P07 step 2's under-128 constraint."

### F5 · DC063: two seed font digests cannot match any file (decision-changing: seed not executable)

- The JetBrains Mono digest in the seed, `2e6fd0d7…5aed1`, is 65 hex characters.
- The pinned `assets/fonts/JetBrainsMono-Regular.ttf` at `3352c3c78dcb` hashes to `e6fd0d7e…d5aed1` (64
  characters, measured). That is the seed's string without its leading `2`.
- The Noto Sans Hebrew digest `0cdefaf8…485e02ee` is also 65 characters. I could not check the file: it is a
  system font, not in the repo.
- The Noto Color Emoji digest has the correct length of 64 characters.

The freeze says "Freeze exact font bytes", so a verifier cannot match two of the three named fonts as written.

**Fix.** Correct both strings to 64-character SHA-256 values that a reviewer has measured.

## Round-1 counterexamples against WC002's row text

| Round-1 item | Row clause that now rejects it | Status |
|---|---|---|
| RB11 F1, needs three scalars or letters only | C1 `is is` (0,2,5), `2026 2026` (0,4,9). H draws a two-letter token and a 3- or 4-digit token | Rejected |
| RB11 F2, byte length in place of scalars | C1 `é é`, `日 日`, `٣ ٣` are empty. `éé éé`, `日日 日日` are positive. H draws é, 日 or و | Rejected |
| RB11 F3, ASCII-only tokenizer | C2 puts each of the 4 separators on both outer edges, and on the typed route all 24 | Rejected |
| RB11 F4, overlay or flattening save, in-memory reopen | W1 reads the native revision table. W2 closes, ends the process, reads the file independently and reopens in two fresh processes without the package | Rejected |
| RB11 F5, Accept joined into typing | W3 at the same clock tick, plus a still-open group via `continue_typing` | Rejected (the Redo variant remains: F1) |
| RB11 F6 and RB12 item 1, cap or prefix | C4 129 copies give 128 tuples; 130 copies give `TooLarge` with nothing partial, on all three routes | Rejected |
| RB11 nits 1–6 | O gives the full tuple. R records `UNICODE_VERSION`. C1 has U+0301 and U+0345. H accepts the styled RTL hit. P1 uses a frozen hook. S and the refusal types are named | Rejected |
| RB12 item 2, U+2009 or U+00A0 as joiner | C2 `the`+S+`the the` is exactly [(3+s,6+s,10+s)] and must lack (0,3,6+s) | Rejected |
| RB12 item 3, suppress if both flags are false | C3 padded (1,4,8) with flags (false,false), also with structure withheld | Rejected |
| RB12 item 4, retired same-scope reply | P2 A/B on one instance, at admission and at review | Rejected |
| RB12 item 5, stale lazy fix | P3 actual `resolve` delayed across each generation change | Rejected |
| RB12 normalization and overlap draw | C1 mixed `café` and Hangul controls. H requires folded first words to differ | Rejected |
| RB12 manifest binding, seed and receipts | O, S, R and H are inline. The seed is in report.md. R challenges a dropped edge, a duplicate, a retargeted record and a foreign substitution | Rejected |

DC063 meets the same list only through its bound report (F3). The exceptions are RB11 F4 and RB12 item 4,
which DC063's row covers directly.

## Seed and oracle checks (measured)

Scratch probe `~/.cache/rb13-1213/probe` used rustc 1.99.1 with `char::UNICODE_VERSION` = 17.0.0. It has no
dependencies and ran `--offline -j 3`. Every claim below matched:

- **WC002 C1.** All 13 positives, including `ᾳ ᾳ` = α+U+0345 at (0,4,9) and jamo Hangul at (0,12,25), and all 12
  negatives (exact row bytes checked with `od`).
- **C2.** There are 24 non-U+0020 whitespace scalars. All 72 contexts match the formulas.
- **C3.** All 5 pieces match.
- **C4.** 773 bytes and 128 tuples, matching (6i,6i+5,6i+11), with last (762,767,773). The 130-copy page is 779
  bytes with 129 findings.
- **WC002 seed.** (9,12,16), (11,14,18), `of of`, `3074 3074`, the three U+2009 contexts, RTL (2,10,19), the
  triple, `ink red red`, the twins with the concatenation bridge (6,9,13), and the IME commit `vat vat the` give
  only (0,3,7).
- **H constraint.** "p+5 unequal to q+4" holds exactly when the two consecutive tuples differ, over all 144 (p,q)
  pairs. In the row, `é the the` uses decomposed e+U+0301, so its offset is q+4.
- **DC063.** The main selection gives (8,11,15) and (12,15,19). All 20 listed fixture lists match: retina,
  `xy`, RTL (3,11,20), digits, one-scalar, punctuation, accents, U+0345, the separators, twins, the
  atomic-variable split and `red`×6.
- **DC063 layout.** I ran the mono 6 pt cell model with frame widths 75, 51 and 51 pt:
  - Before: `oak ash the / the the / elm fir`, overset `yew`.
  - After: `the elm / fir yew`, nothing overset.
  - With ` dog`: overset `yew dog` before and `dog` after.
- **Pin facts.** At the pin, composition hides Deleted runs, so the expected reflow is feasible.

## Nits (not decision-changing)

1. **Composition outside the evidence.** Both rows test only a composition that intersects the evidence. O says
   to defer any window that intersects composition. A host that projects committed bytes and checks while a
   composition elsewhere in the window is open is not exercised. Add one composition in the same paragraph that
   does not overlap a repeat, and expect no scheduled check.
2. **Tracking off.** Both rows run only with tracking on. "The app enforces tracking" (`document-api.md:1638`).
   A host that always records a tracked deletion, even with tracking off, passes. Either name that case or
   state that it stays open.
3. **WordCraft live layout.** WC002 observes layout only through the final PDF. If WordCraft's export recomposes
   cold, the on-screen layout after Accept is never compared. The roadmap does not require it for WordCraft, so
   this is not a defect.
4. **Style-definition edits.** No TX-R1 action changes `doc.styles` or frame geometry. A cache that ignores them
   is wrong in general but outside this claim.

## Not verified

- No live kit, installed EffectCraft slot, WordCraft or DesignCraft adapter, IME, history, save, PDF,
  fault hook or receipt capture exists. F1 and F2 are paper counterexamples, grounded in pinned source.
- I did not check the Noto Sans Hebrew file digest, and I did not open the public manuals.
- The probe is a targeted check, not a property-based sweep.

Verdict WC002: reject 80af48d69403dabf
Verdict DC063: reject 2189aa47b0cc9a6c
