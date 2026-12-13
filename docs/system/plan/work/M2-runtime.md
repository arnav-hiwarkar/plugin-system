# M2 · 4K PNG decoding and Provider reads

13 December 2026 UTC · [Process medians, paired ratios, memory and digests](M2-runtime.tsv)

**G6 · Keep Wasm eligible under X61.** Guarded Wasm with both copies took
**1.393×** native time for the noisy gradient and **2.142×** for the flat
graphic. Neither exceeded the 3× trigger in any process median. These results
give no reason to require fuzzed safe Rust for all large PNGs. A median of
225 ms for one noisy frame still matters for interactive use.

**G7 · Keep batching optional under D184.** One JSON read took **0.501 µs**.
Fifteen independent reads in one import gave a **1.228×** speedup. Both
are below the respective 10 µs and 5× triggers in every process. Keep
one budget charge and one ordered answer per ticket either way. Revisit
the default if a real app queue makes separate reads expensive.

These are planning recommendations. The thresholds are from the M2 brief.
The probes run outside the apps. The clean kit at `7c9c70be34e1:crates`
has only `ext-core` and `ext-store`. Chapter and study lines below refer
to plugins-home `739e83d76885`.

## G6 · Measured

| 3,840 × 2,160 RGBA8 | Native ms/decode | Wasm ms/decode | Paired Wasm/native | Peak guest memory |
|---|---:|---:|---:|---:|
| Gradient plus noise | 160.955 | 225.062 | 1.393× | 56,950,784 bytes (54.3125 MiB) |
| Flat graphic | 8.155 | 17.456 | 2.142× | 34,930,688 bytes (33.3125 MiB) |

**Rejection and equality.** Before scoring each class, both paths rejected
a PNG cut in half. Native output for each seed matched the original pixels.
The guest then had to reproduce both. Each round switched seeds and filled
the host and guest destinations with distinct sentinel bytes before timing.
For all **492 scored decodes**, the 33,177,600 output bytes matched the
generated frame byte for byte and matched the native FNV-1a 64 digest.
A skipped decode leaves a sentinel. Reusing the preceding frame fails the
changed-seed check. The TSV pairs the two seeds in the order below.

| Seed | Gradient PNG bytes | Gradient pixel digest | Graphic PNG bytes | Graphic pixel digest |
|---|---:|---|---:|---|
| `6a09e666` | 22,052,892 | `cbbe67715018219e` | 43,250 | `a8e4669e6b9fcbbf` |
| `6a09e667` | 22,053,876 | `eb694b43258b38c0` | 43,217 | `5bc9bda818aa8318` |

**Work.** Both targets use the same Rust function with `png` 0.18.1
(`decode.rs:1–24`, `g6.rs:8–122` in scratch). Construct a fresh decoder on
resident input, read the header and frame, check shape and finish the stream.
Wasm also copies the compressed PNG in, makes one typed call and copies
all pixels out. The buffers and instance are reused. The high-water mark
is Wasmtime's linear memory size in a separate instance per class, including
input capacity for the larger seed, output, stack and allocator space.
Linear memory can grow only. The 4 GiB address reservation and host RSS
are outside this measure. Encoding, setup, sentinel fills and verification
are outside the timed interval.

The encoder uses balanced compression and adaptive filtering. In row order,
RGB ramps are the integer floors of 223 times x/3839, y/2159 and
(x+y)/5998. Add the top five bits after each xorshift32 step (left 13,
right 17, left 5), once per channel. Alpha is 255. The graphic alternates
480 × 360 checks by seed parity with a radius-640 circle at (1920,1080).
The exact palette is in `g6.rs:26–32`.

**Source → proposed app test.** [X61](../README.md) line 48 and
[N3](N3-needs-integration.md) lines 149–169 cover package and guest-supplied
bytes. A user picks a texture for a plugin through `g.decode_image(file)`
([SDK](../../sdk.md) lines 1108–1109). The corresponding existing seam is
plugins-effectcraft `c365cc90aa69:crates/model/src/lib.rs:91–105`,
`Texture::decode_within`. The picked input needs `files`
([permissions](../../permissions.md) line 147). Change the selected texture
between seeds and check the rendered texture against the expected converted
pixels. Refuse a truncated input without replacing the prior texture.
A do-nothing plugin leaves the first texture unchanged on the valid switch.
This wiring and the app's float conversion remain unverified.

## G7 · Measured

| Guest operation | Imports per timed round | Reads per round | Median ns/read | p10–p90 ns/read |
|---|---:|---:|---:|---:|
| Two i32 inputs, one i32 sum | 245,760 | 245,760 | 4.602 | 4.580–4.688 |
| One 64-byte JSON request and 64-byte reply per import | 15,360 | 15,360 | 501.069 | 495.756–513.730 |
| Fifteen 64-byte requests and fifteen 64-byte replies per import | 1,024 | 15,360 | 406.068 | 404.246–419.415 |

For 15 reads that is **7.516 µs** across 15 imports versus **6.091 µs**
in one import, derived from the per-read medians. The ratio is the median
of paired single/batch times. One import carries 960 bytes each way in
the batch case. Every item still pays its own JSON cost.

**Rejection and equality.** With 14 units left a 15-item group failed
before any service. Malformed JSON in slot 15 also produced zero reads.
Both left the full reply area untouched and the budget unchanged. With
15 units, both layouts returned all 15 different answers in order and used
all 15 units. Every timed round changed the scalar seed, tickets and layer
IDs. The host checked import counts, remaining budget, service counts,
output digests and every result byte against separately generated answers.
That covered 30,228,480 scalar calls and 1,889,280 JSON reads per layout.
This follows the changing-input check in [BM1](BM1-benchmarks.md) line 88
for [W09](W09-runtime.md) lines 162–163.

**Work.** One typed entry runs a guest loop. The scalar import counts calls
and adds two wrapping integers. The guest stores every sum. JSON uses
preloaded fixed-width records in disjoint linear-memory regions. The host
looks up memory, checks spans, parses each request, reserves the group,
computes a synthetic duration, writes the reply and parses it back on the
host with `serde_json` 1.0.157. The two layouts use the same handler.
The guest checks status. The host compares the complete reply region after
timing. These numbers include loop and result handling. They are elapsed
time per read with the outer entry amortized. No empty-loop cost was
subtracted. See `calls.wat` and `g7.rs:27–187`. The repeated groups measure
throughput. A real keystroke Provider cannot spend 15,360 calls at once.

**Source → proposed app test.** [D184](../../decisions.md) line 203 and
[engine](../../engine.md) lines 1509–1524 require independent reads at one
snapshot. A Provider looks up 15 layer names through `doc.batch()`,
`get`, `run` and `take` ([document API](../../document-api.md) lines
2903–2922). Resolve via plugins-effectcraft
`c365cc90aa69:crates/project/src/comp.rs:237–239`, `Comp::layer`, with
`document.read` per item ([permissions](../../permissions.md) line 107).
Expect 15 names in ticket order and no lookup with just 14 calls left.
A do-nothing Provider leaves the suggestion list empty on the valid run.
This app test is owed.

## Protocol and reproduction

**Measured.** Archbox, Intel Core i5-8350U, Linux 7.3.6-arch1-2 x86-64,
powersave, Rust 1.99.1, LLVM 23.1.1. Reused [B2](B2-runtime.md) lines
14–39 and its Wasmtime 51.0.0 build with Cranelift 0.138.0. B2's
`runtime.rs:3–39` with `engine(true,false,false,true,false)` selects
Speed, strict SIMD, on-demand allocation, CoW and epoch interruption.
Fuel and NaN canonicalization are off. A 1 ms target ticker shares CPU 6.
Deadline callbacks continue after each tick. This measures guard overhead,
without testing a hard timeout. Guest Rust targets wasm32-unknown-unknown
with simd128. Both builds use release optimization.

Each gate ran in three fresh processes on CPU 6. Each variant had five
unscored warm-ups then 41 scored rounds per process. Order rotates and
reverses. All scored wall times count. Tables pool 123 rounds per variant.
Percentiles use nearest rank. Ratios pair observations within the same
process, class and round before taking the median. The TSV records UTC
and 1/5/15-minute Linux load before and after each process. For each row,
`ordered_round_hashes_sha256` hashes the concatenation of the eight bytes
of each scored FNV-1a 64 output digest in displayed hex order, process
then round. Each pooled row joins all three processes.

**Replay.** Scratch under `~/.cache/craft-plan/M2/` holds the only probe
sources, locks, binaries and raw samples. Local cached crates sufficed.
Rebuilding both hosts with B2's cached Wasmtime library and rerunning the
locked guest build preserved the binary hashes. An extra unscored replay
of process 1 reproduced every digest, count, memory size and preflight
log for both gates. To reproduce locally with these caches, run

```sh
set -eu
cd ~/.cache/craft-plan/M2
export TMPDIR="$PWD/tmp" CARGO_HOME="$PWD/home" CARGO_TARGET_DIR="$PWD/target"
sha256sum -c sources.sha256
sha256sum -c measurements.sha256
CARGO_TARGET_DIR="$PWD/native" timeout 880 cargo build --offline --release --locked -j 3
bash guest.sh --locked
bash host.sh g6
bash host.sh g7
sha256sum -c binaries.sha256
python3 summarize.py logs >replay/original.tsv
cmp summary.tsv replay/original.tsv
bash run.sh g6 replay/new
bash run.sh g7 replay/new
python3 summarize.py replay/new >replay/new.tsv
diff <(cut -f1-8,16-20 summary.tsv) <(cut -f1-8,16-20 replay/new.tsv)
```

SHA-256 identities for scratch evidence

```text
27cd7e4a28348d98953de77d6987f70be784ac2b6cd3fa94915f232cfcc89d29  sources.sha256
801c8aa72dcc2b6bde28058c500b74737bed008376c6a99d1d94c667dbf043b2  measurements.sha256
d5da56ca4df51e3c2e77d90155cd012f94ae66d934de7900965af2659b94c2d8  g6
bebe8e2e37704527248cad1ee61e7f9942d9e18c13c6dedb8fb738e3dce3874e  g7
2cab1adc96f3cece590e6601c3bbc82bcf2ae3cca99c367e66af7ec6f9df1913  decoder.wasm
```

**Hypotheses and limits.** Other codecs, images, architectures, cold starts,
allocation policies and concurrent app workloads could change the ratios.
No audit or fuzzing of the native dependency closure was performed.
No real Provider wire codec, app pump, authority checks, snapshot changes,
queue deadlines or end-to-end UI latency were measured. This shared-machine
study supplies planning evidence only. BM1's isolated A/A qualification
and real app proof remain open.
