# J13b · X13 sample rebalance

Add NC144–NC146, ST163–ST166 and CA134–CA144 with their original J13 IDs. Each study stays at 100 rows. The 18 displaced products stay in reserves. The proposed files were installed by the lead into `docs/system/products/` and `docs/system/plan/joins/` (16:12 UTC). Public sources and the limits of the proposed host behavior are in the [J13 report](report.md). The repeated Pa11y, Neotest and Emmet sources represent distinct workflow cases. App behavior remains unverified.

Each retained row below covers all operations, seams and permission families of its displaced row. The audit counted coverage before and after removing all 18 rows, using retained rows alone. It found zero lost operations, seams or permission families. Craft Anything kept all six rows that were sole users of a seam (CA039, CA040, CA061, CA062, CA105, CA119). All five replacements preserve untouched lines byte for byte.

| Moved to reserves | Operations | Seams | Retained row |
|---|---|---|---|
| NC048 | `doc.page`, `common::selectedbounds`, `common::translate` | NC-18, NC-19 | NC046 |
| NC052 | `query.project`, `missing:notebook-node-create`, `tx.link_range` | NC-10, NC-25, NC-22 | NC094 |
| NC071 | `text::readlinks`, `tx.link_range` | NC-16, NC-25, NC-02 | NC059 |
| ST022 | `io.exporter`, `doc.vector` | ST-01, ST-08, ST-09, ST-22 | ST009 |
| ST105 | `vector.generator` | ST-01, ST-03, ST-10, ST-07, ST-23, ST-18 | ST103 |
| ST128 | `vector.effect`, `missing:interact@1` | ST-01, ST-02, ST-04, ST-10, ST-07, ST-22, ST-06, ST-09 | ST129 |
| ST152 | `io.importer`, `missing:mesh.unfold`, `curves64`, `tx.vector` | ST-11, ST-01, ST-05, ST-24 | ST150 |
| CA006 | `workspace@1`, `command`, `patch::stage` | CA-24, CA-20, CA-05, CA-12 | CA002 |
| CA022 | `missing:vcs-history-read`, `ui.panel` | CA-29 | CA020 |
| CA031, CA032 | `workspace@1`, `ui.panel` | CA-24, CA-08 | CA027 |
| CA048 | `text.completion`, `workspace@1`, `missing:caret-edit-surface` | CA-29 | CA047 |
| CA056 | `workspace@1`, `ui.panel`, `missing:project-source-view` | CA-24, CA-29 | CA014 |
| CA108 | `workspace@1`, `ui.panel`, `missing:project-source-view` | CA-24, CA-21, CA-29 | CA103 |
| CA109 | `workspace@1`, `command`, `patch::stage` | CA-24, CA-20, CA-05 | CA010 |
| CA112 | `doc.checker`, `workspace@1` | CA-11, CA-10, CA-25 | CA017 |
| CA121 | `workspace@1`, `ui.panel` | CA-24, CA-21 | CA101 |
| CA128 | `workspace@1`, `ui.panel` | CA-24 | CA106 |

**Measured on 2026-12-13 at 16:08 UTC.** The existing `xtask` passed `products`, `joins` and `seams` on the scratch docs. `seams` verified 780 pins. The `joins` report changed these study counts from the installed run. `repeated_nulls` stayed at 0 in all three studies.

| Study | Paper | Partial | Blocked | Missing operation mentions | Distinct shapes |
|---|---:|---:|---:|---:|---:|
| NoteCraft | 9→11 | 89→86 | 1→2 | 46→47 | 93→95 |
| StencilCraft | 44→42 | 56 | 0→2 | 53 | 80→84 |
| Craft Anything | 23 | 77→71 | 0→6 | 25→27 | 53→64 |

Changed seam-use counts, by seam suffix within each study (installed→proposed).

- NC · 02 41→40, 04 8→10, 10 15→14, 16 17→16, 17 41→42, 18 8→7, 19 5→4, 22 4→3, 23 6→7, 25 23→22, 32 1→2.
- ST · 01 76→73, 02 32→31, 04 17→16, 05 27→26, 07 52→51, 08 16→17, 09 41→40, 10 36→34, 18 10→9, 20 9→10, 22 20→18, 23 19→18, 24 16→15.
- CA · 07 0→1, 08 7→5, 09 0→3, 10 14→15, 11 21→25, 13 0→3, 14 0→1, 15 0→2, 17 0→2, 18 5→7, 19 8→9, 21 9→7, 23 0→2, 24 62→56, 25 19→21, 26 0→1, 29 24→21.
