# D39 · Astra's position on contract revision 3

> **Integrator note (Fable, 15 December 2026).** Astra co-lead pass A9 (Astra 6.3 Medium, Mac), returned 07:56 UTC.
> Astra's position as equal lead on contract revision 3: two request kinds (evaluation and change), 29 votes on five
> inputs, eight fixtures, three ranked assignments. Astra withholds implementation and release acceptance. Fable's
> position is owed in D04 revision 3; where the two differ, both stay on the page until a test decides. Its journey
> counts are walkthrough counts awaiting observation. Checked on receipt: no private paths, line lengths, links.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task A9 · plugins-home ed2af48 · plugins-effectcraft 212e73e0a0af ·
plugins-filmcraft 9a5b06ca4b9f · plugins-photocraft f488dbacd4bb · plugins-soundcraft 5497ed5a0b3b ·
wordcraft 26fd9123a6e3. Astra lead position, not reviewed; reading and arithmetic only.

Pins and input presence checked. EC, FC and PC denote the picture editors in the order above.
Dates, pins, versions, indices, citations, fixture and phase labels are identifiers. All quantities are counts
(including example settings and proposed limits) unless marked arithmetic or estimate. Costs are design counts
under stated assumptions. No implementation, compatibility, timing, qualification or release credit.

## Vote and boundary

Sign the following contract direction. Withhold durable writes, guest placement, live guest execution,
guest-absent delivery and completeness of the consumer list. No earlier objection closes on this text.

- Say what the consumer needs and who is allowed to supply it.
- Declare access before binding, then charge the actual work.
- Keep results private until checked and still wanted.
- Give one consumer one outcome. Only the editor can commit a change.
- Put units, meaning, deadlines and failure behavior in a family.
- Describe simple work as data. Add code only for behavior the declaration cannot express.

FOUNDATIONS.md, Start with an artist outcome, and D35-common-foundation.md §1 give the division of labor.
The kit owns shared decisions and dispatches family checks. The adapter translates native identities and hooks.
The editor owns truth, deadlines, history, recovery and each final consumer. A host without placements need
not implement placement storage. A shared optional frame can live in the kit without becoming mandatory core.
Use WordCraft as the unlike-host edit control and SoundCraft as the scheduling control before freeze.

## Exact replacement for D04-contract.md §1 begins

## 1. One guarantee, family-specific duties

**Common guarantee**

- **Capture.** On its owning path the host issues a ticket for one consumer. Fix the entry and package digest,
  principal, grant generation, request generation, accepted revision, target identity and typed demand.
  Refuse if unavailable, disabled or denied. Evaluation delivers a result without changing history.
  Change proposes an operation for one host transaction and one undo step.
- **Declare and resolve.** The kit checks a static declaration against frozen values or admits a bounded
  planning call. A cached declaration needs the same eligibility and dependencies. Declare every allowed read
  and write scope before binding. The host binds actual immutable inputs within that scope. Each additional
  round declares before binding and has its own checked loans, admission and finite limit. Reject undeclared,
  missing, unsupported, cyclic or excessive work. Never infer success from a failed dependency.
- **Admit and run.** Seal actual identities and transitive dependencies per output, the schedule, resource
  bounds and deadlines. Charge every stage before use, including preparation, transfers and retained work.
  Refuse with the limiting resource and required amount if no legal schedule fits. Never silently reduce
  quality or scope. Execute privately on permitted threads. A trap, timeout, loss or cancellation bars success.
- **Check and publish.** Validate type, bounds and completeness for an explicit demand. No vacuous coverage.
  On the consumer path the host atomically rechecks current authority, identity, revision, demand, open consumer
  and cancellation and hands over the whole checked result once or refuses. Check eligibility at cache lookup,
  cache insertion and device submission too. No rejected dependency may seed a successful downstream cache.
- **Settle.** Each ticket ends exactly once with success or a named reason. Shared work settles each waiter
  independently. Cancellation closes publication immediately. Retire loans and charges only when work retires.
  Stopping a worker cannot retract accepted work. A fallback is distinct from success and never counts as
  fresh evidence. A prepared schedule also settles its lease once and issues a separate outcome per unit.

```text
capture -> declare -> resolve -> admit -> run -> check -> publish once
    any failure including host refusal -----------------> discard with reason
```

**Family duties**

A family defines demand, revision, read meaning, cost units, execution, completeness and hand-off.
A profile versions the exact choices at a port. An adapter must reject combinations its engine cannot honor.

**Raster tiles, pull evaluation**

- Capture an immutable snapshot, placement occurrence and exact pin, bound profiles, region, scale, quality
  and layout. Read parameter values from that snapshot at effect time. Preserve origin, planes and alpha.
- Declare graph and port reads with temporal basis, range, stage, edge and reach. Evaluate ceilings before
  access. Resolve picture, decode and stage per read under D13a. Only an explicit program may request bounded
  probe rounds. Admit declared reductions separately before reading. Seal the expanded graph, actual sample
  identities and closure. A decode change invalidates every dependent result even at the same timestamp.
- Bound peak live CPU and device bytes, new bytes, cumulative device work and workers per §3. Wait for release
  only where permitted, retile without losing coverage or resetting cumulative charges, or refuse.
  Kit workers run host kernels and host-dispatched shaders. Guest kernels use checked lent tiles.
- Require valid layout, extent, finite values and complete requested tile and plane coverage before hand-off.
  Check the occurrence still exists with the same pin and profiles and the snapshot is still wanted.
  Only the named consumer gets the render. No tile enters undo. On discard only an explicitly marked stale
  preview may remain where allowed. No fresh analysis, adoption or delivery from it. Stop affected exports.
- Keep immutable queued snapshots distinct from live revisions. Revalidate the queue item's own closure and
  current authority at execution and hand-off. A live edit alone does not cancel it. Guard the final durable
  output set as a unit including sidecars. Revalidate private Job choices by review generation at adoption.

**Audio blocks, prepared evaluation**

- Off the live path capture and admit a pinned instance per independent chain and consumer continuity domain.
  Fix channel layout, rate, maximum frames, automation grid, latency, tail, pre-roll, reset rule and fallback.
  Reserve memory, bounded work per block and aggregate deadline share including other chains and fallback.
  Refuse the live offer if the host cannot bound the path. Offline work may wait under its own limits.
- Prepare through Admit once per lease. At each unit bind only predeclared, preallocated views, check actual
  length and tag with lease generation, absolute content position, loop round and sequence. Run privately.
  Require exactly the requested finite frames per channel and equivalent output across legal block cuts.
- At mix hand-off compare the expected unit and current eligibility generation under the host's ordering rule.
  Revocation, rate or routing changes must invalidate outstanding units. Advance state only on accepted
  continuity. After a gap or seek reset and pre-roll or refuse. Discard late state and invalidate successors.
- No waiting, allocation, locks, host calls, guest RPC or unbounded work on a live callback. Use qualified
  bounded host processing or ready admitted output. On miss consume the declared latency-aligned dry signal
  or silence, count and report failure off-thread. Never certify that substitute for bounce. No undo.

**Structured edits, change**

- Capture document identity, base revision, stable anchors and expected values, principal, protection generation,
  tracking policy, allowed projection and exact operation scope. Resolve only authorized immutable context.
  Bound input, proposal expansion, time and history cost. Queue only off live paths. Run a bounded turn.
- Validate the entire typed diff, ranges, references, lengths and actual effects against scope. An insertion
  has an explicit point demand even when it consumes no existing content. An empty proposal makes no history.
- Inside native apply compare all preconditions again, enforce protection before and after, and record
  principal, entry and digest on success. Conflict, refusal or invalidation leaves no change or history entry.
  Give notice. No clamping, implicit remap, partial edit or automatic retry.

**Host duties across families**

Route every consumer under §2. A placement state is ready, pending, failed with reason, missing, off, denied
or stale per occurrence × evaluation generation × route. Never key it solely by plugin or placement.
Keep live diagnostics distinct from saved meaning. A host without an occurrence reports on the request itself.
For every family, queued work retains its own immutable closure and rechecks current authority. Every writer
guards the entire durable set including sidecars. Every private choice rechecks its review generation at adoption.

## End replacement

### Conservation check against D04-contract.md r2 §1

| Old obligation | Disposition and distinguishing workflow |
|---|---|
| Pure render, no undo, change through session | Keep purity for raster pull, move session to change. Stamp uses both. |
| Capture thread, authority, generation, consumer | Keep common. Closing a pane retires only its waiter. |
| Snapshot, occurrence, demand, effect-time values | Move to raster. A keyed radius differs at adjacent times. |
| Plan or cache, declare before any input | Keep ordering, add static equivalent. Glow expands to identical reads. |
| Graph, basis, stage, edge, actual decode, probes | Move to raster. Replaced footage at equal time misses cache. |
| Sealed graph, closure, sample ids and all budgets | Move units to raster, keep sealing. Split tiles share the cap. |
| Wait, shrink, refuse, no quality loss | Move scheduling to raster. Export cannot drop a border. |
| Workers, host kernels/shaders, lent tiles | Move to raster. A trapped tile remains private. |
| Private run and all failure exits | Keep common. Lost device never hands over its partial output. |
| Layout, extent, finiteness, coverage | Move to raster. Missing last tile fails. |
| Grant, pin, occurrence, snapshot, cancel, open, once | Keep common plus raster. Deleted placement loses race. |
| Changed dependency invalidates descendants | Keep common plus decode rule. Post-effect expression fails too. |
| Lookup, insertion, submit, publish checks | Keep common. Revoke after lookup prevents next submission. |
| Live versus queued dependency closure | Keep raster and apply to any queue. Live trim leaves queued cut intact. |
| Shared execution, independent settlement | Keep common. Closing preview leaves authorized export alive. |
| Durable set, reviewed Job generation | Keep for all writers and Jobs. Lost sidecar or superseded choice stops. |
| Cancel now, reclaim later, accepted work survives | Keep common. Device loan remains charged past worker exit. |
| Stale marking, no fresh derivative, exact recipient | Keep raster. Stamp cannot consume stale canvas. |
| One transaction and undo, no tile undo | Keep common plus families. Multi-field change undoes together. |
| All placement states on all axes | Keep host duty. Viewer ready while writer fails. |

No r2 protection removed. The exclusive plan-or-cache mechanism goes away for static Glow only after the same
expanded graph, reads, eligibility and cost trace compare equal. A spelling change is no proof of equivalence.

## Request model and evidence

Two kinds by consequence, evaluation and change. Two evaluation schedules, pull and prepared stream.
This yields three legal execution forms, no streaming mutation. A change ticket has its own required fields.
A family answers what counts as complete. Profiles answer what each port means. A schedule answers when.
A Job is orchestration over these, with one parent budget, cancellation and review generation. Stage chunks
privately, check each step and recheck the whole set at final publication. For long edits prefer one final
proposal. Refuse grouped incremental mutation without isolation and rollback. Never undo intervening user work.
The first picture author sees source meaning, parameter and recipe, no ticket, schedule or profile registry.

- D36a-soundcraft.md §§4,9 and D37-common-life-cycle.md §3 require a real stream protocol.
  plugins-soundcraft/crates/playback/src/callback.rs:686 shortens a block at loop end.
  Arithmetic: 32 / 192000 seconds ≈ 0.167 ms for the entire callback. A millisecond tick cannot police it.
  D32-sound-timed-data.md §§0,2 describes worker mix-ahead in EC and FC. Do not prescribe a callback runtime.
- D36b-wordcraft.md §§3,9 and D37 §2 require a real change ticket. Inspect wordcraft/crates/doc/src/position.rs:60,
  wordcraft/crates/engine/src/session/query.rs:69 and wordcraft/crates/engine/src/cmd/protect.rs:447.
  Path survival does not prove target survival. A sibling insert can preserve the index and change its meaning.
- D36c-anicraft.md, Freeze demands, distinguishes previous exposure from previous drawing. Address domain,
  phase and cycle belong to the key profile. D36d-vectorcraft.md, Geometry result and admission, needs a static
  key and typed ordered pieces with bounded expansion. KeepInput is a positive result, never a missing output.
- D36e-graphs-scenes.md §8 needs a typed upstream result address including instance, port, stage and version.
  Seal dependencies per output. Reject cycles or missing producers. Charge local steps and the parent closure.
  No extra global geometry or text state. A new native edge grammar must qualify before offering that slot.

## Votes

A = accept, C = accept with the quoted replacement, R = reject, O = open.
Vote counts cover numbered decisions below. Headings and subtotals add no votes.

### D37-common-life-cycle.md §6, both tables

- Duties C. Replace with the family duties above. In particular replace “Callback, in process” with
  “Qualified bounded host path or already-ready admitted output.” Replace “Partial” with
  “Discard the entire failed unit and distinguish substitution.” A frame count alone misses late state.
- Conservation C. Replace with the conservation check above. An occurrence pin does not encode effect-time
  parameter resolution. Empty range insertion is a valid typed demand. The written table omits worker bounds.

### D28-authoring-ladder.md §7, in order

1. C. “Declare may invoke only an exported planner within bounds. A reducer proposes against an immutable
   base. Conflict ends the ticket. A new invocation needs fresh intent. Job steps stage private chunks,
   choices or a proposal. Only final guarded adoption mutates history.” D15-ui-session.md §2.6.
2. A. Static evaluation against frozen parameters by default, optional exported plan or valid cache.
3. C. “Declare port basis, range, stage, edge and reach where meaningful. Freeze allowed projections and
   reduction and state dependencies before guest access. Bind actual reads within them and seal observations.”
   A reducer may select a subset at run time per D28 §1. Require prebound projections for the first version.
4. A. Reject evaluated ranges above the declared ceiling.
5. C. “Charge and admit each named reduction before execution, then bind its checked answer. Only explicit
   programs can request bounded probe rounds. All rounds debit the same parent.” No free histogram pass.
6. C. “Report reference-size estimates and proven bounds in offers and at placement. Refuse a specific
   demand on proven impossibility. Recompute actual live overlap, transfers and work at admission.”
   An expensive cold full-size run says little about a resident crop.
7. C. “The limit is cumulative input visits per step. For a direct uniform footprint, arithmetic at UHD gives
   268,435,456 / 8,294,400 ≈ 32.36 visits per pixel. Five equal reads allow six taps each before other
   charges. Count repeated visits, halos, copies and remaining passes. Enforce the integer total.”
   D28 §4 gives a useful lower bound. A varying footprint cannot be checked by rounding that ratio.
8. C. “Start with declarations and host recipes. Add a typed Node for custom computation, a Reducer for
   bounded turns, optional plan for dynamic reads, or a prepared instance for continuous evaluation.
   They share validation and admission. Expose only supported constructs.” No blanket state-stream offer.
9. A. Resolve after evaluated declaration or guest declaration for that round.
10. C. “Keep D28-O1 open until the twelve SDK examples lower to typed bounded expressions with explicit
    cost and a tier each. Start with constants, parameters and checked unit arithmetic. Admit clocks,
    switches, seeded noise, charged reduction values and record channels only with determinism, range and
    dependency vectors. No loops or implicit reads.” A record channel also needs D22 qualification.

Adopt declared-first as a path to the same sealed execution. D28 §§2,7 counts two basic cases needing plan
among 300 classified workflows, with 143 on the basic render axis. This supports optional planning on paper.
It establishes neither an exhaustive language nor a speedup. Reopen the vote on the blind classification test.

### D35-common-foundation.md §7, first five against D19-placement-record-r2.md §2, then §3

1. C. “Keep semantic_profile as an immutable identifier for one complete registered result contract,
   including the chosen port meanings, conversions and result features. Offer a durable binding only if
   pin, constraint and profile uniquely reconstruct it without current offer preferences.” Compute BoundShape
   at binding. Do not serialize an arbitrary new map now. A digest alone cannot tell which host choice won.
2. C. “D22 uses a versioned key space with typed points and extents, including static, discrete occurrence,
   timeline, stream and anchored flow where offered. Compare only within a space. Record generic invalidation
   plus specific cause.” D36c's held drawing needs separate authored and occurrence domains.
3. C. “Stamp the typed source identity and content, extent, mapping where applicable, producer contract,
   observed stage and resolved dependencies per output.” A changed graph producer or decode can keep
   identical time coordinates. Keep existing rendition evidence within the raster stamp.
4. C. “Constraint versions define implicit ports. Store explicit remappable targets in Slot.refs and authored
   values in native lanes. Add no opaque binding edges.” D19 r2 already dropped the cited union. Ref and
   Lane alone do not cover graph output ownership. Require a new carrier for new edge grammar.
5. R. The cited fallback union is absent in r2. A shape-keyed saved result omits occurrence, revision,
   authority and custody. Two queued cuts share a shape. D20 verification or explicit native adoption is
   required. Unavailable live placements stay inert with marked previews where allowed.
6. C. Replace the match rule with the following text. D35 §3 actually enumerates six steps.
   “Match without guest execution per entry, slot and document context. Check core and wire compatibility
   including major and minimum minor, then kind and constraint versions. Find the first complete legal tuple
   in declared port and preference order, with stable conversion tie-breaks. Require compatible versions on
   every axis, roles, stages, edges, schedule, cross-port rules, result features and document predicates.
   Allow only explicitly specified, qualified conversions including intermediate semantics, bounds and cost.
   Check limits, supported permission scopes and compute route. Report unavailable convenience features
   with the declared note. Reject result-affecting uses. Return the exact binding or named reasons.
   On reopen require the saved contract exactly or preserve inert pending review. Never infer consent.”
   Example: input prefers A then B, output supports B only, operation requires equal signals. Try B/B.
   Per-port greedy choice fails. Round-trip identity alone does not prove an intervening blur is equivalent.
   Bootstrapping without a document yields conditional availability only. Recheck at actual use.

**Saved placement verdict. No change to the D19 r2 wire grammar in this vote.** Keep native lanes plus
stub, registered profiles and explicit host edges. No tier, ticket, lease, execution state or choice map
in the stub. This restricts offers. If two result meanings share the same recoverable tuple, withhold both
ambiguous durable bindings until distinct registered profiles or a separately voted format revision exist.
D22 record keys and D20 evidence are separate proposed format work. D19 §§4,9 still block all durable writes.
R27-storage-review.md §§8,10 challenges missing-package editing. Preserve unknown lanes read-only. Require
a declaration table revision if offline editable placeholders cannot be reconstructed and that feature is needed.
Never claim lossless lane-to-opaque conversion. A8-O1 remains open at
plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:339 for direct single and stack transfer.

### R03-simplification.md §§2,6, revisiting V7

1. C. “Keep Declare as a state, make planning optional, prefer declared reductions, retain bounded program
   probes and all four eligibility checks.” A key formed before revoke cannot authorize later submission.
2. C. “Spell Local, Source and SourceAt on typed ports, specify stage and edge once per port and make
   exactness visible. Preserve all five wire bases and quotas.” Source ordinal zero may differ from Current.
3. C. “Keep versioned slot rules, stable port ids and explicit host references. Reuse logic through separate
   registrations when constraints differ.” A named constraint alone cannot remap a chosen layer.
4. R. A native differential control can skip the same writer branch. D04 §2 and R11-release-review.md,
   P0 route census, require a positive list and branch-specific receipts, including source and refusal cases.
5. C. “Aggregate current badges from per-occurrence, generation and route outcomes. Persist no diagnostic
   as truth.” A succeeding preview cannot clear a simultaneous writer failure.
6. C. “Keep native authored lanes and the r2 stub, including retired ids, scoped references, held constants
   and profile versions.” Undo alone cannot preserve retired identities after reopen. R27 §5.
7. O. Run the signed D13b-runtime-permissions.md §7 comparison for planning, session and tile workloads,
   cancellation, memory recovery and entitlements. Choose topology per qualified route. Recipes need no
   guest runner. No inference from interpreter median alone. D17-capability-audit.md, Three claims to withdraw.
8. C. “Teach node, session and asset as starting points. Register only qualified contracts. Expose the
   prepared protocol for stateful entries.” A pure node cannot represent a delay line.
9. A. Six active families per D13b §4, retain exact operation scopes, split directions and reserve the rest
   with binding refused. No ambient development grants.
10. A. Cut third-party native execution from this offer. Keep host kernels, validated shaders and guarded
    guest kernels subject to qualification. An unsupported codec remains unavailable.

V7 still backs the first two priority changes with the above qualifications. Reject replacing checks and
the census with native parity. Recipe simplicity removes a guest crossing, never a consumer obligation.

### R20-capture-review.md §§4,7

C. “For guest-absent delivery only, require a qualified closed deterministic profile, fixed reservation,
fresh state per call, no host calls or unframed observations, no guest-visible device, model or package-code
answers. Bind one ordered, length-framed, domain-separated digest per output sample to every plan and run
message including headers, arguments, defaults and order. Bind payloads by verified D21 identity. Require
a host regenerator per field and an independently verifiable call sequence. Rebuild without the guest.
Refuse unknowns or mismatch. Verify the actual saved output and route, current eligibility and final custody.
Issue a new reuse receipt.” Empty transcripts prove nothing for recipes. Require independent graph evidence
or refuse. Do not tax ordinary preview or the live callback. A trimmed fade defeats selector-only hashing.
An unchanged transcript with replaced output defeats transcript-only verification. Keep delivery blocked.

Vote counts by group, order A / C / R / O.

| D37 | D28 | D35 including match | R03 | R20 | Total (arithmetic) |
|---|---|---|---|---|---|
| 0/2/0/0 | 3/7/0/0 | 0/5/1/0 | 2/6/1/1 | 0/1/0/0 | 5/21/2/1 = 29 |

## One project, three steps

Use QUALITY.md, Keep the first plugin small, and R09a-first-plugin-recount.md, Stage comparison and Minimum
for edit and preview. These are guide sketches. No syntax, command, slot or installation is claimed to work.
Compare the same algorithm with explicit D04 planning on the same backend. Count logical full image passes,
bulk boundary copies and guest-to-host calls separately from host dispatches. Count validation too.
Start on a configured host with a compatible selected input, local enablement and preview target already set.
The package id stays fixed. Every revision has a new digest. Keep Glow present and add sibling entries so
the still host can keep using Glow and the command. No automatic pin replacement or inherited extra access.

### Glow

Scaffold the picture template. Edit one source file. Press Preview once. No second file, build step, port
list or permission syntax. Template displays source meaning inline. The following is the whole edited example.

```text
effect Glow(source: SceneLinearPremul, radius = 24 px in 0..200 px)
    return add_light(source, blur(highlights(source, 0.8), radius), 1.0)
```

- The template supplies ids, pin tooling, registration, labels, radius slider, tests and local preview target.
  The kit expands the recipe to a typed host graph and displays its declaration, cost and diagnostics.
  Fix linear sRGB primaries and D65 white, premultiplied float RGBA, current BeforePlacement, full-resolution
  pixel units and clamp spatial edges. Require a named kernel revision. For this fixture threshold on straight
  linear luminance, zero contribution at zero alpha, blur selected premultiplied light separably, preserve
  source alpha and mask added light by that alpha. Specify coefficients, rounding and scale in the test vector.
  No inferred conversion. Incompatible signal, extra planes or unsupported radius fails before execution.
- EC needs a layer seam on both walks, effect-time radius and disk-hit invalidation.
  See plugins-effectcraft/crates/ui-egui/src/frames.rs:2152. FC needs clip registration, correct lane clock,
  no shortcut past the stack and separate direct-byte proof at plugins-filmcraft/crates/export/src/pipeline.rs:288.
  PC needs a static smart-filter parameter, checked stage refresh and cache provenance through composition at
  plugins-photocraft/crates/compose/src/content.rs:286. Reject CMYK, Lab and any unqualified RGB mapping.
  D04 §2 and D06-effectcraft.md, D07-filmcraft.md, D08-photocraft.md, respective consumer discussions.
- User enables the exact local package. No additional access. An off entry says off. A missing slot says which
  input is required. Development still requires authority. A new digest is reviewed separately from Preview.
- CPU reference route, resident compatible input, whole planes, positive radius. Counts: four compute passes
  (threshold, horizontal, vertical, add), one final finite scan plus coverage metadata, four kernel dispatches,
  zero guest calls, zero boundary copies. Arithmetic: five traversals including validation. Writes to scratch
  are real. Ping-pong two scratch planes then write private output, conservatively reserve all three plus input.
  Same passes and scratch as explicit graph, one fewer planner call on an uncached single-plan comparison.
  No speed claim. Display conversion, decode, composition, transfer or tiling costs require separate receipts.

### Grow the project into TemporalGlow

Add a Node and feed its output to the same Glow recipe. The template supplies a checked tile loop, package
registration and constant-input, cut and stale-decode tests. Author writes the new port and point calculation.

```text
window = source.local(-2..=2, stage=BeforePlacement, edge=RepeatBoundary, reach=0)
mean = kernel(window, p => sum_premul_in_order(window, p) / 5)
return Glow(mean, radius)
```

- Five presentation positions around effect time, ordered by local offset. Accumulate all components in a
  specified order and precision. No retiming by source ordinal. Repeat only legal boundaries. A missing decode
  fails. D13a-temporal.md, Edges, prefixes and cache. The kit derives five needs, bounds the prefix expansion,
  accounts for overlapping windows and retires at last use. No probe or broad media permission.
- EC must evaluate the same occurrence prefix at each local time including nested clocks. FC must resolve
  sequence and clip mapping, reverse and holds with actual decoded support. Refuse unsupported ramps.
  PC must refuse a still or unsupported video layer before work. D08-photocraft.md PC-G9 requires stored
  snapshots and a real temporal resolver before enabling video. Repeating one still five times is a failure.
- User reviews the new digest and compute route. No extra access for this declared input window. No silent
  substitution of a cheaper route. An unauthorized peer or external source cannot join the window.
- CPU guarded tile route with resident inputs and one guest invocation per tile. At UHD, arithmetic with
  256 × 256 tiles gives 15 × 9 = 135 invocations. Five input copies and one return per tile, zero guest
  host calls. Arithmetic: 810 plane-tile copies, 6 × 8,294,400 × 16 bytes = 759.375 MiB for packed RGBA32F.
  Counts exclude padding and any runner relay. A second full relay adds the same amount. Reserve that separately
  or refuse. Five inputs plus mean are already that many resident bytes before staging or Glow.
  One mean pass, one checked return scan, then Glow's five traversals gives seven by arithmetic. Count the
  scan separately even if later fused with copy. Four host kernel dispatches remain. No full-frame guest span.
  Five logical prefix requests can expand further. Compare explicit plan on identical cuts, copies and fences.
  This is a costed candidate, not an admitted run. A device version must charge the whole graph including Glow.

### Add an undoable command

Author adds a reducer for the selected Glow's unanimated radius, with explicit projection and write scope.
It shares the package, schema and editor control. It cannot acquire authority by calling the effect.

```text
command HalveRadius(read=selected.Glow.radius, edit=selected.Glow.radius)
    require static and writable
    return replace(target, expected=radius, value=radius / 2)
```

- Template supplies event wiring and refusal tests. Kit issues a scoped target handle, freezes old value and
  base, checks range, actual field effects and authority at stage and commit. No selection-wide document dump.
  User may decline document.read or document.edit at enablement. Decline leaves the command unavailable,
  Glow usable under its own valid authorization. Require invocation intent, never request file access.
- EC must gate native dispatch and guard overrides at plugins-effectcraft/crates/engine/src/session/dispatch.rs:10.
  FC must add the missing gate at plugins-filmcraft/crates/engine/src/lib.rs:1098 and commit to the same clip.
  PC must gate plugins-photocraft/crates/engine-core/src/session/execute.rs:118 and replace the exact filter
  with invalidation in the transaction. No index-only lookup. Reject linked, locked, keyed or ambiguous values.
  D13b §4 document.read and document.edit, D15 §2.6. Native refresh is a separate evaluation.
- Denied before access has zero turns, copies and edits. Otherwise one bounded reducer turn, one projection
  copy in and one diff copy out on the single-boundary route, zero guest host calls, zero image passes.
  One guarded native transaction on success. Replace the target during the turn or revoke before commit:
  zero applied edits, zero added undo, preserve the user's edit. History snapshot and refresh cost is native
  and unpriced. An immediate fresh Glow preview adds the full Glow route above.

### Recount by stage

Counts below are proposed guide concepts / actions, incremental for additions. Include enablement and testing
outside the configured edit loop. Each author action is an explicit guide operation. No literal CLI required.
R09a's baseline is a ten-parameter colour task. Use that same task as a separate paper control.

| Stage | R09a R03 | Proposed colour | Glow | Add temporal | Add command |
|---|---|---|---|---|---|
| Setup | 0/2 | 1/1 | 1/1 | 0/0 | 0/0 |
| Edit | 11/2 | 3/1 | 3/1 | 5/2 | 4/2 |
| Preview or invoke | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| Test | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| Enable and consent | 1/2 | 1/1 | 1/1 | 1/1 | 3/3 |
| Package and install | 0/3 | 2/2 | 2/2 | 0/2 | 0/2 |
| Total arithmetic | 14/11 | 9/7 | 9/7 | 8/7 | 9/9 |

Count the template once, then input profile, parameter schema and calculation. Colour control uses the same
named profile and ten fields in one schema with a host colour calculation. Require identical parameter meaning
and lowering or withdraw that control. Preview target, fixture suite, enablement, digest packaging and install
complete the Glow inventory. Edit plus preview is four concepts by arithmetic. Supplied profile, radius range,
threshold, strength, edges and precision are inspectable choices even when supplied as defaults.
Temporal adds local window, stage, edge, reach and tile arithmetic in two edits, time selection, window test
and digest review. Command adds projection, scope, precondition and proposal in two edits, target invocation,
conflict test, digest review and two scoped decisions. Rerun package and install without new concepts.
These are walkthrough counts, not observed learning. If registration, signing, SDK choice or extra consent
is required in the first loop, recount. A fresh author must also try disable, save, reopen, upgrade and rollback.
Today durable save stops. Later require exact reopen or inert preservation, explicit upgrade and reversible pin
and lane restoration. Never count an unperformed step as a success.

## Agree these fixtures before rewriting chapters

Eight fixture definitions, no results. Keep a positive twin for each. Observe at the actual consumer.

1. **Missing tile.** Duplicate the penultimate tile instead of the last, keep total count and byte length.
   Reject incomplete coverage, no fresh cache or output. Catches length-only validation.
2. **Late audio.** Split at loop end, delay the worker beyond mix, change rate and return the old answer.
   No wait, counted aligned fallback, no stale state on restart. Compare timely output across block cuts.
   Catches a blocking receive or reuse of a late delay line.
3. **Stale change.** Insert a sibling at the old index while a proposal waits. Also run unchanged with half
   protected and separately with denied access. No plugin history or partial edit. Valid twin undoes once.
   Catches clamping and protection checked only on entry.
4. **First Glow.** Fresh author, configured eligible host, one edited file, one control, one Preview.
   Compare against explicit graph on translucent borders and incompatible inputs, including actual passes,
   transfers and authority. Reject a hidden conversion, extra pass or generated grant.
5. **Temporal identity and cost.** Reverse a held clip, replace a decode at the same time, and compare local
   versus source windows. Require correct invalidation. Tile a five-frame nine-tap device request at UHD.
   Arithmetic: 45 × 8,294,400 = 373,248,000 visits exceeds 268,435,456. Reject per-tile counter reset.
6. **Independent consumers.** Share preview and queued work, close one, edit live, then revoke at each gate
   in separate runs. Keep the independently eligible cut only. Trace EC disk, FC direct bytes and PC surface.
   Catches one shared cancellation flag and a cache-key-only gate.
7. **Saved meaning.** Change preference order, remove a conversion and copy a stack with same-looking ids.
   Require original meaning or inert preservation, scoped references and no early refresh. Catches first-match
   rebinding and blind clone. Include an absent-package lane with ambiguous choice ids.
8. **Delivery custody.** Trim only the layer end, alter run arguments, substitute equal-size output and drop
   a sidecar in separate arms. Refuse reuse or commit and retain prior set. Catches selector-only capture
   and transcript verification that never checks the writer's actual bytes.

## Propagation queue

Against D04 r2 at ed2af48 and the named draft sections. Phase names follow R11-release-review.md,
Ordering and first falsifying evidence and Rollback and phase verdicts. Earliest block means the first claim
that cannot pass, not a dependency on implementing every later feature. D11 owns phase and rollback edits.
Numbers after F refer to fixtures above. Each check belongs to a reader independent of the named owner.

- **Outcome and consumer identity. Earliest P0 route evidence.** Kit contract owner updates D04 §§1–2,
  D06–08, D17, D21, D23, D10, engine and spine. Redraw lifecycle, waiter and writer diagrams, replace the
  single raster sentinel example with native branch controls. Keep source paths and positive rows. No placement
  bytes change. Revisit cache keys and receipt schemas. Independent sink reader traces F1/F6 at P0, real
  authority at P1/P2/P4 and complete custody at P5. No P0 dependency on production authority.
- **Static declaration and admission. Earliest P1 EC preview claim.** SDK owner updates D04 §§1,3–6,
  D09, D13a/b, D14, D28, sdk, limits and generated examples. Redraw planner and memory schedules for Glow
  and TemporalGlow. Keep plane arithmetic and actual wire bases, retire mandatory guest planning and inferred
  speed. Package descriptor and digest may change, no tier in saves. Independent performance reader compares
  F4/F5 to explicit plans at P1, P2 and P4, off-time at P7. Keep A3-O2/O3 open.
- **Typed demand and binding. Earliest P1 provisional offer.** Binder owner revises D04, D13a, D16,
  D19, D22, D35, kinds and persistence. Redraw offer and saved-owner diagrams with B/B and held drawing.
  Keep pins, constraints and lane evidence. No D19 grammar change. Version any changed manifest or D22 key.
  Independent format reader runs F7, P2 wire vectors, P3 carrier and old-writer refusal, P4 PC transfer,
  P6 release compatibility and P8 derived adoption. Keep M1 and A8-O1 open.
- **Change and Job isolation. Earliest P1 disposable consent claim.** Session owner revises D04, D13b/c,
  D15, D19, D22, D36b, permissions and UI. Redraw command and Job undo diagrams with radius and protected
  sentence. Keep native command observations. Review history provenance and Job checkpoint formats before
  any persistent use. Independent editor reader checks F3 before freeze, P3 grant semantics, P4 PC apply,
  P8 adoption and P9 long Jobs. No grouped writes on unsupported snapshot hosts.
- **Prepared schedule. Earliest P0 if claiming complete route census.** Audio owner revises D04 §§1–4,
  D13b, D24, D32, D35 and D36a. Replace universal callback diagram with worker and callback paths, add
  live insert and offline bounce. Keep period arithmetic and mixer paths. No lease saved. Any persisted
  automation or transition group requires separate carrier review. Independent audio reader checks F2 before
  shared freeze. Actual live offer blocks P9 only. P7 clock activation still needs its native proof.
- **Capture and durable hand-off. Earliest P3 if saving reuse evidence.** Delivery owner updates D04, D20,
  D21, D23, persistence, L-031 and D11. Redraw capture and commit diagrams with trimmed fade and sidecar.
  Keep R20 channel census, retire selector sufficiency. Version capture, receipt and journal separately.
  Independent writer reader checks F8 and crash recovery at P5. Defer missing-guest delivery until P7
  evidence or later. Omit the feature entirely from earlier exit criteria.

Integrator records both votes and dissent on the upstream QUEUE row, links affected briefs, examples, reviews
and LIMITS entries, then fans out against one candidate pin. Keep unrelated work moving. Split K-19 wire,
carrier and release evidence. Move PC-N5 ahead of PC-P7. Use disposable X5/X6 before later dependencies.
Reconcile the same end-to-end cases before promoting claims. On failure retain r2 as baseline, isolate
disposable state, preserve old-reader fences and mark candidate-only conclusions superseded. No silent migration.
See QUALITY.md, When a shared decision changes, and R11, Patch graph and schedule.

## Expected differences with Fable, pending his text

- If a third top-level request is proposed, try F2 with independent consumers and a reset. Split the kind only
  if publication rights or settlement cannot be represented by prepared evaluation without exceptions.
- If arbitrary BoundShape is saved or result-changing uses remain optional, try F7 after preference reversal.
  Require a format vote only for a necessary offer with no unique recoverable profile. Never silently rebind.
- If a reducer retries on conflict, try F3 with a new sibling of identical text. A changed target needs new intent.
- If a recipe's static bound is called admission, compare F5 on cold and resident routes and F4 at two radii.
  Only an exact schedule under current limits can authorize execution.

## Next assignments through Fable, ranked

1. Can one prepared evaluation rule close every stale-state race on a short loop and a worker underrun?
   Inputs D36a §§4,9, D32 §§0,2, D37 §3 and F2. Return two ordered event traces including revoke, reset
   and state retirement. Decides schedule versus third kind and whether any live route can be offered.
2. Can two necessary result meanings collide under the unchanged r2 tuple?
   Inputs D19 r2 §2, D35 §§3–4, R27 §§8,10 and F7. Return one Grain binding pair, a changed-offer reopen
   and an absent-package copy with exact fields. Decides profile restriction versus saved grammar revision.
3. Can the same declared graph and explicit plan stay equivalent at the admission boundary?
   Inputs D28 §§4–7, D04 §3, D13a Edges, prefixes and cache, R09a Minimum and F4/F5. Return one paired
   cold/resident ledger for Glow and its temporal extension with calls, copies and last readers.
   Decides mandatory declaration vocabulary, reduction charging and early refusal wording.
