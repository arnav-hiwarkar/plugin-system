# Phase 5 · Three Mac editors

[Try a package](../../../../../phase5-local/README.md) · [Archive](../../../../../phase5-local/Craft-plugins.zip) · [Local commits](../../../../../phase5-local/measurements/commits.txt) · [Binary hashes](../../../../../phase5-local/measurements/mac.sha) · [Test totals](../../../../../phase5-local/measurements/tests.tsv)

All three editors use unpublished kit revision `d67f98d897203ceed9289e4cfbe35583a67a404d`. The Mac used Git's temporary file URL rewrite to resolve that revision from the sibling kit checkout, followed by offline locked builds. The package index, binaries and fixtures are local. Open a panel or an editor from the plugin-system workspace.

```sh
./plugins-craft-extensions/studio/target/debug/craft-plugin-studio --panel phase5-local/source/ColorRibbon.json
./plugins-effectcraft/target/debug/effectcraft
./plugins-photocraft/target/debug/photocraft
./plugins-filmcraft/target/debug/filmcraft
```

## Scope

Seven Mac implementation assignments covered the three native adapters, GPU, Studio, formula compiler and isolated worker. The shared kit also gained per-body collision scales and CPU parallelism for optical neighborhoods, decoded input preparation and partial-strength blending. The native GPU path can reuse binding layouts and record optical dispatches in one compute pass. Only compatible devices and short-lived outputs qualify for direct mapped readback. GPU timings and a second device still need measurement.

- **Authoring.** Kit commits fbb0f7b, 23562c7, ed6c4cb, 7849aa8, b4cc7f3 and d67f98d. [Live formulas](../../../../../plugins-craft-extensions/docs/live.md) now support remap, rotate_about, band and capsule. ToneWindow and ColorRibbon are color tools for all three editors. All 12 formulas generated the same package bytes in [20 supported destinations](../../../../../phase5-local/measurements/formulas.tsv). [Studio](../../../../../plugins-craft-extensions/studio/README.md) has responsive sample placement, a detached inspector, keyboard style navigation and per-control restore. Choose Below to keep workspace version 1 compatibility. Custom sample placement uses workspace version 2. Package controls stay host-rendered.
- **EffectCraft.** b2ad312da and 600710552. Review an OBJ alongside a simulated Formation such as Lanyard. Fit collision spheres to mesh accounts for each copy's proportions and seeded variation while preserving authored geometry. The fit uses a sphere and cannot resolve triangles or hollow surfaces. Tested mesh persistence, cancellation and refusals. [Native workflow](../../../../../plugins-effectcraft/docs/plugins.md).
- **PhotoCraft.** 8039f0e88 and 01031005d. GPU drafts support a subset of optical stacks on 16-bit sRGB or Display P3 and 32-bit embedded linear sRGB. Native samples receive display and proof transforms before thumbnail quantization. The high-depth cap stays at 2,097,152 pixels and 128 tiles, plus up to 32 MiB of draft samples. The display remains SDR. Verification requires a CPU result and acknowledgement of any correction. [Selection workflow](../../../../../plugins-photocraft/docs/plugins.md).
- **FilmCraft.** 304b859d, 355ef7db, fcf21f5f and cca88558. Pulse reuses overlapping thumbnails on backward steps. [Audio Chain](../../../../../plugins-filmcraft/docs/audio-chain.md) reuses up to eight clip states, fills forward gaps up to ten seconds and replays at most 60 seconds of echo history on cold seeks. The exported clip can differ after a very long tail. The stereo WAV fixture compares a 14-second mix. PCM chains remain separate reviewed JSON files.
- **Custom computation.** The [isolated experiment](../../../../../plugins-craft-extensions/experiments/tile/README.md) ran both orders of Iris and Relief on synthetic inputs, cancelled after readiness and recovered on a fresh request. Editor packages cannot load arbitrary guests. Keep real media and third-party executables outside this worker until OS resource ceilings, provenance and confinement have independent verification. AI and other editors remain outside scope.

## Verification

[Evidence and methodology](../../../../../phase5-local/measurements/README.md) · [Playback table](../../../../../phase5-local/measurements/playback.tsv) · [Animated frames](../../../../../phase5-local/measurements/animated.json)

All 302 focused tests passed. The CLI accepted 241 editor and package pairings and refused 182. Engine fixture counts agreed at 97 EffectCraft, 73 PhotoCraft, 61 FilmCraft clip and 10 Dialogue. Mac UI captures stopped at the package choosers. Human approval and full desktop workflows remain unverified. The hardware-required PhotoCraft test ran both high-depth formats. Studio matched 25 GPU previews and 15 floating-point frame probes against CPU. Two audio integration tests initially competed with the optical fixture for the kit's two preview slots. Sharing one test slot between audio previews kept the runtime budget intact. Four subsequent concurrent runs passed.

All 48 static exports matched prior hashes. At 1080p and 4K the two local builds also agreed on every pixel export at frames 0, 1, 4 and 7 of MovingGlow. The previous CLI came from Phase 4. These comparisons do not measure legacy website plugins or other GPUs.

## Performance and remaining work

The animated 4K CPU fixture averaged 312.06 ms per frame without the layer cache, down from 558.31 ms across two run medians. At 1080p it went from 131.04 to 75.27 ms. Static 4K NeonWeave went from 325.96 to 234.13 ms uncached. Its 4.45 ms cached result reflects seven hits. Grit and the effect-off control changed little. Peak 4K MovingGlow process memory stayed around 1,304 MiB. A separate [cache check](../../../../../phase5-local/measurements/layer-cache.txt) found eight full 4K entries and zero hits in the CLI's 1 GiB cache. The dialog uses its own 64 MiB cache. Leave normal playback eviction policy alone until reverse stepping and loop playback are included.

1. Profile the optical passes and measure one-way playback, loop playback and reverse scrubbing on a real timeline. The animated CPU path is still above 41.67 ms per frame at 24 fps.
2. On a second GPU, check hardware draft, CPU correction and device loss. Repeat native consent, apply, undo and save/reopen with a person using each app. Verify HDR display separately from preserved source samples.
3. Check long echo tails and compressed sources beyond the 60-second history cap, a mix with overlapping edits, and currently unsupported channel layouts. Keep the guest and editor boundaries separate.
