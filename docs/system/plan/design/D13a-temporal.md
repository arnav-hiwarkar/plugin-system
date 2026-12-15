# D13a · Temporal and occurrence resolver

**15 December 2026 · Astra 6.3 High, task A2 part 2, recorded by Fable as delivered.** Absolute local paths became
repository-relative paths; nothing else changed. Reviewed against home `f9e15667ebd7`, EffectCraft `212e73e0a0af`,
FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit `7c9c70be34e1`. No software ran and nothing was measured.
Fable spot-checked two claims at source (the FilmCraft `source_time_at` comment and the entitlement files) and
accepts this as the working design for [merge item M2](D03-merge.md). It is not independently reviewed yet. Back
to the [queue](QUEUE.md).

---

**Proposal.** Extend the existing `Need` and `TemporalHost` contracts. Keep the common engine independent of
native object types.

```rust
enum Sample {
    Current,
    LocalFrame(i32),
    SourceOrdinal(i32),
    SourceTime(RationalTime),
    Anchor(RationalTime),
}

enum Stage {
    Source,
    Masked,
    BeforePlacement,
    PeerContent,
}

enum Edge { Require, RepeatBoundary, Transparent }

struct Need {
    port: PortId,
    sample: Sample,
    stage: Stage,
    edge: Edge,
    region: Region,
    planes: PlaneSet,
}

struct Occurrence {
    document: DocumentId,
    revision: Revision,
    path: Vec<OccurrenceId>,
    placement: PlacementId,
    port: PortId,
}

struct Clocks {
    sequence: ExactTime,
    local: ExactTime,
    parameter: ExactTime,
    source: Option<ExactTime>,
}

struct Picture {
    rendition: RenditionId,
    index_revision: Digest,
    ordinal: u64,
    pts: ExactTime,
    duration: ExactTime,
    content: Digest,
}

enum Support {
    Still(PlaneId),
    Exact(Picture),
    Bracket(Picture, Picture, Ratio),
    Mix(Vec<(Picture, Weight)>, BlendMethod),
    Upstream(NodeId),
    Empty(EmptyReason),
}

struct ResolvedInput {
    occurrence: Occurrence,
    clocks: Clocks,
    stage: Stage,
    support: Support,
    prefix: Digest,
    geometry: Grid,
    layout: Layout,
    authority: ScopeStamp,
}

trait TemporalHost {
    fn capture(&self, use_: Use) -> Result<Snapshot>;
    fn resolve(&self, s: &Snapshot, n: &Need)
        -> Result<ReadyOrPending<ResolvedInput>>;
    fn acquire(&self, r: &ResolvedInput, budget: Reservation)
        -> Result<ReadLease>;
}
```

`ExactTime` carries clock identity and a checked rational value. The editor captures immutable native state and
constructs support. The kit validates the requested port, reach, stage, grant, graph and resource reservation.
Workers borrow read-only leases. Guest code receives projected clocks, bounded metadata and declared inputs only.
Pending work retains the original deadline. Revalidate before use and publication.

## Sampling rules

1. `Current` means the placement's normal upstream input at this presentation sample, including native
   interpolation.
2. `LocalFrame(k)` moves by k frames on the **containing composition or sequence clock**, preserving subframe
   phase. Re-evaluate the occurrence there, including its parameter clock and entire permitted prefix.
3. `SourceOrdinal(k)` moves k positions in increasing presentation order from the picture containing the mapped
   source instant. Zero selects that single picture. Reverse playback never reverses ordinal numbering.
4. `SourceTime(t)` takes an absolute instant on the admitted source clock. Resolve exact hits or strict
   presentation brackets, retaining rational weight. No second retime.
5. `Anchor(t)` requires an exact authorized source picture anywhere in the admitted clip. No implicit
   interpolation.

Source bases initially bind `Source` only. A held or repeated source picture has no unique inverse presentation
instant for animated masks or effects. A source-based denoiser requiring a processed prefix needs a separately
declared projection or refusal.

Resolve D131's host map and declared picture map once per local request. Preserve exact native values before D53
projection to 705,600,000 ticks/s, nearest even. Both video editors use 254,016,000,000 native ticks/s. Distinct
requests can alias after projection. Retain opaque exact identities or refuse ambiguous public reads.

## Native owners

**FilmCraft.** `TrackItem` (`crates/project/src/track.rs:194`) supplies `source_time_at`, `moving_source_time_at`
and `effect_time_at`. Reverse subtracts one native tick from the mirrored boundary. A hold freezes
`source_time_at`, while `effect_time_at` advances unless `hold_filters`. `video_source_time`
(`crates/render/src/lib.rs:726`) floors reversed non-held requests to nominal media frames. Preserve that decode
adaptation separately from the requested instant.

`base_layer`, `media_frame`, `media_image`, `interpolation_blend` and `item_layer_ex` supply native presentation
and stack behavior. Replace silent interpolation fallback for strict reads. `base_layer` descends through
`render_seq` or `render_seq_tracks` at source time with angle and captions.

**Speed-ramp gap.** `time_remap.speed` (`crates/project/src/effect.rs:409`) exists. `source_time_at` explicitly
ignores its keys. No corresponding ramp integral was found in the render path. Withhold animated ramps until one
native piecewise map integrates speed from a declared origin, defines reverse and hold composition and drives
preview and export identically.

**Variable-rate gap.** `MediaSource::video_frame` (`crates/media/src/lib.rs:264`) returns a displayed frame.
`VideoFrame.pts` is informational. MP4 `sample_at` (`crates/codecs/src/mp4.rs:559`) handles presentation order
and edit offset. `AnimatedSource` (`crates/media/src/animated.rs:271`) exposes frame starts. Add a common immutable
presentation index and exact decode receipt. Never derive variable-rate ordinals from nominal rate.

**EffectCraft.** `Layer::layer_time` and `comp_time` (`crates/project/src/layer.rs:715`) own stretch.
`EvalCtx::source_time` and `nested_time` (`crates/render/src/eval.rs:144`) apply time remap, protected regions
and preserved nested frame rate. `EvalCtx::value_at_layer_time` preserves precise key evaluation.

`Renderer::source_with` (`crates/render/src/pipeline.rs:982`) selects nested composition, overrides, proxies and
blending. `frame_position`, `blend_spans`, `mix_window`, `blend_frames` (`crates/render/src/frames.rs:79`) cover
paired and up-to-16-picture support. Record every contributor and method. `mixed_span_frame` currently skips bad
contributors and renormalizes. Strict evaluation must refuse instead.

`Renderer::layer_input` and `whole_layer_input` supply prefixes. `FootageSource::frame_with` needs the same
indexed receipt extension as FilmCraft.

**PhotoCraft.** No temporal plugin offer initially. `Timeline` and `VideoData` (`crates/doc/src/video.rs:26`)
provide indexed document frames. `store`, `sync`, `render_video_with`
(`crates/engine-core/src/cmd/video_cmds.rs:49`) establish displayed edits, original or altered choice and end
holds. A future `LocalFrame` resolves against a private stored snapshot and document index. Offer `SourceOrdinal`
only for an explicitly bound stored frame stack. No original variable-rate clock survives here.

The video command header's persistence warning is stale. `video_m` and `video`
(`crates/format/src/convert.rs:116`) serialize both stacks, with a round-trip test
(`crates/format/tests/it/roundtrip.rs:1226`) present but unexecuted in this review.

## Edges, prefixes and cache

- Require half-open occurrence support and explicit transition handles. Repeat or transparent only at a declared
  legal boundary. Missing decode, denied access, excluded gaps and ambiguous timestamps never become legal edges.
  Preserve 32 local samples within ±10 seconds and four anchors. Charge distinct resolved contributors.
- Replace FilmCraft's `ItemEnv::frame` (`crates/render/src/vfx.rs:122`), which skips earlier temporal effects and
  reuses current timecode. Build dependencies indexed by occurrence, stack position and requested sample.
  Recompute earlier effects recursively with their own clocks. Reject cycles, more than 256 transitive needs or
  depth above eight. Use D130 replay for genuine feedback.
- Include nested occurrence path, instance overrides, angle, source and proxy generation, edit and map revision,
  exact clocks, ordered support, weights, field and shutter, stage, prefix dependencies, parameter bits, masks,
  package, entry and version, grant generation, plan, seed, layout and profile, grid and region, quality, backend
  and implementation revision in identity. PhotoCraft needs tile revisions because `VideoData::eq` compares shape.
  FilmCraft `proxy_in_use` (`crates/engine/src/media_pool.rs:317`) and EffectCraft `proxy_for` select distinct
  renditions.
- Recheck disk previews, direct GPU writers and cached leases. A proxy cannot satisfy an original-media request.
  Hold input leases through last reader, device work through fences and output through writer consumption.

## Five-frame UHD memory

**Calculated scenario, no measurements.** One 3840 × 2160 RGBA32F plane is 126.5625 MiB. RGBA16F is 63.28125 MiB.
Five distinct inputs plus private output require 759.375 MiB or 379.6875 MiB respectively. Half storage requires
a qualified precision profile.

| Schedule | Peak image backing, RGBA32F |
|---|---:|
| CPU graph, five resident inputs, output, two reusable 256² intermediates | 761.375 MiB |
| One resident five-texture shader, distinct output | 759.375 MiB device |
| Cold shader with six host planes, six device planes and one reusable transfer plane simultaneously retained | 1,645.3125 MiB combined |
| Custom Wasm, six host planes and one direct-staged worker with eight-pixel halo | 766.0195 MiB |

Custom payload equals `16 × (5 × 272² + 256²)` = 6,967,296 bytes. Add 6.6445 MiB per further simultaneous worker,
plus any runner staging copy. Whole-frame guest duplication reaches 1,518.75 MiB before runtime overhead and
exceeds default span and call limits.

Reserve actual instance maxima, scratch, decoder surfaces, prefix expansion, retained caches, validation, transfer
and retiring work separately. Six cold half textures already exceed the 256 MiB default device allocation
allowance. A five-tap shader needs 41,472,000 input visits. A direct five-frame 3×3 gather needs 373,248,000,
exceeding 268,435,456. Tiling cannot reset this limit. Preserve arithmetic order when choosing another lowering.

Release intermediates after their last consumer. Reduce concurrency, reuse retired backing, tile where
equivalent, then defer or refuse before submission.

## Discriminating fixtures

- **EffectCraft.** Nest the same 25 fps composition twice with different overrides, 200% stretch and
  frame-labelled pixels. At outer frame five expect nested position 2.5, or frame two with preserved rate. Add a
  masked peer whose raw red pixel is hidden. An off-time source-only read must retain red. A collapsed stage
  returns transparent.
- **FilmCraft.** Use presentation times in milliseconds `[0,30,75,100,155,205,255,315,355,425,475]`, 25 fps, a
  240 ms occurrence, reverse 2×, source-in zero. At 120 ms, sampling without interpolation, local offsets −2…2
  yield `[355,315,205,155,75]`. Source ordinals yield `[100,155,205,255,315]`. An earlier one-frame maximum echo
  over increasing labels changes the local vector to `[475,355,315,205,155]`. Repeat held at 205 with animated
  gain and both filter-hold settings. Compare shuffled seek, warm playback and decoded export.
- **PhotoCraft.** Paint frame two of five without moving the playhead. Switch original and altered display, export
  and reopen. The altered frame alone changes. An unstored snapshot loses paint, and a shape-only cache repeats
  stale pixels. A temporal entry must currently report unavailable.

## Objections Astra raised with this design

**A2-O1: peer stage fidelity.** `RenderHost::layer_input` (`crates/effects/src/plugin.rs:665`) collapses Source and
Masks on off-time reads. `FxHost::layer_at` (`crates/render/src/fx_host.rs:170`) supplies masked peer pixels for
that branch. Withdraw after Source, Masked and PeerContent independently survive current and neighbouring reads
under stretch.

**A2-O2: actual decoded identity.** A requested timestamp alone cannot establish the delivered picture. Withdraw
after an indexed source binds actual decoded identity through cache and writer, and rejects an intentionally
substituted earlier frame with otherwise valid dimensions.

A1-O2 remains open pending the resolver fixtures. A1-O3 remains open pending D13c and sealed adoption.

## Unavailable under this design, and why

Unqualified speed ramps (no native ramp integral). Source-clock reads of a processed prefix (no unique inverse
instant under a hold). Ambiguous variable-rate timestamps (no presentation index yet). Inaccessible backdrop
history. Layered recomposition that isolation cannot reproduce. Generation that needs an external service.
