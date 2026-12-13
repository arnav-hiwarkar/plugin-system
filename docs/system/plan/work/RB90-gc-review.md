# GC102 independent recomputation

## Method

I read the GC102 row in `docs/system/plan/work/P17-gridcraft-gates/gridcraft.tsv` before the writer report or probe. I wrote a dependency-free Rust probe under `~/.cache/rb90-1213/`. It enumerates every pair-defined line, scores absolute residuals as exact rational values, compares fits by cross multiplication, and rounds the resulting ratios to binary64 for the dependent calculation. The probe contains no code comments.

Command:

```sh
TMPDIR=/home/ash/.cache/rb90-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb90-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb90-1213/Cargo.toml
```

Probe SHA-256: `d7fc13b90121812bba2a19f8a9a36e40ef2447040ed65d13e2a2cbadd00a770d` (`src/main.rs`). The run took under 15 seconds.

## Recomputed figures

The fixed C1 vectors reproduce exactly. For x=[0,1,2,3,4], y=[1,3,40,7,9], the unique fit is (a,b)=(1,2), and with H2=5, F2=11. Adding 2 to every y gives (3,2,13); the third y vector [40,4,7,10,13] gives (1,3,16).

The C2 fixed witness also reproduces: x=[0,3,7,9,11], y=[1,−9,10,−9,60], H2=5 gives (a,b)=(1,9/7), binary64 b=1.2857142857142858, and F2=7.428571428571429. The pinned `craft-libs` `num()` at 842aedc3b7fd (`crates/xlsx/src/write.rs:10-20`) emits `1.2857142857142858`; 15 significant digits emit `1.28571428571429`.

For the report's complete feasibility witness, seed 1256, n=8, x=[45707,45670,45721,45695,45687,45674,45703,45676], y=[136,−415,102,−378,134,237,124,495], H2=45670, my probe finds the unique exact fit (503849/9,−11/9). It rounds to a=55983.22222222222 and b=−1.2222222222222223; F2=164.33333333332848. The pinned writer emits those same shortest decimal strings. A 15-significant-digit encoding of b is `-1.22222222222222`, which does not parse to the same binary64 value.

I additionally recomputed the seed 1274 figures from the writer's cached probe output, since its vector is not printed in the report: (a,b)=(-4060247/14,87/14), binary64 a=-290017.64285714284, b=6.214285714285714, F2=-83.92857142852154. The pinned writer's shortest strings match those values; 15 significant digits for b give `6.21428571428571`. This calculation confirms the second cached witness, but it cannot count as a replay from the report.

For the one-cell edit share, I enumerated all replacements for seed 1256 over x=[min(x)−60,min(x)+120] and y=[−500,500], excluding the unchanged value and non-unique fits. 6,230 of 9,440 edits change a or b, or 66.0%. I repeated this for seed 1388: 5,682 of 10,620, or 53.5%. Both endpoints match the reported range. The share is therefore correct for these two witnesses and this stated edit distribution.

Probe output for the checked figures:

```text
C1 first: a=Rat { n: 1, d: 1 } b=Rat { n: 2, d: 1 } scaled_l1=35 ties=1
C1 first binary64: a=1 b=2 F=11
C1 raised: a=Rat { n: 3, d: 1 } b=Rat { n: 2, d: 1 } ties=1
C1 final: a=Rat { n: 1, d: 1 } b=Rat { n: 3, d: 1 } ties=1
C2 held: a=Rat { n: 1, d: 1 } b=Rat { n: 9, d: 7 } ties=1; binary64 a=1.0 b=1.2857142857142858 F=7.428571428571429
value=1.2857142857142858 shortest=1.2857142857142858 15dp=1.28571428571429
value=7.428571428571429 shortest=7.428571428571429 15dp=7.42857142857143
draw1256: a=Rat { n: 503849, d: 9 } b=Rat { n: -11, d: 9 } ties=1; binary64 a=55983.22222222222 b=-1.2222222222222223 F=164.33333333332848; file a=55983.22222222222 b=-1.2222222222222223 F=164.33333333332848
draw1274: a=Rat { n: -4060247, d: 14 } b=Rat { n: 87, d: 14 } ties=1; binary64 a=-290017.64285714284 b=6.214285714285714 F=-83.92857142852154; file a=-290017.64285714284 b=6.214285714285714 F=-83.92857142852154
draw1256 sensitivity: 6230/9440 = 66.0%
draw1388 sensitivity: 5682/10620 = 53.5%
```

The report gives all input values and edits for seed 1256. It names seven other admitted seeds, but does not give their vectors or walks. The report also does not specify the generator algorithm/constants and ordered admission algorithm needed to recreate those draws. I could read seed 1274's values from `~/.cache/p17-1213/run5.txt`, but those are not in the report and are not replay evidence. Thus seven of the claimed eight admitted draws cannot be replayed from the report as required. This is a concrete replay gap, even though the checked numeric results reproduce.

The xtask row hash prints `58abab4521442c79`. The cited GridCraft seam paths are unchanged between `607466faeaf4` and `b47485df8184`; the diff between those revisions touches six unrelated engine files.

## Limits

I did not execute GridCraft, its proposed adapter, the guest or the runner. The second held witness's values came from the writer's cache, not from the report. I checked the sensitivity endpoints for two draws, not all eight. The report's model, file integration and runner receipts remain unverified.

Verdict GC102: reject 58abab4521442c79
