# Implementation factory for the Craft plugin kit

**Proposal for a later implementation run.** The [research charter](RUN.md) covers design. This plan grants no authority to start implementation, run costly builds, launch apps, change workflows, publish branches, open PRs or create hosted repositories. Use the current [project rules](../../RULES.md) and the explicit instructions for that run. A ceiling of 15 simultaneous agents includes the coordinator. It does not raise the build or writer limits.

## What counts as progress

Deliver one user-visible behavior through the author SDK, package, runtime, adapter and actual application. A useful first result is a locally packaged glow effect that installs with consent, renders, survives save and reopen, and stops immediately when disabled. The second host must run the **identical file digest**. Count each observation against a named test and version. A planning row can require many proofs. A single glow proof cannot close an entire effects suite.

| What the [previous run](../../LESSONS.md) exposed | What changes |
|---|---|
| The board reported 39/39 units while the windowed proof count stayed at zero. Seven unit definitions were partial or changed. | Freeze the acceptance cases before coding. Display app proofs separately from implemented units. Changing a denominator requires a new spec revision with a reason and the previous count. |
| Fifteen units waited on one API change. Review started after 86% of the code. | Review the first contract and its negative fixture before the first writer. Serialize incompatible changes through a single consumer proof before opening dependent work. |
| Twenty agents competed for scarce builds. One provider limit halted work for nearly four hours. | Allocate by available review, machine and proof capacity. Preserve portable briefs, exact revisions and resumable results. Use the requested providers for independent work. |
| A failed run was reported as green. Polling generated repeated monitor work. Four behaviors disappeared during deletion. | Read results for the exact candidate. React to completion events. Make the old entry-point inventory and its replacement tests prerequisites for removal. |

## Start from the right trees

The coordinator owns one versioned run spec and one board in the project’s `plugins-home` branch. Record the permitted hosts, exclusions, branch and remote allowlist, team and machine limits, test matrix, proof fixtures, stop conditions, and any explicit changes to the usual rules. Only a direct owner instruction changes scope. Close each session by reconciling the board, status and projectash notes. A model change or a new checkout must not reset the evidence.

1. Compare each actual HEAD, branch, tree and clean/dirty state with [BASELINES.md](BASELINES.md). Projectash compares against historical fork defaults. In this snapshot it reports the kit as 379 commits behind `plugins` even though it equals the intended upstream main. Do not use automatic workspace updates to resolve that difference. Keep archive refs frozen.
2. Work only on project branches, one writer per project worktree. For a parallel coding unit use its own approved sibling project derived from the intended project commits. Verify all inherited bases before editing. A single unit can span the kit, host and fixture repositories. Keep separate commits in each. Keep the original WordCraft checkout and other read-only sources out of publication targets.
3. Record the actual dependency graph for the app, CLI, helper and each independently built guest, including features, source and lockfile. A neighboring checkout does not select it. For local cross-repository testing use the documented, uncommitted override and verify the resolved source. Mark that evidence **local override**. A final pin proof requires a clean resolution without the override at an accessible exact kit revision. Until publication is separately authorized and possible, keep that gate pending.
4. Inventory the actual checks and their triggers before estimating capacity. At kit `7c9c70b`, [CI](https://github.com/storytold/craft-extensions/blob/7c9c70be34e13d9c14508b7bc746feee00eecd9f/.github/workflows/ci.yml) covers the old two-crate workspace. At EffectCraft `c365cc90a`, [CI](https://github.com/storytold/effectcraft/blob/c365cc90aa69966e73eee78e0e95263078dd5b40/.github/workflows/ci.yml) runs on main pushes, scheduled, PR and manual events. Manual runs and some PR changes including manifests trigger broad gates. Its affected planner lives in [xtask](https://github.com/storytold/effectcraft/blob/c365cc90aa69966e73eee78e0e95263078dd5b40/xtask/src/affected.rs). The archived `run-gate.yml` is absent. A local project branch has no implied hosted coverage. Where only a broad EffectCraft run is available, leave the hosted requirement open. No workflow edits, settings changes or workarounds are part of this plan.

## Staff the bottleneck

The coordinator assigns one bounded task per agent. Start with the smallest group that covers the active claim. The roles below are capacity envelopes. Retire a role when its deliverable is complete. At full use they sum to 15, including the lead. If the environment offers fewer slots, combine read-only roles or run them in sequence. Reviewers must remain independent of the implementation they assess.

| Maximum | Role and model | Output and access |
|---:|---|---|
| 1 | Astra 6.3 high, coordinator | Owns the queue, assigns paths, coordinates evidence and records decisions. Sole writer of run state. |
| 1 | Fable 5.2 high, strategic review on demand | Challenges a family boundary, irreversible decision or conflict across hosts. Returns a counterexample, alternatives and a deciding experiment. |
| 2 | Opus 5.5 medium and Sol 6.2 medium, workflow researchers | Follow old entry points or source workflows to missing fixtures. Read-only. |
| 1 | Astra 6.3 medium, planner | Proposes a dependency graph, ownership and test coverage. Cannot enlarge the approved goal. |
| 3 | Opus 5.5 medium, Sol 6.2 medium and Astra 6.3 medium, feature writers | Up to three independent vertical slices when authorized and resourced. Each writer owns all affected paths of one slice, including tests. |
| 2 | Opus 5.5 high and Sol 6.2 high, reviewers | Review exact trees and cross-repository invariants. Route work to a different model from its author. Use both for authority, unsafe boundaries, persistence or real-time changes. |
| 1 | Astra 6.3 high, integrator | Assembles the candidate only in its designated local integration workspace. Resolves dependency identity and reports drift. Any fix goes through review. |
| 2 | Sol 6.2 medium and Opus 5.5 medium, proof operators | One packaged app proof and one independent headless or browser proof where machines permit. Read-only source access. |
| 1 | Astra 6.3 medium, defect triage | Classifies failure artifacts, merges duplicate reports and proposes reproductions. |
| 1 | Astra 6.3 high, coverage audit | Challenges unsupported capability claims, proof omissions and legacy removal. Reads the actual registrations and outcomes. |

A person or agent performing integration counts against active code writers while editing. With three writers active, finish or pause one before integration edits. There is one writer for shared contracts, manifests, lockfiles and generated surfaces at a time in any candidate. If a provider becomes unavailable, preserve the handoff, flag the blocked assignment and continue independent assignments on available requested models. No silent substitution of a different provider or lower review effort.

## Allocation and monitoring

Use one record per user-visible slice. A readiness decision requires an approved goal, named app workflow IDs, immutable prerequisites, a concrete success and failure, disjoint write paths, an available reviewer and a plausible path to proof. Contract work starts with a failing fixture or a recorded current behavior. A risky change also names the invariant that must survive cancellation, revocation, stale state or rollback.

On a task completion, review result, check conclusion, proof result, new defect or direct scope change, the coordinator does the following once.

1. Match the result to its task, candidate and attempt. Discard stale completions from the active decision while retaining their provenance. Invalidate descendant evidence that used a changed contract, dependency, binary, fixture or configuration.
2. Stop affected work for an authority violation, data loss, corrupt saved state or unsupported claim. Prefer an exact reproduction and fix. Next prioritize the smallest prerequisite blocking a scheduled proof, then the longest dependency chain to the next milestone. Break ties by the number of independent workflows unlocked and the oldest ready item.
3. Reserve the reviewer, writer, paths and proof destination before assignment. Give each writer one unfinished slice. Start with one vertical slice. Increase concurrency only after the previous slice has passed its actual app proof and its independent review. A pending incompatible change admits only its reference consumer. Additional agents can investigate read-only questions.
4. Stop feeding a review queue when every reviewer already has an assigned candidate. Allow at most one ready candidate waiting behind each active proof operator. If the only browser or GPU lane is unavailable, mark that proof blocked and schedule unrelated work with a usable proof destination. Never accumulate unverified replacements in the same family.
5. Discover gaps by comparing the [workflows](coverage.md), the host's actual registered commands, writers and UI entry points, the generated operation inventory and the recorded assertions. Tag each gap as missing behavior, absent evidence, unsupported by policy, or a genuinely new request. Deduplicate by host, contract, trigger and broken invariant. A new request goes to the proposal list. A missing negative test for the active goal joins its existing slice.

No standing polling jobs. Review and triage agents consume the current evidence bundle once, then return. A blocked state records the specific event required to resume. A passing automated check that retried a failure still feeds triage.

**Resource admission.** Follow the applicable machine rules, including the Mac maximum of three builds, `-j 3`, three test threads, four worker threads per build and the 15-minute command stop. Use one build at a time on archbox, with no full app build there. Keep the documented 60 GB disk floor. Use one target directory per worktree. Check actual free memory, disk, load and prior peak consumption before granting a slot. A windowed proof occupies the single interactive lane. A hardware benchmark needs a quiet machine. Defer competing builds on that machine. If the first candidate's memory cost is unknown, measure it in isolation before increasing concurrency. These limits also apply to tests and proof tools that start nested Cargo builds.

## Dependency waves

These are example assignments for a future approved scope. Each wave can contain several small, separately reviewable commits. The same owner carries each vertical slice through its consumer. The implementation plan decides the rollout order. The dependencies below describe when a claim becomes defensible.

| Wave | Example work | Exit and newly available work |
|---|---|---|
| A. Reproducible baseline | Inventory the current EffectCraft loader, author path, UI and saved records. Capture the current result for one fixture. Design the isolated proof harness using the actual control surface. | The harness identifies the app and fixture, detects a deliberately failed assertion and closes its private session. Recheck historic GPU and EXR failures against the new baseline before putting fixes on the critical path. |
| B. Local package | One writer owns the kit's contribution descriptor, validation, grant checks and SDK example plus EffectCraft's minimal adapter and local plugin window. A separate reader maps old UI and command behavior. | Build the example, inspect the file without running it, deny activation, grant only the selected operation, run it and revoke during queued work. Reopen safely with its build missing. Keep the old path until replacement evidence is complete. |
| C. Portable image operation | Take [EC006](apps/effectcraft.tsv) and [FC064](apps/filmcraft.tsv). One assignment adds the bounded glow operation through EffectCraft. The next maps FilmCraft's clip inputs to that tested contract without changing guest code. | Both apps load the same digest. Compare reference pixels, transparent edges, preview and export, save and reopen, undo and a refused read. A FilmCraft-only change to the guest fails portability. Keep temporal extensions separately negotiable. |
| D. Orthogonal workload | A text specialist tests [WC001 and WC003](apps/wordcraft.tsv) with an offline writing suggestion. A different team can test [PC003](apps/photocraft.tsv) once the shared paths are stable. | Accept a suggestion after an unrelated edit and reject it after the span changes. Keep IME composition and undo intact. Repeat in a second text host before declaring portability. For PhotoCraft test a retained preview, cache eviction and browser parity. WordCraft requires its own authorized mirror for landing. |
| E. Specialized hosts | Schedule brush, graph, timeline, layout, audio, codec and tool slices by uncovered operation. Add a second host where genuine semantic reuse exists. Review the [extra host constraints](coverage.md) before freezing family assumptions. | Record one safe failure and a successful user operation for every advertised mode. Qualify GPU, realtime audio and native execution separately on each claimed backend and platform. Native remains unavailable without containment proof. |
| F. Removal by host | Compare each displaced entry point, document representation and browser behavior to its replacement. Include negative cases and missing-plugin recovery. | Remove a superseded runtime only when all required paths have replacement evidence. Repeat those proofs on the final tree. No legacy binary compatibility, marketplace, launcher rollout or signing work follows automatically. |

**Example parallel split.** While one writer implements the EffectCraft glow, a researcher checks FilmCraft clip time and export semantics. The reviewer authors no production code. After the first package is frozen, the FilmCraft writer owns only its adapter, tests and dependency changes. A different writer can exercise a separate editor's already stable UI binding. If the second host needs a new shared operation, file a minimal counterexample, return the contract to its single writer and rerun both hosts. Do not clone the operation into the app to keep both writers busy.

## Evidence and recovery

Track separate fields for implementation, independent review, local tests, hosted checks, headless proof, windowed proof, portability and performance. Each result has one of `pending`, `pass`, `fail`, `blocked`, `superseded` or `not applicable` with a reason. Record explicitly authorized waivers separately. A waived or skipped check never counts as a pass. A branch can be locally proven while an exact remote pin or hosted run is unavailable.

- **Before review**, compare the approved base and head across every affected repository. Record tree IDs, changed paths, dependency resolution, selected features and fixture digests. For a bug fix show the failure on the base and the changed behavior on the candidate.
- **For targeted checks**, use the affected package list for format, check, strict Clippy and named behavior tests. Include the guest workspaces, package validation and pin verification independently. Confirm that the intended tests actually ran. Inspect EffectCraft's affected dry run before scheduling anything broad. No whole-workspace substitute or automatic retry to turn a failure green.
- **For acceptance**, run the exact packed artifact on the integrated candidate. Capture platform and backend, grant state, operation, input, expected and actual output, rollback effects, redacted transcript and artifact hashes. For UI capture focus, accessibility state and screenshots. For hardware, require a real device signal and the selected code path. A skipped GPU test leaves the claim open.
- **After a change**, re-review the affected delta against the exact resulting tree and rerun affected tests and proofs. For hosted evidence retain run ID, attempt, commit and required jobs with their actual conclusions. An aggregate status does not demonstrate a plugin was tested.
- **On failure**, compare the same fixture on the pinned baseline, isolate the first failing boundary and record the smallest reproduction. Preserve the original failed result. After two unsuccessful fixes to the same symptom, stop that attempt and request an independent diagnosis or smaller slice. Pause dependent work only. Never weaken checks, discard a regression, change a threshold after seeing a miss or automatically retry irreversible side effects.

### Handoff template

```text
Unit / scope revision / workflow IDs / owner / independent reviewer
Observable behavior / denial case / rollback invariant
Base, head and tree per repository / ownership / dependency IDs
Resolved kit source and exact revision / lock hashes / platform and features
Package and fixture digests / effective grants / backend
Checks with commands, selected tests, exit status and evidence paths
Headless / window / cross-host / device observations and unproven cases
Hosted run IDs and attempts if authorized / review base and exact heads
Defect ID / minimal reproduction / first failing boundary / affected consumers
Next eligible action / required event if blocked / remaining publication restrictions
```

### What to measure

Report **proven workflows out of the frozen scope**, exact-digest cross-host pairs, unresolved replacement behaviors and open defects by severity. Keep hosted status separate. Track time from assignment to first review, wait for a build slot, wait for an app proof, and time from first failure to verified fix. Record peak memory and disk per build, repeated compilation, stale approvals and first-attempt failures. Compare successive waves on equivalent hosts and workloads. If proof wait grows while reviewers are idle, shift effort to fixtures and diagnosis. If builds dominate, reduce concurrent writers and narrow the dependency surface. Agent count, number of commits and lines changed do not establish progress.
