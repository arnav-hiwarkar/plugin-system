# Plugin UI and the in-app Plugins window

For the proposed slot, replacement, trust and failure behavior use [panel decisions](pair/panels.md). [Framework integration](pair/framework.md) and [drawing](pair/drawing.md) specify the host implementation.

Design proposal for the shared Rust kit. Start in EffectCraft and prove portability in FilmCraft. The December local-core decision still excludes distribution infrastructure. This proposal adds an in-app place to inspect and control local packages and a separable, user-initiated download path. No launcher dependency, catalogue, marketplace, background update check or plugin network access.

Use [contracts](contracts.md) for operation versions, rights, proposals, receipts and saved instances. The UI projects those decisions. It cannot grant an operation by making a control visible. Desktop runs Wasm in Wasmtime. Offer native only on platforms with proven helper isolation, resource limits and termination, with separate explicit consent. Never escalate on failure. Browsers can offer supported Wasm entries on an isolated, interruptible worker only. Never native. Show the unavailable reason where execution or storage guarantees are missing.

## What users open

Put **Plugins…** in the app menu and command palette, available before a document opens and in safe mode. Installed commands also appear by task in ordinary menus, search, context menus and toolbars. Effects live with effects, tools with tools, panels in the workspace menu. A result includes its provider, target requirements and shortcut. “Show in Plugins” opens the exact entry. Disabling removes live registrations and leaves saved instances inspectable.

~~~text
Plugins · EffectCraft                  [Install file…] [Download from URL…]
[Search installed                  ]   [All states ▾] [Problems 2]
──────────────────────────────────────────────────────────────────────────
Installed here              │ Lens tools   1.4    Local file   [Copy digest]
 Lens tools      1 of 3     │ Active version 1.4 · Wasm       [Versions…]
 Path tools      Disabled   │
 Glow            Blocked    │ ✓ Glow         Effect    [Add to selected layer]
                            │ □ Mask editor  Panel     [Review access…]
                            │ – Track        Needs time.neighbors@1
                            │
                            │ [Permissions] [Shortcuts] [Diagnostics]
                            │ [Disable here] [Remove from this app…]
~~~

The example is illustrative. On narrow windows use list → detail → review with Back restoring search, scroll and focus. Keep the app name and package identity visible. Empty state offers file installation and explains offline use. A Problems filter includes missing document references even without an installed package. Distinguish installed, allowed, enabled, running and temporarily paused. Show desired and effective state during changes, progress and Cancel while work is reversible, then the actual outcome. Derive rows and counts from one revisioned host snapshot. Subscribe before reading it, reconcile after a gap, and key pending actions by operation ID and expected revision. A completion for another selection never changes the current row.

### From bytes to first use

1. **Install file…** or drop a local `.craftplugin` onto the host window. Stage immutable bytes, validate bounded archive, manifest and entry compatibility off the UI thread before any guest runs. Identical digest reopens details. A conflicting identity opens a comparison, never overwrites. A private store uses the same path offline.
2. **Download from URL…** opens an empty host field. Only a real user activation of **Download** after entering the URL mints a single-use gesture. Follow [isolation §4.8](isolation.md) for HTTPS, redirect, credential, size and staging restrictions. Show destination origin and progress, cancel cleanly, show final origin and date. Treat bytes exactly like local input. No guest URL, document-triggered fetch, automatic retry or implicit enable. Omit this action where host policy cannot support it.
3. **Review in EffectCraft** is a host modal outside guest composition. Show claimed name and publisher as unverified where appropriate, source, version, full digest on demand, execution class, compatible entries, required access in plain language, optional access off, and changes from the active digest. Example “Mask editor can read the selected layer and change its mask. It cannot read other layers.” Generate facts from resolved operations. Separate author reasons as untrusted text. No guest markup, links, custom buttons, underlying input or inherited keypress. Default focus to a safe choice. Offer Cancel, Install disabled, or Install and enable selected. Denying required access leaves that entry off.
4. Bind the decision to app, digest, entry, execution class and resolved rights. Recheck identity and policy on commit. Runtime pickers issue scoped resources separately. Development loads follow the same rules. Register immediately on successful activation and offer the next action in context. Failure leaves the previous working binding intact and reports the failed stage.
5. **Versions** compares staged and active digests, permissions, affected documents and state compatibility. Switching or rolling back requires valid consent for that exact binding. Preserve pinned instances and opaque state. Never silently migrate. Disable or revoke invalidates the grant epoch before cancelling work, clearing capture, previews, subscriptions and registrations. Stop stale completions at publication. Removing this app's reference leaves other apps and saved documents intact. Explain retained bytes and offer separate deletion of unused local settings.

## A surface authors can compose

The kit owns the typed surface model, reducer, validation, layout rules, localization, input routing and semantic tree. A host renderer maps these to the app's own controls, dock, theme, focus and accessibility services. Reuse shared Craft controls through the host binding. No guest toolkit ABI, child windows, webviews or raw device access. The adapter supplies typed selection, clocks, transforms, command availability and transaction boundaries.

- Declare a stable contribution ID, surface kind, placements, required controls, event topics and initial view. A worker receives a bounded snapshot and typed events and returns a keyed view, subscriptions, validation results and optionally a proposal. A form resumes with fresh context on confirmation. It holds no transaction or blocked worker. Unsupported required controls disable only their contribution. Optional controls need a usable declared alternative.
- Compose rows, wrapping groups, split panes, tabs, disclosures, searchable pickers, virtual trees and sortable grids, multiline editors, toolbar menus, progress and cancel, swatches, gradients, curves, previews and canvas. Typed drag payloads name scoped resources or object keys. Validate again on drop. Only host pickers resolve files. Built-in settings, help, presets, status and floating panels use the same vocabulary.
- Measure with actual translated text, scale and available space. At preferred width a mask panel shows a searchable layer tree beside a preview, controls below and a persistent Apply/Cancel row. When minima collide, stack preview and inspector, move secondary actions to More and expose the tree as a back-navigable page. Scroll content independently. A compact toolbar keeps the primary action and an overflow menu. Undock, redock and resize preserve keyed focus, selection and drafts. Clamp restored windows to a visible display. Store presentation per workspace separately from document state and grants.
- Use host typography, density, spacing, semantic colors, icon and motion tokens. Resolve message keys with typed arguments through locale, language and default tables. Never translate editable data. Remeasure on locale, direction, font, theme or DPI change. Keys survive relabeling.

### One parameter inspector

Generate the ordinary inspector from the same typed schema used by presets, automation, render and validation. Group rows by stable parameter ID with label, unit, editor, reset, mixed state and host keyframe or automation controls where available. Use exact integers, stable choice IDs, explicit color spaces and time domains, bounded curves and imported asset references. Show missing choices and relink actions without rewriting saved values. A custom control binds to the same value and edit path.

For example, dragging Radius updates a preview and a linked Falloff limit. Capture the target set, time, base values and dependency revisions at begin. Evaluate visibility, enablement, ranges and dependent values as one bounded pure derivation from that snapshot plus the latest draft. Validate the entire result, reject cycles or contradictory limits and never feed programmatic changes back as user events. Format and parse replies carry the input revision and locale. Invalid text stays editable with an inline reason. A final accepted change, dependent values and any keyframes form one host proposal. Presets and reset follow the same rules.

## Interaction and convergence

A surface key contains app session, document session if any, binding generation, entry and surface instance. Within it use stable typed control and item keys, never row indices or translated names. Reject duplicate keys and incompatible type reuse. The host owns caret, IME composition, focus, capture, scroll and pending drafts. The guest owns its bounded view model. The document and undo history belong to the app.

| State or event | Required transition |
|---|---|
| Open or new subscription | Atomically capture current authorized state and a stream cursor. Deliver later changes after that cursor. Never replay past commands as state. |
| Edit a value | Assign a monotonic input sequence. Render the local draft immediately. Keep confirmed value, optional in-flight batch and newer queued draft distinct. |
| Reply | Match generation, request ID, base view and dependency revisions. Validate the whole view before replacing it. Acknowledge only the sent sequence range. Accepted normalized values or explicit refusals settle that range, even if the returned value is unchanged. Preserve later drafts. |
| Stale, failed or abandoned | Retire the matching flight. Resnapshot on stale dependencies. Rebase only independent drafts with the same target and type. Otherwise show a conflict with Review or Discard. Release pending indicators on every terminal path. |
| Close, revoke or reload | Invalidate generation, cancel gestures and jobs, release resources and reject late replies. Reopen from authoritative state. |

If typing “ab” follows “a” during a call, the answer for “a” cannot erase “ab”. A refused sort restores the confirmed arrow. Reordering a grid follows the selected key. Deleting it cancels its action. With input stopped and calls settled, every control shows its confirmed value or an explicit unresolved draft. Painting and applying a reply emit no edits.

**Gestures.** Begin → Update* → End or Cancel. Capture pointer identity and original target. Local echoes and staged previews have no durable effects. End carries the final sample and waits asynchronously for final validation. Publish once through the contract receipt. Escape, capture loss, target deletion, incompatible revision, undo during preview or worker failure cancels before publication with zero history. After publication use normal undo. Group key repeats into one adjustment, commit IME only at composition completion and keep text-field undo local while editing. A no-op produces no step. A lost acknowledgement uses the same invocation ID for reconciliation. Never repeat an unknown external outcome.

**Conflicts.** Dispatch through host modal, focused editor, active tool, then scoped command bindings. Reserve system and host shortcuts. On collision keep existing ownership, list both providers and offer rebind, unassign or palette access. One tool owns capture. Passive overlays cannot intercept input. Two panels editing the same target must pass the same revision check. Show what changed and offer recomputation against current data. Never silently retarget a gesture or overwrite a peer.

## Delivery and drawing under load

Keep one view request in flight per surface. Schedule fairly across packages and visible surfaces with separate UI, viewer, command and background work. Save hooks, exports and audio cannot wait on an editor. Wake on input, subscribed changes, visible due timers and completions. Idle surfaces make zero guest calls. Suspend hidden visual work, cancel capture and refresh from a snapshot on return. Use the earlier D-UI shared 4 ms per frame as an initial ceiling for servicing UI work, further limited by remaining frame time. Measure and tune on real hosts. Never wait for a worker to fill it.

| Input class | Delivery and pressure policy |
|---|---|
| Selection, playhead, size, hover, absolute slider updates | Latest per topic or control within one gesture between ordered barriers. Hover opt-in. Accumulate relative deltas in order where equivalent. |
| Pen path, pressure, tilt and timestamps | Ordered bounded sample chunks. Keep full fidelity for a committed stroke. If credits run out, cancel the draft explicitly. Never connect across missing samples. |
| Clicks, keys, text commits, Begin, End, Cancel, form results | Ordered admission with byte and count limits per surface and package. Reserve terminal capacity on Begin. When full, disable new actions with a busy indication before accepting them. Preserve unsent text locally. Host Cancel and revoke always work independently. |
| Revisioned document changes | Send authorized deltas in order with origin and cursor. A gap invalidates dependent previews and forces a fresh snapshot. A guest cannot mutate from a notification. Suppress duplicate echoes. |
| Meters, thumbnails, progress | Replace obsolete frames. Aggregate peaks over skipped blocks, retain terminal job status separately. Audio publishes through preallocated nonblocking buffers. |

Charge queued data, outstanding calls, decoded trees, retained resources and work against negotiated limits. Cancel superseded computations. Repeated overruns pause the offending surface with a reason. Use a scoped error row and a last good, inert view only while still authorized. Other packages remain interactive.

**Custom surfaces.** A curve, waveform, graph or viewport emits a retained display list of clipped paths, glyph runs, images, meshes and keyed hit regions plus semantic children. Use immutable resource handles, reusable geometry, dirty tiles and batched instances. Host shapes text, culls and composites. Display large previews by authorized surface reference with completion fences, never by repeatedly encoding pixels in widget messages. Validate finite coordinates, transforms, indices, clipping, resource ownership, tessellation cost, texture bytes and command counts before submission. No arbitrary GPU callbacks. On device loss rebuild from retained data or show an explicit unavailable state.

The app supplies a versioned mapping between document, layer, preview and screen space including crop, zoom, rotation, pixel aspect, preview reduction and display scale. Draw and hit-test with the same mapping. Keep handle sizes in screen units. Map captured samples through their actual view revision, cancel on ambiguity or singular transforms. Host draws immediate handles and rubber bands while expensive previews run. Discard obsolete tiles by target, time, view and draft revision. Keep chrome above guest clips and overlays out of exported pixels.

**Accessibility.** Apply Craft's WCAG 2.2 AA software standard. Each control and meaningful drawn object exposes role, localized name beginning with its visible label, state, value, actions, bounds and applicable caret, selection, editability and platform shortcuts through AccessKit or the browser equivalent. Use actual focus in visual order, F6 between panes, platform menu keys, arrows within composites, Tab out and Escape to return focus. Modal siblings become inert. Virtual rows expose position and total and materialize on focus. Provide numeric point editing, move buttons and keyboard selection for every drag. Announce errors, completion and selection changes away from focus without reading every meter tick. Support high contrast, reduced motion, large type and non-color cues. Check 4.5:1 text and 3:1 controls and focus in both themes.

## Workflow checks across the suite

These are proposed interactions derived from study rows, including built-ins and adjacent products. They test the UI contract without implying compatibility or host adoption.

| Study | What the user does and what must hold |
|---|---|
| [EffectCraft](apps/effectcraft.md) EC024 | Click a subject, track a spline and refine it at half preview. Switching layers invalidates late tracking results. |
| [FilmCraft](apps/filmcraft.md) FC006 | Move the clip pivot in the viewer. Inspector and overlay agree at the mapped source time. Compensation preserves framing in one undo. |
| [PhotoCraft](apps/photocraft.md) PC001 | Compare a denoised crop at full scale. Pan during processing and apply only to the reviewed layer revision. |
| [VectorCraft](apps/vectorcraft.md) VC002 | Draw a pressure path, trim crossings and adjust nodes numerically. One cancelled stroke leaves no segments. |
| [AniCraft](apps/anicraft.md) AC003 | Select a nested rig and insert posing helpers. A scope change invalidates the old rig target. |
| [SoundCraft](apps/soundcraft.md) SC016 | Watch peaks and spectrum, then close the editor during playback. Visual lag cannot stall audio or lose peak holds. |
| [LoopCraft](apps/loopcraft.md) LP010 | Preview a note transform in a generated form while looping. Commit to the captured pattern once. |
| [FigCraft](apps/figcraft.md) FG012 | Browse local font previews on selected text. A remote text edit requires a fresh preview. |
| [DesignCraft](apps/designcraft.md) DC028 | Change frame sizing in a compact dock. Show overset after reflow before accepting. |
| [LightCraft](apps/lightcraft.md) LC011 | Group a large selection by metadata in a virtual grid. Sorting preserves selected photo IDs. |
| [MaterialCraft](apps/materialcraft.md) MC001 | Preview upstream graph layout. Keyboard and pointer invoke the same atomic position edit. |
| [TextureCraft](apps/texturecraft.md) TC030 | Pick a model color while painting. Display channel, tile and layer provenance and reject a stale hit. |
| [WordCraft](apps/wordcraft.md) WC002 | Jump to a repeated phrase in a nested story. Respect IME composition and separate suggestion acceptance from typing undo. |
| [GridCraft](apps/gridcraft.md) GC002 | Inspect solver constraints and proposed cell changes. Recompute after a dependency changes. |
| [DeckCraft](apps/deckcraft.md) DK001 | Choose a reference shape, preview alignment guides and skip locked shapes with an explanation. |
| [CadCraft](apps/cadcraft.md) CC021 | Pick a master viewport then targets. Show alignment in paper space with an explicit target list. |
| [SolidCraft](apps/solidcraft.md) SO002 | Preview relief on selected joints. Stop for reselection if rebuilding invalidates a face. |
| [StencilCraft](apps/stencilcraft.md) ST001 | Review grouped outlines. A changed job invalidates host confirmation. Submission remains host-only. |
| [PdfCraft](apps/pdfcraft.md) PD005 | Step through search hits and mark exclusions. Label marks as pending until separate host redaction release. |
| [NoteCraft](apps/notecraft.md) NC006 | Navigate favorites after a rename. Resolve page identity under current access without exposing neighboring files. |
| [MailCraft](apps/mailcraft.md) MA078 | Insert a template into a draft. Leave unavailable contact fields unresolved and keep sending outside the panel. |
| [Craft Anything](apps/craft-anything.md) CA009 | Jump from a reference to a definition in approved local evidence. Treat displayed source as text with no tool authority. |

## Recovery and release evidence

Offer **Start without plugins** before loading any guest, including after interrupted startup. Safe mode suppresses callbacks, hooks, native helpers and automatic restoration while retaining settings and documents. A crash marker identifies a suspect, never proof of blame. Show last stage, app, digest, entry, runtime, missing operation or denied scope, last successful run and remediation. Let the user disable the suspect, reset its layout, inspect versions, relink an asset or retry one approved entry in a normal session. Preserve unknown instance bytes on save. Clearly flag incomplete preview and block a final output that requires unavailable processing. Copy a previewable, redacted diagnostic report locally without document content, private paths, URL queries or credentials. Never upload automatically.

**Evidence required before shipping**

- Drive the real reducer with generated event orderings, delayed replies, dropped acknowledgements, rejected sorts, reordered rows, composition, concurrent edits and revocation. Assert convergence, bounded memory, terminal delivery or explicit cancellation, no stale publication and zero or one undo. Inject invalid receipts before commit.
- Run keyboard-driven kittest cases with accessibility checks enabled. Assert tree, names, values, announcements, modal isolation and focus restoration through docking, virtualization and errors. Inspect platform trees alongside screenshots. Record separate assistive technology checks. Exercise long translations, narrow layouts, large fonts and both themes.
- In windowed EffectCraft install a packaged file offline into a private store, deny one entry, enable another, edit a half-scale mask, undo, save, restart, revoke and reopen. Repeat the shared inspector in FilmCraft with the same compatible digest. Record exact builds, package digest, action trace and output comparisons. Run each study row before claiming that host supports it.
- Saturate discrete input alone, stream pen samples, resize during rendering, hang a worker and lose the GPU. Record queue high-water marks, guest calls, frame and input latency distributions, memory, dropped previews and audio underruns against the host baseline. Verify independent surfaces, cancellation and idle behavior.
- Test interrupted download, changed digest during review, cross-app denial, malicious consent imitation, helper crash, safe startup and unavailable native in browsers. Verify no guest network route and no execution before consent.

**Basis.** D-UI §§2.2–2.9 describes the reply, subscription and scheduling goals. The archived kit at `archive/pre-redesign-20261212` (`68bd8c3`) already tracks unanswered controls and new topics in `crates/plugin-host/src/panel.rs`. Its backlog trim removes only motion, so discrete-only saturation needs an admission test. Preserve theme and focus behavior from `crates/plugin-ui/src/{lib,controls}.rs` and separate actions from jobs as in `crates/ext-manager/src/model.rs`. Replace the archived discovery and update tabs with local state. Apply craft-contrib's shared-library, native Rust and accessibility house rules. These are design and proof requirements. No runtime behavior is claimed verified.
