# RB124 · SO121 bounded recomputation

**Checked:** 2026-12-13 UTC. **Scope:** independent recomputation of the fixed geometry, C5 level pairs and transition gaps, plus draws 0 and 2 from the published generator. This is not a host or runner correctness review.

## Result

The row fingerprint is `2cdbac1407f6e444`, reproduced with `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates`. My dependency-free Rust probe reproduced the checked figures below and the selected draw values in Round 2 of `docs/system/plan/work/P20-solidcraft-gates/report.md`.

The pinned SolidCraft source commit resolves to `979804475607c41c923b03001259d636a620a88f`; the checkout HEAD read for context was `1dd23931a8531f6bbb430a43d1f5ac39ee9b6aba`. The SolidCraft entries in `docs/system/plan/joins/seams.tsv` use `fbbba21c490a4c23f18f25a37293f722fed1f225`. The two pins have different blobs for `doc/src/document.rs` (`11c994401fe2` vs `079c6995d8aa`), `doc/src/eval.rs` (`4cfc1b84dd6e` vs `f6185a7884a0`), `engine/src/cmd/features.rs` (`2a602db725ef` vs `5fb6c9310251`), and `engine/src/cmd/edit.rs` (the report records `872cfab770bf` vs `2aa037f58882`). I compared the diffs: the cited Cylinder schema, eval, feature-command and edit-command code spans have no changed hunks. There are unrelated additions in those files, including a `document.rs` feature-field insertion that shifts later line numbers. The report consistently identifies its source as the row pin.

## Probe

Source: `/home/ash/.cache/rb124-1213/probe/src/main.rs` (SHA-256 `19073082f75b5e285a1761c1b76b40a4fbcbafa05eed1ab0b20638d58ccadbef`). It has no dependencies or code comments. It computes the analytic stock from binary64 millimetre inputs, enumerates the nine C5 factors, measures the largest component change in `(radius, height, base)` across the listed edit edges, and implements the printed xorshift generator and admission sequence. It was built outside every app checkout with `-j 3 --offline`; no app checkout was built.

Command:

```sh
TMPDIR=/home/ash/.cache/rb124-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb124-1213/target \
cargo run --offline -j 3 \
  --manifest-path /home/ash/.cache/rb124-1213/probe/Cargo.toml
```

Output from the probe:

```text
C1 L_mm=[6.00000000000000000,8.00000000000000000,12.00000000000000000] r=5.00000000000000000 H=12.00000000000000000 base=[0.0, 0.0, -6.0]
C2 L_mm=[6.00000000000000000,8.00000000000000000,12.00000000000000000] r=5.50000000000000000 H=12.00000000000000000 base=[0.0, 0.0, -6.0]
C3 L_mm=[38.09999999999999432,2.03200000000000003,12.69999999999999929] r=6.93076636179545869 H=38.09999999999999432 base=[-19.049999999999997, 0.0, 0.0]
C4 L_mm=[2.00000000000000000,40.00000000000000000,30.00000000000000000] r=17.03329637837290989 H=40.00000000000000000 base=[0.0, -20.0, 0.0]
fixed C5 count=144 pairs=213 without_walk_rotation_0=195
C1 listed_transition_min=0.315072906367
C2 listed_transition_min=0.283009433972
C3 listed_transition_min=0.974542544658
C4 listed_transition_min=0.041517053308
fixed_C1_C4_smallest=0.041517053308
fixed_C5_smallest=0.178509966765
draw 0 seed=0xfa448bcc7f4a7c16 attempts=1 discarded_E_and_swaps=[6.807,[1, 0],9.481,[1, 1]]
mm axis=0 dims=[39.8610,34.9720,29.8510] a=0.105 c=0.016 prime_w=35.1340 order=[3, 0, 2, 1] walked=[25.971, 8.056, 5.221, 5.446] alt=25.1100 reopen=36.9940 group=[37.672, 9.679] r=23.09479656826045257 H=39.86099999999999710 base=[-19.9305, 0.0, 0.0] flip=10.9360 far=88.6070 dprime=32.9720 min=0.778029568
in axis=1 dims=[1.0620,0.3970,0.7743] a=0.954 c=0.053 prime_w=0.5097 order=[0, 3, 2, 1] walked=[1.4095, 0.8351, 0.639, 6.956] alt=0.1267 reopen=0.6506 group=[0.2503, 0.1715] r=17.64561000000000135 H=10.08380000000000010 base=[0.0, -5.0419, 0.0] flip=0.2907 far=1.7570 dprime=0.4770 min=0.664709093
draw 2 seed=0x36b37f3f7ddf7440 attempts=2 discarded_E_and_swaps=[1.749,[0, 0],5.024,[0, 1]]
mm axis=2 dims=[34.0130,14.2740,12.5190] a=1.025 c=0.112 prime_w=15.3810 order=[2, 3, 1, 0] walked=[11.239, 9.813, 12.23, 8.905] alt=22.6340 reopen=39.5560 group=[22.355, 36.349] r=19.46836767648467870 H=12.51900000000000013 base=[0.0, 0.0, -6.2595] flip=10.0250 far=57.6220 dprime=16.2740 min=0.289000000
in axis=0 dims=[1.1412,0.6317,0.4311] a=0.710 c=0.070 prime_w=0.9812 order=[3, 2, 1, 0] walked=[0.2326, 0.6661, 0.9605, 7.794] alt=1.1945 reopen=0.8700 group=[1.1292, 0.8519] r=10.42273631933864309 H=28.98647999999999669 base=[-14.493239999999998, 0.0, 0.0] flip=0.2173 far=2.2075 dprime=0.7117 min=0.244549640
Z cross discriminator stated_w_class_r=17.54017098004134922 RB102_E_as_cross_r=18.65788900038788256
generated_pair_smallest_checked=0.112394283962
```

The row's single class definition is cross/height `X=(d,w), Y=(h,d), Z=(w,h)`. Draw 2 is even, so its millimetre Z walk ends on the cross class, which the definition makes `w`. The probe therefore reproduces its printed last class `w` and alternative `22.634`. Under the RB102 `E`-as-Z-cross interpretation, the last class would instead be E and the printed class assignment would not replay. As a geometric counterfactual, applying the same numeric alternative to E while retaining the walked w gives radius `18.65788900038788256` mm instead of `17.54017098004134922` mm when the stated w-class alternative is applied. That number is only a discriminator; the same numeric alternative is outside the row's E grid. The row definition and generator agree with each other.

The computed minima match the report: C1–C4 minimum `0.041517053308` mm, C5 minimum `0.178509966765` mm, and generated-pair minimum `0.112394283962` mm. The pair projection contains 213 distinct level tuples. Removing the walk-rotation level 0 drops it to 195.

The probe's falsifiable mutation was run with:

```sh
TMPDIR=/home/ash/.cache/rb124-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb124-1213/target \
cargo run --offline -j 3 \
  --manifest-path /home/ash/.cache/rb124-1213/probe/Cargo.toml \
  -- --omit-walk-rotation-0
```

It failed at the 213-pair assertion with `left: 195`, `right: 213` (exit 101). The normal row run asserts 213 and exits successfully.

## Limits

I did not run SolidCraft, its native host, the reviewed runner, or a guest. I did not independently verify the report's 208 fixed and 256 drawn session outcomes, STL bytes, B-rep face naming and resolution, cache custody, hole participant scope, checkpoint behavior in the host, or mutant catalogue. I checked the row-level arithmetic, the indicated transition minima, C5 coverage, and generator replay; those limits do not change this recomputation verdict.

Verdict SO121: accept 2cdbac1407f6e444
