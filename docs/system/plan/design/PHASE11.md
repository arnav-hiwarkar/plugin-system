# 17 December 2026 · Local HDR export and compositor work

All changes remain local to plugin-system. The [evidence folder](../../../../../phase11-local/README.md) has the projects, plugin, exported movies and probe results.

## Shared code

- Kit 097383d adds a hardware-required HEVC Main 10 session for PQ and HLG. The encoder checks the profile and 10-bit 4:2:0 header. P010 writes use the native Core Video row strides.
- Kit 43dbb2c prepares validated screen-pattern tables at the actual raster scale. Both application locks changed only by replacing the kit revision. All Windows dependency edges stayed unchanged.

## EffectCraft

- c0b29883d and 24b01eaae share host visits across adjacent CPU effects and use byte transfer tables on eligible dense planes.
- 13aa0d35c runs full-strength Raster and unsplit CRT stacks with neutral contrast and saturation directly in the GPU compositor in linear light. The shader observes the intermediate float products to preserve separate rounding. At full and reduced scales the signed and translucent sample fixture matches CPU exactly. Two saved stacks following Levels at 8 and 16 bpc used one source upload and one final readback. Float textures without an input range guarantee, bloom, split CRT and other spatial passes use CPU. The comparison preview stays independent.
- 2f71badad adds explicit Main 10 and automatic level for managed Rec. 2100 exports. The output converter handles the background and padding directly from float pixels. A managed output transform still needs an appropriate source, project bit depth and working space. No HDR mastering metadata is inferred from arbitrary project pixels.

## FilmCraft

- f78440be, 21a354eb and 6521b2e4 improve GPU failures, AV1 rate and encoder selection, batch limits and cancellation. Windows probes NVIDIA AV1 by encoding and draining. AMD AV1 is opt-in SDR MP4 only. See the [Windows verification steps](../../../../../plugins-filmcraft/crates/platform/README.md).
- 109fc597 routes PQ and HLG through the shared VideoToolbox session, checks frame order, and requires explicit SDR conversion when HEVC or AV1 HDR is unavailable. The Windows HEVC dispatcher tries the requested bit depth and can retry the second vendor at setup. The desktop and CLI expose tone mapping.

## Remaining hardware coverage

This Mac cannot verify the Windows builds, drivers, DX12, NVENC, AMF or physical AV1 encoding. Do not infer those results from portable tests. The GPU screen path still needs platform checks beyond Metal. P010 packing is on CPU. Neither a zero-copy encoder handoff nor a calibrated HDR display review was performed.

## Mac verification

Both local CLIs and desktops built from locked dependencies. The desktop linker warned about the large unwind table. The apps opened and exported with isolated profiles. The [focused test logs](../../../../../phase11-local/proof/) contain 109 distinct passing names across kit, export, GPU, engine, platform and UI filters, including Metal and VideoToolbox. The desktop runs produced H.264, HEVC, SVT AV1 and PQ in EffectCraft, plus PQ and HLG in FilmCraft. Negative checks covered invalid EffectCraft profile and level combinations and unavailable FilmCraft hardware AV1 HDR. FilmCraft also produced an explicitly requested SDR copy.

At 1080p24, both CLIs exported 576-frame PQ and HLG movies with audio. Track and elementary stream tags matched. The 24 cue offsets matched the source at four samples with zero measured drift in all twelve long exports. The source combines synthetic motion, tiles and bars in SDR. This validates the conversion and media path only.

For a 48-frame H.264 GPU job, median Screen time fell from 0.538 to 0.308 seconds over three runs each. TilesGlow fell from 3.368 to 2.896 over two runs each, with its spatial stack still on CPU. Mixed H.264 changed less than 0.3% in either editor. All 1,392 paired decoded frames matched between old and new builds. The Glow PNG runs also matched byte for byte across builds for each renderer. CPU and GPU differed from each other by up to three byte levels. Auto selected CPU for Glow and GPU for Screen. The [run guide](../../../../../phase11-local/README.md) includes memory, timing, decoded differences, clips, limitations and reproduction details.

## Next checks

1. On Windows, exercise NVENC and opt-in AMD AV1 separately. Verify Main-only NVIDIA plus Main 10 AMD routing, failure before first frame, explicit SDR fallback and cancellation during drain.
2. Use camera HDR footage and a calibrated monitor. Check gradients and highlights, then run a sustained mixed timeline with measured device allocations, thermal state and end-of-file sync.
3. Prioritize a compositor-native path for spatial passes only with signed, sparse, translucent and HDR fixture comparisons. Preserve CPU fallback. Evaluate a shared surface handoff for 10-bit output before claiming zero copy.
