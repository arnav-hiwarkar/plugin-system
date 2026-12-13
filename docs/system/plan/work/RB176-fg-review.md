# RB176 · FG062 recomputation

Checked the `FG062` row in `docs/system/plan/work/P16-figcraft-gates/figcraft.tsv:58` first, then the Round 7 section of `docs/system/plan/work/P16-figcraft-gates/report.md`. The installed join command reports row hash `69579fc92ac67c67`. The report specifies all three pair orders, conversion domains, run totals, the round 6 mutant trigger pair set, and the round 6 generator. I did not read writer scratch.

## Recomputed figures

The dependency-free Rust probe enumerates the pair domains and derives the input counts:

- Decoder: `256³ = 16,777,216` per pair; three pairs give `50,331,648`. Adding `196,867` round 6 plate inputs gives `50,528,515` per run.
- Encoder and screen pack: `Σ(a + 1)²` for alpha 0 through 255 is `5,625,216` per pair. Three pairs give `16,875,648`; adding `98,947` plate inputs gives `16,974,595` per run each.
- The decoder's pair inputs use all values for the pair and every alpha. The encoder's and screen pack's pair inputs use all legal premultiplied values. The probe checked the decoder and encoder formulas over one complete pair domain and the screen identity over the corresponding legal domain count.

F1 is caught by the `(R,G)` cube at `[1,255,0,1]`: the pinned decoder yields `[0,1,0,1]`, while the F1 fault yields `[0,0,0,1]`. The seeded round 6 decoder tuples had no F1 trigger. Removing the cubes therefore lets F1 pass those plates; with the cubes restored it fails. Both alpha-1 equal-channel faults also reproduce: truncation first fails at `[128,128,0,1]`, and rounding up first fails at `[1,1,0,1]`. Neither trigger occurs in the sampled round 6 tuples, so both pass with the cubes ablated and fail with them.

For the 8,128 pair mutants, I counted distinct sampled trigger pairs `(R,G)` with `R > 0`, `G − R ≥ 128`, and nonzero alpha. The per-draw kills are `24, 37, 21, 26, 33, 38, 29, 25`; the union is 229, leaving `8,128 − 229 = 7,899` that pass all eight draws. This matches the report.

## Draw replay

Using the report's SplitMix64 function, seed derivation, 33-word try stream, generation order and printed admitted-try counts, the probe reproduces the report's baseline, walk and third seeds and values for all eight draws. In particular, draws 1613 and 1614 reproduce all listed values and their reported try counts (3 and 10). The probe also reproduces the other six draws. The generated permutation indices and origin bits correspond to the report's class order.

The probe does not independently execute the full 128-state visibility/admission calculation. It replays each admitted try count reported in Round 7 and compares its generated values against the printed table. I did not test a live FigCraft guest, runner, PNG file, or app sink; the report itself identifies these as paper-model limitations.

## Probe

Source: `~/.cache/rb176-1213/src/main.rs`  
SHA-256: `0052a33994a41ef02972173c6fe1e7ff665a3269c612e99edff62c5c89092bb0`

Command:

```sh
TMPDIR="$HOME/.cache/rb176-1213/tmp" CARGO_TARGET_DIR="$HOME/.cache/rb176-1213/target" cargo run --offline -j 3 --manifest-path "$HOME/.cache/rb176-1213/Cargo.toml"
```

Output:

```text
cube_checks decoder_pair=16777216 encoder_pair=5625216 screen_identity_pair=5625216
attempt 1613 tries=3 words=33 seeds=ea8d10f3e891f7a5,ff1171b2eacabaab,1d76f6b69b170498
  base 0.422110 39.496209 5.071709 1.580247 550.183012; walk 0.590689 56.521214 27.903153 0.422077 46.248695 311.146441; third 0.953210 17.951462 19.088460 1.836042 53.066474 434.457544
  order=[3, 2, 0, 4, 6, 5, 1] remote=[false, true, true, false, true, false, false] report_match=true
attempt 1614 tries=10 words=33 seeds=40443263aae7398e,263f035e811deffd,2816be72d3a99b1d
  base 0.786616 65.226485 27.069425 1.851579 354.097378; walk 0.451715 57.450725 6.042365 0.395817 18.014527 478.556400; third 0.875760 82.909337 17.643413 0.678378 91.504402 569.203091
  order=[2, 6, 0, 5, 4, 1, 3] remote=[true, false, true, false, false, true, true] report_match=true
attempt 1615 tries=2 words=33 seeds=c235416c168e45ea,866c81c7f3674217,5a1b031a6520bf45
  base 0.910667 71.125348 15.890558 1.441177 317.018843; walk 1.453942 62.562541 31.636751 0.750277 94.399667 568.309799; third 1.671334 92.112544 37.841058 0.994574 69.633795 516.534985
  order=[5, 3, 0, 6, 2, 1, 4] remote=[false, true, true, false, false, true, false] report_match=true
attempt 1616 tries=2 words=33 seeds=84fe7a320edd8f63,eea9af462a212b7f,17beaebf7d6f5c45
  base 0.797481 46.790539 9.287467 1.254973 369.085904; walk 1.595015 98.672193 13.241756 1.597969 24.644215 337.463033; third 1.074474 44.186111 35.996434 0.367542 51.801391 328.386582
  order=[3, 6, 4, 0, 2, 1, 5] remote=[false, false, false, true, false, true, false] report_match=true
attempt 1617 tries=4 words=33 seeds=d33a3ba98e4d8d80,03485ee58c97b250,8847cb737cc11571
  base 0.227192 72.896784 7.477445 1.267068 366.903107; walk 1.401781 91.221518 15.922079 0.921645 93.887492 342.830249; third 0.517482 84.619098 3.738791 0.348192 51.159160 482.589427
  order=[0, 1, 4, 2, 3, 5, 6] remote=[true, false, false, false, false, true, true] report_match=true
attempt 1618 tries=1 words=33 seeds=98d979640e746963,e1f191895b9705d2,b5f0cc4cc7d28c36
  base 0.922453 31.862284 29.532176 1.405500 439.414247; walk 1.156456 16.956734 18.641794 0.420638 26.234787 338.325902; third 1.579054 58.470554 22.911262 1.526187 71.071908 413.994422
  order=[5, 3, 4, 6, 2, 0, 1] remote=[false, false, true, true, false, true, false] report_match=true
attempt 1619 tries=1 words=33 seeds=ca7c013c29265d3a,9c1bd476ada7f781,2389632ab4b5ab5c
  base 0.605286 70.577252 21.899551 1.849617 429.487050; walk 0.687347 27.052082 4.274019 0.558014 69.192396 553.353962; third 0.285242 46.053722 38.995689 1.533031 43.116710 301.933664
  order=[1, 5, 0, 4, 2, 3, 6] remote=[false, true, false, true, true, true, false] report_match=true
attempt 1620 tries=1 words=33 seeds=46de8c73f6b6648d,026f60d94fef10f2,a0bf5faf945cf192
  base 0.695440 39.499799 10.905431 1.470177 329.794240; walk 1.409592 67.099727 29.775503 1.145196 88.012574 559.150035; third 1.675246 63.943853 20.317659 0.572661 55.599728 323.249130
  order=[1, 3, 2, 0, 6, 4, 5] remote=[false, false, true, true, true, false, true] report_match=true
round6_family_per_draw=[24, 37, 21, 26, 33, 38, 29, 25] unique_killed=229 pass_all=7899
decoder_cube_per_pair=16777216 decoder_cube_total=50331648 decoder_round6=196867 decoder_run=50528515
encoder_screen_pair=5625216 cube_total=16875648 plates_each=98947 run_each=16974595
F1_cube_first=[1,255,0,1] reference=[0,1,0,1] fault=[0,0,0,1]
alpha1_equal_input=[128,128,0,1] reference=[1,1,0,1] truncation_fault=[0,0,0,1] round_up_fault=[1,1,0,1]
round6_decoder_tuples=2048 seeded_f1_hits=0 seeded_red_eq_green_alpha1=0
counterexamples F1_cube=fail F1_ablated=pass alpha1_truncate_cube=fail alpha1_truncate_ablated=pass alpha1_round_up_cube=fail alpha1_round_up_ablated=pass
```

Run date: 2026-12-13 22:34 UTC. The probe completed in under two seconds. I found no mismatch in the recomputed counts, counterexamples, mutant totals or admitted draw values.

Verdict FG062: accept 69579fc92ac67c67
