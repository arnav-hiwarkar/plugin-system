# Verdict

**I · DEV-ADAPTER-CHECK · 15 Dec 2026 · First private Glow** — Revise the implementation index. Keep VB3.
**O** FC playhead selection bypasses timeline.select. PC's document revision both misses and overcounts (Q1).
**I** All three engines need a binding revision before their Review unit. No new SDK name, callback or permission.
**P** Start with native tests. Keep installed A5a, actual pictures and B4 qualification separate (Q5).
**O** Source and design review only. O = observed, I = inferred, P = proposed. Pins and packet keys below.

## Q1 · Selection publication

O · Paths below use E/ = crates/engine/src/ (PC crates/engine-core/src/), U/ = crates/ui-egui/src/.
O · C/ = E/cmd/. Bare source stems before line numbers take .rs. Counts exclude tests, examples and unrelated UI.

| O · FC production writes | Pin locators for clip selection and active sequence |
|---|---|
| Commands | E/commands:706,1747,1837,1915,2118,2268,2314,2355,2423,2429,2805,2809,2817,2829,2830,3528,3532,3544,5053,5222,5374,5407,5959 |
| Other commands | E/captions:309,415,714,826,864,874 · E/clip_ops/edit_menu:57,72 · E/clip_ops/file:45,73 · E/clip_ops/video_options:114,153 |
| Tools | E/graphics:172,191,745,784,805,1202 · E/interchange:173 · E/keyboard:146,173 · E/multicam:488,894 · E/narration:279 · E/paste_media:100 |
| Context, repair and direct UI | E/lib:1275,1630,1641,1644 · E/project_tools:593,737,1449 · E/sequence_extras:502,506 · E/sequence_tools:314,411,431,773,971 · E/trim:149,201 · U/panels/tts:370 |
| Separate temporary writes | E/lib:1218–1238 enabled_for swaps at 1233 and restores at 1236 during a query. Excluded from the 65 sites above. |
| Whole-state installation and repair | E/lib:1331,1344,1364,1366,1451,1455,1475–1488,1542–1572,1612–1645 · E/commands:4398–4413 · E/trim:607,613,650,673–680 · E/stabilizer:572 |
| New opening, reset | E/commands:1831–1837,5904–5908,5945–5959 · E/clip_ops/file:232–236 · E/project_tools:732–737 |
| Producers | U/panels/timeline/edits:279–305 → E/commands:3511–3547 set/add/toggle or divert to transitions. U/sequence_tabs:39–49,65–78 → E/commands:2802–2810. |
| Ruler bypass | U/panels/effect_controls:344–353 → U/app/playback:173–177 then E/lib:1716–1723 snaps time and, with follow on, calls E/sequence_tools:308–315. Targeted clips plus links replace the vector. No timeline.select or project bump (E/lib:1661–1662). Toggling follow on also calls it at E/sequence_tools:104–112. |
| Other playhead producers | U/app/frame:226 · U/app/playback:45,277,368,374,377,381,384 · U/control_holds:305 · U/menus:1126 · U/panels/keyboard:785,890 · U/panels/markers_panel:69 · U/panels/timeline/edits:57 · U/panels/timeline/menus:74 · U/panels/transition_controls:326 · U/panels/voiceover:49 |
| Engine playhead producers | E/captions:418,872,928 · E/commands:1805,2897,3216,3226,3321,3332,3389,3399,3417,3422,5056 · E/graphics:787 · E/keyboard:82,99,135 · E/marker_color_commands:122 · E/marker_find:195 · E/paste_media:99 · E/project_tools:594,598 · E/sequence_tools:355,377,1079 · E/source_monitor:392,399 · E/transcript:1422,1440 · E/trim:377,582,585,628,677,708 |
| I · Scope of the claim | Accept the bypass. U/panels/effect_controls:115–128,238–239,324–330 derives the view from the selected clip. Two reachable scrubs across disjoint clips with the review live need UI evidence. Use direct set_playhead at two snapped times on one targeted unlinked track for decisive engine evidence. |

| O · PC | Pin evidence |
|---|---|
| Actual counter | E/doc_state:443–458 increments DocState.revision once per call, records unknown damage, carries saved_revision if clean, sets empty last_damage and records damage. No binding comparison. |
| All helper calls | E/session/layers:7–19 select even same ID, :26–46,110–122 restore including Find · E/session/documents:127–135 only changed active ID · C/layer_multi_cmds/selection:49–66 multi-select even if unchanged. E/doc_state:1029 is a test. |
| Missed context | E/session/documents:138–147,192–201,261–268,346–362 switch, reorder, open, close use :99–109, without a document selection bump for activation. :91–121 uses wrapping Session markers and document/active ID. U/canvas/tabs:92,160 → U/canvas/document_windows:448–451 calls set_active. E/session/documents:233–244 permits persisted ID reuse after close. |
| Missed selection | E/doc_state:332–346 invalidates caches. C/layer_multi_cmds/selection:72–82 reselects after structural edits without this bump. :49–66 can add a layer with active ID unchanged. C/layer_multi_cmds:108–109 clears. |
| Undo counterexample | C/history_menu_cmds:35–48 then E/session/history:39–51 restores the same document and increments revision. Ordinary Undo/Redo :54–75,100–121 bump even with A intact. None needs the selection helper. |
| Other repair boundaries | E/session/history:169,212–248 · C/history_cmds:194 · C/history_select_cmds:78 · C/history_options_cmds:177 · E/jobs:676–677,2408–2409,2473–2474 · C/smart_cmds/contents:360–361,380–381 · E/session/execute:299,308,368,372 · E/filters:369,379 |
| I · Verdict | A→B→A across openings can leave both document revisions unchanged. A→{A,B}→A can leave active-layer stamps unchanged. Combining broad stamps would still reject A→A. Keep existing damage tracking independent. |

| O · EC | Production selected_layers writes, 46 direct sites |
|---|---|
| Layer commands | C/layer/select:16,18,24,36,78,81 · C/layer/create:105 · C/layer/timing:275,324,641. select_only callers C/layer/select:28 and C/edit:169. No revision advance in C/layer/select:3–36. |
| Edit and creation | C/edit:73,82,171,278,646,710,833,856 · C/create:80,171,188,217,236 · C/autotrace:198 · C/camera_cmds:483 · C/content_fill:696 · C/footage_panel:193 · C/keys_more:112 |
| Properties and tools | C/prop:921,1035,1042 · C/puppet:377 · C/rig3d:356,562 · C/roto_cmds:272,632 · C/scene_detect:152 · C/shape_tool:363 · C/text_edit:285,372 · C/track:220 · C/viewer_cmds:300 |
| Prune, recall, clear | E/session/comps:76,228,238 · crates/script/src/runtime:18–19,188 clears before dispatch :190. A failed create can leave a clear (C/layer/create:348–359). |
| Additional owner changes | E/session/comps:69,193,204,245–261,275–290 · C/comp:149–160 · U/panels/viewers:276–284,351 · crates/script/src/runtime:178–209,235–243 |
| State install, reset, restore | E/session/edit:86,98–100,164–198,220,278–319 · E/history:359–368 · C/app_more:64–65 · C/batch:90–114 · E/footage/availability:275 · U/panels/layer_styles_dialog:304 · U/panels/preview_merge:54 · apps/effectcraft-web/src/persist:222 if offered |

| P · Engine owner before Review | Minimum native change at the O sites above |
|---|---|
| FC E/lib:624 | Track opening, sequence and unique ClipId occurrence including lifetime (state :481,492). Route direct TTS clear and playhead selection through the same commit as command changes. Ignore private enabled_for swaps and unchanged parks. |
| PC E/lib:209 | Track opening and unique resolved Background/layer occurrence including lifetime after repair. Include ambiguity with fixed active layer. Exclude retained opening on reorder and private temporary job targeting. |
| EC E/lib:106 | Track opening, comp and unique layer occurrence including lifetime (E/doc_state:45–74). Cover both state-install exits, retained clears on error and comp recovery. Exclude private script targeting. |
| All · G:11–34 | Session keeps last committed binding and checked monotonic revision outside history. Encapsulate mutable writes. Resolve after repair at each native publication, including nested commits within one frame or batch. Compare under the grant guard. Include empty and ambiguous states. Retire owner and invalidate pending requests before reuse or overflow. |
| All · history | Advance once per effective change, including deletion, replacement with reused ID, context switch, clear and restoration. Preserve identity through edits of survivors. Undo/Redo A→A, focus only, discarded tentative writes and same reselect add zero. A→B→A adds two even if Undo restores original A. Never rewind the counter. |

## Q2 · Atomic capture

| Label | Decision |
|---|---|
| O · V3:24–26, G:11–34, R:51–67 | Original Enable needs live matched Off review and committed selection. Confirmation, dispatch and retry preserve the original capture. Disable advances generation and revokes together. |
| P · H:257–271 | Serialize the gesture itself with selection, proof, import and approval changes. Bind request, review, editor, import, full digest/schema, uninterrupted proof version, generation, owner, occurrence, incarnation and revision together. Refuse before enqueue if missing. No Glow probes during native selection. Cancel if ordering cannot be retained. |
| P · confirmation and issue | Compare that snapshot at confirmation, discard on dismissal or mismatch. Recheck it with live Match, Off and unconsumed request at actual issue. Consume once, issue epoch, advance generation and expose Enabled in one editor commit. No later toggle. Selection after issuance leaves grant intact. |
| I · H:400–410 | Split read sees A at gesture R0, commits B/R1 then A/R2 before sampling revision, pairs A with R2 and grants stale Q. Block the commits until capture finishes or cancel Q. Both commits precede grant. Q must retain R0 or be dead. |
| O · G:24–27,119–125 | “Selection changed while Enable was pending. Still Off. Select a target and choose Enable again.” is the adopted empty-target refusal. The first sentence alone is incomplete. |
| O · G:119–125, R:121–122,155–156,204–205 | Eligible A5a fixture uses “Selection changed while Enable was pending. Still Off. Review {target} and choose Enable again.” Substitute Layer B, Clip B or B / Background, or A in each on return. Only the same live Off review speaks and displays it. |
| I · RH:13–17, H:59–69 | Fixture wording carries forward. A separate title, body and layout remain proposals. No Try number, obsolete Still Off over a winner or feedback after dismissal. |

## Q3 · Minimum native work in integration order

| O · unit in I3 | O · existing pin seam | P · change |
|---|---|---|
| Review :114, Grant :222–243 | All Cargo.toml:1 and crates/engine/Cargo.toml:1 (PC crates/engine-core/Cargo.toml:1). Session locations in Q1. | Pin merged kit. Add E/glow_review.rs and U/glow_review.rs plus glow_review/tests.rs in both. Share immutable intake, compare and guarded local commit. Require Q1 before Enable wiring. |
| Review :114, Readback :115 | E01:60–61,86–91,139–141,164–167 · V2:16 · R:39–68 | Picker, targeted drop and development create unique Off review with empty field. Manual paste into Successful test result. Require full Match and review exact, EC255 and PC255 while Off. Native selection then Q2. Show local policy and approved return, wait for separate Strength 1 Try. |
| Review EC :123 | E/cmd:175–184,280 · E/session/dispatch:10,19–35,56–68 · E/system/library:616,858 | Register independent commands. Check Match and A5 in actual handler on every route. Explicit params can skip a disabled check. Keep library install out. |
| Review EC :123 | E/menus:1043 · U/lib:43,349 · U/app/frame:217,637 · U/prefs_live:28–47 · U/native_menu:139,195 · U/menus/invoke:225 | Add review beside library, intercept targeted drops first and preserve main/floating invoker focus. |
| EC configure and Guard :124, ROOT and AE029 Try :125 | apps/effectcraft/src/main:498,527 · U/panels/viewer/frame:145 · U/frames:371,1178,2365 · crates/render/src/pipeline:822 · crates/render/src/accel:193 | Under Guard + Host reserve before source read, use fixed pre-padding slot, validate EC255, guard reuse and require current ROOT configure, draw, actual submit and synchronous Good. |
| EC ROOT and Readback :115,125,252–255 | U/display_gpu:144 · U/app/screenshot:110 · U/capture:45 · crates/gpu/src/context:2518 · crates/gpu/src/readback:142 | Bind private display to exact frame and epoch. Fence capture through clean presentation and actual ticket retirement. |
| Review FC :137 | E/commands:82–104 · E/lib:1098–1107,1125–1139,1156 · U/menus:1425 | Register non-journalled review operations. Preserve gesture capture through job polling. Compare live committed selection outside temporary enablement probes. |
| Review FC :137 | U/lib:70,212 · U/app/frame:65,133,163 · U/app/input:88 · U/menus:226,297–304,394 · U/panels/timeline/edits:279–305 | Separate review from preferences and media drops. Return focus without moving transport. Include Q1 playhead and TTS producers. |
| F1/B01 + Guard :138, P2a staging :139, Program Try :140 | crates/render/src/lib:598,632–650,714–718,761–778 · U/frames:540,911 · U/app/gpu:64 · apps/filmcraft/src/main:345,354 | Reserve before both original fetch paths. Verify clip, producer, dimensions and PTS before Motion. Guard exact float, private staging, native commit and Good. Texture registration alone earns no present. |
| Review PC :149 · omitted registration | E/install:110–135 · E/registry:108–111,222–230 · crates/engine/src/install:9–32 · crates/engine/src/install/command_ids.txt:1031–1035 · crates/engine/src/install/order_tests:18–25 | Add separate core specs and list their IDs in app order. Unlisted commands can resolve yet fail the order test. Keep C/plugin_cmds:118–139,181–200 separate. |
| Review PC :149, Grant :231–243 | U/menus/invoke:855–861 → U/jobs_ui:212–227 → E/session/execute:14–17 dispatch(false) or E/jobs:1235–1239 start → dispatch(true). Both E/jobs:1927,1954 → :1976–2002,2028–2040. | Gate at shared dispatch preserving authorization, before side effects or enqueue, including redirects. Recompare at editor-owned issue. Publish G+1, Enabled and fresh epoch together. Never use crates/plugins/src/registry:17–25 cache bump. |
| Review PC :149 | U/lib:59,329 · U/app/frame:161,204 · U/file_open:474 · U/menus/plugin_ui:25,52 · U/menus/native_menu:26–42 · U/menus/invoke:76,304 · U/menus:44,97,132 · U/canvas/tabs:92,160 | Wire modal review, targeted drop and accessible child selection. Preserve production run_typed. Count tab dismissal as cancellation only. |
| PC037 Try :150,260–262 | C/color_cmds:441–460,510–521 · C/smart_cmds/placing:323 · crates/doc/src/lib:877 · crates/format/src/convert:126 · crates/compose/src/render:65 | Verify consumed profile without silent fallback, locks and full selection. Reserve protected scratch, guard PC255 and derivative reuse. Verify modal recipient, capture exclusion and retirement. |

| Label | File audit |
|---|---|
| O · I3:87–89,114,123–125,137–140,149–150 | All named existing editor files in these rows resolve at the pins. Both glow_review modules and their test files are absent by design. External painter/backend paths are dependencies outside these three pins. |
| I · missing seams | Include Q1 publication paths beyond the short lists, EC E/cmd, PC E/install and app order, and PC U/lib from R:188–190. A:32–74,78–152,173–175 covers downstream guard work. PC C/color_cmds:442 is documentation for :444, no scratch fence there. |

## Q4 · Eight test families per editor

| P · independent setup | Inputs and approved offer after local grant (G:119–121, R:117–125,149–158,197–213) |
|---|---|
| EC | Same open comp, Layers A/B sharing opaque edge footage. Unmanaged Bpc8, no linearization or gamma blend. EC255, sRGB D65, effective Working Gamma 2.2. |
| FC | Paused plain SDR Rec.709, wide gamut off, overlapping independently selectable A/B, same original, PTS and pixels. Restore sequence and park. Exact associated linear float. Add separate follow fixture from Q1. |
| PC | Two openings A/B of same RGB U8 built-in sRGB square-pixel image. Background, default locks, full image selection in each. PC255. Keep same review live. |

O · R:74–76 gives the three exact comparison messages. E01:86–91 requires withholding even direct Enable.
P · Use new trials per variant, by request ID through drain. Record capture, native commits, proof, G, epoch and card.
P · Z means zero grants, epochs, generation advances, activations, probes, reads, decodes, Try attempts, submits,
handoffs, presents or Glow history from that request. Preserve native edits. An isolated refusal stays Off.
P · One grant means one local epoch and one generation advance together, zero automatic Try, pixel reads or edits.

| P · each of EC, FC and PC | Independent inputs → expected result | Wrong implementation excluded |
|---|---|---|
| 1 · positive | Import X Off. Paste intended 64 lowercase hex + one space + exact schema with/without one final LF. “Match. Still Off.” Select A. Deny once (Z), then fresh Enable and confirm → 1, peers Off. Separate qualified Try → 1 private present, 0 extra grants. | Auto-enable, auto-Try, shared approval, rejected Test framing |
| 2 · proof | Target already present. Empty, partial, malformed, two lines → “Missing test result. Paste the complete line from test.” Valid wrong digest alone or schema alone → “Mismatch. Check the tested package and test result.” Each Z before enqueue, normal/direct/dev. PC both entries. Edit proof away then restore before issue → old Q Z. | Disabled button only, prefix compare, execute-only gate, proof resampling |
| 3 · swap | Retain X line. Import previously passed Y with same metadata/schema but different digest → mismatch as #2, Z. Intentionally import older X after a later pass, paste X, select and Enable → 1. Replace matched X while Q waits by Y or identical X → empty Off, Q Z, rematch and reselect → fresh 1. Path swap alone after immutable copy → X still grants 1. | Reopening path, reusable Match, historical pass or digest-only reinstall |
| 4 · A5 | Hold Q at capture, before confirmation, after it and at issue separately. Commit B only then independently B→A from A in one redraw. Q alone Z, show §Q2 refusal for current B or A. Repeat returned A with fresh Q2 queued before drain. Both orders (Q,Q2)=(0,1), no late overwrite. Grant first → 1 stands. | Split capture, endpoint equality, redraw sampling, compare then deferred issue, total-only count |
| 5 · stable binding | Separate focus out/back inside review, same reselect, discarded choice and unrelated Undo → ΔR=0 and Q=1 each. Include FC follow off with restored park, temporary enabled_for and PC Undo Clear History. | Dirty flag, broad revision, speculative write or focus counter |
| 6 · duplicates | Two confirmed requests from same matched Off G0. Deliver 1 then 2 and reverse in fresh trial before Disable/Try → (1,0),(0,1). Observe one atomic Enabled/G1/epoch. Loser Z, PC detail “grant changed since queued”. | Double grant, split publication exposing Enabled/G0, loser overwrites winner |
| 7 · Disable | Two confirmed at G0. Q1 grants G1, Disable revokes to Off G2, stale Q2 Z, fresh Q3 G3 → (1,0,1). Keep same target and proof. | Checking only Off or digest, delayed revival |
| 8 · Preview | Request Preview while Off, before and after Match and after Disable → Z each. Off Try gives “BLOCKED — This Glow build is Off.” Preview of already enabled X adds zero approvals and cannot enable another editor. | Preview or development silently approves |

| P · #4 variants | Additional decisive inputs, same counts |
|---|---|
| All | Clear, ambiguity, deletion, same-ID replacement, owner switch and actual binding-changing Undo/Redo or restoration. Verify commits before release. Empty target uses G:26–27. Require Off after Q when first. A separable final check must fail if a change commits before epoch issue. |
| EC | layer.select via C/layer:96, plus surviving clear after failed create then reselect A if exposed. Private rollback without published change belongs to #5. |
| FC | timeline.select plus follow on, playhead.set (E/commands:3387–3390) or direct set_playhead into B then A. Record two selected occurrences with unchanged project revision. |
| PC | set_active(B) then set_active(A). Separately add a second layer before capture, then A→{A,B}→A within one opening with active layer fixed. Mix execute/start in #6–7. Run start and duplicates before Disable. |

## Q5 · What developers can prove

| O · headless entry | P · use real engine state with deterministic delivery barriers |
|---|---|
| EC E/lib:368, E/session/dispatch:10–35, C/layer:96 | Build in-memory comp, call actual layer selection, edit, history and guarded command paths. |
| FC E/lib:816,833,1098,1716, E/commands:3511 | Use in-memory sequence with jobs settled. Exercise both direct playhead and command selection. No media decode for grants. |
| PC E/install:128–137, E/session/documents:18–24,138,236, E/jobs:1235,1927 | Initialize command registry in test process before core Session. Add two documents. Exercise execute and start directly. Assert dispatch flag and decision, even when start completes inline. |

P · Left column of proof needs no installed app or owner item. Use host fixtures and counters without guest work.
P · Right column needs actual production routes after O2 or later. Simulated UI events alone earn no installed credit.

| Q4 | P · crate or engine | P · installed or route proof deferred |
|---|---|---|
| 1 | Validate sealed fixture, compare both line forms, inspect Off, deny, grant, check offer metadata, isolate editor instances. | Picker, targeted drop, dev, Finish and policy readback, separate real Try, accepted present and retirement. Both FC fetch arms. |
| 2 | Direct parser and dispatch refusal strings, queue count, proof withdrawal and restoration. PC start(true) and execute(false) independently. | Paste, Return, disabled action, keyboard and speech. Trace PC background run_typed → start with empty, withdrawn and valid proof. Hold if unreachable. |
| 3 | Immutable retained bytes, replacement and same-byte reinstall, mocked unequal identity plus stale Q. | Actual export substitutions before EC Inspect, after FC Inspect and before PC picker copy. Strict same-version Y held independently (V3:15–16). |
| 4 | Schedule capture contention, then commits before grant without waiting under lock. Check revision trace, request IDs, both orders, history and isolated stale Q. | Gesture ordering, same live review in one redraw, real ruler, EC script if available, PC tabs, accessible refusal. Modal exclusion or dismissal leaves live case unproved. |
| 5 | Same reselect, unrelated Undo, no binding events, private probes and discarded tentative changes. | Actual Tab and back, Details focus, floating viewer survival, PC modal traversal. A no-op is no focus proof. |
| 6 | Deliver two captured requests in both orders. Observe single commit at publication, including PC across both dispatch modes. | Mixed panel/direct/dev deliveries, late card and speech checks. |
| 7 | Hold second request across revocation, check G0→G1→G2→G3, drain and replay. | Keyboard Disable, Off after repaint, stale status suppression, actual pending preview removal. |
| 8 | Call preview decision while Off and enabled. Count approval writes, epochs and peer state. | Real Preview and dev controls. Confirm no implicit approval in visible or persisted state. |

O · V3:27, I3:294–300 keep B4 separate. True trap awaits a fallible boundary and O2. Trace degraded success
through first admission and warm lookup after repair independently. Neither arm is established by grant tests.

## Q6 · Reconciliation

| I · discrepancy | Earlier locator | Controlling locator or correction |
|---|---|---|
| A5 still pending | R:33–34,80–91 | V3:4,24–26 · G:11–34,119–125 |
| PC helper scope | L:58,125 · RI:16–19 | V3:24 · N:184–201 · RN:107–119 · Q1 PC |
| FC producer gap | N:24,145–148,180 · I3:137 | RN:86–96 · FC E/lib:1716–1723 · E/sequence_tools:308–315 |
| Cancellation-only wording | G:13–14,29–31 · M:119,130–131 | V3:24 · L:58,125 · RM:14–17,24–32 |
| Initial capture cut | I3:224–229 · RH:31–46 | G:11–13,29–30 · H:257–268,400–410 |
| Strict swap credit | R:256–265 | V3:15–16 · M:62–65 |
| Native dependency missing | I3:114,123,137,149,222–243 · RI:16–19 | RN:147–153 · Q1, Q3 |

## Open before coding

I · No unresolved design choice blocks native test code. The three engine units block reliable Enable wiring.
P · Index owner should add all three dependencies. Adapter owners should include registration and capture cuts.
I · O2, strict Y and native recipient qualification limit later proof only (V3:15–16,24–27, I3:245–262,296).

## Inputs

O · Git pins plugins-effectcraft 212e73e0a0af, plugins-filmcraft 9a5b06ca4b9f, plugins-photocraft f488dbacd4bb.
O · SHA-256 prefixes from shasum. All supplied prefixes match. Signed files under plugins-home a11a5ee,
docs/system/plan/design/. Other keys under CACHE/w5/<name>/<name>-final.md except A.

| O · key | File or packet | SHA-256 prefix |
|---|---|---|
| E01 | E01-r5c-walkthrough-erratum.md | daa9f3c162b51ecb |
| V2 | VB2-vote-batch-2.md | d491510046a5bee0 |
| V3 | VB3-vote-batch-3.md | a6e8f7376e9f3558 |
| L | LIMITS.md | b76454feca803b0c |
| A | PK-HANDOFF-EDITS-APPLY-r2/PK-HANDOFF-ADAPTERS-r3.md | 68c30c582d0582c3 |
| R | PK-HANDOFF-EDITOR-ROUTES-r2 | 2eea0d5cbf8f4a6b |
| G | PK-GRANT-BOUNDARY-ECFC-r2 | b2387a6280ce3bda |
| I3 | PK-IMPL-ORDER-r3 | e0c4d407335a4e9f |
| RI | RV3-PK-IMPL-ORDER | 0e53cb94ff931adc |
| N | PK-A5-NATIVE-REV | c5fa19eb399b8653 |
| RN | RV-PK-A5-NATIVE-REV | 242fa2c6b515f78f |
| H | PK-A5-GUIDE-RELEASE-r2 | 258ab5884a2d86aa |
| RH | RV-PK-A5-GUIDE-RELEASE | bbcce238b4aa7b93 |
| M | PK-EDITOR-MATRIX-VB3 | 6de745c0c5b195f1 |
| RM | RV-PK-EDITOR-MATRIX-VB3 | 9c2a64b835dd3804 |
