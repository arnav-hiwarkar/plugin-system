# CV31 · Second confirmation of pixel round 18 (AE029, PR071) · correctness

Written 22:42–22:50 UTC, 13 December 2026, by CV31 (Opus, high). Candidates: EffectCraft AE029 `3d018c179f650b19` and FilmCraft PR071 `8e0ecea74329c403` in [PX18-pixel-round18](PX18-pixel-round18/report.md). Installed today: AE029 `3422376312644699`, PR071 `872123ef68256186`. Pins: plugins-effectcraft `c365cc90aa69`, plugins-filmcraft `05825bc05f5a`. I used only the committed rows, report and catalogue, and read no writer scratch directory.

**Answer.** The round 18 changes do what the report says. Every figure I recomputed matches to the printed digit: AX3's falsifier, the AX4 cap and hold counts, the six net counts and first errors, both endpoint ablations, and all 16 regenerated draws. The PR071 binary16 deletion loses nothing on the fixed set. One wrong host still escapes outside the declared residuals, in both rows: the brief's hard counterexample. Take a host whose cache key holds strength rounded to 0.001. Every strength the walk, branches and third values ever set lies on the 0.001 grid. The free strengths run only on the [Range] plate, and no clause runs them as an edit on a warm cache. So no edit within one 0.001 cell is ever issued, and this host passes all eight draws with probability 1. Each row now credits strength on all of [0,1]. Its only sub-0.0011 residual covers "a strength-only fault on this plate", not a cache-key or history fault. Under the amended X70 stop rule this is a reject ground for both rows.

## Method

- **Hashes.** `tools/xtask/target/debug/xtask joins docs --hash` printed `3d018c179f650b19` (effectcraft AE029) and `8e0ecea74329c403` (filmcraft PR071) on the round 18 folder (measured). In both studies, every row other than the candidate is byte-identical to the installed `joins/` file (sha256 of the remaining rows compared). AE029 changes only column 10. PR071 changes columns 10 and 12. `catalogue.tsv` SHA-256 is `3d1656a8640499faa883e170e0fe7f0120bd4f6d9d96a1a6477da8f4fd79cd82`, as the report states.
- **Row text.** Sentence-split diff of column 10 against the installed rows. AE029 replaces one draw sentence with three (credit, proposal, admission), adds eight [Range] sentences and extends the null. PR071 changes the same items and also replaces the [9,10] impulse rule.
- **Probe** (measured). Dependency-free Rust, no comments, at `~/.cache/cv31-1213/`. Built with `cargo build --release --offline -j 3`, with `TMPDIR` and `CARGO_TARGET_DIR` inside that folder. It took 0.6 s and exited 0. SHA-256 values: `src/main.rs` `e41181975309269094a27e4d61a6d47fc30e46d4e4ce0b3be78500cc16671008`, `Cargo.toml` `80a98f4cd9732d40a6958a280d48f479078710e9670505786eb610df2cb16703`, `run.log` `1ff2757bc97240cefce5d0aa536a2a79f068af2702693fa5e9ac818f36cdeac5`. I wrote the generator, admission, ramp, guests and binary16 rounding from the report text and the row sentences alone.

## Findings

| # | Check | Result | Deciding clause or figure |
|---|---|---|---|
| 1a | AX3 falsifier at 0.331 | **Pass** | The near-grid guest maps f32(0.331) to 0.33. The clear-neighbour error is **0.000111110508** linear on the working operand of 2, against 1e-5 (measured; the same value after ingress of 2). |
| 1b | AX4 cap at 0.5 and hold at 0.398 on the 1001-point net | **Pass** | Cap: **500** net points (0.501–1.000). Hold on (0.398,0.5): **101** points (0.399–0.499). First errors are 0.001000404358 (AE029) and 0.001666665077 / 0.001667022705 (PR071), as the report says (measured on the ramp, red maximum 10 or 16). |
| 1c | The other net counts | **Pass** | Near-grid 400, hold-high 499, floor-zero 1, top-short 1, snap-to-net 0, narrow near-grid 0, in both rows. Floor-zero first error is 0.000500000024 (AE029) and 0.000833511353 (PR071). Ramp gaps are 0.007637024 and 0.012000561 (measured). |
| 1d | Endpoint ablations | **Pass** | Without s=0 the floor-zero guest is caught at 0 net points, and without s=1 top-short is caught at 0. The other guests keep at least 101 kills either way (measured). The free strengths hit s=0 with probability about 1e-9 per draw, and exceed 0.9995 with probability about 5e-4 per draw (arithmetic). So the ablated guest passes eight draws. |
| 1e | Regenerated draws | **Pass, 16 of 16** | Every attempt and every printed value reproduces. I printed the attempts in full for AE029 j=0 and j=2 and for PR071 j=3 and j=5. See the replay section. |
| 2 | Deleted PR071 binary16 rule for the [9,10] impulse | **Pass** | PR071's catalogue has no binary16 packer mutant. Its conversion entries are LUT, byte, ProRes and sign. Its two binary16 plate mutants are killed by the fixed ramp alone at every strength I tried. The AE029 packer mutants are unaffected, because the AE029 conversion text did not change. |
| 3 | Do the 1001 net strengths run on every sink and tier? | **Fail as a closure** (feeds finding 5) | [Range] runs "per route" only. The sentence that crosses routes with sinks and tiers ties to the history schedule. [Tiers] says "Repeat the walk per tier". So a strength fault seen only on one cache tier is exercised only at the walk's grid strengths. |
| 4 | Strength as a cached class in the X67/X71 walk | **Pass for prestates, fail for values** | Strength is a closed class in both rows: AE029 "A to a″, B to b″", PR071 "all adjustment strengths to s′". It is edited from all six geometry states, all 42 ordered pairs (AE029 also the 49 sibling pairs) and every history path. Every value is on the 0.001 grid. |
| 5 | Hard counterexample: cache key holds strength rounded to 0.001 | **Fail: escape with pass probability 1, both rows** | Over the 16 admitted draws, 672 ordered pairs of drawn strengths give **0** shared keys (measured). That is structural: distinct ticks k/1000 round to distinct k. A binary16-keyed host also gives 0 collisions. No clause issues an edit within one cell on a warm cache. |
| 6 | PR071 null wording | Minor, not a reject ground | The null now lists "strength is rounded … anywhere in [0,1]", but the [Range] residual declares rounding to the net uncredited. The AE029 null names only the 0.01 and 0.005 grids. |

### 1 · Recomputation details

The [Range] plate is the row's ramp: 1376 samples at pitch 3 on clear. Red runs from −0.5 to 10 (AE029) or 16 (PR071), G from −0.5 to 0.95, B from 0 to 0.95, and alpha is (i+1)/1376. The reference adds h=(s/9)·max(0,red−1) in f32 at the sample and at the clear neighbour, with alpha + (1−alpha)·min(1,h). The guests change only the strength word. The error is the maximum absolute RGBA difference. The probe reproduces every first-witness error printed in the report's table, such as 0.001000404358 at 0.501 and 0.000500000024 at 0.000.

For the round 17 schedule (partial), the 28 legal strengths are the ticks 330–400 with residue 2 or 3 mod 5. Together with 0.25 and 0.50, none of them triggers any of the six guests: no residue 1 or 4, nothing above 0.398 below 0.5, nothing above 0.5, and neither endpoint. I did not enumerate the "nine fixed strengths and edits", so "round-17 schedule rejects 0" is checked only for those 30 values.

The exposure figures are an arithmetic check only, not simulated. AE029 f_u exceeds the 1e-5 rounding error with probability 0.98. f_b lies above 1e-5 for about 13.1% of its words. That gives a per-draw catch of about 0.9826 and an eight-draw pass of about 8.8e-15, consistent with the report's 0.9825 and 8.680e-15. PR071, with excess 15, is consistent with 0.9896 in the same way.

### 2 · Binary16 deletion

The fixed ramp alone kills both PR071 binary16 plate mutants (measured).

| Row | Strength | `half-in` (levels stored in binary16): samples over 1e-5, maximum | `kernel-0` (excess stored in binary16): samples over 1e-5, maximum |
|---|---|---|---|
| PR071 | 0.25 | 1342, 0.003874779 | 931, 0.000107646 |
| PR071 | 0.5 | 1342, 0.003874779 | 1062, 0.000215292 |
| PR071 | 1 | 1342, 0.003874779 | 1143, 0.000430584 |
| AE029 | 0.25 / 0.5 / 1 | 1333, 0.003897667 | 747 / 914 / 1024, up to 0.000431776 |

The uniform [9,10] impulse is binary16-exact for 129 of its 1,048,577 f32 words, a rate of 1.23e-4 per draw (measured). The fixed set keeps the exact value 9.9765625 and the inexact value 9.97265625 regardless of the draw. The deleted rule therefore protected no fixed-set kill, and the change only removes a draw restriction (AX3's method defect). AE029's 21 binary16 packer entries (`half-*`, `carry-*`, `nudge-*`, `low-nibble`, `finite`, `overflow`) sit on its [Conversion] plates. Those sentences are byte-identical to round 17, so CV28 and CV29's result for them stands. I did not re-run those packers.

### 3–5 · Strength across sinks, tiers and history; the hard counterexample

Where strength reaches each sink and tier:

- **[Range]** (AE029 sentence 112, PR071 sentence 43) is "one fixed full-coverage guest plate per route". It sits inside H, which spans E4 E6 E7 E8. But E4 "chains without transforms, cache or edits" (AE029 sentence 257). The only sink and tier crossing is "Cross each route with all applicable sink and tier trials and repeat the full history schedule per trial" (AE029 sentence 249, PR071 sentence 117). It sits in [Geometry] and is joined to the history schedule. [Tiers] says "Repeat the walk per tier". So no clause runs the 1001 strengths, or the two free strengths, on each sink or tier, or warm.
- **The walk, branches, third values and pairs** are the only strength edits on warm caches, run per sink and per tier. Their values come from "the s_i rule": "uniformly on the 0.001 grid in [0,1]" (AE029 "A to a″, B to b″ (both by the s_i rule…)", "[Branches] … Use the same strength and opacity grids", "a distinct third value by the same rule"; PR071 "strength s′ by the s_i rule", "set a distinct third value by the same rule").
- A guest cannot see the tier, because on a hit it is not called. "Wrong on strength only on the disk tier" is therefore a host key or storage fault, which is the hard counterexample's class.

**Counterexample.** Take a host whose entry key (on any tier, or on all of them) holds round(1000·s) instead of the strength word. On a warm hit, an edit from s to s′ with round(1000·s)=round(1000·s′) reuses the s render. The error at a clear neighbour of a red-10 impulse is |s−s′|. That exceeds 2e-5 whenever |s−s′|>2e-5, so X67(1) admission would accept such an edit as a valid in-range step. Within the row's draws, distinct ticks always give distinct keys: 0 of 672 ordered drawn pairs collide, and a binary16 key also gives 0 (measured). The pass probability over eight draws is therefore 1, whatever the admission does.

If a runner happened to run f_u warm on a store primed at its net neighbour, 979,919 of 10⁶ f_u values would expose the stale hit (measured). No clause requires that, so this is not credit.

**Residuals considered.**

1. The [Range] residual reads "Strength credit: a strength-only fault **on this plate** … Narrower strength bands … are uncredited". This fault is not on that plate and not strength-only: it needs a prior warm state in the same cell.
2. The walk's limits: "closed cache classes only for the operations and products tested below", "Credit only the products explicitly run here", "Unproved pairs and faults needing three or more axes", "edit adjacency". These limit operations, class products, depth, branch shape and command mixes. None of them limits the value resolution of a credited class. The strength-by-history pair is a proved pair the rows claim; AE029 even runs the strength diagonal. Reading "edit adjacency" as covering this would also uncredit every stale-key fault, which is what the walk exists to close.
3. X70(2)'s "input band narrower than δ" names a band of one input value. Here the failing strengths cover all of [0,1] once a prior lies in the same cell.

The credit sentence, "Credited strength domain: every strength in the full Coverage v1 range [0,1]", sits in the same paragraph that defines the s_i rule the walk inherits. So the 0.001 grid is a draw-domain restriction of the walk relative to the credited domain. It was not chosen to expose a fault, but it hides this escape. That is a reject ground under the stop rule, in both rows.

The installed rows had the same grid walk (in [0.33,0.40]) but no stated domain; AX4 reading (c) would already make this an escape there. Round 18's explicit credit sentence makes it unambiguous.

**What would close it** (not a new round requirement; for the lead). Either option suffices:

- Declare in each row's walk: "Cache and history credit for strength covers edits between strengths at least 0.0011 apart; key resolution finer than that is uncredited."
- Or issue a within-cell warm edit on every sink and tier, for example the walk's strength edit replaced on one step by s→f32(s+d) with d uniform over (−0.001,0.001)\{|d|≤2e-5}, plus a fixed pair such as 0.5→f32(0.5004). Even then, a residual is needed for key resolution finer than the pair spacing. A binary16 key separates 0.5 from 0.5004.

## Replay of regenerated draws

Generator as stated in report.md: SplitMix64; pick(n) discards outputs below 2⁶⁴ mod n; free strengths come from the state xor 0x4000000000000000. My admission is exactly the report's steps 1–2:

- AE029: 3(ingress(10)−1)·s/9>1.001 for each s_i. Then the signed sub-fixture: 4 at (12,70), −0.5 red at (11,70), (−0.25,0,0,0.5) at (27,70) and 2 at (28,70), after ingress, times opacity. Red at (11,70) and (27,70) must stay below −2e-5 after pass A and pass B, for A in {s0,U,V,T}, B in {s1,U,V,T}, opacities {0.70,0.76,0.80,third}, plus unscaled at (s0,s1).
- PR071: the cluster sum with high, h≥1.

Full fixture step 4 was not run. It aborts in the writer's probe only on failure, and no abort is reported.

| Row j | Admitted attempt | Values (probe) | Matches report |
|---|---|---|---|
| AE029 0 | 2 | 481,832,370 · A 568,233,337 · B 705,784,087; phase 276; third 0.61; order 3501462; f_u 3dc7d5d8; f_b 3e8dbabb | yes |
| AE029 1 | 6 | 362,474,672 · 219,441,585 · 094,526,896; 340; 0.65; 0641532; 3ef39a0e; 0202b11e | yes |
| AE029 2 | 49 | 536,368,719 · 543,303,241 · 991,505,300; 323; 0.68; 0534612; 3eb84916; 1b899fbf | yes |
| AE029 3–7 | 4, 9, 36, 7, 3 | as report rows j=3–7 | yes |
| PR071 0–2 | 1, 2, 3 | as report rows j=0–2 (high 4118f0a1, 41172e76, 411a6cb1) | yes |
| PR071 3 | 9 | 449,879,401,644; high 411684ba; 962; 0.26; 5460231; 3e826c0e; 155cf002 | yes |
| PR071 4 | 1 | as report row j=4 (high 411d51dd) | yes |
| PR071 5 | 4 | 294,789,693,003; 411d14ed; 290; 0.28; 3604251; 3e9f656e; 231b9c7b | yes |
| PR071 6–7 | 2, 1 | as report rows j=6–7 | yes |

Attempt words, printed (first and last raw SplitMix64 output of each attempt):

- **AE029 j=0.** Attempt 1 has ticks 912,12,620,…, with first word `0fda52aa815407ac` and last `bf04bcaee41856e2`. It fails the cluster (s1=0.012) and the signed predicate. Attempt 2 has first word `7cb3ccdc2c10b5cb` and last `574cdf0f52ecc2d9`, and is admitted.
- **AE029 j=2.** Attempts 1–48 are rejected, each by the cluster, the signed predicate or both. Examples: attempt 13 passes the cluster and fails the signed predicate; attempt 3 is the reverse. Attempt 49 has first word `3f687a65ce12e62b` and last `e30d5167e9c905f7`, and is admitted.
- **PR071 j=3.** Attempts 1–8 fail the cluster, for example attempt 1 with s0=0.008. Attempt 9 has first word `a5cce4e875ede758` and last `2683cc9dc141dd20`, and is admitted.
- **PR071 j=5.** Attempts 1–3 fail. Attempt 4 has first word `43ceb37f132b78d9` and last `a9f4c1bd80502987`, and is admitted.

The full log is `~/.cache/cv31-1213/run.log` (109 lines). My independent admission reproduces every rejected and every admitted attempt, so the draw section is replayable from the repository alone.

## Limits

- Model arithmetic only. No app, guest, runner, cache, sink, GPU or file path ran (X69 stays open).
- I did not run admission step 4 (the full fixture and the catalogue sweep), the weak set, the 836 earlier catalogue entries on the regenerated draws, or the AE029 packer plates. Those rest on PX18b's `final.log` and on CV28 and CV29.
- I did not simulate the exposure figures (arithmetic check only), and I did not enumerate the round 17 "nine fixed strengths and edits".
- The counterexample's pass probability of 1 rests on reading the rows as written. If the lead reads the walk's "operations … tested" as limiting strength credit to the grid, it becomes a declared gap. In that case the row should say so in one sentence (the first option above).

Verdict AE029: reject 3d018c179f650b19
Verdict PR071: reject 8e0ecea74329c403
