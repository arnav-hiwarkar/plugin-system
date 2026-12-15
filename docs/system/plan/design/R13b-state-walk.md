# R13b · State-model walk of D13b

> **Integrator note (Fable, 15 December 2026).** Task RC1 (Opus 5.5 High, Archbox), written 07:20 UTC. State walk of
> [D13b](D13b-runtime-permissions.md): 8 citation mismatches of 43; all three gate defects in today's editors hold,
> with many routes that bypass the gate. Checked on receipt: no private paths, line lengths, links. D13b revision 2 is
> queued. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · Task RC1 · Pins: plugins-home 946c1c9, plugins-effectcraft 212e73e0a0af,
plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb, plugins-craft-extensions 7c9c70be34e1
(legacy 68bd8c3e27f5) · independent review, not a lead position; source reading only.

## 1. Citation audit

43 checks, 8 mismatches. The chapter has 25 literal file:line citation occurrences including repeats.
I checked all 25 and resolved 18 of its section/decision/measurement citations to file:line.
Each grouped row counts its references. §12 URLs are outside this audit. E, F and P expand to
plugins-effectcraft, plugins-filmcraft and plugins-photocraft.

| D13b locations | Checks | Pinned target and result |
|---|---:|---|
| Intro, §10 R6 | 2 | plugins-filmcraft/crates/engine/src/lib.rs:1098. Both match. |
| Intro, §4.3 edit, §10 R8 | 3 | plugins-effectcraft/crates/engine/src/session/dispatch.rs:85. All match. |
| Intro, §4.3 none, §10 R7 | 3 | plugins-photocraft/crates/engine-core/src/jobs.rs:74–79. All match. |
| §0 packaging | 2 | E and F `packaging/macos/entitlements.plist:3`. Both match. F microphone is at :10. |
| §0, §4.3 files | 2 | Legacy `crates/plugin-adapter/src/access.rs:36`. Both match. |
| §0 access and developer path | 2 | Legacy `access.rs:102` and `crates/plugin-host/src/lifecycle.rs:844`. Match. |
| §0, §4.4 File | 2 | Legacy `crates/plugin-host/src/files.rs:7`. Both match. The read itself is at :8. |
| §4.3 none, EC and FC | 2 | E `crates/effects/src/plugin.rs:665`, F `crates/render/src/lib.rs:598`. Match. |
| §4.3 none, PC | 1 | P `crates/engine-core/src/cmd/plugin_cmds.rs:164`. Matches stored-filter entry. |
| §4.3 edit, EC and FC | 3 | E `session/dispatch.rs:10–14`, F `crates/engine/src/lib.rs:1098,1493`. Match. |
| §4.3 edit, PC | 1 | **M1** P `crates/engine-core/src/session/execute.rs:118` is `Session::admit` (starts :98). |
| §4.3 clipboard | 2 | E `crates/ui-egui/src/app/clipboard.rs:7`, F `crates/ui-egui/src/framework.rs:77`. Match. |

F's clipboard citation is a service field, E's is image write only. P also has a concrete OS bridge at
plugins-photocraft/crates/ui-egui/src/app/clipboard.rs:115 and :190, neither direction is a plugin port today.
The P entitlement file independently confirms the third case at plugins-photocraft/packaging/macos/entitlements.plist:3.
Legacy `lifecycle.rs:388` copies manifest permissions as grants. The clean kit has 40 files and only ext-core/ext-store.

| D13b locations | Checks | Section references resolved at 946c1c9 |
|---|---:|---|
| §0 Gate, check and publish | 2 | `permissions.md:546` and `D04-contract.md:30–31`. Both match. |
| §1.1 instance isolation, worker pool | 2 | `decisions.md:136` D117, `limits.md:102`. Match isolation and pool rules. |
| §1.2 install, peer check, reset | 3 | `00-spine.md:139`, `native.md:707`, `00-spine.md:202`. Match cited principles. |
| §1.2 compile cache | 1 | **M2** D116 `decisions.md:135`, `engine.md:617`. Trusted compiler writes, full key. |
| §1.2 first-call cost | 1 | `W09-runtime.md:53`. Both medians match. Cost inference is unqualified. |
| §1.3 exit and charges | 2 | `native.md:722,352`. Observe exact exit and finish disposal before releasing. |
| §1.3 failure state | 1 | **M3** `D04-contract.md:53`. Missing generation and consumer route in placement key. |
| §1.3 revoke | 1 | **M4** `permissions.md:1281`. Admission closes first, durable decision before confirmation. |
| §2.1 snapshot | 1 | `native.md:505`. Match output snapshot. Same line requires private input custody. |
| §2.2 24% | 1 | **M5** `W09-runtime.md:65`. Isolated staged tile on Linux, mislabeled on frame row. |
| §5 upgrade and removal | 2 | **M6** `permissions.md:1469` requires a subset and preserves prior states. |
|                |   | **M7** `D04-contract.md:103`. Live output stops; adopted native pixels are distinct. |
| §7 placement rule | 1 | **M8** `D04-contract.md:156`. Refers to D10's gate and guest planning, differing from §7. |

The clean kit can enable on install by id/version. See plugins-craft-extensions/crates/ext-store/src/store.rs:197.
Native §4/§7 concern the native helper. A Wasm runner needs separate stop, resource-limit and storage proof.
D67/D69 reserve the first three broker families. The other four change the offer in 00-spine.md:347–350.

## 2. Dispatch and authority at the pins

### FilmCraft

At plugins-filmcraft/crates/engine/src/lib.rs:1098–1157, `let spec = commands::find(id)...` finds the command,
`self.enabled_for(spec, &params)` checks enablement, then `(spec.run)(self, &params)` runs it. No permission
gate or admit hook. Top-level dispatch also polls pending results *before* enablement. Put a plugin adapter's
typed validation before any stateful prelude, with a separate scoped commit guard at the native edit transaction.

| Entry/route | Effect of a gate solely at Session::execute |
|---|---|
| Desktop launch, menu and direct panel commands, keyboard commands, web imports | Engine commands reach it. |
| Local CLI; MCP headless; MCP/CLI bridge; control `engine.execute` and `ui.menu.invoke` | Engine branches reach it. |
| UI-only choices, picker, clipboard, panels, synthetic input, direct History | Bypass on native branch. |
| MCP `command_batch`, nested commands, external scripts via CLI/control | Each explicit engine step reaches it. |
| Script panel (editorial script), cue, practice sessions | Command branches reach it; direct monitor work bypasses. |
| Public edit APIs, direct registry handlers, History undo/redo, state replacement | Direct calls bypass. |
| Monitor CPU/GPU, preview hit, clip/source/multicam, scopes, CLI still, MCP preview | Direct pixel path bypasses. |
| Queue, export and project-manager worker, stepped web job, background completion/adoption | Bypass after setup. |

UI/control trace: plugins-filmcraft/crates/ui-egui/src/menus.rs:394,816,1423 and
plugins-filmcraft/crates/ui-egui/src/control.rs:655–716. Keyboard dispatch uses
plugins-filmcraft/crates/engine/src/keyboard.rs:134,797. Direct History uses
plugins-filmcraft/crates/ui-egui/src/panels/misc.rs:103–106. Local CLI and the bridge select at
plugins-filmcraft/apps/filmcraft-cli/src/main.rs:225–228. The bridge sends control requests, including its long-job
start/poll split (plugins-filmcraft/crates/automation/src/bridge.rs:74–86). Headless, batch and preview start at
plugins-filmcraft/crates/automation/src/server.rs:270,380,420. Script cues and a separate practice session are at
plugins-filmcraft/crates/engine/src/script_commands.rs:1017 and
plugins-filmcraft/crates/ui-egui/src/panels/script/practice.rs:288–320. No separate guest or general script engine
found at the pin. The Settings row is inert (plugins-filmcraft/crates/engine/src/settings/schema.rs:578–583).

Bypass sinks: plugins-filmcraft/crates/engine/src/lib.rs:904,983,1318,1493,1542,1756,
plugins-filmcraft/crates/ui-egui/src/frames.rs:1620, plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82,
plugins-filmcraft/crates/render/src/lib.rs:878, plugins-filmcraft/apps/filmcraft-cli/src/main.rs:757,
plugins-filmcraft/crates/engine/src/keyboard.rs:624, plugins-filmcraft/crates/engine/src/export_tools.rs:545,
plugins-filmcraft/crates/export/src/pipeline.rs:288, plugins-filmcraft/crates/engine/src/project_manager.rs:336.
A gate in `item_layer_ex` alone would also miss cache hits, independent GPU plans and the final encoder handoff.
Direct nested handlers also bypass it (F `crates/engine/src/graphics.rs:842,867`, `marker_color_commands.rs:92`).

### PhotoCraft

plugins-photocraft/crates/engine-core/src/jobs.rs:74–79 says `Some(gate) => gate(id, params)` and
`None => Ok(())`. All five direct calls are below. Synchronous edits and worker job paths can install the optional
thread-local (plugins-photocraft/crates/engine-core/src/session/execute.rs:340 and
plugins-photocraft/crates/engine-core/src/jobs.rs:897,921,963,1002,1994).

- plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:898 checks a stored profile query.
- plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/rendering.rs:244 checks one re-rendered filter, including
  Equalize, :590 checks visible filters before stage-cache lookup.
- plugins-photocraft/crates/engine-core/src/cmd/smart_cmds/source.rs:21 authorizes linked-source refresh.
- plugins-photocraft/crates/engine-core/src/filters.rs:216 checks generic filter replay, including `plugin.run` at :234.
  A normal stack miss can reach :590, :244 and :216 for the same filter. The checks have different coverage.

A gate at :74 would see those re-render branches. It would skip destructive `plugin.run` raster/channel Apply
and direct handler calls (plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118–153).
It would skip consumers of materialized smart surfaces, composition caches and retained textures that never re-render
the filter. Cite plugins-photocraft/crates/doc/src/lib.rs:882 and plugins-photocraft/crates/compose/src/content.rs:286.
Canvas/sample, Copy Merged and Stamp, history thumbs, native save preview, CLI/MCP render and export/batch writers can
take those paths. See plugins-photocraft/crates/engine-core/src/cmd/edit_cmds.rs:335,
plugins-photocraft/crates/engine-paint/src/cmd/stamp_cmds.rs:47, plugins-photocraft/crates/io/src/lib.rs:1301,1378,
plugins-photocraft/crates/automation/src/headless.rs:436,552 and plugins-photocraft/crates/ui-egui/src/app/thumbs.rs:33.

UI menu/filter dialog, shortcut, control/RPC, headless CLI/MCP, recorded actions/scripts, batch and droplet call
`execute` or `start` on command paths, reaching shared `dispatch_with_commit` and optional `self.authorize`,
not automatically :74. See plugins-photocraft/crates/engine-core/src/session/execute.rs:14,
plugins-photocraft/crates/engine-core/src/jobs.rs:1235,1927,1976–1999,
plugins-photocraft/crates/ui-egui/src/dialogs/filter_dialog.rs:1700,
plugins-photocraft/crates/ui-egui/src/input/shortcut_dispatch.rs:1109,
plugins-photocraft/crates/ui-egui/src/control/dispatch.rs:166,
plugins-photocraft/crates/automation/src/headless.rs:615–635,
plugins-photocraft/crates/engine-core/src/cmd/actions_cmds.rs:938,
plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:375–381,1378,1735 and
plugins-photocraft/apps/photocraft-cli/src/batch.rs:217. P `crates/engine-core/src/presets.rs:631` calls a handler
with its own optional check. Filter UI scratch preview executes at P `crates/ui-egui/src/dialogs/filter_dialog.rs:2106`.
Direct edits, native I/O, link/watch and job adoption may bypass :74. Guard edit and adoption at
plugins-photocraft/crates/engine-core/src/session/execute.rs:334 and
plugins-photocraft/crates/engine-core/src/jobs.rs:1674.

### EffectCraft

plugins-effectcraft/crates/engine/src/session/dispatch.rs:85–96 says `pub fn without_gate<R>...`,
`let gate = self.command_gate.take();`, then `let r = f(self);`. It also takes the footage wrapper and restores
both only if still unset. All direct calls: trusted folder poll and project revert in
plugins-effectcraft/crates/ui-egui/src/app/frame.rs:804,918 and two tests at
plugins-effectcraft/crates/engine/tests/it/command_gate.rs:48,62. Native keyboard input has a distinct manual removal
at plugins-effectcraft/crates/ui-egui/src/app/input.rs:92–99. The `command_gate` field is public
(plugins-effectcraft/crates/engine/src/lib.rs:305). Protecting only `without_gate` cannot enforce a scoped command.

UI engine commands, CLI, web API and MCP/control reach `execute` or `execute_checked`. JS and ScriptUI reach
`execute_for_script` for engine calls. `engine.batch` calls `execute_checked` for each step. The existing ambient
gate is taken before recursive execution, it is absent inside the outer command, including nested batch steps.
Resolve all effects of an expansion or check each step under its inherited principal before applying any.
See plugins-effectcraft/crates/engine/src/session/dispatch.rs:10–14,56–79,
plugins-effectcraft/crates/ui-egui/src/menus/frontend.rs:59, plugins-effectcraft/crates/ui-egui/src/control.rs:140,
plugins-effectcraft/apps/effectcraft-cli/src/main.rs:674, plugins-effectcraft/apps/effectcraft-web/src/api.rs:113,
plugins-effectcraft/crates/script/src/runtime.rs:190 and plugins-effectcraft/crates/engine/src/cmd/batch.rs:66–86.

A check only in `without_gate` is absent everywhere else. A check only in `execute` misses UI-only commands
(`check_gate` at plugins-effectcraft/crates/ui-egui/src/menus/invoke.rs:234), direct edits
(plugins-effectcraft/crates/engine/src/session/edit.rs:12), ScriptUI callbacks before engine calls, and direct
pixel/sink work: CPU/GPU viewer and cache read, expression sample, thumbnail, control/CLI frame render, export
queue including GPU/PSD/EXR/proxy, remote frame reply and async results. Start at
plugins-effectcraft/crates/ui-egui/src/frames.rs:2152,2282,2331, plugins-effectcraft/crates/expr/src/sample.rs:65,
plugins-effectcraft/crates/engine/src/session/render.rs:9,87, plugins-effectcraft/crates/ui-egui/src/control.rs:855,
plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1399, plugins-effectcraft/crates/engine/src/render_queue.rs:854,
plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50 and
plugins-effectcraft/crates/engine/src/background/remote.rs:456.
Host plug-in loading/preview and `run_slot` need typed boundaries of their own. See
plugins-effectcraft/crates/engine/src/system/library.rs:858,1032 and
plugins-effectcraft/crates/effects/src/plugin.rs:706.

## 3. Product state model and ownership

Use independent axes. Absent, present, replaced and removed describe installation/digest. Unapproved, approved,
enabled, suspended and disabled describe an entry. Running means enabled with an admitted call on a runner generation.
Missing describes a placement pin with unavailable bytes. Different entries can be running or Off at the same time.

For each exact operation/resource ceiling, grant states are Never, Asked, Once, Remembered, Denied, Revoked and Stale.
Asked overlays the previous decision. A consumed Once is a retired proof, with next use asking afresh. `none` issues
no grant. Standing is inert while Off/suspended. Once cannot survive restart. Denied, revoked and stale cannot admit.
Use separate rows for partial scope. Every proof binds exact document incarnation, resource and audience.
Any state/event combination absent below refuses or preserves current state and publishes nothing. Install,
bind and open cannot create authority from project data. The combined activation transaction may record approval
and turn on together. If exposed as two actions, Approved only is still off.

### Enforcement landing points

Each transition names a proposed kit enforcer and its app seams. `U` means undefined in whole or part, `D` competing
rules. `C` is one coordinator per editor/profile with shared store exclusion across processes. `S` is its runner
supervisor. This API 4 coordinator is absent at the pins.

| Site | EffectCraft | FilmCraft | PhotoCraft |
|---|---|---|---|
| M, management and restart | Plugins UI over library seam E `crates/engine/src/system/library.rs:858` | |
| | | Add host boundary at F `crates/engine/src/settings/schema.rs:578` (settings stub) | |
| | | | Replace ID-only mutation at P `crates/plugins/src/registry.rs:22,44` with host C |
| O, open/load identity | E `crates/engine/src/cmd/file.rs:42` | F `crates/engine/src/commands.rs:2123` | |
| | | | P `crates/engine-core/src/jobs.rs:1421` |
| B, capture/resolve and S events | E `crates/effects/src/plugin.rs:706` before execution | |
| | | F `crates/render/src/lib.rs:598` and GPU `crates/render/src/plan.rs:527` feed one driver | |
| | | | P `crates/engine-core/src/cmd/smart_cmds/rendering.rs:587`, plus destructive :118 in plugin_cmds |
| T, typed draft and handoff | E `crates/engine/src/session/edit.rs:12` | F `crates/engine/src/lib.rs:1322` | |
| | | | P `crates/engine-core/src/session/execute.rs:334` |
| Q, final writer handoff | E `crates/engine/src/render_queue.rs:854` worker/sink integration | |
| | | F `crates/engine/src/export_tools.rs:545` worker/sink integration | |
| | | | P `crates/engine-core/src/jobs.rs:260` must carry proof to actual broker switch |
| K, derive/cache lookup and fill | E `crates/ui-egui/src/frames.rs:2152` | F `crates/ui-egui/src/frames.rs:1620` | |
| | | | P `crates/engine-core/src/cmd/smart_cmds/rendering.rs:626` and all materialized consumers |
| Pn, panel detach | E `crates/ui-egui/src/dock_ui.rs:167` | F `crates/ui-egui/src/control.rs:676` | |
| | | | P `crates/ui-egui/src/control/dispatch.rs:25` |
| C/S, actual kit owner | M for each editor; supervisor events feed B and Pn | Same | Same |

FC needs a new trusted Plugins view. PC's registry seam goes behind one. Q guards actual writer commit. Each B/K/Q
route in §2 needs proof. C/S ownership in the editor code remains undefined in D13b.

R = running render, Q = queued export, K = derived cache entry, P = panel. A fence closes late reply, reuse,
submission and publication. Retain charges through last reader, device fence or reap. Preserve won receipts and
independently admitted proofs.

Effects are shown in R/Q/K/P order. `F` fences the affected consumer, `=` leaves it alone,
`N` requires a new proof/instance, and `–` means no consumer exists in that state. `FFFF` covers all four.

| Event, transition | One enforcer / site | Saved | R/Q/K/P | D13b |
|---|---|---|---|---|
| Pick → staging | C.verify M | Private stage | ==== | §5 U stages |
| Reject/cancel → absent | C.verify M | Prior index, clean stage | ==== | U |
| Install → unapproved × Never | C.install M | Digest, install id, Off | ==== | §5 U atomicity |
| Restart mid-install → absent or Off | C.recover M | Reconcile index/stage | ==== | U |
| Bind → eligible or unhosted | C.bind M | Offer/reason, no grant | FFFF if lost | §5 U offer changes |
| Enable/optional request → Asked | C.begin_review M | No decision | === modal | U |
| Keep Off or Don't Allow → Denied | C.finish_review M | Exact refusal | FFFF as scoped | U |
| Cancel or stale review → prior | C.finish_review M | Prior choice | === restore focus | U |
| Allow instance use → Once | C.finish_review M | No durable grant | Only exact invocation | U |
| Allow standing → Approved × Remembered | C.finish_review M | Scope and epoch | ––– Off | §5 U separate state |
| Activate → Enabled | C.activate M | On and generation | NNNN | §5 U atomicity |
| Admitted demand → Running | S.admit B | Unclean marker | run/check/check/mount | D prewarm |
| Call settles → Enabled | C.handoff T/Q/B | Won result/receipt | per ticket/check/guard/live P | §1 U split |
| Spend Once → spent | C.admit_operation B | Journal any sink | first lease only | U |
| Deadline or cancel → retiring → Enabled | S.stop B | Outcome | FFFF for that call | §1–3 D grace |
| Exit → failed calls, Enabled or Suspended | S.fail B | Reason, count, epoch | FFFF for runner | §1 U panel |
| Retry Suspended → Eligible → Enabled | C.retry M | New epoch, retain denials | NNNN | U exact recovery |
| Revoke required → Revoked + Suspended | C.withdraw M | Refusal, new epoch | FFFF incl. P semantics | §1 U order/P |
| Revoke optional/narrow → Revoked/narrowed | C.withdraw M | Ceiling and epoch | FFFF scoped, then N | §1 U scope/P |
| Disable → Disabled | C.set_enabled M | Off, inert standing grant | FFFF | U distinction |
| Re-enable → Asked or Enabled | C.activate M | Revalidated grant/use bit | NNNN | U |
| Expire or clock uncertain → stale proof | C.expire M/B | Expiry/review | FFFF as scoped | U |
| Stage update → candidate | C.install M | Both digests | ==== on old pin | §5 U choice |
| Select new digest → old default replaced | C.replace M | Compare-and-commit old/new | ==== old, N new | §5 U race |
| Rebind old placement → new | C.rebind T | Undoable pin only | F, Q frozen+check, F, F | §5 U Q/P |
| Remove/block → closing → Removed/Blocked | C.withdraw_install M | Tombstone/block, journal | FFFF | §1/5 U fence |
| Foreign open/pin absent → Missing | C.bind_occurrence O | Inert pin | stale/refuse/verify/inert | §5 U proof |
| Reinstall removed digest → Unapproved × Never | C.install M | Fresh authority id | – until new activation | U |
| Close/switch context → retired | C.end_context M/O | Profile decisions | F/recheck/F/F | U |

A Once proof dies at settlement. Cache, queue or panel cannot restore it. During review P's guest actions are inert.
In the update row inheritance is Stale for the new digest. Independently approved old pins keep their own policy.

D13b resolves processor inputs at capture and validates the plan later. r2 Declare precedes Resolve. B seals and lends.
StageEdit and CommitDraft are distinct events with one gate. Disable/remove and grant revocation have different
owners of remembered choices. Enable and picker decisions stay separate. PC's three existing checks share one policy.

### Eleven walks and first failing step

1. **Deny, retry.** Present/Asked → Denied → new Asked only from explicit host retry → approved or still denied.
   D13b first loses the durable denial and retry transition after the first sheet. A retry cannot restore a revoke.
2. **Grant, render, revoke during queued export.** Freeze cut → render/cache → revoke → run or handoff.
   D13b first omits queued closure revalidation at start/lookup. If a stage is already private, revoke and whole-set
   handoff must serialize. Keep a won publication receipt, including sidecars, and discard losing bytes.
3. **Disable with panel open.** Enabled/P mounted → Off → stale event/reply. D13b first fails at Off: canceling calls
   leaves hit targets, focus, projections or accessible names live. Detach even when the runner is idle.
4. **Replace with an extra permission while open.** Old pin remains → stage new bytes → review and commit → explicit
   rebind. D13b first leaves eligibility between stage and review unclear, and misses the predecessor generation
   check at commit. Declining an optional addition can preserve narrower use. A concurrent revoke cancels inheritance.
5. **Abrupt quit during install.** Interrupt after durable digest rename before index commit, then restart.
   D13b first lacks a journal/barrier/recovery owner at that boundary. Expose either absent or verified/off.
6. **Two documents share a package, one grant revoked.** Retire the dependent binding/ticket and retain the
   independently admitted waiter. D13b first leaves document-to-grant indexing and shared-waiter retirement
   undefined. If force-stop is required in a shared runner, other calls fail through the process-loss path.
7. **Foreign document, package absent.** Keep exact pin and inert state on open. D13b handles Missing but first
   fails at saved-pixel substitution for final output. Verify D20 evidence under current policy or refuse that sink.
8. **Runner dies mid-call.** Close outputs and fail tickets → witness disposal → legal preview retry.
   D13b first omits retiring panel state and route-specific outcomes at failure. A broken channel proves failure,
   not process exit. Accepted host work needs its own outcome and receipt.
9. **Slow but alive.** Keep pending before deadline. Supersession closes publication. At the deadline retire the call.
   D13b first gives conflicting stop clocks (§1.3 grace and §3 deadline plus grace). Use one elapsed hard bound,
   distinct timeout/cancel and crash labels, and retain charges if disposal is unconfirmed.
10. **Cancel during consent.** Asked → previous decision. D13b first omits dismissal and token retirement. Escape and
    a late duplicate Allow must leave generation and approval unchanged.
11. **Clock or package file changes under remembered approval.** Recheck time-limited scope at use/handoff.
    D13b first omits expiry and clock semantics. A standing exact-digest approval is unaffected by source pathname
    changes while immutable bytes remain. Deliberate update verifies a new digest and exact continuity. A missing or
    changed installed backing closes the pin. Time-limited offline licences cannot promise rollback resistance.

## 4. One enforcement boundary and refusal test per family

Families below use the kit's one `Gate::check<O>` in the editor, except typed inputs at B and reservations at
bind. A family may require multiple operation proofs at different events. Fixture names are proposed negative tests.

| Family | Owner | Sequence that must refuse · cheapest incorrect implementation |
|---|---|---|
| none | B, sealed input resolver | Own A, declare B or undeclared time → no bytes · trust the plan's ID/time. |
| document.read | ProjectionRead | Replay A's selection handle after scope changes → stale · check family only. |
| document.propose | AcceptProposal | Queue fix, then edit or revoke before Accept → no change · trust old proof. |
| document.edit | CommitDraft | Stage edit to A, append same command on B → refuse draft · check names only. |
| media.read | MediaRead | Approve clip A, request clip B or outside interval → stale · test project membership only. |
| files | FileBroker admission | Approve write, request read on it → denied · use one read/write capability bit. |
| clipboard | ClipboardBroker admission | Replay Copy for Read, or repeat Paste → no bytes · check any gesture flag. |
| network | OfferBind | Declare optional network → fail bind before lookup · ignore unsupported optionals. |
| local-service | OfferBind | Declare optional local service → no bind · exempt local requests in a generic broker. |
| devices | OfferBind | Declare optional microphone on FC → no bind · equate editor entitlement with plugin authority. |
| transfer | OfferBind | Declare cross-app receiver as optional → no bind · defer refusal until delivery. |
| background | OfferBind | Declare optional timer, close panel → no bind · register timer before offer check. |
| ui.replace | OfferBind | Declare optional replacement → no bind · treat it as an ordinary panel slot. |
| native | OfferBind | Declare optional native with Wasm → no bind under D13b · silently activate native. |

Read/propose/media still lack typed landings in §4.3. For a first adapter, put scoped projection reads behind
E Session, F sequence view and P document view. Match proposals at the T transaction. Own input/extra media
share B's resolver, with a separate typed MediaRead proof for extras. Bind clipboard in the host service, using
E `crates/ui-egui/src/app/clipboard.rs:7`, F `crates/ui-egui/src/menus.rs:816,1483`, and
P `crates/ui-egui/src/app/clipboard.rs:115,190` as the existing write/read integration seams.
Use request-time gate checks, exact trusted target/arguments, and deliver under current scope. Propose requires the
underlying projection and any edit capability needed for the selected fix (permissions.md §2, D190).
FileBroker checks exact read, list, create and reviewed publication separately. A regular descriptor alone proves
neither bounded size across a concurrent write nor stable identity. Reject unsupported providers and links as required
in permissions.md:875–887. Pick yields a range handle. An explicit snapshot copies and hashes stable bytes under a cap,
including growth/change checks. Bind AssetRef to its owning placement or fresh pick. Old File data stays inert.

## 5. Local install and consent on screen

1. In Plugins, choose Install from File, select via the trusted picker and verify in private staging. Announce
   success as Installed, Off. On refusal show the specific package, field or limit and keep any earlier installation.
2. Inspect verified digest and copyable signer fingerprint, exact signature state and claimed author. Show entries,
   availability with reason, required and optional scopes, target, fields, directions, duration, timing and author
   purpose. Show the old/new scope diff for update and explain risky combinations by entry.
3. Enable selected entries. Leave required-scope refusals off. Let optional scopes stay off, a later request needs
   an explicit user action and no automatic re-prompt after refusal. Zero-standing-access entries need no sheet.
   Use separate picker and clipboard actions with intent, current resource and one-use scope.
4. Present declared maximum, current decision and actual activity as separate columns. An unused permission still
   appears before Enable. An unused optional scope can stay off. Label unused approved scope “Never used” and
   make it revocable. Do not imply an unused capability is safe or already exercised.
5. Keyboard test: reach Install, choose/inspect a file, expand each entry and toggle optional scopes, Tab/Shift+Tab
   within the trusted sheet, activate an explicitly focused control, and Escape to cancel. Initially focus Cancel
   and disable default Enter. Restore focus to the live opener or Plugins. Announce reason and status to assistive
   tools. Guest, synthetic input, held keys and stale accessibility actions cannot approve. Fence all windows.

D13b §5 describes inspection and the required/optional split. It needs the above review, lifetime and input contract
from permissions.md:1153–1248, ui.md:1596–1641 and ui.md:1738. Prove discard of late Allow after Escape, including
a guest overlay in a detached viewport, and show a second consent line for a broader field or recipient.

## 6. D04 r2 changes and dependent contracts

- **D13b §0, §2.3–2.4, §3, §4.1/4.3/4.4.** Replace capture-time pixels and the “reserve” stage with capture,
  declare, resolve, admit, run, check and publish. Capture one immutable snapshot, occurrence, demand and consumer.
  Declare temporal basis, stage and edge rule before resolving. Budget bounded probes separately. Seal actual decode
  identities, transitive reads, CPU/device peaks, cumulative work and workers. Changed decode invalidates all
  dependents. Count acquisition, submission, and host work during cancellation. Hold leases through last reader/fence.
- **§0, §1.3, §2.4, §4, §5, §8, §10–11.** Recheck every dependent proof at cache lookup, insertion, device
  submission and publication, including same-revision warm hits. Cache identity includes package and grant generation.
  At publication recheck pin, occurrence, wanted snapshot, consumer lifetime, cancellation and authority. Settle
  coalesced tickets separately. Place failure on occurrence × evaluation generation × route. Stale preview is
  marked and usable only by the authorized preview consumer. Fresh analysis, adoption and delivery refuse it.
- **§1.3, §4.3 and §5.** Queued export validates its frozen cut and current authority even if the live document
  changed or closed. Final commit guards its entire accepted output set. Private Job choices have a separate review
  generation at adoption. Keep staged work private. D21:242–250 requires reconciliation, including sidecars and
  uncertain durability. Editable native save remains possible, with affected live previews omitted/marked.
- **§4.3, §5, §10–11.** D04 §2 is a positive consumer list. Route each pixel consumer as driver, frozen, refuse or
  source-scope. A nested FC sequence drives its internal placements even on item routes. Direct GPU RGBA8 needs
  its own qualification. EC expressions, nested tracking, preview disk, background and layered routes differ.
  PC carried smart surfaces and derived edits require provenance even if no filter re-runs. Adopted raster is native.
  D20:244–266 permits a saved final rendition only with trusted capture, verified observations, coverage,
  exact pin and current authorized use. Self-consistent project hashes authorize nothing. Mark saved receipt use.
- **§1.2, §3, §7 and §9.** D04 §3 names subtotals plus distinct assembled output and four tile buffers/staging sets.
  Admission checks cumulative device visits independent of tile sizing, peak resident and transitive holdings,
  model/decoder storage and overlapping leases. Wait when a lease can release, shrink exact legal tiles or refuse.
  D04 §4/D10 require planner, session and Job costs in placement experiments, even with host graph/shader pixels.
  The interpreter's speed ratio is guidance. No signed artifact or tested fallback exists at these pins.

## 7. PQ1 findings 2–5

2. **Agree, copy table.** For n inputs and one output, T1 moves (n+2)P if producers write regions
   directly, or (2n+2)P with distinct input staging. Thus 3P versus 4P for n=1 and 7P versus 12P for n=5.
   Write those schedules separately and keep “live bytes” distinct. §9's 18P is correct with all three sets
   live. T2's 7P is a lower bound under its alias assumptions and before CoW and other charges. BM1:128 allows
   zero in-process boundary copies with proven direct custody, so T2 only beats the staged comparison.
3. **Agree, 24%.** W09:65–78 measures 24.116% paired copies/guarded-kernel, 19.430% of total, one staged
   Linux x86 tile (1,183,744 B input, 1,048,576 B output). There is no UHD frame or runner measurement in M3.
4. **Agree, affordability unproved.** W09:42–63 gives 21.643/11.100 µs for small first calls and
   1,575.223/1,547.133 µs for dirtied 4 MiB. A frame list amortizes instance setup, not touched bytes.
   Extrapolating an entire 128 MiB linearly gives about 50 ms per worker only if that worker touches all 128 MiB
   at the same rate. Measure the real per-worker partition, scratch, reset and cold/warm target-host times.
5. **Agree, rule cannot decide.** At 30 frames × 5, pooled p95 has about 7.5 observations beyond it and p99
   1.5, with dependence and batch effects. D10:39–44 requires ≥400/2,000 per side per batch respectively.
   D10:55–75 uses installed signed editor arms on each route, a bounded batching retry and withholding, not
   a 1.15 flip or automatic offline qualification. A harness screens compatibility. Its cancel reply and actual
   final release are separate endpoints. Use paired A/A and compare complete handoffs at equal quality.

## 8. Verdicts and deciding tests

| D13b section | Verdict | Smallest deciding test |
|---|---|---|
| §0 summary | Revise | Revoke after a warm hit and before submission. No handoff. |
| §1 process | Revise | Stop one binding with two documents and a stuck call. Prove other ticket outcomes and reap. |
| §2 transport | Revise | Count every edge. Mutate writer backing around Reply. Verify the private checked output. |
| §3 limits | Blocked | Stall the worker, verify aggregate memory, deadline and charge release on Mac. |
| §4 permissions | Revise | Test direct, cached and nested cases through each typed adapter. |
| §5 lifecycle | Revise | Interrupt install between digest and index commits. Reopen to verified/off or absent. |
| §6 ABI | Accept as design | Import-free and single known import bind. Unknown/WASI import fails at install and link. |
| §7 experiment | Revise | Signed editor N/A/B/C identities, planner and dirty-tile trials per D10. |
| §8 versions | Revise | Same ABI package with changed effective scope or build ID. Refuse stale plans/pins/handles. |
| §9 arithmetic | Revise | Count 1/5-input schedules at W=1/4 with dirty pages, final sink and retiring runner. |
| §10 open items | Revise | R6–R8 plus cache, materialized surface, worker adoption and keyboard consent negatives. |
| §11 exit | Revise | Every consumer fixture changes one proof. Empty landings or UI-only checks fail coverage. |
| §12 sources | Accept as bibliography | Reproduce external runtime claims on the actual signed Wasmtime pin. |

## FilmCraft direct command call-site index

Pinned production source scan grouped by directory. The bridge's own `execute` is a distinct method described in §2.

**plugins-filmcraft/apps/filmcraft-cli/src/**
main.rs:202,206,225
**plugins-filmcraft/apps/filmcraft-web/src/**
import.rs:98,176,256 · lib.rs:238,247
**plugins-filmcraft/apps/filmcraft/src/**
main.rs:621,627,640
**plugins-filmcraft/crates/automation/src/**
server.rs:278
**plugins-filmcraft/crates/engine/src/**
captions.rs:702 · clip_ops.rs:109 · color.rs:221 · commands.rs:1251,1283,2040,3402,3403,3407,3411,3508,4797 ·
graphics.rs:915 · keyboard.rs:134,681,797 · lib.rs:1084 · marker_find.rs:175,176,194 · media_browser.rs:650,744,809
· narration.rs:258 · paste_media.rs:73,92,122 · project_tools.rs:88,89,113,126,1443 · script_commands.rs:1020,1021 ·
sequence_extras.rs:204,276 · source_monitor.rs:131,168,178,187,258,260 · transcript_search.rs:350,351 ·
trim.rs:270,450
**plugins-filmcraft/crates/ui-egui/src/**
app/files.rs:52,74,157,176,238 · app/frame.rs:171 · app/input.rs:126 · app/keys.rs:25 · app/playback.rs:77,151 ·
audio.rs:172,175,193 · control.rs:669 · dock_ui.rs:497 · menus.rs:368,587,870,1093,1182,1425,1533 ·
panels/audio_fx_editor.rs:685,696,745 · panels/caption_export.rs:119 · panels/caption_import.rs:22 ·
panels/clip_dialogs.rs:97,529 · panels/clip_mismatch.rs:75,115 · panels/color_dialogs.rs:49,72 ·
panels/custom_colors.rs:272,274 · panels/dialogs.rs:77,87 · panels/effect_controls/graphs.rs:210,228,298,310 ·
panels/effect_controls/keys.rs:189,197,223,259,279 · panels/effect_controls/properties.rs:22,127,128 ·
panels/effect_controls/rows.rs:207,246,250,253,345 · panels/effect_controls/values.rs:321,326 ·
panels/effects.rs:219,265,283 · panels/essential_sound.rs:257 · panels/events.rs:42,64 ·
panels/export_mode/presets.rs:277,290,301 · panels/export_mode/preview.rs:35,38,54,205,216 ·
panels/export_mode/queue.rs:30,80 · panels/export_mode/quick.rs:104,206 · panels/eyedropper.rs:214 ·
panels/folder_recovery.rs:29 · panels/frame_export.rs:122 · panels/graphics/overlay.rs:58,274 ·
panels/graphics/properties.rs:482,490,900 · panels/graphics/text_properties.rs:27,33 ·
panels/graphics_templates.rs:246,251 · panels/graphics_templates/template_dialogs.rs:90,106,280 ·
panels/home/demo_poster.rs:33 · panels/info_dialogs.rs:103 · panels/interchange_export.rs:146 ·
panels/keyboard.rs:813,826,844,845,882 · panels/lumetri.rs:76,96,299,315,344,352,619 ·
panels/marker_properties.rs:255,305 · panels/markers_panel.rs:65,136,282 ·
panels/masks.rs:155,170,237,331,432,465,480,532,538,539,564 · panels/media_browser/columns.rs:145 ·
panels/media_browser/tree.rs:84 · panels/media_dialogs.rs:57,143,175,263,279,318,332,689,738,748,819,863 ·
panels/menu_commands.rs:125,134,156,182,198 · panels/menu_dialogs.rs:78,83,164,486 · panels/metadata.rs:123 ·
panels/misc.rs:150 · panels/mixer.rs:116,243 · panels/monitor_controls.rs:260 · panels/monitor_time.rs:178,319 ·
panels/monitor_transport.rs:150,151,173 · panels/multicam.rs:223,332,428,437,448,473,515 · panels/new_project.rs:44
· panels/palette_manager.rs:319 · panels/presets.rs:95,100,115,129,159,218 ·
panels/project.rs:1239,1251,1259,1418,1428,1431,1468,1478,1511,1514 · panels/project_dialogs.rs:216,232 ·
panels/project_forms.rs:14 · panels/project_settings.rs:34,217,224,229,243 · panels/recovery.rs:53 ·
panels/remix.rs:25,35 · panels/save_prompts.rs:176,179,187,189,280,306,316 · panels/script.rs:439,443 ·
panels/script/practice.rs:181,196,292,296,311,319,320,392,417,419 · panels/sequence_settings.rs:278,279,283 ·
panels/settings.rs:658,715,742,766,1010 · panels/speech_model.rs:138 · panels/text/captions.rs:301 ·
panels/text/search.rs:304 · panels/time_display.rs:66 · panels/timeline/drops.rs:524,542,544,546,548,552,671,691,698
· panels/timeline/edits.rs:130,142 · panels/timeline/menus.rs:109,116,121,134 · panels/timeline/toolbar.rs:56 ·
panels/track_dialogs.rs:25,54 · panels/transcript_export.rs:131 · panels/transform_handles.rs:305,315 ·
panels/transition_controls.rs:233,240,346,362,400 · panels/trim_monitor.rs:22,43,181,202,204 ·
panels/tts.rs:126,139,377 · panels/voiceover.rs:47,57,69,129,168,195,208 · sequence_tabs.rs:48,60,70 ·
source_playback.rs:163,357,376,391 · value_edit.rs:33
