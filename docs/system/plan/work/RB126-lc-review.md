# LC082 round 5 recomputation

Date: 2026-12-13 UTC. Candidate row hash from `xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates`: `4efbd76a85ff3da9`.

I independently checked the clear-level covering array, the History block indices and restore route, and the printed generator. The row and round-5 report agree on each checked figure.

## Clear levels

I transcribed the report's six ordinary levels m1–m3 and c1–c3, plus m4 and c4 for L512 (report.md:22–43). The probe checks every cross-factor value pair across item, pick, strength, exposure, orientation and crop. It finds all 60 pairs for six levels and all 70 for eight. Removing m1 makes the check fail; three pairs go missing: master × left pick, edited strength × Y crop, and −1 EV × half turn. This meets the falsifiable test from the brief.

The counts are consistent with the factor cardinalities: six binary factors yield 15 × 4 = 60 pairs; at L512 crop has three values, yielding ten binary-by-binary pairs (40) and five crop pairs (30), for 70 total.

## History indices and counterexample

After four commits, the latest index is `L = min(starting list length + 3, 199)`. The block is `L−4..=L`:

- Start length 1: `L=4`, block `0..=4`.
- Start length 197: `L=199`, block `195..=199`.
- Start length 200: `L=199`, block `195..=199`.

At capacity, the round-4 rule is a concrete counterexample: it requires the first previous cursor to be `Some(202)` from h0=199, while a correct capped host moves from 199 to `Some(198)`. Round 5 derives the block from L and passes that transition.

## Restore calls

The 20 restore destinations start after `history.next` at relative index 4, then follow the printed sequence `0,1,0,2,0,3,0,4,1,2,1,3,1,4,2,3,2,4,3,4`. The probe counts 20 distinct directed jumps, covering every ordered pair of the five steps, and prints their absolute distances:

`[4, 1, 1, 2, 2, 3, 3, 4, 3, 1, 1, 2, 2, 3, 2, 1, 1, 2, 1, 1]`

Thus distances 1 through 4 occur in both directions and the final restore lands at L.

## Generator replay and restart counts

I implemented the report's u64 generator, wrapping increment, splitmix64 finalizer, modulo indexing, and Fisher–Yates permutation rule. Seeds 1401 and 1402 reproduce both printed salts and their strength, dy, order and restart values. The probe also recomputes the restart counts across all eight seeds: `[2, 5, 2, 0, 5, 8, 0, 6]`.

## Probe

The dependency-free Rust source is `/home/ash/.cache/rb126-1213/src/main.rs`, SHA-256 `c39fca34387ffa9ba2802f56fd04beb80bd917ea3f8c54935b742911527a2a37`. Build artifacts and `TMPDIR` are also under `/home/ash/.cache/rb126-1213/`.

Command:

```sh
TMPDIR=/home/ash/.cache/rb126-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb126-1213/target \
cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb126-1213/Cargo.toml
```

Output:

```text
history start_len=1 latest L=4; block indices=0..=4
history start_len=197 latest L=199; block indices=195..=199
history start_len=200 latest L=199; block indices=195..=199
cap counterexample: round4 previous expected=202, correct host cursor=198; round5 block=195..=199
restore calls=20 distances=[4, 1, 1, 2, 2, 3, 3, 4, 3, 1, 1, 2, 2, 3, 2, 1, 1, 2, 1, 1]
seed 1401 salts=604d77009c9b2fcc,45a8d26c21154ea6
seed 1401 restarts=2 strengths=[747, 843, 917] dy=1 order=[3, 5, 4, 2, 0, 1]
seed 1402 salts=d516109fbc34ae7f,fae4b84c10ea35c8
seed 1402 restarts=5 strengths=[732, 822, 907] dy=3 order=[1, 5, 3, 4, 2, 0]
seed 1403 restarts=2 strengths=[762, 832, 908] dy=3 order=[3, 1, 5, 4, 2, 0]
seed 1404 restarts=0 strengths=[757, 842, 932] dy=-2 order=[0, 5, 2, 4, 3, 1]
seed 1405 restarts=5 strengths=[747, 838, 908] dy=-3 order=[0, 5, 3, 4, 2, 1]
seed 1406 restarts=8 strengths=[743, 842, 903] dy=3 order=[3, 1, 2, 5, 4, 0]
seed 1407 restarts=0 strengths=[732, 837, 908] dy=3 order=[4, 5, 1, 2, 3, 0]
seed 1408 restarts=6 strengths=[762, 812, 912] dy=-2 order=[2, 4, 5, 3, 0, 1]
clear coverage: 6 levels=60 value pairs; 8 levels=70 value pairs; removing m1 missing=[(0, 0, 1, 0), (2, 1, 5, 1), (3, 1, 4, 1)]
```

## Limits

This bounded recomputation does not verify the full-plane admission margins for all 14 clear states, or live host, plugin, cache, renderer or delivery behavior. The round-5 report explicitly lists these as unverified (report.md:199). They are limits of this review, not mismatches in the recomputed figures.

Verdict LC082: accept 4efbd76a85ff3da9
