# RB172 · LightCraft LC082 round 8 correctness

13 December 2026, 22:27 UTC. The candidate and committed writer report are at `plugins-home@100a98754004`. The candidate worktree TSV matches that commit byte for byte. The prescribed `xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates` printed `0032015abdd54bde`. I recorded my findings from the row before opening the committed report. [Candidate](P14-lightcraft-gates/lightcraft.tsv#L83) · [Manifest](P14-lightcraft-gates/gates-lightcraft.tsv#L2) · [First reading](/home/ash/.cache/rb172-1213/prereport.md) · [Round 8 report](P14-lightcraft-gates/report.md#L3)

**Paper finding.** A wrong host passes with probability **1 over eight admitted draws**. It serves the stale exposure producer at L512 tight when only the other item has its alternate baseline cached. Round 8 closes both RB148 mutants and removes all three fault comparisons from admission. The new cache order itself leaves the mixed-residence exposure transition unissued. [RB148](RB148-lc-review.md) · [Amended X70](X70r-convergence.md#L204) · [X71](X71r-review.md#L35)

**Source trace.** The film-base workflow uses `interact@1` to pick the base on a scan. `raster.effect`, `plan`, `Raster::kernels` and `g.kernel` invert the supplied input before Develop geometry, with guest permission `none`. A do-nothing entry leaves the negative and its film border unchanged. At `plugins-lightcraft@97d2fe48064c`, `crates/engine/src/lib.rs:1560–1592` commits the recipe and appends History. `crates/engine/src/media/session.rs:47–69,350–396` chooses source and rendered view key. `crates/engine/src/media/render.rs:308–335,539–550` uses the cache and fills the current result. Native Reload drops decoded sources in `crates/engine/src/cmd/reload.rs:89–107` and `crates/engine/src/media/cache.rs:269–274`. The rendered key includes file content through `crates/engine/src/media/quick.rs:181–186`. Restoring F0 can therefore revisit its original rendered entries. [Workflow](../../needs/checks/lightcraft-workflows.md#L152) · [SDK](../../compute.md#L859)

Both tight L512 positions need a 1,024 px source edge, select Preview 2560 and yield 512 × 32 px. The model follows source selection in `crates/engine/src/media/source.rs:65–99`, geometry in `crates/pipeline/src/geometry.rs:323–355,403–411`, Mitchell and bilinear sampling in `crates/raster/src/resample.rs:34–42,62–82,123–166` and `crates/raster/src/lib.rs:254–276`, and floor and gain in `crates/pipeline/src/local.rs:27–45` and `crates/pipeline/src/finish.rs:827–829` at the same pin. [Reference implementation](/home/ash/.cache/rb172-1213/src/reference.rs:228)

## Cache orders and separating requests

A is the starting item, B the other item. Subscript 0 is the starting rectangle of this session, and 1 is its opposite. The four baseline keys hold F0 and each item's original pick, normal orientation, baseline strength and 0 EV. Each row below describes residence immediately before the actions. A setup delivery of B0 would move its first fill earlier and leave all alternate-key results unchanged. [Full trace for both legs of every class](/home/ash/.cache/rb172-1213/run.log:1)

| Phase | Issued classes | Baseline state at issue |
|---|---|---|
| First session | `EE OO SS VV KK FF YY` | A0 is ready. E/O/S precede any alternate fill. V warms B0. K and F still have only the start position for both items. Outward Y at A0 has A1 absent. Return Y at A1 has A0, A1 and B0. B1 stays absent. |
| Second session setup | `V YY V` | V selects B0. Outward Y on B0 fills B1. Return Y on B1 and V back to A0 have A0, B0 and B1. A1 is absent. |
| Second session at start | `YY EE OO SS VV KK FF` | A's first outward Y is issued with A0, B0 and B1. Its return and every following edit have all four baselines. E/O/S/K/F outward legs initially lack their edited alternate endpoint. Their return legs have the alternate baseline. |
| Second session moves | `Y V Y V` | All four baselines stay resident. Live selections are A0→A1→B0→B1→A1. The first V is across unequal crops. The last V is across equal crops. Both destination items have their own alternate baseline resident. |
| Second session opposite | `EE OO SS VV KK FF` | All four baselines stay resident. A and B both use rectangle 1. The previous position holds both endpoints for every pair, including F1 for both records in F. K acts on A in this phase and in every other K pair in this root. |

**Passing wrong host.** For an exposure-only Develop commit under either tight L512 rectangle, use a shortcut when the active item's alternate F0 baseline is missing and the other item's alternate F0 baseline at that rectangle is resident. Return the active item's pre-edit producer as the first current result. Commit the correct recipe and deliver correctly elsewhere. The condition is a lookup in the tested rendered tier and is independent of the last command, eviction, the draw's d and the two items' roles. Both keys are baselines the row explicitly puts under custody for this shared file and extent. This is a state of those related keys inside the crop-by-edit experiment. [Probe predicate](/home/ash/.cache/rb172-1213/src/schedule.rs:65)

`V YY V` in the second session reaches precisely this state. The row next issues Y, which fills A1 and erases the condition before E, O, S, K or F can observe it. The cold order starts those edits with both alternate keys absent. Reversing the item roles and initial crop relabels the same transitions. Tight History's Y trials issue navigation after moving, and its exposure commits hold centred tight in separate roots. Crop tier, Saved crop tier and Clear use centred tight with wide, and the ordinary walk stays wide. The fixed cases and guard injections supply no valid tight E in the mixed state. The modeled product has **0** triggers. Inserting `EE` immediately after the second-session setup gives **16** separating first deliveries per draw across the tight paths, starts and items. The smallest maximum C gap against the outgoing producer over both directions was **0.421754867** linear channel units. Existing Driver and Capture would decide the result at the first use through `obs.first_delivery@1`, `obs.handoff@1`, `obs.route_trace@1` and `obs.delivered_plane@1`. The current order leaves that decision unexercised. [Counts](/home/ash/.cache/rb172-1213/run.log:49) · [Plane gaps](/home/ash/.cache/rb172-1213/run.log:74) · [RN2](RN2-runner-contract.md#L33)

**Hard counterexample.** No clause catches E after the completed move phase and a K on the other item. The next E is issued immediately after the last V of `Y V Y V`. Every K in this root was on A. The literal order-dependent version falls under X67(10)'s adjacency residual if it requires that particular command order. The probe also inserted `V KK V` between the move phase and E. The alternate-pick producer remains resident on B, both live positions stay shifted, and the K on B precedes the next E on A. This gives **4** outward witnesses per draw on the two tight tiers and two starting items, with minimum maximum C gap **0.421754867**. The mixed-baseline host above supplies the rejection independently of any order-dependent trigger. [Hard predicate](/home/ash/.cache/rb172-1213/src/schedule.rs:80) · [X67 checklist](MX3-x67-checklist.md#L91)

| Other wrong host | Result and deciding clause |
|---|---|
| RB148's shifted E host when both positions are resident | **Fails 8/8.** The starting and opposite warm phases together trigger it 16 times per draw at tight L512, for 128 across the suite. The first session alone gives zero. The minimum maximum C gap from the centred baseline producer is 0.756835282. Crop by edit class requires the proper first C and producer. |
| Any V uses the outgoing crop on a target with a different crop | **Fails 8/8 on the paper schedule.** The first V of the move phase gives 72 asymmetric rendered requests per draw, counting both start positions and items. Both alternate baselines are resident. A V fault further requiring the destination's alternate baseline to be absent would have zero such triggers. `Y V` from a fresh root reaches that state. Driver requires the currently selected item's rectangle, and Capture checks the first result and origin. |
| Disk key keeps rectangle extent and accepts collisions at different positions | **Fails 8/8.** All 32 tight disk Y actions per draw have the previous position resident and keep output size and source tier. The minimum of the row-wise maximum C gaps is 0.494993448. Proven producer and decoded delivery decide. A collision resolved by comparing position and using the correct producer with a subsequent genuine hit can pass. |
| Rendered memory retains only the most recently inserted result in each output size class | **Fails 8/8.** Correct pixels and immediate repeat hits alone can pass. At the start of the warm non-Y phase the 512 × 32 px tight entries must coexist. A single-entry size bucket cannot satisfy the required residence evidence. The probe counts 104 conflicting prerequisites per draw on the tight memory path, and 936 on all memory paths. Eviction under actual cache pressure is outside this result. |

The five phase counts are **1,064 + 304 + 1,064 + 304 + 912 = 3,648** first deliveries per draw, or **29,184** across eight draws, plus **456** secondary F deliveries per draw. PNG contributes order and kit-hit cases. Rendered residence conclusions use G and L only. The pinned memory cache indexes by key, with the byte budget and single-entry eviction visible at `crates/preview/src/lib.rs:98–108,279–304` and deferred disk fills at lines 193–244. [Counts](/home/ash/.cache/rb172-1213/run.log:49) · [Committed comparison](P14-lightcraft-gates/report.md#L15)

## Tight History

Pinned commands at `plugins-lightcraft@97d2fe48064c` include one-step `edit.undo` and `edit.redo` at `crates/engine/src/cmd/edit.rs:7–11`, `history.clear` at `crates/engine/src/cmd/develop.rs:1641–1647`, `history.restore {index}` at lines 1648–1660 and 1702–1712, and `history.previous` and `history.next` at lines 1662–1683. Restore takes any retained index in one call. The pin exposes one journal step per Undo or Redo invocation. `history.list` at `crates/engine/src/cmd/query.rs:371–379` reads labels and the effective index. A raw None denotes the latest retained step on a nonempty list at `crates/catalog/src/model.rs:508–512`. The copy starts with one saved recipe at `crates/engine/src/cmd/organize.rs:127–136`.

| Pinned command | Issued tight and checked |
|---|---|
| Undo, Redo, Previous, Next | Once each after every isolated S/E/O edit at centred tight and every Y edit across tight positions, with reverse starts in separate roots. Four calls of each in the held five-step run. Driver compares the first actual delivery after each call before any repeat. |
| Restore | Each isolated trial restores indices 0 and 1. This includes **16** direct cross-Y restores per draw. The held tight run tests all 20 directed jumps per pick and tier, both directions at distances 1 through 4. Raw cursor, retained steps, first C and producer all decide. |
| List | The held five-step trial compares the read result with native labels and the effective index. The command reads state. Driver's picture checks attach to the actions that request a delivery. |
| Clear | Separate Clear levels exercise the centred-tight recipes on L512, one command followed by Undo and Redo. Compare first delivery, exact live recipe, list and cursor at all three actions. This is an unchanged-recipe test. Held shifted-tight Clear is expressly uncredited. |

**RB148's History host fails 8/8.** The isolated and held circuits give **336** tight navigation checks per draw. **288** change the recipe while keeping centred tight, including **40** Undo calls. A stale producer for those calls fails first-delivery Capture. The smallest whole-plane maximum gap was **0.056889594** in the isolated held cases, **0.028444827** in the longer held circuit, and **0.756835282** for direct restore across a tight Y move. Removing Tight History leaves no recipe-changing navigation under held centred tight. [State model](/home/ash/.cache/rb172-1213/src/schedule.rs:436) · [Counts and margins](/home/ash/.cache/rb172-1213/run.log:70) · [Committed comparison](P14-lightcraft-gates/report.md#L44)

## Admission and controls

**a** means legal input or support, **b** a requirement on the independent reference on legal inputs, and **c** a chosen fault or off-route substitution that decides admission. The current row has **zero class-c admission predicates**. [AX1](AX1-admission-audit.md#method-and-scope) · [AX2](AX2-admission-confirm.md#method) · [Committed admission order](P14-lightcraft-gates/report.md#L77)

| Admission sentence or required input | Class and reason |
|---|---|
| Distinct salts and distinct P at every source width, exact swatches and signs, one witness per sign and per magnitude band, counts before dispatch and absent-band redraw | **a.** Legal plate and P support. Swatch and small-band R comparisons follow execution. The stated lower-band bound follows from P's word grid. |
| Signed legal d, bounded crop and tick construction, discrete S and E values, redraw a permutation with any last class unable to fork | **a.** These define valid fixture operands and an available third edit. |
| Stored R endpoints and signed near-zero bands for A, B and Z, signed extrema in the sampler before the floor | **b.** Read only correct stored R or the correct sampled plane. AX2 also tags the fixed endpoint support as **a**. |
| Independent C for all 192 binary edges and 128 third-value pairs, isolated edits, Undo/fork/returns, row and column margins, wide and Tight History jumps, and the directed changes in both crop-by-edit orders | **b.** Each comparison uses the legal current and contrasted recipe. A failure of this reference predicate redraws. A candidate failure scores against that draw. |
| Two-pixel Z rewrite, both single-address tier-pick rewrites, and fine swap | **a/b.** Original addresses, unchanged reduced P and aligned means are fixture invariants. Changed C at (0,0), unchanged C on an unchanged pick and the full-size R/C deltas compare the correct before and after references. |
| Per-row separation for Crop tier and Saved crop tier | **b.** The wide and tight terms use their legally selected tiers. |
| Clear level substitutions, setup commits and actual other-item recipe | **b.** Other terms use legal scheduled values or the actual other recipe. Equal C on identity-only changes is permitted, with identity decided at handoff. |

The random body and salt selection have no admission test for nearness to a half word, tie or quantization grid. The two odd blocks are explicit auxiliary controls. Their generator constructs values with at least 32,769 units of 2^-23 to the nearest 1/64 grid point. This deliberately chooses the **control operands**. Every salt remains eligible, and the random body uses its ordinary formula. A failed mutation test fails the gate on the frozen draw. [Hashed row](P14-lightcraft-gates/lightcraft.tsv#L83)

| Former admission test | Unconditional control and result |
|---|---|
| Binary16 of P, subtraction or R | **All three fail.** The fixed precision sample uses exact P and R. Across all 264 pick/channel/strength cells, the smallest R gaps are 0.000110626, 0.000110626 and 0.000022292. The same scalar requests apply at all three widths. |
| Zero a fixed small input or round one odd block to 1/64 | **All four fail on every replay.** The probe reads the real sampled locations for two files, three widths, both picks and three strengths. The smallest R gaps are 0.045749962 for clearing and 0.002875507 for rounding, above even the 0.00002 admission margin and therefore above the ordinary R tolerance. |
| Wrong tight Thumb | **Fails.** Use Thumb 512 on the centred tight 512 × 32 px result in Crop tier and Saved crop tier. The fixed red edge at y=16, x=6..9 gives a minimum maximum C gap of 0.024896145 across 28 baseline strength/pick pairs. Capture's source-operand and producer checks independently reject Thumb for this request. |

[Control model](/home/ash/.cache/rb172-1213/src/reference.rs:429) · [Control results](/home/ash/.cache/rb172-1213/run.log:71) · [Committed controls](P14-lightcraft-gates/report.md#L149)

## Verification limits

The dependency-free Rust probe reproduced seeds 1401–1408, both salts, all strength numerators, signed d, permutations and 28 shuffle restarts. It checked distinct sampled P, endpoint and band support, baseline signed extrema, tight navigation and the three mutation groups. The smallest signed-band count was 327 samples in one channel, file and width. These checks passed for all eight replay seeds. Full wide-edge and Clear admissions and TIFF hashes rely on the committed writer's paper model. The live app, adapter, Wasm entry, runner seam, rendered memory, JPEG disk reads, PNG publication and reimport remain unverified. RN2 custody is owed. [Replay table](P14-lightcraft-gates/report.md#L95) · [Observed model output](/home/ash/.cache/rb172-1213/run.log:70)

```sh
cd ~/.cache/rb172-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --release --offline -j 3 > run.log
```

| Scratch artifact | SHA-256 |
|---|---|
| [Driver](/home/ash/.cache/rb172-1213/src/main.rs) | `bbf7754f1885dda149ee020cba3b48c33208ce7f4f3af5cb36e433a901245e93` |
| [Reference](/home/ash/.cache/rb172-1213/src/reference.rs) | `2e4c621ae60530acea23bb74337ec97144d8e2a1e7e4c644405711abcedaed4e` |
| [Schedule](/home/ash/.cache/rb172-1213/src/schedule.rs) | `3bda5ace032e5736f020f31e54d4874cc84b9428ece4f9d7f4894f725f4cfea5` |
| [Run log](/home/ash/.cache/rb172-1213/run.log) | `2412d4fb88675c77874de697a515f6e9c418b548f49cd474f53d75c234dce74a` |

Verdict LC082: reject 0032015abdd54bde
