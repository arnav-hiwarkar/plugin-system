# RB51 · LightCraft LC082 round 1 · independent recomputation

**13 December 2026, 19:30–19:50 UTC. Reviewer RB51 (Claude Opus 5.5, medium).** Row LC082 in
[P14-lightcraft-gates/lightcraft.tsv](P14-lightcraft-gates/lightcraft.tsv). I printed its hash from plugins-home with
`tools/xtask/target/debug/xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates`, which
gave `e7a152ea069ef3cf`. That matches [gates-lightcraft.tsv](P14-lightcraft-gates/gates-lightcraft.tsv).

## 1. Answer

The answer is yes. Admission, the nine grids, both fixed witnesses and the named failures reproduce. My probe replays
three full draws (1401, 1404 and 1408). It also replays all eight seed rows and all seven byte hashes for draw 1401. I
found no passing wrong implementation. Draws 1401 and 1404 are admitted on all nine grids. There is one finding about
units. The row's Y formula disagrees with its own stated unit, and the report's walk figures follow the stated unit,
not the formula (finding F1). Both readings admit the draws I checked, and the driver sets Y, not the candidate. So F1
does not change the verdict. The row should still be reworded in the next round.

## 2. Method and order

I read the row first. I wrote my own notes to `~/.cache/rb51-1213/prereport-notes.md` before opening report.md. I
never opened `~/.cache/p14-1213/`. I checked the geometry seams at the pin with `git --no-lazy-fetch show
97d2fe48064c:<path>` in plugins-lightcraft (read-only, no cargo there):

* `crates/pipeline/src/lib.rs:354` `frame_for` builds the frame from the supplied source size. So the prefilter
  factor is k = n/w.
* `crates/pipeline/src/geometry.rs:323–355` prefilters only when k > 1.25, using Mitchell. L2048 (n 2560, k exactly
  1.25) is therefore not prefiltered, as the row says ("above 1.25").
* `crates/raster/src/lib.rs:257–275` `sample_bilinear` puts pixel centres at +0.5 and clamps taps to the edge.
* `crates/raster/src/resample.rs:13–82,123–166` has Mitchell B = C = 1/3, support 2, normalised f32 weights, and a
  horizontal pass then a vertical pass.

The probe is dependency-free Rust at `~/.cache/rb51-1213/probe/src/main.rs`, SHA-256
`0a0f9bc430f1ba050209f618ddcff0e3bddde1f1c6a14642f5075696a21c3cec`. It has no comments. The modes are:

* `numbers`: the report's printed values.
* `plate`: the R endpoint, signed near-zero pair, binary16 and F0 ≠ F1 admission checks for each file, n, pick and
  strength.
* `fine`: the swap witness.
* `noswap`: the falsification run.
* `faults`: the named faults.
* `admit` and `admit-rowtext`: the full C admission sweep under the two Y readings.
* `hashes`: writes the TIFFs and planes.
* `seeds`: the generator.

Build and run:

```
cd ~/.cache/rb51-1213
TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo build --release -j 3 --offline --manifest-path probe/Cargo.toml
target/release/rb51 numbers 1401
target/release/rb51 plate 1401 1404 1408; target/release/rb51 fine 1401 1404 1408; target/release/rb51 faults 1401 1404 1408
target/release/rb51 admit 1401 1404; target/release/rb51 admit-rowtext 1401 1404
RB51_TURN_AFTER=1 target/release/rb51 admit 1401
target/release/rb51 noswap 1401
target/release/rb51 hashes <dir>; sha256sum <dir>/*
target/release/rb51 seeds
```

The logs in the same folder are `numbers-1401.log`, `pff.log`, `admit-px.log`, `admit-rowtext.log`,
`admit-1401-10d.log`, `admit-1401-turnafter.log`, `noswap.log`, `hashes.log` and `seeds.log`. Every mode exited 0
except `noswap`, which exited 1 as intended. The admission sweep took 94 s for two draws.

## 3. Recomputed figures (measured)

**Fixed cases (by hand and in the probe).** Case A is (1 − 0.5, 0.9375 − 0.5, 0.875 − 0.5) × 0.75 =
(0.375, 0.328125, 0.28125). Case B is (0.3125, 0.375, 0.4375) × 0.875 = (0.2734375, 0.328125, 0.3828125). Both match
the row.

**Generator.** I implemented the report's description: a SplitMix step of `9e3779b97f4a7c15`, then H's mix, then
mod 7 and mod 2 per numerator, mod 6 for d, and Fisher–Yates from 5 down to 1, redrawing until S or E is last. It
reproduces all eight rows of the report's draw table exactly: salts, numerators, d and every rejected and admitted
permutation (`seeds.log`).

**Bytes for draw 1401.** All seven SHA-256 values in the report match. Each TIFF is 14,155,946 bytes:

| File | SHA-256 |
|---|---|
| F0 | `deaf00cf…899bc3` |
| F1 | `278765bc…2f870` |
| swap | `8e0ea684…596ced` |
| left pick | `4b8312b0…155084` |
| right pick | `77b50bf5…892043` |
| P0 | `ced8726c…625f59` |
| R0 | `22e8e371…dfc6d` |

I built the TIFFs independently from the row's directory text: 12 entries, BitsPerSample at 158, SampleFormat at 164
and the strip at 170.

**Printed values for draw 1401.** These match the report bit for bit:

* Z = (0.780853271484375, 0.7689361572265625, 0.751190185546875).
* Pick map: master (771,9) at n 512 and (768,6) at n 2560 and n 3072. The copy adds 1536 to x.
* P0(0,0) = (0.3358963, 0.20026106, 0.4441136) and R0(0,0) = (0.49608544, 0.5507175, 0.32187212).
* Endpoints: (1.30725, 1.2605624, 1.2138749) and (−0.56025, −0.60693747, −0.653625).
* Near-zero value: 1.1398315e-5.
* Swapped reds: **0.653625 and 0.18675**.
* Border-rewrite R(0,0) red: 0.33238283.
* L2048 F0 and F1: 0.53061783 and 0.35744584.
* PNG baseline, −1 EV and 180°: 0.5231422, 0.2615711 and 0.53938365.
* G128 copy: 0.37409383.
* Fault indices: 597504 (the swap), 1525 (the clamps) and 553248 (the flush).

One value differs. The G128 master value is 0.5141563 in my probe (f32 `0x3f039fbf`) against the report's 0.51415634
(`0x3f039fc0`). That is 1 ulp, from the order of f32 summation in the Mitchell prefilter. It is far inside the
0.00001 tolerance and is not a finding.

**Plate admission for 1401, 1404 and 1408.** Every check passes in both files, at every n ∈ {512, 2560, 3072}, for
both picks and all three strengths:

* The −0.75 block gives R > 1.00002 and the 1.75 block gives R < −0.00002.
* The matched pair gives magnitudes strictly between 0.00001 and 0.00002 with the right signs.
* For each channel, the middle row has a pixel where each of the three binary16 roundings moves R by more than 0.00002.
* F0 and F1 give distinct P.

**C admission for 1401 and 1404.** I ran the sweep on all nine grids. Each grid has 453 comparisons:

* 192 binary edges.
* 128 third-value contrasts.
* 6 starts × 3 units × 6 moves for Y, checked on every row.
* 6 O changes, checked on every row and column.
* The walk with its Undo and fork.
* The border control with each item active.

There were zero misses. In the border control the inactive record was bit-identical and the active record changed at
(0,0). Minimum separations for 1401 under the report's reading of Y:

| G128 | G256 | G384 | G512/L512 | L2048–PNG |
|---:|---:|---:|---:|---:|
| 0.0013559461 | 0.0052184463 | 0.0114461407 | 0.0296476 | 0.0624375 |

The report's figures are 0.00135594, 0.00521846 and 0.01144622 for the first three grids. For the rest it gives early
stops near 0.015, which are lower bounds as it says. When I turn the plane after filtering, as the report's probe does,
I get 0.0013559461, 0.0052184537 and 0.0114462376. The leftover differences are at most 1e-8, which is summation order.
All of these are 50 to 3000 times the 0.00002 margin.

## 4. Fixed witnesses and the hard counterexample

**Two-pixel swap.** The swap changes full indices 597504 and 597505 only. It leaves P512 and P2560 byte-identical:

* n 512 samples columns 6i + 3, which never hit 1536 or 1537.
* n 2560 samples both columns, but in rows 193 and 195, never row 194.

All 2×2 sums aligned on even coordinates are unchanged, because (1536..1537, 194..195) is one box. On L3072 and PNG the
crop top is 96 px and n/w = 1. Output (x, y) reads the source centre (x + 0.5, 96 + y + 0.5) with zero bilinear
weight, so C is an exact copy of R there:

* At 0° the pair lands on **(1536,98) and (1537,98)**.
* At 180° it lands on (1534,93) and (1535,93).

These are two distinct samples, and exactly two C pixels change. Each channel moves by 0.4669 (A base, master) and
0.4669 (B base, copy) for draw 1401, which is far above 0.00002.

The hard counterexample asks whether the swap collapses on the smallest grid. On G128, and on every n 512 or n 2560
sink, the swap never reaches P, so nothing downstream can change. That is by design. The row claims the fine witness
only on L3072 and PNG, where the correct reduced input is also unchanged. So a reduced-plane verifier is not wrong on
those smaller sinks. On the two sinks the row does claim, the pair does not collapse. A half-resolution 2×2 box proxy
upscaled to 3072 shows no change at either output sample, so the witness rejects it.

**Border rewrite outside the crop.** Rows 6 and 9 are outside crop rows 96–288 and outside the filter support of every
grid. On all nine grids the active record's C changes, including at (0,0). The inactive record's C is bit-identical.

**Falsifiable test.** `rb51 fine` exits 0 on the row as written. `rb51 noswap` exits 1 because nothing changes at
(1536,98) and (1537,98). With the reserved pair left unswapped, the half-resolution proxy can no longer be told apart
by this witness.

## 5. Named failures

Each fault below is rejected on draws 1401, 1404 and 1408 (`pff.log`):

* bypass (first R index 0).
* clamp to [0,1], floor at 0 and ceiling at 1 (index 1525). A floor at 0 alone leaves C unchanged, because C floors
  anyway, so only the row's R-plane comparison catches it.
* flush below 0.00002 (index 553248).
* binary16 P.
* rounding strength to the 0.005 or 0.01 grid.
* fixed pick A after the border rewrite.
* stale F, a key without V, a pick taken in crop space, and a pick taken after the turn, each on all nine grids.
* PNG served from a 2560, 2048 or 1536 proxy.

The reference passes every check. The report's Y-dependent faults (`stale-edge`, `undo`) I checked only through their
printed values (F1).

## 6. Findings

**F1 · Y units disagree inside the row (MX1 class 18). Non-blocking for this hash, but fix the wording.** Walk says Y
moves to "1/4+d/w, d drawn from ±1,±2,±3 output px". The isolated probes divide output pixels by "w/16". The output is
w/16 rows tall and covers half the normalised height. So one output row is 8/w of normalised height. Read literally,
d/w is d/8 of an output row, and dividing by w/16 gives 2 output rows per unit.

The report's figures follow the prose ("moves down one output pixel"), not the formula:

| Reading | Abandoned and fork red at (0,0) on L2560, L3072, PNG |
|---|---|
| 8d/w | 0.2590436 and 1.0361744, which is what the report prints |
| d/w, as the row states | 0.19995393 and 0.7998157 |

Both readings admit 1401 and 1404 with zero misses (`admit-rowtext.log`; minimum 0.0013559 on G128). Under the
literal reading, G128, G256, G384 and L2048 never see an odd whole-row move. I could not build a natural wrong
implementation that exploits this. The driver chooses the crop, not the candidate, so a correct candidate cannot fail
either. The fix is to say "top 1/4 + 8d/w" and divide output pixels by "w/8", or to define Y in output rows directly.
The report's admission count covers the 8/w reading only.

**F2 · Note: a base taken from the full original cannot be told apart from one taken from P.** The stripes are
uniform, and the border control writes both chosen full coordinates, (a,6) and (a+3,9). So a host that samples the
film base from the full-resolution original at every level gives the same numbers on every plate and control. This
is closed only by the credited route: the guest gets only P and the point parameter, and has no file access. The
runner must confirm this through `obs.handoff@1` (actual parameter and input buffer) and `obs.route_trace@1`. The row
is honest that this stays uncredited until the runner's capture exists.

**F3 · Note: float order.** A 1-ulp G128 value and differences of at most 1e-8 in the minimum separations come from
summation order. The row's 0.00001 tolerance covers them. This is not a defect.

## 7. Not verified

I did not run anything for the following:

* The actual LightCraft adapter, Wasm guest, caches, disk JPEG round trip, native transfer D, PNG writer and packets,
  Add and query, refusal guards, and Undo, Redo and reopen.
* The real geometry code. My geometry is an independent model of the cited lines, not the pinned code.
* Admission on draws 1402, 1403 and 1405–1407 (I took their table rows from `seeds.log` only), and the C sweep on 1408.

No web research. I wrote only this file and scratch under `~/.cache/rb51-1213/`.

Verdict LC082: accept e7a152ea069ef3cf
