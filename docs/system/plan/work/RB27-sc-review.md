# RB27 · SC038 round 3 review (RB27b)

Reviewer RB27b (Opus High), 13 December 2026, 18:21–18:44 UTC. This replaces RB27, which stopped early and left no report. I read the row before the writer's round-3 report. Only the row binds the gate ([X66](../joins/README.md#L41)).

**Measured.** From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates` printed `f6278a5547a8a374`. This matches [the manifest](P09-soundcraft-gates/gates-soundcraft.tsv#L2).

## Answer

**Reject.** One wrong host passes every case, held clause and null: a bounce that writes a second `bext` chunk after `data`. The header check counts `fmt`, `fact` and `data` chunks, but it does not close the chunk list. The pinned reader keeps the last `bext` it finds, so SoundCraft re-imports that bounce at a time reference read from sample bytes. The fix is one sentence in the header check (below).

The rest of round 3 holds:
- **Exact-bit check.** It does not wrongly reject a correct frozen entry. My own multiprecision functions reproduce every reference hash the writer and RB22 published.
- **Wasm.** A guest can implement the pinned program. A wasm32 build using a correctly rounded library matched E bit for bit at the witness and at C1.
- **Common libraries.** Neither glibc nor the musl-derived `libm` that Rust's wasm32 std uses is correctly rounded at reachable inputs. Both flip f32 output words on admissible draws. The row's requirement for correct rounding is therefore needed, and the frozen entry can meet it.

## Attacks

| # | Attack | Outcome | Deciding clause |
|---|---|---|---|
| 1 | `exp10`, `sin`, `cos` from a common libm instead of correctly rounded functions | **Fails on some admissible draws, passes on most.** At the witness, glibc and musl change 0 words. With the witness's F replaced by other admissible values, glibc flips 2 words and musl 10 (below). A frozen entry built on `pxfm` 0.2.1 passes everywhere tested. No false rejection | H **Frame check**: "Every mode-zero returned sample's to_bits() equals E(n)'s". R's definition: "exp10, sin and cos return the binary64 nearest the exact value" |
| 2 | Twin echoes params from a stale copy, so echo and DSP diverge on one block | **Passes only with a defective runner-built twin.** The divergence is harmless only in drain blocks, where outputs are never delivered. In the ramp region, a stale echo fails even with a correct host | H **Input check**: "The twin is built by the gate runner from the frozen entry at its pinned commit … It reads F, Q and the per-sample gain from the same Block::params() buffer that feeds its DSP". No receipt can detect a twin that breaks this. Non-blocking fix below |
| 3 | Correct frame count, plus a second data-bearing chunk after `data` | **Passes.** Measured below | H **Header check**: "finds exactly one fmt, one fact and one data chunk". This counts three chunk types. It does not close the list, bind the RIFF size or forbid bytes after `data`. C2 "The WAV is byte-identical to C1's" holds when both carry the same extra chunk |
| 4 | Guest exact on every output but reads its input one block late in the drain; boundary hash taken before the guest reads | **Fails with an honest twin, passes only with a defective one.** At the witness, the first all-drain block (raw frame 9,216 at block 1,024, and 8,483 at B2 = 499) would consume the previous block. That block holds clip frames 8,192–8,364 or 7,984–8,364, so a consumed-input echo mismatches. A host that swaps bytes after taking the boundary hash also fails, for the same reason. If the twin hashes the boundary buffer instead of what it consumed, it passes, and its delivered output is unchanged | Same twin clause as attack 2. Paper analysis, not run |

### Attack 3 · passing wrong host (measured)

**Model.** I wrote the pinned writer's layout: RIFF, `JUNK` (28 bytes), `bext` (602), extensible `fmt ` (40) with the float subformat, `fact`, then `data` (`plugins-craft-libs@33da5638d006:crates/audio/write/wav.rs:174–217`). The data is the 66,920-byte E at 44,100 Hz for the witness, with N = 8,365. The wrong host then appends a second `bext` whose 602 bytes are the first 602 bytes of the sample data. It updates the RIFF size to match. I implemented the row's header check from its text, then a closed variant.

| File | Bytes | Row header check | Closed check | Last `bext` time reference |
|---|---|---|---|---|
| Correct | 67,646 | pass | pass | 0 |
| Duplicate `bext` after `data` | 68,256 | **pass** | fail: chunk list ends `data, bext` | **642,956,163,160,227,173** |
| `LIST` copy of all samples after `data` | 134,574 | **pass** | fail: chunk list ends `data, LIST` | 0 |
| RIFF size 8 bytes short | 67,646 | **pass** | fail: RIFF size ≠ file length − 8 | 0 |
| 4,096 sample bytes after the RIFF form | 71,742 | **pass** | fail: RIFF size ≠ file length − 8 | 0 |

**Source · why the duplicate matters.**
- **Reader.** `plugins-craft-libs@33da5638d006:crates/audio/src/read/wav.rs:355–357` sets `bwf = Some(info)` for every `bext` while walking to the end of the file, so the last one wins.
- **Import.** `plugins-soundcraft@6d26c3317e52:crates/engine/src/io/import.rs:190–191` copies `bwf.time_reference` into the imported source.
- **Bounce.** The bounce stamps the true reference at `crates/engine/src/io.rs:350–352,388`.

So re-importing this bounce puts it at a time reference taken from audio bytes. Every other row check passes: data chunk, `fact`, `fmt`, block align, byte rate, writer-input equality, C1 = C2 file equality and the receipted SHA-256. The other three variants pass as well. With the pinned reader they do no harm, because it walks to the end of the file and ignores the RIFF size. A reader that honours the RIFF size would drop the last frame of the short-RIFF file. That is a hypothesis; I did not run such a reader.

**Minimal fix (one sentence in the Header check).** Add: "and the RIFF size equals the file length − 8, the chunks are exactly JUNK, bext, fmt, fact and data in that order, and data ends at the end of the file". The closed check accepted the correct file and rejected all four wrong ones. Binding the `bext` time reference to the session timecode start plus the range start (`io.rs:350–352`) is optional, because bounce timecode is outside SC038's claim.

### Attack 1 · correct rounding (measured)

**Independent reference.** I wrote my own 320-bit fixed-point Taylor series for exp, sin and cos, plus series for ln 10, with a rounding check that flags any result too close to a binary64 midpoint. No code from the writer's double-double was used. ln 10 rounds to `40026BB1BBB55516`. Across 2,954,963 calls, no result was flagged as ambiguous.

**Reproduction.** With F, Q and the gains converted as f32 of the decimal value, my E reproduces:
- C1: frames 0–3 `3F88A34C 3E008AE7 3DD4108E 3D9C7861` and planar SHA-256 `c716e3e9…a0e8`.
- The witness at 48 kHz: planar SHA-256 `bb1861a8…40cd`.
- The witness at 44.1 kHz: planar SHA-256 `462023b7…a91a`.
- The witness gain: SHA-256 `d36b986f…76b3`.

All four match round 3 and RB22. Converting each decimal grid value straight to f32 gives the same bits as going through f64 first. That holds for all 2,000,001 F values, 12,001 Q values and 12,002 gains, so "f32(F)" has one meaning.

**Reachable arguments.** I tested two sets:
- **sin and cos:** all 48,000 admissible F values (thousandths count coprime to 10, and every grid margin met) at both rates. That is 96,000 values of w.
- **exp10:** 2,761,037 distinct ramp gains from 1,500 random admissible ramps (g_a, g_b, L), plus 9 dB and the witness's 8,365 gain samples.

| Library | sin differs | cos differs | exp10 differs |
|---|---|---|---|
| glibc (Rust std on x86-64 Linux; `10f64.powf`) | 289 / 96,000 | 53 / 96,000 | 2,318 / 2,761,037 (`exp(t·ln10)`: 397,590) |
| musl-derived `libm` 0.2.16 (Rust std's math on wasm32) | 1,786 | 2,088 | `pow(10,t)` 288,106; `exp10` 236,897 |
| `pxfm` 0.2.1 (pure Rust, BSD-3/Apache-2.0) | 0 | 0 | 0 (and 0 of the witness's 8,365) |

**Output flips.** I took the witness's input, Q, ramp and N, and replaced only F. Every admissible F keeps the draw admissible, because F's constraints do not depend on the other values. I then compared E with each library's output:
- **glibc:** 342 (F, rate) runs had a different sin or cos. 2 of them flip one f32 word each:
  - F = 3,269.543 Hz at 48 kHz, right channel, frame 5,350: `B6710DF3` expected, `B6710DF2` returned.
  - F = 3,497.453 Hz at 48 kHz.
- **musl:** 3,821 runs differ, and 10 of them flip one word each. They are listed in `out/musl-flips.txt`.

**Wasm guest (measured).** I built the pinned program as a `wasm32-unknown-unknown` cdylib with `pxfm` 0.2.1. It has no imports, and its SHA-256 is `44878636…21f5`. I ran it in Node v26.14.0 (V8, x86-64, no flush-to-zero):
- **Witness:** 0 of 16,730 words differ from E at each rate.
- **C1:** 0 of 4,096 words differ. The output has 737 −0 words and 432 subnormal words, as E does.
- **std-math build:** the same guest built with Rust std math matched at the witness. At each of the 10 musl F values it differed from the `pxfm` build in exactly 1 word, the same as native musl.

Core Wasm has no scalar FMA, and Rust does not contract `a*b+c`, so the operation order survives compilation.

**Which implementation the row must name.** None. "Correctly rounded" defines one result, and two independent implementations agree on every reachable argument tested. The frozen entry's pinned commit and lockfile should pin its library (for example `pxfm =0.2.1`). Non-blocking: no clause enforces correct rounding in the frozen entry itself. A musl build flips only ~1 word in 9,600 (F, rate) choices, so it would pass almost every gate run. If the twin echoed the f64 bits of sin(w), cos(w) and A for each distinct gain, the runner could check them against its own correctly rounded values on every run.

**Flush-to-zero (paper and measured).** [engine.md:1976–1980](../../engine.md#L1976) sets hardware flush-to-zero around desktop Wasm processing. Arm flushes when a value is tiny *before* rounding. E flushes only after rounding. They can disagree only when R lies in [(1 − 2⁻²⁵)·2⁻¹²⁶, 2⁻¹²⁶). C1 has no such sample: the nearest R below 2⁻¹²⁶ is 8.2% below it. H has no tiny outputs (round 3 report). So there is no reachable false rejection. The frozen entry should flush in software after `as f32`, as the row's wording already implies.

### Attacks 2 and 4 · recommended, non-blocking

Both rely on the runner-built twin, and on its echo actually being wired to what its DSP consumed. A stale-copy or one-late twin with a correct host has no effect on delivered audio. With a wrong host, it would reopen RB21 findings 2 and 3 on the drain blocks. A deterministic guard is a runner-side fault control run in mode delay. The runner perturbs the drain input (+k/1024) and the drain gain (0 dB) at the guest boundary on alternate all-drain blocks. It then requires the echoes to differ on exactly those blocks, and the delivered output to stay identical. A shifted or stale echo would differ on the wrong blocks.

## Closure of RB17, RB18 and RB21

| Finding | Round-3 clause | Status |
|---|---|---|
| RB17 first-block-only trim, bounce-only compensation, missing in-memory delay | C2 (D = 1,300 > 1,024); H delay at B2 with D > 1,024 and D > B2 on both sinks at both rates; raw frame j and delivered n + D | Closed (paper; writer measured 0 raw-frame failures) |
| RB17 f32 feedback, RB18 f32 direct form I | C1 frame 1 `3E008AE7` (I reproduce it; f32 feedback gives `3E008AE1`); H frame check by bits | Closed (measured C1 bits) |
| RB17 16-frame knots, held or stopped ramp | H gain echo against the SDK ramp ([sdk.md:1949–1954](../../sdk.md#L1949)); the witness gain hash reproduces | Closed |
| RB17 grid claims for F | Thousandths counts coprime to 10; the null names only 1, 2, 5 × 10^k steps | Closed |
| RB17 pans, zero/flush policy, writer bytes, WAV rate | C1 pans −1/+1 under Zero; zero rule; writer equality; header rate | Closed, except the open chunk list (attack 3) |
| RB18 draw replay | Runner records generator, seed, values and input bytes; the witness replays to the same hashes | Closed |
| RB21 1: quiet normals as zero | Exact bits; C1 has 1,527 such normals per channel and runs every time | Closed (C1 hash reproduced) |
| RB21 2, 3: drain gain and input | Input check plus twin echoes through N + D − 1 | Closed if the twin is honest; see attacks 2 and 4 |
| RB21 4: `fact` count | `fact` = data / block align = requested frames | Closed. Attack 3 is a different header gap |

**Seed.** The witness `0x5C0381213B000816` replays to N = 8,365, B2 = 499, F = 3,181.453 Hz, Q = 1.7272, g_a = −7.103 dB, g_b = 9.367 dB, s = 988, L = 1,914 and D = 1,243. I checked the round-3 integer rules by hand. F, g_a and g_b have counts coprime to 10, Q's count is not divisible by 5, and each sits exactly 0.002 (Hz, dB) or 0.0022 from the nearest 0.005 multiple. D exceeds both 1,024 and B2. It is feasible.

**X67.** It still does not apply: no rendered-result reuse on either offline sink (RB17, RB21). Main SoundCraft HEAD is `ccb07e4539fa38a63793b11e21ced3a2f914e5fe` (not re-read beyond what RB17 and RB21 cite).

## Probes and unverified

- **Probes.** All built with `cargo build --release --offline -j 3` under `~/.cache/rb27b-1213/`, with no code comments.
  - `probe/src/main.rs`: 901 lines, no dependencies, SHA-256 `61c62d71…5d5c`. Output `probe-output.txt` `20e5526b…9615`. It covers the multiprecision functions, witness replay, E, C1, the decimal check, the glibc sweep and flip search, and the WAV attack.
  - `libcmp/src/main.rs`: compares `pxfm` 0.2.1 and `libm` 0.2.16 from the offline registry. Output `libcmp-output.txt` `0e39f094…ebb`.
  - `guest/src/lib.rs`: the wasm32 guest, run by `run-guest.mjs`. Output `guest-output.txt` `9b1c5b60…ebb`.
  - Data and WAV files are in `out/`.
- **Not run.** No app, product Wasm runtime, receipt verifier, production encoder or production reader ran. The WAV files and reader are models of the pinned sources cited above.
- **Coverage gaps.**
  - Exp10 coverage is a 1,500-ramp sample, not every reachable gain.
  - Flip counts use one input, ramp and Q with F varied, not 32 independent draws.
  - Node/V8 is not SoundCraft's Wasm engine, and hardware flush-to-zero was not exercised.
  - `pxfm`'s general correct-rounding claim was not checked beyond these arguments. Its README says only "most of the methods have ULP less than 0.5".

Verdict SC038: reject f6278a5547a8a374
