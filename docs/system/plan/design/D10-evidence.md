# D10 · Performance and evidence standard

**15 December 2026 · Astra's proposal from task A3, recorded by Fable. Not frozen, not independently reviewed.**
Astra read [D04](D04-contract.md) r1 and [D01](D01-source-map.md) at home `2b97b3d2d23e` with all four code heads
verified. Everything here is source reading and arithmetic unless it cites an earlier measurement. **No code ran.
Every threshold is a proposed target, not a result.** Fable accepts the standard as the working proposal; the
independent performance checker ([QUALITY](QUALITY.md#performance-review-packet)) has not yet read it. Back to the
[queue](QUEUE.md).

## 1. What "near native" would have to mean

Keep the hold and reject rules of [BM1](../work/BM1-benchmarks.md). A near-native claim needs **warm
demand-to-consumption median and p95 at or under 1.10 times the equivalent native path, and the actual preview
deadline**. The stricter existing route gates apply as well. A supported custom route may earn a separate,
explicitly slower class.

| Route | Matched native control | Proposed extra acceptance |
|---|---|---|
| Host-kernel graph | Direct optimised fused equivalent with identical footprints, intermediate rounding and final sink | ≤ 1.10× warm median and p95. Planning and validation median ≤ 1 ms. Compare unfused and tiled controls to expose extra passes |
| Validated shader | The same shader computation through the trusted host pipeline on the same device, residency and output | Checked pass median ≤ 1.10× and end to end. Zero readbacks of resident pixels. Meter mixed paths separately |
| Custom Wasm kernel in a runner | The same algorithm compiled as optimised full-vector native, with identical halos and scheduling | Each guarded in-cache SIMD median ≤ 2×. Proposed ≤ 2× warm end-to-end median and p95 for a **separately labelled custom tier**, deadline still binding. Keep 1.30× as the per-case SIMD goal |
| Session and Job | A native panel, query, transaction or checkpointed operation with identical reads, edits and recovery | UI service median ≤ 1.20×, echo within one display frame, correction within two. Job throughput median ≤ 1.10× for equivalent host work. Guest-heavy Jobs are charged to their compute tier |
| Local inference | Trusted direct execution of the identical model, weights, precision, backend, scheduler, crop and candidate count | ≤ 1.10× warm completed-set median. p95 for interactive claims. Cold load, worst tile or token, peak and cancellation measured separately. Adopted bytes are kept for non-deterministic output |

The 10% margin is a proposed product target. The custom ceiling extends the guarded-kernel screen to expose
staging costs and grants no general near-native claim. The [compute contract](../../compute.md) and
[limits](../../limits.md) remain independent vetoes. Preview's 100 ms work and 250 ms elapsed bounds are not a 24,
30 or 60 frames per second deadline. Job defaults are 30 and 60 seconds per unit with a 600 second outer bound. No
per-tile deadline reset. A 60 frames per second target gives the **whole** host about 16.67 ms; plugin time is what
is left after the rest of the measured pipeline.

## 2. Protocol

Freeze host × build × machine × workload × slot × route × intent × sink. Match output quality, alpha, profile,
scale, resolution, input residency, codec, device, workers, optimisation and power. Include 1080p, UHD, odd edges,
dense changes, two placements, five-frame motion, concurrent preview and export, and real recovery. Separate cold
open, compilation, first validated pixel, warm miss, hit, edit, playback and completed export.

Calibrate A against A first and withhold any result inside unresolved noise. Three fresh paired batches,
alternating AB and BA, identical seeded inputs, eight warm-ups then at least 32 measured pairs. Cold runs use 32
fresh pairs without warm-up. Tail claims need 400, 2,000 and 20,000 observations per side per batch for p95, p99
and p99.9. Report paired median ratios and differences, nearest-rank tails kept separate, maxima, drops, queueing,
CPU and GPU peaks, transfers, fences, cancellation and drain. Every qualification batch must pass. Keep failures
and retries. Compare the previous build and the retired binary separately. Retiring an old path needs a primary
improvement above noise and no confirmed secondary regression.

**Two results that would change the design.**

1. A fused graph passes but equivalent validated plans miss because of intermediate transfers. Then
   residency-aware fusion and direct producer-to-consumer leases become prerequisites for that profile.
2. A runner kernel passes in cache but misses deadlines through staging or reset. Then batching and reusable,
   authority-matched worker arenas move into the required runtime contract. If it is still slow, withhold that
   interactive route and qualify offline use or host lowering separately.

## D13b · Signed hardened macOS experiment

A future, separately authorised experiment. Verify the actual signed identities and entitlements, OS,
architecture and exact Wasmtime pin first.

- **Arms.** **N** direct native. **A** in-editor compiled Wasm with the smallest independently audited working
  entitlement. **B** unchanged editor entitlements and a separately signed compiling runner. **C** unchanged editor
  with the interpreter in process. Add the unchanged signed editor attempting compiled execution as a compatibility
  control. Record incompatible arms honestly. The runner still costs packaging and signing work.
- **Workloads.** The same guest bytes across arms: a tiny changing pointwise module, a graph planner, a five-input
  UHD SIMD kernel with 256² interiors and dirty scratch, a 15-read Provider, a checkpointed Job and a cancellation
  loop. Compare per-tile crossings against one bounded worker list per frame with reusable tile buffers. Keep the
  same authority, reset, epoch and output validation.
- **Order.** Verify signed launch and correctness. Run A against A. Then balanced alternating pairs N/A, N/B, N/C,
  A/B and A/C. Separate first runner launch, module compile and load, message passing, copies, useful work,
  presentation, pressure, interruption, recovery and final release. Test cancellation during host service, staging
  and device submission, and runner death while unrelated work continues.
- **Decision rule.** Prefer B if every relevant route passes its own gate and custom warm p95 ≤ 1.05× A. If A
  cannot be approved, qualify B directly against N and disclose the missing relative evidence. If B misses, try
  bounded batching once. Prefer C for qualifying light workloads. Consider A only with owner approval and an
  independent signing audit. Otherwise withhold the affected profiles.

Public evidence read 15 December 2026: [Wasmtime issue 11989](https://github.com/bytecodealliance/wasmtime/issues/11989)
records unresolved entitlement concerns; the [Pulley documentation](https://docs.wasmtime.dev/examples-pulley.html)
gives an order-of-magnitude expectation; Wasmtime's
[ResourceLimiter](https://docs.rs/wasmtime/latest/wasmtime/trait.ResourceLimiter.html) excludes some allocations.
None of these establishes signed-host performance.

## 3. Evidence rule

[AX4](../work/AX4-escape-confirm.md) exposed ambiguous strength credit and refuted the MN112 escape under its
actual scope. [CV32](../work/CV32-gates-confirm.md) and [CV33](../work/CV33-gates-confirm.md) agree on the measured
fine-key weakness and reject round 19. They differ on whether a cold pixel residual excuses a warm identity
collision. **Astra sides with CV32 on identity.** Fable agrees: an approximate pixel match cannot stand in for an
exact identity.

Put domains, precision, residuals and claimed products on the hashed candidate. Require exact stored values, cache
dependencies, history and discrete identity independently of approximate pixels. Exercise within-cell edits, Undo,
Redo and multi-step commands through first delivery, each isolated cache tier, cold and warm, and reopen. Require
independent full-plane references, edge impulses, pinned conversions and observed operands through actual
consumption. Keep X69 to X71, legal unconditioned draws, generator words per attempt including rejected draws,
rounding and independent replay. Finite sampling establishes the stated coverage and detection probabilities only.
Universal identity claims need structural evidence. No paper pass upgrades delivery.

## 4. What earlier measurements support

| Source | What it measured | What it supports |
|---|---|---|
| [W09](../work/W09-runtime.md) | Glow at 1.212× native, staging 24.116% of kernel time, dirty fresh instances missing badly | Testing guarded compiled Wasm, pooling and fusion |
| [M2](../work/M2-runtime.md) | PNG decode at 1.393× and 2.142×, batched reads 1.228× faster | Keeping Wasm decode eligible and read batching optional in process |
| BM1 | Hand-fused 1.094×, tiled 1.707×, staged Wasm 2.544× | The fusion and staging concerns above |

These are isolated Linux results. They justify experiments. They earn no editor, runner, GPU, inference or
near-native delivery claim.

## 5. Open after this page

- A3-O3: one custom-kernel comparison cannot settle runtime placement. Withdrawn by signed D13b results.
- D13f (commissioned by Astra, task C2): can a non-separable, motion-dependent five-frame filter fit the cumulative
  device budget at UHD? See [D04 section 3](D04-contract.md#3-memory-with-numbers).
- The independent performance and QA checker must recompute byte counts, copies, synchronisation and tail
  assumptions on this page and on the C2 chapter before either is called reviewed.
