# PK-HANDOFF-ADAPTERS · Implementation handoff for signed VB2 rows 7–11

15 December 2026 · PK-HANDOFF-ADAPTERS · Sol 6.2 Medium · Mac.
Source reading and arithmetic only; nothing built or run.
Pins: EC `212e73e0a0af`, FC `9a5b06ca4b9f`, PC `f488dbacd4bb`, kit `7c9c70be34e1`.
Signed VB2 is `plugins-home/docs/system/plan/design/VB2-vote-batch-2.md` at `f383f19`:35–39.
The table records verified SHA-256 prefixes (16 hex). Review verdicts are carried forward.

| Row or input | Adopted source | Signed review |
|---|---|---|
| VB2 | `a908d0dcc1f6d2d8` | Both leads |
| 7 | PK-FC-QUEUE-OBS-r3 (FC3) `19b7f933853c4c06` | RV3-PK-FC-QUEUE-OBS `64d44a7ef7bd7e40` |
| 8 | PK-EC-PRESENT-STATUS-r3 (EC3) `c503c077524632b4` | RV3-PK-EC-PRESENT-STATUS `c3991b2e385c415d` |
| 9 | PK-B-VALIDITY-r3 (B3) `4eae2e321cd7f4561` | RV3-PK-B-VALIDITY `d978e26caea78480` |
| 10 | PK-REG-FIX-r2 (REG) `ca3a83285ea8a522` | RV-PK-REG-FIX-r2 `1747654bf188a20e` |
| 11 | PK-WRITER-CUSTODY-DESIGN-r3 (W3) `7bb325ced93a6ac6` | RV3-PK-WRITER-CUSTODY-DESIGN `59747fe6f181bf45` |
| Verifiers | PK-VERIFY-VB2-EDITORS `7f96bacfdbbc56ef` | PK-VERIFY-VB2-ARCHBOX-ROWS `0e6df2c8ff4a3cce` |
| Scope and deduplication | PK-HANDOFF-EDITOR-ROUTES `7af5c235d1d967c5d` | Worker brief `335546c4730634d9`, PACKETS `0407f4e1315b6408` |
| Inherited references | VB1 `4c2790d6d32f8426`, integrated N4 in `cur/FP1C-FOUND-N4-r2-final.md` `21e389607e8b9f89` | EC capture r2 `f8d8f59d2e7e4680`, REG r1 `be99f00cbdb3a2d1` |
| Owner register at f383f19 | LIMITS.md `3f11904d86e2ca34` | OD1-owner-decisions.md `43899f985c5812d5` |

Packet names resolve to `w5/<packet>/<packet>-final.md` in the design cache unless marked `cur/`.
Rows identify the signed design delta. File and function names identify existing cuts at the pins.
Proposed seams are internal; where the signed row leaves a code location or literal open, this sheet
leaves it open. All test outcomes are pass/fail oracles for future runs.

Use [PK-HANDOFF-EDITOR-ROUTES](../PK-HANDOFF-EDITOR-ROUTES/PK-HANDOFF-EDITOR-ROUTES-final.md):12–176,178–253
for import/Match, approval and selected occurrence, native commands, Enable/Disable, keyboard and speech,
and shared admission/revoke/readback fixtures. The handoff's private recipient fence is qualified by the
native boundaries below. This sheet does not repeat the grant, focus or return-route implementation.

## VB2 row 7 · FilmCraft desktop A/P2a · FC UI and native renderer owners

- App wiring: `apps/filmcraft/src/main.rs` `main` at :343–354 and `app_creator` at :682–687 select the
  renderer. `crates/ui-egui/src/app/gpu.rs` `gpu_present` at :64–96 only registers the texture. Carry the
  original Program Try/clean-frame identity to the painter. Settle at the guarded native cut below.
- Locked egui `c4550042e06a4bb43b2c453464b21e247e295dff`:
  `crates/eframe/src/native/wgpu_integration.rs`:1342–1347,1397–1402 and
  `crates/egui-wgpu/src/winit.rs` `Painter::on_window_resize_state_change`:723–765 own resize toggles.
  `Painter::paint_and_update_textures`:799,823–830,905–908,1072,1102 is the acquire/issue/present cut.
  Implement the production proof there and enforce it before calling into
  wgpu-core `src/present.rs` `Queue::present`:303,333–356, where preparation can submit.
- Locked wgpu/HAL 30.0.1: `wgpu-hal/src/metal/surface.rs` `Surface::acquire_texture`:347–404 captures
  the transaction bit with the native drawable. Retain acquisition-local evidence, or prove continuous
  false with exclusive control of mode changes across acquisition. `wgpu-hal/src/metal/mod.rs`:652–659,
  802–825 carries and consumes the bit. Preserve synchronous status at
  `wgpu/src/backend/wgpu_core.rs` `CoreQueue::present`:2154–2162. Independent QA records native handoff,
  commit, return and separate drawable display acknowledgement. Qualification-only instrumentation belongs
  at the queue insertion/raw issue boundaries in Q:417–425,1689–1718,2069–2080 in
  `wgpu-core/src/device/queue.rs` and the Metal commit/retirement seams in FC3 §§1–3.
- Kit-facing seam: host-only original request and live Session guard. Bind immutable proof to surface
  lifetime, current epoch, acquisition serial and drawable. Acquire outside Session. An untracked write,
  gap, identity mismatch, true or unknown withholds admission before core entry. Fence and discard outside
  Session. For false, compare again under Session through native handoff, commit and synchronous return.
  Good plus matching native handoff and commit is acceptance evidence. Waits for retirement occur outside
  Session. Hold an ordinary route if guarded return cannot be bounded. No retry or alternate present.
  In QA retain whole-allocation origin and creation serial through drain; pending-map removal is insufficient.
- Copy: FC3 §2 specifies mode refusal and the `Revoked` terminal for a separate live Try at R. It supplies
  no literal user-facing string for true/unknown mode. Preserve the existing terminal vocabulary.
Decisive control outside the 24 trials (count). Preserve FC3 §§1–3 attribution. Revoked applies to pending R.

**PK-FC-QUEUE-OBS-r3:121–131**

> QA control outside the matrix. Trigger actual live resize with E current. Independently witness true on the
> acquired texture at Metal capture and bind it to the attempted frame. Require a mode refusal while rights
> are still live, before R can mask a missing check. Record discard. Challenge with a later false layer sample
> while retaining true acquisition evidence in the fixture. Never reconfigure a surface with a live drawable.
> Repeat with unavailable production evidence and a known ordinary capture. A missing QA capture invalidates
> the test. For each refusal require zero E present entries, preparation calls from present, Present commits,
> scheduling waits, private native handoffs, stale presents and displayed E frames through R, fresh ordered
> clean redraw, acknowledgement and drain. Verify a separate clean drawable reaches display. Include a pending
> Try at R for exactly one Revoked by original request ID. If refusal already ended it, forbid a second terminal
> and repeat with R after the admission decision but before terminal resolution, outside locks. Keep the
> ordinary accepted control. Compare observer-absent behavior externally. Report missing internal evidence.
- Held: L-004 A/P2a pending L-049/OD-9 and installed ordinary-call, resize and retirement proof. PR071,
  Apply, speed, web, queue/export and other editors get no qualification from this row.

## VB2 row 8 · EffectCraft A/P1 E04 · EC UI and native backend owners

- Wire `plugins-effectcraft/apps/effectcraft/src/main.rs` `run_desktop`:527–569 and its existing failure
  bridge into the checked painter. `crates/ui-egui/src/panels/viewer/frame.rs` `show_frame`:145–185
  supplies viewer content. Hand the checked identity to the painter; texture registration settles nothing.
- Locked egui `b9770908e0f304896f9658d239a7b29cf8af1564`:
  `crates/eframe/src/native/wgpu_integration.rs`:866–886 and `crates/egui-wgpu/src/winit.rs`
  `Painter::configure_surface`:186–228, creation at :236–255, configure entry sites :426,477,575–577,
  and `Painter::paint_and_update_textures`:611,711–754,877–885,902–918. Fence before Metal layer mutation.
  Cover immediate fallback configure and offscreen capture selection as well as the main path.
- Locked wgpu 30.0.1: add synchronous checked results at `wgpu/src/backend/wgpu_core.rs`
  `CoreSurface::configure`:3975–3985 (native None and completed binding updates) and
  `CoreQueue::present`:2154–2162 (exact Good).
  Carry through dispatch `src/dispatch.rs`:265,609 to `src/api/surface.rs` `Surface::configure`:119–124
  and `src/api/queue.rs` `Queue::present`:377–380. Retain delegating unit paths. Each operation calls
  native once, routes its error once and clears call-local evidence on every exit. Core/HAL locations
  `wgpu-core/src/device/resource.rs`:5330–5412 and `wgpu-core/src/present.rs`:327–375,474–484
  are evidence sources. EC3 calls for no core/HAL code change.
- EC capture gate: `plugins-effectcraft/crates/ui-egui/src/app/screenshot.rs` `admit_screenshot`:110,
  `issue_screenshots`:284 and delivery `drain_completed_screenshots`:206 must respect the ROOT check.
  The timeout/reply-slot paths `timeout_screenshots`:271 and `crates/ui-egui/src/capture.rs`
  `close`:111 and `complete`:121 carry no GPU/reader retirement proof. See EC capture r2:37–45,87–94,
  140–147 and the EC3 amendment. Guard the painter selection independent of those front-end slots.
- Kit-facing seam: existing host-only Try claim and ROOT ordering. Advance a never-reused ROOT
  generation before every configure attempt. Enter unqualified, clear clean proof and preserve protected
  tickets/work. Join call-local proof to request, device, ROOT, surface incarnation and ID and generation.
  Invalidate missing, nested, reused, superseded or unwound evidence. At actual present join the same
  configure to Try ID or clean sequence, frame, acquisition, checked draw and actual submit. Recheck
  under the same order through synchronous Good. First matching private Good settles Ready once for
  scheduling. Clean Good and capture have separate cuts: require current configure proof again at selection,
  no private lease, current ordered clean Good, exact ticket retirement and protected GPU/reader drain.
  A clean receipt cannot retire work. Withdrawal clears the view and retains a completed Try outcome.
- Verbatim copy in EC3: “Present attempted” is the diagnostic for the unchanged wrapper.
  Pending conflicts resolve `Revoked`, `Cancelled`, `Stale` in that order. The signed EC guide wording is:

  > Pending means EffectCraft is preparing your Glow preview. Ready means EffectCraft handed your preview
  > to the display system for scheduling. The verdict names the target and finish. Check the private Glow
  > pane separately. Look for light spreading near a bright edge inside the crop. The picture can look
  > unchanged. If Cancel wins before that handoff, the Try ends without Ready. After that handoff, Cancel
  > clears the current preview state. Ready remains the outcome of the completed Try. Check the current
  > status after clearing. Neither action adds an Undo step.

**PK-EC-PRESENT-STATUS-r3:105–118**

> Start with proved G and clean Good, zero tickets, one protected reader and no live SurfaceTexture.
> Keep ROOT, ID, device, format and size. At G+1 request render attachment plus an unsupported usage bit
> under controlled capabilities. Require UnsupportedUsage at wgpu-core/src/device/surface_config.rs:175–180
> before old presentation removal. Use a returning error sink. Observe one error. The wrapper can cache
> the new usage in the descriptor (wgpu/src/api/surface.rs:148–179). Use only the old valid render attachment.
> In the negative control below the admission guard, acquire anew on the old configuration, draw a clean
> marker, submit and present Good. Offer that fresh receipt as G+1. Repeat with a synthetic private marker
> and matching Try in isolation. Normal admission must block private work before upload.
>
> Release the reader and request capture. Expect zero Ready, clean acknowledgements, selections, copies
> and writes. A generation bump plus unit return would grant false credit. Repeat hiding the native result.
> Same refusal. Recover at G+2 with proved success. Reject both prior receipts. Require a new checked clean
> Good and complete drain for one fresh clean shot. In a separate private control a fresh matching Try
> and Good after proved recovery settle once. Inspect raw pixels separately. No private Undo.

**RV3-PK-EC-PRESENT-STATUS:59–72**

> Deciding fixture. Start with old valid render attachment, same ROOT, device, surface, size and format, no live
> surface texture, zero tickets and one protected reader. Request RENDER_ATTACHMENT plus known COPY_SRC under
> controlled capabilities that omit COPY_SRC. wgpu-core/src/conv.rs:82–91 maps COPY_SRC, and
> wgpu-core/src/device/surface_config.rs:175–180 rejects it before old presentation removal. Require one observed
> UnsupportedUsage on a returning handler. Make a fresh acquisition on the surviving old presentation, using only
> its valid render attachment. Offer a Good labeled with the failed generation below normal admission. On private
> and clean arms expect zero Ready and clean acknowledgements. Drain and ask for a capture. Expect zero selections,
> copies or writes. This also rejects storing ineligible clean credit during drain and opening on retirement.
>
> Independently acquire and offer another old-configuration Good after drain. The same refusals apply with zero
> readers at receipt time. This extra review arm catches gating only while a reader is active. Recover at G+2 with
> observed native success, refuse both failed-generation receipts and demand new matching Good. Separate private
> and clean recovery arms give one Ready and one permitted shot respectively. The latter also needs exact ticket
> retirement and GPU and reader drain. Check raw pixels separately. No private Undo.
- Held: EC A/P1, L-004/048 and installed L-049/OD-9, owner capture scope and the EC review's L-053
  custody cross-reference. Keep independent appearance and timing tests. No FC/PC present changes in row 8.

## VB2 row 9 · B-validity r3 within integrated N4 · kit and native owners

Host-only contract from B3 §§3 and N4 and the integrated VB1 N4 note. Carry the actually used epoch and
qualified implementation/backend/numeric mode in existing ordered producer ancestry across readback,
copies and descendants. Immutable data can outlive eligibility. Recheck original authority, attempt,
backing, binding generation, cancellation and complete actual emissions at each guarded use. Serialize
effective epoch retirement with commitment at that same guard. Permanently retire affected attempts
and dependent pending uses when retirement wins; withdraw stale provisional display, preserve authored
adoption and committed effects. Restart only from scratch under fresh authorization and qualified route.
The early CPU control selects its independently qualified plan before affected GPU work. A shared
affected lookup, including a miss or a join, is outside N4. Keep those intermediates private and leave
native-only caches intact. Kit owns the common checked-use and retirement invariant; app owners supply
authentic emissions, native epoch changes and terminal cuts. No signed Rust trait/crate path, new public
SDK call, permission, second ticket or independent ancestry list.

| Owner | Pinned entry points and implementation delta |
|---|---|
| EC | `plugins-effectcraft/crates/gpu/src/context.rs` `map_for_read`:2518–2529 and `crates/gpu/src/readback.rs` `finish_map`:142–162, `Ticket::complete`:369–376 and `Readbacks::retire`:278 establish the readback/retirement seam. Bind GPU provenance to the completed descendant and register actual epoch retirement before consumers can commit, beyond pending map cancellation. `crates/ui-egui/src/frames.rs` `render_job`:2365,2375–2430 and `carry_disk`:1480,1515 plus `crates/render/src/pipeline.rs` `active_accel`:615, `effect_space_stack`:812–815 and `run_effect_stack`:822,919–966 and `crates/render/src/accel.rs`:193–209 are the CPU/acceleration and shortcut cuts. Classify affected branches before hits or links and bring inherited ancestry to final viewer handoff and independently qualified writer. |
| FC | `plugins-filmcraft/crates/render/src/lib.rs` `item_layer_ex`:598,632–650, `media_frame`:714–718 and `base_layer`:761–778 require actual observed PTS and occurrence. `crates/export/src/pipeline.rs` `frame`:288,296–345 is the GPU-decline/CPU branch; propagate ancestry and reject late fallback credit. `crates/export/src/job.rs` `render_batch`:125–141 and `step`:580,685–706 plus `crates/export/src/encoders.rs` `encode`:438–462 and `prepare_ahead`:476,485 are affected Ahead and fast-path cuts. Guard before writer preparation and actual qualified output; no queue entitlement. |
| PC | `plugins-photocraft/crates/doc/src/lib.rs` smart `surface`:877–884, `crates/format/src/convert.rs` `layer_m`:126,184–188 and `layer_with`:509,584–601, `crates/engine-core/src/cmd/smart_cmds/placing.rs` `layers_to_smart`:323,343–348 and `crates/compose/src/render.rs` `render_tile`:65,73–80 and `render_tiled_with_alloc`:113,157 are protected appearance and render shortcuts. Block affected reused derivatives before adoption, persistence or warm reads. Use the terminal guard at the eventual qualified native adoption/output, preserving separately adopted authored raster content. This row conveys no PC GPU or smart-filter release credit. |
| Kit | Add the internal checked-attempt/producer association at the new contract seam and wire it with the EC adapter in one unit. Neither the vote nor the verification reports locate an implemented kit owner for N4 at `7c9c70be34e1`. Keep the source of epoch/commit facts in the editors. |

Copy: B3 uses the terminal `Revoked` in its distinct authority-only arm at :418. It does not supply literal
user-facing copy for N4 epoch/profile refusal. Do not relabel retirement as a grant revocation.

**PK-B-VALIDITY-r3:523–529**

> | N4 · Completed CPU descendant | Admit genuine GPU work at epoch E; complete readback, form the checked CPU descendant, keep another dependent handoff pending, and pause after ordinary validation before actual publication. Retire E, rebuild the identical profile at E′, release the old callback. Keep the request, source, revision, matching pixels and grants fixed. Both pending uses refuse, zero old publications (count), sentinel unchanged and stale provisional display withdrawn. **Refused.** Mac impact:36–43, PK-VAL:71–79 and FP1C-FOUND-N4:130–156. | Profile-only, CPU storage, complete-emission-only and check-before-commit gates admit the stale result. |
>
> RV2 count remains three refused and one same. The additional N4 counterexample is separate. For the N4 reverse
> order, arrange for publication to own the real ordered operation before reset contends. Record one committed
> output (count), preserve it and refuse the pending sibling. If retirement commits first, the old callback
> cannot publish even after a successful earlier comparison. Use barriers at real seams and check actual
> effects, including a write followed by refusal. A reset request by itself supplies no retirement evidence.

Reserve Revoked for the separate authority arm. Positive controls choose a prequalified CPU route
before affected work or start a freshly authorized execution
after retirement. Missing required emission cold or warm must refuse before writer preparation. A
write followed by refusal, a cached validity verdict or blanket refusal fails the paired controls.
Do not import a later writer test into bucket A. An installed owner must demonstrate any future GPU route.

Held: L-031, L-032, L-022, L-004 and L-061 proof, later reusable/persisted results (K-16/new vote;
OD-18 for saved results without the exact build), FC queue, PC adoption and protected persistence follow
their own gates. Keep A CPU-only and fresh, and L-049/OD-9 in force.

## VB2 row 10 · G03 · register integrator

Apply the voted markdown delta from REG:15–27 to `w5/PK-REG-FIX/PK-REG-FIX-final.md` r1 lines 54 and 179
and add the integrated D40 digest entry. Carry the rendered G03 text when generating the register. Keep
R40-01, aliases R40b-04, R40b-05 and D40r2-03 (count 3), all other rows, grades and member checks.
Count 342 active rows (426 − 84). This is a documentary operation for the integrator, with no kit API,
new runtime state, new editor patch or refusal literal. Preserve the historical “can hit” check only
for separately qualified later reuse.

| Evidence owner | Source binding and deciding control already linked by G03 |
|---|---|
| EC | Same-size/stamp proxy or LUT with changed used content. Acquire one immutable captured backing for both root and decode/parse. An external locator rewrite alone leaves eligible frozen A. |
| FC | `plugins-filmcraft/crates/engine/src/relink.rs` `identity_of_reader`:69–78 is a locator heuristic. In REG's 3 MiB fixture, change image-bearing bytes in unsampled [1,048,576, 2,097,152), confirm an independently decoded changed pixel. The locator may match. |
| PC | Binding-generation and ordered handoff invariant applies at the separately qualified recipient. REG assigns no PC-specific code cut. Retain the existing member check and gate. |

Check the register delta, effective aliases, grades and active count. These existing runtime fixtures
stay with their original owners. No runtime copy change. Live following and reuse remain later-only.
L-049/OD-9 still applies.

**PK-REG-FIX-r2:47–54**

>
> | Fixture and ordering | Expected result | Wrong implementation exposed |
> |---|---|---|
> | Stable control. Import A, decode its immutable lease, leave binding and rights alone. | Matching actual output and all live checks allow one guarded handoff. | Always refuse. |
> | Equal hints, changed middle. Explicitly import B as replacement. | Root B independently. Require the changed witness. On commit reject pending A and require fresh B work. | Trust the stat or sampled ends. |
> | Rewrite mid-acquisition or append while copying. | Require a coordinated stable complete version or refuse. Never install a mixed capture, even with a hash. Failed B leaves committed A subject to its original checks. No silent fallback for B. | Hash a torn copy or switch on staging. |
> | Rename B over the external path immediately before publication, without editor replacement. | Frozen A may finish from its original leases if still eligible. Revoke or cancel first and it must fail. | Reopen the path, switch to B or treat a lease as authority. |
> | **N4 equal-root counterexample.** Pause A after preparation. Commit explicit byte-identical B first, keeping revision, interpretation, metadata, grant and recipient equal. Resume A. | B advances source generation and invalidates dependencies and parents. Reject A at the guarded comparison. No stale handoff, success or destination change. Clear the ineligible view and retire private work. Only fresh B work may proceed. | Compare root plus revision alone, refresh the ticket or check only before the pause. |

**RV-PK-REG-FIX-r2:70–70 · test cell**

> Pause after preparation and after enqueue, then reverse the winner. Observe binding generation, real recipient pixels, clear and retirement, no stale publish, and zero affected shared lookup attempts. Try failed B, external-only rename with and without revoke, and a different same-hint backing. Run native-switch controls only on a separately qualified writer.

## VB2 row 11 · C/P5 and private kit #75 · native writers and kit store

Use PK-HANDOFF-WRITER-CUSTODY:66–106 for the shared state machine, typed results and delivery.
Updated locators in PK-HANDOFF-WRITER-CUSTODY-r2 (`8906e2f0e5a4ba4e`) are 68–117.
Apply W3:89–105 at send and receipt. Match current B or the scoped diagnostic record under its fence.
A proven switch with failed association permits only the eligible unconfirmed diagnostic.
A lost switch permits only matching Unknown. Neither releases the fence or enables success.
Definite refusal uses its own invocation record and unchanged publication position, even before B exists.
For #75 see custody:148–166 (r2:161–182). VB3 V3-6 selects the exhaustion-refusing trial with typed
failure twins. Keep saturation as uncredited pin history. Unknown writer behavior defers scoring.
Private #75 stays held.

**Pin map.** Paths in each cell are relative to the named repository. Ordinals are W3's review locators.

| Owner / ordinals | Pinned files and symbols | Change or hold |
|---|---|---|
| Kit 01–03, #75 | `plugins-craft-extensions/crates/ext-store/src/store.rs` `install_zip`, `install_file`, `install_staged`:141–215; `lock`, `update`, `save`:111–137; `uninstall`, `set_enabled`, `set_active_theme`:219,236,256; `crates/ext-store/src/unpack.rs` `unpack_into`:88,148–164 and `crates/ext-store/src/reader.rs` `state`:43–66. Existing shared atomic helper locator at W3:318. | Hold archive emission/package promotion. Route **private** state through strict F and propagate the typed result from save through update to native caller. Observe exact B identity/cause and C with equal logical membership and distinct generations on independent restart. Keep raw state readers out of activation; no approval or activation from uncertainty. |
| EC 04–07 | `plugins-effectcraft/crates/export/src/out.rs` `create`:19–26; `crates/export/src/pipeline.rs`:1006–1007,1119–1120 (`create`, `write_log` path); `crates/engine/src/cmd/timeline/staging.rs` `commit`:38–84; `crates/engine/src/output_guard.rs` `write_output`:895–911; `crates/engine/src/settings/config.rs` `atomic_write`, `atomic_write_with`:215–235 and `crates/engine/src/services.rs` `write_file`:137–138. | Redirect eligible encoders/services to F stages or T members. Hold existing per-movie rename loop. Fresh root only with checked membership of both outputs, sidecar and COUT v2. Carry typed result to queue, pre-render, timeline, project and service receivers before Done, follow-up or control success. |
| EC 08–10 | `crates/render/src/disk_cache.rs` `write_format`:1122,1143, `link_frame`:1505,1516–1539; `crates/media/src/localize.rs` `copy_file`:564,582–602; `crates/media/src/pool.rs` `conform`, `write_conformed`:1050–1058,1080–1090. | Private cache/conform writes remain private; named promotion starts a new F request with isolated copy. Hold localization payload plus record for T. W3:325 also cites `crates/media/src/stream.rs`:341; that pin line writes a tempfile in an MJPEG test. No production streaming writer is established by that citation. |
| FC 11–15,18 | `plugins-filmcraft/crates/export/src/output.rs` `Out::create`, `create_path`, `finish_path`:27–65, `write_output`:93–113; `crates/engine/src/export_tools.rs` `write_sidecar`:509,539, `spawn_export`:545,558–561; `crates/format/src/atomic.rs` `atomic_write`:48–76, `atomic_write_no_follow`:90–118, `create_new_with` and `publish_claimed`:166–216, `sync_file` and `sync_dir`:223–251. | Stage qualified independent files, no-clobber for new outputs, preserve no-follow and carry actual parent result to export/project/state callers. Hold coupled multitrack/sidecar/sequence/project sets and browser. Suffix failure gets no saved, export-success or proxy adoption. |
| FC 16–17 | `crates/engine/src/autosave.rs` `flush`:988–1000, `drain_events`:1013–1014; `crates/format/src/project_folder/checkpoint.rs` `write`:80,92–103; `crates/engine/src/previews.rs` `move_to`:243,256, `render`:638,709, `render_audio`:752,833; `crates/engine/src/transcript_long.rs` `save_part`:338,348–353. | F sealed journal snapshot only after qualification; no append, timeout checkpoint, recovery promise or adoption on a diagnostic. Private previews/cache stay private. Separately qualify F promotion, hold manifest/chunks for T. |
| PC 19,28 | `plugins-photocraft/crates/format/src/atomic.rs` `sync_dir`:173–176, `sync_file`:274–289 and `publish_with`:506,569,611–641; `crates/ui-egui/src/menus/view_cmds/dialogs.rs` `save_a_copy`, `write_copy`:2465–2522; `crates/ui-egui/src/app/files.rs` `replay_save`:503,533–538, `write_document`:605,624–628, `saved`:677, `write_answered_save`:797–817; `crates/ui-egui/src/jobs_ui.rs` `finish_save`:554–566; `apps/photocraft/src/services.rs` `save_through`:183,191–219. | Route F after last metadata change. Branch before status, detach, warnings, recording, journal or prompt release at direct and wrapper paths. Stop replay on uncertainty. Carry result through answered options and background finish; a parked dialog or job is pending. Independently qualify CLI/batch, bridge, PSD and other callers. |
| PC 20–22,24 | `crates/format/src/noreplace.rs` `write_noreplace_with_sync`:61–75 and `finish_publication`:158–165; `crates/automation/src/workspace.rs` `write_stream`:203,237–262, `rename_in`:454–460, `ExportSequence::write`:982–992; `crates/format/src/autosave.rs`:269–292. | Use independent qualified F with no fallback and preserve capability scope. Hold member-wise sequence and coupled recovery; standalone sidecar needs its own result. Keep batch and actual bridge receipt typed. |
| PC 23,25–27 | `crates/format/src/store.rs` `save_recovery_dir`:1256,1294 plus pinned `plugins-craft-libs/crates/pcraft-bundle/src/lib.rs`:394–404,438–458 (W3); `crates/engine-core/src/cmd/print_cmds.rs` `install_package`:1673–1687; `crates/raster/src/scratch_file.rs` `create`, `write`:124–154; `crates/ui-egui/src/lib.rs`:41–42. | Hold bundles and print for fresh T, reject existing destinations or failed locks. Scratch stays private. Windows claims supply no Mac qualification. |

**Verbatim copy** from W3:93–97,199–209,256–270,352–359,425–441. Keep operation, destination and attributable
cause in the report as specified. “Approval revoked. File not published.” belongs to the pre-switch host
Off event. “Export outcome unknown. Check the destination before exporting again.” is for an identifiable
export with unknown switch. “File created. Durability confirmed.” / “File replaced. Durability confirmed.”
are live confirmed outcomes. PC Copy EIO reports “Copy created. Durability unconfirmed.” or
“Copy replaced. Durability unconfirmed.” plus destination and parent EIO. Lost parent return after
proved switch uses “Parent sync result unavailable.” The association-specific cause is
“association unavailable”. W3 specifies no generic late-reply or per-volume refusal literal.

**PK-WRITER-CUSTODY-DESIGN-r3:428–441**

> **EIO fixture.** Start authorized desktop Copy on a qualified isolated tuple. Exercise absence and approved
> replacement separately. One successful stage Full, one successful switch, one failed pinned parent Full
> (EIO), zero fallback calls. Associate under custody. Independently reopen complete B. Require exactly one
> current “Copy created. Durability unconfirmed.” or “Copy replaced. Durability unconfirmed.” with destination
> and parent EIO at the actual caller. Count one terminal status, zero “Saved a copy”, detach, success warnings,
> action steps, journal appends or success replies. Keep the source unchanged. Repeat through replay and
> answered options. On unknown rename report outcome unknown without claiming creation. Cancel before report
> gives zero dependent reports. With confirmed parent and live request consume each promised effect once.
>
> **TIME fixture.** Same calls and visible B. Expiry first retires all uncommitted delivery. Keep custody
> until EIO association even with no waiter. Zero dependent reports and actions. Reconnect can only query
> authorized history. With only a declared test observer detached, the independent live Copy caller instead
> gets exactly the EIO report above. A timer cannot manufacture a lost return. A genuinely lost parent return
> after known switch yields PublishedUnconfirmed with “Parent sync result unavailable.” for a live caller.

**RV3-PK-WRITER-CUSTODY-DESIGN:53–53 · test cell**

> Parent EIO in real PC Copy, replay and answered options, including background completion. Retain the cause through the transport and reject generic success or definite nonpublication. Delay checked send across expiry and equal replacement, with confirmed and observer-only controls.

**Additional live recipient control (PC adapter and QA, C/P5).** Start desktop Copy in document A.
After publication and pinned parent EIO, pause after checked send and before local receipt. Activate
another open document. Keep both documents open, B current and A’s original invocation and receiver live
and authorized. Resume receipt. Only A’s original caller gets one typed PublishedUnconfirmed report
with the applicable text above, original destination and parent EIO. Check the newly active document
separately. It gets no report, no pending-state change and no success effect. Apply the EIO exclusions
above to A as well. Repeat for creation and approved replacement.

Run per-route and per-volume with exclusive-writer and independent-reader controls before qualification.

**Held.** L-049/OD-9 and exact installed tuple plus authority; OD-21 recovery policy remains separately
gated. ASI.visible, ASI.custody and ASI.interrupt proofs remain due. C/P5 only and private #75 only;
no claim of Mac isolation or Full support yet. Keep remote/provider mounts, unsupported calls, new unproved
hierarchies, package emission/activation, grouped FC/PC writes, browser, and positive restart receipts held.

## Work order and remaining decisions

1. Record row 10 independently. The integrator applies the exact G03 text delta, retaining the held
   later-live and reuse scopes. It has no code dependency.
2. When authorized, implement the row 9 internal attempt/ancestry and checked-use ordering with the
   kit and EC together; establish owner evidence and classify affected paths before enabling any first
   recipient. Bring the shared contract to the FC and PC cuts in their adapters.
3. In parallel with those native cut changes, prepare row 8's synchronous result/configure seams for
   EC and row 7's acquisition proof for FC. EC is the first integration. The two renderer versions
   are independently pinned. Before any real Try, pair each present branch with the original owner
   and existing editor-routes acceptance tests. Sequence FC ordinary verification after its production
   fence and EC Ready/capture verification after the checked configure result and exact status join.
4. When authorized, follow PK-HANDOFF-WRITER-CUSTODY:171–193 (r2:184–208) subject to V3-6 above.
   EC supplies the first P5 trial. PC Copy can wire in parallel. Private kit #75 qualifies independently.
   Wire each separately qualified writer to row 9's live-use/provenance rule before accepting any dependent
   success. Retain C/P5 and tuple qualification; a first private picture supplies no durable writer credit.
   If applying the separate FC caption-picker work (VB2 row 20), that guards dispatch while row 11 guards
   publication and recipient outcome. The Archbox and editor verifiers carry this dependency.

**Authority and remaining checks.** L-049/OD-9 holds installed experiments and signed measurements.
EC capture scope is also open. L-053 is cited in inherited review material; the pinned register entry
at LIMITS:120 is signal portability, so the lead should reconcile the separate custody locator while
keeping ASI.custody and ASI.interrupt attached directly. Confirm the maintained wrapper's complete
configure/mode coverage, the implementation home for new kit-internal ordering, writer exclusion and
real barrier results on offered tuples, and the row 11 EC production-stream target. Rows 7 and 9
supply typed/internal refusal outcomes where indicated; neither signs a new literal for the decisive
refusal. Installed credit, execution and publishing remain outside this handoff.

---
r2 · PK-HANDOFF-EDITS-APPLY · 15 December 2026 · GPT-6.3 Astra Medium.
Original attribution above. Inputs and exact change locations are in the sibling packet final.
Base and review under w5/<packet>/<packet>-final.md, SHA-256 prefixes below.
PK-HANDOFF-ADAPTERS 1575c6e2e45a826b · RV-PK-HANDOFF-ADAPTERS 2ce617eba2d52f7d.
cur/VB2-a908d0dcc1f6d2d8.md a908d0dcc1f6d2d8 · cur/VB3-vote-batch-3.md a6e8f7376e9f3558.

r3 · PK-HANDOFF-EDITS-APPLY-r2 · 15 December 2026 · GPT-6.3 Astra Medium.
See the sibling r3 packet final for inputs and changes. The r2 footer refers to the original packet.
