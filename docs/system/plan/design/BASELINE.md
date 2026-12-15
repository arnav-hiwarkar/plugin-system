# What we can reuse

Captured locally on 15 December 2026 before the design run, home `2a3e382f5f6c`. All 17 checkouts were clean on `plugin-system`. Sixteen matched their local `origin/main`. Home matched `origin/plugin-system` and was 773 commits ahead of main. This is a snapshot, not a promise that remote Storytold main will remain there.

## Where work belongs

| Repository under this workspace | Role | Current local head | Historical reference |
|---|---|---|---|
| plugins-home | Decisions, design, evidence and owner handoff | 2a3e382f5f6c before this packet | [Old context](../../../architecture.md), [lessons](../../../../LESSONS.md), [postmortem](../../../redesign/factory.md) |
| plugins-craft-extensions | Proposed shared kit home on the registered mirror. Current ext-core and ext-store consumers must be accounted for | 7c9c70be34e1 | 68bd8c3e27f5, 11 crates including the old SDK and author CLI |
| plugins-effectcraft | Native compositor, layer model, inspector, history, writer | 212e73e0a0af | fd39adc29334, 17 reference plugin directories |
| plugins-filmcraft | Timeline, time mapping, render and export paths | 9a5b06ca4b9f | Old research pin 05825bc05f5a |
| plugins-photocraft | Image model, selections, filters, layer history and file fidelity | f488dbacd4bb | Old research pin 6f2c920b2f23 |
| plugins-figcraft | Diagram tooling reference only | 8d48f538bf07 | Headless drawing tool below is a separate installed version |
| plugins-craft-libs | Compare exact consumed pins. Confirm a writable shared-library destination before any implementation | 51a9d4eea55d | A sibling checkout does not select Cargo dependencies |
| plugins-craft-launcher · craft-plugins | Out of scope | 4d971971cc66 · 462ce8a10a2b | Launcher 2be53f12b606 |
| Other plugins-* mirrors · wordcraft | Portability checks only | Check locally | WordCraft points directly at Storytold and is read-only |

The 14 mirrors, home and catalogue use the corresponding `arnav-hiwarkar/<folder>` names. Keep the names. Kit, launcher and EffectCraft still have local `origin/HEAD → origin/plugins` and preserve `backup/plugin-system-legacy-plugins-20261215`. Use explicit main snapshots. Verify any old reference by object ID before reading. Never merge an old branch, assume that the [12 December archive names](../../../redesign/BASELINES.md) exist on this Mac, or use the old checkout as a dependency. Treat historical `ws` commands, old run exceptions and the generated repo map as historical. No fork cleanup or rename needed for this run.

## Which parts moved

The [seam index](../joins/seams.tsv) supplies path and symbol at an old revision. I compared Git blob IDs at each path against each current head using `git --no-lazy-fetch -C <repo> ls-tree -r <revision> -- <paths>`. All 116 recorded symbol strings remain present. A match cannot establish behavior. Follow callers, feature flags, caches, readers, writers and changed dependencies even in unchanged files.

| Host · previous pin | Changed file references / total | Affected sampled cases | Inspect first |
|---|---:|---:|---|
| EffectCraft · c365cc90aa69 | 6 / 42 | 54 | E-10 through E-13, E-27, E-29. Trace effect stack through final output and recovery |
| FilmCraft · 05825bc05f5a | 31 / 46 | 100 | PR071 touches F-11, F-12, F-16, F-27 and F-28 in changed files. Follow every direct and intermediate export route |
| PhotoCraft · 6f2c920b2f23 | 18 / 28 | 97 | PC035 touches PC-01, 03, 04, 05, 06, 08, 13, 27 in changed files. PC-03 also affects PC097/098 |

**D01 must cover two extra paths.** The 251 affected cases name 53 of the 55 changed references. FilmCraft F-01 (session and preference schema) and F-42 (interchange and ancillary writers) have no direct case link. Review both separately for activation and output ownership. A case-only audit would miss them.

[Cases](cases.tsv) is a frozen, compact view. Join `xtask products docs --sample` for these three studies by ID with [EC](../joins/effectcraft.tsv), [FC](../joins/filmcraft.tsv) and [PC](../joins/photocraft.tsv). The last column intersects the case's seam IDs with changed blobs. A dash means no direct file hit. This is a review priority, never a defect count. Regenerate comparisons on a head change and log supersession. The canonical sample and tests stay in their original files. Existing product URLs are research leads of varying quality.

The live joins at capture report **136 paper, 140 partial, 20 blocked, 4 host-only and 0 verified** across these 300 workflows. The older [video study](../../video/README.md) separately reports Premiere 41/44/15 versus the joined FilmCraft sample's 42/44/13 and one host-only. Reconcile by ID and scope before comparing totals. The 298 [Sapphire entries](../../video/sapphire.md) are a depth test within a suite. They do not count as 298 vendors. [PC099](../../products/exclusions.tsv) was excluded. PC097 and PC098 describe integrations blocked by local-service policy. Keep the host-owned offline fill proposal separate.

## Checks already available

From plugins-home, use the existing executable at `tools/xtask/target/debug/xtask`. Run `products docs --sample`, `joins docs`, `seams docs/system/plan/joins ..`, and `joins docs --gates <study>` for each file stem under [gates](../gates). On this Mac the last command requires the study. All eight manifests and the 780 pinned references checked at capture. These checks establish format, membership and pinned evidence only. No API 4 app has passed a delivery gate.

Read [the prior engine experiment](../work/W09-runtime.md) and [decoder data](../work/M2-runtime.md) as isolated Linux measurements. The reported 1.212× median glow ratio for Wasmtime epoch on one CPU says nothing about a 4K editor, a GPU, memory pressure or a UI stall. Preserve the [rejection criteria](../work/BM1-benchmarks.md). The previous overnight run counted 39 units with zero windowed proofs. Separate paper design, isolated measurements, host integration and installed user proof forever.
