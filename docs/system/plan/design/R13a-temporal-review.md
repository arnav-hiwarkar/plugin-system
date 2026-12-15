# R13a · Independent review of the temporal resolver

> **Integrator note (Fable, 15 December 2026).** Task RT13a (Sol 6.2 High, Archbox), written 07:20 UTC. Independent
> review of [D13a](D13a-temporal.md): 4 partial citation mismatches of 18; reduce five read bases to three with policy
> on the port. Checked on receipt: no private paths, line lengths, links. Astra keeps five bases in [D25](D25-cross-
> contract-decisions.md); the disagreement is settled in D13a revision 2, running. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task RT13a · design 946c1c9 · EffectCraft 212e73e0a0af · FilmCraft 9a5b06ca4b9f · PhotoCraft
f488dbacd4bb · independent review, not a lead position; source reading and arithmetic only.

**Revise the contract and fixtures. Block strict off-time delivery at these pins.** Use three bases with stage, space,
edge and exact/bracket policies on the port. Keep the peer-stage and decoded-identity objections open.

Sample values, counts, ratios, limits and byte totals are arithmetic. Editor outcomes are source deductions under the
stated fixture assumptions. EC, FC and PC abbreviate the apps above. Fixture times are milliseconds unless stated.

## Citation check

**Arithmetic count.** 18 file:line citations, four partial mismatches, fourteen matches. A citation that opens the
relevant contiguous function group or trait counts as a match. All four corrections preserve the broader claim.

| Chapter line | Cited location and mismatch |
|---|---|
| 140 | FC animated.rs:271 is frame_count. Cite frame_start for frame starts. |
| 155 | PC video.rs:26 is VideoData. Timeline has its own declaration. |
| 157 | PC video_cmds.rs:49 is sync. Store and the writer have separate entry points. |
| 162 | PC convert.rs:116 is video_m (save). Loader::video (load) is elsewhere in that file. |

- plugins-filmcraft/crates/media/src/animated.rs:271 and plugins-filmcraft/crates/media/src/animated.rs:276
- plugins-photocraft/crates/doc/src/video.rs:26 and plugins-photocraft/crates/doc/src/video.rs:63
- plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:49,
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:73,
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687
- plugins-photocraft/crates/format/src/convert.rs:116 and plugins-photocraft/crates/format/src/convert.rs:382

Verified matches in chapter order.

- FilmCraft mapping and remap intrinsic. plugins-filmcraft/crates/project/src/track.rs:194,
  plugins-filmcraft/crates/render/src/lib.rs:726, plugins-filmcraft/crates/project/src/effect.rs:409
- FilmCraft media and demux owners. plugins-filmcraft/crates/media/src/lib.rs:264,
  plugins-filmcraft/crates/codecs/src/mp4.rs:559
- EffectCraft stretch, evaluation, source and blend owners. plugins-effectcraft/crates/project/src/layer.rs:715,
  plugins-effectcraft/crates/render/src/eval.rs:144, plugins-effectcraft/crates/render/src/pipeline.rs:982,
  plugins-effectcraft/crates/render/src/frames.rs:79
- PhotoCraft persisted-stack test. It installs equal original and altered pixels, so it cannot detect an
  original/altered stack swap. The command header's persistence warning is stale.
  plugins-photocraft/crates/format/tests/it/roundtrip.rs:1226,
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:4
- FilmCraft off-time prefix and proxy selection. plugins-filmcraft/crates/render/src/vfx.rs:122,
  plugins-filmcraft/crates/engine/src/media_pool.rs:317
- EffectCraft off-time peer stage collapse. plugins-effectcraft/crates/effects/src/plugin.rs:665,
  plugins-effectcraft/crates/render/src/fx_host.rs:170

## Native owners and rule status

**T** means already true. **Δ** means true after the named change. **X** means contradicted by today's closest native
path. **None** means no current owner. The matrix points to the functions below.

| D13a type/rule and named change | EC | FC | PC |
|---|---|---|---|
| Need, PortId, Stage, Edge, reach. Add typed ports and caps | Peer Δ | Neighbour Δ | Filter Δ |
| Occurrence, revision, path, placement. Seal full instance path | Nest Δ | Nest Δ | Store Δ |
| Clocks, native source/parameter separation | Clock T | Clock T | Timeline T (index) |
| ExactTime. Keep clock ID, exact times and checked projection | Clock Δ | Clock Δ | Timeline Δ |
| Current, local upstream with native interpolation | Prefix T | Picture T | Filter T (still) |
| LocalFrame, phase and entire prefix at target. Add exact prefix reads | Self Δ | Neighbour X | Store Δ |
| SourceOrdinal. Add containing-picture centre and presentation index | Demux Δ | Demux Δ | Store Δ |
| SourceTime. Add strict exact/bracket, rational weights, no second map | Media X | Demux X | none |
| Anchor. Add exact hit and ticket-wide authorized reach | Media X | Demux X | none |
| Source-only bases. Enforce domain and refuse unbound inverse | Peer Δ | Picture Δ | none |
| Native reverse/hold and legacy reverse nominal adaptation | Clock T | Clock/Picture T | none |
| FC speed keys inert, EC remap property evaluates source time | Clock T | Clock T (gap) | none |
| Picture. Identify rendition/index revision, ordinal, duration, content | Demux/Media Δ | Demux/GOP Δ | Store Δ |
| Support::Still, bound pixel backing | Source T | Picture T | Filter T |
| Support::Exact/Bracket/Mix. Seal ordered actual IDs, weights and method | Blend Δ | Picture Δ | none |
| Strict interpolation refuses missing/wrong contributor | Blend X | Picture X | none |
| Support::Upstream. Qualify dependency by occurrence/time | Nest/Prefix Δ | Nest/Neighbour Δ | none |
| Support::Empty. Separate legal empty from failed resolution | Media/Peer X | Demux X | Store X |
| Source, raw managed read before masks, stack and placement | Source/Peer X (off-time) | Picture Δ | Filter Δ |
| Masked. Name mask cut and pixel space | Mask/Peer X (off-time) | Mask Δ | none |
| BeforePlacement. Bind the stack stop and pixel space | Prefix T (self) | Neighbour X (off-time) | Filter Δ |
| PeerContent. Use the exact requested-time grid and cut | Peer X (off-time) | Peer Δ | none |
| Normal half-open occurrence visibility | Range T | Range T | Timeline T (index) |
| Half-open reads, explicitly scoped transition handles | Self/Peer X | Range/Neighbour X | Store X |
| Require/RepeatBoundary/Transparent at declared edges only | Media X | Demux X | Store X |
| Refuse missing, ambiguous, excluded or denied inputs before padding | Media Δ | GOP Δ | Store Δ |
| Reach/count caps and distinct contributor charges. Add ticket admission | none | none | none |
| Sample/stack prefix closure, cycle/depth/transitive caps. Add DAG | Prefix Δ | Neighbour Δ | none |
| Genuine feedback. Add separate checkpointed replay | none | none | none |
| ResolvedInput. Join Support, prefix, clocks, grid/layout and grant | Prefix/Peer Δ | Picture/Peer Δ | Store/Filter Δ |
| Region/planes/grid/layout. Seal selected view and provenance | Source/Media Δ | Picture/GPU Δ | Filter Δ |
| TemporalHost::capture. Seal state, grant, route and deadline | Capture Δ | Capture Δ | Store Δ |
| TemporalHost::resolve. Validate graph and keep deadline in ReadyOrPending | none | none | none |
| TemporalHost::acquire. Add reservation and proof-bearing read lease | none | none | none |
| Read-only worker projections and hit/insert/submit/publish checks | none | none | none |
| Full cache identity. Seal contributors, route, field, shutter, authority | Prefix/Media Δ | GOP/GPU Δ | Store Δ |
| Original/proxy isolation. Stamp rendition and verify actual delivery | Proxy Δ | Proxy Δ | Store Δ (stack) |
| Disk/GPU/writer checks and lease lifetime through fences and handoff | Writer/GPU Δ | Writer/GPU Δ | Writer Δ |
| Persist both video stacks | none | none | Writer T |
| Identify edited pixels by tile generation independently of shape | none | none | Store Δ |
| Initial PC temporal refusal | none | none | Filter T |

**EC owner citations**

- Capture: export Cx::new clones the project. plugins-effectcraft/crates/export/src/pipeline.rs:378
- Clock/Nest — EvalCtx::at, source_time, nested_time and value_at_layer_time, Renderer::source_with wakes the child with
  Essential Property overrides. plugins-effectcraft/crates/render/src/eval.rs:59,
  plugins-effectcraft/crates/render/src/eval.rs:100, plugins-effectcraft/crates/render/src/eval.rs:144,
  plugins-effectcraft/crates/render/src/eval.rs:162, plugins-effectcraft/crates/render/src/pipeline.rs:1000
- Range — Layer::is_active_at and Comp::covers. plugins-effectcraft/crates/project/src/layer.rs:703,
  plugins-effectcraft/crates/project/src/comp.rs:214
- Self/Peer — FxHost::self_at, layer, layer_masks, layer_at and pixels. Legacy RenderHost::layer_input selects the
  branch and fits the buffer to the caller. plugins-effectcraft/crates/render/src/fx_host.rs:22,
  plugins-effectcraft/crates/render/src/fx_host.rs:70, plugins-effectcraft/crates/render/src/fx_host.rs:89,
  plugins-effectcraft/crates/render/src/fx_host.rs:112, plugins-effectcraft/crates/render/src/fx_host.rs:170,
  plugins-effectcraft/crates/effects/src/plugin.rs:665
- Source/Mask/Prefix: layer_source, masked_source, effect_source, content_buf and whole_layer_input.
  plugins-effectcraft/crates/render/src/pipeline.rs:1465, plugins-effectcraft/crates/render/src/pipeline.rs:1490,
  plugins-effectcraft/crates/render/src/pipeline.rs:1605, plugins-effectcraft/crates/render/src/pipeline.rs:1641,
  plugins-effectcraft/crates/render/src/pipeline.rs:1708
- Blend/Proxy: footage_frame_in, footage_frame_raw, mixed_span_frame and proxy_for.
  plugins-effectcraft/crates/render/src/pipeline.rs:1336, plugins-effectcraft/crates/render/src/pipeline.rs:1369,
  plugins-effectcraft/crates/render/src/pipeline.rs:1418, plugins-effectcraft/crates/render/src/pipeline.rs:1094
- Media/Demux — MediaPool::frame_with, Inner::locate and decode_media, ContainerFile::target_sample.
  plugins-effectcraft/crates/media/src/pool.rs:1351, plugins-effectcraft/crates/media/src/pool.rs:1851,
  plugins-effectcraft/crates/media/src/pool.rs:2007, plugins-effectcraft/crates/media/src/craft_source.rs:293
- GPU/Writer — Pictures::get, Cx::yuv420_frame route and encode_yuv420 call.
  plugins-effectcraft/crates/gpu/src/upload.rs:66, plugins-effectcraft/crates/export/src/pipeline.rs:889,
  plugins-effectcraft/crates/export/src/encode.rs:386

**FC owner citations**

- Capture/Proxy: spawn_export binds project and private full-res provider. MediaPool::resolve and
  ProxySource::video_frame select/serve the preview rendition. plugins-filmcraft/crates/engine/src/export_tools.rs:568,
  plugins-filmcraft/crates/engine/src/media_pool.rs:855, plugins-filmcraft/crates/engine/src/media_pool.rs:1491
- Clock/Range — TrackItem::source_time_at, effect_time_at, moving_source_time_at, Track::item_at and seq_canvas
  transition branch. plugins-filmcraft/crates/project/src/track.rs:194,
  plugins-filmcraft/crates/project/src/track.rs:202, plugins-filmcraft/crates/project/src/track.rs:210,
  plugins-filmcraft/crates/project/src/track.rs:352, plugins-filmcraft/crates/render/src/lib.rs:263
- Nest/Picture: base_layer, media_frame, video_source_time, media_image and interpolation_blend.
  plugins-filmcraft/crates/render/src/lib.rs:714, plugins-filmcraft/crates/render/src/lib.rs:726,
  plugins-filmcraft/crates/render/src/lib.rs:744, plugins-filmcraft/crates/render/src/lib.rs:761,
  plugins-filmcraft/crates/render/src/lib.rs:830
- Neighbour/Mask/Peer — ItemEnv::frame/source_frame/track, apply_effect and item_layer_ex. Track reads are at current
  sequence time. render_clip can select a named item, but returns a placed canvas with separate opacity.
  plugins-filmcraft/crates/render/src/vfx.rs:122, plugins-filmcraft/crates/render/src/vfx.rs:149,
  plugins-filmcraft/crates/render/src/vfx.rs:153, plugins-filmcraft/crates/render/src/mask.rs:189,
  plugins-filmcraft/crates/render/src/lib.rs:598, plugins-filmcraft/crates/render/src/lib.rs:810
- Demux/GOP — Mp4Source::video_at, Mp4Video::sample_at and GopCache::frame_late_locked/decode_until.
  plugins-filmcraft/crates/codecs/src/mp4.rs:486, plugins-filmcraft/crates/codecs/src/mp4.rs:559,
  plugins-filmcraft/crates/codecs/src/gop.rs:970, plugins-filmcraft/crates/codecs/src/gop.rs:1026
- GPU/Writer: upload and export direct-byte branch, then EncoderFrame borrow.
  plugins-filmcraft/crates/gpu/src/lib.rs:639, plugins-filmcraft/crates/export/src/pipeline.rs:288,
  plugins-filmcraft/crates/export/src/job.rs:796

**PC owner citations**

- Timeline/Store — Timeline::clamp/step, VideoData::eq, store_layers and sync_layers.
  plugins-photocraft/crates/doc/src/video.rs:51, plugins-photocraft/crates/doc/src/video.rs:84,
  plugins-photocraft/crates/doc/src/video.rs:94, plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:54,
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:78
- Filter/Writer: plugin_cmds::run/apply_to_surface, render_video_with on a private document, and video_m/Loader::video.
  plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:118,
  plugins-photocraft/crates/engine-core/src/cmd/plugin_cmds.rs:164,
  plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:687, plugins-photocraft/crates/format/src/convert.rs:116,
  plugins-photocraft/crates/format/src/convert.rs:382 The raster arm accepts the displayed raster of a video layer as a
  still, line 155 rejects other content kinds. It supplies zero temporal reads. A blanket refusal to run any plug-in on
  any video layer is too broad.

The native rates are both 254,016,000,000 ticks/s. The proposed public denominator gives 360 native ticks per public
tick. Arithmetic example: native ticks 180 and 181 project to public ticks 0 and 1 with nearest-even, while 179 and 180
both project to 0. A held key at 180 gives different values in the latter pair. Preserve the exact native sample and key
coordinate in the ticket. Apply the host map and declared picture map once each. D13a needs to fix their composition
order and intermediate clock domain. plugins-effectcraft/crates/time/src/lib.rs:17,
plugins-filmcraft/crates/time/src/lib.rs:4

## Worked attacks

Stage and edge are port policy. Handle extent, clock/rendition choice and field policy are also bound to the port where
specified. PC's native controls outside the clockless case are stored-index controls, with no temporal plug-in result.
"CFR" means constant frame rate. Labelled pictures use distinct pixels.

**A · Reverse.** At 25 fps, a 240 ms FC clip at reverse 2× and source-in 0 has source starts
[0,30,75,100,155,205,255,315,355,425,475]. Ask Source-stage, Require, Local(−2…+2) at 120. D13a's exact mapped vector is
[355,315,205,155,75], and Source(−2…+2) gives [100,155,205,255,315]. With source nominal 25 fps and blending off, FC
snaps [400,320,240,160,80] minus one native tick to [360,280,200,120,40], giving [355,255,155,100,30] via unsnapped
fine-timescale MP4 lookup. With EC's equivalent decreasing source map, its nominal quarter-frame requests
[370,290,210,130,50] give [355,255,205,100,30]. PC can walk a stored stack by index only. A wrong implementation
reverses the source ordinal sign and passes forward CFR. The chapter must distinguish exact indexed sampling from
native-adapted Local(0). If the previous maximum echo is enabled, the exact prefix vector becomes [475,355,315,205,155],
FC's neighbour path skips that earlier temporal effect. See Clock, Media and Neighbour.

**B · Freeze.** At 25 fps, freeze picture labelled 80 and set prefix gain to ¼ at 80 and ¾ at 120. At 80 ask Local(+1)
on BeforePlacement/Require and Source(+1) on a separate Source/Require port. D13a gives prefix label 60 on a moving
parameter clock, or 20 when the parameter clock is held. Raw ordinal goes to picture 120, an absolute exact anchor at
120 also reads 120. EC timeRemap holds the source and leaves the layer parameter clock moving, yielding 60. FC yields 60
or 20 with Hold Filters off or on. PC holds its last stored index past stack extent, with no retime or gain clock of
this kind. A wrong implementation freezes both clocks and passes with constant gain. The same source picture admits
prefix values 20 and 60. D13a correctly requires a projection to disambiguate the inverse.

**C · EC stretch at 50% and 37.5%.** At 50%, in a 25 fps comp at 100 with phase 20, request Local(+1) on
BeforePlacement/Require. D13a maps comp 140 to layer/source 280 (frame 7 on 25 fps media). EC render at comp 140 agrees,
a legacy caller passing a layer delta of +40 instead of converting the comp target asks self_at to read at layer 240
(frame 6). FC with speed 2× maps 140 to 280, but its off-time prefix keeps the old timecode string. PC has no stretch
map. A wrong implementation advances one layer frame and passes at 100% stretch. Local phase must come from the
containing clock.

At 37.5% stretch, at comp 45 on 25 fps, ask BeforePlacement/Require Local(+1). D13a requests 85 and maps to source 226⅔,
showing 200 on 25 fps Frame Sampling. EC direct retime agrees, advancing the legacy layer input by 40 from layer 120
reads 160 instead. FC speed 8/3 maps to 226⅔ after native rounding and shows 200 with Frame Sampling. PC has no such
map. At a Hold key at layer tick 3, an EC layer-to-comp round trip of 3 × ⅜ → 1, then 1 × 8/3 → 2 by truncation reads
before the key. FxHost::param_at can read tick 3 directly. Intact phase and authorized parameter clock need separate
tests. Dropping phase from 45 yields target 80, source 213⅓ and the *same* sampled plane 200, so the pixel alone passes.
plugins-effectcraft/crates/project/src/layer.rs:593, plugins-effectcraft/crates/render/src/fx_host.rs:147

**D · Speed ramp.** With a 25 fps local clock, ask Source-stage/Require Local(+1) from 60. Speed rises linearly from 1×
to 3× over 400. The integral at 100 is 125 (picture 120 at 50 fps), multiplying the instantaneous speed by elapsed time
gives 150 (picture 140). D13a refuses the unqualified ramp. FC native speed 1× with those intrinsic keys reads 100. EC
can key source-time values (0,0), (100,125), (400,800) and reads picture 120 at the checkpoint, but linear interpolation
of those keys gives 215 at 140, versus integral 189. EC keyed source time and FC keyed speed express different data. PC
lacks either map. A wrong implementation ignores keys and passes a constant-speed control. Use Require for unsupported
ramp admission.

**E · Different-rate nest.** Parent 30 fps, child 25 fps, parent frame 6, EC stretch 200% or FC speed ½. Read Local(−1)
on the pre-mask child-picture port, Require. D13a maps 5/30 s to 1/12 s, child position 2 + 1/12. EC with preserve-rate
off evaluates 83⅓, with it on evaluates 80. Put an animated colour switch at 82. FC nests at 83⅓ without snapping to the
child's sequence grid and therefore sees the new colour. A regular-rate source inside either child could still display
frame 2 both ways. PC has no nested temporal clock. A wrong implementation snaps all nests and passes with CFR labels
alone. Bind the child occurrence and preserve-rate policy, strict decoded Source(+1) on the composite has no unique
ordinal.

**F · Variable-rate long frame.** Source begins at [0,30,150,190], with a 120 ms dwell on picture 30. At mapped 100 ask
Source(0) and Source(+1) on Source/Require, on a bracket port ask SourceAt(100). D13a gives 30 and 150, and the bracket
(30,150,7/12 later weight). It should explicitly say that bracket interpolation can occur while picture 30 still
occupies the requested instant. At 152, SourceAt brackets (150,190,1/20), but EC raw at nominal 25 fps asks 130 and
returns 30, whereas FC asks 152 and returns 150 with fine unsnapped MP4 lookup. PC may store the four images but has no
dwell timestamps. Nominal ordinal arithmetic or returning the containing frame for all bases passes uniform exact-grid
tests. Also test a declared gap instead of the long dwell, a gap must refuse rather than acquire its bracket.

**G · Before first and after last.** Three 25 fps pictures at 0,40,80 cover [0,120). On raw Source request Source(−1) at
the first and Source(+1) at the last. D13a gives Require failure, RepeatBoundary 0/80, or Transparent empties,
conditional on a declared legal endpoint. The closest direct timestamp probes at −40 and 120 clamp to 0/80 in EC's pool
and FC MP4. PC clamps an indexed timeline step and holds the last stack index. A wrong implementation clamps every
request and passes only Repeat. D13a needs an explicit distinction between media, occurrence and protected/unauthorized
edges. Make exact SourceAt reject an out-of-range clean-plate anchor before padding.

**H · Cut and handles.** A spans [0,120), B starts at 120, and A has source picture A3 at 120. At 80 ask Local(+1) on
A's BeforePlacement/Require port. D13a refuses the ordinary occurrence, returns A3 on an explicitly authorized outgoing
transition port, and does not pick B. EC normal composition now shows B, but a direct A self/source read can see A3. FC
seq_canvas selects B normally. A transition names A and B, and ItemEnv/base_layer can ask A beyond its trim even without
that authorization. PC has no clip-edge grant. A wrong implementation samples the Program canvas and passes on identical
clips. Bind handle interval and side separately from edge padding. Check A3 absent and decode of A3 failing.

**I · Remapped peer.** At comp 120 the reader has 200% stretch. The peer maps comp 80→200, 100→240 and 120→280. Ask
Local(−1) on separate Source, Masked, BeforePlacement and PeerContent ports, all Require. At comp 80, raw red survives,
a mask hides it at both 80 and 100. A prefix turns a second marker blue and the final effect turns it yellow. D13a needs
to require the declared cut at mapped 200 and the peer's grid at comp 80. The legacy EC call translating the reader by
−20 layer ms instead sends comp 100, maps peer to 240 and collapses Source/Masked. Its pixel helper takes geometry from
comp 120. FC has no peer port. Its render_clip control at 80 on a peer with source-in 40 and speed 2× maps to 200 and
returns effected/masked/Motion-placed pixels. PC has no temporal peer port. Special casing raw red while aliasing
Masked/PeerContent passes a red-only test. Move the peer transform to test grid and space separately. EC can place shape
content before effects.

**J · Feedback.** With a 25 fps constant upstream value 1 and seed 0, an accumulator's outputs at 0,40,80,120 are
1,2,3,4. At 120 ask for its own output at 80. D13a's ordinary prefix port refuses that dependency. Replay could supply 3
from a declared history port. EC self_at bounds the stack before the current effect and returns 1, and effected self via
layer_at is refused. FC ItemEnv::frame stops before the effect and returns 1. PC has no such history input. Using the
ordinary upstream result as history passes on the first recurrence with an accidentally equal seed.
BeforePlacement/Require is for the ordinary local input. History has its own seed, step bounds, reset and
missing-history policy.

**K · Five-frame edge.** At the first 25 fps picture, Local(−2…+2) requests [−80,−40,0,40,80]. D13a on a Source port
gives Require failure, Repeat [0,0,0,40,80], or Transparent [empty,empty,0,40,80]. Either successful policy charges
three distinct pictures and retains all five ordered taps. EC direct footage and FC direct off-time/frame reads return
the repeat vector. PC's native clamped steps on a stored stack can produce the same vector. A wrong implementation drops
empty taps and renormalizes. An interior-only test passes. Distinguish valid zero alpha from missing backing. Also
distinguish repeating the last complete stage from holding raw media while parameter and mask clocks advance.

**L · Clockless still.** PC has no Timeline. Ask Local(−1) from its current image and try SourceAt(0). D13a offers
neither. PC plugin_cmds::run receives the displayed surface once, and render_range treats the clockless export control
as one output at index 0. For an EC/FC still placed on a 25 fps timeline, native direct source reads can return the same
still at −40. Normal composition before the occurrence has no layer or clip. An implementation that invents a universal
clock and returns the same image at every offset passes an equality-only still test. Use a static Source port with no
temporal edge policy and reject clocked reads for it. An admitted local port on a video host has Require.
plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:790

**M · Proxy rate.** Original 25 fps at [0,40,80], proxy 12.5 fps at [0,80], with distinct labels. At mapped 70, request
an original-only Source/Require port and exact SourceAt(40). D13a requires original 40. The proxy has no anchor at 40.
EC preview shows proxy 0 and its original-only route shows 40. FC proxy presents original info and forwards the time to
the proxy. The two providers give the same labels as EC with blending off. PC original/altered stacks distinguish edits
by index and supply no temporal proxy read. Keying on stable item and requested time passes if both files carry equal
pictures. Bind rendition and timeline of that rendition, then check the actual supplied picture. Do not apply original
ordinals or source durations to the proxy.

**N · Fields and pulldown.** Source 25 fps upper-first, output clock 50 fps. Ask Local(+1) from 0 on Source/Require, and
ask raw Source(+1) from the same origin. EC separate fields reads lower rows of coded picture 0 at 20. FC stores clip
field options. Its MP4 frame-sampling path returns the woven coded picture 0. PC has whole stored surfaces. D13a lists
field in the key and leaves the Source(+1) unit (coded picture or field) undefined. For EC upper-first 30 fps export
with WWSSW pulldown, output frame 2 uses film frames 1 and 2 at 41⅔ and 83⅓. It has two distinct evaluation contexts.
D13a leaves the Local step and contributor identity at this route undefined. Taking the next coded frame or one field
for both passes a progressive chart. Bind field/cadence domain and stage space, or refuse exact field reads. Export must
identify each field and its ordered support. plugins-effectcraft/crates/project/src/render_queue.rs:170,
plugins-effectcraft/crates/project/src/render_queue.rs:392,
plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:159

## Bases, stage and edge

Merge Current into Local(0) on the native upstream port, with identical interpolation, clock, prefix and layout,
including legal subframe phase. With native frame blending enabled at 60 on 25 fps media, both can blend 40 and 80 at
equal weight while Source(0) gives 40. Reverse and freeze also distinguish Source(k) from Local(k). Use SourceAt(t) on
either a strict-bracket or an exact-hit port. In F a bracket port reads SourceAt(100) with weights 5/12 and 7/12. An
exact clean-plate port rejects 100 and selects 150, including at a distant authorized point. Those are D13a SourceTime
and Anchor with their original behavior. A single undecorated SourceAt cannot return both behaviors at 100. The bracket
port must also fix an interpolation method.

Two named ports may share one saved binding/grant, e.g. raw peer and masked peer from the same saved selection. Their
stage, layout/space, edge and reach policies are independently fixed before resolution. Two ports can exercise Require
and Repeat in one plan and share backing where the resolved inputs match. Count reach and exact anchors across the
ticket before edge substitution. The four-anchor grant must stay four when the guest duplicates ports. Keep the declared
32 local samples within ±10 seconds, 256 transitive needs and depth eight across the expanded graph. Charge distinct
backing and ordered logical inputs separately. Source-only policy stays until an explicitly presentation-qualified
projection exists. Anchor's exactness and reach must remain explicit. The freeze fixture shows why a processed anchor
also needs an occurrence and presentation instant.

Define stage as a native stack cut *and* a promised pixel space. EC can promote shape masks before effects. FC's
per-effect masks blend that result with its input. Clip opacity masks follow the standard effects and come before
Motion. "Masked" or "before placement" alone cannot pick a universal intermediate in both apps. D04 r2 fixes each read's
effective tuple in Declare. A manifest-bound port provides the stage/edge fields of that tuple. Update the literal
per-read surface in D04 and the SDK together. Resolve cannot infer a new port policy from seek success or grant extra
reach. Choosing the basis remains part of the declared read.

## Identity, hop by hop

**EC, arithmetic.** Choose original VFR MP4, a zero edit offset, nominal 25 fps and starts [0,30,75,100,155]. An
unstretched off-time self prefix from comp 65 to 105 requests source 105. The local containing picture would have PTS
100 in an indexed profile. The native pool adapts the request before demux.

- RenderHost::input_at → FxHost::self_at → whole_layer_input → source_with → footage_picture_of. The request carries
  legacy layer seconds → comp tick → source tick plus native item and proxy choice. The prefix key is derived from
  evaluation state and stack stop. The cache stores Buf and source files.
  plugins-effectcraft/crates/effects/src/plugin.rs:660, plugins-effectcraft/crates/render/src/fx_host.rs:112,
  plugins-effectcraft/crates/render/src/pipeline.rs:1701, plugins-effectcraft/crates/render/src/pipeline.rs:1198
- Inner::locate maps 105 to nominal index 2 and quarter-frame decode request 90. The converted cache key has path,
  nominal index, interpretation/matte and view/format fields. A hit returns pixels and source file notes. Moving within
  the same nominal slot can change the desired indexed picture and still hit.
  plugins-effectcraft/crates/media/src/pool.rs:1351, plugins-effectcraft/crates/media/src/pool.rs:1384,
  plugins-effectcraft/crates/media/src/pool.rs:1502
- ContainerFile::target_sample converts time to track units, finds presentation ordinal 2 at 75 and returns coding
  sample index and PTS. For coding order [0,30,100,75,155], its sample index is 3. CraftMediaSource feeds from a
  suitable sync sample in coding order and stores emitted PTS with quality, absent PTS becomes 0. It can substitute an
  earlier cached picture or the first available picture. PTS ceases to uniquely identify a picture with ambiguous
  timestamps, even before conversion. plugins-effectcraft/crates/media/src/craft_source.rs:293,
  plugins-effectcraft/crates/media/src/craft_source.rs:1994, plugins-effectcraft/crates/media/src/craft_source.rs:2030,
  plugins-effectcraft/crates/media/src/craft_source.rs:2056, plugins-effectcraft/crates/media/src/craft_source.rs:2501
- decode_media converts to pixel backing (float or Q8) and drops emitted PTS/sample identity. For the eligible
  shared-picture GPU route, the key is the Image Arc address and conversion, the GpuImage is a texture backing. A
  processed prefix carries its Buf/cache key instead. Neither a texture handle nor the packed YUV export bytes report
  the decoded contributor. plugins-effectcraft/crates/media/src/pool.rs:1876,
  plugins-effectcraft/crates/render/src/pipeline.rs:1210, plugins-effectcraft/crates/gpu/src/upload.rs:49,
  plugins-effectcraft/crates/export/src/pipeline.rs:928, plugins-effectcraft/crates/export/src/encode.rs:386

**FC, arithmetic.** From sequence time 120, ItemEnv::frame requests time 160 at normal speed. Choose original MP4 with
edit offset 0, starts [0,100,155,205], fine timescale and no timestamp or request snap. The expected displayed picture
is 155 (presentation ordinal 2, coding index 3 for [0,100,205,155]).

- ItemEnv::frame → base_layer → media_frame → video_source_time → FrameRequest. The clock is sequence tick then clip
  source tick, 160. SourceProvider chooses actual opened source. Reverse would introduce a separate nominal-snap time,
  GPU takes video_frame_unturned and rotation. plugins-filmcraft/crates/render/src/vfx.rs:122,
  plugins-filmcraft/crates/render/src/lib.rs:714, plugins-filmcraft/crates/render/src/lib.rs:761,
  plugins-filmcraft/crates/engine/src/media_pool.rs:1190, plugins-filmcraft/crates/render/src/plan.rs:604
- Mp4Source::video_at converts to track units, Mp4Video::sample_at selects last start at/before edit-adjusted time and
  returns coding index. The per-source GOP cache looks up that sample's target PTS, then on miss starts from a sync
  point, submitting coding-order packets with their sample PTS. Some streams have authored PTS normalized to a grid
  before lookup. plugins-filmcraft/crates/codecs/src/mp4.rs:486, plugins-filmcraft/crates/codecs/src/mp4.rs:559,
  plugins-filmcraft/crates/codecs/src/mp4.rs:915, plugins-filmcraft/crates/codecs/src/gop.rs:970,
  plugins-filmcraft/crates/codecs/src/gop.rs:1026
- Decoder output carries DecodedFrame.pts, and store_output keys decoded output and Taken by emitted PTS with draft
  qualification. VideoToolbox's refcon carries submitted PTS, it ignores the callback PTS. Absent 155, a successful
  older 100 can escape as an earlier fallback. MediaSource returns Arc<VideoFrame> and optional rotation, Taken's
  authoritative-to-the-cache PTS does not cross that interface. VideoFrame.pts is informational and can be zero on this
  path. plugins-filmcraft/crates/codecs/src/gop.rs:894, plugins-filmcraft/crates/codecs/src/gop.rs:945,
  plugins-filmcraft/crates/codecs/src/gop.rs:1097, plugins-filmcraft/crates/platform/src/videotoolbox.rs:121,
  plugins-filmcraft/crates/platform/src/videotoolbox.rs:257, plugins-filmcraft/crates/platform/src/videotoolbox.rs:316,
  plugins-filmcraft/crates/frame/src/lib.rs:128
- CPU conversion hands the effect an Image without provenance. The GPU sibling hands a PlanLayer a frame or recovery
  closure, upload keys on backing pointer and dimensions and stores TextureViews. A device-loss CPU retry is by request
  time. EncoderFrame has byte/float planes and output ordinal, with no source identity.
  plugins-filmcraft/crates/render/src/lib.rs:744, plugins-filmcraft/crates/render/src/plan.rs:683,
  plugins-filmcraft/crates/gpu/src/lib.rs:639, plugins-filmcraft/crates/export/src/registry.rs:23

**Smallest record.** An immutable decode receipt needs an index ID (source generation, rendition, track,
interpretation/index revision), actual row ID (unique sample ID), decoder-confirmed emitted token and decode
profile/quality, permanently joined to that backing. The index row carries exact PTS, end/duration, presentation ordinal
and coding/access-unit ID. Capture the requested times, mapping/adaptation policy and expected rows separately. A unique
decoder-emitted PTS can be a token only on a qualified route. Derived views carry actual parent receipt IDs, ordered
weights and operator/layout identity. For backing that crosses an untrusted or persistent boundary validate bytes and
layout against the receipt. A pointer or a hash of the request alone supplies no such binding. Test wrong earlier frame,
duplicate PTS, proxy substitution, warm cache swap, retry and writer-plane swap independently.

D04 r2 seals actual identities before Run. D13a's resolve/acquire order needs to distinguish planned support from
observed decoder support. Reserve bounded decoder/verification work against the ticket, verify the backing against the
exact planned row, then seal the actual lease before lending it. Pending or failed decode keeps the original deadline
and yields no successful receipt. This also closes the warm-hit path before submission.

## Cost, arithmetic only

Assume five distinct adjacent progressive pictures, one source/rendition, one plane per picture, no blends, one private
output, one bounded rolling cache, no decoder prefetch or reorder. Count repositioning to begin a new contiguous scan as
a seek, starting already at the required position costs zero. The decoder model for the table emits one picture per
packet. For inter-frame material, add packets actually fed from the preceding sync up to the first requested picture and
beyond the window for reorder, D13a does not bound those counts.

Arithmetic: P = 3840 × 2160 × 16 = 132,710,400 bytes = 126.5625 MiB. Five resident inputs are 663,552,000 bytes, six
planes are 796,262,400 bytes (759.375 MiB). Cache counts below are distinct source-picture entries. Working backing
shared by a cache entry and live lease is counted once.

| Schedule | Decoded pictures | Seeks | Entries and image backing |
|---|---:|---:|---|
| Sequential playback, N adjacent outputs | N+4 (5 cold, +1/step) | 1 cold, then 0 | 5 live, 4 retained, 6P peak |
| Scrub, M cold disjoint windows, ascending within each | 5M | M | 5 live, peak 6P if old jobs have retired |
| Scrub, same qualified window warm | 0 additional | 0 | 5 hits, peak 6P if generating an output |
| Serial export, N continuous outputs | N+4 | 1 cold, then 0 | 5 live, 1 writer-held until acknowledgement, 6P |
| Export, C cold contiguous chunks without overlap reuse | N+4C | C | 5 per active chunk, 6P per disjoint live chunk |

Five independent random acquisitions can need five cold seeks per window. Packet work sums the individual runs. Two
concurrent adjacent export windows share four inputs, so six inputs plus two retained outputs cost 8P = 1,061,683,200
bytes. Two disjoint uncancelled or retiring windows cost 12P = 1,592,524,800 bytes. Repeat/Transparent in K require
three real inputs and at most three source entries. Charge a transparent plane separately if the route materializes it.
Include caches, staging, decoder surfaces, scratch and retiring work in admission. D13a's backing totals check at
798,359,552 CPU bytes, 796,262,400 shader bytes, 1,725,235,200 cold combined bytes, and 803,229,696 Wasm bytes. The
direct gather is 5 × 9 × 8,294,400 = 373,248,000 input visits, above the stated 268,435,456 cap.

## Capability and section verdicts

| Workflow | Host work or designed refusal |
|---|---|
| EC1 / AE010 | Typed peer port, requested-time grid, distinct native cuts and sealed saved binding. |
| EC2 / AE081 variant | Native precision helper exists. Expose frozen offset parameters and expression dependencies. |
| EC4 / AE004 | Raw exact anchor needs receipts and saved grant. Processed anchor needs a presentation binding. |
| FC1 / PR041 | Prefix and receipts absent. Ramp cleanup is refused pending a shared native integral. |
| PC6 | Private indexed frame draft and temporal input withheld. Native save/export are preservation controls. |
| AE042 / PR050 | Field-rate identity and cadence support are needed. D13a leaves the field basis undefined. |
| AE037 / PR041 | D13a refuses a source-order denoiser's processed neighbours after a grade. |
| FC2 | Admit a transition binding with explicit handles and per-side clocks. |

D17 and LIMITS L-005, L-006 and L-008 identify the blockers. The pinned case inventory lives at
docs/system/plan/design/cases.tsv. Strict index reads, stage-space fidelity, ordered provenance and preview/export
parity all need native implementation. Prior composite/backdrop or joint recomposition requires a scoped occurrence and
history contract.

| D13a section | Verdict | Smallest deciding test |
|---|---|---|
| Proposal | Revise | Cold exact read with bounded decode. Swap backing before seal and require a refusal. |
| Sampling rules | Revise | Reverse distinguishes Local/Source. Exact and bracket ports disagree at the same time. |
| Native owners | Revise | Open exact owners and trace one EC peer, one FC ramp and one isolated PC frame edit. |
| Edges, prefixes and cache | Blocked | Distinguish unauthorized handle, failed decode and repeat. Add a prior echo. |
| Five-frame UHD memory | Accept | Enumerate live allocations across two sliding windows and a writer-held output. |
| Discriminating fixtures | Revise | Assert mapped, snapped and actual labels, exact phase and unequal peer stages. |
| Objections | Blocked | A1-O2 path parity, A2-O1 stretched peer stage and A2-O2 decoder/cache/writer swaps. |
| Unavailable | Accept | Refuse unqualified ramp, excluded gap, unbound held-prefix anchor and clockless read. |
| Five bases versus three | Revise to three | Exact/bracket on one binding, local-zero parity, ticket-wide cap. |
