# D44 · Structured edits

> **Integrator note (Fable, 15 December 2026).** Task D44 (Astra co-lead seat), returned by 08:20 UTC. Structured
> edits through one Change ticket of four fields; any stale anchor rejects the whole edit. Its estimate of 19 rows
> unlocked is conditional on native work. Review R44 is running. **Delivered, not accepted.** Findings are tracked in
> the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D44 · EC 212e73e0a0af · FC 9a5b06ca4b9f · PC f488dbacd4bb · WordCraft 26fd9123a6e3 ·
design ed2af48d7617. Astra lead draft, a proposal, not reviewed; source reading only.
Dates, pins, file lines, labels, IDs and section references are identifiers. Quantities are counts unless
marked estimates. No build, guest, editor or fixture ran. Demonstrated plugin capabilities here total 0.

## Decision for revision 3

Return one Change. The guest writes only the operations. The host binds them to the snapshot, rights and
identity it supplied. Refuse the entire Change on any revision mismatch, even an unrelated edit or undo.
A stale anchor discards the draft before it can take effect. Calling Undo to compensate would undo someone
else's work. The same rule covers AE063, PR010 and PC023. Each still needs different native semantics.

PC036 and PC118 share the bounded request and final check. A stroke accumulates a private draft across turns.
Replay starts a new request and resolves a saved recipe under today's authority. Neither needs a session that
can hold a live editor transaction open. Keep render evaluation separate from adoption.

## Native facts at the pins

### EffectCraft

|Question|Source observation|
|---|---|
|Command|CommandSpec describes parameters and journal behaviour. Session::edit takes a project and editor-state closure. plugins-effectcraft/crates/engine/src/cmd.rs:105 and plugins-effectcraft/crates/engine/src/session/edit.rs:12|
|Undo|edit_inner clones project and state, synchronizes dependent properties and records the old project unless merging. Undo swaps project snapshots and preserves view settings. plugins-effectcraft/crates/engine/src/session/edit.rs:52 and plugins-effectcraft/crates/engine/src/session/edit.rs:164|
|IDs|Project::alloc advances next_id. Effect duplication also writes the project counter directly. Undo can rewind it. plugins-effectcraft/crates/project/src/item.rs:221 and plugins-effectcraft/crates/engine/src/cmd/effect.rs:939|
|Midway failure|engine.batch defaults to atomic. It restores project, history and editor state, truncates events, sanitizes text state, preserves the higher IME revision and bumps. Opting out folds the successful prefix. Success folds by snapshot identity. plugins-effectcraft/crates/engine/src/cmd/batch.rs:66 and plugins-effectcraft/crates/engine/src/cmd/batch.rs:102|
|External entry|CLI calls Session::execute, batch calls execute_checked. plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1202 and plugins-effectcraft/crates/engine/src/cmd/batch.rs:86. R13b-state-walk.md §2 traces nested dispatch.|

### FilmCraft

|Question|Source observation|
|---|---|
|Command|CommandSpec and Session::execute dispatch commands. Session::edit stages a project and editor state, checks self-nesting and can remove orphan transitions. plugins-filmcraft/crates/engine/src/commands.rs:25 and plugins-filmcraft/crates/engine/src/lib.rs:1098 and plugins-filmcraft/crates/engine/src/lib.rs:1318|
|Undo|History holds the prior project, label, origin and display metadata. Restore swaps snapshots and reconciles media. edit_merged coalesces drags. plugins-filmcraft/crates/engine/src/lib.rs:1333 and plugins-filmcraft/crates/engine/src/lib.rs:1352 and plugins-filmcraft/crates/engine/src/lib.rs:1560|
|IDs|Project::alloc_id increments next_id. max_id includes references. The counter travels with the project. plugins-filmcraft/crates/project/src/lib.rs:181|
|Midway failure|Place Clips uses edit_group. It folds success, rolls back errors and rolls back before resuming panic. Checkpoint covers project, state, undo length and redo. Rollback bumps. one_undo_step retains a prefix, one_undo_step_or_none conditionally restores on error. plugins-filmcraft/crates/engine/src/commands.rs:1569 and plugins-filmcraft/crates/engine/src/lib.rs:1374 and plugins-filmcraft/crates/engine/src/lib.rs:1409 and plugins-filmcraft/crates/engine/src/lib.rs:1429 and plugins-filmcraft/crates/engine/src/lib.rs:1441|
|External entry|Automation bridge sends engine.execute and polls long jobs. plugins-filmcraft/crates/automation/src/bridge.rs:74|

Correct D18-gap-resolutions.md §3 and GAP1-capability-packages.md rank 1. FC already has grouped rollback.
Its group runs on a live Session. Restoring snapshots cannot withdraw an observation or external effect.
Use the smaller private project edit path and validate the actual result including transition cleanup.

### PhotoCraft

|Question|Source observation|
|---|---|
|Command|CommandSpec has run and journal fields. Session::edit_with clones Document, stages active layer and checks scratch health before replacement. Visibility can skip history. plugins-photocraft/crates/engine-core/src/registry.rs:16 and plugins-photocraft/crates/engine-core/src/session/execute.rs:315 and plugins-photocraft/crates/engine-core/src/session/execute.rs:366|
|Undo|HistoryState holds Arc<Document>, layer target and visibility metadata. Undo consults active jobs and visibility policy. The replay journal is separate. plugins-photocraft/crates/ops/src/lib.rs:32 and plugins-photocraft/crates/ops/src/lib.rs:412 and plugins-photocraft/crates/engine-core/src/session/history.rs:22|
|IDs|Layer, document and smart-content IDs share a process atomic counter raised on load. These IDs already survive undo. Proposed placement and record marks inside DocM would rewind. plugins-photocraft/crates/doc/src/lib.rs:57 and plugins-photocraft/crates/doc/src/lib.rs:84 and R19c-d19r2-review.md §1 EC-2|
|Midway failure|Recorded playback breaks on failed steps, finishes history and can return Ok with a failed field. Earlier edits survive. Consolidation groups history. plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938 and plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:1095 and plugins-photocraft/crates/engine-core/src/action_history.rs:144|
|External entry|CLI executes file.automate.runDroplet. Actions can recursively execute commands. plugins-photocraft/apps/photocraft-cli/src/batch.rs:217 and plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938|

WordCraft supplies a useful control. Its command captures selection, undo and redo and can checkpoint once
(wordcraft/crates/engine/src/session/run.rs:164 and wordcraft/crates/engine/src/session/run.rs:222).
Take protection, composition epoch and separate principal from D36b-wordcraft.md §3. Use its first-release
refusal option. Tracking, inline markers and story positions belong to the text adapter.

## One ticket and one apply rule

Four logical fields. The first three are host-owned, sealed at capture. The last is filled once on return.
A request handle refers to this record. The D39-astra-r3-position.md §1 lifecycle already owns request generation,
consumer, budgets, cancellation and settlement. Reuse those, including review generation for a chosen job result.

|Field|Meaning|
|---|---|
|base|Open document incarnation and monotone content revision. Bind relevant selection, protection, tracking, IME and input generations even when native content revision omits them. Retain immutable anchor evidence.|
|scope|Approved read projection and write envelope. Bind actual occurrences, fields, verbs, insertion sites, limits and any allowed derived effects.|
|principal|Acting user and originating entry with package digest and grant generation. For nested steps retain the chain and applicable policy generations. Host supplies these.|
|operations|Bounded ordered typed edits. Existing references point into this base. Local names refer only to typed creations in this draft. No guessed persistent IDs.|

An anchor records kind, owner path, occurrence, identity and expected fields or range. For insertion it names
a parent and exact gap with neighbour witnesses or explicit boundaries. For a lane it includes the clock,
property, key identity or exact tick and prior value, including absence. The host retains the evidence behind
opaque handles. An ordinal, name, current playhead or current selection never resolves an old handle.

1. Capture on the editor owner path. Refuse unsupported profiles, denied reads or a closed consumer before
   dispatch. Reserve bounded reads, work, scratch, expansion and undo retention. Never hold a writer lock
   across guest turns. Evaluate private dependencies under the same request and current grants.
2. Resolve all existing anchors and expected old values against the same base. Expand groups, implicit writes,
   linked clips and dependent repairs before accepting. Validate ownership, locks, exact types, finite ranges,
   dimensions, clocks, references, uniqueness and acyclicity. Reject ambiguity, missing inputs and over-budget
   expansion. Check access before disclosing whether a target exists.
3. Reduce into a private candidate. Local creations can refer to one another through a checked allocation map.
   Reject duplicate definitions, dangling uses, overlapping writes and delete/use conflicts. A recipe may
   compose successive edits in its private state and emit one final value with the original precondition.
   Validate the resulting graph and actual diff, including host normalization, against the approved scope.
   Refuse unexpected repairs. Finish all fallible work, history reservation and required refresh privately.
4. Serialize with user edits, undo, revoke and cancel on the editor commit path. Recheck the complete base,
   witnesses, dependency closure, policy before and after, scope, principal chain, consumer and open generation.
   Compare immutable roots or validated versions inside this boundary. No callback between check and swap.
   Install candidate, selection consequences, principal receipt and one nonmerging history step together.
   Publish invalidations and events only afterward. Label from trusted installed metadata, “Plugin — Command”.
5. Settle once. Return the new revision and only permitted result handles. A valid empty or identical result
   returns Unchanged with no history or revision advance. Conflict, Denied, Protected, Invalid, Unsupported,
   Limit, Cancelled or Failed leaves content, selection, dirty state, revision, undo, redo and events untouched
   by this request. Retire resources on actual completion. Offer a fresh run to the user. Never auto-retry.

Undo restores prior authored state, including affected selection and owned records. Redo restores the accepted
native result without rerunning the guest. Neither restores permissions or rewinds generations. Native view
preferences stay local. Reject a profile if the host cannot retain its promised undo step or restore its fields.

### Identity across history

Keep one checked monotone allocator per incarnation outside all history snapshots for placement and record IDs.
Use disjoint typed identity domains. Raise native object counters too wherever they can rewind, including direct
counter writers. PC can retain its stronger process allocator for ordinary layers. On save and recovery persist
the maximum mark with content. On load raise past saved marks and every owned or referenced ID. Refuse overflow.
Reservations may leave gaps. A refusal never publishes reserved identities.

A move keeps identity. A copy allocates fresh identities through one host copy map and remaps internal references
once per source object. Restore by redo revives exactly that logical object. A new branch after undo cannot
reuse it. Reachability follows the accepted root, including record references. Retain bytes needed by history.
Build final ownership before refresh, evaluation or commit. Refuse aliases, unresolved external links and
private time-bearing data without a compatible retime rule (R19c-d19r2-review.md §§3,7).

After Undo, an authorized new snapshot shows restored content at a newer revision. Handles from the old
request expire, including those for restored objects. Removed copies disappear. A subscribed panel receives
invalidation and requests fresh pages. Other plugins get no ambient event or visibility. Reopening creates
another incarnation even if document bytes and saved IDs match.

## Reading and approval

Bind document.read to selection, named targets or this document, with listed fields. Return a versioned,
immutable projection in editor order. A page contains typed handles, permitted names, parent and ordering
edges, declared properties and ranges. Request keys or child spans on demand. Hide unapproved siblings,
counts, paths, hidden metadata and foreign private state. Supply an opaque insertion witness if adjacent
names are private. A required unavailable relation makes that operation unavailable.

Pin the native immutable root once. Page by opaque cursor bound to root, projection, grant and request.
Charge visits, indices, pages, bytes, retained roots, changed nodes, touched tiles and history, including
full snapshot copies where required. Bound cumulative work across pages. Refuse before an unbounded clone.
Recheck at page delivery and publication. Never mix revisions. Expire cursors on close or revoke.
Pixels, decoded media and files need their respective bound input or separate grant. Reading structure
does not grant raster access. No network, script runner, raw command ID, path, clipboard or queue access.

Use D13b-runtime-permissions.md §4 and R13b-state-walk.md §§3–5. Enable shows plugin, purpose, editor,
read fields, changed kinds and fields, allowed creations and reach. The host binds the actual document
and targets when invoked. Show any wider reach for explicit approval before capture. Decline disables that
route. A narrower grant cannot silently shrink a batch. A changed grant invalidates outstanding work.

|Scope|Binding and limit|
|---|---|
|Selection|Freeze membership, order, active target and any region or mask generation used. Empty selection refuses a required target. A selected child grants no parent insertion or sibling edit.|
|Named|Host picker binds explicit occurrences and approved parent gaps or subtrees. A displayed name is descriptive. A nested occurrence cannot edit a shared definition unless all affected uses are authorized.|
|Document|This open incarnation and declared fields and verbs only. Excludes other documents, global preferences, file writes, unlocking and policy changes.|

document.propose permits reviewable findings. Only the host can apply a user-accepted fix under a fresh,
specific approval with original preconditions. document.edit authorizes direct Change within the stated scope.
Both require document.read for requested structure. Enforce at staging and commit, including nested calls.

AU1-author-walk.md §3 needs a concrete FC signature. Offer `Edit<Clips>` for
`document.edit(kind=clip, scope=selection, fields=[name], verbs=[rename])` with matching
`document.read(kind=clip, scope=selection, fields=[name,order])`. Show “Read and rename selected timeline
clips in this sequence.” Resolve `selection().all::<Clip>()` in track, time and stable identity order.
Reject mixed unsupported selections. A source bin item remains untouched. EC and PC expose `Edit<Layers>`.
The SDK derives the grant from typed use and declared reach. A layer-only entry is unavailable in FC.

## Vocabulary and limits

Eight verbs. Profiles specify legal pairs and values. The SDK issues typed builders only for offered pairs.
Unsupported combinations refuse at binding or validation. No editor object model crosses the boundary.

|Verb|Contract|
|---|---|
|create|Declare a local result, kind, parent gap, initial values and optional checked native payload. Copy is creation through a host map.|
|delete|Remove a named target with explicit dependent set. Reject dangling references and unapproved cascades.|
|move|Preserve identity at a new parent gap or exact time range. Check both ends, overlaps, links and locks.|
|set|Replace one typed property, relation or bounded payload under an expected value. Never deserialize an arbitrary native object.|
|set keys|Patch named lanes at exact ticks. Specify insert, replace or remove and value, interpolation or tangents independently. Preserve unspecified fields.|
|rename|Set a validated display name. Check the final namespace as a set. Explicit conflict policy or refuse.|
|group|Create a native container or link set with explicit ordered members and coordinate policy. Refuse a lossy conversion.|
|select|Replace an explicit permitted selection. Capture prior selection for undo. Focus, hover and temporary tool highlights stay outside Change.|

First offer below means proposed after the native checks land. A dash with a reason excludes that target.
Count document settings only when writable. EC composition containers use the layer profile's parent binding.
PC adjustments are specialized layers. FC tracks are addressable parents with explicit insert or reorder
rights. A target count includes a parent with editable membership. Native examples in D18 §3 are leads only.

|Target|EC|FC|PC|
|---|---|---|---|
|Layer|Create, delete, move, rename, group, set transform, timing and acyclic parent links|— use clips|Create, delete, move, rename, group, set blend, opacity, adjustment and approved pixel payload|
|Clip|— use layers|Create from bound local media, delete, move, trim by set, rename, group linked occurrences|— video deferred|
|Track|— layer order|Membership and order on named unlocked tracks|— timeline deferred|
|Mask|Set existing checked mask fields|Set existing effect mask fields|Create, set or delete layer mask with native coverage|
|Effect|Create, reorder, delete or set approved native parameters|Create, reorder, delete or set approved native parameters|— smart-filter placement deferred|
|Keyframe|Set keys on layer and effect lanes|Set keys on clip effect lanes|— timeline deferred|
|Marker|Create, delete or set layer and comp notes|Create, delete or set sequence and occurrence notes|— no marker offer|
|Selection|Select layers or keys|Select clips|Select layers or replace authorized region|
|Document setting|— recursive comp settings deferred|— sequence and export settings deferred|— canvas and profile changes deferred|

Counts across these target families are EC 6, FC 7, PC 3. Verb counts are EC 8, FC 8, PC 7.
PC has no set keys offer. Selection writes require separate reach. If native history cannot restore them,
withhold select until the adapter stores both sides. PC adjustment creation never implies smart-filter access.

This covers a baked rig with parent links and keyed transforms, or a simple cut assembled from explicit spans.
Defer live solvers, expression source rewriting, arbitrary geometry, track creation, unqualified speed ramps,
hidden ripple edits, replacement of external assets, global palette changes and unreviewed durable placements.
D06-effectcraft-r2.md §§10,12, D07-filmcraft.md §§4,8,10 and D08-photocraft-r2.md §§8,11,13 still govern
their separate gates. D30-photocraft-surface.md §6 registry classification cannot confer these rights.

### Row accounting

Recounted XAE.tsv, XPR.tsv and XPS.tsv using GAP1-capability-packages.md “Recount rules”.
cases.tsv from the design pin yields 300 distinct IDs. Each second block equals its editor's case set.
Keep the first 100 targets and next 100 cases per editor separate, even for identical IDs. Use only gap and
routed-native-change rows. Assign the first matching GAP1 package. T and C below mean target and case.

|Primary blocker counts|EC gap + native|FC gap + native|PC gap + native|Total|
|---|---:|---:|---:|---:|
|Structured edits|19 + 5|16 + 0|35 + 0|75|
|Panels, gestures and actions|6 + 13|9 + 0|31 + 0|59|

Estimate only the following rows, assuming indicated native adapters, approved inputs, ordinary host controls
and reference checks succeed. Charge each to its decisive target once. The actions row is separate because
the target varies with the recorded recipe. Other verbs or targets may be prerequisites without independent
credit. A zero means no separate row claimed. These are design estimates, never passed checks.

|Decisive target or profile|EC estimate|FC estimate|PC estimate|Rows and conditions|
|---|---:|---:|---:|---|
|Layer|1|0|9|Target T-AE-068. PC T+C PC121, PC056, PC058, PC023 and T PC022. Requires exact renaming, editable adjustments, seeded ordering, masks and qualified precision for the split.|
|Clip|0|0|0|AU1 rename is an author example. PR006 needs continuous transform compensation.|
|Track|0|0|0|Membership enables placement. Ripple and complete conform need more.|
|Mask|0|0|0|PC036 still needs sample fidelity and segmentation.|
|Effect|0|0|0|A field write cannot prove a grading or matching workflow.|
|Keyframe|3|0|0|T+C AE057 and C AE058 with normalized easing and masked lane updates.|
|Marker|0|2|0|T+C PR010 on the admitted clock profile.|
|Selection|0|0|0|Membership guards several rows. Tag persistence is separate.|
|Document setting|0|0|0|Deferred.|
|Action composition|0|2|2|T+C PR001 under structured edits and T+C PC118 under actions, with eligible recipes and fresh grants.|
|Total estimate|4|4|11|17 structured and 2 action rows. Of these 18 are gaps and 1 is routed-native-change.|

By primary operation the same estimates give rename 3 (EC 1, PC 2), set keys 3 (EC), create 7
(PC022, both PC056, both PC023 and both PR010), set 2 (both PC058) and recipe composition 4
(both PR001 and both PC118). Delete, move, group and select have 0 additional rows under this rule.
Creation includes the original marker deletion for a move. These counts overlap the target table completely.

The estimate across 600 rows is 19. Rename alone addresses 3 estimated rows. A thinner PC profile without
precision or mask qualification drops both PC023 rows and T PC022. AE063, PC036 and any file delivery earn
no credit here. The remaining 54 gaps and 4 native rows in structured edits need separate checks or scope.

## Three case walks

**AE063 · EC, conditional extension.** With named read access to the whole diamond and creation rights at
the destination, ask create for a closed composition copy. Intern each source definition once, allocate
fresh layer, lane and effect identities, then wire both copied parents to the same copied child. Rebind
typed controls through the map and rename the copy. Validate every edge before evaluation. Publish once.
Undo removes just the copy. This needs a native composition-copy profile beyond the first layer offer.
Opaque expressions, ambiguous name references or unclassified external edges refuse the whole operation.

- Stale. After capture, replace the shared child or change a control target. Conflict drops both parents,
  the child and the rename, even if the old name still resolves.
- Denied. Only one parent is readable or the destination gap is outside scope. Refuse before copying.
  No hidden subtree is exposed and no shallow substitute is created.

**PR010 · FC.** Bind a sequence marker, chosen track and both clip occurrences, with permission to create
clip markers and separately delete the original. Intersect its half-open sequence interval with each clip.
For forward unit rate, map each boundary to source-in plus its offset from clip start in exact ticks.
A point on a cut belongs to the following clip. Preserve note fields, allocate distinct marker IDs and
delete the source only in the same Change after full requested coverage. Gaps or ambiguous mappings refuse
a move. Copy mode explicitly keeps the source. Undo restores the note and removes both occurrence markers.
Clip marker time is media time (plugins-filmcraft/crates/project/src/find/markers.rs:56). Never mutate the
master media marker list. Defer holds, reverse and ramps until the mapping is qualified (D07 §4).

- Stale. Trim the second clip after both spans were calculated. Conflict leaves the sequence note intact
  and creates neither marker, even when the first intersection is still correct.
- Denied. A locked second clip or absent delete right blocks the move. No silent conversion to copy.

**PC023 · PC.** Bind a source, its raster input and the exact insertion gap. Prepare tone and texture
privately at source extent, depth, colour space and alpha convention. Create two independently editable
layers with approved native blend settings, preserving the original. Include any necessary source visibility
change explicitly. Require a qualified recomposition profile covering signed residuals, odd edge tiles,
transparent pixels and high-depth ramps. Refuse if the native blend or storage loses required precision.
Publish both layers together. One undo removes both and restores prior visibility and selection.

- Stale. Reorder the neighbour of the gap or edit a source tile before adoption. Conflict discards both
  surfaces. No new layer survives.
- Denied. Permission to read selected pixels lacks sibling creation rights. Refuse before computation.
  With only one insertion allowed, refuse both. Never flatten the result into the source.

## Jobs, strokes and recorded actions

A turn receives a scoped immutable view and bounded event or parameters. It returns private draft progress,
view state or a complete proposal. Only host hand-off can publish. Charge nested work and retained drafts to
the outer request. Drafts have no autosave, export, clipboard, observable intermediate render or undo effects.

A long job pins the same base, input identities and review generation while the user edits freely. Show
progress off the commit path. Drop invalidated work early when possible. A completed candidate is still
private. Adoption compares the original evidence, including any reviewed choice. Undo back to matching
bytes still conflicts. Recompute only on explicit rerun. Losing a race after publication reports completed.
Cancellation closes publication immediately. Keep resource charges until all loans and work retire.

### PC036

Use D15-ui-session-r2.md “Gesture protocol and atomic change”. Pin target space, options, package,
grant and base at Begin. Snapshot the mapping for each accepted input into that same document space.
Zoom can change the view without reinterpreting earlier coordinates. Cancel if the mapping cannot be
preserved. Deliver Begin as a dab. Keep one immutable in-flight span and one replaceable motion endpoint.
Advance the private editable mask once per acknowledged span. Pen-up latches finish and drains the last
endpoint under the existing deadline. No extra guest finish turn.

A required middle keep/drop mark must be an acknowledged endpoint or an explicitly retained discrete dab.
If busy, visibly refuse the discrete input with retry or cancel that gesture. Never overwrite an accepted
discrete dab with motion or pen-up. A tool requiring every raw motion sample cannot bind this coalescing
offer. In the test, change zoom after the middle dab, verify its document position and fractional mask
effect, then repeat under saturation. If XPS requires a raw peak between endpoints, leave that case open.

Escape, lost capture, timeout, trap, revoke or conflict closes the generation, clears preview and hit regions
and rejects late replies. Race release against cancellation on the owner path. A successful stroke creates
one editable-mask step. An interactive multi-stroke review can instead retain bounded private choices until
explicit adoption under a job profile. It cannot silently extend a finished stroke.

### PC118

Expose a host-picked action collection under explicit read scope for action metadata, separate from document
access. Search returns opaque set and action identities, display names and exact versions for exposed entries
only. Launch requires a user invocation and an approved action scope. A missing, changed or hidden set gives
no fallback by name. No unrestricted native action runner. Until this catalog binding exists, refuse lookup.

Record a portable recipe of typed steps, semantic selectors, normalized parameters, units, seeds, input
requirements, enabled steps, package and entry digests, schema and operation versions and nested action
digests. Pin external asset content if an eligible step needs it. Store no active grants, live handles,
paths, old selection IDs or permission to write. Reject unknown, cyclic, interactive or side-effecting steps.
A recipe referencing an unavailable exact version needs fresh review, never a silent upgrade.

On the second document issue a fresh ticket. Bind selectors such as “selected layer” once at launch against
its projection. Resolve later references to explicitly named local results in the private draft. Refuse
ambiguous matches, incompatible profiles or missing resources. Intersect caller, action origin, each step's
current grant and document policy. Preflight the whole expansion, recheck per turn and verify all generations
and action identities at hand-off. Revoking the last step discards the entire candidate. A successful replay
is one step attributed to the invoking plugin with the nested principals retained. Redo uses accepted state.

D08-photocraft-r2.md §6 W13 prepares scratch documents and may resize before encoding
(plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:487 and
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:525). Apply the recipe privately per
input. Requalify the prepared copy, extent and dependencies before any writer. A Change never authorizes
file output. Separate broker approval and atomic delivery for the declared output set remain mandatory.
No undo across files or documents. Refuse a promised all-files result without a matching delivery gate.

## Native sequence

Start with a shared typed snapshot and single-return builder, implementing rename as a restricted name
property. Generate allowed pairs, field checks and manifest requirements together. Test all three editors
on selection rename, conflict and undo before growing the vocabulary. This tests the common boundary with
no new raster or timeline algorithm. Prioritize PC layer creation and adjustment fields next for reach.
Within each editor proceed down the table. No guest dispatch through the native command registry.

|Order|EC|FC|PC|
|---|---|---|---|
|A · base, IDs, private apply and rename|Separate allocation from snapshots, capture editor selection, buffer invalidations and add principal history. plugins-effectcraft/crates/project/src/item.rs:221 and plugins-effectcraft/crates/engine/src/session/edit.rs:52 and plugins-effectcraft/crates/engine/src/cmd/layer.rs:126|Use one edit with a checked candidate, separate counters and include selection in history. Split occurrence rename from item rename. plugins-filmcraft/crates/project/src/lib.rs:181 and plugins-filmcraft/crates/engine/src/lib.rs:1318 and plugins-filmcraft/crates/engine/src/commands.rs:2530|Keep layer allocator, introduce placement marks outside history, enforce undoable edits, bind old names by handle. plugins-photocraft/crates/doc/src/lib.rs:57 and plugins-photocraft/crates/engine-core/src/session/execute.rs:334 and plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:124|
|B · next reach|Extract exact key and ease patching, then layer timing and parenting. plugins-effectcraft/crates/engine/src/cmd/anim.rs:375 and plugins-effectcraft/crates/engine/src/cmd/layer.rs:145|Add typed marker intersections, clip moves and key edits. plugins-filmcraft/crates/project/src/track.rs:22 and plugins-filmcraft/crates/engine/src/commands.rs:3268 and plugins-filmcraft/crates/engine/src/commands.rs:3551 and plugins-filmcraft/crates/engine/src/commands.rs:4272|Stage ordered layer trees, adjustments, masks and raster payloads. Prepare final topology before refresh. plugins-photocraft/crates/engine-core/src/cmd/layer_multi_cmds/structure.rs:252 and plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:353|
|C · extensions|Return an old-to-new map for copy, then qualify graph remapping. plugins-effectcraft/crates/project/src/props.rs:589|Compose approved recipe steps without dispatch, validate links and cleanup before publication. plugins-filmcraft/crates/engine/src/lib.rs:1322 and plugins-filmcraft/crates/engine/src/commands.rs:567|Separate private job work from active-job undo blocking. Add generation checks beyond pointer equality, compile eligible actions and qualify W13. plugins-photocraft/crates/engine-core/src/jobs.rs:2401 and plugins-photocraft/crates/engine-core/src/session/history.rs:22 and plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:255|

## Proposed fixtures

For each refusal compare against the state immediately before hand-off, including undo and redo, revision,
dirty state, events, selection and ownership. Count guest calls on aliased roots and any escaped outputs.
A passing refusal alone earns no positive capability credit.

|Fixture|Required observation|Cheapest wrong implementation rejected|
|---|---|---|
|A · A stale edit commits nothing|Run all three case walks with success, stale last anchor and denied last scope. Check diamond sharing, marker clocks and exact recomposition. Undo once and redo without guest execution.|Validate only the first operation or publish a prefix.|
|B · Two plugins edit the same layer|Capture both, commit either first, refuse the other even after undo restores matching bytes. Repeat with unrelated native edit.|Compare just names, pointers or target values.|
|C · Selection and authority|Change only selection, then only protection, then revoke a nested grant. Try FC clip rename against a source item and a locked clip.|Treat document revision or outer command consent as sufficient.|
|D · Identity|Duplicate, attach record, undo, duplicate again, save and reopen. Exercise PC filter move and FC paste. No stale record match or evaluation on duplicate owners.|Keep counters in undo or refresh before removing old owner.|
|E · PC036|Zoom across an accepted middle dab, saturate, race pen-up and Escape, inject a late reply. Expect one accurate editable mask or complete cancellation.|Keep only last pointer or accept a late finish.|
|F · PC118 and PR001|Replay in another document with duplicate names. Remove set, replace digest or revoke last step. Valid chain undoes once. W13 failure emits no bytes.|Replay recorded IDs or trust top-level Ok.|
|G · Long job|Edit during compute, undo, change review choice, cancel before and after publication. Check fresh rerun and retained accounting.|Lock editor for job lifetime or equate restored bytes with freshness.|
|H · Bounds and no-op|Exhaust page, graph and history reservations separately. Revoke between pages. Try identical edits with redo pending.|Clone unboundedly, mix revisions or push empty history.|
|I · Final topology|Force orphan transition cleanup outside scope, cyclic parenting, duplicate lane writes and final scratch failure. Check masked ease preserves values.|Check requested verbs only or repair after publication.|

## Exact amendments

### D04-contract.md §1 · replace the published-change sentence and specialize the lifecycle table for Change

> A Change binds one document incarnation and base revision, authorized scope, originating principal and
> typed operations. The host supplies the first three, including relevant policy, selection and grant
> generations. Capture stable anchors and expected values, including insertion gaps. Admit the entire
> expansion and history cost. Stage privately. Validate every direct and derived effect against the base
> and the final candidate. On the editor commit path recheck all evidence, authority, consumer and
> cancellation together. Publish once as one nonmerging undo step labelled with the plugin and command,
> or discard everything with a reason. Any revision mismatch is Conflict. Never remap or retry implicitly.
> Empty changes create no history. Undo and redo advance revision and never rewind identity allocation.

### D18-gap-resolutions.md §3 · replace the section

> A session command reads permitted pages of one immutable snapshot and returns one Change under D04 §1.
> Offer create, delete, move, set, set keys, rename, group and select only for declared typed targets and
> fields. Bind document.read separately from document.propose or document.edit. Selection, named targets
> and this document are distinct scopes. FilmCraft exposes Edit<Clips> for timeline occurrences. Creation
> requires an approved parent gap. Expand linked and nested effects under the originating principals.
> Reject unsupported commands, scripts, raw paths and output effects before execution. Long work and
> action playback prepare private candidates. Guests cannot open transactions or dispatch native IDs.
> FilmCraft already has edit_group. Each adapter must isolate preparation and publish one checked native
> result, including history, with no observable prefix. Keep placement and record allocation outside undo.
> Require D44 fixtures before offering a profile. Registry coverage alone grants no permission.

### D15-ui-session-r2.md · append to “Gesture protocol and atomic change”

> A turn advances private state or proposes one Change. The host alone publishes. Preserve accepted discrete
> dabs in target space across view changes. Refuse busy input explicitly or cancel if its meaning would be
> lost. Coalesced motion cannot promise every raw sample. Finish drains accepted work within the existing
> deadline. Cancellation and publication compete for one terminal outcome. Replay begins a fresh request
> with pinned recipe and entry versions, new target bindings and current intersected grants for every step.
> Validate the entire expansion again at hand-off. Never replay old authority, live handles or a name match.

### D08-photocraft-r2.md §11 · append

> PC036 follows D15 capture and cancellation. PC118 searches only approved action metadata and invokes
> an exact recipe under a fresh D04 Change. Missing sets, changed versions and denied steps abort the
> whole replay. W13 requalifies each prepared copy after replay and before encoding. Output approval and
> delivery remain separate from document undo.
