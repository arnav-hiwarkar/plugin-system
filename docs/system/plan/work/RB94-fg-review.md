# RB94 · FigCraft FG062 round 3 · recomputation review

13 December 2026 UTC (started 20:27, probe output 20:30). Reviewer: RB94, independent recomputation. Row hash `b320f57723d16b25` (checked with `xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates`).

## Scope and method

1. Read the FG062 row in `docs/system/plan/work/P16-figcraft-gates/figcraft.tsv` (line 58, all 12 fields) before the Round 3 section of `report.md`.
2. Wrote a dependency-free Rust probe from the row's formulas: SplitMix64, the Blobs v1 anchor formula, the SVG `num` rounding, the PNG premultiplied/straight conversions, and the depth-two, clear and sticky replays. No crate is needed, so nothing was fetched.
3. Did not read `~/.cache/p16c-1213/`.
4. Read `report.md` only for values the row does not state: the draw 1613 table and the Round 2 randomness net (via RB68).
5. Checked the pin `plugins-figcraft 3edf3755897f` for the generator code the row cites.

Probe source: `/home/ash/.cache/rb94-1213/probe/rb94.rs`. Build and run (no cargo, no app checkout touched):

```
TMPDIR=/home/ash/.cache/rb94-1213/tmp rustc --edition 2021 -O -C codegen-units=1 \
  -o /home/ash/.cache/rb94-1213/probe/rb94 /home/ash/.cache/rb94-1213/probe/rb94.rs
/home/ash/.cache/rb94-1213/probe/rb94 row
/home/ash/.cache/rb94-1213/probe/rb94 round2
```

Build and run times: under 1 s each. Output files: `~/.cache/rb94-1213/probe/out-row.txt` and `out-round2.txt`.

## Results

| Figure the lead named | Row value | Recomputed | Status |
|---|---|---|---|
| I1 x at randomness 0.1 | -296.452747 | -296.452746715 | reproduces |
| I1 x with zero shortcut | -289.620000 | -289.620000000 | reproduces |
| I1 x after clear (main 0.5) | -323.783734 | -323.783733574 | reproduces |
| I1 x sticky (1.5) | -392.111201 | -392.111200722 | reproduces |
| Depth-two B-first, A's pair (seed 9, r 1.6) | -336.524123 | -336.524123166 | reproduces |
| Replay of newest batch only (seed 8, r 1.6) | -330.145978 | -330.145977824 | reproduces |
| Draw 1613 Undo (I1 S 67.525905 restored) | -249.457197 | -249.457197420 | reproduces, see note 3 |
| Draw 1613 incorrect clear (I1 S from main) | -252.729252 | -252.729252351 | reproduces, see note 3 |
| SVG tie table, +62.0625 | 62.062 / 62.063 / 62.063 | 62.062 / 62.063 / 62.063 | reproduces |
| SVG tie table, +62.1875 | 62.187 / 62.188 / 62.188 | 62.187 / 62.188 / 62.188 | reproduces |
| SVG tie table, -62.0625 | -62.063 / -62.063 / -62.062 | -62.063 / -62.063 / -62.062 | reproduces |
| SVG tie table, -62.1875 | -62.188 / -62.188 / -62.187 | -62.188 / -62.188 / -62.187 | reproduces |
| PNG premultiplied [128,128,128,128] to straight | 255 | 255 | reproduces |
| PNG reimport of premultiplied 128 at alpha 128 | 64 when unchanged | 64 | reproduces |
| PNG straight 127 and 128 at alpha 2 | both reimport to 1 | 1 and 1 | reproduces |
| PNG straight 42 and 43 at alpha 6 | both reimport to 1 | 1 and 1 | reproduces |

Pixel (964,256) itself was **not** recomputed. See "Not verified".

Other row figures also reproduced: M anchor 0 x 277.013809, I1 anchor 0 x -392.111201, I2 anchor 0 x -323.783734, radius factors 0.767404, 0.302211 and -0.362320, the 0.003809 grid offset, the 1.6 case (-398.943947, factor -0.453141), seed 8 and 9 variants, gap 20 variants, and the I1 width 64 variant (-382.722307). Every check passes (59 checks, 0 fail).

### Hard counterexample: the composed SVG transform

- Operands 12, 40 and 10.0625 are dyadic. Their sum in binary64 is 62.0625 with bits `0x404f080000000000`. Probe check passes (`12 + 40 + 10.0625 bits`).
- The world origin is identity, and all linear parts are identity, so the composition adds zeros and introduces no rounding. The probe did not run kurbo. The exactness claim rests on the dyadic operands and on these zero terms.
- `62.0625 * 1000` gives `62062.5` exactly, bits `0x40ee4dd000000000`.
- The row's tie triples reproduce for all four signs and both magnitudes. The predecessor (one ulp, about 7.1e-15) times 1000 rounds to 62062.4999999999927 in binary64, so `num` gives 62.062, not 62.063. That result depends on the product rounding to the nearest double, which it does here.

### Falsifiable test: randomness net

- Row net: `n/20` for n = 0..40, plus 0.1 and 1.95. Probe model of RB68's fault (a guest reads randomness in (0, 0.125) as 0). Fault detected: **true**. Probe reports PASS.
- Round 2 net: `{0, 0.2, 0.5, 1.5, 1.9, 2.0}`. This list is my reading of RB68's description ("0, 2 and the fixed cases" plus draws in 0.2 to 1.9). I did not read the exact Round 2 witness list. Fault detected: **false**. Probe reports FAIL (exit 1).

So the probe passes on the row's net and fails on the round 2 net, as the brief requires.

## Findings

1. **Arithmetic reproduces.** Every figure named in the brief and every other numeric claim I checked reproduces from the row's formulas. Probe output: 59 PASS, 0 FAIL. Row mode exit 0. Round 2 mode exit 1.

2. **The Blobs oracle is not in the pin.** I searched `plugins-figcraft 3edf3755897f` with `git --no-lazy-fetch grep` for `vector.generator`, `Blobs`, SplitMix constants (`0xBF58476D1CE4E5B9`) and `splitmix` in `.rs` and `.md`. No generator code exists. The row cites `crates/engine/src/cmd/create.rs:107` as the `vector.generator` slot. At that pin, line 107 is inside the `vector.create` spec. So my reproduction checks the row's arithmetic against the row's own definition, not against a pinned implementation. Pinned-code verification of Blobs v1 remains open.

3. **Draw 1613 bit order is inferred.** The row says "state 1100110" but does not state the bit order for the seven classes. A brute-force search over the draw 1613 values in `report.md` (round 3 table, lines 392 to 401) found one combination that gives -249.457197 with I1 S 67.525905 present (and -252.729252 with I1 S from main). The combination is: walk seed `0x74e993a298166d86`, I1 randomness walk 1.108745, main gap baseline 12.693365, P width baseline 523.185190, and I1 S 67.525905. The search space was 162 combinations, and each target had exactly one match. That combination fits the order (seed, main randomness, main S, gap, I1 randomness, I1 S, P) = 1100110. This order is my inference, not a stated fact. The row should name the order.

4. **Gap is a variable, not fixed at 8.** Draw 1613 shows I1's G origin at x = P + 12 + S + gap and width = W - 24 - gap - S. The baseline M origin 93.925371 and width 238.574629 reproduce only with gap 12.693365. The row's case 1 uses gap 8, so this matches. The row's text "gap 8" should not be read as a fixed value in the randomness and admission rules.

5. **Round trip for the straight/premultiplied conversion.** For all 32,895 legal (c, a) pairs with a of at least 1, straight(c, a) then premult_reimport gives c back with zero mismatches. This checks my arithmetic formulas only. It does not check the pinned encoder or the sRGB screen pack.

## Not verified

- **PNG edge pixel (964,256).** I did not run a rasterizer. The claim that at least one code differs by more than 2 needs the tiny-skia render. Unverified.
- **Pinned encoder and decoder, 32,896 + 65,536 pair controls, and the 256-tuple packs.** Not run. Only my arithmetic was checked.
- **Draw 1613 admission.** The row says all 448 one-edit transitions change B by at least 5.455081 units. I did not compute B over the scene. Unverified.
- **Round 2 randomness net.** The falsifiable test uses my reading of RB68. The exact Round 2 list is not confirmed.
- **Other RB68 faults.** The newest-batch-only replay figure reproduces as arithmetic. The queue-replay behaviour, override clearing and export rounding were not tested by this review.
- **SVG and PNG exporter output and the reopened file.** Not run. No app checkout was built or run, per the brief.

## Verdict basis

The brief's accept rule needs two things I did not establish: that no passing wrong implementation exists outside the row's declared uncredited items, and that an admitted draw exists. The figures reproduce, but I did not test the full fault set, the pinned implementation, the pixel claim or draw admission. I found no defect in the figures. So this verdict is a **reject for lack of evidence**, not a finding of a fault. A fuller review (pinned Blobs code, the other RB68 faults, the PNG rasteriser, and draw 1613 admission) could change it.

## Probe output (`rb94 row`, exit 0)

```
== 0. SplitMix64 vectors and seed-7 unit draws
PASS mix(0)                                                     got 16294208416658607535  row 16294208416658607535
PASS mix(1)                                                     got 10451216379200822465  row 10451216379200822465
PASS mix(7)                                                     got 7191089600892374487  row 7191089600892374487
PASS u_0 seed 7                                                 got      0.465192451  row      0.465192451  |d| 3.715e-10
PASS u_1 seed 7                                                 got      0.107775733  row      0.107775733  |d| 3.000e-10
PASS u_2 seed 7                                                 got      0.908213199  row      0.908213199  |d| 5.535e-11
PASS u_3 seed 7                                                 got      0.263163697  row      0.263163697  |d| 3.446e-10
PASS u_4 seed 7                                                 got      0.557207501  row      0.557207501  |d| 3.669e-10
PASS u_5 seed 7                                                 got      0.168960066  row      0.168960066  |d| 3.794e-11
PASS u_6 seed 7                                                 got      0.227477799  row      0.227477799  |d| 1.636e-10
PASS u_7 seed 7                                                 got      0.809739497  row      0.809739497  |d| 4.962e-10
PASS u_8 seed 7                                                 got      0.524069486  row      0.524069486  |d| 1.265e-10
== 1. Case 1 anchor 0 (world x, y)
PASS M anchor 0 x                                               got    277.013809004  row    277.013809000  |d| 3.944e-9
PASS M anchor 0 y                                               got   -120.250000000  row   -120.250000000  |d| 0.000e0
PASS I1 anchor 0 x (r 1.5)                                      got   -392.111200722  row   -392.111201000  |d| 2.775e-7
PASS I1 anchor 0 y                                              got   -240.250000000  row   -240.250000000  |d| 0.000e0
PASS I2 anchor 0 x (r 0.5)                                      got   -323.783733574  row   -323.783734000  |d| 4.258e-7
PASS I2 anchor 0 y                                              got   -104.250000000  row   -104.250000000  |d| 0.000e0
PASS radius factor r 0.5 j 0                                    got      0.767403775  row      0.767404000  |d| 2.253e-7
PASS radius factor r 1.5 j 0                                    got      0.302211324  row      0.302211000  |d| 3.241e-7
PASS smallest radius factor I1 (r 1.5)                          got     -0.362319799  row     -0.362320000  |d| 2.014e-7
PASS M anchor x distance to 0.01 grid                           got      0.003809004  row      0.003809000  |d| 3.944e-9
== 2. Case 1 randomness and override figures
PASS I1 x at randomness 0.1                                     got   -296.452746715  row   -296.452747000  |d| 2.852e-7
PASS I1 x zero shortcut (r 0)                                   got   -289.620000000  row   -289.620000000  |d| 0.000e0
PASS I1 x after clear (main 0.5)                                got   -323.783733574  row   -323.783734000  |d| 4.258e-7
PASS I1 x sticky (1.5)                                          got   -392.111200722  row   -392.111201000  |d| 2.775e-7
PASS I1 x at randomness 1.6                                     got   -398.943947437  row   -398.943947000  |d| 4.373e-7
PASS I1 smallest radius factor at 1.6                           got     -0.453141118  row     -0.453141000  |d| 1.185e-7
INFO I1 x at 2.5 (refused by author, not stored): -460.438668
== 3. Depth-two B-first replay candidates (I1 anchor 0 x, S 40, P width 480)
INFO seed 7 r 0.5 -> I1 x -323.783734
INFO seed 7 r 1.5 -> I1 x -392.111201
INFO seed 7 r 1.6 -> I1 x -398.943947
INFO seed 8 r 0.5 -> I1 x -302.284368
INFO seed 8 r 1.5 -> I1 x -327.613104
INFO seed 8 r 1.6 -> I1 x -330.145978
INFO seed 9 r 0.5 -> I1 x -304.277538
INFO seed 9 r 1.5 -> I1 x -333.592615
INFO seed 9 r 1.6 -> I1 x -336.524123
INFO candidates matching -336.524123 (grid seeds 7-9, r 0.5/1.5/1.6): [(9, 1.6, -336.5241231662819)]
INFO candidates matching -330.145978 (grid seeds 7-9, r 0.5/1.5/1.6): [(8, 1.6, -330.1459778240923)]
PASS I1 x seed 9 r 1.6 (A's first pending pair)                 got   -336.524123166  row   -336.524123000  |d| 1.663e-7
PASS I1 x seed 8 r 1.6 (B-first state)                          got   -330.145977824  row   -330.145978000  |d| 1.759e-7
== 4. Round 2 fault net test (RB68 guest: randomness in (0,0.125) read as 0)
INFO net mode "row", fault detected: true
PASS falsifiable: fault detected under row net, missed under round 2 got true  row true
== 5. SVG tie table (x translation operands, num = round-half-away at 1e-3)
PASS 12 + 40 + 10.0625 bits == 0x404f080000000000               got 4633931337680551936  row 4633931337680551936
PASS 62.0625 * 1000 == 62062.5 exactly                          got 62062.5  row 62062.5
PASS tie 62.0625    operands pred/val/succ -> ["62.062", "62.063", "62.063"] row ["62.062", "62.063", "62.063"]
PASS tie 62.1875    operands pred/val/succ -> ["62.187", "62.188", "62.188"] row ["62.187", "62.188", "62.188"]
PASS tie -62.0625   operands pred/val/succ -> ["-62.063", "-62.063", "-62.062"] row ["-62.063", "-62.063", "-62.062"]
PASS tie -62.1875   operands pred/val/succ -> ["-62.188", "-62.188", "-62.187"] row ["-62.188", "-62.188", "-62.187"]
INFO 62.0625 product bits 0x40ee4dd000000000
== 6. PNG edge pixel and reimport (premultiplied to straight to premultiplied)
PASS straight(128,128)                                          got 255  row 255
PASS straight(1,2)                                              got 128  row 128
PASS straight(1,6)                                              got 43  row 43
PASS reimport(255,128)                                          got 128  row 128
PASS reimport(128,128) unchanged input                          got 64  row 64
PASS reimport(127,2)                                            got 1  row 1
PASS reimport(128,2)                                            got 1  row 1
PASS reimport(42,6)                                             got 1  row 1
PASS reimport(43,6)                                             got 1  row 1
INFO legal (c,a) pairs with a>0: 32895, straight->premult round trip mismatches: 0
INFO round trip of premultiplied [128,128,128,128]: straight 255 then back 128
== 8. Draw 1613 (values from report round 3 table, not from the row)
PASS draw 1613 I1 radius factor min (baseline)                  got     -0.740232843  row     -0.740233000  |d| 1.568e-7
PASS draw 1613 I1 radius factor max (baseline)                  got      0.883297873  row      0.883298000  |d| 1.271e-7
PASS draw 1613 M origin x (baseline)                            got     93.925371000  row     93.925371000  |d| 0.000e0
PASS draw 1613 M bounds width (baseline)                        got    238.574629000  row    238.574629000  |d| 2.842e-14
INFO draw 1613 baseline M anchor 0 world (x, y): 276.282493 -120.250000
INFO combos giving -249.457197 with I1 S 67.525905: (seed, r index, gap, P) -> [(1, 4, 0, 0, -249.45719742021708)]
INFO combos giving -252.729252 with I1 S from main: (seed, r index, gap, P, main S) -> [(1, 4, 0, 0, 0, -252.72925235126093)]
PASS draw 1613 Undo x reproduced by some value combination      got true  row true
PASS draw 1613 incorrect clear x reproduced by some combination got true  row true
== 9. Other case-1 variants named in the row (anchor 0 world x)
PASS M seed 8 anchor 0 x                                        got    290.082050781  row    290.082051000  |d| 2.190e-7
PASS I1 seed 9 anchor 0 x (r 1.5)                               got   -333.592615468  row   -333.592615000  |d| 4.684e-7
PASS M gap 20 anchor 0 x                                        got    279.698624697  row    279.698625000  |d| 3.027e-7
PASS I1 gap 20 anchor 0 x (r 1.5)                               got   -387.416753642  row   -387.416754000  |d| 3.576e-7
PASS I2 gap 20 anchor 0 x (r 0.5)                               got   -321.098917881  row   -321.098918000  |d| 1.192e-7
PASS I1 S width 64 anchor 0 x (r 1.5)                           got   -382.722306562  row   -382.722307000  |d| 4.377e-7
PASS I1 r 1.6 anchor 0 x (case 1 geometry)                      got   -398.943947437  row   -398.943947000  |d| 4.373e-7
== 7. Summary: pass 59 fail 0
```

Round 2 mode (`rb94 round2`, exit 1) differs only in section 4: `INFO net mode "round2", fault detected: false` and `FAIL falsifiable ... got false row true`, summary `pass 58 fail 1`.

Verdict FG062: reject b320f57723d16b25
