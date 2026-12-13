# RB170 · SolidCraft SO121 round 4 correctness review

13 December 2026 UTC · SG1/SO-R1 · independent source review and Rust model

**Reject.** RB144's reload and near-square findings are closed. The C5 coverage, updated C6 and the corrected draw orders reproduce. A different wrong host passes with probability **1** over eight admitted draws. Its Hole operation leaves a second, sealed boundary inside Stock. The exact body loses material on every tested insertion of F3. The checks still pass even when the exporter faithfully writes the defect.

**Reviewed input.** `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` printed `7a5529be2b06b98d` for [line 65](P20-solidcraft-gates/solidcraft.tsv#L65). The [manifest](P20-solidcraft-gates/gates-solidcraft.tsv#L2) agrees. Round 4 was present in Git checkpoint `d72cca73fd378965c3f4fefd8dadb40b4a60bead`. Its [report](P20-solidcraft-gates/report.md#L3) blob `bbf0ba664251e8248ed50e538892a87f1ad5bb92` and study SHA-256 `e8292b57f49707187fc6580f22ba7d872b785b68a919e97ddaf5fa78469db7c1` matched the working files. Branch history still showed Round 3 for the report at inspection. I used the checkpoint for the Round 4 transcript and no writer scratch.

## Finding · The exact cut can leave an extra shell

**Source and workflow.** A user selects the Box, adds editable round stock, drills its top and changes the Box dimensions. The proposed [`cad.feature`](../../sdk.md#L1440) uses [`tx.cad()?.insert`](../../document-api.md#L2127) with `document.read` and `document.edit`. Planning requires `missing:model.cylinder`. Native `solid.cylinder`, `solid.hole`, history and file commands are runner controls. A do-nothing guest leaves only Prism and fails P(2).

All app citations are under `crates/` at SolidCraft `979804475607c41c923b03001259d636a620a88f`. The checkout HEAD was `185db6fb8ce0eae6341a3d13d628d361ab1b9998`. The pinned Box and Cylinder are built at `doc/src/eval.rs:32637–32654`. The Hole maps targets to participants and names their face first at `engine/src/cmd/features.rs:7417–7424,2259–2272`. Name resolution and the axial intersection precede the cut at `doc/src/eval.rs:25686–25705,25764–25778,31314–31323,31350–31366`.

**Hypothesis.** Let the host perform the right single named cut on Stock. Its Boolean result retains an erroneous internal void shell in the same material region. Keep the actual F1–F3 definitions, tool inputs, participants, hits, history, reuse and file reads correct. The fault is in the resulting exact solid. It needs no extra feature, body, guest action, hidden publication or forged receipt. A material region with inner voids remains one piece at the pin (`kernel-solidcore/src/body.rs:5315–5331`).

In local cross coordinates x,y and depth t from the top, all in mm, remove the interior of

```text
|x − p| + |y| + |t − d| ≤ 0.15
```

from the otherwise correct drilled solid. Test either centre independently. A at (p,d) = (0,1.25) lies below the floor. B at (1,0.5) lies beside the bore. Each removes 4 × 0.15³ / 3 = **0.0045 mm³**. These are two instances of one fault.

- **P(2–3)** sees the correct bare stock. P(4) Undo restores it. Redo returns the faulty drilled solid. The same rule applies after each later edit, reuse, rebuild and revert. JSON stores the right design. Both saves omit the evaluated model.
- **Shape and Name and cut** still find exactly Prism and Stock, the right cylinder line, radius, caps, coaxial inner wall, floor and resolved name. A spans depths 1.10–1.40 mm. B spans radii 0.85–1.15 mm. Neither touches any required classification at radii 0, 0.49, 0.51 mm and depths 0.01, 0.99, 1.01 mm. At each void centre the correct classification is inside and the mutant gives outside.
- **Drilled STL** can carry all eight extra planar facets, wound toward the void. Every edge still occurs once each way. Total signed volume stays positive. The rim and floor ring stay fixed. A is behind the first axial hit at depth 1 mm. B misses that ray. The pinned writer converts the supplied triangles (`io/src/lib.rs:1599–1629`). Agreement with that conversion preserves the extra facets.
- **X69** can truthfully bind the entire wrong result through first use. Recording a different digest supplies no expected shell count. The row asks `inspect.measure` for body membership and bounds. It never compares Stock's shell count, full face set or material volume against the intended cut.

**Why this is in scope.** The error is already in the analytic Stock at P(4), before any drilled file exists. It persists with perfect meshing. It changes topology on every listed input and both return orders. No unsampled input, extra body, raw face number, different kernel, omitted target or untested history is involved. The residual for unsampled mesh defects does not exclude extra native boundary shells. The distinction matters even on C1 alone. The comparison would need to exclude untested native topology expressly to narrow the claim that far.

**Probability.** H is at least 1.5 mm throughout admitted designs. Every cross length is at least 2 mm before nonnegative E and allowance, including d′ because subtraction starts at 20 mm. Thus r ≥ √2 mm. Both voids fit with positive clearance throughout the held domain. Fixed controls were checked separately. Neither location depends on the random word. The conditional escape probability is 1 for any eight admitted pairs.

**Measured.** The probe compared both exact membership functions with the reference over 945 distinct (r,H) pairs. For each of 251 distinct reopened (r,H,c) triples it made a drilled reference mesh and both faulty meshes. It checked f32 vertex and normal conversion, winding agreement, opposite edges, signed volume, rings and the first inclusive axial hit. All three passed. Counting edge-connected shells separated **1 versus 2 on 251/251 triples for each mutant**. C1's representative mesh changed from 96 to 104 facets and from 899.250046 to 899.245546 mm³ signed mesh volume. Those are tessellated volumes.

**Smallest fix.** On every first delivery of exact Stock require a successful closed-body measurement and `kernel.shells == 1`, including after the cut, on hits and after reload. Refuse missing measurements. This is independent of face splits and numbering. Solidcore uses `Body::shell_count` for an exact body (`kernel-solidcore/src/measure.rs:42–53`, `body.rs:5315–5320`). The engine exposes it at `engine/src/cmd/inspect.rs:291–310,416–425` and `engine/src/schema/inspect.rs:1041–1064,1091–1098`. Use full measurement on the exact body. A mesh body reports one by construction. Keep the extra-shell host as an X70 historical control. This check closes the demonstrated fault. A claim covering all other exact shape errors would need a stronger invariant or a stated residual.

## RB144 reload checks

**Source.** `file.revert_saved` calls open on the active path. Plain JSON reading hashes all bytes and incorporates the parsed format. `OpenedEvaluation::find` uses that content, the absolute path and kept identity. Lookup precedes adoption. The design is replaced with a fresh session. See `engine/src/cmd/file.rs:518–521,2567–2573,2619–2642,2701–2725,2742–2757,2925–2937`, `io/src/design.rs:1518–1524,1643–1663`, `io/src/design/import_cache.rs:122–151`, `io/src/design/native_cache.rs:52–64` and `engine/src/lib.rs:2436–2454,2598–2600,2807–2811,2823–2824,2852–2857`.

Let B be baseline, C cross and F far. P(12) reads B cold and fills the private tier. P(13) requires the completed write. The first revert goes F → B with a kept hit. The second goes C → F with a miss and rebuild. Both start with Undo and Redo populated. The modeled stack lengths are (3,1) and (1,1) respectively. Both must end at (0,0).

| Wrong implementation | Result and deciding clause |
|---|---|
| Use first stock on load | Fail 592/592. Second revert requires F's first geometry and hole floor. |
| Use last stock on load | Fail 592/592. First revert must leave F for B. |
| Key by path or by path and whole-second mtime | Fail 592/592 each. Same path and Unix 1700000000 s, 0 ns force a collision. P(13) requires both a miss and the **live far model**. Even ignoring the lookup, the smallest stale cap and floor displacement was 5.61848 mm against 0.0001 mm floor tolerance. |
| Key by path and length, or path and first-block digest alone | Fail under P(13)'s pinned key bound to the actual lookup. The runner must compare the lookup operand to the independent full-content key under `obs.handoff@1` and `obs.route_trace@1`. A separate correct digest beside a weaker lookup has no custody. A block containing the entire file supplies all bytes. |
| Revert from the kept model without reading the file | Fail 592/592. Even the correct B hit requires the actual read, handle timestamp and producer under `obs.file_fields@1`, `obs.native_state@1` and `obs.handoff@1`. |
| Rebuild B instead of adopting it | Fail 592/592. P(13) requires actual first-hit use. P(5) independently requires F2 adoption on each prime reset at `doc/src/eval.rs:10731–10747,10913–10927,11010–11020`. |
| Restore geometry but retain Undo, Redo or both | Fail 592/592 each. P(13) compares empty stacks on first delivery at both reverts. |

**Limit of the key test.** Equal mtime does not imply equal byte length or prefix. In a synthetic projection, 384/592 lengths collided and 0/592 first 4096-byte prefixes collided. A result-only test would miss that prefix host. The probe compares key inputs before hashing. Separate atomic replacements on one scratch path gave lengths 4358, 4358 and 4359 bytes, the same timestamp and different contents. These are independent controls, not measurements of native JSON. The gate needs the actual lookup binding in [RN2](RN2-runner-contract.md#L32) and destination custody in [RN2r](RN2r-review.md#L56).

## X71 inventory at the pin

Paths below start at `crates/engine/src/cmd/`. Issued commands have the row's per-command `obs.first_delivery@1` comparison. Refusals retain their prior state.

| Command | Source | Status |
|---|---|---|
| `edit.undo` | `edit.rs:81–88,396–414` | Issued P(2,4,6–8,10,12–13). |
| `edit.redo` | `edit.rs:89–96,416–426` | Issued P(2,4,7–8,10,12), including refusals in P(8,10). |
| Counted multi-step Undo or Redo | Same handlers, `edit.rs:483–487` | Unavailable and uncredited. Each request selects one model entry even when the reply reports multiple grouped steps. |
| `edit.checkpoint` | `edit.rs:105–110,631–634` | Issued P(6) with zero or one Redo. |
| `edit.restore_checkpoint` | `edit.rs:111–116,636–660`, `../lib.rs:6106–6121,6155–6158` | Default issued P(10). Compare ordered stacks and redo_watch. Keep, forget and cross-replacement restore uncredited. |
| `doc.open` | `file.rs:69–88,2567–2573` | P(12) fresh JSON open. |
| `file.revert_saved` | `file.rs:106–115,518–521` | Twice P(13). |
| `doc.recover`, `doc.recovery_list`, `doc.recovery_discard` | `file.rs:228–244,6467–6492` | Crash recovery uncredited. Only recover loads a package. |
| `timeline.rollback`, `timeline.roll_to` | `edit.rs:175–179,180–184` | Marker edits uncredited. |
| `timeline.step_back`, `timeline.step_forward` | `edit.rs:185–189,190–194` | Marker edits uncredited. |
| `timeline.roll_to_start`, `timeline.roll_to_end` | `edit.rs:195–199,200–204` | Marker edits uncredited. |

Adjacent commands carry no extra model-history credit. `timeline.compute_all` rebuilds and `timeline.play` requests display (`edit.rs:117–131,662–665`). `edit.repeat` starts a UI tool (`edit.rs:97–104,475–480`). `file.new` replaces the design with an empty one (`file.rs:61–68,499–506`). `file.save` supplies both generations in P(11,13), with no claim for `file.save_as` or `file.save_all` (`file.rs:154–178,205–215,4483–4504`). Separate Form history (`form.prototype.undo`, `form.prototype.redo`, `forms_prototype.rs:158–167`), `drawing.open_file` (`drawing_file.rs:33`), `pointcloud.reload` (`point_cloud.rs:38`) and `tab.view.reopen` (`tab_views.rs:95`) concern other objects or views.

## Admission, C7 and RB145

**Source and measured.** I applied [amended X70](../README.md#L78), [AX2](AX2-admission-confirm.md#L7) and [AX3](AX3-carveout-check.md#L12) to the hashed row. No class-c filter found.

| Draw condition | Class and reason |
|---|---|
| Nonzero seed, axis/unit grids, fixed last roles, two swaps, generate both before retry, stop after 500 attempts | a. Finite procedure. Other permutations and unsampled values are outside scope. |
| Initial pairwise separation ≥0.5 mm, walked w and d distinct from their applicable primes, group changes both members | a. Distinct inputs. C7 independently covers the missing square cross slice. Other shapes outside the fixed slices and held domain are explicitly excluded. |
| H in [1.5,130] mm, r ≤60 mm throughout | a. Feasible geometry with stock below the hole. |
| Flip and far inequalities | b. Redundant by construction. Flooring gives 2H ≤ r−2 mm. Ceiling gives Hfar−Hcross ≥ 2r+1 mm. No insertion rank filter survives. |
| More than 0.02 mm on changing edges and alternative versus walked branch, invariant R on capture, refusal, export, save and first reopen | b. Each comparison uses two scheduled reference states. Reversing an edge preserves its gap. P(13) scores generation and cache outcomes after admission. |

C7 signed gaps are −0.25, 0, +0.25 mm and −0.254, 0, +0.254 mm in the inch fixture. The largest gap including endpoints is 0.254 mm, below the declared 0.255 mm threshold. The exact-square-only inscribed guest fails 16 mm and 16 inch sessions. The nonzero-only guest below 0.5 mm fails 32 of each. P(2) sees at least 4.054025 mm radius error. Every block has four exact and eight nonzero witnesses. Without C7 both guests escape initial planning. Neither result extends to arbitrary near-square combinations on X or Y.

The 144 C5 runs cover 213 level pairs. Removing X leaves 194 and removing rotation zero leaves 195. C6 mm now has H = 3 mm, r = 25.5 mm and far H = 47 mm. C6 inches gives H = 3.175 mm and r = 24.895903345 mm. Whole-mm squat refusal and whole-mm cap rank each fail 16 sessions, two per block. The cap rank shifts in either tie order as the side overtakes both caps.

All eight paired draws entered on attempt 1. The minimum changing gaps in C1–4, C5, C6, C7 and the draws were 0.041517053308, 0.178509966765, 0.352800264552, 0.352800264552 and 0.092494783201 mm. Draws 2 mm, 5 mm and 7 inches remain squat. Mapping roles to classes reproduces the [Round 4 corrections](P20-solidcraft-gates/report.md#L170) to RB145. Draw 2 inches ends on w with order [3,1,2,0]. Draw 5 mm ends on h with [0,1,3,2] and inches on d with [0,2,3,1]. The original insertion filter would exclude those three squat members. The catalogue never selects a retry.

## Reproduction and limits

**Pin comparison.** [seams.tsv](../joins/seams.tsv#L159) lines 159,160,162,163,298,316,362 use `fbbba21c490a4c23f18f25a37293f722fed1f225` for the seven symbols. I compared same-number source ranges by `git --no-lazy-fetch show`. Nine of the original 24 differ, in `doc/src/eval.rs:10731–10747,10913–11020,25644–25778,32636–32654`, `engine/src/cmd/features.rs:2259–2272,7417–7424`, `engine/src/lib.rs:6077–6158` and `io/src/lib.rs:1599–1629,2921–2942`. Three of the 17 Round 4 history and reload ranges differ, in `engine/src/cmd/file.rs:6467–6493` and `engine/src/lib.rs:2401–2454,2767–2857`. These counts include repeated ranges as listed. A line shift alone can cause a difference.

**Measured probe.** Run in `/home/ash/.cache/rb170-1213/`.

```sh
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run -j 3 --offline > out
sha256sum Cargo.toml src/main.rs out
```

| File | SHA-256 |
|---|---|
| `Cargo.toml` | `b8d6b4d8078aa259adf2b2b0cc1582ba10b8d330b59da0fcc039084a1eecbd33` |
| `src/main.rs` | `5ec84f33220d5303827f797fc5929eda0b13412f9ff813f006af3eb7bb43a0c6` |
| `out` | `31fe961f41212f2829e97fe982eb63d320330631e2b39a42b2e49d06088a2063` |

The dependency-free probe models 336 fixed and 256 drawn sessions. It deduplicates geometry, uses cyclic local coordinates and tests both return orders. History reversals reuse the same geometric edges. The stand-in mesh and cache inputs test the stated predicates. I did not run SolidCraft, its Boolean kernel, actual JSON or STL serialization, native cache adoption, guest, recorder or all inherited catalogue mutants. Exact live shell counts and runner custody still need the pinned control. No web sources were used.

Verdict SO121: reject 7a5529be2b06b98d
