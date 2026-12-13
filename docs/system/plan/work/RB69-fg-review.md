# RB69 independent review: FG062 round 2

Checked 2026-12-13 20:01 UTC in plugins-home. The row at `docs/system/plan/work/P16-figcraft-gates/figcraft.tsv:58` hashes to `10221cea8a4eb60c` with the requested `xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` command. I read the row and ran the row-first probe before opening Round 2 in `docs/system/plan/work/P16-figcraft-gates/report.md`. The report's printed witness file has SHA-256 `523162060b979ceab31bae37309084f691868840f0279cfa201a85cb553cfd86`.

## Independent recomputation

I wrote `/home/ash/.cache/rb69-1213/src/main.rs` from the row's oracle and fixture. It has no dependencies or code comments. The first probe confirmed the fixed vectors, seed-7 values and case-1 anchors before I read the report. Afterward I entered the printed witness values for draws 1613, 1614 and 1615 and replayed their placements and admissions. Continuous values are the six-decimal values printed in the witness.

Build and run command:

```text
TMPDIR=/home/ash/.cache/rb69-1213/tmp cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb69-1213/Cargo.toml --target-dir /home/ash/.cache/rb69-1213/target
```

Output:

```text
vectors: mix(0)=e220a8397b1dcdaf mix(1)=910a2dec89025cc1 mix(7)=63cbe1e459320dd7
seed 7 u_j: [0.465192451, 0.107775733, 0.908213199, 0.263163697, 0.557207501, 0.168960066, 0.227477799, 0.809739497, 0.524069486]
case 1 anchors: M 277.013809, I1 -392.111201, I2 -323.783734; fixed PNG placement at density 1: 960x512
case 1 SVG I1 local x 248.388799278 rounds to 248.389 plus translation 60 -> 308.389; rounded sum -> 308.389
blind writes: B then A => pending A remains seed 9 then settles 9 (-333.592615); A then B => pending B remains seed 8 then settles 8 (-327.613104)
blind-write deliveries: B-first seq1 A/B=9/8, final=9/9; A-first seq1 A/B=9/8, final=8/8; latest-over-pending and no-replay outcomes fail in both orders
draw 1613: 448 transitions min 5.455081; all 128-state widths min 190.581532; I1 rho min -0.740233; rule5 half margin 0.00001856, grid margin 0.001255; rule6 fraction 0.643235, tie margin 0.000002597; rule7 coordinate -210.186995809, grid gap 0.003004; rule8 splits I1=10 I2=13; PNG IHDR/reimport density 1 1047x512; rule9 pre-step gap min 4.775810; small steps 144, min 0.596641, five-cover min 0.596641; fixed min 9.609970; Undo/third min 4.664042; return min 4.042938; reseed min 54.761938; seed-pair min 162.947797; first split Some((1, 243.85123333610488, 69.425371, 313.276, 313.277))
draw 1614: 448 transitions min 6.372348; all 128-state widths min 204.382278; I1 rho min -0.396793; rule5 half margin 0.00003172, grid margin 0.001497; rule6 fraction 0.833188, tie margin 0.000006380; rule7 coordinate -441.337494567, grid gap 0.002505; rule8 splits I1=5 I2=12; PNG IHDR/reimport density 1 911x512; rule9 pre-step gap min 5.752111; small steps 144, min 0.602539, five-cover min 0.602539; fixed min 4.047906; Undo/third min 12.815206; return min 6.372348; reseed min 37.016471; seed-pair min 110.396215; first split Some((1, 137.28925869518184, 91.805257, 229.094, 229.095))
draw 1615: 448 transitions min 11.230093; all 128-state widths min 233.125764; I1 rho min -0.265493; rule5 half margin 0.00001553, grid margin 0.001092; rule6 fraction 0.873188, tie margin 0.000005012; rule7 coordinate -399.057382921, grid gap 0.002617; rule8 splits I1=7 I2=4; PNG IHDR/reimport density 1 1112x512; rule9 pre-step gap min 5.783282; small steps 144, min 0.710237, five-cover min 0.710237; fixed min 16.869983; Undo/third min 3.559357; return min 3.450526; reseed min 59.332346; seed-pair min 165.177940; first split Some((1, 399.6264736902356, 74.874236, 474.5, 474.501))
```

## Findings

- The three SplitMix64 vectors, all nine seed-7 values, and the case-1 anchor coordinates reproduce. Fixed case 1's split SVG operands both round to `308.389`; as expected, the fixed case alone does not witness rule (8).
- The fixed PNG dimensions are 960 × 512. At density 1, reimport places it at 960 × 512 units. The two redrawn dimensions are 911 × 512 and 1112 × 512 units at density 1.
- The two blind-write server orders reproduce. The pending client's view survives the first remote delivery, and the last server write wins. The model rejects latest-over-pending and no-replay outcomes in both orders.
- Draws 1614 and 1615 replay. All nine admission rules pass. The minimum transition, fixed witness, covering/small-step, Undo-then-third, return, reseed and seed-pair changes exceed their 0.5-unit requirement. Rule (8) has split operands on both instances for each redrawn draw. For 1614, local `137.289258695` plus translation `91.805257` rounds separately to `229.094`, while the sum rounds to `229.095`.
- Rule (9) passes every tested small step from baseline and five covering states. All values stay in their credited ranges. The smallest pre-step gap is 5.752111 units on draw 1614, above the 3-unit subtraction.
- I independently recomputed RB55's unchanged covering-step minimum on draw 1613: 120 steps over the five covering states, minimum 0.596641 units. Including the baseline adds 24 steps and leaves that same minimum.

## Limits

The probe recomputes the row's mathematical model and the report's printed values. It did not run FigCraft, its plugin adapter, collaborative Room harness, SVG writer/importer, PNG codec, renderer, or native save/reopen. Those runtime and recorder claims remain unverified here. The probe's output does not establish implementation behavior at the app pin.

Verdict FG062: accept 10221cea8a4eb60c
