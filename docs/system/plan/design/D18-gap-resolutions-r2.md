# D18 · Gap resolutions (revision 2)

> **Integrator note (Fable, 15 December 2026).** Task D18-r2, returned by 08:16 UTC. Revision 2 of
> [D18](D18-gap-resolutions.md): three gaps stay open, the network gap stays blocked by policy. Reviewed in
> [R18b](R18b-gap-r2-recheck.md): its crosswalk counts are blocked (a recount gives G1 0, G2 30, G3 49, G4 36), and
> 372 of 487 unresolved rows belong to none of the four gaps. **Delivered, not accepted.** Findings are tracked in the
> [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D18-r2 · pins: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft
`f488dbacd4bb`. Sol Medium draft, revision 2, not reviewed; source reading and arithmetic only. Committed design
baseline `ed2af48`. Case IDs checked against the 300 unique IDs in `cases.tsv`. All fixtures are prospective.

| Gap | Workflow blocked | State and deciding evidence |
|---|---|---|
| G1 | Editable layers from a composed pair (AE001 edge, D17 EC6); layered EXR and per-layer output (PC077, PC078, PC083). AE003, AE085, PR059, PR068 and PR069 touch placed composition or transitions, but their pictured result alone does not request a layered export. | Open. Writer owners qualify R1–R2 below per reader, or refuse separately requested layers. |
| G2 | Original sources and third-party outputs (AE092–AE095, PR083–PR087, PC077–PC081, PC083, PC112). PR084/PR086 are D17 FC4. PR082 adds lossless consolidation and relink. | Open. Media/format owners qualify R3–R5. Vendor dependencies remain gated by the owner's codec decision. |
| G3 | Scoped automation, gesture and action replay (AE060, AE077, PR010, PC036, PC062, PC101, PC118, PC121; D17 PC2/PC5). | Open. Host edit, job and UI owners qualify R6–R7. Guest-dependent recorded actions are outside the first release. |
| G4 | Service integrations (PC097, PC098, AE086, AE088, AE089, AE091, AE098, PR089–PR093, PR095–PR100). | Blocked by policy. The owner controls any change. R8 verifies the exclusion. |

## G1 · Separate layers are a delivery contract

EC's named peer lookup resolves across the comp even under solo.
`plugins-effectcraft/crates/render/src/fx_host.rs:70–86`, `plugins-effectcraft/crates/render/src/eval.rs:172–174`,
`plugins-effectcraft/crates/project/src/comp.rs:237–239`. The plugin path uses it at
`plugins-effectcraft/crates/effects/src/plugin.rs:665–674`. The CPU/GPU walk shares the drawn list at
`plugins-effectcraft/crates/render/src/accel.rs:309–316`; matte lookup checks its own source range at
`plugins-effectcraft/crates/render/src/layers.rs:741–748`. These observations establish access to B during an A
evaluation. They establish neither faithful extraction of A nor equivalent compositing by the recipient.

**Rule.** For a separate-layer request, deliver the pair only if the target format and named reader can retain
the promised editable meaning and recompose the delivered layers to the independent full render. Otherwise
refuse before replacing any output. Offer a separately approved bake of the coupled result where the route
supports it. Label its lost editability and use a fresh output demand. In the first release refuse the separate
pair until qualified. A baked layer or flattened rendition earns only its baked or flattened claim. Live pair
authorship additionally needs a durable reader-supported dependency or placement representation.
Editable pixel planes qualify only for pixel-layer editing.

Capture the same snapshot, evaluated lanes, render space, source and dependency closure for both paths. Build
from the actual drawn order. Keep evaluation and extraction separate so changing export representation never
changes inputs to expressions. Treat adjustment prefixes, pass-through precomps, Preserve Transparency,
mattes with backdrop coupling, scene depth, working-space conversions and unrepresentable values as possible
couplings. A coupled operand that cannot be expressed by the reader forces refusal for separate-layer delivery.
Stage all members privately. Decode those bytes as the named reader would, using actual mode, opacity, transfer,
profile, depth, alpha and layer order. Compare against an independent full render projected into the same
declared output space and precision. Bound tolerance to qualified quantization. Bind ordered member identities,
written composite, conversion settings, reader profile and output bytes to the checked ticket. A stored merged
preview cannot certify layer recomposition. Publish the set once, after current authority and occurrence checks.

EC PSD stores sampled lane opacity and mapped blend as metadata. Its isolated pixel path drops adjustments,
changes blend/opacity and writes at 8 bits. The opacity sample has no expression evaluation context.
`plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:50–84`,
`plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:91–97`,
`plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:120–141`.
Its EXR layer path writes premultiplied linearized color with a negative clamp and omits layer blend/opacity.
`plugins-effectcraft/crates/engine/src/cmd/frame_export.rs:165–209`.
R06b, “Native defect tests,” N1 and “Independent output census,” require checking actual writers, including
headless routes. Repairing N1 alone earns no guest offer.

PC PSD can omit an unmapped smart filter and warn. For a requested editable live hand-off refuse until a
projection is qualified. For a separately approved bake, certify the filtered plane including nested inputs.
`plugins-photocraft/crates/io/src/smart_map/export.rs:364–369`; R19c §1 PC-4. R08b §§4–5 and §10 require final
checks on File and Layer Export As and on cache-consuming routes such as Convert to Layers. Treat live copy,
save and recovery as their own placement/identity routes. FC transitions combine at a cut; a qualified flat
bounce may serve picture delivery, while split editorial tracks/interchange need their own projection proof.
`plugins-filmcraft/crates/render/src/lib.rs:240–247`,
`plugins-filmcraft/crates/engine/src/commands.rs:2051–2089`; R19c §1 FC-3/FC-4.

Use D40, “The rule,” “One equality” and “Cost and hand-off choice.” The kit verifies the ordered parent
closure and exact implementation under live authority. The adapter attests actual emitted pixels and reader
conversion at the hand-off. A placement move across composition scope must rebind its peer or fail (R19c
§1 EC-4). Check unique occurrence identity and a generation outside undo (R19c §§6–7). An absent pin is a
current-result miss. Historical appearance can be preserved separately; first release refuses current delivery
from a saved result with the exact guest absent, pending the independent saved-delivery policy and gate.

## G2 · Format and stream registration

Separate one-shot brokered import/export, lazy container reopening and sample decoding in a known container.
A stream report cannot reopen a container. Resolve a qualified exact offer per job/source. For a new container,
a `SourceOpener` owns bounded demux and index creation. For a known container with an unfamiliar sample entry, a
`SampleDecoder` owns only that stream. Avoid process-global guest insertion and silent priority overrides.
The editor chooses the verified offer, persists provider digest and entry/version, source revision, durable
stream IDs/roles and clock mapping, and checks the actual selected stream on emission and hand-off. Keep native
opener and codec defaults for existing unpinned/native media. No decoder substitution for a pinned source.

A host-owned input set retains authorized broker access for each sidecar (kinds.md, importer,
“Permissions,” line 1082 at the baseline). Require content verification when reopening/relinking. Admit each role,
presentation order, seeks/flush, lengths and packet/decoded budgets. On cancellation, failed decode, changed
source or stale generation invalidate outstanding buffers (kinds.md, codec, lines 1148–1149); revoke closes that
generation and fences outstanding work per D40. A proxy is a derived source following the same pin policy.
Missing decoder means named unavailable for current use even if a proxy/poster exists. Historical thumbnails
can be labelled as such. Verify original export independently of preview.

FC `make_video_decoder` asks the registered factories at 125–132 and rejects at **133**. R18's 144 is the
software-only fallback error. The list is ordered and receives the sample entry, not a fourcc-keyed map.
`plugins-filmcraft/crates/codecs/src/lib.rs:107–145`. MP4 forwards the actual decoded sample entry lazily,
`plugins-filmcraft/crates/codecs/src/mp4.rs:574–578`; its 773–795 is labeling evidence for retained unknowns.
EC's craft route screens codecs, then falls back to its separately pinned FilmCraft reader at `e7345f6e`.
`plugins-effectcraft/crates/media/src/craft_source.rs:166–171`,
`plugins-effectcraft/crates/media/src/stream.rs:171–184`, `plugins-effectcraft/Cargo.toml:116–117`.
The craft-media-source links are distinct: EC uses its reader, FC uses its cancellation helpers and its own
opener types. `plugins-effectcraft/Cargo.toml:104`, `plugins-filmcraft/Cargo.toml:93`,
`plugins-filmcraft/crates/media/src/cancel.rs:23`, `plugins-filmcraft/crates/media/src/lib.rs:347`,
`plugins-filmcraft/crates/media/src/reader.rs:324`. Land keyed offers at FC's reader/media-pool and decoder
boundaries. EC needs both its own detection route and a check at its separate FC integration. PC needs a
route and writer offer of its own. A library pin bump alone cannot add an editor offer.

Version durable pinned records so prior editors reject the new project before any destructive save. Current
FC MediaClip and EC Footage lack a preservation field; a hypothetical added pin is dropped on re-save, while
unknown output enum variants fail to load. This is a source-derived forecast for the new fields.
`plugins-filmcraft/crates/project/src/item.rs:65`, `plugins-effectcraft/crates/project/src/footage.rs:201`,
`plugins-effectcraft/crates/project/src/render_queue.rs:516–517`,
`plugins-filmcraft/crates/export/src/format.rs:8–9`. Qualify old concurrent writers and recovery separately
(R19c §4). Use the offer in import, relink, consolidation and thumbnail entry points. R18's project_tools
line 1187 is Edit Original. Relink gates at `plugins-filmcraft/crates/engine/src/relink.rs:714`. Project Manager's
Consolidate transcodes from a captured source and reopens its output
(`plugins-filmcraft/crates/engine/src/project_manager.rs:363–381`). It provides no lossless trimming claim.
FC's intentional offline slate and proxy selection are native behavior
(`plugins-filmcraft/crates/media/src/lib.rs:389–412`,
`plugins-filmcraft/crates/engine/src/media_pool.rs:317–320`). Stage selected MXF/GXF/MOV-style stream sets
through a qualified container writer when sample encoding alone is insufficient; commit all parts atomically.

### Registration inventory at the pins

“Fn” includes caller-supplied function slices and their pass-through (28–30). Closed includes consumers that
cannot add targets. There are 10 Fn, 21 closed, zero identity-bearing open registrations, and zero guest offers.
Dependency sources in the table are read at the hash in the row, from the craft-libs mirror or cached objects.

| # | Seam | Class | Pinned locator |
|---:|---|---|---|
| 1 | EC extension gate | Closed | plugins-effectcraft/crates/media/src/lib.rs:104,135–141 |
| 2 | EC container sniff | Closed | plugins-effectcraft/crates/media/src/craft_source.rs:193–217 |
| 3 | EC codec admission | Closed | plugins-effectcraft/crates/media/src/craft_source.rs:166–171 |
| 4 | EC FC fallback reader/opener slices | Fn | plugins-effectcraft/crates/media/src/stream.rs:182 |
| 5 | EC still detection | Closed | plugins-effectcraft/crates/media/src/lib.rs:222–231 |
| 6 | EC EXR still planes | Closed | plugins-effectcraft/crates/media/src/pool.rs:1793–1815 |
| 7 | EC output format/dispatch | Closed | plugins-effectcraft/crates/project/src/render_queue.rs:517; plugins-effectcraft/crates/export/src/encode.rs:378 |
| 8 | EC importAs router | Closed | plugins-effectcraft/crates/engine/src/cmd/file.rs:454–472 |
| 9 | FC extension gate | Closed | plugins-filmcraft/crates/media/src/lib.rs:335–344 |
| 10 | FC byte opener slice plus built-ins | Fn | plugins-filmcraft/crates/media/src/lib.rs:347–378 |
| 11 | FC pool opener registration | Fn | plugins-filmcraft/crates/engine/src/media_pool.rs:410–412 |
| 12 | FC global reader openers | Fn | plugins-filmcraft/crates/codecs/src/lib.rs:163–191 |
| 13 | FC container opener list | Closed | plugins-filmcraft/crates/codecs/src/lib.rs:158–160 |
| 14 | FC video factory list | Fn | plugins-filmcraft/crates/codecs/src/video.rs:184; plugins-filmcraft/crates/codecs/src/lib.rs:107–145 |
| 15 | FC audio codec choice (MKV example) | Closed | plugins-filmcraft/crates/codecs/src/mkv.rs:683–700 |
| 16 | FC still sniff | Closed | plugins-filmcraft/crates/media/src/still.rs:30–42 |
| 17 | FC video encoder factories | Fn | plugins-filmcraft/crates/export/src/registry.rs:97–114 |
| 18 | FC audio encoder factories | Fn | plugins-filmcraft/crates/export/src/registry.rs:245–247 |
| 19 | FC export target enum, native probes | Closed | plugins-filmcraft/crates/export/src/format.rs:9; plugins-filmcraft/crates/export/src/registry.rs:259,295,315 |
| 20 | FC still export enum | Closed | plugins-filmcraft/crates/export/src/still.rs:6–20 |
| 21 | FC interchange enum | Closed | plugins-filmcraft/crates/interchange/src/lib.rs:96–112 |
| 22 | FC caption file detection | Closed | plugins-filmcraft/crates/engine/src/captions.rs:290–296 |
| 23 | FC caption stream enum | Closed | plugins-filmcraft/crates/project/src/caption.rs:18–28 |
| 24 | PC import Route | Closed | plugins-photocraft/crates/io/src/lib.rs:1088–1102 |
| 25 | PC detection dependency | Closed | plugins-craft-libs/crates/file-formats/src/lib.rs:10,425 (a7dccb62) |
| 26 | PC flat decode dependency | Closed | plugins-craft-libs/crates/image-codecs/src/format.rs:7; plugins-craft-libs/crates/image-codecs/src/lib.rs:141–144 (a7dccb62) |
| 27 | PC export extension dispatch | Closed | plugins-photocraft/crates/io/src/lib.rs:1395–1437 |
| 28 | EC dependency source opener types | Fn | plugins-craft-libs/crates/media-source/src/lib.rs:226,230 (33be3562) |
| 29 | FC dependency source opener types, unused for FC decode | Fn | plugins-craft-libs/crates/media-source/src/lib.rs:248,252 (9ed0b22e) |
| 30 | Dependency caller-supplied bounded opener | Fn | plugins-craft-libs/crates/media-source/src/lib.rs:309 (9ed0b22e) |
| 31 | FC browser/thumbnail bounded consumption | Closed | plugins-filmcraft/crates/media/src/reader.rs:336–345 |

### Playback arithmetic and decision

Assumptions, not measurements: UHD 3840 × 2160, 30 fps, one tightly packed 8-bit 4:2:0 picture, two stereo
48,000 Hz f32 audio streams, 60-frame GOP for the seek scenario, one video stream. At steady state the
presentation interval is 33.33 ms. Video output alone is 3840 × 2160 × 1.5 = 12,441,600 B/frame and
373,248,000 B/s at 30 fps. Each extra full picture copy adds that much delivered traffic, before counting
the memory read and write separately. Audio adds 2 × 48,000 × 2 × 4 = 768,000 B/s. Two seconds of raw
video look-ahead reserve 746,496,000 B (about 712 MiB) before decoder surfaces and audio. A cold seek requiring
all 60 decodes takes about 2 s at exactly 30 decodes/s, before I/O. A two-second lead can absorb a transient
dip, but at 24 decodes/s it drains at 6 frames/s and runs out after 10 s. Compression, concurrency, warm cache
and platform acceleration change these numbers; none demonstrates sandbox speed.

Measure on the supported low-end signed macOS build using the actual guarded Wasm runtime. Use an original
long-GOP container, both audio tracks, cold and warm seeks, sustained playback and concurrent render. Time from
broker range request through demux, decode, validation, copy/color upload and correct frame delivery. Report
deadline misses/underruns, end-to-end p95/p99, peak memory, first picture and worst seek latency, audio timing,
and export accuracy. Require sustained delivery at the target cadence within the reserved buffer with enough
headroom to recover from ordinary jitter, plus product-approved seek and memory caps. A fast decoder-only
loop or good mean fps with missed deadlines does not pass. Compare to native on the same machine as a control.

| Choice | What ships when qualified | Safety and simplicity costs |
|---|---|---|
| Sandboxed decoder with bounded pre-decode | Lazy playback if the measured route meets its deadline and seek budget. If it misses, offer an explicitly prepared/transcoded derivative only as a different workflow. | Keeps Wasm isolation and brokered access. Cache, copies, disk, waiting and invalidation add complexity; decoded multi-track identity still has to survive seek and reopen. |
| Native helper tier | Possible playback path if the measured Wasm route misses, a helper passes, and the owner approves the tier and dependencies. | Enlarges trusted native code and package/signing burden. Requires separate process isolation, narrow IPC, resource/revoke controls and platform qualification. It must have no ambient file, process or network authority. |
| No lazy offer | Named refusal, with an eligible offline import/export path where available. | Smallest trusted surface and simplest host behavior; leaves original-container timeline playback unavailable. |

R38 §1 item 9 and §7 overturn D38 H43's unconditional deletion. Keep the helper tier **undecided** until
the signed-build comparison and owner choice. FC4 stays Partial either way. Classify ordinary brokered I/O
separately from playback-grade codecs. Fast native code can serve as a comparison without earning plugin credit.

### Codec statements and owner question

R13c-licences §§4, 6–7, F1–F12: Blackmagic describes BRAW as freely available and documented. The product
and SDK pages and manual supply no verified SDK-runtime redistribution terms; obtain the bundled licence
before any distribution or native integration claim. Cinegy describes CUDA, OpenCL, Metal and a CPU fallback
for Daniel2. Publishing/distribution/sale require a Cinegy licence per that SDK page. PR087 separately asks
for an NVIDIA Windows encoding workflow. Hardware encode stays a host offer, not guest device access.

R13c F6/F6b: the former AVC fee link was unavailable; the programme page excerpt lists a zero-dollar band
through 100,000 qualifying PC codec units, available to one legal entity in an affiliated group, then
USD 0.20 and USD 0.10 bands. F7/F7b gives the Via LA/VCL Advance HEVC band through 100,000 with the same
group qualification, then USD 0.30/0.20, and documents a separate HEVC Advance programme. These are observed
programme terms, not an allocation of liability or proof of coverage. F8 describes Apple licensing and
certification for ProRes/RAW and compatibility risks with unauthorized implementations. F10 records the AOM
royalty-free patent grant with defensive termination. JPEG XS royalties and DNxHD/HR terms remain unverified
(F9/F11); OpenEXR code has the three BSD conditions (F12). A code licence or runtime placement alone cannot
settle patent scope, redistribution permission, territorial exposure or who must contract.

**Owner question.** For each codec, platform and direction, should Craft offer an already qualified host
codec or preset under verified terms, enable a separately vetted local implementation/vendor SDK with
documented responsibility and permissions, or withhold it? Decide who obtains and maintains licences and
patent coverage, by jurisdiction and distribution model, including whether vendor binaries may be bundled or
only user supplied. Host offers constrain format choice; vendor integration adds native trust and review
cost; withholding leaves the corresponding workflows unavailable. A paid, free or user-supplied SDK does
not settle these questions on its own.

## G3 · Scoped commands, Jobs and recorded actions

Generate typed, versioned host operation descriptors with explicit resolved effects and target scope. Classify
each reachable entry, including dispatch with data-dependent effects, using deny-by-default. Baseline native
inventory counts are 706 EC, 289 FC and 708 PC (document-api.md, command inventory, lines 2488–2490).
Compare installed registry IDs and policy projections in CI, with explicitly forbidden entries classified.
Use the editor's existing change boundary: EC batch's rollback and existing command gate, FC
`Session::edit_group` with rollback on error/panic, PC action history and rollback. Buffer externally visible
events and validate the transaction again before one commit. Native grouping is insufficient for path effects
or script launches. Gate the whole resolved plan before native calls, stage writes through the broker as separately
authorized Jobs, and keep generic dispatch, native scripts and recursive plugin launch outside the guest offer.
`plugins-effectcraft/crates/engine/src/cmd/batch.rs:66–122`,
`plugins-effectcraft/crates/engine/src/session/dispatch.rs:10–14`,
`plugins-filmcraft/crates/engine/src/lib.rs:1372–1403`,
`plugins-photocraft/crates/engine-core/src/session/history.rs:134`. The public offer remains unqualified.

Jobs are host-registered typed intents with an admitted result kind and explicit effect scope. An exact guest
entry can propose work through the host, without registering a native callback or gaining access to the generic
native Job list. Check capture, reserve, cancellation and a scoped current publish/adopt. A deferred candidate
is inert until host acceptance. Native analysis and task custody are precedents only
(`plugins-effectcraft/crates/engine/src/analysis/job.rs:1`,
`plugins-photocraft/crates/engine-core/src/jobs.rs:88–93`). A long Job runs outside the edit transaction,
then makes one qualified Change or publishes brokered bytes. Redo restores committed native state.

D15-ui-session-r2, “Keyboard, access and automation” and “Gesture protocol and atomic change,” define replay
as feeding recorded, accepted mapped segments in order, paced by acknowledgement, with captured options.
Capture target space, time and settings; consume typed stable selectors rebound under current authority.
The bounded stream retains the accepted endpoints and source sequence ranges after coalescing. It cannot
restore unobserved curvature, pressure peaks or raw event timing. Refuse recording beyond the cap, unsupported
axes, stale targets, wrong pins, revoked grants or missing broker access. Cancel the draft on capture loss
or failure. Undo/redo uses committed native state.
A replayed intent cannot manufacture activation or consent.

**First release:** refuse to record or replay guest-dependent steps in the native Actions journal, including
gesture streams and Job starts. A host-only committed edit may be recorded as a native typed intent where
qualified, but it grants no guest invocation. Scoped D15 automation replay can be tested separately and kept
private until qualified. Later recording requires an explicit recordable command/gesture class with exact
package, entry and schema, resolved settings and logical selectors; bind per-item authority in Batch's scratch
document, refuse unrecordable effects, and qualify independently of same-document redo.
PC's native recording and Batch lookup demonstrate why an ID-only step is insufficient.
`plugins-photocraft/crates/engine-core/src/actions_record.rs:268–280`,
`plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:309–318`,
`plugins-photocraft/crates/engine-core/src/cmd/file_cmds/batch_run.rs:1377–1378`.

### Twenty-operation inventory

The native sites can differ in semantics. The three FC absences follow from searching
registrations for duplication/copy/paste, typed effect/clip getters and expressions. Presence conveys no authority.

| # | Operation | EC | FC | PC |
|---:|---|---|---|---|
| 1 | Read document | comp.info · plugins-effectcraft/crates/engine/src/cmd/query.rs:222 | sequence.inspect · plugins-filmcraft/crates/engine/src/commands.rs:4481; project.items is project inventory only | document.inspect · plugins-photocraft/crates/engine-core/src/cmd/table/core/queries.rs:17 |
| 2 | Set selection | layer.select · plugins-effectcraft/crates/engine/src/cmd/layer.rs:96 | timeline.select · plugins-filmcraft/crates/engine/src/commands.rs:3511 | layer.select · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:206 |
| 3 | Select region or set | keys.select · plugins-effectcraft/crates/engine/src/cmd/prop.rs:1634 | edit.selectAll · plugins-filmcraft/crates/engine/src/commands.rs:2418 (whole set) | select.rect · plugins-photocraft/crates/engine-core/src/cmd/table/core/select_menu.rs:43 |
| 4 | Create/place | layer.create · plugins-effectcraft/crates/engine/src/cmd/create.rs:288 | timeline.place · plugins-filmcraft/crates/engine/src/commands.rs:3481 | layer.new.layer · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:26 |
| 5 | Delete | edit.clear · plugins-effectcraft/crates/engine/src/cmd/edit.rs:1031 | timeline.delete · plugins-filmcraft/crates/engine/src/commands.rs:3497 | layer.delete · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:197 |
| 6 | Duplicate | edit.duplicate · plugins-effectcraft/crates/engine/src/cmd/edit.rs:1033 | Absent for clips as one op. edit.duplicate is project items · plugins-filmcraft/crates/engine/src/commands.rs:2434 | layer.duplicate · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:73 |
| 7 | Rename | layer.rename · plugins-effectcraft/crates/engine/src/cmd/layer.rs:126 | clip.rename · plugins-filmcraft/crates/engine/src/commands.rs:2530 | layer.setProps · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:215 |
| 8 | Reorder/move | layer.arrange · plugins-effectcraft/crates/engine/src/cmd/layer.rs:186 | timeline.move · plugins-filmcraft/crates/engine/src/commands.rs:3551 | layer.arrange.bringForward · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:229 |
| 9 | Timing/size | layer.timeStretch · plugins-effectcraft/crates/engine/src/cmd/layer_time.rs:247 | timeline.trim · plugins-filmcraft/crates/engine/src/commands.rs:3560 | image.canvasSize · plugins-photocraft/crates/engine-core/src/cmd/image_cmds.rs:1732 |
| 10 | Split/mask | edit.splitLayer · plugins-effectcraft/crates/engine/src/cmd/edit.rs:1041 | timeline.razor · plugins-filmcraft/crates/engine/src/commands.rs:3766 | layer.layerMask.revealSelection · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:296 |
| 11 | Group/nest | layer.precompose · plugins-effectcraft/crates/engine/src/cmd/layer.rs:188 | clip.nest · plugins-filmcraft/crates/engine/src/commands.rs:2780 | layer.groupLayers · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:59 |
| 12 | Parent/link | layer.setParent · plugins-effectcraft/crates/engine/src/cmd/layer.rs:145 | clip.link · plugins-filmcraft/crates/engine/src/commands.rs:2644 | layer.createClippingMask · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:254 |
| 13 | Read property | prop.get · plugins-effectcraft/crates/engine/src/cmd/prop.rs:1582 | Typed read absent; inspect shows Debug and key count · plugins-filmcraft/crates/engine/src/commands.rs:5748 | document.inspect (bounded fields) · plugins-photocraft/crates/engine-core/src/cmd/table/core/queries.rs:17 |
| 14 | Set property | prop.set · plugins-effectcraft/crates/engine/src/cmd/prop.rs:1584 | effects.setParam · plugins-filmcraft/crates/engine/src/commands.rs:3956 | layer.setAdjustment · plugins-photocraft/crates/engine-core/src/cmd/table/model/layer_menu.rs:402 |
| 15 | Key/text | keys.set · plugins-effectcraft/crates/engine/src/cmd/anim.rs:595 | effects.setKeyframe · plugins-filmcraft/crates/engine/src/commands.rs:4272 | type.edit · plugins-photocraft/crates/engine-core/src/cmd/type_cmds.rs:1253 |
| 16 | Move keys/adjust | keys.move · plugins-effectcraft/crates/engine/src/cmd/prop.rs:1642 | effects.moveKeyframes · plugins-filmcraft/crates/engine/src/commands.rs:4254 | layer.newAdjustmentLayer.curves · plugins-photocraft/crates/engine-core/src/cmd/table/image/adjustments.rs:17,92 |
| 17 | Expression/contents | prop.setExpression · plugins-effectcraft/crates/engine/src/cmd/prop.rs:1605 | Expression op absent | layer.smartObjects.replaceContents · plugins-photocraft/crates/engine-core/src/cmd/smart_cmds.rs:317 (brokered replacement required) |
| 18 | Apply effect | effect.apply · plugins-effectcraft/crates/engine/src/cmd/effect.rs:1305 | effects.apply · plugins-filmcraft/crates/engine/src/commands.rs:3855 | plugin.run · plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:310 (native launcher mapping only) |
| 19 | Import/place | file.import · plugins-effectcraft/crates/engine/src/cmd/file.rs:915 | file.import · plugins-filmcraft/crates/engine/src/commands.rs:2023 | file.placeEmbedded · plugins-photocraft/crates/engine-core/src/cmd/file_cmds.rs:361 |
| 20 | Queue/deliver | renderQueue.add · plugins-effectcraft/crates/engine/src/cmd/render_queue.rs:1237 | file.exportMedia · plugins-filmcraft/crates/engine/src/commands.rs:2232 | file.automate.batch orchestrates and can save, without a standalone flat-output primitive · plugins-photocraft/crates/engine-core/src/cmd/file_cmds.rs:410–416 |

Add explicit selection queries (`plugins-effectcraft/crates/engine/src/cmd/query.rs:65,220`,
`plugins-filmcraft/crates/engine/src/commands.rs:5769`, `plugins-photocraft/crates/engine-core/src/inspect.rs:51–55`).
AE060 needs a scoped per-layer shift and key/marker moves with independent range handling.
Fixed sequencing is a native precedent (`plugins-effectcraft/crates/engine/src/cmd/layer_menu.rs:1098,1203`).
PR010 needs marker query, add and optional delete
(`plugins-filmcraft/crates/engine/src/commands.rs:5766,3268,3376`).
PC101 needs brokered replace plus a qualified flat variant sink and isolation between variants. PC Batch's
native save behavior is precedent; rows 19–20 get typed brokered forms, with distinct output scope. Do not
expose the native path forms. Use the registry diff and R6 to qualify the extended slice.

## G4 · Services remain excluded

No guest networking, including loopback or local services (design README, item 1, line 9; 00-spine.md, rules
“Nothing silent” at line 36 and reserved families; RULES 16; decisions.md D67 and O12). Guest authority
includes no process launch, shell, remote helper or synthetic consent. An approved local model candidate
workflow may address a user's editing need; it does not deliver the PC097/PC098 backend integrations.
Offline licences or installed asset packs can serve similarly bounded needs. Host transfer is limited to its
qualified local scope. A manual file round trip can preserve placement through a brokered crop/coverage/profile
and a nonce-bound, explicitly adopted result with external provenance. It conveys no service authority and
does not count as a service integration. Preserve file and placement checks; the program that produced the
result remains outside the signed result chain. Any service proposal needs a separate owner policy decision.

## Crosswalk counts and boundary

Counts use target and case rows as distinct units when the reports distinguish them. Only the permitted
crosswalk Markdown was read. Named-row minima and published primary counts have different scopes and may
overlap. Exact totals across categories and exhaustive EC/FC format counts are unavailable.

| Crosswalk | G1 | G2 | G3 | G4 |
|---|---|---|---|---|
| XAE, “Primary blockers” and “D06, D28 and D17 cross-check” | 2 named rows for AE001's placed/layered edge (T/C) | ≥4 named format rows (T/C AE093 and AE094) | 19 primary structured-edit rows (9 T, 10 C); 6 additional mixed guest automation/native script rows are only partly in scope | 6 primary network rows (2 T, 4 C) |
| XPR, “Reading the decision,” “Disagreements and scope,” “D38 removal tests” | No separate count of layered-output blockers. The 9 peer rows do not imply layered output | ≥4 named format rows (C PR084–PR086, T T-PR-015). Includes original-container reopen and private mux; targets may add constraints | 16 primary edit rows; general placement and analysis counts cover more than scoped edits/jobs | 24 first-needs network rows, using XPR's excludes-routed-and-unknown method |
| XPS, “Primary blocking capabilities” and “D08, D28 and D17 joins” | No separate G1 aggregate. PC layered EXR/export variants overlap the format issue | 7 primary format-registration rows | 50 primary rows: 34 structured edits + 9 gesture transactions + 7 action authority | 6 primary network-access rows |

AE093/AE094 need editable interchange. AE094's target adds online scope. PR085 also needs
validated writer planes and grouped A/V delivery. PC layered output still needs exact-pin freshness and nested
closure. The four gaps do not account for live 3D, text layout, vector topology, tracking, editable interchange
semantics, temporal or playback effects, fractional timing, offline model custody, device control, exact-pin
cache repair, or unverified product behavior as general categories. See XAE “Open decisions,” XPR “Required
D07 revision 2 changes,” and XPS “Changes and open decisions.” An offline alternative leaves the network
workflow blocked. No row gains capability credit from this chapter.

## Disposition of R18

A = accepted. C = accepted with change. R = rejected with evidence. O = open with the named owner/test.
The 10 citation mismatches are C1–C10; G1 attempt numbers are R18 §2.2. The following rows include negative
and surviving attempts, corrected design premises, the limits findings and objections. Design acceptance can
change the refusal rule while positive capability remains open. Totals: 25 A, 26 C, 2 R and 6 O (59 findings).

| Finding | Vote | Disposition |
|---|:---:|---|
| C1 Preserve Transparency | C | plugins-effectcraft/crates/render/src/layers.rs:729–735, not the footprint matte. |
| C2 unsupported sample entry | C | plugins-filmcraft/crates/codecs/src/lib.rs:125–133; R18's 144 belongs to software-only fallback. |
| C3 sidecars | A | kinds.md importer grant rule, line 1082. Each linked file needs authorized access. |
| C4 stale buffers | C | kinds.md codec, lines 1148–1149; D40 live guard supplies revoke semantics. |
| C5 Nothing silent | C | 00-spine.md line 36 at baseline, adjacent to R18's 35, which ends the preceding principle. |
| C6 native ID census | A | document-api.md command inventory, 2488–2490; 2491 is VectorCraft. |
| C7 network boundary | A | Design README item 1, line 9. |
| C8 increments | A | BRIEF.md increments, 44–52; use Editor extensions and Specialized workloads as distinct gates. |
| C9 keys.select | A | plugins-effectcraft/crates/engine/src/cmd/prop.rs:1634 registration. |
| C10 shared decode inference | C | Distinct pins and opener types, FC cancellation only. Use the FC native seams in G2. |
| Imprecise collapsed branch | A | plugins-effectcraft/crates/render/src/pipeline.rs:460–471 is the collapsed-precomp branch. |
| G1/1 matte on A | A | Preserve evaluated matte in closure. R1. |
| G1/2 B hidden | A | Peer can be read without drawing/delivering B. R1. |
| G1/3 B hidden solo | C | Actual draw schedule wins. Refuse on extraction/list mismatch. R1. |
| G1/4 shy/guide | A | Preserve the writer's scope against the independent full render. R1. |
| G1/5 adjustment | C | Treat as prefix coupling; refuse separate output if unsplittable. R1. |
| G1/6 non-Normal PSD | O | Writer owner, R2 must qualify named reader mode formulas from bytes. |
| G1/7 unmanaged EXR alpha | C | Encoded-over versus linear-over is a mismatch; separate delivery refuses unless qualified. R2. |
| G1/8 linear-blend PSD | C | Match reader compositing space or refuse. R2. |
| G1/9 opacity expression | C | Extract from unmodified evaluation; test animated expressions, never override the lane on the render clone. R1. |
| G1/10 keyed opacity | A | Carry evaluated per-time value subject to reader opacity precision. R1. |
| G1/11 Preserve Transparency | C | Include backdrop coupling; refuse separate extraction when it cannot be expressed. R1. |
| G1/12 3D depth | C | Classify the whole depth-sorted run as coupled unless reader can reproduce depth composition. R1. |
| G1/13 camera/lights | A | Capture resolved scene dependencies; independent full render still required. R1. |
| G1/14 motion blur | A | Match sampled times and shutter in reference and delivery. R1. |
| G1/15 collapsed Normal precomp | C | Pass-through internal Multiply/adjustments can couple directly to outer canvas. R1. |
| G1/16 ordinary nested comp | A | Treat as a source, validate nested closure. R1. |
| G1/17 remap on B | A | Match resolved source time. R1. |
| G1/18 named peer versus backdrop | A | Capture them as different inputs. R1. |
| G1/19 CPU/GPU | A | Shared list is precedent; qualify actual output, including backend conversion. R2. |
| G1/20 8/16 bpc | C | Qualify any 1/255 allowance for the PSD reader and scope; do not infer 16-bit delivery from a matching image. R2. |
| G1/21 super-white PSD | C | Range loss that changes recomposition forces refusal; clipping before versus after over diverges. R2. |
| G1/22 negative EXR | C | Negative clamp may change recomposition; preserve where qualified, else refuse. R2. |
| G1/23 premultiplication | A | Certify alpha and channel conversion from bytes, including zero alpha. R2. |
| G1 native output defects | C | PSD clamp/mode and opacity metadata vs expressions, EXR opacity/blend loss, hidden solo and adjustment loss enter R1–R2. |
| G1 certificate shortcut/verdict | O | Kit and writer owners run R1–R2; EC's in-memory recomposite and stored composite cannot certify delivery. |
| G2 registration and landing | C | 31 seams, ordered native factory at FC row 14. Keyed guest offers and separate EC adaptation. R3. |
| G2 importer/relink gates | C | R3 traverses both plus real consolidation. Treat cited FC project_tools line as Edit Original only. |
| G2 old readers | O | Project format owners, R3 proves persisted exact pin or loud previous-version refusal before writes. |
| G2 unavailable source | C | Define named unavailable route rather than a vague decode error or implicit offline slate. R3. |
| G2 proxy fallback | O | Media/renderer owners, R3 injects missing pin with a healthy proxy, then runs original export. |
| G2 thumbnails | A | Poster or proxy is historical evidence only. R3 isolates the full decode test. |
| G2 encode and verdict | O | FC writer and media owners, R4 validates actual selected mux outputs and R5 decides playback. |
| G3 effect class/allowlist seam | A | Use command gate with generated typed effects; native specs and batch denylist alone are insufficient. R6. |
| G3 FC transaction premise | C | Reuse edit_group behind a typed gate, drop the old size estimate. R6. |
| G3 operation definitions and selection | C | Replace FC row 1, retain three scoped absences, resolve PC handler sites, add queries. R6. |
| G3 three product walks/verdict | O | Editor/SDK owners, R6 qualifies extended ops; R7 separately qualifies scoped replay. |
| L3 byte arithmetic | A | UHD RGBA32F 126.5625 MiB; RGBA16F 63.28125 MiB; 8K RGBA16F 253.125 MiB; PC 30k × 20k × 8 B ≈ 4.4703 GiB. |
| L3 call-memory conflict | C | Two UHD 32F buffers cost 253.125 MiB plus halo, above the 128 MiB Processor default. Use reserved tiles or explicit admission. R2 includes pressure/refusal. |
| L2 overruns | A | limits.md Processor limits and pause rules, lines 55–56, 94–95 and 397. |
| L2 degraded preview | C | Fresh host ticket for visibly lower preview demand only; unchanged export demand. Retain stale label and separate fault handling. |
| GR1-O1 arity | C | D04 §2 already rejects arity as proof. Deliver only qualified separate layers. |
| GR1-O2 codec listing | C | Proposed L2 listing conveys no offer; native FC has a factory. R3/R5. |
| GR1-O3 scripts and batch | A | Withdraw objection only after typed allowlist and script/path refusal pass R6. |
| GR1-O4 slow/fault conflation | A | Retain explicit issue distinction; D04 revision 3 to specify preview demand. |
| GR1-O5 sidecar grants | A | Host authorizes each member, even in one set selection; permission owner proves denial for ungranted members in R3. |
| G4 policy/verdict | A | Keep exclusion and distinguish manual hand-off. R8. |
| R18 FC factory error site/map | R | A claim that 144 is make_video_decoder or that registration is keyed is false at plugins-filmcraft/crates/codecs/src/lib.rs:107–145. |
| R18 consolidation locator | R | plugins-filmcraft/crates/engine/src/project_tools.rs:1187 is Edit Original. Relink is separate; R3 owns the real consolidation route. |

R13c §5 found no pack in the 512 MiB–4 GiB proposal band. Pack limits are deferred.

## Fixtures and downstream edits

| Fixture / owner | Required observation | Cheapest wrong implementation rejected |
|---|---|---|
| R1 · EC writer/renderer | A1-O1 asymmetric pair, hidden solo, matte, keyed and expression opacity, adjustment, Preserve Transparency, pass-through Multiply precomp and reversed 3D depth. Compare independently decoded layers/reader state. Refusal preserves prior file. | Use solo clones or stack order; compare stored composite only. |
| R2 · kit, EC/PC/FC writers | PSD encoded vs linear blend and mode, EXR semi-alpha/negative range, PSD super-white, PC unmapped smart filter via File/Layer Export As, FC split vs baked cut. Poison parent/authority before commit; reserve or refuse under memory pressure. | EC in-memory composite, clamp and widen tolerance, or use warm PC cache/tag as proof. |
| R3 · FC/EC media, permissions and project formats | Original new-extension two-audio container plus known MOV with unfamiliar sample entry and native control MOV. Distinct impulses/ordinals through reopen, real relink/consolidation, seek and previous-version save attempt. Deny sidecar and remove guest with healthy proxy; refuse current export. | Linked fn or extension hijack, trust labels/thumbnail, omit durable pin, use any proxy as fallback. |
| R4 · FC/PC format owners | Qualified grouped outputs with alpha/selected audio or separate image layers as demanded. Decode members, inject failed last member/cancel and confirm no partial set. Validate one-shot import/export independently of a lazy source. | Accept encoder return or byte length and publish each output as it arrives. |
| R5 · FC runtime/media | Signed guarded-Wasm timed long-GOP playback and seek, exact streams, resident-memory/underrun limits; compare native and pre-decode under same scope. | Time sequential decode alone on warm cache. |
| R6 · editor and SDK ops owners | AE060 stagger, PR010 optional marker move/delete, PC101 isolated flat variants; fresh selection, one Undo per committed edit; fail step seven, check no effects or history. Registry diff; reject raw paths, scripts and recursive dispatch before native calls. | Use generic batch with a denylist, or group edits while writes escape. |
| R7 · UI, Jobs and Actions owners | Coalesced mapped stroke with nonuniform view, cap/cancel/late acknowledgement, scoped replay under exact pin and fresh authority, no native guest-action journal step. Job result must survive review with single eligible adoption. | Replay raw coordinates or command ID, grant from recording, relaunch on redo, or commit partial draft. |
| R8 · kit policy and adapter | Refuse guest local/remote service declarations and dispatch; file round trip has crop, profile, nonce and one native adoption, rejecting stale/mismatched returns. | Treat a local helper or the return file as authorization to invoke a service. |

- **D04 revision 3, §§1–3.** Apply D40 eligibility at lookups and hand-offs, including the final reader and
  staged set. Specify per-format separate/baked/refused outcomes, historical previews and private
  gesture updates with one final Change. Bind quality to captured demand and account for both input and
  output memory. Visible preview downgrade requires a new demand.
- **D07, §§1–2, 5, 7–10.** Add exact provider/demux, stable stream identity, import/relink/consolidation,
  previous-reader refusal, proxy gating and named unavailable source. Verify emission through actual
  export including atomic grouped targets. Carry the existing FC edit group into a scoped host offer.
- **D11, §§1–2, 5–6.** Keep D40's native and guest gates, durable readers and route-specific writer proof.
  Separate ordinary brokered I/O and structured changes from advanced playback/device/codec qualification.
  Keep guest-dependent recorded Actions withheld for first release and preserve current saved-result
  refusal until the relevant owner policy and D40's independent X6 route gate.
