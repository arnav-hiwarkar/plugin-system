# RB205 · SolidCraft SO121 round 6 correctness review

13 December 2026 UTC (23:02–23:10) · SG1/SO-R1 · source review and Rust model · reviewer Claude Opus 5.5

**Result.** I found no wrong host outside the row's uncredited list that passes. RB177's wire and vertex shells fail. Its second escape, two material regions, fails too. The brief's hard counterexample fails on `kernel.faces`. On paper the clause is feasible, because the six native counts do not depend on r or H. I have two corrections to the report and one wording risk. None of them lets a wrong host pass.

**Reviewed input.** From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` printed `42b429b8db1486c6`. The [manifest](P20-solidcraft-gates/gates-solidcraft.tsv) agrees. The study copy's SHA-256 is `127d0da4…079d`, which matches the report. I read the row and the committed [report](P20-solidcraft-gates/report.md) (`a066f30`, section "Round 6") and no writer scratch. Unless marked otherwise, every citation is `solidcraft@979804475607` under `crates/`, read with `git --no-lazy-fetch show`. Checkout HEAD is `6c268f0ffe`.

**Seam pin.** `seams.tsv` pins SolidCraft symbols at `fbbba21c490a`. These files are identical at both pins: `kernel-api/src/topology.rs`, `kernel-solidcore/src/measure.rs`, `kernel-api/src/history.rs`, `engine/src/cmd/inspect.rs`, `engine/src/schema/inspect.rs` and `solidcore/crates/solidcore-record/src/brep.rs`. `kernel-solidcore/src/topo.rs` differs in one way: `face_area_exact` gains a branch for a body another kernel holds. That moves `merged_topology` from `:565` at the seam pin to `:575` here. The function is used only to drop zero-area faces, and none of the bodies here has one. The counting logic is the same. (source)

## 1 · Feasibility

**The six counts do not depend on r or H (source, paper).**

- **Bare Stock.** `kernel::cylinder` always takes one path: `cylinder_plan`, then `smlib_sweeps::cylinder` (`kernel-solidcore/src/build.rs:530–560`). That path extrudes **one** full arc that starts at `SEAM_ANGLE` 0.6131 rad (`kernel-solidcore/src/smlib_sweeps.rs:440–466`). Size only scales the arc, and the code has no branch on radius or height beyond the 1e−6 mm refusals.
- **Drilled Stock.** The 0.5 mm hole stays strictly inside the top cap. The smallest legal r is hypot(1, 1) = 1.414 mm: the length floor is 2 mm, or 0.08 in = 2.032 mm, and a ≥ 0. So the rim is at least 0.914 mm from the side wall. The floor sits at H − 1 ≥ 0.5 mm above the bottom.
- **merged_topology tolerances.**
  - Same-surface union: `size·1e−3` (`topo.rs:576–577`). Even at a bbox diagonal near 213 mm (H 130 mm, r 60 mm) that is about 0.21 mm, below the 0.914 mm gap. Union also applies only to faces that share an edge.
  - Vertex weld cell: `size·1e−6`.
  - Degenerate-face floor: `(size·1e−6)²` mm². The smallest face, the hole floor, has π/4 mm².

  None of these can change a count as R moves.

**Unverified live:** whether SMLib's boolean splits a face differently at some size. The row records the six on C1 and blocks credit if any fixed control differs.

**Wording risk (hypothesis, not blocking).** Drawn designs are compared with C1's six. If the native six ever changed on a drawn state only, a correct host would *fail* rather than *block credit*. The source above gives no route to that.

**inspect.measure with a wire or vertex shell.** This affects only wrong hosts, because a correct Stock has neither shell. If the measurement succeeds, the counts differ and the host fails. If it fails, the row's "A refused, failed or missing measurement fails" rule fails the host. Either way the clause decides. I did not run it.

**Native bodies are records.** `body_of` builds a body with `native::body_from_smlib` and reads `body.record()` (`smlib_sweeps.rs:354–365`). So `Faces::of` takes the record path (`topo.rs:89–92`). That path counts every record edge, wire edges included, and every vertex. The held-topology path is not used for native Stock (source).

## 2 · Seam edges at the pin

`faces_of` lists each face once (`kernel-api/src/history.rs:82–90`). The record path's `edge_faces` uses it (`topo.rs:147–150`). `merged_topology` then deduplicates a second time when it fills each welded edge's face list (`topo.rs:600–617`).

So a seam always reaches the match as `[side]`. The match turns that into the pair `(side, side)`, which is kept as one merged edge. The `[a, b] if a == b => continue` arm never sees a seam.

**Correction to the report.** The report says: if `edge_faces` instead listed the side face twice, the seam would be skipped, and "seam removed + wire on c_bot" would pass all six counts. That cannot happen at the pin. The weld step deduplicates whatever `edge_faces` returns. My probe runs both listings, and the host fails merged edges under both: 3/2/2 against 3/3/2 bare, and 5/5/4 against 5/6/4 drilled. The native merged values are the same under both: 3/3/2 bare and 5/6/4 drilled.

## 3 · The uncredited residual

**The smallest host is one edit, not four.** Set the side seam's `vertices` from `[bottom, top]` to `[top, top]`. A pinned edge allows equal ends: "equal for a closed edge" (`brep.rs:203`). Swapping the seam's two ends works the same way, and so does retargeting the hole seam.

| Counts | Native | Host |
|---|---|---|
| Kernel faces / edges / vertices | 5 / 6 / 4 | 5 / 6 / 4 |
| Merged faces / edges / vertices | 5 / 6 / 4 | 5 / 6 / 4 |

- **Kernel counts.** The kernel counts are list lengths, so they do not change.
- **Merged counts.**
  - The seam's weld key still holds its own midpoint, so it stays a separate merged edge.
  - The top vertex now carries two edges with different face pairs, so it is not merged away.
  - The bottom vertex still ends the bottom circle.
- **Face shell and `closed`.** There is still one face shell. `closed` reads edge uses, which are unchanged (RB177's reading of `surfaces.rs:33–40`, not reread here).

The report says this residual "needs four coordinated record edits". That overstates what it takes. The row's own text is generic ("record edits that keep all six counts …"), so this one-edit host is inside the declaration. It is not an escape.

**Could an existing clause catch it?**

- **No inspect output.** No `inspect.measure` count changes. `model.edges` reports start and end from sampled curve points, not vertex ids (`engine/src/cmd/inspect.rs:969–990`), so it shows nothing.
- **No validity check.** `Body::validity` checks closure, meshing and volume sign only (`kernel-solidcore/src/body.rs:5216–5226,5290–5313`). It has no vertex-on-curve test. The inspect path asks only for closure (`inspect.rs:257–261`).
- **STL route (unverified).** If the pinned mesher snaps loop ends to record vertex points, the STL pairing and surface checks would fail this host. I did not read the mesher.
- **What would close it.** A runner check under `obs.native_state@1` (RN2 line 40) could bind the delivered record and compare its canonical edge–vertex–face incidence and vertex points with the native control's. That observable already exists, so per X69 no new row text is needed to name it.

**Is the residual wider than needed?** For a check that compares counts, no. Every host in it keeps all six counts and every measurement, so only a record or incidence comparison could tell them apart.

The phrase "every listed sample and face check" does not clearly include the mesh checks. That does not let anything pass, because uncredited faults still run every check. But the wording could read "every other check of the row". (paper)

## 4 · RB177's second escape · two material regions

A partition is a face, so `kernel.faces` rises by at least one. I modelled two variants:

- **A mid-height partition plane.** This also splits the side face. Kernel 5/5/3 against 3/3/2 bare, and 7/8/5 against 5/6/4 drilled. Merged faces 4 against 3, and 6 against 5. **Fails** both count sets.
- **An inner material region enclosed by an internal closed face.** Kernel faces 6 against 5. It is a second face shell, so `kernel.shells` is 2. **Fails** the Shells and Counts clauses.

To keep `kernel.faces` equal, a host would have to remove a real face. Every real face has area at least π/4 mm², far above 1e−6·A, so the Shells clause would fail. **Closed.**

## 5 · Hard counterexample · second seam and a vertex merge

All four variants **fail on `kernel.faces`**, which is +1. The two half faces lie on one cylinder, so merged faces union back to the native value. The merged edge and vertex counts still differ in every variant.

| Host | Kernel f/e/v | Merged f/e/v | Native | Deciding |
|---|---|---|---|---|
| Bare: side split by seam 2 ending at the existing vertices, top and bottom vertices merged (faces +1, vertices −1) | 4/4/1 | 3/1/1 | 3/3/2, 3/3/2 | `kernel.faces` (also edges, vertices; merged edges, vertices) |
| Bare: valid split (circles split at two new vertices), then one vertex merge | 4/6/3 | 3/2/1 | 3/3/2, 3/3/2 | `kernel.faces` |
| Drilled: hole wall split, hole vertices merged | 6/7/3 | 5/4/3 | 5/6/4, 5/6/4 | `kernel.faces` |
| Drilled: outer side split, outer vertices merged | 6/7/3 | 5/4/3 | 5/6/4, 5/6/4 | `kernel.faces` |

To bring `kernel.faces` back, a host must delete a real face, and that changes area, as in section 4. So no host with a face count of +1 passes. Each host here is a fixed edit to the record, the same in every state, so each verdict holds in all 592 sessions or in none. **Pass probability: 0.**

## Probe

**Measured, model only.** `~/.cache/rb205-1213/probe` is a dependency-free Rust port of `merged_topology` at `topo.rs:575–736`. It covers welding, the face union, degree merging and closed loops. It leaves out degenerate faces, pinches, apexes and split lines, because none of the records here has one. Positions and midpoints are symbols.

It runs every record under two `edge_faces` listings: the pin's, which lists each face once, and a hypothetical one that lists each use. The two listings give identical output, which is the point of section 2.

Records: native bare and drilled; the one-edit seam hosts; P20f's two hosts and its four-edit residual; the two-region variants; and the four hard counterexamples. All verdicts are as stated above. P20f's 3/3/2 and 5/6/4 native values and its four-edit residual (pass) reproduce.

```sh
cd ~/.cache/rb205-1213/probe
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo build -j 3 --offline --release
TMPDIR="$PWD/tmp" ./target/release/rb205 > out
```

| File | SHA-256 |
|---|---|
| `Cargo.toml` | `20381baec48d712676d844f59845253454c832c90a166ac431c26458da1e598b` |
| `Cargo.lock` | `354bd4591d59a39217efcef96fc7cd08e8b3b823bfb7e2d3c9ccf4b3cd96a10e` |
| `src/main.rs` | `08a89ef5016c28fb456ddd0792d416cef25b035eb93df684e847fd93a22eb5af` |
| `out` | `f591801bebb1b96eea790b4e8ec8c4627fc9a15ba61f5aa0d642baf07e2994c8` |

## RB177 findings

| RB177 item | Status |
|---|---|
| Vertex shell | Closed: `kernel.vertices` +1 (P20f model; the count source is confirmed above) |
| Wire shell, embedded wire | Closed: kernel edges and vertices, and merged edges |
| Two material regions | Closed (section 4) |
| Partition key for the mesh shells | Closed: the row states f32 bits after signed-zero normalisation, matching the pairing check |

## Not verified

- The six native values from a live SMLib run. Whether the native split stays the same for every r and H rests on source only.
- Whether `inspect.measure` succeeds on a record that has a wire or vertex shell.
- Whether SMLib's integration and the pinned STL mesher read record vertex points. This decides only whether an existing check also catches the one-edit residual host.
- `closed` for the one-edit host, which rests on RB177's reading.
- I did not rerun the draw generator. RB206 owns recomputation.
- No web sources were used.

Verdict SO121: accept 42b429b8db1486c6
