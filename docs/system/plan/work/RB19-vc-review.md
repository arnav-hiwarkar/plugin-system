# RB19 · Blind review of VC010 (VectorCraft live offset, VG3/VC-R1)

Reviewer RB19, 2026-12-13, 17:43–17:55 UTC. Row read from `docs/system/plan/work/P10-vectorcraft-gates/vectorcraft.tsv`.
`tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates`
printed `72f271a0eabf618f` (measured). The writer's report.md was read only after the findings below were set.

**Answer.** Yes. Three wrong implementations pass every case, held clause and null of the row as written:

1. **Offset each subpath alone, then union** (attack 2). It passes, because the seed and every held draw keep
   subpaths at least 2d+2 apart with no nesting. On those inputs the wrong result equals the right one exactly.
2. **A needle cubic between boundary samples** (attack 1). It passes, because the oracle's sampling rule stops on
   chord length, and chord length does not bound a cubic.
3. **A result cache keyed only on the placement and its parameters** (attack 4 and X67). It passes, because the row
   never edits any input except the offset after a warm hit.

Mitre joins (attack 3) fail the row. The seed is feasible: 1,937 of 2,000 seeded draws met every constraint
(measured). Each failure has a minimal text fix below.

## Sources and pins

- plugins-vectorcraft@98524ed58d7e (seams pin), read with `git --no-lazy-fetch show`:
  - `crates/plugins/src/effect.rs:15-17` says results are "cached by plug-in installation, parameters, input
    geometry and paints". `Key` is at lines 126-133 and holds `serial, params, paints, bounds, rule, path`, hashed
    at 145-163 (source).
  - `crates/effects/src/geometry.rs:448-453`: native effects' `Steps` reuse a result when `bounds`, `limit` and
    `input` match. Line 576 returns `path.clone()` on plug-in failure (source).
  - `crates/doc/src/node.rs:63-85`: `Node` has no transform matrix, only `bbox_angle`. A transform rewrites the
    anchors (source).
  - `crates/effects/src/params.rs:344-347`: `scale_effect` (Scale Strokes & Effects) returns early for an id that is
    not in `catalog_index`. `catalog.rs:930-938` says that index holds built-ins only ("no plug-in effects").
    So at this pin, a scale with Scale Strokes & Effects on does not scale a plug-in effect's distances (source).
- craft-libs@6eb5aad6c738 `crates/pathops/src/offset.rs:195-226`, read from `../main/craft-libs`. Native offset
  builds one nonzero arrangement of all parts, strokes open subpaths with butt caps, and keeps the input on error
  (source). This agrees with the row.
- Reference model: SVG 2 painting §13.4.1, §13.4.2 and §13.5.4, as the row cites them. I did not re-read the page.
  The model's logic is checked below only as the row states it (paper).
- Probe: `~/.cache/rb19-1213/probe` is dependency-free Rust with no comments, built with
  `cargo build --release -j 3 --offline` and TMPDIR under `~/.cache/rb19-1213/tmp`. Source SHA-256 is
  `cf5f6dbbb7b15b20b885eb2e267ee071104b4690b0eb99aa360ce8a3f6b7b820`. Output is in
  `~/.cache/rb19-1213/probe-run.txt`. The F0 cubics are flattened at 20,000 steps per cubic (400 for the grid
  sweeps). D follows the row: 0 inside the fill (open subpaths closed by their chord), otherwise the distance to
  the drawn segments.

## F0 re-measured (agrees with the row)

All values are at d = 3.7 (measured).

| Witness | Nonzero D | Even-odd D | Row expects |
|---|---|---|---|
| Star centre (60,60) | 0 | 10.81559 (= 35·cos 72°) | filled / not filled |
| (43.6,150), (43.8,150) | 3.6, 3.8 | 3.6, 3.8 | in, out |
| (173.6,150), (173.8,150) | 3.6, 3.8 | 3.6, 3.8 | in, out |
| Beak (150,88.33) | 3.33 | 3.33 | in |
| S2 witness (149.92,49.3) | 0 | 0 | in; 16.2955 pt from S2 closed by its chord |

The cusp is at (150,85), where |B′(1/2)| = 0 and B″(1/2) = (0,−360). The beak is (150, 85 + 0.9·3.7). These agree
with the writer's numbers.

## Attacks

| # | Wrong implementation | Result under the row | Deciding clause |
|---|---|---|---|
| 1 | Boundary correct at every sample, wrong between samples | **Passes** (needle) | oracle part 1: "every sample at parameter steps whose chord is at most 0.05 pt" |
| 2 | Offset each subpath alone, union the results | **Passes** | held draw: "distinct subpaths at least 2d+2 apart"; F0 has no nested subpaths |
| 3 | Mitre joins at convex corners | Fails (caught) | oracle part 1: anchors and samples with \|D−d\| ≤ eps |
| 4 | Save and reopen identity from a stored rendition that is never re-evaluated | **Passes** | case 3 and held "saves, reopens and exports as in case 3": no input edit after a warm hit |
| 5 | Ignores Scale Strokes & Effects for the guest's distance | Passes (semantics unstated) | held: object C is only a reflection, which is an isometry |

### 1 · Sampling density and a Hausdorff bound

**Wrong implementation.** At one point of the true boundary, insert one cubic whose end anchors lie on ∂R_d
0.04 pt apart. Its handles are 100 pt long and point in opposite directions: P1 = P0 + (100,0) and
P2 = P3 − (100,0). Then B(1/2) = (P0+P3)/2. The curve swings out to x = 202.57 and in to x = 144.83, which makes a
lobe 28.9 pt outside R_d and a slit 28.9 pt into it. Its y-range is 0.04 pt wide.

The probe places it on the right side of S4's offset. The verifier grid's origin is (22.013, 20.3): the bounds of
G grown by d+1. The needle sits at y ∈ [149.90, 149.94], between the grid rows 149.80 and 150.05 (measured):

- Both anchors have D − d below 1.3e-14.
- Uniform steps n = 1 give one chord of 0.0400. Steps n = 2 give chords of 0.0200 and 0.0200, with
  D − d = −8.3e-6 at the midpoint. So a step rule that stops at the first n whose chords are all ≤ 0.05 checks
  only these points, and they pass.
- Along the curve D runs from 0 to 32.567, so it is badly wrong.
- Of the 1,912 grid points around it, 0 fall inside its lobes. The membership grid passes.
- The named witnesses are elsewhere, so they pass.

The writer's note "the boundary check covers spurious output edges" does not hold for this stopping rule. A grid
origin the host cannot predict cuts the escape only to about 84% per needle (0.04/0.25 = 16% chance of a row
inside), so randomising the origin is no fix (paper).

Whether a real offsetter emits this is a hypothesis. Control-point offsetting of a near-zero-length piece next to
the S2 cusp, where the normals flip, produces handles of this kind. Either way it is a passing wrong output: the
object's bounds grow by about 29 pt and a hairline paints.

**Geometric argument for the fix.** Subdivide each returned segment with de Casteljau until every piece's control
polygon is at most 0.05 pt long, and sample the piece ends. By the convex-hull property every point of ∂O is then
within 0.05 pt of a sample. D is 1-Lipschitz, so |D − d| ≤ eps + 0.05 = δ (0.051 pt) on all of ∂O. Then:

- **Inside.** Each component of {D < d − δ} is a union of open disks of radius d − δ ≥ 2.9 pt, so it holds
  grid points. ∂O does not meet it, so it lies wholly in O or wholly outside, and the grid forces it in.
- **Outside, unbounded.** The unbounded component of {D > d + δ} holds the 1 pt margin of grid points, so it lies
  wholly outside O.
- **Outside, bounded.** The bounded components of {D > d + δ} are R_d's holes. Each holds a disk of radius about
  1 − δ ≥ 0.9 pt, so each holds grid points. In the draws, the one hole is the even-odd star centre, at least d+1
  from G by constraint. The S5 ring hole proposed in fix B is the second.

So O and R_d differ only inside {|D − d| ≤ 0.051 pt}, with no dependence on how the host spaces its anchors.
Polylines are their own control polygons, so a flattening host pays nothing extra. Without the hull rule there is
no such bound.

**Fix A** (oracle part 1). Replace "every sample at parameter steps whose chord is at most 0.05 pt" with:

> every end of the pieces made by de Casteljau subdivision of each returned segment until each piece's control
> polygon is at most 0.05 pt long

### 2 · Per-subpath offset, then union

On F0 the probe compares whole-path D with the minimum over subpaths of each subpath's own D, under its own fill
rule. Over 100,734 grid points at 0.5 pt they disagree on 0 points under nonzero and 0 under even-odd, and
max |ΔD| = 0 (measured).

The pentagram is one subpath, so even-odd's star hole survives per-subpath offsetting. In the held ranges no
subpath can contain another: the star's x and y stay ≤ 120 while S4's stay ≥ 115, and z is far from both. All
pairs are 2d+2 apart. So for every draw the whole fill equals the union of the per-subpath fills, and the wrong
guest is exactly right on every input the row can produce (paper, from the ranges).

On a ring or donut it is wrong. Add S5, a circle of radius 10 concentric with S4 and drawn opposite to it. The
whole and union results then disagree on 501 grid points under each rule. At S4's centre, D = 10.000 but
D_union = 0. With S5 drawn in the same direction, only even-odd tells them apart (measured).

**Fix B** (F0 and the held geometry). Add S5:

> S5 a closed four-cubic circle concentric with S4, radius r5 (F0: 10; held: on a 0.01 grid in [d+2, r4−2]), drawn
> opposite to S4

Make these edits alongside it:

- Exempt the S4–S5 pair from the 2d+2 rule.
- Change the witness "S4 centre" to two witnesses: S4's centre, not filled under either rule (D = r5), and the
  ring point S4 centre + ((r4+r5)/2, 0), filled.
- Add to the null: "one offsetting each subpath alone and taking the union fills S4's centre".

### 3 · Mitre joins

These are caught. The probe measures how far the mitre point lies beyond d:

| d | Star tip (36°) | Corner (120,25) |
|---|---|---|
| 3 | 6.708 pt | 0.806 pt |
| 3.7 | 8.273 pt | 0.994 pt |
| 6 | 13.416 pt | 1.612 pt |

Any convex corner that turns more than 2.96° puts the mitre point more than eps beyond d at d = 3. Bevels fail
from the inside, with D < d − eps on the bevel. The anchor and sample clause decides it, and fix A keeps that
true between samples. S4 is smooth, so only S1 and S2 corners discriminate, and the draws always have them.

### 4 · Save and reopen identity from a stored rendition

The row asks V1 = V3 = V4 and X1 = X2 (case 3), and repeats that for the held file. Now take a host that binds the
rendition (V15) to the placement and its parameters, and serves it on every draw, save and export until a
parameter changes. It produces those equalities, because nothing else changes:

- The only warm edit in the whole row is A's offset, d → d′ and undo, made before the first save.
- No case edits the path, a sibling subpath, the fill rule, the stroke or a transform after the effect is applied.
- B is even-odd before the row is added, and C is built reflected.

So the host passes every case. After reopening it would keep drawing, saving and exporting the old geometry under
an anchor drag, a fill-rule toggle or a deleted subpath. With the package removed (case 4), serving the rendition
is right. With the package present, a rendition must be bound to the input bytes it was made from.

### 5 · Transform class

VectorCraft has no object matrix: transforms rewrite anchors (node.rs:63-85), so the cache key sees them as path
changes. But Scale Strokes & Effects scales only built-in effects' distances (params.rs:344-347,
catalog.rs:930-938). A guest offset of d on an object scaled 200% stays d, while the native Offset Path becomes 2d.

The row's only transform is the reflection of C. That is an isometry, so it cannot tell either behaviour apart,
and the row never says which is right. A host either way passes. This is a semantic gap rather than a proven
wrong host, so the lead or the owner should choose. RULES 2 ("better than what it replaces") argues for scaling.

## X67 applies

The host caches and reuses results:

- **In memory:** plug-in results are keyed by installation, params, paints, bounds, rule and path
  (effect.rs:15-17, 126-163, source).
- **In the file:** V15 renditions, which case 4 serves with no plug-in. These are proposed and do not exist at the
  pin (apps/vectorcraft.md:425,583, paper).

The current in-memory key does cover every input class. But the gate exists to bind the kit adapter and the V15
rendition, not today's code, and attack 4 shows the row cannot tell a full key from a key of placement plus
params.

Input classes the row never edits after a warm hit:

- the fill rule;
- the path, including one anchor of one subpath;
- a sibling subpath (deleted or added);
- the stroke (none exists; R says adding one must not change the output, while the cache key includes paints);
- a transform, as anchor rewrite and Scale Strokes & Effects;
- the reference bounds, which change with the path.

**Fix C** (append to held):

> The host caches plug-in results and reuses the saved rendition, so after V1 is reopened and one warm draw is
> primed and receipted, the run applies in seeded order one kept edit at a time:
>
> - A's offset to a fresh d″;
> - A's fill rule toggled;
> - one anchor of a seeded subpath moved by a drawn vector 0.5–2 pt long;
> - one seeded subpath other than S1 deleted;
> - a stroke of a drawn width added;
> - a uniform scale by s, drawn in [0.5,2] off the 0.01 and 0.005 grids, about a drawn origin, once with Scale
>   Strokes & Effects on (offset stored as s·d) and once off (offset d).
>
> After each step, the drawn segments, a fresh save's rendition and a fresh decoded SVG export pass the oracle on
> the current input. Refusing a valid edit fails the step. Every reuse binds the SHA-256 of the current input
> bytes.

The scale expectation is the part the lead must decide (attack 5).

## Seed feasibility

The probe draws 2,000 held geometries with an LCG seeded 0x1213, the same ranges as the row, and d on the 0.0001
grid with d mod 0.005 ∈ [0.002, 0.003]. It applies every discard rule: the star centre, the S2 fill point, the beak
point outside the fill with every non-cusp perpendicular foot and every anchor farther than d+0.01, z outside the
fill, the 2d+2 separation, and C clear of A (max x + d < 250). Results (measured):

- 1,937 of 2,000 draws are kept. All 63 discards fail the separation rule.
- The first kept draw:

  | Item | Value |
  |---|---|
  | d, d′ | 3.9871, 3.4626 |
  | S1 | centre (65.385,60.199), circumradius 32.04, rotation −71.062° |
  | S2 | P0 (116.615,30.793), P1 (171.042,90.000), P2 (118.416,86.682) |
  | z | (35.398,153.416) |
  | S4 | centre (147.332,156.177), radius 17.765, counter-clockwise |

- The start anchor and subpath order do not change D, so the probe does not draw them.

**Nit (fix D).** The constraints are checked only at d. In 15 of the 1,937 kept draws they fail at d′ (all
separation), where d′ > d. The oracle stays valid, because it compares against R, but the discriminators weaken
at d′. Add "and the drawn geometry also meets every discard condition at d′".

## Not attacked successfully, noted

- **Wrong fill rule.** Caught by the star centre.
- **"Positive winding" rule.** Caught by C. The reflection flips orientation, so C's star centre has winding −2.
- **d rounded to 0.005 or 0.01.** Caught: the boundary moves at least 0.002 pt.
- **d rounded to 0.001 or finer.** Passes, but it is within eps and not a visible defect.
- **Dropped zero-length subpath, open subpath stroked but not filled, or no cusp cap.** Each is caught by its
  witness.

## Unverified

- No host, guest, save, SVG decoder or app ran.
- The SVG 2 page was not re-read by me.
- That a real offsetter emits needle cubics is a hypothesis.
- The Scale Strokes & Effects expectation is a design choice, not a defect I can prove.
- C as a separate object was not run. Reflection is an isometry, so R commutes with it (paper).

## Summary

- **Written:** this file only. Scratch is in `~/.cache/rb19-1213/` (probe, probe-run.txt).
- **Attacks:** 5 tried. 3 pass the row as written (1, 2, 4), 1 is a semantic gap (5), and 1 is caught (3).
- **Fixes:** A (hull sampling), B (nested S5 ring), C (X67 edit walk) and nit D (constraints at d′).
- **Seed:** feasible, 1,937 of 2,000 draws kept.

Verdict VC010: reject 72f271a0eabf618f
