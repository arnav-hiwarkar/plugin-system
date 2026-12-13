# RB20 · VC010 independent oracle and seed review

**Input order:** I read the VC010 row first, wrote and ran the independent Rust probe under `~/.cache/rb20-1213/`, then opened `report.md`. The row hash reproduced as `72f271a0eabf618f` with the specified `xtask joins docs --hash` command.

## Probe

The probe flattens the fixture cubics densely, computes nonzero/even-odd winding with open subpaths closed for fill, and computes `D` as zero inside fill or distance to the drawn segments (including the zero-length point) outside. This follows the row's inline model. The six F0 results match the row: nonzero fills the star center; even-odd empties it; both rules classify the two z probes on opposite sides of 3.7 pt; the ring center and open-fill witness are inside; and the beak has D = 3.33 pt. Flipping the fill rule changes the star-center result, so the falsifiable test fails on the wrong rule.

Command:

```text
rustc --edition=2021 -C opt-level=2 -o /home/ash/.cache/rb20-1213/probe /home/ash/.cache/rb20-1213/probe.rs && /home/ash/.cache/rb20-1213/probe
```

Output (F0 witnesses and H0 measurements):

```text
F0 fill=nonzero:
star centre: inside=true D=0.000000000000
z minus: inside=false D=3.600000000000
z plus: inside=false D=3.800000000000
S4 centre: inside=true D=0.000000000000
S2 witness: inside=true D=0.000000000000
beak: inside=false D=3.330000000000
F0 fill=evenodd:
star centre: inside=false D=10.815594803123
z minus: inside=false D=3.600000000000
z plus: inside=false D=3.800000000000
S4 centre: inside=true D=0.000000000000
S2 witness: inside=true D=0.000000000000
beak: inside=false D=3.330000000000
H0: P3=(174.49000,41.97000) tip=(148.392500,85.692500) beak=(148.548769,89.615819)
H0 fill=nonzero:
star centre: inside=true D=0.000000
z: inside=false D=0.000000
ring centre: inside=true D=0.000000
open-fill witness: inside=true D=0.000000
beak: inside=false D=3.926430
H0 fill=evenodd:
star centre: inside=false D=11.269850
z: inside=false D=0.000000
ring centre: inside=true D=0.000000
open-fill witness: inside=true D=0.000000
beak: inside=false D=3.926430
wrong geometry distances: dropped z=62.2471; dropped ring centre=63.0994; open curve witness=15.6648
minimum vertex gap=36.53086; required=10.72540
d rounding to .005: 0.0023; to .01: 0.0027
```

## H0 margins

H0 is feasible under both rules: the generated P3 and beak match the report; the star center, z, ring center, open-fill witness and beak have the required classifications; the nearest-subpath gap is 36.53086 pt against 10.72540 pt required. Rounding d to 0.005 or 0.01 misses the 4.3627 pt boundary by 0.0023 or 0.0027 pt, respectively, both beyond the 0.001 pt epsilon.

The named wrong implementations fail with these measured margins from the required offset boundary: wrong fill rule at the H0 star center, 11.269850 − 4.3627 = **6.907150 pt**; dropped zero-length subpath, 62.2471 − 4.3627 = **57.8844 pt**; lost ring, 63.0994 − 4.3627 = **58.7367 pt**; open subpath not filled, 15.6648 − 4.3627 = **11.3021 pt**; rounded d, **0.0023 / 0.0027 pt**. The report's normal-offset cusp failure is 41.2448 − 4.3627 = **36.8821 pt**. Native Offset Path also fails the same dropped-z and open-fill checks and, on even-odd B, the star-center check.

One report number does not reproduce at the required 1e-6 pt precision: the report gives **15.6653 pt** for the open-curve-only wrong result at witness `(148.148,49.156)`, while this probe gives **15.6648 pt** from the displayed coordinates and H0. The difference is 0.0005 pt. The report prints that witness to only 0.001 pt, so its extra precision cannot be independently checked from the displayed seed data. The result remains a clear failure either way.

## Executability and verdict

The row defines the geometric oracle sufficiently for this fixed F0 calculation, including its explicit convention that the zero-length subpath contributes its point to G. Thus its model produces a disk around z even though the fixture says no stroke; this is the row's stated mathematical rule. The row does not provide a seed value, PRNG, or mapping from a recorded seed to draws. Nor does it state the 0.25 pt grid's origin. Those omissions prevent replaying the held seeded walk exactly as written. The open stroke/no-fill styling case is not in F0 (which explicitly has no stroke); the generic F/G formula treats G as centerlines and excludes stroke width, so it should not be described as general SVG painted-area semantics.

The printed H0 is a feasible witness, and no listed wrong implementation passes the named discriminators. I reject because the held seeded procedure is not replayable from the row, and the report's displayed H0 data do not reproduce one margin within 1e-6 pt.

Verdict VC010: reject 72f271a0eabf618f
