# RB22 independent recomputation: SC038 round 2

## Probe and recomputation

I read the SC038 row first, then wrote a dependency-free Rust probe under `~/.cache/rb22-1213/`. It implements the row's RBJ recurrence, SDK ramp, frame window and delayed raw-frame mapping. The held input bytes were read from the report's published witness cache only after the probe existed; I recomputed their SHA-256 and both reference buffers. No app or guest ran.

The witness seed and parameters are feasible as reported: `0x5C0381213B000816`, N=8,365 frames, B2=499 frames, F=3,181.453 Hz, Q=1.7272, gains −7.103 to +9.367 dB, s=988, L=1,914 and D=1,243 frames. The reference's first three 48 kHz output bits match the report. The reference buffer hashes at both rates and input hash match the report exactly.

Probe commands:

```sh
cargo run --manifest-path /home/ash/.cache/rb22-1213/Cargo.toml -j 3 --offline -- 48000
cargo run --manifest-path /home/ash/.cache/rb22-1213/Cargo.toml -j 3 --offline -- 44100
sha256sum /home/ash/.cache/rb22-1213/reference-48k-planar-f32le.bin /home/ash/.cache/rb22-1213/reference-44k1-planar-f32le.bin /home/ash/.cache/p09b-1213/x-interleaved-f32le.bin
```

Output:

```text
seed=0x5C0381213B000816 rate=48000 N=8365 B2=499 F=3181.452880859375 Q=1.7272000312805176 ga=-7.103000164031982 gb=9.366999626159668 s=988 L=1914 D=1243
input_bytes=66920 input_sha256=run-sha256sum midpoint_within_2^-40=20
reference_first=BEA5D9AD 3D7AC4E6 3D883157
fails_f32_direct_form_I=15772 fails_f32_feedback=12685 fails_knots_16=369
delay_raw_frames=9608 first_block_frames=1024 D=1243 correct_index_passes=true D_minus_1_passes=false D_plus_1_passes=false first_block_only_fail_frames=16730
seed=0x5C0381213B000816 rate=44100 N=8365 B2=499 F=3181.452880859375 Q=1.7272000312805176 ga=-7.103000164031982 gb=9.366999626159668 s=988 L=1914 D=1243
input_bytes=66920 input_sha256=run-sha256sum midpoint_within_2^-40=26
reference_first=BEA4CCC5 3D80CD05 3D82D205
fails_f32_direct_form_I=15739 fails_f32_feedback=12294 fails_knots_16=380
delay_raw_frames=9608 first_block_frames=1024 D=1243 correct_index_passes=true D_minus_1_passes=false D_plus_1_passes=false first_block_only_fail_frames=16730
bb1861a8dcd31cc01512f935aac9f0a34a1a9463da43134274b7f35c1eaa40cd  /home/ash/.cache/rb22-1213/reference-48k-planar-f32le.bin
462023b7e9715c26e3cf8c43af8d00d11bb56411d7d11314e66e100e899ca91a  /home/ash/.cache/rb22-1213/reference-44k1-planar-f32le.bin
bc79313f36d07e8ee1097d837352f1be7586ebe2ed6fc053c4308a54245e4830  /home/ash/.cache/p09b-1213/x-interleaved-f32le.bin
```

The printed midpoint count is over both channels. The writer does not publish this count, so it has no reported value to compare against. The independently computed counts are 20 at 48 kHz and 26 at 44.1 kHz.

The three wrong-implementation failure counts match the report at both rates: direct form I 15,772 / 15,739 frames; f32 feedback 12,685 / 12,294; f32 knots every 16 frames 369 / 380. The comparison uses the row's `f32(R−η) ≤ v ≤ f32(R+η)` window with η=2⁻⁴⁰. The hashes, C1-style reference readbacks, and counts are consistent with the witness table in `report.md` (Round 2, witness and measured tables).

## Delay indexing and executability

The row defines N+D raw frames, frames `[0,D)` as zero, frame `j` as the mode-zero frame `j−D` for `D ≤ j < N+D`, then delivers raw frame `n+D` for `n ∈ [0,N)`. With N=8,365 and D=1,243, that is 9,608 raw frames. The probe passes at D and fails at D−1 and D+1. The row's first-block-only trim comparison fails all 16,730 channel-frames in this held case.

This agrees with engine §11.7: prepare latency before processing, align branches, trim the compensated head once, and drain the delay with silent input. The pinned `RangeRender::next_block` at `plugins-soundcraft@6d26c3317e52`, `crates/mix/src/offline.rs:95-137`, adds latency to the raw total and applies `skip = latency - done` across blocks. Thus D=1,243 over a 1,024-frame block requires the remaining 219 frames of trim in the next block. The row's raw indexing and delivered indexing are explicit and have no one-frame offset. The fixed C2 D=1,300 example also spans the first block as stated.

Each held clause names units and boundaries: rates, frame counts, block starts and short final blocks, raw versus delivered output, hash byte order/shape, parameter bits, zero policy, WAV type/rate/data length, and expected failures. The twin's consumed-parameter and gain echoes are directly comparable to the verifier's values. A gate implementation still has to supply the receipt verifier and frozen entry; the report says neither was run, so runtime integration remains unverified.

Round-one failures in RB17 and RB18 are now rejected by explicit clauses: first-block-only latency trim and delayed `render_range`; bypassed delay with no guest calls; f32 feedback/history and f32 DF1; 16-frame knots and block-edge ramp changes; parameter quantization and stale rate reuse; explicit PRNG/seed/draw witness in the report; signed-zero/subnormal rules; and WAV/header/data binding. The acceptance row also rejects do-nothing output. The row itself contains the oracle and witness constraints, while generator draw order and every drawn value are carried in the report/receipts as specified by X66's converted-row requirements.

## Product need, seams and X66

SC-06 is needed for the authored two-point parameter ramp: the SDK requires preserving ramp phase through splits and evaluating sample values (sdk.md:1949-1954), while the SoundCraft seam currently applies controls at block granularity (`seams.tsv`, SC-06, pinned `crates/mix/src/strip.rs::apply_params`). The held case crosses both 1,024- and 499-frame boundaries, so this is a real EQ automation requirement.

SC-07 is needed for the declared-delay phase and the latency-matched bypass. The app contract says prepared latency is read and that dry delay lines remain aligned during bypass (apps/soundcraft.md:131-140, 224-229). The seam is `compensate_delay` at `plugins-soundcraft@6d26c3317e52`, `crates/mix/src/lib.rs`, per `seams.tsv`. Those behaviors are essential to the row's delay-mode and bypass cases; these seams are not incidental additions.

The X66 status row in `docs/system/plan/joins/README.md` calls for the X67 edit walk when a host caches or reuses results. For these offline sinks, the round-two report records RB17's source inspection that each render creates a fresh renderer and no rendered result is reused. X67 therefore does not apply to SC038 as currently implemented. The report does not prove this with a runtime trace, so it remains a source-based finding, not a measured cache test. SoundCraft's live device path stays excluded consistently with X41 (LEDGER.md:370); the separate real-time path and its 100 µs bound are not credited here.

The SoundCraft app checkout HEAD is `ccb07e4539fa38a63793b11e21ced3a2f914e5fe`. The proposal hash command returned `c43687adfc16cbe6`. The product source pin used in this review is `plugins-soundcraft@6d26c3317e52`.

## Verification limits

The probe independently recomputed the witness input hash, both f64 reference outputs, midpoint counts, and the requested failing-frame counts. It did not run the app, plugin guest, receipt verifier, encoder/decoder, live path or actual latency-matched bypass. It also did not independently inspect the complete host call graph for result reuse; the X67 conclusion relies on the pinned source review recorded by RB17 and P09b.

Verdict SC038: accept c43687adfc16cbe6
