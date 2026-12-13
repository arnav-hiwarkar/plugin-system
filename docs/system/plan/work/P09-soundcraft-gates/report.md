# P09 · SoundCraft gate row SC038 under X66

Writer P09 (Opus High), 13 December 2026, 17:27–17:40 UTC. This is a proposal only and is not committed. Only SC038 changed. Every other line of [soundcraft.tsv](soundcraft.tsv) equals the installed join; `diff` shows one changed line. The manifest is [gates-soundcraft.tsv](gates-soundcraft.tsv): gate `SO1/SC-R1`, row SC038, hash **`3e2e370fb4aaa83b`**, reviews RB17-sc-review.md and RB18-sc-review.md. Neither review exists yet.

## Answer

**Yes, offline.** The X66 template carries over from pixels to sample buffers. One SoundCraft row, SC038 (bell EQ with two phase modes), converts to `partial+converted` with:
- an inline oracle;
- a held, seeded whole-buffer comparison;
- byte-exact SHA-256 receipts;
- a named null.

The probe measured every listed wrong host at least 4× the tolerance away from the reference, and most at 10³–10⁶×. The second block size also forces one check the pixel rows lacked: **byte equality across block partitions**. Within the tolerance, that check alone catches a ramp re-anchored at block edges (measured below).

**Not live.** Live audio stays out (X41, D85). B2 G3 measured a 2.87 ms worst block against a 100 µs bound. The row names only offline sinks: the float WAV bounce and `render_range`.

## Why SC038

- It is the only sampled EQ row (`Insert or mixer inspector`, FabFilter Pro-Q 4 prior). Its installed acceptance already asks for two phase modes with different delays, so the bypass and latency-report case belongs to the product. **Source:** the installed SC038 row in [joins/soundcraft.tsv](../../joins/soundcraft.tsv).
- The RBJ peaking biquad is public math. **Public:** W3C Audio EQ Cookbook, https://www.w3.org/TR/audio-eq-cookbook/. This URL was not opened in this run. The formulas are restated in full inside the row, so the row does not depend on the page.
- A bell's coefficients depend on the sample rate, so a rate change must change the output. A gain-only row could not catch a stale prepare.
- Dynamics rows (SC061, SC071, SC073) would need a detector and envelope model with more free choices. Hypothesis: they convert the same way after this one.

## The converted row (SC038)

The subset is **SC-R1**: a frozen reference bell entry with two modes. Mode `zero` has latency 0. Mode `delay` declares latency D and returns the bell output delayed by exactly D samples. The product's real linear-phase response stays outside the credit. It is kept as two `[SC038-wide, uncredited]` cases. Changed cells:

| Cell | Change |
|---|---|
| seams | Adds SC-06 (`fn apply_params`, automation) and SC-07 (`fn compensate_delay`) to SC-02, 03, 08, 12 and 16 |
| refusal | Adds: offline, a trapped dispatch or an unplanned in-render reprepare stops the bounce with no file |
| comparison | SC-R1 against R. Lists the open items: live path (X41, D85), linear phase, tails, clip, bus and master placements, sidechain, reorder, save and reopen |
| acceptance | C1, C2 and C3, held H, two uncredited cases, null |
| status | `partial+converted` |
| evidence | Conversion note with oracle, pins and source lines |

Operations stay `audio.effect,ui.inspector`. Automation reaches the guest as host `ParamRamp` events (sdk.md:1902, 1921, 1949–1955), with no new guest operation. Compute stays `wasm`. Scopes stay `none`.

### How each brief item is met

| Brief item | Where in the row |
|---|---|
| Held whole-buffer comparison against a cited reference | H: every compensated sample of both channels against R(X,fs) within 1e−6. R is defined inline: RBJ peaking bell in direct form I, f64, per-sample coefficients, zero state at reset |
| Seeded inputs whose constraints force every discriminator | H: noise on a 1/1024 grid at every sample, so a dropped or repeated sample shows. Impulses ±0.25–0.5. Two different channels |
| Off-grid held parameters | F at ≥0.2 Hz from whole hertz and ≥0.04 Hz from the 0.1 Hz grid. Q at ≥0.002 from the 0.005 grid. Lane gains at ≥0.002 dB from the 0.005 dB grid |
| Impulse at each block boundary and at the first and last sample | H: at 0, N−1, and e−1 and e for every multiple of 1024 and of B2 below N |
| Sample-rate and block-size change | H: block 1024 (the bounce's fixed block, engine/src/io.rs:401) against odd B2 through `render_range` (mix/src/offline.rs:13). Session B: 44,100 Hz with byte-identical input |
| Automation crossing a block edge | H: a two-point lane from g_a to g_b crossing ≥1 multiple of 1024 and ≥2 of B2, with start and length off the 16-sample quantum |
| Bypass and latency report | C2 at a fixed latency of 300. H at a drawn D. Bypassed bounces are byte-identical to the dry clip, with zero dispatches |
| SHA-256 receipts over f32 buffers and the decoded file | C1: per-dispatch consumed and returned planar f32 hashes, recomputed by the verifier and echoed by a test twin. Decoded WAV data chunk = assembled render. File hash receipted |
| Named null | Do-nothing leaves every bounce byte-identical to the bypass bounce and the dry clip, reads 1, 0, 0 at C1 samples 0–2, and reports latency 0 in mode `delay` |

### Proposed gate: SO1

SoundCraft has no gate table in roadmap.md. Only its row 300 ("compares a fresh offline bounce") and the §8.3 change list exist. **Proposed:** `SO1` = *SoundCraft offline guarded insert*. Its prerequisites are E3's runtime proof plus SoundCraft changes S1, S2, S3, S5 and S13 (apps/soundcraft.md:470–482). The writer is the SC adapter, and an audio reviewer checks it. Exit: SC-R1 passes on both offline sinks at two rates and two block sizes. Case tags name the S changes each case exercises (`[SC-R1, SO1 · S2 S3 S5 S13]`). The S3 proving test ("a 0→1 ramp over 10,000 samples matches the lane at every sample across block sizes") is H's block-partition clause. The lead may rename SO1 when a SoundCraft gate table exists.

## Measured · probe

`~/.cache/p09-1213/probe` is a dependency-free Rust crate with no comments, built with `cargo build --offline -j 3` in 1.8 s. Its output is saved at `~/.cache/p09-1213/probe-output.txt`. It draws from a splitmix64 seed, checks every held constraint, computes R in f64 at 48 and 44.1 kHz, and measures each wrong host as the maximum absolute difference over both channels and all N samples.

**Feasibility witness.** Seed `0x5C03812130000006`, the 7th candidate. The probe's draw order is its own; the row fixes only the constraints.

| N | B2 | F | Q | g_a | g_b | s | L | D |
|---|---|---|---|---|---|---|---|---|
| 11,108 | 171 | 1,890.25 Hz | 1.3428 | −7.998 dB | 8.268 dB | 730 | 1,876 | 762 |

- The ramp spans 730–2,606. It crosses 1,024 and 2,048, and B2 edges 855, 1,026 and onward.
- Each channel has 150 impulses.
- The interleaved little-endian f32 input (88,864 bytes) has SHA-256 `1a8687d06ae6e6b4de770bb5bfab21654a776afdd73ab66d4ee98ba58d7c78a3`.
- Reference peak: 0.655. y at sample 0 is 0.458396 (L) and 0.398840 (R). y at N−1 is 0.556508 (L) and 0.248919 (R).

**Tolerance 1e−6 per sample.** A conforming entry that computes in f64 and rounds once to f32 is off by at most **2.9e−8**. An f32 direct-form-I entry is off by 6.1e−7, which is inside 1e−6 but with little margin. So the row requires the frozen entry to compute in f64.

| Wrong host or guest | max abs diff | × tol |
|---|---:|---:|
| Do-nothing (dry input) | 1.54e−1 | 154,162 |
| Gain endpoints rounded to 0.01 or 0.005 dB | 4.45e−5 | 44 |
| Q rounded to 0.01 / 0.005 | 2.49e−4 / 1.95e−4 | 249 / 195 |
| F rounded to 1 Hz / 0.1 Hz | 4.62e−5 / 9.25e−6 | 46 / 9.3 |
| **Parameter held at block start**, block 1024 / 171 | 9.68e−2 / 3.06e−2 | 96,814 / 30,563 |
| Ramp stopped at the first block edge, 1024 / 171 | 1.73e−1 / 1.91e−1 | 173,162 / 190,681 |
| Filter state reset each block, 1024 / 171 | 9.22e−2 / 9.85e−2 | 92,162 / 98,476 |
| Boundary sample repeated, 1024 / 171 | 9.32e−1 / 1.00 | ≥931,830 |
| Whole output one sample late | 1.00 | 1,002,880 |
| No latency flush (last D samples zero) | 5.86e−1 | 585,714 |
| Latency not compensated | 7.07e−1 | 706,900 |
| Latency rounded down to 16 (off by 10) | 7.96e−1 | 795,782 |
| **48 kHz output served at 44.1 kHz** (rate-blind cache), or 48 kHz coefficients kept | 2.89e−2 | 28,930 |
| Channels swapped / right channel dry | 1.12 / 1.41e−1 | ≥141,485 |
| Automation ignored | 2.62e−1 | 262,473 |

**Ramp re-anchored at each block edge.** This host restarts the ramp from the current value at every edge instead of keeping the original endpoints (sdk.md:1949–1955). At block 1024, 756 gain samples and 490 output samples differ in bits, with max diff 7.5e−9. At block 171 the counts are 394 and 605, with max diff 6.0e−8. That is **below tolerance**. Only H's SHA-256 equality between the 1024 and B2 renders catches it. A correct host gives byte-identical output at both block sizes: the kit's `fill` and a per-sample entry are both partition-invariant.

**Sweep.** Over 3,000 seeds, 15 met every constraint (rejection is fine; the row says to discard infeasible draws). The smallest gap per discriminator:

| Discriminator | Smallest gap | × tol |
|---|---:|---:|
| F rounded to 0.1 Hz | 3.99e−6 | 4.0 |
| Gain rounded to 0.005 dB | 2.35e−5 | 23 |
| Q rounded to 0.005 | 6.38e−5 | 64 |
| Block-start parameters at B2 | 1.00e−2 | 10,022 |
| Ramp stopped at a B2 edge | 1.16e−1 | 116,096 |
| Rate | 2.17e−2 | 21,709 |
| Latency rounded to 16 | 6.04e−1 | 603,596 |

The first sweep used a 0.02 Hz gap on the F grid and got down to 2.0× tolerance, so the gap was raised to 0.04 Hz. With tolerance 1e−5, as in the pixel rows, gain rounding would sit at only 4.4×, which is why the row uses 1e−6.

**Fixed-case numbers.** For C1 (+9 dB, 2 kHz, Q 2, 48 kHz, unit impulse), `~/.cache/p09-1213/fixed` gives h = 1.0674835, 0.1255299, 0.1035472, 0.0764015. The response is +9.000 dB at 2 kHz, +0.183 dB at 500 Hz and +0.151 dB at 8 kHz. The energy past sample 300 is 1.4e−11, so C2's 300-sample delay never wraps the response.

## Hard counterexamples

| Host | Fails |
|---|---|
| Processes each block with the parameter value at the block start, never interpolating. **This is SoundCraft's native path today**: `apply_params` reads `l.value_at(pos, val)` once per block at the block start (plugins-soundcraft@6d26c3317e52 crates/mix/src/strip.rs:584–620, called from `run_inserts` at 437; the same code is at main HEAD `ccb07e4539fa` strip.rs:609, 640) | H against R: 9.7e−2 at block 1024 and 3.1e−2 at 171 (≥30,000× tol). It also breaks byte equality between the two block sizes |
| Renders correctly at 48 kHz but caches by project time, not by rate | H, session B: the input bytes, sample positions and placement IDs are identical, and only the rate differs, so every rate-blind key hits. The row requires a fresh prepare at 44,100 Hz, cold dispatch per block, output = R(X,44100) and an output hash different from A's. Serving A's bytes misses R by 2.9e−2 |

## Wrong implementations from the P04 and P06 reviews, carried to audio

| Pixel-row finding | Audio form | Caught by |
|---|---|---|
| Lookup keyed by known inputs (RB1, RB2) | Table of frozen C1/C2 outputs | H's input, F, Q, gains and D are drawn after freeze |
| Rounding strength to 0.01/0.005 (RV7) | Rounding gain, Q or F to a UI step | H's off-grid constraints: ≥4× tol |
| Stale cache keyed by placement, tick and strength (RB3, RB4) | Rate-blind or project-time cache | Session B, as above |
| Cache ignoring upstream change (CV2) | Reusing a dispatch after a mode or bypass change | "Every run dispatches cold per block with no cache hit" |
| One-sided border handling (RV8) | Dropped first or last sample, missing latency flush | Impulses at 0 and N−1. The flush gap is 0.59 |
| Writer publishes the wrong frame (RB5) | Bounce file differing from the render | Decoded data-chunk SHA-256 = assembled render |
| Failure hidden by a valid header (seam SC-16 risk) | Native `contain_failure` silences a failed block and the bounce completes (strip.rs:545) | C3: typed failure, no file, prior target unchanged |
| Lag-by-one | Output one sample late | 1.00 |

## What does not carry over, or carries over differently

- **Live audio.** There is no live clause. X41 stays open until a real-time host is measured.
- **The rate change needs a byte twin.** SoundCraft decodes sources at the session rate (`decode_file(&mut files, &abs, sr, …)`, engine/src/cmd/setup_more.rs:522). Changing a session's rate would put the host's resampler into the oracle. The row uses a second session that differs only in its rate field and a WAV twin whose header says 44,100 Hz. **Hypothesis:** opening a float WAV at its own rate does not resample. If it does, B's consumed-input hash differs from A's and the row fails, so it cannot pass wrongly.
- **Tolerance.** Audio needs 1e−6, with an f64 frozen entry, instead of the pixel rows' 1e−5.
- **Byte equality across block partitions** is new. Pixel tiling had no equivalent bit-exact requirement.

## Validation · measured 17:35–17:37 UTC

Scratch copy at `~/.cache/p09-1213/plan/{joins,gates}`, using the prebuilt `tools/xtask/target/debug/xtask` (not rebuilt), run from plugins-home.

- `xtask joins docs <copy>/joins` without a SoundCraft manifest: exit 1, "converted rows need a gate manifest naming them".
- `--hash soundcraft SC038`: `3e2e370fb4aaa83b`.
- `xtask joins docs <copy>/joins` with the manifest: **exit 0**. Against the installed run, only SoundCraft lines change: the soundcraft summary line (distinct_shapes 18→19), seam SC-06 36→37 and SC-07 76→77. `repeated_nulls` stays 0.
- `--gates soundcraft` without reviews: **exit 1** (RB17 and RB18 not found).
- `--gates soundcraft` with two stand-ins in `<copy>/work/` holding `accept 3e2e370fb4aaa83b`: **exit 0**, `SO1/SC-R1 1`.
- One stand-in accepting a different hash: exit 1. A one-digit hash change in the manifest: exit 1, "stale hash for SC038".
- The stand-ins and `<copy>/work/` were deleted afterwards. `--gates soundcraft` exits 1 again.

## Unverified

- **No app, guest, adapter, bounce or decode ran.** Nothing here is a SoundCraft measurement. The receipts, the test twin and `render_range` at B2 as a guest sink are specified only. `render_range` is native today.
- The reference entry, its `delay` mode, the receipts and the latency-matched bypass (S5) do not exist. Today a bypassed insert drops out of the latency sum (strip.rs:435–447).
- **Hypothesis:** pan law Zero (dsp/src/pan.rs:7–26, "0 dB at center") gives unity for a centred stereo track. C2's bypass byte-equality checks this at run time.
- **Hypothesis:** a two-point SoundCraft lane is linear between its points. `value_at` was not found at the pin by `git grep` and may come from a dependency. The row states the lane as a two-point linear ramp delivered as `ParamRamp`.
- In-render reprepare refusal (C3) follows the installed row's text. Whether the kit refuses it offline is not specified in sdk.md (`reprepare()` "asks for a prepare before the next block", sdk.md:1873).
- The W3C cookbook page was not opened in this run. The formulas are the standard public RBJ peaking EQ and are restated in the row.
- Main SoundCraft checkout HEAD is `ccb07e4539fa` (2026-12-13). The pin `6d26c3317e52` is not in that clone. Seams cite the pin.
- No reviewer has seen this row.

## Files

- [soundcraft.tsv](soundcraft.tsv): the full study, SC038 changed.
- [gates-soundcraft.tsv](gates-soundcraft.tsv): proposed manifest `SO1/SC-R1 SC038 3e2e370fb4aaa83b RB17-sc-review.md,RB18-sc-review.md`.
- Scratch (not in any repo): `~/.cache/p09-1213/probe/` (probe), `~/.cache/p09-1213/fixed/` (C1 numbers), `~/.cache/p09-1213/probe-output.txt`, `~/.cache/p09-1213/x48-interleaved-f32le.bin` (witness input) and `~/.cache/p09-1213/row/` (cell texts).
