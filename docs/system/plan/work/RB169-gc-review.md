# RB169 · GC102 round 3 recomputation

Reviewed the committed Round 3 section in `docs/system/plan/work/P17-gridcraft-gates/report.md` and GC102 row 72 in `docs/system/plan/work/P17-gridcraft-gates/gridcraft.tsv`. The joins command reports row hash `142cb1f76574dc40`.

## Recomputation

I wrote a dependency-free Rust probe at `~/.cache/rb169-1213/src/main.rs` (SHA-256 `43d0d447ab5993674fe208debf136730d01f52a0599b4b27dd0696a4bdb0561a`). It enumerates candidate lines, compares exact rational absolute-residual scores by cross multiplication, rejects non-unique fits, then rounds each coefficient to binary64. Its SplitMix64 implementation prints every generated word before checking each draw.

Command:

```sh
TMPDIR=/home/ash/.cache/rb169-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb169-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb169-1213/Cargo.toml --release > /home/ash/.cache/rb169-1213/run.txt
```

Output SHA-256: `4eaa01c0da7099059bf094121dfdb3989787120412683c9721b1061e3f83bee8`. The complete output follows.

```text
seed 1213001 generator_words [13587999492159171504, 6335660285822096604, 10856362232323730657, 1912144481551654512, 1985015141794878347, 10746480582106883566, 12623577167100401093, 6813210098767786031, 14778171838061868734, 7494595197643207558, 4252746783865810056, 17928651970114332536, 2212579431371073509, 2869625180192837037, 14076215028616560534, 7291461317335234628, 15772402222612379197]
seed 1213001 replay n=7 x=[45693, 45713, 45735, 45737, 45748, 45715, 45708] y=[405, 327, -411, 245, 472, 215, 89] H2=45726
seed 1213001 inputs => PASS
seed 1213001 1900: a=156513.08333333334 [41031B08AAAAAAAB] b=-3.4166666666666665 [C00B555555555555] F=282.58333333334303 [4071A95555555600] expected_bits=41031B08AAAAAAAB C00B555555555555 4071A95555555600 => PASS
seed 1213001 1904: a=151517.91666666666 [41027EEF55555555] b=-3.4166666666666665 [C00B555555555555] F=282.58333333334303 [4071A95555555600] expected_bits=41027EEF55555555 C00B555555555555 4071A95555555600 => PASS
seed 1213002 generator_words [5028687041054641702, 16824765866636130294, 417490178730789958, 16183999412046173322, 14793887151503052233, 5095245099391921928, 1725658976301060306, 15865104753106850827, 5374844531677635453, 1379174938044753699, 3299580571755173334, 12501839722714978926, 10235053307643621187, 14542702329734474372, 2631871652997463453, 7012842888306442501, 2453246239993754016, 1913687880059583067, 48259638844860726]
seed 1213002 replay n=8 x=[46738, 46747, 46734, 46717, 46713, 46746, 46694, 46705] y=[129, -210, 231, -23, 77, -186, 312, -60] H2=46697
seed 1213002 inputs => PASS
seed 1213002 1900: a=372365.45454545453 [4116BA35D1745D17] b=-7.96969696969697 [C01FE0F83E0F83E1] F=204.5151515151374 [4069907C1F07C000] expected_bits=4116BA35D1745D17 C01FE0F83E0F83E1 4069907C1F07C000 => PASS
seed 1213002 1904: a=360713.75757575757 [4116042707C1F07C] b=-7.96969696969697 [C01FE0F83E0F83E1] F=204.5151515151374 [4069907C1F07C000] expected_bits=4116042707C1F07C C01FE0F83E0F83E1 4069907C1F07C000 => PASS
C19 Sheet1: a=1 [3FF0000000000000] b=2 [4000000000000000] F=11 [4026000000000000] expected_bits=3FF0000000000000 4000000000000000 4026000000000000 => PASS
C19 Sheet2 initial: a=3 [4008000000000000] b=2 [4000000000000000] F=13 [402A000000000000] expected_bits=4008000000000000 4000000000000000 402A000000000000 => PASS
C19 Sheet2 B3 5-to-4 kept: a=3 [4008000000000000] b=2 [4000000000000000] F=13 [402A000000000000] expected_bits=4008000000000000 4000000000000000 402A000000000000 => PASS
C19 Sheet2 transaction: a=1 [3FF0000000000000] b=3 [4008000000000000] F=16 [4030000000000000] expected_bits=3FF0000000000000 4008000000000000 4030000000000000 => PASS
C19 Sheet2 Undo: a=3 [4008000000000000] b=2 [4000000000000000] F=13 [402A000000000000] expected_bits=4008000000000000 4000000000000000 402A000000000000 => PASS
C19 Sheet2 Redo: a=1 [3FF0000000000000] b=3 [4008000000000000] F=16 [4030000000000000] expected_bits=3FF0000000000000 4008000000000000 4030000000000000 => PASS
C19 Sheet2 Undo 2: a=3 [4008000000000000] b=2 [4000000000000000] F=13 [402A000000000000] expected_bits=4008000000000000 4000000000000000 402A000000000000 => PASS
C19 Sheet2 Redo 2: a=1 [3FF0000000000000] b=3 [4008000000000000] F=16 [4030000000000000] expected_bits=3FF0000000000000 4008000000000000 4030000000000000 => PASS
CacheKeyNoSheet without C19: one sheet => PASS
CacheKeyNoSheet with C19: cached Sheet2 bits a=3FF0000000000000 b=4000000000000000 F=4026000000000000, expected a=4008000000000000 b=4000000000000000 F=402A000000000000 => FAILS as expected
C3 1900: a=22685 [40D6274000000000] b=-0.5 [BFE0000000000000] F=-15 [C02E000000000000] expected_bits=40D6274000000000 BFE0000000000000 C02E000000000000 => PASS
C3 1904: a=21954 [40D5708000000000] b=-0.5 [BFE0000000000000] F=-15 [C02E000000000000] expected_bits=40D5708000000000 BFE0000000000000 C02E000000000000 => PASS
C14 slope absolute change 4.557623146512178e-10; claimed b-only absolute floor 4.557623000000000e-10; witness 0.0000000004557623146512178/0.000000000455762314651482 => PASS
C14 spill-relative witness 4.557623146512178e-14; claimed floor 4.340505000000000e-14; ratio 1.050021402 => PASS
C8 intercept absolute witness 2.134881833626423e-5; claimed floor 2.134836e-5 => PASS
C15 intercept-only per-cell relative witness 2.033373106179069e-9; claimed floor 2.033179e-9 => PASS
Axis classifications: 32 full, 3 factorised, 1 uncredited M×B = 36 pairs
Full pairs: ["R×M", "R×C", "R×H", "M×C", "M×H", "T×C", "T×H", "C×H", "B×H", "T×B", "R×B", "B×C", "E×H", "E×C", "E×T", "E×B", "E×M", "S×R", "S×M", "S×T", "S×E", "S×B", "S×C", "S×H", "S×D", "D×R", "D×M", "D×T", "D×E", "D×B", "D×C", "D×H"]
Factorised pairs: ["R×T", "M×T", "R×E"]
RESULT PASS
```

## Findings

- **C19 and the hard counterexample:** Sheet1 uniquely fits `(1, 2, 11)`. Sheet2 uniquely fits `(3, 2, 13)` initially and after the kept `B3: 5→4` edit; after its transaction it fits `(1, 3, 16)`. Undo, Redo, Undo 2 and Redo 2 reproduce `(3,2,13)`, `(1,3,16)`, `(3,2,13)` and `(1,3,16)`. The modeled cache keyed by function and version returns Sheet1's `(1,2,11)` for Sheet2 when C19 is present, so it fails. With C19 removed there is one sheet and this counterexample does not trigger. These are the row's values and sequence (report lines 117–132 and row 72), checked by the independent oracle.
- **Change floors:** the four distinct stated floors are per-cell relative `2.033179e−9`, a-only absolute `2.134836e−5`, other-level absolute `4.557623e−10`, and spill-relative `4.340505e−14`. Recomputed C15's per-cell witness is `2.033373106179069e−9`; C8's a-only absolute witness is `2.134881833626423e−5`; C14's slope absolute witness is `4.557623146512178e−10` and spill-relative witness is `4.557623146512178e−14`. Each clears its stated floor. The table and paper argument are in report lines 73–99. I checked these fixed witnesses against the claims; I did not exhaustively prove the bound over the full credited input domain.
- **Axis pairs:** the report classifies 32 full, 3 factorised (`R×T`, `M×T`, `R×E`), and 1 uncredited (`M×B`), totaling 36. I counted the individual pairs in the grouped table entries (report lines 101–115); the Rust output prints the expanded count.
- **Date systems:** C3 recomputes to `(22685, −0.5, −15)` in 1900 and `(21954, −0.5, −15)` in 1904. Both checked draws also reproduce their 1900 and 1904 outputs bit for bit. Seeds `1213001` and `1213002` replay the row's n, x, y and H2, with no repair. Their starting values, walk orders, steps and return sequences match the round 2 blocks in the same committed report (lines 229–241 and 545–557); all generator words are printed in the output above.

## Limits

I recomputed two of eight draws, not the other six. I did not execute GridCraft, the absent adapter/cache or the XLSX reader, so the modeled sheet cache does not establish runtime evaluation order or cache behavior. The date checks use the row's serial values; they do not test XLSX date parsing. I counted the pair classification table and checked fixed floor witnesses, but did not regenerate every pair's underlying state coverage or exhaustively establish the analytical floors. Those areas remain unverified for this bounded recomputation.

Verdict GC102: accept 142cb1f76574dc40
