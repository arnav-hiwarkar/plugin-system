# RB203 · Text pair round 13 · correctness review

Reviewer: RB203 (Claude Opus 5.5, high). Written 2026-12-13 23:15 UTC (`date -u`).
Paper review of a planning document. No app was run and no cargo command ran in any app checkout.

**Candidates.** WC002 `67ad21b0fd283454` in `P07-wordcraft-gates/wordcraft.tsv` and DC063 `90e06e3915aecb4b` in
`P08-designcraft-gates/designcraft.tsv`. Both hashes printed by `tools/xtask/target/debug/xtask joins docs --hash`
on the study folders. Note: at plugins-home `3c2672e` the round 13 rows and reports are uncommitted working-tree
edits (HEAD still holds round 12). The hashes above match the working tree, so I reviewed that text and each
report's top "Round 13" section.

**Probe.** `~/.cache/rb203-1213/probe/src/main.rs`, SHA-256
`c816f699fa69b7732c0e68cc56bd7395eef5d1a760dc6b7b6a757ddf9d78bbae`, no dependencies, built with
`cargo build -j 3 --offline --release` (TMPDIR and target inside `~/.cache/rb203-1213/`), output
`~/.cache/rb203-1213/probe.log`. It reads Unicode 17.0.0 `UnicodeData.txt` and the property files under
`~/.cache/p07i-1213/ucd/`. It implements O's scan as the row states it (for each U+0020 take the maximal
non-whitespace tokens on each side; each token has at least two scalars, all `char::is_alphanumeric`; compare with
only ASCII A–Z folded; both flags true) and swaps only the word-equality fold.

**Verdict in short.** Reject both rows. The C1 change shared by both rows still lets a one-case fullwidth fold pass,
although the row says that fold fails, and the new uncredited list does not cover compatibility folds to non-ASCII
scalars. DC063's new Xw clause closes RB183's frame finding.

## Both rows · A lowercase-only fullwidth fold passes C1

**Wrong implementation (measured).** Inside word equality, map only U+FF41–U+FF5A (fullwidth a–z) to ASCII, then
fold ASCII A–Z as O does. Scanner, token rule, offsets and output fields are O's.

**Why it passes.** The only fullwidth letter in any clause is U+FF21 (uppercase Ａ). This fold leaves U+FF21 alone,
and O's fold is ASCII-only, so `Ａa` and `aＡ` stay unequal and the piece gives `[]` as O requires. On every C1
piece, the 31-byte paragraph and the E1 `aR aR`/`aR aR aR` pieces for the fullwidth class representatives
(U+FF21, U+FF41, U+FF10: each is the lowest scalar of its class, measured), the probe finds no difference from O.
Neither row nor report contains U+FF41–U+FF5A anywhere (counted with `grep -oP '[\x{FF00}-\x{FFEF}]'`: only `Ａ`
and `２`). The E1 representatives sit in identical tokens, so any fold applied to both words agrees with O there.
The eight draws use ASCII "unequal-folded" words (the, one, red, ink) and identical repeats, so they cannot
separate it either. The comparison is deterministic: it passes with probability 1 over the eight admitted draws.

**Where it is wrong.** `ａa aａ` (U+FF41 at both ends, 9 bytes): O gives `[]`; this checker gives `[(0,4,9)]`.
Also `aa aａ` gives `[(0,2,7)]` against O's `[]`.

**Clause it slips past.** C1 says: "A comparator that maps U+FF21–U+FF3A, U+FF41–U+FF5A or U+FF10–U+FF19 to ASCII
inside word equality emits (0,4,9) on a fullwidth piece and fails". That is true for the U+FF21–U+FF3A and digit
ranges and for the full map. It is false for U+FF41–U+FF5A alone when the case fold is ASCII-only, which is the fold
the row itself specifies ("Compare exact original bytes with only ASCII A–Z folded"). The writer's
`fullwidth-letters-only` fault maps both letter ranges (report table, row "Same, letters only or digits only"), so
the one-case split was never run. The range is not in the 971: those are the circle, font, square, sub, super and
compat sources, and U+FF41–U+FF5A are `<wide>`.

| Checker (probe name) | C1 pieces that differ from O | E1 fullwidth-rep pieces that differ | `ａa aａ` |
| --- | --- | --- | --- |
| reference (O) | none | none | `[]` |
| `upper-fw-then-ascii` (U+FF21–U+FF3A only) | `Ａa aＡ` | none | `[]` |
| `lower-fw-then-ascii` (U+FF41–U+FF5A only) | **none** | **none** | `[(0,4,9)]` |
| `fullwidth-fold` (all 62) | `Ａa aＡ`, `２2 2２` | none | `[(0,4,9)]` |

**Minimal text fix.** Add a separate whole plain C1 piece `ａa aａ` (U+FF41 at both ends, 9 bytes) with the same
requirements as `Ａa aＡ` (exact UTF-8 at dispatch, `[]` at raw return on both entries, no Review mark or fix), and
name it with `Ａa aＡ` as the clause deciding the lowercase range. A stronger fix that also retires the per-tag
argument: one piece `S+t t+S` for each of the 1,007 Rust-alphanumeric sources S whose full compatibility
decomposition is one ASCII letter or digit t (each source then decides its own fold, whatever the range split).

## Both rows · The new uncredited list omits folds to non-ASCII scalars

**Wrong implementation (measured).** Inside word equality, apply the `<narrow>` decomposition (halfwidth katakana
and halfwidth Hangul to their full forms, a common width normalisation), then O's fold. A second measured variant
maps every scalar whose full compatibility decomposition is one non-ASCII scalar (for example U+00B5 to U+03BC).

**Why it passes.** Neither touches ASCII, Ａ, ２, ſ, ı or K. The probe finds no difference from O on any C1 piece or
any E1 fullwidth, halfwidth or U+00B5-class representative piece (all identical-token). No clause pairs a halfwidth
or compatibility spelling with its target in two different tokens.

**Where it is wrong.** `ｶﾀ カタ` (U+FF76 U+FF80, then U+30AB U+30BF): O gives `[]`; the narrow fold gives
`[(0,6,13)]`. `µm μm` (U+00B5, then U+03BC): O `[]`; the second variant gives a finding.

**Clause it slips past.** C1's uncredited list names folds to several scalars, folds making U+0130 equal i, and
"comparators that fold only other compatibility forms to ASCII (… 971 scalars)". Folds to a single non-ASCII scalar
are not named. E1's sentence "A checker that reads code-point identity beyond these properties … earns no E1 credit"
limits E1 credit only; C1 enumerates its own uncredited folds, so a reader takes every other fold as credited.

**Size (measured).** Alphanumeric sources whose full compatibility decomposition is one different non-ASCII
alphanumeric scalar, by first tag: narrow 108, compat 114, font 439, super 169, sub 32, circle 10, isolated 68,
initial 45, medial 45, final 67; 1,097 in all.

**Minimal text fix.** Extend the uncredited sentence: "and comparators that fold compatibility forms to a single
non-ASCII scalar (narrow, compat, font, super, sub, circle and Arabic positional forms, 1,097 alphanumeric sources in
Unicode 17.0.0)". Or enumerate `S+t t+S` pieces for them, as above.

## The 971 count

Measured by full recursive decomposition from `UnicodeData.txt`, grouped by the first decomposition tag, over
non-ASCII scalars whose image is one ASCII letter or digit:

| Tag | Scalars | Rust alphanumeric |
| --- | ---: | ---: |
| canonical (U+212A) | 1 | 1 |
| compat | 15 | 15 |
| wide | 62 | 62 |
| circle | 64 | 62 |
| font | 779 | 753 |
| square | 26 | 26 |
| sub | 27 | 27 |
| super | 61 | 61 |
| Total | 1,035 | 1,007 |

Outside wide, U+017F and U+212A this leaves 971, matching the row and the report's table line for line. The count is
honest. 28 of the 971 are not alphanumeric (2 circle, 26 font) and can never sit in an eligible token, so declaring
them costs nothing. The list's gaps are the two above, not the count.

## Brief items

1. **Width folding.** Uppercase-only fold: decided by C1 `Ａa aＡ`. Lowercase-only fold: passes (first finding).
   Digits: decided by `２2 2２`. Halfwidth-only fold: passes and is not in the 971 or any other declaration (second
   finding). Fullwidth punctuation inside a word: U+FF07 and U+FF3F are each a one-scalar E1 class (measured), so
   C1's "aR aR" run over the 285 non-alphanumeric representatives decides a scanner that counts either as a word
   scalar; other fullwidth punctuation is decided only through its class representative, and E1 declares that
   identity uncredited.
2. **971.** Reproduced (table above).
3. **DC063 Xw.** A host that searches forward from the cached frame when the edit widens and backward when it
   shrinks fails twice: the round 12 widen (cached F2, text moves to F1, forward search misses) and the new shrink
   on the separate occurrence (cached F1, text moves to F2, backward search misses). A host that searches in the
   correct direction for each edit gives the right frame on every credited edit, so it is not observably wrong. A
   host that drops the hint after Undo does a full search and is correct. A host that keeps the pre-Undo F2 hint and
   searches forward fails "require F1 again on both routes". The warm start at 123/51/51 pt makes F1 the hint before
   the shrink, so RB183's backward-from-first-frame host now fails on the shrink. RB183's DC063 finding is closed.
   Feasibility (paper): the 123/51/51 and 75/51/51 layouts are the two states RB184 already reproduced, swapped.
4. **Round 1–12 closures.** Word diff of round 12 (HEAD `3c2672e`) and round 13 rows: WC002 changes only the C1
   sentences (7 hunks, all additions, plus two "and" to comma joins); DC063 the same 7 C1 hunks plus one appended
   Xw passage of 120 words. No round 1–12 text is removed or altered, so every earlier closure stands as written.

## Hard counterexample · NFKC on the second word only

`Ａa aＡ`: the one-sided fold compares `Ａa` with `aA`; O's ASCII fold leaves them unequal, so it emits **no
finding** there, and passes that piece. It is still rejected (measured): the 31-byte paragraph needs `(10,14,19)`
for `٣² ٣²`, and one-sided NFKC turns the second `²` into `2`, so that tuple is missing. It also fails the `é`
pieces (canonical decomposition of U+00E9 on one side) and E1 `aR aR` for the U+FF21, U+FF41, U+FF10, U+FF66,
U+00B2 and U+00B5 class representatives. A one-sided fold of only the 62 wide scalars passes every C1 piece but
fails E1 `aＡ aＡ`, `aａ aａ` and `a０ a０` (the representatives of the three wide classes). So the deciding clauses
are C1's 31-byte paragraph and E1's `aR aR` run, not the new pieces.

## RB183 closure

- Width folding: partly closed. The full map, the uppercase range and the digit range now fail. The lowercase range
  alone still passes.
- DC063 backward-from-first-frame host: closed by the new Xw occurrence.

## Limits

- I measured comparators in a scratch model of O, not the writer's probe, and did not rerun the writer's 85 + 29 +
  11 + 6 inherited faults or the eight draws; I relied on the word diff for item 4.
- I did not read the rows end to end (89 KB and 95 KB); I read C1, O, E1's class and credit sentences, and Xw.
- The E1 class keys use the 12 listed properties from the UCD files with simple defaults for unlisted scalars;
  that matters only for unassigned scalars, which never share a class with the fullwidth letters.
- Xw items are paper reasoning over the row text; no layout was computed.

Verdict WC002: reject 67ad21b0fd283454
Verdict DC063: reject 90e06e3915aecb4b
