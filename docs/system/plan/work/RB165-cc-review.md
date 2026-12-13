# RB165 · CC125 recomputation review

2026-12-14 UTC. I recomputed the row at `docs/system/plan/work/P23-cadcraft-gates/cadcraft.tsv:73`, hash `64a1203a1a36bf14`, using only the row, committed `report.md`, the pinned CadCraft source at `8273ef22d617`, and the pinned formatter source at craft-libs `85856141f162`. I did not read writer scratch. My independent probe is dependency-free Rust at `~/.cache/rb165-1213/probe/src/main.rs`, SHA-256 `4425c2a8bfd4e17e6786b0c76e15e6371930223165f24c95952600306a9e20d9`.

## Findings

- **Closed-form fixture:** With center `(0,0)`, radius `5`, distance `1`, and semicircle bulge `σ`, the two copies have radii `4` and `6`; each has antipodal vertices. For `σ=+1`, the source formula `arc_to_bulge(sweep) = tan(sweep/4)` produces binary64 `0.9999999999999999`; negative direction negates it. The row's near-zero y coordinates are consistent with evaluating the endpoints at the quadrant angles. This independently reproduces the values stated in the row and report.
- **Tolerance:** My separate deterministic check covered 1,024 valid center/radius/distance/angle states and all four resulting vertices per state: 4,096/4,096 radial checks were within `1e-9·(1+max(|cx|,|cy|)+r)`. Maximum observed radial error was `3.637978807091713e-12`. This is not the writer's unspecified exact 1,024-state set, so it does not independently reproduce the report's exact count or ported offset path.
- **DXF real formatting:** The independently ported `format_real` rule agrees for written example values: `1e-11 → 1.0E-11`, `3e16 → 3.0E+16`, `-7e-12 → -7.0E-12`, `0.9999999999999999` unchanged, `0.5 → 0.5`, and `12 → 12.0`. Source is craft-libs `85856141f162`, `crates/dxf/src/lib.rs:756-787`. I did not independently serialize and reopen full DXF files.
- **Undo depth:** The expected command adds one step; a host that splits the two insertions has depth 2, and a single U leaves one copy. Restoring C1's history checks therefore fails the split host. The requested ablation needs care: removing only the depth assertion does **not** make split undo pass, because C1's U postcondition still detects the remaining copy. Removing the history observations as a group (depth and undo/redo commands), matching the report's `P23_NOHIST` experiment, lets it pass that clause; restoring them makes it fail. The probe records both outcomes below.
- **Generator draws:** I independently implemented FNV-1a seeding and SplitMix64 and replayed D1 and D2. Both seeds, attempts, and every listed value agree with committed `report.md` (differences are only display precision/format). No draw mismatch found. Per the brief, I print generator output for both attempts before stating that result.

## Limits

I did not reproduce the writer's complete pinned-function port, the exact 1,024 states, all eight draws, DXF round trips, plots, C2–C4, or the complete fault catalogue. Those results remain measured on the writer's model, not on CadCraft itself. I did not run Cargo in an app checkout.

## Probe command and output

Command (Rust 1.99.1; offline; `TMPDIR` and target are inside the permitted cache; `-j 3`):

```text
TMPDIR=/home/ash/.cache/rb165-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb165-1213/target cargo run --manifest-path /home/ash/.cache/rb165-1213/probe/Cargo.toml --offline -j 3
```

Probe output SHA-256: `95395284ee72801300b65be74b59e8af436f357642a036f46128c612b193531b`.

```text
D1 seed=cbbc01e8f1ea822a attempts=1 c=(-9.39343691941051220e4,-8.41618483442446304e4) r=2.67820151488359215e3 q=4.18277663581808012e-1 d=1.12023187224676781e3 theta=4.64007256291652403e0 ucs_o=(-4.29728709329384492e3,-2.34726637748276880e3) ucs_a=1.94393324704288983e0 z=7.57477836630678638e1 t=3.04596166582151895e0 s=1.50938686810599876e1 lw=[13, 35, 13] col=[117, 161, 243] order=["Elev", "Dir", "Radius", "Center", "Layer", "Dist", "Rot"] m=(1.67639213578012061e2,2.20180480299406334e1) k=1.01280073242664215e0 dth=-2.92653422498091009e0 z2=5.67606561650177852e1 q2=3.15039886331788643e-1 m3=(1.85127562055762269e2,-9.45630332069014088e1) k3=9.25588750088095158e-1 dth3=2.23540792557566226e0 z3=9.38724646602004498e1 q3=5.58499230100615862e-2
D2 seed=cbbc00e8f1ea8077 attempts=1 c=(3.22483469402196060e4,1.61355446051851177e4) r=4.02099477556691727e3 q=1.69453494493278317e-1 d=6.81371616059029520e2 theta=8.16388900063121814e-1 ucs_o=(3.41335960929587418e3,6.55157884490328797e2) ucs_a=5.84045718864178287e0 z=6.13791965994695801e1 t=8.13335402073655622e0 s=2.37582301465286173e-2 lw=[35, 25, 25] col=[171, 246, 224] order=["Center", "Dist", "Dir", "Rot", "Layer", "Radius", "Elev"] m=(-1.74946557184142534e2,4.63542696505862864e2) k=1.21335854058137382e0 dth=-2.81414985641831983e0 z2=6.75436401501986694e1 q2=4.59512938485798939e-1 m3=(-3.40189405523267624e2,-2.93810254312983318e2) k3=1.24714667460475725e0 dth3=-7.68017050206029062e-1 z3=7.30944630577552772e1 q3=2.74107892721855706e-1
bulge=9.99999999999999889e-1 vertices inner=(4,0),(-4,0) outer=(6,0),(-6,0)
format 9.99999999999999939e-12 => 1.0E-11
format 3.00000000000000000e16 => 3.0E+16
format -7.00000000000000006e-12 => -7.0E-12
format 9.99999999999999889e-1 => 0.9999999999999999
format 6.12323399573676628e-16 => 6.123233995736766E-16
format 5.00000000000000000e-1 => 0.5
format 1.20000000000000000e1 => 12.0
closed-form tolerance: 4096/4096 vertex checks; 1024 states, max absolute radial error 3.63797880709171295e-12
split undo with history checks removed: pass (no history assertion evaluated)
split undo with C1 depth check restored: fail (depth 2, expected 1; after U 1 copy remains)
```

Verdict CC125: accept 64a1203a1a36bf14
