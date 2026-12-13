# RB206 · SolidCraft SO121 round 6 recomputation

13 December 2026 UTC · SG1/SO-R1 · bounded recomputation

## Candidate identity

`xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` printed `42b429b8db1486c6`. I compared the candidate study with the installed study at `docs/system/plan/joins/solidcraft.tsv`: all 100 other rows are byte-identical; SO121 is the only changed row.

## Draw replay

I built a dependency-free Rust probe at `/home/ash/.cache/rb206-1213/probe` with `cargo build -j 3 --offline --release`, then ran it with `TMPDIR` and `CARGO_TARGET_DIR` inside `/home/ash/.cache/rb206-1213/`. The probe prints all 17 generator words for each design before its specification. For every draw it prints both designs, and reports one attempt. All eight seeds, 16 specifications, class orders, spare E draws and swap indices match the Round 6 transcript in `report.md`. The full 272-word replay is `/home/ash/.cache/rb206-1213/out`.

The checked artifacts have these SHA-256 values:

| Artifact | SHA-256 |
|---|---|
| `probe/Cargo.toml` | `191d2b7fd4b5227ce8b7d6b865be12a1c039382d25ed059dc274c816f3835729` |
| `probe/src/main.rs` | `4da5a6802d82c2b42785634fc0462404928df207b39f710f4ea315f65581f0c5` |
| `out` | `d8f54a0581d2ad4d1596fb32ec48b85fa2e943ba292fa9346380322728bfdde8` |

## Counts clause and ablations

At SolidCraft pin `979804475607c41c923b03001259d636a620a88f`, `BodyTopology::{face_count,edge_count,vertex_count}` reads full record lists and `shell_count` counts every shell; `face_shell_count` filters to face shells (`crates/kernel-api/src/topology.rs:424–472`). `measure` reports those kernel counts and `merged_topology` counts (`crates/kernel-solidcore/src/measure.rs:20–56`). The record types include `Faces`, `Wire` and `Vertex` shells (`solidcore/crates/solidcore-record/src/brep.rs:98–125`), and each edge stores its endpoint vertex ids (`brep.rs:190–210`). `merged_topology` traverses record edges, welds vertices by position and edges by endpoints and midpoint (`crates/kernel-solidcore/src/topo.rs:575–736`). These source facts support the report's modeled outcome: a vertex shell increments only kernel vertices; wire edges affect kernel and merged edge counts; retargeting real vertices can leave kernel counts unchanged while reducing merged vertices.

The report's model gives native bare counts of kernel and merged `(faces, edges, vertices) = (3, 3, 2)` and drilled counts `(5, 6, 4)`. Its ablation table is internally consistent with the pinned counting logic: removing the full Counts clause lets the vertex and wire shell hosts pass; kernel counts alone miss the vertex merge compensated by a stray vertex; merged counts alone miss the vertex shell; the seam-out/wire-in/two-merges host remains an explicitly uncredited residual. The material-region partition changes face counts in the model. The report itself marks its shell behavior and native count values as model-only or unverified.

The six live native-control values were not independently verified here. The pinned source defines the counting behavior, but does not establish the SMLib control's actual topology counts or their invariance over all admitted dimensions. The row makes a differing native count block credit; this remains a limit for the live runner.

## Earlier figures checked

My probe recomputed the C1 drilled reference at `r=5 mm`, `H=12 mm`: `V=941.692397913541 mm³` and `A=537.212343763855 mm²`. It also recomputed the RB170 half-size `0.15 mm` void deltas: `ΔV=0.004500000000 mm³` and `ΔA=0.155884572681 mm²`; the second shell gives `2` against the required `1`. The report's third cited figure, 780 verified seams, reproduced with `xtask seams docs/system/plan/joins ..`.

The `shell_count` function at candidate pin lines 5316–5320 matches the seam pin's lines 5222–5226. Both return `1` for mesh bodies and otherwise call `face_shell_count`, confirming the reported 94-line source offset without a semantic change.

## Limits

I did not run the pinned app or SMLib, independently enumerate the 592 histories, or recompute the STL checks and all fixed-control outcomes. I did not verify the live six-count control values. These are limits of this recomputation; I found no draw replay mismatch, changed non-SO121 row, or contradiction in the model figures I checked.

Verdict SO121: accept 42b429b8db1486c6
