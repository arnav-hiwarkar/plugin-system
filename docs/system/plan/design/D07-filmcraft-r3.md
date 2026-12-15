# D07 r3 · FilmCraft adapter, delta on revision 2

> **Integrator note (Fable, 15 December 2026).** Task D07 r3, file written 08:28 UTC. Revision 3 of the FilmCraft
> adapter after [R07b](R07b-d07r2-recheck.md): 82 output paths, 24 patches. Reviewed in [R07c](R07c-d07r3-recheck.md):
> blocked for a vote; 15 of 27 sampled path citations point upstream or to the wrong owner; one placement disables GPU
> export for the whole project in a first release. [Revision 2](D07-filmcraft-r2.md) stays so that review citations
> keep resolving. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D07r3 · plugins-filmcraft 9a5b06ca4b9f · plugins-craft-libs 51a9d4eea55d ·
plugins-effectcraft 212e73e0a0af · plugins-photocraft f488dbacd4bb.
Astra Medium design draft; source reading only; unreviewed.

Base is w4/D07-filmcraft-r2.md, 579 lines (count), identical to w5/D07r2. Replace conflicting r2 rules below.
Numbers are counts unless dates, pins, identifiers, versions, source lines or labelled fixture quantities.
Unchanged sections: Scope and common handoff · Audio and timed text · D38 simplification trials ·
Impact and remaining decisions.

## Dispositions

24 finding groups (count), 20 A, 3 C, 1 O and 0 rejected (counts).
A = accepted, C = accepted with change, O = open.
The contract rows accept the scheduling objection while leaving the specified approvals open.

|R07b finding|Disposition|Answer|
|---|---|---|
|§1 size, 40 exact checks including C1–C10|A|Base and evidence|
|§1 W59 import attribution|C|Outputs, actual XML exporters rather than OTIO|
|§1 I8 and repeated old-object limitation|A|Evidence|
|§1 audio clamp citation|A|Time|
|§2 M1–M9, alias, custody, exclusions|A|Outputs and refusal windows|
|§2 missing outcomes, family IDs and 12 traces|C|Outputs, distinguish scope, prior signal and Pending|
|§3 W16, W42, W50 untraced|A|Refusal windows 1|
|§3 direct render and M4|A|Admission|
|§3 M1, W65–67, disposable autosave ambiguity|A|Refusal windows 2|
|§3 W40/W45 and decoder timing|A|Refusal windows 3|
|§3 web topology|A|Refusal windows 4|
|§3 sibling exposure|A|Refusal windows 5|
|§4 ramp and reverse skew|A|Time|
|§4 never decodes, proposed compatibility delivery|C|Time, strict before delivery|
|§5 acyclic baseline, N6 exit and split accounting|A|Patch order|
|§5 FC-U2 and R11 edges|A|Patch order|
|§5 A11 and A12 analysis holes|A|Attachments and J1|
|§5 seven contract approvals|O|Contract decisions|
|§6 target blockers and panel owner|A|Coverage|
|§7 I5 and U7 table-only, warm multicam|A|Transition, admission and W08|
|§7 §5c and §6 P2 overclaim|A|Admission and refusal windows|
|§8 attachment mapping and A02 hold|A|Attachments|
|§8 transition choice|A|Transition|
|§8 persistence block and required exit tests|A|Patch order and evidence|

## Evidence

I8 becomes accepted. Local no-lazy-fetch diff from 05825bc05f5a to 9a5b06ca4b9f completed with
387 files, 27,737 insertions and 5,663 deletions (counts). Delete both old missing-object claims.
Retain R07b's 40 exact citations (count) as reviewed evidence. Its 12 checks (count) report 10 omissions
and 2 previous buffers (counts). W09 also retains a signal while waiting, W50's error concerns Pending,
and W60 substitutes a transition. None demonstrates a general missing-effect refusal.

## Outputs

Keep r2's per-format branches and tests. Replace the writer index with these 82 paths (count), including
W74–82 = M1–9 in order. F numbers are local ordinals of R11's FC bullets in printed order, including
14 reached, 24 bypassed and 3 unknown (counts). X denotes a named extension outside those 41 families
(count), with the path itself as extension ID. A plus marks an extra branch beside the listed family.
S numbers are FC-only ordinals in SINK1.tsv. Each has one primary home here, even where guards compose.
SINK1 credited 53 and left 21 uncovered (counts). This index binds all 74 (count), adding those 21
(count) by rule, with 0 unmapped (count). The 9 additions (count) to r2 are a separate comparison.
Of the 21, map S3,38–40,49–52,64,65,68–70,73 to existing FC consumer groups (14, count).
Make S54,56,59,60,74 explicit variants (5, count) and add S57–58 under M3 (2, count).
This is a grouping by responsibility, not a claim that r2 named every variant.
Do not add the two inventories. Execution remains unverified.
SINK1's broader failure column still has 33 unknowns (count). This table asks specifically about a missing ID.

Today U = unfiltered picture or dry audio, B = earlier buffer possible, R = raw or fixed input outside
the effect, S = structural or lifecycle operation with no effect evaluation, ? = unknown. Combinations
show different arms. U on a downstream consumer follows the ordinary CPU or mix path, without claiming
a tested backend. A structural transfer can lose data. No preservation guarantee follows from S.
After = action on failed qualification. All affected routes default to refusal before publication, even
when a row describes later admission. Raw requires proved scope and source. D47 owns output closure types.

|Path|Branch|R11 F|S|Today|After|Entry or consumer|
|---|---|---|---|---|---|---|
|W01|Program worker|01|1|U|Reject before cache and paint|plugins-filmcraft/crates/ui-egui/src/frames.rs:1525|
|W02|GPU plan/resident|02|2|?|Decline before submit, require qualified CPU|plugins-filmcraft/crates/render/src/plan.rs:261|
|W03|RAM/recent/nearest and export preview|03+|3,73,54|B|Clear stale textures including export pane|plugins-filmcraft/crates/ui-egui/src/app/textures.rs:20|
|W04|Source monitor|04/05|4|R/U|Raw outer only, reject invalid nest|plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:613|
|W05|Trim A/B|06/07|5|R/U/B|Clear failed side and nearby fallback|plugins-filmcraft/crates/ui-egui/src/panels/trim_monitor.rs:50|
|W06|Bin poster|08/09|6|R/?|Reject unproved inner or stale poster|plugins-filmcraft/crates/ui-egui/src/panels/project_views.rs:381|
|W07|Timeline tile|08/10|7|R/?|Require exact angle and trim or blank|plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:245|
|W08|Grid and Edit Cameras|13/14|11,12|U/?|Invalidate warm grid and thumbnail on angle, descendant or grant generation change|plugins-filmcraft/crates/render/src/multicam.rs:73|
|W09|SDR scopes|16/17|14|U/B|Clear prior signal at invalidation|plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82|
|W10|HDR scopes|16/17|15|U/B|Reject stale PQ signal|plugins-filmcraft/crates/engine/src/scopes.rs:33|
|W11|Source grab|11/12|8|R/U|Raw or reject failed inner before write|plugins-filmcraft/crates/engine/src/keyboard.rs:624|
|W12|Program grab|11|9|U|Abort still and optional import|plugins-filmcraft/crates/engine/src/keyboard.rs:624|
|W13|CLI still|11|10|U|Stop before encode and file|plugins-filmcraft/apps/filmcraft-cli/src/main.rs:598|
|W14|Headless MCP still|11+|51|U|Reject before inline reply|plugins-filmcraft/crates/automation/src/server.rs:456|
|W15|App capture, crop and screenshot file|40+|50,52,68|B|Deny unqualified display capture and file|plugins-filmcraft/crates/automation/src/server.rs:456|
|W16|Command forwarding|41|-|?|Switch off delegated dispatch|plugins-filmcraft/apps/filmcraft-cli/src/main.rs:225|
|W17|Apply Match|15|13|U|Reject edit if either prefix fails|plugins-filmcraft/crates/engine/src/color.rs:517|
|W18|LUT cube|X|-|R|Native grade only, deny stack bake|plugins-filmcraft/crates/engine/src/color.rs:154|
|W19|Mask tracker|34|37|R|Discard stale source or target edit|plugins-filmcraft/crates/engine/src/masks.rs:668|
|W20|Video preview publication|18|16|U|Discard segment and index change|plugins-filmcraft/crates/engine/src/previews.rs:704|
|W21|Video preview hit|19|17|B|Reject stale bytes before plan bypass|plugins-filmcraft/crates/engine/src/previews.rs:529|
|W22|Audio preview publication|20|18|U|Discard incomplete WAV and index|plugins-filmcraft/crates/engine/src/previews.rs:751|
|W23|Audio preview splice|20|19|B|Reject invalid span before playback|plugins-filmcraft/crates/engine/src/previews.rs:410|
|W24|Proxy creation|21|20|R/?|Raw only, hold processed proxy|plugins-filmcraft/crates/engine/src/proxies.rs:180|
|W25|Attach/read proxy and PC footage|21+|21,67,53|R/?|Require source verdict even on warm hits|plugins-filmcraft/crates/engine/src/proxies.rs:690|
|W26|Ingest replacement|21+|-|R|Refuse changed source or implicit bake|plugins-filmcraft/crates/engine/src/proxies.rs:624|
|W27|Playback ring and AudioWorklet|30+|31,56|U|Fence drain, silence with status, web off|plugins-filmcraft/crates/ui-egui/src/audio.rs:46|
|W28|Scrub/shuttle/reverse|30|32|U|Disable unqualified modes|plugins-filmcraft/crates/ui-egui/src/scrub.rs:236|
|W29|Source audio, scrub and peaks|31+|33,34,55,74|R/U/B|Raw label, clear old nested peaks on mix change|plugins-filmcraft/crates/ui-egui/src/source_playback.rs:63|
|W30|Essential Sound|33|36|U|Discard unproved measurement|plugins-filmcraft/crates/engine/src/essential_sound.rs:289|
|W31|Normalize Mix|33|38|U|Refuse fader edit|plugins-filmcraft/crates/engine/src/sequence_extras.rs:222|
|W32|ASR and transcript cache|34+|65|R|Reject stale model or media at publication|plugins-filmcraft/crates/engine/src/transcript.rs:358|
|W33|Transcript file|X|-|S|Require approved record or refuse|plugins-filmcraft/crates/engine/src/transcript_export/mod.rs:105|
|W34|Caption overlay|X|-|S/U|Reject stale cues and underlying picture|plugins-filmcraft/crates/render/src/lib.rs:338|
|W35|Caption file|X|64|S|Refuse stale projection|plugins-filmcraft/crates/engine/src/captions.rs:466|
|W36|Movie sidecar|29|26|S|No early write, settle with movie|plugins-filmcraft/crates/engine/src/export_tools.rs:509|
|W37|Caption to graphic|X|-|S|Reject stale conversion before edit|plugins-filmcraft/crates/engine/src/graphic_templates.rs:938|
|W38|Template thumbnail|X|-|?|Reject unproved render or warm PNG|plugins-filmcraft/crates/engine/src/graphic_templates.rs:171|
|W39|Template transfer|38+|-|S|Refuse unsupported closure|plugins-filmcraft/crates/engine/src/graphic_templates.rs:444|
|W40|Queue, quick, CLI and direct job|22/23/29|30|U|Check same snapshot twice before work|plugins-filmcraft/crates/engine/src/export_tools.rs:545|
|W41|CPU pipeline|22/23|22|U|Reject failed input or finished planes|plugins-filmcraft/crates/export/src/pipeline.rs:288|
|W42|Float/mixed GPU|24|23|?|Off before renderer selection|plugins-filmcraft/crates/export/src/registry.rs:174|
|W43|Direct GPU RGBA|25|24|?|Off before bypass|plugins-filmcraft/crates/export/src/pipeline.rs:297|
|W44|Software H.264 and rewind|22/28|-|U|Abort either failed pass|plugins-filmcraft/crates/export/src/encoders.rs:504|
|W45|Prepared YUV|26|25|B|Disable affected reuse|plugins-filmcraft/crates/export/src/encoders.rs:375|
|W46|Hardware H.264 and HEVC|22+|-|U/?|Hold each unproved backend|plugins-filmcraft/crates/platform/src/hardware_encode.rs:128|
|W47|AV1 NVENC|22|-|U/?|Hold unproved input and packet path|plugins-filmcraft/crates/platform/src/nvenc/export.rs:325|
|W48|ProRes/DNxHR/APV/MJPEG|22|-|U/?|Reject unqualified precision or alpha|plugins-filmcraft/crates/export/src/encoders.rs:187|
|W49|Movie mux and MXF set|22/29/32|29|U|Abort on missing packet, drain or member|plugins-filmcraft/crates/export/src/settings.rs:548|
|W50|Pending export|27+|-|U desktop, ? web|Desktop Pending aborts, web off|plugins-filmcraft/crates/engine/src/export_tools.rs:573|
|W51|GIF|23|28|U|Reject partial animation|plugins-filmcraft/crates/export/src/run.rs:215|
|W52|Numbered frames|23/29|27|U|Reject incomplete set or reused name|plugins-filmcraft/crates/export/src/format.rs:191|
|W53|WAV/AIFF/FLAC|32|35|U|Require full qualified span|plugins-filmcraft/crates/export/src/run.rs:150|
|W54|AAC and MP3|32|71|U|Reject failed flush or input|plugins-filmcraft/crates/export/src/aac_out.rs:77|
|W55|Movie audio and loudness store|32|69,70,72|U|Reject stale store on write and reuse, verify mux|plugins-filmcraft/crates/export/src/settings.rs:654|
|W56|Output open, flush, report|29|-|S|No public truncate or success before commit|plugins-filmcraft/crates/export/src/output.rs:46|
|W57|AAF picture mixdown|35|40|U|Hold until set and original rendition proved|plugins-filmcraft/crates/engine/src/aaf_omf.rs:365|
|W58|AAF/OMF WAV, linked and payload|36/37|39,41,42|U/R/S|Hold processed bounce, refuse incomplete linked set|plugins-filmcraft/crates/engine/src/aaf_omf.rs:176|
|W59|FCP7 XML and FCPXML|37|43|S|Reject unsupported projection before write|plugins-filmcraft/crates/interchange/src/timeline_model.rs:1313|
|W60|EDL including per-track|37|44|S, dissolve substitution|Reject loss before first track|plugins-filmcraft/crates/interchange/src/lib.rs:606|
|W61|OTIO|37|45|S|Refuse unproved extension round trip|plugins-filmcraft/crates/interchange/src/timeline_model.rs:934|
|W62|ALE and essence extraction|37+|48|R/S|Raw only, fail invalid adoption|plugins-filmcraft/crates/engine/src/project_tools.rs:873|
|W63|Selection, template, import, duplicate|38|46,47|S|Reject incomplete closure or copied IDs|plugins-filmcraft/crates/engine/src/project_tools.rs:680|
|W64|Manager collect/consolidate|39|49|S/B|Reject approximate trims and stale preview copy|plugins-filmcraft/crates/engine/src/project_manager.rs:28|
|W65|Flat/folder save and backup|38+|-|S|Fence floor and destination before replace|plugins-filmcraft/crates/engine/src/commands.rs:5823|
|W66|Autosave, rotation and clean exit|X|-|S|Suspend whole write and pruning|plugins-filmcraft/crates/engine/src/autosave.rs:1039|
|W67|Recovery, browser snapshot, restore/copy|X|59,60,61,62,63|S|Fence pointer and restore, browser off|plugins-filmcraft/crates/engine/src/autosave.rs:706|
|W68|Settings, styles and export presets|X|-|S|Reject private state transfer|plugins-filmcraft/crates/engine/src/settings/schema.rs:755|
|W69|Media Browser hover/thumb|08+|-|R/?|Require source verdict before upload|plugins-filmcraft/crates/ui-egui/src/panels/media_browser/entries.rs:13|
|W70|Scene Detect|34|-|R|Reject stale splits|plugins-filmcraft/crates/engine/src/scene_detect.rs:143|
|W71|Stabilizer path|34+|66|R/?|Reject uncertain inner demand or stale adoption|plugins-filmcraft/crates/render/src/vfx.rs:234|
|W72|Gain peak|33+|-|R|Reject incomplete scan|plugins-filmcraft/crates/engine/src/mixer.rs:1197|
|W73|Generated still import|X|-|S|Recheck adoption independently|plugins-filmcraft/crates/engine/src/keyboard.rs:676|
|W74|Effect preset library, export and apply|X|-|S|Deny private transfer in either direction|plugins-filmcraft/crates/engine/src/presets.rs:233|
|W75|Long-export cancel deletion|29+|-|S|Disable inferred deletion, private members only|plugins-filmcraft/crates/automation/src/long_job.rs:170|
|W76|Web download, virtual write and host handoff|29+|57,58|S|Off before any write or transfer|plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365|
|W77|MCP render_preview|11+/40|-|U/B|Same denials as frame and capture|plugins-filmcraft/crates/automation/src/server.rs:420|
|W78|XMP sidecar|X|-|S|Item metadata only, deny placement data|plugins-filmcraft/crates/engine/src/project_tools.rs:1292|
|W79|Lumetri grid PNG|X|-|R|Fixed native samples only|plugins-filmcraft/crates/engine/src/color.rs:508|
|W80|Media-cache cleaning|20+|-|S|Invalidate before removal, never delete staged sets|plugins-filmcraft/crates/engine/src/settings/media_cache.rs:10|
|W81|Long transcript chunks|34+|-|R|Reject stale chunk and manifest|plugins-filmcraft/crates/engine/src/transcript_long.rs:348|
|W82|Narration WAV and placement|X|-|R/S|Native only until generated asset and edit both qualify|plugins-filmcraft/crates/engine/src/narration.rs:210|

The following extra branches share rows above. Export preview selects an older texture at
plugins-filmcraft/crates/ui-egui/src/panels/export_mode/preview.rs:132. Nested peaks can retain an old mix at
plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:268. Fence both on invalidation.
Also fence screenshot files at plugins-filmcraft/crates/ui-egui/src/app/control.rs:205, restore copies at
plugins-filmcraft/crates/format/src/project_folder/recovery.rs:189 and PCM reuse at
plugins-filmcraft/crates/export/src/mix_store.rs:95. W59 also uses
plugins-filmcraft/crates/interchange/src/timeline_model.rs:1327. W61 alone uses the OTIO entry.
In-session clipboards fall under W63, text copy and range drags earn no pixel or placement transfer.

## Admission

N1 changes Run at plugins-filmcraft/crates/engine/src/commands.rs:21 and CommandSpec.run at
plugins-filmcraft/crates/engine/src/commands.rs:35 to require host-issued Authorized<Command> (R13e).
Bind caller, resolved targets, arguments and current grant. Session::execute at
plugins-filmcraft/crates/engine/src/lib.rs:1098 must admit before dispatch. Reauthorize nested calls at
plugins-filmcraft/crates/engine/src/graphics.rs:867 and plugins-filmcraft/crates/engine/src/marker_color_commands.rs:92.
No guest registry invocation. A new handler accepting only raw arguments must fail type checking.

W13 and W14 bypass execute. Require the same caller and target check before direct Program reads at
plugins-filmcraft/apps/filmcraft-cli/src/main.rs:758 and plugins-filmcraft/crates/engine/src/lib.rs:1776.
Guard both read helpers, then file, inline reply or screenshot independently. W77 inherits both modes.
A read-only hint grants nothing. Denial must cause zero provider calls and zero published bytes (counts).

Restrict mutable project/history access to checked owner operations. Until converted, block background adoption,
dynamic trim replay, refresh mutation and project replacement in affected sessions before any mutation at
plugins-filmcraft/crates/engine/src/stabilizer.rs:572, plugins-filmcraft/crates/engine/src/trim.rs:607,
plugins-filmcraft/crates/engine/src/media_watch.rs:423, plugins-filmcraft/crates/engine/src/commands.rs:1831,
plugins-filmcraft/crates/engine/src/commands.rs:5812, plugins-filmcraft/crates/engine/src/commands.rs:5904,
plugins-filmcraft/crates/engine/src/commands.rs:5945 and plugins-filmcraft/crates/engine/src/project_tools.rs:732.
Invalidate on refresh even if mutation is denied. Recheck authority at adoption even after job completion.
P1n intercepts unknown enabled IDs before plugins-filmcraft/crates/render/src/effects.rs:508,
plugins-filmcraft/crates/render/src/audio_fx.rs:307 and plugins-filmcraft/crates/render/src/mixer.rs:569.

## Refusal windows

Sink guards install the following defaults before a placement can enter, including load, paste and undo.
Latch through history, queued work and outstanding caches. Drain or cancel conflicting work before entry.
If scope is uncertain, deny session-wide. Release only after all affected state is gone or the route qualifies.

1. Disable W42/W43 before GPU selection, W50 web stepping before spawn and W16 generic command forwarding
   before dispatch, including command_run. Disable web guest activation. Leave untraced branches off even
   after P8. Native controls on clean projects must still pass.
2. P2 runs only in an isolated disposable copy. Block preset save, library replacement, export and apply at
   plugins-filmcraft/crates/engine/src/presets.rs:902, plugins-filmcraft/crates/engine/src/presets.rs:241,
   plugins-filmcraft/crates/engine/src/presets.rs:1230 and plugins-filmcraft/crates/engine/src/presets.rs:1008.
   Deny W39, W63–68, clipboard, snapshots, queue persistence and recovery, including clean exit. Suspend the
   whole autosave, never strip a placement. Show unsaved status, preserve original and previous recovery.
3. W40 freezes before enqueue. Preflight and render that exact snapshot with original rendition, then recheck
   at start and commit. No affected delivery through P3 or before N7, P4 and P8. Disable W45 until proven.
   Desktop H.264 must stage W36 before visibility and abort on Pending at
   plugins-filmcraft/crates/export/src/run.rs:139. AAF/OMF must include all essence or remain off.
   W75 remove_partial infers names and times. Disable it for these jobs. Only W56 may discard its own
   private set. Cancel beside pre-existing numbered stills must leave every unrelated byte unchanged.
4. Refuse affected web output before virtual insertion, download, OPFS write or embedded callback at
   plugins-filmcraft/apps/filmcraft-web/src/host.rs:168. Downloads cannot be withdrawn. Block AudioWorklet,
   snapshot and recovery adoption at plugins-filmcraft/apps/filmcraft-web/src/audio.rs:132,
   plugins-filmcraft/apps/filmcraft-web/src/recovery.rs:91 and plugins-filmcraft/apps/filmcraft-web/src/lib.rs:238.
5. Before PhotoCraft may emit guest composites, require FC's independent default deny at
   plugins-filmcraft/crates/media/src/still/pcraft.rs:17 plus pool, proxy, thumbnail and writer checks.
   Even with no FC placement, refuse Craft composites and descendants of uncertain origin, invalidate warm
   copies and hold producer distribution to unfenced readers. Reopen only via FR after F1–F3, shared pin,
   archived resave and same-stamp substitution tests. No guest execution by a sibling reader.

## Time

Fixture quantities below are ms labels unless rates or factors. D13a case A uses 25 fps, 2× reverse,
sequence [40,80,120,160,200] and mirrored boundaries [400,320,240,160,80]. Sound uses a sided sample
coordinate, never a picture timestamp. Native reverse subtracts a tick before the picture-only floor at
plugins-filmcraft/crates/project/src/track.rs:213 and plugins-filmcraft/crates/render/src/lib.rs:726.
Audio reads speed and block origin at plugins-filmcraft/crates/render/src/audio.rs:403 and
plugins-filmcraft/crates/render/src/audio.rs:424, then indexes backwards at
plugins-filmcraft/crates/render/src/audio.rs:441. Clip-end clamp is plugins-filmcraft/crates/render/src/audio.rs:216.

|Case|Viewer|Export|Audio|Temporal guest|
|---|---|---|---|---|
|Native ramp 1→3 over 400, query 200|200, out 400|Same native|200, ramp dormant|P2 refuses off-time and keyed-map dependence|
|Activated ramp N5b and P6a|300, out 800 by integral|Same after proof|Same integral at sample rate|Local offsets −2…2 map independently, unequal source spacing|
|Native reverse|[355,255,155,100,30]|Same native|Before 240 at centre, no nominal frame floor|P2 refuses temporal and sound ports, private current picture alone may see 155|
|Strict reverse P4, activated with N5b|[355,315,205,155,75]|Same only on qualified writer|P4 alone leaves skew, P6a uses shared Before boundaries and PCM support|Local −2…2 gets strict vector including 205, linked sound waits for P6a|

P6a removes the inconsistent map for qualified linked work. At centre, picture holds the sample starting
205 while sound reads reverse PCM immediately before 240. Test impulses at block edges and after seek.
No automatic PCM on a picture port. Hold linked activation until both sides qualify.
At request 160 with indexed starts 100/155/205 and 155 never emitted, native fallback may return 100 at
plugins-filmcraft/crates/codecs/src/gop.rs:269. P2 compatibility preview may show 100 without identity credit.
P4 requires actual decoder evidence even for centre and warm hits. After bounded same-ticket retry, refuse
unavailable before encoding. No compatibility delivery. Strict current input can precede P7 temporal offers.

## Transition and attachments

I5 stands. Edit and GPU transition modules were unchanged across the pin comparison. Choose chronological
outgoing/incoming with increasing progress. Pass reverse once as direction to the evaluator. No upstream
swap, progress flip or second GPU reversal. D46 owns peer binding. Keep both side receipts, separate handles,
coverage and linked audio under one cut. Refuse overlap ambiguity, absent required contributors or double
composition. Test asymmetric translucent sides and impulse direction through CPU, plan and final writer at
plugins-filmcraft/crates/render/src/lib.rs:263 and plugins-filmcraft/crates/render/src/plan.rs:749.

|Attachment|Landing patch and limit|
|---|---|
|A01 clip raster|P1g after P2a, private current only|
|A02 adjustment|Held without patch until backdrop, nested and plan equivalence|
|A03 transition|P3 after exact handles|
|A04 picture generator|P5|
|A05 sound generator|P6a for PCM, J1 for asset adoption|
|A06 graphic/title|P5, no arbitrary panel|
|A07 clip insert|P6a offline, P6b live|
|A08 strip insert|P6a offline, P6b live|
|A09 sound transition|P3 geometry plus P6a law|
|A10 cues|P6a projection, J1 for authored proposals|
|A11 jobs and edits|J1, previously unscheduled|
|A12 export processing and analysis|P8 picture, P6a audio, J1 analysis adoption|
|A13 codec/local sink|P8 broker, individual profiles held until certified|

J1 follows D44. Bind document incarnation, revision, selection, target occurrences, principal and review
generation. Reduce a bounded proposal privately, including linked changes and orphan cleanup. Check actual
diff and current authority at publication. Allocate IDs outside undo snapshots. Start with occurrence rename.
Publish one undo step or leave project, selection, events and history unchanged. Generated media stays private
until adoption can settle with the edit. Otherwise refuse. Live edit_group rollback cannot retract a file.
See plugins-filmcraft/crates/engine/src/lib.rs:1318, plugins-filmcraft/crates/engine/src/lib.rs:1409 and
plugins-filmcraft/crates/engine/src/narration.rs:253.

## Patch order

24 patches (count) = r2's 22 plus restored FC-U2 and new J1 (counts). D11 FC-N5 splits into N5a/b,
FC-P2 becomes P2a before P1g. G means Sink guards, FR means Footage reader. Phase names belong to D11.
Size estimates describe scope. S is a local change, M crosses modules, L crosses subsystems or formats.
Owner is the lead file. Retain r2's supporting files and probes. Hard means landable without guest or kit
code, including inert fences and native tests. It does not certify old releases or grant plugin access.

|ID|Owner and responsibility|Size|Depends on|Phase|Hard|
|---|---|---|---|---|---|
|N1|plugins-filmcraft/crates/engine/src/commands.rs:35 admission and direct reads|L|—|P0|yes|
|P1n|plugins-filmcraft/crates/render/src/lib.rs:659 unknown dispatch|M|—|P0|yes|
|N2|plugins-filmcraft/crates/format/src/autosave.rs:138 disjoint retention|S|—|P0|yes|
|N3|plugins-filmcraft/crates/engine/src/autosave.rs:706 recovery roots|M|—|P0|yes|
|N4|plugins-filmcraft/crates/engine/src/commands.rs:5823 overwrite fence|M|N1 N3|P0|yes|
|G|plugins-filmcraft/crates/ui-egui/src/frames.rs:1525 all W guards and switches|L|N1 P1n N2 N3 N4|P0|yes|
|N5a|plugins-filmcraft/crates/project/src/track.rs:212 inert clock facade|L|P1n X13|P0 start, by phase P5|yes|
|N6|plugins-filmcraft/crates/export/src/encoders.rs:438 disable unsafe reuse|M|X5 native red case|P0 probe, by P5|yes|
|N7|plugins-filmcraft/crates/codecs/src/gop.rs:269 expected versus emitted index|M|—|P0 start, by phase P5|yes|
|FC-P0|plugins-filmcraft/crates/engine/src/settings/schema.rs:755 gated discovery|M|G N1 K-04 K-07|P2|no|
|FC-U1|plugins-filmcraft/crates/project/src/effect.rs:224 owned lanes|M|FC-P0|P2|no|
|P2a|plugins-filmcraft/crates/render/src/preview.rs:307 checked consumers|L|G FC-P0 K-06|P2|no|
|P1g|plugins-filmcraft/crates/render/src/lib.rs:659 private raster|L|P1n FC-P0 FC-U1 P2a K-06 K-08 X7 native|P2|no|
|P7|plugins-filmcraft/crates/format/src/lib.rs:101 carrier and rollback|L|P1g N2 N3 N4 SL-1 SL-4 K-09 X8|P3|no|
|FR|plugins-filmcraft/crates/media/src/still/pcraft.rs:17 positive sibling reader|M|G SL-4 F1–F3 re-pin|P3 or later, before reads|no|
|P4|plugins-filmcraft/crates/media/src/lib.rs:264 strict picture identity|L|P2a P1g N5a N7 K-11 K-13|P5 before P8|no|
|P8|plugins-filmcraft/crates/export/src/output.rs:46 delivery broker|L|P2a P7 P4 N6 N7 K-10 K-10j X5 X6|P5|no|
|N5b|plugins-filmcraft/crates/project/src/track.rs:213 exact activation|L|N5a P4 P7 D24|P7|no|
|P3|plugins-filmcraft/crates/render/src/transitions.rs:44 cut binder|L|P2a P4 N5b D46|P7|no|
|P5|plugins-filmcraft/crates/render/src/graphic_clip.rs:656 title and generator|L|P2a P7 P3 file order|P7|no|
|P6a|plugins-filmcraft/crates/render/src/audio.rs:114 offline sound and cues|L|P4 N5a N5b P3 P8|P7|no|
|P6b|plugins-filmcraft/crates/ui-egui/src/play_ahead.rs:126 desktop live worker|L|P6a X1|P7+|no|
|FC-U2|plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:321 Program handles|M|K-14 FC-U1 P1g|P8|no|
|J1|plugins-filmcraft/crates/engine/src/lib.rs:1318 private edits and job adoption|L|N1 P7 P8 P6a D44|P9|no|

P0 exit requires 6 patches (count), N1, P1n, N2, N3, N4 and G. The other 3 native patches (count)
N5a, N6 and N7 can start then, making 9 hardening candidates (count). N6's failing X5 probe belongs
in P0. Its fix may follow because W40 and W45 remain closed. N5a stays inert through carrier freeze.
Use PS1 T1–T3 against archived rotation, recovery cleanup and contested originals. If an old process
can overwrite despite new code, block durable release. Roll back via protected prior copy, never downsave.

Require X7 native on G before P2. For each W row run healthy, missing and revoked controls at actual
handoff. Prime stale buffers, change only grant or source, poison same-length planes across rewind and
verify no result, edit or public file. For switched paths assert zero entries (count) at the first unsafe
call. Remove each guard in the fixture and require a failing test. Run guest X7 with K-18 after P1g.
Use disposable X5/X6 before delivery, X8 before writes and K-16 before any saved-result reuse.
Split K-19 into wire evidence before P2 exit, carrier vectors before P3 exit and delivery checks after P8.
EC-P3 is a comparison only. Advance K-11 and K-13 prerequisites with P4 or delay FC delivery beyond P5.
Do not advance ramp activation or temporal offers with the decoder. Serialize P4 before N5b, P3 and P6a.
FC-U2 must cancel stale gestures and commit a successful drag in one undo step. It grants no panel surface.

## Contract decisions

Seven review holds (count). These are design dependencies, separate from passing implementation tests.

|Patch|Decision needed and interim rule|
|---|---|
|FR|PhotoCraft and craft-doc must settle F3 manifest revision 1 versus 2 with archived resave evidence. Keep G deny.|
|P7|Freeze shared opaque carrier, floor, copy closure and rollback vectors across unlike readers. No durable placement meanwhile.|
|N5b|D24 owners must bound exact arithmetic, sided maps and linked activation. Keep dormant curves.|
|P3|Ratify chronological plus direction across D46 and sound. This draft chooses it exclusively. No normalized alternative.|
|P4|D13a must settle who certifies emitted identity through decoder, cache and conversion. No strict offer meanwhile.|
|P8|Settle atomic directory versus recoverable journal per destination. Refuse unsupported sets and all affected browser output.|
|FC-P0|Kit must freeze K-04 exact-digest enablement and K-07 caller admission. Discovery remains inert.|

## Coverage

XPR.tsv rows 2–21 in order. Status is unchanged by design alone. Panel extensions are explicitly out of
scope for the FC UI owner. J1 assigns adoption work without claiming that a target's full workflow fits.

|Target|Status|First blocker after r3|
|---|---|---|
|T-PR-010 Seamless Transitions|unknown|Confirm bundled installer contents before classifying linked handles|
|T-PR-011 CINEPUNCH|gap|D24 activation for linked picture, overlay and sound|
|PR023 Phantazma|gap|D24 linked look and sound timing|
|T-PR-012 BASE|gap|No extension panel surface|
|T-PR-001 RoyalPixels|gap|D24 cut/trim activation, then panel|
|PR017 AutoCut|gap|J1 atomic ripple and caption proposal|
|PR015 AutoPod|gap|D24 multicam evidence before J1 cuts|
|PR076 PrimCut|gap|Kit model and transcript override provenance before J1|
|PR083 BRAW Studio|cannot|Vendor raw development outside approved scope|
|PR041 Neat Video|gap|P4 strict temporal evidence and signed GPU budget|
|PR032 Continuum|cannot|Independent windows and tracking surface excluded|
|T-PR-002 RX|gap|J1 repaired-media adoption after qualified offline audio|
|T-PR-003 Clarity Vx|gap|D32 live model budget and P6b lead proof|
|PR092 Artlist|cannot|Network prohibited|
|PR031 Sapphire|gap|D46 peer stage and saved editable graph qualification|
|PR020 Animation Composer|gap|No panel surface for title workflow|
|PR037 CineMatch|gap|J1 approved profile and match edit|
|PR036 Nitrate|routed|P8 real writer and grain clock proof still due|
|PR016 FireCut|cannot|Network prohibited|
|T-PR-004 MX Creative Console|cannot|Device access excluded|

## Open objections and limits

D40 equality needs trustworthy external byte identity and evidence from actual consumption per R40.
A file stamp, requested timestamp or previously exported file cannot establish current validity.
Refuse if immutable input, fresh verification or independent consumption evidence is unavailable.
Reinstall must not turn historical output into a current cache or implicit authored conversion.
D47 is in progress. No completed D47 interface assumed. The family join is a design inventory,
not an exhaustive dynamic trace. GPU mixed execution, web retry and arbitrary command destinations
remain unresolved. No runtime, backend, archived-reader, crash, rollback, model or product tests ran.
No claim that current builds enforce these gates or that the seven contracts have been agreed.
