# TA1 · Tie-sample audit of planning rows

Reviewer: TA1 (bounded checker). Date: 13 December 2026, 20:06 UTC (`date -u`). Base: plugins-home `cbb1196f24ec`.
Question (from the lead, after RB74): which other exact tie samples have the same problem as TG174, where the expected
word depends on the binary32 path?

## Scope

Acceptance text (column 10) of these rows. Each file is in the working tree; the TSV files are tracked at `cbb1196f24ec`.

| Row | File (plugins-home) | Named in the brief |
|---|---|---|
| PR071 | docs/system/plan/joins/filmcraft.tsv | yes |
| AE029 | docs/system/plan/joins/effectcraft.tsv | yes |
| SC038 | docs/system/plan/joins/soundcraft.tsv | yes |
| VC010 | docs/system/plan/work/P10-vectorcraft-gates/vectorcraft.tsv | yes |
| PC035 | docs/system/plan/work/P11-photocraft-gates/photocraft.tsv | yes |
| MN112 | docs/system/plan/work/P12-materialcraft-gates/materialcraft.tsv | yes |
| LC082 | docs/system/plan/work/P14-lightcraft-gates/lightcraft.tsv | yes |
| FG062 | docs/system/plan/work/P16-figcraft-gates/figcraft.tsv | yes |
| AC116 | docs/system/plan/work/P13-anicraft-gates/anicraft.tsv | yes |

All nine IDs exist, one line each. TextureCraft was skipped, as the brief says.
I scanned each acceptance text for tie words (tie, halfway, straddle, midpoint, half, `.5`, `127.5`, `powf`, `2.4`, sRGB).
I read the full sentence for every hit that names a sample. The extracted text is in `~/.cache/ta1-1213/rows/`.

## Method

Three readings of each pre-quantize value:

- **A**: all binary32, with binary32 constants.
- **B**: binary32 data, exact constants, f64 arithmetic.
- **C**: all f64.

Where a row pins the arithmetic, I use the pinned reading as A and mark the sample `pinned`. A sample is a **finding** when:

- the readings give different words (or a word differs from the row's expected word), or
- the pre-quantize value is within 1e-3 code of a half, and the readings differ (no bit-exact pinned conversion).

A sample that is exact in every precision is **agreed**, per the brief's counterexample rule.

The probe does not use `powf`. None of the nine rows names a tie that goes through `powf`, so the RB74 mechanism does not
appear here. Readings B and C match wherever the data are binary32 values. They differ only where the data cannot be
binary32, as in the crop case.

## Probe

Source: `/home/ash/.cache/ta1-1213/ta1probe/src/main.rs` (no dependencies, no code comments, no `unsafe`).
Scratch and target are inside `~/.cache/ta1-1213/`.

```
export TMPDIR=$HOME/.cache/ta1-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/ta1-1213/target
cd $HOME/.cache/ta1-1213/ta1probe && cargo build -j 3 --offline --release && $CARGO_TARGET_DIR/release/ta1probe; echo EXIT=$?
```

Output (also saved at `/home/ash/.cache/ta1-1213/probe-output.txt`; the build is from `cargo 1.99.1`, offline, one crate):

```
id | row | conversion | expected | word A | word B | word C | pre A | pre B | pre C | verdict
U8-b0-p1 | LC082 | row pins enc x255 as f32; then + (Bayer+0.5)/64, clamp, truncate toward zero | 127 | 127 | 127 | 127 | 127.500000000 | 127.500000119 | 127.500000119 | agreed
U8-b0-p2 | LC082 | row pins enc x255 as f32; then + (Bayer+0.5)/64, clamp, truncate toward zero | 128 | 128 | 128 | 128 | 128.000000000 | 128.000007689 | 128.000007689 | agreed
U8-b32-p1 | LC082 | row pins enc x255 as f32; then + (Bayer+0.5)/64, clamp, truncate toward zero | 127 | 127 | 127 | 127 | 127.500000000 | 127.500000149 | 127.500000149 | agreed
U8-b32-p2 | LC082 | row pins enc x255 as f32; then + (Bayer+0.5)/64, clamp, truncate toward zero | 128 | 128 | 128 | 128 | 128.000000000 | 128.000000119 | 128.000000119 | agreed
CROP+ | LC082 | signed crop offset rounded to 2^-40, halfway away from zero | 68719476737 | 68719476736 | 68719476737 | 68719476737 | 68719476736.000000000 | 68719476736.500000000 | 68719476736.500000000 | FINDING
CROP- | LC082 | signed crop offset rounded to 2^-40, halfway away from zero | -68719476737 | -68719476736 | -68719476737 | -68719476737 | -68719476736.000000000 | -68719476736.500000000 | -68719476736.500000000 | FINDING
W-x99.1875 | VC010 | decimal writer, three decimals, nearest with ties to even | 99188 | 99188 | 99188 | 99188 | 99187.500000000 | 99187.500000000 | 99187.500000000 | agreed
W-x108.8125 | VC010 | decimal writer, three decimals, nearest with ties to even | 108812 | 108812 | 108812 | 108812 | 108812.500000000 | 108812.500000000 | 108812.500000000 | agreed
W-y209.1875 | VC010 | decimal writer, three decimals, nearest with ties to even | 209188 | 209188 | 209188 | 209188 | 209187.500000000 | 209187.500000000 | 209187.500000000 | agreed
W-y218.8125 | VC010 | decimal writer, three decimals, nearest with ties to even | 218812 | 218812 | 218812 | 218812 | 218812.500000000 | 218812.500000000 | 218812.500000000 | agreed
R-108.0625 | VC010 | decimal string to f32, correctly rounded, ties to even | 1121460224 | 1121460224 | 1121460224 | 1121460224 | NaN | NaN | NaN | agreed
R-108.0625152 | VC010 | decimal string to f32, correctly rounded, ties to even | 1121460226 | 1121460226 | 1121460226 | 1121460226 | NaN | NaN | NaN | agreed
VC-b16-4.818359375 | VC010 | binary16 round to nearest, ties to even (scaled by spacing) | 1234 | 1234 | 1234 | 1234 | 1233.500000000 | 1233.500000000 | 1233.500000000 | agreed
AE-b16-0.5+2^-12 | AE029 | binary16 round to nearest, ties to even (scaled by spacing) | 1024 | 1024 | 1024 | 1024 | 1024.500000000 | 1024.500000000 | 1024.500000000 | agreed
AE-b16-0.5+3*2^-12 | AE029 | binary16 round to nearest, ties to even (scaled by spacing) | 1026 | 1026 | 1026 | 1026 | 1025.500000000 | 1025.500000000 | 1025.500000000 | agreed
LC-b16-1+2^-11 | LC082 | binary16 round to nearest, ties to even (scaled by spacing) | 1024 | 1024 | 1024 | 1024 | 1024.500000000 | 1024.500000000 | 1024.500000000 | agreed
LC-b16-1+3*2^-11 | LC082 | binary16 round to nearest, ties to even (scaled by spacing) | 1026 | 1026 | 1026 | 1026 | 1025.500000000 | 1025.500000000 | 1025.500000000 | agreed
AC-tick-k9-fps23 | AC116 | integer tick, rounded half to even once | 276104348 | 276104348 | 276104348 | 276104348 | NaN | NaN | NaN | agreed
samples=18 findings=2
EXIT=1
```

Units: the crop rows count units of 2^-40. The reader rows give f32 bit patterns. The binary16 rows count units of the
binary16 spacing (2^-8 at 4.8, 2^-11 at 0.5, 2^-10 at 1). The writer rows count units of 10^-3.

## Table

"Row" is the row ID. "Conversion" is the rule the row names, quoted or paraphrased. "Expected" is the row's word.

| # | Row | Sample (row text) | Conversion the row names | Expected | Pre A / B / C | Words A/B/C | Result |
|---|---|---|---|---|---|---|---|
| 1 | LC082 | U8, Bayer index 0, pattern 0x3efffbfc | enc ×255 as f32 (pinned); + (Bayer+0.5)/64; clamp; truncate | 127 (row: "sums 127.5 … stores 127") | 127.5 / 127.500000119 / same | 127 / 127 / 127 | agreed (pinned A; B and C also truncate to 127) |
| 2 | LC082 | U8, Bayer 0, pattern 0x3f007e7f | same | 128 | 128.000000000 / 128.000007689 / same | 128 / 128 / 128 | agreed |
| 3 | LC082 | U8, Bayer 32, pattern 0x3efefafb | same | 127 (row: sum 127.5) | 127.5 / 127.500000149 / same | 127 / 127 / 127 | agreed (pinned A) |
| 4 | LC082 | U8, Bayer 32, pattern 0x3efffbfc | same | 128 | 128.0 / 128.000000119 / same | 128 / 128 / 128 | agreed |
| 5 | LC082 | signed crop offset +(1/16 + 2^-41), round to 2^-40, halfway away from zero (row: "expect ±(1/16+2^-40)") | round to 2^-40 before adding 1/4; binary32 data type not pinned | 2^36+1 units (1/16+2^-40) | 2^36 / 2^36+0.5 / 2^36+0.5 | 2^36 / 2^36+1 / 2^36+1 | **FINDING**: A differs. binary32 spacing at 1/16 is 2^-27, so the input 1/16+2^-41 is not binary32 |
| 6 | LC082 | signed crop offset −(1/16 + 2^-41) | same | −(2^36+1) | −2^36 / −(2^36+0.5) / same | −2^36 / −(2^36+1) / same | **FINDING**: same cause as row 5 |
| 7 | VC010 | writer tie x = 99.1875 SVG units | decimal writer, three decimals, nearest with ties to even | 99.188 | 99187.5 / 99187.5 / 99187.5 (units 10^-3) | 99188 ×3 | agreed (exact binary fraction) |
| 8 | VC010 | writer tie x = 108.8125 | same | 108.812 | 108812.5 ×3 | 108812 ×3 | agreed (exact) |
| 9 | VC010 | writer tie y = 209.1875 | same | 209.188 | 209187.5 ×3 | 209188 ×3 | agreed (exact) |
| 10 | VC010 | writer tie y = 218.8125 | same | 218.812 | 218812.5 ×3 | 218812 ×3 | agreed (exact) |
| 11 | VC010 | reader tie, 108.062503814697265625 (row: "exact f32 midpoint") | decimal string to f32, ties to even | 108.0625 (bits 1121460224) | not applicable (f32 bits) | 1121460224 ×3 | agreed. The decimal is exact in f64, so the f64 parse is exact too |
| 12 | VC010 | reader tie, 108.062511444091796875 | same | 108.0625152587890625 (bits 1121460226) | not applicable | 1121460226 ×3 | agreed (exact) |
| 13 | VC010 | binary16 of d = 4.818359375 pt (row: "exactly halfway between 4.81640625 and 4.8203125") | binary16 nearest, ties to even | 1234 ×2^-8 = 4.8203125 | 1233.5 ×3 | 1234 ×3 | agreed. Exact in binary32 and f64 |
| 14 | AE029 | binary16 tie 0.5+2^-12 | binary16 nearest, ties to even | 0.5 (1024 units) | 1024.5 ×3 | 1024 ×3 | agreed (exact) |
| 15 | AE029 | binary16 tie 0.5+3·2^-12 | same | 0.5+2^-10 (1026 units) | 1025.5 ×3 | 1026 ×3 | agreed (exact) |
| 16 | LC082 | binary16 tie ±(1+2^-11) | same | ±1 | 1024.5 ×3 | 1024 ×3 | agreed (exact) |
| 17 | LC082 | binary16 tie ±(1+3·2^-11) | same | ±(1+2^-9) | 1025.5 ×3 | 1026 ×3 | agreed (exact) |
| 18 | AC116 | tick at k = 9, fps 23 (row: "9 × 705,600,000/23 = 276,104,347.83, rounded half to even") | integer tick, half to even | 276,104,348 | exact integer path | 276104348 ×3 | agreed. Not a tie: fraction 0.83 |

### Named samples not recomputed

| # | Row | Sample | Why not recomputed | Status |
|---|---|---|---|---|
| N1 | LC082 | Exact R f32 bits 0x3f400000, 0x3f400000, 0x3f400002, 0x3f400004 at x = floor((540+24i)n/3072), y = n/16; "first two ties straddle 1 in the exact subtraction", "next two products tie between adjacent values of opposite retained parity" | The R formula is not in the acceptance text I read | unverified |
| N2 | LC082 | Thumb (0,0) and Preview (2,2) hit the half-pixel tie and read original (3,3) | The source-centre selector formula is not in the acceptance text | unverified |
| N3 | LC082 | L512 f64 baseline cast: top = 1/4 ± k·2^-26, k = 1 and 3; first y centre halfway, casts to 16.5 (k=1) and 16.5 ± 2^-18 (k=3) | The centre formula is not in the acceptance text. Derived by arithmetic, not measured: binary32 ulp at 0.25 is 2^-25, so 2^-26 is a half ulp and ties to even rounds 1/4 + 2^-26 back to 1/4. The row pins "f64 coordinate cast" for this baseline | unverified; likely the same class as rows 5–6 |

### Scanned, no named tie sample

- **PR071** (filmcraft): `code(v) = round(255 linear_to_srgb(clamp(v,0,1)))` and LUT index `⌊clamp(v,0,1)·4095 + 0.5⌋`. These are rules; no tie sample is named. The one "half" hit is `L in [9,10]` kept 1e-3 away from every binary16 value, which is a tie avoided by design.
- **AE029** (effectcraft): `round(255 linear_to_srgb(clamp(value,0,1)))` is a rule; no sample named. Its binary16 ties are rows 14–15.
- **SC038** (soundcraft): "f32 nearest R(n) with ties to even" is a rule; no sample named.
- **PC035** (photocraft): halves 0.5 and 0.375 and 2×2 blocks divided by 8 are exact in every precision. Not tie samples; not probed.
- **MN112** (materialcraft): pixel-centre rule "(x+0.5)/2 … which has no ties", and stamps −0.5 and 1.5 with weights 0.5. All are exact halves in binary32 and f64. Hand-checked, not probed.
- **FG062** (figcraft): "none lies within 1e-6 units of a rounding tie" is a generator constraint, not a sample.
- **VC010** writer and reader rules are covered by rows 7–12.

## Findings

Two samples are findings, both in LC082 (rows 5–6). Their expected word depends on the binary32 path. The row does not pin
the precision of the crop offset. The binary32 reading loses the offset: it stores 1/16 instead of 1/16 + 2^-40.
The fix is to pin the offset as f64 (or to give the sample in binary32 units that exist).

The U8 samples (rows 1–4) sit within 1e-7 code of a half, but their conversion is pinned by LC082 ("multiplies by 255 as f32"),
and truncation gives the same word in all three readings. They are agreed, not findings. The sums are exactly 127.5 only
because of that pinned f32 multiply.

Answer to the lead's question: the only other sample with the TG174 problem is LC082's crop offset (rows 5–6). The L512 cast (N3) is probably the same class, but its formula is not in the row text I read. None of the nine rows names a tie that goes through `powf`.

## Not verified

- The R formula (N1), the source-centre selector (N2) and the L512 centre formula (N3). These need the full row text or the app code at the pinned revision.
- I did not read the app code for any pinned revision. All conversions come from the row text.
- Bayer index 32 is read as the threshold value 32 in the 8×8 matrix (d = 32.5/64). The row does not say which index is meant. The row's "127.5 and 128 respectively" matches this reading for both patterns.
- Rows 6 and 7–10 use the row's own words. The three-decimal expectation for 108.8125 is 108.812, as the probe computes; the row's text for that value was not fully quoted in what I read.

Count: 18 samples probed (2 findings: CROP+ and CROP−; 16 agreed), plus 3 named samples not recomputed (N1–N3).
