# RV2-PK-FIRST · Second review of PK-FIRST revision 2 (first picture in every editor's default document)

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task RV2-PK-FIRST, file written 09:09 UTC, sha256 of
> the original `e65b9d0d0c3c75e8…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:10 RV2-PK-FIRST · w5/RV2-PK-FIRST/RV2-PK-FIRST-final.md · e65b9d0d0c3c75e8 · THREAD
> STOPPED: READY FOR VOTE. 0 wrong in 6 walks; integrator walks (a)(b)(c) all pass (PC Color Settings change does not
> move document revision, color_cmds.rs:2052–2058, so only the profile-digest binding makes Apply stale; alpha 255, 1
> layer). Wording fixes only: W1 BLOCKED panel goes stale on profile change; W2 state the digest rule alone; W3
> tagged-doc confirmation + repair texts for unparsable tag and non-builtin sRGB .icc; W4 print generated Craft.toml.
> A13-m2b-pc-default.md was absent. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · RV2-PK-FIRST · claude-opus-5-5 Medium · Archbox · role review (reduced Template R). Pins EffectCraft
212e73e0a0af, FilmCraft 9a5b06ca4b9f, PhotoCraft f488dbacd4bb. Inputs (sha256): X w5/PK-FIRST-r2/PK-FIRST-r2-final.md
5d79e3abf108d32c…c319a3 (matches dispatch); pk/PACKETS.md 0407f4e1315b6408…; previous review
w5/RV-PK-FIRST/RV-PK-FIRST-final.md 27a663fc9f73281b…; cur/cases.tsv 2b9705b1b5a2dbde… (matches cur.MANIFEST.sha256);
cur/AU1-author-walk.md (for (c) only). w5/A13/A13-m2b-pc-default.md is absent; went on without it. Revision 1 not
reviewed. Source reading and arithmetic only; nothing built or run.

Milestones: RV2-PK-FIRST-m1-citations.md, -m2-numbers.md, -m3-replay.md, -m4-breaks.md.

## Findings

1. M1: 12 changed citation groups opened, 12 exact (count). New fact: Color Settings changes session settings only,
   with no document edit or revision bump (plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:2052–2058).
   X's profile-digest binding is therefore what makes (a) stale; a revision check alone would pass.
2. M2: 15 new numbers recomputed, 15 equal (count), including both binary32 claims and the 32-row sample split.
3. M3: RV-PK-FIRST's 3 required changes and the verdict extras: 5 of 5 closed, 0 open, 0 in words only (count).
4. M4: 6 walks, 0 wrong (count).
   - (a) Literal order (working Adobe RGB at Try): BLOCKED at Try, so no preview and no Apply. After switching to
     sRGB the artist must Try again. With a preview under sRGB then a switch to Adobe RGB: Apply gives STALE
     "PhotoCraft's working RGB changed after the Glow preview." Both give zero writes, alpha 255 and 1 layer. No silent shift.
   - (b) Tagged sRGB: the embedded profile controls, so the binding is unchanged and Apply proceeds correctly.
     Alpha stays 255 and the layer count stays 1. No STALE is the right answer.
   - (c) No profile word in src/lib.rs. Every profile step belongs to the host or adapter, and the plugin needs no grant. Cost
     and grants appear under Binding details. Generated Craft.toml text is not printed (AU1 saw a second edited file).
   - (d) Own: a working sRGB .icc file (not built-in) is BLOCKED by digest. The refusal is safe but the message is confusing.

## Verdict per section

| Section | Verdict | Exact change |
|---|---|---|
| Pinned facts | accept | — |
| Placement and publication | accept | — |
| Signal and return | accept | — |
| PhotoCraft profile and locked Background | accept, words | W2: state the digest rule alone ("same profile digest and source at Apply"); drop "change invalidates" event wording |
| Selected placement inspect | revise, words | W1: profile change marks a shown BLOCKED stale too; W3: tagged PC CONFIRM line 4 literal ("Embedded sRGB profile. RGB clips and alpha stays unchanged."); literal BLOCKED for unparsable tag; (d) differing-sRGB-file wording |
| Authoring ladder | accept | — |
| Scaffold and linear invert | accept, words | W4: print generated Craft.toml or state it has no colour key and how `new` takes the owned ID |
| Mistakes and release tests | accept | — |
| Disposition and replays | accept | — |
| Vote sheet | accept | — |

## Residuals (all words, owner and phase)

- W1, W3, (d) text, unparsable-tag text: PhotoCraft adapter with kit lead, before PK-GUIDE.
- W2: PhotoCraft adapter, first freeze.
- W4: kit lead, before PK-GUIDE.
- Open by design (unchanged): installed Adobe RGB/stale/tagged fixtures, Background alpha/layer fixture, all three
  editors unqualified.

Observed: citations, the Color Settings path, recomputed numbers. Inferred: the walks. Proposed: the word fixes.
Unverified: whether PhotoCraft Convert to Profile makes a copy, which X's repair text ("an sRGB RGB copy") implies.

ready for vote
