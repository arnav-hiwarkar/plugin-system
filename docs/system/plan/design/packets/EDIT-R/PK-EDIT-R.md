# PK-EDIT-R · Review of D44 r2 structured edits, with D19 r4 revision agreement

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-EDIT-R, file written 08:53 UTC, sha256 of the
> original `84b5b9f112bc0c58…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:07 RV2-PK-EDIT-R · w5/RV2-PK-EDIT-R/RV2-PK-EDIT-R-final.md · 21c03e386aeeb3ed · THREAD
> STOPPED (D44). Residual: D19 and D44 must advance the shared history stamp on every effective restore, including EC
> history jumps by ID or index that bypass undo/redo handlers and branch jumps; keep it when the user selects the
> current node; add both to F2. F8: one-byte refusal measured against total charged memory (402,653,184 B output tiles
> under 805,306,368 B four-layer ceiling). Ledger 75/52/22/10/43 reproduced; PC057 C conditional. **Delivered, not
> accepted.** Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · packet PK-EDIT-R · claude-opus-5-5 Medium · role review. Editor pins plugins-effectcraft
212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb. Inputs (sha256):
D44-structured-edits-r2.md d6d5fed181583aeae85f548af71c34e0b3f574f5ef280ce7c3cb152c1bdcb5f7;
R44-structured-edits-review.md ef5e594c89bb79077d0d2c762d495e78d8f2163ffafdb37527098d4384002b95;
D19-placement-record-r4.md 6fe497455e65bde3fac6bd58b9fa0ab4638fe0f145f5499924dc1c2e296ef565;
cases.tsv 2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23;
XAE.tsv 4aa570a4…35f9; XPR.tsv 76aa80ae…529c5a; XPS.tsv 0100f8b7…e13;
GAP1-capability-packages.md c3912eea…7e00e. Source reading and arithmetic only; nothing built or run.
Milestones: PK-EDIT-R-m1-citations.md … m5-simplicity.md in this folder.

## Findings, most decision-relevant first

1. **D19 r4 and D44 r2 disagree on what the Change base is.** D19 r4 line 53 makes the checked revision "the D44 Change
   base"; line 77 rejects stale bases after unrelated edits; line 96 points to "D44's whole-base conflict rule", which
   D44 r2 deleted. Followed literally, the tracker never lands (F1 fails). D44 r2 line 40 flags it, gives no text.
2. **Undo stamping is unspecified.** EC history stores whole snapshots only
   (plugins-effectcraft/crates/engine/src/session/edit.rs:93 and :164).
   Per-occurrence stamps on undo need a project diff or per-step touched sets; neither is named or costed. A
   single whole-head stamp on undo, redo, replacement and invalidation is simpler and still passes F1 and F2.
3. **PC byte ceiling refuses credited rows.** 268,435,456 bytes (arithmetic, holds) is below two RGBA16 layers of a
   6,000 × 4,000 photo, 384,000,000 bytes (arithmetic; size is an assumption).
   PC023, PC060, PC059 (6 rows, count) refuse.
4. **FC set clip source differs from native Replace.** Native overwrites name, label and colour and recomputes
   `source_in` (plugins-filmcraft/crates/engine/src/clip_ops/replace.rs:72–:76); D44 r2 keeps them unchanged.
5. Ledger reproduced: 300 case ids as a set; 75 assigned, 52 survivors, 22 routed, 10 native, 43 gap (counts). R44's 53
   was wrong. Reproduction needs PC tokens matched against the first needs word only; GAP1 should say so.
6. Citations: 22 opened, 21 exact, 1 moved; extra check found markers.rs:59 used for sequence time, which is :57.

## Extra · What is a revision: D44 r2 against D19 r4

|Point|D19 r4|D44 r2|Agree?|
|---|---|---|---|
|Identity|(admission incarnation, serial), serial strictly increasing outside history (line 51)|Uses D19 serial as the publication head (lines 29–36)|yes|
|Fresh serial on undo, redo, replacement, invalidation, return to identical bytes|line 54|stamps advance on the same writers (lines 42–44)|yes|
|Burn abandoned, refuse exhaustion|lines 55, 86|line 66, line 47|yes|
|No-op or failed Change leaves head unchanged|line 56|lines 86–88|yes|
|View-only changes|need separate D44 witnesses (line 56)|selection and view stamps (lines 22, 45)|yes|
|Reopen is a new admission|lines 11–14|line 67|yes|
|Change base|same checked revision as placement snapshot (line 53)|two bases: frozen evidence keeps old serial, adoption on current head (lines 27–40)|**no**|
|Staleness after unrelated edits|reject (line 77)|reject a stale *candidate*; adopt *operations* when witnesses match (lines 29, 38)|**no as worded**|
|Conflict rule cited|"D44's whole-base conflict rule" (line 96)|scoped witnesses; whole-base rule removed|**no**|
|Result-only changes count as content|D44 must include them (line 95)|named only for joins (line 39); not in the stamp writer list (line 42)|**partial**|

Proposed text, the smallest that makes both agree:
- D19 r4 line 53: "Use that same identity for the placement snapshot, D40 evaluation revision and the *evidence* base
  of a
  D44 Change. A Change is adopted onto the current head under D44's witness rule."
- D19 r4 line 77: "Reject stale *candidates* even after unrelated edits." (A candidate is always rebuilt on the head.)
- D19 r4 line 96: "Use D44 r2's witness rule for Changes and D19's whole-base rule for candidates."
- D44 r2 line 42: add "Result-only publications" to the writers that advance dependent-input stamps.

## Verdict per section

|D44 r2 section|Verdict|Exact change or what is missing|
|---|---|---|
|Freshness|revise|Replace per-occurrence stamping on undo, redo, replacement and invalidation with one whole-head stamp included in every witness; or name the touched-set source per editor and its cost. Add Result-only writers (line 42)|
|Two bases|accept, conditional|Adopt together with the three D19 r4 line edits above|
|Native ownership|accept with corrections|edit.rs:221 → :223 for the token renewal; markers.rs sequence time at :57 not :59; note EC's existing never-reused allocator at edit.rs:108–:115 for reuse|
|Apply once|accept|Name the adapter entry that replaces EC batch.rs:108 and FC lib.rs:1456 on refusal (still words only)|
|Ceilings|revise|PC bytes: charge against the admitted canvas and format (for example 4 full layers), capped by the host budget; or drop high-depth rows from credit. Jobs: remove "cannot fit" (line 37) or give a time figure|
|Author surface|accept|Optional: a named `Staged` return type instead of `Result<()>`|
|Offered pairs|revise|FC set clip source: state name, label, colour and offset behaviour against native Replace (replace.rs:72–:76)|
|Row ledger|accept|State the PC token rule (first needs word). PC057 C credit holds only if its sequence is one invocation|
|First release|accept|—|
|Conflict rule|revise|Add the reason "It would change items outside the approved scope"|
|Falsifiers|accept, extend 2|F8: add a 6,000 × 4,000 RGBA16 two-layer split at the chosen ceiling. F11: assert name and label against native Replace|
|R44 disposition|accept|Note that R44's 53 was its own error|

## Three required changes

1. **One revision vocabulary.** Apply the three D19 r4 line edits and the D44 r2 line 42 addition above, in the same
   vote.
2. **Simpler stamps.** Whole-head stamp on history moves; first-release scopes are selection, owner and explicit
   occurrences only; drop query, range, lock and IME stamps until a verb needs them (8 stamp kinds to 4, count).
3. **Ceilings that match credit.** Canvas-relative PC byte ceiling (or drop 6 rows), count-only job hand-off, FC
   replace semantics stated, one new refusal reason.

Ready for a two-lead vote: yes for Two bases, Apply once, Author surface, Row ledger, First release; the other
sections after the three changes, which are text edits, not new mechanisms.

## Vote sheet

|Decision|Chosen|Alternative|Only an installed run can settle|
|---|---|---|---|
|Change base|Two bases; D19 r4 amended by 3 lines|Whole-base rule (jobs nearly never land)|How often jobs land under real editing|
|Undo and redo stamping|One whole-head stamp|Per-object stamps with per-step touched sets in 3 editors|Cost of diffs; how often users undo during jobs|
|Stamp kinds in release 1|4: occurrence, field, dependent input, selection|8 as drafted|Whether any first plugin needs query scopes|
|PC byte ceiling|4 layers of the admitted canvas and format, capped by host budget|Fixed 268,435,456 and drop 6 high-depth rows|Peak memory on real 24 MP and float documents|
|Job hand-off bound|Count ceilings only|A millisecond budget with its own refusal|UI stall time at 4,096 writes|
|FC set clip source|Follow native Replace for name, label, colour; keep IDs, links, positions|Keep labels too (second replace semantics)|User expectation; reopen fidelity|
|Out-of-scope derived effect|Refuse with a new reason text|Reuse "Invalid edit"|Whether users understand it|
|Ledger|52 survivors, 32 routed or native rows|R44's 53|Which credited rows actually pass their checks|

## Not verified

Complete writer interception in any editor; whether `keep_view_settings` on EC undo changes witnessed fields; real
document sizes in the PC rows; that a PC Actions-free reading of PC057 C fits its check; anything about timing or
memory.
No build, guest run, fixture or editor trial was performed.
