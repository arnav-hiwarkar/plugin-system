# 0003 · Build the first API 4 kit through the EffectCraft→FilmCraft writer proof

13 December 2026 · **Proposed, awaiting the owner** · Kit, EffectCraft, FilmCraft, craft-libs fork

This record proposes one build: W8's packages through gate F5, the first API 4 kit carried through EffectCraft and
then FilmCraft. The text checker gets typing tests only here; Text follows F5. It gathers decisions already made in the
[plan](../system/plan/README.md) and adds none of its own. Where this record and a chapter differ, the chapter wins and
this record is wrong. Amended after [FR1](../system/plan/work/FR1-handover-review.md), and on 13 December after
[AR5](../system/plan/work/AR5-entry-recheck.md) H4 (off-grid strength clause replaced).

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

Each is already in a chapter and a gate. This list is for the reviewer of every package. Rows for X18, X26, X31, X65 and X66 were added by the lead at 16:18 UTC on 13 December 2026 after those decisions.

| Invariant | Gate | Source |
|---|---|---|
| A fresh, unblocked file install lands Off in every app it names; only the activation boundary, or an isolated test host's synthetic decision, makes it Active; a blocked digest stays Blocked (X46) | Kit (package 17, checked again at 21), then Trust and E2 | [roadmap](../system/roadmap.md), [permissions](../system/permissions.md) |
| A File parameter assignment needs FilesRead plus edit rights; reads are confined to the project, bounded, non-blocking, regular-file only and never follow links; one digest per stamp (goals step 2) | W8 package 25, before installed guest execution | [goals](../goals.md), [architecture](../architecture.md) |
| No expiry disables an installed, approved package, changes its grant or makes its data unreadable (X57) | Kit (no expiring dependency), E2 (reopen offline) | [permissions §Licence files](../system/permissions.md#licence-files) |
| A blocked digest stays Blocked through removal and reinstall; this rollout has no unblock (X60) | E2 | [permissions](../system/permissions.md) |
| Every decoder of package bytes or plugin-named files is `SafeRust` or `Confined`; manifest and preset JSON use a reviewed, pinned closure (X61) | Kit, E1 | [engine §3.4](../system/engine.md) |
| A host's gating join rows are converted under review, with distinct inputs and distinct expected outputs, a held case drawn after freeze and a `null:` outcome, each named in the host's gate manifest (X54, X63, X65, `xtask joins --gates`); a converted pixel row also compares the whole plane with a cited reference model over constrained seeded inputs and binds byte-exact SHA-256 receipts, with a stated credited strength domain, fixed rounding witnesses, admission that reads only legality and the reference, and no draw band chosen to expose a fault (amended X70(7); the earlier off-grid rule let a strength-snapping guest pass, [AX4](../system/plan/work/AX4-escape-confirm.md)), an impulse on each border, and two accepting reviews of the current hash named in the manifest (X66; FilmCraft PR071, EffectCraft AE029). If X67 is decided, a row on a caching host also ends with a seeded edit walk over every input class on every sink, and a valid edit may not be refused | Each host's first package | [joins README](../system/plan/joins/README.md), [gates/](../system/plan/gates/) |
| FilmCraft `layers@1` reads only a host-picked clip at the current tick, enforced at plan admission; it is not offered until the F3 peer cases pass (X18) | F3 | [filmcraft §2.2](../system/apps/filmcraft.md), [D18](../system/plan/work/D18-layers-scope.md) |
| An EffectCraft Job folds only its own contiguous undo entries; a user edit during a run closes the group and stops the run; a trimmed baseline is an error (X26) | EC Jobs package | [effectcraft §3.7](../system/apps/effectcraft.md), [D26V](../system/plan/work/D26V-ec-check.md) |
| EffectCraft queue rows pin snapshot and presets at enqueue; viewer and queue share one Source/Masked resolver with stage in cache identity; live sampled lights stay withheld until both routes carry every light (X31) | EC queue package (L2) | [effectcraft §9](../system/apps/effectcraft.md), [D26](../system/plan/work/D26-ec-negatives.md) |

## Not in the first kit

Guest network, local services and devices (X36, owner question 1). Web session entries (X22, question 3). Licence
files unless the owner adopts O13 (question 10). Native plugins for third parties. Live audio and the SoundCraft
transport and recording rules (X41, X64). `scene@1` (X39). Editable graph assets (X58, MaterialCraft). Direct key,
text and IME input in plugin panels if Rule K is adopted (X43, question 5; until then the chapter retains it). Also
excluded: catalogue, signing, marketplace, launcher changes and core scripts. The plan's
[Blocked capabilities](../system/plan/README.md#blocked-capabilities) lists selected gaps, not all of them.

## What the owner approves before batch 1

1. This record, or the changes to it.
2. The exact interfaces, file owners, tests, worktrees and destinations. Reconcile API 4 explicitly with goals steps
   0–9: the 3 December 2026 owner decision holds steps 0 and 6 with no date; keep three green Tier 2 runs at exact revisions unless
   expressly changed; authorize any change to steps 2–5, early capability work and the second adapter, or wait.
3. Format breaks, the File parameter cap in bytes, consent wording and any rule exceptions. Separate approval for UI
   runs and publication. Contract changes are settled before freeze; the interface review records the disposition of
   X42.
4. Owner questions 2 (profiles as a private proof candidate), 5 (Rule K) and 10 (defer licensing for F5).
5. Question 9: scoped pushes to this unit's project branches of the kit, EffectCraft and FilmCraft forks and a named
   targeted CI gate before batch 1 (none of the three clean pins has `run-gate.yml`); the writable craft-libs fork and
   its base before batch 5.

## Rejection criteria

Stop and return to design if a gate's first failing command cannot be made to fail for the right reason (W8 command
key). If a package needs a file another package in its batch owns, serialize the shared edit and repeat the review.
If the counted adapter is oversized, extract shared code and recount before redesigning; X7 stays open until a
measured L2 count (the 2,515-line estimate already assumes the shared helpers). Apply approved performance thresholds
(question 4) to the affected claim. The plan's
[benchmarks and rejection criteria](../system/plan/README.md#benchmarks-and-rejection-criteria) hold in full.

## Tasks

The task list is W8's package table. Verify file ownership before each batch and resolve unnamed paths before
parallel work; RW8 left two pairs uncertain. The commands are proposed, not run. Each package names its writer and
reviewer models, its files, its size band and a command that should fail before the change and pass after it.
Package 02 has landed in plugins-home (5c92776).
