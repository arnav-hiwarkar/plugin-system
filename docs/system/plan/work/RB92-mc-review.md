# RB92 · MN112 round 4 recomputation

14 December 2026, 20:35 UTC (`date -u`). I read `RULES.md`, `AGENTS.md`, and the MN112 row before the round 4 report. The row hash from `xtask joins docs --hash materialcraft MN112 docs/system/plan/work/P12-materialcraft-gates` is `ce17b55c2be46448`.

## Recomputed figures

- **Case 7, both ports.** `f32(0.25027)` and `f32(0.25032)` both produce key 501 under f32 division by `0.0005` and ties-to-even. With the other weight at `0.75`, the change on the differing quadrants is `7.492353086619383e-5`. The same calculation applies when varying B and holding A at `0.75`. The sequence also has the stated words: `0.2503` is `0x3e802752`, followed by `0x3e802753` and `0x3e802754`. The one-slot collisions reproduce for a `0.001` nearest-even key (250, 250), binary16 (`0x3401`, `0x3401`) and bfloat16 (`0x3e80`, `0x3e80`).
- **Case 6, signed edge plates.** The four-plate edge and corner counts from the row match the report at 64, 128 and 256 px. The paired per-plate zero-substitution count is 819,200 across the four extents and two routes. For each sign, both the N value and the computed D plate value stay strictly inside the stated `1e-5` to `2e-5` band. I independently recomputed the reported draw-7 phase witness: state `0101011`, preview 128 px, `+1 px` gives a minimum D gap of `6.387047202672e-5`.
- **Case 9, positive totals.** Rebuilding the deduplicated pair set from the row gives 6,426 pairs. Exactly 2,187 have totals below `0.125`; the least total is the least positive binary32 value, `2^-149`. With both weights and inputs equal to that value and `0.25`, respectively, the CPU f64 share is `0.5` and the device-style mix returns exactly `0.25`. The zero-total case is separate.
- **Case 10, resolution.** Using the row's triangle function, pixel-centre coordinates, both input orders, nearest and bilinear upscaling, all four downscale phases, and box downscaling, the minimum D gaps reproduce: `2.9296875e-3` for preview 128→64 and `7.32421875e-4` for bake 256→128. N's corresponding minima are larger, as the report says.
- **Printed draws 1 and 2.** I used each printed draw's first A weight and B weight as f32, checked their words, and independently calculated the normalized reference for A=0 and B=1. Draw 1 gives `0.272523136699` in f64 and `0.272523135` for the f32 device-style mix; draw 2 gives `0.565267798948` and `0.565267801`. Both agree within the row tolerance.

## Probe

The dependency-free probe is `/home/ash/.cache/rb92-1213/src/main.rs`; it has no code comments. I ran:

```text
cd /home/ash/.cache/rb92-1213
TMPDIR=/home/ash/.cache/rb92-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb92-1213/target cargo run -j 3 --offline
```

Output:

```text
weight pair: 0.25027 0.25032; key=501,501; opposite quadrant delta=7.492353086619383e-5
port B pair: 0.25027 0.25032; key=501,501
one-slot collision keys: 0.001 nearest-even 250 250; f16 3401 3401; bf16 3e80 3e80
printed draw 1: seed=1d3c9ad694ca0000 candidates=19644 wA0=3f5b9c73 wB=3ea489f4 reference=0.272523136699 device=0.272523135
printed draw 2: seed=abb7307b4f5bfb2f candidates=5214 wA0=3ec384c2 wB=3efe39ef reference=0.565267798948 device=0.565267801
case6 sign=+1.499999962e-5: N=+1.499999962e-5, D plate=+1.499056816e-5 input=-1.666466743e-1, both in band=true
case6 sign=-1.499999962e-5: N=-1.499999962e-5, D plate=-1.500546932e-5 input=-1.666866690e-1, both in band=true
smallest positive pair bits=00000001,00000001; mixed=0.250000000 bits=3e800000
64-grid pairs=4224; total below 0.125=35; min positive total=0.015625
logical edge sites side=64: sides x4 plates=122880, corners x4 plates=83424, single sites x4 plates=16384
logical edge sites side=128: sides x4 plates=505856, corners x4 plates=341488, single sites x4 plates=65536
logical edge sites side=256: sides x4 plates=2056192, corners x4 plates=1381888, single sites x4 plates=262144
near-tolerance zero substitutions x4 plates and two routes across 64,128,128,256=819200
resolution 64->128: N orderAB/orderBA 1.171875000000e-2/1.953125000000e-2; D 8.789062500000e-3/1.464843750000e-2
resolution 128->64: N orderAB/orderBA 3.906250000000e-3/4.296875000000e-2; D 2.929687500000e-3/3.222656250000e-2
resolution 128->256: N orderAB/orderBA 2.929687500000e-3/4.882812500000e-3; D 2.197265625000e-3/3.662109375000e-3
resolution 256->128: N orderAB/orderBA 9.765625000000e-4/6.835937500000e-3; D 7.324218750000e-4/5.126953125000e-3
full positive pair set=6426 below .125=2187; min-total=1.401298464325e-45
case7 f32 0.25027 bits=3e802364 key=501
case7 f32 0.25032 bits=3e8029f1 key=501
case7 f32 0.25025 bits=3e8020c5 key=500
case7 f32 0.2503 bits=3e802752 key=501
case7 f32 0.25030002 bits=3e802753 key=501
case7 f32 0.25030005 bits=3e802754 key=501
case7 f32 0.25125 bits=3e80a3d7 key=502
printed draw 7, state 0101011, preview S=128 step +1 px: min N gap=9.851838449537e-5; min D gap=6.387047202672e-5
```

## Limits

I did not independently regenerate the report's draw search or replay all eight complete walks. The two sampled draws were read from the printed tuples. I did not run a live MaterialCraft cook, guest, GPU route, cache, EXR writer/reader, or runner. The row/report themselves state these remain unverified. The edge counts above check the logical coordinate enumeration and plate values, not physical GPU scheduling; the row makes no claim for a scheduling grid the runner cannot force.

No checked figure mismatches the row or report, and the least-positive-weight seed is feasible through the stated f64 CPU share followed by device arithmetic.

Verdict MN112: accept ce17b55c2be46448
