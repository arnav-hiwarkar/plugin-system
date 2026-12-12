# Host interaction seams: EffectCraft and FilmCraft

Design note for [ui.md](../ui.md), [SDK.md](../SDK.md) and [contracts.md](../contracts.md). It traces where a plugin's window, parameters, on-canvas tool, drag, undo, shortcuts, menus, automation and download would meet the real host code. It then states the state and accessibility contract an adapter must implement, and lists what the current SDK and ui.md leave out. **Verdict: ISSUES.** The ui.md model holds, but six host facts contradict or underspecify it (§2, §5).

## 0. Method and revisions

- Read-only. Revisions: plugins-home `c3437947`, EffectCraft (EC) `plugins-effectcraft@c365cc90`, FilmCraft (FC) `plugins-filmcraft@05825bc0`. Shared library history was read from `plugins-craft-libs` at the two pins the apps use (`842aedc3` for EC, `51ae85bc` for FC). The kit mirror `plugins-craft-extensions@7c9c70be` was not used as a design source.
- I read code paths with `grep`/`sed` and cite them as `repo@rev:path:line` or by symbol. Nothing was built, run or launched. No GPL or third-party SDK source was opened. Behavior claims about the apps describe code as written, not observed runtime behavior.
- Public evidence comes only from user manuals and W3C documents (§7). They support interaction conventions, not compatibility.

## 1. Two hosts, side by side

| Seam | EffectCraft `c365cc90` | FilmCraft `05825bc0` | Consequence for the kit |
|---|---|---|---|
| UI stack pins | egui fork `b9770908` (`Cargo.toml:259`), craft-libs `842aedc3` (`:135`), accesskit 0.25.1 | egui fork `c4550042` (`Cargo.toml:174`), craft-libs `51ae85bc` (`:105-108`), accesskit 0.25.2, pinned on purpose by `apps/filmcraft/tests/it/accesskit_lock.rs` | The pins are unequal. `842aedc3..51ae85bc` changes `crates/behavior`, `crates/ui` and `crates/automation` by about 8.5k lines, and the two commits share a subject line without sharing ancestry. **`crates/ui` in the kit cannot depend on egui, accesskit or craft-libs.** It emits a neutral semantic tree and display list, and each app's adapter renders them with its own pins. |
| Plugin entry today | Effect menu `Load / Install Effect Plug-in…`, `Load Plug-ins Through Helper…`, `Plug-in Library…` (`crates/engine/src/menus.rs:1038-1043`). wasmi loader `crates/plugin/src/lib.rs`. Catalogue download `crates/engine/src/system/library.rs` | Only `app.settings.plugins` "Plugins…" under Edit ▸ Preferences (`crates/ui-egui/src/menus.rs:217`), which holds `PluginPrefs { developer_mode }` (`crates/engine/src/settings/prefs.rs:452`) | All EC entries are purge targets (RULES 1). Replace them with one host **Plugins…** in each app's command registry. In FC, reuse the preference command ID's location and do not give it a second meaning. |
| Effect registry | `register_plugin` leaks a `&'static EffectSpec` and leaks every string (`crates/effects/src/plugin.rs:472,504`). The library doc says effects "can't be unregistered … takes effect at the next start" (`library.rs:15-16`) | `effect_defs()` is a `OnceLock<Vec<EffectDef>>` with `&'static str` IDs (`crates/project/src/effect.rs:962`). Render dispatches on `match e.effect.as_str()` and ends with `_ => {}` (`crates/render/src/effects.rs:130,508`) | Neither registry can remove an entry. ui.md's "disabling removes live registrations" needs an **adapter-owned dynamic entry table** beside the static registry. Today, FC renders an unknown effect as a silent pass-through. |
| Instance address | `(layer, prop uid)` for `prop.set` (`effect_controls/rows.rs:114-116`) | `(clip, effect index or id, param)` for `effects.setParam` (`effect_controls/graphs.rs:306`) | An index changes when effects are reordered. A plugin proposal must target a **stable instance key** that the adapter resolves under the current revision, never an index. |
| Time of a keyframe | Layer time inside the comp | Media time through `Track::effect_time_at`, which includes speed, reverse and frame hold (`crates/project/src/track.rs:202`) | A parameter's time domain is host-defined. The guest never computes keyframe times. It receives values the host has evaluated and proposes edits "at the current host time token". |
| Undo model | Branching snapshot history (`crates/engine/src/history.rs:27`). `Session::edit(label, merge, f)` folds by merge key (`session/edit.rs:12`). No undo mark or revert | Linear snapshots: `edit`, `edit_merged`, `edit_group`, `undo_mark`, and `revert_to(mark)` for an Escape-cancelled gesture (`crates/engine/src/lib.rs:1238,1262,1283,1368,1375`) | Reuse host history only on commit. Isolate plugin drafts in both hosts. |
| Value gestures | Ad hoc string merge keys. `gesture_key` makes a new key per drag (`effect_controls/common.rs:169`), and `set_step` writes a discrete choice unmerged (`rows.rs:109`) | `value_edit::run`/`track` map `craft::behavior::EditEvent` Begin/Update/Set/Commit/Cancel to marks (`crates/ui-egui/src/value_edit.rs:15,40`). A cancel because the document moved only forgets the mark | The craft-libs `behavior::value` module already names `CancelReason` (Escape, Blur, Removed, HostChanged, UndoDuringGesture, Unchanged…) and `EditPolicy::{WriteThrough, OnCommit}` (`51ae85bc:crates/behavior/src/value.rs:93,149`). The kit should mirror this vocabulary in its own protocol types, and each adapter maps them. |
| On-canvas handles | Effect point handles use `ui.interact(hr, id, Sense::drag())`. Each drag frame queues a real `prop.set` with the gesture key (`effect_controls/viewer.rs:326-341`). Escape only disarms the pick mode (`:113,:185`). An AE-style pick button (`fx_pick_session`, `:30`) gives a single-pointer alternative | Program-monitor handles in `panels/transform_handles.rs` and `panels/masks.rs` use the shared gesture events | Existing gestures write through. Introduce a host-owned preview projection for plugin gestures. |
| Drag preview | `DragWatch` compares `Arc<Project>` and the frame before and after a pass, then draws an Adaptive Resolution draft until release (`panels/drag_preview.rs:13`) | Play-ahead and scrub workers (`play_ahead.rs`, `scrub.rs`) | Plugin render must accept a **draft quality** flag. It must also allow cancelling superseded frames, because every drag frame produces a new project state. |
| Drag payloads | `DragPayload::Effect(String)` (`panels.rs:85`). Viewer drop applies the effect to the layer under the pointer (`panels/viewer_drop.rs`) | `DragPayload::Effect(String)`, where the string prefixes `preset:` and `lumetri:` change its meaning (`crates/ui-egui/src/drag.rs:12-28`) | Plugin entries need a **typed payload variant** keyed by binding and entry. Never reuse the string channel. A plugin ID that starts with `preset:` must not be read as a preset. |
| Name resolution | Effect menu `@effects` lists the registry by category (`menus.rs:469`). The plugin supplies the category string | `resolve_effect_name` falls back to a case-insensitive **display-name** match (`crates/engine/src/commands.rs:471-483`) | A plugin named like a built-in could capture name lookups from automation. Plugin entries resolve only by a namespaced stable ID. Every list shows the provider. |
| Shortcuts | `engine::settings::shortcuts` `Bindable`, `APP_SCOPE`, `conflicts()` (`settings/shortcuts.rs:29,132,603`). Context routing in `menus/shortcuts.rs:185,207`. Editor shows conflicts before assigning (`panels/shortcut_editor.rs:564`) | `craft::keymap` with `Shortcuts::register_external` and `DroppedKey` (`crates/engine/src/shortcuts.rs:203,860`). Scopes are app or panel | Two different models. The kit emits a neutral **binding request** (command ID, scope = surface, suggested chord, never mandatory). Each adapter registers it through its own API. |
| Menus | Text menu DSL with `@effects` and `@dynamic:` nodes (`crates/engine/src/menus.rs:14-20,93,180`) | `craft::menu::MenuBar` from `UI_COMMANDS` plus the engine registry (`menu_model.rs`) | The adapter injects plugin commands at **host-chosen anchors** (Effect category, Window ▸ panels, context menus). The guest never names a menu path. |
| Automation | MCP and control channel (`crates/automation`). `confine.rs:52,74-79` refuses plugin installs only while confined. `ui_click`, `ui_drag`, `ui_key` and `ui_set` are unconfined tools (`tools.rs:109`). Any element registered with `app.auto.add` is clickable | MCP `ui_click` (`crates/automation/src/server.rs:538`). `agent_folders` reports `confined: false` (`:629`) | **An unconfined agent could click a consent sheet's "Install and enable".** Trusted host surfaces must stay out of the automation registry and refuse synthetic input. Approval is never a command. |
| Accessibility | `a11y.rs` sets role, name and actions on painted widgets after the fact. `tests/it/ui_accessibility_audit.rs` fails on unnamed controls in audited panels. Viewer effect handles get an automation ID but **no AccessKit node** | AccessKit through eframe. No equivalent painted-widget helper or audit was found in `ui-egui/src` (a quick search, not a full audit) | The kit's semantic tree must be the single source for both the AccessKit nodes and the automation IDs. Do not keep two registries. |
| Download | Catalogue only, GitHub hosts only, system `curl` with `--retry 2` and a 900 s limit (`library.rs:18-20,470-505`) | None for plugins | EC's path breaks [isolation §4.8](../isolation.md) on two points: it retries automatically, and `curl` cannot reject private or rebound resolved addresses at connection time. Do not reuse it. Until a host downloader passes the §4.8 fixtures, both apps offer **Install file…** only. |

## 2. Decisions this forces on ui.md

1. **Stage plugin gestures.** Keep the latest draft visible in an ephemeral projection. Commit a validated change once. Existing built-in write-through paths illustrate the risk of rolling back unrelated changes.
2. **Guest overlays propose.** The host owns capture and the draft, including host-drawn handles. Form edits and analytic previews use the same transaction boundary.
3. **Each host gets a dynamic entry table.** It sits beside `EffectSpec` and `EffectDef`. A saved instance carries `{package id, entry, state version, params, last digest}` in a dedicated typed field, not a magic effect ID string. If the entry is unbound, preview shows a labelled placeholder and final export is blocked. Replace FC's `_ => {}` pass-through with that outcome for plugin instances.
4. **The kit UI crate has no toolkit dependency.** It owns typed trees, validation and conformance fixtures. The shared Craft UI bridge paints the validated model at the app's qualified pin. Test through the app's own integration harness.
5. **Trusted surfaces opt out of automation.** These are the consent sheet, Versions, Remove and Download. Their controls are absent from `ui.inspect`. Reject app-injected events and automation confirmations. Preserve the trusted native assistive action path and record refusals locally.
6. **First slice: declared-point handles only.** Host-drawn handles for `point` parameters use EC's existing effect-point overlay and pick mode and FC's monitor handles. Guest display lists (ui.md "custom surfaces") follow after the gesture ledger has passed in both hosts.

## 3. Staged gestures

The adapter records `DraftKey(view, instance, field, base_revision, grant_epoch, binding, clock, gesture)`. Each sample has an increasing sequence. A commit request carries the final value, including pointer-up between frames.

| State | Event | New state | Required effect |
|---|---|---|---|
| Idle | Host accepts pointer or keyboard begin | Draft | Capture one target, current time mapping, values and write eligibility. No project mutation. |
| Draft | Valid sample | Draft | Replace preview in a separate render namespace. Only the latest matching sequence can appear. |
| Draft | Release or explicit commit | Pending | Freeze final sample, reject stale field, grant, mapping or revision. Confirm any required review. |
| Pending | Valid changed value | Idle | Recheck on owner, publish one ordinary host edit and receipt. Discard preview and release capture. |
| Draft or Pending | Cancel, unchanged, blur, undo, concurrent change, revoke, unavailable, dropped surface or invalid value | Idle | Drop draft, captures, requests and derived pixels. Leave the current project and history alone. User undo separately acts on the last committed edit. |

A completion racing cancel uses the same serialized publication check. If publication already won, only ordinary undo can reverse it. Preview never participates in autosave, cache reuse by a final render, recovery, collaboration or export. See [panel protocol](panels.md).

## 4. Semantic accessibility contract

Every node the kit emits carries the following fields. The adapter maps them to AccessKit through its own pinned version and to the automation registry from the same record.

| Field | Rule |
|---|---|
| `key` | A stable typed key inside the `SurfaceKey`. It is also the automation ID suffix (`plugin.<entry>.<key>`), so one source feeds both. |
| `role` | Closed set: button, toggle, checkbox, slider, spin, text, combo, list, row, tab, tree item, group, canvas, handle, status. |
| `name` | Localized, beginning with the visible label. Provider suffix only on entry points, for example "Halo Spot — org.example.halo". |
| `value` | Formatted with the unit and locale. Numeric nodes also expose min, max, step and a mixed state for a multi-selection (`behavior::Mixed`). |
| `actions` | Focus, Click, Increment, Decrement, SetValue, ShowContextMenu. A canvas `handle` exposes SetValue through its two child spin nodes and Click on "Pick in viewer". |
| `bounds` | In screen space, from the same view mapping used for hit-testing. |
| `shortcut` | Only a key the user actually bound. |
| `live` | `polite` for completion, selection and cancellation notices. `assertive` only for errors that block an action. Never for meter ticks. |

**Handle rule.** Each declared point handle becomes a `handle` group with X and Y `spin` children, a "Pick in viewer" button that reuses EC `fx_pick_session` and an FC equivalent, and a "Reset" action. This satisfies WCAG 2.5.7 (a single-pointer alternative to dragging), 2.1.1 (keyboard) and 4.1.2. Arrow keys on a focused handle nudge by 1 screen pixel converted through the view mapping, or by 10 with Shift. Each nudge repeat merges into one gesture that ends on key release or after 500 ms idle.

**Focus.** F6 cycles panes. Tab leaves the surface. Escape returns to the opener. A consent modal makes its siblings inert, and focus starts on Cancel. Focus is never hidden behind a floating plugin panel (WCAG 2.4.11).

**Shortcuts.** A plugin can suggest a chord but cannot claim it. Character-only suggestions ship unassigned unless they apply only while the surface has focus (WCAG 2.1.4). A suggested chord that collides is left unbound and listed in each host's existing conflict UI: EC `conflicts` (`settings/shortcuts.rs:603`), FC `DroppedKey`.

## 5. One original author example through both hosts

The package `org.example.halo`, "Halo Spot", has one `transform` entry `halo`. Its parameters are `center: point` (animatable), `radius: length`, `softness: unit` and `strength: unit` (animatable). It has no panel code. The host draws the inspector and the center handle.

| Step | EffectCraft | FilmCraft | Gap found |
|---|---|---|---|
| Build | `craft-ext new halo --template image` → `check --against offers/effectcraft.json --against offers/filmcraft.json` → `pack` | same file | The SDK has no way to say a `point` parameter is in **layer or source pixels**. EC uses layer space, which falls back to comp space for collapsed or continuously rasterized layers, as AE does. FC uses frame space. Add `PointSpace::{Source, Output}` to the parameter schema. |
| Install | **Plugins… ▸ Install file…** replaces `effect.plugins.install`. The package is staged and the consent sheet opens with Cancel focused | **Plugins…** sits where `app.settings.plugins` was | FC's Preferences location hides the window before a document opens. Also put it in the app menu and palette. |
| Register | The adapter table adds "Halo Spot" under its declared category in the Effect menu (`@effects`) and Effects & Presets, with a provider badge | Effects panel folder from the category. `find_effect` is not touched | Each registry needs the dynamic table (§2.3). FC's display-name fallback must skip plugin entries. |
| Apply | Drag from Effects & Presets onto the viewer (`viewer_drop.rs`) as typed `Plugin{binding, entry}` | Drag onto a clip as the same typed variant, not `Effect(String)` | Typed payloads are missing in both hosts. |
| Inspect | Rows generated into the Effect Controls panel. Sliders stage drafts before a single `rows.rs` edit, and the stopwatch automation ID is `effectControls.prop.<uid>.stopwatch` | Rows in `effect_controls/properties.rs`. The stopwatch shows when `ParamDef.animatable` | The SDK `animate:true` maps cleanly. The SDK has no "group/twirl" or "slider soft range vs hard range" field. FC's `ParamKind::Float` has both, so add `soft_min/soft_max` and `group`. |
| Keyframe | The playhead at comp time; the host converts to layer time | The host converts timeline time through `effect_time_at`, so a frame hold, speed or reverse changes where the key lands | The ordinary parameter editor only receives the evaluated value. Scoped [motion tools](panels.md) may edit relative time. Turning the stopwatch off deletes keys in AE and is a host-only destructive step. Plugins cannot toggle animation. |
| Drag the center | Project through `effect_controls/viewer.rs` without issuing a real `prop.set` per sample | Use a monitor draft in place of write-through | Escape discards the draft. Both need §3. |
| Undo | One step "Halo Spot: Center". The branching History panel shows it | One step labelled by the command | Use labels from the localized parameter name, never from guest text alone. |
| Dev reload | Reinspect and approve every new content digest. Rebinding a project instance is a separate reviewed edit. Release drafts on replacement. | Same | Key caches by content. Check current grants and generation both when reading and when publishing. |
| Disable | Generation advances. Rows become read-only with "Halo Spot is disabled — Enable…". Preview draws a hatched placeholder labelled unavailable. Render Queue refuses with the reason | Same, with export refused per job | FC's silent pass-through (§1) must not apply to plugin instances. |
| Undo after disable | Restores parameter values in the saved instance. It does not re-enable or re-grant | same | The state version is kept. No migration runs while the entry is disabled. |
| Remove | The instance remains in documents as opaque bytes. **Plugins ▸ Problems** lists the documents that reference it | same | Needs a document scan that runs without the package. |

## 6. What the SDK and ui.md do not handle yet

1. Dynamic unregistration in both static registries, and a typed saved-instance field (§2.3).
2. Staged preview support in both host render paths (§3).
3. Parameter metadata the hosts already need: point space, soft and hard ranges, group, unit, decimals, and mixed multi-selection.
4. A host time-domain token for keyframe proposals. FC media time differs from timeline time.
5. Stable instance keys instead of effect indices (FC) in every proposal and receipt.
6. Typed drag payloads, and lookups only by namespaced ID, with no display-name match.
7. Keeping trusted surfaces away from automation, and an approval path that is not a command.
8. A draft-quality flag and cancellation of superseded frames during staged drags (EC `DragWatch`).
9. The binding generation in each host's frame cache key.
10. A toolkit-free kit UI crate under unequal egui, accesskit and craft-libs pins, plus a kittest fixture per app.
11. Accessibility for host-drawn handles, which EC lacks today (§4).
12. Shortcut suggestions that never claim keys, mapped to two different keymap models.
13. File install only until a downloader meets §4.8. EC's `curl` path is excluded.

## 7. Negative tests (each one must fail closed)

| # | Setup | Expected |
|---|---|---|
| N1 | Drag the Halo center in EC, then press Escape | The project equals the begin snapshot, the history length is unchanged and no redo branch is created |
| N2 | Drag in FC, then undo mid-drag through the menu | Drop the draft and undo only the prior committed edit. |
| N3 | Disable Halo during a drag | `Reverted(Removed)` happens before the registration is removed. A late guest reply is rejected by generation |
| N4 | Install a package whose entry ID is `preset:fade` | The FC drop does not apply a preset, and the ID is refused as reserved at install |
| N5 | Package display name "Gaussian Blur" | FC `effects.apply {name:"Gaussian Blur"}` still resolves the built-in. The plugin appears with a provider suffix |
| N6 | An agent calls `ui_click` on the consent sheet's enable control | No element is found, the entry stays disabled and a local log line records it |
| N7 | Export a sequence with a disabled Halo instance in FC | The export is refused with the entry's name. Output does not pass through unprocessed |
| N8 | Reorder effects, then a stale proposal targets index 0 | Refused as stale, with no change |
| N9 | Dev reload with the same rights while EC cached frame N | Pending digest remains inert. After approval and explicit rebind, no cache hit from the old digest at N. |
| N10 | The plugin suggests the single key `H` as an app-scope shortcut | It is left unbound, listed as a suggestion, and does not fire while typing elsewhere |
| N11 | Unnamed handle in the kittest audit (EC `ui_accessibility_audit`) | The test fails. A handle exposes a group plus X and Y spin nodes |
| N12 | Keyframe at timeline t on an FC clip at 200 % speed | The key is stored at `effect_time_at(t)`, the guest receives only the evaluated value, and a time supplied through the value-only binding is refused |
| N13 | A download URL that redirects to a private address | Refused at connection time. Where this cannot be enforced, the Download action is absent |
| N14 | Change locale while the inspector is open | The stable keys and focus are kept, and names are re-read with the new label as prefix |

## 8. Public evidence (user docs and standards only)

Method: targeted web search limited to vendor help domains and w3.org, on 12 Dec 2026. I read the result summaries and checked the specific claims below. Second-hand manual mirrors were rejected.

- Effect control points sit in layer space and fall back to composition space for collapsed or continuously rasterized layers. They can be set by dragging or by a point button followed by a click, with F3 for the panel: [After Effects effects overview](https://helpx.adobe.com/after-effects/desktop/apply-effects-and-animation-presets/effects-and-animation-presets/effects-animation-presets-overview.html). This supports `PointSpace` and pick mode as the 2.5.7 alternative.
- Turning on keyframing per property and adding keys at the playhead: [Premiere keyframes](https://helpx.adobe.com/premiere-pro/using/adding-navigating-setting-keyframes.html), [AE animation basics](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animation-basics/animation-basics.html). The search summary reports that turning the stopwatch off deletes the keys in AE. Not checked on the page itself.
- Shortcut conflicts are app-vs-app, panel-vs-panel and panel overriding app while focused. OS-reserved keys cannot be assigned: [Premiere customize shortcuts](https://helpx.adobe.com/premiere/desktop/get-started/keyboard-shortcuts/customize-keyboard-shortcuts.html).
- Esc or right-click cancels a modal operation and restores the original state: [Blender operators](https://docs.blender.org/manual/en/latest/interface/operators.html), [Blender transform basics (2.81)](https://docs.blender.org/manual/en/2.81/scene_layout/object/editing/transform/basics.html).
- Install from disk without enabling, a checkbox to enable, disabling preferred to removal: [Blender add-ons](https://docs.blender.org/manual/en/latest/editors/preferences/addons.html), [Blender extensions](https://docs.blender.org/manual/en/latest/editors/preferences/extensions.html). Plugins are off by default and need a restart to switch, with the error shown on hover: [Krita Python Plugin Manager](https://docs.krita.org/en/reference_manual/preferences/python_plugin_manager.html). The restart is the behavior we must beat (§5 Disable).
- Accessibility: [2.5.7 Dragging Movements](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html), [2.1.4 Character Key Shortcuts](https://www.w3.org/WAI/WCAG21/Understanding/character-key-shortcuts.html), [4.1.3 Status Messages](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html), [2.4.11 Focus Not Obscured](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html), [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/), which applies these to desktop software.
- **Weak, not used:** results for on-screen effect controls in a colour-grading suite came only from old manuals or third-party mirrors. I did not rely on them.

## 9. Proof obligations

None of the above has been observed in a running app. Before a host claims support: N1–N14 pass in the kit fixture and in each app's kittest. Both hosts prove the staged projection and concurrent-edit cancellation. Halo installs, applies, drags, undoes, reloads, disables and is removed in windowed EC and FC with the same digest. Record the app SHAs, the digest and the action trace.
