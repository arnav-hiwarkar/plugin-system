# RB58 · DoubledWords and native review

**Reject both rows.** RB37 and RB38 are closed as worded. Three other checkers pass both rows. One new 31-byte paragraph separates all three. Both editors also have a gap between approval and adoption. Each has a separate missing style control. I found no required triple that would fail the correct checker.

Reviewed 2026-12-13 UTC (`date -u`). At `plugins-home@dce0a1b`, I used [WC002 round 6, line 2](P07-wordcraft-gates/wordcraft.tsv#L2) and [DC063 round 5, line 45](P08-designcraft-gates/designcraft.tsv#L45). Clause names below refer to those lines. `xtask joins docs --hash` and the scratch FNV calculation agree with all [three WordCraft bindings](P07-wordcraft-gates/gates-wordcraft.tsv#L2) and [two DesignCraft bindings](P08-designcraft-gates/gates-designcraft.tsv#L2).

## 1. Both rows · C1 misses two Unicode distinctions

**Measured.** I compared three mutations of the [SDK loop](../../sdk-examples.md#L447) with O on 259 distinct combinations of text and boundary flags observed in the eight-draw replay. Each matched all 259, including overflow results. Each still uses original UTF-8 offsets, folds only ASCII and can emit every other O field correctly.

| Wrong rule | Why the rows miss it | Divergence on the new paragraph |
| --- | --- | --- |
| Count UTF-16 units for the two-scalar minimum | Every required repeated alphanumeric singleton fits in one unit. The emoji in C1 and H is outside the repeat and fails the alphanumeric predicate. | Adds (0,4,9), offering to delete a valid single letter and its space |
| Use `is_alphabetic() || is_ascii_digit()` | C1's Arabic digit is a singleton. B2 and the recorded H numeric positives use ASCII digits. H does not require a positive with a non-ASCII number. | Drops (10,14,19) |
| Classify alphanumerics with a table covering only U+0000 through U+FFFF | No required eligible token needs a letter above U+FFFF. The shift controls test byte offsets. | Drops (20,25,31) |

**Paste into C1 in both rows.** On every credited checker route check the whole 31-byte paragraph “𐐀 𐐀 ٣² ٣² 𐐀a 𐐀A” with both flags true. Use U+10400 for each 𐐀 and U+0663 followed by U+00B2 for each ٣². Require exactly [(10,14,19),(20,25,31)] with every O field at raw return and Review before sorting.

## 2. Both rows · R can miss a changed value after approval

**Measured guard model.** R has four changes at display, two after approval and one unchanged success. I ran all seven against each of three guards. One compares the displayed candidate as it stood at display, one does the same for the diff, and one validates the approval but omits the final draft comparison. Each can capture every live field and bind a correct trace. Each gives the required result in all seven cases. Each wrongly continues on just its own additional substitution below. The independent verifier can reject the resulting trace even when the native guard would publish.

The display substitutions start with the wrong candidate or diff. The later switches keep both genuine. No trial changes only the draft. P1/D5 change the source evidence. P2/P3 change request identity, scope or generations. They cannot expose these guards. The [acceptance rule](../../document-api.md#L697) requires the exact reviewed result at adoption. On “the the the” both deletions read back as “the the”, but the source spans are [3,7) and [7,11).

**Paste into R in both rows.** On two further warm copies at the same post-approval pause switch only the live displayed candidate or only the live displayed diff to overlap two. On each adoption route also substitute only overlap two’s valid private draft at the last draft input to native validation, leaving every displayed value and the approval for overlap one genuine. Capture each changed value and its actual consumption. Require independent trace Conflict and, on each adoption route, native Conflict under S before publication for each substitution. Keep the unchanged success.

## 3. Two fixed controls for resolved styles

**WC002.** A projection that ORs inherited and direct `noProof` passes C6. The exclusion copy has no override. X-N sets a direct exclusion and X-St changes the character grandparent with no override. None requires an explicit false to clear an inherited true. Of six model pairs of a Boolean base and absent, false or true direct formatting, only true plus explicit false diverged. WordCraft `286aa1442625`, `crates/doc/src/props.rs:8–12`, `props/char_props.rs:588–604` and `resolve.rs:438–457` replace a supplied property, including false. `crates/layout/src/para/proof.rs:13–23` applies the resulting skip. The command writes explicit false at `crates/engine/src/cmd/tools/actions.rs:65–71`.

**Paste into WC002 C6.** On another deep exclusion copy set only direct noProof false across [0,7), retaining ProbeParaBase.chr.noProof true. Require en-US over [0,7) and both flags true at dispatch, then only [(0,3,7)] at raw return and Review under O and R.

**DC063.** Hiding a run when **any** condition is hidden agrees with O on the empty list and on every single-condition state in X-Hh and C6. It wrongly suppresses the second word in both mixed visibility states. DesignCraft `3352c3c78dcb`, `crates/doc/src/lib.rs:260–273` and `crates/compose/src/lib.rs:1879–1882` require every named condition to be present and hidden. I checked the empty list, both singleton states and all four two-condition states.

**Paste into DC063 C6.** Repeat the deep Hh twin with Probe and Other both assigned through ProbeBase on [4,7). In the same warm story start with both visible, hide Probe, hide Other, show Probe, then show Other. Require the full visible result on every first delivery except when both are hidden, when only “the ” with (true,false) and [] may reach the checker and Review respectively. Keep the same counter, source and style constraints.

## 4. The paragraph cache in the brief

**Neither row decides it.** Cache the paragraph chain’s contribution by assigned style ID within each document. Still resolve character styles, direct formatting and condition visibility afresh. C6 uses separate copies. WC002 X-St edits the **character** grandparent only. X holds other styles fixed. DC063 H leaves style-definition edits open and X freezes them. A cache of the entire final run role that also ignored direct language would already fail X-G. The narrower paragraph cache survives.

**Measured in both style models.** Keep ProbePara → ProbeParaMid → ProbeParaBase. Prime, hit, edit only the base language, then restore. Expected tags were fr-FR, fr-FR, de-DE, fr-FR. The cache gave fr-FR four times. The tuple never changed. This is outside [X67 (3)](../README.md#L65) walk credit and did not determine either verdict.

**Optional fixed C6 extension for both editors.** On the deep French copy observe a warm unchanged hit, edit only ProbeParaBase language to de-DE, then restore fr-FR without reopening or clearing caches. Keep occurrence, assigned style, intervening style, runs, text and scope fixed. On each first dispatch require the current tag over [0,7), both flags true and only [(0,3,7)] at raw return and Review. Credit only this fixed style edit.

Native edit seams are WordCraft `crates/engine/src/cmd/para/styles.rs:436–456,479–481` and `para/lists.rs:198–202` for `styles.modify`, and DesignCraft `crates/engine/src/cmd/style/paragraph.rs:656–669,713–715` for `style.paragraph.edit`. I did not exercise the commands in an editor.

## Prior findings against these lines

| Review | Deciding clauses |
| --- | --- |
| [RB37 F1 and table note](RB37-tp-review.md#L39) | WC O uses the actual paragraph chain and table characters. C6 requires fr-FR or zero dispatch at both depths, a stationary French cell, and de-DE from a default edit elsewhere. M keeps moved cells open. EffectCraft L2 checks projection only. |
| [RB37 F2](RB37-tp-review.md#L84) | DC O follows defaults, paragraph chain, paragraph overrides, character chain and run overrides. C6 requires fr-FR at both depths then de-DE, fr-FR and en-US. Ignoring the inherited condition fails the hidden first delivery of the deep Hh twin. See `crates/doc/src/styles.rs:905–929` at the DC pin. |
| [RB37 Q1–Q2](RB37-tp-review.md#L132) | WC H adds fixed 4, 8 and 12-byte prior Deletes. At 8 bytes both mixed-coordinate tests miss the intersection. Deferral and Busy are required. Tracking-on commit stays open. X-St changes only ProbeBase.noProof below two unchanged character descendants at fixed Paragraph::rev. A parent-only cache dispatches the forbidden second word. |
| [RB37 Q3](RB37-tp-review.md#L162) | DC X captures all ten first edits. W/S/M add 2, G/A add 1, N/Hh/K/F/V add 0. Fork all five advancing classes with Undo and distinct values at equal edited counters. An unexpected move without a third value fails. See `crates/doc/src/story.rs:486,545–552,569–586`, `crates/engine/src/cmd/changes.rs:11–31`, `conditions.rs:41–65` and `edit.rs:276–293`. |
| [RB38 §1](RB38-tp-review.md#L7) | Both C1 lists for “B2 b2 éT ét a_b a_b” require [(0,2,5),(6,9,13)]. Homogeneous classes lose the first, prefix-only folding loses the second and underscore adds (14,17,21). |
| [RB38 §2](RB38-tp-review.md#L19) | Xw exchanges [3,8) on the same warm 11-byte occurrence. The tab-presence key collides while (4,7,11) changes to (0,3,7) and back. X requires predecessor, sink, captured inputs and consumed bytes. A runner hit credits only that observed stage. |
| [RB38 §3](RB38-tp-review.md#L27) | Both R clauses separately change live choice and live mark after genuine approval. Ignoring choice and trusting the early mark each failed exactly its own switch. R also changes attempt alone and separates verifier and native refusal. P2/P3 retain actual stale deliveries. |
| [RB38 C4 limit](RB38-tp-review.md#L40) | Fresh instances and independent append traces require refusal at attempt 129. Page six stops at (771,773,776) and forbids (774,776,779). Collecting 130 then refusing fails. |

## Scope and reproducibility

**Measured.** I instrumented a scratch copy of the writer’s dependency-free probe under `~/.cache/rb58-1213/`. Rust 1.99.1, Unicode 17.0.0, `TMPDIR="$PWD/tmp" cargo run --offline -j 3 -- <absolute-plan-work-directory>`. See `src/rb58.rs:18–138`, `src/wc.rs:275 onward` and `src/dc.rs:405 onward`. The reference exited 0. All 27 selected inherited fault modes exited 101 at their expected assertions. I replayed eight recorded draws, 160 DesignCraft before/after counter pairs and 4,230,144 WordCraft, 25,920 EffectCraft, 1,866,240 DesignCraft and 96 isolated layout model comparisons. The 259 inputs count calls through the instrumented oracle after deduplication, not every possible draw.

**Paper limits.** Against [X67 (1)–(15)](../LEDGER.md#L461) and the [19 MX1 classes](MX1-finding-classes.md#L22), the new failures concern distinguishable fixtures, boundaries and live guards. X specifies per-sink first deliveries, replay, forks and reverse returns. Xw exercises both directions over 4–12 bytes and two sets of five masks. No continuous channel, tile or padding credit follows. W2 and D2 name the PDF and preview producers. I did not verify real producer or format capture, randomness, installed routes, IME, layout, history, files, private reuse or shipping parity.

DC D2 correctly keeps authored groups and v6 open. At the DC pin, `crates/engine/src/cmd/changes.rs:125–139` lists mark spans and kinds. `Cargo.lock:1282–1284` pins `craft-libs@586aec6c0f36`, whose `crates/designcraft-format/src/lib.rs:16–19,47–53` sets version 5 and maps TooNew. No live migration or authored round trip was proved.

Verdict WC002: reject 8d54c4ba64ff370a
Verdict DC063: reject 53896155a8ad1fa6
