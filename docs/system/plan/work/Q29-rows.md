# Q29 join decisions

Checked 2026-12-13 14:34 UTC. The seven complete replacement rows are in [Q29-rows.tsv](Q29-rows.tsv).

## Decisions

| Row | Resolution and source trace | Cheapest wrong implementation |
|---|---|---|
| NC119 | No NoteCraft image display-size property is defined for the generic `tx.set` path. Keep `picture-display-size-edit` missing; test that the command refuses before drafting. The pinned NoteCraft model stores image dimensions in `crates/formats/src/markdown.rs:Block` at `544156880190`; no SDK picture display-size setter appears in the SDK or document API chapters. | Report resize success while leaving the 800 × 600 display size unchanged. |
| WC101 | `text::Fragment` with `tx.text()?.replace(anchor, fragment)` is the typed text insertion path (`document-api.md:1599–1644`). `tx.link_range` stores a typed `DataLink` (`sdk.md:3994–4012`). `FileRef::read` reads picked bytes (`sdk.md:4249–4257`), but the chapters do not map a picked note's identity to the `SourceKey` needed for its `DataLink::File`. Mark that source link key missing and require refusal before drafting. The WordCraft seam is `crates/engine/src/cmd/paste.rs:391`, `fn merge_formatting_from`, at pinned revision `286aa1442625`. | Insert headings without source links, or link both headings to the same note. |
| DC006 | `text::ReadLinks` and `text::RefreshLinks` are Access type names, not operation calls. The SDK reads through `doc.text()?.links(range)?`, prepares refresh through `doc.text()?.refresh(...)`, and stages it with `tx.refresh_links(plan)` (`sdk.md:4037–4044`). `tx.link_range` creates the linked range (`sdk.md:3994–4012`). The operations cell names `doc.text`, `tx.refresh_links` and `tx.link_range`. The DesignCraft seam is `crates/doc/src/story.rs:143`, `pub struct Story`, at pinned revision `3352c3c78dcb`. | Reuse the pre-rename value or overwrite it without host review after the source schema changes. |
| DK044 | `element.chart` is a defined kind (`kinds.md:1628–1650`); it uses `Chart::render` with stable series roles and a host placement (`sdk.md:3136–3139`). Variable-width geometry belongs in the check, so `missing:variable-width-chart-offer` is removed. DeckCraft HEAD is `720c81d951b5e74f4c3d547334a27fc89d952405`; its host chart seam is `crates/model/src/chart.rs:319` (`Chart`) and `:455` (`ChartKept`). | Render equal-width thirds or key hits by position rather than series identity. |
| DK074 | `slide.reuse` is not an SDK operation. Use the defined generic operations `tx.duplicate_tree`, `tx.move_to` and `tx.link_range` with `data.connector`, `asset.template` and `command`. The app's `slide.reuse` reference is a host seam (`apps/deckcraft.md:126,172–173`), not the operation name. The DeckCraft reuse seam is `crates/engine/src/cmd/reuse.rs`, `fn reuse`, at HEAD `720c81d951b5e74f4c3d547334a27fc89d952405`. | Duplicate slides in A,B,C order or fill every slide from one row. |
| PD035 | The chapter-defined writer input is `FamilyPlan::Imposition`, represented as `familyplan::imposition` in the lowercase operations grammar (`document-api.md:2061–2082`; `sdk.md:2424–2458`). The `io.exporter` plan contract exists; the PdfCraft adapter gap belongs in evidence, not in a `missing:` operation. PdfCraft is pinned at `80acbd07015bf99c396e170c260bbf323f1605fe`; `crates/print/src/imposition.rs:402` has `pub fn impose(src, &Settings)`. | Run the fixed native booklet layout and ignore the approved occurrence plan. |
| PD113 | Same plan contract and adapter gap as PD035. The plan resolves creep once in the source-to-face map, so the PdfCraft writer must consume the approved resolved plan (`document-api.md:2061–2082`). PdfCraft is pinned at `80acbd07015bf99c396e170c260bbf323f1605fe`; `crates/print/src/imposition.rs:402` has `pub fn impose(src, &Settings)`. | Keep native preference creep after the approved per-leaf plan changes. |

## Validator and changed columns

On a copy of `docs` under `~/.cache/q29-1213/docs`, replaced only the seven corresponding rows in the copied joins and ran:

```text
cargo run -q -j 3 --manifest-path /home/ash/Projects/artCraft/work/plugin-system/plugins-home/tools/xtask/Cargo.toml -- joins /home/ash/.cache/q29-1213/docs
```

The command exited 0. The validator reported `repeated_nulls` 0 for all 24 studies. This confirms the seven replacement rows parse and their operation terms validate; it does not verify app behavior or the PdfCraft adapter gap.

| Row | Columns changed from installed row |
|---|---|
| NC119 | operations, refusal, saved, acceptance, evidence |
| WC101 | operations, refusal, saved, acceptance, evidence |
| DC006 | operations, acceptance, evidence |
| DK044 | operations, compute, saved, comparison, acceptance, status, evidence |
| DK074 | operations, refusal, saved, acceptance, status, evidence |
| PD035 | operations, saved, acceptance, status, evidence |
| PD113 | operations, saved, acceptance, status, evidence |

No validator bug was found. It lowercases backticked chapter terms when collecting defined names. `text::ReadLinks` and `text::RefreshLinks` would satisfy that name collection after lowercasing, but the reviewer supplied their original PascalCase type names, which fail the row's lower-case-name check and would misstate types as operations. The replacement uses the documented calls. Likewise, `FamilyPlan::Imposition` validates after normalizing to `familyplan::imposition`; there is no reason to add a validator exception.

## Limits

Unverified: no application behavior was run. The WordCraft source-key mapping and PdfCraft writer binding remain integration gaps; the rows require falsifiable end-to-end checks once those app seams support them. The validator run is on the scratch copy only.
