# R08 · Independent second-writer trace of D08

> **Integrator note (Fable, 15 December 2026).** Task RH3, Sol 6.2 High on Archbox, fetched 07:04 UTC. An independent
> trace of the PhotoCraft chapter; no fixture was run. It found 24 mismatches in 103 citation checks, confirmed six of
> the chapter's eight findings and corrected two, and rules every section revise, with section 9 blocked on web parity
> or a product decision. Task D08r2 revises the chapter against it. Task WB1 designs the web build.

15 December 2026 · task RH3 · independent review, not a lead position.
D08 SHA-256 `6bf606e2bbdf7861ff293e7ed448efaf091254005fc24c43d12d6a500eebc9cc`.
PhotoCraft source `f488dbacd4bb`. Both pins verified before reading. Contract inputs D04 r1, D13a, D03 and
QUALITY were read at home commit `66db6e5`. Source review only. All deciding fixtures below remain unrun.

## Decision

Revise D08 before using it as the patch plan. ORA and Render Video use frozen smart-object appearances.
Data Sets Pixel Replacement and Image Processor with a changing Fit can refresh filters before encoding.
Preflight must cover the document actually encoded and the operations that consume the appearance before
removing or concealing the record. D04 lines 38–41 and 61–67 distinguishes driver, frozen, refuse and source
scope. D03 lines 54–62 requires independent accepted coverage and failure per occurrence, evaluation and route.
D13a lines 174–177 calls for more cache identity than package and params alone.

## Eight headline findings

Unqualified command files are in `crates/engine-core/src/cmd`. `rendering.rs`, `source.rs`,
`stack_cache.rs`, `contents.rs` and `placing.rs` are in its `smart_cmds` directory. Jobs and canvas geometry
are at the engine-core source root. Plug-in runtime, ABI and registry are in `crates/plugins`.

- **(a) Confirmed.** `rendering.rs:695–701` tests command presence for enabled, visible filters.
  `engine-core/src/install.rs:113` registers `plugin_cmds::specs`; `plugin_cmds.rs:309–318` includes
  `RUN` unconditionally. Removing the package leaves the command registered.
- **(b) Confirmed on a cold stage.** `plugin_cmds.rs:164–170` returns None on absence or failure.
  `rendering.rs:252–257,619–644` clones input, stores the stage, then uses the deepest matching hit later.
  `stack_cache.rs:40–70` excludes registry revision and package identity. Remove the plug-in, force a miss
  by resizing, reinstall the same id, then refresh at unchanged geometry. Pass-through persists while the
  stage is resident. A warm success can also hide removal. Budget, eviction and Purge are at :30–36,81–104.
- **(c) Partly right.** `canvas_geom.rs:393–408` discards Result<bool>. Image Size removes caches, refreshes
  and restores only empty slots (`image_cmds.rs:440–472`, `source.rs:172–197`). A cold missing plug-in can
  return successful pass-through, replacing the filtered cache. Arbitrary rotation can do the same
  (`mode_cmds.rs:215–240`). Exact whole-canvas turns use `mode_cmds.rs:145–156` and
  `canvas_geom.rs:452–475,490–502` to remap the existing cache. Saving afterward persists the result.
- **(d) Confirmed.** `jobs.rs:44–57,74–79` calls a thread-local gate or returns Ok. An inner None can
  inherit an ambient gate. The check does not establish kit grant or rendition validity.
- **(e) Partly right.** The worker sends a payload (`jobs.rs:920–927`). The session receives it on poll or
  wait (`:1674–1700,1720–1731`) and applies success without review (`:2338–2362`). Inline jobs apply
  directly (`:901–904`). `:2400–2416` compares snapshot pointer identity for a bound live document.
  An unbound job, committed work whose document closed, and a change of selected layer can still apply.
- **(f) Confirmed.** `plugins/src/runtime.rs:216–224` instantiates and calls both guest exports. The start
  function can run at :259–269. Installation loads before registering (`plugin_cmds.rs:181–200`).
- **(g) Confirmed on source renders.** `rendering.rs:299–313,606–622,635–649` places the source, filters
  in document space, then mixes the mask. Most filters use canvas bounds (:188–193,638–642). Cache-only
  filter add is a separate input route (`smart_cmds/filters.rs:88–104`). Placed pixels do not imply
  automatic scaling of recorded pixel-length parameters.
- **(h) Confirmed at source.** `docs/plugins.md:3–5,23–26,33–37`. The wasm entry starts the shared app
  (`apps/photocraft-web/src/main.rs:36–39`, `web.rs:90–113`). Web Cargo.toml :22,26 reaches
  `crates/engine/Cargo.toml:20–23` and `crates/engine-core/Cargo.toml:42`. wasmi is unconditional
  (`crates/plugins/Cargo.toml:21–25`); `plugin_cmds.rs:181–200,208–211` loads base64 on wasm and refuses
  native paths. Web bands are serial (`plugins/src/apply.rs:145–156`). Picker parity was untested.

## Independent writer traces

Baseline for both traces: a visible smart object with one Invert over an embedded image with an asymmetric
color sentinel. Give the source and filtered sentinel distinct values. Omit ordinary masks, styles and color
conversion in this baseline.

**Writer 1 · Save As OpenRaster.** `file_cmds/save.rs:265–282,312–325` sends the document to IO.
`crates/io/src/lib.rs:1301–1325,1420–1426` selects ORA and returns its bytes. `ora.rs:643–655` writes
each non-group layer as a PNG. For a smart layer, :582–603 clones the layer, strips its ordinary mask and
effects for the solo render, and calls `compose::render_layer`. The compositor uses `Layer::surface`
(`crates/compose/src/content.rs:82–89`), which reads `SmartObject.cache` (`crates/doc/src/lib.rs:877–884`).
ORA applies the ordinary pixel mask and fill opacity to that result (:605–617) and warns about writing
the smart layer as pixels (:564–567). It separately composites mergedimage.png and a thumbnail and closes
the ZIP (:663–691). `file_cmds/paths.rs:41–45` publishes atomically. There is no refresh here. Remove the
package with a good saved cache, reopen, and compare both layer and merged PNGs to the saved sentinel. A
prior cold refresh can change both to pass-through. Test both archive entries.

**Writer 2 · File → Export → Render Video.** `video_cmds.rs:679–704` opens a writer callback, clones the
document and stores the displayed frame edits. Each output clones that base, sets the frame and calls
`sync`. `sync` and `store` mutate only raster video layers (:49–93). The smart layer keeps the same cache
across frames. PNG sequence `:761–778,866–898` composites and mattes into a replacement raster document
via `file_cmds.rs:196–207`, calls the encoder and writes frame bytes. GIF `:720–744` composites directly,
quantizes frames and writes animated GIF bytes to the callback. The compositor reads the same smart cache
as ORA. Neither path refreshes it. A check only in generic export sees a flat PNG input and misses GIF
entirely. Put a static unverified smart layer above two distinct video frames. Both modes must decide
eligibility on the pre-flattened inputs.

**Counterexample A · Export Data Sets as Files.** `variables_cmds.rs:754–767,863–880,994–1019` clones
the document per set, applies it, encodes and writes the bytes. Visibility changes preserve the cache
(:180–188). Pixel Replacement calls `replace_pixels` (:208–209), which sends either clipped or unclipped
smart sources through `replace_placed_contents` (:282–308). `contents.rs:265–276` changes the source and
placement, then refreshes. `rendering.rs:703–737` evaluates the stack and installs its result into the
scratch cache. A cold changed source invokes the guest when available. Missing or failed guest can
produce successful pass-through today. A real refresh error stops that set before encode. For the default
PSD, layer channels use the cache or an unmix of that cache (`crates/io/src/psd_export.rs:1254–1261`).
Unsupported regenerated filter metadata is omitted with a warning (`psd_export.rs:843–852`,
`smart_map/export.rs:325,364–371`). Compare cold replacement and visibility-only sets, using PNG or ORA
as a command output to simplify pixel assertions.

**Counterexample B · Image Processor with Fit.** `file_cmds/processing.rs:437–443,461–485` installs a
scratch operation. `:37–49` runs Image Size only when the fitted size changes. That refreshes the stack
before `file_cmds/batch_run.rs:433–449,487–528` calls `save_doc_as`. `file_cmds/save.rs:312–325` encodes
and writes. Batch Actions can also resize before save (`batch_run.rs:1356–1398`). Use a counting filter
with and without Fit, change geometry enough to miss the old stage, and verify the original tab is intact.
The prepared-document refresh and the final encoder's frozen read are both part of this writer.

## Paths SF-1 misses

1. **Final mask mix is outside the stage chain.** For Invert, the stage keys survive a filter-mask edit.
   Only Equalize conditionally hashes a mask at `stack_cache.rs:51–70`. The cache receives the final mixed
   surface (`rendering.rs:647–649,703–708`; `crates/compose/src/filter_mask.rs:17–43`). Apply Invert,
   paint black on half the filter mask and save. In a copy of the bundle, pair the earlier full-filter
   cache and receipt with the edited mask, then reopen without the package. A validator that only
   compares stage-chain hashes can approve the wrong sentinel and export it. Bind the saved receipt to
   the final mask and output pixels. Also test exact turns and transforms, where cache pixels can be
   remapped without recomputing the filter at the new input geometry.
2. **Nested source memo conceals placements.** Convert an unverified filtered smart layer to a new Smart
   Object, save and export the parent. `placing.rs:298–351,354–375` composites the child into the outer
   cache, embeds a .pcraft and seeds SOURCE_CACHE. A cold refresh uses `source.rs:102–119,222–238,384–395`:
   key by bytes, format, name and classification, flatten the decoded child, remember those pixels.
   The outer stack can be empty. A top-level placement check misses warm and cold nested pixels.
   Edit Contents and Save also re-encodes the child and refreshes all sharing parent instances
   (`contents.rs:326–347,351–382`). Test a nested unverified placement both after reopen and after
   updating one of two shared instances.
3. **Old resave preserves pin but erases qualification.** Save a future native document, open and resave in
   the pinned reader, then reopen in the new reader. Its manifest has no rendition field
   (`crates/format/src/manifest.rs:266–268,345–353`). Conversions clone filters and reconstruct the cache
   explicitly (`crates/format/src/convert.rs:178–192,569–605`). Unknown keys inside params survive the
   typed round trip; the proposed sibling field drops. Keep the pinned record and visible pixels, mark
   them unverified and block final output unless eligible. Repeat with embedded and linked child
   documents. The legacy fallback also needs a Replace Contents check: `refresh_in` bypasses
   `refresh_layer`'s unknown-command guard today (`rendering.rs:684–688,715–737`).
4. **Clipboard and rasterization can erase the placement.** Reopen an unverified appearance. Copy Merged,
   then New from Clipboard and export PNG. `edit_cmds.rs:335–340,410–413,465–489,895–916` puts plain
   raster pixels in a new document. Rasterize Smart Object takes the cache and removes the smart record
   (`extra_cmds.rs:1075–1094`); only an absent cache triggers refresh, with its result ignored. A final
   writer cannot distinguish either route from accepted pixels. Decide where explicit bake or refusal
   occurs before these conversions. This is also a correction to D08's frozen-only Rasterize row.
5. **Undo and linked refresh need status checks.** With no package, resize at a cold stage, Undo, Redo,
   then export. Undo restores a document snapshot without reevaluation (`session/history.rs:22–39,54–74`).
   Test a restored snapshot against current grant policy, not the prior snapshot's status alone. For a
   linked source, change the file while the package is missing, use Update Modified Content, reinstall
   and Update again without touching the file. The watcher advances the stamp before refresh and only
   reports successful edits (`link_watch.rs:207–234`). There is no file-change retry on reinstallation
   alone. Check recovery or an explicit stale marker on the saved look.

**Caches checked.** CPU prefix compares root layers and invalidates dependent entries
(`crates/compose/src/prefix.rs:171–210`); GPU residency tracks actual tile ownership
(`crates/gpu/src/cells.rs:578,644`). History thumbnails key snapshot Arc and scratch-read generation
(`crates/ui-egui/src/app/thumbs.rs:26–36`); Layers thumbnails use surface generation
(`crates/ui-egui/src/panels/layers_tree.rs:1391–1409`). No independent stale-pixel hit was established
there when the input pixels change correctly. None of those keys alone proves present eligibility.
Process-wide stage reuse needs distinct identities for differing profile, quality, backend or grant
contexts when those affect output or reuse eligibility. If a failed step falls back and the stack
continues, its successors also depend on that failure and must not be stored as fully Ready.

## Patch order

- **P0.** Selection and manifest helpers are the seam. Removing the engine's dependency still needs P8.
  Special-casing one padded label passes the check while the printable-name import survives. Include
  rejected labels and verify that only the selection dependency moved.
- **P1.** Core filter, renderer and canvas seams are right. Cover refresh_in and filter add/edit, transforms
  and link watch. Image Size already restores empty caches. Keep P1 and P2 atomic if failure can flow to
  stages. A missing-id check in Image Size alone passes while traps and Data Sets still write pass-through.
- **P2.** Correct insertion seam. Depends on typed outcomes and success of dependencies. Disabling all
  stage storage passes retry. Assert Ready reuse, then fail stage one of two and retry with the same keys.
- **P3.** Format/doc conversions are right. The stated producer and output checks need P5 plus real
  preflight before P7 UI. A source hash alone passes the stated tamper test. Swap the cache without
  changing source, mutate only mask, resave with the old reader, and repeat with nested contents.
- **P4.** Command, job, tile, alpha and target seams are sensible. Public use needs P6 policy and resolved
  action recording. A hardcoded built-in Invert passes the matrix. Use another filter, sparse edge,
  partial selection/mask, cancellation and real action replay. Web jobs via run are inline today.
- **P5.** Wire grant checks on entry, cache hit and publish; depends on P6's grants and P3's receipt state.
  An active-only cancellation flag passes the mid-render check while warm hits escape. Revoke after guest
  completion but before publish, then exercise a trusted warm hit.
- **P6.** Install and admit hooks are right. Scratch sessions need current policy in Batch, preview and
  droplets. Hard-refuse inputs two and three and the proposed fixture passes. Vary only the grant across
  identical inputs, then regrant and retry the refused inputs.
- **P7.** Inspector and menus are right. The UI should present host preflight results. A disabled Lab row
  passes while command export, ORA or GIF still writes. Drive the same refusal through each backend.
- **P8.** Include both Cargo dependents, prefs, registry, picker and preview callers. Needs recursive legacy
  behavior and a web decision first. A legacy notice plus Image Size passes while Replace Contents or
  mask editing loses the look, or installed legacy actions fail quietly. Exercise those routes explicitly.
- **P9.** Jobs and session are right. Wire poll/wait, caller reporting, cancel, close and teardown. Removing
  the held entry before edit can lose it on failed adoption. A fake that inserts candidate two immediately
  and makes Adopt a no-op passes final-pixels-only checks. Observe pre-Adopt history, then fail an adoption
  and verify the specified retry/discard semantics and a single successful commit.
- **P10.** Name each host seam. P9 gates generators. Tools, formats and automation need different owners
  and fixtures. A menu stub passes registration. Require gesture-to-undo and bytes-to-edit-to-bytes.

## Verdict by D08 section

| Section | Verdict | Smallest deciding test |
|---|---|---|
| 0 Summary | Revise | Compare frozen ORA with cold Data Sets replacement export. |
| 1 Present path/removals | Revise | Base64 install in web and filter a displayed raster video frame. |
| 2 Smart filters | Revise | Change only the filter mask, retain the old cache and chain digest, reopen. |
| 3 Consumers | Revise | Render the same suspect layer through PNG sequence and GIF; inspect ORA layer PNG. |
| 4 Destructive | Revise | Record an entry, replace it under the same id and run the saved step. |
| 5 Private choices | Revise | Worker done before poll; no history until a valid adoption. |
| 6 Other kinds | Revise | One real gesture through command dispatch creates one undoable edit. |
| 7 Tiles/whole image | Revise | Current video-frame filter; measure sparse and dense tiled runs separately. |
| 8 Patches | Revise | Old-reader resave and a headless refusal before P7 UI lands. |
| 9 Gaps | Blocked | Web replacement parity or a product decision before deletion. |
| 10 Seam files | Revise | Counts match; actual stored params validate independently of actions.play wrapper. |
| 11 Objections | Revise | Cold replacement export and a placed fixed-pixel offset with nonidentity transform. |
| 12 Risks | Revise | Nest an unverified child, save, reopen, then export. |

## Citation audit

I checked 103 claim/citation pairs across §§1–5 and 7–12 and found 24 mismatches. M marks a scope, location
or factual mismatch. Each row counts once, even where the original groups adjacent line anchors. The fifteen
old-to-new file diff counts in §10 also match the local git diff.

| D08 line | Source anchor | Result |
|---|---|---|
| 27 | plugins/runtime.rs:206 | M · Constructs engine. Import refusal is :208–214. |
| 28 | plugins/runtime.rs:17 | OK · 20M fuel slice. |
| 29 | plugins/runtime.rs:46–53 | M · Wall clock default at :54. |
| 30–31 | plugins/runtime.rs:216–224 | OK · Both guest export calls. |
| 32 | geom/lib.rs:37 | OK · 256 px tiles. |
| 33 | plugins/apply.rs:107–112 | OK · Band width budget, clamped to 1–1024 tiles. |
| 34 | plugins/runtime.rs:63–66 | OK · Four default native instances maximum, worker-limited. |
| 34 | plugins/apply.rs:134 | OK · One deadline after planning. |
| 35 | plugins/apply.rs:74 | OK · Maximum 65,536 bands. |
| 35 | plugins/manifest.rs:13 | OK · Max overlap 256. |
| 37–38 | plugins/apply.rs:16–36 | OK · Format flags and mode numbering. Call at :186. |
| 39 | plugins/apply.rs:207–209 | OK · Non-finite replacement. |
| 39–40 | plugins/apply.rs:210–212 | OK · Integer and alpha clamps. |
| 40 | plugins/apply.rs:215 | OK · Coverage blend. Bounds at :79–91. |
| 41 | plugins/registry.rs:14–55 | OK · Registry and revision. |
| 42 | plugins/registry.rs:22–27 | OK · Registry insert replaces by id. |
| 43–44 | plugin_cmds.rs:118–159 | OK · Synchronous Session::edit. |
| 45 | channel_cmds/targeting.rs:125–133 | OK · Routed surface materialization. |
| 45,93 | channel_cmds/targeting.rs:317 | OK · Routing includes plugin.run. |
| 46 | plugin_cmds.rs:133–142 | OK · Preserves locked alpha. |
| 47–48 | plugin_cmds.rs:145–154 | OK · Smart record id and resolved params. |
| 48 | plugin_cmds.rs:113–116 | OK · Editor uses same record shape. |
| 49,86 | engine-core/src/filters.rs:204–236 | OK · Dispatch, no JobCtx passed into guest. |
| 50–51 | plugin_cmds.rs:164–170 | OK · Absence or guest error gives None. |
| 53–54 | session/execute.rs:98–121 | OK · Refusals then hooks. |
| 54,92 | session/execute.rs:497–505 | OK · Bitmap refusal. |
| 55 | session/execute.rs:340 | OK · Render authority scope. |
| 56–57 | engine-core/src/jobs.rs:44–49 | OK · Optional thread-local function pointer. |
| 58 | engine-core/src/jobs.rs:74–79 | OK · No installed gate gives success. |
| 59 | ui-egui/src/app/commands.rs:46 | OK · Installs optional automation-input gate. |
| 59 | ui-egui/src/panels/actions/runner.rs:261 | M · :255–265 installs a kept gate for automation-owned actions. |
| 78–79,96 | selection_cmds.rs:822–823 | OK · Selection uses plug-in naming helpers. |
| 80 | ui-egui/src/menus/items.rs:529 | OK · Hashes registry revision. |
| 80 | ui-egui/src/menus/facts.rs:257 | OK · Registry revision in menu facts. |
| 83 | engine-core/src/install.rs:180 | OK · Preference hook. |
| 84 | smart_cmds/tests/filter_mask_paint.rs:81 | OK · Routing assertion only. |
| 100 | plugin_cmds.rs:203–211 | M · Path loaders. Base64 load is :181–189. |
| 100,435 | docs/plugins.md:3–5 | OK · Web support documented and native formats excluded. |
| 110–111 | doc/src/lib.rs:700–709 | OK · Filter fields and opaque JSON. |
| 111–114 | format/src/manifest.rs:350–351 | OK · Record and cache slots; encoding convert.rs:187–188. |
| 112–114 | format/src/convert.rs:600–601 | OK · Restores record and cache. |
| 128 | smart_cmds/stack_cache.rs:51–54 | OK · Key hashes params. |
| 132 | smart_cmds/rendering.rs:242–258 | OK · None is pass-through. |
| 133–134 | smart_cmds/rendering.rs:643–644 | OK · Puts the returned stage under filter key. |
| 135 | smart_cmds/stack_cache.rs:30–34 | M · 768 MiB native; web is 256 MiB at :35–36. |
| 136 | smart_cmds/rendering.rs:695–701 | OK · Absent command test, not absent package. |
| 137 | engine-core/src/registry.rs:80–82 | OK · Command lookup; plug-in spec at plugin_cmds.rs:309–318. |
| 138 | smart_cmds/rendering.rs:684–689 | OK · Guard then refresh. |
| 139–140 | docs/plugins.md:29–31 | OK · Quoted doc claim; cache may actually be replaced. |
| 142 | canvas_geom.rs:400–402 | OK · Return discarded; refresh writes at rendering.rs:705–708. |
| 143 | image_cmds.rs:471 | OK · Image Size refresh. |
| 143,219 | mode_cmds.rs:240 | M · Arbitrary path. Exact turns at :145–156 do not refresh. |
| 143 | transform_cmds.rs:924 | OK · Refresh attempt discards result. |
| 144,219 | color_cmds.rs:1717–1718 | M · Only refreshes absent cache. :1720–1728 uses present cache. |
| 144 | engine-core/src/link_watch.rs:222 | OK · Changed link refresh. |
| 145,221 | smart_cmds/contents.rs:265–276 | OK · Replaces source then refreshes at :275. |
| 145 | session/execute.rs:364 | OK · Filter-mask edit refresh. |
| 148–149 | smart_cmds/source.rs:184–197 | M · Tests empty cache, regardless of false or ignored Err. |
| 150–152 | smart_cmds/filters.rs:88–104 | OK · Cache-only add appends record. |
| 158–159 | compose/src/prefix.rs:41–52 | M · Fields only. Comparison at :181–210. |
| 159–160 | gpu/src/lib.rs:6–11 | OK · Residency docs; actual pointer check cells.rs:644. |
| 160 | ui-egui/src/app/thumbs.rs:26–30 | OK · Pointer, ids and scratch generation. |
| 162–164 | smart_cmds/rendering.rs:588–591 | OK · Authority check before lookup. |
| 177–180 | smart_cmds/rendering.rs:691–693 | M · Formats warning text. Embed All uses it at smart_cmds.rs:182–193. |
| 192 | compose/src/content.rs:286 | M · CPU skip predicate. Actual CPU pixel read :82–85. |
| 192 | doc/src/lib.rs:877–884 | OK · Surface accessor. |
| 194 | edit_cmds.rs:335–340 | OK · Merged surface. Copy use at :465–475. |
| 196 | engine-paint/src/cmd/stamp_cmds.rs:47–53,66,89 | OK · Stamp composite and entry points. |
| 198 | sample_cmds.rs:200–203 | OK · Eyedropper and sampler composite. |
| 199 | channel_cmds/calc.rs:22,195 | M · Declarations. Reads :47–49,199–218; refs.rs:179–251. |
| 201 | engine-paint/src/cmd/brush_cmds/mixer_live.rs:103–104 | OK · Composite when configured. |
| 203–204 | ui-egui/src/dialogs/filter_dialog.rs:2139–2143 | M · Param scaling; scratch session :2085–2104. |
| 205 | smart_cmds/rendering.rs:666–673 | OK · Truncated stack without filter mask. |
| 207 | ui-egui/src/app/thumbs.rs:33 | OK · Snapshot render, body :34–36. |
| 209 | io/src/lib.rs:1439–1443 | OK · Native preview and thumbnail sizes. |
| 211 | io/src/lib.rs:1388,1561–1586 | OK · Area limit and banded path. |
| 213–214 | io/src/lib.rs:1314–1325 | M · Encoder wrapper. Layer isolation/trim is file_cmds/export.rs:130–160. |
| 215–216 | io/src/smart_map/export.rs:325,364–371 | OK · Unsupported filter omission with warning. |
| 217 | io/src/lib.rs:1420–1435 | OK · ORA/PDF take CPU paths. |
| 226–227 | io/src/lib.rs:1395–1500 | M · Encoder only. Data Sets and Image Processor prepare then encode. |
| 249–250 | engine-core/src/jobs.rs:2369–2410 | M · Snapshot identity only for bound jobs, with exceptions. |
| 251 | plugin_cmds.rs:317 | OK · Journal flag only. |
| 252 | plugin_cmds.rs:100–103 | M · Internal NotFound becomes EngineError::Other at :25–27. |
| 253–254 | file_cmds/batch_run.rs:410–418 | M · Open-doc runner signature. Scratch creation :487–495. |
| 262 | edit_menu_cmds/content_aware.rs:466–541 | OK · Background work and cancellation. |
| 263–264 | edit_menu_cmds/content_aware.rs:592–645 | OK · Single edit and alpha-baked new layer. |
| 266 | engine-core/src/jobs.rs:2338–2346 | M · Finish applies on receiver poll/wait, not at worker return. |
| 268 | ui-egui/src/dialogs/caf_ui.rs:9–12 | OK · Preview plan and Apply/OK command. |
| 302,422 | engine-core/src/shell_commands.rs:98 | OK · Static tool list. |
| 305,424 | Cargo.toml:29 | OK · File-formats pin. |
| 306 | io/src/lib.rs:671 | OK · Import entry. |
| 325 | engine-core/src/allocation.rs:102 | M · 32 GiB on 64-bit, 2 GiB on 32-bit. |
| 325 | image_cmds.rs:282 | M · 8 GiB on 64-bit, 2 GiB on 32-bit. |
| 326,466 | compose/src/masks.rs:206 | OK · Mask working-set limit. |
| 326 | compose/src/render.rs:33 | OK · Commented render cap, constant :35. |
| 335,431 | plugin_cmds.rs:155 | M · Accepts video carried by raster; see video_cmds.rs:152–171,528–537. |
| 371 | engine-core/src/filters.rs:556 | OK · Alpha helper. |
| 382 | engine-core/src/hooks.rs:62 | OK · Admit hook member. |
| 389 | ui-egui/src/dialogs/smart_filter_dialog.rs:116 | OK · Plug-in parameter branch. |
| 390 | ui-egui/src/panels/smart_ui.rs:169 | OK · Plug-in inspector entry. |
| 445–446 | smart_cmds/contents.rs:265–276 | M · Data Sets here; Embed All warnings smart_cmds.rs:182–193. |
| 481–483 | smart_cmds/rendering.rs:607–611 | M · Placement only; actual filter loop :635–649. |
| 493–494 | plugin_cmds.rs:61–98 | OK · Preview scaling only. |

Two adjacent claims need separate checks. Journaling starts from command params and can transform them
(`jobs.rs:2303–2321`), so the smart-filter constructor does not establish the saved action shape. The
legacy reader accepts both nested and top-level params (`plugin_cmds.rs:43–55`). The §10 citation
`actions_cmds.rs:249–251` checks the actions.play wrapper, so test stored step validation independently.
