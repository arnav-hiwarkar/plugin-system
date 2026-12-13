# AR7 · plan identifier and cross-reference audit

Checked 2026-12-13 23:09 UTC against the working tree. The hash check used `tools/xtask/target/debug/xtask joins docs --hash <study> <row> <folder>` for every manifest entry.

## 1. Ledger identifiers, timeline and live statuses

| Item | Problem | Line | One-line fix |
|---|---|---:|---|
| P22 | Reused for adapter-budget code and the NoteCraft writer; these are different assignments. | LEDGER.md:246,565 | Give one assignment a new unique ID and update its references. |
| FR1 | Reused for the handover review and the final README review. | LEDGER.md:219,585 | Give one review a new unique ID and update its references. |
| Timeline | No out-of-order timeline rows in 342 timestamped entries. | — | None. |
| Running/queued review deliverables | A verdict-bearing deliverable exists while the ledger still says running or queued. | LEDGER.md:415 — RB122; :418 — RB168; :429 — RB170; :434 — RB205; :437 — RB145; :483 — RB120; :500 — RB188; :509 — RB134; :535 — RB149; :560 — RB151; :575 — RB112; :625 — RB28 | Update each status to match its file's verdict. |

## 2. Gate manifests and cross-references

| Item | Problem | Line | One-line fix |
|---|---|---:|---|
| 33 gate manifests; 74 row hashes | No mismatch: all 74 hashes equal the `xtask joins docs --hash` result for their adjacent row TSV. | — | None. |
| 148 review references | No unresolved references: existing review files end in a verdict for the manifest row and hash; not-yet-written reviews are named in their ledger assignment. | — | None. |

## 3. RB/CV review files

| Item | Problem | Line | One-line fix |
|---|---|---:|---|
| RB118-ml-review.md | The review file has no corresponding RB118 row in the ledger. | RB118-ml-review.md:1; ledger row absent | Add an RB118 ledger row or remove the orphan file. |
| 12 earlier reviews | These files have no formal verdict line: RB1-p04-review.md, RB2-p04-review.md, RB3-p04-review.md, RB4-p04-review.md, RB5-p04-review.md, RB6-p04-review.md, RB7-p04-review.md, RB8-p04-review.md, RB9-p06-review.md, RB10-p06-review.md, RB11-p07-review.md, RB12-p07-review.md. | Each file: EOF | Add exactly one row-specific verdict line for every row the review covers. |
| Remaining review verdicts | No duplicate verdicts per row; no `accept <hash>` text outside verdict lines. | — | None. |

The review-file scan covered 239 RB/CV files: 238 have ledger rows, and 227 contain formal verdict lines.

## 4. README links and citations

| Item | Problem | Line | One-line fix |
|---|---|---:|---|
| Markdown path links | No broken links among the README's path links. | — | None. |
| Review IDs and 16-character hashes | No cited review ID or hash was missing from the repository. | — | None. |

## Totals

27 findings: 2 duplicate ledger IDs, 12 stale running/queued statuses, 1 review without a ledger row, and 12 reviews without formal verdict lines. The timeline, all 74 gate hashes, all 148 review references, and README links and citations passed these checks.
