# D26V · Pair check of D26 (X26, X31)

2026-12-13 15:54 UTC. **Source** pin `plugins-effectcraft@c365cc90aa69` (read with `git --no-lazy-fetch show`). E = `crates/engine/src/`, R = `crates/render/src/`. Cases are **paper**; outcomes of new code are **hypothesis**.

**Verdict: agree with changes.** Every cited range I read says what D26 claims, and I found no mismatches. Not read: R/pipeline.rs:1469–1496,1694–1725 and the body of E/cmd/mask.rs:118–138 (unverified). The four "before" blocks match the current lines 234, 441–444 and 1273–1277 and AE026 byte for byte. The X26 design needs a rebase that can fail, so replace it with the simpler rule below. The X31 cases miss two of the three cheap wrong hosts.

## Findings

| # | Finding | Falsifying case → value the wrong implementation yields |
|---|---|---|
| F1 | **Rebase (decision-changing).** History holds `before` snapshots only (E/history.rs:193–198; E/session/edit.rs:89–98). Units 1–2 give S0→S1→S2, the mask edit S2→S3, unit 3 S3→S4. D26's history [mask, Job] needs the state "S0 plus the mask edit". It never existed. The user's command is not kept (`edit` takes a closure, E/session/edit.rs:89–100), so building that state means diffing S2→S3 and re-applying it on S0. That is a three-way merge of whole projects. It fails when the user edit depends on a Job write. "Validate … before replacing history" moves the failure to the end of the run. Then the history is already published, and no state is defined for it. | Hard counterexample below. |
| F2 | **Hard counterexample.** Between units 2 and 3, the user changes the frame-1 key the Job wrote from 20% to 50%. To rebuild S0 + edit, the key must exist in S0. It does not, so the rebase fails. D26's escape is "a user edit that would invalidate the open group" stops the run. That gives a defined state only if "invalidate" means "touches a path the open group wrote". D26 never defines the word. Its `Conflict` case covers the reverse direction: unit 3 overwrites the user's path. | Simple rule: history [Job (2 keys), key edit], cursor 2. Undo trace (key count, frame-1 value): (2,50%) → (2,20%) → (0,–). An undefined rebase either drops the edit (the pinned helper: (3,…) → (0,–)) or must invent a key. |
| F3 | **The simpler rule is enough and cheaper.** Tag each history entry with its run. On any entry not from this run, close the group: fold only the run's contiguous suffix since its baseline. That is exactly what `collapse_undo` does now (E/background/jobs.rs:326–333), with no rebase. Then stop the run and invalidate the cursor. Never fold across a user entry. This keeps the user edit in order, adds 1 tag and 1 check, and needs no merge. Undo then goes back in the user's real order. (Continuing in a new group would also avoid the rebase; that choice is the owner's.) | D26 case under this rule: unit 3 never runs. History [Job (2 keys), mask]. Trace (key count, vertex x): (2,12) → (2,8) → (0,8) → (2,8) → (2,12). Pinned helper: (3,12) → (0,8), one step, mask lost. |
| F4 | **Does D26's trace follow?** Yes, but only from its own rule: [mask, Job] gives (3,12) → (0,12) → (0,8) → (0,12) → (3,12). The (0,12) state is the rebased S0' from F1. So the trace tests the part that can fail. Replace it with the F3 trace. | As F3. |
| F5 | **New negative, not in D26.** `trim` drains the oldest entries past `undo_levels` (E/history.rs:209–215). If the baseline is drained, `collapse_undo` finds no `Arc` match and returns silently (jobs.rs:328). The units then stay as separate steps. | `undo_levels` 2, Job of 3 units, no user edit. Expect 1 Job step. Pinned: 2 separate unit steps, no fold. |
| F6 | **Light case passes "first two lights".** With exactly two lights, a host that sums only the first two gives (0.25,0.50,0). That passes the order, reorder and 12.5% steps. | Add a third active ambient light, blue 12.5%, placed first. Expect (0.25,0.50,0.125). In the order blue, red, green, the first-two host gives (0.25,0,0.125). The pin's `.first()` (R/fx_host.rs:43) gives (0,0,0.125). In the order green, red, blue, the first-two host gives (0.25,0.50,0) and still fails. |
| F7 | **Stage case may pass a (layer, time) cache.** One probe samples one stage. If Source and Masked run as separate renders with a cold cache, a stage-less cache passes. | One probe instance reads Source then Masked of the same peer at the same frame, warm cache, then reversed. Expect alpha at (150,50) Source 1, Masked 0. Stage-less cache: Masked 1 (Source first) or Source 0 (Masked first). |
| F8 | **Queue case passes "project at enqueue, presets at start".** The case changes only the solid. At the pin, presets are already copied at enqueue (E/cmd/render_queue.rs:623–625), so the case cannot tell the two apart. | After enqueuing A, change the Movie default render template from Full to Half and the output default from EXR to PNG. Expect A at 200 × 100 px EXR. Wrong queue: 100 × 50 px PNG. |
| F9 | **AE026.** 12 columns, id kept, status `partial` is honest: live light binding is withheld. Small gaps: the acceptance has no case for the new refusal, and the evidence column does not cite D26. | Add to acceptance: "delete the bound centre: expect a refusal naming its ID, no output file." Evidence `paper:W05:AE026;paper:D26`. |

## Exact replacement text

§3.7 "After": replace the sentences from "Record changes by run" through "invalidate the cursor." with:

```markdown
Tag each history entry with its run. Fold only the run's contiguous entries since its baseline into one
step. Never fold across another entry. On any user edit during the run, close the group, stop the run and
invalidate the cursor before recording the edit. Undo of unfinished work also stops the run. A baseline
trimmed by the undo limit is an error, never a silent skip. Refuse an unsafe overlap with `Conflict`
before publishing a unit.
```

Case: replace "Expect history [mask edit, Job] … Require the original key values on redo." with "Expect history [Job, mask edit], oldest first, and no unit 3. Track (key count, vertex x in px) through both undos and both redos: (2,12) → (2,8) → (0,8) → (2,8) → (2,12). Require the original key values on redo. The pinned helper yields only (3,12) → (0,8). Repeat with the user setting the frame-1 key to 50%: expect [Job, key edit], cursor 2. Repeat with no user edit and an undo limit of 2: expect one Job step." Keep the `Conflict` sentence.

§9 light case: after "red first", add "and a blue ambient light at 12.5% placed first"; change the expected values to (0.25,0.50,0.125) and (0.25,0.125,0.125).

§9 stage case: add "One probe reads Source then Masked of the same peer in the same frame, then in reverse order."

§9 queue case: after "then enqueue B", add "Then change the Movie render template to Half and the output template to PNG. Expect A and B at full size in EXR."
