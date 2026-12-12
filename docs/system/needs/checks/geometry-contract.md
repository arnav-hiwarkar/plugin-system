# Geometry, fabrication and material review

Pass 06 started from `52a9852`. Three independent reviews covered appearance, fabrication and materials.
[Decisions D124–126](../../decisions.md) resolve the shared contracts. The six host plans specify proposed
behavior. No host, kernel, device, file decoder or third-party product passed a qualification test here.

## What changed in the product count

Use the current app tables for grades. Keep the [vector](vector-fig.md), [fabrication](cad-fab.md)
and [material](material-texture-ani.md) checks as evidence of the earlier limits.
The table below records pass 06. [Pass 10](design-contract.md#vectorcraft-products) revises
T08 and T16 after checking the editable text and isolated vector output paths.
[Pass 20](coverage.md) moves VectorCraft T06 and CADCraft A09 to loss. The same 68 rows
now give 22 buildable, 35 with loss and 11 blocked. Keep the earlier counts below for comparison.

| Host | Rows | Buildable | With loss | Blocked | Boundary that changes or preserves the grade |
|---|---|---:|---:|---:|---|
| [VectorCraft](../../apps/vectorcraft.md) | T01–18 | 7 | 8 | 3 | T03 and T04 gain source sampling and copies. Grouped symbols, clipping after effects and composited plate proof remain outside the input. |
| [CADCraft](../../apps/cadcraft.md) | A01–10 | 3 | 7 | 0 | Read exact entities and scoped annotations. Refuse manufacturing writes and checked body import. |
| [SolidCraft](../../apps/solidcraft.md) | S01–11 | 1 | 9 | 1 | S08 and S09 move from blocked to partial. See the conditions below. |
| [StencilCraft](../../apps/stencilcraft.md) | T01–09 | 6 | 0 | 3 | Stop pins a complete checkpoint for review. Cancel discards it. ST100 can preview a trace while ST089 needs editable paths. |
| [MaterialCraft](../../apps/materialcraft.md) | M1–10 | 4 | 4 | 2 | M9 counts supported baked output. MC100 still needs editable graph semantics. |
| [TextureCraft](../../apps/texturecraft.md) | T1–10 | 5 | 3 | 2 | A first hit and a bounded tool query have different costs and visibility. An empty dab batch must stay empty. |
| Total | 68 | 26 | 31 | 11 | Two grade changes in the [suite count](../../apps/README.md#checked-product-workflows). |

S08 can evaluate local sensitivity for a stated assembly model. Bind each datum to an occurrence and
generation. For a difference of independent errors with standard deviations 0.3 and 0.4 in the same
unit, the deviation is 0.5. Subtracting a shared scalar from itself cancels it. Refuse an ambiguous
reference or missing dependence assumption. A tolerance interval alone supplies no distribution.

S09 can preserve a static boundary only if an authorized decoder supplies the complete topology, trims
and exact curves. Withhold the named format until a decoder is qualified. Recovery of history, assembly
links, annotation semantics and automatic repair remain outside that grade. One bad face rejects the
draft. An open mesh cannot stand in for a native body.

D112 concerns FG091 only. A peer-visible poll cannot deliver simultaneous private reveal. That row
does not enter these six hosts. Separately, the [kind inventory](../../kinds.md) records losses for K36,
K43–46 and K48. A drawing view cannot infer a fold hierarchy. A mesh operation cannot promise to
preserve painted layers across UV changes. Pass 06 reported 90 covered and 43 with loss among 141
requirements. The [API recount](../../research/api-scope.md#checks-run) supersedes that summary.

## Workflow evidence

Regenerate the historical inventory from the repository root with
`cargo run --offline --quiet --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign`.
The local run returned 2,300 rows. Join the six prefixes on ID and compare each full name.
The [vector checks](vector-workflows.md) cover VC, [fabrication checks](fabrication-workflows.md)
cover CC, SO and ST and [material checks](material-workflows.md) cover MC and TC. Each prefix matched
100 records with no missing or repeated ID and 600 distinct proposed checks overall. Follow the linked
inventories for access and the host plans for persistence and closing tests. Only the cited manual
details and source observations have independent evidence here. A matched name does not establish
product behavior. Do not add these counts to product grades or to overlapping inference checks.

## Bounded checks run for this pass

- Divide one 64 MiB span by the 56-byte instance stride. 1,198,372 records leave 32 bytes. The next
  exceeds the span by 24 bytes. At four segments per source, 100,000 copies occupy 5,600,000 transform
  bytes and cause 400,000 segment visits. Two million need 112,000,000 bytes. Refuse before allocation.
  A 2,048 square source at 16 bytes per pixel fills the same default span. One more column exceeds it.
  These are separate byte checks. Both allocations and expanded work must also fit the run.
  For a host test, repeat red and blue source paths in alternating order. Remove only the blue
  paint row while preserving every path and transform. Refuse the result before drawing any red copy.
- Take the four oriented triangles 123, 032, 013 and 021. Count two opposite uses per undirected
  edge. Of 16 independent face reversals, only the original and global reversal passed. Check outward
  orientation separately. Each single deletion and each single duplication failed. Add a second copy
  replacing 1, 2 and 3 with 4, 5 and 6. Every edge still passes. At vertex 0, connecting the other
  two vertices of each incident triangle reaches only three of six neighbors from one start. Reject
  the split fan. These combinatorial checks leave spatial intersection and tolerance to the kernel.
- Compare flood fill against local unions followed by cross-tile unions, labeling each foreground
  component by one plus its minimum row-major index. Enumerate all 512 binary 3 by 3 masks, four axis
  wrap choices, four or eight neighbors, a cut on both axes after index zero or one and two boundary
  orders by first endpoint. All 16,384 comparisons agreed. Both calculations share the neighborhood
  rule. Larger tiles, memory pressure and CPU and device agreement still need tests.
- The [material counterexamples](material-workflows.md#counterexamples-from-the-contracts-and-snapshots)
  check all 64 partitions of seven fixed steps, loss of integer identity in f32 and overflow of the
  one-based u32 label.
- Parse checks accepted eight Rust fragments in the SDK. Extract the C definitions from
  [the engine](../../engine.md) from `CraftPlane` through `CraftBytes`. Nine C11 static assertions
  passed on x86_64 Linux. In bytes, `CraftPath`, `CraftContour`, `CraftAnchor`, `CraftInstance`,
  `CraftCurve`, `CraftFace` and `CraftLoop` measured 24, 16, 56, 56, 32, 40 and 8. The offsets of
  `a` and `ty` in the placement were 8 and 48. SDK compilation, cross-target encoding, live editing,
  cancellation, undo and reopen remain implementation proofs.
