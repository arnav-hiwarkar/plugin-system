# RB143 · LC082 recomputation

I recomputed the row hash and the seed 1401 draw from the row and Round 6 report. The row is `49aeee9bba896ad3` (`lightcraft.tsv:83`; the gate manifest names this review as recomputation). The probe is dependency-free Rust, written before reading the P14f cache. Its SHA-256 is `5f9f82252b6fca9fae0351ca9cb1f94199d4d3abcb582d5552f9a06d47eec6b9`.

## Probe

Command:

```sh
TMPDIR=/home/ash/.cache/rb143-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb143-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb143-1213/model/Cargo.toml
```

Output:

```text
seed=1401 salts=604d77009c9b2fcc 45a8d26c21154ea6
strength_numerators=[747, 843, 917] dy=1 order=YVOFSE restarts=2
direct_restores_per_draw=680 direct_restores_eight=5440 without_right_pick_block=2720
clear_levels_per_draw=106 clear_levels_eight=848
A_swatches_with_right_pick_R_words=be0f6c8b bd3f3b64 3d3f3b64; report_words=be0f6c8b bd3f3b64 3d3f3b64
RB125_seed_1401_blue_C_correct=1.260562420 stale=0.711281240 gap=0.549281180
round5_item_only_counterexample: same current operands, different item id => C gap=0.0; admission margin required >0.00002
```

## Recomputed figures

The generator replay matches Round 6's seed 1401 salts, strengths, crop move, accepted order and two permutation restarts (`report.md`, “Draw replay”). For each path the block has 20 direct restores per pick: in each direction the distances occur 4, 3, 2 and 1 times. Thus `17 paths × 2 picks × 20 = 680` per draw and `680 × 8 = 5,440`. Removing the right-pick block leaves `17 × 20 × 8 = 2,720`, so the probe fails the required 5,440 assertion. This reproduces the report's falsifier: the right-pick two-step stale result is exercised; removing that block lets it pass 8/8.

The clear count is `15 ordinary paths × 6 levels + 2 L512 paths × 8 levels = 106` per draw, or 848 over eight draws. The round 6 admission checks scheduled substitutions at each level, including the other item's actual recipe and the item identity at handoff (`lightcraft.tsv:83`; `report.md`, “Clear admission and preserved checks”). The report's 848 item-identity-only comparisons have zero C delta; identity must therefore be checked directly rather than admitted by pixel difference.

For the item-only counterexample, take seed 1401 and hold the selected item's recipe and all pixel operands fixed while changing only the selected item identity. C is unchanged, so the required `>0.00002` admission margin is impossible under an item-only numerical comparison. This demonstrates why the round 6 rule distinguishes actual item/recipe substitutions from identity custody. It is not evidence that an item change alone should alter pixels.

At the exact A swatch with the right pick, the row's frozen source values give `f32(f32(B−A) × f32(s/1000))`; the probe independently gets the three reported binary32 words. At the blue G512 witness, the operand difference is 1.6875. Separate binary32 multiplies by 0.747 and by 0.843 followed by the 0.5 exposure factor reproduce 1.260562420 and 0.711281240, respectively. Their gap is 0.549281180, matching the Round 6 seed 1401 falsifier at output (388,3) (`report.md`, “Falsifiers”).

## Limits

This bounded recomputation did not run the LightCraft host, Wasm adapter, recorder, cache, renderer, or file sinks. It did not recompute the full-plane admission comparisons or independently validate every one of the eight draws. Those are unverified runtime and full-model claims, not counterexamples to the figures checked here.

Verdict LC082: accept 49aeee9bba896ad3
