# Run three bundled plugins on the local forks

Owner handoff on 15 December 2026 at 14:42 UTC. New Mac T3 orchestrator owns development through 16 December 00:42 UTC (06:12 IST), or earlier completion or cancellation. The previous development timer is disabled. Existing plugin-system branches, one writer per repo. No pushes, installs, builds, tests, cargo run, --tests, CI or windowed launches on this pass. Tiny warm compile checks, formatting, static reasoning, metadata and diffs only. Defer building and testing until Ash's next phase. Keep this page short and update in place.

## What counts

An artist can find each plugin in the app, see a result on their content, cancel unchanged or explicitly apply one native undoable edit. Reject stale selections and unsupported inputs with a useful reason. Report anything that needs a real editor walk separately. Compile checks alone cannot prove the interaction. Keep the common operations in the kit. App code supplies the native data, selection lifetime, controls and history.

These are bundled, trusted reference operations. Imported Glow packages remain Off after receipt comparison. External code cannot run via this path. Keep the isolated Wasmtime tile example outside all editors. The [nine workloads](NINE.md) include six more experiments. The [roadmap](ARCH.md) and [coverage list](coverage/coverage-summary.md) are proposals beyond the signed first picture.

## State transferred · 14:42 UTC

| Repo | Local HEAD | What is in source |
|---|---|---|
| plugins-craft-extensions | 269d937 on Mac and Archbox | Shared review, reference codec, three real files in examples/reference/, CLI reference export and inspect, nine CPU workloads, brush packs, isolated Wasmtime tile experiment. See docs/plugin-author-path.md. |
| plugins-effectcraft | 9c9bebe27 | Old loader, library, helpers and startup paths removed. Generate → Beacon uses the kit's manual or highlight-following lens light. Native controls. No mask yet. Nonlinear colour conversion copies the entire frame. |
| plugins-filmcraft | 3103c45a | Old setting removed. Clip → Multi-Camera → Dialogue reviews and edits proposed cuts. Two synchronized cameras with embedded mics, 48 kHz sequence, 0.5–600 s. Kit detector streams windows. Master is untouched. |
| plugins-photocraft | 9bead524b | Old loader removed. Filter → Plugins → Portrait Retouch uses selection or Quick Mask, pressure presets via command, preview and one undo path. RGB8 only. Alpha-weighted blur, 8192 side and 24 Mi pixel cap. |

All prior delegates finished. The three apps resolve the same local kit revision via their lockfiles. Warm kit lab and CLI compile checks passed. The three artifact hashes matched Archbox. The latest adapters, UI, save/reopen, undo and performance remain unverified. Do not claim installed parity.

## First work for the new owner

1. Close the gap between the files and the editors. Today each .craftplugin identifies a trusted built-in operation and host. Review is Off. The existing UI calls compiled-in algorithms independently. Give the kit one small typed path from validated bytes through host/capability checks, explicit consent and target binding to invocation. Give all three apps a real user-facing package entry and keep their own history and data access. No executable fallback.
2. Extend by working examples. Prove a creator can change a useful operation or package without editing all the apps. Keep the simple path for presets and a separate versioned, bounded custom compute path. Use the tile experiment as evidence, never grant an arbitrary module editor access. Keep 3D possible through small primitives before building helpers.
3. Address material issues in these paths only. Review stale selection and data after undo or switching, colour, cancellation, large input costs, menu discovery and failure messages. Keep design short and code first. See NINE.md, ARCH.md, START.md and LIMITS.md on demand. Preserve dissent and any unresolved permissions. Report remaining post-window checks.

## Local dependencies

Use the same git URL and exact revision for all the app's shared crates. Initial pin 269d937cb684d91b68d30d4083d870745d29ad32 exists locally only. For a fresh resolution point just that dependency to this checkout for the duration of the command. Run from the workspace root before changing into an app.

```sh
export RUSTUP_TOOLCHAIN=stable CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_LFS_SKIP_SMUDGE=1
export CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 RAYON_NUM_THREADS=4
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$PWD/plugins-craft-extensions.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/arnav-hiwarkar/plugins-craft-extensions
slot="$HOME/Projects/plugins/wt/bin/cslot"
```

For tiny warm library checks only, use `"$slot" cargo check --offline --locked --lib -p <target>`. Check pins without compilation via `cargo tree --offline --locked -p craft-plugin-review --depth 0`. First resolution for a new pin needs the temporary override above and a writable lockfile. Stage named paths only. Fresh clones need the matching local kit commit until publication is authorized.
