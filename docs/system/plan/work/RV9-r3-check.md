# RV9 · round 3 held-draw check

**2026-12-13 16:52 UTC · Luna High · bounded paper and reference check.** Checked the installed wording at plugins-home commit `8504b85` (`git show -s`); no app, guest, or codec ran. Coverage v1 is [README.md:39–50](../../../redesign/pair/README.md#coverage-fixture-v1). It uses an in-frame radius-one box, threshold 1, zero outside the image, and absolute per-channel tolerance `1e-5` in the held clauses.

## PR071 seed and wrong-host check

The following one joint draw meets PR071's held plate constraints. For each row, the nine impulse coordinates and levels are shared; rotate only the four border levels as shown. This makes the frames and replacement plate distinct while preserving the pair, cluster, and isolated level-2 impulse. `s_n` is `.337`, `.353`, or `.383` according to `n`.

| Plate | Strength | Border levels at `(0,10),(127,20),(10,0),(20,95)` | Other impulses `(x,y,L)` |
|---|---:|---|---|
| P0 | .337 | 4, 5, 6, 7 | (60,60,10), (61,60,10), (62,60,10), (22,24,2), (25,24,4) |
| P1 | .353 | 5, 6, 7, 4 | same |
| P2 | .383 | 6, 7, 4, 5 | same |
| Q, replacing P1 | .353 | 7, 4, 5, 6 | same |

All plates are 128×96 px, clear RGBA `(0,0,0,0)` except those impulses, plus a black sample `(80,80,alpha=.4)` and opaque grey `(90,80,linear=.5)`. The left-border impulse at `(0,10)` is the isolated level-2 impulse; no impulse is within Chebyshev distance 2. The pair `(22,24)` / `(25,24)` is at distance 3. The three level-10 samples give `h=1.011` at clear `(61,61)` for `.337` (`3×9×.337/9`); the 1 px and 2 px pair constraints also hold. Every border impulse is at least 3 px from its border's corners and has a clear, in-frame neighbor on that border with positive reference red output. Strengths are distinct and on the 0.001 grid; each is at least .002 from a multiple of .005. The isolated halo values `s_n/9` are also at least `1e-5` from multiples of .01.

Probe: dependency-free Rust under `~/.cache/rv9-1213/`, no comments. It directly implements Coverage v1's red-only equation, including transparent-black exterior samples, then compares the full RGBA output plane against three host variants on P0. Command:

```text
cargo run --manifest-path ~/.cache/rv9-1213/Cargo.toml --offline -j 3
```

Output:

```text
seed: W=128 H=96; impulses: (0,10,4) (127,20,5) (10,0,6) (20,95,7) (60,60,10) (61,60,10) (62,60,10) (22,24,2) (25,24,4); black=(80,80,alpha=.4); grey=(90,80,linear=.5); tile=(u=23,v=25,m=23,j=25); strengths=.337,.353,.383
a rounded hundredth: max_abs=0.009000778 at (61,60) channel=0
b zero left/top, repeat right/bottom: max_abs=0.22466667 at (19,95) channel=0
c repeat all edges: max_abs=0.22466667 at (19,95) channel=0
cluster h at clear (61,61)=1.011 (expected >1.001)
```

The three differences exceed `1e-5`. For (a), `.337` becomes `.34`; the 3-impulse neighborhood exposes the difference. For (b), the bottom-border impulse `(20,95,7)` itself contributes excess outside the frame when bottom samples repeat; the maximum shown is at `(19,95)`. For (c), the same bottom-border witness rejects all-edge repeat. Thus PR071 is satisfiable and its border clause forces a nonzero exterior contribution. The latter follows from an impulse on the border row with `L>1`, not merely from a lit neighbor.

## AE029 constraint conflict

The current held clause says “Choose distinct interior tile corners `(m,j)`” and then requires an owner impulse at `(-1,-1)` and a companion at `(2,-1)` around each corner. Under the ordinary plural reading—at least two distinct corners—the `6–9` impulse count cannot satisfy the rest jointly:

- The four specified borders need distinct impulses. The at-least-3-px corner clearance keeps those border impulses away from one another at the frame corners.
- Two distinct tile corners require four further impulses (one owner and one companion each). Their `[−4,3]²` regions are disjoint because odd tile sides are at least 23 px. Owners are fixed at level 2 and each companion is at a different relative position.
- At the maximum allowed strength `.40`, two impulses at the maximum level 10 contribute at most `.40×18/9=.8`, below the required cluster sum of 1. Each corner's clear region permits at most one impulse in any single 3×3 sample box: the owner and companion are three pixels apart. A qualifying cluster therefore needs at least two additional impulses beyond the four border and four corner impulses. The total lower bound is 10.

Thus no AE029 seed exists under that reading; the conflict is `6–9 impulses` versus `four borders + two corner pairs + at least two further cluster impulses`. If “distinct corners” meant exactly one, the text does not say so. A minimal numeric fix that preserves the plural corner requirement is to change AE029's impulse range to **10–12**. Ten is attainable: use corners `(23,25)` and `(46,50)` with owner/companion impulses `(22,24,L=2)/(25,24,L=10)` and `(45,49,L=2)/(48,49,L=10)`; place two further level-10 impulses at `(27,23)` and `(27,24)` to make `h=1.2` at the clear sample `(26,24)` with strength `.40`; put the four border impulses at `(0,10),(127,20),(10,0),(20,95)`. Keep one black and one grey sample elsewhere. This also supplies a distance-1/2 pair and a distance-3 pair. If the intended design is one corner only, the alternative text fix is to say “one interior tile corner” and retain the 6–9 range.

## Wording

“A clear lit neighbour on that border” has a natural operational reading (an input-clear border sample whose reference output is lit), but “clear” alone can mean zero RGB or zero alpha. Replace it in **both rows** with: “an in-frame neighbouring border sample whose input is `(0,0,0,0)` and whose reference red output is greater than zero.” This makes the edge witness reproducible and states why edge-repeat padding fails.

**Verdict:** PR071 holds under its installed count and constraints. AE029 does not hold if “distinct corners” requires two or more; raise its impulse range to 10–12, or explicitly specify one corner. Clarify the neighbor phrase in both rows.
