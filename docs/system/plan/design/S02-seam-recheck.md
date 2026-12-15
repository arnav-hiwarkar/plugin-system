# S02 · Seam recheck: do the earlier source claims still hold?

> **Integrator note (Fable, 15 December 2026).** Three short tasks (SEAM-P on Archbox, SEAM-S and SEAM-O on the Mac,
> all Opus 5.5 Medium) re-read 126 of the 330 seam rows whose files changed since the earlier 22-host study
> ([FOUNDATIONS](FOUNDATIONS.md#source-refresh-evidence)). Every recorded revision was present locally, so each file
> was compared old against current. Per-row verdicts are in [S02-seam-recheck.tsv](S02-seam-recheck.tsv). The three
> notes below are the workers' own, unedited except for headings. Source reading only. Not reviewed. Tracked as L-037
> in the [register](LIMITS.md). The nine far hosts (173 rows) and LoopCraft are not rechecked yet.

## Primary editors: EffectCraft, FilmCraft, PhotoCraft (55 rows)


Pins: EffectCraft `212e73e0a0af` (old `c365cc90aa69`), FilmCraft `9a5b06ca4b9f` (old `05825bc05f5a`),
PhotoCraft `f488dbacd4bb` (old `6f2c920b2f23`). All three old revisions are present locally and are ancestors of
HEAD. Documents read from plugins-home `572b6c3`, plus the R07 review copy. Read-only. No builds.

Method: every primary symbol was found at both revisions and its body compared (bracket-matched extraction).
The row's other cited symbols were compared the same way. File diffs were read for each changed body and for every
row no later document covers. Rows table: `SEAM-P.tsv` next to this file.

### Counts

| Editor | holds | holds, moved | changed | symbol gone | cannot tell | total |
|---|---|---|---|---|---|---|
| EffectCraft | 0 | 5 | 1 | 0 | 0 | 6 |
| FilmCraft | 8 | 17 | 6 | 0 | 0 | 31 |
| PhotoCraft | 5 | 11 | 2 | 0 | 0 | 18 |
| All | 13 | 33 | 9 | 0 | 0 | 55 |

All 55 symbols still exist in the recorded file. 41 primary bodies are byte-identical. 25 rows have a change
that bears on the contract or risk (`matters = yes`).

Changed: E-12, F-12, F-14, F-20, F-25, F-31, F-36, PC-04, PC-11.

### Where a later chapter and the old row disagree

No later chapter contradicts a row's "today" statement outright. Four rows are partly superseded:

- **E-12.** The row says `run_chain` can mark a deferred miss and return the input clone. That is still true.
  D01 adds that the resident path now declines the whole speculative stack (`require_resident`, walk.rs:387)
  and restarts on the CPU.
- **F-14** (this recheck, no earlier chapter). The row says the CPU renders endpoints and mixes at a progress.
  The CPU now calls `apply_timed` with playhead time and frame duration. The plan route (plan.rs:749) still uses
  progress-only `apply_scaled`.
- **F-42.** D07 §7 agrees with the row. R07 §8 asks for a revision: AAF bakes clip effects, and D07 does not
  list Project Manager as a route.
- **PC-01.** D01 and R08 (row 132) confirm that `None` still copies the input. D01 adds a native
  `authorize_render_command` gate on the same path. This is an extension, not a contradiction.

### The eight changes that matter most to an adapter

1. **F-14 · two transition clocks.** CPU `seq_canvas` uses `apply_timed`, which holds the flicker pattern per
   frame and swaps inputs on reverse. The plan CPU route still mixes at progress only. A plug-in transition
   needs time and frame duration, plus one resolver for both routes.
2. **E-12 · whole-stack CPU fallback.** A speculative GPU stack now declines as a whole when any step is
   `gpu:false` or coverage fails. One CPU plug-in moves the entire stack off the device.
3. **F-25 · pool generation.** `PoolProvider` pins the pool generation (`as_of`) when it is created, and
   owned job copies refuse files changed since then. The adapter can reuse this for rendition identity. It is a
   counter, not content identity.
4. **F-05 / F-23 / F-34 · render_revision.** Display-only edits no longer move `render_revision()`, which
   Program `FrameKey`s now use. Adapter epochs must decide which revision they follow. A grant epoch is still
   absent from the key.
5. **F-31 · second persistence route.** An experimental project-folder format (`FolderSnapshot` with a
   revision) is behind `--experimental-project-folders`. It must also keep opaque placement bytes and refuse an
   unsafe downgrade.
6. **F-20 · late publication refused.** Transcription is a background job. Its result is stored only if the
   item's media and transcript revisions are unchanged and no Cancel arrived first. This is a ready precedent
   for plug-in Jobs.
7. **F-04 · parameters outside the definition.** Instances can carry params their definition does not declare
   (`reference_sign`). A missing key resolves through a per-effect `missing_value`, not the default. masks.rs
   refuses keyframing undeclared params. Plug-in lanes need the same three rules stated.
8. **PC-04 / PC-01 · native gates.** `registry::hooks().admit` runs on every command, and
   `authorize_render_command` runs before every smart-filter render. Revocation and render authority can sit
   behind them instead of new gates.

Also worth carrying:

- F-12 and F-43: desktop resident NV12 decode is a GPU-only input route that the CLI lacks.
- F-02: `duplicate_item` reassigns inner ids, so placement ids must join `reassign_ids`.
- F-22: live mixes run on a two-worker pool.
- F-36: numbered reads anew carry file stamps.
- PC-11: replay rejects unknown params.
- PC-20: profile negotiation must use `document_profile`.
- PC-03: commands refuse by target.

### Risk statements now wrong or weakened

- **PC-10** ("Name collision substitutes different tip") and **PC-26** ("Duplicate labels select another
  brush"): the native stores now keep same-named presets and duplicate brushes distinct. The risk only applies
  if the adapter itself keys by name.
- **E-12** ("placeholder … treated as a complete tile"): weakened on the resident path, which now declines when
  the device cannot cover every required pixel. It still holds through `run_chain`.
- **F-25** ("Snapshot paths are not universal immutable bytes"): still true. Jobs now refuse a file that changed
  after their snapshot, so the failure mode is narrower.

All other risk statements still read correctly at HEAD.

### Rows nobody had re-verified before this recheck

24 FilmCraft rows had no seam-level re-read in D01, D07 or R07:

F-02, F-04, F-05, F-06, F-07, F-14, F-17, F-20, F-22, F-23, F-25, F-26, F-30, F-31, F-33, F-34, F-35, F-36,
F-39, F-40, F-41, F-43, F-44, F-46.

Of these, five changed: F-14, F-20, F-25, F-31 and F-36. The other 19 hold. Every EffectCraft row and every
PhotoCraft row was already covered by D01, D06/R06 or D08 §10/R08. This recheck confirmed their bodies against
the old revision.

### Limits

- Body comparison uses a bracket matcher. Braces inside strings could shift extents. Short extractions
  (F-31 `encode_with_view`, F-33 `invoke_command`) are thin delegating functions.
- File-level changes outside the cited symbols were read from hunk summaries and doc comments, not traced
  end to end.
- No app was run.

## VectorCraft, WordCraft, SoundCraft (44 rows)


Inputs were confirmed before the check: HEADs plugins-vectorcraft c1f389a794fb, wordcraft 26fd9123a6e3 and plugins-soundcraft 5497ed5a0b3b; rows from plugins-home 572b6c3. All three recorded revisions (98524ed58d7e, 286aa1442625, 6d26c3317e52) exist locally and are ancestors of HEAD. Both blobs (old and HEAD) are present for all 44 rows. No row's symbol moved to another file, and none was removed. The method was read-only and used `git --no-lazy-fetch` only.

Caveat: the local mirrors are partial clones. A `git grep` across a whole old revision can fail on a missing promisor blob, so absence at the old revision was only asserted from file trees (`ls-tree`) or from blobs that are present.

### Counts

| App | holds | holds, moved | changed | symbol gone | cannot tell | matters = yes |
|---|---|---|---|---|---|---|
| VectorCraft (20) | 15 | 0 | 5 (VC-12, 15, 16, 17, 18) | 0 | 0 | 12 |
| WordCraft (16) | 16 | 0 | 0 | 0 | 0 | 2 |
| SoundCraft (8) | 8 | 0 | 0 | 0 | 0 | 2 |

Most rows hold because the change sits next to the symbol rather than in it. `matters = yes` marks a change in the same file that bears on the row's contract or risk.

### Eight changes that matter most to an adapter

1. **VC-14: explicit nulls are refused.** The VectorCraft param readers (`cmd::given`) now reject an explicit `null` for an optional param as a BadParams error. The exception is a saved step being replayed (`reading_saved_step`). An adapter must omit keys, not send null.
2. **VC-03: an edit now cascades.** `Session::edit` runs `connector::refresh` (it reroutes bound connectors and re-places objects on the path), `refresh_positional_masks` and swatch identity recording. A plug-in edit therefore yields derived changes it did not write, so receipts and diffs must allow for them.
3. **VC-18 and VC-16: type paths.** `TextObject.type_path_paint` (saved as `typePath`) paints an area frame or a path under type. `Selection.type_paths` can select that frame apart from the text. Text rewrites must keep it, and selection projection must tell the two apart.
4. **VC-15 and VC-05: angled ruler guides.** `NodeKind::RulerGuide` has an `angle`, `GuideTransform` became a struct, and `transform_ruler_guides(.., AngledGuides)` changed signature. A GuideBatch contract needs the angle.
5. **VC-17 and VC-07: spot plates.** `LinkInfo.plate_names` and `absent_plates` map linked spot plates to swatches. Mesh points now carry a swatch link and tint. Ink and plate contracts must visit both.
6. **VC-08: SVG round-trip.** Preserve Editing writes units and ruler guides into `<vectorcraft:settings>` in the SVG metadata. Import has `ImportSizing::{Legacy, Standard}` (Standard is 0.75 pt per CSS px). The scale of a reimported SVG now depends on which one is used.
7. **WC-11: accepting tracked changes in a selection.** Accepting tracked changes in a selection now treats a doubly marked range as an insertion. A move source is removed only when its paired revision is selected (`Resolution::AcceptSelection`). This bears directly on the "coupled change" risk.
8. **WC-16: paste.** Copies carry `Fragment.source` (the document id), and a cut text box pasted back into the same document relinks. Paste paths add a space after sentence punctuation by default, in the pasted text's revision. A fragment applied through paste can therefore gain text and relationships.

Runners-up:
- SC-16: `write_session` leaves linked sources outside the bundle and clears digests.
- SC-14: there is a new `strip_processing_format` API for insert port layout.
- WC-13: compare diffs mostly-CJK paragraphs by character by default.
- VC-20: there is a new `bake_art`, and type-frame separation adds pieces to bake output.

### Risk statements now wrong

No risk statement is now outright false. Two are partly overtaken:
- **VC-23:** path tools now renumber the key anchor themselves (`Selection::renumber_key_anchor` and `renumber_anchors`). The risk applies only to ordinals that a plug-in keeps across an edit.
- **WC-13:** tokens now keep per-run formatting, so the claim that style is discarded is weaker. Revised-side revisions are still stripped, which the code now does explicitly.

These "today" statements are incomplete, though not wrong:
- VC-12: the keys now include coverage mode.
- VC-15: the angle field is not mentioned.
- VC-17: the plate mapping is not mentioned.
- VC-18: the type-path paint is not mentioned.

### New at HEAD that the old study could not have seen

VectorCraft (these files are absent from the 98524ed58d7e tree):
- `cmd/connector.rs`: `connector.create`, `connector.get` and the Connector binding. Bound routes refresh inside every edit.
- `cmd/repeater.rs`: the `object.repeater.*` commands (make, options, info) and Repeater layout.
- `cmd/typepath.rs`: type-path paint commands.
- `swatch_state.rs`: a swatch identity change feed through `Session::subscribe_swatch_changes`, `take_swatch_changes` and `take_swatch_notifications`. It is a candidate event source for an adapter.
- `filter_command_catalog`: filters the command list by filter, query, menu, enabledOnly and brief. MCP `engine.commands` uses it, so it is an automation listing surface.
- Also new: `format::pdf_compatibility_preference` (read-only probe), the public `effects::bake_art` and `doc.connectors`.
- Not new: the sandboxed WASM plug-in system (`cmd/plugin.rs`, `crates/plugins`, `PluginBusy` guard in edit) predates the recorded revision (commit 811ad1efd is an ancestor). The blob of `plugin.rs` at the old revision is missing locally.

SoundCraft (these files are absent from the 6d26c3317e52 tree):
- `io/managed.rs` and `managed/verified.rs`, and `ui-egui/src/media_catalog.rs`: Media Folders and a media catalog. They find session audio by embedded identity (BWF or MXF UMID) per computer, through `decode_link` and `probe_file`.
- A new save-path behaviour: linked sources are not copied into the session folder, their relative paths are rewritten, and the digests of copied sources are cleared.
- AAF import tries `read_turnover` (MXF) before the WAV-only reader.
- Public `strip_processing_format`.
- The static fader now ramps between blocks during playback. Offline bounces are unchanged.

WordCraft:
- `io::read_json_file_bounded`, a streaming depth and size-bounded JSON reader.
- `Fragment.source` identity for relinking.
- Smart paste spacing.
- Undo steps record edit ranges, and Find results are remapped through undo and redo.
- A `password_rev` counter.
- `type_page_break`.

## FigCraft, DesignCraft, TextureCraft (27 rows)


Inputs confirmed 15 Dec 2026: plugins-figcraft HEAD 8d48f538bf07, plugins-designcraft 90f445eefa6a,
plugins-texturecraft 8d5f47c70996. Rows came from plugins-home 572b6c3:docs/system/plan/joins/seams.tsv.
All three recorded revisions exist locally (figcraft 3edf3755897f, 118 commits behind HEAD; designcraft 3352c3c78dcb, 74;
texturecraft 9db7c11ba5a5, 82). Each file was diffed between its recorded revision and HEAD. Every symbol is still at its
recorded path. Per-row detail is in SEAM-O.tsv.

### Verdicts

| App | holds | changed | moved | gone | cannot tell |
|---|---|---|---|---|---|
| FigCraft (13) | 10 | 3 (FG-03, FG-14, FG-28) | 0 | 0 | 0 |
| DesignCraft (7) | 5 | 2 (DC-20, DC-21) | 0 | 0 | 0 |
| TextureCraft (7) | 7 | 0 | 0 | 0 | 0 |

In all 22 "holds" rows the symbol itself did not change; only other code in the file did.
DC-09 and DC-06 hold, but their behaviour around the symbol changed in a way that matters (see below).

### The six changes that matter most to an adapter

1. **FigCraft repeat groups (FG-14, FG-28, FG-01, FG-25).** `Node.repeat` draws a group's children again around a circle or
   along a line. `render_bounds_at` now includes every copy. Hit tests walk the copies and list each layer once.
   Ungroup, flatten and convert-to-frame refuse repeated groups. `object.applyRepeat` turns the copies into real layers.
   Capture, hit and bounds contracts must treat a copy as the original's id with a different transform.
2. **FigCraft layer identity token (FG-01, FG-04, FG-29).** `Node.guid: NodeGuid` (u128) is fresh for each new or copied layer,
   kept by undo, preserved by branch merges (`diff_restoring`), and stripped for peers that do not announce NODE_GUID.
   It is a better stable key for plugin references than NodeId. It is not guaranteed for older peers.
3. **FigCraft group rollback and plugin panels (FG-03).** `grouped` now restores tab groups and each plugin panel's
   read-only file set on rollback, and prunes panels whose tab disappeared. In a live session, undo and redo inside a
   group are refused. A plugin's batch results are reconciled with its panels (`batch_results`, `Reported`).
4. **FigCraft vector masks (FG-28).** Vector masks now hit by outline through a settable `MASK_OUTLINE` hook, not by
   opacity or paint, so masked-hit semantics differ from those recorded.
5. **DesignCraft GREP case default (DC-09).** `caseSensitive` now defaults to true for GREP and stays false for text. A typed
   query contract must make the default explicit, or replayed queries will match differently.
6. **DesignCraft import writes document options (DC-21).** `place_text` can set the document's footnote paragraph style
   when the document has no footnotes. The import's affected set is now the story plus footnote options.

Also notable: DC-20 batch PDF versions and DC-15 preflight report more warnings (overset per version, and loss of ruby and
kenten in some exports). An adapter that relays reports must pass them through.

### Risk statements that are now wrong or need narrowing

None is plainly false. Four need restating:
- **FG-03** "Broadcast failed partial edit": undo and redo can no longer run inside a group in a live session, so that route
  is closed. Other live edits inside a failed group were not rechecked here.
- **FG-28** "Read sibling paint through a masked hit": vector masks now hit by outline, not paint, and repeat copies add
  more hit points. Restate the risk against outline masks and copies.
- **FG-01** "Bounds exclude plugin spread": still true, but a repeat group also extends painted area beyond the child
  bounds. Bounds can now be missed for two reasons.
- **TC-12** "Drive opaque UI via shortcuts" is slightly narrower: file.reimportMesh and project.autosaves are no longer
  bindable.

### New at HEAD that the old study could not have seen

- **FigCraft GIF motion export.** `motion.export` now defaults to GIF. It runs as a stepwise `GifJob` (prepare, start,
  step, progress) and writes through `file::write` under the file access roots. This is a new save path and the first
  incremental export job in FigCraft, a candidate model for an io.exporter job contract.
- **FigCraft tab groups.** `file.moveTab {group}` and `crate::tab_groups` are captured in undo checkpoints. This is a new
  automation surface for workspace layout.
- **FigCraft in-app plugin runtime, extended.** It already existed (wasm widgets, panels, API levels up to 6). Panels now
  carry per-file read-only sets and are pruned against open documents. Any kit adapter must coexist with this loader.
- **FigCraft host keys in plugin_data.** `figcraft.named` (NAMED_BY_HAND_KEY) is stored in node plugin_data and is also
  left out of .fig export.
- **FigCraft `set_mask_outline`.** A process-global OnceLock hook in the doc crate, the engine's way to inject mask
  geometry. It is an internal extension point; a plugin must not set it.
- **TextureCraft autosave.** `project.autosaves` and `project.autosave.discard` (autosave_cmds.rs), and `Session.autosave_dir`,
  which survives a project switch. This is a new save and recovery path, and both commands run without a project.
- **TextureCraft GPU ORM export device.** `Session.orm_export_device` and `render_planned_maps_with_device` add an optional
  GPU packer for large 8-bit PNG ORM maps, with CPU fallback. This is a device seam beside brush, depth and composite.
- **TextureCraft bake.settings flags.** `exactTargets` edits only the named sets and skips sync partners. Also new:
  outputSizeLinked, positionOneAxis, invertMaps. These are new automation parameters.
- **DesignCraft warnings.** New preflight kind `rubyKentenExport`. `pdf.rs` print_pdf warns about undecodable images.
  Batch PDF versions report overset per file path.

### Method notes

Read only, with `git --no-lazy-fetch` diff and show at the recorded revision and HEAD. Only one row changed a signature
(FG-14): `render_bounds_at` is private, and its callers in lib.rs were read. No builds or toolchain calls were made.
