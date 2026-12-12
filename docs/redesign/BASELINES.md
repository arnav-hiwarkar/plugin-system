# Clean baselines and previous work

Captured 12 December 2026. The workspace contains local Git worktrees. In each row below, local `main`, `storytold/main` and the checked-out project branch `plugin-system` pointed to the **same commit** at capture. Each previous fork main is an ancestor of that commit. Ahead counts below count commits reachable from Storytold main and missing from the old fork main. These are snapshots, not a background sync.

| Local repository | Archived fork main | Archived project | Upstream additions | Storytold main at fetch |
|---|---|---|---:|---|
| plugins-anicraft | e1e212f05b9b | e1e212f05b9b | 280 | 3466648aa8061c1be02d08f400b600b4163254fd |
| plugins-craft-extensions | 7c9c70be34e1 | 68bd8c3e27f5 | 0 | 7c9c70be34e13d9c14508b7bc746feee00eecd9f |
| plugins-craft-launcher | 8ae67ab4a171 | 2be53f12b606 | 738 | 86c8b48510cf2ad6f0aa4aa1aaab93e13fd9cd32 |
| plugins-craft-libs | 481e96b831f7 | 481e96b831f7 | 9149 | 10b2df659eae8a3be83c52cd13114c821bfb8873 |
| plugins-designcraft | abd40399574a | abd40399574a | 1344 | 3352c3c78dcbc194b4d59640c127bb1270b41b60 |
| plugins-effectcraft | 143a8357dac3 | fd39adc29334 | 876 | c365cc90aa69966e73eee78e0e95263078dd5b40 |
| plugins-figcraft | 072194e23c1a | 072194e23c1a | 1561 | 3edf3755897f43165a997b715e1c8bc99f77027e |
| plugins-filmcraft | d409bd8a87f7 | d409bd8a87f7 | 2733 | 05825bc05f5a007b2925fc7d830aa86eacabacdc |
| plugins-lightcraft | 8f9273f513ce | 8f9273f513ce | 1431 | 97d2fe48064c27e2b1fd0075234a65242e20b5c9 |
| plugins-materialcraft | e78378a6e8c0 | e78378a6e8c0 | 449 | 66008fcf601feea8c2913f68875b58180c5b115a |
| plugins-photocraft | 6f6225b73a17 | 6f6225b73a17 | 8253 | 6f2c920b2f23cf8875bc81f5ac4932076c304ef0 |
| plugins-soundcraft | 865baa99f193 | 865baa99f193 | 387 | 6d26c3317e52ffeee9b5b4bf55086c2207a1b4f5 |
| plugins-texturecraft | ded20a74bdd9 | ded20a74bdd9 | 1112 | 9db7c11ba5a51955e6b9b9c6edd4d42064510af7 |
| plugins-vectorcraft | 89a5b6417075 | 89a5b6417075 | 6646 | 98524ed58d7efe947d5ab7db386cf0527c9cff7c |

- `archive/pre-redesign-20261212` names the old project HEAD everywhere. `archive/main-20261212` names the old origin/main. EffectCraft, kit and launcher also retain `archive/integrated-20261212` for origin/plugins and `archive/project-20261212` for the original branch including its reflog. Only these three needed fresh project branches. The other eleven advanced by fast-forward. No merge of plugin work into a clean tree.
- To inspect without switching branches, run `git -C plugins-effectcraft diff --stat archive/main-20261212...archive/pre-redesign-20261212` or `git -C plugins-craft-extensions show archive/pre-redesign-20261212:crates/plugin-sdk/src/lib.rs` from the project directory. Keep using immutable object IDs for reviews. Archive names are local.
- WordCraft was added from the registered read-only Storytold source at `286aa144262585486645b852ae64dd36ece6478b`. Its project branch matched the remote main. No dedicated plugin mirror was available. Never publish the project branch to Storytold. Create a dedicated mirror before landing an adapter.
- The other ten catalog entries are research references. Their studies identify the particular source snapshots used. The [catalog](https://github.com/storytold/craft-launcher-assets/blob/a73e15063f95ab46170a789dfc8d665514695771/catalog.toml) defines the study boundary. It does not grant permission to change an independent community app.
- No pushes, remote default changes, branch deletions, catalog changes, or new hosted repositories. The project manager compares to the old fork remotes. It can report divergence even for clean new baselines. Avoid automatic rebase, update or a workspace-wide push. In particular `origin/plugins` still points to the historical kit, launcher and EffectCraft implementations. A later authorized publication must send only explicitly reviewed refs to their registered forks, verify remote archive tips first, and fast-forward remote main only if ancestry still holds.
- The kit fork's main is the two-crate extension/store project. Its archived 11-crate implementation is a different tree. The dedicated runtime design must not accidentally inherit either distribution dependency graph.
