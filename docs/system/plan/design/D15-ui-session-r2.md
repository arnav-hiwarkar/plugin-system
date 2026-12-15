# D15 · Panels, tools and sessions (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D15-r2 (Sol 6.2 Medium, Mac), returned 08:02 UTC. Revision 2 of
> [D15](D15-ui-session.md) after [R15](R15-ui-walk.md): host-owned keyboard access and accessible names for every
> offered interaction, and a bounded stroke queue (one span in flight, one pending endpoint). 59 findings accepted, 18
> with change, 5 open. Revision 1 stays in place so that review citations keep resolving. No reviewer is assigned yet.
> Checked on receipt: no private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D15-r2 · Sol Medium draft, revision 2, not reviewed; source reading and arithmetic only.
Pins: plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`,
plugins-craft-libs `51a9d4eea55d`. Committed design inputs at plugins-home `ed2af48`. App seams below are native
source observations. All shared UI, guest interaction and qualification claims below are proposals.

## What the author writes

The examples show separate opt-in additions to an already scaffolded entry. They are contract sketches.
A sliders-only effect writes its parameters and its existing effect body. The host builds the panel from
parameter data. No UI source, guest session hook, keyboard map, access declaration for chrome, or extra setup.

```text
Params: Amount = Slider(default=0.5, range=0..1)
Control: Presets = RadioGroup(label="Tone preset", options=["Soft", "Strong"], action=choose_tone)
Handle: Centre = Point(default=LayerCentre, space=LayerPx, handle=true)
Brush: Smooth(size=12 LayerPx)
  on_segment(draft, segment) -> Change: smooth_mask(draft, segment, size)
```

The literals are illustrative estimates for parameter defaults and bounds, in the units shown. Each line is a separate
example except the brush body. In the custom cell, the author chooses the host radio group, labels its choices
and binds its action. The handler returns a Change setting the Amount field in the bound draft. Clicking and
pressing Space send the same action. Every host parameter cell retains the ordinary value editor as a reachable
fallback. A dock uses the same widgets and action binding, with a host-owned mount and scoped read if needed.
The point binds straight to a parameter and snaps using host rules. The brush defaults to a primary press,
a size-bound ring and host keyboard controls. Its segment applies to the current private mask draft in LayerPx.
It uses checked target-specific operations and a bounded footprint. Compound layouts, float windows, undo and
transport are host services. A Change is the same result vocabulary for actions, tools and Job adoption.

| Smallest comparable UI task, counts of UI-specific concepts | Revision 1 | Revision 2 |
|---|---|---|
| Sliders-only panel | **1** Params | **1** Params |
| Custom control editing a bound value | **4** View, widget tree, parameter-cell registration, bound draft | **3** host widget, binding, Change |
| Plain point handle | **2** parameter binding, declared space | **2** parameter binding, declared space |
| Custom incremental brush on an existing editable mask | **10** Canvas, CanvasCx, tool registration/target, cursor, Samples policy, Gesture/phase, Sample, GestureTx, proposed accumulator, OwnData | **4** tool/target, space-typed segment, private draft, Change |

Count convention: one row per task; count distinct concepts an author must use beyond entry and effect scaffolding.
Ordinary control labels, values, ranges, and algorithm math count under their parent concepts. A tool declaration
includes its target offer and derives the cursor from Size. Permission for any extra read or write is separate
in both revisions and still explicit. The brush comparison holds the target and accumulation workload fixed.
R15 §6 separately recounts the complete tone and warp packages at **17 and 24 concepts** (counts), correcting
revision 1's **10 and 13** (counts). Those packages include additional work such as storage, deformation and
effect wiring. These narrower UI counts neither replace them nor claim a new total for D38's inventory.
Use QUALITY.md, “Keep the first plugin small,” for the full author walk.

The first offer includes standard parameter controls, the host point binding, and a closed set of accessible host
widgets for custom UI. Keep value types, declared ranges, simple visibility predicates and presets. Hide a row
without deleting its value or keys. Expose animation only on native slots with a qualified key-edit contract;
PhotoCraft smart-filter parameters are constant in this proposal. Optional host profiles can offer curve, gradient,
multi-handle or path editing once their keyboard and automation routes pass. No package-specific scripting of
layout, input routing, focus, or in-pass constraints. A custom constraint expresses a later checked Change,
so a dependent handle can visibly lag behind the host echo.

## Keyboard, access and automation

The host sets the actual toolkit focus when a menu, command search or panel-cycle action opens a panel, viewer,
options bar or Job review. It lands on the first eligible control, or on the named scope if empty. Tab and
Shift+Tab traverse eligible stops; composites use arrow navigation where listed below. Hidden, removed and
disabled targets leave the tab order. Stable IDs preserve focus through updates, with fallback to the nearest
surviving control or the scope heading. Closing returns to the live opener, then the named editor scope.
Escape unwinds the current interaction first. Host-owned dialog scope contains keyboard and accessibility focus
until dismissal, including when a plugin dock or tool occupies a detached window.

Names come from the visible localized label, defaulting to a readable declaration name. Repeated items add
item identity or position. The host supplies role, current value and units, range, selected/pressed/expanded
state, and reason for unavailability. It also announces tool/mode changes, coalescing onset, pending, commit,
cancel, conflict, refusal and Job completion at meaningful state transitions. Continuous pointer samples and
progress increments stay queryable without repeated announcements.

| Declarable surface | Keyboard path supplied by host | Name, role and state supplied by host |
|---|---|---|
| Parameter or tool-option group, presets | Tab to disclosure, Space toggles; Tab to preset selector, arrows choose, Enter applies; Save Preset is a button | Named group and disclosure/expanded; combo box or listbox with preset names/selection; named button |
| Numeric range, switches, enums, actions and strings | Slider arrows step, Shift coarse, Home/End bounds, Enter opens precise input; buttons/toggles Space or Enter; enum arrows, Enter selects; text uses native typing, IME, selection, Enter commit, Escape restore | Slider or spinbutton with label, units, bounds and value; checkbox or switch with state; combo box with option names; button; textbox with name/value/error |
| Colour, gradient, curve, and viewer pick when offered | Enter opens host editor; Tab to channels and editable components or to stop/knot list; arrows select or nudge; Add/Remove buttons and Delete; keyboard pick moves a crosshair and confirms with Enter or cancels with Escape; curve pick uses the host's same named transform as pointer pick | Named editor dialog, channel spinbuttons, listbox/options for numbered stops or knots, named Add/Remove/Pick buttons; named viewer pick target and preview status |
| Custom control, dock or filter page | Same host widgets; Tab reaches the standard cell editor; menu/search enters dock; dialog Tab stays inside with named Apply/Cancel/Reset | Named panel/group or dialog; concrete widget roles above; read-only text has a text role; status has a status role |
| On-canvas handle, edit point, path node, corner, radius, angle, tangent | Focus named viewer then Handles; arrows in ordered handle list choose a stable part, Enter enters edit, arrows move, Shift coarse, Enter applies, Esc cancels, Tab also reaches coordinate fields; radius/angle arrows adjust by declared units; Add button places at keyboard crosshair; Delete removes eligible items; tangent X/Y or angle/length fields do the same edit | Named canvas and Handles listbox/options; selected part named by parameter, kind and index, e.g. “Warp, corner three”; editable named spinbuttons, named Add/Remove buttons |
| Tool, pins, brush | Choose named tool by menu/search, Tab to options; bracket shortcuts also change Size in canvas scope; choose mode by radio/options; Enter begins at keyboard cursor, arrows plot points, Space dabs at current point, Enter finishes, Esc cancels; named Add Pin and Remove Pin use the same commands as on canvas; rotation has a named Angle field | Tool button with selection, named options group, named brush canvas and current cursor position; Add/Remove buttons, mode radio group with checked state, stroke status |
| Overlay with informative content | Navigate to its Summary; interactive hits must map to an existing named handle or action with its keys | Passive decoration hidden from accessibility tree; named summary text or structured list with state, labels and confidence; hit semantics come from handle/action |
| Preview and comparison, including Job candidates | Tab to Preview/Compare toggle, use arrows to pan focused preview and named zoom/reset controls; Compare toggles source/result, with slider for split if offered; select candidate by arrows, then Tab to Adopt/Discard | Named comparison group and canvas, checkboxes with state, named zoom buttons, split slider, results listbox with named choices and selected state, named Adopt/Discard buttons |
| Document-item manager and tracker | List arrows select; named Rename opens textbox; Move Up/Down buttons reorder same stable row as drag; analyse/stop buttons; frame navigation via host time control, then region handles or point fields; Tab to per-frame confidence | Named listbox/options and action buttons; named playhead slider/time field, search/feature handle names, textual confidence with time and state |
| Jobs, errors, trusted consent and pickers | Search/menu opens Jobs, Plugins, or named target; tab to Cancel/Retry/Manage/Close; in consent start on Cancel with default Enter disabled; focus decision deliberately, activate, or Escape; file picker uses native keys | Named progressbar with amount or indeterminate state; named status/alert; named consent dialog with scope and named controls, native picker roles |

For insert/delete or reorder, a confirmed operation is an undoable host action. Keyboard handle edit and keyboard
stroke each have an explicit commit boundary, even across multiple arrows. Keyboard stroke points and manual dabs
wait for capacity or get a Busy response with the cursor left at the last captured edit position. They share the
pointer Change path. Exact freehand pressure contours are not reproduced by keys. Keyboard defaults to a visible
pressure value where supported and uses the same segment algorithm and size settings. Keep/drop or similar mode
semantics have labels and shapes. Tool input consumes claimed keys before native nudging or stand-ins, even when
busy. Default brush modes are explicit option values captured at Begin. A host may bind a visible shortcut
before Begin if free; an unavailable shortcut gets a reason and the same option remains keyboard reachable.
Normal viewer navigation stays available outside edit scope. Arrows follow visual canvas axes in mirrored chrome.

The author cannot opt out of real focus, roles, names, status, keyboard equivalence, the standard cell fallback,
host key precedence, or trusted consent. Reject unknown widgets and missing action/part semantics at inspection
or reply validation. A hit without a named equivalent action stays decorative. Host control size and hit targets
use logical points and a zoom-independent minimum. Host tokens and a light/dark halo maintain legibility against
changing imagery. Reject raw colors for UI marks. Use labels/shapes in addition to color. Wrap or elide long
translations while keeping the full accessible name and visible prefix. Reduced motion uses static cues and explicit
updates with no guest flashes. Themes, scale, direction and those policy changes require zero guest calls (count).

Menus, keys, automation and pointer input invoke the same typed host intents: set parameter/key, open/close surface,
select tool/option, edit named handle, reorder item, compare/adopt, and begin/append/finish/cancel gesture.
An automation gesture streams through a bounded interface with the same grant and target checks, and no synthetic
consent. Deterministic replay feeds the accepted, mapped segments in order, paced by acknowledgement, with explicit
captured settings. The recording has a host cap and refuses replay recording past it, with a visible reason.
Exact replay is conditional on retaining that recording and rebinding within current authority. Native recorded
actions and generic command dispatch confer no guest authority.

## Gesture protocol and atomic change

**Host capture.** At activation the host has the small C3-O1 answer set: buttons taken, claim condition, cursor
role, hit regions from checked current marks, and keys claimed. These are derived from the declared entry shape,
current offer and host controls. There is no guest callback on the UI path. On Begin, pin document incarnation,
base revision, target identity, transforms/space, time, options, package digest and grant generation. Check the
target and reserve the draft, bounded mailboxes, guest turns and preview resources before admitting. Charge live bytes
and cumulative work to the gesture; reaching its cap cancels the private draft visibly. If admission fails,
refuse with an explanation. Host bound handles and standard sliders work on host drafts without guest turns.
Their own value may still commit if independent preview evaluation fails; the placement displays that route failure.

**One incremental rule.** Hold **one** immutable in-flight span and **one** pending motion endpoint (counts).
Begin is held as the initial position/metadata and is delivered as a dab. Later pointer motion overwrites the
pending endpoint while the guest is busy; keep the newest time/position/available pressure/tilt tuple and an input
sequence counter. On dispatch, a span joins the last acknowledged endpoint to that tuple in one typed target space.
The host freezes options at Begin. The guest sees the prior checked draft, ordered spans with monotonic IDs,
and the inclusive source sequence range represented by each span. A range covering multiple inputs tells it
intermediate measurements were coalesced. Use linear interpolation between retained endpoints where needed; bound
work per span and refuse out-of-contract extents. No promise to preserve hidden curvature, a pressure peak,
or raw device cadence. Missing axes stay unavailable. No guest-visible All/Latest switch, tick stream or
restate-from-base path. A workflow needing every raw sample needs a different qualified offer.

After a checked reply the host advances the draft and last accepted endpoint once, then dispatches the pending
endpoint if present. Never acknowledge a stale proposal or redispatch a rejected span within the same gesture.
The host echoes the bounded trail/cursor and shows “Preview catching up” when input is coalesced or the preview
lags. Retain only bounded display storage. Discrete controls are outside the motion overwrite rule. A requested
keyboard dab either gets the pending slot or returns Busy with a retry route. Pen-up latches finish and the final
endpoint even at saturation, overwriting pending motion if it is newer; equal endpoints with no newer sample
do not make an extra dab. The host drains the in-flight span and final pending span, then commits once.
There is no extra guest finish turn.

**Arithmetic, ideal service estimate.** At **240 input samples/s** and **12 ms/turn** with a turn per retained
sample, arrivals are **4.17 ms** apart and service is **83.33 turns/s** (arithmetic). A FIFO grows by about
**156.67 samples/s**, or **1.88 s** of extra work per second of stroke (arithmetic: 240 × 0.012 − 1).
Under saturation this proposal carries about **2.88 input intervals/turn**, services about **83 spans/s**, and
coalesces roughly **157 intermediate samples/s** in steady state (arithmetic/approximation, ignoring scheduling,
IPC, Begin/finish and preview). The queue is at most **two spans' worth**, one in flight plus one pending endpoint
(count). After pen-up the ideal drain is at most **24 ms** of remaining guest work (arithmetic: 2 × 12 ms).
Use one elapsed hard bound per dispatched turn including its check and one finish deadline of at most **2 ×**
that bound from pen-up (arithmetic for two turns). Charge a turn from when its span is ready, including any
scheduling wait. Hand-off must fit in the finish deadline too. The hard
bound and preview latency require qualification. A slow live guest stays pending until the deadline; no backlog
or retry extends it. There is no promise of 24 ms end-to-end (arithmetic above excludes other work).

**Finish or cancel.** Host checks scope, result shape and cost per span. It checks authority, pinned target/base,
consumer, occurrence and cancellation again at the atomic hand-off. Commit creates one undo step (count),
with redo from accepted native state without guest access. A no-op produces no history. Escape, lost capture,
tool/context change, an incompatible edit, timeout, trap or revoked scope closes the generation, drops draft and
its preview, clears hit regions, repairs focus and rejects all late replies. A release racing cancel has exactly
one terminal outcome (count) on the editor commit path. Cancellation promptly clears UI; accounting survives
until leases, fences and retiring runner work actually end. Autosave, clipboard and writers see committed state.

One capture/sequence/Change model applies to PC brushes, EC mask or puppet tools and FC on-viewer tools, subject
to each host offering a checked edit primitive and target. A bound point pin can take the host-only path; custom
ink or deformation uses spans. Vector adds stable part IDs, native snapping and topology-aware validation.
Animation adds captured scene/exposure identity, editable stroke and cel semantics (including implicit key creation),
and a validation of the resulting authored edit before the same atomic hand-off. See D36d, “Path tools: tangent
handle and offset preview,” and D36c, “Tools and per-stroke plugins.” Native support alone grants no guest route.

## Overlays, drafts and preview

The host paints handles, glyphs, guides, retained guest marks and the transient trail in a viewer-only layer after
compositing. Geometry declares a typed layer/document/media space or a viewport anchor. The host alone maps through
the captured transform for input and current presentation transform for display; sizes/tokens for chrome use
viewport logical points. Reject mixed units and stale hit metadata. Marks follow bound host values, including on
scrub, without guest turns. Other guest marks update only on accepted session replies scoped to the requested
revision, view and time. Historical marks, if displayed, are marked stale and have no hit or action nodes.

Only a qualified preview consumer sees a checked draft evaluation tagged by view, time, authority and generation.
Keep one in-flight evaluation and one newest demand (counts); supersede publication on new input. A previous
authorized preview may be visibly stale. Revoked material detaches. Compare selects explicit source and result
branches and may display proxy resolution with a label. No overlay, cursor, draft preview, unadopted Job choice
or marked stale preview supplies export, headless frames, fresh analysis, clipboard pixels or saved thumbnails.
The export evaluator receives only its own D04 consumer and qualified committed input. Paint layers are separate
objects and are never composited into the exported picture. Adopting native ink or a render is an explicit Change.

## Surface lifetime, failure and consent

The host owns focus, drafts, widget tree, read projections, admitted Job choices and status. Guest turns are
asynchronous under D04 §4 and D13b “Process model.” A View can return a validated keyed tree and a Change.
A host widget carries its own stable edit buffer (including IME composition and local text undo). One in-flight
turn and one pending latest query or unsubmitted live text value per active surface (counts). Replacing a pending
query says nothing about action success. A discrete action when busy receives Busy and can be invoked again.
Committing field text snapshots the whole value exactly once per accepted intent; stale filter results cannot
overwrite text, steal focus, or commit. Scrub and hover are host data/display updates. No background timers.

| State | What the user sees and can do |
|---|---|
| Pending / superseded | Host echo and “Preview catching up” or “Applying”; Escape or Cancel works immediately; stale replies never change committed state. |
| Trap / runner loss | Replace the failed surface with a focused host notice naming the entry and failure. Clear guest controls, mounts' action nodes, marks, hit targets and projections in every window; independently admitted work keeps its authority, or visibly fails if its runner exits. Retry starts a new generation after admission and disposal checks; Close or turn Off leaves the document open. |
| Timeout | Show “Timed out” with Retry/Close after fencing; discard uncommitted Change. Keep any already won host commit and receipt. Process exit and resource disposal are separately observed. Busy and user cancel have distinct labels. |
| Required permission denied, revoked or expired | Unmount affected surfaces and cancel dependent work, including idle mounts. Keep host notice with exact reason and Manage Permissions; retry never grants. Expiry/unknown clock closes time-limited scope. A stale sheet cannot restore it. |
| Optional scope refused or narrowed | Show operation and scope denial. Keep independently authorized controls and views; rebuild from clean projections. No automatic re-prompt. Explicit user action in trusted UI may request eligible narrower proof. |
| Off, removed, blocked, missing or rebind | Keep exact saved placement data and already committed native edits, with host status. Off preserves inert remembered grants; removal retires install identity; reinstallation starts Off with fresh authority. Rebind is explicit, checked and undoable. Editable save/reopen works with unavailable live previews omitted or marked, under D04 writer rules. |
| Job settles | Host presents progress and Cancel. Candidate review has its own generation, even after caller teardown. Compare, Discard, or Adopt once after revalidating target and authority; no partial adoption or undo entry on refusal. |

Trusted Plugins UI owns install, inspection, enable, optional scope controls, exact-digest changes and decisions.
Report installed Off independently of permission, scope independently of activity, and missing occurrence
independently of policy. Package digest, signature/identity and scope diff come from host inspection. An unused
scope remains visible and revocable. Stage a new digest privately; recover to absent or verified Off after an
interrupted install. Check the predecessor generation at activation. Existing pins need their own grants; updates
do not silently adopt added scope. Once binds one eligible invocation (count), retires at settlement and never
resurfaces via cache, queue, panel mounts or restart. Scope/resource checks apply at action admission, reads,
draft validation and hand-off. Disable, narrow or revoke closes dependent publication before acknowledgement.

Consent is a trusted modal over all windows. Guest actions and overlay hits are inert during it. Escape or close
retires the sheet token and restores prior decision and focus. Only current explicitly focused trusted actions
can approve; reject guest, synthetic, stale accessibility actions and held-key repeats. File/clipboard use native
trusted brokers with distinct exact direction, resource and gesture proofs. Offer binding refuses unsupported
powers, including optional network, devices, ambient service or background work, `ui.replace` and native guest UI.

## Native owners and patch order

These are source seams, with the proposed owner named by subsystem. Shared kit work is proposed, including the
host model that R36 §8a says is missing. The per-editor work must bind that model to real focus and edits.
R15 §1 checks the shared widget seams at the named craft-libs pin; each consumer still builds against its lock.

| Owner | Native evidence at pin | Proposed patch and observable result |
|---|---|---|
| Shared canvas/widgets | Synchronous press in `plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:894`; key at `plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:931`; curve and gradient at `plugins-craft-libs/crates/imaging/src/ui/curve/graph.rs:395` and `plugins-craft-libs/crates/color-ui/src/ui/gradient/editor.rs:110`; dialog at `plugins-craft-libs/crates/ui-patterns/src/patterns/form_dialogs/dialog.rs:1661` | Shared schema renderer and focus/action semantics; accessible host composites; in-pass answers; bounded actor mailboxes; scoped Change and retirement guard; preview/overlay isolation. Build as kit adapter to observed widgets. |
| EC Effect Controls | `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/panel.rs:304`, `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:150`, `plugins-effectcraft/crates/ui-egui/src/widgets.rs:130`, `plugins-effectcraft/crates/effects/src/catalog.rs:17`, `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/editors.rs:203` | Supply owned parameter metadata and predicates, named rows/hot numbers, reusable curve widget, presets and key actions. Keep host-owned draft pending until commit. |
| EC comp viewer/tools | `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:221`, `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:319`, `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:326`, `plugins-effectcraft/crates/ui-egui/src/state.rs:11` | Add named viewer scope, field-bound handles and checked tool arm in native dispatcher. Arbitrate keys before layer nudge. Route marks above picture. |
| EC docks and transaction | `plugins-effectcraft/crates/ui-egui/src/app/window.rs:73`, `plugins-effectcraft/crates/ui-egui/src/dock_ui.rs:179`, `plugins-effectcraft/crates/ui-egui/src/panels/dialogs.rs:203`, `plugins-effectcraft/crates/engine/src/session/edit.rs:12`, `plugins-effectcraft/crates/effects/src/plugin.rs:52`, `plugins-effectcraft/crates/engine/src/system/library.rs:858` | Real body focus, trusted pages and detach; bind a session-owned unloadable registry; commit one Change through edit. Ambient command gate bypass at `plugins-effectcraft/crates/engine/src/session/dispatch.rs:85` requires typed principal at each plugin entry and commit. |
| FC Effect Controls and docks | `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls.rs:168`, `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/values.rs:80`, `plugins-filmcraft/crates/project/src/effect.rs:58`, `plugins-filmcraft/crates/ui-egui/src/app/window.rs:164`, `plugins-filmcraft/crates/ui-egui/src/panels/keyboard.rs:722`, `plugins-filmcraft/crates/engine/src/settings/schema.rs:578` | Owned parameter definitions, predicates and gradients; real focus on open/cycle; host pages and trusted management replace inert settings seam. Share visible failure notices with detached docks. |
| FC Program Monitor and transaction | `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:284`, `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:321`, `plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:346`, `plugins-filmcraft/crates/ui-egui/src/value_edit.rs:16`, `plugins-filmcraft/crates/engine/src/lib.rs:1499` | Add selected-clip handles and tool adapter through ToolHost, scope to captured clip/time, isolate overlays, one checked sequence edit. Direct edit and preview routes bypass the command seam at `plugins-filmcraft/crates/engine/src/lib.rs:1098`. |
| PC filter dialog and preview | `plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:410`, `plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:1215`, `plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:1240`, `plugins-photocraft/crates/ui-egui/src/dialogs/filter_preview_worker.rs:24` | Schema to form and smart-filter re-edit; preview compare/pan and handle scopes; use superseding scratch preview with proof checks; OK is one checked Change. |
| PC tool routing, docks and Jobs | `plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:403`, `plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:474`, `plugins-photocraft/crates/ui-egui/src/canvas/tools/mod.rs:763`, `plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:87`, `plugins-photocraft/crates/ui-egui/src/panels/registry.rs:77`, `plugins-photocraft/crates/ui-egui/src/jobs_ui.rs:8` | Add checked tool/handles in picture and filter viewer; claimed keys precede Preflight and temporary tools; named dock mounts, Job review and re-entry via search. Native liquify records/replays steps at `plugins-photocraft/crates/ui-egui/src/dialogs/liquify_ui.rs:7`; no credit for guest warp. |
| PC dispatch and transaction | `plugins-photocraft/crates/engine-core/src/session/execute.rs:14`, `plugins-photocraft/crates/engine-core/src/session/execute.rs:429`, `plugins-photocraft/crates/ops/src/lib.rs:190`, `plugins-photocraft/crates/ops/src/lib.rs:412`, `plugins-photocraft/crates/engine-core/src/jobs.rs:2369` | On the observed dispatch path the native commit records the before-state for History undo. Keep the entire stroke private and enter that commit path once; don't fold sample edits in History. Test fold/undo in the installed route. Guard scratch preview, materialized surfaces and job adoption as the optional check at `plugins-photocraft/crates/engine-core/src/jobs.rs:74` misses consumers. |

Patch order: shared host widgets and real focus with zero-UI panel first; then point handles and viewer-only
painting; then scoped tool draft, mailbox and guarded transaction over that same viewer; then checked custom
mounts/dialogs and review for qualified Jobs, tracker slots and family-based lists. Management and lifetime
fences precede mounting any guest surface. Verify all three actual editors before a shared offer. Unsupported
mounts, slots and commands must give a reason. Withhold preview cadence and advanced profile claims until proven.

First unsupported steps today, from D15 revision 1 §§1, 3 and R15 §2: EC needs schema-driven row predicates,
curve rows, real focus and a plugin tool arm. FC needs owned gradient/predicate metadata and a generic
selected-clip handle layer before an on-viewer tool offer. PC needs generic filter handles and a scoped
plugin action/commit path over scratch preview and native history. EC/FC need host filter pages; PC is the
candidate-review pilot, and EC/FC return an unavailable reason until a review slot qualifies. Tracker keys are
an EC/FC offer to prove, including checked own-placement key writes; PC refuses time-key editing here.
Dock item managers require typed read and edit families before admission in any editor.

## Disposition

Rows identify distinct cited findings or a shared finding's restatement in the verdict. Source-only limits and
unfinished qualification stay open with an owner and a deciding test. Fixture labels are identifiers.

| Finding | Disposition | Decision, evidence or deciding test |
|---|---|---|
| R15 §0 wrong case sample path | Accepted | Use design/cases.tsv if needed; this chapter drops demand counts from that sample. |
| R15 §1 M1 curves citation | Accepted | Use `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/editors.rs:203`. |
| R15 §1 M2 ramp citation | Accepted | Use `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:319`. |
| R15 §1 M3 craft-libs count range | Accepted | Omit the cross-pin tally; R15 §1 locates the last at `plugins-effectcraft/Cargo.toml:258`. |
| R15 §1 M4 dock registry citation | Accepted | Use `plugins-photocraft/crates/ui-egui/src/panels/registry.rs:77`. |
| R15 §1 preview worker boundary | Accepted | Cite `plugins-photocraft/crates/ui-egui/src/dialogs/filter_preview_worker.rs:24` for settle constant. |
| R15 I1 real panel entry, exit, cycle | Accepted | Focus the body, named viewer return and focus restoration. Fixture Focus. |
| R15 I1 EC unnamed rows, number nudges, surprise layer moves | Accepted | Label and claim row keys before layer keys. Fixture Focus. |
| R15 I1 FC conditional, gradient; EC curve | Accepted | Named host widgets and owned metadata ahead of full offers. Fixture Focus. |
| R15 I1 PC custom row without key contract | Accepted | Host widgets plus standard field fallback. Fixture Focus. |
| R15 I2 handle role, stable target order, add/delete, tangent and radius/angle keys | Accepted | Host action list and numeric edit fallback on any offered part. Fixture Handles. |
| R15 I2/I4 viewer pick, including curve | Accepted with change | Keyboard crosshair and explicit confirm; curve template qualified separately with preview rules. Fixture Handles. |
| R15 I3 tool selection and options focus | Accepted | Menu/search opens tool and options; named viewer. Fixture Tool. |
| R15 I3 pointer-only brush and pin add/rotate | Accepted with change | Keyboard dab and path, named Add/Remove, Angle and mode options. No exact raw pen fidelity. Fixture Tool. |
| R15 I3 PC arrow/Alt/Cmd fallthrough | Accepted with change | Claim keys before Preflight; explicit mode choice replaces dependence on raw Alt/Cmd. Fixture Tool. |
| R15 I3 no mode/stroke announcement | Accepted | Host status and selected mode. Fixture Tool. |
| R15 I4 dialog role and preview compare/pan | Accepted | Named modal plus persistent Compare and keyboard pan. Fixture Review. |
| R15 I5 dock row reorder | Accepted | Focused Move Up/Down same intent as reorder drag. Fixture Focus. |
| R15 I6 Jobs Properties unreachable, compare/adopt unspecified | Accepted | Searchable Jobs and named review widgets. Fixture Review. |
| R15 I6 completion silent | Accepted | Host completion status survives guest teardown. Fixture Review. |
| R15 I7 tracker region, frame correction and confidence | Accepted | Named fields/handles plus textual confidence where offered. Fixture Handles. |
| R15 §3 A slider preview supersession and undo on failure | Accepted | Independent host commit, render pending/failed by generation. Fixture Focus and Preview. |
| R15 §3 B host and guest handle echo, reply lag | Accepted with change | Host bindings first; guest dependent geometry follows accepted Change, never synchronous. Fixture Handles. |
| R15 §3 C queued live text and absent IME/local undo | Accepted | Replace pending live value, host text draft and local undo; don't queue deliberate actions. Fixture Focus. |
| R15 §3 D scrubbing marks and supersession | Accepted | Bound marks follow host values; scope old results and strip stale hits. Fixture Preview. |
| R15 §3 P-ACC unbounded chunks | Accepted with change | Bounded spans with explicit lossy motion endpoints, rather than aggregating every raw event. Fixture Queue. |
| R15 §4 AE006 dependent constraint | Accepted with change | Checked dependent update may lag; provide separate accessible boxes and confidence. |
| R15 §4 AE004 source-edge snap | Accepted | No viewer pixel read or computed snap offer; native path editing still needs qualification. |
| R15 §4 AE007 coupled offset | Accepted with change | Dependent circle follows checked reply; source echo immediate. |
| R15 §4 AE011 per-vertex confidence | Accepted | Require accessible per-part status if offered. Mesh offer itself remains open below. |
| R15 §4 AE054 live dependent limb | Accepted with change | Visible mode plus asynchronous dependent geometry; withhold display-rate guest geometry. |
| R15 §4 PR012 empty-canvas rectangle / aspect grip | Accepted with change | Host tool may claim empty canvas; named mode and field controls; rectangle target offer needs proof. |
| R15 §4 PC036 ordered pressure and color-only marks | Accepted with change | Expose retained endpoint pressure and gaps, shape and text; raw pressure fidelity excluded. |
| R15 §4 PC068 filtering native brush input | Accepted | Host tool owns capture; no interception of other tools. |
| R15 §4 PC063 HUD chord | Accepted with change | Use named tool/options command; no arbitrary guest chord or pointer HUD capture. |
| R15 §4 AE008 fit Job and lines | Accepted with change | Host point/path offer and Job review where proved; derived marks never write. |
| R15 §4 multi-touch and guest snap ghosts | Accepted | Withhold those offers; keep native snap and one captured pointer (count). |
| R15 §5 gesture automation and PC replay gap | Accepted with change | Use bounded typed gesture stream and accepted-span recording; synthetic approval forbidden. Fixture Replay. |
| R15 §5 tone parity gaps (curve, smart re-edit, animation, presets, group navigation) | Accepted | Host intents through offered slots; PC animation withheld. Fixtures Focus and Handles. |
| R15 §5 warp parity gaps (selection, options, stroke, cancel, Field access) | Accepted with change | Public typed intents for edit and cancellation; generic arbitrary read/replace of placement State withheld. Fixture Replay. |
| R15 §6 concept undercount | Accepted | Keep independent full-example counts and compare scoped UI increments. |
| R15 §6 missing or invented SDK calls and scalar/image overloads | Accepted | Remove speculative effect code; sketch only typed UI/Change shapes. Test with QUALITY's fresh-author walk. |
| R15 §6 missing centre default / wrong branch or range | Accepted | Explicit centre default, retain persisted hidden values, evaluate active branch only as written. Fixture Focus. |
| R15 §6 mixed sample/dab units and bad grid sizing | Accepted | Type space across samples and result; derive shape, check extent. Fixture Replay. |
| R15 §6 forgetting All / proposed resets | Accepted with change | Single incremental draft API, no incompatible sample setting. Fixture Queue. |
| R15 §6 wrong-entry builder attachment and vague missing target | Accepted | Derived entry-specific declarations and named offer/target refusal. Fixture Tool. |
| R15 §7 scale, high-contrast and raw RGBA | Accepted | Minimum screen sizes, tokens and halo; fail invalid marks and require shape/text meaning. Fixture Preview. |
| R15 §7 RTL, long names and reduced motion | Accepted | Host localization and focus with static motion policy and visual-axis nudge. Fixture Focus. |
| R15 §8 restore gradient-space annotation | Accepted | Preserve explicit gradient space on offers that bind a gradient editor. Fixture Focus. |
| R15 §8 Quad/Points/Mesh tangent deciding test | Open | Editor viewer owners qualify profiles with Handles; point proof alone cannot pass them. |
| R15 §8/§9 PC gesture folding | Accepted with change | Use single commit, per native before-state path in patch list. Installed Undo/Redo proof in Queue and Replay. |
| R15 §9 options-bar traversal and exact egui/bare canvas roles unread | Open | Editor shell owners run Focus and Tool on real accessibility trees; avoid relying on Sense flags. |
| R15 §8/§9 public sources unverified in walk | Open | Design integrator validates any retained external comparator before using it as evidence. This chapter relies on native seams. |
| R15 §9 handbook UI contract unread | Open | SDK integrator checks ui.md against this chapter in the freeze pass, using the fixture duties below. |
| C3-O1, R15 §8 stalled-guest in-pass answers | Accepted with change | Host claim/buttons/cursor/hits/keys only. No public four-tier vocabulary or synchronous guest call. Fixture Tool. |
| R13b §1 M1/M3/M4 UI transaction cite, failure identity, revoke order | Accepted | Native commit path at `plugins-photocraft/crates/engine-core/src/session/execute.rs:429`; failure route/generation and fence-before-ack. |
| R13b §1 M6/M7 continuity and adopted vs live output | Accepted | New update scope checked; committed edit survives availability loss. Fixtures Fence and Preview. |
| R13b §2 EC UI/native and nested bypass | Accepted | Gate typed intents and publish, including detached windows and inherited nested principal. Fixture Fence. |
| R13b §2 FC direct monitor/control/history bypass and inert Settings | Accepted | Trusted management and typed route/commit gate. Fixture Fence. |
| R13b §2 PC optional gate, dialog scratch and retained materialized previews | Accepted | Scope checks on preview consumers including warm surfaces, edit and adoption. Fixture Preview. |
| R13b §3 transition axes, Installed Off and inactive standing grant | Accepted | Separate installation, entry, current scope, activity and placement status. Fixture Trust. |
| R13b §3 bind eligibility, re-enable and Once spend/settle | Accepted | New current proof; one invocation (count), no restored use via mount or restart. Fixture Trust. |
| R13b §3 walk 1 denial/retry | Accepted | Persist refusal; explicit new request subject to current eligible scope. Fixture Trust. |
| R13b §3 walk 2 queued export/revoke race as seen from UI | Accepted | Guard publication including warm output; preserve won receipt; queue reports outcome. Fixture Preview. |
| R13b §3 walk 3 Off with panel open | Accepted | Detach idle actions, hit regions, projections and focus across windows. Fixture Fence. |
| R13b §3 walk 4 update with additional permission | Accepted | Private candidate, scoped compare and predecessor check, explicit rebind. Fixture Trust. |
| R13b §3 walk 5 interrupted install | Accepted | Host coordinator recovers absent or verified Off. Fixture Trust. |
| R13b §3 walk 6 shared runner and scoped revoke | Accepted | Fence only dependent consumers, settle others on actual process loss. Fixture Fence. |
| R13b §3 walk 7 foreign document/Missing | Accepted | Exact inert pin, editable save, no unverified fallback. Fixture Preview. |
| R13b §3 walk 8 process loss and retiring pane state | Accepted | Fence then report, refresh generation on retry, prove disposal separately. Fixture Fence. |
| R13b §3 walk 9 slow live and conflicting clocks | Accepted with change | Elapsed bound with independent finish budget; distinct cancel, timeout and trap. Fixture Queue. |
| R13b §3 walk 10 consent dismissal and late Allow | Accepted | Token retirement, prior state and focus restored across windows. Fixture Trust. |
| R13b §3 walk 11 clock or file changes | Accepted | Recheck scope/time and immutable installed digest, show stale proof or missing. Fixture Trust. |
| R13b §3 close/switch context and remove/block | Accepted | Detach mounts, retire generation, require fresh authority upon reinstall. Fixture Fence. |
| R13b §4 panel read/proposal/edit/media negative tests | Accepted | Typed projection/resolve/commit gates check exact resource and current proof. Fixture Fence. |
| R13b §4 picker/file and clipboard direction/replay | Accepted | Trusted scoped brokers; distinct approved intents and finite lifetime. Fixture Trust. |
| R13b §4 unsupported optional authority including UI replacement/background | Accepted | Offer bind refuses before mounting or scheduling. Fixture Trust. |
| R13b §5 inspection and scope rows | Accepted | Visible digest/signer, maximum, current decision and use; narrower scope review. Fixture Trust. |
| R13b §5 accessible trusted keyboard and all-window fencing | Accepted | Initial Cancel, no default Enter, explicit trusted decision, announcements and live opener. Fixture Trust. |
| R13b §6 route-scoped failure, cache rechecks and preview reuse | Accepted | Proof checks through lookup, insertion, submission and hand-off; discard unauthorized display. Fixture Preview. |
| R13b §6 private candidate adoption generation | Accepted | Independently checked one-shot Change and undo. Fixture Review. |
| R13b §6–8 bounded runtime and real editor evidence affecting UI | Open | Runtime and editor owners run Queue, Tool and Preview with signed hosts; confirm hard bounds, leases and actual disposal. |

## Prospective fixtures

Each is an end-to-end relation through normal host entry points on each editor that offers the feature.
Use deterministic injected turns and a fake clock for mailbox logic, then repeat the corresponding playback or
installed-host observation with the real editor. They are specifications, with no results in this chapter.

| Fixture | Observable sequence | Cheapest wrong implementation it rejects |
|---|---|---|
| Focus | From the viewer open every eligible panel and options scope via command; inspect focus, roles/names, step a number, toggle a long translated hidden row, edit custom IME text under busy turn, reorder a list, then return to named viewer. Compare dry tab/keys and AT roles at changed scale, direction and motion settings. | Update only logical panel focus; inherit unnamed hot numbers; FIFO text callbacks; arrow reaches layer nudge. |
| Handles | Without pointer, select a particular corner/tangent if offered, add/delete a point, pick through viewer, correct a keyed point at a chosen frame and inspect confidence. Hold guest stopped for bound point. Undo/redo exact edit, earlier keys stay put. | All nudges hit first handle; pick commits on pointer only; clobber prior keys; guest required for host echo. |
| Tool | Stall the runner and press in FC ToolHost, PC and EC dispatchers; verify same-pass claim, ring and trail. Invoke PC arrow edit and mode button, Escape with zero edits, then keyboard stroke and one edit. | Synchronous guest hit/press; PC native stand-in modifies the layer; mouse-only stroke path. |
| Queue | Simulate 240 Hz and 12 ms turns (estimate inputs); extend duration without growing inbox, see gap ranges, drain final endpoint. Run R15's 3 s stroke with 25 ms turns (estimate inputs) within the selected deadline; one commit (count). Repeat with timeout, cancel and late replies, and Undo/Redo. | FIFO every sample/chunk; lose pen-up at saturation; replace in-flight input; publish a partial history or reset accumulator. |
| Replay | Nonuniform zoom and rotation: replay the same accepted typed spans through scoped automation; compare exact output and Undo/Redo. Try stale target, out-of-space radius, replay beyond cap and a synthetic approval. | Raw viewer coordinates, untyped radius, nondeterministic resampling, bypass via generic command or approve via replay. |
| Review | Keyboard modal pan and compare, Cancel; then receive candidate completion, select a nonfirst result, compare and Adopt after caller exits. Retry with a stale review generation. | Pointer-only hold; no completion node; second adoption or stale target accepted. |
| Preview | Paint distinctive overlay and private draft; scrub while old render completes, switch theme, export and sample/copy; revoke after warm hit and repeat before writer hand-off. Reopen a missing pin. | Paint into picture buffer; use stale/unauthorized pixels or live hit; require plugin to reopen editable document. |
| Fence | Stage scoped edit and mount two documents using same digest; revoke one, disable an idle detached pane and kill guest during a separate run. Check actual AT nodes, projections, focus, late results, preserved independent grant and eventual disposal. | Only cancel calls or check top-level dispatch; shared revocation kills unrelated grant; settle resources on disconnect. |
| Trust | Interrupt install near index commit. Inspect Off, keyboard enable/deny, close review then deliver late Allow; update with added scope and concurrent revoke, spend Once and retry picker/clipboard with wrong direction or stale proof. Try an optional UI-replace request. | Default approval, UI-only modal, late click accepted, bit grants both directions, reuse retired proof, accept unsupported optional. |

## Impact and withheld guarantees

- D15 revision 1 §2's public tiers, never-coalesced All and raw mode assumptions give way to host semantics and
  one incremental span protocol (count). Throughput changes content under load in stated ways. Revision 1's
  release cap lacked a drain rule; publication now has an explicit terminal boundary, fence and bounded drain.
- Revision 1 §4's essential-motion exclusion is replaced by keyboard dabs and plot/edit paths with default
  semantics. Canvas-dependent geometry can lag. Custom widgets use a closed host vocabulary and actions.
- Explicit preview/overlay separation, consent focus, surface detach and scoped recovery are contract duties.
  Declared handle profiles, tracker automation and Job candidates are qualified offers, with precise refusal until
  evidence. The observed warp, tracking and brush paths are native seams. Real-host accessibility,
  runtime latency/budget and cross-editor integration remain unverified.
- D04 §1 needs the repeated private update duty inside one admitted Change and the final atomic gesture hand-off;
  §2 needs explicit preview/overlay consumers and exclusion tests. D04 §4 still owns runtime placement.
- D13b §§1.3, 2.3–2.4, 3, 5 and 8 need a single stop clock, surface fences even when idle, consent token
  lifetime and digest/permission generation on sessions. Apply R13b §§3 and 5. D38's runtime alternative remains
  a separate decision; fold the simplified D15 author surface into its §8 amendment and recount after examples.
- sdk.md parameter and interaction sections and ui.md tool, session and accessibility sections need the bounded
  incremental span, host key semantics, loss rule, recording and one Change. D36d “Path tools” All/Latest is stale
  for the base offer. D36c “Tools and per-stroke plugins” should apply the same lossy span rule and leave uncapped
  native device streams to the editor. R36 §3 should say Armed Change repeats *private* draft updates, then
  publishes once. D35 needs that family as noted in R36 §8a. D30 §7's one execute assumption holds only for
  the final checked commit, never for each span or an arbitrary native command; D30 §5.1 session actions need
  the same scopes and explicit host intents before recording/replay. Other downstream gap and offer rows cited
  by R15 need review before promotion.
