# RB32 · Independent MN112 review

**14 December 2026.** Row read before P12 report and probe. Scratch probe: `~/.cache/rb32-1213/`; dependency-free Rust, no code comments.

## Result

Reject MN112 at hash `830abc3bcf1cc720`.

The main blocker is the row's X67 contract. It was written against parts (1)–(9), while the current rule includes (10)–(12) (`docs/system/plan/joins/README.md:41`; `docs/system/plan/LEDGER.md:419`). MN112 does not:

1. Run the isolated small phase steps from five covering-array states. It runs them only from the restored baseline.
2. Present out-of-range inputs or state the credited input range. Its drawn greys and all generated values stay in [0,1].
3. Redraw the walk order until its last class has a third value. It says only “a uniformly random order”; reconnect and exchange have no third value.
4. Skip already-baseline classes on the reverse return pass, while requiring every other return to change output.

These are required executable checks, not report-only obligations. The row is not executable to the current X67 rule, so eight admitted draws cannot close it.

## Independent recomputation

I wrote the probe before reading P12's report. It implements the row's triangle function and f64 weighted-average reference at 64×64 preview and 128×128 bake. For draw 1 it enumerated the 1,024 one-edit transitions for each sink; the resolution class is counted but skipped in the minimum calculation because this probe does not implement the row's cross-resolution resampling comparisons. Thus it confirms the count and same-resolution margins, but not the full resolution admission test.

Command, from `~/.cache/rb32-1213/`:

```text
cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb32-1213/Cargo.toml -- 2.03425 3.473474 4.2838535 4.739095 3.3914936 6.131787 0.1043266 0.54051805 0.8907481 0.34939295 0.21718669 0.5863732 0.52087885 0.22407709 0.5717009 0x2c2692ff77ed5c25
```

Output:

```text
seed=3181391812710194213 preview N[0]=0.299336926271 D[0]=0.259977010596 N[last]=0.083861081898 D[last]=0.147740200577
bake N[0]=0.253705988393 D[0]=0.236208820150 N[last]=0.119327009978 D[last]=0.166213652409
transitions_per_sink=1024 min_N=0.038951711551 min_D=0.013402561780 total_two_sinks=2048
preview_reuse_max_error N=0.055654137917 D=0.028989063356
upstream_ID_cache_stale N max errors pA=0.105753416683 g=0.039079759775 o=0.038951711551
first_input_only_N_max_error=0.562220656665
binary16_all_steps_N_max_error=0.000994013748
quantizer_N_errors_half_0.01_0.005_equal=[0.000009919068, 0.002427103338, 0.001124140436, 0.170929665084] smallest=0.000009919068
```

The 2,048 figure is correct: eight classes × 2⁷ contexts = 1,024 directed transitions **per sink**, and the row has preview and bake. The smallest same-resolution output transition I measured is `1.340256178e-2` (preview); N's smallest measured change among non-resolution classes 1–6 is `3.895171155e-2`. These values match the writer's draw-1 figures within 1e-6, though the resolution class remains unchecked. The reference runs independently at both sink sizes.

The two named cache faults fail in this model. Keeping the old N after pA, g or o changes misses by up to 0.10575, 0.03908 and 0.03895. Reusing the preview N plane in the 128 px bake gives up to 0.05565 N error. The first-input-only implementation misses N by 0.56222.

For weight quantization, my 0.01 and 0.005 grid errors are 0.002427103 and 0.001124140, within 1e-6 of the report's rounded draw-1 values. My binary16 model rounds each intermediate and gives 0.000994014, which differs from the report's 0.000433 first-failure result by more than 1e-6. The row does not pin the binary16 operation order; this result is therefore a reproducibility discrepancy, not evidence that the binary16 fault passes. My simplified weight-only half rounding is also not the row's named binary16 guest and produces an incomplete minimum quantizer result. The reported eight-draw minimum `1.435683e-4` is not a draw-1 value and was not independently recomputed here.

The exact row hash command prints `830abc3bcf1cc720`.

## Other row issues

- **Compute route:** `compute` claims both `host-kernel,gpu-plan`, but no receipt or assertion identifies which route ran. The dispatch receipt binds inputs and output delivery; it does not guard the GPU-plan credit. A route-specific test or an explicit uncredited route is needed.
- **Seams:** the row lists MC-01–06, MC-09–10, MC-15–16 and MC-25. Its new acceptance also executes graph edits, undo, parameter edits, preview output inspection and bake export, which use MC-07, MC-08, MC-13, MC-17, MC-21 and MC-22. Those seams are absent from the row. At the pinned MaterialCraft revision `66008fcf601f`, `node_execution.rs:70–80,269–334` confirms that native cache keys chain upstream result keys and a hit returns cached output without a receipt; `material_options.rs:81–131` confirms bake cooks through the session cache. The rebuild clause correctly prevents an unreceipted host hit from earning credit.
- **EXR and arithmetic:** the single-channel F32 EXR/raw-value claim is not measured; the source evidence cited is help text. The row also leaves host float operation order open. These limits should remain explicit until a host cook and decoded export exercise them.

## Verification limits

Scratch command completed under `cargo run --offline -j 3`; no app checkout ran Cargo. I did not run MaterialCraft, decode an EXR, verify the full resampling admission, execute the fixed phase-step plates, or recompute all eight draws and eleven fault implementations. The probe output and source reads are in `~/.cache/rb32-1213/`. The review file is the only repository file written.

Verdict MN112: reject 830abc3bcf1cc720
