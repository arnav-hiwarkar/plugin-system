# Revision 2: brief for the chapter pass

12 December 2026 · Working brief, not part of the design · Under [the spine](00-spine.md)

Revision 2 brings every chapter in line with the decisions taken after the needs research. One agent revises one
file. This brief is the whole instruction set those agents share; the task message adds only the file name.

## 1. What you are doing

You revise exactly one chapter of the Craft plugin system design (or one named group of app plans). The design is
paper: nothing is built, no code runs, you run no builds. When you finish, your chapter must agree with:

1. [decisions.md](decisions.md), all of D1 to D99. A later decision beats an earlier one. The table "Pending small
   fixes" names edits owed by chapter.
2. [limits.md](limits.md). It is the only home of numeric limits (D56).
3. The names in section 3 below.
4. [00-spine.md](00-spine.md), except where a decision after D55 changes it; the lead is updating the spine in
   parallel.

## 2. Read, in this order

1. This brief.
2. decisions.md, whole. Then limits.md, whole.
3. In [needs/GAPS.md](needs/GAPS.md): section 2, every theme whose "Chapters" line names your file.
4. In [needs/CONTRADICTIONS.md](needs/CONTRADICTIONS.md): every row whose Places or Fix names your file.
5. Your file, whole.
6. Other chapters only where you must check a name or a boundary. Do not edit them.

## 3. Names fixed for this pass

Many agents write at once, so new names are fixed here. sdk.md is the author surface (D51) and will contain exactly
these. Use them as written; do not invent a second spelling. If you need a name that is not here, choose it, use it,
and list it in your report.

| Area | Names |
|---|---|
| Access markers | `common::OwnData`, `common::OwnFrames` in `type Access` (D60) |
| Paged reads | `query.project::<T>()` returns `Page<T>` of plain values; `query.page()` returns leased handles |
| List edits | `tx.set_many`, `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove`, `tx.rows_write`, `tx.items_patch`, `tx.move_rows` |
| Jobs | `cx.checkpoint(&cursor)`, `cx.cursor::<T>() -> Option<T>` on resume, `JobEnd::{Done, DoneWith(report), Partial(result)}` |
| Placement data | `tx.set_placement_data`, `cx.data::<T>()`, `cx.data_state() -> DataState::{Fresh, Stale(StaleReason), Missing}` |
| Blobs | `tx.placement_blob(placement, name) -> BlobWriter` (`write_page`, `finish`); `cx.blob(name) -> Blob` (`read(range)`, `len`); in `plan`, `plan.blob(name, range)` is a buffer input |
| Files | `FileRef::read(range)`, `FileError::Changed`, `FileRef::snapshot()`, `FolderRef::list(page)`, saved `Location`, `cx.location(name)` |
| Store | `cx.store(Scope::{User, Library, Project})`, then `.cache()` or `.index()` |
| Inference | extension `inference@1`, plan node `plan.infer(model, inputs)` (`Op::Infer`), profile `craft-nn-1`, weights `asset.model`, model pack file `.craftmodel` |
| Licence | `cx.entitlement() -> Entitlement::{Licensed { features, until }, Trial { until }, None}`, file `.craftlicence` |
| Expressions | `ExpressionPlan { source, bindings, enabled }`, `expr.authored()`, `expr.evaluated(time)`, `expr.sample(times)`, `DraftRef`, kind `expr.function` |
| Motion | `Key { id, time, value, ease_in, ease_out, interpolation, roving, label }`, `tx.apply_fragment`, `tx.relink`, `tx.duplicate_tree(roots, CopyMode) -> IdMap`. A controls entry is a `raster.effect` whose `plan` returns `Graph::passthrough()`; the host takes it out of the render |
| Render queue | `tx.enqueue(RenderRequest)`, `RenderEvent::{Started, Progress, Finished(Receipt), Failed}`; exporter input `Streams` (picture and sound) or result `MuxPlan`; extension `sound@1` with `plan.sound(source, window)` |
| Export plans | `FamilyPlan::{Imposition(page::Imposition), Toolpath(cad::Toolpath), Placement(vector::Placement)}`; extension `chain@1` for an exporter that filters another's staged output |
| Publication | `Publication`, `Receipt`; `const PUBLISH: Publish` on the exporter trait, `Publish::AllOrNone` (default) or `Publish::PerItem` |
| Large pixels | `RasterSource`, `cx.render(graph) -> RasterSource`, `cx.raster_writer(size, layout)` |
| Pages and preview | `cx.open_page(page, Bind::Draft(draft))`, `Bind::Placement(id)`; `Preview { source, overrides, region, scale }`, `PreviewSource::{Placement, Entry, Stack, Item, Plan}`; widget `ui.preview(..)`; extension `view3d@1` |
| Render on request | `cx.pixels(target, RenderSpec { region, scale, isolate, trim })`, `cx.stats(target, StatSpec)` |
| Processor inputs | `Coverage::{Selection, Mask}`, `Source::PreEffect`, parameter type `IdMatte`, layout `mosaic16` under `raw@1` |
| Colour layouts | `Layout::{Rgba32f, Cmyka32f, Lab32f, Gray32f, Spot(n)}` |
| Tools | `PointerEvent::Hover`, `Hit { part }` with `Part::{Anchor, HandleIn, HandleOut, Segment(t)}`, `StrokeTarget::{Layer, Mask, Channel, Selection}`, `PointerEvent::Tick`, extension `pick3d@1` (host surface query), `AppState::{Foreground, Background, Brush}` |
| Temporal | `plan.anchor(input, time)`, `Op::LayerAtlas`, declared `time_map` |
| GPU simulation | `Op::Sort`, `Op::Bin`, `Op::Scan` under `gpu-compute@1`; `asset.mesh` for 3D geometry; `rays@1` reserved |
| Nesting | `Op::Entry`, `Published` inner parameters, under `nest@1` |
| Audio | `Event::{NoteOn, NoteOff, Pressure, NoteExpression, Param, ParamRamp, Modulation, Transport, Tuning}`; `AudioLayout::note_input()`, `AudioLayout::side_input()`; `StreamSlot`, `block.request(slot, page)`, `PageState::{Ready, Pending}` under `streaming@1`; `asset.bank` |
| Widgets and shows | per-author records; `ShowEvent::{Visit, Reveal}` under `show@1` |
| Text | `TextRange`, `DataLink`, `tx.link_range` |
| Tables | `table.fork`, sheet create, rename and reorder |
| PDF | `page.print_facts()`, `common::Structure`, `page.marks()`, `page.measure_scale()`, `page.signing_state()`, `cx.host_flow(Flow::Sign)` |
| Host services | `cx.recognise(raster) -> Vec<Word>`, `cx.fonts()`, `asset.font` |
| External edit | `cx.edit_in(file_type, EditMode)`; a host action |
| CAD | buffer `curves64`; `entity@1` ids with a generation |
| Others | `Connector { schema, pull }`; display list `Target::{Screen, Print, Plot}`; `PresetMode::{Merge, Replace}`; `duplicate(id, place, CopyMode)`; the `surface` shader interface |
| Extensions added to the list | `anim@1`, `sound@1`, `chain@1`, `pick3d@1`, `rays@1` (reserved) |

## 4. Rules for the text

- Plain words, short sentences. No marketing. Numbers carry units.
- Wrap prose at 120 columns. Tables and code blocks are exempt.
- A limit is written as its limits.md name with the value beside it, for example "`job.cursor` (1 MiB)". Remove every
  number that restates a limit differently. If your chapter needs a limit that limits.md lacks, name it, give a value
  and list it in your report; do not edit limits.md.
- Code samples are Rust with no comments of any kind. Names are ours: never another product's SDK names.
- Kind and extension versions are `@major.minor` in manifests and offers and `@major` in prose.
- Plugins get no network. The network, local-service and device brokers are specified and refused (D67).
- Keep the chapter's section numbers stable where you can; other chapters link to them. If you renumber, say so.
- Delete text that a decision made obsolete. Do not leave both forms. Remove "requests to the lead" that a decision
  answered; keep only what is still open.
- Do not mark anything as built, tested or measured. Do not claim a check you did not run.
- Add or update a short "Revision 2" note at the top of the file: the date and the decisions applied.

## 5. Boundaries

- Edit only the file or files named in your task. Read anything.
- Do not commit, push, branch or run git commands that change state. The lead commits.
- Do not run builds or tests. Text checks are fine: line length, links and anchors, duplicated limits.
- You may search the web for facts about public formats and products. Never put our project, repository, app or
  people names in a query.
- If a decision is wrong or cannot be applied as written, apply the nearest thing that works and report it. Do not
  stop to ask.

## 6. Report

End with a short report, in this order:

1. What changed, by section, in a few lines.
2. Decisions you could not apply as written, and what you did.
3. New names or limits you introduced.
4. Things another chapter must change for yours to hold, one line each with the file name.
5. Checks you ran and what they showed.

## 7. App plans

This section applies only to agents revising files in `apps/`. An app plan says what one app offers and how its
adapter is built. In revision 2 each plan must:

1. **State its offer in one place.** A table of the kinds the app hosts with the slot and the adoption level, and a
   second table, "Extension offers", listing every extension the app offers, on which kind, at which level. Start from
   the host columns of kinds.md sections 2, 3.2 and 6, which are the registry's proposal for your app, and confirm or
   refuse each row. No offer is conditional (D95): it is offered at a named level or it is not offered. Where you
   refuse what kinds.md lists, or offer what it does not, say so in your report.
2. **Apply the decisions.** D56 to D99 and the lead decisions after them, the names in section 3, limits by name.
   Remove requests a decision answered (X-102) and every promise no shared chapter backs. Editable points are tool or
   `interact@1` handles, never `ui.overlay` (X-103). Fix every row of needs/CONTRADICTIONS.md that names your files.
3. **Say where each new host obligation lands in the app.** adapter.md sections 2 to 5 list the seams revision 2 adds
   (paged reads, Job units, blobs and stamps, saved locations, the store, inference, RasterSource, bound pages and
   host preview, publication, and the family additions). For each one your app needs, name the app module or type
   that will carry it, from the app's source where the repository is in the workspace
   (/home/ash/Projects/artCraft/work/plugin-system/plugins-<app>/, read only), and its level.
4. **Recount coverage honestly.** Read the needs study and its check for your ecosystem (needs/README.md names them)
   and the themes of needs/GAPS.md that name your app. Replace the plan's coverage claims with three counts for the
   checked product rows of your app: buildable, buildable with a stated loss, blocked, each after revision 2, with
   the decision that moved each row. A row moves only if a named contract in a shared chapter now backs it. Rows
   that need the network, devices or scripts stay blocked or lossy and say so.
5. **List recommended inventory additions.** needs/GAPS.md section 6 has a row per app. Add them as a short table
   "Recommended inventory additions" (the inventories in docs/redesign/ are not yours to edit).
6. **Keep the first steps concrete.** End with the ordered first work packages for the app's adapter, each with the
   proof that closes it. After Effects work (EffectCraft) comes first in the suite; say what your app can reuse
   from it.
