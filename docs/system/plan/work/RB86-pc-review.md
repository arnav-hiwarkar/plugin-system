# RB86 · PhotoCraft PC035 round 5 recomputation

13 December 2026, 20:37 UTC · P5/PC-R1. I read `RULES.md` and `AGENTS.md`, then PC035 before opening the Round 5 report. The prescribed hash command returned `e1f6a25e81c26388`, matching the row and gate manifest.

## Recomputed

I wrote a dependency-free Rust probe from PC035 at [`~/.cache/rb86-1213/src/main.rs`](/home/ash/.cache/rb86-1213/src/main.rs), before reading the writer cache. It regenerates the two reported draws' plates and masks from their printed salts, levels, values, and edges; checks the cross equations and cap controls; counts the conversion samples; and checks cross isolation and TIFF layout arithmetic.

Command:

```text
TMPDIR=/home/ash/.cache/rb86-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb86-1213/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb86-1213/Cargo.toml -- 3f1ba5e3 3f283127
```

Output:

```text
draw=0 s_bits=3f1ba5e3 s=0.607999980 fL=0.500705898 repair=[-0.249981448,1.249981403] approach=[-0.249988034,1.249988079] checks=true/true/true/true/true/true RB75_rising_error=0.124981448 RB75_falling_error=0.124981403 cap_low_error=0.000026032 cap_high_error=0.000026107 removing_low_lets_low_cap_pass=true removing_high_lets_high_cap_pass=true
draw=1 s_bits=3f283127 s=0.657000005 fL=0.541058838 repair=[-0.249979943,1.249979973] approach=[-0.249989539,1.249989510] checks=true/true/true/true/true/true RB75_rising_error=0.124979943 RB75_falling_error=0.124979973 cap_low_error=0.000027537 cap_high_error=0.000027537 removing_low_lets_low_cap_pass=true removing_high_lets_high_cap_pass=true
conversion_values=764 padded=800 blocks=5 alphas=0.375,0.5,0.75,230/255,1 conversion=pass finite=true
StripOffsets=[688, 1001776] StripByteCounts=[1001088, 114048] end=1,115,824 layout=pass
isolation=8 opaque cross footprints, x/y translations ±1, transpose, 252..260 edge band, rows 3 and 259, conversion rect and four border impulse footprints: pass
T tile seam: 32 centre×axis×sign×route checks; exact return=±2^-16; omitted crossing donor error=0.000015258789 >1e-5: pass
replay=1213 attempt=2 hash=5fac6c7c185560c1d8fc330677773b45a67441a609cad0ca46f19b43d1b26cc7 expected=5fac6c7c185560c1d8fc330677773b45a67441a609cad0ca46f19b43d1b26cc7; 1214 attempt=3 hash=60a4f815e870e3726a46706448af459ef76555ea3524d12cfab33051c46ab5d0 expected=60a4f815e870e3726a46706448af459ef76555ea3524d12cfab33051c46ab5d0; PASS
overall=PASS
```

The report's first two replay tuples are reproducible. The probe regenerates the straight pixel planes and mask bytes, including both orientations, and matches the report's aggregate input hashes for seed 1213 attempt 2 and seed 1214 attempt 3. The lower and upper repair returns and approach returns match `J(f)` within the row's 1e−5 tolerance. A one-sided changed-sample clamp errs by more than 0.124 on these repair crosses. The 3.8e−5 inside-endpoint cap misses each approach witness by 2.60e−5 or more. Removing either approach witness leaves its corresponding one-sided cap undetected, as the two ablation controls show.

The conversion list contains 764 values before padding to 800, then occupies five 80×10 blocks with the five stated alphas. The row's TIFF values also reproduce arithmetically: each row is 264×16 = 4,224 bytes; 237 rows and 27 rows give byte counts 1,001,088 and 114,048. The first data offset is 8+16+16+648 = 688; the second is 1,001,776; the strips end at 1,115,824. This agrees with Round 5's measured layout and corrects Round 4's offsets.

## Isolation and seams

I checked the eight opaque cross footprints against each other and the four border impulse footprints, the protected conversion rectangle, dense rows 3 and 259, and the full 252–260 px edge band. The checks include x and y translations of ±1 px and transposition. That edge interval covers the row's walk and branch edge choices. The seam witness arithmetic also reproduces: with factor 1 the returned value is ±2⁻¹⁶; omitting the crossing donor changes it by 1.5258789e−5, above tolerance.

The four added seams correspond to distinct case actions in [`joins/seams.tsv`](../joins/seams.tsv): PC-03 selects Pixels and tests a switch to Mask; PC-04 commits and restores the edit/history state; PC-08 replaces embedded source contents during the walk; PC-19 checks the Normal opacity mix. Their listed PhotoCraft symbols are at pin `6f2c920b2f23`.

## Limits

I replayed two printed tuples and their full input hashes. I did not rerun all eight seeds or the writer's complete fault catalogue, so the report's 16/16 positive-control and 1,024/1,024 fault-control totals remain report claims. I did not run PhotoCraft, a Wasm guest, history/cache handoffs, the app's TIFF writer/importer, or publication. Those runtime and runner observations remain unverified, as the Round 5 report states.

Summary: one review file written; two draw replays and hashes matched; cross, cap, conversion-count, seam, and strip-layout arithmetic passed. No runtime behavior was verified.

Verdict PC035: accept e1f6a25e81c26388
