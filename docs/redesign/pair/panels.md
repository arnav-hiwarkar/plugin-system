# What a plugin can put on screen

**A panel is a view onto an authorized model.** Its author declares a location, controls and interactions. Craft UI lays them out, paints them, runs immediate interactions and exposes the same semantics to accessibility. An optional worker handles domain-specific events. The app decides what an edit means and when it becomes durable.

This is the proposed UI contract for [ADR 0002](../../decisions/0002-portable-plugin-kit.md). It resolves the [author challenge](author-challenge.md) and takes precedence over alternatives in the research. See [author code](author-api.md), [exact Craft UI changes](framework.md), [drawing primitives](drawing.md), [gesture tests](interaction.md) and the [Plugins window](../ui.md). None of these bindings ships in the captured apps.

## A useful first experience

A lighting artist installs **Paper Light**. With only the effect enabled, a generated inspector appears in Effect Controls. Previewing and animating strength already work. The artist enables the optional controls entry, opens its panel from Window, docks it beside the viewer and puts a compact preset picker below the native parameters. A second instance on the same clip must be explicitly focused before the controls can retarget. Removing the panel leaves the effect, keyframes and native inspector intact.

In the Info panel's host menu the artist can choose **Use for this panel…**. The picker shows Built-in, each eligible provider, the information it will display, what native functions would go away and any missing rights. Preview with fixtures first. Activating the selection is local to this app profile and workspace. Keep a provider badge, Restore built-in, close, layout controls, panel shortcut, context help and status outside guest content. Try the same archive in FilmCraft with fresh approval. If an optional slot is absent, the standalone panel can still work.

## Author surface vocabulary

| Declaration | What the host supplies | Limit or recovery |
|---|---|---|
| Parameter schema or preferences | Number, unit, range, choice, color, point, path through picker, flags, groups, reset, mixed state, expression/animation affordances where qualified | Schema-only controls require no UI guest. Restore saved choice by ID even if labels change. Credentials and grant controls are host-only. |
| Command, context action, palette, key suggestion | Namespaced command, translated label, selected target, eligibility explanation, host history and shortcut conflict UI | Contribute to named groups only. No interception of Save, Undo, emergency stop, panel restoration or reserved chords. |
| Append | Named menu section, toolbar group, inspector group, optional tab, list column, row accessory, panel footer or status item | Each anchor declares shape, order, maximum count, data and allowed actions. Host controls overflow, wrapping and focus order. No traversal of surrounding widgets. |
| Panel or task pane | Dock, split, float, resize, close, restore, search, keyboard route, visibility and per-instance view state | Use the app's own dock or task-pane model. Host creates OS windows. Multiple views need explicit instance support. |
| Alternative body | A host slot with an explicit semantic role, e.g. Info, a catalog summary, or a BOM table | Opt-in by user. One selected provider, no replacement chains. On fault restore the live built-in immediately. |
| Form, wizard or progress view | Typed fields and validation, cancel, progress, a final host-owned review if needed | Host controls modality. A guest cannot nest prompts, hold an edit lock through a wait, choose a destination or self-confirm. |
| Graph, curve, timeline lane, table, meter or plot | Native component, versioned data source, typed gestures and stable row/object keys | Prefer host components. Virtualize, bind to bounded feeds and expose textual equivalents. |
| Custom canvas and overlay | Checked vector scene, hit regions, retained resources, host-shaped text, semantic tree, transforms and optional input capture | Read-only overlays never intercept input. Editor tools capture only while selected and in their authorized viewport. Scene pixels stay out of exports. |
| Content preview or owned object | Reference to a validated image, audio analysis, thumbnail or generated fallback, with explicit units, color and fidelity | A view cannot sample underlying pixels without a data grant. A document object has its own saved-state and export contract. |

No guest egui, HTML, native widgets, paint callbacks, raw GPU pointers, dynamic fonts in chrome or arbitrary code in bindings. A native helper uses exactly the same surface protocol. Preserve trusted application controls and the primary editor. An alternate document display can open as a separately identified view. Replacing the main viewer, timeline, send gate, transport safety controls, Plugins, consent, security warnings, project recovery or app shell is outside the offer.

## The adapter publishes a slot contract

```text
Slot<V, A> = {
  id, major, minor, role, modes, cardinality, target_kind,
  projection_schema: V, action_schema: A, required_operations,
  required_semantics, allowed_controls, dimensions, resource_limits,
  provenance, obligations, restore_action
}
Surface = { entry, local_id, required_slots, optional_slots, view_schema, fallback }
Mount = { principal, surface, slot_version, workspace, panel_instance,
          document_incarnation, viewport, mount_generation }
Frame = { mount, tree_revision, projection_cursor, transform_revision, input_ack }
```

Generate Rust builders, offer files, a compatibility explanation and fixtures from the operation and slot registries. The guest cannot fabricate a host-issued mount token. Missing optional placements produce an explicit report. A missing required slot makes the associated entry unavailable in this host. A malformed package fails inspection. A package that is valid but has only unavailable entries stays disabled and explains why.

For Info, offer a read-only summary of the focused effect, empty state, freshness and navigation back to its native inspector. An unrelated document readout or media-path disclosure is not inherited. A higher-obligation slot such as a layer list must supply selection, reveal, filtering, keyboard navigation, lock state and an unavailable-item treatment. Test the actual semantics against fixtures before exposing replacement. Treat a full alternative editor as a new versioned projection with its own obligations. A new slot requires an app change.

### Four identities that must never collapse

1. **Authorization.** Use the [full grant key](../SDK.md), with profile, app, installation, exact content, entry, execution class, right, scope and generation. The app intersects the grant with actual operation effects. A selected panel gets no implicit access to another entry or the displaced view's inputs.
2. **Saved place.** A bounded host-issued persistent key maps to package, entry, surface and instance identity. Keep it stable across reorder, translation, restart and missing-package recovery. Do not look up by title, index, Rust discriminant, debug string or a recyclable session number. Validate imported keys and remap collisions before dock reconciliation. An imported position is inert.
3. **Provider choice.** Store locally under profile, app, workspace, slot and slot major, with exact installation, content digest, entry and surface. Never trust a choice in an imported workspace, project, preset or selection. Revalidate it against current policy every time. Approval does not choose a replacement. A replacement does not rebind an existing project instance.
4. **Current mount.** Give every attachment and reattachment a fresh generation and one owning viewport. Event, resource, gesture, pending reply and accessibility IDs include that generation. A float move retires the old routing target before the new one accepts input. Keep persistent presentation state separate from typed project state, ephemeral drafts and sensitive content.

The [dock experiment](experiments.md) showed that hiding an unregistered tab retains a hidden position. Merely registering it again did not reshow it. Keep a visible, inert, host-rendered placeholder for a previously visible missing panel. A deliberately closed panel stays closed. Restore it through the checked workspace visibility operation on request. A replaced body always keeps its built-in dock key.

### Narrowing a projection is a revocation

When selection moves from A to B and the grant follows selection, the permitted object set changes even if the user changed no settings. Fence the old scope, drop the worker store, parked continuations, model, resources, derived data and queued messages, then create a fresh mount generation and projection for B. Never pass the old model to a guest for scrubbing. Preserve only bounded host-owned presentation preferences such as a collapsed group. Partition scratch storage by scope and forbid persisting arbitrary projection-derived content into broader preferences, logs or shared options. A separate continuing grant must explicitly authorize any longer-lived result.

Test with a reducer that remembers an A-only sentinel in memory and returns it on its next view. Switch to B during a deferred reply and assert the old store cannot resume, the next mount starts clean and neither the visual nor accessibility tree, retained surface, clipboard nor local diagnostic contains that sentinel.

### Switching and failure behavior

| Situation | Required transition |
|---|---|
| User selects an eligible provider | Verify fresh host activation bound to slot, principal and rights. Stage and validate the first snapshot offscreen. Swap the body only when ready. Retire old captures and state. Transfer focus to the equivalent control or host title. |
| Two providers compete | Default to built-in. Show both in stable order. Preserve the user's choice. No priority bids or automatic fallback to a third party. |
| New digest, including dev reload | Keep the existing valid binding. Stage the candidate disabled. Require independent approval and explicit rebind. Failed staging leaves the prior binding unchanged. |
| Patch base missed | Suspend hits and actions, request one fresh snapshot. Retain inert content only while its projection is still authorized and current. If resync fails, recover as for a fault. |
| Malformed, over-budget, trapped or incompatible body | Retire that mount. Restore built-in and focus for replacement. Isolate an independent panel with a reason and retry action. Do not retry a broken body every frame. |
| Selection, visibility, scope or grant lost | Immediately remove affected text, imagery, semantics, hit regions and captures. Invalidate pending work and dependent UI caches. A now-unauthorized replacement restores the built-in. Hidden views hold no live data subscriptions without separate background authority. |
| Crash during startup or repeated mount failure | Before mounting, durably mark the candidate in the local recovery journal. Clear after the host observes a healthy first frame. An unresolved marker starts with native bodies, explains the interrupted activation and offers manual retry. Safe mode and layout reset need no guest. |

## Fast interaction without a guest paint loop

**One source, compiled against the app's qualified Craft stack.** Put the toolkit-free model and validators in the kit. Its optional `integrations/craft-ui` lowers checked views to Craft UI. General focus, dynamic scope, retirement, drawing and tablet support belong in craft-libs. The app passes projections and consumes intents. No per-app redraw implementation or second egui in a process. [Framework details](framework.md) trace every seam. A host with unresolved dependencies can still expose commands or computations.

- Start with a static validated tree. Resolve tokens for density, contrast, font roles, spacing, focus, icons and motion on the host. Reflow split views into stacked content at constrained width. Use disclosure and overflow menus for secondary actions. Preserve keys and focused fields across density, language, zoom, RTL and theme changes.
- Stage a complete keyed patch against a base revision. Validate tree, actions, semantic relationships, constraints, resources, byte counts and worst-case tessellation. Reject stale generations, invalid references, duplicate keys or cycles atomically. Derive dirty subtrees on the host. A claimed unchanged revision cannot hide different data. One request in flight per visible surface. Bound total cost across mounts and entries per principal and per app.
- Local bindings permit comparisons over authorized values, enable/hide, finite clamping, typed interpolation and a finite acyclic set of parameter links. Reject cycles, inconsistent bounds and multiple writers. No expression evaluator. Echo a 200-sample slider gesture locally and commit one validated parameter group. Complex guest responses are asynchronous and supersedable. Measure, draw, accessibility queries, memo replay and idle do zero guest work.
- Virtual collections request one visible interval plus bounded overscan against a projection snapshot. Key row pages by filter, sort, cursor, range and revision. Retain selection by item key. Preserve later text when delayed replies arrive. A page outside its requested range fails as a unit. Skeleton rows are nonactionable. Count and kind can themselves be sensitive. Expose only authorized counts or an unknown total. Use a single keyboard entry and directional movement for dense grids, with an explicit enter/exit mode for embedded text controls ([W3C grid guidance](https://www.w3.org/WAI/ARIA/apg/patterns/grid/)).
- For drawing, start with a native plot or graph, then a retained vector scene, then host-produced pixels. Use one checked coordinate map for painting, hit testing and accessibility bounds. Host supplies clips and layer order. Predicted ink may drive local echo only. A lost required input chunk cancels the stroke. Drop-oldest is appropriate for a display feed with peak preservation, never accepted stroke samples, note-offs or final actions.
- Keep actions semantic. A drag must also work through a non-drag control and keyboard alternative where applicable. Check effective size and spacing after clipping and zoom ([dragging](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html), [targets](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)). Real platform assistive actions remain usable. Application automation, guest-generated input, injected file drops, generic dialog confirmation and queued presses from another window cannot grant authority. If the platform cannot separate these paths, keep the privileged control in a separately trusted system surface or unavailable. Do not claim protection against arbitrary local OS-level input impersonation.

## Cases the first SDK sketch missed

**Time and motion.** A normal parameter setter gets a current-time token and an evaluated value. A separate `motion.segments@1` projection gives ordered selected key references, direction, rational durations, easing and an opaque domain. Propose `Ease(from,to,curve)`, `Shift(keys,delta)` and `Insert(segment,fraction,value)`. Resolve against the pinned selection and the host's current speed, hold, reverse and time map. Refuse ambiguous inverses, collisions, out-of-bound keys and a changed map. Absolute timeline operations require a separate scoped timeline projection, e.g. placing a reviewed cut. The value-only endpoint never accepts arbitrary times.

**Panel drives a brush.** The host holds a typed current tool setting such as a bounded radius. The panel needs permission to edit that setting and the tool receives the approved value as an explicit input. Do not open a package-wide store between entries. Strings, arbitrary blobs, hidden metadata and credentials cannot become a cross-entry message bus. Changing a setting that affects an output includes it in the dependency key. Saved results carry their actual values.

**Drag, drop, paste and help.** Use typed transfer descriptors and scoped asset handles. Require user activation at source and destination, verify types, preview irreversible effects and recheck when consuming. A guest receives only the declared kind a user pasted into its focused control. No ambient clipboard polling. Help opens bundled content first. External navigation, if offered, is a host-reviewed static destination with no guest parameters or data interpolation. A missing capability leaves local help available.

**A long wait.** Release target locks and live handles before asking the user. Preserve only allowed local draft input. On return, resnapshot, recompute a review, require acceptance against the fresh diff and discard sensitive drafts on scope loss. A missing target never redirects to the next selection.

## Implementation and falsification

Use [B0–B9](author-challenge.md) with these decisions. B0 means one source and a resolved pin matrix. B1 precedes all approvals. B2 preserves a visible placeholder. B3 tests patch replay, B4 tests local bindings and B5-core proves the [staged draft](interaction.md) **before any editable gesture**, independently of the optional B2 dock. Repeat B5 with a dock once B2 passes. No write-through marks. B6 stresses 30,000 rows. B7 uses the Info body first, chosen per local workspace. B8 proves a passive plot before interactive scenes. B9 adds movement, transfer and ordered tools. Generalize only after proving a second consumer. Run the [drawing tests](drawing.md) and [framework fixtures](framework.md) in each claimed app.

Disconnect the worker mid-drag, replay a discarded frame, move a float across scale factors, trigger a stale action by a recycled row, invoke an injected approval and remove the active provider with the keyboard. Require zero unauthorized effects, intact committed history, usable focus and live built-in restoration. Report input-to-echo separately from time to validated preview. Measure idle guest calls, row builds, repaint time, memory after 100 reloads and the worst competing panel. Passing the model experiment is only a prerequisite.
