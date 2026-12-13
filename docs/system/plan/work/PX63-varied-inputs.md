# PX63 · Varied inputs in converted joins

**Verdict. Use both checks.** `xtask joins` can require explicit cases and compare their text. A reviewer must still name the cheapest wrong plugin and identify which passing case defeats it. GC024 shows why. Its original two settings already produce different outputs, but a sampler that only copies or negates its first column passes both. X54 assigns this judgment to host work-package review. [X54 and X63](../LEDGER.md#L308) · [Review protocol](../joins/README.md#L18) · [RG2 findings](RG2-records-review.md#L47)

## Grammar

Append `+converted` to the existing unblocked status. This preserves the feasibility status, its report count and the `measured:` evidence requirement for `verified`. A blocked row cannot carry the suffix. Only marked rows go through the new parser. [Status handling](../../../../tools/xtask/src/joins.rs#L415)

```text
case: <input> => <expected output>; case: <input> => <expected output>; null: <do-nothing outcome>
```

- Use at least two `case:` clauses followed by one final `null:` clause. Separate clauses with `;` and use exactly one `=>` per case. Inputs, outputs and the null outcome must be nonempty.
- Every input description must be distinct. At least two expected output descriptions must differ. The check trims whitespace and treats runs of whitespace as a single space. Letter case is significant. Additional distinct inputs may have equal outputs.
- The null outcome still counts toward the existing limit of 10 rows with repeated nulls per study. [Parser](../../../../tools/xtask/src/joins.rs#L347) · [Null tally](../../../../tools/xtask/src/joins.rs#L491)

The suffix records that a row was marked for conversion. X54 review still checks whether all gating rows were marked and whether each assertion follows from a supplied input. For an input-dependent claim, vary the relevant input with other settings fixed, use comparable observations, and require at least one success case that defeats the named shortcut. A refusal can cover a separate branch. If all correct outputs are invariant, review the invariant directly. A mandatory different-output clause would force a false assertion or an unrelated case. Hypothesis. [X54](../README.md#L130) · [RF1 review](RF1-filmcraft-review.md#L10)

## Five worked rows

These blocks give the replacement acceptance cells. The table supplies each replacement status. All other cells come from the installed joins at `230966fb237c`. Paths in the table are relative to `docs/system/plan`. The original column records what happened when the exact pre-review acceptance text was given the suffix in a scratch copy. All five failed at the same structural check because their inline `null:` was outside a semicolon-separated clause. The rewrite column records the same CLI check with the cell below. Measured.

| Row | Pre-review acceptance and class-a finding | Status | Original | Rewrite |
|---|---|---|---|---|
| PR024 | `034c16855c06:joins/filmcraft.tsv:25`. Always writes A and B. [RF2](RF2-filmcraft-review.md#L57) | `partial+converted` | Rejected | Accepted |
| PR046 | `034c16855c06:joins/filmcraft.tsv:47`. Checks the real bracket, then always renders x = 23 px. [RF1](RF1-filmcraft-review.md#L12) | `partial+converted` | Rejected | Accepted |
| PR047 | `034c16855c06:joins/filmcraft.tsv:48`. Averages neighboring frames, leaving energy on both sides of each crossing. [RF2](RF2-filmcraft-review.md#L61) | `paper+converted` | Rejected | Accepted |
| GC024 | `d7df276b33e5:joins/gridcraft.tsv:8`. Copies or negates the first column. [RG2](RG2-records-review.md#L47) · [RA](RA-records-adjudication.md#L18) | `partial+converted` | Rejected | Accepted |
| GC035 | `d7df276b33e5:joins/gridcraft.tsv:18`. Computes Cp = 1/σ with the specification width fixed. [RG2](RG2-records-review.md#L42) | `partial+converted` | Rejected | Accepted |

### PR024 · Captions from a picked file

The text changes while the file path, cues and timing stay fixed. This defeats the fixed A and B payload. Hypothesis. [Installed row](../joins/filmcraft.tsv#L25)

```text
case: at 25 fps with a one-hour display origin, existing cues X and Y at [0,40) and [40,80) ms, picked subtitle file contains A and B at those times => independent decode of the first three burned frames reads A, B, blank and the cue IDs, times and track style are unchanged; case: fresh run with the same cues, settings and file path but file text C and D => decode reads C, D, blank and the same cue IDs, times and track style are unchanged; case: repeat with a missing matching cue, inline emphasis or a 20 ms cue that would disappear, each in a fresh run => each invalid import is refused and leaves the cues unchanged; null: both valid runs burn X, Y, blank.
```

### PR046 · Reverse clip interpolation

Change the source time within a bracket, then hold time fixed and change an endpoint image. The assertions defeat the fixed x = 23 px result. The last valid pair has identical endpoint images. A change of time there should leave the picture equal. That control is allowed alongside the distinct-output pairs. A check based on two arbitrary frame numbers could demand a false difference. Hypothesis. [RF1 worksheet](RF1-filmcraft-review.tsv#L7) · [Installed row](../joins/filmcraft.tsv#L47)

```text
case: unit-speed reverse clip at 25 fps with native interpolation off, duration 200 ms, source In one native tick, PTS 100 and 180 ms with endpoint dots at x = 20 and 32 px, request clip-local frame 1 => mapped source time 160 ms, bracket weight 0.75 and dot at x = 29 px within 0.25 px; case: same clip and endpoints at clip-local frame 2 => mapped source time 120 ms, bracket weight 0.25 and dot at x = 23 px within 0.25 px; case: same clip at frame 2 with upper endpoint dot moved to x = 44 px => mapped source time 120 ms, bracket weight 0.25 and dot at x = 26 px within 0.25 px; case: same clip at frame 1 with identical endpoint images with a dot at x = 20 px => same picture as either endpoint; case: same identical endpoint images at frame 2 => same picture as either endpoint; case: same clip at frame 2 with upper PTS absent => OutOfRange; case: request to alter linked duration from the picture path => refusal and unchanged audio; null: bypass gives a source dot or a fixed result gives one dot position for all valid inputs.
```

### PR047 · Panorama motion blur

Hold the center picture and shutter fixed while changing the neighbor motion. Check a continuous streak against a reference arc. Endpoint energy alone is compatible with averaging neighboring frames. Hypothesis. [RF1 worksheet](RF1-filmcraft-review.tsv#L19) · [RF2 worksheet](RF2-filmcraft-review.tsv#L19) · [Installed row](../joins/filmcraft.tsv#L48)

```text
case: 180-degree shutter and panorama dot moving 16 px per frame along a reference path, with separate longitude and pole crossing fixtures and a fixed grid => streak follows the fast supersampled arc at each crossing including the pole half-turn, centroid error at most 1 px, at least 90% of streak energy within 1 px of its arc, no gap over 1 px, grid within 0.01 linear sample value of the center frame; case: same center frames, paths, grid and shutter but move the neighboring dots to give 8 px per frame => streak follows the shorter supersampled arc at each crossing with the same pole, centroid, energy, gap and grid bounds; case: fast sequence with shutter zero => picture equals the center frame; case: fast sequence missing a required neighbor at nonzero shutter => out-of-range refusal; null: no streak, isolated copies of neighboring dots, or a fixed streak follows the wrong arc on the slow sequence.
```

### GC024 · Correlated sampling

Add interior settings with both signs. A sign-only sampler gives correlations of +1 and −1 on those settings and misses the expected bands. Each correlation is dimensionless. Hypothesis. [RA](RA-records-adjudication.md#L18) · [Installed row](../joins/gridcraft.tsv#L8)

```text
case: fixed seed and recalc instant, nonconstant first column z, rho +1, then replay at the same seed and instant => row sums 2z and identical replay; case: same seed and instant with rho -1, then replay => zero row sums and identical replay; case: same seed and instant, rho +0.5, 10000 pairs, then replay => nonconstant columns, Pearson correlation in [0.45, 0.55] and identical replay; case: same seed and instant, rho -0.5, 10000 pairs, then replay => nonconstant columns, Pearson correlation in [-0.55, -0.45] and identical replay; case: same instant, rho +0.5 and a different seed => first column differs from the fixed-seed rho +0.5 run; null: the spill is absent or the interior settings yield correlations outside their bands.
```

### GC035 · Specification limits and process limits

Hold σ at 1 while widening the specification range. The dimensionless Cp changes from 1 to 1.5 while the upper control line stays at 8. The `1/σ` shortcut returns 1 both times. Hypothesis. [RG2](RG2-records-review.md#L42) · [Installed row](../joins/gridcraft.tsv#L18)

```text
case: process mean 5 and sigma 1, specification limits [2,8], test observation 9, host-placed chart => Cp = 1, upper control line 8 and observation 9 flagged; case: same process, limits and chart with test observation 7 => Cp = 1, upper control line 8 and observation 7 clear; case: same process and observation 9 with limits widened to [2,11] => Cp = 1.5, upper control line still 8 and observation 9 flagged; case: same widened limits and observation with sigma raised to 2 => Cp = 0.75, upper control line 11 and observation 9 clear; null: no Cp or flag appears, or Cp stays at 1 as the specification limits widen at fixed sigma.
```

## False passes

All three cells below pass `xtask joins` in scratch copies with `partial+converted`. Measured. The named wrong behavior comes from the assertions and reviewer evidence. Hypothesis.

GC024 changes a real input and expects two genuinely different outputs. The sign-only sampler still passes. [RG2](RG2-records-review.md#L47)

```text
case: fixed seed and instant with rho +1 => seeded pair z,z with row sum 2z and exact replay; case: same seed and instant with rho -1 => seeded pair z,-z with row sum zero and exact replay; null: the spill is absent or the second column never changes sign.
```

PR046 can use a different refusal outcome as its second case. A plugin that handles the bracket but always renders x = 23 px still passes. [RF1](RF1-filmcraft-review.md#L12)

```text
case: reverse source tick 103 and PTS 100 and 112 with dots at x = 20 and 32 px => dot at x = 23 px within 0.25 px; case: same source tick with upper PTS absent => OutOfRange; null: the only rendered dot stays at x = 20 or 32 px.
```

PR024 can describe the same burned output two ways. A plugin that always writes A and B still passes. A plugin with a table keyed by the exact two known file payloads can also pass the corrected fixture without parsing subtitle cues. Independently chosen payloads with a reference check would exercise the parsing claim. [RF2](RF2-filmcraft-review.md#L57)

```text
case: picked file with A and B => A, B, blank; case: picked file with C and D => first frame A, second frame B, third frame blank; null: the burn reads X, Y, blank.
```

## Verification

- Measured on 2026-12-13 UTC from `plugins-home`, with `--manifest-path tools/xtask/Cargo.toml`. `cargo fmt --check` and `cargo clippy -p xtask --all-targets -j 3 -- -D warnings` passed. `cargo nextest run -p xtask -j 3` passed 34 of 34 tests. Six CLI tests cover conversion, including the four requested cases. [Tests](../../../../tools/xtask/tests/joins.rs#L114)
- Measured. `xtask joins docs` passed before and after. `diff -u` returned 0 with empty output. Both reports cover 2,400 rows in 24 studies and contain 7,281 bytes. SHA-256 `c405713a09521b6d2f74abed6e6079146f7b29fae96e8fc00be71f775a16f73d`.
- Measured by 15:00:57 UTC. In a scratch join directory, the five pre-review cells passed with their plain status and failed after adding the suffix. All five rewrites and all three false-pass cells passed with the suffix. The installed join files were read only.
- Unverified. The expected host outputs and shortcut behavior were reasoned from the written fixtures. No app, guest, encoder, render or sampler acceptance test ran. Public evidence is inherited from the cited reviews. No public page was retrieved for this probe.
