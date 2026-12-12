# The author SDK: ten plugins on paper

12 December 2026 · Design, not yet built · Companion to [sdk.md](sdk.md), under [the spine](00-spine.md)

Nothing here is built or compiled. These are the worked examples of the author SDK, moved out of sdk.md by D55. Every
call they use is defined in [sdk.md](sdk.md); where an example and sdk.md differ, sdk.md wins and the example is wrong.

Each is a whole package: `src/lib.rs`, the `Craft.toml` lines beyond `[package]`, and what the user sees. Every
call is defined in this chapter. `use craft_plugin::prelude::*;` is the first line of each file and
`craft_plugin::export!(plugin);` the last; they are shown once, in (a).

### (a) Glow, as a graph

The classic multi-pass glow of compositing hosts. No pixel code: the host fuses the blurs and runs them on the GPU
when there is one.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct GlowParams {
    #[param(range = 0.0..=1.0, default = 0.7)]
    threshold: f32,
    #[param(range = 0.0..=500.0, soft = 0.0..=120.0, default = 32.0, unit = Unit::Px)]
    radius: f32,
    #[param(range = 0.0..=8.0, soft = 0.0..=2.0, default = 1.0)]
    intensity: f32,
    #[param(default = Colour::WHITE)]
    tint: Colour,
    #[param(range = 1..=6, default = 3, static)]
    layers: u32,
}

struct Glow;

impl Entry for Glow {
    type Params = GlowParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Glow {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        if p.intensity <= 0.0 || p.radius <= 0.0 {
            return g.output(src);
        }
        let bright = g.multiply(g.highlights(src, p.threshold), g.constant(p.tint));
        let mut glow = g.empty();
        let mut radius = cx.px(p.radius);
        for _ in 0..p.layers {
            glow = g.add(glow, g.blur(bright, radius));
            radius *= 0.5;
        }
        g.output(g.add_scaled(src, glow, p.intensity / p.layers as f32))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).category("stylise").icon(Icon::asset("assets/glow.svg"))
}

craft_plugin::export!(plugin);
```

The user sees "Glow" under Stylise in EffectCraft, FilmCraft and PhotoCraft, with four animatable controls and a
layer count. Bounds grow by the radius, so the glow is not cut at the layer edge.

### (b) Ripple, a shader with no Rust

A distortion written as one WGSL function. The package has no `src/` and no Wasm.

```toml
[[shader]]
id = "ripple"
kind = "raster.effect"
file = "shaders/ripple.wgsl"
name = "Ripple"
category = "distort"
reach = { param = "amplitude" }
params = [
    { id = "centre", type = "point", default = "centre", name = "Centre" },
    { id = "amplitude", type = "length", default = 12.0, range = [0.0, 200.0], name = "Amplitude" },
    { id = "wavelength", type = "length", default = 80.0, range = [4.0, 2000.0], name = "Wavelength" },
    { id = "speed", type = "float", default = 1.0, range = [-10.0, 10.0], name = "Speed" },
]
```

```wgsl
fn effect(p: vec2<i32>) -> vec4<f32> {
    let at = vec2<f32>(p) + vec2<f32>(0.5);
    let away = at - params.centre;
    let distance = length(away);
    let phase = distance / params.wavelength - frame.seconds * params.speed;
    let push = sin(phase * 6.2831853) * params.amplitude;
    let direction = away / max(distance, 0.001);
    return src_sample((at + direction * push) / frame.size);
}
```

The user sees "Ripple" under Distort with a centre handle on the canvas and three sliders. `reach` tells the host
how far the function reads, so tiles and bounds are right.

### (c) Film grain, a kernel with SIMD

Grain must be identical on every machine and every render, so it is a CPU kernel. The plan computes the cell size
and the seed once; the kernel does four pixels per step.

```rust
use craft::simd::{self, F32x4, I32x4};

#[derive(Params)]
struct GrainParams {
    #[param(range = 0.0..=1.0, default = 0.25)]
    amount: f32,
    #[param(range = 0.5..=16.0, default = 1.5, unit = Unit::Px)]
    size: f32,
    #[param(default = true)]
    animate: bool,
    #[param(static, default = Seed::FIXED)]
    seed: Seed,
}

struct Grain;

impl Entry for Grain {
    type Params = GrainParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Grain {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        if p.amount <= 0.0 {
            return g.output(src);
        }
        let frame = if p.animate { cx.frame() as i32 } else { 0 };
        let seed = math::hash2(frame, 0, (cx.seed() ^ p.seed.value()) as u32);
        let cell = 1.0 / math::max(cx.px(p.size), 1.0);
        g.output(g.kernel("grain").input(src, Reach::None).args(&(cell, seed)).run())
    }

    fn kernels(k: &mut Kernels<Self>) {
        k.tile("grain", grain_tile);
    }
}

fn grain_tile(cx: &RunCx<'_, Grain>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()> {
    let (cell, seed) = *cx.args::<(f32, u32)>();
    let amount = cx.params().amount;
    let rect = out.rect();
    let luma = F32x4::new(0.2126, 0.7152, 0.0722, 0.0);
    let lanes = F32x4::new(0.0, 1.0, 2.0, 3.0);
    for y in rect.y0..rect.y1 {
        let cell_y = I32x4::splat((y as f32 * cell).floor() as i32);
        let input = simd::pixels(src[0].row(y));
        let output = simd::pixels_mut(out.row_mut(y));
        for (step, (quad_in, quad_out)) in input.chunks(4).zip(output.chunks_mut(4)).enumerate() {
            let x = F32x4::splat((rect.x0 + step as i32 * 4) as f32) + lanes;
            let cell_x = (x * F32x4::splat(cell)).floor().to_i32();
            let noise = (simd::hash2(cell_x, cell_y, seed).to_unit() - F32x4::splat(0.5)).to_array();
            for ((pixel, result), n) in quad_in.iter().zip(quad_out).zip(noise) {
                let alpha = pixel.lane(3);
                let level = (*pixel * luma).sum();
                let weight = math::max(4.0 * level * (alpha - level) / math::max(alpha, 1.0e-6), 0.0);
                let grain = F32x4::new(n, n, n, 0.0) * F32x4::splat(amount * weight);
                *result = (*pixel + grain).max(F32x4::splat(0.0));
            }
        }
    }
    Ok(())
}

fn plugin() -> Plugin {
    Plugin::new().effect("grain", Grain).category("noise")
}
```

The user sees "Grain" with amount, size, an animate switch and a seed. The grain is strongest in the midtones,
keeps its size at any preview resolution, and an export on another machine matches bit for bit.

### (d) Retime, with `temporal@1`

A speed change with frame blending or motion interpolation, as an effect. It binds only where the slot offers
`temporal@1`.

```rust
#[derive(Params)]
struct RetimeParams {
    #[param(range = 0.05..=4.0, default = 0.5)]
    speed: f32,
    #[param(default = Blend::Mix)]
    blend: Blend,
}

#[derive(ParamEnum, Clone, Copy, PartialEq)]
enum Blend {
    #[choice(id = "nearest")]
    Nearest,
    #[choice(id = "mix")]
    Mix,
    #[choice(id = "flow")]
    Flow,
}

struct Retime;

impl Entry for Retime {
    type Params = RetimeParams;
    type Access = ();
    type Ext = (Req<Temporal>,);
}

impl Raster for Retime {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let temporal = cx.require::<Temporal>();
        let Some(range) = inputs.source.time_range() else {
            return g.output(g.read(inputs.source));
        };
        let elapsed = cx.time() - range.start;
        let wanted = range.start + elapsed.scale(f64::from(p.speed), Round::NearestEven);
        let near = temporal.around(inputs.source, temporal.clamp(wanted));
        let before = temporal.at(g, inputs.source, near.before);
        if p.blend == Blend::Nearest || near.weight == 0.0 {
            return g.output(before);
        }
        let after = temporal.at(g, inputs.source, near.after);
        let blended = match p.blend {
            Blend::Flow => {
                let motion = g.flow(before, after);
                let forward = g.warp(before, motion, near.weight);
                let backward = g.warp(after, motion, near.weight - 1.0);
                g.mix(forward, backward, near.weight)
            }
            _ => g.mix(before, after, near.weight),
        };
        g.output(blended)
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("retime", Retime).category("time")
}
```

The user sees "Retime" under Time in EffectCraft and FilmCraft. PhotoCraft does not list it: its slots have no
other frames to offer. `temporal.clamp` keeps the read inside the ten-second window the extension allows.

### (e) Compressor, an `audio.effect`

A feed-forward compressor with an optional key input and a gain-reduction meter. It corresponds to the dynamics
plugin class of audio workstations.

```toml
[dependencies]
craft-plugin = { git = "<kit repository>", rev = "<kit revision>", features = ["dsp"] }
```

```rust
#[derive(Params)]
struct CompressorParams {
    #[param(range = -60.0..=0.0, default = -18.0, unit = Unit::Db, smooth = 20.ms())]
    threshold: f32,
    #[param(range = 1.0..=20.0, default = 4.0, taper = Taper::Log)]
    ratio: f32,
    #[param(range = 0.0001..=0.2, default = 0.01, unit = Unit::Seconds, taper = Taper::Log)]
    attack: f32,
    #[param(range = 0.005..=2.0, default = 0.15, unit = Unit::Seconds, taper = Taper::Log)]
    release: f32,
    #[param(range = 0.0..=24.0, default = 0.0, unit = Unit::Db, smooth = 20.ms())]
    makeup: f32,
}

#[derive(Default)]
struct Compressor {
    rate: f32,
    reduction: f32,
    gain: Reserved<[f32]>,
}

impl Entry for Compressor {
    type Params = CompressorParams;
    type Access = ();
    type Ext = ();
}

impl Audio for Compressor {
    type State = ();

    fn layout() -> AudioLayout {
        AudioLayout::effect().key_input().feed("reduction", FeedSpec::Meter(MeterKind::GainReduction))
    }

    fn prepare(&mut self, cx: &mut PrepareCx<'_, Self>) -> Result<Prepared> {
        self.rate = cx.sample_rate() as f32;
        self.reduction = 0.0;
        self.gain = cx.reserve::<f32>(cx.max_frames());
        Ok(Prepared { latency: 0, tail: Tail::None })
    }

    fn process(&mut self, block: &mut Block<'_, Self>) -> Status {
        let frames = block.frames();
        let p = block.params();
        let threshold = p.threshold.value();
        let slope = 1.0 - 1.0 / p.ratio.value();
        let makeup = p.makeup.value();
        let attack = dsp::smoothing_coefficient(p.attack.value(), self.rate);
        let release = dsp::smoothing_coefficient(p.release.value(), self.rate);
        let port = if block.connected(Port::KEY) { Port::KEY } else { Port::MAIN };
        let detector = block.input(port);
        for (frame, gain) in self.gain[..frames].iter_mut().enumerate() {
            let over = math::max(dsp::gain_to_db(detector.peak(frame)) - threshold, 0.0);
            let target = over * slope;
            let speed = math::select(target > self.reduction, attack, release);
            self.reduction += (target - self.reduction) * speed;
            *gain = dsp::db_to_gain(makeup - self.reduction);
        }
        let (input, mut output) = block.io(Port::MAIN);
        for channel in 0..output.channels() {
            dsp::multiply(output.channel_mut(channel), input.channel(channel), &self.gain[..frames]);
        }
        block.feed("reduction").meter(self.reduction);
        Status::Continue
    }

    fn reset(&mut self) {
        self.reduction = 0.0;
    }
}

fn plugin() -> Plugin {
    Plugin::new().audio_effect("compressor", Compressor::default).category("dynamics")
}
```

The user sees "Compressor" on a track in SoundCraft, LoopCraft and FilmCraft, with five automatable controls, a
side-chain selector the host adds because of the key input, and a gain-reduction meter in the generated editor.
`process` allocates nothing: the gain buffer was reserved in `prepare`.

### (f) Doubled words, a `text.checker` with a fix

Flags "the the" and offers to remove the repeat. It needs the `doc-text` feature and gets one permission,
`document.propose`.

```rust
#[derive(Default)]
struct DoubledWords;

impl Entry for DoubledWords {
    type Params = ();
    type Access = (Propose<text::Replace>,);
    type Ext = ();
}

impl TextChecker for DoubledWords {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, para: &Paragraph<'_>) -> Result<Vec<TextFinding>> {
        let mut findings = Vec::new();
        let mut previous: Option<(usize, &str)> = None;
        for (start, word, ends_clause) in words(para.text()) {
            if let Some((last_start, last)) = previous {
                if word.len() > 1 && last.to_lowercase() == word.to_lowercase() {
                    let repeat = para.anchor(last_start + last.len()..start + word.len());
                    let fix = cx.fix(t!("doubled.fix"), |tx| tx.text()?.replace(repeat, ""))?;
                    let place = para.anchor(start..start + word.len());
                    findings.push(
                        TextFinding::warning("doubled-word", t!("doubled.message", word = word), place).fix(fix),
                    );
                }
            }
            previous = (!ends_clause).then_some((start, word));
        }
        Ok(findings)
    }
}

fn words(text: &str) -> impl Iterator<Item = (usize, &str, bool)> {
    let mut offset = 0;
    text.split_inclusive(char::is_whitespace).filter_map(move |piece| {
        let start = offset;
        offset += piece.len();
        let token = piece.trim_end();
        let word = token.trim_end_matches(|c: char| !c.is_alphanumeric());
        (!word.is_empty()).then_some((start, word, word.len() < token.len()))
    })
}

fn plugin() -> Plugin {
    Plugin::new().text_checker("doubled-words", DoubledWords::default)
}
```

The user sees an underline on the second word in WordCraft, in DesignCraft text frames and in any other text slot.
The context menu offers "Remove repeated word". Accepting it is the user's act and the app applies it; the plugin
never edits. Offsets are UTF-8 byte offsets inside the paragraph, and the anchor ties them to the revision, so a
fix made for old text is refused, not misapplied.

### (g) Distribute, a command with typed questions

Spaces the selected objects evenly, or by a gap the user types or picks. One undo step, and it replays in a macro
with the recorded answers.

```rust
#[derive(Params, Default)]
struct DistributeArgs {
    #[param(default = Axis::Horizontal)]
    axis: Axis,
}

#[derive(ParamEnum, Clone, Copy, PartialEq, Default)]
enum Axis {
    #[default]
    #[choice(id = "horizontal")]
    Horizontal,
    #[choice(id = "vertical")]
    Vertical,
}

struct Distribute;

impl Entry for Distribute {
    type Params = DistributeArgs;
    type Access = (common::SelectedBounds, common::Translate);
    type Ext = ();
}

impl Command for Distribute {
    fn run(&self, cx: &mut CommandCx<'_, Self>, args: &DistributeArgs) -> Result<()> {
        let rows = cx.doc().selection()?.nodes().project(common::BOUNDS).all()?;
        if rows.len() < 3 {
            return Err(Error::user(t!("distribute.need-three")));
        }
        let mut items = Vec::with_capacity(rows.len());
        for node in &rows {
            let bounds = node.get(common::BOUNDS)?;
            let (start, end) = match args.axis {
                Axis::Horizontal => (bounds.x0, bounds.x1),
                Axis::Vertical => (bounds.y0, bounds.y1),
            };
            items.push((node.id(), start, end));
        }
        items.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (first, last) = (items[0].1, items[items.len() - 1].2);

        let modes = [
            ChoiceItem::new("even", t!("distribute.even")),
            ChoiceItem::new("fixed", t!("distribute.fixed")),
        ];
        let Answer::Given(mode) = cx.ask(AskChoice::new(t!("distribute.mode"), &modes))? else {
            return Ok(());
        };
        let gap = if mode == "fixed" {
            let Answer::Given(length) = cx.ask(AskDistance::new(t!("distribute.gap")))? else {
                return Ok(());
            };
            length.px()
        } else {
            let used: f64 = items.iter().map(|item| item.2 - item.1).sum();
            (last - first - used) / (items.len() - 1) as f64
        };

        cx.doc().edit(t!("distribute.undo"), |tx| {
            let mut cursor = first;
            for (id, start, end) in &items {
                let shift = cursor - start;
                let delta = match args.axis {
                    Axis::Horizontal => Vec2::new(shift, 0.0),
                    Axis::Vertical => Vec2::new(0.0, shift),
                };
                tx.translate(*id, delta)?;
                cursor += end - start + gap;
            }
            Ok(())
        })
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .command("distribute", Distribute)
        .menu("arrange.distribute")
        .when(Selected::at_least(3))
}
```

The user sees Arrange › Distribute, enabled with three or more objects selected. A small form asks for the axis.
The prompt line asks "Even or fixed?" and, for fixed, for a gap that can be typed or picked with two clicks.
Undo restores every object in one step. The permission shown at enable is "read and change the selection".

### (h) Stabilise: a job, placement data and an effect

Three parts in one package. A button on the effect starts a job. The job reads the layer's frames, measures
motion and writes a track into the placement. The effect is pure: it reads the track and shifts the frame.

```rust
#[derive(Data, Clone, Default)]
#[data(id = "track", version = 1)]
struct TrackData {
    start: Time,
    step: Time,
    offsets: Vec<[f32; 2]>,
}

#[derive(Params)]
struct StabiliseParams {
    #[param(handle = rect(Space::Layer))]
    region: Rect,
    #[param(action = "track")]
    analyse: Button,
    #[param(range = 0.0..=1.0, default = 1.0)]
    strength: f32,
}

struct Stabilise;

impl Entry for Stabilise {
    type Params = StabiliseParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Stabilise {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        let Some(track) = cx.data::<TrackData>() else {
            return g.output(src);
        };
        let index = (cx.time() - track.start).count / track.step.count.max(1);
        let Some(offset) = usize::try_from(index).ok().and_then(|i| track.offsets.get(i)) else {
            return g.output(src);
        };
        let amount = f64::from(cx.params().strength * cx.scale());
        let shift = Vec2::new(f64::from(-offset[0]), f64::from(-offset[1])) * amount;
        g.output(g.transform(src, Transform2::translate(shift)))
    }
}

#[derive(Default)]
struct Track;

impl Entry for Track {
    type Params = ();
    type Access = (media::OwnFrames, common::OwnData);
    type Ext = ();
}

impl Job for Track {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, _args: &()) -> Result<JobOutcome> {
        let placement = cx.target().ok_or_else(|| Error::user(t!("track.no-layer")))?;
        let region = placement.params::<StabiliseParams>()?.region;
        let (span, step) = (placement.span(), placement.frame_duration());
        let frames = span.steps(step);
        let mut offsets = Vec::with_capacity(frames);
        let mut drift = [0.0f32; 2];
        let mut previous = None;
        for index in 0..frames {
            if cx.cancelled() {
                return Err(cx.cancel());
            }
            let time = span.start + step * index as i64;
            let frame = cx.media().frame(placement.input(), time, FrameSize::Longest(960))?;
            if let ReadState::Ready(frame) = frame {
                if let Some(last) = &previous {
                    let motion = cx.services().flow(last, &frame)?.mean(region);
                    drift = [drift[0] + motion[0], drift[1] + motion[1]];
                }
                previous = Some(frame);
            }
            offsets.push(drift);
            cx.progress(index as f32 / frames as f32, t!("track.progress"));
        }
        let track = TrackData { start: span.start, step, offsets };
        cx.doc().edit(t!("track.undo"), |tx| tx.set_placement_data(&placement, &track))?;
        Ok(JobOutcome::Done)
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("stabilise", Stabilise)
        .data::<TrackData>()
        .job("track", Track::default)
}
```

The user adds "Stabilise", drags the region rectangle on the canvas and presses Analyse. The job appears in the
app's job list with progress and a cancel button. When it ends, the layer is steady, the track is saved with the
document, and undo removes it. Nothing asks for a permission: the job reads only its own layer and writes only
its own placement.

### (i) Ruler: a tool, an overlay and a panel with a canvas

A measuring tool. Dragging in the viewport draws a line with its length. A panel lists the measurements as bars;
clicking a bar removes it. The tool and the panel share a host-owned canvas record (D117). A drag stays
private until release. Both entries receive snapshots bound to the canvas where the measurement was taken.

```rust
const LINES: SessionRecord<Measurements> = SessionRecord::canvas("lines", 1);

#[derive(Data, Clone, Default)]
struct Measurements {
    last_id: u64,
    lines: Vec<(u64, Point2, Point2)>,
}

#[derive(Default)]
struct Ruler {
    live: Option<(Point2, Point2)>,
}

impl Entry for Ruler {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl Tool for Ruler {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, _tx: &mut GestureTx<'_, Self>) -> Result<()> {
        if let Some(Err(_)) = cx.record_result(LINES) {
            self.live = None;
            return Err(Error::user(t!("ruler.retry")));
        }
        match g.phase() {
            Phase::Begin | Phase::Update => self.live = Some((g.start(), g.latest())),
            Phase::Cancel => self.live = None,
            Phase::Commit => {
                if let Some(line) = self.live.take() {
                    let snapshot = cx.record(LINES);
                    let revision = snapshot.revision();
                    let mut next = snapshot.value().clone();
                    next.last_id = next.last_id.checked_add(1)
                        .ok_or_else(|| Error::user(t!("ruler.limit")))?;
                    next.lines.push((next.last_id, line.0, line.1));
                    cx.update_record(LINES, revision, next);
                }
            }
        }
        Ok(())
    }

    fn overlay(&mut self, cx: &ToolCx<'_, Self>, _view: &Viewport, marks: &mut Marks<'_>) {
        marks.space(Space::Document);
        let snapshot = cx.record(LINES);
        let saved = snapshot.value().lines.iter().map(|&(_, a, b)| (a, b));
        for (from, to) in saved.chain(self.live.iter().copied()) {
            marks.line(from, to);
            marks.label(to, Text::data(format!("{:.1} px", (to - from).length())));
        }
    }
}

#[derive(Default)]
struct MeasurePanel;

impl Entry for MeasurePanel {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl View for MeasurePanel {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        cx.watch(Topic::Record(LINES.id()));
        if let Some(Err(_)) = cx.record_result(LINES) {
            ui.label(t!("ruler.retry"));
        }
        let snapshot = cx.record(LINES);
        let revision = snapshot.revision();
        let mut next = snapshot.value().clone();
        let lengths: Vec<f64> =
            next.lines.iter().map(|(_, from, to)| (*to - *from).length()).collect();
        if lengths.is_empty() {
            ui.label(t!("ruler.empty"));
            return;
        }
        let longest = lengths.iter().copied().fold(1.0e-9, f64::max);
        let canvas = ui.canvas(Size::fill_width(24.0 * lengths.len() as f64), |c| {
            for (row, length) in lengths.iter().enumerate() {
                let top = 24.0 * row as f64;
                let bar = Rect::new(0.0, top + 4.0, c.width() * length / longest, top + 20.0);
                c.rect(bar).fill(Ink::Accent);
                c.text(Point2::new(6.0, top + 16.0), Text::data(format!("{length:.1} px")));
                c.hit(next.lines[row].0, Hit::rect(bar))
                    .cursor(Cursor::Pointer)
                    .role(Role::Button)
                    .name(t!("ruler.remove", index = row + 1));
            }
        });
        for event in canvas.events() {
            if let CanvasEvent::Click { hit, .. } = event {
                if let Some(index) = next.lines.iter().position(|line| line.0 == hit) {
                    next.lines.remove(index);
                    cx.update_record(LINES, revision, next);
                    return;
                }
            }
        }
        if ui.button(t!("ruler.clear")).clicked() {
            next.lines.clear();
            cx.update_record(LINES, revision, next);
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .record(LINES, &["ruler", "measurements"], &["ruler", "measurements"])
        .tool("ruler", Ruler::default)
        .cursor(Cursor::Crosshair)
        .samples(Samples::Latest)
        .shortcut("R")
        .panel("measurements", MeasurePanel::default)
        .menu("window.panels")
}
```

The user sees a Ruler tool in the toolbar of every app with a canvas, and a Measurements panel. Lines stay on the
canvas while the tool is active. Each bar is a button to a screen reader, with a name. The package asks for no
permission at all. Bind each hit to the displayed record revision. Discard a click from an older revision
before dispatch. A concurrent write fails the host comparison. Keep the winning snapshot and surface a retry
notice to the losing writer. Never apply a stale row number to a fresh list. Closing the canvas retires the record.

### (j) One package, three apps

One build, three entries, each binding where its kind is offered.

```rust
#[derive(Params)]
struct VignetteParams {
    #[param(handle = point(Space::Layer), default = Point2::CENTRE)]
    centre: Point2,
    #[param(range = 0.0..=4000.0, default = 300.0, unit = Unit::Px)]
    inner: f32,
    #[param(range = 0.0..=8000.0, default = 900.0, unit = Unit::Px, min_from = inner)]
    outer: f32,
    #[param(range = 0.0..=1.0, default = 0.6)]
    amount: f32,
    #[param(default = Colour::BLACK)]
    tint: Colour,
}

struct Vignette;

impl Entry for Vignette {
    type Params = VignetteParams;
    type Access = ();
    type Ext = (Opt<AuxChannels>,);
}

impl Raster for Vignette {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        let ramp = g.ramp(Ramp::radial(cx.to_pixels(p.centre), cx.px(p.inner), cx.px(p.outer)));
        let edge = match cx.optional::<AuxChannels>().and_then(|aux| aux.plane(g, Plane::Depth)) {
            Some(depth) => g.multiply(ramp, depth),
            None => ramp,
        };
        let dark = g.multiply(src, g.constant(p.tint));
        g.output(g.blend(src, g.mask(dark, edge), BlendMode::Over, p.amount))
    }
}

fn ease_out_back(t: f64, overshoot: f64) -> f64 {
    let u = t - 1.0;
    1.0 + u * u * ((overshoot + 1.0) * u + overshoot)
}

struct NumberItems;

impl Entry for NumberItems {
    type Params = ();
    type Access = (common::SelectedNames, common::SetName);
    type Ext = ();
}

impl Command for NumberItems {
    fn run(&self, cx: &mut CommandCx<'_, Self>, _args: &()) -> Result<()> {
        let items = cx.doc().selection()?.nodes().project(common::NAME).all()?;
        cx.doc().edit(t!("number.undo"), |tx| {
            for (index, node) in items.iter().enumerate() {
                let name = format!("{:03} {}", index + 1, node.get(common::NAME)?);
                tx.set(node.id(), common::NAME, name)?;
            }
            Ok(())
        })
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("vignette", Vignette)
        .function("ease-out-back", ease_out_back)
        .args(&["t", "overshoot"])
        .command("number-items", NumberItems)
        .menu("edit.rename")
}
```

| Entry | Kind | Binds in | What differs by app |
|---|---|---|---|
| `vignette` | `raster.effect` | EffectCraft, FilmCraft, PhotoCraft | Where the slot offers `aux-channels@1` with a depth plane, the vignette follows depth. Elsewhere it is flat |
| `ease-out-back` | `expr.function`, `table.function` | EffectCraft and AniCraft expressions, GridCraft formulas | The spelling of the call: `ease_out_back(..)` or `EASE_OUT_BACK(..)` |
| `number-items` | `command` | Every app that serves the common node model | The menu path resolves to each app's own Edit menu |

GridCraft shows the package with two usable entries, the function and the command, and notes the effect as "for
other Craft apps". Nothing in the code names an app.
