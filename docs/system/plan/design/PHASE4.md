# Phase 4 · Three Mac editors

[Start here](../../../../../phase4-local/README.md) · [Archive](../../../../../phase4-local/Craft-plugins.zip) · [Exact commits](../../../../../phase4-local/measurements/commits.txt) · [Local builds](../../../../../phase4-local/measurements/mac.sha) · [Tests](../../../../../phase4-local/measurements/tests.tsv)

From the plugin-system workspace open a sample panel or the target editor.

```sh
./plugins-craft-extensions/studio/target/debug/craft-plugin-studio --panel phase4-local/source/OrbitPath.json
./plugins-effectcraft/target/debug/effectcraft
./plugins-photocraft/target/debug/photocraft
./plugins-filmcraft/target/debug/filmcraft
```

## Author and host capabilities

All three editors pin **17a1548b0f6ce68cff54655cb5b0fbb548729e4d** in their manifests and locks. Kit HEAD d4c5697 adds a Studio interaction test, a separate development worker and documentation. Those changes do not affect consumed crates. The unpublished revision was resolved from the local kit checkout. Use the existing Mac binaries or seed Cargo from the same checkout for an offline rebuild.

* [Studio](../../../../../plugins-craft-extensions/studio/README.md) renders reviewed controls in egui. Authors can group normalized XY pairs into open paths and closed shapes, try values, detach previews and return to the formula. The host owns the window and can disable editing. [Functions](../../../../../plugins-craft-extensions/docs/live.md) expand into the existing bounded graph. No arbitrary UI callbacks, native modules, system windows or network permissions.
* [EffectCraft d9b3004e9](../../../../../phase4-local/EffectCraft.md) supports 95 packages. Choose an OBJ independently of Formation before consent. The mesh and native transform keys survive removal of the source file. Each OBJ is limited to 512 KiB, 4,096 vertices and 4,096 faces. Instances and links share 49,152 triangles. Collision shapes do not follow the imported triangles. Optical GPU comparison is diagnostic. Saved stack rendering still uses CPU kernels.
* [PhotoCraft 0213defa7](../../../../../phase4-local/PhotoCraft.md) supports 71 packages. SplitWash combines two separately chosen reference layers and writes only the selected target. RGB8 live GPU drafts defer full CPU verification. A discrepancy requires review and acknowledgement. The GPU path stops at 2,097,152 crop pixels. High-depth optics use CPU processing, including RGB16 sRGB and P3 and supported linear-sRGB float documents. The inspector reports native samples alongside 8-bit thumbnails.
* [FilmCraft 267cf733](../../../../../phase4-local/FilmCraft.md) supports 59 clip and ten Dialogue packages. Pulse now has a shot-aware measurement median up to 12 frames per side and private comparisons up to nine frames. Packages see measurements only. Optics supports Rec. 709 and Rec. 2020 working buffers with SDR monitor previews. [Audio Chain](../../../../../plugins-filmcraft/docs/audio-chain.md) uses a separate bounded JSON format for normal-speed file-backed clips. The stereo chain feeds playback and export. The first two seconds are previewed as waveforms. Seek history stops at ten seconds.
* [Signed 3×3 filters](../../../../../plugins-craft-extensions/docs/numeric-bake.md) bake offline to ordinary recipes with explicit permission. [Trail](../../../../../plugins-craft-extensions/experiments/tile/README.md) runs an exact reviewed build of a two-pass WebAssembly example in a separate worker on synthetic pixels. The editor cannot run it. Untrusted guests remain excluded pending independent process confinement, memory and authentication work.

## Evidence and next steps

[Method and results](../../../../../phase4-local/measurements/README.md) · [Playback](../../../../../phase4-local/measurements/playback.tsv) · [Frame replay](../../../../../phase4-local/measurements/final-replay.json)

281 targeted tests passed. All 235 accepted template destinations ran in engine fixtures. All 182 unsupported combinations were refused. The desktop chooser checks stopped before Enable. The signed Lens and Contour probes reached the GPU and matched on this Mac. The hardware-required PhotoCraft test initially competed with another fixture and took the intended CPU fallback. Test dispatches now serialize with each other. The hardware test passed again with three and four test threads. Production dispatch still falls back when busy. Trail initially exhausted the small-tile budget. A 1 KiB scanline replaced a 64 KiB copy with no increase in fuel. Both seam tests and cancellation followed by retry succeeded.

All 48 EffectCraft exports matched existing hashes. The two local CPU builds had similar eight-frame playback timings. Uncached 4K NeonWeave averaged 309.19 ms per frame across two run medians, versus 302.88 ms previously. Cached 4.21 ms reflects reuse on this static fixture. Treat cache misses as a priority for further optimization. There is no evidence of a general speedup or of interactive 4K rendering on changing inputs.

1. Exercise the complete user-driven consent and recovery flows on real media. Check scaling, keyboard navigation, viewport recovery, target changes, Undo and reopening. No automatic grants.
2. Profile animated inputs and real project timelines, verify another GPU and HDR monitor, listen to long-tail seeks and inspect exported audio on disk. Keep measured previous-build comparisons separate from third-party comparisons.
3. Keep executable guests outside editors. Complete independent OS policy and resource checks before considering any user input. No signing, publishing, new app, or AI work in this round.

The local archive contains 350 entries and has SHA-256 5df8f3841682c8c18cc7b8007a9c91d08d67583c72bca4943b352943cdc6217c.
