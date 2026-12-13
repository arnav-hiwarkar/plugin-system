# RB178 · SolidCraft SO121 round 5 recomputation

13 December 2026 UTC · SG1/SO-R1 · bounded independent recomputation

The working SO121 row hash command printed `e63a4a36714f0537`. The matching manifest row names this file as the recomputation review. I read the Round 5 section of `docs/system/plan/work/P20-solidcraft-gates/report.md` and did not read writer scratch.

## Recomputed

I wrote a dependency-free Rust probe under `/home/ash/.cache/rb178-1213/`. It implements the stated xorshift64 generator, integer grid draws, paired mm/in design order, role-specific last class, two swaps, and the `R` radius and height formulas. It prints each attempt's 34 generator words before its two specs. All eight generated seed words and the printed values for the 16 specs match the Round 5 transcript; every pair is reported there as attempt 1. The two complete specs shown below are draws 0 and 1. There was no draw mismatch.

The probe's exact command was:

```sh
cd /home/ash/.cache/rb178-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run -j 3 --offline --release > out
sha256sum Cargo.toml src/main.rs out
```

SHA-256: `Cargo.toml` `05747be0c8879687ebb083c5131459de5726d0910dfbcc67c1c5ec10b1cebdcd`; `src/main.rs` `ae8216f01e9e43bcffeb64c9be9f94b6238feb016c6828c7607ec23f688c15b5`; `out` `0176da65bd9683ea9c7bbca98b4b7d33f1e87ceb701d00244370fbba68f265c9`.

Probe output excerpt (the complete stdout, including all 272 generator words, is `out`):

```text
draw 0 seed=0xfa448bcc7f4a7c16 tries=1
Mm axis=0 base=[39.861, 34.972, 29.851] a=0.105 c=0.016 prime=35.134 order=[3, 0, 2, 1] walk=[25.971, 8.056, 5.221, 5.446] alt=25.11 reopen=36.994 group=[37.672, 9.679] flip=10.936 far=88.607
In axis=1 base=[1.062, 0.397, 0.7743] a=0.954 c=0.053 prime=0.5097 order=[0, 3, 2, 1] walk=[1.4095, 0.8351, 0.639, 6.956] alt=0.1267 reopen=0.6506 group=[0.2503, 0.1715] flip=0.2907 far=1.757
draw 1 seed=0x987c0585fe94f82b tries=1
Mm axis=1 base=[28.323, 36.989, 33.034] a=0.336 c=0.011 prime=20.397 order=[0, 3, 2, 1] walk=[3.582, 11.003, 7.0, 7.229] alt=17.058 reopen=27.293 group=[25.582, 32.309] flip=9.001 far=77.995
In axis=2 base=[1.4213, 1.0005, 1.3407] a=1.755 c=0.191 prime=1.3975 order=[2, 3, 1, 0] walk=[1.1818, 1.4992, 1.4965, 2.034] alt=0.4559 reopen=0.4977 group=[1.1948, 1.1204] flip=0.2745 far=2.6358
draw 2 seed=0x36b37f3f7ddf7440 tries=1
draw 3 seed=0xd4eaf8f8fd29f055 tries=1
draw 4 seed=0x732272b27c746c6a tries=1
draw 5 seed=0x1159ec6bfbbee87f tries=1
draw 6 seed=0xaf9166257b096494 tries=1
draw 7 seed=0x4dc8dfdefa53e0a9 tries=1
C1 drilled R: V=941.692397913541 mm^3 A=537.212343763855 mm^2
RB170 void: dV=0.004500000000 mm^3 dA=0.155884572681 mm^2 shells=2 expected=1
Shells clause present: each void has 2 shells; expected 1, so the shell check fails
Shells clause absent: this shell-count check does not reject the void
draw seed checks: PASS
```

For C1, `r=5 mm`, `H=12 mm`; the drilled formulas give `V=πr²H−π/4 = 941.692397913541 mm³` and `A=2πr(H+r)+π = 537.212343763855 mm²`. Both agree with the report's stated formulas. Each RB170 void uses half-size `0.15 mm`, giving removed volume `4(0.15³)/3 = 0.0045 mm³` and added boundary area `4√3(0.15²) = 0.155884572681 mm²`. Its exact body has two shells, against the required one. That integer mismatch rejects either void whenever the Shells clause runs. Removing the whole clause also removes the volume and area comparisons; the stated point samples do not intersect either listed void. Round 5 reports failure in all 592 sessions with the clause and passage without it; RB170's independent review also reports the latter. My probe verifies the deltas and shell-count consequence but does not enumerate all 592 procedures.

## Pin and source comparison

`docs/system/plan/joins/seams.tsv` uses SolidCraft seam commit `fbbba21c490a4c23f18f25a37293f722fed1f225`. The candidate pin is `979804475607c41c923b03001259d636a620a88f`. Same-line comparisons of the Round 5 shell-source citations matched for `kernel-solidcore/src/measure.rs:9–53`, `engine/src/cmd/inspect.rs:291–310` and `engine/src/schema/inspect.rs:1043–1049,1093–1098`. `kernel-solidcore/src/body.rs` differs by a 94-line shift: `shell_count` is at 5316–5320 in the candidate pin and 5222–5226 at the seam commit. The function body matches at its actual location. The app checkout HEAD was `2979eefe299ddee5a7a94c644579092e088da63b`; it was only read.

## Limits

I did not independently implement the full admission predicate or enumerate all 592 histories and states. I did not recompute the micro-void and bottom-cap dent ablation counts, the outward-normal variant, or the STL and mesh checks. The report records the full admission transcript and ablation table; these unverified figures are limits of this bounded recomputation, not findings. I did not run a SolidCraft app build or native kernel.

Verdict SO121: accept e63a4a36714f0537
