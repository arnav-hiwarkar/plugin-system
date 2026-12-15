# Run three bundled plugins on the local forks

Window requested by Ash on 15 December 2026, 14:28 UTC through 16 December 00:28 UTC. Stop earlier on completion or cancellation. Work in the existing plugin-system branches, one writer per repo. No pushes, installs, CI or broad tests. Keep this page short. Update the current state in place as work lands.

## What counts

An artist can find each plugin in the app, see a result on their content, cancel unchanged or explicitly apply one native undoable edit. Reject stale selections and unsupported inputs with a useful reason. Report anything that needs a real editor walk separately. Compile checks alone cannot prove the interaction. Keep the common operations in the kit. App code supplies the native data, selection lifetime, controls and history.

These are bundled, trusted reference operations. Imported Glow packages remain Off after receipt comparison. External code cannot run via this path. Keep the isolated Wasmtime tile example outside all editors. The [nine workloads](NINE.md) include six more experiments. The [roadmap](ARCH.md) and [coverage list](coverage/coverage-summary.md) are proposals beyond the signed first picture.

## Current work · 14:32 UTC

| Repo | Working base | Outstanding work |
|---|---|---|
| plugins-craft-extensions | 7963c95. Nine CPU kernels, reusable brush packs, shared package decoder and receipt state. Separate Wasmtime tile example. | Parent owns common implementation. Remove size or workflow obstacles found by the three integrations. |
| plugins-effectcraft | 212e73e0a. Legacy removal and shared review in progress with one Opus writer. | After its completion, pin review to the same kit revision, then assign Beacon. Follow a bright point, preview a masked bloom, commit through native history. |
| plugins-filmcraft | 2e929ce6. Obsolete preference removed. Shared review and preference checks passed. | Astra owns Dialogue. Use synchronized speaker energy to propose angle changes, keep master audio intact and commit one timeline edit. |
| plugins-photocraft | 34d65eac3. Legacy loader removed. Shared review checks passed. | Opus owns Portrait. Brush or selection masks, adjustable tone and detail, reversible native output. |

Do not duplicate writers or refill finished seats. When an editor is free, inspect the actual diff and any unverified reports. Pin the kit first. Check the changed engine and desktop entry point, resolve concrete errors, and produce local runnable development binaries when ready. Keep user documents and installed betas untouched during checks. Document the entry, example input, limits and result for each app. Preserve unrelated changes. Never claim a visual check without one.

## Local dependencies

Use the same git URL and exact revision for all the app's shared crates. Initial pin 065f8654d5e67e97f479fb93b95c87c197f82bd0 exists locally only. For a fresh resolution point just that dependency to this checkout for the duration of the command. Run from the workspace root before changing into an app.

```sh
export RUSTUP_TOOLCHAIN=stable CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_LFS_SKIP_SMUDGE=1
export CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 RAYON_NUM_THREADS=4
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$PWD/plugins-craft-extensions.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/arnav-hiwarkar/plugins-craft-extensions
slot="$HOME/Projects/plugins/wt/bin/cslot"
```

Use `"$slot" cargo check --offline --locked -p <target>` once the lock is updated. First resolution for a new pin needs the temporary override above and a writable lockfile. Stage named paths only. Fresh clones need the matching local kit commit until publication is authorized.
