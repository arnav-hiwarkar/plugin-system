# RB14 · Text pair, finding order and receipts

**Reject both conversions.** A checker that folds ASCII only in wholly ASCII
words passes both witnesses. WC002 also permits a checker that stops after
one chain of repeats. DC063 has an impossible font freeze and leaves essential
rules outside its row.

Read [WC002](P07-wordcraft-gates/wordcraft.tsv#L2) and
[DC063](P08-designcraft-gates/designcraft.tsv#L45) before their reports.
References use `plugins-home@5e002c39527f` unless specified. I gave DC063
the full benefit of its referenced contract when testing shortcuts.
All other behavior can be correct, including native review, saving, failures
and WC002-wide. The wrong checkers produce real positives and real edits.
The idle nulls distinguish neither. DC063's scan findings apply even after
repairing its font freeze.

## Two hard challenges

**Order.** WC002 O compares lists in logical piece order then increasing
evidence start. DC063 names a full canonical list but obtains this ordering
only through [P08 lines 61–69](P08-designcraft-gates/report.md#L61) and
`a5b1559a0157:docs/system/plan/work/P07-wordcraft-gates/report.md:64–82`.
Sorting by rule then end cannot invert two overlaps in one piece. There is
one rule. Each hit takes adjacent maximal tokens. As the left token advances,
the right token also advances. In `the the the` the starts are 0 and 4 bytes,
the ends 7 and 11 bytes. Of 82,944 four-token and flag combinations tested,
795 gave multiple hits. Sorting by end preserved all 795 lists.

**A real inversion passes.** The host flattens replies and sorts Review by
piece-local end, ignoring the piece key. WC002 H's twins and P08 line 258's
twins have no right hit. Even P08's split variable case has left end 5 and
right end 11. This broken sort agrees. Add a single ordered review over
`prefix red red the ` and `the is is` separated by an omitted run. Require
left `(7,10,14)` then right `(4,6,9)`, no bridge, and navigation in that order.
These are piece-local UTF-8 byte triples. Check raw per-call order and the
combined host list before any verifier sort. Keep the SDK's one-paragraph
call shape ([sdk.md:2204–2213](../../sdk.md#L2204)).

**Display.** WC002 R requires an outside observer at actual display, with
the displayed mark, candidate, diff, approval and parent identities. Copying
the reply hash alone fails. DC063's inline held clause captures the displayed
diff. Its imported P07 lines 130–142 also require actual candidate capture.
Give DC063 that requirement inline, including the selected finding and
approval. Neither row forces a mismatch at that boundary. With identical
candidate bytes a copied digest and a freshly computed digest are equal.
Distinguish an absent capture from equal bytes observed twice. In a negative
verifier run leave the authentic two-hit reply untouched and substitute the
second overlap at display under the first choice. Require rejection before
adoption even though both deletions produce the same visible text. Preserve
the actual display capture and both identities. See
[document-api.md:697–702](../../document-api.md#L697).

## Passing checkers

1. **Both rows.** Use exact equality for any word containing a non-ASCII
   byte and ASCII-insensitive equality otherwise. WC002 C1 and H test
   `THE the` and identical non-ASCII words separately. P08 lines 255–256
   do the same with `Ink ink` and `café café`. Both reject `Été été` correctly.
   No required draw changes ASCII case inside a multibyte word. The mutant
   missed `CAFé café`, whose correct result is `(0,5,11)`.
2. **WC002.** Keep overlaps until the first run of equal words ends, then
   stop scanning that piece. C4's 128 hits are one chain, as are W1's two.
   H puts separate positives in separate paragraphs. Its committed preedit
   and each protected twin give one hit. P08 line 256 already defeats this
   with `is is the the`. **One fix for both findings** is to require the whole
   piece `red red CAFé café` on all credited checker routes in both rows.
   Expect exactly `[(0,3,7),(8,13,19)]`. Both mutants returned only the first.
   Vary the ASCII case inside the accented word in H.
3. **DC063.** A host can silently replace the message, severity or fix label
   while preserving every range and edit. The imported round-1 tuple omits
   these fields. Copy O's full tuple, including `Warning`, `doubled.message`
   and `doubled.fix`, into DC063. Freeze the expected severity explicitly.
   The [SDK example](../../sdk-examples.md#L468) does not spell out a default.
   Also carry C1's mixed Hangul pair. Normalizing only comparison operands
   after eligibility escapes P08's decomposed Latin negative because U+0301
   already fails eligibility. Both Hangul spellings qualify, and the mixed
   pair must give zero. See [P07 line 31](P07-wordcraft-gates/report.md#L31).

## Custody and scope

WC002 P2 isolates **request** identity within one attempt. R freezes the
graph, binds actual inputs through both writers and both reopen reads,
checks SHA-256 and decoded contents separately, and challenges missing,
duplicate and substituted records. DC063 case 3 and P08 lines 184–204,
261 cover genuine A at B and independent capture through consumed layout.
DC063 lacks R's explicit edge challenges, approval links and exact expected
graph. A verifier accepting duplicate records is never fed one there.
Include the graph and negative trials inline.

**Both rows leave an attempt-only fault unforced.** A verifier checks every
request, parent and payload but ignores the attempt field. A and B have
different requests, and an authentic foreign-scope substitution changes
another key. Both can fail for the right visible reason. Neither row calls
for changing only the attempt on a record. Copy a valid graph, change only
one stage's attempt to a different real attempt, preserve request and all
payload hashes, and require trace rejection. Keep this separate from live A/B
refusal. No reuse of a live request ID is needed. Compare
[PR071](../joins/filmcraft.tsv#L71) and [AE029](../joins/effectcraft.tsv#L30).

[X66](../joins/README.md#L41) requires the oracle, draw and receipts in the
row. The P08 lines 59–290 SHA-256 matches DC063's evidence field, and the
old P07 file matches P08 line 67. This pins a recoverable paper reference.
[The validator](../../../../tools/xtask/src/joins.rs#L810) checks the line
hash and reviews, with no verification of either external file. Replace
“every input in the bound report” with the actual requirements. Resolve
the imported “under 128” at old P07 line 79 in favor of C4.

## Earlier objections

| [RB11](RB11-p07-review.md) and [RB12](RB12-p07-review.md) | WC002 round 2 | DC063 round 1 |
|---|---|---|
| RB11 F1–F3, RB12 2–3 | C1–C3 force two scalars, digits, multibyte singletons, both separator edges, thin-space rejection and both flags clear with and without padding. | P08 lines 254–257 force the named mutants. Inline held categories alone omit the actual positives and separators. Require C2's installed U+3000 interior trial too. |
| RB11 F4–F5 | W1–W3 force native marks, independent closed DOCX read, fresh processes and a real open typing step. | Case 1 and P08 lines 127–142, 165–182 cover the overlay, stale tab and joined Undo. Require observed typing state and controlled clock before adoption for a recent-only join. |
| RB11 F6, RB12 1 | C4 catches 127, short prefixes and silent overflow. | P08 line 259 does too. Require the whole-page error and zero transient output inline. |
| RB12 4–5 | P2 forces equal-scope retirement. P3 separately forces two delayed resolves, unchanged controls and fresh successful resolves. | Case 3 forces A/B. P08 lines 260–261 leave fresh review's entry ambiguous. Always discarding lazy replies can pass if positives use eager review. Require actual successful lazy resolution before and after each isolated change, and release the old computed fix at admission. |
| RB11 nits and RB12 draw | O, R, H and P1 fix tuple, version, combining marks, RTL adoption, unchanged counters, unequal fold and typed state checks. | Carry O and S inline. P08 lines 253–262 cover unequal fold, RTL and Busy. Line 260 allows several refusal types. Specify each trigger and result as in H and P3. |

## Feasibility and measurements

- [P07 lines 38–70](P07-wordcraft-gates/report.md#L38) give a feasible
  paper draw. Prefixes 4 and 7 bytes give distinct starts 9 and 11. The
  drawn RTL deletion is [10,19). Changing red to ink leaves only (12,15,19).
  Hidden lengths 4 and 7 bytes expose identical pieces. The tag, styles,
  tab, preedit, run order and independent branches fit H. I checked 133 legal
  prefix pairs using inclusive bounds. Spell out inclusive bounds.
- **P08's seed cannot be frozen as printed.** [Lines 227 and 230](P08-designcraft-gates/report.md#L227)
  each have 65 hex digits. Drop the leading `2` on JetBrains Mono and the
  leading `0` on Noto Sans Hebrew. I hashed
  `plugins-designcraft@3352c3c78dcb:assets/fonts/JetBrainsMono-Regular.ttf`
  and local `/usr/share/fonts/noto/NotoSansHebrew-Regular.ttf`. The remaining
  64 digits match each file exactly. Local NotoColorEmoji.ttf matches line
  231. Recompute the block digest if retained. Lines 211–224 and 251–263
  leave the target tab choice and second shifted triple implicit. Name the
  tab and give a second prefix length and resulting triples. Specify which
  common windows both hosts replay with identical keys and bytes. The two
  worked seeds use different emoji, accent and RTL strings.
- The DC063 [0,27) selection, overlaps, changed first word, prefix hits
  (12,15,19) and (7,12,18), RTL (3,11,20) and both tail transitions check
  out. With the report's 6 pt cells the three frames hold 12, 8 and 8 cells.
  Either deletion moves overset from byte 28 to none or to source byte 32.
  This is arithmetic only.
- Measured on 2026-12-13 UTC with dependency-free Rust 1.99.1, Unicode
  17.0.0, offline at `-j 3` in `~/.cache/rb14-1213/`. The SDK loop and
  independent space enumeration agreed on C1's 25 literals, 72 separator
  contexts, seven C3 slices and both C4 pages. U+0345 is alphanumeric.
  U+0301 is not. At 773 UTF-8 bytes the last of 128 results is
  (762,767,773). At 779 bytes finding 129 fails the page.
- Both `xtask joins docs --hash` results match the proposed manifests.
  [Three WC labels](P07-wordcraft-gates/gates-wordcraft.tsv#L2) and
  [two DC labels](P08-designcraft-gates/gates-designcraft.tsv#L2) correctly
  separate common, editor and pair-side claims under TX-R1. Full pair
  acceptance remains open ([roadmap.md:227–254](../../roadmap.md#L227)).
  P07 lines 125–127 describe an older manifest schema.
- Source checks at `wordcraft@286aa1442625` confirm tab reuse in
  `crates/engine/src/cmd/file.rs:233–254` and typing state in
  `crates/engine/src/session/history.rs:119–135`. At the DesignCraft pin,
  `crates/engine/src/cmd/changes.rs:125–138` exposes run spans without
  author or group. No installed ABI, budgets, layout, history, live receipts,
  persistence, IME or shipping parity were verified.

Verdict WC002: reject 80af48d69403dabf
Verdict DC063: reject 2189aa47b0cc9a6c
