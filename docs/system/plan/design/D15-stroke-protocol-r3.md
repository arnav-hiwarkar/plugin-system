# D15 r3 · Stroke protocol

> **Integrator note (Fable, 15 December 2026).** Task D15r3, returned by 08:27 UTC. Replaces only the gesture section
> of [D15 revision 2](D15-ui-session-r2.md), which [R15b](R15b-ui-r2-walk.md) blocked. Ten rules, a bounded queue at
> three pen speeds on paper, and a stroke value as a fifth brush concept. No reviewer is assigned yet. **Delivered,
> not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D15r3 · pins plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-libs `51a9d4eea55d`. Sol Medium design draft; source reading
and arithmetic only; unreviewed; replaces the gesture section of revision 2 and amends the sections named.

## Gesture protocol and atomic change

Answer to R15b's three required changes:

- **Correctness · accepted with change.** Keep capped stroke state. Replace a decimated min/max sketch with up to
  four ordered fragments per turn. A pressure maximum cannot locate every spike, and arc length and bounds cannot
  recover smudge pickup order. Batching keeps both. When the exact work cannot fit, cancel the whole private stroke
  with a reason. Withhold time-driven hold-still brushes.
- **Queue edges · accepted with change.** Split long edges before enqueue, give hand-off its own budget, and disable
  undo merging. Allow two pending packets so a single flick can span two turns while a reply is outstanding.
  The general finish deadline therefore uses 3B + H. The modeled steady strokes still fit 2B + H.
- **Keyboard ownership · accepted with change.** Put plot mode in shared ToolHost, name each editor's focus and
  target adapter, and wire host announcements. Gate EffectCraft's entire guest stroke offer on adoption and
  qualification. The native bindings keep Space and brackets.

1. **Admit.** Resolve the host's tool claims, cursor, hit regions and named target before Begin. Pin document
   incarnation, base revision, target, transform, time, options, package digest and grant generation. Reserve
   the draft, runner, mailbox, preview and commit resources, and set byte, work and lifetime limits. Refuse
   admission visibly if any prerequisite fails. Host-bound sliders and handles keep their host-only draft path.
2. **Normalize.** Map claimed input once into target space. Begin contributes one initial point. A captured motion
   or explicit dab has an ordinal, target coordinates, elapsed time since Begin and available pressure/tilt.
   Absent axes stay absent. Input is delivered in capture order. The contract starts at the host's input boundary.
   There is no periodic input generated during a hold. No raw mode or sample policy switch.
3. **Split.** Subdivide each mapped edge at fixed 40 target-pixel distances from its original start, independent
   of queue load, with the last fragment ending at the real endpoint. Use a canonical distance/interpolation
   representation and an exclusive start and inclusive end for each movement interval. Each fragment retains the
   original endpoint tuples and covered parameter interval. Interpolate from the originals. Only the final
   fragment emits the real endpoint event. Begin and explicit dabs are zero-length events. No synthetic extra dab
   at a split. Use the same fragments in the one-fragment-per-turn reference.
4. **Pack.** Keep one immutable in-flight packet and at most two pending packets. Append whole fragments in order
   to the pending tail until a new fragment would take the packet past four fragments or 40 px of summed path
   length. Then start the next packet. Dispatch the oldest packet as soon as the runner is available. Before
   accepting pointer input, check whether its fragments fit, with at most eight fragment placements to consider
   in the two pending packets. Use checked lengths and fail closed for invalid coordinates or overflow. If valid
   input exceeds capacity, cancel the complete draft visibly. A keyboard edit instead returns Busy before
   changing its cursor or sequence and can be retried. Motion never overwrites an earlier sample.
5. **Run.** Each turn receives a read-only projection of the prior checked draft, captured settings, the prior
   stroke value, and one span packet. Its summary is the ordered list from rules 2–4, at most four fragments,
   with original sample IDs, axes, timestamps and ranges. Arc length, elapsed time and axis extrema on these
   linear fragments are derivable. No second summary representation. The SDK walks fragments in order and folds
   each into the draft before the next. A guest returns one bounded Change and the next stroke value, including
   when only the value advances. Acknowledgement advances draft and value together once, after validation.
6. **Isolate state.** The stroke value is at most 64 bytes, empty at every Begin, and keyed by the host to the
   admitted gesture and document incarnation. A spacing brush uses it for distance to the next dab. Each turn
   starts from pristine guest memory, globals, tables and mutable host context. A prepared immutable instance
   image may supply the initial contents. No session scratch, cross-turn writable guest handles, or ambient
   sequence inputs. Finish, cancel, revocation, stale context and all failures close the key and drop the live
   value. Reject late replies by generation. The value cannot seed a stroke in another document or enter
   placement State, a durable Result, clipboard, save or undo. D19 r3 §2's private State remains timeless
   authored data. Stroke scratch can contain elapsed data and never migrates with a placement.
7. **Bound cost.** B = 12 ms from eligibility to checked reply, including dispatch, reset, IPC, guest, draft
   validation and acknowledgement. A packet permits at most 16 brush steps, each with a qualified footprint,
   and bounded callable operations, fuel, reads and reply bytes. Check all resource limits in the runner and
   host. Admission must qualify each options range against the worst legal packet, including a checked
   40 px fragment, regardless of pointer speed. A timeout, trap or over-budget reply cancels. Invalid packets
   never re-enter the queue. The UI echoes the cursor and a bounded trail independently of guest progress.
8. **Finish.** Pen-up admits a final new sample by the same capacity check, then latches finish separately from
   motion and closes intake. A release with no new input adds no dab. Drain at most three turns, including the
   remaining in-flight work. Reserve H = 8 ms for editor scheduling, final checks, atomic swap and history
   insertion. Deadline is pen-up + 3B + H = 44 ms, with hand-off itself limited to H from final acknowledgement.
   Stage costlier materialization during the checked turns. If the final swap/history cannot be bounded and
   fenced, withhold the offer. There is no guest finish callback.
9. **Publish.** Recheck current authority, target/base, consumer, occurrence and cancellation on the editor commit
   path. Exactly one terminal result wins a race with cancellation. A nonempty native edit commits once with
   no merge/coalesce key. A no-op has no history entry. Redo restores committed native state without a guest.
   Escape, lost capture, tool/context change, incompatible edit or any terminal failure drops the private draft,
   repairs focus and clears marks and hits. Retirement accounting lasts until work and leases end. Autosave,
   clipboard and document writers see only committed state.
10. **Replay and report.** Keep the revision 2 bounded explicit recording and checked rebind. Record exact accepted
    packets, captured settings, package binding and checked next stroke values for replay verification under that
    cap. Replay starts empty, resubmits packets at acknowledgement pace and checks returned values. Recorded
    values never initialize another gesture. Cap exhaustion makes the recording unavailable with a reason.
    Show preview lag visually without repeated live announcements. Announce commit or cancellation once.
    There is no simplified commit. If capacity is exceeded, say “Stroke too fast to process. Nothing was applied.”

The no-merge edit seams are plugins-effectcraft/crates/engine/src/session/edit.rs:89,
plugins-filmcraft/crates/engine/src/lib.rs:1525 and
plugins-photocraft/crates/engine-core/src/session/execute.rs:427. This queue's exact-or-cancel rule supersedes
references to lossy spans in revision 2's Impact shorthand. Its retirement and qualification duties still apply.

### Model and arithmetic

Inputs are a straight, constant-speed path in target pixels, 240 mapped motion samples/s, 5,000 ms,
Begin at t = 0, samples at n × 25/6 ms for n = 1…1,200, pen-up after the last sample at t = 5,000 ms,
no extra release point, one runner, 12 ms per turn including Begin, 8 ms hand-off. Arrivals on a turn boundary
are queued before dispatch. B = 12 ms, H = 8 ms, four fragments and 40 px per packet, two waiting packets.
This is a conservative fixed service time in the modeled envelope. Timing excludes display refresh and
device/OS delay before host capture.

At these three speeds each real edge is one fragment, of length v/240. In B ms at most
ceil(240 × 0.012) = 3 arrivals occur, so each window needs at most three fragments and 3v/240 pixels.
The table gives peaks over the entire five seconds. Latency is host capture to checked draft acknowledgement.

| Speed | Edge | Peak distance per packet | Peak outstanding | Worst sample latency | Drain after pen-up | Latest commit in this run |
|---:|---:|---:|---|---:|---:|---:|
| 500 px/s | 2.083 px | 6.25 px | 1 running + 1 waiting, ≤3 fragments each | 23.833 ms | 16 ms | 24 ms after pen-up |
| 2,000 px/s | 8.333 px | 25 px | 1 running + 1 waiting, ≤3 fragments each | 23.833 ms | 16 ms | 24 ms after pen-up |
| 3,000 px/s | 12.5 px | 37.5 px | 1 running + 1 waiting, ≤3 fragments each | 23.833 ms | 16 ms | 24 ms after pen-up |

Starting with only Begin, if the pending queue was emptied at one dispatch, the next window fits one packet
by the fragment and length bounds. It too is emptied by dispatch. Induction gives the same peak beyond 5 s
until the gesture's cumulative cap. For sample n the model uses acknowledgement at
12 × (ceil((n × 25/6) / 12) + 1) ms. Maximum delay is 143/6 ms. The last sample dispatches at 5,004 and is
checked at 5,016 ms. In any phase under this envelope, wait plus service is at most 24 ms and post-lift
drain plus commit at most 32 ms. For other admitted arrivals, FIFO order means at most two older packets
plus the sample's last packet, at most 36 ms to acknowledge, and at most 44 ms to finish including hand-off.
Non-fitting input terminates the stroke before storage grows. The mailbox is capped at three packets and
12 fragments including the running work. Neither a faster pen nor a slower guest can grow that cap.

R15b's old model used c = 4 ms, d = 1 ms/dab and s = 3 px, with t = c / (1 − d·v/s).
It yields 4.8 ms at 500, 12 ms at 2,000 and no finite balance at or above 3,000 px/s.
This design bounds turn input independently of service time. For a qualified spacing dab example,
assume s ≥ 3 px, a 4 ms non-dab budget and ≤0.5 ms per dab including checked edit cost. A 40 px packet
needs at most floor(40/3) + 1 = 14 spaced dabs, so costs ≤11 ms under those assumptions.
The 16-step ceiling would cost ≤12 ms at that step cost. A 1 ms/dab implementation with the same
overhead cannot qualify that workload at B = 12 ms. At these sample and turn rates the one-waiting-packet
proof for straight pen motion applies up through 40 × 240/3 = 3,200 px/s. That is a sufficient envelope,
not a throughput cliff. Beyond it, irregular bursts and long edges can fill both slots and force cancellation.
The immutable in-flight work bound still holds. These are arithmetic and proposed budgets, not measurements.

### Brush fidelity

“Exact” compares equal mapped input and initial draft, options, package and seed against the unbatched
reference in rule 3. The guest kernel must fold the same operations in the same order and be independent
of packet grouping. Qualification compares native output bytes, including with a different dispatch schedule.
The contract cannot make an arbitrary author kernel batch-independent.

| Brush | Exact for a qualified, accepted stroke | Remaining difference |
|---|---|---|
| Sample-stamped dabs | One stamp for each captured point, in order, including Begin. Identical scatter when seeded from captured inputs and point ordinal. | Device/OS events absent from host capture are outside the comparison. A stroke above the work envelope can be lost in full. |
| Spacing dabs | Same positions, count and order as the unbatched reference using the same canonical interpolation and carried spacing phase. | A native brush with different spacing metric, interpolation or rounding can give different pixels. No per-turn restart or extra split stamp is allowed. |
| Smudge and liquify | Sample- or distance-driven smudge pickup and moving warp follow the same captured bends and sequential draft reads/writes. Exact for the same bounded kernel. | Time-driven hold-still Bloat, Pucker and Twirl are withheld. Native interpolation, provisional dabs and heavy whole-field kernels have no equivalence claim. |
| Pressure ink | A captured one-sample spike and its position survive batching and splitting. Use actual endpoint pressure and the same interpolation policy in both runs. | Pressure between device measurements is interpolated. Missing axes remain absent and keyboard pressure is a visible fixed option. |

Native spacing carry and hold-still behavior are visible at plugins-photocraft/crates/algo/src/liquify.rs:585
and plugins-photocraft/crates/algo/src/liquify.rs:115. Native dialog adoption loops through the points at
plugins-photocraft/crates/ui-egui/src/dialogs/liquify_ui.rs:479.

**User:** “Stroke too fast to process. Nothing was applied.” For an expired turn use the existing timeout notice.
**Author:** “Accepted strokes keep every captured sample in order. Exceeding the work or queue limit cancels the
whole stroke.” For a time-driven tool show “This brush offer does not support painting while held still.”

## Author amendments

The smallest comparable plugin stamps a fixed-size dot on an existing editable mask. These are SDK sketches.
Count declaration plus handler, excluding entry scaffolding, the shared stamp primitive, and existing permission
setup. Both sketches use a declared tool/target, typed geometry, a private draft and a checked Change.

Revision 2, two lines:

```text
Brush: Dot(size=12 LayerPx)
  on_segment(draft, segment) -> Change: stamp(draft, segment.end, size)
```

Revision 3, two lines:

```text
Brush: Dot(size=12 LayerPx)
  on_sample(draft, point) -> Change: stamp(draft, point, size)
```

Revision 2 calls the basic shape four concepts. Its endpoint sketch also requires knowing that Begin is a dab
and that endpoint delivery is lossy. An author inspecting sequences or optional axes, or adding keyboard dab
handling, meets R15b's wider count of seven to eight for the surface as written. The sketch's committed pixels
vary with load. Revision 3 is four concepts for Dot. Size is part of the tool declaration. The host/SDK drives
Begin, ordering, split markers, batching, acknowledgements and keyboard edits. `on_sample` folds real sample
events inside a turn, rather than scheduling a guest turn per sample.

Spacing dabs add one explicit concept, the stroke value, for five. Motion smudge can consume ordered segments
against the checked draft, and can use that same optional value for its carried tip or spacing. Pressure ink
adds the optional pressure input when the algorithm uses it. A segment callback sees original geometry and
its interval so moving warp and spacing dabs can integrate across long edges. The author who uses those
fragments must honor the canonical interval and carry rules. No new phase, timer, queue or keyboard API.
Counts exclude full gesture package wiring and leave the R15 full-package counts as separate measurements.

## Keyboard and native owner amendments

| Editor | What exists at the pin | Patch and owner |
|---|---|---|
| Shared | ToolHost has pointer press and key hooks but no plot mode. plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:894 and plugins-craft-libs/crates/ui-canvas/src/canvas/tool_host.rs:1847. | Shared ToolHost owns per-focused-canvas cursor, plot mode, key claims and the single pointer-or-plot capture. It invokes the same Begin, append, finish and cancel intents. |
| EffectCraft | Comp viewer uses drag nodes and a closed tool enum. plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:326 and plugins-effectcraft/crates/ui-egui/src/state.rs:11. Panel focus is logical at plugins-effectcraft/crates/ui-egui/src/app/window.rs:73. | Comp viewer owns the adapter. Adopt ToolHost for the brush scope, give it real focus, arbitrate viewer/layer nudges and wire shared live status. If adoption and qualification miss release one, withhold guest incremental strokes, pointer and keyboard, on EC. |
| FilmCraft | Program Monitor runs ToolHost for mask pen. plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:346. Panel focus/cycle at plugins-filmcraft/crates/ui-egui/src/app/window.rs:164 and plugins-filmcraft/crates/ui-egui/src/panels/keyboard.rs:722. | Program Monitor owns its focused ToolHost node and the selected-clip/time adapter. Give plot claims priority over monitor and timeline handling only in plot scope. |
| PhotoCraft | Active picture runs ToolHost and has an arrow preflight path. plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:896 and plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:474. Real panel focus seam at plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:87. | Picture canvas owns the active document/window adapter. Plot arrows precede Preflight; no arrow falls through to a layer move when Busy. Hand takeover uses the existing context-cancel boundary before taking canvas capture. |

Choose the brush and focus its named canvas. Enter plot mode through a named host action. Seed a clamped
target-space cursor from the last valid pointer position in this canvas, or its visible center. Before Begin,
arrows move the cursor without writing. Enter starts at that point with the initial dab. During the stroke,
arrows draw by one target pixel, Shift+arrows by ten, along visual axes, and Shift+Enter plots a zero-length dab.
Enter finishes, Escape cancels. Ignore repeat for Begin, dab and finish. A named Size field in Tool Options
handles sizing. The cursor and Busy status are exposed to accessibility. Tab can leave the mode and cancel an
active draft. Leaving, losing the target or transferring capture releases the claims and clears the cursor.

Claim only these chords on the actual focused plot node, before native nudge or submit. Keep Escape available
during drain, with edit inputs closed. Space and brackets stay on native routes, including in plot mode.
Shared ToolHost currently claims Space mid-gesture at plugins-craft-libs/crates/ui-canvas/src/canvas/tool_host.rs:879.
The plot and guest brush paths must bypass that claim and let native playback/Hand run. If that action changes
the pinned context or takes capture, cancel the draft before handing over. Native bindings are at
plugins-effectcraft/crates/engine/src/cmd/frontend.rs:43, plugins-filmcraft/crates/engine/src/shortcut_presets.rs:170,
plugins-filmcraft/crates/engine/src/shortcut_presets.rs:225 and
plugins-photocraft/crates/engine-core/src/prefs/shortcuts.rs:137.

Use the shared live status function, plugins-craft-libs/crates/ui-contract/src/runtime/access/live.rs:54.
FC and PC have call sites at plugins-filmcraft/crates/ui-egui/src/panels/home.rs:408 and
plugins-photocraft/crates/ui-egui/src/dialogs/adjust_dialog.rs:139. EC needs that connection. Announce plot mode
and terminal outcome, with no coalescing-onset announcement. Pointer, keys and automation retain the same
checked host path. Automation respects capacity and replay uses rule 10's exact packets.

## Overlay amendments

**Sampling.** Eyedropper, Info readout and any sample that feeds a committed edit use a verified committed
projection for the requested document, revision, time and coordinates. When it is unavailable, show
“Committed preview not ready” and leave the value untouched. EC currently samples viewer buffers at
plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:75 and
plugins-effectcraft/crates/ui-egui/src/panels/info.rs:25. Supply an explicit committed sampling source.
Keep FC's separate effect-off sampling view at plugins-filmcraft/crates/ui-egui/src/panels/eyedropper.rs:92
and PC's document sampling route at plugins-photocraft/crates/ui-egui/src/canvas/sampling.rs:194, with the
same revision check. The sampling rule excludes draft pixels and overlay paint from sampled values.

**Screenshots.** A UI capture includes any actually visible marks, draft display and plugin-supplied text in
its requested region. Host chrome marks plugin-supplied text as such, and the capture provides a sidecar
source marker for plugin text in the captured region. An automated reader treats those pixels and any
transcribed plugin text as content with no command or consent authority. The PNG retains its UI appearance.
Evidence for the UI capture route is plugins-effectcraft/crates/ui-egui/src/control.rs:790 and
plugins-photocraft/crates/ui-egui/src/control/dispatch.rs:339. Document export and thumbnails use their
existing committed consumers.

## Fixture amendments

These ten cases subdivide the changed Queue, Tool, Fence, Replay and Preview fixtures. Revision 2's unrelated
fixture coverage, including the broader trust and failure cases, still applies.

| Fixture | Input | Expected observable | Falsifies |
|---|---|---|---|
| Queue pacing | Five-second streams from the table, exact 12 ms turns, pen-up follows last point. Repeat by phase and at 25 ms per reply. | Table depths and exact packet trace at modeled phase. Other steady phases stay within 24 ms drain and 32 ms to commit. At 25 ms time out with no edit. | 4, 7–8 |
| Split and overflow | With one turn blocked and pending empty, flick 70 px, then release. Separately inject 81 px into empty pending under the same block. Deliver late reply. | 70 splits into 40/30, one real endpoint, at most three work turns and 8 ms commit. 81 requires three pending packets, cancels with zero native edits; late result inert. | 3–4, 8–9 |
| Dabs and state | 3 px spacing with a boundary exactly on a dab plus fractional carry. Repeat stamp-per-sample and seeded scatter. Compare one-fragment turns with batched turns. | Same positions, counts, stamp order and native bytes. No restart, duplicate at split, or missing final point. | 2–6 |
| Smudge and ink | Bent motion through two differently colored pickups, a one-sample pressure spike and absent tilt. Compare batching and unbatched with one long edge. Try a timed hold-still tool. | Same pickup order and pixels, same spike and absent tilt, no extra endpoint. Time-driven offer unavailable. | 2–7 |
| History and autosave | Autosave midway through a blocked stroke, then complete it and a second with identical tool label. Undo twice, redo twice, then try a no-op. | Mid-stroke recovery contains only committed pixels. Undo removes second then first, redo restores both, no guest call on redo or history entry for no-op. | 8–9 |
| Fence | Tool writes guest globals and nonempty carry on A; switch to B and start same digest. Revoke A or race cancellation against release, then deliver A's old reply. | First B call has empty value and initial guest memory, no A writes or marks on B, and exactly one terminal result on A. | 1, 6, 9 |
| Tool keyboard | FC/PC and qualified EC use plot cursor, arrows and Shift+Enter, then finish/cancel. Fill queue for Busy, switch focus, test Space and FC brackets in scope. | Focus and cursor are visible and exposed, Busy leaves position unchanged, committed stroke has one undo step, Escape has none. Playback, Hand and volume keep their routes. | 4, 8–10, keyboard claim |
| Replay | Record under zoom/rotation, replay exact packets with different scheduling; exercise cap, stale target, grant change and an oversized state reply. | Matching pixels and next values from empty Begin; unavailable recording past cap; checked refusal without partial publication when stale or invalid. | 1–3, 5–6, 9–10 |
| Sampling | Show blue committed media with a red draft, stale green buffer and visible plugin marks. Sample while committed projection is available and while it is withheld. | Blue when qualified; unavailable otherwise; no red or green enters the value or Info sample. | Sampling rule |
| Capture | Put plugin text and overlay inside a captured viewport, then capture cropped UI and export the document. | Visible UI pixels and scoped provenance in captures, no host authority attributed to plugin text, export excludes draft and marks. | Screenshot rule |

## R15b dispositions touched by this replacement

| R15b finding | Disposition | Treatment |
|---|---|---|
| §1 speed feedback and fixed-cost arithmetic | Accepted with change | Per-packet distance, fragment and work caps; print modeled qualification and fail on overflow. |
| §1 long span refused indefinitely | Accepted with change | Canonical splitting. Cancel only on actual limits or validation failure, with no redispatch loop. |
| §1 finish leaves no commit time | Accepted with change | Independent 8 ms hand-off, with 3B + H for two pending packets. |
| §1 brush state missing; §4 two-documents; §6 row 45 | Accepted | 64-byte fenced stroke value and pristine guest per turn, private checked replay trace. |
| §1 sample loss and decimation remedy | Accepted with change | Preserve a bounded list of original tuples and split intervals. Drop the decimation sketch. Cancel on capacity failure. |
| §1 pressure peak and §6 row 33 | Accepted with change | Exact captured peaks and axes, same interpolation; no accepted gaps from the host queue. |
| §1 smudge and time-driven hold; §8 change 1 | Accepted | Preserve motion order, explicitly withhold time-driven brushes. |
| §1 user disclosure and §3 onset | Accepted with change | One terminal announcement, exact commit or cancellation. A preview lag cue carries no simplification claim. |
| §2 undo merge and §6 row 51 | Accepted | No merge key, two consecutive strokes tested. |
| §2 and §8 native plot owner and key collisions | Accepted with change | Shared plot mode, editor-scoped adapters, no Space/bracket claims, release-one EC gate. |
| §3 EC live-status wiring | Accepted | Add EC shared announcer route to its viewer adapter. |
| §4 autosave mid-stroke | Accepted | History and autosave fixture checks recovery while draft is private. |
| §5 sampling and capture consumers | Accepted | Committed-only samples, visible UI with explicit plugin-text provenance. |
| §7 brush recount and discrete keyboard dab | Accepted with change | Four basic Dot concepts, five for spacing; draft and state explicit, dab shares admission and gets native Busy. |
| §8 overlay, fixture and patch-owner revisions | Accepted | Targeted replacement rules, native responsibilities and ten prospective cases. |
| Real-editor behavior and qualification | Open | No implementation, execution, timing, native edit/undo proof, screenshot metadata, AT or author trial was verified. |

R15b's permission persistence and missing-pin fallback observations (rows 63 and 69), the parameter-only
widget recount and optional host cancel-reason mapping are outside this replacement. They receive no new
qualification here. Directly confirmed the four Git heads and presence of all five supplied documents.
Source seams were read at the pins. Exact packet timing was recomputed for the stated generator only.
OS capture fidelity, scheduler and reset overhead, hard stop and atomic publish budgets, target-specific brush
work and fidelity, keyboard priority across presets and accessibility need real qualification. No build,
guest execution or GUI check was performed.
