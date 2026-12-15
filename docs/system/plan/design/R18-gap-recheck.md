# R18 · Independent recheck of the gap resolutions

> **Integrator note (Fable, 15 December 2026).** Task R18 (Opus 5.5 High, Archbox), written 07:27 UTC. Recheck of
> [D18](D18-gap-resolutions.md): 10 citation mismatches of 134; gaps G1 to G3 stay open with named experiments, G4 is
> blocked by policy. Checked on receipt: no private paths, line lengths, links. D18 revision 2 is queued. **Delivered,
> not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R18 · pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft
`f488dbacd4bb`; plugins-home design docs at `946c1c9` (contract in force) and, where D18 cites them, at `919f517`;
craft-libs objects read offline from the local mirror at the editors' pins (`33be3562` EC, `9ed0b22e` FC,
`a7dccb62` PC), with no object missing. Chapter under review: the D18 draft, 666 lines, sha256 `8942d18d2536…`.
Independent review, not a lead position; source reading and arithmetic only. Nothing was built, run or fetched.

Notation: `plugins-<app>/<path>:<line>`. Inside one app's list, a bare `path:line` is in that app.
`H@<rev>/<path>:<line>` is plugins-home; `CL@<rev>/<path>:<line>` is a craft-libs object.

## 0. Summary

- **G1** · D18: closed by design. **R18: open, named experiment.** 7 counterexamples survive D18's planner.
  Cause: host change; missing information (each reader's compositing model).
- **G2** · D18: open formats closed by design. **R18: open, named experiment.** The landing site is wrong for FC,
  and old readers drop or reject the pin. Cause: host change; external dependency for vendor formats.
- **G3** · D18: first twenty closed by design. **R18: open, named experiment.** FC's "no transaction" premise is
  wrong; 3 cells are absent and the slice misses ops its own experiment needs. Cause: SDK operation; host change.
- **G4** · D18: blocked by policy. **R18: blocked, policy.** Not re-attacked (R4's scope); citations hold but one.

Counts: 134 citations checked, **10 mismatches** (§1). Registration points: 31, of which **0 open** registries able
to carry identity, **10 `fn`-pointer seams**, **21 closed** (§3). Operation cells: all 60 located or marked;
**3 absent** (FC duplicate at clip scope, FC typed property read, FC expression), FC row 1 weak (§4).

Two facts D18 missed change the record:
- FilmCraft already has a codec-level hook: `register_video_decoder`, a factory list keyed by sample entry that
  every container consults (`plugins-filmcraft/crates/codecs/src/lib.rs:93-145`).
- FilmCraft already has a transaction: `Session::edit_group`, one undo step with rollback on error or panic
  (`plugins-filmcraft/crates/engine/src/lib.rs:1372-1403`).

D18 cites D04 r1 (`919f517`). The contract in force is r2 (`946c1c9`): the layered row moved to
`H@946c1c9/docs/system/plan/design/D04-contract.md:82` and already says one-input arity does not establish layered
delivery. D06 already asks for a format-specific recomposite
(`H@946c1c9/docs/system/plan/design/D06-effectcraft.md:204-208`).

## 1. Citation check

134 citations sampled across G1–G4 and §5: 33 in G1, 41 in G2, 28 in G3 prose plus the 20 EC table cells, 11 in
G4, 13 in limits (FC and PC table cells are re-located in §4, not counted here). Each was read at the commit D18
names: `919f517` for plugins-home, the app pins for code.

**Mismatches (10).**
1. EC `crates/render/src/layers.rs:544`, cited for Preserve Transparency against the backdrop. :544 is the matte
   test inside `footprint`. Preserve Transparency is `plugins-effectcraft/crates/render/src/layers.rs:729-735`.
2. FC `codecs/lib.rs:150-155`, "an unknown MP4 sample entry is reported as undecodable". :150-155 only builds the
   message label. The rejection is `plugins-filmcraft/crates/codecs/src/lib.rs:144`, after registered factories
   are asked at :131-143 (§3).
3. H `kinds.md:1078-1079`, sidecars need their own `files` grant. Those lines are "Extensions" and "State"; the rule
   is `H@919f517/docs/system/kinds.md:1082`.
4. H `kinds.md:1150-1152`, revocation invalidates outstanding buffers. The text is
   `H@919f517/docs/system/kinds.md:1148-1149`.
5. H `00-spine.md:37`, never substitute another decoder. :37 is principle 6, "Small core"; "Nothing silent" is
   `H@919f517/docs/system/00-spine.md:35`.
6. H `document-api.md:2489-2491` for 706, 289 and 708 ids. EC's 706 is :2488; :2491 is VectorCraft's 1,120.
7. H `plan/design/README.md:10`, "No guest networking, including local services". The sentence is on :9.
8. H `plan/design/BRIEF.md:71-81`, the increments. BRIEF has 54 lines; the increments are :44-52.
9. EC table row 3, `keys.select` prop.rs:979. :979 is handler body; the registration is
   `plugins-effectcraft/crates/engine/src/cmd/prop.rs:1634`.
10. "Both apps link `craft-media-source`" (EC `Cargo.toml:104`, FC `Cargo.toml:93`) as the shared decode seam. The
    lines are right, the inference is not: FC uses that crate in one file, for cancellation only
    (`plugins-filmcraft/crates/media/src/cancel.rs:23`); FC's opener types are its own (`crates/media/src/lib.rs:347`,
    `crates/media/src/reader.rs:324`); and the two pins differ (`33be3562`, `9ed0b22e`).

Imprecise, not counted: `pipeline.rs:460-471` is the collapsed-precomp branch, not general backdrop blending.

**Verified (124).**
- G1 code (31). EC `cmd/frame_export.rs` 50-84, 57, 66, 71, 72-76, 91-97, 137, 196-199, 115-141, 165-209,
  144-162, 239, 248, 52 and 80; `fx_host.rs:70-86`; `eval.rs:172-174`; `comp.rs:237-239`; `plugin.rs:665-667`;
  `layers.rs:741-742`, `:607`; `accel.rs:309-316`; `pipeline.rs:761-773`, `:1621-1636`. PC
  `doc/src/lib.rs:702-709`, `smart_cmds/rendering.rs:242`, `io/src/psd_export.rs:846-851`. FC `track.rs:268-280`,
  `transitions.rs:55`, `render/src/lib.rs:240-243`, `:247`, `:598`, `engine/src/commands.rs:2051-2089`.
- G1 plugins-home (9). D03-merge 17, 23, 57, 72; D13a 24-40; D01 65; limits 310; D04 r1 50 (right at r1,
  superseded at r2).
- G2 (37). FC `media/src/lib.rs` 275, 347, 351-378, 382-386, 389-412; `reader.rs:315-345`; `codecs/src/lib.rs`
  163-175, 187; `export/src/registry.rs` 19-29, 35-69, 37, 58-68, 93-99; `format.rs:9`. EC
  `media/src/stream.rs:171-184`, `Cargo.toml:116-117`, `project/src/render_queue.rs:517-531`. PC `io/src/lib.rs`
  1086-1102, 1106-1120, 1395-1437; `Cargo.toml:29`. H kinds 1062, 1089, 1127, 1131, 1156, 1162; decisions 29, 91,
  99, 118; spine 122, 346; D13a 138-141; document-api 2470.
- G3 (47). EC `cmd.rs:105-120`; `batch.rs` 14, 70, 82, 86, 102-108, 123; `scripts.rs:34-35`; `socket.rs:1-6`;
  `frame_export.rs` 212, 223. FC `commands.rs:25-37`; `lib.rs` 1098, 1352-1357. PC `registry.rs:16-28`;
  `action_history.rs` 57, 207; `session/execute.rs:98-121`; `session/history.rs:134`. H spine 185-186, 201,
  208-212; document-api 2301, 2423, 2481, 2497-2513; limits 58, 161; RULES 8. EC table: 19 of 20 cells.
- G4 (10). RULES 46; spine 344-346, 347, 355-356; decisions 86, 246; limits 239-241; sdk 4749; kinds 1926.
- Limits (10). limits 55, 94-95, 101, 104, 199, 200, 379, 382, 397; D04 r1 23 and 71; D01 44.

## 2. G1 · Layered delivery of a result that depends on two layers

### 2.1 The base trace (holds)

All EC paths. A layer parameter reaches the peer through `FxHost::layer` → `EvalCtx::layer` → `Comp::layer`, a
scan of all layers with no solo, visibility or guide filter (`crates/render/src/fx_host.rs:70-86`,
`crates/render/src/eval.rs:172-174`, `crates/project/src/comp.rs:237-239`). The plugin route and native effects
share it (`crates/effects/src/plugin.rs:665-667` → `crates/effects/src/lib.rs:661-669`). The GPU walk makes the same
host call (`crates/gpu/src/fx_transition.rs:97-102`, `crates/gpu/src/fx_key.rs:82-83`) and resolves mattes with
`ctx.comp.layer` (`crates/render/src/accel.rs:447-449`). Mattes check only the in/out range
(`crates/render/src/layers.rs:742-748`). Both walks draw from one list (`crates/render/src/accel.rs:309-316`, called
at `crates/render/src/pipeline.rs:763`).

So for two 2D layers in Normal mode, with no backdrop coupling and a compositor whose blending space matches the
target reader's, `A′ over B` recomposes exactly. Outside that envelope it does not.

### 2.2 Break attempts (23)

All paths are in plugins-effectcraft unless named.
1. **Track matte on the reading layer A: holds.** The matte lookup ignores solo (`crates/render/src/layers.rs:742`),
   so A′ carries the matte in both renders.
2. **Read layer B hidden (video off): holds.** B is not drawn (`crates/render/src/accel.rs:314`) nor delivered
   (`crates/engine/src/cmd/frame_export.rs:57`), and is still read.
3. **B soloed and hidden, A visible: breaks (native).** `Comp::any_solo` counts a hidden soloed layer
   (`crates/project/src/comp.rs:507-508`), so the full render draws nothing. `isolate` counts only video-on solos
   (`frame_export.rs:53`), so A is delivered over an empty composite.
4. **B shy or a guide layer: holds.** Shy is not filtered at render; guides are excluded on both sides
   (`frame_export.rs:57`, `crates/render/src/opts.rs:50`).
5. **Adjustment layer between B and A: holds under the planner** (B and the adjustment merge); breaks natively,
   since `isolate` drops it (`frame_export.rs:57`).
6. **Non-Normal mode on A, PSD: certificate gap.** EC blends with its own `blend_from`, seeding Dissolve per layer
   id (`crates/raster/src/lib.rs:346`; `crates/render/src/layers.rs:736`). A host-code recomposite agrees with EC,
   not with the PSD reader.
7. **Normal, A′ semi-transparent, default project, EXR: breaks.** The default is unmanaged with gamma-space blending
   (`crates/project/src/settings.rs:258-260`; `crates/render/src/color.rs:47-58`). EXR stores `lin(straight)·α` per
   layer (`frame_export.rs:173-183`), and linear `A′ over B` differs from `lin(gamma-space over)` wherever 0<α<1.
   This is D18's own case (a).
8. **Blend Colors Using 1.0 Gamma on, PSD: breaks.** The comp blends in linear light
   (`crates/render/src/color.rs:101-108`); PSD readers composite encoded 8-bit straight pixels (`frame_export.rs:129`).
9. **Opacity keyed on A and read by an expression on A's effect: breaks** (native, and D18's single-member path,
   which "keeps today's path"). `isolate` sets A's opacity to 100 and drops keys and expression in the clone
   (`frame_export.rs:72-76`); any expression reading `transform.opacity` re-evaluates differently.
10. **Opacity keyed on A or B, no expression: holds.** The value at t is stored (8-bit, `frame_export.rs:137`).
11. **Preserve Transparency: holds under the planner** (merge); breaks natively (`crates/render/src/layers.rs:729-735`).
12. **Unlit 3D run, no shadows or intersections, stack order ≠ depth order: breaks.** Runs are depth-sorted per pixel
    (`crates/render/src/pipeline.rs:762-773`; `crates/render/src/three_d/compose.rs:671-680`). D18's `Scene` coupling
    covers only lights, shadows and intersections, so separate units recompose in stack order.
13. **3D layers with camera and lights: holds** for the parts above. The camera and lights ignore solo
    (`crates/project/src/comp.rs:264-265`; `crates/render/src/three_d/light.rs:119-131`).
14. **Motion blur: holds.** It is per layer (`crates/render/src/layers.rs:427-436`) and on in both renders
    (`crates/render/src/opts.rs:49`).
15. **Collapsed 2D precomp, Normal, no matte, holding a Multiply or adjustment layer: breaks.** Its layers blend
    straight into the outer canvas (`crates/render/src/pipeline.rs:461-465`); isolated, they blend over transparent.
    D18's `Backdrop` names "collapsed precomp with matte or mode", the one case EC already isolates (`:467-471`).
16. **Nested, non-collapsed comp: holds.** It renders as a layer source.
17. **Time remap on B: holds.** The peer is read at B's mapped time in both renders
    (`crates/effects/src/plugin.rs:674`).
18. **Effect reading the layer below after its effects: holds** for a named layer (`crates/render/src/fx_host.rs:85`).
    Only adjustment layers read the composited backdrop (`crates/render/src/layers.rs:616`), which `Backdrop` covers.
19. **CPU walk against GPU walk: holds.** Shared drawn list and host call (2.1); differences sit inside
    `compute.agreement`.
20. **8 and 16 bpc: holds within 1/255.** The comp is quantised after every layer (`crates/render/src/pipeline.rs:783`);
    PSD is always written at 8 bits (`crates/psd/src/write.rs:121`).
21. **32 bpc with a super-white B under a semi-transparent A, PSD: breaks.** PSD samples are clamped to [0, 1]
    (`crates/psd/src/write.rs:141-143`), and clip(A over B) ≠ clip(A) over clip(B).
22. **32 bpc with negative (out-of-gamut) values, EXR: breaks.** Layer planes clamp colour at 0 (`frame_export.rs:178`).
23. **Premultiplied against straight alpha: holds.** `straight()` is exact for α>0 (`frame_export.rs:86-88`), and EXR
    re-premultiplies (`:180`).

Counterexamples that survive D18's planner: **7, 8, 9, 12, 15, 21, 22**, plus 6 as a certificate gap. Case 3 is a
native defect that the planner fixes only if it walks the drawn list rather than copying `isolate`'s filter.

### 2.3 The four native defects D18 reports

- **Adjustment layers dropped: confirmed** (`frame_export.rs:57`). Worse than stated: the layers beneath are
  delivered without the adjustment, so the PSD rebuild disagrees with the stored composite (`:140`).
- **Blend and opacity forced: correct for PSD by design.** The isolated render is forced (`:71-76`) and the true
  values travel as PSD fields (`:136-137`). It is a defect only for EXR and through expressions (attempt 9).
- **PSD falls back to Normal: confirmed** (`:91-97`), including the stencil modes (`crates/render/src/layers.rs:537`).
- **Layered EXR drops opacity and blend: confirmed** (`:197-199`). The true composite is still written (`:195`).

Further native defects: the hidden-solo mismatch (attempt 3), 8-bit PSD for 16 and 32 bpc comps (`:120`;
`crates/psd/src/write.rs:121`), and the EXR negative clamp (`:178`).

### 2.4 What a recomposition certificate must check, and the cheapest wrong one

It must:
1. Recompose from the **written bytes**, decoded under a model of the target reader, not from in-memory buffers.
2. Use the reader's compositing model: blending space (encoded for PSD, linear for EXR), bit depth and clamping,
   the reader's own mode formulas, 8-bit opacity and layer order.
3. Compare against a full render made independently from the same snapshot, not one assembled from units.
4. Bind digests of each unit and of the written composite, plus the project settings that fix blending space.
5. Treat blending-space mismatch, range clamping and depth order as couplings (merge or refuse), not as tolerance.

Cheapest wrong implementation that passes D18's (a)–(f) and its negative control: recompose the pre-encode `f32`
unit buffers with EC's own `blend_from`, in EC's blending space, and compare against the independent full render.
EC agrees with itself, so it passes attempts 6, 7 and 21, while an EXR or PSD reader shows another picture.
Cases to add: (g) default unmanaged project, EXR, semi-transparent A′; (h) linear blending, PSD; (i) collapsed
Normal precomp holding a Multiply layer; (j) unlit 3D pair with depth order against stack order; (k) 32 bpc
super-white under a 50% A, PSD; (l) an opacity expression on A's effect.

### 2.5 G1 verdict

**Open, named experiment:** the A1-O1 sentinel plus (g)–(l), certified from decoded file bytes. Cause classes: host
change (couplings, certificate) and missing information (each reader's model). Not blocked.

## 3. G2 · Decode and encode registration points

Classes: **closed** (enum, match or if-chain); **fn** (a list of `fn` pointers, appendable only by Rust linked into
the app, at startup or in tests; FC fills its lists from `plugins-filmcraft/crates/platform/src/lib.rs:90-138`);
**open** (can hold an entry with identity, digest or pending state). No plugin can add to any row.

EffectCraft (`plugins-effectcraft/`):
1. Import gate: `STILL_EXTENSIONS` and siblings, `is_importable` · `crates/media/src/lib.rs:104`, `:135-141` · closed.
2. Containers: `craft_source::open_reader` sniff chain · `crates/media/src/craft_source.rs:193-217` · closed.
3. Video codecs: `supports_video_codec` · `crates/media/src/craft_source.rs:166-171` · closed.
4. Fallback: FC `reader_openers()` and `openers()` at FC pin `e7345f6e` · `crates/media/src/stream.rs:182` · fn
   (EC registers nothing).
5. Stills: `still_format` via `image::guess_format` · `crates/media/src/lib.rs:222-231` · closed.
6. EXR stills: `decode_still` planes route · `crates/media/src/pool.rs:1793-1815` · closed.
7. Encode: `OutputFormat` and its match · `crates/project/src/render_queue.rs:517`; `crates/export/src/encode.rs:378`
   · closed.
8. Interchange and project import: `file.import` `importAs` router · `crates/engine/src/cmd/file.rs:454-472` · closed.

FilmCraft (`plugins-filmcraft/`):
9. Import, consolidate, relink gate: extension lists, `is_importable` · `crates/media/src/lib.rs:335-344` · closed.
10. Byte openers: `Opener`, `open_bytes(extra)` · `crates/media/src/lib.rs:347-378` · fn slice, then closed chain.
11. Per-pool openers: `MediaPool::register_opener` · `crates/engine/src/media_pool.rs:410-412` · fn (per pool).
12. Reader openers: `reader_registry`, `register_reader_opener` · `crates/codecs/src/lib.rs:163-191` · fn (global).
13. Containers: `openers()` · `crates/codecs/src/lib.rs:158-160` · closed.
14. **Video codecs:** `VideoDecoderFactory`, `register_video_decoder`, `make_video_decoder` ·
    `crates/codecs/src/video.rs:184`; `crates/codecs/src/lib.rs:93-145` · fn (global, keyed by sample entry).
15. Audio codecs: per-container `audio_decoder` match · `crates/codecs/src/mkv.rs:683-700` · closed.
16. Stills: `still::sniff` · `crates/media/src/still.rs:30-42` · closed.
17. Video encoders: `video_factories`, `register_encoder` · `crates/export/src/registry.rs:97-114` · fn (global).
18. Audio encoders: `audio_factories`, `register_audio_encoder` · `crates/export/src/registry.rs:102-105`, `:245-247`
    · fn (global).
19. Encode targets: `Format`, with format, HDR and CQP probes · `crates/export/src/format.rs:9`;
    `crates/export/src/registry.rs:259`, `:295`, `:315` · closed enum (probes are fn but cannot add a target).
20. Still export: `StillFormat` · `crates/export/src/still.rs:6-20` · closed.
21. Interchange: `interchange::Format` · `crates/interchange/src/lib.rs:96-112` · closed.
22. Caption files: `captions::detect` extension gate · `crates/engine/src/captions.rs:290-296` · closed.
23. Caption streams: `CaptionFormat` · `crates/project/src/caption.rs:18-28` · closed.

PhotoCraft (`plugins-photocraft/`) and craft-libs:
24. Import: `Route` · `crates/io/src/lib.rs:1088-1102` · closed.
25. Detection: craft-file-formats `Format`, `detect` · `CL@a7dccb62/crates/file-formats/src/lib.rs:10`, `:425` · closed.
26. Flat decode: craft-image-codecs `Format`, `decode_with` · `CL@a7dccb62/crates/image-codecs/src/format.rs:7`;
    `CL@a7dccb62/crates/image-codecs/src/lib.rs:141-144` · closed.
27. Export: extension if-chain · `crates/io/src/lib.rs:1395-1437` · closed.
28. Sources at EC's pin: `Opener`, `ReaderOpener` · `CL@33be3562/crates/media-source/src/lib.rs:226`, `:230` · fn slice.
29. Sources at FC's pin: the same · `CL@9ed0b22e/crates/media-source/src/lib.rs:248`, `:252` · fn slice.
30. `open_reader_within` · `CL@9ed0b22e/crates/media-source/src/lib.rs:309` · caller-supplied, no static registry.
31. FC browse and thumbnails: `open_reader_within(max_whole)` · `plugins-filmcraft/crates/media/src/reader.rs:336-345`
    · consumes rows 10-12 (closed in itself).

Count: **0 open; 10 fn (rows 4, 10, 11, 12, 14, 17, 18, 28, 29, 30); 21 closed** (rows 19 and 31 counted closed).

**"FilmCraft rejects unknown sample entries": corrected.** The MP4 parser keeps an unknown entry as
`CodecConfig::Unknown` (`plugins-filmcraft/crates/codecs/src/mp4.rs:773-795`). The decoder is made lazily at the
first frame (`mp4.rs:574-578`) by `make_video_decoder`, which asks registered factories first (`lib.rs:131-143`) and
rejects only when none claims (`:144`). The container is not hijacked: a linked factory can claim any fourcc today.
FC lacks a factory that can carry identity, since it is a bare `fn` (`video.rs:184`). EC refuses earlier: its craft
path declines unknown codecs (row 3) and falls to the pinned FC path, whose factory list EC never fills. PC has no
codec seam.

**`SourceOpener`, `SampleDecoder`, `DecoderPin`: landing and behaviour.**
- **Landing.** `craft-media-source` is not FC's decode path (mismatch 10). `SampleDecoder` lands on FC row 14, made
  `Arc<dyn>` with a key; EC must also lift row 3 and bump both its craft-libs pin and its separate FC pin
  (`plugins-effectcraft/Cargo.toml:104`, `:116-117`). `SourceOpener` lands on rows 11 and 12.
- **Import and relink.** Extension lists gate import in EC (row 1) and import, consolidate and relink in FC (row 9;
  `plugins-filmcraft/crates/engine/src/relink.rs:714`, `plugins-filmcraft/crates/engine/src/project_tools.rs:1187`).
  A plugin format with a new extension can be neither imported nor relinked until they consult the registry.
- **Old reader.** `MediaClip` and `Footage` keep no unknown fields (`plugins-filmcraft/crates/project/src/item.rs:65`;
  `plugins-effectcraft/crates/project/src/footage.rs:201`), so a shipped build drops `DecoderPin` on re-save. The new
  variants `OutputFormat::Entry` and `Format::Entry` have no `#[serde(other)]` to land on
  (`plugins-effectcraft/crates/project/src/render_queue.rs:516-517`;
  `plugins-filmcraft/crates/export/src/format.rs:8-9`),
  so a shipped build fails to load them. "Unknown fields kept" is false today; it needs preserved extras or a version
  gate.
- **Plugin absent.** FC's `OfflineSource` is a red slate with no text
  (`plugins-filmcraft/crates/media/src/lib.rs:389-412`),
  shown for items made offline on purpose (`plugins-filmcraft/crates/project/src/item.rs:73-76`). A missing decoder
  today surfaces as a per-frame decode error. A "decoder unavailable" state is a host change.
- **Proxies.** FC reads an attached proxy whenever the item is not flagged offline
  (`plugins-filmcraft/crates/engine/src/media_pool.rs:317-320`). With the plugin absent, preview plays from the proxy
  while an export from the original fails (inference: export reads originals). The pin must also gate proxy use.
- **Thumbnails.** EC serves composition and raw-footage thumbnails from one job
  (`plugins-effectcraft/crates/engine/src/session/render.rs:87`); FC browse uses row 31. A thumbnail decoded from a
  proxy or poster proves nothing about full decode (`H@919f517/docs/system/kinds.md:1149`).
- **Export.** FC encoders take display-referred RGBA8 or encoded floats and emit MP4 sample entries
  (`plugins-filmcraft/crates/export/src/registry.rs:19-37`). D18 is right that other containers need an `io.exporter`.

**G2 verdict: open, named experiment.** Keep D18's hijack test with four changes: the FC half already passes for a
factory linked in-process, so test a keyed entry that cannot be linked; reopen in the previous build (pin dropped or
load refused); import and relink a file with a new extension; export with the proxy present and the plugin absent.
Cause classes: host change (rows 1, 3, 9, 11, 12, 14 and serde), external dependency (vendor SDKs, as D18 says).

## 4. G3 · The twenty operations

### 4.1 Premises

- **No effect class: confirmed.** `CommandSpec` holds id, label, menu, shortcut, params text, enabled, run and
  journal (`plugins-effectcraft/crates/engine/src/cmd.rs:105-120`;
  `plugins-filmcraft/crates/engine/src/commands.rs:25-38`,
  plus a target-keys field; `plugins-photocraft/crates/engine-core/src/registry.rs:16-28`).
- **"FilmCraft has no transaction": wrong.** `Session::edit_group` folds any number of edits into one undo step and
  rolls back on error or panic (`plugins-filmcraft/crates/engine/src/lib.rs:1372-1403`); `one_undo_step_or_none`
  does the same for long runs (`:1427-1439`). FC lacks only a command that exposes it to a caller. D18's 350-line FC
  estimate and its first failing step rest on `edit_merged` alone.
- **EC `engine.batch` blocks a short list: confirmed.** 7 ids (`plugins-effectcraft/crates/engine/src/cmd/batch.rs:14`;
  `plugins-effectcraft/crates/engine/src/cmd/scripts.rs:34-35`), checked at `batch.rs:82`; anything else runs
  (`:86`). But every step passes `Session::execute`, which runs the installed `command_gate`
  (`plugins-effectcraft/crates/engine/src/session/dispatch.rs:10-14`), already used to scope agents
  (`plugins-effectcraft/crates/ui-egui/src/app/input.rs:97`, `plugins-effectcraft/crates/ui-egui/src/app/frame.rs:100`).
  D13b already lands `document.edit` there (`H@946c1c9/docs/system/plan/design/D13b-runtime-permissions.md:286-288`).
  The allowlist seam exists; the classification does not.

### 4.2 Definition sites

Format: `id` file:line. EC under `plugins-effectcraft/crates/engine/src/cmd/`; FC under
`plugins-filmcraft/crates/engine/src/`; PC under `plugins-photocraft/crates/engine-core/src/cmd/`, where `lm` is
`table/model/layer_menu.rs` and `tc` is `table/core/`. PC cells are handlers, not `command_ids.txt` lines (all 20 of
D18's id-file lines match).

1. Read document · EC `comp.info` query.rs:222 · FC `project.items` project_panel.rs:1081 (weak: no sequence
   content); better `sequence.inspect` commands.rs:4481 · PC `document.inspect` tc/queries.rs:17
2. Set selection · EC `layer.select` layer.rs:96 · FC `timeline.select` commands.rs:3511 · PC `layer.select` lm:206
3. Select region · EC `keys.select` prop.rs:1634 · FC `edit.selectAll` commands.rs:2418 · PC `select.rect`
   tc/select_menu.rs:43
4. Create · EC `layer.create` create.rs:288 · FC `timeline.place` commands.rs:3481 · PC `layer.new.layer` lm:26
5. Delete · EC `edit.clear` edit.rs:1031 · FC `timeline.delete` commands.rs:3497 · PC `layer.delete` lm:197
6. Duplicate · EC `edit.duplicate` edit.rs:1033 · FC `edit.duplicate` commands.rs:2434 duplicates project items only;
   **clip duplicate absent** as one op (copy commands.rs:2273 plus paste) · PC `layer.duplicate` lm:73
7. Rename · EC `layer.rename` layer.rs:126 · FC `clip.rename` commands.rs:2530 · PC `layer.setProps` lm:215
8. Reorder · EC `layer.arrange` layer.rs:186 · FC `timeline.move` commands.rs:3551 · PC `layer.arrange.bringForward`
   lm:229
9. Timing or size · EC `layer.timeStretch` layer_time.rs:247 · FC `timeline.trim` commands.rs:3560 · PC
   `image.canvasSize` image_cmds.rs:1732
10. Split or mask · EC `edit.splitLayer` edit.rs:1041 · FC `timeline.razor` commands.rs:3766 · PC
    `layer.layerMask.revealSelection` lm:296
11. Group or nest · EC `layer.precompose` layer.rs:188 · FC `clip.nest` commands.rs:2780 · PC `layer.groupLayers` lm:59
12. Parent or link · EC `layer.setParent` layer.rs:145 · FC `clip.link` commands.rs:2644 · PC
    `layer.createClippingMask` lm:254
13. Read property · EC `prop.get` prop.rs:1582 · FC **absent** as a typed read; nearest `sequence.inspect`
    commands.rs:4481 returns `Debug` text and a key count (:5748) · PC `document.inspect` tc/queries.rs:17
    (fields at `plugins-photocraft/crates/engine-core/src/inspect.rs:51-55`)
14. Set property · EC `prop.set` prop.rs:1584 · FC `effects.setParam` commands.rs:3956 · PC `layer.setAdjustment` lm:402
15. Key or text · EC `keys.set` anim.rs:595 · FC `effects.setKeyframe` commands.rs:4272 · PC `type.edit`
    type_cmds.rs:1253
16. Move keys or adjust · EC `keys.move` prop.rs:1642 · FC `effects.moveKeyframes` commands.rs:4254 · PC
    `layer.newAdjustmentLayer.curves`, id generated at table/image/adjustments.rs:92 (kind at :17)
17. Expression or contents · EC `prop.setExpression` prop.rs:1605 · FC **absent** · PC
    `layer.smartObjects.replaceContents` smart_cmds.rs:317
18. Apply effect · EC `effect.apply` effect.rs:1305 · FC `effects.apply` commands.rs:3855 · PC `plugin.run`
    plugin_cmds.rs:310
19. Import or place · EC `file.import` file.rs:915 · FC `file.import` commands.rs:2023 · PC `file.placeEmbedded`
    file_cmds.rs:361
20. Queue output · EC `renderQueue.add` render_queue.rs:1237 · FC `file.exportMedia` commands.rs:2232 · PC
    `file.automate.batch` file_cmds.rs:410
- Selection query · EC `project.summary` query.rs:220 (`selectedLayers` at :65) · FC `sequence.inspect`
  (`selection` at commands.rs:5769) · PC `document.inspect` (inspect.rs:52-55)

Searches behind the absent cells, run in `plugins-filmcraft/crates/engine/src`:
- duplicate: `grep -rnoE '"[a-zA-Z]+\.[a-zA-Z]*([Dd]uplicate|[Cc]opy|[Pp]aste)[a-zA-Z]*"'`, which finds only project
  item and caption duplicates;
- typed read: `grep -rnE '"(effects|clip)\.(get|read|params|getParam|inspect)[A-Za-z]*"'`, which finds none;
- expression: `grep -rniE expression commands.rs` (0 lines) and `grep -rnoiE '"[a-zA-Z]+\.[a-zA-Z]*expression'`
  (none).

Further sites D18 lists, all confirmed: EC anim.rs:607, effect.rs:1341, comp.rs:315, render_queue.rs:1265, :1274,
:1304; FC commands.rs:3753, :2901, :3268; PC `file.export.layersToFiles` file_cmds.rs:466.

### 4.3 Three products from the frozen sample

Source: `H@946c1c9/docs/system/plan/design/cases.tsv`. The first op the table lacks is in bold.
- **AE060 Rift** (EC): read selection (`project.summary`) → read each layer's start (`comp.info`) → **shift a
  layer's start time**: not in the table, and no per-layer setter was found by
  `grep -rnoE '"layer\.(setStartTime|shift[A-Za-z]*|slide[A-Za-z]*|offset[A-Za-z]*)"' crates/engine/src/cmd`; the
  nearest is the fixed native stagger `layer.sequence` (`plugins-effectcraft/crates/engine/src/cmd/file_more.rs:277`)
  → `keys.move` → move layer markers (only `layer.addMarker`,
  `plugins-effectcraft/crates/engine/src/cmd/layer_menu.rs:1193`).
  D18's own author example calls `ops::layer::shift_time`, which is outside its twenty.
- **PR010 Timeline to Clip Marker Converter** (FC): **read the sequence markers**: row 1 cites `project.items`, which
  has none; `sequence.inspect` has them (`plugins-filmcraft/crates/engine/src/commands.rs:5766`) → find the clip
  on the chosen track → `markers.add` (commands.rs:3268) → delete the sequence marker (`markers.delete`
  commands.rs:3376, also not in the table).
- **PC101 Batch-Replace Smart Objects** (PC): pick images (brokered) → `replaceContents` (row 17; it takes a path, so
  brokered only) → **export a flat copy per variant**: row 20 is `file.automate.batch`, not an export → revert →
  repeat.

**G3 verdict: open, named experiment.** The slice does not cover its own experiment: the stagger needs a start-time
op, and PR010 needs a marker read and delete. Re-run D18's three-tool experiment with those ops added, FC's
`edit_group` behind a gated command, and the zero-unclassified registry diff. Cause classes: SDK operation (table)
and host change (FC command, classification).

## 5. Limits findings

- **L3 arithmetic confirmed.** 3840·2160·4·4 = 132,710,400 B = 126.5625 MiB; RGBA16F is 63.28125 MiB, leaving
  0.71875 MiB; 8K RGBA16F is 253.125 MiB; 30,000·20,000·8 B = 4.4703 GiB. `span.bytes` defaults to 64 MiB
  (`H@946c1c9/docs/system/limits.md:104`).
- **L3 is not enough on its own.** Preview and offline Processors get `call.memory` 128 MiB (`limits.md:55-56`). An
  undeclared UHD 32F blur needs an input and an output span, 253.1 MiB, plus its halo. D18's experiment ("an
  undeclared UHD 32F blur is admitted") fails on `call.memory` unless that default moves too.
- **Three overruns pause the entry: confirmed** (`limits.md:94-95`); faults are counted separately (`:397`).
- **Degraded against "never a silent lower quality".** No conflict if the state is visible and the editor asks for
  it: D04 r2 fixes scale and quality in the ticket at Capture (`H@946c1c9/docs/system/plan/design/D04-contract.md:25`)
  and forbids a silent lower quality at Admit (`:28`). A kit that lowered scale inside a request would conflict.
  D04 r2's placement states are a closed list without "degraded" (`:53`), and its marked stale preview already
  covers "last good frame" (`:49`). So L2 is a D04 amendment for the preview route only, never for export.

## 6. Objections GR1-O1 to GR1-O5

- **O1: half sustained.** First half sustained (`frame_export.rs:57`, `:197-199`) but already absorbed: D04 r2
  rewrote the row (`D04-contract.md:82`). Second half **not sustained**: two-input results are not exact under
  Normal-over in general. Deciding observation: §2.2 attempts 7, 12, 15 and 21.
- **O2: sustained on substance, corrected on facts.** No host can take a guest decoder with identity, so the L2
  listing (`H@919f517/docs/system/kinds.md:1131`) is unbacked. But FC has a codec-level hook and asks it before
  rejecting. Deciding observation: `plugins-filmcraft/crates/codecs/src/lib.rs:93-145` against
  `plugins-effectcraft/crates/media/src/craft_source.rs:166-171`.
- **O3: sustained.** Batch is a 7-id denylist, and script sockets exist behind one preference
  (`plugins-effectcraft/crates/script/src/socket.rs:1-6`). The withdrawal condition is reachable through the existing
  `command_gate` (`plugins-effectcraft/crates/engine/src/session/dispatch.rs:10-14`).
- **O4: sustained.** One Paused outcome serves both slowness and faults (`limits.md:94-95`, `:397`).
- **O5: sustained**, with the citation moved to `H@919f517/docs/system/kinds.md:1082`: a raw clip and its sidecar
  need two `files` grants.

## 7. Gap verdicts

- **G1: open, named experiment.** Sentinel (a)–(f) plus (g)–(l), with the certificate taken from decoded bytes under
  each reader's model. Host change and missing information. D18's expected pass for (a) is wrong at default settings.
- **G2: open, named experiment.** The hijack test with a keyed entry, a previous-build reopen, a new-extension import
  and relink, and an export with the proxy present and the plugin absent. Host change; vendor formats stay blocked on
  an external dependency.
- **G3: open, named experiment.** The extended table and a gated FC `edit_group` command. SDK operation and host
  change.
- **G4: blocked, policy.** Not attacked here (R4's scope). Its citations hold, except README :10 (→ :9).

Not checked: licences and pack sizes (other tasks); FC source at EC's FC pin `e7345f6e`; leaks through G4-H.
