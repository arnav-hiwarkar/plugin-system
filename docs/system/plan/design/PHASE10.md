# 17 December 2026 · Local hardware encoding and plugin profiling

[Run the builds](../../../../../phase10-local/README.md) · [Per-run measurements](../../../../../phase10-local/timings.csv) · [Decoded video hashes](../../../../../phase10-local/streams.csv) · [Encoder evidence](../../../../../phase10-local/measurements/)

## Decisions from ExportCraft

The local [ExportCraft research](t3-thread://v2/5df2eb29-79b9-431d-99a9-a501614c1c2f/91a2b261-c779-4401-adee-1f4da6ed339f) and [implementation record](t3-thread://v2/5df2eb29-79b9-431d-99a9-a501614c1c2f/mcp:launch:a3a41395d0eb3c483d89f2b2f0d9b4b6934c681fdbdd49c601fb26878bc7e92d) informed the Mac work. Use a hardware-required offline VideoToolbox session, keep one encoder per movie, separate renderer choice from compression, and compare decoded video against a color-tagged reference. FilmCraft already had the platform bridge. Sharing it avoids importing either editor into the other. Fixed frame order keeps decode and presentation times equal for both muxers. Reordering, additional parallel sessions, and opaque quality presets would change that contract or need independent measurement.

## Local changes

- Kit 03d6944 moves the Mac hardware session into craft-videotoolbox. The host owns bounded packet delivery, timing checks and completion checks. GPU-backed 4:2:0 planes can enter through NV12. A CPU-rendered frame can use BGRA. Every app still owns its job lifecycle, muxer and cancellation. No plugin gains process, device or file access.
- EffectCraft d073d3373 and c5b923462 connect native H.264 and HEVC to both export entry points and allow integrated adapters to read mapped conversion results without a second staging buffer. A supported staging path remains. Hardware stays explicit. The old H.264 helper can still be requested for other output colors via the host environment. Native HEVC is 8-bit Main with automatic level. The project acceleration preference still takes precedence.
- FilmCraft 0cc1c404 and b6241e82 retain the first-picture fallback, and copy only active rows from GPU output when a reused buffer is larger than the current frame. Aligned rows use a single copy. The existing SVT-AV1 path remains opt-in software in both apps.
- EffectCraft 7c9621062 and FilmCraft f0fa41f0 restore Windows bindings to their versions before the local pin. EffectCraft 7edbf0413 adds compatible HEVC queue choices. EffectCraft 17b469d77 resolves explicit profile, level and inferred output extension before deciding whether to retain the previous encoder.
- Kit 66ccdc2 adds craft_ext::profile::synthetic and the craft-ext profile command for editable and packed optical recipes. It bounds dimensions and time, runs the default controls on a generated frame with transparency and an HDR emitter, and reports cumulative pass hashes. The command has no editor dependency, so the app manifests stay pinned at 03d6944. These are unpublished local commits.

## Evidence and remaining work

The desktop checks used isolated profiles and real control commands. The EffectCraft queue used a saved native optical effect with import review Off. FilmCraft reported the native encoder on H.264 and HEVC and software SVT on AV1. All 78 retained MP4s decoded with matching declared frame counts. The M5 measurements include 61 timed CLI runs. For the 48-frame 1080p H.264 glow project, the current CPU compositor was faster than the GPU compositor but used considerably more parent memory. For the same project with effects off, GPU was faster. FilmCraft hardware throughput was effectively unchanged. Its decoded frames matched the prior build on the paired Auto runs. See the run guide for samples, methodology, durations and quality scores.

Hardware AV1 is unavailable on this Mac. Windows encoding and DX12 were not run. Integrated memory still requires CPU access to rendered bytes and a pixel-buffer handoff. Some effects use CPU paths. These short tests do not cover native HDR display output, long-GOP reordering or all plugin and media combinations. Next measure long mixed footage, audio sync and memory under sustained load, then run native Windows hardware AV1 on supported hardware. Keep explicit opt-ins, host-only encoding, cancellation and private preview checks intact.

## Verification record

[Exact local commits](../../../../../phase10-local/measurements/commits.txt) · [Focused tests and command examples](../../../../../phase10-local/measurements/checks.txt)

80 distinct focused tests passed across the shared encoder (2), profiling CLI (2), EffectCraft engine, export and GPU (38), EffectCraft menu (2), and FilmCraft GPU, platform and export integration (36). The two desktop apps and CLIs built and ran locally. The last EffectCraft desktop rerun reproduced the earlier decoded hashes for all three codecs. The command examples were run on the desktop machine. Unmatched development-profile settings and a large compact-unwind section generated build warnings. No release build or installer was produced.

Local review used three rounds with gpt-6.2-sol at medium effort. The first caught the Windows graphics dependency change and incompatible HEVC queue combinations. The second caught a format-change ordering issue. The final review approved both corrections. No findings declined. Token usage was unavailable. Compared with the Phase 9 bases the implementation changed from 36 files (+1,587/−921) to 36 files (+1,686/−926), including the profile and format regression tests. Work remained on local plugin-system branches.
