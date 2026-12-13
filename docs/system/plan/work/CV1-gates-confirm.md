# CV1 · Complete joint draws for PR071 and AE029

**2026-12-13 · confirmation review 1 of 2.** Paper/reference arithmetic only. No app, guest, render route, or codec ran. The installed rows are FilmCraft PR071 (`filmcraft.tsv:71`, hash `662b1913ffc0f1da`) and EffectCraft AE029 (`effectcraft.tsv:30`, hash `6b36db4aa635abf7`). I obtained both hashes with the requested `xtask joins docs --hash <study> <row>` commands. X66 is the status rule in `docs/system/plan/joins/README.md:41`; Coverage v1 is `docs/redesign/pair/README.md:39–50`.

The probe implements the red-only Coverage v1 equation with zero padding and clamped alpha. It asserts the drawn ranges, geometry, plate differences, border witnesses, strength grids and corner ownership, then checks the named numeric points. It is a feasibility and oracle check; it cannot prove host behavior or receipts.

## PR071 draw

All plates are 128×96 px RGBA32F. Every unspecified sample is transparent black `(0,0,0,0)`. Each listed impulse is `(L,0,0,1)`. Each plate also has black `(80,80)` with alpha `0.40` and opaque neutral grey `(90,80)` with linear RGB `0.50`.

| Plate | Strength | Impulses `(x,y,L)` |
|---|---:|---|
| P0 | 0.337 | `(0,10,4) (127,20,5) (10,0,6) (20,95,7) (60,60,10) (61,60,10) (62,60,10) (22,24,2) (25,24,4)` |
| P1 | 0.353 | `(0,10,5) (127,20,6) (10,0,7) (20,95,4) (60,60,10) (61,60,10) (62,60,10) (22,24,2) (25,24,4)` |
| P2 | 0.383 | `(0,10,6) (127,20,7) (10,0,4) (20,95,5) (60,60,10) (61,60,10) (62,60,10) (22,24,2) (25,24,4)` |
| Q, replacing P1 at `n=1` | 0.353 | `(0,10,7) (127,20,4) (10,0,5) (20,95,6) (60,60,10) (61,60,10) (62,60,10) (22,24,2) (25,24,4)` |

The remaining fixed choices are Motion `T=(3,-2) px`; mask `x<64 px`, opacity `0.50`; upper-track opaque sentinel `(41,60,10)`; swap frame `n=1`. Q matches P1 except the four border levels. P0, P1, P2 and Q are pairwise different. Both translation components are nonzero and within `[-8,8]`; the mask edge and opacity meet their allowed ranges. The level-2 impulse `(22,24)` has no other impulse within Chebyshev distance 2; `(22,24)` and `(25,24)` are 3 px apart. The cluster at `(60..62,60)` supplies `h=1.059` at clear `(61,61)` for `s=0.353`, above `1.001`. The four border impulses have clear, lit in-frame border neighbors and are at least 3 px from their border corners.

At the held strength `0.353`, Coverage v1 gives red `1.059` at the cluster point and red `4.117667` at `(25,24)`. Rounding the strength to `0.34` changes the cluster value by `0.009`; rounding to the `0.005` grid also changes it by more than the `1e-5` tolerance. At `(19,95)`, repeating the bottom edge instead of transparent-black padding changes red by `0.224667`. Motion maps `(25,24)` to `(28,22)`, inside the mask, where the half-opacity adjustment result is red `4.058833`. The sentinel at `(41,60)` is a separate opaque upper-track sample, so the adjustment cannot alter its visible result.

## AE029 draw

All plates are the same 128×96 px RGBA32F grid and clear-pixel convention. Each has black `(80,80)` at alpha `0.40` and opaque neutral grey `(90,80)` at linear RGB `0.50`. Common to each plate are cluster impulses `(60,60,10) (61,60,10) (62,60,10)` and additional impulses `(40,40,2) (41,40,3) (44,40,4)`. Each also has the four border impulses shown below. Owners add exactly the two corner impulses in the ownership column; the other plate has transparent black throughout that corner's `[-4,3]²` region.

| Plate | Strength | Border impulses `(x,y,L)` | Owned corner and impulses | Count |
|---|---:|---|---|---:|
| P0 | 0.337 | `(0,10,4) (127,20,5) (10,0,6) (20,95,7)` | none | 10 |
| P1 | 0.353 | `(0,10,5) (127,20,6) (10,0,7) (20,95,4)` | `(25,27)`: `(24,26,2)`, `(27,26,10)` | 12 |
| P2 | 0.383 | `(0,10,6) (127,20,7) (10,0,4) (20,95,5)` | none | 10 |
| Q, replacing P1 at `n=1` | 0.353 | `(0,10,7) (127,20,4) (10,0,5) (20,95,6)` | `(50,54)`: `(49,53,2)`, `(52,53,10)` | 12 |
| P′, same source frame as Q | 0.353 | `(0,10,8) (127,20,9) (10,0,4) (20,95,5)` | `(75,81)`: `(74,80,2)`, `(77,80,10)` | 12 |

Fixed choices: `n=1`; tile sides `u=25 px`, `v=27 px`; distinct corners `(25,27)`, `(50,54)`, `(75,81)`, each a positive tile-grid multiple. Q and P′ use `s_n=0.353`. The Q mask has edge `x<m` for `m=50`; opacity `w=0.70`; `dy=+1 px` and the separate translation is `(-1,+1) px`. Each strength is distinct on the 0.001 grid in `[0.33,0.40]` and at least `0.002` from every 0.005 multiple. All impulse levels are on the 0.5 grid in `[2,10]`. Every plate has 10–12 impulses, a Chebyshev pair at distance 1 or 2, a pair at distance 3, the clear-border witnesses, and the `h=1.059` saturation cluster. The three owned corner neighborhoods are in bounds and otherwise clear on every plate. Thus the count conflict in RV9's earlier 6–9-impulse analysis does not apply to this installed 10–12 range.

At Q's corner `(50,54)`, P1 is clear and gives red/alpha `0`; Q gives `0.039222/0.039222` (`s_n/9`). Translating by `(-1,+1)` keeps that point in frame and retains the value. Masking before threshold gives `0.013074` at the corner with 2 px horizontal feather, `0.039222` after restoring feather 0, `0.015689` at opacity `w=0.70` (the required `(2w−1)s_n/9`), and zero after moving the edge to `x<m−1`. P′ independently gives `0.039222/0.039222` at its own corner `(75,81)`.

For tiled seam checks, the owned pair is rotated about `(-0.5,-0.5)` through all four quarter turns. The one-placement probe at the corresponding rotated `(0,-1)` is `0.039222` red and alpha. In the two-placement variant, the companion is changed to level 2 at `(-2,-1)`; applying strengths `a=0.353` then `b=0.383` gives `a/9 + b(1+2a/9)/9 = 0.085116` at each rotated probe. The source-frame shift has source/layer tick `10,160,640,000` at `n=1` and comp tick `20,321,280,000` at comp frame 2, distinguishing source time from comp time. P0/P1/P2 and Q/P′ are distinct, so a frame or source substitution changes the held plane.

## Probe

The dependency-free Rust probe is at `~/.cache/cv1-1213/src/main.rs`. It asserts each plate's impulse count and levels, all four border locations and neighbor witnesses, pair distances, black/grey inputs, cluster saturation, all strength rules, tile dimensions and corner alignment, corner ownership and clear regions, mask, opacity, translations, swap indices and the named Coverage v1 probes. It also applies Coverage v1 to actual one- and two-placement seam planes for all four rotations.

Command:

```text
cargo run --manifest-path ~/.cache/cv1-1213/Cargo.toml --offline -j 3
```

Output:

```text
PR071 draw: W=128 H=96; strengths=0.337,0.353,0.383; T=(3,-2) px; mask x<64 px opacity=0.50; sentinel=(41,60,10); n=1
  P0 impulses=9 border L=(0,10):4 (127,20):5 (10,0):6 (20,95):7; cluster h@61,61=1.059000; target red@25,24=4.117667
  P1 impulses=9 border L=(0,10):5 (127,20):6 (10,0):7 (20,95):4; cluster h@61,61=1.059000; target red@25,24=4.117667
  P2 impulses=9 border L=(0,10):6 (127,20):7 (10,0):4 (20,95):5; cluster h@61,61=1.059000; target red@25,24=4.117667
  Q impulses=9 border L=(0,10):7 (127,20):4 (10,0):5 (20,95):6; cluster h@61,61=1.059000; target red@25,24=4.117667
  rounded-strength max witness delta=0.009000; transparent-border repeat witness delta=0.224667; adjustment mix at transformed (28,22)=4.058833; sentinel holds at (41,60)
AE029 draw: W=128 H=96; strengths=0.337,0.353,0.383; n=1; tiles=25x27 px; corners=(25,27),(50,54); owner/companion offsets=(-1,-1):2 and (2,-1):10; Q/P' at s_n=0.353; mask x<50 px; opacity w=0.70; translation=(-1,1) px
  P0 impulses=10 border L=(0,10):4 (127,20):5 (10,0):6 (20,95):7; cluster h@61,61=1.059000; Q-corner red/alpha=0.000000/0.000000
  P1 impulses=12 border L=(0,10):5 (127,20):6 (10,0):7 (20,95):4; cluster h@61,61=1.059000; Q-corner red/alpha=0.000000/0.000000
  P2 impulses=10 border L=(0,10):6 (127,20):7 (10,0):4 (20,95):5; cluster h@61,61=1.059000; Q-corner red/alpha=0.000000/0.000000
  Q impulses=12 border L=(0,10):7 (127,20):4 (10,0):5 (20,95):6; cluster h@61,61=1.059000; Q-corner red/alpha=0.039222/0.039222
  P' impulses=12 border L=(0,10):8 (127,20):9 (10,0):4 (20,95):5; cluster h@61,61=1.059000; Q-corner red/alpha=0.000000/0.000000
  P-prime owned corner (75,81) red/alpha=0.039222/0.039222
  Q corner sequence: P red=0.000000; Q=0.039222; translated crop=0.039222; feather=0.013074; restored=0.039222; opacity=0.015689; moved edge clears=0
  tile seam one-pass red/alpha at four rotated (0,-1) probes=0.039222/0.039222; two-pass red=0.085116; source frame n tick=10160640000; comp frame n+1 tick=20321280000
all fixed-draw and Coverage v1 assertions passed; host/app/guest/codec behavior unverified
```

## Decision

Both installed held clauses admit complete joint draws. The draws make their stated strength-rounding, edge-padding, saturation, source-swap, mask/opacity, motion/translation, alpha-clamp, tile-seam, feather, and source-versus-comp-time discriminators observable in the reference planes. This is a paper confirmation of the draw and oracle only. Host dispatch, receipts, export/decode behavior, and app-level behavior remain unverified.

Verdict PR071: accept 662b1913ffc0f1da
Verdict AE029: accept 6b36db4aa635abf7
