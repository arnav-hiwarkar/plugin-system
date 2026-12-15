# D24 · One time map for pictures, sound, handles and transitions

> **Integrator note (Fable, 15 December 2026).** Task D24 (Opus 5.5 High, Mac), written 07:22 UTC. One `TimeMap` for
> pictures, sound, handles and transitions. Checked on receipt: no private paths, line lengths, links. Spot check by
> Fable: the FilmCraft export path ends with an error on a pending frame (`plugins-
> filmcraft/crates/export/src/run.rs:139`), as the related review says. Independent check R24 (Sol High) is running.
> Its objections D24-O1 to D24-O4 against D13a go to D13a revision 2, also running. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D24 (domain architect for time, owner of L-008 and L-009 under A6). Pins: EffectCraft
`212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, all clean; design docs at plugins-home
`e837f7e`; FilmCraft's time primitives read at its pinned craft-libs rev `9ed0b22e4e41`. Draft, not reviewed;
source reading and arithmetic only. No editor, guest, build or test ran. Fixture numbers come from closed forms,
checked by a scratch numeric integral; no product code executed.

Tags: **Obs** = read at the pin; **Inf** = inference from source; **Prop** = proposal. Numbers are marked *(arith)*
when computed exactly and *(est)* when estimated. Clocks: R = record (sequence or composition), L = clip or layer
local, S = source, P = parameter (effect) clock, A = audio sample position.

## 0. Decision

1. Every editor hands the resolver one `TimeMap` per occurrence: contiguous half-open pieces on R, exact rational
   ticks, each piece `Rate`, `Ramp`, `Hold` or `Native`, with the editor's own picture lookup rule per piece.
   Pictures, sound, handles, transitions and analysis stamps all read it. Where an answer is not one instant the
   map says so by name (`Held`, `Many`, `OutOfMedia`, `Bracket`) instead of returning a plausible instant.
2. FilmCraft: adopt the general map (keyed speed integral used by every caller), landed facade-first so the first
   commit changes nothing for existing projects. EffectCraft: the small bridge fix; its picture path already is
   one map, and its sound-versus-remap gap is an owner decision. PhotoCraft: no temporal offer.
3. One transition offer carries two sides (picture and sound), each with its own span, alignment, progress clock
   and two endpoints, bound under one placement and refused as a unit.

## 1. Inventory: where each editor turns one time into another

### 1.1 Rounding primitives (Obs)

- FC and EC count 254,016,000,000 ticks per second (plugins-filmcraft/crates/time/src/lib.rs:4, re-exporting
  craft-libs `craft-time`; plugins-effectcraft/crates/time/src/lib.rs:17). One 24 fps frame = 10,584,000,000 ticks; one
  23.976 fps frame = 10,594,584,000; one 48 kHz sample = 5,292,000 *(arith)*.
- FC `from_units` truncates, `to_units_floor` floors, `FrameRate::frame_at` floors, `tick_of` ceils, `snap` floors.
  FC speed is binary64; products are `round(rel · |speed|)` in f64, half away from zero.
- EC `from_seconds_f64` rounds (plugins-effectcraft/crates/time/src/lib.rs:31). EC stretch uses `scaled`: f64,
  then `as i64`, truncation toward zero (plugins-effectcraft/crates/project/src/layer.rs:593).

Table codes. Rule: rnd = f64 round half away; flr = floor; trn = truncate; ex = exact integer; hold = hold wins.
Use: V viewer or program, X export, A sound mix and scrub, T thumbnails, W waveform, S scopes, P effect or plugin
reads, C cache or stamp, E edit commands, M markers, I interchange.

### 1.2 FilmCraft

| # | Function | Cite | Dir | Rule | Use |
|---|---|---|---|---|---|
| F1 | `source_time_at` | plugins-filmcraft/crates/project/src/track.rs:194 | R→S | hold; no keys | V X A T S P |
| F2 | `moving_source_time_at` | plugins-filmcraft/crates/project/src/track.rs:210 | R→S | rnd; rev −1 tick | F1, E |
| F3 | `effect_time_at` | plugins-filmcraft/crates/project/src/track.rs:202 | R→P | hold if filters | V X P |
| F4 | `source_out` | plugins-filmcraft/crates/project/src/track.rs:220 | span | rnd | E V |
| F5 | `Transition::progress` | plugins-filmcraft/crates/project/src/track.rs:290 | R→p | f64, clamp | V X |
| F6 | `video_source_time` | plugins-filmcraft/crates/render/src/lib.rs:726 | S→decode | rev: flr media | V X |
| F7 | `base_layer` nest | plugins-filmcraft/crates/render/src/lib.rs:793 | R→child | unsnapped | V X |
| F8 | `interpolation_blend` | plugins-filmcraft/crates/render/src/lib.rs:830 | S→pair | unsnapped F1 | V X |
| F9 | `push_item` | plugins-filmcraft/crates/render/src/plan.rs:533 | R→S,P | F1, F3 | V X |
| F10 | `ItemEnv::frame` | plugins-filmcraft/crates/render/src/vfx.rs:122 | R+dt | rnd seconds | P |
| F11 | `clip_key` | plugins-filmcraft/crates/render/src/vfx.rs:216 | stamp | no keys | C |
| F12 | `apply_timed` | plugins-filmcraft/crates/render/src/transitions.rs:55 | p→A,B | rev: swap, 1−p | V X |
| F13 | transition mix | plugins-filmcraft/crates/render/src/audio.rs:145 | R→p | flr, f32 | A X |
| F14 | `with_handles` | plugins-filmcraft/crates/render/src/audio.rs:176 | R→S | rnd, cap 100× | A X |
| F15 | `raw_channels` | plugins-filmcraft/crates/render/src/audio.rs:410 | R→A | flr, linear | A X |
| F16 | gain blocks | plugins-filmcraft/crates/render/src/audio.rs:263 | R→P | 64-sample grid | A X |
| F17 | WSOLA `q_at` | plugins-filmcraft/crates/render/src/stretch.rs:137 | R→A | flr, no cap | A X |
| F18 | clip audio fx | plugins-filmcraft/crates/render/src/audio_fx.rs:369 | R→P | block grid | A X |
| F19 | `clamp_trim` | plugins-filmcraft/crates/edit/src/lib.rs:773 | handle→R | flr / rnd | E |
| F20 | transition bounds | plugins-filmcraft/crates/edit/src/transitions.rs:11 | none | no handles | E |
| F21 | `tile_frame` | plugins-filmcraft/crates/ui-egui/src/panels/timeline/clips.rs:246 | R→S | flr seq rate | T |
| F22 | waveform | plugins-filmcraft/crates/ui-egui/src/panels/timeline/waveforms.rs:403 | R→A | f64 trn | W |
| F23 | `timeline_time_of` | plugins-filmcraft/crates/engine/src/sequence_tools.rs:320 | S→R | flr | M |
| F24 | hold commands | plugins-filmcraft/crates/engine/src/clip_ops/video_options.rs:78 | R→hold | snap? | E |
| F25 | `comparable_master` | plugins-filmcraft/crates/engine/src/sequence_tools.rs:534 | test | sees keys | E |
| F26 | MP4 `sample_at` | plugins-filmcraft/crates/codecs/src/mp4.rs:559 | S→picture | pts ≤ t | V X T |
| F27 | `nest_overhang` | plugins-filmcraft/crates/project/src/lib.rs:355 | S→R | rnd | T |
| F28 | `caption_overlays` | plugins-filmcraft/crates/render/src/lib.rs:434 | R | sequence t | V X |
| F29 | EDL speed | plugins-filmcraft/crates/interchange/src/edl.rs:168 | import | 1e-4 | I |
| F30 | proxy attach | plugins-filmcraft/crates/engine/src/proxies.rs:8 | rule | same rate | V |

Notes (Obs). F1: comment at `track.rs:193` says remap keys are ignored. F2: reverse is in + round(D·s) − round(rel·s)
− 1 tick. F6 floors only reversed, unheld requests to the media's nominal frame (callers `lib.rs:716`,
`plan.rs:604`). F7 renders the child at the unsnapped F1 time; the child's rate is not applied. F10 converts
seconds with `from_seconds_f64` and skips earlier temporal effects. F11 hashes in, duration, speed bits, reverse and
hold. F13 floors start and duration to samples, computes p in f32 (`:163`) and ignores `reverse`. F14 shifts
source-in by round(shift · read speed), capped at 100× (`audio.rs:400`). F15 reverse reads at `:436` and `:441`.
F19 limits by floor(handle/s) and moves by `src_of`, rnd (`lib.rs:760`). F20's doc: FilmCraft "does not check
handles". F24: Frame Hold Options snaps to media rate; Add Frame Hold (`video_options.rs:105`) does not. F26 returns
the last pts ≤ t, else the first; `video_frame` clamps t < 0 to 0 (`mp4.rs:592`). F30 requires the proxy's rate and
duration ±1 frame. `time_remap` (plugins-filmcraft/crates/project/src/effect.rs:409) stores keyed speed; only F25
reads it. About 129 non-test lines in 53 files call F1–F4 *(arith, grep count; inline test modules may count)*.

### 1.3 EffectCraft

| # | Function | Cite | Dir | Rule | Use |
|---|---|---|---|---|---|
| E1 | `Layer::layer_time` | plugins-effectcraft/crates/project/src/layer.rs:715 | R→L | trn | all |
| E2 | `Layer::comp_time` | plugins-effectcraft/crates/project/src/layer.rs:722 | L→R | trn | P |
| E3 | `EvalCtx::source_time` | plugins-effectcraft/crates/render/src/eval.rs:144 | R→S | remap rnd | V X |
| E4 | `nested_time` | plugins-effectcraft/crates/render/src/eval.rs:162 | R→child | flr if preserve | V X |
| E5 | `responsive_source_time` | plugins-effectcraft/crates/render/src/eval.rs:380 | R→S | f64 pieces | V X |
| E6 | `value_at_layer_time` | plugins-effectcraft/crates/render/src/eval.rs:100 | L→P | ex | P |
| E7 | `frame_position` | plugins-effectcraft/crates/render/src/frames.rs:82 | S→frame | ex flr | V X |
| E8 | `blend_spans` | plugins-effectcraft/crates/render/src/frames.rs:118 | R→span | 1/16 probe | V X |
| E9 | `frame_index`, `locate` | plugins-effectcraft/crates/media/src/pool.rs:1337 | S→decode | flr, clamp | V X T |
| E10 | `layer_input` bridge | plugins-effectcraft/crates/effects/src/plugin.rs:665 | L→R | mixed clocks | P |
| E11 | `FxHost::self_at` | plugins-effectcraft/crates/render/src/fx_host.rs:112 | L→R | E2 | P |
| E12 | `FxHost::param_at` | plugins-effectcraft/crates/render/src/fx_host.rs:147 | L→P | ex | P |
| E13 | `FxHost::audio` | plugins-effectcraft/crates/render/src/fx_host.rs:108 | R→A | E1, 1× | P |
| E14 | `layer_raw` | plugins-effectcraft/crates/render/src/audio.rs:171 | R→A | E1, no remap | A X |
| E15 | `source_run` | plugins-effectcraft/crates/render/src/audio.rs:237 | L→A | flr + frac | A X |
| E16 | `nested_markers` | plugins-effectcraft/crates/engine/src/cmd/markers.rs:93 | S→R | first frame | M |
| E17 | `frames_key` | plugins-effectcraft/crates/engine/src/analysis/frames_key.rs:223 | stamp | has start | C |
| E18 | `layer_span` | plugins-effectcraft/crates/render/src/eval.rs:461 | span | visible span | P |

Notes (Obs). E3 rounds the remap value in seconds to a tick; without remap it uses protected regions (E5), else E1;
footage reads it at `pipeline.rs:1199`. E4 floors to the child's frames when the child preserves its rate; the
precomp path reads it at `pipeline.rs:1008`. E8's partner `mix_window` is at `frames.rs:136`. E9 floors at the
interpreted rate, clamps to [0, n − 1], loops, then requests native tick_of(i) plus a quarter frame (`pool.rs:1393`).
E10 passes comp + (lt′ − lt): a layer-clock delta on the composition clock. E13 maps comp to layer time, then reads
raw source at 1×. E14 uses E1 and speed 100/s; it reads neither remap nor protected regions. E16 maps affinely, or
under remap takes the first frame that reaches the marker. E17 includes in, out, start, stretch, remap and rate.

### 1.4 PhotoCraft

| # | Function | Cite | Dir | Rule | Use |
|---|---|---|---|---|---|
| P1 | `VideoData.fps` | plugins-photocraft/crates/doc/src/video.rs:32 | none | unused by display | save |
| P2 | `Timeline` | plugins-photocraft/crates/doc/src/video.rs:63 | R | frame index | all |
| P3 | `sync_layers` | plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:54 | R→frame | clamp last | V |
| P4 | `store_layers` | plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:78 | frame | playhead | E |
| P5 | `fps_from_delays` | plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:277 | import | mode | I |
| P6 | GIF delay | plugins-photocraft/crates/engine-core/src/cmd/video_cmds.rs:725 | R→delay | rnd cs | X |

Notes (Obs). P3 clamps a short layer to its last frame (an end hold). P5 takes the most common GIF delay and drops
per-frame delays, so a variable-rate GIF becomes constant-rate on import. P6 writes round(100/fps) centiseconds.

### 1.5 Callers that disagree today (worked)

**W1 · FC keyed speed versus every renderer (L-008).** Keys 100% at record frame 0, 40% at 18, 25% at 48, clip
`speed` 1.0, 24 fps. F25 treats the clip as animated; F1 returns source frame 30 at record frame 30 while the
integral is 17.04 frames *(arith, §6 F-A)*. Thumbnails, sound and export follow F1, so they agree with each other
and not with the keys the user authored.

**W2 · FC transition picture versus sound at a missing handle (L-009).** Clip A uses all 48 frames of its media. A
centred transition over the cut needs A at source frame 50 at record frame 50. Picture: F1 gives 50 frames; F26
returns the last picture at or before it, frame 47, so the wipe shows a frozen edge. Sound: F14 extends A and its
doc says the source has no samples there, so A is silent. Separately F13 ignores `reverse`: with the exponential
fade the outgoing gain at p = 23/48, reversed once, should be 1 − p³ = 0.889983 and is (1 − p)³ = 0.141285 *(arith)*.

**W3 · FC reverse decode versus reverse mapping, variable-rate source.** D13a's file (pts ms
`[0,30,75,100,155,205,255,315,355,425,475]`, 25 fps nominal, reverse 2×, 240 ms occurrence). At record 40…200 ms the
mapped instants are 400, 320, 240, 160, 80 ms minus one tick; the pictures containing them are `[355,315,205,155,75]`.
F6 floors first: requests 360, 280, 200, 120, 40 ms; F26 returns `[355,255,155,100,30]` *(arith)*. The decoded
picture (F6) and the media timecode effects read (plugins-filmcraft/crates/render/src/vfx.rs:185, via F1) disagree at
four of five.

**W4 · FC thumbnail versus viewer.** 50 fps media at 120% on a 24 fps sequence; record frame 2 = 21,168,000,000
ticks. F2 gives 25,401,600,000 ticks = 100 ms, and the viewer decodes media frame 5. F21 snaps to the sequence grid
first: floor(2.4) = 2 → 83.333 ms → media frame 4 *(arith)*.

**W5 · FC reverse sound versus reverse picture.** Reverse at 100%, source out on sample N. The picture rule gives
out − 1 tick, inside sample N − 1. F15 floors that to N − 1, reads `span` samples ending before it and starts at
index span − 1, which is sample N − 2: one sample (20.83 µs at 48 kHz) off *(arith)*.

**W6 · EC peer read versus self read under stretch.** 25 fps comp, layer start 0, stretch 200%. At comp frame 10
(0.40 s) the layer time is 0.20 s. A plugin asks the peer at layer time 0.16 s. E11's mapping (E2) gives 0.32 s,
comp frame 8. E10 gives 0.40 + (0.16 − 0.20) = 0.36 s, comp frame 9 *(arith)*.

**W7 · EC picture versus sound under time remap.** Remap keys (layer 0 s → 0 s, 1 s → 2 s), 25 fps footage. At comp
0.48 s E3 shows source 0.96 s (frame 24); E14 plays source 0.48 s (sample 23,040 against 46,080 at 48 kHz) at 1×
while the picture moves at 2× *(arith)*. E14 also ignores protected regions (E5).

**W8 · EC audio-reactive read versus the mix.** Peer stretched 200%. A plugin asks 0.1 s of peer audio at comp
1.0 s. E13 reads source [0.50, 0.60) s at 1×; the mix (E14) plays source [0.50, 0.55) s over that window *(arith)*.

**W9 · PC timeline versus GIF export.** A 24 fps timeline writes delay round(100/24) = 4 cs, which is 25 fps; 48
frames play in 1.92 s instead of 2.00 s *(arith)*. A layer imported at 25 fps into a 30 fps timeline shows its frame
n at timeline frame n (P1 unused), so its own clock runs 1.2× fast *(arith)*.

## 2. One `TimeMap`

### 2.1 Type (Prop)

```rust
/// Exact time on one clock in native ticks (1/254,016,000,000 s). Reduced; den > 0.
struct Q { num: i128, den: u64 }
enum Clock { Record(ContainerId), Local(OccurrenceId), Source(RenditionId), Param(OccurrenceId) }
struct Span { start: Q, end: Q }        // half-open [start, end)

struct TimeMap {
    revision: Digest,        // canonical digest of every field; enters every cache key and stamp
    outer: Clock,            // the containing sequence or composition
    inner: Clock,            // the bound rendition's source, or a child container's record clock
    domain: Span,            // the occurrence's span on `outer`
    pieces: Vec<Piece>,      // sorted, contiguous, exactly covering `domain`
    extend: Extend,          // continuation of the first and last piece into handles
    media: Option<Span>,     // where `inner` has media; None for stills, solids, generators
    index: Option<IndexRev>, // D13a presentation index; None refuses ordinals
    param: ParamClock,       // Inner | Moving(TimeMapRef) | Outer: the clock effects animate on
    sound: Sound,            // Varispeed | PitchKept(StretcherId) | None
}
struct Piece { span: Span, at: Q, curve: Curve, lookup: Lookup }
enum Curve {
    Rate(Q),                 // inner = at + r·x; r ≠ 0; negative = reverse
    Ramp { v0: Q, v1: Q },   // speed linear over the piece: inner = at + v0·x + (v1 − v0)·x² / (2·len)
    Hold,                    // inner = at for every x
    Native(CurveId),         // host-evaluated value graph (EC remap keys), returned as exact ticks
}
enum Lookup { AtOrBefore, Before } // picture with pts ≤ q, or with pts < q (open upper edge)
enum Extend { Continue, Refuse }
```

`x = u − piece.span.start`. FC stores speed as percent with two decimals (`effect.rs:409`), so every `v` is k/10,000;
binary64 values from older files convert to their nearest such decimal on compile, and one that does not round-trip
is refused. `Ramp` uses checked i128: with x ≤ 2^50 ticks (about 1.23 h) and |v1 − v0| ≤ 100 (10,000%),
x² · |Δv| · 10^4 ≤ 1.27 × 10^36 *(arith)*, well inside i128's 1.7 × 10^38. A longer piece splits at a key; overflow
refuses with `Unsupported(Overflow)`. Bezier or eased speed keys have no degree-two integral and are refused (§7)
until a profile qualifies. EC remap is a value graph, not a speed: it compiles to `Native`, which the host evaluates
to ticks exactly as E3 does today.

### 2.2 Forward answer

```rust
enum At {
    Inside { q: Q, piece: u16 },
    Held { q: Q, piece: u16 },          // Hold piece: q fixed while u moves
    Handle { q: Q, side: Side },        // outside domain, `extend = Continue`, inside media
    OutOfMedia { side: Side, by: Q },   // no media at q: never a clamped picture or silent fill
    OutOfDomain,
}
```

Pictures: `Inside` and `Handle` select through `index` with the piece's `lookup`. FC reverse pieces carry `Before`
(today's −1 tick, F2); FC forward pieces and every EC piece, negative remap slopes included, carry `AtOrBefore`
(E3, E7). Sound: sample position = q · rate / ticks per second, exact; the resampler takes the fractional part.
Parameters: evaluate `param` at u. Handles: a request's inner need is the image of its outer span; it is available
when inside `media`.

### 2.3 Inversion

```rust
enum Preimage {
    None,                            // q outside every piece's image
    One(Q),                          // Rate: u = start + (q − at)/r, exact
    Bracket { lo: Tick, hi: Tick },  // Ramp with an irrational root; hi = lo + 1 tick
    Held(Span),                      // every u of a Hold piece
    Many(Vec<Preimage>),             // non-monotonic map, ordered by u; first() is E16's choice
}
```

A `Ramp` whose v0 and v1 share a sign is monotonic; its root solves (Δv/2L)·x² + v0·x − (q − at) = 0, exact when the
discriminant is a perfect square, otherwise a one-tick bracket. A plugin that needs an exact preimage and gets a
bracket is refused, never rounded.

### 2.4 "Two frames earlier" on each clock

- **Record** (exposed, D13a `LocalFrame(−2)`): u′ = u − 2·F_outer with phase kept; resolve map, stage and parameter
  clock again at u′.
- **Clip or layer** (refused): l′ = l − 2·F_local. In FC it equals record; in EC it is the layer clock, so at 200%
  stretch it lands four comp frames back. Two meanings for one name.
- **Source time** (refused as a step): q − 2·F_src(nominal) is wrong on variable rate, after a conform and on a hold.
  `SourceTime(t)` and `Anchor(t)` stay exposed as absolute instants (D13a rules 4–5).
- **Source frame index** (exposed when indexed, D13a `SourceOrdinal(−2)`): index(picture at q) − 2 through the
  presentation index. An author who wants the neighbouring picture asks for an ordinal, never nominal arithmetic.

## 3. Native change: smallest against general

### 3.1 FilmCraft

**Smallest: constant facade.**
- Change: `TrackItem::time_map()` compiles speed, reverse, hold and Hold Filters into at most two pieces; F1–F4
  become wrappers that reproduce today's f64 rounding; the resolver refuses clips whose `time_remap.speed` is
  animated (F25's test).
- Files: plugins-filmcraft/crates/project/src/track.rs and the kit adapter.
- Existing projects: no change; dormant keys stay dormant. Risk: low.
- Fixes: nothing natively. Plugin reads agree with constant-speed natives; W1–W5 remain.

**General: keyed integral everywhere.**
- Change: compile `time_remap.speed` keys into `Ramp` and `Rate` pieces anchored at source-in; route F1–F24 and F27
  through the map; F13–F18 take per-sample positions from it; F19 uses `Preimage`; F21 uses the media index; F11
  adds `revision`; transitions bind through §4.
- Files: FC `crates/project/src/{track,effect}.rs`, `crates/render/src/{lib,plan,audio,stretch,audio_fx,vfx}.rs`,
  `crates/edit/src/{lib,transitions}.rs`, `crates/ui-egui/src/panels/timeline/{clips,waveforms}.rs`,
  `crates/engine/src/{sequence_tools,clip_ops/video_options}.rs`, `crates/interchange/src/edl.rs`.
- Existing projects: every clip with authored or imported keys changes picture and sound (preset import maps them
  in at plugins-filmcraft/crates/engine/src/prfpset.rs:565). Needs a schema 23 per-clip `ramp_active`, dormant keys
  badged until the user activates them.
- Risk: high. Varispeed and WSOLA under a varying rate, irrational trim inverses, one-tick rounding shifts.
- Fixes: preview, export, sound and thumbnails, if every caller moves: W1, W2 (through `OutOfMedia`), W4, W5.

**Recommend the general change, landed facade-first.** Commit one is the smallest change; ramps then activate per
clip by explicit action. The smallest alone leaves L-008 open and W1 unchanged, because L-008's remedy is a map shared
by preview, export, audio and handles.

### 3.2 EffectCraft

**Smallest: bridge fix.**
- Change: E10 maps lt′ through E2 with a new host call (`layer_at_layer_time`); E13 reads peer sound through E14's
  reader at comp time.
- Files: plugins-effectcraft/crates/effects/src/plugin.rs, `crates/effects/src/lib.rs`, `crates/render/src/fx_host.rs`.
- Existing projects: legacy Wasm peer reads on stretched layers move to the right frame; audio-reactive effects on
  stretched peers hear what the mix plays. Risk: low to medium.
- Fixes: W6 and W8 in preview and export (one renderer). Not W7. Thumbnails are unaffected.

**General: one layer map, sound included.**
- Change: one `TimeMap` from start, stretch, remap, protected regions and preserve rate feeds E3, E4, E8, E11, E13,
  E14, E16 and E17.
- Files: the above plus EC `crates/render/src/{audio,eval,frames}.rs`, `crates/engine/src/cmd/markers.rs`,
  `crates/engine/src/analysis/frames_key.rs`.
- Existing projects: every layer with remap or protected regions and sound sounds different. Risk: medium to high,
  and an After Effects parity question.
- Fixes: W6, W7, W8.

**Recommend the bridge fix.** EC's picture side already is one map (E3, E4); the reported defect is the bridge. W7
changes how existing projects sound, so it is an owner decision (§7, row 12). Until then the resolver refuses a
plugin read that couples a remapped layer's picture to its sound.

## 4. One transition offer

### 4.1 Types (Prop)

```rust
struct AvTransitionOffer {
    cut: CutRef,                 // tracks and chronological ClipIds (from, to); either may be absent
    picture: Option<Side<Picture>>,
    sound: Option<Side<Sound>>,
    link: Link,                  // Bound(GroupId) | PictureOnly | SoundOnly
    direction: Direction,        // Forward | Reverse: applied once, by the entry; the host never swaps
}
struct Side<K> {
    span: Span,                  // half-open, on this side's track clock
    align: Align,                // CenterAtCut | StartAtCut | EndAtCut | Custom(Q)
    from: Endpoint<K>,
    to: Endpoint<K>,
    progress: Progress,          // exact (u − span.start)/len; sound evaluates it per sample
}
enum Endpoint<K> {
    Clip { occ: Occurrence, map: TimeMap, need: Span, have: Span },
    Nested { occ: Occurrence, map: TimeMap, child: ContainerRef }, // retimed or nested side
    Void(VoidPolicy),            // a declared one-sided transition
}
struct Shortfall { side: Side, end: End, by: Q }
enum EdgePolicy { Refuse, Transparent, Silence } // from the slot constraint, never chosen by the host
```

`need` is the inner image of the side's span under the endpoint's map, handles included through `extend`; `have` is
`need ∩ media`; a non-empty difference is a `Shortfall`. Picture and sound spans, alignments and progress are
independent; only the cut, the group and the direction are shared.

### 4.2 Saved (connects to D19)

D19 H2 changes `Transition.effect` to `EffectUse = Native | Craft { slot }`. Add slot constraint `av_from_to@1`:
picture a → From, b → To, t → Progress, d → Direction; sound sa → From, sb → To, st → Progress. One `StoredPlacement`
lives on the video `Transition`. The audio `Transition` keeps its own span, alignment and ClipIds (native geometry
once per transition, as D19 asks) and carries `EffectUse::CraftLink { placement, ports }`, a new schema 23 variant.
Maps are not saved; they are recompiled from native fields. An analysis stamp sets D19
`SourceStampInput.time_map` to `TimeMap.revision`.

### 4.3 Refused as a unit

At apply and at every resolve: a shortfall under `Refuse`; sides whose clips are not linked (`TrackItem.link`); a
`Held` or `Many` answer on a sound endpoint; a nested side whose child answer is not one instant; an overlap the
track owner rule forbids (D07 §3). Either side refused refuses both, and the placement state names side and
endpoint. Revalidate after trim, ripple, slip, retime, relink and angle edits.

### 4.4 Older readers

Schema 22 builds refuse editable open (D19 §4 carrier floor). A schema 23 build without the package or constraint
keeps the bytes verbatim, shows a saved fallback rendition or a missing placeholder for the picture, plays the two
sound sides dry with a hard cut at the cut point under a missing badge, and stops export naming the placement. An
unknown sound curve never becomes a stock fade.

## 5. Records and trim

**Rule.** A time-ranged record with key clock K, support Σ and dependence D (D22 §4.1) is:

- **Valid** when for every key in Σ the new map gives the same named answer and the same decoded identity as the
  stamped map, and, for `WholeSpan`, the span is unchanged.
- **Remapped exactly** when an exact affine bijection φ on K (a shift, or a rational scale for a conform) carries Σ
  onto keys with identical answers. Keys are rewritten by φ; nothing is recomputed.
- **Stale** for each chunk whose answer changed; new keys are `Missing`. `WholeSpan` goes stale on any span change
  unless its rule is `KeepSuperset`.

| Edit | Source time | Ordinal | Local (L) | Record (R) | WholeSpan |
|---|---|---|---|---|---|
| Trim In | Valid | Valid | remap l − d | Valid | Stale(RangeChanged) |
| Trim Out | Valid | Valid | Valid | Valid | Stale(RangeChanged) |
| Slip | Valid | Valid | Stale | Stale | Stale(RangeChanged) |
| Slide or move | Valid | Valid | Valid | remap u + Δ | Valid |
| Speed or ramp edit | Valid in old extent | Valid | Stale(Retimed) | Stale(Retimed) | Stale(Retimed) |
| Reverse toggle | Valid | Valid | Stale(Retimed) | Stale(Retimed) | Valid if extent same |
| Hold added | Valid | Valid | Stale in hold | Stale in hold | Stale(Retimed) |
| Relink | Stale(Relinked) | same | same | same | same |
| Conform r → r′ | remap t·r/r′ (picture) | Valid | Stale(Retimed) | Stale(Retimed) | Stale(Retimed) |

Relink keeps records `Valid` only when the content digest is equal. After a conform, sound-keyed records go stale.
A proxy toggle changes nothing: a proxy never satisfies an original read (D13a).

D22 finding 2 lands here: the natives disagree because they stamp different fields. F11 omits keys and start; E17
includes start, so a slide invalidates EC analysis that this rule keeps `Valid`. Both stamps become
`TimeMap.revision` restricted to Σ plus decoded identities, so one rule serves both editors.

## 6. Fixtures

Each states expected answers, how they were computed independently, and the cheapest wrong implementation a naive
check accepts.

### F-A · Non-midpoint ramp, 100% → 25% over 48 frames, at 24 and 23.976 fps

Speed keys on R: 100% at frame 0, **40% at frame 18** (not 24), 25% at frame 48, linear between keys; source and
sequence at the same rate, source-in 0, Frame Sampling (`AtOrBefore`). Integral in source frames *(arith)*:
S(u) = u − u²/60 for u ≤ 18; S(u) = 12.6 + 0.4v − v²/400 with v = u − 18 for 18 ≤ u ≤ 48.

| u | 6 | 18 | 28 | 29 | 30 | 31 | 32 | 47 | 48 |
|---|---|---|---|---|---|---|---|---|---|
| S(u) | 5.4 | 12.6 | 16.35 | 16.6975 | 17.04 | 17.3775 | 17.71 | 22.0975 | 22.35 |
| frame | 5 | 12 | 16 | 16 | 17 | 17 | 17 | 22 | 22 |

Independent check: a midpoint-rule integral of the speed graph, 200,000 steps, agrees to 10⁻⁶ at every u *(arith,
scratch calculation)*. Ticks at u = 30: 180,351,360,000 at 24 fps and 180,531,711,360 at 23.976 *(arith)*. A
five-frame read centred on u = 30 sees source frames [16, 16, 17, 17, 17] by `LocalFrame` and [15, 16, 17, 18, 19]
by `SourceOrdinal`. Inverse: the first record frame showing source frame 17 solves v²/400 − 0.4v + 4.4 = 0, so
v = 80 − √4640 = 11.8825…, u = 29.8825…: a `Bracket`, and frame 30 is first *(arith)*. At 23.976 the frames are
identical and sound differs: source sample at u = 30 is 17.04 × 1001/24000 × 48000 = 34,114.08; at u = 48, 44,744.7.

Cheapest wrong: (1) interpolate source *position* linearly between key positions. Exact at u = 0, 18 and 48, so a
check sampled at keys passes; it gives 4.2 at u = 6 (frame 4, expected 5) and 16.5 at u = 30 (16, expected 17).
(2) Today's FC (W1) gives frame 30. (3) Instant speed × elapsed gives 10.2; endpoint average gives 20.1. (4) At
23.976 a map built in nominal-24 seconds shows the same frames, so a picture-only check passes, but plays sample
34,080 at u = 30 (34 early) and 44,700 at u = 48 (44 early) *(arith)*.

### F-B · Reverse boundary

(a) FC reverse flag, 2×, 24 fps constant-rate source, source-in frame 100, 10 record frames, source [100, 120). The
mirrored instant at u is 120 − 2u frames; `Before` gives 119, 117, 115, …, 101 *(arith)*. Cheapest wrong: mirror the
forward list (100, 102, …, 118 reversed). It passes "starts inside, decreases, ends at source-in" and fails at u = 0
(118 against 119). Dropping the open edge gives 120, one past the range (the #318 symptom F6's comment names).

(b) EC non-monotonic remap, keys (layer s → source s) (0, 0), (1, 1), (2, 0); 25 fps comp and footage of 50 frames.
Pieces [0, 25) forward and [25, 50) reverse, both `AtOrBefore` as E3 and E7 do today. Expected frames: u = 24 → 24,
u = 25 → 25, u = 26 → 24, u = 27 → 23, u = 49 → 1 *(arith)*. The preimage of source 0.5 s is `Many[0.5 s, 1.5 s]`;
E16 picks the first. Cheapest wrong: FC's `Before` on every negative slope gives 24, 24, 23, 22: a repeated frame at
the turn that looks right, and one frame off across the whole reverse piece.

### F-C · Hold

FC, 24 fps, clip on [0, 48) with source-in frame 100; Add Frame Hold at record frame 12 splits it. The right piece on
[12, 48) holds source frame 112 = 1,185,408,000,000 ticks *(arith)*, Hold Filters off. At u = 20:

- Current: picture 112; parameter clock frame 120.
- `LocalFrame(−2)` → u = 18: picture 112; parameter 118. From u = 13 → u = 11 (left piece): picture 111, param 111.
- `SourceOrdinal(−2)`: picture 110. Preimage of source frame 112: `Held([12, 48))`.
- With Hold Filters on: parameter clock 112 at every u of the right piece.

Key a gain +1 per frame on the parameter clock: a five-frame read at u = 20 must see five gains over one picture.
Cheapest wrong: resolve `LocalFrame` with the *current* parameter clock. On a hold it equals `Current` five times,
so "a freeze stays frozen" passes; the gain check fails.

### F-D · Variable-rate source with one long frame

Pictures at pts ms [0, 40, 80, 120, 200, 240, 280] (p0…p6; p3 lasts 80 ms), nominal 25 fps, sequence 25 fps, 100%.
Record frames u = 0…6 show p0, p1, p2, p3, **p3**, p4, p5 *(arith)*. At u = 4, `LocalFrame(−2…2)` reads
[p2, p3, p3, p4, p5] and `SourceOrdinal(−2…2)` around p3 reads [p1, p2, p3, p4, p5]. Cheapest wrong: ordinal =
nominal index floor(t·25) ± k, decoded at that nominal time. It returns [p2, p3, p3, p4, p5], identical to
`LocalFrame`, and passes every constant-rate file; at u = 3 its +1 neighbour is p3 again (expected p4). E9's
quarter-frame request shows the right picture here (170 ms → p3), so only an ordinal check catches it.

### F-E · Nested sequence at a different rate

Outer 24 fps; a child at 25 fps holding a 25 fps frame-labelled clip; nest at 100%, source-in 0. The child frame at u
is floor(25u/24): u = 11 → 11; u = 12 → 12 with child parameters at 12.5 frames in FC (F7); u = 23 → 23; u = 24 → 25.
Child frame 24 is never shown *(arith)*. "Two earlier" at u = 24: record → u = 22 → child 22; child clock → 23;
ordinal of the child's media → 23. EC with preserve rate evaluates the child at 12 at u = 12 (E4), without it at
12.5. Cheapest wrong: child frame index = outer frame index; exact whenever rates match, 24 instead of 25 here.

### F-F · Asymmetric picture and sound transition, one missing handle

24 fps and 48 kHz, 2,000 samples per frame *(arith)*. Clip A on R [0, 48), source [0, 48), media exactly 48 frames:
no tail handle. Clip B on R [48, 96), source-in 24. Picture: wipe, End at Cut, span [36, 48). Sound: exponential fade
(gains (1 − p)³ and 1 − (1 − p)³, plugins-filmcraft/crates/render/src/transitions.rs:109), Center at Cut, span
[36, 60). A carries a semi-transparent label over a third coloured track. Expected *(arith)*:

| Check | Expected |
|---|---|
| Picture at u = 42 | p = 1/2; A at source 42; B at source 24 − 6 = 18 |
| Sound progress at u = 42 | p = 1/4, independent of the picture |
| Sound A at u = 54 | `OutOfMedia(After, 6 frames = 12,000 samples)`; refused unless the slot says `Silence` |
| Sound B at u = 54 | source sample 60,000 |
| Impulse in A, source sample 95,000 (u = 47.5, p = 23/48) | gain 0.141285; reversed once 0.889983 |
| Impulse in B, source sample 52,000 (u = 50, p = 7/12) | gain 0.927662; reversed once 0.198495 |

Cheapest wrong: (1) ignore reverse on sound (W2, F13). With a constant-power fade the reversed gains are identical
(0.729864 and 0.793353 either way), so a constant-power test passes. (2) One shared progress clock taken from the
picture span: A's impulse gets (1/24)³ = 0.0000723 and B's gets 1.0. (3) Fill the missing handle by repeating A's last
picture, as F26 does today when a picture span crosses the cut: "picture present" passes while the sound is silent.

## 7. What stays impossible or refused

Cause classes: SDK operation, host change, policy, hardware, external dependency, missing information. Owners use
D19's host tasks (H1 EffectCraft, H2 FilmCraft, H3 PhotoCraft), the kit, and the owner for decisions.

| # | Refused | Cause | Owner | Deciding test |
|---|---|---|---|---|
| 1 | FC plugin reads on animated speed, until the general map | Host change | H2 | F-A, all nine u, picture and sound |
| 2 | Bezier or eased speed keys | SDK operation | H2, kit | map plus one-tick inverse, preview = export |
| 3 | Clip or layer clock frame steps | Policy | Kit | EC 200% echo, native against plugin |
| 4 | Ordinals without an index; nominal steps | Missing information | RH1, H1, H2 | F-D, substituted picture |
| 5 | Processed prefix at a `Held` or `Many` source instant | SDK operation | Kit | F-B(b), F-C with animated masks |
| 6 | Transition side with a shortfall under `Refuse` | Policy | Kit, H2 | F-F at u = 54 |
| 7 | Sound from a `Held` or `Many` endpoint | SDK operation | H2 | F-C clip as a sound endpoint |
| 8 | PhotoCraft temporal offers | Host change, missing information | H3 | D17 PC6 |
| 9 | Proxies at another rate | Host change (F30) | H2 | none until F30 changes |
| 10 | Ramps with Maintain Pitch | Host change (F17) | H2 | tone through F-A keeps pitch |
| 11 | Sound above 100× with picture uncapped (F14, F15 against F2) | Host change | H2 | 150× clip, A/V labels align |
| 12 | EC sound following remap and regions | Owner decision, host change | Owner, H1 | W7 at comp 0.48 s |
| 13 | Ramps in EDL and other interchange | External dependency | H2 | F-A to EDL refused, not flattened |
| 14 | Exact preimage of a ramp instant | SDK operation | Kit | F-A inverse is `Bracket`, never `One` |

Nothing in this domain is refused for hardware.

## 8. Objections

- **D24-O1 to D13a.** `Clocks.source: Option<ExactTime>` cannot say hold, many preimages or out of media; the
  resolver receives instants, not the map, so `Support` can silently clamp. *Withdrawn when* `ResolvedInput` carries
  `At`, `Preimage` and `TimeMap.revision`, and F-C and F-F resolve to `Held` and `OutOfMedia`, not instants.
- **D24-O2 to D13a.** "Reverse subtracts one native tick" is FC's rule; EC's negative remap slopes use at-or-before,
  so one global rule shifts EC by a frame. *Withdrawn when* the resolver takes `Lookup` per piece from the native and
  F-B(a) and F-B(b) both pass with one resolver.
- **D24-O3 to D13a.** `Need` and `Sample` are picture-only: no sound basis, no second sound endpoint and no handle
  shortfall (L-009). *Withdrawn when* `Need` gains a sample basis and endpoint addressing and F-F resolves four
  endpoints with independent progress.
- **D24-O4 to D04 r2.** §2 counts picture consumers only; sound mix, scrub, waveform and sound export are missing,
  yet a transition offer publishes to them. *Withdrawn when* D04's census lists FC and EC sound routes with
  dispositions and F-F's sound side is checked on each.

## 9. Requested investigations

1. **Picture beyond media, per reader.** Does every FC and EC reader clamp to an edge picture beyond media (F26, E9),
   or do some fail or go transparent? Inputs: FC `crates/codecs` and `crates/media`, EC `crates/media`. Exit: a table
   of reader → behaviour before start and past end, with file:line. Model: Sonnet 5.5, source reading.
2. **Rounding compatibility of the facade.** For FC's preset and typed speeds, where does exact `round(rel·s)` differ
   from f64 `round(rel as f64 · s)` within 24 h, and does any picture or sample choice change? Inputs: F2, F14, F19,
   two-decimal speed precision. Exit: maximum tick delta per speed and the first u where a picture changes, or proof
   none does. Model: Opus 5.5, arithmetic.
3. **EC sound semantics under remap.** What should a remapped layer, a protected-region precomp and a preserve-rate
   precomp sound like, and which EC sound consumers exist? Inputs: E3–E5, E13–E15, EC audio UI. Exit: consumer list
   with today's behaviour and a parity proposal for the owner. Model: Astra 6.3 High.
4. **Linked transition persistence.** Can `CraftLink` on an audio transition survive FC flat save, folder overlay,
   checkpoint and recovery (D19 H2) with partner ClipIds renumbered? Inputs: D19 §§1 and 4, FC
   `crates/format/src/project_folder`. Exit: a reader and writer matrix with one refusal or preservation per cell.
   Model: Opus 5.5.
