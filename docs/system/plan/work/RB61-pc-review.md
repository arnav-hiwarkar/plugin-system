# RB61 · PC035 round 3 independent recomputation

## Verdict basis

I recomputed two complete printed draws from `report.md` lines 268–269 with a dependency-free Rust model built from the PC035 row. The row hash matches `3fec5ccf36d0c9fb` (`xtask joins docs --hash photocraft PC035 docs/system/plan/work/P11-photocraft-gates`). The seeded admission figures reproduce: draw 1213 has a minimum associated-C difference of 0.009228993 over 204 subset/branch comparisons, matching the report's 0.00922899 minimum; draw 1214 gives 0.015174533. The model also checks 216 mixed edge moves per draw across six covering states, three mask edges, six offsets and both axes. The smallest associated-C edge change is 0.012600571 for 1213 and 0.015062213 for 1214, both above 2e-5.

The row text places opaque endpoint crosses at (96,96) and (160,160), with the corresponding five samples fixed at -0.25 and 1.25. Both crosses are separate from the repair crosses, dense rows y=3 and y=259, and the moving edge bands in the base and +1 px translated states. Removing either cross separately makes the probe fail. The seed-1213 cap checks also reproduce: return caps [-0.24,1.24] and [-0.2499,1.2499] miss each credited endpoint by 0.01 and 0.00010002, respectively, both above the 1e-5 tolerance. These are decisive return checks before host mixing.

The row's later endpoint requirement is infeasible as written. It requires “the same endpoint” on final C, while its own compositor defines associated C as `(aM × RGB, aM)` and the endpoint cross has alpha 1 with M=230/255 in the mixed baseline. The reference therefore produces associated red -0.22549020 at the low endpoint and 1.12745098 at the high endpoint, with alpha 0.90196078. Its unassociated RGB remains exactly -0.25 and 1.25. If “same endpoint” means straight RGB after unassociation, that should be stated for final C and its later stages; if the comparison uses the row's required associated RGBA values, the reference fails. This conflicts with the general associated comparison rule in the same row, so the seed is not feasible under the literal test contract.

The RB40 reconciliation reproduces at the precision printed: `0.0843865 × 0.7584465 = 0.0640026456`, which rounds to `0.0640026`. The opaque-cross wording is present in the row.

## TIFF binding and controls

The row binds dimensions, photometric mode, sample layout and type, alpha representation, compression, predictor, planar layout, orientation, strips, ICC bytes, resolution, unit, metadata and Photoshop tags. The pinned reader source supports the report's stated resolution behavior: `decode.rs:300–311` converts unit 2 directly and unit 3 by 2.54; `flat.rs:1346–1349` adopts X dpi and warns on unequal values. Thus the row's 1 px/in and ResolutionUnit 3 controls should be refused by the stated 72 px/in and unit-2 checks. Source also confirms the flat import constructs an RGB F32 `Layer 0` with alpha and copies profile/metadata (`flat.rs:857–920,1319–1355`).

One consumed field is not bound to a value: `RowsPerStrip`. The pinned reader uses it to compute strip geometry and defaults it to image height when absent (`plugins-craft-libs@fe49a1892664`, `crates/image-codecs/src/codecs/tiff/decode.rs:524–532`). The row requires strip offsets and byte counts to cover 264 rows, but gives no expected RowsPerStrip value or presence rule. A file can vary that field while still covering the same rows and passing the described structural condition. The report says the pinned writer emits RowsPerStrip=237, which could be specified here. This leaves the “every field” binding incomplete.

These TIFF conclusions are source-level only. The writer report says its probe models TIFF tags and does not run the PhotoCraft writer, independent decoder or import. I did not run those components, so the two controls' actual end-to-end refusal remains unverified.

For the named faults, my probe independently reproduces both return-cap failures and both removed-cross failures. The 1 px/in and unit-3 TIFF controls are consistent with the pinned decoder's conversion path, but I did not independently execute those file mutations through PhotoCraft. The writer report's remaining fault outcomes are model results, not host executions.

## Seams

The four added seams are justified by the row's workflows: PC-03 guards the selected pixel target; PC-04 covers staged edit/history and Undo/Redo; PC-08 covers embedded source replacement used by the cache walk; PC-19 covers the one checked opacity mix. These match their PhotoCraft entries in `docs/system/plan/joins/seams.tsv:516–517,521,532`.

## Probe command and output

The probe is `/home/ash/.cache/rb61-1213/probe/src/main.rs`; its Cargo project has no dependencies. Scratch target and temporary directories are inside `/home/ash/.cache/rb61-1213/`.

```sh
TMPDIR=/home/ash/.cache/rb61-1213/cargo-tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb61-1213/cargo-target \
cargo build --offline -j 3 --release \
  --manifest-path /home/ash/.cache/rb61-1213/probe/Cargo.toml
/home/ash/.cache/rb61-1213/cargo-target/release/rb61-pc-recompute
/home/ash/.cache/rb61-1213/cargo-target/release/rb61-pc-recompute remove-low
/home/ash/.cache/rb61-1213/cargo-target/release/rb61-pc-recompute remove-high
```

The two removal invocations exited 1 as expected. Probe output:
Tuple strengths and opacities are printed as f32 bit patterns; edge coordinates are hexadecimal (`100` is 256 px).

```text
endpoint geometry: PASS; both required crosses present and disjoint from repair crosses, lit rows, and edge bands in base/+1x/+1y states
draw attempt=2 salt=680021562 levels=[3e16d814, 3f526a5d] values=[[0, 3f1ba5e3, 3f2b851f, 100, 100, 100], [1, 3f5e353f, 3f19999a, 102, fe, 102], [2, 3f245a1d, 3f666666, fc, 104, 104]] order=[5, 4, 3, 2, 1, 0]
admission comparisons=204 minimum associated-C delta=0.009228993; mixed edge transitions=216 across both axes minimum associated-C delta=0.012600571
endpoint guest return: low=-0.25000000, high=1.25000000; at baseline S=0.82352941, K=0.74509804, o=0.67000002, M=0.90196078
endpoint final C associated: low RGB=-0.22549020, alpha=0.90196078; high RGB=1.12745098, alpha=0.90196078; unassociated RGB remains -0.25 and 1.25
endpoint return cap errors: cap24=0.01000000; cap2499=0.00010002; tolerance=0.00001000
draw attempt=3 salt=1357646868 levels=[3e06703e, 3f5d1a3a] values=[[0, 3f283127, 3f4f5c29, 100, 100, 100], [1, 3f3f3b64, 3f400000, fd, ff, fd], [2, 3f516873, 3f1c28f6, fc, fc, fc]] order=[2, 3, 5, 0, 1, 4]
admission comparisons=204 minimum associated-C delta=0.015174533; mixed edge transitions=216 across both axes minimum associated-C delta=0.015062213
endpoint guest return: low=-0.25000000, high=1.25000000; at baseline S=0.82352941, K=0.74509804, o=0.81000000, M=0.90196078
endpoint final C associated: low RGB=-0.22549020, alpha=0.90196078; high RGB=1.12745098, alpha=0.90196078; unassociated RGB remains -0.25 and 1.25
endpoint return cap errors: cap24=0.01000000; cap2499=0.00010002; tolerance=0.00001000
RB40 reconciliation: 0.0843865 * 0.7584465 = 0.0640026456
endpoint geometry: FAIL: missing or incorrect endpoint cross
endpoint geometry: FAIL: missing or incorrect endpoint cross
```

## Summary

Changed: wrote this independent review. Recomputed two draws, 408 admission comparisons, 432 mixed edge transitions and both endpoint-removal falsifiers. The row hash and RB40 rounded figure match. Not verified: actual PhotoCraft TIFF writing/import, guest execution, history, cache receipts and publication. Findings: final associated-C endpoint requirement is infeasible as written; RowsPerStrip is not explicitly bound.

Verdict PC035: reject 3fec5ccf36d0c9fb
