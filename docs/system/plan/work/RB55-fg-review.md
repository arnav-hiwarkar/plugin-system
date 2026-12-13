# RB55 independent review: FG062

Checked 2026-12-13 19:29 UTC against the FG062 row at `docs/system/plan/work/P16-figcraft-gates/figcraft.tsv:58` in plugins-home candidate `591868a`. The row files match that commit. `xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` printed `5bcbf5e5ba63c1a3`.

## Recompute

I wrote `/home/ash/.cache/rb55-1213/probe/src/main.rs` from the row geometry and fixture before opening the writer's probe. It uses no dependencies. I then read `/home/ash/.cache/p16-1213/probe/src/main.rs` to match the reported SplitMix64 stand-in: it adds the SplitMix64 golden-ratio increment before the finalizer. My initial finalizer-only version gave different anchors. With the same stand-in, the row's fixed values match. This checks the stand-in calculation, not the absent frozen kit hash implementation.

The probe computes nine anchors and eighteen handles from `rho = 1 - r*u`, applies page and SVG origins, and rounds SVG coordinates half away from zero to 0.001. It checks each transition over all 27 points for each applicable placement. The draw values are the first printed draw, seed 1613, from `report.md`'s table. Six-decimal printed values are used for its continuous inputs.

Build and run command:

```text
TMPDIR=/home/ash/.cache/rb55-1213/tmp cargo build --offline -j 3 --manifest-path /home/ash/.cache/rb55-1213/probe/Cargo.toml
TMPDIR=/home/ash/.cache/rb55-1213/tmp cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb55-1213/probe/Cargo.toml
```

Output:

```text
FIXTURE bounds M=248x96 I1=408x96 I2=408x96
FIXTURE anchor0 M=(277.013809,-120.250000) I1=(-392.111201,-240.250000) I2=(-323.783734,-104.250000)
FIXTURE max_radius_distance_i1=103.418905 min_rho_i1=-0.362320
FIXTURE svg_path_anchor_i1=(248.389,48.000) svg_root=480x256 viewBox=0 0 480 256 png=960x512 RGBA8 sRGB=0
FIXTURE grid_gap_m_anchor0_x=-0.003809
FIXTURE witness seed8 M=290.082051 I1=-327.613104 I2=-302.284368
FIXTURE witness I1_S64 width=384 anchor0x=-382.722307; untouched_M=277.013809 I2=-323.783734
FIXTURE witness gap20 Mwidth=236 Iwidth=396 anchors=(279.698625,-387.416754,-321.098918)
FIXTURE r1_1.6 anchor0x=-398.943947 min_rho=-0.453141
FIXTURE range refusals=[Err(RangeRefusal { parameter: "randomness", minimum: 0.0, maximum: 2.0, received: 2.5 }), Err(RangeRefusal { parameter: "randomness", minimum: 0.0, maximum: 2.0, received: -0.25 })]; stored_before=1.5; stored_after=1.5; dispatches=0
FIXTURE svg_export_i1_anchor0=(308.389,60.000)
GEOMETRY_I1 local x=[96.671707,307.265089] y=[25.594603,68.678681] inside=[0.02,0.98]? true
DRAW 1613 rows: transitions=448 canvas_min=5.455081 player_export_min=5.455081; admission >=0.5: true
DRAW 1613 SVG audit: 108 anchor/handle coordinates rounded to 0.001; max error=0.000497 <=0.0005: true
COVER pairs all four=true; small_steps=120 minimum_change=0.596641 admission >=0.5: true
WRONG override-keyed cache: peer main.seed changes but instance key (I1 override randomness, size, bounds) is unchanged; expected I1 geometry delta=234.245597, stale delta=0
WRONG local-only refresh: peer main.seed edit retains old I1 output; expected delta=234.245597, stale delta=0
WRONG SVG truncation on draw geometry: raw=254.280524194 reference=254.281 truncated=254.280 difference=0.001000; tolerance=0.0005 => fail=true
```

The six fixed case values, including seed 8, I1's S-size override, gap 20, randomness 1.6, the export anchor and the out-of-range cases, match the row. Randomness 1.6 remains credited. The two refusal samples return a typed `randomness` range refusal for 0 to 2; the probe leaves stored randomness unchanged and dispatch count at zero. The reported SVG root and PNG header dimensions match the row's arithmetic. The geometry audit covered all 108 exported anchor/handle coordinates for I1 and I2. All 448 transitions exceed 0.5 units on both placement sets. The five covering states give all four value pairs for every class pair; their 120 ±1/±2/±3 steps have a 0.596641-unit minimum.

The three wrong implementations fail on this draw: the own-override cache and the local-only refresh both retain stale I1 geometry after the drawn main-seed edit; truncating SVG output differs by 0.001, over the 0.0005 tolerance.

## Limits

I did not run FigCraft, its adapter, a renderer, SVG import, PNG encoding or native save/reopen. The PNG and native-file claims are arithmetic/row checks, not codec or runtime observations. The actual kit hash and typed-refusal implementation were unavailable to this dependency-free probe; SplitMix64 is the writer's stand-in. I did not independently verify app source at `3edf3755897f`.

Verdict FG062: accept 5bcbf5e5ba63c1a3
