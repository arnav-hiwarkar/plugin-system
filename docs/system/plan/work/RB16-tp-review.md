# RB16 · Text pair, scan and receipts

**Reject both rows.** Three wrong checkers pass the specified trials. Both
rows also miss a warm separator edit. DC063 misses a second successful
adoption after Undo, and its example puts a retained asset on the wrong page.

I read [WC002 round 3](P07-wordcraft-gates/wordcraft.tsv#L2) and
[DC063 round 2](P08-designcraft-gates/designcraft.tsv#L45) before their
reports. Clause names below refer to those lines at `plugins-home@c640440fd318`.
These are paper tests of gate coverage. Each counterexample changes one
behavior. All other checks, refusals, native edits, saves and the separate
chapter case can run correctly. Each still produces findings and real edits
on the required positives. Neither idle null catches it.

## Required challenges

- **Unicode simple fold fails both rows.** O specifies original UTF-8 with
  only ASCII A–Z folded. C1 requires zero for `Été été`. Default simple
  folding gives (0,5,11). H alone has no such discriminator. Its accented
  variants change ASCII letters only. Measured `aς aσ` gives zero under O
  and (0,3,7) under simple folding. `İx ix` gives zero under both. U+0130
  has only full and Turkic mappings. To force the distinction in H too,
  add `aς aσ` as an empty-list control. [Unicode 17 CaseFolding.txt](https://www.unicode.org/Public/17.0.0/ucd/CaseFolding.txt),
  lines 49, 100, 146–147 and 336, public, 2026-12-13 UTC. Read excerpts
  and processed the complete C and S tables with Rust.
- **Parent-only verifier fails both rows.** R freezes the expected graph
  outside the app. Its attempt-only copy changes one stage to another real
  attempt on that route. The neighboring stage still names the original
  attempt for the same request. Parents and payload hashes still agree.
  R requires trace `Conflict`. P2 separately changes request identity within
  one attempt and requires live `Retired`. Neither challenge substitutes for
  the other.

## Three passing checkers on both rows

Measured against [DoubledWords](../../sdk-examples.md#L447) and independent
enumeration of U+0020. Triples are original UTF-8 byte offsets (evidence
start, deletion start, shared end). Require the additions at raw return
and Review on every credited checker route.

1. **Fold only the previous token.** Compare its ASCII lowercase bytes to
   the current token unchanged. C1's `THE the`, `CAFé café` and every H
   variant put the capitals on the left. The other required repeats survive
   unchanged. Add `the THE the` to C1. O gives [(0,3,7),(4,7,11)]. The
   mutant gives only (4,7,11). Also vary the case of the second word in H.
2. **Check flags only for a whole-piece hit.** Admit a pair if either end
   is internal or both flags are true. C3 tests bare pairs touching both
   ends and padded pairs touching neither. C5 and H have no repeat against
   a single unknown edge with its other end internal. Add [1,10) of
   `xthe the x` and [0,9) of `x the they` to C3. They project `the the x`
   with (false,true) and `x the the` with (true,false). Both lists must
   be empty. The mutant emits (0,3,7) and (2,5,9), respectively.
3. **Preflight at 129 words.** Reject any page with more than 129 tokens,
   then scan normally. C4's two pages are single repeat chains. Counting
   words predicts the same success and refusal there. Prefix the success
   page with `x ` as a third independent dispatch. It has 130 words in
   775 bytes and exactly 128 hits. Require all C4 success triples shifted
   by two bytes, last (764,769,775). The mutant returns `TooLarge`.
   [The limit counts findings](../../document-api.md#L692).

## Receipts and reuse

**Display fault, both rows, paper.** R independently captures actual bytes,
compares decoded content and recomputes SHA-256 at each handoff through
the writer, closed artifact and reopen. The native negative swaps mark,
candidate and diff together. A guard comparing the selected identity to
the candidate but trusting the displayed diff rejects that swap. It passes
every genuine case. Keep the first mark, selection, candidate, draft and
approval genuine and display only the second overlap's diff. Require both
trace and native `Conflict` under S before publication. The two deletions
look identical in final text. [Acceptance checks the displayed result](../../document-api.md#L697).
Equal bytes in two trusted captures cannot prove which computation produced
them.

**Use [proposed X67](../joins/README.md#L41) on both rows wherever results
are reused.** R requires dispatch and fresh binding on guest cache hits.
It never requires a hit. Neither H ends with a kept edit walk like
[PR071](../joins/filmcraft.tsv#L71) and [AE029](../joins/effectcraft.tsv#L30).

- **Both, measured input collision.** Cache triples per occurrence by words,
  their byte positions and flags. Omit the separator bytes. C2 runs pieces
  independently. The shifted positives change positions. P1 and D5 change
  a word. Prime `the<TAB>the the` and observe a warm hit [(4,7,11)]. Change
  just the tab to U+0020 on that occurrence. All key fields match. The fresh
  list must be [(0,3,7),(4,7,11)]. Rebinding the old list to a valid new
  request misses the first hit. C3 likewise never requires an unchanged
  warm hit followed by a single flag change on that occurrence.
- **DC063, paper with measured source offsets.** Cache completed adoptions
  per document by story ID and story counter. Publish no failed draft into
  that cache. D3 then passes both retries. D1 uses independent copies for
  the two successes. D4 replays the same adoption. Instead accept [11,15)
  on D1, observe warm reuse, Undo, review afresh and accept [15,19) in
  that session. Observe the restored counter and both successful counters.
  Each success reaches the same next counter. F2 starts with the surviving
  `the` at source byte 16 on the first success and 12 on the second. The
  wrong cached line still reads `the elm`. Compare L including cluster
  offsets and styles on both routes. Keep D3 as a separate failure test.

Source at `plugins-designcraft@3352c3c78dcb` supports the collision.
`crates/engine/src/cmd/edit.rs:276–319` restores the document snapshot and
bumps the session revision. `crates/engine/src/cmd/changes.rs:11–31`
marks the span through `Story::format_chars`, which increments the stored
counter in `crates/doc/src/story.rs:160–162,569–586`. The pinned native
`signature` also includes allocation identity, styles and frames
(`crates/compose/src/cache.rs:554–583`). The faulty cache is hypothetical.

End H with a seeded order of single retained changes on each reusing
route. Prime and receipt an unchanged hit first. Exercise word and
separator bytes, each endpoint flag, piece barriers and current mapping,
then the mark interval and layout inputs consumed by the editor. Compare
the whole current O list, native mapping, L where credited and each
affected saved output after each valid step. Reject refusal. Bind reuse to
the predecessor and SHA-256 of all current inputs. Style definitions and
frame geometry are additional unedited cache inputs explicitly left open
by DC063. Keep those limits visible if the walk remains narrower than X67.

## Earlier objections rechecked against the rows

| Objection | Deciding clauses in the current rows |
|---|---|
| [RB11](RB11-p07-review.md) F1–F3, F6 and [RB12](RB12-p07-review.md) 1–3 | C1 forces two scalars, digits, multibyte singletons, combining marks and mixed Hangul. C2 forces both outer edges and rejects non-space joiners. C3 forces both-clear padded success. C4 requires all 128 tuples at 773 bytes, last (762,767,773), and whole-page refusal at 779 bytes without transient output. |
| RB11 F4–F5 and [RB13](RB13-tp-review.md) F1 | W1/W2 and D1/D2 inspect native marks, independently parse closed bytes and reopen in fresh processes. W3 and D4 inspect ordered stacks, the first Redo and a later Undo at controlled typing age. W3 also forces open typing. |
| RB12 4–5 and other scan and refusal objections | P2 retires authentic A under equal scope. P3 forces actual successful lazy resolves around each isolated change. O fixes every tuple field. R freezes Unicode. P1/D5 hold counters and deletion bytes equal. H requires unequal folded replacement, styled logical RTL adoption, hidden twins and typed refusals under S. I covers disjoint preedit. T covers tracking off. |
| RB13 F2–F5 and [RB14](RB14-tp-review.md) | D3 now exposes poisoned failed drafts on warm same and alternate retries. O/S/R/H and C4 are inline. L digests match. C5 requires left (7,10,14) before right (4,6,9) and Next in that order. C1's mixed chain rejects the ASCII-only-word and first-chain shortcuts. R forces the combined display swap and missing, duplicate, retargeted, foreign and wrong-attempt graph faults. |

## Seed, parity and limits

**Measured.** Rust 1.99.1, Unicode 17.0.0, dependency-free, offline,
`-j 3`, 2026-12-13 UTC, scratch `~/.cache/rb16-1213/`. The SDK scan and
independent oracle agreed on 28 C1 literals, 72 separator contexts, seven
C3 projections, both C4 pages, split pieces, all 133 legal prefix pairs
and 36 shifted triples. U+0345 is alphanumeric. U+0301 is not.

[WordCraft seed](P07-wordcraft-gates/report.md#L32) and
[DesignCraft seed](P08-designcraft-gates/report.md#L32) agree on common
keys and projected inputs. Prefixes 4 and 7 bytes give (9,12,16) and
(11,14,18). Keep those calls consecutive independently of paragraph order.
The accent gives [(0,3,7),(8,13,19)]. `of`, `3074`, `日` and `日日` repeats
give (0,2,5), (0,4,9), empty and (0,6,13). U+2009 gives (6,9,13),
(4,7,11) and (0,3,7). Hebrew gives (2,10,19). Omitting [10,14) or
[10,17) leaves only (0,2,5) on the left. C5 omits [19,23). Changing red
to ink drops (8,11,15) and keeps (12,15,19). The committed `vat vat the`
gives (0,3,7). Tab B, Reviewer A, tag 7319, five distinct run properties,
overlap order and branch permutations fit the draw. WC002 is feasible on
paper.

**DC063 seed correction.** L places F3 on P3. D1 changes that frame and D5
treats it as affected. D2 requires the referenced asset on a non-target
page. [The witness puts it on P3](P08-designcraft-gates/report.md#L52)
outside the thread geometry. Move it to a separate P4 with no target
frame. Name the legal opaque v6 slot and save-stamp fields when L0 supplies
them. I could not verify that prerequisite.

All three [font SHA-256 values](P08-designcraft-gates/report.md#L63)
and the 16×16 px PNG digest on line 52 matched fresh hashes of the pinned
assets and named local Noto files. The mono font gave 600 units per space
and lowercase letter at 1,000 units per em. At 10 pt the 6 pt cell model
gives fixed overset at byte 28, then none or byte 32. For the drawn
`ash` prefix, selection [0,23) gives (4,7,11) and (8,11,15), overset at
byte 24, then none or byte 28. Both overlaps agree on visible words.

Independent FNV-1a and `xtask joins docs --hash` matched the
[three WC labels](P07-wordcraft-gates/gates-wordcraft.tsv#L2) and
[two DC labels](P08-designcraft-gates/gates-designcraft.tsv#L2).
TX-R1 separates TP-C, TP-WC, TP-DC and each pair side correctly.
[Full pair acceptance](../../roadmap.md#L227) stays open. The workflow
uses `TextChecker::check`, `TextChecker::resolve` and `text::ReplaceRange`
with `document.read` and `document.propose`. WordCraft's native mapping
is visible at `wordcraft@286aa1442625:crates/engine/src/cmd/review/proofing.rs:43–49`
in `para_issues`. No installed route, native composition, history, IME,
runtime receipt, writer, reopen or shipping parity was verified.

Verdict WC002: reject 68625c94af828533
Verdict DC063: reject d6dbf3fd30465ef7
