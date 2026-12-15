# D19 r4 · Placement record, delta on revision 3

> **Integrator note (Fable, 15 December 2026).** Task D19 r4 (Astra co-lead seat), file written 08:27 UTC. Revision 4,
> a delta on [revision 3](D19-placement-record-r3.md) after [R19d](R19d-d19r3-recheck.md). Reviewed in
> [R19e](R19e-d19r4-recheck.md): hold the vote on native lanes plus a small stub; sections 3 and 5 block. **Delivered,
> not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D19r4 · EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · craft-libs 51a9d4eea55d.
Astra Medium design draft; source reading and arithmetic only; unreviewed

All quantities are counts, including factors and results in arithmetic. Dates, pins, versions, types, commands,
sections, rows, fixtures and source lines are labels. Changes below are proposals. Unchanged r3 rules stand.

## §§3–4 · Writable lineage and forks

Root.namespace identifies a writable lineage, and only the same live admission continues it across Save,
autosave, history and additional views sharing its single writer and reservation service.
Every independent writable open, even an ordinary reopen, path move, file-manager duplicate, backup restore,
crash recovery or second machine, forks into a fresh random namespace and incarnation before editing.
Save As writes a fork and switches admission only on confirmed success, while Save a Copy leaves the writer alone.
Paste, import and materialized foreign nests reserve fresh destination IDs and remap the captured closure,
while linked nests retain isolated read-only roots qualified by instance path.
Relink replaces the source capture, invalidates proof and requires explicit peer rebinding across captures.
Refuse branch merge, raw union and replacement by matching IDs even when namespaces match or numbers differ.

**Fork procedure.** A byte copy itself changes nothing. Read-only captures issue nothing. Validate the raw
source before map insertion, reconcile surviving marks and floors, then keep local numbers on whole-root fork,
rewrite local namespace references including D46 paths, rebuild manifests and check the resulting closure.
Keep external roots separate. Revalidate evidence after rewriting. Refuse unknown rewrites or incomplete
required pages. No opening write or new undo step. Persist the fork on next save or recovery capture.
Rebase retained internal history through the same mapping on Save As. Retire old tickets and leave queues
pinned to old captures. Never infer a live peer across reopen from the old namespace alone.

Require exclusive destination ownership and expected durable head for write-through, including ordinary reopen.
If exclusive replacement cannot be established, require a fresh disjoint destination or stay read-only.
Recovery opens as an untitled fork before baseline creation, including
plugins-photocraft/crates/ui-egui/src/prefs/prefs_ui/startup.rs:183.
Bind PendingWrite to kind, source admission, checked capture, destination lineage, previous head, slot and epoch.
Serialize switch with close, Save As and rotation. A stale completion cannot clear dirty, rotate or adopt a head.
Only a confirmed current Save As switches. On ambiguity preserve both generations and block further writes.

**Why unique.** Base case checks distinct definitions per kind before deduplication. A move consumes its source.
Each added survivor gets a distinct reservation outside all retained marks. Key each import map by source
capture, scoped definition and target copy, even on a namespace collision. Rewrite incoming and outgoing edges
before lookup. Shared definitions add paths only. History replaces a whole checked set without rewinding marks.
Serialized expected-head publication therefore preserves uniqueness by induction without global random uniqueness.

| Editor | Native allocator today | Revision today |
|---|---|---|
| EC | Project.next_id at plugins-effectcraft/crates/project/src/lib.rs:64, issued at plugins-effectcraft/crates/project/src/item.rs:221 | Session.revision at plugins-effectcraft/crates/engine/src/lib.rs:109 advances on bump even when returning to saved identity at plugins-effectcraft/crates/engine/src/session/edit.rs:117. |
| FC | Project.next_id at plugins-filmcraft/crates/project/src/lib.rs:106, local issuance at plugins-filmcraft/crates/engine/src/lib.rs:1513 | Session.revision beside project_instance at plugins-filmcraft/crates/engine/src/lib.rs:627 advances on project change, render_revision subtracts display-only changes at plugins-filmcraft/crates/engine/src/lib.rs:1661. |
| PC | Shared process allocator at plugins-photocraft/crates/doc/src/lib.rs:57 also supplies DocId at plugins-photocraft/crates/doc/src/lib.rs:91 | DocState.revision at plugins-photocraft/crates/engine-core/src/doc_state.rs:37 advances on edit at plugins-photocraft/crates/engine-core/src/session/execute.rs:445 and even selection-only history at plugins-photocraft/crates/engine-core/src/session/history.rs:45. |

## §§3, 5 · Checked revision

Use (admission incarnation, strictly increasing serial outside history) for a frozen document input.
It binds native content, placements, expanded dependency graph, joined Root heads, members and input generations.
Use that same identity for the placement snapshot, D44 Change base and D40 evaluation revision.
Issue fresh serials on admission, changed candidates, undo, redo, replacement, Result-only changes and external
input invalidation, even on return to identical bytes. Burn abandoned serials. Refuse exhaustion.
A no-op or failed Change leaves the visible head unchanged. View-only changes need separate D44 witnesses.
The serial is live context, excluded from D40 semantic equality. Durable Result revision IDs stay independent.

**Proposed native boundary.** Only the validator can construct CheckedRevision. It owns the frozen inputs.
Editors accept a checked base and return private drafts. A draft cannot construct a renderer, dispatch a job,
read or write evaluation caches, refresh, save or publish. No independent token beside an arbitrary project.

- Settle reservations, removals, lanes, masks, owners and paths privately. Validate r3 §3, then D46's expanded
  stage graph, including native dependencies, time edges and nested instances. Reject self-peers and cycles.
  Retain a boundary target only by exact authorized occurrence. Otherwise refuse or explicitly leave broken
  and block output. Only deliberate optional Unbound denotes absence. No grant comes from a saved binding.
- Freeze before the first derived read. Compute sync or refresh into separate private output. A write to
  graph, lanes, joined heads or consumed surfaces creates a new candidate. Check again before a dependent
  read and after the last mutation. Independent outputs may share their checked input and settle together.
  Bind derived evidence to the actual parent inputs. Rebuild D40 equality against the final graph before use.
- Pass the checked view through render, nested calls, worker submission, cache lookup/insertion and hand-off.
  Validate route, path, demand, actual backing, pin, current permissions and cancellation at each use.
  Keep candidate cache entries, events, jobs and history private until publication. Queues read only their
  pinned checked view under current rights. They cannot publish a live edit against a retired base.
- Under the writer guard compare the full base, D44 witnesses, authority generations, expected Result heads,
  ticket and destination again. Publish checked final content, head set and authorized effects atomically.
  Reject stale bases even after unrelated edits. Discard the entire candidate on failure, including cache writes.

| Editor | Required insertion points |
|---|---|
| EC | Check after edit closure before global light and Essential sync at plugins-effectcraft/crates/engine/src/session/edit.rs:61. Reserve sync UIDs before use at plugins-effectcraft/crates/project/src/essential.rs:660, recheck replacements at plugins-effectcraft/crates/project/src/essential.rs:689 before invalidation. Guard history and swap before plugins-effectcraft/crates/engine/src/session/edit.rs:93. Require the view at plugins-effectcraft/crates/engine/src/session/render.rs:15 and queue capture at plugins-effectcraft/crates/engine/src/render_queue.rs:756. |
| FC | Extend the local sequence check at plugins-filmcraft/crates/engine/src/lib.rs:1521 to the final project after transition cleanup before swaps at plugins-filmcraft/crates/engine/src/lib.rs:1331 and plugins-filmcraft/crates/engine/src/lib.rs:1364. Gate restore before plugins-filmcraft/crates/engine/src/lib.rs:1562, program at plugins-filmcraft/crates/engine/src/lib.rs:1756, export at plugins-filmcraft/crates/export/src/pipeline.rs:320 and nested recursion at plugins-filmcraft/crates/render/src/lib.rs:785 and plugins-filmcraft/crates/render/src/lib.rs:793. |
| PC | Inside the edit closure detach and settle both stacks before plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:357 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:372. Split refresh writeback at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:719. Gate mask refresh at plugins-photocraft/crates/engine-core/src/session/execute.rs:364 and swap at plugins-photocraft/crates/engine-core/src/session/execute.rs:371. Require checked input at plugins-photocraft/crates/compose/src/render.rs:28 including child and scratch calls. |

Publication serials must exceed the current head. A competing head change discards the draft even if its
serial is higher. Keep allocation marks separate so a burned reservation cannot invalidate its own ticket.

**Result join.** Stage new immutable pages, verify support and members, replace only the expected table head
and freeze the joined candidate. A successful Result-only publication advances the document head and dirty
state without an authored undo step. A competing Change now conflicts. Restore authored slots against their
retained head references, verify owner, generation, support, pages and current use rights before lending.
Preserve unavailable bindings visibly, including on revoke. Keep pages pinned through all r3 retention roots,
including staged readers. Release losing drafts only after their readers drain. Never resurrect a grant.

**Draft alignment.** D44 §One ticket must include Result-only and invalidation changes in “content”.
D38 §The expert path's touched-object check alone is weaker. Use D44's whole-base conflict rule.
D40 §One equality still requires independent semantic proof and live guards. A checked graph proves neither.
D46 §One saved binding requires namespace, instance path and output stop beyond r3's short Target notation.
Extend typed addresses before codec freeze. Keep the service editor-owned per D38 §2 and A8-3 §Exact replacement.

**Cost model, counts only.** Assume 5,000 placements, no records or edges, fixed-size valid lanes,
one visit and one expected constant-time hash insertion each, 8,192 slots with 8 key bytes and 1 control byte.
Per freeze count 5,000 visits and 5,000 inserts, 8,192 × (8 + 1) = 73,728 scratch bytes excluding padding.
A derived mutation requiring 2 freezes costs 10,000 visits and 10,000 inserts with reusable scratch.
At 60 frames per second and 5,000 calls per frame count 300,000 constant-time revision comparisons per second,
zero repeated scans for unchanged input. Separate costs include owner traversal, edges, lanes, proof, pages
and authorization. Count another 1,000 inserts and 1,000 owner lookups for 1,000 records with one owner each.
No timing inference. Measure elapsed time, peak memory and scans per changed candidate on each installed path.

## §2 · Timed transfer

FC selective Paste Attributes keys each choice by immutable clipboard capture, source clip and placement,
replacing definition-string selection for Craft at plugins-filmcraft/crates/engine/src/clip_ops/edit_menu.rs:291.
Show stack position and label, preserve source order, reserve separately per destination. Reject stale or
ambiguous choices. F3 selects only the later of 2 same-pin effects with different keys, pastes twice and onto
3 linked targets, then edits the original. Assert copied values, fresh IDs and internal peer targets per copy.

Offer EC and FC scalar numeric lanes, held discrete values and point tracks as paired numeric lanes with
matching key times and interpolation, only where the native declaration supports them. PC remains static.
Refuse authored roto shape sequences, unsupported curves and missing companions at placement and transfer.
Native FC effect masks must map completely. Computed roto or point samples require a qualified Result profile.
No such schema is verified here. Time-bearing private State still refuses. False timeless declarations remain
a producer conformance risk.

| Paste or move, same editor unless stated | Native authored lanes | Computed track Result | Per-frame analysis cache |
|---|---|---|---|
| Same clock, origin and support | Keep | Keep on proven equality | Recompute |
| Same rate, shifted origin | Reproject A | Reproject P | Recompute |
| Different frame rate | Reproject A by elapsed seconds | Reproject P at destination samples | Recompute |
| Retimed clip, positive affine span | Reproject A | Reproject P or recompute exact-span solve | Recompute |
| Nonlinear speed or hold | Keep unchanged media-clock keys on move, refuse changed lane map | Reproject P for covered source points, recompute ordered solve | Recompute |
| Reversed playback | Keep unchanged media keys, reproject A for supported EC reversal, refuse other reversed lane maps | Reproject P for independent samples, recompute causal solve | Recompute |
| Nested occurrence | Reproject A through unique affine path, refuse ambiguous inverse | Reproject P through exact instance path | Recompute |
| Across editors, live transfer | Refuse | Refuse | Refuse |

**A.** Use D13a §TimeMap amended, exact rational elapsed time between named origins, then destination units.
Keep native owner coordinates on a move that changes only playback. For EC Paste Effects convert to comp,
subtract earliest key, add destination playhead and invert destination stretch. Check native truncation toward
zero at each scaling, retime ease and swap sides on reversal per
plugins-effectcraft/crates/engine/src/cmd/effect.rs:997 and plugins-effectcraft/crates/engine/src/cmd/effect.rs:1144.
For FC Paste Attributes use destination in plus media offset, scaled when requested by destination span over
positive source span, rounded nearest with ties away from zero, including mask keys at
plugins-filmcraft/crates/engine/src/clip_ops/common.rs:194. Refuse nonpositive scaled source spans.
Reject ambiguous paths, unsupported interpolation or tangents, overflow, collapsed keys and rounding outside
the declared native profile. No implicit frame snapping. Apply all applicable constraints together.

**P.** Keep producer samples in their clock. Map each destination demand forward along D13a edges exactly once,
including lookup side, holds, reversed limits and nested stage. Demand exact covered samples or declared
brackets with verified weights and no gaps. Rebuild D40 parent evidence and consumer projection separately.
Changed source, order-sensitive dependencies, changed exact span or failed equality require recomputation
from the declared restart point. Refuse required aligned transfer if projection is unsupported or a needed
solve cannot be supplied and checked atomically. Never resample an authored correction as generated data.
Recompute means drop local cache on transfer and rebuild on demand. No cache bytes travel.
F3 uses distinct source rows, midpoint keys, mask keys, a hold, reverse boundary, gap and repeated nest.
Compare each demanded row and weight independently. A correctly moved midpoint alone cannot pass.

## §§3–4, 9 · Added landings and fixtures

Every row requires the checked boundary above. Compare retained owners, exact ports and heads after reopen
and undo where applicable. Inject a missing required member before each landing and assert no publication.

| Native route and current seam | Rule | Fixture and distinguishing observation |
|---|---|---|
| EC New Project Loads Template at plugins-effectcraft/crates/engine/src/cmd/file.rs:15 and plugins-effectcraft/crates/engine/src/cmd/file.rs:23 | Frozen project template to untitled fork before replacement. Essential export at plugins-effectcraft/crates/engine/src/cmd/essential.rs:828 stays a frozen fragment for mapped import. | F2 open twice with a self-linked group. Edit one and verify isolation. Bad template leaves old project active. |
| EC Collect Files at plugins-effectcraft/crates/engine/src/cmd/file_more.rs:480 and plugins-effectcraft/crates/engine/src/cmd/file_more.rs:507 | Editable fork. Preflight closure and carrier before directory creation. Stage privately, rebase, verify actual copied media and proof, then publish together. | F2 change sequence middle after planning, fail a copy and try unsupported detached State. No partial collection. Clean run works with originals removed. |
| EC Save a Copy at plugins-effectcraft/crates/engine/src/cmd/file_more.rs:117 and XML at plugins-effectcraft/crates/engine/src/cmd/app_more.rs:163 | Editable forks in both encodings. | F7 reopen both, compare rewritten child paths and source dirty state. |
| FC Save a Copy at plugins-filmcraft/crates/engine/src/commands.rs:2108 | Editable fork only on a capable carrier. | F7 try folder-only page into flat copy. Refuse before write. |
| FC Simplify Sequence at plugins-filmcraft/crates/engine/src/sequence_extras.rs:493 | Map all survivors after pruning, recheck readers of removed peers. | F4 retain an effected clip and prune its matte. Reject required edge, never select adjacent track. |
| FC Make Subsequence at plugins-filmcraft/crates/engine/src/sequence_tools.rs:582 and plugins-filmcraft/crates/engine/src/sequence_tools.rs:626 | Fresh sliced clips and qualifying transitions, map endpoints and support. | F4 cut through a keyed clip beside a transition. Check both endpoints, unchanged source and clipped demand. |
| FC insert or overwrite as individual clips at plugins-filmcraft/crates/engine/src/sequence_tools.rs:683 and plugins-filmcraft/crates/engine/src/sequence_tools.rs:723 | Map shifted clips, tracks, links and transitions per insertion. Reserve additional overwrite survivors. | F4 insert twice then overwrite through an effected target. Compare each link, transition and split-side owner. |
| FC Save as Template at plugins-filmcraft/crates/engine/src/project_tools.rs:694 and New from Template at plugins-filmcraft/crates/engine/src/project_tools.rs:724 | Frozen self-contained capture, validate again before fork and install at plugins-filmcraft/crates/engine/src/project_tools.rs:732. | F4 open twice, change one source Result. Reject incomplete template at either end. |
| PC Save a Copy at plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:328 | Editable native fork. Flat output is delivery only. No overwrite of master. | F7 try master alias, then independent native copy. Confirm no live path switch. |
| PC Convert to Smart Object at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:315 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:367 | Map selected roots into a new child namespace, stage parent removals and resolve cross-boundary readers before child compose or encode at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/placing.rs:343. Commit parent and child together. | F5 single and grouped filters with internal peers and outside reader. Fail encode after compose. No child cache leak or parent removal. Preserve open-contents refusal. |
| PC already-open batch at plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:436 and plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:447 | Independent scratch fork before floating selection commit, action or render. Reauthorize. Native output forks, rendered output uses delivery checks. | F5 run with floating pixels, revoke mid-action, retry. No original changes or leaked scratch grants. |
| PC layer-tree Alt-copy at plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/moves.rs:919 | Remap subtree on copy, consume on reorder. | F5 Alt-copy clipped group across parents, then reorder. Check child filter IDs, clipping and parent paths after each. |
| PC artboard add-control duplicate at plugins-photocraft/crates/engine-core/src/cmd/artboard_cmds.rs:889 | Map board and descendants while retaining intentional shared contents. | F5 duplicate masked smart child with a sibling peer. Assert new board path and filter owner, shared contents and copied sibling target. |

F2 replay via script at plugins-effectcraft/crates/engine/src/cmd/file_more.rs:655.
F5 replay frame drop at plugins-photocraft/crates/ui-egui/src/panels/layer_transfer.rs:555,
plus tab and canvas transfer at plugins-photocraft/crates/ui-egui/src/panels/layer_transfer.rs:575
and recorded actions at plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938.
These dispatch existing landings. Require identical failure and cancellation behavior.

## §6 · Delivery

**Proposed PC command file.exportBakedPsd, “Export Baked PSD Copy”.** PC engine-core File commands own
preflight, checked compose and publication. PC IO owns encoding and read-back. Nearest native flatten path
is plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:349. Existing Rasterize at
plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085 does not qualify.
Keep ordinary editable PSD refusal, including bypassed entries. Require explicit confirmation of flattening,
a separate path and a supported lossless RGB profile with representable alpha and depth.

- From the checked capture demand full-canvas final pixels. Verify D40 for each contributing occurrence,
  actual source tile, nested input, Result, mask, transform, blend, authored bypass and output conversion.
  Rebuild stale work explicitly under exact pins and grants or refuse. No proxy, fallback or unproved cache.
- Create a clean native scratch document containing only the rendered raster and required canvas and color
  metadata. Encode privately as PSD with one raster layer and matching merged composite, no Smart Objects,
  filter descriptors, hidden originals, extra channels, private payloads or links. Preserve transparency.
- Independently decode both representations. Require exact expected samples after declared encoding,
  dimensions, depth, alpha, profile and allowlisted structure. Recheck base, rights and destination under
  the publication guard. Refusal leaves master, history and any existing output untouched. Show the failing
  layer, pin or conversion and remedy, for example “Sky / Blur is stale. Restore the pinned effect and
  render again. No PSD written.” Keep unavailable until read-back and publication qualify.

**EC layered EXR.** Gate comp.saveFrameAsExr at plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:229
on D40 for the composite and every isolated layer, including dependencies, color conversion and current rights.
Verify decoded named linear premultiplied RGBA planes against each checked render, with no editable placements,
or name the failed layer and decline the file without replacement.

**FC interchange.** Preflight file.exportEdl, file.exportFcp7Xml, file.exportFcpxml and file.exportOtio at
plugins-filmcraft/crates/engine/src/commands.rs:2059 through plugins-filmcraft/crates/engine/src/commands.rs:2077
for representable edit and dependency closure, refusing any included Craft placement even if bypassed.
Write only representable native edit references, verifying any referenced baked media under D40 through hand-off,
or name the clip and unsupported dependency and offer separate checked render without writing interchange.

**F7 delivery additions.** Use a nested masked filter giving distinct pixels from bypass, including transparency.
Compare PSD with independent full render and inspect layer inventory. Try warm stale cache, missing pin, denial,
revocation after encode, changed head, bad profile and mismatched composite. Check absent and sentinel paths.
Repeat with wrong EXR isolated plane despite correct composite and bypassed transition in each FC format.
Include successful native-only controls. No bake credit from ordinary editable refusal.
Require F7 refusal at G1. Enable positive bake only after F7 read-back and D20 delivery replay for every
offered dependency, including G2 for durable Results and G3 when consuming protected footage.

**F11 legacy control, row 23.** At plugins-craft-libs/crates/doc/src/pcraft.rs:174 full declaration wins.
Reduced is selected only if full is undeclared. Missing declared entry fails at
plugins-craft-libs/crates/doc/src/pcraft.rs:180. A damaged selected PNG fails decode without reduced retry.
Test distinct full and reduced pixels, absent declaration, missing member and corrupted pixels separately.
EC accepts reduced at plugins-effectcraft/crates/media/src/pcraft.rs:33, FC requires full at
plugins-filmcraft/crates/media/src/still/pcraft.rs:17. Keep r3 permanent protected omissions and F12 warm checks.

## §§8–9 · Review disposition and evidence

Row 17 now covers only the identifiable R19c §2 sample claims. For example, its row 7 is R19 D7,
the scoped-target rule in r3 §3, tested by F2 and F5. It is distinct from B9 correction 7 at row 49.

F6 fork test. Open byte twins on 2 machines with matching marks, allocate the same next numbers for both
kinds, then force equal namespaces in captured inputs. Refuse merge in both orders, including disjoint IDs.
Paste both into a third root and inspect each peer and record owner before and after reload. Relink to a twin
must break old binding. Repeat with older recovery plus surviving journal, checking floors and both maxima.
Race 2 views against one base, require one winner and burned reservations. Close and reopen a transfer target
during work at plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:555. Reject the old job
and delayed save completion despite identical path and DocId. Check Save As failure on either side of switch.

F5/F6 instrument every reader and publication. Inject duplicate IDs before sync, a cycle after Essential sync,
a stale nested export and an invalid stack before refresh. Require zero guest calls or cache accesses on invalid
inputs. Fail the second of 2 dependent refreshes after the first succeeds. Require no public cache, jobs,
events or history changes. F8 race Result-only install against Change, revoke on hit and undo with a missing
page. F9 retains sole historical pages. F10 checks schemas before P is offered. Record scan counts and timings.

| R19d item | Disposition | Body and deciding check |
|---|---|---|
| EC-1, EC-2, EC-3, FC-1, FC-2, PC-4 | Retain | Keep r3 closures and F2–F7, extend across admissions and explicit bake. |
| §1 native ownership | Retain | No owner change. |
| §2 timed data and partial row 6 | Amend | Occurrence picker, supported lanes, A and P, F3. |
| §3 continuity, views, crash, reopen, collision and merge | Amend | Writable lineage and F6, including forced collision independent of randomness. |
| §3 omitted landings and partial row 30 | Amend | Added route table and F2/F4/F5/F7, including conversion and batch before first read. |
| §3 staging, evaluation and cost | Amend | Checked native boundary, dependent refresh and F5/F6 counters. |
| §4 writer classification and pending recovery | Amend | Fork procedure, writer table and F6/F7. |
| §5 authoritative heads, restoration and timed support | Amend | Result join, P and F8–F10. |
| §6 PSD deadline and partial row 12 | Amend | PC File owner and F7 bake comparison, EXR and interchange controls. |
| §6 legacy control and row 23 | Amend | F11 declaration versus damage, F12 unchanged. |
| §7 upgrade | Retain | D08 and D34 floor alignment required before ratification. |
| §8 row 17, B9 correction 7 | Open | Withdraw grouped acceptance for this item only. R19c §2 row 49 gives no underlying claim. No body scope or source can be attributed without B9. |
| §8 remaining sampled rows | Retain | Preserve existing votes including open rows 14, 16, 26 and 28. |
| §9 gate split and partial row 22 | Amend | Fork, checked staging and delivery fixtures above extend G1 refusals and G2 supported records. Require G3 evidence for positive protected footage or adoption. |
| §9 installed evidence | Open | No executable coverage or measured cost supplied. Require independent installed runs before enabling each route. |

Grouped disposition counts, 15 total, 4 retain, 9 amend, 2 open. All 4 partial rows now have design rules
and fixtures. The 3 required changes map to writable lineage, checked revision and timed transfer plus delivery.
Ready for a two-lead design vote in my judgment, §§1–7 including the Root table and §9 as acceptance criteria
only. Hold §8's historical attribution. No ratification or release vote. All 3 release gates remain closed.
No builds, fixtures, codec round trips, pixel comparisons, concurrent writers or performance measurements ran.
Native locators identify seams only. D08/D34 amendments, installed reader versions and B9 remain unverified.
