# K2 reviewer cell application

Decision-changing observation: 7 of 98 supplied corrected cells (7.1%) need a judgment. That is below the 25% threshold; X54's apply step remains mostly mechanical. Three in-scope wrong/doubtful rows have an em dash instead of a corrected cell (AC084, AC080, FG106); they were not counted or changed.

[Patched full join copies](K2-joins/) contain 19 study tables. The installed joins remain untouched. For every applied row, I compared it with the installed row: every difference is confined to a column named by its reviewer cell. Acceptance additions retained the existing `null:` outcome when the correction supplied only a test addition. Closed status values were recorded as `blocked`; the reviewer's reason remains in this report.

## Counts

`Columns changed` counts cells, not rows. The validator reported `repeated_nulls` = 0 for every study in the scratch copy.

| Study | Applied | Needs judgment | Columns changed |
|---|---:|---:|---|
| anicraft | 4 | 0 | acceptance 4, status 3 |
| cadcraft | 9 | 0 | acceptance 9 |
| craft-anything | 7 | 0 | acceptance 3, operations 4 |
| deckcraft | 0 | 2 | none |
| designcraft | 5 | 1 | acceptance 5 |
| figcraft | 3 | 0 | acceptance 3, status 2 |
| lightcraft | 1 | 0 | acceptance 1 |
| loopcraft | 8 | 0 | acceptance 6, operations 2 |
| materialcraft | 4 | 0 | acceptance 4, status 1 |
| notecraft | 6 | 1 | acceptance 6 |
| pdfcraft | 6 | 2 | acceptance 5, operations 1, scopes 1, status 1 |
| photocraft | 2 | 0 | acceptance 2 |
| solidcraft | 10 | 0 | acceptance 10 |
| solidcraft-fusion | 8 | 0 | acceptance 8 |
| soundcraft | 6 | 0 | acceptance 6 |
| stencilcraft | 2 | 0 | acceptance 1, operations 1 |
| texturecraft | 2 | 0 | acceptance 2, status 1 |
| vectorcraft | 1 | 0 | acceptance 1 |
| wordcraft | 7 | 1 | acceptance 5, operations 1, saved 1 |
| **Total** | **91** | **7** | **acceptance 79, operations 9, status 8, saved 1, scopes 1** |

## Needs judgment

- **NC119 (R6-rewrite-review.tsv:8):** “identify the offered typed image-size property or mark missing” does not say which API is offered. The operation cell is unchanged.
- **WC101 (R6-rewrite-review.tsv:30):** asks to name typed fragment and destination insertion calls without naming either call. The operation cell is unchanged.
- **DC006 (R6-rewrite-review.tsv:36):** the suggested names `text::ReadLinks` and `text::RefreshLinks` exist in sdk.md, but their capitalization fails the joins validator's lower-case operation-name rule. Lowercasing them would no longer match the documented names. The row is unchanged.
- **DK044 (R9-light-review.tsv:12):** `element.chart` is not defined in the SDK chapters, so the corrected operation cell fails validation. The row is unchanged.
- **DK074 (R9-light-review.tsv:3):** `slide.reuse` in the corrected operation cell is not defined in the SDK chapters. The row is unchanged pending a validator-valid operation mapping.
- **PD035 (R9-light-review.tsv:21) and PD113 (R9-light-review.tsv:17):** the corrected operation list includes `page::imposition`, which the validator does not recognize as an SDK operation. R9 identifies a PdfCraft writer binding gap, rather than a missing plan operation, but its cell cannot be represented as written in the operation grammar and pass validation. Both rows remain unchanged pending a validator-compatible binding representation. This leaves the reviewer’s “PdfCraft writer binding owed” distinction unresolved in the patched tables.

I found no hard counterexample among the applied blocked cells: the reviewer notes describe each blocked positive as requiring the absent feature and do not identify a supported local subset. This is a paper review, not a runtime check.

## Validation

Built a scratch tree under `~/.cache/k2-1213/docs`, preserving `docs/system` and the product inventory at `docs/redesign/apps`; swapped in the patched joins only. The validator exited 0:

```text
cargo run -q -j 3 --manifest-path tools/xtask/Cargo.toml -- joins /home/ash/.cache/k2-1213/docs
```

Summary rows for every study report `repeated_nulls` 0. The final validator transcript tail was:

```text
SO-83  1
SO-86  1
SO-87  1
SO-91  1
SO-93  1
SO-94  1
SO-98  1
ST-15  1
TC-14  1
VC-05  1
VC-22  1
WC-25  1
```

Unverified: no app behavior was run. This work verifies the reviewer-cell edits against the join schema and validator only.
