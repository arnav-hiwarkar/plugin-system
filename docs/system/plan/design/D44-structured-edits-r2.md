# D44 r2 · Structured edits, delta on revision 1

> **Integrator note (Fable, 15 December 2026).** Task D44 r2, file written 08:38 UTC. Revision 2 of
> [D44](D44-structured-edits.md) after [R44](R44-structured-edits-review.md): scoped witnesses replace the
> whole-document base. Writer's count over 75 rows: 22 routed, 10 need native change, 43 gaps. A review (packet
> PK-EDIT-R) has returned and is not recorded yet: revise, near ready. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D44r2 · plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f,
plugins-photocraft f488dbacd4bb, plugins-craft-libs 51a9d4eea55d, design/three-editor/medium-ed2af48.
Astra Medium design draft; source reading only; unreviewed.

All quantities are counts, including proposed ceilings in their stated units and durations in seconds or
milliseconds. Dates, pins, line locators, versions, row IDs and section labels are identifiers.
This replaces the conflicting parts of D44 and its D04 amendment. Keep D18 r2's typed operation boundary,
D13b r3 authority, D15 r3 stroke transport and D19 r4 publication guard. No runtime claims.

## Freshness · replacement rule for D04

A scope is an approved selection, placement owner or open document limited to declared kinds, fields and verbs.
The host freezes the exact read and write projection including dependent inputs, ranges, query membership,
negative lookups and all affected uses, even when only opaque checks can be shown.
Each anchor witnesses an occurrence and birth generation, parent, relevant neighbours or gap, expected values,
ticks and monotone change counters for the dependencies used.
At publication require the same open admission, principal chain, pin, permissions and policy generations,
review, live consumer and uncancelled request, plus equal witnesses and canonical projection.
Unrelated layers, selection, view, playback, queue and availability may change unless consumed or targeted.
Selection scope always witnesses membership, order, active item and applicable mask, including their generations.
Equal document revision under complete mutation coverage only skips rebuilding unchanged content projections,
never independent counters, authority, input or lifetime checks.
A different revision triggers scoped comparison, with no substitution of identities, positions or intended values.

### Two bases with different lifetimes

D19 r4 §§3,5 rejects a stale whole candidate even on an unrelated change. Keep that invariant. Split the
old Change base into frozen computation evidence and the short publication base. The former retains its
original (admission incarnation, serial) forever. A job yields operations and private payloads only.
It cannot supply a replacement project, a checked render for a new serial or a joined Result head.

After checking the evidence, the editor takes its current full head under exclusive writer ownership.
Build the final candidate from that head, with fresh D19 serials and graph checks before dependent reads
and after normalization. Compare that full base and expected Result heads again before swap. Hold ownership
through this bounded step, never through guest work. Stage expensive payloads beforehand. Withhold operations
whose final native work cannot fit. Any earlier speculative whole candidate dies on head change.
A queued render keeps its original checked view. Durable Result joins remain subject to strict D19 equality.
D19's wording equating the frozen input and Change base needs this explicit distinction before adoption.

Use per-admission, nonrewinding stamps outside snapshots. On every writer, including undo, redo, replacement,
external invalidation and native jobs, advance stamps for changed occurrences, fields, structural predicates
and dependent inputs. Stamp a vacated slot before reuse. Keep tombstones while referenced. Use separate
selection, lock, IME and view stamps where relevant. Record range membership changes even on insert then delete.
Compare stamps AND exact canonical projected values (digest as accelerator). Neither matching bytes nor an
identical restored root forgives a stamp change. Refuse overflow, incomplete dependency tracking or unbounded
reads. Never expose hidden dependencies to the guest. A broad query can legitimately conflict broadly.

**Tracker proof.** Capture owner P, tracked layer L's entire authored generation, isolated source frames,
clock, transforms, upstream chain and destination lane. Freeze 500 exact key writes over 120 seconds of work.
Editing independent B advances the head but none of that set. At hand-off equal stamps and values admit
the patch on the current head containing B. Undo restores that head with B intact. Editing L increments
its stamp, so even undo back to the same root fails equality before a key lands. A composite containing B
would make B a dependency. Selection-following playback affects selection-bound work only.

## Native ownership and corrections

|Editor|Existing observations|Required adapter change|
|---|---|---|
|EC|Session revision at plugins-effectcraft/crates/engine/src/lib.rs:109 includes queue, tracking and availability writes at plugins-effectcraft/crates/engine/src/render_queue.rs:898, plugins-effectcraft/crates/engine/src/analysis/tracking.rs:361 and plugins-effectcraft/crates/engine/src/footage/availability.rs:276. Selection can bypass it at plugins-effectcraft/crates/engine/src/session/edit.rs:85.|Bind project_closed at plugins-effectcraft/crates/engine/src/session/edit.rs:221. Stamp layer, lane, inputs and selection separately. Stage Global Light, Essential sync and pending analysis lists privately from plugins-effectcraft/crates/engine/src/session/edit.rs:61 through history at plugins-effectcraft/crates/engine/src/session/edit.rs:93. Stamp restores at plugins-effectcraft/crates/engine/src/session/edit.rs:164.|
|FC|project_instance and revision at plugins-filmcraft/crates/engine/src/lib.rs:627 and plugins-filmcraft/crates/engine/src/lib.rs:629. Proxy display bumps at plugins-filmcraft/crates/engine/src/lib.rs:1064. Selection can follow playback at plugins-filmcraft/crates/engine/src/lib.rs:1720 without a content edit.|Stamp selected occurrences independently, plus sequence gaps, lanes, media and links. Stage transition cleanup before plugins-filmcraft/crates/engine/src/lib.rs:1331, buffer transcript and media effects, prepare history push at plugins-filmcraft/crates/engine/src/lib.rs:1335. Stamp restore at plugins-filmcraft/crates/engine/src/lib.rs:1560.|
|PC|Bind DocId from plugins-photocraft/crates/doc/src/lib.rs:91 to a fresh admission. Revision at plugins-photocraft/crates/engine-core/src/doc_state.rs:37 includes selection and view at plugins-photocraft/crates/engine-core/src/doc_state.rs:455 and plugins-photocraft/crates/engine-core/src/doc_state.rs:464.|Stamp layers, surfaces, masks, channel order and selection separately. Replace root-only job adoption at plugins-photocraft/crates/engine-core/src/jobs.rs:2404 for this route. Use detached work outside the active-job undo gate at plugins-photocraft/crates/engine-core/src/session/history.rs:24. Prepare scratch checks and history before installation at plugins-photocraft/crates/engine-core/src/session/execute.rs:366.|

No editor's existing counter suffices alone. Seal all mutation paths before enabling the affected profile.
Retain D44 identity allocation outside undo, including EC and FC project-local IDs. Burn abandoned reservations
without changing any visible revision. Opening the same saved file again always creates a new admission.

## Apply once

- Bind typed use to separate Read and Edit grants, plus any raster or media input rights. Propose requires
  explicit approval of the exact findings and original witnesses. Pin immutable pages and charge cumulative
  reads. No ambient parent, sibling, linked clip, network, file, command runner or unlock rights.
- Resolve external anchors once against capture. At adoption verify them against the live projection.
  Expand every link, shared use, dependent removal and normalized effect under intersected grants.
  Preflight checked sizes, history retention and scratch health before allocating or copying.
- Execute in submission order on the evolving private candidate. A create binds a fresh local result usable
  only later. Create an empty group then move into its local gap succeeds. A forward reference, stale gap,
  duplicate field or lane-tick write, deleted target, cycle or invalid intermediate operation refuses all.
  Compare external preconditions to capture and each operation's required current relations to the draft.
  Validate final namespace collisions together. Never resolve by label or rerun a selector.
- Compare actual direct and derived diff to the authorized expansion, including identities, selection,
  visibility, media, sync and invalidations. Refuse extra effects. Recheck original evidence against live
  state, complete publication head, destination, authority and cancellation in the same serialized hand-off.
  A revoke before swap wins. A later revoke cannot turn completion into refusal.
- Install content, state, history, stamps, dirty status and new serial together. Release prepared events only
  afterward. Empty diff creates no history or bump. On failure discard private resources and observations.
  Preserve live revision, serial, undo, redo, dirty status and notifications exactly. Never decrement a counter.

One nonmerging step labelled with plugin and command contains the full accepted authored delta and inverse,
including generated identities, payloads, relations, changed visibility, affected selections and placement
references. Preserve unrelated current UI state. Later authored edits undo first. Undo and redo advance stamps
and serials. Redo restores accepted native content without executing the guest. Missing exact pins leave
editable references with “Plugin unavailable” and hatched affected output, independent content intact.
Block affected export and mixdown. FC blocked audio follows D13b §3's qualified dry or silent preview rule.

### Proposed hard ceilings per invocation, including nested work

|Profile|Expanded writes, count|Key records, count|Additional retained bytes, count|
|---|---:|---:|---:|
|EC|4,096|2,048|268,435,456|
|FC|4,096|2,048|268,435,456|
|PC|4,096|0|268,435,456|

Budget 4 lanes of 512 samples for a 500-sample track with 12 spare samples per lane. Allow one additional
structural or derived write per key slot. PC shares that expansion envelope without a key API. Charge every
primitive field, membership edge, key including removal, generated write and touched native tile at least
once, including writes later normalized away. Cap submitted records at the same 4,096 even for no-ops.
The byte ceiling budgets 4 full 2,048 × 2,048 RGBA surfaces at 4 bytes per component. Count actual peak
additional storage including pinned history, snapshots, pages, decoded payloads, scratch and indices, deduplicating
shared allocations once. Enforce the lower host budget too. Check before expansion and meter as work proceeds.
These are design choices, not measured capacities. Larger documents may require sharing or refusal.

## Author surface

Proposed SDK sketches. Count nonblank source lines including braces. Count distinct author decisions once.
Typed entries generate the minimal manifest requests, subject to host approval. A builder returns staging
success or Refused. Returning success seals the draft. Only the host reports eventual publication.

```rust
fn run(edit: Edit<SequenceMarkers>) -> Result<()> {
    edit.add_marker(edit.playhead(), "Beat")
}
```

3 lines, 5 concepts — entry, typed document marker edit, captured playhead, add call, return.
The host captures the invocation tick as a constant and witnesses the sequence clock and gap. Moving the
cursor later does not retarget it. A blank layer substitutes Edit<Layers> and edit.add_layer("Notes")
at the approved insertion point, 3 lines and 4 concepts without a clock read.

```rust
fn run(edit: Edit<OwnPosition>) -> Result<()> {
    let keys = (0..500).map(|i| (edit.frame(i), [i as f32, 0.0]));
    edit.set_keys(keys)
}
```

4 lines, 7 concepts — entry, typed owner edit, iteration, frame mapping, position value, key call, return.
This writes 500 vector keys on one admitted position lane, with exact owner-relative frame ticks and default
linear insertion. Reject existing keys or an insufficient range. This illustrates the output, not tracking.
No ticket appears in commands, jobs or strokes. Only host adapters see the sealed Change. Authors composing
operations see local results and one builder. No manual begin, commit, generation handling or refusal switch.

## Offered pairs

Retain create, delete, move, set, set keys, rename, group and select. Restrict each by the following lists.
Counts of verbs remain EC 8, FC 8, PC 7. All additions specialize create or set.

|Editor|Allowed targets and operations|
|---|---|
|EC|Layers in approved comps — create, delete, move, rename, group, set transform, timing and acyclic parent. Existing masks — set fields. Effects — create, move, delete, set parameters including approved colours. Layer/effect lanes — set keys with independent value/ease masks. Layer/comp notes — create, delete, set. Select layers or keys.|
|FC|Clips on unlocked named tracks — create from bound media, delete, move, set trim or source, rename, group links. Tracks — move order and membership. Existing effect masks — set fields. Effects — create, move, delete, set parameters. Clip effect lanes — set keys. Sequence/occurrence notes — create, delete, set. Select clips.|
|PC|Layers — create, delete, move, rename, group, set visibility, blend, opacity, adjustment, pixels or clipping. Layer masks — create, set, delete. Alpha channels — create or set name and coverage. Select layers or set region. No timeline.|

|Decision|Native obligation or reason|
|---|---|
|Add PC alpha channels, defer spot|plugins-photocraft/crates/doc/src/lib.rs:971 carries a surface and optional ink. Bind stable host channel occurrences across reorder, preserve ordered names, fractional coverage and float precision through history and save. Ink fields alone cannot establish printed ordering or editable halftone phases.|
|Add PC clipping|plugins-photocraft/crates/doc/src/lib.rs:769 stores a flag. Require an explicit expected base and verify the effective stack after every move and at reopen. Reject a changed base or an unauthorized dependent.|
|Add FC set clip source|plugins-filmcraft/crates/engine/src/clip_ops/replace.rs:51 skips targets, plugins-filmcraft/crates/engine/src/clip_ops/replace.rs:61 clamps and plugins-filmcraft/crates/engine/src/clip_ops/replace.rs:72 rewrites metadata. Require exact saved group membership, online compatible bound media, equal clocks, sufficient spans and unchanged occurrence IDs, links, labels, source offsets and timeline positions. Reject unsupported holds and multicam.|
|Defer PC guides and artboards|Coordinate lists at plugins-photocraft/crates/doc/src/lib.rs:913 and artboard enumeration at plugins-photocraft/crates/doc/src/comps.rs:172 do not establish persistent board-relative guide ownership. Require stable attachment and round-trip proof first.|

Keep AE063's closed diamond copy as a future graph profile and PC023's private split with source visibility
in history. PR010 remains deferred even though single notes work. Sequence time and media time differ at
plugins-filmcraft/crates/project/src/find/markers.rs:59 and plugins-filmcraft/crates/project/src/find/markers.rs:61.
Moving across a cut needs exact interval intersections, occurrence conversion, full coverage and conditional
source deletion. No marker screen exception. No recipe composition verb or generic dispatch.

## Row ledger · design counts only

Loaded the committed cases table as a set of 300 IDs and checked each second block against its editor set.
Use XAE, XPR and XPS first 100 targets (T) and next 100 cases (C) separately. TC counts both.
Apply GAP1 primary assignment to gap and routed-native-change, then its exact remaining-token screen.
These are proposed document-operation routes only. Every route needs the common adapter above and independent
input, UI, fidelity and persistence qualification. Native means an extra named change beyond that baseline.
Gap includes deferred rows. No row here establishes a working product.

|Editor|Assigned count|Screen survivors count|Routed count|Native count|Gap count|
|---|---:|---:|---:|---:|---:|
|EC|24|7|4|1|19|
|FC|16|10|1|2|13|
|PC|35|35|17|7|11|
|All|75|52|22|10|43|

|Status|Count|Row IDs|Basis|
|---|---:|---|---|
|EC routed|4|T-AE-022 T, AE057 TC, AE058 C|Colour parameters or independent ease/value patch. Stale selection refuses.|
|EC native|1|T-AE-068 T|EC nested-comp rename must traverse shared definitions once and validate the final namespace across both comps.|
|FC routed|1|PR012 C|Effect keys only, separate gesture and proxy mapping required.|
|FC native|2|PR004 TC|Strict grouped source replacement above.|
|PC routed|9|PC121 TC, PC056 TC, PC058 TC, PC023 TC, PC022 T|Rename, seeded adjustment order, editable gradient stops, precision split and masked curves.|
|PC routed|8|T-PS-010 T, T-PS-018 T, T-PS-020 T, T-PS-021 T, PC012 T, PC060 TC, PC029 C|Same layer, mask, payload and adjustment pairs. PC060 needs the same precision as PC023. Cancellation and subject coverage remain separate checks.|
|PC native|4|T-PS-011 T, PC116 TC, PC054 C|Ordered alpha channel identity and coverage.|
|PC native|3|PC059 TC, PC057 C|Verified clipping base and stack.|
|EC gap|17|AE058 T, AE063 TC, T-AE-005 T, AE064 TC, T-AE-013 T, T-AE-017 T, AE025 TC, AE060 TC, T-AE-092 T, T-AE-103 T, AE008 C, AE052 C, AE082 C|Screened out.|
|EC gap|2|AE066 C, AE100 C|Tags and read-only audit.|
|FC gap|6|PR017 TC, PR010 TC, PR003 T, PR009 C|Screened out.|
|FC gap|7|PR037 T, PR001 TC, PR006 TC, PR003 C, PR016 C|Saved transform, recipes, continuous pivot compensation, nest expansion and linked speech edits respectively.|
|PC gap|11|T-PS-004 T, T-PS-005 T, PC103 TC, PC038 TC, PC055 TC, PC052 TC, PC066 C|Spot output, board guides, bracket file inputs, editable Blend If and palette respectively.|

D44's 19 claims retain 13 — EC 4 (T-AE-068 T, AE057 TC, AE058 C), FC 0 and the first PC 9 above.
Remove PR010 TC and PR001 TC. PC118 TC belongs to W13 package 4. Restore all 10 missed rows
(T-AE-022 T, PR012 C and the second PC routed group), giving 23 before the 9 additional rows.
R44 reports 53 survivors including 8 EC. Exact tokens give 52 including 7 EC. The 17 EC exclusions
above include both AE025 rows (temporal-state) and AE082 C (graph). R44 gives no full exclusion list
to isolate its differing row. This does not change the 23 original operation matches.

## First release and partial results

|Route|Offer|Withhold|
|---|---|---|
|Jobs|Immutable inputs, progress, cancel, optional reviewed output and one scoped adoption on the editor owner path. Retain resource charges through retirement.|No live job mutation, lock over computation, stale whole candidate or automatic retry.|
|Strokes|D15 r3 qualified FC and PC tools and EC only after ToolHost qualification. Begin dab, bounded accepted packets, private preview, latched pen-up, drain at most 3 turns, 44 ms total including 8 ms hand-off, one step per nonempty stroke.|No merge, extra guest finish, silent sample loss, late job continuation or unqualified tool. Failure clears preview and hits.|
|Recorded actions|Keep direct approved PC plugin.run and unaffected native-only actions. Retain unavailable legacy entries visibly.|Withdraw plugin recording, replay, composition and Batch including PC019, PC053, PC062 and PC118 workflows. No plugin action lookup or dispatch.|

|Partial path|Owner and prevention|Fixture|
|---|---|---|
|Hidden PC source survives undo|PC history already records visibility changes at plugins-photocraft/crates/engine-core/src/session/execute.rs:430. Require this same changed-ID list on every plugin step. Carry excludes those IDs at plugins-photocraft/crates/engine-core/src/session/history.rs:185, used on undo and redo at plugins-photocraft/crates/engine-core/src/session/history.rs:59 and plugins-photocraft/crates/engine-core/src/session/history.rs:107. The risk is bypassing that metadata.|F6|
|Refusal bumps revision|EC atomic batch at plugins-effectcraft/crates/engine/src/cmd/batch.rs:66 and FC edit_group at plugins-filmcraft/crates/engine/src/lib.rs:1374 already roll back. Both bump at plugins-effectcraft/crates/engine/src/cmd/batch.rs:108 and plugins-filmcraft/crates/engine/src/lib.rs:1456. FC also reconciles during rollback. Engine owners must bypass both with private reduction, including events and pending queues. PC must bypass prefix playback at plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938.|F5|
|Earlier files survive later failure|PC Actions and Batch owners must exclude plugin.run despite journal eligibility at plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:317 and plugins-photocraft/crates/engine-core/src/actions_record.rs:268. Recursively preflight before recording a step, starting playback or opening the first Batch input, well before plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:525 and plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:1377. Reject unknown or dynamic expansion too.|F7|

Keep journal metadata for direct history separate from Actions eligibility. While recording, refuse before
execution and mark the recording incomplete. At playback or Batch start disable the whole affected run.
Show “Plugin step unavailable in Actions and Batch. Run it directly.” No skipped steps or file promises.

## One conflict rule

Show “{Plugin} couldn’t apply {command}. {Reason}. Nothing changed.” Use “The target changed” for
a stale witness, “The document closed”, “Permission changed”, “Edit too large” or “Invalid edit” as applicable.
Never name inaccessible content. Offer **Run again**, **Choose scope…** when supported, and **Dismiss**.
Disable unavailable routes until reopened or approved. Only a user choice starts a fresh invocation against
current state, optionally with an explicitly narrower complete task. The plugin may suggest those choices
or give up. No silent subset, remapping, old output reuse or automatic retry.

## Falsifiers · 12 proposed fixture families, count

|ID|Fail the profile if this observation is missing|
|---|---|
|F1|During the 120-second owner job edit B, toggle view and queue status. All 500 keys land once and B survives undo. Edit L instead and no key lands.|
|F2|Edit then undo to the identical root, or delete and recreate the same numeric ID. Equal bytes still conflict by stamp. Close/reopen also refuses.|
|F3|Race overlapping writers. Only the first succeeds. Disjoint writers both land in order. Never accept a whole draft prepared before a competing Result join.|
|F4|Create group then move into it succeeds. Reverse order, reuse a gap or delete then use fails with no prefix. Reject an unauthorized derived sync.|
|F5|Inject failure at operation 7 and after normalization on every editor. Compare revisions, head, selection, history branches, dirty bit, pending jobs and event logs to pre-call values. All equal.|
|F6|PC visibility undo off. Split and hide source, then toggle an unrelated eye. Undo removes both outputs and restores source, preserving the unrelated eye. Redo hides source and restores both outputs.|
|F7|Nest plugin.run last in a legacy action with a bad second file. No first command, file open or output. Recording refuses before invocation. Direct approved run remains usable.|
|F8|With other budgets clear accept 2,048 keys, refuse 2,049 and 100,000. PC refuses any key. Accept 4,096 writes and refuse 4,097. Repeat at byte ceiling and one byte over.|
|F9|FC playhead changes selection without revision change. Selection edit refuses, fixed owner edit succeeds. Revoke or cancel immediately before swap prevents both, immediately after preserves completion.|
|F10|Finish adjacent strokes and undo separately. Escape or exceed hand-off budget and observe no step or preview. Uninstall before redo and check native pixels, unavailable references and blocked dependent export.|
|F11|Replace a linked FC group and compare IDs and offsets exactly. One offline member, clamped trim or unauthorized mate leaves all unchanged.|
|F12|Reopen PC float channels and clipped stack. Check fractional coverage, names, order and effective base. Reorder during capture or substitute the base and require conflict.|

## R44 disposition · 12 section verdicts, count

|R44 section|Disposition|Resolution|
|---|---|---|
|Decision|Revised|Scoped evidence, current publication head, F1–F3.|
|Native facts|Corrected|All revision meanings, grouped rollback, corrected FC push and marker sites and PC job site.|
|Ticket and apply|Revised|Ordered private reduction, stamps, ceilings, F4–F5 and F8.|
|Identity|Retained|Nonrewinding allocations and missing-pin redo, F2 and F10.|
|Reading and approval|Retained|D13b scopes and separate input grants, F9.|
|Vocabulary|Revised|No recipes, explicit replacement, channel and clipping limits.|
|Accounting|Revised|ID partition, omitted matches restored and screen discrepancy exposed.|
|Case walks|Revised|Keep AE063 and PC023 boundaries, defer PR010.|
|Jobs, strokes and actions|Block addressed in design|Scoped adoption, bounded stroke, withdraw guest playback and multi-file runs.|
|Native sequence|Retained|Qualify adapters before advertising profiles.|
|Fixtures|Revised|F1–F12 include visibility, refusal, lifetime and limit edges.|
|Amendments|Revised|Replace D04 freshness and author surface, retain D18 typed boundary, clarify D19 bases.|

Counts by disposition — 7 revised, 1 corrected, 3 retained, 1 block answered pending review.
Unverified — complete writer interception, counter and history fidelity, authority races, exact source and
pixel equivalence, reopen behavior, memory and timing bounds, accessibility, SDK usability and review agreement
on D19. No builds, guest runs, editor trials or fixtures executed. No release gate is claimed passed.
