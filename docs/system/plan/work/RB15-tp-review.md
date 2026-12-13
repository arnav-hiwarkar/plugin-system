# RB15 · Blind review of the text-pair rows WC002 round 3 and DC063 round 2 (editing and layout side)

**Reviewer.** RB15, Opus High. **Time.** 17:44 to 17:58 UTC on 2026-12-13 (`date -u`).
**Objects.** WC002 in [P07 wordcraft.tsv](P07-wordcraft-gates/wordcraft.tsv) and DC063 in
[P08 designcraft.tsv](P08-designcraft-gates/designcraft.tsv). I read each row before its report.
Then I read RB11 to RB14, the X66 and proposed X67 text in the status row of
[joins/README.md](../joins/README.md#L41), `sdk-examples.md` (f) and `document-api.md` §6 and §7.5.
I read the pins with `git --no-lazy-fetch show`: WordCraft `286aa1442625` and DesignCraft `3352c3c78dcb`.

**Hashes (measured).** `xtask joins docs --hash wordcraft WC002 …/P07-wordcraft-gates` printed
`68625c94af828533`. `--hash designcraft DC063 …/P08-designcraft-gates` printed `d6dbf3fd30465ef7`. Both
match the brief.

## Verdicts in brief

- **WC002: reject.** A host that caches the checker projection by paragraph text passes every clause (F2, F3).
  - No clause rechecks a paragraph after a tracked Accept. A tracked deletion leaves the paragraph text
    unchanged.
  - No clause changes a non-text input warm and then states the fresh result. Examples are "Do not check",
    protection, structure permission and language.
  - The row also never says how tracked-deleted text projects, so the post-Accept result is undefined.
- **DC063: reject.** It has the same two gaps (F2, F3), plus F1:
  - A layout cache keyed on the story counter passes every clause. It shows the wrong layout after
    Accept, Undo and a different Accept.
  - Its held IME commit expects `(0,3,7)` with tracking on. Under the pinned tracked-typing path, the
    row's own O gives an empty list (F2b).
- **Earlier findings.** Every wrong implementation listed by RB11 to RB14 is now rejected by a clause in
  the row itself (table below).
- **Measurements.** Every Unicode and arithmetic claim I measured is correct. Both seeds meet their held
  constraints, apart from the F2b IME expectation.

## Hard counterexample 1: layout cache keyed on story revision plus style revision, not the frame chain (DesignCraft)

**Result: the wrong host passes DC063.** Deciding clauses: L, D1 to D4 and H. No clause changes the frame
chain, frame geometry or any other non-story layout input warm. H lists "style-definition and frame-geometry
edits" as open. D1 and D4 Undo and Redo only return to snapshots the cache has already seen.

**At the pin, a relink alone is not enough to expose this host. The counter can repeat, though.**

- **Threading bumps the counter.** `Story::frames` holds the thread (`crates/doc/src/story.rs:147–148`). The
  thread, unthread and remove-from-thread operations bump `Story::rev`
  (`crates/doc/src/edit.rs:342–343, 570–571, 601–602`). So a key of (story rev, style rev) does change on a
  forward relink.
- **Undo restores the counter.** It swaps in the snapshot `Arc<Document>`, so `Story::rev` returns to its
  old value (`crates/engine/src/cmd/edit.rs:276–293`). `bump_revision` there is the session counter, not
  `Story::rev`.
- **So the counter repeats.** The next edit after an Undo reuses the counter value of the undone edit.
  This applies whether that edit was a relink, a typed character or the other overlap's Accept.
- **The native cache is safe; a value key is not.** The native cache keys on `Arc` identity and keeps the
  `Arc`s alive (`crates/compose/src/cache.rs:1–13, 554–594`). Its signature also lists what else layout
  reads: styles, sections, font scope and catalog state, the baseline grid, Alpha Channel outlines, the
  frame items with their page and layer, and wrap neighbours.

So a key on the counter value is wrong in two ways:

- It goes stale after any frame-geometry or frame-option edit, because those never touch `Story::rev`. The
  row declares geometry edits open, so this half is honest scope.
- It collides after Undo followed by a different edit. This needs no frame edit at all, and it sits inside
  the credited adoption flow. That is F1.

## Hard counterexample 2: finding cache keyed by paragraph text only, not language or rule settings (WordCraft)

**Result: the wrong host passes WC002.** Deciding clause: none. No case changes language, exclusion,
protection, structure or review state on unchanged paragraph text in a warm session and then states the fresh
projection and list.

The cache must not skip dispatch. R requires "authorized projection to actual dispatch" for every call. I
requires a new dispatch after cancel. P3 rechecks the same text on the same instance. So a host cache that
skips dispatch is rejected.

The surviving host caches the **projection**: pieces, flags and roles keyed by native paragraph text. It
always dispatches what it cached.

- **Language alone.** The frozen entry has `type Params = ()` and ignores roles (`sdk-examples.md:438–476`).
  So a language-only omission changes no tuple. It would only leave a stale role in the digest that R hashes,
  and no clause triggers that.
- **Rule settings.** The credited slice has none.
- **The decisive omission is the language pane's "Do not check".**
  - `review.language` takes both `lang` and `noProof` (`crates/engine/src/cmd/tools/actions.rs:36–43`).
  - `ProofRun.skip` is set by no-proof, hidden and hyperlink runs (`crates/layout/src/para/proof.rs:13–16`).
  - `document-api.md:1619–1620` says to omit excluded text from the projection.
  - So marking the second "the" of "the the" as "Do not check" leaves the paragraph text unchanged, but the
    correct projection becomes "the " followed by an omitted run, with an empty list. The text-keyed host
    still sends "the the" and shows `(0,3,7)` over text the user excluded from checking.
- **The same host is wrong in three more places, and no clause checks them:**
  - after a lock on one word (H's lock branch states only refusals and "a current positive before or after");
  - after a tracked Accept (F2);
  - after structure is withheld on the same text. C3 would catch this only if its repeats ran warm on one
    instance, and the row does not require that.

## Findings

### F1 · DC063: a counter-keyed layout cache collides after Undo and a different Accept (decision-changing)

**Wrong implementation.**

- The host composes and caches only committed layouts, keyed on (StoryId, `Story::rev`, styles revision).
- It never caches a failed or private draft, so D3's poisoned-draft branch finds nothing stale.
- Sequence on plate 1: Accept overlap 1 commits counter r0+1 and caches layout A. Undo restores r0. A fresh
  review and Accept of overlap 2 commits r0+1 again, so the host serves A.

**Observable difference (measured in the cell model).** On `oak ash the the the elm fir yew`:

| | After overlap 1, deletion [11,15) | After overlap 2, deletion [15,19) |
|---|---|---|
| F2 | `the`@16 `elm`@20 | `the`@12 `elm`@20 |
| Fill on the visible "the" | The third word's fill | The second word's fill |

L compares source ranges and clusters, so it would fail this host, but only if the flow ran. Typing one
character after the Undo also reuses r0+1 and shows layout A's hidden deletion.

**Slips past.**

- **D1.** It accepts each overlap once on independent copies. Its Undo and Redo return to cached states, and
  it only retries the old approvals.
- **D4.** It redoes the same entries.
- **D3.** Its alternate-overlap retry exposes only an entry left by the failed draft. The report's closure
  claims D3 "also exposes a complete cached layout for the wrong draft". That holds only if the host caches
  Review's draft. The row does not force that.

**Minimal text fix (append to D1, and run it on H's drawn plates too).** "On one warm copy of each plate, Accept
overlap 1, Undo, take a fresh current review and Accept overlap 2 in the same session. Compare every L field:
F2's visible `the` is source [12,15) with the second word's fill. Then Undo, type one `z` at the end of `yew`,
and compare every L field with a cold composition of that model."

### F2 · Both rows: the tracked-deletion projection and the post-Accept recheck are undefined (decision-changing)

**The gap.**

- `sdk-examples.md:482–483` says: "Recheck after accepting one of two overlapping findings in 'the the the'."
- `document-api.md:689` and §6 say: "Remove stale decorations and request fresh findings."
- Neither row runs a check after a tracked adoption. O never says whether tracked-deleted bytes count as an
  omitted run (a hard barrier that clears flags at the gap), are removed and joined, or stay as text.
- Both pins keep tracked-deleted bytes in the source:
  - WordCraft: W1 "preserves every source byte".
  - WordCraft native proofing replaces deleted bytes with U+0001 sentinels (`proof.rs:104–126`).
    `document-api.md:1619–1620` says to omit native sentinels.
  - DesignCraft: `mark_deleted_reporting` only marks a run Deleted (`crates/engine/src/cmd/changes.rs:11–31`).

**F2a: wrong implementations that pass.** Three hosts pass both rows:

- a projection cache keyed by raw paragraph or story text, which re-serves both pre-Accept findings after
  Accept, including a fix over bytes already deleted;
- a "markup" projection that shows deleted bytes to the guest;
- whichever of "barrier" and "joined reading stream" the lead did not intend.

On `the the the` after Accept of [3,7), these give:

- `[(0,3,7),(4,7,11)]` for the cache and for markup;
- `[]` for the barrier rule;
- one finding over the reading stream `the the` for the joined rule.

**F2b: DC063's held IME commit contradicts its own O at the pin.**

- The seed has tracking on everywhere except T.
- Pinned tracked typing marks the replaced text Deleted and inserts the new text **after** it
  (`crates/engine/src/cmd/text/edit.rs:86–95`). So committing `vat vat` over [0,3) of `the the` leaves
  native source `the`(Deleted) `vat vat`(Inserted) ` the`.
- Under O's own "Clear the respective flag at each cut or gap", the piece `vat vat the` starts at a hidden
  gap. So a=0 with a false left flag, and the list is empty.
- H instead expects `(0,3,7)` and "the native bytes are the drawn repeated pair followed by ' the'". Both
  hold only for a joined reading-stream projection, or for an untracked commit.
- A gate-time reviewer cannot tell which expectation governs.
- I did not verify that DesignCraft's IME commit uses this typing path. WordCraft's tracked insertion
  order is unverified too, so WC002 H's matching "Commit yields `vat vat the` with (0,3,7)" carries the same
  risk.

**Minimal text fix (both rows).**

- **Add to O:** "Tracked-deleted bytes are an omitted run: they cut the piece and clear the flag at that
  gap."
- **Add a case:** "After W1/D1 Accept of either overlap with tracking on, request a fresh check of the same
  paragraph in the same warm session. Require a new dispatch, a projection that excludes the deleted bytes,
  and the list [] for `the the the` (D1: [] for [0,27)). Undo, recheck, and require both original findings
  under a fresh identity."
- **Fix the IME branch:** run it with tracking off, or change its expected result to the list O gives at the
  pinned insert-after position, and drop the "native bytes" sentence.

If the lead prefers the joined rule, state it in O and give the expected lists the same way. Either way, one
rule must be written down.

### F3 · Both rows: no warm change of a non-text input on unchanged text (decision-changing; this is X67's walk)

**Wrong implementation.** This is counterexample 2's projection cache. The DesignCraft form keys on
(StoryId, `Story::rev`) and also collides as in F1.

**Slips past.** No case primes a current positive and then, on the same paragraph text in the same session,
changes only one of these and states the fresh output:

- "Do not check", hidden or hyperlink exclusion;
- a protection or lock;
- the structure permission (flags);
- the selection window inside one paragraph;
- a language role;
- the tracked-change state (F2).

**Minimal text fix (append to H in both rows).** "After R's freeze, on one warm session and one provider
instance, prime a receipted current positive on `the the`. Apply one change at a time in seeded order, with a
fresh check after each, and restore the state between steps. Require the new dispatch, the full O projection
and the full list after each step:

1. Set 'Do not check' (DC063: hidden conditional) on the second word. Expect [].
2. Lock the first word. Expect [].
3. Withhold paragraph structure. Expect [].
4. Narrow the selection to [0,6). Expect [].
5. Change the second word's language. Expect `(0,3,7)` with the new role in the digest.
6. Accept overlap 1 of `the the the`. Expect F2's list.
7. Undo, then Accept overlap 2 (DC063: compare every L field).

Run C3's seven dispatches in order on one instance and one session."

## X67: do the text rows need the walk?

**Yes, both.**

- **WC002.** It allows a guest cache under R. The host necessarily derives a projection that a cache can
  reuse.
- **DC063.** It reads `textlayoutread`, and its host caches layout.

**The input classes no clause edits warm:**

| Class | WC002 | DC063 |
|---|---|---|
| Tracked-change state on unchanged source | Open (F2) | Open (F2) |
| No-proof, hidden or hyperlink exclusion | Open | Open (hidden conditional) |
| Protection or lock, followed by a fresh check | Open | Open (D5 inserts a field, which changes the text) |
| Structure permission on the same text | Order-dependent (C3) | Order-dependent (C3) |
| Selection window in one paragraph | Open | Open |
| Language role | Receipt only | Receipt only |
| History branch: Undo, then a different edit | Open (but the paragraph counter `next_rev` is process-unique, `crates/doc/src/para/run.rs:26–30`) | Open (F1) |
| Frame geometry and frame options, style definitions, fonts, sections, wrap objects | n/a | Declared open in H |

**Proposed X67 text needs one more step.** "A seeded walk of kept single edits" moves forward only. So it
never makes a snapshot-restored counter repeat. Add: "The walk includes one Undo followed by a different kept
edit of the same class."

## Earlier findings against the rows

| Earlier item | Clause that now rejects it | WC002 | DC063 |
|---|---|---|---|
| RB13 F1, Redo merged into typing (both variants) | W3/D4: "Redo once … 'notez', still no target deletion, and only the Accept entry on redo". A later "Undo again to the exact pre-Accept snapshot" catches merged entries | Rejected | Rejected |
| RB13 F2, partial draft poisons the cache | D3 retries the same and the alternate overlap warm, with counter r0+1, and compares L | n/a | Rejected (the committed-entry variant remains: F1) |
| RB13 F3 and X66, oracle, draw and receipts out of row | O, S, R and H are inline. The seeds are in the reports | Rejected | Rejected |
| RB13 F4, under-128 conflict | C4: 128 tuples at 773 bytes, `TooLarge` at 779 bytes | Rejected | Rejected |
| RB13 F5, 65-hex font digests | L carries 64-hex digests. The pinned JetBrains Mono, local Noto Sans Hebrew and Noto Color Emoji match (measured) | n/a | Rejected |
| RB13 nits 1 and 2 | I: composition outside the evidence defers the window. T: tracking off | Rejected | Rejected |
| RB14 order | C5 raw `[(7,10,14)]` then `[(4,6,9)]`, kept in Review and Next | Rejected | Rejected |
| RB14 display substitution | R swaps the second overlap at display and requires `Conflict` | Rejected | Rejected |
| RB14 checkers: non-ASCII-exact folding, first chain only | C1 `CAFé café` (0,5,11), `red red CAFé café` [(0,3,7),(8,13,19)], `is is the the` [(0,2,5),(6,9,13)] | Rejected | Rejected |
| RB14 tuple fields and mixed Hangul (DC063) | O gives the full tuple. C1 has `가나 가나` mixed as empty | Rejected | Rejected |
| RB14 attempt-only trace fault, edge challenges | R changes only one record's attempt, deletes each edge, duplicates, retargets and substitutes a foreign record | Rejected | Rejected |
| RB14 lazy resolve | P3 resolves before and after each change, releases the old fix late, and runs an unchanged control | Rejected | Rejected |
| RB11 F1 to F6, RB12 items 1 to 5 and draw | C1 to C4, W1/W2 (D1/D2), P1 (D5), P2, P3 and H, as RB13 tabulated. DC063 now carries them inline | Rejected | Rejected |

## Seed and oracle checks (measured)

I used dependency-free Rust 1.99.1, with `char::UNICODE_VERSION` = 17.0.0, `--offline -j 3`, under
`~/.cache/rb15-1213/`. The probe reads the row TSVs directly, so it uses the exact row bytes.

- **C1.** All 31 quoted C1 literals in each row match the stated lists, including:
  - `ᾳ ᾳ` = α followed by U+0345, giving (0,4,9);
  - jamo Hangul (0,12,25), with the mixed spelling empty;
  - decomposed and mixed `café` pairs empty.
- **C2.** There are 24 non-U+0020 whitespace scalars. All 72 separator contexts match the formulas.
- **C3, C5, D5.** Flagged pieces match:
  - C3 padded (1,4,8); bare with one flag cleared is empty;
  - C5 (7,10,14) and (4,6,9);
  - D5 pieces (0,2,5) and (4,7,11);
  - `go go the ` (0,2,5).
- **C4.** 773 bytes, 128 tuples, last (762,767,773). 779 bytes would give 129.
- **Seeds.** Both seeds `…-7319` meet H:
  - (9,12,16) with p=4 and (11,14,18) with decomposed q=7, so p+5 ≠ q+4;
  - `Café` is precomposed (bytes checked with `od`);
  - `xxxxxxx red red red` gives (8,11,15) and (12,15,19);
  - RTL gives (2,10,19), and `בית` would give (2,8,15);
  - canaries of 4 and 7 bytes; tag 7319; target tab B.
  - The exception is F2b's IME expectation.
- **DC063 layout.** I used a 6 pt cell model with greedy wrapping and one line per frame.
  - **Fixed plates.** Before: `oak ash the / the the / elm fir`, overset at 28. After either overlap:
    `the elm / fir yew`, overset none, or `dog` at 32.
  - **Drawn plates.** All 2,256 draws match H's formulas: 1 or 2 prefixes, ordered distinct tails, three-
    and four-tail plates, F1 width 6(s+4)+3 pt. The two overlaps always differ in F2's source bytes.
- **Fonts and icon (SHA-256).**
  - JetBrains Mono at the pin: `e6fd0d7e…d5aed1`.
  - Local Noto Sans Hebrew: `cdefaf8e…485e02ee`.
  - Local Noto Color Emoji: `15671215…dd6cc44`.
  - The 16×16 icon at the pin: `20c158c3…987a8c31`.
  - All match the row and the seed.

## Not verified

- No installed kit route, EffectCraft slot, WordCraft or DesignCraft adapter, IME, history, save, PDF, fault
  hook or receipt capture exists. F1 to F3 are paper counterexamples grounded in pinned source.
- I did not verify:
  - that DesignCraft's IME commit reaches `text/edit.rs:86–95`;
  - WordCraft's tracked insertion order;
  - which tracked-deletion projection rule the lead intends.
- The layout check is my cell model, not native composition. The probes are targeted checks, not property
  sweeps.

Verdict WC002: reject 68625c94af828533
Verdict DC063: reject d6dbf3fd30465ef7
