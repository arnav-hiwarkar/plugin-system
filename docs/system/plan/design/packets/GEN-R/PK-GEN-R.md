# PK-GEN-R · Final review of generated media r2

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-GEN-R, file written 09:00 UTC, sha256 of the
> original `456a4ca4827e9774…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:13 THREAD PK-GEN-R STOPPED after RV2 · READY FOR VOTE on narrowed direct Keep design (D43 r3
> delta w5/PK-GEN-R-r2/). Note: recovery after a durable Undo returns the recorded outcome without recreating the
> item. Release held for durability, codec, exact-sample and resource qualification. **Delivered, not accepted.**
> Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-GEN-R · Sol Medium · Mac. EC `212e73e0a0af`, FC `9a5b06ca4b9f`, PC `f488dbacd4bb`.
Source reading and arithmetic only; nothing built or run. SHA-256 inputs:
- `PACKETS.md` `0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445`
- `D43-generated-media-r2.md` `d412ef4bc487d97f94f438e659816730e7a0c52ffd50358e2d74c7c070059e77`
- `R43-generated-media-review.md` `e81522afdacbc813544f869a81f9b048ae5b78bbc3a1e873ca0256b5d1aa6b59`
- `cases.tsv` `2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23`
- `XAE.tsv` `4aa570a4723f70d5fb96ae6de0ddc57e8ea63fa8d2411837d0cb8260b2dc35f9`
- `XPR.tsv` `76aa80ae6a807cdf00732b805cad165f28f7842b961f28bc13fe3fb8ee529c5a`
- `XPS.tsv` `0100f8b7f0e6e48133033746ff641dc1fe47970f16507678301ae678e92f9e13`
- `D13b-runtime-permissions-r3.md` `8285c21ab21da63a8ce3e37f1ed4c9a83099b54fcb71d8734359c0f6c37ea85b`
- `D47-output-routes.md` `a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080`

**Revise before a two-lead vote.** The common exact-pin adoption check and the transfer to authored media
are specified. The journal error path still allows two edits for one intent. A durable decision for the
first transaction may survive after its sync call returns an error. The current text quarantines an unreadable
journal, but says nothing about a readable surviving marker after the user retries against the pre-swap state.
Collect has a related visible-rename-before-durable-parent-sync window. Both need an explicit unresolved state.

The native observations and calculations support a narrower launch. At the pins FC restore swaps the project
and updates media-pool state (plugins-filmcraft/crates/engine/src/lib.rs:1559–1590), EC edit closure rollback
is in memory (plugins-effectcraft/crates/engine/src/session/edit.rs:52), and PC worker commit fences cancel
even if the document closed (plugins-photocraft/crates/engine-core/src/jobs.rs:256–266).
PC paste can convert to the target document format (plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:708,
:723–729). EC's cited WAV fixture is stereo PCM16 (plugins-effectcraft/crates/media/src/craft_source.rs:4731–4754).
These are source observations. The new native transaction, event ordering, allocation and codec path are proposals.

| D43 r2 section | Verdict and disposition |
|---|---|
| Adoption boundary | **Accept** for design. Fresh guarded direct/sealed Keep and Rasterize cover the warm revoked result and pin substitution on a miss. Authored playback survives producer loss. Current-result reads still require their own checked authority and ancestry. |
| Transaction and custody | **Block.** Specify handling of an uncertain journal decision before reopening the edit/cancel/retry fence. A durable marker and prepared base must resolve the same operation ID across retries. Keep prepared backing charged during this interval. Require a recoverable commit of both the edit and custody facts. |
| Undo, sharing and retirement | **Accept** the custody invariants for design. Stable ID survives out-of-band loss. A live sibling lease forbids reclaim. Exact relink restores verification. Exposed adopted media remains user-retained. |
| Portable references | **Revise.** Qualify adjacent-tree moves and PC bundle reopen first. If Collect stays, define durable parent sync and receipt reconciliation when publication visibility and durability disagree. Exercise normal and recovery saves in every supported mode. |
| Hard limits and arithmetic | **Accept** the values as trial caps and estimates. Enforce budget dimensions separately. At 60 s, 1,090,805,225 B (arithmetic) remaining after estimated ProRes backing and example queue/mux is whole-Job headroom. It cannot establish D13b memory or deadline fit. |
| Release profiles and native evidence | **Block release.** Gate PC on admitted target layout, alpha and color with exact committed samples or refuse. Support EC/FC clip and optional WAV profiles only with installed round-trip and custody qualification. EC's cited WAV fixture is insufficient for the proposed mono IEEE-float route. |
| Author call | **Revise.** Specify cadence/rate and sample encoding in the fixed profile or descriptor. Provide one minimal entry declaration and one producer body, then report their line count separately from the three-line wrapper. Keep one call. |
| Crosswalk credit | **Revise the screen, accept zero full.** The stated sets reproduce 11 IDs / 18 rows and a subset of 5 offline candidate IDs / 9 rows (counts). Service rows directly assert refusal. Define scope and disposition of similar cases, including AE044 and PC001, before calling the screen complete. |
| R43 disposition | **Revise.** Mark definite recovery and the authority check closed in design. Leave uncertain durability, full launch vectors and runtime gates open. Correct the misleading anchors from M1. |
| Falsifiers and owner decisions | **Revise.** Add journal and Collect uncertainty oracles and incompatible PC format. Confirm which deferred features the first proof omits. |

**Counts.** Sampled 36 of 73 source citation occurrences (30 exact, 5 moved, 1 wrong for implied launch
profile). The listed numeric totals recompute. Case join loaded 300 unique IDs (100 each for AE, PR and PC).
Each crosswalk has 200 physical rows. Eight break attempts yielded two same, three refused, three wrong
under permitted readings (counts). L-019 stays open, with EC/FC save, reopen and relink required. L-050
gets zero full routed rows (count). See plugins-home/docs/system/plan/design/LIMITS.md:78 and :117.

**Three required changes**

1. **Kit/runtime and EC/FC/PC editor owners, first generated-media release.** Define pending, committed,
   aborted and unresolved decisions for one durable operation identity. Specify which durable facts settle
   it, who holds the fence or blocks competing mutations while unresolved, and when prep/lease data can
   be reclaimed. Withhold success or cancellation during unresolved status. Add an injected sync-error
   test using a one-frame EC clip and one operation identity, with marker present/absent branches. Retry
   before recovery and replay twice. Require either one stable item plus one Undo step, or no edit plus
   no published item and confirmed reclaim. Use the same decision discipline for Collect parent sync
   if Collect is in this release, with original assets playable in every branch. This catches “retry every
   I/O error” and “rename equals success.”
2. **EC/FC/PC owners, first generated-media release.** Qualify one direct Keep profile per shipping route.
   Require exact digested backing at EC/FC handoff and reopen, deliberate timing/color cues in actual output,
   and exact native samples on compatible PC targets. On a grayscale PC target, a colored one-layer input
   must either preserve the admitted profile through an explicitly designed compatible path or refuse
   before edit. Check output against the input fixture through reopen and Undo/Redo. This catches silent
   paste conversion. Keep WAV conditional on an exact mono float impulse round-trip. Enforce storage and
   time/memory envelopes separately.
3. **SDK and crosswalk owners, first generated-media release.** Publish the one-call direct producer
   example with an explicit or fixed clock, signal and output intent. Label proposed offline adaptations
   separately from current service refusals. Give a rule for borderline model-backed cases and keep full
   credit at zero until a complete check runs. Withhold sealed choice and general destination/placement
   controls from the initial proof.

## Vote sheet

| Decision | Choose | Alternative | Installed-editor check still owed |
|---|---|---|---|
| Adoption | One exact-pin private terminal shared with native conversion | Independent direct and choice terminals | Warm/miss revoke and swap, plus successful authored playback after uninstall |
| Crash and retry | Resolve one durable operation identity before retry; use narrowly scoped native prepare/commit | Broader generic journal with the same durable identity contract | Ambiguous sync both ways, race Cancel/revoke, restart twice, observe one Undo or definite no edit |
| First profile and author API | Direct single clip or compatible embedded still, one call with explicit signal/clock; conditional WAV | Also qualify choice, wider targets and extra profiles now | Signed reader time/color, float impulse, PC pixel/alpha and peak charge tests |
| Destination and cleanup | Saved-project adjacent assets and embedded PC; retain exposed media; defer overrides and managed Collect/deletion | Broader portable custody and verified atomic Collect at launch | Adjacent-tree move, Save As + sibling Undo/Relink, loss of media, actual reservations and failed cleanup |
| Credit | Zero full; name offline hand-offs as proposals with current service refusal preserved | Expand the shortlist after applying a declared screen | Native hand-off success and unchanged document on service refusal |

The leads can vote on this smaller route after the journal recovery and profile changes are written. No
delivery credit follows from this review. Filesystem guarantees, release codecs, native transactions,
memory charges, model custody and the installed-editor outcomes remain unverified.
