# R15b · Walk of the panels and tools chapter, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R15b, returned by 08:16 UTC. Independent walk of [D15 revision
> 2](D15-ui-session-r2.md). Blocks the gesture section: turn cost grows with span length, and coalescing changes the
> result of all three brush classes tested. Answered on paper by [D15 revision 3](D15-stroke-protocol-r3.md).
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R15b · pins plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-libs `51a9d4eea55d`; committed design inputs at plugins-home
`ed2af48` · Opus Medium independent review; source reading and arithmetic only. Nothing was built or run.

Inputs were confirmed by command before reading: all four pins match, and D15-ui-session-r2.md plus the six
supporting drafts are present. The three committed chapters read from `ed2af48` (D15 r1, D04, D13b).
"D15" below means revision 2 and its section titles. "CL" means `plugins-craft-libs`.

## 1. Stroke arithmetic and the coalescing rule

**Recomputation.** Inputs: f = 240 samples/s, t = 12 ms per guest turn (D15 "Arithmetic, ideal service estimate").

| Quantity | Generator | Result | D15 says |
|---|---|---|---|
| Arrival interval | 1000 / f | 4.17 ms | 4.17 ms ✓ |
| Service rate | 1 / t | 83.33 turns/s | 83.33 ✓ |
| FIFO growth | f − 1/t | 156.67 samples/s | 156.67 ✓ |
| FIFO extra work | f·t − 1 | 1.88 s per s of stroke | 1.88 ✓ |
| FIFO drain after 1 s, 3 s, 10 s stroke | (f·t − 1)·T | 1.88 s, 5.64 s, 18.8 s | (not stated) |
| Inputs per span under saturation | f·t | 2.88 | 2.88 ✓ |
| Samples never seen by guest | (f − 1/t) / f | 65.3 % | "157/s" ✓ |
| Drain after pen-up | 2·t | 24 ms | 24 ms ✓ |
| Same at R15's 25 ms turn | f·0.025; 2·25 ms; 1 − 1/6 | 6 inputs/span; 50 ms; 83.3 % unseen | (fixture input only) |

The stated numbers are right **for a fixed cost per turn**. Two things the arithmetic does not cover:

- **Turn cost grows with span length.** A spacing brush does work in proportion to distance. Coalescing makes
  spans longer, so turns get longer, so spans get longer still. Model: t = c + d·(v·t/s), giving
  t = c / (1 − d·v/s), with c = fixed overhead, d = cost per dab, v = pointer speed, s = dab spacing.
  With c = 4 ms, d = 1 ms, s = 3 px (illustrative inputs): v = 1000 px/s → 6 ms; 2000 → 12 ms (the chapter's
  figure); 2500 → 24 ms; 2900 → 120 ms; 3000 → unbounded. So the 12 ms case is a balance point, not a constant.
  The 24 ms drain holds only below the speed at which d·v/s reaches 1. Above it, "bound work per span and
  refuse out-of-contract extents" (D15 "One incremental rule") is reached. D15 also says the host advances the
  last accepted endpoint only after a checked reply, and never redispatches a rejected span. Read together, the
  next span starts from the same old endpoint and is even longer. It is refused again, so the stroke stalls
  until timeout. D15 does not say whether a refused span cancels the gesture, leaves a gap or is split.
- **The finish deadline has no room for hand-off.** D15 sets a per-turn hard bound B and a finish deadline
  "at most 2 × that bound from pen-up", then says "Hand-off must fit in the finish deadline too". If a guest uses
  its full allowance on both drain turns (2B = 24 ms at B = 12 ms), the hand-off has 0 ms left. A conforming
  guest then times out at every saturated pen-up. The deadline must be 2B + H, with H a named hand-off budget.

**Brush 1 · a dab brush where every sample is stamped** (stamp per input event, e.g. scatter or spray).
At 240 Hz and 12 ms, 65.3 % of samples never reach the guest. At 25 ms, 83.3 % never do. The committed stroke
has fewer stamps than an uncoalesced one, and the number depends on machine load. A spacing-based dab brush
can place dabs along each span's chord with linear interpolation. Then the chord-against-arc error is small:
at radius 50 px and 1 rev/s the sagitta is 0.036 px; at 5 rev/s it is 0.89 px, and chord/arc is 0.994.
But that brush needs to carry the leftover spacing distance from one span to the next. Native PC Liquify keeps
it as `cur.carry` (`plugins-photocraft/crates/algo/src/liquify.rs:585`–`596`). D15's guest sees only "the prior
checked draft" and spans (`on_segment(draft, segment)`, D15 "What the author writes"). Nothing carries
stroke-local state. Without it, the author must restart spacing at each span start, so dab density
follows load. The other option is to hide state in instance memory. D13b §1.2 step 4 keeps a Session instance
alive "for its exact binding". Hidden state breaks deterministic replay and can leak across strokes and
documents. **Not the same as uncoalesced.** D15 tells the author: "A workflow needing every raw sample needs a
different qualified offer". It does not tell the author that spacing state is impossible. It does not tell the
user. "Preview catching up" is transient, and the commit status does not say the stroke was simplified.

**Brush 2 · smudge or liquify (path-dependent).** Each span is a straight chord, so displacement direction is
the chord's, not the tangent's. Smudge pick-up order follows retained endpoints only. Hold-still tools are worse.
In native PC Liquify, Bloat, Pucker and Twirl act by elapsed time, with each recorded point a dab
(`plugins-photocraft/crates/algo/src/liquify.rs:95`–`98`, `:115`–`124`). The dialog feeds every point
(`plugins-photocraft/crates/ui-egui/src/dialogs/liquify_ui.rs:478`–`484`). Under D15 a mouse held still sends
no motion, D15 has "no tick stream", and there are "No background timers" (D15 "Surface lifetime").
So a plugin Bloat does nothing while held still, and under load it loses most of its time-weighted dabs.
**Not the same.** D15 does not say that time-based tools are out of reach. Neither the author nor the user is told.

**Brush 3 · pressure ink with a spike inside a coalesced range.** Only the newest tuple survives. A one-sample
spike is a retained endpoint with probability about 1 / (f·t) = 0.35 at 12 ms, and 0.17 at 25 ms. Otherwise
the width profile is the straight line between the endpoints, and the spike vanishes. **Not the same.**
D15 tells the author ("No promise to preserve … a pressure peak"). The PC036 disposition says gaps are exposed.
But the guest gets only the range's sequence numbers, not a summary of what was lost. The user is not told.

**Verdict on the rule.** It bounds the queue as claimed. But it changes committed pixels as load varies for all
three brush classes. Two of them (spacing dabs, time-based tools) cannot be written correctly at all.
The lowest-cost fix that stays bounded has two parts. (a) Add a host-held, capped stroke-state value: returned
with each Change, fresh at Begin, recorded for replay. (b) Add a fixed-size summary per span: arc length,
minimum and maximum of each axis, elapsed time, and at most K decimated points. Then state per brush class what
still differs, and say "simplified under load" in the commit status.

## 2. Keyboard-only walk

Legend: **P** possible under revision 2's contract alone; **N** possible only after the named native change;
**B** still blocked (no owner named, or a collision unresolved).

Facts the walk rests on:
- EC panel keys set only logical focus (`plugins-effectcraft/crates/ui-egui/src/app/window.rs:73`–`78`).
  FC does the same (`plugins-filmcraft/crates/ui-egui/src/app/window.rs:164`; cycle at
  `plugins-filmcraft/crates/ui-egui/src/panels/keyboard.rs:722`–`731`). PC moves real focus
  (`plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:87`–`96`).
- CL `ToolHost` gives a canvas with the keyboard Nudge, Delete, Submit, Cancel and Kept keys
  (`plugins-craft-libs/crates/ui-canvas/src/canvas/tool.rs:96`–`125`). It has **no keyboard cursor or plot mode**.
  Every tool gesture starts from `press(pointer)` (`tool.rs:894`).
- FC's monitor runs `ToolHost` (`plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:342`), and so does PC.
  **EC does not use `ToolHost` anywhere in `crates/ui-egui`.** Its tools are a closed enum
  (`plugins-effectcraft/crates/ui-egui/src/state.rs:11`), and its viewer handles are raw `Sense::drag` nodes
  (`plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:326`).
- D15's fixed brush keys collide with native bindings. Space plays in EC
  (`plugins-effectcraft/crates/engine/src/cmd/frontend.rs:43`–`46`) and in FC
  (`plugins-filmcraft/crates/engine/src/shortcut_presets.rs:170`). In PC, holding Space gives the Hand tool
  (`plugins-photocraft/crates/engine-core/src/prefs/shortcuts.rs:137`), run by `ToolHost::momentary`
  (`plugins-craft-libs/crates/ui-canvas/src/canvas/tool_host.rs:606`–`617`). Brackets are clip volume in an FC
  preset (`shortcut_presets.rs:225`–`226`). D15 says "Tool input consumes claimed keys", but it does not name a
  claim scope for a keyboard stroke, so Space either dabs or plays. "Enter begins at keyboard cursor" also
  needs a cursor that no patch row owns.

| Step | EC | FC | PC |
|---|---|---|---|
| Place plugin effect | **N**: Quick Apply reaches registered commands (`engine/src/menus.rs:660`); plugin needs registry (EC docks row) and real focus (`app/window.rs:73`) | **N**: owned definitions (`crates/project/src/effect.rs:58`), real focus on open/cycle | **N**: menu/command then dialog focus scope works today for native filters; plugin needs schema→form (`dialogs/filter_dialog.rs:410`) |
| Change custom control | **N**: rows and hot numbers unnamed (`panels/effect_controls/rows.rs`, `widgets.rs:130`); "named rows" patch | **N**: number rows already named (`effect_controls/values.rs:80`); custom needs host widgets | **N**: CustomRow closures today; host widgets replace them |
| Move on-canvas handle | **N**: X/Y fields today (`rows.rs:337`); Handles list needs viewer scope; arrows can nudge layer (`effect_controls/panel.rs:8`–`14`), patch "arbitrate keys" | **N**: no handle layer; fields today (`values.rs:107`); patch names selected-clip layer | **N**: dialog fields only; generic filter handles named |
| Paint with plugin brush | **B**: no ToolHost, no viewer node, no keyboard cursor owner; Space = play | **B**: ToolHost present but no keyboard cursor; Space = play, brackets = volume | **B**: arrows reach `Preflight::key` nudge (`canvas/tools/mod.rs:474`–`485`, patch named), Space = Hand hold, no keyboard cursor owner |
| Cancel | **N** after tool arm | **P** once tool runs in ToolHost: `ToolKey::Cancel`, Escape mid-gesture cancels (`tool.rs:930`) | **P** same |
| Undo | **N**: `Session::edit(label, merge)` (`engine/src/session/edit.rs:12`) | **N**: `edit_sequence_as(label, merge)` (`engine/src/lib.rs:1497`–`1502`) | **N**: history record or coalesce (`engine-core/src/session/execute.rs:427`–`438`) |

The undo row has an unstated condition. All three hosts fold an edit into the previous undo step when the merge
or coalesce key matches. PC does this when `st.coalesce == key` (`execute.rs:427`). If two plugin strokes in a
row commit under the same key, such as a key per tool, they become **one** undo step. D15's "Commit creates one
undo step" needs "with no merge key, or a key unique to the gesture". The Queue fixture needs two strokes in a
row giving two undo steps.

## 3. Screen-reader walk

What is announced, taken from D15's own table. The channel exists: CL `announce`
(`plugins-craft-libs/crates/ui-contract/src/runtime/access/live.rs:54`) is used in PC
(`dialogs/adjust_dialog.rs:139`) and FC (`panels/home.rs:408`). **EC calls it nowhere**, and no EC patch row
names wiring it up.

1. Place effect: "Effect Controls, group"; the effect's named group and disclosure state. In EC today there is
   no row name (R15 I1). After the patch: label from the declaration.
2. Custom control: "Tone preset, radio group"; "Soft, radio button, 1 of 2, checked". On action: pending, then
   commit or Busy status.
3. Handle: "Picture, canvas"; "Handles, listbox"; "Effect, Centre, point 1"; X/Y spinbuttons with units and value.
4. Brush: "Smooth, tool button, selected"; options group; "brush canvas, cursor 120, 84"; "stroke started";
   possibly "preview catching up" (coalescing onset); "committed" or "cancelled". At 240 Hz with any guest
   slower than 4.17 ms, coalescing starts on **almost every stroke**. Announcing its onset would then speak on
   every stroke. Announce it once per stroke at commit ("simplified"), not at onset.
5. Cancel: "cancelled". 6. Undo: the host's undo label, e.g. "Undo Smooth".

What a plugin can still get wrong:
- Labels that are present but misleading. "Soft" bound to an action that sets Strong passes validation.
- Meaningless defaults: a declaration named `opt2` becomes the readable name "Opt2".
- Labels it does not localise.
- Summary text that misstates confidence.
- Units that do not match the numbers.
- Slow replies: long "pending" stretches and frequent Busy results.

What it cannot get wrong: role, focus placement and return, state, presence of the standard field fallback,
announcement timing, consent focus, key precedence. All of these are host-owned, and unknown widgets are refused.

## 4. Failures

| Case | Native state traced | What the user sees | Document |
|---|---|---|---|
| Tool traps mid-stroke | `ToolHost::cancel` takes the gesture and swallows the rest of the held press (`tool_host.rs:925`–`929`); `CancelReason` has no trap, timeout or revoke variant (`plugins-craft-libs/crates/behavior/src/value.rs:93`–`110`), so D15's distinct labels need a host mapping | Trail and draft vanish; host notice; the whole stroke is lost, with no keep-accepted-spans option | Intact: draft private, no commit |
| Panel stops answering | Host sliders keep their own drafts (D15 "Host capture"); one in-flight and one pending turn | Sliders still commit; custom actions return Busy; after the bound, "Timed out" with Retry/Close | Intact |
| Permission denied mid-gesture | Grant generation pinned at Begin, rechecked at hand-off | Stroke cancelled with exact reason and Manage Permissions; no re-prompt | Intact; stroke lost |
| Autosave mid-stroke | PC clones each document (`prefs/prefs_ui/save.rs:241`–`252`); its only pause is Apply Data Set preview (`:238`); native brushes commit at release (`tools/eraser_ui.rs:107`); EC checkpoints the session (`plugins-effectcraft/crates/automation/src/autosave.rs:51`) | Nothing | Intact **only if** the plugin draft stays out of the live document. That holds for D15's private draft, but no fixture covers it; add autosave mid-stroke to Queue |
| Two documents, same tool | Focus or document switch is a context change: the first gesture cancels. The Session instance lives per binding (D13b §1.2 step 4) | Clean cancel | Writes cannot cross: the target is pinned. **Content can be wrong**: lacking a stroke-state API, authors keep state in instance memory, which survives into the other document's stroke (wrong dab spacing or stale tip) |

No failure partly writes a document. Two cases change committed content or history without any error: hidden
instance state (§1, brush 1) and merge-key folding (§2).

## 5. Overlays

D15's isolation argument holds for export and thumbnails. Marks are painted in a viewer-only layer after
compositing. PC thumbnails come from the composite (`plugins-photocraft/crates/format/src/store.rs:97`–`110`).
There are two leaks, and D15's exclusion list (D15 "Overlays, drafts and preview") covers neither:
- **Screenshot route, overlays.** Automation `ui.screenshot` captures the window, so it includes host-painted
  plugin marks and plugin-supplied label and summary text
  (`plugins-effectcraft/crates/automation/src/tools.rs:601`–`613`;
  `plugins-photocraft/crates/ui-egui/src/control/dispatch.rs:339`). That is by design for a UI capture. But
  agents read these images, so plugin text reaches an automation reader. D15 should list screenshots as a
  consumer that includes overlays, and mark plugin text in captures as plugin-sourced.
- **Sampling route, draft preview.** EC's eyedropper and Info panel read the **displayed frame**
  (`plugins-effectcraft/crates/ui-egui/src/panels/fx_widgets.rs:208`–`226`; `panels/info.rs:27`–`42`).
  If a draft or stale preview is what the viewer shows, its pixels become a committed colour value. PC samples
  the document (`canvas/sampling.rs:1`–`2`), so it is safe. Add "viewer sampling" to the excluded consumers, or
  make sampling read committed input.

## 6. Disposition sample (rows 3, 6, …, 75 of 82)

The counts are confirmed: 59 Accepted, 18 Accepted with change, 5 Open (82 rows, counted by command).

| Row | Finding | Reflected? |
|---|---|---|
| 3 | M2 ramp citation | Yes: EC viewer row; `viewer.rs:319` is the ramp guide |
| 6 | Preview worker boundary | Yes: `filter_preview_worker.rs:24` is `SETTLE_MS` |
| 9 | FC gradient/predicate, EC curve | Yes: EC and FC patch rows |
| 12 | Viewer pick incl. curve | Yes: colour/curve row; "qualified separately" only implied by the profile sentence |
| 15 | PC arrow/Alt/Cmd | Yes: PC tool row and mode options; the Space-Hand stand-in is not handled |
| 18 | Dock reorder | Yes |
| 21 | Tracker | Yes |
| 24 | Live text, IME | Yes ("Surface lifetime") |
| 27 | AE006 dependent | Yes ("can visibly lag") |
| 30 | AE011 per-vertex confidence | Yes: overlay row; mesh remains Open |
| 33 | PC036 pressure and gaps | **Partial**: the guest gets range IDs, not a gap or pressure summary; the user is told nothing |
| 36 | AE008 fit Job | Yes |
| 39 | Tone parity | Yes |
| 42 | Invented SDK calls | Yes: sketches only |
| 45 | Forgetting All / resets | Yes, but removing the accumulator removed spacing carry (§1) |
| 48 | RTL, long names, motion | Yes |
| 51 | PC gesture folding | **Partial**: single commit stated; per-gesture key not stated (§2) |
| 54 | Handbook unread | Yes (Open, owner named) |
| 57 | Continuity | Yes |
| 60 | PC scratch and warm previews | Yes (PC dispatch row) |
| 63 | Denial/retry | **Partial**: "retry never grants" and no re-prompt are present; "persist refusal" is not in the text |
| 66 | Update with added scope | Yes |
| 69 | Foreign document/Missing | **Partial**: editable save present; "no unverified fallback" absent |
| 72 | Consent dismissal | Yes |
| 75 | Negative tests | Yes |

Result: 21 of 25 reflected, 4 partial, 0 absent.

## 7. Simplicity

| Task | D15 count | Recount | What D15's count leaves out |
|---|---|---|---|
| Sliders | 1 | 1 | Nothing, beyond what scaffolding already excludes |
| Custom control | 3 | **4** | The bound draft. D15 says the handler returns "a Change setting the Amount field in the bound draft", and revision 1 counted it |
| Point handle | 2 | 2–3 | The host anchor vocabulary (`LayerCentre`) if authors choose a default |
| Brush | 4 | **7–8** | Span sequence range and its meaning; optional axes (pressure, tilt, time present or absent); the Size option; Begin-as-dab; Busy for keyboard dabs; **stroke-local state (missing, §1)** |

What could be removed:
- Let a host widget bind straight to an enum or bool parameter. The radio-group example then needs no handler
  and no Change, and the custom control count is 2.
- Drop the onset announcement for coalescing (§3).
- Make the keyboard dab a zero-length span through the same pending slot, so there is no separate Busy rule.
  D15 already almost does this.

## 8. Verdicts

| Section | Verdict | Exact change |
|---|---|---|
| What the author writes | Revise | Count the bound draft (custom = 4) and the brush at 7–8, or add the stroke-state value and recount. Show a parameter-bound widget with no handler |
| Keyboard, access and automation | Revise | Name the keyboard-stroke claim scope and resolve Space (EC/FC play, PC Hand) and brackets (FC volume). Announce coalescing once at commit |
| Gesture protocol and atomic change | **Block** | Missing: stroke state; span summary; refused-span rule (split, not refuse); deadline 2B + H; the speed bound under work proportional to length; one undo step only with a gesture-unique merge key |
| Overlays, drafts and preview | Revise | Add viewer sampling (EC `fx_widgets.rs:226`) and UI screenshots to the consumer list |
| Surface lifetime, failure and consent | Accept | Optional: map trap, timeout and revoke onto `CancelReason`, or add variants |
| Native owners and patch order | Revise | Add rows: CL `ToolHost` keyboard cursor and plot mode; EC adoption of `ToolHost` (EC has none); EC `announce` wiring |
| Disposition | Accept | Fix the four partial rows' text (33, 51, 63, 69) |
| Prospective fixtures | Revise | Queue: spacing brush across spans; a fast flick past the extent; two strokes in a row giving two undo steps; autosave mid-stroke. Fence: two documents with one tool and stateful author code |
| Impact and withheld guarantees | Accept | — |

**Three required changes**
1. **Make strokes correct, not only bounded.** Add a capped, host-held stroke-state value: fresh at Begin,
   returned with each Change, recorded for replay. Add a fixed-size summary per span (arc length, minimum and
   maximum of each axis, elapsed time, at most K decimated points). State per brush class (sample-stamped,
   spacing, path-dependent, time-based) what still differs under load, and show "simplified under load" in the
   commit status. Withhold time-based hold-still tools explicitly.
2. **Close the queue's edge cases.** Long spans are split by the host to the declared extent, never refused into
   a stall. Finish deadline = 2B + H. State the speed above which turn cost diverges. Commit with no merge key,
   or one unique to the gesture, so each stroke is its own undo step. Add the four Queue cases above.
3. **Give the keyboard stroke a native owner.** Add a keyboard cursor and plot mode to CL `ToolHost`, a ToolHost
   adoption for EC, and a stated claim scope. Choose a dab key that does not take Space from EC/FC playback or
   the PC Hand tool, or state that the claim covers exactly the edit scope and announce it. Wire EC to CL
   `announce`.
