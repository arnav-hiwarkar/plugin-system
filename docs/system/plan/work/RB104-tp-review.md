# RB104 · Text pair round 9 · Oracle and enumeration

**Reject both rows.** E2 misses a byte offset error that depends only on the preceding class. E3 misses a guard that uses ASCII whitespace. Its required fresh dispatch also cuts a grapheme in 106 generated edits. The numerical totals and all eight recorded draws reproduce.

**Measured, 2026-12-13 UTC.** I read the candidate lines before their reports. The existing `xtask joins docs --hash` returned `c32e11bc45b9e875` for [WC002](P07-wordcraft-gates/wordcraft.tsv#L2) and `0c42d4dfe41a2098` for [DC063](P08-designcraft-gates/designcraft.tsv#L45). Clause names refer to those two lines. The [WC report](P07-wordcraft-gates/report.md#L80) and [DC report](P08-designcraft-gates/report.md#L80) make the same enumeration claims.

## Passing implementations on both rows

**Measured witnesses, paper coverage argument.** Change one operation at a time. Keep all other operations correct, including fresh checks, refusals, cache receipts, native controls, saves and nulls. Each of the first two faults agrees with the row on its entire generated input family. Neither trigger is in H or X, so eight draws miss each with probability 1. Both contradict an enumerated claim under [X70 and X71](../LEDGER.md#L574). The separate feasibility problem below applies even to the reference.

### E2 · One byte carried into the next scalar

In the lazy resolver, compute each deletion endpoint by summing widths from the piece start. Let `u(c)` be 1 if the UTF-16 length is two units, otherwise 0. Use zero at start. Charge `len_utf8(c) + u(previous) − u(c)` bytes for c. All charges are positive and depend only on the two listed classes. A prefix ending in an astral scalar is one byte short. Every other prefix sums exactly.

**Passes E2 and P3.** In all 171,810 prefixes the varying scalars are followed by a space before any measured endpoint. Both fixed E2 paragraphs and P3 also end each measured prefix on a BMP scalar. Even the C1 astral positive ends each word with ASCII a or A. The probe checked all nine field positions on both findings per prefix. The writer tests one transition at a time with a positive error (`inherited/src/r9.rs:1132–1146`). That cannot detect cancellation.

**Fails on `a𐐀 a𐐀`**, U+10400 twice. O gives (0,5,11) and deletion [5,11). The faulty resolver requests [4,10). Both endpoints split UTF-8 scalars. Rejecting the invalid anchor still fails the required fresh positive.

**Row edit.** Require both entries and every credited consumer on repeated words ending in each legally reachable alphanumeric class. Include `aR aR` and the example above. Also place each legal whitespace class immediately before a finding start. The scratch model found 126 alphanumeric representatives after excluding Prepend, of which 40 reveal the fault. Check actual caret legality before native credit. Claim correctness at observable endpoints only. For any one field with a fixed suffix, subtract the total error for prefix Y from that for XY. If both vanish, the transition error must be `d(X,Y) = f(Y) − f(X)`, where f is the error on a first scalar. Thus the remaining error at any endpoint is f of the last class consumed. Test those classes directly. Restrict this proof to one preceding class. E2 currently excludes three or more preceding scalars and leaves two unspecified.

### E3 · The old whitespace is always U+0020

Use the correct Unicode projection and O. Only at native approval compare old and current neighbours using `is_ascii_whitespace`, retaining a separate paragraph-edge value. Compare bytes, IDs and generations correctly. **Passes all 1,620 role comparisons.** Every change from an end reaches a non-end. Every change from U+0020 reaches a non-whitespace scalar or an end. The writer models White_Space misread as end, never as other (`inherited/src/r9.rs:1004–1029`). P1/D5 use an end extension or changed evidence. C2, E1 and Xw exercise fresh checks without this old approval.

**Fails on two same-width edits.** Stage the whole paragraph, then substitute U+00DF for U+00A0 at the frozen hook. Both are E1 representatives of two bytes each. Keep all E3 stamps, evidence and offsets fixed.

| Before | Approved triple | After | Fresh full O |
| --- | --- | --- | --- |
| `the the` + NBSP + `x` | (0,3,7) | `the theßx` | [] |
| `b` + NBSP + `the the` | (3,6,10) | `bßthe the` | [] |

The guard sees other on both sides of the change and continues. Require `StaleRevision` under S before rescan. **Row edit.** On each edge start from every admitted whitespace representative and change it to every legal non-whitespace representative and to the paragraph edge. Keep the reverse end insertions. The current list varies only the destination class. It cannot support the asserted token class × role product.

### E3 · The fresh seven bytes can be illegal

**Source and measured.** [Document API §7.5](../../document-api.md#L1611) rejects split graphemes and illegal carets. Append representative U+0300 to `the the`. Byte 7 now splits e from its mark. Prepend U+0600 instead. Byte 2 splits Prepend from t. Neither is a mandatory break. The editor can store the text even when the mapped selection is illegal. E3 excludes refused scalars but still requires dispatching these seven bytes.

Across replacement and insertion the right cut fails on 92 edits under GB9/9a and the left cut on 14 under GB9b. These are Unicode counts before any extra native exclusions. WordCraft `286aa1442625`, `crates/doc/src/cluster.rs:43–61`, `is_cluster_boundary`, checks extended boundaries and extra joins. DesignCraft `3352c3c78dcb`, `crates/engine/src/cmd/text/caret.rs:145–155`, `word_or_spaces_at`, uses extended clusters. Its `cmd/text.rs:88–98` selection command floors only to a character boundary. A successful selection alone cannot establish a legal SDK cut.

**Row edit.** Classify the new endpoints independently before dispatch. Require the old approval to expire without publication. For an unmappable endpoint require `StaleAnchor` under [§6](../../document-api.md#L697), no split dispatch and a fresh legal whole-paragraph check against O. Keep the mapped seven-byte assertion for legal cuts. Record native refusals separately from generated counts.

## Unicode checks

**Measured.** All eight cached files matched both reports' SHA-256 tables before use. The five shared files also matched RB80. I expanded UnicodeData ranges, used Cn for unassigned scalars and the four files' missing defaults, then grouped scalars in increasing order. Rust 1.99.1 reported Unicode 17.0.0. Across 1,112,064 scalars there were zero disagreements with White_Space (25) and Alphabetic union Nd/Nl/No (149,106).

| Clause | Independent generator | Result |
| --- | --- | --- |
| C2 | 3 × 1,112,064 | 3,336,192 lists agree, including both outer edges and U+0020 |
| E1 | 3 × 414², 13 whitespace classes | 514,188 lists agree |
| E1 extra | 25 × 2,232 Grapheme_Extend scalars | 55,800 empty lists |
| E2 | 414 + 414² | 171,810 two-hit pieces |
| E3 | 2 × ((414 − 13) + 1 + (414 − 6)) | 1,620 generated edits, subject to the cut problem |
| E4 | Two properties × (n singles + n(n−1) ordered pairs) | 98 WC copies and 72 DC copies |

**E1 passes within its stated restriction.** In the two leading shapes B alone decides whether the final `the the` survives. In the trailing shape A alone decides the first hit. No extra pair can match. Widths are fixed by class. The reports' claim that both scalars must be whitespace is too strong. For example `x` + `a` + space + `the the` still has the final hit. The conclusion holds. Line_Break is already in the key. So are GCB, Word_Break, Default_Ignorable_Code_Point and Extended_Pictographic. Variation_Selector is absent by name but constant within every measured class.

**Hard counterexample passes, explicitly uncredited.** Indic_Conjunct_Break splits classes. U+0818 and U+094D share all twelve properties. The former represents the class and has InCB Extend, the latter Linker. Treat a Linker in this class after an InCB Consonant as a delimiter. On `x` + U+0915 + U+094D + `the the` this yields (7,10,14) instead of []. No representative pair triggers it. Neither does White_Space × extender or a single scalar between the fixed ASCII neighbours. E1 explicitly excludes other properties. C2 claims only its three single-scalar shapes. This escape does not reject either row.

**Public excerpt, 2026-12-13 UTC.** I used [Unicode 17 UAX #29 §3.1.1](https://www.unicode.org/reports/tr29/tr29-47.html#Grapheme_Cluster_Boundary_Rules) for the following prefix-specific checks. GB11 can join pictograph–ZWJ–pictograph. GB12/13 depend on regional-indicator parity. GB9c needs a consonant sequence with a linker. None can require a third varied scalar to decide an E1 positive or an E2 prefix followed by ASCII space. The three-scalar generalization remains outside E1. E3's illegal cuts already arise with two scalars.

* **Astral-only UTF-16 fails E2.** 67,804 prefixes contain an astral scalar. U+1F1E6 and the space occupy five bytes but three UTF-16 units. The first finding starts at byte 5.
* **Legacy and extended grapheme offsets both fail E2.** Each differs from bytes on 170,941 prefixes. They differ from each other on 8,008. For `a` + U+0903 + space the counts are five bytes, three legacy clusters and two extended clusters. E2's fixed prefix including the space has eight bytes, five UTF-16 units, four scalars and three clusters in either variant. The writer's `r9.rs:312–325` counts non-extenders. That shortcut works on the fixed witness but misses a leading extender and Prepend. The scratch counter implements only the rules needed for these prefix shapes.

## Crosses, history and draws

**Paper and measured.** E5's three arms catch ID-only and range-only guards. The report's item identity × offsets factorisation assumes the guard compares byte ranges correctly. A guard can check the ID, compare ranges when both ends fit the UTF-16 length and skip that comparison on conversion failure. It passes the writer's ASCII E5 arms and all genuine E2 positives. On the 19-byte E2 piece the UTF-16 length is 16. Updating the approved ID from (8,11,15) to (12,15,19) now continues. Run E5 on multibyte E2 overlaps and require conversion failures to refuse, or withhold the pair pending a verified byte comparison at the actual guard. This example assumes the permitted mutable record and ASCII E5 realization.

**Xh needs an applicability table.** Xh says to Undo every class at a sink with history. V clips a selection and F changes authority. WC `crates/engine/src/cmd/caret.rs:61` makes `select.range` pure. DC `crates/engine/src/cmd/text.rs:88` makes `text.select` noundo. Neither creates a history step for V. Undo can reach an unrelated edit. See WC `session/history.rs:233–255` and DC `cmd/edit.rs:276–319`. Use the normal inverse for those classes and withhold native history credit. For each genuinely undoable class require its own applicable commands and first deliveries on one history stack. “Two classes” and “one class” leave the tested classes unspecified. WC `cmd/edit.rs:52–76` exposes `edit.undoTo`, DC `cmd/file/registry.rs:63` exposes `file.revert`, and EC `c365cc90aa69` `crates/engine/src/cmd/app_more.rs:733` and `cmd/edit.rs:1059–1100` expose both history forms. The writer's `r9.rs:1160–1245` models abstract state numbers. It cannot establish that each fixture creates the necessary entry.

**Measured.** I parsed both [WC](P07-wordcraft-gates/report.md#L189) and [DC](P08-designcraft-gates/report.md#L189) tables. The fixed H choices, canary lengths, rotations, styles, plate words and offsets admit all eight recipes in the model. I independently replayed the printed MT19937 integer seed, sampling without replacement and route-order redraw rule for 712130–712137. All 24 permutations and redraw counts match. Use the second table for X. The older `first_walk` column omits St and A.

| Seed | Canary lengths in bytes | Shifted starts in bytes | WC / EC / DC last | Redraws |
| --- | --- | --- | --- | --- |
| 712130 | 4, 7, 8 | 9, 11 | M / G / W | 0, 0, 0 |
| 712131 | 4, 7, 5 | 13, 6 | A / S / S | 0, 0, 1 |

The writer replay reproduced 4,230,144 WC, 25,920 EC, 1,866,240 DC and 96 layout admission comparisons. Xw's masks cover all four bit pairs for 55, 10 and 36 non-M pairs respectively. X requires first deliveries, dense ±1–4 byte moves, alternate forks and reverse returns. Against [MX1](MX1-finding-classes.md#L20) and [X67](../LEDGER.md#L571), untested warm dependencies include a final-word-only change (`the the toe` keeps only the first hit), two gaps in one occurrence, WC table-style changes and DC frame geometry, grid or wrap neighbours (`crates/compose/src/cache.rs:554–594`). Keep those outside walk credit. The recorded H/X values do not resolve Xh or E3 feasibility.

## Prior faults and proof limits

**Measured replay and paper audit.** I rebuilt the writer's dependency-free Rust sources in scratch. The reference log matched exactly. All 85 modes exited 101 at the recorded assertion. The following numbers are one-based data rows in `checked.tsv`, excluding its header.

| Modes | Deciding row requirement |
| --- | --- |
| 3–5, 14–17, 21, 24, 45–47, 59–61 | C1 singleton, scalar, mixed number, punctuation, fold, overlap and ordered-chain cases, H sigma control |
| 6–10, 22, 73, 81–82 | C2 three shapes, C3 bare and padded cuts, Xw right switch, E1 extender after tab |
| 11–13, 18–20, 23, 50 | C4 six pages, raw order, atomic cap and attempted 129th finding |
| 1–2, 25–31, 65, 67, 71, 75, 79 | WC C6 default, table and chain overrides, X-St warm base change, E4 paragraph versus character |
| 32–39, 66, 68, 72, 80 | DC C6 layered language and condition visibility, E4 explicit empty over inherited Probe |
| 40–44, 48–49, 58, 84 | WC H stored IME coordinates, DC X counters and forks, Xw exchanges, downstream moves and middle byte 5 |
| 51–56, 62–64, 69, 78 | R trace attempt, separate display, live and draft substitutions, coherent switch and E5 same-ID arm |
| 57, 70, 74, 76–77, 83, 85 | D2 reader field, P1/D5 extension, P3 second resolve, L first tie, E3 left edge, E2 lazy bytes and E3 deletion to end |

**Source and paper.** [DoubledWords](../../sdk-examples.md#L432) uses `TextChecker::check` and optional `TextChecker::resolve` over `text.selection@1` with `document.read`. The user reviews a `text::ReplaceRange` under `document.propose`. An idle guest leaves no hit, deletion, history, saved redline or PDF/thread change. WC `crates/ui-egui/src/proofing_pane.rs:98–119` holds form state. R correctly makes it diagnostic. WC `crates/engine/src/session/run.rs:77` and DC `crates/engine/src/lib.rs:813` receive native commands. E5 explicitly withholds native R/E5 credit pending actual paint and approval reads under `obs.handoff@1` and independent `obs.native_state@1` barriers. E3 also needs the live guard inputs. C4 correctly defers the exact Wasm stop to `obs.guest_work@1`. Page six can attempt (774,776,779) after (771,773,776) and still return identical `TooLarge`. Native stop stays open. See [RN1](RN1-runner-observables.md#L81) and [RN1r](RN1r-review.md#L74).

**Reproduction.** In `~/.cache/rb104-1213/` run `TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --release --offline -j 3`. Independent sources are `src/main.rs` (SHA-256 `9324578d2969ef8e80a6be41880bb4902d3171221d8a8d8ae3f52aecdf43ad8b`) and `src/draw.rs` (`2cdc026ef31094d592eda876212321089c2f4a9f1e6c5ce45cbcefb760bce37e`). See `results`, `replay.log` and `checked.tsv`. The latter matches the writer's mutation log SHA-256 `84ae5e82fd48ddd122b5447178a270db4a4f0fa1ea388857013679107ccad913`. No live app, guest, recorder, IME, history, cache, native guard, layout, writer or reopen was verified.

Verdict WC002: reject c32e11bc45b9e875
Verdict DC063: reject 0c42d4dfe41a2098
