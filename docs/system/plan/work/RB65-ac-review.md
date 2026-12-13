# RB65 independent recomputation: AC116 round 3

Date: 2026-12-13 19:47 UTC (`date -u`).

## Inputs

- Read `RULES.md` and `AGENTS.md` first.
- Candidate row: `docs/system/plan/work/P13-anicraft-gates/anicraft.tsv`, AC116.
- Candidate manifest names AG1/AC-T1 and AG2/AC-T1, both for hash `95c8649edfbd7d96`.
- Hash command: `tools/xtask/target/debug/xtask joins docs --hash anicraft AC116 docs/system/plan/work/P13-anicraft-gates`.
- Hash output: `95c8649edfbd7d96`.
- The Round 3 report points to the recorded witness file `~/.cache/p13c-1213/witness.txt`. Its SHA-256 is `0ac310cf06df895da8eb9c94eefe5cf7bb1f582cb1c540c1c455ce868c6ca6f2`, matching the report.

## Independent probe

I wrote a dependency-free Rust probe at `~/.cache/rb65-1213/src/main.rs` from the AC116 row before reading the P13c probe. It has no code comments or dependencies and includes its own SHA-256 implementation. The source SHA-256 is `2ac3decf5688038c39711c2f633c7806aa3d1f8fce241430569ed6b052f1e43c`.

Command:

```text
TMPDIR=/home/ash/.cache/rb65-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb65-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb65-1213/Cargo.toml
```

Output:

```text
boil R=10300 fps=24 frame=9 tick=264600000 step=3
fps_ratio=2997/100 ticks2=47087087 ticks5=117717718
fps_ratio=239001/1000 ticks2=5904578 ticks5=14761445
fps_ratio=191918/803 ticks2=5904572 ticks5=14761429
APNG ms starts=[0, 4, 8, 13, 17, 21, 25, 29, 33, 38, 42, 46, 50, 54, 59, 63, 67, 71, 75, 79, 84, 88, 92] delays=[4, 4, 5, 4, 4, 4, 4, 4, 5, 4, 4, 4, 4, 5, 4, 4, 4, 4, 4, 5, 4, 4] end=92ms first=4/1000s
cold position=(64.037517,60) bounds x=-40.000000..168.075034 y=11.121334..108.878666
cold position=(95.962483,60) bounds x=-8.075034..200.000000 y=11.121334..108.878666
cold position=(80,48.878666) bounds x=-24.037517..184.037517 y=0.000000..97.757332
cold position=(80,71.121334) bounds x=-24.037517..184.037517 y=22.242668..120.000000
D(1,0)=0x693e55887daa7308
D(2,0)=0xe9c202f9b3cb6b00
D(3,0)=0x3aac1d5c9619888b
D(4,0)=0x5e611b328923f5e4
draw 6479: k1=8 k2=14 k*=5 fps=22 tick=160363636 R=6700 step=1 amp=5.453993797 stream=0xbe1233f0 seed=0x6137c3e96be89f75 anchor0=(-16.165750504,14.908869743)
draw 19638: k1=12 k2=19 k*=9 fps=23 tick=276104348 R=12055 step=4 amp=5.127732277 stream=0x1fb03458 seed=0xd99c5cd105ef63a6 anchor0=(-16.306213379,15.364379883)
```

## Recomputed figures

- With `R = 10,300`, frame 9 at 24 fps has tick 264,600,000 and `floor(tick × R / 705,600,000,000) = 3`. This matches the row and the Round 3 report.
- The four fixed contours reach x = −40, x = 200, y = 0 and y = 120. Their printed extrema agree with the report's bounds.
- At 239.001 fps the ratio is 191918/803, so the native millisecond branch applies because its numerator exceeds 65,535. The first delay is 4/1000 s, matching RB34. Starts are 0 through 92 ms, with start(22) = 92 ms; all 22 per-frame delays are listed in the probe output.
- The row's placement seed formula yields D(1,0) through D(4,0) exactly as the P13c fixed probe prints, including D(3,0) = `0x3aac1d5c9619888b`.
- I independently recalculated draws 6479 and 19638 from the values in the P13c witness. Their baseline ticks, steps, amplitudes and stream seeds agree with that witness. The first draw also agrees with RB47's printed K₁, frame, tick, amplitude, rate, variation, seed and fps. The point output is within the row's 1e-3-unit tolerance. The report records all eight draw seeds; the full replay values are in its hash-identified witness file.

## Limits

This is an arithmetic and geometry recomputation only. I did not run AniCraft, its runner, rasterizer, exports or playback. I did not independently execute all eight full edit walks; the decision-changing draw check required two replays, and both matched.

Summary: one review file changed; zero mismatches found in the recomputed fixed figures or the two replayed draws. App and runner behavior remain unverified.

Verdict AC116: accept 95c8649edfbd7d96
