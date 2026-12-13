# RB100 · VC010 round 6 recomputation review

Reviewer RB100 (bounded recomputation). Started 20:39 UTC, finished 20:49 UTC, 13 December 2026 (`date -u`).

Subject: the proposed VC010 row in `docs/system/plan/work/P10-vectorcraft-gates/vectorcraft.tsv` line 11, and `report.md` "Round 6". I printed the hash from plugins-home with `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates`. It gave `9ccf3f3ff1240cc2`, which matches the brief.

## Result in one paragraph

Every row figure I checked reproduces bit for bit (measured). That covers the 480 fixed anchor steps, the V6 witnesses, the writer tie plate, the three reader files and the falsifiable test. One report figure does not reproduce. The generator in report.md "Held draws", as written, regenerates seven of the eight recorded draws exactly. For draw 4 (attempt 4) it gives scale-origin x = 41.91 pt, but the recorded value is 63.89 pt. The cause is floating-point rounding at a bound that lies exactly on the 0.01 pt grid, and step 10 does not specify how that rounding happens. The report tells a runner that regenerates from the seed to "use step 10 as written here". A runner that follows that instruction gets a different draw 4, and nobody has checked that draw against the walk admission. Under my brief's rule this is a concrete mismatch: a draw that cannot be regenerated from the report alone. The row itself is not wrong. The fix is a short edit to report.md.

## Probe

I wrote a dependency-free Rust probe under `~/.cache/rb100-1213/probe` with no code comments. I wrote it from the row text, report.md and the pinned formatter source (`git --no-lazy-fetch show 98524ed58d7e:crates/svg/src/lib.rs`, lines 681–744). I read nothing under `~/.cache/p10f-1213/` until the probe had finished. Afterwards I opened only the writer's `schedule.tsv`, to compare (see below).

```text
cd ~/.cache/rb100-1213/probe
TMPDIR=~/.cache/rb100-1213/tmp CARGO_TARGET_DIR=~/.cache/rb100-1213/target cargo build -j 3 --offline
../target/debug/rb100-probe                 # row as written: exit 0, 2.0 s
../target/debug/rb100-probe --drop-small    # 0.05 and 0.10 pt classes removed: exit 1
```

| File | SHA-256 |
|---|---|
| `src/main.rs` | `40bcfcde7d45e18cc9f41c8e12e3aa6e3d2467c6403fa2a9aaa76d92a53d3be5` |
| `src/geom.rs` | `ea7f40672248b897f357a0e24b74386b9d1b95569971f307b5c1f7516b9de828` |
| `src/ties.rs` | `b2670b9208b4c769ea9298fa7539f30f955032c4f666191b00d4945a4de1c691` |
| `src/draws.rs` | `c5b3351edf4e735693cc2db0acc87bc87d1131fddab12e0bdc3420db742c2d42` |
| `Cargo.toml` | `77169bedcf19b52e1418fc57d3c011638cc2f807f6a35f9c79ce605c57a8b310` |
| `probe.log` | `76513989eb86cf749868c2c81779b834e80125b3b368f9f39a20c7c03c47abce` |
| `probe-drop-small.log` | `8c7d9f30df88a93a1090d0074bcb203b843b9d84e4806f520dec99928a6896eb` |
| `schedule-rb100.tsv` (full run) | `05c0a95d346e5b186cda867026b8d60c68560e1b5cdfc5458c13fd470abc2506` |

The model covers S1 only, like the writer's. D is 0 inside the pentagram fill (nonzero or even-odd winding over vertex order 0,2,4,1,3). Outside the fill, D is the distance to the five segments. The prestates follow the row's bit order: fill rule, offset, subpath set, scale. d is 3.7023 or 4.8177 pt. The scale is 1.10 about (60,25). S5 deletion does not touch S1.

### Output (row as written, excerpt of `probe.log`)

```text
covering array strength 2 over 4 columns: true
admission: 480 transitions, 960 bands, missing 0
weakest nine-sample clearance 0.002215006 pt at 1111 v1 dy -0.35 band0 (83.50,46.50)
shared centre transitions by vertex [0, 29, 96, 96, 1] total 222
listed witnesses all eligible: true
V6 nine-sample clearance 0.060383
V6 (56.50,24.00): fresh D-d +0.882058 stale D-d -0.062285 clearance 0.062285 as stated true
V6 nine-sample clearance 0.297724
V6 (64.25,24.00): fresh D-d -0.299635 stale D-d +0.651007 clearance 0.299635 as stated true
key host cell 0.25 pt: 0 of 7200 variant-phases escape []
key host cell 0.11 / 0.15 / 0.5 / 1 / 8 pt: 0 of 7200 escape (each)
key host cell 0.10 pt (declared uncredited): 1 of 7200 escape
key host cell 0.04 pt (declared uncredited): 7200 of 7200 escape
writer plate: exact ties true, pinned scaled path declines all true, raw path matches row true
writer x binades 2^[3..9] (down,up) (1,1) each; y binades 2^[3..8] (down,up) (1,1), [16,32) (2,2)
reader file 108.062503814697265625 -> 108.0625: exact literal true f32 midpoint true cast true
reader file 108.062511444091796875 -> 108.06251525878906: exact literal true f32 midpoint true cast true
reader third file: 14 children, all literals exact f32 midpoints casting to the row's values true
reader third x binades [3..9], y binades [3..8], each with at least one down and one up tie
generator replay: attempts matching recorded [2, 3, 5, 6, 7, 8, 9]; first mismatch attempt 4
  mine ... -189, 22, 2, -119, 4191, 11697
  rec  ... -189, 22, 2, -119, 6389, 11697
attempt 1 static admission false   (S1-S2 distance 10.761 < 2·5.9875+2 = 11.8358)
attempts 2-9 static admission true (origin in anchor box, binary16, ranges, discards checked)
all 32 recorded offsets binary16-exact: []
generator step-1 rule admits binary16-exact offsets, e.g. 36875 (3.6875 pt)
ROW CHECKS PASS
REPORT GENERATOR REPLAY FAIL (see attempt 4)
exit 0
```

### Falsifiable test (`--drop-small`)

```text
schedule step classes [0.2, 0.35]
key host cell 0.25 pt: 1917 of 7200 variant-phases escape ["axes x scope v0 phase 0.0506", ...]
ROW CHECKS FAIL
exit 1
```

The probe fails when the 0.05 and 0.10 pt steps are removed and a host keys on S1 positions rounded to a 0.25 pt cell. One such host rounds only the top anchor's x, with cell phase 0.0506 pt. Its 60.00 pt sits 0.0994 pt into a cell, so every ±0.20 and ±0.35 pt step leaves the cell and every scheduled step recomputes. On the row as written, all 7,200 combinations of 18 variants and 400 phases are caught, and the probe passes (measured).

## What reproduces (measured)

1. **480 anchor steps.** Every one of the 960 bands has a first-eligible centre under the row's rules: the scan order, the windows, interior feet in both states, and nine samples flipping with |D−d| > 2 eps. After my probe had finished, I compared my schedule with the writer's `~/.cache/p10f-1213/probe6/schedule.tsv`. All 480 transitions have identical centres and identical clearances (to 1e-8 pt). The weakest clearance is 0.002215006 pt at 1111, vertex 1, dy −0.35, which matches the report. The prestate 0101 tie is not shown because my scan reports only the first minimum. The shared-centre counts by vertex are 29, 96, 96 and 1, a total of 222, which matches the report. The six prestates form a strength-2 covering array.
2. **Listed top-anchor centres at 0000 and 1000.**
   - **dx centres.** All twelve are eligible and are the first eligible centre. Each right-band centre is the opposite-sign left centre mirrored to 120−x, as the report says.
   - **dy centres.** All twelve are eligible. Only ±0.05 are the first eligible. The ±0.10 and ±0.20 centres are not first eligible, but the row lists them as fixed centres under "the same admission rule". Only eligibility is required, so this is not a finding. The report's "first eligible" claim covers the dx centres only.
3. **V6.** The top anchor moves from (60,25) to (61,25) and d = 3.7 pt, nonzero. With the fresh dispatch, (56.50,24.00) is empty (D−d = +0.882) and (64.25,24.00) is filled (−0.300). The stale V1 rendition has the opposite membership at both points (−0.062 and +0.651). Taken over the nine samples, the clearances are 0.060383 pt and 0.297724 pt. The report gives 0.060383 and 0.297725, which agrees to 1e-6 pt.
4. **Writer ties.** I applied T = +64 and the pinned `push_num(v, 3)`, copied byte for byte from `lib.rs:681–744` at 98524ed58d7e. Results:
   - All 28 coordinates are exact three-decimal ties.
   - `push_num_scaled` declines every one of them.
   - The `{:.3}` fallback under the local rustc 1.100.0 (the pinned channel) reproduces the row's raw path string exactly.
   - x covers the binades [8,16) through [512,1024), seven in all. y covers [8,16) through [256,512), six in all.
   - Every binade has at least one tie rounding down and one rounding up, so the 14 vertices give "7 on x, 6 on y" binades.
5. **Reader ties.** The two single-literal files and all 28 first-anchor literals of the third file are exact decimal expansions of f64 values. I checked this by exact binary-to-decimal expansion. Each value is the exact midpoint of two adjacent f32 values. Casting with `as f32` gives each value the row names. Every reached binade on each axis has both directions. All other anchors are integers that f32 represents exactly.
6. **Cache-key enumeration.** For cells of 0.11, 0.15, 0.25, 0.5, 1 and 8 pt, every one of the 18 variants at all 400 phases is caught. At 0.10 pt exactly one variant-phase escapes, as the report says. At 0.04 pt all escape. This supports the declared 0.10 pt band.
7. **Draws 2 and 9, regenerated from the generator and checked against the row's admission text.** All values match the recorded lines. They meet these conditions:
   - the 0.0001 pt grid, at least 0.002 pt from every multiple of 0.005, pairwise separation of at least 0.05 pt, and inexact in binary16;
   - the ranges of S1, S2, S3, S4, S5, v, v′ and s;
   - r5 in [m+2, r4−2];
   - the scale origin inside the anchor box: (51.37,139.11) lies in [36.03,178.14]×[26.43,159.91], and (96.25,88.77) lies in [36.21,172.47]×[24.82,179.67];
   - the star centre at least d+1 from the path: 9.459 and 12.110 pt;
   - every subpath pair except S4 and S5 at least 2d+2 apart: minimum 31.161 and 19.934 pt;
   - z outside the fill.

   The same static checks pass for all eight recorded draws, with draw 4 checked at its recorded origin. Attempt 1 fails the pair-distance discard (S1 to S2 is 10.761 pt), which fits the report's statement that it was not admitted. None of the 32 recorded offsets is binary16-exact. The generator's step 1 can still emit one (for example 3.6875 pt, because odd multiples of 0.0625 pt satisfy k mod 50 = 25), which the report already declares. The walk-order redraw must restart Fisher–Yates from [0..4]. Reshuffling the previous array fails draw 2. The report's "as in step 6" supports the restart reading.

## Finding

**F1. The report's generator does not regenerate recorded draw 4 (concrete mismatch, report.md "Held draws", step 10).**
- **Mismatch.** Following steps 1–11 as written, with exact ⌈100·lo⌉ and ⌊100·hi⌋, attempt 4 draws origin x from int(3906, 16503) and gets 4191 (41.91 pt). The recorded value is 6389 (63.89 pt). All other values of draw 4 match, and so do draws 5–9, because the stream consumes the same number of calls.
- **Cause (measured).** hi.x is S2's end anchor P3.x = 165.03 pt. Computing P3 = P0+P1−P2 from absolute f64 points gives 165.02999999999997. Then ⌊100·hi⌋ = 16502, and int(3906, 16502) gives exactly 6389. Exact arithmetic, or P0+(P1d−P2d), gives 16503.
- **Why it is structural.** Every anchor lies on the 0.01 pt grid, so in all nine attempts some bound lies exactly on the grid (the smallest distance from the grid is 0.000000 pt). Every such floor or ceiling depends on how f64 evaluates the anchors and on the "flattened at 0.001 pt" step. Step 10 specifies neither.
- **Consequence.** The row's own replay contract holds, because the verifier replays from recorded values and report.md prints them. Draw 4 at its recorded origin also passes the static admission. But the report says a runner that regenerates from the seed "must use step 10 as written here". That runner gets a different draw 4, origin (41.91,116.97). Its static checks pass, but nobody has run the walk admission on it. Under my brief, a draw that cannot be regenerated from the report alone is a finding.
- **Fix (paper).** Take one of these two routes:
  - State step 10's arithmetic exactly: P1 = P0+(P1−P0), P2 = P0+(P2−P0) and P3 = P0+P1−P2 as absolute f64 points in pt, the bounds taken over those f64 values with the circle bounds at c±r, then f64 ⌈100·x⌉ and ⌊100·x⌋.
  - Or compute the bounds in integer 0.01 pt units and say that recorded draw 4 came from the f64 path.

  Then confirm that all eight draws regenerate. My probe can check this once draws.rs is changed to compute P3 from absolute f64 points.

## Not checked (limits, not grounds)

- **Walk admission.** I did not rerun the per-transition walk admission for any draw: the kept edits, history pass, third value and returns. I also did not check the beak and S2-witness discard conditions, or z ± (d±0.1) for the drawn geometries.
- **Fixtures outside S1.** I checked no part of S2–S5 for the fixed rows. Like the writer, I model S1 only, so the report's 11.7 pt window margin is inherited, not measured.
- **History.** I did not rerun the X71 history model or the round-5 mutant reruns.
- **X66 and X67.** I did not audit the X66 and X67 amendments (1)–(18), the X70 rules, the MX1 classes or the product wording. That belongs to the correctness review (RB99).
- **Structural checks.** I did not rerun `xtask seams` or `--gates`.
- **Live app.** No VectorCraft build, real cache, History panel, file save or reopen, SVG export or usvg/svgtypes import ran. The reader check models `parse::<f64>` then `as f32`, as the row specifies. It does not run usvg 0.48.1.
- **Process note.** I ran `rustc --version` once with the plugins-vectorcraft checkout as the working directory. It printed 1.100.0 and installed nothing. `git status` there is clean afterwards. I ran cargo only under `~/.cache/rb100-1213/`.

Verdict VC010: reject 9ccf3f3ff1240cc2
