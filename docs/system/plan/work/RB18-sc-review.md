# RB18 independent recomputation: SC038

## Independent probe, before report comparison

I read the SC038 row in `docs/system/plan/work/P09-soundcraft-gates/soundcraft.tsv` and implemented its equations in a dependency-free Rust probe under `~/.cache/rb18-1213/`. The probe normalizes exactly as the row states: coefficients are the unnormalized `b0..a2` values, and the direct-form-I recurrence divides the output expression by `a0`. This is not ambiguous in the formula itself.

The probe searches an explicit integer attempt seed and rejects infeasible draws. Seed 2270 produced a jointly feasible witness:

- `B2=141` frames, `N=8214` frames, `F=2737.75 Hz`, `Q=2.0078`, `g_a=-8.683 dB`, `g_b=10.547 dB`, `s=756` samples, `L=1299` samples, `D=913` samples.
- `N mod 16=6`, `N mod B2=123`; `B2` is odd. `F` is 0.25 Hz from a whole hertz and 0.05 Hz from a tenth-hertz grid point. `Q` is 0.0022 from a 0.005-grid point. Both gains are 0.002 dB from the nearest 0.005-grid point.
- `s mod 16=4`, `L mod 16=3`, `s mod B2=51`, `(s+L) mod B2=81`; the lane crosses 2 multiples of 1024 and 9 multiples of B2, and `s+L+1024=3079 < N`. `D mod 16=1`, `D mod B2=67`.
- The generated channel buffers differ. Every base sample is on the `k/1024` grid; the required signed impulse additions are applied at sample 0, sample `N−1`, and both sides of every 1024- or B2-frame edge.

For C1 at 48,000 Hz, the f64 reference followed by one f32 rounding per output yields channel samples 0–2 `1.067483425`, `0.125529870`, `0.103547201`. Its interleaved little-endian f32 buffer is 32,768 bytes and has SHA-256 `6e743df64ff5d69071b83ccfff92ee34482f016576e0127080b6d622f837c838`. This agrees with the three rounded values stated by the row.

Flipping the two feedback signs diverges at held sample 1, channel 0: correct `-0.010303772`, flipped `-1.1640792`; the maximum absolute difference is infinite after the flipped recurrence becomes non-finite. Thus the probe distinguishes the stated feedback signs.

Probe command:

```sh
cargo run --manifest-path /home/ash/.cache/rb18-1213/Cargo.toml -j 3 --offline --quiet
sha256sum /home/ash/.cache/rb18-1213/c1-output.f32
```

Probe output:

```text
seed=2270 B2=141 N=8214 F=2737.75 Q=2.0078 ga=-8.683 gb=10.547 s=756 L=1299 D=913
constraints: odd_B2=true N_not_multiple_16=true N_not_multiple_B2=true f1_margin=0.250000 f0.1_margin=0.050000 q0.005_margin=0.002200 ga0.005_margin=0.002000 gb0.005_margin=0.002000 crosses_1024=2 crosses_B2=9 s_mod16=4 L_mod16=3 s_modB2=51 (s+L)_modB2=81 D_mod16=1 D_modB2=67 channels_differ=true
held_oracle_samples=0.352361470,-0.010303772,-0.031284660 wrong_feedback_max_abs_margin=inf first_sign_flip_mismatch=Some((1, 0, -0.010303772, -1.1640792))
C1 samples=1.067483425,0.125529870,0.103547201 output_bytes=32768 (interleaved little-endian f32)
6e743df64ff5d69071b83ccfff92ee34482f016576e0127080b6d622f837c838  /home/ash/.cache/rb18-1213/c1-output.f32
```

## Clause executability and units

The row names sample rates (48,000 and 44,100 Hz), bounce block size (1,024 frames), the held block size `B2` in frames, latency `D` in samples, and range endpoints `[0,4096)` / `[0,N)`. It gives the clip and held-input sample indices, dispatch block start and frame count, lane start and length, delay flush, and C1 readback indices. Most operations and checks are actionable as written.

The row does not define the PRNG, draw order, or mapping from its recorded attempt seed to the constrained values. A reviewer cannot recreate a given held input from the seed alone; the report must provide a complete witness or a specified generator. Also, “the first D raw returns” and the compensated output need explicit indexing across the delay flush to make the receipt-to-output mapping directly executable. I will check the report for these details before deciding the gate.

## Comparison with P09 report

I then read `docs/system/plan/work/P09-soundcraft-gates/report.md`. The report witness is feasible: the independently checked input file is 88,864 bytes and its SHA-256 matches the report's `1a8687d06ae6e6b4de770bb5bfab21654a776afdd73ab66d4ee98ba58d7c78a3`. Its reported C1 readbacks agree with my C1 computation to the displayed precision. The report's coefficient normalization (divide each coefficient by `a0`, then omit the final division) is algebraically equivalent to the row's unnormalized coefficients and explicit `/a0`; the row resolves that normalization choice.

I independently recomputed each named wrong-host/guest maximum on the report's held input and parameters. All table values agree to displayed precision; margins are maximum absolute error divided by `1e-6`:

| Wrong implementation | Maximum absolute error | Margin |
|---|---:|---:|
| Do nothing / dry input | 1.541625e-1 | 154,162.5× |
| Gain rounded to 0.01 / 0.005 dB | 4.449667e-5 / 4.449667e-5 | 44.5× / 44.5× |
| Q rounded to 0.01 / 0.005 | 2.489105e-4 / 1.949499e-4 | 248.9× / 194.9× |
| F rounded to 1 / 0.1 Hz | 4.623221e-5 / 9.254605e-6 | 46.2× / 9.3× |
| Block-start parameters, 1024 / 171 frames | 9.681378e-2 / 3.056294e-2 | 96,813.8× / 30,562.9× |
| Ramp stopped at first edge, 1024 / 171 frames | 1.731616e-1 / 1.906812e-1 | 173,161.6× / 190,681.2× |
| State reset each block, 1024 / 171 frames | 9.216159e-2 / 9.847556e-2 | 92,161.6× / 98,475.6× |
| Boundary sample repeated, 1024 / 171 frames | 9.318302e-1 / 1.002880 | 931,830.2× / 1,002,880.1× |
| Output one sample late | 1.002880 | 1,002,880.1× |
| No latency flush | 5.857135e-1 | 585,713.5× |
| Latency not compensated | 7.069000e-1 | 706,900.0× |
| Latency rounded to 16 / 1024 frames | 7.957820e-1 / 7.069000e-1 | 795,782.0× / 706,900.0× |
| 48 kHz cached or coefficients reused at 44.1 kHz | 2.892974e-2 | 28,929.7× |
| Channels swapped / right channel dry | 1.115038 / 1.414849e-1 | 1,115,037.9× / 141,484.9× |
| Automation ignored | 2.624731e-1 | 262,473.1× |
| Ramp re-anchored at 1024 / 171 frame edges | 7.450581e-9 / 5.960464e-8 | 0.0075× / 0.0596× |

The last implementation is caught by the exact byte-equality comparison across partitions, despite being well inside the per-sample tolerance. The independent f32 direct-form-I recomputation is another result relevant to the gate: its maximum absolute error is `6.119085e-7`, or `0.6119×` tolerance. It therefore passes the held per-sample oracle. Per-sample f32 output bytes remain deterministic across block partitions for this stateless-per-sample recurrence, so the byte-equality condition does not exclude it. Yet the row says the frozen entry must compute in f64 and round once to f32. No receipt or behavioral threshold distinguishes this required precision from the f32 implementation; the report itself confirms it falls within tolerance. This is a passing implementation that violates a normative row clause, so the acceptance criterion does not enforce the full stated requirement.

The report's held seed is a valid witness when paired with its listed parameters and input. I could verify the supplied cached input bytes, their hash and all output margins. The row does not define the PRNG or draw order, so its seed cannot by itself recreate those bytes from the normative row; the report says its probe has its own draw order. This leaves the feasibility witness reproducible only with extra scratch implementation details, though a gate reviewer can still generate another constrained draw.

Independent margin command:

```sh
cargo run --manifest-path /home/ash/.cache/rb18-1213/Cargo.toml --bin rb18-compare -j 3 --offline --quiet
```

Its output reproduced the report's values above. The C1 SHA-256 command and output are recorded in the independent-probe section. I did not run the app, guest, adapter, or bounce; those behaviors remain unverified as the P09 report states.

Verdict SC038: reject 3e2e370fb4aaa83b
