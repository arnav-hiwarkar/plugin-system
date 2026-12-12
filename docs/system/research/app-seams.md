# Craft adapter seams at the December 12 snapshots

This is a source inventory. Paths start at the project root. Line numbers refer to the commit in each heading.
The shared-library section refers to the local reference checkout. Its APIs require a separate check against each lock.
Each grade estimates integration work for the contribution named on that line. It is a design judgment.
S means a bounded projection or action. M adds a catalog, mapping or lifecycle hook.
L crosses editing, persistence or evaluation boundaries. XL changes scheduling, fidelity or isolation.
A cited private function or closed enum is a place to change the host. It confers no existing guest access.
Every action needs identity, permission and a current target at commit. Apply the same checks to headless callers.
Menus, palettes, keys and inspectors should consume owned descriptors. Keep capture, dialogs, focus and recovery in trusted UI.
For replacement, retain host chrome, subscriptions and background work. Switch only the chosen body and provide native restore.
Treat IDs as document-local unless proved otherwise. Rebind after import, duplication or a session change.
Typed decode followed by fresh serialization risks losing unknown keys. “Loss risk” below means a structural inference.
No unknown-field round trip, app execution, build, timing or fault injection was performed. Opaque preservation is unverified unless stated.
Only positive collaboration findings are listed. Absence of a collaboration, palette, scripting or GPU entry means unverified.
Output inventories include separate sinks found in source. Exhaustive coverage of indirect callers and feature combinations is unverified.

### Counting commands

Counts are reproducible source measurements. A live registry total is unverified for every app.
Scan Rust under `crates/engine*/src`. Skip paths containing “test”. Include inline modules.
Count distinct first quoted IDs in cmd!, query!, spec!, macros ending in _cmd! and CommandSpec literals with id first. Allow bare modifier words before the string.
Use spec! and direct literals for PhotoCraft, c calls and direct literals for AniCraft, and CommandSpec::new for WordCraft.
This misses generated IDs and delegated tables. It can include disabled code and inline fixtures. Do not derive authorization or parity from these counts.
For release, enumerate the initialized registry by ID per target and diff it against the UI and automation catalogs.

## EffectCraft · `c365cc90aa69`

### Host and command spine

- App and engine use `effectcraft` at `plugins-effectcraft/apps/effectcraft/Cargo.toml:2`, `effectcraft-engine` at `plugins-effectcraft/crates/engine/Cargo.toml:2`.
- Model uses `effectcraft-project` at `plugins-effectcraft/crates/project/Cargo.toml:2`, `effectcraft-model` at `plugins-effectcraft/crates/model/Cargo.toml:2`.
- Evaluation and UI use `effectcraft-render` at `plugins-effectcraft/crates/render/Cargo.toml:2`, `effectcraft-ui-egui` at `plugins-effectcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `effectcraft`. `plugins-effectcraft/apps/effectcraft/src/main.rs:382`
- Craft UI 0.1.0 from craft-libs `842aedc3b7fd`. `plugins-effectcraft/Cargo.toml:135` `plugins-effectcraft/Cargo.lock:1897`
- egui 0.37.0 at `b9770908e0f3`. Locked wgpu 30.0.1. `plugins-effectcraft/Cargo.toml:263` `plugins-effectcraft/Cargo.lock:3161` `plugins-effectcraft/Cargo.lock:9117`
- 706 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-effectcraft/crates/engine/src/cmd.rs:105`
- Web starts the canvas with WebRunner. Qualify worker execution separately. `plugins-effectcraft/apps/effectcraft-web/src/app.rs:241` `plugins-effectcraft/apps/effectcraft-web/src/app.rs:275`
- Frame workers and job workers have distinct launch paths. `plugins-effectcraft/apps/effectcraft-web/src/frames.rs:91` `plugins-effectcraft/apps/effectcraft-web/src/worker.rs:59`
- M · command. Extend the OnceLock command_specs composition with a session overlay. Keep journal policy. `plugins-effectcraft/crates/engine/src/cmd.rs:175` `plugins-effectcraft/crates/engine/src/cmd.rs:179`
- Session::execute takes a Value. Control and CLI MCP are separate callers. `plugins-effectcraft/crates/engine/src/session/dispatch.rs:10` `plugins-effectcraft/crates/ui-egui/src/control.rs:138` `plugins-effectcraft/apps/effectcraft-cli/src/main.rs:874`
- EditorState follows the project draft. Resolve current selection before applying a proposal. `plugins-effectcraft/crates/engine/src/doc_state.rs:63` `plugins-effectcraft/crates/engine/src/session/edit.rs:52`
- History supports merge keys and undo. Use one merge key per continuous gesture. `plugins-effectcraft/crates/engine/src/history.rs:27` `plugins-effectcraft/crates/engine/src/session/edit.rs:12` `plugins-effectcraft/crates/engine/src/session/edit.rs:164`
- Closure failure discards draft work. Success synchronizes dependent state including template identities. `plugins-effectcraft/crates/engine/src/session/edit.rs:56` `plugins-effectcraft/crates/engine/src/session/edit.rs:64`
- L · analysis. Preserve warp and tracking invalidation when a source changes. `plugins-effectcraft/crates/engine/src/session/edit.rs:67` `plugins-effectcraft/crates/engine/src/session/edit.rs:77`

### Data and evaluation

- Project owns typed u64 item and layer identities. Avoid layer ordinals. `plugins-effectcraft/crates/project/src/lib.rs:60` `plugins-effectcraft/crates/project/src/item.rs:27` `plugins-effectcraft/crates/project/src/item.rs:30`
- M · .ecproj import. Typed JSON repair and file writing risk losing extra fields. See shared schema 2 below. `plugins-effectcraft/crates/project/src/item.rs:372` `plugins-effectcraft/crates/project/src/item.rs:398`
- L · animated property. Bind property data to an effect group. The effect string alone cannot pin code. `plugins-effectcraft/crates/project/src/props.rs:60` `plugins-effectcraft/crates/project/src/props.rs:192`
- Background autosave and recovery differ under control. Test recovery outside automated control too. `plugins-effectcraft/apps/effectcraft/src/main.rs:576` `plugins-effectcraft/apps/effectcraft/src/main.rs:600`
- render_frame samples a composition at a Tick and scale. Respect Current Gamma conversion. `plugins-effectcraft/crates/render/src/frames.rs:218` `plugins-effectcraft/crates/render/src/frames.rs:38`
- Premultiplied f32 RGBA may exceed unity. Never clamp HDR before the host output stage. `plugins-effectcraft/crates/raster/src/lib.rs:3` `plugins-effectcraft/crates/raster/src/lib.rs:27`
- L · CPU effect. Mirror EffectSpec and EffectCtx. Supply evaluated inputs and geometry. `plugins-effectcraft/crates/effects/src/lib.rs:679` `plugins-effectcraft/crates/effects/src/lib.rs:643`
- XL · GPU effect or generator. Qualify GPU dispatch alongside CPU and device loss. `plugins-effectcraft/crates/gpu/src/lib.rs:63` `plugins-effectcraft/crates/gpu/src/lib.rs:69`
- LayerCache hashes evaluated inputs and dependencies. Include provider digest and time dependence. `plugins-effectcraft/crates/render/src/cache.rs:3` `plugins-effectcraft/crates/render/src/cache.rs:17`
- L · auxiliary input. Map sampled pixels onto the actual buffer grid with origin and scale. `plugins-effectcraft/crates/effects/src/plugin.rs:252` `plugins-effectcraft/crates/effects/src/plugin.rs:280`
- Replace API 2 registration. The 1,024-slot cap and process lifetime obstruct reload. `plugins-effectcraft/crates/effects/src/plugin.rs:43` `plugins-effectcraft/crates/effects/src/plugin.rs:52` `plugins-effectcraft/crates/effects/src/plugin.rs:504`
- Leaked descriptors and run_slot make removal unsafe without fresh registry ownership. `plugins-effectcraft/crates/effects/src/plugin.rs:516` `plugins-effectcraft/crates/effects/src/plugin.rs:706`
- Legacy Wasm v1/v2 budgets fuel per pixel plus base. Memory limit 1 GiB. `plugins-effectcraft/crates/plugin/src/wasm.rs:12` `plugins-effectcraft/crates/plugin/src/wasm.rs:88` `plugins-effectcraft/crates/plugin/src/wasm.rs:164` `plugins-effectcraft/crates/plugin/src/wasm.rs:206`
- M · discovery. Replace Plug-ins scanning and installed-library startup together. `plugins-effectcraft/apps/effectcraft/src/main.rs:579` `plugins-effectcraft/apps/effectcraft/src/main.rs:588`
- L · script and form automation. Separate authored actions from retained ScriptUI state. `plugins-effectcraft/crates/script/src/lib.rs:78` `plugins-effectcraft/crates/script/src/lib.rs:86` `plugins-effectcraft/crates/engine/src/scriptui.rs:91`
- M · expression evaluator. Enforce nesting, pass and time budgets on every evaluation. `plugins-effectcraft/crates/expr/src/lib.rs:48` `plugins-effectcraft/crates/expr/src/lib.rs:81`

- L · effect discovery. Join registry, find and instantiate. Preserve property construction and defaults. `plugins-effectcraft/crates/effects/src/lib.rs:741` `plugins-effectcraft/crates/effects/src/lib.rs:805` `plugins-effectcraft/crates/effects/src/lib.rs:950`
- Unresolved effects disappear during filter_map. Propagate a diagnostic before final output. `plugins-effectcraft/crates/render/src/pipeline.rs:911` `plugins-effectcraft/crates/render/src/pipeline.rs:915`
- XL · audio effect or generator. The image stack excludes audio, so register and test it independently. `plugins-effectcraft/crates/effects/src/audio_fx.rs:45` `plugins-effectcraft/crates/effects/src/audio_fx.rs:192` `plugins-effectcraft/crates/effects/src/audio_fx.rs:197`
- Template instance identities are explicitly skipped on save. Allocate durable plugin instance IDs. `plugins-effectcraft/crates/project/src/lib.rs:74`
- L · headless output. Bind the same approved implementation before render. Footage checks alone cannot detect skipped effects. `plugins-effectcraft/apps/effectcraft-cli/src/main.rs:527` `plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1016` `plugins-effectcraft/crates/engine/src/render_queue.rs:716`
- XL · temporal effect. Bound self_at, layer_at and param_at recursion and sample windows. `plugins-effectcraft/crates/effects/src/lib.rs:556` `plugins-effectcraft/crates/effects/src/lib.rs:561` `plugins-effectcraft/crates/effects/src/lib.rs:594`

- L · host wiring. session installs importer, expressions and plugin loaders. headless_session applies a separate memory budget. `plugins-effectcraft/crates/host/src/lib.rs:102` `plugins-effectcraft/crates/host/src/lib.rs:136`
- XL · native helper. Scan helpers beside the executable, under settings and on EFFECTCRAFT_HELPER_PATH. Browser hooks return None. `plugins-effectcraft/crates/host/src/lib.rs:153` `plugins-effectcraft/crates/host/src/lib.rs:166` `plugins-effectcraft/crates/helper-host/src/lib.rs:53`
- Helper protocol v1 uses JSON lines and a frame exchange file. Limit 256 MiB per line and 2²⁸ pixels. `plugins-effectcraft/crates/helper-host/src/protocol.rs:3` `plugins-effectcraft/crates/helper-host/src/protocol.rs:16` `plugins-effectcraft/crates/helper-host/src/protocol.rs:26`
- The helper list is global. OFX appears as an example program name. A functioning OFX implementation is unverified. `plugins-effectcraft/crates/helper-host/src/lib.rs:44` `plugins-effectcraft/crates/helper-host/src/lib.rs:49`
- L · media importer. Mirror prepare_import plus layered PhotoCraft, PSD and vector composition paths. `plugins-effectcraft/crates/engine/src/cmd/file.rs:453` `plugins-effectcraft/crates/engine/src/cmd/file.rs:665` `plugins-effectcraft/crates/engine/src/cmd/file.rs:711`

- M · effect preview. Remove legacy loader and preview admission together. Verify zero-install previews use explicit authority. `plugins-effectcraft/crates/plugin/src/lib.rs:41` `plugins-effectcraft/crates/plugin/src/lib.rs:61` `plugins-effectcraft/crates/plugin/src/lib.rs:77`
- M · legacy library. Separate Catalog metadata and Installed records from local runtime discovery. `plugins-effectcraft/crates/engine/src/system/library.rs:51` `plugins-effectcraft/crates/engine/src/system/library.rs:124`

### Output and authoring

- L · render provider. Cover queued, synchronous and asynchronous jobs. `plugins-effectcraft/crates/engine/src/render_queue.rs:122` `plugins-effectcraft/crates/export/src/lib.rs:233` `plugins-effectcraft/crates/export/src/lib.rs:241`
- XL · encoder. Movie, GIF, WebM, WAV, AIFF and image sequences branch independently. `plugins-effectcraft/crates/export/src/lib.rs:317` `plugins-effectcraft/crates/export/src/lib.rs:325`
- Parallel frames feed encoder calls. Keep ordered output and cancellation. `plugins-effectcraft/crates/export/src/pipeline.rs:616` `plugins-effectcraft/crates/export/src/encode.rs:104`
- L · still output. Save Frame and control PNG require their own final-quality checks. `plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273` `plugins-effectcraft/crates/ui-egui/src/control.rs:849` `plugins-effectcraft/crates/ui-egui/src/control.rs:1048`
- L · interchange. Timeline, Lottie and Blender need explicit unsupported-state reports. `plugins-effectcraft/crates/engine/src/cmd/timeline.rs:160` `plugins-effectcraft/crates/engine/src/cmd/lottie.rs:9` `plugins-effectcraft/crates/engine/src/cmd/blender.rs:60`
- M · templates. Include dependencies when saving reusable controls. `plugins-effectcraft/crates/engine/src/cmd/essential.rs:828`
- M · added panel. Expand PanelKind and DockSpecs::spec together. `plugins-effectcraft/crates/ui-egui/src/dock.rs:17` `plugins-effectcraft/crates/ui-egui/src/dock.rs:61` `plugins-effectcraft/crates/ui-egui/src/dock_ui.rs:654`
- L · replacement. Intercept panel_body before show. Preserve host layout and panel actions. `plugins-effectcraft/crates/ui-egui/src/dock_ui.rs:341` `plugins-effectcraft/crates/ui-egui/src/panels.rs:266`
- S · menu. Merge menu_bar and UI_COMMANDS discovery. `plugins-effectcraft/crates/ui-egui/src/menus/bar.rs:33` `plugins-effectcraft/crates/ui-egui/src/menus/commands.rs:10`
- M · command palette. Preserve query state and return focus on close. `plugins-effectcraft/crates/ui-egui/src/panels/dialogs.rs:846` `plugins-effectcraft/crates/ui-egui/src/panels/dialogs.rs:838`
- S · context action. Bind to the originating header or panel. `plugins-effectcraft/crates/ui-egui/src/header.rs:331` `plugins-effectcraft/crates/ui-egui/src/panels.rs:311`
- L · tool. Extend Tool, tool_slots and the options bar together. `plugins-effectcraft/crates/ui-egui/src/state.rs:11` `plugins-effectcraft/crates/ui-egui/src/header.rs:62` `plugins-effectcraft/crates/ui-egui/src/header.rs:228`
- L · gizmo. Share hit axes, drawing and camera transforms. `plugins-effectcraft/crates/ui-egui/src/panels/viewer/tools.rs:32` `plugins-effectcraft/crates/ui-egui/src/panels/viewer/tools.rs:81`
- M · Effect Controls section. Render alongside effect_editor and retain keyframe ownership. `plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/panel.rs:161`
- M · keys. Resolve active context before handling forwarded chords. `plugins-effectcraft/crates/ui-egui/src/menus/shortcuts.rs:185` `plugins-effectcraft/crates/ui-egui/src/menus/shortcuts.rs:207`
- S · themed form. Use Tokens and the host modal boundary. `plugins-effectcraft/crates/ui-egui/src/theme.rs:49` `plugins-effectcraft/crates/ui-egui/src/panels/dialogs.rs:203`

## FilmCraft · `05825bc05f5a`

### Host and command spine

- App and engine use `filmcraft` at `plugins-filmcraft/apps/filmcraft/Cargo.toml:2`, `filmcraft-engine` at `plugins-filmcraft/crates/engine/Cargo.toml:2`.
- Model uses `filmcraft-project` at `plugins-filmcraft/crates/project/Cargo.toml:2`.
- Evaluation and UI use `filmcraft-render` at `plugins-filmcraft/crates/render/Cargo.toml:2`, `filmcraft-ui-egui` at `plugins-filmcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `filmcraft`. `plugins-filmcraft/apps/filmcraft/src/main.rs:201`
- Craft UI 0.1.0 from craft-libs `51ae85bca957`. `plugins-filmcraft/Cargo.toml:105` `plugins-filmcraft/Cargo.lock:2515`
- egui 0.37.0 at `c4550042e06a`. Locked wgpu 30.0.1. `plugins-filmcraft/Cargo.toml:178` `plugins-filmcraft/Cargo.lock:3455` `plugins-filmcraft/Cargo.lock:10382`
- 289 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-filmcraft/crates/engine/src/commands.rs:25`
- Web starts asynchronously against a canvas ID. Native file assumptions require a separate browser path. `plugins-filmcraft/apps/filmcraft-web/src/lib.rs:148`
- M · command. command_specs builds once. Named target bits come from parameter documentation. `plugins-filmcraft/crates/engine/src/commands.rs:93` `plugins-filmcraft/crates/engine/src/commands.rs:98`
- Session::execute resolves named targets and catches handler panics. Require explicit typed targets. `plugins-filmcraft/crates/engine/src/commands.rs:65` `plugins-filmcraft/crates/engine/src/lib.rs:1023` `plugins-filmcraft/crates/engine/src/lib.rs:1076`
- Control drains in the app. CLI routes MCP separately. `plugins-filmcraft/crates/ui-egui/src/app/control.rs:44` `plugins-filmcraft/apps/filmcraft-cli/src/main.rs:369`
- EditorState and History are distinct. Capture the selection with the intended sequence. `plugins-filmcraft/crates/engine/src/lib.rs:447` `plugins-filmcraft/crates/engine/src/lib.rs:367`
- M · gesture. Use edit_merged for a drag. `plugins-filmcraft/crates/engine/src/lib.rs:1238` `plugins-filmcraft/crates/engine/src/lib.rs:1262`
- edit_group rolls back on error and panic. Scope this guarantee to its checkpoint. `plugins-filmcraft/crates/engine/src/lib.rs:1283` `plugins-filmcraft/crates/engine/src/lib.rs:1304` `plugins-filmcraft/crates/engine/src/lib.rs:1308`
- Use one_undo_step_or_none for compound edits. Stage output files separately. `plugins-filmcraft/crates/engine/src/lib.rs:1338` `plugins-filmcraft/crates/engine/src/lib.rs:1356`

### Data and evaluation

- Project has typed item and clip IDs. Scope instances below the clip. `plugins-filmcraft/crates/project/src/lib.rs:87` `plugins-filmcraft/crates/project/src/lib.rs:90` `plugins-filmcraft/crates/project/src/lib.rs:95`
- EffectInstance resolves its definition. A definition ID cannot distinguish repeated copies. `plugins-filmcraft/crates/project/src/effect.rs:106` `plugins-filmcraft/crates/project/src/effect.rs:200`
- L · .fcproj. Typed decode and validation then encode_with_view risk extra-field loss. See shared schema 22. `plugins-filmcraft/crates/format/src/lib.rs:110` `plugins-filmcraft/crates/format/src/lib.rs:115` `plugins-filmcraft/crates/format/src/lib.rs:143`
- Folder checkpoints need the same version and dependency checks. `plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:80` `plugins-filmcraft/crates/format/src/project_folder/checkpoint.rs:121`
- Autosave starts in Session. Surface unresolved entries in recovery_candidates. `plugins-filmcraft/crates/engine/src/lib.rs:859` `plugins-filmcraft/crates/engine/src/lib.rs:886`
- L · effect. Mirror ParamDef, instance construction and effect_defs before lookup. `plugins-filmcraft/crates/project/src/effect.rs:58` `plugins-filmcraft/crates/project/src/effect.rs:91` `plugins-filmcraft/crates/project/src/effect.rs:962`
- M · keyframe editor. Evaluate at effect_time_at and preserve interpolation. `plugins-filmcraft/crates/project/src/keyframe.rs:162` `plugins-filmcraft/crates/project/src/track.rs:202` `plugins-filmcraft/crates/project/src/effect.rs:209`
- render_sequence descends through tracks into clips. Test nested renders too. `plugins-filmcraft/crates/render/src/lib.rs:116` `plugins-filmcraft/crates/render/src/lib.rs:227` `plugins-filmcraft/crates/render/src/lib.rs:792`
- Linear premultiplied float images pass through decode and display transforms. `plugins-filmcraft/crates/render/src/image.rs:1` `plugins-filmcraft/crates/render/src/colorman.rs:70` `plugins-filmcraft/crates/render/src/colorman.rs:93`
- Cache input transforms by color key. Avoid embedding a display transform in source pixels. `plugins-filmcraft/crates/render/src/colorman.rs:36` `plugins-filmcraft/crates/render/src/colorman.rs:45`
- L · adjustment. Keep effect coverage separate from opacity masks. `plugins-filmcraft/crates/render/src/mask.rs:171` `plugins-filmcraft/crates/render/src/mask.rs:189` `plugins-filmcraft/crates/render/src/mask.rs:204`
- XL · transition. Two input plans and GPU eligibility must agree on handles. `plugins-filmcraft/crates/project/src/vtransition.rs:125` `plugins-filmcraft/crates/render/src/plan.rs:168` `plugins-filmcraft/crates/render/src/plan.rs:253`
- L · generator. Implement both video_frame and audio where applicable. `plugins-filmcraft/crates/media/src/generators.rs:51` `plugins-filmcraft/crates/media/src/generators.rs:152` `plugins-filmcraft/crates/media/src/generators.rs:167`
- XL · GPU renderer. Respect separate output and accumulation formats. `plugins-filmcraft/crates/gpu/src/lib.rs:42` `plugins-filmcraft/crates/gpu/src/lib.rs:53` `plugins-filmcraft/crates/gpu/src/lib.rs:70`
- L · temporal processor. CorrectedCache needs provider-aware invalidation. `plugins-filmcraft/crates/render/src/vfx/temporal.rs:681`

- Include digest in preview segment hashes. Invalidate nested sources and version the key. `plugins-filmcraft/crates/render/src/preview.rs:49` `plugins-filmcraft/crates/render/src/preview.rs:134` `plugins-filmcraft/crates/render/src/preview.rs:307`
- XL · audio effect. Include layout-aware mix and live graph mix. `plugins-filmcraft/crates/render/src/audio.rs:35` `plugins-filmcraft/crates/render/src/audio.rs:41` `plugins-filmcraft/crates/render/src/mixer.rs:890`
- XL · frame provider. Register desktop and CLI paths. Test direct RGBA8, float and CPU branches. `plugins-filmcraft/apps/filmcraft/src/main.rs:755` `plugins-filmcraft/apps/filmcraft-cli/src/main.rs:305` `plugins-filmcraft/crates/export/src/pipeline.rs:288`
- Run preflight before sidecar creation. Browser jobs advance between UI frames with a full-resolution provider. `plugins-filmcraft/crates/engine/src/export_tools.rs:565` `plugins-filmcraft/crates/engine/src/export_tools.rs:570` `plugins-filmcraft/crates/engine/src/export_tools.rs:573`
- L · stepped exporter. Pin one catalog generation until the last step. `plugins-filmcraft/crates/export/src/job.rs:163` `plugins-filmcraft/crates/export/src/job.rs:205`
- L · proxy and preview writers. Check generated video and audio before cache insertion. `plugins-filmcraft/crates/engine/src/proxies.rs:238` `plugins-filmcraft/crates/engine/src/previews.rs:704` `plugins-filmcraft/crates/engine/src/previews.rs:752`
- M · still writers. Guard direct PNG encoding in color and graphic-template operations. `plugins-filmcraft/crates/engine/src/color.rs:506` `plugins-filmcraft/crates/engine/src/graphic_templates.rs:602`
- S · preset exchange. Preserve settings without carrying permission grants. `plugins-filmcraft/crates/engine/src/export_tools.rs:1316` `plugins-filmcraft/crates/engine/src/export_tools.rs:1407`

- L · custom CPU kernel. Resolve names, enumerate definitions and extend apply together. `plugins-filmcraft/crates/engine/src/commands.rs:471` `plugins-filmcraft/crates/engine/src/commands.rs:5106` `plugins-filmcraft/crates/render/src/effects.rs:118`
- M · animated inspector. An effect index participates in graph_key. Invalidate on reorder. `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:55` `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:144`
- L · queue admission. Recheck at pump_queue and before in-memory publication. `plugins-filmcraft/crates/engine/src/export_tools.rs:798` `plugins-filmcraft/crates/engine/src/export_tools.rs:1008` `plugins-filmcraft/apps/filmcraft-web/src/fs.rs:411`

- L · typed effects. EffectKind covers audio and video transitions as well as processors. Validate each ParamKind against its renderer. `plugins-filmcraft/crates/project/src/effect.rs:23` `plugins-filmcraft/crates/project/src/effect.rs:31`
- M · processor editor. Reconcile custom setup and mask rows as well as scalar controls. `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:82` `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/rows.rs:91`

### Output and authoring

- L · export action. Cover spawn_export and direct export calls. `plugins-filmcraft/crates/engine/src/export_tools.rs:545` `plugins-filmcraft/crates/engine/src/export_tools.rs:661` `plugins-filmcraft/crates/export/src/run.rs:113`
- Own-thread rendering splits audio-only AAC, MP3, WAV, AIFF, FLAC from sequences and GIF. `plugins-filmcraft/crates/export/src/run.rs:76` `plugins-filmcraft/crates/export/src/run.rs:139` `plugins-filmcraft/crates/export/src/run.rs:206`
- XL · container output. Include MKV, MXF and the pipeline branch. `plugins-filmcraft/crates/export/src/lib.rs:22` `plugins-filmcraft/crates/export/src/lib.rs:24` `plugins-filmcraft/crates/export/src/lib.rs:27`
- XL · video and audio encoders. Register factories and renderer probes with bounded lifetimes. `plugins-filmcraft/crates/export/src/registry.rs:101` `plugins-filmcraft/crates/export/src/registry.rs:237` `plugins-filmcraft/crates/export/src/lib.rs:70`
- L · still and preview exports. Guard direct still encoding as well as jobs. `plugins-filmcraft/crates/engine/src/keyboard.rs:624` `plugins-filmcraft/crates/export/src/lib.rs:85` `plugins-filmcraft/crates/ui-egui/src/menus.rs:365`
- L · interchange. Check project translation and AAF/OMF separately. `plugins-filmcraft/crates/engine/src/interchange.rs:179` `plugins-filmcraft/crates/engine/src/aaf_omf.rs:411` `plugins-filmcraft/crates/engine/src/aaf_omf.rs:444`
- M · caption and transcript formats. Preserve track time references. `plugins-filmcraft/crates/engine/src/captions.rs:466` `plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:148`
- M · selection and ALE. Validate selected IDs again before writing. `plugins-filmcraft/crates/engine/src/project_tools.rs:852` `plugins-filmcraft/crates/engine/src/project_tools.rs:874`
- M · LUT and graphic templates. Keep export data independent of executable entries. `plugins-filmcraft/crates/engine/src/color.rs:176` `plugins-filmcraft/crates/engine/src/graphic_templates.rs:444`
- M · panel. FilmSpecs::spec maps a closed PanelKind to dock metadata. `plugins-filmcraft/crates/ui-egui/src/dock.rs:13` `plugins-filmcraft/crates/ui-egui/src/dock.rs:49` `plugins-filmcraft/crates/ui-egui/src/dock_ui.rs:63`
- L · body replacement. Keep command scope and panel rows synchronized. `plugins-filmcraft/crates/ui-egui/src/dock_ui.rs:79` `plugins-filmcraft/crates/ui-egui/src/dock_ui.rs:542` `plugins-filmcraft/crates/ui-egui/src/dock_ui.rs:611`
- S · menu command. Route UI_COMMANDS through invoke. `plugins-filmcraft/crates/ui-egui/src/menus.rs:28` `plugins-filmcraft/crates/ui-egui/src/menus.rs:286`
- S · quick action or context item. Preserve appearance menu placement. `plugins-filmcraft/crates/ui-egui/src/header.rs:220` `plugins-filmcraft/crates/ui-egui/src/panels/settings.rs:168`
- L · tool. Mirror Tool and tool_slots. Host retains rail layout. `plugins-filmcraft/crates/ui-egui/src/state.rs:9` `plugins-filmcraft/crates/ui-egui/src/panels/tools.rs:30` `plugins-filmcraft/crates/ui-egui/src/panels/tools.rs:45`
- L · monitor overlay. Translate canvas_controls into checked actions. `plugins-filmcraft/crates/ui-egui/src/panels/graphics/overlay.rs:69` `plugins-filmcraft/crates/ui-egui/src/panels/graphics/overlay.rs:268`
- M · property section. Reuse row editing and native navigation. `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/properties.rs:147` `plugins-filmcraft/crates/ui-egui/src/panels/effect_controls/properties.rs:216`
- M · binding. Keep window shortcuts and focused inputs distinct. `plugins-filmcraft/crates/ui-egui/src/dock.rs:138` `plugins-filmcraft/crates/ui-egui/src/framework.rs:419`
- S · dialog. Host applies the theme and owns modal display. `plugins-filmcraft/crates/ui-egui/src/app.rs:326` `plugins-filmcraft/crates/ui-egui/src/panels/dialogs.rs:125`

## PhotoCraft · `6f2c920b2f23`

### Host and command spine

- App and engine use `photocraft` at `plugins-photocraft/apps/photocraft/Cargo.toml:2`, `photocraft-engine` at `plugins-photocraft/crates/engine/Cargo.toml:2`, `photocraft-engine-core` at `plugins-photocraft/crates/engine-core/Cargo.toml:2`.
- Model uses `photocraft-doc` at `plugins-photocraft/crates/doc/Cargo.toml:2`.
- Evaluation and UI use `photocraft-compose` at `plugins-photocraft/crates/compose/Cargo.toml:2`, `photocraft-ui-egui` at `plugins-photocraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `photocraft`. `plugins-photocraft/apps/photocraft/src/main.rs:500`
- Craft UI 0.1.0 from craft-libs `fe49a1892664`. `plugins-photocraft/Cargo.toml:15` `plugins-photocraft/Cargo.lock:2490`
- egui 0.37.0 at `c4550042e06a`. Locked wgpu 30.0.1. `plugins-photocraft/Cargo.toml:375` `plugins-photocraft/Cargo.lock:3230` `plugins-photocraft/Cargo.lock:10032`
- 708 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-photocraft/crates/engine-core/src/registry.rs:16`
- Browser boot installs a WebRunner. Verify band budgets on browser memory separately. `plugins-photocraft/apps/photocraft-web/src/web.rs:52` `plugins-photocraft/apps/photocraft-web/src/web.rs:87`
- M · command. Installed registry lookup can yield an empty list. Attach after installation. `plugins-photocraft/crates/engine-core/src/registry.rs:75` `plugins-photocraft/crates/engine-core/src/registry.rs:80`
- Session::execute validates then admits. Preserve both checks. `plugins-photocraft/crates/engine-core/src/session/execute.rs:14` `plugins-photocraft/crates/engine-core/src/session/execute.rs:34` `plugins-photocraft/crates/engine-core/src/session/execute.rs:90`
- Control drains in UI. Automation exposes MCP alongside the CLI. `plugins-photocraft/crates/ui-egui/src/app/control.rs:24` `plugins-photocraft/crates/automation/src/server.rs:10` `plugins-photocraft/apps/photocraft-cli/src/main.rs:3`
- Snapshot selected LayerIds and the active target independently. `plugins-photocraft/crates/engine-core/src/state.rs:149` `plugins-photocraft/crates/engine-core/src/session/execute.rs:312`
- M · edit. edit_with clones the document and active layer. Closure errors precede publication. `plugins-photocraft/crates/engine-core/src/session/execute.rs:291` `plugins-photocraft/crates/engine-core/src/session/execute.rs:315`
- Undo and recorded actions intersect here. Submit one document edit for a grouped change. `plugins-photocraft/crates/engine-core/src/session/history.rs:6` `plugins-photocraft/crates/engine-core/src/session/execute.rs:292`
- Preserve render authorization and scratch error checks even on cache hits. `plugins-photocraft/crates/engine-core/src/session/execute.rs:296` `plugins-photocraft/crates/engine-core/src/session/execute.rs:323`

### Data and evaluation

- Document has distinct layer, smart-content and document IDs. Scope nested edits twice. `plugins-photocraft/crates/doc/src/lib.rs:64` `plugins-photocraft/crates/doc/src/lib.rs:74` `plugins-photocraft/crates/doc/src/lib.rs:89` `plugins-photocraft/crates/doc/src/lib.rs:1036`
- L · layer kind. Mirror LayerContent and Layer. Require explicit representation in the file. `plugins-photocraft/crates/doc/src/lib.rs:716` `plugins-photocraft/crates/doc/src/lib.rs:749`
- .pcraft manifest v1 uses typed conversions in both directions. Extra fields risk loss. `plugins-photocraft/crates/format/src/manifest.rs:17` `plugins-photocraft/crates/format/src/convert.rs:258` `plugins-photocraft/crates/format/src/convert.rs:648`
- M · native format reader. Exercise bytes and path entry points. `plugins-photocraft/crates/format/src/lib.rs:218` `plugins-photocraft/crates/format/src/lib.rs:223` `plugins-photocraft/crates/format/src/lib.rs:241`
- Integrate Autosaver, RecoveryStore and recover. Retain missing filters in recovered work. `plugins-photocraft/crates/format/src/lib.rs:48` `plugins-photocraft/crates/format/src/lib.rs:49`
- CPU render and render_tiled produce straight-alpha f32 RGBA. `plugins-photocraft/crates/compose/src/lib.rs:100` `plugins-photocraft/crates/compose/src/render.rs:28` `plugins-photocraft/crates/compose/src/render.rs:38`
- L · band processor. Preserve PrefixCache, CMYK space and band boundaries. `plugins-photocraft/crates/compose/src/render.rs:54` `plugins-photocraft/crates/compose/src/render.rs:228` `plugins-photocraft/crates/compose/src/render.rs:259`
- XL · compositor. Qualify reduced previews separately from GPU Compositor plans. `plugins-photocraft/crates/compose/src/reduced.rs:47` `plugins-photocraft/crates/gpu/src/lib.rs:49` `plugins-photocraft/crates/gpu/src/lib.rs:71`
- L · live filter. Add dispatch inside apply_smart_filters. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:132` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:213`
- Extend StageKey, placement and filter hashes with package and resource generations. `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:14` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:40` `plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:51`
- M · destructive filter. Keep surface selection and layer checks. `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:105` `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:152`
- Replace import-free Wasm ABI 1. Module 32 MiB, memory 512 MiB. `plugins-photocraft/crates/plugins/src/runtime.rs:14` `plugins-photocraft/crates/plugins/src/runtime.rs:47` `plugins-photocraft/crates/plugins/src/runtime.rs:208`
- Banded concurrency and ParamSpec constrain filters. Manifest 64 KiB, 64 parameters, overlap 256. `plugins-photocraft/crates/plugins/src/runtime.rs:63` `plugins-photocraft/crates/plugins/src/manifest.rs:9` `plugins-photocraft/crates/plugins/src/manifest.rs:65`
- Scale preview parameters once. Animated plugin tracks remain unverified. `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:64` `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:79`
- L · brush or preset. Separate stamp dynamics from saved presets. `plugins-photocraft/crates/paint/src/lib.rs:22` `plugins-photocraft/crates/paint/src/lib.rs:24` `plugins-photocraft/crates/paint/src/lib.rs:29`
- M · scripted pattern. Preserve tile coordinates and explicit seed. `plugins-photocraft/crates/compose/src/scripted_pattern.rs:461`

- Global folder registration is shared with scratch sessions. Resolve a per-job authorized snapshot. `plugins-photocraft/crates/plugins/src/registry.rs:1` `plugins-photocraft/crates/plugins/src/registry.rs:53` `plugins-photocraft/crates/plugins/src/registry.rs:103`
- L · Save a Copy. Cover direct encode and alternate paths. `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:265` `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/save.rs:328`
- L · layer export. Preserve per-layer ICC choices and file reports. `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:67` `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:260`
- L · raw batch output. Validate each scratch session before encoding. `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/raw_save_images.rs:229` `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/raw_save_images.rs:276`
- XL · video. Apply render limits across the requested timeline range. `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:121` `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:660` `plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:763`

- A DocState owns History. Preserve rollback_step and target restoration across failed action playback. `plugins-photocraft/crates/engine-core/src/doc_state.rs:9` `plugins-photocraft/crates/engine-core/src/session/history.rs:138`
- M · local install. Replace install, preference sync and reload together. `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:169` `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:206` `plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:232`

### Output and authoring

- M · importer. Extend detection and preflight before decoding. `plugins-photocraft/crates/io/src/lib.rs:576` `plugins-photocraft/crates/io/src/lib.rs:581`
- L · exporter. Cover direct bytes and optional custom BandRenderer. `plugins-photocraft/crates/io/src/lib.rs:1181` `plugins-photocraft/crates/io/src/lib.rs:1194` `plugins-photocraft/crates/io/src/lib.rs:1213`
- Preserve checked_stages around stage dispatch. Refuse unreadable scratch even after rendering. `plugins-photocraft/crates/io/src/lib.rs:1222` `plugins-photocraft/crates/io/src/lib.rs:1273`
- L · batch action. Recheck cancellation and authorization before each write. `plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:831` `plugins-photocraft/crates/engine-core/src/jobs.rs:297`
- L · vector and layer-comp output. Check separate commands. `plugins-photocraft/crates/engine-vector/src/cmd/smart_svg_cmds.rs:156` `plugins-photocraft/crates/engine-vector/src/cmd/comps_cmds.rs:36`
- M · action and pattern exchange. Serialize recipes separately from rendered pixels. `plugins-photocraft/crates/engine-core/src/cmd/atn_cmds/convert.rs:392` `plugins-photocraft/crates/engine-core/src/cmd/pattern_cmds.rs:379`
- M · panel. Reconcile PanelEntry with Workspace and show_panel. `plugins-photocraft/crates/ui-egui/src/panels/registry.rs:24` `plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:28` `plugins-photocraft/crates/ui-egui/src/panels/panel_docking.rs:85`
- L · body replacement. Include worker revisions in region versions. `plugins-photocraft/crates/ui-egui/src/panels/region_versions.rs:36` `plugins-photocraft/crates/ui-egui/src/panels/region_versions.rs:192`
- Keep update independent of histogram show when substituting a scope. `plugins-photocraft/crates/ui-egui/src/panels/histogram_panel.rs:404` `plugins-photocraft/crates/ui-egui/src/panels/histogram_panel.rs:589`
- S · menu action. Replace rows, is_enabled and menu together. `plugins-photocraft/crates/ui-egui/src/menus/bar.rs:30` `plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:25` `plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:52` `plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:59`
- S · palette or context item. Bind the transform target at invocation. `plugins-photocraft/crates/ui-egui/src/dialogs/palette.rs:48` `plugins-photocraft/crates/ui-egui/src/tools/cas_transform.rs:140`
- L · tool. Extend Tool and toolbar routing. `plugins-photocraft/crates/ui-egui/src/state/tool.rs:4` `plugins-photocraft/crates/ui-egui/src/state/tool.rs:181` `plugins-photocraft/crates/ui-egui/src/panels/toolbar.rs:452`
- M · inspector. Route the correct layer body into adjustment_controls. `plugins-photocraft/crates/ui-egui/src/panels/properties.rs:74` `plugins-photocraft/crates/ui-egui/src/panels/properties.rs:151`
- L · path overlay. Share visibility planning and canvas coordinates. `plugins-photocraft/crates/ui-egui/src/tools/vector_ui/overlay.rs:123` `plugins-photocraft/crates/ui-egui/src/tools/vector_ui/overlay.rs:140`
- M · keys. Honor effective bindings and focused editors. `plugins-photocraft/crates/ui-egui/src/input/shortcuts.rs:69` `plugins-photocraft/crates/ui-egui/src/menus/invoke.rs:845`
- S · themed form. Use the current setup and open_param. `plugins-photocraft/crates/ui-egui/src/app.rs:34` `plugins-photocraft/crates/ui-egui/src/dialogs.rs:232`

## VectorCraft · `98524ed58d7e`

### Host and command spine

- App and engine use `vectorcraft` at `plugins-vectorcraft/apps/vectorcraft/Cargo.toml:2`, `vectorcraft-engine` at `plugins-vectorcraft/crates/engine/Cargo.toml:2`.
- Model uses `vectorcraft-doc` at `plugins-vectorcraft/crates/doc/Cargo.toml:2`.
- Evaluation and UI use `vectorcraft-render` at `plugins-vectorcraft/crates/render/Cargo.toml:2`, `vectorcraft-ui-egui` at `plugins-vectorcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `vectorcraft`. `plugins-vectorcraft/apps/vectorcraft/src/main.rs:688`
- Craft UI 0.1.0 from craft-libs `6eb5aad6c738`. `plugins-vectorcraft/Cargo.toml:67` `plugins-vectorcraft/Cargo.lock:2312`
- egui 0.37.0 at `c81dc5608eb5`. Locked wgpu 30.0.1. `plugins-vectorcraft/Cargo.toml:234` `plugins-vectorcraft/Cargo.lock:2984` `plugins-vectorcraft/Cargo.lock:9494`
- 1120 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-vectorcraft/crates/engine/src/cmd.rs:143`
- Browser WebRunner uses a worker link. Treat worker termination as a lifecycle event. `plugins-vectorcraft/apps/vectorcraft-web/src/web.rs:87` `plugins-vectorcraft/apps/vectorcraft-web/src/web.rs:104` `plugins-vectorcraft/apps/vectorcraft-web/src/plugin_workers.rs:32`
- M · command. Extend command_specs and find_command together. ParamSchema is optional. `plugins-vectorcraft/crates/engine/src/cmd.rs:304` `plugins-vectorcraft/crates/engine/src/cmd.rs:438`
- Session::execute takes borrowed JSON. Control and CLI live MCP need explicit principals. `plugins-vectorcraft/crates/engine/src/session/execute.rs:77` `plugins-vectorcraft/crates/ui-egui/src/app/control.rs:34` `plugins-vectorcraft/apps/vectorcraft-cli/src/main.rs:66`
- HistoryEntry stores selection. Capture the document revision as well. `plugins-vectorcraft/crates/engine/src/history.rs:11` `plugins-vectorcraft/crates/engine/src/history.rs:206`
- edit restores document and selection on error. An interaction defers the undo push. `plugins-vectorcraft/crates/engine/src/session/edit.rs:28` `plugins-vectorcraft/crates/engine/src/session/edit.rs:176` `plugins-vectorcraft/crates/engine/src/session/edit.rs:185`
- L · effect drag. Preserve interaction cancellation and paint restoration. `plugins-vectorcraft/crates/engine/src/session/edit.rs:232` `plugins-vectorcraft/crates/engine/src/session/edit.rs:738`

### Data and evaluation

- Document object references use u64 NodeId. Avoid persisting layer position. `plugins-vectorcraft/crates/doc/src/lib.rs:186` `plugins-vectorcraft/crates/doc/src/node/ids.rs:6`
- Separate the document version 3 constant from the shared container revision. Placed content has another threshold. `plugins-vectorcraft/crates/doc/src/limits.rs:20` `plugins-vectorcraft/crates/format/src/lib.rs:66` `plugins-vectorcraft/crates/format/src/lib.rs:75`
- L · native save. Inspect unpack and body encoding separately for nested fields. `plugins-vectorcraft/crates/format/src/lib.rs:397` `plugins-vectorcraft/crates/format/src/lib.rs:504` `plugins-vectorcraft/crates/format/src/lib.rs:577`
- Respect smaller wasm32 budgets during load and recovery. `plugins-vectorcraft/crates/format/src/lib.rs:87` `plugins-vectorcraft/crates/format/src/lib.rs:564`
- Preserve offer, tick and recovery write when plugin data is unavailable. `plugins-vectorcraft/crates/ui-egui/src/recovery.rs:89` `plugins-vectorcraft/crates/ui-egui/src/recovery.rs:107` `plugins-vectorcraft/crates/ui-egui/src/recovery.rs:129`
- L · renderer. Cover full frame, patch and region paths. `plugins-vectorcraft/crates/render/src/renderer.rs:149` `plugins-vectorcraft/crates/render/src/renderer.rs:161` `plugins-vectorcraft/crates/render/src/renderer.rs:560`
- Cache eviction follows frame stamps. Invalidate after provider changes. `plugins-vectorcraft/crates/render/src/renderer.rs:377` `plugins-vectorcraft/crates/render/src/renderer.rs:423`
- L · stack effect. Extend stack_keys and clipping fingerprints. `plugins-vectorcraft/crates/render/src/stacked.rs:52` `plugins-vectorcraft/crates/render/src/stacked.rs:184` `plugins-vectorcraft/crates/render/src/stacked.rs:295`
- Straight RGBA8 appears in canvas paint. End-to-end GPU, threading and color equivalence remain unverified. `plugins-vectorcraft/crates/render/src/renderer.rs:490` `plugins-vectorcraft/crates/render/src/renderer.rs:851`
- L · appearance effect. Keep live and baked forms consistent. `plugins-vectorcraft/crates/effects/src/lib.rs:40` `plugins-vectorcraft/crates/effects/src/lib.rs:46`
- L · brush. Serialize BrushKind and referenced artwork under the document library. `plugins-vectorcraft/crates/brush/src/lib.rs:34` `plugins-vectorcraft/crates/brush/src/lib.rs:40` `plugins-vectorcraft/crates/brush/src/lib.rs:50`
- Legacy Wasm ABI 1 exposes heavy budgets of a billion fuel and 300 seconds. `plugins-vectorcraft/crates/plugins/src/runtime.rs:18` `plugins-vectorcraft/crates/plugins/src/runtime.rs:109` `plugins-vectorcraft/crates/plugins/src/runtime.rs:112`
- Replace JS package entry too. Script cap 8 MiB. `plugins-vectorcraft/crates/plugins/src/js.rs:39` `plugins-vectorcraft/crates/plugins/src/js.rs:42` `plugins-vectorcraft/crates/plugins/src/js.rs:73`
- M · generators and commands. Map parameter, command and menu limits explicitly. `plugins-vectorcraft/crates/plugins/src/manifest.rs:19` `plugins-vectorcraft/crates/plugins/src/manifest.rs:29` `plugins-vectorcraft/crates/plugins/src/manifest.rs:42`
- L · subscriptions. Bound pending events and frame handlers. Avoid preview feedback. `plugins-vectorcraft/crates/engine/src/plugin_events.rs:41` `plugins-vectorcraft/crates/engine/src/plugin_events.rs:48`
- Preserve script-specific file checks and command recording. `plugins-vectorcraft/crates/engine/src/file_access.rs:523` `plugins-vectorcraft/crates/engine/src/doc_state.rs:721`

- Top-level unknown keys survive through flattened extra. Foreign data has a distinct unknown map. Nested preservation remains unverified. `plugins-vectorcraft/crates/doc/src/lib.rs:280` `plugins-vectorcraft/crates/doc/src/lib.rs:330` `plugins-vectorcraft/crates/doc/src/lib.rs:333`
- M · library. Keep per-folder grants and disabled state separate from PDF presets and ICC profiles. `plugins-vectorcraft/crates/engine/src/store.rs:1` `plugins-vectorcraft/crates/engine/src/store.rs:20` `plugins-vectorcraft/crates/engine/src/store.rs:112`
- M · format detection. Match pick and named_for_place with bounded 64 KiB sniffing. `plugins-vectorcraft/crates/engine/src/cmd/fileio/importer.rs:60` `plugins-vectorcraft/crates/engine/src/cmd/fileio/importer.rs:75` `plugins-vectorcraft/crates/engine/src/cmd/fileio/importer.rs:124`
- L · background load. Discard late worker discoveries after a catalog change. `plugins-vectorcraft/crates/plugins/src/loader.rs:134` `plugins-vectorcraft/crates/plugins/src/loader.rs:217`

- CPU raster uses selectable thread counts as well as a single-threaded context. `plugins-vectorcraft/crates/render/src/threads.rs:5` `plugins-vectorcraft/crates/render/src/threads.rs:31`
- M · object filter and generator. Distinguish editable parameter-driven art from immediate selection rewrites. `plugins-vectorcraft/crates/plugins/src/manifest.rs:230` `plugins-vectorcraft/crates/plugins/src/manifest.rs:242`

- L · JavaScript command. Keep script.run fuel validation separate from JS plugin package limits. `plugins-vectorcraft/crates/engine/src/cmd/scripts.rs:156` `plugins-vectorcraft/crates/engine/src/cmd/scripts.rs:178` `plugins-vectorcraft/crates/js/src/lib.rs:259`
- L · action replay. Bind folder and dataset destinations before play_steps. `plugins-vectorcraft/crates/engine/src/cmd/fileio/action_batch.rs:202` `plugins-vectorcraft/crates/engine/src/cmd/fileio/action_batch.rs:252` `plugins-vectorcraft/crates/engine/src/cmd/fileio/action_batch.rs:374`

### Output and authoring

- M · importer. Connect importer dispatch and specialized format readers. `plugins-vectorcraft/crates/engine/src/cmd/fileio.rs:32` `plugins-vectorcraft/crates/engine/src/cmd/fileio.rs:37` `plugins-vectorcraft/crates/engine/src/cmd/fileio.rs:42`
- L · exporter. Document, selection and Office flows use different preparation. `plugins-vectorcraft/crates/engine/src/cmd/fileio/export.rs:94` `plugins-vectorcraft/crates/engine/src/cmd/fileio/export.rs:367` `plugins-vectorcraft/crates/engine/src/cmd/fileio/export.rs:398`
- Replace plugin exporter naming and retain warnings and multi-file results. `plugins-vectorcraft/crates/engine/src/cmd/fileio/encode.rs:1053` `plugins-vectorcraft/crates/engine/src/cmd/fileio/encode.rs:1062` `plugins-vectorcraft/crates/engine/src/cmd/fileio/encode.rs:1169`
- L · screens output. Stage the whole encode_and_write result. `plugins-vectorcraft/crates/engine/src/cmd/fileio/screens.rs:761` `plugins-vectorcraft/crates/engine/src/cmd/fileio/screens.rs:1382`
- M · SVG and text writers. Negotiate representation loss explicitly. `plugins-vectorcraft/crates/engine/src/cmd/fileio/svg.rs:207` `plugins-vectorcraft/crates/engine/src/cmd/fileio/text.rs:42`
- M · panel. Reuse registered lookup and panel_body with durable unknown placeholders. `plugins-vectorcraft/crates/ui-egui/src/panel_docking.rs:130` `plugins-vectorcraft/crates/ui-egui/src/dock.rs:85` `plugins-vectorcraft/crates/ui-egui/src/panels/plugin_panel.rs:99`
- L · replace panel dispatch. Move send out of drawing. Coalesce selection updates. `plugins-vectorcraft/crates/ui-egui/src/panels/plugin_panel.rs:190` `plugins-vectorcraft/crates/ui-egui/src/panels/plugin_panel.rs:385`
- M · inspector. Preserve RowKey for mixed appearance selection. `plugins-vectorcraft/crates/ui-egui/src/panels/appearance.rs:106` `plugins-vectorcraft/crates/ui-egui/src/panels/appearance.rs:458`
- S · menu, context and palette. Merge command discovery and context_items. `plugins-vectorcraft/crates/ui-egui/src/menus.rs:65` `plugins-vectorcraft/crates/ui-egui/src/menus/context.rs:9` `plugins-vectorcraft/crates/ui-egui/src/palette.rs:986`
- L · tool. A Send Tool must integrate toolbar slots and input state. `plugins-vectorcraft/crates/tools/src/lib.rs:138` `plugins-vectorcraft/crates/ui-egui/src/toolbar.rs:41` `plugins-vectorcraft/crates/ui-egui/src/toolbar.rs:177`
- M · placement overlay and properties. Keep cursor geometry independent from inspector repaint. `plugins-vectorcraft/crates/ui-egui/src/place.rs:859` `plugins-vectorcraft/crates/ui-egui/src/dock.rs:139`
- M · shortcut. Route run_fired only after text_has_keys checks. `plugins-vectorcraft/crates/ui-egui/src/shortcuts.rs:25` `plugins-vectorcraft/crates/ui-egui/src/shortcuts.rs:178`
- S · dialog. Use theme_id and host action forms. `plugins-vectorcraft/crates/ui-egui/src/theme.rs:112` `plugins-vectorcraft/crates/ui-egui/src/dialogs.rs:4`

## FigCraft · `3edf3755897f`

### Host and command spine

- App and engine use `figcraft` at `plugins-figcraft/apps/figcraft/Cargo.toml:2`, `figcraft-engine` at `plugins-figcraft/crates/engine/Cargo.toml:2`.
- Model uses `figcraft-doc` at `plugins-figcraft/crates/doc/Cargo.toml:2`.
- Evaluation and UI use `figcraft-render` at `plugins-figcraft/crates/render/Cargo.toml:2`, `figcraft-layout` at `plugins-figcraft/crates/layout/Cargo.toml:2`, `figcraft-ui-egui` at `plugins-figcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `figcraft`. `plugins-figcraft/apps/figcraft/src/main.rs:386`
- Craft UI 0.1.0 from craft-libs `6086036ba1ad`. `plugins-figcraft/Cargo.toml:69` `plugins-figcraft/Cargo.lock:1972`
- egui 0.37.0 at `c4550042e06a`. Locked wgpu 30.0.1. `plugins-figcraft/Cargo.toml:256` `plugins-figcraft/Cargo.lock:2685` `plugins-figcraft/Cargo.lock:8745`
- 789 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-figcraft/crates/engine/src/cmd.rs:39`
- WebRunner boots the UI. Browser guest execution is a separate qualification. `plugins-figcraft/apps/figcraft-web/src/web.rs:33` `plugins-figcraft/apps/figcraft-web/src/web.rs:78`
- M · command. Merge registry list and indexed lookup. Menu and shortcut derive separately. `plugins-figcraft/crates/engine/src/cmd.rs:76` `plugins-figcraft/crates/engine/src/cmd.rs:161` `plugins-figcraft/crates/engine/src/cmd.rs:165`
- execute_as and execute need origin tracking. Include control inspection and headless MCP. `plugins-figcraft/crates/engine/src/session/exec.rs:101` `plugins-figcraft/crates/engine/src/session/exec.rs:116` `plugins-figcraft/crates/ui-egui/src/app/control.rs:43` `plugins-figcraft/apps/figcraft-cli/src/lib.rs:162`
- History owns entries with node selection. Use scoped undo in collaborative work. `plugins-figcraft/crates/engine/src/doc_state.rs:8` `plugins-figcraft/crates/engine/src/doc_state.rs:161`
- M · interaction. Begin, commit or cancel against a group checkpoint. `plugins-figcraft/crates/engine/src/session/undo.rs:21` `plugins-figcraft/crates/engine/src/session/undo.rs:61` `plugins-figcraft/crates/engine/src/session/undo.rs:122` `plugins-figcraft/crates/engine/src/session/undo.rs:142`
- Guarded edits check instance structure, live access and finite geometry. Preview lacks normal rollback. `plugins-figcraft/crates/engine/src/session/exec.rs:150` `plugins-figcraft/crates/engine/src/session/exec.rs:174` `plugins-figcraft/crates/engine/src/session/exec.rs:185`
- Normalization is guarded. Preserve internal-error cleanup and timer pruning. `plugins-figcraft/crates/engine/src/session/exec.rs:192` `plugins-figcraft/crates/engine/src/session/exec.rs:250`

### Data and evaluation

- Document uses NodeId and IdAlloc. Remap IDs across documents. `plugins-figcraft/crates/doc/src/lib.rs:96` `plugins-figcraft/crates/doc/src/lib.rs:173` `plugins-figcraft/crates/doc/src/lib.rs:252`
- L · native archive. Typed JSON and history writers risk dropping extras. See shared v1 envelope. `plugins-figcraft/crates/format/src/lib.rs:74` `plugins-figcraft/crates/format/src/lib.rs:526` `plugins-figcraft/crates/format/src/lib.rs:583`
- Preserve external images, versions and lazy archive opening. `plugins-figcraft/crates/format/src/lib.rs:53` `plugins-figcraft/crates/format/src/lib.rs:618` `plugins-figcraft/crates/format/src/lib.rs:1155`
- Autosave and branch recovery copies need identical dependency checks. `plugins-figcraft/crates/engine/src/cmd/file/version.rs:15` `plugins-figcraft/crates/engine/src/sharing/branches.rs:200`
- XL · collaboration. Emit host diffs for merge. Do not require peers to execute a provider. `plugins-figcraft/crates/engine/src/sharing/live.rs:71` `plugins-figcraft/crates/collab/src/lib.rs:29` `plugins-figcraft/crates/collab/src/lib.rs:34`
- L · widget. Bind hover and callbacks to actual document nodes. `plugins-figcraft/crates/engine/src/extensions/widgets.rs:61` `plugins-figcraft/crates/engine/src/extensions/widgets.rs:234`
- L · auto layout. Invalidate page, nested frame and grid after edits. `plugins-figcraft/crates/layout/src/lib.rs:149` `plugins-figcraft/crates/layout/src/lib.rs:674` `plugins-figcraft/crates/layout/src/lib.rs:1123`
- CPU render_view and render_part produce premultiplied RGBA. `plugins-figcraft/crates/render/src/lib.rs:3` `plugins-figcraft/crates/render/src/lib.rs:143` `plugins-figcraft/crates/render/src/lib.rs:170`
- Parallel columns and a band pool require deterministic partitioning. `plugins-figcraft/crates/render/src/lib.rs:209` `plugins-figcraft/crates/render/src/lib.rs:245` `plugins-figcraft/crates/render/src/lib.rs:261`
- Shared image keys include color profile. Recheck access before cache reuse. `plugins-figcraft/crates/render/src/images.rs:32` `plugins-figcraft/crates/render/src/images.rs:776`
- L · material effect. ShapeKey includes transform, margin and radius. Test browser cache limits. `plugins-figcraft/crates/render/src/glass.rs:584` `plugins-figcraft/crates/render/src/glass.rs:592`
- Replace API 14, figcraft_run and its 256 KiB manifest admission. `plugins-figcraft/crates/plugin/src/manifest.rs:11` `plugins-figcraft/crates/plugin/src/manifest.rs:13` `plugins-figcraft/crates/plugin/src/sandbox.rs:51`
- Imported calls share a sandbox. Defaults include one billion fuel and 64 MiB memory. `plugins-figcraft/crates/plugin/src/sandbox.rs:55` `plugins-figcraft/crates/plugin/src/sandbox.rs:100` `plugins-figcraft/crates/plugin/src/sandbox.rs:102`
- M · command provider. Preserve refusal checks around run and call_plugin. `plugins-figcraft/crates/engine/src/extensions/plugins.rs:168` `plugins-figcraft/crates/engine/src/extensions/plugins.rs:846` `plugins-figcraft/crates/engine/src/extensions/plugins.rs:886`
- Keep bounded settings and timed widget work scoped to provider generation. `plugins-figcraft/crates/engine/src/extensions/plugins.rs:23` `plugins-figcraft/crates/engine/src/extensions/plugins.rs:72`

- M · discovery. The install directory is Plugins under the configuration directory. `plugins-figcraft/apps/figcraft/src/main.rs:516`
- L · keyframes. Bind AnimProperty to a typed track and millisecond clock. `plugins-figcraft/crates/doc/src/anim/motion/track.rs:10` `plugins-figcraft/crates/doc/src/anim/motion/track.rs:95` `plugins-figcraft/crates/doc/src/anim/motion/value.rs:22`
- Flattened NodeKind encodes a typed variant. Do not infer arbitrary key retention from flatten alone. `plugins-figcraft/crates/doc/src/node.rs:498`

- Browser binds unavailable stubs. Existing desktop plugin support cannot establish browser parity. `plugins-figcraft/crates/plugin/src/sandbox.rs:689` `plugins-figcraft/crates/plugin/src/sandbox.rs:699` `plugins-figcraft/crates/plugin/src/sandbox.rs:721`
- M · clipboard and design bytes. Check SVG and PNG copying separately. `plugins-figcraft/crates/engine/src/cmd/file/export.rs:7` `plugins-figcraft/crates/engine/src/cmd/file/export.rs:13` `plugins-figcraft/crates/engine/src/cmd/file/export.rs:91`
- L · foreign document writers. Cover FIG, Jam and Penpot reports. `plugins-figcraft/crates/engine/src/cmd/file/export.rs:149` `plugins-figcraft/crates/engine/src/cmd/file/export.rs:163` `plugins-figcraft/crates/engine/src/cmd/file/export.rs:184`

- grouped restores documents on failure or panic. Bind edits to this outer checkpoint. `plugins-figcraft/crates/engine/src/session/undo.rs:349` `plugins-figcraft/crates/engine/src/session/undo.rs:362` `plugins-figcraft/crates/engine/src/session/undo.rs:372`
- M · importer. Cover byte, path and recovered payloads. `plugins-figcraft/crates/engine/src/cmd/file/load.rs:13` `plugins-figcraft/crates/engine/src/cmd/file/load.rs:71` `plugins-figcraft/crates/engine/src/cmd/file/load.rs:77`
- L · procedural shader. Track pointer and time inputs in shader replay and invalidation. `plugins-figcraft/crates/render/src/shader.rs:22` `plugins-figcraft/crates/render/src/shader.rs:95` `plugins-figcraft/crates/render/src/shader.rs:180`

### Output and authoring

- L · format writer. export_file excludes hidden fills. Prototype encoding can show them. `plugins-figcraft/crates/engine/src/cmd/file.rs:393` `plugins-figcraft/crates/engine/src/cmd/file.rs:399`
- SVG and RGB PDF convert to sRGB. Preserve separate CMYK intent. `plugins-figcraft/crates/engine/src/cmd/file.rs:413` `plugins-figcraft/crates/engine/src/cmd/file.rs:424`
- L · animation. Include video and SMIL. Prove key sampling separately. `plugins-figcraft/crates/engine/src/cmd/animation/video.rs:41` `plugins-figcraft/crates/engine/src/cmd/animation/smil.rs:47`
- M · developer handoff. Include assets and generated output. `plugins-figcraft/crates/engine/src/dev/asset_handoff.rs:185` `plugins-figcraft/crates/engine/src/dev/uno_export.rs:126`
- M · token export. Check variable identity and selection scope. `plugins-figcraft/crates/engine/src/cmd/variables_io.rs:35`
- M · form and file response. Bind save_file to the initiating generation. `plugins-figcraft/crates/ui-egui/src/dialogs/plugins_ui.rs:122` `plugins-figcraft/crates/ui-egui/src/dialogs/plugins_ui.rs:136`
- L · panel. Extend docked tabs without inheriting old plugin callbacks. `plugins-figcraft/crates/ui-egui/src/dialogs/plugins_ui.rs:339` `plugins-figcraft/crates/ui-egui/src/dialogs/plugins_ui.rs:380`
- M · replace Inspect. Keep section navigation and asset projection alive. `plugins-figcraft/crates/ui-egui/src/panels/right/inspect.rs:9` `plugins-figcraft/crates/ui-egui/src/panels/right/inspect.rs:218`
- S · menu and palette. Merge palette actions with main menu discovery. `plugins-figcraft/crates/ui-egui/src/menus.rs:474` `plugins-figcraft/crates/ui-egui/src/menus/palette.rs:37` `plugins-figcraft/crates/ui-egui/src/menus/palette.rs:207`
- M · context menu. Keep focused response and accessibility routes aligned. `plugins-figcraft/crates/ui-egui/src/a11y.rs:523` `plugins-figcraft/crates/ui-egui/src/a11y.rs:235`
- L · tool. Extend ToolId and main_toolbar together. `plugins-figcraft/crates/engine/src/canvas/tools.rs:43` `plugins-figcraft/crates/ui-egui/src/toolbar.rs:302`
- M · overlay. Project selection_geometry after layout. `plugins-figcraft/crates/ui-egui/src/canvas/overlays.rs:15` `plugins-figcraft/crates/ui-egui/src/canvas/overlays.rs:442`
- M · keys. Check applicability after lookup. `plugins-figcraft/crates/ui-egui/src/shortcuts.rs:58` `plugins-figcraft/crates/ui-egui/src/shortcuts.rs:69`
- S · themed dialog. Respect fonts and the joining modal. `plugins-figcraft/crates/ui-egui/src/app.rs:124` `plugins-figcraft/crates/ui-egui/src/live.rs:1029`

## AniCraft · `3466648aa806`

### Host and command spine

- App and engine use `anicraft` at `plugins-anicraft/Cargo.toml:107`, `anicraft-engine` at `plugins-anicraft/crates/engine/Cargo.toml:2`.
- Model uses `anicraft-doc` at `plugins-anicraft/crates/doc/Cargo.toml:2`.
- Evaluation and UI use `anicraft-render` at `plugins-anicraft/crates/render/Cargo.toml:2`.
- Desktop entry in `anicraft`. `plugins-anicraft/src/main.rs:293`
- Craft UI 0.1.0 from craft-libs `75cec4842c5d`. `plugins-anicraft/Cargo.toml:62` `plugins-anicraft/Cargo.lock:2007`
- egui 0.37.0 at `861d60a65c50`. Locked wgpu 30.0.1. `plugins-anicraft/Cargo.toml:222` `plugins-anicraft/Cargo.lock:2646` `plugins-anicraft/Cargo.lock:7667`
- 435 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-anicraft/crates/engine/src/lib.rs:147`
- Root app contains the web boot and egui shell. WebRunner shares this source tree. `plugins-anicraft/src/web.rs:62` `plugins-anicraft/src/web.rs:92`
- M · command. commands builds the vector. find_command returns a spec by value. Preserve mutates. `plugins-anicraft/crates/engine/src/lib.rs:168` `plugins-anicraft/crates/engine/src/lib.rs:243`
- Session::execute takes borrowed JSON. Include the live control port and CLI MCP. `plugins-anicraft/crates/engine/src/lib.rs:810` `plugins-anicraft/src/main.rs:269` `plugins-anicraft/crates/cli/src/lib.rs:507`
- History swaps Snapshots. Bind selection to the current timeline. `plugins-anicraft/crates/engine/src/lib.rs:429` `plugins-anicraft/crates/engine/src/history.rs:130` `plugins-anicraft/crates/engine/src/history.rs:168`
- Mutating dispatch snapshots before running and restores on failure. Inspect cut state too. `plugins-anicraft/crates/engine/src/lib.rs:850` `plugins-anicraft/crates/engine/src/lib.rs:863` `plugins-anicraft/crates/engine/src/lib.rs:910`
- L · grouped gesture. Respect group eligibility, preview rollback and gesture restoration. `plugins-anicraft/crates/engine/src/lib.rs:967` `plugins-anicraft/crates/engine/src/lib.rs:1092` `plugins-anicraft/crates/engine/src/lib.rs:1107`

### Data and evaluation

- Document contains Timeline and Layer structures. Do not equate frame position with identity. `plugins-anicraft/crates/doc/src/lib.rs:2009` `plugins-anicraft/crates/doc/src/lib.rs:1679` `plugins-anicraft/crates/doc/src/lib.rs:1382`
- Use typed SymbolId, ElementId and LayerId for durable references. `plugins-anicraft/crates/doc/src/lib.rs:580` `plugins-anicraft/crates/doc/src/lib.rs:584` `plugins-anicraft/crates/doc/src/lib.rs:588`
- .anicraft chooses a representable version up to 6. Shared baseline is 3. `plugins-anicraft/crates/engine/src/format.rs:13` `plugins-anicraft/crates/engine/src/format.rs:22` `plugins-anicraft/crates/engine/src/format.rs:27`
- Typed JSON with shared paths rejects newer versions. Unknown field retention remains at risk. `plugins-anicraft/crates/engine/src/format.rs:293` `plugins-anicraft/crates/engine/src/format.rs:302` `plugins-anicraft/crates/engine/src/format.rs:308`
- DocSaver writes recovery copies. Cover rescan and restore. `plugins-anicraft/src/autosave.rs:30` `plugins-anicraft/src/autosave.rs:140` `plugins-anicraft/src/autosave.rs:184`
- L · pose or tween. Evaluate a keyframe exposure and the symbol instance start separately. `plugins-anicraft/crates/doc/src/lib.rs:1298` `plugins-anicraft/crates/doc/src/eval.rs:335` `plugins-anicraft/crates/doc/src/eval.rs:859`
- Bound recursion and element work before emitting DisplayList. `plugins-anicraft/crates/doc/src/eval.rs:14` `plugins-anicraft/crates/doc/src/eval.rs:27` `plugins-anicraft/crates/doc/src/eval.rs:132`
- L · frame renderer. Include cut and ordinary stage paths. `plugins-anicraft/crates/render/src/lib.rs:139` `plugins-anicraft/crates/render/src/lib.rs:145` `plugins-anicraft/crates/render/src/lib.rs:151`
- CPU uses Rayon and float premultiplied RGBA. Straight RGBA8 is a distinct output. `plugins-anicraft/crates/render/src/lib.rs:22` `plugins-anicraft/crates/render/src/lib.rs:39` `plugins-anicraft/crates/render/src/lib.rs:61`
- XL · native raster. Cached GPU frames require explicit release on device loss. `plugins-anicraft/crates/gpu/src/lib.rs:61` `plugins-anicraft/crates/gpu/src/lib.rs:69` `plugins-anicraft/crates/engine/src/render_service.rs:14`
- Background FrameJob cache uses scene and view identity with byte limits. `plugins-anicraft/crates/engine/src/render_service.rs:46` `plugins-anicraft/crates/engine/src/render_service.rs:381` `plugins-anicraft/crates/engine/src/render_service.rs:516`
- Replace command, frame script, exporter and ease entries. 64 KiB manifest and 32 parameters. `plugins-anicraft/crates/plugins/src/manifest.rs:9` `plugins-anicraft/crates/plugins/src/manifest.rs:17` `plugins-anicraft/crates/plugins/src/manifest.rs:84`
- Wasm ABI 1 imports anicraft calls. Default memory 256 MiB and fuel one billion. `plugins-anicraft/crates/plugins/src/runtime.rs:16` `plugins-anicraft/crates/plugins/src/runtime.rs:18` `plugins-anicraft/crates/plugins/src/runtime.rs:104`
- L · playback script. Frame and exporter budgets differ. Keep playback actions outside document edits. `plugins-anicraft/crates/plugins/src/runtime.rs:78` `plugins-anicraft/crates/plugins/src/runtime.rs:95`
- M · local discovery. Registry accepts a configurable folder. Reconcile changes per session. `plugins-anicraft/crates/plugins/src/registry.rs:53` `plugins-anicraft/crates/plugins/src/registry.rs:62`
- M · authoring action. Replace plugin_may_call and scope elements_view to the intended exposure. `plugins-anicraft/crates/engine/src/cmds_plugin.rs:33` `plugins-anicraft/crates/engine/src/cmds_plugin.rs:85` `plugins-anicraft/crates/engine/src/cmds_plugin.rs:135`
- M · easing function. Preserve sampled curve endpoint and value checks. `plugins-anicraft/crates/plugins/src/manifest.rs:64` `plugins-anicraft/crates/plugins/src/runtime.rs:28`
- M · saved macro. Validate steps and command admission again at replay. `plugins-anicraft/crates/engine/src/cmds_macro.rs:29` `plugins-anicraft/crates/engine/src/cmds_macro.rs:56`
- S · filter preset. Preserve library and chain limits. `plugins-anicraft/crates/engine/src/filter_library.rs:21` `plugins-anicraft/crates/engine/src/filter_library.rs:34`

- M · package intake. Replace config/plugins file installation and removal together. `plugins-anicraft/src/platform.rs:736` `plugins-anicraft/crates/plugins/src/registry.rs:134` `plugins-anicraft/crates/plugins/src/registry.rs:167`
- L · player action. Revalidate permitted timeline effects independently from authoring commands. `plugins-anicraft/crates/engine/src/player.rs:5`

- L · filter kind. Extend construction and sanitization before exposing a new preset. `plugins-anicraft/crates/doc/src/filter.rs:149` `plugins-anicraft/crates/doc/src/filter.rs:297` `plugins-anicraft/crates/doc/src/filter.rs:322`

### Output and authoring

- M · importer. Distinguish opening a file and placing content on stage. `plugins-anicraft/crates/engine/src/cmds_file.rs:242` `plugins-anicraft/crates/engine/src/cmds_file.rs:326` `plugins-anicraft/crates/engine/src/cmds_file.rs:408`
- L · still writer. PNG, SVG and sprite-sheet geometry must match. `plugins-anicraft/crates/engine/src/cmds_file.rs:384` `plugins-anicraft/crates/engine/src/cmds_file.rs:740` `plugins-anicraft/crates/engine/src/cmds_file.rs:755`
- XL · video and sequences. Include raster and SVG sequence routes. `plugins-anicraft/crates/engine/src/cmds_file.rs:856` `plugins-anicraft/crates/engine/src/cmds_file.rs:971` `plugins-anicraft/crates/engine/src/cmds_file.rs:1006`
- L · Lottie, HTML and GIF. Reject unsupported script semantics explicitly. `plugins-anicraft/crates/engine/src/cmds_file.rs:1052` `plugins-anicraft/crates/engine/src/cmds_file.rs:1074` `plugins-anicraft/crates/engine/src/cmds_file.rs:1116`
- L · publisher. Mirror publish planning and FrameHost delivery for external exporters. `plugins-anicraft/crates/engine/src/publish.rs:176` `plugins-anicraft/crates/engine/src/plugin_export.rs:95` `plugins-anicraft/crates/engine/src/plugin_export.rs:155`
- M · added panel. Update Panel::ALL and show_panel. `plugins-anicraft/src/dock.rs:19` `plugins-anicraft/src/dock.rs:41` `plugins-anicraft/src/dock_ui.rs:205`
- L · replacement. Keep panel_menu while switching panel_body. `plugins-anicraft/src/dock_ui.rs:865` `plugins-anicraft/src/dock_ui.rs:947`
- S · menu, palette and tab context action. Recheck target tab. `plugins-anicraft/src/menus.rs:12` `plugins-anicraft/src/dialogs.rs:292` `plugins-anicraft/src/tabs.rs:897`
- L · tool. Extend Tool and tool_items. Support key and pointer entry. `plugins-anicraft/src/app.rs:14` `plugins-anicraft/src/panels.rs:79` `plugins-anicraft/src/panels.rs:106`
- M · inspector. Reconcile object and tool properties. `plugins-anicraft/src/panels.rs:840` `plugins-anicraft/src/panels.rs:3458`
- M · overlay. Use draw_overlay for host-owned geometry. `plugins-anicraft/src/lasso.rs:220`
- M · keys. Preserve macro identity and surface focus. `plugins-anicraft/src/keymap.rs:120` `plugins-anicraft/src/keymap.rs:162` `plugins-anicraft/src/app.rs:4785`
- S · parameter dialog. Route controls through theme and modal checks. `plugins-anicraft/src/app.rs:849` `plugins-anicraft/src/app.rs:3780` `plugins-anicraft/src/plugins_ui.rs:156`

## LightCraft · `97d2fe48064c`

### Host and command spine

- App and engine use `lightcraft` at `plugins-lightcraft/apps/lightcraft/Cargo.toml:2`, `lightcraft-engine` at `plugins-lightcraft/crates/engine/Cargo.toml:2`.
- Model uses `lightcraft-catalog` at `plugins-lightcraft/crates/catalog/Cargo.toml:2`.
- Evaluation and UI use `lightcraft-pipeline` at `plugins-lightcraft/crates/pipeline/Cargo.toml:2`, `lightcraft-ui-egui` at `plugins-lightcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `lightcraft`. `plugins-lightcraft/apps/lightcraft/src/main.rs:494`
- Craft UI 0.1.0 from craft-libs `cbb530cb7ab9`. `plugins-lightcraft/Cargo.toml:16` `plugins-lightcraft/Cargo.lock:2405`
- egui 0.37.0 at `07c20531f897`. Locked wgpu 30.0.1. `plugins-lightcraft/Cargo.toml:225` `plugins-lightcraft/Cargo.lock:3247` `plugins-lightcraft/Cargo.lock:10582`
- 433 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-lightcraft/crates/engine/src/cmd.rs:61`
- Web boot accepts font bytes and has its own worker startup. `plugins-lightcraft/apps/lightcraft-web/src/web.rs:998` `plugins-lightcraft/apps/lightcraft-web/src/workers.rs:240`
- M · command. Extend command_specs and find_command. Preserve explicit_targets. `plugins-lightcraft/crates/engine/src/cmd.rs:158` `plugins-lightcraft/crates/engine/src/cmd.rs:208`
- Session::execute runs with journal policy. Control and CLI MCP need the same target checks. `plugins-lightcraft/crates/engine/src/lib.rs:721` `plugins-lightcraft/crates/engine/src/lib.rs:738` `plugins-lightcraft/crates/ui-egui/src/app/control.rs:9` `plugins-lightcraft/apps/lightcraft-cli/src/main.rs:27`
- Selection feeds catalog operations. Commit a concrete target list. `plugins-lightcraft/crates/engine/src/lib.rs:307` `plugins-lightcraft/crates/engine/src/lib.rs:847`
- M · history. merge_undo and undo_step cover related operations. `plugins-lightcraft/crates/engine/src/lib.rs:1031` `plugins-lightcraft/crates/engine/src/lib.rs:1197`
- M · interactive adjustment. End or cancel the captured interaction. `plugins-lightcraft/crates/engine/src/lib.rs:1621` `plugins-lightcraft/crates/engine/src/lib.rs:1650` `plugins-lightcraft/crates/engine/src/lib.rs:1677`
- File moves can leave residual changes after failed rollback. Exclude irreversible work from atomic drafts. `plugins-lightcraft/crates/engine/src/lib.rs:845` `plugins-lightcraft/crates/engine/src/lib.rs:1368`

### Data and evaluation

- Catalog uses PhotoId, AlbumId and StackId. Scope IDs to a catalog. `plugins-lightcraft/crates/catalog/src/lib.rs:290` `plugins-lightcraft/crates/catalog/src/model.rs:10` `plugins-lightcraft/crates/catalog/src/model.rs:337`
- Version and HistoryStep differ from session undo. Preserve both. `plugins-lightcraft/crates/catalog/src/model.rs:320` `plugins-lightcraft/crates/catalog/src/model.rs:330`
- M · smart collection. Bind Filter and Sort to a revisioned result. `plugins-lightcraft/crates/catalog/src/query.rs:21` `plugins-lightcraft/crates/catalog/src/query.rs:108`
- File-backed journal v17 opens with a Catalog and LoadReport. `plugins-lightcraft/crates/catalog/src/store.rs:155` `plugins-lightcraft/crates/catalog/src/journal.rs:127` `plugins-lightcraft/crates/catalog/src/journal.rs:654`
- L · metadata edits. Use typed Op application and log append. Unknown JSON keys risk loss. `plugins-lightcraft/crates/catalog/src/lib.rs:865` `plugins-lightcraft/crates/catalog/src/lib.rs:1581` `plugins-lightcraft/crates/catalog/src/journal.rs:1021`
- Snapshot and background checkpoint paths must retain plugin data across log compaction. `plugins-lightcraft/crates/catalog/src/journal.rs:1071` `plugins-lightcraft/crates/catalog/src/journal.rs:1126`
- M · develop recipe. Resolve develop_of and commit develop_op. Animation semantics unverified. `plugins-lightcraft/crates/engine/src/lib.rs:1407` `plugins-lightcraft/crates/engine/src/lib.rs:1560`
- CPU render and render_cached map scene-linear Rec.2020 to display output, normally sRGB. `plugins-lightcraft/crates/pipeline/src/lib.rs:3` `plugins-lightcraft/crates/pipeline/src/lib.rs:810` `plugins-lightcraft/crates/pipeline/src/lib.rs:816`
- L · develop stage. Geometry precedes local adjustments. Tone order depends on process version. `plugins-lightcraft/crates/pipeline/src/lib.rs:8` `plugins-lightcraft/crates/pipeline/src/lib.rs:15`
- Normalize spatial inputs by long edge. StageCache must track plugin inputs. `plugins-lightcraft/crates/pipeline/src/lib.rs:17` `plugins-lightcraft/crates/pipeline/src/lib.rs:22`
- XL · GPU stage. Isolate cached planes and global backend state. `plugins-lightcraft/crates/gpu/src/render.rs:23` `plugins-lightcraft/crates/gpu/src/render.rs:32` `plugins-lightcraft/crates/gpu/src/lib.rs:63`
- L · persistent preview. Extend memory and disk cache identities with package and settings. `plugins-lightcraft/crates/preview/src/lib.rs:46` `plugins-lightcraft/crates/preview/src/lib.rs:80` `plugins-lightcraft/crates/preview/src/hash.rs:11`
- Keep cache-only RenderJob requests separate from source-authorized final work. `plugins-lightcraft/crates/engine/src/media/render.rs:9` `plugins-lightcraft/crates/engine/src/media/render.rs:65` `plugins-lightcraft/crates/engine/src/media/render.rs:108`
- S · user preset. Reuse preset lookup and host setting validation. `plugins-lightcraft/crates/engine/src/cmd/develop.rs:295`

- L · single and batch export. Share preflight before prepare_export. `plugins-lightcraft/crates/engine/src/export/prepare.rs:34` `plugins-lightcraft/crates/engine/src/export/prepare.rs:163` `plugins-lightcraft/crates/engine/src/export/prepare.rs:513`
- Cover JPEG, PNG, TIFF, flat PSD, WebP, AVIF and JPEG XL. HDR JPEG XL uses Rec.2020 PQ. `plugins-lightcraft/crates/engine/src/export/options.rs:7` `plugins-lightcraft/crates/engine/src/export/options.rs:15`
- L · original, raw DNG and rendered DNG. Check sidecar and embedded edit handling separately. `plugins-lightcraft/crates/engine/src/export/options.rs:16` `plugins-lightcraft/crates/engine/src/export/options.rs:20`
- M · post-export action. Authorize after_export independently from file delivery. `plugins-lightcraft/crates/engine/src/export/prepare.rs:493`

- UndoEntry explicitly models residual sidecar work. Report partial failure without claiming all files moved back. `plugins-lightcraft/crates/engine/src/lib.rs:177` `plugins-lightcraft/crates/engine/src/lib.rs:187`
- L · import provider. Bind import_params to the intended catalog through import_batch_done. `plugins-lightcraft/crates/engine/src/cmd/library/import.rs:28` `plugins-lightcraft/crates/engine/src/cmd/library/import.rs:115`
- M · profile reader. Preserve distinct LUT and camera profile semantics. `plugins-lightcraft/crates/engine/src/cmd/lut_profiles.rs:127` `plugins-lightcraft/crates/engine/src/cmd/dcp_profiles.rs:98`
- M · develop libraries. Keep presets, curve recipes and mask effects distinct. `plugins-lightcraft/crates/engine/src/cmd/preset_files.rs:15` `plugins-lightcraft/crates/engine/src/cmd/curves.rs:316` `plugins-lightcraft/crates/engine/src/cmd/mask_effect_files.rs:462`

### Output and authoring

- M · delivery preset. Merge all_export_presets and explicit option resolution. `plugins-lightcraft/crates/engine/src/cmd/export.rs:13` `plugins-lightcraft/crates/engine/src/cmd/export.rs:50`
- L · export format. Distinguish rendered delivery from other formats. `plugins-lightcraft/crates/engine/src/export/options.rs:5` `plugins-lightcraft/crates/engine/src/export/options.rs:56`
- L · batch sink. Bound export_parallelism and honor gated cancellation. `plugins-lightcraft/crates/engine/src/export/batch.rs:22` `plugins-lightcraft/crates/engine/src/export/batch.rs:38` `plugins-lightcraft/crates/engine/src/export/batch.rs:108`
- L · image writer. Include metadata encoding and size-limited JPEG. `plugins-lightcraft/crates/engine/src/export/encoding.rs:127` `plugins-lightcraft/crates/engine/src/export/encoding.rs:132` `plugins-lightcraft/crates/engine/src/export/encoding.rs:167`
- M · print and template output. Preserve PDF geometry independently. `plugins-lightcraft/crates/engine/src/cmd/print.rs:238` `plugins-lightcraft/crates/engine/src/cmd/print.rs:477`
- L · slideshow. Cover PDF, JPEG, video and template writes. `plugins-lightcraft/crates/engine/src/slideshow_export.rs:55` `plugins-lightcraft/crates/engine/src/cmd/slideshow.rs:288`
- M · add or replace panel. Extend Panel and Workspace. Keep body activation and layout persistence. `plugins-lightcraft/crates/ui-egui/src/docking.rs:21` `plugins-lightcraft/crates/ui-egui/src/docking.rs:105` `plugins-lightcraft/crates/ui-egui/src/docking.rs:673`
- S · menu action. Merge UI_COMMANDS and menu_entries before menu_bar. `plugins-lightcraft/crates/ui-egui/src/menus.rs:100` `plugins-lightcraft/crates/ui-egui/src/menus/ui_commands.rs:61` `plugins-lightcraft/crates/ui-egui/src/menus/menubar.rs:1114`
- S · context action. Bind the clicked filter value. `plugins-lightcraft/crates/ui-egui/src/widgets.rs:160` `plugins-lightcraft/crates/ui-egui/src/panels/filterbar.rs:146`
- L · tool. Coordinate ToolOverlay and map toolbar state. `plugins-lightcraft/crates/ui-egui/src/state/view.rs:106` `plugins-lightcraft/crates/ui-egui/src/panels/map.rs:1315`
- M · inspector. Keep quick_develop aligned with the current target count. `plugins-lightcraft/crates/ui-egui/src/panels/right.rs:38` `plugins-lightcraft/crates/ui-egui/src/panels/edit/sliders.rs:333`
- M · thumbnail overlay. Request bounded summaries for visible photos. `plugins-lightcraft/crates/ui-egui/src/thumb.rs:438`
- M · shortcut. Honor bindable commands, conflicts and dialog focus. `plugins-lightcraft/crates/ui-egui/src/shortcuts.rs:30` `plugins-lightcraft/crates/ui-egui/src/shortcuts.rs:92` `plugins-lightcraft/crates/ui-egui/src/dialogs.rs:1892`
- S · themed export form. Consume current Tokens and host dialog state. `plugins-lightcraft/crates/ui-egui/src/theme.rs:38` `plugins-lightcraft/crates/ui-egui/src/dialogs.rs:12`

## MaterialCraft · `66008fcf601f`

### Host and command spine

- App and engine use `materialcraft` at `plugins-materialcraft/apps/materialcraft/Cargo.toml:2`, `materialcraft-engine` at `plugins-materialcraft/crates/engine/Cargo.toml:2`.
- Model uses `materialcraft-core` at `plugins-materialcraft/crates/core/Cargo.toml:2`.
- Evaluation and UI use `materialcraft-render` at `plugins-materialcraft/crates/render/Cargo.toml:2`, `materialcraft-eval` at `plugins-materialcraft/crates/eval/Cargo.toml:2`, `materialcraft-ui-egui` at `plugins-materialcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `materialcraft`. `plugins-materialcraft/apps/materialcraft/src/main.rs:261`
- Craft UI 0.1.0 from craft-libs `038a272f9c08`. `plugins-materialcraft/Cargo.toml:105` `plugins-materialcraft/Cargo.lock:1595`
- egui 0.37.0 at `079906a4e03f`. Locked wgpu 30.0.1. `plugins-materialcraft/Cargo.toml:171` `plugins-materialcraft/Cargo.lock:2243` `plugins-materialcraft/Cargo.lock:7281`
- 137 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-materialcraft/crates/engine/src/commands.rs:12`
- Browser WebRunner starts the editor. Verify long cooks in browser separately. `plugins-materialcraft/apps/materialcraft-web/src/web.rs:18` `plugins-materialcraft/apps/materialcraft-web/src/web.rs:58`
- M · command. command_specs builds once. Mirror execute checks for JSON parameters. `plugins-materialcraft/crates/engine/src/commands.rs:50` `plugins-materialcraft/crates/engine/src/commands.rs:107`
- Keep poll and channel_pass origin-aware alongside CLI MCP. `plugins-materialcraft/crates/ui-egui/src/control.rs:75` `plugins-materialcraft/crates/ui-egui/src/control.rs:115` `plugins-materialcraft/apps/materialcraft-cli/src/main.rs:392`
- Selection uses NodeIds. Freeze snapshot scope before applying changes. `plugins-materialcraft/crates/engine/src/session.rs:70` `plugins-materialcraft/crates/engine/src/session.rs:266`
- M · gesture. edit_merged joins updates until finish_edit. `plugins-materialcraft/crates/engine/src/session.rs:282` `plugins-materialcraft/crates/engine/src/session.rs:289` `plugins-materialcraft/crates/engine/src/session.rs:294`
- group and edit_inner restore snapshots on error. `plugins-materialcraft/crates/engine/src/session.rs:318` `plugins-materialcraft/crates/engine/src/session.rs:324` `plugins-materialcraft/crates/engine/src/session.rs:364`
- Keep publication after group success. Distinguish cancel_edit from undo. `plugins-materialcraft/crates/engine/src/session.rs:393` `plugins-materialcraft/crates/engine/src/session.rs:412` `plugins-materialcraft/crates/engine/src/session.rs:431`

### Data and evaluation

- Package contains graphs. Graph wraps shared data. NodeId is a u64. Bind to its graph. `plugins-materialcraft/crates/core/src/package.rs:8` `plugins-materialcraft/crates/core/src/graph.rs:16` `plugins-materialcraft/crates/core/src/node.rs:10` `plugins-materialcraft/crates/core/src/node_id.rs:4`
- .mcraft packages package.sbs plus resources in ZIP. Also inspect loose SBS. `plugins-materialcraft/crates/formats/src/project.rs:1` `plugins-materialcraft/crates/formats/src/project.rs:13` `plugins-materialcraft/crates/formats/src/project.rs:83`
- Guard archive counts, per-entry limits and aggregate expansion. `plugins-materialcraft/crates/formats/src/project.rs:16` `plugins-materialcraft/crates/formats/src/project.rs:21`
- Writer chooses XML grammar 1.1.0.202401 by default. Imported versions can override it. `plugins-materialcraft/crates/formats/src/sbs/write.rs:10` `plugins-materialcraft/crates/formats/src/sbs/write.rs:19`
- L · resource format. Check references and loose and ZIP writers. Unknown XML preservation unverified. `plugins-materialcraft/crates/formats/src/project.rs:31` `plugins-materialcraft/crates/formats/src/project.rs:164` `plugins-materialcraft/crates/formats/src/project/project_files.rs:145`
- Keep autosave tick and recovery footer detection compatible. `plugins-materialcraft/crates/ui-egui/src/autosave.rs:43` `plugins-materialcraft/crates/ui-egui/src/autosave_versions.rs:58`
- L · procedural node. Static NodeDefinition and Cook require owned descriptors for reload. `plugins-materialcraft/crates/nodes/src/catalog.rs:5` `plugins-materialcraft/crates/nodes/src/node_definition.rs:5` `plugins-materialcraft/crates/nodes/src/lib.rs:43`
- M · generator. Preserve port order, bypass input, parameter types and graph sizing. `plugins-materialcraft/crates/nodes/src/node_definition.rs:11` `plugins-materialcraft/crates/nodes/src/node_definition.rs:17`
- Synchronous cook and sliced async cook share digest-sensitive work. `plugins-materialcraft/crates/eval/src/graph_calls.rs:118` `plugins-materialcraft/crates/eval/src/graph_calls.rs:123` `plugins-materialcraft/crates/eval/src/graph_calls.rs:127`
- L · graph compiler. Resolve dependencies and required nodes before execution. `plugins-materialcraft/crates/eval/src/prepared_graph.rs:17` `plugins-materialcraft/crates/eval/src/prepared_graph.rs:39` `plugins-materialcraft/crates/eval/src/prepared_graph.rs:44`
- L · nested graph. Preserve cook_node and instance boundaries. Reject cycles. `plugins-materialcraft/crates/eval/src/node_execution.rs:42` `plugins-materialcraft/crates/eval/src/graph_instance.rs:44`
- M · computed parameter. Delegate expression evaluation to a bounded function. `plugins-materialcraft/crates/eval/src/parameter_function.rs:21`
- Image keys use shape, allocation identity, sampling and value bits. Never persist pointer identity. `plugins-materialcraft/crates/eval/src/cache_key.rs:12` `plugins-materialcraft/crates/eval/src/cache_key.rs:30`
- XL · GPU kernel. Track submissions and CPU parity alongside compute and blur execution. `plugins-materialcraft/crates/eval/src/gpu_work.rs:16` `plugins-materialcraft/crates/render/src/lib.rs:26` `plugins-materialcraft/crates/render/src/lib.rs:29`
- L · preview shader. Bind Maps to Scene. Pixel transfer and color space require separate qualification. `plugins-materialcraft/crates/render/src/preview.rs:27` `plugins-materialcraft/crates/render/src/preview.rs:65`
- Replace the unsupported manager UI. It supplies no executable ABI. `plugins-materialcraft/crates/ui-egui/src/plugin_manager.rs:11` `plugins-materialcraft/crates/ui-egui/src/plugin_manager.rs:19`

- Reserve worker capacity before run. Independent graphs can contend for the same device. `plugins-materialcraft/crates/eval/src/branch_schedule.rs:16` `plugins-materialcraft/crates/eval/src/branch_schedule.rs:110`
- M · linked graph import. Scope the linked package reader and revalidate emitted references. `plugins-materialcraft/crates/formats/src/sbs/read.rs:7` `plugins-materialcraft/crates/formats/src/sbs/write.rs:19`

- CookResult returns craft_texture images. Keep float planes and sampling policy explicit at guest boundaries. `plugins-materialcraft/crates/nodes/src/lib.rs:42` `plugins-materialcraft/crates/eval/src/cache_key.rs:12`

- DocumentHistory keeps gesture snapshots and a merge key. Individual edits still require rollback. `plugins-materialcraft/crates/engine/src/document_history.rs:6` `plugins-materialcraft/crates/engine/src/document_history.rs:13`
- Recovery uses a lock file and workspace and document identity. Keep copied packages distinct. `plugins-materialcraft/crates/ui-egui/src/autosave_versions.rs:15` `plugins-materialcraft/crates/ui-egui/src/autosave_versions.rs:18`

### Output and authoring

- L · map export. Carry pinned dependencies into the Send export_snapshot and output jobs. `plugins-materialcraft/crates/engine/src/session.rs:500` `plugins-materialcraft/crates/engine/src/file_cmds.rs:453` `plugins-materialcraft/crates/engine/src/file_cmds.rs:499`
- L · publish and bake. Apply check_publish to collected and streaming outputs. `plugins-materialcraft/crates/engine/src/material_bake.rs:66` `plugins-materialcraft/crates/engine/src/material_bake.rs:92` `plugins-materialcraft/crates/engine/src/material_bake.rs:102`
- L · viewport export. save_render and encode_render are separate sinks. `plugins-materialcraft/crates/engine/src/display_cmds.rs:83` `plugins-materialcraft/crates/engine/src/display_cmds.rs:114`
- M · asset import. Qualify material, mesh and SVG paths independently. `plugins-materialcraft/crates/formats/src/lib.rs:4` `plugins-materialcraft/crates/formats/src/lib.rs:5` `plugins-materialcraft/crates/formats/src/lib.rs:8`
- M · add panel. Update closed Panel list and Workspace. `plugins-materialcraft/crates/ui-egui/src/docking.rs:29` `plugins-materialcraft/crates/ui-egui/src/docking.rs:57` `plugins-materialcraft/crates/ui-egui/src/docking.rs:85`
- L · replace panel. Preserve workspace validation while substituting body. `plugins-materialcraft/crates/ui-egui/src/docking.rs:121` `plugins-materialcraft/crates/ui-egui/src/docking.rs:362`
- S · menu. Merge TOP and explorer actions with command scope. `plugins-materialcraft/crates/ui-egui/src/menus.rs:48` `plugins-materialcraft/crates/ui-egui/src/menus.rs:55` `plugins-materialcraft/crates/ui-egui/src/commands.rs:74`
- M · context action or node search. Capture selected wires and compatible ports. `plugins-materialcraft/crates/ui-egui/src/graph/wire_actions.rs:114` `plugins-materialcraft/crates/ui-egui/src/graph/node_search.rs:37`
- L · tool. Map toolbar actions into the 3D Tool enum. `plugins-materialcraft/crates/ui-egui/src/toolbar.rs:19` `plugins-materialcraft/crates/ui-egui/src/view3d/tool.rs:3`
- M · inspector and annotation. Separate edit_properties from overlay paint. `plugins-materialcraft/crates/ui-egui/src/view3d/menus.rs:56` `plugins-materialcraft/crates/ui-egui/src/view2d/viewport.rs:315`
- M · keys. Resolve graph and viewport scopes and respect editor focus. `plugins-materialcraft/crates/ui-egui/src/commands.rs:23` `plugins-materialcraft/crates/ui-egui/src/menus.rs:369` `plugins-materialcraft/crates/ui-egui/src/widgets.rs:60`
- S · themed picker. Keep package_dialog and browser save responses host-owned. `plugins-materialcraft/crates/ui-egui/src/theme.rs:95` `plugins-materialcraft/crates/ui-egui/src/windows.rs:160` `plugins-materialcraft/crates/ui-egui/src/web_files.rs:222`

## TextureCraft · `9db7c11ba5a5`

### Host and command spine

- App and engine use `texturecraft` at `plugins-texturecraft/apps/texturecraft/Cargo.toml:2`, `texturecraft-engine` at `plugins-texturecraft/crates/engine/Cargo.toml:2`.
- Model uses `texturecraft-core` at `plugins-texturecraft/crates/core/Cargo.toml:2`.
- Evaluation and UI use `texturecraft-render` at `plugins-texturecraft/crates/render/Cargo.toml:2`, `texturecraft-compose` at `plugins-texturecraft/crates/compose/Cargo.toml:2`, `texturecraft-ui-egui` at `plugins-texturecraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `texturecraft`. `plugins-texturecraft/apps/texturecraft/src/main.rs:442`
- Craft UI 0.1.0 from craft-libs `6086036ba1ad`. `plugins-texturecraft/Cargo.toml:73` `plugins-texturecraft/Cargo.lock:1607`
- egui 0.37.0 at `c4550042e06a`. Locked wgpu 30.0.1. `plugins-texturecraft/Cargo.toml:111` `plugins-texturecraft/Cargo.lock:2271` `plugins-texturecraft/Cargo.lock:7421`
- 251 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-texturecraft/crates/engine/src/commands.rs:14`
- WebRunner starts the browser UI. Check tile memory and device capability before advertising GPU entries. `plugins-texturecraft/apps/texturecraft-web/src/web.rs:15` `plugins-texturecraft/apps/texturecraft-web/src/web.rs:64`
- M · command. Mirror command_specs, check_enabled and execute. `plugins-texturecraft/crates/engine/src/commands.rs:110` `plugins-texturecraft/crates/engine/src/commands.rs:189` `plugins-texturecraft/crates/engine/src/commands.rs:243`
- Bindability depends on parameter shape. Supply explicit defaults for shortcut actions. `plugins-texturecraft/crates/engine/src/commands.rs:33` `plugins-texturecraft/crates/engine/src/commands.rs:57`
- Control distinguishes file writers. Carry identity into CLI automation and MCP. `plugins-texturecraft/crates/ui-egui/src/control.rs:72` `plugins-texturecraft/crates/ui-egui/src/control.rs:150` `plugins-texturecraft/apps/texturecraft-cli/src/main.rs:4` `plugins-texturecraft/crates/automation/src/server.rs:9`
- Selection maps set indices to LayerIds. Freeze both while staging an edit. `plugins-texturecraft/crates/engine/src/session.rs:621` `plugins-texturecraft/crates/engine/src/session.rs:893`
- M · drag. Use edit_merging and edit_if_changed for a single undo step. `plugins-texturecraft/crates/engine/src/session.rs:898` `plugins-texturecraft/crates/engine/src/session.rs:903`
- Errors and unwinds reach restore_after_failed_edit. `plugins-texturecraft/crates/engine/src/session.rs:910` `plugins-texturecraft/crates/engine/src/session.rs:934` `plugins-texturecraft/crates/engine/src/session.rs:943`
- History insertion can also fail. Verify no tile side effects survive. `plugins-texturecraft/crates/engine/src/session.rs:963` `plugins-texturecraft/crates/engine/src/session.rs:1292`

### Data and evaluation

- Project contains TextureSets and u64 LayerId values. Do not persist a set index alone. `plugins-texturecraft/crates/core/src/project.rs:82` `plugins-texturecraft/crates/core/src/project.rs:614` `plugins-texturecraft/crates/core/src/layer.rs:93`
- .tcraft v4 ZIP holds typed project JSON. Extra keys risk loss. `plugins-texturecraft/crates/core/src/project.rs:16` `plugins-texturecraft/crates/core/src/project.rs:22` `plugins-texturecraft/crates/formats/src/project_file/mod.rs:5`
- UV data and sparse 64×64 u16 tiles differ from dense f32 baked maps. `plugins-texturecraft/crates/formats/src/project_file/mod.rs:7` `plugins-texturecraft/crates/formats/src/project_file/mod.rs:16`
- L · project extension. Cover byte saves, atomic writes and byte loading. `plugins-texturecraft/crates/formats/src/project_file/mod.rs:135` `plugins-texturecraft/crates/formats/src/project_file/mod.rs:146` `plugins-texturecraft/crates/formats/src/project_file/mod.rs:366`
- Include threaded loading and autosave. Recovery semantics require a reopen proof. `plugins-texturecraft/crates/formats/src/project_file/mod.rs:45` `plugins-texturecraft/crates/ui-egui/src/lib.rs:1342`
- L · channel filter. Bridge FilterDef and persisted Filter. Check channel interpretation. `plugins-texturecraft/crates/core/src/channel.rs:7` `plugins-texturecraft/crates/core/src/layer.rs:1402` `plugins-texturecraft/crates/engine/src/filter_lib.rs:27`
- M · filter parameters. Resolve definition and defaults at the same generation. `plugins-texturecraft/crates/engine/src/filter_lib.rs:49` `plugins-texturecraft/crates/engine/src/filter_lib.rs:121` `plugins-texturecraft/crates/engine/src/filter_lib.rs:166`
- L · stack evaluator. Cover ordinary, cached and projector-aware tiles. `plugins-texturecraft/crates/compose/src/eval.rs:4702` `plugins-texturecraft/crates/compose/src/eval.rs:4712` `plugins-texturecraft/crates/compose/src/eval.rs:4723`
- Expand changed_tiles for neighbor reads. Include provider digest in StackKey. `plugins-texturecraft/crates/compose/src/eval.rs:601` `plugins-texturecraft/crates/compose/src/below.rs:230`
- L · linear tile output. Treat data channels and color channels separately. `plugins-texturecraft/crates/compose/src/eval.rs:4773` `plugins-texturecraft/crates/compose/src/field_cache_key.rs:7`
- M · tile generator. Bind layout to seed and projection. `plugins-texturecraft/crates/compose/src/tile_pattern.rs:186`
- L · destructive bake-down. Check flatten_layer and flatten_folder separately. `plugins-texturecraft/crates/compose/src/eval.rs:5727` `plugins-texturecraft/crates/compose/src/eval.rs:5869`
- L · brush. Capture stroke inputs and commit blended tiles once. `plugins-texturecraft/crates/paint/src/lib.rs:18` `plugins-texturecraft/crates/paint/src/lib.rs:26` `plugins-texturecraft/crates/paint/src/commit.rs:79`
- XL · bake pass. Keep regional bake parity with full output. `plugins-texturecraft/crates/bake/src/lib.rs:8` `plugins-texturecraft/crates/bake/src/lib.rs:15`
- XL · GPU extension. Bake, brush and composite have distinct execution paths. `plugins-texturecraft/crates/render/src/lib.rs:29` `plugins-texturecraft/crates/render/src/lib.rs:31` `plugins-texturecraft/crates/render/src/lib.rs:32`
- Budget cached pipelines and compilation work separately from texture memory. `plugins-texturecraft/crates/render/src/lib.rs:20` `plugins-texturecraft/crates/render/src/lib.rs:23`
- M · preset library. User .tcbrush JSON has a 1 MiB limit. `plugins-texturecraft/crates/engine/src/brush_preset_cmds.rs:17` `plugins-texturecraft/crates/engine/src/brush_preset_cmds.rs:37`
- S · export preset. Reuse directory loading and lookup. Guest ABI unverified. `plugins-texturecraft/crates/engine/src/preset_cmds.rs:164` `plugins-texturecraft/crates/engine/src/preset_cmds.rs:185`

- L · asynchronous save. Carry the generation captured by save_task into run. `plugins-texturecraft/crates/engine/src/file_cmds/save_task.rs:24` `plugins-texturecraft/crates/engine/src/file_cmds/save_task.rs:42`
- M · USD delivery. Keep export options distinct from GLB. `plugins-texturecraft/crates/formats/src/mesh_export/usd.rs:65`

- Undo uses a deque of labeled Documents and a separate redo vector. Account for plugin-owned data in retained snapshots. `plugins-texturecraft/crates/engine/src/session.rs:608`
- Preserve async failure notices from the autosave reporter through UI polling. `plugins-texturecraft/crates/ui-egui/src/autosave_notice.rs:36` `plugins-texturecraft/crates/ui-egui/src/autosave_notice.rs:56`

### Output and authoring

- L · texture exporter. Cover buffered, streaming and directory output. `plugins-texturecraft/crates/engine/src/file_cmds.rs:403` `plugins-texturecraft/crates/engine/src/file_cmds.rs:415` `plugins-texturecraft/crates/engine/src/file_cmds.rs:432`
- Keep export_preview separate from render_export_jobs_to and final textures. `plugins-texturecraft/crates/engine/src/file_cmds.rs:474` `plugins-texturecraft/crates/engine/src/file_cmds.rs:560` `plugins-texturecraft/crates/engine/src/file_cmds.rs:982`
- M · mask writer. Keep tile names and bitmaps aligned. `plugins-texturecraft/crates/engine/src/mask_export.rs:36` `plugins-texturecraft/crates/engine/src/mask_export.rs:81`
- L · mesh writer. Include normal recomputation and GLB policy. `plugins-texturecraft/crates/engine/src/file_cmds.rs:1512` `plugins-texturecraft/crates/engine/src/file_cmds.rs:1518` `plugins-texturecraft/crates/formats/src/mesh_export.rs:181`
- M · resource or thumbnail. Never substitute preview bytes for original resources. `plugins-texturecraft/crates/engine/src/resource_cmds.rs:331` `plugins-texturecraft/crates/engine/src/thumbs.rs:133`
- M · panel. Extend Panel and workspace identity. `plugins-texturecraft/crates/ui-egui/src/docking.rs:28` `plugins-texturecraft/crates/ui-egui/src/docking.rs:94` `plugins-texturecraft/crates/ui-egui/src/docking.rs:154`
- L · replacement. Preserve DockPanels body and route the selected panel_body. `plugins-texturecraft/crates/ui-egui/src/docking.rs:616` `plugins-texturecraft/crates/ui-egui/src/docking.rs:656`
- S · menu and layer context. Revalidate selected layer after menu closure. `plugins-texturecraft/crates/ui-egui/src/menus.rs:303` `plugins-texturecraft/crates/ui-egui/src/dock.rs:777`
- L · tool. Bind paint_bar to Tool, stroke lifecycle and cancellation. `plugins-texturecraft/crates/engine/src/session.rs:234` `plugins-texturecraft/crates/ui-egui/src/toolbar.rs:44`
- M · inspector. Extend properties or tool_properties with selection-aware controls. `plugins-texturecraft/crates/ui-egui/src/dock.rs:1708` `plugins-texturecraft/crates/ui-egui/src/dock.rs:1970`
- L · gizmo. Integrate axis drawing with viewport transforms and picking. `plugins-texturecraft/crates/ui-egui/src/viewport.rs:804`
- M · shortcut. Preserve forwarded shortcuts and focused dialog controls. `plugins-texturecraft/crates/ui-egui/src/keymap.rs:118` `plugins-texturecraft/crates/ui-egui/src/menus.rs:418` `plugins-texturecraft/crates/ui-egui/src/windows.rs:352`
- S · themed dialog. Keep theme installation and modal ownership native. `plugins-texturecraft/crates/ui-egui/src/lib.rs:518` `plugins-texturecraft/crates/ui-egui/src/windows.rs:231`

## SoundCraft · `6d26c3317e52`

### Host and command spine

- App and engine use `soundcraft` at `plugins-soundcraft/apps/soundcraft/Cargo.toml:2`, `soundcraft-engine` at `plugins-soundcraft/crates/engine/Cargo.toml:2`.
- Model uses `soundcraft-model` at `plugins-soundcraft/crates/model/Cargo.toml:2`.
- Evaluation and UI use `soundcraft-mix` at `plugins-soundcraft/crates/mix/Cargo.toml:2`, `soundcraft-ui-egui` at `plugins-soundcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `soundcraft`. `plugins-soundcraft/apps/soundcraft/src/main.rs:324`
- Craft UI 0.1.0 from craft-libs `33da5638d006`. `plugins-soundcraft/Cargo.toml:89` `plugins-soundcraft/Cargo.lock:1790`
- egui 0.37.0 at `c4550042e06a`. Locked wgpu 30.0.1. `plugins-soundcraft/Cargo.toml:143` `plugins-soundcraft/Cargo.lock:2441` `plugins-soundcraft/Cargo.lock:7922`
- 398 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-soundcraft/crates/engine/src/cmd.rs:78`
- WebRunner hosts the browser app. Native audio format parity is unverified. `plugins-soundcraft/apps/soundcraft-web/src/web.rs:22` `plugins-soundcraft/apps/soundcraft-web/src/web.rs:44`
- M · command. command_specs and find_command separate view, journal and undoable flags. `plugins-soundcraft/crates/engine/src/cmd.rs:133` `plugins-soundcraft/crates/engine/src/cmd.rs:177`
- Engine::execute has a distinct view path. Route control and CLI MCP through explicit admission. `plugins-soundcraft/crates/engine/src/lib.rs:474` `plugins-soundcraft/crates/engine/src/lib.rs:488` `plugins-soundcraft/crates/ui-egui/src/app.rs:148` `plugins-soundcraft/apps/soundcraft-cli/src/lib.rs:29`
- HistoryEntry and push_undo hold the previous document. Undo is independent of transport. `plugins-soundcraft/crates/engine/src/lib.rs:200` `plugins-soundcraft/crates/engine/src/lib.rs:397` `plugins-soundcraft/crates/engine/src/lib.rs:454`
- Panic restores clipboard, messages, selection and transport requests as well as the document. `plugins-soundcraft/crates/engine/src/lib.rs:494` `plugins-soundcraft/crates/engine/src/lib.rs:501`
- Ordinary errors restore changed document state. Successful edits can end a merge gesture. `plugins-soundcraft/crates/engine/src/lib.rs:505` `plugins-soundcraft/crates/engine/src/lib.rs:520`

### Data and evaluation

- The model reexports craft-scraft-format. See the shared Session v1–3, selection, Tool and Insert definitions below. `plugins-soundcraft/crates/model/src/lib.rs:1` `plugins-soundcraft/crates/model/src/lib.rs:7`
- L · session writer. Save, copy and linked open must agree on external audio and provider state. `plugins-soundcraft/crates/engine/src/io/session.rs:14` `plugins-soundcraft/crates/engine/src/io/session.rs:46` `plugins-soundcraft/crates/engine/src/io/session.rs:64`
- .scraft session serialization and bundle path resolution differ from audio export. Preserve typed opaque state explicitly. `plugins-soundcraft/crates/engine/src/io.rs:733` `plugins-soundcraft/crates/engine/src/io.rs:953`
- Autosaver and recover need the same unavailable-insert policy as ordinary open. `plugins-soundcraft/crates/engine/src/autosave.rs:25` `plugins-soundcraft/crates/engine/src/autosave.rs:350`
- TrackId plus slot and plugin ID describe placement. Reordering slots breaks ordinal identity. `plugins-soundcraft/crates/mix/src/instances.rs:6` `plugins-soundcraft/crates/mix/src/instances.rs:18`
- L · DSP definition. Mirror plugins, create and plugin_info. Re-prepare with real settings. `plugins-soundcraft/crates/dsp/src/lib.rs:353` `plugins-soundcraft/crates/dsp/src/lib.rs:359` `plugins-soundcraft/crates/dsp/src/lib.rs:366`
- XL · insert. Plugin is Send. Processing uses in-place planar f32 channels. `plugins-soundcraft/crates/dsp/src/lib.rs:195` `plugins-soundcraft/crates/dsp/src/lib.rs:207`
- Offline mode, latency, idle and tails are part of the processing contract. `plugins-soundcraft/crates/dsp/src/lib.rs:198` `plugins-soundcraft/crates/dsp/src/lib.rs:210` `plugins-soundcraft/crates/dsp/src/lib.rs:221`
- XL · instrument. Preserve block transport, sample-offset MIDI and SampleSource ownership. `plugins-soundcraft/crates/dsp/src/lib.rs:230` `plugins-soundcraft/crates/dsp/src/lib.rs:235` `plugins-soundcraft/crates/dsp/src/lib.rs:321`
- XL · routing. Integrate render, auxes and masters. Keep channel layouts explicit. `plugins-soundcraft/crates/mix/src/lib.rs:427` `plugins-soundcraft/crates/mix/src/lib.rs:579` `plugins-soundcraft/crates/mix/src/lib.rs:601`
- Keep callback render_next and fill free of guest allocation and blocking. `plugins-soundcraft/crates/playback/src/callback.rs:674` `plugins-soundcraft/crates/playback/src/callback.rs:753`
- Native offline strips can parallelize. Audio-thread and browser strips run serially. `plugins-soundcraft/crates/mix/src/threads.rs:37` `plugins-soundcraft/crates/mix/src/threads.rs:49`
- L · prepared instances. Rebuild from instance_specs and drain old plugins away from deadlines. `plugins-soundcraft/crates/mix/src/instances.rs:40` `plugins-soundcraft/crates/mix/src/instances.rs:76` `plugins-soundcraft/crates/mix/src/lib.rs:246`
- Existing creation chains built-ins, CLAP, VST3 and AU. Inventory each format before replacement. `plugins-soundcraft/crates/mix/src/instances.rs:114` `plugins-soundcraft/crates/clap-host/src/lib.rs:98` `plugins-soundcraft/crates/vst3-host/src/lib.rs:124` `plugins-soundcraft/crates/au-host/src/lib.rs:253`
- Discovery uses configurable CLAP directories, VST3-prefixed identities and AU component types. `plugins-soundcraft/crates/clap-host/src/lib.rs:104` `plugins-soundcraft/crates/vst3-host/src/lib.rs:63` `plugins-soundcraft/crates/au-host/src/lib.rs:53`
- L · editor. Capture PluginStateReader data without moving UI onto the audio thread. `plugins-soundcraft/crates/dsp/src/lib.rs:279` `plugins-soundcraft/crates/dsp/src/lib.rs:307` `plugins-soundcraft/crates/ui-egui/src/app/plugins.rs:43`
- Preserve editor edits and explicit failure status when a processor stops. `plugins-soundcraft/crates/ui-egui/src/app/plugins.rs:91` `plugins-soundcraft/crates/ui-egui/src/app/plugins.rs:129`

- Both scan paths cap depth at 8, bundles at 4,096 and entries at 100,000. Keep OS search paths separate. `plugins-soundcraft/crates/clap-host/src/scan.rs:7` `plugins-soundcraft/crates/clap-host/src/scan.rs:15` `plugins-soundcraft/crates/vst3-host/src/scan.rs:8` `plugins-soundcraft/crates/vst3-host/src/scan.rs:38`
- A fixed 64-byte clip key can decline oversized identifiers. Intern long package IDs before real-time work. `plugins-soundcraft/crates/mix/src/clips.rs:32` `plugins-soundcraft/crates/mix/src/clips.rs:39`

- StreamedAudio caches by block index and publishes the cache. Keep processor state changes out of source cache identity. `plugins-soundcraft/crates/mix/src/stream.rs:70` `plugins-soundcraft/crates/mix/src/stream.rs:199` `plugins-soundcraft/crates/mix/src/stream.rs:227`
- L · clip processor. ClipFx uses its own clip-keyed EQ, compressor and gain path outside track insert lookup. `plugins-soundcraft/crates/mix/src/clips.rs:5` `plugins-soundcraft/crates/mix/src/clips.rs:14`

### Output and authoring

- M · importer. Include audio, video and AAF planning with stopped-state checks. `plugins-soundcraft/crates/engine/src/cmd/file.rs:258` `plugins-soundcraft/crates/engine/src/io.rs:259` `plugins-soundcraft/crates/engine/src/cmd/aaf.rs:5`
- XL · bounce. Cover command, job and render_blocks. Carry offline preparation. `plugins-soundcraft/crates/engine/src/cmd/file.rs:322` `plugins-soundcraft/crates/engine/src/cmd/file.rs:337` `plugins-soundcraft/crates/engine/src/io.rs:457`
- L · stems and clips. Handle bus fold-down and source-clip export independently. `plugins-soundcraft/crates/engine/src/io.rs:607` `plugins-soundcraft/crates/engine/src/io.rs:635` `plugins-soundcraft/crates/engine/src/io.rs:669`
- L · destructive processing. Check commit, selection processing and generated audio. `plugins-soundcraft/crates/engine/src/cmd/track.rs:1011` `plugins-soundcraft/crates/engine/src/cmd/audiosuite.rs:46` `plugins-soundcraft/crates/engine/src/cmd/audiosuite.rs:191`
- M · score writer. Include SVG and MusicXML outside audio bounce. `plugins-soundcraft/crates/engine/src/cmd/file.rs:360` `plugins-soundcraft/crates/engine/src/score.rs:281`
- M · panel. Extend Panel::ALL and dock placement. `plugins-soundcraft/crates/ui-egui/src/docking.rs:24` `plugins-soundcraft/crates/ui-egui/src/docking.rs:34` `plugins-soundcraft/crates/ui-egui/src/docking.rs:75`
- L · replace insert inspector. Preserve plugin_windows state and EQ display. `plugins-soundcraft/crates/ui-egui/src/panels/plugins.rs:21` `plugins-soundcraft/crates/ui-egui/src/panels/plugins.rs:258`
- M · user preset. Scope preset_dir and preset_menu by processor identity. `plugins-soundcraft/crates/ui-egui/src/panels/plugins.rs:283` `plugins-soundcraft/crates/ui-egui/src/panels/plugins.rs:314`
- S · menu, palette or mixer context. Re-resolve the strip at invocation. `plugins-soundcraft/crates/ui-egui/src/menus.rs:285` `plugins-soundcraft/crates/ui-egui/src/palette.rs:98` `plugins-soundcraft/crates/ui-egui/src/mix_window.rs:865`
- L · tool. Coordinate edit modes and toolbar tools. `plugins-soundcraft/crates/ui-egui/src/toolbar.rs:22` `plugins-soundcraft/crates/ui-egui/src/toolbar.rs:182`
- M · timeline overlay. Draw against the edit view without driving playback. `plugins-soundcraft/crates/ui-egui/src/edit_window/overlay.rs:20`
- S · shortcut and form. Respect dialog focus and theme application. `plugins-soundcraft/crates/ui-egui/src/menus.rs:590` `plugins-soundcraft/crates/ui-egui/src/dialogs.rs:1031` `plugins-soundcraft/crates/ui-egui/src/app.rs:208`

## DesignCraft · `3352c3c78dcb`

### Host and command spine

- App and engine use `designcraft` at `plugins-designcraft/apps/designcraft/Cargo.toml:2`, `designcraft-engine` at `plugins-designcraft/crates/engine/Cargo.toml:2`.
- Model uses `designcraft-doc` at `plugins-designcraft/crates/doc/Cargo.toml:2`.
- Evaluation and UI use `designcraft-render` at `plugins-designcraft/crates/render/Cargo.toml:2`, `designcraft-compose` at `plugins-designcraft/crates/compose/Cargo.toml:2`, `designcraft-ui-egui` at `plugins-designcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `designcraft`. `plugins-designcraft/apps/designcraft/src/main.rs:486`
- Craft UI 0.1.0 from craft-libs `586aec6c0f36`. `plugins-designcraft/Cargo.toml:133` `plugins-designcraft/Cargo.lock:1902`
- egui 0.37.0 at `6efc317490d9`. Locked wgpu 30.0.1. `plugins-designcraft/Cargo.toml:202` `plugins-designcraft/Cargo.lock:2964` `plugins-designcraft/Cargo.lock:8353`
- 577 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `plugins-designcraft/crates/engine/src/cmd.rs:95`
- Browser WebRunner loads the layout UI. Check font and file availability before enabling exports. `plugins-designcraft/apps/designcraft-web/src/web.rs:37` `plugins-designcraft/apps/designcraft-web/src/web.rs:62`
- M · command. command_specs and find_command share static entries and post-success policies. `plugins-designcraft/crates/engine/src/cmd.rs:197` `plugins-designcraft/crates/engine/src/cmd.rs:273`
- Session::execute calls the handler. Control and CLI MCP need the same permission gate. `plugins-designcraft/crates/engine/src/lib.rs:813` `plugins-designcraft/crates/engine/src/lib.rs:881` `plugins-designcraft/crates/ui-egui/src/app/control.rs:36` `plugins-designcraft/apps/designcraft-cli/src/main.rs:378`
- HistoryEntry captures Arc document and selection. Nested edits join the outer undo step. `plugins-designcraft/crates/engine/src/lib.rs:69` `plugins-designcraft/crates/engine/src/lib.rs:76` `plugins-designcraft/crates/engine/src/lib.rs:877`
- Ordinary handler failure can still record an undoable change. Require a draft before any mutation. `plugins-designcraft/crates/engine/src/lib.rs:885` `plugins-designcraft/crates/engine/src/lib.rs:1006`
- Panic restoration is a separate guard. It cannot establish atomicity for returned errors. `plugins-designcraft/crates/engine/src/guard.rs:180` `plugins-designcraft/crates/engine/src/guard.rs:367`
- L · text action. Preserve success passes such as smart reflow after applying an edit. `plugins-designcraft/crates/engine/src/lib.rs:908` `plugins-designcraft/crates/engine/src/lib.rs:1151`

### Data and evaluation

- Document uses ItemId and PageId. Positions are presentation data. `plugins-designcraft/crates/doc/src/lib.rs:992` `plugins-designcraft/crates/doc/src/item.rs:47` `plugins-designcraft/crates/doc/src/page.rs:171`
- Track layer and asset identities separately from frame selection. `plugins-designcraft/crates/doc/src/lib.rs:691` `plugins-designcraft/crates/doc/src/lib.rs:747`
- .designcraft uses the shared versioned reader and typed writer. See v5 below. Extra fields risk loss. `plugins-designcraft/crates/format/src/lib.rs:15` `plugins-designcraft/crates/format/src/lib.rs:23` `plugins-designcraft/crates/format/src/lib.rs:89`
- Writer compacts assets and checks readability. Keep linked records and proxies distinct. `plugins-designcraft/crates/format/src/lib.rs:36` `plugins-designcraft/crates/format/src/lib.rs:41`
- Recovery snapshot and writer must honor the same dependency gate. `plugins-designcraft/crates/engine/src/recovery.rs:642` `plugins-designcraft/crates/engine/src/recovery.rs:855` `plugins-designcraft/crates/engine/src/recovery.rs:1284`
- L · story composer. Recompose at actual placement before computing final ranges. `plugins-designcraft/crates/compose/src/lib.rs:1606` `plugins-designcraft/crates/compose/src/lib.rs:1627` `plugins-designcraft/crates/compose/src/lib.rs:1656`
- Cache key includes StoryId, ShownOn and wrapping. Invalidate dependent stories too. `plugins-designcraft/crates/compose/src/cache.rs:47` `plugins-designcraft/crates/compose/src/cache.rs:55`
- L · render extension. Include spread display and render_page for output. `plugins-designcraft/crates/render/src/driver.rs:56` `plugins-designcraft/crates/render/src/driver.rs:186`
- Respect raster thread defaults and convert premultiplied output only at boundaries. `plugins-designcraft/crates/render/src/types.rs:18` `plugins-designcraft/crates/render/src/types.rs:119` `plugins-designcraft/crates/render/src/lib.rs:63`
- Proof view and image mip cache depend on color. Cache keys include source, page, level and color. `plugins-designcraft/crates/render/src/lib.rs:47` `plugins-designcraft/crates/render/src/images.rs:385`
- L · item effect. Extend outset and scaled bounds to prevent clipping. `plugins-designcraft/crates/render/src/fx.rs:44` `plugins-designcraft/crates/render/src/fx.rs:51`
- M · preflight rule. Merge Issue records into check_document and panel counts. `plugins-designcraft/crates/engine/src/cmd/preflight.rs:20` `plugins-designcraft/crates/engine/src/cmd/preflight.rs:398` `plugins-designcraft/crates/ui-egui/src/panels.rs:314`
- M · font checker. Preserve missing glyph locations and bounded listings. `plugins-designcraft/crates/engine/src/cmd/preflight.rs:68` `plugins-designcraft/crates/engine/src/cmd/preflight.rs:131`
- Replace or constrain script dispatch. Current Step scripts allow depth 8 and 100,000 aggregate steps. `plugins-designcraft/crates/engine/src/script.rs:26` `plugins-designcraft/crates/engine/src/script.rs:242` `plugins-designcraft/crates/engine/src/script.rs:245` `plugins-designcraft/crates/engine/src/script.rs:249`

- L · data merge source. Keep record references and preview changes outside final layout until acceptance. `plugins-designcraft/crates/engine/src/cmd/datamerge.rs:35` `plugins-designcraft/crates/doc/src/datamerge.rs:116`
- L · book processor. Respect per-chapter access and outside-folder checks. `plugins-designcraft/crates/engine/src/cmd/book.rs:141` `plugins-designcraft/crates/engine/src/cmd/book.rs:443`
- Include provider revision in DisplayKey and compare against render_uncached. `plugins-designcraft/crates/render/src/driver.rs:91` `plugins-designcraft/crates/ui-egui/src/canvas/render.rs:83`

- M · font audit. Use range-aware font tallies and force re-evaluation after reload. `plugins-designcraft/crates/engine/src/cmd/fonts.rs:43` `plugins-designcraft/crates/engine/src/cmd/fonts.rs:151` `plugins-designcraft/crates/engine/src/cmd/fonts.rs:181`

### Output and authoring

- M · importer. Keep open and place distinct. `plugins-designcraft/crates/engine/src/cmd/file.rs:15` `plugins-designcraft/crates/engine/src/cmd/file.rs:16`
- L · PDF. Export and print have distinct entry points. `plugins-designcraft/crates/engine/src/cmd/export/registry.rs:5` `plugins-designcraft/crates/engine/src/cmd/export/pdf.rs:95` `plugins-designcraft/crates/engine/src/cmd/export/pdf.rs:220`
- L · booklet, HTML and PPTX output. Preserve page and story semantics. `plugins-designcraft/crates/engine/src/cmd/export/formats.rs:5` `plugins-designcraft/crates/engine/src/cmd/export/formats.rs:148` `plugins-designcraft/crates/engine/src/cmd/export/formats.rs:168`
- L · text and EPUB. Resolve fonts and cross-references after layout. `plugins-designcraft/crates/engine/src/cmd/export/formats.rs:211` `plugins-designcraft/crates/engine/src/cmd/export/formats.rs:305` `plugins-designcraft/crates/engine/src/cmd/export/formats.rs:336`
- L · batch output. Preflight each version and render each planned destination. `plugins-designcraft/crates/engine/src/cmd/export_batch.rs:377` `plugins-designcraft/crates/engine/src/cmd/export_batch.rs:420`
- M · XML, IDML and snippet writers. Report unsupported content before writing. `plugins-designcraft/crates/engine/src/cmd/xml.rs:93` `plugins-designcraft/crates/engine/src/cmd/interchange.rs:28` `plugins-designcraft/crates/engine/src/cmd/file/snippets.rs:12`
- M · raster writer. Include PNG and JPEG conversions outside PDF. `plugins-designcraft/crates/render/src/lib.rs:89` `plugins-designcraft/crates/render/src/lib.rs:105`
- M · add or replace panel. Coordinate normalization and panel_body. `plugins-designcraft/crates/ui-egui/src/dock.rs:89` `plugins-designcraft/crates/ui-egui/src/panel_docking.rs:97`
- S · menu and palette. Extend UI commands and Quick Apply. `plugins-designcraft/crates/ui-egui/src/menus.rs:7` `plugins-designcraft/crates/ui-egui/src/menus.rs:17` `plugins-designcraft/crates/ui-egui/src/menus/quick_apply.rs:36`
- L · tool. A Send Tool needs tool_catalog and context menu routing. `plugins-designcraft/crates/ui-egui/src/toolbar.rs:339` `plugins-designcraft/crates/ui-egui/src/toolbar.rs:104` `plugins-designcraft/crates/tools/src/lib.rs:520`
- M · inspector. Add a block to show_panel and retain document versus item scope. `plugins-designcraft/crates/ui-egui/src/panels/properties.rs:57` `plugins-designcraft/crates/ui-egui/src/panels/properties.rs:68`
- L · guides or badges. Respect tool overlay coordinates and link state. `plugins-designcraft/crates/ui-egui/src/canvas.rs:29` `plugins-designcraft/crates/ui-egui/src/canvas.rs:152` `plugins-designcraft/crates/ui-egui/src/canvas.rs:268`
- M · shortcut. Resolve new_keymap and current keyboard focus. `plugins-designcraft/crates/ui-egui/src/keys.rs:223` `plugins-designcraft/crates/ui-egui/src/canvas.rs:256`
- S · form. Integrate command_form with host font setup. `plugins-designcraft/crates/ui-egui/src/dock.rs:169` `plugins-designcraft/crates/ui-egui/src/dialogs.rs:15`

## WordCraft · `286aa1442625`

### Host and command spine

- App and engine use `wordcraft` at `wordcraft/apps/wordcraft/Cargo.toml:2`, `wordcraft-engine` at `wordcraft/crates/engine/Cargo.toml:2`.
- Model uses `wordcraft-doc` at `wordcraft/crates/doc/Cargo.toml:2`.
- Evaluation and UI use `wordcraft-render` at `wordcraft/crates/render/Cargo.toml:2`, `wordcraft-layout` at `wordcraft/crates/layout/Cargo.toml:2`, `wordcraft-ui-egui` at `wordcraft/crates/ui-egui/Cargo.toml:2`.
- Desktop entry in `wordcraft`. `wordcraft/apps/wordcraft/src/main.rs:638`
- Craft UI 0.1.0 from craft-libs `823197fcff9e`. `wordcraft/Cargo.toml:51` `wordcraft/Cargo.lock:2231`
- egui 0.37.0 at `c4550042e06a`. Locked wgpu 30.0.1. `wordcraft/Cargo.toml:189` `wordcraft/Cargo.lock:2950` `wordcraft/Cargo.lock:8088`
- 683 distinct literal command IDs by the source scan. CommandSpec carries id, label, parameter text and a run pointer. `wordcraft/crates/engine/src/lib.rs:104`
- WebRunner boots the editor. Verify layout and font parity before offering precise pagination. `wordcraft/apps/wordcraft-web/src/web.rs:28` `wordcraft/apps/wordcraft-web/src/web.rs:53`
- M · command. Registry construction joins static commands with location, shortcut and mutates metadata. `wordcraft/crates/engine/src/lib.rs:147` `wordcraft/crates/engine/src/cmd.rs:65`
- Session::run resolves the command. Include live MCP and control identity. `wordcraft/crates/engine/src/session/run.rs:77` `wordcraft/crates/engine/src/session/run.rs:116` `wordcraft/crates/ui-egui/src/app/control.rs:12` `wordcraft/crates/mcp/src/live.rs:81`
- Selection uses positions. Capture direction and distinguish cell ranges. `wordcraft/crates/engine/src/session.rs:49` `wordcraft/crates/engine/src/doc_state.rs:7` `wordcraft/crates/engine/src/doc_state.rs:54`
- M · undo. Checkpoint and join_next_undo can merge steps. Keep IME joining isolated. `wordcraft/crates/engine/src/session/history.rs:9` `wordcraft/crates/engine/src/session/history.rs:59` `wordcraft/crates/engine/src/session/history.rs:81`
- Guarded dispatch has unwind and error paths. Preserve revision restoration. `wordcraft/crates/engine/src/session/run.rs:242` `wordcraft/crates/engine/src/session/run.rs:303` `wordcraft/crates/engine/src/session/run.rs:348`
- M · macro. Record accepted actions through note_for_macro_and_repeat. Recheck access on replay. `wordcraft/crates/engine/src/session/run.rs:360` `wordcraft/crates/engine/src/cmd/tools/actions.rs:150`

### Data and evaluation

- Document lives inside tab DocState. next_document_id is process-local. `wordcraft/crates/doc/src/lib.rs:103` `wordcraft/crates/engine/src/session/documents.rs:21` `wordcraft/crates/engine/src/session/documents.rs:41`
- Paragraph has text and runs. Its skipped rev is a cache counter. No durable paragraph ID here. `wordcraft/crates/doc/src/para.rs:28` `wordcraft/crates/doc/src/para.rs:42`
- Some review and control IDs are optional. Anchor suggestions by revision and range. `wordcraft/crates/doc/src/review.rs:18` `wordcraft/crates/doc/src/control.rs:227`
- .wcraft.json uses depth-bounded typed JSON and pretty serialization. No schema number verified. Extra keys risk loss. `wordcraft/crates/engine/src/io.rs:31` `wordcraft/crates/engine/src/io.rs:301` `wordcraft/crates/engine/src/io.rs:513`
- DOCX unknown paragraph XML can survive unchanged fingerprints within 64 MiB. Native JSON omits that retained markup. `wordcraft/crates/doc/src/kept.rs:1` `wordcraft/crates/doc/src/kept.rs:16`
- L · OOXML extension. Prove edits to retained paragraphs and relationships before promising preservation. `wordcraft/crates/docx/src/lib.rs:45` `wordcraft/crates/docx/src/lib.rs:89`
- Verify enable_recovery, recovery_tick and apply_recovery with missing providers. `wordcraft/crates/engine/src/recovery.rs:25` `wordcraft/crates/engine/src/recovery.rs:64` `wordcraft/crates/engine/src/recovery.rs:82`
- L · pagination. Use layout_with and preview_layout in the right view mode. `wordcraft/crates/layout/src/lib.rs:351` `wordcraft/crates/engine/src/session/layout.rs:59` `wordcraft/crates/engine/src/session/layout.rs:171`
- LayoutCache depends on revision, width, labels, pagination, exclusions, notes and tables. `wordcraft/crates/layout/src/cache.rs:9` `wordcraft/crates/layout/src/cache.rs:49`
- M · text checker. Send scoped proof_runs with mapped ranges. Preserve sentinels in proof_text. `wordcraft/crates/layout/src/para/proof.rs:21` `wordcraft/crates/layout/src/para/proof.rs:88` `wordcraft/crates/layout/src/para/proof.rs:104`
- L · page overlay. render_page maps points to pixels. Capped regions can downscale. `wordcraft/crates/render/src/lib.rs:312` `wordcraft/crates/render/src/lib.rs:320` `wordcraft/crates/render/src/lib.rs:325`
- CPU raster output is premultiplied RGBA8. Web uses zero raster workers. `wordcraft/crates/render/src/lib.rs:29` `wordcraft/crates/render/src/lib.rs:46` `wordcraft/crates/render/src/lib.rs:374`
- Respect LCD text passes and the separate single-line CPU rendering path. `wordcraft/crates/render/src/lib.rs:333` `wordcraft/crates/render/src/lib.rs:504`
- M · embedded font. Keep loading inside the host and invalidate stale shaping. `wordcraft/crates/engine/src/io.rs:219`

- M · citation style. Preserve field access restrictions in template rendering. `wordcraft/crates/engine/src/cmd/citations/render.rs:92`
- M · legacy input. Keep encrypted ODT and binary DOC parsing under host password policy. `wordcraft/crates/engine/src/io.rs:151` `wordcraft/crates/engine/src/io.rs:179`

- Undo also stores pending formatting, position and column selection. Restore the full entry when rejecting a draft. `wordcraft/crates/engine/src/doc_state.rs:221` `wordcraft/crates/engine/src/doc_state.rs:230`

### Output and authoring

- M · importer. Preserve content detection, region and password policies. `wordcraft/crates/engine/src/io.rs:172` `wordcraft/crates/engine/src/io.rs:209` `wordcraft/crates/engine/src/io.rs:464`
- L · output format. Handle plain text and JSON separately from delegated formats and encryption. `wordcraft/crates/engine/src/io.rs:35` `wordcraft/crates/engine/src/io.rs:505` `wordcraft/crates/engine/src/io.rs:523`
- L · Word packages, flat XML and WordML. Preserve template and macro-enabled flavors. `wordcraft/crates/engine/src/io_ext.rs:82` `wordcraft/crates/docx/src/lib.rs:95` `wordcraft/crates/docx/src/lib.rs:101`
- L · Markdown, HTML, RTF, ODT and LaTeX. Reduced Flow and chart pictures can lose structure. `wordcraft/crates/formats/src/lib.rs:1` `wordcraft/crates/formats/src/lib.rs:7` `wordcraft/crates/engine/src/io_ext.rs:92`
- L · PDF. Check markup layout, normal and strict export. `wordcraft/crates/engine/src/session/layout.rs:212` `wordcraft/crates/engine/src/io_ext.rs:138` `wordcraft/crates/engine/src/strict.rs:228`
- M · PNG. Match page selection and scale outside PDF. `wordcraft/crates/engine/src/cmd/file.rs:598` `wordcraft/crates/engine/src/io_ext.rs:169`
- L · file sink. Preserve checked path writes and PDF font notices. `wordcraft/crates/engine/src/io.rs:1091` `wordcraft/crates/engine/src/io.rs:1102`
- M · pane. Extend Pane and the show and dock_command routing. `wordcraft/crates/ui-egui/src/panes.rs:46` `wordcraft/crates/ui-egui/src/panes/host.rs:25` `wordcraft/crates/ui-egui/src/panes/host.rs:77`
- L · replace Proofing. Preserve issue freshness and native restore. `wordcraft/crates/ui-egui/src/panes.rs:176` `wordcraft/crates/ui-egui/src/proofing_pane.rs:98`
- S · inspector. Add a scoped formatting summary. `wordcraft/crates/ui-egui/src/panes/inspector.rs:13` `wordcraft/crates/ui-egui/src/panes/inspector.rs:88`
- M · ribbon, context menu and palette. Merge command visibility across projections. `wordcraft/crates/ui-egui/src/ribbon.rs:88` `wordcraft/crates/ui-egui/src/ribbon.rs:19` `wordcraft/crates/ui-egui/src/chrome/search.rs:110`
- M · selection overlay. Use live screen rectangles after layout. `wordcraft/crates/ui-egui/src/canvas.rs:595` `wordcraft/crates/ui-egui/src/canvas.rs:618`
- M · shortcut. Preserve KeyTips, chord interpretation and focused input. `wordcraft/crates/ui-egui/src/keytips.rs:204` `wordcraft/crates/ui-egui/src/keys/shortcuts.rs:80` `wordcraft/crates/ui-egui/src/canvas.rs:363`
- S · dialog. Consume Appearance and modal state through the dialog host. `wordcraft/crates/ui-egui/src/theme.rs:12` `wordcraft/crates/ui-egui/src/app.rs:330` `wordcraft/crates/ui-egui/src/dialogs.rs:19`

## Additional apps from prior research

Every item here is from study, not verified. Grades estimate the proposed domain work only.
The references identify the supplied study passages. These hosts were unavailable for local source inspection.

### LoopCraft · from study, not verified

- Patterns store notes by channel. Mixer and instrument state have a separate PluginKind model. `plugins-home/docs/redesign/apps/loopcraft.md:37`
- M · pattern transform. Resolve channel and pattern before producing an undoable note set. `plugins-home/docs/redesign/apps/loopcraft.md:39`
- XL · generator or insert. Reconcile hosted instruments, sample state and callback installation. `plugins-home/docs/redesign/apps/loopcraft.md:38` `plugins-home/docs/redesign/apps/loopcraft.md:40`
- L · channel editor. Verify UI pin and routing before sharing the SoundCraft editor. `plugins-home/docs/redesign/pair/adapters-audio.md:23`

### GridCraft · from study, not verified

- The Add-ins command reports an empty list. The function registry exposes FnSpec and Ctx. `plugins-home/docs/redesign/apps/gridcraft.md:26`
- L · formula function. Extend lookup and call with explicit dependencies, budgets and volatility. `plugins-home/docs/redesign/apps/gridcraft.md:27`
- Preserve the defined-name LAMBDA fallback and #NAME? outcome. `plugins-home/docs/redesign/apps/gridcraft.md:28`
- M · watch pane. Bind workbook, sheet and range revisions before off-screen analysis. `plugins-home/docs/redesign/pair/adapters-office.md:40`

### DeckCraft · from study, not verified

- Presentation contains typed slide and shape IDs, groups and masters. `plugins-home/docs/redesign/apps/deckcraft.md:14`
- M · alignment tool. Group native edits under the guarded outer command. `plugins-home/docs/redesign/apps/deckcraft.md:13`
- L · reusable slide or chart. Remap resources and connectors. Preserve native chart parts. `plugins-home/docs/redesign/apps/deckcraft.md:15` `plugins-home/docs/redesign/apps/deckcraft.md:18`
- XL · presenter overlay. Keep presenter state and projected frames separate. `plugins-home/docs/redesign/apps/deckcraft.md:17`

### PdfCraft · from study, not verified

- Engine apply, undo and redo sit behind a command and automation layer. `plugins-home/docs/redesign/apps/pdfcraft.md:17`
- M · outline or accessibility checker. Propose scoped tags and internal destinations. `plugins-home/docs/redesign/apps/pdfcraft.md:20` `plugins-home/docs/redesign/pair/adapters-office.md:64`
- XL · redaction or signing workflow. Retain native verification, private material and final authorization. `plugins-home/docs/redesign/apps/pdfcraft.md:18` `plugins-home/docs/redesign/apps/pdfcraft.md:19`

### CADCraft · from study, not verified

- The command registry supports aliases, interactive and transparent operations. `plugins-home/docs/redesign/apps/cadcraft.md:72`
- L · interactive drafting tool. Integrate prompts, previews, cancellation and guarded drawing edits. `plugins-home/docs/redesign/apps/cadcraft.md:73` `plugins-home/docs/redesign/apps/cadcraft.md:74`
- XL · custom entity. Preserve handles and fallback graphics across the closed entity model and plotting. `plugins-home/docs/redesign/apps/cadcraft.md:75`

### SolidCraft · from study, not verified

- Existing WIT worlds span commands, files, panels, dialogs and screens. `plugins-home/docs/redesign/apps/solidcraft.md:17`
- L · assembly inspector. Preserve scoped scratch execution and stale-result rejection. `plugins-home/docs/redesign/apps/solidcraft.md:18` `plugins-home/docs/redesign/apps/solidcraft.md:19`
- XL · parametric feature. Keep persistent face and edge names under kernel control. `plugins-home/docs/redesign/apps/solidcraft.md:20`
- Recheck the vendored egui and local layout stack first. `plugins-home/docs/redesign/pair/adapters-geometry.md:33`

### StencilCraft · from study, not verified

- Engine edits may cross a transient VectorCraft session. Use the original document revision as authority. `plugins-home/docs/redesign/apps/stencilcraft.md:18`
- M · island and bridge analysis. Reuse native contour operations and preview results. `plugins-home/docs/redesign/apps/stencilcraft.md:19`
- L · nesting and cut preparation. Validate mats and job geometry before device access. `plugins-home/docs/redesign/apps/stencilcraft.md:20`

### MailCraft · from study, not verified

- Registry tracks reads, mutations, selection and writing. Mailbox undo has server-side limits. `plugins-home/docs/redesign/apps/mailcraft.md:59` `plugins-home/docs/redesign/apps/mailcraft.md:61`
- M · compose suggestion. Restrict the projection to the current draft. Keep send and permanent deletion outside undo. `plugins-home/docs/redesign/apps/mailcraft.md:62`
- XL · shared panels. Fixed egui panels and a different dependency stack require integration first. `plugins-home/docs/redesign/pair/adapters-workspace.md:45` `plugins-home/docs/redesign/pair/adapters-workspace.md:47`

### NoteCraft · from study, not verified

- Commands operate across notebook, page and tree scopes. `plugins-home/docs/redesign/apps/notecraft.md:17` `plugins-home/docs/redesign/apps/notecraft.md:18`
- L · semantic page edit. Preserve anchors, watcher revisions, page writer and protection checks. `plugins-home/docs/redesign/apps/notecraft.md:20`
- XL · UI replacement. Retain pen and accessibility behavior when changing fixed panels. `plugins-home/docs/redesign/pair/adapters-workspace.md:85` `plugins-home/docs/redesign/pair/adapters-workspace.md:87`

### Craft Anything · from study, not verified

- Startup installs runtime tools. External MCP and import-free Wasm registrations have different evidence boundaries. `plugins-home/docs/redesign/apps/craft-anything.md:31` `plugins-home/docs/redesign/apps/craft-anything.md:33`
- L · local tool. Preserve availability, modality and attributed evidence. Keep external server grants separate. `plugins-home/docs/redesign/apps/craft-anything.md:34`
- L · inspector and console. Keep workbench ownership of fixed panes and qualify the graphics fork. `plugins-home/docs/redesign/pair/adapters-workspace.md:129` `plugins-home/docs/redesign/pair/adapters-workspace.md:133`

## Shared boundaries

### App comparison

Each row condenses the cited app section above. The last column points to its edit boundary.
The parameter column describes domain values. Every CommandSpec above also carries text describing parameters.

| App | Command entry | Undo boundary | Panel seam | Domain parameters | Target identity | Edit evidence |
|---|---|---|---|---|---|---|
| EffectCraft | command_specs | cloned project and merge | DockSpecs | animated Property | item and layer | `plugins-effectcraft/crates/engine/src/session/edit.rs:52` |
| FilmCraft | command_specs | edit_group checkpoint | FilmSpecs | EffectDef and keyframes | clip plus instance needed | `plugins-filmcraft/crates/engine/src/lib.rs:1283` |
| PhotoCraft | installed registry | cloned document | PanelEntry | ParamSpec and filters | document and layer | `plugins-photocraft/crates/engine-core/src/session/execute.rs:291` |
| VectorCraft | command_specs | interaction and history | registered key | optional ParamSchema | NodeId | `plugins-vectorcraft/crates/engine/src/session/edit.rs:185` |
| FigCraft | indexed registry | guarded group | docked plugin tab | AnimProperty and ValueKind | NodeId and tab | `plugins-figcraft/crates/engine/src/session/exec.rs:174` |
| AniCraft | commands | Snapshot | Panel and panel_body | exposure and ease | layer, symbol, element | `plugins-anicraft/crates/engine/src/lib.rs:910` |
| LightCraft | command_specs | reversible operation | Panel and Workspace | DevelopSettings | catalog and photo | `plugins-lightcraft/crates/engine/src/lib.rs:847` |
| MaterialCraft | command_specs | snapshot group | Panel and Workspace | ports and parameters | graph and node | `plugins-materialcraft/crates/engine/src/session.rs:318` |
| TextureCraft | command_specs | conditional edit | Panel and Workspace | channel and FilterDef | set and layer | `plugins-texturecraft/crates/engine/src/session.rs:903` |
| SoundCraft | command_specs | document Arc | Panel and plugin window | f32 and automation | track and slot | `plugins-soundcraft/crates/engine/src/lib.rs:494` |
| DesignCraft | command_specs | outer undo step | panel_body | story and layout | item, page, story | `plugins-designcraft/crates/engine/src/lib.rs:885` |
| WordCraft | Registry | checkpoint and join | PaneArea | proof runs and spans | tab and range | `wordcraft/crates/engine/src/session/run.rs:303` |

- Share owned command descriptions, dynamic lookup, capability checks and typed input validation. Keep native enabled and run functions private.
- Share stage, validate, commit, abort and invalidation semantics. Each engine must supply a tested implementation of failure isolation.
- Share typed panel keys, projection identity and event routing. Keep panel enumeration, native body choice and window activation local.
- Share scalar, enum, group, unit, resource and time schemas. Keep interpolation, exposure semantics, DSP smoothing and color interpretation local.
- Share document identity, generation and stale-handle errors. Preserve each domain's original IDs and remap copies deliberately.
- Version dependencies on the job and saved record. Recheck permission before resolving cached results or publishing output.

### Shared formats at the consuming pins

The constants below were checked in Git at the lockfile revisions as well as against the reference library checkout.
Each path names the shared crate. The local app sections above identify the matching manifest and lock source.

- EffectCraft .ecproj schema 2. The adapter must test the header before typed projection. `plugins-craft-libs/crates/ecproj-format/src/lib.rs:66`
- FilmCraft .fcproj schema 22 derives from migrations through v21_to_v22. Add the next migration once. `plugins-craft-libs/crates/fcproj-format/src/lib.rs:18` `plugins-craft-libs/crates/fcproj-format/src/lib.rs:22`
- PhotoCraft .pcraft manifest version 1. Keep per-tile payloads separate from the provider record. `plugins-craft-libs/crates/pcraft-format/src/lib.rs:52`
- VectorCraft .vectorcraft envelope version 5. Check the document version independently. `plugins-craft-libs/crates/vectorcraft-format/src/lib.rs:52` `plugins-vectorcraft/crates/doc/src/limits.rs:20`
- FigCraft native envelope version 1. Cover flat and archive representations. `plugins-craft-libs/crates/figcraft-format/src/lib.rs:11` `plugins-craft-libs/crates/figcraft-format/src/lib.rs:335`
- AniCraft base envelope 3. The app selects later versions for newer data. `plugins-craft-libs/crates/anicraft-format/src/lib.rs:20` `plugins-anicraft/crates/engine/src/format.rs:27`
- DesignCraft .designcraft version 5. Reject incompatible live behavior before asset compaction. `plugins-craft-libs/crates/designcraft-format/src/lib.rs:17`
- SoundCraft Session supports up to 3. Minimum output version depends on source and instrument features. `plugins-craft-libs/crates/scraft-format/src/session.rs:411` `plugins-craft-libs/crates/scraft-format/src/session.rs:795`
- SoundCraft rejects newer versions. Unmodeled JSON fields still risk loss on typed rewrite. `plugins-craft-libs/crates/scraft-format/src/session.rs:837`
- SoundCraft track, clip, source, bus and marker IDs use a session-wide u64 counter. `plugins-craft-libs/crates/scraft-format/src/ids.rs:1` `plugins-craft-libs/crates/scraft-format/src/ids.rs:16`
- SoundCraft Tool and selected range and tracks belong to saved edit state. Scope UI requests to a session. `plugins-craft-libs/crates/scraft-format/src/session.rs:74` `plugins-craft-libs/crates/scraft-format/src/session.rs:164`
- Insert holds processor ID, scalar parameter map, bypass, preset, optional base64 state and sample reference. Preserve these separately. `plugins-craft-libs/crates/scraft-format/src/mixer.rs:434`
- L · automation lane. Map AutomationPoint to block offsets and resolve the current insert before automation playback. `plugins-craft-libs/crates/scraft-format/src/automation.rs:131` `plugins-craft-libs/crates/scraft-format/src/automation.rs:138`
- Session serialization has a 256 MiB cap. Bound each plugin record as well as their aggregate. `plugins-craft-libs/crates/scraft-format/src/lib.rs:44`

### What the kit should consume from craft-libs

Reference checkout `10b2df659eae`. The API descriptions below apply to that checkout.
A shared version number does not establish binary compatibility. Keep egui, wgpu and app structs behind host code.

- craft pins the egui and winit forks and has check_lockfile. Run it at each supported pin. `plugins-craft-libs/crates/craft/src/egui_fork.rs:6` `plugins-craft-libs/crates/craft/src/egui_fork.rs:36`
- control owns per-launch authentication and loopback window dispatch. Reuse it for tests and explicit app actions. `plugins-craft-libs/crates/control/src/lib.rs:1`
- control-protocol owns request framing and tokens. Keep the guest off the authenticated control connection. `plugins-craft-libs/crates/control-protocol/src/lib.rs:11` `plugins-craft-libs/crates/control-protocol/src/lib.rs:25`
- automation contains actions, agent and UI paths. Give replay its own identity and permissions. `plugins-craft-libs/crates/automation/src/lib.rs:22`
- automation access can inject clicks and focus. Exclude approval, trust and recovery actions from this path. `plugins-craft-libs/crates/automation/src/access.rs:121` `plugins-craft-libs/crates/automation/src/access.rs:133`
- mcp and mcp-server supply protocol policy and stdio tools with schema checks. Expose selected descriptors only. `plugins-craft-libs/crates/mcp/src/lib.rs:35` `plugins-craft-libs/crates/mcp-server/src/lib.rs:1`
- doc provides read-only native inspection, previews and outlines. Use it for dependency discovery before opening. Live edits stay in apps. `plugins-craft-libs/crates/doc/src/lib.rs:2`
- flow converts a reduced paragraph, span and table model to and from wordmodel. Use it for text interchange. Preserve richer data locally. `plugins-craft-libs/crates/flow/src/lib.rs:4` `plugins-craft-libs/crates/flow/src/lib.rs:21`
- format provides version and newer-reader handling. document-bundle supplies ZIP limits and asset packaging. Centralize extension envelopes there. `plugins-craft-libs/crates/format/src/lib.rs:1` `plugins-craft-libs/crates/document-bundle/src/lib.rs:23`
- atomic handles crash-safe replacement. Use staged writes after authorization and final job validation. `plugins-craft-libs/crates/atomic/src/lib.rs:3`
- file-import selects formats and decodes neutral scenes and pixels. Register bounded adapter conversions next to native detection. `plugins-craft-libs/crates/file-import/src/lib.rs:1`
- behavior owns pure interactions and generic Workspace layout, hidden and floating state. Preserve stable contribution keys at reconciliation. `plugins-craft-libs/crates/behavior/src/lib.rs:1` `plugins-craft-libs/crates/behavior/src/dock/workspace.rs:90` `plugins-craft-libs/crates/behavior/src/dock/workspace.rs:501`
- ui-contract AppCatalog indexes command definitions by generation. It rejects context scopes and duplicates. Use a trusted catalog projection. `plugins-craft-libs/crates/ui-contract/src/runtime/commands/mod.rs:74` `plugins-craft-libs/crates/ui-contract/src/runtime/commands/mod.rs:88`
- keymap and menu handle chords, command binding, bars and context rows. Drive all from the same provider generation. `plugins-craft-libs/crates/keymap/src/lib.rs:142` `plugins-craft-libs/crates/menu/src/lib.rs:105`
- ui-panels PanelSpecs supplies metadata and permissions. DockPanels supplies body, footer, content key and group view. Keep host chrome outside the body. `plugins-craft-libs/crates/ui-panels/src/docking/panels.rs:20` `plugins-craft-libs/crates/ui-panels/src/docking/panels.rs:82` `plugins-craft-libs/crates/ui-panels/src/docking/panels.rs:101`
- ui-patterns PaneArea supports pane-style hosts. Share lifecycle and focus behavior with docked views. `plugins-craft-libs/crates/ui-patterns/src/patterns/dock/panes.rs:662`
- ui-shell owns AppShell and the entry point. ui-canvas owns tool host and rulers. Produce bounded drawing operations inside those surfaces. `plugins-craft-libs/crates/ui-shell/src/lib.rs:3` `plugins-craft-libs/crates/ui-canvas/src/lib.rs:3`
- theme supplies semantic colors and contrast primitives. Export tokens and scale through the SDK. `plugins-craft-libs/crates/theme/src/lib.rs:2`
- time and timeline supply exact ticks, frame rates, playback and caching. Convert app time explicitly. `plugins-craft-libs/crates/time/src/lib.rs:32` `plugins-craft-libs/crates/timeline/src/lib.rs:1`
- frame represents compositor and display storage including planar video. Require explicit matrix, transfer, range and alpha in each negotiated view. `plugins-craft-libs/crates/frame/src/lib.rs:3` `plugins-craft-libs/crates/frame/src/lib.rs:104`
- texture uses shared linear grayscale or RGBA f32 planes and retains nonfinite samples. Validate publication against the actual host contract. `plugins-craft-libs/crates/texture/src/lib.rs:3`
- gpu supplies job and provider abstractions. Keep queues, devices and staging resources under host control. `plugins-craft-libs/crates/gpu/src/lib.rs:1`
- audio and audio-dsp provide codecs and DSP primitives. Keep plugin deadlines and graph routing in the audio adapter. `plugins-craft-libs/crates/audio/src/lib.rs:46` `plugins-craft-libs/crates/audio-dsp/src/lib.rs:1`
- wasm inspects modules without executing them. Keep execution, metering and revocation in the kit. `plugins-craft-libs/crates/wasm/src/lib.rs:4`
- web-host carries page messages, files and popups. Route browser results to matching requests only. `plugins-craft-libs/crates/web-host/src/lib.rs:1` `plugins-craft-libs/crates/web-host/src/lib.rs:63`

### Changes to make once in craft-libs

These are proposals for generic host behavior. Keep package discovery, guest ABI, permissions, runtime selection and provider lifetime in the kit.

1. Extend command and menu projection with one generation-aware, owned contribution set. Detect duplicate IDs and reject collisions before publishing.
2. Carry input origin through control, automation, accessible actions, keyboard forwarding and modal routing. Require trusted physical confirmation for sensitive host transitions.
3. Support a persistent foreign panel key and inert missing-body state in dock and pane reconciliation. Preserve hidden and floating locations.
4. Add a common body switch with explicit restore, focus return, capture release, clipping, accessibility and retained native chrome.
5. Separate display projection from intent delivery. Deduplicate activation across layout measurement, repeated passes, native floats and stale worker completions.
6. Provide an invalidation key combining layout, view, theme, selection, provider and preview revisions. Allow hidden projections to stay dormant.
7. Supply shared bounded document record codecs, opaque round trips and newer-reader refusal. Each native format still chooses a version and migration.
8. Expose header-only dependency inspection through doc. Handle recovery, embedded projects, templates and previews without executing guest code.
9. Add shared typed surface conversion checks for stride, origin, channel layout, alpha, precision, color, time and tile halo. Keep GPU handles opaque.
10. Supply atomic staged sink primitives with cancellation, no-publication-on-error and explicit multi-file manifests. Each app must register every sink.
11. Add reusable conformance fixtures for repeat dispatch, lost focus, provider removal, stale completions, cache invalidation, version rejection and denied publication.
12. Gate each consumer on the actual locked dependency set. Changes reach an app only after its pin is updated and its adapter passes the fixtures.

### Relative adapter cost

This ranking estimates the first useful domain implementation including editing, UI and persistence. It excludes publication and legacy retirement.
References identify the main cost driver. No elapsed-time estimate is implied. The grades above still apply to individual capabilities.

| Rank | Host | First useful scope | Dominant extra work |
|---|---|---|---|
| 1 | WordCraft | Offline checker | Range remapping after edits. `wordcraft/crates/layout/src/para/proof.rs:104` |
| 2 | LightCraft | Catalog review and develop recipe | Keep file moves out of the atomic subset. `plugins-lightcraft/crates/engine/src/lib.rs:845` |
| 3 | AniCraft | Authoring action and ease | Retain exposure and symbol timing. `plugins-anicraft/crates/doc/src/eval.rs:859` |
| 4 | DesignCraft | Preflight and text suggestion | Isolate failed edits before reflow. `plugins-designcraft/crates/engine/src/lib.rs:885` |
| 5 | FigCraft | Selection command and panel | Normalize edits before live synchronization. `plugins-figcraft/crates/engine/src/session/exec.rs:184` |
| 6 | VectorCraft | Object tool and Appearance section | Coordinate interactions and dynamic panel lifecycle. `plugins-vectorcraft/crates/ui-egui/src/panels/plugin_panel.rs:385` |
| 7 | PhotoCraft | Masked smart filter | Tiled evaluation, scratch errors and staged caches. `plugins-photocraft/crates/engine-core/src/session/execute.rs:323` |
| 8 | MaterialCraft | Procedural graph node | Scheduler, digest and graph instance parity. `plugins-materialcraft/crates/eval/src/branch_schedule.rs:110` |
| 9 | EffectCraft | Animated layer effect | Replace static resolution and block missing final effects. `plugins-effectcraft/crates/render/src/pipeline.rs:912` |
| 10 | FilmCraft | Clip effect and transition | Multiple rendering paths, source handles and output queues. `plugins-filmcraft/crates/export/src/pipeline.rs:288` |
| 11 | TextureCraft | Painted channel and live filter | Synchronize sparse pixels, GPU work, bake and flatten. `plugins-texturecraft/crates/compose/src/eval.rs:4723` |
| 12 | SoundCraft | Insert and instrument | Meet callback deadlines while preserving state and offline processing. `plugins-soundcraft/crates/dsp/src/lib.rs:195` |

### First decisions to test

- Keep the proposed EffectCraft and FilmCraft pair first for image evaluation. One package should survive reload, time changes, warm caches and direct still export in both.
- Pair WordCraft and DesignCraft for read-only suggestions, then prove rollback on a deliberately failed second change.
- For every host, remove an approved provider after preview and before final output. Require no silent substitution and no published partial output.
- Prove a dormant standalone panel, an inspector extension and a user-selected replacement across disable, relaunch and missing-provider restore.
- Record actual command totals and runtime export coverage separately from this source inventory. Treat unknown-field survival as unproved until round-trip fixtures pass.
