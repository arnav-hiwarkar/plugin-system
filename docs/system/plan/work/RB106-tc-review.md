# RB106 · TG174 recomputation

Checked 2026-12-13 20:48 UTC. The row hash from `xtask joins docs --hash texturecraft TG174 docs/system/plan/work/P15-texturecraft-gates` is `68afe32bc9dc5a7c`.

I read TG174 at `docs/system/plan/work/P15-texturecraft-gates/texturecraft.tsv:95` before reading the round 4 report. I then built a dependency-free Rust probe from the row and report. The source is `/home/ash/.cache/rb106-1213/src/main.rs`, SHA-256 `69c0c6ad35ba1fd23a4c5f09e5590427e2fca002f4a7db1ffed22164c18ff00f`.

## Recomputations

The SplitMix64 implementation and seed derivation regenerate the first two report records exactly: seed `54433137342d5031` gives y=47, initial reverse direction, order `[4,3,2,1,0,5]` and all three recipes' endpoint, direction and six binary32 words; seed `54433137342d5032` gives y=45, initial forward direction, order `[0,5,3,4,1,2]` and the corresponding three recipes. The probe asserts every recorded field. Their oriented-mask results at e=3 and e=7 also match the report: draw 1 red words `(7886,11283)` forward and `(11283,7886)` reverse; draw 2 `(9475,15421)` and `(15421,9475)`. A gutter retained from the old direction therefore fails at both longer endpoints. The endpoint schedule contains all 90 ordered distinct pairs over −2 through 7 px, including −1→0 and 0→−1, with both directions, six states and V/B/E: 3,240 sequences per draw.

The 17×9 Height/flow grid has 153 points. Its stated gaps are δH=0.25 mm and δflow=0.125; the row also gives δRGB=1/16 and δmask=0.125. At the counterexample grid point H=1.25 mm and flow=1, the pinned formula gives Height word 53,247. The broken table maps 1.25 mm to 1 mm and gives 49,151. Thus the Height-by-flow grid catches the RB83 fault. The probe also checks all 153 H/F coordinates are enumerated.

The probe's negative controls are falsifiable. `--remove-crossing` removes one pair (90→89) and exits 101. `--one-dab-host` leaves the new destination red at 0 instead of 11,283 for −1→0 and exits 101. The unmutated row passes.

## Probe command and output

```text
TMPDIR=/home/ash/.cache/rb106-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb106-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb106-1213/Cargo.toml
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
Running `/home/ash/.cache/rb106-1213/target/debug/rb106-recompute`
draw seed 54433137342d5031: y=47, initial-direction=1, order=[4, 3, 2, 1, 0, 5], recipes=[[1, 1, 1048921946, 1055545323, 1042352056, 3218086035, 1059672283, 1060301865], [2, 0, 1061268501, 1042851681, 1059769591, 1070993792, 1062973989, 1054352999], [5, 1, 1057146909, 1059589437, 1055040429, 1050502427, 1057214689, 1062396131]]
ordered mask e=3: forward [7886, 11283]; reverse [11283, 7886]
ordered mask e=7: forward [7886, 11283]; reverse [11283, 7886]
draw seed 54433137342d5032: y=45, initial-direction=0, order=[0, 5, 3, 4, 1, 2], recipes=[[1, 0, 1050637551, 1056406698, 1042775244, 3219888630, 1061251656, 1058884895], [2, 1, 1061243117, 1047528968, 1058476000, 1071330695, 1064012163, 1051131740], [6, 0, 1057404037, 1061152637, 1053354789, 1052344901, 1056832974, 1062514041]]
ordered mask e=3: forward [9475, 15421]; reverse [15421, 9475]
ordered mask e=7: forward [9475, 15421]; reverse [15421, 9475]
endpoint ordered pairs: 90 (including -1 -> 0 and 0 -> -1)
endpoint product: 90 pairs x 2 directions x 6 states x 3 sinks = 3240 sequences per draw
Height x flow grid: 153 points; δH=0.25 mm, δflow=0.125
Height counterexample: (H=1.25 mm, flow=1) => 53247, broken H=1.0 mm table => 49151
ordered-mask endpoint witnesses at e=3,7: 72 hit-order samples; one-dab destination-chart mutant caught
```

The round 4 report is `docs/system/plan/work/P15-texturecraft-gates/report.md`, “Exact draw generator and replay” and “RB83 · Warm seam edits and guest values.” It reports the same first two records and the same counterexample and oriented-mask words. I did not independently replay all eight draws or the full native route model. Live X69 captures, real V/B/E delivery, native history, cache receipts, PNG writer/reimport, and all other round 4 matrices remain outside this bounded recomputation; these are limits, not row mismatches.

Verdict TG174: accept 68afe32bc9dc5a7c
