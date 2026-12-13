# W06 FilmCraft source study

FilmCraft's first picture proof should write and independently decode a short ProRes MOV from the ordinary
Program sequence export. Put the same API 4 glow used by EffectCraft into FilmCraft's ordered clip stack
before Motion, then make the device planner consume that result or choose the equivalent CPU execution.
Verify the picture passed to the encoder and the movie that survives mux and publication. The monitor,
the export preview and a successful frame counter each observe a different boundary.

| Grade | Cases |
|---|---:|
| Supported on paper | 43 |
| Partial | 43 |
| Blocked | 13 |
| Host-only | 1 |
| Total | 100 |

## Method and evidence

- **paper** · [Selection overlay](../../products/README.md), staged [vertical checks](../../products/proofs.md),
  [video requirements](../../video/requirements.tsv), [Premiere grading](../../video/pr.tsv) and
  [evidence](../../video/pr-evidence.md), and the FilmCraft [host plan](../../apps/filmcraft.md) at
  plugins-home `9142d805d089`. The [join](W06-filmcraft-join.tsv) uses the exact export IDs and names from
  `target/research/selected-products.tsv`, filtered by `study=filmcraft`. PR101–103 replace PR053, PR088
  and PR094. PR104 remains a reserve. Replacement tests are newly applied to the proposed host route.
- **source** · [Seam inventory](W06-filmcraft-seams.tsv) records FilmCraft paths, symbols, pin and
  definition lines. Here, `F-xx` makes every native anchor refer to `05825bc05f5a`. Writer path prefixes
  abbreviate directories under `crates/`: E = `engine/src`, X = `export/src`, R = `render/src`,
  G = `gpu/src`, P = `project/src`, M = `media/src` and U = `ui-egui/src`. A symbol shown with one
  of those paths inherits the FilmCraft pin. The pinned source was read using Git. The TSV check resolved
  all 179 definition anchors across 46 seams.
- **source** · Kit `7c9c70be34e1` declares a wildcard workspace in `Cargo.toml:[workspace]`. Its
  `crates/` tree has `ext-core` and `ext-store`. For example,
  `crates/ext-store/src/reader.rs:generation@7c9c70be34e1` reads the stored extension generation and
  `installed_for` filters by app and kind. The separately read archived runtime exports
  `crates/plugin-sdk/src/manifest.rs:API@68bd8c3e27f5` with value 3 and
  `crates/plugin-adapter/src/lib.rs:SavedRefs@68bd8c3e27f5` as a re-export. This is historical source
  from `archive/pre-redesign-20261212`. It supplies no API 4 delivery evidence.
- **hypothesis** · The tests and costs are proposals. No host, toolchain build, plug-in, codec,
  platform or benchmark was run. No new external sources were needed. Product URLs in the join
  come from the export and retain the evidence status in the baseline documents.

`supported-on-paper` means a bounded workflow has a documented route, a native edit/render/output
attachment and identified work to connect them. `partial` means a concrete subset can land, with a
named fidelity, scope or API gap in the selected workflow. `blocked` means the defining capability
has no admitted route, although a local control may exist. `host-only` marks PR007's native clipboard
boundary. The one-off native still export and native image paste are distinct actions at F-41.
`missing:` flags operations absent from [SDK](../../sdk.md) and [kinds](../../kinds.md) or a missing
specific operation around an existing kind. Some exist as draft operations in
[document-api.md](../../document-api.md) (for example `tx.add_asset`). A host-family projection
still needs a typed FilmCraft offer. Conversely, `draw@1` exists in the shared design and is explicitly
withheld in FilmCraft. For PR011 and PR074 the bounded route uses host marker or local media
adoption even though the exact named operation is absent from the two SDK chapters.

In `permission_scopes`, **D** expands to `document.read` for the named visible objects and
`document.edit` for explicitly changed and indirectly affected objects. **M** is scoped `media.read`.
**B** is brokered `files` with the named direction and target. `OwnFrames` and `OwnData` are
placement-scoped markers. A bound processor receives declared input through the placement offer.
A display-only preview conveys no guest pixel grant. The TSV names the scenario's additional
authority and does not mint permissions from requirement tags. See [permissions](../../permissions.md)
and [UI](../../ui.md).

A comparison uses the same fixture, range, device, output settings and observable result. Measure
correct cold and warm paths separately with input decoding, planning, copy/upload, execution,
readback, encoder and final output costs separated wherever applicable. Where the host has no
equivalent algorithm, use an independent reference and measure the native transport or edit path
separately. For partial cases the refusal in the join is part of the acceptance test. For blocked
cases the positive control is a local action and success for the unavailable step means no write
or side effect.

## Writer trace at 05825bc05f5a

| Stage | Source path and symbol | What enters the writer and what can go wrong |
|---|---|---|
| Request and snapshot | E/export_tools.rs:`export_media`, `quick`, `queue_add`, `pump_queue`, `queue_retry`, `spawn_export` (F-26) and apps/filmcraft-cli/src/main.rs:`cli_export` (F-43) | Direct and Quick make an Arc project snapshot with resolved settings and range. Queue stores that project/settings per row and creates the job later. Retry can renumber the destination. Snapshot editorial state, exact source/placement generations and current authority separately. A frozen project can point at new bytes. |
| Resolve the output clock | X/run.rs:`export_range`, `frame_span`; X/pipeline.rs:`frame`; X/job.rs:`sample_at_frame` (F-27/F-28) | Resolve range and rate to `[f0,f1)`. Each frame samples `rate.tick_of(f)`, while the mux audio boundary uses floor of the absolute tick in samples. Presentation and decode order, effect time and sequence time require distinct stamps. At fractional range boundaries, decoding the file is needed to establish first/last frame and audio alignment. |
| Resolve original media and clip occurrence | E/media_pool.rs:`PoolProvider::source`, `open_copy`, `full_res_source`; P/track.rs:`source_time_at`, `effect_time_at`; R/lib.rs:`video_source_time`, `media_frame`, `media_image`, `base_layer` (F-02/F-03/F-07/F-25) | Media export opens job-local source copies, bypassing playback proxy preference, with a full-res provider fallback. “Full res” selects the original rendition. The renderer may still request a scaled decode. Native reverse snaps to a containing source frame, and interpolation can fall back to the first picture. Strict delivery needs actual sample identity/state per read, including any declared temporal bracket. |
| CPU effect entry | R/lib.rs:`item_layer_ex`, `adjustment_layer`, `seq_canvas`; R/mask.rs:`apply_effect`; R/effects.rs:`apply` (F-11/F-14/F-16) | Decode/interpret into working pixels, evaluate ordered standard effects, apply effect masks, then opacity masks, Motion and compositing. Insert the clip glow into this ordered stage and make its output the next native stage's input. Adjustment effects see the current backdrop. A missing native definition can trigger the plain media/graphic shortcut or disappear from the stack. A failed branch must not become a valid blank canvas. |
| Planned CPU/GPU effect entry | R/plan.rs:`plan_frame`, `gpu_chain`, `push_item`, `push_tracks`, `execute_cpu`; G/export_renderer.rs:`render`, `render_rgba8`; G/lib.rs:`render_export_prepared`, `render_export_rgba8_prepared` (F-12/F-14/F-27) | First proof may materialize the approved CPU clip as a layer consumed by the device compositor. Qualify this separately from resident effects, and route the same placement through whole-frame CPU fallback. Native plan may flatten plain nests and map a subset of native transitions to device operations. Include parent occurrence, angle and both ordered endpoint states. A GPU plan which omits the placement can succeed with plausible wrong pixels. |
| Final picture selection and conversion | X/pipeline.rs:`Pipeline::new`, `frame`, `finish`; R/lib.rs:`seq_canvas`; R/plan.rs:`plan_frame` (F-16/F-19/F-27) | Choose direct opaque RGBA8 readback, float GPU output or CPU render. Normal finish fits the output grid, draws delivery overlays and encodes the delivery transfer with limiter. The direct byte path can return before finish. Native captions are already in the sequence or plan when requested. A future export-only processor requires a deliberately chosen pre-caption stage, explicit working-space input and fast-path admission that includes the processor. |
| Batch and encoder | X/run.rs:`export_here`; X/job.rs:`render_batch`, `step`, `encode_batch`, `encode`; X/registry.rs:`VideoEncoder`, `EncodedPacket` (F-28) | Render-ahead may parallelize adjacent batches. Pending pictures stop a stepped batch. Encoder sees `EncoderFrame` width, height, RGBA and/or floats, and index relative to f0. Encode the exact payload from that frame. Track entirely distinct hardware selection and GPU rendering. Two-pass statistics and second-pass pixels must come from the same accepted source and recipe. |
| Audio into the actual file | R/audio.rs:`mix_item`, `mix_sequence_layout`; R/mixer.rs:`mix_graph_at`; X/audio_out.rs:`AudioOut::mix_live`, `pull`; X/job.rs:`write_audio` (F-21/F-22/F-45) | Clip stream/channel selection, rate and nested mix feed the bus graph, then one planar program output folded to the requested layout with optional loudness/limiter. MixStore can supply measured PCM. Interleave with picture groups and drain timed audio separately. Recognize native split-MXF channels as channels of the mix. Validate track table and sample windows for true stems. |
| Mux and flush | X/job.rs:`open_mux`, `write_video`, `step`; X/mkv_out.rs:`MkvMux::finish`; X/mxf_out.rs:`MxfMux::finish`; X/output.rs:`Out::finish_path` (F-28/F-29) | MP4/MOV uses `Mp4Writer`, packet duration, composition offset and sync flag. MP4 uses fast-start finalization. MKV/MXF use their own muxers. Flush delayed video/audio packets and container metadata. Caption and MXF extra files are independent writes today. Capture the approved output range at packet submission and confirm with external decode. |
| Publish acknowledged bytes | E/export_tools.rs:`write_sidecar`; X/output.rs:`Out::create_path`, `write_output`; apps/filmcraft-web/src/fs.rs:`write_file`; apps/filmcraft-web/src/host.rs:`Saves::flush` (F-29/F-40) | Native path opens/truncates, or writes via reserved handle or memory sink. Web writes queue by path, then fetch bytes for host handoff. Stage the caption sidecar, principal and extra files under one receipt with file identity and bytes per part. Require acknowledgement and handle failure or uncertainty without replaying a completed handoff. |

### Alternative writers and intermediates

- **Still and CLI** · `E/keyboard.rs:export_frame` resolves Source or Program, asks the original provider
  and rejects pending media. Source calls `R/lib.rs:render_item`, so a Source still lacks the timeline
  occurrence stack. Program calls `render_sequence` with captions, then `X/still.rs:encode` and
  `Services::write_file`. PNG/TIFF support the 16-bit single-still route. The CLI
  `apps/filmcraft-cli/src/main.rs:cli_render` calls `render_at_playhead` and PNG-encodes its opaque
  over-black result by a separate writer. Both are useful controls for the main MOV proof.
- **Image sequence and GIF** · `X/run.rs:export_here` feeds numbered frames through
  `X/still_encode.rs:encode_still_with` and `X/output.rs:write_output`. GIF uses a buffered encoder,
  rounded cumulative centisecond timings and thresholded alpha. The numbered path passes the byte plane
  `Pipeline::frame(...).0`, including EXR. `X/raster.rs:exr` expands these codes with the linearization
  table. It cannot prove retained over-white float values. The image/GIF branch also lacks the stepped
  `render_batch` per-frame pending check before its writes. On a platform with pending media this is a
  source-level route to a partial image. Exercise that case in qualification.
- **Caption sidecar and standalone timed text** · `E/export_tools.rs:write_sidecar` uses the first track.
  It clips cues to the range, rebases elapsed formats and keeps sequence timecode for SCC/MCC. It writes
  before the job starts. `E/captions.rs:export` and `E/transcript_export/mod.rs:export` are distinct
  document writers. Proof must compare the final style glyph bounds on burned picture separately from
  timed sidecar cue boundaries. Standalone interchange passes through the typed interchange or AAF/OMF
  writer at F-42.
- **Audio-only** · `X/run.rs:export_here` streams WAV, AIFF and FLAC via `AudioOut` and `Out`; AAC/MP3
  delegate to `X/aac_out.rs:export` and `X/mp3_out.rs:export`. `X/audio_out.rs:measure` can write a private
  `X/mix_store.rs:MixStore` for the measured range and read it for later passes. This is job-scoped PCM.
  It cannot supply a separately authorized program/stem feed or persist a recipe checkpoint for PR102.
- **Rendered previews** · `E/previews.rs:render` exports original media to ProRes `.part` paths, then
  renames completed segments into the preview store with captions excluded. `U/frames.rs:preview_frame`
  and its render/plan callers can decode those assets and display live captions. Normal media delivery
  uses `spawn_export`'s own provider and plan. There is no preview-store input in that path. A new plug-in
  layer must be present when building previews too, with valid dependency hashes for old ones.
- **Proxies and trimmed copies** · `E/proxies.rs:transcode_with_file` creates a synthetic source-only
  sequence with its own dimensions/PAR and range and calls `X/run.rs:export`.
  `E/proxies.rs:reserve_unique_path` reserves names and `attach_checked` checks adoption.
  `E/project_manager.rs:used_ranges` collects source use, while `execute` copies whole media or calls
  the trim transcode, remaps the copy and publishes project bytes. This gives useful mechanics for
  private artifacts and guarded adoption. PR082 needs dependency-safe packet preservation. PR102 needs
  authorized staging of the approved timeline render across two encoders, content receipts and fresh
  permission on resume.

### Cache and wrong-plane controls

| Boundary | Source fact and planned check |
|---|---|
| Input provider and decoder | `E/media_pool.rs:media_key`, `picture_key`, `PoolProvider::source` key native sources and job copies. `crates/codecs/src/gop.rs:GopCache::frame` handles presentation lookup/cache. `M/sequence.rs:video_frame` searches earlier or later images if the chosen frame fails. Make strict calls expose exact sample, rendition, decode mode, dimensions, interpretation, orientation and any substitution. Test a removed source bracket, a same-size replacement and a missing image-sequence member. |
| Native temporal or prepared state | `R/vfx.rs:ItemEnv::frame` replays a subset of the prefix and excludes temporal effects, while `track` takes a positional index. `R/vfx/temporal.rs:stored_stabilizer_path` has its own prepared state. Keep clip/track identity, prefix and upstream history, actual reads, processed mask semantics and grant/digest generation in the plug-in key. Change a hidden reference alone and reject the prior result. |
| Display-only stores | U/frames.rs:`FrameKey`, `schedule_playback`, `nearest_plan`, E/previews.rs:`frame` and R/preview.rs:`hash_source` separate live worker plans and flattened disk previews. Reuse only after validating complete binding generations. Warm, draft or nearest frames cannot settle final coverage. Compare display with camera angle changed, revoked view and audio-only updates. |
| GPU textures and scratch buffers | `G/lib.rs:upload` keys on first backing allocation and dimensions and the upload holds pixel data. It is a reuse key for native bytes, with device/raw16 policy outside the tuple. A new multi-plane cache must make plane identity, producer, interpretation, valid region and device generation explicit. Use identical RGB with a different alpha plane and vary output color metadata. Check float, direct byte and forced CPU separately. |
| Output state | `X/job.rs:render_batch`, `step` and `encode_batch` stage render-ahead and packet/audio queues. `X/audio_out.rs:mix` can reuse staged PCM or remix on store read error. Resume only under the same recipe, clocks and source/policy epochs. A pending or discarded picture/audio block must not advance acknowledged output. Check tail packet, loss of device during readback, two writes to one web path and interrupted multi-file output. |

### First proof fixture (hypothesis)

1. Use a short project with two occurrences of one locally authored impulse-and-stripe source. Apply the
   same glow package and digest as the EffectCraft proof to the second occurrence only. Include an animated
   radius, a downstream native grade and a distinct subtitle/transparent patch. Record package, placement,
   sequence, source-presentation and native profile stamps. Save/reopen with that package, then export.
2. Force CPU export into a supported fixed-profile ProRes MOV first. Export at two distinct strengths
   to the same controlled destination, each with its own receipt. Deliberately offer the first completed
   movie as the second proof and require failure even if the file and frame count look valid. For each
   output frame compare the submitted encoder buffer with a same-format control. Independently decode the closed movie and check
   the halo in the selected occurrence, the unchanged sibling, temporal phase, audio sample placement
   and end-of-file. A gain-zero/disabled control must lose only the intended glow. For alpha, use a profile
   which actually preserves alpha and inspect decoded coverage.
3. Repeat with CPU-prepared layers consumed by the device compositor and exercise direct RGBA8 using
   an eligible opaque 8-bit export. Prove which route actually ran at the writer. Before submission,
   invalidate the binding by trimming or revocation and require no new visible output. During processing,
   fail a required tile, remove a bracket and simulate device loss. A qualified rerender from the same
   resolved plan can complete; a changed or incomplete result must fail. Exercise one PNG sequence,
   one Source/Program still pair and one interrupted caption-sidecar bundle as separate sink proofs.
4. For the audio clock, include the [five-frame 30000/1001 at 48 kHz control](../../video/media.md#what-the-writer-receives)
   with interior impulses and swapped-cue negative. Use an alpha-preserving profile for the RGBA test
   and a separate HDR profile for over-white float. The file's actual track table is required for PR085.

## Design/source discrepancies

1. **Export stage and text ordering.** The plan puts caption burn after the proposed export stage and labels
   it between sequence render and output placement. The current CPU `R/lib.rs:seq_canvas` and GPU
   `R/plan.rs:plan_frame` can already add captions. `X/pipeline.rs:frame` may bypass `finish` entirely.
   Split the native picture and caption stages deliberately before attaching an export processor.
   [FilmCraft §§2.1 and 4](../../apps/filmcraft.md#picture-stages)
2. **Stable placements and present unknown effects.** Ordered stable placements, state repair and explicit
   failure are required. `P/track.rs:has_standard_effects`, `R/plan.rs:gpu_chain` and
   `R/lib.rs:item_layer_ex` filter by `EffectInstance::def()`; a definition-less placement can disappear
   from both routing and effect execution. Native save through `crates/format/src/lib.rs:encode_with_view`
   serializes the typed document. F-31 is the place to implement preservation and old-reader refusal.
   [Placement record](../../persistence.md#2-the-placement-record) · [Copy, drag and transfer](../../persistence.md#11-copy-drag-and-transfer)
3. **Authorized, complete frames.** The intended contract distinguishes empty, missing, pending and denied
   input. In `R/lib.rs:seq_canvas`, failed/disabled transition sides can become blank; `media_image` can
   keep the first picture when interpolation cannot get the second. `M/sequence.rs:video_frame` can substitute
   an earlier or later member. Native `crates/edit/src/transitions.rs:set_span` constrains sequence geometry
   and locks. It supplies no proof of separately readable presentation brackets at either handle.
   [Adapter failure contract](../../adapter.md#56-cancellation-and-failure)
4. **Peer and history projection.** The plan lists `layers@1` among FilmCraft offers and later describes
   scoped clip/track binding. The published shared shape takes a layer reference and the implementation
   at `R/vfx.rs:ItemEnv::track` takes a track position. Even the existing `ItemEnv::frame` excludes temporal
   predecessors. PR049/057/063 need typed clip/track and clock, scope and stage rather than repurposed
   indices. PR072's displayed comparison has a separate authority model.
   [Offer](../../apps/filmcraft.md#22-extension-offers) · [Peer binding gap](../../video/changes.md#bind-an-image-without-pretending-every-document-has-layers)
5. **Project undo and writer settlement.** `E/lib.rs:edit_group` checkpoints project/state/history.
   `E/export_tools.rs:write_sidecar` writes before `spawn_export` has started the encoder, and
   `X/output.rs:Out::create_path` can open/truncate the primary path. These paths cannot serve as a
   reversible publishing transaction. On web, `apps/filmcraft-web/src/host.rs:Saves::flush` reads
   the current bytes of a queued path and logs declined handoff. Two queued writes to one name could
   both submit the last bytes. The API 4 intent requires immutable staged bytes and reconciled receipts.
   [Output authority](../../permissions.md#output) · [FilmCraft delivery coverage](../../apps/filmcraft.md#monitor-preview-and-delivery-coverage)
6. **Scope vs. structure of ordered edits.** The draft contract must resolve the whole linked/synced
   write set before publication. `crates/edit/src/lib.rs:extract` takes a chosen track list and skips
   locked tracks during the native operation. `E/lib.rs:edit` supplies undo but does not establish
   ex ante authorization. For PR017, collect and validate indirect cue, track and link effects and reject
   before any partial ripple. PR003 additionally needs compositing and audio proof for an inverse nest.
   [Reviewed ripple](../../video/pr-editing.md#a-reviewable-ripple)
7. **Media format identity.** `X/job.rs:open_mux` builds one program audio track for MP4/MOV and
   `X/mxf_out.rs:MxfMux::write_audio` can split its mix channels. Neither implies independent stems.
   The native trimmed copy at `E/project_manager.rs:execute` re-encodes; the numbered EXR writer at
   `X/raster.rs:exr` takes RGBA8 despite a float container. Format names, track counts and encoded file
   existence alone therefore miss the required pixel/audio/packet semantics.
   [Media writer requirements](../../video/media.md#what-the-writer-receives)

## Ranked host changes

Count distinct join IDs with at least one referenced seam. Rank by supported-on-paper plus partial cases,
then by all touched cases. Blocked and host-only rows remain visible in the second number. Counts overlap.
Each number measures dependency coverage for the feature-specific seams recorded in the join. An individual
change does not make that many complete plug-ins. The common installation, approval, versioned placement
and writer gates still apply to every relevant route. In particular, the row count for persistence reflects
explicitly recorded feature-specific persistence seams, beyond the shared baseline gate for every placement.

| Rank | Host change | Seam IDs | Supported/partial | All |
|---:|---|---|---:|---:|
| 1 | Carry validated frames and samples to actual writers and settle all deliverables together | F-26 F-27 F-28 F-29 F-30 F-40 F-43 F-45 | 66 | 68 |
| 2 | Resolve occurrence, effect and presentation clocks with exact temporal inputs | F-03 F-15 | 46 | 52 |
| 3 | Add ordered pre-Motion processing and common CPU/GPU dispatch | F-11 F-12 | 38 | 38 |
| 4 | Project stable scoped targets and commit native drafts atomically | F-02 F-05 | 37 | 43 |
| 5 | Version source, dependency, monitor and preview cache identity | F-23 F-24 F-25 | 34 | 43 |
| 6 | Bind controls, keys, focused tools and private previews | F-10 F-33 F-34 | 28 | 32 |
| 7 | Preserve plane roles, association, color domains and transfer | F-16 | 25 | 25 |
| 8 | Run bounded analysis Jobs and adopt validated prepared data | F-20 F-35 | 24 | 24 |
| 9 | Preflight cuts, nest edits and synchronization | F-06 F-07 F-08 F-13 F-14 | 19 | 19 |
| 10 | Align live/offline audio feeds, timing and state | F-21 F-22 F-45 F-46 | 18 | 20 |

Explicit placement and save/recovery seams F-04/F-31/F-32 touch 18 supported/partial IDs out of 18.
They tie audio on the primary score, and have to land before the first save/reopen proof despite
their lower secondary score. Graphics/captions F-18/F-19 touch 16 of 16. Local providers, proxy/relink
and catalogue seams F-36/F-37/F-38/F-39/F-44 touch 15 of 28, with many cloud-dependent cases closed by
permission policy. Do not open those policy boundaries to improve the counts.

## Uncertainty

The native writer branching and definition anchors were checked by source. Actual codec flushing,
numeric CPU/GPU agreement, device loss, source version changes, live audio deadlines, old-file recovery,
browser acknowledgment and sidecar bundle durability remain qualification work. The matrix assumes
the current API 4 proposals, including chained staged exports and the typed timeline drafts. The kit
and host pins do not implement those proposals. No `probe-old` claims or measurements are used here.
