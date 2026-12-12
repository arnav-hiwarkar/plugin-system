# What does a spatial glow cost across the Wasm boundary?

**Start E4 with a guest-authored image plan and keep its pixels in the host.** In 126 warm, paired Linux trials, asking Wasm to describe this glow and running the same host kernel took a median **1.015×** the direct native time. Moving the pixels into Wasm and computing there took **8.32×**. Every output matched byte for byte. This is one scalar tile experiment. It leaves near-native performance in both apps unproved.

| Timed path | Wall p50 / p95 / p99 (ms) | Paired time ÷ A, median [p05, p95] | Paired extra time p50 / p95 (ms) |
|---|---:|---:|---:|
| A · Rust directly on host planes | 1.147 / 1.484 / 1.828 | 1 | 0 / 0 |
| B · Wasm computes pixels | 9.533 / 10.538 / 11.303 | 8.317 [6.897, 8.929] | +8.376 / +9.367 |
| C · Wasm returns a plan, Rust computes pixels | 1.163 / 1.542 / 1.802 | 1.015 [0.877, 1.248] | +0.017 / +0.291 |

[Raw timings](cost.tsv) are in execution order. Match by process and sequence. Compute each ratio and difference within a triple before taking its median. Medians average the middle pair, other percentiles use nearest rank. Brackets describe observed spread. With three short processes, p99 is descriptive and the small difference between A and C is noisy. Process medians for B/A were 8.281, 8.352 and 8.319, and for C/A 1.026, 1.016 and 1.013. No trials were removed.

## Where time went

| Median phase (µs) | A | B | C |
|---|---:|---:|---:|
| Check input | 126.8 | 119.3 | 127.7 |
| Set fuel, reserve, initialize and write | — | 168.3 | 6.7 |
| Guest dispatch | — | 8,955.8 | 2.1 |
| Check reply, read, release and account fuel | — | 163.4 | 1.8 |
| Host glow kernel | 891.3 | — | 892.9 |
| Check output | 126.0 | 117.1 | 130.0 |

B copies 1,065,024 input bytes in and 1,048,576 output bytes out. Its dispatch alone took a paired median 10.04× A's kernel. Removing copies alone would leave the large compute gap. Dispatch includes the guest's own checks, fuel instrumentation and generated code. The experiment cannot separate those costs or generalize them to other kernels. Phase medians need not sum to the median total.

C sends a 32-byte request and receives a 32-byte fixed plan for highlights, radius-one box blur and additive gain, once **per tile**. The host checks its exact shape, sequence, threshold, radius and gain range, then uses the returned constants in A's fused kernel. Neither A nor C moves pixel bytes across the guest boundary. C's median combined Wasm phases were 10.6 µs. This measures one preimplemented operation shape, excluding general graph compilation, scheduling, permission checks, cache lookup and publication.

## Reproduction and checks

- The reference is plugins-home `350bae73a0d0698a02f6e6b10bdf1efeaa18f2f6`, [guest.rs](../../../tools/glow-probe/guest.rs) `craft_dispatch` and [pair.rs](../../../tools/glow-probe/tests/pair.rs) `check_pixels`. The separate scratch module extends the one-row math to a 256×256 RGBA32F interior, 258×258 supplied input, and varying gain. For each RGB channel add gain times the row-major 3×3 mean of positive excess above 1 to the center. Copy center alpha unchanged. Use one shared Rust kernel with scalar f32 arithmetic and no image cache. This bypasses package loading and uses a simplified fixed layout.
- Linux 7.3.6-arch1-2 x86_64, i5-8350U, one thread pinned to logical CPU 2, shared machine, powersave governor, turbo enabled. Rust 1.99.1 `58cf8f9c3`, LLVM 23.1.1, `-O -C panic=abort -C no-vectorize-loops -C no-vectorize-slp` for host and wasm32-unknown-unknown guest. Wasmtime 51.0.0 dev dependencies unoptimized, Cranelift Speed JIT, SIMD disabled, module validation before instantiation, zero imports. Host API overhead therefore reflects a development runtime. Fuel cap 100 million per guest turn including reserve and release. B used 39,846,104 and C used 207 each time. Fuel does not meter the host kernel.
- Before timing, fix three consecutive processes with 12 warmup triples and 42 measured triples each. Repeat ABC, CBA, BCA, ACB, CAB, BAC. Reuse buffers and separate warm stores for B and C. For each sequence seed a wrapping u32 generator with that value, advance by `1664525 × state + 1013904223` per channel. RGB uses the high 12 bits divided by 1024 minus 0.5, alpha the high byte divided by 255. Gain is `(128 + (31 × sequence mod 257)) / 256`. Measure wall time from host input validation through finite output validation. Exclude input synthesis, compilation, instantiation and post-timing byte comparison. Record FNV-1a 64 for output identification. All 126 measured outputs were distinct across sequences.
- Each process first checked an independently calculated impulse fixture including the outer halo, negative RGB and transparent bright pixels. It also tested an oversized or double reservation, wrong width, wrong sequence, operation, radius, gain or output offset, nonfinite data and a zero-fuel trap. A mismatch aborts collection. The [research fixture](benchmark/REPRODUCE.md) preserves the source, lock, original protocol, checksums and summarizer. Guest SHA-256 `2adcbbb978f0ba074522311aed96949120ad62d86d63464d3feeb7134acad881`.

### Independent checks and limits

Recalculation across all 378 rows confirmed the rounded results. The C/A medians by run order range from 0.981 to 1.058. Timing noise is material to this comparison. The harness asserts equality over all bytes and writes A's digest to all three rows afterwards. The TSV alone cannot prove equality. Record each path's digest independently in subsequent runs. A and C use the same precompiled kernel. B also clears its output when reserving storage. No optimizer, arbitrary graph compiler or production ABI was measured.

This experiment uses **emission** with preserved alpha. Its threshold, gain, radius and boundary conditions differ from the illustrative author example and the first coverage operation. See the [compositing evidence](experiments.md). Retest the actual coverage operation before setting a performance expectation.

## What the SDK should prove next

Use [ImagePlan](../SDK.md) for expressible work. Expose typed custom tile execution separately, with measured staging bytes, guest time, host work and an explicit budget. Keep preview pixels on host surfaces and send parameter drafts through [interaction](interaction.md). Cancel stale drafts before publication. Enforce host memory and work limits even when a short plan consumes little fuel.

For [E4 through F5](queue.md), compare the packaged plan against each app's equivalent built-in stack with matched quality, border, alpha, color and device placement. Include actual preview presentation and decoded export, require dispatch and output evidence, then force a bad halo, stale draft and missing pass to prove the checker catches each. Repeat across independent sessions on qualification hardware, report confidence intervals and test the [proposed 1.2× median and 1 ms p95 added preview targets](../performance.md) on complete workflows. No frame rate, browser, GPU, native helper, app or arbitrary Wasm performance claim follows from this tile.
