# 16 December 2026 · Glow and three Mac editors

[Measured workloads and editable projects](../../../../../phase6-local/README.md) · [Local archive](../../../../../phase6-local/Glow-comparison.zip) · [Full local revisions](../../../../../phase6-local/measurements/commits.txt) · [Catalog comparison](../../../../../phase6-local/Catalog.md). These artifacts stay in the workspace. No binaries or community modules are bundled.

## What changed

- Shared kit 77487db and 0390eb4. Validated per-pass glow edits preserve the original kernel. The isolated experiment can sequence four reviewed operations in 16 ordered pairs with independent controls. Only synthetic inputs and the reviewed module were exercised. No executable plugin imports into editors.
- EffectCraft 37d2d103a, 7ab8a8e15 and beb6afe59. Import Aureole via Effect → Plugin Package… on a visible unlocked ordinary layer. Review, enable, preview and apply. Key gain, radius, threshold, knee and tint in Effect Controls. LightShift keys gain and radius. Formation can inspect mesh floor clearance at a pose. Its solver still uses sphere contacts.
- PhotoCraft c0b656593, ecf25716c and ac134691e. Use the Portrait Retouch plugin dialog on a supported float optical selection. Inspect range, negative channels and highlight exposure before committing. The diagnostic maps use up to 1 MiB. Thumbnails remain SDR.
- FilmCraft a99f9309, 6d02fa3c and 7aefe4a0. Clip → Audio Chain replays echo from clip start when a matching state is unavailable. Mixer and export cancellation now reach this work. A 65-second seek and stereo WAV regression matched continuous output. Cold seek costs still grow with clip length.

## Evidence

All three apps pin kit 0390eb4. Local desktop builds and 273 focused tests passed, including 141 kit and CLI, 13 isolated worker, 69 EffectCraft, 24 PhotoCraft and 26 FilmCraft. Desktop captures show the review state. The synthetic engine fixture checked scoped approval, repeat preview, single undo, redo and reopen. Five distinct LightShift poses rendered at each resolution. Tiny nonzero GPU differences kept the CPU output for both 384-pixel previews.

PluginCraft listed 15 titles, eight tagged Community, with 2,510 downloads in total. GlowCraft 1.0.1 ranked second with 320. Only GlowCraft ran in the official 0.26.0 host this round. The new reader does not import those downloads. The [method](../../../../../phase6-local/Method.md) describes the one approximate glow setting, controls and limitations.

On one M5, saving a changed 4K chart took 10,939.50 ms in the official build and 355.51 ms locally. Repeated saves took 36.20 and 170.64 ms respectively. Encoders and builds differ. All effects-off images matched. At 78% checker opacity the 4K mean absolute RGB difference was 0.142 levels out of 255. Separate local uncached MovingGlow rendering fell from 295.53 to 232.57 ms per 4K frame, with roughly 10 MiB more peak memory.

## Next checks

Profile repeat-save costs against the local off control. Compare real footage and a second GPU before widening exact-output eligibility. Measure long cold seeks and cancellation with mixed sources. Exercise human consent, correction, cancellation and reopen in each UI. Other GlowCraft responses and iris shapes, native HDR display, exact mesh collisions and arbitrary executable imports remain outside the verified functionality.
