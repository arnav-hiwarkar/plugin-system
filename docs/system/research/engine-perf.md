# Execution engine for speed

Design input for the shared Craft kit · 12 December 2026 · Research and local measurement, nothing landed

**Historical study.** The [independent recheck](performance-review.md) corrects the scope of
the copy, tiling, startup and output comparisons. D115–117 supersede the unguarded lane,
disk mapping and pool design. Use [compute §14](../compute.md#14-performance-contract)
for current comparisons. This report preserves the original experiment and proposals
for context.

These are proposed decisions for the lead designer. Every measured number below was collected today on one
laptop (section 2 gives the method). Every other number is cited or marked **unverified**. Local citations
are relative to the workspace root (the folder that holds `plugins-home/`). `K/` means
`plugins-craft-extensions` at `archive/pre-redesign-20261212`. `WT/` means the Wasmtime 51.0.0 crate source
in the cargo registry (`~/.cargo/registry/src/*/wasmtime-51.0.0/`), the version the kit already pins
(`K/crates/plugin-host/Cargo.toml:42`).

## Decisions in one screen

| # | Question | Decision |
|---|---|---|
| 0 | Was 8.3× fair? | No. Reproduced at 9.9×, then explained: `f32::max` becomes compare-and-select in Wasm, Cranelift lowers float select to a branch, random pixels mispredict. The same glow with SIMD ops runs at 1.04× (no checks) or 1.28× (epoch). |
| 1 | Engine config | Cranelift `Speed`, SIMD128 on, relaxed SIMD off, no threads, no memory64, no multi-memory, no async, no fuel, 4 GiB reservation with `memory_may_move(false)`, on-demand allocator, AOT cache by digest. Two engines: **fast** (no interruption checks) for pixel tiles and offline audio, **guarded** (epoch) for everything else. No Winch. |
| 2 | Measured | 1080p box blur 0.99 to 1.03×, glow 0.96 to 1.07×, gain 0.96 to 1.01×, LUT curves 0.76×, biquad at 64 frames 1.09× (fast) and 1.28× (guarded), `powf` loop 8.9×. Host to guest call 30 ns. Guest to host call 3.7 ns. |
| 3 | Zero copy | Lend, do not alias. The host places spans in guest memory once and neighbours write and read them in place. 0 copies at GPU and host-kernel edges, 1 on a Wasm to Wasm or cache edge. Page aliasing measured at half the cost of copying, with isolation problems, so it is rejected. |
| 4 | Calling convention | Core Wasm module, five exports, no imports on hot lanes. Fixed little-endian structs on hot paths, JSON only on cold control paths. WIT is the reference for naming, not the transport. |
| 5 | GPU | Plugin WGSL in host-owned passes, validated by naga, tiled adaptively, with a per-invocation loop budget. No device handle for guests. GPU-only nodes are allowed and export uses the same path as preview. |
| 6 | Web | The browser's own engine through thin JS glue in a Worker (AudioWorklet for audio). wasmi is 9 to 30× slower than native here, so it stays only as the pinned replay engine. |
| 7 | Real-time audio | Wasm runs inside the audio callback on the guarded engine. 0 host allocations per call measured. Host sets flush-to-zero. Native helpers use a shared-memory ring with a timed wait. |
| 8 | Scheduling | One pool of instances per module, 256² tiles, kit-owned worker threads, cancel between calls, stop a stuck call by protecting its memory (trap in 60 µs, measured). Instantiation is 8 µs, so no pooling allocator. |
| 9 | Determinism | Wasm CPU output is bit-exact across machines for the same plugin digest. GPU output is tolerance-bounded. The render path is a project setting, never a silent fallback. |
| 10 | Native | Needed for ML runtimes, proprietary codec SDKs, existing C++ products, working sets over 4 GiB and foreign plugin bridges. Transport is sealed shared memory first, shared GPU textures later. |

## 0. Was the 8.3× number a fair measure of Wasmtime?

**No. It was an honest measurement of one binary, and that binary hit a code generation hole.**

What the earlier benchmark did (`plugins-home/docs/redesign/pair/cost.md:31`,
`plugins-home/docs/redesign/pair/benchmark/REPRODUCE.md`): scalar kernel with
`-C no-vectorize-loops -C no-vectorize-slp` on both sides, Wasmtime SIMD disabled, fuel on, Wasmtime built
in the dev profile. It reported native 1.147 ms, Wasm 9.533 ms, ratio 8.32 (`cost.md:5-9`).

I rebuilt the same kernel (`plugins-home/docs/redesign/pair/benchmark/kernel.rs:33-49`) with the same flags
against a release build of Wasmtime 51.0.0 and changed one thing at a time. 256×256 RGBA32F tile, 301
paired repetitions, medians, one pinned core.

| Variant | Native ms | Wasm ms | Ratio |
|---|---:|---:|---:|
| Original kernel, original flags, fuel on, engine SIMD off | 0.917 | 9.10 | 9.9 |
| Same, fuel off | 0.917 | 9.17 | 10.0 |
| Same, engine SIMD on, epoch on | 0.917 | 9.15 | 10.0 |
| Same module, input all below threshold (branch always the same way) | 0.916 | 2.95 | 3.2 |
| Same module, smooth input (sine pattern) | 0.917 | 2.68 | 2.9 |
| `if d > 0. { d } else { 0. }` in place of `.max(0.)`, random input | 0.926 | 7.33 | 7.9 |
| Kernel rewritten with 4-lane SIMD ops (`f32x4_pmax`), no interruption checks | 0.336 | 0.350 | 1.04 |
| Same SIMD kernel, epoch checks on | 0.336 | 0.429 | 1.28 |
| Same SIMD kernel, fuel on | 0.336 | 0.430 | 1.28 |

Findings:

1. **Fuel and the engine SIMD switch were not the cause.** Fuel on or off moves this kernel by 1%.
2. **The cause is `f32::max`.** Rust's `f32::max` ignores NaN, Wasm's `f32.max` propagates it, so LLVM emits
   `f32.gt`, `f32.ne` and two `select` per tap. The loop body in the printed module has 17 `select`, 9
   `f32.ne`, 8 `f32.gt` and no `f32.max` (`/tmp/claude-1000/craft-engine-perf/bench/out/g_old.wat`, function
   `glow_tile`). Cranelift turns a float `select` into a conditional jump. The benchmark's input was
   uniform noise around the threshold, so the jump mispredicts about half the time. With predictable input
   the same module drops from 10× to 3×. Native code uses `maxss`, which has no branch.
3. **The remaining 3× on predictable input is scalar overhead**: the select sequence and Rust's slice bounds
   checks inside a 27-tap loop, with vectorisation forbidden on both sides.
4. **With SIMD ops the gap closes.** The SIMD kernel is 2.7 times faster than the old native baseline while
   running in the sandbox.
5. **Auto-vectorisation is not a plan.** Compiling the original scalar source with `+simd128` made it
   slower in Wasm (11.3 ms, 12× the old native). Compiling the native side with `-C target-cpu=native` made
   native 4.6 times slower (4.2 ms), because LLVM chose AVX2 gathers. Both sides need explicit vector types.

Consequences for the SDK:

- Ship a pixel vector type (`craft::simd::F32x4`, a thin wrapper over `core::arch::wasm32`) and make it the
  default way to touch pixels. `min`, `max` and `clamp` on it map to `f32x4_pmin` and `f32x4_pmax`.
- Ship scalar `craft::math::{min, max, clamp}` that avoid the select pattern, plus the fast math in
  section 2 (`powf` was 8.9×).
- `craft-ext bench` runs each kernel against a reference native build of the same source and prints the
  ratio. A ratio over 1.5 is reported as an author problem with the likely cause.
- Report the scalar-select lowering to Cranelift as an optimisation request. A `select(fcmp(gt, a, b), a, b)`
  to `maxss` rule would remove the hole for every plugin. **Unverified** whether newer Cranelift already
  has it.

What would change my mind: a second realistic kernel family (not min/max, not libm) that stays above 1.5×
with SIMD ops and no interruption checks. I did not find one in the nine kernels measured.

## 2. Measurements

Answering question 2 before question 1, because the configuration rests on these numbers.

**Method.** Machine: Intel i5-8350U, 4 cores, 8 threads, AVX2, 7 GiB RAM, Linux 7.3.6, shared with other
work. rustc 1.99.1. Wasmtime 51.0.0, release build, features `runtime, cranelift, winch, std,
pooling-allocator, threads, async`. One kernel source file is compiled five ways: Wasm with and without
`+simd128`, native `-C opt-level=3` for baseline x86-64 (what a shipped Rust app is), native with
`-C target-cpu=native`, and the old no-vectorise flags. Native kernels are loaded with `dlopen` so every
backend is called through the same six-argument C signature. Buffers are allocated by the kernel library
itself (inside linear memory for Wasm), so no copy is timed unless stated. Each case: two warm-up calls,
then 9 to 301 repetitions with the backends interleaved in rotating order, `taskset -c 2`. I report the
median, and the median of per-repetition ratios against the first backend. Outputs are compared by FNV-64
hash. Correction from pass 16 — both `powf` and the scalar fallback in the SIMD gather
case differ. The harness hashes the final output. See the [rounding control](performance-review.md#a-faster-answer-can-be-different).
Source and raw tables: `/tmp/claude-1000/craft-engine-perf/bench/{guest.rs,src/main.rs,out/*.tsv}`.
Rerun: `cargo build --release -j 4`, then `taskset -c 2 target/release/engine-perf <group>` with group
`old, main, cfg, final, lat, cold, copy, par, tiles, alloc, denorm`. Limits: one x86-64 laptop, no
aarch64, no Windows, no macOS, no real app, shared machine (one outlier was discarded by rerun and is
noted). Treat ratios as good to about ±5%.

### 2.1 Full-frame kernels, 1920×1080 RGBA32F

`fast` and `guarded` are the two shipping configurations from section 1. `scalar` is the same source built
without `+simd128`, run on `fast`.

| Kernel | Native baseline ms | Native `target-cpu=native` | Wasm `fast` | Wasm `guarded` | Wasm scalar on `fast` |
|---|---:|---:|---:|---:|---:|
| Box blur r8, plain loops (auto-vectorised) | 14.40 | 14.47 (1.00×) | 14.74 (1.03×) | 18.55 (1.30×) | 22.45 (1.56×) |
| Box blur r8, SIMD ops | 14.48 | 14.44 (1.00×) | 14.41 (0.99×) | 16.10 (1.11×) | 22.44 (1.55×) |
| Glow r8 (bright, blur, blur, add), SIMD ops | 29.40 | 28.39 (0.96×) | 28.41 (0.96×) | 30.02 (1.02×) | 68.49 (2.34×) |
| Gain and lift | 7.43 | 7.13 (0.96×) | 7.12 (0.96×) | 7.22 (0.98×) | 7.12 (0.96×) |
| Curves, 4,096-entry LUT with lerp (scalar) | 42.93 | 41.89 (0.98×) | 32.71 (0.76×) | 36.87 (0.86×) | 32.72 (0.76×) |
| sRGB encode with `powf`, 512×512 | 6.51 | 6.50 (1.00×) | 56.68 (8.70×) | 57.79 (8.86×) | 56.72 (8.72×) |

An earlier run of the same cases gave blur 1.01× and glow 1.07× for the no-checks build, so read "0.96" as
"equal within noise", not as "faster than native".

Reading it:

- **SIMD kernels are at native speed** when the loop is limited by memory traffic (a 1080p float frame is
  33 MB, far over the cache).
- **A build without `+simd128` costs 1.6 to 2.3×** on blur and glow (2.2 to 3.0× with epoch checks on). The old kit's `craft-ext build` did not pass
  the flag (`plugins-home/docs/reference/designs/D-PERF.md:49-53`). The new `craft-ext build` must, and
  `craft-ext check` must refuse a pixel or audio entry whose module has no SIMD operators.
- **LUT curves are faster in Wasm than native.** Cranelift compiles for the CPU it runs on, the shipped app
  is compiled for baseline x86-64. Not a general result.
- **`powf` is 8.9×.** A Wasm guest carries its own math library (Rust's port of musl libm), the native
  build calls glibc. The output also differs in the last bits. The fix is SDK math: polynomial `pow`, `exp`,
  `log`, `sin` on `F32x4` with stated error bounds, the way every shader language does it.

### 2.2 In-cache tiles, 256×256 RGBA32F, 32 repetitions or one gather

This experiment isolates reuse of a small working set. The
working set fits the cache, so compute overhead is no longer hidden behind memory traffic.

| Kernel | Native ms | No checks | Epoch | Fuel |
|---|---:|---:|---:|---:|
| Gain, SIMD, one pixel per iteration | 1.55 | 1.65 (1.07×) | 2.86 (1.85×) | 2.54 (1.64×) |
| Gain, SIMD, eight pixels per iteration | 1.54 | 1.58 (1.03×) | 2.08 (1.35×) | 2.07 (1.34×) |
| Box blur r8, SIMD, two passes | 7.5 to 8.4 | 8.7 to 9.6 (1.14×) | 12.9 to 13.7 (1.6 to 1.7×) | 12.1 (1.5×) |
| Glow r8, SIMD, four passes | 12.4 | 12.3 to 13.1 (1.0 to 1.05×) | 17.9 to 20.3 (1.4 to 1.6×) | 18.0 (1.45×) |
| 9-tap gather glow, SIMD, one tile | 0.336 | 0.350 (1.04×) | 0.429 (1.28×) | 0.430 (1.28×) |
| LUT curves, scalar | 29.5 to 30.1 | 23.2 (0.78×) | 25.2 (0.85×) | 25.5 (0.86×) |

- **Interruption checks are the dominant overhead.** Epoch interruption inserts a load, a compare and a
  branch at every loop header (`wasmtime-internal-cranelift-51.0.0/src/func_environ.rs:908-961`). On a
  five-instruction SIMD loop that is +85%. Unrolling by eight in the guest only brings it to +35%. Fuel
  costs the same here, which contradicts the usual guidance that epochs are much cheaper
  (`WT/src/config.rs:776-782`). The guidance is about scalar server code. Tight vector loops are different.
- **Repeated tile microbenchmark.** Glow over 32 calls on one tile took 12.4 ms native against 27.8 ms as
  four full-frame passes. Two threads gave 7.9 ms native and 8.25 ms Wasm. Full-frame bands on two or four
  threads gave no speed-up at all (27.8, 27.8, 28.4 ms), because one thread already saturates this
  machine's memory bus.

### 2.3 Audio: stereo biquad, per-sample, f32

| Block (frames) | Native ns | Fast (no checks) | Guarded (epoch) | wasmi 2.0.6 |
|---:|---:|---:|---:|---:|
| 32 | 236 | 283 (1.20×) | 337 (1.43×) | |
| 64 | 523 | 572 (1.09×) | 669 (1.28×) | 5,347 (10.2×) |
| 128 | 1,098 | 1,146 (1.04×) | 1,340 (1.22×) | |
| 512 | 4,557 | 4,605 (1.01×) | 5,333 (1.17×) | |

- One host to guest call through `TypedFunc::call` costs **30 ns** (native indirect call 2.8 ns). At 64
  frames that is 5% of one biquad and under 0.003% of the 1.333 ms quantum at 48 kHz.
- One guest to host import call costs **3.7 ns** on fast and 4.8 ns on guarded.
- **Zero host heap allocations** in 100,000 warm calls, on every configuration (counting allocator,
  `engine-perf alloc`).
- Tail latency over 2,000,000 timed calls at 64 frames, timer included: native p50 562 ns, p99.9 921 ns,
  max 64 µs. Wasm without checks p50 589 ns, p99.9 997 ns, max 46 µs. The machine was
  not running a real-time kernel or priority. With an epoch callback firing every 2 ms from a ticker on the
  same core, p99.9 rose to 3.3 µs and the max to 0.5 ms. The run cannot isolate the effect of the
  callback. Measure the required live monitor and ticker placement together.
- **Denormals.** With the filter state held subnormal, a block costs 100 ns more (+19%) on native and Wasm
  alike. Setting flush-to-zero and denormals-are-zero in MXCSR on the calling thread removes the penalty
  inside the Wasm code too (570 ns back from 671 ns). Cranelift's SSE code obeys the host's MXCSR.

### 2.4 Configuration sweep, 1080p, ratio to baseline native

| Config change (alone) | Blur SIMD | Gain | LUT curves | Biquad 64 | Call ns |
|---|---:|---:|---:|---:|---:|
| `Config::new()` | 1.01 | 1.01 | 0.77 | 1.09 | 30.1 |
| `epoch_interruption(true)` | 1.13 | 1.04 | 0.86 | 1.28 | 30.6 |
| `consume_fuel(true)` | 1.12 | 1.01 | 0.84 | 1.30 | 35.2 |
| `memory_may_move(false)` | 1.01 | 1.00 | 0.76 | 1.09 | 30.2 |
| Heap Spectre mitigation off | 1.00 | 1.01 | 0.76 | 1.09 | 29.9 |
| No reservation, no guard (explicit bounds checks) | 1.09 | 1.01 | 1.10 | 1.11 | 29.6 |
| `signals_based_traps(false)` | 1.17 | 1.04 | 0.94 | 1.10 | 30.2 |
| `cranelift_opt_level(None)` | 1.06 | 1.01 | 1.03 | 1.10 | 29.9 |
| `cranelift_nan_canonicalization(true)` | 1.15 | 1.11 | 1.38 | **3.47** | 31.0 |
| `compiler_inlining(Yes)` | 1.00 | 1.01 | 0.77 | 1.10 | 30.7 |
| `strategy(Winch)` | 1.44 | 1.56 | 1.88 | 1.67 | 30.0 |

### 2.5 Cold start, copies, interpreter

| Measurement | Result |
|---|---|
| Compile a real 539 KB plugin module (492 KB of code, an archived EffectCraft glow fixture), Cranelift `Speed`, one thread | 675 ms |
| Same, Cranelift opt level none / inlining on / Winch | 470 ms / 1,718 ms / 105 ms |
| Compiled artifact size, Cranelift / Winch | 1.63 MB / 2.39 MB |
| Load the artifact: `Module::deserialize` from bytes / `Module::deserialize_file` (mmap) | 0.96 ms / 0.14 ms |
| Second fixture, 422 KB: compile / `deserialize_file` | 515 ms / 0.12 ms |
| New store, instantiate, first call (small module): on demand / `InstancePre` / pooling allocator | 7.8 µs / 7.3 µs / 1.7 µs |
| Copy one 4K RGBA32F frame (126.56 MiB) host to guest / guest to host | 18.7 ms / 19.2 ms (6.5 GiB/s) |
| Gain kernel over that frame in the guest | 27.8 ms |
| Alias input and output frames into guest memory with `mmap(MAP_FIXED\|MAP_POPULATE)` / restore | 11.9 ms / 7.0 ms |
| Alias without populate: map / kernel with page faults | 0.009 ms / 67.8 ms |
| wasmi 2.0.6 with `simd`, native host: blur / glow / gain / curves at 1080p | 170 / 258 / 167 to 201 / 434 to 452 ms |
| wasmi against native: blur / glow / gain / curves / biquad 64 | 12× / 9.3× / 24 to 29× / 10× / 10× |

## 1. Wasmtime configuration

### 1.1 Two engines, one module format

| | `fast` engine | `guarded` engine |
|---|---|---|
| Interruption | none in generated code | epoch |
| Used for | pixel tiles and bands, offline audio bounce, analysis reductions | real-time audio callback, panels, observers, document and text work, planning, background jobs, `craft-ext test` |
| Runaway guest | watchdog removes access to the instance's memory, the next load or store traps (measured 60 µs, section 8.3). A loop that never touches memory is abandoned at idle priority. The plugin is disabled either way. | trap at the deadline, instance dropped |
| Cancel | between calls only | inside a call, within one tick |
| Measured overhead on SIMD kernels | 1.0 to 1.15× | 1.3 to 1.9× in cache, 1.0 to 1.15× memory-bound |

Why two: the owner's goal is near-native pixels, and section 2.2 shows the only way to get there on
Wasmtime 51 is to leave the checks out. The checks buy two things, prompt cancel and a clean kill. Pixel
work can give both up cheaply, because the host already bounds each call to one tile (a few milliseconds)
and cancels between tiles. Control-plane code cannot, because it loops over documents of unknown size and
speed does not matter there. Real-time audio stays guarded because a stuck device callback cannot be
abandoned (section 7).

A user-visible switch, "Run this plugin in guarded mode", moves a plugin's pixel work to the guarded engine.
It is the remedy offered after a plugin is disabled for overrunning. `craft-ext test` always uses guarded,
so non-termination is caught at author time.

What would change my mind: (a) Wasmtime gains a cheaper built-in poll, for example a single load from a
page the host unmaps to interrupt (the safepoint technique JavaScript engines use). Then one engine is
enough. **Unverified** whether this is planned. (b) The memory-protect interrupt in section 8.3 fails on
Windows or macOS. I proved it on Linux x86-64 only. Then that platform runs guarded only and the contract
in section 11 states the larger number for it.

### 1.2 The `Config`

Build Wasmtime with `default-features = false, features = ["runtime", "cranelift", "std",
"parallel-compilation"]`, as the old kit did (`K/crates/plugin-host/Cargo.toml:42`). Leaving out
`component-model`, `gc`, `threads`, `async`, `winch`, `pooling-allocator`, `cache`, `wat`, `profiling` and
`coredump` removes those code paths from the trusted base, so they cannot be switched on by mistake.

```rust
pub enum Lane {
    Fast,
    Guarded,
}

pub fn engine_config(lane: Lane) -> Config {
    let mut c = Config::new();
    c.strategy(Strategy::Cranelift);
    c.cranelift_opt_level(OptLevel::Speed);
    c.cranelift_nan_canonicalization(false);
    c.compiler_inlining(Inlining::No);
    c.parallel_compilation(true);
    c.consume_fuel(false);
    c.epoch_interruption(matches!(lane, Lane::Guarded));
    c.wasm_simd(true);
    c.wasm_relaxed_simd(false);
    c.wasm_bulk_memory(true);
    c.wasm_multi_value(true);
    c.wasm_tail_call(false);
    c.wasm_memory64(false);
    c.wasm_multi_memory(false);
    c.wasm_gc(false);
    c.wasm_custom_page_sizes(false);
    c.wasm_wide_arithmetic(false);
    c.concurrency_support(false);
    c.memory_reservation(4 << 30);
    c.memory_may_move(false);
    c.memory_init_cow(true);
    c.signals_based_traps(true);
    c.max_wasm_stack(256 << 10);
    c.wasm_backtrace(false);
    c.generate_address_map(false);
    c.debug_info(false);
    c.allocation_strategy(InstanceAllocationStrategy::OnDemand);
    c
}
```

This exact function (minus `parallel_compilation`, which my harness build lacked) compiled against
Wasmtime 51.0.0 and produced the `fast` and `guarded` columns in section 2.1. With the `threads` feature
compiled out, `wasm_threads` and `shared_memory` do not exist and are off.

### 1.3 Each setting, with the evidence

| Setting | Choice | Evidence | Would change it |
|---|---|---|---|
| Cranelift opt level | `Speed` (the default, `WT/src/config.rs:1613`) | `None` costs 0 to 6% at run time and saves 30% of compile time (675 to 470 ms). Compile time is paid once per plugin version, so keep `Speed`. | Nothing likely. |
| Inlining | off (default, `WT/src/config.rs:2461`) | No gain on five kernels, compile time ×2.5, artifact ×1.9. Rust guests are already inlined by LLVM. | A non-LLVM guest language with many small functions. |
| SIMD128 | on, and required for pixel and audio entries | 1.6 to 2.3× on blur and glow (section 2.1). In Wasm 2.0 and every browser ([features table](https://webassembly.org/features/)). | — |
| Relaxed SIMD | **off** in the portable profile | It lets results differ between x86-64 and aarch64 (`WT/src/config.rs:1158-1170`). `relaxed_simd_deterministic(true)` fixes that in Wasmtime only, a browser cannot be told to. It is in Wasm 3.0 ([announcement](https://webassembly.org/news/2025-09-17-wasm-3.0/)), per-browser status **unverified**. Not measured here. | A kernel that gains over 10% from relaxed fused multiply-add, then admit it as an optional module variant on desktop with the deterministic flag. |
| Threads, shared memory | off, not compiled in | Tier 2 in Wasmtime, no security fixes for old releases and no CVEs issued (`WT/src/config.rs:3476-3487`). Browsers need cross-origin isolation for shared memory ([web.dev](https://web.dev/articles/coop-coep)). wasmi has none. Rust needs a nightly `build-std` for the atomics target. The host parallelises instead (section 8). | Nothing. A workload that needs shared mutable state across cores goes native (section 10). |
| memory64 | off | 4 GiB holds eight 8K RGBA32F frames (506 MiB each). 64-bit memories cannot use guard pages to skip bounds checks, and SpiderMonkey measured 10 to over 100% slowdown ([Is Memory64 actually worth using?](https://spidermonkey.dev/blog/2025/01/15/is-memory64-actually-worth-using.html)). My explicit-bounds run shows the same direction (curves 0.77 to 1.10). | A plugin class with a real need over 4 GiB. That class is native today. |
| Multi-memory | off | Rust cannot address a second memory: `memory_size` and `memory_grow` assert `MEM == 0` (rust `library/stdarch/crates/core_arch/src/wasm32/memory.rs:31,57`). Only `memory.copy` could reach it, which is a copy. | Rust and C gaining multi-memory pointers. |
| Tail calls | off | No speed value for kernels. Smaller validated surface. | A guest language that needs them (Scheme, OCaml). |
| Component model, GC, exceptions | not compiled in | Section 4. | Section 4. |
| Fuel | off everywhere in the kit | Same cost as epoch on these kernels and no added value for cancel. The deterministic replay profile in ADR 0002 uses wasmi (`plugins-home/docs/decisions/0002-portable-plugin-kit.md:216`). | Replay moving to Wasmtime. |
| Epoch | on for `guarded` only | Section 2.2. | Section 1.1. |
| Memory reservation | 4 GiB plus default guard, `memory_may_move(false)` | Guard pages remove bounds checks (`WT/src/config.rs:1990-1996`). A fixed base lets the host keep spans valid across `memory.grow` and lets Cranelift hoist the base pointer (`WT/src/config.rs:2024-2026`). Address space is not memory: 400 live instances reserve 1.6 TiB of the 128 TiB user space and commit only what they touch. | 32-bit hosts or iOS, where reservation is impossible. Then bounds checks cost up to 43% on memory-indexed code. |
| Signals-based traps | on (default) | Off costs 16% on blur. On macOS Wasmtime uses Mach exception ports by default (`macos_use_mach_ports`), which must be tested against each app's crash reporter. **Unverified** in the apps. | A crash reporter conflict that cannot be resolved. |
| Spectre heap mitigation | on (default) | Off gave no measurable gain. | — |
| NaN canonicalisation | off | 3.5× on the biquad, 1.4× on curves. Section 9 handles NaN at the boundary instead. | — |
| Allocator | on demand, no pooling allocator | Instantiate plus first call is 7.8 µs. Pooling saves 6 µs and costs a fixed up-front reservation and fixed per-slot limits. | Instantiation over 100 µs on Windows, where copy-on-write memory init does not exist (`WT/src/config.rs:2347`). **Unverified** on Windows. |
| Copy-on-write init | on (default) | Linux uses memfd images for any module. Other Unix needs `Module::deserialize_file` (`WT/src/config.rs:2335-2346`). Another reason to always load from the on-disk artifact. | — |
| `InstancePre` | yes, one per module per engine | 7.3 against 7.8 µs. Small, but it also moves import resolution errors to load time. | — |
| Winch | no | 1.4 to 1.9× slower code. On x86-64 it needs AVX for SIMD (`WT/src/config.rs:1139`) and cannot do epoch interruption (`WT/src/config.rs:791`). Its 6× faster compile (105 against 675 ms) is paid once per plugin version, in the background, and the artifact is cached. A second compiler is a second sandbox to trust. | A plugin class with multi-megabyte modules that must run within a second of first install. Then use Winch for the first session only. |
| Stack | `max_wasm_stack` 256 KiB (default 512 KiB, `WT/src/config.rs:862`) | The limit is engine-wide and the host thread must have that much real stack left or the process aborts (`WT/src/config.rs:840-851`). Audio callback threads have small stacks on some systems (**unverified** sizes). Rust guests keep large arrays on their own shadow stack in linear memory, so 256 KiB of native stack is thousands of frames. | A recursive-descent plugin (parser, solver) that overflows. Give the guarded engine 1 MiB on kit-owned threads. |
| Async | none | `Config::async_support` is deprecated and has no effect in 51 (`WT/src/config.rs:425-429`). The kit never calls `call_async`, so no fibre stacks and no per-call stack switch. `concurrency_support(false)` skips the store's component-model async state (`WT/src/config.rs:3490-3531`). Guest "async" is the turn protocol in `plugins-home/docs/redesign/SDK.md:105-112`: the guest returns a request and is called again. | Nothing. Turn-based is also the only shape that works in a browser Worker. |
| Backtraces, address map, debug info | off in release, on in `craft-ext dev` | Smaller artifacts and no backtrace capture on trap. | — |

### 1.4 Compiled-code cache

- Key: SHA-256 of the Wasm bytes, the lane, and `Engine::precompile_compatibility_hash()` (Wasmtime version,
  target, CPU features, settings). Cranelift compiles for the features of the CPU it runs on, so the hash
  must be part of the key.
- Create: `Engine::precompile_module` on a background compile lane when a plugin is enabled, never on first
  render. With `parallel-compilation` a 0.5 MB module should take about 0.2 s on four cores
  (**unverified**, single-thread measurement was 0.68 s).
- Load: open the file, hash it, compare with the hash recorded in the install record, then
  `Module::deserialize_open_file` on the same handle (`WT/src/runtime/module.rs:503`). 0.14 ms plus the
  hash. Deserialising is `unsafe` because a forged artifact is native code
  ([pre-compiling docs](https://docs.wasmtime.dev/examples-pre-compiling-wasm.html)). The hash check is what
  ties the artifact to the approved digest. Only the trusted host writes the cache
  (`plugins-home/docs/decisions/0002-portable-plugin-kit.md:214`). A package never ships compiled code
  (`plugins-home/docs/redesign/SDK.md:48`).
- A stale or missing artifact falls back to compiling. Compile both lanes only when a module has entries on
  both.

### 1.5 Expected overhead against native

| Workload | Fast lane | Guarded lane | Condition |
|---|---:|---:|---|
| (a) Per-pixel scalar loop | 0.8 to 1.2× | 0.85 to 1.45× | Loops that native also runs as scalar (LUT, recursive filters), with SDK `min`/`max`/`clamp` and SDK math. Where native auto-vectorises and the guest has no SIMD: 1.6 to 2.3×. With `f32::max` on noisy data: 3 to 10×. With `powf` and friends from libm: 9×. |
| (b) SIMD kernel | 1.0 to 1.15× | 1.3 to 1.9× in cache, 1.0 to 1.15× memory-bound | Built with `+simd128`, explicit vector ops. |
| (c) Call-heavy plugin | 30 ns per host to guest call, 3.7 ns per guest to host call | 31 ns and 4.8 ns | 1,000,000 host calls per frame cost 3.7 ms. The ABI must stay chunky: under 100 crossings per tile or block. |

## 3. Zero-copy data movement

**Recommendation: lend, do not alias.** Pixel and sample buffers that a guest reads or writes live inside
that guest's own linear memory. The host reserves them once per instance through the guest's allocator.
The stage before the guest writes its result straight into the guest's input span. The stage after reads
the guest's output span in place. Nothing is mapped, shared or remapped.

### 3.1 ABI shape

```c
uint32_t craft_reserve(uint32_t bytes, uint32_t align);
void     craft_release(uint32_t ptr, uint32_t bytes, uint32_t align);

struct craft_plane {
    uint32_t ptr;
    uint32_t row_bytes;
    uint32_t width;
    uint32_t height;
    int32_t  origin_x;
    int32_t  origin_y;
    uint16_t format;
    uint16_t flags;
};
```

- `craft_reserve` is the SDK.md export (`plugins-home/docs/redesign/SDK.md:116`) with an alignment argument
  added. The host asks for 64-byte alignment for planes, and 65,536-byte alignment for planes over 1 MiB so
  a plane starts on a Wasm page.
- A reservation lives as long as the instance sits in the pool. Its **contents** are defined only during
  one call. The guest may not keep pointers into an input plane after the call returns, and the host never
  reads an output plane after the next call starts.
- On the host side a plane is a borrow: `FrameSink<'call>` (write access to a guest input plane) and
  `FrameView<'call>` (read access to a guest output plane). Both borrow the `Store`, so the compiler stops
  host code from holding one across a guest call. With `memory_may_move(false)` the base address cannot
  change under them.
- `flags` carries `IN_PLACE`: a point-wise effect may be handed the same plane as input and output. That
  saves memory, not a copy.
- The host does **not** clear the output plane. The old kit did (`K/crates/plugin-host/src/runtime/wasm.rs:274`).
  A stale plane holds only that plugin's own earlier output, so nothing leaks between plugins. The rule is
  "the guest writes every output pixel". `craft-ext test` fills the plane with a signalling pattern first
  and fails the plugin if any of it survives.

### 3.2 Copies per 4K RGBA32F frame

One 4K RGBA32F frame is 3,840 × 2,160 × 16 = 132,710,400 bytes (126.56 MiB). One copy of it took 18.7 to
19.2 ms on this machine (section 2.5). "Copies" below means copies **added by the sandbox**, beyond what
an in-process native plugin would need.

| Edge around a Wasm node | Old kit | Proposed | Why |
|---|---:|---:|---|
| Host kernel or decoder writes the input | 1 | 0 | The producer writes into the `FrameSink`. |
| GPU readback is the input | 1 | 0 | The mapped staging buffer is copied once, into guest memory. That copy is the readback itself. |
| Input is a long-lived app image or cache entry | 1 | 1 | The bytes must enter the guest's memory. |
| Output goes to a GPU upload | 1 | 0 | `Queue::write_texture` reads the guest plane directly. |
| Output goes to a host kernel, encoder or blend | 1 | 0 | The consumer reads the `FrameView` during the lease. |
| Output must outlive the instance (cache, app image) | 1 | 1 | The keeper needs its own bytes. |
| Output feeds a different Wasm module | 2 | 1 | One copy from memory A to memory B, no host staging buffer. |
| Clear of the output before the call | 1 clear | 0 | Section 3.1. |

The table assumes direct CPU access at the GPU boundary. See [engine §8.7](../engine.md#87-copy-counts)
for the staged route. The earlier kit also cleared the output. The two CPU copy medians
alone sum to 37.9 ms here. The measurement excluded the clear, GPU transport and the
rest of the API 3 pipeline. The gain kernel separately took 27.8 ms.

With tile scheduling the same counts apply per tile. A 256 × 256 RGBA32F tile is 1 MiB, so a tile copy
stays in the L3 cache instead of crossing the memory bus (rate **not measured** separately).

### 3.3 What I rejected, with numbers

| Option | Result | Verdict |
|---|---|---|
| Alias host pages into guest memory (`memfd` plus `mmap(MAP_FIXED)` over the linear memory) | In and out frames: 11.9 ms to map with `MAP_POPULATE`, 7.0 ms to restore, total 19 ms against 38 ms for two copies. Without populate the map is 9 µs but the kernel then spends 40 ms extra in page faults. Output hash equal to the copy path. | Saves half, not all: 64,800 page-table entries for the two frames at 4 KiB pages. Needs three OS-specific unsafe paths, fights Wasmtime's own copy-on-write reset, and cannot exist in a browser. Rejected. |
| Custom `MemoryCreator` / `LinearMemory` (`WT/src/config.rs:1771`, `WT/src/runtime/memory.rs:800-836`) | Lets the host own the allocation. Its only use would be the aliasing above, or sharing guest memory with a helper process. | No benefit without aliasing. D-PERF reached the same view (`plugins-home/docs/reference/designs/D-PERF.md`, F2). Rejected. |
| Multi-memory (a second, host-owned memory per frame) | Rust cannot load or store through a second memory (section 1.3). | Rejected. |
| One permanent arena shared by all guests | Zero copies everywhere. | Any plugin could read and corrupt any other plugin's frames. Rejected. |
| Huge pages for aliasing | Would cut the page-table cost about 500 times. | Shared-memory huge pages need system configuration the app cannot rely on. **Unverified**, not measured. |

### 3.4 What would change my mind

The real fix for copy cost is to not run cheap point-wise work as a full-frame CPU guest at all: the gain
kernel (27.8 ms) costs less than its two copies (38 ms). That work belongs in a host kernel plan or a WGSL pass (section 5).
I would revisit aliasing if a real app profile, with lending in place, still shows copies above 10% of
frame time on a CPU-only path.

## 4. Calling convention

**Recommendation: a core Wasm module with a five-export C ABI. Fixed little-endian structs on hot paths,
JSON on cold control paths. Not the Component Model, for now.**

### 4.1 The ABI

A module has one non-shared 32-bit memory with a declared maximum, **no imports**, no start function, and
these exports. This is `plugins-home/docs/redesign/SDK.md:116` with alignment added to reserve and
release, and `_initialize` permitted.

| Export | Signature | Use |
|---|---|---|
| `memory` | memory | The only memory. |
| `craft_abi` | `() -> i32` | ABI version. Checked at install and at load. |
| `craft_reserve` | `(bytes: i32, align: i32) -> i32` | Guest allocator. 0 means out of memory. |
| `craft_release` | `(ptr: i32, bytes: i32, align: i32)` | Return a reservation. |
| `craft_dispatch` | `(in: i32, in_len: i32, out: i32, out_cap: i32) -> i32` | Every call. Returns bytes written, or a negative error, or "need `n` bytes of reply space". |
| `_initialize` | `()` optional | Called once after instantiation, for C and C++ static constructors. |

Every request starts with the same 16-byte header:

```c
struct craft_header {
    uint16_t op;
    uint8_t  encoding;
    uint8_t  flags;
    uint32_t body_bytes;
    uint32_t node;
    uint32_t sequence;
};
```

`encoding` is 0 for a fixed struct body and 1 for a JSON body. One export means one thing to validate and
one switch in the guest. The switch costs nothing against the 30 ns call.

Hot bodies are fixed structs. A pixel request is the header, a pointer and length for the packed parameter
block, the time as a rational, the render scale, one output `craft_plane` and an array of input planes.
An audio request is the header, the sample position, the frame count, channel counts, pointers to arrays
of channel pointers, and input and output event lists (section 7).

Parameters reach hot calls as a packed block, not JSON. Its layout follows the parameter list in the
manifest, in declared order (f32, i32, bool as u32, colour as four f32, and so on). The SDK derive macro
produces the matching `#[repr(C)]` struct and a layout hash. The host compares the hash at load, so a
mismatch is a load error and never a wrong render.

### 4.2 Control messages

- **Cold paths use JSON**: describe, prepare, plan, panel events, document edits. It is already the SDK
  choice (`plugins-home/docs/redesign/SDK.md:118`), every language has a parser, and a message can be read
  in a log. Cost is microseconds per kilobyte (**not measured here**), paid a few times per user action.
- **Rule: no JSON on any per-tile, per-block or real-time call.** `craft-ext check` enforces it: an entry
  declared `pixel` or `audio` must accept encoding 0 only.
- I rejected postcard, FlatBuffers and CBOR. Each adds a codec to every guest language and to the trusted
  host for no gain over "structs when hot, JSON when cold".
- **No host imports at all.** A guest that needs something returns a request and is called again
  (`plugins-home/docs/redesign/SDK.md:105-112`). Imports are cheap on Wasmtime (3.7 ns measured), so this
  is not a speed decision. It is what makes the same module run in a browser Worker, where a synchronous
  import cannot fetch data from the app thread, and it keeps the callable host surface at zero.

### 4.3 Why not the Component Model and WIT

| Concern | Finding |
|---|---|
| Web | Browsers do not run components natively. They need a transpile step through `jco` ([WASI releases](https://wasi.dev/releases), [WASI 0.3](https://bytecodealliance.org/articles/WASI-0.3)). The owner needs most apps to build for wasm32 web. |
| Second engine | wasmi 2.0.6, the engine five apps ship today, runs core modules. I found no component API in it (**unverified** beyond the crate version I built). |
| Copies | The canonical ABI lowers `list<T>` by allocating in the callee and copying ([CanonicalABI.md](https://github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md)). A 4K frame as `list<f32>` is one 19 ms copy per direction per call. Avoiding it means raw pointers, which is the custom ABI again. |
| Trusted base | Needs Wasmtime's `component-model` feature and, for WASI 0.3, its async machinery. Section 1.2 leaves both out. |
| Maturity | WASI 0.3 was ratified in June 2026 ([WASI 0.3](https://wasi.dev/releases/wasi-p3)). Tooling outside Rust is younger than that. |

How other languages stay possible without WIT:

- The ABI is five exports and a set of C structs. The kit publishes `craft_abi.h`, generated from the same
  Rust `#[repr(C)]` definitions the host uses, with a layout test on both sides. One source of truth.
- Control messages get a JSON Schema, generated from the same Rust types.
- That admits any language that can emit a core wasm32 module with linear memory and named exports: Rust,
  C, C++, Zig, and AssemblyScript (**unverified** for TinyGo and others). Languages that need the Wasm GC
  proposal are out until the profile admits GC.
- A WIT file can be published as a description, and a component wrapper can be added later without
  changing packages, because a component is a core module plus an adapter.

What would change my mind: browsers run components natively, the interpreter used for replay supports
them, and the canonical ABI gains borrowed buffers without a copy. All three, not one.

## 5. GPU

**Recommendation: (b) plugin WGSL run in host-owned passes, with (a) the host kernel library as nodes in
the same pass graph. Reject (c) wasi-gfx for now.**

### 5.1 What the reference ecosystems do

| System | What the author writes | Who owns the device and the loop over pixels |
|---|---|---|
| OpenFX | Native code. CPU images, or host-provided OpenGL textures. Resolve adds CUDA, OpenCL and Metal buffers with one kernel per backend (exact property names **unverified**). | Plugin, at native trust. |
| BlinkScript (Nuke) | A kernel in a C++ subset. The host compiles it for CPU SIMD or for the GPU and falls back to CPU when the GPU fails ([Blink guide](https://learn.foundry.com/nuke/developers/16.0/BlinkUserGuide/)). | Host. |
| DCTL (Resolve) | A C-like per-pixel transform. The host compiles it per GPU backend (**unverified**, documentation ships with the app). | Host. |
| Fusion Fuses | Lua for CPU, with GPU kernels in the DCTL style (**unverified**). | Host. |
| ISF | A GLSL fragment shader plus a JSON header: typed `INPUTS` become uniforms and controls, `PASSES` declares extra render targets, `PERSISTENT` targets give feedback, `FLOAT` targets, sizes as expressions ([ISF JSON](https://docs.isf.video/ref_json), [multi-pass](https://docs.isf.video/ref_multipass)). | Host. |
| Shadertoy | A `mainImage` fragment function, fixed uniforms, four input channels, up to four buffer passes with feedback ([how-to](https://www.shadertoy.com/howto)). | Host. |
| Browsers (WebGPU) | WGSL and the full API, from untrusted pages. The browser validates and rewrites every shader, adds bounds clamps, runs the GPU in a separate process, and treats a hang as a lost device ([Chromium WebGPU report](https://chromium.googlesource.com/chromium/src/+/main/docs/security/research/graphics/webgpu_technical_report.md)). | Page owns a virtual device. Browser owns the real one. |

Every sandboxed system gives the author **a kernel inside a pass the host owns**. Only native-trust systems
hand over a device. Browsers do hand over a device, and pay for it with a GPU process and years of
hardening.

### 5.2 Why shaders cannot wait

`plugins-home/docs/redesign/performance.md:70` and ADR 0002 put author shaders after sealed host kernels.
I recommend moving them into the first profile, for a measured reason. EffectCraft's working format is
`Rgba32Float` textures (`plugins-effectcraft/crates/gpu/src/context.rs:114`). A CPU Wasm node in that
pipeline needs one readback and one upload per frame. Each is at least one 19 ms pass over a 4K frame on
this machine, plus a pipeline stall. A shader node needs neither. "Sapphire-class effects at near-native
speed" is a GPU statement in a GPU app, and sealed kernels alone cannot express a new effect.

The archived kit already built the hard part: naga parsing, a loop-guard rewrite and a per-digest stop
list (`K/crates/plugin-wgpu/src/guard.rs:11,90`).

### 5.3 The shader interface

The package declares a **pass plan**. It is static in the manifest, or returned by the Wasm planner entry
when pass counts depend on parameters (for example blur radius). A plan is a list of at most 16 passes.
Each pass is a host kernel or one of the plugin's WGSL functions.

| Feature | Decision |
|---|---|
| What the author writes | A function body: `fn craft_pixel(p: CraftPixel) -> vec4<f32>` for a fragment pass, `fn craft_compute(id: vec3<u32>)` for a compute pass. No `@group`, `@binding`, entry points or `enable` lines. The host generates all of those, the vertex stage and a prelude, then parses the joined source. It checks in the naga IR, not by text search, that the only entry points and resource bindings are the generated ones. |
| Image inputs | Up to 8 sampled 2D textures per pass: plugin inputs or earlier pass targets. Each declares filter (nearest, linear) and edge mode (clamp, transparent, mirror, repeat). Access goes through prelude helpers `craft_load(i, xy)` and `craft_sample(i, uv)` in output pixel coordinates, so tiles and regions are invisible to the author. Linear filtering of 32-bit float needs a device feature in WebGPU, so the helper falls back to four loads and a lerp (**unverified** how each app handles this today). |
| Uniforms | One generated struct: the manifest parameters in declared order, then built-ins (time, frame, output size, region origin, render scale, pass index, iteration, seed). The host packs it. It is the same parameter block the CPU ABI uses (section 4.1). |
| Multi-pass | Each pass names inputs, a target and a target size as a rational scale of the output. Target formats: `rgba32float`, `rgba16float`, `r32float`, `rg32float`. `repeat: n` with n ≤ 64 gives ping-pong iteration. |
| Feedback | A target marked `persistent` keeps its content for the next frame of the same effect instance. That makes the node depend on history, so the host renders it in frame order, never caches it out of order, and resets it on seek and at the start of every export range (with optional declared pre-roll frames). |
| Mips and LOD | An input may ask for `mips: true`. The host builds the chain with its own kernel before the pass. `craft_sample_lod` is then allowed. |
| Compute | In the second profile. Compute passes write storage textures and host-allocated storage buffers, for histograms, reductions and scatter. |
| Storage buffers | Declared in the plan with a byte size inside the plugin's GPU budget. Zero-filled. Read-write in compute, read-only in fragment. A buffer of at most 64 KiB can be returned to the Wasm planner on its next turn (analysis results). |
| 3D textures | Read-only sampled 3D inputs for LUTs, supplied as package assets or planner bytes, up to 65³ entries. No 3D render targets, no cube maps in the first profile. |
| Not in the first profile | Vertex and geometry control, depth, custom blend beyond replace, add and alpha-over, timestamp queries, texture arrays. Particles and mesh passes are a later profile. |
| Budgets | Per plugin: GPU bytes, pass count, target edge (device limit). Declared in the manifest, enforced by the host. |

### 5.4 Keeping the device alive

A shader is the one place a plugin can stall the whole app, because all passes share the app's device. The
defences, in order:

1. **Validation.** naga with no optional capabilities. Modules are created with the checked
   `create_shader_module`, never the trusted variant, with every `ShaderRuntimeChecks` flag on, including
   `force_loop_bounding` ([wgpu docs](https://docs.rs/wgpu/30.0.0/wgpu/struct.ShaderRuntimeChecks.html)).
2. **A per-invocation loop budget**, by IR rewrite, as the archived kit did. The archived limit was
   1,048,576 iterations (`K/crates/plugin-wgpu/src/guard.rs:11`). I recommend 4,096 by default and up to
   65,536 with a manifest flag (starting values, **not measured**). The point is a known worst case:
   time per tile ≤ pixels × budget × cost per iteration.
3. **Adaptive tiles.** The first run of a shader digest on a device renders a 64 × 64 probe and times it.
   The host then sizes tiles so one submit takes about 10 ms. That stays far below the 2 s Windows watchdog
   default ([TDR registry keys](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/tdr-registry-keys)).
   Infinite loops are a known weak point of real drivers: Dawn's own infinite-loop tests are skipped on
   some backends ([InfiniteLoopTests.cpp](https://dawn.googlesource.com/dawn/+/HEAD/src/dawn/tests/end2end/InfiniteLoopTests.cpp)).
4. **Quarantine.** If the device is lost while a plugin pass is in flight, the host records the shader
   digest and refuses it until the user re-enables it. The archived kit kept such a list
   (`K/crates/plugin-wgpu/src/guard.rs:90`). Apps must already recreate a lost device (**unverified** per
   app).
5. **Later, if needed:** a GPU helper process with shared textures (section 10). It is the browser answer
   and it is expensive.

Pipeline creation can take tens to hundreds of milliseconds in the driver on first use (**unverified**, not
measured). Pipelines are created when the plugin is enabled or the project opens, keyed by shader digest
and target format, never on the first rendered frame.

### 5.5 CPU fallback and export correctness

- **A shader node is GPU-only by default.** naga has no CPU back end, and translating WGSL to Wasm is a
  compiler project. I recommend against it for the first two profiles.
- **Export runs the same shader, the same plan and the same tile rules as preview**, at full resolution.
  Nothing switches a node from GPU to CPU between preview and export.
- A machine with no usable GPU renders shader nodes on the system's software adapter if one exists
  (**unverified** availability per OS), or reports "this effect needs a GPU". Never a silent substitute.
- An author who wants CPU rendering ships a Wasm `render_tile` twin for the node. `craft-ext test` renders
  both and requires agreement inside the tolerance in section 9. The app picks one path per project
  setting and records it in the project.

### 5.6 Why not wasi-gfx

wasi-gfx is at phase 2, and Wasmtime support lived in a fork when last discussed
([wasi-gfx](https://github.com/WebAssembly/wasi-gfx), status **unverified** after 2024). It hands the guest
a device, so every WebGPU call crosses the sandbox and must be validated there. A guest device cannot
share textures with the app's device, so frames would go through readback. It also needs imports.

What would change my mind: wasi-gfx reaches phase 3 with upstream Wasmtime support and a way to import
host textures, or the loop budget plus tiling proves unable to prevent device loss on a major driver. In
the second case the GPU helper process comes first, not later.

## 6. Web builds

**Recommendation: run plugin Wasm in the browser's own engine, through thin JS glue, in a dedicated Worker
(an AudioWorklet for audio). Keep wasmi only as the pinned replay engine.** This reverses the web engine
choice in ADR 0002 (`plugins-home/docs/decisions/0002-portable-plugin-kit.md`, "Engine choice"), on speed.

### 6.1 Evidence

- wasmi 2.0.6 with SIMD ran the kernel suite 9 to 30 times slower than native on this machine, as a native
  binary (section 2.5). Inside a web build it would itself be Wasm, interpreting Wasm, which can only be
  slower (**not measured**).
- The wasmi project's own benchmarks put it 5 to 11 times behind optimising JITs
  ([wasmi-benchmarks](https://github.com/wasmi-labs/wasmi-benchmarks)).
- Browser engines are optimising JITs with SIMD128. Published browser results are 1.45 to 1.55× native on
  scalar SPEC code ([Not So Fast](https://www.usenix.org/conference/atc19/presentation/jangda)). **I did not measure a browser.** The web numbers in the contract are
  targets until the CI benchmark in section 12 exists.
- Five apps ship wasmi 2 on the desktop today (`plugins-anicraft/crates/plugins/Cargo.toml:17`,
  `plugins-effectcraft/Cargo.toml:89`, `plugins-figcraft/Cargo.toml:164`,
  `plugins-photocraft/crates/plugins/Cargo.toml:21`, `plugins-vectorcraft/Cargo.toml:124`). Moving the
  desktop to Wasmtime is about a 10 times speed-up for existing plugin kinds, before any other change.

### 6.2 Shape

- One Worker per plugin module. The Worker holds the compiled module and a small pool of instances. The
  glue is a few hundred lines of JS owned by the kit: it instantiates with an empty import object, copies
  planes into and out of `memory.buffer`, and calls `craft_dispatch`.
- **Kill is `worker.terminate()`**, which stops the Worker at once (MDN, cited from memory,
  **unverified** this session). That is the same contract as the fast lane on the desktop: no checks in
  the code, a watchdog outside, the instance destroyed on overrun. The guarded engine has no browser
  equivalent, so the portable ABI promises only "an overrun destroys the instance", never a trap at a
  given point.
- Calls are asynchronous messages. One message carries a batch of tiles for one node, not one tile.
- **Copies.** A Wasm memory cannot be transferred between threads, and shared memory needs cross-origin
  isolation ([web.dev](https://web.dev/articles/coop-coep)). So a CPU Wasm node on the web pays 2 copies
  more than on the desktop: into the Worker's guest memory and back out. The web's zero-copy path is the
  WGSL pass on the app's own WebGPU device, which is the same shader as on the desktop.
- **Audio.** The module is instantiated inside the AudioWorklet scope and called once per 128-frame
  quantum. A stuck worklet can only be stopped by closing the audio context (**unverified**).
- **Memory.** Browsers cap a 32-bit memory at 4 GiB ([V8](https://v8.dev/blog/4gb-wasm-memory)) and
  phones allow far less in practice (**unverified**). Modules declare a maximum. The web default budget
  is 1 GiB per instance.
- **CSP.** A page needs `wasm-unsafe-eval` to compile Wasm. Every Craft web build is itself Wasm, so the
  permission is already there and no interpreter fallback is needed for it.

### 6.3 What the portable ABI must avoid

| Avoid | Reason |
|---|---|
| Threads, shared memory, atomics | Needs cross-origin isolation on the web. Tier 2 in Wasmtime. |
| Host imports that return app data synchronously | A Worker cannot block on the app thread. |
| Behaviour that depends on fuel or epoch traps | Browsers have neither. |
| memory64, multi-memory, GC, exceptions, tail calls, relaxed SIMD | Uneven or absent across the three engines (Wasmtime, browsers, wasmi), or non-deterministic. |
| Pointers or views kept across calls | Glue recreates views after `memory.grow`. Desktop spans are per call. |
| A module without a declared memory maximum | The host cannot budget it. |
| Timing, random numbers or clocks from the environment | No imports. Time and seeds arrive in the request. |
| Per-pixel or per-sample calls across the boundary | A message costs far more than 30 ns. |

What would change my mind: a measured browser result above 2× native on the SIMD kernel suite in any of
the three major engines. Then the web contract number changes. The engine choice does not, because the
alternative is 9 to 30×.

## 7. Real-time audio

**Recommendation: Wasm audio plugins run inside the audio callback, on the guarded engine, one instance
per plugin insert. Native audio plugins run in a helper behind a shared-memory ring.** This differs from
`plugins-home/docs/redesign/performance.md:80`, which keeps every guest out of the callback behind a
worker and rings. The measurements say the Wasm call itself is safe to make on the audio thread, and a
ring costs one block of latency and a second real-time thread.

| Concern | Decision | Evidence |
|---|---|---|
| Call overhead | One `craft_dispatch` per block per insert. | 30 ns per call. 100 inserts cost 3 µs of a 1,333 µs quantum (64 frames at 48 kHz). |
| DSP speed | Guarded engine. | Biquad 1.43× at 32 frames, 1.28× at 64, 1.17× at 512 (section 2.3). The fast engine would give 1.20×, 1.09×, 1.01×. WebCLAP reports about 1.5× for whole CLAP plugins on Wasmtime ([WebCLAP](https://github.com/WebCLAP), their own figure). |
| Why guarded | A stuck callback thread belongs to the OS audio stack. It cannot be abandoned or restarted by the kit. The epoch check gives a clean trap for any loop, including one that never touches memory. | Section 8.3 covers only loops that touch memory. |
| Deadline | The store uses `epoch_deadline_trap`, never a callback. An audio-only guarded engine ticks every 1 ms while a stream is open. Before each call the host sets the deadline 2 ticks ahead, so a call traps after 2 to 3 ms. An honest plugin never sees it. | With a per-tick callback and a shared core, p99.9 rose from 1.0 µs to 3.3 µs and the max to 0.5 ms (section 2.3). `Engine::increment_epoch` is a single atomic add. |
| A trap | The insert goes silent or pass-through for that block. The instance is replaced off the audio thread (8 µs plus `activate`). If thread CPU time shows the thread was preempted and the plugin was innocent, it is restarted, and disabled only after 3 traps. | Instantiation cost, section 2.5. |
| Allocation | None on the host side. In the guest, `memory.grow` is refused between `activate` and `deactivate` by the store's resource limiter, so a late allocation fails loudly in `craft-ext test`. | 0 host allocations in 100,000 warm calls. |
| Page faults | After `activate` the host touches every committed guest page and runs one silent warm-up block, so first-touch faults and lazy table setup happen off the audio thread. | First-touch faults are costly: lazily mapped pages made the 4K gain kernel 40 ms slower (section 2.5). |
| Imports | None. | Section 4.2. |
| Denormals | The host sets flush-to-zero and denormals-are-zero on the audio thread (MXCSR on x86-64, FPCR on aarch64) for the whole graph, and for offline bounce too. | +19% per block with subnormal state, back to normal with the flags, native and Wasm alike. Wasm has no such switch of its own ([W3C audio list](https://lists.w3.org/Archives/Public/public-audio/2017JulSep/0006.html)), so browsers cannot do this and the SDK also ships a `flush` helper. |
| Instances | One instance, with its own store and memory, per insert. Voices of an instrument live inside the guest. | A store cannot be entered from two threads at once, and audio graphs process tracks in parallel. A small Rust guest reserves about 1.1 MiB of linear memory and commits less (**unverified** figure). |
| Events | One sorted list per block of 24-byte records: sample offset, kind, and payload. Kinds: parameter value, parameter ramp, note on, note off, note choke, note expression, raw MIDI, transport. Output events use the same records. The model is CLAP's ([events.h](https://github.com/free-audio/clap/blob/main/include/clap/events.h)). | Sample-accurate automation needs offsets. Splitting blocks at events would multiply calls. |
| Latency and tail | `activate` replies with `latency_frames` and `tail_frames`. They change only through `deactivate` and `activate`, as in CLAP ([latency.h](https://github.com/free-audio/clap/blob/main/include/clap/ext/latency.h)). | The host must recompute delay compensation off the audio thread. |
| Block sizes | Any size from 1 to the declared maximum. The host never promises a power of two. | Hosts split blocks at loop points and tempo changes. |

**Native audio plugins** (section 10) cannot run in the callback, because the code is in another process.

- Transport: one shared-memory region per insert with input and output channel buffers and two event
  queues, plus a wake primitive (futex on Linux, `WaitOnAddress` on Windows, a Mach semaphore or
  `os_sync_wait_on_address` on macOS, all **unverified** as the best choice per OS).
- **Default mode: one block of latency.** The helper renders block n while the app plays block n−1. The
  callback never waits. The extra block is reported as plugin latency and compensated.
- **Low-latency mode, opt in:** the callback wakes the helper and waits with a timeout equal to the rest
  of its budget. A late block plays silence and counts as a strike. This needs the helper thread at
  real-time priority and, on macOS, joined to the device's audio workgroup
  ([Apple workgroups](https://developer.apple.com/documentation/audiotoolbox/workgroup_management)), on
  Windows registered with MMCSS, on Linux `SCHED_FIFO` through the desktop's real-time broker
  (**unverified** details). `plugins-home/docs/system/research/isolation-native.md`, section 9, owns the
  containment side.
- Round-trip cost was **not measured**. Expect two context switches per block, tens of microseconds.

What would change my mind: a real app callback showing Wasmtime-caused jitter at p99.99 that the warm-up
block does not remove. Then Wasm audio moves to a kit-owned real-time thread behind a ring, and gets the
fast engine as compensation.

## 8. Scheduling and parallelism

### 8.1 Recommendation

- **The guest is single-threaded. The host is parallel.** Kit-owned worker threads each drive their own
  instance over their own tiles. No Wasm threads (section 1.3).
- **Pool per module and lane, not per effect instance.** A render entry is a pure function of its request,
  so 200 uses of 30 modules need at most 30 × (worker count) instances. Per-node prepared data (LUTs,
  kernels) lives in a guest-side cache keyed by node id and parameter hash, with a byte cap.
- **Tiles of 256 × 256 by default**, then adapted so one call takes 2 to 10 ms. A node declares its tile
  mode: `any` (with a halo in pixels), `bands` (full rows), or `frame` (one call, for global operations).
- **Run a tile through consecutive CPU stages before moving to the next tile.** Regions are computed
  backwards from the output, as node-graph renderers do.
- **Cancel between calls** by a generation counter on the frame. Preview outranks export, export outranks
  thumbnails.
- **Idle instances are dropped least-recently-used** under a byte budget (default 512 MiB or 25% of RAM,
  whichever is smaller, a starting value) and after 30 s idle. Recreating one costs 8 µs plus `prepare`.
- **Per-instance memory cap** from the manifest (default 256 MiB, hard cap 3 GiB as in the old kit,
  `K/crates/plugin-host/src/runtime/wasm.rs:24`), enforced by the store's resource limiter. Over the
  global budget the host first shrinks pools, then lowers parallelism, then fails the node with a clear
  error.
- **Cache by digest.** The kit gives the app a node key: hash of module digest, entry, packed parameter
  block, input keys, time (if the node declares time dependence), region, scale and render path. It
  hashes keys, never pixels. Nodes with feedback are not cacheable.

### 8.2 Evidence

The surviving tile driver uses one thread and repeats identical buffers. The two-thread row
cannot be reconstructed from it. These observations do not compare equal reconstructed frames.

| Fact | Number |
|---|---|
| Tiles against full-frame passes, 4-pass glow, 1 thread, native | 12.4 ms against 27.8 ms (2.2 times faster) |
| Same on 2 threads | 7.9 ms native, 8.25 ms Wasm without checks (1.6 times faster than 1 thread) |
| Full-frame bands on 1, 2 and 4 threads | 27.8, 27.8, 28.4 ms native. No gain: one thread fills the memory bus. |
| New instance plus first call | 7.8 µs on demand, 1.7 µs with the pooling allocator |
| Load a cached module | 0.14 ms. 30 modules: about 4 ms plus hashing 15 MB of artifacts (hash time **not measured**) |
| Compile on first enable | 1.25 s per MB of Wasm on one thread (675 ms for 539 KB, 515 ms for 422 KB) |

200 effects in one project therefore cost: 30 module loads at open (a few milliseconds), no instances
until first render, at most 30 × workers instances when everything is on screen, and one pipeline per
distinct shader digest. Memory is bounded by the pool budget, not by the effect count.

### 8.3 Stopping a stuck call on the fast engine

The fast engine has no checks, so I tested the alternative: **the watchdog removes access to the
instance's linear memory, and the guest's next load or store becomes an ordinary out-of-bounds trap.**

Test (`/tmp/claude-1000/craft-engine-perf/bench/src/bin/poison.rs`, Linux x86-64, Wasmtime 51.0.0,
default signals-based traps): the main thread runs the 1080p glow. A watchdog thread waits 0, 0.2, 2 or
10 ms, wins a compare-and-swap from "in guest" to "poisoned", and calls `mprotect(PROT_NONE)` on the
memory's current bytes.

| Watchdog delay | Result | Time from `mprotect` returning to the call returning |
|---:|---|---:|
| 0 ms | `Trap::MemoryOutOfBounds` | 66 µs |
| 0.2 ms | `Trap::MemoryOutOfBounds` | 62 µs |
| 2 ms | `Trap::MemoryOutOfBounds` | 57 µs |
| 10 ms | `Trap::MemoryOutOfBounds` | 59 µs |

After each trap the process was alive, the store dropped cleanly once the protection was restored, and a
fresh instance of the same module ran. 4 of 4.

Design that follows:

- Each worker has an atomic state: host, guest, poisoned. The worker swaps guest to host when a call
  returns. The watchdog swaps guest to poisoned before it protects. Whoever loses the swap backs off, so
  host code never reads a protected plane.
- Watchdog limit per call: 50 times the plugin's own running median for that tile size, floor 250 ms
  (starting values). The poisoned instance is dropped. The plugin is disabled for the session and the user
  is offered guarded mode.
- **Not covered:** a loop that touches no memory, such as `loop {}`. It never faults. The watchdog then
  lowers that thread to idle priority, replaces the worker, and tells the user a restart is needed. Rust
  guests rarely produce such loops in optimised builds, because their stack lives in linear memory, but
  nothing forbids one. `craft-ext test` runs every entry on the guarded engine, which catches it.
- **Limits of the evidence:** one OS, one architecture, four runs. Wasmtime does not document this use.
  It worked because Wasmtime treats any fault at a registered memory access inside a known linear memory
  as a Wasm trap. The kit needs a conformance test for it on Linux, Windows (`VirtualProtect`) and macOS
  (Mach exception path), and a question to the Wasmtime maintainers, before the fast engine ships on a
  platform. Until a platform passes, it runs guarded.

What would change my mind on scheduling: a profile showing pool churn (create, prepare, drop) above 5% of
frame time. Then instances are pinned per effect for the visible range.

## 9. Determinism and precision

**Recommendation: promise bit-exact output for Wasm CPU nodes, a stated tolerance for GPU nodes, and one
recorded render path per project.**

What is and is not deterministic:

| Source | Status | Handling |
|---|---|---|
| Wasm arithmetic, integer and float | Fully specified. The same module gives the same bits on x86-64, aarch64 and in browsers. | Nothing. |
| NaN sign and payload | Not specified by Wasm ([Nondeterminism](https://github.com/WebAssembly/design/blob/main/Nondeterminism.md)). | Comparisons treat any NaN as equal to any NaN. No canonicalisation on the hot path (it cost 1.1 to 3.5×, section 2.4). The replay engine may canonicalise. |
| Relaxed SIMD | Varies by CPU. | Off (section 1.3). |
| Math functions (`pow`, `exp`, `sin`) | A guest carries its own implementation, so results are identical everywhere. Native code calls the platform library, which differs per OS. | Measured: the `powf` hash differs between the guest and glibc, and is stable across Wasm runs. Wasm is **more** reproducible than native here. |
| Fused multiply-add | Wasm without relaxed SIMD has none, and Cranelift does not contract. | Nothing. |
| Denormal flushing | Changes results below about 1e-38. | Declared part of the audio profile, on for real time and bounce alike (section 7). Off for pixels. |
| Tile layout and thread count | A kernel can depend on where a tile starts. My running-sum box blur does: the float error depends on the first column summed. | Conformance test: render with 256² tiles, 64² tiles, bands and one frame. Hashes must match, or the node must declare `bands` or `frame`. |
| Host kernels | Native Rust in the kit. | No platform math library, no fused multiply-add, SIMD paths bit-equal to the scalar reference by test. Kernels are versioned and sealed: `blur.gaussian@2` renders the same forever. |
| WGSL | Accuracy of many built-ins is implementation-defined, and contraction is allowed ([WGSL accuracy](https://www.w3.org/TR/WGSL/#floating-point-accuracy)). | Tolerance, below. |
| Memory growth failure, time, randomness | Environment. | No imports. Seeds and time arrive in the request. Growth failure is a node error, not a different picture. |

**What "the export must match" should mean:**

1. **Same code path.** Preview and export of the same project run the same node implementations: the same
   Wasm digest, the same shader, the same sealed kernel versions. Export never swaps a GPU node for a CPU
   twin or the reverse. The render path is a project setting and is recorded in the file.
2. **Wasm CPU nodes are bit-exact** (NaN aside) across machines, operating systems, thread counts and tile
   layouts.
3. **GPU nodes are bit-exact on the same machine and driver** from run to run (**unverified**, to be
   tested), and inside a tolerance across machines. Starting tolerance on normalised linear values: maximum
   absolute difference 1e-3, root mean square 1e-4, checked across the CI adapters (**not measured**).
   1e-3 is about half a code value at 10 bits.
4. **Proxy preview is the same picture at lower resolution**, not the same pixels. Parameters are in
   resolution-independent units and the request carries the render scale. The check is advisory.
5. **Audio bounce equals real-time output** for the same automation: same engine, same flags, and block
   size invariance tested at 64 and 512 frames.
6. **Old projects render the same** because the project pins plugin digests and kernel versions.

What would change my mind: the owner requires bit-exact GPU output across machines. Then export of GPU
nodes must run on one reference software rasteriser, which is 10 to 100 times slower (**unverified**).

## 10. Native plugins

**Recommendation: native is for reach, not for speed. With SIMD kernels at 1.0 to 1.15× and shaders on the
GPU, "it must be faster" is rarely a valid reason.** Never load package code into the app process (ADR
0002, and `plugins-home/docs/system/research/isolation-native.md`, section 7). The owner's current scope
keeps third-party native plugins out, so this section is a design reserve.

When native is really needed:

| Case | Why Wasm cannot do it |
|---|---|
| ML inference runtimes, GPU-accelerated | Vendor libraries, their own GPU contexts, multi-gigabyte models. |
| Proprietary codec and camera SDKs | Binary-only libraries. |
| An existing C++ product with closed dependencies, inline assembly or a JIT | Cannot be recompiled to Wasm. |
| Bridges to other plugin formats (VST3, AU, CLAP, OFX) | The bridged plugin is native. |
| Working sets over 4 GiB, or solvers that need shared-memory threads | 32-bit memory, no threads (section 1.3). |
| Hardware access (control surfaces, capture cards) | No imports, no devices. |
| Wide SIMD beyond 128 bits on in-cache kernels | **Unverified** gain. My `target-cpu=native` runs showed 1.00× on memory-bound kernels, and the tile kernel was written for 4 lanes, so it is not a fair test. |

Fastest safe transport to the helper:

- **Control:** the same request and reply records as the Wasm ABI (section 4), over a Unix socket or a
  named pipe. One protocol, two carriers.
- **Pixels and samples: sealed shared memory, mapped once.** Linux: `memfd_create` with `F_SEAL_SHRINK` and
  `F_SEAL_GROW`, passed over the socket ([memfd_create](https://man7.org/linux/man-pages/man2/memfd_create.2.html)).
  Windows: a file mapping with a duplicated handle. macOS: POSIX or Mach shared memory through the helper's
  launch channel (**unverified** which is better).
- The host keeps a small pool of frame-sized buffers per helper. Inputs are mapped read-only in the
  helper, outputs read-write. The same lend rule applies: producers write into the shared buffer and
  consumers read it in place, so the sandbox adds **0 copies**.
- **Map once, not per frame.** My in-process test paid 11.9 ms of page-table work to map two 4K frames
  with populate (section 2.5). A persistent pool pays that once.
- The host treats output bytes as pixels only. Sizes and formats travel on the control channel and are
  never re-read from shared memory, so a helper that scribbles gains nothing.
- Per-call cost is one message round trip, tens of microseconds (**not measured**). So calls are per frame
  or per band, not per tile.

**Shared GPU textures: defer.** Each OS has a mechanism (IOSurface on macOS, shared handles in D3D12,
external memory and dma-buf in Vulkan), and wgpu exposes none of them across processes. The route is
`wgpu-hal` `texture_from_raw` plus `Device::create_texture_from_hal`, unsafe and separate per back end
([wgpu Device](https://docs.rs/wgpu/30.0.0/wgpu/struct.Device.html)). That is three implementations and
three sets of driver bugs. Until a native GPU plugin class justifies it, native GPU work goes through
readback into shared memory and upload, at about two 19 ms passes per 4K frame on this machine.

What would change my mind: a flagship plugin class that is GPU-native and frame-rate bound, such as
real-time ML matting. Then build the shared-texture path for one OS first and measure it.

## 11. Performance contract (one page)

Measured values are from one laptop (section 2). A number becomes a promise when the CI benchmark behind
it (section 12) passes on Linux x86-64, macOS aarch64 and Windows x86-64. Until then it is a target.
"Native" means the same source compiled as native Rust for the baseline CPU.

| Tier | What runs there | Promised ceiling against native | Measured |
|---|---|---:|---:|
| Host kernels | Kit code named in a plan | 1.0× | it is native |
| WGSL passes | Plugin shaders in host passes | within 10% of the same shader without host checks | **not measured** |
| Wasm fast, SIMD ops | Pixel tiles, offline audio | median 1.15×, worst kernel 1.3× | 0.96 to 1.14× |
| Wasm fast, scalar code that native also runs scalar, SDK math | Same | 1.5× | 0.76 to 1.20× |
| Wasm guarded | Real-time audio, control work | 1.5× for DSP at 64 frames and up, 2× for in-cache SIMD | 1.17 to 1.43×, 1.3 to 1.9× |
| Web, browser engine | All Wasm on web builds | 1.5× on SIMD ops | **not measured** |
| wasmi replay | Verification only | no promise | 9 to 30× |
| Native helper | Opt-in native code | 1.0× plus one round trip per call | **not measured** |

| Quantity | Promise | Measured |
|---|---|---|
| First enable of a plugin (compile, background, never on a render) | 1 s per MB of Wasm on 4 cores | 1.25 s per MB on 1 core |
| Load a cached module | 1 ms plus the digest check | 0.14 ms |
| New instance to first result | 50 µs | 7.8 µs |
| Open a project using 30 plugin modules | 50 ms of plugin work | about 4 ms plus hashing |
| Host to guest call | 100 ns | 30 ns |
| Guest to host calls on hot lanes | none exist | 3.7 ns each if they did |
| Host heap allocations per warm call | 0 | 0 |
| Copies added per frame, desktop | 0 on GPU and host-kernel edges, 1 on a Wasm to Wasm or cache edge, 2 at most | old kit: 2 and a clear, 38 ms per 4K frame |
| Copies added per frame, web | desktop count plus 2 for a CPU Wasm node, 0 for a shader node | by design |
| Cancel a render | within one tile call, 10 ms at p95 | tiles here took 0.05 to 0.9 ms each |
| Stop a stuck pixel call | 1 ms after the watchdog fires, when the loop touches memory | 60 µs |
| Stop a stuck audio or control call | 2 to 3 ticks of that engine | by design |
| Audio thread | no allocation, no lock, no import, no trap before 2 ms, denormals flushed | 0 allocations, +19% removed |
| Output | Wasm bit-exact everywhere, GPU inside the tolerance, one recorded path per project | hashes equal on one machine |

What the author owes for these numbers: build with `craft-ext build` (which sets `+simd128`), use the SDK
vector and math types on pixels and samples, make no per-pixel boundary calls, declare the tile mode, and
write every output pixel.

## 12. Benchmarks that must exist in CI

Gates compare two things on the same runner in the same job, interleaved and pinned, with at least 31
repetitions and medians. Absolute times are recorded and never gated. Thresholds sit 10% above the
measured value. This follows the repo rule that tests use relations, not timings.

| # | Benchmark | Gate |
|---:|---|---|
| 1 | Kernel suite, native against Wasm fast and guarded: blur, glow, gain, LUT curves, 9-tap gather, SDK `pow`. 256² tiles and 1080p. | Fast SIMD median ≤ 1.15×, each ≤ 1.3×. Guarded each ≤ 2×. |
| 2 | Scalar idioms on random data: `f32::max`, `clamp`, select, SDK `max`. | SDK forms ≤ 1.5×. Raw forms tracked, to see when Cranelift closes the hole. |
| 3 | Audio blocks: biquad and a 16-voice synth at 32, 64, 128, 512 frames, with subnormal input. | ≤ 1.5× at 64 and up. Subnormal run within 5% of the normal run. |
| 4 | Audio safety: counting allocator and a refused `memory.grow` across 100,000 blocks. | 0 allocations. Growth is refused. |
| 5 | Call overhead: empty dispatch and header decode. | ≤ 100 ns. |
| 6 | Cold and warm start: compile per MB, cached load, new instance, 30-module project open. | Cached load ≤ 1 ms, instance ≤ 50 µs. |
| 7 | Copy count: the data plane counts bytes copied per edge kind. Not a timing. | Exactly the table in section 3.2. |
| 8 | Interrupt: a memory-touching runaway and a register-only runaway on each engine and each OS. | Guarded: trap within 3 ticks. Fast: trap within 1 ms of the watchdog for the first, abandon path taken for the second, process alive. |
| 9 | Cancel latency while rendering a 4K frame in tiles. | p95 ≤ 10 ms. |
| 10 | Tile and thread invariance: 256², 64², bands, frame, and 1, 2, 4 threads. | Equal hashes. |
| 11 | Cross-machine determinism: kernel-suite hashes on x86-64, aarch64, headless Chromium and Firefox. | Equal hashes, any NaN equal to any NaN. |
| 12 | Shader passes on a software adapter per push and a real GPU nightly: validation time, pipeline creation time, pass time against the same shader unchecked. | Checks cost ≤ 10%. |
| 13 | Shader hang: a loop that runs to the budget in every pixel. | No device loss. Each submit ≤ 4 times the tile time target. |
| 14 | Shader against its Wasm twin, and across adapters. | Inside the section 9 tolerance. |
| 15 | Web: the kernel suite through the Worker glue in headless Chromium and Firefox, plus `terminate` latency. | ≤ 1.5× on SIMD kernels against native on the same runner. |
| 16 | wasmi replay: ratio and hash equality with Wasmtime. | Hashes equal. Ratio tracked only. |
| 17 | Native helper: round trip p50 and p99 over shared memory, copy count. | 0 copies. Latency tracked until a target is set. |
| 18 | Project of 200 effects from 30 modules: open time, peak memory, steady frame time against the same graph of host kernels. | Open ≤ 50 ms of plugin work. Memory inside the pool budget. |

## 13. Not verified

- **No browser, aarch64, Windows or macOS run.** Web speed figures are targets. Copy-on-write init, signal
  handling beside crash reporters, instantiation cost and the memory-protect interrupt are open there.
- **No GPU or native-helper measurement.** Loop budgets, tile timing, pipeline creation cost, the 10% check
  overhead, the GPU tolerance, helper round-trip latency and wake primitives are starting values.
- The memory-protect interrupt rests on four runs and on undocumented Wasmtime behaviour.
- Not measured: compile time on 4 cores, artifact hashing, JSON control cost, in-cache tile copy rate.
  Thread scaling beyond 2 threads was disturbed by other load.
- Not investigated: why auto-vectorised `simd128` made the original glow slower, and whether newer
  Cranelift lowers float compare-and-select without a branch.
- From memory or secondary sources: Resolve's OFX GPU properties, DCTL and Fuse details, wasmi's lack of a
  component API, TinyGo support, per-browser relaxed SIMD, `Worker.terminate` and AudioWorklet stop
  behaviour, phone memory limits, wasi-gfx status after 2024, software GPU adapters per OS, and the WebCLAP
  1.5× figure (the project's own, configuration unknown).

## 14. Sources

Local files (workspace-relative, see the header for `K/` and `WT/`):

- `plugins-home/docs/redesign/pair/cost.md:5-9,31` and `plugins-home/docs/redesign/pair/benchmark/` (the 8.3× run).
- `plugins-home/docs/redesign/performance.md:56,70,80,94,115`, `plugins-home/docs/redesign/SDK.md:48,105-118`.
- `plugins-home/docs/decisions/0002-portable-plugin-kit.md:214,216` and its "Engine choice" section.
- `plugins-home/docs/reference/designs/D-PERF.md:49-53` and findings F1 to F4.
- `plugins-home/docs/system/research/isolation-native.md`, sections 7 and 9.
- `K/crates/plugin-host/src/runtime/wasm.rs:23-25,134-135,270,274,295`, `K/crates/plugin-host/Cargo.toml:42`,
  `K/crates/plugin-wgpu/src/guard.rs:11,90`.
- `plugins-effectcraft/crates/gpu/src/context.rs:114`, `plugins-effectcraft/Cargo.toml:89,127`,
  `plugins-effectcraft/crates/plugin/src/wasm.rs:123`, and the wasmi lines listed in section 6.1.
- `WT/src/config.rs:425-429,640,776-791,840-862,1139,1158-1202,1613,1664,1771,1990-2033,2335-2347,2461,
  3360-3386,3476-3531`, `WT/src/runtime/memory.rs:800-836`, `WT/src/runtime/module.rs:471,503`,
  `WT/src/engine.rs:732`, `wasmtime-internal-cranelift-51.0.0/src/func_environ.rs:821-961`.
- Rust `library/stdarch/crates/core_arch/src/wasm32/memory.rs:31,57`.
- Scratch, not in any repo: `/tmp/claude-1000/craft-engine-perf/bench/` (`guest.rs`, `src/main.rs`,
  `src/bin/poison.rs`, `out/*.tsv`, `out/*.wat`) and `/tmp/claude-1000/craft-engine-perf/wasmi-bench/`.

Web sources are linked inline at the claim they support.
