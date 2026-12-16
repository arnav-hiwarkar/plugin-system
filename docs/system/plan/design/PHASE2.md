# Plugin workspaces and authoring · 16 December 2026

[Try the Mac builds](../../../../../phase2-local/README.md) · [SDK guide](../../../../../plugins-craft-extensions/docs/plugin-author-path.md) · [Studio](../../../../../plugins-craft-extensions/studio/README.md) · [prior baseline](BUILD-10H.md)

## Start with a panel

```sh
plugins-craft-extensions/studio/target/debug/craft-plugin-studio --panel phase2-local/author/Chromapath.json
plugins-craft-extensions/target/debug/craft-ext verify phase2-local/author/Chromapath.json phase2-local/author/Chromapath.craftplugin --for effectcraft
```

Try panel changes defaults on a generated sample. Design controls changes the binding presentation. A separate native Studio preview can be redocked. Save layout records one change and Cancel restores the original. Use `--snapshot recipe.json new.png` for a PNG of the first visible panel page, generated sample and compatible destinations. This requires a desktop. It captures the Studio viewport only.

Packages declare typed data. The shared egui renderer runs in each host's own egui build. It handles tabs, search, conditional rows, collapsible groups, compact columns, presets, button toggles, segments, dials, XY pads, cubic curves and parameter meters. Keyboard input and ordinary numeric controls remain available. A meter shows a setting. It does not stream audio. Labels bind controls, so rename matching layout and variation entries together. The host decides where the panel lives. Packages cannot start a webview, open arbitrary windows, run callbacks or grant access.

## Host support

| Editor | Use | Limits |
|---|---|---|
| [EffectCraft 0.26.0](../../../../../plugins-effectcraft/docs/plugins.md) | Effect → Plugin Package… on eligible layers. Review and enable, then Window → Plugin Workspace. Dock, float, compare or change tabs. Closing revokes the grant. Try Chromapath, Folding or Swing. | Layer v16. The spatial path has at most nine straight segments. Formation supports 96 static or 48 simulated solids before native facet, link and key limits. Physics samples 33 poses with sphere proxies. Geometry overrides cover cube, sphere, cylinder, cone, ring and card. No arbitrary mesh or general solver. |
| [PhotoCraft 0.24.6](../../../../../plugins-photocraft/docs/plugins.md) | Filter → Plugins → Plugin Package… on a selected unlocked RGB8 raster. Choose any required references before enabling. Resize, move the inspector, pan or split the preview. Try HaloPanel or Selection Deck. | Selection v16. Up to two separately reviewed donors. Session-only layout. Mend keeps its close-up. Higher-depth optics are CPU only. Staged full-resolution output is authoritative. |
| [FilmCraft 0.21.1](../../../../../plugins-filmcraft/docs/control-protocol.md) | Clip → Color Grade Plugin… on an enabled compatible clip. DipGuard uses approved neighboring measurements. Try range smoothing, fades and the private difference strip. | Clip v16. Pulse uses 3–360 frames. Smoothing reaches 12 frames on either side within a shot. Fades reach 60 frames. Comparison thumbnails are host-only. Packages cannot read arbitrary frames. |
| FilmCraft Dialogue | Clip → Multi-Camera → Dialogue… on an eligible two-camera clip. For HostBed, select a background audio clip with static Volume. Grant microphones individually and Volume separately. Preview proposed keys and adjust time by samples and gain by dB. | Dialogue v9 keeps native rows, 16 controls and 64 blocks. Up to 6,000 RMS windows and 2,048 keys. Interior keys cannot cross and endpoints stay fixed. It offers level-based editing, not arbitrary real-time audio DSP. |

Review starts Off. A person must enable the named targets. Preview works privately. Apply commits one native operation. Camera and Volume changes are separate operations. Reselecting targets, reimporting or changing project state can require another review. The native command interfaces cannot approve packages.

## Computation and SDK

* Recipe 1.36 and visual adapters v16 support 32 controls including at most eight colors, and 128 field blocks at field v13. The 128 × 1024² work ceiling remains. Maximum register scratch is 96 KiB. More blocks reduce admissible selection area. Older adapters reject unsupported layouts and field versions.
* [Numeric authoring](../../../../../plugins-craft-extensions/docs/numeric-bake.md) adds variables, conditionals, functions and nested counted loops in craft.rgb.2. The isolated Mac worker receives generated inputs only under a single explicit grant. The source limit is 8 KiB with 32 live names, eight nesting levels, 64 loop iterations, 512 assignments per sample and a five-second parent deadline. Editors see baked tables or curves. General live guest code is still unsupported. The Wasmtime tile experiment remains separate.
* [Spatial paths](../../../../../plugins-craft-extensions/docs/spatial.md) and [portable palettes](../../../../../plugins-craft-extensions/docs/portable.md) generate editable recipes. Rust Halo uses typed views and C++17 emits editable panel calls. Three generated programs compiled locally with warnings as errors. All 38 layout entries matched after normalization of omitted defaults. No arbitrary native libraries, external scripts, plugin networking, AI work or legacy imports.
* GPU work packs dispatch parameters, reuses cleared scratch, avoids duplicate uploads and stages readback with recovery. Held input pixels are uploaded again across requests. The Studio and PhotoCraft comparison paths retain CPU fallback. This is not an end-to-end GPU pipeline through every editor.

## Verification on the Mac

* [156 passing targeted tests](../../../../../phase2-local/measurements/targeted-tests.txt) across 101 kit tests, two SDK doctests, one GPU unit test, 11 Studio, 22 EffectCraft, nine PhotoCraft and ten FilmCraft tests. This includes the independent SDK consumer, drag input with disabled controls, docking and revocation, camera and Volume independence, directional video correction and native save/reopen checks. The FilmCraft persistence fixture now locates the granted edit sequence by ID after reopen instead of assuming the initially active sequence.
* [125 templates across 213 destinations](../../../../../phase2-local/measurements/verified.tsv) reproduced exact package bytes and negotiated Off. The editor fixture sweeps covered 86 EffectCraft, 64 PhotoCraft, 53 FilmCraft clip and ten Dialogue combinations. [Local examples](../../../../../phase2-local/measurements/new-examples.tsv) add a separate check of 15 pairs across 29 compatible and [16 unsupported](../../../../../phase2-local/measurements/refusals.tsv) destinations. These sets overlap. Separate workflow examples were checked in Studio and through the CLI.
* The three desktop executables opened their review pickers in disposable profiles. No automatic enabling. [Captures](../../../../../phase2-local/walkthrough/) include real Studio samples and native review dialogs. Manual grant, detached window docking, keyboard and accessibility passes, interruption under load and diverse production media remain open.
* Studio reported 25 GPU comparisons matching CPU RGB output, including the 97-block selection program, and five exact CRT scale checks. Ten signed float lens, grain and contour comparisons selected CPU after small differences. Peak absolute error was about 1.91 × 10⁻⁶ before Strength. These are particular samples on one machine.
* [EffectCraft replay measurements](../../../../../phase2-local/measurements/native-frames.json) used four opaque PNG saves at time zero per process, scale one, four Rayon workers and the local CLI. Twelve project and size combinations at 1080p and 4K produced 48 files identical by SHA-256 to the [prior synthetic chart archive](../../../../../phase1-local/measurements/v6-results.json). Off uses chart, not base. Cutline uses TypeOff. The first sample includes startup and loading. The 2.59 second TraceLight startup is retained. Repeat figures are the median of three file completion intervals, including encoding. Peak RSS is process-wide. These measurements do not establish interactive speed, cross-app parity or performance on customer projects. No website binaries were run again.

## Exact local heads

| Repository | Commit | Included changes |
|---|---|---|
| plugins-craft-extensions | `7f756cb80afb31d96f7e84158d2ee9ad3cf5de14` | 24a9099 numeric worker, 86bce82 GPU, 067c1b1 panel SDK, bfe4fb6 Studio designer, ce9c382 direct panel and PNG, 6ffe18e workflows, 7f756cb C++ and Rust |
| plugins-effectcraft | `084a9463361707d5bb5431af6a583196ce8b1253` | 2d1b16f48 workspace, 64f82a216 geometry and integration |
| plugins-photocraft | `58937dfbd5658ac59fb3e5b593c7a9fdb5adbf1c` | cebdcc7db workspace and integration |
| plugins-filmcraft | `1d2c1ac7047baab201ee92dd0fe2a381ac38d7fa` | 43666c10 video, 7610f820 audio, 2e177152 coverage and integration |

All three editor manifests and locks use `bfe4fb6cf6ac0000690fb3d4e4bc4030a0ef3eb1`. Later kit changes are isolated to Studio, offline CLI authoring, SDK documentation, examples and tests. No editor dependency source changed after the pin. The revision is local only. This Mac seeded Cargo from the local checkout using a process-scoped Git file URL override. Reuse the [targeted build commands](BUILD-10H.md) with the local pin cached. No upstream push, release, CI, distribution or remote synchronization.

Next, verify the human consent and native workspace flows on real projects, exercise long and high-depth inputs under load, check process isolation and GPU fallback on a second platform and add adapters one application at a time. Other Craft editors do not have v16 workspaces yet.
