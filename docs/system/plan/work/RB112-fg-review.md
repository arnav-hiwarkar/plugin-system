# RB112 · FG062 round 4 recomputation

Checked 2026-12-13 21:08 UTC. I read FG062 at `figcraft.tsv:58` before Round 4 of `report.md:83-228`, then wrote an independent probe under `~/.cache/rb112-1213/`. The row hash printed by the required `xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` command is `4bd2d49b244b4af9`.

## Results

- The inverse passed four direct round trips and all 144 anchor-bin representatives. Two representatives from `s = unmix((k << 60) | t) xor mix(j + 1)`, with `t = 0`, were `(j=0,k=15) → 3e3327d4e9687c52` and `(j=4,k=8) → 4ceecae36d94961f`; each recovered its stated bin. For each of eight draws, the generated list represented all 144 `(anchor, bin)` classes.
- The strength-2 design reproduced 2,940 rows for draw 1613 and 2,870 for draw 1614. Its pair counts were 10,080/10,080 width×class, 2,870/2,870 width×randomness and 5,904/5,904 randomness×class. These equal the full pair products.
- The length array reproduced 5,858 rows. Its six pair counts were 5,757, 5,858, 2,121, 3,306, 1,197 and 1,218, totaling 19,457, the full set of length-level pairs.
- The selected generator attempts replayed: seed 1613, try 16, and seed 1614, try 14. Baseline, walk, third values, class order and local/remote origins match the report at six decimal places. Both generated class seed lists match the report exactly; they are included below.
- The anchor-0 saturation ablation triggers with the generated class design on all eight draws. Replacing those seeds with seed 7 leaves the fault untriggered: its `u0` is 0.465192451, below the fault threshold for all listed randomness values under 0.2. This reproduces the reported counterexample.
- The length-array control includes S width 10; the report's snapped result differs by 0.782408 units. Removing the length rows removes that S=10 witness. The printed cross-axis comparison has `r=0.1`, width 552 and anchor 4; the reported expected and faulty positions differ by 10.405055 units, and satisfy the stated axis conditions.

The inversion and arrays are recomputed by my probe. The selected draw values and class lists are generated from the printed algorithms, then compared with the Round 4 tables. For the two fault comparisons, the probe checks the printed expected/seen coordinates, their delta and the trigger conditions; I did not independently rebuild every contour point or renderer output.

## Probe

Command:

```sh
TMPDIR=/home/ash/.cache/rb112-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb112-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb112-1213/Cargo.toml
```

Probe source SHA-256: `src/main.rs` `de950a9207de394b8048987390fc8b61d811de889e99967aa3a6f9955640813c`.

Selected output (generator numbers are shown to six decimals; absent override is `none`; arrays remain in list order):

```text
inverse: 4/4 round trips passed
inversion: 144/144 anchor-bin representatives passed
inversion representative (j=0, k=15, t=0): seed=3e3327d4e9687c52, recovered bin=15
inversion representative (j=4, k=8, t=0): seed=4ceecae36d94961f, recovered bin=8
draw 1613: classes=42 rows=2940 width-class=10080/10080 width-random=2870/2870 random-class=5904/5904
draw 1613 class seeds: 288a9a2713ae06af 8b5c18bf3c2eb4cf 7f522f7694c4f6f0 afd09b0caf578dd4 4ecbadd80d18a41c d2b20ef239f75a56 115d617c88a46e55 91defe7856c1727c 4165543533335193 106053cfbc5b4b10 cb09ba84e28b5fe5 8185ac7b63c49c94 e7da84d5a68fb209 7b109128690c2f72 6a8dfb30f79d7bdf 800c184d0477393a 6929ed51d8be3b7c aaec99885771f150 79410d60c4d54a2c 8c563153ec6a9e8b 222128dff849b779 46f5cb365b2dc2aa 2ec4cc792323c43a b7f93832bbd46cf7 d24e700d595aaacc e2a8ae6c550ffc5a 455c39c1deb83216 a857e7ccd730709c b5b446ab26c244f0 4d0277f5b8985426 225d095fdd80d2b4 2f9614ed02b985c9 f328bde7c93623ff a85738cf281cdffc 288b92cfb291ffe7 7d0c759647049262 1d3582d08bdb3db0 750ef996cf8f6382 923b537d620693ba e08da77e40167a86 c7591eff875a4914 eca7864a54e5282d
draw 1614: classes=37 rows=2870 width-class=10080/10080 width-random=2870/2870 random-class=5904/5904
draw 1614 class seeds: 1db9e1b209676454 8172da3d6a5123bc f179901a014ce26e d446fc572af915d6 d5fda29ea0a802f5 fb05751cbdeb982e fcb3d187bf5e9182 08921ba5cbc4ce3c 9264e26d5f2fecca 33dff8b5e909a7a7 2f6b2d6ecc13f8d7 e1d0f60155c4501c 3721c7c3d79bab7f b9b2e10dbc5b84c8 07bb9ba0e806066a dad8b8be693d729e 995fec654e7bb29e b18cb42dfbf56f74 664ad4d2791a4dbf 98675b600b8fc9af a69928e2633f599d edb4af4d5cf13c5f f1149a31db97fce8 a397e40acfb57199 258a94b5bb3fc795 51110f3961c41658 6f3035d43b77a311 f692e77ab1ed6520 a400d570b514b129 d6cdb49e6d480081 a7a98c66a5bc014a b952c767e283914b 58a104778711aed0 83a6b8c67d3a2c18 c70354d1019e6dad a098026954d3f2bc 48de42a54ae26ef2
length array: rows=5858 pair counts=[5757, 5858, 2121, 3306, 1197, 1218] total=19457
length-array fault control: S=10 present=true; reported I1 x expected=-403.847318 seen=-404.629726 absolute-delta=0.782408; without length rows, S=10 witness absent
anchor 0 saturation fault: class-design triggers=[true, true, true, true, true, true, true, true]; seed-7-only triggers=false; seed 7 u0=0.465192451, margin below trigger at r=0.15=0.030221132
cross-axis reported comparison: r=0.1, w=552, anchor 4 expected=-540.830663 seen=-551.235718 signed-delta=-10.405055
replay 1613 try 16: seed=35b6de1131894bfa base=[0.575513, 44.732006, 12.693365, 1.881654, none, 523.185190] walk_seed=74e993a298166d86 third_seed=8030affe54aef744 walk=[1.074468, 92.725103, 4.775810, 1.108745, 67.525905, 365.780842] third=[1.407208, 32.147292, 18.853882, 1.588593, 57.283532, 428.601214] order=[4, 0, 5, 1, 3, 6, 2] origins=[0, 1, 1, 1, 0, 1, 0]
replay 1614 try 14: seed=93e1b3be40a693de base=[0.793331, 74.053146, 5.752111, 1.431497, none, 455.311536] walk_seed=3e69f5002718fa2b third_seed=02e8c20a90d9a8d0 walk=[1.768309, 50.395639, 17.564576, 0.964451, 63.477321, 339.728896] third=[1.131605, 35.037804, 36.137055, 0.811980, 93.673682, 594.880519] order=[1, 4, 2, 5, 0, 3, 6] origins=[1, 0, 1, 0, 1, 0, 1]
```

## Limits

I did not check the other six draws' field values, the earlier 22 and 154 fault catalogues, SVG/PNG/native-file semantics, the six-sink behavior, or whether the runner observations are feasible. Those remain limits for this bounded recomputation. No discrepancy or infeasible case appeared in the figures checked.

Verdict FG062: accept 4bd2d49b244b4af9
