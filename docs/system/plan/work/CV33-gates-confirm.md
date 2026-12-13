# CV33 · Second confirmation of pixel round 19 (AE029, PR071) · correctness

Written 23:03–23:13 UTC, 13 December 2026, by CV33 (Opus, high). Candidates: EffectCraft AE029 `ddbad7eb8b945dba` and FilmCraft PR071 `aa0eaa01db33d838` in [PX19-pixel-round19](PX19-pixel-round19/report.md). Round 18: AE029 `3d018c179f650b19`, PR071 `8e0ecea74329c403`. Pins: plugins-effectcraft `c365cc90aa69`, plugins-filmcraft `05825bc05f5a`. I used only the committed rows and reports, and read no writer scratch directory.

**Answer.** CV31's escape is closed. A host whose cache key rounds strength to 0.001, or stores it as binary16, merges 0.5 with f32(0.5002). The fixed pair then fails on every run. Every figure I recomputed reproduces: the fixed-pair errors, all 32 drawn pairs word for word, and the writer's eight-draw rates for keys of 1e-4 and 2.5e-5. But two wrong hosts still pass outside what the rows can declare, in both rows:

1. **History precision (pass probability 1).** Sentence 124 names "a cache, history or tier key". Sentence 125 then says a key that merges 0.5 with f32(0.5002) "is rejected on every run". But the within-cell edits issue no Undo or Redo. Every history command in the rows acts on strengths on the 0.001 grid. So take a host whose history coalesces, or stores, strength at round(1000·s). It merges the fixed pair, yet it passes every run. That is an escape from an enumerated closure.
2. **Band key (pass probability at least 0.84).** Take a cache key that holds strength constant on (0.3, 0.31), which merges strengths up to 0.009 apart. The fixed pair does not split it, and drawn pairs land in the band about 1.9% of draws. Sentence 125 calls such merges "exposure only". But amended X70(2) allows an uncredited residual only for faults confined to bands narrower than the row's δ (0.0011 for strength, sentence 118). This band is eight times that. It is AX4's hold, moved into the cache key.

The hard counterexample (a key of 1e-4 cells) passes eight draws with probability 0.590 (AE029) and 0.588 (PR071). The fixed pair does not catch it. I treat it as inside a residual that X70(2) allows, because it merges only strengths less than 1e-4 apart, which is below δ. On its own it is not a reject ground. Findings 1 and 2 are.

## Method

- **Hashes** (measured). `tools/xtask/target/debug/xtask joins docs --hash` printed `ddbad7eb8b945dba` (effectcraft AE029) and `aa0eaa01db33d838` (filmcraft PR071) on the PX19 folder, and `3d018c179f650b19` and `8e0ecea74329c403` on PX18. I hashed all rows other than the candidate: the PX18 study, the PX19 study and the installed `joins/` file agree (effectcraft `ac5899ee292ef43d`, filmcraft `c622701a634385b6`; first 16 hex digits of SHA-256). Only column 10 differs from round 18. A sentence diff shows six inserted sentences (AE029 120–125, PR071 51–56) and a changed null list, as the report says. Both gate manifests name `CV32-gates-confirm.md=correctness,CV33-gates-confirm.md=correctness` on all four gates.
- **Probe** (measured). This is dependency-free Rust with no comments, at `~/.cache/cv33-1213/`. I built it with `cargo build --release --offline -j 3`, with `TMPDIR` and `CARGO_TARGET_DIR` inside that folder. The build took 0.7 s, and the run took 4.8 s and exited 0. I wrote the generator, admission, ramp, keys and history hosts from the row sentences and the report text alone. SHA-256 values: `Cargo.toml` `628747b6a04bf9a3da335b04acfffe42737d3befb907cb6a376f4c99f44a69cd`, `src/main.rs` `f28c19b292f612f106ccb4ccee518eac127d70f7d6957dec2914c2c2e1114323`, `run.log` (71 lines) `cf501c23ae05b351bcc77b6d53faa49a299c9fc977cd916164e7fde356a28634`. A second probe, `v/`, checks how the ramp is interpolated: `v/src/main.rs` `c173ea79e8291d8f1976dfa835aa3cf48e607eb3922e4fe07b50b984e30507ca`, `v/variants.log` `e4688a4ac39293966d69157006cf199105c83d8ebd87d105d8ed0a701e12b1fe`.
- **Exposure rates.** I modelled 10⁶ draws of two pairs per row. The states are (row base + j) xor 0x2000000000000000 xor 0x5a5a0000, so they are distinct from the 16 live states. A key "catches" a pair when key(a) = key(b), because the host then serves the render at a. Every legal pair's reference change exceeds 1e-5, as shown under finding 5.

## Findings

| # | Check | Result | Deciding clause or figure |
|---|---|---|---|
| 1 | Key resolution between 2e-5 and 2e-4 (brief check 1) | **Residual, not a reject ground on its own** | The fixed pair splits keys of 5e-5, 1e-4 and 1.5e-4 cells, so it never catches them. Their eight-draw pass probabilities are 0.864 / 0.863, 0.590 / 0.588 and 0.388 / 0.389 (AE029 / PR071, rounding; floor agrees within 0.003). These keys merge only strengths less than 1.5e-4 apart, below δ = 0.0011 (sentence 118). I read X70(2)'s band on the edit's strength gap, which is CV31's first closure option. Under that reading, "exposure only" in sentence 125 is a declared, uncredited residual for these keys. |
| 2 | Is the within-cell edit issued on every sink and tier, including disk? (check 2) | **Pass, with a wording note** | Sentence 120 reads "on every sink and every cache tier of [Tiers], prime that tier alone". [Tiers] lists AE029's preview frame disk, preview layer disk and EXR channel disk (sentence 317), so the disk tiers are covered. PR071 lists no disk tier. Both pair kinds hang off sentence 120, so they are not run once per route. The sentence does not say "per route", though. Route coverage follows only from "the [Range] plate" being per route, and from [Tiers] using "stores per route, sink and trial". Adding "per route" would remove the doubt. |
| 3 | Fixed pair only at 0.5; a key wrong only away from 0.5 (check 3) | **Closed for 0.001 cells; escape for wide bands** | A 0.001-cell key everywhere except [0.49,0.51) passes with 2.85e-5 / 2.92e-5. A 0.001-cell key only on [0,0.49) passes with 0.0124 / 0.0125. A 0.001-cell key only on [0.3,0.31) passes with 0.927 / 0.928, but it merges only gaps below δ, so it falls in the finding 1 residual. A key constant across a band wider than δ is finding 7. |
| 4 | Recompute the fixed pair, two drawn draws per row and the round 18 figures (check 4) | **Pass** | See the recomputation section. The fixed-pair errors are 0.000200271606 and 0.000333309174, and all 32 drawn pairs match word for word. Round 18's generating text is byte-identical, so its figures stand. |
| 5 | Admission of the new pairs (X70(7)) | **Pass** | Sentences 122–123 redraw only while the stored words are at most 2e-5 apart, and "No other admission applies". That is a legality rule that reads no reference and no catalogue. Every legal pair's reference change is at least the gap times excess/9, with excess 9 or 15, so it exceeds 2e-5. The smallest printed changes are 0.000184059 (AE029 j=4) and 0.000099182 (PR071 j=6). No draw needed a retry. |
| 6 | CV31's escape: key round(1000·s) or binary16 | **Closed** | f32(0.5002) = 0.500199974 (`3f000d1b`). round(500.199974) = 500. In binary16, 0.500199974 / 2^-11 = 1024.41, which rounds to 0.5 both to nearest and by truncation (arithmetic). The fixed pair fails on every run: 0.000200271606 / 0.000333309174 against 1e-5. |
| 7 | **Band key**: cache key constant across a strength band wider than δ that avoids 0.5 | **Fail: escape, both rows** | For a band of (0.3, 0.31), the drawn pairs catch it on 0.0191 / 0.0189 of draws (measured). Even if any two of the walk's nine values falling in the band always caught it (an upper bound of 0.00279 per draw), the eight-draw pass is at least **0.838 / 0.839**. For a band of (0.398, 0.45), the pass is at least 0.233 / 0.233. The deciding clause is sentence 125, which reads "other merges of stored strengths more than 2e-5 apart are exposure only". It has no upper bound, so it declares a fault confined to a 0.01-wide band uncredited. X70(2) allows that only below δ (0.0011, sentence 118). The credit sentence (AE029 89, PR071 20, "every strength in … [0,1]") and the lead's AX4 ruling say otherwise. If the lead reads sentence 125 as a valid declaration anyway, this becomes a method defect: a residual wider than X70(2) allows. |
| 8 | **History precision**: history keyed on, or storing, round(1000·s) | **Fail: escape of an enumerated closure, pass probability 1, both rows** | Sentence 124 names history keys, and sentence 125 says "A key that merges 0.5 with f32(0.5002) is rejected on every run". Sentence 120 issues an edit only, with no Undo or Redo. See the counterexample below. |
| 9 | Null lists (CV31 finding 6) | **Pass** | AE029 adds "a within-cell strength edit delivers the render of its prior strength on any sink or tier". PR071 limits rounding to "the 0.01 or 0.005 grid" and adds the same clause. Both nulls now agree with the [Range] residual. |

## Counterexample for finding 8 (history precision)

**Host H_coal.** When a strength edit's round(1000·s) equals the current entry's, the host applies the edit but records no new history entry, or merges it into the current entry. The render cache is keyed on the exact word, so every forward edit renders correctly.

**Host H_snap3.** Each history entry stores strength as round(1000·s)/1000, as a three-decimal text field would. Undo restores round(1000·a)/1000, and Redo restores round(1000·b)/1000.

Why both pass every run:

- **Grid ticks are unaffected** (measured). round(1000·s) is the identity on all 1001 f32 ticks k/1000, and the 1001 rounded values are distinct. So on grid values H_snap3 restores exact words, and H_coal never merges two distinct grid values. The walk's "Require one distinct history entry per edit, without coalescing" (AE029 190, PR071 91) never triggers.
- **Every history command acts on grid strengths.** The walk, Undo/Redo, third values, the 42 (and AE029's 49) pair tests, [Branches] ("the same strength and opacity grids", AE029 209), [Cursor], [Switch] and PR071's per-state "Undo, Redo and Undo" (110) all use strengths from the s_i rule. That rule proposes values "uniformly on the 0.001 grid" (AE029 90, PR071 21 and 69).
- **No off-grid strength meets a history command.** The free strengths (sentences 114–117) and the within-cell pairs (120–123) issue no Undo or Redo.
- **What the hosts would show if Undo and Redo were issued** (measured). H_snap3 on the fixed pair: Undo error 0, because 0.5 is on the grid. Redo error 0.000200271606 (AE029) and 0.000333786011 (PR071, f32 ramp). On the drawn pairs of draw j=0, Undo and Redo errors run from 0.000121 to 0.000815, except one PR071 Redo at 0.000001907. Every one of the hosts' failures needs a history command that the rows never issue.

Not covered by any residual:

- **Sentence 124** (merges at most 2e-5 apart). Both hosts merge strengths up to 0.001 apart.
- **Sentence 125**, "other merges … exposure only, through the drawn pairs". These hosts merge 0.5 with f32(0.5002), so the row's own words put them in the "rejected on every run" clause. That claim is false, so the escape breaks a stated closure. The drawn pairs also give zero exposure, because they issue no history command.
- **Sentence 119** ("rounding to the net itself"). Sentence 118 limits it to "a strength-only fault on this plate". As CV31 found, a fault that needs a history state is not on that plate.
- **"Faults needing three or more axes"** (AE029 258, PR071 126). Strength by history operation is a proved pair the rows claim. The strength value is that class's value, not a third axis.
- **X71.** X71 is met at class level, but the credited strength domain is [0,1]. Restricting all history traffic to the grid is the same draw-domain restriction that CV31 rejected for the cache. Round 19 names history explicitly in sentence 124, which makes the closure claim unambiguous.

**Pass probability over eight draws: 1 on both rows**, whatever the admission (structural).

## Recomputation

**Fixed pair** (measured). f32(0.5002) is word `3f000d1b`, value 0.500199974, and its gap is 1.999735832e-4, as reported.

- **AE029.** The error is 0.000200271606 at sample i=1372, red channel. Both of my ramp interpolations give this value.
- **PR071.** The error is 0.000333309174 when red is interpolated in f64 and then rounded to f32, or as −0.5·(1−t)+16·t. That figure comes from the clear neighbour at i=1375. A pure f32 lerp gives 0.000333786011 at i=1374. The 4.8e-7 gap is f32 rounding in the model's ramp, not a row difference.
- **PR071 j=6, pair 0.** The change is 0.001319557 with the f64 interpolation and 0.001319885 with the f32 lerp. Neither figure is near a threshold.

**Drawn-pair stream** (measured). The state is (0xAE029018_00000000 + j) xor 0x2000000000000000, or 0xF0710018_00000000 + j for PR071. The generator is SplitMix64. pick(n) discards outputs below 2⁶⁴ mod n. Each pair draws a = pick(16777217)/2²⁴, then t = pick(2²⁴), then sign = pick(2). m = 2e-5 + 9.8e-4·(t+0.5)/2²⁴ in f64, negated if the sign is 1 or if a+d leaves [0,1]. b = f32(a+d). Admission requires |b−a| > 2e-5.

Generator words for each attempt (three words per pair, no discard and no retry in any of these):

| Row j | Pair 0 words (a, t, sign) | Pair 1 words | Pairs (word → word, gap, change) |
|---|---|---|---|
| AE029 0 | `d43d12fefa8b9097` `d8439bbee7cb93ed` `a9d9d95595a20a89` | `faf55373f1945c82` `37c5ff79a546cb23` `9bf9625ede095c10` | `3ef2cbb4`→`3ef262ef` −7.993280888e-4, 0.000800133; `3e83c70c`→`3e83ed31` +2.910196781e-4, 0.000291824 |
| AE029 4 | `1593244f5b986490` `50e916d06a2ad2e7` `0282609a6e0f9902` | `c9c66134c1b0df2c` `d644c391e87c8b17` `96f69dacc03fd97b` | `3ee85590`→`3ee86dac` +1.839399338e-4, 0.000184059; `3ea0e862`→`3ea0a745` −4.967749119e-4, 0.000496864 |
| AE029 6 | `58d735e4648668d8` `586ee1a0ecf0911f` `da19f6c6c77164ff` | `e56c8c485c7e579a` `682250fba68901a3` `a2ded8d30071b9ef` | `3ea1ba96`→`3ea13f42` −9.409189224e-4, 0.000941277; `3f72f4ab`→`3f72d0fc` −5.444884300e-4, 0.000544548 |
| PR071 0 | `9c683340bccce2ba` `b7a8220e2a816582` `1a32667e8bbbb22d` | `724f3e202fe5fd4a` `fc0f2f545a5ba09f` `4b2b05420c24a02c` | `3f1a3e66`→`3f1a1ca0` −5.153417587e-4, 0.000858903; `3f284f6a`→`3f2867b6` +3.707408905e-4, 0.000617981 |
| PR071 4 | `ec318b9bf43222ea` `d3670cf0eef9e040` `e3570dda732d0a31` | `a131872d045e416e` `5692d3946c9cadaa` `85753f029a42181a` | `3f277328`→`3f273328` −9.765625000e-4, 0.001627684; `3f57b59c`→`3f57de3a` +6.197690964e-4, 0.001033783 |
| PR071 6 | `3142b51865fc0cf0` `10cee5956dc998f2` `45beb63a492fac54` | `683e567d6d287fe2` `4cea9a12a00a1b52` `0ba4163e6a63ffe5` | `3e8e4b9a`→`3e8eb360` +7.917284966e-4, 0.001319557 (f64 ramp); `3f526ab4`→`3f5266db` −5.871057510e-5, 0.000099182 |

All 16 pairs per row (j=0–7) match the report's tables word for word. My probe compared the two lists, which are identical.

**Writer's ablation rates** (measured, independent seeds). These match the report within sampling error:

| Key | Fixed pair merged? | Per-draw catch (AE029 / PR071) | Eight-draw pass (AE029 / PR071) |
|---|---|---|---|
| round(s/1e-4) | no | 0.0638 / 0.0643 | 0.590 / 0.588 |
| round(s/2.5e-5) | no | 0.00101 / 0.00102 | 0.992 / 0.992 |
| round(s/1e-3) | yes | 0.740 / 0.739 | 0 |
| round(s/2e-5) | no | 0 | 1 |

**More keys** (measured):

| Key | Fixed pair merged? | Eight-draw pass (AE029 / PR071) |
|---|---|---|
| round(s/2e-4) | no | 0.252 / 0.253 |
| round(s/2.5e-4) | no | 0.162 / 0.161 |
| floor(s/2.5e-4) | yes | 0 |
| 0.001 cells offset by 4e-4 | no | 2.0e-5 / 2.1e-5 |

**Where the uniform keys cross 0.05** (arithmetic). For a uniform key of cell c, the per-pair catch is (c−2e-5)²/(2c·9.8e-4) when c ≤ 0.001. The eight-draw pass, (1−p)¹⁶, exceeds 0.05 for c below about 3.74e-4. The fixed pair catches only some alignments of those keys. All of them merge only strengths less than δ apart, so they fall under finding 1.

**Round 18 figures** (text check, not rerun). The s_i proposal, admission, net, free strengths, [Tiers], the walk and every plate sentence are byte-identical to round 18 (sentence diff). The new stream is separate (xor 0x2000…), so CV30's and CV31's recomputations stand. I did not rerun them or the writer's `--samples` sweep.

## What would close findings 7 and 8 (for the lead; not a new round requirement)

- **Finding 8.** After each within-cell edit (the fixed pair and the drawn pairs, on every sink and tier), issue Undo and require the cold reference at a. Then issue Redo and require it at b, with one distinct history entry for the edit. The fixed pair needs the Redo, because a = 0.5 lies on the grid (H_snap3 Undo error 0, Redo error 0.000200 and 0.000333).
- **Finding 7.** Bound sentence 125's exposure clause to merges of strengths less than 0.0011 apart, matching δ. Wider merges then need credit. One way is to run the 1001-point net warm on each primed tier in one seeded order. A key whose equal-key cell contains an interval wider than 0.002 then merges two net ticks and fails every run. Merges not spanning two ticks would still need their own residual sentence.
- **Method note.** The pair gap range (2e-5, 0.001) was chosen to expose 0.001 cells. It does not hide finding 7, which escapes because a band is rarely hit, not because of the gap range.

## Limits

- This is model arithmetic only. No app, guest, runner, cache, sink, tier, history stack or file path ran, and X69 stays open. H_coal and H_snap3 are hypothetical wrong hosts. I did not check whether the pinned EffectCraft or FilmCraft history code could behave this way. The stop rule needs no such check.
- The walk's catch for band keys is an upper bound: any two of nine values in the band count as caught. So the pass figures in finding 7 are lower bounds. I did not model the walk's exact cache traffic, or PR071's smaller value count.
- Exposure rates come from 10⁶ modelled draws with seeds distinct from the live stream. They are not live outcomes.
- Not rerun: the round 18 fixture, the weak set, the catalogue sweep, CV30's net counts and CV31's 16 fixture replays. I relied on byte-identical text.
- Persistence: a project file that saves strength to three decimals would also pass the walk's reopen steps, since all their values are on the grid. I did not check which reopen steps credit strength values, so this is a hypothesis, not a finding.

Verdict AE029: reject ddbad7eb8b945dba
Verdict PR071: reject aa0eaa01db33d838
