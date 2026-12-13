**Decision: DeckCraft passes at 1 of 15 sampled rows wrong. PdfCraft is rejected at 5 of 15. T3b's count of 91 rows needing missing operations is overstated by at least 6 rows and possibly 9.**

# R9 light review of the T3b DeckCraft and PdfCraft joins

R9 reviewed T3b's repair (Sol). R9 did not write it. Run 14:13–14:20 UTC, 13 December 2026, by `date -u`. Inputs: installed `joins/deckcraft.tsv` and `joins/pdfcraft.tsv` (same bytes as `work/T3b-joins/`, installed in 54c81f6). Pins DeckCraft `720c81d951b5`, PdfCraft `80acbd07015b`, read with `git --no-lazy-fetch show`. Worksheet: [R9-light-review.tsv](R9-light-review.tsv).

## Sample

For each study, R9 sorted all 100 IDs by the ascending hex SHA-256 of the UTF-8 string `R9:<study>:<id>` and took the first 15. `<study>` is the lowercase join filename without `.tsv`.

- **deckcraft:** DK020, DK074, DK082, DK085, DK027, DK030, DK035, DK076, DK031, DK003, DK044, DK079, DK103, DK009, DK080
- **pdfcraft:** PD113, PD007, PD118, PD018, PD035, PD140, PD135, PD134, PD006, PD115, PD158, PD132, PD065, PD138, PD148

Reproduce with `printf 'R9:%s:%s' deckcraft DK020 | sha256sum` for each ID. The lowest hash, for DK020, starts `00007fa536c9`. The 15th PdfCraft hash, for PD148, starts `330816084527`. Every hash is in the TSV.

## Results

A row is **wrong** if it meets at least one class below:

- **a:** a do-nothing or input-ignoring plugin passes.
- **b:** the positive case needs behaviour marked missing, with no bounded subset.
- **c:** the operation contradicts the API 4 chapters.
- **d:** the status or scope contradicts the cited seam at its pin.

A row is **doubtful** when it is defensible but probably needs a change. Doubtful rows are outside the wrong count.

| Study | Wrong / sampled | Doubtful | Wrong rows (class) |
|---|---:|---:|---|
| DeckCraft | **1 / 15 (6.7%)** | 1 | DK044 (c) |
| PdfCraft | **5 / 15 (33%)** | 1 | PD035 (a,c), PD113 (c), PD115 (a,c), PD118 (a), PD138 (a) |

No sampled row hit class d. The joins mark every sampled status `paper` or `host-only`, which matches seams that need adapter work. DK030 cites a weak seam: `insert_icon` inserts built-in icons only, as stroked unfilled paths (`crates/engine/src/cmd/insert.rs:274-308`). Its paper status still holds.

**Hard counterexample.** R9 checked whether any null is "an empty object of the right type". The positives that guard against this name the content: PD018 names stamp text QC-17 at an offset, PD134 names decoded payloads, PD132 names an entered value of 29, and PD114 and PD116 name titles, IDs and destinations. No sampled row has a positive that only counts annotations.

**The main PdfCraft pattern.** Four of the five wrong PdfCraft rows test a native host control in place of the plugin, then withhold the guest route: PD035, PD115, PD118 and PD138. A do-nothing plugin passes these rows. In PD035, PD113 and PD115 the withheld guest route is an operation the chapters already define.

## R5 replacement rows (not in the rate)

| Row | Verdict | Finding |
|---|---|---|
| DK061 | correct | R5 cell applied |
| DK086 | correct | R5 cell applied. The saved-answer isolation is reduced to "no private answer record" |
| PD114 | correct | R5 cell applied faithfully |
| PD116 | **wrong (a, c)** | R5 said to keep a guest creation test. T3b moved the positive to the native control, so a do-nothing tool passes. The paired marks and links are probably covered by typed annotation creation in one candidate (`apps/pdfcraft.md:129-136,146-147`). |
| PD120 | **wrong (a, c)** | The supported export is native only. It also marks the chapter-defined plan writer missing (`document-api.md:2061-2065` keeps spot inks). The plate builder is still genuinely missing. |

## Is the count of 91 overstated?

**Yes.** T3b counts a row when its workflow needs "an absent local domain operation or a missing binding to an exact native output". `joins/README.md` reserves `missing:` for operations that no chapter defines. Some of the counted rows name an operation the chapters already define, so their gap is adapter work at the pin.

**Covered by a defined operation, verified (6 rows):**

- **DK044:** `element.chart` names Mekko charts as its purpose. It defines render with hits (`kinds.md:1530-1545,1628-1650`), and DeckCraft hosts it at L3 (`apps/deckcraft.md:83`).
- **PD035, PD110, PD113:** `FamilyPlan::Imposition` covers this. Its resolved source-to-face map includes creep (`document-api.md:2061-2082`), and PdfCraft's host writes it (`apps/pdfcraft.md:214-217`). The pin gap is that `impose(src, &Settings)` has no plan input (`crates/print/src/imposition.rs:402`).
- **PD115:** "set an annotation" is a typed edit (`apps/pdfcraft.md:129-130`). The native `SetAnnotationContents` exists (`crates/engine/src/edit.rs:202`).
- **PD116:** typed annotation creation in one transaction covers it. That a link annotation counts as a typed annotation is inference, so this row could also be read as likely.

**Likely covered (3 rows):**

- **DK074:** `slide.reuse` plus `tx.link_range` plus `asset.template` can build the deck. DK027 already treats ordered insertion as available.
- **PD039:** `page::Imposition` carries the output profile (`document-api.md:2061`).
- **PD158:** the selected workflow does not need page-text replacement.

**Doubtful (1 row):** PD112, stacked web-press sections. `page::Imposition` may express them.

R9 did not audit the other 81 counted rows. The conservative count falls to at most **85** (DeckCraft at most 33, PdfCraft at most 51), and possibly to 82. X53 moved both hosts later. On these figures that move still holds: more than 80 of 200 rows still need operations the chapters lack. The imposition subset should move from "missing" to "adapter binding owed at PD-08". That route is API-defined and needs PdfCraft writer work only.

## Corrections

The TSV gives a corrected cell for every wrong row and for DK074, DK030 (evidence), PD135 (a nit) and PD065. Main changes:

- Remove `missing:resolved-*-plan-to-native-pdf-binding` from PD035, PD113 and PD120. Make their positives the guest plan's staged derivative.
- Make each positive exercise the plugin: the PD115 typed annotation write, the PD118 importer loss report and the PD138 fit-policy preview.
- Change DK044 to a rendered `element.chart` with keyed widths and hits at two sizes.

## Not verified

- No host runs. All acceptance checks remain unrun.
- The 81 counted rows outside this review were not audited.
- That PdfCraft link annotations fall under the typed annotation edit is inference (PD116).
- PD065 `blocked` versus `host-only` is a schema reading, not a defect R9 could settle.
- R9 changed no installed joins.
