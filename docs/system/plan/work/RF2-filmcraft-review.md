# RF2: blind review of the FilmCraft join

Reviewer RF2, 13 December 2026, 14:33–14:40 UTC. Join reviewed: `docs/system/plan/joins/filmcraft.tsv` at
commit 034c16855c06 (101 lines, identical to the working tree at f838e27). Row verdicts are in
[RF2-filmcraft-review.tsv](RF2-filmcraft-review.tsv). I did not read RF1's files. From W6-filmcraft.md I read only
the ID column of the "Ten weakest rows" table, before I wrote any verdict.

## Answer

**Do not accept yet.** 2 of the 10 random rows are wrong (PR047, PR081). By the brief's rule, that means the
100-row rewrite did not converge. 4 of the 10 weak rows are wrong (PR003, PR019, PR024, PR085). Every wrong row is
class a: a cheap plugin passes the check. In three of them, a constant-output plugin passes.

| Set | Correct | Doubtful | Wrong |
|---|---:|---:|---:|
| Weak 10 (W6 table) | 3 | 3 | 4 |
| Random 10 (hash) | 5 | 3 | 2 |
| All 20 | 8 | 6 | 6 |

The two halves need separate weight. The weak 10 were picked as the worst rows, so 4 wrong there does not measure
the whole table. The random 10 are the measure. Two wrong is exactly the threshold. Both wrong random rows are
solid. Neither depends on how a test is read (details below).

## Sample

The weak 10 come from the ID column of W6-filmcraft.md's "Ten weakest rows": PR003, PR005, PR019, PR024, PR031,
PR046, PR057, PR063, PR079, PR085. The brief named the first nine. The tenth is PR085.

The random 10 are the 10 lowest SHA-256 hex digests of `RF:filmcraft:<id>` among the other 90 ids. Each input is
hashed as bytes with no trailing newline (`printf 'RF:filmcraft:%s' <id> | sha256sum`). The first 16 hex digits:

| Rank | Hash input | SHA-256 prefix |
|---:|---|---|
| 1 | `RF:filmcraft:PR010` | 0111337001830dc8 |
| 2 | `RF:filmcraft:PR040` | 031f629f0b7a587a |
| 3 | `RF:filmcraft:PR064` | 0cfc7c18f8fb75f8 |
| 4 | `RF:filmcraft:PR081` | 0e81f8e78c4557c5 |
| 5 | `RF:filmcraft:PR059` | 0ea06b67b24c4cf5 |
| 6 | `RF:filmcraft:PR012` | 0f5bebd01a8a1ec3 |
| 7 | `RF:filmcraft:PR015` | 1948fe5da2c4f69c |
| 8 | `RF:filmcraft:PR047` | 2395699de557be3d |
| 9 | `RF:filmcraft:PR060` | 28d12d126ab85b8a |
| 10 | `RF:filmcraft:PR055` | 2b4e48a9f7339754 |

The TSV holds the full digests for all 20 ids. Falsifiable test: rehash the 90 non-weak ids the same way. The 10
lowest digests must be exactly these ids, in this order.

## Wrong rows

All six are class a. Each corrected acceptance cell is in the TSV.

- **PR003** (weak). Unnest with the parent's keyed effects reapplied. The row never says where the parent's key is,
  and never changes it. A plugin that copies the children and always writes opacity 0.4 at local frame 3 of the
  second child passes. **Constant output.**
- **PR019** (weak). Titles from caption cues. Both cues read "Red", and the check never compares a title's text
  with its cue. A plugin that always writes the text "Red" passes. **Constant output.**
- **PR024** (weak). Read an SRT or WebVTT file and burn the cues. The file's letters never change, so a plugin that
  writes A and B without opening the file passes. **Constant output, the hard counterexample.**
- **PR085** (weak). Export marker ranges. The markers never move, so a plugin that enqueues two hard-coded ranges
  passes. The alpha and 440 Hz checks only exercise the host's software profile.
- **PR047** (random). Flow-based motion blur. A frame-blending plugin passes. It averages neighbour frames read
  through `temporal@1`, with no flow. The real neighbour frames already put energy on both sides of each crossing,
  and already show the half-turn shift at the pole. The check asks for energy on both sides, not for a continuous
  streak.
- **PR081** (random). Dereverb. The fixture holds only impulses and one tail. A noise gate or transient keeper
  passes, because nothing sustained has to survive. That same plugin would cut quiet speech.

## Doubtful rows

- **PR005** (class d). FilmCraft's `hook.event` slot is "post-edit and queue notifications"
  (apps/filmcraft.md:108). The check relies on per-sequence `SelectionChanged` delivery, and no F-* seam anchors it.
  The check counts events, but the product claim is time.
- **PR046** (class a). The row does not say how the dot's x position is measured. If x is an intensity centroid, a
  cross-dissolve of the two brackets gives 0.75 × 20 + 0.25 × 32 = 23, which passes.
- **PR079** (class a). Squaring the samples in plain Job code passes without `inference@1` or the declared model.
  Fix: swap in a second model digest and require the output to follow the model.
- **PR040** (class a). The check samples only at the one knot. A per-channel gamma curve passes. The saved
  interpolation setting is never tested.
- **PR064** (class a). An antialiased hard wipe gives 50% at the centre, so it passes. Softness width is not
  measured. Also, progress never reaches 1 inside the span (apps/filmcraft.md:440), so "pure blue at the end" is a
  host fact, not a check on the plugin.
- **PR055** (class a). The toy model predicts coverage from the red channel, so a soft red-channel key with no
  inference passes. The check never shows that `Op::Infer` or the declared model is used.

## Correct rows

PR031, PR057, PR063, PR010, PR059, PR012, PR015 and PR060. In each, the cheapest wrong plugin I could name fails.
Each row's reason is in the TSV. Two notes:

- PR010 and PR015 mark `markers.add` and `multicam.switchAngle` as `missing:`. That follows the trace rule: these
  names appear only in apps/filmcraft.md:275,276, not in the listed chapters.
- PR057 and PR063 bring depth and the third track in through `layers@1` and refuse typed projection. That matches
  apps/filmcraft.md §2.2 (`aux-channels@1` is not offered).

## Common pattern and suggested fix

Four of the six wrong rows use a single fixed fixture. They run the passing check once, without changing the input
the plugin is supposed to read. The other two (PR047, PR081) leave out the one property that separates the real
method from a cheap one: a continuous streak, or a sustained signal that must survive. Rows written in the same
pattern pass when they include a swap or a second run (PR005, PR010, PR012, PR015, PR057).

A mechanical guard would catch the first pattern. Require every unblocked row's acceptance cell to name a second
run, a swap or a varied input, and name the plugin input that changes. This is a hypothesis. I did not test it
across the other 80 rows.

## Not verified

- I did not run `xtask seams` or `xtask joins`. I did not check that the F-* symbols occur at plugins-filmcraft
  05825bc05f5a. The seam descriptions in seams.tsv were read, not checked against the code.
- I did not open any product page cited in the evidence column. Claims about what each product does come from the
  row's own text.
- I did not check whether FilmCraft emits `SelectionChanged` with a sequence identity (PR005).
- I did not check whether a `Compound` child can carry its own mask (PR031). compute.md:349 mentions typed mask
  ports, which suggests it can.
- Each wrong-plugin pass is an argument on paper. Nothing was built or run.
