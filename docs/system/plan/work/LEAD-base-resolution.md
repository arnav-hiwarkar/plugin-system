# Lead · Base dependency resolution for both video hosts

13 December 2026, 13:24–13:27 UTC. Continues [W10](W10-base.md) and [N2](N2-writer-path.md#base-replay).

**measured** · Both app graphs resolve under their exact locks. Nothing was built and no build script ran.

| App | Commit | `Cargo.lock` SHA-256 | Packages in metadata | Exit |
|---|---|---|---:|---:|
| EffectCraft | `c365cc90aa69966e73eee78e0e95263078dd5b40` | `1972fff93af308127856a5873b9a3961131e73b8c3c4502bd9d8eb558bcd0698` | 1,398 | 0 |
| FilmCraft | `05825bc05f5a007b2925fc7d830aa86eacabacdc` | `c5905ee34d33e70fe19d4e6118e64964e77c9e17af1a23db45ce3868e3e0b4a7` | 1,502 | 0 |

Cargo 1.99.1 (`5f94df478`), target `x86_64-unknown-linux-gnu`. Both worktrees had no changed files afterwards. `--locked` refuses any lock change, so the lock hashes above are the inputs.

## Steps

1. Copied N2's isolated homes (`~/.cache/n2-1213/{ec,fc}-cargo`) to `~/.cache/lead-1213/base/`. They already held the exact `cpal` commit and the local `craft-ai-integrations` import.
2. FilmCraft's egui fork: N2's object-list import from `work/main/egui` lacked 86 blobs, and a shallow fetch into that partial database failed (`remote did not send all necessary objects`). A fetch into a fresh bare repository succeeded and left 0 missing blobs:

```sh
git init -q --bare "$fresh"
GIT_TERMINAL_PROMPT=0 GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_ALLOW_PROTOCOL=https \
  git -C "$fresh" -c credential.helper= -c core.hooksPath=/dev/null \
  fetch --no-tags --depth=1 https://github.com/storytold/egui.git \
  c4550042e06a4bb43b2c453464b21e247e295dff:refs/proof/full
```

   The fresh database replaced `fc-cargo/git/db/egui-057e9a0485eda407`. The partial one is kept beside it as `egui-partial-n2`.
3. For each app, from the workspace root:

```sh
CARGO_HOME="$L/$lane-cargo" TMPDIR="$L/tmp" timeout 10m \
  cargo metadata --manifest-path "$manifest" --locked --format-version 1 \
  --filter-platform x86_64-unknown-linux-gnu > "$L/logs/$lane.json"
```

   Network was allowed, so Cargo fetched the locked registry entries it lacked, including `pulseaudio 0.3.2` for EffectCraft. Logs show 4 downloads for EffectCraft and 52 for FilmCraft, each checked against the lock checksum.

## What this does and does not close

- Closes the dependency half of Base for the clean pins. A later offline replay can use these two homes (1.9 GB and 1.8 GB).
- Does not link the kit. Neither app lock contains the kit today ([W08](W08-allocation.md)). W10 resolved a minimal consumer of the canonical kit URL at `7c9c70be34e1`. The adapter branches still need their own locked resolution once they add the dependency.
- Does not compile or run anything. E0 still needs the proof driver and fixture from N2.

Learning carried from N2's dropped wrap-up commit (brain `d88da58`): a Git commit and tree can be present enough to seed Cargo's database yet fail checkout on missing blobs. Check every blob of the exact tree with `ls-tree -r --object-only | cat-file --batch-check`, and fetch into a fresh bare repository rather than a partial one.
