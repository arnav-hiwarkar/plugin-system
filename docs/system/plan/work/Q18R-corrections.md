# Q18R: A2 name and kind corrections

Date: 2026-12-13 (UTC, from `date -u` at 15:01). Agent: Q18R (Haiku), bounded data correction.

## Question

Which A2 corrections (docs/system/plan/work/A2-evidence.tsv, 94 rows) change a product's name or kind and are not yet
in docs/system/products/corrections.tsv? Can they go through that overlay?

## Answer

**No A2 correction changes a name or kind field in a way the overlay can take.** I added 0 rows to
corrections.tsv. The validator exits 0 before and after (no rows changed).

Why: the overlay needs a literal new value for `name` (any non-empty text) or `kind` (a value from the PRODUCTS list in
tools/xtask/src/products.rs, or `panel`). A2 `correction` cells are prose notes. None of the 9 `correct` rows gives a
new name string or a new kind value. The 2 `unresolved` rows give none either.

## Counts (A2-evidence.tsv, 94 rows)

| Verdict | Rows | Added to corrections.tsv |
|---|---|---|
| confirm | 56 | 0 (excluded by method; not reviewed for hidden new names) |
| correct | 9 | 0 (no proposed name or kind value; see below) |
| scope | 27 | 0 (join scope notes, not table fields) |
| unresolved | 2 | 0 (identity left provisional) |

Total added: **0**.

## Skipped rows with reasons

### Scope notes (27 rows): join scope, not a table field

GC021, GC028, GC033, GC125, LP145, LP155, MA008, MA014, MA017, MA018, MA020, MA107, MA120, MA125, MA132, MA135,
NC003, NC006, NC014, NC043, NC044, SC132, SC138, PT119, PT125, SO115, SO123.

Each one limits what a product slice covers. None proposes a new name or kind.

### Unresolved (2 rows): identity left open

- GC017 Fuzzy Lookup Add-In: keep the historical identity provisional. No new name given.
- MA006 Cirrus Insight for Outlook: no current publisher text recovered. No new name given.

### Correct verdict (9 rows): no proposed field value

- GC038 Daniel's XL Toolbox: "mark the Toolbox historical". Status note, not name or kind.
- GC131 MathWorks Spreadsheet Link: "bidirectional exchange with a live MATLAB workspace". Describes behaviour. Table
  kind is `integration`, family `data`. No PRODUCTS value given. **Needs lead decision** if the kind should change.
- GC132 SimpleGantt: worksheet-owned dates and chart renderer. Scope, not kind.
- MA009 Nimble for Outlook: correction is a source change. The existing corrections.tsv row MA009 `source` already
  proposes https://support.nimble.com/en/articles/502875-nimble-prospector-add-in-for-outlook-and-microsoft-365-setup,
  the same URL as A2. **No contradiction; already applied.**
- MA013 Gong for Outlook: points email engagement tracking to "Gong Extension". This may imply a different product
  name. No row is named in the correction. **Needs lead decision** on whether a new product row is wanted.
- MA126 Nitro for Outlook: separate the Outlook path from the legacy COM integration. Scope, not name or kind.
- NC032 OneNote Class Notebook: historical add-in, OneNote 2021 only. Status, not name or kind.
- SO108 3DEXPERIENCE Marketplace Add-In: "service access, rather than a local feature library". Implies a kind change
  from `integration`/`panel`, but no PRODUCTS value is named. **Needs lead decision.**
- SO141 Autodesk HSMWorks: scope to integrated SOLIDWORKS CAM, distinguish Fusion. Scope, not name or kind.

## Decision-changing observations

1. No A2 correction contradicts an existing corrections.tsv row for the same id and field. The 38 non-confirm A2 ids
   do not overlap the 54 existing corrections ids (checked with comm on sorted id lists). MA009 is the one id that
   appears in both, and its existing `source` row agrees with the A2 URL (see above).
2. Three correct rows may need a lead call on kind or a new product row: GC131 (kind), SO108 (kind), MA013 (possible
   new "Gong Extension" row). These are not added here because no literal value is given.

## Validator

Command: `tools/xtask/target/debug/xtask products docs` from plugins-home (existing binary, not rebuilt).

- Before adding rows: exit 0.
- After adding rows: exit 0 (no rows added).

## Not verified

- I did not read the confirm rows for hidden new names. The method excludes them, so they were not checked.
- I did not check the product study tables under docs/redesign/ (they hold the same ids). The overlay reads
  docs/system/products/ only.
- The xtask binary was not rebuilt. Its source was read only to learn the field rules.
