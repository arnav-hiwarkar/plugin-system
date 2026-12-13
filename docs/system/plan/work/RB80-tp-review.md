# RB80 · Text pair round 8 · Oracle review

**Reject both rows.** A checker can pass all 1,112,064 scalar trials and still offer a deletion after swallowing a combining mark. P3 also permits UTF-16 deletion offsets. Two further gaps concern word interiors and the native boundary check. The eight recorded draws are feasible in the model.

**Measured, 2026-12-13 UTC.** The existing `xtask joins docs --hash` binary returned `84680b8c6a12f552` for [WC002](P07-wordcraft-gates/wordcraft.tsv#L2) and `620f1a4896557742` for [DC063](P08-designcraft-gates/designcraft.tsv#L45). Clause names below refer to those lines. I read each before its report.

## Four implementations that pass both rows

**Measured examples, paper coverage argument.** Change only the indicated operation. Keep the correct host or guest on every other path, including all receipts, refusals, warm returns and nulls. Each trigger is absent from the entire H/X draw support. Each implementation therefore passes all eight draws with probability 1 under the [amended X70 test](../LEDGER.md#L528). These are single faults on the credited text path.

### 1. C2 can swallow part of the next token

Split at White_Space, then consume any immediately following `Grapheme_Extend` scalars as part of the delimiter. Preserve original offsets. C2 always puts S after an ASCII letter. When S is whitespace the next letter is `t` or `x`. The other marks in C1 and H follow letters, including U+0345 after alpha and U+0301 after e. Neither Xw exchange, any style, deletion or IME case, nor any drawn text places an extender after whitespace.

| Whole piece, both flags true | UTF-8 bytes | O | Faulty result |
| --- | ---: | --- | --- |
| `x` + U+0020 + U+0301 + `the the` | 11 | `[]` | `[(4,7,11)]` |
| `x` + U+3000 + U+FE0F + `the the` | 14 | `[]` | `[(7,10,14)]` |

The mark belongs to the left token of the proposed pair. Neither mark is alphanumeric. The faulty checker drops it and proposes deleting [7,11) or [10,14). The false findings start **after** the mark, so rejecting anchors inside a grapheme does not catch them.

**Add to C2** at the typed boundary on all routes. Run `x` + S + E + `the the` for every Unicode 17 White_Space S and Grapheme_Extend E. Require the original bytes, both flags true, empty raw and Review lists and no fix. The probe found **55,800** false positives in 25 × 2,232 pairs. Even an alphanumeric E makes the two tokens unequal. Keep the two named examples as installed controls.

### 2. P3 can use the wrong unit for every lazy fix

Use correct byte evidence in `TextChecker::check`. In `TextChecker::resolve` count UTF-16 units up to b and c and submit those numbers as byte offsets. Every lazy call uses ASCII `the the the`, including the unchanged control, rechecks and generation changes. C1's multibyte cases run the eager entry. R binds the actual lazy fix only on the supplied inputs.

**Repeat P3** on whole `🙂 the the the`. Require `(5,8,12)` and `(9,12,16)` with deletions [8,12) and [12,16). The faulty ranges [6,10) and [10,14) each select `he t` on valid byte boundaries inside the respective evidence. Compare both fresh alternatives before applying either. Also using `été été été` exercises multibyte words inside evidence, with deletions [5,11) and [11,17).

**Requested failures.** Always taking the first fix fails P3's second resolve. Speculatively deleting [3,7) and rescanning the shortened `the the` gives [3,7) again, failing the same [7,11) requirement. Resolve creates no live deletion. A separate fault triggered only after actual adoption cannot be inferred from those two calls. P3 ends at adoption. W1/D1 test post-adoption checks with the eager entry.

### 3. W never changes just a word interior

Validate every scalar correctly, but compare eligible ASCII words by folded first and last letters and byte length. Compare all other words correctly. This differs from the writer's `EndScalars`, which weakens **eligibility**. All unequal ASCII W choices have distinct first letters. The equal-length unequal ASCII neighbours in the fixed pieces and drawn plates differ at an end. The scalar sweep either separates the words or produces an unequal length. The probe matched O across C2 and 15,753 additional distinct literal and generated strings.

**Add to Xw** on one warm occurrence with unchanged scope and roles. Start with `the the the`, observe the hit, change only byte 5 from h to o, then restore it. Require both overlaps, `[]` on `the toe the`, then both overlaps at first raw return and Review. The shortcut gives both at every step. This also challenges a private memo that omits interior letters. A credited cache still needs X's full observed input comparison.

### 4. P1/D5 can mistake a word boundary for a paragraph end

Keep projection correct. At native revalidation allow a formerly true right flag to survive if the next character is whitespace. This rejects the changed first word and the extension `ater`. C3 and Xw check fresh projections. Neither presents an old approval against an extension starting with whitespace. The writer's own scratch `inherited/src/r8.rs:75–84,113–139` uses adjacent whitespace in its role helper. It gives true for the end of [0,7) in `the the `. [Document API §7.5](../../document-api.md#L1611) requires a visible admitted paragraph endpoint.

**Repeat P1/D5** with one trailing U+0020 inserted at byte 7 under the same frozen hook. Hold [0,7) and the approval fixed. Require `StaleRevision` under S before rescan. The fresh seven bytes have (true,false) and give `[]`. The wrong guard continues. Do not project the extra byte.

## Independent Unicode and arithmetic checks

**Measured.** Rust 1.99.1 reported Unicode (17,0,0). Rust's predicates agreed with White_Space and Alphabetic union general categories Nd, Nl and No across all scalars. Counts were 25 whitespace and 149,106 alphanumeric. C2 yielded 1,112,039 empty lists, 24 single hits shifted by S's original byte width and one two-hit list at U+0020. All 72 other whitespace contexts agreed. The [SDK example](../../sdk-examples.md#L453) splits before testing the literal joiner.

| Alternative | Result and deciding observation |
| --- | --- |
| NFC before splitting and comparison | **Passes C2, fails C1.** NFC changes 1,137 sweep strings and zero lists. U+2000 and U+2001 become same-width U+2002 and U+2003. C1's two decomposed café tokens become an illegal positive. NFC also loses the hit on two alpha-plus-U+0345 tokens. |
| NFKC before splitting and comparison | **Fails C2** on exactly 15 values, U+00A0, U+2000–U+200A, U+202F, U+205F and U+3000. Each becomes U+0020 and adds the first overlap even if endpoints are mapped back. Of 4,982 changed strings only these change the list. C1 also fails. This test uses the normalized joiner. A splitter that retests the original joiner can suppress that extra match. |
| Default Unicode line breaks as token boundaries | **Fails C2.** Keep U+0020 as the joiner and start the left word at the last allowed or mandatory break before the second `the`. In `e S t` the break after S is missing for U+00A0, U+2007 and U+202F. There are 185,317 extra breaks, including U+002D, U+200B and U+65E5. The complete set is in scratch `extra-breaks.txt` as 336 inclusive ranges. U+200B gives (6,9,13) instead of `[]`. The probe specializes LB1–LB31 to this context, with no language tailoring. |

**Public, read 2026-12-13 UTC.** The probe processed the full Unicode 17 files [UnicodeData](https://www.unicode.org/Public/17.0.0/ucd/UnicodeData.txt), [PropList](https://www.unicode.org/Public/17.0.0/ucd/PropList.txt), [DerivedCoreProperties](https://www.unicode.org/Public/17.0.0/ucd/DerivedCoreProperties.txt), [DerivedNormalizationProps](https://www.unicode.org/Public/17.0.0/ucd/DerivedNormalizationProps.txt), [LineBreak](https://www.unicode.org/Public/17.0.0/ucd/LineBreak.txt) and [EastAsianWidth](https://www.unicode.org/Public/17.0.0/ucd/EastAsianWidth.txt). Both composition forms passed all 20,034 [NormalizationTest](https://www.unicode.org/Public/17.0.0/ucd/NormalizationTest.txt) records. I read the rule sections of [UAX #14 revision 55](https://www.unicode.org/reports/tr14/tr14-55.html#LB1) in excerpt.

**DC L, measured.** The pinned `Line` uses f64 (`plugins-designcraft@3352c3c78dcb:crates/compose/src/lib.rs:229–235`). I repeated the writer's `inherited/src/r8.rs:246–264` operations in both precisions. Divide n by 128, multiply by 1,000,000, then call `round_ties_even` once. Both inputs and products are exact dyadic values. Widening an f32 input also leaves both ties exact.

| n | pt | Scaled millionths of a point | f64 bits | f32 bits | Even | Away |
| ---: | ---: | ---: | --- | --- | ---: | ---: |
| 1 | 0.0078125 | 7812.5 | 40be848000000000 | 45f42400 | 7812 | 7813 |
| 3 | 0.0234375 | 23437.5 | 40d6e36000000000 | 46b71b00 | 23438 | 23438 |

Both are true ties. L rejects ties away on the first and truncation on the second. The precision failures in [RB74](RB74-tc-review.md#L126) do not occur here. Live comparator execution remains unverified.

## Writer controls and feasibility

**Measured model, paper clause audit.** I rebuilt the writer's round 8 Rust source in scratch against the proposal folders. The reference log matched. All 76 modes exited 101 with the recorded assertions. Numbers below are one-based data lines in scratch `rejected.tsv`, in writer order. Each has a deciding clause on the hashed line, subject to the observation limits below.

| Modes | Deciding clauses |
| --- | --- |
| 3–5, 14–17, 21, 24, 45–47, 59–61 | C1 scalar minimum, numbers, punctuation, both folds, separate chains, Hangul and the 21/31-byte controls. H rejects simple sigma folding. |
| 6–10, 22, 73 | C2 tab, non-ASCII delimiters, forbidden joiners and U+200B. C3 padded positives and asymmetric cuts. |
| 11–13, 18–20, 23, 50 | C4 pages 1–6 have 128, 129, 128, 128, 129 and 130 uncapped hits. Page four ends with the shorter hit. Pages five and six overflow across chains. Only the trusted attempt profile can decide mode 50. |
| 1–2, 25–31, 65, 67, 71, 75 | WC C6 depths, table, default, direct and paragraph false, warm base and default changes. X-St edits the character grandparent. |
| 32–39, 66, 68, 72 | DC C6 depths, layered language, inherited conditions, both mixed visibility states, warm base and direct Other replacing inherited Probe. |
| 40–44, 48–49, 58 | WC H stored versus visible IME at d=4,8,12 bytes. DC X counter captures and G alternate after Undo. Xw tab, width swaps and both downstream ranges. |
| 51–56, 62–64, 69 | R actual display, isolated live switches, draft, entire item under approval one and attempt-only trace substitution. |
| 57, 70, 74, 76 | D2 version field mutation, P1/D5 right flag, P3 second fix and L first tie respectively. |

**Measured.** [WC seed records](P07-wordcraft-gates/report.md#L571) and [DC records](P08-designcraft-gates/report.md#L552) agree for 712130–712137. I checked the H choices, lengths, order sets, last-class alternatives, masks and plate offsets. Seed a uses p=4, q=7, shifted starts 9 and 11 bytes, canary lengths 4/7/8 bytes, red/ink/one, overlap two first and M/G/W last on WC/EC/DC. With prefix ash, s=4 bytes, F1 is 51 pt, F2 starts at 12 versus 8 bytes and overset starts at 24 then 28 bytes on the long plate. All three L font hashes matched and the pinned P4 PNG is 16 × 16 px. Native font selection remains open.

The writer replay checked 4,230,144 WC, 25,920 EC, 1,866,240 DC and 96 isolated layout transitions. The Xw masks cover all four bit pairs for 55, 10 and 36 non-M pairs respectively. The fixed moves cover both signs of 1–4 bytes and return to 8 bytes. X requires warm hits per sink, first deliveries, forks and reverse returns. **Clarify Xw** by moving “The middle fix deletes [3,7)” next to the 11-byte tab exchange. The immediately preceding 13-byte middle result is empty.

**Paper.** I checked [MX1's 19 classes](MX1-finding-classes.md#L26) and [X66/X67](../joins/README.md#L41). W3/D4 separate typing and adoption through Redo. D1/X-A and D3 distinguish successful and failed-draft collisions. W2/D2 require closed-file fields and both fresh readers. Beyond the interior-letter gap, a WC cache could omit a warm cell table-style change. DC could omit changes to frame geometry, grid or wrap neighbours (`crates/compose/src/cache.rs:554–594`, same DC pin). No warm fixture moves two omitted runs. These broader inputs have no walk credit.

## Observation limits and reproduction

**Source and paper.** Selected text goes through `TextChecker::check`, optional `TextChecker::resolve` and reviewed `text::ReplaceRange` with `document.read` and `document.propose` ([SDK](../../sdk.md#L2205), [document API](../../document-api.md#L679), [roadmap](../../roadmap.md#L227)). WC `wordcraft@286aa1442625:crates/layout/src/para/proof.rs:13–24,102–131` supplies proof properties and omission markers. DC `crates/doc/src/lib.rs:260–273` resolves visibility. An idle checker leaves no positive mark, adoption, history or saved deletion. PDF or thread layout stays unchanged.

R correctly treats WC form state as diagnostic. `crates/ui-egui/src/proofing_pane.rs:98–119` passes replacement text. WC `crates/engine/src/session/run.rs:77` and DC `crates/engine/src/lib.rs:813` take commands. Native conflict needs actual paint and readmission operands under `obs.handoff@1` and publication under `obs.native_state@1`. R expressly defers whole-item native credit. The other live substitutions need that same missing operand. P2/P3 need real delivery gates. C4 correctly defers the Wasm stop to `obs.guest_work@1`. Page six must stop at (771,773,776) before (774,776,779). Equal fuel or an atomic reply cannot prove that. Native stop stays open. See [RN1r](RN1r-review.md#L74) and [RN2](RN2-runner-contract.md#L69).

**Measured only in scratch.** Under `~/.cache/rb80-1213/`, run `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release`. See `src/main.rs:39–229`, `src/norm.rs`, `src/support.rs:3–281`, `output2`, `reference.log` and `rejected.tsv`. No live app, Wasm, IME, guard, cache, layout, writer or reopen ran. DC authored groups and the v6 positive remain open.

Verdict WC002: reject 84680b8c6a12f552
Verdict DC063: reject 620f1a4896557742
