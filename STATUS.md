# Status

## 17 December 2026 · Native SDK and three editor integrations

[First release proposal](docs/native-run/first-release.md) · [Roadmap](docs/native-run/roadmap.md) · [298 capability decisions](docs/native-run/capabilities.tsv) · [30 reference workflows](docs/native-run/conformance.md)

The coordinated source on `integration/native-1217` pins all three editors to SDK `3cc277478`. The [source ledger](docs/native-run/ledger.md) lists exact revisions and verification limits. Start with twelve featured packages in four suites. The source includes saved-result recovery, bidirectional graph conversion for five tool shapes, interactive controls, checked package reads and cooperative preview cancellation. Compilation, runtime behavior and performance remain unverified. Managed distribution is a separate decision.

[166 workflows](docs/native-run/workflows.tsv) · [52 contribution types](docs/native-run/types.tsv) · [55 new example pairs](docs/native-run/examples.tsv)

## 17 December 2026 · Public development workspace

[Repository map](REPOS.md) · [30 examples](showcase/README.md) · [sdk `2f25cf98d`](https://github.com/arnav-hiwarkar/plugin-system-sdk/commit/2f25cf98dc223cc8ee1e3046d1aacccdd6c57da5) · [effectcraft `6111030df`](https://github.com/arnav-hiwarkar/plugin-system-effectcraft/commit/6111030df2e75b816a7d1f3c25ff6aa1f6a22324) · [filmcraft `8f03631ea`](https://github.com/arnav-hiwarkar/plugin-system-filmcraft/commit/8f03631ea966a0f1e739eb50ce461baa1b878428) · [photocraft `87b9fca06`](https://github.com/arnav-hiwarkar/plugin-system-photocraft/commit/87b9fca062b109c6227876e46587100300ccc70f). The public repositories preserve the full project branch histories. The apps now resolve the SDK from the new source. Locked Cargo dependency checks passed online and offline with the existing revisions. The following dated sections describe earlier local checkpoints. Relative links to local proof folders require the original workspace.

## 17 December 2026 · Phase 15 on Mac

[Artist guide](../plugins-craft-extensions/docs/showcase.md) · [Offline gallery](../phase15-local/Craft-Showcase/index.html) · [Local archive](../phase15-local/Craft-Showcase.zip). Kit c43fbfb and 6008350 add 30 editable packages, ten per editor, the Showcase filter and Studio’s headless sample command. All 174 pairs rebuilt and negotiated with their pickers. Ten focused tests passed. All 30 new sources produced repeatable samples and fresh ID variants. All four archives passed extraction, digest and per-editor checks. Six optical stacks repeated at 640 × 360 on synthetic CPU inputs. The existing local desktop adapters remain unchanged. These are author-tool checks only. The Phase 14 candidate predates this collection.

## 17 December 2026 · Phase 14 on Mac

[Local v1 preparation](docs/system/plan/design/PHASE14.md) · [12 starter examples](../phase14-local/starter/START-HERE.md) · [Export evidence](../phase14-local/README.md). Kit eaf6bed, EffectCraft 9c4ddec2f, FilmCraft 99188c20 and PhotoCraft 70e97f680. All 144 example pairs rebuilt and 48 focused checks passed. Local review only. Unpublished kit dependencies still block distribution.

## 17 December 2026 · Phase 13 on Mac

[Changes and limits](docs/system/plan/design/PHASE13.md) · [Benchmarks](../phase13-local/README.md) · [Try two plugins](../phase13-local/START-HERE.md). Kit c3ca484, EffectCraft 9ee6c3e8a, FilmCraft 5457985f and PhotoCraft df9474dc2. 67 distinct focused tests passed. The three lossless glow comparisons agree on all 144 frames. Relay peak process memory fell from 5,974 to 1,811 MiB on the final run. Precise bloom still costs time on short scenes. Shared FilmCraft SDR surfaces reduced memory with little timing change. HDR evidence is digital only.

## 17 December 2026 · Phase 12 on Mac

[Resident bloom and shared surfaces](docs/system/plan/design/PHASE12.md) · [24 local project files and results](../phase12-local/README.md) · [First plugin](../phase12-local/START-HERE.md). Kit 46bd4fb and EffectCraft c8df7fb38. Twelve focused hardware tests passed. The five-layer scene averaged 1.99 seconds versus 9.01. Four 120-second exports kept every sync cue. Tagged PQ and HLG charts stayed within one code. Display calibration and camera footage remain unverified.

## 17 December 2026 · Phase 11 on Mac

[HEVC Main 10 and GPU effects](docs/system/plan/design/PHASE11.md) · [Local results and editable projects](../phase11-local/README.md). Kit 43dbb2c, EffectCraft 2f71badad and FilmCraft 109fc597. Both apps exported PQ and HLG via VideoToolbox. The 109 focused test names passed. The 48-frame Screen and TilesGlow GPU jobs took 43% and 14% less time respectively. Mixed 24-second H.264 times stayed flat. Physical Windows AV1 and calibrated HDR checks remain open.

## 17 December 2026 · Phase 10 on Mac

[Shared native hardware export and author profiling](docs/system/plan/design/PHASE10.md) · [Local builds and evidence](../phase10-local/README.md). Kit 66ccdc2, app pin 03d6944, EffectCraft 17b469d77 and FilmCraft f0fa41f0. Both desktops exported H.264 and HEVC through VideoToolbox and AV1 through opt-in SVT. 80 focused tests passed, 61 timed runs and 78 retained movies decoded. GPU conversion accelerated some jobs. CPU rendering used more memory but finished the glow example sooner. No Windows run, hardware AV1 or release work.

## 16 December 2026 · Phase 9 on Mac

[Auto rendering and encoder recovery](docs/system/plan/design/PHASE9.md) · [Movies and measurements](../phase9-local/README.md). Kit 2e220bc, EffectCraft 436b98734, FilmCraft bea75c82. Both desktop apps and CLIs built locally. 93 focused test executions passed and 75 videos decoded. VideoToolbox H.264 and HEVC and software SVT-AV1 worked on the M5. No hardware AV1 on this host. Auto is sensitive to worker count and scene content.

## 16 December 2026 · Phase 8 on Mac

[GPU rendering and encoding](docs/system/plan/design/PHASE8.md) · [Movies, usage and measurements](../phase8-local/README.md). Kit 3e97a11 with docs 7a0b5e7, EffectCraft 88bfac14d, FilmCraft eff9d2a3 and PhotoCraft ef2ed4b62. Three desktop launches, 43 timed exports and 57 decoded MP4s. VideoToolbox and SVT-AV1 ran on the M5. CPU or GPU compositing won depending on the optical stack.

## 16 December 2026 · Phase 7 on Mac

[Three-editor results](docs/system/plan/design/PHASE7.md) · [146 editable packages](../phase7-local/README.md). Kit b3a1efd, EffectCraft 75b53872c, PhotoCraft 1d9e0e4fc, FilmCraft 09387946. Three desktop builds and launches, 358 tests passed. Cached 4K MovingGlow fell to 117 ms per frame with a 127 MiB peak memory increase. Uncached playback and changed-input saves show no speedup.

## 16 December 2026 · Phase 6 on Mac

[GlowCraft comparison and editor changes](docs/system/plan/design/PHASE6.md) · [Local packages and projects](../phase6-local/README.md). Kit 0390eb4, EffectCraft beb6afe59, PhotoCraft ac134691e, FilmCraft 7aefe4a0. Three desktop builds and 273 focused tests passed. The official host saved repeats faster. The local build saved changed charts faster. The new glow controls persist as native keys.

## 16 December 2026 · Phase 5 on Mac

[Results and remaining work](docs/system/plan/design/PHASE5.md) · [141 editable packages](../phase5-local/README.md). Kit d67f98d, EffectCraft 600710552, PhotoCraft 01031005d, FilmCraft cca88558. Three desktop builds, 302 focused tests and all 241 compatible engine fixtures passed. All 48 static exports and eight animated comparison pairs matched. The animated 4K CPU fixture fell from 558 to 312 ms per frame. Real-time playback, other GPUs and live executable plugins remain open.

## 16 December 2026 · Three Mac editors

[Phase 4 handoff](docs/system/plan/design/PHASE4.md) · [139 editable packages](../phase4-local/README.md). Shared runtime 17a1548, kit d4c5697, EffectCraft d9b3004e9, PhotoCraft 0213defa7, FilmCraft 267cf733. All three desktop builds and 281 targeted tests passed. Native fixtures covered 235 compatible combinations. All 48 replayed PNGs matched. The isolated two-pass worker remains experimental. See the handoff for hardware limits and unfinished real-project checks.

## 16 December 2026 · Mac authoring and rendering

[Phase 3 measurements, current builds and commits](docs/system/plan/design/PHASE3.md) · [131 examples and projects](../phase3-local/README.md). The three editors use kit 6da6108. Studio and the CLI are at 3b1b2c9. Local builds and 237 targeted tests passed. All 221 supported combinations ran in engine fixtures and all 172 other combinations were refused by the verifier. EffectCraft matched 192 timed outputs and 48 final replays. GPU precision fallbacks and human workflows remain open.

## 16 December 2026 · Mac plugin workspaces

[Phase 2 handoff](docs/system/plan/design/PHASE2.md) · [Try the examples](../phase2-local/README.md). Studio and three editors built locally. API 1.36, 156 targeted tests passed, 213 native template combinations and 48 matching EffectCraft frame exports. Live guest execution and full production and platform coverage remain open.

## 16 December 2026 · Local Phase 1 handoff

[Builds, exact local commits and remaining checks](docs/system/plan/design/BUILD-10H.md) · [Try a package](docs/system/plan/design/TRY-PHASE1.md) · [EffectCraft comparisons](docs/system/plan/design/LOCAL-VERIFY.md). All eight rounds are integrated. Mac and Archbox share the pinned source and 133 packages. The Mac passed 35 targeted native tests, including coverage of 207 template and editor pairs. Manual UI consent, playback, recovery and Linux runtime checks remain open. No push or release.

## 15 December 2026 · 23:43 UTC · Lens, grain and the full template catalog

[Handoff](docs/system/plan/design/BUILD-10H.md). All 198 supported template and editor combinations passed CLI verification and native fixtures. Mac and Archbox share 130 packages. [Render samples and limits](docs/system/plan/design/LOCAL-VERIFY.md).

## 15 December 2026 · 23:15 UTC · Eight native timing operations and two reference charts

[Handoff](docs/system/plan/design/BUILD-10H.md). API 1.33 and three editor pins synchronized. 126 packages, local desktops built, 30 targeted native tests passed. [Second chart and diffusion measurements](docs/system/plan/design/LOCAL-VERIFY.md) compare two editable approximations to isolated website subsets. Next up is exact CPU rendering performance.

## 15 December 2026 · 22:54 UTC · Line screens, soft glow and disc contacts

[Handoff](docs/system/plan/design/BUILD-10H.md) and [measured results](docs/system/plan/design/LOCAL-VERIFY.md). API 1.31, four matching source heads, 114 Off imports. Whole-layer physics survived selection reordering checks, undo and reopening. Original CRT and Glow subsets still differ in output. Verification continues locally.

## 15 December 2026 · 22:35 UTC · Desktop, authoring and performance evidence

[Measured results](docs/system/plan/design/LOCAL-VERIFY.md) and [handoff](docs/system/plan/design/BUILD-10H.md). Same 26 rendered images after transfer optimization. Rust and C++17 author tools, three private editor launches, 86 scoped checks and 108 Off imports. The original CRT pattern scales by display height. The current local pattern uses a fixed source pitch. New controls should preserve old files.

## 15 December 2026 · 22:28 UTC · Local editor tests and optical comparisons

[Handoff](docs/system/plan/design/BUILD-10H.md). The source gate opened local verification. All three apps built on Mac, and the latest shared kit 3f07cfe is pinned in EffectCraft d2333aa0b, FilmCraft cee08aae and PhotoCraft f284e60bb on both hosts. All 24 targeted editor checks passed on this pin. Desktop rebuilds, fresh-profile launches and transfer timings continue. No automated grants, publication or release.

## 15 December 2026 · 21:49 UTC · Bounded capability paths integrated

[Handoff](docs/system/plan/design/BUILD-10H.md). Kit 67779fc, EffectCraft 29cc9394c, FilmCraft 41dea332 and PhotoCraft 9d199ca99 match on both machines. One-use offline numeric baking, nine curve mappings, all four v9 panels, video GPU comparison with CPU fallback and EffectCraft export refusal handling are in source. 102 matching archives. Start Ash’s authorized local verification with EffectCraft. No runtime evidence yet. Keep executable guests outside editors.

## 15 December 2026 · 21:25 UTC · Rounds 7 and 8 integrated

[Handoff](docs/system/plan/design/BUILD-10H.md). All workers finished. Kit a9ae333, EffectCraft be91c218a, FilmCraft dfbdd4f7 and PhotoCraft c09d70db1 match on both machines. API 1.29 includes authorable optical kernels, animation, physics, higher-depth selections, clip automation and panel tools. 98 matching package hashes. Offline Wasmtime color math is experimental. Builds, tests, launches and benchmarks stay deferred pending capability integration. No runtime or performance claim.

## 15 December 2026 · 20:51 UTC · Round 6 integrated, capability work first

[Handoff](docs/system/plan/design/BUILD-10H.md). Mac and Archbox have matching kit f17af5e, EffectCraft 4fe8e4c1e, PhotoCraft a72f02023 and FilmCraft 6f2c94a9. All workers finished. API 1.26 adds authorized Volume envelopes and shared preview reuse. 81 matching archives. Static checks only. Ash requires missing capabilities and integration before any build, test, launch or benchmark. Keep them deferred at deadline if gaps remain.

## 15 December 2026 · 20:19 UTC · API 1.25 and rounds 2–4

[Handoff](docs/system/plan/design/BUILD-10H.md) records the seven priorities, exact heads, limits and deferred checks. All three editors pin 6264b19. Mac and Archbox agree on 72 editable pairs and eight reference packages. Local color classification, generated C++17 authoring, two donors, native geometry and audio edits have source implementations. GPU paths are opt-in and WebAssembly remains a separate experiment. Static checks only. All current delegates finished. The original window continues.

## 15 December 2026 · 19:29 UTC · Authoring native rig and marker defaults

[Handoff](docs/system/plan/design/BUILD-10H.md). API 1.23, Studio paired handles, a focus tool for Portrait and package-bound native defaults for Carousel and Minutes are integrated in source. 65 editable examples plus eight reference packages match on Mac and Archbox. Source checks and dependency metadata only. No build or test results.

## 15 December 2026 · 19:23 UTC · Six implementation areas

[Handoff](docs/system/plan/design/BUILD-10H.md) records commits, permissions, deferred verification and the updated parallelism instruction. Three scoped editor delegates finished. Recipe API 1.22 and all three native pins match on Mac and Archbox. All 71 package hashes agree. The separate Iris worker and optional Studio GPU backend remain experiments. No builds, tests, CI or launches.

## 15 December 2026 · 19:07 UTC · Discrete package controls and six priorities

[Handoff](docs/system/plan/design/BUILD-10H.md). All four native pickers and Studio use recipe API 1.21. Press and Chair bring the total to 69 matching package hashes on Mac and Archbox. Old profiles reject discrete parameters. Continue the six source priorities through 00:42 UTC. No compilation, execution or tests.

## 15 December 2026 · 18:59 UTC · Portable fragments and template search

[Handoff](docs/system/plan/design/BUILD-10H.md). Both machines have kit and app pin 68cf18e, EffectCraft 32b624623, FilmCraft 18f6401b and PhotoCraft f0242cef8. Four portable calculation files expand into ordinary bounded fields. The template browser previews variations before replacing a draft. Quay, Rebound, Crest and Screenprint bring the library to 59 editable pairs and eight references. All 67 package hashes match. No builds, tests or launches. Next source slice is author-defined discrete controls across the native pickers.

## 15 December 2026 · 18:48 UTC · Animated 3D formations

[Handoff](docs/system/plan/design/BUILD-10H.md). Both machines have kit and app pin d6fe356, EffectCraft 4d48c5f06, FilmCraft 93cda251 and PhotoCraft 543276d44. Recipe API 1.20 provides an independent time coordinate. Studio and craft-ext can add an orbit to an authored path. EffectCraft can inspect the new solids at a chosen pose and bake their motion into one native edit. Turntable, Cadence and Blossom bring the examples to 55 editable pairs and eight references. All 63 hashes match. No builds, tests or launches. Next source slice is reusable author blocks with named inputs and explicit connections, expanded within the existing field limit.

## 15 December 2026 · 18:40 UTC · Pulse measurements and author sequences

[Handoff](docs/system/plan/design/BUILD-10H.md). Both machines have kit and app pin 55d7838, EffectCraft ec26027fd, FilmCraft e746e1d6 and PhotoCraft 8a686dba7. API 1.19 adds opt-in color, tonal range and shot inputs for Pulse. Studio accepts explicit local sequences and keeps a synchronized frame cursor. FilmCraft reuses the consented readings and shows measurements on hover. Cast, Rangefinder and Refrain bring the library to 52 editable pairs and eight references. All 60 package hashes agree. Only source inspection, rustfmt and local metadata. Next is native 3D motion for Formation.

## 15 December 2026 · 18:29 UTC · Gradients and selected pixel displacement

[Handoff](docs/system/plan/design/BUILD-10H.md). Both machines have kit and app pin fedc689, EffectCraft 9fbb840bb, FilmCraft 55fcbf91 and PhotoCraft 7833084a2. Gradient files transfer between RGB effects, light paths and 3D tints. PhotoCraft profile v2 adds selected offset samples at API 1.18, private detail comparison and smaller writes. 49 editable recipe pairs and eight references. All 57 hashes match. Static checks and local dependency metadata only. Next source slice is additional typed inputs from the existing Pulse meter.

## 15 December 2026 · 18:15 UTC · Transitions and editor compatibility

[Handoff](docs/system/plan/design/BUILD-10H.md). Both machines have kit 2824a1a, EffectCraft ad6c731ea, FilmCraft 5c863b84 and PhotoCraft 33dc76292. The SDK, Studio and CLI turn variations into editable transitions and can share repeated blocks. Crossfade, Contrail and Handover bring the examples to 42 editable pairs and eight reference packages. The four native pickers and targeted exports share versioned adapter profiles. The evaluator shares bound calculations. All 50 hashes agree. No builds, tests or performance measurements. Next source slice is an editable multi-stop gradient tool for grades, raster effects and lights.

## 15 December 2026 · 18:04 UTC · Named variations

[Handoff](docs/system/plan/design/BUILD-10H.md). Kit 1d60531, EffectCraft 78d6356a3, FilmCraft 9717b73e and PhotoCraft 686f2ab1a match on both hosts. Studio, craft-ext and the Rust SDK can collect named control sets into one package. Try Duet for all three, Transit for Beacon, Impression for Portrait and Panel for Dialogue. All 47 package hashes match. Local dependency metadata, diffs and formatting only. Compile, regeneration and runtime checks remain deferred.

## 15 December 2026 · 17:48 UTC · Selected raster programming

[Handoff](docs/system/plan/design/BUILD-10H.md). Kit 505dc3a, EffectCraft ed15a06b2, FilmCraft bd11a5c9 and PhotoCraft e2e4f9bae match locally on Mac and Archbox. API 1.16 offers five bounded Portrait inputs. Relief, Silk and Woodcut bring the catalog of examples to 35 editable recipe pairs and eight references. Static formatting, diff, dependency and package hash inspection only. The next authoring slice is a reusable set of named control variations for a single package, with native previews and no new grants.

## 15 December 2026 · 17:43 UTC · Pulse color animation

[Handoff](docs/system/plan/design/BUILD-10H.md). Both machines have kit 8ab12e0, EffectCraft eb6eeb562, FilmCraft 43e980d9 and PhotoCraft 1a320ae81. Pulse authors can animate exposure and six color channels on existing measurements. Studio plots each track. FilmCraft proposes one editable Color Grading effect. Daybreak and Footlights bring the examples to 32 recipe pairs plus eight references. File hashes agree. Runtime checks remain deferred.

## 15 December 2026 · 17:38 UTC · Independent path and appearance

[Handoff](docs/system/plan/design/BUILD-10H.md). Kit 4c5d0e7, EffectCraft 239b15173, FilmCraft 15787505 and PhotoCraft 3b1bf3ff4 are local on both machines. API 1.14 lets one program control path, tint and shape. Studio and the CLI can copy the style while preserving a different path. Spindle and Solstice raise the total to 38 matching packages. No compilation, tests or launches.

## 15 December 2026 · 17:32 UTC · Field geometry and lighting

[Handoff](docs/system/plan/design/BUILD-10H.md). Both hosts share kit 3d43e6e, EffectCraft 35a95bf3e, FilmCraft c2d5df94 and PhotoCraft f80f7916d. API 1.13 brings seven geometry and shading operations, weighted admission and review summaries to native adapters. Try Orrery, Velvet, Dapple and Locket. All 36 package hashes match between machines. CLI reproduction and runtime checks remain deferred.

## 15 December 2026 · 17:23 UTC · Branch extraction and portable brush presets

[Handoff](docs/system/plan/design/BUILD-10H.md). Inspect and extract intermediate results in Studio or the author SDK. Editor adapters use the same fixed-size ZIP framing at 4b4f440. Kit 14c5068 adds author-only pressure baking and pack composition. EffectCraft 22e852446, FilmCraft a2d79053 and PhotoCraft 2a71d2535 match on both machines. Static inspection and metadata only. Next source slice targets reusable procedural shape and lighting operations.

## 15 December 2026 · 17:16 UTC · Reusable programs and local samples

[Handoff](docs/system/plan/design/BUILD-10H.md). SDK, Studio and CLI combine fields. Estuary reuses Portrait math in Grade. Ribbon maps a light path onto native 3D cubes. Studio accepts bounded local photos and paired WAV samples. FilmCraft adjusts detection using cached microphone energies. Matching kit and pin e269bdb, EffectCraft 0b66d0598, FilmCraft df43e9e9, PhotoCraft ff8ffdb7f. All 32 package hashes match. Source and metadata review only.

## 15 December 2026 · 17:05 UTC · Color tables in Grade packages

[Handoff](docs/system/plan/design/BUILD-10H.md). The kit now imports local .cube files in the SDK, CLI and Studio. Dusk carries its table into all three editors under API 1.12. Kit 2dc4206, runtime e01dd33, EffectCraft d956e3e2a, FilmCraft f19c6e67, PhotoCraft a7cf811fc. Matching heads and 30 package hashes across both machines. No builds or tests.

## 15 December 2026 · 16:56 UTC · Curve authoring and target lifetime

[Handoff](docs/system/plan/design/BUILD-10H.md). Studio and SDK efe7cea can draw editable paths and palettes. Runtime 981b8b9 interprets their existing Mix operations. EffectCraft 0dee7e8ea and FilmCraft e73c4f34 retire reviews on frame changes, including round trips. FilmCraft tracks selection changes from playback. PhotoCraft d18badbf9 remains current. All 29 package hashes match across machines. No builds or tests.

## 15 December 2026 · 16:50 UTC · Portable color pickers

[Handoff](docs/system/plan/design/BUILD-10H.md). All three editor adapters now accept Tritone with three authored RGB controls. Kit 981b8b9, EffectCraft e4eee28bc, FilmCraft c2cbff39, PhotoCraft d18badbf9. Matching heads and 27 package hashes on both hosts. Static inspection only.

## 15 December 2026 · 16:45 UTC · PhotoCraft preview and output

[Handoff](docs/system/plan/design/BUILD-10H.md). PhotoCraft 558ce646b can stage a separate raster copy for Portrait and Grade. Before and after thumbnails come from the same pass. The worker can reuse an immutable input and low band from the same grant. Kit pin 06500cb, EffectCraft 74a93aba5, FilmCraft 7ba0909b. Matching local heads and 26 package hashes on Mac and Archbox. Runtime qualification pending.

## 15 December 2026 · 16:39 UTC · Shared brush packs

[Handoff](docs/system/plan/design/BUILD-10H.md). Kit d9d7d80 and all three editor pins match across machines. Shade adds a painted light holdout to EffectCraft 9be93f774. Author a common pressure-independent pack for PhotoCraft and EffectCraft. FilmCraft c8a9d83d does not opt into mask painting. PhotoCraft c793cad45 keeps pressure input. All 26 package hashes match. Builds and runtime checks remain deferred.

## 15 December 2026 · 16:33 UTC · Visual plugin authoring

[Handoff](docs/system/plan/design/BUILD-10H.md). Kit 4c6e149 adds a shared author palette and templates after runtime pin 0ee2e6e. All three editors negotiate v2 programs. Studio has live block editing and single-edit keep or cancel. Examples now include Copper, Newsprint and Scatter. Matching SHA-256 for all 25 packages on both machines. Static inspection only.

## 15 December 2026 · 16:25 UTC · Animation and clip analysis

[Source checkpoint](docs/system/plan/design/BUILD-10H.md). Kit 7fce9f8 adds Drift after Pulse. EffectCraft 40a901247 bakes particle curves. FilmCraft 9cad002f meters a clip and writes exposure keys. PhotoCraft 57c0c1cbe shares the pin. The 22 package hashes and local heads match across hosts. Runtime validation remains deferred.

## 15 December 2026 · 16:11 UTC · Brush authoring and 3D placement

[Source checkpoint](docs/system/plan/design/BUILD-10H.md). Kit `f9aab1a` and all three app pins match on both hosts. Studio and the SDK can edit brush packs. EffectCraft `d0f9d8bc1` can stage a Formation as editable native solids. FilmCraft `7e437491` and PhotoCraft `bd44bb606` share the reader. All 18 package hashes match. No compilation, tests or launches for these changes.

## 15 December 2026 · 16:04 UTC · Local authoring checkpoint

[Studio, Mend and current source revisions](docs/system/plan/design/BUILD-10H.md). Standalone Studio `9a3024b` follows the editor pin `fa66ecd`. PhotoCraft `f46d294ff` stages Mend in a separate layer. Five references and eleven authored packages match across hosts. Static inspection and offline resolution only. Source work continues.

## 15 December 2026 · 15:47 UTC · Active source checkpoint

[Local heads and deferred checks](docs/system/plan/design/BUILD-10H.md). Kit `febfd89` adds named author programs, package sliders, starter and fork commands, and Grade in all three editors. EffectCraft `358165940`, FilmCraft `deda0b30` and PhotoCraft `840455950` pin this kit. All 14 package hashes match across hosts. No builds or tests for these changes.

## 15 December 2026 · 15:24 UTC · Phase 1 source integrated

[Handoff, exact revisions and deferred checks](docs/system/plan/design/BUILD-10H.md). Local Mac and Archbox branches match for kit `e179b6c`, EffectCraft `20df74328`, FilmCraft `da7c3808` and PhotoCraft `bdb009f12`. Recipe API 1.2 connects explicit consent to one native target, a private preview and one undoable adoption. The three reference packages and six authored variations match across hosts. Warm kit checks and static inspection only. Editor builds, tests, runtime and recovery checks await Ash’s direction.

## 15 December 2026 · 14:42 UTC · Phase 1 handoff

[Source, pins and priorities](docs/system/plan/design/BUILD-10H.md). Kit 269d937 on Mac and Archbox. All three forks now contain bundled operation paths. The .craftplugin files exist and identify the corresponding operations. Connecting reviewed files to explicit, consented editor invocation is next. Final editor checks and builds are deferred at the owner’s request.

## 15 December 2026 · 14:32 UTC · local editor integration

[Development handoff](docs/system/plan/design/BUILD-10H.md) · [Nine workflows](docs/system/plan/design/NINE.md). Kit 7963c95 includes the shared review crate, pressure brush packs and nine CPU examples. The separate Wasmtime experiment ran a grade on 4,578 pixels. FilmCraft and PhotoCraft have engine review APIs. Receipt matches stay Off. Work is underway on Beacon, Dialogue and Portrait. No installed proof or publication.

## 15 December 2026 · local kit development

**13:54 UTC · [First author workflow](docs/system/plan/design/START.md).** Kit `5ba7437` creates, builds,
tests, packs and inspects a fixed Glow recipe. The exported package matched its test receipt on two fresh
walks. All 147 targeted release tests passed, including independent CPU pixel checks and the three offline
workloads. No installed tests, editor changes, signing or pushes. Next, bind an Off import to the tested
bytes and the native selection in each editor. Explicit Enable and a cancellable private preview still need
editor work. [Roadmap](docs/system/plan/design/ARCH.md) · [300 target cases](docs/system/plan/design/coverage/coverage-summary.md).

## 15 December 2026 · Three-editor design run

- **13:17 UTC · architecture roadmap and 300-product coverage added; first kit slice coded locally (design docs only in this repo).** At 13:00 the owner allowed initial local kit development in parallel with design, keeping testing, explicit Enable and installed qualification in the plan. [ARCH](docs/system/plan/design/ARCH.md) is the map above [START](docs/system/plan/design/START.md): a small core, typed optional capability families, thin adapters, eight release tranches with version, fallback and migration rules, permissions and performance gates, each statement labelled signed, proposed, coded locally or measured (nothing is measured). [Coverage](docs/system/plan/design/coverage/coverage-summary.md) maps the 100 current ranked targets per source app: on paper the basic task of 61 is reachable when author code lands (T2), 234 by the last tranche, 64 are excluded (35 network, 29 external integration) and 2 unplaced; no ranked product is reachable from the Glow base alone. The package format is resolved at design level as the lead's default (LD1: one stored `craft.v1` member, one byte form, schema ID `craft.glow.strength.1`). Kit snapshot: `plugin-system` at `963e59c`, three local commits over design pin `7c9c70be34e1` (SDK facade and consumer fixture, pure Core rules, author docs); 71 targeted crate tests reported passing by the supervisor, not run by the lead. Nothing installed, nothing pushed.
- **12:57 UTC · design run closed with a developer start page (design only).** The owner changed the team at 12:43 to one Fable 5.2 High lead and two Astra 6.3 High design slots; both staffing managers and their workers were cancelled. The hand-off is [START](docs/system/plan/design/START.md): signed decisions, the first test to write (compile the unchanged 13-line Glow from a separate crate, plus the pure recipe rules), phase order, owner choices and owed proof. Two closing checks changed it: the Glow package format is still undecided and blocks reading real packages (lead decision LD1); and **all three editors need a native selection revision before Enable is wired**, which corrects the earlier note that PhotoCraft had one. Starting development is the owner's decision (O0). Nothing is built, installed or pushed.
- **12:18 UTC · vote batch VB3 signed (design only).** Both leads adopted [VB3](docs/system/plan/design/VB3-vote-batch-3.md): the CLI r2 reference, Glow oracle to independent QA, strict twin held, A5 (Enable binds to the native selection), PhotoCraft single-step grant and Session::start Match check, the two-arm L-049 first check, errata to VB1 row 11 and FP1/CP1, and 31 Archbox rows. No installed proof yet.
- **11:36 UTC · vote batch VB2 signed (design only).** Both leads adopted 21 reviewed designs ([VB2](docs/system/plan/design/VB2-vote-batch-2.md)), including the author CLI and the SDK prelude for the 13-line Glow, and four decisions: Pack rebuilds from the frozen source and refuses on divergence; the SDK Image names recipe nodes; the 11 SDK names; Match by manual paste as the default (owner may decide otherwise). None of it is built at the kit pin.
- **11:32 UTC · walkthrough erratum E01 signed (design only).** Both leads adopted [E01](docs/system/plan/design/E01-r5c-walkthrough-erratum.md) ([V11](docs/system/plan/design/V11-e01-erratum-vote.md)): for the first private picture, an author copies the passing test line before pack, and each editor requires Match on its Off import before any local Enable. Signed r5c is unchanged. The blind walk AU8 runs on r5c + E01 + GUIDE-r7c.
- **11:05 UTC · vote batch VB1 signed (design only).** Both leads adopted 13 reviewed designs and one decision ([VB1](docs/system/plan/design/VB1-vote-batch-1.md), Astra's [vote](docs/system/plan/design/VB1-astra-vote.md)): FC playback clock, FC same-PTS frame identity, FC submit and upload flush, EC first accepted present (EC A/P1 held), revoke wording, permissions, Retry, audio validation B10, residual fixtures, diagnostic priority (Option A), EC launch fixture, the release check schedule and the N4 edits. The reviewed export-staging text 431d6759 now governs everywhere. No installed proof yet.
- **10:18 UTC · base contract signed (design only).** Both leads signed contract revision 5, [r5c](docs/system/plan/design/D04-contract-r5c-candidate.md) ([V10](docs/system/plan/design/V10-base-contract-vote.md)), after reviews R05 and R05b. It holds only what the first private picture binds, and a later-phases table sends every other clause to its gate. Revision 2 governs the rest. Nothing is built.
- **09:43 UTC · first working path agreed (design only).** Both leads signed [FP1-r3](docs/system/plan/design/FP1-first-working-path-r3.md) and its speed gate [CP1-r3](docs/system/plan/design/CP1-copy-map-and-gate-r3.md) ([V09](docs/system/plan/design/V09-first-path-vote.md)), after two independent reviews each. The base is one author file of 13 lines with one `strength` control and one preview of a Glow, the same package in EffectCraft, FilmCraft and PhotoCraft. It rests on six shared guarantees and two native changes per editor. No speed claim. Nothing is built; the owner's go-ahead to build and run installed editors (L-049) is still needed.
- **08:53 UTC checkpoint 7.** 22 Medium design workers sent on two machines (12 Mac, 10 Archbox) with a staffing
  manager on each, after the pool fell to one agent at 08:30. 171 design files are committed on `plugin-system`
  (home `1ac31f9` plus this commit); **0 chapters are accepted** and nothing has run in an editor. On paper, 30
  of 600 product rows are routed, 83 need a named native change, 406 are gaps, 65 are excluded and 16 unknown.
  The contract revision 3 is a candidate and its review says it is not ready for a vote. Limits register:
  [LIMITS](docs/system/plan/design/LIMITS.md) (rows to L-061, 3,830 extracted findings). Seats, threads and the
  packet backlog: [QUEUE](docs/system/plan/design/QUEUE.md).
- **07:17 UTC checkpoint 5** (first stamped 07:20). 20 to 23 design agents on two machines (owner: about 10 on
  Archbox in addition to
  10 to 15 on the Mac). 27 drafts and reviews are committed on `plugin-system`; **0 chapters are accepted** and
  nothing has run in an editor. Ten independent checks came back and each says revise. The single list of what
  the design cannot do yet is [LIMITS](docs/system/plan/design/LIMITS.md) (35 rows, three claims withdrawn by
  Fable, Astra's vote owed). Live seats, review backlog and owner decisions:
  [QUEUE](docs/system/plan/design/QUEUE.md). Atlas frames 03 and 06 redrawn, 07 added.

Start with the [design brief and live queue](docs/system/plan/design/README.md). The owner requested a
Fable 5.2 High and Astra 6.3 High design partnership covering EffectCraft, FilmCraft and PhotoCraft,
shared SDK and host changes, phased releases, and later suite portability. Local packages only.
The existing [API 4 record](docs/system/plan/README.md) remains the evidence baseline.
Recheck the 55 integration points in changed files against the [current snapshots](docs/system/plan/design/BASELINE.md).
No implementation, distribution work, publication or approval of ADR 0003 is implied. No host gate has passed.

- 15 Dec, 06:45 UTC · checkpoint 3. Both leads voted on one merged contract ([merge record r2](docs/system/plan/design/D03-merge.md)).
  [D04 r2](docs/system/plan/design/D04-contract.md) takes Astra's revisions; [D10](docs/system/plan/design/D10-evidence.md)
  records the proposed performance and evidence standard. Wave 3 runs 15 agents on the Mac and Archbox under the
  owner's 15 December amendment. Live roles, limits and next actions are in the
  [queue](docs/system/plan/design/QUEUE.md). Nothing has run in an installed host: every capability is at best
  expressible on paper.

## 13 December 2026 · P5: one entry point, eight gating rows, method audited

Final synthesis, 14 December 00:20 UTC: the engagement closed with no worker running. Read the
[entry point](docs/system/plan/README.md) first; validation and counts are in the ledger's last checkpoint row.

The plan's single entry point is [docs/system/plan/README.md](docs/system/plan/README.md), refreshed from RI3
and swapped in at 22:27 UTC (2765fab). It keeps the EffectCraft → FilmCraft writer proof first. Eight installed
converted rows pass `xtask joins docs --gates`: SC038, MN112, TG174, PR071, AC116, AE029, PC035 and SolidCraft SO121 round 6
(RB205, RB206; first committed 23:11 UTC, c1097f0), the first installed row for an app added under owner steering 3. Each pass is a
document check on paper models. No app, guest, runner or cache ran, and no host delivery gate has passed.

The method was audited by a second model. AX1 and AX2 found admission clauses and draw-domain bands that select
draws to expose faults, which amended X70(7) bars. AX4 refuted one escape claim (MN112) and found the other two
turn on an unstated strength domain: under [0,1] a guest capping strength at 0.5 passes. Round 18 of AE029 and
PR071 split (CV30 accept, CV31 reject: a warm cache key rounded to 0.001 passes); round 19 (PX19) drew rejects from
CV32 and CV33 (a 0.0001 key; history stored at 0.001 because no within-cell edit is undone; a 0.01-wide band key). No round 20 runs under P5. Installed strength credit is unstated;
covering only the strengths the rows actually run is a provisional reading, not the rows' text. MN112 round 5 removes its band and was installed at 23:06 UTC after RB185 and RB186b
accepted it (RB186 was replaced after AD1 showed its figure used a reading the pinned source does not).

More apps (owner steering 3): first converted rows now exist for DeckCraft DK001, NoteCraft NC095 and CadCraft
CC125, beside PDFCraft, MailCraft, GridCraft and SolidCraft. The seven first-round correctness reviews each
reported a domain-specific finding by 22:33 UTC. Live state
of every row is in the [ledger](docs/system/plan/LEDGER.md).

## 13 December 2026 · First writer proof passes its document gates

At 21:40 UTC both rows of the EffectCraft to FilmCraft writer proof pass `xtask joins docs --gates`:
FilmCraft PR071 round 16 (`872123ef68256186`, CV26 and CV27) and EffectCraft AE029 round 17
(`3422376312644699`, [CV28](docs/system/plan/work/CV28-gates-confirm.md) and
[CV29](docs/system/plan/work/CV29-gates-confirm.md)). Seven studies then passed the document validator: EffectCraft,
FilmCraft, SoundCraft, MaterialCraft, TextureCraft, AniCraft and, since 22:15 UTC, PhotoCraft (PC035 round 8,
`058e9b93f51f9e7b`, [RB154](docs/system/plan/work/RB154-pc-review.md) and [RB174](docs/system/plan/work/RB174-pc-review.md)). These are document checks on paper models.
No app render, export, guest, runner or cache ran, and the in-app proof is still owed. Status of every row
under review is in the [ledger](docs/system/plan/LEDGER.md).

## 13 December 2026 · Product selection and cross-app tests

The [product guide](docs/system/products/README.md) joins the existing inventories and
additional research into 24 samples of 100 across 22 hosts. There are 123 functional graph
products and 100 VS Code references in that count. The samples include historical tools and
use different prominence signals. `xtask products docs --sample` exports the 2,400 selected
rows. Search by study for reserves. The [adapter cases](docs/system/products/proofs.md)
and [multi-entry tests](docs/system/products/composition.md) are proposals. Keep the first
EffectCraft and FilmCraft writer check ahead of feature work. No delivery grade changed.

## 13 December 2026 · Video plugin investigation

The [video plan](docs/system/video/README.md) adds two 100-product inventories and
a separate [298-entry Sapphire census](docs/system/video/sapphire.md). The first
[engineering recommendations](docs/system/video/changes.md) address independent source
bindings, tracking on a selected side of a cut, large frames, capture controls and editable graphs.
The [capability map](docs/system/video/capabilities.md) links 498 cases to 33 shared requirements
with separate SDK, EffectCraft and FilmCraft responsibilities and checks for failure.
**[16 of 16 research assignments](docs/system/video/reviews.md#16--final-plan-and-evidence)
have results.** The [first vertical slice](docs/system/video/README.md#first-vertical-slice)
uses one coverage package through E8 and F5. Test two successive strengths so the writer
cannot pass with the first plane. Keep a late tracking Job separate from reuse of saved
source samples. No app, SDK implementation, dependency pin, policy or delivery gate changed.

[Review 15](docs/system/video/reviews.md#15--independent-delivery-challenge) recovered the
[performance checks](docs/system/video/reviews.md#11--performance-and-placement) and completed
the [restart review](docs/system/video/reviews.md#13--containment-and-project-safety).
Test saved output choices separately from previews, track a held picture through moving
effects and verify interior audio cues. The queue command holds enqueue authority.
The exporter writes to the host stage. All delivery proofs remain open.

[Review 14](docs/system/video/reviews.md#14--two-host-crosswalk) joins
[20 product families](docs/system/video/crosswalk.md) across both samples. Eight pairs differ
in grade. On paper, [AE](docs/system/video/ae.md) has 41 full, 54 partial and 5 blocked
tasks. [Premiere](docs/system/video/pr.md) has 41 full, 44 partial and 15 blocked.
The [Sapphire recount](docs/system/video/crosswalk.md#sapphire-recount) finds 241 shared,
40 needing FilmCraft binding alone, three needing binding and other work, and 14 with
other gaps alone. Read [prior results](docs/system/video/reviews.md#results) as dated checkpoints.

- Keep the 16 [AE](docs/system/video/ae-evidence.md#additional-cases) and 16
  [Premiere](docs/system/video/pr-evidence.md#additional-cases) alternatives outside the grades.
- [Automation](docs/system/video/ae-automation.md) and [editing](docs/system/video/pr-editing.md)
  need separate layer-pair placement and timeline edits. [Scene inputs](docs/system/video/scene-inputs.md)
  distinguish private geometry from sampled host data. [Media](docs/system/video/media.md)
  separates packet supply, pure decode and approved output.
- [Review 12](docs/system/video/reviews.md#12--sdk-and-panel-usability) traces five
  [Rust entries](docs/system/video/authoring.md) through the proposed editors.
  Check handles against rendered pixels, preserve untouched values on Tab and settle
  a multi-field nudge in one undo. The scratch tests used substitute SDK contexts.
- The [minimum bundles](docs/system/video/crosswalk.md#minimum-bundles-in-proof-order)
  order the next checks by dependency. Displaying a second clip supplies no render input.
  Price the [complete path](docs/system/video/performance.md) through validation and delivery.
  These are advisory findings. The first proof remains [Base and E0](docs/NEXT-WORK.md).

## 13 December 2026 · API 4 design review complete

**24 of 24 design passes recorded. No implementation gate has passed.**
The [design index](docs/system/README.md) describes one local package, per-entry activation
and shared host contracts for 22 apps. The [work record](docs/system/work-plan.md#record-of-completed-work)
covers D115–196 and the checks behind them. [O1–O18](docs/system/decisions.md#left-for-the-owner)
remain recommendations. This work is local to the `plugin-system` branch of `plugins-home`.
Product repositories, pins, remotes and the catalogue were left alone.

- **Coverage.** The [host index](docs/system/apps/README.md#checked-product-workflows)
  accounts for 332 distinct product cases. **72 are buildable on paper, 207 have a named loss
  and 53 are blocked.** The 1,149 editor operations and 141 API requirements have separate
  grading rules. [All 2,300 inventory tasks](docs/system/needs/workflows.md) now have individual
  proposed checks. None of those counts measures compatibility.
- **Final integration.** Pass 24 added [300 audio cases](docs/system/needs/checks/audio-workflows.md)
  and corrected the carrier, trigger and spatial requirements. The underlying study still has
  34 direct tags and 266 grouped IDs. The [delivery plan](docs/system/roadmap.md#cases-the-caller-must-exercise)
  now tests revocation after broker handoff but before any file moves. It separates the first
  CPU comparison from later plugin GPU support and specifies code-free conformance at L0.
- **Evidence still needed.** No generated SDK or installed API 4 plugin has been verified in an app.
  Require [reader and recovery tests](docs/system/research/persistence-review.md#acceptance-matrix),
  trusted input, scoped execution, changed output and [target measurements](docs/system/compute.md#comparison-protocol).
  LoopCraft lacks source verification, WordCraft needs a writable target and Craft Anything lacks
  a graded product study. [EffectCraft preview parity](docs/system/research/delivery-review.md#which-old-behavior-needs-a-new-test)
  still blocks retirement.
- **When implementation is authorized**, start with [Base and E0](docs/NEXT-WORK.md).
  First catch an incorrect EffectCraft frame. Carry the identical coverage file to FilmCraft.
  Then prove the same offline checker in WordCraft and DesignCraft.

## Review history · passes 01–23

The entries below describe the evidence at each pass. Later corrections and counts above take precedence.
Use the [final record](docs/system/work-plan.md#record-of-completed-work) to follow work across passes.

- Recovered the interrupted runtime and video host revisions, plus [Photoshop](docs/system/needs/photo-ops.md)
  and [Office](docs/system/needs/office-ops.md) studies. The initial [host index](docs/system/apps/README.md) covered
  322 of 332 product rows, with 114 buildable on paper, 153 with loss and 55 blocked. Pass 08 includes
  the ten remaining AniCraft rows. [Source checks](docs/system/apps/provenance.md)
  cover selected symbols in nine more hosts. LoopCraft lacks a local checkout.
- The [independent motion check](docs/system/needs/checks/motion-recount.md) found 176 of 234 operations
  consistent across two API chapters at the reviewed revision. Seventeen have SDK disagreements, 36 lack a
  complete operation and five remain excluded. These are design judgments. No production host has passed.
- [Decisions](docs/system/decisions.md) D115–117 require guarded desktop execution, authenticated immutable
  compiled snapshots and separate mutable guest state per effective authority. A shared package mailbox and
  explicit session records retain coordinated UI. The old unguarded measurements cannot qualify this runtime.
- Pass 02 aligned the [twelve author examples](docs/system/sdk-examples.md) under D118. Diffusion shows a
  placement editor with private preset previews. Bells separates bank selection and folder access from
  live sample playback. The [review record](docs/system/work-plan.md) lists the static checks and remaining
  proof. Pass 04 supplied the bank index and fixture hashes.
- Pass 03 applied D119 to [UI](docs/system/ui.md), the SDK and host plans. The [pinned sources](docs/system/research/ui-audit.md#settled-input-and-saved-places)
  show why a trusted prompt needs verified input before events merge. LightCraft's locked revision was
  unavailable. The [bounded checks](docs/system/research/ui-audit.md#bounded-checks-of-the-ui-proposal)
  cover ordering, review expiry, paging and drawing. All host proofs remain open.
- Pass 04 applied D120–122 across audio timing, stream admission, bank identity, offline cancellation
  and bound clip analysis. The [audio check](docs/system/needs/checks/audio-contract.md) moves three
  workflows to partial coverage. Across 322 assessed product rows, 111 are buildable on paper, 156 have
  losses and 55 are blocked. [Workflow checks](docs/system/needs/workflows.md) track the separate 2,300
  inventory IDs. Group coverage still needs individual review.
- Pass 05 applied D123 to local inference. The [model review](docs/system/needs/checks/model-contract.md)
  found 42 export links and insufficient evidence to reproduce the reported 57 graphs. It checks 69
  workflow IDs and the sixteen model classes. K24 and K75 now have losses. Product totals are unchanged.
  No graph or host is qualified.
- Pass 06 applied D124–126 across six hosts. The [geometry review](docs/system/needs/checks/geometry-contract.md)
  links 600 proposed workflow checks and reassesses 68 product rows. SolidCraft S08 and S09 now have
  partial routes for a stated assembly model and an already decoded static body. No named decoder is
  qualified. The pass 06 count was 111 buildable on paper, 158 with loss and 53 blocked.
- Pass 07 applied D127–130. The [motion review](docs/system/needs/checks/motion-contract.md)
  traces 226 proposed routes, one partial and seven exclusions across 234 operations. It exercises
  keyed edits, retries, a nested builder, preset import and feedback with bounded calculations.
  The [100 EffectCraft checks](docs/system/needs/checks/effectcraft-workflows.md) identify missing
  projections. Nine of 56 product verdicts move to Loss. The [suite count](docs/system/apps/README.md#checked-product-workflows)
  was 102 buildable on paper, 167 with loss and 53 blocked across 322 rows.
- Pass 08 applied D131–133. The [video review](docs/system/needs/checks/video-contract.md) checks
  three source pins, the paired effect measurements, transitions, retime, ripple edits, symbol clocks
  and player replies. [FilmCraft](docs/system/apps/filmcraft.md#checked-product-rows-after-revision-2)
  and [AniCraft](docs/system/apps/anicraft.md#product-workflows) add 200 individual workflow checks
  and reassess 40 product cases. The suite now has 103 buildable on paper, 176 with loss and 53
  blocked across 332 rows. Live proofs and full Test Movie replacement remain open.
- Pass 09 added [311 Figma and FigJam operations](docs/system/needs/figma-ops.md) from 92 public
  help articles. The first reading finds 72 complete routes on paper, 110 partial, 75 missing and
  54 excluded. [FigCraft checks](docs/system/needs/checks/figcraft-workflows.md) cover 100 inventory
  tasks separately. Concurrent votes can leave a stale picture after a merge. None of the 35 prototype
  tasks has a complete author route. Pass 10 independently checks these findings and the design-suite
  product rows. The 332 product verdicts remain unchanged.

- Pass 10 applied [D134–139](docs/system/decisions.md). The [independent design review](docs/system/needs/checks/design-contract.md)
  found four overclaims in the original census. With the proposed changes, 109 of 311 editor tasks
  have complete routes on paper, 84 partial, 64 missing and 54 excluded. Six of 47 product rows
  move to loss. [Suite totals](docs/system/apps/README.md#checked-product-workflows) are 97 buildable
  on paper, 182 with loss and 53 blocked. [DesignCraft](docs/system/needs/checks/designcraft-workflows.md)
  adds 100 inventory checks. No host ran. Public choice, ordered recovery, placement, local playback,
  path exchange and keyed refresh still require implementation proof.

- Pass 11 applied [D140–143](docs/system/decisions.md). The [photo review](docs/system/needs/checks/photo-contract.md)
  traces all 361 operations. The revised design covers 196 on paper, with 88 partial, 61 missing and
  16 excluded. [PhotoCraft](docs/system/needs/checks/photocraft-workflows.md) and
  [LightCraft](docs/system/needs/checks/lightcraft-workflows.md) add 200 proposed tests.
  Sixteen of 56 product rows move to loss. The [suite](docs/system/apps/README.md#checked-product-workflows)
  now has 81 buildable on paper, 198 with loss and 53 blocked. Bounded calculations checked masks,
  brush timing, sensor phase, codec drains and catalogue recovery. Manual checks were sampled.
  No host, codec or model ran.

- Pass 12 applied [D144–146](docs/system/decisions.md). The [Office review](docs/system/needs/checks/office-contract.md)
  regraded 243 operations. The design now covers 98 on paper, with 94 partial, 40 missing and 11 excluded.
  Primary sources cover parts of 70 operations. [GridCraft](docs/system/needs/checks/gridcraft-workflows.md)
  and [WordCraft](docs/system/needs/checks/wordcraft-workflows.md) add 200 proposed workflow tests.
  Bounded checks covered private native trials, pending results, anchored style preservation, coupled
  review decisions and recipient order. XLSTAT moves to loss for chart creation and rerun. The
  [suite](docs/system/apps/README.md#checked-product-workflows) now has 80 buildable on paper,
  199 with loss and 53 blocked. No host ran. Pass 13 checks the remaining host plans.

- Pass 13 applied [D147–151](docs/system/decisions.md). The [publishing and local tools audit](docs/system/needs/checks/publishing-contract.md)
  checks six pinned hosts, 45 product rows and 500 further workflow IDs. DeckCraft K2 moves to loss
  because applying a fragment cannot provide a reusable animation library. The [suite count](docs/system/apps/README.md#checked-product-workflows)
  is now 79 buildable on paper, 200 with loss and 53 blocked. The [inventory](docs/system/needs/workflows.md)
  covers 22 hosts with 2,000 individual checks, 34 direct audio tags and 266 grouped audio IDs.
  Two locked PdfCraft UI sources were unavailable locally. No host ran. Pass 14 reviews authority and isolation.

- Pass 14 applied [D152–158](docs/system/decisions.md). The [isolation review](docs/system/research/authority-review.md)
  follows delegation through publication, cancellation, recovery and observation. Recheck every
  intermediate scope, move a destination once and bind helper input to live authority. Separate
  profile state and store keys. Keep raw debugging in admitted synthetic fixtures. Ten bounded
  calculations and [eleven new conformance cases](docs/system/permissions.md#14-negative-relations-required-in-ci)
  expose remaining risks including observable contention. Host counts and verdicts are unchanged.
  No host or helper ran. Pass 15 checks which platforms can enforce these rules.

- Pass 15 applied [D159–164](docs/system/decisions.md). The [platform review](docs/system/research/platform-review.md)
  separates desktop execution, browser workers and foreground mobile web. Keep runtime choices per
  slot. Withhold live web DSP and native helpers pending independent evidence. A download requests
  a copy. Preserve retired audio records without scanning or loading foreign plugins. Rechecked
  the inventory and retained the 79/200/53 split. No runtime qualification. Pass 16 reviews costs.

- Pass 16 applied [D165–167](docs/system/decisions.md). The [performance review](docs/system/research/performance-review.md)
  rechecked 126 timing triples and reproduced two different output hashes for one SIMD comparison.
  The reported tiling speedup reused a single tile. Count staged copies, cumulative device work
  and outstanding memory. Keep one render deadline across waits. The [test protocol](docs/system/compute.md#comparison-protocol)
  separates correctness, qualification and regressions. No new runtime measurements or verdict
  changes. Pass 17 checks saved data, migration and recovery.

- Pass 17 applied [D168–172](docs/system/decisions.md). The [saved data review](docs/system/research/persistence-review.md)
  tested four pinned format libraries and found that a folder flush failure can return success or
  error with the new file already visible. MaterialCraft's older cleanup can select a newer backup
  for removal. Isolate recovery roots, migrate complete curves, check shared undo by write identity
  and record transfer adoption with the edit. The [24 host cases](docs/system/research/persistence-review.md#acceptance-matrix)
  remain open. No product grade changes. Pass 18 follows an author's workflow.

- Pass 18 applied [D173–177](docs/system/decisions.md). The [Diffusion walkthrough](docs/system/research/author-workflow.md)
  follows a filter and its editor through binding, failed calls, reload, diagnosis and a user-approved
  upgrade. The archived watcher missed lockfile and same-size edits. Order changes before building and
  verify the build inputs by content. Two archive fixtures and bounded checks passed with inert Wasm.
  API 4 compilation and host tests remain open. No grade changes. Pass 19 reviews API scope.

- Pass 19 applied [D178–182](docs/system/decisions.md). The [API review](docs/system/research/api-scope.md)
  matches 65 kinds and 45 extension names across the plans and checks the
  [request process](docs/system/sdk.md#requesting-a-capability) against user workflows.
  Of 141 requirements, 74 are covered on paper and 59 have named losses. Eight others
  fall outside those categories. No host is qualified. Pass 20 independently audits
  the 332 product verdicts and separate operation counts.

- Pass 20 matched the [22 host plans](docs/system/apps/README.md) to 332 distinct study rows.
  The [evidence audit](docs/system/needs/checks/coverage.md) moves seven cases to loss,
  leaving **72 buildable on paper, 207 with loss and 53 blocked**. It separately checks
  1,149 operation IDs and corrects three text edits. Of 2,300 inventory entries, 266 still
  have only grouped audio evidence. Host execution remains unverified.

- Pass 21 reconciled [D183–189](docs/system/decisions.md) across public calls, resource limits,
  publication, queue handling and local host qualification. The [contract review](docs/system/research/contract-review.md)
  records isolated Rust probes, bounded failure cases and the 2,300-ID recheck. No product grade changed.
  The [18 owner choices](docs/system/decisions.md#left-for-the-owner) remain provisional.

- Pass 22 maps [40 migration steps](docs/system/migration.md#10-ordered-migration-steps)
  to the [delivery gates](docs/system/roadmap.md#first-dependency-graph). First prove the same
  coverage effect in EffectCraft and FilmCraft, then the same offline checker in WordCraft and
  DesignCraft. Each of the other 18 hosts has an owner, reviewer and first proof. No gate has passed.
  The [delivery review](docs/system/research/delivery-review.md) found three ways the archived
  pin check could accept invalid inputs. It compared 24 host locks and recovered selected
  LightCraft and PdfCraft UI files. EffectCraft's pre-install preview lacks equivalent behavior
  under inert inspection. Keep retirement open. No product grade changed.

- Pass 23 applied [D190–196](docs/system/decisions.md). The [independent challenge](docs/system/research/final-challenge.md)
  covers clipped word fixes, writer inputs, interrupted file sets, panel revisions, Job replay,
  trial features and qualification per implementation. Seven counterexamples changed the design.
  The [18 recommendations](docs/system/decisions.md#left-for-the-owner) remain provisional.
  The 332 product grades are unchanged. All live host proofs remain open.

## Earlier revision 2 baseline on 2026-12-12

- **What it is.** One design of the whole plugin system for all 22 apps: [spine](docs/system/00-spine.md), twelve
  chapters (SDK, kinds, engine, compute, UI, permissions, native, document API, persistence, adapter, tooling,
  migration), 22 [app plans](docs/system/apps/README.md), the [decision log](docs/system/decisions.md) (D1 to D99,
  owner questions O1 to O17) and one [limits table](docs/system/limits.md). Paper only: nothing is built, no test or
  measurement stands behind it. Branch `plugin-system` of plugins-home, local, not pushed.
- **Checked against real plugins.** Eleven studies of the source products' plugin ecosystems
  ([needs/](docs/system/needs/README.md)), each corrected by an independent check: of 332 product rows, 46 buildable
  as designed, 197 with a stated loss, 89 blocked. The merged gaps (43 themes) and 108 contradictions between
  chapters are in [GAPS.md](docs/system/needs/GAPS.md) and [CONTRADICTIONS.md](docs/system/needs/CONTRADICTIONS.md).
- **Decision (lead, owner to confirm O6 to O17).** D56 to D99 decide every theme: limits in one table and relative
  to the machine, resumable Jobs, placement blobs, range file reads, saved folder locations, a plugin store, a host
  inference service with model packs, offline licence files, the motion family and expressions specified first,
  one audio timing rule. Network, local services and devices stay refused. Revision 2 of every chapter applies them
  ([brief](docs/system/revision-2.md)).

## 2026-12-12 · SDK, panels and host implementation plans

- [Start here](docs/redesign/pair/README.md) for the proposed SDK and host plan. [Author reference](docs/redesign/pair/author-api.md), [panel decisions](docs/redesign/pair/panels.md), [Craft UI bindings](docs/redesign/pair/framework.md) and [drawing](docs/redesign/pair/drawing.md) cover generated controls, custom views, append slots, user-selected replacement and recovery. All 22 apps have adapter notes. The [work queue](docs/redesign/pair/queue.md) starts with EffectCraft and FilmCraft, then WordCraft and DesignCraft.
- The plan lookup joins 2,300 workflow samples, including 200 individual first steps and refusals for the two video hosts. From this repository run `cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign EC008`. The workspace workbook is a convenience export.
- [Component checks](docs/redesign/pair/experiments.md) confirmed the same test file on two engines, missing-field loss in both project types, emission loss on two placement paths, the proposed coverage arithmetic and saved dock behavior. The [126-trial benchmark](docs/redesign/pair/cost.md) favors native execution of validated recipes for common work. Custom Wasm needs independent qualification. No production SDK, GUI, end-to-end app, browser, native isolation or near-native performance claim.
- No product repo, baseline, pin, remote or catalogue changes in this design round. New gate order and proposed semantics supersede earlier research alternatives.

## 2026-12-12 · Design restart and local upstream snapshots

- **Current starting point.** The owner asked for a fresh design, the existing plugin work preserved, WordCraft included and the app forks brought to Storytold main. See the [design index](docs/redesign/README.md) and [exact archive and main refs](docs/redesign/BASELINES.md). All 14 local plugin mirrors now have clean upstream project branches. WordCraft is a read-only upstream checkout. Remote refs, the signed catalog and app code were left alone.
- **Revised scope.** The owner restored the in-app Plugins window and a download path to the design. Start with local files, then allow explicit host downloads through the same verifier. No marketplace, signing or distribution work. Use at most 15 simultaneous agents, allocated by dependencies and available review and proof capacity.
- **Proposed direction.** [ADR 0002](docs/decisions/0002-portable-plugin-kit.md) and the [SDK contract](docs/redesign/SDK.md) propose a dedicated kit, Wasmtime for desktop, wasmi for browser workers and strict replay, and isolated native helpers only after platform qualification. One package can expose several independently approved entries. No new hosted repo or rollout.
- **Evidence.** 23 inventories across 22 apps, 2,300 cases including the extra Pro Tools study. The [sample audit](docs/redesign/evidence.md) explains why these are workflow examples. The inventory checker, its tests and a small [two-engine experiment](docs/redesign/PROBE.md) passed. No in-app proof, performance comparison, browser parity or native containment claim.
- **Next.** Follow the [delivery plan](docs/redesign/DELIVERY.md) and [factory plan](docs/redesign/factory.md). Prove a working driver, then local install and revocation, a glow in EffectCraft and FilmCraft, and an offline suggestion in WordCraft and DesignCraft. The entries below record the previous development line. Keep the old kit, its 17 examples and previous proposals as evidence.

## 2026-12-03: owner decision, scope narrowed to the local core

- **Decision (owner).** No distribution or management work for now: no catalogue, store browsing, signing, manager
  or launcher tab. The focus is plugins installed from local `.craftplugin` files that run properly and optimally,
  with capabilities allowed. Get a simple, small, powerful core right first, shared by every app, then release in
  phases. The next software-factory run will be planned from the owner's instructions.
- **What changes in [goals.md](docs/goals.md).** Steps 0 (re-sign) and 6 (store publication) are out of scope until
  the owner reopens them. If the index expires on 2026-12-28, catalogue browse and install fail in every app;
  installed plugins keep running.
- **Workspace.** Work now runs in the projectash workspace `~/Projects/artCraft/work/plugin-system`, branch
  `plugin-system` in every repo; its notes hold the current status, plan and open questions. ADR 0001 (`ws`
  workspace) is not yet superseded; this folder's `.claude/` hooks and agents do not load there.

## 2026-12-02: after the run-1129 retrospective

The retrospective (https://claude.ai/artifact/Bsou4wLjg68nNzZZvWqaTi) corrects the run's own account below:

- **Heads:** kit `plugins` 68bd8c3, EffectCraft `plugins` fd39adc29, launcher `plugins` 2be53f1; all pin kit 85982bb.
  Same on Forgejo and GitHub.
- **CI:** kit (760/760, run 46275252378) and launcher (1089/1089, run 46283804173) green. EffectCraft `plugins` Run
  gate has never been green (3 failed, 1 cancelled): the cryptomatte GPU pair fails on Linux and Metal; an EXR test
  races under CPU contention. The board's "integ/6 green on GitHub Tier 2" (home c6e1481) was wrong.
- **Board:** 39/39 rows, of which 7 landed only partly or by redefinition. **Proven in the app: 0.** No ROADMAP phase
  exit met.
- **Security:** confirmed by test: a plugin with only `document.write` can read any file through a File param, and
  hang the render on a FIFO (S1-S3). Fix is goals step 2.
- **Catalogue:** serial 3 expires 2026-12-28 05:34:59Z. Owner re-signs by 2026-12-21
  ([runbook](docs/runbooks/catalogue-resign.md)).
- **Next:** [docs/goals.md](docs/goals.md) steps 0-3 before any new capability. READY.md's start condition (a green
  final batch) cannot be met as written; retro P4 replaces it with a bootstrap (cryptomatte fix, EXR fix or
  quarantine, PROOF-APP step 1) under a waiver that ends at the first green EffectCraft Tier 2.

**Workspace moved** to `~/Projects/artCraft/plugins` on the Mac and archbox
([ADR 0001](docs/decisions/0001-workspace-layout.md)). Salvaged from the old Mac folder (`~/Projects/plugins`):
- EffectCraft local branches `wip/reg6-keep` (b41e34100, superseded step 6) and `palette-fix-work` (c6c54baee, its
  patch is already on `plugins`), both local only, never pushed; keep or delete on the owner's word.
- Uncommitted U5 work from the old `wt/M2` worktree (kit `ext-manager` UI and a new test, based on 8420bd8):
  [docs/salvage/run-U5-ext-manager-ui.patch](docs/salvage/run-U5-ext-manager-ui.patch).
- 118 `run/*` and 21 `wip/*` branches remain on the remotes; audit and delete merged ones only with the owner (RULES 9).

## 2026-11-29: run-1129 handoff (as written at the time)

**Run-1129 complete: 39 of 39 (as claimed).**

Run-1129 board: [docs/RUN-1129.md](docs/RUN-1129.md). This screen is the handoff; the board has every detail.

**Landed (39 of 39 units).** The final batch (ec `plugins` 1b50c8b93) landed S-ECADAPT-REG, completing unit 31. Handoff: [docs/run-1129/HANDOFF.md](docs/run-1129/HANDOFF.md). INTEG batch 5 (kit 85982bb, ec 5a7133c0e, launcher d6c1524) landed I1e with S-ECCONF. INTEG batch 4 (ec cf4c223e0) landed S-ECADAPT 1-4d and N-CATe, completing unit 38. INTEG batch 2 (kit 9698684, ec bbb590395, launcher b4bcfb2) landed N-DOC2e, completing unit 37.
- **API 3 break, ~13:50.** Kit `plugins` 60571ca, EffectCraft `plugins` a3c02a3b5 (landing log 30), on Forgejo and GitHub.
  - Kit: API 3 wire and hosts, H1 hooks, S-ADAPT 2, S-DOC 2 (DOC-CORE, motion keys), I1, the N-DOC2/N-CAT kit halves, N-FILEP, conformance suite, templates, test-host scene, QW-FETCH.
  - EffectCraft: API3-E with H1e, S-DOCe (document API), two I1e slices (`Invoke.keys`, selection events), the 13 plugins on API 3, DOC-P.
  - Gate: kit 669/669 plus the delta 476/476; EffectCraft 1191/1191 across 8 crates; xtask 68/68.
- Before the break, on kit `plugins`: F1, F2, C1, B1, RT48, K9, F6K, F6K-2, U4-K, U7-K, U12-K, S-ADAPT 1, S-DOC 1, and the fixes QW-INPLACE, QW-PACK, QW-PINFIX, ST-20/ST-18/CLI-2/SDK-17.
- Before the break, on EffectCraft `plugins`: F5a, E0, F3a, F4, F3bc, PINUP, U1-EC, U4-EC, U6, U7-EC, U9, U12-EC, U14, F6-E, M1e, F5b 1, F3d, BENCH-RS.

**Left:** none of the 39. The next run's queue is `docs/run-1129/NEXT-RUN.md` and READY.md.

**Landed in INTEG batch 1 (log 31):** the 14 kit quick wins, PINUP-2, QW-CURVESPRUNE, the check crates, EG7-DEDUP/REST, QW-RP10, P1-STROKE, P1-PARTICLES, P1-PRESETS, P1-ORGANISER, LAUNCH-PIN-2 and QW-LAUNCHTZ. **Earlier list (now landed or in batch 2):**
- Kit quick wins: HELPERENV, ENABLE, STORECORRUPT, PINCHECK, MISPLACED, TIMELIMIT, STAGING, WGPUSTOP, FAKEDOC, PRELUDE, NEWCLEAN, ST18IDS, LANESBUSY.
- EffectCraft: PINUP-2, QW-CURVESPRUNE, check crates, EG7-DEDUP/REST, QW-RP10, and the Phase 1 proof plugins P1-STROKE, P1-PARTICLES, P1-PRESETS, P1-ORGANISER.
- Launcher: LAUNCH-PIN-2, QW-LAUNCHTZ.
- P1-RIG and P1-PALETTE wait for I1e.

**Proofs owed (in-app, RULES 21).**
- [ ] F7: install and render all 13 packaged plugins in the windowed app; the plugin versus built-in benchmark.
- [ ] The in-app step of each landed EffectCraft unit: the lifecycle and store window, panels and forms by keyboard, overlays at half preview, theme sizes, masks on a curved mask, Time Warp on a 200 % layer, export and save hooks, and the glide panel following the selection.
- [ ] The P1 proofs: a stroke along an animated mask, rig in one undo step, a deep comp duplicate in one undo step, particles with expressions (needs RP-4).

**Decisions to confirm.** See the board's "Decisions made for the owner" section.

**Pins.** EffectCraft, its plugins and the launcher pin kit 85982bb. Kit `plugins` head is 68bd8c3 (85982bb plus CI files only). EffectCraft `plugins` fd39adc29 (1b50c8b93 + the CI apt fix), launcher 2be53f1.

---

## What the system does today (on `plugins`, used by EffectCraft)

Effects on CPU and GPU from one plan with 21 built-in fast kernels and fusion; banded, region-limited rendering;
reading other layers, other frames, 3D/depth channels, the comp camera and lights; GPU draw passes with
instancing. Plugin panels (docked, floating, status bar, tool bar), commands (menus, context menus, toolbar,
shortcuts, palette), viewer tools with pen input and handles, background tasks, hooks before save and export,
presets, settings and help pages, missing-plugin placeholders. Wasm plugins in Wasmtime; native plugins only in a
sandboxed helper process. Signed catalogue, one store for all apps, per-app consent, updates, rollback, a manager
in EffectCraft and the launcher. Author tool `craft-ext` (`new`, `build`, `pack`, `check`, `pin`).

## Size

Kit: about 37,000 lines of Rust, 7,300 lines of tests, 1,200 lines of WGSL, 10 crates. EffectCraft fork vs
upstream: 575 files changed, +76,900 / -12,000 (adapter crate +10,300; reference plugins about 11,600 lines of
Rust). Upstream's own plugin system: about 2,600 lines.

## Landed in the kit on 2026-11-28 but not yet used by EffectCraft

Atomic CPU render and per-row cancel; SDK API version report; load-time validation; store compatibility and
serial floor; typed `GpuProgram`; `craft-plugin-wgpu` crate; author panel test kit; SIMD builds; `craft-ext pin`;
load-robust tests; typed document API (`craft_plugin::doc`); full masks and coverage. EffectCraft is pinned to kit
`df49f49`, 48 commits behind `plugins`.

Lifecycle (`plugin-host/src/lifecycle`), panel forwarding, translation of plugin text, the reply rule and row keys
are already inside df49f49. What is missing for those is EffectCraft's wiring, not the pin
([effectcraft-completion §1.3](docs/reference/studies/effectcraft-completion.md#13-kit-features-after-df49f49-that-effectcraft-does-not-use)).

## Work in progress (`wip/` branches)

| Branch | Repo | State |
|---|---|---|
| wip/ae-choices | kit | Done: choices saved by id, ints, hidden params. Needs merge with plugins. |
| wip/ae-invoke | kit | Done: command context, events, timers. Needs merge; duplicates id types now in `doc.rs`. |
| wip/ae-cx | kit | Done: seed, pixel aspect, working space, shutter, cancel, stretched-time fix. Needs merge. |
| wip/store-import | kit | Done-ish: safe migration, app version required by type. Needs merge and check. |
| wip/ui-widgets | kit | Partway: new widgets, opt-in canvas hover. |
| wip/map | kit | Map kernel: CPU done; GPU lowering unfinished (last commit is WIP). |
| wip/caps2 | kit | Parameter supervision and value-to-text: fixes partway. |
| wip/native | kit | Native helper with shared memory and lanes: partway. |
| wip/catalogue-tool | kit (old CLI) | Rust `craft-ext catalogue verify/resign`; to fold into the kit CLI. |
| wip/correct | effectcraft | Export hooks on every path, autosave identity, no phantom undo, GPU decline memory: partway (last commit WIP). |
| wip/integrate | effectcraft | EffectCraft onto the current kit: just started (WIP commit). |

Known break on kit `plugins`: five lifecycle tests fail (a test manifest lacks `"api": 2`).

## Next, in order

The full ordered plan, with units, designs and the phase each of the 100 plugins becomes buildable in, is
[docs/ROADMAP.md](docs/ROADMAP.md). Steps 1-5 below are its Phase 0. Cross-app design: [D-SUITE](docs/reference/designs/D-SUITE.md);
workflow fixes, with the urgent ones first: [docs/WORKFLOWS.md](docs/WORKFLOWS.md) §0. The catalogue expiry is
tracked below. Signing is deferred.

1. Remove duplicate EffectCraft tooling as the kit takes over. Upstream's Wasm loader, Plug-in Library, and
   helper-host are already gone on `plugins` (`267b56c92`). Review the remaining scripting paths under F8.
2. EffectCraft onto the current kit on one branch, feature by feature, each usable when it lands.
3. Merge the finished `wip/` kit branches as part of step 2.
4. Reference plugins onto the kit SDK (they still build against craft-libs-plugin-beta `9b93c99`).
5. Install and render the 13 packaged plugins in the app and run the plugin versus built-in benchmark. Track
   live catalogue installation as an open release check while signing is deferred.
6. The gaps in [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) and fixes in [docs/BUGS.md](docs/BUGS.md), ranked.
7. Plugin UI on the new UI framework (design not done).
8. Adopt the kit in FilmCraft next. Bring the other apps onto the kit one at a time, with a replacement proof
   before each purge.

## Catalogue

`craft-plugins` serial 3 expires on 2026-12-28 at 05:34:59 UTC. The owner deferred re-signing and signing-key
work. Keyless validation and package checks remain open. See [W1 and W2](docs/WORKFLOWS.md#0-what-is-broken-right-now-ordered-by-risk).
