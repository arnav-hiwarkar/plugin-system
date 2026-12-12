# Revision 2: brief for the chapter pass

12 December 2026 · Historical working brief · Superseded by the [current contracts](README.md#find-the-right-contract)

This file preserves the instructions and spellings for an earlier pass. The checklist has been retired.
Use the [current SDK](sdk.md), including its [render notices](sdk.md#710-the-render-queue), for new work.

Revision 2 brings every chapter in line with the decisions taken after the needs research. One agent revises one
file. This brief is the whole instruction set those agents share; the task message adds only the file name.

## 1. What you are doing

You revise exactly one chapter of the Craft plugin system design (or one named group of app plans). The design is
paper: nothing is built, no code runs, you run no builds. When you finish, your chapter must agree with:

1. [decisions.md](decisions.md), all of D1 to D99. A later decision beats an earlier one. The original checklist assigned edits by chapter.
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
| Inference | extension `inference@1`, plan node `inference.infer(g, &model, inputs)` (`Op::Infer`), profile `craft-nn-1`, weights `asset.model`, model pack file `.craftmodel` |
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

## 8. Alignment pass

The twelve chapters were revised at the same time, and the lead took decisions D100 to D110 while they were being
written. This pass removes what is left of the differences. It is a narrow pass: apply the list for your file, check
your file against the other chapters as they now stand, and change nothing else.

Rules for this pass, on top of sections 4 to 6:

- sdk.md is the author surface (D51) and is finished for this pass. Where your file spells an author-facing name or
  signature differently from sdk.md, sdk.md wins, including where it differs from section 3 of this brief: for example
  `input::Source::PreEffect`, audio `Channels`, `temporal.anchor(g, ..)`, `g.blob(..)`, `FilePreview`, `Widget`,
  `cx.bound()` with `Bound::{Draft, Placement, None}`, `block.start`, `block.seek`, `block.stop`, `block.read` with
  `StreamFrames { samples, pending }` and `StreamSpec { slots, preload, fade }`, `cx.flushes_denormals()`,
  `out.read_back`, `cx.render_events()`, the events `NoteEnd`, `Choke` and `Midi`, `CopyMode::{Deep, Linked, Local}`.
- limits.md now holds every limit your chapter proposed, some with a changed value or name. Cite each by name with the
  value limits.md gives. Delete any table in your file that defines limits. Withdrawn names: `audio.late`,
  `audio.fault`, `build.descriptor` (use `describe.elapsed` and `describe.memory`), `log.activity` (use `activity.age`
  and `activity.records`), `consent.author_text` (use `consent.reason`).
- D109 and D110 replace the live-audio late rule and complete sample streaming. Read both rows and
  needs/audio-proof.md section 6. No chapter may still say that a late block is discarded, that lateness bypasses a
  placement, or that sample pages are mapped.
- If your file's list names something another file must do, it is already on that file's list. Do not edit it.

### engine.md

- D109: section 11.6 and wherever the late rule appears. The deadline is the device period of the path. A late call's
  output is kept. The host substitutes dry signal or silence only for a trap, a stop, or a missed helper block.
  Lateness never bypasses. `audio.stop` is measured in the call's own thread time. The meter shows peak and 99th
  percentile. `prepare` carries the denormal flag (`cx.flushes_denormals()`); the web rule is software flushing in
  `craft::dsp`. Committed memory and armed preload pages are touched before arm and kept resident (`audio.resident`).
- D110: section 6.6. Preload heads, streams started at an offset with a rate and stopped, read-ahead by the host
  loader, only consumed frames copied (`stream.fill`), nothing mapped, the miss rule and the disk meter, the named
  lossless formats the loader decodes (choose them and say so), `stream.page` in frames, `stream.slots`,
  `stream.preload`, `stream.requests`.
- The event record carries `NoteEnd`, `Choke`, `Midi` and ramps as sdk.md section 5.9 has them; `audio.events`.
- D106: `cx.checkpoint` returns `Paused` or `Cancelled` after saving; remove Open 7. D107 is superseded by D109;
  remove Open 8 and Open 10 if D109 settles them, and say what remains open on the web.
- D101: a capture of a Job is a folder of per-unit `.crec` files; captures mark Job seams. Section 15 says
  `craft-ext test --replay`; the command is `run --capture`.
- Descriptor: it runs in `craft-ext build`, not `pack` (D1, D40). Map a trapped descriptor to C0123 and an over-long
  one to C0124 (tooling.md section 2).
- The manifest table of section 3.2 gains the fields tooling.md section 2 and sdk.md section 3 define (`needs`,
  `layouts`, `model`, `pack`, `licence`, `store`, `stream` as slots, preload and fade).
- Helper recovery cites `helper.failures` and `helper.retry`.

### compute.md

- Section 8 (audio): drop "restore IEEE subnormal handling on Wasm entry" and the three-overruns policy; cite engine.md
  section 11.6 and D109. The `craft::dsp` list gains fast `log` and `pow`, a split-mode FFT and a non-uniform
  partitioned convolver.
- Plan nodes are spelled as sdk.md has them (extension-handle methods taking the graph). Buffer layout codes and
  `history_array` as engine.md sections 6.4 and 8.1 have them.
- Section 9: add the memory-estimate method `craft-ext check` prints and the fields of a model's `model.json`, as
  tooling.md cites them. If needs/models.md exists, read its "Operator set" and "Limits check" sections and add any
  operator in its groups (a) and (b) that `craft-nn-1` lacks, each with a fixture rule; list group (c) operators you
  leave out and the product classes that lose them.
- `plan.graph` is 64 inputs, 512 nodes, 2,048 edges and 8 streams.

### native.md

- D109 and D110 in section 8: late and stop per engine.md section 11.6; flush-to-zero set by the helper; pool pages
  are copied in, not mapped; the helper's audio workers get real-time scheduling and join the device workgroup where
  the system has one, and a profile that cannot grant it is offline only (the chapter starts the Linux worker at
  `SCHED_OTHER`). One helper per package per document; its cost is per helper, not per placement.
- Manifest field names are tooling.md's: `code.native[].resources { helper_memory, helper_threads }`.
- A helper Job follows D106.

### ui.md

- D109: the audio meter shows the peak and the 99th percentile and marks an overload; there is no bypass notice for
  lateness, only for a trap or a stop; add the disk meter for stream misses (D110).
- D102 as sdk.md spells it: `cx.bound()` with `Bound`; a command opens its page as its last act.
- D104: the `io.preview` trait is `FilePreview`; `Preview` is the host preview.
- Every `ViewCx` and `ToolCx` method, tool registration form and type this chapter introduced must exist in sdk.md
  with the same spelling. Where sdk.md lacks one, list it in your report; where it spells it differently, follow
  sdk.md.
- Activity retention is `activity.age` and `activity.records`.

### tooling.md

- The manifest `stream` record is slots, preload and fade (D110); add `.derives` (D97); `memory_max` per entry.
- Offers are per build target, `offers/<app>.<target>.json` (D105); `offers table` generates the host columns of
  kinds.md from them.
- Test host calls `host.data_state` and `host.file_changed`; `Tolerance::exact()` must exist in sdk.md section 9 or be
  dropped; colour layouts are declared in `Craft.toml` as sdk.md has it.
- The audio benchmark set is P1 to P21 of needs/audio-proof.md section 5; `bench --set audio` names them.
- D101: a Job capture is a folder with one `.crec` per unit.
- If needs/models.md exists, the model validator and memory report follow compute.md section 9.

### permissions.md

- `OwnFrames` covers the audio sample frames of a bound input (X-068). The operations sdk.md section 7 added are in
  the access table: `media::Pixels`, `media::Stats`, `files::Location`, `motion::Enqueue`, `common::AppState`,
  `common::SetAppState`; `Derived::People` (D97).
- A licence file: say what a `.craftlicence` holds and that the signature is Ed25519 over those fields (D68).
- Cite `store.index.user`; the audio link is `engine.md#116-live-audio-timing`.
- D103: an exporter may read back its own staged output by range; say why this gives it nothing new.

### persistence.md

- Section 4 fallback rows for `cad.feature` (last good exact result, marked stale; block a rebuild that needs it),
  `ui.decorations` (native badges; proceed), `asset.mesh`, `asset.bank` and `asset.font`.
- Format qualification rows for DeckCraft's native extension section and PdfCraft's sidecar and portable bundle.
- Limits by the names and values limits.md section 14 now has.

### adapter.md

- D105 in section 6.1: target-qualified offer filenames for the default target too.
- D109 and D110: late-output handling and stream routing seams.
- D108: an app that renders on its UI thread needs a render thread, because the UI thread cannot open a scope.
- `adapter.lines` is in limits.md.

### sdk-examples.md

- Every example must compile on paper against sdk.md as it now stands. In particular: (h) uses `JobEnd` with a
  checkpoint loop, `common::OwnFrames`, `cx.data_state()`, and no longer stores the previous drift for a frame that
  was not ready while reporting success; queries use `project::<T>()` with `#[derive(Projection)]` and leased handles
  for editable results; edits use `tx.set_many` where a list is written; (e) uses the one `Audio` trait with
  `Channels` and the D109 event layout; (i) uses `HitShape::rect`; (g) uses the question types of D45 and D81.
- Add two examples that the needs research showed are the common hard cases: (k) a filter with a designer page bound
  to its placement with a host preview and a preset grid (D78), and (l) a sampled instrument with stream slots and a
  preset bank (D110).
