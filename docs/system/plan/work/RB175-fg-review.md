# RB175 · FigCraft FG062 round 7, correctness review

Reviewer: RB175 (Claude Opus 5.5, high effort). Started 13 December 2026, 22:28 UTC. Written 22:35 UTC (`date -u`).

Candidate: FG062 in [P16-figcraft-gates/figcraft.tsv](P16-figcraft-gates/figcraft.tsv) line 58, as committed in
plugins-home `c6237aa`. `tools/xtask/target/debug/xtask joins docs --hash figcraft FG062
docs/system/plan/work/P16-figcraft-gates` printed `69579fc92ac67c67` (measured). Against `c6237aa^`, only the
acceptance cell changed: case 12 gains three sentences (the pair cubes), the conversion credit sentence gains the
three-colour residual, and the X71 product list gains "each colour pair by alpha". I read the row first and wrote
findings F1 and F2 before I read the Round 7 section of [report.md](P16-figcraft-gates/report.md).

Probe: `~/.cache/rb175-1213/probe/src/main.rs`, SHA-256
`8df413ac1d0f79df0871fa949483fb9e40eedd2c09716703f8960b30712ba352`. Standalone Rust, no dependencies, no code
comments, built with `TMPDIR=$PWD/tmp rustc --edition 2024 -O -C codegen-units=3` and run as `target/rb175 all`.
Output `~/.cache/rb175-1213/out-all.txt`, SHA-256
`9fc00d1af469f0844c96707528e45d883b7a0525703d109b15e36db4d391c9c1`. It models the pinned conversions as the row
states them and lays out the cubes as the row and the report state them. No FigCraft code ran (paper).

## Result

The pair cubes close RB152's value escape. A decoder that zeroes green at straight (1, 255, 0, a) now fails at
column 511, first at alpha 1 (measured). The brief's hard counterexample is closed. The encoder and screen counts are
right. A fault keyed on premultiplied values is killed.

**Reject.** Each cube value is delivered once, at one fixed pixel position, in images exactly 4,096 pixels wide.
A conversion that is exact at that position but wrong at the same value elsewhere in a row passes every draw with
probability at least 0.969 (F1). The row claims the opposite in so many words and declares no position residual. A
second, smaller gap: the row does not fix the PNG encoding of the decoder cube files, while the pin treats three
different files as sRGB (F2).

## F1 (decisive): position-dependent conversion passes the cubes

**Wrong host.** A PNG decode path whose vectorised body is exact, but whose scalar remainder loop (the last
`width mod 8` pixels of a row) sets associated green to 0 at straight (1, 255, 0, a). This is RB152's F1 confined to
remainder pixels. Remainder loops after a SIMD body are a common place for such bugs. A lane variant (wrong in SIMD
lanes 0 to 2 of 4, right in lane 3) behaves the same way below.

**Why it passes.** The row orders decoder samples by pair, then a, then x, then y, row-major, 4,096 pixels wide.
Each pair holds 2^24 samples, a multiple of 4,096, so a sample's column is (x mod 16) x 256 + y whatever the image
split. Straight (1, 255) sits at column 511 for every alpha (measured). Column 511 is in lane 3 of 4. A width of
4,096 has no remainder for any lane width up to 4,096, so no cube pixel ever runs a remainder loop.

| Plate | What reaches (1, 255) in a remainder or lane 0-2 pixel | Result |
|---|---|---|
| Decoder pair cubes, width 4,096 | none: column 511 only, remainder empty | tail fault passes, lane fault passes (measured) |
| Single-channel controls (other channels 0) | no tuple has R 1 and G 255 | passes (measured, 0 of 196,608) |
| 256 seeded decoder tuples per draw | 0 tuples with (R, G) = (1, 255) in draws 1613 to 1620 | passes (measured, my reading of the seeded stream) |
| Case 5 and case 11 PNG reimports (960 and 965 pixels wide; 965 has remainder columns 960 to 964) | straight G 255 needs a pixel of white only, since every other fixture paint has G at most 115, so R is about 255 there | passes (paper) |
| Three fixed grey controls | alpha 128, 2 and 6, R = G = B | passes (paper) |

Whatever the seeded tuples' layout, each tuple has R 1 and G 255 with chance 1/65,536. Over 2,048 decoder tuples in
eight draws, the chance any one hits is at most 1 − (1 − 2^−16)^2048 = 0.0308. So the wrong host passes all eight
draws with probability at least 0.969 (measured bound).

**Positive control.** The same faults fail when the layout moves the value. The lane fault fails at width 4,093
(181 failures, first [1, 255, 0, 75] at column 18). The tail fault fails at width 4,097 (column 4,096, alpha 32) and
at 4,100 (column 4,099, alpha 8), but passes at 4,093, 4,095, 4,099 and 4,103 (measured). So one other width does not
fix it; each value lands in a remainder column at most once.

**What the row says.** Case 12 (figcraft.tsv:58, acceptance) states: "a conversion that departs from the pinned
function at any input with at least one colour 0 fails every draw". The wrong host departs at input
(1, 255, 0, a). The only position words in the row are "raster seams, tile grids, padding modes" under "Geometry
credit is for the listed contour and layout". That sentence is about geometry, not the colour conversions, and it
names no row remainder or SIMD lane. The conversion sentence lists only the three-colour residual. Under amended X70
(enumerate each fault axis or declare it uncredited), the pixel position of a conversion input (column, lane,
remainder, row) is an axis that is neither enumerated nor declared.

**Fix, either of:**
- Declare it: "conversion faults that depend on a pixel's position, its row's length or its neighbouring pixels,
  rather than on its own value, are uncredited", and drop "at any input" from the claim or qualify it with "at its
  cube position".
- Or enumerate a bounded part: for example deliver each cube a second time at a width w with w mod 64 ≥ 1 and a
  column shift so that every (x, y) visits each residue mod 64 and a remainder column. That costs about 64 times the
  decoder cube, so the declaration is the cheaper honest choice.

## F2: the decoder cube files' PNG encoding is not fixed

The row says the cubes are sent "into the actual PNG decoder" in "images 4,096 pixels wide". It does not say which
PNG the runner writes: colour type, bit depth, colour chunks, filter types, compression or interlace. The Round 7
report's limits say the cube PNGs were never written.

At the pin (plugins-figcraft `3edf3755897f`), `decode_straight` reads the source profile from the file
(crates/render/src/images.rs:252-300) and `png_chunks` (crates/render/src/image_profile.rs:138-157) takes three
different files as sRGB identity: an `sRGB` chunk, no colour chunk, and `gAMA` 1/2.2 with `cHRM` absent or near sRGB.
The case 5 export carries `sRGB` (crates/render/src/lib.rs:727). So a decoder that departs at (1, 255, 0, a) only in
files without an `sRGB` chunk passes if the runner writes cubes with the chunk, and the reverse passes if it does
not. Both files are RGBA8 and sRGB to the pin, so "Only these RGBA8 sRGB conversions are credited" does not settle
which is credited. The same holds for faults keyed on the row filter type, since the cube writer is unnamed.

**Fix.** State the cube file: colour type 6, depth 8, exactly IHDR, `sRGB` intent 0, IDAT, IEND (as case 5), with a
named filter rule. Then declare other sRGB-equivalent encodings (no chunk, `gAMA` 1/2.2) and other filter choices
uncredited, or add them.

## The brief's checks

| # | Wrong implementation | Result | Deciding clause |
|---|---|---|---|
| 1 | Decoder wrong at (1, 255, b, a) for b in 1..3, on an (R, G) pair | **passes, declared uncredited.** Cubes 0 failures; seeded tuples 0 hits in eight draws; catch bound 3.7e-4 (measured). The random plate is not above 0.95. | "a conversion that departs only at inputs with all three colours nonzero ... is uncredited" |
| 2a | Decoder honouring or ignoring `gAMA`, `cHRM` or `iCCP` differently from the pin | **uncredited, declared.** The pin does honour them (image_profile.rs:1-5, 97-165). No plate sends a non-sRGB file. | "Only these RGBA8 sRGB conversions are credited"; "non-sRGB conversion ... uncredited" |
| 2b | 16-bit, palette and grey PNG input | **uncredited, declared** by "Only these RGBA8 ..." (the pin converts 16-bit and grey through `craft_image_codecs` and a grey path, images.rs:268-298). The row would be clearer naming "colour type 6, depth 8" (see F2). | same |
| 2c | Decoder treating an `sRGB`-chunk file, a chunkless file or a `gAMA` 1/2.2 file differently | **not settled**, F2 | none |
| 3 | Encoder and screen counts; premultiplied-keyed pack fault | **counts correct, fault killed.** Σ (a+1)² for a = 0..255 = 5,625,216 per pair, 16,875,648 for three; decoder 2^24 per pair, 50,331,648 (measured). Encoder fault at premultiplied (1, 1, 0, 1) fails once; screen fault at premultiplied (1, 0, 200, 200) fails once; encoder and screen faults keyed on straight values fail 85 times each (measured). Every legal premultiplied input with one colour 0 is in a cube, so any value-keyed fault there is killed, whichever form it keys on. | case 12 pair cubes |
| 4 | Runner cost | **feasible on paper.** A decoder pair is one 4,096 x 4,096 image, 64 MiB straight. The pin allows 16,384 per side and 512 MiB decoded (images.rs:35, 38, 566). The encoder input is taken at `encode_export_with`, after the `MAX_AREA_SIDE` render check (crates/engine/src/cmd/file.rs:455-483). The screen pack is `screen_pixels` on any size (render_worker.rs:131-143). My model of all cubes ran in under 1 s. File sizes and runner time are unmeasured. | case 12 delivery sentence |

**Hard counterexample (red and blue swapped only at alpha 0, both nonzero).** Closed for the credited class.
- If the swap leaves colour in the decoder's premultiplied output, the (R, B) cube's alpha 0 slice fails it 65,025
  times (all 255 x 255 nonzero pairs), first at [1, 0, 1, 0] (measured). The pinned output at alpha 0 is
  (0, 0, 0, 0), because (c x 0 + 127) / 255 = 0 (images.rs:571).
- If the swap happens before multiplication, the output equals the pin at all 16,777,216 alpha 0 inputs (measured).
  It is not a wrong implementation by any observable: the pin keeps no straight colour at alpha 0 on this path.
- On the encoder side, case 5 compares straight file codes with `to_rgba8`, which writes four zero codes at alpha 0
  (lib.rs:598-615). The only legal premultiplied input at alpha 0 is (0, 0, 0, 0), so an encoder swap there is a no-op
  (measured).
- With green also nonzero, the swap is in the declared three-colour residual.

So yes, a clause compares at alpha 0: the decoder cubes compare the output for every straight colour at alpha 0, and
case 5 compares straight codes at alpha 0 on the encoder side.

## Is the three-colour residual honest and narrow?

**Honest:** yes. Every input with at least one colour 0 is in some cube, by construction (measured), so "departs only
at inputs with all three colours nonzero" is exactly the uncovered value set.

**Narrow:** no. That set is 98.8% of decoder colour triples and 98.4% of legal premultiplied inputs (measured). The
sentence gives up credit even for broad faults the row does kill. A decoder that swaps red and blue at every
all-nonzero input fails case 5 on the blob colour (26, 115, 232). Any fault set with sampled share at least
1.46e-3 is caught by the 2,048 seeded tuples with probability at least 0.95 (measured threshold). This costs credit,
not soundness, so it is not a reject reason. A narrower sentence would be: "a conversion that departs only at inputs
with all three colours nonzero, at none of the fixture's paints or their composites, and on a set of sampled share
below 1.5e-3 is uncredited".

## Report checks (Round 7 section, read after my findings)

- Plate counts 50,331,648, 16,875,648 and 50,528,515 = 50,331,648 + 196,867 reproduce (measured, and arithmetic).
- "Each decoder pair is one 4,096 x 4,096 image; each encoder or screen pair is 1,374 rows": reproduces (1,373 full
  rows plus 1,408 samples). The hashed row does not say one image per pair; "with the last row padded" reads like one
  image per stream, which would shift pairs 2 and 3 of the encoder and screen by 1,408 columns. This only matters for
  position faults (F1); the report's reading should go into the row (N1).
- The report's three-colour probe ("wrong only at straight (1, 255, 7, a) passes 8/8") agrees with my check 1.
- The report's earlier-fault results and 8,128-mutant counts were not rerun by me (the recomputation review owns them).

## Notes

- N1. Put "one image per pair" in the row (see above).
- N2. Image filters at the pin keep straight bytes for design adjustments (images.rs:230-246). The fixture uses no
  image filters, which the row holds, so alpha 0 straight colour never reaches an output here. Unverified beyond
  reading that function.
- N3. The decoder cube's entry point is "the actual PNG decoder and premultiplied_rgba input". The canvas path
  (`shown`) may scale an image down (images.rs:593-596). The row's case 5 sentence names the imported pixmap at full
  size; case 12 could name `get` or the import path the same way.

## Limits

Paper only. No FigCraft session, PNG file or runner ran. The pinned functions are modelled from the cited lines at
`3edf3755897f`, read with `git --no-lazy-fetch show`. The export argument in F1 (no straight (1, 255) in case 5 or 11
reimports) is paper. The seeded-tuple stream uses my reading of "apply mix for each next word" (the next word is mix
of the previous, starting from attempt seed xor the mode constant); the 0.969 bound does not depend on it. I did not
read any writer scratch directory and did not rerun earlier rounds' probes.

## Summary

Changed: nothing outside this file and `~/.cache/rb175-1213/`. Counts: 1 decisive finding (F1), 1 specification gap
(F2), 3 notes. Brief items: 1 declared uncredited, 2 declared uncredited except the sRGB-equivalent file question
(F2), 3 holds, 4 feasible on paper, hard counterexample closed. Not verified: real decoder, encoder or screen pack
behaviour, cube file sizes and runner time.

Verdict FG062: reject 69579fc92ac67c67
