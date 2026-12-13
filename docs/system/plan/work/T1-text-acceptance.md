# T1: text-host acceptance with null outcomes

Scope: the 200 WordCraft and DesignCraft join rows. Output in [T1-joins/](T1-joins/):
`wordcraft.tsv`, `designcraft.tsv` (100 rows each, same header) and `seams.tsv`, a byte-identical copy of
`joins/seams.tsv` (`cmp` clean, SHA-256 prefix `95bb4842bf0ab54f`, 184 seams at copy time). Inputs:
`joins/wordcraft.tsv`, `joins/designcraft.tsv`, R1 (`R1-w12-review.{md,tsv}`), sdk.md, document-api.md,
permissions.md. This is paper work: no check below has been run against an app.

## Answer

- **Do-nothing test.** All 198 rows that are not blocked now end with `null:` and what a do-nothing or
  pass-through plugin produces. In every case that result differs from the passing result: 0 versus N
  findings, tracked changes, fields or files; an empty diff instead of a changed byte range; old instead of
  new values after reopen; or no decoded text in the export. The 2 blocked rows (DC005, DC014) are unchanged.
- **Undefined names.** The table cells named 50 `missing:text.*` operations, of 9 kinds. 42 now map to
  defined API 4 operations. 8 stay missing under capability names that no longer look like SDK
  operations. That makes 9 missing tokens, because DC113 needs both a define and an apply. One more token,
  `missing:frame-autosize-edit` (DC028), split off from `text.layout`. Missing tokens fall from 53 to 26 in
  WordCraft and from 58 to 47 in DesignCraft.
- **Writer output.** 11 checker rows can only be checked against host export or layout output: WC085,
  WC086, WC098, DC016, DC017, DC025, DC055, DC056, DC106, DC118 and DC123. Their acceptance cells start
  with "Writer output, not a pure call", and their evidence cells carry the tag
  `writer-output (check reads host export, not the checker slice; R1 DC025)`. Exporter rows whose check
  reads the exported file start with "Writer output:" without the tag, because they never claimed to be a
  pure call.

## Missing-operation decisions

| Old token | Count | Decision | Source |
|---|---:|---|---|
| `missing:text.replace` | 16 | → `text::rewriterange` | sdk.md:4021-4024, document-api.md:1600, 1664-1684. A `Replace` piece covers a plain replacement, and its `Keep` pieces keep runs. The narrower plain marker `text::ReplaceRange` exists (sdk.md:2367, 2375), but the validator cannot see it (see Learnings). |
| `missing:text.rewrite` | 10 | → `text::rewriterange` | sdk.md:4021-4024 (`Propose<text::RewriteRange>` in a checker or completion provider) |
| `missing:text.layout` | 10 | 8 → `textlayoutread`. DC028 → `textlayoutread,missing:frame-autosize-edit`. DC123 → `missing:glyph-cluster-coverage` | `doc.text()?.layout(owner, at)` returns `TextLayoutRead` with lines, baselines, overset and layout revision (document-api.md:1588, 1656-1659), under `document.read` (permissions.md:120). It is read-only. No API writes frame autosize. `cx.fonts()` resolves faces per `FontId` (document-api.md:1659-1663), not glyph coverage per cluster. |
| `missing:text.field` | 5 | Keep missing as `missing:typed-field-insert` | `Edit::field(at, FieldInit)` is listed at document-api.md:1605, but `FieldInit` is never defined, no SDK access marker exists and no permissions row covers it. `mailings::insert_field` (sdk.md:4070) inserts only a template slot bound to a picked file-snapshot column. The named-value, questionnaire and conditional fields in WC063, WC107, WC119, WC141 and WC142 need a typed field-insert marker with a `FieldInit` schema. |
| `missing:text.style` | 4 | WC069 → `text::style,missing:named-style-apply`. DC078 → `missing:named-style-define`. DC113 → `missing:named-style-define,missing:named-style-apply`. DC114 → `missing:named-style-apply` | `text::style` patches only face, size, fill and tracking on a range (sdk.md:4025-4027, document-api.md:1645-1654). Named styles cannot stand in for those fields. apps/wordcraft.md:160 lists "Apply character or paragraph style", and apps/designcraft.md:117 lists named-style controls "through generated app commands", but neither has a defined marker. Rows that create or apply a named style need those capabilities. |
| `missing:text.comment` | 2 | → `text::comment` | sdk.md:4038-4040 |
| `missing:text.changes` | 1 | → `text::readchanges` | sdk.md:4031-4033, permissions.md:281 |
| `missing:text.review` | 1 | → `text::review` | sdk.md:4033-4037, document-api.md:1695-1715 |
| `missing:text.tracking` | 1 | Dropped from WC117 | The host records an accepted suggestion as a tracked change under the native author (document-api.md:1714-1716; "The app enforces tracking" at 1638). The plugin needs no operation. |

Counts: 50 old `missing:text.*` tokens. 42 now map to defined API 4 operations: 16 + 10 + 2 + 1 + 1
`text::*` tokens and 9 `textlayoutread`, counting DC028's read. One (`text.tracking`) was dropped. 8 stay
missing under capability names. New missing capabilities with their row counts: `typed-field-insert` 5,
`named-style-apply` 3, `named-style-define` 2, `frame-autosize-edit` 1, `glyph-cluster-coverage` 1.

Scopes need no change. Every text-edit row already declares `document.edit` or `document.propose`, and
`textlayoutread` needs only `document.read`.

## R1 cells fixed

| Row | R1 verdict | Fix |
|---|---|---|
| WC063, WC119, WC142 | wrong: `text.field` presented as an operation | Now `missing:typed-field-insert`. WC141 and WC107 got the same fix, though R1 did not sample them. |
| DC061 | wrong: `text.layout` not an operation | Now `command,textlayoutread`. The row has no missing operation left. |
| DC116 | wrong: `text.layout` not an operation | Now `command,textlayoutread,missing:section-aware-text-locators` |
| DC016 | doubtful: seams unrelated to imposition | Seams cut from `DC-06,DC-12,DC-14,DC-18,DC-20` to `DC-12,DC-14,DC-20` (data merge, PDF export, batch render). Story composition and page resize do not produce imposition output. |
| DC025 | doubtful: X2 counterexample | Marked as writer output. The acceptance check now names the checker slice as insufficient. |

## Changed cells

- **acceptance**: all 198 rows that are not blocked (WordCraft 100, DesignCraft 98). The reason is always
  a missing null clause. Where an old check could not fail for a no-op, the new one adds a count or a byte
  identity. For example, WC014 now needs the rule-B count to equal the first run's and be at least 1, and
  DC082 now needs the preview to differ before cancel.
- **operations**: 46 rows. 29 WordCraft: WC003-017 except WC002, plus WC063, WC069, WC102, WC105,
  WC107, WC112, WC117, WC119, WC123, WC127, WC130, WC131, WC141 and WC142. 17 DesignCraft: DC027,
  DC028, DC061, DC064, DC078, DC095, DC096, DC101, DC109, DC110, DC113, DC114, DC115, DC116, DC117,
  DC120 and DC123. Each follows the decisions table above.
- **seams**: DC016.
- **evidence**: the 11 writer-output rows listed in the Answer.
- **status**: unchanged (WordCraft 95 partial and 5 host-only; DesignCraft 98 partial and 2 blocked).
  Host-only rows WC055-057, WC094 and WC095 state the native route's output, and their null is "no host
  route, no output".

## Validation

```
$ cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.01s
$ tools/xtask/target/debug/xtask joins docs docs/system/plan/work/T1-joins
study	rows	paper	partial	blocked	host-only	verified	missing_operations	acceptance_without_null
designcraft	100	0	98	2	0	0	47	0
wordcraft	100	0	95	0	5	0	26	0
(other 21 studies pending; exit 0)
$ tools/xtask/target/debug/xtask seams docs/system/plan/work/T1-joins ..
seams	184	verified          (exit 0)
```

Baseline on the canonical `joins/`: designcraft missing 58, without null 98; wordcraft missing 53,
without null 100.

## Falsifiable sample

Seed `T1-seed-20261213`. Over all 200 IDs, compute `sha256("T1-seed-20261213:<id>")`, sort ascending
and take the first ten: WC120, WC026, WC119, WC104, WC126, DC107, WC028, WC061, DC006, DC088.

| Row | Correct plugin | Ignores a parameter | Does nothing |
|---|---|---|---|
| WC120 | 1 bibliography entry; the citations keep locators 12 and 40 | Ignores the identifier: 2 entries remain. Ignores locators: both citations show one locator. | 2 entries: fails |
| WC026 | 1 field whose source key equals the chosen record's; 0 records from library B | Ignores the pick: imports from both libraries, or the key matches B | 0 fields: fails |
| WC119 | Preview includes the true row and excludes the false one; neighbour table identical | Ignores the condition: both rows included | Both rows included: fails |
| WC104 | Two excerpts; after reorder each link resolves to its own source | Ignores source identity: both links resolve to one source | 0 excerpts: fails |
| WC126 | After reopen the icon exists with the chosen fill | Ignores the fill: the default colour persists | No icon: fails |
| DC107 | Each output file holds exactly its reviewed pages | Ignores the page set: every file holds all pages, or interleaved order | 0 files: fails |
| WC028 | New draft; changing the heading style leaves the bibliography style unchanged, and vice versa | Ignores the mapping: one shared style, so both change together | No document: fails |
| WC061 | New document whose style inventory equals the template's; template bytes unchanged | Ignores the chosen template: the inventory differs | No document: fails |
| DC006 | 1 linked occurrence shows the field value; a renamed column expires the update | Ignores the schema: the update applies after the rename | 0 occurrences: fails |
| DC088 | Dragging the guide moves the attached objects; a locked object rejects the whole preview | Ignores the lock: unlocked objects move while a locked one is present | 0 objects move: fails |

Limit: WC061 also passes for a plugin that copies the template verbatim. That is correct behaviour for
instantiation, so the null holds only against doing nothing, not against a byte copy.

## Learnings for the lead (not recorded with projectash)

- `xtask joins` builds its defined-term set from backtick spans cut at the first character that cannot
  appear in a name. `Propose<text::ReplaceRange>` therefore yields `propose`, and the real marker
  `text::ReplaceRange` (sdk.md:2367) is never seen as defined. Either give the marker its own backtick span
  in sdk.md or teach the extractor to read generic arguments.
- document-api.md:1605 lists `Edit::field(at, FieldInit)` with no `FieldInit` definition, SDK marker or
  permissions row. It is a dangling API surface. Either define it or remove it.
- `textlayoutread` is a type name, used as the operation token because `doc.text()?.layout(..)`
  normalizes to `doc.text`. A named read marker such as `text::ReadLayout` would be clearer.
