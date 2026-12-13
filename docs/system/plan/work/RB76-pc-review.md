# RB76 · PC035 independent recomputation

Reviewed 2026-12-13 19:58 UTC. I read `RULES.md` and `AGENTS.md`, then PC035 before the round 4 report. `xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates` prints `7543151c1033c821`.

## Recomputed

I wrote a dependency-free Rust probe at `/home/ash/.cache/rb76-1213/src/main.rs` from the row’s SplitMix64 draw rules and repair equation before opening the writer’s report. Command:

```text
TMPDIR=/home/ash/.cache/rb76-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb76-1213/target cargo run --manifest-path /home/ash/.cache/rb76-1213/Cargo.toml --offline -j 3 -- 1213 2 1214 3
```

Output:

```text
draw=1 seed=1213 salt=680021562 levels=3e16d814/3f526a5d states=[s=3f1ba5e3,o=3f2b851f,e=[256, 256, 256];s=3f5e353f,o=3f19999a,e=[258, 254, 258];s=3f245a1d,o=3f666666,e=[252, 260, 260]] order=[5, 4, 3, 2, 1, 0]
  f_D=0.607999980 f_L=0.500705866 repair_low_D=-0.249981445313 repair_low_L=-0.249984719670 repair_high_D=1.249981445313 repair_high_L=1.249984719670
  cap[-0.20,1.20] low/high errors D/L=0.04998145/0.04998472 and 0.04998145/0.04998472; cap[-0.2499,1.2499] low/high errors D/L=0.00008145/0.00008472 and 0.00008145/0.00008472
  strip_byte_counts=(1001088, 114048) associated_endpoint_RGB=-0.225490196 expected=endpoint×alpha=-0.225490196 bare_endpoint_comparison_rejected=true
  row_reference_passes_both_crosses=true one_sided_low_cap_rejected_with_low_cross=true passes_if_low_removed=true one_sided_high_cap_rejected_with_high_cross=true passes_if_high_removed=true min_cross_axis_separation_px=32 min_cross_to_walk_band_gap_px=26 translated_gap_px=25 PASS=true
draw=2 seed=1214 salt=1357646868 levels=3e06703e/3f5d1a3a states=[s=3f283127,o=3f4f5c29,e=[256, 256, 256];s=3f3f3b64,o=3f400000,e=[253, 255, 253];s=3f516873,o=3f1c28f6,e=[252, 252, 252]] order=[2, 3, 5, 0, 1, 4]
  f_D=0.657000005 f_L=0.541058828 repair_low_D=-0.249979949951 repair_low_L=-0.249983488195 repair_high_D=1.249979949951 repair_high_L=1.249983488195
  cap[-0.20,1.20] low/high errors D/L=0.04997995/0.04998349 and 0.04997995/0.04998349; cap[-0.2499,1.2499] low/high errors D/L=0.00007995/0.00008349 and 0.00007995/0.00008349
  strip_byte_counts=(1001088, 114048) associated_endpoint_RGB=-0.225490196 expected=endpoint×alpha=-0.225490196 bare_endpoint_comparison_rejected=true
  row_reference_passes_both_crosses=true one_sided_low_cap_rejected_with_low_cross=true passes_if_low_removed=true one_sided_high_cap_rejected_with_high_cross=true passes_if_high_removed=true min_cross_axis_separation_px=32 min_cross_to_walk_band_gap_px=26 translated_gap_px=25 PASS=true
ALL_CHECKS_PASS=true
```

The salts, f32 level bits, all three state tuples and orders match report `values` for seeds 1213/attempt 2 and 1214/attempt 3. Both draws replay; no discrepancy found. The lower and upper repair returns are `J(f)` and remain inside the endpoints by `f×2⁻¹⁵`. The two named changed-sample caps miss by the required margins on D and L. The row’s endpoint rule is feasible: at final alpha `230/255`, associated RGB is endpoint × alpha (`−0.225490196` for the lower endpoint); comparing that value with bare `−0.25` would reject the correct result.

The strip arithmetic also reproduces: `237×264×16 = 1,001,088` bytes, `27×264×16 = 114,048` bytes, offsets `[8, 1,001,096]`, and end offset `1,115,144`. This verifies the row arithmetic and the report’s stated `tiff 0.11.3` source derivation; I did not run the PhotoCraft writer to observe a file.

## Cross isolation and scope

Across the row’s walk band edges 252–260 px, every cross remains separate from the band. The closest is the (224,224) repair cross: its axial neighbor at x=225 leaves 26 px to the earliest band edge; the +1 px translated case leaves 25 px. Transposition exchanges axes with the same margins. Cross centres are separated by at least 32 px, and the four lit edge impulses at x=0/263, y=128 do not touch a cross. The one-sided cap ablations show why both new crosses are needed: a low-only cap is caught by the low cross and can pass if that cross is omitted; the high-only case is symmetric. The specified row passes with both crosses.

The four added seams are justified by this case: PC-03 distinguishes the pixel target from masks/selections, PC-04 records edits and undo state, PC-08 replaces embedded contents while retaining placement identity, and PC-19 supplies the checked Normal opacity mix. Those seam responsibilities and pinned symbols are listed in `docs/system/plan/joins/seams.tsv`.

## Limits and verdict

I independently recomputed the two draws and named numeric counterexamples above, not the writer’s complete 359-mode suite. The round 4 report says the reference passed 16/16 axis replays and that its named cap, associated-endpoint, and TIFF mutations had the reported exits; I did not rerun those fixtures. No PhotoCraft app, Wasm guest, history/cache handoff, TIFF writer/importer, or publication path ran here, so those runtime observables remain unverified. The report also identifies the tile-corner near-tolerance witness and runner observables as open/uncredited; this verdict covers the stated PC-R1 row and its named counterexamples.

Verdict PC035: accept 7543151c1033c821
