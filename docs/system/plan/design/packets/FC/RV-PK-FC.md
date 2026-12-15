# RV-PK-FC · Independent review of the FilmCraft adapter closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-FC, file written 09:03 UTC, sha256 of the
> original `d45e45747f241331…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:03 RV-PK-FC · w5/RV-PK-FC/RV-PK-FC-final.md · d45e45747f241331 · READY FOR VOTE on
> restricted scope with three text amendments (no r2): (1) X5 poisoned plane is fault-injection only (pass 2 new
> encoder, encoders.rs:555, job.rs:613); run plugin check before planes are prepared, drop FC-N6 fence and "X5 red
> reproduced" from P0 exit; (2) rule for when the session lock clears (undo-only placement locks forever); CLI/MCP
> file.exportMedia unavailable in release 1; (3) .pcraft: refuse only files recording a plugin placement without a
> qualified rendition. 16/16 citations exact; R47's 11 callers are **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV-PK-FC · claude-opus-5-5 Medium · role review, Template R · reviewing PK-FC-final.md (Sol Medium).
Editor pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb (only the FC pin was read).
Input sha256 prefixes: PACKETS.md 0407f4e1315b6408 · PK-FC-final.md 7877e82312a55bc1 · PK-FC-m1 7b17fd7db1eb860d ·
m2 0218e243871af42a · m3 77d48f14db0321a1 · m4 48c2a1294672265a · R07c-d07r3-recheck.md d5cf1d9bdda15833 ·
D07-filmcraft-r3.md 17d3f4b42a5cd7e4 · D11-release-plan.md b5cd78a9e84be6a9 · R11-release-review.md bcbf82a0d6d88790 ·
R47-output-routes-review.md d620a85654610ed5 · SINK1.tsv 0beb0cc3c2e1fa00 · cases.tsv 2b9705b1b5a2dbde.
All cur/ inputs match cur.MANIFEST.sha256. Source reading and arithmetic only; nothing built or run.

Milestones: RV-PK-FC-m1-citations.md, -m2-numbers.md, -m3-replay.md, -m4-breaks.md, -m5-simplicity.md.

## Findings that decide the vote

1. **Citations hold.** All 16 source citations in X were opened (count): 16 exact, 0 moved, 0 wrong (counts).
   Of 8 route-map spot checks (count), 7 are exact and 1 is moved in meaning: W44's "rewind" at
   plugins-filmcraft/crates/export/src/job.rs:609 is the two-pass restart, which builds a new encoder at :613.
2. **Numbers hold.** 15 claims recomputed (count): 14 same, 1 unverifiable, 0 wrong (counts). The unverifiable one
   is the 63-vertex, 98-edge topology check, whose edge list is not published.
3. **The strongest counterexample is weaker than stated.** At the pin the pass-2 encoder starts with an empty
   prepared map (plugins-filmcraft/crates/export/src/encoders.rs:555). `render_batch` re-prepares every index it
   renders (plugins-filmcraft/crates/export/src/job.rs:134–137). Inferred: no natural foreign plane reaches
   `encode`, so the X5 red needs fault injection. The real hazard is a guard placed after `render_batch`, which
   the prepared map bypasses (encoders.rs:452–453).
4. **R07c replay.** Of the 3 required changes (count), 1 is closed (offer and refusal text) and 2 are closed in
   words (counts): the switches are pinned, but the topology and X5 definition remain. All 3 R07c Block sections
   (count) are now Revise.
5. **Break attempts.** Of 8 (count), 4 were correctly refused and 4 found wrong text (counts). B2: a placement kept
   only in undo history latches the session with no exit. B3: CLI/MCP export is the generic `file.exportMedia`
   (plugins-filmcraft/crates/automation/src/long_job.rs:19), so it is held, which contradicts m4's
   "CLI/MCP fidelity". B6: the sibling "uncertain provenance" rule does not say what happens to legacy `.pcraft`
   files with no plugin record (plugins-filmcraft/crates/media/src/still/pcraft.rs:17–18).
6. **Simplicity.** The author surface is 3 concepts (count) with no permissions. That matches the owner's rule. On
   the host side, FC-N6, the disposable-X6 predecessor of FC-P8, the user-facing disposable P2 and two of the
   three command ingress guards can be removed without adding a mechanism (m5).

## Verdict per section of X

| Section | Verdict | Exact change |
|---|---|---|
| Decision | Accept | None. Narrow scope, CPU software H.264 single file, no guest permissions. |
| Output and failure evidence | Revise | Replace "after rewind" with "a guard placed after render is bypassed by the prepared map". Mark the natural foreign-plane path as not found at the pin. Rename W44 to two-pass restart. |
| Placement switches | Revise | Add the latch exit rule (B2). State that CLI/MCP export and save are held in the first release (B3). Give the sibling reader predicate (B6). |
| Release edges and exits | Revise | Define X5 as an injection fixture and drop "X5 red reproduced" as a P0 exit, or show a natural red. Qualify inside `pipe.frame` before `prepare` (job.rs:130–137) and drop FC-N6 as a separate fence. Prefix all patches with `FC-`. Publish the topology edge list or drop the 63/98 count. Optional: drop X6-disposable as an FC-P8 predecessor. |
| Profile and residuals | Accept | Small: name stable machine reason codes beside the English keys for CLI/MCP. |
| Vote sheet | Revise | Add the three rows below. Change the P0 evidence cell from "X5 red reproduced" to "X5 injection refused at the qualified boundary". |

## Three required changes

1. **X5 and FC-N6.** Rewrite the W45 counterexample and X5 as fault injection. Move plugin qualification inside
   `pipe.frame`, before `prepare` (plugins-filmcraft/crates/export/src/job.rs:130–137). Otherwise pass
   `prepare = None` for affected jobs at :687. Remove the natural red from the P0 exit. Owner: FC export, with D11 X5.
2. **Latch and headless surface.** Specify when the session latch clears, such as when no placement is reachable
   from the project, history or jobs. State in the profile and user text that CLI/MCP export and generic commands
   are held in the first release. Drop the CLI/MCP fidelity claim, or admit typed `file.exportMedia` through the
   same FC-P8 gate. Owner: FC adapter and automation.
3. **Sibling predicate.** FilmCraft refuses only a `.pcraft` that records a plugin placement without a qualified
   rendition. Files with no plugin record stay native. The PhotoCraft producer fence covers new files. Use one
   fixture each way. Owner: FC media with PhotoCraft/craft-doc (F3).

**Ready for a two-lead vote: yes, on the restricted scope, with these three changes as amendments.** None needs
new evidence. They are text and fixture definitions. Chapter acceptance still needs installed-editor runs. Zero
ran (count).

## Contrary evidence and uncertainty

- B1 is inferred from reading. An installed X5 injection run could still find a path I missed, such as a
  hardware encoder path. The trait default returns `None` (plugins-filmcraft/crates/export/src/registry.rs:53–55),
  and the pin has only one implementer (encoders.rs:476).
- `menus::route` (plugins-filmcraft/crates/ui-egui/src/menus.rs:701) may dispatch non-engine actions. A single
  `Session::execute` gate might therefore not cover every app ingress. I did not trace it.
- R47's "11 call sites" for exclusive create was not reproduced as production callers. Only 3 were found
  (count). X's handling is right, but R47's number should be corrected by its owner.

## Vote sheet

| Decision | Chosen | Alternative | Only an installed editor run settles |
|---|---|---|---|
| Accept PK-FC's seven rows | Accept as amended below | Send back for a fourth revision | None for the vote; credit needs the runs PK-FC lists |
| X5 / FC-N6 | Qualify inside `pipe.frame` before `prepare`; X5 is an injection fixture | Keep FC-N6 fence and natural red as a P0 exit | Whether any encoder path delivers a foreign plane without injection |
| Latch exit | Clears when no placement is reachable from project, history or jobs | Latched for the whole session | Undo/redo and reopen cases reach native GPU, web and commands again |
| Headless export | CLI/MCP export and generic commands held in the first release | Admit typed `file.exportMedia` through the FC-P8 gate | Typed export refusal reason reaches CLI and MCP intact |
| Sibling predicate | Refuse only `.pcraft` with a plugin record and no qualified rendition; legacy stays native | Refuse every file without provenance | Legacy `.pcraft` imports are unchanged; recorded-but-unqualified files refuse |
| Saved-result gate on FC-P8 | Refusal test only; drop X6-disposable predecessor | Keep X6-disposable before FC-P8 | Saved-result export refuses with the m4 text |
| Disposable P2 | Internal builds only | User build with save and autosave paused | None |
