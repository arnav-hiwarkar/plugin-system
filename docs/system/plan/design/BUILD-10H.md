# Phase 1 · local code handoff

15 December 2026. Development began at 14:42 UTC. Ash reserved builds, test execution, CI and editor launches for a later phase. No install, signing, distribution or push. Active through 16 December 00:42 UTC at Ash’s request. This is a checkpoint. Runtime qualification is open.

## Matching Mac and Archbox branches

All repositories use `plugin-system`. The starting revisions are the Mac handoff. Use the two endpoints with `git log --reverse <start>..<head>` inside the named repo for every intermediate commit. FilmCraft's first consent change `36f794533` came from Archbox. Named bundles carried the changes in both directions by fast-forward.

| Repository | Start | Local HEAD | Scope |
|---|---|---|---|
| plugins-craft-extensions | 269d937 | `febfd893822c82ee3c0846b3bb7455a954fe4249` | Reader, writer, SDK, permissions, cancellation, computation and examples |
| plugins-effectcraft | 9c9bebe27 | `358165940186e35c33056bb310a9cfe5cb7117da` | Beacon animation and embedded layer LUT |
| plugins-filmcraft | 3103c45a | `deda0b30b9b414eb48399c0b7c75923fe14b5ca8` | Dialogue shot list and project LUT |
| plugins-photocraft | 9bead524b | `840455950171b9cdd0220b3b8226126acc95cfa3` | Portrait, pressure painting and grade on RGB8 tiles |

## Author and use

See `plugins-craft-extensions/docs/plugin-author-path.md` for editable JSON, the typed Rust author API and field semantics. After the build phase, use `craft-ext new portrait --id studio.example.cool --controls`, edit the JSON, run `craft-ext pack studio.example.cool.json` and `craft-ext inspect studio.example.cool.craftplugin`. Substitute `beacon` or `dialogue` for another adapter, or `grade` for all three. Use `craft-ext guide` for operators, `fork` for editable package copies and `pack --revision` for distinct output names.

The kit holds the four reference files in `examples/reference/` and ten source/package pairs in `examples/recipes/`. Append `.craftplugin` to each name below. All 14 SHA-256 hashes match across machines. The new files were assembled as stored archives from their declarations while running the CLI was on hold. Reproduce them with the CLI before relying on byte identity with the writer.

| Editor | Select and open | Bundled · preset · field | Review before Apply |
|---|---|---|---|
| EffectCraft | One active, unlocked visible layer. Effect → Plugin Package… | Beacon · Arctic · Orbit · Pendulum | Adjust the light and wait for the private frame. Orbit needs two frames and bakes 65 position and brightness samples as native keys. |
| FilmCraft | A normal-speed multicam video clip without transitions in a 48 kHz sequence. Clip → Multi-Camera → Dialogue… | Dialogue · Roundtable · Interview · Crosstalk | Show two cameras with aligned continuous embedded microphones, 0.5–600 seconds of overlap and at least the configured hold. Review timecoded shots and change cameras. The picture edit keeps the master audio. |
| PhotoCraft | Select pixels on an unlocked RGB8 raster layer. Exit Quick Mask first. Filter → Plugins → Portrait Retouch or Color Grade… | Portrait · Texture · Moon · Prism | Adjust controls and choose Preview. Paint on that image to restrict the mask, then Preview again. Apply uses the retained full-resolution result and preserves opacity. |
| All three | Same EffectCraft or PhotoCraft picker. FilmCraft uses Clip → Color Grade Plugin… on a selected Rec.709 clip at the playhead. | Grade · Harbor | Adjust recipe sliders, preview, then adopt one layer effect, project LUT and clip effect, or selected RGB pixels respectively. |

Grade uses a bounded 17³ display RGB table. EffectCraft accepts simple unmanaged, sRGB and Rec.709 working spaces with hard clipping. FilmCraft requires standard Rec.709. PhotoCraft processes numeric RGB8 under the selection. Color equivalence, LUT persistence and interpolation need native checks.

Choose the bundled file explicitly or open a local file. Review its identity, permission and target while Off. Enable in the editor for this target only. Cancel discards the private result. Apply consumes the grant inside the native edit path. Undo to remove that edit. After an error, stale selection, edit, undo or reimport, reopen and review again. Saving uses native project properties, timeline spans or pixels. No package grant is serialized. Portrait is excluded from Actions playback. Existing native Beacons can still be copied.

## Decisions and limits

- Recipe API 1.4 supports author IDs and versioned settings, brush resources and finite three-component math. New compositions can use projections, lighting or conditional microphone rules without editor code changes. New kinds of native data or edits still need an adapter. Each app selects its native workload and the shared Grade adapter. The other [lab workloads](NINE.md) remain experiments.
- A digest identifies bytes only. Glow remains receipt-only. There is no installation, arbitrary code or network permission. Keep the import-free Wasmtime experiment separate pending process isolation, resource accounting and cancellation decisions.
- Desktop worker admission is bounded. Some native work can finish after Cancel. Beacon previews one scaled CPU frame, without a dedicated holdout mask. Dialogue previews a shot list and uses the editor's observed media generation. On-disk changes need native refresh. Portrait works within 8192 pixels per side, 24 Mi pixels and a field work limit. Web preview can block. Latency, memory, localization and recovery need editor verification.
- Warm kit checks ended at e179b6c. Subsequent work has only formatting, diff review, package hashes and local Cargo feature resolution. The Mac dependency trees select the requested workloads for each editor. Cargo reports existing unused dependency patches. No editor compilation, test results, measured performance or coverage credit in this pass.

## Verification only when Ash authorizes it

1. Resolve the local kit as below. Build the kit CLI. Run targeted SDK, review, field, brush and lab checks and tests. Pack copies of all ten JSON files into an empty directory. Compare them with the committed examples, inspect all 14 and reject malformed, mismatched and over-budget inputs.
2. Check and build each engine, UI and desktop target on the intended machine. Run the focused engine and adapter tests. Exercise cancellation during work, a second identical import, wrong host, selection A → B → A, Undo and Redo, document switch, automated input and failed reads. Require no write and no history step on refusal.
3. Walk the three menus with real projects. Compare preview and adopted result, check one Undo and Redo, save and reopen without the package, then verify fresh consent. Check nonlinear color and animated keys, media refresh and audio continuity, transparent edges and pressure. Exercise crash recovery separately.
4. Profile representative large inputs on both machines. Record peak memory, latency and cancellation delay before extending the capability set. Keep [coverage](coverage/coverage-summary.md) and [roadmap](ARCH.md) claims separate from source progress.

## Local dependencies

Use the same git URL and exact revision for all the app's shared crates. The pin febfd893822c82ee3c0846b3bb7455a954fe4249 exists locally only. For a fresh resolution point just that dependency to this checkout for the duration of the command. Run from the workspace root before changing into an app.

```sh
export RUSTUP_TOOLCHAIN=stable CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_LFS_SKIP_SMUDGE=1
export CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 RAYON_NUM_THREADS=4
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$PWD/plugins-craft-extensions.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/arnav-hiwarkar/plugins-craft-extensions
slot="$HOME/Projects/plugins/wt/bin/cslot"
```

For tiny warm library checks only, use `"$slot" cargo check --offline --locked --lib -p <target>`. Check pins without compilation via `cargo tree --offline --locked -p craft-plugin-review --depth 0`. First resolution for a new pin needs the temporary override above and a writable lockfile. Stage named paths only. Fresh clones need the matching local kit commit until publication is authorized.
