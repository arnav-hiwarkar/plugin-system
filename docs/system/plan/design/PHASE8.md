# 16 December 2026 · Mac movie rendering and encoding

[Usage and method](../../../../../phase8-local/README.md) · [43 timed exports](../../../../../phase8-local/timings.csv) · [Full local commits](../../../../../phase8-local/measurements/commits.txt) · [Tests](../../../../../phase8-local/measurements/tests.txt). Outputs live beside the repositories in phase8-local. The workspace contains 57 decoded MP4s and three extra editable projects. All work is local on plugin-system.

## Delivery

- Shared kit 0105d21, bcbedc2, 3e97a11, documentation 7a0b5e7. The three editors pin 3e97a11. The new native-only craft-encode crate streams planes through the installed SvtAv1EncApp. The host checks the packets and installs the final AV1 configuration in its own muxer. No new plugin permission, guest interface, network access, craft-libs repin or external installation. The shared verified GPU path accepts aperture up to scaled radius 12 within its work budget. Five device fixtures including thin strips ran on Metal. Unverified raster aperture stays on CPU.
- EffectCraft 2d0803101 and 88bfac14d. Use Render Queue → Renderer and Output Module → Encoder, or the CLI renderer and encoder flags. Set CRAFT_VIDEOTOOLBOX=1 for macOS H.264 through the fixed local FFmpeg binary, CRAFT_SVT_AV1=1 for software AV1. Both require explicit selection. Keep Built-in for default exports. MP4 audio stays with the editor. GPU compositing and 8-bit planar conversion are separately visible. Software-only projects retain their policy. Main 10 accepts 8-bit source RGBA.
- FilmCraft d9b2f6ef, b1b12b71, eff9d2a3. File → Export → Media offers AV1 MP4 with CRAFT_SVT_AV1=1. Compatible registered hardware keeps priority. Software uses reusable planes, one-pass VBR or integer CRF. H.264 and HEVC ran on native VideoToolbox. PQ and HLG sequences produced tagged 10-bit AV1, with CPU fallback for wide-gamut compositing. Test images came from SDR. The desktop was built and exercised via file.exportMedia. The combined CLI build was stopped when it began a cold dependency rebuild. Standalone FilmCraft CLI verification remains open.
- PhotoCraft 846997933, 464c9168b, ef2ed4b62. Direct float tile reads and uniform-mask storage reduce intermediate copies. Review via Filter → Plugins → Portrait Retouch. The full selection and CPU verification still govern Apply. The built desktop and UI checks used bcbedc2. Its only difference from the pin is in craft-encode, which PhotoCraft does not use. All 22 engine checks passed again with GPU required at the final pin.

Focused suites passed 150 test executions including repeats across presets, opt-ins and pins. See the test breakdown for the nested test and the initial empty filter. The local builds reported linker unwind warnings and an existing Rust compatibility warning for block 0.1.6.

## What to use

On M5 the 48-frame 1080p MovingGlow composition with CPU compositing took 0.918 s for VideoToolbox H.264 and 1.673 s for the built-in H.264 encoder. Software AV1 took 1.145 s with SVT and 39.141 s with the built-in encoder. These development builds had different actual bitrates and pixel errors at a common requested 10 Mbps. The 48 frames include 22 distinct reference images.

For the paired moving tiles projects, all 48 reference frames changed. VideoToolbox with GPU compositing won with the optical stack off (0.335 s versus 0.519 s CPU). CPU won with it on (2.802 s versus 3.597 s GPU). Auto chose the slower renderer in two of four tile runs. GPU compositing can still use CPU effects. CLI memory excludes child processes and device allocations. A five-second GPU export through each encoder had sync samples at 0, 2 and 4 seconds. Seeks to both later samples matched sequential decode.

## Next verification

Check longer source footage at matched visual quality, total memory including helpers, a second GPU, hardware failures, unresponsive encoder cancellation and calibrated HDR output. Measure Auto decisions on repeated moving content before tuning. Fixed helper paths and host opt-ins remain local prerequisites. Keep these tests separate from the Phase 6 community GlowCraft comparison. No signing, release, publishing or AI work.
