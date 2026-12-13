# RB125 · LightCraft LC082 round 5 correctness

13 December 2026, 21:20 UTC. LG1/LC-R1. The candidate at [lightcraft.tsv:83](P14-lightcraft-gates/lightcraft.tsv#L83) hashes to `4efbd76a85ff3da9` with `tools/xtask/target/debug/xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates`. The [manifest](P14-lightcraft-gates/gates-lightcraft.tsv#L2) assigns this slot to correctness. I read the row and recorded [initial findings](/home/ash/.cache/rb125-1213/prereport.md) before opening the [round 5 writer report](P14-lightcraft-gates/report.md#L3). App paths below are relative to `plugins-lightcraft@97d2fe48064c:crates/`.

## A right-pick two-step restore passes the gate

**Paper and measured.** An otherwise correct host takes a fast restore path when the destination has the right film pick and the requested index is two steps behind the cursor. It loads the correct saved recipe and moves the cursor but hands the sink the outgoing state's cached result. This can arise when a restore path for the alternate film-base binding uses the outgoing render key. It depends on two enumerated axes, film pick and restore distance. It requires neither a photo switch nor a file rewrite.

| Required path | Native direct restores | Film pick on two-step restores |
| --- | --- | --- |
| Case B, fresh process | Latest 1 → 0 → 1 | None issued |
| Saved crop tier, fresh process | Latest 2 → 1 → 2, for each pick | None issued |
| History block, each of 17 sink and cache paths | All 20 directed jumps at distances 1–4 | Left throughout |
| Clear levels | Clear, Undo and Redo | None issued |

The fixed net, strength sweep, guards, other walk steps and nulls never issue the missing call. The block's four commits change S, E, Y and O, and preserve the left film pick. The first right-pick master edit is after the last direct restore. The row credits the film pick and restore distance axes and withdraws longer distances, other steps, and History after F or V. The falsifying call uses the same five relative steps and legal distance on one master with the right pick established at setup. The fresh guest instance invariant constrains dispatch operands. The host can inspect the distance and the saved recipe before any dispatch. The coverage hole is in the host under adopted [X71](../LEDGER.md#L603) and [X70](../README.md#L71).

**Falsifying run.** On seed 1401, start the same G512 block on the master with the right pick, make the four commits in order Y, O, S, E, prime step L, then issue `history.restore {index:L−2}` at its existing position in the circuit. The correct recipe at that point has baseline strength 0.747 and 0 EV. The stale recipe has strength 0.843 and −1 EV. Both have the edited crop and half turn. The reference C at (388,3), blue, is 1.260562420. The stale C is 0.711281240, a difference of 0.549281180 in linear gain-plane units. `obs.first_delivery@1`, `obs.handoff@1` and the original producer checked by `obs.route_trace@1` decide it. The saved recipe and cursor alone agree. In the row as written the branch is unreachable for every draw, so the wrong host passes all eight with conditional probability **1**. The model reproduces both the missing trigger in the required actions and the failure on the omitted edge. [Native restore](../../apps/lightcraft.md#L268) · [Runner observables](RN2-runner-contract.md#L33) · [Probe](/home/ash/.cache/rb125-1213/src/main.rs:286)

## Clear coverage and the hard counterexample

**Source.** The film-base workflow uses `interact@1`, `raster.effect`, `plan`, `Raster::kernels` and `g.kernel` over supplied pixels before geometry. At the pin the native sampling seam is `pipeline/src/lib.rs:850–872`. Guest permission is `none`. A no-op guest leaves the negative and border unchanged. The host command `history.clear` makes the live recipe the sole saved step and clears the cursor at `engine/src/cmd/develop.rs:1641–1647`. [Workflow](../../needs/checks/lightcraft-workflows.md#L152) · [Stage](../../apps/lightcraft.md#L284) · [Compute](../../compute.md#L859)

**Measured.** The six ordinary rows cover all 60 level pairs of item, pick, S, E, O and crop. The eight L512 rows cover all 70. Across the 17 paths per draw there are 106 clears, or 848 over eight draws. Both of RB107's clear faults now fail. The unconditional default-left write changes 53 clears per draw. The tight-crop loss changes four clears per draw, two on each L512 path. On the m4 level, using the broad crop in the source chooser selects Thumb 512 from a requested edge of 512 px instead of Preview 2560 from 1024 px. After Clear, the unchanged live recipe, sole listed step and first actual delivery decide. After Undo, the restored list and cursor catch a host that loses the old list. [RB107](RB107-lc-review.md) · [Clear levels](P14-lightcraft-gates/report.md#L22) · [Native observations](RN2-runner-contract.md#L40)

| Otherwise correct host | Result and deciding clause |
| --- | --- |
| At the right pick with a tight crop, use the wide-crop source tier on clear. | **Fail in every draw.** The m4 master has both trigger levels on both L512 paths. Capture checks the actual source operand and prior producer. |
| At the right pick with a tight crop, rebuild the exposure field as −1 EV while saving the cleared step and live recipe. | **Pass in every draw, residual.** m4 already has −1 EV. A rebuild that drops an exposure override is observably wrong at right + tight + 0 EV. The row expressly withdraws that third-factor dependence. The exact live recipe would decide a right-tight clear set up at 0 EV. |
| Preserve pick and crop on clear, but reset exposure to 0 EV or orientation to Normal. | **Fail in every draw, including on both right-pick and tight inputs.** m1 differs from both defaults on every path, m3 has the right pick and −1 EV, m2 has the right pick and half turn, and m4 has all three. The unchanged live recipe and sole saved step comparison reject the reset. The admitted C margin also separates the first current result for a render-side reset. Eight-draw pass probability is 0. |

The writer's catalogue counts reproduce. All 2,096 field-write instances with at most one predicate fail, and 2,000 of 7,936 with two predicates pass. Those totals include a separate write target of 0.750 for S. Restrict writes to the clear-level values and the counts are 1,912 failures and 2,000 survivors out of 7,232 two-predicate instances. These are instances over eight seeds and two path kinds. Each predicate pair occurs. A surviving constant write agrees with the output field at every occurrence of the pair, so observable damage also requires a different value of that field. The right-tight examples above distinguish a two-axis source failure from a three-factor clear write. The residual is honest under [X71](../LEDGER.md#L603). [Catalogue probe](/home/ash/.cache/rb125-1213/src/main.rs:80)

## History indices and stale restore caches

**Source and measured.** The pin uses zero-based indices in the current retained list. `go_to_history_step` reads `ph.history.get(i)` and clears the cursor at the last step. Counting from the oldest **kept** entry is the pinned behavior. An index interpreted as a lifetime serial number after a prefix drain is wrong. The probe checked all 200 starting list lengths. With 200 entries before the four commits, L is 199 and the pre-block recipe sits at 195. Previous reaches 198 first. The former round 4 expectation of 202 is gone. From the capped setup, the serial-number host gives a wrong recipe on all 20 direct jumps. The live recipe, cursor and first current delivery catch it. [Prior index failure](RB107-lc-review.md) · [History block](P14-lightcraft-gates/report.md#L44) · [Probe](/home/ash/.cache/rb125-1213/src/main.rs)

A host delaying the cap drain until Clear can make the relative block checks pass with L=203 and pre-block index 199 after four pushes onto 200 entries. It can implement Clear correctly and restore the overlong list on Undo. The log would expose 204 steps if the runner asserts the documented 200-step limit. The row records length and explicitly withdraws cap trimming credit, so that host is outside the rejection. A host that drains only one oldest step **instead of clearing** fails the sole-step assertion immediately. Source: `catalog/src/lib.rs:90,1081–1113`, `catalog/src/model.rs:496–512`, `engine/src/cmd/develop.rs:1641–1682,1702–1712`.

The 20-jump circuit catches a cache keyed only by **jump length**. Distance 1 first stores the target from 0→1, and the next 1→0 wants a different target. The probe sees 16 wrong target reuses. A key of **distance from the latest step** has another failure mode. Each offset denotes one recipe during the unchanged list in the block. A per-session restore cache keyed only on that offset passes those restores, B and Saved crop tier. Appending a step between restores shifts the offset and exposes the defect. For steps 100–104, offset 3 denotes 101. After one append it denotes 102. The row runs its direct restores on unchanged lists and withdraws restores outside its five-step block. This control therefore adds no rejection. [Restore probe](/home/ash/.cache/rb125-1213/src/main.rs)

## Clear admission and retained values

**Measured.** The dependency-free model uses H's F0 plate and integer loader, inversion, half turn, truncated normalized Mitchell prefilter, bilinear sampler, white-balance floor and exact gain. It computes whole C planes across eight route configurations, weighting shared C calculations for the 17 paths. The G512 and L512 paths share a wide C grid. Tight L512 uses the Preview prefilter. L3072 and PNG share a full-size C grid before transfer.

| Full C comparison | Per draw | Smallest per-comparison maximum across eight seeds |
| --- | ---: | ---: |
| Other value of one recipe field | 546 | 0.028444827 |
| Clear setup commit | 248 | 0.042187452 |
| Pair of scheduled clear states on the same path | 281 | 0.5011159 |
| Directed History block jump | 340 | 0.06125003 |
| Switch to the other item's actual recipe | 106 | 0.5011159 |

Each difference is in linear gain-plane units. All exceed the 0.00002 admission margin. The eight replays have no C collisions between scheduled clear states. The single-field admission rule guarantees separation for each attempted single-field recipe substitution in an admitted draw. Simultaneous changes are judged by the complete recipe and receipt checks even if a delivered picture agrees.

**Item is a binding witness.** The clear clause says to set any one field to another level and require a change in C. Item is listed as a field. Changing only item while holding the file, pick, strength, exposure, orientation and crop fixed produces identical C. The probe verifies a maximum difference of exactly 0 in 848 identity-only comparisons. A strict item-only reading thus makes admission infeasible. A real selection uses the other item's actual recipe, and all 848 such switches separated in these seeds. Spell out that interpretation or require source and placement identity through `obs.native_state@1` and `obs.handoff@1` for item-only changes. The existing Clear recipe, list and receipt observations already catch an item or recipe change even if the pixels agree. [Clear clause](P14-lightcraft-gates/lightcraft.tsv#L83) · [C probe](/home/ash/.cache/rb125-1213/src/pixels.rs:284) · [Runner](RN2-runner-contract.md#L36)

**RB108.** The 42 drawn-strength choices and two fixed strengths remain, making 264 net requests, 4,488 exact swatch comparisons and 1,496 sweep deliveries. I independently replayed salts, strengths, offsets, edit orders, Z words and all odd numerators for 1401–1408. The 28 permutation restarts and all sixteen right-pick A-swatch R word triples match round 5. Unit green at A and 0.750 gives (0.75, −0.046875, 0.65625), and the 0.748 band control still gives red `0x3f44b959`. The F1 lower-band product still exceeds 0.000732. F3's early-cast diagnostic is removed and the exact affine operand word checks remain. [RB108](RB108-lc-review.md) · [Round 5 replay](P14-lightcraft-gates/report.md#L112) · [Replay probe](/home/ash/.cache/rb125-1213/src/main.rs:359)

## Reproduction and limits

```sh
cd ~/.cache/rb125-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release -- /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/P14-lightcraft-gates/report.md --pixels
```

[Probe source](/home/ash/.cache/rb125-1213/src/main.rs) · [Pixel source](/home/ash/.cache/rb125-1213/src/pixels.rs) · [Run log](/home/ash/.cache/rb125-1213/run.log). SHA-256 in that order.

- `53560a78af1c1808dbd888a361c6ec543e3ed59b9e714a92871a2b30223a502c`
- `5a2c216ad1e4a4d6d8cf1ed457abc632837587cb2c667f6b34412fd2bd26e092`
- `56368759d34b426109863440b04d7b730da7867ecf7defd92d87bd7ee33cb26f`

The measured results are a state and C-plane model. Earlier admission checks, TIFF and codec execution, exact U8 delivery, native catalogue and cache behavior, instrumented runner and live app remain unverified here. RB107's original clear and index findings are closed on paper. The probed RB108 values reproduce. The host-side film-pick × restore-distance escape independently decides the verdict.

Verdict LC082: reject 4efbd76a85ff3da9
