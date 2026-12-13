# AP12 · Project automation and cutter extension evidence

13 December 2026, 14:46 UTC · Planning evidence only. No extension or Action was installed, downloaded or run. No source code or GPL material was read. Rows are workflow hypotheses grounded in public listings or manuals.

## Decisions

| Host | Cases | Feasibility | Decision |
|---|---:|---|---|
| Craft Anything | 20 | paper 14 · named loss 1 · blocked 5 | Keep the host plan. Saved-file checks fit the existing `doc.checker` and `workspace@1` shape, with reviewed `patch::stage` for a fix and `io.exporter` for a local report. This source reinforces the analysis-and-evidence focus; it does not justify general workflow execution, repository credentials or remote state. |
| StencilCraft | 20 | paper 16 · named loss 2 · blocked 2 | Keep the host plan. Vector generation, contour preparation, unit-aware export and file-only handoff fit proposed vector, checker and exporter operations. Device dispatch stays blocked. The sampled products are not an independent second source: 13 of 20 exact names already occur in the existing product tables. |
| **Total** | **40** | **paper 30 · named loss 3 · blocked 7** | **No host-plan scope change.** |

No capability family with 5 or more independent products lacked a chapter operation. For StencilCraft, “independent” here means distinct product identities after exact name matching; rows inside a suite are not counted as separate products. In the Action sample, multiple listings describe static checks over saved files, and workflow/platform services are separated from those local checks.

## Selection, source access and overlap

The GitHub Marketplace population is too broad to treat “Actions” as one enumerable set. I selected 20 listings purposively across saved-file linting, schema and workflow validation, security checks, reports, and platform services. This was not a random sample. I used Marketplace listing search results and listing excerpts. The GitHub [artifact documentation](https://docs.github.com/en/actions/tutorials/store-and-share-data) was read in full; it says workflow artifacts pass files between jobs and can be retained after a run. Every TSV row records the listing URL, 13 Dec 2026 access date and `excerpt` read state.

The Inkscape gallery and its extension types include broad categories, but the cutter/plotter-eligible population could not be exported or enumerated from the public reader. I selected 20 named workflows purposively from gallery listings and public extension/manual pages, including export-only workflows and device-connected workflows so the boundary is tested. This was not random. The Ink/Stitch lettering page was read in full; other entries are excerpts or listing descriptions, identified per row.

**Exact product-name overlap with every existing product table:**

- Craft Anything: **0/20** exact matches in the existing 2,400-row study tables.
- StencilCraft: **13/20** exact matches. Matches: Inkcut (Inkscape), inkscape-silhouette (fablabnbg), Tabbed Box Maker (Inkscape), Boxes.py Inkscape plug-in, Box Maker Extension (Michael Breu), QuickJoint (Inkscape), Paperfold (Inkscape), Tabgen (Inkscape), J Tech Photonics Laser Tool, GcodePlot (Inkscape), Export to LaserGRBL (Inkscape), KM-Laser (Knox Makers), and DXF calibration frame for Silhouette Studio. All 13 occur in `docs/system/products/additions.tsv` as ST101–ST115 selections.

I compared exact display names against the source tables named by [products/README.md](../../../products/README.md), including its additional product rows. This is an exact-name test; it does not assert that differently named entries from one publisher are unrelated. The StencilCraft overlap exceeds the inherited 3-of-10 replacement threshold and rejects this sample as evidence of breadth. It remains useful as a workflow-shape check.

## What the sources add

### Craft Anything

The clearest local subset is **static checking of saved project files**: lint and format findings, relative-link checks, schema validation, workflow-file validation, IaC policy findings, secret-like text, and parsing already-generated test/coverage reports. These map to the proposed checker findings and sealed project input: `doc.checker`, `workspace@1`, seam IDs CA-11/CA-25, with `document.read`. A local report can be staged with `io.exporter` and `files`; reviewed fixes use `patch::stage` and the CA-20/CA-05 path. Each row's test states an expected finding and a null result for a no-op or constant checker.

The workflow shape has three independent stages: inspect frozen saved inputs, report findings tied to those inputs, and optionally stage a separately reviewed output. That matches the existing host plan. The study does not imply that a guest may launch CI, build arbitrary code, install dependencies, or publish a patch without review.

**Hard counterexample: Deployment Action.** The listing requires a GitHub token and deployment-write permission to create remote deployment records. There is no saved-file-only subset that establishes a deployment happened. The row is blocked and its test refuses to infer remote success from a local manifest. GitHub's [artifact documentation](https://docs.github.com/en/actions/tutorials/store-and-share-data) describes a separate token-free local preparation subset—validate a proposed file set and digest locally—but uploading, cross-run retrieval and retention remain remote platform state. The report-artifact rows are therefore blocked for remote upload even where a local report parse or bundle check is feasible.

Five rows are blocked: dependency review's PR/dependency context, Gist badge publication, GitHub PR/check aggregation, deployment record creation and remote artifact upload. Their local subsets are stated in the TSV where one exists. The value-validation listing accepts supplied values but does not establish a saved-manifest parser, so that row is a named loss. A 20-row targeted sample is not enough to infer prevalence across the Marketplace population.

### StencilCraft

The new source confirms workflow shapes around parametric flat patterns, local path edits, unit-calibrated exchange files, ordered toolpath serialization, and prepared-file handoff. Proposed operations in the rows are existing chapter names such as `vector.generator`, `vector.effect`, `doc.checker`, `doc.vector`, `io.importer`, `io.exporter` and `tx.vector.path`; candidate app seams are existing ST-01–ST-29 IDs in `docs/system/plan/joins/seams.tsv`, pinned to StencilCraft revision `8d34572e4c9f`. The source adds no family gap at the 5-product threshold.

Two rows are blocked because their workflow sends commands to plotters or motors. The permission family is `devices`; the falsifiable check asserts no device enumeration or dispatch. Preparing a file for later user-controlled transfer is a distinct, feasible subset under `io.exporter` and `files`. Ink/Stitch's embroidery-specific stitch encoding and the jigsaw listing's exact current behavior remain named losses; neither establishes a need to add a general machine-control operation.

## Reproducible counts

Counts below are TSV `family` and `feasibility` cell frequencies. All 40 cases have a test with a null outcome. Count rows with `awk -F '\t' 'NR>1 {f[$4]++; v[$12]++} END {for (x in f) print x, f[x]; for (x in v) print "feasibility", x, v[x]}' <host>.tsv`.

| Host | Family counts |
|---|---|
| Craft Anything | lint-format 3 · markdown-links 2 · schema-validation 2 · security-scan 2 · coverage-report 2 · value-validation 1 · workflow-validation 1 · documentation-examples 1 · dependency-policy 1 · secret-scan 1 · test-report 1 · quality-dashboard 1 · deployment-state 1 · artifact-lineage 1 |
| StencilCraft | parametric-cut-geometry 3 · fold-tabs 2 · toolpath-export 5 · joint-edit 1 · mesh-to-net 1 · cut-pattern 1 · companion-handoff 1 · operation-role-mapping 1 · unit-calibration 1 · plotter-text 1 · stitch-path-generation 1 · device-dispatch 2 |

## What I could not verify

- GitHub Marketplace does not provide a stable, relevant population of only saved-file-check Actions through the public reader; selection was purposive and not random.
- Marketplace descriptions do not prove an Action works without its runner, dependencies, setup or credentials. The local operations in the table are proposed subsets, not tested compatibility claims.
- PR comments, check-run publication, Gist writes, deployment state and artifact uploads require platform APIs or workflow execution and were not exercised. Remote state cannot be inferred from local files.
- The Inkscape extension gallery's eligible cutter/plotter listing population could not be enumerated, so the 20-case sample is purposive. Several listing pages were excerpts, and current compatibility was not confirmed.
- Ink/Stitch stitch-file generation, EggBot control and Plotter Studio's machine behavior were not verified. No device access was attempted.
- Exact-name overlap is reproducible from the visible study source tables but does not resolve renamed products, publisher aliases or product-family identity beyond exact spelling.
- All tests and SDK-to-host mappings are paper hypotheses. No host code, operation implementation or real artifact was exercised.
