# RB186 · MaterialCraft MN112 recomputation

## Checks

The row hash command returned `c8b61a3775d459bf`. Comparing the candidate TSV with the installed `docs/system/plan/joins/materialcraft.tsv` shows one changed row: MN112. The candidate retains all row IDs.

I built and ran a dependency-free Rust probe with `cargo run -j 3 --offline`; `TMPDIR` and the target directory were under `~/.cache/rb186-1213/`. The probe source SHA-256 is `8b742231a920adf520729de2012baf3d8883380fa41ae302cf20351acb3039e9`.

- The 19 printed witness decimals reproduce their reported f32 words.
- The q witness rounds from 0.6765 to binary16 0.67626953125. The stated D gap recomputes to 2.304911613e-4, consistent with 2.3049e-4.
- The first five SplitMix64 unit values from accepted draw seeds 1 and 2 reproduce the report's pA, pA′ and pA″ values. I did not replay their full candidate admission.
- Two inherited round-4 figures spot-checked: the key collision at 0.25027 and 0.25032 maps both requests to 501; the case-6 N value recomputes to 1.499999962e-5.

## Finding

The inherited case-6 D value in the round-4 report does not reproduce from its stated constants and reference. The report gives `c1 = 1.5e-5`, `c2 = -1/6 + 2e-5`, background `h = 0.5`, and opacity `q = 0.75`, then reports D4 near `1.500546932e-5` at the right-hand witness. Using those constants as f32 inputs, the pinned processor's f32 expression yields right-hand N `-1.666466742754e-1`; the stated f64 reference `(1-q)h + qN` yields D `1.499429345131e-5`. The discrepancy is about `1.12e-8` grey units. The recomputed value remains inside the stated `(1e-5, 2e-5)` witness band, so this does not erase the flush discriminator, but the reported figure is not reproduced.

## Limits

I did not independently recompute all 54 rounding guests, the 57 witness ablations, all eight draw admissions, all 34 catalogue entries, or the full walk and sink measurements. In particular, admission's legality and reference-only inputs were not independently traced. No live adapter, runner, cache, GPU or bake was executed. These remain unverified here.

Verdict MN112: reject c8b61a3775d459bf
