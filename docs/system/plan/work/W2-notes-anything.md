# W2 · NoteCraft and Craft Anything joins, traced row by row

**Result.** I rewrote all 200 rows, each from its own product entry and the host source at the pin. The validator passes for both studies, with `acceptance_without_null` 0 and `repeated_nulls` 0. I added 41 seams: NC-09 to NC-42 and CA-10 to CA-31. All 240 seams resolve at their pins. I re-checked R4's 16 sampled rows against the rewrite. **0 have a wrong cell** and 4 cells are still open to dispute (§5). That re-check is my own, not an independent review.

The sampling bias hides more than a few missing workflows. **Craft Anything is not a code editor.** It is a clean-room study-and-rebuild app. It inspects a target, has a coding agent build a new project and checks the build against the original. All 100 sampled rows are VS Code extensions, so they ask for an editor, a caret and line decorations that the host does not have. Its real plugin surface is already built: WASM builder tools and build checks. The sample touches neither.

Outputs:

- `work/W2-joins/notecraft.tsv`, `work/W2-joins/craft-anything.tsv`
- `work/W2-joins/seams.tsv`: a full copy of `joins/seams.tsv` plus the 41 new rows

## 1. Validator output

The xtask was rebuilt at plugins-home `923a2a2`, which adds `repeated_nulls`.

```
$ tools/xtask/target/debug/xtask joins docs docs/system/plan/work/W2-joins
study           rows paper partial blocked host-only verified missing_operations acceptance_without_null distinct_shapes repeated_nulls
craft-anything  100  23    77      0       0         0        25                 0                       50              0
notecraft       100  9     89      1       1         0        45                 0                       93              0
$ tools/xtask/target/debug/xtask seams docs/system/plan/work/W2-joins ..
seams   240     verified
```

I also ran `xtask joins` on a merged copy: `joins/*.tsv` with the two W2 files and the W2 `seams.tsv` laid over it. It exits 0, and the other studies' rows do not change. The installed versions of these two joins scored `distinct_shapes` 8 and 6.

**Why Craft Anything has only 50 shapes.** 28 rows end up as `workspace@1,ui.panel` on `CA-24` (and sometimes `CA-21`). The rows were not filled from a template. Craft Anything offers one read surface for project files, the paged text reader `core_text_read`, and no editor. A Markdown preview, a CSV grid and a Maven module tree therefore need the same host operations. Each of those rows has its own acceptance check and its own named null.

## 2. Changed rows

All 200 rows changed in operations, ui, seams, refusal, saved, comparison and acceptance.

| Study | Scopes changed | Compute changed | Status moves |
|---|---|---|---|
| NoteCraft | 36 | 52 | partial→paper 9, partial→host-only 1 |
| Craft Anything | 61 | 21 | partial→paper 23, blocked→partial 1 (CA116) |

Operation shapes, before and after:

- **NoteCraft before:** the most common shape was `command,text::rewriterange` on 56 rows.
- **NoteCraft after:** no operation set appears on more than 3 rows.
- **Craft Anything before:** `doc.checker,ui.panel` on 36 rows and `ui.panel,ui.decorations` on 29.
- **Craft Anything after:** `workspace@1,ui.panel` on 28 rows, for the reason in §1.

Statuses mean the following:

- **paper:** both the host and API 4 lack the data or the surface.
- **partial:** a native route exists, and the API either defines the operation or names it as `missing:`.
- **host-only:** the host must build the feature natively before a plugin can have any form. Only NC077 uses it.
- **blocked:** only for a stated policy reason. Only NC032 uses it.

## 3. What the hosts actually offer

### NoteCraft at 544156880190

- **Command registry.** `crates/engine/src/commands.rs` has 73 command ids. They cover structure (`node.create`, `node.demote`, `node.place`, `node.copy`, `node.title`, `node.color`), page appearance (`page.paper`, `page.containers`, `page.columns`), reading (`ocr.refresh`, `ocr.text`, `search.query`, `search.spoken`, `tags.find`, `authors.find`), and `task.create`, `page.transcript` and `voice.*`. The old seam NC-04 (`enum Action`) contains editor keystroke actions only. It is now cited only where that absence matters (NC060, NC068, NC080, NC143) or where an action does exist (NC095 `SetTask`, NC018 cells).
- **Runs carry fonts and highlights.** `Span` has `font_family`, `font_size`, `colour`, `highlight` and `link` (NC-16). R4 said font families occur only in import code, which is too strong. `text::StylePatch` (sdk §7.5) can set face, size and fill, but has no field for highlight or language. So NC057 needs `missing:run-highlight-patch`. NC049 is `paper`, because the host's proofing language is one app-wide setting (NC-40).
- **Boxes have no stacking order.** `Container` holds x, y, width, a block count, a background flag and a group (NC-18). Native "Set Picture as Background" exists as `toggle_background` (NC-20), so NC075 is `partial`. "Bring to front" (NC077) is `host-only`.
- **Pages have no creation time or tags.** `NodeInfo` holds no creation time and no page-level tag (NC-37). That makes NC043, NC133 and NC101 `paper`.
- **Some features are absent.** NoteCraft has no outline folding, no multi-range text or picture selection, no comments, no favourites and no reminders. The nearest native route to a reminder is the `.ics` follow-up task (NC-33).

### Craft Anything at b8be97a8ce47

- **Project layout.** A project has `capture/` (the original), `app/` (the build) and `checks/round-N/`. The checks store `CheckResult` with `claims`, `unknowns`, `pages` and `artifacts`. The built-in checks are `WebVisualCheck`, `ScreenshotCheck`, `RunsCheck`, `SelfTestCheck` and the accessibility floor claim (CA-13 to CA-17, CA-23).
- **Plugins today.** `plugin.wit` has two worlds:
  - **tools:** become builder-agent tools with JSON input and output and no files (CA-12).
  - **checks:** receive the build as JSON (paths, sizes and the text of chosen extensions) and return only `passed`, `similarity` and `summary` (CA-11). A check cannot return a claim, a line anchor or an unknown.
- **Failed plugin checks are recorded as passing (X37).** This is confirmed at `crates/ai/src/rebuild/kinds/plugin_check.rs:61@b8be97a8ce47`: `Err(e) => CheckResult::new(…, true, …)`. The CA-10 seam records it, and every checker row's acceptance requires a check that traps to be recorded as not run.
- **No source view.** The person never edits or views the build's source in the app. The project screen opens the folder in the system file browser (CA-29). The workbench `code_view` is read-only and shows tool results (CA-19). This is why 23 rows moved to `paper` with `missing:project-source-view` or `missing:caret-edit-surface`: decorations, go-to-definition jumps, completion and modal keys.

## 4. R4's worst rows, before and after

| Row | Before | After |
|---|---|---|
| NC077 Bring to front | `command,text::rewriterange`; NC-01–04; partial; text-block null | `missing:page-object-order`; NC-18 (shows that no stacking field exists); **host-only**. Null: A stays below B |
| NC081 Subpage from selection | `text::rewriterange`; NC-04 | `text::selectedtext,missing:notebook-node-create,tx.link_range`; NC-10, NC-09 `make_subpage`, NC-25, NC-24. Null: no subpage and no link |
| NC134 Sort Notebooks | page-text template; NC-02, NC-04 | `missing:notebook-order-action`; NC-12 `Session::place_notebook` (the `ORDER_KEY` setting). Null: `notebook_order` still lists Zeta first |
| NC058 Search Multi-Keywords | `document.edit`; null asked for "approved links or hierarchy edits" | `query.project,job,…`; scope narrowed to `document.edit[report page]`. Requires exactly 2 rows. Null: no rows |
| CA116 Container Tools | `missing:editor-execution-integration`; **blocked**, with no null | `asset.template,command,patch::stage`; CA-20, CA-05, CA-24; **partial**. Requires Dockerfile and compose.yaml at absent paths, and refuses an existing Dockerfile. Null: neither file written |
| CA051 Tailwind | `missing:project-symbol-index`; definition-jump null | `text.completion,workspace@1,missing:caret-edit-surface`; **paper**. Requires `bg-red-500`. Null: empty item list |
| NC066 Change Font | NC-04, which has no font action; generic null | `query.project,text::style`; NC-16 `Span.font_family`. Null: heading runs still in the seeded Arial |

## 5. Falsifiable check: R4's 16 sampled rows

I re-checked operations, seams, status and null for each row against R4's own notes. There are 64 cells.

| Verdict | Rows |
|---|---|
| Wrong | 0 |
| Still disputable (4 cells) | CA082, CA084 and CA085 status `partial`: running tests stays refused, and the rows only import results. That is the host's own design, since the check round runs the build itself, but R4 called it overstated. CA051 status `paper` differs from R4's "partial ok", because Craft Anything has no caret to complete at. |
| Fixed as R4 asked | NC057, NC058, NC066, NC077, NC081, NC134, NC141, CA012, CA051, CA116 |
| Kept, already right | NC032 (blocked: student notebooks are other accounts' synced data), CA016, CA106 |

## 6. Workflows the biased sample misses

### NoteCraft

Onetastic macros make up 87 of the 100 rows, so the sample is mostly page-text macros.

| # | Workflow | Host seam | Operation it needs |
|---|---|---|---|
| 1 | Turn a page's handwriting into searchable text, and leave highlighter-only drawings as ink (R4) | NC-27 `refresh_ink`, NC-07 ink save | `ink::strokes` + `inference@1` Job. `missing:ink-text-evidence`: saved text anchored to the stroke revision |
| 2 | Write alt text for every picture that lacks it, from its OCR text | NC-28 `ocr.text`, NC-30 `set_alt_text` | `cx.recognise` + `common::Structure` alt-text edit |
| 3 | Make a reviewed transcript of a recording, linked back to recording time | NC-42 `page.transcript` | `inference@1` Job under `media.read`, anchored with `ink::seek`. `missing:transcript-anchor` |
| 4 | Import a OneNote, Obsidian or Joplin notebook with a loss report | NC-06 `write_pages` | `io.importer` + `job` + `batch@1` |
| 5 | Check a notebook for folder-rule problems and broken internal links | NC-08 `check_tree`, NC-25 | `doc.checker` over immutable tree windows |

The API also defines `study::cards` and `study::grade`, but no sampled row and no native route use them.

### Craft Anything

All 100 sampled rows are VS Code extensions, so the sample models a code editor instead of this host.

| # | Workflow | Host seam | Operation it needs |
|---|---|---|---|
| 1 | Compare the build's screenshots with the original capture and report the differing regions as a `CheckResult` (`WEB_VISUAL`) (R4) | CA-13 `WebVisualCheck`, CA-14 `block_diffs`, CA-26, CA-02 | `doc.checker` with `missing:visual-evidence-projection`: today a plugin check sees no pictures. A no-op must leave a seeded misplaced section unreported |
| 2 | Hold a website build to a stricter accessibility floor, such as focus order or contrast | CA-15 `floor_claim` | `doc.checker` + `missing:capture-tree-projection` |
| 3 | Compare console runs with normalizers for timestamps and paths | CA-17 `RunsCheck` | `doc.checker` over captured run records |
| 4 | Judge a game's self-test report against game-specific rules | CA-23 `SelfTestCheck` | `doc.checker` over the host-run report |
| 5 | Give the Study step a parser for an unknown file format in the target, saved as evidence | CA-12 tool route, CA-01 `load_evidence` | `command` (builder tool) + `missing:evidence-store-write` |

All five need CA-11 to return claims, anchors and unknowns, and CA-10 to stop recording failures as passes.

## 7. What the bias hides, in short

- **NoteCraft.** The template rows treated every macro as a text rewrite. The real routes are structure (`make_subpage`, `place_node`, `place_notebook`, `copy_node`), box geometry (`Container`) and appearance (`set_appearance`). Ink, OCR, voice and import, which make the host distinctive, have no sampled row. The rewrite turned up 15 distinct `missing:` capabilities. The largest is `missing:notebook-node-create`, needed by 13 rows.
- **Craft Anything.** VS Code extensions assume an editor. The rewrite therefore exposes gaps that matter only to that wrong model: `project-source-view` and `caret-edit-surface`. The gaps that matter to this host's real users are richer check results, visual evidence for plugins and truthful failure outcomes. Those surface only in §6.

## 8. Learnings for a future session

Report only. These were not recorded with `projectash learn`.

- **repo:plugins-craft-anything.** Craft Anything is a clean-room study-and-rebuild app with no source editor. Plugins are either builder-agent tools or build checks (`crates/engines/wit/plugin.wit`). VS Code extension references misdescribe it.
- **repo:plugins-notecraft.** NoteCraft `Span` already stores `font_family` and `highlight`. `Container` has no stacking order, and `NodeInfo` has no creation time or page tags.
- **project.** `xtask joins` treats any backticked term in the eight API chapters as a defined operation. Passing the validator therefore proves nothing about meaning, so review each operation name against its chapter.
