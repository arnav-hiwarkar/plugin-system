# W1 · CAD and solid modeling joins

All **300 selected rows** changed. Each has a new operation list, seam set, UI, refusal, saved state, native comparison and acceptance check. Only CC048 requires a policy-blocked operation for the chosen workflow. Its vault lease needs network access. The other 20 formerly blocked cases either have a local workflow or need host development.

[CADCraft](W1-joins/cadcraft.tsv) · [SolidCraft / SOLIDWORKS](W1-joins/solidcraft.tsv) · [SolidCraft / Fusion](W1-joins/solidcraft-fusion.tsv) · [Pinned seam register](W1-joins/seams.tsv)

| Study | Changed | Scope changes | Status changes | Distinct shapes before → after | Repeated nulls before → after |
|---|---:|---:|---:|---:|---:|
| CADCraft | 100/100 | 76 | 30 | 7 → 98 | 94 → 0 |
| SolidCraft / SOLIDWORKS | 100/100 | 95 | 52 | 10 → 100 | 92 → 0 |
| SolidCraft / Fusion | 100/100 | 95 | 26 | 9 → 100 | 92 → 0 |

## What counts as evidence

I matched each selected ID to its name, workflow, needs, access and source in the [original CADCraft](../../../redesign/apps/cadcraft.tsv) and [SolidCraft](../../../redesign/apps/solidcraft.tsv) inventories or [additions](../../products/additions.tsv). The Fusion set includes 28 SO IDs. The studies and their access limits define the task. Product links preserve their provenance. I did not re-grade product pages. Numerical fixtures, comparison procedures and expected results are proposals.

I read native sources with `git --no-lazy-fetch -C <repo> show <rev>:<path>` at CADCraft `8273ef22d617` and SolidCraft `fbbba21c490a`. A seam identifies a usable native step or the boundary where an adapter would have to connect. It does not establish SDK availability. The [SDK](../../sdk.md), [kinds](../../kinds.md), [CAD API](../../document-api.md#711-cad), [CADCraft offer](../../apps/cadcraft.md) and [SolidCraft offer](../../apps/solidcraft.md) distinguish the proposed API from current code. Operation names follow the validator's lowercase spelling. A named kind can coexist with a missing host capability. Counts of missing operations count occurrences, including several gaps on one row.

- **Partial** means a material part of the chosen workflow has a native route. **Paper** means a defining capability such as a solver, setup model or same-transaction reactor still needs design. **Host-only** identifies a prerequisite the host must own, such as drawing-wide lock enforcement, scan input or exact solid measurements in CADCraft. No row claims measured execution.
- A file batch is a series of individually reviewed inputs, private drafts and broker outcomes. A workspace read gives no authority over another design. Each adopted edit has one target. Scripts require an admitted interpreter and typed effects. CC064 and CC097 remain paper. The template test uses permitted commands and arbitrary generated code must be refused. CC066 covers writing an inert file only.
- A panel or event may propose a change. Only the granted command adopts it. An after-commit hook cannot replace the withheld reactor. Jobs that produce plans need a reviewed consumer. A job or event entry in a row describes part of a workflow, never authority for an event to start a job.
- Apply [A2.7 and A2.8](A2-families.md) to every relevant test. Bind picks to revision, path, configuration, lineage, frame, units, kernel and tolerance. Rebuild affected exact features in order on scratch and reject new failures or ambiguous successors. Undo restores dependencies together. Retire a referenced face and recreate a lookalike as a negative control. Reject a final writer consuming a previous generation or display mesh in an exact slot. Reopen the actual artifact and inspect the values in the row. For a mesh sink compare geometry at the selected error budget. For missing native functions the comparison pairs a native projection with an independent fixture, with no claim of a native solver or timing result.

## Where the routes coincide

The only exact repeats within a study are CC064/CC097 and CC089/CC142. The first pair needs the same scoped drawing reader, command runner and save path. One expands a template and the other consumes a chosen script with per-file failure accounting. The second pair imports local definitions, places symbols and derives table rows. Unit conversion tests the discipline library and keyed counts test the local item catalog. CC067 samples moving text to a chosen layer across files and CC074 samples a BOM utility. These are explicit probes of suites, with no claim to cover every command.

The wider shared patterns are deliberate. Both SolidCraft studies use one feature kernel. Gear products can share a tooth profile while requiring different axis placement, phasing, section correspondence or swept geometry. A CPU field solver needs a named domain, coefficients, boundary conditions and a result projection. It has no reason to replace the part. A station or setup workflow needs revisioned fixtures and frames. The API defines `setup` and `cad::Toolpath`, but the pin lacks the corresponding CAM setup model. `cad::manufacturing` covers typed datum and tolerance records only. Drawing GD&T is a partial source for PMI and cannot by itself certify a semantic model export.

## Native seams and integration notes

The register retains all 245 canonical entries at the validation snapshot. It adds **34 CC and 108 SO** rows, all referenced. Each has its exact path, symbol, pin, contract and risk. Merge by seam ID and keep newer unrelated entries from other workers.

| IDs | Native routes |
|---|---|
| CC-11–24 | Purge, reference path and reload, insert and attributes, burst, definition import, layout, viewport, image, text, table, layer and draw order |
| CC-25–39 | Polyline creation and replacement, chain stations, offset, association updates, polyface records, extended data, layouts, definitions, primitive records and extraction |
| CC-40–44 | Existing table, block usage, controlled drawing read, native save completion and DXF writer |
| SO-15–24 | Command registry, key binding, combine, sketch points and splines, airfoil import, solve, lettering and sketch DXF |
| SO-25–38 | Configurations, effective rules, parameter changes, placement, active paths, joints, BOM, metadata, history, visibility and selection |
| SO-39–51 | Exact and mesh sections, measures, material and appearance, flat views, sheets, projected lines, GD&T and drawing exchange |
| SO-52–65 | STEP, mesh, GLB, thumbnail, save, scan input and deviation, gears, cables, fasteners, overlap, undo, adoption and dispatch |
| SO-66–83 | Units, sketch edits, thread parsing, spline fitting, STEP input, STL, bounds, spatial lines, combine placement, feature insertion, parameter graph and exchange, projected wires, DXF, spatial splines and patterns |
| SO-84–99 | Edge names and curves, linked components, drawing dimensions and frames, sheet sketches, connection, design links, pose, hover, camera render, text and OBJ/SVG |
| SO-100–116 | Native joint cuts, patterns, splits, holes, sweep, loft, scale, cell field, coil, revolve, emboss, extrusion, mesh conversion and section stacks, scan placement and helix twist |
| SO-117–122 | Named face, edge and vertex lookup, anchored projection, face appearance and DXF input |

Two existing descriptions changed. **CC-10** in `crates/engine/src/assoc.rs:183` caches candidates sorted by x for repeated lookup in one space. CC-29 updates dimensions and hatches after a native command. No guest reactor follows from either. **SO-03** in `crates/doc/src/project.rs:2643` accepts indices already supplied by its caller. SO-120 resolves an anchor before projecting those indices. SO-117 in `crates/doc/src/name_lookup.rs:2086` locates a face by owner, name and witness. A lookup hit still needs the unique lineage and generation checks. SO-39 may fall back to mesh sections. Refuse that fallback where an exact section or face correspondence is required.

## R4 recheck

The [published sample](R4-notes-cad-review.tsv) contains **24 IDs**, eight per study, with 96 checks. The brief says 18 without identifying a subset. I rechecked all 24 against their study workflow, operation class, native route, status and no-op outcome. R4 found 4 + 6 + 4 = 14 rows with a wrong cell. **My design recheck finds 0 of 24 still wrong under those criteria.** This is a self-review of the mappings. The validators cannot judge semantic fit, and no host behavior was executed.

| ID | Prior route or concern | Revised route and distinguishing observation |
|---|---|---|
| CC064 | Generic job omits script execution | Paper, typed template and missing script batch. Two filename-specific notes must appear. |
| CC067 | Pick command with no files | Reviewed folder batch moves two notes onto NOTES and leaves lines alone. |
| CC092 | Blocked external service | Host-only scan input, bounded native helper and native outline/mesh outputs. Area 6 and top z4 distinguish an empty result. |
| CC096 | Single drawing checker | Per-file purge at CC-11/41 with read and save at CC-42/43. Both unused layers disappear and both backup hashes restore. |
| CC102 | No path or content proof | CC-12/13 remap and load the selected xref. Both parents show B's unique circle. |
| CC112 | Snap cache used as associativity | CC-05/06/25 resolve picks and create one rotated rectangle of signed area 25. |
| CC114 | Unrelated block identity | CC-26/34 add one vertex at width 4. Each half has bulge tan(π/8) and the signed sweeps total π. |
| CC119 | Pointer command alone | Membership event produces a proposal. The inserted tag stays empty until approval, then reads 2 of 1,2,3. |
| SO038 | PMI read for machining | Paper, missing setup hierarchy. Two assignments on A and one on B, with B alone stale after its fixture changes. |
| SO052 | CAM output for configuration | Rules, parameter draft and native configuration rows. Approved width 120 coexists with base 80. Conflicting 90 fails. |
| SO072 | Assembly edit and unchanged BOM | Paper, inverse forming from die and material. The inextensible half-cylinder develops to area 10π. No-op has no blank. |
| SO108 | Live ordering blocked | The study asks for local preview only. Paper supplier matching shows two local M6 results and an unsent summary. Account and quote submission remain refused. |
| SO110 | Feature and STEP output | Paper, section and material read plus missing EM solve. A 1 A ideal long conductor gives 20 µT at 10 mm. No-op has no probe. |
| SO148 | Occurrence edit and unchanged BOM | Read-only reverse lookup over SO-04/28/29 yields A/P and B/P, excludes suppressed C and drops B on revocation. No-op returns no paths. |
| SO153 | New feature and changed shape | SO-05/27/06/63/64 group three edits. Require one affected rebuild, volume 24 equal to eager results and one undo. Undo grouping alone cannot prove evaluation count. |
| SO164 | Blocked external service | Picked CSV, SO-18/19 planar and spatial point commands, one private batch. Three points versus zero and atomic refusal on a bad last row. |
| FU109 | Generic placement | Captured position at SO-93 with joint validation restores A from 30 to 10 while B stays at 20. |
| FU112 | Feature and topology | Keymap asset, SO-15/16 registry and host conflict check. One invocation versus zero. Binding grants no command authority. |
| FU119 | Solid feature without file access | Picked file and SO-20 sketch fit. The rotated 100-unit chord maps the test point to (0,55). |
| FU121 | Coil treated as a sketch wire | A spatial sketch route with a missing helix operation. Derive height 12 and test positive quarter turn at (0,2,1). |
| FU135 | Topology comparison on STL | Mesh writer and explicit transforms. Decoded extents must be 6 by 4 by 8. |
| FU151 | Feature without insert authority | Command plus exact feature plan. Six hooks, then six separately approved recesses with 3 mm remaining. |
| SO012 | Machining solver for OBJ | Paper setup frame plus native OBJ output. World point (10,3,0) must decode as local (3,0,0). |
| SO019 | Placement edit and unchanged BOM | SO-75/17 resolve placed operands and run Combine. A square through-cut leaves volume 960 and ten faces versus 1000 and six. Tool unchanged, retired input refused. |

## Validation

From plugins-home at `7d81926`, the offline build and both pairs of checks exited successfully. The merged directory was a scratch copy of the canonical TSVs overlaid with these four TSVs. Both runs printed the same three study rows and seam count. Remaining studies in the draft-only run were pending by design.

```sh
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
tools/xtask/target/debug/xtask joins docs docs/system/plan/work/W1-joins
tools/xtask/target/debug/xtask seams docs/system/plan/work/W1-joins ..
tools/xtask/target/debug/xtask joins docs ~/.cache/w1-1213/merged
tools/xtask/target/debug/xtask seams ~/.cache/w1-1213/merged ..
```

```text
study                 rows paper partial blocked host-only verified missing_operations acceptance_without_null distinct_shapes repeated_nulls
cadcraft               100    25      69       1         5        0                105                       0              98              0
solidcraft             100    48      52       0         0        0                106                       0             100              0
solidcraft-fusion      100    20      80       0         0        0                 65                       0             100              0
seams  387  verified
```

The seam check verifies symbol presence at the pinned revision. I also compared ID sets, checked each row for duplicate operations, seams and compute tokens, and verified that every added seam is used. No app build, launch, test fixture execution, external publication or project note changes.
