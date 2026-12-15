# R07c · Recheck of the FilmCraft adapter, revision 3

> **Integrator note (Fable, 15 December 2026).** Task R07c, file written 08:37 UTC. Recheck of [D07 revision
> 3](D07-filmcraft-r3.md): blocked for a vote; 15 of 27 sampled path citations point upstream or to the wrong owner.
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R07c · plugins-filmcraft pin `9a5b06ca4b9f` · plugins-craft-libs pin `51a9d4eea55d`.
Sol Medium independent review; source reading and arithmetic only. Both HEADs and all listed inputs were present.
No builds, guest executions or fixtures ran.

Numbers denote counts except in the title, dates, pins, identifiers, source or document line labels, and explicitly
labelled fixture quantities. D07r3 means the delta applied to D07r2. Source checks use the pinned tree.

## R07b replay

Closed means the design addresses the finding. Words means the remedy lacks a usable owner or deciding fixture for
at least one affected arm. Open means a substantive requirement is still pending.

| R07b finding group in D07r3 order | Status | Independent check |
|---|---|---|
| Size and exact citations, C1–C10 | Closed | The delta names the 579-line base (count) and retains the 40 exact checks (count). |
| W59 import attribution | Closed | FCP7 XML and FCPXML use their own serializers at plugins-filmcraft/crates/interchange/src/timeline_model.rs:1313 and :1327. The engine write is plugins-filmcraft/crates/engine/src/interchange.rs:209. |
| I8 and repeated old-object limit | Closed | Local no-lazy-fetch diff completed: 387 files, 27,737 additions and 5,663 deletions (counts). The delta explicitly deletes both claims. |
| Audio clamp citation | Closed | Time now points to plugins-filmcraft/crates/render/src/audio.rs:216. |
| M1–M9, alias, custody, exclusions | Words | All 9 additions (count) are named. W76 has a late browser hook and W77 still needs the independent capture owner. W75 gets actual cancellation custody and an unrelated-file fixture. |
| Missing outcomes, family IDs and 12 traces | Words | Columns exist. W42 and W16 retain unresolved outcomes, W15 conflates capture and inline render at a shared entry, and W60 calls a serializer an output route. The sample below exposes handoff gaps. |
| W16, W42, W50 | Words | The latch is specified. The GPU anchor is registration, the web anchor is after the sidecar, and the W16 anchor is only the local CLI dispatch. |
| Direct renders and M4 | Closed | Admission names both read helpers and a zero-provider/zero-byte negative (counts). W77 delegates to the same tool. Capture still has a separate publication obligation under W15. |
| Presets, W65–W67, disposable autosave | Closed | Refusal window 2 denies both directions, suspends the entire autosave and specifies unsaved status. PS1 owns rotation, cleanup and originals. |
| W40/W45 and decoder timing | Closed | Same frozen snapshot through render and commit. N7 and P4 precede P8, W45 stays off, and the retained old-plane fixture hits actual consumption. |
| Web topology | Words | Refusal before all affected writes is stated. The named host hook runs after insertion and cannot intercept OPFS or exclusive writes. |
| Sibling exposure | Words | Cold decode has an owner and producer ordering is stated. Warm and detached copies need enforceable provenance or quarantine and a pre-FR negative fixture. The named FR tests govern reopening. |
| Ramped and reversed skew | Closed | The audio column distinguishes native, strict and linked clocks. The native 240 ms label is a boundary, not the sampled instant. |
| Never decodes and compatibility | Closed | P2 compatibility preview may see 100 ms. P8 refuses delivery without emitted identity, and a bounded same-ticket retry has a typed unavailable outcome. |
| Acyclic baseline, N6 exit and split accounting | Open | Local graph is acyclic and counts reconcile. Global phase advancement and the X6 split remain unscheduled. |
| FC-U2 and R11 edges | Closed | K-14→FC-U2, N5a/b→P6a, P6a→P6b and SL-1→P7 are present. |
| A11 and A12 analysis | Closed | J1 names private reduction and publication via an undo step, including generated assets, with occurrence rename as the starting case. |
| Contract approvals | Open | All 7 approvals (count) are listed with interim refusals. None is recorded as agreed. |
| Coverage and panel owner | Closed | XPR target order matches. FC UI owns the panel exclusion. J1 now owns the adoption gaps. |
| I5, U7 and warm multicam | Closed | Transition names unchanged modules, Admission cites the three dispatchers (count), and W08 invalidates warm copies on relevant generations. |
| Command gate and P2 overclaim | Words | Direct reads are accounted for. Generic forwarding and affected web egress still lack complete pre-dispatch/pre-write ownership. |
| Attachment map and A02 | Closed | Every A row has a landing or hold. A02 explicitly waits for backdrop, nested and plan equivalence. |
| Transition choice | Closed | Chronological outgoing/incoming with increasing progress and a single direction is the design choice. Ratification is separately open. |
| Persistence block and exit tests | Open | Retained PS1 and X7 tests have sensible negatives. R11 still requires explicit expected branch counts and distinct bounded red evidence versus full exit gates. |

Totals: 15 closed, 6 closed in words only, 3 open (counts).

## Writer sample

27 paths (count), taking W03 through W81 every third. “Last” means the cited function owns the last relevant
publication or destructive handoff for the stated branch. A renderer or serializer return can be a seam without
being a terminal sink. “Part” means the cited function owns one arm. All 27 (count) have an After rule. The
policy column checks what it actually requires and flags ownership gaps. U, B, R and S retain the delta's meanings.

| Path | Last? Pinned handoff | Today's missing-effect outcome | Failure policy |
|---|---|---|---|
| W03 | Part. Upload or reuse at plugins-filmcraft/crates/ui-egui/src/app/textures.rs:24 and :29. Older candidates selected at plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:804 and plugins-filmcraft/crates/ui-egui/src/panels/export_mode/preview.rs:132. | B supported. | Clear stale texture including export pane. Check selection as well as upload. |
| W06 | No. Key at plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381, cached pixels returned at :394–397. | R for raw item, warm buffer possible. Untraced inner outcome remains ?. | Reject stale or unproved inner. |
| W09 | No. plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82 supplies a signal, cached at :100 and consumed by the widget at :463. | U on fresh CPU plus B while waiting, explicitly at :81. | Clear prior signal on invalidation. |
| W12 | Yes. plugins-filmcraft/crates/engine/src/keyboard.rs:624 owns encode and write at :676–677, then optional import. | U on missing CPU effect. Pending separately returns an error. | Abort both file publication and import. |
| W15 | No. plugins-filmcraft/crates/automation/src/server.rs:456 delegates capture to :637, reads/crops the temporary file at :649–661. Actual first file publication is plugins-filmcraft/crates/ui-egui/src/app/control.rs:92 via :205. | B is possible from captured display. Fresh unfiltered display is possible too. | Require display proof before capture and before reply. A reply-only check comes too late. |
| W18 | Part. plugins-filmcraft/crates/engine/src/color.rs:154 resolves a LUT, enclosing export writes at :165. The native grade bake writes separately at :203. | R fits LUT and native-only grade input. | Deny stack bake. Name both write sites. |
| W21 | No. plugins-filmcraft/crates/engine/src/previews.rs:530 accepts a cached segment at :539–544 before downstream plan bypass. | B possible when a hit survives. | Reject before bypass and recheck eventual consumer. |
| W24 | No. plugins-filmcraft/crates/engine/src/proxies.rs:180 builds a synthetic source project. Export called at :247. | R for the traced transcode, with original source detached from proxy state. | Prove raw source and hold processed proxy. |
| W27 | No. plugins-filmcraft/crates/ui-egui/src/audio.rs:46 builds a mixer. Ring drain at plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:177, web pump at plugins-filmcraft/apps/filmcraft-web/src/audio.rs:132. | U for normal mixing with an unknown insert, earlier queued PCM can still drain. | Fence drain, use silence with status, hold affected web. |
| W30 | No. plugins-filmcraft/crates/engine/src/essential_sound.rs:289 samples the clip, edit and report at :332–341. | U via plugins-filmcraft/crates/render/src/audio_fx.rs:307. Nested clip is skipped at plugins-filmcraft/crates/render/src/audio.rs:356–357. | Discard measurement before adoption and reporting. |
| W33 | No. plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:105 projects the script. Actual write or create-new at :163. | S for cached words projected to a script. | Approve record or refuse before either write. |
| W36 | Yes. plugins-filmcraft/crates/engine/src/export_tools.rs:509 writes at :539, currently called before export at :565. | S for caption projection. | Stage and settle with the movie. |
| W39 | Part. plugins-filmcraft/crates/engine/src/graphic_templates.rs:444 exports at :535, install has a separate write at :568. | S, selected graphic layers copied at :455–460. | Deny unsupported closure across export and adoption. |
| W42 | No. plugins-filmcraft/crates/export/src/registry.rs:174 registers globally, :216 takes a cached/new renderer. plugins-filmcraft/crates/export/src/pipeline.rs:234 is per-job selection. | ? remains appropriate for mixed plans. | Off before selection, with exact per-job gate still needed in chapter. |
| W45 | No. plugins-filmcraft/crates/export/src/encoders.rs:375 is the map field. Acceptance and consumption are at :438–453. | B possible from same-index, same-shape planes. | Disable affected reuse and reject at actual plane use. |
| W48 | No. plugins-filmcraft/crates/export/src/encoders.rs:187 is the ProRes factory. DNxHR packet production is at :231–242. Final sink is later. | U/? is supported by shared CPU input with untraced alternate branches. | Require proof for each precision/alpha path. One factory cannot own all formats. |
| W51 | Yes. plugins-filmcraft/crates/export/src/run.rs:215 is the arm in the function that emits the GIF at :285. | U on ordinary CPU input. | Refuse partial GIF. |
| W54 | Part. plugins-filmcraft/crates/export/src/aac_out.rs:77 owns AAC sink open and encode/flush at :107–126. MP3 opens and flushes at plugins-filmcraft/crates/export/src/mp3_out.rs:45 and :56. | U for ordinary dry mix. | Reject input/flush failure through both sinks. Private staging must precede opening either final name. |
| W57 | No. plugins-filmcraft/crates/engine/src/aaf_omf.rs:365 calls export via the sink and provider at :387–391. The payload has independent publication. | U on regular CPU mixdown. | Hold unless original rendition and entire set qualify. |
| W60 | No. plugins-filmcraft/crates/interchange/src/lib.rs:606 builds byte vectors. No pinned production caller of the per-track helper was found. Native single-file command writes at plugins-filmcraft/crates/engine/src/interchange.rs:209. | S with unsupported transition projected as dissolve at plugins-filmcraft/crates/interchange/src/edl.rs:881–883. | Reject projection loss before write or external byte return. Label the per-track helper accordingly. |
| W63 | Part. plugins-filmcraft/crates/engine/src/project_tools.rs:680 writes a template at :694. Selection and adoption have separate entry points at :829 and :732. | S. A native save can transfer opaque data without evaluating it. | Require closure and fresh IDs at each writer/adopter. |
| W66 | Part. plugins-filmcraft/crates/engine/src/autosave.rs:1039 flushes and alters clean-exit metadata or removes directory at :1051–1056. Independent flush and save-now at :988 and :1001. | S, preserving or removing recovery state without evaluating effects. | Suspend whole write and pruning, including timer, forced flush and close. |
| W69 | No. plugins-filmcraft/crates/ui-egui/src/panels/media_browser/entries.rs:13 introduces source selection, :73 uploads. | R for the synthetic media branch. A warm texture can persist. | Require source proof on upload and reuse. |
| W72 | No. plugins-filmcraft/crates/engine/src/mixer.rs:1197 scans source. Report at :1241–1244, peak adoption begins at :1261. | R for outer source, but omitted failed blocks still yield a peak at :1214–1219. Nested source may itself be processed. | Refuse incomplete and unproved inner measurement before report/edit. |
| W75 | Yes. plugins-filmcraft/crates/automation/src/long_job.rs:170 removes a public file using name and mtime. | S, independent of an effect. | Only broker-owned private paths may be deleted. |
| W78 | Yes. plugins-filmcraft/crates/engine/src/project_tools.rs:1292 writes XMP. | S for item metadata. | Scope to item metadata and deny placement data. |
| W81 | Yes. plugins-filmcraft/crates/engine/src/transcript_long.rs:338 owns chunk write at :348 and manifest rename at :353. | R for raw transcript analysis. | Refuse stale publication before the first actual chunk write and manifest replacement. |

6 terminal, 6 partial, 15 upstream or wrong owner (counts). These are publication-owner counts. They do not
measure the usefulness of the cited entry as an earlier guard.

## SINK1 joins

The 74 FC ordinals (count) occur exactly once. Prior credit is 53, prior uncovered 21, unassigned 0 (counts).
Sample is every third through S72 plus the tail S74, for 25 checks (count). This tests the responsibility join
against the source-named SINK1 route and D47's FC atlas. “Right group” does not certify an independently guarded
publication, especially for the grouped cases named here.

| Census ID | W | Result and exact handoff or qualification |
|---|---|---|
| S03 | W03 | Right group, warm stand-in at plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:804. |
| S06 | W06 | Right group, bin icon key and return at plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381 and :397. |
| S09 | W12 | Right, Program still in plugins-filmcraft/crates/engine/src/keyboard.rs:624. |
| S12 | W08 | Right group, Edit Cameras needs its own consumer at plugins-filmcraft/crates/ui-egui/src/panels/multicam.rs:317. |
| S15 | W10 | Right, HDR signal at plugins-filmcraft/crates/engine/src/scopes.rs:33. |
| S18 | W22 | Right, audio preview publication at plugins-filmcraft/crates/engine/src/previews.rs:813. |
| S21 | W25 | Right, proxy attachment at plugins-filmcraft/crates/engine/src/proxies.rs:690. |
| S24 | W43 | Right, direct GPU RGBA return at plugins-filmcraft/crates/export/src/pipeline.rs:316. |
| S27 | W52 | Right, still creation at plugins-filmcraft/crates/export/src/run.rs:262 and file handoff at :271. |
| S30 | W40 | Right group, CLI movie at plugins-filmcraft/apps/filmcraft-cli/src/main.rs:522 before engine job entry. |
| S33 | W29 | Right group, Source device startup at plugins-filmcraft/crates/ui-egui/src/source_playback.rs:274. |
| S36 | W30 | Right, processed loudness input at plugins-filmcraft/crates/engine/src/essential_sound.rs:289. |
| S39 | W58 | Right, processed WAV essence at plugins-filmcraft/crates/engine/src/aaf_omf.rs:178. Keep this receipt distinct from payload. |
| S42 | W58 | Right group, OMF payload at plugins-filmcraft/crates/engine/src/aaf_omf.rs:444. |
| S45 | W61 | Right, OTIO serializer at plugins-filmcraft/crates/interchange/src/timeline_model.rs:934. |
| S48 | W62 | Right, ALE entry at plugins-filmcraft/crates/engine/src/project_tools.rs:873. |
| S51 | W14 | Right, headless PNG encode and reply at plugins-filmcraft/crates/automation/src/server.rs:472 and :477. |
| S54 | W03 | Right, older export pane texture selection explicitly called out at plugins-filmcraft/crates/ui-egui/src/panels/export_mode/preview.rs:132. |
| S57 | W76 | Right, browser write at plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365. Must also cover exclusive write at :382. |
| S60 | W67 | Right, browser recovery adoption at plugins-filmcraft/apps/filmcraft-web/src/lib.rs:238, distinct from snapshot write. |
| S63 | W67 | Right, restore copy at plugins-filmcraft/crates/format/src/project_folder/recovery.rs:189. |
| S66 | W71 | Right family, adoption still needs separate owner at plugins-filmcraft/crates/engine/src/stabilizer.rs:643. W71 cites generation. |
| S69 | W55 | Right family, PCM append at plugins-filmcraft/crates/export/src/mix_store.rs:66. |
| S72 | W55 | Right family, mux at plugins-filmcraft/crates/export/src/job.rs:440 is distinct from PCM append or reuse. |
| S74 | W29 | Right family, nested peak reuse at plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:268. |

25 of 25 sampled route-to-group joins fit (counts). The count is about placement in the inventory.

## Switches and refusal timing

| Family | Exact proposed switch at pinned code | Observable behaviour |
|---|---|---|
| W42/W43 | Freeze affected-job GPU picture rendering off before plugins-filmcraft/crates/export/src/pipeline.rs:234 can take an idle or new renderer at :242. Keep the UI control in sync at plugins-filmcraft/crates/ui-egui/src/panels/export_mode/settings.rs:806. | Before P8, affected final export refuses. At the first supported subset, a qualified desktop CPU path can run with GPU picture rendering unavailable. D07r3 gives no mode label or explanation. |
| W50/W76 | Deny on entry at plugins-filmcraft/crates/engine/src/export_tools.rs:545 before the sidecar at :565 and before stepped construction at :575. Fence outstanding steps at plugins-filmcraft/crates/engine/src/lib.rs:907. Backstop both plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365 and :382 before OPFS/memory mutations. | Affected export should return a preflight error with no job, file or download and no embedded handoff. Exact error/UI is unspecified. plugins-filmcraft/apps/filmcraft-web/src/host.rs:168 only installs a post-write callback. |
| W16 | Deny generic command forwarding under the authoritative session decision. CLI plugins-filmcraft/apps/filmcraft-cli/src/main.rs:211 before local :225 and bridge :228. MCP plugins-filmcraft/crates/automation/src/server.rs:270 before :278 and :283, plus direct app ingress at plugins-filmcraft/crates/ui-egui/src/control.rs:659 before invoke at :665. Test command_run including interception at plugins-filmcraft/crates/automation/src/server.rs:709, command_batch at :388 and app mode against the destination session. | Generic command returns an error with no handler, sink or job entry. D07r3 gives no reason string or UI. Direct CLI/MCP picture reads still require N1 separately. |

A project with one plugin placement (count) loses both GPU picture-rendering paths for export in the first release
under the stated session latch, even if the particular sequence is clean. Hardware codec acceleration is a
separate qualification. Export time cost: **not stated**. Lock the scope and reason into the API and UI before exit.
For sibling composites, independently deny cold bundle decode, warm pool/proxy/thumbnail hits and previously
detached copies before the first producer can emit them. Add a producer-entry predecessor and a clean FC project
fixture primed with the old composite, including derived copies. The native decode itself checks only full-size
rendition availability at plugins-filmcraft/crates/media/src/still/pcraft.rs:17–24.

## Time and release scope

D13a case A supplies the full inputs missing from the delta. Fixture quantities: source and sequence rates 25 fps,
source period 40 ms, occurrence [0,240) ms, media [0,480) ms, source-in 0 ms, reverse factor 2×. Sequence demands
[40,80,120,160,200] ms. Indexed frame starts [0,30,75,100,155,205,255,315,355,425,475] ms. Assume the fine
MP4 lookup specified by the fixture and ordinary reverse varispeed with neither remix nor pitch-preserving stretch.

- Mirrored boundary at centre is 480 − 2 × 120 = **240 ms**. Boundaries across the fixture are
  [400,320,240,160,80] ms. Native reverse subtracts one native tick (count) and floors on the picture path to
  [360,280,200,120,40] ms. Greatest frame start at or below 200 ms is **155 ms**. Native vector
  [355,255,155,100,30] ms. Source: plugins-filmcraft/crates/project/src/track.rs:210–216 and
  plugins-filmcraft/crates/render/src/lib.rs:726–731.
- Strict Before picks the greatest indexed start strictly below each boundary. At 240 ms that is **205 ms**,
  with vector [355,315,205,155,75] ms. This is a design result conditional on emitted decoder identity.
- Native audio skips the nominal picture floor. For a reverse block starting at the query, the varispeed read
  starts at `floor_samples(240 ms − tick) − span`, then indexes at `span − 1` (one sample, count). It therefore
  reads immediately before 240 ms, with an additional sample retreat from the already tick-sided origin.
  Exact sample index needs the sample rate and block origin. This claim is about the varispeed arm.
  Source: plugins-filmcraft/crates/render/src/audio.rs:424–445.
- Ramp cross-check, fixture quantities: linear speed 1→3 over 400 ms, query 200 ms. Native gives 200 ms and
  source out 400 ms. Integral `t + t²/400 ms` gives 300 ms at the query and 800 ms at the end.

The implementer can infer first-supported-release refusals from P6a/N5b after D11's P6 cutover and the P2 table.
The author-facing offer and user-facing refusal are missing. Require the D09 profile and FilmCraft UI/CLI/MCP to
say current-picture only, temporal and linked sound unavailable, with a typed bind refusal and a visible reason.
Advancing strict centre validation does not advance temporal offers or linked sound.

## Patch graph and first exit

Rebuilt from the table. Input edges below are predecessor lists. A dash means no declared predecessor. X5-native
is the red probe, X7-native is the native guard check, and shared re-pin is the FR dependency stated in prose.

| Patch | Predecessors |
|---|---|
| N1, P1n, N2, N3, N7 | — |
| N4 | N1, N3 |
| G | N1, P1n, N2, N3, N4 |
| N5a | P1n, X13 |
| N6 | X5-native |
| FC-P0 | G, N1, K-04, K-07 |
| FC-U1 | FC-P0 |
| P2a | G, FC-P0, K-06 |
| P1g | P1n, FC-P0, FC-U1, P2a, K-06, K-08, X7-native |
| P7 | P1g, N2, N3, N4, SL-1, SL-4, K-09, X8 |
| FR | G, SL-4, F1, F2, F3, shared re-pin |
| P4 | P2a, P1g, N5a, N7, K-11, K-13 |
| P8 | P2a, P7, P4, N6, N7, K-10, K-10j, X5, X6 |
| N5b | N5a, P4, P7, D24 |
| P3 | P2a, P4, N5b, D46 |
| P5 | P2a, P7, P3 |
| P6a | P4, N5a, N5b, P3, P8 |
| P6b | P6a, X1 |
| FC-U2 | K-14, FC-U1, P1g |
| J1 | N1, P7, P8, P6a, D44 |

- Topological sort of 24 patches (count) yielded 0 local cycles and 0 dangling local patch IDs (counts).
  Prose adds G→X7-native→P1g. The restored R11 local edges are present. N7→P4→P8 plus N7→P8 puts
  decoder checks ahead of every **proposed affected delivery**, provided every writer really enters or refuses.
- P4 at phase P5 still depends on K-11/K-13 listed in D11 P7, with OD10 before K-13. The text recognizes
  the conflict but leaves two schedules (count). With unsplit phases, P5 exit gates P6 then P7, closing a phase
  cycle back through P4/P8. Give minimum strict-centre kit work an earlier phase or defer delivery and cutover.
- P8's X6 dependency is ambiguous between disposable replay and final saved-result evidence. Name the disposable
  subgate in the table and schedule K-16/production X6 before saved-result delivery. D11 places K-16 in P7.
  Requiring full X6 to pass at P5 against the old schedule leaves the R11 barrier conflict. Retain split K-19
  wire/carrier/release checks. Give the native X5 red probe an explicit P0 exit edge, independent of N6 landing.
- FR needs a named G sibling-fence → PhotoCraft producer enablement edge in the shared phase graph. Ingress
  and publication switches need to be in G's exit manifest. Positive FR qualification stays a separate gate.
- 6 patches (count) can carry FC's P0 code changes. They cannot by themselves pass R11's first exit. Publish
  X7 expected branch counts and separate bounded native red results from complete sink gates. Run the healthy,
  failing, missing and revoked cases with native controls, plus PS1 and admission negatives. D11 also records X2
  part a and X3 and requires cross-editor evidence. This review has no execution credit.
- The 9 native candidates (count) have native effects. N1 tightens caller admission, P1n changes unknown-ID
  handling, N2/N3/N4 change retention, recovery and overwrite behaviour, and G can deny uncertain sibling
  footage without a placement. G's placement switch otherwise preserves clean native controls. N6 can change
  prepared-plane reuse and performance for native export, depending on its scope. N5a is specified inert.
  N7's strict receipt can be inert for legacy readers, but clean-path instrumentation and compatibility need a
  test. Ordinary valid native projects should retain their rendering semantics.

## Contract owners

First exit means P0 in R11. D11's first supported release is P6. The table distinguishes these gates from
approval to turn an inert fence into a positive offer.

| Hold | Owner and consequence | P0 blocker? |
|---|---|---|
| FR manifest floor | PhotoCraft and craft-doc, D34 r2 versus D08 r1. Blocks positive FR and unfenced producer rollout. G refusal can ship independently. | No. G's independent negative proof is required. |
| P7 carrier | D04/D19 shared carrier with kit, format and archived FC/PC readers. Blocks P3 durable carrier and therefore later cutover. | No. Synthetic future carrier refusal still required at P0. |
| N5b clocks | D24 time-map owners, with D13a sided cases. Blocks activated ramps and linked sound. | No. |
| P3 binding | D46 peer/cut owner with audio and FilmCraft. Blocks transition activation despite the draft's chronological choice. | No. |
| P4 emitted identity | D13a, host codec/cache/conversion owners. Blocks strict centre and P8 delivery, hence planned P6 cutover. | No. |
| P8 set settlement | D04 and D47, delivery/format owners. Blocks durable output by destination and affects cutover. Browser affected delivery stays off. | No. |
| FC-P0 kit admission | D11 K-04/K-07 and R13e permissions, kit/store owners. Blocks installed P2 offers and P6. Native N1 negatives can run earlier. | No. |

0 of the 7 design holds (counts) needs approval for a native P0 exit under R11. Carrier, decoder identity, set
settlement and kit admission block the planned supported release. F3 additionally blocks any positive sibling
composite offer and producer rollout to readers without the independent fence.

## Disposition sample

Every second disposition in printed order, 12 rows (count). “Reflected” credits the promised text change even when
a separately stated contract stays open.

| Row | Reflection |
|---|---|
| 2 W59 | Yes. XML exports replace the import citation. |
| 4 Audio clamp | Yes. Correct line and audio column. |
| 6 Outcomes/families/traces | Partial. Table and qualifiers appear, but the W15 and W60 outcomes need arm-level ownership/scope and W27 omits queued prior PCM. |
| 8 Direct render/M4 | Yes. N1 and W77 both name the bypass and independent output gate. |
| 10 Decoder timing | Yes. Strict predecessors and frozen render snapshot are present. |
| 12 Sibling exposure | Partial. Cold entry and producer hold are present. Pre-FR warm/derived denial owner and negative fixture are missing. |
| 14 Never decodes | Yes. Compatibility preview is explicit, compatibility delivery ruled out. |
| 16 FC-U2/R11 edges | Yes. All named edges are restored. |
| 18 Decisions | Yes. Open as promised. |
| 20 I5/U7/warm multicam | Yes. Transition and unknown dispatch locations plus warm-generation rule appear in prose. |
| 22 Attachment map/A02 | Yes. A rows mapped and A02 held. |
| 24 Persistence/required tests | Partial. Persistence and PS1 are named. X7 branch totals and a separate red-probe exit record are missing. |

9 reflected, 3 partial, 0 absent (counts).

## Section verdicts and required changes

| Section | Verdict | Exact change or evidence needed |
|---|---|---|
| Dispositions and evidence | Revise | Mark switch, sibling and exit-test items partial until specific owners and fixtures exist. Retain I8 correction. |
| Scope/common handoff and attachment map | Accept | Retain A02 hold, J1 private staging and independent asset/edit settlement. |
| Outputs and delivery | Block | Name actual owners and first public operation for each sampled mismatch. W60 must distinguish native writer and library return. Reconcile browser refusal with all first writes and capture with first file. |
| Admission | Accept | Keep both direct read checks and independent publication checks. Generic forwarding is blocked under Refusal windows. |
| Refusal windows and sibling footage | Block | Pin pre-work GPU/web/command switches and own queued work, direct bridge and detached/warm sibling negatives before producer enablement. |
| Time and picture identity | Revise | State first-release bind refusal and UI error for temporal and linked sound. Qualify native audio to varispeed/block origin and retain strict identity proof. |
| Transition | Accept | Keep the single chronological law behind D46/audio approval. |
| Audio/timed text and D38 trials | Accept | Existing scope and hold limits apply. |
| Persistence and patch order | Block | Publish feasible phase graph and first-exit branch manifest with native red evidence separate from implementation gates. |
| Contract decisions | Revise | Assign owners and milestone blockers explicitly, including the interim P0 negative commitments. |
| Coverage, impact and limits | Accept | Target status remains evidence-limited. |

1. Replace the generic latch with the pinned per-job, pre-write and destination-session switches above. Give each
   route's real consumption/publication owner a fault fixture, including old sibling derivatives and queued work.
2. Publish a single feasible release graph with early strict-centre kit prerequisites or an explicit delivery delay.
   Split X5/X6/K-19 evidence, add the producer-fence edge and give P0 a counted X7/PS1 exit manifest.
3. Publish the first-supported offer and refusal in the author profile and editor/CLI/MCP. Name the GPU rendering
   limit, temporal and linked sound refusal, and the affected web preflight result.

**Two-lead vote blocked.** An acyclic local table and complete census join are insufficient while switch ownership,
global scheduling and first-exit evidence are unresolved.
