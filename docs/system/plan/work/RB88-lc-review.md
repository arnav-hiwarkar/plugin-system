# RB88 · LC082 round 3 value recomputation

**Subject.** LightCraft LC082, row hash `3ad5f0726d3b4d43` (gate LG1/LC-R1), in `docs/system/plan/work/P14-lightcraft-gates/lightcraft.tsv`. Hash confirmed with `tools/xtask/target/debug/xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates` → `3ad5f0726d3b4d43`.
**Pin.** plugins-lightcraft `97d2fe48064c` (checked with `git --no-lazy-fetch -C plugins-lightcraft rev-parse`). This review reads the row's numbers only, not app code.
**Reviewer.** RB88. **Run.** 2026-12-13, about 20:19–20:30 UTC (`date -u`).

## Question

Do the row's new fixed values reproduce from the row text alone?

## Method

- Read the full `acceptance` field of LC082 first (43,617 characters, extracted to `~/.cache/rb88-1213/row.txt`). Then wrote the probe. Then read `report.md` Round 3.
- Probe: dependency-free Rust, `cargo 1.99.1`, release profile, offline, `-j 3`. Source in `~/.cache/rb88-1213/probe/src/main.rs`. Target and TMPDIR under `~/.cache/rb88-1213/`. No code comments.
- Binary32 operations use Rust `f32` (IEEE nearest-even, no fused multiply-add). Binary64 uses `f64`.
- Plate values use the row's formulas: splitmix64 finalizer, `k = mix(salt XOR (3(3072y+x)+c)) >> 41`, numerator `((5k)>>1) − 6291456`, scale `2^-23`, plus the row's overrides. Loader selector: `((2i+1)·3072) / (2n)` on both axes.
- Salts for the band counts are my own choice: `0x9E3779B97F4A7C15` and `0x0123456789ABCDEF`. The runner's draws are not known to me, so the counts below are not the admitted draws.

## Command and output

```sh
cd ~/.cache/rb88-1213/probe
export TMPDIR="$HOME/.cache/rb88-1213/tmp"
CARGO_TARGET_DIR="$HOME/.cache/rb88-1213/target" cargo build --release --offline -j 3
~/.cache/rb88-1213/target/release/rb88probe > ~/.cache/rb88-1213/run2.txt; echo "exit=$?"
```

Exit code 0. The probe prints each computed value beside the row's value and exits 1 on any mismatch. Full output (76 checks, 0 mismatches):

```text
== rb88 probe: LC082 round 3 fixed-value recomputation ==
OK   crop ticks (binary64, ties away)
     probe: scaled 68719476736.5 -> ticks 68719476737
     row:   68719476736.5 -> 68719476737
OK   crop back-scaled offset
     probe: 6.25000000009094947018e-2
     row:   1/16 + 2^-40
OK   crop top, sign +1
     probe: top 3.12500000000909494702e-1 bottom 8.12500000000909494702e-1
     row:   1/4 +(1/16+2^-40) = 3.12500000000909494702e-1
OK   crop top, sign -1
     probe: top 1.87499999999090505298e-1 bottom 6.87499999999090505298e-1
     row:   1/4 -(1/16+2^-40) = 1.87499999999090505298e-1
OK   L512 affine centre, k=1 sign -1
     probe: binary64 1.64999990463256835938e1 (exact true); binary32 bits 0x41840000
     row:   16.5-k*2^-20 -> 0x41840000
OK   L512 affine centre, k=3 sign -1
     probe: binary64 1.64999971389770507812e1 (exact true); binary32 bits 0x4183fffe
     row:   16.5-k*2^-20 -> 0x4183fffe
OK   L512 affine centre, k=3 sign +1
     probe: binary64 1.65000028610229492188e1 (exact true); binary32 bits 0x41840002
     row:   16.5+k*2^-20 -> 0x41840002
OK   L512 affine centre, k=1 sign +1
     probe: binary64 1.65000009536743164062e1 (exact true); binary32 bits 0x41840000
     row:   16.5+k*2^-20 -> 0x41840000
INFO affine when top is cast to binary32 first (k=3 minus)
     top 2.5000000000e-1 -> result bits 0x41840000 (row needs 0x4183fffe)
INFO binary64 route disagrees at n=512 i=0
     f32 [0x3f400000,0x3f400000,0x3f400000] vs f64-then-cast [0x3f400001,0x3f400001,0x3f400001]
INFO binary64 route disagrees at n=2560 i=0
     f32 [0x3f400000,0x3f400000,0x3f400000] vs f64-then-cast [0x3f400001,0x3f400001,0x3f400001]
OK   tie block i=0 at n=3072 (P at file x=540, y=192), f32 route
     probe: [0x3f400000,0x3f400000,0x3f400000]
     row:   0x3f400000 in all channels
INFO binary64 route disagrees at n=3072 i=0
     f32 [0x3f400000,0x3f400000,0x3f400000] vs f64-then-cast [0x3f400001,0x3f400001,0x3f400001]
OK   tie block i=1 at n=3072 (P at file x=564, y=192), f32 route
     probe: [0x3f400000,0x3f400000,0x3f400000]
     row:   0x3f400000 in all channels
OK   tie block i=2 at n=3072 (P at file x=588, y=192), f32 route
     probe: [0x3f400002,0x3f400002,0x3f400002]
     row:   0x3f400002 in all channels
OK   tie block i=3 at n=3072 (P at file x=612, y=192), f32 route
     probe: [0x3f400004,0x3f400004,0x3f400004]
     row:   0x3f400004 in all channels
OK   centre R, pick A, strength 0.75, grey 0.5
     probe: [0.375, 0.328125, 0.28125]
     row:   (0.375,0.328125,0.28125)
OK   centre R, pick B, strength 0.875, grey 0.5
     probe: [0.2734375, 0.328125, 0.3828125]
     row:   (0.2734375,0.328125,0.3828125)
OK   42 strength numerators are distinct and >1.9/1000 from the 0.005 and 0.01 grids
     probe: count 42 distinct 42 min grid distance 2/1000
     row:   42 values; min distance > 0.0019
INFO real-valued bound 0.001 times binary32 strength 0.732
     7.319999933243e-4 (below 0.000732: true)
OK   smallest binary32-quantised band magnitude times min strength
     probe: N=8389 -> 1.000046730042e-3 x 0.732 = 7.320341997143e-4
     row:   greater than 0.000732
OK   endpoint and ±2^-16 admissions over 42+2 strengths and both picks
     probe: all pass
     row:   all pass
OK   net and pick addresses at n=512
     probe: A file (771, 9) B file (2307, 9) net samples 1923 collide false
     row:   A and B in y<12 stripes near x=768 and 2304; 1923 distinct net samples; no collision
OK   net and pick addresses at n=2560
     probe: A file (768, 6) B file (2304, 6) net samples 1923 collide false
     row:   A and B in y<12 stripes near x=768 and 2304; 1923 distinct net samples; no collision
OK   net and pick addresses at n=3072
     probe: A file (768, 6) B file (2304, 6) net samples 1923 collide false
     row:   A and B in y<12 stripes near x=768 and 2304; 1923 distinct net samples; no collision
OK   small-input blocks n=512 salt 9e3779b97f4a7c15 at file x=[447, 471, 495, 519] y=195
     probe: [-0.0625, 0.0625, -0.03853357, 0.120880246]
     row:   -0.0625, 0.0625, odd(-), odd(+) in all channels
OK   small-input signs and alteration n=512 salt 9e3779b97f4a7c15
     probe: signs true clear-fixed-alters true round64-drawn-alters true
     row:   all true
OK   small-input blocks n=2560 salt 9e3779b97f4a7c15 at file x=[444, 468, 492, 516] y=192
     probe: [-0.0625, 0.0625, -0.03853357, 0.120880246]
     row:   -0.0625, 0.0625, odd(-), odd(+) in all channels
OK   small-input signs and alteration n=2560 salt 9e3779b97f4a7c15
     probe: signs true clear-fixed-alters true round64-drawn-alters true
     row:   all true
OK   small-input blocks n=3072 salt 9e3779b97f4a7c15 at file x=[444, 468, 492, 516] y=192
     probe: [-0.0625, 0.0625, -0.03853357, 0.120880246]
     row:   -0.0625, 0.0625, odd(-), odd(+) in all channels
OK   small-input signs and alteration n=3072 salt 9e3779b97f4a7c15
     probe: signs true clear-fixed-alters true round64-drawn-alters true
     row:   all true
OK   small-input blocks n=512 salt 123456789abcdef at file x=[447, 471, 495, 519] y=195
     probe: [-0.0625, 0.0625, -0.07406938, 0.115531564]
     row:   -0.0625, 0.0625, odd(-), odd(+) in all channels
OK   small-input signs and alteration n=512 salt 123456789abcdef
     probe: signs true clear-fixed-alters true round64-drawn-alters true
     row:   all true
OK   small-input blocks n=2560 salt 123456789abcdef at file x=[444, 468, 492, 516] y=192
     probe: [-0.0625, 0.0625, -0.07406938, 0.115531564]
     row:   -0.0625, 0.0625, odd(-), odd(+) in all channels
OK   small-input signs and alteration n=2560 salt 123456789abcdef
     probe: signs true clear-fixed-alters true round64-drawn-alters true
     row:   all true
OK   small-input blocks n=3072 salt 123456789abcdef at file x=[444, 468, 492, 516] y=192
     probe: [-0.0625, 0.0625, -0.07406938, 0.115531564]
     row:   -0.0625, 0.0625, odd(-), odd(+) in all channels
OK   small-input signs and alteration n=3072 salt 123456789abcdef
     probe: signs true clear-fixed-alters true round64-drawn-alters true
     row:   all true
OK   exact swatch i=0 n=3072 at file (780,192), salt 9e3779b97f4a7c15
     probe: [0.0, 0.0, 0.0] in block true
     row:   [0.0, 0.0, 0.0] at block x=768
OK   exact swatch i=1 n=3072 at file (804,192), salt 9e3779b97f4a7c15
     probe: [0.25, 0.0, 0.0] in block true
     row:   [0.25, 0.0, 0.0] at block x=792
OK   exact swatch i=2 n=3072 at file (828,192), salt 9e3779b97f4a7c15
     probe: [0.0, -0.25, 0.0] in block true
     row:   [0.0, -0.25, 0.0] at block x=816
OK   exact swatch i=3 n=3072 at file (852,192), salt 9e3779b97f4a7c15
     probe: [0.25, -0.25, 0.0] in block true
     row:   [0.25, -0.25, 0.0] at block x=840
OK   exact swatch i=4 n=3072 at file (876,192), salt 9e3779b97f4a7c15
     probe: [0.0, 0.0, 0.5] in block true
     row:   [0.0, 0.0, 0.5] at block x=864
OK   exact swatch i=5 n=3072 at file (900,192), salt 9e3779b97f4a7c15
     probe: [0.25, 0.0, 0.5] in block true
     row:   [0.25, 0.0, 0.5] at block x=888
OK   exact swatch i=6 n=3072 at file (924,192), salt 9e3779b97f4a7c15
     probe: [0.0, -0.25, 0.5] in block true
     row:   [0.0, -0.25, 0.5] at block x=912
OK   exact swatch i=7 n=3072 at file (948,192), salt 9e3779b97f4a7c15
     probe: [0.25, -0.25, 0.5] in block true
     row:   [0.25, -0.25, 0.5] at block x=936
OK   exact swatch i=8 n=3072 at file (972,192), salt 9e3779b97f4a7c15
     probe: [1.0, 0.0, 0.0] in block true
     row:   [1.0, 0.0, 0.0] at block x=960
OK   exact swatch i=9 n=3072 at file (996,192), salt 9e3779b97f4a7c15
     probe: [0.0, 1.0, 0.0] in block true
     row:   [0.0, 1.0, 0.0] at block x=984
OK   exact swatch i=10 n=3072 at file (1020,192), salt 9e3779b97f4a7c15
     probe: [1.0, 1.0, 0.0] in block true
     row:   [1.0, 1.0, 0.0] at block x=1008
OK   exact swatch i=11 n=3072 at file (1044,192), salt 9e3779b97f4a7c15
     probe: [0.0, 0.0, 1.0] in block true
     row:   [0.0, 0.0, 1.0] at block x=1032
OK   exact swatch i=12 n=3072 at file (1068,192), salt 9e3779b97f4a7c15
     probe: [1.0, 0.0, 1.0] in block true
     row:   [1.0, 0.0, 1.0] at block x=1056
OK   exact swatch i=13 n=3072 at file (1092,192), salt 9e3779b97f4a7c15
     probe: [0.0, 1.0, 1.0] in block true
     row:   [0.0, 1.0, 1.0] at block x=1080
OK   exact swatch i=14 n=3072 at file (1116,192), salt 9e3779b97f4a7c15
     probe: [1.0, 1.0, 1.0] in block true
     row:   [1.0, 1.0, 1.0] at block x=1104
OK   exact swatch i=15 n=3072 at file (1140,192), salt 9e3779b97f4a7c15
     probe: [1.0, 0.9375, 0.875] in block true
     row:   [1.0, 0.9375, 0.875] at block x=1128
OK   exact swatch i=16 n=3072 at file (1164,192), salt 9e3779b97f4a7c15
     probe: [0.8125, 0.875, 0.9375] in block true
     row:   [0.8125, 0.875, 0.9375] at block x=1152
OK   exact swatch i=17 n=3072 at file (1188,192), salt 9e3779b97f4a7c15
     probe: [0.7735977, 0.7590866, 0.76854706] in block true
     row:   [0.7735977, 0.7590866, 0.76854706] at block x=1176
OK   equal-to-pick swatches give +0 in every RGB channel
     probe: A [0x00000000,0x00000000,0x00000000] B [0x00000000,0x00000000,0x00000000] Z [0x00000000,0x00000000,0x00000000]
     row:   0x00000000 in every channel
OK   exact swatch i=0 n=3072 at file (780,192), salt 123456789abcdef
     probe: [0.0, 0.0, 0.0] in block true
     row:   [0.0, 0.0, 0.0] at block x=768
OK   exact swatch i=1 n=3072 at file (804,192), salt 123456789abcdef
     probe: [0.25, 0.0, 0.0] in block true
     row:   [0.25, 0.0, 0.0] at block x=792
OK   exact swatch i=2 n=3072 at file (828,192), salt 123456789abcdef
     probe: [0.0, -0.25, 0.0] in block true
     row:   [0.0, -0.25, 0.0] at block x=816
OK   exact swatch i=3 n=3072 at file (852,192), salt 123456789abcdef
     probe: [0.25, -0.25, 0.0] in block true
     row:   [0.25, -0.25, 0.0] at block x=840
OK   exact swatch i=4 n=3072 at file (876,192), salt 123456789abcdef
     probe: [0.0, 0.0, 0.5] in block true
     row:   [0.0, 0.0, 0.5] at block x=864
OK   exact swatch i=5 n=3072 at file (900,192), salt 123456789abcdef
     probe: [0.25, 0.0, 0.5] in block true
     row:   [0.25, 0.0, 0.5] at block x=888
OK   exact swatch i=6 n=3072 at file (924,192), salt 123456789abcdef
     probe: [0.0, -0.25, 0.5] in block true
     row:   [0.0, -0.25, 0.5] at block x=912
OK   exact swatch i=7 n=3072 at file (948,192), salt 123456789abcdef
     probe: [0.25, -0.25, 0.5] in block true
     row:   [0.25, -0.25, 0.5] at block x=936
OK   exact swatch i=8 n=3072 at file (972,192), salt 123456789abcdef
     probe: [1.0, 0.0, 0.0] in block true
     row:   [1.0, 0.0, 0.0] at block x=960
OK   exact swatch i=9 n=3072 at file (996,192), salt 123456789abcdef
     probe: [0.0, 1.0, 0.0] in block true
     row:   [0.0, 1.0, 0.0] at block x=984
OK   exact swatch i=10 n=3072 at file (1020,192), salt 123456789abcdef
     probe: [1.0, 1.0, 0.0] in block true
     row:   [1.0, 1.0, 0.0] at block x=1008
OK   exact swatch i=11 n=3072 at file (1044,192), salt 123456789abcdef
     probe: [0.0, 0.0, 1.0] in block true
     row:   [0.0, 0.0, 1.0] at block x=1032
OK   exact swatch i=12 n=3072 at file (1068,192), salt 123456789abcdef
     probe: [1.0, 0.0, 1.0] in block true
     row:   [1.0, 0.0, 1.0] at block x=1056
OK   exact swatch i=13 n=3072 at file (1092,192), salt 123456789abcdef
     probe: [0.0, 1.0, 1.0] in block true
     row:   [0.0, 1.0, 1.0] at block x=1080
OK   exact swatch i=14 n=3072 at file (1116,192), salt 123456789abcdef
     probe: [1.0, 1.0, 1.0] in block true
     row:   [1.0, 1.0, 1.0] at block x=1104
OK   exact swatch i=15 n=3072 at file (1140,192), salt 123456789abcdef
     probe: [1.0, 0.9375, 0.875] in block true
     row:   [1.0, 0.9375, 0.875] at block x=1128
OK   exact swatch i=16 n=3072 at file (1164,192), salt 123456789abcdef
     probe: [0.8125, 0.875, 0.9375] in block true
     row:   [0.8125, 0.875, 0.9375] at block x=1152
OK   exact swatch i=17 n=3072 at file (1188,192), salt 123456789abcdef
     probe: [0.77721405, 0.7709656, 0.7647171] in block true
     row:   [0.77721405, 0.7709656, 0.7647171] at block x=1176
OK   equal-to-pick swatches give +0 in every RGB channel
     probe: A [0x00000000,0x00000000,0x00000000] B [0x00000000,0x00000000,0x00000000] Z [0x00000000,0x00000000,0x00000000]
     row:   0x00000000 in every channel
OK   drawn small-band witnesses n=512 salt 9e3779b97f4a7c15
     probe: R[-,+,-,+]->[345, 373, 780, 801] G->[360, 345, 774, 798] B->[359, 322, 820, 790]
     row:   every sign in both bands, every channel, >0
OK   drawn small-band witnesses n=2560 salt 9e3779b97f4a7c15
     probe: R[-,+,-,+]->[8845, 8958, 19324, 19988] G->[8880, 8903, 19676, 19353] B->[9047, 8998, 19712, 19741]
     row:   every sign in both bands, every channel, >0
OK   drawn small-band witnesses n=3072 salt 9e3779b97f4a7c15
     probe: R[-,+,-,+]->[12931, 12892, 27944, 28773] G->[12874, 12882, 28306, 27894] B->[12954, 12950, 28418, 28459]
     row:   every sign in both bands, every channel, >0
OK   drawn small-band witnesses n=512 salt 123456789abcdef
     probe: R[-,+,-,+]->[352, 375, 813, 799] G->[378, 341, 780, 820] B->[380, 369, 812, 765]
     row:   every sign in both bands, every channel, >0
OK   drawn small-band witnesses n=2560 salt 123456789abcdef
     probe: R[-,+,-,+]->[9031, 9046, 19843, 19968] G->[9116, 9398, 19823, 19491] B->[9150, 8929, 19839, 19831]
     row:   every sign in both bands, every channel, >0
OK   drawn small-band witnesses n=3072 salt 123456789abcdef
     probe: R[-,+,-,+]->[12930, 13052, 28440, 28850] G->[13016, 13490, 28448, 27969] B->[13188, 12961, 28528, 28590]
     row:   every sign in both bands, every channel, >0
INFO closest binary16 rounding midpoint among new fixed inputs
     min |frac-0.5| = 0.000e0 at value 2.9802322387695313e-8; within 1e-3: [(2.9802322387695313e-8, 0.0)]
INFO binary32 products s*(base-P) for s=0.75 within 1e-3 of a half ulp, not an exact tie
     count 0 first None
INFO odd numerator 1/256 gap over 200000 random words
     true
RESULT all 76 checks match
```


## Results, by check

Measured by the probe unless marked otherwise.

| Row value | Probe result | Status |
|---|---|---|
| Tie blocks i=0..3, R words `3f400000 3f400000 3f400002 3f400004` in every channel (acceptance, `LC-R1 fixed value` tie case) | Same words at n=512, 2560, 3072, pick A, strength 0.75, all channels | Reproduces |
| Tie P values: `A−q` exact in binary64 and exact as binary32 (q = 1+2^-24, 1−2^-25, 1+2^-23, 1+3·2^-23) | Exact for every channel | Reproduces |
| Ties: `1+2^-24` and `1−2^-25` round to 1; products tie to even `3f400002`, `3f400004` | Same | Reproduces |
| Crop offset: `2^40·(1/16+2^-41) = 68719476736.5`, ties away → `68719476737` ticks | Exact in binary64 | Reproduces |
| Crop top `1/4 ± (1/16+2^-40)`, bottom `top + 1/2` | Exact in binary64, both signs | Reproduces |
| L512 affine centre `16.5 ± k·2^-20` (k=1, 3), binary32 bits `41840000` (k=1, both signs), `4183fffe` and `41840002` (k=3) | Exact binary64, then one cast: `41840000`, `4183fffe`, `41840002` | Reproduces |
| Centre R, pick A, strength 0.75, grey 0.5: `(0.375, 0.328125, 0.28125, 1)` | `(0.375, 0.328125, 0.28125)` | Reproduces |
| Centre R, pick B, strength 0.875, grey 0.5: `(0.2734375, 0.328125, 0.3828125, 1)` | Same | Reproduces |
| 42 strength numerators, distinct, > 0.0019 from 0.005 and 0.01 grids | 42 distinct, minimum distance 2/1000 | Reproduces, but only from the Walk text (see gap 2) |
| Min magnitude × min strength `> 0.000732` | Real bound `0.001 × 0.732` (binary32) = `7.319999933e-4`, below 0.000732. Smallest sampled band value `8389·2^-23` gives `7.320342e-4` | Holds only on the binary32 grid (finding F1) |
| Endpoint blocks: R > 1.00002 (grey −0.75) and R < −0.00002 (grey 1.75); ±2^-16 pairs with magnitude in (1e-5, 2e-5) | Pass for 44 strengths × 2 picks | Reproduces |
| Net addresses: A and B picks at n=512 → file (771,9), (2307,9); at n=2560 and 3072 → (768,6), (2304,6); 1923 net samples, no collision | Same | Reproduces |
| Small-input blocks at x=444+24i (file 444, 468, 492, 516; at n=512, 447, 471, 495, 519 on row 195): `−0.0625`, `+0.0625`, odd with sign −, odd with sign + | Same, at every n and both salts | Reproduces |
| Odd numerators ≥ 1/256 from the 1/64 grid | Checked over 200,000 random words | Reproduces |
| Clearing a fixed input, or rounding a drawn input to the nearest 1/64, alters R by > 0.00002 in every channel, all strengths and picks | Pass | Reproduces |
| 18 exact swatches at `floor((780+24i)n/3072)` in the intended blocks, for n = 512, 2560, 3072 | Each sample lies in its block, values exact | Reproduces |
| Equal-to-pick swatches give +0 in every RGB channel | Bit pattern `0x00000000` for A, B and Z (salt-dependent Z, two salts) | Reproduces |
| Band witnesses: every sign in (0.001, 0.03) and (0.0625, 0.125), each channel, each n | Counts for my two salts: smallest 322 (B, (0.001,0.03), positive, n=512, salt `9e3779b97f4a7c15`); largest 28,850 (R, (0.0625,0.125), positive, n=3072, salt `0123456789abcdef`) | Passes for my salts only |

### Probe summary lines (copied from the run)

- `real-valued bound 0.001 times binary32 strength 0.732`: `7.319999933243e-4 (below 0.000732: true)`
- `smallest binary32-quantised band magnitude times min strength`: `N=8389 -> 1.000046730042e-3 x 0.732 = 7.320341997143e-4`
- `affine when top is cast to binary32 first (k=3 minus)`: result `0x41840000` (row needs `0x4183fffe`)
- `binary64 route disagrees` at every n, tie block i=0: f32 route `0x3f400000`, f64-then-cast `0x3f400001`, in all channels
- `closest binary16 rounding midpoint among new fixed inputs`: `min |frac-0.5| = 0` at value `2^-25`
- `binary32 products s*(base-P) for s=0.75 within 1e-3 of a half ulp, not an exact tie`: count 0

## Counterexample check (any new fixed value within 1e-3 of a rounding half)

- **binary32 products** `s·(base−P)` for s = 0.75, bases A (all channels) and B (red), and every new fixed P: no value within 1e-3 of a half ulp, except the designed exact ties. Tie blocks sit at exactly 0.5 by design, so the check does not flag them. Scope: 0.75 only; s = 0.875 and the 42 numerators are not in this sweep.
- **binary16 rounding** of new fixed P values: one value sits exactly on a binary16 half. It is `2^-25`, the red channel of tie block i=1 (`1 − (1 − 2^-25)`). Round-half-even takes it to 0. This does not change block i=1, because `base − 0 = 1` gives the same word `3f400000`. It does mean that block cannot detect a binary16 rounding of P. No other new fixed value is within 1e-3 of a binary16 half. The odd numerators are not exact in binary16, but their distance to a binary16 half was not swept.
- **Result: no counterexample.** No new fixed value sits within 1e-3 of an unintended rounding half in the conversions the row names, within the scope above.

## Gaps: values the row text does not define

1. **H's centred crop and H's pick stripes and side marks.** These are named as H's, and H is only partly in this row (the plate and oracle text). The crop rectangle is not written out. The walk's `Y` crop (full width, top 1/4, bottom top + 1/2) is the likely match, but the row does not say so. The centre R words above fit A and B stripes on grey 0.5, so the pick colours are consistent with the row. The crop itself was not separately confirmed.
2. **The 42 numerators.** The net says "the 42 H strength numerators". Their definition (`732+5i+j`, `812+5i+j`, `902+5i+j`, i 0..6, j 0..1) is in the walk's `S` paragraph. The net should cite that paragraph.
3. **"All three strengths"** (exact-colour and small-input checks). The row never names the three. I took the 42 numerators plus 0.75 and 0.875 as the full set. This is a reading, not a stated value.
4. **Salt-dependent values** (Z, the drawn plates, the odd numerators) reproduce only for a given salt. I checked two salts. The runner's draws are not known to me.
5. **The middle-row binary16 witness** (a drawn level that binary16 rounding changes by > 0.00002) depends on a draw. Not checked.

## Findings

- **F1 (wording, minor).** "The minimum magnitude times the minimum strength is greater than 0.000732." The open band bound `0.001` is not attained by any sampled value. Taken literally with the binary32 strength `0.732`, the real product is `7.319999933e-4`, which is below `0.000732`. The claim holds because sampled magnitudes lie on the 2^-23 grid, where the smallest value above 0.001 is `8389·2^-23`. Suggested wording: "the smallest sampled band magnitude, 8389·2^-23, times the minimum strength." The margin to the 2e-5 threshold is large, so the test's purpose is unaffected.
- **F2 (precision, informational).** The binary64 route to R differs from the row's f32 route at tie block i=0 (`0x3f400001` against `0x3f400000`). The row already says "nearest-even f32 at each operation, no fusion", and that sentence is what makes block 0 discriminate. So the claim "binary32 and f64 agree" is true for the crop and affine path (one binary64 computation, one cast), but false for the R formula. Keep the f32 sentence.
- **F3 (crop precision, informational).** Casting the top coordinate to binary32 before the affine gives `41840000` at k=3 (minus), against the row's `4183fffe`. The row's binary64 pin discriminates this fault, which is the TA1 round-2 finding.
- **F4 (cross-reference, not a value error).** TA1-tie-audit.md row N3 gave `16.5 ± 2^-18` for k=3. The probe gives `16.5 ± k·2^-20`, which matches the row. Under the row's formula, `64·k·2^-26 = k·2^-20`. TA1 N3 used the wrong scale. This review does not change the row.

## Verdict basis

Every fixed value that the row states as a number reproduces, including the tie words, the crop tick and binary64 values, the affine bits, the centre R values, the swatch positions, the small-input blocks and the net and pick addresses. The one inequality that is literally false as written (F1) holds on the sampled grid. The wording gaps (1 to 3) are about where values are defined, not wrong values. My band counts use two salts of my choosing, so they do not test the runner's draws. I did not review the implementation, so this verdict covers only the value check. The seed is feasible: the swatch, net and small-input admissions pass for every strength, pick and width I tested.

## Scratch

- Probe source: `~/.cache/rb88-1213/probe/src/main.rs`
- Full run output: `~/.cache/rb88-1213/run2.txt`
- Row extract: `~/.cache/rb88-1213/row.txt`
- First run (before the F1 check was corrected): `~/.cache/rb88-1213/run1.txt` (one FAIL on the literal 0.001 bound, see F1)

Verdict LC082: accept 3ad5f0726d3b4d43
