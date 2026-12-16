# Phase 3 · Mac editor performance and author tools

[Try the packages](../../../../../phase3-local/README.md) · [Formula guide](../../../../../plugins-craft-extensions/docs/live.md) · [Studio](../../../../../plugins-craft-extensions/studio/README.md) · [CLI and SDK](../../../../../plugins-craft-extensions/docs/plugin-author-path.md)

## Open the Mac builds

From the plugin-system workspace, choose one command. Studio opens a working sample directly. The editors open normally so you can select the target before importing the package.

```sh
./plugins-craft-extensions/studio/target/debug/craft-plugin-studio --panel phase3-local/source/Ripples.json
./plugins-effectcraft/target/debug/effectcraft
./plugins-photocraft/target/debug/photocraft
./plugins-filmcraft/target/debug/filmcraft
```

The [example archive](../../../../../phase3-local/Craft-plugins.zip) contains source, packages, projects and evidence. The executables live separately in the build folders above. To create a variant, drop [Indigo.live](../../../../../phase3-local/author/Indigo.live) into Studio. Edit the Ink color or change the repeat count. Check the draft, choose a new package ID and export. The CLI accepts the same source.

```sh
./plugins-craft-extensions/target/debug/craft-ext live phase3-local/author/Indigo.live --id org.example.tide --for effectcraft
./plugins-craft-extensions/target/debug/craft-ext verify org.example.tide.json org.example.tide.craftplugin --for photocraft
./plugins-craft-extensions/target/debug/craft-ext verify org.example.tide.json org.example.tide.craftplugin --for filmcraft
```

## What authors can make

The Mac handoff contains 131 data-only packages with editable source. The desktop windows, native rendering and writes belong to the host. Authors can choose controls, group them and map them to a bounded program. All three visual adapters use the same egui panel macros on their respective egui pins. The separate Studio preview is a host-owned viewport. Arbitrary native windows, network calls and executable plugins are unsupported. Reopening a saved project restores the native result, never an active grant.

| Host and quick start | Implemented and exercised in fixtures | Limits |
|---|---|---|
| [EffectCraft · 90](../../../../../phase3-local/EffectCraft.md) · Window → Plugin Workspace | Beacon, Grade, optical stacks, Drift, Formation, Motion and Timing. Coil adds a turning helix. WireLantern and FanDrop turn local OBJ shapes into editable solids. Native workspace can dock or float. | OBJ supports at most 31 placements, with vertices, edge midpoints or surface samples. No arbitrary mesh renderer. Static Formation allows 96 and motion 48 before facet and key limits. Motion supports up to 12 tracks. |
| [PhotoCraft · 66](../../../../../phase3-local/PhotoCraft.md) · Filter → Plugins → Plugin Package… | Grade, optical stacks, Portrait and Mend. Ripples uses the selected pixels and a light pad. Preview can use split comparison, masks and up to two independent selected references where requested. | Ordinary recipes use RGB8. Supported higher-depth optical selections are CPU only, up to 2,097,152 pixels and 128 tiles. GPU mode checks a full CPU result. |
| [FilmCraft · 65](../../../../../phase3-local/FilmCraft.md) · Clip → Color Grade Plugin… or Clip → Multi-Camera → Dialogue… | Grade, optical stacks, Pulse and Dialogue. Stabilize weights exposure corrections by shot-local outliers. Pulse can protect ranges, smooth within shots and show differences. Dialogue can edit Volume keys, microphone ranges and camera cuts. | Pulse uses measurements within 3–360 frames. Filmstrip comparison is a review aid. Dialogue uses its own form, two microphone permissions and separate Volume permission. Audio processing chains are offline only. |

[Indigo](../../../../../plugins-craft-extensions/examples/live/Indigo.live) works in all three editors. The author-only craft.live.1 compiler expands arithmetic, named inputs, controls and counted repetitions into ordinary recipe API 1.36 blocks. Identical pure expressions share nodes. Up to 16 KiB, 256 expanded statements, four repeat levels, 32 iterations per repeat and 128 blocks. Host admission still applies. For other offline calculations the confined numeric baker works on generated inputs. No general-purpose executable guest has been approved for the editors.

[WAV processing](../../../../../plugins-craft-extensions/docs/audio.md) supports a bounded chain over PCM16 mono and stereo. A two-second, 48 kHz stereo fixture produced two different valid 96,000-frame results. [Listen to the inputs and outputs](../../../../../phase3-local/audio/). The echo retained a tail after one second. No AI changes.

## EffectCraft timings

[Per-process results](../../../../../phase3-local/measurements/native-frames.json) · [Reference hashes](../../../../../phase1-local/measurements/v6-results.json)

EffectCraft 0.26.0 local development CLI, four Rayon workers, optimized kit kernels, same Mac and saved synthetic projects. Previous CLI from 084a94633, SHA-256 de4de87ff1a6c8538342bc2c76e9ab44a546d5e748c62b85fbd9d8ff9b8a51b7. Compared with application changes through 311384649 and kit e2ac4f2. Later pin changes add authoring and panel behavior. No new comparison with third-party plugins or release builds.

Two processes per build and case, reversing order in the second round. Each process used a fresh profile and saved four opaque PNGs at time zero, scale one. Repeat is the median of six file completion intervals per build, including PNG encoding. Maximum resident memory is the larger process peak. Off uses the chart project and TypeOff controls Cutline. First saves include startup and loading. All 192 outputs matched archived SHA-256 values. Differences of a few percent should be treated cautiously.

| Size | Case | Previous ms | Updated ms | Change | Peak MiB |
|---|---|---:|---:|---:|---:|
| 4K | NeonWeave | 586.08 | 444.36 | -24.2% | 493.8 → 495.8 |
| 4K | Grit | 367.69 | 306.67 | -16.6% | 481.3 → 481.1 |
| 4K | Cutline | 97.58 | 95.58 | -2.1% | 638.9 → 639.0 |
| 4K | TypeOff | 83.87 | 83.93 | +0.1% | 379.0 → 378.9 |
| 4K | TraceLight | 79.93 | 80.50 | +0.7% | 445.2 → 445.2 |
| 4K | Off | 76.57 | 77.37 | +1.0% | 318.2 → 318.2 |
| 1080p | NeonWeave | 156.69 | 118.37 | -24.5% | 143.3 → 143.3 |
| 1080p | Grit | 120.56 | 95.74 | -20.6% | 143.9 → 143.9 |
| 1080p | Cutline | 30.17 | 28.87 | -4.3% | 187.1 → 187.0 |
| 1080p | TraceLight | 28.54 | 28.05 | -1.7% | 136.4 → 136.6 |
| 1080p | Off | 25.53 | 25.16 | -1.5% | 104.3 → 104.3 |
| 1080p | TypeOff | 25.13 | 25.06 | -0.3% | 119.5 → 119.5 |

The strongest changes are on dense effects. The control and TraceLight results remain close. The results do not establish native playback, real-project or export speed on another device. No broad memory reduction was measured.

## Remaining verification

1. Walk through the chooser, explicit Enable, drag and keyboard controls, detach and dock, stale media, Cancel, Apply, Undo and reopening on representative projects. The fixture grant calls are test-only. Do not automate approval in production.
2. Check long projects, proof profiles, sparse clips, missing media and cancellation under pressure. Pulse narrows the index after listing a directory. Directory listing, file stamps at adoption and the final transaction can still block on slow volumes. Source replacement detection uses timestamp and size.
3. Profile the underlying renderer separately from PNG encoding and compare identical settings on multiple GPUs. Retain exact CPU fallback. Recheck the isolated worker on another operating system before any expansion to user-owned inputs.
4. Future host candidates begin with a selected RGB Grade on VectorCraft. Require a real target, permission, preview and native history contract first. No fourth editor is advertised.

## Build evidence

[Mac download with source and examples](../../../../../phase3-local/Craft-plugins.zip) · [Native projects and outputs](../../../../../phase3-local/renders/README.md) · [Checksums](../../../../../phase3-local/measurements/mac.sha) · [Targeted tests](../../../../../phase3-local/measurements/targeted-tests.txt) · [Pinned dependencies](../../../../../phase3-local/measurements/runtime-pins.txt)

The local desktop apps opened their package pickers with access Off and exited in separate temporary profiles. [EffectCraft](../../../../../phase3-local/walkthrough/effectcraft.png), [PhotoCraft](../../../../../phase3-local/walkthrough/photocraft.png) and [FilmCraft](../../../../../phase3-local/walkthrough/filmcraft.png) show the actual dialogs. [Coil](../../../../../phase3-local/walkthrough/Coil.png), [Ripples](../../../../../phase3-local/walkthrough/Ripples.png) and [Stabilize](../../../../../phase3-local/walkthrough/Stabilize.png) are Studio samples. The builds use local git revisions and locked dependencies. No distribution builds or signing. The Mac linker warned about compact unwind table size and Cargo flagged a future compatibility issue in PhotoCraft's block 0.1.6 dependency.

* 237 targeted tests passed across the round. Kit and CLI 124, SDK doctests two, GPU seven, Studio 22, EffectCraft 56, PhotoCraft 14 and FilmCraft 12. Engine fixtures covered 90 EffectCraft, 66 PhotoCraft, 55 FilmCraft clip and ten Dialogue combinations. The fixture counts sit inside the test totals. They are not additional test cases. Production UI verification stopped at the chooser. Keyboard grant and discard were exercised in PhotoCraft's test UI.
* The CLI checked 131 packages against each of three editors. [221 matching sources](../../../../../phase3-local/measurements/verified.tsv) negotiated Off. The other [172 combinations](../../../../../phase3-local/measurements/refused.tsv) were refused as expected. All six new source pairs [reproduced the same packages](../../../../../phase3-local/measurements/recreate.txt).
* [Final CLI replay](../../../../../phase3-local/measurements/final-replay.json) matched all 48 reference PNG hashes. This run shared the machine with builds. Use only its hashes, never its timings, for comparison.
* Studio reported 25 GPU samples matching CPU RGB output, plus exact CRT at five scales and exact grain at two scales before Strength. Eight signed float lens, lens with grain and contour comparisons used CPU after differences up to 9.537 × 10⁻⁷. Exact checking adds a CPU pass. No GPU speedup is inferred from parity.

## Local revisions

Editors pin kit `6da6108a0b83fb5537c33d30193ecb41ac65f1a5` in all three manifests and locks. Subsequent authoring changes are confined to the CLI, Studio and documentation. These commits are local to the plugin-system branches.

| Checkout | Head | Included commits in order |
|---|---|---|
| plugins-craft-extensions | `3b1b2c92694a7aba5b23b2a3f3a55e4fc61f00a4` | `83faf6e94e`, `4d799dcc5f`, `e2ac4f2f6d`, `e51cdc9aa7`, `6da6108a0b`, `fe58034ef1`, `3b1b2c9269` |
| plugins-effectcraft | `9e6c88d8b545b75cda4f099c0c9c276a839f872a` | `8890b834a5`, `7657c04a40`, `852c65336f`, `3113846493`, `9e6c88d8b5` |
| plugins-photocraft | `05c55a334433071ba8f474fbb6007b2585894eac` | `98d3f6199c`, `ebe4738686`, `2b6a5f721d`, `05c55a3344` |
| plugins-filmcraft | `142c3baec1449c84240737f8961ad5454ec175be` | `2c78a1f6b0`, `78bec8d556`, `f038b50673`, `f0bc0e96fe`, `63b78762e7`, `142c3baec1` |
