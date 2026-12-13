# RB144 · correctness review of SolidCraft SO121 round 3 (gate SG1/SO-R1)

**Reviewer:** RB144 (Claude Opus 5.5, high). **Started 21:45 UTC, written 21:58 UTC, 13 December 2026** (`date -u`).
**Row:** `SO121` in `docs/system/plan/work/P20-solidcraft-gates/solidcraft.tsv`. `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates` printed `c98f762138c56f5a`, as the brief states.
**Pin:** `solidcraft@979804475607` (commit `979804475607c41c923b03001259d636a620a88f`). The checkout HEAD is `1dd23931a853`. I read the pin only with `git --no-lazy-fetch show`. I ran no cargo in any app checkout.

**Order of work.** I read the row, RB123, RB124, AX1, RN2 and the pinned source first. I wrote my findings to `~/.cache/rb144-1213/notes-pre-report.md` (SHA-256 `30dc6227…e67e`) at 21:52 UTC. Only then did I read the committed `report.md` Round 3 section (lines 3–348, identical to HEAD). I did not open any writer scratch directory.

## Decision

Reject. A wrong host passes every case, the held procedure and the null with probability **1**. It sits outside the row's declared residuals. This is the brief's hard counterexample.

- **F1 (reject).** No clause ever loads a design into a process that has already evaluated a stock. The pin has two routes that do this:
  - the in-session reload `file.revert_saved`, a history-replacing command that X71 covers;
  - the disk tier `opened-designs`, which keeps the model of a design opened without a saved model. The row saves with `cache false`, so the tier is live.

  The row neither lists nor declares either route. Three stale-target hosts pass with probability 1. A one-clause fix catches all three in the model.
- **F2 (reject unless the lead reads the band as narrow).** A guest that plans an inscribed radius for nearly square stock passes with probability 1. Here, nearly square means the cross lengths differ by less than 0.5 mm. The admission rule removes that region from every draw, and no fixed case is near square. Under an unconditioned draw it would still pass with probability 0.648. The row states no δ for "narrow bands". The fix is one fixed control.
- RB123's finding is closed. RB124's checks are kept. Every admission sentence is class a or b; none is class c.

## 1 · Admission sentences (amended X70(7))

All quotes are from the acceptance cell. The classes follow AX1: a = legality or feasibility, b = a reference-only margin, c = conditioned on a fault.

| Sentence | Class | Note |
|---|---|---|
| "Generate both before admission. On any failure redraw both from the continuing stream. Block after 500 attempts." | a | Procedure only. |
| "Admission uses only R on legal inputs." | b | |
| "Require pairwise initial lengths at least 0.5 mm apart" | a | It names no fault. It does remove 7.7% (mm) and 8.1% (in) of the stated grid, including the near-square cross region where F2's guest lives (2.6% / 2.7%). See F2. |
| "walked w distinct from prime, walked d distinct from d-prime if used, both group entries different from baseline" | a | An edit must change its value. |
| "flip 2H<r−1 and far H above cross H by more than 2r+0.5 (mm)" | b, never binding | By construction flip·s ≤ r/2−1, so 2H ≤ r−2. Likewise far·s ≥ H+2r+1. Neither predicate can reject a draw that passes the H range. The report says the same (line 216). |
| "At baseline and through all branches require H in [1.5,130] mm and r≤60 mm" | a | Feasibility. The 1.5 mm floor at flip needs a reopen r of about 5 mm. RB123 measured that this drops about 1.6% of the grid. |
| "Require max(\|Δr\|,\|ΔH\|)>0.02 mm on exactly the following edges …" | b | Reference margin on the listed edges. |
| "Check unchanged R separately on capture, refused Redo, export, save and first reopen." | b | |

No sentence is class c. `initial 2H>r+1` is gone. This agrees with AX1 line 31.

## 2 · Area-rank host and the squat control

- **C6 is in both units.** The cases are [30,40,3.125] mm and [1.2,1.5,0.125] in, on Z with a=0.5 mm. Each runs in all 16 modes, j=i and i+8 per block, 32 sessions in total. Insertion is squat in both: r−2H = 19.25 mm and 18.546 mm. The probe reproduces r = 25.500000000 mm and 24.895903345 mm.
- **The squat refusal guest fails.** RB123's `G_squat` refuses or inscribes when 2H ≤ r. It fails at P(2) on both C6 designs and on the squat members of draws 2, 5 and 7. The probe lists all five as squat at insertion.

Area-rank host variants. The probe models the stored cap rank set at insertion and substituted on reopen, in both tie orders, over 40 designs: C1–C4, 18 C5 insertion states, 2 C6 and 16 drawn.

| Variant | Fails | Deciding clause |
|---|---|---|
| Rank always | 40/40 in both orders | P(12): flip (caps lead) or far (side leads) |
| Rank only when the profile is not square (2r ≠ H) | 40/40 | Same as above. Every tested state is non-square. |
| Rank only when the profile is square (2r = H) | 0/40 | Passes. This is an exact-value fault, in "unsampled values". |
| Rank only when H is an integer number of mm | 0/40 | **Passes.** No first-reopen, cross, flip or far state has an integer H while the rank disagrees. C6 is deliberately fractional. This is an integer-lattice fault, inside "unsampled values". |
| Rank only at non-integer H | 40/40 | P(12) |

The same blind spot applies to the guest. A guest that refuses squat stock **only at integer H in mm** passes. The five squat insertions are all fractional: 3.125, 3.175, 5.970, 7.823 and 6.3627 mm. Under my uniform sampler only 0.0185% of mm designs are squat with an integer H, so the eight-draw pass probability is about 0.997. The report tests only the converse guest, "accept squat only at integer H", which C6 does catch.

Both integer-gated faults are inside the declared residual "unsampled values", so neither is a reject ground. Both are free to close: set C6 mm height to 3 mm (RB123's original value) and round its far up to a whole millimetre. Add both to the catalogue.

## 3 · History commands at the pin (X71)

All cites are at `979804475607`, under `crates/`.

| Command | Source | Issued and compared at first delivery? |
|---|---|---|
| `edit.undo` (single step; one entry may carry `undone_steps`>1) | `engine/src/cmd/edit.rs:81–88,396–414` | Yes. P(2), P(4) and P(7) issue it once per edit, plus P(8), P(10) and P(12). The row says: "Compare current document and history … including first Undo and Redo, one step each", with `obs.first_delivery@1` at every command. |
| `edit.redo` | `edit.rs:89–96,416–426` | Yes, on the same steps. A refused Redo is compared in P(8) and, in empty mode, in P(10). |
| `edit.checkpoint` | `edit.rs:105–110,618–633` | Yes, P(6). Stacks are recorded. |
| `edit.restore_checkpoint` (replaces both stacks; `keep` and `forget` options) | `edit.rs:111–116,636–660` | Yes, once in P(10), with ordered stack snapshots and `redo_watch`. `keep` and `forget` are not issued. With a single checkpoint, `keep` changes only retention, which nothing reads afterwards, so I do not count it. |
| **`file.revert_saved`** ("reads the active design again from the file … the history with them" is lost) | `engine/src/cmd/file.rs:106–115,518–521` → `open` → `Session::replace_design` (`engine/src/lib.rs:2767–2853`) | **No, and not declared.** Like checkpoint restore, it returns the live design to a stored state in one command and replaces both stacks. `replace_design` carries the checkpoints across the reload with their evaluations stripped (`lib.rs:2807–2809,2852`). It is also the in-session reload route F1 needs. |
| `doc.recover` | `file.rs:233,6467–` | No. It needs a crash-recovery package the procedure never creates. I would accept a one-word "recovery" in the uncredited list. |
| `timeline.rollback`, `roll_to`, `step_back`, `step_forward`, `roll_to_start`, `roll_to_end` | `edit.rs:175–204` | No. These are marker moves, declared uncredited as "marker and configuration edits". |

The brief's list (undo, redo, checkpoint restore) is complete for the Undo and Redo kinds. It misses `file.revert_saved`.

## 4 · Unverified items: live F2 cache adoption and native runner delivery

- **A host that skips F2 cache adoption.** It recomputes F2 cold at every prime reset. The geometry, files, names and stacks are bit-identical to the reference, so no shape, file or history clause can see it. Only the clause "Each prime reset requires an actual cached F2 adoption" decides it, and only through two runner observables:
  - `obs.handoff@1`: "On reuse require an observed lookup, fill and use with the exact eligible predecessor" (RN2 line 34);
  - `obs.route_trace@1`: "Hits cite cold work" (RN2 line 36).

  The row binds both at every command. Under X69 this is named, not a gap.
- **Positive-control risk, not a wrong host.** The pin checks the whole-state store per feature before the change store (`doc/src/eval.rs:10731–10747,10913–10927`). Adoption at F2 is therefore reachable. The report's retention argument (4,096 entries, 64 MiB state and 2 GiB change budgets, `eval.rs:3052–3054,3310–3318`) is a source deduction plus a synthetic store replay. If the live trace shows no adoption at a reset, the reference fails its own row. I did not verify this either.
- **Native delivery.** Whether the first delivered result after each command is the commanded state is decided only by `obs.first_delivery@1`, which the row binds. This is unverified until the runner runs.

## F1 · reject · reopen into a warm process or warm design cache is never exercised

**Hard counterexample: does any clause open two stocks in one session?** No.

- P(3) inserts the STL into a disposable empty session. That session holds a mesh body, with no F2 and no hole, and is then discarded.
- P(12) opens the saved bytes "in an empty profile". RN2's `obs.native_state@1` makes that a new process with runner-owned empty profile, state, recovery and cache directories (RN2 line 40).
- Within the original session the stock changes only through edits and history, never through a load.
- Even if P(12) ran in the original process, the state saved in P(11) is B₀. B₀ is also the insertion state, which is the first stock that process saw. A stale first-stock target would coincide with the correct one.

**What the pin does on a load.**
- `doc.open` and `file.revert_saved` both swap in a fresh `Session` through `replace_design` (`lib.rs:2767–2853`; `file.rs:2436,2463,2531,2620`).
- A design file without a saved model uses the `opened-designs` disk tier (`OpenedEvaluation`, `file.rs:2668–2760`). It is keyed by `design_key(content, absolute path)`. The first open that rebuilds writes the model on its own thread (`KeepOpened::write`, `write_after`). Every later open of the same content and path takes that kept model instead of rebuilding.
- The row saves with "cache and preview false", so the tier is active. The runner's empty cache directory keeps it cold, and nothing ever opens a second time.
- The row and report never mention this tier. `grep -i 'opened-designs\|OpenedEvaluation\|revert'` finds nothing in either.

**Wrong hosts that pass with probability 1.** Each one is correct everywhere except on a load.

| Host | Behaviour on a load | Row as written | With the fix below |
|---|---|---|---|
| `FirstStockOnLoad` (the brief's) | Resolves `Made(F2,Top)` on the load, but uses the cap plane of the first stock this process evaluated. | passes 40/40 | fails 40/40 |
| `LastStockOnLoad` | The name and cap memo survives `replace_design`, so the last evaluated stock's cap is used. | passes 40/40 | fails 40/40 |
| `KeptByPathOnly` | `opened-designs` is keyed by path alone and ignores the content digest, so a later open at the same path takes the old kept model. | passes 40/40 | fails 40/40 |

The probe model: hole floor = target cap plane − 1 mm, failing when it is more than 0.0001 mm from the current H/2 − 1. This is the row's floor-depth tolerance. In every design the stale plane differs from the true one by at least the far-minus-baseline height. So each of these hosts drills at the wrong height after the load. With the row as written, they are simply never asked to.

**Why it is outside the declared residuals.**
- X70(4) requires the row to list the cache tiers in the pinned host source and force each deterministically. `opened-designs` is a pinned tier that holds the very model the reopen checks, so "unrelated caches" does not fit it.
- X71 requires every exposed history operation to be issued as one command, or named uncredited if unavailable. `file.revert_saved` is available.
- "Reopen classes beyond the three edits" covers edits after the reopen, not the way the design is loaded. "Sequence-specific faults beyond the named histories" cannot absorb an operation that X71 requires.

**One-clause fix (the probe's `fix3`).** Add this after P(12):

> (13) In the reopened process, after far's Undo and Redo, wait for the runner-observed `opened-designs` write, issue `file.revert_saved`, and require the first-reopen state with kept-model adoption under `obs.handoff@1` and empty stacks. Then set height to far, `file.save` to the same path with cache false, issue `file.revert_saved` again, and require the far state, rebuilt with no kept adoption, together with all name, cut, wall, floor and STL checks.

The first revert forces the tier's take branch, and the second forces its miss on changed content at the same path.

- The probe's `fix1` (opening a differently shaped save of the same design at the same path before B₀) also catches all three.
- `fix2` (only `file.revert_saved` after far, with unchanged content) catches `LastStockOnLoad` alone, so it is not enough.

If the lead prefers not to run it, the row must declare "loads into a process or design cache that already holds an evaluation of the stock (`file.revert_saved`, a second `doc.open`, the `opened-designs` tier)" uncredited. X71 then requires withdrawing the closure claim for the reopen class.

## F2 · reject (borderline) · near-square stock at insertion is never planned

**Wrong guest.** `G_sq` plans an inscribed radius, max(Lp,Lq)/2 + a, when |Lp−Lq| < 0.5 mm, as if turning a square bar to its inscribed size. Everywhere else it is correct. It plans once, at P(2), so only insertion states matter.

**Why it passes.**
- Admission requires every pair of initial lengths to be at least 0.5 mm apart.
- No fixed case comes close. The smallest cross gap at insertion over C1–C4, all 18 C5 states, both C6 and all 16 printed draws is **2.000 mm** (C1 on Z). Among the drawn designs it is 3.772 mm.
- So the pass probability over eight admitted draws is **1**.

**Not covered by the residual, unless the lead rules otherwise.**
- My uniform sampler is not the row's generator. On the row's stated grids it puts 2.64% (mm) and 2.72% (in) of designs in the band.
- Without the admission rule, the eight-draw pass probability would be (0.9736 × 0.9728)⁸ = **0.648**, which is above 0.05 either way.
- The row declares "narrow bands" but, unlike X70(2), states no δ. Its own separation margin is 0.5 mm, and this band is 1 mm wide in Lp for fixed Lq.
- Exact square stock, Lp = Lq, is the most common bar-stock input. A guest keyed to exact equality sits under "unsampled values". The 0.5 mm band does not obviously do so.

**One-clause fix.** Add a fixed near-square control, for example C1 with [20,20,30] mm on Z and [0.8,0.8,1.2] in, in every mode, as C6 is run. Keep or relax the pairwise rule for the other pairs. Alternatively, state δ = 0.5 mm for cross-length bands in the uncredited list.

## RB123 and RB124

| Item | Status | Deciding text |
|---|---|---|
| RB123 F1: `initial 2H>r+1` (class c) and the squat guest | **Closed** | Condition deleted. C6 squat in both units and every mode. `G_squat` fails C6 and draws 2, 5 and 7. |
| RB123 suggestion: say that the guest waits on `missing:model.cylinder` in the row | **Closed** | P(2): "The guest step waits on SDK operation missing:model.cylinder." |
| RB123 hard counterexample (Box coplanar cap when targets are omitted) | Unchanged and still correct | Explicit `targets ["Stock"]`. Omitted targets are declared. Owner trace via `obs.route_trace@1` and `obs.handoff@1`. |
| RB123 seam pin note | **Closed (disclosed)** | Report lines 92–111. I compared all 24 cited spans between `979804475607` and `fbbba21c490a`, the revision `seams.tsv` uses for SO-01, 02, 05, 06, 27, 73 and 117. Ten spans differ at the same line numbers: `eval.rs` 10731–10747, 10913–11020, 25644–25778 and 32636–32654; `features.rs` 2259–2272 and 7417–7424; `lib.rs` 6077–6158; `io/src/lib.rs` 1599–1629 and 2921–2942. The other fourteen are identical. This matches the report's table exactly. The seam records still certify the older commit. |
| RB124 fixed geometry and gaps | **Kept** | C1–C4 min gap 0.041517053308 mm and C5 min 0.178509966765 mm (report line 222) equal RB124's figures. C6 adds 0.352800264552 mm. |
| RB124 213 level pairs and the rotation ablation | **Kept** | Report line 284. C5 is unchanged. |
| RB124 single class table | **Kept** | X→(d,w), Y→(h,d), Z→(w,h) drives group, reopen, witnesses and last class (row and report line 120). |
| RB124 draws 0 and 2 | Draw 0 **kept**; draw 2 **replaced** | Draw 0 matches RB124's printed values field for field. Draw 2 now enters on attempt 1, because its old first pair failed only the deleted condition. I did not replay the generator; that is RB145's job. |

## Other observations (no reject)

- **The name-following hole still works.** A host that keeps the saved numeric point fails at the first height-class walk edit. The probe's reference model reproduces that the hole moves with H/2.
- **Pinned checkpoints survive a load** (`lib.rs:2807–2809,2852`). `edit.restore_checkpoint` after `file.revert_saved` can bring back the pre-revert design and its history. Nothing in the row reaches this. If the F1 fix adds `file.revert_saved`, a restore after it is worth one more line, or a declaration.
- **The tier write is asynchronous** (`KeepOpened::write`, its own thread). X70(4) treats a tier the runner cannot force as uncredited. This one can be forced, because the runner owns the cache directory and can wait for the file. `wait_for_kept_designs` (`file.rs:2752–2757`) exists at the pin.

## Probe

- **Source:** `~/.cache/rb144-1213/probe/src/main.rs`, SHA-256 `45a765e9e4e2a4ab22445c30a7eba63c1c5deb08cbb483062088b1120d3e3383`. No dependencies and no comments.
- **Manifest:** `Cargo.toml`, SHA-256 `ac60cb2c77a0b10951684c700fa0f089cbdc08798f3694f9870f55cc5188ee0a`.
- **Build and run:**

  ```sh
  TMPDIR=~/.cache/rb144-1213/tmp CARGO_TARGET_DIR=~/.cache/rb144-1213/target cargo build -j 3 --offline --release
  ~/.cache/rb144-1213/target/release/rb144probe
  ```

- **Output:** `~/.cache/rb144-1213/probe-out.txt`, SHA-256 `a2dc4fe59497308bb80cfcccbc65e6eeb9aedfc4b15ad761f4ded2796274e36a`.
- **What it does:**
  - **Inputs:** R for C1–C4 and C6 as printed, the 18 C5 insertion states (with flip and far recomputed by the row's formula) and the 16 printed draws, parsed from report lines 236–268.
  - **Insertion properties:** cross gap, pairwise gap, squatness and integer H for every design.
  - **Area-rank host:** six gated variants in both tie orders.
  - **Document loads:** a state-sequence model of the row's sessions for the three load hosts under the row and fixes 1–3.
  - **Region fractions:** a uniform-grid sampler with seed `0x0b14412130000001`. This is my sampler, not the row's generator.
- **Key lines:**

  ```text
  designs=40 min_cross_gap_at_insertion=2.0000 squat_with_integer_mm=0
  only integer-mm H                  top-first fails=0 bottom-first fails=0 fixed designs failing either order=0/24
  first-stock-on-load      row=0 fix1=40 fix2=0 fix3=40 of 40
  last-stock-on-load       row=0 fix1=40 fix2=40 fix3=40 of 40
  kept-model-by-path-only  row=0 fix1=40 fix2=0 fix3=40 of 40
  mm cross_gap<0.5mm=0.02639 pairwise_gap<0.5mm=0.07704 squat=0.16995 squat_integer_H=0.000185
  near-square inscribed guest, 8 unconditioned draws: pass=0.6476
  ```

## Limits

- I ran no SolidCraft build, native control, guest, runner, kernel, STL writer or reader. Everything about the pin is a source reading. "Measured" means my dependency-free model only.
- The load-host model treats every load as the same path. Fix 1 catches `KeptByPathOnly` only if the differently shaped save uses the same path as B₀.
- I did not run the pin's `opened-designs` tier. I read that it is active for files saved without a model and that it keys by content and path (`file.rs:2701–2713`). That it actually writes during a runner reopen and is taken on revert is unverified.
- I did not replay the row's generator, the edge-gap admission, the 69 catalogue mutants or the session counts. Those are RB145's scope.
- I did not check whether `model.faces` exposes cap roles directly.
- No web sources were used.

Verdict SO121: reject c98f762138c56f5a
