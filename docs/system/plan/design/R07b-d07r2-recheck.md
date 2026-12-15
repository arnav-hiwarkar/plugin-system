# R07b · Recheck of the FilmCraft chapter, revision 2

> **Integrator note (Fable, 15 December 2026).** Task R07b, returned by 08:20 UTC. Independent recheck of [D07
> revision 2](D07-filmcraft-r2.md). The brief quoted a wrong line count for the chapter (203; it has 579); the
> reviewer read the full chapter. Verdict: block the patch-order section, revise seven, accept four. **Delivered, not
> accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R07b · FilmCraft pin `9a5b06ca4b9f`, craft-libs mirror pin `51a9d4eea55d` (locked craft-doc
`9ed0b22e4e41` for the one library citation), committed design pin `ed2af48`; chapter `D07-filmcraft-r2.md`
(sha256 prefix `aead9af4f0e7`). Opus Medium independent review; source reading only. No build, cargo, guest, GUI or
fetch ran. Every source line was read with `git --no-lazy-fetch show <pin>:<path>`. Inputs matched the brief.

Convention: every number in this report is a count unless it is marked as a line label, ms label or arithmetic.

**Size premise.** The brief says the chapter is 203 lines. It is 579 lines and 85,473 bytes (counts). The detail is
there in quantity: 13 attachment rows, 73 W rows, 22 patch rows and 67 disposition rows (counts), with 295 unique
source citations (count). It is thin in a different way. Each W row is one sentence. No row says what the route does
today when an effect is missing or fails, and no row says which of R11's 41 branch families (count) it maps to.

## 1 · Citations

Method: I sorted the 295 unique citations (count) and took every 10th, giving 30 (count). I added the 10 locations
(count) that R07 §1.1 found wrong (C1–C10), checked at their revision 2 positions. That makes 40 (count).

| # | Citation (path prefix `plugins-filmcraft/` unless stated) | Chapter use | Result |
|---|---|---|---|
| 1 | `plugins-craft-libs/crates/doc/src/pcraft.rs:169` at `9ed0b22e4e41` | old reader takes newer composite | exact (`renditions`, "newer version is read") |
| 2 | `crates/automation/src/server.rs:637` | MCP app screenshot | exact (`screenshot`) |
| 3 | `crates/edit/src/lib.rs:773` | native handle/trim owner | exact (`clamp_trim`) |
| 4 | `crates/engine/src/aaf_omf.rs:444` | OMF writer | exact (`export_omf`) |
| 5 | `crates/engine/src/captions.rs:466` | caption file command | exact (`export`) |
| 6 | `crates/engine/src/commands.rs:5571` | `apply_transition` (C6) | exact |
| 7 | `crates/engine/src/export_tools.rs:545` | `spawn_export` | exact |
| 8 | `crates/engine/src/graphic_templates.rs:598` | template thumbnail PNG | exact (`template_thumbnail`) |
| 9 | `crates/engine/src/lib.rs:1098` | `Session::execute` | exact |
| 10 | `crates/engine/src/media_pool.rs:885` | generator in pool | exact (`MediaRef::Generator`) |
| 11 | `crates/engine/src/previews.rs:751` | audio preview write | exact (`render_audio`) |
| 12 | `crates/engine/src/project_tools.rs:764` | selection project closure | exact (`closure`) |
| 13 | `crates/engine/src/proxies.rs:828` | ingest | exact (`ingest`) |
| 14 | `crates/engine/src/settings/schema.rs:755` | preference migration | exact (`migrate`) |
| 15 | `crates/engine/src/transcript.rs:626` | recognition cache key | exact (`cache_key`) |
| 16 | `crates/export/src/encoders.rs:504` | software H.264 factory | exact (`h264_factory`) |
| 17 | `crates/export/src/mp3_out.rs:18` | MP3 writer | exact |
| 18 | `crates/export/src/run.rs:150` | WAV/AIFF/FLAC arm | exact |
| 19 | `crates/format/src/project_folder/editor.rs:201` | folder revision save | exact |
| 20 | `crates/interchange/src/timeline_model.rs:260` | OTIO model | exact (`to_transition`) |
| 21 | `crates/platform/Cargo.toml:67` | VA-API `libloading` (C7) | exact |
| 22 | `crates/project/src/effect.rs:224` | static `def()` | exact |
| 23 | `crates/render/src/audio_fx.rs:347` | audio chain key | exact (`structure_hash`) |
| 24 | `crates/render/src/graphic_clip.rs:555` | title raster memo | exact (cache type) |
| 25 | `crates/render/src/lib.rs:726` | reverse nominal floor | exact (`video_source_time`) |
| 26 | `crates/render/src/multicam.rs:73` | isolated angle render | exact (`render_angle`) |
| 27 | `crates/render/src/plan.rs:749` | plan CPU `apply_scaled` | exact |
| 28 | `crates/ui-egui/src/frames.rs:1525` | Program frame worker | exact (`run_job`) |
| 29 | `crates/ui-egui/src/panels/monitor.rs:804` | revision-lag lookup | exact (`playing_recent`) |
| 30 | `crates/ui-egui/src/play_ahead.rs:20` | mix-ahead about 0.2 s | exact (`LEAD_S = 0.2`) |
| 31 | `crates/render/src/lib.rs:659` | stack start (C1) | exact (`if opts.effects`) |
| 32 | `crates/format/src/lib.rs:679` | `refuses_newer` (C2) | exact |
| 33 | `crates/project/src/effect.rs:146` | stabilizer data dropped on resave (C3) | exact |
| 34 | `crates/frame/src/lib.rs:135` | informational pts (C4) | exact |
| 35 | `crates/engine/src/settings/prefs.rs:208` | default 512 (C5) | exact |
| 36 | `crates/engine/src/commands.rs:5586` | `preview_transition` (C6) | exact |
| 37 | `crates/project/src/track.rs:213` | clip reverse map (C8) | exact |
| 38 | `crates/interchange/src/common.rs:699` with `lib.rs:606` | EDL import vs per-track export (C9) | exact, both |
| 39 | `crates/project/src/track.rs:212` | speed drives map (C10) | exact (`self.speed`) |
| 40 | `crates/project/src/track.rs:221` | `source_out` (C10) | exact |

Result: 40 exact, 0 moved, 0 wrong (counts). All 10 R07 corrections (count) hold.

Outside the sample I read 21 more (count). One is wrong and one has a stale count:

- **Wrong attribution.** W59 is an export row ("Refuse unsupported records") but cites
  `plugins-filmcraft/crates/interchange/src/timeline_model.rs:972`. That line is `into_film`, the shared *import*
  conversion. The export entries are `plugins-filmcraft/crates/interchange/src/timeline_model.rs:934` (`export_otio`)
  and `:55` (`to_effect`).
- **Stale count.** In §Pin seams the I8 row (disposition O) says a local no-lazy-fetch content diff "hits an old
  promisor object". It does not reproduce here. `git --no-lazy-fetch diff --stat 05825bc05f5a 9a5b06ca4b9f` completes
  with 387 files, 27,737 insertions and 5,663 deletions (counts), the same as R07 §2 I8. The chapter's closing
  sentence repeats the same limitation. I8 should be A (not reproducible). The "one referenced old object (count)"
  sentence should go.
- Near-exact: `crates/render/src/audio.rs:213` ("native clip span cuts tails") is the `mix_item` entry. The clamp to
  the item end is at `:216`–218.

## 2 · Output paths

**Search terms.** I ran `git grep` at the pin over `crates/` and `apps/`, leaving out tests:
`write_file(`, `fs::write(`, `File::create(`, `atomic_write`, `OpenOptions::new`, `OutputSink`, `encode_png(`,
`clipboard`, `set_text|copy_text|arboard`, `drag_out|start_drag|dropped_files`, `share`, `youtube|vimeo|upload_to`,
`thumbnail`, `filmstrip|tile_frame`, `waveform|peaks`, `cache_dir(|disk_cache`, `render_and_replace`, `xmp`,
`ecraft|effectcraft`, `print|pdf`. I also listed the CLI subcommands (`apps/filmcraft-cli/src/main.rs:364`–374)
and every MCP tool and resource in `plugins-filmcraft/crates/automation/src/server.rs`.

**Paths not among the 73** (9, count):

| ID | Path and source | Kind | Why it matters |
|---|---|---|---|
| M1 | Effect presets: save to library `plugins-filmcraft/crates/engine/src/presets.rs:902`, library atomic write `:233`/`:241`, file export `:1212`/`:1230`, apply `:1008` | structural carrier | A placement leaves the session for the user library and for files. W68 cites only *export* presets (`export_tools.rs:1442`). P2 denies Save, autosave, template and clipboard, but not presets. |
| M2 | MCP long-job cancel clean-up, `plugins-filmcraft/crates/automation/src/long_job.rs:1`–5, `:119`–131 | deletion of outputs | Deletes the "partial output" it infers from names, including numbered stills. This is a second custody owner beside W56. |
| M3 | Web `write_file` is a browser download, `plugins-filmcraft/apps/filmcraft-web/src/fs.rs:365`; stated at `plugins-filmcraft/crates/engine/src/presets.rs:1229` | commit topology | W56's "stage privately, expose nothing before commit" cannot hold once a download starts. |
| M4 | MCP `render_preview`, `plugins-filmcraft/crates/automation/src/server.rs:420` | alias of W14/W15 | Marked `read_only_hint`. It returns the same pixels, so the sink guard must name it. |
| M5 | XMP sidecar, `plugins-filmcraft/crates/engine/src/project_tools.rs:1271`, `:1292` | structural metadata | Low risk. It needs a stated scope (no placement data) to close the census. |
| M6 | Lumetri preset grid PNG, `plugins-filmcraft/crates/engine/src/color.rs:492`–508 | native fixed image | Excluded by scope, but the census should say so. |
| M7 | Media cache policy and clean, `plugins-filmcraft/crates/engine/src/settings/media_cache.rs:1`–12 | deletion of W20–W23 files | Its lifecycle interacts with preview-hit checks. |
| M8 | Long transcript chunk cache, `plugins-filmcraft/crates/engine/src/transcript_long.rs:348`–352 | raw analysis cache | A W32 variant with its own publication. |
| M9 | TTS narration WAV written and placed, `plugins-filmcraft/crates/engine/src/narration.rs:7`, `:179`–180 | generated media | Owner for A05/A11 generated-media adoption. |

The timeline and caption clipboards (`plugins-filmcraft/crates/engine/src/lib.rs:512`–518,
`plugins-filmcraft/crates/engine/src/captions.rs:377`) are in-session only and covered in prose (P2 row and
§Persistence). The system clipboard writes text only (`plugins-filmcraft/crates/ui-egui/src/menus.rs:808`). Source
drag (`plugins-filmcraft/crates/ui-egui/src/panels/source_drag.rs:15`) carries a range, not pixels. Not counted.

**Twelve routes verified** (count). "Missing" means an unknown effect id. "Fails" means a pending or failed source.

| W | Stated function | Holds | Today, missing effect / failure |
|---|---|---|---|
| W01 | `run_job` → `render_sequence`, `plugins-filmcraft/crates/ui-egui/src/frames.rs:1525` | yes | Missing: unfiltered image, cached at `:1559` (CPU arm `_ => {}` at `plugins-filmcraft/crates/render/src/effects.rs:508`). Pending: not cached, retried (`frames.rs:1531`–1541). |
| W03 | recent/nearest, `plugins-filmcraft/crates/ui-egui/src/frames.rs:682`, `:935`, `:947` | yes | Earlier buffer: up to 64 revisions and 6 frames back (counts, `:682`, `:685`). |
| W09 | SDR scopes, `plugins-filmcraft/crates/ui-egui/src/panels/scopes.rs:82` | yes | Earlier signal: "until the new frame's signal is there the last one stays" (`:81`). |
| W12 | Program grab, `plugins-filmcraft/crates/engine/src/keyboard.rs:624` | yes | Missing: unfiltered still written (`:676`–677). Web pending: error, nothing written (`:658`–670). Source decode fail: error (`:671`). |
| W13 | CLI render, `plugins-filmcraft/apps/filmcraft-cli/src/main.rs:598` | yes | Missing: unfiltered PNG written (`:610`–611). Offline media is listed only *after* the write (`:612`). |
| W20 | Render preview, `plugins-filmcraft/crates/engine/src/previews.rs:704` | yes | Missing: unfiltered segment published (`:709`–713). Fails: `.part` removed (`:716`). |
| W30 | Essential Sound, `plugins-filmcraft/crates/engine/src/essential_sound.rs:289` | yes | Missing: dry signal measured (`plugins-filmcraft/crates/render/src/audio_fx.rs:307` `filter_map`). Nested: `None`, not analysed (`plugins-filmcraft/crates/render/src/audio.rs:356`–357). |
| W31 | Normalize Mix, `plugins-filmcraft/crates/engine/src/sequence_extras.rs:222` | yes | Missing insert: dropped (`plugins-filmcraft/crates/render/src/mixer.rs:569`). The fader is set from a dry peak (`sequence_extras.rs:232`–236). |
| W45 | Prepare-ahead, `plugins-filmcraft/crates/export/src/encoders.rs:438` | yes | Earlier buffer: same-index planes accepted on length only (`:445`–453). |
| W50 | Desktop Pending, `plugins-filmcraft/crates/export/src/run.rs:130` | yes | Error: hard failure at `:139`. The sidecar is already written (`plugins-filmcraft/crates/engine/src/export_tools.rs:565`). |
| W57 | AAF mixdown, `plugins-filmcraft/crates/engine/src/aaf_omf.rs:365` | yes | Missing: unfiltered. It uses the live project and a shared provider (`:389`–391). |
| W60 | EDL, `plugins-filmcraft/crates/interchange/src/edl.rs:867` | yes | Missing transition: written as a dissolve with a report note (`:881`–883). |

All 12 functions hold (count). Today a missing effect never refuses on a driver route. The output is unfiltered on
10 of the 12 routes; the other 2 serve an earlier buffer (W03, W45) (counts). That is why every W row's "refusing
owner" has to be *added*: none exists natively. The chapter never says this per route, so a reader cannot tell which
rows change behaviour.

## 3 · Refusal timing

No guest runs in D11 P0. The first guest run is P1g at P2, after FC-P0 and P2a. I checked each of the 6 P0-exit
patches (count) against the routes that could carry a P2 guest result.

| Patch | Closes | Window before first guest run |
|---|---|---|
| N1 | Caller admission at `Session::execute` for UI/CLI/MCP/web | CLI `render` and MCP headless `render_frame` skip `execute`. They call `try_render_program_with_offline_at` (`plugins-filmcraft/apps/filmcraft-cli/src/main.rs:758`) and `try_render_program_at` (`plugins-filmcraft/crates/engine/src/lib.rs:1776`). N1's deciding check names "same request UI/CLI/MCP/web" but not these two direct render calls. Only Sink guards (W13/W14) close them. |
| P1n | Unknown/orphan dispatch: picture, clip audio, mixer | Closed for the three dispatchers. EDL substitution (W60) is structural and sits with Sink guards. |
| Sink guards | W01–W73 terminal hooks | **Open:** (a) M1 preset library/export lets a disposable placement escape P2 into durable files. R11 §Rollback P2 requires that "settings, queues and snapshots cannot serialize private placements". (b) The 3 unresolved families (count): GPU float mixed (W42), web Pending (W50), delegated command sinks (W16). The P0 exit text says they stay unresolved "until actual trace", and P2 has no rule that disables them. An untraced route has no hook, so "explicit blocked inventory" refuses nothing. (c) M2 and M4 are unnamed. |
| N2 | Disjoint autosave names | No guest result passes this patch. P2 "deny autosave transfer" is a Sink-guard duty on W66. Whether that skips the placement or the whole autosave is not stated. |
| N3 | Recovery pointer fence | Same as N2, for W67. |
| N4 | Original-write fence | Same as N2, for W65. |

Windows that remain (5, count):

1. **Untraced families at P2.** P1g can run while W42, W50 and W16 have no hook. The fix: either P2 entry requires
   the trace, or there is a session-level switch (affected placement present → GPU float export, web guest and
   `command_run` off).
2. **Preset escape (M1) at P2.** No P2 deny covers `presets.rs:233`/`:1230`.
3. **Delivery before decode receipts.** P8 (D11 P5) permits delivery, but N7/P4 receipts land at P7. A current-input
   guest export can encode a substituted earlier frame (§4). The chapter's §Decoder-confirmed identity says "bind
   immediately", which contradicts that order.
4. **Web commit topology (M3) at P5.** A browser download cannot be staged or revoked, so P8's set commit cannot
   apply there. The chapter should say web affected delivery refuses at preflight.
5. **Sibling composites.** FC P0 has no gate on PhotoCraft composites. If PC's guest phase precedes the FC footage
   reader, FC's native writers deliver stale composites unqualified. FC cannot detect them without F2 receipts, and
   the reader patch is ordered only "before affected durable delivery".

No window exists for W45 at P2 or P3: every affected export refuses at enqueue against the frozen snapshot (W40),
so prepare-ahead never sees guest planes until P5. That depends on W40's preflight reading the snapshot it renders,
which the chapter should state.

## 4 · Time: one ramped and one reversed clip

Fixtures are the chapter's own. They agree with D13a-temporal-r2.md §Worked cases and R13d's independent arithmetic.

**Speed-ramped clip** (400 ms clip, `TrackItem.speed` 1, intrinsic linear 1→3 ramp, query at 200 ms):

| Stage | Viewer | Export | Audio | Five-frame plugin |
|---|---|---|---|---|
| Before native change | Source 200 ms; ramp dormant (`plugins-filmcraft/crates/project/src/track.rs:212`) | same render path, 200 ms | `read_speed` from `TrackItem.speed` only (`plugins-filmcraft/crates/render/src/audio.rs:403`); ramp ignored | Refused. It needs `Local(k≠0)`, an off-time demand, and only the current-input raster is offered. If the ramp is keyed, the demand also depends on intrinsic speed, which D13a §FilmCraft activation refuses. |
| After N5a/N5b with P4 | Source 300 ms (arithmetic integral); source out 800 ms | same map on every writer | same map required ("stretch/mixer") | Receives `Local(−2…2)`: 5 (count) processed-prefix frames at sequence times ±2 periods, each mapped through the integral. Taps are unevenly spaced in source. |

**Reversed clip** (2× reverse, centre 120 ms, starts per D13a):

| Stage | Viewer and export | Audio | Five-frame plugin |
|---|---|---|---|
| Before | Nominal floor gives `[355,255,155,100,30]` ms labels (`plugins-filmcraft/crates/render/src/lib.rs:726`–731) | Exact `source_time_at` with no floor (`plugins-filmcraft/crates/render/src/audio.rs:424`), so picture and sound already differ | Refused (off-time). A current-input plugin gets centre 155. |
| After P4 | Strict `Local` gives `[355,315,205,155,75]`; 4 of 5 differ (count), centre 205 | unchanged by P4; must share the map at P6a | `Local(−2…2)` = strict vector, centre 205. The legacy centre on a strict port is forbidden. |

The chapter gives no audio column for either clip. It should state that the reversed-clip picture/sound skew exists
today and which patch removes it (P6a or none).

**"Never decodes" (request 160 ms, starts 100/155/205).** Before N7/P4 there is no refusal. `sample_at` selects 155,
and if 155 is never emitted the GOP cache yields 100 (`plugins-filmcraft/crates/codecs/src/gop.rs:269`). The frame
carries informational pts only. Under the chapter's §Time rule ("Initially private current-input raster can return
the ordinary adapted input"), a P2 preview plugin receives frame 100 as current. After P4 a strict port refuses
with typed unavailable after a same-ticket retry. A compatibility (non-strict) port still receives 100 at every
phase, including P5 delivery. So the case refuses only on strict ports and only from P7. The chapter should say this
plainly, and it should label P5 delivery as compatibility-decode with no identity claim.

## 5 · Patch order

**Count and naming.** There are 22 rows (count). Nine carry a P0 label (count): N1, P1n, Sink guards, N2, N3, N4,
N5a, N7 and N6. The chapter excludes N5a and N7 from the exit set of 6 (count) but is silent on N6. Compared with
D11's 20 FC patches (count, D11-release-plan.md §Patch graph):

- N5 is split into N5a and N5b.
- FC-P2 is renamed P2a.
- Sink guards and the footage reader are added.
- **FC-U2 (Program-monitor handles, needs K-14) is dropped without disclosure.** R11 §Patch graph keeps the edge
  K-14→FC-U2.

**Cycles.** The chapter's stated edges are N3→N4, P1n→N5a, FC-P0→U1, P2a→P1g, N6→P8, N7→P4, N5a→P4, P4→N5b,
P7→N5b, {P4, N5b}→P3 and N2–N4→P7. They are acyclic (0 cycles, count). The phase cycles R11 found (K-19 against P3,
X5/X6) are answered in §Phase dependencies.

**Order problems:**

1. P8 (P5) precedes P4 (P7), yet D13a §Identity and R13d §Section verdicts ("Block native offers … needs actual
   decoder token") make decoder receipts a qualification predecessor. Either add N7's strict path to P8's
   predecessors or restrict P5 to a declared compatibility profile.
2. Missing edges that R11 states: FC-N5→FC-P6a and FC-P6a→FC-P6b (R11 §Patch graph); SL-1→FC-P7 (shared-library
   pin); K-14→FC-U2.
3. No landing patch exists for A11 (offline jobs and structured edits) or the A12 analysis half. A02 is held by
   design.

**Contract decisions not yet made:**

| Patch | Undecided decision |
|---|---|
| Footage reader | F3 manifest floor: D34 revision 2 vs D08 revision 1, stated unresolved in the chapter's F3 |
| P7 carrier | Common carrier freeze. R11 §Rollback P3 is "Blocked". |
| N5b | D24 bounds and activation. R13d gives "Block activation". |
| P3 | Transition binding: the chapter offers "chronological … or normalized" without choosing |
| P4 | D13a custody type. R13d gives "Block native offers". |
| P8 | Set commit: directory commit vs journal (D04 §1), plus the web download sink (M3) |
| FC-P0 | Kit admission (K-04, K-07 per D11) |

## 6 · Coverage: top 20 Premiere targets (XPR.tsv rows 2–21)

Revision 2 changes the status of none of the 20 (count). It changes the effective blocker or owner of 7 (count).

| ID | Status | Revision 2 effect | Blocker the chapter does not own |
|---|---|---|---|
| T-PR-010 | unknown | A03/A09 linked group and handles defined | installer contents (owner decision) |
| T-PR-011 | gap | P3 binder exists, after N5b | D24§4 activation; overlay+sound atomic group |
| PR023 | gap | A01+A07 routes exist | D24§4 |
| T-PR-012 | gap | R07§5c answered by N1/FC-P0 | panel/UI extension surface (no attachment) |
| T-PR-001 | gap | P3 binder | D24§4; panel surface |
| PR017 | gap | A10/A11 named | A11 has no patch (typed edit adoption) |
| PR015 | gap | A11 named | A11 no patch; D24§5 multicam analysis |
| PR076 | gap | A11, M job named | A11 no patch; kit models |
| PR083 | cannot | — | vendor raw (owner) |
| PR041 | gap | owner now P4/N7 plus D13a admission | signed runtime budgets; GPU temporal profile |
| PR032 | cannot | — | windows/tracking (owner) |
| T-PR-002 | gap | P6a K/H/M named | M-job media adoption has no FC patch beyond cues |
| T-PR-003 | gap | P6b desktop S | live model S budget (D32) |
| PR092 | cannot | — | network |
| PR031 | gap | A01/A03 | peer/graph contract (D04) |
| PR020 | gap | A06 titles at P5 | panel surface |
| PR037 | gap | A01 | analysis-to-edit adoption (A11) |
| PR036 | routed | U7 accepted (P1n) | real-sink delivery at P5; grain clock |
| PR016 | cannot | — | network |
| T-PR-004 | cannot | — | devices |

Blockers the chapter still does not own (4, count): the A11 adoption patch, a panel/UI extension surface (or an
explicit refusal of one), D24 activation (deferred to D24 and R13d) and the PhotoCraft F3 floor.

## 7 · Dispositions sampled (every third of 67 rows, 22 rows, counts)

| Row | Disp. | Reflected in chapter text |
|---|---|---|
| C3 | A | yes, §Persistence |
| C6 | A | yes, A03 |
| C9 | A | yes, W60 |
| I2 | A | yes, W43 |
| I5 | A | table only; the §Transition contract does not state "edit and GPU modules unchanged" |
| I8 | O | **wrong**: the missing object does not reproduce (§1). Should be A. |
| §3a H.264 | C | yes, W40–W56 and W50 |
| §4.2 disk preview | A | yes, W20–W23 |
| §4.5 multicam | A | partial: W08 has no warm-grid generation wording |
| §4.8 queue | A | yes, W36/W40/W56 |
| U1 | A | yes, W03 |
| U4 | A | yes, W64 |
| U7 | A | yes, P1n row; the citations are only in the disposition |
| §5c command gate | A | partial: N1 misses the two direct render calls (§3) |
| §6 P2 sinks | A | **overclaims** "all named omissions": M1–M4 are absent |
| §6 P5 titles | A | yes, P5 row |
| §6 P8 export | A | yes, P8 row |
| §7.3 stabilizer | A | yes, §Persistence and W71 |
| §8.1 entry | A | yes, §Scope and FC-P0 |
| §8.4 temporal | A | yes, §Time |
| §8.7 F-01/F-42 | A | yes, W58/W64 |
| §8.10 withheld | A | yes, final paragraph |

Summary: 17 reflected, 3 partial or table-only, 2 wrong or overclaimed (counts).

## 8 · Verdicts

| Section | Verdict | Exact change |
|---|---|---|
| Scope and common handoff | Accept | — |
| Attachment points | Revise | Map each A row to its landing patch; state that A11 has none and A02 is held. |
| Writer census | Revise | Add M1–M4 as W rows and M5–M9 as excluded or variant rows. Add a column for today's behaviour on a missing effect (unfiltered, earlier buffer or error) and the R11 family ID. Fix W59's import citation. |
| Two delivery paths | Revise | State that web delivery refuses at preflight (no staging after download). Name the M2 clean-up as a custody owner. |
| Transition contract | Revise | Choose chronological or normalized binding before P3 is scheduled. |
| Time and picture identity | Revise | Add an audio column and the existing reversed picture/sound skew. Say that "never decodes" refuses only on strict ports from P7, and label P5 delivery compatibility-decode. |
| Audio and timed text | Accept | — |
| Footage from sibling editors | Revise | Order the footage reader before any PC guest phase that emits composites, or hold FC reads of Craft composites. |
| Persistence and patch order | **Block** | Missing: N6's exit status; disclosure of dropped FC-U2; R11 edges (N5→P6a, P6a→P6b, SL-1→P7); a P2 rule for the 3 untraced families; and N1 coverage of the direct CLI/MCP render calls. |
| Pin seams and R07 disposition | Revise | Change I8 to A; qualify §6 P2 sinks and §5c. |
| D38 trials | Accept | — |
| Impact and remaining decisions | Accept | Add the A11 and panel-surface owners. |

**Three required changes:**

1. **Close the census and make it falsifiable.** Add M1–M4 as W rows. For every W row, give today's
   missing-effect outcome and the R11 family ID. Extend Sink guards and the P2 deny list to the preset library and
   export, and to the MCP clean-up and alias routes.
2. **No guest run with untraced routes.** P2 entry requires either a traced hook for W42, W50 and W16, or a
   session-level switch that disables those families while an affected placement exists. N1's check must include
   the direct CLI and MCP render calls.
3. **Fix the patch order.** State N6's exit status. Restore or explicitly drop FC-U2 with its K-14 edge. Add R11's
   missing edges. Put decoder receipts (N7 strict path) before P8, or declare P5 delivery compatibility-decode with no
   identity claim, so the "never decodes" case cannot ship as current.
