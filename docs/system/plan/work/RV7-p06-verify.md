# RV7 · AE029 / EC-R1 round 2 · Reject

**Measured** · xtask matched all four hashes (`25c65e538322a466`). Arithmetic only. **Source** · Pin `c365cc90aa69` confirms mask-before-effect, box feather, offset clocks and associated HDR EXR. **Paper** · Red-only R agrees with [Coverage v1](../../../redesign/pair/README.md#coverage-fixture-v1).

| Review point | Round 2 · paper unless marked measured |
|---|---|
| RB9 feather cache | “Change only horizontal feather 0→2 px then restore 0.” Measured 2/3 coverage gives red and alpha .013704 at .37 versus sharp .041111. |
| RB9 one-way seams | “each quarter turn including zero” forces all four directions. |
| RB9 comp clock | “shift the keyed full-mask C1 layer” to frame 1. Measured comp/layer/source ticks 20,321,280,000 / 10,160,640,000 / 10,160,640,000. Red .50 at (25,24), green .50/0 at x=95/99. |
| RB10 rewrite export | C5 names “preview, CLI export and queue export.” **Open:** C4 injects “a duplicate tile” into direct EXR before rewrite. A host fresh on C5 sinks that reuses a stale direct plane only for post-rewrite duplicates passes. |
| RB10 second ring | “companion instead set to L=2 at (−2,−1)” with A→B. Measured minimum red loss .001385185 = .33×.34/81. |
| RB10 E7 evidence | “direct guarded EXR writer itself” covers earlier plane, duplicate, stale attempt, draft and decoded valid control, cold and warm. |
| RB10 operations | “plan,raster::kernels” added. |
| RB10 scope | “EC-R1 red-impulse plates only.” |
| RB10 gate limits | **Open and unlabeled.** E4 routes/halos lack signed, white and cost controls. E6 stack/rewrite lacks both revocations. E7 EXR lacks nested preflight, viewer/still, direct YUV/decline, skip and broker tests. E8 UI/headless replay lacks stamp/blob/budget, denial and missing-digest recovery. [Roadmap](../../roadmap.md#first-dependency-graph) |

**Paper** · A guest rounding strength to hundredths also passes every draw. A .375 key on the same red plate exposes .38 instead of .375.
