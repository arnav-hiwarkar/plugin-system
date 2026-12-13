# RB26 · Text pair, checker and receipt review

**Reject both proposals.** Counting only eligible words before scanning still
passes. So does sorting each reply by evidence length. The same three new
pages expose both errors. A private separator cache and a native guard also
have untested failure paths.

I read [WC002 round 4](P07-wordcraft-gates/wordcraft.tsv#L2) and
[DC063 round 3](P08-designcraft-gates/designcraft.tsv#L45) before their
reports. Clause names refer to those rows at `plugins-home@fbe5b3f396cc`.
These are paper counterexamples with measured inputs. Change just the named
behavior in each example. Keep all other checks, adoption, history, saves,
layout, refusals and the separate chapter case correct. Each implementation
still produces genuine findings and edits on the required positives. The
idle and stale-output nulls see no difference on the prescribed runs.

## 1. Count findings across chains and preserve order

**Measured.** C4 defeats [RB16](RB16-tp-review.md#L34)'s preflight on all
words. The prefix `x ` also explains why a slightly different preflight wins.
Count only alphanumeric tokens with at least two scalars. Refuse above 129
such words, then run the ordinary scan. All three C4 outcomes agree.

| C4 page | UTF-8 bytes | Words | Eligible words | Findings before cap | Required reply |
|---|---:|---:|---:|---:|---|
| 129 copies of `été` | 773 | 129 | 129 | 128 | Last (762,767,773) |
| 130 copies | 779 | 130 | 130 | 129 | Whole-page `TooLarge` |
| First page prefixed by `x ` | 775 | 130 | 129 | 128 | Last (764,769,775) |

No other required page approaches that limit. A second error is resetting
the count at each chain and checking only for a 129th consecutive hit.
Every C4 page has just one chain. Check the raw provider result before any
outer limit can mask this error. [The limit is per page](../../document-api.md#L692).

**Order.** Stable ascending sort by `c-a` inside each call preserves every
required list. Overlaps have equal widths. C1's mixed chains go from 5 to 7
bytes or 7 to 11 bytes. H repeats the latter order. C5 deliberately reverses
the widths across *separate* calls. The host can combine those correctly.
On `the the is is` O gives [(0,3,7),(8,10,13)]. The sort reverses them.

**Minimal addition to C4 on both rows.** Keep the existing controls. Send
128 copies of `été ` including the trailing U+0020, followed by each suffix
below in its own whole page. Each page has 132 eligible words and 779 bytes.
Use the same budgets, raw capture, Review and no-partial-output rules.

| Suffix | Would-be findings | Required result |
|---|---:|---|
| `is is to of` | 128 | (6i,6i+5,6i+11) for i=0..126 then (768,770,773) |
| `is is to to` | 129 | Whole-page `TooLarge` |
| `is is is is` | 130 | Whole-page `TooLarge` at the attempted 129th |

The eligible-word counter refuses the first page. The width sort puts its
last hit first. The chain counter misses both overflows.

**One more C1 control.** A checker validating only the first and last scalar
of each token passes. The matching decomposed negative ends in U+0301 and
the punctuation controls never repeat an identical internally punctuated
token. Add `a-b a-b` with []. The shortcut gives (0,3,7). This tests
[the SDK's whole-token predicate](../../sdk-examples.md#L471).

## 2. A separator class can hide a byte shift

**Measured.** X-S rejects RB16's cache by words, positions and flags.
In draw a it is edit 2 on WordCraft and DesignCraft and edit 1 on EffectCraft.
Tab to space adds (0,3,7) before (4,7,11). It changes separator class and
preserves width. C2 independently tries all 24 non-space whitespace scalars.
A cache that collapses them all can fail if those requests share state.
No draw forces a wrong offset for the following stronger cache.

Memoize local triples per effective authority by flags, original byte length
and text with both no-break spaces U+00A0 and U+202F represented by one
class. Keep all other scalars exact. Bind new anchors on every return.
All 72 C2 inputs have distinct keys even in one instance. H uses one such
separator at a time. X never exchanges different widths within that class.
The full-input reuse check in X would catch the collision *if issued*.

**Add a fixed warm X-S trial.** In one admitted occurrence with both flags
true, use `x{A}pad the the{B}x` with A=U+00A0 and B=U+202F. Observe an
unchanged hit. Exchange A and B in a single replacement, then reverse it.
Keep the same admitted 18-byte range, authority and instance. Observe each
first delivery. O goes (7,10,14) → (8,11,15) → (7,10,14). The stale middle
answer would delete `e th` instead of ` the`. The offsets are legal UTF-8
boundaries. Also exchange every pair of tab, U+00A0 and U+2009 in this
fixture. For left width w bytes the answer is (5+w,8+w,12+w). This forces
1- and 2-byte moves both ways. Never carry guest memory across a changed
[authority](../../engine.md#L712).

**X67 coverage.** Both rows compare first deliveries, retain edits and
test Undo followed by another value. Neither requires the [amendment 9
return pass](../LEDGER.md#L409). A restore before a sink can replace the
whole fixture set. It need not exercise a user's individual reverse edits.
After the alternate branch, restore that class and then each earlier class
in reverse drawn order through its normal edit path. Require the first
full output and receipt after each. Include explicit refresh after M,
preserving [the hidden-edit rule](../../adapter.md#L1481). All eight example
canary changes grow the gap. Require both signs for each small shift in a
fixed M control with the same local hit. Keep a dense chain on both sides
of a moved gap so an update to only the first downstream mark fails.

Other unexercised inputs include an isolated change to an admitted style
role and each boundary flag alone on unchanged bytes at one warm occurrence.
G changes language, F clears both flags and V also changes bytes. C3 can
use different occurrences. DesignCraft explicitly freezes frame links,
geometry, style definitions, fonts, grid, sections and wrap neighbors.
Those remain outside layout credit. See the pinned `signature` at
`plugins-designcraft@3352c3c78dcb:crates/compose/src/cache.rs:554–594`.

## 3. Receipt and live guard are separate checks

**Paper.** R covers independent payload captures and recomputed SHA-256
through projection, dispatch, raw reply, admission, display, approval,
draft, adoption, writer inputs, closed bytes and both reopen reads. WC002
adds PDF. DC063 adds composition and the D3 fault. Edge deletion, duplicate,
retarget, foreign scope and attempt-only mutations must each give trace
`Conflict`. A parent-only verifier fails when just the attempt changes.
P2 instead presents an authentic retired request within one attempt and
requires live `Retired`. P3 separates lazy resolution from eager delivery.

**Passing native guard.** Check the displayed diff against the approval
and draft, but trust the displayed candidate and mark. Keep the outside
verifier correct. Both R negatives change the diff. This guard rejects both
and allows the genuine choice. A candidate-only swap would leave the first
diff genuine and let the guard publish under a mismatched Review. A later
trace rejection cannot undo publication. Add independent candidate-only
and mark-only swaps with all other fields genuine. Require both trace
`Conflict` and native `Conflict` under S before publication. Compare the
actual displayed spans even when final text agrees.
[Acceptance rule](../../document-api.md#L697)

**Execution gap.** A dispatch and two equal byte captures cannot identify
a private guest memo hit. X asks for the actual predecessor even there.
Freeze a trusted observation point at the eager memo lookup, fill and
consumption, or use a runner-owned cache and limit reuse credit to observed
stages. Record sink, predecessor identity, current input and consumed result
digests with every drawn value. Keep the independent raw O comparison on
every dispatch. Refuse cache credit where the observer cannot see a hit.

## Rechecks and feasibility

**Measured, 2026-12-13 UTC.** Dependency-free Rust 1.99.1, Unicode 17.0.0,
`cargo run --offline -j 3` under `~/.cache/rb26-1213/`. A U+0020 enumerator
and an SDK-style token scan agreed in 692 comparisons including repeated
controls, all 133 legal shift pairs, C1–C5, gap and tracked pieces and both
plate lengths. U+0345 is alphanumeric. U+0301 is not. I found no incorrect
stated byte triple. I checked the 19 [MX1 classes](MX1-finding-classes.md#L17)
against the credited scope. Pixel quantization and geometric bands have no
direct checker equivalent.

| Earlier failure | Deciding clauses in both rows unless qualified |
|---|---|
| [RB16](RB16-tp-review.md#L34) left folding, flags, preflight | Draw a and every draw lose (8,13,19) under left-only folding. C1 `the THE the` loses (0,3,7). C3 calls 8 and 9 wrongly add (0,3,7) and (2,5,9). C4 page 3 rejects the all-word preflight. C1 and H also reject Unicode simple folding. |
| [RB11](RB11-p07-review.md#L41), [RB12](RB12-p07-review.md#L11) | C1 covers scalar count, digits and normalization. C2 tests both outer delimiters and the join. C3 requires padded success with both flags clear. C4 forces the cap. P1/D5 isolate evidence. P2/P3 and R cover request and resolve faults. H checks logical styled RTL adoption and private gaps. |
| [RB13](RB13-tp-review.md#L62), [RB14](RB14-tp-review.md#L17) | W1/W2 and D1/D2 inspect tracked state, independent saved bytes and fresh readers. W3/D4 compare both stacks through Redo and later Undo. D3 retries failed drafts warm. O/S/R/H are inline. C1 catches stopping after one chain and exact-only multibyte comparison. C5 forces piece order and Next. O fixes labels and severity. |
| [RB15](RB15-tp-review.md#L91), RB16 cache and display | X-N/Hh/K/G/F/V/M and WordCraft Y expose stale projections. O and X-A force tracked gaps and fresh checks. H disables tracking for IME. I and T isolate composition and untracked deletion. D1 and X-A force both successes at the restored counter with F2 starts 16 and 12 bytes on fixed plates. R now forces the diff-only swap. D2 places the asset on P4. |

The [WordCraft draws](P07-wordcraft-gates/report.md#L51) and
[DesignCraft draws](P08-designcraft-gates/report.md#L57) agree on all common
table fields. I parsed all eight sets of tokens, lengths, flags from the
fixtures, rotations, styles, tabs, tags, overlap choices, roles and walk
permutations. The byte and cell witnesses are feasible. In draw a the shift
starts are 9 and 11 bytes, the shifted overlaps start at 8 and 12, RTL ends
at 19 and M moves the evidence from [7,14) to [10,17). The fixed and drawn
6 pt cell models agree with the stated overset and F2 source offsets. The
subset-edge counts including five final comparisons per walk reproduce
41,000 WordCraft, 680 EffectCraft, 36,944 DesignCraft and 80 separate L
comparisons. These are model counts. The reports provide draw values.
Gate-time input digests and actual reuse receipts remain to be captured.

Fresh SHA-256 matched L's JetBrains Mono at the DesignCraft pin, the two
local Noto files and D2's pinned PNG against the report. Independent FNV-1a
and `xtask joins docs --hash` matched all [three WC labels](P07-wordcraft-gates/gates-wordcraft.tsv#L2)
and [two DC labels](P08-designcraft-gates/gates-designcraft.tsv#L2).
TX-R1 separates TP-C, TP-WC, TP-DC and the two pair sides as in
[the roadmap](../../roadmap.md#L227). Full pair credit stays open.

**Source and limits.** Selected text goes through `TextChecker::check` and
`TextChecker::resolve` with `document.read`. Review proposes
`text::ReplaceRange` with `document.propose`. Native seams are
`wordcraft@286aa1442625:crates/engine/src/cmd/review/proofing.rs:43–49`
(`para_issues`), `plugins-designcraft@3352c3c78dcb:crates/engine/src/cmd/changes.rs:11–31`
(`mark_deleted_reporting`) and `plugins-effectcraft@c365cc90aa69:crates/engine/src/cmd/layer.rs:225–231`
(`layer.setText`). An idle guest leaves no hit or adopted redline. I did
not verify an installed route, private cache instrumentation, actual IME,
history, shaping, v6 retention slot, writers, reopen or shipping parity.

Verdict WC002: reject 6fadf82b1c720cc7
Verdict DC063: reject 5dc3418d6756f33f
