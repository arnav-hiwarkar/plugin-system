# RB83 · TextureCraft TG174 round 3

**Reject.** A warm viewport can miss the first one-dab extension across the seam. Independently, a guest can use a broken Height interpolation segment spanning 0.5 mm. Each passes with probability **1 over eight draws**, before or after admission. Both faults affect one credited class and need no particular edit history.

**Paper, source and measured · 13 December 2026 UTC.** I verified [TG174](P15-texturecraft-gates/texturecraft.tsv#L95) with `xtask joins docs --hash` against [TC-S1](P15-texturecraft-gates/gates-texturecraft.tsv#L2). I wrote [initial findings](/home/ash/.cache/rb83-1213/findings.md) before reading the [writer's report](P15-texturecraft-gates/report.md#L3). App paths below start at `plugins-texturecraft@9db7c11ba5a5/crates/`. The rules are [X66](../joins/README.md#L41), [X67, X69 and amended X70](../README.md#L68) and [X70r §5](X70r-convergence.md#L204).

## 1 · A single new dab on the other chart

**Paper.** Keep the native document, guest, paint adoption, covered words, B and E correct. In V's incremental update for a committed stroke replacement, optimize extensions by one dab. When that dab is the active stroke's first on another UDIM, update the newly covered block but omit its far padding dependents. All other edits, initial drawing, history, restores and reopened documents take the correct path. Pack and present the resulting actual plane. This is a fault in one endpoint edit, even if the old stroke was created at that length. It requires no previous edit.

**Source.** The CPU path in `engine/src/session.rs:1644–1658` composites the dirty tiles, applies padding and queues uploads. `engine/src/display_padding.rs:59–61` calls `compose/src/eval.rs:5185–5236` (`pad_tiles`). Line 5206 adds destinations across seams to nearby tiles. Omitting this expansion on that incremental path leaves the mate three 64 px blocks away untouched. This is a proposed mutant of the path, not an observed app defect.

| Required check | Why the mutant passes |
|---|---|
| Fixed stops, retry and full reversals | −2 → −1 appends on the **starting** chart. The retry goes from 1 to −1. Its Undo adds two dabs. |
| Held geometric edits | The ±1, ±2 and ±3 px offsets start at 1 or 4. Even granting every reverse, the only one-dab pair involving 0 is 0 ↔ 1. Neither direction crosses into a new chart. |
| History, admission and seeded walk | At each endpoint from −2 through 7 the direction battery holds length fixed. The binary cube uses 1 and either 2 or 3. The third endpoint is 5 or 6. All orders and return paths stay within those positive values. |
| Remaining cases and nulls | A new stroke or removal is a different operation from replacement. The other edits, refusal, flatten, reopening, conversion controls and file checks never require this extension. The one-texel stop null tests the starting chart. All issued outputs and receipts can be genuine. |

**Measured.** The [probe](/home/ash/.cache/rb83-1213/src/main.rs#L142) took the union of endpoint-only edits, including reverse pairs and every possible last-class branch. Even this generous schedule reaches only **28 of 90** directed pairs per orientation. Against all 90 the mutant differs on exactly **−1 → 0** in each orientation. The [writer's fixed offsets and walk](/home/ash/.cache/p15c-1213/src/main.rs#L537) and [history battery](/home/ash/.cache/p15c-1213/src/main.rs#L1223) agree with the missing pair. More draws cannot supply it.

**Fix.** Warm a committed case 1 recipe at e=−1 on y=47 px. Extend only to e=0, keeping placement and direction. Forward, k=0 adds red 49,151 at x=208 and its mate x=48. Reverse, k=−1 adds red 24,576 at x=47 and its mate x=207. Each faulty mate stays zero. Check the first complete padded plane and sampled textures via `obs.first_delivery@1`, `obs.delivered_plane@1` and `obs.presented_frame@1`. For X70 enumerate all distinct ordered endpoint pairs in both directions from the covering states on each sink, or explicitly bound transition credit. Retain history and the independent third-value fork.

## 2 · A broken Height transfer between fixed levels

**Paper and measured.** Suppose the guest uses a piecewise linear Height table every 0.25 mm. The knot for +1.25 mm accidentally repeats +1 mm. The table stays correct at and outside +1 and +1.5 mm. Apply it to the requested Height **before** flow or masking. The row credits −2 to +2 mm. Every fixed mark misses the open interval (1, 1.5) mm. So do all **900,003** grid entries in the three held intervals combined. Interpolated paint values later in the pipeline never revisit that guest input. The exhaustive V plate bypasses the guest. All input, adoption, history and published records therefore match for every issued case.

**Fix.** At full flow, request +1.25 mm through the guest on both charts. The correct word is **53,247**, the faulty word **49,151**, a difference of 4,096 codes against tolerance 1. For the full value rule, put isolated guest inputs at pitch 3 px across each credited range and state the maximum gap δ and residual explicitly. A 0.25 mm Height grid catches this example. The row gives no δ. [Probe](/home/ash/.cache/rb83-1213/src/main.rs#L90) · [X70r value rule](X70r-convergence.md#L91)

**Source to workflow.** The seam stroke supplies colour and Height through `material.node`, `g.kernel` and `g.output_to`. Ordered hits drive `paint.brush` and `pick3d@1` with guest permission **none**. TextureCraft owns paint adoption and commit (`engine/src/painting.rs:701–777,967–1098`, `paint/src/commit.rs:94–131`). A guest returning no dabs leaves the active row empty over the underlay. Require `obs.handoff@1` and `obs.route_trace@1` through adoption. [Brush](../../sdk.md#L1568) · [Kernel output](../../compute.md#L1839)

## Prior findings and requested falsifiers

| Mutant | Result under the hashed row |
|---|---|
| [RB52](RB52-tc-review.md), [RB53](RB53-tc-review.md) and [RB73](RB73-tc-review.md) direction-only Undo, including only e≥2 or only the second Undo | **Fails.** Each sink has 10 endpoints × 2 initial directions × 6 covering states = 120 sequences per draw. Each compares both Undos and Redo. At e=2, x=51 and 204 switch between red (0, 49,151) and (24,576, 0). Native history is in `engine/src/session.rs:1292–1343`. |
| Stale only after two consecutive ordinary direction edits, or only on Redo of a direction edit immediately following a non-direction edit | **Can pass, uncredited.** Both require edit adjacency. Each direction sequence starts independently. The seeded last class must admit a third value, excluding direction. A Redo fault needing no predecessor fails the isolated sequence. |
| Stale V gutters on native open or Undo of masked flatten | **Fails.** Cases 8 and 9 require first V red (49,151, 24,576) at x=48 and 207. Native state must show the restored mask and layer or the frozen archive's paint, UVs and empty stacks. See `engine/src/layer_ops.rs:318–350,578–592` and `engine/src/file_cmds.rs:778–802,847–861`. |
| Correct first V on open but stale baked map used only by B or E after open | **Passes, uncredited.** Case 9 excludes B and E project reopen. Disk cache use is also excluded. If stale data changes the required V planes it fails. A substitute outside the frozen inputs fails X69 custody. |
| Red-only colour key, faint-dab floor, local reflection in the lower block row | **Fail.** Case 4 changes individual components. Green at x=208 and 48 falls from 32,768 to 16,384. White marks require coverage 2 and 128. The unequal y=100 marks separate reflection on both sides. Case 5 isolates zero mask at unit flow. The y=63 stop and guest route checks remain. |
| Negative subnormal flush or half-away Height pack | **Fail.** The isolated V plate exercises all 65,536 Height words and every RGB LUT index per lane. The live marks require word 32,767 → `0x8100` and words 24 and 65,511 → `0xbbfe` and `0x3bfe`. The latter decode to exactly ±4093/4096 in binary32. See `compose/src/display.rs:151–173,257–267`. |

## [RB74](RB74-tc-review.md) and the two new ties

**Source and measured.** With a clean texel, unit shape, mask and fade, normal accumulation preserves the flow (`paint/src/raster.rs:89–95,453`, `paint/src/stamp_blending.rs:17–29`). `texel/src/tile.rs:225–247` uses binary32 multiply, add and cast. Flow `0x3e7ffb00` scales to exactly 16,382.5 and stores **16,383**. The constant `0x3a9d0bb6` passes unchanged through `formats/src/export/mod.rs:1290–1298` and takes the linear branch in `texel/src/lib.rs:20–24`. Its transferred bits are `0x3c7da0fe`. The PNG16 path at `formats/src/export/mod.rs:1774–1790,1824–1838` scales to exactly 1,014.5 and writes **1,015**. Ties to even fail both.

Neither expression uses `mul_add`, a power on this branch or a target-specific alternate order. The pin's Cargo config supplies no fast-math override. With FMA enabled, the optimized probe emitted separate `fmul` and `fadd` without contraction flags for [PNG](/home/ash/.cache/rb83-1213/target/debug/deps/rb83-45fcd234bfe5db6f.ll#L1426) and [paint](/home/ash/.cache/rb83-1213/target/debug/deps/rb83-45fcd234bfe5db6f.ll#L7495). Even an explicit fused final operation gives the same integers. The widened products of those binary32 operands are 16,382.500019 and 1,014.500023 codes. No flipping target identified. I tested x86_64 Linux only. Word 887 gave 7,908 for all 17 power perturbations from −8 to +8 ULP, at least 0.401367 code from a half. This removes the dependency on word 886 being a tie.

**Half-down confined to LUT and stored Gray16 passes here, uncredited.** No non-tie can distinguish a tie-only change. I found zero ties and zero half-down differences over 4,096 LUT entries and 65,536 Gray16 inputs. Minimum distances were 0.0000152588 and 0.49609375 code respectively. These are measurements, not portable LUT bounds. The row excludes the tie points only. It gives no positive-width exemption around them. Exact delivery checks still apply, including a LUT tie if another runtime produces one.

## Evidence limits

**Paper.** The row still conditions admission on catalogue kills. [Amended X70(7)](../README.md#L71) separates those tests from admission. Neither mutant above needs that bias. Retain the catalogue as separate controls. The V bypass covers the finite word domain. The E constant proves one rounding decision, with no equivalent full input sweep. Only observed in-memory source hits are credited. Consumer ancestry, first presentation, archive custody and real warm reads await [X69](RN2-runner-contract.md#L23) and [destination custody](RN2r-review.md#L54).

**Measured.** The dependency-free [Rust probe](/home/ash/.cache/rb83-1213/src/main.rs) ran with `cargo +stable run --offline -j 3` and local TMPDIR and target. Formatting and Clippy with warnings denied passed. Optimized and debug [results](/home/ash/.cache/rb83-1213/probe.log) matched. I checked 24 endpoint and Height pairs in the eight [records](/home/ash/.cache/p15c-1213/r3/replay.tsv) and matched the SHA-256 of each of four reference PNGs to its replay. I did not rerun the full admission model, native host, guest, GPU, writer or reader. The verdict concerns the test schedule.

Verdict TG174: reject 23a949c0c65b5a90
