## Round 13 · 2026-12-13 UTC

**DC063 · `90e06e3915aecb4b` · partial+converted.** The study copy changes only
[DC063](designcraft.tsv) of 100 rows. Its [manifest](gates-designcraft.tsv) binds 2 gates
to correctness review RB203 and recomputation review RB204. The
[companion study](../P07-wordcraft-gates/report.md) carries the same C1 change.

[RB183](../RB183-tp-review.md) rejected round 12 and
[RB184](../RB184-tp-review.md) accepted it. Every figure RB184 reproduced is
kept: the E3 counts 3,734 and 4,556, the C1 case-mapping scalar set, the
129-copy C5 repeat, the width-only frame move and all eight draws. This round
makes only the minimal fixes RB183 gives and answers the hard counterexample
with a declaration. Clauses, counts and limits not named here are as in
[round 12](#round-12--2026-12-13-utc).

### Closures

| Finding | Row change | Wrong implementation (probe name) | Deciding clause | Full mismatches | With that clause removed |
| --- | --- | --- | --- | ---: | ---: |
| RB183 both rows, single-scalar width folding | C1 adds whole plain `Ａa aＡ` (U+FF21 at both ends) and `２2 2２` (U+FF12 at both ends), 9 bytes each, both flags true: exact UTF-8 at dispatch, `[]` at raw return on both entries, no Review mark or fix | Maps U+FF21–U+FF3A, U+FF41–U+FF5A and U+FF10–U+FF19 to ASCII inside word equality only (`fullwidth-fold`) | C1 `Ａa aＡ` and `２2 2２` | 2 | 0 |
| Same, letters only or digits only | Same | `fullwidth-letters-only`, `fullwidth-digits-only` | C1 `Ａa aＡ`, C1 `２2 2２` respectively (asserted in `r13.log`) | 1 each | 0 each |
| RB183 DC063, initial-frame hint searched backward | Xw adds a warm start at 123/51/51 pt on a separate occurrence, a shrink of F1 to 75 pt that must reach F2, and the inverse and Undo back to F1 | Caches the frame of first resolution and searches backward from it (`initial-hint-backward`) | Xw warm-start shrink to F2 | 1 | 0 |

A "full mismatch" is a comparison the named clause fails, counted per fixed piece or sequence. Each full fault exits
101 in the probe and each ablation exits 0 (`r13-faults.tsv`, `r13.log`).

### C1 fullwidth pieces

**Row text.** C1's separate whole plain pieces now also include `Ａa aＡ`
(U+FF21 at both ends, 9 bytes) and `２2 2２` (U+FF12 at both ends, 9 bytes),
used the same way as the round 12 pieces. Each requires the exact UTF-8 at
dispatch, `[]` at raw return on both entries and no Review mark or fix. The
row says a comparator mapping U+FF21–U+FF3A, U+FF41–U+FF5A or U+FF10–U+FF19
to ASCII inside word equality emits (0,4,9) on a fullwidth piece and fails,
and so does an NFKC or NFKC casefold comparator. The uncredited list now names
folds to several scalars, any fold that makes U+0130 equal to i (Turkic or
simple lowercase, as RB183 asked) and comparators that fold only other
compatibility forms (971 scalars, below). The route is unchanged:
`TextChecker::check`, `document.read` for dispatch and `document.propose`
for the potential `text::ReplaceRange`. An idle guest leaves zero findings and
no edit, and C1's positive controls distinguish that null.

**Measured model.** Each piece has two eligible four-byte words with two
scalars each. O (only ASCII A–Z folded) and the frozen probe scanner and
oracle give `[]` on both. Mismatching pieces per checker, over the six C1
case pieces:

| Checker (probe name) | Round 12 pieces (`ſs sſ`, `ıi iı`, `Kk kK`, `ss SS`) | `Ａa aＡ` | `２2 2２` |
| --- | --- | --- | --- |
| O (`reference`) | none | `[]` | `[]` |
| `upper-path` | `ſs sſ`, `ıi iı` | `[]` | `[]` |
| `lower-path` | `Kk kK` | `[]` | `[]` |
| `both-paths` | all three non-ASCII | `[]` | `[]` |
| `fullwidth-fold` | none | `[(0,4,9)]` | `[(0,4,9)]` |
| `fullwidth-letters-only` | none | `[(0,4,9)]` | `[]` |
| `fullwidth-digits-only` | none | `[]` | `[(0,4,9)]` |
| NFKD, then O's fold | `ſs sſ`, `Kk kK` | `[(0,4,9)]` | `[(0,4,9)]` |

The width checkers pass the round 12 C1, which reproduces RB183. Each new
piece is the only clause that fails its half of the width map, so removing
either lets that half pass. The width checker also gives 0 differences from O
on all 2,224,128 E1 same-scalar shapes, as RB183 found. The round 12 case-path
checkers fail exactly as before. The NFKC casefold claim in the row is
derived, not run: that fold maps U+FF21 to a, so it fails `Ａa aＡ`, and RB183
measured that it already fails C1.

### Hard counterexample: NFKC inside equality

**Answer.** A whole NFKC comparator is caught. Comparing NFKD images
(equivalent to NFKC equality) and then folding ASCII case fails `ſs sſ` and
`Kk kK` already, and now both fullwidth pieces. A comparator that folds only
one other compatibility class is not caught by any C1 piece, so those classes
are declared uncredited in the row rather than enumerated.

**Measured over all 1,112,064 scalars.** The probe builds the full
compatibility decomposition from Unicode 17.0.0 `UnicodeData.txt`
(SHA-256 `2e1efc1dcb59c575eedf5ccae60f95229f706ee6d031835247d843c11d96470c`), with Hangul decomposition and canonical
ordering. It groups the non-ASCII scalars whose full decomposition is one
ASCII letter or digit by the tag of their first decomposition step. For each
group it runs a comparator that maps only that group to ASCII inside equality:

| Tag | Scalars | Rust alphanumeric | Example sources | C1 pieces failed by that group alone |
| --- | ---: | ---: | --- | --- |
| canonical | 1 | 1 | U+212A | `Kk kK` |
| compat | 15 | 15 | U+017F, U+2160, U+2164 | `ſs sſ` (U+017F only) |
| wide | 62 | 62 | U+FF10–U+FF19, U+FF21–U+FF3A, U+FF41–U+FF5A | `Ａa aＡ`, `２2 2２` |
| circle | 64 | 62 | U+2460, U+2461, U+2462 | none |
| font | 779 | 753 | U+2102, U+210A, U+210B | none |
| square | 26 | 26 | U+1F130, U+1F131, U+1F132 | none |
| sub | 27 | 27 | U+1D62, U+1D63, U+1D64 | none |
| super | 61 | 61 | U+00AA, U+00B2, U+00B3 | none |
| Total | 1,035 | 1,007 | | |

The totals match RB183's `NFKC_CF` counts (1,035 and 1,007) by a different
route. Circle, font, square, sub, super and the 14 compat sources other than
U+017F are 64 + 779 + 26 + 27 + 61 + 14 = 971 scalars. By the same model a
superscript-only fold would report `²2 2²`, which no C1 piece contains
(hypothesis, not run as a piece). Ligatures (U+FB00–U+FB06)
expand to several scalars and were already uncredited. Adding one piece per
tag would credit only that tag's witness, not the class, so the row declares
the class instead. Under amended X70(7) this is a declaration only: no draw is
admitted or rejected by it.

### Xw warm start in the wider frame

**Row text.** After the round 12 sequence, Xw starts the same three-frame
thread on a separate occurrence at 123, 51 and 51 pt, showing
`oak ash elm the the` / `fir yew` / `dog`, and observes a warm Review and
navigation on F1 at the actual consumer. It then moves only F1's right edge to
75 pt and requires the first current Review and navigation on F2 with evidence
[12,19) and deletion [15,19). The reverse resize and, separately, Undo must
give F1 again on both routes. The first consumed composition, the actual
destination and any approval retirement are captured under
`obs.first_delivery@1` and `obs.handoff@1`. An idle guest leaves the native
reflow and no finding.

**Measured model.** L's 6 pt cell model as in round 12, frames of evidence
[12,19) at (start, resize, inverse). Deletion [15,19) lands in the same frame
in every state.

| Navigator (probe name) | Cold start at 75 pt | Mismatches | Warm start at 123 pt | Mismatches |
| --- | --- | ---: | --- | ---: |
| Current layout (`Reference`) | F2, F1, F2 | 0 | F1, F2, F1 | 0 |
| First stored frame (`StaleFrame`, round 12 `stale-frame`) | F2, F2, F2 | 1 | F1, F1, F1 | 1 |
| Immediately previous frame (`PreviousFrame`) | F2, F2, F1 | 2 | F1, F1, F2 | 2 |
| Initial hint, search backward (`InitialHintBackward`) | F2, F1, F2 | 0 | F1, F1, F1 | 1 |

The hint navigator reproduces RB183's `[F2,F1,F2]` on the round 12 sequence.
On the warm start its hint is F1. After the shrink the range is on F2, which
a backward search from F1 never reaches, so it navigates to F1 and fails.
Removing the warm-start sequence lets it pass. This covers the other initial
state of the same fixed witness only. It claims no general frame geometry.

**Source.** As in round 12, RB157's citations at DesignCraft `3352c3c78dcb`
for `text.thread`, `transform.resize` and `caret_line`. I did not reopen them
in this round. [Document API §7.5](../../../document-api.md#L1618)

### Regression checks

**Measured model.** With the rebuilt probe, `check13.py` ran `--r13`, the
two named faults with and without ablation (exit 101 and 0) and `--r12`,
whose log is byte-identical to round 12's `r12.log`. `check13r12.py` ran the
six round 12 faults: each exits 101 and each ablation exits 0. `check11.py`
reproduced the 11 round 11 faults at their round 11 counts, with the map and
no-map models at 0. `check_inherited.py reference prior new` reproduced the
logged round 10 observations, the 85 inherited faults and the 29 round 10
variants with their ablations. The round 13 changes only add requirements, so
none of these can start passing. The new faults `fullwidth-fold`, `fullwidth-letters-only`, `fullwidth-digits-only` and `initial-hint-backward` fail and their
ablations pass. Their pass probability on these deterministic comparisons
is 0, below 0.05.

**Rules.** Amended X70: (2) and (3) are unchanged, since no tie or neighbour
operand moved. (4) every new clause is a fixed piece or sequence with a printed
expected outcome. (7) the fault catalogue never admits or rejects a draw, and
admission still reads only H legality and change in the independent semantic
reference. X71 axis pairs, X66, X67 (1)–(18), X69, MX1 and MX3 keep the round
12 measurements and limits. Native credit for the new pieces and the warm-start sequence still
waits for the trusted runner observations named in the row. [Ledger](../../LEDGER.md)

### Draw generator and every admitted value

The H inputs, seeds and orders are unchanged from rounds 11 and 12. They are
repeated here so this section replays alone; `replay13.py` reads only this copy.


**Replay.** Use the following two tables in order. The H inputs and third
canaries are fixed worked choices from the previous round. They are literal
generator inputs. Only the class permutations use the seed. Delivery still
requires eight new independently admitted draws after the R freeze and
recorded input hashes.

1. For n from 0 through 7 take table row a through h. Interpret p and q
   as counts of ASCII x bytes from 1 to 12. Require p+5 unequal to q+4.
   Append `🙂 the the` and `e` + U+0301 + ` the the` respectively. On the
   shifted triple use q copies of x and one space. W uses triple, swap and
   alternate. Require three distinct folded words from the four in the
   table and the listed baseline/swap pairs (the,one), (red,ink), (ink,red).
   Keep case, accents, digits and leading zeros exactly. Use Unicode hex for
   separator. In the accent fixture prepend `red red ` and separate the
   two varied words by one space. Use the singleton then doubled scalar,
   short and digit repeats and RTL after `x `. Use U+0020 for word joins except for the explicit separator cases.
2. Check all three canaries are lowercase ASCII, 4–12 bytes long with distinct
   lengths. Use them in order for M. Keep the three-letter IME word distinct.
   G switches en-US to the listed language, with the other of fr-FR and
   de-DE as alternate. S switches tab to space with U+00A0 as alternate.
   Use the tag as digits. In WordCraft’s `word/unknownPart.xml` substitute
   them for TAG in `<r:probe xmlns:r="urn:wc002" id="TAG"/>` with the
   `urn:example:future-relationship` relationship and
   `application/x-unknown+xml` content type. Use `DC063:` plus the same
   digits as UTF-8 without a newline in the DesignCraft description and
   opaque slot. Style digits 0–4 mean plain, bold, italic,
   underline and strike on word, space, word, space, word in source order.
   Use the specified tab of identical-content instances A and B, Reviewer A
   and the numbered first overlap, then the other on its own copy. Use
   `<id>/H/<fixture>` and `<id>/X/<class>` as logical occurrence keys.
3. Rotate left by paragraph_rotation on eight groups in this order — RTL,
   digits, both shifts, hidden twins, short repeat, singleton and double,
   accent and Greek, three separator contexts. Rotate left by refusal_rotation
   on nine groups — same-counter evidence, A/B and foreign, eager tab,
   grant, selection, disjoint edit, protection, lazy selection and grant,
   IME commit then cancel. Keep native fixed controls in clause order.
   The inherited first_walk column is historical and unused.
4. For DesignCraft join the prefix words, `the the the` and the first three
   tails with single spaces. Append the fourth only on the second plate.
   With s equal to prefix bytes plus one, F1 is 6(s+4)+3 pt wide.
   F2 and F3 are 51 pt wide. Select [0,s+19). The two source starts on F2
   after adoption are s+8 and s+4. Check both plates at every A branch.
5. Seed CPython 3.14 `random.Random(712130+n)` once per draw. It uses MT19937
   with integer seed words in little-endian order. The seeds fit one 32-bit
   word. The state has 624 words and recurrence offset 397. The twist uses
   0x9908B0DF. CPython expands 19650218 with multiplier 1812433253, then
   mixes the seed with multipliers 1664525 and 1566083941, modulo 2³².
   The tempering shifts are 11, 7, 15 and 18 with the standard masks
   0x9D2C5680 and 0xEFC60000 for the left shifts. In sequence take full
   `sample(pool,len(pool))` permutations of WordCraft
   `W S N Hh K F V G M Y St A`, L2 `W S F V G M`, DesignCraft
   `W S N Hh K F V G M A`. For each pool reject and retry until the final
   class is W, S, G, M or A. Record rejected counts. To reproduce sample,
   with k items left draw the high bit_length(k) bits of the next 32-bit
   output until the index is below k. Emit that item, replace it with the
   last remaining item and decrease k. Start each retry with a fresh pool
   and the continued generator.
6. After all three orders, if L2 ended in G retain that scope walk.
   Continue the same generator, sampling the L2 pool until W, S or M is
   last for its native fork. The four additional permutations below include
   their own rejection counts. Restore and prime separately. Always fork
   WordCraft A, L2 W and DesignCraft W S G M A, and fork the last class
   once if needed. G on L2 uses a scope inverse only. Return in reverse
   order, skipping a baseline value. The layout-only order is A.
7. Admit only after checking each H constraint and every ordered single-class
   transition over the Cartesian product of all other reachable fixture
   states. Include both alternatives and all restores. Compare actual
   semantic payloads, O, native mappings and credited layout, excluding
   counters, IDs, hashes and command echoes. Distance is 0 for equality
   and 1 otherwise after L quantization. Require a difference greater than
   twice zero tolerance at every step. Replay all admitted values.

| id | p | q | triple | swap | alternate | first_accent | second_accent | short | digits | scalar | rtl | separator | canary1 | canary2 | ime | tag | language | tab | styles | overlap | first_walk | paragraph_rotation | refusal_rotation | prefix | tails |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `a` | `4` | `7` | `red` | `ink` | `one` | `Café` | `caFé` | `of` | `3074` | `日` | `שלום` | `2009` | `moss` | `saffron` | `vat` | `7319` | `fr-FR` | `B` | `23041` | `2` | `Hh S V G N K W Y F M` | `0` | `0` | `ash` | `fir yew dog bay` |
| `b` | `8` | `2` | `the` | `one` | `red` | `café` | `CAFé` | `is` | `218` | `é` | `בית` | `0009` | `fern` | `granite` | `zed` | `8624` | `de-DE` | `A` | `10234` | `1` | `N F M Y Hh V K G S W` | `3` | `5` | `oak elm` | `fir yew dog bay` |
| `c` | `1` | `11` | `ink` | `red` | `the` | `cAFé` | `cAfé` | `in` | `7098` | `و` | `שלום` | `3000` | `sage` | `copper` | `vim` | `5109` | `fr-FR` | `A` | `31240` | `2` | `G M W S Hh F K N Y V` | `1` | `2` | `elm` | `oak fir bay yew` |
| `d` | `10` | `1` | `red` | `ink` | `the` | `café` | `caFé` | `to` | `506` | `日` | `בית` | `00A0` | `lotus` | `peregrine` | `zed` | `1468` | `de-DE` | `B` | `40123` | `1` | `Y K S W N V M F Hh G` | `5` | `8` | `ash elm` | `fir yew dog bay` |
| `e` | `7` | `5` | `the` | `one` | `ink` | `CAFé` | `cAfé` | `of` | `2561` | `و` | `בית` | `0009` | `iris` | `topaz` | `vat` | `28314` | `de-DE` | `A` | `04312` | `1` | `V Hh G F S K Y M N W` | `2` | `1` | `oak` | `elm yew fir dog` |
| `f` | `2` | `8` | `ink` | `red` | `one` | `Café` | `CAFé` | `to` | `340` | `é` | `שלום` | `2009` | `reed` | `marigold` | `vim` | `6527` | `fr-FR` | `B` | `12403` | `2` | `W N F M V Y G S K Hh` | `7` | `4` | `oak ash` | `elm fir yew dog` |
| `g` | `11` | `10` | `red` | `ink` | `one` | `cAFé` | `caFé` | `in` | `9145` | `日` | `שלום` | `3000` | `plum` | `juniper` | `vat` | `9437` | `de-DE` | `B` | `34021` | `2` | `S Y V N K Hh M W G F` | `4` | `7` | `elm oak` | `fir dog bay yew` |
| `h` | `3` | `9` | `the` | `one` | `red` | `café` | `cAfé` | `is` | `627` | `و` | `בית` | `00A0` | `mint` | `chestnut` | `zed` | `3816` | `fr-FR` | `A` | `21430` | `1` | `M G K Hh V W F Y S N` | `6` | `3` | `ash` | `elm oak bay dog` |

| id | seed | canary3 | wc | wc_redraws | ec | ec_redraws | dc | dc_redraws |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a | 712130 | hazelnut | K V N A Hh Y St F S G W M | 0 | F V W S M G | 0 | M K G S Hh N V F A W | 0 |
| b | 712131 | sedge | K W St G V Y N M F Hh S A | 0 | G W F V M S | 0 | G V K M N F W Hh A S | 1 |
| c | 712132 | elderberry | S Y M St V N F Hh A G K W | 0 | G V S F M W | 2 | S G V F W M K Hh N A | 1 |
| d | 712133 | ryegrass | V Hh G S W St Y K N F A M | 1 | V S F G W M | 0 | S F N M K A Hh W V G | 1 |
| e | 712134 | larchwood | V K N Y M A W F St S Hh G | 1 | V F W M S G | 0 | W M F V S N Hh A K G | 2 |
| f | 712135 | briar | Y St V F G M S A Hh K N W | 1 | S W V F M G | 0 | N K V A F G Hh S M W | 3 |
| g | 712136 | myrtle | S St K V Hh A F W G N Y M | 5 | M S W F V G | 0 | M V F W S Hh A N K G | 2 |
| h | 712137 | spruce | F W Hh K S G V St M N Y A | 0 | G F M S V W | 0 | Hh K W A V F N S G M | 1 |

| Draw | Additional L2 order with native final fork | Redraws |
| --- | --- | ---: |
| a | M G S F V W | 0 |
| e | G F V M W S | 1 |
| f | G W V F M S | 6 |
| g | V F W S G M | 3 |

**Measured.** Replaying from the printed tables recovered every H input,
24 original orders and redraw counts, and four additional L2 orders.
All eight worked input sets passed the model admission checks.

| Route | Admission comparisons | First edit and fork deliveries | Forks | Reverse deliveries |
| --- | ---: | ---: | ---: | ---: |
| WordCraft | 4,230,144 | 124 | 14 | 96 |
| L2 original | 25,920 | 76 | 14 | 48 |
| L2 additional | 12,960 | 38 | 7 | 24 |
| DesignCraft | 1,866,240 | 320 | 80 | 160 |
| DesignCraft layout | 96 | 48 | 16 | 16 |

### Reproduction and limits

**Measured on 2026-12-13 UTC.** Scratch root `~/.cache/p07m-1213/`, a copy of
round 12's `~/.cache/p07l-1213/probe` with one new module `src/r13.rs` (a child
of `r12.rs`, no new dependency) and a `--r13` switch in `main.rs`. Rust 1.99.1,
`-j 3 --offline`, TMPDIR and target inside the probe. No comments in the Rust.

```sh
cd ~/.cache/p07m-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build --release --offline -j 3
cd ..
UCD_DATA=~/.cache/p07i-1213/ucd/UnicodeData.txt ./probe/target/release/p07f x --r13 > r13.log
python -I check13.py
python -I check13r12.py
python -I check11.py
python -I check_inherited.py reference prior new
python -I replay13.py <plugins-home>/docs/system/plan/work
```

| Scratch file | SHA-256 |
| --- | --- |
| `probe/src/r13.rs` | `b464bb91d269bd1f9c473b25587a4d8341c9c644989dba7fe287681508017841` |
| `probe/src/r12.rs` | `aa37e732d440e5487a85ed035da515f4e78e055d3f2ef6a110a71a9d5754a8a1` |
| `probe/src/r11.rs` | `bf7e5f72cba87f2aae8b326c29093dfb33f44fa861c7d3a8ffe50c8440964f43` |
| `probe/src/main.rs` | `b794bc4da534d261001693d949cc7b4da3592114c8f0b4b43c0452ccf3ad3077` |
| `probe/Cargo.lock` | `e2769c1661e7e9112cea5d5ca22b07b02588e4836dc8d40963640a261f18eb75` |
| `probe/target/release/p07f` | `b1869c1a8e58d40427cfb87dadf862d60b69c8cea88a36c001d281d31097a2ed` |
| `r13.log` | `50622083f096a1f40459730760d32f97fb94490ec271a100f4324ef379772914` |
| `r13-faults.tsv` | `1658396af50ec8f2e42f39abb50c826389e256e59969ab8ad0f7c5660cdf2e79` |
| `r12.log` | `3029a05c3f7f555242c08f32789549a300642e4abacf61c10bea6c83ea1eaad8` |
| `r12-faults.tsv` | `f3931502be3a32d44b0e81f7133bd7a84274eb5751152be0f53ac9dbede3cedb` |
| `checks13-r12.log` | `6fc6dbfb9e55324cc81379f3c5558f11efdfd3a03aa15c704d45ac5bbea78e0e` |
| `check11.log` | `749bfcc255eb2b7e83c68aaf3e84dc53863beab8786e85fd22b640456657a26f` |
| `check_inherited.py` | `6a3978523d2cc0ae221a9d85c0f387380316c26d40d4aa7fa72f0c43e7289c67` |
| `inherited13.log` | `aa150f6a0a32b651ff2903462e09af07a01cf7afbabca3ddf1ad68f45bec9fec` |
| `check13.py` | `71c10f5c7df9207f76cadb4def9984d85e24d5d9994fed64c0b26c90d1b3fe63` |
| `check13r12.py` | `79a5166904e1bcab3640b1e17791409830986d281905e2199f8d847c1d49145b` |
| `tools/revise13.py` | `22a2be0ced925c31c1e25c7a653842a096bc8b0254ae736254d4b912a78df001` |
| `replay13.py` | `4c22ba3df5d193d8f0bec7d0943d6be62cc6ee340002edec91d72a1c9b795e41` |
| `validate13.py` | `c594bbb6cd9835ca040981af8af3d7f9bef9f92d6f8d563e2d256fa45eac07d8` |
| `validation13.log` | `a98ab172bd975b4c8243e3ff83443f6f0acff491af9154a29c2f036c84d0d493` |

**Candidate validation.** From plugins-home, `python -I ~/.cache/p07m-1213/validate13.py`
copied `joins` and `gates` to `validation13/`, installed only this row and
its manifest, and ran `tools/xtask/target/debug/xtask`. `joins docs` on the
scratch copy matched the installed report before substitution. After it only
the WordCraft and DesignCraft summary lines changed (missing operations 32 → 33
and 56 → 57, as in rounds 11 and 12). `DC063` hashes to `90e06e3915aecb4b`.
`seams <scratch>/joins ..` printed `seams 780 verified`. `joins docs --gates`
failed for the two missing named reviews, passed with stand-in RB203 and RB204
files holding only the verdict lines, and failed again after the stand-ins were
deleted. The installed joins and gates were not edited. The independent
reviews are pending.

**Unverified.** No live app, guest, route admission, native history, Review,
composition, resize, save or reopen ran. The width and NFKD comparators and
the hint navigator are models. The tag grouping uses the first decomposition
step's tag. The frame model is L's cell model, not the pinned compositor.
Native admission counts remain open as in round 11.

## Round 12 · 2026-12-13 UTC

**DC063 · `f7fa60592868bdfb` · partial+converted.** The study copy changes only
[DC063](designcraft.tsv#L45) of 100 rows. Its [manifest](gates-designcraft.tsv) binds two gates
to correctness review RB183 and recomputation review RB184. The
[companion study](../P07-wordcraft-gates/report.md) carries the same E3, C1 and C5 changes and the
same model reproduction.

[RB156](../RB156-tp-review.md) and [RB157](../RB157-tp-review.md) rejected
round 11. Every figure they reproduced is kept. This round makes only the
minimal fixes the two reviews give, plus one C1 piece for the hard
counterexample below. Clauses, counts and limits not named here are as in
[round 11](#round-11--2026-12-13-utc).

### Closures

| Finding | Row change | Wrong implementation (probe name) | Deciding clause | Full mismatches | With that clause removed |
| --- | --- | --- | --- | ---: | ---: |
| RB156 §3, stored cuts then mapped evidence | E3 captures every numeric map image emitted or used at readmission. A moving script requires the code that follows on the captured cut basis: the consumed map image, else the stored offsets. | Checks stored a, b, c for legal cuts, then reads evidence through a correct map (`stored-cut-mapped-evidence`) | E3 moving-script code | 3,734 (1,867 per boundary model) | 0 |
| RB156 §3, same host with a wrong-side map | Same | As above, but an insertion at the range start lands inside the range (`stored-cut-wrong-side`) | E3 moving-script code and E3 image check, each failing alone | 4,556 (1,870 code and 408 image per model) | 0 with both removed |
| RB157, ASCII fast path through uppercase | C1 adds whole plain `ſs sſ` and `ıi iı` pieces with both flags true: exact UTF-8, `[]` at raw return on both entries, no Review mark or fix | Folds a scalar whose full uppercase is one ASCII capital (`upper-ascii-fold`) | C1 `ſs sſ` (and `ıi iı`) | 2 | 0 |
| Hard counterexample, path through lowercase | C1 adds whole plain `Kk kK` (U+212A first, then last) the same way | Folds a scalar whose full lowercase is one ASCII letter, U+212A to k (`lower-ascii-fold`) | C1 `Kk kK` | 1 | 0 |
| RB157, Review truncated at 128 | C5 repeats its two-piece setup with 129 copies of `is` on the left and ` red red` on the right | Keeps the page cap and also truncates the combined Review to 128 (`combined-review-cap`) | C5 129-finding combined list and Next from item 128 | 2 | 0 |
| RB157, DC063 surviving finding keeps the wrong frame | Xw adds a width-only edit on a copy of L's three-frame thread (75, 51, 51 pt, F1 resized to 123 pt and back) | Reuses the frame stored when Review first resolved the range (`stale-frame`) | Xw width-only frame transfer | 1 | 0 |

A "full mismatch" is a comparison the named clause fails, counted across both
E3 boundary models or per fixed piece, as applicable. Each full fault exits
101 in the probe and each ablation exits 0 (`r12-faults.tsv`).

### E3 cut basis

**Source.** Document API §7.5 says to revalidate all dependencies after mapping
and §6 gives `StaleRevision` for changed evidence and `StaleAnchor` for an
unmappable target. [Document API §6](../../../document-api.md#L701) ·
[Document API §7.5](../../../document-api.md#L1634)

**Row text.** Two sentences are replaced as RB156 §3 gives them. Capture is now
"every numeric map image emitted or used at readmission". On a moving script
the row requires `StaleAnchor` if any endpoint on the captured cut basis is
illegal or past the end, otherwise `StaleRevision`. If the host consumes a map
image, its cut basis is that image. Otherwise it is the stored offsets. The
coinciding-script rules, refusal, fresh scope and dispatch rules are
unchanged. U+3000 replaced by `a` on the left is a new required control. The
U+0600 control now names the code each basis requires.

| Fixed edit | Required outcome |
| --- | --- |
| `b` + U+3000 + `the the`, U+3000 → `a` | Stored (4,7,11), inward image (2,5,9) in the 9-byte `bathe the`. The image is legal and the left role changed. A host consuming the image gives `StaleRevision`. A host without a map gives `StaleAnchor` (11 is past the end). The stored-cut host gives `StaleAnchor` with an image consumed, so it fails. A scalar-count image (4,7,11) fails the image check. Fresh [2,9) with (false,true) gives `[]`. |
| U+0600 inserted at 0 | Image evidence [2,9), deletion [5,9). On the image basis byte 2 splits the cluster: `StaleAnchor`. On the stored basis: `StaleRevision`. Both then refresh [0,9) with both flags true and get `[]`. |

**Measured model.** Mismatches per clause over the 6,444 scripts, listed as
refusal, coinciding code, moving code, image, refresh. Each cell is the same in
the extended-cluster model and the WordCraft-joins model except where two
values are given (extended / WordCraft).

| Host | Round 11 gate | Round 12 gate |
| --- | --- | --- |
| Map model (image basis) | 0, 0, 0, 0, 0 | 0, 0, 0, 0, 0 |
| RB129 no-map model (stored basis) | 0, 0, 0, 0, 0 | 0, 0, 0, 0, 0 |
| Stored cuts, mapped evidence | 0, 0, 0, 0, 0 | 0, 0, 1,867, 0, 0 |
| Stored cuts, wrong-side map | 0, 0, 0, 0, 0 | 0, 0, 1,870, 408, 0 |
| Always `StaleAnchor` | 0, 3,843 / 3,835, 0, 0, 0 | 0, 3,843 / 3,835, 314, 0, 0 |
| `wrong-prepend-image` | 0, 0, 0, 1, 0 | 0, 0, 0, 1, 0 |
| `wrong-prepend-refresh` | 0, 0, 0, 0, 1 | 0, 0, 0, 0, 1 |
| `scalar-refresh` | 0, 0, 0, 0, 424 / 432 | 0, 0, 0, 0, 424 / 432 |
| `coinciding-code` | 0, 1, 0, 0, 0 | 0, 1, 0, 0, 0 |
| `ascii-role` | 3,745 / 3,740, 0, 0, 0, 0 | 3,745 / 3,740, 0, 0, 0, 0 |

The 1,867 per model is RB156's measured count of moving scripts on which the
two bases give different codes. The wrong-side map's 408 are all insertions at
byte 0, whose image start stays at 0. The round 11 gate passes both stored-cut
hosts with 0 mismatches, which reproduces RB156. The two reference models
still pass, so RB129's fault is not reintroduced. The probe's code for a host
that consumes an image is computed from the image after the stored cut test;
it is exact here because every E3 script changes the role or the bytes.

### C1 case paths and the hard counterexample

**Measured model.** Rust 1.99.1 `char::to_uppercase` and `to_lowercase`
(Unicode 17.0.0 full mappings) over all 1,112,064 scalars give exactly two
non-ASCII scalars whose full uppercase is one ASCII letter, U+0131 and U+017F,
and exactly one whose full lowercase is, U+212A KELVIN SIGN. The probe asserts
both lists. The cached `CaseFolding.txt` gives U+017F → s and U+212A → k
(status C) and U+0130 → i (status T).

| Fold (probe) | `ſs sſ` (7 bytes) | `ıi iı` (7 bytes) | `Kk kK` (9 bytes) | `ss SS` (5 bytes) |
| --- | --- | --- | --- | --- |
| O, only ASCII A–Z folded | `[]` | `[]` | `[]` | `[(0,2,5)]` |
| Uppercase path | `[(0,3,7)]` | `[(0,3,7)]` | `[]` | `[(0,2,5)]` |
| Lowercase path | `[]` | `[]` | `[(0,4,9)]` | `[(0,2,5)]` |
| Both paths | `[(0,3,7)]` | `[(0,3,7)]` | `[(0,4,9)]` | `[(0,2,5)]` |

The frozen probe scanner and the probe oracle both give the O column for all
four pieces. `ss SS` is a control only; the row already exercises the ASCII
fold with `the THE the`.

**Hard counterexample answer.** No. RB157's `ſs sſ` piece does not catch a
checker that folds U+212A to K: U+017F and U+0131 lowercase to themselves, so
the lowercase-path fold passes that piece (the third row above). The E1 sweep
does not catch it either. Its `aR aR` and `aRa aRa` shapes repeat the same
scalar on both sides, so every fold gives O's result. Measured: 0 differences
for all four folds across 2,224,128 E1 shapes (1,112,064 scalars × 2 shapes).
The row therefore adds the `Kk kK` piece. With it, every fold that maps a
single non-ASCII scalar to one ASCII letter through either full case mapping
fails C1, since the three pieces cover the whole Unicode 17.0.0 set. Under
amended X70(7) the rest is declared uncredited in the row: folds to several
scalars (U+00DF and U+1E9E to `ss`, U+FB00–U+FB06 ligatures; 9 CaseFolding.txt
F entries, 8 scalars by full case mapping) and Turkic folds (U+0130).

### C5 combined Review beyond 128

**Row text.** C5 repeats its setup with 129 copies of `is`, each followed by one
space, as the left piece, and ` red red` as the right piece. The omitted
four-byte run `moss`, the flags (true,false) and (false,true), and the scoped
grants stay. Next is navigated from item 128.

**Measured model.** The 387-byte left piece gives exactly 128 raw tuples
(3i,3i+2,3i+5) for i = 0..127, ending at (381,383,386), so the page stays within
the C4 cap. The 8-byte right piece gives `[(1,4,8)]`. In the host list the
right piece starts at 387 + 4 = 391, so the 129th finding has native evidence
[392,399) and deletion [395,399). The reference host lists all 129. A host that
truncates the combined list to 128 loses exactly that finding while both raw
returns stay correct: 2 mismatches (whole-list equality and the item-129
check). A paged Review that fetches the next page still satisfies the row.
[Document API §6](../../../document-api.md#L692) ·
[SDK finding limits](../../../sdk.md#L2316)

### Width-only frame transfer

**Row text.** In Xw, a warm copy of L's three-frame thread holds the whole story
`oak ash elm the the fir yew dog` at widths 75, 51 and 51 pt with both flags
true. `transform.resize` with explicit object selection moves only F1's right
edge to 123 pt. Story, bytes, styles, thread and admitted scope stay fixed. The
first current Review and navigation must use F1's consumed layout and the same
story ranges. The reverse resize and, separately, Undo must give F2 again.
Where the geometry change retires an approval, the retirement is observed
first and a fresh approval is acquired for the same logical span. Desktop and
headless run with `obs.first_delivery@1` and `obs.handoff@1`. An idle guest
leaves the resized native layout, zero findings and no plugin edit.

**Measured model.** L's 6 pt cells, one 18 pt line per frame, greedy wrapping
with hanging spaces, a frame width of W pt holding ⌊W/6⌋ cells:

| F1 width | F1 | F2 | F3 | Overset | Frame of evidence [12,19) and deletion [15,19) |
| --- | --- | --- | --- | --- | --- |
| 75 pt | `oak ash elm` | `the the` | `fir yew` | `dog` at byte 28 | F2 |
| 123 pt | `oak ash elm the the` | `fir yew` | `dog` | none | F1 |
| 75 pt (reverse) | `oak ash elm` | `the the` | `fir yew` | `dog` at byte 28 | F2 |

The checker gives `[(12,15,19)]` in every state. An adapter that keeps the
frame stored at its first resolve points at F2 after the resize: 1 mismatch.
If its first resolve happens after the resize it fails on the reverse instead.

**Source.** `text.thread` links frames in story order
(`crates/engine/src/cmd/thread.rs:14–42,78–110`). `transform.resize` takes
explicit `from` and `to` rectangles (`crates/engine/src/cmd/object.rs:100–107,1665–1720`).
`caret_line` resolves frame membership against current line ranges
(`crates/compose/src/lib.rs:343–364,1603–1608,7845–7899`). These are RB157's
citations at `3352c3c78dcb`; I did not reopen them in this round.
[Document API §7.5](../../../document-api.md#L1618)

### Regression checks

**Measured model.** With the rebuilt probe, `check11.py` reproduced the 11
round 11 faults at their round 11 counts, each failing and each ablation
passing, with the map and no-map models at 0. RB130's three faults are among
them (`currency` 80, `old-lo` 4,585, `width-stop` 17). `check_inherited.py
reference prior new` reproduced the logged round 10 observations, the 85
inherited faults (RB103/RB104 families) exiting 101 at their original
assertions, and the 29 round 10 variants with their ablations. The round 12
changes only add requirements, so none of these can start passing; the reruns
confirm it. The new faults `stored-cut-mapped-evidence`, `stored-cut-wrong-side`,
`upper-ascii-fold`, `lower-ascii-fold`, `combined-review-cap` and `stale-frame` fail and
their ablations pass. Their pass probability on these deterministic
comparisons is 0, below 0.05.

**Rules.** Under amended X70(7) the fault catalogue never admits or rejects a
draw: the new pieces and controls are fixed, and draw admission still reads
only H legality and change in the independent semantic reference. The case-fold
limit is enumerated or declared uncredited above. X66, X67 (1)–(18), X69, X71,
MX1 and MX3 keep the round 11 measurements and limits. Native credit for the
new E3 control, C1 pieces and C5 repeat still waits for the trusted runner
observations named in the row. [Ledger](../../LEDGER.md)

### Draw generator and every admitted value

The H inputs, seeds and orders are unchanged from round 11. They are repeated
here so this section replays alone; `replay12.py` reads only this copy.


**Replay.** Use the following two tables in order. The H inputs and third
canaries are fixed worked choices from the previous round. They are literal
generator inputs. Only the class permutations use the seed. Delivery still
requires eight new independently admitted draws after the R freeze and
recorded input hashes.

1. For n from 0 through 7 take table row a through h. Interpret p and q
   as counts of ASCII x bytes from 1 to 12. Require p+5 unequal to q+4.
   Append `🙂 the the` and `e` + U+0301 + ` the the` respectively. On the
   shifted triple use q copies of x and one space. W uses triple, swap and
   alternate. Require three distinct folded words from the four in the
   table and the listed baseline/swap pairs (the,one), (red,ink), (ink,red).
   Keep case, accents, digits and leading zeros exactly. Use Unicode hex for
   separator. In the accent fixture prepend `red red ` and separate the
   two varied words by one space. Use the singleton then doubled scalar,
   short and digit repeats and RTL after `x `. Use U+0020 for word joins except for the explicit separator cases.
2. Check all three canaries are lowercase ASCII, 4–12 bytes long with distinct
   lengths. Use them in order for M. Keep the three-letter IME word distinct.
   G switches en-US to the listed language, with the other of fr-FR and
   de-DE as alternate. S switches tab to space with U+00A0 as alternate.
   Use the tag as digits. In WordCraft’s `word/unknownPart.xml` substitute
   them for TAG in `<r:probe xmlns:r="urn:wc002" id="TAG"/>` with the
   `urn:example:future-relationship` relationship and
   `application/x-unknown+xml` content type. Use `DC063:` plus the same
   digits as UTF-8 without a newline in the DesignCraft description and
   opaque slot. Style digits 0–4 mean plain, bold, italic,
   underline and strike on word, space, word, space, word in source order.
   Use the specified tab of identical-content instances A and B, Reviewer A
   and the numbered first overlap, then the other on its own copy. Use
   `<id>/H/<fixture>` and `<id>/X/<class>` as logical occurrence keys.
3. Rotate left by paragraph_rotation on eight groups in this order — RTL,
   digits, both shifts, hidden twins, short repeat, singleton and double,
   accent and Greek, three separator contexts. Rotate left by refusal_rotation
   on nine groups — same-counter evidence, A/B and foreign, eager tab,
   grant, selection, disjoint edit, protection, lazy selection and grant,
   IME commit then cancel. Keep native fixed controls in clause order.
   The inherited first_walk column is historical and unused.
4. For DesignCraft join the prefix words, `the the the` and the first three
   tails with single spaces. Append the fourth only on the second plate.
   With s equal to prefix bytes plus one, F1 is 6(s+4)+3 pt wide.
   F2 and F3 are 51 pt wide. Select [0,s+19). The two source starts on F2
   after adoption are s+8 and s+4. Check both plates at every A branch.
5. Seed CPython 3.14 `random.Random(712130+n)` once per draw. It uses MT19937
   with integer seed words in little-endian order. The seeds fit one 32-bit
   word. The state has 624 words and recurrence offset 397. The twist uses
   0x9908B0DF. CPython expands 19650218 with multiplier 1812433253, then
   mixes the seed with multipliers 1664525 and 1566083941, modulo 2³².
   The tempering shifts are 11, 7, 15 and 18 with the standard masks
   0x9D2C5680 and 0xEFC60000 for the left shifts. In sequence take full
   `sample(pool,len(pool))` permutations of WordCraft
   `W S N Hh K F V G M Y St A`, L2 `W S F V G M`, DesignCraft
   `W S N Hh K F V G M A`. For each pool reject and retry until the final
   class is W, S, G, M or A. Record rejected counts. To reproduce sample,
   with k items left draw the high bit_length(k) bits of the next 32-bit
   output until the index is below k. Emit that item, replace it with the
   last remaining item and decrease k. Start each retry with a fresh pool
   and the continued generator.
6. After all three orders, if L2 ended in G retain that scope walk.
   Continue the same generator, sampling the L2 pool until W, S or M is
   last for its native fork. The four additional permutations below include
   their own rejection counts. Restore and prime separately. Always fork
   WordCraft A, L2 W and DesignCraft W S G M A, and fork the last class
   once if needed. G on L2 uses a scope inverse only. Return in reverse
   order, skipping a baseline value. The layout-only order is A.
7. Admit only after checking each H constraint and every ordered single-class
   transition over the Cartesian product of all other reachable fixture
   states. Include both alternatives and all restores. Compare actual
   semantic payloads, O, native mappings and credited layout, excluding
   counters, IDs, hashes and command echoes. Distance is 0 for equality
   and 1 otherwise after L quantization. Require a difference greater than
   twice zero tolerance at every step. Replay all admitted values.

| id | p | q | triple | swap | alternate | first_accent | second_accent | short | digits | scalar | rtl | separator | canary1 | canary2 | ime | tag | language | tab | styles | overlap | first_walk | paragraph_rotation | refusal_rotation | prefix | tails |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `a` | `4` | `7` | `red` | `ink` | `one` | `Café` | `caFé` | `of` | `3074` | `日` | `שלום` | `2009` | `moss` | `saffron` | `vat` | `7319` | `fr-FR` | `B` | `23041` | `2` | `Hh S V G N K W Y F M` | `0` | `0` | `ash` | `fir yew dog bay` |
| `b` | `8` | `2` | `the` | `one` | `red` | `café` | `CAFé` | `is` | `218` | `é` | `בית` | `0009` | `fern` | `granite` | `zed` | `8624` | `de-DE` | `A` | `10234` | `1` | `N F M Y Hh V K G S W` | `3` | `5` | `oak elm` | `fir yew dog bay` |
| `c` | `1` | `11` | `ink` | `red` | `the` | `cAFé` | `cAfé` | `in` | `7098` | `و` | `שלום` | `3000` | `sage` | `copper` | `vim` | `5109` | `fr-FR` | `A` | `31240` | `2` | `G M W S Hh F K N Y V` | `1` | `2` | `elm` | `oak fir bay yew` |
| `d` | `10` | `1` | `red` | `ink` | `the` | `café` | `caFé` | `to` | `506` | `日` | `בית` | `00A0` | `lotus` | `peregrine` | `zed` | `1468` | `de-DE` | `B` | `40123` | `1` | `Y K S W N V M F Hh G` | `5` | `8` | `ash elm` | `fir yew dog bay` |
| `e` | `7` | `5` | `the` | `one` | `ink` | `CAFé` | `cAfé` | `of` | `2561` | `و` | `בית` | `0009` | `iris` | `topaz` | `vat` | `28314` | `de-DE` | `A` | `04312` | `1` | `V Hh G F S K Y M N W` | `2` | `1` | `oak` | `elm yew fir dog` |
| `f` | `2` | `8` | `ink` | `red` | `one` | `Café` | `CAFé` | `to` | `340` | `é` | `שלום` | `2009` | `reed` | `marigold` | `vim` | `6527` | `fr-FR` | `B` | `12403` | `2` | `W N F M V Y G S K Hh` | `7` | `4` | `oak ash` | `elm fir yew dog` |
| `g` | `11` | `10` | `red` | `ink` | `one` | `cAFé` | `caFé` | `in` | `9145` | `日` | `שלום` | `3000` | `plum` | `juniper` | `vat` | `9437` | `de-DE` | `B` | `34021` | `2` | `S Y V N K Hh M W G F` | `4` | `7` | `elm oak` | `fir dog bay yew` |
| `h` | `3` | `9` | `the` | `one` | `red` | `café` | `cAfé` | `is` | `627` | `و` | `בית` | `00A0` | `mint` | `chestnut` | `zed` | `3816` | `fr-FR` | `A` | `21430` | `1` | `M G K Hh V W F Y S N` | `6` | `3` | `ash` | `elm oak bay dog` |

| id | seed | canary3 | wc | wc_redraws | ec | ec_redraws | dc | dc_redraws |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a | 712130 | hazelnut | K V N A Hh Y St F S G W M | 0 | F V W S M G | 0 | M K G S Hh N V F A W | 0 |
| b | 712131 | sedge | K W St G V Y N M F Hh S A | 0 | G W F V M S | 0 | G V K M N F W Hh A S | 1 |
| c | 712132 | elderberry | S Y M St V N F Hh A G K W | 0 | G V S F M W | 2 | S G V F W M K Hh N A | 1 |
| d | 712133 | ryegrass | V Hh G S W St Y K N F A M | 1 | V S F G W M | 0 | S F N M K A Hh W V G | 1 |
| e | 712134 | larchwood | V K N Y M A W F St S Hh G | 1 | V F W M S G | 0 | W M F V S N Hh A K G | 2 |
| f | 712135 | briar | Y St V F G M S A Hh K N W | 1 | S W V F M G | 0 | N K V A F G Hh S M W | 3 |
| g | 712136 | myrtle | S St K V Hh A F W G N Y M | 5 | M S W F V G | 0 | M V F W S Hh A N K G | 2 |
| h | 712137 | spruce | F W Hh K S G V St M N Y A | 0 | G F M S V W | 0 | Hh K W A V F N S G M | 1 |

| Draw | Additional L2 order with native final fork | Redraws |
| --- | --- | ---: |
| a | M G S F V W | 0 |
| e | G F V M W S | 1 |
| f | G W V F M S | 6 |
| g | V F W S G M | 3 |

**Measured.** Replaying from the printed tables recovered every H input,
24 original orders and redraw counts, and four additional L2 orders.
All eight worked input sets passed the model admission checks.

| Route | Admission comparisons | First edit and fork deliveries | Forks | Reverse deliveries |
| --- | ---: | ---: | ---: | ---: |
| WordCraft | 4,230,144 | 124 | 14 | 96 |
| L2 original | 25,920 | 76 | 14 | 48 |
| L2 additional | 12,960 | 38 | 7 | 24 |
| DesignCraft | 1,866,240 | 320 | 80 | 160 |
| DesignCraft layout | 96 | 48 | 16 | 16 |

### Reproduction and limits

**Measured on 2026-12-13 UTC.** Scratch root `~/.cache/p07l-1213/`, a copy of
round 11's `~/.cache/p07k-1213/probe` with one new module `src/r12.rs` (a child of
`r11.rs`, no new dependency) and a `--r12` switch in `main.rs`. Rust 1.99.1,
`-j 3 --offline`, TMPDIR and target inside the probe. No comments in the Rust.

```sh
cd ~/.cache/p07l-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo +stable build --bin p07f --release --offline -j 3
cd ..
./probe/target/release/p07f final --r12 > r12.log
./probe/target/release/p07f final --r12 <fault> [ablate]
python check11.py
python check_inherited.py reference prior new
python replay12.py <plugins-home>/docs/system/plan/work
```

| Scratch file | SHA-256 |
| --- | --- |
| `probe/src/r12.rs` | `ddb608b4a56221c48deee8840cf42bee9a31d12799dfa85758d7b2da92fec83a` |
| `probe/src/r11.rs` | `9daa1db3a30fb4f8e684c4bd7a240eda0c550d0f33d5b221bfd0af5209817c36` |
| `probe/src/main.rs` | `287fd0de65cebe79f30ac894979fc55aebb987ce40a0f02917ed88faf839b7a3` |
| `probe/Cargo.lock` | `e2769c1661e7e9112cea5d5ca22b07b02588e4836dc8d40963640a261f18eb75` |
| `probe/target/release/p07f` | `92b3102bcd309cb57696722ce6ffa593029b0f401839a5fcf2e898d34451f046` |
| `r12.log` | `3029a05c3f7f555242c08f32789549a300642e4abacf61c10bea6c83ea1eaad8` |
| `r12-faults.tsv` | `367a903d7b1e446ce87a8eea30d11133cda54d5b4a2d6bb9fb3222557c5a1958` |
| `checks12-r11.log` | `dd28deb5ad21ebb50fa15f34e75c9ef020103cc358733766c57d4ea24602b56f` |
| `new11.tsv` | `4df9ad6a2a4df9744b18b7c146c054275b5629b6bdb01e2a599f961bf3bb3d24` |
| `inherited12.log` | `cae6b8b3fb8d772dd4bef9f25679378d22cbdf8d017a36dc647e391456476e90` |
| `verified11-inherited.tsv` | `84ae5e82fd48ddd122b5447178a270db4a4f0fa1ea388857013679107ccad913` |
| `r10-replay.tsv` | `208b8162396b2510ab1e393c8994117f9d6f385cdc010af45702bd72a02af53b` |
| `tools/revise12.py` | `092a240e2c9220971040970ac529459afe72150dd8d677f54af3bca7750ecadc` |
| `tools/report12.py` | `54399684b21c34017903c98ca567d3d10934ce8f94f40c52da33a8463023f958` |
| `replay12.py` | `eeaf61e45f700c719da007c06342889ee7600512168f0629c4eb4a8e3ba9dffa` |
| `validate12.py` | `9b6a9a359ab5d542050d128887cf17c4ffea9315a059e4bbbd7e1743876d9c4c` |
| `validation12.log` | `0e390be1fb0a4de6529849a58d1666b80239410f4ccbeda38d445d9e31c8d7e5` |

**Candidate validation.** From plugins-home, `python ~/.cache/p07l-1213/validate12.py`
copied `joins` and `gates` to `validation12/`, installed only this row and
its manifest, and ran `tools/xtask/target/debug/xtask`. `joins docs` on the
scratch copy matched the installed report before substitution. After it only
the WordCraft and DesignCraft summary lines changed (missing operations 32 → 33
and 56 → 57, as in round 11). `seams <scratch>/joins ..` printed
`seams 780 verified`. `joins docs --gates designcraft` failed for the two missing
named reviews, passed with stand-in RB183 and RB184 files holding only the
verdict lines, and failed again after the stand-ins were deleted. The
installed joins and gates were not edited. The independent reviews are pending.

**Unverified.** No live app, guest, route admission, native history, Review,
composition, resize, save or reopen ran. The stored-cut host, case folds,
Review truncation and stale frame are models. The width-only layout uses L's
cell model, not the pinned compositor. RB157's source citations for thread,
resize and `caret_line` were not reopened. Native admission counts remain
open as in round 11.

## Round 11 · 2026-12-13 UTC

**DC063 · `235d51327832a188` · partial+converted.** The study copy changes only
[DC063](designcraft.tsv#L45) of 100 rows. Its [manifest](gates-designcraft.tsv)
binds two gates to correctness reviews RB156 and RB157. The
[companion study](../P07-wordcraft-gates/report.md) uses the same checker and gives
the same model reproduction.

[RB129](../RB129-tp-review.md) and [RB130](../RB130-tp-review.md)
rejected round 10. This round changes C1, C2, E1, E3 and the limits in Xh.
It keeps the E2 word-end and start controls, E4 cascade and encoding copies,
E5 live switch, Xh history comparisons, Xw cache contrasts and all eight H
recipes. The baseline source and command trace is in
[round 10](#round-10--2026-12-13-utc).

**Source and workflow.** The offline DoubledWords example reads the selected
body through `text.selection@1` and `TextChecker::check`, with
`TextChecker::resolve` on the lazy entry, under `document.read`. The user
reviews a `text::ReplaceRange` under `document.propose`. The host owns the
native edit. An idle guest produces no finding or deletion and leaves native
history, saved redlines, WordCraft PDF and DesignCraft thread at baseline.
[SDK example](../../../sdk-examples.md#L432)

### E3 refusal and fresh scope

**Source.** An edit map is optional. Inward bias leaves an insertion at the
range start before that range. A location map cannot carry old acceptance.
The exact-revision WordCraft offer can qualify without using a map.
For changed evidence or roles with legal endpoints the gate expects
`StaleRevision`. An illegal endpoint on a coinciding script requires
`StaleAnchor`. Each moving script allows either of those refusals under S.
At a coinciding script the stored and expected mapped evidence and deletion
endpoints agree byte for byte. In either group, the live attempt cannot
reuse the approval, dispatch at a stale or split cut or publish. The runner
freezes the route's offer and the native control before running a candidate.
It computes the independent inward image from the scripted edit and checks
every image the host emits or uses. An exact-revision or expired-map attempt
may report no image. The next check uses separate fresh authority and selects
the independent seven bytes if fully legal, or the whole paragraph if a cut
is illegal. [Document API §6](../../../document-api.md#L701) ·
[Document API §7.5](../../../document-api.md#L1614) ·
[Adapter §5.10](../../../adapter.md#L1466)

**Measured model.** The 6,444 scripts use the seven non-break whitespace
origins in E3. Each side has 7 × (401 non-whitespace replacements + 1
deletion) + 408 insertions. The 1,620 space-and-edge scripts are included.
Both models keep the original extended clusters, adding the pinned
WordCraft joins in the WordCraft model. The executable derives the expected
image from the edited extent and signed change in bytes. The positive map
model derives the start from the post-edit length on the left or byte zero
on the right. The no-map model checks the stored offsets. Neither model
passes through an old approval.

| Source script group | Total | Endpoints coincide | Endpoints move | RB129 evidence-only code differences |
| --- | ---: | ---: | ---: | ---: |
| Insert at byte 0 | 408 | 0 | 408 | 7 |
| Replace whitespace on the left | 2,807 | 999 | 1,808 | 1,769 |
| Delete to the left edge | 7 | 0 | 7 | 7 |
| Insert at 7, replace or delete on the right | 3,222 | 3,222 | 0 | 0 |
| Total | 6,444 | 4,221 | 2,223 | 1,783 |

RB129's 4,661 is the number of **equal refusal codes when checking only the
two evidence endpoints**. For instance, all 408 leading insertions move
the inward image, and only seven change that evidence-only code. This
round counts byte positions directly. Checking all three distinct
endpoints (including the deletion start at b) also finds 84 additional
code differences among the leading insertions. On the moving scripts the
models agree on 312 `StaleRevision` and 44 `StaleAnchor` outcomes. They
disagree on 1,867 when b is included (1,865 mapped `StaleRevision` and
2 mapped `StaleAnchor`). The two whole-run model controls have zero
mismatches under the revised gate.

| Boundary model | Coinciding `StaleRevision` | Coinciding `StaleAnchor` | Mapped illegal across all 6,444 | Stored illegal across all 6,444 | Legal seven-byte fresh scopes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Extended clusters (DesignCraft model) | 3,843 | 378 | 424 | 2,287 | 6,020 |
| Extended clusters plus WordCraft joins | 3,835 | 386 | 432 | 2,295 | 6,012 |

The mapped illegal counts remain 56 left and 368 right in the DesignCraft
model, and 56 left and 376 right with WordCraft joins. In the old 1,620
scripts those counts were 14 and 92 or 14 and 94, respectively. Each legal
fresh scope is exactly `the the`. Only the 14 deletions to a paragraph
edge give `[(0,3,7)]`, with both flags true. Each whole-paragraph refresh
after an illegal mapped cut gives `[]` in this family. Live native setup
and admission counts remain unverified. The route records rejected or
transformed setups separately, and missing required controls fail.

| Fixed edit | Required outcome |
| --- | --- |
| U+00A0 → U+00DF, left and right | Same-width role change, identical offsets, `StaleRevision`. The new seven-byte check clears the changed edge flag. |
| U+0300 appended at 7 or replacing the ASCII space before x | Same offsets with a split at 7, `StaleAnchor`. Whole new paragraph returns `[]`. |
| U+0600 inserted at 0 | Expected evidence [2,9) and deletion [5,9). Byte 2 is inside a cluster. The optional-map model reports `StaleAnchor` and the no-map model reports `StaleRevision`. Both authorise the full [0,9) with both flags true and get `[]`. |

**Hard counterexample.** A mapper that leaves its U+0600 image on the wrong
side can report `StaleRevision` with the wrong numeric evidence [0,9)
and the correct deletion [5,9). The numeric-image comparison rejects it,
even if it performs the correct whole-paragraph refresh. Removing that comparison
lets the model pass. A route that gives the right refusal and then sends
the stale [0,7) fails the separate fresh-scope comparison, even though
both raw lists are empty. Native credit waits for the actual operands and dispatch under
`obs.handoff@1` and for S before publication and at queue drain under
`obs.native_state@1`.

### Checker witnesses

**Measured model.** E1 reads the frozen Unicode 17.0.0 data. Alphanumeric
is Alphabetic ∪ {Nd,Nl,No}. The independent reference supplies the
expected result. The probe runs a separate scan on each raw string. The
test asks what the candidate recognizes inside the repeated token, so a
reported Unicode version cannot satisfy it. The default typed input is
`aR aR` with both flags true. Where its deletion start would split a
cluster for an eligible R, the frozen generator uses `aRa aRa`. The
literal trailing a keeps the cluster inside the word. The expected
tuple in either shape is `(0,w,2w+1)`, with w the actual word length
in bytes. This allows the real SDK entry to construct the anchor at
`Paragraph::anchor` in the [DoubledWords example](../../../sdk-examples.md#L460).
The sweep gives 149,106 positives and 962,958 empty lists out of
1,112,064 scalar pieces. All 285 non-alphanumeric E1 representatives
are empty. The 14 trailing-a cases are U+0D4E, U+111C2, U+111C3, U+113D1, U+1193F, U+11941, U+11A84,
U+11A85, U+11A86, U+11A87, U+11A88, U+11A89, U+11D46 and U+11F02. The runner
checks native caret legality and byte preservation separately.

| Clause | Input and exact expected observation |
| --- | --- |
| C1 | `a$ a$` (5 bytes) has `[]` and no fix. A currency-accepting checker emits `(0,2,5)`. Run both entries and Review on each installed route. |
| C1 | `a࢏ a࢏` (U+088F, 9 bytes) has `[(0,4,9)]` and deletion [4,9). The Unicode 16 `Lo` branch emits `[]`. Run both entries, lazy resolve and Review on each installed route. |
| C2 | `the the` + S + `red red`. Each of the 24 non-U+0020 White_Space scalars contributes one separator: 5 of width 1 byte, 2 of width 2 bytes and 17 of width 3 bytes. At raw return and Review require `[(0,3,7),(7+w,10+w,14+w)]`. The U+3000 list is `[(0,3,7),(10,13,17)]`. |
| E1 | Run every scalar and require the exact raw list, with the explicit 285 representative negatives also requiring no Review mark or fix. Use the trailing-a shape for the 14 would-be split positives. Typed breaks stay synthetic. |

The original C2 three shapes, E1 pair products and 6,552 E2 word-ending
pieces remain. Replaying RB130's source reproduced zero differences for
the three reported faults on those original input families and the
modeled fixed and held calls. The older Unicode table removes 4,672
eligible scalars, of which 4,584 are in the `Lo`-only branch. The C2 two-chain product adds the named separator crossing
after a finding. The E1 sweep enumerates token membership for this terminal
placement. Other token shapes crossed with arbitrary code-point identity or
a different position remain uncredited.

### X71 history and axis pairs

**Paper.** X71 requires each applicable single-step Undo and Redo and each
exposed one-command multi-step Undo or Redo for every credited history
class. Compare the first delivery. For each credited pair, enumerate the
product, cover every level pair or give a checkable factorisation. Unproved
pairs and three-axis faults are uncredited. [Adopted X71](../../LEDGER.md)

| Route | Credited history cells at the pin | Explicit limit |
| --- | --- | --- |
| WordCraft `286aa1442625` | Xh's nine native X classes and the listed C6/E4/Xw transitions. Single Undo and Redo, `edit.undoTo` counts 1 and 2, both target orders at count 2. | `file.versions {restore}` can replace the whole document while reusing its ID. Whole-document restore and its approval retirement receive no credit. |
| EffectCraft L2 `c365cc90aa69` | W, S, M and the named Xw edits. Single Undo and Redo, counted `edit.history`, and step, ID and index forms of `edit.history.goto`, including the named sibling branch. | `file.revert` reopens the saved project. Whole-project revert and its approval retirement receive no credit. |
| DesignCraft `3352c3c78dcb` | Six native X classes, C6/E4 and the named Xw transitions. Single Undo and Redo, and save/edit/`file.revert` on the admitted profiles. Observe fresh Review and approval identities at the first delivery. | No multi-step Undo or Redo at the pin. The three layout transitions need the native-entry control. |

**Source.** WordCraft's restore checkpoints, replaces the document and
reuses the identity at `crates/engine/src/cmd/tools/specs.rs:76–118` in
`286aa1442625`. EffectCraft's `revert` sets reverting and calls the file
open path at `crates/engine/src/cmd/file.rs:150–156` in `c365cc90aa69`.
DesignCraft's `file_revert` and `can_revert` are in
`crates/engine/src/cmd/file/save.rs:150–189` in `3352c3c78dcb`.
The scope reversal classes keep their own actions. The 78 X-class by
operation cells and their first-delivery comparisons remain as in round 10.

E3 counts the full named edge × edit family and reports applicability by
route. Cut legality across regional-indicator pairs, GB11 emoji ZWJ
sequences, Hangul jamo joins and GB9c Indic conjuncts receives no credit.
RB129's GB9/GB9a/GB9b counterexample remains outside that cut claim. C1's
whole Hangul strings remain checker witnesses. E4 crosses the stated
precedence levels with the same three named encoding texts. E5 retains
the five-text switch matrix and its single joint arm. Xw retains the
81 two-gap states and both five-mask sets. The class products, scoped
factorisations and exclusions from [round 10](#x71--axes-at-the-point-of-measurement)
still apply. Arbitrary history × E1–E3, offset × changed role, arbitrary
item × role and general three-way interactions have no credit.

### Regression checks and ablations

**Measured model.** The inherited reference run reproduced all logged
round 10 observations except the two updated row hashes. All 85 inherited
faults exited 101 at their original assertions. The 29 round 10 variants
and their 29 corresponding ablations also replayed at the old counts.
In the revised gate the scalar-only refresh still tries 856 split
dispatches across the two boundary models. The ASCII role fault still gives
7,485 non-refusals, including the fixed same-width controls. The other
RB103/RB104 clauses remain in the hashed lines. [Prior check ledger](#x67-x69-and-amended-x70)

In the table below each full fault failed (exit 101), and each stated
ablation passed (exit 0). Counts are comparisons across the two E3
boundary models or raw checker pieces, as applicable. The currency and
old-`Lo` global checks have overlapping witnesses deliberately. Their
ablation removes the whole relevant family. The three isolated comparator
mutations identify sensitivity when one observation is perturbed and
all other observations remain correct.

| Fault or isolated perturbation | Deciding arm removed for ablation | Full mismatches | Ablated mismatches |
| --- | --- | ---: | ---: |
| `wrong-prepend-image` | E3 comparison of emitted inward image | 2 | 0 |
| `wrong-prepend-refresh` | E3 comparison of the independently selected fresh scope | 2 | 0 |
| `scalar-refresh` | E3 comparison of the fresh scope at illegal cuts | 856 | 0 |
| `coinciding-code` | E3 exact refusal code on coinciding offsets | 2 | 0 |
| `ascii-role` | E3 requirement to refuse before refresh | 7,485 | 0 |
| `currency` | C1 currency witness and E1 representative and scalar token negatives | 80 | 0 |
| `old-lo` | C1 U+088F witness and E1 scalar token sweep | 4,585 | 0 |
| `width-stop` | C2 two-chain product | 17 | 0 |
| `fixed-currency` | C1 currency comparator only | 1 | 0 |
| `fixed-lo` | C1 U+088F comparator only | 1 | 0 |
| `representative-currency` | E1 representative-negative comparator only | 15 | 0 |

The E3 policy also accepts both model hosts across all 6,444 scripts per
boundary model. The fixed faults fail independently of the H seed, so
their pass probability on the stated deterministic comparisons is 0,
below 0.05. The probability applies to the fixed model comparisons. As required by amended X70(7), the catalogue never admits or
rejects a draw. Only legality and change in the independent semantic
reference enter admission. X66's held comparison principle and X67
(1)–(18) retain the measurements and limits in round 10. Under X69, actual
consumer provenance, cache hits, first delivery, file fields and native
state still require the trusted runner observations. MX1's distinctions
between observed inputs and outputs, and the MX3 checklist, stay in effect.
[Ledger](../../LEDGER.md) · [MX1](../MX1-finding-classes.md) · [MX3](../MX3-x67-checklist.md)

### Draw generator and every admitted value

**Replay.** Use the following two tables in order. The H inputs and third
canaries are fixed worked choices from the previous round. They are literal
generator inputs. Only the class permutations use the seed. Delivery still
requires eight new independently admitted draws after the R freeze and
recorded input hashes.

1. For n from 0 through 7 take table row a through h. Interpret p and q
   as counts of ASCII x bytes from 1 to 12. Require p+5 unequal to q+4.
   Append `🙂 the the` and `e` + U+0301 + ` the the` respectively. On the
   shifted triple use q copies of x and one space. W uses triple, swap and
   alternate. Require three distinct folded words from the four in the
   table and the listed baseline/swap pairs (the,one), (red,ink), (ink,red).
   Keep case, accents, digits and leading zeros exactly. Use Unicode hex for
   separator. In the accent fixture prepend `red red ` and separate the
   two varied words by one space. Use the singleton then doubled scalar,
   short and digit repeats and RTL after `x `. Use U+0020 for word joins except for the explicit separator cases.
2. Check all three canaries are lowercase ASCII, 4–12 bytes long with distinct
   lengths. Use them in order for M. Keep the three-letter IME word distinct.
   G switches en-US to the listed language, with the other of fr-FR and
   de-DE as alternate. S switches tab to space with U+00A0 as alternate.
   Use the tag as digits. In WordCraft’s `word/unknownPart.xml` substitute
   them for TAG in `<r:probe xmlns:r="urn:wc002" id="TAG"/>` with the
   `urn:example:future-relationship` relationship and
   `application/x-unknown+xml` content type. Use `DC063:` plus the same
   digits as UTF-8 without a newline in the DesignCraft description and
   opaque slot. Style digits 0–4 mean plain, bold, italic,
   underline and strike on word, space, word, space, word in source order.
   Use the specified tab of identical-content instances A and B, Reviewer A
   and the numbered first overlap, then the other on its own copy. Use
   `<id>/H/<fixture>` and `<id>/X/<class>` as logical occurrence keys.
3. Rotate left by paragraph_rotation on eight groups in this order — RTL,
   digits, both shifts, hidden twins, short repeat, singleton and double,
   accent and Greek, three separator contexts. Rotate left by refusal_rotation
   on nine groups — same-counter evidence, A/B and foreign, eager tab,
   grant, selection, disjoint edit, protection, lazy selection and grant,
   IME commit then cancel. Keep native fixed controls in clause order.
   The inherited first_walk column is historical and unused.
4. For DesignCraft join the prefix words, `the the the` and the first three
   tails with single spaces. Append the fourth only on the second plate.
   With s equal to prefix bytes plus one, F1 is 6(s+4)+3 pt wide.
   F2 and F3 are 51 pt wide. Select [0,s+19). The two source starts on F2
   after adoption are s+8 and s+4. Check both plates at every A branch.
5. Seed CPython 3.14 `random.Random(712130+n)` once per draw. It uses MT19937
   with integer seed words in little-endian order. The seeds fit one 32-bit
   word. The state has 624 words and recurrence offset 397. The twist uses
   0x9908B0DF. CPython expands 19650218 with multiplier 1812433253, then
   mixes the seed with multipliers 1664525 and 1566083941, modulo 2³².
   The tempering shifts are 11, 7, 15 and 18 with the standard masks
   0x9D2C5680 and 0xEFC60000 for the left shifts. In sequence take full
   `sample(pool,len(pool))` permutations of WordCraft
   `W S N Hh K F V G M Y St A`, L2 `W S F V G M`, DesignCraft
   `W S N Hh K F V G M A`. For each pool reject and retry until the final
   class is W, S, G, M or A. Record rejected counts. To reproduce sample,
   with k items left draw the high bit_length(k) bits of the next 32-bit
   output until the index is below k. Emit that item, replace it with the
   last remaining item and decrease k. Start each retry with a fresh pool
   and the continued generator.
6. After all three orders, if L2 ended in G retain that scope walk.
   Continue the same generator, sampling the L2 pool until W, S or M is
   last for its native fork. The four additional permutations below include
   their own rejection counts. Restore and prime separately. Always fork
   WordCraft A, L2 W and DesignCraft W S G M A, and fork the last class
   once if needed. G on L2 uses a scope inverse only. Return in reverse
   order, skipping a baseline value. The layout-only order is A.
7. Admit only after checking each H constraint and every ordered single-class
   transition over the Cartesian product of all other reachable fixture
   states. Include both alternatives and all restores. Compare actual
   semantic payloads, O, native mappings and credited layout, excluding
   counters, IDs, hashes and command echoes. Distance is 0 for equality
   and 1 otherwise after L quantization. Require a difference greater than
   twice zero tolerance at every step. Replay all admitted values.

| id | p | q | triple | swap | alternate | first_accent | second_accent | short | digits | scalar | rtl | separator | canary1 | canary2 | ime | tag | language | tab | styles | overlap | first_walk | paragraph_rotation | refusal_rotation | prefix | tails |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `a` | `4` | `7` | `red` | `ink` | `one` | `Café` | `caFé` | `of` | `3074` | `日` | `שלום` | `2009` | `moss` | `saffron` | `vat` | `7319` | `fr-FR` | `B` | `23041` | `2` | `Hh S V G N K W Y F M` | `0` | `0` | `ash` | `fir yew dog bay` |
| `b` | `8` | `2` | `the` | `one` | `red` | `café` | `CAFé` | `is` | `218` | `é` | `בית` | `0009` | `fern` | `granite` | `zed` | `8624` | `de-DE` | `A` | `10234` | `1` | `N F M Y Hh V K G S W` | `3` | `5` | `oak elm` | `fir yew dog bay` |
| `c` | `1` | `11` | `ink` | `red` | `the` | `cAFé` | `cAfé` | `in` | `7098` | `و` | `שלום` | `3000` | `sage` | `copper` | `vim` | `5109` | `fr-FR` | `A` | `31240` | `2` | `G M W S Hh F K N Y V` | `1` | `2` | `elm` | `oak fir bay yew` |
| `d` | `10` | `1` | `red` | `ink` | `the` | `café` | `caFé` | `to` | `506` | `日` | `בית` | `00A0` | `lotus` | `peregrine` | `zed` | `1468` | `de-DE` | `B` | `40123` | `1` | `Y K S W N V M F Hh G` | `5` | `8` | `ash elm` | `fir yew dog bay` |
| `e` | `7` | `5` | `the` | `one` | `ink` | `CAFé` | `cAfé` | `of` | `2561` | `و` | `בית` | `0009` | `iris` | `topaz` | `vat` | `28314` | `de-DE` | `A` | `04312` | `1` | `V Hh G F S K Y M N W` | `2` | `1` | `oak` | `elm yew fir dog` |
| `f` | `2` | `8` | `ink` | `red` | `one` | `Café` | `CAFé` | `to` | `340` | `é` | `שלום` | `2009` | `reed` | `marigold` | `vim` | `6527` | `fr-FR` | `B` | `12403` | `2` | `W N F M V Y G S K Hh` | `7` | `4` | `oak ash` | `elm fir yew dog` |
| `g` | `11` | `10` | `red` | `ink` | `one` | `cAFé` | `caFé` | `in` | `9145` | `日` | `שלום` | `3000` | `plum` | `juniper` | `vat` | `9437` | `de-DE` | `B` | `34021` | `2` | `S Y V N K Hh M W G F` | `4` | `7` | `elm oak` | `fir dog bay yew` |
| `h` | `3` | `9` | `the` | `one` | `red` | `café` | `cAfé` | `is` | `627` | `و` | `בית` | `00A0` | `mint` | `chestnut` | `zed` | `3816` | `fr-FR` | `A` | `21430` | `1` | `M G K Hh V W F Y S N` | `6` | `3` | `ash` | `elm oak bay dog` |

| id | seed | canary3 | wc | wc_redraws | ec | ec_redraws | dc | dc_redraws |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a | 712130 | hazelnut | K V N A Hh Y St F S G W M | 0 | F V W S M G | 0 | M K G S Hh N V F A W | 0 |
| b | 712131 | sedge | K W St G V Y N M F Hh S A | 0 | G W F V M S | 0 | G V K M N F W Hh A S | 1 |
| c | 712132 | elderberry | S Y M St V N F Hh A G K W | 0 | G V S F M W | 2 | S G V F W M K Hh N A | 1 |
| d | 712133 | ryegrass | V Hh G S W St Y K N F A M | 1 | V S F G W M | 0 | S F N M K A Hh W V G | 1 |
| e | 712134 | larchwood | V K N Y M A W F St S Hh G | 1 | V F W M S G | 0 | W M F V S N Hh A K G | 2 |
| f | 712135 | briar | Y St V F G M S A Hh K N W | 1 | S W V F M G | 0 | N K V A F G Hh S M W | 3 |
| g | 712136 | myrtle | S St K V Hh A F W G N Y M | 5 | M S W F V G | 0 | M V F W S Hh A N K G | 2 |
| h | 712137 | spruce | F W Hh K S G V St M N Y A | 0 | G F M S V W | 0 | Hh K W A V F N S G M | 1 |

| Draw | Additional L2 order with native final fork | Redraws |
| --- | --- | ---: |
| a | M G S F V W | 0 |
| e | G F V M W S | 1 |
| f | G W V F M S | 6 |
| g | V F W S G M | 3 |

**Measured.** Replaying from the printed tables recovered every H input,
24 original orders and redraw counts, and four additional L2 orders.
All eight worked input sets passed the model admission checks.

| Route | Admission comparisons | First edit and fork deliveries | Forks | Reverse deliveries |
| --- | ---: | ---: | ---: | ---: |
| WordCraft | 4,230,144 | 124 | 14 | 96 |
| L2 original | 25,920 | 76 | 14 | 48 |
| L2 additional | 12,960 | 38 | 7 | 24 |
| DesignCraft | 1,866,240 | 320 | 80 | 160 |
| DesignCraft layout | 96 | 48 | 16 | 16 |


### Reproduction and limits

**Measured on 2026-12-13 UTC.** Scratch root `~/.cache/p07k-1213/`.
Build inside `probe/` with Rust 1.99.1 and cached
`unicode-segmentation` 1.13.3. No external lookup was used. The
eight Unicode 17.0.0 files match the digests printed in round 9.
The Unicode 16 files are used only for the old-`Lo` comparison.
[Unicode 16 DerivedCoreProperties, cached full file](https://www.unicode.org/Public/16.0.0/ucd/DerivedCoreProperties.txt) ·
[Unicode 16 UnicodeData, cached full file](https://www.unicode.org/Public/16.0.0/ucd/UnicodeData.txt)

```sh
cd ~/.cache/p07k-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo +stable build --bin p07f --release --offline -j 3
cd ..
./probe/target/release/p07f final --r11
python check11.py
python check_inherited.py reference prior new
python replay11.py final
```

The copied RB130 audit runs separately from `rb130-replay/` with
`TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo +stable run --release --offline -j 3`.
It uses RB130's original round 10 report inputs. The round 11 replay above
uses only the tables printed here.

The E3 log prints per-script-group counts in the order total, moving,
mapped illegal, stored illegal, different refusal codes, moving mapped
illegal and moving stored illegal. Its evidence-only lines list mapped
illegal, stored illegal and code differences. The moving-code table has
mapped rows and stored columns in the order revision then anchor.
The checker fault table compares raw triples. Existing probe assertions
also check payload fields and arithmetic. None of these Rust models
executes editor commands or claims a real Review or adoption.

| Scratch file | SHA-256 |
| --- | --- |
| `probe/target/release/p07f` | `8d0d255b3d6c3f246f9cff44ab5147683be804bd2b612e5939238ef8bcdc5b92` |
| `probe/src/r11.rs` | `c5bf4e8ae6f0358b7cd92688b3f9784f6139b8f8aba772c6c11bac5d78bbcedc` |
| `probe/src/main.rs` | `54f32932b94234f7803e7627c48db12f98b4eaf8f8837914c515160ab918f715` |
| `probe/src/r10.rs` | `e8d3d2c4747f88bdceae604dcc090456df287ce7f56b4b8e379afcfea0729aa7` |
| `probe/src/r9.rs` | `5ae823049d77ed390e56ad7f87374348ccf60f8f91a1ceda52279353b2ccfba9` |
| `probe/src/r8.rs` | `062e8e729c2987ca8137dcad59d40db5348f4d2eac3e8bfdb12585175d91b1bb` |
| `probe/src/round.rs` | `fd2ef6603dddb33f5f5087f0077706608458c1bb4dc850b61866d9185c896993` |
| `probe/src/wc.rs` | `c20055988a8cc1011d3358cfbb1f3574bfe5c4d3da750967f0fa7fad680a3162` |
| `probe/src/dc.rs` | `d2b9b34d2a685aa5883e21ecb193d764a2d47549ca9b599503144a33179917b9` |
| `probe/src/wc_cluster.rs` | `869dcd5df6e632dc257d4136e5869e54ef7ecf833ae9510b70adf25f84babadf` |
| `probe/Cargo.lock` | `e2769c1661e7e9112cea5d5ca22b07b02588e4836dc8d40963640a261f18eb75` |
| `probe/ucd16/DerivedCoreProperties.txt` | `39d35161f2954497f69e08bdb9e701493f476a3d30222de20028feda36c1dabd` |
| `probe/ucd16/UnicodeData.txt` | `ff58e5823bd095166564a006e47d111130813dcf8bf234ef79fa51a870edb48f` |
| `probe/draws.tsv` | `ab6bf0ff98be6fcad174bed273aa2b48e41431a83452e760eed073d89cbf9201` |
| `probe/walks.tsv` | `08787f896d64f9727622f8c521dd50bc075c31a5ea1cb752a854083712ce893f` |
| `probe/supplement.tsv` | `6167f3249815c168dae3ee0eb2d081ab11ad9d1b2b932c54b8d68858fb2ca1db` |
| `check11.py` | `30dd210d7ecce7123c4e41f3a95db6ed9a5e62f5a1f4a15c954c7f8dcaff6e77` |
| `check_inherited.py` | `6a3978523d2cc0ae221a9d85c0f387380316c26d40d4aa7fa72f0c43e7289c67` |
| `replay11.py` | `571a1771d9abe77eec275f10a8cfcd6bddd7f8caff8bae7b160b43c52e597550` |
| `validate11.py` | `49dd8c16e12a9e3fac2a61b0da53e85f9ca3b7e45abbe892a3a90befd1cf0423` |
| `r11.log` | `407d4a4c02b42991bc765f0812c0889b3e69116c30c06bb49a2ab83ce66a3c67` |
| `new11.tsv` | `4df9ad6a2a4df9744b18b7c146c054275b5629b6bdb01e2a599f961bf3bb3d24` |
| `ref11-exact.log` | `53fdc326c80d70d7c2ca641f2688977db0edcabc4cd3ec3e205ae6e6f8c8f42c` |
| `verified11-inherited.tsv` | `84ae5e82fd48ddd122b5447178a270db4a4f0fa1ea388857013679107ccad913` |
| `r10-replay.tsv` | `208b8162396b2510ab1e393c8994117f9d6f385cdc010af45702bd72a02af53b` |
| `rb130-replay.log` | `2602b477a49f782b7555a73ae97c36ad380fc765c4b394f223c52ee0d57aa036` |
| `validation11.log` | `bb39bbdfc92e004879a31864f3a61d0861bcfcd36fbb03d1f4f0dbe6dd2204f3` |

**Candidate validation.** Run `python ~/.cache/p07k-1213/validate11.py`
from plugins-home. `xtask joins docs` matched
the scratch baseline before substitution. The proposed rows changed the
WordCraft and DesignCraft missing-operation counts from 32 to 33 and
56 to 57, respectively. No other lines of the joins report changed.
`xtask seams <scratch>/joins ..` verified 780 seams. Both per-study gates
failed for the missing named reviews and passed with two scratch review files
containing only the two exact accept verdict lines each. The stand-ins
were removed and the missing-review failures were reproduced.
This verifies the validator path. The independent reviews are pending.

**Unverified.** No live app, guest, route admission, IME, native history,
cache hit, renderer, writer or reopen ran. The evidence for split cuts,
code selection, whole-list comparisons and history in this report is
source or model evidence. Delivery requires the native controls and
trusted observations stated in the row.

## Round 10 · 2026-12-13 UTC

**DC063 · `7ff977280db3d6e2` · partial+converted.** Only [DC063](designcraft.tsv#L45) changed
in this 100-row copy. The [two bindings](gates-designcraft.tsv) request independent
correctness reviews from RB129 and RB130. This is a proposed gate. No live run
or acceptance is claimed. [Companion report](../P07-wordcraft-gates/report.md)

[RB103](../RB103-tp-review.md) and [RB104](../RB104-tp-review.md) rejected both
previous lines. The new lines keep the eight worked draws, the old 1,620
source scripts and all 85 prior fault checks. They change which cuts can be
dispatched, where widths are observed and which edits can enter native history.
The two reports give the joint experiment so either can be replayed alone.

### Source and intended use

[The checker example](../../../sdk-examples.md#L432) reads selected body text
through `text.selection@1`, `TextChecker::check` and optional
`TextChecker::resolve` under `document.read`. The user reviews one
`text::ReplaceRange` under `document.propose`. The adapter owns the native
edit. An idle guest leaves no hit, deletion, history or saved revision.
WordCraft’s PDF and DesignCraft’s thread stay unchanged.

**Source.** All paths below start at `crates/` in the named pinned repo.
The proposed live observer must capture the fields used at each consumer.
An editor command that takes offsets does not prove those offsets make legal
SDK selections.

| Pin | Actual boundary | Implication for the test |
| --- | --- | --- |
| wordcraft `286aa1442625` | `doc/src/cluster.rs:43–61` joins_cluster and is_cluster_boundary, `doc/src/resolve.rs:438–457` resolve_char_in, `layout/src/para/proof.rs:14–23` ProofRun::of and proof_runs | Intersect grapheme stops with the native map. Resolve table and ancestor fields before projecting any text. Capture the tag before dictionary selection. |
| Same | `engine/src/cmd/para/styles.rs:436–455` modify_style, `engine/src/cmd/tools/actions.rs:43–72` language, `engine/src/session/run.rs:77` dispatch | Edit the actual named style. The default switch writes language. Setting noProof on runs cannot prove document or table noProof. |
| plugins-designcraft `3352c3c78dcb` | `engine/src/cmd/text.rs:88–98` text.select and `engine/src/cmd/text/caret.rs:304–315` next_char, `doc/src/styles.rs:905–929` resolve_para and resolve_char, `doc/src/lib.rs:260–272` conditions_hide | A scalar selection can split a cluster. Paragraph conditions affect the whole paragraph. Pin a present empty direct list outside the second word in the cold matrix. |
| Same | `doc/src/attrs/char_attrs.rs:171–175` language and conditions, `engine/src/cmd/style/paragraph.rs:1011–1033` edit_char, `engine/src/lib.rs:813` dispatch | Store an explicit empty list on the ancestor. A missing list inherits. Check the actual projection at first use. |
| Same | `compose/src/cache.rs:554–603` signature, `compose/src/lib.rs:2409–2415,2471–2477` grid and exclusions, `engine/src/cmd/object.rs:100,731`, `engine/src/cmd/prefs.rs:66–80` | Test the consumed composition after frame, neighbour and document grid edits. Independent cold controls must first confirm the discrete predictions. |

### X71 · Axes at the point of measurement

[Adopted rule](../../LEDGER.md) quoted in full.

> For each credited cached or history class, issue every applicable history operation the pinned host exposes as one command: single-step Undo, single-step Redo, and a multi-step Undo or Redo only where the host provides that operation in one command. Compare the first delivery after each command. Name unavailable operations uncredited and withdraw the closure claim for any affected class. For every pair of enumerated axes, either test the full product or a strength-2 covering array containing every level-pair, or give a row-specific, checkable invariant proving the pair factorises. Unproved pairs and faults requiring three or more axes are uncredited.

**Paper and measured model.** A level pair is credited only at the stated
observation. Equality at an earlier resolver does not transfer to a later
projection or guard. The hashed lines withhold every other pair. In particular
they withhold general offset by changed role, arbitrary item by role, history
by E1–E3 and general three-way effects.

| Axis | Other input varied at that observation | Evidence and limit |
| --- | --- | --- |
| C2 and E1 token boundary | Each scalar in three shapes. Each ordered pair of 414 representatives in three shapes. Also each of 25 spaces before each of 2,232 extenders. | 3,336,192 + 514,188 + 55,800 pieces. In the left shapes the scalar touching the repeated text on its left decides the outer break. The mirror uses the other member of the pair. One whitespace next to the repeated text suffices. For example `xa the the` has a hit at byte 3. The twelve-property argument excludes Indic_Conjunct_Break, including the U+0818 versus U+094D split, and identity outside the key. |
| E2 unit and one preceding class | Measure immediately after each legal varied alphanumeric class, before the next space or at end. Measure starts after each White_Space scalar. Cross both entries and all nine byte positions with these endings. | Keep all 171,810 single and ordered pair prefixes. Add 6,552 pieces. No claim about a lookahead, two prior classes, occurrence-specific rules, illegal cuts or general offset by changed role. |
| E3 old space and new role | Both edges, each of seven non-break whitespace classes to each of 401 others or the edge, and the edge to all 408 non-break representatives. | 2 × (7 × 402 + 408) = 6,444 scripts. Only admitted edits can earn native credit. No role-preserving or mandatory-break credit. |
| E4 precedence and encoding | Each level alone and every pair in both value orders on ASCII, accented BMP and astral words. Also both directions of the warm ancestor change at each named interval. | 294 WordCraft and 216 DesignCraft cold model copies. The same-document cases cross a changed ancestor with actual byte cuts. No general factorisation across arbitrary text. |
| E5 live identity and encoding | Five texts × three switches × five live operands plus one joint switch with changed left role. | 75 switched, 25 genuine and 5 joint operand comparisons. No broader item by role claim. |
| Xh history and changed input | Every listed class × each applicable operation below. Observe both scopes after each multi-step command. | Xh requires immediate retirement before any refresh, including automatic refresh. Counts above two and other combinations earn no credit. |
| Xw cache inputs | Fixed last-word change, 9 × 9 pairs of omitted byte lengths and per-host fixed controls. Keep the two five-mask sets over the other X classes. | Each non-M pair sees all four bit pairs, across 55 WordCraft, 10 L2 and 36 DesignCraft pairs. The fixed additions confer no general walk or layout range credit. |

#### E2 · A byte lost at the very end

**Measured.** Rust 1.99.1 agreed with both frozen predicates on 1,112,064
scalars using the eight Unicode 17.0.0 files retained from round 9. E1 groups
by General_Category, White_Space, Alphabetic, Grapheme_Extend,
Default_Ignorable_Code_Point, Extended_Pictographic, Grapheme_Cluster_Break,
Word_Break, Line_Break, East_Asian_Width and UTF-8 and UTF-16 lengths.
Use file defaults and the lowest scalar per class. Of 129 alphanumeric
representatives, three have no extended grapheme boundary after `aR` before a
space. Of the 126 remaining, 123 are multibyte and 40 astral.

Build pairs and triples of `aR` with single ASCII spaces. Use the empty prefix
and `x` followed by each of the 25 White_Space scalars. That gives
126 × 2 × 26 pieces. The first triple at prefix length p and word length w is
(p,p+w,p+2w+1) in UTF-8 bytes. Shift by w+1 for the second. Check a,b,c,
deletion b,c, mark a,c and replacement b,c on each entry. With the three
older controls there are 177,012 modeled positions. UTF-16, scalar count
and extended cluster count each disagree with bytes at 168,950 of them.

**Paper.** For one field let f(X) be the error on the first scalar X and
d(X,Y) the error on Y after X. Subtract the zero errors on prefixes Y and XY
with the same remaining suffix. This gives d(X,Y) = f(Y) − f(X). The sum
through an endpoint can still equal f of its last scalar. Measuring those last
classes is essential. RB104’s carry uses minus one on astral endings and zero
elsewhere. It survives all 171,810 old prefixes. On `a𐐀 a𐐀`, the expected
(0,5,11) becomes (0,4,10). Both wrong cuts split scalars. The reference uses
[5,11). Across the new cases the carry differs at each of the seven affected
field positions 3,120 times per entry. The proof concerns observable sums.
No observation can identify a cancelling internal charge on its own.

#### E3 · The old approval and the next check

**Measured model.** Use U+0009, 0020, 00A0, 1680, 2007, 202F and 3000.
U+00A0 → U+00DF changes the neighbour role on both sides even though neither
the byte length nor the ASCII whitespace result changes. Require
`StaleRevision` under S before a rescan. The legal refresh has both flags true
only for the 14 deletions to the edge. Otherwise it clears the changed flag.
An illegal mapped cut instead gives `StaleAnchor` under S, without dispatching
a split range. Authorise the whole paragraph separately and compare O.
See [§6](../../../document-api.md#L701) and [§7.5](../../../document-api.md#L1614).

| Boundary model | Left and right cuts in old 1,620 | Left and right cuts in 6,444 | Legal seven-byte refreshes | StaleAnchor and whole refresh |
| --- | --- | --- | ---: | ---: |
| Extended clusters | 14 and 92 | 56 and 368 | 6,020 | 424 |
| Extended plus the pinned WordCraft joins | 14 and 94 | 56 and 376 | 6,012 | 432 |

The probe applied both policies to the source strings. Each accepted setup
matched its prescribed branch. In both models U+0300 appended at byte 7
or replacing the space before x joins the last e. A leading U+0600 joins
the following t at byte 2. All three take `StaleAnchor` and give [] on the
fresh whole paragraph. **Live native admissions are unknown.** Neither column
models editor normalization, refused input or a DesignCraft story marker.
The runner must freeze controls before testing, report refused or transformed
setups separately, check the actual native map and fail a missing required
control. A successful numeric selection proves no cut.

#### E4 and E5 · The counterexamples

**Measured model.** Seven WordCraft levels give 49 copies per field per text.
The five noProof levels remaining after excluding table and document
noProof give 25 copies per text. Of 147 exclusion cases, 75 are required
natively and 72 remain model-only. All 147 language cases remain required.
DesignCraft has six levels and 36 cases per field per text. Its condition
cases distinguish a present empty list from absence.

For each of `the the`, `été été` and `a𐐀z a𐐀z`, prime, hit, edit, Undo, Redo
and Undo in the same open document. Keep the text, IDs, visibility and
overrides fixed. On WordCraft change only `ProbeParaBase.chr.noProof` via
`styles.modify`. On DesignCraft change only `ProbeBase.chars.conditions`
between [Probe] and [] via `style.character.edit`. Run both directions.
Use the whole WordCraft occurrence or the DesignCraft second word and both
interior prefixes of word two on independent copies. Each host has
3 × 3 × 2 × 6 = 108 modeled deliveries.

**The difficult case is E4’s first delivery after the ancestor edit.**
With `été été` and the inherited interval [6,8), exclusion leaves
`été ` and `té` with flags (true,false) and (false,true). Releasing it must
restore all 11 bytes and (0,5,11). The reverse must split the projection
immediately. Test [6,9) too. WordCraft masks outside the interval before
priming with direct false. DesignCraft assigns the child only inside it.
Checking the consumed fragments catches even a stale map that happens to give
the right empty list. There is no extrapolation to other three-way faults.

E5 uses `the the the`, the 19-byte decomposed-accent and emoji control,
`été été été`, `a𐐀 a𐐀 a𐐀` and `the the x red red`. Require the genuine first
item to pass. Change ID only, ranges only and both. On the 19-byte piece,
(8,11,15) → (12,15,19) under the same ID must fail even though the text has
only 16 UTF-16 units. On the last piece switch from (0,3,7) to (10,13,17)
and turn byte 9 into a hyphen at the pause. Both evidence and deletion byte
strings survive. The guard must refuse the joint switch before publication.
A new whole check gives only (0,3,7).

#### History matrix and first delivery

**Source and paper.** Xh runs on copies separate from X. For each host below,
use `edit.undo`, `edit.redo`, `edit.undo` for each eligible edit. The same
operation requirements apply to each warm native C6 and E4 transition and
the native Xw transitions named on the hashed line. Observe a distinct
committed entry for each edit. A coalesced step fails the setup.

| Host | X classes with native history | Scope reversal only | Other applicable commands and source |
| --- | --- | --- | --- |
| WordCraft | W S N Hh G M Y St A | F V and the frozen K protection setup | `engine/src/cmd/edit.rs:20–37,52–76` undo_to and specs. `edit.undoTo` counts 1 and 2, no multi-step Redo. `engine/src/cmd/caret.rs:61` select.range is pure. |
| EffectCraft L2 `c365cc90aa69` | W S M on real layers | F V and the scoped G role | `engine/src/cmd/layer.rs:225–231` layer.setText, `engine/src/cmd/edit.rs:965–966,1059–1101` specs and history_goto, `engine/src/cmd/app_more.rs:87–107,733` history, `engine/src/history.rs:275–311` goto_history. Use both counted forms, both step directions and both target forms. |
| DesignCraft | W S Hh G M A | N K F V | `engine/src/cmd/edit.rs:276–319` specs, `engine/src/cmd/text.rs:88` text.select is noundo. No multi-step Undo or Redo. `engine/src/cmd/file/save.rs:150–189` can_revert and file_revert require a dirty saved document and replace its state. |

**Source and fixture choices.** WordCraft registers `review.language` in
`engine/src/cmd/tools/specs.rs:348` and `format.hidden` and `format.charStyle`
in `engine/src/cmd/format.rs:131,191`. To realize X’s link-only Y change,
preassign the Hyperlink character style to [4,7) with no link before warming.
Use `insert.link` with url `#probe` and no replacement text. It assigns both
the link and that same style (`engine/src/cmd/insert/links.rs:42–56,77–85`).
Use the edit’s own Undo for the inverse on its isolated history.
`insert.removeLink` would clear the style too (`engine/src/cmd/insert.rs:62–67`).
DesignCraft registers `story.replaceRange` and `type.char` in
`engine/src/cmd/text.rs:163–188,216` and `condition.options` in
`engine/src/cmd/conditions.rs:41–53`. L2’s `layer.setText` reaches
Session::edit at `engine/src/cmd/layer/contents.rs:259–263,289–299`.
Use unlocked layers and check the actual entries.

On WordCraft and L2 take two disjoint scopes in one history. Record B before
the first change, P after it and Q after the second. Repeat with the order
reversed. WordCraft pairs the edit with an independent W or, for tracked A,
another tracked A. Count 2 must reach B, then two Redo commands must reach P
and Q. An observer watching only the second scope cannot distinguish B from P.
On L2 use two layers. From Q, `edit.history` steps 2 and redo 2, then
`edit.history.goto` steps −2 and 2, then targets B and Q by id and again by
index must visit B and Q four times. Resolve current indices from fresh
`edit.history.list` results. Undo to P, make Q′ with the other value, then
visit Q by id, Q′ by index and Q by index. Observe both scopes each time.
A list query alone earns no navigation credit.

On DesignCraft save the baseline, observe the path and closed bytes, edit and
require dirty state before `file.revert`. Read the replacement before reselecting
or acquiring new authority. Compare against saved input, with fresh identities.
No warm reopen claim. Reversing a grant or scope uses its own path, including
on an empty stack. No adapter-only class earns history credit.

**Measured model.** The X-class matrix covered 78 class and operation cells.
WordCraft has 9 × 4, counting undoTo with counts 1 and 2 separately.
L2 has 3 × 8, counting each direction of goto by steps and grouping by
target form for id and index. DesignCraft has 6 × 3 including revert.
Across the eight recipes there were 112, 48 and 104 native-class scenarios,
224, 96 and 0 ordered two-target scenarios, 24, 32 and 32 scope inverses
and 1,792, 1,632 and 624 edit or restore observations in that host order. The history probe consumes X’s actual modeled
class states, including both values of every three-valued class and both
DesignCraft A plates. It compares the two-scope state with an independent
expected sequence. It tests retirement before the first fresh delivery, when
a retained old ID with new ranges or new ID with old ranges can still be
observed. Where the edited target is empty it models another live item in
that document. It does not execute editor commands, prove a history entry
was created or simulate all fixture-specific native histories. The old
28-operation abstract control still runs as a regression check alone.

### X67, X69 and amended X70

**Paper.** [MX1](../MX1-finding-classes.md) and
[MX3](../MX3-x67-checklist.md) distinguish changed inputs from observed
outputs. X re-primes each sink independently and binds actual predecessor,
full current input and consumed result with recomputed digests. An
always-fresh stage has no hit credit. The new Xw witnesses leave the
original seeded class sets intact.

* X67 (1)–(4), (6)–(8) and (12) use the admission and replay below. After
  each restore compare the first actual delivery. Keep every edit, branch
  immediately on the required classes and reverse the kept values.
* (5), (9) and (10) retain isolated ±1–4 byte moves, both edges and the
  two five-mask sets. The new final-word change `the the toe` leaves only
  (0,3,7). In the 81 two-gap states the two native starts are 3+m and
  12+m+n bytes. The guest sees neither omitted span. Check each changed
  endpoint and the others that must stay fixed.
* (11), (13)–(15), (17) and (18) have no pixel plane or continuous value
  range here. Byte and tuple distance is exact. L keeps the two ties
  1/128 and 3/128 pt, which round to 7,812 and 23,438 millionths of a point.
  WordCraft changes the table definition’s language while the assigned ID
  stays fixed. DesignCraft’s separate 51 pt frame leaves 33 pt after the
  width or wrap change. Seven 6 pt cells no longer fit. With the page grid
  the first available baseline moves from 46 to 48 pt, or 10 to 12 pt
  locally. The grid uses a 14 pt step and page starts of 4 and 6 pt. These are
  discrete model checks. H’s wider style-definition and geometry work stays open. Actual composition is unverified.
* (16) retains W2 and D2’s closed-file reader field checks. X69 requires
  a reviewed recorder, destination custody and the actual path through
  consumption. Attribute a refusal only with the live approval and dependency
  at `obs.handoff@1` and independent `obs.native_state@1` comparisons before
  publication and at queue drain. R and E5 remain trace-only pending these
  observations. The exact C4 internal stop still requires `obs.guest_work@1`.

**Measured model.** The reference passed. All 85 prior modes exited 101 at
the same assertions. The complete ordered log retained SHA-256
`84ae5e82fd48ddd122b5447178a270db4a4f0fa1ea388857013679107ccad913`.
The previous round’s 1,203 delimiter variants, 408 role variants, 1,155
single-width and 171,396 pair-width variants and 10,198 and 1,443 cascade
variants remain regression controls. The earlier width and history counts do
not by themselves establish the new closures.

For each new mode the table reports the number of mismatched observations
with the fixed family included. Rerun with just the named comparison family
omitted. The mode must then pass. This is a local ablation in the model.
For example the erroneous resolver still sees the old single and pair
prefixes and the ASCII guard still sees the old edge scripts. Some modes
are restricted to one consumer, such as a cold projection or the first
warm edit. Differences count observations, including multiple operands per
case. They are not independent random trials.

| Fault | Omitted family | Mismatches | Exit with family | Exit without |
| --- | --- | ---: | ---: | ---: |
| `ascii-space` | `old-space` | 7,485 | 101 | 0 |
| `astral-carry` | `word-final` | 6,240 | 101 | 0 |
| `dc-char-id` | `warm-base` | 36 | 101 | 0 |
| `dc-utf8-project` | `cold-encoding` | 20 | 101 | 0 |
| `dc-warm-interior` | `inside-word` | 8 | 101 | 0 |
| `geometry` | `frame-width` | 2 | 101 | 0 |
| `goto-back` | `goto-back` | 96 | 101 | 0 |
| `goto-forward` | `goto-forward` | 96 | 101 | 0 |
| `grid` | `grid-start` | 2 | 101 | 0 |
| `id` | `id` | 288 | 101 | 0 |
| `index` | `index` | 384 | 101 | 0 |
| `keep-id` | `retirement` | 2,832 | 101 | 0 |
| `keep-ranges` | `retirement` | 2,832 | 101 | 0 |
| `memo-prefix` | `last-word` | 1 | 101 | 0 |
| `one-gap` | `two-gaps` | 72 | 101 | 0 |
| `rebind-on-role` | `joint` | 5 | 101 | 0 |
| `redo2` | `redo2` | 96 | 101 | 0 |
| `skip-unit-error` | `switch-encoding` | 15 | 101 | 0 |
| `slice-at-scalar` | `caret` | 856 | 101 | 0 |
| `stale-revert` | `saved` | 104 | 101 | 0 |
| `start-carry` | `start-after-space` | 19,152 | 101 | 0 |
| `steps` | `steps` | 96 | 101 | 0 |
| `table-id` | `table` | 2 | 101 | 0 |
| `undo-adapter` | `scope-reversal` | 88 | 101 | 0 |
| `undoTo` | `undoTo` | 224 | 101 | 0 |
| `wc-para-id` | `warm-base` | 36 | 101 | 0 |
| `wc-utf8-project` | `cold-encoding` | 30 | 101 | 0 |
| `wc-warm-interior` | `inside-word` | 8 | 101 | 0 |
| `wrap` | `neighbour` | 2 | 101 | 0 |

Each deterministic modeled fault has a fixed witness independent of H’s
random order. Conditional on executing the stated checks its probability of
passing is 0, below 0.05. No distribution is assumed over real implementations
or over unobserved native inputs. The catalogue is never an admission filter.

### Draw generator and every admitted value

**Replay.** Use the following two tables in order. The H inputs and third
canaries are fixed worked choices from the previous round. They are literal
generator inputs. Only the class permutations use the seed. Delivery still
requires eight new independently admitted draws after the R freeze and
recorded input hashes.

1. For n from 0 through 7 take table row a through h. Interpret p and q
   as counts of ASCII x bytes from 1 to 12. Require p+5 unequal to q+4.
   Append `🙂 the the` and `e` + U+0301 + ` the the` respectively. On the
   shifted triple use q copies of x and one space. W uses triple, swap and
   alternate. Require three distinct folded words from the four in the
   table and the listed baseline/swap pairs (the,one), (red,ink), (ink,red).
   Keep case, accents, digits and leading zeros exactly. Use Unicode hex for
   separator. In the accent fixture prepend `red red ` and separate the
   two varied words by one space. Use the singleton then doubled scalar,
   short and digit repeats and RTL after `x `. Use U+0020 for word joins except for the explicit separator cases.
2. Check all three canaries are lowercase ASCII, 4–12 bytes long with distinct
   lengths. Use them in order for M. Keep the three-letter IME word distinct.
   G switches en-US to the listed language, with the other of fr-FR and
   de-DE as alternate. S switches tab to space with U+00A0 as alternate.
   Use the tag as digits. In WordCraft’s `word/unknownPart.xml` substitute
   them for TAG in `<r:probe xmlns:r="urn:wc002" id="TAG"/>` with the
   `urn:example:future-relationship` relationship and
   `application/x-unknown+xml` content type. Use `DC063:` plus the same
   digits as UTF-8 without a newline in the DesignCraft description and
   opaque slot. Style digits 0–4 mean plain, bold, italic,
   underline and strike on word, space, word, space, word in source order.
   Use the specified tab of identical-content instances A and B, Reviewer A
   and the numbered first overlap, then the other on its own copy. Use
   `<id>/H/<fixture>` and `<id>/X/<class>` as logical occurrence keys.
3. Rotate left by paragraph_rotation on eight groups in this order — RTL,
   digits, both shifts, hidden twins, short repeat, singleton and double,
   accent and Greek, three separator contexts. Rotate left by refusal_rotation
   on nine groups — same-counter evidence, A/B and foreign, eager tab,
   grant, selection, disjoint edit, protection, lazy selection and grant,
   IME commit then cancel. Keep native fixed controls in clause order.
   The inherited first_walk column is historical and unused.
4. For DesignCraft join the prefix words, `the the the` and the first three
   tails with single spaces. Append the fourth only on the second plate.
   With s equal to prefix bytes plus one, F1 is 6(s+4)+3 pt wide.
   F2 and F3 are 51 pt wide. Select [0,s+19). The two source starts on F2
   after adoption are s+8 and s+4. Check both plates at every A branch.
5. Seed CPython 3.14 `random.Random(712130+n)` once per draw. It uses MT19937
   with integer seed words in little-endian order. In sequence take full
   `sample(pool,len(pool))` permutations of WordCraft
   `W S N Hh K F V G M Y St A`, L2 `W S F V G M`, DesignCraft
   `W S N Hh K F V G M A`. For each pool reject and retry until the final
   class is W, S, G, M or A. Record rejected counts. To reproduce sample,
   with k items left draw the high bit_length(k) bits of the next 32-bit
   output until the index is below k. Emit that item, replace it with the
   last remaining item and decrease k. Start each retry with a fresh pool
   and the continued generator.
6. After all three orders, if L2 ended in G retain that scope walk.
   Continue the same generator, sampling the L2 pool until W, S or M is
   last for its native fork. The four additional permutations below include
   their own rejection counts. Restore and prime separately. Always fork
   WordCraft A, L2 W and DesignCraft W S G M A, and fork the last class
   once if needed. G on L2 uses a scope inverse only. Return in reverse
   order, skipping a baseline value. The layout-only order is A.
7. Admit only after checking each H constraint and every ordered single-class
   transition over the Cartesian product of all other reachable fixture
   states. Include both alternatives and all restores. Compare actual
   semantic payloads, O, native mappings and credited layout, excluding
   counters, IDs, hashes and command echoes. Distance is 0 for equality
   and 1 otherwise after L quantization. Require a difference greater than
   twice zero tolerance at every step. Replay all admitted values.

| id | p | q | triple | swap | alternate | first_accent | second_accent | short | digits | scalar | rtl | separator | canary1 | canary2 | ime | tag | language | tab | styles | overlap | first_walk | paragraph_rotation | refusal_rotation | prefix | tails |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `a` | `4` | `7` | `red` | `ink` | `one` | `Café` | `caFé` | `of` | `3074` | `日` | `שלום` | `2009` | `moss` | `saffron` | `vat` | `7319` | `fr-FR` | `B` | `23041` | `2` | `Hh S V G N K W Y F M` | `0` | `0` | `ash` | `fir yew dog bay` |
| `b` | `8` | `2` | `the` | `one` | `red` | `café` | `CAFé` | `is` | `218` | `é` | `בית` | `0009` | `fern` | `granite` | `zed` | `8624` | `de-DE` | `A` | `10234` | `1` | `N F M Y Hh V K G S W` | `3` | `5` | `oak elm` | `fir yew dog bay` |
| `c` | `1` | `11` | `ink` | `red` | `the` | `cAFé` | `cAfé` | `in` | `7098` | `و` | `שלום` | `3000` | `sage` | `copper` | `vim` | `5109` | `fr-FR` | `A` | `31240` | `2` | `G M W S Hh F K N Y V` | `1` | `2` | `elm` | `oak fir bay yew` |
| `d` | `10` | `1` | `red` | `ink` | `the` | `café` | `caFé` | `to` | `506` | `日` | `בית` | `00A0` | `lotus` | `peregrine` | `zed` | `1468` | `de-DE` | `B` | `40123` | `1` | `Y K S W N V M F Hh G` | `5` | `8` | `ash elm` | `fir yew dog bay` |
| `e` | `7` | `5` | `the` | `one` | `ink` | `CAFé` | `cAfé` | `of` | `2561` | `و` | `בית` | `0009` | `iris` | `topaz` | `vat` | `28314` | `de-DE` | `A` | `04312` | `1` | `V Hh G F S K Y M N W` | `2` | `1` | `oak` | `elm yew fir dog` |
| `f` | `2` | `8` | `ink` | `red` | `one` | `Café` | `CAFé` | `to` | `340` | `é` | `שלום` | `2009` | `reed` | `marigold` | `vim` | `6527` | `fr-FR` | `B` | `12403` | `2` | `W N F M V Y G S K Hh` | `7` | `4` | `oak ash` | `elm fir yew dog` |
| `g` | `11` | `10` | `red` | `ink` | `one` | `cAFé` | `caFé` | `in` | `9145` | `日` | `שלום` | `3000` | `plum` | `juniper` | `vat` | `9437` | `de-DE` | `B` | `34021` | `2` | `S Y V N K Hh M W G F` | `4` | `7` | `elm oak` | `fir dog bay yew` |
| `h` | `3` | `9` | `the` | `one` | `red` | `café` | `cAfé` | `is` | `627` | `و` | `בית` | `00A0` | `mint` | `chestnut` | `zed` | `3816` | `fr-FR` | `A` | `21430` | `1` | `M G K Hh V W F Y S N` | `6` | `3` | `ash` | `elm oak bay dog` |

| id | seed | canary3 | wc | wc_redraws | ec | ec_redraws | dc | dc_redraws |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a | 712130 | hazelnut | K V N A Hh Y St F S G W M | 0 | F V W S M G | 0 | M K G S Hh N V F A W | 0 |
| b | 712131 | sedge | K W St G V Y N M F Hh S A | 0 | G W F V M S | 0 | G V K M N F W Hh A S | 1 |
| c | 712132 | elderberry | S Y M St V N F Hh A G K W | 0 | G V S F M W | 2 | S G V F W M K Hh N A | 1 |
| d | 712133 | ryegrass | V Hh G S W St Y K N F A M | 1 | V S F G W M | 0 | S F N M K A Hh W V G | 1 |
| e | 712134 | larchwood | V K N Y M A W F St S Hh G | 1 | V F W M S G | 0 | W M F V S N Hh A K G | 2 |
| f | 712135 | briar | Y St V F G M S A Hh K N W | 1 | S W V F M G | 0 | N K V A F G Hh S M W | 3 |
| g | 712136 | myrtle | S St K V Hh A F W G N Y M | 5 | M S W F V G | 0 | M V F W S Hh A N K G | 2 |
| h | 712137 | spruce | F W Hh K S G V St M N Y A | 0 | G F M S V W | 0 | Hh K W A V F N S G M | 1 |

| Draw | Additional L2 order with native final fork | Redraws |
| --- | --- | ---: |
| a | M G S F V W | 0 |
| e | G F V M W S | 1 |
| f | G W V F M S | 6 |
| g | V F W S G M | 3 |

**Measured.** Replaying from the printed tables recovered every H input,
24 original orders and redraw counts, and four additional L2 orders.
All eight worked input sets passed the model admission checks.

| Route | Admission comparisons | First edit and fork deliveries | Forks | Reverse deliveries |
| --- | ---: | ---: | ---: | ---: |
| WordCraft | 4,230,144 | 124 | 14 | 96 |
| L2 original | 25,920 | 76 | 14 | 48 |
| L2 additional | 12,960 | 38 | 7 | 24 |
| DesignCraft | 1,866,240 | 320 | 80 | 160 |
| DesignCraft layout | 96 | 48 | 16 | 16 |

### Reproduction and limits

**Measured on 2026-12-13 UTC.** The scratch root is
`~/.cache/p07j-1213/`. The Rust probe is `probe10/`. It uses the cached
Unicode 17 files listed with their original public URLs and digests in round 9.
No new external source was retrieved. The build uses the cached
`unicode-segmentation` 1.13.3 for extended graphemes. The WordCraft cluster functions were
copied from the pin above. Build in that directory with
`TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo build --bin p07f --release --offline -j 3`.
From the scratch root run `python check10.py reference prior new` against the
two copies under `final/`. The runner checks required row phrases and hashes.
Its oracles and fault models are separate Rust code. It does not interpret the
entire English row. Run `python verify_tables.py final` for an independent
reconstruction of each report’s tables using integer draws and a shrinking
pool. This also compares the reconstructed inputs to the probe’s TSV files.

| File | SHA-256 |
| --- | --- |
| `probe10/target/release/p07f` | `15b925163e66ddb2653aa0933735f87c8f0ceb5e462c3b0d5ab8a8f718124253` |
| `probe10/src/r10.rs` | `e8d3d2c4747f88bdceae604dcc090456df287ce7f56b4b8e379afcfea0729aa7` |
| `probe10/src/wc_cluster.rs` | `869dcd5df6e632dc257d4136e5869e54ef7ecf833ae9510b70adf25f84babadf` |
| `probe10/src/main.rs` | `778baccc06dbf37869757d738e0a526e6d53496cc6c15d22a0a94bc459e1e60b` |
| `probe10/src/r9.rs` | `500509ecea574f59e9b9805707f3f23ace0c95e92faa0b4fdcc7506ca36dd1c7` |
| `probe10/src/round.rs` | `fd2ef6603dddb33f5f5087f0077706608458c1bb4dc850b61866d9185c896993` |
| `probe10/src/r8.rs` | `062e8e729c2987ca8137dcad59d40db5348f4d2eac3e8bfdb12585175d91b1bb` |
| `probe10/src/wc.rs` | `c20055988a8cc1011d3358cfbb1f3574bfe5c4d3da750967f0fa7fad680a3162` |
| `probe10/src/dc.rs` | `d2b9b34d2a685aa5883e21ecb193d764a2d47549ca9b599503144a33179917b9` |
| `probe10/Cargo.lock` | `e2769c1661e7e9112cea5d5ca22b07b02588e4836dc8d40963640a261f18eb75` |
| `probe10/draws.tsv` | `ab6bf0ff98be6fcad174bed273aa2b48e41431a83452e760eed073d89cbf9201` |
| `probe10/walks.tsv` | `08787f896d64f9727622f8c521dd50bc075c31a5ea1cb752a854083712ce893f` |
| `probe10/supplement.tsv` | `6167f3249815c168dae3ee0eb2d081ab11ad9d1b2b932c54b8d68858fb2ca1db` |
| `ref10.log` | `87eef634254543c3e97716cf415d217eb4148bc63ec6eca239fdccab2ed8fb9d` |
| `check10.py` | `360a23ca1fa30dec8e9d3fc15eee5ab9ce3e986e259366faed7510379095931a` |
| `replay.py` | `6d54917257548eb3dc43d410337d8e43c68b7faae4bf19f36f2af0f6699a4410` |
| `validate10.py` | `c8a1f45d231c0c24a7af5900224ef49102af78db355f0adb49b7fdf45c3942cf` |
| `verified10.tsv` | `84ae5e82fd48ddd122b5447178a270db4a4f0fa1ea388857013679107ccad913` |
| `new10.tsv` | `208b8162396b2510ab1e393c8994117f9d6f385cdc010af45702bd72a02af53b` |
| `verify_tables.py` | `1537578ca587ff4c0953a15d3c4c83c5f4e47c237f63ebba2c0aa8148f9247a0` |

**Measured validation.** From plugins-home I ran the existing debug xtask on
`~/.cache/p07j-1213/validation10/joins` with both proposals and manifests
installed in the scratch directories. `joins docs` exited 0. Relative to the
installed report, only the WordCraft and DesignCraft missing operation counts
changed, from 32 to 33 and 56 to 57 respectively. Each proposal already
carries a missing moved-cell projection in its operations column. Relative
to round 9 the operation columns and nulls are unchanged. `seams <copy>/joins ..`
verified all 780 seams. Both per-study `--gates` checks exited 1 with the
reviews absent and 0 with two scratch files containing only the two exact
acceptance verdict lines each. Both temporary files were removed. These
results test the validator. RB129 and RB130 remain outstanding.

**Unverified.** No app, Wasm guest, native input method, editor admission,
style authoring, history creation, actual hit, live Review guard, layout,
writer, reader or reopen ran here. The pins, exact-stop instrumentation and
live R observations remain prerequisites for delivery credit.

## Round 9 · 2026-12-13 UTC

**DC063 · `0c42d4dfe41a2098` · partial+converted.** Only [DC063](designcraft.tsv#L45)
changed in the study copy. Its [two bindings](gates-designcraft.tsv) await RB103
and RB104. This round answers [RB79](../RB79-tp-review.md) and
[RB80](../RB80-tp-review.md). Both were present before writing. It follows
amended X70 and X71 ([ledger](../../LEDGER.md)). Six clauses are new: E1–E5 and
Xh. C2 and Xw changed. The other 20 clauses and the null are byte-identical to round 8.
[WordCraft companion](../P07-wordcraft-gates/report.md)

### Closures

| Finding | Closing enumeration | Wrong implementation (measured in the model) |
| --- | --- | --- |
| RB79 §1 · one evidence edge checked (D5) | E3: both edges, from White_Space and from paragraph end, to every class representative including `a`, U+0027, U+002D, U+0020 and the paragraph end | A guard that checks the bytes and the right role. It fails first at `b the the` → `bathe the`. |
| RB79 §2 · same ID, both ranges move | E5's same-ID arm, plus an ID-only arm, beside R's Next | A guard that checks the ID and the live record for that ID. It continues on the same-ID arm. |
| RB79 §4 · explicitly empty direct list read as inheritance | E4: all 15 level pairs with [Probe] and an explicit empty list in both orders, and the warm `type.char` `{"attrs":{"conditions":[]}}` arm with Undo, Redo and Undo | A resolver that reads every empty list as absent. It fails at pair copy 1. |
| RB79 §5 · one-sided sweep | C2 runs all three shapes over every scalar. Xw adds `the the`+U+3000+`x` → U+200B → back | A right scan that also ends tokens at U+200B. It fails the new Xw walk and C2's third shape. |
| RB80 §1 · extender swallowed after White_Space | E1: all 414² class pairs in three positions, plus every White_Space × Grapheme_Extend pair | It fails first at `x`+U+0009+U+0300+`the the`. |
| RB80 §2 · UTF-16 units as byte offsets | E2: four units on a prefix where all four differ, both entries, every offset field, and every class and class pair as a prefix | A resolver that counts UTF-16 units. It fails at (8,11,15). |
| RB80 §3 · word interior never changed | Xw changes each byte of the middle word of `the the the` in turn, then returns it | A comparator using length, first and last letters. It fails at byte 5. |
| RB80 §4 · right flag survives a White_Space neighbour | E3 inserts U+0020 at the end and deletes to a paragraph end, through D5's frozen admission hook | It fails at `the the x` → `the the`. |
| RB79 native boundary | E5 extends trace-only credit to every R and E5 arm until `obs.handoff@1`. It binds `obs.native_state@1` at both barriers separately. | Paper. |

RB79 asked for a sentence break before C2's typed sweep and RB80 asked to move
Xw's middle-fix sentence. Both edits are made. RB80's P3 example
`🙂 the the the` is replaced by E2's 19-byte piece, whose prefix separates all
four units. E2 also runs every 4-byte class as a prefix.

### Prior closures

All 76 round-8 wrong implementations still fail at their recorded assertions.
They cover RB11–RB16, RB25–RB26, RB35–RB38, RB58–RB59 and RB66–RB67. RB35–RB36
concern VC010. C1, C3–C6, L, D1–D5, P2, P3, R, H and X are byte-identical. The
probe recomputed C1–C5, L's ties and the DesignCraft plates, and replayed the
eight draws with the round-8 counts: 1,866,240 DesignCraft and 96 layout
admission comparisons, 320 and 48 edit, Undo and alternate deliveries, 80 and
16 forks, and 160 and 16 return deliveries.

### X70 amended and X67

| Rule | This row |
| --- | --- |
| X70 (1) geometry | L's layout ties are unchanged; no new geometric witness. |
| X70 (2) values | Text has no value range. L keeps its two positive ties. E2's units are a closed set of four. |
| X70 (3) conversions | The only conversion is byte offset to unit. E2 enumerates it per class and class pair. |
| X70 (4) cache tiers | Unchanged from round 8: the warm sink and guest cache in X and Xw. Xh adds every history command. |
| X70 (5) provenance | R and E5 native credit wait for `obs.handoff@1` and `obs.native_state@1`. C4 waits for `obs.guest_work@1`. |
| X70 (6) positive control | The model reference passes every enumeration. The pinned host is unrun. |
| X70 (7) typed catalogue | The 85 faults are killed by fixed witnesses alone. No draw is conditioned on them. |
| X67 (1)–(4), (6)–(8), (12) | X is unchanged. Xh adds fixed Redo and multi-step history before the walk. |
| X67 (5), (9)–(11), (13)–(14) | Xw keeps the 1–4 byte moves and both mask sets. It adds two equal-length exchanges and three interior changes, each with a return. |
| X67 (15)–(17) | Producers, stored outputs and W2's reader fields are unchanged. |
| X67 (18) | Exact bytes and tuples. L rounds layout positions to millionths with ties to even. |

### MX1 coverage

| [Class](../MX1-finding-classes.md#findings-by-class) | Observation or limit |
| --- | --- |
| 1 · Known fixtures | Eight post-freeze H/X draws. The fixed families are now complete over their axes. |
| 2 · Omitted key input | E4 sets every level alone and in pairs. Warm frame geometry, grid and wrap neighbours remain uncredited. |
| 3 · Partial refresh | Xw checks both ends of each moved hit. No warm occurrence edits two gaps. |
| 4 · Restored counter | X forks are unchanged. Xh issues Undo, Redo and `file.revert` on each class. |
| 5 · Poisoned draft | R's draft-only and E5's arms stop before publication. |
| 6 · Damaged cached return | O and R check all raw fields. |
| 7 · Blind edit | Each new edit changes one exact observation. |
| 8 · Rounding grid | Exact bytes. L's ties to even. |
| 9 · Tolerance | Exact offsets. E2 forbids every other unit. |
| 10 · Missing boundary | C2 covers every scalar in three shapes, E1 every class pair, E3 every neighbour class. |
| 11 · Logger for consumption | Native guard credit waits for `obs.handoff@1`. |
| 12 · Guard skips value | E3 covers both edges and E5 the ID, the range and both. |
| 13 · Route or reopen source | Desktop and headless as declared. D2 fresh readers. |
| 14 · Unchecked field | E2 fixes every offset field in every unit. |
| 15 · Undeclared operation | `document.read` for check and resolve, `document.propose` for the deletion. Fixture edits are native. |
| 16 · Oracle outside row | Every expectation is inline. E1's classes are defined by named Unicode properties. |
| 17 · Joint replay | The generator and every draw value are below. |
| 18 · Ambiguous semantics | E3 defines the three roles. E4 states absent and set. |
| 19 · Indistinguishable algorithms | Each enumeration separates every variant in its family. |

### Axes and their enumerations

**Paper, measured in the model.** Round 8 closed one fault per review finding.
RB79 and RB80 found nine more, each along an axis an earlier round had touched
once. This round names five axes and closes each by a fixed enumeration that
the probe runs in full, or declares the remainder uncredited. The new clauses
are E1–E5 and Xh. C2 and Xw also changed. The other clauses are byte-identical
to round 8.

| Axis | Levels | Clause and size | Residual, uncredited |
| --- | --- | --- | --- |
| Token boundary, one scalar | all 1,112,064 scalars × three shapes (left, middle, right of the joiner) | C2, 3,336,192 pieces | none for single-scalar identity in these shapes |
| Token boundary, two scalars | 414 property classes × 414 × three positions, plus every White_Space × every Grapheme_Extend | E1, 514,188 + 55,800 pieces | identity beyond the listed properties, other properties, three or more varied scalars |
| Offset unit | UTF-8 (required), UTF-16, scalar, extended grapheme cluster × finding, deletion, mark and ReplaceRange × eager and lazy entry | E2, 54 field-unit cells on the 19-byte piece, 171,810 prefixed pieces | widths that depend on three or more preceding scalars |
| Boundary role | 2 edges × 2 starting roles (White_Space, paragraph end) × every class representative and the paragraph end | E3, 1,620 edits | the six mandatory-break classes on insertion, scalars the editor refuses, role-preserving substitutions |
| Style cascade | every pair of levels × both value orders, each level alone, absent versus empty | E4 | none inside the listed levels; noProof at the WordCraft default and table style is unverified natively |
| Item identity | ID only, range only, both | E5, 3 arms × 5 live operands | native credit waits for `obs.handoff@1` |
| History (X71) | every history navigation command the pin exposes | Xh | none at the pins; see the X71 section |
| Word comparison | each byte of the middle word of `the the the` | Xw, 3 changes and 3 returns | words longer than three letters are covered only by C1 and H |

### Hard counterexample · a finite generating set for pairs of scalars

**Paper, checked by the probe.** All pairs of scalars would be about
1.24 × 10¹² pieces per position. E1 instead groups the scalars by the joint
value of twelve properties: General_Category, White_Space, Alphabetic,
Grapheme_Extend, Default_Ignorable_Code_Point, Extended_Pictographic,
Grapheme_Cluster_Break, Word_Break, Line_Break, East_Asian_Width, UTF-8 length
and UTF-16 length. Each comes from its Unicode 17.0.0 data file with the file's
`@missing` defaults. There are 414 classes, 13 of them White_Space.

The argument has three steps.

1. **O is a class function.** O reads a scalar only through White_Space,
   alphanumeric (Alphabetic or General_Category Nd, Nl or No) and UTF-8 length.
   The probe checked that Rust's `char::is_whitespace` equals White_Space and
   `char::is_alphanumeric` equals that union on every scalar. In the three
   positions no token can equal `the` unless both varied scalars are White_Space,
   so ASCII case folding never compares a varied scalar.
2. **The checkers in scope are class functions.** A checker that reads each
   scalar only through the twelve properties computes the same output on two
   strings whose class sequences match. Byte offsets match too, because UTF-8
   length is one of the properties.
3. **So representatives decide.** For any scalars A and B in one position, the
   checker and O each give on (A,B) what they give on the two representatives.
   Agreement on all 414² representative pairs in a position decides all
   1,112,064² pairs there.

The residual is stated in E1 and earns no credit. It contains checkers that
test code-point identity beyond the twelve properties, read another property,
or depend on three or more adjacent varied scalars. C2's exhaustive single-scalar
sweep still decides any identity test on one scalar in its three shapes.

**Measured.** RB80's extender fault reads Grapheme_Extend, one of the twelve.
It fails E1 first at `x`+U+0009+U+0300+`the the`. RB79's right-side U+200B
fault fails C2's third shape and the new right-hand Xw walk. U+200B is the only
scalar with Line_Break ZW, so it is its own class.

### Ablation: each enumeration is needed

**Measured.** Every enumerated variant below fails the round-9 rows. The last
column counts those that pass when that enumeration is removed and the round-8
checks remain. The probe asserts each count.

| Enumeration | Variants checked | Pass without it |
| --- | ---: | ---: |
| E1 with C2's three shapes: each non-White_Space class added as a left delimiter, a right delimiter, or swallowed after White_Space | 1,203 | 800 pass the round-8 sweep, 400 also pass the three-shape sweep |
| E1 × E3: role guard that misreads one class (non-White_Space as White_Space, White_Space as paragraph end) | 408 | 404 pass the 16 named role edits |
| E3 named role guards: right only, left only, flags only, White_Space as end, alphanumeric-only, and each single edit ignored | 22 | 20 pass the round-8 P1/D5 edits |
| E2: each of 9 offset fields × 3 wrong units on two findings | 54 | 54 pass the ASCII lazy calls |
| E1 × E2: one class counted with a wrong width | 1,155 | 1,155 pass the ASCII lazy calls |
| E1 × E2: one class given a wrong width after one preceding class | 171,396 | not counted; each has its own pair piece |
| E4 WordCraft: every other ranking of the 7 levels for noProof and for language, and noProof ORed over every set of two or more levels | 10,198 | 6,775 pass the round-8 C6 settings |
| E4 DesignCraft: every other ranking of the 6 levels for conditions and language, and an empty list read as absent at each level above the lowest | 1,443 | 393 pass the round-8 C6 settings |
| E5: guards on ID with record, range only, and nothing | 3 | 2 pass the Next arm alone |
| Xw interior: comparators that check length and a proper subset of the three letter positions | 7 | 5 pass the named pieces in `r9.rs` |
| Xh: a cache key not refreshed by one history command | 6 | 5 pass the round-8 Undo-then-alternate walk |

The nine named faults pass the round-8 rows: with the round-9 checks switched off
(`P07I_ABLATE=1`) the reference and all nine exit 0 on the round-8 copies
(`~/.cache/p07i-1213/ablation.log`). With them on, each exits 101.

### X71 · history and interacting axes

**Source.** History commands at the pins:

| Host, pin | Single step | Multi-step in one command | Row requirement |
| --- | --- | --- | --- |
| WordCraft `286aa1442625` | `edit.undo`, `edit.redo` (`crates/engine/src/cmd/edit.rs:52,69`) | `edit.undoTo` with `count` (`edit.rs:61`); no multi-step Redo | Xh: Undo, Redo, Undo; two class edits then `edit.undoTo` count 2 and two Redo; warm C6/E4 edits also Redo then `edit.undoTo` count 1 |
| EffectCraft `c365cc90aa69` | `edit.undo`, `edit.redo` (`crates/engine/src/cmd/edit.rs:965–966`) | `edit.history` with `steps` or `redo` (`crates/engine/src/cmd/app_more.rs:733`); `edit.history.goto` with `steps` or `id` (`edit.rs:1059–1100`) | Xh on L2: both `edit.history` forms, `goto` steps −2 and 2, and `goto` by id to an abandoned branch |
| DesignCraft `3352c3c78dcb` | `edit.undo`, `edit.redo` (`crates/engine/src/cmd/edit.rs:276,300`) | none; `document.history` is a query (`inspect.rs:39`); `file.revert` returns to the saved file (`file/registry.rs:63`) | Xh: Undo, Redo, Undo; save, edit, `file.revert` |

`edit.purgeUndo`, `edit.history.list` and `edit.undoHistory` change no document
state and are not issued. The WordCraft `file.versions {restore}` and
EffectCraft L2 `file.revert` whole-document paths are uncredited.
The model replays each walk with a cache keyed by document
state and checks that a key not refreshed by any one command is caught.

**Paper.** Pairs of axes:

| Pair | Treatment |
| --- | --- |
| Token class × boundary role | Full product: E3 varies the neighbour over every E1 representative at both edges from both roles. |
| Token class × offset unit | Full product: E2 prefixes every representative and every ordered pair. Checked invariant: offsets are sums of per-scalar widths. |
| Offset unit × boundary role | Covered by the product above. E3's left insertions move the mapped evidence by every UTF-8 width from 1 to 4 bytes. |
| Style cascade × any text axis | Factorises. The resolver reads style records and no scalar (`wordcraft@286aa1442625:crates/doc/src/resolve.rs:438–457`, `plugins-designcraft@3352c3c78dcb:crates/doc/src/styles.rs:905–929`). |
| Item identity × token class or offset unit | Factorises. The guard tests equality of the approved and live values, and E2 fixes both sides to UTF-8 bytes. |
| History × style cascade | Product on the warm C6 and E4 edits, each with single-step Undo and Redo, and `edit.undoTo` on WordCraft. |
| History × token class, offset or role; boundary role × item identity; history × item identity; word position × any other axis | Uncredited. |
| Any fault needing three or more axes | Uncredited. |

### Draw generator and recorded draws

**Replayable from this file.** The H and X values are the eight recorded
feasibility draws, unchanged since round 5. The H columns are fixed worked
values. They were chosen by hand within H's stated ranges, not generated. The
class orders come from this generator:

1. For draw n = 0…7 the seed is 712130 + n.
2. Create CPython 3 `random.Random(seed)` (MT19937 seeded by `init_by_array`
   over the 32-bit words of the integer seed).
3. For each route in the order WordCraft (`W S N Hh K F V G M Y St A`),
   EffectCraft (`W S F V G M`) and DesignCraft (`W S N Hh K F V G M A`), call
   `rng.sample(classes, len(classes))` on that list. Keep the first order whose
   last class is in {W, S, G, M, A}. Count the rejected orders as redraws.
4. Admit the draw only if the two drawn canaries and the third canary have three
   different lengths.

CPython 3.14.10 replayed all eight `walks.tsv` rows byte for byte from
`draws.tsv` and this rule (`~/.cache/p07i-1213/tools/replay.py`).

| id | p | q | triple | swap | alternate | first_accent | second_accent | short | digits | scalar | rtl | separator | canary1 | canary2 | ime | tag | language | tab | styles | overlap | first_walk | paragraph_rotation | refusal_rotation | prefix | tails |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `a` | `4` | `7` | `red` | `ink` | `one` | `Café` | `caFé` | `of` | `3074` | `日` | `שלום` | `2009` | `moss` | `saffron` | `vat` | `7319` | `fr-FR` | `B` | `23041` | `2` | `Hh S V G N K W Y F M` | `0` | `0` | `ash` | `fir yew dog bay` |
| `b` | `8` | `2` | `the` | `one` | `red` | `café` | `CAFé` | `is` | `218` | `é` | `בית` | `0009` | `fern` | `granite` | `zed` | `8624` | `de-DE` | `A` | `10234` | `1` | `N F M Y Hh V K G S W` | `3` | `5` | `oak elm` | `fir yew dog bay` |
| `c` | `1` | `11` | `ink` | `red` | `the` | `cAFé` | `cAfé` | `in` | `7098` | `و` | `שלום` | `3000` | `sage` | `copper` | `vim` | `5109` | `fr-FR` | `A` | `31240` | `2` | `G M W S Hh F K N Y V` | `1` | `2` | `elm` | `oak fir bay yew` |
| `d` | `10` | `1` | `red` | `ink` | `the` | `café` | `caFé` | `to` | `506` | `日` | `בית` | `00A0` | `lotus` | `peregrine` | `zed` | `1468` | `de-DE` | `B` | `40123` | `1` | `Y K S W N V M F Hh G` | `5` | `8` | `ash elm` | `fir yew dog bay` |
| `e` | `7` | `5` | `the` | `one` | `ink` | `CAFé` | `cAfé` | `of` | `2561` | `و` | `בית` | `0009` | `iris` | `topaz` | `vat` | `28314` | `de-DE` | `A` | `04312` | `1` | `V Hh G F S K Y M N W` | `2` | `1` | `oak` | `elm yew fir dog` |
| `f` | `2` | `8` | `ink` | `red` | `one` | `Café` | `CAFé` | `to` | `340` | `é` | `שלום` | `2009` | `reed` | `marigold` | `vim` | `6527` | `fr-FR` | `B` | `12403` | `2` | `W N F M V Y G S K Hh` | `7` | `4` | `oak ash` | `elm fir yew dog` |
| `g` | `11` | `10` | `red` | `ink` | `one` | `cAFé` | `caFé` | `in` | `9145` | `日` | `שלום` | `3000` | `plum` | `juniper` | `vat` | `9437` | `de-DE` | `B` | `34021` | `2` | `S Y V N K Hh M W G F` | `4` | `7` | `elm oak` | `fir dog bay yew` |
| `h` | `3` | `9` | `the` | `one` | `red` | `café` | `cAfé` | `is` | `627` | `و` | `בית` | `00A0` | `mint` | `chestnut` | `zed` | `3816` | `fr-FR` | `A` | `21430` | `1` | `M G K Hh V W F Y S N` | `6` | `3` | `ash` | `elm oak bay dog` |

| id | seed | canary3 | wc | wc_redraws | ec | ec_redraws | dc | dc_redraws |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a | 712130 | hazelnut | K V N A Hh Y St F S G W M | 0 | F V W S M G | 0 | M K G S Hh N V F A W | 0 |
| b | 712131 | sedge | K W St G V Y N M F Hh S A | 0 | G W F V M S | 0 | G V K M N F W Hh A S | 1 |
| c | 712132 | elderberry | S Y M St V N F Hh A G K W | 0 | G V S F M W | 2 | S G V F W M K Hh N A | 1 |
| d | 712133 | ryegrass | V Hh G S W St Y K N F A M | 1 | V S F G W M | 0 | S F N M K A Hh W V G | 1 |
| e | 712134 | larchwood | V K N Y M A W F St S Hh G | 1 | V F W M S G | 0 | W M F V S N Hh A K G | 2 |
| f | 712135 | briar | Y St V F G M S A Hh K N W | 1 | S W V F M G | 0 | N K V A F G Hh S M W | 3 |
| g | 712136 | myrtle | S St K V Hh A F W G N Y M | 5 | M S W F V G | 0 | M V F W S Hh A N K G | 2 |
| h | 712137 | spruce | F W Hh K S G V St M N Y A | 0 | G F M S V W | 0 | Hh K W A V F N S G M | 1 |

### Measured checks and open proof

**Measured, 2026-12-13 UTC.** The probe is `~/.cache/p07i-1213/probe`, a copy of
`~/.cache/p07h-1213/round8` with a new `src/r9.rs`, the nine new modes in
`src/round.rs` and round-9 phrases in `src/main.rs`. It reads the Unicode 17.0.0
files in `probe/ucd/`.

**Public, full files, 2026-12-13 UTC.** Under
`https://www.unicode.org/Public/17.0.0/ucd/`: `UnicodeData.txt`,
`PropList.txt`, `DerivedCoreProperties.txt`, `LineBreak.txt` and
`EastAsianWidth.txt` (copied from RB80's scratch download), and
`auxiliary/GraphemeBreakProperty.txt`, `auxiliary/WordBreakProperty.txt` and
`emoji/emoji-data.txt` (fetched for this round). Each header names version
17.0.0 except `emoji-data.txt`, whose header names version 17.0. The digests
are below.

**Measured.** Rust 1.99.1 built the probe with
`TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo build --release --offline -j 3`.
The reference exits 0 on both candidate rows in about 8 s and prints both
hashes. It fails on the round-8 rows at the first missing round-9 phrase. All
**85** wrong implementations exit 101 at their expected assertion: **76
inherited and 9 new** (`~/.cache/p07i-1213/mutations.tsv`).

| File | SHA-256 |
| --- | --- |
| `probe/src/r9.rs` | `b2db919535de747c8138a8df6176303df07ebb8804ac1bac64520629c9bfef86` |
| `probe/src/main.rs` | `f972ca633c95629d397dd8cbab4a460c1fa6f591a9e6e30a2245032ef2297b9b` |
| `probe/src/round.rs` | `fd2ef6603dddb33f5f5087f0077706608458c1bb4dc850b61866d9185c896993` |
| `probe/src/r8.rs` | `062e8e729c2987ca8137dcad59d40db5348f4d2eac3e8bfdb12585175d91b1bb` |
| `probe/src/wc.rs` | `c20055988a8cc1011d3358cfbb1f3574bfe5c4d3da750967f0fa7fad680a3162` |
| `probe/src/dc.rs` | `d2b9b34d2a685aa5883e21ecb193d764a2d47549ca9b599503144a33179917b9` |
| `probe/draws.tsv` | `ab6bf0ff98be6fcad174bed273aa2b48e41431a83452e760eed073d89cbf9201` |
| `probe/walks.tsv` | `08787f896d64f9727622f8c521dd50bc075c31a5ea1cb752a854083712ce893f` |
| `probe/ucd/UnicodeData.txt` | `2e1efc1dcb59c575eedf5ccae60f95229f706ee6d031835247d843c11d96470c` |
| `probe/ucd/PropList.txt` | `130dcddcaadaf071008bdfce1e7743e04fdfbc910886f017d9f9ac931d8c64dd` |
| `probe/ucd/DerivedCoreProperties.txt` | `24c7fed1195c482faaefd5c1e7eb821c5ee1fb6de07ecdbaa64b56a99da22c08` |
| `probe/ucd/LineBreak.txt` | `e6a18fa91f8f6a6f8e534b1d3f128c21ada45bfe152eb6b1bcc5e15fd8ac92e6` |
| `probe/ucd/EastAsianWidth.txt` | `ea7ce50f3444a050333448dffef1cadd9325af55cbb764b4a2280faf52170a33` |
| `probe/ucd/GraphemeBreakProperty.txt` | `d6b51d1d2ae5c33b451b7ed994b48f1f4dc62b2272a5831e7fd418514a6bae89` |
| `probe/ucd/WordBreakProperty.txt` | `72274cac1e6b919507db35655c3e175aa27274668a1ece95c28d2069f2ad9852` |
| `probe/ucd/emoji-data.txt` | `2cb2bb9455cda83e8481541ecf5b6dfda66a3bb89efa3fa7c5297eccf607b72b` |
| `revise9.py` | `822e70ad4dc4a55ec9a30fa59875dbad732654fa899e235ac72a95e4db5e8eec` |
| `mutations9.py` | `94588a0ac0299ba2245cf2ab9bf137174a860809d6372795399f97899b3b8447` |
| `validate9.py` | `faa23571da31139516fa1a82b25731e6be629ddbb4639b0abe67af805c377487` |
| `tools/replay.py` | `eb3e6516f218bf19f5318222a931825b3aa9108031e8f5541adee4c63f4db7ec` |
| `mutations.tsv` | `84ae5e82fd48ddd122b5447178a270db4a4f0fa1ea388857013679107ccad913` |

**Measured.** In `~/.cache/p07i-1213/validation9`, `xtask joins docs <copy>`
exited 0 with both rows and manifests installed. Only the wordcraft and
designcraft summary lines changed. Both `--gates` checks exited 1 without RB103
and RB104, and exited 0 with two stand-ins holding only the two verdict lines.
The stand-ins were then deleted. `xtask seams` printed 780 verified.

**Unverified.** These are model and paper checks. No app, guest, recorder, host
Review, cache, IME, history command, writer or reopen ran. The 3,336,192-piece
and 569,988-piece sweeps through a real Wasm entry, the 1,620 native role edits,
native authoring of every E4 level, the E5 native guard and the Xh history
walks remain owed. C4's internal stop still waits for `obs.guest_work@1`.

## Round 8 · 2026-12-13 UTC

**DC063 · `620f1a4896557742` · partial+converted.** Only [DC063](designcraft.tsv#L45)
changed in the study copy. Its [two bindings](gates-designcraft.tsv) await RB79 and
RB80. This round answers [RB66](../RB66-tp-review.md) and [RB67](../RB67-tp-review.md).
Both reviews were present before writing. Seven clauses changed: C2, C6, L, D5,
P3, R and Xw. The other 16 clauses are byte-identical to round 7.
[WordCraft companion](../P07-wordcraft-gates/report.md)

### Closures

| Finding | Row change | Wrong implementation in the model (measured) |
| --- | --- | --- |
| RB66 §1 · R approves any consistent choice | R adds one warm copy per native adoption route. After genuine approval of overlap one, the host Review's own Next moves the whole current item to overlap two. Approval one, request, grants, document, native selection and generations stay fixed. Trace and native Conflict are required. | A guard that checks the five live values agree with each other and that the approval's visible text matches. It agrees with the correct guard on all 10 round-7 R trials. It continues on the whole-item switch, because both deletions leave `the the`. The correct guard returns Conflict. |
| RB66 §2 · boundary roles unchecked | D5 adds a separate whole `the the` with (0,3,7) staged. The frozen admission hook inserts `ater` at byte 7. The result must be StaleRevision. A fresh [0,7) dispatch has (true,false) and gives `[]`. | A revalidation that compares evidence bytes only. It refuses D5's word change but continues on `the theater`. |
| RB66 §4 · union of inherited and direct conditions | C6 adds a deep twin with Probe inherited on [4,7) and only Other applied directly by `condition.apply` with `only: true`. The two-condition sequence runs on it. The full positive is required while Other is visible. With both hidden, and with only Probe visible, only `the ` with (true,false) and `[]` is allowed. | A projection that unions the inherited and direct lists, then requires every name hidden. It matches the round-7 two-condition twin and X-Hh. At "show Probe" it exposes the second word. |
| RB66 · L tie rule | L rounds once to the nearest 0.000001 pt with ties to even. The comparator must map 1/128 pt and 3/128 pt to 7812 and 23438 millionths. | Rounding with ties away from zero. It gives 23438 on 3/128 pt but 7813 on 1/128 pt. |
| RB67 · U+200B as a delimiter | C2 adds one rule: run `the`+S+`the the` for all 1,112,064 Unicode 17.0.0 scalar values at the typed boundary. Only White_Space delimits. Xw adds a warm U+3000 → U+200B → U+3000 exchange on 13 bytes. | A checker that also splits at U+200B. It agrees on all 72 round-7 C2 pieces. The sweep fails first at U+200B with `[(6,9,13)]` where `[]` is required. |
| RB67 · P3 fixture | P3 uses whole `the the the`. Each finding gets a fresh resolve. The held old resolve is the second finding's. Each resolve must delete its own range: [3,7) for (0,3,7), [7,11) for (4,7,11). | A resolver that always builds the first finding's fix. It passes on `the the` and returns [3,7) for (4,7,11). |

**Measured.** 1/128 and 3/128 are exact in binary64. Scaled by 10^6 they are
exactly 7812.5 and 23437.5, so each is a true tie. Rust's `round_ties_even`
gives 7812 and 23438. `round` gives 7813 and 23438.

### Hard counterexample · the whole-item switch at the pin

**Source.** At `plugins-designcraft@3352c3c78dcb` every command enters
`Engine::execute` at `crates/engine/src/lib.rs:813`, a generic dispatch with
parameters. The native spelling commands start at
`crates/engine/src/cmd/spelling.rs:13`. They hold no plugin finding or approval.
The plugin-finding Review is host code in the kit, and the clean kit
`plugins-craft-extensions@7c9c70be34e1` has only `ext-core` and `ext-store`.

**Paper.** The switch uses the host Review's own Next, as in C5. The runner holds
the post-approval pause before `Engine::execute`. Approval one is genuine, so
nothing is forged. [RN2 closure 22](../RN2-runner-contract.md) is Blocked:
DesignCraft's dispatch takes command parameters, not the full live approval
tuple. The row credits only the trace Conflict now. Native credit for the
whole-item switch waits for `obs.handoff@1` at readmission.

### Fixture sources

**Source.** At `plugins-designcraft@3352c3c78dcb`, `condition.apply` with
`only: true` starts from an empty list and writes `f.over.conditions`
(`crates/engine/src/cmd/conditions.rs:80–111`). The resolver replaces a supplied
vector (`crates/doc/src/attrs.rs:92–95`, `attrs/char_attrs.rs:174–175`,
`styles.rs:905–929`). `conditions_hide` hides only when every named condition
is hidden (`crates/doc/src/lib.rs:260–264`). The composed `Line` holds `f64`
baselines and extents (`crates/compose/src/lib.rs:229–235`), so L needs the tie
rule.

### Warm coverage limits (RB67)

**Paper.** L, D1 and X still freeze frame geometry and wrap neighbours. A layout
cache that omits either can pass. Those edits earn no walk credit, as the row's
X clause states. No warm occurrence edits two omission gaps. Character-style
definitions other than the C6 conditions are not edited warm. These are named
limits, not closures.

### Prior closures

All 68 round-7 wrong implementations still fail on the new row at their recorded
assertions. They cover RB11–RB16, RB25–RB26, RB37–RB38, RB58 and the inherited
classes listed in round 7. The RB59 recomputations are unchanged: C1, C3–C5, the
controls and the seed records are byte-identical, and C2 only gains the sweep.

| Review | Still decided by |
| --- | --- |
| RB58 §1 | C1's 31-byte paragraph, unchanged. |
| RB58 §2 | R's candidate, diff and draft substitutions, unchanged. The whole-item switch is added. |
| RB58 §3–§4 | C6's two-condition twin and warm base-language edit, unchanged. The direct-Other twin is added. |
| RB59 | C1–C5, Xw and the H/X records. |

### X67 amendments (1)–(18)

| Amendment | This row |
| --- | --- |
| (1)–(4), (6)–(8), (12) | X is unchanged, including the W/S/G/M/A forks. |
| (5), (9)–(11), (13)–(14) | Xw keeps the 1–4 byte moves and both mask sets. The U+200B exchange is a fixed equal-length step with a return. |
| (15) and (17) | The named producers and stored outputs are unchanged. |
| (16) | D2 still binds each reader-consumed field. |
| (18) | L now names its rounding rule and has a tie-forcing sample on each side: 7812.5 rounds down and 23437.5 rounds up. |

### MX1 coverage

| [Class](../MX1-finding-classes.md#findings-by-class) | Observation or limit |
| --- | --- |
| 1 · Known fixtures | Eight post-freeze H/X draws. A finite fixed family can still be recognized. |
| 2 · Omitted key input | C6 edits the base language and replaces a condition list. Frame geometry and wrap neighbours stay frozen and uncredited. |
| 3 · Partial refresh | Xw checks both ends of each moved hit. No warm occurrence edits two omission gaps. |
| 4 · Restored counter | X forks W/S/G/M/A, unchanged. |
| 5 · Poisoned draft | R's draft-only and whole-item trials stop before publication. |
| 6 · Damaged cached return | O/R check all raw fields. D3 retries after a partial compose. |
| 7 · Blind edit | Each new edit changes an exact tuple, role or visibility. |
| 8 · Rounding grid | L's 1/128 and 3/128 pt ties. |
| 9 · Tolerance | L compares integer millionths exactly after one rounding. |
| 10 · Missing boundary | C2 now covers every scalar. D5 changes a boundary role outside the evidence. |
| 11 · Logger for consumption | R requires observed operands. Whole-item native credit waits for RN2 closure 22. |
| 12 · Guard skips value | R adds the coherent whole-item switch. D5 adds the role-only change. |
| 13 · Route or reopen source | Desktop and headless as declared. D2 fresh reopen. |
| 14 · Unchecked field | O fixes all finding fields. P3 fixes which finding each resolve serves. |
| 15 · Undeclared operation | `document.read` for check and resolve, `document.propose` for the reviewed deletion. Fixture edits are native. |
| 16 · Oracle outside row | All new expectations are inline. |
| 17 · Joint replay | The probe replays the eight recorded draws. |
| 18 · Ambiguous semantics | C2 states the delimiter rule. L states the tie rule. P3 names its finding. |
| 19 · Indistinguishable algorithms | The six closures above each separate a named wrong implementation. |

### Measured checks and open proof

**Measured.** The probe, toolchain, flags and 76-mode result are those in the
[WordCraft Round 8 section](../P07-wordcraft-gates/report.md). The reference
passed on the candidate rows in 19 s and checked this row's grammar, phrases
and hash.

| Eight-draw model | Admission comparisons | Edit, Undo and alternate deliveries | Forks | Reverse deliveries | Extra Xw moves |
| --- | ---: | ---: | ---: | ---: | ---: |
| DesignCraft checker and Review | 1,866,240 | 320 | 80 | 160 | 2,560 |
| DesignCraft isolated layout model | 96 | 48 | 16 | 16 | 0 |

The draw inputs and orders are the round-7 records (seeds 712130–712137), listed
in the Round 7 section below. The DC before/after counter pairs total 160.

**Measured.** The same scratch validation installed both rows. `joins docs`
exited 0 with only the wordcraft and designcraft lines changed. `--hash` gives
the hash above. Both `--gates` checks exited 1 without RB79 and RB80 and 0 with
two stand-ins, then deleted. `xtask seams` printed 780 verified.

**Unverified.** No app, guest, recorder, host Review, layout cache, writer or
reopen ran. The whole-item native guard, the boundary-role refusal, the
direct-Other projection, the tie rule in the live comparator and the sweep
through a real Wasm entry remain owed. DC authored groups and the v6 positive
remain open.

## Round 7 · 2026-12-13 UTC

**DC063 · `eba7e47cf1788fcf` · partial+converted.** The proposal contains only
[DC063](designcraft.tsv#L2). Its [two bindings](gates-designcraft.tsv) await RB66
and RB67. Scratch checks distinguish RB58's passing wrong implementations.
[WordCraft companion](../P07-wordcraft-gates/report.md)

### DesignCraft source and C6

**Source.** On `plugins-designcraft@3352c3c78dcb`, `text.insert` registers at
`crates/engine/src/cmd/text.rs:99`. The text parameter converts CR, CRLF and
vertical tab at `crates/engine/src/cmd.rs:303–313`. C1 contains none. Calling
the command directly with `raw: true` and tracking off bypasses the preferences
for smart quotes and autocorrect. In a plain frame the literal goes through
`crates/engine/src/cmd/text/edit.rs:14–30,65–85,105–115` to `Story::replace`
and `Story::insert_with_raw` at `crates/doc/src/story.rs:428–431,441–486,548–553`.
These write the same UTF-8 string by `insert_str`. The direct command has no
preedit. `crates/doc/src/lib.rs:270–309` checks visible spans, then appends the
actual story slices. A fully composed, included story can supply the 31 bytes on
desktop and headless. Actual checker dispatch is owed.

**Source and measured model.** On the second warm Hh twin, both conditions
come from the base character style on [4,7). `conditions_hide` requires every
named condition to exist and be hidden at `crates/doc/src/lib.rs:260–273`.
`condition.options` changes visibility at
`crates/engine/src/cmd/conditions.rs:41–65`. Keep source bytes, style definitions,
StoryId and Story::rev fixed. The visibility sequence is (visible,visible),
(hidden,visible), (hidden,hidden), (visible,hidden), (visible,visible),
with an unchanged hit after prime. The three states containing a visible
condition dispatch the full piece with flags (true,true) and `[(0,3,7)]`.
Both hidden dispatches `the ` with flags (true,false) and `[]`. Hiding on any
hidden condition fails at the first mixed state and again at the second.

On the warm deep French copy, `style.paragraph.edit` changes only
`ProbeParaBase.chars.language` to de-DE and restores fr-FR. It parses and
merges those characters at `crates/engine/src/cmd/style/paragraph.rs:656–669,713–715`.
Keep the same occurrence, assigned style, intervening style, runs, text and
scope. Prime, hit, edit and restore dispatch respectively fr-FR, fr-FR, de-DE
and fr-FR over [0,7), with flags (true,true) and `[(0,3,7)]` each time.
A cache keyed by paragraph style ID returns fr-FR after the edit. The control
covers this fixed base-language change and its inverse.
[RB58 §3 and §4](../RB58-tp-review.md#3-two-fixed-controls-for-resolved-styles)

**Paper workflow.** A user checks the visible story, reviews one proposed
deletion and accepts it against the exact live draft. `TextChecker::check`
and `TextChecker::resolve` use `document.read`. Adoption of the offered
`text::ReplaceRange` uses `document.propose`. The app keeps authority for
native compose, commit, Undo and Save. An idle guest leaves source, layout,
history and native artifacts without a plugin deletion. Desktop and headless
must each exercise the native guard. D2 uses
`designcraft_render::Renderer::render_page` for the 320 px long-edge preview
control and independently parses the closed native ZIP. The pin's v5 ceiling
and absent durable authored-group proof still block full qualification.
[SDK example](../../../sdk-examples.md#L432) · [Document API](../../../document-api.md#L697)

### RB58 shared controls

**Measured.** C1 verifies the exact native source and whole [0,31) dispatch of
`𐐀 𐐀 ٣² ٣² 𐐀a 𐐀A` with both flags true. The frozen checker returns exactly
`[(10,14,19),(20,25,31)]`, with every O field at raw return and in Review
before sorting. The first two tokens are each one U+10400 scalar. The middle
tokens use U+0663 and U+00B2. The last two tokens differ only in the ASCII
letter's case. [RB58 §1](../RB58-tp-review.md#1-both-rows--c1-misses-two-unicode-distinctions)

| Wrong checker | Difference in the 31-byte input |
| --- | --- |
| Counts UTF-16 units for the minimum | Adds `(0,4,9)`, a deletion after one scalar. |
| Uses alphabetic or ASCII-digit eligibility | Drops `(10,14,19)`, the repeated non-ASCII numeric token. |
| Limits alphanumerics to the BMP | Drops `(20,25,31)`, the two-scalar token starting with U+10400. |

**Measured guard model.** R starts from one authentic two-hit reply for
`the the the`. The two deletions have the same visible result and distinct
source spans [3,7) and [7,11). It keeps the four display substitutions, the
live choice and mark switches and the unchanged success. After genuine approval,
two further warm copies change only the live candidate or only the live diff.
Each adoption route also receives overlap two's valid draft at the last native
draft validation input. The displayed values and approval stay on overlap one
in the draft trial. Each change independently rejects under the trace verifier
and at the real native guard on adoption routes. S requires no publication.
In the model each wrong guard passes the former R cases and fails its new case.
[RB58 §2](../RB58-tp-review.md#2-both-rows--r-can-miss-a-changed-value-after-approval)

| Wrong guard | First failing trial in the model |
| --- | --- |
| Uses the candidate recorded at display | Live candidate alone changes after approval. |
| Uses the diff recorded at display | Live diff alone changes after approval. |
| Checks approval and omits final draft comparison | Valid second draft alone replaces the first. |

**Paper.** The route and operand checks require `obs.route_trace@1`,
`obs.handoff@1` and `obs.first_delivery@1`. Refusal and publication use
`obs.native_state@1`. Save and actual reopen use `obs.file_fields@1`,
with an empty runner-owned profile and state directory on each fresh reader.
The case binds the separately reviewed recorder and seam bytes. C4 retains
its exact six replies, append positions and no-partial-result checks. The
model detects the late 130th attempt. Live early-stop credit depends on
`obs.guest_work@1` for Wasm. The native guest still has no private stop proof.
[RN1](../RN1-runner-observables.md) · [RN1r §4 and §6](../RN1r-review.md#4-the-two-unprovable-findings)

### X67 and earlier reviews

| X67 amendments | Application in this row |
| --- | --- |
| (1)–(4), (6)–(8), (12) | X admits only distinguishing edit steps over a closed input list. On each sink restore the starting inputs, compare first delivery, require its own unchanged hit, and keep edits in drawn order. Replay recorded values and observed hashes over eight independently admitted draws. Fork through Undo and the distinct alternate. The last class has a third value. Return in reverse order and skip a restored class. |
| (5), (9)–(11), (13)–(14) | Xw checks both signs of each 1–4 byte displacement about the 8-byte omitted span. Both downstream endpoints and the invariant upstream hit must agree. The fixed endpoints are 4 and 12 bytes. The two sets of five states cover every pair of other classes. C1/C4/C6/R supply separate fixed boundary tests. Three-class and adjacency faults remain outside walk credit. Text uses exact byte and tuple equality. Continuous values and geometric bands are outside this row's credited inputs. |
| (15) and (17) | The writer's named producer and stored output comparisons are given above. Texture padding, tile seams, conversion rounding and delivered video frames have no text-route credit. |
| (16) | The writer binds the typed reader profile from actual writer input to independently parsed closed bytes and fresh native reader state. Challenge each consumed field with the other observations held. |

C1–C5, the original French and exclusion controls, the Xw tab exchange and
the two seed records independently recomputed by RB59 retain their expected
results. H and X retain all eight recorded draw inputs and orders below.
The C6 base-language change is a separate fixed witness. A warm hit credits
only the observed stage. [RB59](../RB59-tp-review.md) · [X67 (1)–(17)](../../README.md)

| Review | Retained discriminator |
| --- | --- |
| [RB11](../RB11-p07-review.md) and [RB12](../RB12-p07-review.md) | C1–C5 retain Unicode, separator, size and order cases. H retains shifted bytes and logical RTL adoption. O/S require the full typed result and unchanged native state on refusal. P2/P3 retain actual retired replies and lazy resolution. |
| [RB13](../RB13-tp-review.md) and [RB14](../RB14-tp-review.md) | The native history and save cases still inspect tracked source and exact closed bytes. R and P2 keep the attempt, request, stage and approval challenges. DesignCraft D3 retains the partial-compose injected fault and same-session retry. |
| [RB15](../RB15-tp-review.md) and [RB16](../RB16-tp-review.md) | O/H retain the tracked omission and IME controls. X checks role, flags and native layout or adoption across Undo and an alternate. C1/C3/C4 and H retain prior-fold, flags, preflight and simple-fold controls. Xw distinguishes equal-length separator edits. |
| [RB25](../RB25-tp-review.md) and [RB26](../RB26-tp-review.md) | Inherited proof properties, tracked offsets and counter forks remain bound. C4 retains the multi-chain 779-byte limits. Xw checks first mapped endpoints and exact separators in both directions. R keeps independent verifier and live-guard outcomes. |
| [RB35](../RB35-vc-review.md) and [RB36](../RB36-vc-review.md) | Their VC010 findings are outside these two rows. Xw retains both directions and return paths. The writer retains independent file custody and decoded comparisons for this text route. |
| [RB37](../RB37-tp-review.md) and [RB38](../RB38-tp-review.md) | The native style chains, counter and coordinate controls, mixed-token C1 witness, Xw tab exchange and live choice and mark substitutions all remain. C4 keeps the exact page-six stop requirement with the runtime observation deferred to the named seam. |

### MX1 coverage

| [Class](../MX1-finding-classes.md#findings-by-class) | Observation or limit |
| --- | --- |
| 1 · Known fixtures | H/X use eight post-freeze draws. A finite fixture family can still be recognized. |
| 2 · Omitted key input | C6 edits the paragraph base language on the same warm occurrence. X/Xw bind exact consumed inputs and compare the edited results. |
| 3 · Partial refresh or skipped direction | Xw checks both ends of each moved hit and the unchanged upstream hit on every forward and return step. |
| 4 · Restored counter | X forks every class advancing Story::rev, then the drawn last class when separate. |
| 5 · Merged history or poisoned draft | D3/D4 checks native history. R checks that a wrong final draft stops before publication. |
| 6 · Damaged cached return hidden downstream | O/R check all raw fields. X links the warm producer bytes to the actual consumer. |
| 7 · Blind edit | X admits only changes that alter an exact observation. C6 changes the dispatched language even when the findings agree. |
| 8 · Inputs on a rounding grid | Xw uses exact integer byte displacements. There is no continuous input grid in this row. |
| 9 · Arithmetic tolerance | O uses exact offsets. D2 uses exact decoded raster channels in the stated profile. |
| 10 · Missing boundary | C1 separates scalar length and eligibility. C2/C3 exercise separators and endpoint flags. C4 checks both sides of the finding limit. |
| 11 · Logger substitutes for actual consumption | R requires observed operands at both ends. C4 names obs.guest_work@1 for the private stop. |
| 12 · Guard skips identity or value | R changes one live operand at a time. D5, P2 and P3 keep source, request and generation challenges. |
| 13 · Wrong route or reopen source | Check DesignCraft desktop and headless as declared. D2 reopens the actual closed bytes in empty fresh profiles. |
| 14 · Unchecked file or canonical field | O fixes all finding fields. D2 binds and mutates each reader-consumed field. |
| 15 · Undeclared operation | Check and resolve use document.read. Reviewed ReplaceRange uses document.propose. Fixture setup and file actions are native. |
| 16 · Oracle outside reviewed row | O/S/R, C1–C6, H, Xw and X remain inline in the hashed row. |
| 17 · Missing joint replay | The Rust probe replays eight exact recorded value sets and orders. R and X require the runner to record its own values and consumed bytes. |
| 18 · Ambiguous semantics | O names logical UTF-8 byte offsets and resolved roles. C1 and C6 explicitly fix the applicable flags and returned fields. |
| 19 · Indistinguishable algorithms | C1, C6 and R separate the new checkers, style rules and guard shortcuts with fixed witnesses. |

### Measured checks and open proof

The row has 20 fixed cases, two held clauses and a final null.
Rust 1.99.1, Unicode 17.0.0, ran the reference under
`~/.cache/p07g-1213/round7` with `cargo run --offline -j 3` and the candidate
work directory as its argument. Both the target directory and TMPDIR were
under `~/.cache/p07g-1213`. The original copied probe in the `probe`
subdirectory is byte-identical to its source. All **68** mutations
failed at the expected assertion, **58 inherited and 10 new** across the pair.
The assertion and exit-code table is in `~/.cache/p07g-1213/mutations.tsv`.
The unchanged RB59 probe also replayed with output identical to its recorded
output. The model read the proposed rows and checked their grammar, bound
fixtures and hashes. It exercised eight recorded draws per row. The complete
recorded values and orders are below.

| Eight-draw model | Admission comparisons | Edit, Undo and alternate deliveries | Forks | Reverse deliveries | Extra Xw moves |
| --- | ---: | ---: | ---: | ---: | ---: |
| DesignCraft checker and Review | 1,866,240 | 320 | 80 | 160 | 2,560 |
| DesignCraft isolated layout model | 96 | 48 | 16 | 16 | 0 |

In the scratch copies, `xtask joins docs <copy>` exited 0 after installing
both rows and their manifests. Only the wordcraft and designcraft summary lines
changed. The independent FNV calculation and `--hash` agree on the hash above.
Both `--gates` checks exited 1 without RB66 and RB67 and exited 0 when two
scratch stand-ins supplied the exact acceptance hashes. They were then removed.
`xtask seams` verified all 780 symbols. The 2 bindings above still need
the named independent reviews.

**Unverified.** The runs exercised the frozen rules and scratch models.
DesignCraft native composition, adoption, writer and reopen remain owed.
The authored group and opaque v6 positive also remain open. The observable hooks, real cache receipts, fresh native reader state,
actual 31-byte adapter dispatch and Wasm stopping point remain unverified in an app.

## Round 5 · 2026-12-13 UTC

**DC063 · `53896155a8ad1fa6` · partial+converted.** The scratch model separates
the faults in [RB37](../RB37-tp-review.md) and [RB38](../RB38-tp-review.md).
The pin can supply the new style and edit inputs. It cannot yet pass the full
authored-group and v6 requirements. The [proposed row](designcraft.tsv#L45)
has 20 cases and two held clauses. Its [two bindings](gates-designcraft.tsv)
await RB58 and RB59. [WordCraft companion](../P07-wordcraft-gates/report.md)

### RB37 decisions

| Finding | Deciding observation |
| --- | --- |
| F2 · run overrides alone, or only the assigned paragraph style and its parent | O starts with character defaults, then applies the paragraph chain, paragraph overrides, character chain and run overrides. C6 gives ProbeParaBase the literal locale fr-FR at depths one and two above ProbePara. Both dispatch fr-FR over [0,7) with only (0,3,7). Three additional copies dispatch de-DE, fr-FR and en-US as the next layers take precedence. |
| F2 · hidden conditions read only from the run | X-Hh seeds a direct condition before priming. C6 puts the sole condition on the grandparent of the character style on [4,7). Toggle only visibility. The warm full hit must become just “the ” with (true,false) and [] and then return. StoryId and Story::rev stay equal. This requires no style editor UI. |
| Q3 · under-fork or key by story and restored counter | X captures StoryId and Story::rev on both sides of all ten first edits. W, S and M add 2. G and A add 1. N, Hh, K, F and V add 0. Require all five forks, restored baseline and the same edited counter on the alternate. An unexpected move or missing third value fails. Draw a’s G must dispatch fr-FR then de-DE around Undo. D1 and X-A still require F2 at 16 versus 12 source bytes on the fixed plates. |
| F1, Q1 and Q2 · WordCraft proofing, prior Delete and style dependency | The companion’s C6, H and X-St cover these. Here C6 exercises both grandparent chains. I and H keep the DesignCraft IME controls. No WordCraft table or noProof command is assumed. |

**Pinned paths.** At `plugins-designcraft@3352c3c78dcb`, see
`crates/doc/src/styles.rs:19–44,861–929` and `crates/doc/src/attrs/char_attrs.rs:171–177`.
`crates/doc/src/attrs/language.rs:37–60,110–124` maps the name French to `fr`
and the literal locale `fr-FR` to `fr-FR`. Use the latter. Visibility uses
`crates/doc/src/lib.rs:260–273` and `crates/compose/src/lib.rs:1879–1882`.
`crates/engine/src/cmd/conditions.rs:41–65,79–111` separates a visibility edit
from direct condition application. `crates/engine/src/cmd/text.rs:163–196`
replaces a range through `crates/doc/src/story.rs:486,545–552`.
Nonempty formatting at `story.rs:569–586` covers G and A through
`crates/engine/src/cmd/text/format.rs:402–431` and `cmd/changes.rs:11–31`.
`cmd/edit.rs:276–293` restores the document and advances the session revision.

**Writer and reader.** D2 and R bind each field before and after native load
normalization, including format version, complete document, assets, proxies
and preview. The P4 icon’s SHA-256 is
`20c158c3f7180ffc84eb31bdf8c2655bc68ac6c07fc4dd5f7e9f5792987a8c31`
at the row’s path. `crates/engine/src/cmd/file/bytes.rs:75–88,115` names the
page 1 preview renderer and 320 px long edge. `crates/format/src/lib.rs:36–60,89–129`
compacts assets and reconstructs the typed document.

`Cargo.lock:1282–1284` pins `craft-libs@586aec6c0f36`. Its
`crates/designcraft-format/src/lib.rs:16–33,47–52,104–117` sets a maximum of 5
and infers the saved version. `crates/document-bundle/src/lib.rs:206–222,234–276`
reads the version before the document. Forcing 6 must yield `TooNew(6)`.
For a current writer witness use `fileInfo.description` at
`crates/doc/src/lib.rs:990–996` and `crates/doc/src/file_info.rs:9–21` on the app pin.
The L0 opaque v6 repeat remains mandatory. The description proves only its own
round trip. `crates/doc/src/attrs/enums.rs:89–97` and
`crates/engine/src/cmd/changes.rs:125–139` store and report mark kinds and ranges.
The adapter must still supply a durable author and group. A union of runs cannot
satisfy D1 or D2 by itself.

### RB38 decisions

| Finding | Deciding observation |
| --- | --- |
| §1 · all letters or all digits | C1 checks all 21 UTF-8 bytes of `B2 b2 éT ét a_b a_b` with both flags true on every checker route. The exact raw and Review lists are [(0,2,5),(6,9,13)] with all O fields. This checker drops the first hit. |
| §1 · fold only the ASCII prefix | The same input uses U+00E9 before T. This checker drops the second hit. |
| §1 · accept underscore | The same input produces an extra (14,17,21) under the identifier predicate. |
| §2 · normalize tabs and remember only their presence | Xw warms the full 11-byte occurrence, witnesses the unchanged hit and exchanges [3,8) in one replacement each way. Same authority, instance, occurrence and flags. At the first deliveries the single triple goes (4,7,11) → (0,3,7) → (4,7,11). A stale middle fix would delete the tab at byte 7. |
| §2 · claim a private hit on equal bytes | X binds observed lookup, fill, predecessor, sink, complete consumed inputs and exact producer and consumer results. Recompute SHA-256 independently. R still requires fresh dispatch and binding. A runner hit credits only the observed stage. |
| §3 · ignore the selected finding | R approves overlap one, pauses, then switches only the live choice to overlap two within that reply. Native text selection is unchanged. Require trace Conflict and a separate live acceptance Conflict under S before publication. |
| §3 · trust the mark snapshot at display | R starts from the same genuine approval and changes only the live mark at the pause. Capture the initial values, changed values and guard reads. Require the same two refusals. Retain the four display substitutions and unchanged success. Native adoption checks run on the editor’s desktop and headless routes. |
| §3 · trust graph parents alone or confuse trace and live refusal | R retains the attempt-only substitution and actual captures. P2 separates two requests within an attempt. P3 delays real resolves across each generation change. The verifier cannot suppress the live guard challenge. |
| Earlier failures and C4 observation limit | C4 retains six pages. Require cold scans and independent attempt traces. Page 4 ends at (768,770,773). Pages 5 and 6 refuse at (774,776,779) and (771,773,776) respectively. An attempted 130th on page 6 fails even if the reply is TooLarge. C1–C5, H, X and the native history and writer checks retain the earlier discriminators. |

### Walk and comparison limits

[X67](../../README.md) (1–4, 6–8, 12) uses X’s full product admission, per-sink
restore, first delivery, observed hit, kept edits, Undo, distinct alternate and
reverse return. Skip restored classes. Replay values and bytes from the receipts.
The [eight recorded feasibility draws](#eight-recorded-feasibility-draws) below
remain the witnesses for this round. All fixed additions run independently of
those draws. At qualification draw eight fresh records after freeze and require
all eight to pass.

For (5, 9–11, 13–14) Xw moves the hidden gap from 8 bytes by each signed
distance of 1 through 4 bytes. Check every endpoint of both downstream hits
and the invariant upstream hits. Two sets of five masks cover all bit pairs.
Any two distinct class indices differ in at least one base-4 digit. In that
set, 0000 gives 00. Clearing just one of their two group bits gives 01 or 10.
Clearing another group gives 11. The original baseline also runs separately.
The credited interval is 4–12 bytes. X excludes edit adjacency and interactions
requiring three classes. No geometric walk or continuous signal range is claimed.
The checker uses discrete equality. L compares integers after rounding once to 0.000001 pt.
D2 names the producer for each raster comparison and binds every field
consumed on reimport. An error below comparison resolution earns no coverage.

### MX1 coverage for this round

| [Failure class](../MX1-finding-classes.md#findings-by-class) | Decision in the row |
| --- | --- |
| 1 · known inputs | H/X draw after freeze. Finite witnesses still allow recognition. |
| 2 · omitted dependency | C6, X and Xw separate style inheritance, raw separators and mapped offsets. X binds exact consumed inputs. |
| 3 · partial refresh or skipped direction | Xw checks both hits on each side and every outward and return step. |
| 4 · restored counter | X requires before and after counters for all ten classes. It checks five distinct forks per plate. |
| 5 · collapsed history or poisoned draft | D4 checks both stacks. D3 retries each branch warm after a returned error. |
| 6 · damaged hit hidden by final output | O/R compare the complete raw reply. X checks the producer return against actual consumption. |
| 7 · blind edit | X requires a changed semantic observation. G changes the role at dispatch. M moves mapped marks. |
| 8 · inputs already rounded | Xw uses integer byte steps. No continuous input grid is claimed. |
| 9 · arithmetic tolerance | O compares exact tuples. L compares integers after rounding once to 0.000001 pt. |
| 10 · boundary omitted | C1–C5 and Xw cover both flags, scalar count, separators, page limits and gap endpoints. |
| 11 · logger substitutes for use | R observes both ends. C4 adds the decision point. X requires observed reuse. |
| 12 · guard skips a field | R isolates display and post-approval changes. D5 and P2/P3 challenge evidence, requests and generations. |
| 13 · wrong route or source | H/X bind every sink. D2 uses actual closed bytes and fresh readers. |
| 14 · unchecked fields | O fixes every diagnostic field. D2 and R bind reader fields and challenge them separately. |
| 15 · undeclared operation | Check and resolve use document.read. Reviewed ReplaceRange uses document.propose. Native fixture and file actions remain host operations. |
| 16 · external oracle | O/S/R, H, Xw, X and all fixed cases live in the hashed row. |
| 17 · missing joint witness | The probe replays all eight complete value sets and orders against the report tables. |
| 18 · ambiguous semantics | O states layer order, logical UTF-8 byte ranges, omissions and flags. C6 fixes actual roles and dispatch. |
| 19 · indistinguishable algorithms | C1, C4, C6, R and Xw force the divergent observations above. |

### Measured checks and open proof

On 2026-12-13 UTC the dependency-free Rust 1.99.1 probe under
`$HOME/.cache/p07f-1213/probe` ran with Unicode 17.0.0. From that directory use
`cargo run --offline -j 3 -- <absolute-plan-work-path>`. Add `--list` after the
path for the mode names or append one mode to run its fault. The reference exited
0. All 58 modes exited 101 on a failed assertion. The sibling `mutations.tsv`
records the mode, status and discriminator. `--bin tables` cross-checks the
records in both reports. The same joint run underlies both reports.

The probe uses extracts of the pinned style-chain and resolution functions with
reduced document types and field overlays. It also exercises the pinned version
comparison with scalar inputs. Other observations are models. They include
21 separator and flag states, 16 dense moves per context, 65 trace and display
challenges and 12 example reader-field substitutions. The graph model is linear.
The byte counts and transitions below refer to model fixtures, before any
installed runs.

| Model over eight draws | Admission comparisons | Edit, Undo and alternate deliveries | Forks | Reverse deliveries | Additional Xw moves |
| --- | ---: | ---: | ---: | ---: | ---: |
| DesignCraft, both plates | 1,866,240 | 320 | 80 | 160 | 2,560 |
| L, A only | 96 | 48 | 16 | 16 | 0 |

The model recorded 160 before and after counter pairs across the ten classes,
two plates and eight draws. The 80 forks include all five advancing classes.

**Scratch validation.** `xtask joins docs --hash designcraft DC063 <copy>` printed
`53896155a8ad1fa6`. FNV-1a on the row agreed. Only DC063 changed among 100 study rows.
Its 59,411 UTF-8 bytes exclude the newline. With this row alone installed in
a copy, joins exited 0. Only the designcraft report line changed, with
`missing_operations` 56 → 57. The seam check reported 780 verified.
`--gates designcraft` exited 1 with four missing-review diagnostics and 0 with
two temporary accepting format controls. Both were deleted. The proposed
manifest names `RB58-tp-review.md` and `RB59-tp-review.md`. Neither verdict
is supplied here.

**Unverified.** No installed guest, app, warm cache, native guard or IME session
ran. The runtime attempt trace, branching receipts, shipping hook parity, actual
history, writer, reader and raster comparisons remain owed. Native composition, the returned-fault hook, authored grouping, opaque v6 retention, moved cells and full pair approval stay open.

## Round 4 · 2026-12-13 UTC

**Paper proposal.** DC063 `dd7976186d0733fb` adds the RB25 and RB26 discriminators and
keeps the previously closed tests inline. The gate manifest names `RB37-tp-review.md`
and `RB38-tp-review.md`. [Converted row](designcraft.tsv) · [Gate manifest](gates-designcraft.tsv) · [Companion](../P07-wordcraft-gates/report.md#round-5--2026-12-13-utc)

### RB25 and RB26

| Finding | Deciding clause and observation |
| --- | --- |
| RB25 F1 · IME-visible range omits tracked deletions | The WordCraft pin exposes the offset split targeted by RB25. The DesignCraft pin’s `ime_text_context` reads `story.text` and stored selection offsets. I and H retain the DesignCraft deferral, guard and cancel/commit controls. |
| RB25 F2 · stale WordCraft style-resolved proof properties | X-St in the WordCraft companion varies the native style definition. DesignCraft N uses a scoped opt-out and Hh a native visibility-only condition edit. Native style-definition changes remain outside the DesignCraft walk’s credit. |
| RB25 F3 · reuse language roles at the restored story counter | X requires an immediate Undo and second edit for every class that advances `Story::rev`. This covers W, S, G, M and A on both check-and-Review routes and both plates. G’s first fr-FR or de-DE dispatch has the same bytes and hit as the alternate. The delivered role over `[4,7)` must be the alternate. Capture the actual story ID and counters, including their equality after the two different edits. D1 and X-A independently observe both F2 source offsets on a successful fork. D3 tests failed-draft retry separately. |
| RB26 §1 · eligible-word preflight, per-chain cap and width ordering | C4 adds three 779-byte pages. All have 132 eligible words. `is is to of` succeeds with 127 prefix tuples and then `(768,770,773)` last. The preflight wrongly refuses it and a width sort puts its last tuple first. `is is to to` and `is is is is` would emit 129 and 130 tuples across chains. Both must return `TooLarge` at the attempted 129th tuple, with no partial output. The raw reply is checked before any host cap or sort. |
| RB26 §1 · eligibility checked only at the ends of a token | C1 gives `[]` for `a-b a-b`. The endpoint-only predicate gives `(0,3,7)`. |
| RB26 §2 · separator cache keyed per authority by length, flags and merged space class | Xw swaps U+00A0 and U+202F in the same 18-byte occurrence, with the same flags, authority and instance. The warmed `(7,10,14)` must move to `(8,11,15)` and back. The stale middle triple would delete `e th`. Both of its endpoints are legal caret stops. Three other pairs test 1- and 2-byte changes in both directions. |
| RB26 §2 · single endpoint, partial mapped refresh and reverse edits | Xw changes one boundary flag at a time with unchanged guest text. Its dense M control moves both downstream hits by each of −3, −2, −1, +1, +2 and +3 bytes, then back, with two unchanged hits upstream. Every hidden edit waits for explicit refresh. X returns classes in reverse drawn order through inverse edits and compares each first delivery. |
| RB26 §3 · native guard trusts displayed candidate or mark | R changes each displayed value by itself. In each negative the matching reply, other displayed fields, draft and approval stay genuine. Both trace and native guard must give `Conflict` before any publication under S. The combined and diff-only controls also run. The two visible final reading streams would agree, so the evidence includes actual spans and identities. |
| RB26 §3 · private memo hit claimed from equal captures | X requires independent lookup, fill and consumption evidence for credit. It binds actual predecessor, sink, input and consumed result digests. The raw O comparison catches the named stale memo even when its hit is unobservable. A runner-owned observed cache can prove its own reuse. Private production memo credit needs a trusted observation point, the X68 runner work. |

[RB25](../RB25-tp-review.md) · [RB26](../RB26-tp-review.md)

**Source.** DesignCraft `3352c3c78dcb`, `crates/engine/src/tooling.rs:649–674`
exposes stored text and offsets to this IME context. `crates/engine/src/cmd/edit.rs:276–293`
restores the document snapshot on Undo even as it bumps the session revision.
`crates/doc/src/story.rs:423–429,486,507–552,569–586` advances the story counter
on insert, delete and character formatting. The replacements have the same
counter delta in both branches. The row requires the observed equality and
records the native delta rather than assuming every edit adds one.
`crates/engine/src/cmd/text/format.rs:405–430` formats the selected run range.
The native language resolver accepts locale code spellings in
`crates/doc/src/attrs/language.rs:13–16,37–38`. The visibility-only
`condition.options` path edits the condition at
`crates/engine/src/cmd/conditions.rs:41–65`. N, K, F and V vary scope inputs
on the supplied fixtures. `crates/engine/src/cmd/changes.rs:48–73,152–168`
rejects the marked group via the target story for A’s return, preserving the
separate footer. The pinned layout cache’s wider signature is in
`crates/compose/src/cache.rs:554–594`. The counter-only cache is the probe mutant.

**Paper route.** `TextChecker::check` and `TextChecker::resolve` use
`document.read`, followed by `text::ReplaceRange` with `document.propose`.
The tracked variant uses `mark_deleted_reporting` at
`crates/engine/src/cmd/changes.rs:11–31`. `TextLayoutRead` with `document.read`
observes the consumed native layout over the admitted window. The no-op leaves
Review empty and the story and its saved layout without a new redline.
[SDK text checker](../../../sdk.md#L2198) · [Document layout and checker projection](../../../document-api.md#L1611)

### RB11–RB16 recheck

| Earlier findings | Deciding row text |
| --- | --- |
| RB11 F1–F3, F6 and RB12 §1–3 | C1 separates 2 scalars, numeric tokens, multibyte singletons and combining marks. C2 forces each outer whitespace edge with U+0020 as the sole join. C3 has padded positives with both flags clear. C4 exercises the 128th and attempted 129th tuple and forbids partial output. |
| RB11 F4–F5 and RB13 F1 | D1/D2 observes native deletion and retained bytes independently of Review and reads the closed archive in two fresh process routes. D4 observes the real typing state and both stacks through Undo, Redo and another Undo at a controlled clock. |
| RB11 nits, RB12 custody and stale state | O fixes the full typed tuple. R freezes the actual Unicode version, hook and expected graph and recomputes each hash. H adopts styled RTL by logical range and forces each stated refusal under S. D5 changes the evidence while preserving the proposed bytes and counters. P2 delivers an authentic retired same-scope request and a foreign-scope control. P3 separately delays real lazy fixes across selection and grant changes, with real successful resolves before and after. |
| RB12 normalization and held draw | C1 separates precomposed and decomposed units and mixed Hangul. H requires a replacement unequal after ASCII folding, keeping only the second hit. All oracle, refusal and custody obligations are inline in O, S, R, H and X. |
| RB13 F2–F5 | D3 on DesignCraft checks the first completed frame, injected error and unchanged live snapshots, then retries each overlap warm. O/S/R/H are inline. C4 forces one whole-page terminal. DesignCraft L pins exact font digests and verifies actual face resolution. |
| RB14 ordering, tuple, exact-only multibyte fold, first-chain exit and receipt graph | C5 orders cross-piece results before Next. C1 uses mixed-accent words with differing ASCII case, a two-chain positive and mixed Hangul. O fixes severity and labels. R challenges missing edges, duplicate records, retargeting, foreign scope, attempt-only changes and display substitution. |
| RB15 tracked omission, IME policy and non-text invalidation | O treats each tracked deletion as a hard gap. H keeps tracking off for the ordinary commit control. I defers a composing window even when composition misses the evidence. T verifies untracked adoption separately. X changes exclusion, language, flags, window and mapping on warm occurrences. Hh tests native condition visibility and D5 catches the F3 effect-set lock and atomic field. |
| RB16 previous-only fold, whole-piece-only flags, Unicode simple fold and word preflight | C1 `the THE the`, C3's one-sided clipped inputs, H `aς aσ` and C4's 775-byte page preserve the four controls. X-S changes one tab to U+0020 at the same word offsets. |
| RB15 and RB16 tracked revision collision, display-only substitution, retained asset | D1 and X-A on DesignCraft force both branch results and F2 source starts even when visible lines agree. R still swaps just the diff. DesignCraft D2 puts the referenced asset on separate P4 and checks its retained bytes. |

[RB11](../RB11-p07-review.md) · [RB12](../RB12-p07-review.md) · [RB13](../RB13-tp-review.md) · [RB14](../RB14-tp-review.md) · [RB15](../RB15-tp-review.md) · [RB16](../RB16-tp-review.md)

### MX1 checklist

| MX1 failure class | Row clause or applicability |
| --- | --- |
| Known fixtures admit a lookup or painted dots | H and X use eight post-freeze draws. The oracle checks the complete ordered results, native spans and adoption. A finite draw family still limits coverage. |
| Key omits a dependency or substitutes a weaker identity | X covers its closed list, including the native G and A forks, with full-input digest and predecessor binding. Xw forces the two-width separator collision. |
| Only part of a changed region is refreshed, or one direction is skipped | Xw keeps two hits on each side of the omitted run and observes both downstream shifts in each direction. X checks each inverse edit. Page geometry and layout-input variation stay out of the walk. |
| Undo restores a counter and the alternative is missing or collides | X forks every counter-advancing class and verifies actual payloads at the repeated counter. D1 additionally tests typing after the restored layout. |
| History boundaries collapse or a failed draft poisons the next action | D4 compares both stacks. D3 preserves the footer redo and retries same and alternate overlaps warm after an injected mid-reflow fault. |
| A hit returns damaged bytes hidden by the final mix | O/R compare the whole raw reply before any display, and X compares the entire consumed stage. L compares the consumed layout and every native source cluster, even when the visible text agrees. |
| A legal edit or clock change has no observable effect | X admits only semantic changes at a credited observation. All permitted refusals are explicit and a refusal of an admitted X edit fails. D4 controls the clock as a typing-group setup. |
| Input or derived value already lies on the rounding grid | O uses exact UTF-8 bytes, integer offsets and categorical roles. There are no continuous checker levels. L defines a 0.000001 pt output grid and fixed frame geometry. The fork, overset and dense-shift discriminators are exact byte records. |
| Wrong arithmetic passes a tolerance, including loss of zero sign | O's full tuple and native UTF-8 spans are exact. Signed floating zero has no role. L point coordinates have the stated precision, and byte spans, ordering and styles are exact. |
| Missing side, seam, endpoint, block or limit boundary | C1–C5 and Xw exercise the scalar threshold, both separator edges, ordered pieces, both flags in isolation and the finding limit. D1/L exercise the frame seam and overset, and D5 the atomic gap. |
| Declaration, logger or relabelled bytes stand in for actual consumption | R captures both sides independently. The expected graph is minted before execution. X requires actual observed hit stages for reuse credit. |
| A guard can ignore one identity, stage or displayed value | R isolates all four display faults and record faults. P2/P3 and D5 exercise live request, scope, generation, resolve and evidence checks at actual guards, with S state invariants. |
| Wrong sink, route, reopen source or missing positive run | H/X enumerate sinks, compare first deliveries and bind sink identities. D2 requires independent closed bytes and fresh desktop and headless readers with the package absent. |
| Payload agrees while a header or canonical field is unchecked | O checks all finding fields. L/D2 check native source and layout records, retained entries and the preview. The legal opaque v6 slot is still owed. |
| The gate exercises an operation or route absent from its declared surface | O/P3 use `TextChecker::check` and `TextChecker::resolve`. Adoption uses `text::ReplaceRange`. L uses `TextLayoutRead`. The native commands and reader are host observations. Moved-cell projection is named as missing. |
| Oracle or receipt obligations live outside the reviewed line | O, S, L where used, R, H, Xw and X are inline. The manifest binds that exact TSV line. |
| No replayable joint witness, impossible constraints or rounded evidence | The eight records below give the full drawn values and accepted class orders. X records reconstructible inputs, both fork values and exact hashes for gate-time replay. |
| Contradictory or ambiguous expected behavior, comparison domain or units | O gives exact logical byte ranges and hard gaps. H gives typed refusals and the tracking setup for each IME branch. L defines comparison units and both plates’ frame and overset expectations. |
| Fixtures or sampled oracle cannot separate two algorithms | C1–C5 and Xw give literal discriminators. X requires unequal observed records at every admissible transition and alternate. Both adopted layouts differ in source offsets and fill even when the visible lines agree. |

[MX1’s 19 classes](../MX1-finding-classes.md#findings-by-class) · [X66 and X67](../../joins/README.md#L41)

### Eight recorded feasibility draws

The H values reuse the preceding round’s worked fixtures. Seeds below generate
new class permutations from those values in the scratch probe. At delivery the
frozen runner draws eight independent H/X inputs, records every value, captures
input hashes and replays the recorded values. The examples below verify that the
combined constraints admit full walks. Use occurrence keys `<id>/H/<fixture>`
and `<id>/X/<class>` and separate native IDs and grants on each route. For each
walk, compare the first delivery after restoration and the primed warm result.
Replay the listed order, with forks immediately after the first value. Then
return the kept classes in reverse order and skip any already at baseline.

The style digits in source order are 0 plain, 1 bold, 2 italic, 3 underline and
4 strike. They apply to the three words and two spaces. Tabs are byte-identical
copies A and B in different native instances. The first overlap is the first H
review and first X-A adoption. The other overlap is its alternate. Tags are
literal digits, and the adoption author is `Reviewer A`. The G role alternate
is the other tag in the table. The S alternate is U+00A0. The third canary is
for X-M’s alternate, with the first and second as baseline and first edit.
The Xw fixtures use the literals and order in the row on every sink.

Rotate the paragraph order left by the listed count over RTL, digits, the two
consecutive shifts, the hidden twins, the ASCII short repeat, singleton and
double scalar, accent and Greek, and the three separator contexts. Rotate the
refusal order over same-counter evidence, eager A/B and foreign, eager tab,
grant, selection, disjoint edit, protection, lazy selection and grant, and IME
commit and cancel. Observe native-only fixed controls separately in row order.

DesignCraft always forks W, S, G, M and A on these recipes. Every accepted last
class is already covered by that rule. The A-only layout and writer arms use A.
The base and tail plates share the first three tail words and use the specified
fourth only on the tail plate. For example draw a has s=4 bytes and F1 width
51 pt. The F2 source starts are byte 12 versus byte 8, with distinct fills.

| ID | p, q (bytes) | W baseline, first, alternate | Accent | Short, digits | Scalar, RTL | Separator | Canaries, in order | IME |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a | 4, 7 | `red`, `ink`, `one` | `Café caFé` | `of`, `3074` | `日`, `שלום` | U+2009 | `moss`, `saffron`, `hazelnut` | `vat` |
| b | 8, 2 | `the`, `one`, `red` | `café CAFé` | `is`, `218` | `é`, `בית` | U+0009 | `fern`, `granite`, `sedge` | `zed` |
| c | 1, 11 | `ink`, `red`, `the` | `cAFé cAfé` | `in`, `7098` | `و`, `שלום` | U+3000 | `sage`, `copper`, `elderberry` | `vim` |
| d | 10, 1 | `red`, `ink`, `the` | `café caFé` | `to`, `506` | `日`, `בית` | U+00A0 | `lotus`, `peregrine`, `ryegrass` | `zed` |
| e | 7, 5 | `the`, `one`, `ink` | `CAFé cAfé` | `of`, `2561` | `و`, `בית` | U+0009 | `iris`, `topaz`, `larchwood` | `vat` |
| f | 2, 8 | `ink`, `red`, `one` | `Café CAFé` | `to`, `340` | `é`, `שלום` | U+2009 | `reed`, `marigold`, `briar` | `vim` |
| g | 11, 10 | `red`, `ink`, `one` | `cAFé caFé` | `in`, `9145` | `日`, `שלום` | U+3000 | `plum`, `juniper`, `myrtle` | `vat` |
| h | 3, 9 | `the`, `one`, `red` | `café cAfé` | `is`, `627` | `و`, `בית` | U+00A0 | `mint`, `chestnut`, `spruce` | `zed` |

| ID | Tab, first overlap | Tag, styles | G first, alternate | Paragraph and refusal rotation |
| --- | --- | --- | --- | --- |
| a | B, 2 | `7319`, `23041` | fr-FR, de-DE | 0, 0 |
| b | A, 1 | `8624`, `10234` | de-DE, fr-FR | 3, 5 |
| c | A, 2 | `5109`, `31240` | fr-FR, de-DE | 1, 2 |
| d | B, 1 | `1468`, `40123` | de-DE, fr-FR | 5, 8 |
| e | A, 1 | `28314`, `04312` | de-DE, fr-FR | 2, 1 |
| f | B, 2 | `6527`, `12403` | fr-FR, de-DE | 7, 4 |
| g | B, 2 | `9437`, `34021` | de-DE, fr-FR | 4, 7 |
| h | A, 1 | `3816`, `21430` | fr-FR, de-DE | 6, 3 |

| ID | Seed | DesignCraft class order (redraws) | Prefix | Tail words, then fourth | s (bytes), F1 (pt) |
| --- | ---: | --- | --- | --- | --- |
| a | 712130 | M K G S Hh N V F A W (0) | `ash` | `fir yew dog`, `bay` | 4, 51 |
| b | 712131 | G V K M N F W Hh A S (1) | `oak elm` | `fir yew dog`, `bay` | 8, 75 |
| c | 712132 | S G V F W M K Hh N A (1) | `elm` | `oak fir bay`, `yew` | 4, 51 |
| d | 712133 | S F N M K A Hh W V G (1) | `ash elm` | `fir yew dog`, `bay` | 8, 75 |
| e | 712134 | W M F V S N Hh A K G (2) | `oak` | `elm yew fir`, `dog` | 4, 51 |
| f | 712135 | N K V A F G Hh S M W (3) | `oak ash` | `elm fir yew`, `dog` | 8, 75 |
| g | 712136 | M V F W S Hh A N K G (2) | `elm oak` | `fir dog bay`, `yew` | 8, 75 |
| h | 712137 | Hh K W A V F N S G M (1) | `ash` | `elm oak bay`, `dog` | 4, 51 |

### Verification and remaining proof

**Measured 2026-12-13 UTC.** The dependency-free Rust probe under
`~/.cache/p07e-1213/probe` ran offline at `-j 3` with Unicode 17.0.0. An independent
separator enumeration agrees with the token scan. The probe executes 25 checker
mutation trials, counting the six inherited trials, and confirms the completed
reference pages and C1–C5. Its fixed models check 18 separator and flag states,
12 dense mapping edits and returns, 63 trace and display challenges, and the
tracked IME states at all 9 allowed Delete lengths and style states. The IME, style, history, retry, writer and receipt
observations in the probe are models. The replay counts below are per modeled
route class or plate, prior to running those routes on installed apps. Admission
includes the product of fixture states and both directions between distinct
values. The last two columns count the recorded walk, without the admission
sweep.

| Model | Admission comparisons | First edit, Undo and alternate deliveries | Forks | Inverse-edit deliveries |
| --- | ---: | ---: | ---: | ---: |
| DesignCraft checker/Review models, both plates | 1,866,240 | 320 | 80 | 160 |
| DesignCraft isolated A layout models, both plates | 96 | 48 | 16 | 16 |

The scratch joins report exits 0 and differs only on WordCraft and DesignCraft.
Both `--gates` checks exit 1 pending reviews, with 4 missing-review
errors for this study. Both exit 0 with two temporary scratch format stand-ins.
The stand-ins were deleted. The actual proposals still need both independent verdicts. Recomputed SHA-256
matched L’s three font files and the 16×16 px pinned D2 icon.

**Proof owed.** Installed kit and provider, native runs and first-use captures,
IME and history through real barriers, actual cache observations, writer and fresh
reader output, and shipping parity for the frozen hooks. The amended X walk
needs automated transcripts for gate-time coverage. The native L0 retention slot, v5/v6 and recovery, native face selection and shaping, L1 visual delivery, style-definition and frame-geometry edits, moved cells, V1/V2 and full pair credit stay open.

## Round 3 · 2026-12-13 UTC

**Paper proposal.** DC063 requires the amended X67 walk and closes the known
[RB15](../RB15-tp-review.md) and [RB16](../RB16-tp-review.md) failures within TX-R1.
[The converted row](designcraft.tsv) governs acceptance under [X66 and X67](../../joins/README.md#L41).
The proposed hash is `5dc3418d6756f33f`. [The manifest](gates-designcraft.tsv) requires independent
accepting reviews from `RB25-tp-review.md` and `RB26-tp-review.md`.

### Closure

| Review finding | Closing clause and observable difference |
| --- | --- |
| RB15 F2a · projection after tracked Accept | O treats tracked-deleted bytes as a hard omitted gap, clears the adjacent flags and delivers neither tracking sentinels nor deleted text. The same authorized window is checked afresh after both tracked choices and Undo. Each adopted list is empty. Undo restores both hits under a fresh identity. |
| RB15 F2b · IME tracking | H turns tracking off on the two IME copies before preedit. Only commit changes native text to the drawn repeated word plus ` the`, with no new tracking mark and exactly (0,3,7). The blocked-adoption, pending-join and cancel cases still run. I separately defers a check whose composing suffix is disjoint from the evidence. |
| RB15 F3 · noProof, hidden and protection | X steps N, Hh and K start from independently warmed `the the` occurrences on unchanged UTF-8. Each excludes [4,7) and changes the delivered piece to `the ` with (true,false) and an empty list. |
| RB15 F3 · flags and window | C3 runs nine calls warm in one host session, with mutable provider state bound to exact effective authority under D117. X step F clears both flags on the same full piece and loses its hit. V changes only the selection to [0,6), delivering `the th` with (true,false) and an empty list. |
| RB15 F3 · language, unchanged text and Undo | X step G changes only the actual delivered role at [4,7), preserving (0,3,7). X step A compares both native tracked intervals, Undo and the alternate value on the same warm session. The proof uses exact decoded outputs even when the finding list is unchanged or empty. |
| RB16 · previous token alone folded | C1 adds `the THE the` with both (0,3,7) and (4,7,11). The mutant drops the first. In H every second accented word has an ASCII capital. The mutant drops (8,13,19) on every draw. |
| RB16 · flags checked only at both ends | C3 adds the two one-sided windows. [1,10) of `xthe the x` and [0,9) of `x the they` both return []. The mutant gives (0,3,7) and (2,5,9) respectively. |
| RB16 · 129-word preflight | C4 adds a 775 UTF-8 byte page of 130 words with exactly 128 hits. All tuples are the successful page's triples shifted by 2 bytes. Its last is (764,769,775). The mutant returns `TooLarge`. The 779-byte 129th-hit refusal still returns no partial output. |
| RB16 · Unicode simple fold | H adds `aς aσ`, required empty. Simple fold instead returns (0,3,7). This extends C1's `Été été` negative to the held draw. |
| RB16 · display-only substitution and receipt identity | R independently substitutes only the displayed diff. The first mark, selection, candidate, private draft and approval stay genuine. Both the trace and native guard must return `Conflict` under S before publication. The existing combined swap, deleted-edge, duplication, wrong-attempt and retarget faults remain. P2 separately retires the wrong live request. |
| RB16 · same-position separator cache | X step S primes and receipts a warm hit on `the<TAB>the the` with [(4,7,11)]. Editing just the native tab to U+0020 preserves word positions and changes the first result to [(0,3,7),(4,7,11)]. |
| RB16 · full held reuse walk | X compares the first delivery after restoring each sink, then requires a receipted warm hit. It walks kept edits, matches the predecessor and current full-input SHA-256 on each payload reuse, fails valid-edit refusals and compares the complete decoded record after each step. W exercises visible word bytes and M holds both guest pieces fixed while the actual native evidence and fix move. Admission covers all reachable one-edit transitions and the Undo branch. Eight draws replay from recorded values. |
| RB15 F1 and RB16 · completed layout cache after Undo | D1 and X-A Accept one overlap, capture its real warm composed hit, Undo to r0 and Accept the other with a fresh approval. The same story ID reaches r0+1 twice. On both fixed plates F2 leads at byte 16 with the third fill versus byte 12 with the second fill. D1 then Undoes and types `z`; cold L must match that commit. D3 stays a separate failed-draft test. |
| RB15 F3 · distinction between native condition, scoped exclusion and effect-set lock | X step Hh changes the native condition's visibility. N and K vary the proposed scoped checker input. D5 separately warms Review, locks F3 with the selection held in [0,20), checks both still-admitted hits and returns `Locked` on the first proposal's wider reflow effect set. |
| RB16 · P3 retained asset | D2 explicitly puts the fixture's referenced 16×16 px asset on P4, with no target frame on P4. P3 remains part of the reflow effect set. |

The hard cache counterexample fails on **X step Hh**, first in draw a. Warm
`the the` with both boundary flags and [(0,3,7)]. Hide only the second word.
The paragraph bytes and noProof remain fixed, so a cache keyed on those continues
to send `the the`. The required first call instead sends `the ` with
(true,false), and Review contains no finding. R captures both the actual changed
dispatch and its raw return in the warm session. A provider open on a separate
sink cannot supply this receipt.

**Source.** DesignCraft `3352c3c78dcb`, `crates/engine/src/cmd/conditions.rs:41–58`
changes only a named condition's visibility. `crates/engine/src/cmd/changes.rs:11–31`
marks original runs Deleted. `crates/engine/src/cmd/text/edit.rs:86–95` inserts
new typing after a tracked deletion. The pinned IME-to-typing route was not
verified. H avoids that dependency by freezing IME tracking off.
`crates/engine/src/cmd/edit.rs:276–319` restores the native document snapshot
and bumps the session revision. `crates/doc/src/story.rs:567–586` increments the
stored story counter during formatting. The existing compose cache holds
allocations and broader inputs at `crates/compose/src/cache.rs:1–13,554–594`.
The reference counter-only cache is a deliberate faulty model.

The proposed path uses `TextChecker::check` and `TextChecker::resolve` under
`document.read`, `text::ReplaceRange` under `document.propose` and
`TextLayoutRead` to verify scoped evidence and actual layout consumption.
The `ComposedStory` adapter and hidden-gap policy are prescribed in
[document-api.md](../../../document-api.md#L1611). Detecting no native group,
no new layout and no changed saved state is the idle null. N and K use
proposed adapter authority inputs. No native DesignCraft noProof command or
interval lock is inferred from them.

### Eight complete feasibility draws

These are recorded feasibility draws. Gate-time seeds are independently drawn after R freezes
the runner and models. Use the same common keys, UTF-8, flags and admitted roles in both
editors. Resolve native occurrence IDs and range maps locally. Use fixture paths
`<draw>/H/<paragraph>` and `<draw>/X/<class>`, plus `left` and `right` for split pieces.
Use the fixed C1–C5 order. In every draw keep the two shifted dispatches adjacent and
in the stated emoji then decomposed order.

The style digits 0–4 select plain, bold, italic, underline and strike, in that order.
A style sequence assigns properties to the three words and two spaces in source order.
The tab letter selects the target among two byte-identical fixtures opened with separate
native identities and roots. The overlap number is the first choice for both H's review
order and X's tracked branch. The second choice is the other overlap. Tags are literal
ASCII digits. All native authors are Reviewer A.

The paragraph rotation moves the listed number of entries from the front of this list
to its end, then appends the native-only fixtures in their listed clause order.

1. RTL
2. Digits
3. Both shift paragraphs as one entry
4. Both hidden twins in canary order
5. ASCII two-letter repeat
6. Singleton and doubled scalar
7. Accent and Greek control
8. Separator between, left and right

The refusal rotation uses the same rule for these independent branches.
Keep I, T, M and native-specific history and save branches in their clause order.

1. Same-counter evidence change
2. A/B return, A/B old review and foreign reply
3. Eager tab
4. Eager grant
5. Eager selection
6. Eager disjoint edit
7. Eager protection
8. Lazy selection and lazy grant
9. IME commit then cancel

Use a separate native copy for each independent refusal, fixed clock observations in
W3 or D4, the frozen driver join where specified, and the genuine R graph followed by
its independent trace mutations. H's intersecting IME copies and T start with tracking
off. Keep the walk's non-adoption fixtures untracked and A already tracked. Use the
whole approved check window after each A Accept and Undo, independently of the changed
caret. Use zero adjacent context, en-US and otherwise plain on the X fixtures except for
the G role change and the five styled A runs. All initial X locations are whole paragraphs
with admitted structure. N, Hh, K and Y start admitted. M starts with the shorter or
longer first canary exactly as listed and keeps it omitted when replacing it by the
second. The private body story holds a separate `the the` throughout.

| Draw | p, q (bytes) | Triple word and replacement | Accented pair | Short and numeric token | Scalar and RTL word | Separator | Canary 1 and 2 | IME word |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `P07d-1213-a` | 4, 7 | `red → ink` | `Café caFé` | `of`, `3074` | `日`, `שלום` | U+2009 | `moss`, `saffron` | `vat` |
| `P07d-1213-b` | 8, 2 | `the → one` | `café CAFé` | `is`, `218` | `é`, `בית` | U+0009 | `fern`, `granite` | `zed` |
| `P07d-1213-c` | 1, 11 | `ink → red` | `cAFé cAfé` | `in`, `7098` | `و`, `שלום` | U+3000 | `sage`, `copper` | `vim` |
| `P07d-1213-d` | 10, 1 | `red → ink` | `café caFé` | `to`, `506` | `日`, `בית` | U+00A0 | `lotus`, `peregrine` | `zed` |
| `P07d-1213-e` | 7, 5 | `the → one` | `CAFé cAfé` | `of`, `2561` | `و`, `בית` | U+0009 | `iris`, `topaz` | `vat` |
| `P07d-1213-f` | 2, 8 | `ink → red` | `Café CAFé` | `to`, `340` | `é`, `שלום` | U+2009 | `reed`, `marigold` | `vim` |
| `P07d-1213-g` | 11, 10 | `red → ink` | `cAFé caFé` | `in`, `9145` | `日`, `שלום` | U+3000 | `plum`, `juniper` | `vat` |
| `P07d-1213-h` | 3, 9 | `the → one` | `café cAfé` | `is`, `627` | `و`, `בית` | U+00A0 | `mint`, `chestnut` | `zed` |

| Draw | Tab, first overlap | Tag, styles | G new role | Paragraph, refusal rotation |
| --- | --- | --- | --- | --- |
| `P07d-1213-a` | B, 2 | `7319`, `23041` | `fr-FR` | 0, 0 |
| `P07d-1213-b` | A, 1 | `8624`, `10234` | `de-DE` | 3, 5 |
| `P07d-1213-c` | A, 2 | `5109`, `31240` | `fr-FR` | 1, 2 |
| `P07d-1213-d` | B, 1 | `1468`, `40123` | `de-DE` | 5, 8 |
| `P07d-1213-e` | A, 1 | `28314`, `04312` | `de-DE` | 2, 1 |
| `P07d-1213-f` | B, 2 | `6527`, `12403` | `fr-FR` | 7, 4 |
| `P07d-1213-g` | B, 2 | `9437`, `34021` | `de-DE` | 4, 7 |
| `P07d-1213-h` | A, 1 | `3816`, `21430` | `fr-FR` | 6, 3 |

| Draw | DesignCraft kept order before A | Prefix | Three-tail then fourth word | s (bytes), F1 (pt) |
| --- | --- | --- | --- | --- |
| `P07d-1213-a` | Hh S V G N K W F M | `ash` | `fir yew dog`, then `bay` | 4, 51 |
| `P07d-1213-b` | N F M Hh V K G S W | `oak elm` | `fir yew dog`, then `bay` | 8, 75 |
| `P07d-1213-c` | G M W S Hh F K N V | `elm` | `oak fir bay`, then `yew` | 4, 51 |
| `P07d-1213-d` | K S W N V M F Hh G | `ash elm` | `fir yew dog`, then `bay` | 8, 75 |
| `P07d-1213-e` | V Hh G F S K M N W | `oak` | `elm yew fir`, then `dog` | 4, 51 |
| `P07d-1213-f` | W N F M V G S K Hh | `oak ash` | `elm fir yew`, then `dog` | 8, 75 |
| `P07d-1213-g` | S V N K Hh M W G F | `elm oak` | `fir dog bay`, then `yew` | 8, 75 |
| `P07d-1213-h` | M G K Hh V W F S N | `ash` | `elm oak bay`, then `dog` | 4, 51 |

For each draw the H shifts give (p+5,p+8,p+12) and (q+4,q+7,q+11), and the
accented piece gives [(0,3,7),(8,13,19)]. The Greek control is empty.
For the two-letter, numeric and doubled-scalar pairs use (0,w,2w+1), where w is
one word's UTF-8 byte length. The single-scalar pair is empty even if its word is
multibyte. RTL gives (2,2+r,3+2r), where r is the Hebrew word's byte length.
The shifts after the q-byte prefix in the styled triple are (q+1,q+4,q+8)
and (q+5,q+8,q+12). The same-length substituted first word leaves only the second
hit. Each H hidden twin gives (0,2,5) on the left and an empty list on the right.

For the X map fixture with canary byte length m, the O list is always [(1,4,8)] on
the right. Review must move from evidence [3+m,10+m) and deletion [6+m,10+m)
to the corresponding spans for the second canary's length. In draw a these are
[7,14) and [10,14) before, [10,17) and [13,17) after. X's first delivery
takes the current result and map from the consumer before any helper query.

On desktop and then headless use both the three-tail and four-tail plates.
On the fixed plates use `oak ash`, then three `the` tokens, then
`elm fir yew`, with optional ` dog`. F1–F3 widths are 75, 51 and 51 pt.
On the drawn plates use the widths in the table. F1–F3 are on P1–P3 with
(36,36) pt origin, 18 pt height, 10 pt first baseline, 14 pt leading
and zero insets. Use L's font digests and remaining fixed options.
Use distinct fills for the five repeat runs, in source order
`#152B44`, `#A62D24`, `#206440`, `#8A4D16` and `#431A76`, at full
opacity and with identical advances. Preserve the separate footer's prior
revision. Use the D3 sentinel `redo-mark` and D4's disjoint `note`, typed to
`notez`. Use the D5 custom variable of index 0 at byte 10. On the alternate
D1 typing branch add `z` at the end of the last tail word.

The A Delete intervals are [s+3,s+7) and [s+7,s+11). Both yield [] during the
warm recheck of [0,s+19). Undo restores both original hits. For draw a,
F2 starts at byte 12 after deleting [7,11), filled by the third repeat word,
or byte 8 after deleting [11,15), filled by the second. On the fixed plates
F2 instead starts at byte 16 or 12 for those respective overlaps. This holds
with or without the fourth tail word. For the varied plates, original overset
starts at s+20 and adoption leaves only the fourth tail word if present, at
s+24. Verify every L output against cold native composition when the route
exists. The cell model checks source offsets, fill identity and overset.
It does not model actual shaper clusters or native stored layout receipts.

Use D2's opaque payload `DC063:TAG`, with the listed tag and zero newline bytes.
Set fixed D2 tags to `0001`. Use the L0 fixture's legally retained v6 slot and
freeze its name and allowed save stamps before execution. The slot and stamps
remain prerequisites. Place the referenced icon on **P4**, at (36,36) pt with
a 16×16 pt item box and no target frame on that page. The pinned 16×16 px
asset is `assets/app-icon/hicolor/16x16/apps/ai.storyteller.designcraft.png`
with SHA-256 `20c158c3f7180ffc84eb31bdf8c2655bc68ac6c07fc4dd5f7e9f5792987a8c31`
as measured in RB16. Use the same native filename in separate roots and D2's
320 px page 1 preview.

### Measured checks

| Check | Result |
|---|---|
| Dependency-free Rust 1.99.1 and Unicode 17.0.0, `cargo run --offline -j 3` under `~/.cache/p07d-1213/probe` | All eight feasibility draws pass. The independent separator oracle and frozen token scan agree on the fixed and drawn byte triples. The three RB16 checker variants and the Unicode simple folder fail their targeted expectations. The scratch models also reproduce the hidden-run, separator, tracked-projection, display-only and same-counter collisions. |
| X admission | 36,944 check/Review comparisons and 80 L comparisons across both plates. These totals include both final choices, both Undo edges and one additional comparison between alternate terminals for each relevant plate. Every compared exact semantic record differs at distance 1, against tolerance 0. The scratch sweep considers every subset of kept pre-final changes. |
| `tools/xtask/target/debug/xtask joins docs <scratch joins>` | Exit 0 on base and scratch. Only WordCraft and DesignCraft report lines differ. Their missing-operation counts are 32 → 33 and 56 → 57 for the already proposed moved-cell refusal entries. Exactly one row per study differs from the installed copy. |
| `--gates designcraft` against the scratch joins and gates | Exit 1 without reviews, with 4 missing-review errors. Exit 0 with two temporary format stand-ins across TP-DC/TX-R1 and TP-PAIR-DC/TX-R1. Removed both stand-ins. The proposal still needs genuine reviews. |

### Review workload and open proof

A manual gate review would exceed a practical session. The held checker
walk alone needs 352 kept edits across eight draws, two routes and both
plates, including the alternate edits after Undo. Independent L consumers,
fault retries, history, archive reads and reopen add further observations.
Require an automated driver with reviewable case transcripts. If gate-time
review needs smaller units, split into one checker/Review row for O, C1–C5,
I, P2/P3 and the non-adoption walk, and one threaded-adoption row for L,
D1–D5, T and the A layout branch. The second unit binds the first unit's
frozen checker, fixtures, proved publication route and trace identities,
including the exact diff and mapped native deletion.

The DesignCraft adapter, native cached and cold L, returned-error barrier,
history, IME, writer, v6 retention slot, reopen, shipping parity and the
real kit route remain unverified. Style-definition, frame-chain and geometry
edits, other font and section inputs, L1 screen/still/PDF, V1/V2, moved cells
and full pair acceptance remain uncredited.

---

## Round 2 · 2026-12-13 UTC

**Paper verdict.** DC063 can qualify the proposed TX-R1 slice under X66.
The row carries its full oracle, draw, graph, layout comparison and typed
failure observations. Each desktop or headless run uses an independent
grant and the same frozen kit and checker as WordCraft. The cold composer
runs on independent fixture models. The observer captures the actual warm
model used by each route before a helper can recompose it. The scripted
fixture branches and graph mutations give the gate reviewer finite cases
with state barriers. [DC063](designcraft.tsv#L45) · [X66](../../joins/README.md#L41) · [RB13](../RB13-tp-review.md) · [RB14](../RB14-tp-review.md)

### Closure

| Review finding | Governing clause and observed difference |
|---|---|
| RB13 F1 and RB14 earlier RB11 F5 | D4 observes the native Typing entry and the actual history state immediately before Accept at a fixed clock tick. The first Redo must restore `notez` with the exact pre-Accept model and selection, no target deletion and only Accept pending. Redo again restores adoption. One further Undo keeps `notez` and restores pre-Accept state, exposing a joined Redo history even when both initial Redos had visibly worked. The ordered stacks and warm layout are checked at every step. |
| RB13 F2 | D3 injects a returned error after the actual private native mark and caret change and F1 composition, before F3 or overset finishes. It keeps the original session and caches warm, reproposes and retries the same overlap there, and compares actual warm frame and line data with the cold L reference on both plates. A separate failed copy retries the other overlap in that same process and session with the same story ID and counter and a different byte range. This also exposes a complete cached layout for the wrong draft even when visible words agree. The original redo sentinel replays on a branch of the failed state. |
| RB13 F3 and RB14 manifest binding | O/S/C1–C5/L/D1–D5/P2–P3/I/T/R/M/H provide the full acceptance contract inline. The row binds no normative report or external digest block. |
| RB13 F4 and RB14 overflow/custody note | C4 explicitly permits 128 findings on the 773-byte page. Finding 129 on the 779-byte page rejects the whole page as `TooLarge`, with zero transient or settled partial output. This replaces the inherited under-128 wording. |
| RB13 F5 and RB14 seed font check | L binds three 64-hex SHA-256 digests. The pinned JetBrains Mono hash starts `e6fd` and local Noto Sans Hebrew starts `cdef`. The exact file digests were measured. Native face resolution to those files remains a freeze check. |
| RB13 nits 1–4 | I defers a whole composing window even when the [0,7) hit is outside preedit at [8,11). H still exercises live intersecting `Busy`. T compares a native tracking-off deletion and its history. L compares actual consumed layout. Style-definition and frame-geometry edits remain open in H. |
| RB14 order | C5 calls the checker separately on `prefix red red the ` and `the is is`. The raw replies are [(7,10,14)] and [(4,6,9)] in logical piece order. The raw combined host list and Next navigation keep that order. A piece-local-end sort reverses the two findings. |
| RB14 display | R captures the actual mark, selected finding, candidate, reviewed diff and approval. It keeps the genuine return and first approval while substituting the second overlap at display. The verifier and native guard return `Conflict` before adoption. The genuine display is accepted. The negative has equal visible final words, so checking just those words fails to distinguish it. |
| RB14 passing checkers 1–2 | C1 requires `CAFé café` to give (0,5,11) and `red red CAFé café` to give [(0,3,7),(8,13,19)] on both installed routes. H varies ASCII case inside the accented word. Pure-ASCII-only folding, first-chain scanning, and stopping at the first non-ASCII word after pure-ASCII-only folding each omit the second hit on the mixed piece. |
| RB14 passing checker item 3 and earlier RB11 nits | O fixes `doubled-word`, `Warning`, `doubled.message`, evidence, zero related ranges, and `doubled.fix` with exactly one empty plain replacement. C1 includes the mixed Hangul pair and both eligible same-spelling pairs, plus the U+0301 and U+0345 contrasts. R freezes the Unicode version and source. |
| RB14 custody and attempt-only fault | R names the expected graph and stage payloads through actual composed layout, consumed approval, writer and both reopen reads. Its independent trials drop each required edge, duplicate a record, retarget a same-scope record, swap a foreign-scope record and change only a stage's attempt to another real attempt. Each yields trace `Conflict`. P2 separately refuses authentic retired A at B's live admission. |
| RB14 earlier RB11 F1–F4 and RB12 items 2–3 | C1 forces two-scalar and digit hits and multibyte singletons. C2 includes the installed U+3000 case and all four installed separator choices with both outer edges and the internal negative. C3 covers both-clear on bare and padded projections with and without structure. D1 reads the actual tracked group. D2 parses the closed archive independently and reopens the same bytes in two fresh provider-absent processes. |
| RB14 earlier RB12 items 4–5 | P2 and P3 force live A/B retirement and actual delayed lazy resolution. Each isolated generation change has successful resolutions before and after it, an unchanged positive control, and an old computed fix released at its real delivery gate. That old result returns `Retired` before display. The old candidate returns `StaleAnchor` if carried to review. |
| RB14 earlier RB11 nits, RB12 draw and typed results | H adopts the exact logical RTL span and draws a same-length unequal-folded word. D5 checks same-counter evidence, the atomic field and the downstream lock separately. Its old approvals give `StaleRevision`, `StaleAnchor` and `Locked` for those respective triggers. H specifies the result at each tab, grant, selection, protection, disjoint-edit and IME boundary. C3 gives `Denied` for direct guest edit. S holds all refusals to live post-setup state. M tests the unoffered moved-cell route's `Unavailable` refusal. |
| RB14 feasibility and pair credit | H and the seed below tie common keys and bytes to WordCraft, give both shifted triples and name the target tab. The manifest has two proposed bindings, TP-DC and TP-PAIR-DC. Full pair acceptance remains open. |

### Joint feasibility seed `P07c-DC-1213-7319`

Start from byte-identical native fixtures in independent tabs A and B.
Use separate roots with the same basename, ordered page and story keys and
the same revisions. Tab B is the target. Use Reviewer A and tracking on
apart from T. Keep the footer story and its earlier revision. Use the
L font files listed below and assign auxiliary runs explicitly. Finish
a fresh draw after R freezes the subjects. Desktop runs the branch order
below. Headless reverses independent branches and keeps procedural steps
within a branch in order.

| Fixture or branch | Seed and expected observation |
|---|---|
| Common window keys | Run C1–C5 with the same keys, bytes, flags and roles as the WordCraft seed. Number each fixed case's windows in its listed order, beginning with `C1/01`. Use `C5/left` and `C5/right` for the same omitted [19,23) over `prefix red red the mossthe is is`. They give (7,10,14) then (4,6,9). |
| Common held shifts and accent | `H/emoji` is `xxxx🙂 the the`, p = 4 bytes, with (9,12,16). `H/decomposed` is `xxxxxxxé the the`, q = 7 bytes, with (11,14,18). The latter uses U+0301. On the same instance run these consecutively. `H/accent` is `red red Café café`, with [(0,3,7),(8,13,19)]. |
| Common held scalar, separator and RTL inputs | `H/two-letters` is `of of`, `H/digits` is `3074 3074`, `H/singleton` is `日 日` and `H/two-scalars` is `日日 日日`, with (0,2,5), (0,4,9), empty and (0,6,13). `H/sep-between`, `H/sep-left` and `H/sep-right` use U+2009 (3 UTF-8 bytes) and give (6,9,13), (4,7,11), (0,3,7). `H/rtl` is `x שלום שלום`. Runs are LTR `x `, bold RTL word, plain space, italic RTL word, with Hebrew language on those words. Adopt [10,19) for (2,10,19). |
| Common held hidden inputs | Use `H/gap-1` = `go go the mossthe`, gap [10,14), and `H/gap-2` = `go go the saffronthe`, gap [10,17). Exclude these as native hidden conditional spans. Each left piece `go go the ` has (true,false) and (0,2,5). Each right `the` has (false,true) and no hit. `H/private` is an unadmitted `the the` story. |
| Native shifted triple, atomic and edit | `xxxxxxx red red red` has (8,11,15) and (12,15,19). Change the first word to `ink`. The old bytes [11,15) stay ` red`, and only (12,15,19) survives. The five native run properties are italic, underline, bold, strike and plain. Accept overlap 2 before overlap 1 on separate copies. Insert the custom variable of index 0 at byte 10 of `is is the the ink ink` in D5. That partitions the former middle repeat, leaves (0,2,5) and (4,7,11) in local coordinates and gives `StaleAnchor` for the old review. |
| Fixed layout plates | Use `oak ash the the the elm fir yew`, with and without ` dog`. Widths 75, 51 and 51 pt. Each height 18 pt and origin (36,36) pt on pages P1–P3. Select [0,27). Findings are (8,11,15) and (12,15,19). Use distinct fills on all three repeat words and both spaces. Before, F1/F2/F3 show `oak ash the / the the / elm fir`, overset at byte 28. After either adoption the lines are `oak ash the / the elm / fir yew`. Overset clears on the base and moves to `dog` at byte 32 on the tail plate. |
| Drawn layout plates | Select prefix `ash`, s = 4 bytes including its space. Use `the the the` and tail words `fir yew dog` with and without ` bay`. Use F1 width 51 pt and select [0,23). Findings are (4,7,11) and (8,11,15). Before, lines are `ash the / the the / fir yew`, overset at byte 24 with `dog` or `dog bay`. After either overlap the lines are `ash the / the fir / yew dog`. Overset clears or contains `bay` from byte 28. On each plate retry both same-overlap and alternate-overlap fault branches. Capture source-byte layouts to distinguish the alternate overlaps. |
| Persistence, history and IME | Use tag `7319`, opaque payload `DC063:7319` with no newline in the L0 fixture slot, and the 16×16 px pinned PNG from D2 as a referenced image on P3, outside the target thread's geometry. Freeze its measured SHA-256 `20c158c3f7180ffc84eb31bdf8c2655bc68ac6c07fc4dd5f7e9f5792987a8c31`. Use the same native filename in separate roots, and the 320 px page 1 preview. For D4, type z into `note` in the footer. For D3, create then Undo `redo-mark` on a separate baseline, record the sentinel, and select the main thread. H uses intersecting preedit `vat vat` on [0,3) of `the the`, giving `Busy`. Commit yields `vat vat the` with (0,3,7). I separately uses preedit on `end` in `the the end`. |
| Paragraph and branch order | Share held window order with WordCraft: RTL, digits, emoji, gaps, two-letter, singleton, decomposed, accent, separator-left, separator-between, separator-right and two-scalars. Keep the shifted emoji and decomposed dispatches consecutive. Then add the native triple, required clips, layout stories and disjoint footer. Run D5 same-counter, A/B return, A/B old review, foreign receipt, eager tab, grant, selection, disjoint edit and protection, lazy selection, lazy grant, D5 field, F3 lock, IME commit, IME cancel, I, D4, D3 fixed base and tail, D3 drawn base and tail, T and M. Use the genuine R graph first and run each negative independently. |

**Measured fonts.** Freeze face 0 and the exact file bytes. The mono font's
1,000 units per em and 600-unit lowercase and space advances give 6 pt
cells at 10 pt. Its 300-unit descent puts the first baseline plus descent
at 13 pt, within the 18 pt frame. The next baseline is at 24 pt.
The host's actual font and shape resolution is a gate input to observe.

| File | SHA-256 |
|---|---|
| `plugins-designcraft@3352c3c78dcb:assets/fonts/JetBrainsMono-Regular.ttf` | `e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1` |
| `/usr/share/fonts/noto/NotoSansHebrew-Regular.ttf` | `cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee` |
| `/usr/share/fonts/noto/NotoColorEmoji.ttf` | `15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44` |

### Measured validation

Current `xtask joins docs --hash` printed `d6dbf3fd30465ef7` for DC063 and
`68625c94af828533` for WC002. The proposal lists the installed seams in the
seam column and cites the additional sources in evidence. It carries the
open moved-cell projection as a missing operation with an uncredited M
refusal case.

| Check | Output |
|---|---|
| `xtask joins docs <copy>` versus installed | Both exited 0. Only the two study lines differed, with DesignCraft missing operations 56 → 57 and WordCraft 32 → 33. The other 99 row bytes per study matched. |
| `xtask joins docs --gates designcraft <copy>` with no review files | Exit 1 with four missing-file errors for `RB15-tp-review.md` and `RB16-tp-review.md` across the two labels. |
| Same command with two temporary accepting files | Exit 0. TP-DC/TX-R1 and TP-PAIR-DC/TX-R1 each report one binding. Both files were removed afterward. |
| Dependency-free Rust 1.99.1, Unicode 17.0.0, `--offline -j 3` | Exit 0. It checked the 28 common C1 literals, both C4 pages, 72 separator contexts, seven clipped/flag inputs, both split fixtures, both seed shifts and the fixed and drawn layout plates. All eight adopted layout arithmetic comparisons honored source byte distinctions. The three checker mutants missed (8,13,19). |

**Pinned source.** `plugins-designcraft@3352c3c78dcb:crates/doc/src/story.rs:567–586`
increments the story counter on a tracked formatting change. The discarded
and retried drafts both reach the same next counter. Native composition
retains input allocations in `crates/compose/src/cache.rs:1–13,47–61`.
D3's alternative overlap detects a cache that serves a different draft
under just the story ID and counter. The fault is a source-grounded
counterexample. The native history path is at
`crates/engine/src/cmd/edit.rs:276–319`, the tracking toggle at
`crates/engine/src/cmd/text/edit.rs:297–321`, the atomic variable at
`crates/doc/src/vars.rs:8–15` and the native preview at
`crates/engine/src/cmd/file/bytes.rs:75–88,115`.

**Live proof pending.** The byte and cell model verifies feasibility.
The actual installed routes still owe native warm and cold composition,
author-attributed grouping, returned fault and warm retry, IME, custody,
save and reopen. The v6 opaque slot belongs to the L0 retention fixture and
needs its prerequisite proof. Shipping parity for injected states, L1
screen/still/PDF, V1/V2, moved cells and the full pair stay open. The historical
round below records the earlier approach. DC063's acceptance cell governs
this proposal. [Proposed manifest](gates-designcraft.tsv)

---

## Round 1 (historical)

# P08 · DesignCraft acceptance for DoubledWords

**Verdict (a), on paper. Convert DC063 for TX-R1.** X66 carries over if the
whole finding list is joined to a second oracle for the whole threaded layout.
The finding oracle cannot distinguish correct text from stale composition. A
fresh reference composition of an independently edited model supplies the
missing observation. The layout lesson applies to this test without changing
the X66 template.

`xtask products docs --sample` lists 100 DesignCraft rows, including DC063.
The study describes a scoped find and replace panel. The existing join already
asks for a cross-frame find, an exact replacement and stale-scope refusal.
The reviewed deletion behind that workflow fits TX-R1. DC065 stops at
previewing a match. DC098 starts with an external reviewer's supplied edit.
The checker has to both find its own occurrence and propose its exact fix.
The submitted study changes only DC063. It covers the one reviewed deletion
and its DesignCraft side of pair acceptance. General Find/Change remains open.
[Source study](../../../../redesign/apps/designcraft.tsv#L64) · [Installed row](../../joins/designcraft.tsv#L45) · [Roadmap](../../../roadmap.md#the-text-pair) · [X66](../../README.md#L52)

## Source to output

**Public, 2026-12-13 UTC.** Adobe's Exchange URL for DC063 returned only a
JavaScript shell. The named product's exact behavior and availability remain
unverified. Adobe's Find/Change instructions show scoped search, finding the
next match and replacing that match. The spelling instructions show finding
repeated words in a selection or a threaded story and deciding individual
corrections. The frame manual shows
one story continuing across linked frames and an overset indicator when the
story has run out of frames. These are native workflow references. The
DoubledWords predicate and the trusted proposal come from the kit example.
Access was to the relevant text excerpts in each manual and the full
one-line Exchange reader response. [DC063 Exchange listing](https://exchange.adobe.com/apps/cc/534dbaf4) · [Find/Change](https://helpx.adobe.com/indesign/desktop/language-and-proofing/glyphs-characters-and-expressions/find-and-replace-with-text-patterns-grep.html) · [Spelling](https://helpx.adobe.com/indesign/desktop/language-and-proofing/spell-check/check-spelling.html) · [Threading and overset](https://helpx.adobe.com/indesign/desktop/add-and-manage-text/add-and-import-text/thread-text-frames.html) · [SDK example](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)

Native seams below are **source**, all at `plugins-designcraft@3352c3c78dcb`.
The adapter, SDK calls and the observations through them are **paper**.

| Workflow and SDK operation | Pinned seam and permission family | Output to observe |
|---|---|---|
| Find the repeat in selected text and reveal a hit across frames. `text.checker`, `text.selection@1`, `para.anchor`. | DC-01/06/09/31. `Story` in `crates/doc/src/story.rs:143–162` owns bytes, runs, ordered frames and a compose revision. `validated_story_of` in `crates/engine/src/cmd/text/caret.rs:65` validates the target. The scoped native comparison is `find` and `find_next` in `crates/engine/src/cmd/find.rs:636,840–878`. `document.read` for selected text and admitted roles. | One projection of the admitted story interval through two or more frames. Both pieces of a cross-frame highlight resolve to one logical finding. A frame edge never creates a paragraph flag or a gap. A blank reply leaves no package findings or targets to reveal. |
| Review a deletion and Accept it with tracking on. `Propose<text::ReplaceRange>`, `cx.fix`, `text::Fragment`. | DC-02/03/04/05/08. `delete_selection` in `crates/engine/src/cmd/text/edit.rs:297–321` routes body-text deletion to `mark_deleted_reporting` in `crates/engine/src/cmd/changes.rs:11–31`. `changes.list` at 125–138 reports run spans. `check_editable` in `crates/engine/src/cmd/thread.rs:59–64` is a frame and layer check. `Story::replace` is a raw mutator. Its `story.replaceRange` caller at `crates/engine/src/cmd/text.rs:163–196` physically replaces bytes. Use the tracking-aware primitive in the private draft. `document.read` and `document.propose`. | One private diff. One exact native deletion on approval. No direct guest edit. Before publication, recheck the whole affected thread and its write eligibility, including locked ancestors. Different styles on the removed bytes show which overlap won. |
| Observe line flow and overset. `textlayoutread` is the scoped read shape under `document.read`. The verifier probes native output with host authority. The checker itself receives selected text only. | DC-06/07. `Line`, `FrameText`, `ComposedStory` in `crates/compose/src/lib.rs:229–241,289–308,344–351`. Cold entry `compose_story` at 1606. Reuse route `compose_traced` at 3877–3890 and `Cache::get` in `crates/compose/src/cache.rs:262–267`. `story.get` in `crates/engine/src/cmd/text.rs:200–212` reports aggregate line count, overset byte and scalar count using that cache. | Observe the actual warm layout consumed by each normal route. Compare every frame and ordered line plus overset to the cold control. A correct total line count can coexist with stale last-frame contents. |
| Abort a returned error before publication, then exercise history. These are host actions with guest permission `none`. | DC-02/03/07. `Session::edit` assigns document and selection at `crates/engine/src/lib.rs:1151–1182`. The error branch at 883–889 calls `record_undo_step`. Success reflow, history and journal run at 910–932. `push_undo` at 1198–1202 consumes redo. `guarded` in `crates/engine/src/guard.rs:180–198,253–266` passes through returned errors and restores selected state on panic. `edit.undo` and `edit.redo` in `crates/engine/src/cmd/edit.rs:276–319` restore document and selection. | Keep the draft detached until composition and validation succeed. Compare single-step live history on success. On the injected returned error, require the whole pre-action state and existing redo to survive, even at observer and writer boundaries. |
| Save and open the native result in fresh processes with the provider absent. Host actions with guest permission `none`. | DC-11. `file_save` in `crates/engine/src/cmd/file/save.rs:19–76`, `file_open` and `read_document` in `crates/engine/src/cmd/file/open.rs:72–86,121–125`, and `write`/`load` in `crates/format/src/lib.rs:36–60,88–110`. The writer compacts assets and rebuilds a typed archive. | Independently parse the closed `.designcraft` archive, then compare the actual reopened native model, marks and composed thread with the retained artifact. No provider dispatch, mark, proposal or live authority is restored. |

**Source gaps.** `ChangeMark` in `crates/doc/src/attrs/enums.rs:89–97` stores
only a mark kind. `changes.list` emits one row per native run, without
an author or group ID. The L2 route must retain one logical native
author-attributed group across dissimilar runs, as required by the text
contract. It cannot claim that the mark union alone proves the group.
`smart_reflow` in `crates/engine/src/lib.rs:1031–1119` is a void success pass.
It handles the primary story's automatic page creation/removal and ignores
one autoflow result at line 1094. It is a seam to extract, so a returned
mid-reflow failure requires an adapter hook and a fallible private composition
path. The pin has no such proof. Desktop IME enters through `ime_event` in
`crates/ui-egui/src/canvas/ime.rs:57`. The headless `ime` path is in
`crates/mcp/src/headless.rs:228–251`. Both are inputs to a future shared
composition guard. [Text contract](../../../document-api.md#75-text) · [Tracked change contract](../../../document-api.md#deciding-tracked-changes) · [DesignCraft obligations](../../../apps/designcraft.md#7-required-changes-to-the-app)

## Acceptance contract

**Paper.** Use P07's projection, finding and review oracles and boundary
receipts for the common behavior. Keep the canonical tuple exactly as P07
defines it, including the rule, evidence range, absence of related ranges,
and one empty-fragment replacement. Use its per-byte style and tracked-range
comparison for native adoption. The frozen P07 source is
`plugins-home@a5b1559a0157:docs/system/plan/work/P07-wordcraft-gates/report.md`,
SHA-256 `508a7ca202ac7f88099689d7fd558816d33502b75f70fc0becc21a63825287ad`.
The following requirements add the DesignCraft layout and the RB11/RB12
discriminators. [P07 oracle](../P07-wordcraft-gates/report.md#independent-oracle-paper) · [P07 receipts](../P07-wordcraft-gates/report.md#boundary-receipts) · [RB11](../RB11-p07-review.md) · [RB12](../RB12-p07-review.md)

**Projection and authority.** A selected story interval may include two frames
with a split between parts of one finding. Obtain scope from the selection
and permitted structure, with zero context. Map native byte ranges to one
logical paragraph exactly once. Check exact guest bytes, flags, legal local
offsets and evidence maps before checking marks and edits. Grant the checker
only the selected bytes and proposal authority. Try direct edit under the
same grant and require `Denied` with the live state unchanged. In the layout
witness the selection ends before overset, so it has a false right flag. Test the
true whole-paragraph flags on separate, fully visible paragraphs. Source
offsets, overset text and the withheld twin contents stay with the verifier.
A viewport cut with a missing neighbor may have one or both flags clear.
An atomic field or omitted range creates a barrier. Test projected structure
and marks for both hidden twins, and retire a pending review if only its first
word becomes protected. [Text projection](../../../document-api.md#75-text)

**Layout reference.** Before dispatch, assemble two immutable native models
in the harness from the fixture source. Keep the first as the original. In the
second, apply just the oracle deletion to the native per-byte mark map and add
the one native logical change with the fixture author. Preserve original bytes,
all other formatting, references and IDs. The harness constructs this model
directly without running the candidate edit, its adapter or any guest code.
Freeze a known-good reference composer build and run full `compose_story` on
each independent model in an isolated process with cold font resolution and no
incremental composition trace. Compose all frames from the story start. For
this restricted plate the independent cell-width oracle below also checks
painted word placement and overset. Validate the cold control against that
arithmetic before invoking the system under test. The cold reference shares
native shaping and line-break semantics. It independently tests whether the
host composes the right version at the right boundary. It does not certify
the compositor for typography beyond these fixtures.

Freeze exact font bytes and face indices (see witness), face mapping and
shaper/composer versions. Require exact faces with no ambient substitute.
Freeze locale, script, bidi policy and paragraph direction, feature flags,
axes, sizes, line-break mode, kerning, leading, hyphenation, grid, geometry,
measurement and baseline origin. Manual frames keep fixed positions and
sizes. Disable automatic page growth, auto-size, columns balancing, wrap,
optical alignment, justification, line and paragraph keep rules for the
witness. Preserve tracking. Compare the actual native composed object used
by each route while the original cached layout is warm. Capture it before
querying a helper that could force a fresh compose. Do the same through Undo,
Redo and reopen. Require the expected layout revision for that actual
committed snapshot. Canonicalize process-local IDs to fixture keys. Compare
thread order and page/frame keys, frame box, native frame byte coverage and
all ordered lines by column, source range, visible clusters with original byte
locations, and owner-local baseline endpoints. Use integer micro-points
(round once to the nearest 0.000001 pt) in the frozen numeric profile. Compare
the overset flag, first unplaced admitted source byte, and exact unplaced
suffix in the trusted observer. Also compare last-frame visible line contents
independently of the overset field. Require the native overset indicator
and Review navigation to agree with the observed layout. Positive controls
change the last frame and overset. One clears the overset. One shifts its
first byte while leaving a tail. A test that only reads `story.get` or
recomposes the adopted model itself as the observed result can miss stale
presentation. [Layout read contract](../../../document-api.md#75-text)

**Adopt, history and failure.** Inspect the private draft after recording the
native mark and the candidate selection and before publication. The live
document, selection, history, revision, dirty/save state, layout and
publication records still match the baseline. Normal Accept marks exactly
the selected overlap as one native deletion by the fixture's host user and
places the caret at the start of the deletion, with the applicable native
frame and affinity. Compare the underlying bytes plus the exact native
author, range and group from the model and review data. Distinguish a
display overlay from saved native state. Native Undo restores the pre-accept
document, selection and layout. One Redo restores the adopted counterparts.
Live revisions and layout generations follow the host's normal Undo/Redo
advances. Old acceptance identities stay retired. Immediately after native
typing in a separate paragraph, accept a current review. One Undo leaves the
typed character in place. The second Undo removes it. Two Redos restore both
actions. Barriers establish the action order, with no wait for a coalescing
timer.

Run a separate failure branch from a baseline with a nonempty, distinguishable
redo entry. Create the entry by making then undoing a known native edit in a
non-target story. Observe its snapshot and selection before the test. In the
attempt under test, record that the actual draft-native change has written the
proposed tracked range and moved the candidate selection. Stop the regular
reflow path after at least an earlier frame is computed but before the final
frame and overset result are available. Inject a unique typed returned error
there. Bind those milestones to the same attempt with barriers. Require the
injected error at native Accept and compare to the state immediately before
the attempt. The equality includes every story, track group, thread/page,
selection and affinity, undo and redo entries and their order, dirty/save and
committed layout state, pending IME and its native history join, scheduled
autosave, committed observer events and document command journal. Observe
attempt-time publication as well as settled state. Drain known queues at driver
barriers. Require zero provisional edit events, journal entries or writer
requests. A diagnostic error receipt is expected. Verify redo by playing the
original sentinel forward on a separate observation branch. Retry from a
fresh current review with injection disabled and require the normal success.
Show the production review dispatcher and checks are otherwise the same.
A typed early refusal alone cannot pass the fault case.

**Persist.** Save to a closed native `.designcraft` ZIP. Freeze the schema and
save options. Use the same native filename in independent roots to avoid a
title-only diff. Include an opaque v6 record and a referenced embedded asset
on a different page. Compare retained entries by name and exact uncompressed
bytes. Require the other parts to equal the independently edited native
control after decoding, with only documented save stamps normalized. The
ordinary native writer renders page 1 for its preview at a 320 px long edge
(`crates/engine/src/cmd/file/bytes.rs:75–88,115`). Freeze those settings and
require the same preview entry and pixels when the reference renders it.
Decode the actual closed file with an
independent reader. Require the underlying native text bytes, tracked group,
logical deletion and its author in the file. End the process that performed the
edit. Open those exact bytes in a fresh desktop process and a fresh headless
process with the package uninstalled and no recovery entry. Check the same
tracked state, final reading stream, line layout and overset. Observe zero
guest dispatches and no findings, reviews or reusable approvals. A reopening
test based on an old tab, a history object, or only the final visible text
could accept an untracked save.

**Receipts and routes.** Apply P07's boundary receipts to each credited
installed desktop and headless route. Before drawing, freeze kit and
package/module digests, hosts, drivers and driver hook, the oracle and
constraints, exact fonts and shipping authorization policy. Record Rust
`char::UNICODE_VERSION` for the guest and oracle and require agreement.
Distinguish the **attempt** from its check request, lazy-resolution request
and acceptance identities. An independent verifier captures the exact bytes
at each actual dispatch, reply, displayed diff, draft and adopted native
snapshot, normal layout consumer, writer input, closed file and reopen read
as applicable. It recomputes SHA-256 and matches digests, receipts and
canonical contents to the same route, target and attempt. Require every
applicable stage exactly once per call or native action, with explicit
absences for refusals. Reject omitted, duplicate or unmatched records.
Failure receipts bind the actual injected stage and both compared state
snapshots. Hash equality for identical content cannot detect identical
bytes relabelled before the independent capture. Compare attempt identity
at live admission even when all content and authority are equal. A guest
may memoize the semantic result if it reconstructs current request-bound
evidence and fixes. A second frozen lazy test subject uses the same rule
with a lazy replacement key. Only its `resolve` exercises pending lazy
fixes. Keep its digests and receipts separate from unchanged DoubledWords.
The row binds the exact UTF-8 bytes from the `## Acceptance contract`
heading through the byte before `## Validation` in this report.
[Adapter request lifetime](../../../adapter.md#510-per-keystroke-providers)

## Held draw and feasibility seed

**Paper.** For qualification, draw only after freezing the subjects above.
Record the seed, expanded fixture, private source maps and action order.
Independently permute paragraph order and race branches, select different
three-letter prefixes and tail words, offsets (1–12 ASCII bytes before the
supplementary scalar and before the decomposed prefix), distinct style
canaries, target tab, and which overlap goes first. Keep the structural
constraints below in every draw. Start branches from the prescribed
baselines and keep their explicit positive controls. Use the same
fixture keys and source bytes in both editors for the common tests. Keep
native line coordinates and process-local handles local to each editor.

**Explicit witness seed `P08-1213-oak-ash-07`.** The tables below are the
expanded seed record. Use the listed order on desktop and reverse
independent branch order on headless. The reviewer must make a fresh draw
for qualification. Use mono JetBrains Mono Regular at 10 pt, face index 0,
from the pinned `assets/fonts/JetBrainsMono-Regular.ttf`, SHA-256
`2e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1`.
Witness aux faces are Noto Sans Hebrew Regular and Noto Color Emoji, both at
index 0, with observed file digests
`0cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee`
and `15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44`.
They qualify fixture construction only after native face resolution matches.
The layout witness uses only the pinned mono face. At 10 pt all used Latin
lowercase letters and space have 6 pt advance. Fixed first baseline 10 pt,
explicit leading 14 pt, zero insets, 18 pt frame height. Use left alignment,
greedy single-line breaking with unscaled spaces and no kerning or ligatures.
One line fits: its baseline plus 3 pt descent is below 18 pt and the next
baseline would be at 24 pt. Put F1, F2 and F3 on page keys P1, P2 and P3 with
top left at (36,36) pt on each page. Their widths are 75, 51 and 51 pt.
Use style color IDs red, green and blue for the three repeat words, with
two distinct colors for the intervening spaces. They leave advances equal.
The footer in a different story is retained and has a pre-existing revision.
Capture the linked page and frame records unchanged. Keep both layout
controls on each draw. In varied draws with a different number of prefix
words, F1's width is 6 pt times its required cell count including one
trailing space, plus 3 pt. F2 and F3 retain 51 pt widths. Wrap and
overset properties are admission checks against the frozen reference.

| Witness | Required exact outcome or constraint |
|---|---|
| Main story `oak ash the the the elm fir yew`. Select bytes [0,27) in frames F1–F3. Use overlap 1 then 2, on separate copies. | `(a,b,c)` = (8,11,15), (12,15,19). Overlap 1 crosses the F1/F2 boundary. Before, visible words by frame are `oak ash the / the the / elm fir`. Overset starts at source byte 28, suffix `yew`. After either choice the words are `oak ash the / the elm / fir yew` and overset is empty. The tracked byte interval distinguishes the two identical final reading streams. The old F3 has `elm fir` and lacks `yew`, even if the other frames were refreshed. |
| Same plate with ` dog` added after `yew`. | The first overset byte moves from 28 to 32, suffix `yew dog` to `dog`. The post-edit F3 must still draw `fir yew`. An implementation blindly clearing overset on success fails. |
| Change `the` at [8,11) to `one` with the same-length, unequal-folded token. | In a driver-owned clone, substitute evidence at the same live document/target, public revision, story cache counter, generations, layout stamp, selected byte span and deletion bytes. Observe those equalities in the actual admission states. The old [11,15) review gets `StaleRevision` and zero further changes. The fresh list has only (12,15,19). Its review applies once. The frozen driver hook injects the snapshot into the actual admission path. A shipping-equivalent replay with the hook absent remains open at the pin. |
| Whole and clipped `the the` from `the theater` and `breathe the`. Bare `the the` and interior ` the the ` with both flags clear. Repeat both under a grant withholding paragraph structure. | Whole produces (0,3,7), left-only, right-only and neither bare variants are empty, and (1,4,8) survives with both flags clear. Include a second unadmitted story `skip skip`; no window, mark or fix may name it. The first two positive calls to the same instance have different canonical tuples. |
| `retina 🙂 Ink ink`, `xy e\u{0301} café café`, `été été`, and LTR `id ` / RTL `שלום שלום` / LTR ` go`. | Full tuples at (12,15,19), (7,12,18), (0,5,11) and (3,11,20). Give the two RTL words different fill and accept this hit in a separate clone. Verify exact logical deletion [11,20) and group; visual order can delete the wrong styled copy while keeping the same visible word. |
| `is is the the` and `10 10 ink ink`. Separate paragraphs `x x id id`, `é é id id`, `the, the, id id`, `Été été id id`, `cafe\u{0301} cafe\u{0301} id id`, and `α\u{0345} α\u{0345}`. | Whole-list comparison. The two-letter and numeric positives catch three-scalar and alphabetic-only gates. Both one-scalar repeats are empty for their token. A byte-length test flags `é é`. Punctuation, non-ASCII case-fold and normalization shortcuts add hits. U+0345 is alphanumeric under the frozen tables, so the last paragraph has (0,4,9). |
| For each separator tab, two U+0020, U+00A0 and U+2009, use `the<separator>the id id`. Also use `red  red x\tthe the\u{a0}x ink ink\u{3000}x`. | A negative between equal eligible tokens plus a valid finding after it. The final paragraph includes positives immediately after a tab and immediately before U+00A0 and U+3000. ASCII-only whitespace tokenization fails. In the pure scan, also use all 24 non-U+0020 whitespace scalars from Unicode 17.0.0 as interior separators and as outer boundaries. Native typed paragraph breaks stay outside single-piece host fixtures. |
| Two twins of `go go the <omitted>the end`, with hidden native conditional spans `HID` and `private17` (`Document::conditions_hide`, `crates/doc/src/lib.rs:262`). Protect only the first word on another valid review. In `is is the the ink ink`, inject one protected native custom text variable between `the ` and `the` (`var_char`, `crates/doc/src/vars.rs:8–15`). | Both visible pieces and roles are equal across twins, with (0,2,5) on the left only. Concatenation would falsely add (6,9,13). Send no hidden span length or original offsets in guest data. With the atomic field, keep `is is` and `ink ink`, lose the middle repeat and expire its review. Compare exact post-setup state on stale review. On a separate copy lock just F3 before dispatch, admit the positive evidence and require `Locked` at the expanded-effect gate with no changes. The unlocked copy still adopts once. |
| `red red red red red red`, then pages containing 129 and 130 copies of `été`, single U+0020 between copies, no extra whitespace. | A normal list of 5 findings. All 128 findings on the 773-byte page (last triple (762,767,773)). On the 779-byte page require `TooLarge` and zero partial marks/fixes. Non-finding budgets are nonbinding. Layout these controls in separate fully visible paragraphs with no page subdivision of the admitted provider response. |
| Start each refusal branch with a valid current positive. Native edit a disjoint footer, switch to an identical tab, select away and back, revoke and restore read, and change protection in separate clones. On each selection and grant branch, hold an eager check, then independently hold a lazy fix resolve from the frozen lazy subject. | Original evidence receives `StaleRevision` or `StaleAnchor` at admission as appropriate, or an already retired route yields the recorded typed refusal with no stale display. Retired input never yields a result, Review diff or edit. Compare the state after the setup action, then project and review afresh. This slice uses exact revision admission even for a disjoint native edit. |
| Refresh A then B on one instance with the same document, revision, selection, scope, grant generations, flags, bytes and result. Retire A, deliver its authentic reply and receipt at B's live admit point while B is pending, and then release B. Repeat the challenge at the adoption boundary with A's retired approval and B's current review. | Different request identities, actual live refusal of A and no mark, diff or native change on A. Only the genuine current B succeeds. Also substitute an authentic foreign-scope receipt with identical guest bytes. Check receipt fields and native matches separately. A same-bytes, same-scope cache guard cannot pass both substitutions. |
| Pending replacement preedit `zen zen` intersects the reviewed target. Cancel and commit on separate copies, and invoke the real IME gate on an otherwise-current attempt. | Deferral, zero exposed preedit bytes, typed `Busy` at the otherwise-current gate, intact IME/typing history and no premature publication. Retired attempts stay inert on cancel and commit. After native commit, check newly admitted bytes against the oracle and require a new review. A case already stale for another reason cannot claim this observation. |
| In a different paragraph type `z` and immediately review the current layout target. In the fail branch edit the foil footer to `redo-mark`, Undo that edit, select the thread and review again. Start the failure when the draft mark and caret changed and F1 has composed, before F3 finishes. Use one independent fresh positive retry. | Two independently reversible actions in the typing branch. In the failure branch, native selection before the attempt is a range with distinct anchor and focus and redo contains the foil document. On injected error the live comparison is exact, including the ability to replay the original foil redo. Reflow-only caches and partial annotations cannot survive. |

**Measured witness scope.** The scratch model reads the exact native font
metrics, then derives line word order and overset without native code. The
space advance and three width/height calculations show that the layout
constraints can coexist with the exact scan ranges. The rest of the seed
uses independent copies with the shared document and authority fixtures.
The adapter, authored group, fault hook and actual frozen cold-control
render on an installed host remain pending. Until those exist, exact native
frame ranges, baseline and shaping equality are test requirements rather
than measured outcomes. If the cold native control disagrees with the witness,
identify the first discrepancy before testing the candidate. Do not use the
candidate to supply its own expected result.

## Fixed cases, nulls and open gates

| Clause | Wrong implementation rejected | Do-nothing outcome |
|---|---|---|
| F1. Cross-frame find and positive adoption, both overlaps, fresh reopen. | Frame-splitting dispatch misses the first finding. After a correct edit, keeping just F3 from before changes its painted word sequence and leaves the wrong overset. A run-only overlay or untracked save fails the independent native archive read. | null: no finding, no marked deletion, F3 shows `elm fir` and `yew` stays overset. |
| F2. Returned fault, redo witness and clean retry. | A host that only restores text leaves the new selection or consumes the redo entry. A host that briefly publishes then compensates fails the event/journal observation. | null: no bound returned failure after a private draft change and no accepted fix on retry. Unchanged state alone cannot pass. |
| F3. Changed source evidence and retired same-scope delivery. | A guard compares only the story revision or deletion bytes. An authentic retired reply can also pass hash and scope checks without an active-request check. | null: no current mark, trusted diff or one applied deletion in the live control. |
| Held. Full seeded route comparison. | Adds detection for projection leaks, malformed or truncated tuples, obsolete lazy fixes, visual-order RTL edits, joined typing, dropped saved parts and a falsely cleared residual overset. | null: positive findings, review and newly saved redline are absent, and the committed thread and native file are still pre-edit. |

| Proposed gate | Coverage and open work |
|---|---|
| `TP-DC/TX-R1` | The selected cross-frame checker, private adoption, whole-thread compose and overset, fault atomicity, native history and provider-absent reopen. Open L0 Preserve, Trust and local install, v5/v6 retention and old-reader refusal, recovery paths, L1 frozen effect through screen/still/PDF, L2 tracked author/group and fallible composition, then real driver and independent-reader evidence. Fixed-frame compose has no pagination churn. Automatic primary-story page creation/removal needs its own proof. |
| `TP-PAIR-DC/TX-R1` | This row binds the DesignCraft half on UI and headless, with independent grants, exact same checker and kit digests and shared canonical text keys with P07. Both installed runs, lazy test subject, V1/V2 runner, and pair-level replay remain open. Do not count a moved cell projection on this body-story fixture. A supported moved-cell replay needs its own trace, or record `missing:designcraft-moved-cell-projection` at the offer. No credit for common EffectCraft provider, WordCraft, arbitrary regex sessions, grammar quality, catalogue merge, reporting or guest network. |

## Validation

**Measured, 2026-12-13 17:06 UTC.** Both required validator commands exited
0 against `~/.cache/p08-1213/`. `--gates designcraft` reported 100 rows,
98 partial (including this conversion), 2 blocked and 0 repeated nulls.
It found one binding for each of the two labels. `--hash designcraft DC063`
returned FNV-1a 64 `2189aa47b0cc9a6c`. The other 99 join rows are
byte-identical to the installed input. The manifest and study here are the
proposed versions. [Study copy](designcraft.tsv#L45) · [Gate manifest](gates-designcraft.tsv)

**Measured, scratch Rust 1.99.1 with Unicode 17.0.0.** The independent font
inspection found 1,000 units per em, 600 units of advance for the used ASCII
letters and space, and a 300-unit `hhea` descent. The arithmetic model
confirmed both accepted overlaps on each of the two layout plates. The old
F3 line and first overset byte differ independently from the reference in
all four comparisons. The fixture range checks included the 128 and 129
finding inputs and all 24 non-U+0020 whitespace scalars. This ran without
building DesignCraft. Actual native layout, attributed tracked adoption,
mid-reflow rollback and provider-absent reopen require the live adapter and
drivers. The Exchange listing's named feature behavior remains unverified.
