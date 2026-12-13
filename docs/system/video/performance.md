# What fits in one video placement?

**Price the picture that reaches the consumer.** For a single requested sample, expand
the graph through the last validated output. Keep device reads, new allocations, peak
live bytes, transfers and [boundary copies](../engine.md#87-copy-counts) separate.
The following are synthetic workloads and [source checks](../../redesign/BASELINES.md).
They test [API 4](../README.md) as proposed. No timing, vendor equivalence or new limit follows.

## One extra column

The manuals for [SP119](https://borisfx.com/documentation/sapphire/ae/blurmocurves/)
and [SP120](https://borisfx.com/documentation/sapphire/ae/blurmotion/) offer internal
blur resolution and a separate subpixel switch. Keep the same output grid. Use our
[three and five poses](sapphire-synthesis.md#work-per-placement) of one unmasked
image, with four explicit texel loads per pose. SP119 varies the transform over
shutter time. Neither fixture fetches a new picture per pose.

For Half and Quarter, build one or two [global area mips](../compute.md#footprints-and-multiple-passes),
blur at that level, then use four loads per output pixel to reconstruct directly.
Each reduction loads every overlapping input cell once per destination in a single
2D pass. Charge one additional image read per stored texel for a trusted raw-bit
[validation pass](../compute.md#completion-loss-and-software-execution) on each
target, including mips. Count repeated clamped taps. These are costs of this lowering.

| Output | Poses | Blur grid | Sampling visits | Validation visits | Total vs [268,435,456](../limits.md#5-device-gpu) |
|---|---:|---|---:|---:|---|
| 7680×4320 | 3 | Full | 398,131,200 | 33,177,600 | 431,308,800 over |
| 7680×4320 | 3 | Half | 265,420,800 | 49,766,400 | 315,187,200 over |
| 7680×4320 | 3 | Quarter | 199,065,600 | 45,619,200 | 244,684,800 within |
| 7680×4320 | 5 | Quarter | 215,654,400 | 45,619,200 | 261,273,600 within |
| 7681×4320 | 5 | Quarter | 232,260,480 | 45,623,520 | 277,884,000 over |

Both last rows have 3,840 columns in the first mip. The extra source column
changes **every** first-level horizontal footprint from two cells to three.
For input n and output m = floor(n/2), count
`ceil((i+1)n/m) − floor(in/m)` at column i. Multiply the axis sums. Even the
smaller Quarter case needs 696.09375 MiB of new RGBA32F textures with separate
backing for all four targets. That exceeds the ordinary 256 MiB before validation
buffers. Test reusable tiled backing after its last reader and fence, or a declared
increase with approval and capacity. Neither changes the fixed visit limit.

**Keep three switches independent.** Adobe's [composition profiler](https://helpx.adobe.com/after-effects/desktop/work-with-compositions/composition-profiler/composition-profiler.html)
reflects viewer scale and partial cache hits. [Premiere playback](https://helpx.adobe.com/premiere/desktop/get-started/source-and-program-monitor-adjustments/enable-high-quality-playback.html)
and pause can differ even at full scale. Key the delivered rendition and grid,
authored blur settings and effective preview quality separately. FilmCraft
`05825bc05f5a`, `crates/frame/src/lib.rs:302–305,420–442,659–661`, uses complete
2×2 boxes at half scale on the tested grids. A last-corner impulse vanishes on
odd widths or heights. A full-extent area mip preserves a contribution. Never
substitute one for the other based on size. Alternate play, pause, seek and export
on that impulse. [Final](../compute.md#12-preview-and-final) must match a cold
full-quality preview before display conversion. Over budget, refuse the requested
path instead of silently selecting Quarter.

## Ten pictures and eight bindings

[SP215](https://borisfx.com/documentation/sapphire/ae/timeaverage/) defaults to
ten equally weighted frames and describes resets on jumps. Keep the existing
[cold seek test](sapphire-time.md#analysis-and-replay). For ten complete opaque
inputs, sum oldest first in binary32. On the CPU graph preserve the addition order.
For a custom shader with separate textures the [eight bindings](../limits.md#16-plans-probes-and-shaders)
allow a first pass summing eight into a full-precision data target. Continue with
the partial and two pictures, then divide by ten. This costs eleven reads per
pixel before validation, 91,238,400 at UHD and **364,953,600 at 8K**. An atlas
can change binding count but still needs ten reads plus any packing.

Cache immutable **inputs**. For 24 consecutive windows ending at frames 9…32,
240 uses need only 33 distinct pictures. Keeping the nine shared UHD inputs
between requests costs 1,194,393,600 bytes. Recheck each [identity and grant](../compute.md#10-caching-and-invalidation).
Keeping only a running sum changes the answer. Start with 65504 and ten values
of 1/512. Subtract the departing highlight from the first ten-value sum and
add the last value. The new mean is 1/5120 instead of 1/512, exceeding the
maximum normalized error of 0.001. A new implementation needs its own agreement test.

## Five pictures through a CPU filter

The [Neat Video v6 guide, p. 21](https://www.neatvideo.com/user-guides/nv6/NVPRUG.pdf#page=21)
distinguishes temporal quality from radius two, which uses five frames.
[Reported host issues](https://www.neatvideo.com/support/known-issues/premiere)
include repeated neighbors after retiming and lower-resolution inputs after
profiling. For AE037 and PR041 check actual presentation identities and the
profile's rendition before crediting reuse. A legitimate hold can repeat a
sample. A duplicate supplied for a distinct bracket fails.

Use a radius-one spatial sum over all five planes to isolate transport. Motion
search, warps, weights and scratch cost extra. At 1080p each RGBA32F span fits
64 MiB. Together with a distinct output they need 199,065,600 bytes, beyond the
ordinary [128 MiB call](../limits.md#3-one-call-by-shape). At 8K even an approved
4 GiB Wasm instance cannot hold eight inputs and an output (4,556.25 MiB).

With 256² interiors and clipped halos, n by m tiles copy
`16 × [5(W+2n−2)(H+2m−2) + WH]` bytes from app planes into desktop Wasm
and back to an app image. At UHD this is **806,051,840 bytes** over 135 calls.
The largest payload per call is 6,373,696 bytes before aligned control, state,
stack and scratch. Keep the complete finite scan even when fused with copying.

| Route for the same UHD neighborhood | Additional work to expose in the trace |
|---|---|
| CPU host graph | Compare to the built-in trace. Count gathers, intermediates and validation even with zero sandbox copies. |
| Resident GPU graph | A direct 5×9 gather needs 373,248,000 visits before checks. Reject that lowering. Splitting into passes can change the answer. |
| Guarded Wasmtime | Arm before instantiation. Compare fresh scopes with eligible warm checkouts, refill inputs on every call and count copied halos. Report guest CPU separately from the one elapsed deadline across all waves. |
| Qualified helper only | For private inputs copied into reusable shared regions and a private output snapshot, the same tile schedule copies the same payload. Charge zeroing, page rounding, validation and any later assembly. Retain mappings through disposal. |

**Try a cheaper graph.** Sum over time, then across three columns, then three
rows. With transparent borders and one validation read per target texel, budget
5 + 3 + 3 + 3 visits per pixel, or 116,121,600 at UHD. Three new full-size
targets still exceed the allocation default. Test reuse of the first backing for
the last pass. More importantly, the reordered sum failed the error test in
1,894 of 1,980 signed HDR cases. Fix the reference order before qualifying CPU
and GPU together. This optimization cannot silently replace a frame-major sum.

**Change the sinks.** Start with five distinct device images. Read each back once
in full, gather halos locally, upload one output to a GPU consumer and read its
equal-size result for a CPU writer. That is seven useful planes, 928,972,800 bytes
at UHD, separate from host copies and pitch. At 60 fresh disjoint requests/s the
route requires 51.91 GiB/s. A hypothetical shared 16 GiB/s transfer ceiling rules
it out even with free computation. Adjacent windows with retained input staging
need a different count. Compare like sinks under the [paired protocol](../compute.md#comparison-protocol).

Keep [desktop guards](../engine.md#54-guarded-wasmtime) on. Even a host graph
pays for guarded planning, admission and validation. Test the warm 1 ms planning
target separately from probe execution. For a guest kernel check CPU again on
exit and measure cancellation through unwind and final release.
For a [helper retry](../native.md#failure-and-retirement)
charge all worker CPU and reaping time against the original budgets. The default
512 MiB process commitment does not enlarge the call. Native execution remains
withheld pending qualification and confers no direct device access.

## Trace past the host entry point

Paths below start at `crates/` in the two pinned hosts. The archived kit
`68bd8c3e27f5` counts process-wide bytes and steps in `plugin-host/src/measure.rs`.
Those totals cannot attribute the following work to one request.

**EffectCraft** `c365cc90aa69`. On a successful synchronous UHD chain with
unchanged dimensions and no temporal smoothing, run Shadow/Highlight then Auto
Levels. In `gpu/src/effects.rs:109–152` count one upload and final download.
`gpu/src/fx_tone.rs:42–76,377–405` also downloads each effect's input and, with
positive black or white clipping in the first effect, its adjusted result.
At 16 bytes/pixel (`gpu/src/context.rs:1781–1802,2263–2274`) that is **506.25
or 632.8125 MiB** of image transfers. A resident plan needs verified on-device
reductions. Reject a trace hiding those intermediate reads.

Enable one second of smoothing at 24 fps. `effects/src/color2.rs:281–379,398–413`
can use **49 pictures**, beyond 32 local samples plus four anchors. A scene cut
can still cost a read to detect. For one fixed center on an identity timeline,
test an authorized [ordered Job](sapphire-time.md#job-pages-and-private-data) at
1080p. Build four 1,024-bin alpha-weighted binary64 histograms per picture.
All 49 need 1,568 KiB, too large for a 1 MiB cursor. Keep the 24 earlier summaries
(768 KiB), fold nearest first into the center, then stream later summaries.
Preserve center brightness and cut state independently. Budget cursor metadata,
recheck the exact upstream stage on resume and refuse a missing required picture.
The generic luminance reduction cannot replace the RGB statistics.

**FilmCraft** `05825bc05f5a`. Follow `gpu/src/export_renderer.rs:155–205` into
`gpu/src/lib.rs:238–246,270–311,612–650,924–932`. Two layers sharing one UHD
float frame prepare **126.5625 MiB** of half data before upload lookup. With
no CPU effects, a single cold upload is 63.28125 MiB and a retained hit needs
none. The preparation still happens. Count conversion separately and test sharing
by immutable input and conversion profile. The accumulator readback costs eight
bytes/pixel versus four after opaque resolve (lines 1374–1395,1461–1516).
Changing that sink loses alpha. Check precision too. The half converter at
lines 138–165 rounds 2⁻²⁵ upward and maps 65520 to infinity. Reject overflow
under the [plane contract](../compute.md#planes-and-colour) before publication.
