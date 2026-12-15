# R08c · Recheck of the PhotoCraft adapter, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R08c, file written 08:39 UTC. Recheck of [D08 revision
> 3](D08-photocraft-r3.md): write-back is blocked; Define Pattern and Define Brush Preset are unbound; 11 clicks to a
> first blur on an 8-bit document against 4 under its return-recipe proposal. **Delivered, not accepted.** Findings
> are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R08c · plugins-photocraft `f488dbacd4bb` · plugins-craft-libs `51a9d4eea55d` · cases.tsv
from plugins-home `design/three-editor/medium-ed2af48` · Opus Medium independent review; source reading only.
Pins and every input file were confirmed by command before reading. Nothing was built, run or installed. I did not
write D08. Every quantity below is a count; line numbers, dates, pins, IDs and section numbers are identifiers.
Paths without a repo prefix are under `plugins-photocraft/crates/`.

## 0. Decision

Revision 3 closes the reinstall case and four of the five wrong-picture paths in design. The fifth (stale
linked child) is closed only in words: its cited first-refusal owner is not on the path. Lookup by id is
complete for direct reads (count 6 of count 6), but one transitive edit path can still re-pin a record to a
namesake. Two pixel routes that write durable presets are unbound. The blocker is §8: the first release
(count 11 patches) refuses every plugin on 8-bit and 16-bit documents, which is the default document, and names
no repair. §0's "support explicit Apply and a placed smart filter" is therefore false for most users.

## 1. The six R08b cases replayed against revision 3

R08b gives no numbered list of five. I use r3's own mapping (§7 table, lines 227-234) and checked it against
R08b §§3-7: it covers every wrong-picture-without-refusal path R08b names except the §5 blind inputs, which r3
binds separately (§5.1 lines 90-91, §7 falsifier at line 250). Each owner line below was read at the pin.

| Case | Steps replayed | Refusing check in r3 | Native owner at the cited line | Status |
|---|---|---|---|---|
| 1 Stale linked or nested child | Close; edit linked file, same stamp and size; reopen. First look only records the stamp (`engine-core/src/link_watch.rs:203-216`), so no render runs; the saved outer `sm.cache` is shown and exported via `Layer::surface` (`doc/src/lib.rs:882`) | §7 line 229: `source.rs:384` refuses a decoded hit without a new leaf root | `engine-core/src/cmd/smart_cmds/source.rs:384` exists (`source_image_inner`, hit at :386) but is reached only by a render. On reopen nothing renders, and `SmartSource::Linked` holds only a path (`doc/src/lib.rs:697`), so there are no stored bytes to compare | **Closed in words only.** The refusal really comes from §5.3 line 136 ("recomputes before current use after reopen") and V's private cache at `doc/src/lib.rs:882`, neither of which is named as the owner. The linked-file reader of §5.1 lines 106-108 has no native owner |
| 2 File › Export As, unverified smart object | Scratch `Session::new`, Convert to sRGB, Image Size, then flatten at `ui-egui/src/dialogs/export_dialog.rs:764`, then `services.export` at :1464. Image Size in the scratch session refreshes; with the build gone, `source.rs:184-197` restores a resampled old cache | Check at :679 (area), again before :764; every scale bound :1417→:1464 (§6 lines 194-196) | :679 `crop_to`, :764 flatten, :1417 `export_sizes`, :1464 export: all exist. The resampled cache loses current status (§4 Copy row, "converted or shifted cache") | **Closed** in design. The preview encoder at :957 (S63) still shows a marked historical look while the file refuses; see §3 |
| 3 Layer › Export As and Quick PNG | Isolated `ldoc`, scratch Image Size, direct `photocraft_io::export` at `engine-core/src/cmd/layer_menu_cmds.rs:1214`; UI Quick PNG at `export_dialog.rs:540` | "Require checked isolated demand" (§7 line 231), scratch ticket (§3 line 48) | Both lines exist and are the export calls | **Closed** in design |
| 4 Convert to Layers | `retainFilters`: `unpack.rs:284` → `baked` :216 → `sm.cache.take()` :222 bakes a stale cache. Without it, children land at :291 and get fresh ids only on collision at :305 | Deny raw bake at :222, explicit bake consent, no fall-through to :291; remap all placements at :305 (§6 lines 157-161, §4 Unpack) | All lines exist under `engine-core/src/cmd/smart_cmds/unpack.rs` | **Closed** in design. On a miss the offered "separate Rasterize" fails the same check, so the real option is keep smart |
| 5 Duplicate, undo, duplicate | `DocM.ext_high_water` sits in the snapshot; undo rewinds it; the next duplicate reuses the id, and a Ready state serves the twin | Session-owned reservation streams (`engine-core/src/session/documents.rs:241`), "Undo cannot rewind allocator" (`session/history.rs:66`), unique topology at `smart_cmds/filters.rs:357` | :241 sets `DocId::fresh()`, :66 swaps the document, :357 refreshes during transfer: all exist | **Closed** in design; pointer keys dropped ("No DocId or address keys") |
| T-R Same-id reinstall | Place A, resize, remove A, install B under A's id, grants unchanged | Registry mutation retires authority (`plugins/src/registry.rs:24`, :45); exact-pin lookup fails at `engine-core/src/cmd/plugin_cmds.rs:168`, "even on a hit" (§3 line 35) | Both lines exist. :24 inserts by id and :168 gets by id; `Plugin` carries no content digest (`plugins/src/lib.rs` has no digest or hash field), so the pin is new code in patch A | **Closed** in design, see below |

T-R step by step under r3:
- **Resident, before refresh.** Registry mutation bumps authority, so the state is no longer current and the
  badge shows history (line 234). ORA, PNG and PSD are Rendered or Editable rows and refuse. Count 0 guest calls.
- **Refresh at unchanged geometry.** The projection keeps pin A (§5.1 line 82), so A's warm stage at
  `rendering.rs:626` still matches. R08b's promotion is closed by "resolve the authored pin even on a hit": A is
  absent, so the outcome is missing and nothing is published. H2 also disables legacy warm reuse across
  registry changes.
- **Purged stages, absent layer cache.** Miss, then missing; Rasterize checks even when resident
  (`extra_cmds.rs:1080`).
- **Relaunch.** No saved hit without a local seal, so the document recomputes (§5.3 line 136). With A absent it
  stays historical and Save keeps the record. With A present it recomputes. R08b's "every saved document
  refuses" is therefore gone, at the cost of a full recompute on every reopen. r3 states no cost figure.
- **B for A.** B needs an explicit upgrade edit (line 44). This holds for all count 6 direct reads, but not for
  the dialog path in §2 below.

## 2. Lookup by plugin id

Search terms, production Rust in `plugins-photocraft`, tests and examples excluded: `registry::get`,
`registry::list`, `registry::install`, `registry::remove`, `registry::load_folder`, `registry::load_file`,
`registry::revision`, `PLUGINS`, `plugin_by_id`, `apply_to_surface`, `recorded_params`, `preview_factor(`,
`scale_for_preview(`, `plugin_cmds::RUN`, `"plugin.run"`, `"plugin.install"`.

Direct `registry::get` sites: count 6, the same count 6 as r3 §3: `engine-core/src/cmd/plugin_cmds.rs:102`,
:168, :197, and `ui-egui/src/menus/plugin_ui.rs:54`, :65, :86. The helper at :102 has count 4 callers (:65, :83,
:114, :119), as r3 says. By-id mutations: `plugin_cmds.rs:200` and :295, and `plugins/src/registry.rs:112` for
the folder load. r3 names :295 and the folder load in prose (lines 41-43).

What r3 misses:
- **Transitive edit path, a way for B to run for A.** `ui-egui/src/dialogs/smart_filter_dialog.rs:116-121`. The
  smart-filter OK path strips the record to `{"id", "params"}`, calls `recorded_params` (resolve by id through
  :114), then sends `layer.smartFilter.setParams` with `replace: true`. r3's :114 row says "edit recording uses the
  captured pin", but this caller has no pin to pass, and `replace: true` drops any pin held in params. After the
  user installs B and edits A's parameters, the record is resolved against B's manifest and re-written without A's
  pin. Name this caller and make the pin a required argument of `recorded_params`.
- **Folder reload replaces silently.** `registry.rs:112` calls `install` with no collision test. `plugin.reload`
  (`plugin_cmds.rs:252`) and `sync_prefs` (:228) reach it. r3 puts the collision check only at :197. Exact-pin
  lookup still stops B running for A, but a folder drop can make A disappear with no message.
- **Preview scaling of a stack.** `ui-egui/src/dialogs/filter_dialog.rs:2126`, :2132 and :2143 look up each
  stacked plug-in filter by id to scale the preview. This is covered by the helper rows, but the callers are
  not listed. It is preview only, not a wrong final picture.

## 3. Destructive and composing commands

| Command | Census row | Bound in r3? | What the user gets on failure |
|---|---|---|---|
| Rasterize Smart Object | S44 | Yes, §6 line 155 (:1080, :1081, :1085, :1087 all checked at the pin) | Names layer, path, build and cause. Offers cancel, locate build, enable, repair and retry, or keep editable. No partial edit |
| Convert to Layers | S68, S69 | Yes, §6 lines 157-161 | Refusal. Offers Rasterize (fails too on a miss) or keep smart |
| Flatten Image | S43 | Yes, §6 line 162 (`layer_menu.rs:343`; census entry :354) | Destructive refusal. Offers a checked flattened duplicate when current |
| Merge Down | S40 | Class only (Authored row, line 185) | §6 destructive refusal. Inherited, not stated per command |
| Export (all) | S09-S30, S62-S67 | Yes, Rendered row and lines 194-206 | No file at any scale. The Export As preview (`export_dialog.rs:957`, S63) is classed Display and may show the historical look the export then refuses |
| Copy Merged | S34 | Yes, Clipboard row | "Suppress failed image flavor". r3 does not say whether the user is told; a silent empty paste is possible |
| Stamp Visible | S38 | Class only (Authored) | §6 destructive refusal |
| Define Pattern | none | **No.** `edit.definePattern` composites the document at `engine-core/src/cmd/pattern_cmds.rs:199` (`compose::render`) into a preset library | Unspecified. The look is persisted outside the document |
| Define Brush Preset | none | **No.** `brush.defineFromSelection` renders at `engine-paint/src/cmd/brush_cmds.rs:1773` (`try_render_bands`) | Unspecified, same exposure |
| Convert to Smart Object | S54 | Yes, Structural row (`placing.rs:315` renders the children) | "Preserve inert records or refuse". It does not say whether the new outer cache is historical or refused |

Define Pattern and Define Brush are absent from SINK1 and from r3. They are protected only if V's checked view
makes `compose::render` refuse. r3 does not say this for generic composition, and the Display rule allows
marked history. Count 134 compositor-entry calls exist in production files (`compose::render`, `flatten`,
`flatten_to_surface`, `render_bands`, `try_render_bands`, `render_layer`, `thumbnail`). Some are in-file tests,
and I did not classify them all, so count 102 rows is not shown to be exhaustive. Contact Sheet (S32, outside my
sample) commits rendered looks into a new document as independent pixels. It is classed Rendered, not
Authored, so §6's disclosed-loss rule does not reach it.

## 4. Route assignment, every third census row

PhotoCraft rows in SINK1.tsv are numbered S01-S102 in file order, as r3 line 171 does. r3's class partition
sums to count 102 with no duplicates, and its count 30 new IDs equal the census rows marked `none`. Sample:
S03, S06 … S102 (count 34).

| Rows | r3 class | Verdict |
|---|---|---|
| S03, S63 | Display | Agree. S63 (`ui-egui/src/dialogs/export_dialog.rs:957`) is an encoder call through `services.export`, not a thumbnail. Showing marked history there contradicts the refusal one click later. Move it to Rendered, or require a placeholder |
| S06, S75 | Preserve | Agree |
| S09, S15, S18, S21, S24, S27, S30, S66, S99 | Rendered | Agree |
| S12 | Editable | Agree |
| S33 | Rendered | Agree on class. Anchor: r3 line 207 resolves S33 at `engine-core/src/cmd/file_cmds/export.rs:608`, while its own rule (line 172) says each ID inherits the census line, :576 (`color_lookup_tables`). :608 is inside that function, so this is a citation slip only |
| S36 | Clipboard | Agree |
| S39, S42, S45, S90, S93 | Authored | Agree. S93 (`plugin_cmds.rs:140`) also has a channel-target arm at :128-131 that r3 does not name |
| S48, S51 | Derived | Agree |
| S54, S69, S72 | Structural | Agree |
| S57, S96 | Materialized | Agree |
| S60 | Source only | Agree |
| S78, S81, S84 | External | Agree |
| S87, S102 | Print | Agree |

Result: count 34 checked, count 0 missing, count 0 wrong class, count 1 class doubt (S63), count 1 citation
slip (S33). The census-level misses are in §3 above, not in assignment.

## 5. Write-back on the default document

New documents default to 8-bit (`ui-egui/src/dialogs/new_doc_ui.rs:280-284`). The 8-bit store is round half up
with a clamp (`raster/src/lib.rs:492`). r3 §8 refuses general float results on 8-bit and 16-bit "before
copying". The integer finish is patch Q, which sits after L and so outside the count 11 first-release patches.

A user with a new blur plugin, installed and enabled, on an 8-bit sRGB photo, under r3:
1. Filter › Plug-ins › Blur… (count 3 clicks). r3 does not disable the item by signal: the
   `plugin_ui.rs:54` row checks only the entry and live rights. The dialog opens, and its proxy preview is refused
   or shows a placeholder.
2. OK (count 1). Refused before copying. r3 names no repair for this refusal, because "No automatic mode
   change" and the finish is deferred.
3. The user must find Image › Mode › 32 Bits/Channel without help (count 3; `ui-egui/src/menu_catalog.rs:190`).
4. Filter › Plug-ins › Blur… › OK (count 4). This is the first picture, if the layer is opaque. A soft-edged layer
   on the associated path can still be refused after the render (R42 §2: count 15890 of count 200000 random
   fractional pixels fail).
5. To deliver an 8-bit JPEG, Image › Mode › 8 Bits/Channel (count 3 more).

That is count 11 clicks to a first picture, count 4 of them spent on a refusal, with an undiscoverable repair.
16-bit is the same. Under R42's change 1 and change 2 (unchanged pixels keep their stored words; a
host-offered registered return recipe by default, shown in inspect, with one visible artist choice per placement)
the path is Filter › Plug-ins › Blur… › OK: count 4 clicks, or count 5 if the per-placement choice is its own
click.

**Recommendation: R42's proposal.** Reasons:
- It keeps r3's honesty, since the recipe is named, recorded, visible and verifiable on reload.
- It removes a refusal that hits count 92 of count 100 PC cases at defaults (R42 §3).
- On 32-bit, r3 avoids R42's silent rewrite (count 22845 of count 200000 words) only by refusing the whole
  result after render ("refuse whole result on mismatch"). R42's pass-through rule keeps those words instead.
- r3 already accepts integer finishing in principle (line 274); the dispute is only timing and who opts in.

Keep r3's refusals for nonfinite output, hidden colour and unsupported modes. Bind the selection mix to the
recipe's domain on every route.

## 6. The three cuts

I joined the last count 100 rows of XPS.tsv (the case block) to the PC IDs in cases.tsv at ed2af48: count 0
differences. Statuses are count 19 routed-native-change, count 72 gap, count 5 cannot and count 4 unknown.
These match r3 §13, and the 19 IDs match lines 326-330.

| Cut | Cases it removes | Effect on count |
|---|---|---|
| Processed peer reads | PC114 (reference colour transfer). PORT1 D displacement has no PC case | None. PC114 was already a gap (R08b §4.11) |
| Saved-result delivery | Delivery with the build missing, for every routed case. T-R rows PC003, PC019, PC062 and PC079 stay gaps | None in the count, but it qualifies all count 19 routed cases |
| Private candidate tray | Multi-attempt and adoption tasks PC029 and PC039, generative candidates (PC-G4). PC101 is batch, not tray | None. All were already gaps |

The cuts move no case out of the count 19, so the count is not inflated by them. Two things make the count
less honest than it reads:
- r3 lists no case IDs per cut. The reader cannot check what the cuts cost.
- The count 19 routed cases are routed only on a 32-bit document with the exact build installed. Line 323 says
  "on §8 exact straight F32" but not that the default document refuses. Line 336 adds "missing-build delivery
  as a gap" without attaching it to the count 19.

PC111 (keying a soft hair edge) is routed only if the guest declares the Straight profile. On the associated
path its fractional alpha fails the check after render.

## 7. Patch list

Order (count 14): H1, H2, H3, I, P, A, V, B, E, F, L, then Q, R, T. The count 11 first-release patches are H1
to L.

- **No cycle in the code order.** There is one in the checks. A's deciding check (T-R) and B's ("revoke during
  flatten") need a placed filter that renders and publishes. After A retires legacy execution, only F supplies
  that, and F comes after A, B and E. Their positive checks cannot run until F lands. Either move a minimal
  F runtime before A, or let A's T-R use a test-only placed-filter harness, and say so.
- **V and E cannot land apart.** Making the smart cache private at `doc/src/lib.rs:882` breaks every
  `Layer::surface` reader. Those readers are E's handoffs, so V either carries E's call-site changes or ships
  a refusing interim view.
- **H1** (`engine-core/src/cmd/selection_cmds.rs:822`, History-name validation now borrowed from the plugins
  crate). No user-visible change if parity holds.
- **H2 changes behaviour for users with no plugins.**
  - "Prevent absent-cache destructive fallback" removes `extra_cmds.rs:1087`. Today Rasterize of a smart object
    whose refresh fails (memory gate, missing linked file) writes the unfiltered contents. After H2 it refuses.
  - "Typed outcomes" and "cache only complete successes" also touch `rendering.rs:252-255`, where unknown
    Photoshop filter ids from PSD files pass through today. If they become failures, PSD users' smart objects
    stop rendering.
  - r3 must state both changes and test them on plugin-free documents.
- **H3** (`smart_cmds/filters.rs:353-371`). The edit already runs as one job, so success paths look the same.
  Cancel and failure handling may differ. Unverified.

## 8. Dispositions, every third from row 1 (count 18)

Rows 1, 4, 7 … 52 of the count 53 rows in §14: SF3 self-hash; R49; M3; proxy preview; §5 resolution, profile,
implementation and fonts; §6 duplicate repair (C); W3 trust; §§9-10 patches and tests; R40 S2/S4 nested decoded
hit; R40 R1-R4; revoked Rasterize and Convert; tuple and editor upgrade (O); missing-build delivery; R19c PC-2;
R19c D4/D7; R19c legacy footage; PORT1 K; PORT1 M.

Count 18 of count 18 are reflected in the text at the section given. Count 0 misses. Two weak anchors:
- The font row relies on `text/src/fonts.rs:204`, which is the `ResolvedFont` struct, not the fallback logic.
- The tuple row's "§15" carries only one sentence.

The disposition totals check: count 45 A + count 6 C + count 2 O = count 53.

## 9. Verdicts

| § | Verdict | Exact change or what is missing |
|---|---|---|
| 0 | Revise | Say that the first release admits plugins only on 32-bit documents, or adopt §5 of this review |
| 2 | Accept | — |
| 3 | Revise | Name `smart_filter_dialog.rs:116-121` and make the pin a required argument of `recorded_params`. Apply the :197 collision rule to the folder load at `registry.rs:112`. State that the pin is new state in A (`Plugin` has no digest) |
| 4 | Accept | — |
| 5.1 | Accept | Re-anchor the font capture from `fonts.rs:204` to the fallback resolution |
| 5.3 | Accept | Add the cost of always recomputing on reopen |
| 6 | Revise | Add Define Pattern (`pattern_cmds.rs:199`) and Define Brush Preset (`brush_cmds.rs:1773`), and sweep the remaining `compose::` callers. Class Contact Sheet S32 as Authored. Say what Copy Merged and Convert to Smart Object show on failure. Move S63 out of Display |
| 7 | Revise | Case 1's first refusal owner is the reopen recompute plus V at `doc/src/lib.rs:882`, not `source.rs:384`. Name a linked-file reader owner |
| 8 | **Block** | Missing: any first-release route on 8-bit and 16-bit documents, and any named repair for the refusal |
| 12 | Revise | Break the check dependency of A, B and E on F. Pair V with E. List H2's no-plugin behaviour changes with tests |
| 13 | Revise | Qualify the count 19 as 32-bit only, with the exact build installed. List case IDs per cut |
| 14 | Accept | — |
| 15 | Accept | — |

**Three required changes.**
1. **Default-document write-back.** Bring a host-offered registered return recipe into the first release (move Q
   before F and L), with pass-through words preserved, one visible choice per placement, and the selection mix
   in the recipe's domain, per R42 changes 1 and 2. Test: blur on a new 8-bit document reaches a picture in
   count 4 clicks; identity output leaves count 0 stored words changed.
2. **Close the census and the lookup.** Bind Define Pattern and Define Brush Preset and classify every
   production `compose::` caller. Pin the smart-filter edit path at `smart_filter_dialog.rs:116-121`. Make the
   folder load obey the collision rule. Test: T-R followed by a parameter edit of A's filter must refuse, never
   re-pin to B. A pattern defined over a historical layer must refuse.
3. **Make the patch checks runnable and honest.** Give A, B and E a placed-filter runtime or harness before
   F. Land V with E's call sites. Declare and test H2's changes on plugin-free PSD documents: unknown filter ids,
   and Rasterize when refresh fails.

Source reading only. No fixture, build or guest ran. The click count is a design walk, not an observation.
