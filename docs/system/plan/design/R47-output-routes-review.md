# R47 · Review of closing the output routes

> **Integrator note (Fable, 15 December 2026).** Task R47, file written 08:35 UTC. Review of
> [D47](D47-output-routes.md): 14 of 50 sampled hand-offs are not terminal; routes were missed; 8 of 9 hardening
> patches change behaviour for users with no plugins. "What enforces it" is blocked. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R47 · plugins-effectcraft 212e73e0a0af · plugins-filmcraft 9a5b06ca4b9f ·
plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d (all four pins re-checked; working trees clean).
Opus Medium independent review; source reading only. Under review: D47-output-routes.md. Nothing was built or run.

Every number below is a count unless it is a pin, date, line, route ID or row number. "Exact" means the named
function exists in the named file and the cited line is inside it.

## 0 · Arithmetic check

The draft's counts reproduce from its own tables and SINK1.tsv (272 data rows, 9 columns each):
function rows EC 66 / FC 57 / PC 73 (196 in total); shared 11 / 5 / 10 (26); standalone "!" rows 55 / 52 / 63 (170).
Route codes in the atlas: 151 carry "?" = 107 R (31 AR? + 76 PR?) + 17 V (PV?) + 10 S (4 PS? + 6 AS?) + 17 K (KK?).
The PM routes (8) are all known, so M = 0 unknowns, as stated. No count error found.

## 1 · Hand-off functions opened (50 sites)

I took every fourth row (rows 1, 5 … 57) in each editor table: 15 per editor, 45 in total. I added the five largest
shared groups not already in that sample (PC `write_file` was row 13). Result: 50 sites opened. All 50 are exact.
None was missing or had moved out of its function. The harder question is whether the site is the **last point
before bytes leave**. For 14 sites it is not, or it holds only for one branch.

| # | Site | Verdict | Last point? |
|---|---|---|---|
| EC1 | `run_next` frames.rs:2187 | exact | K insert only; viewer present and disk put (frames.rs:2195) come later |
| EC5 | `get_for_viewer` frames.rs:1193 | exact | yes, returns the shown stand-in |
| EC9 | `sample_image` sample.rs:128 | exact | intermediate; this line *is* the zero fallback |
| EC13 | roto `render` roto.rs:538 | exact | intermediate (Option) |
| EC17 | `post_render_action` render_queue.rs:953 | exact | yes, `proxy_set` adoption |
| EC21 | templates `save_as` templates.rs:902 | exact | **no**: poster encoded at :903, written at :909 `write_user` |
| EC25 | `carry_disk` frames.rs:1480 | exact | yes |
| EC29 | `start_render_with` render_queue.rs:751 | exact | **no**: browser offload; bytes leave at worker reply / download |
| EC33 | automation `render_frame` tools.rs:423 | exact | yes (reply) |
| EC37 | staging `commit` staging.rs:38 | exact | yes (rename) |
| EC41 | `start_audio` playback.rs:73 | exact | **no**: samples leave later in the device fill callback |
| EC45 | content-fill `store` content_fill.rs:324 | exact | yes |
| EC49 | `capture_thumbnail` home.rs:162 | exact | yes |
| EC53 | pcraft `decode` pcraft.rs:126 | exact | intermediate (K read) |
| EC57 | web `pump` audio.rs:86 | exact | yes |
| FC1 | `run_job` frames.rs:1525 | exact | intermediate worker |
| FC5 | trim `picture` trim_monitor.rs:50 | exact | yes |
| FC9 | `cli_render` main.rs:610 | exact | **no**: :610 encodes; write is :611; offline check runs after the write (:613) |
| FC13 | `frame_signal` scopes.rs:82 | exact | yes |
| FC17 | `render_audio` previews.rs:813 | exact | yes (`write_all`) |
| FC21 | export `frame` pipeline.rs:319 | exact | **no**: returns planes to the encoder |
| FC25 | `Out::finish_path` output.rs:61 | exact | **no** for files; see below |
| FC29 | `start_source_audio` source_playback.rs:274 | exact | **no**: `audio.start(fill)` hands a callback |
| FC33 | `normalize_mix` sequence_extras.rs:242 | exact | yes (A) |
| FC37 | MCP `render_frame` server.rs:456 | exact | yes |
| FC41 | `scrub_mix` source_playback.rs:63 | exact | yes |
| FC45 | recovery `tick` recovery.rs:91 | exact | **no**: `write_then` queues; the write runs later in `spawn_local` |
| FC49 | `restore_copy` recovery.rs:189 | exact | yes |
| FC53 | `write_png` control.rs:205 | exact | yes |
| FC57 | `request_sequence` waveforms.rs:268 | exact | yes |
| PC1 | `render_content_with` content.rs:84 | exact | intermediate; line is the transparent fill |
| PC5 | `layer_m` convert.rs:188 | exact | intermediate serialisation |
| PC9 | `filter_fx` export.rs:369 | exact | intermediate; warn-and-omit |
| PC13 | `write_file` paths.rs:44 | exact | yes (atomic write); wasm variant at :49 refuses |
| PC17 | `plan_copy` edit_cmds.rs:467 | exact | intermediate; clipboard write later |
| PC21 | `stamp_down` stamp_cmds.rs:89 | exact | yes (A) |
| PC25 | `merging` layer_menu.rs:354 | exact | site is a closure inside the spec builder; name misleads |
| PC29 | `sample_color_at` sample_cmds.rs:203 | exact | yes |
| PC33 | `gray_values` analysis_cmds.rs:808 | exact | yes |
| PC37 | `via_copy` placing.rs:430 | exact | yes (A) |
| PC41 | `render_in_with_source` rendering.rs:644 | exact | yes (`stack_cache::put`) |
| PC45 | `write_layer_file` export_dialog.rs:1564 | exact | **no**: raw writer callback at :1566–1567 |
| PC49 | `preview_document_for_target` filter_dialog.rs:2085 | exact | intermediate |
| PC53 | autosave `worker` autosave.rs:223 | exact | yes |
| PC57 | `write_render` headless.rs:538 | exact | yes |
| S1 | FC `Services::write_file` engine/src/lib.rs:205 | exact | **wrong**: trait declaration, not a body |
| S2 | EC `write_output_with` output_guard.rs:906 | exact | yes |
| S3 | EC `Out::finish` out.rs:38 | exact | **wrong** for files |
| S4 | EC `run_work` render_queue.rs:497 | exact | **no**: `export_async` call; bytes leave in `Out` writes |
| S5 | PC `export_stages_with_renderer` io/src/lib.rs:1439 | exact | intermediate thumbnail; final write later |

Problems with the sites:

- **`Out::finish` (EC) and `finish_path` (FC) are not exits for files.** Bytes reach disk through the `Write` impl
  (plugins-effectcraft/crates/export/src/out.rs:55-60). Creation and truncation happen first, at
  plugins-effectcraft/crates/export/src/out.rs:26 and plugins-filmcraft/crates/export/src/output.rs:46-51.
  `finish` is the exit only for the in-memory sink (out.rs:48, output.rs:67). The draft's prose says the same
  ("Out::finish is too late"), but 2 atlas rows still name them for 10 routes (EC 23–27, 68; FC 125, 131, 167, 168).
- **FC `Services::write_file` is a trait method.** Its exits are the implementations:
  plugins-filmcraft/crates/engine/src/lib.rs:299 (desktop atomic write) and the web writer
  plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365, which is listed separately as standalone route 153.
  The draft also misses a sibling method, `write_file_new` (plugins-filmcraft/crates/engine/src/lib.rs:303).
  It has 11 call sites, including plugins-filmcraft/crates/engine/src/interchange.rs:46, which writes the
  processed-clip WAV (route 135).
- **PC shared render.** Routes 248, 249 and 261 all render through one function,
  plugins-photocraft/crates/automation/src/files.rs:241 (`render_png_with_warnings`). The atlas does not name it.
- Rows that hand off to an audio callback, a queue or a worker are not exits. That covers EC41, FC29, FC45, EC29
  and S4. The ticket must be consumed where the bytes actually leave, and §2 explains why the current rules
  cannot reach those places.

## 2 · The type `Checked<'use, T>`

Under the draft's rules, Checked is private-field, has no Clone or serde support, has no unchecked constructor and
is consumed by value. That closes ordinary construction and duplication. These holes remain:

| Hole | How | Smallest rule that closes it |
|---|---|---|
| H1 forge by brand mixing | A plain `'use` unifies across two guards, so a Checked from guard A can satisfy a sink under guard B | Issue only through `fn with_checked<R>(…, f: impl for<'g> FnOnce(Checked<'g, T>) -> R)`, with an invariant brand (`PhantomData<fn(&'g ()) -> &'g ()>`) |
| H2 store past use | If editor code constructs or owns the guard, it can `Box::leak` it, giving `'use = 'static` | The guard is never returned to editor code; the H1 closure is the only scope |
| H3 cross an await | "Never hold the guard across an await" is prose only | In H1, require `R: 'static` and a synchronous `FnOnce`; the closure cannot be async, so Checked cannot reach an `.await` |
| H4 send to a thread | `Checked<T>` is auto-`Send`/`Sync` when `T` is; `std::thread::scope` can move it within the lifetime | `PhantomData<*const ()>` makes it `!Send + !Sync`; a compile-fail fixture proves it |
| H5 rebuild from raw parts | `unsafe { ptr::read(&c) }` duplicates it; `transmute` forges it | Every crate that names a sink or Checked carries `#![forbid(unsafe_code)]`. Today: EC 1 file has `forbid`; FC has 0 and 13 files with unsafe; PC has 22 `forbid` files |
| H6 extract through a scoped read | K "allows a scoped read". `&T` with `T: Clone`, or `&[u8]`, copies pixels out | The scoped read yields only a kit view type with no slice or Clone; the copy stays inside the kit |
| H7 escape through the trusted sink | "Compile sinks inside the kit" cannot hold. VideoToolbox, OPFS, the print portal, the AudioWorklet, egui textures and atomic writes are editor code in editor repos, and the kit is pinned by git rev | Make one `output` crate per editor the only crate that can enable a sealed kit feature. Enforce that with a dependency-graph check in CI, not a comment |

Does the lifetime survive the editors' real paths? No, and the draft's own "reissue at dequeue" relies on that.
Every exit below is `'static`, a different thread or an async continuation. Under H1–H4, a `Checked<'use>`
cannot reach any of them, so the check binds to the step before the irreversible one, not to the step itself:

- EC async render: `run_work` is `async fn` (plugins-effectcraft/crates/engine/src/render_queue.rs:429) and calls
  `export_async` at render_queue.rs:497. The writes happen across awaits inside
  plugins-effectcraft/crates/export/src/lib.rs:241.
- EC GPU readback: the `map_async` callback is `move` + `WasmNotSend`
  (plugins-effectcraft/crates/gpu/src/context.rs:2526). FC's equivalents are
  plugins-filmcraft/crates/gpu/src/lib.rs:1399, 1476, 1595 and 1641. PC reads back in bands through a sink
  closure (plugins-photocraft/crates/automation/src/gpu.rs:230), so bytes stream out before the outcome is known.
- Worker threads: FC frames at plugins-filmcraft/crates/ui-egui/src/frames.rs:852; PC autosave at
  plugins-photocraft/crates/format/src/autosave.rs:108.
- Audio devices: FC `audio.start(fill)` (plugins-filmcraft/crates/ui-egui/src/source_playback.rs:274); EC
  plugins-effectcraft/crates/ui-egui/src/app/playback.rs:73.
- Async writes: FC CLI `write_file(..).await` (plugins-filmcraft/apps/filmcraft-cli/src/main.rs:611); FC OPFS
  `write_then` queue, which coalesces by path (plugins-filmcraft/apps/filmcraft-web/src/opfs.rs:73).

The design needs a second, runtime half: a **revocation epoch** that the sink re-reads just before its irreversible
step (rename, enqueue, postMessage, device submit). The draft gestures at this ("reissue at dequeue, submission and
commit") but gives no mechanism for code outside the lifetime.

## 3 · Routes the census missed

Search terms, run per editor over `crates/` and `apps/` with test files excluded: `fs::write(`, `File::create(`,
`atomic_write(`, `write_file(`, `arboard`, `set_image(`, `copy_image`, `clipboard.*image`, `DragSource`,
`drag_out`, `NSDraggingSource`, `os_drag`, `quick_?look`, `QLPreview`, `print_`, `share_`, `thumbnail`,
`compose::thumbnail(`, `mask_thumb`, `channel_thumb`, `navigator`, `preset.*preview`, `crash`,
`panic::set_hook`, `save_png`, `write_png`, `postMessage`, `download`, `map_async`. I compared each hit file
against SINK1's entry column and read the hits that touch output.

Routes not in SINK1.tsv (5 sites):

| Editor | Site | Kind | Why it is a route |
|---|---|---|---|
| PC | plugins-photocraft/crates/ui-egui/src/home_recent_ui.rs:256 | screen | Home recent thumbnail of an *open* document, built with `compose::thumbnail(&st.doc)` |
| PC | plugins-photocraft/crates/ui-egui/src/canvas/navigator.rs:75 | screen + cache | Navigator: GPU canvas texture or CPU thumbnail, cached at :125 |
| PC | plugins-photocraft/crates/ui-egui/src/panels/channels_panel.rs:234 | screen | Channels panel thumbnails of the composite |
| PC | plugins-photocraft/crates/automation/src/files.rs:65-68 | file | `.pcraft` previews (thumbnail and 1024 px composite) built for automation saves (:84), outside io/src/lib.rs:1439 |
| FC | plugins-filmcraft/crates/engine/src/lib.rs:303 (`write_file_new`) | file | 11 call sites outside the "shared" writer group |

Nothing found for outbound OS drag (0 files in each editor), Quick Look (0), share outside PC route 197, print
outside PC, or crash-report image attachments. plugins-effectcraft/apps/effectcraft/src/crash_report.rs writes
text only. EC scripting (crates/engine/src/cmd/scripts.rs) writes scripts and settings and reaches pixels only
through commands that are already routes. FC `script_commands` is about screenplays. One false lead:
`textures.rs:119` returns a stale thumbnail with no badge, but it belongs to route 102, so route 102's V policy
must cover it.

## 4 · Ten bypass attempts with the type in place

| # | Attempt | Result |
|---|---|---|
| 1 | Read pixels back from a GPU texture cache | **Delivered wrongly.** Presented textures are registered with egui, and any UI code holding the wgpu render state can copy and map them. "GPU handles private" does not cover the presentation texture. A held V frame, or one read just after revocation, can be read back |
| 2 | A thumbnail writer | **Delivered wrongly** for the PC Navigator, Channels and open-document Home thumbnails (§3), which no table assigns. Refused for listed thumbnails once migrated |
| 3 | Copy to clipboard | Refused at copy (PC 206, EC 20). **Outside the guarantee** afterwards: OS clipboard bytes outlive revocation |
| 4 | A proxy file reused after revocation | Refused: proxy reads (FC 163, EC 39) re-enter as untrusted candidates, then K. Project Manager's raw copy of previews (FC 145) is refused only if it goes through P, as listed |
| 5 | A preview frame promoted to export | Refused: the ticket binds the operation. A frame-cache hit inside export is refused or passed by the K reissue |
| 6 | A native fallback that returns the input | **Outside the guarantee** (the draft says so). Examples: transparent fill at plugins-photocraft/crates/compose/src/content.rs:84, zero sample at plugins-effectcraft/crates/expr/src/sample.rs:128, 1×1 transparent upload at plugins-filmcraft/crates/gpu/src/lib.rs:674. Fixed only by the H patches plus an audit |
| 7 | An export that reads a saved rendition | Refused if the PC fixture "restored cache cannot seed PSD" holds; serialized data re-enters as untrusted |
| 8 | A third-party reader opening a sidecar | **Outside the guarantee.** Bytes published while authorised stay in PSD smart layers, ORA and sidecars after revocation |
| 9 | An older editor build opening the file | **Delivered wrongly.** Under S, historical bytes are "quarantined" inside the file, and an older build ignores the mark and shows them |
| 10 | Time-of-check to time-of-use gap between check and write | Refused on synchronous atomic desktop writes (guard held through the rename). **Delivered wrongly** on async exits (§2): CLI `.await` write, OPFS queue, browser download, worker reply. Revocation after the check still writes |

## 5 · Failure policies

| Route class | Draft | Working editor's view | Change |
|---|---|---|---|
| Long export (R) at hour three | Refuse, no partial | Losing three hours is the worst outcome; the cause is almost always revocation or a pin missing from the start | Pre-flight every pin and authority before frame 0. On a mid-run failure keep private staging, report the frame and offer *resume after restore*; never publish |
| Client review display (V hold) | Hold the last frame with a stale badge | The Video Preview window (EC 91) and full-screen monitors are client-facing; a badge is easy to miss and a held frame misleads | On client-facing or full-screen outputs, clear to a labelled slate instead of holding |
| Autosave and recovery (S) | "Refuse if the format cannot preserve the edit" | Refusing autosave risks losing work; the recovery formats are native | Never refuse autosave: always write editable data and pins with no renditions |
| Caches (K) | Discard, treat as a miss | Right | none |
| Live audio (M) | Marked silence | Right for playback. The marker must not end up in exported mixes | Keep M; add a fixture that a marked gap is not exported |
| Saved file with historical bytes (S) | Quarantine | Older builds read them (bypass 9) | Strip the bytes, or bump the format so older builds refuse |
| Unknown-dependency refusal (R) | "Unknown dependency refuses" | PSDs with unimplemented Photoshop smart filters are passed through today by design (rendering.rs:253-255) | Native-unknown stays pass-through with its warning; refusal is for plugin occurrences only |

## 6 · The nine plain-hardening patches: visible changes without plugins

The draft says the nine H patches can land before the kit work. 8 of the 9 change behaviour for users with no
plugins:

| Patch | Visible change for a user with no plugins |
|---|---|
| EC a (craft_source.rs:2512) | Yes. `pts.unwrap_or(0)` and the nearest-earlier fallback (:2059) serve native media with missing PTS. Refusing them gives errors or blank frames on such files where playback worked |
| EC b (plugin.rs:707) | Partly. The slot part is plugin-only, but surfacing "swallowed analysis errors" turns silently degraded native analysis into errors |
| EC c (out.rs:38) | Yes. Partial output files disappear, an existing target survives a failed render, the false "success" becomes an error, and temp files temporarily need extra disk space |
| FC a (videotoolbox.rs:127) | Yes, macOS only. Using callback time instead of submitted time (:136) and rejecting request-derived GOP hits can drop frames and raise cache misses for all hardware-decode users |
| FC b (effects.rs:508) | Yes. The 1×1 transparent upload (gpu/src/lib.rs:674) happens when a native NV12 frame cannot be sampled; the monitor or export now errors instead of showing a transparent frame |
| FC c (output.rs:61) | Yes. Targets are no longer truncated early, and early sidecars and partial MXF sets disappear on failure |
| PC a (rendering.rs:255) | **Yes, and risky.** The same `None` branch passes through unknown Photoshop filters (comment at :253). Unless the patch tells plugin failures apart, PSD files change |
| PC b (extra_cmds.rs:1085) | Yes. Rasterize Smart Object on a native smart object with an empty cache now aborts where the ignored refresh (:1081) fell back to `content_pixels` |
| PC c (export_dialog.rs:1417) | Yes. Scale-set exports become all-or-nothing, and precompose failures surface |

Each H patch needs a no-plugin regression fixture and a release note. "Plain hardening" undersells user impact.

## 7 · Verdicts

| Section | Verdict | Exact change |
|---|---|---|
| Decision | accept | none |
| What enforces it | **block** | Missing: the H1–H6 rules (branded higher-ranked issuance with `R: 'static`, `!Send`/`!Sync`, no slice view, `forbid(unsafe_code)` where Checked is named), the H7 per-editor output crate with a CI dependency check, and a revocation epoch re-read at each `'static` or async exit (§2) |
| Failure policy | revise | Pre-flight with resumable private staging for long R exports; slate on client-facing V; S never refuses autosave; strip historical bytes instead of quarantining; keep native-unknown pass-through |
| Route atlas | revise | Re-point 2 `Out::finish` rows to file creation and the `Write` impl; replace the trait row with the 2 implementations plus `write_file_new`; add PC `render_png_with_warnings` and the 5 sites in §3; mark callback, queue and worker rows as non-exits |
| R40 replay | accept | none; the draft already leaves "request as output" open |
| Ordered patches | revise | Relabel 8 H patches as behaviour changes; PC a must separate plugin failure from unknown Photoshop filters |
| Fixtures | revise | Add: `!Send` and brand-mixing compile-fail; revocation between check and the async write (CLI, OPFS); readback from a presentation texture; older-build open of an S file; no-plugin regressions for each H patch |
| Author and owner | accept | The third question should also cover native-unknown filters |

## Three required changes

1. **Make the type match its claims.** Issue Checked only inside a branded, synchronous, higher-ranked closure
   with `R: 'static`. Make it `!Send + !Sync`, give the scoped read no slice, and add `forbid(unsafe_code)` in
   every crate that names it. Replace "sinks compiled inside the kit" with one output crate per editor plus a CI
   dependency check.
2. **Bind at the real exit.** Add a revocation epoch that each sink re-reads just before rename, enqueue,
   postMessage or device submit. Re-point the atlas rows that are not exits (`Out::finish` ×2, the trait row,
   callbacks, queues, workers), and add the 5 missed PC and FC sites.
3. **Separate hardening from user-visible change.** Keep native-unknown pass-through. Add pre-flight with resumable
   staging for long exports, never refuse autosave, and add no-plugin regression fixtures before any H patch lands.
