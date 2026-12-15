# RV-PK-FOUND · Independent review of PK-FOUND (common foundation revision 2)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-FOUND, file written 08:59 UTC, sha256 of
> the original `a28c489dd0d02a47…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:06 done RV2-PK-FOUND · w5/RV2-PK-FOUND/RV2-PK-FOUND-final.md · 804404ab05d084b2 ·
> RV-PK-FOUND's 3 changes closed; new breaks 3 wrong: N1 older FC build drops the carrier field, a sibling Blur edit
> rewrites the list without it; N4 Save As keeps document identity so revision-keyed derived records collide; N3
> raster output varies with tile size/workers. **Delivered, not accepted.** Votes are in the V records; findings in
> the [register](../../LIMITS.md).

15 December 2026 · RV-PK-FOUND · Opus Medium · Mac · Template R review of w5/PK-FOUND/PK-FOUND-final.md and its
four milestone files (writer Astra; previous review of this thread R35-foundation-review.md).
Pins: EffectCraft 212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb, SoundCraft 5497ed5a0b3b.
Inputs (sha256 prefix; all equal cur.MANIFEST.sha256): D04-contract-r3 52645a8eb2d5255a, D35 8afa1585ba7c1fdf,
D36a 3419f68c74cbea6d, D36b 091cbd38624a06f7, D36c e018985dda6df5bf, D36d 7094a2d822a0f0d7, D36e 7f627e7d543d5989,
D37 ba815f6337dc0a82, FOUNDATIONS 5975971ce39debc9, R04c bd883946e8d31ec9, R35 f61b68a381a006b8,
R36 99aced9bfe34b6a5, S03 a9b1daabb81f14f7, cases.tsv 2b9705b1b5a2dbde; PACKETS.md 0407f4e1315b6408.
Source reading and arithmetic only; nothing built or run.

## Result in brief

- Citations: 23 opened (17 even plus 6 odd code citations), 23 exact, 0 moved, 0 wrong (count). M1.
- Numbers: 16 recomputed, 16 hold; 5 numbers unmarked (count). M2.
- R35 replay: 14 required changes; closed 7, closed in words only 5, open 2 (count). M3.
- Breaks: 8 attempts; same 1, refused 4, wrong 3 (count). M4.
- Strongest counterexample (B1): an ordinary FilmCraft save, with no copy and no guest call, rebuilds a clip's
  whole effect list from the typed model because `EffectInstance` has no `id`
  (plugins-filmcraft/crates/format/src/project_folder/overlay.rs:18–20,
  plugins-filmcraft/crates/project/src/effect.rs:130). Placement bytes survive only as a typed native field.
  The final names only Restore as Copy for FilmCraft (final:87).

## Verdict per section

| Final section | Verdict | Exact change or what is missing |
|---|---|---|
| Decision for the leads (22–29) | Accept | — |
| Author and host cost (31–43) | Revise | State that 2,350 and 3,150 are R35's estimates copied, not a new count. Point the author example to PK-FIRST and give the line count there |
| Replacement for D35 §§1–3 (46–80) | Revise | (a) Stamp the backend in derived records, or define "qualified equivalent backend" as equal output words with a fixture (B6). (b) Mark nine non-raster shape rows as stress examples, not rules. (c) First release: one variant per entry, no ranking |
| Native routes and preflight (82–95) | Revise | Add rows for every route R35:193–226 named (14 loci), led by FilmCraft overlay.rs:18–20 on ordinary save. Require the carrier to be a typed native field in each editor |
| Correct the denominator (97–121) | Accept with note | Add: all six probed hosts ship a web build (R36:313–315); SC and VC area 13 also need the L-024 refusal |
| L-024 browser decision (123–131) | Accept | Add one desktop → web → desktop fixture per primary editor (B5) |
| Mixer insert (133–172) | Revise | State the event resolution (sample or absolute 64-sample grid; FilmCraft mixer.rs:13–15). Put the step at sample 65 (B3). Charge the 512-frame engine block: 8,192 bytes per stereo f32 pair (arithmetic), not the 2,048-byte fixture |
| Contract register (174–197) | Revise | Replacing D35:39–64 deletes the layer membership tests. Keep them, with R35:69–74's native test (a native invariant changes). Mark audio family and structured edits deferred |
| Normative gates (199–231) | Accept with conditions | Binds only after the D04 r3 vote; the final says so (201) |
| Release gates (233–258) | Revise | Add "cold reopen after host upgrade" (FOUNDATIONS.md:71; R35 exit test) to the exit fixture |
| Vote sheet (260–270) | Accept | Add two rows below |

## Three required changes

1. **Census every writer and copy route, not one per editor.** Give each of R35's 14 loci a stop rule and a
   fixture, first FilmCraft overlay merge on an unrelated effect edit. Require a typed native carrier field so an
   ordinary typed save keeps the bytes. Owner: native carrier owners with the PK-FOUND writer. Release: before
   any writable placement (P1 onward).
2. **Close the backend hole in the derived stamp.** Either add backend identity to the stamp or define
   equivalence as equal output words with a GPU → CPU reopen fixture. Owner: kit and validity owner (PK-VAL).
3. **Keep the layer membership tests and the upgrade exit test.** Replacing D35:39–64 must keep tests for
   Adapter and Native (native = a native invariant or primitive changes). The exit test must include a cold
   reopen after a host upgrade. Owner: PK-FOUND writer.

## Ready for a two-lead vote?

The seven decisions on the vote sheet: **yes.** Each is a boundary choice that none of the gaps changes.
D35 revision 2 as text: **not yet.** Accept after the three changes above.

## Vote sheet

| Decision | Choose | Alternative | What only an installed-editor run can settle |
|---|---|---|---|
| Final's 7 rows (final:264–270) | Each "Choose" as written | Each "Alternative" as written | The evidence column as written |
| Derived stamp and backend (new) | Equal-words equivalence with a fixture; else stamp the backend | Stamp only binding and inputs | GPU → CPU reopen gives equal words for one Glow in each editor |
| First-release copy of a placement (new) | Refuse every copy, duplicate and restore-as-copy | Remap envelope per editor | Each refusal leaves source bytes, undo and guest calls (0) unchanged |

## Not verified

No build or run. Odd citations to cur/D36a, D36c, D36d and D04 ranges were not opened. The 14 R35 loci other
than overlay.rs and effect.rs were not reopened at the pins. WordCraft, VectorCraft, AniCraft, MaterialCraft and
LightCraft source was not read. Milestones: RV-PK-FOUND-m1-citations.md, -m2-numbers.md, -m3-replay.md,
-m4-breaks.md, -m5-simplicity.md.
