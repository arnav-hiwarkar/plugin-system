# RV2-PK-FOUND · Second review of PK-FOUND revision 2 (common foundation)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-FOUND, file written 09:06 UTC, sha256 of
> the original `804404ab05d084b2…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:06 done RV2-PK-FOUND · w5/RV2-PK-FOUND/RV2-PK-FOUND-final.md · 804404ab05d084b2 ·
> RV-PK-FOUND's 3 changes closed; new breaks 3 wrong: N1 older FC build drops the carrier field, a sibling Blur edit
> rewrites the list without it; N4 Save As keeps document identity so revision-keyed derived records collide; N3
> raster output varies with tile size/workers. **Delivered, not accepted.** Votes are in the V records; findings in
> the [register](../../LIMITS.md).

15 December 2026 · RV2-PK-FOUND · Opus Medium · Mac · Template R second pass on w5/PK-FOUND-r2/PK-FOUND-r2-final.md
and its five milestone files (writer Astra), which revise w5/PK-FOUND/PK-FOUND-final.md. Previous review:
w5/RV-PK-FOUND/RV-PK-FOUND-final.md. Pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft
f488dbacd4bb, SoundCraft 5497ed5a0b3b. Inputs (sha256 prefix): PK-FOUND-r2-final b12f522150073488,
RV-PK-FOUND-final a28c489dd0d02a47, cur/D04-contract-r3 52645a8eb2d5255a, cur/R35-foundation-review
f61b68a381a006b8, cur/D37-common-life-cycle ba815f6337dc0a82, cur/cases.tsv 2b9705b1b5a2dbde (cur files equal
cur.MANIFEST.sha256); PACKETS.md 0407f4e1315b6408. Scope as dispatched: replay RV's three required changes plus
four new breaks. Source reading and arithmetic only; nothing built or run.

## Result in brief

- Replay of RV's required changes: closed 3, open 0, closed in words only 0 (count). M1.
- New breaks: 4 attempts; same 0, refused 1, wrong 3 (count). M2.
- Strongest counterexample (N1): an older FilmCraft build drops an unknown carrier field at decode
  (plugins-filmcraft/crates/project/src/effect.rs:129–145, no `deny_unknown_fields`). A sibling Blur edit then
  replaces the id-less effects array (plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18–20). A clip
  rename keeps raw bytes (:13–15), so r2's "unrelated save in an older reader" fixture (r2-final:333) can pass
  while the loss path stays open. FilmCraft's only whole-file floor is `SCHEMA_VERSION` / `TooNew`
  (plugins-filmcraft/crates/format/src/lib.rs:9–12).

## Verdict per changed section

| r2 section | Verdict | Exact change |
|---|---|---|
| Author and host cost (45–60) | Accept | — |
| Replacement for D35 §§1–3 (63–104) | Revise | Raster family: output words must not depend on tile size or worker count; one fixture; refuse entries that fail (N3) |
| Native routes and preflight (106–144) | Revise | (a) Name the floor: FilmCraft writes `SCHEMA_VERSION + 1` when any placement exists (N1); same check owed in EffectCraft and PhotoCraft. (b) Put the PhotoCraft stop inside `layer_copy` itself, covering artboard_cmds.rs:889, moves.rs:919, structure.rs:592 (N2) |
| Correct the denominator (146–170) | Accept | — |
| L-024 browser decision (172–193) | Accept | — |
| Mixer insert (195–240) | Accept | — |
| Contract register (242–281) | Accept with note | Derived record row (275): key shared or persisted records by input content digest, not allocator revision (N4) |
| Normative gates (283–315) | Accept with conditions | Binds only after the D04 r3 vote, as r2 says (285) |
| Release gates (317–346) | Revise | Older-reader leg edits a sibling effect, not an unrelated rename (N1). Add: open a document and its byte copy together, diverge to equal revision numbers, require a miss (N4) |
| Disposition and replay (348–375) | Accept | Its "zero wrong" covers B1–B8 only; N1, N3, N4 are new |
| Vote sheet (377–389) | Accept | Add the two rows below |

## Three required changes

1. **Name each editor's whole-file floor for placements.** FilmCraft: bump `SCHEMA_VERSION` when a placement exists,
   so older builds refuse with `TooNew`. Fixture: older build, sibling effect edit, save refused before open.
   Owner: native carrier owners. Release: before P1 writable placement.
2. **Key shared or persisted derived records by content, not allocator numbers.** Save As and OS copies keep the
   incarnation (D04-contract-r3.md:408). Owner: kit and PK-VAL.
3. **Partition-independent raster output.** One fixture with two tile sizes and worker counts, equal words, or the
   entry is refused. Owner: raster family owner. Release: first raster release.

## Ready for a two-lead vote?

The nine vote-sheet decisions (r2:381–389): **yes, ready for a two-lead vote.** None of N1–N4 changes a boundary.
The text as a chapter: **not yet.** Residual is exactly the three changes above. Each is a few lines and adds no
author concept or permission.

## Vote sheet

| Decision | Choose | Alternative | What only an installed-editor run can settle |
|---|---|---|---|
| r2's 9 rows (r2:381–389) | Each "Choose" as written | Each "Alternative" as written | The evidence column as written |
| Older writers (new) | Whole-file floor bump when a placement exists | Additive field, trust older writers | Pin-build FilmCraft refuses a placement project; sibling-edit loss absent |
| Derived keys (new) | Input content digest for shared or persisted records | Allocator revision plus fresh incarnation on Save As | Byte-copied document pair gives a miss after divergent edits |
| Raster partition (new) | Require partition-independent words | Put partition in numeric mode | Same Glow, two worker counts, equal words in each editor |

## Not verified

No build or run. EffectCraft and PhotoCraft whole-file floors not opened. Whether a refused PhotoCraft command is
recorded into an Action (session/execute.rs:335–337) not checked. N3's word difference is inferred from f32
non-associativity, not measured. RV's B1–B8 not re-traced beyond r2's replay table. Milestones:
RV2-PK-FOUND-m1-replay.md, RV2-PK-FOUND-m2-breaks.md.
