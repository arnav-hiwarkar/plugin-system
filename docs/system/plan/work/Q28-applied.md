# Q28 · Q27 follow-ups applied

Worker Q28, 13 December 2026, 14:27–14:31 UTC. Paper edits only. Nothing was built or run in an app.
Files written: `docs/system/sdk.md`, `docs/system/ui.md` (§15 table only), the FigCraft, GridCraft, SoundCraft and
Craft Anything app plans, and this file. Before copies and validator output are in `~/.cache/q28-1213/`.

Input: [Q27-applied](Q27-applied.md), section "Not verified and follow-ups for the lead".

## Result

All three items are done. No item needed a kinds.md change. No app plan promises a package theme on a trusted
surface, so ui.md §10 rule 1 is not contradicted.

## 1. `ui.filter` in sdk.md

| Where | Change |
|---|---|
| sdk.md:3629–3635 (new paragraph after the `ListSource::doc(query).text(..)` and selection paragraph, §7.2) | Defines `ui.filter(field: Prop<String>) -> ListFilter` and `ListSource::doc(query).filter(filter)`. The host keeps the draft, preedit, commit and query. Zero guest turns while typing, and no view turn carries the query. No commit event: on a filter change the host refilters, clears the list selection and retires row actions. `.filter(..)` exists only on `ListSource::doc`; a guest source uses `ui.search`. Links to ui.md §3.3 and §14.2 |
| sdk.md:4680 (module table, `ui` row) | Adds `ListFilter` after `ListSource` |

Match with ui.md: ui.md:524 (Filter row), ui.md:534–535, ui.md:1993–1995 (Finder code) and ui.md:2013–2016 say the
same things. One addition: ui.md calls the return value "an opaque filter" without a type name. sdk.md names it
`ListFilter`, because `Filter` is already taken by the resample filter (`Filter::Bilinear`, sdk.md:876). ui.md
needs no change for this. The field is typed `Prop<String>` to match `common::NAME: Prop<String>` (sdk.md, Type
table) and the Finder call `ui.filter(common::NAME)`.

Falsifiable test (brief): `grep -n 'ui\.filter' docs/system/sdk.md` gives one line (3629). `grep -n` in ui.md gives
524 (row) and 1993 (Finder). Both use one argument, the text field. Result: pass.

## 2. ui.md §15 rows

| Row | Line | Test | Null outcome |
|---|---|---|---|
| T49 | ui.md:2302 | `consent_sheet_ignores_package_theme`: a theme whose text equals its background; every §10 rule 1 surface in each mode and contrast | No package theme gives the same colours |
| T50 | ui.md:2303 | `plugin_report_cannot_render_as_decision`: "Allow access?" with Allow and Deny, once under a trusted sheet and once with three host cards | No report gives no card |

Pass conditions follow ui.md §10 rule 1 (ui.md:1618–1619) and §8 Notifications (ui.md:1210–1214). Source: CP1
§H2 and §H4 (CP1-ui-features.md:334, 336). T49 and T50 were unused before this pass (grep over `docs/`).

## 3. `asset.theme` at L0 in four app plans

Checkouts read at HEAD (`~/Projects/artCraft/work/main/<app>`): figcraft ae8b19181dc8, gridcraft 607466faeaf4,
soundcraft ccb07e4539fa, craft-anything bdcc20430428. None links `craft-theme-store` (the user theme library, CP1
§2). FigCraft, GridCraft and SoundCraft link `craft-theme` only to pass light or dark mode
(`framework.rs:166`, `:101`, `:110` respectively). Craft Anything does not link `craft-theme`.

| Plan row | Evidence (source, at HEAD above) | Decision | New row |
|---|---|---|---|
| figcraft.md:105 | The cited `dialogs.rs:282` opens Preferences. The theme choice there is Light, Dark or System (`dialogs.rs:383-387`). UI `Tokens` are fixed (`theme.rs`, "UI3 light and dark"). | **Neither offered. Moved out of L0** ("Not at L0: no user theme library") | figcraft.md:105 |
| gridcraft.md:47 | Workbook `Theme` (12 colours, heading and body fonts) at `crates/model/src/style.rs:116`, on `Workbook` at `workbook.rs:268`; Page Layout › Themes commands at `crates/engine/src/cmd/extra.rs:284-285`. App UI tokens are built-in only (`ui-egui/src/theme.rs`) | **Document theme: kept at L0**, narrowed to the workbook theme. App appearance marked not offered | gridcraft.md:47 |
| soundcraft.md:58 | `theme.rs` has a process-wide Dark or Light switch only (`theme.rs:491`) | **Neither offered.** Split out of the combined L0 row; theme row marked "Not at L0" | soundcraft.md:58–59 |
| craft-anything.md:42 | `ThemeKind` has two built-in themes, Studio and Studio Light (`theme.rs:17`) | **Neither offered.** Split out of the combined L0 row; theme row marked "Not at L0" | craft-anything.md:42–43 |

Hard counterexample (FigCraft): the plan row is about the app UI, not documents. FigCraft's document styling
(colour styles, variables with modes, `crates/doc/src/styles.rs`, `library.rs`) is real, but its plan covers it
under `asset.palette` (figcraft.md:101), not `asset.theme`. So no FigCraft document theme hangs on this row.

kinds.md: no host here offers loadable UI tokens, so the 7-host list (kinds.md `asset.theme` row) is not missing any
of these four. GridCraft's workbook theme falls under "Document themes: see each app plan". No kinds.md edit needed.

Decision-changing observation: none. GridCraft's kept row themes workbook cells and charts only, never a trusted
surface.

## Checks

| Check | Result |
|---|---|
| `xtask joins docs` before (14:27) | exit 0, 777 lines, SHA-256 `b119c5c2…bd182` (same as Q27 after) |
| `xtask joins docs` after, live tree | exit 0, differs on 7 rows (anicraft, craft-anything, figcraft, loopcraft, materialcraft, pdfcraft, texturecraft). The live tree changed under me: `plan/README.md` and `plan/joins/README.md` were edited by another writer during this pass |
| Isolated: copy of the live docs with only my 6 files reverted vs. with my edits | exit 0 both, byte-identical (`cmp`), SHA-256 `1d8eaa53…00493`. My edits change no validator output and add no new operation name to the defined set (`ui.filter` was already defined by ui.md) |
| AM2 and RV1 text counts in sdk.md, ui.md and the four plans | 0 before and 0 after in each file. No AM2 or RV1 lines were near any edit |
| Diff | sdk.md +9 −1, ui.md +2, four plans +6 −4 |

## Not verified

- The 7-row drift in the live validator output belongs to another writer; I did not trace which edit caused it.
- Whether trusted sheets read the active theme today is still not traced (CP1 §8). T49 states the requirement only.
- Whether `Report` can carry plugin actions at all in the SDK was not checked; T50 tries Allow and Deny as CP1 did.
- App plan seams were checked at the work/main HEADs above, not at the revisions the plans cite (none cited for
  FigCraft or Craft Anything).
