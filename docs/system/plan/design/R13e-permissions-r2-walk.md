# R13e · Walk of the runtime and permissions chapter, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R13e, returned by 08:20 UTC. Independent walk of [D13b revision
> 2](D13b-runtime-permissions-r2.md). Accept sections 4 and 8; revise the rest. It writes the author's permission
> model in five sentences. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is
> in the [queue](QUEUE.md).

15 December 2026 · task R13e · pins: plugins-effectcraft `212e73e0a0af`, plugins-filmcraft `9a5b06ca4b9f`,
plugins-photocraft `f488dbacd4bb`, plugins-craft-extensions `7c9c70be34e1`; revision 1 at plugins-home `ed2af48`.
Opus Medium independent review; source reading only. Nothing was built or run. All four pins and every named input
file were confirmed present before reading. Every figure below is a count unless it carries a unit.

## 1. Gate locations

### 1.1 Cited locations

| Cited | Found at the pin | Verdict |
|---|---|---|
| EC `crates/engine/src/session/dispatch.rs:10` | `pub fn execute`; gate `take()` at :11, restored at :13 | Exact |
| EC `dispatch.rs:85` | `pub fn without_gate` | Exact |
| EC `crates/engine/src/lib.rs:305` | `pub command_gate: Option<CommandGate>` | Exact |
| EC `crates/ui-egui/src/menus/invoke.rs:234` | `app.session.check_gate(id, &params)?` for UI-only ids | Exact |
| EC `crates/effects/src/plugin.rs:706` | `fn run_slot`; :707 returns the input buffer unchanged when the slot is empty | Exact; :707 matters (§3) |
| EC `crates/ui-egui/src/frames.rs:2152` | comment; disk key built :2154, disk read :2155 | Moved by 2 lines |
| EC `crates/engine/src/session/render.rs:87` | `pub fn thumbnail_job` | Exact, but one consumer only |
| EC `crates/engine/src/render_queue.rs:854` | `pub fn poll_render` (status drain) | Wrong: worker starts at :785–787 |
| EC `crates/engine/src/session/edit.rs:12` | `pub fn edit` | Exact |
| EC `crates/engine/src/background/remote.rs:456` | `Renderer::new` inside `pub fn resume` (:448) | Moved: delivery is `resume`'s return |
| FC `crates/engine/src/lib.rs:1098` | `pub fn execute`; polls jobs :1102–1121 before `spec.run` :1156 | Exact |
| FC `crates/engine/src/graphics.rs:842` | nested `(find_spec("graphics.newShape")?.run)` | Exact |
| FC `crates/render/src/lib.rs:598`, `plan.rs:527` | `item_layer_ex`, `push_item` | Exact |
| FC `crates/ui-egui/src/frames.rs:1620` | `fn preview_frame` (warm read) | Exact |
| FC `crates/engine/src/export_tools.rs:545`, `export/src/pipeline.rs:288` | `spawn_export`, `frame` | Exact |
| FC `lib.rs:625`, `:1322`, `:1447`, `:1493`, `:983` | `pub project`, `edit_with_display_flag`, `roll_back`, `edit_sequence`, `poll_persistence` | Exact |
| FC `commands.rs:2530`, `:2555` | `clip.rename` spec; item write :2555, clip write :2559 | Exact; clip write is :2559 |
| PC `crates/engine-core/src/jobs.rs:1976` | `fn dispatch_with_commit` | Exact |
| PC `session/execute.rs:98`, `:118`, `:334` | `admit`, admit hooks loop, `edit_with` | Exact |
| PC `jobs.rs:74` | `authorize_render_command`: `None => Ok(())` at :77 | Exact |
| PC `cmd/smart_cmds/rendering.rs:590`, `cmd/plugin_cmds.rs:118` | per-filter authorize call; `fn run` | Exact |
| PC `crates/compose/src/content.rs:286` | inside `empty_in` (:280), a transparency test | Wrong: not a consumption point |
| PC `jobs.rs:1674`, `:260` | `poll_jobs`; job `commit()` | Exact (see §4 on :257–259) |
| Kit `crates/ext-store/src/store.rs:197` | `fs::rename`; auto-enable is :200–201 | Moved by 3–4 lines |

Score: 27 locations checked: 22 exact, 3 moved, 2 wrong.

### 1.2 Dispatch routes searched

Search terms, per editor: `fn execute`, `execute_checked`, `execute_for_script`, `check_gate`, `without_gate`,
`command_gate =`, `authorize`, `RENDER_AUTHORIZATION`, `\.run\)\(`, `(spec.run)`, `session.edit*(`, `edit_group`,
`make_mut(&mut …project)`, `s.project =`, `poll_jobs|poll_persistence|poll_render`, `thread::Builder|spawn(`,
`dropped_files`, `autosave|recover`, `fn main`, `apps/`, `script`, `automation`, `control`, `presets`.

Routes that do not pass the cited gates (production code only; test code excluded):

| Editor | Route | Location | Why it misses |
|---|---|---|---|
| EC | Nested handler call | plugins-effectcraft/crates/engine/src/cmd/nav_more.rs:96 | `(set.run)(s, …)` skips `execute` |
| EC | Public project storage | plugins-effectcraft/crates/engine/src/lib.rs:107–108 | `pub project`, `pub history`; table seals FC only |
| EC | Control channel gate swap | plugins-effectcraft/crates/ui-egui/src/app/frame.rs:94–100 | Second manual swap beside input.rs:92–99 |
| EC | Render worker | plugins-effectcraft/crates/engine/src/render_queue.rs:785 | Cited :854 only drains status |
| EC | Empty plugin slot | plugins-effectcraft/crates/effects/src/plugin.rs:707 | Returns input as if processed |
| FC | Nested handlers | plugins-filmcraft/crates/engine/src/graphics.rs:867, marker_color_commands.rs:92 | Skip `execute` (:842 cited) |
| FC | Background adoption | plugins-filmcraft/crates/engine/src/stabilizer.rs:572 | `s.project = Arc::new(p)`; no :1322, no History |
| FC | Dynamic trim replay | plugins-filmcraft/crates/engine/src/trim.rs:607, :613, :650, :673 | Replaces project, edits History by hand |
| FC | Media refresh | plugins-filmcraft/crates/engine/src/media_watch.rs:423 | `Arc::make_mut(&mut self.project)` |
| FC | Project replacement | plugins-filmcraft/crates/engine/src/commands.rs:1831, :5812, :5904, :5945; project_tools.rs:732 | Direct assignment |
| PC | Nested handlers | plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:69, :78, :96, :112 | `(x.run)(s, …)`: no `authorize`, no `admit` |
| PC | Preset call | plugins-photocraft/crates/engine-core/src/presets.rs:631 | Calls `authorize` if set, skips `admit` (:98) |
| PC | Public gate field | plugins-photocraft/crates/engine-core/src/lib.rs:309 | `pub authorize`; `None` runs everything (UI, CLI) |
| PC | Committed job | plugins-photocraft/crates/engine-core/src/jobs.rs:257–259 | Result "is applied even if its document was closed" |

Some of these are in the S01 census the chapter points to (FC stabilizer, media_watch, trim, project_tools, PC
presets); EC nav_more.rs:96, FC graphics.rs:867, PC fill_key_cmds.rs and PC lib.rs:309 are in neither R13b nor S01.
Drag and drop (EC app.rs:207, PC app/files.rs:77) reaches open/import commands, so it passes `execute`. Script and
automation reach `execute_for_script` (EC dispatch.rs:66) or `execute`. Autosave recovery found no direct write.

**Type or convention.** §2 text asks for type enforcement ("a missing proof cannot type-check"), which is right.
But the table anchors are function bodies, where a check is convention. The type seam that a new route cannot
avoid is the registry handler type, which is public in all three editors: EC `crates/engine/src/cmd.rs:117`,
FC `crates/engine/src/commands.rs:35`, PC `crates/engine-core/src/registry.rs:26` (`pub run: Run`). It takes
`&mut Session`, so any crate can call it. The chapter never names these fields, EC `pub project`, or PC
`pub authorize`. Today every gate is convention; the chapter's plan reaches type enforcement only if it names them.

## 2. Six families against real plugins

R = document read, P = propose, E = edit, M = media read, F = files, C = clipboard, 0 = no grant (slot inputs).

| Row | Plugin | Needs | Uncovered or over-broad |
|---|---|---|---|
| AE002 | Continuum | 0, R (tracking data) | Endpoint pair is a slot input: fine |
| AE081 | Expressionist | R, E (expression text) | — |
| AE012 | Composite Brush | 0, E (D15 gesture) | — |
| AE036 | Flicker Free | 0 (temporal ports) | — |
| AE093 | Bodymovin | R (whole comp), F write | **Fonts** (face bytes for export): none |
| AE077 | Motion Tools Pro | E (many verbs) | Document ceiling grants every listed verb as standing auto-commit |
| AE097 | Templater | F read, E, F write | Headless batch: no Job route named |
| AE010 | Supercomp | 0 (backdrop, peers) | **Another layer**: only via D38 A28 reference port, absent from §1 |
| PR018 | PluralEyes | M audio, E | M over all sequence media is broad but typed |
| PR013 | Motion Tracker | M, E (mask keys) | — |
| PR021 | Motion Bro | E (sequence-wide) | **Presets folder**; E sequence ceiling far wider than "insert one preset" |
| PR007 | Knights Arrow | M (frame), C copy | — |
| PR085 | AfterCodecs | F write | Writer slot, not a permission: unrouted |
| PR036 | FilmConvert Nitrate | 0 | **Colour profiles** if not packaged |
| PR001 | Excalibur | invoke commands | Nothing covers command invocation; correct to refuse, say so |
| PR078 | Clear | 0 (live audio) | Model beyond 128 MiB needs a stated exception |
| PC022 | Retouch4me D&B | 0, E (new layers) | — |
| PC083 | Layer Exporter Pro | R (layer list), F write | **Another layer's pixels**: M is project media, not layers |
| PC068 | Lazy Nezumi | stylus | **Hardware**: refused (devices cut); D15 gesture samples partial |
| PC033 | AKVIS OilPaint | 0, E (gesture) | — |
| PC077 | Exr-IO | F read, E | — |
| PC053 | TK9 | 0 (composite), E (channels) | Composite of other layers; "actions" = command invocation |
| PC003 | Nik Collection | 0, E | **User presets folder**: F needs a fresh pick each time |
| PC114 | ColourMapX | M or F | **Second open document**: no family; only a file pick |

Needs with no family: another layer's pixels in PC (PC083, PC053) and, in EC, unless the A28 port is written into
§1; font bytes; system colour profiles; persistent user presets folder; a second open document; hardware (refused by
design); command invocation (refused by design). Over-broad: E with a document ceiling is a standing auto-commit of
every listed verb (AE077, PR021); M without a range ceiling for analysis plugins (PR018).
**Result: about right in number, too few in coverage.** Add two host-resolved, grant-free resource kinds (fonts and
colour profiles, as D40 already hashes them), a declared peer-layer port in the "No grant" row, and a persistent
directory grant for presets. Keep hardware and command invocation refused and say so.

## 3. Approval walk: a colleague's document with an unapproved plugin

Chapter text (§3 "A foreign document…", §2 "Final output requires every expected producer"; D15 r2 status table):
nothing guest runs; no prompt on open; the pin is inert and named; editable save keeps pins; a foreign saved preview
never supplies final output; the document cannot install, enable or ask.

| | EffectCraft | FilmCraft | PhotoCraft |
|---|---|---|---|
| What runs | Native layers | Native clips | Native layers; destructively applied pixels are native |
| What is shown | Unstated. Today an empty slot passes input through (plugin.rs:707): looks processed | Unstated; no plugin path in source today | Unstated: stored smart stage or unfiltered? (rendering.rs:590 fails open today, jobs.rs:77) |
| What is refused | Guest work, consent, install | same | same |
| View | Yes, content of the occurrence unstated | Yes, same | Yes, same |
| Export | Refused (missing producer); no "export without" path stated | Refused, same | Refused for flatten/Export As; unstated for Save As composite |
| Save | Editable save keeps pins | same | PSD needs a composite; "omit or mark" undefined |

Gaps: (1) what the viewer shows in place of an inert occurrence, and a visible mark; (2) whether export offers an
explicit, user-chosen bypass (a native edit that turns the effect off is allowed, so say it); (3) PC composite on
save; (4) a trusted path from the inert notice to Plugins UI (installed-but-Off versus not installed differ).

## 4. Revocation mid-work

| Case | Chapter outcome | Source fit | D40 "current rights" (rule 5–6) |
|---|---|---|---|
| During render or export | Fence ticket; queue rechecks at start, lookup, final commit; discard staged set; "Export stops" | EC worker is :785 not :854; FC :545/:288 | Consistent |
| During a stroke | Private draft; one checked commit; Denied; zero history; shown pixels stay disclosed | PC live commit owned by one dispatch (:1928–1930) | Consistent |
| Background job ending in an edit | Adoption needs current review generation; revoke discards | PC jobs.rs:257–259 applies a COMMITTED result regardless; FC stabilizer.rs:572 writes directly | **Unstated which wins after COMMITTED** |
| Cached result on disk | Fence cache entries; lookup rechecks; evict after last reader | EC frames.rs:2154 key has no authority term today | Consistent in text |
| Proxy or rendered file | "Won file receipts stay delivered" (§3) | EC proxy attach render_queue.rs:952 (D40) | **Conflict**: a delivered proxy can feed preview as reuse |

Required: revoke beats adoption until the transaction guard; COMMITTED is not a linearization point for authority.
A delivered file stays on disk but cannot stand in for the revoked producer.

## 5. Runtime limits

| Work | Numbers | Recomputed | Policy only |
|---|---|---|---|
| Interactive | 100 ms soft; 500 ms escalation; 1 ms epoch tick (fixture inputs) | H = S + 500 ms: correct | Per-route deadlines |
| Jobs | 60 s total; 1 s slices; 500 ms escalation (fixture inputs) | 60 slices per Job: consistent | Longer Jobs declare a cap |
| Memory | 256 KiB stack; 4 tables; 128 MiB raster; 64 MiB span | P = 3840×2160×4×4 = 132,710,400 B = 126.5625 MiB ✓; 18P = 2,278.125 MiB ✓; 3P/7P and 4P/12P = n+2 and 2n+2 ✓ | Exceptions, reservations |
| Live audio | 48,000 Hz; spans 32/64/128/512 frames | 0.667, 1.333, 2.667, 10.667 ms ✓; 1.5 periods ✓; 15 periods ✓; 2×4 B×512×2 = 8,192 B ✓ | Lead, ring depth, miss limit, worker bound |

All 9 figures recompute correctly. Note: one UHD f32 frame is 0.989 of the 128 MiB default and 1.98 times a 64 MiB
span, so the default makes every UHD float effect a tiling or exception case; say so. Interactive and Job limits are
fixture inputs, not shipping numbers; live audio is policy only. That is honest but leaves no number to qualify.

Containment: a trap destroys one instance; other placements of the same plugin continue. A hang escalated to hard
termination, or memory exhaustion with unknown allocator state, kills the runner, which is per installation per
editor process: every placement of that plugin in every open document fails, including a live audio lineage if the
same runner hosts it. Other plugins are in other runners and continue, except for the shared memory ledger.
"Suspend after two abnormal exits per digest per editor session" lets one foreign document disable a plugin for
the user's own documents. Worker count per runner is not stated, so whether one hung slice blocks siblings is open.

## 6. Disposition sample (every third row from row 1; 25 rows)

Counted 76 rows: 64 A, 6 C, 2 R, 4 O, matching the claim.
Reflected in the text (22): R13b §1 M1, M4, M7, native helper evidence (§5 last para), §2 EC public bypass, §3 walks
2, 5, 8, §6 prepare/resource, positive consumer list, PQ1 item 3, §8 process qualification (O), lifecycle, D36a
§§4,9 budget, F7–F9 (partial: no live bypass policy), A9-1 identity/order, live qualification (O), D38 devices,
ui.replace, receipt cuts (R), R38 digest/custody, AU1 FC capability discovery.
**Misses (3):** R13b §3 walk 11 "offline rollback resistance stays unclaimed" (only in the table); R13b §8 arithmetic
"one/four workers, including sink and retiring runner" (§5 computes one worker only); D36a §6 F3–F4 "freeze flag
conveys no bytes" (absent from §5). Outside the sample, D36a §6 F5 key input and stems also has no body text.

## 7. Simplicity

Five sentences an author can be given:
1. Your plugin always gets its own parameters, its own state and the inputs its slot hands it, with no permission.
2. Anything else is one of six typed requests in your entry's signature: read named document fields, propose a
   change, make a change, read named media, open or save files the user picks, or copy and paste when the user
   asks; each states its target, scope and purpose.
3. The user sees exactly those requests when turning your entry on; nothing runs before that, a document never
   grants anything, and the user can take any grant back at any time.
4. The host checks again at the moment of use; you get `Denied` without access, `Conflict` if the target changed,
   and a change applies wholly or not at all.
5. There is no network, device, background or native code: your WebAssembly runs inside fixed time and memory
   limits, and a failure discards that work and may stop your plugin's other work in that editor.

Removable: fold Propose into Edit as a review mode (`Edit<…, Review>`), giving five families; drop time-limited
grants (clock fail-closed rules disappear) and "Once" unless a workflow needs it; drop `Directory<List>` if the
presets grant above replaces it.

## 8. Verdicts

| Section | Verdict | Exact change |
|---|---|---|
| §1 Requests | Revise | Add peer-layer port to "No grant"; host-resolved fonts and colour profiles; persistent presets directory; name second document and hardware as refused |
| §2 Gate | Revise | Fix EC render_queue :854→:785, remote :456→`resume` :448, PC content.rs:286, kit :197→:200–201; add EC plugin.rs:707 and §1.2 routes; name the `pub run: Run` fields, EC lib.rs:107–108 and PC lib.rs:309 as the type seam |
| §3 Consent/revoke | Revise | Per-editor foreign-document walk (§3 here); committed-job and proxy-receipt order (§4 here) |
| §4 Edits | Accept | — |
| §5 Runtime | Revise | State UHD f32 against 128 MiB; worker count per runner; separate live audio runner or state cross-kill; four-worker arithmetic |
| §6 Failure | Revise | Suspension counter per document or user-started work, not per digest per session |
| §7 Dispositions | Revise | Put the 3 misses and F5 into the body |
| §8 Fixtures | Accept | Fixture 1 should list the §1.2 routes by name |

Three required changes:
1. **Name the type seam.** Make each editor's registry handler (`pub run: Run` at EC cmd.rs:117, FC commands.rs:35,
   PC registry.rs:26) take `Authorized<Command>`; make EC `project`/`history` and PC `authorize` private; add the
   14 routes in §1.2 to the census with a compile-fail fixture each.
2. **Write the foreign-document walk.** For each editor: what an inert occurrence shows (never a silent
   pass-through, so fix EC plugin.rs:707), whether export refuses or offers an explicit native bypass, what PC
   writes as a composite, and the trusted route to Plugins UI.
3. **Settle revoke order for committed work.** Revoke beats adoption until the transaction guard, overriding PC
   jobs.rs:257–259 and FC stabilizer.rs:572; a delivered file or proxy is never a reuse source for a revoked
   producer (D40 rule 5).
