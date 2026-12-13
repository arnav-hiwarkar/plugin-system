# RB38 · DoubledWords oracle and receipts

**Reject both rows.** Three checkers pass every required input but give different wrong answers on one short paragraph. A private memo can also forget where a tab occurs. The new mark-only control catches the guard in RB26. It leaves the selected finding and the interval between display and adoption unchallenged.

**Scope, 13 December 2026 UTC.** I read [WC002 round 5](P07-wordcraft-gates/wordcraft.tsv#L2) and [DC063 round 4](P08-designcraft-gates/designcraft.tsv#L45) before the reports. Clause names below refer to those exact proposed lines. Each counterexample changes one behavior. The rest of the implementation can be correct, including refusals, history, layout, saves and WC002-wide. The prescribed runs still produce real hits, fixes, adoptions, receipts and warm results. Neither null detects a difference.

## 1. One C1 input separates three passing checkers

**Measured.** Add the whole paragraph `B2 b2 éT ét a_b a_b` on each credited checker route with both flags true. Use U+00E9. Require exactly **[(0,2,5),(6,9,13)]** at raw return and Review, with all O fields. Triples give evidence start, deletion start and common end in UTF-8 bytes.

| Wrong implementation | Why C1–C5, H and X miss it | Result on this paragraph |
|---|---|---|
| Require either all alphabetic or all numeric scalars in a word | The required numeric and letter positives are separate. No repeat mixes a letter with a digit. | Only (6,9,13) |
| Fold the leading ASCII run of each token, then compare the remainder exactly | Every varied ASCII capital in the accented positives precedes the first non-ASCII scalar. The other positive multibyte pairs match exactly. | Only (0,2,5) |
| Allow underscore in addition to alphanumeric scalars | The internal punctuation test uses a hyphen. An identifier predicate also rejects that hyphen. | Adds (14,17,21) |

These errors concern the [frozen rule](../../sdk-examples.md#L447). No extra Unicode convention is needed. The first predicate changes the quantifier. The second misses ASCII letters after a multibyte scalar. The third admits an invalid scalar.

## 2. The position of a one-byte separator

**Measured.** Within one effective authority, key a private memo of local triples by both flags, a bit for whether the piece contains a tab, and the original text with each tab replaced by a space. Rebind anchors and requests on every dispatch. X-S changes the bit or the normalized bytes. Xw exchanges separators of different byte widths, so the normalized strings still differ. C2 never moves a tab to the other join in a triple. Every one of the 316 distinct text and flag inputs I checked had a distinct key, even before partitioning by authority.

**Add to Xw on every sink.** Warm the full 11-byte `the<TAB>the the` with both flags true. Observe an unchanged hit. In one native replacement exchange the tab and space to give `the the<TAB>the`, then reverse it. Keep the same occurrence, range, authority and provider instance. Check first deliveries under O and R. The lists must be [(4,7,11)] → [(0,3,7)] → [(4,7,11)]. The middle stale fix would delete a tab and the third word at [7,11). The correct fix deletes a space and the second word at [3,7). Both sets of endpoints are legal.

**Private reuse credit.** Both X clauses expressly limit credit to the observed stage. A runner-owned hit proves only that cache's reuse. R still needs dispatch and fresh binding. X still compares every raw reply to O. The predecessor, sink and recomputed full-input SHA-256 checks apply to each credited reuse. I found no clause granting private hit credit from equal captures. A trusted lookup, fill and consumption observation remains necessary for that credit under [X68](../LEDGER.md#L432). A stale private answer fails O even if its origin is invisible. The missing trigger above is within the varied separator class.

## 3. Review and adoption

**Paper with a measured guard model.** R explicitly substitutes only the actual displayed mark while keeping the first choice, candidate, draft, diff and approval genuine. Both trace and native guard must return `Conflict` before adoption under S. A guard ignoring the mark fails. The same applies to the candidate alone, diff alone and combined substitution.

Two different guards still pass the four negatives and genuine control.

- Compare mark, candidate, diff and draft to the approval but omit the selected finding. R keeps the first choice on all four negatives. P2 changes the request or scope. Neither changes only the choice within one authentic two-hit reply. The independent verifier can be correct while the native guard would publish.
- Validate the mark at display and reuse that snapshot at acceptance. A mark already wrong at display fails. No clause explicitly starts with a genuine display and approval, then changes only the live mark before the guard reads it. This timing distinction matters if the mark can change independently.

**Minimal R addition.** On separate warm copies display and approve overlap one genuinely. Pause before native acceptance. Change only the selected finding to overlap two on one copy and only the live displayed mark on another. Preserve the request, grants, document, native text selection, other displayed values, draft and approval. Capture both states and the guard's actual inputs. Require independent trace and native `Conflict` under S before publication. Keep the unchanged positive. This exercises [readmission](../../adapter.md#L1476) and [acceptance](../../document-api.md#L697).

**Custody.** R covers both sides of projection, dispatch, return, admission, display, approval, private draft, adoption, writer, closed artifact and fresh reads. It includes lazy resolution, WordCraft PDF and DesignCraft composition and D3. It requires exact bytes, recomputed SHA-256 and decoded comparisons. A parent-only verifier fails the attempt-only mutation with unchanged request, links and hashes. P2's retired request within one attempt and P3's delayed real resolves across each generation change test separate live guards. The writer's 63 model challenges use a linear graph and four display cases. They do not demonstrate installed branching traces.

## Earlier failures and boundary checks

**Measured.** On draw a, seed 712130, and every other draw, C4 runs these fixed pages. Counts below precede the page limit. A refusal must expose no partial output.

| Page | UTF-8 bytes | Eligible words | Findings by chain | Required outcome |
|---|---:|---:|---|---|
| 1 | 773 | 129 | 128 | Last (762,767,773) |
| 2 | 779 | 130 | 129 | TooLarge |
| 3 | 775 | 129 | 128 | Last (764,769,775) |
| 4 | 779 | 132 | 127 + 1 | Last (768,770,773) |
| 5 | 779 | 132 | 127 + 1 + 1 | TooLarge at (774,776,779) |
| 6 | 779 | 132 | 127 + 3 | TooLarge at (771,773,776) |

[RB26](RB26-tp-review.md#L17)'s eligible-word preflight refuses page 4. Its ascending width sort moves the last 5-byte finding ahead of (0,5,11). The chain counter wrongly succeeds with 129 and 130 findings on pages 5 and 6. C1's `a-b a-b` rejects the endpoint-only predicate's (0,3,7). Xw's 18-byte exchange forces (7,10,14) → (8,11,15) → (7,10,14). The old merged no-break-space memo fails on the first exchange.

**Observation limit.** A single terminal reply proves whole-page refusal. On page 6 a guest that privately collects all 130 hits and only then refuses gives the same observations as an immediate refusal on hit 129. If stopping at the attempted 129th is itself credited, freeze an independent observation at that decision and require no attempt at (774,776,779) on page 6. Otherwise specify the externally visible [128-per-page limit](../../document-api.md#L692) and leave internal stopping time uncredited.

| Previous review | Deciding clauses in the current lines |
|---|---|
| [RB11](RB11-p07-review.md#L41), [RB12](RB12-p07-review.md#L11) | C1 distinguishes two scalars, digits, multibyte singletons and normalization. U+0345 qualifies and U+0301 does not. C2 exercises all 24 other whitespace scalars in three contexts. C3 requires the internal padded hit with both flags false. C4 rejects early caps and truncation. O fixes the tuple. H covers styled RTL and hidden twins. P1/D5 isolate changed evidence. P2/P3 force live stale delivery. |
| [RB13](RB13-tp-review.md#L62), [RB14](RB14-tp-review.md#L17) | W3/D4 check both stacks through each Redo and later Undo. D3 retries both branches warm. W2/D2 read closed files in fresh processes. D2 uses P4. O/S/R/H are inline. C1 forces two chains, ASCII folding inside multibyte words and mixed Hangul. C5 requires left (7,10,14) before right (4,6,9) and Next. R challenges display and attempt identity. |
| [RB15](RB15-tp-review.md#L93), [RB16](RB16-tp-review.md#L34) | O and X-A omit tracked bytes as barriers and demand fresh checks. I and tracking-off H separate IME deferral and commit. T checks untracked deletion. C1 `the THE the`, H `aς aσ`, C3 calls 8 and 9 and C4 page 3 reject one-sided folding, simple folding, whole-piece-only flags and total-word preflight. X-S changes a tab at fixed positions. D1 and X-A distinguish F2 starts 16 and 12 bytes on fixed plates after Undo. |
| [RB25](RB25-tp-review.md#L32) | WordCraft H maps visible [4,7) into stored [d+4,d+7) for every allowed prior Delete length. The tracking-on branch requires deferral, Busy and cancel retirement only. X-St changes inherited noProof with the paragraph counter fixed. DesignCraft X forks every story-counter edit, including G. In draw a G must deliver fr-FR, Undo, then de-DE at the same edited counter. |

## Feasibility and limits

**Measured.** Rust 1.99.1 with Unicode 17.0.0, dependency-free, `cargo run --offline -j 3` in `~/.cache/rb38-1213/`. I instrumented a scratch copy of the writer's probe, replayed its 25 mutation trials and added an independent adjacent-token scan, three mutants, memo and guard checks. The scan agreed with the frozen loop on 316 distinct inputs including extra controls. I found no wrong required triple. A separate table check matched all eight [WordCraft](P07-wordcraft-gates/report.md#L94) and [DesignCraft](P08-designcraft-gates/report.md#L90) records to the replay inputs, including both alternatives, rotations, roles, tags, styles, order and plate geometry. The model witnesses are feasible. I replayed the recorded values. I did not verify random independence at gate time.

I reproduced the product counts by multiplying the number of complete states by the sum of alternatives available from each state and by the number of draws and plates. The counts are 4,230,144 WordCraft, 25,920 EffectCraft, 1,866,240 DesignCraft and 96 isolated L comparisons. These are model comparisons. Xw checks both single flags and all six signed gap shifts of 1–3 bytes with two hits on each side. X requires first deliveries, named hits, kept edits, Undo and a different last value, then a reverse return. I checked [X66 and X67 through amendment 9](../joins/README.md#L41) against the [19 MX1 classes](MX1-finding-classes.md#L17). Continuous levels have no checker equivalent. No isolated admitted style-role-only change or legal-caret-map-only change is required warm. DesignCraft freezes frame links, geometry, fonts, style definitions, grid, sections and wrap neighbours. Those omissions remain outside the declared walk credit.

**Source.** The [selected-text workflow](../../roadmap.md#L227) uses `TextChecker::check` and `TextChecker::resolve` with `document.read`, then reviewed `text::ReplaceRange` with `document.propose`. Native seams are WordCraft `286aa1442625`, `crates/engine/src/cmd/review/proofing.rs:43–49` (`para_issues`), DesignCraft `3352c3c78dcb`, `crates/engine/src/cmd/changes.rs:11–31` (`mark_deleted_reporting`), and EffectCraft `c365cc90aa69`, `crates/engine/src/cmd/layer.rs:225–231` (`layer.setText`). An idle guest leaves no hit or accepted deletion. WordCraft's `crates/layout/src/para/proof.rs:13–23,102–129` and `crates/doc/src/ime_text.rs:491–505` support the resolved exclusions and coordinate split. DesignCraft's `crates/doc/src/story.rs:569–586`, `crates/engine/src/cmd/edit.rs:276–293` and `crates/compose/src/cache.rs:554–594` support the counter fork and wider layout inputs.

Fresh SHA-256 matched the three L fonts and [D2 icon](P08-designcraft-gates/report.md#L374). FNV-1a and `xtask joins docs --hash` matched all five manifest entries. I did not run an installed guest or editor, observe private reuse, or verify native IME, layout, history, retained storage, writer, reopen or shipping parity.

Verdict WC002: reject 9c7ac70b4130b576
Verdict DC063: reject dd7976186d0733fb
