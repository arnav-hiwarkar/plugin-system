# D08 r3 · PhotoCraft adapter

> **Integrator note (Fable, 15 December 2026).** Task D08 r3, file written 08:26 UTC. Revision 3 of the PhotoCraft
> adapter after [R08b](R08b-d08r2-recheck.md). Writer's count for the 100 PhotoCraft cases: 0 ordinary routes, 19 need
> a named native change, 81 gaps. Reviewed in [R08c](R08c-d08r3-recheck.md): write-back (section 8) is blocked and one
> dialog path lets one placement's edit run for another. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D08r3 · plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d ·
plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f · cases.tsv at plugins-home ed2af48.
Astra Medium design draft; source reading only; unreviewed; delta on revision 2.

Dates, pins, IDs, sections, lines, versions and format names are identifiers. All quantities are counts,
including bit depths and byte counts. Size classes are estimates. All proposed checks remain unrun.

## 0. Decision

Start with desktop CPU still filters on a bounded RGB surface. Support explicit Apply and a placed smart filter.
Keep editing and recovery available when a build goes missing. Stop delivery and destructive use of its look.
No saved-result delivery, no plug-in on Save, no implicit adoption. A valid hash alone cannot establish authorship.
D08-photocraft-r2.md §1, §5.2, §§9–11 unchanged from revision 2. Later kinds and jobs stay outside release.
§5.3 keeps inert legacy handling but loses “Bake saved look”. §8 changes as below. Replace other sections as marked.

## 2. Contract choices

Use D40-validity-rule.md §The rule for admission, D19-placement-record-r3.md §§3–6 for ownership and
carriers, D42-signal-identity.md §§3,5 for output. D04 r2 and D11 P4 win the saved-delivery dispute in
R08b-d08r2-recheck.md §5. D19 §6 supersedes the manifest exception. Enable and grant changes feed the same
kit authority generation per binding. PC supplies evidence for its native work. No guest invalidation API.
Keep explicit units, reach, edge, signal and stage in inspect per D38-simple-base.md §7.

## 3. Lookup and use

Production Rust search for registry imports, get, list, ID comparisons and PLUGINS found count 6 direct get
sites, count 5 for use and count 1 install check. The shared helper has count 4 callers. Tests excluded.
The map read itself is plugins-photocraft/crates/plugins/src/registry.rs:35.

| Site | Replacement |
|---|---|
| plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:102 | Require exact package content root, entry and kind before any manifest read. In this file :65 preview scale, :83 parameter rescale, :114 edit recording and :119 Apply all use the captured pin. Fail instead of default scale or skipped adjustment. |
| plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:168 | At refresh :167 resolve the authored pin even on a hit. Missing, denied and failed are distinct outcomes. Remove the optional pixels path at :169. |
| plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:197 | Keep ID conflict reporting for discovery only. Compare expected installed digest under the mutation lock. Install cannot rewrite documents. |
| plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:54 | Enable only the selected exact entry with live rights. |
| plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:65 | Pin the menu selection from the list at :26 through dialog, preview and OK. A stale menu requires reselection. |
| plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:86 | Reopen using recorded pin and schema. No clamping against a namesake. |

Also replace ID removal at plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:295 with compare-and-remove.
Serialize registry mutations at plugins-photocraft/crates/plugins/src/registry.rs:24 and :45 with authority
invalidation, including folder loads. Pin immutable verified package bytes including assets. Reinstalling A
requires fresh authority. B requires an explicit upgrade edit, new validation and undo. ID-only records stay inert.

Bind each job to its occurrence path, immutable revision, exact pin, entry, route, demand and authority.
At plugins-photocraft/crates/engine-core/src/jobs.rs:44 replace ambient authorization with a required kit context.
Proposed session operation `scratch_for(parent_ticket, prepared_snapshot, route)` issues a child ticket with
fresh scope and at most caller rights. Use for Batch, dialogs, web, layer export, printing and automation.
No parent means no inherited rights. Headless callers require independent approval. Never copy Ready flags.
Invalidate affected placements and dependents on edit, restore or authority change. Allocate revisions per
placement outside history. Revalidate destination snapshot separately at commit. An unrelated stroke can
invalidate a composite without cancelling independent filter work. A queued copy keeps its own snapshot.

A composing route takes the exact immutable publishing result through a new reader check, or evaluates afresh.
It cannot search other routes for Ready. Check before guest dispatch, lookup, insert, submission and consumption,
then under the publication guard at plugins-photocraft/crates/engine-core/src/jobs.rs:2369 or the final sink.
Revoke between these points drops private work. A failed refresh leaves historical pixels only.

## 4. PC landings

Apply D19-placement-record-r3.md §3 “PC · filter and layer landings” to every caller there, including the
count 9 direct duplicates, group, frame, history, vector and whole-image copies. Use D19’s place_copy.
A clone is a private fragment. Only the validated completed graph may enter refresh, admission or commit.
PC constant lanes and timeless inline State travel by value. Preserve opaque bytes. Durable Results, if later
admitted, go in Root per A8-3-table-or-attachment.md §Decision. No surface doubles as a record.

| Landing | PC change |
|---|---|
| Session | plugins-photocraft/crates/engine-core/src/session/documents.rs:241 creates a new incarnation per admission. Session owns both reservation streams. Seed and raise from retained marks per D19 §3. Burn reservations on cancel. No DocId or address keys. |
| New Document | Before plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:649 destination session creates fork Root, reserves IDs and builds the empty undo baseline. Validate at :682 even without edit. Save and recover immediately. |
| Copy | plugins-photocraft/crates/doc/src/lib.rs:893 takes destination map. Reject missing clipping bases for appearance-preserving copies at plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:103. Keep shared contents where intended but allocate independent placements. Capture closure at plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:436, remap on paste at :773 and drag at plugins-photocraft/crates/engine-core/src/cmd/layer_copy_cmds.rs:580. Converted or shifted cache loses current status. |
| Transfer | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:353 allocates for copy. Move detaches at :362 or :368 before :357 refresh. Preserve moved IDs, settle both masks, clear vacated mask, respect existing destination mask. Reorder keeps identity. Validate both owners first. Roll back both on failure. |
| Unpack | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:50 imports child closure before extraction. Remap every placement and edge even without native collision at :305. §6 governs loss. |
| Commit | plugins-photocraft/crates/engine-core/src/session/execute.rs:359 runs the closure. Validate before internal evaluation including :363 and before swap at :371. Reject missing, zero, duplicate or ambiguous IDs. Never repair after observation. |
| Restore | plugins-photocraft/crates/engine-core/src/session/history.rs:66 restores authored bindings only. Raise marks, revalidate and retire stale readers. Undo cannot rewind allocator, floor or authority. |
| Load | plugins-photocraft/crates/format/src/convert.rs:825 may force native renumber. Join both layer and contents maps after traversal at :754, including support edges. Missing stays missing even with low ID twins. Ambiguous originals stay read-only. |

## 5.1. What a smart cache proves

At plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/stack_cache.rs:54 feed the same canonical projection
to the stage hint and D40 input. Include command, pin, entry, resolved typed values and defaults, State digest,
blend and opacity. Exclude placement, raw refs, refs_epoch, rendition, last_issue and display mirrors.
Resolve references separately to actual ordered parents. A changed target must change proof where relevant.
Writing evidence, saving twice and copying unchanged inputs leave the projection stable. A copy can qualify
only after its own binding and authority check. No receipt inside its own input.
Store final evidence beside the smart surface in the protected format, outside the filter params.
A historical layer remains inaccessible to current composition even if a stored digest matches.

At plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:599 include placement transform,
canvas, physical resolution, mode, depth, raster and SVG ICC, layout and producing native implementation.
At :626 verify every skipped prefix. Insert only successful stages at :644. Bind actual coverage, enable,
density and feather through final mix at :647 even for non-Equalize. Seal mixed output with bytes, geometry,
profile, layout, producer and parents at :706. A fast path lacking evidence is bypassed or refused.

Start at requested parent, descend through embedded authored inputs, then qualify from leaves outward.
At plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384 bypass decoded-composite hits
without fresh child evidence. Each outer surface needs its own seal over the verified child output and native
recipe, even with an empty stack. Exclude child rendition and receipt from child inputs. Recheck each instance
after plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/contents.rs:374. Unknown closure, cycle or
budget overflow stops the parent. Never infer freshness from archive bytes or first watcher observation.

Adopt R40-validity-review.md §§5–6 as requested amendments to D40. PC reader, decoder and face loader alone
construct Emitted evidence from actual immutable read bytes, emitted tile and selected face runs respectively.
Compare with independently requested member, region, signal and quality. No caller-created evidence from demand.
At plugins-photocraft/crates/engine-core/src/link_watch.rs:203 treat stamps as scheduling hints. Host reader
hashes complete linked files and LUTs on first use, on device/inode/size/mtime/ctime change and at final use
even with identical metadata. For mutable inputs without stable snapshots reread on every use or refuse.
Bind the very bytes consumed. Abort on change during capture. Recheck fallback runs at
plugins-photocraft/crates/text/src/fonts.rs:204. Retained text pixels cannot attest a missing face.
Cost per full pass equals file byte count. One square RGBA16 surface of side count 16384 pixels costs
count 2147483648 bytes per verification. No throughput claim.

Frame only declared context, error codes and actual bands. Keep finite bits per D42. Reject nonfinite
boundary words, require canonical internal NaNs for reusable execution or decline reuse. No clock, locale,
dynamic host reads, carried memory, network or variable scheduling. A changed delivered band can miss even
if the guest ignored it. Keep editor build on native operations only if R40 split accepted. Until then D40
wins and an update can miss. Never drop real native changes to force a hit. Require actual backend evidence
or bypass GPU result reuse. Cross-machine saves without trust rerender when allowed, otherwise stay historical.

## 5.3. Storage delta

Persist Root in DocM and keep verified marks outside snapshots until capture. Gate raw input before typed repair
at plugins-photocraft/crates/format/src/store.rs:319. Use D19 §4 disjoint Save As and isolated Recovery-v2
before first protected edit, including untitled, custom roots, pointers and temps. Fence old sweeps at
plugins-photocraft/crates/format/src/autosave.rs:580 and :626. Preserve committed generations on failure.
Validate actual serialized members, owners, marks and edges before expected-head switch. Never advance dirty
state on failed read-back. Scan recovery before admitting writers. Report failure and retain last good copy.

Apply D19 §6 manifest v2 floor even for bypassed, nested or uncertain protected use. Keep the floor on undo.
Omit both legacy composite declarations and both PNGs from ZIP and directory, including leftover members.
Omit unsafe thumbnails. No protected footage or extractable substitute. Check layer extraction separately.
See A8-1-footage-readers.md §Readers and selection and plugins-filmcraft/crates/media/src/still/pcraft.rs:17.
Block incompatible paths until refusing readers and isolation exist. Old warm readers remain uncontrolled.
Native-only legacy lineages stay unchanged. Reopen preserves inert payloads. No local seal or trusted issuer
means no current saved hit. First release always recomputes before current use after reopen, never on Save.

## 6. Handoffs and authored pixels

Make smart materialization private at plugins-photocraft/crates/doc/src/lib.rs:624. Remove unchecked access
through Layer::surface at :882, clones, generic composition and raw cache take. Supply a kit-checked immutable
view to renderers, materializers and writers. Bind conversions to parents through readback and serialization.
Separate opaque preservation and marked display from the pixel API. A document clone cannot remove the guard.

### Destructive boundary

Only an explicit destructive command with disclosed loss may commit a current, successful full-demand result
as independent authored pixels. Check the entire contributing graph before the first read and again at the
undoable swap, including exact installed pins and live rights, owner, source, stages, final mask mix, profile,
target, selection, locks, cancellation and actual output words. Hold destination unchanged until all pass.
If unavailable, name layer, path, build and cause. Offer cancel, locate the exact build, enable if permitted,
repair the input and retry, or retain the editable document. No saved-look override, partial edit or silent bypass.
A separately chosen edit disabling a filter changes the requested picture. Never call that restoring its look.

- Rasterize at plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1080 must check even when resident.
  Propagate :1081 failure. Replace :1085 take and :1087 fallback with checked filtered pixels or abort.
- Convert to Layers at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:216 and :284 can
  retain by baking only for a single non-group child with filters. Require explicit bake consent and the
  same checks. A miss must never fall through to :291. For structural unpack use §4, reject loss of any
  outer protected filter, hidden or bypassed dependency, or unsupported conversion. Offer separate Rasterize
  or keep smart. Validate the whole selection before replacement.
- Flatten at plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:343, merges, stamps,
  effects flatten, profile and mode bakes check actual contributors including clipping, backdrops and masks.
  Show discarded hidden content. For independent copy offer a checked flattened duplicate. Keep original.
  Scratch flatten, clipboard staging and rendered export retain evidence to their last consumer. Only a
  committed independent edit ends live dependency. Undo restores the live placement under current authority.
  Durable Result adoption remains deferred under D19 §5, including its single editable mask rule.

### Census reconciliation

Use SINK1.tsv filtered to PhotoCraft in file order, numbered from S01. Each ID inherits that row's exact
entry file and line. Count 47 W groups in r2, covering S01–S61 plus repeat handoffs elsewhere. SINK1.md
§Counts credits other chapters and F5 too. Count 72 previously bound, count 30 newly bound here, count 102
assigned, count 0 unassigned within census. These are design policies including stops, not verified routes.
New IDs are S62–73, S75–76, S78–85, S87–92, S95 and S100. Class counts partition the rows by primary use.

| Class | S IDs | Count | Check and failure |
|---|---|---:|---|
| Display | 01–04,63,71,95 | 7 | Canvas, thumbs and dialog proxies can show marked history only, else placeholder. Separate preview demand and private cache. No promotion or sampling. |
| Preserve | 05–08,75–76,89 | 7 | Save, autosave, restore and relinked package use §5.3. Preserve authored closure or stop with recovery diagnostic. Omit unsafe derived members. |
| Editable exchange | 11–13,94 | 4 | Refuse unsupported PSD/PSB descriptors, streams and layered TIFF before output, even bypassed. Offer separate checked raster copy. |
| Rendered delivery | 09–10,14–30,32–33,62,64–67,92,99 | 28 | Qualify prepared input and each produced member before publication. Refuse the set if any member fails. No partial or unverified streams. |
| Print | 31,86–88,101–102 | 6 | Qualify composite, PDF staging and exact spool bytes. Recheck at portal, Windows or spool submission. Discard staging on failure. |
| Clipboard | 34–37 | 4 | Copy Merged qualifies at job and transfer. W29 preserves live layer separately. Pixel half and OS mirror need checked pixels. Suppress failed image flavor, never reuse old bytes. New from Clipboard rechecks internal evidence. |
| Authored | 38–46,68,90,93,98,100 | 14 | §6 destructive rule including Apply, selected stamps and Merge Group. No history change on refusal. |
| Derived | 47–53 | 7 | Require checked sample before eyedropper, calculations, brush, analysis, selection or backdrop use. Abort dependent change, no substitute value. |
| Structural | 54–56,69–70,72–74 | 8 | Nest, copy, parent save, unpack, paste, drag, new and restore use §4. Preserve inert records or refuse unsafe landing. Requalify changed outputs. |
| Materialized | 57–59,77,96–97 | 6 | Link, smart, decoded and composition prefix hits and puts require §5.1. Bypass on miss. No failed parent insertion. |
| Source only | 60–61 | 2 | Export Contents and Package media copy authorized original bytes only. Exclude outer look. Check nested carrier and dependencies or refuse. |
| External | 78–85,91 | 9 | Automation, CLI and MCP inherit actual Save or render policy through reply and file. Block screenshots of affected views without proof, even if UI has a badge. |

Specific checks beyond W01–W47 follow. A child ticket cannot silently fall back to a plain session.

- File Export As at plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:679 checks before area
  precompose and again after profile and resize before :764 flatten. Bind every scale at :1417 through
  services.export at :1464. Include layer dialog :1564 and Quick PNG :540. Check command isolation and
  resize before plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:1214 too.
- Filter preview at plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:2085 cannot fill the
  full cache. Batch checks each prepared copy at
  plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:525.
  If atomic publication is unavailable, refuse multi-output work before starting. Check per data set and frame.
- ORA requires explicit rendered-layer loss consent and qualified solo layers, merged image and thumbnail at
  plugins-photocraft/crates/io/src/ora.rs:602 and :685–689. Refuse editable transfer claims. PDF checks the
  actual backdrop excluding vector overlays at plugins-photocraft/crates/io/src/pdf.rs:317 plus vector inputs.
  PSD unmix at plugins-photocraft/crates/io/src/psd_export.rs:1256 cannot rescue dropped descriptors at
  plugins-photocraft/crates/io/src/smart_map/export.rs:369.
- S33 resolved at plugins-photocraft/crates/engine-core/src/cmd/file_cmds/export.rs:608. Default RGB clones
  the stack, substitutes lattice for Background and renders bands at :501–517. Check affected visible inputs
  per pass or stop. Explicit and non-RGB use adjustment scope at :291. For whole-stack requests disallow
  adjustment-only fallback at :532 when it would drop a contributor.
- Recheck exact staged PDF at plugins-photocraft/apps/photocraft/src/print_portal.rs:36 and :108. Gate
  screenshots before capture at plugins-photocraft/crates/ui-egui/src/app/control.rs:83. Keep evidence across
  automation bytes and CLI jobs, including plugins-photocraft/crates/automation/src/headless.rs:436 and
  plugins-photocraft/apps/photocraft-cli/src/document.rs:230. No external recall after accepted handoff.

For S96–97 guard both plugins-photocraft/crates/compose/src/prefix.rs:247 and :228, including skipped layers.
For S75–76 bind plugins-photocraft/crates/format/src/autosave.rs:223 and :435 to the isolated recovery head.
S89 at plugins-photocraft/crates/engine-core/src/cmd/print_cmds.rs:1866 must rebind the packaged links and
verify new member bytes before release. S91 at plugins-photocraft/crates/automation/src/server.rs:1070
requires a qualified preview reply. A historical display cannot cross this boundary.

## 7. Refusal walks and test deltas

R08b's opening note gives a count of 5 without a numbered mapping. Group by failing handoff below. Also test
all omitted semantic inputs independently, so this grouping cannot hide a missing check. These are predictions.

| Walk | First refusal owner | Result |
|---|---|---|
| Stale child after link changed while closed, same stamp and size | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:384 requires new leaf root and outer seal before decoded hit | Rebuild through every ancestor or stop with outer › child path, even if child alone looks current. |
| Export As with unverified Smart Object, area or resized | plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:679 and :764 require checked source before erasing topology | No file at any scale. Preview marked. |
| Layer export or quick PNG from isolated copy | plugins-photocraft/crates/engine-core/src/cmd/layer_menu_cmds.rs:1214 and plugins-photocraft/crates/ui-egui/src/dialogs/export_dialog.rs:540 require checked isolated demand | Refuse missing dependencies or invalid layer, no PNG. |
| Convert to Layers from stale cache or colliding child | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/unpack.rs:222 denies raw bake. At :305 map before observation | No stale pixels or borrowed Ready. Abort ambiguous unpack. Valid copy gets independent IDs. |
| Duplicate, undo, duplicate or move through transient twins | plugins-photocraft/crates/engine-core/src/session/history.rs:66 cannot restore allocation. At plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:357 require unique topology | Refuse retired reader and transient refresh. Valid duplicate succeeds fresh. |
| T-R place A, resize, remove A, install B under same ID with grants unchanged | plugins-photocraft/crates/plugins/src/registry.rs:24 retires authority. At plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:168 exact lookup fails before execution | Historical badge immediately. No current ORA, PNG, PSD, Rasterize or retained conversion. Editable Save keeps A without footage. |

Repeat T-R before refresh and after unchanged-geometry refresh, resident, stage purge, absent layer cache and
relaunch. Expect count 0 A or B guest calls while A absent. No fresh receipt. Reinstall exact approved A,
rerender and compare sentinels. PNG and rendered ORA can resume. Editable PSD still refuses. Explicit upgrade
to B must render B's different sentinel, never A's. Revoke during bake after validation and before swap too.

Keep r2 §7 F1–F9 subject to these overrides. Use qualified linear straight F32 for success controls.
F3 old reader refuses protected edit and resave. F4 permits structural copy alone. F6 retries even without
stamp motion. F7 includes second-stage trap and successful warm retry with successful parents only.
Missing, changed to B and revoked refuse before invocation. Trapping A publishes nothing. Changed geometry
or mask with approved A requires a new correct render or refusal. Cover Data Sets, ORA and batch scratch grants.

| Additional falsifier | Expected observation |
|---|---|
| W1 any Ready, W2 encoder-only, W3 forged bundle | Wrong route or reused address after history trim fails. Drive both Export As paths and unpack before encode. Rehash pass-through pixels and all metadata without issuer, reopen missing A, refuse. |
| Physical units at new DPI, raster ICC only, changed native kernel, substituted font, nested link only | Each old result refuses independently before use at plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:626. Recompute if possible or name the unavailable input. |
| Same-size LUT within a timestamp tick, older tile, transparent substitute, device switch | Require actual read and emission evidence. Refuse stale parent or unproved backend. A legitimate emitted transparent tile remains valid. |
| D19 §9 F5–F7 | Observe every refresh, move and copy stacks onto masks, cancel second refresh, save New Document immediately, undo and branch, reopen beside queue. Invalid topology gets count 0 calls. Verify old sweep isolation. |
| Unchanged controls | Save twice, write receipt, duplicate and compare projection. Change preview quality and back. Unrelated edit permits independent work. With R40 split, unchanged pure guest inputs hit across host upgrade only if parents also match. |
| D20 probe control requested by R08b §9 | Future profile must reject changed probe picture and accept verified unchanged with authority. Both unsupported now. No absent-guest exception. |

## 8. Write-back and actions

Keep r2 §8 spatial units and host selection responsibilities. At plugins-photocraft/crates/plugins/src/apply.rs:179
bands contain float document channels, optional straight alpha last. Replace nonfinite substitution at :207
with failure. D42-signal-identity.md §§2–5 governs the profile. Require known interpretation, grid, PAR,
units and both conversion directions. First offer linear Rec.709 RGB, matching white, explicit Straight
for hidden paint or Image with black at zero. For Image associate in linear light, divide only at positive
alpha on return. Never transfer alpha. Refuse hidden colour loss or missing required alpha. Normalize zeros
as specified. Reject unsupported modes including indexed, ambiguous ICC and unsupported channel writes.

| Depth count in bits | Actual store at plugins-photocraft/crates/raster/src/lib.rs:492–503 | Decision for general float results |
|---|---|---|
| 8 | Straight U8, maximum code count value 255 | Refuse before copying. Half alpha reloads at code 128 of 255. |
| 16 | Straight U16, maximum code count value 65535 | Same refusal. Half alpha reloads at code 32768 of 65535. |
| 32 | Straight F32, finite extended RGB | Admit proven straight path or explicitly conditional associated path. Re-read privately through actual stack. Fractional unassociation can change a word. Refuse whole result on mismatch. |

Test exact words before outer mix and verify the separate host mix once, including selection and locks.
No automatic mode change. Ask owner to keep exact default and whether to offer D42 §5's separately named
integer finish later. Recommend opt-in for full coverage only, author permission and saved artist choice,
clamp before mix, round nearest with ties up, no dither, verify reloaded codes. No silent fallback.
PORT1-portability.md §Six traces B/K/C may qualify on proven float vectors. D also needs a processed peer
which this release withholds. M needs timeline neighbours. G needs generator placement. Suggest a timeline
editor for M and an imported rendered gradient for G.

At plugins-photocraft/crates/engine-core/src/actions_record.rs:268 persist pin, entry, resolved parameters,
seed, units, target and signal choice. Validate step itself on replay including dimensions and mode.
Remove compatible substitution. No adjustment-layer slot. A clipped smart object affects its own stage only.
Reject unsupported layered import before mutation per R34-three-chapter-review.md §3.

F takes a bounded full plane or fixed halo tiles with declared edge handling and absolute origin.
Inspect source and destination before allocating. Check the privately stored output through the next reader
before blending. Test half alpha, transparent paint, extended highlights and fractional association separately.
For future adoption run D19 §9 F10 with a selection ramp. Verify intrinsic alpha and editable coverage once.

## 12. Replacement patch order

Count 14 PC patches, first release count 11 through L, including count 3 independent hardening patches.
S local, M several callers, L cross-module. Sequence is dependency order. Keep entry points off through L.
Kit, refusing sibling readers and format approval are external prerequisites, excluded from patch counts.

| ID | Size | Owner anchor | Unlock and deciding check |
|---|---|---|---|
| H1 | S | plugins-photocraft/crates/engine-core/src/cmd/selection_cmds.rs:822 | Separate label validation before legacy removal. Reuse r2 P0 parity cases. |
| H2 | L | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:626 | Typed outcomes through refresh and transform. Cache only complete successes. Prevent absent-cache destructive fallback. Disable legacy warm reuse across registry changes. Retry unchanged geometry after replacement. |
| H3 | M | plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/filters.rs:353 | Finish native move and masks before refresh. Cancel or fail second refresh without partial change. |
| I | L | plugins-photocraft/crates/engine-core/src/session/documents.rs:241 | Session allocator, fragments, transfer and unpack. D19 F5 and F6. |
| P | L | plugins-photocraft/crates/format/src/store.rs:319 | Manifest floor, omission, read-back and disjoint recovery at plugins-photocraft/apps/photocraft/src/services.rs:237. D19 F7. |
| A | L | plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:102 | Replace registry and ambient gate, retire legacy execution, issue scratch tickets. T-R missing pin and denied batch. |
| V | L | plugins-photocraft/crates/doc/src/lib.rs:882 | Private cache, checked view, emissions and prefix evidence. Bypass unproved fast paths. Forgery and nested tests. |
| B | L | plugins-photocraft/crates/engine-core/src/cmd/extra_cmds.rs:1085 | Enforce all internal adoption and clipboard boundaries. Revoke during flatten. |
| E | L | plugins-photocraft/crates/io/src/lib.rs:1439 | Enforce §6 at engine, UI, services, automation, CLI and device handoffs. Disable unqualified sinks. W2 and all S rows. |
| F | L | plugins-photocraft/crates/engine-core/src/filters.rs:234 | Fixed still Apply and placed CPU stack, bounded bands and halos, host mix, pin-bound actions. Check seam, mask, cancel and D42 read-back. |
| L | M | plugins-photocraft/crates/ui-egui/src/menus/plugin_ui.rs:65 | Generated inspector, badge and retry. Match command refusals. Run §7 controls before enabling desktop. |
| Q | M | plugins-photocraft/crates/raster/src/lib.rs:492 | Optional approved integer finish. Check every storage boundary and consent. |
| R | L | plugins-photocraft/crates/format/src/convert.rs:261 | Deferred durable table and adoption only after D19 G2 and G3 checks including selection ramp. |
| T | L | plugins-photocraft/crates/format/src/store.rs:705 | Deferred protected footage after reader rollout and D19 F11–F12 cold and warm tests. |

## 13. Coverage and cuts

Join only the case block of crosswalk/XPS.tsv to the set of PC IDs in cases.tsv at ed2af48.
Count 100 distinct, count 0 differences. Keep crosswalk/XPS.md §Coverage's complete written task and check
on an admitted bounded document. Count ordinary only if no native change is required. Count native only for
a named input, operation, output and failure path. Refusals earn no product credit. No row has run.

| Outcome | Count | Evidence |
|---|---:|---|
| Routed without native change | 0 | Existing legacy dispatch cannot qualify. |
| Routed with named native change | 19 | F plus A,V,B,L on §8 exact straight F32 and r2 §10 bounds. Groups below inherit XPS experiment and check. |
| Gaps | 81 | Existing gap count 72, excluded count 5 and unknown count 4. No expansion to ranked targets. |

- PC004, PC017, PC042 need stored seed, preset parameters and absolute coordinates across save and replay.
- PC043, PC046, PC111, PC123 need ordered colour operations, explicit sampled controls and straight alpha.
- PC012, PC020, PC030, PC032, PC037, PC040, PC041, PC044, PC045, PC047, PC108 need fixed support,
  global origin and bounded halos or a reserved full plane. Verify seams against the untiled reference.
- PC027 uses the bounded full plane for reflected coordinates. Apply selection once after warp.
  In all groups F takes below pixels and constant controls, returns private same-grid pixels and refuses
  insufficient reach, unavailable resources, budget or signal mismatch. No algorithm quality claim.

Retain r2 §13 limits except superseded decisions. PC-G13 correction at plugins-photocraft/crates/doc/src/video.rs:65
is fps and :67 is timeline length. Per-frame durations unproved. PC-G19 follows §5.3. Add missing-build
delivery as a gap even for static filters. D30-photocraft-surface.md §0 storage access alone earns no route.
crosswalk/XPS.md §Primary blocking capabilities reports structured edits (count 34) and
offline models (count 24) across scopes.
GAP1-capability-packages.md §Packages in design priority order regroups structured edits to count 35
and offline inference to count 24. Neither adds cases.

Cut count 3 adapter features from first release. Drop processed peer reads, saved-result delivery and the
private candidate tray. This keeps displacement, offline final use and multi-choice jobs visibly unavailable.

## 14. Dispositions

A = accepted, C = accepted with change, O = open. Repeated observations share a row. Counts below the table.
Sources are R08b-d08r2-recheck.md, R40-validity-review.md, R19c-d19r2-review.md and PORT1-portability.md.

| Finding | Vote | Binding |
|---|---|---|
| R08b §0.1, SF3 receipt hashes itself | A | §5.1 shared projection |
| R08b §0.2, §3, (b), Caches, P5 warm promotion | A | §§3,7 exact pin and generation |
| R08b §0.3, §4 File Export As and R48 | A | §6 S62–67,92 before flatten |
| R08b R49 bake and extract | A | §§4,6 S68–69 |
| R08b M2, R50 W29 live paste | A | §6 S35–37,70 |
| R08b M1 W37 anchor | A | §6 absent, ignored refresh and take |
| R08b M3 edit anchor | A | §4 swap |
| R08b M4 duration | A | §13 |
| R08b §0.4, §5 ownership, terminology and floor | A | §§2,5.3 |
| R08b §4 proxy preview | A | §6 S71 |
| R08b §4 drag, new and history pointer | A | §4 S72–74 |
| R08b §4 autosave and restore | A | §5.3 S75–76 |
| R08b §5 resolution, raster profile, implementation, fonts | A | §§5.1,7 independent mutations |
| R08b §5 mask, source, size, mode and (c) restored pixels | A | §§5.1,7 historical only |
| R08b SF2, SF5 nested outer and first look | A | §§5.1,7 |
| R08b §6 late duplicate repair | C | §4 reserve before evaluation, refuse ambiguity |
| R08b §7 W1 and T-R | A | §7 stale route and changed variant |
| R08b §7 W2 | A | §§6,7 drive all bypasses |
| R08b §7 W3 trust | A | §§5.3,7 forged receipt |
| R08b §8 (d) scratch authority | A | §3 explicit operation |
| R08b §8 ORA and Data Sets | A | §§6,7 per member |
| R08b §§9–10 patch dependencies and tests | A | §§7,12 |
| R08b §9 O1 eventual probe acceptance | O | §§7,15 no current exception |
| R40 §1 S1,S8 and §4 B for A | A | §3 per binding even on refresh |
| R40 §1 S2,S4 and §2 nested decoded hit | A | §5.1 reread and rebuild |
| R40 §1 S3 and §2 font substitution | A | §5.1 actual runs |
| R40 §1 S5–S7, §2 clock and locale | A | §5.1 fixed profile |
| R40 §1 R1–R4 context, unused input and codes | A | §5.1 still packets only |
| R40 §1 R5–R7 epochs, receipt and placement | A | §§3,5.1 |
| R40 §2 device change, proxy promotion | C | §§5.1,6 bypass unsupported device paths |
| R40 §§2,4,7 revoked Rasterize and Convert | A | §6 checked borrow |
| R40 §2 undo and private derived readers | C | §4 ownership now, records deferred |
| R40 §3 machine, folder and quality changes | C | §§5.1,5.3 rerender on reopen, paths only hints |
| R40 §§3,5,7 tuple and editor upgrade | O | §§5.1,15 shared amendment pending |
| R40 §3 unrelated edit | A | §3 per-placement revision |
| R40 §§5–6 identity cost and issuance | A | §§5.1,7 |
| R40 §7 missing-build delivery | A | §§2,6 block |
| R19c EC-2 and §7 allocator | A | §4 outside history |
| R19c PC-1 duplicate and direct copy | A | §4 fragment only |
| R19c PC-2 Root creator | A | §4 destination session |
| R19c PC-3 unpack | A | §4 import closure |
| R19c PC-4, B4 Q3 PSD | A | §6 refuse editable |
| R19c §2 D4,D7 low IDs, remap, missing | A | §4 postwalk |
| R19c §3 A8-O1 transfer alias | A | §4 detach first per A8-2-native-editing.md §PhotoCraft |
| R19c §§2,4 temps, sweep, save-first exposure | A | §5.3 fence before mutation |
| R19c §4 legacy footage and F1 | A | §5.3 omit both |
| R19c §§5–6 minimal lanes, table, adoption ramp and F2 | C | §§4,6,12 retain D19 gates, defer later features |
| PORT1 B Gaussian U8 rounding | A | §8 refuse |
| PORT1 K half alpha | A | §8 refuse |
| PORT1 C highlight clipping | A | §8 refuse |
| PORT1 D displacement half coverage | C | §8 refuse also for absent peer |
| PORT1 M temporal median | A | §8 refuse |
| PORT1 G gradient | A | §8 refuse |

Finding count 53. Accepted count 45, accepted with change count 6, open count 2, rejected count 0.

## 15. Open objections

The owner must weigh loss of delivery after vendor exit against unverifiable saved output. Recommend blocking
and offering an independent bake while authorized. Keep D40 until shared owners settle R40's split and the
upgrade hit test. Integer finish consent, old warm footage isolation, desktop versus web retirement, precise
implementation identity and mutable-resource costs still need decisions or evidence.

Source reading only. No builds, execution, fixtures, measurements or independent review. No proof of exhaustive
platform coverage beyond SINK1, outbound OS drag writer, printer internals, mixed-version safety, atomic set
publication, exact CPU round trips or GPU equivalence. Unproved affected paths stay disabled.
