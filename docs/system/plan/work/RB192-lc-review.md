# RB192 · LC082 round 9 recomputation

Checked 2026-12-13 22:52 UTC. I read the proposed LC082 row at `docs/system/plan/work/P14-lightcraft-gates/lightcraft.tsv:83` before the committed Round 9 report. The required `xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates` command printed `3af67a0a25465ede`, matching `gates-lightcraft.tsv:2`. A TSV diff against `docs/system/plan/joins/lightcraft.tsv` shows one changed line: LC082. Its row ID is retained.

## Recomputed

I wrote a dependency-free Rust probe under `~/.cache/rb192-1213/` and built it offline with `-j 3`. The source SHA-256 is `17082730a20acfdf7b3b40ffa01984cdb4b3336d83e40593ffc8653a8eafd347`. The run log is `~/.cache/rb192-1213/replay.log`. It prints each generator word through the admitted permutation attempt for seeds 1401 and 1402 before comparing values.

Command: `TMPDIR=/home/ash/.cache/rb192-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb192-1213/target cargo run --manifest-path /home/ash/.cache/rb192-1213/Cargo.toml --offline -j 3 --release`.

Both draws reproduce from the report's SplitMix64 specification. Seed 1401 gives salts `604d77009c9b2fcc`, `45a8d26c21154ea6`; strengths 747, 843, 917; d=1; permutation `[3,5,4,2,0,1]`; and two permutation restarts. Seed 1402 gives salts `d516109fbc34ae7f`, `fae4b84c10ea35c8`; strengths 732, 822, 907; d=3; permutation `[1,5,3,4,2,0]`; and five restarts. The probe confirms distinct salts, membership in the three discrete strength ranges, legal d values and an eligible final History class. The report's admission sequence keeps the mask controls after admission and bases admission on legal inputs and reference predicates (Round 9 report, `Replay and comparison`; Round 8 report, `Admission order`).

The new matrix count reproduces: `2 × (16+2) × 2 × 13 × 16 = 14,976` first deliveries per draw, split into 13,312 wide and 1,664 tight; and `2 × (16+2) × 2 × 2 × 16 = 2,304` secondary F-record deliveries. Adding the inherited 3,648 first deliveries gives 18,624 per draw and 148,992 across eight. The secondary count totals 2,760 per draw and 22,080 across eight. The 16 masks are enumerated as `0..15` for each arm.

For the named RB172 mixed-residence exposure host, the new roots supply 64 eligible exposures per draw (512 across eight); removing those roots supplies zero. The Round 9 ablation therefore reproduces the stated fail/pass count: the host fails all eight draws with the new roots and passes all eight when removed. I did not independently recompute the reported minimum C gap of 0.421754867.

I computed the pinned inversion's exact f32 source-sample result for the report's seed-1401 A pick with the right base at strengths 0.747, 0.843 and 0.917. The RGB words are respectively `be0f6c8b bd3f3b64 3d3f3b64`, `be21db23 bd57ced9 3d57ced9`, and `be301062 bd6ac083 3d6ac083`, with alpha 1. These match the report's first two block rows; the third draw strength is checked against the pinned formula, not a separately printed table row. Cache-residence masks do not enter that oracle, so this sample result is the same for every mask when its legal recipe and input are unchanged.

Three round-8 figures also reproduce: the inherited schedule arithmetic is 3,648 first deliveries per draw and 29,184 over eight; 17 wide paths produce 68 deliveries per class-position and two tight paths produce 8; and the tight crop tick vector is `[-25769803776,-17179869184,-8589934592,0,8589934592,25769803776]` for the six admitted d values. These agree with the round-8 report and RB173's recomputation.

## Limits

I did not rebuild the complete whole-plane C model for every mask, independently verify the Round 9 minimum-gap table or every reference-based admission predicate, or execute the app, runner, Wasm guest, cache reads, recorder or actual first deliveries. The round-9 report labels candidate execution and timings unverified. Its remaining whole-plane values and its inherited byte-for-byte regression are therefore not independent results from this review. These are limits of this bounded recomputation, not observed mismatches.

Verdict LC082: accept 3af67a0a25465ede
