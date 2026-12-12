# Pull request trail

The current 16 project repositories returned 11 pull requests in the GitHub search, all dependency maintenance. The important design work is spread over historical repositories, the Storytold proposal, archived commits, and the [run records](history.md). I searched open and closed requests in those 16 repos, six named predecessors and the ten app beta repositories, plus author and upstream extension searches. This is the relevant set found in that scope. State is from the search snapshot. Closed does not by itself mean merged. The descriptions supplied the intent. The [baseline](BASELINES.md) and source reviews establish what is in the trees.

## What the proposals change

- **Coverage and evidence.** The platform contract lint, paired verdict experiments, PhotoCraft and EffectCraft probes make a common measurement vocabulary feasible. Preserve counterfactuals for slow built-ins, UI stalls, cold loads and intentionally broken fixtures. A CI smoke test verifies the measuring path, never the performance target. Require the actual GPU job, actual plugin tests and a consumer lock check. Dependency cleanup must retain behavior tests.
- **Identity.** The two app ID migrations and common resolver motivate one permanent contribution ID, permanent parameter keys, tombstones, schema fingerprints and type-checked aliases. Resolve at every load, import, preset, duplicate and replay boundary. An ID is not proof of publisher ownership or authority.
- **I/O.** The atomic writer and two app consumers distinguish staged, published and durably confirmed data. Report uncertainty per output. Never delete a preexisting file to undo an export. A project save and a set of external artifacts have different commit points.
- **Execution.** Replace route and time special cases with declared dependencies and capability-checked scheduling. The original kit replacement placed effects in the ordinary registry and reused native controls. Preserve this and re-prove every old entry point in the legacy corpus, including missing plugin data. Historical speed ratios apply only to the workload measured then.
- **Scope.** The upstream architecture and threat-model follow-up are the policy history. Several upstream proposals for install, leases, state and revocation are still open in the search snapshot. Carry their invariants into the local host, without assuming those APIs exist. Distribution work remains independent.

## Source index

| Repository and request | Title | State |
|---|---|---|
| [craft-libs-plugin-beta #1](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/1) | Plugin platform contracts and coverage lint (slice 0a) | closed |
| [craft-libs-plugin-beta #2](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/2) | Paired measurement verdict engine (slice 0b) | closed |
| [craft-libs-plugin-beta #3](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/3) | CI: run the paired verdict simulation in release | closed |
| [craft-libs-plugin-beta #4](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/4) | Conformance contract: C is UI-thread wall time per stage | closed |
| [craft-libs-plugin-beta #5](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/5) | Shared frame series for paired runs (slice 0d) | closed |
| [craft-libs-plugin-beta #6](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/6) | Legacy corpus support and registry (slice 0f) | closed |
| [craft-libs-plugin-beta #7](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/7) | One atomic writer with typed durability receipts (slice 0g-files) | closed |
| [craft-libs-plugin-beta #8](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/8) | craft-idmap: permanent engine ids and one resolver (slice 0g-ids) | open |
| [craft-libs-plugin-beta #9](https://github.com/arnav-hiwarkar/craft-libs-plugin-beta/pull/9) | One craft-libs source per app: lock check (slice 0h-2) | open |
| [effectcraft-plugin-beta #1](https://github.com/arnav-hiwarkar/effectcraft-plugin-beta/pull/1) | Frame probes and paired runs (slice 0d) | closed |
| [effectcraft-plugin-beta #2](https://github.com/arnav-hiwarkar/effectcraft-plugin-beta/pull/2) | CI: paired perf smoke run | closed |
| [effectcraft-plugin-beta #3](https://github.com/arnav-hiwarkar/effectcraft-plugin-beta/pull/3) | Declared effect metadata replaces id lists (slice 0e) | closed |
| [effectcraft-plugin-beta #4](https://github.com/arnav-hiwarkar/effectcraft-plugin-beta/pull/4) | Legacy corpus (slice 0f) | closed |
| [effectcraft-plugin-beta #5](https://github.com/arnav-hiwarkar/effectcraft-plugin-beta/pull/5) | Export and config through craft-atomic (slice 0g-files) | closed |
| [effectcraft-plugin-beta #6](https://github.com/arnav-hiwarkar/effectcraft-plugin-beta/pull/6) | engine.lock and persisted effect id resolution (slice 0g-ids) | open |
| [effectcraft-pluginkit #3](https://github.com/arnav-hiwarkar/effectcraft-pluginkit/pull/3) | feat(plugins): replace the plug-in system with the Craft Plugin Kit | open |
| [photocraft-plugin-beta #1](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/1) | Frame probes and paired perf runs (slice 0c) | closed |
| [photocraft-plugin-beta #2](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/2) | CI: allow the platform craft-libs fork as a git source | closed |
| [photocraft-plugin-beta #3](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/3) | CI: paired perf smoke run | closed |
| [photocraft-plugin-beta #4](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/4) | perf --pair on the shared frame series (slice 0d) | closed |
| [photocraft-plugin-beta #5](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/5) | Declared filter metadata replaces id lists (slice 0e) | closed |
| [photocraft-plugin-beta #6](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/6) | Legacy corpus (slice 0f) | closed |
| [photocraft-plugin-beta #7](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/7) | Save through craft-atomic with typed durability (slice 0g-files) | closed |
| [photocraft-plugin-beta #8](https://github.com/arnav-hiwarkar/photocraft-plugin-beta/pull/8) | engine.lock and persisted id resolution (slice 0g-ids) | open |
| [craft-extensions #1](https://github.com/storytold/craft-extensions/pull/1) | docs: propose the plugin architecture, its decisions and a gap analysis | closed |
| [craft-extensions #3](https://github.com/storytold/craft-extensions/pull/3) | docs: align the threat model and README with the settled maintainer decisions | closed |
| [craft-extensions #4](https://github.com/storytold/craft-extensions/pull/4) | fix: installing an extension enables nothing until an app turns it on | open |
| [craft-extensions #5](https://github.com/storytold/craft-extensions/pull/5) | fix: a file cannot replace an extension installed from the store | open |
| [craft-extensions #6](https://github.com/storytold/craft-extensions/pull/6) | feat: keep installed releases on disk while a lease holds them | open |
| [craft-extensions #8](https://github.com/storytold/craft-extensions/pull/8) | feat: state.json carries separate read and write versions | open |
| [craft-extensions #12](https://github.com/storytold/craft-extensions/pull/12) | Verify installed releases and enforce revocations | open |
| [craft-extensions #15](https://github.com/storytold/craft-extensions/pull/15) | Link Craft Hub listings to pinned extension releases | open |
| [craft-extensions #16](https://github.com/storytold/craft-extensions/pull/16) | Validate and sign extension catalogue publications | open |
| [effectcraft #4481](https://github.com/storytold/effectcraft/pull/4481) | test: cut 309 redundant tests and shrink the slow ones (nextest 903 s → 597 s) | closed |
| [effectcraft #4482](https://github.com/storytold/effectcraft/pull/4482) | refactor: delete 34 unused items and 7 unused dependencies | closed |
| [effectcraft #4525](https://github.com/storytold/effectcraft/pull/4525) | ci: close the affected gate's blind spots (member manifests, GPU skips, gpu group by module) | closed |
