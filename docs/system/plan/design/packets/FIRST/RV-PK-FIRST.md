# RV-PK-FIRST · Independent review of PK-FIRST (first picture in every editor's default document)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV-PK-FIRST, file written 08:58 UTC, sha256 of
> the original `27a663fc9f73281b…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 08:59 RV-PK-FIRST · w5/RV-PK-FIRST/RV-PK-FIRST-final.md · 27a663fc9f73281b · Revise;
> EC/FC routes and scaffold ready; PC needs 2 adapter fixes: colour from PC document_profile (untagged docs follow
> working RGB, not fixed sRGB) with profile digest in staleness; factory Background is transparency-locked, admit it
> if alpha unchanged. Linear invert gives 229 for 128 vs native 127. Leads: those two plus exact BLOCKED/STALE texts.
> INPUT NOTE: PK-FIRST-final.md changed on disk after MGR-ARCH hashed it (90fa4ffddac2185e at ~08:55, now
> e3880673b484dd48, all PK-FIRST files share one mtime, likely an int **Delivered, not accepted.** Votes are in the V
> records; findings in the [register](../../LIMITS.md).

15 December 2026 · RV-PK-FIRST · claude-opus-5-5 Medium · Archbox · role review (Template R). Pins EffectCraft
212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb; home context 1ac31f9 (not read). Inputs (sha256):
pk/PACKETS.md 0407f4e1315b6408…; X w5/PK-FIRST/PK-FIRST-final.md **e3880673b484dd48…**; cur/cases.tsv
2b9705b1b5a2dbde…; cur/D28-ladder-r2.tsv 59413abb347f8dde…; cur/R28b-ladder-r2-recount.md 602c30c05b36c5ec…;
cur/D41-host-operations.md f77654499519b2d4… (grade row only); cur/AM1-operations-signal-amendment.md 3eba734758ddb944…
(digest checked, rules taken as quoted by X). All cur/ digests match cur.MANIFEST.sha256. Source reading and
arithmetic only; nothing built or run.

**Input mismatch.** The dispatch and pk/ARCH-LEDGER.md:32 name X as 90fa4ffddac2185e. The file on disk is
e3880673…, and no file under the cache has 90fa4ffd. I reviewed the file on disk. The lead must confirm it is the
text meant for the vote.

Milestones: RV-PK-FIRST-m1-citations.md, -m2-numbers.md, -m3-replay.md, -m4-breaks.md, -m5-simplicity.md.

## Findings (observed unless marked)

1. Citations: 18 of 18 opened, all exact (count). One gloss is wrong: FilmCraft's effect route already gets the
   reduced decode (plugins-filmcraft/crates/render/src/lib.rs:617, :649–650), not only "other routes".
2. Numbers: 22 of 22 recomputed and equal (count). "0 of 214" is true by construction. "151" is 59 EC + 92 PC
   kind-label rows (arithmetic), a proxy, as X says.
3. R28b replay: 13 items; 6 closed, 3 closed in design or words only, 4 open or blocked (counts). Still open: exact
   BLOCKED/STALE default-document refusal text; task slice, named offers and witnesses per rung (R28b's
   17/7/7/1 split is absent).
4. Breaks: 8 tried; 4 same, 1 refused, 3 wrong (counts).
   - **Deciding (B1, B2, wrong):** PhotoCraft reads an untagged document in the session working RGB
     (plugins-photocraft/crates/engine-core/src/cmd/adjust_cmds/replace_color_range.rs:111–114), which is sRGB only
     at factory (color_cmds.rs:162). X's fixed "assign sRGB D65" gives a wrong halo when working RGB is changed and
     misses the change between preview and Apply.
   - **B5, refused:** the factory PhotoCraft target is the Background. It has transparency and position locks, not
     a pixel lock (plugins-photocraft/crates/doc/src/lib.rs:1204–1205). Native edits keep alpha
     (engine-core/src/cmd/extra_cmds.rs:114). X's "locked target" rule refuses or silently stages a sample on the
     most likely first press.
   - **B6, wrong intent:** the linear recipe invert turns code 128 into 229; native Invert gives 127 (arithmetic).
   - Same: EffectCraft double finish is idempotent (raster/src/lib.rs:45–53); cancel/undo; FilmCraft mask domain.
     FilmCraft full-source preview costs 4× decode bytes at half scale (arithmetic), which inspect does not show.
5. Simplicity: author side is already small (4 authored lines, 9 day-one concepts). Merge marks and one-shot edit
   into one snapshot entry, use the editor's own profile, and cut the short inspect to 4 lines.

## Verdict per section

| Section | Verdict | Exact change or what is missing |
|---|---|---|
| Pinned facts | accept | Fix the FilmCraft gloss (finding 1); add PhotoCraft untagged = working RGB with the line above |
| Default return and first route | revise | PhotoCraft binds `document_profile(doc)`; admit registered profiles only, else BLOCKED naming the working space; put the profile digest in the binding revision |
| Placement and staging | revise | Transparency lock means "result alpha equals input alpha"; Glow on the opaque Background is admissible; stage a sample only with no raster target |
| Selected inspect | revise | Give exact BLOCKED and STALE texts per editor; replace "assigned sRGB D65" on PC; add the full-decode bytes on FC half demand; sweeps behind Binding details |
| Authoring ladder | revise | Publish task slice, named offer and witness per rung, or adopt R28b's 17/7/7/1 split explicitly; consider one snapshot entry for marks and proposal |
| Scaffold and counts | accept | Optional: label the lesson "linear invert" and show the native difference |
| Mistakes and release tests | accept with one addition | Add B5 fixture (factory PC, Background selected, one Apply, layer count same, alpha 255) and B1 fixture (working RGB Adobe RGB: BLOCKED or correct profile, never sRGB) |
| Vote sheet | revise | Add the PhotoCraft colour source as its own decision line |

## Three required changes

1. PhotoCraft colour: use the editor's untagged interpretation, not a fixed sRGB assignment; refuse unregistered
   working spaces; include the profile digest in staleness. Owner: PhotoCraft adapter. Release: first freeze.
2. PhotoCraft first target: admit the transparency-locked Background with an alpha-equality check and specify when
   the sample is staged. Owner: PhotoCraft adapter. Release: first freeze.
3. Write the exact BLOCKED and STALE short texts for all three editors, and attach the task slice, named offer and
   witness to each rung assignment. Owner: kit lead with PK-FIRST author. Release: before PK-GUIDE.

**Ready for a two-lead vote:** not yet. Yes on the EffectCraft and FilmCraft routes and on the scaffold. The
PhotoCraft route needs changes 1 and 2 first (small, adapter-only, no author or permission impact).

## Vote sheet

| Decision | Choose | Alternative | Only an installed editor can settle |
|---|---|---|---|
| Default return | Host-offered integer finish with confirmation (X) | Exact-only default (refuses 151 of 214 proxy rows) | Real reload, clipping, undo |
| PhotoCraft colour source | Editor's own document profile, registered offers only | X's fixed sRGB D65 assignment | Halo under a non-sRGB working RGB; STALE on settings change |
| PhotoCraft first target | Background admissible under alpha-equality | Refuse locked target and stage a sample | One Apply on the factory document, alpha unchanged |
| EffectCraft finish | Registered finish replaces legacy quantize | Keep quantize after it (idempotent) | Byte equality of both spellings |
| FilmCraft preview producer | Full source with charged area reduction (X) | Native reduced decode as a registered producer | Preview cost and halo at half demand |
| Snapshot entries | One snapshot → findings + optional proposal | Two templates (X) | Stale marks dropped, proposal adopts once |
| Short inspect | 4 lines, rest expandable | 8 lines (X) | Fresh author reads it correctly |
| Invert lesson | Linear invert labelled, native comparison shown | Unlabelled (X) | Fresh author expectation |

Observed: citations, pinned source lines, recomputed arithmetic. Inferred: B1–B8 outcomes from source reading.
Proposed: every change above. Unverified: X's intended digest 90fa4ffd; AM1 C1–C7/B1–B5/V1–V3 content (not
re-read in full); EffectCraft Working Gamma 2.2 versus sRGB curve for the "assign sRGB D65" choice there.
