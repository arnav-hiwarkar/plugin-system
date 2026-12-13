# RB82 · AC116 round 4 recomputation

Reviewer: RB82 (independent recomputation). Date: 13 December 2026, UTC. Scope: the proposed AC116 row at `docs/system/plan/work/P13-anicraft-gates/anicraft.tsv:65` and round 4 `report.md`. The `xtask joins docs --hash anicraft AC116 docs/system/plan/work/P13-anicraft-gates` command printed `6c934b1a9966d89c`.

## Recomputed checks

- **Half-tick witness.** At the pinned AniCraft revision `3466648aa806`, `crates/engine/src/anim.rs:77–88` takes the stored f32 rate, converts it to f64, then rationalizes it. `40.96f32` has bits `0x4223d70a` and exact value `40.95999908447265625`; direct division using that stored binary32 value gives `17,226,562.885043684` ticks/frame, so that path has no exact half-tick. The pinned conversion returns `1024/25`, which gives exactly `17,226,562.5` ticks/frame. Thus the row's tie is exact in the pinned rational rate, not in direct binary32 arithmetic. Half-even rounds frame 5 down to `86,132,812` and frame 15 up to `258,398,438`. With `R=8,192`, flooring after those rounded ticks gives steps 0 and 3; taking the step from exact time gives 1 at frame 5. The row's geometry deltas also reproduce: maximum x-axis differences are 9.095582 units at frame 5 (amplitude 16/3) and 13.342139 at frame 15 (amplitude 7), matching 9.0956 and 13.3421. The report labels these as geometry errors, not as norms.
- **Placement seeds.** The dependency-free SHA-256 implementation reproduces the row's byte formula: `D(3,0)=0x3aac1d5c9619888b` and `D(3,1)=0x144b15a70c4c7200`. The row ties derivation to the persistent placement ID, which persistence identity rules say survives moves and reorder and is restored by history (`docs/system/persistence.md:62–70`). The two-placement reorder and reopen check distinguishes those IDs from current stack position. The ordinary ID allocation and reorder are proposed adapter seams, so this is a feasible paper contract, not a claim that the pinned app implements it.
- **Grid plate.** The row's coordinates produce 450 anchors: `(-36 + 8i, 4 + 8j)` for `i=0..29`, `j=0..14`, ending at `(196,116)`. Their pitch is exactly the window width and height, with one center in every half-open 8-unit window in the credited `x=[-40,200]`, `y=[0,120]` region. The conditioned cell `[-32,-24) × [0,8)` contains a plate anchor.
- **Two printed draws.** Replaying the first two `witness.txt` draws from their printed placement seed, variation, rate and fps reproduces stream seeds `0xbe1233f0` and `0x1fb03458`, every printed tick and every boil step. The row's rates are `6700/1000` at 22 fps for draw 6479 and `12055/1000` at 23 fps for draw 19638. The assertions in the probe fail if any printed tick, step or stream seed differs.
- **APNG checks.** The planned assertions are tied to consumed bytes: AniCraft's `plays` maps an absent or true `loop` to 0, false to 1, and a numeric input to that count (`crates/engine/src/anim.rs:328–339`); the pinned writer stores `plays` in `acTL` and emits the first frame's data as `IDAT` (`plugins-craft-libs` `75cec4842c5d`, `crates/image-codecs/src/apng.rs:81–94`). The row separately reads `num_plays`, decodes the default IDAT, and imports the exported PNG through AniCraft's static image path. This closes both altered loop count and wrong-poster implementations at the paper level. No app export/import was run here.

## Probe

The probe is standalone Rust with no dependencies or code comments. Its source, manifest, build target and temp directory are under `~/.cache/rb82-1213/`.

Command:

```sh
CARGO_TARGET_DIR=/home/ash/.cache/rb82-1213/target TMPDIR=/home/ash/.cache/rb82-1213/tmp cargo run --manifest-path /home/ash/.cache/rb82-1213/Cargo.toml --offline -j 3
```

Output:

```text
tick values frames [4,5,6,14,15,16]: [68906250, 86132812, 103359375, 241171875, 258398438, 275625000]; row: [68906250, 86132812, 103359375, 241171875, 258398438, 275625000]
40.96 binary32 rate bits 4223d70a, period 17226562.885043684; f32-multiply ticks 5=86132808.000000000 15=258398432.000000000
40.96 binary64 period 17226562.500000000000; f64 ticks 5=86132812.500000000000 15=258398437.500000000000; exact rational period 35280000000/1024 = 17226562.5
step frame 4: exact=578027520000000/722534400000000 floor 0; rounded-tick floor 0
step frame 5: exact=722534400000000/722534400000000 floor 1; rounded-tick floor 0
step frame 6: exact=867041280000000/722534400000000 floor 1; rounded-tick floor 1
step frame 14: exact=2023096320000000/722534400000000 floor 2; rounded-tick floor 2
step frame 15: exact=2167603200000000/722534400000000 floor 3; rounded-tick floor 3
step frame 16: exact=2312110080000000/722534400000000 floor 3; rounded-tick floor 3
D(3,0)=0x3aac1d5c9619888b; D(3,1)=0x144b15a70c4c7200
grid anchors=450; windows=30x15; first=(-36,4), last=(196,116)
oracle h(3,0)=0.726508737
step 0 vs 1 amp 5.333333: max norm 11.009706 at 42, max x 9.095582 at 6, max y 8.302233 at 39
step 2 vs 3 amp 7.000000: max norm 13.389463 at 23, max x 13.342139 at 23, max y 12.185680 at 48
tie max x-axis displacement frame 5=9.095582 row=9.0956; frame 15=13.342139 row=13.3421
draw seed 0x6137c3e96be89f75: fps 22 ratio 22/1, stream 0xbe1233f0, ticks [0, 32072727, 64145455, 96218182, 128290909, 160363636, 192436364, 224509091, 256581818, 288654545, 320727273, 352800000, 384872727, 416945455, 449018182, 481090909, 513163636, 545236364], steps [0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5]
draw seed 0xd99c5cd105ef63a6: fps 23 ratio 23/1, stream 0x1fb03458, ticks [0, 30678261, 61356522, 92034783, 122713043, 153391304, 184069565, 214747826, 245426087, 276104348, 306782609, 337460870, 368139130, 398817391, 429495652, 460173913, 490852174, 521530435, 552208696, 582886957, 613565217, 644243478, 674921739], steps [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 11, 11]
pinned fps_ratio(40.96f32)=1024/25; binary32 source value 40.95999908447265625
fixed row checks completed
```

## Limits

This recomputation checks the paper's arithmetic and source-linked file assertions. It did not run AniCraft, the adapter, the plugin, an APNG export/import, the render runner or a rasterizer. The report also records the pixel near-tolerance case and producer-plane comparison as uncredited until their observables/runs exist. I found no passing wrong implementation among the cases in this brief, and the persistent-ID derivation has a concrete reproducible witness.

Verdict AC116: accept 6c934b1a9966d89c
