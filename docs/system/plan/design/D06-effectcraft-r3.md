# D06 r3 · EffectCraft adapter, delta on revision 2

> **Integrator note (Fable, 15 December 2026).** Task D06 r3 (Astra Medium), file written 08:45 UTC. Revision 3 of the
> EffectCraft adapter, a delta on [revision 2](D06-effectcraft-r2.md) after [R06b](R06b-d06r2-recheck.md) and the
> route [census](SINK1.md). All 96 routes get a policy; 19 patches, 8 in the first phase. Writer's count for the 100
> After Effects cases: 7 routed, 17 need a named native change, 76 gaps. Default unmanaged 8-bit projects refuse the
> proposed Image contract, Glow included. A review (packet PK-EC) has returned and is not recorded yet: not ready for
> a vote. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task D06r3 · plugins-effectcraft 212e73e0a0af · plugins-craft-libs 51a9d4eea55d · plugins-filmcraft
9a5b06ca4b9f · plugins-photocraft f488dbacd4bb. Astra Medium design draft; source reading only; unreviewed.

## 0. Scope

D04 r2 governs. Apply these replacements to D06 r2. No whole section survives unchanged. Dates, pins, lines, format
names, settings and IDs identify evidence. All quantities including fixture values, depths and thresholds are counts in
the indicated units. Sizes are design judgments. No measurements. Ship refusal before guest admission. Start with a
disposable desktop CPU viewer. Preserve unavailable edits. A new path is closed until registered. D07 r3 and D08 r3
share the obligation, not EC's native call sites.

## 1. Corrections at the pin

An effect field in derived Debug usually reaches layer and reachable comp hashes. Prefix stops, quiet layers, footprints
and handwritten analysis differ. No stable external build or authority identity follows from Debug. Registry time flags
can change eligibility. See plugins-effectcraft/crates/render/src/cache.rs:795,
plugins-effectcraft/crates/render/src/cache.rs:830 and plugins-effectcraft/crates/render/src/disk_cache.rs:2095.
Expression samples include comp geometry and parent transforms for post-effect comp space, with motion blur off
(plugins-effectcraft/crates/expr/src/sample.rs:47 and plugins-effectcraft/crates/expr/src/sample.rs:90). R24 covers
Save/Copy, scopes and capture via plugins-effectcraft/crates/engine/src/session/render.rs:18. Layered writers start
fresh with expressions and acceleration at plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:42. Check full and
solo separately.

## 2. Entry and removal

Desktop loads folder, installed library and optional helpers at plugins-effectcraft/apps/effectcraft/src/main.rs:583.
Stock CLI/MCP wires hooks without startup loads at plugins-effectcraft/apps/effectcraft-cli/src/main.rs:528. Unresolved
enabled IDs drop out. Explicit permitted load at plugins-effectcraft/crates/engine/src/cmd/effect.rs:37 or live bridge
at plugins-effectcraft/crates/automation/src/backend.rs:345 can see registered effects. Frame writes exist at
plugins-effectcraft/crates/automation/src/backend.rs:341. CLI movie rejects bridge, starts new or existing queue at
plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1109. Keep headless discovery inert. Require an explicitly admitted
local session for execution, otherwise refuse. At cutover remove r2 §2 loaders and callers including menu, picker,
command, library settings, startup, registration and host hooks. Check
plugins-effectcraft/crates/engine/src/menus.rs:1038, plugins-effectcraft/crates/ui-egui/src/menus/frontend.rs:676,
plugins-effectcraft/crates/engine/src/system/library.rs:1166 and plugins-effectcraft/crates/host/src/lib.rs:111. Keep
hardware video and native scripts separate.

D13b r3 §§1–2 owns permission semantics. No raw guest Session, network or fallback to ambient authority.

|Boundary today|EC change|
|---|---|
|Public run pointer plugins-effectcraft/crates/engine/src/cmd.rs:117|Private handler takes authorized command and scoped draft. Bind operation, fields, target and origin.|
|Gate taken or bypassed plugins-effectcraft/crates/engine/src/session/dispatch.rs:11 and plugins-effectcraft/crates/engine/src/session/dispatch.rs:85|Remove optional bypass. UI-only checks at plugins-effectcraft/crates/ui-egui/src/menus/invoke.rs:234, drag, scripts and automation carry original intent through deferred calls.|
|Nested setter plugins-effectcraft/crates/engine/src/cmd/nav_more.rs:96|Authorize child in same draft, check full diff or abort.|
|Public project/history plugins-effectcraft/crates/engine/src/lib.rs:107 and edit plugins-effectcraft/crates/engine/src/session/edit.rs:12|Private storage, immutable reads, checked commit and history only.|
|Swaps plugins-effectcraft/crates/ui-egui/src/app/frame.rs:94 and plugins-effectcraft/crates/ui-egui/src/app/input.rs:92|Remove ambient gate at plugins-effectcraft/crates/engine/src/lib.rs:305. Carry footage scope per event.|
|Skipped ID plugins-effectcraft/crates/render/src/pipeline.rs:914, empty slot plugins-effectcraft/crates/effects/src/plugin.rs:707, failure there at line 728|Resolve expected stack before filtering. Missing, Unavailable or Failed stops it. Only authored off bypasses. Trap one of two same-ID groups and distinguish both outcomes.|
|Thumbnail plugins-effectcraft/crates/engine/src/session/render.rs:87, disk plugins-effectcraft/crates/ui-egui/src/frames.rs:2155|Authorize before lookup, on insertion and actual display.|
|Worker plugins-effectcraft/crates/engine/src/render_queue.rs:785, remote plugins-effectcraft/crates/engine/src/background/remote.rs:448|Spawn with frozen authorized input, recheck reads, resume reply and publication. Status drain at line 854 cannot authorize work.|

## 3. Output index

S = EC data ordinal in SINK1.tsv. Counts 67 previously bound across drafts, 29 additions (+), 0 unmapped, 96 total.
R06b's 8 groups split into 16 rows S56–71. The remaining 13 additions are separate. Paired cells correspond in order. F
= R11 EC bullet ordinal (counts 18 reached, 23 bypass, 3 uncertain). X extends that release inventory. D47 EC atlas owns
the function join (counts 66 functions, 11 shared, 55 standalone). Retain its primary P publish, A adopt, K reuse and
failure letter. R refuses with named cause and old destination intact, V permits only authorized time-labelled stale
display, clears on lost authority or pin, M sends marked silence, S preserves editable state only, K discards or misses.
Numerical views clear. No capture from stale display. An exclamation mark closes that affected route even on success
until separately qualified. Disable entire operation with placements present when scope is uncertain. Raw sources
require independent proof. Today follows SINK1 failure class, B earlier buffer including stale reuse risk, U unfiltered,
E empty, L loss error with deliberate override, ? unknown (40 count). These are risks, not observed runs. Missing ID on
cold CPU skips the effect, a failed slot keeps input. Neither guarantees a warm hit is current.

|S|Route|F|Today|Gate and failure|Boundary|
|---|---|---|---|---|---|
|1|Composition viewer CPU|1|B|PV|plugins-effectcraft/crates/ui-egui/src/frames.rs:2187|
|2|Composition viewer GPU|3|?|PV!|plugins-effectcraft/crates/ui-egui/src/frames.rs:2187|
|3<br>4|Composition thumbnail<br>Footage thumbnail|4/5<br>6|?|PV|plugins-effectcraft/crates/engine/src/session/render.rs:116<br>plugins-effectcraft/crates/engine/src/session/render.rs:131|
|5|Scopes|7|B|PV|plugins-effectcraft/crates/engine/src/cmd/panels_cmds.rs:166|
|6|Take Snapshot|8|B|KK|plugins-effectcraft/crates/engine/src/cmd/viewer_cmds.rs:169|
|7|Locked viewer / stand-in|2|B|PV|plugins-effectcraft/crates/ui-egui/src/frames.rs:1193|
|8<br>9|Desktop frame cache hit<br>Desktop frame cache insert|2<br>1|?<br>B|KK|plugins-effectcraft/crates/ui-egui/src/frames.rs:2156<br>plugins-effectcraft/crates/ui-egui/src/frames.rs:2195|
|10<br>11|Frame cache packed read<br>Frame cache packed write|2|?|KK!|plugins-effectcraft/crates/render/src/disk_cache.rs:1308<br>plugins-effectcraft/crates/render/src/disk_cache.rs:1361|
|12|Browser viewer frame reply|10/11|U|PV!|plugins-effectcraft/crates/engine/src/background/remote.rs:456|
|13|Expression sampleImage result|12–14|E|AR|plugins-effectcraft/crates/expr/src/sample.rs:128|
|14<br>15|Auto-trace<br>Scene detection|15/16|E<br>?|AR!|plugins-effectcraft/crates/engine/src/cmd/autotrace.rs:119<br>plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:50|
|16<br>17|Camera analysis<br>Roto analysis|17|?|AR!|plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:195<br>plugins-effectcraft/crates/engine/src/analysis/roto.rs:538|
|18<br>19|Save Frame As PNG<br>Queue Save Frame As|21<br>26|B|PR|plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:273<br>plugins-effectcraft/crates/engine/src/cmd/comp_more.rs:248|
|20|Copy Frame|21|B|PR|plugins-effectcraft/crates/ui-egui/src/app/clipboard.rs:7|
|21|Create Proxy: movie bake|22|B|PR!|plugins-effectcraft/crates/engine/src/cmd/proxy.rs:199|
|22|Set Proxy After Render|23|?|AR!|plugins-effectcraft/crates/engine/src/render_queue.rs:953|
|23<br>24|Queue movie: CPU/host conversion<br>Queue H.264: direct GPU YUV|25<br>28|B<br>?|PR<br>PR!|plugins-effectcraft/crates/export/src/encode.rs:396|
|25|Queue picture sequence|26|B|PR|plugins-effectcraft/crates/export/src/lib.rs:376|
|26<br>27|Queue GIF<br>Queue WebM|27<br>25|B<br>?|PR|plugins-effectcraft/crates/export/src/lib.rs:505<br>plugins-effectcraft/crates/export/src/webm.rs:274|
|28|Queue Skip Existing|29|B|PR!|plugins-effectcraft/crates/export/src/pipeline.rs:1036|
|29<br>30|Layered PSD export<br>Layered EXR export|30/31|B|PR!|plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:119<br>plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:169|
|31|Lottie / dotLottie export|32|U|PR!|plugins-effectcraft/crates/engine/src/cmd/lottie.rs:15|
|32|Template browser thumbnail|34|?|KK!|plugins-effectcraft/crates/engine/src/home/templates.rs:499|
|33<br>34|Save as Template poster<br>Essential Graphics poster|33|?|PR!|plugins-effectcraft/crates/engine/src/home/templates.rs:902<br>plugins-effectcraft/crates/engine/src/cmd/essential.rs:886|
|35|Puppet overlay geometry|18|?|PV!|plugins-effectcraft/crates/engine/src/cmd/puppet.rs:32|
|36|Content-Aware Fill adopted layer|19/20|?|AR!|plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:521|
|37<br>38|Idle-time frame persistence<br>Disk frame re-key|35<br>36|?<br>B|KK!|plugins-effectcraft/crates/ui-egui/src/frames.rs:1388<br>plugins-effectcraft/crates/ui-egui/src/frames.rs:1480|
|39|Read composition proxy|24|B|KK!|plugins-effectcraft/crates/render/src/pipeline.rs:1012|
|40<br>41|Control render.frame reply<br>Control render.frame PNG file|39|B|PR!|plugins-effectcraft/crates/ui-egui/src/control.rs:855<br>plugins-effectcraft/crates/ui-egui/src/control.rs:899|
|42<br>43|Control screenshot reply<br>Control screenshot file|40|B|PR!|plugins-effectcraft/crates/ui-egui/src/app/screenshot.rs:260|
|44<br>45|Browser render queue offload<br>Browser analysis worker replies|41|?|PR!|plugins-effectcraft/crates/engine/src/render_queue.rs:751<br>plugins-effectcraft/crates/engine/src/background/offload.rs:617|
|46<br>47|Disk layer cache insert<br>Disk layer cache lookup|37|B<br>?|KK|plugins-effectcraft/crates/render/src/cache.rs:338<br>plugins-effectcraft/crates/render/src/cache.rs:294|
|48|Queue cache shared by modules|38|?|KK|plugins-effectcraft/crates/engine/src/render_queue.rs:490|
|49|CLI render / queue|25–27|U|PR!|plugins-effectcraft/apps/effectcraft-cli/src/main.rs:1016|
|50|CLI render-frame|39|U|PR!|plugins-effectcraft/apps/effectcraft-cli/src/main.rs:865|
|51<br>52|MCP headless render.frame reply<br>MCP headless render.frame to file|39|U|PR!|plugins-effectcraft/crates/automation/src/tools.rs:423<br>plugins-effectcraft/crates/automation/src/backend.rs:341|
|53|Save Current Preview|X|B|PR!|plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1009|
|54|Saved track / solve result reuse|17|B|KK!|plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:495|
|55|AEP export|32|L|PR!|plugins-effectcraft/crates/engine/src/cmd/aep.rs:104|
|56+<br>57+|Timeline interchange: timeline<br>Timeline interchange: picture sidecars|32<br>22|?<br>B|PR!|plugins-effectcraft/crates/engine/src/cmd/timeline.rs:215<br>plugins-effectcraft/crates/engine/src/cmd/timeline/staging.rs:38|
|58+|Watch Folder queue|25–27|B|PR!|plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:88|
|59+<br>60+|MCP Contact Sheet reply<br>MCP Contact Sheet file|39|U|PR!|plugins-effectcraft/crates/automation/src/tools.rs:478<br>plugins-effectcraft/crates/automation/src/backend.rs:321|
|61+|Pre-render: import and replace|23|B|AR!|plugins-effectcraft/crates/engine/src/render_queue.rs:962|
|62+<br>63+|Browser worker frame disk put<br>Browser worker layer disk put|11|U|KK!|plugins-effectcraft/apps/effectcraft-web/src/frames.rs:479<br>plugins-effectcraft/apps/effectcraft-web/src/frames.rs:507|
|64+|Browser worker layer prefetch|11|?|KK!|plugins-effectcraft/apps/effectcraft-web/src/frames.rs:490|
|65+<br>66+|Audio playback device<br>Audio scrub device|42|U|PM|plugins-effectcraft/crates/ui-egui/src/app/playback.rs:73<br>plugins-effectcraft/crates/ui-egui/src/app/playback.rs:118|
|67+|Source audio conform cache|44|?|KK|plugins-effectcraft/crates/media/src/pool.rs:1058|
|68+<br>69+|Queue audio-only WAV/AIFF<br>Movie audio mux|43|U|PR|plugins-effectcraft/crates/export/src/webm.rs:416<br>plugins-effectcraft/crates/export/src/encode.rs:319|
|70+|Content-Aware Fill intermediate PNGs|19/20|?|PR!|plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:324|
|71+|Blender camera solve script|17|?|PR!|plugins-effectcraft/crates/engine/src/cmd/blender.rs:132|
|72+<br>73+|Legacy effect helper exchange<br>Legacy effect helper peer reply|X|?|PR!|plugins-effectcraft/crates/helper-host/src/client.rs:542<br>plugins-effectcraft/crates/helper-host/src/client.rs:598|
|74+|Browser render download / ZIP|41|U|PR!|plugins-effectcraft/apps/effectcraft-web/src/files.rs:199|
|75+|Home recent-project thumbnail|5|?|KK!|plugins-effectcraft/crates/ui-egui/src/panels/home.rs:162|
|76+<br>77+|Autosave project / recovery data<br>Crash recovery open|32|?|PS<br>AS|plugins-effectcraft/crates/engine/src/settings/autosave.rs:182<br>plugins-effectcraft/crates/ui-egui/src/panels/settings.rs:1379|
|78+|Collect Files: referenced renders|32|?|PR!|plugins-effectcraft/crates/engine/src/cmd/file_more.rs:492|
|79<br>80|PhotoCraft flattened footage<br>PhotoCraft individual layer footage|6|B|KK!|plugins-effectcraft/crates/media/src/pcraft.rs:38<br>plugins-effectcraft/crates/media/src/pcraft.rs:126|
|81|PhotoCraft as Composition|32|B|AR!|plugins-effectcraft/crates/engine/src/interchange/pcraft_import.rs:134|
|82<br>83|Desktop half-float disk frame read<br>Desktop half-float disk frame write|2|?|KK!|plugins-effectcraft/crates/render/src/disk_cache.rs:1313<br>plugins-effectcraft/crates/render/src/disk_cache.rs:1323|
|84+|Queue post-render import|23|B|AR!|plugins-effectcraft/crates/engine/src/render_queue.rs:962|
|85+|Browser AudioWorklet|42|U|PM!|plugins-effectcraft/apps/effectcraft-web/src/audio.rs:86|
|86+|Create Camera from solved track|17|?|AR!|plugins-effectcraft/crates/engine/src/cmd/camera_cmds.rs:405|
|87|Project panel thumbnail texture|5|?|KK|plugins-effectcraft/crates/ui-egui/src/panels/project.rs:188|
|88|Custom render-queue sink|41|U|PR!|plugins-effectcraft/apps/effectcraft-web/src/files.rs:194|
|89|MCP screenshot reply|40|B|PR!|plugins-effectcraft/crates/automation/src/tools.rs:601|
|90|Native queue overflow file|29|B|PR!|plugins-effectcraft/crates/export/src/pipeline.rs:1032|
|91+|Video Preview window|1|B|PV!|plugins-effectcraft/crates/ui-egui/src/prefs_live.rs:241|
|92|Composition viewer RAM result|2|B|KK|plugins-effectcraft/crates/ui-egui/src/frames.rs:2222|
|93+|Watch Folder status|X|?|PR!|plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:53|
|94|Show Snapshot|9|?|PV|plugins-effectcraft/crates/ui-egui/src/panels/viewer_tools.rs:521|
|95<br>96+|Browser queue returned file<br>Browser worker fill file|41|U<br>?|PR!|plugins-effectcraft/apps/effectcraft-web/src/worker.rs:88<br>plugins-effectcraft/apps/effectcraft-web/src/worker.rs:145|

Additional branches and qualification tests (same policies). Retain D06 r2 R1–R29 fixtures except as corrected.

|Family / join|Today → required|
|---|---|
|F10,11,41 S12,44,45,62–64,74,95,96|Worker can reply or persist separately. Refuse remote request and return, disk hits, prefetch, puts, ZIP and download. Never accept deferred temporary input.|
|F12–17 S13–17|Memo hit can avoid stack. Outer pre-effect is source only. Nested comp, post and prefix are drivers. Raw track at plugins-effectcraft/crates/engine/src/analysis/tracking.rs:172 bypasses. Prefix at plugins-effectcraft/crates/render/src/pipeline.rs:1690 risks B. Refuse synthetic answers and derived edits.|
|F19–20 S36,70|Nested fill can persist PNGs before adoption at plugins-effectcraft/crates/engine/src/cmd/content_fill.rs:464. Block before first write.|
|F21,39,40 S20,42,43,59,60,89|Guard actual clipboard drain. Crop may omit badge. Sheets assemble independent times and may bridge. Refuse crops and sheets until presented surface or every cell belongs to same requested snapshot and final recipient.|
|F22–24 S21,22,39,61,84|Create Proxy at plugins-effectcraft/crates/engine/src/cmd/proxy.rs:199 differs from ImportAndReplace at plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:995. Block automatic substitutes and manual affected proxy reads. Future attach needs §5 and fresh live adoption.|
|F25–29 S23–28,53,90|Guard all R12 codecs and sequences. Save Current Preview freshly exports live work area by extension including sound at plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1039. Disable affected skip, overflow and preview.|
|F30–32 S29–31,55–57|Isolation can omit adjustments. Refuse layered, Lottie including assets and AEP even with loss override. Keep dry report at plugins-effectcraft/crates/aep/src/export.rs:113. Timeline may warn and still publish at plugins-effectcraft/crates/engine/src/cmd/timeline.rs:254. Block FCP7, FCPXML, OTIO, EDL, AAF, OMF including silent ProRes sidecars and no-bake branch.|
|F32–34 S32–34,75–78|Native Save, XML and web persistence bypass render. Apply S or refuse unsupported carrier. Template fallback unknown, suppress derived previews. No affected Collect until §7.|
|F42–44 S65–69,85|Native audio skips picture stack. Allow independent proven audio. Conform by exact source and rate. Source waveform and audio keys at plugins-effectcraft/crates/engine/src/cmd/keys_more.rs:85 bypass, require source proof or refuse edit. Sound-fed pictures inherit proof.|
|X S58,93|Child can inherit registry at plugins-effectcraft/crates/engine/src/cmd/watch_folder.rs:57. Deny before queue, return named failure status only.|
|F17 S54,71,86|Old solve can reach camera and Blender script with media reference at plugins-effectcraft/crates/engine/src/cmd/blender.rs:77. Block both consumers on stale input.|
|X S72,73|No kit bridge. Legacy only while qualified, otherwise stop before transfer.|

S6 requires fresh capture before storage. S94 is historical only. S46–47 disable disk use in private preview.
Unapproved pins show labelled placeholders without prompting. Offer explicit Enable from the entry page.
P0 fault probes expect R11's 18/23/3 split (counts), then exercise each bypass independently.

## 4. Peer stages

D46 with R46 amendments. Resolve sibling ID and stage stop relative to comp definition per instance. No cross-scope
picks. Default peer picture is required Content at requesting instant, centre fit into caller grid, clear outside, no
temporal reach. Optional unbound alone yields None. Require explicit sampler for resizing and explicit time edges. Read
hidden, shy or solo-excluded peers independently of visibility. Bind as slot input. Cross-placement records require
scoped R. No peer consent class. Refuse self-peer even Source, cycles through native reads and depth above 8 (count,
conservative host cap). Today only Content guards self at plugins-effectcraft/crates/render/src/fx_host.rs:72. Charge
cold hidden reads at demanded scale, region and halo. Exercise a chain of 30 (count) and nested re-entry. F-A2 uses
separate own Before(stop) and peer Content with later swatch. Check raw and masked independently, including shifted
bounds before fitting. At 25 fps and 2 s with half stretch, request layer offsets −1 and −5 frames giving comp 1.98 and
1.90 s. LocalFrame gives 1.96 and 1.80 s, also the mistaken legacy peer results
(plugins-effectcraft/crates/effects/src/plugin.rs:674). Generate red from P's own layer clock per stretch at
plugins-effectcraft/crates/project/src/layer.rs:715. Map absolute Anchor explicitly. Keep r2 stage exclusions. AE003
still needs paired placed stacks on one comp grid before blend. No credit for a scoped backdrop. Check each consumed
support chunk including cubic neighbours and holds during Computing. Refuse export immediately on overlap or unavailable
producer. Preserve committed history only. Test R46 §5 edge bracket.

## 5. Decoded identity and signal

D40 r2 source and proxy rules. Strict reads bypass nominal frame buckets at
plugins-effectcraft/crates/media/src/pool.rs:1337. Require selected original/proxy byte root, stream, index row,
returned witness and interpretation before conversion. Refuse ambiguous APV, AVI or missing PTS. Warm nominal 25 fps
maps 79/80 ms to rows 1/2 and 50/90 ms. Strict 79 ms must get fixture picture 75 ms. Inject wrong row. Zero timestamp
fallback to 30 ms needs that earlier bucket candidate. See plugins-effectcraft/crates/media/src/craft_source.rs:2056 and
plugins-effectcraft/crates/media/src/craft_source.rs:2512. Root actual LUT and proxy bytes again after same-path
rewrite. Require bake parents even for delivered files. S79–81 can see reduced or stored PC pixels. Deny live use until
D19 r4 §6 proof or explicit independent bake.

D42 §§1–7 as constrained by R42. Native input/output is top-down associated RGBA f32 in working values. Proposed Image
in both directions is linear Rec.709 D65 associated f32 with D42 relative white. Unassociate before curve and primary
conversion, reassociate in target domain. Reverse for store. Check finite values before conversion, on return and before
rounding. Require alpha in [0,1], black at zero, positive zero and exact top code. Native NaN becomes zero at integer
depth and can survive float. See plugins-effectcraft/crates/raster/src/lib.rs:41 and
plugins-effectcraft/crates/plugin/src/wasm.rs:299.

|Depth count|Managed with proven provenance|Unmanaged or Preserve RGB without proof|CPU return after native association|
|---|---|---|---|
|8 bpc|Decode working curve unless linear, convert primaries|Require explicit stage assignment then same conversion|Visible finish, 255 denominator|
|16 bpc|Same|Same assignment required|Visible finish, 32768 denominator|
|32 bpc|Direct for matching linear, otherwise registered transform|Same assignment even with linear blending|No quantisation, retain finite negatives and HDR|

Integer finish rounds clamped alpha half up then caps associated colour to rounded alpha and rounds half up. GPU returns
at plugins-effectcraft/crates/render/src/pipeline.rs:948 before CPU quantise at
plugins-effectcraft/crates/render/src/pipeline.rs:966. Keep GPU off. Do not silently migrate keyed colours. Evaluate
native lanes first. Bind picker to managed working space or Working Gamma (2.2 selects sRGB, 2.4 pure power at
plugins-effectcraft/crates/project/src/settings.rs:235). This cannot certify mixed footage. Use typed raw Data
acquisition for AE031, mask [0,1], explicit associated mix domain even on float. Default new unmanaged 8 bpc refuses
proposed Image including Glow. The legacy ABI does not enforce this. Recommend visible artist interpretation and
host-offered integer finish per placement with author opt-out. Keep strict Glow closed until approved. Preserve native
words on canonical identity. Require registered nearest-even float return for changed wide pixels or refuse up front. No
content-dependent equality gamble. Inspect one sealed preset, clear border, reference scale and all copies including
validation scan. R42 C1–C7 and host finish remain decisions. No proof of HDR calibration or float preview parity.

Apply the integer finish exactly once. Reject partial coverage until mix order and rounding qualify.
Expose alpha-grid divergence against PC and test threshold crossings before any half-float preview.

## 6. Settlement

Keep D04 r2 capture, declare, resolve, admit, run, check, publish. Use D40 r2 separate guest and native digests and live
scope. At S1 use native guards, later D47 checked consumption. Derive expected ordered parents from requested snapshot.
Include record semantics, decode, controls and resources. Compare external authority generation separately on RAM, disk
memo, prefix, sample, queue, submit and actual hand-off. Invalidate disk versions at S1 and S4. Disable affected carry
and idle writes. Recheck before texture use. Version tracks, solve settings and Roto separately at
plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:81 and
plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:176. No legacy signature fallback. Recheck on reopen and
use. Historical mattes and snapshots never feed current work. Queue item owns every module, frame, audio member and
sidecar. Stage privately against frozen dependencies. Only atomic directory switch or single atomic file qualifies.
Refuse split volumes, unsupported readers and resume. Revoke after compose or between members must leave old set intact.
Live edits do not cancel a queued snapshot. Revalidate separate live adoption under writer guard. Test every row cold
and warm with missing ID, empty slot, wrong ancestry, revoke at dequeue and delayed publish. Verify destination bytes,
history, status and cache absence. Release leases at last reader or fence even after cancellation.

## 7. Identity, edits and carriers

D19 r3 §§2–5 with r4 overrides. Keep native Effect group UID and lanes. Classify kind, reserved craft: ID, record and
match ID together before lookup, controls, migration, margin and temporal scans. Legacy already rejects colon at
plugins-effectcraft/crates/effects/src/plugin.rs:201. Never fall back by bare ID. Test malformed and collision paste,
both orders and helpers, exactly one kit result and zero legacy calls. Preserve opaque well-framed unknowns inert.
Reject contradictory structure before mutation. Session reserves native UIDs above all retained marks outside undo,
replacing project-only allocation at plugins-effectcraft/crates/project/src/item.rs:221. Burn cancellations. Snapshot
restore retains IDs, advances serial and rejoins heads. Check draft before sync at
plugins-effectcraft/crates/engine/src/session/edit.rs:61, reserve Essential children before
plugins-effectcraft/crates/project/src/essential.rs:660 and validate again before dependent reads and swap. Reject any
moved base. One transaction, no partial history.

|Route|Binding to D19 place_copy or refusal|
|---|---|
|Group, effect duplicate, capture, Paste Effects, presets|Return complete descendant map from plugins-effectcraft/crates/project/src/props.rs:589. Retarget overrides and expressions. Map earliest comp offset to playhead then layer keys and ease at plugins-effectcraft/crates/engine/src/cmd/effect.rs:1144. Refuse unsupported presets.|
|Layer duplicate, Cut/Paste, repeated, Alt-drag, property/reverse/link paste, project-switch clipboard|Fresh IDs on every survivor copied. Detached immutable clipboard. Validate every publish even merged undo at plugins-effectcraft/crates/engine/src/cmd/edit.rs:424. Reorder and consumed move retain. Escape then release must create nothing at plugins-effectcraft/crates/ui-egui/src/panels/viewer.rs:1228.|
|Split, work-area tail, scene split, VR, footage ripple|Only continuing side retains. Gate extra owners at plugins-effectcraft/crates/engine/src/cmd/edit.rs:703, plugins-effectcraft/crates/engine/src/cmd/edit.rs:813, plugins-effectcraft/crates/engine/src/cmd/scene_detect.rs:145, plugins-effectcraft/crates/engine/src/cmd/app_more.rs:651 and plugins-effectcraft/crates/engine/src/cmd/footage_panel.rs:172.|
|Comp duplicate, precompose, unprecompose, delete, project import|Map all roots and items, check both sides of changed scope at plugins-effectcraft/crates/engine/src/cmd/layer/timing.rs:541 and plugins-effectcraft/crates/engine/src/cmd/import_project.rs:72. Refuse dangling required links, overflow and ambiguous expression names.|
|Template open, Essential fragment, Save a Copy, XML, Collect|Untitled fork before swap at plugins-effectcraft/crates/engine/src/cmd/file.rs:23. Frozen fragment at plugins-effectcraft/crates/engine/src/cmd/essential.rs:828. Fork copies at plugins-effectcraft/crates/engine/src/cmd/file_more.rs:117 and plugins-effectcraft/crates/engine/src/cmd/app_more.rs:163. Block Collect until private rebase, media verification and atomic set at plugins-effectcraft/crates/engine/src/cmd/file_more.rs:507.|

Today layer copies remap parent and matte only at plugins-effectcraft/crates/engine/src/cmd/edit.rs:91. Layer parameters
still read originals or miss across comps and can use own matte. Comp duplicate remaps at
plugins-effectcraft/crates/engine/src/cmd/project_items.rs:254. Clear nulls keys and bases at
plugins-effectcraft/crates/engine/src/cmd/edit.rs:267. Map internal Layer bases and keys with their Source companions,
keep None distinct from NO_LAYER. Retain verified external sibling on same-comp copy only. Reject broken transfer or
preserve explicitly broken on deletion. Never rebind by name. Test by changing original and overridden child
independently after paste, precompose, undo and restore.

## 8. Recovery and cutover

Plain hardening N2 can land now. Old matcher at plugins-effectcraft/crates/engine/src/settings/autosave.rs:100 can
overwrite and prune by name at plugins-effectcraft/crates/engine/src/settings/autosave.rs:182. Begin replaces
session.lock before checkpoint inspection, exit removes it at
plugins-effectcraft/crates/engine/src/settings/autosave.rs:242 and
plugins-effectcraft/crates/engine/src/settings/autosave.rs:268. Before first edit reserve
`AutoSave-v3/<release-profile>/<doc>/<session>/*.ecproj3` and separate `session-v3/<release-profile>/<session>.lock` for
adjacent, custom, untitled and MCP roots (plugins-effectcraft/apps/effectcraft-cli/src/main.rs:956). Fence temp,
journals and pointers too. Rotate only verified own members. Scan even without lock. Other generations read-only,
unsupported labelled. Never update old sentinel. Test equal stems, forced next overwrite, reduced retention prune,
foreign newer slot, crash then every older launch and clean exit then discovery and byte comparison including S3 vs S4.
One feature floor for raw compact, pretty, Save, XML, template, imported, pasted and recovered data. Replace
empty-on-error at plugins-effectcraft/crates/project/src/item.rs:390. Fail before rotation, bind PendingWrite to
captured revision, verify staged reopen. Fix unconditional upgrade at
plugins-effectcraft/crates/engine/src/session/edit.rs:364. Raise floor outside undo even after last removal. Require
exclusive disjoint Save As for conversion. Preserve old primary against already-open old automation. Concurrent mixed
writes unsupported. Current too-new returns Invalid before savedBy at
plugins-effectcraft/crates/engine/src/cmd/file.rs:62. Proposed schema IDs below.

|Build|Legacy L / mixed L+C open, evaluation and export|Save, recovery and rollback|
|---|---|---|
|S0 pinned|L may skip or pass through. Stamped mixed refused.|Old schema 2 only. No protection for unmarked data.|
|S1 guarded|Healthy qualified L runs. Missing stops. Reject C including injection before use or save.|Schema 2, fenced recovery. Restore legacy copy with matching binaries on S0.|
|S2 reader|L as S1, C inert blocks dependent output.|Schema 3 mixed only with qualified writer, otherwise read-only. Restore inert. S1 needs old copy.|
|S3 public / private|Public as S2. Private CPU preview in disposable clone only. Every private export refuses.|Public preserves as S2. No private save, autosave, settings, clipboard, snapshot or queued escape. Discard clone to S2.|
|S4 and later|Preserve both. Retired enabled L blocks dependents. Admitted C only on qualified paths.|Restore both, separate profile. S3 can preserve but loses public C execution. Full rollback needs old snapshot and matching L.|

Show Missing, Failed or retired reason per occurrence. Explicit authored bypass, delete or replacement changes the
picture in one undo step. No automatic migration. Public S1 needs owner acceptance.

## 9. GPU entry and accounting — blocked on measurements

Separate resident matte/Preserve Transparency preflight, dynamic decline before closure, nonresident
download/run/upload, forced CPU compositor plus CPU effects and whole-frame fallback. See
plugins-effectcraft/crates/gpu/src/walk.rs:385 and plugins-effectcraft/crates/gpu/src/effects.rs:212. Measure identical
prefix/guest/suffix, replay, calls, parity, transfers, peak and timing. Retry pure declines only. Signed installed
interpreter and runner, planner, trap, revoke and reclamation remain unverified.

## 10. Patch sequence

Local IDs. D11 phases, K/SL/X prerequisites. Sizes S local, M subsystem, L cross-subsystem. Counts 19 patches, 8
first-phase P0, 7 plain hardening (H). S1 requires G, B and all P0 negatives. P0 probes first, then full refusal
coverage before P1. P1 disposable proof precedes persistent P3.

|ID|Owner and deliverable|Size|Depends on|Phase|H|
|---|---|---|---|---|---|
|N1|plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:57 layered fidelity|M|—|P0|yes|
|N2|plugins-effectcraft/crates/engine/src/settings/autosave.rs:182 recovery fence and serializer|M|—|P0|yes|
|N3|plugins-effectcraft/crates/engine/src/analysis/camera_track.rs:495 solve ownership|M|—|P0|yes|
|N4|plugins-effectcraft/crates/engine/src/render_queue.rs:945 live replacement|M|—|P0|yes|
|N5 / D47c|plugins-effectcraft/crates/export/src/out.rs:38 staged sets and skip off|L|—|P0|yes|
|A / D47a|plugins-effectcraft/crates/media/src/craft_source.rs:2512 missing timestamps|M|—|P0|yes|
|B / D47b|plugins-effectcraft/crates/effects/src/plugin.rs:707 native fallible stack|L|—|P0|yes|
|G|plugins-effectcraft/crates/engine/src/output_guard.rs:906 deny unqualified routes including bypasses, native identity|L|N1–N5 A B|P0|no|
|D|plugins-effectcraft/crates/engine/src/cmd.rs:117 seal commands and native edits|L|G|P1|no|
|U1|plugins-effectcraft/crates/effects/src/plugin.rs:424 session resolver and controls|M|D|P1|no|
|P3 / D47d|plugins-effectcraft/crates/ui-egui/src/frames.rs:2155 CPU preview and K guards|L|U1 K06–08 K18 signed probe|P1|no|
|P2r|plugins-effectcraft/crates/project/src/props.rs:261 inert reader and checked copies|L|G SL1|P2|no|
|P2w|plugins-effectcraft/crates/project/src/item.rs:390 durable writes|L|P2r D K09 SL4 X8|P3|no|
|P4|plugins-effectcraft/crates/render/src/fx_host.rs:170 typed peers and decode|L|P3 A K11 media repin|P5|no|
|P5 / D47e|plugins-effectcraft/crates/engine/src/render_queue.rs:497 qualified delivery and adoption|L|P3 P2w P4 K10 K10j X5|P5|no|
|P8|plugins-effectcraft/crates/host/src/lib.rs:111 retire legacy|L|P5 K19 OD12|P6|no|
|P6|plugins-effectcraft/crates/gpu/src/walk.rs:385 accelerator and packed planes|L|P5 K13 K12 for custom|P7|no|
|U2|plugins-effectcraft/crates/ui-egui/src/panels/effect_controls/viewer.rs:326 ToolHost|L|P3 K14 shared host|P8|no|
|P7|plugins-effectcraft/crates/engine/src/session/edit.rs:12 proposals, panels and tracks|L|P2w U2 K14 K15|P8|no|

Decision holds by patch. G public legacy and headless policy, D permission scope, U1 resolver namespace, P3 runtime,
D40/D47 ownership and D42 finish, P2r/w wire, floor and mixed-reader proof, P4 clock and sample issuer, P5 atomic
destination and terminal evidence, P8 retirement vote, P6 device and signing, U2 canvas adoption, P7 change conflict and
record authority. Shared changes land before consumer repin. Under D15 r3 §8, withhold pointer and keyboard guest
strokes in first release. Closed tools and logical focus at plugins-effectcraft/crates/ui-egui/src/state.rs:11 and
plugins-effectcraft/crates/ui-egui/src/app/window.rs:73 need real focus, nudge arbitration, live announcements and
committed sampling. U2 large. Test Busy and Escape.

## 11. Plain hardening probes

N1 decode Normal over contrasting plate with evaluated opacity in declared working space. Reject unsupported Multiply,
adjustment, matte and Preserve Transparency. EXR needs named linear associated planes per D19 r4. N2 §8. N3 mark stale
first, complete valid re-solve then protect edited position, orientation and conditional zoom. N4 mutate after capture
before both attachments and inspect next read. N5 seed empty, newer and overflow frames and compare actual rerendered
bytes. A reject invented time. B trap before any cache. D11 EC-N1 maps to D, N2 to N2, N3 to A, N4 to N4 and N5 to N1.
No schedule credit from renumbering.

## 12. Coverage and limits

Join the last 100 XAE.tsv rows by unique ID to the AE set at cases.tsv commit 1ee6f19. Counts agree. Retain proposed
route grades across phases, no implementation credit. Counts R routed 7, N named native change 17, G gaps 76 (67
missing, 8 excluded, 1 unknown). N requires P4 stage/time or P7 edit, panel or review plus U2 where interactive. GAP1
packages grant no automatic upgrade. R assumes qualified signal. By kind alone 59 plugin/suite cases (count) face
default Image refusal if treated as pixel writers. Both case order and separate XAE rank order shown. T abbreviates
T-AE. Each cell gives first gate.

|Case|Status and first gate|Ranked target|Status and first gate|
|---|---|---|---|
|AE001|G paired placed stacks|AE058|G ease transfer|
|AE002|G tracked particle state|T001|G local inference|
|AE003|G transition endpoints|T002|G tracking records|
|AE004|G held sample plus mask anchor|T003|G GPU budget unknown|
|AE005|G temporal matte edits|AE063|G graph clone with expressions|
|AE006|G tracker adoption|AE094|G network excluded|
|AE007|G tracked paint|AE093|G vector writer|
|AE008|G lens calibration edit|T004|R P3 signal|
|AE009|R P3 committed swatches|AE029|N P4 stage|
|AE010|G scoped backdrop|T005|N P7 retiming|
|AE011|G mesh tracks|T006|G path access|
|AE012|N U2 brush and P7 apply|T007|G text animators|
|AE013|G local weights|T008|G format import|
|AE014|G local face tracking|T009|N P4 stage|
|AE015|G local depth model|T010|N P4 temporal|
|AE016|G camera snapshot|AE064|G scope rewrite|
|AE017|G scene and audio|T011|G text decomposition|
|AE018|G path sampling|AE057|G easing editor|
|AE019|G mesh scene|T012|N U2 and P7 handles|
|AE020|G text path graph|T013|G graph edits|

U1/U19 need native work, U4 lacks an unambiguous outer anchor, U7 and U9 need platform qualification,
U13 is excluded. Test committed swatches separately from incremental brush input.

## 13. Review disposition

Counts by row A 14, C 7, O 3. A accepted, C accepted with change, O open. No rejection. R06 row numbers refer to R06b's
sample. Prior partial answers remain unproved until fixtures pass.

|Finding|Decision|Answer|
|---|---|---|
|R06b §0–1 anchors, hash scope, R06 8/9|A|§1,6|
|R06b §2 CLI rebuttal, explicit load, bridge and removal|A|§2|
|R06b §3 eight omissions, R11 split, R27–29, screenshot and R06 21/46|C|§3 closes optional paths|
|R06b §4 clocks and R06 38|A|§4|
|R06b §5 strict rendition and R06 41|A|§5,10|
|R06b §6 item, storage, R06 16/25/26|C|§6 disables skip and carry|
|R06b §7 partition, malformed paste and R06 51|A|§7|
|R06b §8 recovery, mixed states and R06 49|C|§8 adds profile isolation|
|R06b §9 E-12, R06 18 and signed costs|O|§9 CPU only pending evidence|
|R06b §10 refusal ordering and §11 N1–N5|A|§10–11|
|R06b §12 U1/4/7/9/13/19, §13 partial labels|A|§2–6,8 and this table|
|R06b §14 owner S1|O|§8|
|R11 native reach, bypass and missing-before-lookup|A|§2–3,6|
|R11 graph asymmetry, hardening subtotal, fourth host and critical path|C|§10 replaces EC edges only. Cross-host estimates remain unsettled.|
|R11 dependency pins, old writers, rollback, ordering and phase holds|A|§8–10. Require unlike-host and synthetic carrier probes before P3 persistence.|
|R13e dispatch, storage, swaps, worker, disk, remote and slot|A|§2|
|R13e foreign open, revoke, delivered proxy and broad edit scope|A|§2,5–8. Foreign opens inert without prompt. AE077 requires scoped proposal.|
|R13e peer and resource grants|C|§4–5. Host profiles only. No persistent directory or command access.|
|R42 native omissions, picker, keys, depth and masks|A|§5|
|R42 wide round trip, integer finish, alpha thresholds and preview|C|§5. Expose code grid differences, refuse reduced precision.|
|R42 validation cost, peak and C1–C7 freeze|O|§5,9|
|R46 native refs, copy, visibility, defaults, cap and cold reads|A|§4,7|
|R46 analysis support, producer loss, export wait and grants|C|§4 refuses immediately|
|R46 endpoints, algorithms, fixtures and reach ceiling|A|§4,12. Conditional peer ceiling 21 across apps (count), no AE upgrade.|

## 14. If the contract candidate is adopted

Count 8 statement changes. Candidate references D04 r3. No implicit opening of a closed route.

|Here|Replacement|
|---|---|
|§6 lifecycle|§2 Freeze capture, Bound declare/bind/admit per round, Run run/check, Hand off publish. End once, retain gate reasons.|
|§3 viewer and audio tickets|§1 raster Once × Evaluation. Any future guest playback Armed × Evaluation, bounce Once × Evaluation. Keep both audio offers withheld.|
|§4 peer defaults|§3 named preset expands every field. Slot.refs resolves an occurrence per instance. Link both endpoints for admission.|
|§5 Image inspection|§8 print SceneLinear and upstream.transparent expansions. Strict example still refuses default.|
|§6 digest split|§4 literal common plus family schema replaces D40 r2 guest split pending reconciliation. Frame only declared messages, include Job answers, permit fresh live-only execution without reuse.|
|§7 whole-base conflict|§5 Once × Change with expected anchors and local handles. Rebuild on current checked base for unrelated edits or refuse unsupported rebasing. Never swap stale draft.|
|§10 P7 jobs and U2 gestures|§6 compose requests under parent budget, review generation and single final adoption. Require unchanged snapshot where intervening edits cannot survive.|
|§2 permission intake|§7 derive per-entry requests and reasons from signatures. Resolve development digest carry exception against D13b before enabling it.|

Open beyond §9 are public compatibility, signed policy, exact wire and copy proofs, D47 trusted boundary, signal recipes
and candidate conflicts. No builds, execution, artifact checks or exhaustive reach proof.
