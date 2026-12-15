# R06b · Independent recheck of the EffectCraft chapter (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task R06b (Sol 6.2 High, Archbox), returned 07:53 UTC. Independent
> recheck of [D06 revision 2](D06-effectcraft-r2.md). All 45 sampled anchors opened; the rebuttal holds; eight more
> output paths need coverage; older builds can still overwrite matching autosave slots. Verdict: revise sections 0 to
> 8 and 10 to 14; section 9 blocked on measurements. Checked on receipt: no private paths, line lengths, links.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R06b · EffectCraft pin 212e73e0a0af, craft-libs pin 51a9d4eea55d.
Chapter SHA-256 943fbabb755165c949b06629f6bcf46380f0ea82848910cab31ecaf02a39fdec.
independent review; source reading only. Pins and checksum matched. Forecasts are estimates from source.
Counts and calculations are marked arithmetic. No build, renderer, guest or test ran.

## Verdict

| D06 section | Verdict and deciding change |
|---|---|
| 0 · Summary | **Revise.** Limit identity and cutover claims to the observed source. |
| 1 · Pin | **Revise.** Correct the one-shot cache list, sample fingerprint and headless route scope. |
| 2 · Present path | **Revise.** Separate default startup, explicit loading and live bridging. List removal callers. |
| 3 · Consumers | **Revise.** Add the missing sinks below, split R11, and specify store and publish boundaries. |
| 4 · Peer stages | **Revise.** Repair F-A2's peer calibration and separate self-prefix from peer-content tests. |
| 5 · Decoded identity | **Revise.** Strict reads bypass nominal lookup and bind a proved rendition before conversion. |
| 6 · Settlement | **Revise.** Define the export transaction and check authority again at the real consumer hand-off. |
| 7 · Placement | **Revise.** Use one typed resolver and one persistence classifier for every envelope. |
| 8 · Cutover | **Revise.** Define mixed-file refusal and recovery/rollback for each shipped build and profile. |
| 9 · GPU | **Blocked.** Run a mixed resident/nonresident route fixture and the signed placement experiment. |
| 10 · Patches | **Revise.** Move the closure/refusal gate ahead of S1 and any private rendering. |
| 11 · Native fixes | **Revise.** Tighten recovery, re-solve, pre-render and retry fixtures. |
| 12 · Limits | **Revise.** Distinguish policy exclusions, planned host work and missing semantic inputs. |
| 13 · R06 response | **Revise.** Mark the incomplete responses partial. |
| 14 · Investigations | **Revise.** Record clock and hash answers. Obtain an owner decision for S1. |

## Citation audit

I opened 45 distinct anchors (arithmetic), including every R26–R29 and N1–N5 anchor and the rebuttal references.
Every sampled file and line exists. D06 numbers below identify draft lines. The mismatches concern claim scope.

- D06 line 32: the filter starts at plugins-effectcraft/crates/render/src/pipeline.rs:913. The unresolved ID becomes
  None at plugins-effectcraft/crates/render/src/pipeline.rs:914. The revised anchor is still a line early.
- D06 lines 42–45: the sample fingerprint also folds comp geometry and ancestor transforms for post-effect
  comp-space sampling. Use plugins-effectcraft/crates/expr/src/sample.rs:47 and
  plugins-effectcraft/crates/expr/src/sample.rs:51. R7's “default options” misses the explicit motion-blur off at
  plugins-effectcraft/crates/expr/src/sample.rs:90.
- D06 lines 46–48, 156–158 and 190–191: R14's isolation anchor exists, but its renderer is fresh.
  plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:42 creates it and :43–45 attach expressions and the
  accelerator. The session cache assignment is at plugins-effectcraft/crates/engine/src/session/render.rs:18.
  Remove layered PSD and EXR from R24. Qualify the full and solo renders independently.
- D06 lines 146–149: plugins-effectcraft/crates/engine/src/cmd/proxy.rs:199 supports Create Proxy only.
  Pre-render queues ImportAndReplace at plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:995.
  The live substitutions are at plugins-effectcraft/crates/engine/src/render_queue.rs:958 and :970–972.
- D06 lines 196–201: backend :277 and :338 show headless rendering. For the write and live bridge use
  plugins-effectcraft/crates/automation/src/backend.rs:341 and :345–351. “Drops every legacy group and succeeds”
  applies to unresolved enabled groups on default startup, subject to ordinary render errors. An already
  registered group can run. The stack lookup is plugins-effectcraft/crates/render/src/pipeline.rs:914.
- R27's anchor is right. Use plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1012, :1023 and :1039 for
  format selection, live project and actual write. It exports the work area anew. File extension can choose
  a supported sequence or audio format. See plugins-effectcraft/crates/project/src/render_queue.rs:368 for the span.
- R28's anchors identify the **tracks** key. Solve settings have a separate key, and a consumer can read the saved
  solve without comparing the current frame key. Use plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:176
  and :495–499. Roto uses a distinct input key at plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:81.
- R29's command anchor is right. The mapping loss occurs at plugins-effectcraft/crates/aep/src/export/effects.rs:333
  and refusal at plugins-effectcraft/crates/aep/src/export.rs:113. The command offers dry-run and allows deliberate
  lossy export. It is an engine command, also on headless dispatch where allowed, independent of guest execution.
- D06 line 387: the cited autosave code proves current rotation and sentinel replacement. It cannot establish any
  versioned name. Files are overwritten and stale slots removed at
  plugins-effectcraft/crates/engine/src/settings/autosave.rs:182. Sentinel removal is at :267–268.
- D06 line 393: plugins-effectcraft/crates/gpu/src/effects.rs:179 enables resident-only mode. Its selection is
  plugins-effectcraft/crates/gpu/src/walk.rs:385–391, and the actual decline is at
  plugins-effectcraft/crates/gpu/src/effects.rs:212–216. The unqualified mixed-stack cost needs that distinction.

### Sample register

| Draft | Sampled source |
|---|---|
| 32 | plugins-effectcraft/crates/render/src/pipeline.rs:913 |
| 34 | plugins-effectcraft/crates/export/src/encode.rs:396 |
| 35 | plugins-effectcraft/crates/gpu/src/yuv.rs:80 |
| 44 | plugins-effectcraft/crates/expr/src/sample.rs:34 |
| 47 | plugins-effectcraft/crates/engine/src/session/render.rs:15 |
| 51 | plugins-effectcraft/crates/plugin/src/wasm.rs:141 |
| 56 | plugins-effectcraft/crates/engine/src/render_queue.rs:768 |
| 65 | plugins-effectcraft/apps/effectcraft-cli/src/main.rs:14 |
| 66 | plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1016 |
| 67 | plugins-effectcraft/crates/automation/src/backend.rs:341 |
| 75 | plugins-effectcraft/crates/host/src/lib.rs:102 |
| 75 | plugins-effectcraft/crates/effects/src/lib.rs:806 |
| 81 | plugins-effectcraft/crates/plugin/src/wasm.rs:119 |
| 101 | plugins-effectcraft/crates/render/src/disk_cache.rs:2047 |
| 147 | plugins-effectcraft/crates/engine/src/cmd/proxy.rs:199 |
| 157 | plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50 |
| 172 | plugins-effectcraft/crates/ui-egui/src/frames.rs:1388 |
| 198 | plugins-effectcraft/apps/effectcraft-cli/src/main.rs:528 |
| 199 | plugins-effectcraft/crates/automation/src/backend.rs:277 |
| 200 | plugins-effectcraft/crates/automation/src/backend.rs:338 |
| 203 | plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009 |
| 206 | plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:101 |
| 207 | plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:121 |
| 210 | plugins-effectcraft/crates/engine/src/cmd/aep.rs:104 |
| 220 | plugins-effectcraft/crates/effects/src/plugin.rs:665 |
| 267 | plugins-effectcraft/crates/render/src/tests/time.rs:168 |
| 291 | plugins-effectcraft/crates/media/src/craft_source.rs:2060 |
| 315 | plugins-effectcraft/Cargo.toml:104 |
| 328 | plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/panel.rs:229 |
| 336 | plugins-effectcraft/crates/project/src/props.rs:261 |
| 387 | plugins-effectcraft/crates/engine/src/settings/autosave.rs:242 |
| 393 | plugins-effectcraft/crates/gpu/src/effects.rs:179 |
| 473 | plugins-effectcraft/crates/gpu/src/walk.rs:358 |
| 490 | plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:57 |
| 491 | plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:71 |
| 492 | plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:199 |
| 498 | plugins-effectcraft/crates/engine/src/settings/autosave.rs:107 |
| 499 | plugins-effectcraft/crates/engine/src/settings/autosave.rs:144 |
| 500 | plugins-effectcraft/crates/engine/src/settings/autosave.rs:197 |
| 506 | plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:160 |
| 507 | plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:405 |
| 508 | plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:556 |
| 512 | plugins-effectcraft/crates/engine/src/render_queue.rs:953 |
| 515 | plugins-effectcraft/crates/export/src/out.rs:26 |
| 516 | plugins-effectcraft/crates/export/src/lib.rs:388 |

## CLI and MCP rebuttal

**Revision 2 wins on the writers.** CLI render-frame calls render_to_file at
plugins-effectcraft/apps/effectcraft-cli/src/main.rs:865. The backend renders RGBA, encodes PNG and writes or returns
it at plugins-effectcraft/crates/automation/src/backend.rs:332–343. CLI render rejects the window bridge at
plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1018, adds an item for the requested output at :1097, or uses
the existing queue with --queue, starts it at :1109 and returns failures at :1161. Movies reach the encoder at
plugins-effectcraft/crates/export/src/lib.rs:317–325.

Stock headless startup makes a wired session without running the desktop's loader calls. Compare
plugins-effectcraft/crates/host/src/lib.rs:111 and :136 with plugins-effectcraft/apps/effectcraft/src/main.rs:583,
:586 and :590. The CLI/MCP startup call is plugins-effectcraft/apps/effectcraft-cli/src/main.rs:528.
Plain MCP can route to a live desktop with its populated registry, and CLI render-frame supports that bridge.
See plugins-effectcraft/apps/effectcraft-cli/src/main.rs:492 and :968 and
plugins-effectcraft/crates/automation/src/backend.rs:116–120. Headless command dispatch can load a plug-in
explicitly where the caller's policy permits it. The load and path-policy points are
plugins-effectcraft/crates/engine/src/cmd/effect.rs:37–57 and plugins-effectcraft/crates/automation/src/confine.rs:108.
Distinguish a fresh default render from a long-lived command session and from a bridge.

## Independent output census

| Boundary | Route, coverage and hand-off |
|---|---|
| Viewer and RAM preview | R4/R5. CPU/GPU frames, layer panels, locked panes, cached frames and stand-ins. |
| Disk cache | R5, R19, R20, R24. Desktop lookup, insertion, delayed persistence, re-key and layer cache are distinct. |
| Remote viewer | R6. Browser frame reply **and** disk writes, detailed below. |
| Thumbnails, scopes, snapshots | R1–R3. Source and comp thumbnails, scope renders and historical captures. |
| Templates | R16. Home thumbnail cache, user poster/thumbnail, Essential Graphics poster and embedded media. |
| Expressions and derived edits | R7–R9, R17/R18/R23/R28. Peer reads, tracing, tracks, Roto, puppet and fill. |
| Save Frame | R10. Direct PNG and separate queue frame branch. |
| Copy Frame | R10. RGBA event to the actual OS clipboard. plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:7 |
| Proxy and Pre-render | R11/R21. New or existing proxy, proxy substitution and ImportAndReplace. |
| Render queue | R12/R13/R25. H.264, HEVC, AV1, ProRes, raw QuickTime, WebM, GIF, PNG/JPEG/TIFF/EXR/Targa sequences. |
| Queue sound | WAV/AIFF only, audio mux in supported movies. plugins-effectcraft/crates/export/src/lib.rs:317–325 |
| Save Current Preview | R27. Independent synchronous work-area job. No shared run caches passed to the export job. |
| Layered raster | R14. PSD and EXR write separately, each with composite plus isolated results. |
| Structural export | R15/R29. Lottie JSON and dotLottie can package source bitmaps. AEP has a native loss report. |
| Project transport | JSON, XML and template packs. Collect Files copies referenced media for Watch Folder. |
| Control and automation | R22/R26. PNG to file/reply, screenshots, CLI movie/frame/queue, MCP previews and sheets. |
| Offload and web publish | R23. Worker files become web downloads, potentially via a ZIP. |
| Crash recovery | Recovery opens a document path via file.open. The regular viewer provides the picture. |

Queue formats are listed at plugins-effectcraft/crates/project/src/render_queue.rs:517–565.
Audio-only export runs outside the video walk. Decide eligibility by the requested audio closure and its dependencies.
Native audio uses an effect allowlist at
plugins-effectcraft/crates/render/src/audio.rs:85. Structural/source hand-offs include Lottie's asset read at
plugins-effectcraft/crates/engine/src/cmd/lottie.rs:15–24, Collect Files' media copy and project write at
plugins-effectcraft/crates/engine/src/cmd/file_more.rs:492–507, and browser output at
plugins-effectcraft/apps/effectcraft-web/src/files.rs:194–212. Crash recovery enters ordinary file.open at
plugins-effectcraft/crates/ui-egui/src/panels/settings.rs:1376–1379. The restored viewer follows normal R4/R5.

### Beyond R29 and splits the chapter needs

- **Timeline interchange with picture sidecars.** FCP7 XML (the Premiere entry), FCPXML, OTIO, EDL, AAF and OMF
  share file.exportTimeline. The default plans unsupported layers, and an effects group qualifies. It starts
  separate isolated ProRes 4444 jobs (no sidecar audio), then writes the timeline. Failed renders can become
  warnings while the timeline and other sidecars still publish. A late rename or timeline write can leave a
  partial set. Gate the structural output and every sidecar together, including the “no pre-render” branch.
  plugins-effectcraft/crates/interchange/src/lib.rs:70
  plugins-effectcraft/crates/interchange/src/export.rs:126
  plugins-effectcraft/crates/engine/src/cmd/timeline.rs:132, :214 and :254–267
  plugins-effectcraft/crates/engine/src/cmd/timeline/staging.rs:82–83
- **Watch Folder.** Child session shares host services and the process-wide effect registry, opens a project and
  renders its queue, then writes status. Gate this entry at open/render and propagate a named refusal to status.
  plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:57–74 and :88–101
- **MCP contact sheets.** A distinct multi-time compositor reissues frame calls, then returns inline PNG or
  writes its own PNG headlessly. A live bridge can supply inline sheet cells. Pin one snapshot and consumer
  identity across cells and recheck all dependencies at sheet publication.
  plugins-effectcraft/crates/automation/src/tools.rs:478–517
  plugins-effectcraft/crates/automation/src/backend.rs:281–287 and :296–322
- **Queue Pre-render substitution.** ImportAndReplace bakes to ordinary footage and rewires live uses. Attach
  provenance or refuse the action, even if N4 already guards Set Proxy. Check replacement as a live edit.
  plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:982–995
  plugins-effectcraft/crates/engine/src/render_queue.rs:945–975
- **Web worker disk writes.** R6 cites the frame-write branch but describes reply caching only. There are
  independent frame and layer puts plus layer prefetch. Refuse both insertion paths and affected cached hits.
  plugins-effectcraft/apps/effectcraft-web/src/frames.rs:473–485 and :489–512
- **Playback and scrub audio, source conformance.** Device hand-offs and the WAV/AIFF/mux branches need entries.
  Conformed audio holds decoded source samples, keyed by file identity and rate. Audio visualizers and expressions
  can feed sound into a picture dependency, so source-scope labels apply to the actual read.
  plugins-effectcraft/crates/ui-egui/src/app/playback.rs:73 and :100–118
  plugins-effectcraft/crates/media/src/pool.rs:1017 and :1058
- **Content-aware fill files.** R18 calls out the edit. The job also stores PNGs while running. Treat a nested
  comp as a driver input and guard the PNG set and adopted layer. The outer masked read can enter a nested comp.
  plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:113–116 and :464–474
- **Blender solve export.** It writes derived camera data into a script, with a source-media reference. No raster
  is rendered here. R28 still has to gate this saved-result consumer and camera creation on current provenance.
  plugins-effectcraft/crates/engine/src/cmd/blender.rs:77–90 and :120–132
- **Legacy helper exchange.** Frames and peer/input callbacks cross the process boundary through an exchange
  file. Treat this as a host hand-off until removal, and check removal separately from the video helper.
  plugins-effectcraft/crates/helper-host/src/client.rs:528–542 and :581–598

Source-only writes also include extracted vector PNGs and imported Lottie bitmaps.
plugins-effectcraft/crates/engine/src/cmd/create.rs:252 and plugins-effectcraft/crates/engine/src/cmd/lottie.rs:37
A screenshot crop may omit an on-screen badge. Carry state into replies and label or refuse stale file crops.
The hand-off is plugins-effectcraft/crates/ui-egui/src/app/screenshot.rs:260. This census is open-ended.

## Cutover walk

Fixture: one comp with enabled legacy L and enabled craft: effect C. Inject C before creation is available.
Preserve opaque payloads and authored values on Save and restore, including disabled and unknown records.

- **S1 vs S0.** Both should refuse mixed file open and restore when correctly stamped. S1 must bar injected C
  before render/export or save. L-only files render when healthy and ordinary save/autosave/restore stay at the
  old schema. Roll back to S0 with a legacy-only project or checkpoint and the corresponding installed plug-in.
- **S2 vs S1.** Open preserves C inert. Specify render and export refusal wherever enabled C is reached, while
  L is still available on qualified routes. Write the new schema in mixed Save, XML and autosave in every root.
  Restore C inert. S1 refuses either stamped mixed payload. Rollback needs a pre-S2 legacy-only copy. Protect
  S2 discovery and rotation from S1.
- **S3 vs S2.** Open preserves both. Private preview may run C on its qualified CPU route. The public profile and
  unqualified exports must refuse. Choose disposable session or durable project for private C, and apply the
  choice to Save, autosave and restore. S2 can preserve properly written C inert on all three paths and must
  refuse affected rendering/export. S0/S1 require a legacy-only copy. S2 rollback loses C execution.
- **S4 vs S3.** Open preserves both. C runs if admitted, but enabled retired L blocks all dependent rendering
  and export until explicitly bypassed, deleted or replaced. Keep both records on Save, autosave and restore.
  S3 can run L and may run C in its private profile. Shared schema-version recovery names expose S4 recovery to
  S3. S2 can preserve C inert. Full rollback needs a pre-cutover snapshot and matching plug-ins.

**Partition.** Today's common legacy manifest validator already rejects colons, including helper registrations,
so the proposed collision is already impossible for a literal craft: ID through that registry. Verify
plugins-effectcraft/crates/effects/src/plugin.rs:201 and :504–508 and
plugins-effectcraft/crates/helper-host/src/lib.rs:137. The new guarantee is conditional. Classify the group once
from its kind and validated record, route to exactly one resolver, and forbid metadata/bare-ID fallback. Validate
kind, ID and record agreement at import and creation. P3's bare-ID fixture can pass with a renderer that ignores
C or never tests a malformed record. Assert exactly one guest result and zero legacy calls, including exact
reserved-ID rejection, malformed records, both group orders and document paste. Native find callers for temporal
keys, margins, controls and migration need the same classification before S4, while both systems exist.

**Schema and recovery.** EC's pinned format dependency already checks a read maximum. The autosave payload is
raw Project JSON, through a different writer from Save and XML. Normal crash recovery opens that payload through
the same file.open parser. A correct schema-3 payload is refused on that path by a reader capped at schema 2.
Current failure returns ProjectError::Invalid text before the later savedBy toast. Autosave omits the Save envelope.
A session.lock is separate JSON with no project schema check. Old begin overwrites it before inspecting the
checkpoint and clean exit removes it. Old ring rotation selects and deletes by name and date without opening a
header. This is true even if opening the payload would refuse.

- Read/check: plugins-effectcraft/crates/project/src/item.rs:398–400 and
  plugins-effectcraft/crates/engine/src/cmd/file.rs:62–66, :88–95 and :107–110.
- Write/upgrades: plugins-effectcraft/crates/engine/src/settings/session_settings.rs:375–396 and
  plugins-effectcraft/crates/engine/src/session/edit.rs:364–377. The upgrade currently assigns SCHEMA_VERSION.
  Separating the read maximum does not fix that assignment, raw JSON autosave, template bundles or Collect Files.
  Stamp each document envelope from one feature classifier. Exercise save after import, cross-document paste,
  duplicate, replacement, undo, remove-last-placement and restore. Recalculate the target floor on paste.
  plugins-effectcraft/crates/engine/src/cmd/edit.rs:337–350 and :626–644
- Recovery names: plugins-effectcraft/crates/engine/src/settings/autosave.rs:107–114, :136–149, :182–200,
  :218–225, :240–250 and :267–268. Define exact matcher-disjoint paths for every location, including custom and
  untitled, and a new sentinel name that old builds never consume. Include MCP's separate autosave location.
  Decide how S4 reads or ignores S3 recovery without rotating it. A single shared v3 namespace cannot promise
  that S3 files survive S4 and that S4 files survive S3. Test a crash, launch and clean exit of each older build,
  then relaunch the new build. Verify discovery and bytes. Seed a foreign higher-schema slot and test pruning
  as well as overwrite. Header guards in a new binary cannot protect a file still matched by a deployed old one.

**S1 release decision.** A healthy legacy user should see their picture. Missing or failed L deliberately changes
today's bypassed picture to “Missing plug-in” or “Failed”, viewer unavailable, and delivery refuses. Explicit
authored bypass or deletion resumes work and changes the rendered result. This is acceptable in a private
qualification build. Hold public S1 until the owner accepts the behavior and the full sink fixture passes with
legacy assets and the headless loading policy is decided. P1 cannot promise complete refusal while P5 gates the
writers later. D11's initial private preview says disposable placements and every export refuses. D06 needs that
boundary stated, or a consciously approved durable exception before private delivery.

## Cache identity, clocks and decode

**Authored effect field: yes on the normal paths.** PropGroup and Node derive Debug. A field in the effect group's
derived Debug reaches layer_key via hash_debug on the props node. input_key keeps the requested prefix and
footprint_key omits effects. comp_content_key hashes the comp's reachable pixel form, which preserves normal
video props, with quiet layers filtered. Side tables, separate payloads and external grants need explicit inputs.
Add a canonical placement digest explicitly to the planned dependency key and exercise new record, pin-only,
rollback/undo and external-generation changes independently.
plugins-effectcraft/crates/project/src/props.rs:257–279
plugins-effectcraft/crates/render/src/cache.rs:795, :1003–1027
plugins-effectcraft/crates/project/src/layer.rs:527–543
plugins-effectcraft/crates/project/src/comp.rs:520–545
plugins-effectcraft/crates/render/src/disk_cache.rs:2095–2136

- **RAM and disk differ.** RAM FrameKey uses comp_content, a reach/comp identity, while the disk-content memo
  caches by document revision and comp. Put the external generation in both and guard re-key and delayed
  writes. Actual disk frames add frame, scale and view to the comp hash. Disk layers inherit the processed
  or prefix key and add a renderer and entry version. File stamps are validated separately. Render-version
  bumps only invalidate the frame and layer disk stores.
  plugins-effectcraft/crates/ui-egui/src/frames.rs:610–630 and :1507–1515
  plugins-effectcraft/crates/render/src/disk_cache.rs:2072–2077 and :2145–2152
- **Other keys.** Composition thumbnails use disk comp identity. Footage thumbs have their own key.
  Expression sample buffers are thread-local, source and post-effect branches share a fingerprint scheme
  and a nested comp can reach effects even in the pre-effect outer read. Queue caches share layer keys
  during the run. Give proxy footage bake provenance and a historical label. Skip Existing is name/existence.
  Browser deferred GPU chain keys need explicit kit identity or the route must refuse.
  plugins-effectcraft/crates/engine/src/session/render.rs:162–184
  plugins-effectcraft/crates/expr/src/sample.rs:47–60 and :90–108
  plugins-effectcraft/crates/render/src/pipeline.rs:1012–1016 and :1094–1097
  plugins-effectcraft/crates/gpu/src/deferred.rs:224–237
- **Saved analysis.** analysis_key uses a hand-written group encoding and nested comp traversal, apart from
  Roto's input key. Adding a group field makes the current exhaustive group pattern require an edit.
  Add the digest to the analysis render dependency closure, version the analysis and Roto keys as applicable,
  and validate at reopen and at solve/camera/export use. A legacy signature fallback must never qualify
  plugin-derived data simply because the authored frames match. Preserve historical frozen mattes as marked.
  plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:81–111, :119–137 and :581–598
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:495–499
- **Identity claim.** The pin has no stable plug-in build/authority identity in these keys. A registry-sensitive
  time-read flag can still change cache eligibility for a layer with expressions. Replace “no key or identity
  changes for every row” with that narrower claim. Some consumers have no cache key.
  plugins-effectcraft/crates/render/src/cache.rs:800 and :822–838
  plugins-effectcraft/crates/effects/src/plugin.rs:468–469

**A2-O1.** The off-time bridge mixes clocks and collapses stages, as stated. Set P's red sentinel using P's
layer-time mapping for each stretch. The draft gives the calibration only for a peer at 100% (fixture input).
For the 50% arm, layer-clock one-back is comp 1.98 s and the legacy peer gives 1.96 s (arithmetic). Comp-clock
one-back is 1.96 s and five-back is 1.80 s (arithmetic). Either request both LocalFrame offsets or remove the
unused expectation. Test self's Before with a bounded prefix. Self Content would recurse. Test peer Content with
an independent swatch for the later effect. Observe the read grid before fitting to the caller's output grid.
Map absolute Anchor between named clocks per D24.
plugins-effectcraft/crates/effects/src/plugin.rs:660–677
plugins-effectcraft/crates/render/src/fx_host.rs:22–27, :112–119 and :170–195
plugins-effectcraft/crates/project/src/layer.rs:715–724

**D13e.** EffectCraft's nominal frame_at floors and tick_of takes the first tick in the frame. The media pin
33be356 uses the same floor/ceiling behavior. On equal interpreted/native rates
of 25 fps and without loop/clamp effects, 79 → index 1 → 50 ms and 80 → index 2 → 90 ms (arithmetic).
The 75 ms picture can be selected for media time 90 ms. Stamping it as zero yields the 30 ms fallback only
given the earlier 30 ms picture in the serving decode bucket, with no closer eligible picture (source prediction).
A strict read must bypass the nominal bucket and reject ambiguous or missing returned identity, including APV,
raw AVI and proxy/original selection, or report that route unsupported. Prove a true source-time request at
79 ms reaches the intended sample even with the nominal pool warm, then inject the wrong emitted sample.
plugins-effectcraft/crates/time/src/lib.rs:216–229
plugins-effectcraft/crates/media/src/pool.rs:1337–1340 and :1384–1394
plugins-effectcraft/crates/media/src/craft_source.rs:1965–1978, :2056–2067 and :2512
plugins-effectcraft/crates/export/src/pipeline.rs:909–915

## Native defect tests

Failure forecasts from current native source are estimates.

| Fix | Prediction and smallest useful fixture |
|---|---|
| N1 | **Fails both arms.** The Normal layer loses authored opacity. Multiply still writes. |
| N2 | **Fails collision/rotation.** Same-stem slots alias. Matching new-format names can be pruned. |
| N3 | **Fails stale mark and completed re-solve protection.** Current plain camera keys remain, then get replaced. |
| N4 | **Fails attachment assertion.** A live comp is assigned the file from an older snapshot. |
| N5 | **Fails rerender assertion.** An empty but existing sequence frame is skipped on a native filesystem sink. |

- N1: use a static Normal raster on a contrasting plate and compare independently decoded channels to composite.
  Use evaluated opacity (including expressions) and specify the recomposition color space. Qualify or refuse
  adjustments, blend, Preserve Transparency and mattes.
  plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:57, :69–81 and :195–207
- N2: force a colliding next slot, then lower retention to force deletion of a foreign slot as a distinct test.
  Test sentinel preservation with an old process launch and clean exit. The header guard protects only readers
  that implement it. plugins-effectcraft/crates/engine/src/settings/autosave.rs:136–149, :182–200 and :240–268
- N3: observe stale before the replacement solve, then wait for a valid re-solve on the same tracker and invoke
  Create Camera. Otherwise today's “not solved yet” refusal passes the preservation arm by accident. Test only
  the written lanes (position, orientation and conditional zoom). Other camera keys are not rewritten wholesale.
  plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:173–187, :556–561 and :587–591
  plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:364 and :403–405
- N4: force the comp mutation after snapshot and before Set Proxy, then assert both UI state and future read.
  Also cover ImportAndReplace. plugins-effectcraft/crates/engine/src/render_queue.rs:768 and :945–975
- N5: with Skip Existing enabled, assert bytes after rendering and include overflow. Atomic per-file rename
  stops partial files. Require a digest manifest to resume affected sets.
  plugins-effectcraft/crates/export/src/lib.rs:388–399
  plugins-effectcraft/crates/export/src/out.rs:26–33
  plugins-effectcraft/crates/export/src/pipeline.rs:1032–1040

## E-12 and settlement

E-12's whole-stack decline is conditional. A legacy plug-in has gpu:false
(plugins-effectcraft/crates/effects/src/plugin.rs:522). On an isolated matte/Preserve Transparency layer, the
walk preflights the full stack, so a CPU-only middle step can prevent resident entry before any GPU effect
runs. If residency is required and a CPU step is encountered dynamically, GpuFx drops its speculative buffer
before invoking that step's closure. A healthy device takes the CPU-backed layer route, which may replay native
GPU runs. A CPU compositor can still dispatch native GPU effect runs. A hard GPU
walk decline can move the entire frame to the fallback. On a plain nonresident walk, the middle step really
does download, execute and upload. The browser deferred chain can return a temporary input clone while a read
is pending. These are different costs and outcomes.
plugins-effectcraft/crates/gpu/src/walk.rs:297–305, :348–391
plugins-effectcraft/crates/gpu/src/effects.rs:109–143 and :212–220
plugins-effectcraft/crates/render/src/accel.rs:199–213
plugins-effectcraft/crates/render/src/pipeline.rs:656–684

D06 models the per-step transfer. Measure plain, resident matte or Preserve Transparency, and forced CPU with
identical native prefix/suffix and one CPU guest. Count guest calls and replay, compare pixels and bound resources.
A declined trial may retry only pure work. Failure or revoke terminates the ticket before cache or publication. Pin
both compositor and effect execution routes when the design promises “CPU”. Keep direct packed-plane export closed
until P6 qualifies the exact receipt and fallback path. Signed-runtime admission, tap limits, parity, memory
and frame timing all remain blocked on measurements and owner decisions.

P5 must guard the actual publication as well as render completion. View, clipboard event drain, cropped screenshot,
composed sheet, thumbnail/analysis writes, post-render edits, sequence resumes and sidecars need eligible tickets.
For a queued export retain the immutable snapshot and revalidate its dependencies and current grants. Decide
whether “set” means output module or entire item. If entire item, module A cannot become visible before B's final
gate. Across overflow volumes use an admitted commit marker/journal or refuse as D04 requires. Test failure
between compose/commit and between members, including a revoke with otherwise valid output bytes.

## Limits sample and R06 disposition

| U row | Verdict |
|---|---|
| U1 peer stages | Hostable with P4's typed time/stage resolver and cycle/own-prefix rules. Unavailable at the pin. |
| U4 source ordinal + mask | A hold makes the ordinal ambiguous. Add a named outer-time anchor and sample identity. |
| U7 browser | Native worker route exists. Guest support needs an admitted browser runtime, parity and disk policy. |
| U9 multi-file atomicity | Hostable with atomic directory publication or a journal and commit-aware readers. |
| U13 legacy binaries | Excluded by ABI policy after cutover. A compatibility bridge would require a new decision. |
| U19 headless | Hostable with a shared qualified host resolver for CLI/MCP and separate bridge and sheet fixtures. |

12 accepted rows sampled (arithmetic). “Fixed” here refers to design or test specification. Labels are D06 row IDs.

| R06 row | Disposition |
|---|---|
| 8 · Sample key | **Partial.** Key and clearing explained. Comp-space parent ancestry omitted. |
| 9 · Disk-backed one-shots | **Partial.** Save/Copy/Scopes/Snapshot use it. Layered exporters use a fresh renderer. |
| 16 · Skip Existing | **Fixed in design.** Stale-newer, empty and overflow negatives are now named, plus manifests. |
| 18 · CPU preview | **Partial.** Gate the effect accelerator and indirect consumers too. |
| 21 · Derived edits/proxy | **Partial.** Still needs Pre-render rewire, fill writes and nested source scopes. |
| 25 · Idle writes | **Fixed in design.** R19 and P3 exercise revoke followed by idle persistence. |
| 26 · Disk re-key | **Partial.** Also block carry across external grant and identity changes. |
| 38 · Clock fixture | **Partial.** Stretch improved. Fix peer calibration and own Content. |
| 41 · Library dependency | **Fixed in design.** Shared MediaSource method and dependent pin order are named. |
| 46 · P5 gates | **Partial.** Skip/module cases improve. Add timeline, sheet, watch and web disk publication. |
| 49 · P8 acceptance | **Partial.** Stronger warm-disk and refusal checks. Recovery and missed exporters remain. |
| 51 · Double claim | **Partial.** Reserved IDs work. Add typed routing and malformed/collision fixtures. |

## Required changes

- Put fail-closed coverage at S1 and before private guest admission. Name and exercise each new writer and
  derivative consumer, including pre-render and timeline sidecars. Gate output, edits and cache publication.
- Use one typed effect classifier and one persistence floor. Isolate autosave namespaces and sentinels across
  rollback, and publish an explicit mixed-file and profile matrix. Get the owner's public S1 decision.
- Bind reached placement, authority, rendition and outcome to every affected cache and sink. Reject carry and
  stale analysis across identity changes. Repair the temporal fixture and qualify GPU routes before claiming them.
