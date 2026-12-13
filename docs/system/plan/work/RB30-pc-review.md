# RB30 · PhotoCraft PC035 review

Row hash from the required `xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates`: `51875d2edb7c58bb`.

## Findings

1. **Reject: the row omits current X67 requirements (10) and (11).** The current status-row rule in `docs/system/plan/joins/README.md:41` and X67 in `docs/system/plan/LEDGER.md:417` require isolated small moves from five covering-array states, out-of-range plate values, and an explicit credited input range. PC035 tests those moves only from the mixed baseline and defines only in-range inputs. A verifier following the row cannot execute the two omitted obligations. This is a gate failure even though the mixed baseline witness is feasible.

2. **Reject: the replay evidence is incomplete for eight draws.** The row requires eight independently admitted draws and recorded values, and X67 requires the report witness to list every drawn value. `P11-photocraft-gates/report.md` says seeds 1213–1220 passed, but gives the complete tuple and input hashes only for 1213. I could independently replay that tuple; the other seven are unverified from the report. The row also does not define a PRNG for choosing the salt/levels, strengths, opacities, edge positions or class permutation. Recording values makes an individual run inspectable, but does not specify how an independent runner reproduces the admitted draw process.

3. **No hard-counterexample failure found for the supplied tuple.** The selection edge moves change every crossed column at both dense rows in both directions. My probe also checked K and M edges. All observed per-column changes exceed the `2e-5` admission threshold. The input edge move is asserted by the probe, so dropping it causes a failing assertion.

## Independent probe

I wrote a dependency-free Rust probe from the row before opening `report.md` or the writer's cache. It generates the plate and independent four-neighbour reference from the row's recurrence, computes the 192 subset transitions and 12 branch comparisons, checks edge bands on rows 3 and 259, and compares four wrong implementations. The probe is at `~/.cache/rb30-1213/src/main.rs`.

Command, run from `~/.cache/rb30-1213/`:

```text
cargo build --offline -j 3 && target/debug/rb30-probe
```

Output:

```text
admission comparisons: 204; subset minimum max-channel delta: 0.018069863319397; branch minimum: 0.008661270141602
stale baseline blended plane vs M edit: 0.411612660
fault binary-selection: max delta 0.037061751
fault double-selection: max delta 0.030521393
fault strength-0.01: max delta 0.000568926
fault strength-0.005: max delta 0.000568926
edge M style 0: 24 band probes; minimum per-column max delta 0.180470824
edge M style 1: 24 band probes; minimum per-column max delta 0.383500516
edge M style 2: 36 band probes; minimum per-column max delta 0.192502216
edge K style 0: 24 band probes; minimum per-column max delta 0.028435506
edge K style 1: 24 band probes; minimum per-column max delta 0.072510548
edge K style 2: 36 band probes; minimum per-column max delta 0.036397450
edge S style 0: 24 band probes; minimum per-column max delta 0.036018305
edge S style 1: 24 band probes; minimum per-column max delta 0.065604776
edge S style 2: 36 band probes; minimum per-column max delta 0.032931022
reference outputs: 69696 pixels; baseline checksum sample [0.1783149540424347, 0.09608512371778488, 0.23044410347938538, 0.45098039507865906]
```

The 204 count matches the row's 192 subset edges plus 12 branch checks. The minimum branch delta differs from the report's `0.008661333386819736` by about `6.3e-8`; both are well above `2e-5`, consistent with the probe's explicit f32 stage rounding. The baseline sample agrees with the report's rounded sample. Binary selection, double selection and strength rounding each fail by more than the `1e-5` channel tolerance. The stale blended plane also fails on an isolated M move.

## Other checks

- The requested seams fit the product. PC-03 covers explicit Pixels/Mask targeting and the changed-target refusal; PC-04 covers atomic edits and history; PC-08 is exercised by the source replacement in the cache walk; PC-19 covers the native smart-filter opacity mix. These symbols and risks are in `docs/system/plan/joins/seams.tsv:516–532` at PhotoCraft `6f2c920b2f23`.
- The declared `Coverage::Selection`, `plan`, and `Raster::kernels` are documented in `docs/system/sdk.md:1192`, `docs/system/compute.md:252`, and `docs/system/compute.md:865`. I found no missing operation or permission requirement for the stated supplied-input Wasm path; host edits and publication remain host actions.
- I did not verify the transposed replay, the remaining seven draws, actual guest capture/receipts, PhotoCraft history behavior, TIFF encoding/decoding, or the app's real render path. Those are still paper obligations, not measured results.

Verdict PC035: reject 51875d2edb7c58bb
