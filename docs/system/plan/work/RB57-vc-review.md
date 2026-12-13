# RB57 · VC010 round 4 independent review

13 December 2026 UTC · plugins-home

## Verdict basis

I read the complete VC010 row before opening the P10d cache, then read the round 4 section of `docs/system/plan/work/P10-vectorcraft-gates/report.md`. The target is `vectorcraft.tsv:11`. The required `xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` command prints the same identity recorded in the current gate manifest and the report's round 4 header.

I found no counterexample in the requested controls. My independent probe recomputed the six-state pairwise covering table, all 36 signed anchor controls and their 72 dense rows, the seven range plates, the SVG projection allowance, and two complete printed draws (attempts 2 and 3). It also failed when either x-endpoint plate was changed. The report prints full values for all eight draws; I did not independently replay the other six.

The two draw replays use 1,024 samples for each cubic and circle. They check every row-listed parameter domain and grid, the four offsets, S1 and S2 margins, the S2 beak and its nonzero-tangent perpendicular feet, the S3 point under both rules, non-nested path spacing, the walk values and order, and the scale origin. The computed margins are well above their required thresholds. These checks support feasibility; they do not replace VectorCraft's actual canvas, guest, save, export, native reopen or SVG reimport run.

## Recomputed controls

The four-bit states `0000, 1000, 1111, 0011, 0101, 0110` cover `00, 01, 10, 11` in each of six column pairs. The row's bit order is fill rule, offset, subpath set and scale. The anchor is the fifth cached class being varied. All 36 state-and-move controls have two dense rows. The weakest nine-sample clearance in my recomputation is 0.002669253 pt, matching the report's smallest clearance across 648 positions (`report.md:9–10,59–63`). At −0.10 pt, both prescribed bands in states `0000` and `1000` flip from empty to filled: D moves from 3.715733 pt to 3.689699 pt around d=3.7023 pt. The mirror bands have the same values.

At d=3, 6 and 9 pt, the S3 interval is [37,43], [34,46] and [31,49] pt. The row's inner witnesses are respectively 2.75, 5.75 and 8.50 pt from z, each inside its d-radius; the d+0.55 pt samples are outside. At d=9 pt, (48.50,150.00) pt is 8.50 pt from z, so a radius-8 result leaves it empty. At the four coordinate plates, the interval endpoints and the 2 pt / 4.25 pt outward samples are within the stated artboard.

The hard y-endpoint check passes geometrically on all stated coordinate maps. For z=(40,−52) pt, the d=3.7 pt excursion reaches y=−55.7 pt; translating by (64,64) pt gives SVG y=8.3 pt. For z=(40,308) pt, it reaches y=311.7 pt and projects to y=375.7 pt. Both intervals lie inside the artboard y-range [−64,320] pt and SVG viewBox [0,384]. The 4.25 pt outward samples also remain inside both bounds. This verifies the bounds and map, not actual sink rendering (`vectorcraft.tsv:11`; `report.md:23,25–29`).

The projection bound recomputes as 0.000530518 pt per coordinate and sqrt(2) × 0.000530518 = 0.000750266 pt, below 0.000751 pt. With T(x,y)=(x+64,y+64), the fixed disk east coordinate is 108.8177 SVG units and rounds to 108.818 at three decimals. Radius 4.8168 gives 108.8168 and rounds to 108.817. A two-decimal writer gives 108.82. The near-boundary samples differ from d=4.8177 pt by 0.0011 pt on either side. The row also distinguishes the 0.005 pt and binary16 controls. For the slit guest, the y=150.08 pt chord is 0.08 pt from z; its residual from d=3.7 pt is 3.620000 pt (`vectorcraft.tsv:11`; `report.md:14–18,29`).

The report's eight printed draw records contain the values needed to reconstruct their inputs (`report.md:383–414`). My probe replayed attempts 2 and 3. Attempt 2 yielded S1 clearance 4.641310 pt, S2 witness clearance 10.947654 pt, minimum non-nested path gap 31.964208 pt and weakest beak clearance 23.034325 pt. Attempt 3 yielded 6.731413, 11.567044, 29.803958 and 22.206839 pt respectively. Both pass the row's input domains and walk constraints. The report says eight draws were admitted from nine attempts and records the other six fully (`report.md:381–414`); those six were not independently recomputed here.

The x-plate mutation check is falsifiable. Changing (−52,150) to (−51,150) makes the probe exit 101. Changing (552,150) to (551,150) also makes it exit 101. The unmodified row exits 0.

## X67 and runner observables

The VC010 clauses carry the relevant X67 obligations:

- **(10), four-bit pair controls:** the six named prestates and their 36 signed moves cover every value pair for each pair of the four other input classes (`vectorcraft.tsv:11`; `report.md:16,35`).
- **(11), credited domains and endpoint plates:** the row states offset and coordinate ranges and uses d=9 plus all four signed coordinate endpoints. The requested geometry extends beyond the ordinary held fixture support, while the declared positive domain remains explicit (`vectorcraft.tsv:11`; `report.md:21–23`).
- **(12), draw order and reverse returns:** the five edit classes are walked in a drawn order with fill rule excluded from the last position; the row specifies distinct post-Undo values and fresh reverse-order edits that skip only classes already at baseline (`vectorcraft.tsv:11`; `report.md:35`).
- **(13), output-side endpoint evidence:** outward membership and interval endpoints are checked after native storage and after SVG projection/reimport. The frozen translation and precision map the same writer input before comparison (`vectorcraft.tsv:11`; `report.md:25–29`).
- **Reader-consumed file fields:** the native envelope and decoded fields, plus the SVG root, path and reimport fields, are bound in cases 3 and 8. This names the `obs.file_fields` observable required for VC010 by RN1 (`RN1-runner-observables.md:106`).

VectorCraft has geometry coordinates rather than image channels, so the negative/over-range channel examples in X67(11)–(13) do not apply literally. The matching obligation here is to admit the endpoint inputs through the stated effect and prove the returned excursion stays outside the ordinary support after storage. The row does that with fixed endpoint and outward samples.

The P10d report's hash narrative is inconsistent at `report.md:75`: it says a later seam amendment changed the row identity, while the current TSV, manifest, round 4 header and live `xtask` command agree with one another. I used the current TSV and manifest as the review target. This is stale report text, not a geometry or feasibility failure.

## Evidence limit

No VectorCraft process, Wasm guest, live cache, canvas, native codec, SVG writer or SVG importer ran. The report also states that these remain owed (`report.md:69–73`). This review accepts the paper specification and its feasible witness set only; it does not claim product behavior has been proven. The three-sink observations, actual file read-backs and delivery receipts still need the host runner described by X69 and RN1.

## Probe command and output

The dependency-free Rust probe is under `/home/ash/.cache/rb57-1213/`. It was built outside the app checkout with `-j 3 --offline`; `TMPDIR` and the target directory are inside the scratch directory. Source: `/home/ash/.cache/rb57-1213/src/main.rs`.

```sh
TMPDIR=/home/ash/.cache/rb57-1213/tmp cargo run \
  --manifest-path /home/ash/.cache/rb57-1213/Cargo.toml \
  --target-dir /home/ash/.cache/rb57-1213/target \
  --offline -j 3
```

Output, run at 19:44:54 UTC on 13 December 2026:

```text
covering states: ["0000", "1000", "1111", "0011", "0101", "0110"]
covered column pairs: 6 / 6, values per pair: 00 01 10 11
small signed moves: [-0.2, -0.1, -0.05, 0.05, 0.1, 0.2] pt; total controls: 36
−0.10 pt top-anchor control state 0000: left false->true, right false->true; D=3.715733->3.689699 pt
−0.10 pt top-anchor control state 1000: left false->true, right false->true; D=3.715733->3.689699 pt
independent fixed/sought dense rows: 36/36 transitions, 72 rows; weakest nine-sample clearance=0.002669253 pt
offset plate d=3.00 pt: S3=[37.00,43.00] pt; inner x=42.75, outer x=43.55
offset plate d=6.00 pt: S3=[34.00,46.00] pt; inner x=45.75, outer x=46.55
offset plate d=9.00 pt: S3=[31.00,49.00] pt; inner x=48.50, outer x=49.55
coordinate plate z=(-52.00,150.00) u=(-1,0): inner=(-54.00,150.00), outer=(-56.25,150.00), projected endpoints=[(15.700000000000003, 214.0), (8.299999999999997, 214.0)], inside SVG viewBox=true
coordinate plate z=(552.00,150.00) u=(1,0): inner=(554.00,150.00), outer=(556.25,150.00), projected endpoints=[(612.3, 214.0), (619.7, 214.0)], inside SVG viewBox=true
coordinate plate z=(40.00,-52.00) u=(0,-1): inner=(40.00,-54.00), outer=(40.00,-56.25), projected endpoints=[(104.0, 15.700000000000003), (104.0, 8.299999999999997)], inside SVG viewBox=true
coordinate plate z=(40.00,308.00) u=(0,1): inner=(40.00,310.00), outer=(40.00,312.25), projected endpoints=[(104.0, 368.3), (104.0, 375.7)], inside SVG viewBox=true
projection component bound: 0.0005 + 0.000030518 = 0.000530518 pt; Euclidean bound=0.000750266 pt <= 0.000751 pt
d=9 witness x=48.50: D=8.50 pt, so radius 8 stays empty; slit chord y=150.08: |D-d|=3.620000 pt
precision controls: east 104+4.8177 -> 108.818; 104+4.8168 -> 108.817; two-decimal fixed disk -> 108.82
report draw attempt 2: S1 margin=4.641310 pt; S2 chord margin=10.947654 pt; min path gap=31.964208 pt; weakest beak clearance=23.034325 pt; domain/walk constraints pass
report draw attempt 3: S1 margin=6.731413 pt; S2 chord margin=11.567044 pt; min path gap=29.803958 pt; weakest beak clearance=22.206839 pt; domain/walk constraints pass
independent report-draw replays: 2 / 2 passed
probe exit: 0
left x plate changed exit: 101
right x plate changed exit: 101
```

**Session summary.** Added only this review file in the repository. The independent probe passed: 36 transitions, 72 rows, 7 range plates and 2 full draw replays. Both x-plate mutations failed as required. Actual app sinks and the other six full draw replays remain unverified.

Verdict VC010: accept ed1acafae080f10d
