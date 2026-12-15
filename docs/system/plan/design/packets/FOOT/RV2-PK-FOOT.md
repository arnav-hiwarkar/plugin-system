# RV2-PK-FOOT · Second review of the cross-editor footage closing set

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-FOOT, file written 09:09 UTC, sha256 of
> the original `f4d956e4a5825ddc…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:10 RV2-PK-FOOT · w5/RV2-PK-FOOT/RV2-PK-FOOT-final.md · f4d956e4a5825ddc · THREAD
> STOPPED. Exact residual: FC's single schema constant is also the "upgraded" test (format/src/lib.rs:86–88) and
> backup trigger (commands.rs:5824); .fcmod writes it directly (project_folder/editor.rs:727). Split into plain write
> 22, protected write 23, read max 23; decide "upgraded" and backup per project; either refuse protected links in
> .fcmod in release 1 or give the folder writer the same choice with a never-lowering floor; add fixtures (a)–(d).
> Persisted queue projects do not exist at the pin. **Delivered, not accepted.** Votes are in the V records; findings
> in the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-FOOT (reduced Template R) · claude-opus-5-5 Medium · Archbox · EffectCraft 212e73e0a0af ·
FilmCraft 9a5b06ca4b9f · PhotoCraft f488dbacd4bb · craft-libs 9ed0b22e4e41 (FC lock). X = PK-FOOT-r2-final.md
b6044e2bad46533b1ee8fb39bd4b1079ddaa991efadd4ac607846ea581a9b040 (not listed in cur.MANIFEST; hash matches dispatch).
Inputs (sha256): RV-PK-FOOT-final.md fb5c07ddbbc1ddf0…, PK-FOOT-final.md edeb0ad263ea2f0a…,
D34-cross-editor-footage-r2.md 6a5de128c560195d…, cases.tsv 2b9705b1b5a2dbde…, PACKETS.md 0407f4e1315b6408…,
PACKETS-2.md d05ccbc22a90eeaf…. Source reading and arithmetic only; nothing built or run.

## Summary

X is accurate and much simpler than round one. 14 new citation sites: 13 exact, 1 moved role, 0 wrong (count).
All 9 recomputable numbers hold (count). Of RV-PK-FOOT's three changes, 2 are closed and 1 (the per-document
FilmCraft floor) is closed in words only. Two of four new break attempts end wrong, both in that one paragraph.

Deciding finding (observed at the pin): the FC schema number is one build constant with three jobs. It is the
written version (fcproj-format lib.rs:64), the "migrated" test (filmcraft format/src/lib.rs:86–88, toast at
engine/src/commands.rs:6013) and the backup trigger (commands.rs:5824). Folder projects write it directly,
outside the wrapper X names (format/src/project_folder/editor.rs:727). X's "per-document schema" needs those
separated, or it is either a global bump or an open fence.

Strongest counterexample (N2, inferred): a .fcmod folder project with a protected link. Constant 23: every plain
folder project is locked out of old FC (the bump X rejects). Constant 22: the protected folder project opens in old
FC. Removing the link: X writes 22 over records already at 23, and the folder writer cannot downgrade (:234–235, :375).

## Verdict per section

| Section of X | Verdict | Exact change |
|---|---|---|
| First release (cells, counts, RV change 1) | Accept | — |
| Actual pixels and signal | Accept | — |
| Cutover order | Accept | Step 5: name the folder-project decision below. |
| FilmCraft carrier | Revise | Add: "Split the constant: plain write 22, protected write 23, read max 23. `migrated` and the schema backup compare against the version this project would be written in." Add: "Folder projects (.fcmod) cannot hold a protected-source reference in release one; the link is refused there" (or: same selection in `envelope`, folder floor sticky). Replace "persisted queue projects" with "queue item snapshots (session-only at the pin, export_tools.rs:13)". Note 6120 is the dirty snapshot, not Save As. |
| Stable export commit | Accept | Say capture happens when each queue item starts encoding (N3). |
| Review disposition and replay | Revise | B4: add plain-project open/save/reopen in upgraded FC (no toast, no backup, bytes 22) and the .fcmod case. Drop "persisted queue output". |
| Owners and gates | Accept | FC format owner also owns the constant split and the folder writer. |
| Vote sheet | Revise | Add one row: "Folder projects with protected links: refuse in release one / sticky folder floor 23". |

## Residuals

1. FC constant split and folder-project rule (above). Owner: PK-FOOT writer (text), FC format owner (patch).
   Fixture: upgraded FC saves (a) plain .fcproj, (b) protected .fcproj, (c) plain .fcmod, (d) .fcmod with a protected
   link. Expected: (a) 22, opens in pinned FC, no toast or backup on reopen in upgraded FC; (b) 23, pinned TooNew;
   (c) 22, opens; (d) refused at link time (or sticky 23). Rejects: bare constant bump; wrapper-only selection.
2. Unverified: whether an old FC reader drops or rejects an unknown typed reference (serde shape); queue capture time.
3. Installed checks named in X remain outstanding; no execution claimed here.

Ready for vote: **not yet.** Exact residual for the leads: "PK-FOOT-r2 §FilmCraft carrier must split the FC schema
constant (write-plain 22 / write-protected 23 / read-max 23, migrated and backup per project) and either refuse
protected links in .fcmod folder projects in release one or give the folder writer the same selection with a
sticky floor." With that paragraph and fixture (a)–(d), ready for vote.

Milestones (sha256 prefix):
c1f100710f5b1766… RV2-PK-FOOT-m1-citations.md
e9e3630bc3e8ad8b… RV2-PK-FOOT-m2-numbers.md
2ca2b6e82b7bff29… RV2-PK-FOOT-m3-replay.md
ca67724933d06a1b… RV2-PK-FOOT-m4-breaks.md
