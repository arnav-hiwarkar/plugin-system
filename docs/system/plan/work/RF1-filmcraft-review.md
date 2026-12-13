# RF1 blind review of the FilmCraft join

**Reject the rewrite at `034c16855c06`.** All 10 random rows admit a concrete shortcut that passes their written acceptance check. The run's threshold is 2 wrong rows out of 10. FilmCraft's first host proof after EffectCraft needs acceptance checks that vary the inputs each operation claims to use. The [worksheet](RF1-filmcraft-review.tsv) records the 20 verdicts, a shortcut for each, and proposed replacement cells.

| Sample | Correct | Doubtful | Wrong |
|---|---:|---:|---:|
| Weak | 0 | 0 | 10 |
| Random | 0 | 0 | 10 |

## Hard counterexample

PR046 can call the real `temporal.around`, refuse when the upper PTS is absent and always output the same frame with a dot at x=23 px on success. That frame satisfies the only successful pixel assertion. The bracket, weight and refusal can all be genuine while the image is constant. The replacement tests two different source times inside one bracket and changes one bracket image while holding the timestamps fixed. The source calculation uses the pinned reverse minus-one rule in native ticks. Hypothesis from the written test and source. [Installed test](../joins/filmcraft.tsv#L47) · [SDK bracket](../../sdk.md#L1053) · [FilmCraft clock contract](../../apps/filmcraft.md#L393)

PR064 makes the same gap visible in the random sample. A procedural wipe can respect direction and progress with hardcoded red and blue pictures. Change one endpoint's contents and alpha at the same progress to expose it. PR081's gate can remove every sample after a direct impulse and still meet the tail bound. Add a quiet direct signal inside the tail window and require its preservation. Hypotheses. [PR064](../joins/filmcraft.tsv#L64) · [PR081](../joins/filmcraft.tsv#L81)

## Contract and seam checks

- The review uses class **a** for each verdict because the worksheet names a material input or route the cheapest wrong plugin can skip. Each example can use the real host gate for refusals. The positive check still accepts its shortcut. [Join review protocol](../joins/README.md#L18)
- All seven versioned extensions used by the sample have FilmCraft entries and applicable kinds in §3.2. These are `temporal@1`, `layers@1`, `outputs@1`, `inference@1`, `nest@1`, `anim@1` and `clip@1`. The PR057 and PR063 positives can use a granted same-clock image through `layers.layer`. The typed depth and third transition port remain refusals. PR079's model call belongs in the Job. Source. [Extension registry](../../kinds.md#L1736) · [FilmCraft offer plan](../../apps/filmcraft.md#L144) · [Audio boundary](../../apps/filmcraft.md#L628)
- PR031 has a preview offer ambiguity independent of its shortcut. The generic UI defines `PreviewSource::Child`. The FilmCraft plan lists `Placement`, `Entry` and `Stack` and explicitly excludes `Item` and `Plan`. The study proposes a `Placement` preview with a private output choice by child ID. The worksheet names that route and requires an offer before claiming the proof. Source. [Generic preview](../../ui.md#L663) · [FilmCraft preview](../../apps/filmcraft.md#L678) · [Study route](../../video/pr.tsv#L32)
- PR085's native source has a software 4444 encoder branch with alpha and a program audio path. A queue command needs scoped marker reads, `motion::Enqueue`, and a saved write destination. The joined `Streams` input belongs to a separate exporter proof. Those paths give no evidence for arbitrary isolated stems. Source. [FilmCraft delivery](../../apps/filmcraft.md#L540) · [Queue authority](../../permissions.md#L310) · [Native seams](../joins/seams.tsv#L493)
- All 36 distinct seam symbols cited by the sample occur in their listed files at `plugins-filmcraft@05825bc05f5a`. I read the blobs with `git --no-lazy-fetch show` and used the relevant native implementations for the worksheet's line references. Source. [Seam catalogue](../joins/seams.tsv#L469)

## Sample reproduction

The weak IDs are PR003, PR005, PR019, PR024, PR031, PR046, PR057, PR063, PR079 and PR085. I extracted PR085 from the ID column of W6's “Ten weakest rows” table before judging the join. I left its other columns unread. Excluding those IDs leaves 90 distinct IDs out of 100. I ranked the 90 by ascending hex SHA-256 of the UTF-8 string `RF:filmcraft:<id>` with no trailing newline. The worksheet includes the literal hash inputs and all 20 digests. Measured from the join at `034c16855c06` on 2026-12-13 UTC.

Run from the `plugins-home` root:

```sh
git --no-lazy-fetch show 034c16855c06:docs/system/plan/joins/filmcraft.tsv |
  cut -f1 |
  tail -n +2 |
  rg -v '^(PR003|PR005|PR019|PR024|PR031|PR046|PR057|PR063|PR079|PR085)$' |
  while IFS= read -r id; do
    input="RF:filmcraft:$id"
    hash=$(printf '%s' "$input" | sha256sum | cut -d ' ' -f1)
    printf '%s\t%s\n' "$hash" "$input"
  done |
  LC_ALL=C sort |
  head -n 10
```

The order must be PR010, PR040, PR064, PR081, PR059, PR012, PR015, PR047, PR060 and PR055.

## Unverified

- The verdicts and replacement cells are source-based hypotheses. I ran no plugin, host, model, render or writer acceptance test. Runtime selection notification payloads, private child preview dispatch, typed peer resolution at a cut, model execution and independently decoded alpha and sound remain unverified.
- Product workflow evidence is inherited from `video/pr.tsv` at `034c16855c06`. I did not reopen the linked public pages. Their URLs and prior access marks are in the study.
