# RB184 · Text pair round 12 recomputation (WC002, DC063)

Recomputation reviewer, written 2026-12-13 UTC (`date -u` 22:35 to 22:41). Candidates: WC002
`4de8f1e1170a8860` in [P07-wordcraft-gates/wordcraft.tsv](P07-wordcraft-gates/wordcraft.tsv#L2) and DC063
`f7fa60592868bdfb` in [P08-designcraft-gates/designcraft.tsv](P08-designcraft-gates/designcraft.tsv). I printed both
hashes with `tools/xtask/target/debug/xtask joins docs --hash wordcraft WC002 docs/system/plan/work/P07-wordcraft-gates`
and the same for `designcraft DC063` (P08). I read the rows first, then each report's Round 12 section.

**Result.** Every figure I checked reproduces. That covers the E3 host counts, the C1 case-mapping claim and hard
counterexample, the C5 arithmetic, the DC063 width-edit frame move and all eight draws. The brief asked for two
draws; I replayed all eight. Every value below is measured unless marked otherwise.

## Probe

My own probe, `~/.cache/rb184-1213/probe`. It has no dependencies and no code comments. It is built with `-j 3
--offline`, with TMPDIR and the target dir inside the probe. It reads only the eight Unicode 17.0.0 files under
`~/.cache/p07i-1213/ucd/` and no other writer scratch. It derives the 414 classes, the UAX #29 rules GB3–GB13 with GB9c
and InCB, the WordCraft joins and the E3 images itself. I copied the joins from `crates/doc/src/cluster.rs:13–61` at
WordCraft `286aa1442625`, read with `git --no-lazy-fetch show`. rustc 1.99.1 reports `char::UNICODE_VERSION`
(17, 0, 0). The run took 7.2 s.

```sh
cd ~/.cache/rb184-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build --release --offline -j 3
cd .. && ./probe/target/release/rb184 > probe.log
```

| File | SHA-256 |
| --- | --- |
| `probe/src/main.rs` | `6ae2bab36ba3dc9bbe0650b71e294f3da7211eed96159c9c9fb263fa680c798d` |
| `probe/Cargo.toml` | `f066c02d5b0366a6740ab10741c90e2e97f6e4c168b862c73016e9c825f27d13` |
| `probe/target/release/rb184` | `abb2a6dd903fc993f626c500c898aa05f95cf9015814f51c1765052149c3088b` |
| `probe.log` | `2638605a60992fb95325f1b907d32dd6da36002abd674151beb362f50616a79f` |

Output (attempt-word lines for draws a and g omitted here; they are in `probe.log`):

```text
scalars 1112064 classes 414 white-space classes 13 non-break S ["U+0009", "U+0020", "U+00A0", "U+1680", "U+2007", "U+202F", "U+3000"]
non-White_Space reps 401 non-break reps 408
non-White_Space rep widths 1..4 bytes [24, 63, 222, 92]
E3 model=extended scripts=6444 coinciding=4221 (StaleRevision 3843 StaleAnchor 378) moving=2223
  group insert-0: scripts 408 coincide 0 move 408
  group insert-7: scripts 408 coincide 408 move 0
  group left-delete: scripts 7 coincide 0 move 7
  group left-replace: scripts 2807 coincide 999 move 1808
  group right-delete: scripts 7 coincide 7 move 0
  group right-replace: scripts 2807 coincide 2807 move 0
  moving: agree StaleRevision 312, agree StaleAnchor 44, differ 1867
  mapped illegal 424, stored illegal 2287
  stored-cut-mapped-evidence moving-code mismatches 1867 (variant: stored illegal -> Anchor else image code: 1865)
  stored-cut-wrong-side moving-code mismatches 1870, image mismatches 408
E3 model=wordcraft scripts=6444 coinciding=4221 (StaleRevision 3835 StaleAnchor 386) moving=2223
  (groups as above)
  moving: agree StaleRevision 312, agree StaleAnchor 44, differ 1867
  mapped illegal 432, stored illegal 2295
  stored-cut-mapped-evidence moving-code mismatches 1867 (variant: stored illegal -> Anchor else image code: 1865)
  stored-cut-wrong-side moving-code mismatches 1870, image mismatches 408
E3 totals over both models: stored-cut-mapped-evidence 3734 stored-cut-wrong-side 4556
E3 control U+3000 -> a extended: 9 bytes, stored code Anchor, image code Revision
E3 control U+3000 -> a wordcraft: 9 bytes, stored code Anchor, image code Revision
E3 control U+0600 at 0 extended: 9 bytes, stored code Revision, image code Anchor
E3 control U+0600 at 0 wordcraft: 9 bytes, stored code Revision, image code Anchor
char::UNICODE_VERSION (17, 0, 0)
C1 non-ASCII scalars with full uppercase one ASCII letter: ["U+0131", "U+017F"]
C1 non-ASCII scalars with full lowercase one ASCII letter: ["U+212A"]
C1 row as written: checker O -> PASS (0 mismatches) []
C1 row as written: checker upper-ascii-fold -> FAIL (2 mismatches) ["\"ſs sſ\" bytes 7 got [(0, 3, 7)]", "\"ıi iı\" bytes 7 got [(0, 3, 7)]"]
C1 row as written: checker lower-ascii-fold -> FAIL (1 mismatches) ["\"Kk kK\" bytes 9 got [(0, 4, 9)]"]
C1 row as written: checker both -> FAIL (3 mismatches) [...]
C1 row without Kk kK: checker O -> PASS (0 mismatches) []
C1 row without Kk kK: checker upper-ascii-fold -> FAIL (2 mismatches) [...]
C1 row without Kk kK: checker lower-ascii-fold -> PASS (0 mismatches) []
C1 row without ſs sſ and ıi iı: checker upper-ascii-fold -> PASS (0 mismatches) []
C1 row without ſs sſ and ıi iı: checker lower-ascii-fold -> FAIL (1 mismatches) ["\"Kk kK\" bytes 9 got [(0, 4, 9)]"]
C1 sweep over 5560320 E1/C2 shapes (aR aR, aRa aRa, three C2 shapes for every scalar): differences from O per fold [0, 0, 0, 0]
C5 left bytes 387 raw tuples 128 first Some((0, 2, 5)) last Some((381, 383, 386))
C5 left tuples equal (3i,3i+2,3i+5) for i=0..127: true
C5 right bytes 8 raw [(1, 4, 8)]
C5 host list 129 findings; 129th evidence [392,399) deletion [395,399)
C5 check on joined 399-byte text gives 129 findings, equal to host list: true
C5 combined-review-cap mismatches 2
DC063 F1 75 pt: frames ["oak ash elm", "the the", "fir yew"] overset Some(28) findings [(12, 15, 19)] frame of evidence ["F2"]
DC063 F1 123 pt: frames ["oak ash elm the the", "fir yew", "dog"] overset None findings [(12, 15, 19)] frame of evidence ["F1"]
DC063 F1 75 pt reverse: frames ["oak ash elm", "the the", "fir yew"] overset Some(28) findings [(12, 15, 19)] frame of evidence ["F2"]
Draw a seed 712130
  wc K V N A Hh Y St F S G W M | 0; ec F V W S M G | 0; dc M K G S Hh N V F A W | 0
  additional L2 M G S F V W | 0
Draw g seed 712136
  wc S St K V Hh A F W G N Y M | 5; ec M S W F V G | 0; dc M V F W S Hh A N K G | 2
  additional L2 V F W S G M | 3
(draws b, c, d, e, f and h also printed; all match, see §5)
```

## 1 · E3 stored-cut hosts

**Scripts.** I built the 6,444 scripts from the E3 text: for each of the 7 non-break White_Space representatives,
401 left replacements, 1 left deletion, 401 right replacements and 1 right deletion; then 408 insertions each at 0
and at 7. The inward image moves the range start past an insertion or replacement that ends at it. The end stays
before an insertion at it.

**Base counts** (both models): 4,221 coincide and 2,223 move. That matches the row and RB156 §1. Coinciding codes
are 3,843 / 378 (extended) and 3,835 / 386 (WordCraft joins). Mapped-illegal counts are 424 and 432;
stored-illegal counts 2,287 and 2,295. On moving scripts 312 agree on StaleRevision, 44 on StaleAnchor and 1,867 differ.

**Stored-cut, mapped-evidence host.** The host returns the stored-basis code. The row requires the code on the
consumed image. It mismatches on 1,867 scripts per model, **3,734** in total: reproduced. The report's sentence "computed from
the image after the stored cut test" reads as a second host: StaleAnchor when the stored cuts are illegal, else
the image code. I measured that host too: it fails 1,865 per model. It is caught either way; the 1,867 belongs to the
first reading, as the report says ("the two bases give different codes").

**Stored-cut, wrong-side host.** For each insertion at 0 the consumed image keeps its start at 0. Required codes
follow that wrong image. The host gives 1,870 code mismatches per model: the 1,867, minus the 2 two-byte Prepend
insertions (U+0600, U+070F), plus the 5 three- and four-byte ones. Image mismatches are 408, all insertions at 0.
Total (1,870 + 408) × 2 = **4,556**: reproduced.

**Required controls.** For U+3000 → `a`, the 9-byte `bathe the` gives StaleAnchor on stored (4,7,11) and
StaleRevision on image (2,5,9). For U+0600 at 0 the reverse holds. Both models agree, as both rows state.

## 2 · C1 case mappings and the hard counterexample

Rust `to_uppercase` and `to_lowercase` (full mappings, Unicode 17.0.0) over all 1,112,064 scalars: the only non-ASCII
scalars whose uppercase is one ASCII letter are **U+0131 and U+017F**; the only one whose lowercase is, **U+212A**.
Reproduced. Both rows carry the literal pieces `ſs sſ`, `ıi iı` and `Kk kK` (U+212A first, then last), twice each.

My checker splits on White_Space and requires eligible tokens: at least two scalars, all Alphabetic or Nd/Nl/No.
A finding needs a single U+0020 between the two words. The fold is ASCII A–Z only. I tested it on the C1 pieces I could transcribe exactly. Those are `the
the`, `THE the`, `CAFé café`, `red red CAFé café`, `is is the the`, `the THE the`, the 21-byte and 31-byte
paragraphs, `Été été`, `a$ a$`, `a࢏ a࢏` and the three case pieces. O passes every piece.

**Hard counterexample, measured.** With `Kk kK` removed, the lowercase fast path (U+212A → k) passes every remaining
piece. It also matches O on all 5,560,320 E1/C2 shapes (`aR aR`, `aRa aRa` and the three C2 shapes for every scalar). With
`Kk kK` restored it fails with `[(0,4,9)]` against `[]`. In the same way the uppercase fast path passes without `ſs
sſ`/`ıi iı` and fails with them. **Falsifiable test:** the probe passes on the rows as written (O column) and fails
both fast-path checkers.

## 3 · C5 129-copy repeat

129 copies of `is` + space make a 387-byte left piece. It gives exactly 128 raw tuples (3i,3i+2,3i+5), the last
(381,383,386). The right piece ` red red` gives `[(1,4,8)]`. With the omitted `moss`, the right piece starts at 391. The 129th
finding has evidence **[392,399)** and deletion [395,399). A whole-text check of the joined 399 bytes gives the
same 129-item list. A 128 cap gives 2 mismatches. Reproduced.

## 4 · DC063 width-only frame move

L's 6 pt cell model uses one line per frame, greedy wrapping and hanging spaces. At F1 = 75 pt (12 cells) the frames hold `oak ash
elm` / `the the` / `fir yew`, with `dog` overset at byte 28; evidence [12,19) is on F2. At 123 pt (20 cells) they hold `oak ash
elm the the` / `fir yew` / `dog` with no overset; the evidence is on F1. The reverse gives F2 again. The finding is
(12,15,19) in every state. **F2 → F1** reproduced, matching the DC063 row text.

## 5 · Draws

The probe implements CPython MT19937 `init_by_array([712130+n])`, `getrandbits` as the top k bits of a word, and the
pool `sample` described in step 5. It prints every attempt's generator words for draws a and g (18 attempt lines in `probe.log`).
A scripted comparison against the report's two tables found all **8/8** rows equal: each order and redraw count for
wc, ec and dc. All four additional L2 orders (a, e, f, g) also match, with redraw counts 0, 1, 6 and 3. The
Round 12 draw sections of the two reports are byte-identical.

## Limits (not checked)

- Correctness review of the rows (the question of a passing wrong implementation) beyond the faults named above.
  That review is RB183's.
- The 85 inherited and 11 round 11 faults, ablations other than those shown, X71 pairs, E1/E2/E4/E5 enumerations,
  the admission-comparison counts (4,230,144 etc.) and any native, live-app or runner behaviour. Everything here is a
  model.
- The DC063 resize uses L's cell model, not the pinned compositor; I did not reopen the `thread.rs`, `object.rs` or
  `compose` citations.
- I did not transcribe every C1 fixture (some é forms in the list are ambiguous in plain text). The fast-path
  result rests on the pieces listed in §2 and the all-scalar sweeps.

Verdict WC002: accept 4de8f1e1170a8860
Verdict DC063: accept f7fa60592868bdfb
