# RB155 · PhotoCraft PC035 round 8 recomputation

13 December 2026 UTC · bounded recomputation review. I read the PC035 row first and recorded row-first notes before reading Round 8 in `P11-photocraft-gates/report.md`. `xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates` returned `058e9b93f51f9e7b`, matching the proposed row hash.

## Recomputed

The dependency-free Rust probe rebuilt the sorted 50-value set from `k/32` for `k = -8…40` plus `3ecccccd`. It enumerated all 7,500 centre/donor pairs: 2,500 per channel, 7,500 unique positions, with the stated 3 px pitch and coordinate mapping. It generated the 122 strengths from the report’s 120-word formula plus 0.5 and 1.0. At `S=210/255`, the largest f32 stage result difference from the binary64 reference over the net was `6.364703608597e-8`.

Ten chosen net samples include negative and above-white values in R, G and B. The reported and computed reference returns agree to printed precision; the largest displayed difference is about `3.0e-8`. Both RB138 guests fail on active witnesses: the snapping guest has at least `0.001081318` error in the scanned snapping-band witnesses, and the red-skip guest has at least `0.004238750` error on unequal red centre/donor witnesses. These are minima over this probe’s fixed witnesses, not reproductions of the report’s all-strength minima.

For the requested ablation, I rebuilt the H raster inputs from the two report-listed salts and level words and scanned every active mixed-selection centre and its four reads. Draws 1213 and 1214 each had 195,984 active centres; neither had a snapping-band read or a red centre in the skip interval. Thus removing N leaves those two modeled H inputs unchanged by either RB138 fault, bit for bit. This uses the report-listed input words; it does not establish that the draw generator produces them.

## Draw replay finding

The report states that SplitMix64 starts from the seed as its initial u64 state, emits the high 32 bits after the specified mixing, and then produces each attempt’s salt, level words, tuples and shuffle order. I implemented that procedure from the report and regenerated the listed attempts. Neither record matches. For seed 1213, the report’s attempt 2 begins with salt `680021562`, while the stated generator gives `3109132309` at attempt 2. For seed 1214, report attempt 3 begins with `1357646868`, while the stated generator gives `3027595388`. The probe also prints the remaining differing tuple fields. I found no seed derivation or additional SplitMix consumption in the report that accounts for these differences. Therefore these two draws cannot be replayed from the committed report as written. This is a concrete replayability finding.

## Limits

No PhotoCraft app, Wasm guest, runner, native history, cache, codec, or publication path ran. I did not recompute all eight draw streams, all 976 N requests per draw, the pinned TIFF bytes, or the earlier Q/T/V controls. These remain limits; the two mismatching recorded draw streams are the reason for the verdict.

## Probe

Command, run in `/home/ash/.cache/rb155-1213`:

```sh
TMPDIR=/home/ash/.cache/rb155-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb155-1213/target cargo run --offline -j 3
```

Probe source SHA-256: `2bf14aacd490c75e893372d3af0f60f496b658668475bebfe15aa33df15d7367`.

Output log SHA-256: `cb68d77caa6aa5951f0a9b66c72a425b592b694dee656f6fb5f6dc8859cf7943`.

```text
net: 7500 active centres; 50x50 pairs/channel; 122/122 strengths; unique positions 7500
spacing: 3 px, coordinates x=1+3(j mod 88), y=1+3 floor(j/88); max f32-vs-f64 reference error 6.364703608597e-8
faults on fixed N witness subset: snap minimum error 0.001081318; red-skip minimum error 0.004238750
sample c=0 centre[4]=be000000 donor[5]=bdc00000 ref=-0.103806227 model=-0.103806227
sample c=0 centre[4]=be000000 donor[45]=3f900000 ref=0.722750902 model=0.722750902
sample c=0 centre[44]=3f8c0000 donor[5]=bdc00000 ref=0.288386643 model=0.288386643
sample c=0 centre[44]=3f8c0000 donor[45]=3f900000 ref=1.114943773 model=1.114943743
sample c=1 centre[4]=be000000 donor[5]=bdc00000 ref=-0.103806227 model=-0.103806227
sample c=1 centre[4]=be000000 donor[45]=3f900000 ref=0.722750902 model=0.722750902
sample c=1 centre[44]=3f8c0000 donor[5]=bdc00000 ref=0.288386643 model=0.288386643
sample c=1 centre[44]=3f8c0000 donor[45]=3f900000 ref=1.114943773 model=1.114943743
sample c=2 centre[4]=be000000 donor[5]=bdc00000 ref=-0.103806227 model=-0.103806227
sample c=2 centre[4]=be000000 donor[45]=3f900000 ref=0.722750902 model=0.722750902
draw 1213/attempt2: 1213 2 3109132309 3e350ddd 3f62def0 0 3f36872b 3f1c28f6 256 256 256 1 3f5e353f 3f1c28f6 255 253 257 2 3f4fdf3b 3f51eb85 252 252 252 K S o P s M S s P o M K s K o M P S
draw 1214/attempt3: 1214 3 3027595388 3e31d301 3f4fd73a 0 3f2353f8 3f4ccccd 256 256 256 1 3f2b020c 3f1c28f6 258 255 253 2 3f553f7d 3f400000 252 260 252 M o s P S K o s K S M P K P S M o s
draw replay matches report: 1213=false, 1214=false
first SplitMix32 words from stated initial states: 1213=3320535477, 1214=2399997242
H ablation using report records: draw 1213 active=195984, snap reads=0, red centres=0; draw 1214 active=195984, snap reads=0, red centres=0
```

Verdict PC035: reject 058e9b93f51f9e7b
