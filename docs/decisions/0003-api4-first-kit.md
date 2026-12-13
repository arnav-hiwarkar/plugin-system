# 0003 · Build the first API 4 kit through the EffectCraft→FilmCraft writer proof

13 December 2026 · **Proposed, awaiting the owner** · Kit, EffectCraft, FilmCraft, craft-libs fork

This record asks the owner to approve one build: the first API 4 kit, carried through EffectCraft and then FilmCraft,
ending at gate F5. It gathers decisions already made in the [plan](../system/plan/README.md) and adds none of its own.
Where this record and a chapter differ, the chapter wins and this record is wrong.

## Decision

1. **Where.** Build API 4 in `plugins-craft-extensions` on the clean baseline `7c9c70be34e1` (`ext-core`, `ext-store`),
   porting selected mechanisms from the archive `68bd8c3e27f5` file by file. No new repository
   ([spine §12](../system/00-spine.md#12-what-changes-from-the-existing-kit-and-from-adr-0002), which supersedes
   [ADR 0002](0002-portable-plugin-kit.md)'s starting point). EffectCraft starts at `c365cc90aa69`, FilmCraft at
   `05825bc05f5a` ([migration §1](../system/migration.md)).
2. **What.** One kit in independently qualified profiles. The first kinds are `raster.effect`, `asset.preset` and a
   pure `text.checker`. Every replacement gate stays as written; a narrow SDK does not shorten any host's retirement
   proof. D179's package-wide registry check stays for the first release
   ([D1](../system/plan/work/D1-core.md), [S2](../system/plan/work/S2-core-challenge.md), owner question 2).
3. **In what order.** The 45 packages of [W8](../system/plan/work/W8-implementation-order.md), as amended after
   [RW8](../system/plan/work/RW8-review.md): two writers in separate worktrees and one independent reviewer, writer A
   owning kit manifests, locks, generated files and the EffectCraft pin. Critical path 30 packages; the longest gate
   chain is Base → E0 → A → E1 → E2 → E3 → E4 → E6 → E7 → E8 → F0 → F1 → F2 → F3 → F4 → F5, with no cycle.
4. **Done means** F5 passes on clean installed builds of both apps for one frozen file: EffectCraft E8 and FilmCraft
   F0–F4, the decoded strengths, warm replay, refusals and the counted L1 adapter with its L2 projection
   ([N2](../system/plan/work/N2-writer-path.md), W8 §"What the final run must distinguish"). F5 proves an L1 slice; it
   does not certify L2, so the adapter cap question (X7) stays open until an L2 count.

## Invariants the first kit must hold

Each is already in a chapter and a gate. This list is for the reviewer of every package.

| Invariant | Gate | Source |
|---|---|---|
| A file install lands Off in every app it names; only the activation boundary, or an isolated test host's synthetic decision, makes it Active (X46) | Kit, then Trust and E2 | [roadmap](../system/roadmap.md), [permissions](../system/permissions.md) |
| A File parameter cannot read outside the user's grant; no blocking or following reads; size cap; one digest per stamp (goals step 2) | W8 package 25, before any plugin code runs | [goals](../goals.md), [architecture](../architecture.md) |
| No expiry disables an installed, approved package, changes its grant or makes its data unreadable (X57) | Kit (no expiring dependency), E2 (reopen offline) | [permissions §Licence files](../system/permissions.md#licence-files) |
| A blocked digest stays Blocked through removal and reinstall; this rollout has no unblock (X60) | E2 | [permissions](../system/permissions.md) |
| Every decoder of package or plugin bytes is `SafeRust` or `Confined`; manifest and preset JSON use a reviewed, pinned closure (X61) | Kit, E1 | [engine §3.4](../system/engine.md) |
| A host's gating join rows are converted under review, with two distinct cases and a `null:` outcome (X54, X63) | Each host's first package | [joins README](../system/plan/joins/README.md) |

## Not in the first kit

Guest network, local services and devices (X36, owner question 1). Web session entries (X22, question 3). Licence
files unless the owner adopts O13 (question 10). Native plugins for third parties. Live audio and the SoundCraft
transport and recording rules (X41, X64). `scene@1` (X39). Editable graph assets (X58, MaterialCraft). Direct key,
text and IME input in plugin panels while Rule K is pending (X43, question 5). The full list with owners is the plan's
[Blocked capabilities](../system/plan/README.md#blocked-capabilities).

## What the owner approves before batch 1

1. This record, or the changes to it.
2. Owner questions 2 (narrow first SDK), 5 (Rule K) and 10 (licensing) in the plan, since each changes the first
   kit's surface.
3. Question 9: a standing authorization to push this unit's project branches of the kit, EffectCraft, FilmCraft and
   craft-libs forks; a targeted CI gate on those forks (none of the three clean pins has `run-gate.yml`); and, before
   batch 5, the writable craft-libs fork and its base revision.

## Rejection criteria

Stop and return to design if any of these happens: a gate's first failing command cannot be made to fail for the
right reason (W8 command key); a package needs a file another package in its batch owns; the counted FilmCraft L1
adapter projects over `adapter.lines` at L2 with the shared helpers in place; or an end-to-end route misses the
performance bound the owner sets (question 4). The plan's
[benchmarks and rejection criteria](../system/plan/README.md#benchmarks-and-rejection-criteria) hold in full.

## Tasks

The task list is W8's package table. No two packages in one batch edit the same file; RW8 checked every pair. Each
package names its writer and reviewer models, its files, its size band and a command that fails before the change and
passes after it.
