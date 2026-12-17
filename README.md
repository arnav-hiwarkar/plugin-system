# Craft plugin system

Build one editable plugin package and use it in a supported Craft editor. This is the independent development workspace for the SDK, EffectCraft, FilmCraft and PhotoCraft. All five repositories use **`plugin-system`** as their default branch.

## Native integration snapshot

For the coordinated editor and SDK source, use [the matched revisions](docs/native-run/ledger.md) on `integration/native-1217`. Begin with the [four starter suites](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/integration/native-1217/examples/suites) and [twelve proposed first-release packages](docs/native-run/first-release.md). Compilation, project round trips, output parity and performance still need verification.

- [Plan the SDK through 1.2 and beyond](docs/native-run/roadmap.md) and inspect the [298 capability decisions](docs/native-run/capabilities.tsv).
- [Check the independent author boundary](docs/native-run/conformance.md) for 30 workflows and 15 demanding cases.
- [Implement a host adapter](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/integration/native-1217/docs/host-lifecycle.md) with explicit consent, cancellation and project recovery.

## Earlier showcase

[Browse 30 examples](showcase/README.md) · [Author guide](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/plugin-system/docs/plugin-author-path.md) · [Open the SDK](https://github.com/arnav-hiwarkar/plugin-system-sdk) · [Project status](STATUS.md)

| EffectCraft · CabinetSignal | FilmCraft · TideAndBrass | PhotoCraft · LinenScreen |
|---|---|---|
| ![CRT screen](showcase/CabinetSignal/after.png) | ![Split tone](showcase/TideAndBrass/after.png) | ![Halftone](showcase/LinenScreen/after.png) |

Studio samples use generated inputs. Each [example](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/plugin-system/docs/showcase.md) includes editable JSON and a matching data-only `.craftplugin`. Use the plugin development builds linked below. Standard upstream releases may use different plugin formats.

## Start here

| Repository | Local folder | Role |
|---|---|---|
| [plugin-system](https://github.com/arnav-hiwarkar/plugin-system) | `plugins-home` | Project home, examples, plans and verification |
| [plugin-system-sdk](https://github.com/arnav-hiwarkar/plugin-system-sdk) | `plugins-craft-extensions` | Studio, command-line tools, package format, review, shared computation |
| [plugin-system-effectcraft](https://github.com/arnav-hiwarkar/plugin-system-effectcraft) | `plugins-effectcraft` | Motion, geometry, light, optical effects and export |
| [plugin-system-filmcraft](https://github.com/arnav-hiwarkar/plugin-system-filmcraft) | `plugins-filmcraft` | Grading, shot analysis, multicamera editing, audio and export |
| [plugin-system-photocraft](https://github.com/arnav-hiwarkar/plugin-system-photocraft) | `plugins-photocraft` | Selection effects, reference layers, retouching and repair |

1. **Try a package.** Select the target first. Open **Effect → Plugin Package…** in EffectCraft, **Clip → Color Grade Plugin…** or **Clip → Multi-Camera → Dialogue…** in FilmCraft, or **Filter → Plugins → Plugin Package…** in PhotoCraft.
2. **Review the request.** Imports start Off. Check the package identity and requested access, enable for the selected target, then preview. Cancel discards the proposal. Apply makes a native undoable edit.
3. **Make a variation.** In [Studio](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/plugin-system/studio), open **Templates… → Browse and preview… → Showcase**, choose an editor and start from an example. Give the copy your own ID before exporting.

## Development

Clone the SDK and whichever editor you need from the table. Use the [checkout guide](REPOS.md) to reproduce the workspace with its historical folder names. The editors resolve their exact SDK commits from GitHub. A sibling checkout alone does not change the dependency.

These repositories preserve the development history of the project. The three editors and SDK retain their respective upstream histories and licenses. This is a source workspace. No release, installer or signed catalog is published here.

## Design and earlier work

See the [API design](docs/system/README.md), [app plans](docs/system/apps/README.md), [implementation roadmap](docs/system/roadmap.md), [next work](docs/NEXT-WORK.md) and [project baselines](docs/redesign/BASELINES.md). Earlier documents may refer to archived branches, internal paths or local benchmark artifacts.

| Read | For |
|---|---|
| [AGENTS.md](AGENTS.md) | The workspace brief for every agent: how work flows, machines, providers. Claude loads it through [CLAUDE.md](CLAUDE.md). |
| [RULES.md](RULES.md) | The rules every person and agent follows. Read first. |
| [docs/goals.md](docs/goals.md) | Earlier milestones and product priorities. |
| [docs/architecture.md](docs/architecture.md) | Architecture of the earlier implementation. |
| [docs/runbooks/catalogue-resign.md](docs/runbooks/catalogue-resign.md) | Owner runbook for the earlier catalogue. Signing remains deferred. |
| [REPOS.md](REPOS.md) | Every repository: new ones, old superseded ones, branches, remotes. |
| [STATUS.md](STATUS.md) | What is built, what state each branch is in, what is next. |
| [docs/NEXT-WORK.md](docs/NEXT-WORK.md) | First API 4 proofs and unresolved dependencies, followed by the archived queue. |
| [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) | 100 major After Effects plugins: what they need, can we build them, what is missing. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Earlier rollout for 100 effects. Use the [API 4 roadmap](docs/system/roadmap.md) for current dependencies. |
| [docs/WORKFLOWS.md](docs/WORKFLOWS.md) | How work is built, checked, landed, released and run; what is broken in those workflows now. |
| [docs/reference/designs/D-SUITE.md](docs/reference/designs/D-SUITE.md) | One plugin system for all eleven apps: core + profiles, document core, adapter kit, runtimes, per-app plans. |
| [docs/BUGS.md](docs/BUGS.md) | Every known bug and issue, with status. |
| [LESSONS.md](LESSONS.md) | What went wrong before and what prevents it now. |
| [HISTORY.md](HISTORY.md) | How we got here, in order. |
| [docs/reference/](docs/reference/) | Accepted designs (UI, performance, kit/app boundary, After Effects parity), the four system studies and the 2026-11-29 app studies (apps-web, apps-native, filmcraft, effectcraft-completion). |

## Earlier workspace layout

The setup and daily commands below describe the previous nested checkout.
The current projectash workspace uses sibling repositories on `plugin-system`.
The archived `plugins` heads are historical evidence.

```
~/Projects/artCraft/plugins/   this repo (plugins-home): rules, status, plans, agent setup, memory, tools
  AGENTS.md, CLAUDE.md         the workspace brief for every agent (start sessions here)
  .claude/                     agents, skills, rules, hooks config, memory (committed)
  tools/ws/                    the workspace tool (Rust): repo map, task worktrees, status, hooks
  effectcraft/                 plugins-effectcraft      branch plugins
  craft-extensions/            plugins-craft-extensions branch plugins   (the kit)
  craft-launcher/              plugins-craft-launcher   branch plugins
  craft-libs/                  plugins-craft-libs       branch main
  craft-plugins/               craft-plugins            branch main      (signed catalogue)
  <app>/                       plugins-<app>            branch main      (photocraft, filmcraft, ... 10 apps)
  wt/                          task worktrees, one per task: wt/<repo>-<slug> on wip/<slug>
```

The product repos are ignored by this repo's git and push to their own remotes (`origin` = Forgejo `ash/<name>`,
`github` = `arnav-hiwarkar/<name>`, `upstream` = storytold, fetch only). [docs/repos.md](docs/repos.md) is the
generated map. [ADR 0001](docs/decisions/0001-workspace-layout.md) records why it is laid out this way.

## Set up a machine

```
git clone forgejo:ash/plugins-home.git ~/Projects/artCraft/plugins
cd ~/Projects/artCraft/plugins
git remote add github git@github.com:arnav-hiwarkar/plugins-home.git
for r in effectcraft craft-extensions craft-launcher craft-libs photocraft filmcraft vectorcraft anicraft \
         soundcraft figcraft designcraft lightcraft materialcraft texturecraft; do
  git clone forgejo:ash/plugins-$r.git $r
  git -C $r remote add github git@github.com:arnav-hiwarkar/plugins-$r.git
  git -C $r remote add upstream https://github.com/storytold/$r.git
done
git clone forgejo:ash/craft-plugins.git craft-plugins
git -C craft-plugins remote add github git@github.com:arnav-hiwarkar/craft-plugins.git
cargo install --path tools/ws --root .claude --locked -j 3
.claude/bin/ws sync
.claude/bin/ws doctor
```

`ws sync` disables every upstream push URL, writes the repo map, and writes `.claude/settings.local.json` (memory
path and the build caps from `.claude/ws.env` plus the machine's `.claude/ws.local.env`). Put `.claude/bin` on your
PATH or call it by path. Then run `claude` (or `codex`) from this folder.

## Daily use

```
ws status                          repos, task worktrees, memory, catalogue expiry, disk
ws task new effectcraft my-fix     worktree wt/effectcraft-my-fix on wip/my-fix from origin/plugins
ws task done effectcraft my-fix    remove it (and its target dir) once pushed and landed
```

In Claude: `/task <what>`, `/land <repo> <branch>`, `/retro <what went wrong>`, `/curate-memory`,
`/sync-upstream <repo>`, `/run-open <run>`.
