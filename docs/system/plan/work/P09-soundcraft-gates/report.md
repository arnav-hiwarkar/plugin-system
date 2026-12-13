# P09 · SoundCraft gate row SC038 under X66

## Round 6 by the lead (18:58 UTC)

[RB45](../RB45-sc-review.md) and [RB46](../RB46-sc-review.md) both rejected round 5. The new time-reference clause itself is right: RB45's checker rejects a reference off by one sample, at the other rate, or without the range start, and RB46 confirms RB44's wrong host now fails. Both found that "Session B is a copy of A that changes only the session rate" keeps A's timecode start of 172,800,000 samples, which SoundCraft stores in samples and copies verbatim (craft-libs session.rs:356; options.rs:114–124; io.rs:348–352). A correct host would then fail. RB46 also found that the row never binds the extensible fmt's cbSize and valid-bits fields, which the reader checks (craft-libs wav.rs:73–78): a host that writes them wrong passes, and SoundCraft then refuses to reimport the bounce. Round 6 pastes RB46's fixes:

- **Session timecode:** A runs at frame rate 30 with timecode start 172,800,000 samples (01:00:00:00). B sets its start to 158,760,000 samples (01:00:00:00 at 44,100 Hz).
- **Header check:** an extensible fmt must be 0xFFFE with cbSize 22, valid bits 32 and the float subformat GUID.
- **Failure list:** adds an extensible fmt with cbSize other than 22 or valid bits other than 32.
- **Open and not credited:** adds a bounce range that does not start at 0. Every bounce in the row starts at 0, so the range-start term is never exercised.

Hash ad79817586c4d2b6. The manifest names RB48 and RB49. Validation on scratch r23 matches round 5.

## Round 5 by the lead (18:49 UTC)

[RB43](../RB43-sc-review.md) accepted round 4. It confirms that the pinned writer always emits JUNK, bext, fmt, fact and data (SoundCraft io.rs:385–394 fills `bwf` on every bounce; craft-libs write/wav.rs:208–244). The prefix is 726 bytes, so the file length is 726 + 8N. [RB44](../RB44-sc-review.md) rejected round 4: a correct chunk list with a wrong time reference in the single `bext` passes, and import places the clip by that reference (io.rs:350–352, import.rs:190–191). Round 5 changes:

- **Header check:** the `bext` time reference (body bytes 338–345, little-endian unsigned) equals 3,600 × the session rate plus the bounce range start in samples. Every session in the row starts its timecode at 01:00:00:00.
- **Failure list:** adds a wrong `bext` time reference.

Hash a0f2cb4d9b7b2ca5. The manifest names RB45 and RB46.

## Round 4 by the lead (18:45 UTC)

[RB28](../RB28-sc-review.md) accepted round 3. [RB27](../RB27-sc-review.md) (written by RB27b) rejected it on one gap: the header check counted chunks but did not close the list. A host that appends a second `bext` after `data` passes. The pinned reader keeps the last `bext` (craft-libs@33da5638d006 crates/audio/src/read/wav.rs:355–357), and import copies its time reference into the clip (soundcraft@6d26c3317e52 crates/engine/src/io/import.rs:190–191). A `LIST` copy of the samples, a RIFF size 8 bytes short, and stray bytes after the end also pass. Round 4 changes one clause and one list:

- **Header check:** the RIFF size equals the file length − 8, the chunks are exactly JUNK, bext, fmt, fact and data in that order, and data ends at the end of the file.
- **Failure list:** adds an extra or reordered chunk, a wrong RIFF size, and bytes after data.

RB27 also found that the row does not need to name a maths library. Its correctly rounded exp10, sin and cos reproduce every reference hash. glibc and musl flip 2 and 10 f32 words at reachable inputs (for example F = 3,269.543 Hz at 48 kHz, frame 5,350). A wasm32 guest using `pxfm` 0.2.1 matches bit for bit. The frozen entry's lockfile should pin such a library.

Hash c6bc4e54bf67e5ae. The manifest names RB43 and RB44, two narrow confirmations of this change. Validation on scratch r18: the joins report differs only in the SoundCraft converted count and seams SC-06 and SC-07 (as in rounds 2 and 3), seams 780, and `--gates soundcraft` fails without reviews.

## Round 3 · P09c, 13 December 2026, 18:05–18:16 UTC

Writer P09c (Opus High). This round revises SC038 to close the four passing faults in [RB21](../RB21-sc-review.md). It keeps everything [RB22](../RB22-sc-review.md) checked. It is still a proposal only. Nothing is committed or installed.

- **New hash:** `f6278a5547a8a374` (was `c43687adfc16cbe6`).
- **Manifest:** `SO1/SC-R1 SC038 f6278a5547a8a374 RB27-sc-review.md,RB28-sc-review.md`.
- **Diff:** [soundcraft.tsv](soundcraft.tsv) still differs from the installed join in one line, SC038. Only the acceptance and evidence cells changed in round 3. The comparison cell is unchanged: 1e−6 stays the cross-engine bound only.
- **Rounds 1 and 2:** kept unchanged below, for history. Where rounds differ, round 3 wins.

### Answer

**Yes.** All four RB21 faults now fail, at the round-2 witness and on every one of 32 admitted draws. The correct guest passes everywhere. RB22's recomputed hashes, reference bits and window counts all hold unchanged (measured below).

Four changes carry the fix:

1. **The frozen entry runs a pinned binary64 program and is checked word for word.** The row now writes every operation in order. Each is one binary64 operation, rounded to nearest with ties to even. Fused multiply-add and reassociation are not allowed. `exp10`, `sin` and `cos` must be correctly rounded, which gives one answer for any conforming implementation. The expected word E(n) is f32(R(n)), rounded to nearest with ties to even and keeping the sign of zero. When the prepare declares flush-to-zero, a subnormal E(n) becomes the zero of its own sign. Every returned word's `to_bits()` must equal E(n). The 2⁻⁴⁰ window is gone.
2. **An input check covers every block, including the drain.** The verifier builds the expected planar input itself: clip frames below N, then +0 f32 from frame N on. Its SHA-256 must equal both the recomputed hash of the boundary bytes and the twin's consumed-input echo. The gate runner builds the twin from the frozen entry at its pinned commit, and every receipt names the twin's SHA-256. The twin reads F, Q and the gain from the same `Block::params()` buffer that feeds its DSP. The gain echo is compared through raw frame N+D−1, where the ramp holds g_b.
3. **The header check binds the WAV frame count.** It requires exactly one `fmt`, one `fact` and one `data` chunk. Block align must be 8 bytes and byte rate 8 × the rate, both read from the file. `fact.dwSampleLength` must equal data size / block align, and both must equal the requested frames. C2's bypass compares the float sample payload with the dry clip, because the bounce stamps a `bext` chunk.
4. **The grid claim is narrowed to what the draw guarantees.** F's, g_a's and g_b's thousandths counts are now divisible by neither 2 nor 5. Q's ten-thousandths count is not divisible by 5. The null claims only steps of 1, 2 or 5 × 10^k: above 0.001 for F and the gains, and 0.0005 or above for Q. The witness meets the new rules, and it is still the first feasible seed (`0x5C0381213B000816`, 2,071st candidate). Q = 1.7272 still sits on the 0.0002 grid. Rounding Q to 0.0002 leaves it unchanged, and the row no longer claims to catch that.

**Differently ordered guests.** Pinning was chosen over a midpoint allowance. A guest that orders the f64 work differently, uses FMA or uses a libm that is not correctly rounded is not the frozen entry. It passes a run only when every word matches. Otherwise the comparison cell's 1e−6 bound judges it as native DSP. Over 32 draws (1,291,280 channel samples at both rates), FMA order changed 1 word and normalized coefficients changed 1. `exp(g·ln10/40)` and glibc's `pow`, `sin` and `cos` changed none. RB21 found 8 changes in 5,128,032 samples over 128 draws. A correct guest must therefore run the pinned program. This is a constraint on our own frozen entry, not on third-party plugins.

**Hard counterexample: bit-exact on normal samples, every subnormal flushed to +0.** The row **rejects** it under both declared modes. It is caught in C1, which runs in every gate run:
- **Flush-to-zero off:** E keeps the subnormals, 432 per channel (217 negative, 215 positive). The guest's +0 fails 864 words.
- **Flush-to-zero on:** E turns each negative subnormal into −0 (`80000000`). The guest writes +0 (`00000000`) and fails 434 words, 217 per channel. The first is at frame 2,116.

The old window accepted this guest in both modes (0 window failures).

### Closure table

| # | RB21 finding | Closed by (SC038 clause) | Measured at the witness | Over 32 draws |
|---|---|---|---|---|
| 1 | Quiet normal samples (\|y\| ≤ η/2) written as signed zero. In C1, 1,527 per channel pass | H **Frame check**: "Every mode-zero returned sample's to_bits() equals E(n)'s, with no tolerance". R's definition: "pinned binary64 program … exp10, sin and cos return the binary64 nearest the exact value". Entry rule: "keeps the sign of zero, and flushes a subnormal … only when its prepare reports flush-to-zero". C1: "Every returned sample passes the frame check" | C1 fails 3,918 words with flush-to-zero off (3,054 of them normal in E) and 3,054 with it on (1,527 normal per channel, matching RB21). The old window failed 0 | C1 is fixed, so every gate run fails. H draws have no sample with \|R\| ≤ η/2 (0 in all 32 draws and at the witness), so H alone does not see this fault |
| 2 | Forged gain receipts in the drain (n ≥ N) | H **Input check**: "The twin is built by the gate runner from the frozen entry at its pinned commit and every receipt names the twin binary's SHA-256. It reads F, Q and the per-sample gain from the same Block::params() buffer that feeds its DSP … through raw frame N+D−1 in mode delay, where the ramp holds g_b" | A host that sends 0 dB in the drain fails the gain echo in 12 blocks: per rate, 2 at block 1024 and 4 at B2. Returned samples differ in 0 places, so only the receipt catches it | At least 12 failing blocks in every draw |
| 3 | Non-silent drain input | H **Input check**: "the clip frames below N followed by +0 f32 frames (bits 00000000) from frame N on, and its SHA-256 equals both the recomputed hash of the bytes captured at the guest boundary and the twin's consumed-input echo" | A host that sends +0.25 in the drain fails the input hash in 12 blocks. Returned samples differ in 0 places | At least 12 failing blocks in every draw |
| 4 | `fact.dwSampleLength` = N−1 with correct data | H **Header check**: "exactly one fmt, one fact and one data chunk … block align 8 bytes and byte rate 8 × the session rate as read from the file. fact.dwSampleLength equals data size / block align and equals the requested frame count (4,096 in C1 and C2, N in H)". C2: "its float sample payload (the data chunk bytes) equals the dry clip's sample frames" | Rejected: "fact 8364 data frames 8365 requested 8365". The model file differs from the correct one in 1 byte (offset 714). A missing `fact`, two `fact` chunks and N+1 are also rejected | Rejected in every draw, at both rates. The correct WAV is accepted in every draw |
| 5 | Q = 1.7272 lies on a 0.0002 grid, so the named off-grid claims for Q do not hold | H draw: "the count of ten-thousandths in Q is not divisible by 5 … Q on none of 0.0005 or coarser". Null: "Q rounded to 0.0005 or any coarser such step" | Rounding Q to 0.0002 fails 0 words, so that claim is dropped. Rounding to 0.0005, 0.001, 0.002, 0.005 or 0.01 fails 16,699–16,730 words per rate | Rounding Q to 0.0005 fails at least 32,953 words per draw |

The X66 status rule is unchanged. X67 still does not apply here (RB17, RB21). The round-2 note under the closure table below still holds.

### Probe (measured)

- **Probe.** `~/.cache/p09c-1213/probe/src/main.rs`: 1,193 lines, no comments, no dependencies, SHA-256 `f6c4b6da…0f947`. It started as a copy of the round-2 probe, which was left unedited. It was built with `cargo build --release --offline -j 3` and ran for 22.7 s. Output: `~/.cache/p09c-1213/probe-output.txt`, SHA-256 `95fb2b0e…8bf28`.
- **Correctly rounded functions.** These use double-double Taylor series. ln 10 is refined by Newton steps until exp(ln10) − 10 = 1.2e−31. Each result is rounded to binary64 and flagged when it lies within 2⁻⁹⁰ relative of a midpoint. No result was flagged.
- **SHA-256.** Own implementation, checked against `sha256sum` on "abc" (`ba7816bf…15ad`). It also reproduced the witness input hash `bc79313f…4830` and gain hash `d36b986f…76b3`.
- **Model.** The host splits each run into blocks and writes the drain frames, optionally with a fault. A streaming twin keeps biquad state and a D-frame delay line, and reports echoes. A separate whole-buffer verifier computes E, the expected input and the ramp. The WAV writer follows the pinned craft-libs layout: RIFF, `JUNK` (28), `bext` (602), extensible `fmt ` (40) with the float subformat, `fact`, then `data` (`plugins-craft-libs@33da5638d006:crates/audio/src/write/wav.rs:174–217`). The header parser is written from the row's text.

**RB22 continuity.** Pinned E and the glibc-based f32(R) of round 2 give the same bits. 0 words differ at either rate:

| Quantity | Round 2 / RB22 | Round 3 pinned |
|---|---|---|
| 48 kHz reference SHA-256 | `bb1861a8…40cd` | same |
| 44.1 kHz reference SHA-256 | `462023b7…a91a` | same |
| First 48 kHz bits L | `BEA5D9AD 3D7AC4E6 3D883157` | same |
| First 44.1 kHz bits L | `BEA4CCC5 3D80CD05 3D82D205` | same |
| C1 frames 0–3 and planar hash | `3F88A34C 3E008AE7 3DD4108E 3D9C7861`, `c716e3e9…a0e8` | same |
| C1 zeros and subnormals per channel | 737 −0, 731 +0, 432 subnormal | same (217 negative, 215 positive) |
| Window fails, f32 DF1 / f32 feedback / 16-frame knots, 48 / 44.1 kHz | 15,772 / 15,739, 12,685 / 12,294, 369 / 380 | same under the old window |
| Delay runs: raw frames, dispatches, C2 | 9,608 raw frames, D = 1,243. C2: 6 dispatches, last 276 frames | same, 0 raw-frame failures |

At the witness, sin(w) and cos(w) agree with glibc at both rates. Correctly rounded exp10 differs from glibc `pow` at 4 of the 1,915 distinct gains, but none of the 4 changes an output f32 word.

**What changed and why.** Only the frame check's failure counts change, because bit equality is stricter than the window. Each wrong host fails the same number of words or slightly more. At 48 / 44.1 kHz:
- f32 DF1: 15,773 / 15,739.
- f32 feedback: 12,689 / 12,297.
- f32 coefficients: 12,326 / 14,494.
- 16-frame knots: 371 / 383.
- Ramp re-anchored at 1024: 419 / 389.

Every wrong host from round 2 still fails at the witness and at every one of the 32 draws. The fewest failing words per draw are:
- 50 for a re-anchored ramp.
- 631 for f32 state at block edges.
- 881 for 16-frame knots.
- 4,958 for a stopped ramp.
- 5,361 for a state reset every 1024 frames.
- 6,112 for a gain held at block start.
- 24,616 for f32 feedback.
- 28,847 for f32 coefficients.
- 32,110 for f32 DF1.
- 29,711 for F rounded to 0.002 Hz.
- 32,953 for Q rounded to 0.0005.
- 33,102 for gains rounded to 0.002 dB.

The sweep used the round-2 stream (start `0x0123456700000000`, step 7,919) with the round-3 rules. 32 of the first 158,571 candidates were feasible. Across all of them, the correct guest had 0 receipt mismatches, 0 failing words and 0 WAV mismatches. That covers 2 rates × 2 block sizes × mode zero and mode delay.

### Validation · measured 18:13 UTC

Scratch copy at `~/.cache/p09c-1213/plan/{joins,gates}`, with the row copied into `joins/soundcraft.tsv` and the manifest into `gates/soundcraft.tsv`. The tool was the prebuilt `tools/xtask/target/debug/xtask` (not rebuilt), run from plugins-home.

| Check | Exit | Output |
|---|---|---|
| `--hash soundcraft SC038` on the work folder | — | `f6278a5547a8a374` |
| Installed run, `joins docs docs/system/plan/joins` | 0 | Saved as base |
| Copy without a SoundCraft manifest | 1 | "converted rows need a gate manifest naming them" |
| Copy with the manifest | **0** | Differs from the installed run only in SoundCraft lines: soundcraft distinct_shapes 18→19, SC-07 76→77 and SC-06 36→37. This is the same diff as round 2 |
| `--gates soundcraft` without reviews | **1** | "review RB27-sc-review.md: No such file or directory" (same for RB28) |
| `--gates soundcraft` with two stand-ins in `<copy>/work/` holding `accept f6278a5547a8a374` | **0** | `SO1/SC-R1 1` |
| RB28 stand-in accepting the round-2 hash | — | Printed "does not accept f6278a5547a8a374". The exit code was hidden by a pipe and was not recorded |
| After the stand-ins and `<copy>/work/` were deleted | 1 | — |

### Unverified (round 3)

- **No app, Wasm guest, twin, receipt verifier, production encoder or parser ran.** Every number comes from arithmetic and buffer models.
- **Correct rounding in Wasm is a hypothesis.** It assumes the frozen entry can ship correctly rounded `exp10`, `sin` and `cos` compiled to Wasm. Wasm's scalar f64 add, multiply and divide round to nearest per IEEE 754, so the rest of the program is portable. Neither point was run in a guest. **Public, not opened in this run:** IEEE 754-2019 §9.2 lists correctly rounded `exp10`, `sin` and `cos` as recommended operations.
- **Twin binding is specified, not measured.** The probe's twin echoes what it consumed. A forging twin is ruled out only because the runner builds it and receipts its SHA-256.
- **H holds no quiet, subnormal or zero output** at any of the 33 draws checked. The zero-sign and flush-to-zero contract is exercised only by C1 at one setting (48 kHz, block 1024). This is enough to reject finding 1 and the hard counterexample in every gate run. It does not cover the flush rule at 44.1 kHz or at B2.
- The model writer has `bext` reserved bytes at zero and version 1. The production `BwfInfo` fields were not reproduced byte for byte. The header check does not depend on them.

## Round 2 · P09b, 13 December 2026, 17:46–18:00 UTC

Writer P09b (Opus High). This round revises SC038 to close every finding of [RB17](../RB17-sc-review.md) and [RB18](../RB18-sc-review.md). It is still a proposal only and is not committed. Nothing is installed.

- **New hash:** `c43687adfc16cbe6` (was `3e2e370fb4aaa83b`).
- **Manifest:** `SO1/SC-R1 SC038 c43687adfc16cbe6 RB21-sc-review.md,RB22-sc-review.md`.
- **Diff:** [soundcraft.tsv](soundcraft.tsv) still differs from the installed join in one line, SC038. Only the comparison, acceptance and evidence cells changed in round 2.
- **Round 1:** kept unchanged below, for history. Where the two rounds differ, round 2 wins.

### Answer

**Yes, under X66 as written.** Every wrong host or guest named by RB17, RB18 and the brief fails at a new admitted witness. The correct f64 guest passes. So do four other correct f64 evaluation orders, including one with last-place libm errors.

Three changes carry the fix:

1. **A per-frame bit check replaces the 1e−6 tolerance for the frozen entry.** Each returned f32 sample v must satisfy f32(R−η) ≤ v ≤ f32(R+η), with η = 2⁻⁴⁰ full scale. This is bit equality with f32(R), except within η of an f32 rounding midpoint.
   - Correct f64 evaluations differ from R by at most 3.2e−15. That is 0.0036 η over 30 feasible draws, so the window has about 280× headroom.
   - The 1e−6 `audio.agreement` bound now appears only in the comparison cell, for cross-engine native DSP.
2. **Latency D is drawn in [1031, 2047], so it is larger than both 1024 and B2.** Both sinks run in delay mode at both block sizes and both rates. Raw frames are indexed exactly: N+D raw frames, the first D zero, then the mode-zero bytes. C2's fixed latency also moves from 300 to 1,300.
3. **The twin echoes what it consumed.** It reports the f32 bits of F and Q and SHA-256 of its per-sample f32 gain in each block. The verifier compares these bit for bit with f32(F), f32(Q) and the SDK ramp.

### Closure table

| # | Finding | Source | Closed by (SC038 clause) |
|---|---|---|---|
| 1 | A first-block-only latency trim passes. H never has D > B2 and never runs a delayed `render_range` | RB17 §1 | H: "A latency D in [1031,2047] … so D exceeds both 1024 and B2". The run list adds "render_range at B2 in mode delay" for A and for B. Frame check: "In mode delay raw frame j is exactly 0 for j below D and equals the same session's mode-zero returned frame j−D byte for byte for D ≤ j < N+D, on both sinks at both block sizes". Dispatches must be contiguous and cover "N+D raw frames in mode delay". C2 has D = 1,300 > 1024: "a trim confined to the first block delivers 276 zero frames first" |
| 2 | The same check is needed for delayed bypass, with zero guest calls | RB17 §1 | H: "then the same bounce and render_range in mode delay with the insert bypassed … Each bypassed run makes no guest dispatch, its strip still reports D, its raw head is D zero frames, and its post-mix output equals X under the zero rule" |
| 3 | f32 feedback storage passes | RB17 precision | Frame check against f32(R). R definition: "f64 coefficients, f64 history". Entry rule: "no f32 coefficient, history or arithmetic". C1 names the f32-history frame-1 bits `3E008AE1` against the correct `3E008AE7` |
| 4 | f32 ramp knots every 16 frames pass | RB17 precision | H: "The twin echoes … SHA-256 of the f32 gain it consumed per sample in each block, and each equals the verifier's … SDK ramp bit for bit". The draw is "kept only if interpolating between f32-rounded knots every 16 frames from s changes at least one f32 gain sample". The frame check also catches it (below) |
| 5 | F sits on the 0.01 and 0.005 Hz grids at the seed | RB17 grid | H: "F on a 0.001 Hz grid … at least 0.2 Hz from every whole hertz, 0.04 Hz from every multiple of 0.1 Hz and 0.002 Hz from every multiple of 0.005 Hz". The twin echoes "the f32 bits of F and Q it holds" |
| 6 | "Pan centre" sums L+R | RB17 fixture | C1: "stereo pans −1 and +1 under pan law Zero with no pan automation (mix/src/pan.rs:107-114, dsp/src/pan.rs:32-36)". H uses "C1's track, pans and insert" |
| 7 | Zero and flush policy for signed zeros and subnormals is undefined | RB17 fixture | Entry rule: "rounds each output once to the nearest f32 with ties to even, keeps the sign of zero, and flushes a subnormal result to a zero of the same sign only when its prepare reports flush-to-zero". The prepare receipt names the flush-to-zero mode (engine.md:1976). "Zero rule. With every zero and subnormal written as +0 on both sides" for post-mix comparisons. Raw returns are compared by the frame check and by exact bytes |
| 8 | The WAV is not bound to the post-mix writer input. Its header is unchecked | RB17 fixture | "Header check. On every bounce the verifier parses the WAV itself and finds IEEE float 32-bit samples, 2 channels, the session rate (48,000 or 44,100 Hz) and a data chunk of exactly 8N bytes equal to the writer input byte for byte". The writer input matches the raw returns under the zero rule. Raw dispatch hashes stay separate. C1 requires 32,768 data bytes |
| 9 | The sink pair is not repeated at 44.1 kHz | RB17 §1 | H: "for A and then for B", the same six runs. Both sinks at both block sizes, mode zero, delay and bypass |
| 10 | "Every run dispatches" also covers bypass | RB17 §1 | H: "every active run has one prepare receipt … and contiguous cold dispatches". Bypassed runs make "no guest dispatch" |
| 11 | An f32 DF1 guest (6.12e−7) passes the 1e−6 tolerance | RB18 | The frame check replaces the tolerance for the frozen entry. The comparison cell says 1e−6 "is the only tolerance and never applies to the frozen entry". At the witness, f32 DF1 fails 15,772 frames at 48 kHz and 15,739 at 44.1 kHz |
| 12 | The PRNG and draw order are not fixed, so the seed cannot recreate the witness | RB18 | H: "the gate runner draws with its own generator and records the generator, its seed, every drawn value, the input bytes and their SHA-256 in the receipt. This row fixes the constraints, not the generator or the draw order". The witness below lists the generator, the draw order, every value and the byte hashes |
| 13 | Raw-to-compensated indexing across the delay flush is not explicit | RB18 | "the delivered output is raw frame n+D for n in [0,N)", plus the raw-frame rule in item 1 |
| 14 | Paper: compensating only the bounce | RB17 attack 2 | The delayed `render_range` at B2 is required in A and B (item 1) |
| 15 | X67 status | RB17 X67 | Evidence: "No rendered-result reuse on either offline sink (RB17), so X67 does not apply" |

**X67.** X67 (the edit walk) does not apply. RB17 found no rendered-result reuse on either offline path. `Bounce::new` builds a fresh `RangeRender` at block 1,024, and `render_range` allocates a new renderer and output (RB17, citing `engine/src/io.rs:401,457–495,618–625` and `mix/src/offline.rs:13–34,67–100` at 6d26c3317e52). If rendered reuse arrives, RB17's walk applies: move only s on each sink.

### Witness (measured)

The probe is `~/.cache/p09b-1213/probe/src/main.rs` (672 lines, no comments, SHA-256 `4890bcc5…a45a7b1`). It was built with `cargo build --offline -j 3` in 1.5 s. The output is `~/.cache/p09b-1213/probe-output.txt` (SHA-256 `4adf7eba…d7a7672c`).

**Generator.** The probe uses its own generator, as the row allows.
- splitmix64: state += `0x9E3779B97F4A7C15`, then the standard mix. `int(lo,hi)` = lo + next() mod (hi−lo+1).
- Draw order:
  1. N: redraw `int(8192,12000)` while it is a multiple of 16.
  2. B2 = 2·`int(48,254)`+1.
  3. Channel L, then channel R. For each, k = `int(−64,64)` for every frame. Then, for each impulse position in ascending order, m = `int(64,128)` and the sign from bit 0 of next() (0 means +).
  4. F = `int(1500000,3500000)`/1000.
  5. Q = `int(12000,24000)`/10000.
  6. g_a = −`int(3000,9000)`/1000.
  7. g_b = `int(6000,12000)`/1000.
  8. s = `int(600,1000)`.
  9. L = `int(1200,2600)`.
  10. D = `int(1031,2047)`.
- Candidates use consecutive seeds from `0x5C0381213B000000`. The first feasible one is the 2,071st.

| Seed | N | B2 | F (Hz) | Q | g_a (dB) | g_b (dB) | s | L | D |
|---|---|---|---|---|---|---|---|---|---|
| `0x5C0381213B000816` | 8,365 | 499 | 3,181.453 | 1.7272 | −7.103 | 9.367 | 988 | 1,914 | 1,243 |

- **f32 bits.** F `4546D73F`, Q `3FDD14E4`, g_a `C0E34BC7`, g_b `4115DF3B`.
- **Constraints met:**
  - N mod 16 = 13 and N mod B2 = 381.
  - F is 0.453 Hz from a whole hertz, 0.047 Hz from the 0.1 Hz grid and 0.002 Hz from the 0.005 Hz grid.
  - Q is 0.0022 from the 0.005 grid. Both gains are 0.002 dB from the 0.005 dB grid.
  - s mod 16 = 12, L mod 16 = 10, s mod B2 = 489, and s mod 1024 = 988.
  - The ramp spans 988–2,902. It crosses 1,024 edges twice and B2 edges 4 times. s+L+1024 = 3,926 < N.
  - D mod 16 = 11, D mod B2 = 245 and D mod 1024 = 219. D > 1024 > B2.
  - The channels differ. Each channel has 50 impulses.
  - The 16-frame knot host changes 276 gain samples.
- **Input X.** 66,920 bytes of interleaved little-endian f32, SHA-256 `bc79313f36d07e8ee1097d837352f1be7586ebe2ed6fc053c4308a54245e4830`, saved at `~/.cache/p09b-1213/x-interleaved-f32le.bin`. Frame 0 is (−0.35351562, 0.3203125). Frame N−1 is (0.3076172, 0.43847656).
- **SDK-ramp gain, f32 LE per sample.** SHA-256 `d36b986f66a224349532872daa193ca8dd7760e4a40e41d5109c1d75607476b3`.
- **f32(R) returns, planar LE.** At 48 kHz, SHA-256 `bb1861a8dcd31cc01512f935aac9f0a34a1a9463da43134274b7f35c1eaa40cd`. At 44.1 kHz, SHA-256 `462023b7e9715c26e3cf8c43af8d00d11bb56411d7d11314e66e100e899ca91a`. The peak is 0.663861. Frames 0–2 at 48 kHz:
  - L: `BEA5D9AD`, `3D7AC4E6`, `3D883157`.
  - R: `3E9645F0`, `BD9B04D0`, `3C832DA5`.
- **C1.** f32(R) frames 0–3 are `3F88A34C`, `3E008AE7`, `3DD4108E` and `3D9C7861`. The planar return has SHA-256 `c716e3e97c437262e47ce561378fd6c3d9f389bebd15696b99936b0d4a33a0e8`. Per channel it holds 737 negative zeros (the first at frame 2,492), 731 positive zeros and 432 subnormals. The zero rule exists because of these. The energy past frame 1,300 is 3.4e−45, so C2's delay never wraps the response.

### Measured · each implementation at the witness

"Fails" counts frames, over both channels, where the frame check fails. "Gain Δ" counts per-sample gain values whose f32 bits differ from the SDK ramp; the twin's gain echo reports these. "Param Δ" means the f32 bits of F or Q differ.

| Implementation | Fails at 48 kHz | Fails at 44.1 kHz | Gain Δ | Param Δ | Max \|diff\| at 48 kHz | Result |
|---|---:|---:|---:|---:|---:|---|
| **Correct: reference f64 (row order)** | 0 | 0 | 0 | no | 2.78e−8 | passes |
| Correct: coefficients normalized first | 0 | 0 | 0 | no | 2.78e−8 | passes |
| Correct: A from exp(g·ln10/40) | 0 | 0 | 0 | no | 2.78e−8 | passes |
| Correct: fused multiply-add order | 0 | 0 | 0 | no | 2.78e−8 | passes |
| Correct: A, sin, cos each off by 1 f64 ulp | 0 | 0 | 0 | no | 2.78e−8 | passes |
| f32 direct form I (RB18) | 15,772 | 15,739 | 0 | no | 3.28e−7 | caught |
| f32 feedback storage, f64 coefficients (RB17) | 12,685 | 12,294 | 0 | no | 7.38e−8 | caught |
| **f64 arithmetic, f32 coefficients (hard counterexample)** | 12,324 | 14,490 | 0 | no | 8.20e−8 | caught |
| f32 state saved at 1024 / B2 edges | 421 / 847 | 449 / 803 | 0 | no | 4.96e−8 / 5.43e−8 | caught |
| State reset each 1024 / B2 block | 3,481 / 7,195 | 3,261 / 6,658 | 0 | no | 0.125 / 0.117 | caught |
| 16-frame rounded knots (RB17) | 369 | 380 | 276 | no | 2.78e−8 | caught |
| Ramp re-anchored at 1024 / B2 edges | 418 / 444 | 385 / 396 | 318 / 375 | no | 2.78e−8 | caught |
| Gain held at 1024 / B2 block start | 4,696 / 4,519 | 4,652 / 4,476 | 2,081 / 2,001 | no | 0.115 / 0.053 | caught |
| Ramp stopped at first 1024 / B2 edge | 4,213 / 4,264 | 4,193 / 4,245 | 1,878 / 1,904 | no | 0.099 / 0.101 | caught |
| F rounded to 1 / 0.1 Hz | 16,723 / 16,673 | 16,723 / 16,669 | 0 | yes | 9.0e−5 / 9.3e−6 | caught |
| F rounded to 0.01 / 0.005 Hz | 15,907 / 15,645 | 15,907 / 15,740 | 0 | yes | 5.8e−7 / 4.3e−7 | caught |
| Q rounded to 0.01 / 0.005 | 16,727 / 16,730 | 16,728 / 16,729 | 0 | yes | 2.4e−4 / 1.9e−4 | caught |
| Gain endpoints rounded to 0.01 / 0.005 dB | 16,727 / 16,727 | 16,727 / 16,728 | 8,365 | no | 7.3e−5 / 4.8e−5 | caught |
| Automation ignored | 14,752 | 14,752 | 7,376 | no | 0.266 | caught |
| Do-nothing (dry) | 16,730 | 16,730 | 0 | no | 0.174 | caught |
| Output one frame late | 16,730 | 16,730 | 0 | no | 0.981 | caught |
| Rate-blind cache (A's bytes served for B) | — | 16,730 | 0 | no | — | caught |

Each channel has 8,365 frames, so 16,730 frames means every frame fails. With f32 DF1, the largest error is 0.33 × 1e−6, so the old tolerance would have passed it. The frame check fails it.

**Hard counterexample: f64 arithmetic with f32-stored coefficients.** The row forbids it ("no f32 coefficient, history or arithmetic"), and the frame check separates it:
- At the witness it fails 12,324 frames at 48 kHz and 14,490 at 44.1 kHz.
- Over 30 feasible sweep draws, it fails at least 24,850 frames.
- In C1 it returns `3E008AE1` at frame 1, against the correct `3E008AE7`.

Its largest error, 8.2e−8, is under the old 1e−6 tolerance, so round 1 would have let it through. It is caught only because the frame check is bit-level.

**Trim and bypass.** Byte comparison of the delivered N frames against the mode-zero returns:

| Run | Raw frames, dispatches (last block) | Correct trim | First-block-only trim |
|---|---|---|---|
| A, 48 kHz, bounce at 1024 | 9,608 frames, 10 dispatches (392) | 0 bytes differ | 16,730 frames differ, max 0.722 |
| A, 48 kHz, `render_range` at 499 | 9,608 frames, 20 dispatches (127) | 0 | 16,730, max 0.695 |
| B, 44.1 kHz, bounce at 1024 | 9,608 frames, 10 dispatches (392) | 0 | 16,730, max 0.725 |
| B, 44.1 kHz, `render_range` at 499 | 9,608 frames, 20 dispatches (127) | 0 | 16,730, max 0.688 |
| Bypass with delay, at 1024 / 499 | — | 0 | 16,580 / 16,592 frames differ from X |
| C2, D = 1,300 at 1024 | 5,396 frames, 6 dispatches (276) | 0 | 7,602 differ; first sample 0 instead of 1.0674834 |

**Sweep.** 120,000 candidate seeds from `0x0123456700000000` in steps of 7,919, stopping at 30 feasible draws:
- The correct evaluations never fail. Their largest f64 gap from R is 3.234e−15, or 0.0036 η.
- The smallest number of failing frames (window fails alone) for each wrong host:

| Wrong host | Fewest failing frames |
|---|---:|
| Ramp re-anchored | 222 |
| 16-frame knots | 623 |
| f32 state saved at block edges | 643 |
| State reset per 1024 block | 5,246 |
| Ramp stopped | 5,192 |
| Gain held at block start | 6,043 |
| f32 feedback | 24,820 |
| f32 coefficients | 24,850 |
| F rounded to 0.005 Hz | 30,285 |
| f32 DF1 | 31,054 |

Every wrong host is caught at every feasible draw. The constraints force this; it does not depend on one lucky seed.

### Validation · measured 17:53–17:55 UTC

Scratch copy at `~/.cache/p09b-1213/plan/{joins,gates}`. The tool was the prebuilt `tools/xtask/target/debug/xtask` (not rebuilt), run from plugins-home.

| Check | Exit | Output |
|---|---|---|
| Installed run, `xtask joins docs docs/system/plan/joins` | 0 | Saved as base |
| `--hash soundcraft SC038` on the copy and on the work folder | — | `c43687adfc16cbe6` |
| `joins docs <copy>/joins` without a SoundCraft manifest | 1 | "converted rows need a gate manifest naming them" |
| `joins docs <copy>/joins` with the manifest | **0** | Differs from the installed run only in SoundCraft lines: soundcraft summary distinct_shapes 18→19, SC-06 36→37 and SC-07 76→77 |
| `--gates soundcraft` without reviews | **1** | "review RB21-sc-review.md: No such file or directory" (same for RB22) |
| `--gates soundcraft` with two stand-ins in `<copy>/work/` holding `accept c43687adfc16cbe6` | **0** | `SO1/SC-R1 1` |
| RB22 stand-in accepting the round-1 hash `3e2e370fb4aaa83b` | 1 | "does not accept c43687adfc16cbe6" |
| Manifest hash with its last digit changed, under `--gates` | 1 | "stale hash for SC038: the join row changed after review" |
| After the stand-ins and `<copy>/work/` were deleted | 1 | — |

### Unverified (round 2)

- **No app, guest, twin, decoder, encoder or receipt verifier ran.** All numbers are arithmetic and buffer models.
- Two behaviours are specified only: the twin's gain and parameter echo, and the latency-matched bypass (S5).
- **Hypothesis:** SoundCraft's stereo mix path at fader 0 dB, master 0 dB and pans −1/+1 changes only the sign of zero. `stereo_dest` uses `gains(−1)` = (1, 0) and `gains(+1)` = (0, 1), and `mix_taps` adds `a·1·1` and `b·1·0` into a +0 accumulator (mix/src/pan.rs:107–114, 304–311; dsp/src/pan.rs:32–36). Under host flush-to-zero, subnormals may also change. The zero rule allows exactly these two changes.
- **Hypothesis:** the frozen entry's prepare declares its latency, so `RangeRender` does not re-render the first block (`idle_plugins`, mix/src/offline.rs:106–121). If it does re-render, the dispatch count exceeds the contiguous plan and the row fails. A wrong pass is not possible this way.
- η = 2⁻⁴⁰ is justified by measured f64 gaps of at most 3.2e−15. These cover four alternative orders and a 1-ulp perturbation of A, sin and cos. Other libm implementations (glibc, musl, the Wasm guest's) were not run.
- The W3C cookbook page was not opened in this run. The formulas are restated in full in the row.

Round 1 follows unchanged.

## Round 1 · P09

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
