# RB47 independent review: AC116 round 2

Date: 2026-12-13 UTC (`date -u`).

## Inputs checked

- Candidate row: `docs/system/plan/work/P13-anicraft-gates/anicraft.tsv`, AC116.
- Candidate gates name AG1/AC-T1 and AG2/AC-T1 and this review.
- `tools/xtask/target/debug/xtask joins docs --hash anicraft AC116 docs/system/plan/work/P13-anicraft-gates` printed `45e44b06e97b4c23`.
- Tick ratio implementation: plugins-anicraft commit `3466648aa806`, `crates/engine/src/anim.rs:75-88` (`fps_ratio`).
- Seed recipe: `docs/system/compute.md:1480-1486`; AC116 further specifies the wire tuple, stream ID, axis inputs, and top-24-bit conversion.

## Independent probe

I wrote a dependency-free Rust probe at `~/.cache/rb47-1213/src/main.rs` from the AC116 row text before opening the writer's probe. It includes its own SHA-256 implementation, verifies the standard `abc` vector, applies the row's `mix32` recipe, computes half-even ticks from the row's rational fps values, checks every single-bit seed mutation at case 1's frame and anchor, and checks the covering states against the baseline. No comments are present in the Rust source.

Command:

```text
TMPDIR=/home/ash/.cache/rb47-1213/tmp cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb47-1213/Cargo.toml
```

Output:

```text
Compiling rb47_probe v0.1.0 (/home/ash/.cache/rb47-1213)
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.30s
Running `/home/ash/.cache/rb47-1213/target/debug/rb47_probe`
ticks 29.97: frame2=47087087 frame5=117717718
ticks 23.976: frame2=58858859 frame5=147147147
ticks 59.94: frame2=23543544 frame5=58858859
fixed case1: stream=0x8d75dfdf anchor0=(-10.161048,6.782328) offset=(2.762986,-4.339006)
fixed case1 anchor18 y offset=-0.001564980
seed flips changing anchor0 output: 64/64
draw 6479: stream=0xbe1233f0 frame=5 tick=160363636 amp=5.453993625 step=1 oracle=(-16.165751539,14.908869739) stored=(-16.165752411,14.908869743) max_error=0.000000872
covering states: 5 plus baseline; geometry steps: 5 states x 24 = 120; class pairs checked: 36, each has 4/4 value pairs
```

The fixed case 1 point and small offset are within the row's 1e-3-unit tolerance. The printed draw 6479 inputs give K1=8, playhead frame 5, a0=8.175198, a1=3.821271, rate=6700 thousandths/s, variation=402, placement seed `0x6137c3e96be89f75`, and 22 fps. The row does not print an expected anchor coordinate for this draw; the probe computes the oracle point from those values and verifies the f32 stored point differs by 0.000000872 units, within tolerance.

The 29.97 frame 2 and 5 ticks match the row exactly. The other fixed fractional rates use frame 2 and frame 5 from the same exact rational rounding rule. All seed-bit flips changed the checked output. All 36 class pairs covered each of the four value pairs when the five states are combined with baseline. The five states account for 120 geometry steps.

## Writer comparison

After completing the independent probe, I ran the writer's `~/.cache/p13b-1213/target/release/p13bprobe fixed`. Its case 1 output is `(-10.161047,6.782328)` and its anchor 18 offset is `-0.001565`. My x result is `-10.161048`, a 0.000001-unit difference because my row-only calculation starts from the row's six-decimal P coordinate; both are within tolerance. Tick values and seed stream match. The writer also prints the 23.976 and 59.94 rational tick lists, consistent with my frame 2 and 5 results.

## Limits

This probe checks the requested arithmetic, hash admission, fixed references, and covering array from the row. It does not run AniCraft sinks, exports, playback, or persistence. The one-draw coordinate is independently derived because the report/witness prints its draw inputs but not that anchor's expected output coordinate.

Verdict AC116: accept 45e44b06e97b4c23
