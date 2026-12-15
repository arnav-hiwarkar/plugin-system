# R13f · Recheck of runtime and permissions, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R13f (Sol Medium), file written 08:40 UTC. Recheck of [D13b
> revision 3](D13b-runtime-permissions-r3.md): hold the vote; block dispatch and revocation; three required changes.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R13f · confirmed HEAD pins: plugins-effectcraft `212e73e0a0af`,
plugins-filmcraft `9a5b06ca4b9f`, plugins-photocraft `f488dbacd4bb`,
plugins-craft-extensions `7c9c70be34e1`, plugins-craft-libs `51a9d4eea55d`.
Sol Medium independent review; source reading and arithmetic only.

Dates, revisions, pins, source lines, fixture IDs and format names are references. Quantities are counts or
arithmetic. Scope decisions below concern original equivalents and the exact crosswalk cases cited.

## Dispatch and enforcement

All three pinned registries (count) expose `pub run: Run` with `fn(&mut Session, &Value) -> Result<Value>`.
I checked the type and field in each editor.

| Editor | Handler type and field | Result of changing the signature and hiding the field |
|---|---|---|
| EffectCraft (EC) | plugins-effectcraft/crates/engine/src/cmd.rs:101 and plugins-effectcraft/crates/engine/src/cmd.rs:117 | Old function pointers fail to compile. Public discovery must return metadata or an opaque descriptor. |
| FilmCraft (FC) | plugins-filmcraft/crates/engine/src/commands.rs:21 and plugins-filmcraft/crates/engine/src/commands.rs:35 | Same. Spec factories duplicate the old alias, for example plugins-filmcraft/crates/engine/src/graphics.rs:22 and plugins-filmcraft/crates/engine/src/export_tools.rs:1471. Move those factories with the boundary. |
| PhotoCraft (PC) | plugins-photocraft/crates/engine-core/src/registry.rs:12 and plugins-photocraft/crates/engine-core/src/registry.rs:26 | Same across app crates. Supply a typed constructor for extension tables and constrain hook registration too. |

A correctly typed registration with an unresolved descriptor or undeclared child kind should fail registration
under the proposal. The chapter needs a named point before first use that validates and freezes the full table,
including duplicate IDs and descriptor/handler matching. PC installs table factories and builds the ID map
lazily, retaining first match. Changing a function pointer alone leaves that behavior.
See plugins-photocraft/crates/engine-core/src/registry.rs:176 and
plugins-photocraft/crates/engine-core/src/registry.rs:196 and
plugins-photocraft/crates/engine-core/src/registry.rs:207.

**Migration matrix (14 groups, count).** Compile outcomes assume the stated API or field removal actually lands.
“Still runs” identifies code that the new command type alone leaves callable. Closing it takes the extra
boundary indicated in the last column. No compile or registration tests ran.

| Group and pinned source | Fate of unchanged ungated body/call | What still needs enforcement |
|---|---|---|
| EC nested setter, plugins-effectcraft/crates/engine/src/cmd/nav_more.rs:96 | Compile failure at old callback call. | Child authority must cover resolved comp, layers and field under parent origin. Descriptor validation catches an undeclared child kind, not an excessive resolved target. |
| EC project and History, plugins-effectcraft/crates/engine/src/lib.rs:107 and plugins-effectcraft/crates/engine/src/lib.rs:108 | Compile failure for external field use after sealing. Same-core assignments still compile if fields are private at crate root. | Put state in a private owning module and seal equivalent writers, including undo/restore and the closure at plugins-effectcraft/crates/engine/src/session/edit.rs:12. |
| EC control and synthetic input, plugins-effectcraft/crates/ui-egui/src/app/frame.rs:94 and plugins-effectcraft/crates/ui-egui/src/app/frame.rs:100, plugins-effectcraft/crates/ui-egui/src/app/input.rs:92, plugins-effectcraft/crates/engine/src/lib.rs:305 | Compile failure for removed swaps. Requests still reach UI/input handlers if those keep ambient native entry points. | Carry origin and footage scope through deferred UI actions, including synthetic input, into the sink. Native person authority comes from validated ingress. |
| EC render worker, plugins-effectcraft/crates/engine/src/render_queue.rs:785 | Compile failure at an actual proof-taking worker port. Native `run_work` still runs if only the spawn path changes. Its synchronous caller is at plugins-effectcraft/crates/engine/src/render_queue.rs:781. | Require the frozen cut and proof for both paths and remote delivery. Check each real read and final set publication. |
| EC empty slot, plugins-effectcraft/crates/effects/src/plugin.rs:706 and plugins-effectcraft/crates/effects/src/plugin.rs:707 | Still runs under the command signature. The `Buf` return currently permits the input to serve as success. | Change the slot and upstream render result to propagate Unavailable. Compiler catches old call/return types after that change. Verified emissions must reject false success. |
| FC nested graphics and markers, plugins-filmcraft/crates/engine/src/graphics.rs:842 and plugins-filmcraft/crates/engine/src/graphics.rs:867, plugins-filmcraft/crates/engine/src/marker_color_commands.rs:92 | Compile failure for the old graphics and colored marker calls. | Resolve each child under initiating origin and stage one full diff (count). |
| FC stabilizer adoption, plugins-filmcraft/crates/engine/src/stabilizer.rs:559 and plugins-filmcraft/crates/engine/src/stabilizer.rs:572 | Still runs in core if either native merge or direct swap remains. | Only a guarded adoption port may change project or amend native history. Worker completion and command admission convey no adoption authority. |
| FC dynamic trim and History, plugins-filmcraft/crates/engine/src/trim.rs:607 and plugins-filmcraft/crates/engine/src/trim.rs:613 and plugins-filmcraft/crates/engine/src/trim.rs:650 and plugins-filmcraft/crates/engine/src/trim.rs:673 | Still runs if replay, commit and restore retain same-core state access. | Accept, cancel and replay through the owner with a private draft, including implicit settle at plugins-filmcraft/crates/engine/src/lib.rs:1205. Keep native restore distinct from a plugin edit. |
| FC media refresh, plugins-filmcraft/crates/engine/src/media_watch.rs:423 | Still runs through the timer and watcher, outside registration. | Bind native maintenance to scan incarnation and affected assets. Gate the actual media, stamp and generation swaps. A plugin-triggered read carries its original principal. |
| FC replacement and Save As, plugins-filmcraft/crates/engine/src/commands.rs:1831 and plugins-filmcraft/crates/engine/src/commands.rs:5812 and plugins-filmcraft/crates/engine/src/commands.rs:5904 and plugins-filmcraft/crates/engine/src/commands.rs:5945, plugins-filmcraft/crates/engine/src/project_tools.rs:732 | Old registered functions fail to compile; internal assignments still run behind a typed wrapper with raw state access. | Seal project and History at plugins-filmcraft/crates/engine/src/lib.rs:625 and plugins-filmcraft/crates/engine/src/lib.rs:628 in the owning module. Retire the old incarnation on replacement. The metadata swap and writer require their own guarded outcome. |
| PC nested fill, plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:69 and plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:78 and plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:96 and plugins-photocraft/crates/engine-paint/src/cmd/fill_key_cmds.rs:112 | Compile failure in text style, shape fill, pixel fill and history fill. | Validate the resolved layer or Quick Mask and history source in child admission. |
| PC preset replay, plugins-photocraft/crates/engine-core/src/presets.rs:631 | Compile failure for the raw call. Today the optional gate and enabled check skip full admission. | Route bounded steps through the checks at plugins-photocraft/crates/engine-core/src/session/execute.rs:98, including hooks at plugins-photocraft/crates/engine-core/src/session/execute.rs:118. Parse preset data as data. |
| PC optional authorize, plugins-photocraft/crates/engine-core/src/lib.rs:309 and plugins-photocraft/crates/engine-core/src/jobs.rs:74 | Compile failure for removed fields/helpers. Render still runs if another adapter reintroduces permissive fallback or reads a materialized surface directly. | Require typed ingress and render/cache ports for all execution modes. Seal the surface and buffer routes at plugins-photocraft/crates/compose/src/content.rs:82 and plugins-photocraft/crates/compose/src/content.rs:169. |
| PC committed job, plugins-photocraft/crates/engine-core/src/jobs.rs:257 and plugins-photocraft/crates/engine-core/src/jobs.rs:2369 and plugins-photocraft/crates/engine-core/src/jobs.rs:2400 and plugins-photocraft/crates/engine-core/src/jobs.rs:2435 | Still runs if the old `Apply` callback at plugins-photocraft/crates/engine-core/src/jobs.rs:586 survives. A command proof does not gate it. Compile failure requires replacing Apply with a scoped draft or receipt-only interface. | Stage recording, selection, journal and state changes. Initial guard then revoke then a live hook can leave side effects before the final swap refuses. |

### Dispatch outside the registry

I searched editor engine, UI, render/compose and job paths with these terms and excluded test-only results
from the hits. This is a source sample of production routes. Origin, target resolution, native independence,
producer enumeration, emission truth, OS confinement and synchronization inside trusted modules remain
implementation obligations. Keeping raw objects available for callbacks makes the boundary conventional.

| Editor | Search terms and representative hits |
|---|---|
| EC | `\.run\)\(`, `session\.(project\|history)`, `without_gate`, `command_gate`, `execute_for_script`, `poll_jobs`, `run_work`, `renderer`. UI-only invoke has its own gate at plugins-effectcraft/crates/ui-egui/src/menus/invoke.rs:234. Dialog restore/merge replaces project and History directly at plugins-effectcraft/crates/ui-egui/src/panels/layer_styles_dialog.rs:304 and plugins-effectcraft/crates/ui-egui/src/panels/preview_merge.rs:54. Frame polls native jobs at plugins-effectcraft/crates/ui-egui/src/app/frame.rs:319. Raw render and renderer are public at plugins-effectcraft/crates/engine/src/session/render.rs:9 and plugins-effectcraft/crates/engine/src/session/render.rs:15. Watch Folder and revert still enter the registry but intentionally shed the ambient gate at plugins-effectcraft/crates/ui-egui/src/app/frame.rs:804 and plugins-effectcraft/crates/ui-egui/src/app/frame.rs:918. Script batch enters through plugins-effectcraft/crates/engine/src/cmd/file_more.rs:591. |
| FC | `poll_persistence`, `poll_media_scan`, `start_media_scan`, `trim\.tick`, `trim::commit`, `session\.edit_group`, `session\.(undo\|redo)`, `spawn_export`, `run_script`, `\.run\)\(`. Timer/focus starts and applies scans directly at plugins-filmcraft/crates/ui-egui/src/app/frame.rs:22 and plugins-filmcraft/crates/ui-egui/src/app/frame.rs:44. Frame persistence calls stabilizer and pumps export without execute at plugins-filmcraft/crates/ui-egui/src/app.rs:366 and plugins-filmcraft/crates/engine/src/lib.rs:983. Queue calls spawn directly at plugins-filmcraft/crates/engine/src/export_tools.rs:875. History panel calls undo/redo directly at plugins-filmcraft/crates/ui-egui/src/panels/misc.rs:103. Mixer wraps commands in a raw edit group at plugins-filmcraft/crates/ui-egui/src/panels/mixer.rs:114. UI trim tick itself uses execute at plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:22. Admission at `execute` cannot authorize any separate completion polled there. |
| PC | `\.run\)\(`, `doc_mut\(`, `active_mut\(`, `poll_jobs`, `apply_job`, `authorize\s*=`, `automation_gate`, `stroke`, `presets`. Data-set preview swaps the actual DocState and restores it directly at plugins-photocraft/crates/ui-egui/src/panels/apply_data_set_ui.rs:216 and plugins-photocraft/crates/ui-egui/src/panels/apply_data_set_ui.rs:238, via public plugins-photocraft/crates/engine-core/src/doc_state.rs:322. Job UI polls directly at plugins-photocraft/crates/ui-egui/src/jobs_ui.rs:598. Control swaps the gate at plugins-photocraft/crates/ui-egui/src/control.rs:126. Recorded automation calls execute, with inherited policy chosen separately, at plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:78 and plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938. |

PC `Install.hooks` remains an independent registration path in the pin. Before/after-command,
flush and pixel hooks receive the whole mutable Session. Public active-document access is another path.
The revision must name the replacement signatures or put these hooks wholly inside the trusted owner.
See plugins-photocraft/crates/engine-core/src/registry.rs:47,
plugins-photocraft/crates/engine-core/src/hooks.rs:25, plugins-photocraft/crates/engine-core/src/hooks.rs:41,
and plugins-photocraft/crates/engine-core/src/session/documents.rs:55.
D47 specifies no generic callback, raw extractor or external sink trait. Revision 3 should adopt those
restrictions explicitly, including blocking unmigrated affected paths. Keep the corrected kit store anchor
plugins-craft-extensions/crates/ext-store/src/store.rs:200 and verify that recovery stays Off.

## Scoped Edit (18 rows, six per editor, counts)

The prompt examples describe standing Edit except where “Review” explicitly means one shown diff (count).
Use D44 named witnesses for owner groups, gaps and relations. A read, file pick or peer choice is separate.

| Crosswalk row and case | Smallest Edit scope for the stated walk | Consent sentence |
|---|---|---|
| XAE.tsv:182 AE081 Expressionist | Selection, expression field only | “Replace expression text on the properties you select when you choose Apply.” |
| XAE.tsv:159 AE058 EaseCopy | Selection, key tangents/easing at captured keys | “Paste easing into the keys you select and preserve their values and expressions.” |
| XAE.tsv:113 AE012 Composite Brush | Placement owner, attached matte and gesture extent | “Paint the matte attached to the layer you pick during your stroke.” |
| XAE.tsv:178 AE077 Motion Tools Pro | Selection for this expression action; broader actions use Review | “Apply this expression action only to the properties you select.” |
| XAE.tsv:186 AE085 Motion Bro | Placement owner, named comp gap and exact endpoint pair | “Insert the selected preset at the chosen overlap and bind it to the displayed layer pair.” |
| XAE.tsv:198 AE097 Templater | Document within the job copy, named replacement fields and kinds | “For this template job, replace only the listed text and media fields in each generated copy.” |
| XPR.tsv:119 PR018 PluralEyes | Placement owner, explicitly captured clip group in one sequence (count) | “Adjust sync offsets and drift only for the displayed clip group and keep the camera cuts fixed.” |
| XPR.tsv:114 PR013 Motion Tracker | Placement owner, named mask and keys on the clip | “Write tracking keys to the chosen mask on this clip over the range you approve.” |
| XPR.tsv:60 PR021 Motion Bro | Placement owner, combined cut, endpoint pair and handle bounds | “Add the preset at this cut and trim only the displayed endpoint pair within their available handles.” |
| XPR.tsv:112 PR011 BeatEdit | Placement owner, chosen sequence marker lane and range | “Add beat markers within the chosen range of this sequence’s marker lane.” |
| XPR.tsv:111 PR010 Marker Converter | Placement owner, exact original marker and destination clip markers, Review if needed | “Review moving this timeline note to the displayed clip spans and removing the original marker.” |
| XPR.tsv:102 PR001 Excalibur | Selection or named owners per typed action, Review for mixed scope | “Review every supported change in this shortcut before applying the displayed changes together.” |
| XPS.tsv:17 PC022 Retouch4me Dodge & Burn | Placement owner, named gap and attached curve masks | “Add editable dodge and burn curves with masks beside the chosen layer.” |
| XPS.tsv:123 PC023 Frequency Separation | Placement owner, chosen layer and named insertion gap | “Add editable frequency layers beside the layer you choose using the document’s precision.” |
| XPS.tsv:132 PC033 AKVIS OilPaint | Placement owner, chosen stroke field with gesture extent | “Record brush-direction hints in the chosen layer’s stroke field where you paint.” |
| XPS.tsv:148 PC053 TK9 | Placement owner, named channel destination plus bounded reviewed finishing verbs | “Create the listed mask channels in this document and show the finishing changes for your review.” |
| XPS.tsv:104 PC003 Nik Collection | Placement owner, exact smart filter and control-point fields | “Add or adjust control points on the smart filter you choose.” |
| XPS.tsv:167 PC077 Exr-IO | Placement owner, selected parent gap, imported channels and layers | “Import the selected file’s named channels and layers into the group and position you choose.” |

Motion Bro in FC is the clean counterexample to the selection/document choice. Capturing a selected clip
does not cover the other endpoint, cut or insertion. A document grant covers unrelated tracks and cuts.
Give a named cut an explicit witness for the two endpoints (count), trims and output overlap. Refuse if
the scope model only accepts an owner without those bounded relations. D44 named scope supports explicit
parent gaps and shared-use checks. Excalibur's arbitrary dispatch stays unavailable even on review.

**Family boundary.** The persistent preset folder can sit under Files. Spell out the host pick as the authority
for a picture port, within the declared role, and map a cross-placement record to Document Read for the exact
record. D46 separate activation/reader approvals are presently inherited ambiguously. R46 found duplicate
prompts, ambiguous repeated-instance paths and a stale interpolation tap. Require explicit cross-scope
binding, scope-relative same-definition binding, defined duplicate/track-membership rules and a current check
for every consumed record support, even while Computing. Enable plus installation cannot settle these.
Resolve binds to actual shaped font/profile inputs and carry their identities through export. A persisted
font/LUT pick or a native donor snapshot needs a current source handle at capture. It must not re-open a
second live document implicitly.

## Colleague’s document

First distinguish viewing the affected pixels from opening the editable project. In all editors the affected
picture is unavailable at the placeholder step. The first blocked requested delivery differs by format.

| Editor | Walk and earliest blocked operation | Approval and revised output |
|---|---|---|
| EC | Open structure → see independent pixels and hatched affected region/full viewer → named Plugins entry → save exact editable pin with dependent previews omitted → affected export refuses. | Installed Off/denied reaches Enable/Review. Absent needs the exact package file. Disable/remove natively, inspect changed composition and start a new export. Restoring the exact authority enables a fresh wet export. |
| FC | Open sequence → monitor/spans mark blocked video and affected live audio status → exact Plugins entry → save pins without dependent previews or proxy reuse → affected export/mixdown refuses. | Same installed/absent split. Native disable/removal or transition replacement creates the changed preview and fresh export. Aligned dry or silence only lets supported live playback continue. |
| PC | Open stack → canvas placeholder, native independent and already adopted pixels remain → exact Plugins entry → editable native save with pin and omitted composites → dependent PSD/PSB Save As is the first blocked save; flat/layer delivery also refuses. | Save Native Copy is an editable handoff. A composite-only reader stalls on that saved copy. Disable/remove the smart filter with undo and start fresh export, or approve exact pin to generate eligible composites. |

The link reaches the right entry. A missing exact local file or an unapproved required peer can leave the user
at that entry unable to restore the view. Give the blocked port an action that opens its trusted picker; an
Enable button alone cannot grant it. The bypass does ship a picture without the occurrence after a native edit.
The chapter labels the unavailable occurrence and describes the edit, but gives no persistent bypass mark
or concrete output copy. Implement D47 O with “Export without {effect}” and visibly mark the disabled
occurrence (or replacement cut), followed by a fresh export. Keep the bypass out of the document-open prompt.

PC manifest v2 is a format identifier. The pinned reader uses v1 and an empty migration table.
See plugins-photocraft/crates/format/src/migrate.rs:8 and plugins-photocraft/crates/format/src/lib.rs:66.
PC actually resolves craft-libs rev `a7dccb62a088`, not the supplied craft-libs HEAD, via
plugins-photocraft/Cargo.toml:67. I checked that revision's
plugins-craft-libs/crates/pcraft-format/src/lib.rs:52 in the local object store. It specifies v1 too.
The current writer generates preview content at plugins-photocraft/crates/io/src/lib.rs:1442 and assembles it
at plugins-photocraft/crates/io/src/lib.rs:1453. Specify older-editor refusal, migration and missing-composite
behavior in the editor and downstream readers, including PSD smart-layer and merged-image paths, before promising
the colleague an editable round trip. Use a named refusal when a requested format cannot preserve the edit.

## Revocation (six races, count)

| Race | Result under revision 3 | Comparison and missing boundary |
|---|---|---|
| During render | Revoke before actual transfer rejects the old generation and fences pending work. An already submitted device frame stands. | D40 and D47 agree. Validate at claim and use, even after lookup or enqueue. Require checked emission; stale or pass-through pixels never become a successful frame. |
| During a stroke | Before owner swap, clear private stroke preview, hit regions and draft. No History or selection update. If release won the guard, keep the authored stroke. | D44 owner ordering agrees, D47 covers presentation and A, D40 covers derived backing. Any preview held across a redraw needs current display authority. |
| Finished job before adoption | Worker `COMMITTED` confers no edit rights. Deny stale adoption; a previously won file may receive host-only receipt bookkeeping. | D40's adoption case and D47 A agree. Guard and stage all PC hooks and FC history effects so denial leaves state unchanged. The pinned raw PC Apply and FC swap still need replacement. |
| During a long sequence export | Stop dependent work before next hand-off, discard the staged set if final commit has not won. Preserve a fully published set. | Agrees with D47 only if the entire requested file/sidecar set is the commit unit, including image sequences. Per-file commits would leave a partial set. Specify supported atomic targets and refuse unsupported destinations before rendering. |
| Proxy on disk | The file remains. Attachment, reads, preview and final use refuse after revoke. A native adoption that won earlier retains its authored output. | D40 requires exact bytes and ancestry, D47 agrees. Define explicit adoption as D47 A; ordinary queue import/replace cannot detach ancestry (plugins-effectcraft/crates/engine/src/render_queue.rs:952). |
| Other window still shows a frame | New transfers fail. Existing pixels on screen can persist without another transfer. The inherited projection rule gives no window invalidation/ack protocol. | D47 V explicitly clears on revoked/missing authority. D40 forbids a fresh checked display use. Require generation invalidation for every registered window, held texture, and suspended window's first repaint. Already submitted device contents cannot be recalled. |

D47 M specifies live silence while revision 3 also permits latency-aligned native dry. Align the policy
wording: allow dry only with an independently qualified native path, label the substitution and forbid its
use for offline wet bounce. Establish the actual commit site and revocation ordering per sink. A short check
made before a writer or device call is insufficient if revocation can interleave before irreversible use.

## Limits and runners

Arithmetic inputs: MiB = 1,048,576 B, GiB = 1,024 MiB, four channels (count), 4 B/channel float or
2 B/channel unsigned. One packed input plus a distinct equal-sized output gives twice the single-plane amount.
These are lower bounds before decoder, models, extra pixels, runtime and device storage.

| Case | Packed single plane arithmetic | Distinct input + output arithmetic and consequence |
|---|---|---|
| UHD 4K float | 3,840 × 2,160 × 16 = 132,710,400 B = 126.5625 MiB, 0.98877 × default 128 MiB | 253.125 MiB, already beyond interactive default; 2.875 MiB Job guest headroom; a single full reply is 1.97754 × 64 MiB. |
| UHD 8K float | 7,680 × 4,320 × 16 = 530,841,600 B = 506.25 MiB | 1,012.5 MiB; above interactive ceiling by 244.5 MiB and leaves 11.5 MiB at Job ceiling. A single full reply needs the raised 512 MiB span. |
| 45 MP still, float | 45,000,000 × 16 = 720,000,000 B = 686.646 MiB | 1,373.291 MiB; exceeds both guest ceilings. Single packed output also exceeds 512 MiB. At uint16 it is 343.323 MiB per plane or 686.646 MiB for the pair. |
| 10,000 px square, uint16 | 10,000 × 10,000 × 8 = 800,000,000 B = 762.939 MiB | 1,525.879 MiB; exceeds both guest ceilings, and one plane exceeds 512 MiB. Converting to float alone takes 1,525.879 MiB per plane. |

| Policy | Checked arithmetic and derivation status |
|---|---|
| Interactive | 128/768 MiB memory = 2/12 × 64 MiB, 64/512 MiB output = 1/8 × 64 MiB, and 1 MiB envelope = 2^20 B. These are restatements of selected caps. D14 exception is a profile, not sizing evidence. 100/250 ms = 0.1/0.25 s; default inherited as r2 fixture. The 1 ms epoch and 500 ms escalation are candidate settings. No measured latency, overrun or stop derivation. |
| Job/writer | 256 MiB/1 GiB = 4/16 × 64 MiB. 60/600 s = 60/600 full 1 s slices before overhead; actual wall budget includes overhead. 64/512 MiB per reply and 4/16 GiB staged sets = 64/256 × 64 MiB. No workload, stage-capacity, host writer or sustained service derivation. |
| Live audio | 16/64 MiB = 256/1,024 Wasm pages of 64 KiB. 128 frames at 48,000 frames/s gives 2.667 ms. A 2 ms cutoff leaves 0.667 ms before next claim with one lead period (count). Stereo f32 gives 128 × 2 × 4 = 1,024 B each way; three ring blocks per direction (count) give 6,144 B sample storage. 20 ms = 7.5 periods. 32/64-frame periods are 0.667/1.333 ms; a 1 ms epoch spans 1.5 shorter periods. Rate, quantum, lead/ring size, cutoff, retirement, memory and one-miss fence (count) have no measured derivation; sample bytes and period follow from the chosen format. |
| Instance and backing | 256 KiB stack = 4 × 64 KiB; one memory, at most four tables, four raster workers and quarantine after two abnormal exits (counts) are selected policies, with no measured bounds for table elements or pool reservations. For UHD plane P and input count n, active worker count W, three copies per plane (count), one retiring worker and one sink (counts), the total is `((W+1)×3×(n+1)+1)P`. At W = 1/4 and n = 1/5 (counts), recomputed totals are 13P/37P and 31P/91P = 1,645.3125/4,682.8125 MiB and 3,923.4375/11,517.1875 MiB. The schedule is illustrative. |

Defaults concretely reject an untiled packed UHD float reply, including EC Flicker Free (XAE.tsv:137)
or Supercomp (XAE.tsv:111) under that workload. FC Neat Video's five-input case (count, XPR.tsv:142)
needs `(5+1)×126.5625 = 759.375 MiB` guest planes if held together, before scratch. A full-depth packed
large-still reply fails for PC Topaz Gigapixel (XPS.tsv:103), Frequency Separation (XPS.tsv:123) or Exr-IO
(XPS.tsv:167) on the matching workloads. Native or exact tiled variants need separate qualification. Clear's
live case (XPR.tsv:178) fails if the reserved model/graph exceeds 16 MiB or misses 2 ms (arithmetic settings);
the crosswalk gives neither model footprint nor worst-case time. Offline cannot satisfy its live case.
No whole-plugin default pass/fail list is justified without exact dimensions, model cost, support, tiling
equivalence and timing for each route. Tiling a reply can meet the span cap; it does not validate the
algorithm's result, bound total slices or resolve a model's fixed memory.

The manifest can request a qualified larger reservation. A trusted user accepts it or chooses less. Host,
platform and pool caps can lower the ceiling. Raster 768 MiB / 250 ms / 512 MiB, Job 1 GiB / 600 s with
1 s slices / 512 MiB per reply and 16 GiB staged, live 64 MiB with fixed cutoff/quantum/reply (arithmetic
settings) are the stated maxima. No user override for unqualified routes. State independent caps for host
backing, retired processes and table entries, and measure each offered profile's cold/warm route and misses.

**Runner comparison.** For 200 placements and four simultaneously active raster workers (counts), use
M = 128 MiB guest reservation + 0.25 MiB stack (arithmetic lower bound), H = private process base.
All resident would reserve `200×M = 25,650 MiB = 25.049 GiB`, plus `200H` (arithmetic).
Lazy cold placements cost no runner memory until use. Four active isolated runners cost `513 MiB + 4H`,
plus idle and retiring charges. One shared runner with four active instances costs `513 MiB + H`; serialized
shared costs `128.25 MiB + H` before retirement (arithmetic). Separate audio reserves more. The first use per
placement/class pays queueing, launch, sandbox handshake, verified code mapping/instantiation and initial
state. Shared pays launch once per resident install (count), with its own instance costs and possible queue
serialization. No measured startup bound. Clarify cold startup inside admission-to-publication time,
maximum retained idle runners, and whether a reset can reuse a runner. A trap discards an instance. A hang
kills a placement/class (or request) in the isolated scheme, and can stop every served placement and document
in one shared process (count). Shared host/pool or device loss remains a common failure. Isolated audio
capacity reduces cross-kill and contention; it still needs a signed-host claim test.

## Author model (five sentences, count)

The earlier model needs edits for gated peer binding, remembered Files authority, scoped review, asynchronous
adoption and local runner failure.

Your enabled plugin receives its parameters, state and the inputs the host has bound to its slot.
It can ask to read document fields, propose a reviewed change, make a scoped edit, read media, use approved
files or use the clipboard, with the targets and purpose named.
The host asks for the relevant choices in trusted UI, and a document carries bindings while the local user
supplies and can revoke authority.
The host checks current access at use and again at hand-off or commit, returns Denied or Conflict as
appropriate and applies an accepted edit atomically.
WebAssembly runs within qualified time and memory limits without network, device or native-code access,
and a failure discards pending work in the affected placement or explicit request.

## Verdicts

| Section | Disposition and exact change |
|---|---|
| Dispatch | **Block.** Specify a private state-and-sink owner, constrained registration/hooks and signatures for each raw route above. Demonstrate bypass compile errors, descriptor rejection and refusal at live sinks. |
| Families and scopes | **Revise.** Bind picture peers with the trusted picker, map records to scoped Document Read, and define nested reuse, support receipts and multi-owner witness behavior. Accept persistent Files and withholding live cross-document access as written. |
| Colleague walk | **Revise.** Add peer remedy, visible without-effect action/indicator, and explicit PC format transition and old-reader behavior. |
| Revoke | **Block.** Specify atomic file-set commits or early refusal, guard/stage completion side effects and clear all held views. Retain the rule separating worker completion from adoption. |
| Limits and isolation | **Revise.** Mark numbers as policy candidates, publish per-route qualification and define a capacity/startup/retirement envelope including idle runners. |
| Author model | **Revise.** Use the wording above and settle the authority mapping before exposing it to authors. |
| Fixtures/dispositions | **Revise.** Add direct UI swaps, hooks, timer/deferred paths, both EC queue modes, cross-window revoke, group publication, exact-peer rebind and older-reader fixtures. Credit the disposition rows and fixture groups as proposed checks only. |

**Required before both leads vote on this chapter’s six families (count)**

- Close the exposed mutation and result boundary with private owners and scoped callbacks. Name every direct
  route's port and compile/start-up/runtime falsifier, with unmigrated dependent routes closed.
- Settle the peer/record family mapping and scope witnesses. Complete the approval and export walk with the
  named peer remedy, a marked without-effect edit and PC's versioned save/read contract.
- Specify the sink and transaction linearization rules, including export sets, job side effects and held
  views, and require the measured route envelope before promoting any runtime default.

**Vote readiness.** Hold. The family names can remain the working set. The effective authority for peer
inputs, the raw host boundary and terminal delivery remain unresolved. Source and arithmetic establish
design findings only. Compilation, registration rejection, live behavior and runtime costs remain untested.
