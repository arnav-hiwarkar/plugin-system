# Verified glow and shared movie surfaces

17 December 2026 · Apple M5, local only. [Results and replay](../../../../../phase13-local/README.md) · [First author exercise](../../../../../phase13-local/START-HERE.md) · [67 focused test names](../../../../../phase13-local/proof/tests.txt)

## Local source on plugin-system

- Kit 2c1045b exposes transfer-tagged P010 surfaces. f025d68 checks the Main 10 profile, 4:2:0 layout and both component depths after draining the first picture, including surface-first encoding. 390160a preserves the weighted bloom arithmetic. c3ca484 skips zero terms without reducing filter coverage. 8ed7ea7 adds bounded local arrays in the author-side numerical worker.
- EffectCraft 0c70ae789 releases movie inputs after optical upload. 5a01bcedf, 5294494ec and 9ee6c3e8a integrate the kit and Main 10 path. The final pin is c3ca484. A Metal capability and padded-buffer check precedes rendering. Limit each of two overlapping batches to a 96 MiB target, at least one picture. Release pictures as they are submitted and disable surface attempts after two failures. The P010 shader flags invalid samples. The renderer reads one status word before copying planes into encoder-owned textures.
- FilmCraft b0ee2ab8, 66bd845a and 5457985f add SDR NV12 handoff, host fallback, diagnostics and an optional independent FFmpeg decode test. Pin f025d68 contains all the encoder changes. FilmCraft has no consumer of the subsequent EffectCraft bloom shader shortcut.
- PhotoCraft df9474dc2 reuses linear high-depth optical draft storage and skips redundant comparisons for dense staging. Its earlier 3e97a11 kit pin retains the same review contract. Check independent CPU verification before adopting pixels.

## Review follow-up

The shared first-frame check covers host, mixed and shared-only sessions. The hardware regression compares padded 10-bit luma and chroma words across every row, rejects non-finite values and confirms packet output. FilmCraft decodes an alternating red GPU, black host, blue GPU stream on the Mac with FILMCRAFT_TEST_FFMPEG set to the local FFmpeg executable. The storage and feature checks precede the compositor. Actual job timing reports the route used. These paths use a GPU copy. They cannot guarantee that every upstream effect or output transform avoids CPU processing.

## Remaining work

Profile compensated tent weights before changing the precision budget again. Keep the signed and translucent float tests and all 144 lossless frames, including sparse emitters. Validate camera media and a calibrated HDR monitor with a meter when available. FilmCraft's HDR path still uses host planes. Check sustained multi-hour working sets, full desktop interaction and Windows hardware separately. Do not infer display accuracy, arbitrary guest execution, or a general speedup from these tests. No network, publishing or release step is needed for these local comparisons.
