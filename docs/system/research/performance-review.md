# What does a usable frame cost?

12 December 2026 · Pass 16 at `0a85bfd`. This review reanalyses earlier observations and checks
arithmetic. The comparisons below are proposed tests. No new runtime timings or app qualifications.

Start with an authored plan where the host already implements the operation. It gives the host
a chance to keep the image where the next consumer needs it. For a custom kernel, measure what
it takes to reach that same consumer with the same output. A fast invocation can still miss
the frame while waiting on a fence, creating a fresh instance or filling a halo.

## Which measurements survive?

| Earlier observation | What it establishes | What to repeat |
|---|---|---|
| [Scalar emission](../../redesign/pair/cost.md) on a shared Linux i5-8350U. One 258² input, 256² output. A direct, B guest pixels, C guest plan and A's kernel. | Rejoined [378 timings](../../redesign/pair/cost.tsv) by process and sequence. Median of 126 ratios B/A 8.316572, C/A 1.014686. C beat A in 38 triples. Its p95 paired difference was +291,106 ns. | Warm scalar, fuel, simplified ABI and a fixed 32-byte plan per tile. The [harness](../../redesign/pair/benchmark/main.rs) checks equality then repeats A's digest. Retain independent outputs. Test one validated coverage graph per request in both apps. |
| Same triples, final finite scan of 1 MiB | A, B and C median check phases took 125,998, 117,107 and 130,031 ns. All 378 exceeded 100 µs. B spent a median 1.22% of its turn here, A 10.83%. | A percentage alone rewards a slower kernel. The 100 µs estimate in engine test 11 needs a release measurement. Compare a separate scan with a fused copy and scan. Keep every finite check. |
| [Engine study §§2.1–2.2](engine-perf.md) on the same CPU model. One SIMD gather tile reported 1.28× with epochs. Gain fell from 1.85× to 1.35× with unrolling. | The separate surviving `final.tsv` gives 1.270× for the SIMD gather, 16.978× for the scalar source loop, 1.114× for 1080p SIMD blur and 1.024× for 1080p radius-eight SIMD glow, relative to each case's baseline x86-64 build. | These are ratios from rotating runs with preallocated buffers. `guardlane` sets a trap deadline 2⁴⁰ ticks out and ticks every 2 ms. `ship` continues on callbacks. Neither enforces the [current stop policy](../engine.md#103-the-clock-thread). Compare against the full native vector set. |
| Study §8.2 reports 12.4 vs 27.8 ms native | The surviving `tiles()` loops 32 times over the same 256² buffers on one worker. That covers 2,097,152 pixel visits versus 2,073,600 pixels at 1080p. No stitched result or adjacent halo check. | No evidence here for a 4K speedup or a worker scaling curve. Check running sums at tile seams before timing. |
| Study §2.5 reports 18.7 and 19.2 ms at 4K, 7.8 and 7.3 µs for small instances | Two CPU copies sum to 37.9 ms. The instance paths create a store and call `k_nop` through ordinary linking or `InstancePre`. | No clear, GPU time or end-to-end API 3 measurement in that sum. Measure authenticated snapshot, ABI, initialization, allocator, first touch, validation and retirement separately. |
| Study §2.3 reports a 30 ns empty boundary and a 64-frame stereo biquad at 669 ns vs 523 ns. | The surviving latency run gives p99.9 of 997 ns for default and 3,250 ns for `ship`, maxima 45,747 and 523,396 ns. Configurations and ticker contention change together. | Neither an isolated price per callback nor a device test. Include event checks, staging, clocks, real concurrent routing and late disposition. |

The study names temporary files. At review the SHA-256 prefixes were `b6b6ee924b56` for
`src/main.rs`, `ac0cf7351219` for `guest.rs`, `5b034d091dfc` for `out/final.tsv`
(17 cases × 5 summary rows) and `dc6eb23f3634` for `out/lat.tsv`. These are local observations,
without individual samples for recomputing the ratios. The [preserved scalar protocol](../../redesign/pair/benchmark/REPRODUCE.md)
is a different experiment. Its seven retained inputs and the timing file match the listed checksums.

### A faster answer can be different

The study reported only a power-function mismatch. The SIMD gather case also has two output hashes.
Reproduce this negative control independently of the temporary files. Fill 258² RGBA channels in
row order, starting at unsigned 7. Before each channel set
`s = (1664525 × s + 1013904223) mod 2³²`. Use `−0.5 + 3.5 × ((s >> 8) / 2²⁴)`.
Round every arithmetic operation and constant to binary32. For each interior RGB channel,
sum the nine positive excesses over 1 in row order starting at zero, then add the scaled
sum to the centre. Preserve alpha. Hash consecutive little-endian 64-bit output words, starting at
`cbf29ce484222325` in hex, by XOR with each word then multiply by hex `100000001b3` modulo 2⁶⁴.

| Order at gain 0.57 | Digest | Green at output (3,0), zero based |
|---|---|---:|
| `(sum / 9) × gain` | `f91a44002932eb61` | 2.2360966205596924 |
| `sum × (gain / 9)` | `f89fb453a8f1dfa3` | 2.2360968589782715 |

This reconstruction matched both recorded digests. **17,044 of 196,608 RGB values changed**,
maximum absolute difference 2⁻²². The scalar fallback and vector path are distinct arithmetic.
Do not credit a substitution under exact agreement. Neither implements
[coverage](../compute.md#15-qualification-suite), which also changes alpha and specifies its own order.

## Price the route

For tightly packed RGBA32F let B = 16WH bytes. From a GPU image through one pointwise CPU
operation back to GPU count B down and B up. A subsequent CPU sink adds B down. These are
useful bytes, independent of CPU copies, device-local validation and padded storage.

| Frame | B in MiB | Round trip in MiB | With CPU sink in MiB | 256² interiors | Input bytes with radius one | Padded input bytes |
|---|---:|---:|---:|---:|---:|---:|
| 3840×2160 | 126.5625 | 253.125 | 379.6875 | 135 | 134,861,760 | 142,179,840 |
| 7680×4320 | 506.25 | 1,012.5 | 1,518.75 | 510 | 539,199,360 | 568,458,240 |

The last two columns describe a different input schedule. Allocate one staging rectangle per
tile, including explicit zero border outside the image, without halo reuse. The total over tiles
is `16(W+2rn)(H+2rm)` with radius r and n,m the ceiling tile counts. Reserve complete rows
rounded up to 256 bytes in this test. Outer zeros can be synthesized locally. Measure the actual
regions transferred, the number of commands and the peak live subset separately. A coalesced
full-frame read followed by local halo gathering has a different cost.

For [WebGPU encoder copies and linear data size](https://www.w3.org/TR/2026/CRD-webgpu-20261116/)
(§§11.2.2 and 11.2.6), distinguish pitch from the last row's payload.
At 3841×2161 the payload is 132,806,416 bytes. At offset zero and pitch 61,696 a single
layer needs `2160 × pitch + 3841 × 16` = 133,324,816 bytes. Our full-row reservation uses
133,325,056. Neither number measures physical bus traffic. Observe the actual mapping and
completion dependencies under the same standard's promise ordering rules (§3.2.2).

At 60 fresh frames per second the pointwise round trip alone demands 14.83 GiB/s at
4K or 59.33 GiB/s at 8K in useful payload. Compute has a separate constraint. Suppose
eight workers start ready and each interior takes exactly 2 ms, the example in
[engine test 11](../engine.md#17-test-plan). With no other work, 135 and 510 interiors take 17 and
64 waves, or 34 and 128 ms. To finish each frame in one 60 Hz interval on that schedule,
equal tile times must fall to at most 0.9804 and 0.2604 ms respectively, rounded.
Measure partial tiles, pipelining, contention and presentation on the actual route.
The example predicts neither throughput nor achievable refresh rate.

- Two new 4K textures use 253.125 MiB before alignment. Only 2.875 MiB of the default
  `device.step.alloc` remains for new allocations. Even one new full 8K texture exceeds it.
  Tile with reused backing where legal. Reallocating every tile can reduce peak without reducing
  cumulative allocation. At nine device reads per pixel even one 8K gather needs 298,598,400
  visits against 268,435,456. Splitting the same work cannot rescue this step.
- The default span cannot hold a 4K plane. With approved whole-frame spans, distinct 8K input
  and output use 1,012.5 MiB in the instance before scratch. Even one additional full-plane
  staging buffer exceeds the 1 GiB web pool in combination. A 256 MiB module maximum with
  1 MiB staging per lane fits at most three lanes there, before other charges.
- Check idle eviction against a real release. With a 1,024 MiB pool vary reclaimable idle
  0/128, unreleased 0/128/256, live 0/128/256, module maximum 128/256/512 and staging
  1/16/64/128 MiB, with 1–8 lanes. Comparing the sum after eviction with whole lanes fitting
  in remaining space gives 506 fits in 1,728 cases. Ignoring staging and unreleased memory
  admits 334 more. This is a capacity calculation, independent of entry eligibility.
- For two optional byte outputs choose absent, 1 byte, 64 MiB minus one byte, 64 MiB,
  64 MiB plus one byte, 128 MiB, 1 GiB or 1 GiB plus one byte independently. Try effective
  spans of 64/128/1024 MiB, replies of 32/262144/262145 bytes and instance budgets of
  128/256/1024/4096 MiB. Assume 4 MiB of other costs including alignment and a fitting pool.
  Subtraction per reservation matched a wide sum in 2,304 cases. Of 638 fits, a single
  aggregate span cap falsely rejects 232. Per-span and reply checks alone miss 170 overflows
  of instance capacity. These are byte bounds before kind validation.
- Checked tile sums against the formula and output coverage by area for all width and height
  pairs from {1,7,64,255,256,257,511,512,513,1920,2160,3840,3841,4320,7680},
  edges 64/128/256/512 and radii 0/1/8/16. All 3,600 matched. No pixel kernel ran.

## Contention and deadlines

Use a deterministic host clock and explicit readiness events for ordering tests. Repeat with real
devices for latency. The following arithmetic checks cover the proposed rules only.

1. **Queue and cancellation.** Use a single compute worker, then the offered pool. Hold one
   offline sample page before the next block. A ready interactive tile must run before release.
   Cancel just before readiness and then in the reverse order. Expect one settlement, no stale
   block and no refund for outstanding I/O. Repeat with two waiters on one frame and cancel
   only one. During a continuous scrub, age a ready export through Preview at 500 ms and
   Interactive at 1,000 ms. Require its owner turn among peers. Retest after a failed memory
   reservation. A cancelled, expired or unsatisfiable task cannot retain priority or occupy a worker.
2. **Elapsed time.** Give planning, pending decode, two waves and validation 30, 80, 60, 60
   and 20 ms consecutively. Each fits a fresh preview allowance. Together they reach 250 ms,
   so no output. With the last phase at 19 ms, the elapsed check alone passes. For deadlines
   D of 250 and 15,000 ms, take two through five serial durations from {0, 1, D/2, D−1, D}.
   Saturating remaining time agreed with absolute expiry in 7,800 cases. Of 7,396 expiries,
   2,316 escape if every phase starts over. Overlapping workers share elapsed time. Trace
   their CPU separately. Never add overlapping phase medians to predict wall time.
3. **UI.** Test [P1 and T47](../ui.md#15-conformance) at 60 and 120 Hz. Replay 240 evenly
   spaced drag samples over one second, then release. Compare generated, custom commit-only
   and live controls against equivalent native panels. Add 24 visible thumbnail requests
   and a background export. Repeat with a parked command in the same package and in a
   different one. Measure event to local echo, admission, response, atomic swap and correction,
   including missed refreshes. Count coalesced inputs, refused gestures and terminals.
   Repeat until each scored p95 has at least 400 observations per side per batch. Count
   one correction per completed gesture for a commit-only control. Report missing corrections.
   Exercise [WC001](../needs/checks/wordcraft-workflows.md) and
   [DC046](../needs/checks/designcraft-workflows.md) with a stale result before adoption.
4. **Simultaneous replies.** Nine ready swaps at the UI study's estimated 0.5 ms each
   need 4.5 ms before painting. Compare nine mounts in one package with eight plus one,
   first steady, then releasing prepared results together. For a capacity check only, use
   1–16 and 0–16 ready swaps from two packages, plus pump and paint each taking 0–4
   half-millisecond units per frame. Omit the pair consuming all eight units. Alternating
   the ready packages matched `ceil(swaps / remaining units)` in 6,528 combinations.
   6,228 needed multiple frames. This constructed grid gives no frequency estimate.
5. **Live and offline.** Run the [audio cases](../needs/audio-proof.md#5-the-proof-set)
   alone and under that scrub, export and stream load. At 48 kHz and 64 frames, P = 1⅓ ms.
   Two sequential 0.8 ms spans overload one placement at 1.2 P without a late call.
   Two serial placements at 0.8 ms each can instead miss the device cycle with neither
   meter above one. Record device underruns, graph critical path and bridge misses in
   addition to the individual meters. Inject preemption, a CPU stop, a late closed slot,
   stream starvation and offline cancellation separately. Output, onset, tails and trap
   counts must satisfy D120–121 before comparing timing.
6. **Capacity and release.** Run each minimum working set at its measured requirement and
   one byte below. Hold a device fence, an uncertain web generation or a retiring helper.
   Prove the charge survives cancellation and that independent capacity remains usable.
   For native P15, sixteen distinct helpers at 512 MiB each already take 8 GiB. On a
   32 GiB host the default pool has no room left for separate shared backing. Require
   refusal there. Test the full row on a separately qualified host with enough memory
   and reserved execution. Lose the connection while a band is in flight. Admit a new
   authority only after confirmed disposal. No helper or live web worklet is qualified.

## Comparison fixtures

Use [compute §14](../compute.md#comparison-protocol) with a versioned fixture manifest. This
is a proposed test matrix. A missing backend, capacity refusal or uncompiled fixture leaves
that comparison open. Run the small correctness controls first, then only applicable cells.

**Frame inputs.** Start with the [coverage oracle](../compute.md#15-qualification-suite).
Use a transparent black image with (10,0,0,1) impulses at (0,0), (255,255) and (W−1,H−1).
Set the neighbour at (256,255) to black with alpha 0.25. Check alpha 0.625 there and
placement over black and white. For a dense companion use the scalar study's generator
with the same unsigned recurrence as the rounding control, starting from 1012 plus the zero-based
pair index. Advance once per channel in row-major RGBA order. Use the high 12 bits
divided by 1024 minus 0.5 for RGB and the high byte divided by 255 for alpha.
Multiply RGB by alpha, rounding each operation to binary32.
Keep threshold 1, radius one and gain 0.5. Include an independent untimed reference and
a deliberate wrong-alpha control. Record the exact mask, conversion and sink. Keep the
8-bit path separate. Cross-check [EC006](../needs/checks/effectcraft-workflows.md) and
[FC040 and FC064](../needs/checks/filmcraft-workflows.md). This cannot prove expanded bounds.

| Case | Matched runs | What the trace must distinguish |
|---|---|---|
| Coverage at 1920×1080, 3840×2160 and 3841×2161 | Compare a direct host implementation, the same host kernel sequence from a guest plan and a guarded custom kernel. Use the same package in EC and FC. Compare trusted shader with guarded shader separately. | Record the plan once on a miss. Compare complete output after placement and before and after conversion. Test 64² and 256² interiors, bands and full frame where admitted, 1 and 4 workers separately. Force a seam error and a skipped final tile. |
| Residency at those sizes and 7680×4320 | From GPU input, halve R, then G, then B, preserving alpha. Compare all resident with the middle pass on guarded CPU and with all CPU including endpoint transfers. Demand GPU output, then repeat with CPU sink. Pin pass order, separate outputs and disable fusion for this comparison only. | Check values against the same oracle under the recorded profile. For the mixed path expect the two or three logical crossings above. For all CPU to CPU sink expect only the initial readback. Count pitch, validation, waits, actual commands and useful bytes. Repeat with normal fusion and inspect the resulting trace separately. |
| Startup | Pin a minimal pointwise module with a no-op export and a separate 1 MiB compile input. Freeze both byte digests, toolchain, memory declaration and authenticated cache state before collecting either build. | Time compile on four cores per actual source byte, load through authentication and binding, then small instance creation through [engine §6.1](../engine.md#61-creation-and-memory). Batch guarded empty calls separately from time through the first validated tile. |
| Fresh versus retained | Repeat one fixed 256² interior using the same authority with result reuse disabled in the harness. Compare distinct placement authorities and narrowly granted tiles at 4K and 8K. Alternate two documents. | Check new stores, first touch, elapsed and guest CPU, allocator calls, outstanding reservations and post-drain counts. One fresh instance per isolated tile means 135 or 510 creations per frame. At the historical 7.3 µs per instance this would take 0.9855 or 3.723 ms serially, excluding all real initialization and disposal. Measure wall time independently. |
| Scale and cache | Round-robin 30 module identities across 200 pointwise placements. Compare a serial chain and 20 independent chains of ten at 1080p. Alternate R/G/B half-gain by index. Reset identical inputs and cache state between paired builds. Change placement 100 from half to unity, with indices starting at one. | Open inertly with prepared modules. Measure plugin work from the first inert metadata lookup through placeholder display, excluding document parsing. Require no guest calls. Measure first evaluation, repeat unchanged, then edit and reopen. Check suffix invalidation on edit independently from fresh authority on reopen. Allow extra misses from eviction and report them. Account for every output and all dependencies. No cache hit may cross authority without validation. |
| Stop and recover | On eight workers render the dense 4K fixture. Signal cancellation at first dispatch, during a guest turn, while staging, after device submit and before publication, using explicit barriers. Retest with one unrelated eligible render queued. | Measure request to closed delivery, observed stop, last affected worker release, last fence and final refund separately. No worker replacement counts as reclamation. Match teardown to the [stop suite](interrupt-audit.md) and [platform checks](platform-review.md). |
| Native and browser | Exercise [four native bands](../native.md#copy-accounting), snapshot and final assembly, cold helper and warm same-authority exchanges. Compare qualified browser workers on the same CPU, same image and actual bridge. | Include startup, handoff, independent disposal, transferable staging and lost-worker charges. Keep successful scheduled work separate from refusal and recovery. A software adapter is a separate result. |

**Receipt.** Pin app and kit commits, toolchain, flags, package, entry, offer and selected
variant, fixture revision and input digest. Record CPU, core assignment, OS, power mode,
memory headroom, adapter, driver, browser policy, runtime guard configuration, display
rate or audio device, all cache states and every changed factor. Use synthetic fixtures for
detailed traces. Record pair, order, start and terminal event, eligibility, status, work units,
output digest and error against the oracle. Report time from demand through usable presentation
or completed destination separately from host CPU, guest CPU, device duration, queue waits
and teardown. Keep asynchronous work inside its actual lifetime. Report unknown counters
as unavailable. Never turn a dropped frame into a shorter sample. Disable diagnostic capture
for scored runs and keep production counters identical on both sides.

**Decision check.** For an illustrative noise floor of two time units and the default relative
threshold, try (baseline,candidate) pairs (100,109), (100,110), (100,111) and (10,12).
Only (100,111) clears both strict inequalities. Vary each of three batches independently,
then vary correctness and comparable setup. An explicit classification by pair identity
matched the threshold calculation in all 256 combinations. There were 128 correctness failures,
64 incomplete comparisons, 36 split results, 27 without a flag and one confirmed regression.
This checks the rule's boundaries only. It estimates no false alarm rate.
