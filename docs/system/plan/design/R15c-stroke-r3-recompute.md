# R15c · Recomputation of the stroke protocol, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R15c, file written 08:37 UTC. Recomputation of [D15 revision
> 3](D15-stroke-protocol-r3.md): the numbers match; a 1,000 Hz pen cancels the stroke; release qualification is
> blocked. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R15c · pins plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-libs `51a9d4eea55d`. Sol Medium independent review; source
reading and arithmetic only. All four heads and all five input files confirmed before review.

## Arithmetic verdict

I used D15 r3:89–94: Begin alone at 0, one runner, exact 12 ms host-to-checked-reply service when a
packet becomes runnable, pen samples at n × 25/6 ms for n = 1…1,200, last sample before pen-up at
5,000 ms, no extra up event, and 8 ms hand-off. Arrivals tied with completion join the queue before
dispatch. Pack in arrival order, max four fragments and 40 target px per packet, two pending, immutable
running packet. Each modeled edge is one fragment. I stepped rational-time arrivals and dispatches.

| Speed | Quantity | Claimed | Recomputed | Verdict | Inputs |
|---:|---|---:|---:|---|---|
| 500 px/s | Edge / peak packet distance | 2.083 / 6.25 px | 25/12 / 25/4 px | Match at stated precision | v/240 and 3v/240 |
| 2,000 px/s | Edge / peak packet distance | 8.333 / 25 px | 25/3 / 25 px | Match at stated precision | Same |
| 3,000 px/s | Edge / peak packet distance | 12.5 / 37.5 px | 25/2 / 75/2 px | Match | Same |
| 500 px/s | Peak running + pending | 1 + 1, ≤3 fragments each | 1 + 1, max 3 each | Match | Three arrivals fit 6.25 px |
| 2,000 px/s | Peak running + pending | 1 + 1, ≤3 fragments each | 1 + 1, max 3 each | Match | Three arrivals fit 25 px |
| 3,000 px/s | Peak running + pending | 1 + 1, ≤3 fragments each | 1 + 1, max 3 each | Match | Three arrivals fit 37.5 px |
| 500 px/s | Worst latency / drain / latest commit after lift | 23.833 / 16 / 24 ms | 143/6 / 16 / 24 ms | Match at stated precision | 240 Hz phase, B=12, H=8, last ack 5,016 |
| 2,000 px/s | Worst latency / drain / latest commit after lift | 23.833 / 16 / 24 ms | 143/6 / 16 / 24 ms | Match at stated precision | Same |
| 3,000 px/s | Worst latency / drain / latest commit after lift | 23.833 / 16 / 24 ms | 143/6 / 16 / 24 ms | Match at stated precision | Same |
| All three | Steady any-phase bound | 24 ms ack/drain, 32 ms commit | 2B=24, 2B+H=32 ms | Match | Remaining running + one pending, each ≤B |
| All three | General outstanding / fragments | ≤3 packets / ≤12 fragments | 1+2=3 / 3×4=12 | Match | Per-gesture running + pending slots |
| All three | General admitted sample / post-up limit | ≤36 / ≤44 ms | 3B=36 / 3B+H=44 ms | Match as conditional bounds | Up closes intake, up to two packets ahead of the sample's last fragment, serialized bounded service and bounded hand-off |

At most ceil(12 × 240/1,000) = 3 arrivals fit each service window. At 3,000 px/s even three edges fit,
so the pending queue empties on each dispatch at all three speeds. For sample 49, capture is 1,225/6 ms
and its acknowledgement is at 228 ms, a delay of 143/6 ms. This is maximal because the grid residues
are integer sixths of a millisecond, and a boundary arrival dispatches immediately. The final sample
dispatches at 5,004 ms and acknowledges at 5,016 ms. For the 44 ms bound, lift just after dispatch
with two pending packets spends almost 12 + 12 + 12 + 8 ms. An overflowing up sample cancels first.

| Other D15 arithmetic | Claimed | Recomputed | Verdict | Inputs |
|---|---|---|---|---|
| Old fixed point at 500 / 2,000 / 3,000 px/s | 4.8 / 12 ms / no balance | 24/5 / 12 ms / denominator zero | Match | c=4 ms, d=1 ms/dab, s=3 px, v in px/ms, t=c/(1−d·v/s); denominator negative above 3,000 |
| Spacing example | ≤14 steps, ≤11 ms | floor(40/3)+1=14, 4+14×0.5=11 ms | Match for the spaced dabs in the example | 40 px path, spacing ≥3 px, fixed overhead 4 ms, all-in step ≤0.5 ms |
| Ceiling and slow version | 16 steps fit at 0.5 ms, 1 ms/dab fails the worst workload | 4+16×0.5=12 ms, 4+14×1=18 ms | Match | Same overhead; budget actual mixed cases, including Begin and explicit dabs |
| Sufficient straight-motion envelope | 3,200 px/s | 40×240/3=3,200 px/s | Match | 3 edges per 12 ms window, 40 px packet |
| R15b disposition counts | 7 accepted, 8 with change, 1 open | 7, 8, 1 | Match as a count | Count the status cells in D15 r3:256–271 |

The guarantee needs a clock definition. If “eligibility” in rule 7 starts on acceptance, sample 49's packet
waits almost a full turn before dispatch and the table contradicts that interpretation. Define B's start
as the earliest instant the oldest packet can run with the runner free. Include dispatch and host
validation in B and define deadline ties. H starts at final checked acknowledgement and covers publishing
history and content. The 44 ms outer deadline supplies no extra slack beyond H.

## Stress verdicts

| Case and inputs | Bound and first cancellation | What the user sees |
|---|---|---|
| Guest spends its whole *guest* allowance | Exact checked service of B repeats the table. Spending 12 ms inside the guest plus positive host overhead exceeds B on the first such turn. Give the guest only the residual budget and apply a wall-clock fence to the entire turn. | Lag trail in-budget. On expiry the trail/draft disappears, timeout notice once, no stroke or undo entry. |
| 1,000 Hz at each listed speed, 12 ms Begin, first motion at 1 ms | Edges are 0.5 / 2 / 3 px. Samples 1–4 and 5–8 fill the two pending packets by count. Sample 9 at 9 ms needs a third pending packet and cancels. The largest four-edge packet here is 4×3=12 px. | Brief echo, then “Stroke too fast to process. Nothing was applied.” Every stroke with this prefix and service phase loses the whole stroke. |
| 20 s at 240 Hz and each listed speed, same phase and service, caps not yet hit | 20×240=4,800 motion samples. Same peak and worst latency. Final dispatch at 20,004 ms, ack at 20,016 ms, latest completed commit at 20,024 ms. A cumulative work, bytes or lifetime cap can end it earlier. The draft omits their values. | Normal preview and commit if it fits. Cap failure loses the whole draft. Recording cap alone removes replay availability, with a reason. |
| Two seconds without motion/explicit dabs, same 240 Hz stream on either side | No periodic input. Under the steady envelope at most 2B=24 ms to empty from the last capture. No pickup/paint generated by the pause. The elapsed timestamp on the next real point includes the pause. Whether the pause expires the gesture is unspecified. | Stationary preview if capture and lease survive. On expiry, discard with a reason. |
| Leave and re-enter, same capture held, one packet running and empty pending | Rule 2 gives no out-of-canvas capture or clipping policy. If host capture skips the excursion and accepts a next point 81 target px away, the chord splits 40/40/1 and cancels. A 70 px chord splits 40/30 and fits with an endpoint only at 70. With no clips or gaps rule, this can paint a chord through the picture. | Either a bridge, an overflow notice, or cancel on lost capture. The draft does not pick behavior for held capture or boundary clipping. |
| Two pointers or pointer plus keyboard | Shared host says single pointer-or-plot capture. Route a second pointer's events away from the active gesture, including its up. A takeover must first cancel the old gesture. Pin capture ID and specify scope across windows. Separate admitted gestures need independent reservations, not a shared three-packet claim. | Existing stroke continues on ignored contact; on native takeover the original draft disappears, with one cancellation. A keyboard append that cannot fit gets Busy without cursor movement. |

A single edge must fit atomically. With two empty pending slots while a packet runs, a length greater
than 80 px (2×40 px) requires three fragments. With a 40 px fragment already pending and the other slot
empty, even a 41 px edge fails (40+1 px). An over-capacity final sample behaves the same. Specify
which readiness state is used when input and dispatch coincide, including a long edge arriving idle.
Use bounded preflight before allocating fragments, including for extreme finite coordinates.

Capacity bounds retained mailbox work even in these failures. It does not bound retained drafts
across repeated cancellations with workers still alive. Admission must charge retired work and leases
against an explicit resource limit. A slow device consistently missing B on every attempted stroke
loses every attempted stroke, or offers no brush after qualification failure. At the modeled service
times and motion rates it loses none to queue capacity. No observed loss rate follows without input
burst, checked-turn and hand-off distributions plus actual cap values. A queue with too little service
does not defer failure until pen-up. The current speed notice also fires for bursty capture or a busy
host at low pointer speed, so it attributes a cause the host has not established.

## Stroke value and fidelity

Rule 6's live value is ≤64 bytes, initially empty, held by the host per gesture and document
incarnation. Only a validated acknowledgement advances it with the draft. Finish, cancellation,
revocation, stale context and any failure drop it. Reject late replies by the retired generation.
Each turn starts with pristine mutable guest and host context. Rule 10 retains checked values only
as capped replay evidence, never as initialization. Within those rules there is no direct transfer
from A's stroke to B's. The same digest and an old reply are insufficient, and placement State
cannot receive the value. A user copying committed pixels from A can of course bring their visible
effect to B. D19 r4:59–77 supplies the compatible private-draft boundary. Update the r3 State
cross-reference and keep any retained trace on the recording's authorized read path.

For two *accepted* executions of D15's same qualified kernel and equal captured input, initial draft,
options, seed and canonical fragments, an unequal result is a qualification failure. The unbatched
reference runs one fragment per turn in sequence and needs enough time to finish offline. Three tests
below specify when an otherwise uncoalesced run produces a different result.

| Brush class | Concrete stroke and reference | Pixel/sample difference | Disclosure check |
|---|---|---|---|
| Dabs | Stamp an opaque one-pixel dot at Begin x=0 and at x=1…9, y=0, one motion per ms, with B=12 ms and a blank mask. Compare with unbatched offline replay of that input. For spacing, use Begin plus a 3 px phase starting at x=3. | Rule 4 cancels at sample 9. Offline stamp reference writes 10 pixels, or 4 pixels at x=0,3,6,9 for spacing. Protocol publishes zero. Both accepted variants have equal output when the packet stream fits. | User and author lines cover whole-stroke loss. State explicitly that equivalence is against host-captured input with the same kernel. |
| Smudge and liquify | Hold a Bloat tool still with a field node inside its footprint, off the brush center. Compare with one native-style live stationary sample at the same point, elapsed 1,000/30 ms, positive pressure and nonzero strength. Native live time weight is elapsed / HELD_DAB_MS=1, length zero. | Native comparator applies one timed dab while D15 sends zero hold samples and withholds that brush offer. Moving smudge with red then blue pickup at successive real endpoints must retain both reads in the same order within a qualified stroke. | The time-driven author message states the exclusion. No user-facing offer explanation is specified. Surface the exclusion where the user expects the offer. |
| Pressure ink | Move from x=0 through x=1,2,3, one device measurement per ms. Pressures 0,1,0,0. A point kernel writes one opaque pixel only at pressure 1. Device reference receives all four points. Suppose the host captures only x=0,2,3 and their axes. | Device reference writes x=1. Protocol sees no spike and writes zero pixels. If both host and reference capture x=1 they both write it; if the ninth sample overflows on the 1,000 Hz trace, any earlier captured spike disappears with the draft. | “Every captured sample” is accurate for accepted strokes. The user sentence describes overload only. It leaves the pre-capture and native parity limits undisclosed. |

Time-weight evidence (a native live segment, independent of dialog cadence):
plugins-photocraft/crates/algo/src/liquify.rs:172 and plugins-photocraft/crates/algo/src/liquify.rs:525.
Native spacing carry is exact at plugins-photocraft/crates/algo/src/liquify.rs:585 and
plugins-photocraft/crates/algo/src/liquify.rs:588. The PC point loop is exact at
plugins-photocraft/crates/ui-egui/src/dialogs/liquify_ui.rs:479.

The Dot sketches each contain two lines. Four concepts under the stated count are tool/target,
geometry, private draft and Change. Carry adds one to the spacing sketch on that rubric. A
fragment-level author must also know the interval and phase semantics already acknowledged at
D15 r3:179–180. Show how the SDK folds intermediate per-sample edits and returns the combined
bounded Change in one turn. The two-line sketch does not itself establish that API or a full author count.

## Native undo and failure boundaries

| Editor | Native grouping at pin | Consecutive nonempty strokes and no-op |
|---|---|---|
| EC | `edit` clones project/state. Same present key merges; absent key records the old project, then publishes. Exact seam. plugins-effectcraft/crates/engine/src/session/edit.rs:12, plugins-effectcraft/crates/engine/src/session/edit.rs:85, plugins-effectcraft/crates/engine/src/session/edit.rs:89 | Two standalone calls with None create two entries, subject to retention. Equal content skips history; editor state can still change. Derived queues are touched earlier at plugins-effectcraft/crates/engine/src/session/edit.rs:67. |
| FC | Exact None dispatch seam. Present key and same label merge. Ordinary edit records a snapshot and clears the key. plugins-filmcraft/crates/engine/src/lib.rs:1525, plugins-filmcraft/crates/engine/src/lib.rs:1353, plugins-filmcraft/crates/engine/src/lib.rs:1334 | None alone is insufficient inside `edit_group` or `one_undo_step`, which can fold two strokes. Outside groups, two calls give two retained steps. Ordinary edit swaps/records even without a semantic change. Skip no-ops before entering it. plugins-filmcraft/crates/engine/src/lib.rs:1374, plugins-filmcraft/crates/engine/src/lib.rs:1409 |
| PC | Exact coalescing branch. `edit_with` reads ambient `coalesce_request`. Use a recorded edit with the key explicitly absent. Commit also has action hooks. plugins-photocraft/crates/engine-core/src/session/execute.rs:334, plugins-photocraft/crates/engine-core/src/session/execute.rs:413, plugins-photocraft/crates/engine-core/src/session/execute.rs:427 | Matching present keys still merge, even across labels. No-key direct edits give two retained steps outside action consolidation. Precheck no-ops. Restrict the offer or preserve visibility explicitly when the undo preference carries current visibility forward. plugins-photocraft/crates/engine-core/src/action_history.rs:144, plugins-photocraft/crates/engine-core/src/session/history.rs:185 |

With the draft's private publication invariant, all pre-publish exits contribute zero stroke bytes
and zero stroke history: admission denial; invalid input, bounds or capacity failure; timeout, trap
or invalid Change/value; lifetime/resource cap; Escape, focus/capture/tool/target loss; authority or
base invalidation; and the cancel winner of the publication race. Busy and recording exhaustion are
nonterminal. A publication winner must remain a successful commit if cancel, expiry or receipt loss
follows. Otherwise a late timeout could label already-published pixels as cancelled.

“Byte-identical to before the stroke” fails as a universal claim. For example, a user renames a layer
mid-stroke, advancing the base and causing the stroke to cancel. The rename must survive and changed
the document. Require equality to the state the same native activity would leave without the stroke,
including history and committed consumers. Rule 9's terminal-winner language supports this invariant,
but the cited native paths do not yet establish it. EC invalidation queues precede history. FC swaps
before transcript notifications and history insertion. PC swaps before history and downstream hooks.
See plugins-effectcraft/crates/engine/src/session/edit.rs:67,
plugins-filmcraft/crates/engine/src/lib.rs:1331, plugins-photocraft/crates/engine-core/src/session/execute.rs:371
and plugins-photocraft/crates/engine-core/src/session/execute.rs:454. Do not implement abort as rollback of
visible native edits. D19 r4:73–77 requires private side effects. R44 §3 gives rollback and visibility
counterexamples. Include monotonic base/authority generations, atomic cancel/publish arbitration and
undo/redo with independent guest teardown in the install gate.

## Keyboard source walk

| Editor | Cited seam status | Key collisions and implications |
|---|---|---|
| Shared | Exact press and key handling. The latter starts at window Submit and continues with canvas Nudge and Submit. Existing tools claim keys for the next pass; plot activation needs same-event ownership at the app dispatcher. plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:894, plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:910, plugins-craft-libs/crates/ui-canvas/src/canvas/tool_host.rs:1847 | Exact held-gesture Space claim to bypass. Escape during native gestures cancels at host level. plugins-craft-libs/crates/ui-canvas/src/canvas/tool_host.rs:879, plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:929 |
| EC | Exact drag node, closed tool enum and logical panel focus. No ToolHost hit in its UI crate. plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:326, plugins-effectcraft/crates/ui-egui/src/state.rs:11, plugins-effectcraft/crates/ui-egui/src/app/window.rs:73 | Arrows and Shift+arrows nudge layers; Enter renames; Tab opens Mini-Flowchart and can be grabbed before widget processing. Enter/Escape finish native viewer work in some modes. Space is playback. plugins-effectcraft/crates/ui-egui/src/menus/commands.rs:22, plugins-effectcraft/crates/engine/src/cmd/layer.rs:129, plugins-effectcraft/crates/engine/src/cmd/frontend.rs:43, plugins-effectcraft/crates/ui-egui/src/menus/shortcuts.rs:252, plugins-effectcraft/crates/ui-egui/src/panels/viewer.rs:582 |
| FC | Exact Program Monitor pen host and logical focus/cycle. plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:346, plugins-filmcraft/crates/ui-egui/src/app/window.rs:164, plugins-filmcraft/crates/ui-egui/src/panels/keyboard.rs:722 | Enter renders effects in-to-out. Plain arrows step or seek edits; Shift+arrows step five or seek any track. Program graphics nudge uses Cmd, which should stay available where native focus permits. Keep Space playback and brackets volume, including shifted volume. plugins-filmcraft/crates/engine/src/shortcut_presets.rs:104, plugins-filmcraft/crates/engine/src/shortcut_presets.rs:162, plugins-filmcraft/crates/engine/src/shortcut_presets.rs:225, plugins-filmcraft/crates/engine/src/shortcut_presets.rs:234, plugins-filmcraft/crates/engine/src/shortcut_presets.rs:299 |
| PC | Exact ToolHost run, Preflight and focus helper. The focus helper is a seam, not a registered plot node. plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:896, plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:474, plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:87 | Arrows/Shift+arrows move layers with Move or reach a tool-local nudge. Enter/Escape can submit/cancel native paths. Tab toggles panels. Space is temporary Hand and brackets adjust native brush tips. plugins-photocraft/crates/ui-egui/src/tools/move_mods.rs:146, plugins-photocraft/crates/ui-egui/src/tools/vector_ui/freeform.rs:280, plugins-photocraft/crates/engine-core/src/shell_commands.rs:77, plugins-photocraft/crates/engine-core/src/prefs/shortcuts.rs:137, plugins-photocraft/crates/engine-paint/src/cmd/brush_key_cmds.rs:183 |

Searched command maps, preset bindings, canvas tools and dispatchers for `ToolHost`, `ArrowUp/Down/Left/Right`,
`Up/Down/Left/Right`, `Shift+` variants, `Enter/Return`, `Shift+Enter`, `Escape/Esc`, `Tab`, `Shift+Tab`,
`Space`, `[`, `]`, `OpenBracket/CloseBracket`, `Submit`, `Cancel`, `Nudge` and `Preflight`.
Shift+Enter needs an exact-modifier route before generic Submit; the reviewed preset hits do not
establish a distinct Shift+Enter binding in the intended plot nodes. No editor has the proposed
owner wired yet. Provide the named plot entry on the real viewer focus node. On Tab, cancel and
release plot claims, then explicitly traverse focus on the same event with the native Tab command
suppressed in plot scope. Consume owned drain inputs and keyboard Busy without default fallthrough.
Prove key priority on the first frame of entry and on capture transfer. Shared announce and both
example call sites are exact at plugins-craft-libs/crates/ui-contract/src/runtime/access/live.rs:54,
plugins-filmcraft/crates/ui-egui/src/panels/home.rs:408 and
plugins-photocraft/crates/ui-egui/src/dialogs/adjust_dialog.rs:139. EC misses qualification: withhold
the entire incremental guest stroke offer there, including pointer, plot and equivalent automation
entry. Native tools and separate host-only slider/handle edits stay available.

## Verdict by rule and amended section

| Rule | Verdict | Required disposition |
|---|---|---|
| 1 Admit | Revise | Declare per-offer lifetime and cumulative byte/work/draft caps, including retirement reservations. Pin capture identity. |
| 2 Normalize | Revise | Define captured outside-canvas points, clip/gap behavior, re-entry, and secondary-pointer intake. |
| 3 Split | Accept | Require one canonical interpolator and one endpoint event, with bounded preflight before allocation. |
| 4 Pack | Revise | Define atomic admission order for idle/completion ties and distinguish capacity rejection from time/work refusal. |
| 5 Run | Revise | Specify the SDK fold and final Change formation and reject grouping-dependent kernels. |
| 6 Isolate state | Accept | Generation-fenced live state; align the placement cross-reference with r4 and keep trace access scoped. |
| 7 Bound cost | Block | Define clock origin and supply measured all-in qualification, hard cancellation and worst legal mixed-packet evidence for each offered kernel/options range. |
| 8 Finish | Block | Provide fenced, bounded native finalization and commit/history evidence within H on each offered adapter. |
| 9 Publish | Block | Require standalone no-merge/no-op transaction, private side effects, and linearized publication/failure/receipt evidence. |
| 10 Replay/report | Revise | Verify checked output as well as next value; keep capture time separate from dispatch time. Use neutral capacity copy and explicit cap/timeout reasons. |

| Amended section | Verdict | Required disposition |
|---|---|---|
| Gesture protocol and atomic change | Block | Rules 7–9 are release gates. |
| Model and arithmetic | Revise | Keep the table. Name runnable eligibility and state which caps and timing assumptions limit induction. |
| Brush fidelity | Revise | Specify accepted, same-kernel, host-captured equivalence and expose unsupported hold-still and overload to the user. Suggested capacity copy follows. |
| Author amendments | Revise | Keep the narrow counts and show SDK fold, mixed lengths/events, and spacing carry in a qualified example. |
| Keyboard and native owner | Revise | Define the first-event claim, exact chords, Tab traversal, secondary contact behavior and withheld EC routes. |
| Overlay sampling | Accept | Gate on committed identity, revision, time and coordinates. EC samples viewer buffers; FC keys its alternate sampling render; PC enters zoom-aware document sampling. plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:75, plugins-effectcraft/crates/ui-egui/src/panels/info.rs:25, plugins-filmcraft/crates/ui-egui/src/panels/eyedropper.rs:92, plugins-photocraft/crates/ui-egui/src/canvas/sampling.rs:194 |
| Overlay screenshots | Revise | Specify frame-bound crop/provenance sidecar and bind its rectangles to the actual capture, including clipping and viewports. EC and PC have the cited capture handlers. FC has crop/viewport routing, so include it in the fixture. plugins-effectcraft/crates/ui-egui/src/control.rs:790, plugins-photocraft/crates/ui-egui/src/control/dispatch.rs:339, plugins-filmcraft/crates/ui-egui/src/control.rs:334 |
| Fixture amendments | Revise | Add the stress matrix, key conflicts by preset, atomic failures at the writer boundary, and distinct cap-versus-timeout results. |
| R15b dispositions | Revise | Keep the counts as recorded responses. Carry timing, transaction, and pre-capture/native disclosure gaps into the unresolved gate. |

Suggested capacity copy: “Stroke exceeded processing capacity. Nothing was applied.” On the brush offer
describe that it uses samples the app receives, with a visible explanation for a withheld held-still mode.

### Three required changes

1. Specify and qualify intake and deadlines end to end. Define capture ownership and out-of-bounds
   motion, admission ties, cumulative caps, and the B/H clocks. Include the full-budget, 1,000 Hz,
   long-stroke, hold, re-entry and second-pointer traces. Distinguish capacity, timeout and work refusal.
2. Require one staged, standalone native transaction that installs content and history under the
   terminal fence, with no-op and no-merge enforced by the API. Inject failure around each native
   publication seam and compare document, history, recovery and committed consumers.
3. Make plot dispatch and fidelity release gates. Claim exact keys before native dispatch from the real
   focus node, test Tab, Busy, hand-off and accessibility, and withhold EC until adoption qualifies.
   Qualify the SDK fold against the same-capture reference and disclose the actual fidelity limits.

No builds, guest execution, real-editor timing, UI or accessibility trials were performed.
