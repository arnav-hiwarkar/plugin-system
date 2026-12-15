# RV2-FP1 · REVISE · 6 residuals

15 December 2026 · Independent paper review · FP1-r2 SHA-256 542ab5d27049b966b68d5ae8ba5261edf52a9e7d8de56130237463a29a8160af.
Worker, RV-FP1 and previous FP1 hashes also matched. Pins: EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb.
A 30, B 21, C 35. All 86 ballot rows from A15:14–99 occur exactly once. The moves at r2:206–209 reconcile the totals.
The fixed partition still needs its independent golden, and the effective-restore veto belongs at first Apply.

| RV-FP1 | Check against r2 | Disposition |
|---|---|---|
| B1 | Verbatim 6–17. Lines 27–29 leave Cancel and Apply on the same path. Line 8 drops explicit native prerequisites. | Partly |
| B2 | Verbatim 92–101. The purported positive impulse tap can vanish at EC255. See 94–96. | Partly |
| B3 | Verbatim 114–122. Lines 116–119 leave the test free to cover just one of the two fetch paths. | Partly |
| B4 | Both blocks verbatim 132–135,148–153. Line 151 repeats a warm arm whose scope line 147 defers. | Partly |
| B5 | Verbatim 155–162; compatible with 136–143. Pre-store float check and no-hook stale control survive. | Applied |
| B6 | Verbatim 164–169; 170–171 agree. Float tail plus raw words reject no-op and clear-all. | Applied |
| B7 | Verbatim 53–58, one Inputs derive and distinct schemas at 39–62,200. Line 56 is ambiguous. | Partly |
| N1 | Substance at 104–106. Group creation/duplicate sites, separate build identity and edited placement retained. | Applied |
| N2 | Substance at 107–110,184. Staged destination sentinel and separate native regression retained. | Applied |
| N3 | Substance at 124–127. Old sibling write and unknown-build fast-path check retained. | Applied |
| N4 | Substance at 19–35. Fresh author gets steps 1–5; concept totals 19/17 and comparator 20/18 retained. | Applied |
| N5 | Substance at 201–202. Corrected M1/M2 history and ballot copies recorded. Available three repo hashes matched. | Applied |

N1–N5 supplied directions and evidence, with no verbatim replacement blocks. B1–B7 are all at the right locations
as literal text. Dispositions above include surrounding scope and how each fixture can be exercised.

## Exact residuals

1. **Native prerequisites — replace r2:8.** B1 scopes the fixture. PK-REL-r2:78–91,105–125,257–265 governs
   prerequisites and explicitly puts EC.G's inventory before private use.

   > Qualify the private-preview fence before running. Keep the native P0 sequence and the EC.G, FC.G and PC.G
   > prerequisites in release order, including EC.G's exit inventory before private use. Open only the qualified
   > preview recipient in A. Each other supported route opens at its own gate.

2. **Walk branches and durability — replace r2:27–29.**

   > 5. **A** Choose Try Glow. Read the offer or named repair. Exercise Cancel as a separate exit: it clears
   >    the private picture and adds no undo step.
   > 6. **C** After in-session qualification, start a fresh Try. On its successful path confirm the named finish
   >    once for the placement and Apply once. Undo once and redo.
   > 7. **C** At durability qualification, save and reopen an isolated copy. Recover EC/FC build and strength
   >    or PC bake and locks. Open normal durable writes only after this check and the route's other gates pass.

3. **EC crop witness — replace r2:94–96.** For sigma 24 the maximum blurred alpha from the unit impulse is
   1/D² ≈ .000277708, below half a U8 code even at the centre. EC255 cannot distinguish the two tails.

   > At unit scale place an opaque white impulse on the boundary of a smaller offset raster in a larger comp.
   > With strength 1, probe the adjacent clear in-frame pixel and the first outside coordinate before EC255:
   > require positive float Halo alpha inside and clear outside under the declared crop. Repeat with a wider
   > padded backing buffer and require identical crop and in-frame words. Require a full declared parent or
   > refuse. Qualify adjustment separately using comp-below, with an ROI-edge twin.

4. **FC fetch coverage — replace the checker and substitution sentences at r2:116–119 from “On a half”.**
   Native region eligibility can return early. A change in the general branch alone can pass one checker.

   > Run the half checker through the region-eligible arm and separately through the general fetch arm.
   > In each, require a checked private Try result, a full-scale adapter request, original plane dimensions
   > and alternating canonical parent words, then .5 after area reduction and no bloom. Reject an already
   > reduced checker. In each arm inject an equal-size plane with the same PTS and a different indexed
   > occurrence or producer and require refusal before any result handoff.

5. **PC profile twins — replace r2:148–153.** The Apply publication is a native swap; the preview publication
   is a private handoff. Test each at its own gate.

   > In A, use otherwise identical tagged and untagged sRGB twins. Pause each original Try before its private
   > handoff, change only working RGB to Adobe RGB and release. The tagged Try hands off exactly once. The
   > untagged Try returns STALE with no handoff, and a fresh Try names the unqualified profile.
   > In C, repeat with a paused qualified queued Apply before the native action boundary. The tagged Apply
   > adopts its checked raster exactly once. The untagged Apply returns STALE with zero writes and no history
   > change. In a seam test change the embedded digest with ordinary revision fixed and require STALE. On
   > a fresh Try, a malformed tag and a bad working lookup each refuse before pixel access.

6. **Halo gain and coverage — replace r2:56.** D41:101 gives the equation. Lines 55 and 61–62 already agree,
   including the alpha jump at zero. Locked-alpha refusal and native quantization happen after this working rule.

   > For every strength greater than zero, add strength times the spread RGB to the source RGB. Compute Halo
   > coverage as source alpha plus (1 − source alpha) times spread alpha, independent of positive strength.

## Pinned seams and follow-through

- EC E1, `crates/render/src/pipeline.rs:795–807,1464–1505,1646–1670`. Rebase is separate from source and ROI
  construction. Observe parent/crop before padding and inspect pre-finish working words.
- EC E2, `crates/render/src/pipeline.rs:948–967` and `crates/project/src/settings.rs:247–269`. Native GPU/CPU
  dispatch and effective Gamma have distinct seams. Observe 127/255 at the next native read,
  and count legacy dispatches to catch an idempotent second quantizer.
- FC F1, `crates/render/src/lib.rs:615–681,714–718,744–755,775–778`. Both fetch branches and interpolation
  fallback are visible. Frame PTS is informational at `crates/frame/src/lib.rs:128–137`; add producer/index evidence.
- FC F2, `crates/render/src/mask.rs:189–201`. Native mixing has a separate post-effect step. A future k=.5
  return with source=.2 and effect=.6 distinguishes .4 from double-mixed .3 before Motion and display.
- PC P1, `crates/engine-core/src/cmd/color_cmds.rs:442–453,508–523,976–989,2052–2058`. Native resolver falls
  back and settings have a distinct session path. The strict sibling and preference-only race are observable.
- PC P3, `crates/engine-core/src/session/execute.rs:334–340,371–374,409–433`. Action hook precedes swap,
  damage and history. A guard after the hook can preserve pixel equality and still fail the zero-hook check.

Integration lead owns the text and a fresh review of the resulting hash. EC, FC and PC owners own the proposed
seam witnesses at their existing gates, with FP1-G reused in C where scoped. No installed evidence or release credit.
