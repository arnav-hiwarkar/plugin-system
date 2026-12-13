# RB142 · LightCraft LC082 round 6 correctness

13 December 2026, 21:38 UTC. I checked [LC082](P14-lightcraft-gates/lightcraft.tsv#L83) and its [manifest](P14-lightcraft-gates/gates-lightcraft.tsv#L2) at `plugins-home@275c8e3`. The requested `xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates` returned `49aeee9bba896ad3`. I recorded [initial findings](/home/ash/.cache/rb142-1213/prereport.md) before reading the [committed report](P14-lightcraft-gates/report.md#L3). App paths below start at `plugins-lightcraft@97d2fe48064c:crates/`.

## A tight crop can keep the old exposure

**Paper finding.** [RB125](RB125-lc-review.md) is closed. A different host fault passes all eight admitted draws with probability **1**. On an exposure-only Develop edit with the tight crop retained, the host commits the correct recipe but reuses the outgoing rendered result for the first delivery. It behaves correctly everywhere else, including invalid handoff refusals. The trigger uses two enumerated axes, crop and edit class. It works for either pick, any strength, either orientation and any preceding edit. It needs no History action or change of resolution.

The row credits E as a cached class and both L512 rectangles. The [inherited X71 matrix](P14-lightcraft-gates/report.md#L464) marks crop × edit class as covered by the walk. The 192 binary edges and 128 third-value comparisons use full-width crops. The guest reset invariant cannot constrain the host's rendered reuse. [X71](X71r-review.md#L35) and [amended X70(7)](../README.md#L78) apply.

| Required action | Why the fault passes |
|---|---|
| Crop tier and Saved crop tier | Wide → tight → wide, including the later saved-step visits, keeps 0 EV. |
| Walk and both History blocks | E changes only at full width. Y changes the vertical position. |
| [Clear setup](P14-lightcraft-gates/report.md#L135) | m4 enters tight last at −1 EV. c4 enters tight last at 0 EV. Clear, Undo and Redo preserve exposure. Neither item changes E while tight. |
| Admission, guards, fixed cases and nulls | Substituting another E at a tight level compares independent references only. A bad exposure receipt is injected at consumption. Neither issues a valid E commit. No remaining case or null issues one. |

**Measured falsifier.** In Crop tier, after the confirmed tight L512 hit, keep the same 512 × 512 px request, 512 × 32 px output and Preview 2560 source. Commit only E from 0 to −1 EV, compare the first delivery, prime again and reverse E before widening. Seed 1401, left pick, S = 0.747, Normal, red C at (4,16) falls from 0.746999741 to 0.373499870. Across two picks, two cache paths, both directions and eight draws the model has **0 required triggers and 64 failures on 64 added edits**. The smallest whole-plane maximum gap is 0.421754867 in linear C units. The row's margin is 0.00002. [Probe](/home/ash/.cache/rb142-1213/src/main.rs:188) · [Results](/home/ash/.cache/rb142-1213/run.log:35)

The existing [runner checks](RN2-runner-contract.md#L33) suffice once the edit runs. `obs.first_delivery@1` orders the result. `obs.handoff@1` and `obs.route_trace@1` bind the reused producer. Capture compares its C against the new gain. The recipe alone agrees. Check the other applicable edit classes while tight too, or explicitly withdraw unissued crop × edit pairs.

**Source.** For the [film-base workflow](../../needs/checks/lightcraft-workflows.md#L152), [`interact@1`](../../ui.md#L389) sets the pick and [`raster.effect`, `plan`, `Raster::kernels`, `g.kernel`](../../compute.md#L859) operate on supplied pixels before sampling. Guest permission is `none`. A do-nothing entry leaves the negative and border unchanged. The host's `Session::develop_op` sets the recipe and pushes a step at `engine/src/lib.rs:1560–1592`. `loupe_job` uses the settings-dependent view key at `engine/src/media/session.rs:350–372,390–396`. The source chooser uses the shown extent at `engine/src/media/source.rs:65–99`. Sampling precedes gain at `pipeline/src/lib.rs:850–872` and `pipeline/src/finish.rs:827–829`. The mutation is hypothetical.

## Restore and Clear results

**Source and measured.** The pin uses the retained list and effective cursor at `catalog/src/model.rs:508–512`. Clear replaces the list. Restore selects a saved recipe without appending at `engine/src/cmd/develop.rs:1641–1683,1702–1712`. Undo and Redo each take one step at `engine/src/cmd/edit.rs:7–11`.

The right block filters F and V out of the same permutation as the left. Seeds 1401–1408 give **YOSE, EYOS, YEOS, SOYE, SYOE, YEOS, OEYS, OYSE**. Seven orders occur. All 12 orders ending in S or E admit every distance in both directions across each individual commit somewhere in the circuit. The probe enumerated all 12. The row withdraws faults conditional on other orders. [Replay](P14-lightcraft-gates/report.md#L70) · [Circuit probe](/home/ash/.cache/rb142-1213/src/main.rs:71)

| Otherwise correct host | Eight-draw result and deciding clause |
|---|---|
| Outgoing cache on a right-pick jump | **Fails every draw.** Per direction, distances 1–4 trigger 544, 408, 272 and 136 times. This includes 408 forward two-step calls. Across 2,720 jumps per pick the minimum maximum C gaps are 0.061250031 left and 0.059062481 right. History block requires the first current result and Capture checks its producer. |
| Right pick, stale only across S, E, Y or O | **Each fails every draw.** Respectively 1,224, 1,292, 1,428 and 1,496 crossings. Restricting to two steps backward still gives 170, 187, 221 and 238. Even keeping only the crossed field stale separates C by at least 0.042187452 somewhere. Seed 1401 G512 right 4→2 reproduces RB125's blue C at (388,3), 1.260562420 versus stale 0.711281240. |
| Cache keyed by offset from latest | **Passes, declared residual.** On a fixed list each offset has one target. Offset 3 changes from 101 to 102 after appending to 100–104. Axis pairs withdraws reuse across list mutation. A key by absolute jump length fails within the circuit, with 16 wrong targets when replacing the cached target after each call and 14 when retaining the first. |
| Right-pick two-step stale result immediately after Clear then Undo | **Passes, declared residual.** All 848 Clears go to Undo then Redo. The right block starts separately. This requires action adjacency and reuse across a list mutation, both withdrawn. It also joins pick, distance and preceding History actions. Inserting Clear, Undo, restore L−2 at the right block's final L gives 136 separated comparisons, minimum maximum C gap 0.549281180. |
| Write −1 EV only on a right-tight Clear | **Passes, expressly withdrawn.** All 16 right-tight Clears already have −1 EV. Damage requires 0 EV as a third factor. A default-left reset fails at 424 Clears and loss of tight crop fails at 32 under the unchanged recipe and sole-step checks. |

**Clear admission is feasible and independent of the faults.** The 6 and 8 levels cover all 60 and 70 value pairs. The model computed complete C planes on eight route configurations weighted for 17 paths. Across eight draws the smallest maximum gaps were 0.028444827 for 4,368 field substitutions, 0.042187452 for 1,984 setup commits and 0.501115918 for 848 actual other-item comparisons. The other recipe is c1 from master and m3 or m4 from copy. All 2,248 same-path pairs of scheduled levels also separated. The 848 ID-only changes yield exactly zero C difference. The row checks these through `obs.native_state@1` and `obs.handoff@1`. Only reference comparisons govern admission. No mutation result filters a draw.

## Reproduction and limits

```sh
cd ~/.cache/rb142-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release
```

SHA-256 for [driver](/home/ash/.cache/rb142-1213/src/main.rs), [C model](/home/ash/.cache/rb142-1213/src/plane.rs) and [log](/home/ash/.cache/rb142-1213/run.log), respectively.

```text
eebbef08349a27091dbe0fa91d96e27d734b535c206338e7647fff3d814492e8
9ed92bca28a976c482c131937c6f85f1a04a3e62bd2d1f7f2727cc25a3fca5ec
b271aec357255d183122fb5e68b4e8117c9f3ed9cc82cbf274178c896a3e19be
```

I checked the F0 History and Clear references and the added controls. I did not rerun all earlier plate and walk admissions, codecs, the live app, Wasm or runner. The crop × exposure escape decides the review on paper.

Verdict LC082: reject 49aeee9bba896ad3
