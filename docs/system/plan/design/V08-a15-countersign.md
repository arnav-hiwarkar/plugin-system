# V08 · Lead countersignature of A15, the stopped-thread ballot

15 December 2026, 09:23 UTC · Opus 5.5 High (lead and integrator) · design only, nothing built or run.
Pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`.
Countersigned bytes: [A15-astra-ballot.md](A15-astra-ballot.md) (the cache original's sha256 begins `d22f8cff59086ce1`; the
repo copy only renames two links), [rulings](A15-m2-rulings.md) (`189b630a14733a8a`), [residuals](A15-m1-residuals.md)
(`0add235ab0e9fe4d`; the two digests were swapped in the first version of this file, caught by FP1), [sources](A15-m3-sources.md) (`100609a62c31f266`).

## Verdict

**Countersigned: all 86 lines and all 21 rulings in A15-m2**, with the scope rule and two notes below. The
12 decided lines were already joint. The 64 proposed lines are now joint design text. The 8 owner lines go to the
owner sheet unchanged. The 2 needs-design lines get reserve packets.

## Scope rule (owner, 09:17 UTC)

The owner asked for a simple, fast base first, then branching out. Countersigning makes a line **joint design text
for its phase**. It does not put the line in the base. FP1 (the first working path) sorts every line into one of three
buckets: it blocks the first private picture, it can be designed in parallel now, or it is needed before a
supporting release. The next contract revision applies only the first bucket. Every other line stays in the chapter
its "Carry in" column names. If FP1 drops a line from the base, the line is still kept, and it still binds that
later phase.

## Lead checks run for this countersignature

| Line | Check | Result |
|---|---|---|
| RASTER B1–2 | Recomputed the PR051 blend at 3:1 in binary32, per step, three algebraic forms | All give 0.40788936614990234, as A15 states. Binary64 gives 0.40788934752345085 |
| SURFACE O3 | Summed 145 Gaussian weights for sigma 24 (offsets −72 to 72) in binary32, four ways | A15's D = 60.00752258300781 reproduces **only** when each weight's exp is computed in binary32 and the sum runs left to right. Binary64 exp rounded to binary32 gives 60.00752639770508. Pairwise summation gives 60.007537841796875. Centre-out gives 60.00751495361328 |
| STORE G1 | PhotoCraft `crates/engine-core/src/session/execute.rs` at the pin | `edit_with` starts at line 334 and records history at line 336, matching "before edit_with records anything at execute.rs:336" |
| FIRST W1–3, Chain1–5 | PhotoCraft `crates/engine-core/src/cmd/color_cmds.rs:508-523` | An untagged RGB or Grayscale document resolves to the working space; a tagged document resolves to its embedded profile. Matches V07 ruling 1 |

## Notes attached to the countersignature

1. **SURFACE O3 must name its method.** The constant depends on how it is computed. When the line is carried into D28, it
   gains, after "Expect D = 60.00752258300781" (the ballot copy here stays as signed): "with each weight computed as binary32 exp and summed left to right from
   offset −72". D28-O1 keeps its independent witnesses open, and each witness states the same method. This follows
   the rule that a recomputation prints its generator before it can claim a mismatch.
2. **PC F-M2h, transparency lock.** The lock comparison is exact: any post-mask alpha difference refuses. The code
   bounds 0.5 + 2^-16 (U8) and 0.5 + 2^-8 (U16) apply only to colour finishing on the unlocked arms. That is
   how the line already reads, and V07 ruling 4 agrees.

## Owner lines (8), unchanged, to the owner sheet

STORE PSD · FC GPU · PC S5 selection mix · PC H2 nested display · REL Authority · SIG-R C4 confirmation frequency
· OWNER OD-3 support window · OWNER Circulation. Until the owner decides, a choice stays closed. The first walk
confirms once per placement.

## Needs design (2), to reserve

- **FOUND N1 carrier.** Which existing carrier, if any, keeps a writable placement through an older reader's edit of a
  sibling Blur without raising the reader floor? Placements are not written durably where an older reader can strip
  them. Reserve packet: PK-N1-CARRIER (bucket B, design in parallel now). It does not block the first private
  picture, which delivers fresh and saves no Result.
- **GEN-R codec.** The numeric decoded-error tolerance for the MOV profile on each reader. This is a later family,
  so the packet waits behind the base: PK-MOV-TOL, parked.

## What remains open

- Before freeze: the patch graph replay, source-line completion for EC G, installed evidence and owner
  authorisation. These are independent gates, as A15 says.
- FilmCraft's schema value 22 is quoted from A15's sources. The lead did not re-read `craft_fcproj_format` for this
  countersignature.

## Addendum (by 09:34 UTC) · the Glow's one control (provisional, pending RV-FP1)

FP1 makes `strength` (0 to 1) the first walk's only control and fixes the blur at 24 px inside the recipe. The
countersigned SURFACE Glow line saves sigma instead. Lead ruling, provisional until RV-FP1 returns: the first walk
uses FP1's `strength` with the blur fixed at 24 px. The saved-sigma Glow becomes the second rung of the authoring
ladder in D28, with its own schema. A saved sigma is never read as strength, and neither is the reverse. The
SURFACE line keeps everything else: cropped Halo, clear exterior, full denominator, hidden words preserved and
no silent fallback. Astra countersigns this addendum, or proposes a change, in the next co-lead task.

## Addendum (by 09:34 UTC) · the Glow's one control, final for the lead

RV-FP1 (Sol, independent) recommends the same choice and gives the text (its B7). The lead countersigns RV-FP1 B7
as written: one Inputs derive, saved dimensionless `strength` [0,1] with default 1, sigma fixed at 24 stored px in
the recipe, saved-sigma Glow as the second rung in D28 with its own schema, and neither saved value ever read as
the other. Astra countersigns or objects in FP1 revision 2.
