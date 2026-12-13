**Lead amendment (17:42 UTC).** The seams column states what the product needs, not what a test covers. Converting a row changes only its acceptance and status. So the lead restored VC-09 (PDF export) and VC-11 (raster effects at document resolution) to VC010's seams. The new hash is `72f271a0eabf618f`, and the manifest is updated. With the manifest copied beside the joins copy, `joins docs` on a scratch copy now reproduces the baseline report exactly. Without that manifest, a converted row fails validation.

# P10 · VC-R1 on VC010 (VectorCraft live offset)

**Answer.** Yes, the X66 template carries over to exact geometry. Pixel tolerances become a two-sided distance bound in points. One converted row is proposed: VC010 (Stylism, offset arm), status `paper+converted`, hash `4bc80585999ae71a`. It sits under one proposed gate, **VG3/VC-R1**. VG3 means the VectorCraft gate that closes §9 work package 3 (V3 live `vector.effect` plus the V15 live-record tests, apps/vectorcraft.md:583). This is the roadmap's "then a live offset" and "restore the missing offset" (roadmap.md:296). The reviews named are RB19-vc-review.md and RB20-vc-review.md. Neither exists yet.

Files here:
- `vectorcraft.tsv`: the full study. Only line 11 (VC010) differs from the installed join.
- `gates-vectorcraft.tsv`: the proposed manifest.
- This report.

Nothing is installed.

## Why VC010

VC010 is in the 100-row sample. Its old text was "compare offset … under reflection and nonzero winding". It is a `vector.effect`, so it needs a saved row, undo, save and reopen, and SVG export. Only an offset of the painted area makes the fill rule observable. VC109 (round corners) and VC032 (open offset) cannot make the fill rule matter. VectorCraft's §9 package 3 already names a live offset. The other operations in the brief (boolean, simplify, warp) have no sampled row (grep of joins/vectorcraft.tsv).

## Source (paper, cited at pinned revisions)

VectorCraft is plugins-vectorcraft@98524ed58d7e, which is also the seams pin. The work/main/vectorcraft HEAD is e45708978 and was not used.
- geometry.rs:571-576: a plug-in effect runs through `vectorcraft_plugins::effect::apply(…, ctx.rule, …)`. On any failure it returns `path.clone()`. So today a failing guest looks exactly like a do-nothing guest. The host does pass the object's fill rule to the plug-in.
- geometry.rs:586-593: native `path.offsetPath` calls `craft_pathops::offset_path`.
- craft-libs@6eb5aad6c738 `crates/pathops/src/offset.rs:213-226` (read by blob 0bd7c275 from the local mirror): "Closed subpaths are treated as a non-zero filled region; open subpaths are outlined with a stroke of width 2|delta| (butt caps)". On any error it keeps the input. Native Offset Path therefore ignores the object's fill rule, does not fill open subpaths, and drops zero-length subpaths. **It cannot be the oracle.** The row keeps it only for the timing and Expand comparison.
- svg/src/export.rs:42-46: SVG export bakes live geometry effects, so the exported `<path>` carries the effect result. Fill rule is written at export/paint.rs:380,459.
- format/src/lib.rs:364-420: `save_with` writes a header with `generator` = "VectorCraft <version>". No timestamp was seen in the lines read. Byte-identical resave is a requirement the row tests, not a verified property (**unverified**).
- craft-libs `crates/geom/src/path.rs:13-17,323-327,623-625` (blob e703bd8a): `FillRule {NonZero, EvenOdd}`, `SubPath {anchors, closed}`, `PathData {subpaths}`.
- The UI step of the offset field was not found (**unverified**). The held draw is kept off both the 0.01 and 0.005 grids.

## Reference model (public)

The row's model is SVG 2 painting, https://www.w3.org/TR/SVG2/painting.html. It was accessed 2026-12-13 as an excerpt: the first 40 kB were read verbatim, and the sections cited fall inside that excerpt.
- §13.4.1: open subpaths are filled "as if an additional closepath command were added".
- §13.4.2: the nonzero and evenodd definitions.
- §13.5.4: a zero-length subpath with round caps strokes as "a full circle centered at the subpath's point". With butt caps it has no stroke.

The model is defined as follows:
- F is the fill area under the object's rule.
- G is every drawn segment. Closed subpaths include their closing segment, and a zero-length subpath counts as its point.
- D(p) = 0 for p in F. Otherwise D(p) is the distance from p to G.
- R_d = {p : D(p) ≤ d}.

The oracle has three parts, with eps = 0.001 pt:
1. Every output anchor and every sample at chord ≤ 0.05 pt has |D − d| ≤ eps.
2. On a 0.25 pt grid over R_d grown by 1 pt, every point with |D − d| > eps is in the output fill exactly when D ≤ d.
3. Six named witnesses agree with R.

The verifier computes D from the input flattened at 1e-6 pt. The full text is in the row's held clause.

## Hard counterexample: flattening hosts

**Decision: accept, and the row says so.** A host that flattens curves to polylines, offsets them and returns polylines passes exactly when it meets the bound. The exact offset of a cubic is a degree-10 algebraic curve, not a cubic, so every implementation approximates. kurbo's stroker in the native path flattens at 1e-3 too (offset.rs:15). A "curves only" demand would therefore be arbitrary and would not tell a right host from a wrong one.

Anchor count and SVG size stay an uncredited comparison. Measured on the seed:
- Flattening the input at 4e-4 pt moves D by at most 0.000383 pt over 1,500 near-boundary points, which is under eps. It passes.
- Flattening at 0.05 pt moves D by 0.0411 pt. It fails.

## Measured: scratch probe

The probe is ~/.cache/p10-1213/probe: dependency-free Rust, no comments, built with `cargo build --release -j 3 --offline`, run time 42 s. Its output is in ~/.cache/p10-1213/probe-run.txt.

**Fixture F0** (the fixed cases, d = 3.7) under nonzero:
- Star centre (60,60): winding 2, 10.8156 pt from G, filled.
- (43.6,150) is in and (43.8,150) is out.
- (173.6,150) is in and (173.8,150) is out.
- Beak point (150,88.33) is at D = 3.33.
- Open-fill witness (149.92,49.3) is 16.2955 pt from S2's closed boundary.

Under even-odd only the star centre flips. The fixture is on the 0.1 grid, so the probe reports its rounding check as failing. That is expected: the fixed cases do not test rounding.

**Feasibility seed H0** meets every held constraint jointly, under both rules:

| Item | Value |
|---|---|
| d | 4.3627 |
| Pentagram | centre (57.31,63.82), circumradius 36.47, rotation −71.3° |
| S2 | P0 (118.62,37.15), P1 (176.94,103.48), P2 (121.07,98.66), P3 = P0+P1−P2 = (174.49,41.97), lead point (118.62,22.15) |
| z | (37.42,152.77) |
| Ring | centre (153.18,148.61), radius 17.93, counter-clockwise |

Each discriminator changes the result beyond tolerance at H0:

| Wrong implementation | Witness | Reference | Wrong |
|---|---|---|---|
| Wrong fill rule | Star centre (winding 2, 11.2698 pt from G) | Filled under nonzero, empty under even-odd | The opposite. Margin 6.9071 pt |
| Dropped zero-length subpath | z | D = 0 | D = 62.2471 |
| Lost subpath (S4) | Ring centre | D = 0 | D = 63.0994 |
| Open subpath stroked, not filled | (148.148,49.156) | D = 0 | D = 15.6653 |
| Normal-offset without a cusp cap | Beak (148.5488,89.6158), 0.9d past the tip (148.3925,85.6925) | D = 3.926430 | Nearest valid foot or anchor 41.2448 |
| d rounded to 0.005 or 0.01 | Boundary | — | Off by 0.0023 or 0.0027 pt, more than 2 eps |
| Native Offset Path semantics | Nonzero: z and the S2 witness. Even-odd: also the star centre | — | Differs |

Two more constraints hold at H0:
- The minimum gap between subpaths is 36.53 pt. The requirement is 2d+2 = 10.73 pt.
- z and the beak point lie outside the fill.

## Falsifiable test (measured, 17:40 UTC)

Run in the scratch copies at ~/.cache/p10-1213/plan/{joins,gates,work}, from plugins-home with tools/xtask/target/debug/xtask. No tools/xtask/src file is newer than the binary.
- `xtask joins docs <copy>` exits 0. Against the 787-line baseline only two lines change, both VectorCraft seams: VC-09 goes from 19 to 18 cases, and VC-11 from 4 to 3. The row drops the PDF and raster seams that it does not exercise. The vectorcraft study line is unchanged: 55 paper, 43 partial, 2 blocked, 32 missing, 82 distinct shapes, 0 repeated nulls.
- Before the manifest existed, the same command failed with "converted rows need a gate manifest naming them".
- `--gates vectorcraft <copy>` gives these results:
  - It fails with both reviews absent.
  - It passes with two stand-ins containing `accept 4bc80585999ae71a`.
  - It fails when one stand-in names a hash that differs by one digit.
- The stand-ins were deleted, and work/ in the copy is empty.
- **Seen but not mine:** the installed `--gates effectcraft` and `--gates filmcraft` now fail because their manifests name CV5 and CV6, which do not exist yet. My copy was taken earlier, when they named CV3 and CV4.

## Open and unverified

- No app, guest, save, export or SVG decoder ran. Every case is paper until a host runs it.
- Two things are required by the row but not verified:
  - Byte-identical resave (V0/V2 and V1/V3/V4).
  - The SaveOptions fields (no preview, no compression).
- The `placement` record and renditions are V15 proposals (apps/vectorcraft.md §6). They do not exist at 98524ed58d7e.
- Not credited:
  - `interact@1` drag handles.
  - Expand Appearance through bake_node.
  - The painted-shadow raster arm.
  - PDF output.
  - Timing against native.
- Reflection (object C) relies on R commuting with an isometry. The probe did not run C separately.
- The 0.25 pt membership grid can miss output features narrower than about 0.5 pt that lie away from both the output's own boundary samples and the witnesses. The boundary check covers spurious output edges. A missing reference feature narrower than the grid is possible only for features under 2d wide, and the draw has none.
- Process note: running `cargo --version` inside plugins-vectorcraft made rustup auto-install that repo's pinned toolchain, 1.100.0. That was an unintended install. The probe itself built with the default stable toolchain.
