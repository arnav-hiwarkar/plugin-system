# Q27 · CP1 §7 applied to ui.md and kinds.md

Worker Q27, 13 December 2026, 14:20–14:25 UTC. Paper edits only. Nothing was built or run in an app. Only
`docs/system/ui.md`, `docs/system/kinds.md` and this file were written. Before copies and validator output are in
`~/.cache/q27-1213/`.

Inputs: [CP1 §7](CP1-ui-features.md#7-proposed-changes-for-the-lead), the Rule K section of
[S3](S3-proposal-challenge.md#rule-k--make-the-finders-query-host-owned), decision row X43 in
[plan/README.md](../README.md), [RV1](RV1-alignment.md) and [AM2](AM2-applied.md).

## Result

Five of the seven §7 items were applied, one in part. Two were skipped: X43 is still an owner question, and two
targets lie outside the write list. No heading or operation name used by joins changed. No item conflicts with a
D-number in [decisions.md](../../decisions.md). A grep for theme, search, text field, report, toast, IME, preedit,
chord and Finder found no decision on these points.

## Items

Line numbers are "before → after" in the file named. Before is the tree at the start of this pass.

| # | §7 item | File and lines | Outcome | Reason |
|---|---|---|---|---|
| 1 | X43: adopt Rule K now, with `undo_chord_during_plugin_field_preedit` as the entry gate | ui.md Open, new item 4 at 2316–2322 | **Skipped as a decision. Recorded as open** | X43 is "Proposed" in the decision log (README:35) and owner question 5 (README:85). Applying it would decide it. Open item 4 lists every control the rule would affect, as S3 asks, and leaves the catalogue unchanged |
| 2a | ui.md §3.3: add `ui.filter` | ui.md 524 → 524–525 (new Filter row), 532 → 534–535 (two sentences after the table) | **Applied** | S3 keeps this. It is a host-owned predicate on `ListSource::doc`. Draft, preedit, commit and query stay in the host. Search is not removed, because a guest source or custom search still needs it (S3) |
| 2b | ui.md §14.2: rewrite Finder over a host filter | ui.md 1931–1932 → 1945–1946; 1940 removed (`query` field); 1977–1984 → 1990–1996 (`ui.filter` and `ListSource::doc(doc.query()).filter(filter)`); 2001–2002 → 2013–2016; 2008 → 2023–2024 (test) | **Applied** | The query no longer enters guest state. The host clears the selection and retires row actions on a filter change. The selected-row action keeps its own document edit grant (S3). Test added: preedit "にほ", commit "日本", zero guest turns, no view turn carries the query. Null: a do-nothing filter leaves the full list. Same access tuple as before |
| 3 | ui.md §3.6 and §10: `cx.report` is Passing-only, host-attributed, separate cap, held under a sheet | ui.md 601 → 604 (Toast row); 1206 → 1210–1214 (§8 Notifications) | **Applied, placed in §8** | §8 is where `cx.report` is specified. §10 is reached by "hold reports while a trusted sheet (§10) is open". `ui.toasts` (3 a minute per entry, limits.md:352) is unchanged. Added: passing card only, provider name first, no plugin buttons, one host Show link, never the decision card, at most one plugin card per package, counted apart from the host cap, elided with full text in tooltip and accessible name |
| 4 | ui.md §10 rule 1: trusted surfaces render with the built-in theme | ui.md 1609 → 1618–1619 | **Applied** | Appended to rule 1. Rule 3 (AM2 X33) is untouched |
| 5 | kinds.md:1671: `asset.theme` hosts | kinds.md 1671 → 1671 | **Applied, narrowed** | Hosts cell now reads: UI tokens in FC, WC, PC, VC, LC, DK, PD, the 7 checkouts that link the user theme library (CP1 §2); other hosts first need one; document themes per app plan. The row also covers document themes, which CP1 did not census, so "7" applies to UI tokens only |
| 6 | adapter.md and ui.md §13.3: `craft-plugin-ui` does not exist at the kit pin | ui.md 1870 → 1881–1884 | **Applied to ui.md only** | Note added: absent at clean kit pin 7c9c70be34e1 (only ext-core and ext-store); present only in archive 68bd8c3e27f5, cited for history; the section is paper. Heading kept. **adapter.md skipped**: outside the write list |
| 7 | Package A (X34): carry `disabled_plugin_place_restores_as_placeholder` per host | none | **Skipped** | A package and app-plan item, not ui.md or kinds.md |

## Hard counterexample: collection rename and token search

Neither control changed route in this pass. Both are listed in ui.md Open item 4.

| Control | Route after this edit | Where |
|---|---|---|
| Collection rename | Guest event `rename(K, text)` on List, VirtualList and Tree, with committed text sent to the plugin. Not host-owned. Under X43 it would wait for the per-host stale-preedit test, or move to a bound row or a command text question | ui.md:541 and the VirtualList and Tree rows, Open item 4 |
| Token search | Guest event `query` on `ui.tokens(&mut Vec<K>, source)`. Not host-owned. A Filter cannot replace it when the source is a guest source | ui.md:528, Open item 4 |

Only Finder moved to a host-owned query. Rename and token search still deliver text to the guest until the owner
decides X43.

## Checks

| Check | Result |
|---|---|
| `xtask joins docs` before | exit 0, 777 lines, SHA-256 `b119c5c2a341ba5a0102c779ca76cec27b7219cea87d06c439a68088dfcbd182` |
| `xtask joins docs` after | exit 0, byte-identical (`cmp`), same SHA-256 |
| AM2 replacement texts (decisions X3, X4, X9, X10, X23, X30, X32, X33, X35, X41) from AM1's ui.md and kinds.md sections, entities decoded, `grep -cF` | 18 rows: kinds.md 8, ui.md 10. Each count is 1 before and 1 after |
| RV1 edits | Untouched. The diff hunks are only those listed above |
| Diff size | ui.md +45 −12 lines in 14 hunks. kinds.md 1 line |

## Not verified and follow-ups for the lead

- `ui.filter`, the opaque filter and `ListSource::doc(..).filter(..)` are paper. sdk.md does not define them yet.
  The validator still passes because joins do not cite `ui.filter`. sdk.md was outside the write list.
- No test row was added to §15 for `consent_sheet_ignores_package_theme` or `plugin_report_cannot_render_as_decision`.
  T-numbers may be cited elsewhere. The lead can add them.
- The FigCraft, GridCraft, SoundCraft and Craft Anything app plans list `asset.theme` at L0 using their own theme
  modules (for example figcraft.md:105, gridcraft.md:47). That sits in tension with the narrowed hosts cell.
  Recount at the app-plan level. CP1 counted only `craft-theme-store` links.
- adapter.md still names `craft-plugin-ui` without the pin note (§7 item 6). It was outside the write list.
- Whether trusted sheets read the active theme today was not traced (CP1 §8).
