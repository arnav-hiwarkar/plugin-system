# Repeating the scratch experiment

Copy this directory to an empty scratch folder and copy [cost.tsv](../cost.tsv) into that folder. Work there with the supplied lock and the wasm32-unknown-unknown target. Run offline with rustc 1.99.1 (58cf8f9c3) and matching Cargo. Cargo builds the dev dependencies. The final cargo rustc flags apply to the harness and native kernel only. To check the original data without collecting new trials, compile `summary.rs` and run the result in the scratch folder. The [hashes](SHA256SUMS) identify the original run. Native binaries depend on absolute paths and toolchain. Check the source and original TSV with `grep -vE 'guest.wasm|target/' SHA256SUMS | sha256sum -c -`.

```sh
set -e
export CARGO_TARGET_DIR="$PWD/target"
rustc --edition=2024 --target wasm32-unknown-unknown --crate-type=cdylib -O -C panic=abort -C no-vectorize-loops -C no-vectorize-slp -D warnings guest.rs -o guest.wasm
cargo rustc --offline --locked -j 2 -p glow-cost -- -O -C panic=abort -C no-vectorize-loops -C no-vectorize-slp -C debug-assertions=no -C overflow-checks=no -D warnings
rustc --edition 2024 -D warnings summary.rs
mkdir rerun
taskset -c 2 target/debug/glow-cost 1 > rerun/run1.tsv
taskset -c 2 target/debug/glow-cost 2 > rerun/run2.tsv
taskset -c 2 target/debug/glow-cost 3 > rerun/run3.tsv
cat rerun/run1.tsv rerun/run2.tsv rerun/run3.tsv > rerun/cost.tsv
cd rerun
../summary
cut -f1-4,12-13 cost.tsv > identity.tsv
cut -f1-4,12-13 ../cost.tsv | cmp - identity.tsv
```

The process number determines the synthetic tile seed. The first process includes the TSV header. summary.rs checks the order, row counts, digests, fuel activity, host kernel activity and phase totals. Each path uses the same source and sequence. Phase times are nanoseconds. Summary columns give the six phases, total, fuel and the sum of the three Wasm phases. Ratios are calculated within each triple. Keep the machine and run protocol with resulting numbers. A rerun will differ in timing.
