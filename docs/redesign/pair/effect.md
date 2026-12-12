# EffectCraft seams for a packaged glow, a temporal entry and a panel

Research note for [ADR 0002](../../decisions/0002-portable-plugin-kit.md), [SDK](../SDK.md) and [DELIVERY](../DELIVERY.md) slice 2 ("Apply"). It covers only EffectCraft source facts the [EffectCraft study](../apps/effectcraft.md) does not record. That study maps the product landscape. This note follows one effect instance through the current app code and names where its data or identity is lost.

**Verdict: PASS (research complete), with seven identity losses in today's app that the slice must fix.** No build, test or app run was made.

## Method and revisions

| Input | Revision |
|---|---|
| plugins-home (rules, status, ADR 0002, redesign) | `c3437947312d5ae13837ce10f7590c4c69a64649` |
| EffectCraft (`EC:` below) | plugins-effectcraft `c365cc90aa69966e73eee78e0e95263078dd5b40` (2026-12-11, upstream main) |
| FilmCraft | `05825bc05f5a007b2925fc7d830aa86eacabacdc`. Not traced here. |

Method: read-only `grep` and `sed` on clean checkouts (`git status` empty), plus public manuals. Paths are `EC:path:line`. "Confirmed" means read in source. "Inferred" means a consequence of code paths that no test has run.

## 1. The life of one plug-in instance today

```text
startup scan ─► wasmi module ─► register_plugin ─► leaked &'static EffectSpec + fn-pointer trampoline (slot N)
effect.apply ─► PropGroup{ kind: Effect{ effect: "<id>" }, children: Property(match_id = param id) }
render ─► find(id) ─► filter_map ─► EffectCtx{ seed: uid as u32 } ─► (spec.render)(ctx, buf) ─► quantize
save ─► serde JSON of the property tree (id string only)      open ─► upgrade_effects ─► find(id) or skip
```

| Stage | Symbol | Fact (confirmed) |
|---|---|---|
| Load | `EC:apps/effectcraft/src/main.rs:579-588` | At launch, scans `<config>/Plug-ins` with `effect.plugins.load`, then runs `library.loadInstalled`. This happens before menus are built. |
| Runtime | `EC:crates/plugin/src/wasm.rs:15,91,122` | wasmi with fuel, 1 GiB memory and no imports. Desktop only: `EC:crates/host/Cargo.toml:23-25` (wasm32 has no runtime). |
| Registry | `EC:crates/effects/src/plugin.rs:424` `SLOTS`, `:504` `register_plugin`, `:516` `Box::leak`, `:591` `TRAMPOLINES` | 1,024 process-lifetime slots. There is no unregister. A taken id is refused, so a different module with the same id cannot load in-session. |
| Instance | `EC:crates/project/src/props.rs:192-195` `GroupKind::Effect { effect: String }` | Stores the effect id only. No package, version, digest or state schema. |
| Params | `EC:crates/effects/src/lib.rs:950` `instantiate` | One `Property` per param. `ParamUi` ranges and popup labels are copied into the project. |
| Render | `EC:crates/render/src/pipeline.rs:906-915` | Disabled and **unknown** effects are dropped by `filter_map`. |
| Call | `EC:crates/effects/src/lib.rs:1310` `apply` = `(spec.render)(ctx, buf)` | Returns `Buf`. There is no error or availability channel. |
| Errors | `EC:crates/effects/src/plugin.rs:439-458,727` | The last error is stored in a map keyed by effect id. |
| Depth | `EC:crates/render/src/pipeline.rs:962-964` | Every CPU effect output is quantized to project depth. A plug-in spec has `float: true, gpu: false` (`plugin.rs:522-523`). |
| Cache | `EC:crates/render/src/cache.rs:764` `layer_key`, `:892` `dependencies::hash`; `EC:crates/render/src/disk_cache.rs:2047` `RENDER_VERSION`, `:2095` `comp_content_key_for_renderer` | Keys are project content plus a constant. The disk cache is on by default with 20 GB (`EC:crates/engine/src/settings/prefs/sections.rs:201-202`). |
| Open | `EC:crates/engine/src/session/edit.rs:249,333-378` `upgrade_effects` | Runs `upgrade_instance` only when `find(id)` succeeds at open. |
| Missing UI | `EC:crates/ui-egui/src/panels/effect_controls/panel.rs:92-114,395` | ⚠ plus "(effect not installed)". Values stay in the tree. |
| Export | `EC:crates/engine/src/render_queue.rs:716` `unreadable_footage` | Refuses missing **footage** (#4365) unless `allowMissing`. No check for effects. |
| CLI | `EC:apps/effectcraft-cli/src/main.rs:528` `headless_session` | Never scans `Plug-ins`. |

## 2. Where identity or data is lost

| # | Loss | Evidence | Consequence (inferred unless marked) |
|---|---|---|---|
| L1 | A missing or unloaded effect silently passes through | `pipeline.rs:912` `filter_map`; no effect check beside `render_queue.rs:716` | Preview and **final export** render without the glow and give no error. The UI ⚠ is the only signal. |
| L2 | Cache keys ignore which code rendered | `disk_cache.rs:2075,2095` hash `RENDER_VERSION` and the project only; `cache.rs:892` likewise | Persistent viewer frames survive a plug-in removal, update or install across sessions. Without the plug-in, the viewer shows cached glow frames. After installing it, the viewer shows cached pass-through frames. The in-memory layer cache has the same hole after an in-session install. |
| L3 | Instance identity is collapsed to the effect id | `plugin.rs:439-458` | Instance A's failure shows ⚠ on instance B. A good render of B clears A's error. `seed: g.uid as u32` (`pipeline.rs:939,959`) truncates the 64-bit uid. |
| L4 | Package and version identity are not saved | `props.rs:192-195`; `library.rs` `missing` reverse-maps an id to catalog packages | Reopen cannot tell "v1 state opened by v2" from "same". `upgrade_instance` (`EC:crates/effects/src/migrate.rs:265`) only **adds** params, by built-in alias tables (`PARAM_ID_ALIASES`). Removed or renamed plug-in params become silent orphans. |
| L5 | Late bind skips upgrade | `edit.rs:249` runs at open only | After an in-session install, an instance saved by an older version lacks the new params. `flatten_params` then substitutes `0.0` (sliders), `[1;4]` (colours) or `false`, not the declared default (`plugin.rs:599-622`). |
| L6 | Choices are saved by index plus display label | `migrate.rs:221-245` `remap_enum`, `refresh` | Renaming or localizing a label silently remaps or keeps the wrong option. |
| L7 | Panels and scripts have no package identity and run at launch | `EC:crates/engine/src/cmd/scripts.rs:336` `restore_panels`; `EC:crates/engine/src/cmd/effect.rs:85-220` installs bundle `.jsx` as ScriptUI panels | A plug-in bundle ships unconsented executable UI code. It runs at every start (`main.rs` `window.restoreScriptPanels`) under script permissions, not plug-in grants. |

Smaller identity errors:

- **About text.** The About popup labels every found effect "EffectCraft built-in effect (MIT OR Apache-2.0)", plug-ins included (`panel.rs:287-292`).
- **Name collisions.** `lookup` falls back to the display name (`EC:crates/effects/src/lib.rs:920`), so a package named "Glow" can be confused with `ec.stylize.glow` when applied by name.
- **Hard-coded cover list.** `SKIPS_COVER` (`lib.rs:471`) lists ids by hand, so a growing package effect always takes the full-layer cover path (#1205).
- **Web offload.** `WorkerRequest { project, files, job }` (`EC:crates/engine/src/background/offload.rs` top) carries no module bytes. A web worker could never render a package effect.

## 3. Reference behaviour (public, first-party)

- **Missing effects.** After Effects warns on open and prefixes instances with "Missing:" ([Adobe: find missing footage, fonts and effects](https://helpx.adobe.com/after-effects/how-to/find-missing-footage-fonts-aftereffects.html)). An effect disabled after a crash also shows as missing, and the effect list updates only at restart ([Adobe: Effect Manager](https://helpx.adobe.com/after-effects/using/effect-manager.html)).
  - What we keep: a visible per-instance state and verbatim data.
  - Where we do better: live binding without restart, and refusing final output.
- **Float depth.** 32-bpc values may exceed 1.0, and over-range values keep highlight intensity for glows ([Adobe: color basics](https://helpx.adobe.com/after-effects/desktop/adjust-colors/color-basics/color-basics.html)).
  - Consequence: the entry declares float support, and the host quantizes after the effect as today (`pipeline.rs:964`).
- **Temporal effects.** Separate previous output from sampling other input frames. Verify ordered output against checkpoint replay.
  - A commercial feedback effect reinitializes "whenever any non-consecutive frame is processed". Its After Effects edition must render in order ([Boris FX: FeedbackBubble](https://borisfx.com/documentation/sapphire/avx/feedbackbubble/), [Sapphire AE general info](https://borisfx.com/documentation/sapphire/ae/general-info/)).
  - A newer edition for another host renders in any order but may look different from older versions ([Sapphire for Avid general info](https://borisfx.com/documentation/sapphire/avx/general-info/)).
  - Consequence: order-independent results are achievable and are the bar. Changing the algorithm changes saved semantics, so the state schema is versioned.
- **Panels.** Dockable script panels live in a ScriptUI Panels folder and appear in the Window menu. File writes and network are off by default ([Adobe: scripts](https://helpx.adobe.com/after-effects/desktop/automate-in-after-effects/automate-animation/scripts.html)). EffectCraft copies this (`EC:crates/engine/src/settings/prefs/sections.rs:274`).

**Evidence limits.** Adobe pages were read through search excerpts, not fetched whole. The Sapphire AE in-order requirement may be dated. No vendor SDK was read.

## 4. Candidate refactor

The [format plan](formats.md) rules out storing the schema in a hidden property. Use a typed record with a reader version gate. The [pair decisions](README.md) govern gestures, identity, fallback and retirement of the foreign helper.

**Separate the effect descriptor (data) from bound behaviour (a lease).** Put availability in the render result and the cache key. Version the project format. Six steps follow; none adds a second loader.

1. **Descriptor handle.**
   - Change: `find`, `lookup` and `all` return `EffectRef`, a `Deref<Target = EffectSpec>` enum of `Static(&'static EffectSpec)` and `Shared(Arc<EffectSpec>)`. `EffectSpec.render` becomes `Render::BuiltIn(RenderFn) | Render::Package`.
   - Removes: `SLOTS`, `TRAMPOLINES`, `MAX_PLUGINS`, `leak` and `register_plugin` (`plugin.rs:52,424-591`).
   - Cost: 89 non-test call sites in 9 crates, mostly field reads that compile unchanged through `Deref`. Sites that store `&'static EffectSpec`, such as the `pipeline.rs:906` stack, hold `EffectRef`.
   - Rejected: interning leaked descriptors per digest. A `craft-ext dev` rebuild loop would grow it without bound, and it keeps the global-slot model.
2. **One resolver seam.**
   - Resolve once per immutable session render snapshot with `resolve(saved_pin, instance) -> Result<Bound, ResolveError>`. The pin includes package, entry, exact digest, state schema and semantic variant. Select only the matching approved installation in this app. `Bound` owns the descriptor, immutable content identity, current generation and lease. Use the same bound value for parameter decoding, cache lookup and dispatch.
   - Resolution errors include missing, ambiguous installation, wrong digest, denied, disabled, incompatible and revoked. `render(bound, ctx, buf) -> Result<StagedPixels, RunError>` separately models trap, timeout, over-budget, stale, cancelled, invalid output and device loss.
   - Implementation: the kit host behind EffectCraft's `crates/plugin-adapter` ([ADR ownership table](../../decisions/0002-portable-plugin-kit.md)). The adapter owns only translation: `Params` to typed values, `Buf` to the image plane, `EffectEnv` to the render context.
3. **Render result and export refusal.**
   - `apply` returns a checked result or a typed failure tagged by instance and stage. A preview may consume that failure to show a diagnostic image. Every final writer must propagate it.
   - `pipeline.rs:912` no longer drops unknown ids. Only a diagnostic preview may pass the input through with the failure recorded.
   - Preflight the effective stack in `start_render_with` before creating outputs. Missing active effects block even when footage `allowMissing` is set. Carry typed failures through every writer.
   - Revocation bumps `generation`. A frame finished under an older generation is discarded at publish, and a running export job fails visibly.
4. **Keys.**
   - `dependencies::hash` (`cache.rs:892`) and `comp_content_key_for_renderer` (`disk_cache.rs:2095`) fold the precise resolved identity for every package effect they reach. Key content by exact binding, schema and dependencies or by diagnostic state in a separate preview cache. Check current authority and binding generation on lookup and publication. A match alone never authorizes reuse.
   - `reads_other_frames` (`EC:crates/project/src/layer.rs:202`) and `cache.rs:791` `reads_other_times` ask the descriptor's declared reads instead of "every non-`ec.` id".
5. **Instance identity.**
   - `EffectCtx` gains `instance: Uid` (the group uid is project-unique through `Project::next_id`).
   - Diagnostics and temporal state key on it, replacing `render_errors`.
   - About shows the package name, version and digest.
   - Use typed package and entry IDs. The legacy EC validator rejects slash and hash. Reserve a reversible collision-checked encoding if a legacy string surface is essential. Never treat the encoded name as a binding.
6. **State schema and late bind.**
   - A typed instance stores version, package, entry, exact digest, full instance identity and opaque state. Reading it is inert.
   - Only an explicit approved rebind can stage a pure migration with declared defaults. Show the diff, validate keys and all values, and commit as one undoable edit. Restoring the exact approved digest needs no migration.
   - Removed params are kept and reported, never dropped.
   - Package choices store a stable option id as the `Popup` option string, with display labels localized in the row (fixes L6).

**Startup.** The new installation store replaces `main.rs:579-588`: only `Active` bindings load. The CLI `headless_session` reads the same store read-only, so a previously approved digest renders and anything else is refused (fixes the silent CLI loss).

**Upstream removal inventory (RULES 1).** Retire each displaced path on a candidate that proves its replacements. A passing glow alone cannot retire unrelated behaviors.

| Area | What goes |
|---|---|
| Loader crate | `EC:crates/plugin` (973 lines with tests) |
| Registry | `EC:crates/effects/src/plugin.rs` (734) |
| Catalog and network install | `EC:crates/engine/src/system/library.rs` (1,452) |
| Commands | `effect.plugins.{list,load,install}` (`EC:crates/engine/src/cmd/effect.rs:11-220`) |
| Menus | `EC:crates/engine/src/menus.rs:1038-1043` |
| Confinement entries | `EC:crates/automation/src/confine.rs:78,108` |
| Docs | `EC:docs/plugins.md`, `EC:docs/publishing-plugins.md` |
| Tests to port to the new seam first | `EC:crates/host/tests/it/{plugins,library}.rs`; `EC:crates/render/src/tests/time.rs:168` `abi2_plugin_layers_key_on_layer_time` |

Constraint: `EC:crates/helper-host/src/lib.rs:137` also calls `register_plugin`. See exclusion E3.

## 5. Exclusions (justified)

| # | Excluded from the first slice | Why |
|---|---|---|
| E1 | Web runtime | wasm32 has no runtime today (`host/Cargo.toml:23-25`). Offload and frame workers need module bytes plus binding state in `WorkerRequest`. Resolver refusal already makes web export honest. |
| E2 | GPU path for package entries | Plug-in specs are already `gpu: false`. The host graph and GPU plans come later ([ADR engine choice §5](../../decisions/0002-portable-plugin-kit.md)). Measure the readback cost of a package effect between GPU effects. |
| E3 | Native helpers | Kept behind its existing opt-in as a **foreign-effect bridge**. Re-host its registration onto `PackageEffects` as a separate provider. No Craft package runs through it until containment proof ([isolation](../isolation.md)). Ledger it, do not delete it. |
| E4 | ScriptUI, Startup/Shutdown scripts, sockets | These remain app features pending the owner's scripting decision. Bundle install stops accepting `.jsx` (L7). |
| E5 | Layer, Point3 and transition params; AEP export of package effects | Not needed for glow, feedback or panel. AEP loss reporting for package effects was not traced. |
| E6 | Agent-visible package commands | Comes after the panel proof. Agents already reach params through `prop.set`. |

## 6. Glow (EC006-class): preview, export, save, reload, controls

**Entry.**
- Kind and schedule: a transform scheduled for preview and offline. It requires tagged float input, fixed extent and a bounded read halo. Expanded output is a later variant.
- The [coverage fixture](README.md) keys only `strength`. A later author-facing variant may expose `threshold` and a scale-aware `radius`.
- Reuse `Property.ui` in `EC:crates/ui-egui/src/panels/effect_controls/rows.rs`. Add typed IDs, unavailability, validation and [draft-aware controls](framework.md). Exercise keyframes and Reset separately. Defer expression support until its dependencies are proved.

**Oracles and negative tests.** Each names its relation.

1. **Preview equals export.**
   - Compare the full-scale CPU effect stage with its independent float reference. Compare decoded export after the declared output transform and precision with predetermined tolerances. Compare the display separately.
2. **Scale.**
   - At half resolution re-evaluate the threshold and blur on the actual lower-resolution input with the same scale policy. Downsampling an already nonlinear result gives a different reference.
   - Require r = 1 delivered sample for this fixture even at half scale. A document-unit variant must instead fail if its radius ignores scale.
3. **Extent.**
   - Fixed output and expanded read halo. A request requiring output growth must fail negotiation.
   - Later test a signed expanded origin and nonzero pixels outside a lit edge on hosts advertising growth. Reject over-budget bounds before allocation.
4. **Depth.**
   - 32 bpc: some output channel exceeds 1.0 for a 4.0 input highlight.
   - For 8 bpc compare to the independently transformed and quantized control at each barrier within 1 LSB. A clipped source with no excess cannot establish positive glow dispatch.
5. **Save and reopen with the package present.**
   - Relation: the effect group's JSON subtree is identical and the frame is bit-equal.
6. **Reopen without the package.**
   - Effect Controls shows the existing ⚠ and "not installed".
   - Preview passes through with a per-instance diagnostic.
   - Export is refused, naming the package and entry. The footage `allowMissing` option cannot waive this refusal.
   - Save is byte-identical for the subtree (L1).
7. **Disk cache (L2).**
   - Order: render with the package, quit, remove the package, reopen.
   - Relation: the viewer frame equals pass-through, never the cached glow. After reinstall and fresh approval of the exact digest, compare with a cold reference.
   - Negative: an updated digest with the same id never serves old entries.
8. **In-session install (L5).**
   - Setup: a project saved with v1 (two params), opened while missing, then v2 (three params) installed in-session.
   - Installing v2 leaves the instance missing. After explicit approval, preview migration and commit the rebind. The third parameter now has its declared default. Undo restores the missing v1 pin. No stale pass-through may be served for the new binding.
9. **Errors are per instance (L3).**
   - Setup: two instances with matching package, entry and version strings but distinct approved digests, one forced to trap. Refuse substitution and cache sharing across those pins.
   - Relation: only that instance shows ⚠. The good one's renders never clear it.
10. **Disable and revoke.**
    - Disable: the instance becomes `Unavailable(Disabled)`, export is refused, and re-enabling gives bit-equal frames.
    - Revoke mid-export: the job is `Failed`, no partial output remains, and a preview frame from the old generation is never shown as current.
11. **Undo.**
    - Apply is one History node (`EC:crates/engine/src/history.rs:27`). Undo restores the exact prior `Arc<Project>` value.
12. **Unauthorized reads.**
    - The entry has no layer param, so a request for another layer's pixels is refused. The ordinary glow still renders.
13. **CLI.**
    - Approved digest: `effectcraft-cli render` of the project renders the glow.
    - Unapproved or missing: refused. Today it silently omits the glow (inferred from `main.rs:528`).

**Fixture sources.** `EC:crates/plugin/src/tests.rs` `wasm_rendering_is_deterministic`, `render_failures_leave_the_frame_and_recover` and `EC:crates/render/src/tests/time.rs:168` are behaviours to keep. Rebuild them against original fixtures, not old binaries. Today no test covers a missing effect in render or export.

## 7. Temporal entry: feedback on prior output (EC008-class)

**The app already has the right engine.** `SimCache` (`EC:crates/effects/src/util.rs:662-760`) is a checkpointed simulation advanced from layer time 0 (every 15 steps, at most 256 checkpoints, capped steps). It has a seek-consistency oracle: `sim_cache_is_seek_consistent` (`util.rs:1013`). Its key is `params_key` (evaluated params, seed, size, scale), and `run_where` validates history.

**What it lacks for a guest.**
- (a) **Upstream input identity per step.** Feedback state depends on every earlier input frame. Fold `cache::input_key(ctx_at_step, layer, scale, draft, blur, effect_index)` (`EC:crates/render/src/cache.rs:778`). When it returns `None`, no checkpoint may be reused: re-simulate from 0 within `max_preroll`, or report unavailable in preview.
- (b) **Binding digest and state schema** in the key.
- (c) **Instance uid** instead of `seed`.
- (d) **A per-instance memory budget** under the existing accountant (`effectcraft_render::memory::Accountant`).

Earlier inputs come through `EffectHost::self_at(layer_time, effect_index)` (`EC:crates/effects/src/lib.rs:556`). State lives in the adapter's cache, never the project.

**Oracles and negative tests.**

1. **Cold seek.**
   - Relation: frame 15 cold is bit-equal to rendering 0..15 in order.
   - Also: reverse playback 15→0 equals forward.
2. **Parallel export.**
   - Relation: a Render Queue export with several CPU frames in flight (#1615) equals a single-thread sequential export, bit-exact.
   - This rules out the documented reset behaviour.
3. **Invalidation is exact.**
   - Animate an earlier effect's param from frame 5: frames 0-4 keep their checkpoints and frames ≥5 recompute (count recomputed steps).
   - Change footage: everything recomputes.
   - Change a param of a later effect: nothing recomputes.
4. **Time mapping.**
   - Layer stretch 200 %, a reversed layer and a nested precomp step in **layer** time (`Layer::effective_stretch`, `EffectEnv.layer_span`), not comp frames.
   - Before the layer starts, output is the declared initial state.
5. **Budget.**
   - Preview over the preroll budget shows the instance as stale or unavailable, and that frame is never written to the disk cache.
   - Export over `max_preroll` fails visibly. It never substitutes a reset.
6. **Determinism.**
   - Two processes give identical checkpoints for the same digest.
   - A different state schema gives a cache miss, never reuse.

## 8. Interactive panel (one designer panel)

**Today's seam.**
- A ScriptUI panel is `PanelKind::ScriptPanel(u32)` (`EC:crates/ui-egui/src/dock.rs:45`). It is opened by `open_panel` (`EC:crates/engine/src/cmd/scripts.rs:442`) and remembered by **script file name** in `scriptui_panels.json` (`scripts.rs:47`).
- It runs at launch (L7).
- Its edits are engine commands. One undo group is made by snapshot collapse (`EC:crates/script/src/runtime.rs:279` `native_undo`, `:311` `collapse`).
- `project_epoch` (`EC:crates/engine/src/scriptui.rs:540`) already marks a replaced project.

**Decision.**
- Add a package panel as a sibling dock kind, using a [persistent surface key](panels.md).
- It is painted by the kit UI from a declarative tree produced by a guest reducer over input events.
- It proposes typed `ParamEdit`s on its bound instance only. Preview in a private draft and use one `Session::edit` on validated commit.
- Remembered visible panels reopen as **inert placeholders** until their binding is `Active`. No guest code runs before approval.

**Oracles and negative tests** (DELIVERY slice 2, step 3):

1. **Drag.**
   - A canvas drag of the light position over 30 pointer events produces one History node, and undo restores the pre-drag value.
   - The pointer is mapped through the inverse viewer transform. A drag at 50 % zoom reaches the same document coordinate as at 100 %.
2. **Escape.**
   - Escape mid-drag leaves the project equal to its pre-gesture value and adds no History node.
   - Closing the panel mid-drag behaves the same.
3. **Same value from three routes.**
   - A keyboard nudge, `prop.set` through automation and the panel produce identical stored values.
4. **Panel authority.**
   - Requesting pixels, another instance's params or a file is refused.
   - A proposal targeting an instance uid it was not opened for is refused.
5. **Lifecycle.**
   - Disabling the package retires its body and cancels any pending gesture.
   - Replacing the project (epoch bump) refuses a stale proposal.
   - Relaunch with an unapproved digest runs zero guest instructions.
6. **Accessibility.**
   - The panel's controls appear in the AccessKit tree, as `app.auto` entries do for Effect Controls today.

## 9. Open points for the integrator

- **`EffectRef` versus interned descriptors** (§4 step 1). The decision is `EffectRef`. Reopen only if the 89-site diff blocks the slice.
- **Editing a missing instance's stored values.** Today it is allowed through the stored `Property.ui`. Keep the stored payload inert. Allow host bypass or removal. Preview mapping changes and any clamps during explicit rebind before acceptance.
- **FilmCraft.** Share the binding and transform contract. Keep the EC registry trait local until the [FilmCraft proof](film.md).
