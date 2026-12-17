# Resident bloom, surface sharing and repeatable projects

17 December 2026, local Apple M5. [Benchmark guide](../../../../../phase12-local/README.md) · [First plugin](../../../../../phase12-local/START-HERE.md) · [Summary](../../../../../phase12-local/measurements/summary.json)

## Source

- Kit 006ac5f adds a Metal-backed Core Video surface pool. 46bd4fb prepares a complete bounded linear Bloom or Soft Glow stack and the host shader.
- EffectCraft 8182e3e03 writes eligible 8-bit SDR frames to the VideoToolbox session pool. The GPU blits NV12 planes and waits for completion before submission. This avoids CPU mapping, with a copy path for unsupported conditions. Set EFFECTCRAFT_DISABLE_SHARED_NV12=1 to isolate transport. Main 10 and FilmCraft use their existing routes.
- EffectCraft 618e926a6 pins the kit and runs compatible full-strength neutral stacks on the compositor. Limits cover pixel count, radius and cumulative sampling. The CPU handles mixed stacks, Diffusion, unsupported inputs and the independent comparison. c29ec9dfd shares checker coverage across backends. 76dc54e2e keeps the products separate in normal blending. c8df7fb38 documents the paths.
- FilmCraft 109fc597 and PhotoCraft ef2ed4b62 were unchanged. The [editable package](../../../../../phase12-local/projects/TwinHalo.json) matched the [packed file](../../../../../phase12-local/projects/TwinHalo.craftplugin) for all three destinations in the kit CLI. This verifies package compatibility. Native projects were assembled as rendering fixtures, independent of interactive consent.

## Evidence

12 focused GPU tests passed on hardware. Local CLI measurements use four Rayon workers. The paired 48-frame jobs averaged 2.86×, 4.53× and 2.10× the prior throughput for Halo, Panels and Halostress respectively. Only two observations per build were averaged. The original TilesGlow now matches CPU on every decoded RGBA pixel. Separate tests still found 281 one-level differences on Halo and 13 differences up to four levels on Spark across 99,532,800 positions each.

The two-minute mixed synthetic control produced identical decoded video with shared and copied surfaces. Elapsed time was essentially flat. The Relay optical workload used 2,880 shared frames and took 79.99 s with 5,974 MiB maximum process RSS. Four long exports preserved all 120 flash and tone timings. Correctly tagged PQ and HLG HEVC preserved all sampled grey levels and color within one code on both apps. The untagged control exposed a different import assumption. The 24 native project files include paired controls and two extra FilmCraft working-space variants.

## Remaining work

Use the [replay guide](../../../../../phase12-local/README.md) before changing defaults. Profile the memory high-water mark on Relay. Separate media caching from GPU resources and in-flight queue depth. Investigate sparse emitters at low alpha and transfer-function rounding before promising exact output. Evaluate P010 and FilmCraft surface sharing separately. Camera footage, a calibrated HDR display with a meter and physical Windows hardware remain unverified. No release or publishing.
