# PK-IMPL-ORDER-r3 · First tests and merge dependencies

15 December 2026 · PK-IMPL-ORDER-r3 · GPT-6.3 Astra Medium · source reading and arithmetic only; nothing built or run.
Pins EC 212e73e0a0af, FC 9a5b06ca4b9f, PC f488dbacd4bb, kit 7c9c70be34e1.
Input key below gives SHA-256 prefixes. Paths start at the design cache except workspace and Git entries.
Line references use these keys. Editor files and observations are indexed from the supplied handoffs,
not independently audited against source. New files and red tests are proposals. No release credit.

| Key | Input | SHA-256 |
|---|---|---|
| B1 | cur/VB1-vote-batch-1.md | 4c2790d6d32f8426 |
| B2 | cur/VB2-a908d0dcc1f6d2d8.md | a908d0dcc1f6d2d8 |
| E | cur/E01-r5c-walkthrough-erratum.md | daa9f3c162b51ecb |
| D | cur/D04-contract-r5c-candidate.md | e461c227e64b79f4 |
| R | w5/PK-HANDOFF-EDITOR-ROUTES-r2/PK-HANDOFF-EDITOR-ROUTES-r2-final.md | 2eea0d5cbf8f4a6b |
| W | w5/PK-HANDOFF-WRITER-CUSTODY-r2/PK-HANDOFF-WRITER-CUSTODY-r2-final.md | 8906e2f0e5a4ba4e |
| T | w5/PK-HANDOFF-FC-AUDIO-CLOCK-r2/PK-HANDOFF-FC-AUDIO-CLOCK-r2-final.md | e7f91d47b2604df4 |
| F | w5/PK-HANDOFF-FC-W16-S65-r2/PK-HANDOFF-FC-W16-S65-r2-final.md | a67702039c4ab616 |
| Q | w5/PK-HANDOFF-EC-ROW11-CHECKS-r2/PK-HANDOFF-EC-ROW11-CHECKS-r2-final.md | 09dd0a2a3505bfea |
| V | w5/PK-RELEASE-CHECK-HANDOFF-VB1/PK-RELEASE-CHECK-HANDOFF-VB1-final.md | 543b61ff38be11f0 |
| Brief | pk/PACKETS.md | 0407f4e1315b6408 |
| Workspace | .projectash/design-worker-1215.md | 335546c4730634d9 |
| Context | plugins-home@1ee6f19/RULES.md | 24bdede6a85469f7 |
| Context | plugins-home@1ee6f19/STATUS.md | 43adac9aab551937 |
| Context | plugins-home@1ee6f19/docs/NEXT-WORK.md | 534be560210efe7c |
| Context | plugins-home@1ee6f19/AGENTS.md | 9444bf7374cbe938 |
| Context | plugins-home@1ee6f19/docs/system/plan/design/PARALLEL.md | ff5f8b42c5dd1293 |
| Context | plugins-home@1ee6f19/docs/system/plan/design/QUALITY.md | 3ae52c303bfe6255 |
| I | w5/PK-IMPL-ORDER/PK-IMPL-ORDER-final.md | 97fe5d6a75301b0c |
| RV | w5/RV-PK-IMPL-ORDER/RV-PK-IMPL-ORDER-final.md | 2189731bf10e26fe |
| K | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-KIT-CLI-r3.md | 540663296e082aa9 |
| S | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-SDK-GLOW-r3.md | a9a3585e73bbb984 |
| A | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-ADAPTERS-r3.md | 68c30c582d0582c3 |
| Delta | w5/PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-EDITS-APPLY-r2-final.md | bb765db2f687fb66 |
| J | w5/PK-IMPL-ORDER-r2/PK-IMPL-ORDER-r2-final.md | 5842bce73a38f0fc |
| HR | w5/RV2-PK-HANDOFF-EDITS-APPLY/RV2-PK-HANDOFF-EDITS-APPLY-final.md | 0d098dc230895820 |
| IR | w5/RV2-PK-IMPL-ORDER/RV2-PK-IMPL-ORDER-final.md | 910deae6ac4a4cf7 |
| Display | w5/PK-FP1-CP1-ERRATUM/PK-FP1-CP1-ERRATUM-final.md | 3956c0d64dce162e |
| B3 | cur/VB3-vote-batch-3.md | a6e8f7376e9f3558 |
| C | w5/PK-KIT-CLI-DESIGN-r2/PK-KIT-CLI-DESIGN-r2-final.md | 73191a88be67c013 |
| O | w5/PK-GLOW-ORACLE-SPEC-r2/PK-GLOW-ORACLE-SPEC-r2-final.md | 872fe083b02ed275 |
| H | w5/PK-GLOW1-FORMAT-OPTIONS-r2/PK-GLOW1-FORMAT-OPTIONS-r2-final.md | b66c662663cb16f5 |
| X | w5/PK-75-FIXTURE-RECONCILE-r2/PK-75-FIXTURE-RECONCILE-r2-final.md | b3575fd7863091bc |

HR:8–13 found the r3 handoffs K, S and A ready for a vote. This index uses their proposed file split.
B3:13–33 controls decisions. C under B2 rows 1–3 and D1–D4 is the sole CLI implementation reference.
Delta:25–27 records edits. I supplies retained units. RV and IR supply challenges. This index replaces J.
K:157–161,174 controls the D1 fixture at C:217.
All counts are expected fixture counts or documentary totals, bytes are arithmetic.

## Dependency graph in merge order

Owner clearance first (L-049/OD-9, named scope). Start with the external SDK fixture and pure validator.
Merge kit → EC → FC → PC for each applicable tranche. Pin merged revisions before consumers.
This orders integration, not runtime calls. Keep later writer and audio gates off the first picture path.
A dependency means the predecessor must pass for the downstream claim. Native controls can start earlier.

- G03 stands alone. SDK + Core → New and pure grammar. Core + ordinary approved carrier/schema
  → bounded immutable Read and seal → artifact Build with SDK and grammar. Read → Inspect.
  Core → pure Host arithmetic. Verified ordinary package bytes + Host → integrated load.
- Build + Read + integrated Host + independent QA roots → Test → Pack. Test line + exported bytes → each Review.
- Guard + Host + each Review + its native recipient → explicit private Try → settlement/readback + actual disposal →
  Retry proof.
- EC configure → ROOT → EC Try. FC original + cutoff → private staging → ordinary present → FC Try.
  PC capture + scratch retirement → PC Try. No editor provides another editor's authorization or pixels.
- S2 successor + frozen custody cuts and typed results → strict shared helper → merged rev → consumer pins.
  Pinned helper → private #75 independently. Pins + live caller guards + qualified recipient/result + own destination
  tuple → each Writer.
  P0 preservation + EC queue negatives + EC flat Writer + stage A → approved movie. EC flat control → fresh tree
  trial.
  FC independent flat follows EC trial. PC Copy wiring can overlap, its P4 evidence remains separate.
- FC W16 and selected-cut S65 are independent. PC residual controls need no live Batch or Copy success.
  FC device envelope → tagged ring → final fill and clock at P9. No audio dependency for raster.
- Release checks attach at these edges. Run per installed tuple once authorized and prerequisites hold. Count shared
  probes once and preserve every assertion and label (V:551–585). B1:10–23 and B2:43–53 govern the schedule.
  Use overlay totals of 114 rows, 44 families and 96 assignments (counts), never sum the two schedules.

No necessary dependency cycle. Three apparent loops need explicit boundaries.
The harness depends on the executor. Its expected words must be generated independently of that executor.
Kit Guard needs editor evidence to qualify, so land a private interface with injected tests before integration.
Writer qualification needs the approved movie as a control. Start with native preservation and injected
switch tests, then qualify the real caller and movie together. A preview never authorizes an export.

## Coder index

Read each row left to right. The graph and first column give prerequisites. Write the last column first.
Paths use kit = plugins-craft-extensions, EC = plugins-effectcraft, FC = plugins-filmcraft,
PC = plugins-photocraft. In each repo `crate/file.rs` abbreviates `crates/crate/src/file.rs`.
`apps/`, `crates/` and external dependencies are literal. Braces enumerate siblings.
Use per-crate tests/it/main.rs in kit. See cited ranges for remaining call sites and negative arms.
Numbers in fixtures denote exact inputs, counts or expected values. No estimates or measured results.

### Independent register and kit

| Unit and evidence | First change and files | First failing test or document check |
|---|---|---|
| G03 · A:201–233 | Integrator checks w5/PK-REG-FIX/PK-REG-FIX-final.md lines 54 and 179 plus D40 digest entry against voted delta. No app patch. | Reject lost R40-01 aliases or changed grades. Arithmetic 426 − 84 = 342 active, three aliases by count. Queue A then commit identical B at a new generation. A loses, reverse preserves committed A. |
| SDK · S:40–58,111–117, D:214–226, B2:D2–D3 | Add craft-plugin and craft-plugin-derive manifests, craft-plugin-derive/lib.rs and craft-plugin/{lib,recipe}.rs. Start with external crates/craft-plugin/tests/fixtures/dependent/. | Unchanged recipe compiles through public paths. Private recipe path variant must fail. Recomputed fixture SHA prefix b54007423f80b67c including final LF, 343 bytes by count. |
| Core · K:25–26, S:60–72,119 | Add ext-core/{lib,glow}.rs wiring beside id.rs, separate from manifest.rs. Validate bounded declaration first. | Truncated frame wins over blur@0. Repair framing and blur@0 wins over .9. Legal header and wiring with .9 gives “Expected bright threshold 0.8.” Repeat at strength zero. Legal A passes. No target access. |
| Read · Core + approved carrier and schema, K:27,175–183, S:73–78 | ext-store/{lib,glow}.rs, compare unpack.rs and store.rs. Retain immutable whole bytes and identity. | Seal legal A, read it back unchanged. Corrupt framing and require refusal. A different admitted object fails expected A identity. Inspect reports actual identity without mutation. |
| New/Build · SDK + Core + seal for Build, K:27–31,153–165, S:87–99 | crates/craft-ext/Cargo.toml, Cargo.lock, craft-ext/{main,new,build,project}.rs, crates/craft-ext/templates/glow/lib.rs. Share craft-ext/lower.rs with Pack. | new_reference compares scaffold and pin. Repeat over marker without replacement. Token-preserving whitespace and non-doc comments pass. Feed the same trailing cfg-disabled item to Build and Pack replay. Both reject through EOF before staging or publication. Accepted failed Build retires old eligibility. |
| Inspect · Read, K:33,175–183, E:22–28 | craft-ext/inspect.rs reads outside project. | Inspect A after another pass. List actual finishes unbound. Exact-only import stays Off for this walkthrough. |
| Host · Core then verified Read, S:66–85,119–122 | Add crates/craft-glow-host/Cargo.toml and craft-glow-host/{lib,admit,kernels,finish}.rs. Separate load, reservation, evaluation and immutable native return. | FC even-half dense subtotal 232,243,496 bytes. Offer one byte less with extras separately covered. Require refusal before fetch. Reject nonblack clear even at zero gain. |
| Test · Build + Read + integrated Host + roots, K:31,168–171, S:94–107,121 | craft-ext/test.rs holds sealed input and craft-ext/harness.rs compares in shipped Test. Bind staged bytes to captured build, commit pass before printing. | Swap valid Y before Test or perturb one expected word. Neither leaves Pack eligible. Positive compares whole pre-finish planes at zero ULP, prints complete digest and schema only after commit. |
| Pack · Test, C:140–169, K:32,172–174, B2:D1, E:159–210 | craft-ext/{pack,project}.rs under canonical project exclusion. Replay frozen grammar and compare whole bytes before copying committed A. | Damage the export and add a forbidden branch to live source. Pack republishes committed A. Equal declaration but different replay bytes refuses without replacing export. Trace committed A as copy source even on exact replay equality. From intact baselines restore valid byte-identical live inputs before each isolated loss of frozen source, frozen generated input or recorded pin. Preserve committed A and its Test line. Trace each Pack invocation through refusal. Require zero live-input fallback attempts even on refusal, nonzero exit, empty stdout, unchanged export and no publication. Rebuild and retest to recover. |
| Guard · A:167–192, V:241–283,354–398 | Kit host owner needed for checked use, settlement, disposal and quarantine. No signed module. Start with a private harness beside craft-glow-host/lib.rs, separate from author exports. | Retire actual epoch E after readback before use, recreate same profile. CPU child cannot commit or hand off. Reverse preserves first commit only. Pending revoke wins once, settled DEVICE_LOST survives revoke. |
| Helper · W:26–37,68–142,184–195 | External craft-libs@8f5a2831614e crates/atomic/src/lib.rs. After S2 successor and frozen result cuts define strict descriptor lifetime, isolation, barriers and typed result beside legacy API. | Deny original parent H0 before staging. Live caller gets one Refused, no switch. Publish C between send and receipt and stale refusal cannot apply. Unsupported tuple never stages. |
| Private #75 · pinned Helper + caller guards, B3:18, X:98–128 | ext-store manifest, ext-store/{lib,store,store/tests}.rs. Instrument real set_enabled in isolated roots only. | Equal membership B then C with distinct generations and switches. Late B cannot update current state. Without C deliver once. Require X/D and typed twins below before credit. |

### Repeated editor units

| Unit and evidence | First change and files | First failing test |
|---|---|---|
| Review · Pack + independent Test line, R:31–93,218–302, E:22–28 | Import immutable Off without legacy installation or auto-enable. Each repo Cargo.toml and engine manifest. Add engine and ui-egui glow_review.rs with glow_review/tests.rs in each. Use engine-core on PC. Wire editor entries below. | off_match via picker, targeted drop and development. Empty, wrong or malformed proof cannot Enable directly or queue. Correct manual paste remains Off. Verify exact, EC255 and PC255, select, confirm once. One local epoch, no automatic Try. Identical reimport retires proof. |
| Readback · qualified Try, R:303–317, V:195–240,354–398 | Each ui-egui/glow_review.rs and native consumer below. Connect actual settlement to accessible Status. | Off before submit, after submit before present, after accepted present give (submits,presents,handoffs) counts (0,0,0), (1,0,0), (1,1,1). XP7, XP7, X7 respectively. Clear and drain. Regrant cannot replay. Verify speech and focus separately. |
| Retry · Guard + disposal, V:241–283 | Same UI and private kit quarantine owner, unavailable at pin. | Channel close without actual drop and retirement keeps Retry unavailable. Fresh explicit click rechecks authority. Duplicate cannot clear replacement quarantine. Withhold on unqualified routes. |
| Writer · pinned Helper + Guard + qualified recipient/result + live caller + own tuple, W:68–142,184–207, B2:39 | Each native writer below. Guard switch, association, send, receipt and each success effect. | Inject parent EIO after switch. Complete B remains, original eligible caller sees Durability unconfirmed once, zero success effects. Lost switch permits only scoped Unknown. Fence both. Confirm only matched durable B, reject stale delivery after C. |

### EC first

| Unit and evidence | First change and files | First failing test |
|---|---|---|
| Review EC · R:94–129 | engine/{lib,session/dispatch,doc_state,cmd/layer/select,cmd/edit,cmd/prop,session/edit,menus}.rs and ui-egui/{lib,app/frame,prefs_live,native_menu,menus/invoke}.rs. Separate review from system/library.rs. | ec_off_match through main and floating entries. Signed A5 arm changes A→B→A before grant, no grant despite equal pixels. |
| EC configure and Guard · A:78–152,173 | apps/effectcraft/src/main.rs, ui-egui/panels/viewer/frame.rs, gpu/{context,readback}.rs, ui-egui/frames.rs, render/{pipeline,accel}.rs. External egui eframe/native/wgpu_integration.rs and egui-wgpu/winit.rs, wgpu/src/{backend/wgpu_core,dispatch,api/surface,api/queue}.rs. | Unsupported COPY_SRC at G+1 then old-config Good relabeled G+1 yields neither Ready nor clean acknowledgement even after drain. Reject before upload and after drain. Proved G+2 rejects both stale receipts. Only proved G+2 and exact fresh Good restore eligibility. |
| ROOT and AE029 Try · configure + actual EC Guard + Review + Host + ROOT gates below, V:150–193, R:117–129, S:122 | ui-egui/{app/frame,display_gpu,app/screenshot,capture}.rs. Join exact batch, native success and accepted present. | Discard, Good, two redraws yield Ready counts 0,1,0,0. Expired reply at capacity frees no slot. Check EC255 encoded .4995 stores 0x3efeff00 before real reader. Hold #5, #7, EC.G, capture scope and callback/whole-call bounds. |
| Queue negatives · admission owner, Q:6–76, V:400–444 | project/render_queue.rs, crates/project/src/render_templates.rs:177–179,211–220 (read), engine/{cmd/render_queue,render_queue,output_guard}.rs, ui-egui/panels/render_queue.rs. Check default Overflow On and Errors Only separately. Save Overflow Off, Errors Only. | First prove primary-only eligibility. Run each mutator to its own admission before live mutation. See EC11 below. |
| Flat Writer + EXPORTSTAGE A · P0 preservation + Writer including Guard and qualified recipient/result, W:38,45–50, V:446–497, B1:25–34 | export/{encode,out,pipeline,lib}.rs, host/lib.rs, engine/render_queue.rs, apps/effectcraft/src/control_server.rs. Bind original SUBMIT and queue to one stage owner. | Exchange two valid sealed movies under valid claims. Neither may switch the other's stage. Losing revoke preserves prior bytes. Winning switch commits once, persistence failure gives no Done. |
| Approved movie · queue + flat, Q:77–170 | Same files plus engine/cmd/file.rs and crates/export/tests/it/render_settings.rs (exporter reference only). First calibrate every route per EC11. | Only after calibration fail actual movie open after dispatch with writable log paths. Native Errors Only logs, affected failure logs zero attempts. Separate cancel. Successful control.mp4 decodes red, no log, one Done and matching last_output after reopen. |
| Fresh tree · flat control + separate set qualification, W:39,184–207 | engine/cmd/{timeline,timeline/staging}.rs. Verify COUT v2, sidecar and members before root publication. | Fail last member. No partial final tree or success toast. Complete fresh set switches once. Existing trees and Overflow held. |

### FC second

| Unit and evidence | First change and files | First failing test |
|---|---|---|
| W16 / FC-B23 · P0, F:22–136, V:335–343 | apps/filmcraft-cli/tests/it/{main,w16,cli}.rs then apps/filmcraft-cli/src/{project_lock,main}.rs. Observe opened sibling handle before changing warning branch. | Save, stop, absent sibling, direct lock error. One terminal failure, nonzero exit, sibling retained, no backend open or writes. Cross Save/alias Save As × stop/continue × absent/seeded × direct/wait = 16 trials × two labels = 32 IDs. Inject wait error after WouldBlock on the same handle. Reject rebinding after wait. Check successful contention, ownership through save and shared Exec/Import separately. Clean reopen sees Prefix and Second. |
| S65 · selected-cut classifier, F:138–192 | engine/{aaf_omf,interchange,commands,export_tools}.rs, ui-egui/{menus,panels/interchange_export}.rs, crates/ui-egui/tests/it/interchange_export_ui.rs. | Pick clean X, activate Y, add bypassed picture to X during picker. Hold X before planning or generic path resolution including audio-only OMF. Repeat enabled, bypassed and uncertain absence via menu, dedicated AAF and OMF and generic file.exportInterchange for each. Require structured ROUTE_UNAVAILABLE naming route before planning, resolution, probes, companions or writes. Unchanged X exports X. Deleted X never falls back to Y. |
| Review FC · R:131–161 | engine/{lib,commands,clip_ops/edit_menu,captions}.rs, ui-egui/{lib,app/frame,app/input,menus,panels/timeline/edits}.rs. | fc_off_match while paused. Signed fc_aba restores sequence, park and clip after switch. Reject stale grant with no lookup or decode. |
| F1/B01 + Guard · Core, A:174, V:66–107 | render/lib.rs region and general fetch, ui-egui/frames.rs, export/{pipeline,job,encoders}.rs. | Supply Q with genuine Q record for P despite equal PTS and RGBA. Both arms refuse before reduction. P/P and Q/Q reach first guarded float read after recipient qualification. Same-version .9 stops before activation. |
| P2a staging · F1, V:109–148, A:32–56 | ui-egui/app/gpu.rs and external wgpu-core/src/device/queue.rs. Map private texture, uniform, vertex and index sources directly. | Revoke before incidental flush. Zero marked pending insertions or submits across eight arms by count. Init mutation must expose leak. |
| Program Try · staging + Review + Host, A:32–74, R:149–161 | apps/filmcraft/src/main.rs, ui-egui/app/gpu.rs, FC-pinned egui painter and eframe integration, wgpu/src/backend/wgpu_core.rs:2154–2162 (preserve synchronous status), wgpu-core/src/present.rs, wgpu-hal/src/metal/{surface,mod}.rs. | True at drawable acquisition then false layer sample cannot admit. Unknown also refuses. Proven false plus matching native commit and Good accepts once. Hold #9/L-004, F01b and retirement. |
| Flat Writer · EC trial + Writer, W:40,51–55, A:174 | export/{output,job}.rs, format/atomic.rs, engine/{export_tools,commands,lib,export_tests}.rs. | Parent EIO after switch survives polling and synchronous wait as typed uncertainty. No Done or success path. Confirmed twin reaches real caller. Hold sidecars and checkpoints. |
| Device envelope · P9 only, T:32–52,130–140 | apps/filmcraft/src/audio.rs plus external coreaudio-rs/src/audio_unit/render_callback.rs and cpal/src/host/coreaudio/macos/device.rs. cpal/src/traits.rs:325–339 loses N and cpal/src/host/coreaudio/mod.rs:69–83 converts errors before app. Capture independent N in raw wrapper before indexing, slices or prefill. Latch fault before conversion. | Stereo U16 requires 128 × 2 × 2 = 512 active bytes. Reject 511 and 513 before prefill, tickets or clock publication. Reject mono tag even at 512. Reject stereo I16 on bound U16 in same incarnation at 512 before typed access with zero tickets or publication. I16→U16 restart needs a new arm and epoch. |
| Ring and clock · envelope, T:53–151, V:13–65 | ui-egui/{hooks,play_ahead,app/playback}.rs and apps/filmcraft/src/audio.rs. Bind epochs and final device claim. | At 48 kHz, 96 of 128 frames consume 192 source slots, advance same producer once to interval end 128 for missing [96,128), no addition if already there, return all 256 slots silent, publish 128 once. Reject late block. Without producer reset next admitted 64 wet frames start at 128 and end at 192 (4 ms), no second skip. Hold PCM through P6, omit Live without device proof. |

### PC third

| Unit and evidence | First change and files | First failing test |
|---|---|---|
| Review PC · R:163–216, B2:27, B3:25–26, R:278–296 | engine-core/{lib,session/execute,jobs,session/layers,session/history,session/documents,doc_state}.rs, engine-core/cmd/plugin_cmds.rs (legacy only), ui-egui/{app/frame,menus,jobs_ui,canvas/tabs,file_open,menus/plugin_ui,menus/native_menu,menus/invoke}.rs. | First run PC start and duplicate controls below. Separately queue two requests at G0 through execute/start. Grant first at G1, Disable at G2. Second grants nothing, fresh request reaches G3. Approval and generation change atomically, independent of registry cache. |
| PC037 Try · Review + Guard + Host + qualified scratch recipient, A:175, R:198–216, S:122–125, V:197–204 | engine-core/{cmd/color_cmds,cmd/smart_cmds/placing,jobs}.rs, doc/lib.rs, format/convert.rs, compose/render.rs. | After Match select Background, Enable, inspect offer then Try. PC255 preserves hidden red (200,0,0,0) on zero→zero with canonical clear read. Locked alpha zero→.001 refuses before store. Hold P05 #19 and actual scratch capture/retirement. |
| STORE-G1 · native controls, V:291,323–327 | engine-core/cmd/smart_cmds/{source,placing}.rs. | Refuse Convert after private encode with genuine same-key reader. Only reader insertion survives, compare full keys, order, images, insertions, evictions and bounds at barriers against reader-only control. Zero Convert effects including History/events through cancellation. Isolated refusal leaves key absent. |
| B68 / PC101 · classification, V:292–293,328–338 | engine-core/cmd/{file_cmds/batch_run,variables_cmds,file_cmds/processing,file_cmds/save}.rs. | Affected Batch stops before playback. Separate PC101 affected PNG stops before read/encode under exact-only. Affected Data Set stops before dependent read, materialization, encode, callback or output. Native positive proves reach only. No live Close or Image Processor credit. |
| GA-2 / PC-FV4 · native controls, V:295,344–348 | ui-egui/panels/{preset_browser,options_bar/tool_preset_picker}.rs, engine-core/presets/tools.rs, engine-paint/cmd/brush_cmds.rs. | Replay stored X live and retired, preserve Y without guest calls. Native Z tip failure must propagate without adoption. Clean Z applies once. |
| P4 Copy · Writer + own tuple, W:41,56–61,143–160 | crates/ui-egui/src/file_dialog/tests.rs (native calibration), ui-egui/{file_dialog,menus/view_cmds/dialogs,services,app/files}.rs, apps/photocraft/src/services.rs, format/{atomic,atomic/tests}.rs. | Deny late opens then allow same-inode reopen in harness. Any actual reopen fails. Separately redirect spelling to D1 decoy in fault harness, repeat equal bytes. One H0 barrier, zero D1 calls, B associated to D0 only. Challenge production exclusion at both pauses and after timeout. Real swap fails and fences. Hidden-red mutation refuses before switch. Reopen confirmed copy Off and compare layers. No detach, journal or replay success on uncertainty. Carry the live recipient test separately into Writer C/P5 (A:290–297). |

## Required first acceptance sets

These checks are part of the named rows above. Missing evidence holds the affected claim.
Qualification tests produce evidence once prerequisites and authority exist. Exposure waits for their result.

### EC11 · EC queue owner and native QA · B3 E1, Q:8–24,46–75,77–177

First fail an observer that sees only successful opens. A private staged failure log may fail to open.
A readable native log and no surviving kit log would both pass that observer. Instrument entry before the
fallible open at plugins-effectcraft/crates/export/src/pipeline.rs:1006–1011,1118–1121 and trace writes
and finish at plugins-effectcraft/crates/export/src/out.rs:19–28,36–49,55–65. Include request ID and path.

1. Verify fresh and omitted-field restore defaults independently. Storage Overflow On, Render Log Errors Only.
   Save Overflow Off and Errors Only. Kit suppresses output logs without changing the native setting.
2. In fresh roots admit failure.mp4 through real local CPU H.264 dispatch. Fault actual movie open with
   “row11 movie open fault” on the resolved public or staged target. Leave log destinations writable.
   Native Errors Only must yield Failed and readable failure_RenderLog.txt with EffectCraft Render Log,
   correct Output path, Result: Failed and Error: i/o: row11 movie open fault. Require create, write and finish.
3. With that same observer and filters, bypass suppression only in isolated QA controls on **every distinct
   public and private staging log route**. Exercise the real kit writer. Tag a create forced to fail after
   entry but before open. Separately tag a successful write and finish, then remove the log before drain.
   Require both attempts per route despite absent files. Missing routes, trace loss or either missed tag
   invalidate absence evidence. A collector on successful opens misses the first tag and fails here.
4. Restore suppression and remove only calibration faults. Keep the same movie-open fault. Require hit,
   returned matching error and Failed, zero log attempts or files anywhere through drain, no publication,
   overflow, success or post action. A failed private attempt now fails even when public logging is silent.
5. Distinct admitted success uses the red control.mp4 and reopen assertions above. For separate cancel.mp4
   use renderQueue.render wait=false, offload disabled, frames above batch size. Pause at first post-open
   progress after lock release before cancel read. Issue renderQueue.stop on session thread, require
   stopped=true, release and drain. Require Cancelled → UserStopped, partial cleanup, zero success,
   overflow or log attempts/files. Success and cancel alone cannot distinguish native Errors Only.

Before scoring any queue refusal, prove primary-only true/Queued eligibility independently for Best shot.mp4,
Best moved.mp4 and Draft/Custom shot.mp4. Missing eligibility holds that fixture. These projections earn
no submission. Restore each seed separately. M is Best H.264 shot.mp4 alone. B8 appends frames_[#####].png.
Use false/Done except Enable false/Unqueued. At each production mutator inspect normalized true/Queued
before even transient edits. Require unchanged full item, membership, persisted state and bytes through
drain, zero edits, runnable additions, dispatch, preparation, staging, file attempts or completion.

| Entry | Proposal | Refusal |
|---|---|---|
| M renderQueue.applyTemplate | module 1 built-in PNG Sequence, shot_[#####].png | PNG sequence |
| M render.addOutputModule | append PNG to form B8 | multipart |
| B8 renderQueue.setOutput | module 1 moved.mp4 | multipart |
| B8 renderQueue.setRenderSettings | draft, named Custom | multipart |
| B8 renderQueue.setRender | true | multipart |

### Kit evidence · B3 V3-1 through V3-5, C:140–169, O:163–179,207–209, K:172–209, H:20–22

Freeze Build source, manifest, generated inputs and tool/SDK pin with A at Test commit. Pack holds exclusion
through publication. Trace replay equality separately from the committed copy read. A replay copy fails
even with identical bytes. Accepted Test retires prior eligibility. Torn stdout cannot establish Match.
Independent QA owns D28-O1 inputs, generator and pinned data roots. A separate party recomputes from
declarative inputs. Challenge comparator with missing, reordered, duplicate, wrong-grid and one-bit faults.
Kit witnesses sealed Test against frozen pre-finish words at zero ULP. Adapter owners independently witness
actual native storage and first registered reader under pinned qualified mappings. Neither substitutes.

Use ordinary admission unchanged. Limited Y cross-version refusal and exact R0 recovery require ordinary
acceptance, unchanged schema, verified custody and exact rebuild. Keep reserved untested Y separate from
a tested positive control. Strict same-member same-version routes stay held. Draft option 3 private annex
only. No reader relaxation. Only if later adopted and legal, run the conditional 48 installed attempts.
Prove actual imported twin, separate own-line positive where tested, zero admissions on wrong A line and
unchanged A positive per entry. Malformed, version-only or comparator-only tests earn no strict credit.
Only otherwise eligible explicitly named installed requests with unverifiable source generation receive
“Cannot verify requested source generation. Request fresh work.” Preserve Try precedence and CLI errors.

### Grant · B3 B1–B3, B2:27, R:74–92,165–216,237–296

A5 binds each Enable to its original native selection revision through confirmation and atomic issuance in
all editors. Challenge before and after confirmation and at issue. Commit A→B→A including Undo, Redo or
restoration even within one redraw. Hold proof and generation fixed. Queue fresh Q2 before draining stale Q.
Require grants (Q,Q2) = (0,1) in both orders including FC, no stale UI overwrite or work. Focus-only
traversal, same reselect and unrelated Undo preserve one grant. Grant-first stands. Independently withdraw
and restore proof or reimport identical A. Old Q stays dead. Require new Match and selection on reimport.

PC start and duplicate controls precede post-Disable tests. Enforce Match at shared dispatch in
plugins-photocraft/crates/engine-core/src/jobs.rs:1927 for execute and Session::start. With background jobs
enabled drive run_typed → start → dispatch(true) on selected Background. Empty proof must say
“Missing test result. Paste the complete line from test.” before enqueue. Withdraw valid proof before
commit separately. Both stay Off G0 with zero grants, activation or work through drain. Continuous Match
grants once. Hold if production start is unreachable.

Hold confirmed panel/direct Q1,Q2 together on matched Off G0. Include development where exposed.
Drain both before Disable or Try, reverse in fresh trial. Require (1,0) then (0,1) by request ID. One
editor commit compares live review, advances generation and publishes Enabled, G1 and one fresh epoch
together. Losing request alone gets “grant changed since queued” and zero effects. Winner stays Enabled.
Separately switch A / Background to B / Background on same live Off review. Require R:203–205 B refusal and
zero grant or work. Dismissal is cancellation and leaves that arm held. Keep post-Disable (1,0,1) separate.

### Native positives · A:37–74,97–152,171–192,216–233, V:169–193,551–564

Kit Guard can land with injected tests. Couple qualification to actual EC seam in EC. Test retirement,
not reset request, before and after publication. For G03 retain pauses after preparation and enqueue,
reverse winners, mixed capture refusal and external rename without replacement with and without revoke.
Frozen A may finish on rename alone. Revoke first blocks it. G03 itself remains documentary.

EC ROOT requires matching configure proof, generation, surface, device, acquisition, frame, request,
checked draw, actual batch submit and synchronous Good. Independently qualify capture selection with
current configure, ordered clean Good, no private lease, exact ticket retirement and protected GPU/reader
drain. Neither clean receipt nor reply timeout retires work. Fail closed on hidden configure result.
FC acquire outside Session. Bind transaction bit to epoch, surface lifetime, serial and drawable.
Reject true, unknown or discontinuity before core preparation. Recheck false under Session through actual
native handoff, commit and synchronous Good return. Observe display separately. Discard and retire outside
Session. Interpose revoke between refusal decision and terminal settlement outside locks. Pending gets
one Revoked. Already settled gets no duplicate. PC requires P05 #19 capture, scratch reservation, actual
modal recipient check and retirement proof before positive at
plugins-photocraft/crates/engine-core/src/cmd/color_cmds.rs:442.

### Writer · B3 V3-6, X:98–128,142–143, W:68–118,143–159,184–207, A:269–298

Freeze custody, typed results and S2 successor before strict helper. Merge shared revision before pins.
Prove original H0 lifetime and exclusion per caller, operation, layout, OS and volume. Inject switches
early. Require supported destination, P0 preservation and guarded recipient/result before affected P5.
EC flat first, then independent FC flat and EC fresh tree. Parallel PC wiring earns no P4 credit.
Separate parent EIO from timeout, lost parent result and lost switch. Timeout gives no storage evidence.
Observer-only detach ends waiting. Invocation expiry retires delivery. A matching unresolved switch fence
allows scoped Unknown without proved B. Check outcome at send and receipt, including delayed delivery.

PC Copy C/P5 · PC adapter and QA (IR:66, A:269–298). On each authorized tuple start desktop Copy in
document A. After publication and pinned parent EIO, pause after checked send and before local receipt.
Activate document B. Keep both open and A’s original invocation and receiver live and authorized. Resume.
Only A’s original caller gets one typed PublishedUnconfirmed with original destination and parent EIO.
Require “Copy created. Durability unconfirmed.” for creation and “Copy replaced. Durability unconfirmed.”
for approved replacement. Run both. A retains all EIO exclusions at A:271–278 and zero success effects.
Independently require zero reports, pending-state changes or success effects at B. Routing to B fails
even if the handler validated A’s invocation.

Private #75 stays held. Select exhaustion refusal. Unknown writer defers scoring. Let M be maximum.
L advances M−2→M−1→M with equal membership and distinct switches. Late B loses before send or at receipt
if C wins between them. P advances M−1→M with no C and delivers B once despite duplicate delivery.
X repeats P then independent C must refuse exhaustion. Eligible B still delivers once. D starts disabled
at M and refuses B. Both exhaustion refusals precede closure entry, mutation, staging, switch or approval.
Trace transient operations. P must exercise the change path. L/P alone allow saturation. T is uncredited
pin history. Literal equal-byte succession requires a separate compliant publisher.
Typed twins inject parent EIO after known B switch. Live caller gets one Current(PublishedUnconfirmed)
with B identity, generation, destination, stage and cause, zero success effects. Delay across expiry and
separately across requalification and fresh L-style C. Zero stale diagnostics. Hold C without requalification.

### First check and display · B3 B4 and E2, Display:61–80,88–104

Owner retains L-049/O2. True trap waits for a real fallible boundary. Require zero admission, including
EC None releasing before insertion. Independently trace degraded success through first insertion and warm
lookup after repair at each tier. EC reuses LUT failure on unchanged stamp, FC caches graded frame with
LUT skipped, PC reuses unchanged pixels. Record the native baseline separately from guarded behavior.
Neither degraded success nor synthetic refusal proves trap coverage.

Keep V09 fixtures and limits. Applied synchronous full CPU SDR RGBA8 refresh on both controls needs
simultaneous float and packed storage. Arithmetic with b = min(H,256 × ceil(floor(8388608/W)/256)) gives
20 × 1920 × 1080 = 41,472,000 B and 20 × 4000 × 2304 = 184,320,000 B, then 696 rows separately.
One U upload total per refresh. Trace both live lengths and capacities. One byte short refuses before fetch
or allocation with other costs fixed. Preserve separate preview. Correct CP1→FP1 references as follows.
18→58–62 and 89–90, 28→180–181, 43–45→89–90, 139→124–128.

## Closure table

| Review point | r3 locator |
|---|---|
| New failed private create and missing observer coverage | EC11 steps 1–4 |
| V3-1 authority and frozen-loss/copy origin | Input key, Pack, Kit evidence |
| V3-2 oracle and witness split | Test, Kit evidence |
| V3-3 strict hold, V3-4 limited credit, V3-5 wording | Read, Kit evidence |
| V3-6 exhaustion and typed caller outcomes | Private #75, Writer |
| A5 and independent PC live selection | Grant |
| PC single commit, start, duplicate and generation | Review PC, Grant |
| Carrier, seal, load and pure work edges | Dependency graph, Read, New/Build, Host |
| Guard coupling and three native prerequisites | Native positives |
| S2, pins, caller, tuple, P0 and flat gates | Dependency graph, Writer, Flat Writer + EXPORTSTAGE A |
| Eligibility projections, admitted arms and qualification order | Required first acceptance sets, EC11 |
| Validator precedence and EOF | Core, New/Build |
| EC clear and PC legacy/UI files | Review EC, Review PC |
| Template anchor, independent mutators, cancel and defaults | Queue negatives, EC11 steps 1–5 and entry table |
| Contention, shared commands and distinct S65 routes | W16 / FC-B23, S65 |
| Present status, raw audio, type, restart and producer cursor | Program Try, Device envelope, Ring and clock |
| Full reader observations, PNG versus Data Set, parent decoy | STORE-G1, B68 / PC101, P4 Copy |
| Signed B4, E1, E2 and revised handoffs | First check and display, EC11, reviewed K/S/A per HR:8–13 |
| IR:65 · D1 | Pack, K:157–161,174. Each isolated loss fails on any attempted live fallback even if Pack refuses. |
| IR:66 · Copy | P4 Copy → Writer C/P5, A:269–298. Only A receives the warning while B is active. |

## Vote sheet

| Owner and proposed carry | Alternative excluded | Remaining installed discriminator |
|---|---|---|
| Integrator proposes reviewed K/S/A and both IR controls for vote | Score final export and active document alone | Actual five verbs, committed copy and per-entry proof |
| Independent QA and adapters keep separate witnesses | Kit pass alone | Native mappings, first readers, grant and retirement traces |
| EC queue owner requires calibrated route coverage | Drained files only | Both tagged attempts on every route and zero scored attempts |
| Writer owners retain tuple holds and #75 procedure | Infer custody from Copy or saturation | Real caller, barriers and delivery through exhaustion |
| FC owners retain desktop, S13 and caption limits under B2 rows 13,17,20 | Generalize CLI lock proof | Desktop cleanup, caption answer guard and actual P9 device evidence |
| Release owner retains full overlay, integrated N4 and permission text beyond V:499–505 | Treat index as authorization | Installed matrix, PC oracles and O2 clearance |

No new author work or permissions. No network, distribution, guest execution or durable A placement.
