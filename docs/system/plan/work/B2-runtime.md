# B2 · Runtime decision probes

13 December 2026 · [Per-process measurements and output digests](B2-runtime.tsv) ·
[Planning objections X3, X4, X10 and X23](../LEDGER.md)

| Question | Result against the requested gate | First-unit consequence |
|---|---|---|
| G1 · Tile-local graph | **FAIL** · 1.707× native full-frame fused, gate ≤1.30× | Prefer fused host recipes or custom kernels for this class of graph. Preserve tile-local execution where it meets the same gate. |
| G2 · Cold compilation | **PASS** · 38.557 ms p95, gate <150 ms | The tested workload can start without a disk snapshot cache. |
| G3 · Live audio | **FAIL** · 17.564 µs p99.9 passes the <20 µs gate, 2,870.101 µs max fails the <100 µs gate | Keep live audio gated on the real-time qualification. |
| G4 · Bit equality and NaN | **PASS** · zero differences for finite outputs. **FAIL** · 126.6% canonicalization overhead, gate ≤5% | Validate finite outputs at publication. Raw NaN payloads cannot enter bit-exact replay comparisons. |
| G5 · Fuel determinism | **FAIL** across CoW variants · 65,538 fuel difference at instantiation. **PASS** within a fixed CoW setting across allocators · zero difference | Use a fixed replay profile with CoW off. Cross-target replay still needs a run on another architecture. |

## Protocol and provenance

**measured.** archbox, Intel Core i5-8350U, four cores/eight logical CPUs,
7,784 MiB RAM, Linux 7.3.6-arch1-2 x86-64, 4 KiB pages, intel_pstate
powersave. Rust 1.99.1, LLVM 23.1.1, Wasmtime 51.0.0 with Cranelift 0.138.0,
wasmi 2.0.6. All runs launched with `taskset -c 6`.
G3's glow worker runs on CPU 2, the SMT sibling of CPU 6, and its clock
monitor runs on CPU 0. G1's epoch ticker inherits CPU 6. Other work continued.
The TSV gives before/after Linux 1-, 5- and 15-minute loads. Each short timed
variant has 41 repetitions in each of three fresh processes. G1 and G4
discard five explicitly identified warm-up rounds. G2 measures the first
compile in each process and uses a freshly constructed same-profile engine
for every subsequent compile. G5 uses fresh Stores and instances every
round. G3 has three 60-second windows.

Short timings are elapsed wall nanoseconds. Variant order rotates and
reverses where setup allows. Ratios use the median of paired same-round
ratios. Other percentiles use nearest rank, with ordinary median in the
TSV's median column. All scored samples count. Correctness checks run
before timings are emitted. Digests use byte-wise FNV-1a 64 over
little-endian bytes. G4's deliberately divergent NaN payload rows and G1's
broken halo control have blank timing fields. G3 digest lengths can differ
when wakes coalesce, so the pooled rows refer to process rows with verified
prefix digests.

**probe-old.** W09 supplied the full-frame graph and kernel, the 2.369×
full-frame ratio, and the 1.212× Wasm/native comparison for a single
already-resident glow tile. This report uses fresh distributions. H1
supplied the fuel/CoW documentation finding.
[W09 measurements](W09-runtime.md) · [H1 citation check](H1-runtime-citations.md)

## G1 · Graph tiling and host fusion

**measured.** One 1,920 × 1,080 RGBA f32 output, with a seeded input and a
one-pixel outside border. The W09 glow subtracts 1 and keeps positive
highlights, sums a 3 × 3 box in row order, scales by 1/9 and 0.57, adds to
the center and restores alpha. All six rows have digest
`4c23257fef44ee84`. Every frame was also compared byte for byte.
The three tile paths use 256 × 256 interior tiles with a one-pixel
halo, smaller right and bottom tiles, and no dummy output pixels.

| Path | Median ms | p10–p90 ms | Paired ratio to native full frame |
|---|---:|---:|---:|
| Native fused, full frame | 11.359 | 11.208–12.329 | 1.000× |
| Host graph, full-frame passes | 27.145 | 26.605–30.636 | 2.389× |
| Host graph, tile-local passes | 19.369 | 18.482–25.536 | 1.707× |
| Host fused recipe, tiled | 12.444 | 12.286–13.632 | 1.094× |
| Guarded Wasm, tiled kernel | 20.830 | 20.626–22.446 | 1.839× |
| Guarded Wasm, tiled with staging | 28.993 | 28.314–33.821 | 2.544× |

The full-frame graph times W09's fixed validation and all three passes.
The tile graph runs the same three passes with two reusable buffers
totaling 2,113,600 bytes at a full tile. The source and destination are
strided frame views. That working set exceeds one core's L2 and fits the
shared 6 MiB L3 by capacity. Cache residency was unmeasured. The fused
host recipe is a direct native tile loop. The W09 native control is one
full-frame fused loop. The Wasm path reuses a guarded instance and calls
one simd128 kernel per tile. Its kernel row sums the timed typed calls.
Its staged row also includes copying prepacked tile input into linear
memory and scattering output rows to the frame. Source prepacking,
allocation, compilation, app dispatch and verification are outside those
timings. All paths cover the same 2,073,600 output pixels.

**measured · halo control.** A 521 × 519 input with impulses at a horizontal
and a vertical tile seam exercises a radius-two blur through the same tile
graph executor. Halo two matches full-frame fusion (`4af2a376e3f265df`).
Halo one clamps the missing sample at the tile boundary and changes **1,039**
edge pixels (`9e6716350ceb3ea2`). The probe checks both seam directions
and checks that differences are confined to edge bands before timing any
G1 path.

**hypothesis.** The 2.37× ratio depends on full-frame traversal. Tile-local
chaining is 0.929× the guarded Wasm kernel for this fixture, yet is
1.556× the same-tile native fused loop. Tiling alone falls short
of the 1.30× decision gate under either native denominator. Carry the exact
halo through graph validation and price fusion or a custom kernel for the
first glow-class path. [Compute §14](../../compute.md#14-performance-contract)

## G4 · Finite bits and NaN payloads

**measured.** The same core Wasm module ran with Cranelift canonicalization
off and on, and with wasmi eager validation and strict SIMD. Each of
12 exports processed 1,000,000 input lanes per engine per process. The
fixture crosses 24 special values, including signed zero, infinities,
subnormals, quiet and signaling NaN payloads, then adds deterministic random
bit patterns and explicit zero divisors. Operations cover scalar and
simd128 add, multiply, divide, strict min/max and square root. Controls
check signed-zero min/max, signed infinity from division, and NaN from
zero divided by zero and square root of a negative number.

The comparison normalizes only NaNs to positive canonical `0x7fc00000`.
**Zero** lane differences remained across engines and scalar/SIMD forms,
including signed zeros and infinities. The raw digest differed for
**12 of 12** operations between canonicalization off and on. For strict
SIMD min, all three engines had 254,883 NaN lanes. The raw Wasmtime-off,
Wasmtime-on and wasmi digests were `cba877b7819d5844`,
`7823de8ee5b963c4` and `91ee808c09b3a7e4`. The canonicalized digest
for all three was `7823de8ee5b963c4`. The TSV includes every raw and
projected digest and the counts of canonical NaNs and infinities.

On one warmed 256 × 256 glow tile, the median was 658.110 µs with
canonicalization off and 1,489.740 µs with it on. Paired median on/off was
**2.266×**. The epoch guard was compiled in both cases with no ticks
during this cost comparison. The already-resident tile matched the native
control in both variants throughout. Canonicalization exceeds the allowed
5% overhead on this kernel.

**hypothesis.** Use the finite-output validation in engine §8.6 to
interpret the D3 bit promise. Keep the cross-engine audio agreement rule
and test additional architectures before broadening the claim. The probe
covers a subset of operations. [Engine validation and replay](../../engine.md)

## G5 · Fuel at instantiation and on the first call

**measured.** One module and two fixed first-call inputs from W09, with a
64 KiB nonzero active data segment and 4 MiB fixed linear memory. Each
fresh Store receives the same fuel. The harness records fuel immediately
after instantiation and after executing the same export. It checks the
initial bytes, zero-fill and live mapping in a separate preflight, then
checks each returned value. CoW on gave a private Wasmtime memfd mapping
and CoW off gave anonymous mappings on both allocators. All counts below
were identical across 123 repetitions per configuration and call input.

| CoW | Allocator | Instantiate | First read | Read + dirty 1,023 pages |
|---|---|---:|---:|---:|
| Off | On demand | 65,538 | 8 | 14,229 |
| Off | Pooling | 65,538 | 8 | 14,229 |
| On | On demand | 0 | 8 | 14,229 |
| On | Pooling | 0 | 8 | 14,229 |

Call columns exclude instantiation. For the read, the total was 65,546
with CoW off and 8 with it on. The dirty case returned the same value,
112, and totals were 79,767 and 14,229. The pooled and on-demand
measurements expose the same metering with the same CoW setting. The TSV
adds elapsed instantiation plus first call, with Store creation and
teardown outside the interval.

**hypothesis.** Use `memory_init_cow(false)` for the deterministic replay
profile and include instantiation when specifying its fuel budget. This
supports X4's concern with a concrete same-machine counterexample. Keep
the X3 isolation decision tied to identical admitted authority. CoW
settings still change initialization fuel when pooling is enabled.
[D115–D117](../../decisions.md)

## G2 · Cold compile and in-memory authenticated load

**measured.** The stripped 243,549-byte Rust guest exports 17 image kernels
covering blur, unsharp, Sobel, warp, chroma key, vignette, compositing, a
33³ trilinear color LUT and eight grade profiles. Its Wasm code section is
27,657 bytes and its data section is 215,633 bytes. The serialized module
is 299,016 bytes. The fixture is data-heavy. For every timed compilation
and deserialization the harness runs all 17 exports and compares each
output against native Rust on the same input.

| Operation | Median ms | p95 ms |
|---|---:|---:|
| Compile from Wasm | 23.997 | 38.557 |
| Deserialize in memory | 0.190 | 0.307 |
| HMAC-SHA-256 | 1.385 | 1.666 |
| Authentication plus deserialization | 1.575 | 1.975 |

The compile column times `Module::new` with resident source, serial
Cranelift, fresh Engine per compile and no Wasmtime disk cache. The first
compiles were 33.914, 24.080, 23.697 ms. Authentication is HMAC-SHA-256, with cached
`sha2` 0.10.9, a synthetic key and a context carrying the guest SHA-256
and a fixed compatibility identifier. The harness checks an HMAC known
answer and checks that independently changing the context or the message
changes the tag. It authenticates the exact in-process serialized bytes
before timing `Module::deserialize` against the same engine. All
intervals exclude serialization, disk reads, snapshot copying, key lookup,
instantiation and post-load verification. Combined time sums the two
paired phases.

**hypothesis.** The measured p95 permits leaving disk snapshots out of the
first kit unit for this fixture. Code-heavy packages and projects opening
several distinct plugins still need their own measurements. Disk reuse
will require immutable authenticated snapshots and the failure controls
in D116. [Engine §5.3](../../engine.md#53-the-on-disk-code-cache)

## G3 · Epochs under audio and glow load

**measured.** A stateful 64-frame stereo biquad at 48 kHz with resident
buffers, 45,000 nominal slots per 60-second process window. A Linux
monotonic timerfd issues releases at 1,333,333 ns intervals. When Linux
coalesces expirations, the harness records skipped slots and processes the
most recent slot. A second thread continuously computes 256² Wasm glow on
the same physical core. The shared engine ticks at a 1 ms target on a
third logical CPU. The monitor reads the audio thread CPU clock, signals
the active call generation at 20 ms, and the epoch callback continues on
ordinary ticks and traps on that signal. The host rechecks CPU consumption
and the signal on return. Each process ran an independently stopped
spinning guest before timing. All completed biquad blocks matched the
native stateful trace byte for byte.

| Window | Completed blocks | Skipped releases | Block p99 µs | Block p99.9 µs | Block max µs | Release-to-completion p99.9 µs | Release-to-completion max µs |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 44,570 | 430 | 10.362 | 17.428 | 84.823 | 1,258.715 | 1,380.611 |
| 2 | 44,621 | 379 | 10.260 | 17.426 | 2,858.324 | 1,163.849 | 4,043.348 |
| 3 | 44,540 | 460 | 10.641 | 18.094 | 2,870.101 | 1,238.933 | 3,388.865 |
| Pooled | 133,731 | 1,269 | 10.410 | 17.564 | 2,870.101 | 1,237.088 | 4,043.348 |

Block times include input staging, CPU clock and generation operations,
the typed call, output staging and finite validation. Release-to-completion
adds the Linux dispatch delay. Missed wakes have no call timings. There
were 1,269 coalesced slots of 135,000 scheduled, 16
late release-to-completion observations and 2 calls over one
block period. The 20 ms spin stop consumed 21.545–21.971 ms of thread CPU
across the three controls and took 21.725–22.143 ms elapsed.

**hypothesis.** The worst block time is the observed upper bound for these
samples under a shared non-real-time Linux scheduler. The live path still
needs a real device callback, page locking, real-time priority, host mixing
and stop-tail evidence. The call budget and delivered cadence both matter.
[Engine §11.6](../../engine.md#116-live-audio-timing)

## Reproduction and artifact identity

Scratch root `/home/ash/.cache/craft-plan/B2/`. The commands below use the
local registry and installed wasm32-unknown-unknown target. Runs are CPU
design probes on a shared laptop. GPU, browser and app integration remain
outside the evidence. The reports are the only repository changes.

```sh
set -e
cd /home/ash/.cache/craft-plan/B2
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
mkdir -p "$TMPDIR" replay/final replay/audio-rebuild
sha256sum -c final/sources.sha256
sha256sum -c final/binaries.sha256
for guest in b2_guest audio_guest suite_guest; do
  rustc --edition=2024 --target wasm32-unknown-unknown --crate-type=cdylib \
    -O -C panic=abort -C strip=symbols -C target-feature=+simd128 \
    "$guest.rs" -o "replay/$guest.wasm"
  cmp "$guest.wasm" "replay/$guest.wasm"
done
rustc --edition=2024 --target wasm32-unknown-unknown --crate-type=cdylib \
  -O -C panic=abort -C strip=symbols -C link-arg=-zstack-size=0 \
  -C link-arg=--global-base=4096 -C link-arg=--initial-memory=4194304 \
  -C link-arg=--max-memory=4194304 fresh.rs -o replay/fresh.wasm
cmp fresh.wasm replay/fresh.wasm
(cd replay && python3 ../make_fp_guest.py)
cmp fp_guest.wasm replay/fp_guest.wasm
timeout 880 cargo build --offline -j 2 --release --locked
cp target/release/w09 replay/final/b2
cp *.rs *.wasm Cargo.toml Cargo.lock replay/audio-rebuild/
cp first-builds/{Cargo.toml,Cargo.lock,main.rs,cold.rs,audio.rs} replay/audio-rebuild/
(cd replay/audio-rebuild && timeout 880 cargo build --offline -j 2 --release --locked)
cp target/release/w09 replay/b2-g3
cmp final/b2 replay/final/b2
cmp b2-g3 replay/b2-g3
for test in G1 G4 G5 G2 G3; do
  bin=final/b2
  log_prefix="replay/final/${test,,}"
  if [ "$test" = G3 ]; then
    bin=b2-g3
    log_prefix="replay/g3"
  fi
  for pass in 1 2 3; do
    timeout 880 taskset -c 6 "$bin" "$test" "$pass" \
      >"$log_prefix-$pass.raw" 2>"$log_prefix-$pass.log"
  done
done
python3 summarize.py >replay/B2-runtime.tsv 2>replay/summary.log
cmp B2-runtime.tsv replay/B2-runtime.tsv
```

The timing loop uses the measured binaries. Both host binaries and all
five guests rebuilt byte for byte. The summarizer reads the retained raw
files and rebuilds the published table. Use `final/g{1,2,4,5}-[123].{raw,log}`
and `g3-[123].{raw,log}` for the measured distributions. Initial
development runs used the top-level G1, G4, G5 and G2 binaries and are
retained separately. They had the same verdicts. The scored G2 build
added fresh engines and included the first compile in each process.
G3 uses the source snapshot in first-builds for the files later edited.
The retained `summary.log` includes paired ratio intervals and
`final/sources.sha256` gives all source and lockfile hashes.

SHA-256 of the measured host binaries and their guests

```text
c43054d934db91b7c39d9d26cc8d253ee2f6b307f4ee350d8451b6a03d376f73  final/b2
635aa5d87e19444da7cd047590dd9f9db1850848fae0bbfc40c670a4f09717aa  b2-g3
dafc24912f6afd0e942b5adfd0bb3aec6a008adf021a2d861e7dcaf4e47d65d2  audio_guest.wasm
a04d50e180866e434a0a3d153b5d49c80ad2ac9c1c2b27dd133603594bcb6afc  b2_guest.wasm
c1f37262f1c1512297a7ea3a3d2c21e3b81f9ef84cd2b331e5777c4413caf0aa  fp_guest.wasm
701b7eb62ff0f46ae3f91eff1b5475990f209ae5dd08528cc01e618eeb258bc3  suite_guest.wasm
c26429a99cabe343b195e9114d5ccb3841d4d04838e850dd54e8644b124359a0  fresh.wasm
```

Source SHA-256, paths relative to the scratch root

```text
e88ec4312f09c6dfe4326d2ff61f9ec67dafa494d5fcab75b7aaa91b5ef17733  audio.rs
6ef5f6eeefa78ea0a21689b667160ad9d0b0ca5b091318fb285cb1add4f9f341  audio_guest.rs
3ca1d3df1152206315f697d9fc3649069eeda90768dbad00983ac82186ce02ea  b2_guest.rs
b35186bf35452ef95c00ae4009130bc9bbb86c48f079bbc82eee6dbb65aa906e  biquad.rs
f4311f5bb3270ff5fc25c6b178c4168e370210486f3af3d4f7fa23b9efaf29e1  cold.rs
4dec24166af11c08b5801438b088f7a3533af580e20f2030cbfc28ea49ff9b86  float.rs
962bf4d5d4c74a6a56e9d360a9af348524dc840fbca722bdd74850f90a5e150e  fresh.rs
00f0f6cc7c32d201fbae32783f0e28bec624d0731fcf2283d2899ef871f93751  fuel.rs
dc73035a55e6f73d81e7a3edd44c70bd10246ee88de4fd9bb6e9c5398c37ba9f  graph.rs
a1cf2f14dbcd760c0abdbd41247278969f51f72de663dacbb9bf609a2ce14d67  kernel.rs
b106dd431bf9ba75fb03a7945183e8dc24319f3eda10f32b194a10d2f68e6690  main.rs
c08d4bd621468294ca47f57dc8a5562680ba5cf7a45a09ab7d89245ac2bfd856  pixels.rs
ab108756ca04a89677bc2dd24811d35902c567a531fba1ff2c1f95d3771f89f8  runtime.rs
034268ee234a74297fb382a0ed49b593462401fd7f7ed625400ab12a174b805a  suite.rs
5072a1ce2dbf73650956f9d3458ee56bf3099b2ba51f625b3455048e96e07e54  suite_guest.rs
f0c356399eb6c3270e03ac1d5a0c4059fe4cbac81ec48f6c215a272ec1850e79  tiled.rs
be26b927c0934cc96fd496f1722abe76fddbbf475a299f6117abd120cec8be43  Cargo.toml
fe6ea7ca7695ab1fd175757976f3d4fd78c12d1fbda528f4b9b38b197c7190be  Cargo.lock
b78f4d82c7eeeedfc509546d8ac969441811f91b43b82fc56bd96f296dac197f  make_fp_guest.py
9742956f8c3cdf6f47ce358a85497ce5d0d5e5c620140bab258d0923acdeac55  summarize.py
be26b927c0934cc96fd496f1722abe76fddbbf475a299f6117abd120cec8be43  first-builds/Cargo.toml
fe6ea7ca7695ab1fd175757976f3d4fd78c12d1fbda528f4b9b38b197c7190be  first-builds/Cargo.lock
b106dd431bf9ba75fb03a7945183e8dc24319f3eda10f32b194a10d2f68e6690  first-builds/main.rs
1bf400481da6388edb1ab20dda92cee25dc7e86d0e8eeaddace020247115db55  first-builds/cold.rs
4e7f4059295bc6bb912f0f1be59bb70e0b6c733c268b3c36c8ff4d431e1c313c  first-builds/audio.rs
```
