# 16 December 2026 · Render selection and encoder recovery on Apple M5

[Use the builds and inspect results](../../../../../phase9-local/README.md) · [Movie inventory](../../../../../phase9-local/inventory.csv) · [Tiles](../../../../../phase9-local/timings.csv) · [Decoded footage](../../../../../phase9-local/decoded-input.csv) · [Local commits](../../../../../phase9-local/measurements/commits.txt)

## What changed

- Shared kit 2e220bc. Host-only EncoderPipe interrupts blocked writes and finalization on job cancellation. One active write or flush can take up to 60 seconds. Time waiting for the next picture is excluded. The IVF reader avoids shifting full payloads. No new plugin privileges.
- EffectCraft bbf7ee12b, 839a0519f, 436b98734. Auto times matching generated frames, keeps the chosen frames and skips a CPU probe when estimated remaining GPU rendering is at most half a second. The CPU wins for over 10% lower time with three matched samples. For direct video and frame sequences, decoder reuse can bias the second sample. Use adjacent sets and require two fresh frames per compositor after warm-up. Smaller batches keep the project renderer. Shorter matched samples and disjoint sets keep a 15% margin. VideoToolbox packet conversion reuses the sample buffer. Both external encoders respond to Stop.
- FilmCraft 2096c35d, 99da3ca9, bea75c82. AV1 Auto, Hardware and Software in settings, presets, queue, desktop and CLI. Host opt-in controls SVT. Hardware-only refuses on this Mac. CLI format inference respects JSON. PQ and HLG write reusable planes directly. Cancelling the active queued SVT job interrupts the helper. Queue Stop only prevents the next job from starting.
- Both movie editors pin 2e220bc in manifests and locks. The current craft-ext source has no pin subcommand. Inspected the revisions directly and built locked, with file-only resolution of the local kit. PhotoCraft remains on 3e97a11. Only movie encoding changed in the kit. No craft-libs edits, installs, signing, publishing, pushes or CI.

## Verification

Built EffectCraft 0.26.0 and FilmCraft 0.21.1 desktops and CLIs with the plugin GPU features. The Mac linker warned about large unwind sections. The kit ran four targeted checks twice across presets. EffectCraft passed 50 focused tests. FilmCraft passed 27 export checks, six opt-in repetitions, a CLI case and an engine case. [Full test names](../../../../../phase9-local/measurements/test-results.txt). The UI-specific format-switch unit test and hands-on interaction with the new menus remain open. Private desktop control sessions were closed after use. The queue and command paths produced real MP4s. Stalled helper cancellation left no partial destination in all three cases, and FilmCraft retried the same item successfully.

The 75 local movies include 36 Tiles exports, 24 decoded-input exports, four EffectCraft desktop queue outputs, five FilmCraft CLI movies and six FilmCraft desktop movies. All decoded with FFmpeg. Phase 8 controls are included. H.264 decoded hashes matched all four forced comparisons with Phase 8. Three SVT decoded hashes differed, with at most 0.0063 dB change against the reference. The comparison is about the local renderers and codecs, separate from the Phase 6 community plugin investigation.

## Next

Start with longer footage containing scene changes, nested precomps and mixed CPU and GPU effects. Compare whole-job time and peak memory including helpers at matched quality. Forced CPU was quicker for the generated glow but much more memory intensive. At six workers Auto still chose CPU on a decoded AV1 job where GPU was faster. Check Windows hardware AV1, physical HDR sources and displays, format switching and longer stalled flushes. Preserve host opt-ins and use a separate profile. The source remains local.
