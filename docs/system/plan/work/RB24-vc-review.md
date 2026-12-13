# RB24 · VC010 round 2 review

Date: 2026-12-13. Scope: row `VC010` at `docs/system/plan/work/P10-vectorcraft-gates/vectorcraft.tsv:11`, hash `b25dceb52a0d30ce`. Hash recomputed with `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates`.

## Result

Reject. The fill-rule discriminator is live, and the probe confirms the four draw 1 zero-length-subpath checks, the S2 mitre excess and the 0.005 rounding failure. The report's per-subpath margin does not match its own definition. The row also does not encode the fixed geometric witnesses required by the X66/X67 status rule. I did not independently recompute the complete admission grid or prove the eight-draw seed feasible.

## Independent probe

I wrote `/home/ash/.cache/rb24-1213/src/main.rs` from the row before reading the P10b report. It is dependency-free Rust with no comments. Command, run under the scratch directory:

```sh
cargo run --manifest-path /home/ash/.cache/rb24-1213/Cargo.toml --offline -j 3
cargo run --manifest-path /home/ash/.cache/rb24-1213/Cargo.toml --offline -j 3 -- --mutant-round005
```

The first command exits 0. The mutation command exits 1 as required.

```text
draw1 star center winding=2 even-odd-filled=false nonzero-filled=true boundary-distance=9.459010 pt
draw1 S4 center reference D=10.540000 pt; per-subpath-union D=0.000000 pt
per-subpath-union reference-only separation=|10.54 - 4.8177| = 5.722300 pt
per-subpath-union table margin under stated min(reference, wrong) definition=min(5.722300, 4.817700) = 4.817700 pt
rounded-offset falsifier: eps=0.001 pt
drawn offset 1 d=4.8177 pt: reference boundary radius from z=4.8177 pt, z-minus witness D=4.7177 pt inside=true, z-plus witness D=4.9177 pt inside=false, applied=4.8177 pt, boundary error=0.000000 pt
drawn offset 2 d=3.8722 pt: reference boundary radius from z=3.8722 pt, z-minus witness D=3.7722 pt inside=true, z-plus witness D=3.9722 pt inside=false, applied=3.8722 pt, boundary error=0.000000 pt
drawn offset 3 d=3.7679 pt: reference boundary radius from z=3.7679 pt, z-minus witness D=3.6679 pt inside=true, z-plus witness D=3.8679 pt inside=false, applied=3.7679 pt, boundary error=0.000000 pt
drawn offset 4 d=5.3578 pt: reference boundary radius from z=5.3578 pt, z-minus witness D=5.2578 pt inside=true, z-plus witness D=5.4578 pt inside=false, applied=5.3578 pt, boundary error=0.000000 pt
S2 P0 tangent turn=0.720759590 rad, mitre excess formula=d*(sec(turn/2)-1)=0.330719 pt
admission threshold=2*eps+0.000021 pt flattening allowance=0.002021 pt
weakest admission flip across all reachable transitions: not recomputed by this probe
```

The mutation run changes the four `applied` values to `4.8200`, `3.8700`, `3.7700`, and `5.3600` pt. Their boundary errors are `0.002300`, `0.002200`, `0.002100`, and `0.002200` pt, each above `eps = 0.001 pt`; it exits 1. The row's no-rounding values have zero error in this analytic zero-length-subpath check.

The draw 1 star-centre test is nonvacuous: at `(66.47,59.36)`, winding is 2, so nonzero fills it and even-odd leaves it empty. The even-odd reference has `D = 9.459010 pt` there; nonzero has `D = 0`. The row's fill-rule distinction is therefore observable at the reported witness.

The probe uses the report's draw 1 numeric witness after first writing and running its F0 probe. It independently checks the listed star winding and distance, analytic circle distances, the S2 tangent/miter formula, and the quantization mutation. It does not implement the flattened compound-path oracle or enumerate the 120 walk orders.

## Findings

1. **The per-subpath margin is inconsistent with the report's stated definition.** P10b says the margin is “the smaller distance of reference and wrong value from d” at `report.md:56–60`. For the S4-centre witness, the reference is `10.540000`, the wrong union result is `0`, and `d = 4.8177`. The two distances from `d` are `5.722300` and `4.817700` pt, so the defined margin is `4.817700` pt, not the reported `5.722300` pt. `5.722300` is the correct-reference separation only. This exceeds the `1e-6 pt` mismatch threshold.

2. **The X66 fixed-witness obligations are not executable from this row.** The X67 status rule in `docs/system/plan/joins/README.md:41` says the walk also carries fixed witnesses, including isolated small geometric steps of every size in both directions and a reverse-order return pass. VC010 gives two random move vectors and one move plus an Undo/alternate value; it gives no fixed step sizes/directions and no reverse-order return pass. A runner cannot infer those test values from the row, and the row itself is normative for this converted row. Thus the row does not implement all required X66/X67 checks as written.

3. **Admission and seed feasibility remain unverified here.** The probe prints the row's threshold calculation (`0.002021 pt`) but does not independently derive the weakest transition flip. P10b reports `0.524762 pt` as the weakest one-edit transition in `report.md:74–82`; I cannot confirm it from the independent probe. The report says eight draws were admitted from nine attempts at seed `0x12130b10` (`report.md:84–88`), but I did not independently run the admission algorithm against those complete draws. Treat both figures and the seed-feasibility claim as unverified by this review.

## Other executability checks

- The row supplies d, d′, d″, d‴, shape coordinates, walk inputs, edit order, a 0.25 pt oracle grid, and the F∪G distance convention. The S2 implied closing chord belongs to the fill area but is not a drawn segment; this is consistent with the stated SVG fill model.
- The per-subpath-union counterexample at the S4 centre is decisive: correct `D = 10.54 pt`, per-subpath union `D = 0`, and the centre is outside the reference dilation at `d = 4.8177 pt`.
- The report's mitre excess `0.330719 pt` reproduces from the S2 incoming and outgoing tangents. The excess beyond `eps` is `0.329719 pt`, also matching the report.
- The requested rounded-offset discriminator passes: the row value meets the analytic boundary check; rounding d to 0.005 gives `4.8200 pt` and a `0.002300 pt` boundary error, which exceeds tolerance.
- The report's admission threshold includes a `0.000021 pt` flattening allowance. The row specifies flattening the input at `1e-6 pt` but does not explain that additional allowance. I did not assess whether that allowance follows from the runner's numeric implementation.

## Evidence limits

No app, guest, save, SVG decoder, receipt chain, or eight-draw runner was executed. The probe only checks reference arithmetic and the rounding mutation for the named draw 1 values. The X67 fixed-witness omission and margin arithmetic mismatch are findings against the written proposal; all app-level behavior remains paper.

Verdict VC010: reject b25dceb52a0d30ce
