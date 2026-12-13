# Q18 remainder: product corrections still unapplied

Worker Q18H (Haiku), 2026-12-13. Scope: the A1 and A2 correction columns, L1's AC109/AC110 merge, E1 and W02 name and kind rows, and the "two unowned excerpt rows" named in [LEDGER.md](../LEDGER.md) (Q18 line). No public research was needed: every claim here comes from the plan files and the product tables. Nothing was committed.

## Result

- One overlay row is still unapplied and valid: **MA009 source** ([Q18-remaining.tsv](Q18-remaining.tsv)).
- The scratch copy passes `xtask products` with exit 0 once that row is appended (see Validation).
- Everything else the questions raise is either already in [corrections.tsv](../../products/corrections.tsv), already the proposed value (no-op), or not a name, kind or source change, so it cannot be an overlay row.
- The AC109/AC110 merge and the "two unowned excerpt rows" cannot be expressed as overlay rows. See below.

## Row counts

| Source | Items checked | Already in overlay | No-op (table already equals proposal) | Remaining overlay rows | Not an overlay field |
|---|---:|---:|---:|---:|---:|
| L1-deltas.tsv (41 deltas) | 41 | 33 (26 identity + 7 kind) | 7 identity | 0 | 1 merge (AC109;AC110) |
| E1-evidence.tsv name= corrections | 7 | 6 | 1 (DK056) | 0 | 0 |
| W02-excerpts.tsv name and kind corrections | 13 | 13 | 0 | 0 | 0 |
| A1-evidence.tsv corrections (name) | 2 | 2 | 0 | 0 | 34 scope, host or status notes |
| A2-evidence.tsv corrections | 9 with explicit prose changes checked | 0 | 0 | 1 (MA009 source) | 8 |

Counts come from reading each file (not a script). The 34 A1 notes and 8 A2 notes are listed by reason below.

## Overlay row added (candidate file only)

- **MA009** `source`: current `https://www.nimble.com/blog/nimble-launches-social-insights-add-in-for-microsoft-outlook-office-365/` (docs/redesign/apps/mailcraft.tsv:10). Proposed `https://support.nimble.com/en/articles/502875-nimble-prospector-add-in-for-outlook-and-microsoft-365-setup`, which is the page A2 opened. Basis: A2-evidence.tsv, MA009 row, verdict `correct`: "Use the maintained Prospector support page instead of the old social-insights announcement." Tag: public, opened, 2026-12-13.

## Checked and not added

**Already in the overlay (applied).** All L1 kind rows (VC081, VC082, VC083, VC084, VC086, VC121, VC085), 26 L1 identity rows (ST138, LP086, SC065, GC106, WC101, LP079, LP081, SC087, LP082, SC088, LP087, SC064, WC079, LP088, LP084, SC078, LP085, SC077, LP061, SC080, LP057, SC062, LP073, SC060, LP156, PT126), E1 renames (DK043, DK049, DK055, DK061, DK067, DK074), W02 kinds and names (ST114, ST117, ST122, ST129, ST132, ST133, ST135, ST138, ST140, ST142, ST153), A1 names (TC109, TC113).

**No-op (table already equals the proposal, so the validator would reject it as unchanged).** SC056 "Arturia Pigments", SC038 "FabFilter Pro-Q 4", SC069 "Valhalla Supermassive", VC119 "Softmatic Barcode Extension" (additions.tsv:1003), DK103 "draw.io for Microsoft Office" (additions.tsv:172), ST125 and VC085 "Sure Cuts A Lot Bridge", DK056 "SuperJane" (redesign/apps/deckcraft.tsv:57; E1 `name=SuperJane` matches).

**Merge, not an overlay row: AC109 and AC110.** L1-identity.md:21 and L1-deltas.tsv:42 say "one flash-jsfl-tools package; merge the two selected workflows". The overlay only changes one field of an existing row and cannot delete or merge rows. A merge needs a lead decision. Options:
1. Keep AC109 as the product. Move AC110's workflow (sprite conversion and library rename) into AC109's row or a `suite` addition, and add AC110 to [exclusions.tsv](../../products/exclusions.tsv) with the reason "same package as AC109; forked repository" and its source.
2. Keep both rows but state the fork relation in notes. This is what A1-coverage.md:220 already does, and it is the weaker option.
The owner or lead picks one. I did not edit exclusions.tsv or additions.tsv.

**Not a name, kind or source change.** These are scope or status notes in A1, A2 and W02. The overlay's three fields cannot carry them.
- A1: MC106 "reclassify as layout" (layout is not an allowed kind); MC110 and AC115 and GC038 and NC032 "historical" (no status field); AC121 LWFS "do not count as distinct" (removal, not a field change); AC108, AC107, AC106, AC110, AC114 and similar scope statements.
- A2: ST159 "move to reserve" (a reserve change in reserves.tsv, not a correction); AC110 "replace" (the merge above); MA013 Gong, MA126 Nitro, SO141 HSMWorks, SO108 3DEXPERIENCE, GC131, GC132 (scope or bidirectional statements; their evidence URLs differ from the table URL, but the prose does not ask to replace the source); MA014, MA017 (scope).
- E1: 12 host or edition rows (DK024, DK029, DK082, DK085, DK091, DK054, DK098, DK048, DK010, DK006, DK014, DK060 and WordCraft WC002, WC005, WC006, WC024) say the listing is the wrong host or edition. "Host" and "edition" are not overlay fields, and the correction column gives no replacement name or URL.
- W02 ST146 "plugin (dependent component)" is not an allowed kind.
- A1 and A2 source URLs that differ from the table (about 45 rows, for example AC107, AC121, MC106, TC115, VC101, VC125) are mostly the same product on a different page (repo versus release page, ecosyste.ms versus upstream, short versus long URL). The evidence does not ask for them to change, so I left them alone.

**The "two unowned excerpt rows" (not resolved).** The ledger does not name them. Candidate reading, unverified: A1 excerpt rows that have no correction proposal and no join owner are TC110 (`unverifiable`) and VC122 (`correct` with excerpt access). Neither has a name, kind or source change in its evidence row. The other excerpt rows are owned: W02 (60 ST rows), A2 (LP155, LP156, SO123, SC138, PT125, PT126) and E1 (DK098, WC055). Also, 40 additions.tsv rows marked `excerpt` (for example AC113, GC126, LC110, NC116, TG136, TG154, VC124 and TC124–TC142, MC111–MC125) appear only in reserves, exclusions or join files, not in an evidence TSV. The lead must say which two it means before any row can be written.

## Validation

- Copy: `~/.cache/q18-1213/docs` (copied from plugins-home/docs). Appended the MA009 row to its `system/products/corrections.tsv` (5 columns, note column dropped).
- Command: `cargo run -q -j 3 --manifest-path tools/xtask/Cargo.toml -- products ~/.cache/q18-1213/docs`. **Deviation:** the brief gave `.../docs/system`. The validator joins `redesign/apps` and `system/products` onto its argument, so the docs root is the correct argument. With `docs/system` it fails on a missing `system/redesign/apps` path.
- Result: exit 0 with the per-study table printed. No error lines.
- Negative check: the same copy with MA009's `current` changed to a stale URL gives `stale correction MA009 source: the table has "https://www.nimble.com/..."` and exit 1. So the current-value check is live.
- No rows were removed as stale or invalid.

## Could not verify

- That the 7 no-op rows and the 26 applied identity rows match a table byte for byte beyond what I read. I read each current value from the table or additions file; the validator is the real check, and it passed on the scratch copy only for the appended row.
- Whether the two unowned excerpt rows are TC110 and VC122. This is a guess from the file contents.
- No web research was run. Every source claim is from the plan files.
- The corrections overlay in plugins-home was not edited, and the lead has not applied MA009 there.
