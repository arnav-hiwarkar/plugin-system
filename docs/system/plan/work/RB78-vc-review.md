# RB78 · VectorCraft VC010 round 5

**Question.** Does the current row catch the RB56 interpolation guest and its two companion faults at the three new offset plates, keep the 8.5 pt SVG witness, and reproduce the fixed anchor controls and held walks?

**Measured, 13 December 2026 UTC.** From `plugins-home`, `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` printed `acba408cb638692a`, matching `gates-vectorcraft.tsv:2`. The candidate is `vectorcraft.tsv:11`. I read `RULES.md`, the row, the round 5 report and RB56/RB57 before assessing the result. My standalone probe was written from the row and run before opening the P10e cache.

## Independent plate probe

The row's case 7 defines six fixed offset plates, including d = 3.25, 7 and 8.5 pt. At those three inputs, the half-distance fault subtracts half the distance to the nearest endpoint of (3,3.5), (6,8) or (8,9) pt. That gives radii 3.125, 6.500 and 8.250 pt. The row's corresponding inner witnesses are q = 3.20, 6.90 and 8.40 pt. Each correct disk contains its witness; each faulty disk leaves it out. The errors are 0.125, 0.500 and 0.250 pt, all greater than both 0.001 pt and 0.001751 pt.

I also projected the centers, boundaries and witnesses through T(x,y) = (x+64,y+64), rounded each coordinate to three decimals and mapped back. The tested axial radii remain 3.250, 7.000 and 8.500 pt; the inside and outside witnesses retain their required membership. At d = 8.5 pt, the reference east boundary at x = 48.50 pt is filled, and x = 48.40 pt is filled before and after the SVG projection. The RB56 radius of 8.25 pt leaves x = 48.40 pt empty. The 0.25 pt discrepancy is larger than both stated tolerances.

Probe source: `/home/ash/.cache/rb78-1213/src/main.rs`.

Command:

```text
CARGO_TARGET_DIR=/home/ash/.cache/rb78-1213/target TMPDIR=/home/ash/.cache/rb78-1213/tmp cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb78-1213/Cargo.toml
```

Output:

```text
plate d q fault_radius inner_ref inner_fault outer_ref svg_radius svg_inner svg_outer ref_error svg_error fault_error
3.25 3.20 3.125 true false true 3.250 true true 0.000000 0.000000 0.125
7.00 6.90 6.500 true false true 7.000 true true 0.000000 0.000000 0.500
8.50 8.40 8.250 true false true 8.500 true true 0.000000 0.000000 0.250
case7 d=8.50 east=48.50 boundary_filled=true witness=48.40 reference_filled=true svg_z=40.000 svg_boundary=48.500 svg_radius=8.500 svg_witness=48.400 svg_filled=true fault_radius=8.25 fault_witness_filled=false fault_error=0.25
all_three_plate_reference_checks_pass=true
all_three_half_distance_faults_fail=true
case7_correct_svg_counterexample_passes=true
falsifiable_gate=true
```

This is a dependency-free arithmetic and coordinate-projection probe for the S3 disk witnesses. It does not model the full F0 path or app writer/importer.

## Recorded controls and draws

The report prints an exact recorded value list and a full replay trace. I ran its prescribed replay command from `~/.cache/p10e-1213`:

```text
./target/release/vc010-round5 replay replay-trace.tsv recorded-values.tsv
```

It completed with `FINAL 8 admitted`. Draw 1 (attempt 2) reproduced d values 4.8177, 3.8722, 3.7679 and 5.3578 pt, z = (36.03,145.75) pt, and S2 witness (152.22,50.29) pt. Draw 2 (attempt 3) reproduced d values 4.0471, 4.1129, 5.9224 and 4.9775 pt, z = (31.43,156.52) pt, and S2 witness (147.47,43.91) pt. The full replay reports 46 states, 92 one-edit edges, 325 ordered-prefix edges and six Undo checks for each draw. The weakest reported strongest flip among the eight is 0.040309 pt, above the 0.002021 pt admission threshold. This command replays the P10e probe's trace; it is not a second implementation of the held-walk evaluator.

I also ran `./target/release/vc010-round5 reference`. Its output contains the six signed anchor moves for each of the six prescribed prestates: 36 transitions with both left and right dense rows. The listed reference margins are positive; the smallest is 0.002669253 pt. The output reports the fixed range plates at 3.00, 3.25, 6.00, 7.00, 8.50 and 9.00 pt, and the four signed coordinate plates at d = 3.7 pt. Those plate and transition figures agree with the row and round 5 report. This broader reference command is also the P10e executable, so I treat it as replay evidence, not independent recomputation. The separate plate probe above is my independent check of the new counterexample.

## Scope and remaining limits

The case 7 faults are observable on the stated samples. This does not justify a continuous [3,9] pt guarantee: a different fault confined to an unsampled offset or coordinate remains uncredited, as the row states.

The relevant X67 obligations are present:

- (10) The four-bit covering prestates and signed anchor moves form the six-by-six set of 36 controls. Both incident S1 segments get dense rows.
- (11) Offset plates exercise the stated finite endpoints, including 3 and 9 pt; signed x/y coordinate plates exercise the declared coordinate limits. Values outside the held draw support are fixed controls admitted by the effect.
- (12) The row draws an edit order, redraws all values on failed admission, excludes fill rule as the last edit, and tests Undo, a distinct third value and the reverse return.
- (13) Case 8 compares transformed writer coordinates, three-decimal output, reader f32 conversion and post-storage witnesses through native reopen and SVG reimport.

The MX1 check in the round 5 report covers the listed 19 failure classes. I found no additional missing class that contradicts this row. The row and probe remain paper/reference-model evidence: no VectorCraft session, guest dispatch, real warm cache, native artifact, SVG file or live custody observer ran in this review. The report itself marks those live observations as proof owed.

No sampled case 7 wrong implementation passes, the 8.5 pt SVG hard counterexample passes, and the recorded seed is feasible under the replay described above. The stronger live host claims remain unverified.

Verdict VC010: accept acba408cb638692a
