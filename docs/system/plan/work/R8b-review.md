# R8b independent review · A1’s AniCraft, FigCraft, MaterialCraft and TextureCraft joins

**Decision: reject all four studies.** Each exceeds the rejection threshold of more than one wrong row in the deterministic 10-row sample: AniCraft **4/10**, FigCraft **3/10**, MaterialCraft **4/10**, TextureCraft **2/10**. Overall, **13/40 (32.5%)** sampled rows are wrong. Doubtful rows are not counted as wrong.

## Method

I sampled the installed joins at `plugins-home/docs/system/plan/joins/<study>.tsv`. For each non-header ID, the hash input is exactly `R8:<lowercase study filename>:<id>`. I sorted by ascending lowercase hex SHA-256 and took the first ten IDs in each study. The TSV records every literal hash input, so the sample can be reproduced without depending on row order. The 40 selected IDs and their classifications are in [R8b-review.tsv](R8b-review.tsv).

I checked operation and missing-operation claims against the API 4 SDK, kinds, compute, document API and permissions chapters, then checked relevant cited source symbols using `git --no-lazy-fetch show <rev>:<path>`. Representative pins include AniCraft `3466648aa806` (`crates/doc/src/lib.rs`, `Layer`; `crates/engine/src/cmds_library.rs`, `rename`), FigCraft `3edf3755897f` (`crates/doc/src/geometry.rs`, `layers_at`), MaterialCraft `66008fcf601f` (`crates/nodes/src/pattern/stamp_cache.rs`, `StampCache`; `crates/nodes/src/atomic/warp.rs`, `warp`) and TextureCraft `9db7c11ba5a5` (`crates/compose/src/baked_maps.rs`, `sample_working`; `crates/compose/src/shape_distance.rs`, `edge_distances`). I found no sampled status or scope contradiction requiring class d.

The referenced `work/Q17P-mosaic-paper.md` was absent from both the plan tree and `/home/ash/.cache/lead-1213`. Therefore no Q17P pre-run result is claimed. I applied X9 and X23 from `plan/README.md` directly. For every sampled graph row, I compared its positive assertion with a graph whose output is wired straight to the input. MN131, MN157, MN176, MN104, TG151, TG174 and TG108 require a result distinguishable from their stated input/null. MN136's unchanged-seed comparison, MN172's spiral-presence check, MN153's curved-streamline check, and TG167's normal-dependent-shading check do not establish that the plugin's graph output differs from the wired input.

## Wrong-row counts

| Study | Wrong | Doubtful | Decision |
|---|---:|---:|---|
| AniCraft | 4/10 | 2 | Reject |
| FigCraft | 3/10 | 1 | Reject |
| MaterialCraft | 4/10 | 0 | Reject |
| TextureCraft | 2/10 | 0 | Reject |

Classes follow R5: **a** no-op/input-ignoring implementation can pass; **b** the positive case requires behavior marked missing with no bounded supported subset; **c** the operation contradicts an API 4 chapter; **d** status or scope contradicts the cited seam at its pin. A row can be wrong for a directly evidenced missing-positive or no-op counterexample without a d finding.

## Row findings

- **AniCraft:** AC054, AC126 and AC134 are class b: each asks for layer merge, symbol wrapping or stage resizing while explicitly marking that operation missing, and each requires that behavior in its positive. AC106 is class a: rejecting an ambiguous-name fixture or returning an empty source can satisfy the current acceptance without proving a valid source produces typed declarations. AC084 and AC080 are doubtful: their acceptance is more specific than the displayed null, but the join does not give enough output detail to settle the pose edit and audio-cue boundaries.
- **FigCraft:** FG079 is class b because the positive requires an approved private prototype preview while the preview operation is missing. FG042 is class b because moving an endpoint and recomputing its connector requires the explicitly missing `connector.refresh`; there is no bounded static-connector subset in the positive. FG034 is class a: “require editable rows” can be true of rows already in the fixture, so the test must prove creation and reflow from a blank destination. FG106 is doubtful because a bounded native shadow-row route may exist, but the row does not state the fixture or fallback that distinguishes it from the missing editable stack.
- **MaterialCraft:** MN136, MN172 and MN153 are class a. Restoring a seed can leave an already connected crack pattern unchanged; requiring spiral copies can pass on the old procedural image after the connected image is ignored; and requiring curved streamlines can pass on a normal field already containing such streamlines. Each needs a fixture/output assertion that proves the requested input was consumed and the result changed. MN146 is class b because its positive requires rasterizing three branches while `branch.record` is explicitly missing and no supported subset is bounded.
- **TextureCraft:** TC030 is class b because the positive requires a picked viewport sample while `viewport.sample` is explicitly missing. TG167 is class a: normal-dependent shading alone does not prove that the graph consumed the normal map or generated a different output; the unchanged input can already shade with normals. A flat-color control and a changed output tied to the normal input are needed.

All other sampled rows are sound on the stated paper scope or are explicitly bounded partial/blocked rows. See each TSV note for the row-level reasoning and any replacement cell.

## Replacement cells

The TSV gives a concrete corrected cell for each wrong row. Missing positives should be changed to a blocked/refusal assertion until the missing operation is defined, or narrowed to a supported subset. No-op counterexamples should be corrected in `acceptance` so the positive fixture has a known non-identity output that depends on the named input; keep the null outcome as the observed result when that input is ignored.

This is a paper review of the joins and pinned source, not a runtime test or host qualification.
