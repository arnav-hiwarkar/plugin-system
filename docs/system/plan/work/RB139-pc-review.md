# RB139 · PC035 recomputation review

## Scope

Reviewed the PC035 row at `docs/system/plan/work/P11-photocraft-gates/photocraft.tsv:34`, its pinned PhotoCraft source at `6f2c920b2f23`, and Round 7 in the committed `report.md`. The row hash command returned `430c40a64ee2f387`.

The row gives a deterministic quantizer control, 122 credited strength words, three distinct held values for each live history axis, and the H draw generator and admission order. The committed report records eight seeds, attempts, complete tuples, H input hashes and the model’s stale-plane table. The report labels the numeric results as model evidence; native adapter, cache observations, application codecs and publication remain runner work.

## Quantizer and strength set

I wrote a dependency-free Rust probe under `~/.cache/rb139-1213/`. It widens the row’s f32 inputs exactly, computes the oracle in f64, rounds to binary16 with nearest-even, and compares the requested alternatives. It also generates the 120 H words from `(602+5k+b)/1000` plus `0.5` and `1.0`, and checks count and distinctness. The program contains no code comments.

Probe command:

```text
cd /home/ash/.cache/rb139-1213 && cargo run --offline -j 3
```

Probe source SHA-256: `b9735e769f325304e9a46b33b1646d2aa8218c630f1f6db9543fa5df9552bea8`.

Output:

```text
strength_count=122 unique=122 expected=122
strength_bits=3f000000 3f1a1cac 3f1a5e35 3f1b645a 3f1ba5e3 3f1cac08 3f1ced91 3f1df3b6 3f1e353f 3f1f3b64 3f1f7cee 3f208312 3f20c49c 3f21cac1 3f220c4a 3f23126f 3f2353f8 3f245a1d 3f249ba6 3f25a1cb 3f25e354 3f26e979 3f272b02 3f283127 3f2872b0 3f2978d5 3f29ba5e 3f2ac083 3f2b020c 3f2c0831 3f2c49ba 3f2d4fdf 3f2d9168 3f2e978d 3f2ed917 3f2fdf3b 3f3020c5 3f3126e9 3f316873 3f326e98 3f32b021 3f33b646 3f33f7cf 3f34fdf4 3f353f7d 3f3645a2 3f36872b 3f378d50 3f37ced9 3f38d4fe 3f391687 3f3a1cac 3f3a5e35 3f3b645a 3f3ba5e3 3f3cac08 3f3ced91 3f3df3b6 3f3e353f 3f3f3b64 3f3f7cee 3f408312 3f40c49c 3f41cac1 3f420c4a 3f43126f 3f4353f8 3f445a1d 3f449ba6 3f45a1cb 3f45e354 3f46e979 3f472b02 3f483127 3f4872b0 3f4978d5 3f49ba5e 3f4ac083 3f4b020c 3f4c0831 3f4c49ba 3f4d4fdf 3f4d9168 3f4e978d 3f4ed917 3f4fdf3b 3f5020c5 3f5126e9 3f516873 3f526e98 3f52b021 3f53b646 3f53f7cf 3f54fdf4 3f553f7d 3f5645a2 3f56872b 3f578d50 3f57ced9 3f58d4fe 3f591687 3f5a1cac 3f5a5e35 3f5b645a 3f5ba5e3 3f5cac08 3f5ced91 3f5df3b6 3f5e353f 3f5f3b64 3f5f7cee 3f608312 3f60c49c 3f61cac1 3f620c4a 3f63126f 3f6353f8 3f645a1d 3f649ba6 3f65a1cb 3f65e354 3f800000
quantizer_inputs v=3e99a6b5 b=3f40068e s=3f1a1cac
oracle64=0.57100000861883160 candidate_f32=0.570999980 candidate_bits=3f122d0e
red_only=2.0365893938e-5 taps_only=6.0209989357e-5 stated_f64=8.0575883295e-5 both_half_f32=8.0614125729e-5 f32_return_difference=8.0585479736e-5
output_half=1.9922736883e-4 output_half_f32=1.9919872284e-4 step005=8.9999917746e-4 step01=8.9999917746e-4
```

The row’s specified f32 return difference reproduces as `8.0585479736e-5`; evaluating the two expressions in binary64 gives `8.0575883295e-5`, matching RB116’s nearest reading. The hard counterexample separates the alternatives: red-only is `2.0365893938e-5`, taps-only is `6.0209989357e-5`, and f32 step quantization is `8.9999917746e-4`. The table’s binary16-input f32 result is `8.0614125729e-5`. These are distinct readings of the arithmetic, as the report explains; all exceed the row’s `2e-5` threshold.

The falsifiable list check passed at 122 distinct words. Removing one generated strength made the probe exit nonzero with `strength_count=121 unique=121`.

## History and held draws

At the pinned source, `history.selectState` in `crates/engine-core/src/cmd/history_select_cmds.rs:22–86` moves to the requested cursor and bumps the revision once. Linear `history.deleteState` in `crates/engine-core/src/cmd/history_cmds.rs:64–86` calls Undo once for each removed current or earlier state, then clears redo. `History::record` in `crates/ops/src/lib.rs:178–221` allocates a fresh row ID and clears redo on the linear path. This agrees with the row’s one-command checks and the report’s span-three expectations.

The Round 7 report lists the following minimum associated-plane errors for substituting the pre-command plane on each three-row history operation. These are the report’s model results, not native-runner measurements:

| Class | Three-row backward select | Three-row forward select | Three-row deletion |
|---|---:|---:|---:|
| P | 0.146956 | 0.146956 | 0.146956 |
| strength | 0.023218 | 0.023218 | 0.023218 |
| opacity | 0.018581 | 0.018581 | 0.018581 |
| S | 0.022681 | 0.022681 | 0.022681 |
| K | 0.014223 | 0.014223 | 0.014223 |
| M | 0.410530 | 0.410530 | 0.410530 |

The minima all exceed the row’s `1e-5` correctness tolerance. The report also says the equivalent stale-plane substitution escapes at distances one and two and that removing the span-three paths lets it pass. I checked the pinned command semantics, but did not independently rebuild the full H oracle to regenerate these six numeric minima.

The committed report supplies reproducible held-draw data. For example:

- Seed 1213, attempt 2, salt `680021562`; level words `3e16d814`, `3f526a5d`. Its baseline, walk and branch tuples are `(P0, 3f1ba5e3, 3f2b851f, 256,256,256)`, `(P1, 3f5e353f, 3f19999a, 258,254,258)`, and `(P2, 3f245a1d, 3f666666, 252,260,260)`. The reported shuffle is `M K S o s P`. Its H input-sequence SHA-256 is `5fac6c7c185560c1d8fc330677773b45a67441a609cad0ca46f19b43d1b26cc7`.
- Seed 1214, attempt 3, salt `1357646868`; level words `3e06703e`, `3f5d1a3a`. Its three tuples are `(P0, 3f283127, 3f4f5c29, 256,256,256)`, `(P1, 3f3f3b64, 3f400000, 253,255,253)`, and `(P2, 3f516873, 3f1c28f6, 252,252,252)`. The reported shuffle is `o S M P s K`. Its H input-sequence SHA-256 is `60a4f815e870e3726a46706448af459ef76555ea3524d12cfab33051c46ab5d0`.

The row and committed report state the draw stream, rejection order, fixture construction, exact values, and hash packing needed to replay these rows. I did not independently regenerate the H byte streams or their SHA-256 values in this bounded pass. This is a limit on my recomputation, not evidence of an unreplayable draw: the report contains the inputs and all eight output hashes.

## Verdict

The checked quantizer readings, strength count/list and one-strength-removal control reproduce. The pinned history source agrees with the report’s state and deletion semantics. I found no concrete mismatch or infeasible witness. Native behavior and independent regeneration of the history minima and H byte hashes remain runner/recomputation limits.

Verdict PC035: accept 430c40a64ee2f387
