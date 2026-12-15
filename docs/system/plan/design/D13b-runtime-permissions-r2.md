# D13b · Runtime and permissions (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D13b-r2, returned by 08:12 UTC. Revision 2 of
> [D13b](D13b-runtime-permissions.md): six permission families and gate locations per editor. Reviewed in
> [R13e](R13e-permissions-r2-walk.md): 14 dispatch routes skip the cited gates and every gate today is a convention.
> Revision 3 is running. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is
> in the [queue](QUEUE.md).

15 December 2026 · Task D13b-r2 · Pins: plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-extensions `7c9c70be34e1`, committed design base `ed2af48`.
Sol Medium draft, revision 2, not reviewed; source reading and arithmetic only.

## 1. What a plugin may ask for

The API 4 base offers six permission families. The previous inventory listed 13, including seven reserved
families. A typed capability parameter declares a ceiling and a plain-language purpose. The SDK derives
the manifest from that signature and verifies it against the packed entry. Each grant binds one entry in
one immutable installation, app and profile. Direction, target, fields, time, destination and lifetime
are parts of its scope. The same host gate evaluates every scoped operation. Entry signatures below
are proposed SDK shapes.

| Request | What it permits | What Enable shows | Operation checked by the host gate | What the author writes |
|---|---|---|---|---|
| No grant | Own parameters and state, declared inputs loaned by the slot, own host-rendered UI | Entry and normal input roles in inspection. Enable without a permission sheet | Resolve the exact slot input, including stage, time and extent, before lending | Ordinary input, state and UI types |
| Document read | Read a bounded projection of document fields | Named target and fields, such as selected clip names and timing | Projection read before emitting any values | `Read<Selection<Clips>, NamesAndTiming>` |
| Document propose | Return a typed suggestion for trusted review | Which objects and operations it may suggest, with “Review each change” | StageProposal and reviewed hand-off; any inputs need their own read scope | `Propose<Selection<Layers>, Rename>` |
| Document edit | Return a typed change for one undoable native transaction | Target breadth and exact effect, such as “Rename selected timeline clips” | Admit and validate the resolved operations, then guard the actual transaction | `Edit<Selection<Clips>, Rename>` |
| Media read | Read named project media outside the slot's bound inputs | Item or binding, video/audio/metadata, ranges and stages | Before provider, cache or decoded-byte access and again before lending | `MediaRead<Clip, Audio>` with current resource and range |
| Files | Open picked bytes, list within an explicitly picked directory when offered, or publish an approved file set | Direction, purpose, resource ceiling and separate picker requirement | File broker admission, descriptor resolution and final write commit | `File<Read>`, `Directory<List>` or `FileSet<Write>` |
| Clipboard | Paste selected formats or copy validated payload on an exact gesture | Direction, types and “Only when you choose Copy/Paste” | Clipboard broker checks and spends the direction-bound gesture at transfer | `Clipboard<Paste, Text>` or `Clipboard<Copy, Image>` |

A proposal carries no commit power. Review displays the resolved diff. A trusted user gesture can authorize
that exact edit once, subject to current proposal authority, document protections and transaction checks.
An automatic commit requires its own Edit grant. A review gesture cannot enable a standing Edit grant.
Clipboard and File approval authorizes asking through the broker. Actual access requires the separate
trusted gesture or pick. Document metadata, project media and external files use different scopes even
when all three describe the same named footage. A live insert or explicit Job uses the same scoped grants.

| Removed from the base | Disposition and user-visible effect |
|---|---|
| `network` | Accept. Local package bytes, packaged assets and host-owned picks cover supported workflows. No guest or broker networking. |
| `local-service` | Accept. No localhost, sockets, service discovery or IPC with user processes. The kit's private runner protocol carries typed requests only. |
| `devices` | Accept. Editors own microphones, controllers and output devices. A placement may receive declared samples through its slot. PC093–PC095 controller workflows stay host-only. |
| `transfer` | Accept. Explicit file export/import uses the native file workflow. Live cross-app receivers and automatic forwarding remain unavailable. |
| `background` | Accept. A user-started Job has a bounded lifetime and Cancel. Ambient timers, launch hooks and plugin daemons remain unavailable. |
| `ui.replace` | Accept. Host-rendered plugin panels, overlays and tools cover the base offer. Replacement of native panels and their input ownership remains unavailable. |
| `native` | Accept. The signed runner would host Wasm. A polyglot native guest or unqualified decoder route remains unavailable; FC4 lazy multistream decoding stays partial (R38 §1). |

Each removed declaration, including an optional one, fails offer binding with its name and reason.
Unknown imports, including WASI, fail validation and linking. Processors receive sealed inputs and
have no broker calls during pixel or sample execution. Session and Job imports use a versioned list
of typed calls with explicit lifetimes and quotas. Unknown capability arguments, raw commands, paths,
handles and callback pointers cannot cross that interface. Development uses the same grant path.

## 2. One gate and the editor boundaries

The editor's trusted plugin coordinator owns installation, grant and consumer generations, the broker
and runner supervision. A process-shared store exclusion serializes durable decisions within a profile.
`Gate::check<Operation>` is the sole policy predicate. It takes a typed, resolved request, with all
target IDs, operations and transitive effects, plus origin, pin, consumer and lifetime. It issues a
sealed, operation-specific authorization bound to the inputs it checked. A native sink runs the same
predicate on current state at the actual hand-off. Multiple hand-offs call the same gate.

Make constructors and raw mutating/rendering implementations private to the host boundary. The scoped port
owns only an opaque principal and bounded snapshots. It cannot acquire a raw `Session`, mutable project or
document, unqualified renderer, writer or native-user token. Commands consume a move-only
`Authorized<Command>` for the resolved arguments. Private staging uses an authorized draft; mutation
and History require `Authorized<CommitDraft>`. Derived cache, textures, encoded input and adoption
use `Checked<View>` through the consumer-specific guard. Submitted work owns a lease through completion.
The check and the actual transfer/commit share a linearization boundary. Native-only work takes an
explicit, separately constructed host principal from trusted ingress. All live plugin dependencies
still need their own authority even when a native user starts the render or writer.

A direct registry handler, nested call, replay or background completion inherits the initiating principal
and per-operation scope. Resolve nested changes before any public commit, or validate every private step
and prove the whole expanded draft before making it visible. Stage independent native maintenance under
its own host intent. New routes get only these ports and handles; a missing proof cannot type-check.
Enforce privacy on project storage, registry handlers, hand-off wrappers and privileged constructors.
A module or crate boundary makes this a property of safe application code. Unsafe/native host changes
are part of the trusted computing base and need the same route fixtures.

| Editor | Command admission | Render and final consumption | Edit and Job adoption |
|---|---|---|---|
| EffectCraft | Replace ambient gate removal at plugins-effectcraft/crates/engine/src/session/dispatch.rs:10 and :85. Privatize the field at plugins-effectcraft/crates/engine/src/lib.rs:305. Route native folder/revert and keyboard work through explicit trusted intents, and UI-only invoke through plugins-effectcraft/crates/ui-egui/src/menus/invoke.rs:234. | Before plugins-effectcraft/crates/effects/src/plugin.rs:706 and cache/viewer consumption at plugins-effectcraft/crates/ui-egui/src/frames.rs:2152. Require checked view at plugins-effectcraft/crates/engine/src/session/render.rs:87 and the worker/writer starting at plugins-effectcraft/crates/engine/src/render_queue.rs:854. | Put the transaction guard behind plugins-effectcraft/crates/engine/src/session/edit.rs:12. Check async results at plugins-effectcraft/crates/engine/src/background/remote.rs:456 before delivery. |
| FilmCraft | Add required admission at plugins-filmcraft/crates/engine/src/lib.rs:1098 before any job polling or handler call. Direct handlers at plugins-filmcraft/crates/engine/src/graphics.rs:842 and keyboard paths inherit it. | Feed one checked driver from plugins-filmcraft/crates/render/src/lib.rs:598 and plugins-filmcraft/crates/render/src/plan.rs:527. Guard warm monitor reads at plugins-filmcraft/crates/ui-egui/src/frames.rs:1620 and the actual export hand-off via plugins-filmcraft/crates/engine/src/export_tools.rs:545 and plugins-filmcraft/crates/export/src/pipeline.rs:288. | Seal public project storage at plugins-filmcraft/crates/engine/src/lib.rs:625. Guard replacement, History and merged edits at plugins-filmcraft/crates/engine/src/lib.rs:1322, :1447 and :1493 and completion at :983. |
| PhotoCraft | Put required admission over the resolved target in plugins-photocraft/crates/engine-core/src/jobs.rs:1976 and plugins-photocraft/crates/engine-core/src/session/execute.rs:98. Presets and destructive Apply need the same typed entry. | Replace the permissive thread-local fallback at plugins-photocraft/crates/engine-core/src/jobs.rs:74 with required explicit authority. Check before smart stage/cache at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:590, destructive Apply at plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118, and already-materialized surface consumption at plugins-photocraft/crates/compose/src/content.rs:286. | Guard private draft and transaction from plugins-photocraft/crates/engine-core/src/session/execute.rs:334, adoption from plugins-photocraft/crates/engine-core/src/jobs.rs:1674 and proof through writer dispatch from :260. |

Coverage includes native UI, shortcuts and gestures, scripts/actions/presets, CLI, MCP/control and bridges,
web where offered, nested/batch calls, direct edit/history, CPU/GPU, cold and warm preview, stored content,
background result application and last reader/writer. See R13b §§2–4 and S01 §§2–5,7 for the source census.
Keep the census until every positive consumer and bypass fixture passes. Each route drives a request,
uses an authorized frozen result, applies source-only scope, produces an explicit live substitute,
or refuses. Final output requires every expected producer. A buffer left over after a skipped filter
carries no successful result for that filter. Keep D40's ordered receipt closure through terminal custody.

## 3. Consent, installed state and revoke

Install verifies in private staging: hashes, compatibility, imports and offer, signature state and
bounded contents. No guest runs. Record the immutable digest and install ID as Off, with a recoverable
journal and serialized index update. Recover to absent or verified Off. This changes the auto-enable
behavior at plugins-craft-extensions/crates/ext-store/src/store.rs:197. Store presence, entry enablement,
occurrence availability and grant decisions are independent. A signer or a document supplies no grant.

In trusted Plugins UI, show verified digest, signature status, copyable signer fingerprint if available,
claimed publisher, supported entries, exact scopes and purposes, required/optional, actual usage and
update diff. Enable is an explicit per-entry action. Required refusal leaves it Off. An optional grant can
stay absent. Show unused decisions and allow withdrawal. A later optional request needs an eligible
explicit user action. A denial persists until explicit reconsideration. First use performs the broker
pick/gesture, and there is no opportunistic permission prompt on playback, open, replay or export.
An entry with no standing scope may be enabled directly through host UI.

For a file pick, validate exact operation and descriptor identity, range, type, size, link/provider and
destination policy. Use a private bounded snapshot with stable-byte verification for reusable input and
a managed asset reference for persistence. A saved reference needs its owning authorized placement or a
fresh pick. An approved output set uses private staging, one reviewed commit and a receipt, including
sidecars. Clipboard Paste requires its own current trusted gesture per use; Copy cannot spend it.

Each consent presentation has a single token bound to current entry, scope, opener, install and decision
generations. The trusted modal fences every viewport, starts with Cancel focused, and restores focus on
dismissal. Guest, synthetic, held and stale accessibility input cannot approve. Escape or window close
retires the token and keeps the prior decision. An Allow that arrives afterwards loses. Once, where
offered, admits one exact invocation and retires at settlement. Restart, queued work, cached results
and mounted panels cannot resurrect it. A time-limited grant on uncertain or expired time fails closed.
An immutable installed digest approval survives a change to the original source pathname.

A foreign document can name saved parameters and an exact pin. It can trigger evaluation of the
placement's own bound inputs only under an already enabled, currently eligible local entry and
an admitted consumer. It cannot install, enable, broaden a grant, induce a picker or clipboard read,
invoke a command, edit, arm a panel or initiate a Job. Extra per-document rights must already apply
locally to this incarnation and resource. Missing or denied pins are inert and named. Editable
save preserves authored state and exact pins, omitting or marking unavailable historical previews.
For the base, a saved preview from a foreign document never supplies final output. Any future
frozen-delivery offer needs D40 verification and current local authority before explicit qualification.

An update stages a candidate Off. The old independent pin and grants remain eligible under their own
policy. Check the predecessor generation at activation. Bind fresh explicit approval for the candidate
digest even for a subset; declining an optional addition can allow narrower use. Rebind an existing
occurrence explicitly in one undoable transaction. Reinstallation has fresh authority. Off keeps
remembered decisions inert; removal tombstones the install identity. Suspension preserves denials.
Retry constructs a fresh generation and rechecks the current decision.

Revoke closes affected use and publication before acknowledgment. Atomically advance the authority
generation and fence dependent tickets, queue items, panel mounts and cache entries. Persist the
decision before acknowledging; keep closed and report any persistence failure. Revoke required scope
suspends the entry, and revoke optional scope leaves independently eligible operations available on
fresh bindings. Unmount affected hit targets, focus, projections and pending replies even when idle.
Retire dependent calls and audio lineages; shared waiters settle individually. A forced runner exit
fails other work in that process, and independently eligible work can be admitted again.

D40 “The rule” and “One equality, with a live guard” apply before lookup, insertion, submission, Save,
every transfer and final commit. Match digest and actual immutable backing, expected producer closure,
exact pin, ticket, consumer, revision, outcome and current live authority. Rebuild expected inputs from
the requested snapshot. A queue holds its frozen cut with its own consumer and checks current authority
at start, lookup and final writer commit. A candidate Job needs a current review generation at adoption.
If revoke wins, discard private results, block dependent reuse and evict after last reader/fence.
A historical preview is allowed only by a still-authorized preview consumer. Completed native edits
and adopted native pixels keep their history; won file receipts and device frames stay delivered.
Bytes already disclosed cannot be recalled. Invalidate independently of document revision or cache hits.

## 4. Edits an author can express

| Editor | Selection ceiling | Named resource ceiling | Document ceiling |
|---|---|---|---|
| EffectCraft | Selected layers or selected properties in the captured composition | One named layer or its permitted properties, time ranges and operations | Named project/comp scope with allowed object classes and verbs |
| FilmCraft | Selected timeline clips in the captured sequence, with stable clip IDs | One named clip in one sequence, with exact fields/range; source item and linked partner need their own target coverage | Named sequence or project with explicitly allowed track, clip and project-item operations |
| PhotoCraft | Captured selected layers or immutable pixel selection on a named layer, as typed by the entry | One layer, mask or channel and bounded area/fields | Named document scope with allowed layer/raster operations |

For FilmCraft use `Edit<Selection<Clips>, Rename>`. That operation changes a clip label, with no
source relabel or implicit linked-clip expansion. The native handler has separate item and clip
arguments and writes at plugins-filmcraft/crates/engine/src/commands.rs:2530 and :2555. A package can
declare both a layer command and a clip command and reuse its naming code; the editor hosts only
the matching entry. The SDK documents stable order for each selection projection (stack for layers,
sequence track order then start time then stable ID for clips). Order is part of the captured intent.
Provide trusted text parameters before calling the command. Use the entry's localized label for undo.

A declined required grant disables the entry with its reason. A missing optional parameter is
explicitly unavailable. If access is missing or later revoked, the SDK operation or terminal result
reports `Denied`. Lost selection, changed target identity, protection or relevant preconditions
reports `Conflict` when authority still holds. Unrelated field changes may coexist only when the operation
declares and validates a complete read/write/dependency set; otherwise require the captured revision.
The host checks every operation, expected value and expanded target again under the commit guard.
Refusal creates zero history entries and changes nothing. One successful nonempty Change makes one
undo step. A D15 gesture can update a private draft repeatedly and gets one checked final commit.

## 5. Runtime profiles and bounds

**Desktop placement.** Candidate: one sandboxed, signed Wasm runner per immutable installation per
editor process, separate instances per stateless invocation or exact session binding. Grant no ambient
network, files, devices or inherited handles. Verify peer and runtime identity before transferring only
verified bytes and bounded opaque loans. Start on first admitted demand. Compute uses fresh or verified
reset instances. Compile caches accept entries only from the trusted compiler pipeline under a key
covering digest, ABI, runtime/compiler build, target, options and safety profile. Unqualified placement
or compile cache stays disabled. A package process can hold multiple documents' lent inputs; the process
boundary does not isolate them from a runtime escape within that process.

**Admission.** Fix per-profile linear memory, tables, stack, wire and work limits before launch.
Baseline proposal from D04 §3 and D13b r1 §3: one memory and instance per Store, at most four bounded
tables, 256 KiB guest stack, 128 MiB default raster Processor ceiling and 64 MiB per span. Explicit
whole-frame exceptions require their own reservation. A memory declaration is a ceiling. Reserve
the physical and virtual obligations of the selected profile, including host/guest heap, runtime,
compiled code, guards, stack, regions, output snapshots, decoders, models, readback, device allocations,
cumulative GPU visits and retiring work. Use limiter checks for Wasm growth and independent host
accounting. Retile only when exact and cheaper within all limits. Queue only if release can make the
bounded request fit. macOS whole-process enforcement, runtime caps and OS policies need qualification.
No claim of a hard macOS process memory cap follows from the Wasm limiter.

| Work | Time, interruption and stop | Memory and hand-off |
|---|---|---|
| Interactive preview/command/turn | Each route declares a monotonic soft deadline and a hard retirement escalation time. Supersession, Cancel or soft expiry closes publication immediately. A watchdog requests epoch interrupt and cancels broker waiters off the UI thread. At the hard timestamp request termination if still alive. | Bounded pending work and sealed spans. Keep only latest replaceable request, preserve discrete action semantics. Show Pending, Busy, Cancelled or Timed out as appropriate. |
| Explicit background Job or writer | Separate admitted total wall/work cap, bounded slices and broker leases. Progress does not renew total budget. Use the same soft fence and absolute escalation rule. Check each worker/transfer/commit boundary. | Private candidates and files. Account for concurrent workers, retained decoder windows and staged sets. Completion means reviewed adoption or won writer commit where required. |
| Live audio | Prepare and run guests off callback. The device hand-off deadline for each armed span is the stop for that span. At that deadline choose ready eligible wet, or aligned dry/silence immediately. A miss closes that continuity lineage and fences its suffix. | All scratch, fixed guest memory, events, queues, graph, delay, substitute and retirement capacity are reserved before arm. No growth on a live lease. Keep charged until worker and consumer release. |

For desktop proposals, use a single clock. Let S be the admitted absolute soft deadline and H the
absolute hard escalation time, with H = S + the finite profile allowance. An earlier cancellation
at C closes publication at C and advances escalation to min(H, C + allowance). No extra grace starts
at H. Initial fixture inputs only: interactive soft expiry at 100 ms, explicit Job total at 60 s with
1 s worker slices, and 500 ms escalation allowance for either. Each shipping route needs a finite
profile covering queue, dispatch and execution. A longer Job declares and admits its total cap up
front. A 1 ms desktop epoch tick is a candidate cadence with no interrupt latency guarantee. Separate wall time
from guest instructions and host work. Engine epoch checks cannot interrupt an outstanding broker.
Bound or isolate host services and stage their outputs privately. Keep charges until verified exit
and last reader/fence. A closed channel establishes failure, and an owned process observation establishes
exit. Submitted device work continues until its fence. An unconfirmed reap leaves capacity charged.

**Live audio profile.** Arm per pinned placement and consumer continuity domain. Declare fixed rate,
layout, maximum block, processing grid, latency and lead, work bound, tail, reset/pre-roll, recovery
window and miss limit. Required values are finite and stored in the lease. Align dry and other paths
for processing delay plus transport lead. Refuse a rate, route, chain or live input whose aggregate
budget or latency cannot fit, including pre-roll and old work still retiring. Choose lead and finite ring depth by route
qualification. Bound the worst-case claim and fallback within the smallest offered device period.
The callback performs bounded copies/mix, counters and a bounded atomic eligibility
claim with no waits, allocations, locks, guest calls, logging, last-owner disposal or unbounded retry.
Revocation, stop, rate/routing changes and claim have one ordering over a generation/sequence guard.
Already accepted samples stand. On the next eligible hand-off after revocation, the old lease loses.

Worker output carries pin, lease/authority and continuity generations, content span, sequence,
predecessor, loop round and event revision. Accept only a current contiguous prefix. A late or missing
block cannot advance authoritative state. Rebuild from a fresh permitted anchor, with bounded replay
and no replay output, or fail at the armed recovery limit. Watchdog retirement happens off-thread
under a separate charged supervisor bound. Qualification must show the claimed worst-case path
fits the device period including fallback; the worker may still miss and the callback never waits.
Canonical content-time controls, boundary cuts, loops, resets and tails make healthy live and
independent bounce comparable before device conversion. A dry/silent gap is a marked discontinuity.
Bounce waits off-thread under a Job budget and either evaluates wet or fails.

Arithmetic inputs (illustrative): 48,000 frames/s and device spans 32, 64, 128, 512 frames. Period =
frames/rate, giving 0.667, 1.333, 2.667 and 10.667 ms. A 1 ms tick spans 1.5 periods at 32 frames.
A 20 ms stop spans 15 periods at 64. Stereo f32 × 512 frames × two directions = 8 KiB for one raw
input/output pair, before queues and state. D36a §4 and A9-1 “Deadline arithmetic” give other rates
and examples. These are arithmetic, with no execution or crossing-time evidence.

**Transport and speed.** Immutable loans and a checked private output snapshot are the baseline.
Count every movement and backing. With n inputs and one output, assume 3P/7P movements for n=1/5
when producers write directly to regions, and 4P/12P with separate input staging. For 3840 × 2160,
four channels, four bytes/channel, P = 132,710,400 B = 126.5625 MiB. For n=5, one worker and fully
distinct host, region and guest planes, 18P = 2,278.125 MiB before overhead. The 7P alias/CoW case
is an unqualified lower bound under the r1 assumptions. D04 §3 and D14 B govern device and retained
backings. Batch tiles when beneficial; bound credits and preserve priority and cancellation.

Offer fast paths by measured workload and route. Prefer qualified host graphs and shaders where
they fit, and retain checked outputs across boundaries where custody permits. No blanket 1.10× native
promise. Epoch checks alone are reported around 10% in the earlier runtime chapter, with wider
Linux harness observations and imperfect native controls (R10 §§1.5,5). A staged tile percentage,
an isolated kernel or a first-call median cannot establish signed editor throughput. Check D10's
signed macOS cold/warm paired arms against an optimized native baseline at equal quality, with A/A
variance, at least 400 observations per side per p95 batch and 2,000 for p99 where claimed. Charge
planner, copies, resets, commit and retirement. Hold unqualified routes, including any interpreter
speed tier and native helper; after a failure, never silently change the requested route or quality.

## 6. Failure containment and presentation

| Failure | What is discarded or retained | What the user sees |
|---|---|---|
| Guest trap or malformed result | Fence ticket and dependent outputs. Destroy affected instance and private reply/draft. Preserve earlier won commits. | “Plugin failed” with entry, affected occurrence/route and diagnostic. Preview can retain an eligible marked prior image. Export stops. |
| Hang, timeout or runner exit | Fence before interrupt, then escalate/reap. Fail all affected units when a shared process exits. Hold resources until witnessed retirement. A preview can retry once after disposal with fresh authority. No automatic Job or export retry. Suspend after two abnormal exits per digest per editor session, proposed. | Pending before deadline, then “Timed out” or “Worker stopped” with Retry/Close as eligible. User cancel has its own outcome. |
| Memory exhausted | Refuse known excess before any lease. Unexpected exhaustion discards private output and instance, or retires the runner if accounting/allocator integrity is unknown. Never promote partial output. | “Memory limit” with amount and limiting pool when known. A later smaller exact request may be eligible. |
| Stack overflow | Expected guest stack-limit trap follows trap path. Native/runtime stack overflow or ambiguous abort uses process-loss path. Discard affected instances and private state. | “Plugin stack limit” for classified traps, otherwise “Worker stopped.” |
| Any failing live audio unit or panel turn | Audio follows §5's bounded substitute/fence. Panel clears guest projections, access nodes, focus targets and drafts across windows; keep host-owned status and entered text where still authorized. | Mark affected audio span and report counts off-thread. Focus a trusted failure/permission status with current actions. |

Settle exactly once per ticket and audio lease. Record failure per occurrence × evaluation generation ×
consumer route, or per request where there is no saved occurrence. No failed result becomes new evidence.

## 7. Review disposition

A = accepted, C = accepted with change, R = rejected, O = open. Rows concern this design. Evidence remains
at the pins and in the named reports.

| Finding | State | Resolution or owner and deciding test |
|---|---|---|
| R13b §1 M1 PC edit line | A | plugins-photocraft/crates/engine-core/src/session/execute.rs:118 is at the end of admission; edit anchor is :334. |
| R13b §1 M2 compiled cache | A | D116 and engine.md compile-cache section require trusted compiler pipeline and full key. |
| R13b §1 M3 failure identity | A | D04 §1 needs occurrence × generation × consumer route, as in §6 here. |
| R13b §1 M4 revoke order | A | Close dependent publication first, persist before acknowledgment. |
| R13b §1 M5 copy ratio | A | R10 §1.4: 24.116% paired copy/kernel, one Linux tile, 1,183,744 B input and 1,048,576 B output. Remove frame inference. |
| R13b §1 M6 upgrade subset | C | Preserve old states and scope ceilings; require fresh review for every new digest. |
| R13b §1 M7 removal/native adoption | A | Stop live placement use; retain committed native edits and receipts. |
| R13b §1 M8 placement experiment | A | D04 §4 follows D10 with guest planning charged. |
| R13b §1 clean kit install | A | §3 explicitly requires Off. |
| R13b §1 native helper evidence | A | Runner stop, storage and resource limits need their own proof. |
| R13b §2 FC command and bypasses | A | Typed admission before polling, guard direct changes, render and writer. |
| R13b §2 PC optional authorization | A | Explicit required proof at replay, destructive application, warm materialization and sinks. |
| R13b §2 EC public bypass | A | Remove ambient gate removal and writable field; preserve origin through recursive calls. |
| R13b §3 axes and coordinator | A | Host owns store decisions and runner generations; no authority from document bytes. |
| R13b §3 walk 1 denial/retry | A | Durable refusal; explicit retry, current generation. |
| R13b §3 walk 2 queued revoke | A | Frozen closure and current guard, whole output set. |
| R13b §3 walk 3 idle panel | A | Detach actions/projections/focus across windows at Off. |
| R13b §3 walk 4 replacement | A | Stage Off, compare predecessor, user rebind, optional narrower activation. |
| R13b §3 walk 5 interrupted install | A | Journal repair to absent or verified Off. |
| R13b §3 walk 6 shared runner | A | Retire dependent waiters; shared exit separately fails its occupants. |
| R13b §3 walk 7 missing foreign package | C | Inert pin. Base refuses final saved substitution. |
| R13b §3 walk 8 death | A | Separate failure, process exit, disposal and sink settlement. |
| R13b §3 walk 9 slow worker | A | One absolute escalation bound; publication fence wins immediately. |
| R13b §3 walk 10 consent cancellation | A | Stale token and duplicate allow fail. |
| R13b §3 walk 11 clock/backing | A | Current expiry and immutable digest checks. Offline rollback resistance stays unclaimed. |
| R13b §4 family and broker negatives | A | Typed operation per scope and direction; proof at resolved media/file/clipboard reader. See S01 §§2–3. |
| R13b §5 consent inspection and input | A | Trusted modal, visible purposes/usage and revoked or stale action handling. |
| R13b §6 prepare and resource accounting | A | Capture, declare, resolve, admit with transitive and cumulative costs. |
| R13b §6 reuse/live hand-off | A | Use D40 live guards and ordered closure, per waiter. |
| R13b §6 writer and adoption | A | Whole output set, explicit current Job adoption, private staging. |
| R13b §6 positive consumer list | A | Census, source-scoped paths and typed failures at required producers. |
| R13b §6 placement and budgets | A | Distinct backing, cumulative visits, signed route qualification. |
| R13b §7 PQ1 item 2 copies | A | Both schedules and 7P assumption recorded. |
| R13b §7 PQ1 item 3 staged tile | A | M5 applies. |
| R13b §7 PQ1 item 4 first-call inference | A | Require real worker partition, reset and cold/warm measurements. |
| R13b §7 PQ1 item 5 tails | A | D10 paired batch support, A/A and cancel-to-release. |
| R13b §8 process/transport/limits qualification | O | Runtime owner, fixtures 7–8 on signed target. Verify containment, stack, storage, private custody, hard escalation, reap and peak memory. |
| R13b §8 experiment and fallback | O | D10 owner, fixture 8. Qualify each advertised signed route, including any interpreter path, and target OS separately. |
| R13b §8 summary and permissions | A | Warm hit before submission, direct and nested typed routes, and actual sink validation are fixture obligations. |
| R13b §8 lifecycle | A | Interrupt between digest and index commits and verify restart as absent or Off. |
| R13b §8 ABI | A | Validate import-free and known-import modules at install and link. Unknown and WASI imports fail at both. |
| R13b §8 versions | A | A changed scope, effective offer or build invalidates old proofs and plans under the same ABI. |
| R13b §8 arithmetic | A | Count 1/5 input schedules and one/four workers, including sink and retiring runner. |
| R13b §8 open items and exit | A | Include all three current defects, warm cache, materialization, worker adoption, keyboard consent and every consumer. |
| R13b §8 bibliography | A | Treat external runtime behavior as prior evidence, with exact signed runtime pin and fixtures required. |
| D36a §§4,9 callback budget and 128 MiB default | A | §5 separates live time and memory from raster. |
| D36a §4.2 inline Wasm/reset and §9 one-block lead option | R | D36a §4.1 period arithmetic and A9-1 callback contract: enforce off-thread work, qualify each route's lead. |
| D36a §§4,6 F1–F2 automation and latency | A | Content-time exact offsets, latency-aligned controls. |
| D36a §6 F3–F4 freeze and cut differences | C | Freeze flag conveys no bytes. Canonical grid and parity before device conversion. |
| D36a §6 F5 key input and stems | A | Resolve declared key reads in actual graph order with source authority across solo/stem plans. |
| D36a §6 F6 undo and state | A | Authored changes invalidate/re-arm the affected lineage. Private DSP history stays outside undo. |
| D36a §6 F7–F9 reset, bypass, fail and tail | A | Exact boundary policies, fixed compensation, bounded tail, visible fallback. |
| D36a §§7,9 portable stream schedule and census | A | Prepared evaluation is an opt-in schedule. Mixer and device policy belong to host profile. |
| A9-1 “Prepared evaluation rules”, arm | A | Fixed declared grid, bounds, options and fallback. Off-thread memory and work. |
| A9-1 “Prepared evaluation rules”, identity and order | A | Generation/sequence claim at device hand-off, dependent suffix invalidation and charged retirement. |
| A9-1 “Eight events”, miss/seek/loop/recovery | A | Reset/reconstruct from a fresh anchor, suppress replay output, fail at armed bound. |
| A9-1 “Eight events”, look-ahead/parameter/bounce | A | Delay-match fallback, use content offsets, compare independent healthy PCM. |
| A9-1 “Host and kit changes required”, live qualification | O | Audio adapter owners, fixture 9 at actual device hand-off. Qualify worker lead, fallback WCET, aggregate memory and jitter on each offer. |
| D38 §2 network | A | Cut. |
| D38 §2 local-service | A | Cut. |
| D38 §2 devices | A | Cut; controller and device access stay host-owned. |
| D38 §2 transfer | A | Cut; manual file workflow. |
| D38 §2 background | A | Cut; admitted user Jobs remain. |
| D38 §2 ui.replace | A | Cut; declared contributions remain. |
| D38 §2 native | A | Cut; runner executes Wasm only. |
| D38 §§2,3.5 grant and repeated checks | C | Signature-derived ceiling and one gate; keep every actual hand-off check per D40. |
| D38 §§2,3.5 receipt and consumer cuts | R | R38 §§1,3 skip-on-failure and byte-only hand-offs show a bare tag and incomplete census insufficient. |
| D38 §3.5 later runner and bounded reads | C | No interpreted route credited before isolation/limits and route qualification. Preserve bounded declared probe options in D04 pending evidence. |
| R38 §1 row 10, §7 Propose/Edit | A | Propose stays distinct; trusted exact acceptance and commit check. |
| R38 §§2–3 digest and custody | A | D40 canonical actual inputs, current guard and ordered expected-producer closure. |
| R38 §§1,7 native helper and live schedule | C | Prepared schedule is independent of result kind. Unqualified decoder path stays unavailable and FC4 partial. |
| R38 §§1,7 chained statistics | O | D04 media owner, fixture 8 optional comparison: PC015 and masked auto-levels, fixed statistics versus bounded three-round reference at equal output and memory cap. |
| AU1 §§3,6 FilmCraft capability discovery | A | `Edit<Selection<Clips>, Rename>`, localized intent and shared algorithm via separate entries. |
| AU1 §§3,6 order, scope and target conflict | A | Host freezes stable ordering and checks all actual effects, versioned preconditions and protections. |
| AU1 §§3,6 edit acceptance and undo | A | Trusted command parameters and label, all operations in one Change, zero history on refusal. |
| AU1 §§1–2 temporal author ambiguity | A | Host operations may use sealed declared ports. The port declares clock, stage, placement bounds and edge; extra media has its own grant. |

## 8. Fixtures and chapter changes

| Fixture | Required assertion | Cheapest wrong implementation rejected |
|---|---|---|
| 1. Denied dispatch matrix | A denied command fails on every dispatch route in each editor, including direct/native, nested, scripts, UI, CLI/MCP/web where offered, history, action replay and completion. Verify no side effects before refusal. Compile-fail raw privileged-port access. | One check in command execute, public raw Session, or a gate temporarily removed during recursion. |
| 2. Grant scope | Change IDs, range, stage and fields, include a linked clip or foreign source item, conflate Propose/Edit, swap clipboard directions, replay once, and try unsupported optional imports. Assert exact denial, no bytes or consent. | Check only family/name, current selection, gesture bit or editor entitlement. |
| 3. Atomic Change | Rename multiple selected layers/clips, then race field edit, protection or revoke and expand to an outside target. Check one undo on success, zero on refusal. | Apply operations one by one, commit a partial batch or trust staged preconditions. |
| 4. Consent and recovery | Interrupt after digest rename before index commit. Open a foreign pin, race Escape with late Allow, revoke against candidate update, disable idle detached panel. Inspect focus and persistent outcomes. | Install enables, panel state survives Off, stale gesture approves or inherited decision widens. |
| 5. Warm/revoked writer | Revoke after cache hit, at GPU submit and before final set commit without a doc edit. Cover FC direct RGBA8, EC disk/remote, PC smart surface, Copy Merged and Export As. Poison missing required producer. | Check only on misses or enqueue, validate old tag, publish sidecar or substituted upstream pixels. |
| 6. Shared ownership | Two documents share execution. Revoke one, hold backing over cancel and reap, settle unaffected waiter independently. Race Job adoption against newer review. | Purge by plugin ID, free at cancel, reuse a stale candidate. |
| 7. Isolation and failure | On signed build induce trap, hung guest/broker, growth exhaustion and stack overflow, plus broken channel with living process. Validate outcomes, absolute escalation, observed disposal and no early release. | Depend on epochs alone, confuse broken channel with reap or count only guest pages. |
| 8. Runtime evidence | Signed cold/warm paired D10 routes with backing ledger at one/four workers, optimize native baseline; compare guarded hand-off, dirty reset, planner, memory, CPU/device fences and actual cancellation-to-release. Where proposed, compare bounded probe alternative under identical output. | Claim based on an isolated kernel, 30 frames, guest memory alone or cheap but wrong statistics. |
| 9. Audio hand-off | Run smallest offered period with held worker, late suffix, seek/loop, mid-block control and rate change racing revoke. Check fixed latency fallback, callback resource bounds, drain, and healthy independent bounce PCM. | Wait on one runner reply, accept by queue order, restart delay line without policy or certify substituted samples as wet. |

**D04 revision 3.** Use D39's common guarantee and family-specific duties with declared typed grant scopes,
resolved inputs, D40 current-guard custody, exact failure identity and armed evaluation. Include audio and
materialized consumers. Carry the aggregate ledger and Stop/retirement split. Keep the sink census and
ordered expected-producer proof through qualification.

**D15 revision 2.** Use the same capability parameters, gesture authority and current guarded Change,
trusted review-token lifetime, immediate detachment even when idle, and exact Job review generation.
Surface failure and gesture recovery use §3 and §6. Repeat private updates within one admitted span only.

**D11.** Put typed routes, Off-by-default install and atomic deny/revoke ahead of enabled edit or live
placement offers. Land signed runner and backing qualification ahead of speed claims. Keep unqualified
audio and final writer routes refused. Rollback closes issuance, fences work, preserves exact saved pins
and verified native commits, and leaves stage reconciliation in the host. D39 “Propagation queue”
assigns phase and rollback edits to D11. Numeric live profiles and cross-platform evidence remain holds.
