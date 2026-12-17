# Native plugin development · 17 December 2026

The work in this branch is for source review. No compilation, runtime tests, performance measurements, installations or desktop sessions are part of this pass. Existing runtime evidence applies only to the exact earlier builds. Keep plugin execution data-only. No new implicit permissions, foreign loaders, AI or network access.

## Matched source snapshot

Use `integration/native-1217` across the five repositories. The same commits are on `feature/native-entries-1217`. The earlier timestamps below record the history of the work. The first release remains a proposal. No default branch, distribution package or release number has changed.

| Repository | Exact revision | Start here |
|---|---|---|
| [SDK](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/3cc277478823d44f054b795b751d32aacfd2d8cb) | `3cc277478823d44f054b795b751d32aacfd2d8cb` | [Studio](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/3cc277478823d44f054b795b751d32aacfd2d8cb/studio) and [four starter suites](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/3cc277478823d44f054b795b751d32aacfd2d8cb/examples/suites) |
| [EffectCraft](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/tree/00d9a93c326aea5da6a266b04a3906b560a16788) | `00d9a93c326aea5da6a266b04a3906b560a16788` | Effect → Plugin Package… and Plugin Workspace → Inspect Saved Results |
| [FilmCraft](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/tree/d9c03454bd2157ff381061c836c49234443b390f) | `d9c03454bd2157ff381061c836c49234443b390f` | Clip → Package Wipe…, Audio Chain…, Shorten Pauses… or Generate Loop… |
| [PhotoCraft](https://github.com/arnav-hiwarkar/plugin-system-photocraft/tree/45c558885e548e4c60e224292b98def9821900b5) | `45c558885e548e4c60e224292b98def9821900b5` | Filter → Plugins → Plugin Package… on an eligible document |

**First use.** Start from the suites folder alone. Select First Light or the collection for the current editor. Open one entry, review access, preview privately and apply to a project copy. Confirm a single Undo restores the prior result. Each entry begins with access off. [First release proposal](first-release.md) lists the twelve tasks. [SDK roadmap](roadmap.md) gives version decisions and saved-result limits.

### Changes after the eighth checkpoint

- A library refresh compares the selected path, member and suite. It keeps one prior descriptor for retries, reports progress and requires an explicit choice after losing a selection. File reads check both the open handle and final path. Consent and adoption still verify content. Byte-only imports are snapshots.
- All native shared preview entry points use a 30-second result deadline. A stopped task discards queued success. Studio keeps the latest pending sample. A worker can outlive dismissal and retain its slot. Web work runs inline.
- Studio and the CLI recover editable graphs for five supported compositions. They regenerate step names and check the compiled package byte for byte. The editor receives one typed operation. A graph cannot widen one selection-only curve into a whole-clip adjustment.
- EffectCraft preserves hidden package settings on Reset, flags animated texture recipes as unchecked and retains bounded unknown surface data. FilmCraft protects audio rack position and bypass on exact edits, checks saved wipe identity and refuses ambiguous recovery. PhotoCraft distinguishes unsupported Pattern records before offering regeneration.

### Evidence and open gates

The three editor manifests and locks refer to one SDK revision. Static inspection counted 24 manifest references and 22 SDK package records across the three locks. The Windows dependency edges match each editor's starting lock. Formatting checks covered 374 changed Rust files. The SDK GPU root retains only the formatting differences already present on the starting branch. Git whitespace checks passed.

The [original inventory](baseline.tsv) matches all 186 archive hashes and all 176 available source hashes. The [55 additional pairs](examples.tsv) match their stored declarations. Each of the four suite archives contains its three listed entries in order. Three upgrade pairs for SilkHelix, WindowSweep and MintIslands retain their IDs and advance from 1.0.0 to 1.1.0. Those numbers describe the examples.

| Assessment | Source finding |
|---|---|
| [298 capabilities](capabilities.tsv) | 104 wired within the stated scope, 96 partial, 51 host-owned, 24 gaps and 23 excluded |
| [166 artist workflows](workflows.tsv) | 16 scoped implementations, 90 partial, 21 host-only and 39 deferred |
| [52 contribution types](types.tsv) | 28 scoped implementations, 21 partial, one deferred and two excluded |
| [19 reference goals](targets.tsv) | 15 bounded implementations, one partial glow goal and three excluded goals. Sparse HDR agreement still needs device evidence. |
| [Reference listings](sites.tsv) | 15 listings and four overlapping article references, all partial |
| [Author conformance](conformance.md) | 30 workflow assessments and 15 stress cases for later execution |

These assessments overlap. An implemented subset is evidence of a source path, with no claim of full product parity. Defer further examples, demos and gallery work until the core checks have run.

**Next verification.** Build the four exact source revisions on a clean machine when executable checks are authorized. Run the SDK, Studio, CLI and editor regressions. Exercise late picker and preview delivery across a document switch and confirmed quit, offline reopening, explicit migration, rollback and failed publication. Compare preview, playback and export with CPU references and measure cold and warm memory, frame and audio behavior. A source check proves none of those runtime outcomes. Keep signing and distribution separate.

## 07:25 UTC · Entry contracts

All five feature branches start at the verified public project heads. The working branch is `feature/native-entries-1217`. Consolidate changes for review on `integration/native-1217`. Keep the default branches stable until executable verification.

| Repository | Base | Ownership and files | Next gate |
|---|---|---|---|
| SDK | 2f25cf98dc | Review and typed card contract, CLI, Studio, image and tracking primitives | Canonical packages, cancellation, old byte inventory, scoped contracts |
| EffectCraft | 6111030df2 | Engine and UI, published precomposition instance overrides | No writes to the master or undeclared linked properties |
| FilmCraft | 8f03631ea9 | Engine and UI, existing graphic controls | Validate instance, layer, parameter, timing and layout |
| PhotoCraft | 87b9fca062 | Engine and UI, document variables | Only the chosen text and visibility destinations |
| Project | 39ad6516eb | This ledger and scope tables | Record evidence by workflow and build |

Each package starts Off. Re-import, even if it fails, retires previous consent. Preview on a copy. Check all target revisions and bindings immediately before one undoable edit. A native document must remain editable when the package is removed.

The workflow table preserves the starting assessment. New evidence is recorded separately. An implementation under static review does not count as a verified workflow. Track regional motion analysis and 3D work separately from the 19 reference boundaries. The last three references are excluded.

## 07:38 UTC · Six-hour plan

The earlier window ending at 13:21 UTC was superseded by a 13:00 UTC engineering handoff. Additional example work was deferred. All 16 native reference workflows are in scope. Keep the 166 workflows, 52 contribution decisions, four overlapping article cases and 15 separate site listings traceable. No percentage threshold substitutes for the acceptance criteria.

The SDK card changes are in `7e0dedc` and `d222e26`. Three original card pairs have checked carrier lengths, member names, CRCs and source payloads. EffectCraft `62eab4a8b`, FilmCraft `65313dfe6` and PhotoCraft `66e09447f` add a native template review each. Review identified a synchronous PhotoCraft preview, superseded EffectCraft preview identity, repeated mapping discovery and a stale FilmCraft chooser. Fixes and library integration are in progress. Consumer pins have not yet moved.

Integrate the library, cues, animation tools and masks first. Continue through transitions, linked edits, tracking, simulation, graph editing, art transfer and local media output. Record exact examples, unsupported cases and subsequent verification. Source inspection cannot establish runtime behavior.

## 07:49 UTC · Source checkpoint

The current [workflow ledger](workflows.tsv) has 166 distinct IDs. The starting distribution is 9 scoped authorable examples (A), 51 partial package paths (P), 52 native host features (H) and 54 missing package routes (N). Keep the baseline column fixed. The [website crosswalk](sites.tsv) lists 15 PluginCraft entries from the 16 December snapshot, then the four overlapping article references. EC-55 is the only additional workflow beyond the initial 165. These are comparisons to original tools, with no vendor code or binaries.

The [reference criteria](targets.tsv) distinguish bounded native outcomes from broader feature parity. [Contribution types](types.tsv) track the 52 interface decisions. A status of implemented refers to source for the listed scope only. The [baseline checksums](baseline.tsv) cover all 186 previous package files and 176 linked sources from SDK 2f25cf98dc. The ten reference packages have no editable JSON pair. All hashes still matched at this checkpoint. The 52 previously recorded showcase routes are historical metadata. [New checksums](examples.tsv) cover three card and eighteen tool pairs. Static inspection compared the carrier lengths, member names, CRCs and JSON bytes. Author and editor execution is still required.

SDK `9361ca6` includes catalog discovery, timing curves, frame and cue plans, tracking, shape contacts, paths and image output. SDK `2509b71` adds typed tools and request-specific adoption tickets. CLI and Studio authoring are in `4301308`. EffectCraft `359c5ea63`, FilmCraft `c409b704` and PhotoCraft `16e4e70250` incorporate the first review fixes and add curve, audio and mask workflows respectively. Where the handler is unavailable, the library leaves the entry unavailable. Pins and native integration are in progress.

## 08:33 UTC · First aligned native tool checkpoint

All four code repositories have verified `feature/native-entries-1217` heads. The SDK was pushed before updating the three consumers. The manifest and lockfile edits replace only the SDK revision. The release and default branches are unchanged.

| Repository | Source commit | Try after compilation |
|---|---|---|
| [SDK](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/23bb1d603b3072dea10ebb655162721b869d5b97) | `23bb1d603b3072dea10ebb655162721b869d5b97` | Studio → Tool designer, or `craft-ext tool new emitter --id org.example.fireflies` |
| [EffectCraft](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/tree/022f7c8e2865af58792835a0b29f692238d1bdc7) | `022f7c8e2865af58792835a0b29f692238d1bdc7` | Effect → Plugin Package… → Crosswind, ReachArm, TidalPlane or PinFollow |
| [FilmCraft](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/tree/b0a4ad04973fb773598d7eee3bfb790c577166cd) | `b0a4ad04973fb773598d7eee3bfb790c577166cd` | Clip → Shorten Pauses… with SilenceLift, or Temporal Repair… with DustGuard |
| [PhotoCraft](https://github.com/arnav-hiwarkar/plugin-system-photocraft/tree/d11c954a59d6497bab10ed84ee8f8b66124a1c91) | `d11c954a59d6497bab10ed84ee8f8b66124a1c91` | Filter → Plugins → Plugin Package… → ToneSplit, SoftWeave, ChannelProof or MintIslands |

The original 186 packages and 176 paired sources retain their prior hashes. The [additional examples](examples.tsv) include three cards and 28 tools. Each new package has one stored `craft.v1` member with a checked CRC and payload matching the compact source JSON. ScreenPair at this revision is authorable only. A matching archive does not establish Rust parser acceptance.

The [workflow assessment](workflows.tsv) gives a concrete source path or named example and the remaining gap for each row. It distinguishes 12 implemented scoped workflows, 80 partial paths, 30 underlying editor features awaiting a package route and 44 deferred workflows. The 16 [flagship criteria](targets.tsv) are narrower than full reference products. A single implementation can satisfy one such criterion while covering only part of a product. The [site crosswalk](sites.tsv) counts the overlapping article rows once in the workflow set.

Review fixes include refusing incomplete source frames, checking the approved directory and staged content before publishing new images, rejecting linked cuts at fractional frame edges, invalidating old identical previews, checking the active selection epoch and interrupting cue file reads. The local image writer requires a trusted destination supporting hard links. No runtime or timing results are inferred from these checks.

Next, integrate layer blending, editable curves, keying, pixel sorting, variable timing and motion analysis. Recheck every host route against the package descriptor. Later verification must cover consent refusal, stale targets, cancellation, exact output, undo, reopening without the package and exports with missing media.

## 08:59 UTC · Second aligned checkpoint

Each remote feature branch was checked against its commit. The three editor manifest and lock changes replace only the SDK revision. The public working branch remains `feature/native-entries-1217`.

| Repository | Commit | Where to start |
|---|---|---|
| [SDK](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/302c37df56d19ccfc722b661ba701afc4215760f) | `302c37df56d19ccfc722b661ba701afc4215760f` | Studio → Tool designer or the [typed tool guide](https://github.com/arnav-hiwarkar/plugin-system-sdk/blob/302c37df56d19ccfc722b661ba701afc4215760f/docs/tool-authoring.md) |
| [EffectCraft](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/tree/e18c6cc7e0e0dc1aa74fb14205c482fe8bc5cb9c) | `e18c6cc7e0e0dc1aa74fb14205c482fe8bc5cb9c` | Effect → Plugin Package… → RepeatKeys, BranchScene or WindowSweep |
| [FilmCraft](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/tree/1da1f6a3f913c6107a92bbd0d9576cb6528cb7f1) | `1da1f6a3f913c6107a92bbd0d9576cb6528cb7f1` | Clip → Audio Chain… → MainsCut or RoomTone, Captions and Markers… → SendNotes |
| [PhotoCraft](https://github.com/arnav-hiwarkar/plugin-system-photocraft/tree/9fe6262bcec672d85b18871c019dd9d7a5056eed) | `9fe6262bcec672d85b18871c019dd9d7a5056eed` | Filter → Plugins → Plugin Package… → PlacePrint, DayWindow or ProtectSkies |

The 47 new pairs are three cards and 44 tools. The same byte checks passed for every archive and source, including unchanged previous files. The Dusk subgraph digest matches its definitions. The 166 rows now show 16 scoped implementations, 87 partial, 23 host-only and 40 deferred. Of the 16 native flagship criteria, 15 have a source path for the bounded outcome. Sparse HDR glow parity remains open. None of these counts measures runtime reliability or commercial feature parity.

Independent source reviews led to tighter frame reads, refusal of incompatible trims, checks on changed media and staged comment files, PNG color declaration checks and consistent manual and automatic alignment bounds. FilmCraft spectral processing is limited to ten seconds and can stall on first playback. EffectCraft motion bakes are limited to 24 frames and 4,194,304 output pixels. PhotoCraft float exposure merging requires three aligned-size linear sRGB layers, and display review remains SDR.

## 10:22 UTC · Third aligned checkpoint

| Repository | Verified feature revision |
|---|---|
| SDK | `241a2880c267bfb39d33c5c9ac62f2a535c4809d` |
| EffectCraft | `462697f4398ce67b5a68931d30bc9eb7e96212d1` |
| FilmCraft | `a2e56fc26ac9c385580b9f449d4f830736aa7152` |
| PhotoCraft | `32b8e92f96fc68009acaa499c8a2f0f77e6ea155` |

This group added independent suite entries, 52 card and tool pairs, named capability checks, saved-instance recovery, lifecycle cleanup, and two bounded multi-step edits. PhotoCraft SoftProof composes a mask, optional retouch and editable curves. FilmCraft JoinNotes combines linked pause cuts with individually reviewed marker and caption changes. EffectCraft PinFollow can write Position keys on a separate destination. The four starter suites group twelve existing packages. Count each underlying package only once.

Editor dependencies were aligned after verifying the SDK branch. Static checks confirmed the previous package inventory and the new pairs. Playback, performance, GPU equivalence, keyboard access and close/reopen cases await execution.

## 10:52 UTC · Fourth aligned checkpoint

The following four revisions were verified on `feature/native-entries-1217`. All three app updates changed the SDK revision in their manifests and locks without changing unrelated dependency edges.

| Repository | Source revision | Scope to exercise |
|---|---|---|
| [SDK](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/9c94ac36b2b9344e544548badc1ea3c040c175b7) | `9c94ac36b2b9344e544548badc1ea3c040c175b7` | Profiles, compare, optical region queries, preview timeouts and inspection-only startup |
| [EffectCraft](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/tree/f69f451ba3f9e2ff4bf5f6a50e6e86a6d140b7a7) | `f69f451ba3f9e2ff4bf5f6a50e6e86a6d140b7a7` | Composition checks and isolated mesh upgrades |
| [FilmCraft](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/tree/f8fc55b1328647568d53350c8abf10f6b90428d9) | `f8fc55b1328647568d53350c8abf10f6b90428d9` | Sequence checks, saved wipe updates, reader identity, bounded GIF review and stale cache refusal |
| [PhotoCraft](https://github.com/arnav-hiwarkar/plugin-system-photocraft/tree/51e23cd6810f1f74ee9660576e1904594b56bf1b) | `51e23cd6810f1f74ee9660576e1904594b56bf1b` | Document checks, Pattern update previews and preservation of artist edits |

The [53 new card and tool pairs](examples.tsv) include CleanSlate for read-only document checks. The original 186 archives and 176 available sources retain their baseline hashes. Archive integrity and compact declarations matched the editable files. The [four suites](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/9c94ac36b2b9344e544548badc1ea3c040c175b7/examples/suites) match all twelve original member declarations in order. Three separate [update exercises](https://github.com/arnav-hiwarkar/plugin-system-sdk/tree/9c94ac36b2b9344e544548badc1ea3c040c175b7/examples/updates) use the same IDs with higher package versions. These are revisions of existing tools.

The [298 capability decisions](capabilities.tsv) cover 96 wired paths, 98 partial paths, 51 host features, 30 gaps and 23 exclusions at this checkpoint. The [roadmap](roadmap.md) defines the proposed support gates for 1.0, 1.1, 1.2 and later work. These counts are based on source and metadata only. Builds, end-to-end author checks, real editor interaction, interrupted close, cross-platform playback and memory measurements are outstanding. Fingerprints for streamed media sample file contents. Files with matching metadata and unchanged sampled regions can evade detection.

## 11:09 and 11:26 UTC · Aligned feature revisions

| Repository | Fifth checkpoint | Sixth checkpoint |
|---|---|---|
| SDK | `3017ccbeae6c98df30a9bc3fe1912456780749ff` | `4374ead3382d485d558b707ed949cc7ce21777ae` |
| EffectCraft | `5fd924bb35aff95443085ce85320bbd26f9e3d19` | `e00750a5aa1d7d17ef8e3d1bae8ac404651560fa` |
| FilmCraft | `85b7b1db85e764f8e42d295d5c675e63cec08d01` | `ae4f04bbd9523c90f8a01541d3612ea9860bfa09` |
| PhotoCraft | `f5869c45efcf6968f0744b85ce3543d0381b4080` | `cb0f37f2369d6ddf3841879b1a3b9265ff3f2e2a` |

The fifth checkpoint introduced explicit local library copies, scoped numeric preferences, narrowly approved removal, reviewed preview health and WindowSweep record migration. The sixth adds final file and suite checks, typed graph compilation, loop settings, authored lathe profiles, scoped stroke reuse and corrections to preview accounting. The three editor manifests and lock sources point at the corresponding SDK commit. Each remote feature head was read back after pushing.

Review found that one curve could change the destination of a selection graph. One-layer stacks now require PhotoCraft with `tool.curve_stack` level 2. Prior multi-layer stacks retain level 1. Dense editable declarations can use compact formatting within the same byte limit. Other corrections cover incompatible geometry updates, rejected stroke input, outstanding picker ownership, generated clip pixel aspect, cache eviction and Undo.

The [capability register](capabilities.tsv) now has 102 wired, 98 partial, 51 host-owned, 24 gaps and 23 excluded. [55 new example pairs](examples.tsv) include ClearCue and ClearDraft. The original 186 archives and 176 available sources retain their hashes. Four suites contain twelve featured entries. Verification covers source inspection, formatting, metadata and archive integrity. Compilation, interactive behavior, device parity and measured performance remain open.

## 11:48 UTC · Seventh aligned checkpoint

| Repository | Verified feature head |
|---|---|
| SDK | `2e7c4e680a4eb3d49073934ec813e0d83e47cc02` |
| EffectCraft | `2922156aedfd13d5aebe6a69131b223239e6524f` |
| FilmCraft | `79b3e130c9417d2250845f9ca929cf64ab6c9447` |
| PhotoCraft | `ecdf1f7a4adeb840c8270046ddfd94d7ff465688` |

Studio inspects ordered operation graphs before conversion. Tool inspection reuses one display report for an unchanged draft and validates again on save. The shared SDK offers a bounded lifecycle event history to the host. Asynchronous card previews now carry individual request identities. A failed retry cannot revive an earlier preview with identical values.

The three desktop editors support saving and reviewing exact-build presets. The picker captures the intended location before confirmation. PhotoCraft uses the same file checks for saved strokes. EffectCraft retires a suspended picker when its workspace closes. FilmCraft handles native Save replies for frame proofs and review notes and retires old loop caches on project replacement. Unix output staging uses the original folder handle for creation, publication and cleanup. The only added dependency edge is the review crate's use of the already locked rustix package on Unix.

Static checks rejoined all 298 capability rows and cited paths. The register counts 104 wired, 96 partial, 51 host-owned, 24 gaps and 23 excluded. The 186 original archives, 176 available sources, 55 new pairs and four suites were rechecked. No app or test ran. Check interrupted dialogs, output cleanup, old projects, native playback, export and user-visible latency on actual builds before release.

## 12:07 UTC · Eighth aligned checkpoint

| Repository | Verified feature head |
|---|---|
| SDK | `f793ebcffe91a8acf4132dfd544855ecd3202fee` |
| EffectCraft | `0c129a98c79a3fbfb2d4a8d3024600c82c4029fa` |
| FilmCraft | `e99babbdac14f660c83340e71d5b4c51abcf2022` |
| PhotoCraft | `7abe1cfc9f1d90acb83af3391af4e9766b4a8a75` |

A recipient profile reports package compatibility separately from support for editing newly saved records. Record readers use exact schema numbers. A snapshot that predates those keys leaves support unknown. All three editors use named color resets and numeric RGB entry. Tile and Cycle now connect through a private texture in the operation compiler. The movie editors consume the resulting native loop.

EffectCraft retires obsolete draft frames and withholds private package content from automated UI and screenshot requests. FilmCraft bounds cached generated loops to four recent sources per pool. Playback and export use separate pools. Active references and transient working memory require measurement. Retiring a plugin picker owner also retires that ticket. PhotoCraft supports exact Pattern recovery from a scanned library and rejects old chooser replies after replacing a review in the same document.

All 298 capability IDs and source locations were checked again. The original 186 archives and 176 available sources still match the recorded digests. All 55 additional pairs and four suites passed static integrity checks. No builds or runtime results are implied.
