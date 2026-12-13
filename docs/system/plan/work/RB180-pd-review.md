# RB180 · PD034 Round 5 recomputation

**2026-12-13 22:39 UTC · plugins-home.** The committed report identifies PD034 as `1065b64d6ff9e012`. From the plugins-home checkout, `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates` printed the same hash. I read the Round 5 section of `docs/system/plan/work/P18-pdfcraft-gates/report.md`, row 33, the gate manifest, and the pinned PDFCraft sources at `80acbd07015b`. I did not read writer scratch.

## Probe

I wrote a dependency-free Rust probe at `~/.cache/rb180-1213/src/main.rs`. It has no code comments. It implements SplitMix64, the stated inclusive four-decimal grid, candidate generation and admission, and the affine page transforms. It checks draw 0's first page and draw 7's 0-degree page against the report, including their final states and consumed-word counts. It also models the three-leaf C12o page tree and the eight flat held fixtures.

Probe SHA-256: `142adf2f03727be3dd281beb96b1d23abbd5dabfe8862d1a85b34b4d4ebe15b5`.

Command:

```sh
cd ~/.cache/rb180-1213
CARGO_HOME="$PWD/cargo-home" TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --quiet
```

The probe printed every generator word for both checked attempts before reporting any result. Output:

```text
word-trace seed=0x5018121300000000 attempt=1 consumed=43 1:0x1555b2224a4906aa 2:0x0eb171a70febd535 3:0xf1d59a0b16051b71 4:0xf15548430d061610 5:0xef21b4f022541a18 6:0xed34c2b20ed7570f 7:0x33d7965651513287 8:0x3f9cb53ef6259aca 9:0x160a84bc0ac7d9e4 10:0xb1d8083808c683d3 11:0xeddc654415b00cfd 12:0x0088508a19252640 13:0x5fa39c3315f80d23 14:0xbb764f4e43152462 15:0x3a785d6a5e5c8565 16:0x90d1b02154291d7f 17:0xf7a4bf7cc8734afb 18:0x629093fee21dfc8e 19:0xa371abeb36c9cfdb 20:0xf7c5bc752ce14dfa 21:0xf1ddd5c77e703b02 22:0x18dc892ceeb57d0c 23:0xbd06fb8fab05a448 24:0x17d253a18e148e98 25:0x483223b32e13c2e2 26:0x872fb29ff2ed69cd 27:0x97ef23c6f28c01ae 28:0x8f0afd5a5c078de1 29:0x59c0324599f9f4ac 30:0xea882f5670758b91 31:0x3caf45b80e925f32 32:0x7f6aec77fd7d96ff 33:0xe1c0f74cc58d8fbd 34:0x28523b31c9884dee 35:0x18b79e871f920196 36:0x527c03f6d6521537 37:0x48bea1d2c95974bd 38:0xc09dd934757f9d12 39:0xc206cb50d29a1b87 40:0xb37825f9f1cc3039 41:0x8cfb11db57d799da 42:0x7be544bab40c4ddf 43:0xff1e8d693ac1c4fe
draw0 first page reproduces report: rot=270 crop=[23.1154, 15.5478, 541.912, 697.8161] label=REVIEW-07 request=[49.8428, 14.3211, 94.4932, 31.6246, 11.9] rect=[37.4365, 553.4801, 69.06110000000001, 647.9733] state=0xe369843b6182d787 words=43
word-trace seed=0x5018121300000007 attempt=1 consumed=45 1:0xca3be7f8c30d385c 2:0x322dddee784e7c31 3:0x108dd6dab718b9b7 4:0x75542bc3392a0f4e 5:0xfb04a3b35f3b005b 6:0x20e2471a4ef7bb50 7:0x2410bf3efe4faffd 8:0x69e3aa2efeaa75bb 9:0xa2adc4ad476f2c4c 10:0x618fbf45d3c27a01 11:0x1948ca7139afbf9e 12:0x35de596d4b249c09 13:0xd8f786c98dc8ef01 14:0xea406e3deb2a2d82 15:0xf2aff7052944f549 16:0x095bd99f7844e161 17:0xd28acdf4c956d385 18:0x6d6d394769040011 19:0xbe00987c75a335f8 20:0xf538209ab66d7030 21:0xfb3d1177ab220d86 22:0x1bfdcdd2045a914a 23:0xd330d17ba5e7e95e 24:0xf6def8cd83514da6 25:0x1a6c9da087de4702 26:0x15263540a929aa31 27:0x6f033b56361e0334 28:0xee2836ca3283d051 29:0xbb792bab2e3a5e7c 30:0xd4aee869554a25c1 31:0xac155a2814f407bf 32:0xd85cc9ed26fb505c 33:0x0329543f012ce582 34:0xa99026a89bfaf690 35:0x2b163fab27e65fa0 36:0xd80f6d1bb76893ba 37:0x7779c3832380a55b 38:0xcba28ffbfa378991 39:0x4b22869216b7ee2a 40:0xc4d2699643a243c9 41:0x239cf40b0a7b8830 42:0xb6d6efd31e6715f2 43:0x65df3a33e6d99461 44:0x43ec84e6194fc2b8 45:0xb671d96c6bfc3b74
draw7 0-degree page reproduces report: crop=[29.2384, 45.4397, 549.1414, 723.3392] label=REVIEW-04 request=[25.1366, 42.2422, 91.9512, 23.8565, 10.42] rect=[54.375, 87.6819, 146.3262, 111.5384] state=0x1fd877ae6017cfb8 words=45
C12o request page=2: reference order selects object 3, media=[0.0, 0.0, 632.0, 812.0], crop=[36.0, 48.0, 576.0, 744.0], rotate=90 => rect=[532.0, 66.0, 552.0, 156.0]; BFS/object-number select object 6 => rect=[54.0, 72.0, 144.0, 92.0]
C12o request page=0: reference order selects object 5, media=[0.0, 0.0, 632.0, 812.0], crop=[0.0, 0.0, 612.0, 792.0], rotate=0 => rect=[18.0, 24.0, 108.0, 44.0]; BFS/object-number select object 3 => rect=[532.0, 66.0, 552.0, 156.0]
C1 appearance geometry: page 2 BBox=[0 0 90 20] Matrix=[0 1 -1 0 552 66] PCTextRotate=90; page 0 BBox=Rect Matrix=absent PCTextRotate=absent; both content streams reproduce
flat draw 0: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 1: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 2: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 3: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 4: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 5: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 6: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
flat draw 7: admitted=true pages=4 BFS bindings=4/4 object-number bindings=4/4
C12o mixed-depth fixture: reference passes 2/2; BFS fails 2/2; ascending object-number fails 2/2
```

## Results

The selected draw values reproduce the committed report exactly. Both are admitted on attempt 1, and the state and word totals match: draw 0 consumes 43 words and ends at `0xe369843b6182d787`; draw 7 consumes 45 and ends at `0x1fd877ae6017cfb8`.

On the C12o fixture, the depth-first `/Kids` order is `[5,6,3]`; breadth-first and ascending object-number order are both `[3,5,6]`. For request index 2, the reference selects object 3. Its MediaBox `[0 0 632 812]`, inherited CropBox `[36 48 576 744]` and inherited `/Rotate 90` yield `/Rect [532 66 552 156]`. Page 0 selects object 5 with the same MediaBox, CropBox `[0 0 612 792]` and `/Rotate 0`, yielding `/Rect [18 24 108 44]`. These match the C1 report values. The BFS and object-number hosts select object 6 for index 2 and object 3 for index 0, yielding the report's wrong-order rectangles; both selected-page checks fail for each host. Page 2's reported appearance box and matrix are `[0 0 90 20]` and `[0 1 -1 0 552 66]`, with `/PCTextRotate 90`; page 0 uses its `/Rect` as `/BBox` and omits rotation and matrix.

Removing the mixed-depth fixture leaves the eight drawn files with flat `/Kids` in shuffled rotation order and leaf object numbers in that same order. The probe admits all eight, and both BFS and ascending-object-number walks preserve all four page bindings on every draw (8/8 draws; 32/32 pages). Restoring the C12o fixture makes both wrong walks fail both checked indices. This is the requested counterexample.

## Limits

I fully recomputed the printed input values and geometry only for draw 0's first page and draw 7's 0-degree page. For the other six draws, the probe checked admission and the flat-order binding relation, but did not compare every printed value or file receipt. For the C1 geometry I also recomputed the expected appearance boxes, matrix and content operands from the report's formulas; I did not generate or parse PDF bytes or check saved annotation dictionaries and streams. I did not reproduce the reported SHA-256 file receipts or run the pinned PDFCraft application. I did not recompute the other C12 inheritance fixtures, arithmetic controls, or prior-round fault results. These are limits of this bounded recomputation.

Verdict PD034: accept 1065b64d6ff9e012
