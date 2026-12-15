# D11 · Release plan: phases, patch graph, upgrade and rollback

> **Integrator note (Fable, 15 December 2026).** Task PH1 (Opus 5.5 High, Mac), written 07:25 UTC. First release plan:
> 78 patches, phases P0 to P9. Every size is an estimate. It read the older implementation order at
> `docs/system/plan/work/W8-implementation-order.md`, which uses older EffectCraft and FilmCraft pins, as a claim to
> check. Checked on receipt: no private paths, line lengths, links. Independent challenge R11 (Sol High) is running.
> This plan predates the storage verdict in [D27](D27-native-lanes.md), the life-cycle test in [D37](D37-common-life-
> cycle.md) and the owner's 07:27 UTC direction on simplicity, so its kit patches are provisional. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task PH1 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit
`7c9c70be34e1` (clean 40-file snapshot; old kit `68bd8c3e27f5`), design docs at plugins-home `946c1c9`, all four
checkouts clean when checked · **draft, not reviewed; sizes are estimates**. Nothing here has run. No phase below
is a delivered capability. Every "exit test" is a proposal for an installed editor. Every size is a guess.

**Inputs.** At `946c1c9`: README, BRIEF, D04 r2, D06, D07, D08, D10, D13b, D14, D15 §7, D19 §7, D20 §1, LIMITS,
RULES and W8, which is at `docs/system/plan/work/`, not `plan/` as briefed. QUEUE (working tree). Drafts w4/FR1,
PS1, PQ1, RH3, A5, D22, D23 and w3/GR1. Spot checks at the pins: EC `engine/src/session/dispatch.rs:85`, FC
`engine/src/lib.rs:1098`, PC `engine-core/src/jobs.rs:74`.

**Size unit.** One engineer-week (ew) is about 400–600 changed lines of handwritten Rust, including tests and
fixtures, at this review standard. It excludes review, owner and machine waits. Cross-check: W8 put kit, EC and FC
through F5 at 24,200–44,000 lines (50–90 ew); this plan's sum for that scope is about 55 ew.

## 0. Answer

- **Riskiest assumption.** A plugin bound at the native effect seam reaches every consumer that shows or writes
  that effect, and a failure reaches each of them as an error, never as pixels (§3). Five of the 35 limit rows are
  this assumption failing (L-001, L-003, L-004, L-022, L-033). Every second-writer review so far found a path its
  chapter missed. It can be tested **without guest code**, with a native fault-injection effect at the seam.
- **Recommended ordering.** Native fixes first (Phase 0), bounded by its exit test. Then EffectCraft leads with
  the interpreter in process, FilmCraft replays the same frozen package before anything durable is written, and
  PhotoCraft follows once its two owner decisions are made (§4).
- **Phases.** P0 honest native · P1 EC private seam proof · P2 FC replays the package · P3 first escape from
  disposable storage (EC, FC) · P4 PhotoCraft · P5 qualified delivery · P6 first supported subset and cutover ·
  P7 advanced media · P8 editor extensions · P9 specialised. P0–P6 is about 110–155 ew (estimate).
- **Critical path to P6:** K-01 → K-02 → K-06 → EC-P3 → FC-P1g → FC-P2 → FC-P8 → K-19 → EC-P8. That is about 27 ew
  of serial work, plus the gates between phases.
- **Graph.** 78 patches: kit 20, shared library 6, EffectCraft 16, FilmCraft 20, PhotoCraft 16. 23 are purely
  native. 29 have value with no plugin system at all: 13 fully, 16 in part.

## 1. Patch graph

**Legend.** ID · repo and files · needs · unblocks · failing check (red before, green after) · **Alone** (yes:
useful with no plugin system, an upstream candidate by the owner's route; part; no) · size in ew (estimate). Every
patch lands only after an independent correctness review plus a cost or recomputation review.

### 1.1 Native defects found by the reviews (no guest code)

- **EC-N1** · EC `crates/engine/src/session/dispatch.rs:85` · needs — · unblocks EC-P3 · check: adapter-side code
  that asks for an ungated `Session` fails to compile (D13b R8) · Alone yes · 0.5
- **FC-N1** · FC `crates/engine/src/lib.rs:1098` admit hook on `Session::execute` · needs — · unblocks FC-P0 ·
  check: a policy-denied edit command executes today and must be refused (D13b R6) · Alone yes · 0.5
- **PC-N1** · PC `crates/engine-core/src/jobs.rs:44-79` · needs — · unblocks PC-P5 · check: a plug-in filter
  render with no gate installed returns `Ok` today and must fail (D13b R7, R08 d) · Alone yes · 0.5
- **EC-N2** · EC `crates/engine/src/settings/autosave.rs:144-201` · needs — · unblocks EC-P2w · check: PS1 T1, the
  pinned old EC overwrites 20 new-carrier slots by name; the new build writes names it rejects · Alone part · 1
- **FC-N2** · FC `crates/format/src/autosave.rs:121-194` · needs — · unblocks FC-P7 · check: PS1 T1, the pinned
  old FC deletes 20 schema-23 autosaves in 20 ticks; the new build uses `.fcproj23` or `Auto-Save 23/` · part · 1
- **FC-N3** · FC `crates/engine/src/autosave.rs:706-718` · needs — · unblocks FC-P7 · check: PS1 T2, an old launch
  removes a new-layout recovery directory; new layouts go to a sibling root · Alone part · 0.5
- **FC-N4** · FC `crates/engine/src/commands.rs:5823-5833`, `engine/src/autosave.rs:1351-1356` · needs — ·
  unblocks FC-P7 · check: PS1 T3, an old process overwrites a newer file; a lock or a refusal on reopen · part · 1
- **PC-N2** · PC `crates/format/src/autosave.rs:568-609` · needs — · unblocks PC-P3 · check: PS1 T2-PC, an aged
  manifest-2 bundle survives the old `RecoveryStore` · Alone part · 0.5
- **PC-N3** · PC `crates/format/src/convert.rs:674-690`, Duplicate Layer, selection export · needs — · unblocks
  PC-P3 · check: PS1 T4–T6, no renumber on load, a fresh ID on duplicate, no private data in a subset · part · 2.5
- **PC-N4** · PC `crates/format/src/store.rs:1248-1420` · needs — · unblocks PC-P3 · check: PS1 T3, an old save
  garbage-collects a newer manifest's blob pages · Alone part · 1
- **EC-N3** · EC `crates/media/src/craft_source.rs:2056` · needs — · unblocks EC-P4 · check: the decoder fallback
  hands an earlier picture as the requested time; report the actual timestamp or refuse (D13e) · Alone yes · 1
- **FC-N7** · FC `crates/codecs/src/gop.rs:1097` · needs — · unblocks FC-P4 · check: the same as EC-N3 for the FC
  decode fallback (D07 §5) · Alone yes · 1.5
- **FC-N5** · FC `crates/project/src/track.rs:193`, `render/src/{lib,plan,audio}.rs` · needs X13 · unblocks FC-P4,
  FC-P6a · check: a native temporal effect on an animated speed ramp reads constant-speed time (L-008, D24) ·
  Alone yes · 4
- **FC-N6** · FC `crates/export/src/{encoders,pipeline}.rs` · needs X5 · unblocks FC-P8 · check: a same-index,
  same-size prepared YUV plane from an abandoned batch reaches `try_encode` (L-001, D21, D23) · part · 1.5
- **EC-N4** · EC `crates/engine/src/render_queue.rs`, `cmd/render_queue.rs` · needs — · unblocks EC-P5 · check: a
  pre-seeded wrong numbered frame of equal size is kept by the existence skip (R13) · Alone yes · 0.5
- **EC-N5** · EC `crates/engine/src/cmd/frame_export.rs:57-199` · needs — · unblocks EC-P5 · check: a one-input
  effect that reads another layer changes meaning under solo extraction to PSD or EXR (GR1-O1) · Alone yes · 2
- **PC-N5** · PC export preflight over the encoded document · needs — · unblocks PC-P7 · check: ORA and Render Video
  use a frozen look while Data Sets and Image Processor refresh filters first; PSD has no smart-filter form (R08,
  PC-G3) · Alone part · 1.5

### 1.2 Kit (plugins-craft-extensions) and shared library (craft-libs)

Kit crate names follow W8 (`crates/craft-plugin-<name>`). The pinned kit has only ext-core and ext-store, so
almost all of this is new code. Every kit patch lands with its EC consumer (RULES 23, 24).

- **K-01** wire and ABI: ids, `craft_abi` major.minor, the one import `craft.host_call`, call codec · needs OD1,
  OD4 · unblocks K-02, K-03 · check: an unknown phase or a bad length is rejected; an old guest gets no field it
  must understand (D13b §8) · 2
- **K-02** SDK: `Params`, typed ports with reads declared on the port (three bases; stage and edge on the port,
  FR1 2.2), pure node · needs K-01, LD1 · unblocks K-06, K-08, K-09 · check: a read with no declared port fails to
  compile · 3
- **K-03** package: pack, inspect and verify with no guest execution, static manifest, digest · needs K-01 ·
  unblocks K-04, K-05, K-18 · check: a package whose start function traps installs and runs nothing (PC-G2) · 2
- **K-04** local install, off by default, enable by exact digest (ext-store) · needs K-03 · unblocks K-07, FC-P0,
  PC-P6 · check: a concurrent reader keeps its lease during a reinstall · 2
- **K-05** engine: Wasmtime with the Pulley interpreter in process, epochs, limiter, trap isolation, compiled-code
  cache key · needs K-03 · unblocks K-06 · check: a guest loop traps within budget and the editor survives · 3
- **K-06** driver: capture, resolve, admit, run, check, publish; an error is never pixels; package digest and
  enable generation in every cache key; one recheck at publish (D04 r3 with FR1 2.1) · needs K-02, K-05 ·
  unblocks EC-P3, FC-P1g, PC-P4, K-10, K-11, K-13, K-14 · check: a warm hit after a revoke is refused · 4
- **K-07** permission gate: six families, consent sheet, revoke; negative cases from the old kit (`files.read`
  mapped to write, ignored params, `load_for_session` without consent, `file_ref` on any path) · needs K-04 ·
  unblocks EC-P3, FC-P0, PC-P6 · check: each of the four old defects is reproduced as a failing test · 3
- **K-08** generated inspector and declared handles, tier T0 (D15) · needs K-02, SL-2 · unblocks EC-P3, FC-P1g,
  PC-P7 · check: the same rows appear in EC and FC from one schema · 3
- **K-09** placement payload v1 (D19 cut by FR1 2.6, plus D22 `records`) · needs K-02, SL-1, LD2 · unblocks EC-P2w,
  FC-P7, PC-P3, K-15, K-19 · check: D19 H1 ordinal association; limit and limit-plus-one vectors · 3
- **K-10** output receipt `COUT` v1 and terminal lease (D21, D23) · needs K-06 · unblocks EC-P5, FC-P8, K-10j ·
  check: the D21 falsifier for each editor is rejected before submission · 2
- **K-10j** durable receipt journal and reconciliation · needs K-10, SL-1 · unblocks EC-P5, FC-P8 · check: restart
  between member moves never yields a false success (L-035) · 2
- **K-11** temporal reads and presentation index (D13a reduced) · needs K-06 · unblocks EC-P4, FC-P4, K-16 ·
  check: a valid-size substituted frame is rejected (L-005) · 3
- **K-12** signed runner and transport T1/T2 · needs X1, OD5 · unblocks EC-P6 custom tier · check: NC1–NC5 · 5
- **K-13** compute graph, shader validation, device budgets (D14, D13f) · needs K-06, OD10 · unblocks EC-P6, FC-P4 ·
  check: a five-frame UHD 3×3 plan is admitted only under the agreed `device.texels` reading · 5
- **K-14** session entries: change requests, View, Canvas, Job, sealed choices (D13c, D15) · needs K-06, K-08 ·
  unblocks EC-P7, PC-P9, K-15 · check: choose candidate two after teardown, then revoke, and nothing is edited · 5
- **K-15** derived record kind (D22) · needs K-09, K-14 · unblocks EC-P7 · check: D22 NF-1 to NF-5 · 3
- **K-16** saved-result observation trace (D20) · needs K-11, X6 · unblocks saved-result delivery in P5 and P7 ·
  check: the changed probe at frame 910 refuses reuse at frame 900 · 3
- **K-17** limits: `Degraded` preview state, span default of one admitted frame, code-free packs (GR1 L1–L3) ·
  needs K-06 · unblocks P1 exit, P8 · check: a 180 ms UHD kernel shows `Degraded`, never `Paused` · 1
- **K-18** `craft-ext` developer loop: dev, check, `pin --check`, differential route driver (FR1 2.4) · needs K-03
  · unblocks EC-P3, X7 with a guest · check: a pin drift fails `pin --check` · 2
- **K-19** compatibility suite: archived reader, canonical vectors, version windows · needs K-01, K-09 · unblocks
  EC-P8, PC-P8 · check: an archived package is refused at bind with its reason · 2
- **SL-1** craft-libs frame and slot codec, stable IDs, atomic write, blob pages (W8 10) · needs OD4 destination ·
  unblocks K-09, K-10j · check: an interrupted write keeps the prior file · 3
- **SL-2** craft-libs UI contract: behavior, panels, gesture origin, keyed mounts (W8 12) · needs SL-3 · unblocks
  K-08 · check: an injected event is rejected and a real keyboard action is accepted once · 2
- **SL-3** craft-libs pin convergence for EC, FC and PC; the kit UI crate builds against all three locks · needs
  I3 · unblocks SL-2 · check: three builds and no fork (UI-G16) · 1
- **SL-4** cross-app readers (craft-doc) and the conditional carrier bump rule (PS1 D12) · needs OD3 · unblocks
  EC-P2w, FC-P7 · check: a footage reader in another Craft app opens a plugin-free document · 1
- **SL-5** format and media registry entry (PC-G6, GR1 G2) · needs SL-1 · unblocks PC-P10, P9 · check: import,
  edit and re-export round-trip · 3
- **SL-6** `HostOp` ids and transactions (GR1 G3) · needs SL-1 · unblocks PC-P10, P8 · check: a script is denied a
  file write and the document is untouched · 3

### 1.3 EffectCraft (D06 §8, D15 §7)

- **EC-P1** typed demands, results and refusal (native) · `crates/render/src/{pipeline,eval,cache}.rs`,
  `crates/engine/src/{lib,session/render,output_guard}.rs` · needs — · unblocks EC-P3, X7 · check: two same-entry
  groups fail and succeed independently; `run_slot` stops returning its input on error · Alone yes · 3
- **EC-P2r** reader and history preserve unknown records (native half of D06 P2) ·
  `crates/project/src/{props,layer,item,limits}.rs`, `cmd/import_project`, `interchange/xml_project` · needs — ·
  unblocks EC-P2w · check: Save As XML, recover and undo keep an injected opaque record · Alone part · 2
- **EC-P2w** durable writer (glue half of D06 P2) · `engine/src/{cmd/file,settings/autosave,session/edit}.rs` ·
  needs EC-P2r, EC-N2, K-09, SL-4, X8 · unblocks EC-P7, EC-P8 · check: D19 H1 and prior-reader refusal · no · 3
- **EC-U1** session registry that can unload; `param_shown` predicates; `Curve` row ·
  `crates/effects/src/{plugin,catalog}.rs`, `crates/project/src/props.rs` · needs — · unblocks EC-P3 · check:
  disabling a plugin removes its rows without a restart, and re-enabling restores its values · part · 2
- **EC-P3** private preview binding · new `crates/host/src/craft_plugins.rs`, `cmd/effect.rs`, `pipeline.rs`,
  `ui-egui/src/{frames,panels/effect_controls/panel}.rs` · needs K-06, K-07, K-08, K-18, EC-P1, EC-N1, EC-U1 ·
  unblocks FC-P1g, EC-P4, EC-P5 · check: one package at two animated placements across consent and revoke · no · 3
- **EC-P4** temporal reads, stage fidelity and decode receipt · `render/src/{pipeline,fx_host,eval,frames}.rs`,
  `render/src/cache/dependencies.rs`, `media/src/{pool,craft_source}.rs`, `expr/src/{sample,host}.rs` · needs
  EC-P3, K-11, EC-N3 · unblocks EC-P6 · check: §3 stage grid and §4 wrong picture (A2-O1, A2-O2) · Alone part · 4
- **EC-P5** close and qualify sinks · `engine/src/{render_queue,output_guard}.rs`, `export/src/*`,
  `apps/effectcraft-web/src/frames.rs` · needs EC-P3, K-10, K-10j, EC-N4, EC-N5, X5 · unblocks EC-P6, EC-P8 ·
  check: a delayed revoke, a stale existing frame, a proxy attachment race · Alone no · 5
- **EC-P6** GPU and direct writer · `gpu/src/{walk,effects,context,lib,yuv}.rs`, `export/src/{pipeline,encode}.rs`
  · needs EC-P4, EC-P5, K-13, K-12 (custom tier only) · unblocks P7 exit · check: chroma patch swap after seal,
  device loss after submit · no · 5
- **EC-U2** declared guides, `Quad` and `Mesh`, `Tool::Plugin` · `effect_controls/viewer.rs`, `fx_editors.rs`,
  `state.rs` · needs EC-P3, K-14 · unblocks EC-P7 · check: a guest stalls 2 s mid-stroke and the cursor keeps
  moving · part · 2
- **EC-P7** panels, tracking, jobs, document proposals · `engine/src/{session/edit,cmd/scripts,cmd/autotrace}.rs`,
  `analysis/tracking`, `ui-egui/src/{dock_ui,panels/scriptui_view}.rs` · needs EC-P2w, K-14, K-15, EC-U2 · check:
  a panel solves keys into one undo step; three candidates reviewed after teardown · no · 5
- **EC-P8** cutover: remove the wasmi loader, `SLOTS`, ABI v1/v2 and helper transport (L1–L6) · needs EC-P5,
  EC-P2w, K-19, OD12 · unblocks P6 exit · check: cold start, legacy unavailable groups, an old project read-only ·
  no · 3

### 1.4 FilmCraft (D07 §9, D15 §7)

- **FC-P0** native discovery and status, safe unopened records · `crates/engine/src/settings/{schema,prefs}.rs`,
  `commands.rs`, `ui-egui/src/panels/effects.rs`, `project/src/{effect,track}.rs` · needs K-04, K-07, FC-N1 ·
  unblocks FC-P1g · check: a test package imports as off; unknown entries are described, not run · no · 1.5
- **FC-P1n** dry refusal: unknown placement ids refuse per occurrence, never filtered or approximated (native half
  of P1) · `render/src/{lib,vfx}.rs` · needs — · unblocks FC-P1g, X7 · check: a missing id shows a refusal on
  Program, not plain footage · Alone yes · 1.5
- **FC-U1** owned `ParamDef`, predicates, `Gradient` · `crates/project/src/effect.rs:31,58` · needs — · unblocks
  FC-P1g · check: hidden rows keep their values across save and reopen · Alone part · 1.5
- **FC-P1g** raster dispatch and leases (glue half of P1) · `render/src/{lib,mask,plan,vfx}.rs`,
  `gpu/src/lib.rs`, `ui-egui/src/{frames,app/textures}.rs` · needs K-06, K-08, FC-P0, FC-P1n, FC-U1, EC-P3 (soft) ·
  unblocks FC-P2 · check: a masked animated sentinel on footage, graphic and nest; CPU and GPU agree · no · 2
- **FC-P2** native sinks and tickets · `render/src/{lib,multicam,preview}.rs`, monitor, trim, scopes, timeline
  clips, `engine/src/{color,scopes,previews,proxies,export_tools}.rs`, `export/src/{pipeline,job,run,output}.rs` ·
  needs FC-P1g · unblocks FC-P3, FC-P4, FC-P5, FC-P8 · check: D07 §2 fixtures, early disk hits, GIF, CLI still ·
  part · 4
- **FC-P3** chronological endpoints and strict handles · `project/src/{track,vtransition}.rs`,
  `edit/src/{lib,transitions}.rs`, `render/src/{lib,plan,transitions}.rs` · needs FC-P2 · unblocks P7 · check:
  reverse an asymmetric translucent cut after trimming a handle · Alone part · 3
- **FC-P4** temporal index v1, then ramps · `media/src/{lib,animated}.rs`, `codecs/src/{mp4,gop,video}.rs`,
  `platform/src/videotoolbox.rs`, `render/src/{lib,plan,vfx,audio}.rs` · needs FC-P2, FC-N5, FC-N7, K-11, K-13 ·
  unblocks FC-P6a · check: a substituted sample is rejected in the true writer; the ramp integral passes · part · 5
- **FC-P5** generator and title binding · `project/src/{item,graphic}.rs`, `engine/src/graphic*`,
  `render/src/graphic_clip.rs` · needs FC-P2 · unblocks P8 · check: reopen a time-varying generator · no · 3
- **FC-P6a** offline audio · `render/src/{audio,audio_fx,mixer}.rs`, `export/src/{audio_out,mix_store}.rs` · needs
  FC-P4 · unblocks L-009 · check: a delayed impulse and its tail in WAV, Mix and after seek · no · 2.5
- **FC-P6b** live audio on desktop · `ui-egui/src/{audio,play_ahead,scrub,shuttle}.rs`, `apps/filmcraft/src/audio.rs`
  · needs FC-P6a, X1 · unblocks P9 · check: revoke a buffered signal on the real transport (L-012) · no · 2.5
- **FC-P7** preservation and guarded durable writes · `format/src/{lib,project_folder/*}.rs`,
  `engine/src/{autosave,folder_edit,project_import,interchange,aaf_omf}.rs`, `interchange/src/*` · needs K-09,
  FC-N2, FC-N3, FC-N4, SL-1, SL-4, X8 · unblocks P3 exit · check: D19 H2; an old reader resaves · no · 3
- **FC-U2** handles on the Program monitor; kit `CanvasTool` in `ToolHost::run` · `panels/monitor.rs:321` · needs
  K-14 · unblocks P8 · check: drag the tone centre: one undo step · no · 1.5
- **FC-P8** export admission and output custody · `export/src/{registry,format,job,run,output,pipeline}.rs`,
  `apps/filmcraft-cli/src/main.rs` · needs FC-P2, K-10, K-10j, FC-N6, X5 · unblocks P5 exit, K-19 · check: revoke
  at the final commit, retry, no dangling sidecar · no · 4

### 1.5 PhotoCraft (D08 §8, reordered by R08)

R08's changes are applied here: P1 and P2 land together; P6 lands before P5; P3's checks need P5 and a real
preflight; P8 needs the web decision.

- **PC-P0** move `trim_name` and `printable_name` into selection commands · needs — · unblocks PC-P8 · check:
  rejected labels, and only the selection dependency moved · Alone yes · 0.25
- **PC-P1** typed smart-filter outcome · `filters.rs:204-236`, `rendering.rs:242-258,695-701`,
  `canvas_geom.rs:393-408`, `mode_cmds.rs:215-240` · needs — · unblocks PC-P2, PC-P4 · check: with the plug-in
  removed, Image Size 50 % keeps the filtered look and names the filter (SF-1) · Alone yes · 1
- **PC-P2** honest stage cache, atomic with P1 · `rendering.rs:636-645`, key in `stack_cache.rs:40-70` · needs
  PC-P1 · unblocks PC-P5 · check: a failure then a success shows the result without Purge; a reinstall under the same
  id at unchanged geometry · Alone yes · 0.75
- **PC-P4** destructive adapter · new `engine-core/src/cmd/ext_cmds.rs`, `engine-core/src/ext/`, `targeting.rs` ·
  needs K-06, K-02, PC-P1 · unblocks PC-P6 · check: a non-Invert entry on sparse edges with a partial mask, cancel,
  and action replay · no · 3
- **PC-P6** lifecycle wiring: `admit` hook, local discovery, scratch sessions · `hooks.rs:62`, `install.rs:180`,
  `batch_run.rs:410` · needs K-04, K-07, PC-P4 · unblocks PC-P5 · check: Batch varies only the grant, then regrant
  and retry the refused inputs · no · 1.5
- **PC-P5** live adapter: grant check at entry, cache hit and publish · `filters.rs` · needs PC-P6, PC-P2, PC-N1 ·
  unblocks PC-P3, PC-P7 · check: revoke after guest completion but before publish, then a trusted warm hit · no · 1.5
- **PC-P3** record and rendition · `format/src/{manifest,convert}.rs`, `doc/src/lib.rs`, `rendering.rs` · needs
  K-09, PC-P5, PC-N2, PC-N3, PC-N4, SL-1 · unblocks PC-P7 · check: swap the cache with the source unchanged, change
  only a mask, resave with the old reader · no · 2
- **PC-P7** UI: generated menu entries, kit inspector, row state, export preflight, legacy notice · `filter_dialog.rs`,
  `smart_filter_dialog.rs`, `smart_ui.rs`, `plugin_ui.rs` · needs PC-P3, PC-P5, PC-N5, K-08 · unblocks PC-P8 ·
  check: the same refusal through command export, ORA and GIF · no · 2.5
- **PC-P8** remove `crates/plugins`, `plugin_cmds.rs`, `plugin_ui.rs` and the registry entries · needs PC-P7,
  PC-P0, K-19, OD7 · unblocks P6 exit · check: Replace Contents, mask editing and an installed legacy action on a
  pre-P8 `plugin.run` record · no · 1.5
- **PC-P9** held results: `jobs.rs` outcome, `Session.held`, `ext.adopt`, review panel · needs K-14, PC-P5 ·
  unblocks PC-P10 · check: no history before a valid adoption; a failed adoption, then one commit · no · 3
- **PC-P10** later kinds: generators, tools (PC-G5), formats (PC-G6), automation (PC-G7) · needs PC-P9, SL-5, SL-6
  · check: gesture to undo, and bytes to edit to bytes · no · 6

Count with Alone = yes or part: EC 9 (5 yes), FC 12 (4 yes), PC 8 (4 yes).

### 1.6 Edge list

`A → B` means B needs A. `A ⇢ B` is an ordering edge chosen by this plan, not a code dependency. `OD` is an owner
decision, `LD` is a lead decision, `X` is an experiment, `I` is an investigation (§7, §8).

```text
OD1, OD4 → K-01 → K-02, K-03, K-19
K-03 → K-04, K-05, K-18          K-04 → K-07, FC-P0, PC-P6        LD1 → K-02
K-02, K-05 → K-06                K-02, SL-2 → K-08                 I3 → SL-3 → SL-2
K-02, SL-1, LD2 → K-09           OD4 → SL-1 → K-10j, SL-5, SL-6    OD3 → SL-4
K-06 → K-10, K-11, K-13, K-14, K-17, EC-P3, FC-P1g, PC-P4
K-10, SL-1 → K-10j               K-09, K-14 → K-15                 K-11, X6 → K-16
X1, OD5 → K-12                   OD10 → K-13                       K-06, K-08 → K-14
EC-N1, EC-P1, EC-U1, K-07, K-08, K-18 → EC-P3
EC-P2r, EC-N2, K-09, SL-4, X8 → EC-P2w
EC-P3, K-11, EC-N3 → EC-P4       EC-P3, K-10, K-10j, EC-N4, EC-N5, X5 → EC-P5
EC-P4, EC-P5, K-13, K-12 → EC-P6 EC-P3, K-14 → EC-U2               EC-P2w, K-14, K-15, EC-U2 → EC-P7
EC-P5, EC-P2w, K-19, OD12 → EC-P8
FC-N1, K-04, K-07 → FC-P0        K-06, K-08, FC-P0, FC-P1n, FC-U1 → FC-P1g       EC-P3 ⇢ FC-P1g
FC-P1g → FC-P2 → FC-P3, FC-P5    X13 → FC-N5                       X5 → FC-N6
FC-P2, FC-N5, FC-N7, K-11, K-13 → FC-P4 → FC-P6a → FC-P6b ← X1
K-09, FC-N2, FC-N3, FC-N4, SL-1, SL-4, X8 → FC-P7               K-14 → FC-U2
FC-P2, K-10, K-10j, FC-N6, X5 → FC-P8
PC-P1 → PC-P2                    K-06, K-02, PC-P1 → PC-P4 → PC-P6 ← K-04, K-07
PC-P6, PC-P2, PC-N1 → PC-P5      K-09, PC-P5, PC-N2, PC-N3, PC-N4, SL-1 → PC-P3
PC-P3, PC-P5, PC-N5, K-08 → PC-P7
PC-P7, PC-P0, K-19, OD7 → PC-P8  K-14, PC-P5 → PC-P9               PC-P9, SL-5, SL-6 → PC-P10
X7 ⇢ EC-P3                       P2 exit ⇢ EC-P2w, FC-P7           P3 exit ⇢ PC-P3
```

### 1.7 Critical path

To the first supported subset in three editors (P6), counting patch sizes only: **OD1/OD4 → K-01 (2) → K-02 (3) →
K-06 (4) → EC-P3 (3) → FC-P1g (2) → FC-P2 (4) → FC-P8 (4) → K-19 (2) → EC-P8 (3)**, about 27 ew serial. K-03 → K-05
runs beside K-02 with equal length. The PhotoCraft chain (K-06 → PC-P4 → PC-P6 → PC-P5 → PC-P3 → PC-P7 → PC-P8)
takes about 12 ew after K-06, against 18 on the FC chain. That is about 6 ew of slack, but it waits on **OD7**, and
if that decision is late it becomes the critical path. FC-P2 sits on the path and carries the largest inventory
(387 paths, RH2 still running), so it is the patch most likely to grow.

Beyond P6, the longest chain is X13 → FC-N5 → FC-P4 → FC-P6a → FC-P6b. Start FC-N5 in P0 as a native fix, so the
ramp map is ready before the temporal phase.

Against W8: W8 ran 30 serial packages because it put carrier and trust work (packages 10, 12, 14, 16) before the
first private gate. This plan leaves durable carriers out of the first two phases, so SL-1 and K-09 can be built
in parallel and their writes held until P3. W8's pins (EC `c365cc90aa69`, FC `05825bc05f5a`) predate the current
snapshots, so its file rows need re-checking before reuse.

## 2. Phases

Every phase lists: outcome · editors · entry evidence · exit test (installed editor) · freeze rows · limits · flag
· rollback · size. "Dev profile" means a private switch that is off in normal use. Grants and placements made
under it stay in disposable storage until P3.

### P0 · Honest native and baselines (no guest code)

- **Artist.** A missing or failing plug-in, including a legacy one today, shows a named error. A PhotoCraft smart
  layer keeps its look through Image Size. A denied permission can no longer be exercised in any editor. Nothing new
  for authors.
- **Patches and entry.** EC, FC, PC. Patches: EC-N1, FC-N1, PC-N1, EC-P1, FC-P1n, PC-P0, PC-P1, PC-P2, EC-N2, FC-N2,
  FC-N3, FC-N4, PC-N2, PC-N4. Start FC-N5 and EC-N3/FC-N7 here; they may land later. **Entry:** OD9 (authorisation to
  build and run installed editors on the target Mac) and OD11 (upstream route). The route inventories from RH1, RH2
  and RH3 are delivered. I2 confirms that a test-only effect can reach every route.
- **Exit
  test.** **X7**: a test-only native fault-injection effect sits on one occurrence beside a native control. Switch it
  between healthy, failing and missing, and drive it through every route in each editor's inventory. EC has 18 route
  groups; FC has the RH2 inventory grouped by route; PC adds ORA, Render Video, Data Sets and Image Processor. Each
  route shows either the effect's pixels or a named refusal. When it fails, no route shows input pixels. PS1 T1–T3
  pass on the new builds against a synthetic future carrier. The gate negative cases fail as intended. X2 part a and
  X3 are recorded, with no pass or fail.
- **Freeze and limits.** Row 1: evidence domains, native controls and
  consumer identities. Closes L-025. Narrows L-003, L-022 and L-033 for native paths. Leaves every other row.
-
  **Flag, rollback, size.** The fault-injection effect is a test build feature and does not ship. The fixes are plain
  native behaviour. Rollback: no format changes. Going back one build loses only the fixes, and documents are
  byte-identical. Size: 14–18 ew (estimate), plus 2–3 ew of measurement.

### P1 · Private seam proof in EffectCraft
  (first guest code)

- **Artist (dev profile).** Install a local `.craftplugin`. It arrives off. Enable it by exact
  digest after consent, put one pure raster entry on a layer, animate its parameters in EC's native lanes, then scrub
  and preview. Disable or revoke removes the effect at once. A failing entry shows a badge and refuses on every route.
  Every export path refuses and names the placement. **Author:** write a pure node in Rust, build it, pack it, then
  `craft-ext dev` it into EC, preview it and read trap diagnostics.
- **Patches and entry.** EC, with the kit: K-01 to K-08, K-17, K-18, EC-U1, EC-P3. **Entry:** P0 passed in EC. OD1,
  OD4 and LD1 are decided. Both leads vote on D04 r3.
- **Exit test.** The same package works at two animated placements, through consent and revoke during scrubbing.
  X7 is rerun with the guest in place of the native effect, and a trap gives a refusal on every route. **X2 part
  b**: the identity node through the driver gives T_host and the plugin's share. **X1a**: the interpreter runs in
  the signed, hardened EC with its entitlements unchanged, and NC1 (compiled code in the editor) fails as
  predicted. **X4a**: physical footprint of UHD 32F in process, against 12 or 18 planes. A 180 ms kernel is
  `Degraded`, never `Paused`.
- **Freeze and limits.** Row 2, provisional: current input, one editor, nothing on disk. L-003, L-004 and L-022 close
  for EC preview only. L-007 is measured for the interpreter profile. L-026 is stated with a number. L-002 and L-032
  stay open (disposable).
- **Flag, rollback, size.** The whole kit sits behind the dev profile. EC's legacy wasmi loader stays until P6. That
  is a temporary exception to RULES 1, which is ended by EC-P8. Rollback: placements live only in a disposable dev
  session file keyed by document identity. Document files and autosaves never hold them, and the dev UI says so. Going
  back keeps every document and loses only dev placements. Size: 25–35 ew (estimate).

### P2 · FilmCraft replays the frozen package

- **Artist (dev).** The same package works on an FC clip, adjustment and nest. Program, Source, scopes and thumbnails
  show it or refuse. Export refuses and names the clip. The direct-byte route stays closed. **Author:** one source and
  one package run in two editors, and the conformance test passes in both.
- **Patches and entry.** FC: FC-P0, FC-U1, FC-P1g, FC-P2. EC is rechecked. **Entry:** P1 passed. FC-N1 has landed.
  RH2's inventory has been reviewed. The native part of X5 has run.
- **Exit test.** **X14**: the same digest gives matched outputs in EC and FC against native controls, on CPU and
  on GPU float. X7 runs over FC's routes. Row 3 tests: an archived reader, an incompatible package refused at bind
  with its reason, and a separately built kit consumer at the pinned revision.
- **Freeze and limits.** Row 3 (wire major, descriptor revision, registry floor, pin, typed ports). Row 2 across
  editors. Narrows L-011. Closes L-022 for FC. L-001 is held by refusal only.
- **Flag / rollback.** The same as P1. Size: 12–18 ew.

### P3 · First escape from disposable storage (EC, FC)

- **Artist.** Save, reopen, copy and paste between compositions or sequences, autosave, crash recovery and queued
  snapshots all keep placements. Reopening without the package shows "missing" and editing continues. An old build
  refuses to open a plugin-bearing project and never deletes its autosaves. **Author:** an explicit, undoable "Upgrade
  placement" to a new digest, driven by migration rows.
- **Patches and entry.** EC-P2r, EC-P2w, FC-P7, with K-09, K-19 (vectors), SL-1 and SL-4. **Entry:** X8 (T1–T3) passes
  on the new builds against the pinned old builds. EC-N2 and FC-N2 to FC-N4 shipped at least one build earlier. LD2 is
  decided. OD3 settles the data policy, conditional bump and concurrent mixed versions. OD4 names the destination. I1
  is answered.
- **Exit test.** D19 H1 in EC and H2 in FC. Prior-reader refusal per carrier: FC schema and folder layout, EC
  schema. An interrupted replace on both sides of the switch. Clipboard and queue recovery. T1–T3.
- **Freeze and limits.** Rows 4, 5 and 6. Remembered consent is stored from here. Closes L-002 and L-032 for EC and
  FC.
- **Flag, rollback, size.** Creating placements stays behind the dev profile until P6. Preserving them is never
  flagged. Rollback: in two steps. Build N ships the readers and refusals. Build N+1 writes. Going back one build keeps
  reading and preserving, and never rewrites a newer file. Going back further meets the prior-reader refusal. "Save
  native copy" in the new build drops or bakes placements explicitly, for anyone who must go back. Size: 15–22 ew.

### P4 · PhotoCraft image preview and smart filters

- **Artist.** Apply a kit filter destructively as one undo step, or as a smart filter. Save and reopen. A missing
  package keeps the saved look with a "missing · saved result" badge. Export from a saved result **stops** until X6
  qualifies it. This is a conflict between D08 P3, D20 and L-033; this plan follows D20. Legacy `plugin.run` records
  show a notice. **Author:** the same package declares layouts and channel semantics. On RGB/8, RGB/16, Lab/16 and
  CMYK/8 it runs or refuses with the layout as the reason.
- **Patches and entry.** PC: PC-N3, PC-P4, PC-P6, PC-P5, PC-P3, PC-P7 (PC-P8 waits for P6). **Entry:** P3 passed. OD2
  decided. Layout syntax (F1-O1) and the `Placed` stage (D08 objection 4) decided. D08 revised for R08.
- **Exit test.** The D08 P4 matrix against built-ins plus a feathered selection. Batch with a revoke mid-run. D19
  H3. PS1 T4–T6. R08's tests: a frozen ORA against a cold Data Sets export, and an old reader resaving.
- **Freeze and limits.** Row 9, in part: the stored rendition's shape and digest, not its eligibility. Closes L-033 by
  refusal and L-003 for PC. L-024 stays open (OD7).
- **Flag, rollback, size.** Dev profile. The web build keeps its legacy plug-ins until OD7. Rollback: two steps for
  manifest 2, as in P3. An older reader would drop `rendition` (there is no `deny_unknown_fields`), so the earlier
  build must refuse writable open. Size: 15–20 ew.

### P5 · Qualified delivery with receipts (EC, FC, PC)

- **Artist.** Export plugin results through qualified routes. EC: image sequences and CPU movies. FC: CPU and GPU
  float to H.264. PC: flat PNG, TIFF and JPEG, with layered formats refused or baked explicitly. Multi-file outputs
  publish completely or not at all. Resume never reuses stale frames. A revoke during export stops publication
  cleanly.
- **Patches and entry.** EC-N4, EC-N5, EC-P5, FC-N6, FC-P8, PC-N5, with K-10 and K-10j. **Entry:** **X5** decides, per
  route, between a lease and paired terminal digests (D23). The journal reader shipped one build earlier. Any
  saved-result delivery needs **X6**.
- **Exit test.** The D21 falsifiers in each editor (EC chroma patch, FC prepared
  YUV, PC stale full PNG). L-035 restart at each member move. A pre-seeded wrong numbered frame.
- **Freeze and
  limits.** Row 8, durable (schema and journal). Closes L-001 and L-035 per qualified route. Narrows L-031. L-016 is
  refused per format.
- **Rollback and size.** Reader first. An older build never reinterprets an unresolved journal;
  it blocks the affected destination. Size: 18–26 ew.

### P6 · First supported subset and cutover (desktop EC, FC,
  PC)

- **Artist.** Install from a local file is on by default. Consent, use, disable, upgrade and uninstall work in
  each editor. The legacy loaders are gone, and legacy records open with notices and their saved looks. **Author:** An
  outside author can create, diagnose, test, package and upgrade a portable unary raster effect from the published
  guide (D09), conformance kit and compatibility window. Custom kernels are an interpreted, labelled slower tier.
- **Patches and entry.** EC-P8, PC-P8, K-19, plus the D09 guide. **Entry:** P5 passed in all three. OD3 (wording,
  support windows), OD7 (web) and OD12 (release) decided. L-021 and L-023 accounted for. X1a numbers from installed
  editors. The GD1 unseen-plugin walk.
- **Exit test.** EC P8 checks (cold-start scan, disable, legacy unavailable groups, old project read-only). PC P8
  checks. The full install-to-uninstall loop in each editor. D05 coverage.
- **Freeze.** Row 7 for the interpreter and host-graph profile. Row 10.
- **Flag, rollback, size.** The shader tier stays behind a flag. There is no runner tier. Rollback: the build before
  cutover still has its legacy loaders and reads the same carrier, so kit placements survive. Legacy records are
  readable in either build (RULES 1 allows no migration). Size: 10–14 ew.

### P7 to P9 · after the first supported subset

- **P7 · Advanced media.** Temporal reads, decoded identity, ramps, transitions, offline audio, GPU and shader
  routes, and the runner tier for custom kernels. Patches: EC-N3, FC-N5, FC-N7, EC-P4, EC-P6, FC-P3, FC-P4,
  FC-P6a, K-11, K-12, K-13, K-16. Entry: the full X1, OD5, OD10, X13, D24 accepted. Exit: D13a fixtures, stage
  markers under stretch, one wrong-picture rejection per editor, the ramp integral, a five-frame UHD filter within
  budget or refused with its numbers. Freeze: row 2 (read clocks and stages), row 7 (runner profile). Limits:
  L-005 to L-009, L-014, L-026, L-030. Size 45–65 ew.
- **P8 · Editor extensions.** Panels, tools, jobs, derived records, held results, scripts. Patches: EC-U2, EC-P7,
  FC-U2, FC-P5, PC-P9, part of PC-P10, K-14, K-15, SL-6. Entry: P6, the RU1 walk, the R22 review. Exit: one undo
  step per gesture, adopt once, records survive reopen. Freeze: row 9. Limits: L-010, L-015, L-016, L-020, L-027,
  L-034. Size 35–50 ew.
- **P9 · Specialised.** Live audio, formats and codecs, model jobs, a fourth host. Patches: FC-P6b, SL-5, the rest
  of PC-P10, D13c jobs. Entry: OD8, X1. Exit: one test per gap. Limits: L-012, L-013, L-018, L-019, L-028, L-029.
  L-017 stays blocked by policy. Size open.

**Rollback for P7 to P9.** Each new placement capability carries a required-feature flag in its payload. An older
build shows "needs a newer editor", keeps the bytes and refuses edits. Adopted results (P8) are native objects
with an inert provenance mark, so an older reader loses only the badges.

## 3. Why the first increment is P0

Each candidate: chance it is false · cost if found late · cheapest early test.

- **Seam coverage and fail-closed on every route.** High: L-001, L-003, L-004, L-022 and L-033, and every review
  found a missed path · wrong pictures delivered silently, then the binding reworked in three editors · X7 with a
  native effect, no guest needed.
- **Signed macOS runtime.** Medium for compiled code, low for the interpreter · one tier withheld, because FR1
  decoupled it · X1a in P1.
- **Durable format.** Medium (PS1: revise) · stranded documents · a gate: storage stays disposable until P3.
- **Frame budget (T_host).** Unknown · performance claims withdrawn · X2 and X3 in P0.
- **Cross-editor portability.** Medium (L-011) · package rework · X14 in P2.

The seam assumption combines the highest probability of being false with the highest cost of late discovery. It
is also the only one whose test needs no guest code. So the smallest increment that proves it is native. P0 is not
the easiest feature: its exit test is the full route census, and the census is what every chapter so far has been
unable to close.

## 4. Three orderings compared

Time to first real evidence counts ew of work before an installed editor gives a result that can falsify a claim.

- **A · EC, then FC, then PC.** Evidence after 25–35 ew (W8's E8 gate was package 36 of 45). Frozen early: wire
  and ports shaped by EC, with FC and PC needs (pair endpoints, layouts, `Placed`) surfacing later. Wrong costs about
  10–20 ew of contract rework, and a seam bypass is found late. The owner sees a long wait, then one demo per editor.
- **B · One thin slice through all three.** Evidence after 40–55 ew. Frozen early: rows 3 and 4 in three editors at
  once, and OD7 is forced early. Wrong means reworking three adapters on the widest early freeze. The owner sees one
  late three-editor demo.
- **C · Native fixes first, no guest code.** Evidence after 3–6 ew (X7, T1–T3, the gate cases). Frozen early: only
  row 1. Wrong costs little, because the fixes help without plugins; runtime and portability evidence come later.
  The owner sees fixed bugs and baseline numbers early, then the A sequence.

**Recommendation: C as the first increment, then A with FC's replay (P2) before any durable write.** C gives the
earliest falsifiable evidence and freezes nothing. A then keeps RULES 1, 23 and 24 (EffectCraft first, kit and EC
in step). Pulling FC in as P2 catches EC bias in the contract before row 4 (written to disk) binds. Bound C by its
exit test and about 18 ew, so it does not turn into an open-ended native programme. B is rejected because it
freezes the most while giving evidence last.

## 5. Experiments before code

Each experiment: what it decides · what it needs · where it sits.

- **X1a** · signed EC runs Pulley in process; NC1 fails · decides whether early increments need a runner (FR1) ·
  target Mac arm64, signed hardened EC, owner authorisation · P1 exit.
- **X1** · signed four-arm D10/D13b runtime (N, A, B, C; NC1–NC6; V0–V4) · decides OD5 and whether planning leaves
  the process · target Mac, signed harness then editors and runner, signing audit, OD5 authorisation · before P7.
  Run D13b's cheaper two-day stand-in (V0–V4) first, so editor signing work is spent only if V2 or V3 passes.
- **X2** · H0: demand to presentation and to verified sink, 24/30/60 fps and export, n ≥ 400 × 3 batches; part a
  native, part b an identity node · decides T_host and every frame budget · installed release builds on the target
  Mac, a frame counter (FC has one at `export_renderer.rs:59`) · P0 (a), P1 (b).
- **X3** · A/A spread of the p95 ratio, 3 batches · decides whether 1.10× is resolvable, and the noise cap · the X2
  machine · P0, before any ratio gate.
- **X4** · physical footprint of both processes against 12P, 18P, 48P; 128 MiB first touch; XPC copy-on-write ·
  decides A3-O2 and the runner memory model · Mac, X1 builds for the runner arm · P1 (in process), P7 (runner).
- **X5** · lease fault injection: one chroma patch between two UHD pictures, the old prepared result injected after
  seal (D23), then the D21 falsifiers · decides lease or paired digests per route, and whether FC-N6 is native ·
  installed FC export, no guest for the native part · P0 (native), P5 entry.
- **X6** · D20 replay: five-frame capture around output 900, arms accept/accept/refuse, PC static analogue ·
  decides saved-result delivery without the guest (L-031) · a guest plus capture at three writer hooks · before P4.
- **X7** · route-differential fixture with a fault-injection effect · decides the riskiest assumption · a test
  build feature per editor (I2) · P0 exit; rerun in P1 and P2.
- **X8** · PS1 T1–T7 against pinned old builds · decides safe carrier writes · old and new builds side by side ·
  T1–T3 by P3 entry, T4–T7 by P4.
- **X13** · ramp integral (non-midpoint ramp, reverse boundary, hold) against an independent integral · decides
  FC-N5 (L-008) · FC native, no guest · from P0, done by P7.
- **X14** · same digest in EC and FC against native controls · decides L-011 and row 3 · P1 and P2 builds · P2 exit.
- **`device.texels`** · decides whether D13f fits · an owner ruling (OD10), not an experiment · before K-13.

## 6. Upgrade and compatibility

- **Wire and ABI.** The guest exports `craft_abi` major.minor, and the manifest names a profile `craft-wasm-N`. The
  host keeps encoders for every minor of each supported major and refuses other majors at bind, with the reason
  shown. Within a major, fields are additive and optional only: the guest ignores unknown host fields, and the
  host treats an unknown guest field as a protocol fault. Editor and runner must match an exact build id. Compiled
  code is cached under the Wasmtime version and CPU features (D13b §8). Binds at P2 (row 3).
- **API.** "API 4" is the line, pending OD1. Kinds are `kind@N` with required and optional extensions. Only the
  registered contracts are live (FR1 2.8 recommends about ten); other names are reserved and fail binding.
- **Package pin.** A placement pins the exact package digest. A missing digest shows "missing", and nothing is
  ever substituted. A bug-fix rebuild is a new digest, so an upgrade is an explicit, undoable command fed by the
  package's migration rows (P3). Every app pins one kit revision by exact `rev`, checked by `craft-ext pin
  --check`. A release needs all three editors on the same kit revision. Kit changes are invisible to the apps
  until pushed and re-pinned, because this workspace has no cargo `[patch]` (OD9).
- **Document format steps.** Proposed carriers are FC schema 23 and folder layout 3, EC schema 3 and PC manifest 2.
  Numbers are reserved with the format owners only after the prior-reader tests pass (D19 §7). **Recommend a
  conditional bump**: the carrier version rises only when a document holds a placement. Plugin-free documents
  then stay readable by old builds and by the other Craft apps (PS1 D12). This needs OD3.
- **First escape from disposable storage (P3).** It covers autosave, checkpoints, recovery that survives a restart,
  queued snapshots, clipboard and collections. Before it: D19 §7's freeze list, PS1's seven missing items (write
  roots, the conditional bump, ref scope, allocators, the inline cap, duplicate owners, the mixed-version lock),
  and D22 §6.2 (`records` replaces `placement_data`). Nothing escapes in P0–P2.
- **The autosave finding.** Old shipped EC and FC builds delete or overwrite newer autosaves by file name without
  decoding them (PS1 D1). Old FC deletes newer recovery directories (D2). Old FC and PC saves overwrite a newer
  file and garbage-collect its blobs (D3). Old builds cannot be changed. So **the new build must write where old
  matchers never look** (EC-N2, FC-N2, FC-N3, PC-N2), and must lock or refuse on concurrent mixed versions (FC-N4,
  PC-N4). These land in P0, at least one build before the first carrier write. This blocks every durable write.
- **Older readers.** Our previous build: readers ship before writers, so going back one build always reads.
  Shipped upstream builds: refuse by schema and never see our autosave or recovery roots. Other Craft apps: the
  conditional bump plus SL-4.
- **No phase strands documents.** P1–P2 write no placements into documents. P3 and P4 ship readers first and offer
  "Save native copy". P5 ships the journal reader first. P6 keeps legacy records readable with saved looks. P7 on
  use required-feature flags. A rolled-back editor never rewrites a newer file (D19 §7).

## 7. Team shape

Each stream: the files it owns (nobody else edits them) · phases · review.

- **S1 · kit and EC binding.** Kit crates except UI; EC `crates/host/src/craft_plugins.rs` and one line in
  `host/src/lib.rs` · P1–P6 · an ABI and security reviewer, plus a second writer who traces one consumer.
- **S2 · EC native.** EC `render`, `engine/src/{lib,session,output_guard}`, `media`, and `export` until S7 takes
  it · P0–P7 · a stale-result trace (RH1 style).
- **S3 · FC native.** FC `render/src/{lib,plan,vfx}.rs`, `project`, `codecs`, with one writer at a time on `lib.rs`
  and `plan.rs` (W8 F2/F3) · P0–P7 · RH2 style, plus an independent ramp integral.
- **S4 · PC native and adapter.** PC `engine-core` (`smart_cmds`, `jobs`, `ext`) and `dialogs` · P0, P4 · RH3 style.
- **S5 · persistence.** Autosave, recovery and format files in all three editors; craft-libs SL-1 and SL-4; kit
  K-09 and K-19 · P0, P3, P4 · an adversarial old-reader review (PS1 style).
- **S6 · measurement.** Instrumentation counters and the harness, read-only elsewhere · P0, P1, P7 · the
  performance packet (PQ1 style).
- **S7 · delivery.** FC `export/src/*` (including FC-N6), EC `export/src/*` after S2's P4, PC `io` writers; kit
  K-10 and K-10j · P0 (X5), P5 · a substitution reviewer (D23 style).
- **S8 · UI.** craft-libs SL-2 and SL-3, kit K-08, and the D15 rows in all three editors · P1–P4, P8 · a
  keyboard-only and rapid-edit walk (RU1).

**Shared files.** EC `pipeline.rs` is S2's; S1 adds only its file and one registration line after EC-P1. FC
`encoders.rs` is S7's from the start. PC-P3 splits: format files to S5 (leading), `rendering.rs` to S4. At most four
streams write at once in P0–P2, within RULES 19 and 22 (three Mac builds, `-j 3`).

**Merge order.** craft-libs → kit → EC → FC → PC, each after the previous one has landed and been re-pinned. Apps
bump craft-libs only after its PR merges, one revision per app (I3). A kit patch lands with its EC consumer (RULES
23). Native fixes stay on our forks' project branches; upstream routing is the owner's (OD11).

## 8. Owner decisions that block a phase

Each decision: options · recommendation · blocks · cost of deferring. Queue numbers refer to QUEUE "Owner
decisions to prepare".

- **OD1 · API 4 replaces API 3 milestone steps 1, 3, 4, 5 (queue 1).** Yes / API 3 first · yes for the private
  proof, keep the retirement tests · blocks P1 · kit wire work cannot start (P0 can).
- **OD2 · PhotoCraft's place (queue 2).** Design now and qualify separately / later · design now, qualify in P4 ·
  blocks P4 · PC slips, with slack until OD7.
- **OD3 · Wording, file size, UI input, data compatibility, support windows (queue 3), plus conditional bump and
  mixed versions.** Per item · conditional bump; mixed-version editing unsupported, with a lock and a tested
  refusal · blocks P3 (data), P6 (wording, windows) · P3 cannot freeze rows 4–6.
- **OD4 · ADR 0003, targeted CI, writable craft-libs destination, format reservation (queue 4).** Per item · name
  the craft-libs fork and codec destination now · blocks P1 (pushes), P3 (SL-1) · the critical path waits.
- **OD5 · macOS runtime placement (queue 5).** Runner / per-editor entitlement / interpreter · interpreter for
  P1–P6 (FR1), then runner or entitlement on X1 · blocks the P7 custom tier only · custom kernels stay interpreted.
- **OD6 · No network (queue 6).** Keep / later exception · keep · nothing before P9 · none.
- **OD7 · PC's web build runs plug-ins today (queue 7).** Browser guest tier / reduced web offer / none on the web ·
  decide before P4 exit: a web interpreter tier if WB1 shows parity, else a stated loss · blocks PC-P8 and P6 ·
  cutover blocked and the PC chain turns critical.
- **OD8 · Generative fill licences, pack and pool caps (queue 8).** Per licence · defer · P9 · none before P9.
- **OD9 · Standing authorisation** to push project branches of the registered forks, run installed editors on the
  target Mac and make signed measurement builds. Yes / per phase · yes for P0–P2 · P0 exit onward · no installed
  evidence at all.
- **OD10 · `device.texels` counts taps or shared preloads (PQ1).** Taps, as limits.md says; qualify D13f by
  measurement · blocks P7 (K-13) · no GPU temporal profiles.
- **OD11 · Upstream route for Alone = yes fixes.** Keep in forks / owner forwards · owner forwards P0 fixes ·
  blocks nothing · divergence at every merge from main.
- **OD12 · Release and the supported-subset promise.** Ship / hold · hold until P5 passes in all three · blocks P6
  · none before P5.

**Lead decisions (not the owner's):** LD1, FR1's life-cycle and read cuts (FR1 2.1, 2.2), before K-02. LD2, the
placement record cut and keys in native lanes (FR1 2.6, with D22 §6.2), before K-09 and P3.

## 9. Risks ranked by cost of late discovery

Each risk: early test · phase.

1. An unlisted route delivers input or stale pixels as if correct · X7, D21 falsifiers · P0, P5.
2. Old builds destroy new work (autosave, recovery, overwrite) · PS1 T1–T3 against pinned old builds · P0.
3. The placement record over-commits an irreversible format · LD2, I1, D19 H1–H3 · before P3.
4. No frame budget left at 60 fps (native glow took 78% of a UHD frame on W09's machine) · X2, X3 · P0.
5. A saved result cannot be proven without its guest, so export stops · X6, RD20 first · before P4.
6. Encoder prepared-plane substitution is already a native defect · native part of X5 · P0.
7. The package does not port between editors (layout, stage, semantics) · X14 · P2.
8. PC's web build loses plug-ins, a RULES 2 regression · WB1, OD7 · before P4 exit.
9. The interpreter is too slow even for previews, or compiled code needs a broad entitlement · X1a, V0–V4 · P1.
10. craft-libs pins diverge across editors (FC and the launcher already differ) · I3, SL-3 · P0.
11. The design is too large (FR1: "no"; most reviews say revise) · LD1, LD2 before code · P0–P1.
12. Fork divergence from native fixes kept out of upstream · OD11 · P0.

## 10. Investigations requested

- **I1.** Can each editor's native parameter lanes hold every P1 parameter type (EC `crates/project/src/props.rs`,
  FC `crates/project/src/effect.rs` `ParamDef`, PC filter dialog `Param`)? This decides LD2 (FR1 §7 left it
  open).
- **I2.** For X7, list per editor one route set merged from RH1, RH2 and RH3. Confirm that a test-only native
  fault-injection effect at the seam can reach every route, and name each route it cannot reach.
- **I3.** Which craft-libs revisions do EC, FC and PC lock? Can one shared revision carrying SL-1 and SL-2 be
  adopted by all three without unrelated bumps?

## 11. Conflicts found while joining

- D08 P3 exports PNG from a saved result with the package gone; D20 and L-031 refuse unless observations were
  recorded. Followed D20: export stops until X6 passes.
- D13b puts the runner in Foundation and First preview (R1–R3); FR1 2.7 says not to gate early increments on it.
  Followed FR1, keeping PQ1 §5.3: planning is guest code, so its runner cost is measured, not assumed away.
- W8 lands durable carriers (packages 10, 14, 16) before the first private gate; D19 §7 needs them only before the
  first escape. Built early here, nothing written until P3. BRIEF has no delivery step before the supported subset;
  P5 adds one, because a supported effect must export.
