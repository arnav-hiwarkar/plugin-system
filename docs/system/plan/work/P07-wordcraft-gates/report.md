## Round 13 · 2026-12-13 UTC

**WC002 · `67ad21b0fd283454` · partial+converted.** The study copy changes only
[WC002](wordcraft.tsv) of 100 rows. Its [manifest](gates-wordcraft.tsv) binds 3 gates
to correctness review RB203 and recomputation review RB204. The
[companion study](../P08-designcraft-gates/report.md) carries the same C1 change.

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

### Regression checks

**Measured model.** With the rebuilt probe, `check13.py` ran `--r13`, the
two named faults with and without ablation (exit 101 and 0) and `--r12`,
whose log is byte-identical to round 12's `r12.log`. `check13r12.py` ran the
six round 12 faults: each exits 101 and each ablation exits 0. `check11.py`
reproduced the 11 round 11 faults at their round 11 counts, with the map and
no-map models at 0. `check_inherited.py reference prior new` reproduced the
logged round 10 observations, the 85 inherited faults and the 29 round 10
variants with their ablations. The round 13 changes only add requirements, so
none of these can start passing. The new faults `fullwidth-fold`, `fullwidth-letters-only`, `fullwidth-digits-only` fail and their
ablations pass. Their pass probability on these deterministic comparisons
is 0, below 0.05.

**Rules.** Amended X70: (2) and (3) are unchanged, since no tie or neighbour
operand moved. (4) every new clause is a fixed piece or sequence with a printed
expected outcome. (7) the fault catalogue never admits or rejects a draw, and
admission still reads only H legality and change in the independent semantic
reference. X71 axis pairs, X66, X67 (1)–(18), X69, MX1 and MX3 keep the round
12 measurements and limits. Native credit for the new pieces still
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
and 56 → 57, as in rounds 11 and 12). `WC002` hashes to `67ad21b0fd283454`.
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

**WC002 · `4de8f1e1170a8860` · partial+converted.** The study copy changes only
[WC002](wordcraft.tsv#L2) of 100 rows. Its [manifest](gates-wordcraft.tsv) binds three gates
to correctness review RB183 and recomputation review RB184. The
[companion study](../P08-designcraft-gates/report.md) carries the same E3, C1 and C5 changes and the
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
`upper-ascii-fold`, `lower-ascii-fold`, `combined-review-cap` fail and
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
`seams 780 verified`. `joins docs --gates wordcraft` failed for the two missing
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

**WC002 · `776caa65168e1af3` · partial+converted.** The study copy changes only
[WC002](wordcraft.tsv#L2) of 100 rows. Its [manifest](gates-wordcraft.tsv)
binds three gates to correctness reviews RB156 and RB157. The
[companion study](../P08-designcraft-gates/report.md) uses the same checker and gives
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

**WC002 · `60f82b9b506a213d` · partial+converted.** Only [WC002](wordcraft.tsv#L2) changed
in this 100-row copy. The [three bindings](gates-wordcraft.tsv) request independent
correctness reviews from RB129 and RB130. This is a proposed gate. No live run
or acceptance is claimed. [Companion report](../P08-designcraft-gates/report.md)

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

**WC002 · `c32e11bc45b9e875` · partial+converted.** Only [WC002](wordcraft.tsv#L2)
changed in the study copy. Its [three bindings](gates-wordcraft.tsv) await RB103
and RB104. This round answers [RB79](../RB79-tp-review.md) and
[RB80](../RB80-tp-review.md). Both were present before writing. It follows
amended X70 and X71 ([ledger](../../LEDGER.md)). Six clauses are new: E1–E5 and
Xh. C2 and Xw changed. The other 20 clauses and the null are byte-identical to round 8.
[DesignCraft companion](../P08-designcraft-gates/report.md)

### Closures

| Finding | Closing enumeration | Wrong implementation (measured in the model) |
| --- | --- | --- |
| RB79 §1 · one evidence edge checked | E3: both edges, from White_Space and from paragraph end, to every class representative including `a`, U+0027, U+002D, U+0020 and the paragraph end | A guard that checks the bytes and the right role. It fails first at `b the the` → `bathe the`. |
| RB79 §2 · same ID, both ranges move | E5's same-ID arm, plus an ID-only arm, beside R's Next | A guard that checks the ID and the live record for that ID. It continues on the same-ID arm. |
| RB79 §3 · character style under paragraph style | E4: all 21 level pairs in both orders, and a warm ProbeChar edit with Undo, Redo and Undo | A resolver that ranks paragraph styles above character styles for noProof. It fails at pair copy 27. |
| RB79 §5 · one-sided sweep | C2 runs all three shapes over every scalar. Xw adds `the the`+U+3000+`x` → U+200B → back | A right scan that also ends tokens at U+200B. It fails the new Xw walk and C2's third shape. |
| RB80 §1 · extender swallowed after White_Space | E1: all 414² class pairs in three positions, plus every White_Space × Grapheme_Extend pair | It fails first at `x`+U+0009+U+0300+`the the`. |
| RB80 §2 · UTF-16 units as byte offsets | E2: four units on a prefix where all four differ, both entries, every offset field, and every class and class pair as a prefix | A resolver that counts UTF-16 units. It fails at (8,11,15). |
| RB80 §3 · word interior never changed | Xw changes each byte of the middle word of `the the the` in turn, then returns it | A comparator using length, first and last letters. It fails at byte 5. |
| RB80 §4 · right flag survives a White_Space neighbour | E3 inserts U+0020 at the end and deletes to a paragraph end | It fails at `the the x` → `the the`. |
| RB79 native boundary | E5 extends trace-only credit to every R and E5 arm until `obs.handoff@1`. It binds `obs.native_state@1` at both barriers separately. | Paper. |

RB79 asked for a sentence break before C2's typed sweep and RB80 asked to move
Xw's middle-fix sentence. Both edits are made. RB80's P3 example
`🙂 the the the` is replaced by E2's 19-byte piece, whose prefix separates all
four units. E2 also runs every 4-byte class as a prefix.

### Prior closures

All 76 round-8 wrong implementations still fail at their recorded assertions.
They cover RB11–RB16, RB25–RB26, RB35–RB38, RB58–RB59 and RB66–RB67. RB35–RB36
concern VC010. C1, C3–C6, P1–P3, R, H and X are byte-identical. The probe
recomputed C1–C5 and replayed the eight draws with the round-8 counts:
4,230,144 WordCraft and 25,920 EffectCraft admission comparisons, 124 and 76
edit, Undo and alternate deliveries, 14 forks each, and 96 and 48 return
deliveries.

### X70 amended and X67

| Rule | This row |
| --- | --- |
| X70 (1) geometry | No geometric output. |
| X70 (2) values | Text has no value range. E2's units are a closed set of four. |
| X70 (3) conversions | The only conversion is byte offset to unit. E2 enumerates it per class and class pair. |
| X70 (4) cache tiers | Unchanged from round 8: the warm sink and guest cache in X and Xw. Xh adds every history command. |
| X70 (5) provenance | R and E5 native credit wait for `obs.handoff@1` and `obs.native_state@1`. C4 waits for `obs.guest_work@1`. |
| X70 (6) positive control | The model reference passes every enumeration. The pinned host is unrun. |
| X70 (7) typed catalogue | The 85 faults are killed by fixed witnesses alone. No draw is conditioned on them. |
| X67 (1)–(4), (6)–(8), (12) | X is unchanged. Xh adds fixed Redo and multi-step history before the walk. |
| X67 (5), (9)–(11), (13)–(14) | Xw keeps the 1–4 byte moves and both mask sets. It adds two equal-length exchanges and three interior changes, each with a return. |
| X67 (15)–(17) | Producers, stored outputs and W2's reader fields are unchanged. |
| X67 (18) | Exact bytes and tuples; no rounding applies. |

### MX1 coverage

| [Class](../MX1-finding-classes.md#findings-by-class) | Observation or limit |
| --- | --- |
| 1 · Known fixtures | Eight post-freeze H/X draws. The fixed families are now complete over their axes. |
| 2 · Omitted key input | E4 sets every level alone and in pairs. Warm table-style edits remain uncredited. |
| 3 · Partial refresh | Xw checks both ends of each moved hit. No warm occurrence edits two gaps. |
| 4 · Restored counter | Xh issues Undo, Redo and multi-step history on each class. |
| 5 · Poisoned draft | R's draft-only and E5's arms stop before publication. |
| 6 · Damaged cached return | O and R check all raw fields. |
| 7 · Blind edit | Each new edit changes one exact observation. |
| 8 · Rounding grid | Exact bytes only. |
| 9 · Tolerance | Exact offsets. E2 forbids every other unit. |
| 10 · Missing boundary | C2 covers every scalar in three shapes, E1 every class pair, E3 every neighbour class. |
| 11 · Logger for consumption | Native guard credit waits for `obs.handoff@1`. |
| 12 · Guard skips value | E3 covers both edges and E5 the ID, the range and both. |
| 13 · Route or reopen source | Desktop, headless and L2 as declared. W2 fresh reopen. |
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

**WC002 · `84680b8c6a12f552` · partial+converted.** Only [WC002](wordcraft.tsv#L2)
changed in the study copy. Its [three bindings](gates-wordcraft.tsv) await RB79 and
RB80. This round answers [RB66](../RB66-tp-review.md) and [RB67](../RB67-tp-review.md).
Both reviews were present before writing. Six clauses changed: C2, C6, P1, P3, R
and Xw. The other 16 clauses are byte-identical to round 7.
[DesignCraft companion](../P08-designcraft-gates/report.md)

### Closures

| Finding | Row change | Wrong implementation in the model (measured) |
| --- | --- | --- |
| RB66 §1 · R approves any consistent choice | R adds one warm copy per native adoption route. After genuine approval of overlap one, the host Review's own Next moves the whole current item to overlap two. Approval one, request, grants, document, native selection and generations stay fixed. Trace and native Conflict are required. | A guard that checks the five live values agree with each other and that the approval's visible text matches. It agrees with the correct guard on all 10 round-7 R trials. On the whole-item switch it continues, because both deletions leave `the the`. The correct guard returns Conflict. |
| RB66 §2 · boundary roles unchecked | P1 adds a separate whole `the the` with (0,3,7) staged. The snapshot hook inserts `ater` at byte 7. The result must be StaleRevision. A fresh [0,7) dispatch has (true,false) and gives `[]`. | A revalidation that compares evidence bytes only. It returns StaleRevision on the old P1 word change. It continues on `the theater`, where the seven bytes are equal and the right role changed. |
| RB66 §3 · paragraph-chain OR of noProof | C6 adds a deep copy with ProbeParaBase.chr.noProof true and only ProbePara.chr.noProof false, set by `styles.modify`. One native Undo restores the leaf to unset. | A projection that ORs exclusions inside the paragraph chain, then applies direct formatting. It matches the round-7 direct-false and deep-exclusion copies. On the override copy it returns no piece where en-US `[(0,3,7)]` is required. |
| RB67 · U+200B as a delimiter | C2 adds one rule: run `the`+S+`the the` for all 1,112,064 Unicode 17.0.0 scalar values at the typed boundary. Only White_Space delimits. Xw adds a warm U+3000 → U+200B → U+3000 exchange on 13 bytes. | A checker that also splits at U+200B. It agrees on all 72 round-7 C2 pieces. The sweep fails first at U+200B with `[(6,9,13)]` where `[]` is required. The Xw walk would give `[(6,9,13)]` three times instead of `[(6,9,13)]`, `[]`, `[(6,9,13)]`. |
| RB67 · P3 fixture | P3 uses whole `the the the`. Each of its two findings gets a fresh resolve. The held old resolve is the second finding's. Each resolve must delete its own range: [3,7) for (0,3,7), [7,11) for (4,7,11). | A resolver that always builds the first finding's fix. It passes on `the the`. It returns [3,7) for (4,7,11). |
| RB67 · warm default not edited | C6 adds a warm plain Normal copy. `review.language` with default true sets de-DE on a selection in another paragraph, then restores en-US. Dispatch must be en-US, en-US, de-DE, en-US. | A cache that captures the document default once per document. It gives en-US at the edit step. |

**Hypothesis, now measured.** The C2 sweep is one rule rather than a list of
format characters. It decides any per-scalar delimiter predicate, including
U+2060 and U+FEFF, which the probe also checks. A context-dependent predicate
still meets the three-context checks of the 24 White_Space scalars.

### Hard counterexample · the whole-item switch at the pin

**Source.** At `wordcraft@286aa1442625` the native proofing pane rebuilds its
whole form for the next issue (`crates/ui-egui/src/proofing_pane.rs:102–107`,
`SpellingForm::next` calls `Self::new`). Its apply path sends only replacement
text. `crates/engine/src/cmd/review.rs:126–135` finds the issue from the current
selection. Commands enter through `Session::run` at
`crates/engine/src/session/run.rs:77`. The plugin-finding Review is host code in
the kit. The clean kit `plugins-craft-extensions@7c9c70be34e1` has only
`ext-core` and `ext-store`, so no host Review exists at either pin.

**Paper.** The switch uses the host Review's own Next, as in C5. The runner holds
the post-approval pause before `Session::run`. Approval one is the genuine
approval, so nothing is forged. The native result needs the live approval tuple
at readmission. [RN2 closure 22](../RN2-runner-contract.md) is Blocked for this
reason: the selected finding, approval and draft are not a bound guard operand
at the pin. The row therefore credits only the trace Conflict now. Native credit
for the whole-item switch waits for `obs.handoff@1` at readmission. The same
operand governs the other live switches in R.

### Fixture sources

**Source.** At `wordcraft@286aa1442625`, `styles.modify` registers as a mutating
command at `crates/engine/src/cmd/para.rs:250`. `modify_style` overlays supplied
character properties at `crates/engine/src/cmd/para/styles.rs:436–456`. It can
set `noProof` false but cannot clear it, so the row restores by one native Undo.
`crates/doc/src/resolve.rs:343–356,438–457` and
`crates/doc/src/props/char_props.rs:588–604` apply the paragraph chain root
first, and a supplied false replaces true. `review.language` with
`default: true` writes `default_chr.lang` at
`crates/engine/src/cmd/tools/actions.rs:48–56`. It also applies the language to
the current selection, so the row puts that selection in another paragraph.
Normal follows the default only if it names its own language. C6 already
requires Normal and the target runs to have none. P1 inserts through the
frozen driver hook. `text.insert` with `raw: true` registers at
`crates/engine/src/cmd/text.rs:24–27`.

**Measured.** Rust 1.99.1 reports `char::UNICODE_VERSION` (17,0,0). There are
1,112,064 scalar values, 25 White_Space scalars and 24 besides U+0020. U+200B,
U+2060 and U+FEFF are neither White_Space nor alphanumeric. `the`+U+200B+`the the`
is 13 bytes. Its oracle result is `[]`.

### Prior closures

All 68 round-7 wrong implementations still fail on the new row at their recorded
assertions. They cover RB11–RB16, RB25–RB26, RB37–RB38, RB58 and the inherited
classes listed in round 7. RB35–RB36 concern VC010. The RB59 recomputations of
C1–C5, the controls, Xw and the two seed records are unchanged: those clauses
and the draw inputs are byte-identical. The probe recomputed C1–C5 and replayed
the eight draws with the round-7 counts.

| Review | Still decided by |
| --- | --- |
| RB58 §1 | C1's 31-byte paragraph, unchanged. |
| RB58 §2 | R's candidate, diff and draft substitutions, unchanged. The whole-item switch is added after them. |
| RB58 §3–§4 | C6's direct-false copy and warm base-language edit, unchanged. The paragraph override and warm default edit are added. |
| RB59 | C1–C5, Xw and the H/X records, unchanged. |

### X67 amendments (1)–(18)

| Amendment | This row |
| --- | --- |
| (1)–(4), (6)–(8), (12) | X is unchanged: closed inputs, sink restores, own unchanged hit, drawn order, eight admitted draws, forks and reverse returns. |
| (5), (9)–(11), (13)–(14) | Xw keeps the 1–4 byte moves and both mask sets. The new U+200B exchange is a fixed equal-length step with a return. |
| (15) and (17) | The named producers and stored outputs are unchanged. |
| (16) | W2 still binds each reader-consumed field. |
| (18) | Text uses exact bytes and tuples. No rounding rule applies to this row. The DesignCraft row now carries the tie test for its layout coordinates. |

### MX1 coverage

| [Class](../MX1-finding-classes.md#findings-by-class) | Observation or limit |
| --- | --- |
| 1 · Known fixtures | Eight post-freeze H/X draws. A finite fixed family can still be recognized. |
| 2 · Omitted key input | C6 now edits the base language and the document default on warm copies. Table-style definitions on the stationary cell are still not edited warm. |
| 3 · Partial refresh | Xw checks both ends of each moved hit. No warm occurrence edits two omission gaps. |
| 4 · Restored counter | X forks are unchanged. |
| 5 · Poisoned draft | R's draft-only and whole-item trials stop before publication. |
| 6 · Damaged cached return | O/R check all raw fields. |
| 7 · Blind edit | Each new edit changes an exact observation: tuple, role or language. |
| 8 · Rounding grid | Exact byte inputs only. |
| 9 · Tolerance | Exact offsets. W2 exact decoded channels. |
| 10 · Missing boundary | C2 now covers every scalar. P1 now changes a boundary role outside the evidence. |
| 11 · Logger for consumption | R requires observed operands. Whole-item native credit waits for RN2 closure 22. |
| 12 · Guard skips value | R adds the coherent whole-item switch. P1 adds the role-only change. |
| 13 · Route or reopen source | Desktop, headless and L2 as declared. W2 fresh reopen. |
| 14 · Unchecked field | O fixes all finding fields. P3 now fixes which finding each resolve serves. |
| 15 · Undeclared operation | `document.read` for check and resolve, `document.propose` for the reviewed deletion. Fixture edits are native. |
| 16 · Oracle outside row | All new expectations are inline. |
| 17 · Joint replay | The probe replays the eight recorded draws. |
| 18 · Ambiguous semantics | C2 states the delimiter rule. P3 names its finding. |
| 19 · Indistinguishable algorithms | The six closures above each separate a named wrong implementation. |

### Measured checks and open proof

**Measured.** The scratch probe is `~/.cache/p07h-1213/round8`, a copy of the
round-7 probe with a new `src/r8.rs` and additions to `src/wc.rs`, `src/dc.rs`,
`src/round.rs` and `src/main.rs`. The copies of `~/.cache/p07g-1213/probe` and
`round7` under `~/.cache/p07h-1213/` are byte-identical to their sources. Rust
1.99.1 built it with `cargo build --offline -j 3`, TMPDIR and the target under
`~/.cache/p07h-1213`. The reference passed on the candidate rows in 19 s. It
fails on the round-7 rows at the first missing round-8 phrase. All **76** wrong
implementations exited 101 at the expected assertion: **68 inherited and 8 new**
across the pair (`~/.cache/p07h-1213/mutations.tsv`). The probe read both rows and
checked grammar, phrases and hashes.

| Eight-draw model | Admission comparisons | Edit, Undo and alternate deliveries | Forks | Reverse deliveries | Extra Xw moves |
| --- | ---: | ---: | ---: | ---: | ---: |
| WordCraft checker and Review | 4,230,144 | 124 | 14 | 96 | 1,280 |
| EffectCraft L2 checker and Review | 25,920 | 76 | 14 | 48 | 1,280 |

The draw inputs and orders are the round-7 records (seeds 712130–712137), listed
in the Round 7 section below.

**Measured.** In `~/.cache/p07h-1213/validation8`, `xtask joins docs <copy>`
exited 0 with both rows and manifests installed. Only the wordcraft and
designcraft summary lines changed. `--hash` and the FNV calculation agree on the
hash above. Both `--gates` checks exited 1 without RB79 and RB80 and exited 0
with two scratch stand-ins, which were then deleted. `xtask seams` printed 780
verified.

**Unverified.** These are model and paper checks. No app, guest, recorder, host
Review, cache, IME, writer or reopen ran. The whole-item native guard, the
boundary-role refusal, the 1,112,064-scalar sweep through a real Wasm entry and
WordCraft native adoption remain owed. C4's internal stop still waits for
`obs.guest_work@1`.

## Round 7 · 2026-12-13 UTC

**WC002 · `749be048331b6659` · partial+converted.** The proposal contains only
[WC002](wordcraft.tsv#L2). Its [three bindings](gates-wordcraft.tsv) await RB66 and
RB67. Scratch checks distinguish RB58's passing wrong implementations.
[DesignCraft companion](../P08-designcraft-gates/report.md)

### WordCraft source and C6

**Source.** On `wordcraft@286aa1442625`, `text.insert` registers at
`crates/engine/src/cmd/text.rs:24–27`. Calling it directly with `raw: true`
passes the supplied string to `type_text_effect` and returns before the
automatic edits at `crates/engine/src/cmd/text/autoformat.rs:69–89`.
`crates/engine/src/cmd.rs:365–368,435–446` handles paragraph separators and
vertical tabs. C1 contains none. `crates/doc/src/edit.rs:897–903` delegates to
`Paragraph::insert_text`, which writes these bytes with `String::insert_str`
at `crates/doc/src/para.rs:263–272`. The plain paragraph has no tracked deletion
or object. `crates/layout/src/para/proof.rs:104–129` copies each of its scalars.
The direct command has no preedit, and the desktop and headless routes can
share the stored bytes. At `plugins-effectcraft@c365cc90aa69`,
`crates/engine/src/cmd/layer/contents.rs:292–304` and
`crates/engine/src/cmd/layer/create.rs:161–170` pass the same literal to
`TextDoc::set_text`. Use a plain layer with empty style runs and paragraph
overrides so `crates/keyframe/src/text_doc.rs:885–889` copies the supplied string.
These source paths establish fixture feasibility. Actual checker dispatch is owed.

**Source and measured model.** On the deep exclusion copy, scoped
`review.language` sets direct `noProof` to false over [0,7). Its parser reads
`noProof` and sets `Some(false)` in
`crates/engine/src/cmd/tools/actions.rs:36–43,65–71`. The style resolution at
`crates/doc/src/resolve.rs:438–457` applies direct properties last. The
overlay in `crates/doc/src/props/char_props.rs:588–604` accepts the supplied
false, and `crates/layout/src/para/proof.rs:13–23` uses the resolved exclusion.
The piece dispatches with en-US, flags (true,true) and only `(0,3,7)`. An OR of
inherited true and direct false suppresses it.

On another warm deep copy, `styles.modify` changes only
`ProbeParaBase.chr.lang` from fr-FR to de-DE and restores it. The pin applies
the change and touches paragraph revisions at
`crates/engine/src/cmd/para/styles.rs:436–456,479–481`. Keep the same occurrence,
assigned style, intervening style, runs, text and scope. Prime, hit, edit and
restore dispatch respectively fr-FR, fr-FR, de-DE and fr-FR over [0,7), with
flags (true,true) and `[(0,3,7)]` each time. A cache keyed by paragraph style ID
returns fr-FR after the edit. The control covers this fixed base-language
change and its inverse. [RB58 §3 and §4](../RB58-tp-review.md#3-two-fixed-controls-for-resolved-styles)

**Paper workflow.** A user checks included text, reviews a proposed deletion and
accepts it against the exact live draft. `TextChecker::check` and
`TextChecker::resolve` use `document.read`. Adoption of the offered
`text::ReplaceRange` uses `document.propose`. The app keeps native authority
over acceptance, Undo and Save. The idle guest leaves the text, history and
native artifacts without a plugin deletion. On WordCraft,
`crates/ui-egui/src/proofing_pane.rs:98–124` uses mutable form state.
R observes desktop paint output and the real command dispatcher
`crates/engine/src/session/run.rs:77` under `obs.handoff@1`. Form values are
diagnostic. EffectCraft L2 has checker and Review trace coverage. Native adoption
runs on the WordCraft desktop and headless routes. W2 uses
`wordcraft_pdf::export_and_layout` for the 144 dpi final-view reference
comparison and an independent DOCX archive read.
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
| 4 · Restored counter | X forks A and the last class on WordCraft, and W and the last class on EffectCraft. |
| 5 · Merged history or poisoned draft | W1/W3 checks native history. R checks that a wrong final draft stops before publication. |
| 6 · Damaged cached return hidden downstream | O/R check all raw fields. X links the warm producer bytes to the actual consumer. |
| 7 · Blind edit | X admits only changes that alter an exact observation. C6 changes the dispatched language even when the findings agree. |
| 8 · Inputs on a rounding grid | Xw uses exact integer byte displacements. There is no continuous input grid in this row. |
| 9 · Arithmetic tolerance | O uses exact offsets. W2 uses exact decoded raster channels in the stated profile. |
| 10 · Missing boundary | C1 separates scalar length and eligibility. C2/C3 exercise separators and endpoint flags. C4 checks both sides of the finding limit. |
| 11 · Logger substitutes for actual consumption | R requires observed operands at both ends. C4 names obs.guest_work@1 for the private stop. |
| 12 · Guard skips identity or value | R changes one live operand at a time. P1, P2 and P3 keep source, request and generation challenges. |
| 13 · Wrong route or reopen source | Check WordCraft desktop, headless and EffectCraft L2 as declared. W2 reopens the actual closed bytes in empty fresh profiles. |
| 14 · Unchecked file or canonical field | O fixes all finding fields. W2 binds and mutates each reader-consumed field. |
| 15 · Undeclared operation | Check and resolve use document.read. Reviewed ReplaceRange uses document.propose. Fixture setup and file actions are native. |
| 16 · Oracle outside reviewed row | O/S/R, C1–C6, H, Xw and X remain inline in the hashed row. |
| 17 · Missing joint replay | The Rust probe replays eight exact recorded value sets and orders. R and X require the runner to record its own values and consumed bytes. |
| 18 · Ambiguous semantics | O names logical UTF-8 byte offsets and resolved roles. C1 and C6 explicitly fix the applicable flags and returned fields. |
| 19 · Indistinguishable algorithms | C1, C6 and R separate the new checkers, style rules and guard shortcuts with fixed witnesses. |

### Measured checks and open proof

The row has 19 fixed cases, two held clauses and a final null.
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
| WordCraft checker and Review | 4,230,144 | 124 | 14 | 96 | 1,280 |
| EffectCraft L2 checker and Review | 25,920 | 76 | 14 | 48 | 1,280 |

In the scratch copies, `xtask joins docs <copy>` exited 0 after installing
both rows and their manifests. Only the wordcraft and designcraft summary lines
changed. The independent FNV calculation and `--hash` agree on the hash above.
Both `--gates` checks exited 1 without RB66 and RB67 and exited 0 when two
scratch stand-ins supplied the exact acceptance hashes. They were then removed.
`xtask seams` verified all 780 symbols. The 3 bindings above still need
the named independent reviews.

**Unverified.** The runs exercised the frozen rules and scratch models.
WordCraft native adoption, DOCX reopen and PDF proof, plus the EffectCraft L2
checker route, remain owed. The observable hooks, real cache receipts, fresh native reader state,
actual 31-byte adapter dispatch and Wasm stopping point remain unverified in an app.

## Round 6 · 2026-12-13 UTC

**WC002 · `8d54c4ba64ff370a` · partial+converted.** The new controls distinguish
the faults in [RB37](../RB37-tp-review.md) and [RB38](../RB38-tp-review.md)
in the scratch model. Native acceptance remains open. The [proposed row](wordcraft.tsv#L2)
has 19 cases and two held clauses. Its [three bindings](gates-wordcraft.tsv)
await RB58 and RB59. [DesignCraft companion](../P08-designcraft-gates/report.md)

### RB37 decisions

| Finding | Deciding observation |
| --- | --- |
| F1 · projection uses Normal, only the assigned style or only its parent | O and C6 give the paragraph its actual style. Run both twins with ProbeParaBase one edge away, then two edges away. The French twin dispatches fr-FR on [0,7) and returns only (0,3,7). The noProof twin dispatches nothing and leaves Review empty under S. The second depth catches a parent-only lookup even if the first passes. |
| F1 · default and table inputs | C6 changes the document default on a different selection, leaving the checked Normal paragraph free of overrides. It must dispatch de-DE. The stationary cell takes fr-FR only from the table style. M still refuses a moved cell. EffectCraft L2 checks the French and wholly excluded projections with scoped inputs. Only WordCraft resolves these native styles. |
| Q1 · visible and stored IME ranges interchanged | H retains the drawn cancel trial and adds fixed Delete lengths 4, 8 and 12 bytes. At 8 bytes the visible preedit [4,7) misses the stored window [11,20). The stored preedit [12,15) misses the visible window [3,12). Only a consistent mapping yields deferral and Busy. Keep the prior author and retire on cancel. Tracking-on commit stays open. |
| Q2 · cache observes just the assigned character style and its parent | X-St keeps ProbeChild, ProbeMid, the runs and Paragraph::rev fixed. Changing only grandparent ProbeBase.noProof must remove [4,7) on the first delivery. The inverse edit restores its French role and the hit. |
| F2 and Q3 · DesignCraft roles and revision forks | The companion’s O/C6 and X test these separately. WordCraft uses a global paragraph counter. X forks A and the last class on WordCraft and W and the last class on EffectCraft, once if identical. |

**Pinned paths.** At `wordcraft@286aa1442625`, `crates/layout/src/para/proof.rs:13–23`
takes the paragraph style and optional table characters. `crates/doc/src/styles.rs:824–835`
orders the chain. `crates/doc/src/resolve.rs:343–355,438–457` applies the layers.
Use the resolved tag before converting to a dictionary. The cell uses
`crates/doc/src/styles.rs:471–479,852–876` and `crates/layout/src/table.rs:1838–1848`.
The navigation helper at `crates/engine/src/cmd/review/proofing.rs:43–49` passes no
table data. It cannot supply the cell oracle. The default command also formats
its own selection at `crates/engine/src/cmd/tools/actions.rs:48–57,73–89`.
`crates/engine/src/cmd/para/styles.rs:436–456,479–481` and `para/lists.rs:198–202`
change the sheet and dirty state. See `crates/doc/src/para/run.rs:27–28` for the counter
and `crates/doc/src/ime_text.rs:491–505` for the coordinate split.
Xw can use raw selected text insertion at `crates/engine/src/cmd/text/autoformat.rs:69–89`
and `plugins-effectcraft@c365cc90aa69:crates/engine/src/cmd/layer.rs:225–231` on L2.
The tab exchange uses ASCII, so character and byte indices coincide.

**Writer and reader.** W2 and R bind each field consumed at reimport, including
the four stamps excluded only from unedited-twin equality. Check each revision’s
wire ID and actual source span even if adjacent spans coalesce logically.
`crates/docx/src/lib.rs:55–73` calls the codec pinned at `Cargo.lock:1399–1401`.
At `craft-libs@823197fcff9e`, `crates/docx/src/read.rs:162–176,214–281,324–330`
selects the main part through root relationships, reads auxiliary parts and
builds the body. A matching paragraph string alone cannot prove this read.
W2 separately checks the closed PDF at 144 dpi. The named final-view producer is
`wordcraft_pdf::export_and_layout` at `crates/engine/src/strict.rs:228–242` and
`crates/pdf/src/export.rs:19–24` on the WordCraft pin.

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
The checker uses discrete equality. W2 compares every raster channel exactly.
W2 names the producer for each raster comparison and binds every field
consumed on reimport. An error below comparison resolution earns no coverage.

### MX1 coverage for this round

| [Failure class](../MX1-finding-classes.md#findings-by-class) | Decision in the row |
| --- | --- |
| 1 · known inputs | H/X draw after freeze. Finite witnesses still allow recognition. |
| 2 · omitted dependency | C6, X and Xw separate style inheritance, raw separators and mapped offsets. X binds exact consumed inputs. |
| 3 · partial refresh or skipped direction | Xw checks both hits on each side and every outward and return step. |
| 4 · restored counter | X always forks A and the last class on WordCraft. EffectCraft forks W and its last class. |
| 5 · collapsed history or poisoned draft | W3 checks both stacks through Redo and another Undo. W1 checks the private draft. |
| 6 · damaged hit hidden by final output | O/R compare the complete raw reply. X checks the producer return against actual consumption. |
| 7 · blind edit | X requires a changed semantic observation. G changes the role at dispatch. M moves mapped marks. |
| 8 · inputs already rounded | Xw uses integer byte steps. No continuous input grid is claimed. |
| 9 · arithmetic tolerance | O compares exact tuples. W2 compares every raster channel exactly. |
| 10 · boundary omitted | C1–C5 and Xw cover both flags, scalar count, separators, page limits and gap endpoints. |
| 11 · logger substitutes for use | R observes both ends. C4 adds the decision point. X requires observed reuse. |
| 12 · guard skips a field | R isolates display and post-approval changes. P1 and P2/P3 challenge evidence, requests and generations. |
| 13 · wrong route or source | H/X bind every sink. W2 uses actual closed bytes and fresh readers. |
| 14 · unchecked fields | O fixes every diagnostic field. W2 and R bind reader fields and challenge them separately. |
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
| WordCraft | 4,230,144 | 124 | 14 | 96 | 1,280 |
| EffectCraft L2 | 25,920 | 76 | 14 | 48 | 1,280 |

**Scratch validation.** `xtask joins docs --hash wordcraft WC002 <copy>` printed
`8d54c4ba64ff370a`. FNV-1a on the row agreed. Only WC002 changed among 100 study rows.
Its 54,019 UTF-8 bytes exclude the newline. With this row alone installed in
a copy, joins exited 0. Only the wordcraft report line changed, with
`missing_operations` 32 → 33. The seam check reported 780 verified.
`--gates wordcraft` exited 1 with six missing-review diagnostics and 0 with
two temporary accepting format controls. Both were deleted. The proposed
manifest names `RB58-tp-review.md` and `RB59-tp-review.md`. Neither verdict
is supplied here.

**Unverified.** No installed guest, app, warm cache, native guard or IME session
ran. The runtime attempt trace, branching receipts, shipping hook parity, actual
history, writer, reader and raster comparisons remain owed. Tracking-on commit after a prior Delete, moved cells, .wcraft and full pair approval stay open.

## Round 5 · 2026-12-13 UTC

**Paper proposal.** WC002 `9c7ac70b4130b576` adds the RB25 and RB26 discriminators and
keeps the previously closed tests inline. The gate manifest names `RB37-tp-review.md`
and `RB38-tp-review.md`. [Converted row](wordcraft.tsv) · [Gate manifest](gates-wordcraft.tsv) · [Companion](../P08-designcraft-gates/report.md#round-4--2026-12-13-utc)

### RB25 and RB26

| Finding | Deciding clause and observation |
| --- | --- |
| RB25 F1 · compare IME-visible offsets directly to stored native offsets | O requires mapping before testing intersection. H runs a tracking-on cancel trial on both native routes with a prior Delete. At d=8 bytes, visible `[4,7)` lies outside the check window, and stored `[12,15)` intersects `[11,20)`. The padded window yields a current approval for `[15,19)`. Require zero dispatch during preedit, `Busy` at the guard and `Retired` after cancel under S. The refusal column and O limit this tracking-on trial to cancel. |
| RB25 F2 · direct-only proof properties or paragraph-only cache | O requires the resolved chain. X-St starts with inherited fr-FR on the second word and then changes only the ancestor style’s `noProof`. The first dispatch loses the second run and its hit while native text, runs, assignments and paragraph counter stay equal. Return restores the inherited role and hit. |
| RB25 F3 · restored story counter and reused language role | This counter belongs to DesignCraft. WordCraft’s paragraph counter comes from a global increment, and session Undo advances the session revision. X still forks the native A class on every draw and the actual last class if different. See the DesignCraft companion for the story-counter test. |
| RB26 §1 · eligible-word preflight, per-chain cap and width ordering | C4 adds three 779-byte pages. All have 132 eligible words. `is is to of` succeeds with 127 prefix tuples and then `(768,770,773)` last. The preflight wrongly refuses it and a width sort puts its last tuple first. `is is to to` and `is is is is` would emit 129 and 130 tuples across chains. Both must return `TooLarge` at the attempted 129th tuple, with no partial output. The raw reply is checked before any host cap or sort. |
| RB26 §1 · eligibility checked only at the ends of a token | C1 gives `[]` for `a-b a-b`. The endpoint-only predicate gives `(0,3,7)`. |
| RB26 §2 · separator cache keyed per authority by length, flags and merged space class | Xw swaps U+00A0 and U+202F in the same 18-byte occurrence, with the same flags, authority and instance. The warmed `(7,10,14)` must move to `(8,11,15)` and back. The stale middle triple would delete `e th`. Both of its endpoints are legal caret stops. Three other pairs test 1- and 2-byte changes in both directions. |
| RB26 §2 · single endpoint, partial mapped refresh and reverse edits | Xw changes one boundary flag at a time with unchanged guest text. Its dense M control moves both downstream hits by each of −3, −2, −1, +1, +2 and +3 bytes, then back, with two unchanged hits upstream. Every hidden edit waits for explicit refresh. X returns classes in reverse drawn order through inverse edits and compares each first delivery. |
| RB26 §3 · native guard trusts displayed candidate or mark | R changes each displayed value by itself. In each negative the matching reply, other displayed fields, draft and approval stay genuine. Both trace and native guard must give `Conflict` before any publication under S. The combined and diff-only controls also run. The two visible final reading streams would agree, so the evidence includes actual spans and identities. |
| RB26 §3 · private memo hit claimed from equal captures | X requires independent lookup, fill and consumption evidence for credit. It binds actual predecessor, sink, input and consumed result digests. The raw O comparison catches the named stale memo even when its hit is unobservable. A runner-owned observed cache can prove its own reuse. Private production memo credit needs a trusted observation point, the X68 runner work. |

[RB25](../RB25-tp-review.md) · [RB26](../RB26-tp-review.md)

**Source.** WordCraft `286aa1442625`, `crates/doc/src/ime_text.rs:491–505`
tests stored-to-visible and visible-to-stored mapping across a Delete.
`crates/ui-egui/src/keys/ime.rs:171–181` uses visible logical text for IME counts.
The bare window suggested in RB25 clips both paragraph boundaries, which would
leave no approval for O to test. H pads the repeat with admitted spaces.
Its visible `[4,7)` is disjoint from the stored window for every admitted d of
4–12 bytes. The original deletion remains a tracked change by another author.

**Source.** `crates/layout/src/para/proof.rs:13–23` uses resolved noProof, hidden,
link and language. `crates/doc/src/resolve.rs:434–457` gives the style order.
`crates/engine/src/cmd/para/styles.rs:436–456,479–481` overlays only the requested
character properties. The called `touch_all` only sets dirty at
`crates/engine/src/cmd/para/lists.rs:198–202`. The native layout cache includes
style sheet identity, while the paragraph payload alone has no style definition.
`crates/doc/src/para.rs:41–54` shows the counter and paragraph equality.
`crates/doc/src/para/run.rs:27–28` gives the global counter and
`crates/engine/src/session/history.rs:229–254` shows Undo touching the session.
`crates/engine/src/cmd/review/changes.rs:1003–1043,1065–1077` resolves the existing
tracked span at the caret when returning A.

**Paper route.** Proof read and resolve use `TextChecker::check` and
`TextChecker::resolve` with `document.read`, then the approved deletion uses
`text::ReplaceRange` with `document.propose`. WordCraft’s
`crates/engine/src/cmd/review/proofing.rs:43–49` is the native navigation seam.
EffectCraft `c365cc90aa69`, `crates/engine/src/cmd/layer.rs:225–231` identifies
the native layer text edit that supplies test inputs on L2. The no-op result is
no finding, approved deletion, native history step, DOCX redline or changed PDF.
[SDK text checker](../../../sdk.md#L2198) · [Document proposal](../../../document-api.md#L679)

### RB11–RB16 recheck

| Earlier findings | Deciding row text |
| --- | --- |
| RB11 F1–F3, F6 and RB12 §1–3 | C1 separates 2 scalars, numeric tokens, multibyte singletons and combining marks. C2 forces each outer whitespace edge with U+0020 as the sole join. C3 has padded positives with both flags clear. C4 exercises the 128th and attempted 129th tuple and forbids partial output. |
| RB11 F4–F5 and RB13 F1 | W1/W2 observes native deletion and retained bytes independently of Review and reads the closed archive in two fresh process routes. W3 observes the real typing state and both stacks through Undo, Redo and another Undo at a controlled clock. |
| RB11 nits, RB12 custody and stale state | O fixes the full typed tuple. R freezes the actual Unicode version, hook and expected graph and recomputes each hash. H adopts styled RTL by logical range and forces each stated refusal under S. P1 changes the evidence while preserving the proposed bytes and counters. P2 delivers an authentic retired same-scope request and a foreign-scope control. P3 separately delays real lazy fixes across selection and grant changes, with real successful resolves before and after. |
| RB12 normalization and held draw | C1 separates precomposed and decomposed units and mixed Hangul. H requires a replacement unequal after ASCII folding, keeping only the second hit. All oracle, refusal and custody obligations are inline in O, S, R, H and X. |
| RB13 F2–F5 | D3 on DesignCraft checks the first completed frame, injected error and unchanged live snapshots, then retries each overlap warm. O/S/R/H are inline. C4 forces one whole-page terminal. DesignCraft L pins exact font digests and verifies actual face resolution. |
| RB14 ordering, tuple, exact-only multibyte fold, first-chain exit and receipt graph | C5 orders cross-piece results before Next. C1 uses mixed-accent words with differing ASCII case, a two-chain positive and mixed Hangul. O fixes severity and labels. R challenges missing edges, duplicate records, retargeting, foreign scope, attempt-only changes and display substitution. |
| RB15 tracked omission, IME policy and non-text invalidation | O treats each tracked deletion as a hard gap. H keeps tracking off for the ordinary commit control. I defers a composing window even when composition misses the evidence. T verifies untracked adoption separately. X changes exclusion, language, flags, window and mapping on warm occurrences. Y tests the native hyperlink and St tests style-definition changes. |
| RB16 previous-only fold, whole-piece-only flags, Unicode simple fold and word preflight | C1 `the THE the`, C3's one-sided clipped inputs, H `aς aσ` and C4's 775-byte page preserve the four controls. X-S changes one tab to U+0020 at the same word offsets. |
| RB15 and RB16 tracked revision collision, display-only substitution, retained asset | D1 and X-A on DesignCraft force both branch results and F2 source starts even when visible lines agree. R still swaps just the diff. DesignCraft D2 puts the referenced asset on separate P4 and checks its retained bytes. |

[RB11](../RB11-p07-review.md) · [RB12](../RB12-p07-review.md) · [RB13](../RB13-tp-review.md) · [RB14](../RB14-tp-review.md) · [RB15](../RB15-tp-review.md) · [RB16](../RB16-tp-review.md)

### MX1 checklist

| MX1 failure class | Row clause or applicability |
| --- | --- |
| Known fixtures admit a lookup or painted dots | H and X use eight post-freeze draws. The oracle checks the complete ordered results, native spans and adoption. A finite draw family still limits coverage. |
| Key omits a dependency or substitutes a weaker identity | X covers its closed list, including St and Y on WordCraft, with full-input digest and predecessor binding. Xw forces the two-width separator collision. |
| Only part of a changed region is refreshed, or one direction is skipped | Xw keeps two hits on each side of the omitted run and observes both downstream shifts in each direction. X checks each inverse edit. The checker walk has byte positions in place of geometric bands. |
| Undo restores a counter and the alternative is missing or collides | X always forks A and the drawn last class. The restored Story::rev failure is tested by the DesignCraft companion. |
| History boundaries collapse or a failed draft poisons the next action | W3 compares every typing/adoption stack state through Redo and a later Undo. The mid-reflow draft fault belongs to DesignCraft D3. |
| A hit returns damaged bytes hidden by the final mix | O/R compare the whole raw reply before any display, and X compares the entire consumed stage. W2 compares writer inputs before PDF rendering. |
| A legal edit or clock change has no observable effect | X admits only semantic changes at a credited observation. All permitted refusals are explicit and a refusal of an admitted X edit fails. W3 controls the clock as a typing-group setup. |
| Input or derived value already lies on the rounding grid | O uses exact UTF-8 bytes, integer offsets and categorical roles. There are no continuous checker levels. W2 freezes fonts and PDF profiles and compares output pixels. |
| Wrong arithmetic passes a tolerance, including loss of zero sign | O's full tuple and native UTF-8 spans are exact. Signed floating zero has no role. W2 compares the final PDF raster exactly. |
| Missing side, seam, endpoint, block or limit boundary | C1–C5 and Xw exercise the scalar threshold, both separator edges, ordered pieces, both flags in isolation and the finding limit. H tests the stored/visible IME boundary. |
| Declaration, logger or relabelled bytes stand in for actual consumption | R captures both sides independently. The expected graph is minted before execution. X requires actual observed hit stages for reuse credit. |
| A guard can ignore one identity, stage or displayed value | R isolates all four display faults and record faults. P2/P3 and P1 exercise live request, scope, generation, resolve and evidence checks at actual guards, with S state invariants. |
| Wrong sink, route, reopen source or missing positive run | H/X enumerate sinks, compare first deliveries and bind sink identities. W2 requires independent closed bytes and fresh desktop and headless readers with the package absent. |
| Payload agrees while a header or canonical field is unchecked | O checks all finding fields. W2 checks DOCX revision XML, relationships, properties and retained records. |
| The gate exercises an operation or route absent from its declared surface | O/P3 use `TextChecker::check` and `TextChecker::resolve`. Adoption uses `text::ReplaceRange`. The EffectCraft slot is the checker route. Save and IME barriers are native host actions. Moved-cell projection is named as missing. |
| Oracle or receipt obligations live outside the reviewed line | O, S, L where used, R, H, Xw and X are inline. The manifest binds that exact TSV line. |
| No replayable joint witness, impossible constraints or rounded evidence | The eight records below give the full drawn values and accepted class orders. X records reconstructible inputs, both fork values and exact hashes for gate-time replay. |
| Contradictory or ambiguous expected behavior, comparison domain or units | O gives exact logical byte ranges and hard gaps. H gives typed refusals and the tracking setup for each IME branch. The tracking-on prior-change branch exercises cancel only. |
| Fixtures or sampled oracle cannot separate two algorithms | C1–C5 and Xw give literal discriminators. X requires unequal observed records at every admissible transition and alternate. Both adopted intervals differ even when the final reading text agrees. |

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

WordCraft always forks A. EffectCraft always forks W. Each also forks its last
class if different. The two W replacements are independently distinguishable
in the actual dispatch even when both edited O lists match. In tracking-on H, d
is the first canary’s byte length. The stored window holds literal ` the the `,
and the prior Delete is `X` repeated d times. The author is `Prior Editor`.
Use the drawn doubled IME word for preedit. Keep the check window bound to the
original occurrence across the preedit and on the cancellation branch.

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

| ID | Seed | WordCraft class order (redraws) | EffectCraft class order (redraws) |
| --- | ---: | --- | --- |
| a | 712130 | K V N A Hh Y St F S G W M (0) | F V W S M G (0) |
| b | 712131 | K W St G V Y N M F Hh S A (0) | G W F V M S (0) |
| c | 712132 | S Y M St V N F Hh A G K W (0) | G V S F M W (2) |
| d | 712133 | V Hh G S W St Y K N F A M (1) | V S F G W M (0) |
| e | 712134 | V K N Y M A W F St S Hh G (1) | V F W M S G (0) |
| f | 712135 | Y St V F G M S A Hh K N W (1) | S W V F M G (0) |
| g | 712136 | S St K V Hh A F W G N Y M (5) | M S W F V G (0) |
| h | 712137 | F W Hh K S G V St M N Y A (0) | G F M S V W (0) |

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
| WordCraft checker/Review model | 4,230,144 | 124 | 14 | 96 |
| EffectCraft L2 checker/Review model | 25,920 | 76 | 14 | 48 |

The scratch joins report exits 0 and differs only on WordCraft and DesignCraft.
Both `--gates` checks exit 1 pending reviews, with 6 missing-review
errors for this study. Both exit 0 with two temporary scratch format stand-ins.
The stand-ins were deleted. The actual proposals still need both independent verdicts.

**Proof owed.** Installed kit and provider, native runs and first-use captures,
IME and history through real barriers, actual cache observations, writer and fresh
reader output, and shipping parity for the frozen hooks. The amended X walk
needs automated transcripts for gate-time coverage. The tracking-on commit with a prior Delete, .wcraft, L0/recovery/old readers, moved cells, V1/V2 and full pair credit stay open.

## Round 4 · 2026-12-13 UTC

**Paper proposal.** WC002 requires the amended X67 walk and closes the known
[RB15](../RB15-tp-review.md) and [RB16](../RB16-tp-review.md) failures within TX-R1.
[The converted row](wordcraft.tsv) governs acceptance under [X66 and X67](../../joins/README.md#L41).
The proposed hash is `6fadf82b1c720cc7`. [The manifest](gates-wordcraft.tsv) requires independent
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
| RB15 F1 and RB16 · DesignCraft completed-layout collision | WordCraft has no credited threaded layout cache in this row. WC002 X-A forces alternate tracked adoption and fresh mapping after Undo. DC063 D1 and X-A test the F2 layout collision. [DesignCraft round 3](../P08-designcraft-gates/report.md#round-3--2026-12-13-utc) |
| RB15 F3 · hyperlink omission | X step Y adds only a local hyperlink to the second word. It must disappear from the same warm check. Hyperlink omission is scoped to WordCraft. |
| RB16 · retained DesignCraft asset | This finding applies to DC063 D2. [DesignCraft round 3](../P08-designcraft-gates/report.md#round-3--2026-12-13-utc) |

The hard cache counterexample fails on **X step Hh**, first in draw a. Warm
`the the` with both boundary flags and [(0,3,7)]. Hide only the second word.
The paragraph bytes and noProof remain fixed, so a cache keyed on those continues
to send `the the`. The required first call instead sends `the ` with
(true,false), and Review contains no finding. R captures both the actual changed
dispatch and its raw return in the warm session. A provider open on a separate
sink cannot supply this receipt.

**Source.** WordCraft `286aa1442625`, `crates/engine/src/cmd/tools/actions.rs:36–71`
changes `lang` and `noProof` independently. `crates/layout/src/para/proof.rs:13–23`
combines noProof, hidden and hyperlink into proof-run exclusion. Its
`proof_text` at lines 102–129 keeps offsets with U+0001 where the source has a
tracked deletion or inline object. The proposed adapter supplies authored,
admitted logical text through `TextChecker::check` and `TextChecker::resolve`
under `document.read`, then the user approves `text::ReplaceRange` under
`document.propose`. The adapter's hard-gap rule follows the omitted-run and
sentinel contract in [document-api.md](../../../document-api.md#L1611).
`crates/engine/src/cmd/review/proofing.rs:43–49` is the pinned native navigation
seam. `crates/engine/src/session/history.rs:266–283` restores document and
selection snapshots. W1/W2 require the native edit and saved redline that an
idle guest would leave absent. The exact trace and parity obligations remain live.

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

| Draw | WordCraft kept order before A | EffectCraft kept order before W | EffectCraft W values in order |
| --- | --- | --- | --- |
| `P07d-1213-a` | Hh S V G N K W Y F M | S V G F M | `ink`, `one` |
| `P07d-1213-b` | N F M Y Hh V K G S W | F M V G S | `one`, `red` |
| `P07d-1213-c` | G M W S Hh F K N Y V | G M S F V | `red`, `the` |
| `P07d-1213-d` | Y K S W N V M F Hh G | S V M F G | `ink`, `the` |
| `P07d-1213-e` | V Hh G F S K Y M N W | V G F S M | `one`, `ink` |
| `P07d-1213-f` | W N F M V Y G S K Hh | F M V G S | `red`, `one` |
| `P07d-1213-g` | S Y V N K Hh M W G F | S V M G F | `ink`, `one` |
| `P07d-1213-h` | M G K Hh V W F Y S N | M G V F S | `one`, `red` |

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

Use the EffectCraft L2 layer slot, WordCraft desktop, then WordCraft headless
with separate route grants. EffectCraft walks its five pre-final classes, then
edits W, Undoes and uses the alternate W value from the last column. The eager
dispatch changes on both kept branches. Both edited lists have just (4,7,11).
WordCraft walks all ten pre-final classes and ends on native A. Use source
`w w w`, with w the drawn triple word, independently of the shifted triple
used for the H staleness branch. The two A Delete spans are [3,7) and [7,11).
Both yield an empty checker list. The split pieces, native marks and approved
diffs distinguish the branches. Undo restores the same admitted piece and
[(0,3,7),(4,7,11)], with new request identity. W2 checks native Save, final PDF
and both fresh DOCX readers for each independently observed adoption.

Place the retained XML at `word/unknownPart.xml` with literal bytes
`<r:probe xmlns:r="urn:wc002" id="TAG"/>`, substituting each drawn tag and
adding zero newline bytes. Use the relationship and content type from H.
Set W2 fixed tags to `0001`. In W3 the disjoint body paragraph is `note`,
with `notez` after typing at the controlled tick. The disjoint rejection edits
it to `notes` on another copy. A projection-only setup touching a hyperlink
uses a local target, and no link is opened. For M's length change only the
user-side edit reaches the omitted canary. Both projected pieces stay fixed.
For C5 omit [19,23) in `prefix red red the mossthe is is`.

### Measured checks

| Check | Result |
|---|---|
| Dependency-free Rust 1.99.1 and Unicode 17.0.0, `cargo run --offline -j 3` under `~/.cache/p07d-1213/probe` | All eight feasibility draws pass. The independent separator oracle and frozen token scan agree on the fixed and drawn byte triples. The three RB16 checker variants and the Unicode simple folder fail their targeted expectations. The scratch models also reproduce the hidden-run, separator, tracked-projection, display-only and same-counter collisions. |
| X admission | 41,000 WordCraft comparisons and 680 EffectCraft comparisons. These totals include both final choices, both Undo edges and one additional comparison between alternate terminals for each relevant plate. Every compared exact semantic record differs at distance 1, against tolerance 0. The scratch sweep considers every subset of kept pre-final changes. |
| `tools/xtask/target/debug/xtask joins docs <scratch joins>` | Exit 0 on base and scratch. Only WordCraft and DesignCraft report lines differ. Their missing-operation counts are 32 → 33 and 56 → 57 for the already proposed moved-cell refusal entries. Exactly one row per study differs from the installed copy. |
| `--gates wordcraft` against the scratch joins and gates | Exit 1 without reviews, with 6 missing-review errors. Exit 0 with two temporary format stand-ins across TP-C/TX-R1, TP-WC/TX-R1 and TP-PAIR-WC/TX-R1. Removed both stand-ins. The proposal still needs genuine reviews. |

### Review workload and open proof

A manual gate review would exceed a practical session. The held walk alone
has 248 kept edits across the two WordCraft routes and the EffectCraft slot
over eight draws, including the alternate edits after Undo. Each has a
first-delivery check and a custody record, before the fixed cases and the
history, DOCX, PDF and reopen checks. Use an automated driver with reviewable
case transcripts. If gate-time review needs smaller units, split into one
checker/Review row for O, C1–C5, I, P2/P3 and the non-adoption walk, and one
WordCraft native-adoption row for W1–W3, T, P1 and the A branch, with R carried
through approval, native commit, save and reopen. The second unit depends on
the first unit's frozen provider, fixtures and trace identities.

The real kit route, EffectCraft slot, WordCraft adapter, native IME, history,
live cache receipts, writer, PDF, old readers, L0 recovery and shipping parity
remain unverified. EffectCraft's admission in X credits the explicitly scoped
layer offer. Its native tracked editing is outside this proposal. WordCraft
still needs a writable target for its in-app proof. Moved cells, rule options,
V1/V2, the chapter workflow and full pair acceptance remain open.

---

## Round 3 · 2026-12-13 UTC

**Paper verdict.** WC002 can qualify the proposed TX-R1 slice under X66.
The row holds O, S, R and H. The fixed and drawn tests force the known
scan, review, history and custody failures. The EffectCraft L2 text-layer
slot, WordCraft desktop and WordCraft headless each need their own receipts
and grants. The row credits the WordCraft side of the pair. The gate runner
can run the fixture and graph trials in batches with barrier-driven branches.
[WC002](wordcraft.tsv#L2) · [X66](../../joins/README.md#L41) · [RB13](../RB13-tp-review.md) · [RB14](../RB14-tp-review.md)

### Closure

| Review finding | Governing clause and observed difference |
|---|---|
| RB13 F1 and RB14 earlier RB11 F5 | W3 fixes the clock and records the native typing state, top entry and document and selection snapshots. Its open-group clone enters the same Accept path. The first Redo must restore only typing, with `notez`, the exact pre-Accept selection and only Accept pending on redo. The second restores adoption. A further Undo must again keep `notez`. These checkpoints reject both a double replay and a replay that merges only the history entries. |
| RB13 F2–F5 | The DesignCraft proposal closes these in D3, inline O/S/R/H, C4 and L respectively. WC002 uses inline O/S/R/H, its own C4 limit and W2's frozen DOCX/PDF comparison. [DesignCraft closure](../P08-designcraft-gates/report.md#round-2--2026-12-13-utc) |
| RB13 nit 1 | I opens preedit over bytes [8,11) in `the the end`. The repeat at [0,7) stays disjoint. The whole window still defers the new requested check. A post-cancel refresh gives a positive control. H separately tests `Busy` during intersecting preedit at the otherwise-current guard. |
| RB13 nit 2 | T turns tracking off and applies [3,7) to `the the`. The native comparison has the committed text `the` and zero new revision records, with round-trip Undo and Redo. |
| RB13 nits 3–4 | W2 compares every final PDF page. Native screen composition, style-definition edits and geometry edits remain outside this WordCraft slice. |
| RB14 order | C5 submits left and right as separate calls. The raw left list is [(7,10,14)] and the raw right list is [(4,6,9)]. The combined raw Review list and navigation are left first. Sorting on piece-local end gives right first. |
| RB14 display | R keeps the genuine two-hit reply and the first selected finding and approval identity, then displays the second mark, candidate and diff under that first choice. The observer captures both identities and what was displayed. The verifier and native acceptance guard require `Conflict` before adoption. The genuine display passes. Both deletions yield the same visible text. |
| RB14 passing checkers 1–2 | C1 requires `CAFé café` to give (0,5,11) and `red red CAFé café` to give [(0,3,7),(8,13,19)] on every credited checker route. H draws ASCII case inside the accented token. The pure-ASCII-only folder, first-chain scanner, and checker that folds only in pure ASCII and stops at its first non-ASCII word each return only (0,3,7) on the mixed piece. C1 rejects all three. |
| RB14 passing checker item 3 and earlier Unicode/tuple nits | O compares `doubled-word`, `Warning`, `doubled.message`, both ranges, zero related ranges and one `doubled.fix` with an empty plain replacement. C1 forces U+0301 versus U+0345 and the mixed precomposed/jamo Hangul negative. R records equal Unicode 17.0.0 predicates. |
| RB14 custody, request identity | P2 presents authentic retired A at B's real live admission while B is pending. Both share one attempt and equal scope, bytes and generations. Only B can reach Review. The foreign substitution and old approval have independent negative branches. |
| RB14 custody, attempt-only fault and edge challenges | R separately copies a genuine graph and alters only one stage's attempt to another real attempt while retaining its request, parents and hashes. It also removes each expected edge, duplicates records, retargets same-scope records and substitutes a foreign-scope record. Each changed graph yields trace `Conflict`. |
| RB14 earlier RB11 F1–F3 and RB12 items 2–3 | C1 preserves two-scalar, numeric, multibyte singleton and normalization controls. C2 puts tab, NBSP, thin space and U+3000 between and at both outer edges in the installed routes. The typed route enumerates the 24 Unicode separators. C3 preserves all flag pairs and the padded both-clear hit, including with structure withheld. |
| RB14 earlier RB11 F4, F6 and RB12 item 1 | W1 reads the native revision table and W2 independently reads the written DOCX, then both fresh processes reopen those bytes. C4 returns all 128 tuples at 773 bytes. The 779-byte input returns whole-page `TooLarge` with zero partial output at any observation point. |
| RB14 earlier RB12 item 5 | P3 successfully resolves before each isolated change, exposes the old computed resolve at the real delivery gate and resolves successfully again on fresh evidence after each change. The held old resolve returns `Retired`, and the old candidate returns `StaleAnchor` if carried to review. An unchanged-control resolve also succeeds. |
| RB14 earlier RB11 nits, RB12 draw and typed states | H adopts a styled RTL repeat and draws unequal-folded replacement words and explicit inclusive prefix bounds. P1 observes unchanged counters and still refuses changed evidence. H, P1–P3, I, M, S and C3–C4 specify the trigger, typed result and post-setup live state. M records the open moved-cell offer and tests its `Unavailable` refusal. |
| RB14 feasibility, binding and schema | The witness below makes the changed draw explicit. The four-column manifest carries **three** proposed gate bindings and names `RB15-tp-review.md` and `RB16-tp-review.md`. Current qualification checks use that schema. Earlier sections record past rounds. |

### Joint feasibility seed `P07c-WC-1213-7319`

Use this as the feasibility witness. Draw afresh after R freezes the
runner, models, fonts, grants, options and evidence. Start each native
branch with the named clean clone unless it specifies a live transition.
Open byte-identical fixtures as tabs A and B from separate roots with the
same basename, same paragraph path and paragraph counter. Target tab B.
Use Reviewer A and tracking on apart from T. Start the W3 clone with empty
history. Use the same tick for typing and Accept, and set `continue_typing`
on the open-group clone. Give the native IME guard its live pending join.
The held route order is EffectCraft, WordCraft desktop and WordCraft
headless, with independent grants. On headless reverse the independent
branch order. Use identical common fixture keys, UTF-8 bytes, flags and
authorized roles in both editors, with host-local maps and handles.

| Fixture or branch | Seed and expected observation |
|---|---|
| Fixed common windows | Use C1–C5 in their listed order with keys numbered within each case, starting with `C1/01` in C1. Use `C5/left` and `C5/right` for the ordered split. In `prefix red red the mossthe is is` omit source bytes [19,23). Send `prefix red red the ` with (true,false) and `the is is` with (false,true). The raw replies are left (7,10,14) then right (4,6,9). The host keeps that order. |
| Held common shifts | `H/emoji` is `xxxx🙂 the the`, p = 4 ASCII bytes, and gives (9,12,16). `H/decomposed` is `xxxxxxxé the the`, q = 7 ASCII bytes, and gives (11,14,18). The second prefix uses literal U+0301. Run these two checks consecutively on one instance. |
| Held common accents and scalar controls | `H/accent` is `red red Café café` with [(0,3,7),(8,13,19)]. `H/two-letters` is `of of` with (0,2,5) and `H/digits` is `3074 3074` with (0,4,9). `H/singleton` `日 日` is empty and `H/two-scalars` `日日 日日` gives (0,6,13). |
| Held common separator and RTL | Use U+2009 (3 UTF-8 bytes) for `H/sep-between`, `H/sep-left` and `H/sep-right`. They give (6,9,13), (4,7,11) and (0,3,7). For `H/rtl` use `x שלום שלום`, LTR `x `, then RTL `he` word runs. First word bold, space plain, second word italic. The finding is (2,10,19). Adopt [10,19). |
| Held common gaps | `H/gap-1` is `go go the mossthe`, with gap [10,14). `H/gap-2` is `go go the saffronthe`, with gap [10,17). Both send `go go the ` with (true,false) and `the` with (false,true). Both give (0,2,5) on the left and an empty right list. `H/private` holds an unadmitted `the the`. |
| Native tracked triple and persistence | `xxxxxxx red red red` gives (8,11,15) and (12,15,19). Replacing the first word with `ink` keeps [11,15) equal to ` red` and leaves only (12,15,19). Use italic, underline, bold, strike and plain in order across the five runs. Accept overlap 2 before overlap 1 on separate clones. Use tag `7319` in prescribed `word/unknownPart.xml` and the internal relationship and content type from H, with no trailing newline. Save the unedited twin from the same starting package. |
| IME, edit and history | The intersecting native preedit replaces [0,3) of `the the` with `vat vat`. It returns `Busy` at the live guard. Commit yields `vat vat the` with (0,3,7). Cancellation leaves `the the`. I separately replaces `end` in `the the end` and defers a check of the full window. H edits disjoint `note` to `notes`; W3 instead types z to give `notez`. T starts with tracking off. |
| Recorded order and graph | Use RTL, digits, emoji, both gaps, two-letter, singleton, decomposed, accent, separator-left, separator-between, separator-right, two-scalars, native triple and typing paragraph. Run C3 source paragraphs in clause order. For independent branches use P1, A/B return, A/B old review, foreign receipt, eager tab, eager grant, eager selection, eager disjoint edit, eager lock, lazy selection, lazy grant, IME commit, IME cancel, I, T and M. Build the genuine two-hit R graph and then its edge edits and live display substitution from separate captures. |

### Measured validation

Both hashes came from the current `xtask joins docs --hash` against the
scratch joins copy. WC002 is `68625c94af828533`. DC063 is
`d6dbf3fd30465ef7`. The gate manifest binds WC002 to TP-C, TP-WC and
TP-PAIR-WC. The seam column keeps the installed inventory entries. The
additional native seams are cited in the evidence cell. The open moved-cell
offer is listed as a missing operation, with only its refusal observed by M.

| Check | Output |
|---|---|
| `xtask joins docs <copy>` versus installed | Both exited 0. Only the WordCraft and DesignCraft report lines differed, with missing operation counts 32 → 33 and 56 → 57. The remaining 99 WordCraft rows and 99 DesignCraft rows matched byte for byte. |
| `xtask joins docs --gates wordcraft <copy>` with no review files | Exit 1 with six missing-file errors, one per binding and review. |
| Same command with two temporary accepting files | Exit 0. TP-C/TX-R1, TP-WC/TX-R1 and TP-PAIR-WC/TX-R1 each report one binding. Both files were removed afterward. |
| Dependency-free Rust 1.99.1, Unicode 17.0.0, `--offline -j 3` | Exit 0. The independent separator oracle and token scan agreed on 28 literals, 72 separator contexts, seven clipped/flag inputs, ordered and atomic splits, both C4 pages, 133 admissible prefix pairs and 36 shifted-triple draws. The three C1 mutants all omitted (8,13,19). |

The pinned history source stores and swaps native document and selection
snapshots at `wordcraft@286aa1442625:crates/engine/src/session/history.rs:236–283`.
The open typing path is at lines 119–135. Native tracking dispatches on the
document's flag at `crates/engine/src/cmd.rs:172–194`. The preparation and
same-path file reuse path at `crates/engine/src/cmd/file.rs:233–254`
motivates separate fixture roots for the two tabs.

**Live proof pending.** The probe checks text, byte arithmetic, and the
counterexamples in the scan. The validator checks row grammar and manifest
binding. Installed dispatch, review, IME, native history, tracked saves,
PDF, reopen, budget and live receipt capture still need the frozen hosts
and drivers. Shipping parity for injected states, the planned native ZIP,
L0 and recovery, V1/V2, moved-cell qualification and full pair acceptance
remain open. Scratch transcripts are under `~/.cache/p07c-1213/`.
[Proposed manifest](gates-wordcraft.tsv)

---

## Round 2

**Verdict (a), on paper.** WC002 now names inputs that distinguish all 11
numbered counterexamples in RB11 and RB12. It binds the oracle, draw and
receipt chain in the row. The narrow claims are the Common provider at the
EffectCraft L2 slot, native WordCraft review and adoption, and the
WordCraft side of pair acceptance. This is a proposed binding, with no live
gate pass. [WC002](wordcraft.tsv#L2) · [RB11](../RB11-p07-review.md) · [RB12](../RB12-p07-review.md) · [X66](../../joins/README.md)

### Findings and the different outputs

| Finding | Wrong implementation | Row clause and forcing input | Expected output and discriminator |
|---|---|---|---|
| RB11 F1 | Require at least three scalars, or accept letters only. | C1 has `is is` and `2026 2026` as separate whole pieces. H adds a drawn two-letter token and a 3- or 4-digit token. | `is is` returns (0,2,5). The minimum-three variant is empty. `2026 2026` returns (0,4,9). The letters-only variant is empty. |
| RB11 F2 | Use UTF-8 byte length instead of scalar count. | C1 has `é é`, `日 日` and `٣ ٣` alongside `éé éé` and `日日 日日`. H draws another instance of the same scalar distinction. | All one-scalar repeats are empty. The byte-count variant emits (0,2,5) on `é é` and would emit (0,3,7) on `日 日`. The two-scalar positives yield (0,4,9) and (0,6,13). |
| RB11 F3 | Split tokens on U+0020 alone or on ASCII whitespace. | C2 independently puts each separator on each outer edge of a repeat. For example, `x<TAB>the the` and `the the<NBSP>x`. | The correct triples are (2,5,9) and (0,3,7). The space-only and ASCII-only variants respectively lose those hits. |
| RB11 F4 | Store only an overlay or save resolved text, then serve memory on reopen. | W1 reads the native revision table and logical run ranges. W2 saves DOCX, closes and ends the writer process, parses the file independently and reopens its bytes in two fresh processes without the package. | W1 requires one authored native record. W2 requires all original source and the exact authored deletion in the saved XML and in both reopened models. An overlay fails W1. A flattening writer fails W2 even when the final PDF agrees. |
| RB11 F5 | Merge Accept into typing or join it if typing was recent. | W3 types the z in `note` and accepts a current review at the same test clock tick. A second copy enters Accept with the real Typing group open. | One Undo keeps `notez` and removes the new target redline. An incorrectly joined step leaves `note`. The second Undo removes the z. |
| RB11 F6 | Cap early or silently return a prefix. | C4 sends a single 129-copy page and then a 130-copy page without binding other limits. | 128 complete tuples, then `TooLarge` with no list or marks. A cap at two gives two tuples or an early error. Silent overflow gives `Ok` with an exposed prefix. |
| RB11 nit 1 | Keep offsets but emit a different rule, related range or nonempty replacement such as U+200B. | C1 and O compare the full tuple on `the the` and every other success. | One `doubled-word` at [0,7), no related range and a single empty plain replacement over [3,7). Same-offset wrong tuples fail before native adoption. |
| RB11 nit 2 | Build against unspecified or different Unicode tables. | R records guest and oracle `char::UNICODE_VERSION` before any draw. C1 exercises U+0301 and U+0345. | Both reports must be 17.0.0 or the freeze fails. Every scan uses those tables. |
| RB11 nit 3 | Normalize the decomposed accent or reject all combining marks. | C1 uses literal `café café` with U+0301, precomposed `café café`, and `ᾳ ᾳ` with U+0345. | Empty, (0,5,11) and (0,4,9). Normalizing before eligibility adds a Latin hit. A general mark ban loses the Greek hit. |
| RB11 nit 4 | Delete the visually later RTL token or flatten its style. | H accepts the styled logical RTL repeat with an adjacent LTR run through W1 and W2. | The seed adds Delete over [10,19), including the space and second word, while retaining the first word's bold style. A visual-order edit yields a different logical span or style. |
| RB11 nit 5 | Trust the counter or old deletion bytes alone. A setup that changes the counter can hide the bug. | P1 injects `one the the` and H uses a drawn first word at equal revision, paragraph counter, scope, target and deletion bytes. R freezes the hook. | The witness must establish equality at the admission boundary. A valid injection returns `StaleRevision` and keeps just (4,7,11) on fresh fixed input. A counter-only guard wrongly applies [3,7). Shipping-build parity for injected states remains open in H. |
| RB11 nit 6 | Treat all refusals alike or disturb native state during rejection. | C3–C4, W1, P1–P3, H and S name the refusal for each trigger. H supplies a still-current approval at the intersecting IME guard, with the native undo join pending. | `Busy` for the IME guard, `StaleRevision` for changed evidence or a disjoint committed edit, `StaleAnchor` for the old approval after selection, grant, tab or barrier changes, and `Retired` for old delivery or consumed approvals. Direct guest edit is `Denied` and overflow is `TooLarge`. Refusal preserves the post-setup model, selection, full undo/redo, IME and publication state. |
| RB12 item 1 | Refuse at 127 findings. | C4's whole 129-copy page also runs on the installed slot, desktop and headless. | The last of 128 hits is (762,767,773) at 773 UTF-8 bytes. A 127-cap guest gives `TooLarge` on this page. |
| RB12 item 2 | Treat U+2009 or U+00A0 as a joiner. | C2 has `the<THIN>the the` and `the<NBSP>the the`. It repeats independently for all 24 non-U+0020 separators on the typed input route. | Thin space yields only (6,9,13), so an added (0,3,9) fails. NBSP yields only (5,8,12), so an added (0,3,8) fails. The tail is a current positive in each request. |
| RB12 item 3 | Suppress any piece whose two flags are false. | C3 uses padded and bare windows with both flags false, then both as whole pieces with structure withheld. | Padded gives (1,4,8) and bare is empty. Suppressing the padded result fails even though the exact bare bytes remain a negative. |
| RB12 item 4 | Admit an authentic retired reply from the same scope. | P2 retires A at B's admission, with the same instance, attempt, scope, revision, generations and canonical result. Only the request identity differs at that admission. A second run presents a previously displayed A candidate at B's review boundary. | A gets `Retired` before a mark, diff or adoption. B produces its current candidate and its fresh WordCraft approval can apply once. Accepting A is visible even when all content hashes agree. |
| RB12 item 5 | Validate eager replies and trust a stale lazy fix. | P3 uses an actual `TextChecker::resolve` from the frozen lazy entry. It independently delays a positive fix across selection away/back and grant revoke/restore, then releases it at delivery. | Both delayed resolves end in `Retired`, with no diff or new approval. The unchanged-generation control and a fresh resolve each return the one empty replacement. |
| RB12 normalization | Normalize before checking eligibility, or normalize only equality while leaving original eligibility and offsets intact. | C1 pairs literal accented forms and includes precomposed and decomposed Hangul controls. The mixed spelling is `가나 가나`. Both Hangul tokens meet the unmodified scalar and alphanumeric predicates. | `café café` stays empty. The Hangul identical-spelling pairs give (0,6,13) and (0,12,25) and the mixed pair stays empty. The comparison-only NFC mutant adds (0,6,19) on the mixed pair. |
| RB12 overlap draw | Treat an ASCII-case-only first-word change as changed evidence for the scan. | P1 uses `one the the`. H requires the new first word to have equal byte length and compare unequal after ASCII folding. | The first hit disappears and the second is identical to its old tuple. `THE the the` would preserve both and is excluded by the bound draw. |
| RB12 manifest binding and seed | Put a weaker oracle, draw or recipe outside the hashed row, or describe an infeasible joint draw. | O, S, R and H are clauses in WC002. The seed below exercises H as one draw. | Changing any normative clause changes the manifest hash. The explicit seed produces every required relation in one fixture family. |
| RB12 receipt completeness | Omit display or writer input, repeat a record, or attach an authentic record to the wrong request. | R independently removes each required edge, duplicates a record, retargets an authentic same-scope record or substitutes a foreign-scope one. P2 injects retired A at admission. | Every edited trace fails as `Conflict`. Live admission refuses retired A. Exact closed bytes bind to each required reopen and both writers bind to the accepted native state. Equal bytes cannot disprove relabelling before the trusted capture. |
| RB12 equal projections | Join protected pieces, leak a hidden byte count, or reuse an old request receipt on a pure-result cache hit. | H varies the protected canary length while keeping the visible pieces equal and includes a separate unadmitted story. R binds any reused tuples to the live request. | The left piece has (0,2,5), the right piece is empty, and both projections omit the canary and its length. A concatenator can add a bridge hit. Equal tuples from a guest cache are valid under current admission. |
| RB12 route credit | Exercise a helper or one writing route and count a missing installed route, or count full pair acceptance. | H explicitly uses the installed EffectCraft L2 text layer and independent WordCraft desktop and headless runs with the frozen subjects and R. | Missing dispatch or route evidence fails R. The planned native ZIP, shipping parity for injected states, L0 and recovery, V1/V2, moved cells, DesignCraft and full pair acceptance remain open. |

### Joint feasibility seed

Use the recorded tuple below once as a witness. The gate runner draws a new
tuple after freeze. Each native scenario starts from an independent clone
unless the listed actions require shared state. Tab A and tab B start with
identical native content and independent instance IDs. The scenario targets
tab B. Use the host author `Reviewer A`, tracking on, no prior revisions on
targets, and no fields, uncommitted headers or privacy stripping. Fixture page
settings, fonts, clock, save and final PDF options are fixed before the draw.
The C1–C4 inputs stay literal and run on separate authorized windows.

| Draw component | Seed value and expected result |
|---|---|
| Prefixes | `p = 4` bytes and `q = 7` bytes. `xxxx🙂 the the` and `xxxxxxxé the the` have consecutive different positive tuples (9,12,16) and (11,14,18). The second string contains U+0301. |
| Two letters and digits | `of of` gives (0,2,5) and `3074 3074` gives (0,4,9). |
| Scalar and separator | `日 日` is empty and `日日 日日` gives (0,6,13). Draw U+2009, 3 UTF-8 bytes. The between, left and right C2 contexts yield (6,9,13), (4,7,11) and (0,3,7). |
| RTL | `x שלום שלום`. The LTR run is `x `. The first Hebrew word is bold, its following space is plain and the second Hebrew word is italic. The Hebrew runs are explicitly RTL with language `he`. The result is (2,10,19) and the native deletion is [10,19). |
| Triple and same-counter replacement | `xxxxxxx red red red` gives (8,11,15) and (12,15,19). `xxxxxxx ink red red` preserves the bytes ` red` at [11,15), changes the first evidence and gives only (12,15,19). Use italic, underline, bold, strike and plain in order across the three words and two spaces. Review the second overlap first and the first overlap second on fresh copies. |
| Hidden twins and unadmitted story | `go go the mossthe` excludes [10,14). `go go the saffronthe` excludes [10,17). In each, the first piece is `go go the ` with (true,false), the second is `the` with (false,true). The right source ranges are [14,17) and [17,20). Both pairs give [(0,2,5)] then an empty list. A separate unadmitted story or layer contains `the the`. |
| IME and native edit | Select [0,3) of the fixed `the the` for replacement preedit `vat vat`. Block at the real guard with otherwise-current authority. Keep the native join pending with the frozen setup. Cancellation gives no native text change. Commit yields `vat vat the` with (0,3,7) and current evidence `vat vat`. The unrelated edit branch changes the separate `note` paragraph to `notes`. W3 instead types z at the end of `note`. |
| Retained part | Tag `7319`, with exact UTF-8 bytes `<r:probe xmlns:r="urn:wc002" id="7319"/>` in `word/unknownPart.xml` and no final newline. Use H's internal relationship and declared content type. The save twin starts from the same bytes. |
| Paragraph order | In the drawn body use RTL, digit, emoji, protected split, two-letter, scalar negative, accent, separator-left, separator-between, separator-right, scalar positive, triple and typing paragraph, in that order. Then place the bare, right clip, left clip, both clip and padded-clip source paragraphs in C3 order, and the whole padded paragraph for the structure-withheld replay. The unadmitted story sits outside the body list. The fixed IME clone starts from the full bare paragraph. |
| Branch order | Use same-counter injection, A/B reply, A/B old review, foreign receipt, eager tab, eager grant, eager selection, eager disjoint edit, eager lock, lazy selection, lazy grant, IME commit, then IME cancel. For each eager invalidation exercise its old reply and its old approval on separate copies. The eager, lazy and save positives use separate baselines. |

The seed uses ordinary Unicode-scalar boundaries and complete words at the
positive caret stops. The only cut inside a token is in the explicit C3
negative controls, with legal byte and grapheme boundaries. The typed input
route covers separators that an editor represents as paragraph structure.
The native fixtures use tab, NBSP, thin space and ideographic space. C4 fits
its one-page byte allocation on paper. Live wire size, host-call and time
budgets remain to be measured using the frozen entry. The dependency-free
probe below verifies all listed scan outputs and lengths. Native preconditions
and route availability are source-based or proposed.

### Source and measured re-run

- **Pinned source.** At `wordcraft@286aa1442625`, the in-memory
  `alreadyOpen` path is in `crates/engine/src/cmd/file.rs:233–254`. Native
  deletion marks each covered run with one revision in
  `crates/engine/src/cmd.rs:294–329`. Save stamps and the actual save
  input are at `crates/engine/src/cmd/file.rs:457–480` and
  `crates/engine/src/session/history.rs:104–116`. The pinned DOCX writer
  dependency is `craft-libs@823197fcff9e` at `Cargo.toml:92–93`.
  It emits `w:delText` and native tab elements and can give adjacent
  styled revision wrappers different wire IDs in
  `crates/docx/src/write/story/para.rs:260–288,315–330,351–360`.
  The reader sets deletion properties and reads exact text and tabs in
  `crates/docx/src/read/story/runs.rs:44–52,203–220`. The retained-part
  pattern is exercised in WordCraft's
  `crates/docx/tests/it/passthrough.rs:75–147`. These source reads establish
  the DOCX comparison and its feasible encoding. The proposed native
  `.wcraft` ZIP has a separate proof obligation.
- **Pinned source.** At the same WordCraft pin,
  `crates/engine/src/session/run.rs:203–221,519–522` shows that moving
  selection can close the typing group before Accept. W3's separate copy calls
  the existing `continue_typing` at
  `crates/engine/src/session/history.rs:119–135` to test the still-open
  state at normal adoption. The same file names the scoped IME undo join at
  lines 77–95. `crates/doc/src/para.rs:41–43,222–229` separates the
  transient counter from the logical byte ranges. The scope and admission
  rules are in `document-api.md:679–702,1611–1643` and
  `adapter.md:1469–1482`.
- **Measured at 17:14 UTC on 2026-12-13.** Dependency-free scratch Rust
  (`rustc 1.99.1`, `58cf8f9c3`, Unicode 17.0.0) compared the separator
  oracle and the SDK token loop on 802,943 inputs in 0.171 s, including
  802,816 grid inputs, 25 literal controls, 72 separator contexts, seven flag
  and piece cases, three page sizes and 20 held or overlap cases. All matched.
  The probe checks the literal strings against the row source, enumerates all
  24 non-U+0020 whitespace scalars and confirms the contrasting classifications
  of U+0301 and U+0345. Twenty wrong-implementation trials differed, including
  all four independent checks on the combined letters-only, minimum-three,
  127-cap and thin-space-join mutation. Two more tuple comparisons reject a
  changed rule or a U+200B replacement. The pure probe does not run the guest
  ABI or a host. Scratch evidence is in `~/.cache/p07b-1213/probe.out`.
- **Measured at 17:14 UTC on 2026-12-13.** The round-1 validator source from
  `plugins-home@6bdf2280700f` was built offline at `-j 3` in scratch.
  Both `xtask joins docs --gates wordcraft ~/.cache/p07b-1213/joins` and
  `xtask joins docs --hash wordcraft WC002 ~/.cache/p07b-1213/joins` exited
  0. The gate check found 100 WordCraft study rows and one binding for each
  of the three proposed TX-R1 labels. The hash was `80af48d69403dabf`.
  Only WC002 differs from the installed WordCraft table. The row contains 13
  fixed clauses, one held clause and one null. The scratch copy used the
  three-column manifest schema from round 1.
- **Current gate review pending.** During this run,
  `plugins-home@9b79ec7` changed `xtask` to require a `reviews` column
  naming two reviews accepting the exact hash. The current validator also
  prints `80af48d69403dabf`. It exits 1 against a separate four-column
  scratch manifest naming the two real round-1 reviews because neither
  accepts the new hash. The deliverable manifest preserves the round-1
  schema for the requested validation. Live installed EffectCraft,
  WordCraft desktop and headless, adoption, IME, save, PDF, fresh reopen and
  receipt capture are unverified. No installed join or gate was edited.

---

# P07 · WordCraft acceptance for DoubledWords

**Verdict (a), on paper.** WC002 can use the X66 template. Compare the entire
canonical finding list and exact native state transitions for a held-out draw.
For text, the dispatch input includes visible endpoint roles and the review has a
lifetime. Equal text bytes alone cannot establish either property. The scan and
review oracles below cover them with separate observations inside the same
held-out test. No separate text conversion rule is needed.

The [study copy](wordcraft.tsv) converts WC002 to `partial+converted` for TX-R1.
The [manifest](gates-wordcraft.tsv) binds its full line to three proposed gate
labels. The other 99 rows are byte-identical. `xtask products docs --sample`
lists WC002 and omits WC001. WC002-wide retains the sampled chapter case without
gate credit. The narrower slice is the local suggestion, navigation and reviewed
fix behind the original workflow. [Source study, WC001–WC002](../../../../redesign/apps/wordcraft.tsv#L2) · [Roadmap](../../../roadmap.md#the-text-pair) · [X66](../../README.md#L52)

## Source to output

**Public, 2026-12-13 UTC, full article text in both reads.** The All Repeats
manual describes highlighted word and phrase repetitions with alternatives in
review UI. The add-in instructions establish a Word entry point. Edition-specific
report coverage and present Marketplace availability remain unverified. This
study uses the repeat-and-review workflow as its source. The DoubledWords
predicate and deletion come from our SDK example. [All Repeats manual](https://help.prowritingaid.com/article/48-how-to-use-the-repeats-check) · [Word add-in instructions](https://help.prowritingaid.com/article/106-how-do-i-enable-or-disable-the-word-add-in) · [SDK example](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix)

The native symbols below are **source** at `wordcraft@286aa1442625` unless
another pin is named. The arrows through the adapter and runner are **paper**.

| User action and SDK operation | Pinned seam and permission family | Observable test |
|---|---|---|
| Select a paragraph and jump to a finding. `text.checker`, `text.selection@1`, `para.anchor`. | WC-01, WC-02, WC-06 and WC-07. `Pos` and its nested `Path` in `crates/doc/src/position.rs:12–15,60–64`. `Paragraph::run_ranges` in `crates/doc/src/para.rs:223`. `proof_runs` resolves language and excluded spans in `crates/layout/src/para/proof.rs:13–24`. `para_issues` maps issue bytes back to positions in `crates/engine/src/cmd/review/proofing.rs:43–49`. `SpellingForm` in `crates/ui-egui/src/proofing_pane.rs:22`. `document.read`, selected text and visible paragraph roles. | The guest gets only the expected windows. The Review row and underline target the same oracle range. With an empty guest reply there is no package finding or navigable mark. |
| Open a fix and review the diff. `Propose<text::ReplaceRange>`, `cx.fix` and `text::Fragment`. | WC-03/04/05/14. `delete_selection_effect` checks the selected target and chooses the native tracked route at `crates/engine/src/cmd.rs:172–194`. `track_delete_as` marks exact run spans at lines 304–329. `check_delete` and `check_edit` in `crates/engine/src/cmd/controls.rs:364–406` and `outside_unchanged` in `crates/engine/src/cmd/protect.rs:445` are protection seams. `finish_success` at `crates/engine/src/session/run.rs:414` is a publication seam. `document.read` and `document.propose`. | Opening then dismissing changes only review UI. Native Accept records the exact deletion once. An expired token or attempt to commit from the guest produces zero additional changes. |
| Undo, redo, save, reopen and export the committed result. Host actions with permission family `none` for the guest. | WC-10/11/23/24. `revision_span` in `crates/engine/src/cmd/review/changes.rs:1010`. `checkpoint`, `push_undo`, `undo` and `redo` in `crates/engine/src/session/history.rs:9–29,39–54,233–281`. `save` in `crates/engine/src/cmd/file.rs:391`, `open_bytes` and `write_checked` in `crates/engine/src/io.rs:172,971` and `export_pdf` in `crates/engine/src/io_ext.rs:138–146`. | One Undo and one Redo reproduce the original and adopted states. The reopened artifact contains the native deletion and retained parts while old approvals are inert. An ignored Accept leaves the pre-edit text in the native document and final PDF. |
| Scan the explicitly admitted chapter in WC002-wide. `doc.checker` and `job`. | WC-01/06/07 above are native inputs and UI seams. Native `all_issues` at `crates/engine/src/cmd/review/proofing.rs:105–115` scans body paths and is a control for navigation. `document.read` and `document.propose` for the admitted chapter only. | Two admitted findings, zero events from the unadmitted chapter and no old aggregate after narrowing. An empty reply gives zero chapter-2 findings. |

For a stale review, `Paragraph::rev` is skipped by serialization and equality.
`touch` renews it. Keep it distinct from the live document and review
identities. At the pin `next_document_id` supplies a process-local tab key.
`undo` swaps the native model and calls `note_body_replaced`. The
`ime_text_join_pending` flag and `run_ime` give separate observations for IME.
The pin's `ime_interrupted_body_preedit_drops_queued_replacement_before_mutation`
test checks stale IME events against a replacement body with the same text.
The pinned EffectCraft seam for TP-C is
`plugins-effectcraft@c365cc90aa69:crates/engine/src/cmd/layer.rs:224–232`
(`layer.setText` / `set_text`). Its text-layer command supplies a native
seam for a future L2 provider, with its own coordinate conversion.
[Paragraph counter source](../../../../../../wordcraft/crates/doc/src/para.rs#L28) · [Tab identity](../../../../../../wordcraft/crates/engine/src/session/documents.rs#L19) · [IME history join](../../../../../../wordcraft/crates/engine/src/session/history.rs#L77) · [IME origin](../../../../../../wordcraft/crates/engine/src/session/ime.rs#L73) · [Stale preedit test source](../../../../../../wordcraft/crates/ui-egui/src/keys/tests.rs#L729) · [EffectCraft slot](../../../apps/effectcraft.md#2-kinds-hosted-and-slots)

## Independent oracle (paper)

1. **Projection.** Start from the fixture's original UTF-8 bytes, selected
   intervals, known paragraph ends, protected spans, composing spans and style
   table. The fixture records story and paragraph keys, source ranges, and
   expected legal carets. Form maximal admitted pieces in logical document
   order. Remove hidden or protected bytes and split at each omitted run.
   Derive each endpoint flag from whether that piece contains the real,
   admitted paragraph boundary. Clear it at each cut or gap. Keep original
   bytes. The verifier knows the source-to-piece mapping from construction.
   The guest sees piece-local coordinates. Compare the guest input to this
   projection before inspecting its response. Preedit has no guest bytes.
   Schedule no check on a window intersecting a composing span until native
   commit, and retire pending work on cancellation. The fixtures have no
   computed labels, provider pagination or extra read context. [Text projection and IME rules](../../../document-api.md#75-text)
2. **Findings.** Enumerate U+0020 positions `b` in each admitted piece of
   byte length `n`. Find the maximal adjacent non-whitespace tokens ending
   at `b` and beginning at `b+1`, with endpoints `a` and `c`.
   Reject empty tokens. Whitespace and alphanumeric classes use the frozen
   Rust Unicode tables and their `char::is_whitespace` and
   `char::is_alphanumeric` predicates. Both tokens must use alphanumeric
   scalars only and have at least two scalars. Compare the two byte
   strings after folding ASCII A–Z to a–z. Require `a > 0` or the left
   flag, and `c < n` or the right flag. Each hit has rule `doubled-word`,
   primary evidence `[a,c)`, and one replacement `[b,c)` with the empty
   string. There is no related range. Convert each endpoint to a byte
   offset by counting the original UTF-8 prefix. Compare the entire tuple
   list in logical piece order and increasing `a`, including overlaps,
   rule and replacement. Any extra, absent or duplicated tuple fails.
   Offsets are half-open bytes. All fixture hits have legal endpoints and
   stay under 128 findings. Compare guest ranges locally and resolve their
   real UI and edit targets to fixture occurrence keys using the private
   mapping. For the pair, compare corresponding fixture keys and piece-local
   tuples. [SDK rule](../../../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix) · [Prior scan controls](../../../research/delivery-review.md#what-the-second-pair-should-report)
3. **Review.** In the reference state, a review is single-use and belongs to
   one document lifetime, one occurrence, the current committed revision,
   the current selection and grant generations, and the exact displayed diff
   and evidence. On loss or change of any dependency, retire the matching
   finding, mark, pending reply and review. For same-counter substitution
   compare the full admitted evidence and roles with the captured request.
   A new protected range retires the old review even when it touches only
   the first word. An intersecting apply at the IME guard yields `Busy`.
   UI invalidation may retire the route sooner. Either way the still-pending
   composition remains intact. After cancellation or commit use a new
   projection and review. Each refusal is checked against the state just after
   the native setup action, including selection, undo and redo stacks,
   pending IME, document, and edit, autosave and observer publication records.
   Dismissal changes only review state. A private draft contains the proposed
   delta while the live snapshot and publication records still equal the
   baseline. [Proposal validation](../../../document-api.md#6-propose-a-fix) · [Trusted review UI](../../../ui.md#146-a-suggestions-side-panel-with-inline-cards) · [Permissions](../../../permissions.md#documentpropose)
4. **Adopt and reopen.** On a valid Accept with tracking on, mark exactly the
   source bytes corresponding to `[b,c)` as one new deletion by the fixture's
   native user. The underlying text bytes persist. Final text is the original
   reading stream with exactly those bytes suppressed. All surviving native
   style, language, direction, protection and existing review properties
   match the fixture. Canonicalize native runs into a per-byte property map
   so equivalent run splits compare equal. Compare the one added revision by
   kind, author and range, and leave existing revision data exact. Expect one
   undo step and select the native deletion start after Accept. Undo restores
   the complete pre-accept snapshot and selection and Redo restores the
   adopted snapshot and selection. Replayed approvals fail after both.
   Read the reopened native ZIP independently and compare its committed
   model and each designated retained part by entry name and exact
   uncompressed bytes. Review UI, old approvals and any guest execution
   are absent when reopened with the package off. For final PDF, export an
   independently assembled reference document with the oracle deletion
   already reflected in its styled final reading stream, using the same
   pinned fonts, layout settings and final-view writer options. Decode both
   outputs with the same frozen decoder and compare page count and complete
   page rasters at 144 dpi. The reviewed PDF and the pre-edit control must
   differ on a target page. This qualifies the data sent through the native writer.
   [Native ZIP and recovery](../../../apps/wordcraft.md#output-and-cache-boundaries) · [Track changes semantics](../../../document-api.md#deciding-tracked-changes)

### Boundary receipts

Freeze the kit, signed package, module, rule version, apps, drivers, oracle,
draw constraints and font and PDF configuration before the reviewer draws the
input. Record the seed if generated, or the reviewer-drawn fixture and action
order if chosen by hand. The fixture includes source bytes, authorized ranges
and flags. Keep these and the expected outputs in the test harness.

A trusted observer captures each dispatch input and output at the guest
boundary. The receipt records an attempt ID, frozen digests, route, document
lifetime, projection and authority identity, and SHA-256 of exact serialized
input and returned reply bytes. Capture the displayed candidate and the actual
native adoption at their respective boundaries. Link each accepted candidate,
adopted native snapshot and writer input and artifact by attempt and SHA-256,
recomputed from the observed bytes by the verifier. Reopen binds the exact
artifact read. Bind stale refusals to the attempted receipt and compare state
before and after. An output with the right range on the wrong attempt or an
unchanged echo of a cached receipt fails. Compare the decoded structures
against the independent oracle separately from hash verification. Raw hashes
with process-local handles are meaningful within one run. Cross-host
comparison uses the canonical keys, ranges and semantics above. [X66 receipt model](../P04-filmcraft-gates/report.md) · [Provider contract](../../../kinds.md#textchecker1)

## Held-out draw (paper)

Use every following control in each draw. Draw the token choices, prefix
lengths, styles, canaries, target tab and order of independent refusal branches
after freeze. Permute the paragraph order and alternate the target overlap on
two fresh baseline copies. Use unique fixture keys and require at least two
positive replies with different canonical tuples on consecutive requests to
the same instance. Keep delayed replies pending with driver barriers. Choose
only legal source boundaries. Reject unsuitable fixtures before invoking the
system under test.

| Required input on every draw | Discriminator and failure |
|---|---|
| Whole paragraph and two identically selected byte slices with opposite false endpoint flags. Choose from `the/theater/breathe`, `red/reddish/bred` or `ink/inky/blink` and include the literal `the` controls. Put real duplicates in a second unadmitted story. | Whole piece gives one finding and either clipped slice gives zero. A substring scan or either always-true boundary flag returns a false positive. Whole-document scans expose the unadmitted hit. |
| At least one hit after a supplementary emoji with a variable 1–12 ASCII-byte lead-in, and a separate hit after a decomposed prefix such as `e\u{0301}` with a separately drawn lead-in. Require distinct positive tuples at both sites. Include a positive exact `été`, `café` or `déjà` repeat, and a Hebrew or Arabic repeat in an explicitly RTL run next to LTR text. Record the original UTF-8 bytes and the source caret locations. | The emoji contributes 4 bytes, 1 scalar and 2 UTF-16 units. The decomposed prefix contributes 3 bytes and 2 scalars or UTF-16 units in the example. The offset mistakes fail at the next finding independently. Non-ASCII positives defeat an ASCII token scanner. Resolve RTL evidence and deletion in logical order to distinguish visual coordinates and swapped anchors. |
| One ASCII case-folded positive and negatives with the same eligible tokens separated by tab, two spaces or U+00A0. Include a punctuation-attached repeat, a one-scalar repeated token, a non-ASCII case mismatch and two identical decomposed accent tokens. Include valid findings beside these negatives in the same dispatch. | A regex that collapses white space, drops punctuation, allows one scalar, lowercases all Unicode or normalizes to NFC produces extra hits in a full-list comparison. |
| One locked, omitted range between two admitted pieces that would make a repeat if concatenated, such as left `the ` and right `the`. Draw two different hidden payloads and lengths for this same outer fixture. Also start a separate branch from a complete valid review and lock only its first word, keeping the deletion bytes intact. | Identical guest-visible structure on the hidden twins and zero bridge findings, while a nearby allowed positive survives. Compare projected bytes, flags and exposed maps. Concatenating pieces or forwarding a hidden byte count fails. The pending review expires after locking the first word even though a delete-only lock check would pass. |
| Put the same eligible ASCII token three times in a mixed-style paragraph after a varying prefix ending in whitespace. Distinguish all three word styles and the two spaces. Use tracking on with no existing insertion on the target. Stage either overlap independently and repeat with the other overlap. In a separate clone change just the first token to a different same-byte-length word. The target, path, public revision, paragraph counter, selection/grant generations, deletion offsets and deletion bytes stay equal. | Both overlaps must appear. The fresh first and second choices each mark a different exact range even if plain output text happens to coincide. One Undo and Redo expose merged history and a save/reopen without the checker exposes overlay-only or unsaved edits. For the injected clone the old first acceptance returns `StaleRevision` and the second hit remains on recheck. A revision-only or delete-slice-only guard wrongly applies the old fix. |
| In independent clones, hold a reply or review across selection away/back, read revoke/restore, tab switch to an identical snapshot with the same local counter and offsets, and an unrelated native revision with equal target bytes. Preserve the old handle and capture end-state equality where intended before replay. Start each branch with a valid review and demonstrate a current positive control before or after it. | Generations and tab lifetime cannot be inferred from the resulting bytes or range. The stale reply never becomes a mark or diff. A current reprojected and reviewed action works. The initial exact-revision WordCraft offer refuses even a disjoint edit. |
| In a distinct branch, place a nonempty replacement preedit inside the old target while leaving committed text unchanged. Use a marked canary in the preedit that would be a new repeat if admitted. Observe one attempted intersecting adoption at the IME guard with the candidate otherwise current, using the same guard as the UI. Exercise cancel and native commit on separate copies. | This forces deferral, filters preedit bytes, checks `Busy` independently of stale revisions and catches consumption of the native undo join. On cancel the old attempt stays retired. On commit check only the newly committed text against the oracle, then require a fresh review for any edit. |

**Hypothesis.** The same-counter replacement and otherwise-current IME guard
check require controlled injection at the adapter/runner boundary. The first
must show equality of the claimed counters and generations in actual observed
snapshots. The second must demonstrate an otherwise valid candidate when the
guard runs. A branch that is already stale does not exercise the guard. Pinning
the injection to the test driver lets the production review path make the
decision. No corresponding WordCraft integration has run.

## Fixed-case nulls and remaining gate work

| Clause | Wrong implementation rejected | Do-nothing outcome |
|---|---|---|
| TP-C fixed projections | ASCII-only substring search with character offsets. The emoji and `été` positives fail, as do both clipped fragments. | Zero package findings on three positive inputs. |
| TP-WC fixed review and save | Always apply the first overlap, flatten the run, or drop the redline on save. Exact span, property map, history or reopen comparison fails. | No private deletion candidate or tracked edit. Undo cannot restore a distinct pre-accept state. |
| Same-counter substitution | Trust the paragraph counter and exact deletion bytes alone. The old `[3,7)` action still appears valid to that guard. | No applied deletion on the surviving fresh `[7,11)` review. |
| TP-PAIR-WC fixed delayed reply | Key the reply to the bytes or current visible selection alone. Regrant or returning to the selection resurrects the stale attempt. | A fresh dispatch supplies no mark or diff and Accept changes no native bytes or tracked state. |
| Held draw | Also rejects replaying the first reply, substituting a digest from another dispatch, approving a composing range, and recreating the same visible text with the wrong styled deletion. | Positive oracle tuples are absent and the committed models and PDFs stay at the pre-accept controls. |
| WC002-wide | Use the wrong chapter or keep an old aggregate after narrowing. | Zero chapter-2 findings. |

`TP` means text pair. `TX-R1` denotes its first narrow review slice. The
suffixes name the roadmap observations that this row can support.

| Roadmap gate | Row coverage and open work |
|---|---|
| `TP-C/TX-R1`, Common provider | Selected text, scoped projection, exact anchors and provider proposals through the proposed EffectCraft L2 slot. Open in-app after F5 with L2 prerequisites, Preserve, Trust, local install and V1/V2 test subject and runner. |
| `TP-WC/TX-R1`, WordCraft | Private review, native adoption, history, reopen and PDF for this deletion. Open on a writable fork with L0, first-code runner, native ZIP, desktop recovery, old-reader refusal and retention checks. The pin's native JSON and DOCX paths establish seams for future tests. |
| DesignCraft | Independent gate with no entry in this manifest. Open L0, v5/v6 retention, L1 screen/still/PDF and the L2 threaded story, composed lines, overset, injected reflow failure and reopen with the provider absent. |
| `TP-PAIR-WC/TX-R1`, WordCraft side of Pair acceptance | These labels cover the WordCraft UI and headless runs. Pair acceptance needs both installed hosts on the exact kit and checker digests, independent grants and the same fixture. Record `missing:wordcraft-moved-cell-projection` explicitly if a selected moved cell cannot be projected and mapped at the first offer. The required draw uses body paragraphs. |
| WC002-wide and other text workflows | Chapter aggregates, grammar quality, mixed-style `text::RewriteRange`, completion, decisions on native tracked moves, catalogue merge Jobs and local inference need independent checks. Hosted services and guest network remain outside this slice. |

## Validation

**Measured, 2026-12-13 UTC.** A standalone scratch Rust scan compared the
separator-enumeration reference against the SDK example's token loop with
anchors represented as byte triples. It passed 802,827 assertions, including
all four endpoint flag pairs across 16 tokens and 7 separators, checks at the
128-finding limit and 8 exact-range controls. This exercised only the
pure scan. The report uses the checked-in example and contract for the proposed
runner.

Both required validator commands exited 0 against `~/.cache/p07-1213/` by
16:52 UTC. `--gates wordcraft` reported 100 study rows and one binding for each
proposed gate. `--hash wordcraft WC002` returned `b27ecd2d47862f9b`
(FNV-1a 64). The kit clean pin
`7c9c70be34e1` has `ext-core` and `ext-store` only. The 11-crate kit at
`68bd8c3e27f5` is archival evidence. The planned dispatch, editor, IME,
history, save and PDF tests await a live kit and installed hosts. [Kit inventory](../W10-base.md)
