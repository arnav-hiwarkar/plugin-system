# D36c · Portability probe: AniCraft

> **Integrator note (Fable, 15 December 2026).** Task SUP-N (Sol 6.2 High, Mac), written 07:31 UTC. Independent probe
> of the shared contract against AniCraft `3466648aa806`. Checked on receipt: no private paths, line lengths, links.
> The probe did not see the common-foundation draft (D35), by design. **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026, task SUP-N, AniCraft pin `3466648aa806`: independent probe, not reviewed; source reading and
arithmetic only. Verified clean AniCraft and comparison heads `212e73e0a0af` (EffectCraft) and `c1f389a794fb`
(VectorCraft). Design read at `931edee`. Quantities are arithmetic (including source counts and literals) or estimates.
Dates, versions, IDs and citations are identifiers.

## Native editor at the pin

- **Document and exposure sheet.** A document owns ordered scenes, library symbols, bitmaps, sounds, swatches,
  guides/aids and publish settings. A scene names a timeline; a symbol has its own timeline and kind (graphic, movie
  clip, button). Timelines order layers, including artwork, folder, guide, mask, camera and armature roles. A layer owns
  shared keys with start, duration, elements, tween or motion, pose, sound, label, script and effects. A plain hold is
  one key covering a half-open range; lookup partitions by start and checks coverage. A gap differs from an empty key.
  Raw cels are these artwork bundles by convention. I found no independent drawing/cel bank, persisted exposure ID or
  scene ID. Shared arcs support copy-on-write, not user-visible drawing linkage. Elements can keep an ID across keys. A
  reusable drawing can be authored as a library symbol with a keyed instance.
  plugins-anicraft/crates/doc/src/lib.rs:580,1294,1352,1358,1382, 1626,1677,1862,1983,2009;
  plugins-anicraft/crates/engine/src/onion.rs:389.
- **Rig, colour and deformation.** Parent layers follow the evaluated lead object's transform (peg-like parenting).
  Armatures have bone IDs, joint limits, keyed poses, skin weights on rest paths and a native spring evaluation. Warp
  pins can deform outlines and bitmap meshes. Fills contain actual solid/gradient/bitmap paints, with RGBA and colour
  effects. The document's named swatches store solid colours or gradient ramps. Applying one sets paint, with no
  observed persistent swatch link in a shape. There is no observed indexed colour-model substitution for all existing
  strokes. plugins-anicraft/crates/doc/src/parenting.rs:149;
  plugins-anicraft/crates/doc/src/armature.rs:119,478,577,653,743; plugins-anicraft/crates/doc/src/skin.rs:51,94,250;
  plugins-anicraft/crates/doc/src/warp.rs:59,75; plugins-anicraft/crates/doc/src/lib.rs:70,206,2032;
  plugins-anicraft/crates/doc/src/swatch.rs:21,31; plugins-anicraft/crates/engine/src/cmds_swatch.rs:197;
  plugins-anicraft/src/swatches_panel.rs:105.
- **Time.** Keys and evaluator calls use zero-based integer frames. Document locate concatenates scenes into a movie;
  the editor can work on a local scene or enter a particular symbol. Stage fps is stored as finite binary float after
  repair; playback steps integers from audio position or accumulated wall time. Classic/shape and motion interpolation
  evaluate at these integer frames. There is no observed native fractional drawing sample. Reference video maps frame
  offset to seconds, and audio works in samples; neither adds drawing subframes. A Graphic uses key-relative offset plus
  first frame and loop/clamp/fix policy. Linear MovieClip playback uses the start of the contiguous run with the same
  element and symbol. Test Movie owns occurrence-specific playheads, input and jumps. Its tick is neither a unique
  dispatch address nor a linear export clock. plugins-anicraft/crates/doc/src/lib.rs:568,1952,2176;
  plugins-anicraft/crates/doc/src/eval.rs:335,367,430,859,1235; plugins-anicraft/crates/doc/src/player.rs:225,419,909;
  plugins-anicraft/crates/doc/src/video.rs:51; plugins-anicraft/crates/doc/src/sound.rs:456;
  plugins-anicraft/src/app.rs:4593,4637.

## Frame path and consumer inventory

1. **Choose pose and layers.** Movie `evaluate` locates the scene and calls `evaluate_scene_camera`. Scene editing
   without camera, a standalone symbol, an in-place timeline with a transform and Test Movie each have separate entry
   points. `eval_timeline` builds clip chains, orders visible layers by native order/depth, identifies guides, and
   resolves the authored key, tween/path guide, pose and springs via `evaluate_shown`. Then it applies camera
   attachment/depth and parent transforms, builds an isolated group where native look requires it, and recurses through
   symbols with their own sample. Paths, text outlines, paints, bitmap references, masks, warp meshes and filters become
   display items/groups. Display-list budget cuts are observable incompleteness.
   plugins-anicraft/crates/doc/src/eval.rs:14,89,132,239,257,269,280,292,
   335,358,367,958,1005,1011,1026,1051,1096,1161,1171,1235,1290.
2. **Stage and onion.** Stage builds tile jobs from a committed or prepared view with camera, front/parent in-place
   context, focus and reference-video frames, then draws cached/native tiles. Engine display lists separately feed
   picking/analysis and the worker evaluates/reuses scenes. Onion selects eligible layers and nearby frames (or key
   starts), evaluates each frame, keeps selected layers and mask support, applies tint/outline and interleaves by layer.
   Edit Multiple Frames picks editable key starts. The keys-only shortcut skips the covering untweened key even if a
   nested graphic animates inside it. Driver: viewer, off-time ghosts before tint, parent ghosts, prepared previews and
   pasteboard. Distinguish evaluated pixels from source-scope raw editing paths.
   plugins-anicraft/src/stage.rs:1229,1238,1318,1393,1412; plugins-anicraft/crates/engine/src/lib.rs:1224;
   plugins-anicraft/crates/engine/src/editing.rs:278;
   plugins-anicraft/crates/engine/src/render_service.rs:173,277,298,363,382,426,491,500;
   plugins-anicraft/crates/engine/src/onion.rs:209,222,258,285,353,369; plugins-anicraft/src/video_import.rs:410.
3. **Rasterize.** CPU renders coverage, paints, masks and isolated filtered groups from the list in parallel. GPU
   prepares/bins the same scene, has independent filter passes and supports readback or retained premultiplied textures;
   oversized/unsupported cases go through the full render or CPU host path. Scene/view/tile identity includes state and
   render settings, with byte-bounded image caching and invalidation when demand changes. Kit attachment needs its own
   generation and lease tracking across both backend paths, including hits and already submitted GPU work.
   plugins-anicraft/crates/render/src/lib.rs:25, 39,62,74,139,151,356,411,470,535;
   plugins-anicraft/crates/gpu/src/lib.rs:3,130,662,673,826; plugins-anicraft/src/gpu_stage.rs:197,586;
   plugins-anicraft/crates/engine/src/render_service.rs:516,724,1032.
4. **Other viewers/analysis.** Test Movie builds its own list and uses its own render route; it needs a driver with
   distinct player scope. Library per-symbol previews and Frame Picker render directly. Recents and templates take a
   directly rendered first frame. Drive affected previews or mark them unavailable/historical with provenance. Raw
   library bitmap inspection and editable-path picking are source scope where explicitly defined. A visual sampler can
   inspect an effected pixel only through an admitted driver; a paint/shape sampler remains a different operation.
   plugins-anicraft/src/test_movie.rs:619; plugins-anicraft/src/library.rs:949,993;
   plugins-anicraft/src/frame_picker.rs:136; plugins-anicraft/crates/engine/src/cmds_recent.rs:81;
   plugins-anicraft/crates/engine/src/cmds_template.rs:119,185; plugins-anicraft/src/stage.rs:2314,2360.

- **PNG still and PNG sequence.** Driver through separately called PNG renderer and batched sequence. Poison final PNG
  for one frame.
- **GIF, APNG and animated WebP.** Driver for all source frames; coalesce only equal admitted outputs, after state
  steps. Check ordered durations and decode.
- **Sprite sheet.** Driver before packing. Native full-cell grid plus JSON, separate writes, no observed trim/dedup or
  exact duration in that output. Stage both.
- **MP4/WebM.** Driver at actual RGBA writes to encoder stdin and paired temporary WAV. Check first/last frames, audio,
  drain and final bytes. Desktop only at pin.
- **WAV.** Driver for affected sound inserts on mix output. Source scope with respect to visual-only placements.
- **SVG still and sequence.** Structural duty. Qualify an explicit bake if accepted with loss; otherwise refuse
  unsupportable live raster placements, even if native SVG filters exist.
- **Lottie.** Refuse unsupported live placements. Existing writer lists filters as omitted; no editable substitution
  follows from pixels.
- **HTML player.** Own structural writer and audience semantics. Live guest/required effect unsupported until portable
  equivalent is proved. Offer explicit linear bake elsewhere.
- **Legacy extension exporter.** Replaces a bounded movie/frame JSON reader and single returned file. Typed structural
  or leased raster reads need separate qualification.
- **Publish desktop, browser, direct commands and CLI.** Same rules at each writer. Browser VFS/archive/download is a
  distinct final sink. Prevent per-file fallback after grouped staging failure.
- **Native save, recovery, template document and clipboard transfer.** Preserve/remap owned records and dependencies;
  any rendered embedded/adjacent preview has its own route.
- **Swatch/brush/filter/macro saves.** Native preset/source scope. Never claim an occurrence was rendered.

Writer anchors: plugins-anicraft/crates/engine/src/cmds_file.rs:374,736,755,791,801,842,856,884,932,940,955,
971,1006,1052,1074,1116; plugins-anicraft/crates/engine/src/anim.rs:342,380,385;
plugins-anicraft/crates/engine/src/cmds_sound.rs:526,589,606; plugins-anicraft/crates/render/src/svg.rs:25,102,172;
plugins-anicraft/crates/render/src/lottie.rs:568,664; plugins-anicraft/crates/render/src/html.rs:930,1166;
plugins-anicraft/crates/engine/src/plugin_export.rs:118,125,166,268; plugins-anicraft/src/plugin_export_ui.rs:86;
plugins-anicraft/crates/engine/src/publish.rs:176,437,463,509,751; plugins-anicraft/src/publish_panel.rs:186,221,243;
plugins-anicraft/src/platform.rs:667,1298,1312; plugins-anicraft/crates/cli/src/lib.rs:120,334,374;
plugins-anicraft/crates/engine/src/cmds_template.rs:185; plugins-anicraft/crates/engine/src/cmds_modify.rs:260. Import
evidence: native open, legacy scene interchange and Lottie/dotLottie at
plugins-anicraft/crates/engine/src/cmds_file.rs:242,326; SVG/raster/layered-image/sound import at :408,660,711;
reference-video import at plugins-anicraft/crates/engine/src/cmds_video.rs:122. I found no native legacy scene-package
writer or editable timed-part atlas writer; PNG+JSON is a rendered cell atlas.

## From sampled input to saved edit

- **Stroke.** Stage dispatches separate drawing tools, with Brush/Paint Brush routing press, drag and release to native
  brush state. UI reads pressure/tilt per UI frame and draws a sweep; stored stroke samples carry position and optional
  pressure. Thus OS samples and accepted brush samples are different streams. Release submits `draw.brush`; long stroke
  tracing can defer to a worker with a pending ink trail. A prepared trace must match its original request. Native code
  traces/fits an outline, clips to selection/fill regions for the respective modes and builds a local-space filled
  Shape; opaque raw art can merge in paint order, an object/wash can stay separate, or Paint Brush can author a
  centreline/width profile. Regular held artwork edits the covering key; blank or classic-tween interiors can insert a
  key and motion edits use the motion path. The target, clipping and merged topology belong to the host.
  plugins-anicraft/src/stage.rs:681,885,925; plugins-anicraft/src/brushtool.rs:237,250,265,306,330,357,435;
  plugins-anicraft/src/ink.rs:46,72,95,102; plugins-anicraft/crates/engine/src/cmds_brush.rs:245,261,311,
  334,379,403,441; plugins-anicraft/crates/engine/src/lib.rs:1309,1344.
- **Undo and persistence.** Mutating dispatch snapshots, validates and restores failed changes; some nonmutating
  commands still write files or settle state. Groups, provisional cuts and gestures have distinct lifetimes. History
  swaps shared document snapshots and includes session targeting; it does not make external effects transactional.
  Native save serializes typed JSON with a shared path table, picking the lowest representable envelope, and replaces
  via adjacent temporary + rename. Load checks size/type/version and sanitizes; the typed projection is no general
  opaque field store. Autosave snapshots committed dirty data, defers on gestures, writes a recovery copy in a worker,
  and cleans on save/clean end. Recovery scans sessions and reopens unsaved; browser separately persists a copy and
  restores through its VFS. Preserve authored ID high-water through rollback and maintain the prior verified generation
  in a future carrier. plugins-anicraft/crates/engine/src/lib.rs:667,702,819,850,910,967,1107,1123,1153;
  plugins-anicraft/crates/engine/src/history.rs:26,130,168;
  plugins-anicraft/crates/engine/src/format.rs:13,27,293,302,324; plugins-anicraft/crates/doc/src/lib.rs:2056;
  plugins-anicraft/src/autosave.rs:140,184,255,293; plugins-anicraft/crates/engine/src/recovery.rs:140,176,242,291,473;
  plugins-anicraft/crates/engine/src/cmds_recovery.rs:70; plugins-anicraft/src/web.rs:519.
- **Commands and extensions.** `CommandSpec` is the UI/engine/CLI spine. Arithmetic source count: 435 distinct literal
  IDs from non-test Rust matching first IDs of `c(...)` or `CommandSpec { id: ... }`, not a live count. CLI exec/JSON
  lines and MCP (headless with roots or live bridge) are host automation, not guest authority. Macros replay registered
  commands. Pin contains a separate bounded, interpreted Wasm loader with command, frame script, exporter and ease
  manifest kinds. Load instantiates and samples ease code at discovery; command guest gets JSON document/elements and
  whitelisted nested commands, player guest gets distinct requests/replies, exporter gets frame JSON; native ease stores
  samples. User timeline script source compiles a supported subset to typed actions. There is no existing shared-kit
  install, raster guest slot, live vector brush guest, portable bone solver, or shared grant ledger in this trace. A
  command can author a native filter or pose. That does not make it a guest render filter or per-sample tool.
  plugins-anicraft/crates/engine/src/lib.rs:147,168,243,810,1052;
  plugins-anicraft/crates/cli/src/lib.rs:222,450,507,777,805; plugins-anicraft/src/main.rs:269,293;
  plugins-anicraft/src/remote.rs:175; plugins-anicraft/crates/engine/src/cmds_macro.rs:56,252;
  plugins-anicraft/crates/plugins/src/manifest.rs:17,106; plugins-anicraft/crates/plugins/src/runtime.rs:16,264,327,493;
  plugins-anicraft/crates/engine/src/cmds_plugin.rs:15,33,85,251;
  plugins-anicraft/crates/engine/src/cmds_script.rs:79,95; plugins-anicraft/crates/engine/src/player.rs:55,251;
  plugins-anicraft/crates/engine/src/cmds_ease.rs:327; plugins-anicraft/src/app.rs:1091;
  plugins-anicraft/src/plugins_ui.rs:30; plugins-anicraft/src/platform.rs:674; plugins-anicraft/src/web.rs:62,92.

## Earlier host chapter audit

Ranges refer to the pinned `docs/system/apps/anicraft.md`. True = source/arithmetic confirmed. Changed = scope
corrected. Not found = proposal or unverified by this read. Native anchors refer to the trace above.

- **3–36 snapshot.** True pin, editor, automation, dependencies, literal command count, document, history, native raster
  and old kinds. Versions/revs at plugins-anicraft/Cargo.toml:62,65,107,154,222 and plugins-anicraft/Cargo.lock:2007,
  2646,7667. Not found generated offer, same-symbol guest isolation or old-system replacement.
- **40–60 compute kinds.** True paths/tween, curves, brush, groups and audio. Changed anchors describe native look, not
  guest insertion. Not found proposed levels or bitmap synthesis via guests.
- **61–89 commands/UI/I/O/jobs/live elements.** True text, snap, data, import, player, UI and publisher counterparts.
  Changed legacy exporter serves evaluated structural JSON. Not found the listed suite slots.
- **90–116 assets/exclusions/overlay.** True native swatches, gradients, presets, fonts and planar stage. Not found kit
  asset slots, editable guest handles or passive overlay qualification. Exclusions describe a paper offer.
- **118–155 extensions.** True native keys, draft snapshots, PCM and player. Changed reference video has a source clock
  but no clip transition. Not found listed kit offers, bounded suite feedback, signed/web routes or speech alignment.
- **157–241 API and transaction.** True native entities and commands. Changed scene/exposure IDs are required additions;
  rollback is not a private draft. Not found typed families, `app.anicraft`, guarded edits or rig bake/restore/capture.
- **243–265 copy, split, camera.** True native copy, split and depth. Changed split restarts untouched graphics. Not
  found full dependency remapping and occurrence-only guest isolation.
- **269–308 timing, geometry, brush, ease.** True native integer tween/loop, brush and sampled curves. Changed output
  boundary policies differ. Not found live processor insertion, post-consent ease batch, source-curve retention or
  expression.
- **310–349 planes, stages and state.** True colour surfaces, masks and groups. Changed conversion is proposed; add
  thumbnails, Test Movie and typed sampling. Not found plugin render stages, receipts or feedback checkpoint reuse.
- **351–367 audio.** True trim/loop/mix and its boundary arithmetic: 11 × 11,025 ÷ 66 = 1,837.5. Not found guest sound
  insert, actor/AudioWorklet parity or speech alignment.
- **369–399 player.** True synchronous native dispatch, key-start events, path-specific playheads. Not found suspendable
  candidate, stamped async reply with atomic effects, or portable data that delivers those guest semantics.
- **401–429 export.** True native writer routes; arithmetic sheet case 60 × 2 cs = 1.2 s at 60 fps. Changed no shared
  exact clock and no atomic group. Not found trim/pivot/dedup proof, evaluated vector schema or joined plugin streams.
- **431–452 UI/picker.** True stage and picker anchors, arithmetic source bounds on thumbnail count/time
  (plugins-anicraft/src/frame_picker.rs:28). Not found SDK mounts, body replacement, sequenced gesture or draft picker.
- **454–566 storage, obligations, changes.** True path table, typed decoder, legacy ID/entry, existing anchors and no
  general Job host. Not found new carrier, retention/remap, fallback or common ports. Size figures are estimates.
- **568–754 inventories, package proofs, risks.** Not found installed grades, old-loader retirement or evidence for
  performance/portability. Source review does not repeat paper joins or evaluate foreign products. Native old loader
  remains.

## Contract classification at the pin

Class marks describe where a design obligation lands. A = shared as is, P = shared through a profile, W = adapter work,
N = native change, X = not applicable, B = cannot host as written. A describes reusable rules, with no installed
capability credit. W line estimates are included in the later patch totals. D04/D13a/D15/D19/D22 references point to the
pinned design chapters.

- **A · Request life cycle.** D04:13 “A **render request** asks a pure node for pixels or samples. It never touches
  undo.” Applicable to a declared raster computation.
- **A · Undo semantics.** D04:51 “A published change is one host transaction and one undo step.” A held-cel edit can
  expose that invariant.
- **A · Queued vs live.** D04:39 “A **live document revision** and an **immutable queued export snapshot** are different
  things.” Same distinction needed for Publisher.
- **A · Permissions, trust and revocation rule.** D04:37–38 “cache lookup, cache insertion, device submission and
  publication”; D19:268 “without making local grants portable”. Apply all rechecks, with local offline grants and no
  guest network.
- **A · Admission and leases.** D04:28 “Over budget: wait, shrink tiles, or refuse. Never a silent lower quality”;
  D04:134 “An input lease ends at its last reader or device fence”. Native caches do not replace these rules.
- **A · Placement status.** D04:54 “occurrence × evaluation generation × route”. A ready stage and failed SVG are
  simultaneously meaningful.
- **P · One-input raster entry and read stage.** Define isolated artwork or composite before placement, backdrop
  independence, mask/opacity order, orientation, halo/growth and tile grid. D04:27 asks for a picture “from which
  decode”; vector artwork needs renderer-produced input. D19:123 `StackInput` fits once the host owns rasterization;
  `From/To` assumes paired clip sides.
- **P · Raster formats and result.** Define linear premul float, transparent-black policy, scale, colour domain, origin,
  alpha and the native return conversion. D04:25,30 treats layout as demand and checks shape/finiteness; AniCraft starts
  from encoded premul and a vector display list, with independent byte sinks. D19:173 forbids changing the semantic
  profile silently.
- **P · Time and declared `Current`/`LocalFrame`.** Define movie/scene/symbol frame domains, frame boundary rule,
  key/tween observation, occurrence mapping and edges. D13a:104 assumes containing comp/sequence and preserved subframe
  phase. Refuse or project fractional reads. Source bases are reserved for a separately bound, indexed media rendition.
- **P · Placement ownership at binding.** Define allowed scene/layer/symbol-use owners, before/after rasterization
  stage, legal lanes, copy/remap and limits. D19:164–174 permits a native slot but its stack/clip example supplies
  `StackInput` or transition lanes; an exposure or occurrence cannot be captured by treating its row as a raster layer.
- **P · Narrow motion modifier.** Per-unit transform/opacity/colour on evaluated repeated elements before flattening.
  D04:13,25 supplies pixels/samples at effect time, with no authored/evaluated drawing unit distinction; D19:137 assumes
  time-keyed lanes. Profile must pin units, per-unit IDs and sampling space; SDK:1692–1694 supports deltas, not bone
  constraints/topology.
- **W · Session reads and command/edit entries.** DocumentPort snapshot projections and typed target commands, approx.
  320–500 lines. Reject implicit selection and live settlement. SDK:3656 gives the one-transaction projection seam.
- **W · Views, parameter and UI mounts.** Keyed host widget tree, shortcuts, focus and badges via native shell, approx.
  220–360 lines. Canvas hit and capture need a separate tool path.
- **W · Assets and importer/exporter registration.** Local data-only presets/swatches, importer draft and exporter sink
  descriptors, approx. 180–300 lines. Streams and writers remain native work.
- **W · Runtime mount and grant enforcement.** Desktop registry/offer, broker and gate across UI, CLI and jobs, approx.
  250–400 lines. Replace discovery execution and old JSON policy. Runner still experimental (D04:141–161); the app
  entitlement dictionary is empty (plugins-anicraft/packaging/macos/entitlements.plist:9).
- **W · Memory accounting integration.** Approx. 150–250 lines of adapter accounting for native tiles, prepared scenes,
  loans, GPU fences and encoders. Arithmetic: five co-resident 256² RGBA32F item tiles alone cost 5 MiB, before
  expanded halos, copies, masks, scene lists, nested groups and writer leases. Bound actual simultaneous residency.
- **N · Durable identity and occurrence snapshots.** Add scene/exposure allocation, document incarnation, stable owner
  references, nested use path, revision and exact clock/phase. Top-level display item IDs collapse nested identity.
- **N · Private change, undo and recovery.** Add genuine private draft/side-effect deferral, new carrier with opaque
  framed slots, atomic save/recovery and preservation through clipboard/duplicate/queue. Existing Snapshots and typed
  format are the seams.
- **N · Viewer/onion/tile drivers.** Insert before tint/composite; carry real nested masks and look through CPU/GPU,
  validity gates on cache and shared scheduling. Existing filtered runs are native only.
- **N · Independent thumbnails and derived reads.** Route evaluated symbol thumbnails, Test Movie, recents/templates and
  visual sampling or refuse. Do not let a rendered thumbnail use raw vectors under a current badge.
- **N · Every writer and receipts.** Add guarded staged members, actual post-conversion plane accepts, encoder drain,
  group publication and read-back. D04:44 defines commit but current counts/paths do not prove which inputs were
  consumed. Use D21 plus its open L-001/L-035 checks.
- **N · Tools.** Add ordered capture and private preview/commit over native stroke paths; full raw pen streams need
  frontend capture work. Never use the undo stack as the live draft.
- **N · Jobs.** Add bounded cancellable Job runner and stale adoption guard. Native publisher and trace worker are
  specific; D15:214 sealed choices still need host target validation.
- **N · Saved and adoptable derived data.** Add record retention, stamps, asset storage and provenance. D22's
  install/adopt distinction fits; its range + source-rendition stamp cannot express distinct drawing, occurrence and
  dependency reuse as written.
- **B · Previous drawing / authored object sampling.** SDK operation. D13a:106–115 is decoded-image order with
  source-only stage and ambiguous inverse. Add authored-neighbour selector and authored input lease, or withhold it.
- **B · Live rig/geometry-changing result.** SDK operation and host seam. D04:30 validates pixel layout/extent. SDK
  transform deltas and one generic path port cannot express bones, weights, constraints and topology edits.
- **B · Continuous/sub-frame pose.** Host change. Integer evaluator has no qualified fractional scene pose. Do not
  synthesize tween-at-fraction from adjacent rasters.
- **B · Test Movie suspendable guest replies.** SDK operation and host change. Player step/event generation and commit
  surface separate from change/render. Keep unavailable until typed candidates replay under late/duplicate delivery.
- **B · Browser guest compute.** Host change and runtime dependency. D04 desktop runner has no browser arm; D26 targets
  another host. Native browser UI refuses package install.
- **B · Arbitrary scripts and online providers.** Policy. No raw authored executable migration, foreign runtime, network
  or implicit process grants. Local typed actions and commands remain distinct.
- **X · Paired clip transition.** No native paired cut with handles between artwork exposures. A native tween is a
  derived drawing, not two pictures plus progress.
- **X · Depth/deep/3D material data and note instruments.** No matching scene/plane/device or instrument model in this
  editor. Layer depth and 2D warp meshes do not supply them.

## Exposure arithmetic and identity

One layer at arithmetic 24 fps, frames zero-based: A `[0,3)`, B `[3,6)`, gap `[6,8)`, C `[8,12)`, D `[12,15)`. For
illustration C has a linear classic tween to D, compatible element IDs and endpoints at horizontal positions 0 and 40.
Assume a declared native integer floor for external time projection and a hypothetical authored-neighbour read which
skips gaps, uses authored exposure order, and returns an authored key and anchor (not live prefix pixels).

1. **Hold.** At f=5, `LocalFrame(-2)` resolves f=3 at 3/24 s, the same B key; animated inputs, masks or effect lanes can
   differ at 3 and 5. The previous authored drawing is A, anchor f=0. If a user instead asks for the last *presentation*
   of A, that is f=2. This needs a separate anchor choice.
2. **Blank and inbetween.** At f=9 the C-to-D result has progress (9−8)/(12−8)=1/4 and x=10. `LocalFrame(-2)` resolves
   f=7, a valid empty sample. Authored predecessor of C by the declared policy is B at f=3. `RepeatBoundary` cannot
   manufacture artwork across the gap. Two placements may share the input topology without sharing the derived pose at
   f=9.
3. **Cycle.** Put a Graphic in B whose first frame is 0 and child length is 2. At parent f=5, offset 2 gives child 0 in
   cycle 1. At f=3, offset 0 gives child 0 in cycle 0. A parent `LocalFrame(-2)` may see equal upstream geometry while
   prior child presentation relative to f=5 is child 1 at parent f=4. An authored predecessor *within the child
   definition* before child 0 is absent under no-wrap semantics. Switching to cycle-wrap or parent predecessor changes
   the question. No native key row is sufficient as a cache key.

“The picture two frames earlier” means reevaluate the **specified containing clock**, at that frame, using the permitted
prefix and the actual occurrence/parameter states. Name which containing timeline; do not subtract from wrapped child
ordinals when the request is in the parent clock. `SourceOrdinal` can walk an explicitly bound bitmap/video rendition.
It cannot mean prior distinct authored drawing across holds, gaps, split copies or cycles. Arbitrarily turning drawings
into “decoded frames” would also lose which prefix and parameter time to evaluate. Host-indexed authored neighbours need
named gap, wrap, duplicate and anchor policies, distinct from presentation and source edges.

**Persisted vs evaluation identity.** Today an authored raw drawing is addressed by timeline owner, layer, key start and
element IDs on a snapshot. Start changes on move, and IDs can survive copied keys. Introduce persistent IDs for editable
exposure artwork and its exposure/use links wherever separately reusable; do not infer identity from Arc sharing,
labels, pixel equality or a frame number. Keep identity on a move or duration-only edit, allocate a distinct exposure
for a split tail, preserve a common definition only for an explicit shared reference, and assign independent artwork on
an editable copy/detach. The original or its continuing prefix keeps its IDs. Undo restores exact authored identities
and does not recycle allocation; an inbetween has a derived address (inputs, tween, local time, occurrence, revision),
with a new authored ID only at explicit bake. Evaluation carries parent path, local/exposure frame, phase/cycle, stack
stage and parameter clocks, plus revision/authority. Test an untouched sibling after split, copy, undo and reopen.

## Tools and per-stroke plugins

D15:116–121,181–203 gives host-evaluated handles, ordered chunks and a raw trail. The Canvas draft writes own
data/params/keys (D15:173–178); there is no standard editable vector ink result there. SDK:2751–2824 already stages host
ink via `tx.stroke`. SDK:1570–1616 adds pure stroke transforms and fixed-step dabs with stroke-local state. Dabs suit a
host compositor; a brush must map output to native editable outlines/centrelines or negotiate a raster stroke, with
explicit space, pressure/tilt/time availability, sample order, clipped/merged preview, and validation on acceptance.

Arithmetic examples below use **estimated** 120/240 samples/s, 60 Hz UI, a 2 s stroke and 0.25 ms fixed IPC per guest
call. These are exploration inputs, including a hypothetical one-way 32-byte packed sample. Work, serialization,
scheduling and GPU waits are additional; these are not measured limits.

| Design | 120/s arithmetic | 240/s arithmetic |
|---|---:|---:|
| Host-evaluated declaration | 240 samples, 0 guest calls | 480 samples, 0 guest calls |
| Guest per event | 8.33 ms period, 30 ms IPC/s | 4.17 ms period, 60 ms IPC/s |
| Ordered chunk per UI update | 2 samples/chunk, 15 ms IPC/s | 4 samples/chunk, 15 ms IPC/s |
| Pen-up processor | 1 call, 7,680 B input | 1 call, 15,360 B input |

Host evaluation can use admitted native smoothing or symmetry. One serial guest must average below the sample period to
avoid backlog: at 240/s, 5 ms per event queues 40 events/s. Per-update chunks can add 16.67 ms before a worker sees a
sample, so echo on the host. Pen-up cannot preview custom ink while the pen is down.

If each event resends all samples, at 480 events it sends 480 × 481 ÷ 2 = 115,440 sample records, or 3,694,080 B at 32 B
each. D15 bounds incoming deltas; an entire growing `set_data` reply can still reintroduce this cost. Specify
append/replace bounds and chunk-invariant output; distinguish release from identical pending move, and cancel on
target/revision/grant change. Conformance should batch identical pressure/tilt traces differently, reorder replies,
cancel after echoed ink, and undo/redo an accepted stroke including implicit key creation and merge. Publish exactly one
native transaction, or zero.

## Two packages walked

**Glow.** Compare the same stateless halo package digest, entry and pixel profile across hosts. Same package does not
imply same attachment. A layer attachment is a post-vector isolated artwork pass and must name mask/opacity order. A
drawing attachment needs a definition or exposure owner and an all-uses versus one-use policy. A composited-frame
attachment can reuse the same kernel after compositing, but affects all already composited artwork. It gives no
per-layer onion previews. First failure at this pin is **install/offer**: the old registry recognizes its own four kinds
and format, with no kit package admission. Under hypothetical shared installer, first meaningful portability failure is
**place/bind**: no AniCraft raster slot or writer for a durable native owner and resolved pre-placement input.

After that gap: install off, approve locally, bind layer or symbol use without altering a sibling, render current and
off-time ghost passes before the ghost tint and interleave, save exact pin and owner, reopen inertly and resolve current
authority. Raster export uses the same stage/profile at writer resolution without ghosts. Structural export refuses or
uses explicit accepted bake. On disable, keep authored placement and display off/unavailable; invalidate live caches and
stop final affected delivery absent an independently qualified fallback. Explicit authored bypass is its own undoable
edit. Test disable between cache hit and writer hand-off. Sources: plugins-anicraft/crates/plugins/src/manifest.rs:17;
plugins-anicraft/crates/engine/src/onion.rs:369; plugins-anicraft/crates/render/src/lib.rs:470; D19:253–282.

**Inbetweener.** The entry proposes editable keys from authored path endpoints, correspondence, span and hints. Same
install gap at this pin. With shared installation the first contract failure is **bind endpoint/read**, before
synthesis: absent authored drawing port, stable endpoint IDs and correspondence/space semantics. A session Job after
such a projection can produce a sealed candidate, adopt into native keys with one undo and close without requiring guest
code for playback/export. Stale endpoints or baked-key conflicts refuse adoption, and reopening retains native keys and
provenance. A live variant also needs a bounded geometry result and declared evaluation stage, including mask and
vector-writer meaning. No other pinned host is shown to take the unchanged animation-specific entry. EffectCraft's
layer/pin animation and VectorCraft's editable paths could share a pure correspondence kernel, or a future common
keyed-path port. Their native data shows no shared AniCraft exposure/weight or writer profile. FilmCraft/PhotoCraft
raster frame interpolation would need a different input and result contract. Sources:
plugins-anicraft/crates/doc/src/eval.rs:367,610,698; plugins-anicraft/crates/doc/src/lib.rs:1298;
plugins-effectcraft/crates/project/src/layer.rs:598; plugins-vectorcraft/crates/engine/src/tests.rs:4179.

## Combinations that break a naive port

Each standalone side is a native operation or individually expressible design operation. The pairs are design
counterexamples, not installed guest tests.

- **Hold × temporal filter.** Cache by key ID makes f=3 and f=5 share results although a parameter/previous picture
  differs. Compare fixed artwork with a moving mask and two different prefixes.
- **Onion × per-layer effect.** Filtering after interleave reads tinted ghosts/current backdrop or filters them twice.
  Native keys-only can hide a changed nested/guest image. Compare pre-tint ghost samples with isolated renders of those
  layers, with edited mask support.
- **Cycle × stateful simulation.** Child-local frame wraps while causal state should carry, or resets under a
  user-selected rule. Scrub, render linearly and export across wrap; verify replay with cycle, seed and exact
  predecessor keys.
- **Rig deformer × middle raster effect.** Downstream geometry/hit-testing cannot consume a glow plane as an editable
  outline; moving rasterization across skin/mask alters image. Declare typed stage boundaries, refuse raster→geometry
  unless an explicit trace/bake.
- **Palette substitution × cached effect.** Editing a swatch alone is not native recolour. For actual paint substitution
  or a future linked palette, unchanged paths/IDs leave stale cached pixels if palette/paint revision is omitted. Change
  effective paint, retain geometry, verify warm CPU/GPU and writer.
- **Different export cadence × exposure sheet.** Merely changing encoder fps retimes actions/audio; stepping simulation
  at output cadence changes its state. Arithmetic: at 24→30 fps floor, outputs j=0..5 address authored frames
  0,0,1,2,3,4 via floor(24j/30). Pin duration, boundary table, source steps and audio; check final sample/drain.
- **Held split × nested graphic.** Merely cloning elements into a new tail restarts the sibling Graphic. At split rebase
  unaffected phase, keep contiguous movie-clip behavior and preserve original key-start triggers. Compare before/after
  whole span.
- **Animated coalescing × stateful output.** Same display bytes today can conceal a different next state. Advance each
  schedule step and validate its receipt before combining durations. Check APNG and WebP separately.

Cadence warning: the pin sends source fps text to the movie encoder, APNG/WebP approximate a rational, GIF and sheet use
centiseconds, and audio has its own boundary rule. An export-rate selector is a future operation.
plugins-anicraft/crates/engine/src/cmds_file.rs:801,879,886,1039; plugins-anicraft/crates/engine/src/anim.rs:77,385,414;
plugins-anicraft/crates/doc/src/sound.rs:456.

## Freeze demands and ownership

- Keep exposure, cel/key editing, graph copy and symbol loop modes in AniCraft's document/occurrence adapter. Other
  hosts do not share the same graph or start/restart rules. Keep onion selection, tint, parent onion and Edit Multiple
  Frames in the stage; those are presentation and editing policies.
- Keep bone authoring, constraints, skin weights, warp tessellation, spring semantics and palette substitution in typed
  native animation/vector profiles and the evaluator. They are editorial/topology semantics. Keep authored stroke merge,
  paint order and auto-keying in native document transactions.
- Keep interactive player jumps, event scripts, tick/seed and audience state in the player and its export subset. A
  generic processor or authoring hook must not acquire that authority.
- Keep each writer's editable-format losses, encoding, packing and compatibility with its host writer. Share checked
  media leases, guarded sinks and receipts with exact coverage.

Demand before freeze:

1. **Typed sampling domains and stamps.** Express authored, occurrence/presentation, source and player identities
   independently, with exact discrete/continuous projections, phase/cycle and named no-data, blank and edge handling.
   Extend D22 dependency keys to address authored endpoint and discrete occurrence domains independent of clip ranges.
   Qualify prev-frame and prev-drawing independently. Useful for nested media, repeaters, paged/layout instances and
   cyclic simulations.
2. **Typed ports and durable slot scopes.** Where the host evaluates curves/geometry and rasterizes, record exact typed
   stages and bridges, mask/crop and colour semantics, reusable definitions versus uses, and adoption/fallback meaning.
   Keep an initially narrow raster profile. Apply D19 opaque retention and D21 receipts to every route. A layout match
   alone does not prove a legal stages/owner mapping.
3. **Bounded interaction and adoption.** Standardize a host-evaluated tool declaration, ordered incremental
   sample/result batches and a pen-up processor with explicit output type and one-shot native adoption. Set explicit
   queue/overflow/staleness rules, independent budgets for interactive vs offline work and invalidate replies at
   authority changes. Keep D22 computed records separately valid from adopted edits. Shared need in pen, mask, retouch,
   sculpt and parameter gestures.

## Ordered adapter patch outline

These are handwritten line estimates including targeted fixture code, with shared services assumed. Scope is desktop
layer glow, stroke processing and adopted inbetweens, with refusal gates for unqualified routes.

- **Ownership, 400–650.** crates/doc/src/lib.rs, crates/engine/src/cmds_timeline.rs, editing.rs, history.rs. Stable
  scene/exposure/use IDs, copy/undo high-water and occurrence path. Check: Move an exposure then split; only target
  changes, sibling's cycle and original ID survive undo/redo.
- **Carrier, 550–850.** crates/engine/src/format.rs, recovery.rs, cmds_template.rs, src/autosave.rs, src/web.rs.
  Versioned opaque records, closure and recovery hand-off. Check: Unsupported build preserves known carrier, prior
  reader refuses, false-old header and duplicate owner reject, aborted overwrite remains recoverable.
- **Gate and mount, 500–750.** crates/engine/src/lib.rs, access.rs, src/app.rs, plugins_ui.rs, remote.rs,
  crates/cli/src/lib.rs. Add registry/typed policy, separate old vs suite installation, no execution on discovery.
  Check: Denied typed/indirect command, install-off/reopen and same-name wrong digest.
- **Raster and time, 900–1,400.** crates/doc/src/eval.rs, crates/render/src/lib.rs, crates/gpu/src/lib.rs,
  crates/engine/src/{render_service,onion}.rs, src/{stage,gpu_stage,frame_picker,library}.rs. Typed pre-tint/texture
  path, extra consumers and accounting. Check: Glow under moving mask at a tile seam with pinned/current inputs and
  distinct ghosts; stale texture/thumbnail refused.
- **Draft/tool/Job, 700–1,100.** src/{stage,brushtool,ink}.rs, crates/engine/src/{cmds_brush,cmds_timeline,lib}.rs.
  Capture, typed candidate/record stage and atomic native adoption. Check: Rechunk inputs, fail second edit, cancel a
  pending stroke, edit endpoints before adoption; no partial history.
- **Writers, 600–950.** crates/engine/src/{cmds_file,anim,cmds_sound,publish,plugin_export}.rs,
  src/{publish_panel,platform}.rs. Guard encoder/sinks, structural refusal and route receipts. Check: Substitute one
  valid-size frame after render, fail sidecar or encoder drain, revoke mid-queue; no false publication.
- **Cross-route qualification, 700–1,200.** src/{test_movie,frame_picker,plugin_export_ui}.rs, crates/engine/src
  existing route tests. Hold/split, reopen and parity fixtures; add explicit refusal to unqualified adjacent routes.
  Check: Correct stage yet stale Test Movie/thumb/ZIP; native controls and known-bad plugin outputs distinguished.

Arithmetic sum 4,350–6,900 lines estimated, spanning native changes, adapter and fixtures. This scope exceeds the older
chapter's shared-helper adapter-only target; retally after the carrier, temporal domain and writer contracts exist. No
runtime, performance or fidelity claim is closed.
