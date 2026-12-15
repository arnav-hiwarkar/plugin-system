# D36b · Portability probe: WordCraft

> **Integrator note (Fable, 15 December 2026).** Task SUP-W (Opus 5.5 High, Mac), written 07:31 UTC. Independent probe
> of the shared contract against WordCraft `26fd9123a6e3`. Checked on receipt: no private paths, line lengths, links.
> Two hazards it reports in an existing bridge are inferred from source, not run. The probe did not see the common-
> foundation draft (D35), by design. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task SUP-W · pin `wordcraft` 26fd9123a6e3 (clean), compared with plugins-designcraft
90f445eefa6a and plugins-photocraft f488dbacd4bb, design docs at plugins-home 931edee · independent probe, not
reviewed; source reading only. Nothing was built or run. Every line count is a `wc`/`grep` count at the pin;
every size is marked *estimate* or *arithmetic*. "H" below means `plugins-home@931edee:docs/system/`.

## 0. Answer in brief

WordCraft can host the **session half** of the contract (commands, panels, checkers, jobs, receipts, placement
states) with adapter work. It cannot host the **request half of D04 r2 as written**, because the ticket, the
admission and the check are shaped for frames and tiles, and because WordCraft has no durable node or range
identity, no change attribution beyond one author string, and a snapshot undo stack that cannot group a Job's
units around a user's interleaved edits. Counts over 30 classified cells (section 2): **4 shared as is,
10 profile, 5 adapter, 6 native change, 3 not applicable, 2 cannot host.**

## 1. The editor at the pin

### 1.1 Document model

- `Document` owns `body: Blocks`, `last_section`, `parts` (headers, footers, notes, text boxes, comment bodies),
  shared `styles` and `numbering`, `comments`, `revisions`, `settings`, `core`, bibliography `sources`,
  `custom_props`, `media`, verbatim `passthrough` parts and `glossary` (`wordcraft/crates/doc/src/lib.rs:103-151`).
- A block is `Para` or `Table` behind an `Arc` (`wordcraft/crates/doc/src/block.rs:7-27`). A paragraph is one
  UTF-8 `text`, a `runs` list of `{len, props}`, `props`, `mark`, inline `objects` and an optional section end
  (`wordcraft/crates/doc/src/para.rs:28-45`; `Run` at `wordcraft/crates/doc/src/para/run.rs:33`).
- `rev` on a paragraph is a cache counter, skipped by serde and by `==` (`wordcraft/crates/doc/src/para.rs:43-56`).
- Inline objects carry everything that is not plain text: images, shapes, `Field {instr, result, locked, dirty}`,
  range fields `FieldStart`/`FieldEnd`, content controls, note references, bookmarks, comment anchors, editing
  permission ranges, equations, ruby and `Opaque` foreign XML
  (`wordcraft/crates/doc/src/para/inline_object.rs:86-213`).
- Range fields hold ordinary content between two markers and may span paragraphs; orphans are legal in the model
  and balanced only by writers (`wordcraft/crates/doc/src/fields.rs:1-8`, `:18-27`).
- Content controls carry `id`, `tag` ("a name for programs") and `lock` (`wordcraft/crates/doc/src/control.rs:225-232`).
- Tracked changes: a run's `ins`/`del` is an **index into `Document::revisions`**
  (`wordcraft/crates/doc/src/props/char_props.rs:357-362`). A `Revision` is `{kind, author, date, move_name,
  date_utc}` (`wordcraft/crates/doc/src/review.rs:27-50`). Accept/reject compacts and renumbers that array
  (`wordcraft/crates/engine/src/cmd/review/changes.rs:974`). Comments: `{author, initials, date, parent, resolved,
  part, durable_id}` (`wordcraft/crates/doc/src/review.rs:5-23`).

### 1.2 Positions, selection, layout

- A position is `Pos {story, path, off}`: story `Body` or `Part(u32)`, an **index path** `[block, row, cell,
  block…]` and a byte offset (`wordcraft/crates/doc/src/position.rs:6-60`). Inserting a paragraph above shifts every
  later path. There is no general position-mapping function through edits (searched `map_pos`, `remap*`: only
  revision, media and note remaps exist, e.g. `wordcraft/crates/engine/src/cmd/review/changes.rs:461`).
- The only things that move with text are **inline markers**: bookmarks, content controls, field markers, comment
  anchors, permission ranges. They are the native durable range anchors.
- Selection is text positions, cell ranges and column blocks (`wordcraft/crates/engine/src/doc_state.rs:7`, `:54`).
- Layout is incremental with a per-paragraph key (`wordcraft/crates/layout/src/cache.rs:9`). Page fields (`PAGE`,
  `NUMPAGES`, `PAGEREF`…) are resolved inside layout with at most 3 extra passes each
  (`wordcraft/crates/layout/src/cache.rs:193`, `:258-264`). Rendering is CPU raster from the display list
  (`wordcraft/crates/render/src/lib.rs:312`); PDF walks the same list (`wordcraft/docs/architecture.md:56-62`).
- "Update Field" reads one page layout and writes results back once; there is no convergence loop for it, and it
  runs only on command (`wordcraft/crates/engine/src/cmd/references/fields.rs:395-410`;
  `wordcraft/crates/engine/src/cmd/references.rs:98-100`).
- A preview path already exists: run a command on a copy and lay it out, leaving document, selection, undo and
  Repeat untouched (`wordcraft/crates/engine/src/session/layout.rs:165-186`).

### 1.3 Commands, undo, tracking

- One entry point: `Session::run(id, params)` for UI, CLI, MCP and the control channel
  (`wordcraft/crates/engine/src/session/run.rs:79-82`). A `CommandSpec` has `id, label, location, shortcut,
  params: &str, mutates: bool, enabled, run` (`wordcraft/crates/engine/src/lib.rs:102-118`). **`pure()` means
  "navigation, view, export"**, so Save As and Export PDF are not mutating and carry no effect class
  (`wordcraft/crates/engine/src/lib.rs:135-139`; `wordcraft/crates/engine/src/cmd/file.rs:100-106`).
- 686 distinct literal command ids (count: `CommandSpec::new("…"` in engine and ui-egui).
- A mutating command snapshots document, selection, both stacks and flags, checkpoints one undo step, catches a
  panic and restores everything on error (`wordcraft/crates/engine/src/session/run.rs:164-222`, `:252`).
  Protection is checked before (`:148`); tracking is forced on under "trackedChanges" protection (`:151-152`).
- Undo is **whole-document snapshots** (blocks `Arc`-shared), at most 500 steps
  (`wordcraft/crates/engine/src/session/history.rs:9-33`; `wordcraft/crates/engine/src/doc_state.rs:291`). Joins:
  typing group, `join_next_undo`, `merge_undo_since`, `revert_since` (`history.rs:95`, `:230-243`).
- The document revision is a counter bumped by `touch` and restored on failure
  (`wordcraft/crates/engine/src/session/query.rs:69-72`, `:114-117`). No commit event or observer exists.
- Attribution: one session string `Session.author` (`wordcraft/crates/engine/src/session.rs:112`, set by
  `wordcraft/crates/engine/src/cmd/file.rs:34`). `new_revision` **reuses** an existing record with the same kind,
  author and timestamp second (`wordcraft/crates/engine/src/cmd.rs:205-222`).

### 1.4 Files, recovery, clipboard

- Opens docx/docm/dotx/dotm, doc, txt, md, html, rtf, odt, tex, xml and native JSON; saves the same family plus
  pdf and png, not doc (`wordcraft/crates/engine/src/io.rs:10-36`). DOCX now delegates to craft-libs `craft-docx`
  and `craft-wordmodel` (`wordcraft/crates/docx/Cargo.toml:11-13`; `wordcraft/crates/docx/src/lib.rs:1-4`).
- Native JSON is serde over `Document` with `#[serde(default)]` and no unknown-field refusal: **unknown keys are
  dropped silently**; there is no format version field (`wordcraft/crates/engine/src/io.rs:315-326`).
- `passthrough` keeps foreign parts verbatim through DOCX and native JSON
  (`wordcraft/crates/docx/src/model_bridge.rs:466-501`); `kept` keeps unedited paragraph XML, never in JSON
  (`wordcraft/crates/doc/src/kept.rs:1-16`).
- Recovery writes `snapshot-<generation>.json` of the same serde on a worker
  (`wordcraft/crates/engine/src/recovery/desktop.rs:119-120`, `:281-285`); AutoSave and Version History are
  commands (`wordcraft/crates/engine/src/cmd/tools/specs.rs:76`, `:146`).
- Copy writes text, HTML and RTF flavours; paste reads them
  (`wordcraft/crates/ui-egui/src/system_clipboard.rs:165-175`).

### 1.5 Automation and existing extension paths

- **Macros** are `(command id, params)` lists, recorded at dispatch (`wordcraft/crates/engine/src/session/run.rs:379`)
  and replayed by `tools.macros` up to 10,000 steps, skipping only `tools.macros` itself
  (`wordcraft/crates/engine/src/cmd/tools/actions.rs:150-173`). `tools.macros` is `pure`, so a replay is N undo
  steps and a failure keeps the prefix (`wordcraft/crates/engine/src/cmd/tools/specs.rs:42-45`). Macros live in the
  session, not the document (`wordcraft/crates/engine/src/session.rs:223`).
- **MCP** exposes `execute` (any id) and `batch` with `keepGoing` (`wordcraft/crates/mcp/src/tools.rs:273-305`),
  headless or bridged to the window (`wordcraft/crates/mcp/src/lib.rs:1-6`); file roots confine paths
  (`wordcraft/crates/engine/src/file_access.rs:40`). A token-authenticated loopback **control channel** runs
  `engine.execute` (`wordcraft/docs/control-protocol.md:5-20`).
- **Zotero bridge**: the only shipping add-in that reads and edits the document. A worker thread speaks Zotero's
  loopback protocol; the window answers each call once per frame (`wordcraft/crates/ui-egui/src/zotero.rs:100-190`).
  One integration command is one undo step "Zotero", checkpointed at the first edit
  (`wordcraft/crates/zotero/src/bridge.rs:1-6`, `:173-178`). Field ids are positions in a document-order list and
  are renumbered **only when the field count changes** (`bridge.rs:135-141`). A replaced document refuses late calls
  (`zotero.rs:176-180`); only other Zotero commands are disabled while busy
  (`wordcraft/crates/ui-egui/src/app/command_board.rs:45`). Citations are stored as `ADDIN ZOTERO_ITEM CSL_CITATION
  {…}` range fields (`wordcraft/crates/zotero/src/lib.rs:10-13`).
- No plugin, Wasm or kit dependency exists (`wordcraft/Cargo.toml`, searched `plugin|craft-ext|wasm`). Office
  add-ins, VBA execution and co-authoring are listed gaps (`wordcraft/docs/gaps.md:156`). Hardened-runtime
  entitlements are empty, as for EffectCraft and PhotoCraft (`wordcraft/packaging/macos/entitlements.plist`).

### 1.6 The earlier host chapter, claim by claim (H `apps/wordcraft.md`, written at 286aa1442625)

Each line: claim → status at 26fd9123a6e3. Paths as the chapter gives them.

- Nothing in the chapter is built → **still true** (no plugin crate or dependency).
- Desktop entry `apps/wordcraft/src/main.rs:638` → **changed**: `main` is at `:642`.
- App depends on engine, doc, layout, render, ui-egui → **changed**: layout and render arrive through engine;
  the app adds proof, fonts, geom and control-key (`apps/wordcraft/Cargo.toml:14-23`).
- Codec crates docx, formats, pdf → **changed**: docx is a 2,529-line bridge (count) over craft-libs `craft-docx`.
- Craft UI 0.1.0 at craft-libs 823197fc (`Cargo.toml:51`) → **still true**.
- egui 0.37.0 at c4550042…, wgpu 30.0.1 → **changed** for egui (fork rev dab3e05b, `Cargo.toml:189-196`);
  wgpu 30.0.1 still true.
- Zero raster workers on web at `render/src/lib.rs:374` → **not found** there; `num_threads: 0` is unconditional
  at `:504`.
- `Document` owns blocks, fields, styles, revisions, sources… → **still true**, except that fields are inline
  objects, not a member.
- UTF-8 paragraphs with runs; `Pos` = story, path, offset → **still true**.
- `DocState` per tab with a process-local id → **still true** (`session/documents.rs:21`, `:41`).
- 683 distinct literal command ids → **changed**: 686.
- Snapshot undo with checkpoint and join → **still true**; cites drifted (`history.rs:59` is `drop_last_undo_step`).
- Guarded dispatch at `run.rs:242`, `:303`, `:348` → **changed**: the guard is `run.rs:121-260`.
- Outer commit notification at `run.rs:348` → **not found**: no commit event exists, only the `rev` counter.
- Layout, layout cache and render entry points → **still true**.
- Typed depth-bounded `.wcraft.json` → **still true** (`io.rs:31`; depth 192 at `:273`).
- `kept.rs:16` bounds retained paragraph XML → **still true** (64 MiB).
- Paragraph `rev` is not serialized and gives no durable identity → **still true**.
- Co-authoring is future work at `docs/gaps.md:142` → **still true**, now `:156`.
- Replace All at `cmd/edit.rs:853-923` → **changed**: `replace_all` at `:878`.
- Revision compaction at `review/changes.rs:977-990` → **still true** (`:974`).
- Merge picks the first case-insensitive header (`merge.rs:63-75`) → **still true** (`:67`); NEXT and SKIPIF
  moved to `:104-160`.
- Zotero listener `127.0.0.1:23116`, poll boundary, displaced document refuses → **still true**.
- Typed JSON ignores unmodeled data → **still true**.
- Macros recorded at `run.rs:360` → **changed**: `run.rs:379`.
- "`asset.macro` carries inert step lists" → design only; native macros are any-id lists with prefix commits.
- UI slot cites (`format.rs:509`, `home.rs:85`, `canvas.rs:595/618/828`, `options.rs:1155`, `nav.rs:235`) →
  **drifted**: the files exist but the lines hold unrelated code.

## 2. Contract areas classified

Classes: **S** shared as is · **P** profile · **A** adapter (lines are *estimates*) · **N** native change ·
**—** not applicable · **X** cannot host. "Blocker" names the frame- or pixel-shaped text.

Each item: number · area · **class** · the contract text that fits, or the blocker, and what a profile defines.

1. Session kinds (command, panel, job, checkers, `cite.source`, importer, exporter) · **S** · kinds.md
   `command@1`: "One named action that reads and edits the document in one transaction".
2. Processor kinds (raster, vector, audio, colour) · **—** · no frames or samples at the centre.
3. `element.field`, `element.widget` · **N** · the model has `Field {instr, result}` evaluated by a host
   `match` on field names; there is no plugin-owned field variant.
4. Request life cycle · **P** · blocker: the D04 ticket fixes "the output demand (region, scale, quality,
   layout)" and a "placement occurrence". Profile: a change ticket of document id, `rev`, IME epoch, selection
   epoch, tracking policy, protection generation and principal.
5. Reads · **P** · blocker: D04 Declare gives each read "a temporal basis, stage and edge rule". Profile: text
   scopes and windows (H `document-api.md` §7.5, paper only).
6. Results · **P** · fits: "A published change is one host transaction and one undo step". Blocker: D04 Check
   "Result layout, extent, finiteness, coverage of every requested tile". Profile: diff, tracking and
   protection validation.
7. Time · **—** · no clock in content; only the revision counter and revision dates.
8. Native save and recovery of plugin records · **N** · unknown keys are dropped and there is no version field
   (`wordcraft/crates/engine/src/io.rs:315-326`); recovery uses the same serde.
9. Placement identity · **N** · D19: "The durable address is (native document identity space, frame.id)".
   WordCraft has index paths only.
10. Placement states · **S** · D04: "A state belongs to **occurrence × evaluation generation × route**".
11. Undo of a command · **A, 150** · `run.rs` already snapshots and rolls back; wrap a plugin transaction as
    one synthetic command.
12. Undo of a Job across user edits · **X** · cause: snapshot history. H `document-api.md` §5: "All committed
    units of one run form one native undo step per destination … Preserve intervening unrelated edits."
13. Tracked-change attribution · **N** · `Revision` has one author string and records coalesce by author and
    second (`wordcraft/crates/engine/src/cmd.rs:205-222`).
14. Foreign formats (DOCX, ODT, RTF, HTML, MD, TXT, TeX) · **P** · blocker: D19
    `Fallback { rendition: SavedRendition?, measured: MeasuredFallback? }` leads with a picture. Profile:
    fallback = saved result runs; per writer carry, materialise or refuse.
15. Screen · **P** · blocker: D04 §2 "A consumer is any code path that shows, samples or writes a picture."
    Profile: an evaluation consumer reads the saved field result ("frozen").
16. Print and print to file · **P** · the same profile plus a refresh-before-print rule (manual today).
17. PDF and PNG export · **A, 80** · exports are `pure` commands; add a preflight that names stale or missing
    placements.
18. Other exports · **P** · per writer: carry the field (DOCX), materialise (HTML, MD, TXT, TeX, RTF) or refuse.
19. Clipboard · **N** · flavours are text, HTML and RTF; no record-carrying fragment and no paste remap.
20. Mail-merge output · **A, 120** · `mailings.finish` replaces the document (`replaces_document`,
    `wordcraft/crates/engine/src/session/run.rs:196`); evaluate per record, then freeze.
21. Automation (macros, MCP, control channel, CLI) · **N** · any id runs; a plugin principal must be
    unreachable from them or carried through them.
22. Panels, pages, status · **A, 350** · the native pane host and status bar exist.
23. Tools · **P** · blocker: D15 `Canvas` tools and handles work in document points. Profile: caret and range
    tools, hit test to `Pos`.
24. Jobs · **A, 250** · fits: D04 "A **live document revision** and an **immutable queued export snapshot** are
    different things". `Session` is single-threaded; reuse the Zotero worker-and-poll pattern.
25. Permissions · **P** · fits: D13b keeps `document.propose` as the "Least-privilege path for checkers and
    assistants". Profile: text scopes (section 4).
26. Runtime placement, desktop · **S** · D04 §4 option (b), one small signed runner process "that alone has the
    entitlement"; WordCraft's entitlements are empty too.
27. Runtime placement, web build · **X** · cause: platform. `wordcraft-web` runs in a browser; no runner process.
28. Memory and admission · **P** · blocker: D04 §3 "UHD working set" and `device.texels`. Profile: bytes per
    projection, `draft.bytes`, window count.
29. Receipts · **S** · H `document-api.md` §5: "A lost reply retrieves the matching receipt by invocation and
    batch digest."
30. Collaboration · **—** · none at the pin (`wordcraft/docs/gaps.md:156`).

Counts: S 4 (1, 10, 26, 29) · P 10 (4, 5, 6, 14, 15, 16, 18, 23, 25, 28) · A 5 (11, 17, 20, 22, 24) ·
N 6 (3, 8, 9, 13, 19, 21) · — 3 (2, 7, 30) · X 2 (12, 27).

## 3. Edits as the main result

### 3.1 The edit-transaction rule

1. A plugin edit is a staged diff against one ticket (document id, `rev`, IME epoch). The host applies it once
   through `Session::run` under a synthetic command id, so it is one checkpoint and all-or-nothing.
2. Under tracking it is recorded as new revisions with the user as author **and** a separate principal (entry,
   package digest), never merged with the user's records; it cannot toggle tracking or decide existing changes.
3. If `rev` moved while the plugin worked, the host remaps only through host-owned anchors and re-checks the
   expected text and evidence; anything else is `Conflict`, zero history, a notice.
4. Preview runs the staged diff on a copy (`session/layout.rs:171`); refusal (Cancel, protection, validation,
   revoke) leaves no history, no revision record and no dirty flag.

### 3.2 Why each clause

- **One undo step.** Native: `run_command` checkpoints once and restores on any error (`run.rs:164-222`). The
  danger is routing a plugin through `tools.macros` or MCP `batch`: both commit a prefix and make N steps.
- **Tracked changes.** Today a plugin edit would be attributed to `Session.author` and, within the same second,
  share the user's own `Revision` record (`cmd.rs:209-218`). Accepting "the user's" change would accept the
  plugin's too. A principal field on `Revision` (native) and a DOCX mapping are needed. The revision record
  WordCraft saves has author and dates only (`review.rs:36-50`), so the principal is WordCraft-private data
  carried beside it and the visible author stays the user; the UI must
  show "made by <plugin> for <user>". Protection that forces tracking (`run.rs:151`) applies to plugins as well.
- **Concurrent user edit.** Whole-document snapshots cannot rebase. Three options, in order of cost: (a) refuse
  on any `rev` change (first release); (b) remap through host anchors that are inline markers, which move with text
  by construction; (c) a real position map over committed edits (native, large). There is no (b) today for
  arbitrary ranges: a plugin must ask the host to *create* an anchor at capture, which is itself an edit.
- **Preview.** The copy-and-layout path exists natively and is the right base. A preview has no undo, autosave,
  recovery or export effect, matching H `document-api.md` §5 "Publication and preview".
- **Refusal.** `check_before` refuses outside editing exceptions (`run.rs:148`); content-control locks and field
  locks are further native vetoes. The plugin sees a typed refusal, never a partial apply.

### 3.3 Holding a range across edits

- **A checked sentence or proofing finding** lives in a session anchor: story, path and byte range plus the
  expected text, expired by any edit that touches it. Never saved.
- **A citation, linked value or template slot** lives in a host-owned inline marker pair with an opaque key,
  like `BookmarkStart`/`ControlStart` with `tag` today. It survives save, reopen, DOCX (as a content control or
  bookmark) and copy within the document with a key remap. This needs native change N2 (section 8).
- **The plugin's data for that range** lives in a placement record keyed by the marker key, in the document:
  in native JSON only after N3, in DOCX through a custom XML part kept in `passthrough`.

The plugin never stores a `Pos` or a path: both shift. It stores only the host key. The Zotero bridge shows what
happens otherwise: its ids are positions renumbered only when the count changes, so deleting one citation and
inserting another between two calls silently re-points an id (inference from `bridge.rs:135-141`; not run).

### 3.4 Is a placement meaningful here?

Yes: a live field or generated block (citation, bibliography, computed value) is a placement whose result is part
of the text flow. Rules:
- **Re-evaluated by the host only:** on explicit Update Fields, on a declared document event (source list or
  citation style changed), and before print or export when the user asks. Never inside a layout pass.
- **Layout consumes the saved result**, exactly as native fields consume `result` today. A changed width marks the
  paragraph dirty.
- **Page-dependent results** run a bounded outer loop: lay out, evaluate, lay out, at most a fixed number of
  passes like the native 3 (`cache.rs:258-264`), then mark unresolved. Today's Update Field makes one pass only.
- The record holds the saved result runs, the measured fallback (D19 `MeasuredFallback` fits as is) and the
  plugin's typed data; the bibliography is a range placement whose content is host text.

## 4. Permissions for text

Scopes between "selection only" and "everything", each a separate grant line:

1. **Caret window**: a bounded sentence or paragraph around the caret (providers while typing).
2. **Selection**: the selected ranges only, including disjoint ones and cells.
3. **Named story**: body, footnotes and endnotes, headers and footers, text boxes, each by role.
4. **Section or chapter**: a heading-bounded region chosen by the user.
5. **Visible body**: all body text in final view, without the items below.
6. **Opt-in layers**, never implied by 1–5: comment threads and their authors; tracked deletions and the authors
   and dates of every revision; hidden text; field codes and their payloads (Zotero CSL JSON includes library
   item URIs); document properties, custom properties and the last author; embedded media and passthrough parts.
7. **Edit** is separate from read and narrower: propose only, edit inside the read scope, or edit with tracking
   forced on.

A prompt must say, in plain words: which text the plugin will read (scope and the opt-in layers by name); whether
it may change text and whether its changes will be tracked and shown as made by it; whether it keeps anything
between documents (its store and settings); and which files it may write.

With no network a plugin can still:
- **Leak** by writing what it read into places that leave later: hidden text, custom properties, a passthrough
  part, field codes, alt text, a comment, a file through the broker, the clipboard, or its own durable store from
  which a later run in another document copies it out. Mail merge is a cross-person leak: one recipient's values
  in another's letter (H `apps/wordcraft.md` §4 already names this).
- **Damage** by bulk edits with tracking off; by silently changing numbers, quotations or citations; by inserting
  links or `INCLUDETEXT`-style fields that later read files; by rewriting a field result the user edited; by
  degrading a document so export or a later reader drops content.

Mitigations that are host-side: field and link creation through typed operations only; edits outside scope
refused; plugin-made revisions marked; store partitioned per document unless the user grants otherwise.

## 5. Two plugins walked

### 5.1 Written once for the raster editors: "Tidy names"

A `command` with a small panel: reads `doc.selection()?.nodes()`, renames with `tx.set_many(common::NAME, …)`
(H `sdk.md` §7.3 example). "The same package" here means the identical `.craftplugin` bytes and entry id binding
to a WordCraft offer that advertises `command@1` and the `common` family.

1. **Install.** Kit-level; WordCraft has no adapter, so nothing receives the package. With patch 1 the unpack and
   digest checks pass unchanged.
2. **Bind: first failure.** `common` assumes nodes with a `NodeId` and a `NAME` property. WordCraft has no node
   identity (`wordcraft/crates/doc/src/position.rs:6-60`) and its selection is text
   (`wordcraft/crates/engine/src/doc_state.rs:7`). The offer cannot advertise `common` honestly, so binding
   refuses with "not offered here".
3. **Run**, if an adapter projected styles, bookmarks and content controls as named nodes: works for those, but a
   renamed style or bookmark must also rewrite every reference to it (`STYLEREF`, `REF`, `PAGEREF`, `#bookmark`
   links), which `set_many` cannot express. A silent rename would break cross-references.
4. **Undo.** One step through the synthetic command (patch 2).
5. **Save and reopen.** Fine: the result is native data.
6. **Disable and upgrade.** Fine: accepted edits remain (kinds.md `command@1`, "Saved. B").

A data importer is worse: a raster `io.importer` yields layers or pixels, WordCraft needs a rich `Fragment`. Its
first failure is the result type at bind.

### 5.2 Written for WordCraft: a citation field that re-renders when the style changes

- **WordCraft**, after N2 to N4: yes. Fields, sources, bibliography and Update Fields exist natively.
- **DesignCraft**: not unchanged. Stories and durable text anchors exist
  (`plugins-designcraft/crates/doc/src/xref.rs:26`) and composition generates text
  (`plugins-designcraft/crates/doc/src/generated.rs:107`), but there is no Word-style field or bibliography.
  The render half could be shared; the refresh half could not.
- **EffectCraft, FilmCraft**: no. kinds.md lists source text and lower thirds as field hosts, but there are no
  pages, notes or bibliography, so a page locator means nothing.
- **PhotoCraft**: no. kinds.md does not list it as an `element.field` host.

Only the pure render function (`data → styled runs + spoken text`) is portable. Document-wide refresh, page
locators and bibliography placement are WordCraft-profile work.

## 6. Combined-feature failures

Each part works alone; the pair breaks. "Inference" means read from source, not run.

1. **Tracking × plugin bulk edit.** Plugin revisions coalesce with the user's record in the same second
   (`cmd.rs:209-218`); Reject All on "the user's" change also rejects the plugin's, and the reverse. Inference.
2. **Live field × copy and paste to another document.** The target lacks the plugin, the grant and the source
   entry (`Document.sources`, `lib.rs:119`); system clipboard flavours drop the record entirely
   (`system_clipboard.rs:165-175`). The pasted citation is plain text or names a source that is not there.
3. **Pagination × page-dependent plugin output.** A citation or authority entry with a page locator changes width,
   moves a page break and invalidates its own locator; Update Field writes once from one layout
   (`references/fields.rs:395-410`). Native page fields loop up to 3 times; a plugin field would not.
4. **Undo × user edit while a Job runs.** The Zotero pattern: checkpoint at the first bridge edit, the editor stays
   live, user typing pushes "Typing" steps, later bridge edits push nothing and so belong to the user's newest
   step. Undoing that typing also removes the bridge's later edits (`bridge.rs:173-178`, `history.rs:9-33`,
   `command_board.rs:45`). Inference.
5. **Missing plugin × hand-edited generated block.** A bibliography is ordinary text between markers
   (`fields.rs:1-8`). The user edits it with the plugin absent; when it returns, refresh overwrites the edits; if
   the user deleted one marker the field dissolves into text at the next save (`fields.rs:5-8`).
6. **Export to a format that cannot carry the field.** MD, TXT, TeX and HTML keep result text; reopening gives
   static text, and native JSON drops any unmodelled record key (`io.rs:315-326`). No writer reports the loss.
7. **Macro recording or Repeat × plugin command.** Dispatch records id and params (`run.rs:379`); Repeat and macro
   replay rerun the plugin with stale arguments and no fresh consent; a replay failure keeps a prefix
   (`actions.rs:165-171`).
8. **Tab switch × late reply.** `DocState` swaps documents under one `Session`; a reply must check document id as
   Zotero does (`zotero.rs:176-180`), or a reply lands in the wrong document.

## 7. What the shared core must not absorb, and what it is missing

### 7.1 Must not absorb

Each line: item → reason → where it lives instead.

- Word field-code syntax and switches → one format's grammar; other text hosts have none → WordCraft adapter
  and craft-wordmodel.
- Tracked-change kinds, move pairs, Word's coalescing → host semantics that differ from DesignCraft and from any
  timeline → a text profile plus WordCraft native code.
- Pagination and field convergence → a layout algorithm → WordCraft layout.
- Citation styles and bibliography rendering → domain logic → the plugin, or WordCraft native.
- Mail-merge record rules (NEXT, SKIPIF) → one app's feature → WordCraft.
- Byte offsets, grapheme maps, proof-run sentinels → text encoding detail → a text profile shared by text hosts.
- Restrict Editing ranges and content-control locks → host policy → WordCraft's native vetoes.
- The OOXML custom-XML carrier for records → one format → craft-docx.

### 7.2 Missing from the core, and general

1. **A change request with its own ticket and check**, not a render ticket with an edit attached (D04 §1).
2. **Principal on every published change**, carried into native history and any durable change log.
3. **Host-owned anchors as placement owners**: ranges, markers, timeline points; D19 assumes native node ids.
4. **Evaluation consumers, not pixel consumers**: the census must include clipboard, automation, merge and
   format writers for any placement whose result is read (DesignCraft text, FilmCraft titles too).
5. **A re-evaluation and convergence rule** for placements whose output feeds layout.
6. **Job undo on snapshot-history hosts**, decided once: separate labelled steps, an exclusive edit lease, or
   refusal of interleaving.
7. **Automation principal separation**: macros, Repeat, MCP and control channels must not replay a plugin
   entry as if the user had consented.
8. **Ownership of hand-edited derived content**: what refresh does after the user edited a result.

## 8. Adapter patch outline

All paths are relative to `wordcraft/` unless stated. Line counts are *estimates*.

Ordered patches: files · failing check it makes pass · lines (*estimate*).

1. **Adapter crate, offer, desktop bootstrap.** New `crates/plugin-adapter`; `apps/wordcraft/src/main.rs:642`.
   Check: a wrong-target or `common`-requiring manifest is refused at bind. 250.
2. **Plugin dispatch as synthetic commands** (row 11). `crates/engine/src/lib.rs:102-118`,
   `crates/engine/src/cmd.rs:65`, `crates/engine/src/session/run.rs:121-260`, `:379`. Check: one undo step; a
   failing seventh step leaves `rev` unchanged; Repeat and macro recording skip plugin ids. 200.
3. **Text projection and scopes.** Adapter, `crates/doc/src/position.rs`, `crates/layout/src/para/proof.rs:21`.
   Check: hidden-text, tracked-deletion and comment canaries are absent from every window. 600.
4. **Staged edit, ticket check, preview.** Adapter, `crates/engine/src/session/layout.rs:171`. Check: a changed
   `rev` gives `Conflict` and zero history; preview leaves undo, dirty flag and recovery untouched. 400.
5. **Jobs off the UI thread** (row 24). Adapter, on the pattern of `crates/ui-egui/src/zotero.rs:100-190`.
   Check: a late reply after a tab switch is refused; cancel keeps the last checkpoint or nothing. 250.
6. **Panel, page and status slots** (row 22). `crates/ui-egui/src/panes.rs:46`, `panes/host.rs`,
   `chrome/status_bar.rs:29`. Check: a closed panel cannot read; restore returns native focus. 350.
7. **Output preflight and merge freeze** (rows 17, 20). `crates/engine/src/io_ext.rs:82`, `:138`,
   `crates/engine/src/print.rs:204`, `:252`, `crates/engine/src/cmd/mailings.rs`. Check: export names a stale or
   missing placement before writing; merged letters hold frozen results. 250.

Adapter total: 2,300 lines (*arithmetic*: 250 + 200 + 600 + 400 + 250 + 350 + 250), inside the 2,500-line
`adapter.lines` budget, with little margin.

Native changes, in order:

1. **N1 Change principal.** `Revision` gains a principal (`crates/doc/src/review.rs:36`); `new_revision` never
   merges across principals (`crates/engine/src/cmd.rs:205`); craft-docx writes it to a private part. Check: Reject
   on a user change leaves the plugin's change.
2. **N2 Host anchors.** A host-owned inline marker pair with an opaque key (`crates/doc/src/para/inline_object.rs`),
   copy remap in paste, DOCX mapping to a content control or bookmark. Check: insert above, reorder, copy and
   reopen keep the key on the same text.
3. **N3 Versioned native format.** A format version and unknown-record retention in native JSON and recovery
   (`crates/engine/src/io.rs:315-326`, `crates/engine/src/recovery/desktop.rs:119`). Check: an older build refuses
   to resave a document with plugin records.
4. **N4 Plugin field.** An `InlineObject` variant with saved result runs, measured fallback and record key; Update
   Fields calls the kit and loops up to a fixed bound (`crates/engine/src/cmd/references/fields.rs:395`). Check:
   reflow with the plugin absent keeps the saved result.
5. **N5 Automation gate.** MCP `execute` and `batch`, the control channel and `tools.macros` refuse plugin ids or
   carry the principal (`crates/mcp/src/tools.rs:273-305`, `crates/engine/src/cmd/tools/actions.rs:150`). Check:
   replay never runs a plugin without its grant.
6. **N6 Clipboard fragment.** A private flavour carrying the record and anchor keys, remapped on paste. Check:
   paste into a document without the plugin shows the saved result with a missing state.

Native size: 1,500 to 2,500 lines (*estimate*), N2 and N4 the largest. Job undo across user edits (row 12) stays
"cannot host" until the contract chooses one of the options in section 7.2 item 6.

## 9. Three contract changes to demand before a freeze

1. **Split D04 §1** into a render ticket and a change ticket. The change ticket fixes document identity, base
   revision, anchors, tracking policy, protection generation and principal; its Check is diff validation; its
   Publish is conflict-or-remap. Today's ticket wording ("output demand (region, scale, quality, layout)") and
   Check ("coverage of every requested tile") cannot describe an edit.
2. **Let D19 owners be host anchors**, not only native node ids, and make `Animation`, `SourceStamp` and
   `SavedRendition` optional by profile with a text fallback of saved result runs.
3. **Put the principal and the concurrency rule in the contract**: every published change carries entry and
   digest into native history and change records, and Job undo on snapshot-history hosts is defined (lease,
   separate steps, or refusal) instead of "preserve intervening unrelated edits", which this host cannot do.
