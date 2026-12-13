# RB36 · VC010 round 3

Review time: 2026-12-13 18:52 UTC. Candidate line hash: `8d84b634f61ff3d9`.

## Result

Reject. The row’s five cached input classes do not match its six-bit covering-array states. It also omits the X67 fixed-range cases and does not define how the SVG writer’s coordinate transform is applied to the reference. These are gaps in the hashed row; the report cannot supply missing acceptance text.

## Independent probe

I wrote a dependency-free Rust probe from the VC010 row before opening the report or P10 writer scratch. It models the F0 star’s winding and distance, then checks the six fixed signed moves, stale baseline delivery, the S3 precision control, the slit chord, and draw 1’s nested-ring margin.

Command: `cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb36-1213/Cargo.toml`

Output:

```text
fixed-anchor probe: offset=3.7023 pt, eps=0.001 pt
dy=-0.20 pt: flipped=18/18, stale-wrong=18/18, min |D-d|=0.026956882 pt, admitted=true
dy=-0.10 pt: flipped=18/18, stale-wrong=18/18, min |D-d|=0.010698811 pt, admitted=true
dy=-0.05 pt: flipped=18/18, stale-wrong=18/18, min |D-d|=0.003875876 pt, admitted=true
dy=+0.05 pt: flipped=18/18, stale-wrong=18/18, min |D-d|=0.002669253 pt, admitted=true
dy=+0.10 pt: flipped=18/18, stale-wrong=18/18, min |D-d|=0.009469096 pt, admitted=true
dy=+0.20 pt: flipped=18/18, stale-wrong=18/18, min |D-d|=0.026674786 pt, admitted=true
fixed moves all admitted=true
cover-array row shape: cached walk classes=5 (4 after S1 anchor edge), listed state widths=[6, 6, 6, 6, 6]
S3 precision: d=4.817700 pt, binary16=4.81640625 pt, boundary error=0.00129375 pt, remaining beyond eps=0.00029375 pt
S3 witnesses at d: inner D=4.7177 pt expected inside=true, outer D=4.9177 pt expected inside=false
slit mutant: implicit chord length=7.398270 pt, midpoint D=0.0800 pt, |D-d|=3.620000 pt > eps=true, 0.25-grid rows around y=150.08 are 150.00 and 150.25
draw-1 nested-ring margin: r5=10.540000 pt, d=4.817700 pt, correct residual=5.722300 pt, union mutant D=0 residual=4.817700 pt, min(correct,mutant)=4.817700 pt
RESULT=PASS
```

The fixed moves are nonvacuous: all 108 points flip and the smallest clearance is 0.002669253 pt, above 2ε. The stale-output mutant returns the old side at all 18 points for every move. For the slit, the omitted chord midpoint has residual 3.620000 pt; its y coordinate falls between 0.25 pt grid rows. The row’s implied-closure boundary check catches that failure. The S3 binary16 error is 0.00129375 pt, exceeding ε by 0.00029375 pt. For draw 1, the correct S4-centre residual is |10.54−4.8177| = 5.722300 pt, the per-subpath-union mutant residual is |0−4.8177| = 4.817700 pt, and the stated minimum margin is therefore 4.817700 pt.

I did not independently recompute the 1,296 admission comparisons or two complete draws. The report and its trace claim those values, but that remains unverified here. I also did not run VectorCraft, serialize a real rendition, or verify app receipts.

## Findings

1. **X67 covering-array states cannot be mapped to the declared inputs.** VC010 calls its closed cache-input list five classes: offset, fill rule, S1 anchor, subpath set, and scale (row line 11). The six isolated anchor moves are the varied edge; four other classes remain, so each covering-array state needs four bits. The five listed states each have six bits (`110011`, `101010`, `100101`, `011110`, `011101`). No sixth class appears in the closed list. A runner cannot determine which six inputs these bits set. This leaves the required five-state coverage unexecutable under X67 (10), whose wording is in `docs/system/plan/joins/README.md:41`.

2. **X67’s fixed endpoint and out-of-range geometry case is absent.** Held coordinates stay in the small fixture ranges around x=30–200 pt and y=1–204 pt. The row tests NaN and an output segment-count overflow, but no finite path coordinate at a declared range endpoint or accepted finite input outside the ordinary drawn ranges. The app plan defines f64 absolute document coordinates, refusal beyond document limits, and a 1,000,000-segment output limit (`docs/system/apps/vectorcraft.md:283–290`). The row needs fixed endpoint samples and one valid finite out-of-range input to test post-storage effect behavior under X67 (11); its present ranges do not name a credited coordinate interval or endpoint witnesses.

3. **The SVG writer’s coordinate transform is not part of the row oracle.** VC010 requires decoded SVG geometry to pass the same oracle, but does not state the transform and coordinate precision used to compute the expected SVG reference. At `plugins-vectorcraft@98524ed58d7e`, `crates/svg/src/export/output.rs:410–414` applies the affine transform and writes coordinates at `opts.decimals`; lines 424–444 serialize open and closed paths. The report mentions a separate three-decimal check, but the report is not bound by this row hash. Add the writer transform/precision to the hashed acceptance and compare the transformed reference as required by X67 (13).

## X67 applicability

- (10) Covering-array states apply and are malformed as described in finding 1.
- (11) Endpoint and out-of-range coordinate cases apply because the effect consumes stored f64 document geometry; they are missing as described in finding 2.
- (12) Order redraw applies and is present: the row draws a random edit order, excludes fill rule as the last edit, and redraws all values when any admission condition fails.
- (13) Writer-transformed references apply to the decoded SVG sink, whose writer applies an affine transform and decimal serialization; the row leaves those reference parameters unstated, as described in finding 3.

Summary: fixed control arithmetic reproduced; 0 of 1,296 admission records independently recomputed; 3 row findings; no app, saved-file, decoded-SVG, or receipt behavior verified.

Verdict VC010: reject 8d84b634f61ff3d9
