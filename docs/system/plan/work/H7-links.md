# H7: link and objection-row check

Scope: 24 files (5 named, plus the D18, D26, S13, J13, RB, RC and P04 `.md` files under `work/`, including `P04-filmcraft-gates/report.md`). Scratch checker: `~/.cache/H7-1213/check.py`, not committed.

## Counts

| Check | Result |
|---|---|
| Files checked | 24 |
| Relative links and anchors checked (external http(s)/mailto excluded, code spans and fences skipped) | 360 |
| Broken links or anchors | 0 |
| Objection ids X1–X66 in LEDGER.md table rows | 66 rows, 66 unique |
| Missing objection rows | 0 |
| Duplicate objection rows | 0 |

## Broken links

| file:line | target | reason |
|---|---|---|
| none | — | — |

Negative control: the same checker run on a scratch file with 5 deliberately broken links (missing file, missing anchor, wrong slug for `Café & Co.`, `#L99` past end) flagged all 5 and passed the valid `#top-head` link.
