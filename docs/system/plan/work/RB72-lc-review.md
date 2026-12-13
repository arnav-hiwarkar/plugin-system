# RB72 · LC082 independent recomputation

Recorded 2026-12-13 20:00 UTC. I read the LC082 row before the round-2 report and built a dependency-free Rust probe from its plate and sample formulas. The installed join command prints `7d2306302b60d371` for LC082, matching the proposed TSV row and gate manifest.

## Signed input replay

The probe is in `/home/ash/.cache/rb72-1213/`. It replays both salts for each of the eight printed draws on all nine grid definitions. The complete output is `cargo-run.log`; the probe source is `src/main.rs`. The build and run command was:

```sh
TMPDIR=/home/ash/.cache/rb72-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb72-1213/target \
cargo run --release -j 3 --offline \
  --manifest-path /home/ash/.cache/rb72-1213/Cargo.toml -- \
  6939333445358923724 5019493146557763238 \
  15354478257809698431 18078777441012823496 \
  18257199826964549687 17947108123999954884 \
  5278023633043237679 10752182371173229080 \
  7494783966242916355 3556703801485843619 \
  3450299016914965066 15971721114686781581 \
  15163747823131125780 17218733215495592270 \
  2058927459792275528 13328903194287076158
```

It exited 0. The replay emitted 16 salt sections × nine grids and ended:

```text
checks salts=16 grids=9 dead_zone=2592 quant=2592 sub003=234 min_dead_zone_delta=0.003773466 min_quant_delta=0.002924826 hard_example=Some((0, "G128", 3, 1, 519, 195, 0.0099669695, 0.007445326))
```

The first printed grid also matches the report's draw-1401 fixture: at G128 sample `(519,195)`, F0 green P is `0.0099669695`; with strength `0.747`, zeroing that component changes R by `0.007445326`. That value is below `0.03`, so a guest that zeros only magnitudes below `0.03` still fails by far more than the `0.00002` admission threshold. This is the concrete witness for the hard counterexample.

The fixed `−0.0625` and `+0.0625` blocks catch zeroing below `0.125`; both are checked in each channel. The salt-driven blocks are off the 1/64 grid. Across all eight draws, both plate salts, nine grid configurations, both signed blocks, RGB and all three printed strengths, every `0.125`-zero and 1/64-rounding comparison exceeded `0.00002`. The minimum observed deltas were `0.003773466` and `0.002924826` respectively. F0/F1 salts, the nine source/output-size mappings and the sampled P/R values in the report reproduce in this probe. The green sample above is the answer for the narrower `0.03` dead zone.

As a falsifiability check, I built a scratch copy with the row's four signed-block overrides removed. It exited 101 at the `dead_delta > 0.00002` assertion on G128, as required. That variant and output are under `/home/ash/.cache/rb72-1213/no-witness/`.

## History and source-tier checks

The requested History cursor states match the pinned LightCraft code. At `plugins-lightcraft@97d2fe48064c:crates/engine/src/cmd/develop.rs`, `history.restore` routes to `go_to_history_step`; that function loads the saved step and sets cursor to `Some(i)` only when later steps remain. With two steps, index 0 yields `Some(0)` and index 1 yields `None`, while both steps remain listed. This supports the row's expected states. The report's history fault is a model check; it does not establish the native reopen and restore path, which remains subject to `obs.native_state@1` and `obs.first_delivery@1`.

The crop tier sequence is consistent with the pinned source chooser. The baseline 512 px request needs a 512 px source. The half-width tight crop needs 1024 px, which moves the chooser from Thumb to Preview; restoring the baseline returns to Thumb. The row's separate pixel edits also target the right pick coordinates: Thumb maps the normalized pick to original `(771,9)` (copy offset +1536 in x), while Preview and Full map it to `(768,6)` (copy offset +1536). Thus the `(a+3,9)` and `(a,6)` rewrites isolate Thumb from Preview/Full as claimed. The report's printed narrow-crop row margins exceed 1.17, leaving ample separation over the `0.00002` admission margin.

RB51's vertical unit is corrected: a half-height crop rendered in `w/16` rows has `8/w` normalized height per output row, so `8d/w` moves exactly `d` output rows. My replay focused on the small-input arithmetic, not full output-plane recomputation for every edit walk.

## Named faults and limits

The round-2 `faults.log` has 34 entries, each with exit status 1; the inherited matrix log has 136 of 136 reported failures over eight draws. My independent probe confirms the signed zeroing and 1/64-rounding faults and reproduces the source-tier geometry. I did not independently rerun the remaining state, cache, codec, metadata and application-model fault variants. The report identifies saved-history, disk-origin and Add as state models, not native execution proofs.

I did not run the live adapter, recorder, CPU/Wasm pipeline, cache paths, PNG writer, catalogue reopen or UI presentation. LC082 correctly withholds those claims until the recorder digest and named runner observables are bound and verified. The row is feasible as a test contract; the model evidence does not itself grant runtime credit.

Verdict LC082: accept 7d2306302b60d371
