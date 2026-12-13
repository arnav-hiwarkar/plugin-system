> More than 15% of sampled rows have a wrong cell: 8/40 (20.0%).

# R1 review of W12 text-host joins

## Method

Sampled 10 rows from each canonical join table. Seed: R1-W12-seed-20261213. For each table, computed SHA-256 of R1-W12-seed-20261213:<study>:<id>, sorted ascending by digest, and took the first ten IDs. See [R1-w12-review.tsv](R1-w12-review.tsv) for the selected rows and the row-level findings.

Checked operations/kinds and scopes against API 4 sdk.md, kinds.md, permissions.md and ui.md; checked product name, source URL, workflow and evidence against target/research/selected-products.tsv and the host workflow studies; inspected cited seam code at the pinned revisions with git --no-lazy-fetch show. All four pin commits exist locally. No builds, network access or app launches were used.

## Results

| Study | Sampled | Rows with a wrong cell | Wrong-row rate | Other doubtful cells |
|---|---:|---:|---:|---:|
| WordCraft | 10 | 3 | 30% | 0 |
| DesignCraft | 10 | 2 | 20% | 2 |
| DeckCraft | 10 | 2 | 20% | 3 |
| PdfCraft | 10 | 1 | 10% | 2 |
| **Total** | **40** | **8** | **20%** | **7** |

A row counts as wrong if at least one sampled cell is wrong; doubtful findings are excluded from that numerator. The TSV records each row's product URL, sample evidence reference and join line.

The joins are not wholly self-certified: the pinned WordCraft/DesignCraft revisions and several individual seams substantively support the described native boundaries. But symbol presence does not establish that an operation exists in API 4, that a seam is relevant to its row, or that an acceptance check exercises the advertised behavior. Eight definite wrong rows make the aggregate joins semantically unreliable.

## Worst three errors

1. **Unsupported text.field is presented as an API operation** in WC063, WC119, WC142 and DK072. API 4 defines mailings::InsertFieldOp for a specific template-slot insertion (sdk.md:4070), not a general text.field operation. WC119 separately marks conditional table rows missing, but still names text.field without qualification. These rows should name a real API operation or mark the unsupported behavior missing.
2. **Unsupported text.layout is presented as an API operation** in DC061 and DC116. There is no such kind or operation in the SDK chapters. DesignCraft has native composition data (ComposedStory) and reflow, but those are host-side evidence, not plugin access. DC116 correctly marks section-aware locators missing; that does not make text.layout valid.
3. **DK031 cannot fail when insertion is absent.** Its acceptance only requires a picked artifact before preview. It never requires a valid staged item to be imported or inserted, so a no-op implementation can pass. PD116 has the same defect: navigation between pages after reopen does not prove tick marks or reciprocal links were created.

## Status, sources and X2

All sampled DeckCraft and PdfCraft rows use paper. That label is honest under W12's stated light-study convention: it means a proposed join/fallback, not an implemented or verified plugin route. It does **not** mean no source exists. Both pinned repositories are present; W12 says only DK101 and PD143 have selected host seams. The light-row evidence cites product/sample material but does not state per row that no seam was selected. Keep paper, but state that absence wherever source support matters. For rows with no seam, symbol validation proves nothing about host feasibility.

**X2 does not hold as a blanket data-only checker claim.** Sampled DC025 (MadeToTag) uses doc.checker plus io.exporter, and its acceptance requires extracting tags from the exported PDF and checking reading order and image alternatives. Those facts depend on post-layout writer output and its tag tree. A checker over an admitted document slice cannot verify them; the host must provide layout/export feedback or a separate output inspection path. This is a sampled case where the check cannot be expressed as data over the admitted slice.
