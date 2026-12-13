Reproduces when c2 is one f32 rounding of −1/6 + 2e−5 (the report's reading). It does not reproduce when c2 is two f32 operations (RB186's reading). Not decisive for MN112: no credited pass or fail changes.

# AD1 · MN112 case 6: does the round-4 D figure reproduce?

Scope: one arithmetic question. Reviewer AD1, read-only on app checkouts, scratch under `~/.cache/ad1-1213/`. Not committed. Times are UTC from `date -u` (session 2026-12-13, 22:53–22:58).

## 1. Answer

- The report's D figure `1.500546932e−5` reproduces from the row's constants. It needs c2 = f32(−1/6 + 2e−5), rounded once from the exact value. The probe gives D = `1.500546932220e−5` (bits `0x377bc000`) on the host Switch formula, and the same value from the f64 reference of the stored N word. Both match the report to all ten printed digits.
- N at the left witness, `1.499999962107e−5` (bits `0x377ba882`), equals f32(1.5e−5). It matches the report's `1.499999962e−5`.
- RB186's figure `1.499429345131e−5` reproduces only under the other reading, c2 = fl(fl(−1/6) + fl(2e−5)) (two f32 roundings). RB186's "does not reproduce" holds for that reading only.
- Decisive for the row: no. The two readings differ by one f32 ulp of N (1.490116e−8), which is 1.117587e−8 in D. The closest threshold to either D witness is 4.99e−6 away. No credited comparison sits within 1.2e−8 of either value.

## 2. Source text

Row MN112, case "near tolerance". The text is identical in the work row (`docs/system/plan/work/P12-materialcraft-gates/materialcraft.tsv`, line 40, column 10) and the installed row (`docs/system/plan/joins/materialcraft.tsv`, line 40, column 10). The two rows differ only in the seams column and the evidence column:

> "a separate graph G4 at 64x64 with F32 storage and the default size mode, in which one pixel_processor computing c1 + (c2 - c1) floor(2u), with f32 constants c1 = 1.5e-5 and c2 = -1/6 + 2e-5, feeds both ports of the MN112 node at weights 0.25 and 0.75. The node is wired to a direct output node (identifier n) and to the foreground of a blend Switch D4 with background uniform grey 0.5 and opacity 0.75, and D4 is wired to a second output node (identifier d)."

> "in the f64 reference computed from the specified f32 stimulus after verifying the stored input words, N is the normalized mean (about 1.500000e-5 in the left half, at the named witness pixel (S/2 - 1, S/2)), the direct output copies N and D4 copies the Switch, (1 - 0.75) 0.5 + 0.75 N (about 1.500547e-5 in the right half, at the named witness pixel (S/2, S/2), ops.rs:369-387), both witnesses strictly between 1e-5 and 2e-5 after storage"

Report `docs/system/plan/work/P12-materialcraft-gates/report.md`:
- Line 163, the current P12e section: "Case 6 gives N 1.499999962e-5 and D 1.500546932e-5."
- Line 415, the witness table: "Case 6 witnesses inside (1e−5, 2e−5) | N 1.499999962e−5, D4 1.500546932e−5 | fixed."
- Line 387, the RB41 row: "N at (S/2 − 1, S/2) is 1.499999962e−5 and D4 at (S/2, S/2) is 1.500546932e−5."

The report does not restate c2 in its own words. Its constants come from the row only.

Precision: the stimulus and N are f32 (F32 storage). The D reference is f64 from the stored f32 N. The device path is f32 (ops.rs Switch, below).

## 3. Pinned processor (plugins-materialcraft `66008fcf601f`, merge of PR #400, committed 2026-12-12T02:12:26+01:00)

Commands: `git --no-lazy-fetch show 66008fcf601f:<path>`, read only.

- `crates/nodes/src/function/processor.rs:96-98`: `v = (y as f32 + 0.5) / height as f32`, `position = [((x + index) as f32 + 0.5) / width as f32, v]`. For S = 64, x = 32 gives u = 0.5078125 (exact), so floor(2u) = 1. For x = 31, u = 0.4921875 and floor(2u) = 0.
- `crates/nodes/src/function/arithmetic.rs:91-98`: add, sub, mul and div are f32 operations. Subnormal inputs are flushed to zero, unless the instruction is a literal (line 91). The stimulus is therefore fl(c1 + fl(fl(c2) − fl(c1)) · floor(2u)). With floor(2u) = 1 the product is exact.
- `crates/nodes/src/function/arithmetic.rs:134-135`: `lerp` is `(right - left).mul_add(factor, left)` in pixel math, or `left + (right - left) * factor` otherwise. With A = B both forms return A exactly, so the mix step does not change N. The probe checked all three forms (lerp, fused lerp, (1−t)A + tB).
- `crates/nodes/src/ops.rs:369-387`, Switch blend, 0 < opacity < 1 branch: `foreground = flush(flush(fg) · opacity)`, then `out = flush(flush(bg).mul_add(1 − opacity, foreground))`. Here opacity = 0.75 and 1 − opacity = 0.25, both exact in f32.
- `crates/nodes/src/function/reciprocal.rs:194-200, 217-218`: a literal divisor uses `denominator.recip()` times the numerator. For −1/6 this is fl(1/6) with sign, the same as IEEE −1.0f32/6.0f32. Read from source, not run in the pinned tree.
- `crates/core/src/value.rs:105`: a JSON number becomes a f32 parameter by `x as f32`, one rounding from the decimal. This is the path that makes c2 a single f32 constant.

Which quantities are f32 or f64: pixel position, c1, c2, stimulus N, mix output and Switch output are all f32 in the pinned path. The reference in the row is f64, computed from the stored N word.

## 4. Probe

Source: `~/.cache/ad1-1213/probe/src/main.rs`, SHA-256 `40c68c76592e1ff96ea47a4dcf450de56b38cba6ba2d95f7c54962899f2517fa`. `Cargo.toml` SHA-256 `5d2001816aaee224adad18df2e8770e52188e494979bc160b917dceccbefb3e5`. Dependency-free, no code comments.

Build and run:
- `TMPDIR=~/.cache/ad1-1213/tmp CARGO_TARGET_DIR=~/.cache/ad1-1213/target cargo build --release --offline -j 3` in `~/.cache/ad1-1213/probe` (outside every app checkout). The release profile is set to opt-level 0. This does not change IEEE f32 results.
- Run `~/.cache/ad1-1213/target/release/ad1-mn112-case6`. Output saved at `~/.cache/ad1-1213/probe-output.txt`.

Constants used:
- c1 = f32(1.5e−5), bits `0x377ba882`.
- q = opacity = 0.75 f32, h = background = 0.5 f32, 1 − q = 0.25 f32, t = f32(wB/(wA+wB)) = 0.75.
- Readings of c2:
  - A: f32(−1/6 + 2e−5), one rounding of the f64 value. Bits `0xbe2aa56c`.
  - B: fl(fl(−1/6) + fl(2e−5)), two f32 operations. Bits `0xbe2aa56d`.
  - C: all f64, no f32 rounding.

Full probe output (copied from `probe-output.txt`):

```
inputs
c1 (f32 of 1.5e-5)                      1.499999962107e-5 0x377ba882
q = opacity (f32)                       7.500000000000e-1 0x3f400000
h = background (f32)                    5.000000000000e-1 0x3f000000
1 - q (f32)                             2.500000000000e-1 0x3e800000
t = f32(wB/(wA+wB))                     7.500000000000e-1 0x3f400000

constants
c2 exact f64 (-1/6 + 2e-5)             -1.666466666667e-1 0xbfc554ad8fa90e3a
A: c2 = f32(-1/6 + 2e-5) f64           -1.666466593742e-1 0xbe2aa56c
B: c2 = f32(-1/6) + f32(2e-5)          -1.666466742754e-1 0xbe2aa56d

[A: c2 = f32(-1/6 + 2e-5) f64]
N left (stimulus)                       1.499999962107e-5 0x377ba882
N right (stimulus)                     -1.666466593742e-1 0xbe2aa56c
N right, lerp (A=B)                    -1.666466593742e-1 0xbe2aa56c
N right, lerp fused (A=B)              -1.666466593742e-1 0xbe2aa56c
N right, (1-t)A+tB (A=B)               -1.666466593742e-1 0xbe2aa56c
D right, f32 Switch (device)            1.500546932220e-5 0x377bc000
D right, f64 ref from stored N          1.500546932220e-5 0x3eef780000000000
D left, f32 Switch                      1.250112503767e-1 0x3e0002f3
D left, f64 ref from stored N           1.250112499997e-1 0x3fc0005e5f30c000

[B: c2 = f32(-1/6) + f32(2e-5)]
N left (stimulus)                       1.499999962107e-5 0x377ba882
N right (stimulus)                     -1.666466742754e-1 0xbe2aa56d
N right, lerp (A=B)                    -1.666466742754e-1 0xbe2aa56d
N right, lerp fused (A=B)              -1.666466742754e-1 0xbe2aa56d
N right, (1-t)A+tB (A=B)               -1.666466742754e-1 0xbe2aa56d
D right, f32 Switch (device)            1.499056816101e-5 0x377b8000
D right, f64 ref from stored N          1.499429345131e-5 0x3eef720000000000
D left, f32 Switch                      1.250112503767e-1 0x3e0002f3
D left, f64 ref from stored N           1.250112499997e-1 0x3fc0005e5f30c000

[C: all f64, no f32 rounding]
N right f64                            -1.666466666667e-1 0xbfc554ad8fa90e3a
D right f64                             1.500000000000e-5 0x3eef75104d552000

reported D 1.500546932e-5 implies stored N = -1.66646659374240e-1
f32 nearest to that N = 0xbe2aa56c
RB186 N -1.666466742754e-1 as f32 = 0xbe2aa56d
f32 one step toward zero from RB186 N = -1.666466593742e-1 0xbe2aa56c
f32 ulp at N = -1.490116e-8
D change for one ulp of N = -1.117587e-8
```

The "D left" rows are printed for completeness. The left witness is not a D witness in the row.

## 5. Checks

1. Report figure, reading A. The stored D word is `0x377bc000` = 1.500546932220e−5. The reported 1.500546932e−5 matches to all printed digits. The report's N-left figure matches as well.
2. RB186 figure, reading B. The f64 reference from the stored N gives 1.499429345131e−5, the RB186 value. On the device-style f32 Switch the same N gives 1.499056816101e−5.
3. Reading C (no f32 rounding of c2) gives D = 1.500000000000e−5 exactly. Neither f32 reading equals this. The gap is the f32 rounding of N, one ulp in each direction.
4. The mix form does not matter here. All three forms return N's bits for both readings.

## 6. Does the mismatch change a credited clause?

No.

- The row's tolerance is 1e−5 in grey units, and both witnesses must lie strictly inside (1e−5, 2e−5). The two readings give D = 1.500546932e−5 and 1.499429345e−5. Their distances to the nearest band edge are 4.99e−6 and 5.00e−6 (computed from the probe values).
- The spread between the readings is 1.117587e−8. That is about 447 times smaller than the closest edge distance.
- The row's flush discriminator is 1.5e−5 against a 1e−5 tolerance. The margin is 5e−6, far above 1.1e−8.
- Tolerances and thresholds in the MN112 row (1e−5, 2e−5, 1e−7 in the weight-key clause) lie nowhere near 1.4994e−5 or 1.5005e−5 within 1.2e−8. I checked each cited threshold in the row text.
- The row also says the reference is computed "from the specified f32 stimulus after verifying the stored input words". So the reference follows whichever N word the runner stores. The ambiguity is about which word the stimulus stores, and the row's procedure resolves it at run time.
- The report's own measured errors for the reference and C2 are 2.3772e−6 at N and 1.7740e−6 at D (report.md line 163). These are the report's figures, not reproduced here. Their margin to 1e−5 is about 7.6e−6, far above the 1.1e−8 spread.

Recommendation, not a pass/fail matter: the row should say how c2 is rounded. The phrase "f32 constants c1 = 1.5e-5 and c2 = -1/6 + 2e-5" reads two ways. RB186 should either accept reading A or name reading B, with its figure. This is a suggestion for the lead, not a verdict.

## 7. Limits and unverified

- Not run: the pinned app, the graph compiler, the GPU path, or the runner. The "device" column is the pinned host Switch formula in f32, not a GPU run.
- Not traced: how a typed expression `-1/6 + 2e-5` is stored in the graph. `value.rs:105` supports reading A for a number parameter. Reading B needs c2 built from two literal f32 nodes, which I did not trace through `compile.rs`. This is unverified.
- The literal-divisor claim (`reciprocal.rs:194-200`) is read from source and reasoned. It is not run in the pinned tree. For a numerator of 1 the reciprocal equals IEEE division.
- Not checked: the other case rows, the 54 rounding guests, the 19 fixed witnesses, the eight draws, the catalogue, the walk and sink measurements, and the admission results. RB186 listed these as unverified too, and I did not change that.
- The probe has no random draws. The draw-generator specification is not applicable.
- No gate, lint, cargo test or app build was run for the app checkouts. Only the scratch probe was built.
