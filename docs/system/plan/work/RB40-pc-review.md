# RB40 · Independent PhotoCraft PC035 recomputation

**13 December 2026 UTC · P5/PC-R1.** I reviewed the round 2 row before opening P11's report. `xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates` returned `def0deee96229f14`, matching the proposed manifest. The row includes the current status-row X67 obligations, including amendments (10)–(13). RB29's clamp, dirty-strip and canvas-space faults now have explicit discriminators. RB30's missing obligations and incomplete draw listing are addressed.

## Independent replay

I wrote a dependency-free Rust probe from the row at `~/.cache/rb40-1213/src/main.rs`. It reconstructs full 264×264 F32 plates from the printed salt and level bits, then uses the printed tuples for seeds 1213 and 1214. It checks all 192 subset transitions and the 12 branch comparisons for each draw. For isolated geometry it checks all six covering states, six signed offsets, and both dense rows. This is a replay of the printed values; I did not independently rerun the draw generator or regenerate the remaining six seeds.

Command:

```sh
cd ~/.cache/rb40-1213
cargo run --release --offline -j 3 -- 1213 1214
```

Probe output:

```text
seed=1213 attempt=2 salt=680021562 levels=3e16d814,3f526a5d order=["M", "K", "S", "o", "s", "P"]
tuple0: P0 s=3f1ba5e3 o=3f2b851f edges=[256, 256, 256]
tuple1: P1 s=3f5e353f o=3f19999a edges=[258, 254, 258]
tuple2: P2 s=3f245a1d o=3f666666 edges=[252, 260, 260]
admission transitions=192 min whole-plane delta=0.018069922924 branch_min=0.008661329746; covering states=6 bands=432 min crossed-band delta=0.005025938153; cross outputs negative=-0.187411770 high=1.187411785; clamp full-plane error=0.064002626 dirty fault failures=12/12 translated stale-column delta=0.019871235
seed=1214 attempt=3 salt=1357646868 levels=3e06703e,3f5d1a3a order=["o", "S", "M", "P", "s", "K"]
tuple0: P0 s=3f283127 o=3f4f5c29 edges=[256, 256, 256]
tuple1: P1 s=3f3f3b64 o=3f400000 edges=[253, 255, 253]
tuple2: P2 s=3f516873 o=3f1c28f6 edges=[252, 252, 252]
admission transitions=192 min whole-plane delta=0.015174530447 branch_min=0.023830324411; covering states=6 bands=432 min crossed-band delta=0.008331477642; cross outputs negative=-0.182367653 high=1.182367682; clamp full-plane error=0.086136319 dirty fault failures=12/12 translated stale-column delta=0.023429029
```

Seed 1213's minimum across subset and branch comparisons is `0.008661329746`, matching P11's reported `0.00866133`. Its crossed-band minimum is `0.005025938153`, matching the reported `0.00502593`. Seed 1214 also clears the `0.00002` transition and band margins. The negative and high straight guest returns remain outside `[0,1]` after F32 storage by over `0.18`; the associated full-plane clamp errors are over `0.064`. The dirty-strip fault fails on all 12 trigger moves in the two K/M covering states. The translated +1 px layer followed by the +1 px selection move changes the stale column by over `0.019`.

The seed 1213 clamp error I computed (`0.064002626`) is below P11's stated lower bound of `0.06838` for final L. I could not reconcile that numerical difference from the printed report summary. It does not change the discriminator: the clamp still differs from reference by more than three thousand times tolerance. My 192-transition minimum is `0.0180699`; including the branch comparisons gives the reported `0.00866133` minimum.

The out-of-range guard is falsifiable. The probe accepts `--omit-negative`, which removes the negative cross from plate generation. This command exited 101 at the explicit witness assertion:

```sh
cargo run --release --offline -j 3 -- 1213 --omit-negative
```

```text
thread 'main' panicked at src/main.rs:58:148:
missing out-of-range witness
```

## Product and seam review

The bounded repair uses supplied pixels and selection coverage, so the row's `raster.effect`, `Coverage::Selection`, `plan`, `g.kernel` and registered `Raster::kernels` path is justified. Permission `none` fits this fixture. PC-03 is needed to keep the chosen Pixels target; PC-04 is needed for apply, Undo and Redo; PC-08 is needed for the embedded source replacement that invalidates the live placement. PC-19 describes the checked opacity mix required by L. At the pinned host revision the smart-filter route currently calls `blend_surfaces` in `crates/engine-core/src/cmd/smart_cmds/rendering.rs:228`, while `crates/compose/src/smart_mix.rs:82` defines the helper but is not called there. The row makes use of PC-19 part of the proposed implementation, so this is a change to that route, not evidence of an existing call. The product needs one correct opacity stage; the proposed helper is a valid seam for it.

The source paths agree with the proposed checks: `target_of` is in `crates/engine-core/src/cmd/channel_cmds/targeting.rs:37`; history-wrapped edits enter `edit_with` at `crates/engine-core/src/session/execute.rs:291`; `replace_contents_bytes` is in `crates/engine-core/src/cmd/smart_cmds/contents.rs:112`. These are source observations at `plugins-photocraft@6f2c920b2f23`, not runtime proofs.

## Limits and summary

The independent probe replayed two of eight printed draws. It did not replay seeds 1215–1220, transpose the fixtures, verify the printed SHA-256 input hashes, run a Wasm guest or PhotoCraft, exercise native history/cache/receipt behavior, or encode and decode a TIFF. The TIFF source trace remains paper evidence. No application build was run.

One report was written. Two draws passed the recomputed admission checks; the three named wrong implementations failed. The seed is feasible on the replays. The clamp-error summary discrepancy remains unresolved, and the host and TIFF paths remain unverified.

Verdict PC035: accept def0deee96229f14
