# RB138 · PhotoCraft PC035 round 7

13 December 2026, 21:28–21:38 UTC · P5/PC-R1 correctness review. The prescribed
`xtask joins docs --hash photocraft PC035` printed `430c40a64ee2f387`, matching
the candidate and the proposed manifest. Round 7 exists only in the working tree
of plugins-home at `27e92f9` (row, manifest and report.md modified, not yet
committed). I judged that working copy. I read the row and wrote down findings
before opening the report. [Candidate](P11-photocraft-gates/photocraft.tsv#L34) ·
[Manifest](P11-photocraft-gates/gates-photocraft.tsv#L2) ·
[Amended X70](X70r-convergence.md#5--paste-ready-changes) · [RB115](RB115-pc-review.md) ·
[RB116](RB116-pc-review.md)

**Result.** RB115's five findings and RB116's figure are closed or explicitly
declared uncredited. One new value-axis gap remains. A wrong guest passes every
case, held clause and null with probability **1**, and the row does not declare
the gap uncredited. The cause is that the guest's own input values never enter
two bands inside the range the row credits.

## Decisive finding · guest input value bands

The row says "Credit straight linear RGB only in [−0.25,1.25]". Amended X70(2)
says interior value faults are closed by a fixed δ-net across each credited channel
range. A fault in a band narrower than the stated δ is then uncredited. PC035 has
no δ-net and states no δ for the values the guest reads. The only band wording
("faults confined between enumerated levels are uncredited", "no claim for
unlisted values") is inside case V. V is a bypass route with no guest, and that
wording limits conversion credit only.

**Where the guest actually reads values (measured, source of the fixtures).**

- H random plate: red is `level + u1/16` with level in [0.1,0.2) or [0.8,0.9).
  Over the eight admitted seeds the largest red below 0.3 is 0.26095447. Green and
  blue are k/2²⁴ in [0,1). Nothing random is negative or above 1.
- H fixed overrides outside the protected conversion rectangle hold −0.25,
  −0.25+2⁻¹⁵, −0.125, 0, 1/8 to 7/8, 1, 1.125, 1.25−2⁻¹⁵ and 1.25.
- D, U, L and F use 0 and 1. Q uses 0.3001, 0.7501, 1 and 1.25. T uses 0, 1,
  2⁻¹⁶, 1−2⁻¹⁶ and donors offset by ±2⁻¹⁴ or ±2⁻¹³.
- The conversion region holds many values in (−0.25,0), but S is 0 there and on
  its two-pixel halo in x and one-pixel halo in y. No pixel with S>0 reads it.

So no guest-active read in any case falls in (−0.12,−0.001) or (1.001,1.12) in
any channel. No red read falls in (0.31,0.74). The probe built all 24 H plates
(eight seeds × P0, P1, P2) from the recipe and found 0 samples in those bands
outside the conversion region. It also found 0 distinct values in (−0.125,0) or
(1,1.125) there.

**Two passing wrong guests (measured).** Both copy the pixel through where the
factor t=sS is 0, as the row's D wording does ("V elsewhere").

| Guest | Fault | Bit differences from the reference return | Error on a witness |
|---|---|---:|---:|
| Snapping | Where t>0, sets any straight read in [−0.12,−0.001] to 0 and in [1.001,1.12] to 1 before the four-tap mix | 0 of 25,090,560 pixels × 3 channels | 0.054958 at centre −0.05, donors −0.06, t=f32(0.602)×f32(210/255) |
| Red skip | Where t>0 and the straight centre red is in [0.31,0.74], returns the centre red unrepaired | 0 of 25,090,560 pixels × 3 channels | 0.049576 at centre 0.5, donors 0.6, same t |

I compared the returns on every pixel of each of the 24 plates. Each plate used
its tuple's three strengths and the S codes 210, 70, 128, 255 and 0, with S=0 in
the protected rectangle. The returns are bit-identical. Every later plane, hash,
file and history check is computed from these returns, so it is identical too.
Transposes, flips and the ±1 px translations only move or crop the same values.
The translation fill is transparent black, which reads as 0. Neither guest
touches a cross, the conversion plate, T or the Q controls. Both pass with
probability **1** over any eight admitted draws. Neither fault is below tolerance,
needs three axes, depends on edit adjacency or is history-only.

The snapping guest is a realistic "tidy small excursions" bug. Its effect stays
inside the credited range and is 0.055 straight at the witness. The same gap lets
an exact-word trigger pass. For example, f32(0.4)=`3ecccccd` has an odd last
mantissa bit in [0.25,0.5), so k/2²⁴ never produces it and no fixture holds it.
A stated δ would make such a trigger uncredited.

**Fix (either is enough).** (a) Add an X70(2) δ-net with an active guest: a fixed
plate of isolated opaque centres at pitch 3 whose centre and donor values step
through [−0.25,1.25] at a stated δ separately in R, G and B, with S>0. Run D and
L on both sinks, and declare bands narrower than δ uncredited. (b) Or narrow the
credit to the guest input values actually exercised: the H random support per
channel and the listed fixed values. Name the open bands as uncredited outside
case V, and change "Credit straight linear RGB only in [−0.25,1.25]" to match.

## Questions in the brief

| Item | Result and deciding clause |
|---|---|
| 1. Strength set | **Closed by enumeration, with a declared residual.** All 122 table pairs match nearest-even casts of the decimals, and the f64 route agrees on all 120 H words (measured). All 24 drawn s fields are in the set. Q runs D and L at every word, and RB115's f32(0.55) at f32(0.603) fails by 0.02384997194409. There is no production strength control. At `6f2c920b2f23` PhotoCraft has no plugin parameter code (`git grep` found no `derive(Params)`, `ParamId<` or `raster.effect` under crates/). The guest's declared range and step are not in the row, so no host range or step can be cited. SDK §4 gives an `f32` slider with a number field, and [sdk.md:467–486,510–536](../../sdk.md#L467) only constrains interactive input. The row's "Other words, including the two f32 neighbours of 0.603, UI rounding paths … are uncredited" is checkable as a set: 122 credited words out of 1,065,353,217 f32 words in [0,1] if the guest declares 0..=1. Nit: the null says "one strength uses the wrong coefficient" without "listed". |
| Hard counterexample, f32 neighbour of a typed 0.603 | **Passes, inside the declared residual.** Measured host routes for "0.603": parsing as f32, parsing as f64 then casting, f32(60.3)/100, f32(60.3)×f32(0.01), f32(0.602)+f32(0.001) and 603/1000 in f32 all give the credited `3f1a5e35`. f32(603)×f32(0.001) gives the upper neighbour `3f1a5e36`. Summing 603 steps of f32(0.001) gives `3f1a5def`. A guest wrong only at `3f1a5e36` passes Q, which issues exact bits, and H, which draws only table words. The row names this neighbour as uncredited, so it is not a finding. If the guest declares a percentage, the f32(typed)/100 route gives an uncredited word for 56 of the 120 H settings. Users then reach uncredited words often. The product text should say so. |
| 2. Forks | **Closed.** Six live walks per sink each put one class last and fork it to its third value: "For each other last class in bit order move just that class to the end". The row adds "Reject reuse of the discarded sibling gated on any one of the six branch classes, tested separately". RB115's (5/6)⁸ bound no longer applies. A cache wrong only on a fork after a two-step Undo passes. It is declared: "The third level is credited only at its enumerated branch point" and "other edit sequences … are uncredited". |
| 3. Jumps | **Closed for spans 1–3 live and 1–2 baked.** A select from i+3 to i, a select back, and a delete of i+1 from i+3 run on a baseline/walk/baseline/walk history per class. The pinned `delete_state` undoes once per state from i to current, then clears Redo (`history_cmds.rs:64–86`, read). So deleting a row two below the cursor is span 3 and is credited live. For D and U it is span 3 and declared uncredited ("For D and U credit spans 1 and 2 only"). A stale four-row jump passes and is declared ("Longer spans … are uncredited"). The native loop can go farther. |
| 4a. `be700000` writer fault | **Closed by fixture.** At alpha 1, the third V plate's −0.234375 composes to `be700000` exactly. 19 of the 27 alpha words return that word (measured, same count as the report). A writer that zeroes only that word fails the whole-file check. Value-only faults on unlisted words are declared ("No claim for unlisted values even for a fault independent of alpha"). |
| 4b. Active-alpha associated ceiling | **Closed by fixture at a=0.875.** J(1)=1.25 straight gives associated 1.09375, and a ceiling at 1 loses 0.09375 (measured). Other alphas are declared ("other active alpha × excursion combinations outside the fixtures are uncredited"). |
| RB116 figure | **Reproduced.** R=0.57100000861883160, with base `3f122d0e`, h(v)=`3e99a000` and h(b)=`3f400000`. The four table rows give 8.9999917746e−4 (twice), 8.0614125729e−5 and 1.9922736883e−4. The f32-versus-f32 difference is 8.0585479736e−5. The binary64 difference is 8.0575883295e−5, RB116's value. Centre-only and taps-only give 2.0365893938e−5 and 6.0209989357e−5. h(F)−F is 1.9919872284e−4. All match the report to the printed digits. |

## Other checks

- **Draw replay (measured).** For each seed 1213–1220 I regenerated the printed
  attempt from the stream. All eight 29-field lines match byte for byte: salt,
  levels, s, o, edges and the shuffle. Every earlier attempt fails the s or o gap
  rule. The row's other admission predicates did not need to be modelled to explain
  any rejection. No catalogue predicate enters admission.
- **Seams (source, read).** PC-03 `target_of` is at targeting.rs:37. F changes the
  target to Mask. PC-04 `edit_with` is at execute.rs:291. D, U and F need its
  history boundary. PC-08 `replace_contents_bytes` is at contents.rs:112. H and G
  replace P with it. PC-19 `mix` is at smart_mix.rs:82. L's Normal opacity stage
  calls it. All four are at `6f2c920b2f23`, and each is needed by a clause of the
  product. `plan` and `raster::kernels` are needed by the dispatch clause.
- **Not rechecked.** I did not regenerate the TIFF layout, H input hashes or V
  hashes. RB115 reproduced them for round 6, and the round 7 report keeps them
  unchanged. Recomputation is RB139's role. No PhotoCraft, Wasm, runner, native
  history, cache or file path ran. All findings are numerical models of the
  fixtures and the reference repair, not runtime observations.

## Probe

`~/.cache/rb138-1213/probe` uses only the Rust standard library. Run it with
`TMPDIR=$PWD/../tmp CARGO_TARGET_DIR=$PWD/../target cargo run --release --offline -j 3`.
It reads report.md for the strength table and the eight draw lines.
[Source](/home/ash/.cache/rb138-1213/probe/src/main.rs) SHA-256
`248a3104bd3b876b5b835c200164a5b0fa2aabebeb5b5aef1e82c60d2973897f` ·
[Output](/home/ash/.cache/rb138-1213/run.log) SHA-256
`9ea413d3beacf4a557e0dd2b9d5b3eaf035bd87ea9f23a9021d24eb3dd472dd9`.

Summary. RB115's strength, fork, span, `be700000` and active-ceiling findings are
closed by fixtures or by stated residuals. RB116's figure reproduces. All eight
draw lines regenerate. A guest that snaps reads in (−0.12,−0.001) and
(1.001,1.12), or skips red repair in (0.31,0.74), returns bit-identical results
on all modelled H, fixed and Q inputs. It passes with probability 1. The row
credits that range and states no δ.

Verdict PC035: reject 430c40a64ee2f387
