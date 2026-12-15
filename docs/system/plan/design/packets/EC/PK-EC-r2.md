# PK-EC-r2 · D06 r4 · EffectCraft publication and refusal delta

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-EC-r2, file written 08:58 UTC, sha256 of the
> original `53821e381bd706f3…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 08:59 done PK-EC-r2 · w5/PK-EC-r2/PK-EC-r2-final.md · 53821e381bd706f3 · D06 r4 delta: all 3
> PK-EC changes closed on paper; exit table covers 96 routes once; staging before create, one atomic publication per
> queue item under revocation guard; replay 6 refused, 2 same, 0 wrong; XAE case-block lookup (7/17/76). Leads decide:
> public S1 (owner); XAE owner merges lookup. **Delivered, not accepted.** Votes are in the V records; findings in the
> [register](../../LIMITS.md).

15 December 2026 · PK-EC-r2 · Astra 6.3 Medium · Mac · design · plugins-effectcraft 212e73e0a0af,
plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb
source reading and arithmetic only; nothing built or run.
Input SHA-256 prefixes follow. Dates, IDs, pins and lines identify evidence. Fixture values are counts unless marked.

- pk/PACKETS.md 0407f4e1315b6408
- w5/D06r3/D06-effectcraft-r3.md 76855fdef7616c84
- w5/PK-EC/PK-EC-final.md 00e09fa71f5614bf
- w5/PK-EC/PK-EC-m1-citations.md 0e3f322c303b0822
- w5/PK-EC/PK-EC-m2-numbers.md e520ea263a8808d5
- w5/PK-EC/PK-EC-m3-replay.md 472a870818e61a22
- w5/PK-EC/PK-EC-m4-breaks.md d251de4d51c8a356
- w5/PK-EC/PK-EC-m5-simplicity.md ff48c12bc5e74c05
- w5/XAE/XAE.tsv 4aa570a4723f70d5
- cur/cases.tsv 2b9705b1b5a2dbde
- cur/SINK1.tsv 0beb0cc3c2e1fa00
- cur/R06b-d06r2-recheck.md 6299db0cd61a86f7
- cur/R47-output-routes-review.md d620a85654610ed5
- cur/D47-output-routes.md a597d5d082a77899

## Closed 1 · replace §3 exit column, §6 publication and §10 G, N5

Proposal for D04 r2. Apply to D06 r3. Unchanged sections and stricter holds survive. No route gains permission.
G is the entire table below at S1 before private admission. S numbers join EffectCraft rows in SINK1 by data order.
Each grouped row supplies the Exit column for every listed ID. Entries are proposed last checks or earlier denials.
Keep the original route names and failure policies except where narrowed below. Unknown exits stay shut.
The pin's plugins-effectcraft/crates/engine/src/output_guard.rs:906 covers only some writers.

Observed at plugins-effectcraft/crates/export/src/out.rs:19-29,55-60, create truncates and writes reach that file.
At plugins-effectcraft/crates/export/src/out.rs:38-49 file finish flushes. Memory finish calls a sink.
At plugins-effectcraft/crates/export/src/lib.rs:397-401 a sequence finishes each frame separately.
At plugins-effectcraft/crates/engine/src/render_queue.rs:490-497 caches cross modules and export awaits.
Keep D47 lines 92–95. Update its EC row at D47-output-routes.md:126 for S23–27 and S68.
Include mux S69 in the same item.

N5 creates exclusively in private sibling staging on the destination volume before any target open.
Every encoder and sidecar must use it. Flush, close and verify the complete expected member list and bytes.
Member finish seals private bytes only. For a single file the owning finish publishes by atomic replacement.
For a set the item owner switches a single directory atomically after all finishes. Never rename members in turn.
Refuse before rendering if old readers, target layout or filesystem cannot support that switch. No split or resume.
A cancelled, failed or revoked item drops staging, reports its cause and leaves old destinations intact.
Account for old plus staged bytes and cleanup after crash. No crash durability claim beyond verified platform support.

Reuse §6 external authority generation as one host revocation epoch. Capture its value with the admitted snapshot.
Never refresh it on retry, worker return or cache hit. Revocation advances it even if the same grant is restored.
Every enabled exit below compares that value with current authority under the same host guard that orders revocation.
Also require current pins, placement, rendition, ordered parents, scope and successful outcome for the intended use.
Prepare expensive work outside. Hold the guard from final comparison through the irreversible operation.
No await or intervening callback. If ordering cannot be guaranteed, refuse. A queued handoff checks both enqueue
and final drain. A revoke ordered after successful delivery cannot recall it. A live edit alone leaves frozen export
valid. New live adoption checks the current document under its writer guard. Failure discards derived state.
Only still-authorized labelled historical display survives ordinary staleness. Clear numerical displays on mismatch.
Recovery and failure status carry no derived result. Check their own document or job identity without needing guest
permission. Native source-only operations require independent proof. Keep guest audio withheld.

| S | Exit or mandatory stop before it |
|---|---|
|1,3,4,7,87,94|Check texture installation and each presentation, including stand-in, thumbnail and historical snapshot. No capture from stale surfaces.|
|2,35,91|Stop before GPU submit, overlay draw or second-window present respectively.|
|5|Check numerical result return and display. Clear on failure.|
|6,8,92|Check fresh snapshot insertion, RAM hit return and RAM frame insertion respectively.|
|9,10,11,37,38,46,47,82,83|Close affected disk insert, packed get/put, idle persist, re-key, layer put/get and half get/put before access.|
|12,44,45,62,63,64,74,85,88,95,96|Web Missing at open. No dispatch, worker message, disk access, download, audio callback or sink call. Reject late replies. Disable affected custom sinks everywhere.|
|13|Check memo insertion, read and expression return before consuming sample. Propagate B through caller.|
|14,15,16,17,36,54,86|Stop before analysis start, memo reuse, result return and edit commit including fill and solved camera.|
|18,19,23,25,26,27,68,69|Check queue insertion where applicable and N5 single target replacement or item switch. Mux stays private.|
|20|Stop before clipboard enqueue until platform drain can recheck too.|
|21,24,28,53,90|Stop before proxy create, GPU submit, skip filter, preview export or overflow placement.|
|22,61,84|Stop before proxy assignment, replacement or import under live writer.|
|29,30,31,33,34,55,56,57,70,71,78|Refuse before first file or sidecar creation including poster, intermediate PNG, script and collection. No loss override.|
|32,39,75,79,80,81|Stop before template, proxy, recent or foreign pixels enter cache, decode reuse or composition import.|
|40,41,42,43,49,50,51,52,59,60,89|Deny affected control, CLI and MCP jobs before capture, reply enqueue or file create. Drop late replies.|
|48|Check each shared cache insert and module lookup before return.|
|58,93|Classify at child open before rendering status or queue start. Emit only a named failure at status write for denied input.|
|65,66,67|Independent native audio only. Check source and rate at conform put/get. No affected playback or scrub buffer reaches device fill.|
|72,73|No kit transfer to helper or peer reply.|
|76,77|Check captured revision and floor at verified recovery replacement before pruning, then at recovered document adoption. Editable state only.|

Correct §3 anchors. S9 is desktop disk insert at plugins-effectcraft/crates/ui-egui/src/frames.rs:2195.
S92 goes through plugins-effectcraft/crates/ui-egui/src/frames.rs:2222 to RAM insertion at :2252.
S15 reads at plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:41 and analyses at :54.
S28 filters at plugins-effectcraft/crates/export/src/lib.rs:388. S90 retains the overflow branch at
plugins-effectcraft/crates/export/src/pipeline.rs:1036. S58 opens at
plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:57-74. Move the early rendering status at :59
after classification. S93 writes at :53. S20 enqueues at plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:12.
S76 writes then prunes at plugins-effectcraft/crates/engine/src/settings/autosave.rs:183-185.
§8 parse failure is plugins-effectcraft/crates/engine/src/cmd/file.rs:65-66.

P0 must probe each S cold and warm. Use a uniquely marked valid result then inject missing placement, failed slot,
changed pin, stale parents, cancellation and revoke between prepare and exit separately. Assert actual recipient,
bytes, history, status and cache. Closed routes must never reach their listed operation even with good pixels.
A stale callback must fail after revoke and regrant. No release credit until exercised. R47 shared enforcement
and installed platform checks remain separate holds.

## Closed 2 · replace §4 depth fixture and §5 finish, narrow §3, remove §14

Release one web treats kit placements as Missing before dispatch. Retain all 11 web IDs (count) for negative tests.
No fallback rendering of an affected stack. No guest playback or bounce. Keep the desktop CPU proof first.

In the 30-placement chain count L1 as depth 1. A separate chain ending at L8 succeeds with a known green swatch.
Entering L9 fails with PeerDepthExceeded at L9, before evaluation. Propagate to L1 and publish nothing.
Only an explicitly optional unbound peer returns None. Test nested re-entry against the same budget.
The current Option at plugins-effectcraft/crates/render/src/fx_host.rs:60-75 cannot distinguish that failure.

The host quantises after each CPU effect at 8 and 16 bpc under the existing rule at
plugins-effectcraft/crates/render/src/pipeline.rs:966 and plugins-effectcraft/crates/raster/src/lib.rs:34-54.
Remove author override and any count requirement on calls to the rounding function. Compare intermediate pixels.
32 bpc stays unquantised. Keep signal admission, wide return and partial coverage holds. Delete the optional finish
decision from P3. No extra author lines or permissions. No GPU credit.

Delete D06 r3:414-430 from the chapter. Transfer its eight conditional entries (count) to the leads' D04 r3 vote
record only. They concern lifecycle, viewer/audio tickets, peers, inspection, digests, conflicts, jobs and intake.
The separate transfer copy is PK-EC-r2-vote-transfer.md. D04 r2 continues to govern.

## Closed 3 · replace §10 H, §11 and §12 counts

H means visible behaviour change. EC owns these seven P0 release notes and no-plugin regressions (count).
Keep r3 positive fixtures. Run each negative beside its valid control before S1, even with the plugin registry empty.

|Patch and observed source anchor|Release note|No-plugin control and fault → required result|
|---|---|---|
|N1 plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:57|Unsupported layered exports can fail.|Normal over contrasting plate matches evaluated opacity. Multiply must leave old PSD intact.|
|N2 plugins-effectcraft/crates/engine/src/settings/autosave.rs:182|Recovery moves to isolated slots.|Recover own valid edit after crash. Equal-stem foreign slot survives reduced retention and failed serialization byte-identical.|
|N3 plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:495|Stale solves stop driving cameras.|Fresh solve updates owned lanes. Change source then reuse old solve. Reject and preserve user-edited zoom.|
|N4 plugins-effectcraft/crates/engine/src/render_queue.rs:945-962|A completed render can remain unattached.|Unchanged target attaches. Edit target after capture. Keep delivered file but reject both proxy and replacement, preserving live edit.|
|N5 plugins-effectcraft/crates/export/src/out.rs:19-60|Replacement needs staging space. Failed renders leave existing files.|Successful rerender replaces seeded file. Inject short write or failed flush. Report failure and retain old bytes, no partial success.|
|A plugins-effectcraft/crates/media/src/craft_source.rs:2512|Strict reads can refuse missing timestamps.|Known 75 ms frame answers 79 ms request. Remove PTS. Refuse invented zero or nominal substitute.|
|B plugins-effectcraft/crates/effects/src/plugin.rs:707 and plugins-effectcraft/crates/expr/src/sample.rs:125-128|Native render and analysis failures can surface as errors.|Valid transparent sample stays zero. Fail a required native analysis frame. Reject derived edit and memo. Preserve legitimate non-AV zero.|

B distinguishes actual failure from a valid empty sample before collapsing to Option. A failed reached kit stack
including a nested comp must carry an error through sampleImage, expression evaluation and consuming layer.
Mark Failed even if the expression supplies a default. Suppress sample memo, dependent cache, history and delivery.
If failure cannot be distinguished, close affected sampling. No changes to genuine outside-layer transparency.

Replace both grade columns with a single ID lookup. The private replacement PK-EC-r2-XAE.tsv retains first-seen
order. Use XAE.tsv:102-201 for every case ID because those tasks match cases.tsv. Keep rank-only targets from
XAE.tsv:2-101. Keep ranked variants as extra tests in the source, outside case credit. This is a proposed local
correction. XAE owner must merge the lookup before shared totals change.

|ID|Only case grade and gate|Separate ranked challenge with no grade here|
|---|---|---|
|AE029|R P3 qualified HDR impulse and bundled dirt|Peer stage still needs P4.|
|AE035|N U2/P7 local skin selection and apply|Tracked head turn remains open.|
|AE048|R P3 seeded ripple|Tracked matte remains open.|
|AE077|N P7 scoped action with native panel support|Arbitrary unclassified commands remain denied.|
|AE094|G missing local editable interchange|Network upload remains excluded.|

Counts from sets. 300 unique case IDs include 100 AE. The two XAE lists share 42 IDs with five grade conflicts.
Arithmetic 100 + 100 − 42 = 158 unique rows including 58 rank-only targets. Filter the corrected lookup to the AE
set before counting. R routed 7, N native change 17, G 67 missing + 8 excluded + 1 unknown = 76. Total 100.
These are proposed routes under qualified inputs. No implementation credit. Drop the separate ranked grade column.

## Replay of PK-EC M4 against r4

Inferred outcomes for proposed rules. Counts of fixtures by outcome are six refused, two same and zero wrong.
Same means the intended native result survives. Record the first point a faulty implementation would diverge.

|Attempt|Input and order|Required observable result|Wrong implementation rejected|
|---|---|---|---|
|B1 refused|Seed yesterday's movie. Start admitted C, stream privately and revoke at frame 40.|Old bytes survive even during encoding. Drop staging and report revoked.|Opening the final path and checking only finish loses the old file immediately.|
|B2 refused|Open affected web PNG queue. Attempt first sink callback then revoke at frame 12.|Missing before dispatch. Zero downloads, including frames 1–11. Ignore delayed return.|Checking per-frame finish leaks the prefix.|
|B3 same|At opaque 8 bpc return red 0.5. Attempt opt-out. Next step doubles the distance above 0.5.|No override exists. Arithmetic first step round(127.5) = 128, next step sees 128/255 and rounds to code 1. At 16 bpc half is 16384/32768. Float stays 0.5 before step two.|Final-only rounding sees 0.5 in step two and outputs zero at 8 bpc.|
|B4 refused|Bind L1 through L30. First verify L8 terminal green. Extend to L9.|PeerDepthExceeded names L9. No frame or cached partial. Optional unbound control alone gives None.|Returning None at the cap falsely looks like an absent optional input.|
|B5 refused|Warm successful text sample. Change reached C so it traps. Evaluate post-stack sampleImage again.|No old memo hit. Consuming text layer Failed. No black result, derived insertion or delivery.|Treating failed render as valid transparent black passes an ordinary blank-layer test.|
|B6 refused|Watch opens project containing C with inherited services. Observe status and queue.|Only named failure status, no rendering status, queue item or output.|Guarding only file writes misses the child queue.|
|B7 same|Crash S2 after nested v3 save. Start S0 with matching stem, rotate and exit. Reopen S2.|S0 neither discovers nor prunes v3. Compare v3 bytes and recover in S2. S0 requires its older copy.|Sharing a flat slot allows old retention to remove recovery.|
|B8 refused|Seed movie and sequence under one switchable root. Finish last encode. Before switch advance epoch and restore grant.|At the switch the captured epoch differs. Report revoked. Both old targets byte-identical. Without revoke one switch exposes both. Separate roots refuse before encode.|Dequeue-only or grant-only checks pass. Per-file rename can expose a mixed set.|

B2 memory transfer is plugins-effectcraft/crates/export/src/out.rs:45-49. B7 uses the flat matcher at
plugins-effectcraft/crates/engine/src/settings/autosave.rs:100-102,135-137. B8 requires a supported atomic root.
Also pause after the final compare. A concurrent revoke must serialize before the compare or after the switch.
An unlocked compare followed by rename fails this ordering test.

## Disposition for integration

PK-EC requirements 1–3 closed in proposed text and fixtures. R06b:440-447 first and third now have exit ownership
and refusal tests. GPU remains blocked. Second keeps §7 classifier and §8 floor, profile matrix and rollback.
Owner still decides public S1. No change to settled §§0–2, 7, 9 or 13. CPU first. No shared contract approval.
EC adapter owns G and N5. D47 owner aligns the atlas. Leads own the conditional vote transfer and XAE integration.
The narrower release removes browser execution, the integer override and affected clipboard until drain is proven.
No new guest capability, command or author-facing type. No network or distribution. Unknown native exits stay closed.
The list is a design obligation. Exhaustive reach, trusted enforcement, platform replacement semantics, timing,
staging headroom, real media regressions and installed recovery remain unverified.

## Vote sheet

|Decision|Chosen|Alternative|Installed-editor check|
|---|---|---|---|
|G and revocation|One existing epoch ordered with every enabled exit|Check only at dequeue|Inject revoke on every return and measure delay.|
|N5|Private create and one atomic publish per item|Per-member finish|Verify replacement support, disk peak and old bytes under fault.|
|Clipboard|Close affected copies pending drain proof|Permit on enqueue|Trace actual platform recipient.|
|Web|Missing throughout release one|Qualify each route|Check stale worker replies and download list.|
|Integer signal|Host finish each integer step|Author override|Check intermediate codes across depths.|
|Peer depth|Named refusal on ninth placement|Empty optional input|Check nested error propagation.|
|B|Fail reached sample and layer|Synthetic black|Check memo and expression fallback behaviour.|
|H|Seven visible changes with regression notes|Treat as internal only|Measure no-plugin fallout on real projects.|
|Coverage|Canonical case lookup|Grade expanded ranked variants as cases|Runs test routes. Grading scope is a lead decision.|
|Contract|D04 r2 only, separate vote transfer|Conditional chapter|No run decides contract adoption.|
|Public S1|Owner hold|Authorize cutover now|Check healthy legacy projects and rollback before decision.|
