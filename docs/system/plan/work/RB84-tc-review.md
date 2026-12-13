# RB84 · TG174 round 3 recomputation

**Paper and measured · 13 December 2026 UTC.** Candidate hash from the required `xtask` command: `23a949c0c65b5a90`. I read the TG174 row before the round 3 report and built an independent, dependency-free Rust probe under `/home/ash/.cache/rb84-1213/`. The probe uses the row's binary32 operations and the report's three arithmetic variants. Its row record source for the two replayed draws and eight history cases is the report-linked `/home/ash/.cache/p15c-1213/r3/replay.tsv`.

## Recomputed ties

**Measured.** Every retained table witness matches its printed result. The paint-flow exact half rounds to 16,383; neutral Height rounds to 32,768. Height words 24 and 65,511 pack to `0xbbfe` and `0x3bfe` under both pinned and widened decode. The negative word 32,767 packs to `0x8100`. The constant PNG control writes 1,015. Word 887 writes 7,908 in all three variants and under all 17 power-result perturbations. The old 886 tie reproduces the precision split and is correctly excluded.

The exact-exponent variant uses binary64 `powf`, casts the power result to binary32, then performs the pinned binary32 post-operations. The widened variant preserves the decoded binary32 input bits and widens the transfer arithmetic. The probe's binary64 values match the report to the shown precision.

## Draw and history replay

**Measured.** I replayed the first two recorded recipes from their row, direction, binary32 operands and hit order. Draw 1's first reverse hit is k=11; it produces coverage 30,294 and red 7,886. Draw 2's first forward hit is k=−12; it produces coverage 40,269 and red 12,541. These checks match the recorded inputs and the row's `Q`, mask and paint equations. The report prints the full first draw and links the complete replay records used for draw 2.

The RB73 stale-display-gutter mutant fails at e=2 in the report's fixed sample: direction Undo leaves the wrong V plane at (51,47), and Redo leaves the wrong reciprocal gutter at (48,47). I recomputed its discriminator at e=3 and e=7 from all eight recorded draws. Each draw gives unequal red words at source k=3 and k=−4, and reversing direction swaps the two gutter values. The mutant therefore fails at both e=3 and the last credited endpoint e=7 for all eight records. The row's history schedule includes both directions at every integer endpoint −2 through 7, from each of its six states; the report counts 120 direction-only sequences per draw.

## Named failures and limits

The report's four round-3 RB73 model failures reproduce in its named logs: long-endpoint direction Undo, first native project reopen, Undo of native flatten and negative-subnormal flush. The last is independently recomputed above: 32,767 decodes to −0.000015258789 and packs to `0x8100`, so flushing it to zero fails the exact pack check. The reopen and flatten logs each show the near-chart red value 24,576 where the reciprocal-source oracle is 49,151. These are paper-model results, not live application runs.

**Unverified.** I did not run TextureCraft, its guest, native history, viewport, flatten, exporter or importer. The report also says those X69 executions remain owed. This review establishes arithmetic, recipe replay and modeled mutant separation only.

## Probe

Command:

```sh
cd /home/ash/.cache/rb84-1213/probe
TMPDIR=/home/ash/.cache/rb84-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb84-1213/target \
cargo run --offline -j 3
```

Output:

```text
flow_bits=0x3e7ffb00 codes=[16382.500000000,16382.500019073486] words=[16383,16383] row=16382.5 / 16382.500019 -> 16383
height_zero=32768 expected=32768
height_neg codes=[24.001586914,24.001586884260] word=24 row=24.001587 -> 24; height_pos codes=[65511.000000000,65510.998413115740] word=65511 row=65510.998413 -> 65511
negative_subnormal word=32767 decoded=-0.000015258789 pack=0x8100 row=32767 / 0x8100
viewport_decode_24=-0.99926757812500 -> 0xbbfe; binary64=-0.99926756694896 -> 0xbbfe; row=0xbbfe
viewport_decode_65511=0.99926757812500 -> 0x3bfe; binary64=0.99926756694896 -> 0x3bfe; row=0x3bfe
png_control_bits=0x3a9d0bb6 codes=[1014.500000000,1014.500000000,1014.500037910184] words=[1015,1015,1015] row=1014.5 -> 1015
old_word886 codes=[7902.500000000,7902.499023438,7902.499859257337] words=[7903,7902,7902] row=[7902.5 -> 7903,7902.499023 -> 7902,7902.499859 -> 7902] (rejected witness)
word887 input_bits=0x3c5dc0de powf_bits=0x3e2a8154 transfer=0.120666958392 codes=[7907.909179688,7907.909179688,7907.909454457516] words=[7908,7908,7908] row=[7907.909180,7907.909180,7907.909454] -> [7908,7908,7908]
word887_powf_ulp_offsets=[(-8, 7908), (-7, 7908), (-6, 7908), (-5, 7908), (-4, 7908), (-3, 7908), (-2, 7908), (-1, 7908), (0, 7908), (1, 7908), (2, 7908), (3, 7908), (4, 7908), (5, 7908), (6, 7908), (7, 7908), (8, 7908)] all_expected=7908
draw seed=0x54433137342d5031 row=47 state=0 endpoint=1 direction=reverse first_k=11 flow=0x3f2950db mask=0x3f32ec29 red=0x3e85475a -> coverage=30294, red_word=7886
draw seed=0x54433137342d5032 row=45 state=0 endpoint=1 direction=forward first_k=-12 flow=0x3f1d4d1f mask=0x3f1d4d1f red=0x3e9f74ef -> coverage=40269, red_word=12541
history-mutant draw=0x54433137342d5031 row=47 e=3/e=7 forward=[7886, 11283] reverse=[11283, 7886] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5032 row=45 e=3/e=7 forward=[9475, 15421] reverse=[15421, 9475] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5033 row=42 e=3/e=7 forward=[9670, 14534] reverse=[14534, 9670] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5034 row=40 e=3/e=7 forward=[7960, 12448] reverse=[12448, 7960] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5035 row=47 e=3/e=7 forward=[6879, 11219] reverse=[11219, 6879] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5036 row=44 e=3/e=7 forward=[9518, 14571] reverse=[14571, 9518] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5037 row=50 e=3/e=7 forward=[9913, 14302] reverse=[14302, 9913] -> stale direction-only Undo fails
history-mutant draw=0x54433137342d5038 row=40 e=3/e=7 forward=[6883, 11222] reverse=[11222, 6883] -> stale direction-only Undo fails
```

Verdict TG174: accept 23a949c0c65b5a90
