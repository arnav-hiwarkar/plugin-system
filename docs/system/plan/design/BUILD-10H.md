# Phase 1 · local code handoff

15 December 2026. Development began at 14:42 UTC. Ash reserved builds, test execution, CI and editor launches for a later phase. No install, signing, distribution or push. Active through 16 December 00:42 UTC at Ash’s request. This is a checkpoint. Runtime qualification is open.

## Matching Mac and Archbox branches

All repositories use `plugin-system`. The starting revisions are the Mac handoff. Use the two endpoints with `git log --reverse <start>..<head>` inside the named repo for every intermediate commit. FilmCraft's first consent change `36f794533` came from Archbox. Named bundles carried the changes in both directions by fast-forward.

| Repository | Start | Local HEAD | Scope |
|---|---|---|---|
| plugins-craft-extensions | 269d937 | `2dc42069a36f8484c4e2c0f1b73ede1b1b090172` | Reader, writer, SDK, Studio, grants, kernels and examples |
| plugins-effectcraft | 9c9bebe27 | `d956e3e2ab6b6f449c6d552b157951ae14c30caf` | Beacon, embedded Grade, Formation and Drift |
| plugins-filmcraft | 3103c45a | `f19c6e6769badfcc8ca3c7db628201c51214e754` | Dialogue shot list, project LUT and Pulse keys |
| plugins-photocraft | 9bead524b | `a7cf811fca31278373285c08b6a2b570f87e628d` | Portrait, Grade, optional raster copies and sparse Mend layers |

## Author and use

The standalone native editor is in `plugins-craft-extensions/studio/` with a separate manifest, lockfile and [usage guide](../../../../../plugins-craft-extensions/studio/README.md). Choose a starter, edit the defaults or program, inspect a synthetic sample, save source and export. Studio includes a brush pack editor and a faceted Formation preview with an orbit control. Use Templates to choose any of the twenty-two examples. Edit blocks connects earlier outputs, editable RGB pickers and sliders, previews a valid edit and keeps or cancels the whole program. Forked axis sliders need Edit JSON. Draw curve generates six Mix operations for editable paths or palettes. Open a .cube for a neutral Grade or attach one before an existing program. Studio and craft-ext export baked cubes. The Dusk template and cube reader are author additions after runtime pin e01dd33. No desktop launch or compilation yet.

See `plugins-craft-extensions/docs/plugin-author-path.md` for editable JSON, the typed Rust author API and field semantics. After the build phase, use `craft-ext new portrait --id studio.example.cool --controls`, edit the JSON, run `craft-ext pack studio.example.cool.json` and `craft-ext inspect studio.example.cool.craftplugin`. Substitute `beacon`, `dialogue` `mend`, `formation`, `drift` or `pulse` for another adapter, or `grade` for all three. Use `craft-ext templates` and `craft-ext from Copper --id studio.example.copperlook` to start from a particular example. Use `craft-ext guide` for operators, `fork` for editable package copies and `pack --revision` for distinct output names.

The kit holds the eight reference files in `examples/reference/` and twenty-two source/package pairs in `examples/recipes/`. Append `.craftplugin` to each name below. All 30 SHA-256 hashes match across machines. The new files were assembled as stored archives from their declarations while running the CLI was on hold. Reproduce them with the CLI before relying on byte identity with the writer.

| Editor | Select and open | Bundled · preset · field | Review before Apply |
|---|---|---|---|
| EffectCraft | One active, unlocked visible layer. Effect → Plugin Package… | Beacon · Arctic · Orbit · Pendulum · Shade | Adjust the light and wait for the private frame. Orbit needs two frames and bakes 65 position and brightness samples as native keys. |
| EffectCraft | Same picker in an existing Advanced 3D composition. | Formation · Helix · Scatter · Bridge | Review the solid count and type. Adjust depth, twist or path and inspect the composition frame. One edit adds a block of native primitive layers with the anchor’s time span. |
| EffectCraft | Same picker on a visible layer at least two frames long. | Drift · Fireflies | Inspect particles over opaque pixels. Apply bakes age, size and intensity into native controls. Varying channels get keys. |
| FilmCraft | One normal-speed Rec.709 video clip under the playhead. Clip → Color Grade Plugin… | Pulse · Lantern | Start with 3–360 source-rate frames without transitions or effects. Inspect the exposure curve and shot breaks. Apply adds native exposure keys. |
| FilmCraft | A normal-speed multicam video clip without transitions in a 48 kHz sequence. Clip → Multi-Camera → Dialogue… | Dialogue · Roundtable · Interview · Crosstalk | Show two cameras with aligned continuous embedded microphones, 0.5–600 seconds of overlap and at least the configured hold. Review timecoded shots and change cameras. The picture edit keeps the master audio. |
| PhotoCraft | Select pixels on an unlocked RGB8 raster layer. Exit Quick Mask first. Filter → Plugins → Plugin Package… | Portrait · Texture · Moon · Prism · Newsprint | Adjust controls and choose Preview. Paint on that image to restrict the mask, then Preview again. Apply uses the retained full-resolution result and preserves opacity. |
| PhotoCraft | Same picker. Select an opaque repair area plus surroundings on a plain, visible root layer. | Mend · Dust | Preview, paint damage, preview again and inspect the close-up. Apply inserts a new raster layer above the original. |
| All three | Same EffectCraft or PhotoCraft picker. FilmCraft uses Clip → Color Grade Plugin… on a selected Rec.709 clip at the playhead. | Grade · Harbor · Copper · Tritone · Cove · Dusk | Adjust recipe sliders, preview, then adopt one layer effect, project LUT and clip effect, or selected RGB pixels respectively. |

Grade uses a bounded 17³ display RGB table. EffectCraft accepts simple unmanaged, sRGB and Rec.709 working spaces with hard clipping. FilmCraft requires standard Rec.709. PhotoCraft processes numeric RGB8 under the selection. Color equivalence, LUT persistence and interpolation need native checks.

Choose the bundled file explicitly or open a local file. Review its identity, permission and target while Off. Enable in the editor for this target only. Cancel discards the private result. Apply consumes the grant inside the native edit path. Undo to remove that edit. After an error, stale selection, edit, undo or reimport, reopen and review again. PhotoCraft offers Apply to a new raster copy on a plain, unlinked layer before Enable. That option hides the original. Show original pixels compares both previews. Saving uses native project properties, timeline spans or pixels. No package grant is serialized. Portrait is excluded from Actions playback. Existing native Beacons can still be copied.

## Decisions and limits

- Recipe API 1.12 supports author IDs and versioned settings, brush resources and finite three-component math. New compositions can use projections, lighting or conditional microphone rules without editor code changes. New kinds of native data or edits still need an adapter. Embedded Grade tables, fields v2 and RGB pickers require explicit adapter capabilities. Author tools accept normalized red-fastest SDR cubes with edges of 2–65. Resampling to 17³ and 16-bit channels can lose fine detail. Tritone combines three editable colors and two sliders. Dialogue takes numeric controls only. The compiler keeps the original v1 math on legacy programs. Each app selects its native workload and the shared Grade adapter. Formation uses bounded solid instances. External geometry, textures and camera access remain out of scope. The other [lab workloads](NINE.md) remain experiments.
- A digest identifies bytes only. Glow remains receipt-only. There is no installation, arbitrary code or network permission. Keep the import-free Wasmtime experiment separate pending process isolation, resource accounting and cancellation decisions.
- Desktop worker admission is bounded. Some native work can finish after Cancel. Beacon previews one scaled CPU frame. Shade accepts a static layer-relative holdout painted on a separate 256-sample grid. EffectCraft declines pressure-required packs. Dialogue previews a shot list and uses the editor's observed media generation. On-disk changes need native refresh. Portrait works within 8192 pixels per side, 24 Mi pixels and a field work limit. Portrait and Grade may retain up to 32 MiB of input, selection and low-band data for another preview inside the same grant. Web preview can block. Latency, memory, localization and recovery need editor verification.
- Warm kit checks ended at e179b6c. Subsequent work has only formatting, diff review, package hashes and local Cargo feature resolution. The Mac dependency trees select the requested workloads for each editor. Cargo reports existing unused dependency patches. No editor compilation, test results, measured performance or coverage credit in this pass.

## Verification only when Ash authorizes it

1. Resolve the local kit as below. Build the kit CLI and Studio separately. Recreate Dusk from its .cube, replace and detach a table, check red-fastest ordering on all three editors and reject malformed cube headers, samples, domains and sizes. Exercise Draw curve on Bridge and Cove, switch to blocks, reconnect after insert or reorder, cancel and undo, v2 refusal on older adapters, constant chains and partial rows, starter creation, invalid source, fork, slider edits, saving, reload and matching package bytes in both tools. Run targeted SDK, review, field, brush and lab checks and tests. Pack copies of all twenty-two JSON files into an empty directory. Compare them with the committed examples, inspect all 30 and reject malformed, mismatched and over-budget inputs.
2. Check and build each engine, UI and desktop target on the intended machine. Run the focused engine and adapter tests. Exercise cancellation during work, a second identical import, wrong host, selection A → B → A, playhead round trips during review and after Enable, Selection Follows Playhead, composition switching and synchronized views, Undo and Redo, document switch, automated input and failed reads. Require no write and no history step on refusal.
3. Walk the three menus with real projects. Compare preview and adopted result, check one Undo and Redo, save and reopen without the package, then verify fresh consent. Review Tritone on all three editors, including edited picker values, reset and a fresh preview after changes. Check the same pressure-independent brush pack in Shade and Portrait, scaled offsets and Holdout Strength, nonlinear color and animated keys, media refresh and audio continuity, transparent edges and pressure. Scrub particles forward and backward across the one-second checkpoints. Inspect exposure at cuts, missing frames and dark frames. Change brush, gain and radius across the PhotoCraft reuse threshold. Compare staged pixels with a fresh render, verify copy visibility and undo, and check spill errors. Exercise crash recovery separately.
4. Profile representative large inputs on both machines. Record peak memory, latency and cancellation delay before extending the capability set. Keep [coverage](coverage/coverage-summary.md) and [roadmap](ARCH.md) claims separate from source progress.

## Local dependencies

Use the same git URL and exact revision for all the app's shared crates. The pin e01dd33eb4310bc3b96bbe17b1ec52ec57f49578 exists locally only. For a fresh resolution point just that dependency to this checkout for the duration of the command. Run from the workspace root before changing into an app.

```sh
export RUSTUP_TOOLCHAIN=stable CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_LFS_SKIP_SMUDGE=1
export CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 RAYON_NUM_THREADS=4
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$PWD/plugins-craft-extensions.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/arnav-hiwarkar/plugins-craft-extensions
slot="$HOME/Projects/plugins/wt/bin/cslot"
```

For tiny warm library checks only, use `"$slot" cargo check --offline --locked --lib -p <target>`. Check pins without compilation via `cargo tree --offline --locked -p craft-plugin-review --depth 0`. First resolution for a new pin needs the temporary override above and a writable lockfile. Stage named paths only. Fresh clones need the matching local kit commit until publication is authorized.
