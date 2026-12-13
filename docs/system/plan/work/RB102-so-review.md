# RB102 · recomputation review of SolidCraft SO121 (round 1, gate SG1/SO-R1)

**Reviewer:** RB102 (Claude Haiku 5.5, bounded independent recomputation). **13 December 2026, 20:47 UTC** (`date -u`).
**Row:** `SO121` in `docs/system/plan/work/P20-solidcraft-gates/solidcraft.tsv` (sha256 `264a698f8f844fca5c0831bc8a49609ec475bc72cb727a759b31fa5f3e1dece0`).
**Hash:** `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` prints `ac269ec101c69216`, as the brief states.

## Scope and method

- Read the SO121 row and the writer's generator, admission rules, draw table, fixed cases C1–C4 and the hard counterexample. Read `report.md` only after the row. I did **not** open `~/.cache/p20-1213/` at any point.
- Wrote a dependency-free probe from the row text and the report's generator specification, under `~/.cache/rb102-1213/probe/`. No code comments. Build and runs stayed inside `~/.cache/rb102-1213/` (`TMPDIR` and target included). No cargo ran in any app checkout.
- Read SolidCraft at the row's pin `979804475607` with `git --no-lazy-fetch show` (read-only).

## Probe

- Source: `~/.cache/rb102-1213/probe/src/main.rs`, sha256 `c02666d73fb1d0afc77b979f2242eebef0ce526b015321e90334d56ae20a064b`.
- Manifest: `~/.cache/rb102-1213/probe/Cargo.toml`, sha256 `ed316a55e7a754b5cca86a45774acaa07b4e36d5129a84e53fbec701e53922d7`. No dependencies.
- Build: `TMPDIR=~/.cache/rb102-1213/tmp CARGO_TARGET_DIR=~/.cache/rb102-1213/target cargo build --offline -j 3 --release`. Build finished in 0.78 s.
- Runs (binary `~/.cache/rb102-1213/target/release/rb102probe`): `draws literal`, `draws target`, `ref literal`, `mixed literal`, `mixed target`, `combos`, `fixed`, `hole`, `walk <i>`.
- Output files: `~/.cache/rb102-1213/out-*.txt`, `walk0.txt`, `walk1.txt`, `fixed-out.txt`, `hole-out.txt`, `combos-out.txt`.

### Generator as I read it

xorshift64 with shifts 13, 7, 17. Seed for draw i: `0x5c0d121300000001 + 0x9e3779b97f4a7c15 × (i+1)` mod 2^64. Grid value: `n = round((hi−lo)/step)`, `k = next() mod (n+1)`, value `lo + k·step`, rounded to the step's decimals. Per design, in order: three lengths, prime, three walk values (w, d, h), a second length, the cross value, two group values, allowance (mm, 0.001 grid), chord (mm), E walk (mm), E second (mm), then a Fisher–Yates shuffle (i = 2, then 1) of the three non-last classes. The last class is appended. Each try draws the mm design, then the inch design, from one stream.

### Output reproduced

Seeds, tries and all sixteen `Spec` lines of `report.md` reproduce **byte-for-byte** with one reading of the cross and height classes (below). Tries are `[1, 1, 2, 1, 1, 3, 1, 4]`, the same as the report.

```text
$ rb102probe mixed literal | grep "tries per"
tries per draw: [1, 1, 2, 1, 1, 3, 1, 4]
$ rb102probe mixed literal | grep "Spec {" | diff - report-spec.txt && echo MIXED-LITERAL SPEC == REPORT (16/16)
MIXED-LITERAL SPEC == REPORT (16/16)
```

## Findings

### F1 · reject ground: the stated cross and height tables do not reproduce the printed flip and far values

The row names two different tables.

- Draw section (also the report's generator): cross class `d` for X, `h` for Y, **`E` for Z**; height class **`E` for X**, `d` for Y, `h` for Z.
- Reference section and fixed cases: cross class `d` for X, `h` for Y, **`w` for Z**; height class **`w` for X**, `d` for Y, `h` for Z. C1 groups `w` on Z (`w 9`, `after reopen w 10`). C2 uses cross `w 5` on Z. C3 gives the height as `w` on X (`0.1162`, `2.1619` in).

The printed figures follow the reference table. The draw-section table does not reproduce them:

| Printed design | Printed flip, far | With stated cross Z→E |
|---|---|---|
| draw 1, inch, Z | 0.2745, 2.6358 in | 0.4337, 3.2725 in |
| draw 2, mm, Z | 10.025, 57.622 mm | 18.247, 90.51 mm |
| draw 4, inch, Z | 0.0613, 1.2387 in | 0.2072, 1.8224 in |
| draw 5, mm, Z | 8.366, 54.17 mm | 9.991, 60.671 mm |
| draw 7, inch, Z | 0.2401, 1.9089 in | 0.323, 2.2403 in |

Every other Spec line matches under either table. So the five Z designs are the only ones where the stated cross table changes a printed figure.

The stated table also fails admission. With the stated tables and the row's own E semantics (E is the offset in `w + E`, so setting E does not set the height), draws 0, 2, 3, 5 and 6 are **never admitted within 500 tries** (`out-draws-literal.txt`). The report says those draws were admitted at tries 1–4. With the stated tables and height set directly to the flip value, tries match but the five values above differ.

**Consequence.** No single reading of the stated tables reproduces the report's figures. The figures reproduce only with: flip, far, reopen and grouping use the reference table (`w` for Z cross, `w` for X height), and the walked-last class uses the draw-section table. The row never says so. Fixing the text (one table for witnesses and grouping, a separate stated rule for the walked-last class) would be a textual change, and a new RB102 run would then be needed.

### F2 · infeasible reading: the grouped step needs `w`, not `E`

Procedure step (10) is "one `parameters.change` with changes setting the cross class and the height class". `change_many` (`crates/engine/src/cmd/parameters.rs`, around line 608 at pin `979804475607`) takes `changes: {name: expression}` for "existing parameters". The fixture's user parameters are `w`, `d` and `h`. `E` is an expression offset of F1 set by `timeline.edit`. Under the draw-section table, every design on X or Z has `E` as a group class: 10 of 16 designs. Step (10) cannot run for those as written. The reference table makes all 16 designs feasible. This supports F1: the draw-section table is the one that breaks.

### F3 · minor report text error

Report steps 7 and 8 say "0.001 in" for the allowance and chord. The row says mm. My probe uses mm and reproduces every printed allowance and chord. Treat as a typo in the report.

### F4 · seam pin differs from the row's pin (not a row defect)

`docs/system/plan/joins/seams.tsv` pins `solidcraft` at `fbbba21c490a`. The row cites `979804475607`. I checked the cited lines at `979804475607`: `document.rs:1559` (`Cylinder {`) and `1761–1763` (`Hole`), `persistent_name.rs:56` (`FaceName`) and `71–72` (`BodyFace`), `eval.rs:2420` (`EvalCache`), `6111` (`EvalKey`), `32646` (Cylinder evaluation), `lib.rs:1446` (`undo`), `6627` (`compute_commands`), `io/src/lib.rs:1599` (`stl_binary`), `lineage.rs:705` and `731`, `features.rs:156` and `354`, `edit.rs:105` and `238`, `expr.rs:1`. All are present at those lines. At `fbbba21c490a` the same line numbers point at other code (for example `eval.rs:2420` is an `imports` field, `lib.rs:1446` is a doc comment). Files changed between the two commits: `document.rs`, `eval.rs`, `lineage.rs`, `edit.rs`, `features.rs`, `file.rs`, `engine/lib.rs`, `io/lib.rs`. `persistent_name.rs`, `parameters.rs`, `expr.rs`, `name_lookup.rs` and `joints.rs` did not change. I did not trace how xtask resolves a commit beyond `seams.tsv`.

### F5 · tie-break in the index host (robust)

At h 12 the area order is `[side, top, bottom]` (side 393.352 mm², each cap 85.505 mm²). Stored index 1 is the top cap. At h 1.608 the order is `[top, bottom, side]` and index 1 is the **bottom** cap. If the lineage creation order were `[side, bottom, top]`, the stored index would be 2, and at h 1.608 index 2 is the side. Both orders are caught at the flip witness. I did not trace `lineage.rs:705–731` for the creation order.

## Hard counterexample (C2)

| State | Cap area each / side area (mm²) | Area order | Index host (stored index 1) | Distance pick→top / pick→side (mm) | Nearest host |
|---|---|---|---|---|---|
| reopen, h 12, r 5.216990566 | 85.505 / 393.352 | side, top, bottom | top | 0 / 5.217 | top |
| flip, h 1.608 | 85.505 / 52.709 | top, bottom, side | **bottom (caught)** | 5.196 / 7.363 | top (passes) |
| far, h 23.434 | — | side, top, bottom | top | 5.717 / 5.217 | **side (caught)** |

Pick point (0, 0, 6). Top plane at z = h/2. Radius r = 5.216990566 mm (w 5, a 0.5). Both forced edits catch a face-based host, as the row says. The nearest host passes the flip witness and is caught only at the far witness. The row's statement "the hole check at the far witness only" is correct for the nearest host.

## Falsifiable test

`rb102probe hole` (`out` in `hole-out.txt`):

```text
-- edits present (reopen, flip h=1.608, far h=23.434)
  with-edits: index host caught at state Some(1), nearest host caught at state Some(2); CAUGHT (probe passes)
-- edits removed (reopen only)
  no-edits: index host caught at state None, nearest host caught at state None; ESCAPES (probe fails)
```

With the two forced edits removed, a face-index host escapes, so the probe fails as the brief requires. With the edits present it catches the index host at the flip and the nearest host at the far witness.

## Figures checked

| Figure | Recomputed | Printed | Status |
|---|---|---|---|
| C1 r0, h, base | 5.000000000, 12, (0,0,−6) | 5, 12, (0,0,−6) | reproduces |
| C1 primed r (w 10) | 6.403124237 (√41) | √41 = 6.403124237 | reproduces |
| C1 after reopen w 10: flip, far | 2.201, 25.807 | h 2.201, 25.807 | reproduces (`fixed-out.txt`) |
| C2 r at w 5 (a 0.5) | 5.216990566 | 5.216990566 | reproduces |
| C2 flip, far | 1.608, 23.434 | 1.608, 23.434 | reproduces |
| C3 r0 (1.5 in × 0.08 in, a 0.5 mm) | 6.930766362 mm, h 38.1 mm, base x −19.05 | 6.930766362, 38.1, −19.05 | reproduces |
| C3 bare-allowance guest | 19.130766362 mm | 19.130766362 | reproduces |
| C3 flip, far (d 0.3 in, w reopen) | 0.1162 in, 2.1619 in | 0.1162, 2.1619 | reproduces by hand (not in probe) |
| C4 r0, h, base | 17.033296378, 40, (0,−20,0) | 17.033296378, 40, (0,−20,0) | reproduces |
| C4 after reopen h 39: flip, far | 9.762, 84.052 | 9.762, 84.052 | reproduces |
| Draw 0 mm X, baseline r, h | 23.094797, 39.861 mm | — | from `walk0.txt` |
| Draw 0 mm X, walk end (w 25.971, d 8.056, h 5.221, E 5.446) | r 4.904947, h 31.417 mm | — | from `walk0.txt` |
| Draw 0 mm X, reopen d 36.994 → flip, far | r 23.872826; flip 10.936; far 88.607 | 10.936, 88.607 | reproduces |
| Draw 1 inch Z, baseline r, h | 23.829244 mm, 34.05378 mm | — | from `walk1.txt` |
| Draw 1 inch Z, reopen w 0.4977 in → flip, far | r 15.946678 mm; flip 6.9723 mm = 0.2745 in; far 66.94932 mm = 2.6358 in | 0.2745, 2.6358 in | reproduces |
| 12 unit × axis × undone-role combinations | 12 of 12 (`combos-out.txt`) | 12 | reproduces under the draw-section labels |

The combinations are: unit (mm, inch) × axis (X, Y, Z) × undone role (cross, height), labelled with the draw-section table. Under the reference labels, the undone class for Z (`E`) is not a reference cross class, so that label holds only under the draw-section table.

## Verdict basis

Reject, for the concrete mismatch in F1 and the infeasible grouped step in F2. The printed draws and their figures reproduce only under the reference cross and height classes, while the report's generator states a different table. Under the stated table, five printed flip/far pairs differ and five draws are never admitted within 500 tries. The row would need its tables reconciled, and then a fresh RB102 run.

## Limits (not checked)

- The SolidCraft shape, STL, file and hole checks were not run against SolidCraft. The hole result is the probe's model of the cited source, plus my own point-to-face distances. No SolidCraft binary, guest or runner ran.
- `obs.native_state` precision, `inspect.measure` bbox precision and `parameters.list` rounding were not traced.
- The mesher and STL bounds (f32, chord, normals) were not recomputed.
- The 32 mutants, their kill matrix and the clause ablation were not recomputed.
- Hole witnesses for draws 0–7 were not recomputed. Only C2 was checked.
- The lineage creation order (`lineage.rs:705–731`) was not traced (F5).
- The reference-table flip and far values for C3 were checked by hand, not in the probe.
- I read no part of the writer's probe or validator output.
- No web sources were used.

Verdict SO121: reject ac269ec101c69216
