# T3: WordCraft and DesignCraft join repair

**Answer: yes, on paper.** All 200 rows were checked against R5's three failure classes. 121 rows changed. The validator passes on the merged copy, with 0 repeated nulls in both studies and no drop in distinct shapes. 20 rows are capability gaps, below the threshold of 30, so the text-first order in plan/README.md stands. No row was run against an app. An independent sample review has not been done.

Output is in [T3-joins/](T3-joins/): `wordcraft.tsv` and `designcraft.tsv` (100 rows each, same header), plus `seams.tsv`. The seams file is the installed `joins/seams.tsv` as it stood at the end of this work (241 lines, including the CA and NC seams added while T3 ran), with 5 new seams appended (246 lines). Inputs: the installed joins (byte-identical to T1's output), [R5](R5-text-rereview.md) and its worksheet, [R1](R1-w12-review.md), [T1](T1-text-acceptance.md), sdk.md, kinds.md, document-api.md and permissions.md, with source read through `git --no-lazy-fetch show` at wordcraft `286aa1442625` and designcraft `3352c3c78dcb`. Times are from `date -u`. Started 13:49:45 UTC, finished about 13:58 UTC by that clock, which moved oddly slowly during the run.

## What changed

- **R5 replacement cells.** All seven are applied: WC112, WC119, WC126, DC025, DC016, DC017 and DC089. WC126 and DC017/DC025 also cite new seams.
- **R5 worksheet repairs.** All are applied: WC142, WC063, WC105, WC084, WC062, WC016, DC087, DC106, DC116, DC029, DC038, DC104 and DC086. DC108 (doubtful in R5) and DC061 (R5 asked for character units) were also repaired.
- **Plain replacement.** R5 ruled that `Propose<text::ReplaceRange>` covers plain replacement (sdk.md:2362-2370). 14 rows now use `text::replacerange`, because their fix is one plain value with no kept run. 11 replaced `text::rewriterange`: WC006, WC007, WC009, WC011, WC014, WC017, WC102, WC127, WC130, WC131 and DC063. 3 had no text operation before: DC094, DC095 and DC117. `text::rewriterange` stays where a run is kept (WC003, WC004, WC005, WC008, WC010, WC012, WC013, WC015, WC016, WC105, WC117, DC064, DC096, DC101). It was added where an edit had no text operation (DC059, DC098).
- **Operations the contract needs.** These operations were added:
  - `text::readchanges` (WC047)
  - `text::readlinks` and `text::refreshlinks` (WC064, WC076, DC002, DC100), for the keyed refresh in sdk.md:4029-4039
  - `data::merge` (DC001, DC013; sdk.md:4040-4046)
  - `mailings::insert_field`, `mailings::preview` and `mailings::letters` (WC063, WC107, WC119, WC141, WC142; sdk.md:4049-4063)
  - `common::structure` (WC085, DC025, DC056, DC058; document-api.md:2044, permissions.md:140)
  - `text::style` (WC069, DC027, DC109, DC110)
  - `io.importer` and `text::comment` (WC050)
  - `io.exporter` (WC048)
- **Host lists.** `vector.generator` lists no WordCraft host (kinds.md:547). WC082 and WC126 now use the native picture fallback, with `missing:native-editable-vector-insertion`. DC069 asked `vector.generator` for editable text items, which a path generator cannot make. It now keeps outlined word groups and adds `missing:generated-text-frames`.
- **Citations.** `cite.source` supplies records only: the host owns order, locators and style (kinds.md:1000-1003). WC021, WC022 and WC115 passed with no plugin because their fixtures started with citations already in place. They now start from an empty document and pick one of two records.
- **Unique nulls.** Eight nulls were shared between pairs of rows: WC026/WC116, WC028/WC061, DC055/DC057 and DC075/DC097. Each now names its own wrong artifact. `repeated_nulls` went from 10 to 0 in both studies.

## Count by class

A row can fix more than one class.

| Class | Rows | Meaning |
|---|---:|---|
| a | 63 | A do-nothing or input-ignoring plugin passed. Fixtures now use two distinct inputs or nondefault values, and the null names the artifact that plugin leaves. |
| b | 42 | The passing case needed a behaviour the row marks missing. Each now tests a bounded supported subset and reports or refuses the missing part. Where no subset exists, it tests the declared refusal now and the full route "when offered". |
| c | 31 | The operation contradicted API 4. These are the plain-replacement rows, added contract operations, host lists, MathML (DC029), state membership (DC104), mapped align (DC086) and the event producer (DC089). |

121 changed rows: 65 WordCraft, 56 DesignCraft. By combined label: 49 a only, 33 b only, 25 c only, 8 a+b, 5 a+c, 1 a+b+c.

## Capability-gap count (the decision observation)

Some rows cannot pass their defining behaviour without an operation the chapters lack. Today their only acceptance is a declared refusal or a report.

- **Count: 20 of 200.** 4 WordCraft: WC029, WC032, WC107 and WC119. 16 DesignCraft: DC016, DC017, DC025, DC028, DC029, DC056, DC078, DC086, DC089, DC103, DC104, DC113, DC114, DC115, DC122 and DC123.
- **Blocked rows.** DC005 and DC014 are blocked for network, not for a missing chapter operation. Counting them gives 22.

Either way the count is below 30. The text pair is a join-writing problem with a known gap list, not a capability gap. The text-first order holds.

Another 33 rows pass only on a bounded subset. The missing token names what the subset leaves out:

- **Private compose trials:** DC027, DC095, DC109, DC110.
- **Section-aware locators:** DC067, DC068, DC116.
- **Multi-document transactions:** DC066, DC111, DC119.
- **Ordered query drafts:** DC064, DC101.
- **Typed fields, through the mailings subset:** WC063, WC141, WC142.
- **Rich refresh:** WC064, WC076.
- **One row each:** WC062, WC067, WC069, WC082, WC084, WC112, WC126, DC038, DC051, DC069, DC088, DC094, DC108, DC117, DC120.

Some of these would move into the gap count if a reviewer judges the subset too narrow for the product. The most likely are the compose-trial rows and DC069.

Missing-operation tokens rose from 26 to 31 in WordCraft and from 47 to 57 in DesignCraft. This is deliberate: R5 asked for missing work to be marked, not hidden.

## Seams added

All five appear in the [T3 seams copy](T3-joins/seams.tsv). `xtask seams` verifies every symbol at its pin.

| Seam | File @ pin | Symbol | Used by |
|---|---|---|---|
| WC-25 | crates/engine/src/cmd/insert/objects.rs @286aa1442625 | `pub(super) fn icon(` | WC126. It rasterises the icon to PNG and calls `place_picture`. |
| DC-32 | crates/pdf/src/export/booklet.rs @3352c3c78dcb | `pub fn export_booklet(` | DC016, DC017. The native fixed saddle-stitch control. |
| DC-33 | crates/pdf/src/export/walk.rs @3352c3c78dcb | `pub(super) fn tag_tree(` | DC025, DC056. It builds the tag tree in first-appearance order. |
| DC-34 | crates/pdf/src/forms.rs @3352c3c78dcb | `FieldKind::TextField =>` | DC106. The native writer already writes typed widget fields. |
| DC-35 | crates/engine/src/cmd/states.rs @3352c3c78dcb | `pub fn specs() -> Vec<CommandSpec>` | DC104. Registers create, list, show, rename and release; there is no membership copy. |

DC087 now also cites DC-21 (`place_text`, which creates the `TextFrame` at line 562), as the native text-frame creation route.

## Validation

The merged copy is the installed joins dir, with T3's two tables and seams.tsv put in its place.

```
$ cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3   (binary already current)
$ tools/xtask/target/debug/xtask joins docs <scratch merged copy>
study       rows paper partial blocked host-only verified missing_operations acceptance_without_null distinct_shapes repeated_nulls
designcraft 100  0     98      2       0         0        57                 0                       97              0
wordcraft   100  0     95      0       5         0        31                 0                       85              0
$ tools/xtask/target/debug/xtask seams <scratch merged copy> ..
seams	245	verified
```

Baseline on the installed joins: designcraft distinct_shapes 95 and repeated_nulls 10; wordcraft 79 and 10. Statuses are unchanged.

## Falsifiable sample

Over the 121 changed IDs, sort by ascending `sha256("T3a:<id>")` and take the first ten.

| Row | Passing artifact | Do-nothing artifact |
|---|---|---|
| WC125 | 2 matches, each citing exactly one of the two admitted examples; both expire after the corpus changes | 0 matches |
| WC122 | One placed image whose crop bounds are the right half, with that aspect after reopen | No image placed |
| DC058 | Alt "Harbour at dusk" stored on the chosen object; linked image bytes unchanged | Object alt stays empty |
| DC098 | "harbour" replaces "harbor" across the two frames, with revision marks; one undo restores | "harbor" with 0 revision marks |
| DC016 | Today the host plan viewer draws two cells with distinct record keys. After the routes qualify, a press PDF with those keys, cut marks and a die separation | No plan cells and no press PDF |
| WC114 | New minutes document with headings "Budget" then "Hiring", each followed by an action block | No minutes document |
| DC087 | Labels "40 x 60 mm" and "90 x 30 mm"; after the edit and rerun, one label "90 x 50 mm" and none for the deleted frame | 0 labels |
| DC096 | The memory's target text, with two formatting sources kept after reopen | The source-language text, unchanged |
| WC061 | New document whose style inventory equals the chosen template's; template bytes unchanged | No new document, so no style inventory |
| WC084 | One native list with 3 items, the reviewed alt filled, the denied image unchanged, and contrast reported "not checked" | 3 plain paragraphs starting with typed bullets, and an empty alt |

In every row the two artifacts differ. Input-ignoring variants are in each row's null: for example DC087's constant label, and WC061 yielding the default template's inventory.

## Limits and what was not verified

- **Paper only.** Nothing was run against WordCraft or DesignCraft. Seam behaviour comes from reading pinned source, and only for the new seams and the R5-cited lines.
- **No independent review.** The 10% target is untested until a fresh sample review runs on T3-joins.
- **Rows checked but unchanged: 79.** They include R5's "ok" rows (WC002, WC013, WC026, WC094, WC123, WC133, DC061 before its unit fix, DC077, DC091) and the blocked DC005 and DC014. In these 79, the do-nothing and input-ignoring checks found no counterexample.
- **Doubtful operations.** DC072 (cross-reference insertion), DC080 (URL to hyperlink) and DC073 (table sort) keep the generic `command`. No chapter names a narrower marker for these edits. I did not confirm whether one should exist.
- **Insertion.** document-api.md:1680 says a standalone insertion uses an explicit caret with native affinity. WC012 inserts its comma inside a rewrite, by replacing the neighbouring grapheme with itself plus the comma, as the same paragraph allows. Within one style that is legal.

## Changed rows

One line per changed row: the cells changed and the failure classes fixed.

| Row | Cells changed | Class |
|---|---|---|
| WC003 | acceptance | a |
| WC006 | operations,acceptance | c |
| WC007 | operations,acceptance | c |
| WC009 | operations | c |
| WC011 | operations,acceptance | c |
| WC014 | operations | c |
| WC016 | acceptance | a |
| WC017 | operations,acceptance | a,c |
| WC021 | acceptance | a |
| WC022 | acceptance | a |
| WC026 | acceptance | a |
| WC028 | acceptance | a |
| WC029 | operations,acceptance | b |
| WC031 | acceptance | a |
| WC032 | acceptance | b |
| WC047 | operations,acceptance | c |
| WC048 | operations,acceptance | c |
| WC050 | operations,acceptance | c |
| WC051 | acceptance | a |
| WC061 | acceptance | a |
| WC062 | operations,acceptance | c |
| WC063 | operations,acceptance | a,b |
| WC064 | operations,acceptance | b |
| WC067 | operations,acceptance | b |
| WC069 | acceptance | b |
| WC076 | operations,acceptance | b |
| WC082 | operations,acceptance | c |
| WC084 | operations,acceptance | b |
| WC085 | operations,acceptance | a |
| WC086 | acceptance | a |
| WC087 | acceptance | a |
| WC089 | acceptance | a |
| WC090 | acceptance | a |
| WC091 | acceptance | a |
| WC092 | acceptance | a |
| WC093 | acceptance | a |
| WC098 | acceptance | a |
| WC100 | acceptance | a |
| WC102 | operations | c |
| WC103 | acceptance | a |
| WC105 | acceptance | a |
| WC107 | operations,acceptance | b |
| WC109 | acceptance | a |
| WC110 | acceptance | a |
| WC112 | acceptance | b |
| WC113 | acceptance | a |
| WC114 | acceptance | a |
| WC115 | acceptance | a |
| WC116 | acceptance | a |
| WC117 | acceptance | a |
| WC118 | acceptance | a |
| WC119 | acceptance,operations | a,b |
| WC121 | acceptance | a |
| WC122 | acceptance | a |
| WC124 | acceptance | a |
| WC125 | acceptance | a |
| WC126 | operations,seams,acceptance,evidence | c |
| WC127 | operations,acceptance | c |
| WC128 | acceptance | a |
| WC129 | acceptance | a |
| WC130 | operations,acceptance | c |
| WC131 | operations,acceptance | c |
| WC132 | acceptance | a |
| WC141 | operations,acceptance | a,b |
| WC142 | operations,acceptance | a,b |
| DC001 | operations,acceptance | c |
| DC002 | operations,acceptance | c |
| DC013 | operations,acceptance | c |
| DC016 | operations,seams,acceptance | a,b,c |
| DC017 | operations,seams,comparison,acceptance | a,c |
| DC025 | operations,seams,acceptance,evidence | a,b |
| DC027 | operations,acceptance | b |
| DC028 | acceptance | b |
| DC029 | operations,acceptance | c |
| DC034 | acceptance | a |
| DC038 | acceptance | a |
| DC039 | acceptance | a |
| DC051 | acceptance | b |
| DC055 | acceptance | a |
| DC056 | operations,seams,acceptance | a,c |
| DC057 | acceptance | a |
| DC058 | operations,acceptance | c |
| DC059 | operations,acceptance | c |
| DC061 | acceptance | a |
| DC063 | operations | c |
| DC064 | acceptance | b |
| DC066 | acceptance | b |
| DC067 | operations,acceptance | b |
| DC068 | operations,acceptance | b |
| DC069 | operations,acceptance | c |
| DC070 | acceptance | a |
| DC075 | acceptance | a |
| DC078 | acceptance | b |
| DC086 | operations,acceptance | a,b |
| DC087 | seams,acceptance | a |
| DC088 | acceptance | b |
| DC089 | operations,acceptance | a,c |
| DC094 | operations,acceptance | b |
| DC095 | operations,acceptance | b |
| DC096 | acceptance | a |
| DC097 | acceptance | a |
| DC098 | operations,acceptance | a,c |
| DC100 | operations | c |
| DC101 | acceptance | b |
| DC103 | acceptance | b |
| DC104 | operations,seams,acceptance | c |
| DC106 | seams,acceptance | a |
| DC108 | operations,acceptance | a,b |
| DC109 | operations,acceptance | b |
| DC110 | operations,acceptance | b |
| DC111 | acceptance | b |
| DC113 | acceptance | b |
| DC114 | acceptance | b |
| DC115 | acceptance | b |
| DC116 | acceptance | a,b |
| DC117 | operations,acceptance | b |
| DC118 | acceptance | a |
| DC119 | acceptance | b |
| DC120 | acceptance | b |
| DC122 | acceptance | b |
| DC123 | acceptance | b |
