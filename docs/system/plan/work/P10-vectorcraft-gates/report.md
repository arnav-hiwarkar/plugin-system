**Lead amendment (17:42 UTC).** The seams column states what the product needs, not what a test covers. Converting a row changes only its acceptance and status. So the lead restored VC-09 (PDF export) and VC-11 (raster effects at document resolution) to VC010's seams. The new hash is `72f271a0eabf618f`, and the manifest is updated. With the manifest copied beside the joins copy, `joins docs` on a scratch copy now reproduces the baseline report exactly. Without that manifest, a converted row fails validation.

## Round 2 · P10b, 13 December 2026, 17:53–18:18 UTC

**Answer.** Yes. VC010 can be fixed under X66 and the amended X67 so that every known wrong host or guest fails at an admitted witness and the correct reference passes. The revised row is in `vectorcraft.tsv` (line 11 only), hash **`b25dceb52a0d30ce`** (was `72f271a0eabf618f`). The manifest `gates-vectorcraft.tsv` names RB23-vc-review.md and RB24-vc-review.md, which do not exist yet. The seams VC-09 and VC-11 restored by the lead stay. Nothing is installed.

X67 gained four parts after my brief was written (README status row and LEDGER X67, commit 46f0ea6): band admission, the first delivery after each restore, an Undo then a different value, and eight draws. The row follows the current text.

### New finding: the round-1 model was not 1-Lipschitz (measured)

Round 1 defined D(p) as the distance from p to G outside F. G leaves out the implied closing segment of the open subpath S2, but that segment bounds F. So D jumped from 0 to more than d across S2's chord. That contradicted the row's own "Minkowski sum of F∪G" and broke the Lipschitz step in RB19's proof of fix A. My first contour builder looped on exactly that jump. Round 2 sets D(p) = distance to F∪G, so the chord bounds the offset but is not drawn. No F0 or witness value changes, because every witness is far from the chord. RB19's and RB20's probes used the round-1 definition and did not hit it, because their witnesses are also far from the chord.

### Closure table

| Finding | Source | Closed by (row clause) |
|---|---|---|
| Per-subpath offset then union passes, because subpaths are 2d+2 apart | RB19 attack 2, fix B | Cases 1–2 and held: S5, a circle concentric with S4 and drawn the other way (F0 r5 = 10, held r5 in [m+2, r4−2]). S4–S5 are exempt from the gap rule. New witnesses: S4's centre (not filled, D = r5) and the ring point. The null names the union guest. |
| A needle cubic between boundary samples passes, because a chord does not bound a cubic | RB19 attack 1, fix A | Held oracle (1): de Casteljau halving until each piece's control polygon is at most 0.05 pt, with every piece end checked. This bounds O's boundary within 0.051 pt of D = d. D is now 1-Lipschitz (see above), so RB19's argument holds. |
| A cache keyed on the effect's settings passes, because nothing but the offset is edited after a warm hit | RB19 attack 4, fix C, X67 | Held: the X67 walk on canvas, save and SVG export, each restored first. It applies five kept edits (offset d″, fill rule, an S1 anchor, a deleted subpath, a scale with Scale Strokes & Effects off), then an Undo and the class's other value. Reuse binds the SHA-256 of the full input. The saved rendition (V15) is the save sink's reuse. Case 4 now also edits an anchor while the package is missing, and requires the rendition to stop being served and the export to refuse. |
| Constraints were checked only at d | RB19 nit D | Held: every discard condition holds at each of d, d′, d″ and d‴. |
| Scale Strokes & Effects is unstated for the plug-in offset | RB19 attack 5 | New case 6, marked uncredited until the owner decides. Its default matches native Offset Path, so the offset scales: 3.7 becomes 7.4 at a 200% scale. The walk's scale runs with the option off, where the offset stays d either way. See the owner question below. |
| The held procedure cannot be replayed from the row (no seed, PRNG, mapping or grid origin) | RB20 | Held: "the runner … records every drawn value and every input hash, and the verifier replays the run from those recorded values, not from the seed alone". The grid is fixed at the points (0.25i, 0.25j) pt. Every drawn value is on a stated grid, and the witness below lists them all. |
| The H0 margin 15.6653 is off by 0.0005 pt because the witness was printed to 0.001 | RB20 | H0 is retired (it has no S5). Every witness is now on a 0.01 grid or printed to 1e-9, and every margin is printed to 1e-6 and computed from those printed values. |
| "SVG painting" wording suggests painted area, but G has no stroke width | RB20 | Held: "R is geometric and reads no paint … It is not SVG's painted area, because G is centrelines with no stroke width". The zero-length point is called the row's own convention. |
| Mitre joins | RB19 attack 3 (already caught) | Still caught, at a larger margin (below). The null now names it. |
| X67 (1)–(4): admission, per-sink restore, closed list, recorded replay | X67 | Held: admission covers all 92 one-edit transitions of the first draw (325 ordered over 120 orders), per-sink restore with receipts naming the sink, and a closed list of the five walk classes. Held at stated values and uncredited: no stroke, one solid black fill, opacity 100%, normal blend, no other Appearance row, one artboard, and the frozen package, entry and version. |
| X67 (5): band admission | X67 | Held: a geometric edit needs a flipped grid point nearest to every part it crosses: every subpath for an offset or scale change, both S1 segments at the moved vertex, and the deleted subpath. |
| X67 (6)–(8): first delivery after restore, Undo then a different value, eight draws | X67 | Held, verbatim. The fill rule cannot be last, because its only other value is the undone one. |
| Hard counterexample: a cache covering every walk class but sharing a result through a path ID after a duplicate | Brief | **Decision: duplication is not a cached input class.** It changes no input of either copy, so it can change no reference and could never pass admission. Object identity is not an input of R either. Sharing is checked with a copy instead. After each restore, A is copied and pasted in place as A2 (edit.copy and edit.pasteInPlace, engine/src/cmd/edit.rs:179,201 at 98524ed58d7e). A2 has A's anchors under its own ID and gets no walk edit, and both are checked after every step. Admission requires every walk state of A to differ from the pre-walk input that A2 keeps. Measured: A2 served A's step-1 result fails with 1,252 wrong grid points, the star centre wrong, and piece ends off by up to 4.817700 pt. |

### Owner question (product call)

Should Scale Strokes & Effects scale a plug-in effect's distance parameters? At 98524ed58d7e, `scale_effect` (crates/effects/src/params.rs:344-347) returns early for any id outside `catalog_index` (catalog.rs:930-936), which holds built-in effects only. So today a plug-in offset stays at d while native Offset Path becomes s·d. RULES 2 ("better than what it replaces") argues for scaling. The row's default scales (case 6), and no gate credits case 6 until the owner rules. A plug-in would need to declare which parameters are lengths. That is SDK surface this row does not define (`missing:effect.lengths`, hypothesis).

### Measured: probe p10b-1213

The probe is `~/.cache/p10b-1213/probe/src/main.rs` (SHA-256 `d337108c31b28e635ddc608c269857464011746ec6029262e1b8618eae2a6175`). It is dependency-free Rust with no comments, built with `cargo build --release -j 3 --offline` under a scratch target and TMPDIR. It ran in 95.2 s, and its output is `~/.cache/p10b-1213/probe-run.txt`. It is a new program and copies ideas, not files, from the round-1 and RB19 probes.

- **Distances.** D uses exact segment distances (cubics by 1,024 samples plus golden-section refinement) for witnesses, and polylines flattened at 2e-5 pt for grids.
- **Correct reference.** A real output: marching squares at 0.2 pt (offset 0.1 pt from the oracle grid), each crossing bisected onto D = d, then refined until every edge is at most 0.05 pt, with each vertex projected onto D = d.
- **Oracle.** All three parts of the row: hull piece ends, the full 0.25 pt grid inside the bounds of R_d grown by 1 pt, and the named witnesses.

**Correct outputs pass.** These all pass with 0 failed piece ends (max |D−d| 0.000000), 0 wrong grid points and 0 wrong witnesses:
- F0 under nonzero and under even-odd (401,040 and 401,036 grid points);
- draw 1's A, B, C, and A at d′;
- every step of draw 1's walk.

**F0 witnesses** (d = 3.7, both rules unless noted):
- Star centre: D = 0 under nonzero, 10.815595 under even-odd.
- (43.6,150) and (173.6,150): D = 3.6, in. (43.8,150) and (173.8,150): D = 3.8, out.
- S4 centre (150,150): D = 10, out. Ring point (165,150): D = 0, in.
- Beak (150,88.33): D = 3.33, in. S2 witness (149.92,49.3): D = 0, in.

The per-subpath union guest fails F0 under both rules, with 2,001 wrong grid points and S4's centre wrong.

**Wrong implementations on draw 1** (d = 4.8177; margin = the smaller distance of reference and wrong value from d, in pt):

| Wrong implementation | Witness | Reference | Wrong | Margin |
|---|---|---|---|---|
| Per-subpath offset, then union | S4 centre (146.21,140.27) | D = 10.540000, out | D = 0, in | 5.722300. The full output also fails with 1,643 wrong grid points. |
| Needle cubic, handles 100 pt, between grid rows on S4's right side | Hull piece ends | — | max \|D−d\| 28.858128 (3,414 ends fail) | The round-1 chord rule **passes** it (0 failures). The hull rule fails it. |
| Cache keyed on effect settings | Walk step 1 (fill rule toggled) | — | 1,252 wrong grid points, star centre wrong | It fails at step 1. It passes step 2 only because the offset edit recomputes, then fails steps 3–5 by up to 78,956 grid points. |
| Any cache serving the previous step | Every step | — | It fails at every step. The smallest failure is step 5 (anchor move): 710 grid points and 6,874 piece ends, max 1.911282. | — |
| Result shared with A2 through a path ID | A2 after step 1 | — | 1,252 grid points, star centre, piece ends max 4.817700 | — |
| Mitre joins | Mitre anchor at a star tip, and at S2's corner P0 | D − d ≤ eps | Star tips: D − d ≥ 10.772705. S2 corner: D − d = 0.330719. | 0.329719 at the S2 corner (0.330719 − eps) |
| Offset rounded to 0.005 or 0.01 (both give 4.8200) | Every piece end | \|D−d\| ≤ 0.001 | \|D−d\| = 0.002300 at all 39,196 ends, and 12 wrong grid points | 0.001300 over eps |
| Wrong fill rule | B's star centre (66.47,59.36) | D = 9.459010, out | D = 0, in | 4.641310 |
| Dropped zero-length subpath | z+(d−0.1,0) = (40.7477,145.75) | D = 4.717700 | D = 64.287076 | 0.100000 |
| Lost S4, or lost S5 | S4 centre | D = 10.540000 | D = 0 | 5.722300 |
| Open subpath stroked, not filled | S2 witness (152.22,50.29) | D = 0 | D = 15.765331 | 4.817700 |
| Normal offset without a cusp cap | Beak (153.528708819,93.098024403) | D = 4.335930 | nearest non-cusp foot or anchor 28.093557 | 0.481770 |
| Native Offset Path semantics | — | — | Differ on A at z+(d−0.1,0) and the S2 witness, and on B also at the star centre | — |

**Admission over every walk transition** (draw 1; threshold 2·eps plus the flattening tolerance, 0.002021 pt): 46 distinct states, 92 distinct one-edit transitions (325 ordered transitions over all 120 orders) and 6 Undo cases, on a 684×643 grid.

| Check | Transitions | Fewest flipped grid points | Fewest in any crossed part | Weakest transition's strongest flip |
|---|---|---|---|---|
| Offset to d″ | 20 | 9,509 | 450 | 0.524762 pt |
| Fill rule toggled | 20 | 1,185 | n/a (not geometric) | 3.767900 pt |
| S1 anchor moved | 16 | 564 | 269 | 0.918858 pt |
| Subpath deleted | 20 | 16,390 | 12,928 | 3.767900 pt |
| Scale, option off | 16 | 59,356 | 406 | 3.767900 pt |
| Each of 45 states against the pre-walk input (A2) | 45 | 612 | — | 0.524762 pt |
| Undo case, undone-from state against the other value | 6 | 305 | 11 | 0.269994 pt |
| Undo case, undone value against the other value | 6 | 1,015 | — | 0.794827 pt |

**Feasibility.** Eight draws were admitted out of nine attempts of seed 0x12130b10 (xorshift64). Attempt 1 failed the 2d+2 gap at three of its four offsets (smallest gap 10.664105 pt). The weakest flip over all checks, per admitted draw: 0.269994, 0.465117, 0.510244, 0.162508, 0.555032, 0.444901, 0.057240 and 0.040309 pt. Every one is above the 0.002021 threshold.

### Witness: every drawn value of the eight admitted draws

Units are pt, the rotation is in degrees, and the scales are factors. "start" is the start position: in S1's vertex cycle 0,2,4,1,3, and among the four cubics of S4 and S5 (0 is east).
- The walk lists edit indices: 0 offset d″, 1 fill rule, 2 anchor, 3 delete, 4 scale.
- The alternates used after Undo are d‴, v′, the second deleted subpath and the second scale factor.
- S2's lead point is P0+(0,−15).
- The S2 witness is recorded by the runner.

Draw 1 in full:
- d = 4.8177, d′ = 3.8722, d″ = 3.7679, d‴ = 5.3578.
- S1: centre (66.47,59.36), circumradius 30.61, rotation −82.7, start 0.
  - Vertices 0–4: (70.359447669,28.998111112), (96.547777702,53.676744903), (81.169641257,86.209444071), (45.477100217,81.637124112), (38.796033155,46.278575802).
- S2: P0 (125.12,41.43), P1 (180.46,104.43), P2 (127.44,104.77), P3 (178.14,41.09), lead (125.12,26.43).
- z (36.03,145.75).
- S4: centre (146.21,140.27), r4 19.64, counter-clockwise on screen, start 0. S5: r5 10.54, clockwise, start 3.
- Subpath order: S3, S5, S4, S2, S1. S2 witness (152.22,50.29).
- Walk: vertex 4 moved by v (1.57,1.09), v′ (−0.82,−0.13). Delete S4, then S5. Scale 1.113, then 0.858, about (51.37,139.11).
- Order: fill rule, offset, delete, scale, anchor.
- Beak at d: (153.528708819,93.098024403).

All eight (draw 1 repeated in the same form):

```
#1 att 2 | d 4.8177 d' 3.8722 d'' 3.7679 d''' 5.3578 | S1 c (66.47,59.36) rho 30.61 rot -82.7 start 0 | P0 (125.12,41.43) P1-P0 (55.34,63.00) P2-P0 (2.32,63.34) | z (36.03,145.75) | S4 c (146.21,140.27) r4 19.64 ccw start 0 | r5 10.54 start 3 | order S3,S5,S4,S2,S1 | vertex 4 v (1.57,1.09) v' (-0.82,-0.13) | delete S4 then S5 | scale 1.113 then 0.858 about (51.37,139.11) | walk 1,0,3,4,2 | S2w (152.22,50.29)
#2 att 3 | d 4.0471 d' 4.1129 d'' 5.9224 d''' 4.9775 | S1 c (75.89,74.65) rho 34.88 rot -60.1 start 3 | P0 (120.14,31.31) P1-P0 (51.79,68.69) P2-P0 (-1.99,62.42) | z (31.43,156.52) | S4 c (146.13,157.41) r4 23.61 ccw start 0 | r5 16.74 start 0 | order S3,S5,S1,S4,S2 | vertex 3 v (-1.57,0.55) v' (-0.76,-1.17) | delete S2 then S5 | scale 1.096 then 0.929 about (45.65,19.02) | walk 1,0,3,2,4 | S2w (147.47,43.91)
#3 att 4 | d 3.5571 d' 5.9875 d'' 5.8420 d''' 4.5777 | S1 c (72.02,71.90) rho 34.19 rot -20.6 start 3 | P0 (113.37,35.91) P1-P0 (50.66,56.99) P2-P0 (-1.00,63.12) | z (44.37,159.26) | S4 c (140.00,143.45) r4 16.72 ccw start 0 | r5 11.47 start 2 | order S3,S2,S4,S1,S5 | vertex 1 v (-1.89,0.22) v' (0.02,-1.19) | delete S4 then S2 | scale 0.898 then 1.131 about (63.89,116.97) | walk 0,3,1,4,2 | S2w (137.90,41.22)
#4 att 5 | d 5.4272 d' 4.5173 d'' 5.1021 d''' 3.6170 | S1 c (69.46,68.77) rho 34.46 rot -59.0 start 4 | P0 (126.42,32.03) P1-P0 (60.82,58.76) P2-P0 (-1.32,59.04) | z (32.27,146.48) | S4 c (145.16,143.07) r4 16.74 cw start 3 | r5 11.04 start 3 | order S1,S5,S2,S4,S3 | vertex 1 v (1.40,0.10) v' (-0.09,0.79) | delete S3 then S4 | scale 1.117 then 0.897 about (175.18,38.02) | walk 0,3,4,1,2 | S2w (157.00,41.23)
#5 att 6 | d 3.3572 d' 3.8279 d'' 5.7528 d''' 4.4673 | S1 c (43.35,57.56) rho 32.52 rot -47.5 start 4 | P0 (111.78,41.41) P1-P0 (56.28,61.33) P2-P0 (-1.65,61.46) | z (30.49,140.86) | S4 c (143.83,140.61) r4 20.83 ccw start 3 | r5 18.11 start 0 | order S5,S4,S1,S3,S2 | vertex 1 v (1.29,-0.85) v' (-0.06,-1.25) | delete S5 then S4 | scale 1.150 then 1.083 about (137.84,55.73) | walk 0,3,4,1,2 | S2w (140.22,50.55)
#6 att 7 | d 5.7480 d' 4.0824 d'' 3.6471 d''' 4.5370 | S1 c (69.68,43.33) rho 37.63 rot -45.3 start 0 | P0 (113.94,33.25) P1-P0 (61.56,63.12) P2-P0 (0.21,56.55) | z (31.03,146.21) | S4 c (154.53,147.17) r4 20.39 ccw start 0 | r5 13.60 start 2 | order S5,S3,S1,S4,S2 | vertex 3 v (0.61,1.28) v' (-0.88,0.81) | delete S3 then S4 | scale 1.103 then 0.927 about (131.10,121.30) | walk 0,3,2,1,4 | S2w (145.74,46.13)
#7 att 8 | d 5.5928 d' 4.3270 d'' 3.2978 d''' 5.7073 | S1 c (46.19,47.43) rho 38.36 rot -43.0 start 3 | P0 (121.92,40.09) P1-P0 (59.60,66.77) P2-P0 (-2.66,53.43) | z (49.60,155.41) | S4 c (150.13,143.15) r4 23.39 ccw start 0 | r5 14.65 start 2 | order S2,S1,S5,S3,S4 | vertex 0 v (-0.05,0.76) v' (-1.20,-1.17) | delete S2 then S3 | scale 1.101 then 0.911 about (115.24,150.64) | walk 3,1,0,2,4 | S2w (154.16,56.56)
#8 att 9 | d 4.7030 d' 5.3573 d'' 3.2973 d''' 4.6223 | S1 c (77.47,63.57) rho 39.19 rot -62.1 start 2 | P0 (116.60,39.82) P1-P0 (53.64,56.27) P2-P0 (-2.23,57.18) | z (36.21,144.73) | S4 c (144.13,157.25) r4 22.42 cw start 3 | r5 8.91 start 3 | order S3,S2,S4,S5,S1 | vertex 1 v (-1.47,-0.27) v' (-1.18,0.89) | delete S3 then S4 | scale 0.899 then 1.054 about (96.25,88.77) | walk 1,2,3,0,4 | S2w (143.69,47.77)
```

### Falsifiable test (measured, 18:15 UTC)

The copies are at `~/.cache/p10b-1213/plan/{joins,gates,work}`, taken from plugins-home at 80f4207. Every command used `tools/xtask/target/debug/xtask`, and no `tools/xtask/src` file is newer than that binary. Line 11 is the only line where the copy's vectorcraft.tsv differs from the installed join.
- `joins docs --hash vectorcraft VC010` gives `b25dceb52a0d30ce`, both in the copy and in this folder.
- `joins docs <copy>` without the manifest exits 1 with "converted rows need a gate manifest naming them".
- With the manifest, `joins docs <copy>` exits 0. Its 787-line report is byte-identical to the installed run, so no study or seam line changed.
- `--gates vectorcraft <copy>` gives these results:
  - It fails (exit 1) with both reviews absent.
  - It passes (exit 0, `VG3/VC-R1 1`) with two stand-ins containing `accept b25dceb52a0d30ce`.
  - It fails when one stand-in names `b25dceb52a0d30cf`, the hash with its last digit changed.
  - It fails when one stand-in names the round-1 hash `72f271a0eabf618f`.
- The stand-ins were deleted, and work/ in the copy is empty.

### Still open and unverified

- No app, guest, save, export, SVG decoder or receipt ran. Every case is paper until a host runs it, and the probe checks only the reference arithmetic and the oracle.
- The probe's flattening and f32 grids are checked against a 0.002021 pt threshold, not a proof. The weakest flip of draw 8 is 0.040309 pt, which is 20 times that threshold.
- The admission figures in the tables above are for draw 1. Draws 2–8 report only their weakest flip.
- These are proposals or design calls, not facts at the pin:
  - edit.pasteInPlace keeping a copy's anchors exact is read from its command text (edit.rs:201), not run;
  - the V15 rendition receipt that binds an input hash, and case 4's stale-rendition behaviour, are proposals;
  - case 6's default is a product call.
- Paint edits (stroke, fill) are held and uncredited. R reads no paint, so no paint edit can change the reference or expose a stale output.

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
