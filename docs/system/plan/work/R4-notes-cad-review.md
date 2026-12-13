# R4 · NoteCraft, CADCraft, SolidCraft and Craft Anything join review

**Falsified: 20 of 40 sampled rows (50 %) have at least one wrong cell, well above the 15 % threshold.**

## Sample

Inputs: `plan/joins/{notecraft,cadcraft,solidcraft,solidcraft-fusion,craft-anything}.tsv`, the NC/CC/SO/CA rows of `seams.tsv`, `products/additions.tsv`, `needs/checks/{notecraft,fabrication}-workflows.md`, `kinds.md`, `sdk.md` and `document-api.md`. Host source was read offline with `git --no-lazy-fetch` at the pinned revisions (notecraft 544156880190, cadcraft 8273ef22d617, solidcraft fbbba21c490a, craft-anything b8be97a8ce47). No product pages were opened. Product facts come from the study rows, which are themselves cited.

Seed: `random.Random('R4-1213-<study>').sample(range(100), 8)` over each file's data rows.

| Study | Rows |
|---|---|
| notecraft | NC032 NC057 NC058 NC066 NC077 NC081 NC134 NC141 |
| cadcraft | CC064 CC067 CC092 CC096 CC102 CC112 CC114 CC119 |
| solidcraft | SO038 SO052 SO072 SO108 SO110 SO148 SO153 SO164 |
| solidcraft-fusion | FU109 FU112 FU119 FU121 FU135 FU151 SO012 SO019 |
| craft-anything | CA012 CA016 CA051 CA082 CA084 CA085 CA106 CA116 |

Each row gets 4 checks: operations (core workflow covered, or marked missing), seams (cited code supports the row), status, and `null:` (differs from the correct output and can be observed). That makes 160 checks, in `R4-notes-cad-review.tsv`.

## Counts

| Study | ok | doubtful | wrong | rows with a wrong cell |
|---|---|---|---|---|
| NoteCraft | 11 | 10 | 11 | 4 / 8 |
| CADCraft | 16 | 11 | 5 | 4 / 8 |
| SolidCraft (SOLIDWORKS) | 9 | 8 | 15 | 6 / 8 |
| SolidCraft (Fusion) | 15 | 10 | 7 | 4 / 8 |
| Craft Anything | 18 | 9 | 5 | 2 / 8 |
| **Total** | **69** | **48** | **43** | **20 / 40 (50 %)** |

Error rate (seed `R4-1213-<study>`): 26.9 % of checks are wrong, and 56.9 % are wrong or doubtful.

## Pattern

The joins were filled from a few templates per study. Each template's operations, seams and acceptance text are pasted unchanged. NoteCraft has 56 of 100 rows on `command,text::rewriterange`. Rows are wrong when a product was put in the wrong template:

- **The wrong kind.** These rows have a template that does not fit the product. Examples are a keymap (FU112), a solver (SO110, SO072), a transaction (SO153), a read-only query (SO148, NC058), a workspace order (NC134), an observer (CC119) and a page creation (NC081). Each was filed as a feature, an occurrence edit or a text-range rewrite.
- **Wrongly blocked.** Three rows are blocked as external services, but the studies describe them as local work: SO164 (CSV into a sketch), CA116 (Dockerfile scaffolding) and CC092 (point-cloud helper). Each hides either a doable row or a host gap.
- **Nulls that a do-nothing plugin passes.** SO148, SO072 and SO019 use "no-op leaves the occurrence and BOM unchanged". A correct read-only query or boolean does exactly that.
- **Seams that do not hold the operation.** Rows NC066, NC077, NC081, NC134 and NC141 cite NC-04. Its `enum Action` (`crates/ui-egui/src/pageedit.rs:4147@544156880190`) has no font, mark, stacking, page or notebook action. The native subpage route (`engine/src/commands.rs:188`) and the native notebook order (`engine/src/session.rs:31`) are not seams at all.
- **`cad::manufacturing` misread.** In document-api.md:2106 it means PMI datum and tolerance records. The joins use it for CAM setups and toolpaths, and SolidCraft has no setup model.

On CAD specifically, rows that are real feature or construction work express exact rebuild and topology identity well: CC112, CC114, FU151 and the SO-02/SO-03 seams. Rebuild and topology checks are also pasted into rows that need neither, for example a shortcut and a sketch import. CADCraft's CC-10 is described as associativity maintenance. At `crates/engine/src/assoc.rs:183-189` it is a sorted snap lookup cache.

## Worst three, with corrected cells

1. **SO148 CodeStack Find Where Used** (`joins/solidcraft.tsv:92`). A do-nothing plugin passes.
   - operations: `doc.cad,ui.panel` (read-only), scopes `document.read`
   - acceptance: `Use one component in subassemblies A and B, not C. Require exactly the paths to A and B for the active configuration, and refuse an ungranted parent. null: No-op returns no paths.`
2. **SO019 Cut/Join by Component** (`joins/solidcraft-fusion.tsv:90`). The template is wrong and the null is wrong. The native `FeatureKind::Combine` exists.
   - operations: `cad.feature,command` with `document.read,document.edit`. Seams: `SO-01,SO-02,SO-03,SO-04,SO-06`
   - acceptance: `Cut the target with an overlapping tool component. Require the target volume to fall by the overlap volume and the face count to change, with the tool occurrence unchanged. Retire the tool face and require refusal. null: No-op leaves the target volume and face count unchanged.`
3. **SO164 Import Points Cloud From CSV Into Sketch** (`joins/solidcraft.tsv:100`). It is blocked for no reason.
   - operations: `command,io.importer` with `document.read,document.edit,files.read`. Seams: `SO-05,SO-07`. Status `partial`
   - acceptance: `Import N rows into the active sketch. Require N points at the file coordinates in the sketch frame, and atomic refusal of a file with one bad row. null: No-op adds no sketch points.`

Close runners-up are NC077 (no stacking order exists in the host, yet the row is partial), CA116 (blocked although only two local files are written) and SO052 (a configurator filed under the CAM template).

## X13 verdict

**The bias is confirmed for both joins, and it shows in the rows.**

- **NoteCraft.** 87 of 100 rows cite getonetastic.com, and 7 of the 8 sampled rows are Onetastic macros. The sample is dominated by page-text macros: 56 rows share the `command,text::rewriterange` template. Ink, the host's distinctive surface, gets one row by name (NC079), and NC-07 is cited by only 4 rows. **Missing workflow: handwriting to text.** The use is to recognise a page's ink strokes into searchable text, with highlighter strokes left as ink. NoteCraft already does this natively (`crates/engine/src/commands.rs:745`). It needs `inference@1` or ink analysis (sdk §5.14) and saved evidence anchored to the stroke revision, which is the NC-07 risk.
- **Craft Anything.** All 100 rows are VS Code Marketplace extensions, so the joins model an editor host. A2 itself says the host's real surface is project evidence (`A2-families.md:41`). The rows split into language services, test explorers and views, and most are refused or `missing:`. **Missing workflow: a visual check plugin.** The use is to compare a project's captured screenshots with the target capture and report the regions that differ as a `CheckResult`. This is the host's own `CheckResult::WEB_VISUAL` with screenshot files (`crates/engine/src/workspace.rs:334,344@b8be97a8ce47`). It needs `doc.checker` over `CA-02` evidence. A no-op would leave a seeded misplaced element unreported.

## Not checked

Product claims were not checked against live product pages. Seam symbols were read only around the cited lines. The CA-06/X37 doubt is carried from the LEDGER and was not re-read.
