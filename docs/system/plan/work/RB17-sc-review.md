# RB17 · SC038 offline bell review

**Reject SO1/SC-R1.** A host that trims at most one block of latency passes every required run. On the writer's own input, the missing delayed in-memory run would return **all 22,216 channel samples outside tolerance**.

**Measured · 13 December 2026 UTC.** From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash soundcraft SC038 docs/system/plan/work/P09-soundcraft-gates` printed `3e2e370fb4aaa83b`. This matches [the manifest](P09-soundcraft-gates/gates-soundcraft.tsv#L2). I wrote my findings on [the row](P09-soundcraft-gates/soundcraft.tsv#L2) before reading [the writer's report](P09-soundcraft-gates/report.md#L57). Only the row binds the gate ([X66](../joins/README.md#L41)).

## One shared trim bug passes every draw

**Source.** A user automates a stereo track EQ and compares an in-memory mix with the delivered WAV. The operation is `audio.effect@1` in `RenderMode::Offline`, permission `none` ([kinds:806–818](../../kinds.md#L806), [SDK:1902,1949–1954](../../sdk.md#L1949)). Paths below start at `plugins-soundcraft@6d26c3317e52:crates/`. The seam is `mix/src/strip.rs:427–456` (`run_inserts`). Today's `apply_params` reads at block start (584–620). The proposed contract requires preparation before processing and one compensated head trim ([engine:1993–2001](../../engine.md#L1993)). The pinned `RangeRender::next_block` already carries the untrimmed balance across blocks (`mix/src/offline.rs:95–137`).

**Hypothesis · passes.** Replace that balance with a first-block-only skip of min(D, block), still drain D and deliver the first N frames after the skip. Leave the guest, receipts, failures and product modes alone. C1 has D=0. C2 trims 300 frames at block 1,024, including the delayed dry path. C3 still aborts. H draws at most 997 frames of latency and uses delay only on the 1,024-frame bounce. Its only `render_range` call uses mode zero. B uses mode zero too. No null exercises D larger than the block. This bug needs no special casing by sink or seed. Even the uncredited product tests can keep their correct responses and dry offsets. A do-nothing entry still returns the dry impulse (1, 0, 0) and reports 0 frames instead of 300.

**Measured.** D=762 frames needs four complete 171-frame skips plus 78 frames. Trimming just 171 leaves 591 frames of delay. The first left sample is 0 instead of 0.45839563. Peak absolute error is 0.698820 full scale. The same faulty trim at block 1,024 changes zero bytes. Carrying the balance at both sizes reproduces the mode-zero bytes (`results:15–21`).

**Paper · minimal H edit.** “Require D > B2. Immediately after the A delay bounce, render A from reset in delay mode through `render_range` at B2. On both sinks receipt N+D raw frames, the first D zero per channel, then exactly N frames matching the mode-zero A bytes after dropping D. Require contiguous cold dispatches at the requested block size with a short last block as needed. A trim confined to the first block fails.” Apply the same check to delayed bypass with X as the reference and zero guest calls. Qualify “every run dispatches” and the wet R comparison as applying only to active inserts. For the two-rate claim in [P09:55](P09-soundcraft-gates/report.md#L55), repeat the sink pair in B. Presently a 48 kHz-only in-memory sink also passes.

## Five attacks

Outcomes are paper judgments on the row. Numbers are measured maximum absolute errors in units of full scale against unrounded f64 R over both channels. The sample bound is 1e−6.

| Attack | Outcome and deciding clause |
|---|---|
| Store the two feedback samples in f32, keep coefficients and arithmetic in f64 | **Passes observable C1 and H checks** on both draws below. Violates the stated f64 algorithm. Every partition and delay copy can share the same error. The recomputed SHA-256 binds the actual samples. No clause compares their bits with independently rounded R. |
| Compensate only the bounce | **Passes** because H uses `render_range` only at zero delay. Omitting all 762 frames of trim there would give 0.706900 error. **Reverse fails** C2. The uncompensated WAV starts at 0 instead of 1.0674834 and cannot equal C1. H also requires the delay bounce to match mode zero. |
| Use one gain at each block midpoint | **Fails H** against R and across partitions. At 48,000 Hz the errors are 0.177645 at 1,024 frames and 0.0267213 at 171 frames. C1 alone has constant gain. |
| Dither the writer input or round through signed 24-bit PCM and back | **Fails** C1's decoded-data hash and H's exact data comparison whenever a sample bit changes. C1 clips from 1.0674834 to 0.9999999 at frame 0 with signed PCM scaled by 2²³. The probe changed 5,254 channel samples. A dither with no changed output bits has no observable effect. |
| Cache by whole input and parameters without block size | **Fails on a hit** between A mode-zero runs. H requires cold dispatch for every active block and no hit, even if the audio matches. **An unused key passes.** A per-block hash can miss simply because the byte spans differ. This gives no evidence about warm correctness. |

### Precision and automation

**Measured** (`results:1–14,24–38,42–49`). The corner changes only F and Q on the same input. It meets H. The final row is deliberately outside H.

| Input | f32 feedback only, 48,000 / 44,100 Hz | f32 coefficients and recurrence, 48,000 / 44,100 Hz |
|---|---|---|
| C1, 2,000 Hz, Q 2 | 1.457e−7 / unscheduled | 2.120e−7 / unscheduled |
| H, 1,890.25 Hz, Q 1.3428 | 1.368e−7 / 1.625e−7 | 7.322e−7 / 6.588e−7 |
| H corner, 1,500.25 Hz, Q 2.3975 | 1.920e−7 / 1.912e−7 | 9.694e−7 / **1.018e−6** |
| Stress only, 60.25 Hz, Q 12 | 1.754e−5 / 1.253e−5 | 9.814e−5 / 5.107e−5 |

**Measured · second passing host.** Interpolate between already rounded f32 knots every 16 frames from s, independent of block boundaries. This violates [SDK:1949–1954](../../sdk.md#L1949) while keeping the frozen guest in f64. On H, 317 gain frames change. At 48,000 and 44,100 Hz respectively, 904 and 840 output samples change bits. Errors stay below 3.12e−8. Both partitions agree byte for byte. The block-edge null cannot detect it.

**Paper · fix.** Require the twin to echo the consumed f32 gain sequence and compare every bit with the independently evaluated SDK ramp. Require a held witness where rounded-knot interpolation differs. For the frozen entry check raw C1 frame 1 against the exact f32 reference (0.12552987 versus 0.12552978 with f32 history). Keep the general cross-engine tolerance. Specify f64 feedback storage explicitly.

**Measured · grid.** H places F directly on both 0.01 and 0.005 Hz grids. Rounding 1,890.25 Hz to either changes zero samples (`results:22–23`). Limit the fine-step claim and null to Q and gain. Name 0.1 Hz and 1 Hz for F. To test finer F rounding, draw off those grids and check the received f32 parameter bits.

## Fixture and sink checks

- **Source and measured.** Replace C1 “pan centre” with “stereo pans [−1,+1], no pan automation”. The two panners are independent (`engine/src/cmd/mix/tests.rs:416–427`, `mix/src/lib.rs:752–758`, `mix/src/automation.rs:168–176`). Both centred means both outputs sum L+R (`mix/src/pan.rs:98–115,315–322`, `dsp/src/pan.rs:32–36`). That gives 2.1349669 on C1 frame 0 and 2 on dry. The default pair gives identity.
- **Measured and hypothesis.** Before denormal handling, C1 has 737 negative zeros per channel from frame 2,492 onward and 432 subnormals per channel (`results:7`). Adding a negative zero to a positive-zero accumulator can lose its sign (`mix/src/pan.rs:304–311`). Define the frozen entry's zero and flush policy before hashing its return ([engine:1976–1985](../../engine.md#L1976)). Bind the WAV to the actual post-mix writer input byte for byte. Retain raw dispatch hashes separately. Actual host handling is unverified.
- **Hypothesis · passes data checks.** A writer stamping 48,000 Hz on B's correct 44,100 Hz data can receipt its own file hash. H checks the data chunk and prepare rate. Require independent validation of the WAV header, float32 stereo, session rate and exact frame count on every bounce. The native encoder receives the session rate at `engine/src/io.rs:393`.

## X67 and reproducibility

**Source · no rendered-result reuse found on either tested path.** `Bounce::new` creates a fresh `RangeRender` at 1,024 frames. `render_blocks` pulls each block and `fill` clears and repopulates the writer buffers (`engine/src/io.rs:401,457–495,618–625`). `render_range` allocates a new output and renderer. Each renderer creates a fresh offline mixer and renders into scratch on every pull (`mix/src/offline.rs:13–34,67–73,82–100`, `mix/src/lib.rs:427–464`). The streamed PCM cache holds source blocks (`mix/src/stream.rs:68–86`). This does not trigger X67 for these sinks. “Preview” here means the row's in-memory render only. Main SoundCraft HEAD `ccb07e4539fa38a63793b11e21ced3a2f914e5fe` has the same offline source blob and bounce calls at `crates/engine/src/io.rs:422,480–482`. If rendered reuse arrives, H never edits the gain lane alone after a warm hit. Keep endpoints fixed and move only s on each sink, then compare all samples with current R under X67.

**Measured · feasible draw.** Dependency-free Rust in `~/.cache/rb17-1213/src/main.rs:9–51,79–131,149–end`, run with `cargo run --offline -j 3`. Replaying seed `0x5C03812130000006` regenerated [P09's witness](P09-soundcraft-gates/report.md#L61). The 88,864 interleaved input bytes matched by `cmp` and SHA-256 `1a8687d06ae6e6b4de770bb5bfab21654a776afdd73ab66d4ee98ba58d7c78a3`. Two distinct channels, 150 impulse positions each. N=11,108, B2=171, D=762 frames. The −7.998 to +8.268 dB ramp spans samples 730–2,606 across both block grids. The witness also meets D>B2.

**Unverified.** No app, guest, decoder, encoder or receipt verifier ran. Measurements cover the arithmetic and buffer models only. Live timing and recording remain outside this offline review ([B2, X41, X64](../LEDGER.md#L356)).

Verdict SC038: reject 3e2e370fb4aaa83b
