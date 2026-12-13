# RB177 · SolidCraft SO121 round 5 correctness review

13 December 2026 UTC (22:33–22:50) · SG1/SO-R1 · independent source review and Rust model · reviewer Claude Opus 5.5 (high)

**Reject.** RB170's cavity is closed: a sealed void is a second face shell, and the new count check fails it on the exact body and on every mesh. The 1e−6 tolerance is feasible by the pinned source. The mesh routes enforce manifold edges and consistent winding. But the new clause counts only **face** shells. The pinned record also holds **wire** and **vertex** shells inside a material region. A host that leaves one inside Stock passes every case, held clause and null with probability **1**. The row neither rejects that fault nor declares it uncredited.

**Reviewed input.** `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` printed `e63a4a36714f0537` for [line 65](P20-solidcraft-gates/solidcraft.tsv#L65). The [manifest](P20-solidcraft-gates/gates-solidcraft.tsv) agrees. I read the committed [report](P20-solidcraft-gates/report.md) Round 5 section and no writer scratch. App citations are under `crates/` at SolidCraft `979804475607c41c923b03001259d636a620a88f` (checkout HEAD `2979eefe299d`), read with `git --no-lazy-fetch show`. `solidcore/` paths are the vendored kernel at the same commit.

## Finding · Wire and vertex shells pass the Shells clause

**Source.** A record shell is one of three kinds: `Faces`, `Wire` or `Vertex` (`solidcore/crates/solidcore-record/src/brep.rs:111–124`). "An open shell, a wire shell or a vertex shell lies in one region and is listed by that one only" (same file, `:98–102`). A `Faces` shell can also carry embedded wire edges (`:116–119`).

- `kernel.shells` is `Body::shell_count`, which is `face_shell_count` (`kernel-solidcore/src/body.rs:5315–5320`). That filter keeps only `Shell::Faces` (`kernel-api/src/topology.rs:466–472`). A wire or vertex shell is not counted.
- `closed` is false only when some edge has exactly one use or there is no material region (`kernel-solidcore/src/surfaces.rs:33–40`, `doc/src/eval.rs:569–595`). A wire edge has no face use, so `closed` stays true.
- Volume and area come from the integration over material regions and their boundary faces (`kernel-solidcore/src/measure.rs:58–105`, `solidcore/crates/solidcore-ops/src/measure.rs:198–206`). A wire or a point adds neither.
- The STL path meshes faces (`io/src/lib.rs:2484–2496`). A shell with no faces adds no triangles (source reading; not run).

**Wrong host.** Keep F1–F3, names, participants, hits, history, reuse and files correct. Let the Cylinder or Hole evaluation leave one isolated vertex shell inside Stock's material region. For example, put it on the axis at depth 1.25 mm below the top, the centre of RB170's void A. A wire shell (one stray edge there) behaves the same.

| Clause | Result |
|---|---|
| Shells, exact body | `measured_by` smlib, `closed` true, `kernel.shells` 1, V and A exact. Pass. |
| Shells, every mesh | No added facet. One shell, pairing intact, positive volume. Pass. |
| Shape, faces, name and cut | Cylinder line, radius, caps, roles, inner wall, floor and resolved name unchanged. Pass. |
| Classification | Samples sit at radii 0, 0.49 and 0.51 mm, depths 0.01, 0.99 and 1.01 mm. None is at depth 1.25 mm. Pass. |
| Files, reload, X69, history | JSON saves no model. Kept-model adoption carries the same faulty body, and every check above passes again. Pass. |

The fault does not depend on the draw, so it passes all eight admitted draws and every fixed control with probability 1.

**Why it is outside the row.** The reject list names "extra closed shells of either orientation". A wire or vertex shell is not closed. The new residual covers faults "on the single outer shell". A separate shell inside the material is not on it. X70 asks the row to enumerate each fault axis or declare it uncredited. The pinned record makes shell kind an axis with three values, and the row enumerates one.

**Model check.** `exact_section` in the probe applies the pinned rules above to six records. The vertex shell and the wire shell both **pass** at C1 drilled (A 537.212344 mm², V 941.692398 mm³) and at D0mm far (A 16,874.821988 mm²). RB170's void fails on `kernel.shells`. An open sheet shell fails on `closed`. This is a model of the source rules, not a SolidCraft run.

**Second escape (hypothesis).** The record allows two material regions to meet over a face (`solidcore-record/src/brep/part.rs:19–36`). Measured area leaves out "a partition between two material regions" (`solidcore-ops/src/measure.rs:200–204`). Total volume is unchanged. So a Stock split into two fused material regions keeps `closed`, V and A. Whether it stays one face shell depends on how the record groups a partition with the outer faces. Whether the mesher writes the partition depends on the mesher. I could not run either. Exported states would catch it if the partition is meshed: its edges have three uses. Walk states have no export.

**Smallest fix.** Inspect.measure already reports `kernel.faces`, `kernel.edges` and `kernel.vertices`. These count every record edge and vertex, wires and vertex shells included (`topology.rs:425–447`, `measure.rs:42–50`). Require them, and the merged `faces`, `edges` and `vertices`, to equal the pinned native control's values for bare and for drilled Stock. Those counts do not depend on r or H across the held domain, because the cut stays inside the top cap and above the bottom (H ≥ 1.5 mm). That closes wire shells, vertex shells, embedded wires and partitions. Or declare "wire and vertex shells, embedded wires and partitions between material regions" uncredited. The X70 catalogue should keep the vertex-shell host as a control.

## Questions from the brief

**1 · Non-manifold shells.** On the mesh routes, "paired opposite edges once each after signed-zero normalization" demands one use in each direction per edge. That excludes edges with four uses, T-junctions and mixed winding. It applies to exports and, by "Repeat edge … checks", to the import. The shell partition then separates parts that touch only at a vertex. Probe results on STL bytes:

| Mesh | Pairing | Shells | Clause |
|---|---|---|---|
| Two cubes sharing an edge | fails | 1 | fail (pairing) |
| Cube with a T-junction on top | fails | 1 | fail (pairing) |
| Same, T vertex also used by the side | holds | 1 | pass (a correct mesh) |
| Two cubes sharing a vertex | holds | 2 | fail (count) |

On the exact body no clause requires manifold edges. `closed` checks only single-use edges. A void that touches the floor along an edge stays one face shell in a non-manifold record. That fault is inside the declared residual only as worded ("on the single outer shell", area and volume within tolerance). At export states the pairing check catches it.

**2 · Tolerance.** Feasible by source, unmeasured. The writer cites the requested accuracy, 1e−8. The pinned SMLib doc states the achieved accuracy: "Analytic primitives then come out within 2e-7 of their closed forms" (`smlib/src/measure.rs:7–9`). So 1e−6 leaves a **5-fold** margin, not 100-fold. Pinned tests use the same bounds: 1e−6 relative for revolved volumes (`engine/src/tests.rs:1696–1700`) and 2e−7 in a Boolean test (`engine/tests/unit/boolean_regression_tests.rs:4136–4140`). The drilled Stock is not a primitive. The live control (X70(6)) must show it. The reference areas match the measured definition: measured area is the material boundary with partitions excluded (`solidcore-ops/src/measure.rs:200–204`).

Over 565 modelled states (C1–C4, C6, C7 and the 16 drawn designs; C5 not modelled) reference A runs from 217.755242 mm² (D4in flip) to **19,178.359419 mm²** (D4mm far). The upper value equals the report's. So 1e−6·A runs from 2.18e−4 to 0.019178 mm². The host can scale a fault to the state, so the residual holds in every state. Largest faults that stay inside it and below the mesh vertex tolerance of 0.0001 mm:

| Dent shape | Bound per state | Range over states |
|---|---|---|
| Flat pocket, depth 1e−4 mm | Radius ≤ min(1e−6A/(2πδ), √(1e−6V/(πδ))) | 0.347 to 24.9 mm (geometry caps it at r) |
| Flat pocket, depth 1e−5 mm | Same | At least 0.39·r in every state |
| Smooth spherical dent | Depth ≤ √(1e−6A/π) | 0.0083 to 0.078 mm |
| Octahedral cap dent (report's shape) | Half-size from area and volume | 0.0122 to 0.114 mm |

A smooth dent deeper than 1e−4 mm also needs the mesher to place no vertex inside it. That is not verified.

**Against X70(2).** The row's δ is 0.255 mm, a band on the signed C7 cross-gap slice of the input. The residual is a band on the output, not the input. In depth it is narrower than δ: at most 0.078 mm, and 1e−4 mm for flat pockets. Laterally it is not narrow. A pocket 1e−5 mm deep can cover 15% of the cap in every state and the whole free cap in many. The row's wording is precise and honest. The report's line "a cap dent of half-size 0.15 mm is still caught; a smaller one may not be" describes the octahedral shape only. It should say that shallow faults can be millimetres wide.

**3 · Mesh export and import.**

- **Writer dropping degenerate triangles.** The pinned writer drops only facets whose corners collapse in f32 (`io/src/lib.rs:1599–1629`). The probe shows an added collapsed facet leaves the bytes unchanged. Any other drop changes the bytes, which the row compares with `stl_binary` at the pin. Fail.
- **Reader flipping one face on import.** The row compares `Body::triangle_mesh` with pinned `read_stl`, exact weld and `finish_mesh`, preserving orientation. Fail. The repeated pairing check also fails it.
- **Reader welding within a tolerance.** The pinned reader merges only bit-equal coordinates, after signed-zero normalization (`kernel-solidcore/src/meshbody.rs:186–197`). A larger weld changes the triangle mesh whenever two distinct vertices fall inside it, and the comparison fails. A weld smaller than every vertex gap in the sampled meshes is invisible. The pinned exporter already welds at max(1e−6·size, 1e−7) mm (`io/src/lib.rs:1563–1572`, `geom/src/mesh.rs:38–40`). Only bare cylinders are imported (P(3)), with no thin wall. Thin-wall merging is therefore an unsampled-shape fault, which the row already leaves uncredited.

**4 · History (X71).** The pin's registry has these history-like commands: `edit.undo`, `edit.redo`, `edit.checkpoint`, `edit.restore_checkpoint`, `file.revert_saved`, `doc.recover` with `doc.recovery_list` and `doc.recovery_discard`, six `timeline.*` marker commands, `form.prototype.undo` and `form.prototype.redo`, `body.remove_history`, `component.*_history`, `component.revert_position` and some view reopen commands. Undo and Redo are single-step: each pops one entry (`engine/src/cmd/edit.rs:396–426`). The row's inventory matches RB170's. `body.remove_history` drops a body's feature history and is a model edit, not an undo history. The rest concern other objects. The Shells clause runs at the first delivery after every issued Undo, Redo, restore, open and revert. It also inherits the wire and vertex shell gap at each of them.

## Hard counterexample · seam split in the exported mesh

| Case | Result |
|---|---|
| Split by index only, bit-identical f32 coordinates | STL bytes identical to the welded export (FNV `e1f9d417723f41a9` both). One shell. Pass, and nothing in the file differs. |
| Top rim duplicated 1 ulp outward | Pairing fails. Two shells (156.631503 and 783.157150 mm³). Fail. |
| Side seam recomputed at 2π (sin 2π ≠ 0) | Pairing fails. Fail. |

STL carries no vertex indices. A split whose duplicate vertices have equal bits cannot be seen in the file. It is not a wrong export. A split whose duplicates differ fails both pairing and the count. The row should say the partition keys edges by f32 coordinate bits after signed-zero normalization, as pairing does. Otherwise a runner might partition the bound pre-write indices, and the result would depend on the host's internal welding.

**Correct pinned exporter.** It welds each body and retries smaller welds until the f32 mesh has no single-use, over-used or flipped side (`io/src/lib.rs:1489–1541`). For Stock that should give one closed shell, because the side, caps, hole wall and floor all meet along edges. If every retry fails, the export still succeeds with a warning and writes the unwelded mesh (`lib.rs:1541`). A correct host would then fail the row. Only the live control can show which happens. Separately, a zero-area facet that survives f32 gets a zero normal (`lib.rs:1615`), which the row's unit-normal check would reject. That risk is carried from Round 4 and is unmeasured.

## RB170 closure

| RB170 item | Status |
|---|---|
| Void A and void B, inward | Closed. Each is a second closed face shell, so `kernel.shells` = 2. The probe gives two mesh shells (inner volume −0.004500 mm³). |
| Same void wound outward | Closed. Two shells. |
| "A claim covering all other exact shape errors would need a stronger invariant or a stated residual" | Partly closed. The residual is stated, but shell kinds other than closed face shells escape it (finding above). |

## Pins and citations

The seam pin is `fbbba21c490a`. At that commit `kernel-solidcore/src/measure.rs`, `engine/src/cmd/inspect.rs`, `engine/src/schema/inspect.rs`, `kernel-api/src/topology.rs`, `kernel-solidcore/src/surfaces.rs` and `kernel-solidcore/src/meshbody.rs` are byte-identical to the row pin. `body.rs` differs: `shell_count` is at 5222–5226 there, as the report says. `io/src/lib.rs` is 10 lines earlier there (`stl_binary` at 1589, not 1599). The row cites the row pin, so no cited line is wrong. Minor: `measure` runs from 20 to 56, not 20–53. The cited range still holds `shells`.

## Probe

Model only. It does not run SolidCraft, SMLib or the runner. Its tessellation is my own, not the pinned mesher. Built under `~/.cache/rb177-1213/probe` with `TMPDIR` and `CARGO_TARGET_DIR` inside it, `cargo build -j 3 --offline --release`, run as `./target/release/rb177 > out`. No dependencies.

| File | SHA-256 |
|---|---|
| `Cargo.toml` | `833d48465be47fc8c1b94982c70f15965cc506267ed6b207e190cc13d65c7e3f` |
| `Cargo.lock` | `055569eb34cebea6b928db438f9be0f545642cf9ed8911751c04c8dc913f11da` |
| `src/main.rs` | `4e05b646924ccf1be495b4de699d84779df9c089cd19cad74668289e6d737a63` |
| `out` | `48d5458051a623d0ea8d1e24d66fa85fe989397601827bdcfbea2a17bd3615e3` |

**Not verified.** I did not rerun the draw generator. The draws come from the report transcript, and RB171 and RB178 cover recomputation. An admitted draw exists per that transcript, with all eight pairs on attempt 1. Also unverified: the live SMLib error on drilled Stock; that the pinned kernel reports one face shell for correct drilled Stock; the pinned mesher's behaviour on partitions and shallow dents; and whether `inspect.measure` succeeds on a body with a vertex shell. The record schema and the measure code give no reason for it to fail. No web sources were used.

Verdict SO121: reject e63a4a36714f0537
