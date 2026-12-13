# AP10 · CAD second-source study

**Decision: preserve the current CADCraft and SolidCraft plans.** The 40 cases add CAD-specific workflows, but no family appears in five or more independent products without a serving SDK operation. SolidCraft's custom features do regenerate when upstream features change. Its plan includes an exact rebuild route and a cited native rebuild seam. No new first-kit capability is indicated by this sample. This is planning evidence, not compatibility verification.

## Sample and overlap

| Host/source | Cases | Product identities | Exact-name overlap with all selected product rows | Feasible on paper | Feasible with named loss | Blocked |
|---|---:|---:|---:|---:|---:|---:|
| CADCraft / FreeCAD workbenches and Addon Manager | 20 | 20 | 0/20 | 13 | 5 | 2 |
| SolidCraft / Onshape custom features and App Store | 20 | 20 | 0/20 | 9 | 6 | 5 |

**Measured overlap.** Compared each TSV product string, case-insensitively and exactly, against the 2,400 selected product rows in `target/research/selected-products.tsv`. All matches were absent. This checks the source samples against the selected rows, not every product ever published. Case IDs and grades are in the accompanying TSVs.

**Falsifiable family counts.** Reproduce from the `workflow` column by assigning each row its primary task family:

| Host | Family | Cases |
|---|---|---:|
| CADCraft | Parametric geometry and domain features (FC004–006, FC014–015, FC018) | 6 |
| CADCraft | Assembly placement and constraints (FC002–003, FC008, FC016–017) | 5 |
| CADCraft | Simulation, manufacturing and result plotting (FC010–012, FC019) | 4 |
| CADCraft | Exchange and rendering (FC007, FC013) | 2 |
| CADCraft | Fastener insertion, interactive manipulation and package management (FC001, FC009, FC020) | 3 |
| SolidCraft | Custom feature geometry and upstream regeneration (SC001, SC011–018) | 9 |
| SolidCraft | App Store connected engineering services (SC002–008) | 7 |
| SolidCraft | Geometry exchange and manufacturing/inspection (SC009–010, SC019) | 3 |
| SolidCraft | Feature language authoring and publication (SC020) | 1 |

These primary family assignments are exclusive and sum to 20 for each host. IDs make the grouping reproducible from the TSVs. No family absent from the SDK reaches five independent products in this sample.

## What the sources add

**FreeCAD.** The public documentation defines workbenches as collections of tools and describes the Addon Manager as an installer for workbenches, macros and preference packs. The workbench sample covers assemblies, exact feature generation, sheet metal, BIM, FEM/CFD, CAM, rendering and plot output. These map to offered CAD document operations, `cad.feature`, jobs, tables and import/export. `FC020` is a package installation workflow; the proposed kit intentionally has no guest install/update operation, so it is blocked. The FreeCAD general add-on descriptions establish categories, not current operation details or add-on behavior. [FreeCAD add-on types](https://github.com/FreeCAD/FreeCAD-documentation/blob/main/wiki/Addon.md) · [Addon Manager guide](https://github.com/FreeCAD/FreeCAD-addons/blob/master/Documentation/Installation/Addon-Manager.md)

**Onshape.** The public FeatureScript guide describes custom features as executable elements in Part Studio history: they run on insertion, parameter change, upstream modification/deletion/suppression, and rollback-bar movement. Feature types can wrap native operations or generate a whole part. Custom tables run after regeneration. The docs also describe versioned Feature Studios and linked module reuse. These workflows fit SolidCraft's proposed `cad.feature`, `features.rebuild`, table and versioned source operations. App listings add CAM, simulation, part sourcing, layout, PLM and inspection tasks, but most rely on remote services or data. Those remain blocked under the kit's no-network rule. [Feature types](https://cad.onshape.com/FsDoc/feature-types.html) · [FeatureScript introduction](https://cad.onshape.com/FsDoc/intro.html) · [custom feature help](https://cad.onshape.com/help/Content/PartStudio/add_custom_features.htm)

### Hard counterexample: regeneration

An Onshape custom feature reruns when an upstream feature is modified, deleted or suppressed. It may resolve its queries against the new Part Studio context, so a feature that works on initial insertion can produce changed geometry or an error after an upstream edit. This is a real workflow that a one-shot geometry generator would miss. SolidCraft's plan **does have a regenerating feature seam**: `cad.feature` is an editable feature-tree processor, `features.rebuild` is a named operation, and the plan explicitly says exact rebuild occurs after dependencies change. The host seam ledger's `SO-06` identifies `rebuild_on_kernel` as native feature-history rebuild. This is covered at the plan level; running the actual regeneration contract is unverified.

## Trace and decision by host

| Host | Source evidence → user workflow | SDK operation → app seam and permission | Decision and falsifier |
|---|---|---|---|
| CADCraft | FreeCAD workbench docs/listings → model and assembly edits, fabrication preparation, analysis and plotted output. | `cad.feature`, `element.object@1.0`, `job@1.0`, `io.exporter@1.0`, `doc.checker@1.0`; CAD seam IDs `CC-01`, `CC-04`, `CC-09` in `A2-joins/seams.tsv`. Document edits use `document.edit`; selected input reads use `document.read`; file outputs need `files`. Solver launches and add-on installation are refused. | No family at the five-product threshold lacks an operation. Keep the current plan. Falsifier: identify five independent current add-ons with one absent task family and no listed operation, backed by public descriptions. |
| SolidCraft | FeatureScript docs and app listings → editable, regenerating feature history plus connected engineering apps. | `cad.feature`, `features.rebuild`, `table`, `job@1.0`, `io.importer@1.0`; `SO-06` is the rebuild seam, `SO-04` the assembly occurrence seam, and `SO-12` the BOM/table seam in `A2-joins/seams.tsv`. Model changes use `document.edit`; admitted reads use `document.read`; remote apps require `network` and are blocked. | No family at the five-product threshold lacks an operation. Keep the current plan and retain regeneration as a required host proof. Falsifier: a dependent feature fails to rebuild after an upstream edit while the host reports success or retains stale exact output. |

SDK operations and operation names above are from `docs/system/sdk.md`, `kinds.md` and the host plans. CAD seam citations are proposed-source seams from `A2-joins/seams.tsv`, not claims that CADCraft is built. SolidCraft's plan and seam inventory explicitly describe feature history rebuild, but no code was run for this study.

## Evidence limits

- Research date: 2026-12-13 UTC. The public FeatureScript documentation and Addon Manager guide were read at the relevant section; individual workbench and App Store descriptions were accessible as excerpts/search-index entries. TSV `excerpt` means workflow text was bounded to public listing or documentation extracts; `full` marks the FeatureScript pages read as full relevant sections.
- Most individual FreeCAD wiki URLs and Onshape App Store product URLs were not independently opened during this pass. Their listing text, current availability and exact product boundaries remain unverified. The source rows are candidate workflow traces, not an audited ranking.
- No add-on code, plugin package, SDK implementation or GPL source was read; nothing was installed or executed. Permissions and tests are proposed projections, not runtime facts.
- The selected product-table overlap is exact-name and sample-bounded. Aliases, renamed packages and indirect suite overlap were not resolved.
- The cited CAD seams are study-era references. CADCraft is explicitly marked unverified in its host plan; no live CADCraft checkout was inspected. SolidCraft checkout HEAD read once: `ea5647342c3f8cf9b22abf99b9405ef74b945da3`; this pass did not validate that HEAD's seam implementation.

**Counts and stop condition:** 20 cases per host; 40 total; 0 exact-name overlaps; feasibility totals are CADCraft 13/5/2 and SolidCraft 9/6/5 (paper / named loss / blocked). Could not verify current listing availability, actual host wiring or execution, runtime permissions, rebuild correctness, or alias-level overlap.
