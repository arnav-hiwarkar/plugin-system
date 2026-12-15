# PK-GEN-R-r2 · D43 r3 generated-media revision delta

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-GEN-R-r2, file written 09:11 UTC, sha256 of
> the original `0c2394007200a37d…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the
> cache. Manager ledger line: 09:13 THREAD PK-GEN-R STOPPED after RV2 · READY FOR VOTE on narrowed direct Keep design
> (D43 r3 delta w5/PK-GEN-R-r2/). Note: recovery after a durable Undo returns the recorded outcome without recreating
> the item. Release held for durability, codec, exact-sample and resource qualification. **Delivered, not accepted.**
> Votes are in the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · PK-GEN-R-r2 · Sol Medium · Mac. EC `212e73e0a0af`, FC `9a5b06ca4b9f`, PC `f488dbacd4bb`.
Source reading and arithmetic only; nothing built or run. SHA-256 inputs (paths relative to CACHE):

- `pk/PACKETS.md` `0407f4e1315b64082e3fa45b283be40dedb08253e5422a19cc83a696d2930445`
- `cur/D43-generated-media-r2.md` `d412ef4bc487d97f94f438e659816730e7a0c52ffd50358e2d74c7c070059e77`
- `cur/R43-generated-media-review.md` `e81522afdacbc813544f869a81f9b048ae5b78bbc3a1e873ca0256b5d1aa6b59`
- `cur/D13b-runtime-permissions-r3.md` `8285c21ab21da63a8ce3e37f1ed4c9a83099b54fcb71d8734359c0f6c37ea85b`
- `cur/D47-output-routes.md` `a597d5d082a778992228acc46ad7a7dbbe66cf4a533a61d4656829305a41a080`
- `cur/LIMITS.md` `ffb95581bb48cfe7edbb3d3956bb1f197cd60b1f5b80f05267ded543efcf4d40`
- `cur/cases.tsv` `2b9705b1b5a2dbde0673f3856452c229f12d14328b4cef883c7c98626b69ad23`
- `w5/XAE/XAE.tsv` `4aa570a4723f70d5fb96ae6de0ddc57e8ea63fa8d2411837d0cb8260b2dc35f9`
- `w5/XPR/XPR.tsv` `76aa80ae6a807cdf00732b805cad165f28f7842b961f28bc13fe3fb8ee529c5a`
- `w5/XPS/XPS.tsv` `0100f8b7f0e6e48133033746ff641dc1fe47970f16507678301ae678e92f9e13`
- `w5/D43r2/D43-generated-media-r2.md` `1ea95c2f9123ffe82ef50a3f5a23f7b943cff1fa95eec02844eefe559e4aabcb`
- `w5/PK-GEN-R/PK-GEN-R-final.md` `456a4ca4827e9774f7e528b03521bd05040d23ba4693ad923f0b866a4d5b93f5`
- `w5/PK-GEN-R/PK-GEN-R-m1-citations.md` `9f9a4bd0ab523ee19df58b26e29695111a6b8fcf817b0cd11ab6583c391f5b87`
- `w5/PK-GEN-R/PK-GEN-R-m2-arithmetic.md` `bafa05b9158d7f134428c91c224c788e1c065cf3ac54540b7736056cc0c277ce`
- `w5/PK-GEN-R/PK-GEN-R-m3-replay.md` `cd9a7c26074e009b582bd410893bf397564c96ebb80e3e8e95661f8fe13131c9`
- `w5/PK-GEN-R/PK-GEN-R-m4-breaks.md` `ccf91b04686e9f360544e7bc798eb13f87a05ba9f57a56485ce92350edee43e3`
- `w5/PK-GEN-R/PK-GEN-R-m5-simplicity.md` `7cbdbc1340b494e4d66e6aee13506327639ef8cebb0ee9a48d308e885d92707c`

Build on the manifest-matched `cur/D43-generated-media-r2.md` reviewed by PK-GEN-R. The writer copy
differs only in reservation wording and an estimate lead-in. Its requirement to physically reserve
commit and recovery writes is retained. The final review is at `w5/PK-GEN-R/PK-GEN-R-final.md`.
This delta supersedes r2 where indicated. It is ready for two-lead design voting, with release held.

**First proof.** Direct Keep transfers one checked output into one durable native edit. EC/FC require
a saved project and a verified adjacent asset. PC gets a compatible embedded still. Install and
measure those three paths before granting delivery credit. The r2 exact-pin terminal rule,
authored/current-Result distinction and stable undo/relink invariants still apply.

## Review closure

| Required change | Disposition and replacement | Owner and remaining gate |
|---|---|---|
| 1. Durable operation identity and sync ambiguity | **Closed in design.** One T survives retry and restart. A failed sync holds the recovery gate and all prepared charges until the authoritative journal proves committed or definitively absent and sealed aborted. No success/cancellation on unknown status. The amended C fixture tests both durable outcomes, before-recovery retry and two reopens. Collect is removed from the first proof. | Kit/runtime and EC/FC/PC owners qualify storage, validate the durable identity and replay, and race Cancel/revoke on installed editors before first release. |
| 2. Single direct profile per shipping route | **Closed in design.** Fixed clip and PC targets, verified EC/FC digest through reopen, coded timing/color controls, exact PC producer-relative samples and grayscale refusal. WAV conditional on a mono IEEE-float impulse. Storage, deadline and memory qualify independently. | EC/FC/PC owners owe signed native round-trips and custody fault tests for each enabled mode. |
| 3. One-call producer and defensible case screen | **Closed in design.** Entry declaration, separate bounded producer and fixed clock/signal are explicit. Offline hand-offs are candidate proposals and service calls retain refusal. The shortlist is bounded, named borderline cases are disposed, and full credit is zero. Choice and general destinations/placement wait. | SDK and crosswalk owners verify the published binding, run native checks, and join exact committed case IDs before changing credit. |

## Adoption and unchanged invariants from r2

A direct Keep takes a fresh destination-bound D47 checked borrow at the irreversible native decision.
The kit checks live authority, exact pin, document incarnation/target witness, coverage and ancestry,
immutable complete backing, quotas and cancellation. Both warm and missed lookups must prove the same
pin. After authorized adoption, ordinary authored playback survives producer loss. A current matte
or depth request separately needs live checked Result authority, source generation/time coverage and
closed ancestry. Provenance alone does not create a Result. The same rule applies to future sealed
choice and native cache-to-authored conversion. R43's authority and definite recovery issues are
closed in design. The new journal rules below cover its remaining uncertainty. L-019 and L-050
retain their existing evidence gates. L-049 places all installed work behind owner authorization.

## Durable decision, first-release custody and fixture C

**Replacement for r2 lines 43–60 and controlling rule for its custody table.** Keep one host operation
identity T from the receipt through native publication and recovery. The host retains T across repeating
the same Keep (including after restart). Before any write, durably record a pending receipt. Before
attempting a commit, sync exact backing and its parent where applicable, then durably prepare the
document incarnation, recovery base, prepared edit and Undo record, stable asset/item IDs, and
provisional leases. The prepared base includes compatible unsaved edits. The journal decision references
this exact preparation and binds the edit and custody together. Reserve backing, journal, recovery and
commit metadata physically before the final fence. Hold each charge until its durable ownership transfer
or verified reclamation. Admit only storage with a qualified recovery protocol.

| Decision | Settling facts and host action |
|---|---|
| Pending | Durable receipt, with or without complete prep, before a decision write starts. The project may evolve while preparing. Under the native fence obtain the fresh exact-pin guard and revalidate the base, target, quotas and cancel state. Cancel or a failed precondition can still win before the write starts. |
| Committed | A validated durable commit record binds T to complete verified backing, prepared base/edit/Undo and lease transitions. Native swap is prepared and infallible. Applied T and the resulting checkpoint/history are recorded together so replay on the recorded base installs the same IDs and Undo entry once. Publish after swap; reopening T returns that outcome and Cancel reports completion. |
| Aborted | A durable abort record, issued when no commit was attempted or after authoritative recovery proves no commit can survive. Recovery seals absence durably before releasing the fence. No edit or ownership transfer. Close writers and remove only verified receipt-owned private backing. Keep failed unlinks charged. A later explicit Keep can obtain a fresh T and guard after resolution. |
| Unresolved | A decision write may have happened, durability cannot be established, or a required recovery fact fails validation. Keep the durable pending/prepared receipt and charge intact. Report recovery pending. Repeated Keep resolves T; neither success nor cancellation is issued. Resume editing or reclaim only on a settled record. |

The runtime and editor commit coordinator hold one cross-process fence from the final live guard check
through the decision attempt. On uncertain return the coordinator can release the in-memory guard after
installing a recovery-required gate under that fence. The preexisting durable receipt and prep enforce
the gate also on restart, before open or write access to that document. Other processes may not bypass
it. Block mutations, save, Undo, cancellation, conflicting adoption and a new T against the fenced base.
A delivery timeout can return recovery pending and stop all guest work. It cannot roll back or release T.
Order racing revoke and Cancel behind the already attempted decision for this operation. Apply revocation
to fresh work. Recovery finishes a verified durable commit using its recorded guarded decision, without
a guest rerun; if no decision survived, abort and require a new guard for any later Keep.

Under the same fence, read the authoritative recovered journal and validate T, prep and its base, or
the native checkpoint's evidence that T was already applied. A readable marker after a sync error
requires qualified durability confirmation before publication. A missing marker on a live read proves
nothing. Confirm a stable journal boundary where the old write can no longer appear, then persist the
abort. Inability to reconcile leaves the gate and charges active. An interrupted resolution repeats
under the same T. Retain the receipt until checkpoint and lease facts are independently durable and
the result for T is recoverable. A failed journal sync never enters ordinary ENOSPC cleanup.

**Launch custody changes for r2 lines 23–30, 62–75, 99–124 and 135–145.** EC/FC require a saved
project and its approved adjacent root. PC uses the private recovery volume and embedded tiles.
The receipt owns all precommit payloads, including renamed ones. Add the Unresolved state above to the
custody table. Remove the Collected row and Collect reservation from release one. Remove overrides and
fallback destinations from this profile. Exposed assets remain user-retained; remove the managed-delete
command from release one. Keep Save As leases, stable relink and offline redo as specified. A failed
file or parent sync during backing preparation precedes the native decision: no native edit or success,
with uncertain backing kept private, fenced and charged until resolved and cleanup is confirmed.

**Deciding fixture C.** One-frame EC clip, one T and a distinct existing item. Sync the prepared base and
backing, inject a sync error during decision, and repeat Keep before recovery. Race Cancel and revoke.
Restart twice (count) with a verified durable marker versus definitive absence. Expect one stable
new item and one Undo step versus zero new items/steps with confirmed reclaim (counts). Compare actual
pool, history and leases across both opens. A third branch with an unprovable journal stays unresolved.
A qualified native checkpoint may implement this boundary if it preserves unsaved edits and history.
Kit/runtime and EC/FC/PC editor owners owe this installed proof before the first generated-media release.

## Profiles, author call and native evidence
**Replace r2 lines 183–214.** Direct Keep only. Stage one output, show the native offer, and make one
nonmerging edit. EC/FC add a bin item. PC adds an embedded raster layer. Defer sealed choice, automatic
cache-to-authored Rasterize, timeline placement/replacement, custom target/root, source-aligned clock
and regeneration controls from this proof. The common D47 exact-pin terminal rule still governs those
future routes. Guest outputs carry intent and signal, never a pathname. User activation grants the
native edit and its approved destination; source-bound jobs need their own scoped source Read.
The input-free example uses no source Read or guest Files permission.

| Route | First qualified target and pass condition |
|---|---|
| EC and FC clip | Silent opaque progressive SDR ProRes 422 LT MOV. Initial fixed profile uses 1920 × 1080, 30/1 frames/s, upright packed RGB8 input in full-range Rec.709 (counts and format labels), with explicit Rec.709 tags and the profile's fixed limited-range coded Y′CbCr. Refuse unsupported signal. Finish the private encoder, probe the exact native-read bytes, and hand off only the verified digest under T. Decode those same bytes at handoff and reopen. Use asymmetric orientation marks, saturation patches, a grayscale ramp, black/white bars and labeled frame ticks in the generated input. Compare actual native output against reference clock, color and orientation with a declared codec tolerance and range/tag checks. Require PTS n/30 s and duration N/30 s for N frames (arithmetic). A bad tag, an off-by-one cutoff, a range error, or a different valid MOV under the same name fails. Compare reopened and Undo/Redo backing to the original digest. |
| PC still | One fixed candidate profile, upright SDR sRGB RGBA8, straight alpha, with exact canonical samples and geometry. Admit only a native writable raster destination with that supported layout, alpha and color interpretation, including exact representation of partial alpha. Reject incompatible mode, width, placement geometry or profile before edit and recheck at the commit fence. Compare the committed native layer's samples directly to the producer fixture (including translucent color), through save/reopen and Undo/Redo. Refuse if qualification cannot establish exact samples. The grayscale target must refuse with original layer, visibility, selection and history intact. |
| Optional EC and FC WAV | Separate mono IEEE float32 PCM WAV, 48,000 samples/s (count), one sound asset. Require exact sample count, channel mapping and sample-by-sample mono float impulse round-trip through native read, save/reopen and Undo/Redo on both shipping editors. Include a finite small nonzero sample between adjacent PCM16 levels and signed impulses at known indices. Withhold WAV until that passes. |

Qualifier G covers intact adjacent-tree move, Save As with sibling leases, and ordinary exact Relink
after hiding originals. Exercise normal and recovery saves in each admitted mode: EC compact JSON
and XML as supported, FC file and folder, PC ZIP and directory bundles. Do not allow an unqualified
mode to write a generated asset it cannot faithfully recover. A qualified second machine opens the
authored backing without the producer or source. Qualifier K checks color/time or exact samples and
the digest at both handoff and reopen. Qualifier L embeds then reclaims scratch after durable custody.
For K's PC tile use RGBA bytes (255,0,0,255), (0,255,0,255), and (32,96,192,128) at adjacent
known coordinates (fixture inputs). Compare the exact values in committed native storage. Repeat with
the grayscale target and verify no native edit, including the pre-existing hidden layer.
Keep r2's trial 4 GiB Job, 12 GiB document and 16 GiB staging caps and volume floor (arithmetic).
The r2 4K cases, multiple-candidate queue, Collect allowance and other profile estimates are sizing
examples outside first-proof admission. Retain one output and at most two queued units (counts).
For the 60 s 4K planning example, 4,294,967,296 − 3,063,063,063 − 132,710,400 − 8,388,608
= 1,090,805,225 B (arithmetic with estimated codec backing). This is aggregate Job headroom.
Admit D13b r3:196–205 guest memory (256 MiB default, 1 GiB ceiling), reply (64 MiB default,
512 MiB ceiling), and wall/work deadlines (60 s default, 600 s ceiling, 1 s maximum slices)
independently. Keep host/device residency and writer/staged backing separately reserved and measured.
For example, 100 million packed RGBA8 pixels use 400,000,000 B (arithmetic). A guest that holds the
whole image exceeds its default memory before other allocations; use bounded tiles with measured
coexistence or refuse. Each limit is a ceiling.

**Pinned source anchors.** Pin references in r2 stay unless replaced here.
EC clip and PC serialization cite r2:187–189. EC WAV's reader test constructs stereo PCM16 at
plugins-effectcraft/crates/media/src/craft_source.rs:4731–4754. Float metadata handling at :2388 is
separate precedent. The WAV writer and FC reader anchors give implementation entry points only.
PC ordinary paste derives target mode/sample, then converts if necessary at
plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:708–729. Use native insertion as a
precedent, with a pre-admitted exact surface and no fallthrough to converting paste.

**Replace misleading citation targets in r2 native-behavior rows.** Footage enum:
plugins-effectcraft/crates/project/src/item.rs:40–44. EC default output protection:
plugins-effectcraft/crates/engine/src/output_guard.rs:1060–1080. Fill cleanup and Keep:
plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:334–356. FC consolidation transcode and
timing: plugins-filmcraft/crates/engine/src/project_manager.rs:368–381. Treat the proxy condition at
:389 separately. Preview relocation: plugins-filmcraft/crates/engine/src/previews.rs:241–261.
The reference to render_queue.rs:598, which describes segment output, drops from naming evidence.

**One-call SDK sketch, proposed.** The entry declaration opts into a direct media Job. The immutable
clip descriptor fixes full-range packed interleaved Rec.709 RGB8 with R/G/B bytes in order, top-down
tight rows, upright geometry, the cadence above, and a count of 300 frames. The producer receives
an ordered zero-based frame request and one bounded frame writer per pull; a frame result completes
that unit. Cancellation/refusal propagates as a typed error and unwinds the submission before any
offer. Resource charges include simultaneous guest and host copies as applicable. Host handles
format conversion for the fixed codec profile, finishes encoding, and creates the native Keep offer.

```text
entry("Bars", job = direct_media, handler = run)

fn run(job):
    return job.return_media(Clip::Rec709Rgb8Hd30(frames = 300), frame)
end

fn frame(request, writer):
    request.check_cancelled()?
    return writer.fill_rows(|y| rgb(235, 16, 16) if y < 540 else rgb(16, 32, 235))
end
```

Counts: one declaration line, three wrapper lines, four producer lines including its signature and
terminator, one call to submit the media output, five workflow concepts (Job outcome, signal/shape,
clock/range, bounded producer, typed failure). This sketch produces a two-band image per frame.
The clip is 300/30 = 10 s (arithmetic). One full producer frame is 6,220,800 B (arithmetic).
SDK/kit owns binding validation, bounded pulls and error mapping. No claim of compiled syntax or measured cost.

## Screen and evidence credit

Loaded 300 unique committed IDs (100 per prefix) as a set. Each crosswalk has 200 data rows.
Join only exact committed IDs; target IDs use the separate T- namespace (counts above).

- r2 shortlist: 11 IDs / 18 physical rows (counts).
  Per-ID rows: AE013=1, AE015=1, AE045=1, PC002=2, PC007=2, PC097=2, PC098=2, PC109=2, PR098=1, PR099=2, PR100=2.
- offline candidate subset: 5 IDs / 9 physical rows (counts).
  Per-ID rows: PC097=2, PC098=2, PR098=1, PR099=2, PR100=2.
- borderline exclusions: 5 IDs / 8 physical rows (counts).
  Per-ID rows: AE044=1, PC001=2, PC009=2, PC039=1, PR055=2.

**Replace r2 lines 218–236.** Keep the above r2 list as a named shortlist of candidate motivations,
without a completeness claim. Award D43 coverage only for a case whose committed check requires
adoption of independently retained generated media and whose whole check passes. A generated sample
used by live render remains a producer/Result check. A changed-size reconstruction stays in model
or native-edit scope unless the check asks for independent authored media custody. Optional later
bakes, ordinary exports, native snapshot delivery and already-authored imports earn zero D43 credit.

| Disposition | Case check and scope |
|---|---|
| Offline proposals | PR098–PR100 may use a future independent offline clip hand-off; the first proof supplies only a bin item. It does not prove original restyling, sketch input, timing-aligned placement or enhancement. PC097/PC098 may offer a future offline inpaint hand-off to a compatible raster layer; outpaint and canvas edits wait. Each substitute needs a qualified local producer and its own success fixture. |
| Service refusal | Keep original denial checks for PR098–PR100 and PC097/PC098, including loopback. Preserve unchanged document/output and assert no transfer. Refusal success never advances the offline proposal. |
| Model and dependent results | AE013 and AE015 test matte/depth feeding render; AE045 checks reconstruction and model admission. PC002 checks changed extent/tiles and missing weights, PC007 independent editable components, PC109 float reconstruction and add-back. These remain r2 shortlist motivations. Each has work beyond the fixed direct profile, receiving zero D43 credit. |
| Borderline exclusions | AE044 checks local provenance and requested dimensions; PC001 checks enlarged undoable reconstruction or named refusal. Both can succeed through model output and native edit without a separately retained generated-media contract. PC009 checks print pages and seams; PC039 checks model resize and cancellation; PR055 compares recurrent matte across seek. Keep all five in their owning model, print, resize or live Result tracks. |

Full credit is zero IDs / zero rows (counts). Retain the r2 optional-bake and non-generation exclusions.
Crosswalk and SDK owners should rerun classification against the committed checks before awarding coverage.
L-017 service denial, L-018 qualified local model, L-019 generated native save/reopen/relink and
L-050 coverage stay open or blocked per their register. See plugins-home/docs/system/plan/design/LIMITS.md:76–78
and :117 at the assigned snapshot.

## Replay
Use PK-GEN-R M4 order and inputs. Outcomes are consequences of the amended design.

| Review attempt | Replay and oracle | Outcome |
|---|---|---|
| 1. Warm exact-pin revocation | Finish red from A, revoke A, install blue B. Direct Keep on A refuses from both warm and evicted caches, with no edit or custody transfer. Sealed Keep and Rasterize are unavailable in this proof; any future enablement must also pass both branches under D47. A fresh authorized direct Keep is the positive control. | **Refused** |
| 2. Cancel after definite rename | Sync one FC frame and rename, let Cancel win before commit write, then crash and reopen twice. Recover T's abort and remove only its directory. The separate user file and the original project/history survive. In the reverse order durable Keep gives one item and one Undo step. | **Same** |
| 3. Journal sync error and same-intent retry | After EC prep, inject uncertain decision sync for T and repeat Keep against the old active snapshot. The gate refuses a new operation U and reports T pending. Retry before recovery and reopen twice. Verified marker restores a single stable item and Undo step; sealed absence leaves original state, zero published items and confirmed reclaim. An unreadable record stays fenced and charged. Persistence survives a reload after either resolution. | **Same** for both settled branches; pending while unresolved |
| 4. Source change versus ordinary playback | Adopt A from S while authorized. Change S or its interval. Ordinary A reopens with the original frame; current-result request over the changed range fails proof. A digest-only validity check would wrongly deliver a matte. | **Refused** for current use |
| 5. Cross-document history and loss | Keep A, Save As with a sibling lease, Undo in the original, prune unrelated history, then request managed deletion. Feature is unavailable and the sibling still plays. Remove A out of band and redo: same IDs and placements offline. Altered same-name bytes cannot satisfy verified relink; exact bytes restore it. | **Same** |
| 6. Collect visible before durable publication | Attempt Collect with the proposed copy-and-rename sequence. Launch refuses before staging, so neither visible-package branch is reachable. Cancel cannot change the originals, which remain playable. A future Collect must inject parent-sync error after rename, with surviving and absent destination branches. It owes receipt-bound reconciliation, no guessed success/cancel, and confirmed cleanup on absence. | **Refused**, feature deferred |
| 7. Last admitted reservation | Free 10 GiB, floor 8 GiB, two requests for 1.5 GiB each. The second would leave 7 GiB (arithmetic), so it cannot grow. Do not subtract first allocation twice. Failed unlink retains its charge; repeat with metadata/commit reservation required before entering the fence. | **Refused** for second growth |
| 8. RGBA8 into grayscale PC | Offer red, green and translucent source samples to a grayscale document with a different hidden layer. Refuse before edit; selection, hidden layer, history and native pixels match pre-offer state. Repeat against compatible native surface and compare committed exact source samples through reopen and Undo/Redo. A paste-conversion baseline fails. | **Refused** for grayscale |

Counts: eight scenarios, three same and five refused after settled outcomes, zero wrong readings in
this walk. The Collect row proves scope exclusion on paper; it says nothing about filesystem durability.
Replaces r2 fixtures A, C, E, G, H and K with the corresponding narrowed or strengthened checks.
B, D, F, I, J and L retain their relevant controls. In J keep the source-change/current-Result control;
regeneration and swap parts wait with their features.

## Vote sheet

| Decision | Choose | Alternative | Installed-editor check still owed |
|---|---|---|---|
| Adoption | Reuse the exact-pin D47 terminal for direct Keep first. | Qualify choice and cache-to-authored conversion in the same release. | Warm/miss revocation and pin swap; authorized native playback after uninstall. |
| Durable edit and retry | Resolve one T under a per-document recovery gate with edit and custody bound in the decision. | A generic journal with the same guarantees and wider editor integration. | Ambiguous sync, repeat Keep, racing Cancel/revoke and two restarts; one Undo or definite abort and reclaim. |
| Fixed route profiles | One reviewed clip profile in EC and FC, exact compatible PC still, conditional WAV, one submit call. | Widen signal and target modes in the first proof. | Native reference timing/color, alpha/sample accuracy, float impulse and independent peak resource checks. |
| Storage and portability | Project-adjacent clips and embedded PC still; preserve leases and exact Relink; defer Collect and managed deletion. | Qualify override roots, atomic Collect and closed-custody deletion at launch. | Normal and recovery modes, intact-tree move, absent originals, shared Save As, Undo and relink, reservation and cleanup failure. |
| Coverage | Zero full; retain original service denials and list offline hand-offs as proposed. | Expand the shortlist in a separate case audit. | Independent producer and native hand-off, full per-case checks and unchanged document on service refusal. |
