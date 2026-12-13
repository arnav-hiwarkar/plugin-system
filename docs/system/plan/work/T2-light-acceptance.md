# T2 · DeckCraft and PdfCraft light joins

## Deliverables and changed cells

The two output tables contain the full selected studies with the original header and 100 rows each. All 200 `acceptance` cells now state an end-to-end expected result and a `null:` do-nothing outcome. Positive control behavior is included in refusal cases so a do-nothing plugin cannot pass by simply avoiding the refused action. PDF redaction and mark checks use explicit page-coordinate fixtures. DK031 now requires inserted native slide content and a surviving link target after reopen; PD116 requires reciprocal marks and links after reopen.

In the `operations` cells, DK010 retains `missing:text.style`: API 4's style patch does not set proofing language. DK018 and PD158 drop `missing:text.replace`; DK019 and DK020 replace `missing:text.rewrite` with `text::rewriterange`. Their evidence cells cite the API definitions below. DK072 retains `missing:text.field`: SDK §5.17 defines `mailings::InsertFieldOp` for a mail-merge template slot, not arbitrary agenda fields.

The `evidence` cell for every row with `seams=none` now says `no host seam selected`. Only DK101 and PD143 retain selected host seams. Existing `paper` statuses are unchanged.

E1 product classification is recorded in evidence for these rows:

| Row | E1 classification |
|---|---|
| DK024 | Cited Marketplace listing is a Teams/Copilot app; PowerPoint product is separate. |
| DK029 | Cited Marketplace listing is a Teams app; SlideLizard's PowerPoint product is a separate desktop add-in. |
| DK082 | Cited Marketplace listing is a Teams app; PowerPoint integration is a separate desktop install. |
| DK048 | Power BI is first-party Microsoft, not a third-party extension. |
| DK085 | Actual ClassPoint product is a Windows PowerPoint desktop add-in; cited Marketplace listing returns 404. |
| DK091 | Pear Deck add-in is for PowerPoint on the web only. |

The three Teams-listing rows are flagged as not themselves PowerPoint add-ins. DK048 is separately flagged as first-party; DK085 and DK091 retain their E1 host/edition qualifications.

## API 4 operation decisions

| Prior missing label | Decision | Basis |
|---|---|---|
| `text.style` (DK010) | Keep `missing:` for proofing-language assignment. API 4's style patch edits face, size, fill and tracking; it does not set language. | [sdk.md:4025-4026](../../sdk.md#77-family-calls); [document-api.md:1601](../../document-api.md#75-text) |
| `text.replace` (DK018, PD158) | Remove `missing:`. API 4 provides the typed `Propose<text::ReplaceRange>` fix and an anchored text replacement method. | [sdk.md:2367-2375](../../sdk.md#selected-text); [document-api.md:1599](../../document-api.md#75-text) |
| `text.field` (DK072) | Keep `missing:`. `InsertFieldOp` only inserts a mailings field from an approved row at a captured caret; it is not general agenda-field support. | [sdk.md:4070](../../sdk.md#mailings) |
| `text.rewrite` (DK019, DK020) | Remove `missing:` and name the real `text::RewriteRange` edit. `text.completion` supplies the rewrite provider; the typed edit preserves selected styled pieces. | [sdk.md:2378-2384](../../sdk.md#completion); [sdk.md:4021-4024](../../sdk.md#77-family-calls) |
| `hosted-live-report` (DK048, DK055) | Keep `missing:`. This requires a hosted live report/network integration; plugins have no network access. | RULES 16; `network` scope in [permissions.md](../../permissions.md) |
| `audience-input` (DK084, DK091) | Keep `missing:`. `show@1` exposes show visit/reveal state, not inbound audience responses. | [sdk.md:3196-3199](../../sdk.md#516-elements) |
| `extension-display-control` (DK092) | Keep `missing:`. There is no API 4 operation that controls another extension's display. | SDK show and command surfaces; [sdk.md](../../sdk.md) |
| `camera-capture` (DK097) | Keep `missing:`. Live device capture is unavailable; the local media route remains valid. | RULES 16; `devices` is unavailable to plugins in [permissions.md](../../permissions.md) |
| `interactive-learning-package` (DK101) | Keep `missing:`. `io.exporter` and `job` do not define this interactive package format or its private-notes behavior. | [sdk.md:5.14](../../sdk.md#514-job) and §5.17 |
| `page.imposition` (PD035, PD110, PD112, PD113) | Keep `missing:`. No API 4 page-imposition operation is defined. | [document-api.md](../../document-api.md) |
| `direct-signature-pad` (PD065, PD102) | Keep `missing:`. API 4 does not offer direct signature-device capture. | `devices` is unavailable to plugins in [permissions.md](../../permissions.md) |
| `live-client-workspace` (PD107) | Keep `missing:`. This requires an external client workspace handoff. | RULES 16; [permissions.md](../../permissions.md) |
| `offline-publisher-entitlement` (PD111) | Keep `missing:`. API 4 does not supply the external publisher's offline entitlement decision. | [sdk.md](../../sdk.md) |
| `editable-cad-pdf-conversion` (PD118) | Keep `missing:`. The generic importer entry does not define editable CAD-to-PDF conversion. | [sdk.md importers](../../sdk.md#importers) |
| `arbitrary-plate-builder` (PD120) | Keep `missing:`. No API 4 operation builds arbitrary print plates. | [document-api.md](../../document-api.md) |
| `ambient-ui-command-report` (PD126) | Keep `missing:`. Typed descriptors do not expose an inventory of ambient host UI commands. | [sdk.md](../../sdk.md) |
| `executable-form-hover` (PD137) | Keep `missing:`. Executing imported form scripts is not an API 4 capability. | [sdk.md](../../sdk.md) |
| `remote-email-dispatch` (PD141) | Keep `missing:`. Email dispatch requires external network access. | RULES 16; [permissions.md](../../permissions.md) |

## Falsifiable sample

Seed: `T2-light-20261213`. I sorted all 200 IDs by SHA-256 of `T2-light-20261213:<study>:<id>` and selected the first ten. Correct and do-nothing outcomes from the acceptance cells:

| ID | Correct outcome | Do-nothing outcome |
|---|---|---|
| DK049 | The reopened chart retains the displayed metric's source version. | No chart/version result is created, so the required source version is absent. |
| PD036 | The hairline is reported; when repair is offered, only the admitted object changes. | No finding or repair appears; the required correction is absent. |
| PD027 | The reopened PDF view returns to the selected page and zoom. | The selected view state is never established. |
| PD009 | After rotation and reopen, saved ink still meets the same printed point. | No transformed ink is saved, so its position does not meet the point. |
| PD031 | The report catches the untagged content and distinguishes the tagged control. | No finding is returned for the seeded untagged content. |
| PD146 | A valid rename preserves links after reopen, while a collision is rejected atomically. | No valid rename occurs, so the link-preservation assertion fails. |
| DK083 | Advancing twice reveals the intended aggregate once for each visit. | No aggregate is revealed on either visit. |
| DK097 | Approved local media appears in saved show output while live camera activation remains refused. | No local media appears, so the positive assertion fails. |
| DK061 | The frozen snapshot remains unchanged after its source changes. | No pinned snapshot is produced, so the required frozen value cannot be read back. |
| PD116 | Reciprocal tick marks and links navigate between the two approved pages after reopen. | No marks or links exist, so navigation through either mark fails. |

## Validation

Build command, run from `plugins-home`:

```text
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
```

`tools/xtask/target/debug/xtask joins docs docs/system/plan/work/T2-joins` exited 0. The study rows were complete, each had `acceptance_without_null=0`, and missing operation counts are 9 for DeckCraft and 13 for PdfCraft:

```text
study       rows  paper  partial  blocked  host-only  verified  missing_operations  acceptance_without_null  distinct_shapes
anicraft    pending
cadcraft    pending
craft-anything pending
deckcraft   100   100    0        0        0          0         9                   0                       22
designcraft pending
effectcraft pending
figcraft    pending
filmcraft   pending
gridcraft   pending
lightcraft  pending
loopcraft   pending
mailcraft   pending
materialcraft pending
notecraft   pending
pdfcraft    100   100    0        0        0          0         13                  0                       23
photocraft  pending
solidcraft  pending
solidcraft-fusion pending
soundcraft  pending
soundcraft-protools pending
stencilcraft pending
texturecraft pending
vectorcraft pending
wordcraft   pending
```

`tools/xtask/target/debug/xtask seams docs/system/plan/work/T2-joins ..` exited 0:

```text
seams  184  verified
```

The copied `seams.tsv` is byte-identical to `docs/system/plan/joins/seams.tsv`.
