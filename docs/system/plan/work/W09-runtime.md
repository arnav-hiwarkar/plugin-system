# W09 · Runtime decisions on one CPU

13 December 2026 · Planning probes only. No app, kit or policy change.

**measured** on archbox, Linux 7.3.6-arch1-2 x86-64, i5-8350U (4 cores,
8 logical CPUs), 7,784 MiB RAM, intel_pstate powersave. Pinned to logical CPU
6, sharing a physical core with CPU 2. Other work continued. Rust and Cargo
1.99.1, LLVM 23.1.1. See [commands and hashes](#reproduction-and-artifact-identity)
for every measurement, [per-process data](W09-runtime.tsv) for the sample
counts, digests, quantiles and load. The first three processes put glow and
staging close to their limits, so six more were run with unchanged binaries.
All nine count. Decisions below apply the specified thresholds to pooled data.

**probe-old** [Earlier engine timings](../../research/engine-perf.md) and
[the recheck](../../research/performance-review.md) motivated these tests.
The old scalar build, small startup fixture and estimated copy costs are
excluded from these samples. See [W07 §2](W07-challenge.md#2-runtime-choices)
and [objections X3 and X4](../LEDGER.md).

## M1 · Fuel versus epoch, X4

**measured · PASS on all five** at fuel/epoch ≤ 1.05. The slowest relative
result was glow at 1.03568×. Its ratio of separate medians also passes at
1.03479×. Every process passed by paired median, although some individual
rounds exceeded the limit. Times are medians in ns. The interval is p10–p90
of paired ratios.

| Kernel | Native | No checks | Epoch | Fuel | Fuel/epoch | p10–p90 | Gate |
|---|---:|---:|---:|---:|---:|---:|---|
| SIMD glow | 383,979 | 403,528 | 462,642 | 478,739 | 1.03568 | 0.970–1.118 | PASS |
| SIMD box | 209,660 | 222,687 | 339,136 | 251,571 | 0.74174 | 0.690–0.847 | PASS |
| 1D LUT | 899,335 | 670,802 | 689,987 | 696,320 | 1.00670 | 0.962–1.057 | PASS |
| Stereo biquad | 277.20 | 320.20 | 415.06 | 417.40 | 0.99952 | 0.975–1.025 | PASS |
| Scalar branches | 543,402 | 487,576 | 520,524 | 486,783 | 0.92880 | 0.877–0.988 | PASS |

**hypothesis** Use pinned Wasmtime with fuel for the first replay proof.
The timing gate supports deferring wasmi there. An independent evaluator
could still detect engine-specific divergences. Test capture parity, fuel
exhaustion, migration bounds and interruption before changing the
[replay contract](../../engine.md). No live execution policy change follows.

## M2 · Fresh instance per tile, X3

**measured · On-demand FAIL, pooling PASS** for one small first call.
The module declares 4 MiB initial and maximum memory with a single 64 KiB
active data segment. A 3,840 × 2,160 frame needs ceil(3840/256) ×
ceil(2160/256) = 135 tiles. The 5% limit on 41.7 ms at 24 fps is 2.085 ms,
or 15.444 µs per lifecycle. Projected serial time is 135 × median.
These columns exclude tile processing and scheduling.

| CoW allocator and call | Median µs | p10–p90 µs | Projected ms | Frame share | Gate |
|---|---:|---:|---:|---:|---|
| On-demand, first | 21.643 | 20.679–24.454 | 2.922 | 7.01% | FAIL |
| Pool, first | 11.100 | 10.893–12.170 | 1.499 | 3.59% | PASS |
| On-demand, dirty pages | 1,575.223 | 1,527.781–1,755.662 | 212.655 | 509.96% | FAIL |
| Pool, dirty pages | 1,547.133 | 1,505.950–1,722.740 | 208.863 | 500.87% | FAIL |

**hypothesis** Treat tile, time and channel as work coordinates only when
the admitted input scope really is identical. If the grant narrows, keep a
fresh instance. A pooling allocator meets the small-call threshold while
preserving that boundary. The dirty-page stress case shows why actual
first-touch costs still need measuring with the intended buffers. It does
not estimate normal tile work or imply that a used instance can be shared.

## M3 · Tile staging

**measured · PASS, marginal** at copies/kernel ≤ 25%. Input is 1,183,744
bytes and output 1,048,576 bytes. Paired median copies/kernel was **24.116%**
(p10–p90 21.258–43.704%). The ratio of separate medians was 24.573%.
Copies took **19.430%** of the three phases combined. The denominator for
the decision is the guarded kernel during this same staging run.

| Phase | Median ns | p10–p90 ns |
|---|---:|---:|
| Host to guest | 53,654 | 44,918–131,255 |
| Guest to host | 50,386 | 43,849–78,439 |
| Copies together | 106,626 | 90,286–201,233 |
| Epoch glow | 433,916 | 410,378–482,491 |
| Sum | 546,964 | 505,634–656,116 |

**hypothesis** Staging clears the first-proof threshold by less than one
percentage point. Four of nine process medians exceeded it. Keep the
[lease design](../../research/engine-perf.md#3-zero-copy-data-movement)
available and repeat on real producer and consumer buffers before committing
to staging. This probe measures no speedup from lending.

## M4 · Interactive use

**measured · wasmi FAIL on both.** M4 had no explicit numerical limit in
the brief. This screen uses the proposed `bench.guarded` limits in
[compute §14](../../compute.md#14-performance-contract) against native.
M1 supplies the paired native and epoch rows in the TSV. Cells show median
ns and median paired multiple of native.

| Kernel | Limit | Native ns | Wasmtime epoch | wasmi | wasmi with fuel |
|---|---:|---:|---|---|---|
| Glow | 2× | 383,979 | 462,642 · 1.212× PASS | 5,566,694 · 14.793× FAIL | 5,702,994 · 15.102× FAIL |
| Biquad | 1.5× | 277.20 | 415.06 · 1.492× PASS | 1,989.10 · 7.088× FAIL | 2,014.38 · 7.265× FAIL |

**hypothesis** Keep wasmi off these interactive paths. A single small audio
block has a low absolute cost, so this result cannot exclude every light
interactive workload. Epoch audio is close to its gate, with p90 at 1.551×
and two process medians over 1.5×. This is no real-time qualification.

## M5 · Host graph

**measured · PASS** for planning and validation against 2.085 ms, the
same 5% frame limit. The request covers 1,920 × 1,080 pixels.

| Path | Median ns | p10–p90 ns |
|---|---:|---:|
| Plan and validate | 9.004 | 8.968–10.115 |
| Plan, validate and run three passes | 26,932,785 | 26,386,905–31,644,042 |
| Direct fused loop | 11,367,143 | 11,201,094–12,905,336 |

**hypothesis** No plan cache is required by this fixed graph. Planning
used 0.0000216% of the frame budget. The whole graph took 2.369× the
fused loop. Evaluate fusion before caching this tiny plan. General graphs
and complete host validation could have different costs.

## Noise and limits

**measured** Linux load averages (1, 5, 15 minutes) surround each process.
The final columns show paired medians for the closest decisions.

| Pass | Before | After | Glow fuel/epoch | Copies/kernel | Biquad epoch/native |
|---:|---|---|---:|---:|---:|
| 1 | 3.63,5.38,3.40 | 3.46,5.29,3.39 | 1.03869 | 28.803% | 1.46955 |
| 2 | 3.46,5.29,3.39 | 3.69,5.28,3.41 | 1.03596 | 25.205% | 1.49226 |
| 3 | 3.69,5.28,3.41 | 3.88,5.29,3.43 | 1.04821 | 23.630% | 1.49063 |
| 4 | 4.83,5.45,3.50 | 4.24,5.30,3.47 | 1.03735 | 21.888% | 1.49287 |
| 5 | 4.24,5.30,3.47 | 4.06,5.24,3.46 | 1.03735 | 24.272% | 1.50377 |
| 6 | 4.06,5.24,3.46 | 3.59,5.10,3.43 | 1.03018 | 25.166% | 1.49126 |
| 7 | 3.59,5.10,3.43 | 3.38,5.03,3.42 | 1.03147 | 22.808% | 1.49945 |
| 8 | 3.38,5.03,3.42 | 3.19,4.97,3.41 | 1.03694 | 22.631% | 1.48307 |
| 9 | 3.19,4.97,3.41 | 2.85,4.84,3.38 | 1.03179 | 25.911% | 1.51203 |

**hypothesis** These are warm microbenchmarks on one shared computer with
variable frequency and uncontrolled sibling activity. They do not establish
app throughput, cross-machine determinism, GPU or browser behavior.
Frame projections use one serial worker. No production plugin was loaded.

## Measurement protocol

**measured** on 13 December 2026. All tables use the release commands below.
The [TSV](W09-runtime.tsv) gives each process separately. Each row has 41 samples
after 5 warm-ups. Each summary pools the 369 samples from 9 fresh processes.
Times are wall-clock nanoseconds per call from Rust `Instant`. Quantiles select
sorted index floor((n − 1) × p). No outliers removed. Ratios pair the same
round in the same process before taking the median, following
[compute §14](../../compute.md#14-performance-contract). The median of paired
ratios need not equal the ratio of medians. Variant order rotates and reverses.
The stages of one copy experiment necessarily stay in order.

The harness checks every warm-up and recorded sample before emitting any time
for it. It compares the entire result byte for byte and also computes a digest
from each buffer separately. The digest starts at `cbf29ce484222325`, XORs
each little-endian 64-bit word (zero-pad the last), then multiplies by
`100000001b3` in hex modulo 2⁶⁴. This is a quick identity check. SHA-256
below identifies the binaries. The summarizer rejects divergent digests for
the same fixture across tests or processes. Checks, hashing and logging are
outside the intervals. For batched identical audio calls the final block is
checked. Every fresh-instance return in a batch is checked.

- **M1 and M4.** One Rust kernel source, explicit SSE and simd128 operations
  for the image filters. Deterministic xorshift32 input, seed `1234abcd` hex,
  RGB in [0, 2), alpha in [0, 1). The 256² glow gathers a 3×3 neighborhood,
  sums positive excess above 1 in row order, multiplies by 1/9 then 0.57,
  adds the center and restores alpha. Box averages all four lanes. The
  1D curve linearly interpolates 1,024 quadratic entries per RGB channel.
  The scalar recurrence selects among three integer updates over 65,536
  records. The 64-frame stereo f32 biquad resets each block and runs 512
  times per sample. Other kernels run once. Data already reside in the
  appropriate memory. Time includes the typed call. No host imports.
- **Engine settings.** Wasmtime 51.0.0 with Cranelift 0.138.0 Speed, SIMD,
  no relaxed SIMD, no compiler inlining, fixed 4 GiB reservation, 256 KiB
  Wasm stack and CoW initialization. The three modes are neither guard,
  epoch only, fuel only. Epoch has a non-expiring deadline during the
  sample. Fuel is provisioned outside timing and verified to decrease.
  The build enables pooling for M2 and omits parallel compilation.
  wasmi 2.0.6 uses eager compilation with validation and SIMD, with and
  without fuel. Both engines execute the same module. These are isolated
  execution costs, without a ticker, interruption, fuel refill, dispatch
  protocol, compilation or admission checks. The unguarded case is a
  control only. [D115](../../engine.md#54-guarded-wasmtime) still applies.
- **M2.** Precompile and prelink once per allocator. Each iteration creates
  a Store, sets the epoch deadline, calls `InstancePre::instantiate`, resolves
  and calls the typed export, then drops the Store to release the instance.
  Both use CoW. The harness checks the live private memfd mapping, initial
  bytes and memory size. Pool capacity is two, decommit batch one, serial
  checkout. The first call reads one image byte, 32 lifecycles per sample.
  A separate sensitivity case reads then writes the first byte of each
  of 1,023 pages of 4 KiB, skipping the null page. One lifecycle per sample.
  A native byte array supplies the expected returned sum for each case.
- **M3.** Reuse one warm epoch instance. Time `Memory::write` of 272² × 16
  bytes, the M1 glow, and `Memory::read` of 256² × 16 bytes separately.
  The required staging input includes eight pixels on each side even
  though this kernel reads only one. Check the whole staged input and
  returned tile. The copy and sum rows add the paired phase times. Each
  phase carries the final result digest. No conversion, scan, allocation,
  GPU transfer or neighboring producer is charged.
- **M5.** A fixed three-node Rust planner checks dimensions, node order,
  edges, parameters and scratch budget. It rejects a forward edge, NaN,
  insufficient space, wrong height and unknown operation. Batch 4,096
  opaque requests for planning alone. Compare the last plan to the one
  revalidated for the timed graph. Execute highlights, box and add using
  two reusable intermediates. Compare both this output and direct fused
  native output to a guarded Wasm full-frame result. The plan row carries
  that verified output digest. No parsing, general DAG optimization, per-pixel
  validation or app scheduling is modeled.

## Reproduction and artifact identity

All paths below are under `/home/ash/.cache/craft-plan/W09/`. The files
remain local. Run on the same Linux host with the cached registry and
installed wasm32-unknown-unknown target. The harness checks for Linux memfd
backing. The raw files keep pass, round (zero-based within a pass), elapsed
batch nanoseconds, batch length and digest. Pass is encoded in the filename.

```sh
set -e
cd /home/ash/.cache/craft-plan/W09
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
mkdir -p "$TMPDIR"
date -u
uname -srnm
lscpu
getconf PAGESIZE
free -m
cat /sys/devices/system/cpu/cpu6/{cpufreq/scaling_driver,cpufreq/scaling_governor,topology/thread_siblings_list}
rustc -Vv
cargo -V
rustc --edition=2024 --target wasm32-unknown-unknown --crate-type=cdylib -O -C panic=abort -C strip=symbols -C target-feature=+simd128 guest.rs -o guest.wasm
rustc --edition=2024 --target wasm32-unknown-unknown --crate-type=cdylib -O -C panic=abort -C strip=symbols -C link-arg=-zstack-size=0 -C link-arg=--global-base=4096 -C link-arg=--initial-memory=4194304 -C link-arg=--max-memory=4194304 fresh.rs -o fresh.wasm
od -tx1 -j 602 -N 17 fresh.wasm
timeout 880 cargo build --offline -j 2 --release --locked
rustc --edition 2024 -O -D warnings summary.rs -o summary
sha256sum *.rs Cargo.* *.wasm summary target/release/w09
for pass in 1 2 3 4 5 6 7 8 9
do
  timeout 880 taskset -c 6 target/release/w09 "$pass" >"run$pass.raw" 2>"run$pass.log"
done
cat run{1..9}.log
./summary >W09-runtime.tsv 2>combined.log
cat combined.log
```

SHA-256 from the command above

```text
962bf4d5d4c74a6a56e9d360a9af348524dc840fbca722bdd74850f90a5e150e  fresh.rs
dc73035a55e6f73d81e7a3edd44c70bd10246ee88de4fd9bb6e9c5398c37ba9f  graph.rs
a649a0e31cdf6fc0e274a20929d3124a2757108aa8600504d96ff475c1265ca8  guest.rs
a3b8e65039efb776c3614f3bb6af7b1a733af2608648336f48dbf14fa962de1e  host.rs
a1cf2f14dbcd760c0abdbd41247278969f51f72de663dacbb9bf609a2ce14d67  kernel.rs
7c4ad65d441316638fdb2aaca2ff7ea7121e630184a2a0574f176d389ac2567c  main.rs
74c3f17ceddfa142bf32029d7ad243934fc94ea36fec714df576153ec3348608  summary.rs
968508b139a2f74c17968acbc0d4a3f849c434045ecb9f924345cbe5ceeed7c0  Cargo.lock
b61f922154049b80afbfaaee4c36aae073666b63b5665a16775d85db5fc2cee9  Cargo.toml
c26429a99cabe343b195e9114d5ccb3841d4d04838e850dd54e8644b124359a0  fresh.wasm
0820c51d2649f52272e458974eca2ba968acb699f4d8cfc03a8e1e1c7bd1d8a7  guest.wasm
f266110a8d1b6e6c5007b7cb592ff2c1c87255ebe133a16ae543ff848c057ae8  summary
7847d213e012e41293c9c39e72a04960926beb74c4c031f7495e7202fcebae44  target/release/w09
```
