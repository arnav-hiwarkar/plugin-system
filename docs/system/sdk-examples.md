# The author SDK in twelve examples

**Revision 2 · 13 December 2026.** These API 4 designs apply D45, D51, D54–55, D57–61, D78, D81–82,
D86, D99, D102, D106, D109–110, D117–123, D154, D181 and D194. The [SDK](sdk.md) defines the author calls.
[Tooling](tooling.md) defines package fields and [UI](ui.md) defines widgets and drawing. All checks below are
expected results for future fixtures. No plugin here has been compiled or run.

Each letter stands alone. For each Rust package use the prelude and export shown in (a), with the pinned
dependency from SDK §1.2. Enable `dsp` for (e) and (l), `doc-text` for (f). Supply `[package]` with a distinct
reverse-DNS ID, name, description and license in `Craft.toml`. Supply `entry.<id>.name`, `param.<id>.name` and
the message keys used by `t!` in `locales/en.toml`. Only the extra tables are shown. The shader in (b) has no
Rust scaffold. Each host binds and enables entries independently against its target offer.

### (a) Glow, as a graph

Extract highlights once and add light at successively smaller radii. The host chooses tiling, fusion and device.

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
        g.output(g.add_light(src, glow, p.intensity / p.layers as f32))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).category("stylise")
}

craft_plugin::export!(plugin);
```

Try the same digest in EffectCraft and FilmCraft. Zero intensity preserves every channel. A bright pixel
near the edge should light a neighbouring transparent pixel across a tile boundary. Check both RGB and the
coverage raised by `add_light`. The largest blur sets the reach. Keep the layer count static.

#### Local model variant

Keep Glow available. Register a second effect `soften` for hosts with `inference@1`. For this
fixture use a self-contained opset 13 graph with one depthwise `Conv`, three groups, stride one,
one zero pad on each side, no bias. Each of the three f32 kernels is the outer product of [1,2,1]
with itself divided by 16. Use fixed [1,3,256,256] ports. This tests the model route with an
independently computable answer. It makes no claim about learned denoising.

```toml
[[asset]]
id = "denoise"
kind = "asset.model"
file = "assets/denoise.onnx"
name = "Soften fixture"
licence = "example-weights-1"

[[entry.soften.models]]
asset = "denoise"
required = true
inputs = ["noisy"]
outputs = ["clean"]
image = { axes = "NCHW", channels = "RGB", space = "linear-srgb", alpha = "preserve-straight", scale = 1, border = "zero" }
```

```rust
struct Soften;

impl Entry for Soften {
    type Params = ();
    type Access = ();
    type Ext = (Req<Inference>,);
}

impl Raster for Soften {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let inference = cx.require::<Inference>();
        let model = inference.model("denoise")?;
        let src = g.read(inputs.source);
        let clean = inference.infer(g, &model, &[src]).tile(256).output("clean")?;
        g.output(clean)
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).effect("soften", Soften)
}
```

Replace (a)'s registration function in this variant. Convert to straight linear RGB, zero RGB at
zero alpha and reapply original coverage on return. For this convolution the host derives a one-pixel halo per side, leaving 254 interior pixels in a 256-pixel tile. For a 509 × 255 opaque black frame put one white pixel at (253,253). Expect ¼ there, ⅛ immediately right and 1/16 diagonally across the seam. Compare with the same full-grid convolution including the last padded row and column. A deliberately short internal halo must fail the oracle. Disable the model and reopen with the same
placement. Glow still works, Soften retains its pin and cannot export a new result.

### (b) Ripple, a shader with no Rust

A distortion written as one WGSL function. The package has no `src/` and no Wasm.

```toml
[[shader]]
id = "ripple"
kind = "raster.effect"
file = "shaders/ripple.wgsl"
interface = "image"
time-dependent = true
name = "Ripple"
category = "distort"
reach = 201
params = [
    { id = "centre", type = "point", default = [0.5, 0.5], space = "frame", name = "Centre" },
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
    let phase = distance / max(params.wavelength, 0.001) - frame.seconds * params.speed;
    let push = sin(phase * 6.2831853) * min(params.amplitude, 200.0);
    let direction = away / max(distance, 0.001);
    return src_sample(frame_uv(p) + direction * push / vec2<f32>(frame.size));
}
```

The build wraps `effect` in `craft_pixel`. Cap displacement at 200 render pixels even when enlarged and
allow one more for the bilinear neighbour. Compare a crop at a nonzero origin with the same full-frame
pixels. Advance time with speed enabled to catch a missing time dependency.

### (c) Film grain, a kernel with SIMD

A CPU tile kernel hashes absolute cells in groups of four. The plan computes cell size and seed once.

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
    #[param(static, default = 1, range = 0..=65535)]
    seed: u32,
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
        let seed = math::hash2(frame, 0, cx.seed() as u32 ^ p.seed);
        let cell = 1.0 / math::max(cx.px(p.size), 1.0);
        g.output(g.kernel("grain").input(src, Reach::None).args(&(cell, seed)).run())
    }

    fn kernels(k: &mut Kernels<Self>) {
        k.tile("grain", grain_tile);
    }
}

fn grain_tile(cx: &RunCx<'_, Grain>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()> {
    let (cell, seed) = *cx.args::<(f32, u32)>();
    let [source] = src else { return Err(Error::invalid(t!("grain.input"))); };
    let amount = cx.params().amount;
    let rect = out.rect();
    let luma = F32x4::new(0.2126, 0.7152, 0.0722, 0.0);
    let lanes = I32x4::new(0, 1, 2, 3);
    for y in rect.y0..rect.y1 {
        let cell_y = I32x4::splat((y as f32 * cell).floor() as i32);
        let input = simd::pixels(source.row(y));
        let output = simd::pixels_mut(out.row_mut(y));
        for (step, (quad_in, quad_out)) in input.chunks(4).zip(output.chunks_mut(4)).enumerate() {
            let first = i64::from(rect.x0) + step as i64 * 4;
            let x = (I32x4::splat(first as i32) + lanes).to_f32();
            let cell_x = (x * F32x4::splat(cell)).floor().to_i32();
            let noise = (simd::hash2(cell_x, cell_y, seed).to_unit() - F32x4::splat(0.5)).to_array();
            for ((pixel, result), n) in quad_in.iter().zip(quad_out).zip(noise) {
                let alpha = pixel.lane(3);
                let level = (*pixel * luma).sum();
                let weight = math::max(4.0 * level * (alpha - level) / math::max(alpha, 1.0e-6), 0.0);
                let grain = F32x4::new(n, n, n, 0.0) * F32x4::splat(amount * weight);
                *result = *pixel + grain;
            }
        }
    }
    Ok(())
}

fn plugin() -> Plugin {
    Plugin::new().effect("grain", Grain).category("noise")
}
```

Compare a seven-pixel row with the same row split after pixel three, including a negative origin.
The leftover lanes must write exactly once. With animation off, equal inputs, scale and seed must give
equal output across frames. Preserve alpha and signed working RGB. Qualify cross-engine agreement separately.

### (d) Retime, with `temporal@1`

A speed change with frame blending or motion interpolation, as an effect. It binds only where the slot offers
`temporal@1`.

```rust
#[derive(Params)]
struct RetimeParams {
    #[param(range = 0.05..=4.0, default = 0.5, static)]
    speed: f64,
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
        let Some(wanted) = inputs.source.source_time() else {
            return g.output(g.read(inputs.source));
        };
        let near = temporal.around(inputs.source, wanted)?;
        let read = |time: Time| {
            if temporal.clamp(time) == time {
                temporal.at(g, inputs.source, time)
            } else {
                temporal.anchor(g, inputs.source, time)
            }
        };
        if p.blend == Blend::Nearest || near.weight == 0.0 {
            return g.output(read(if near.weight < 0.5 { near.before } else { near.after }));
        }
        let a = read(near.before);
        let b = read(near.after);
        let blended = match p.blend {
            Blend::Flow => g.frame_blend(a, b, near.weight, Some((g.flow(a, b), g.flow(b, a))), 32.0),
            _ => g.mix(a, b, near.weight),
        };
        g.output(blended)
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("retime", Retime)
        .time_map(TimeMap::Speed(RetimeParams::SPEED))
        .category("time")
}
```

Use a constant speed about the admitted source span start. The host resolves the declared map once
([D131](compute.md#time-dependencies)). On a held source the output key clock may advance while
`wanted` remains fixed. Multiplying `cx.time()` by speed here would use the wrong clock and could
retime a second time. At weight 0.75 Nearest chooses the later frame. Flow uses both directions with confidence and
a 32 px displacement bound. A distant pair uses two of `temporal.anchors` (4 per step) instead of truncating
the requested time to `temporal.window` (±10 s). Test unequal frame intervals and a still. A request past the
half-open source span fails visibly. This effect leaves clip duration and sound alone.

### (e) Compressor, an `audio.effect`

A feed-forward compressor uses the track layout. Require a slot with a key port and a meter feed.
The user can leave the key disconnected. `AudioLayout::effect()` inherits its main channels from the track.
Explicit `Channels` belong on fixed buses such as the instrument output in (l).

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
    threshold: Reserved<[f32]>,
    ratio: Reserved<[f32]>,
    attack: Reserved<[f32]>,
    release: Reserved<[f32]>,
    gain: Reserved<[f32]>,
}

impl Entry for Compressor {
    type Params = CompressorParams;
    type Access = ();
    type Ext = (Req<Sidechain>, Req<Telemetry>);
}

impl Audio for Compressor {
    type State = ();

    fn layout() -> AudioLayout {
        AudioLayout::effect().key_input().feed("reduction", FeedSpec::Meter(MeterKind::GainReduction))
    }

    fn prepare(&mut self, cx: &mut PrepareCx<'_, Self>) -> Result<Prepared> {
        self.rate = cx.sample_rate() as f32;
        self.reduction = 0.0;
        let n = cx.max_frames();
        self.threshold = cx.reserve::<f32>(n);
        self.ratio = cx.reserve::<f32>(n);
        self.attack = cx.reserve::<f32>(n);
        self.release = cx.reserve::<f32>(n);
        self.gain = cx.reserve::<f32>(n);
        Ok(Prepared { latency: 0, tail: Tail::None })
    }

    fn process(&mut self, block: &mut Block<'_, Self>) -> Status {
        let frames = block.frames();
        let p = block.params();
        p.threshold.fill(&mut self.threshold[..frames]);
        p.ratio.fill(&mut self.ratio[..frames]);
        p.attack.fill(&mut self.attack[..frames]);
        p.release.fill(&mut self.release[..frames]);
        p.makeup.fill(&mut self.gain[..frames]);
        let port = if block.connected(Port::KEY) { Port::KEY } else { Port::MAIN };
        let detector = block.input(port);
        for (frame, gain) in self.gain[..frames].iter_mut().enumerate() {
            let over = math::max(dsp::gain_to_db(detector.peak(frame)) - self.threshold[frame], 0.0);
            let target = over * (1.0 - 1.0 / self.ratio[frame]);
            let seconds = if target > self.reduction { self.attack[frame] } else { self.release[frame] };
            self.reduction += (target - self.reduction) * dsp::smoothing_coefficient(seconds, self.rate);
            *gain = dsp::db_to_gain(*gain - self.reduction);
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

The host supplies `Timed` records with an `offset` and an `event`. The parameter tracks already include
the `Param` and `ParamRamp` variants of `Event`. Filling the prepared slices applies each change once,
even halfway through a block. Keep the original ramp phase across spans.
The gain slice starts as makeup dB and ends as a linear multiplier. One detector links all main channels.
Use the DSP conversions on targets where `cx.flushes_denormals()` is false too.

Test a silent key against a loud main input, disconnect it and repeat. Split a ramp across callbacks,
insert an empty block and compare with one uninterrupted render. Reset must clear gain reduction.
Keep valid late output for an open destination. Compare against `audio.deadline` (the path's device period).
Two calls that each take 70% of one cycle must show a 140% peak on `audio.meter` without bypass.
A missed helper slot gets aligned dry sound for that slot. Only a trap or CPU-time stop bypasses the placement.

### (f) Doubled words, a `text.checker` with a fix

Check only the selected paragraph slice. The offer and consent must cover selected body text
(`document.read`) and a reviewed replacement (`document.propose`), as in [permissions §3](permissions.md).

```rust
#[derive(Default)]
struct DoubledWords;

impl Entry for DoubledWords {
    type Params = ();
    type Access = (text::SelectedText, Propose<text::ReplaceRange>);
    type Ext = ();
}

impl TextChecker for DoubledWords {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, para: &Paragraph<'_>) -> Result<Vec<TextFinding>> {
        let mut findings = Vec::new();
        let text = para.text();
        let mut previous: Option<(usize, &str)> = None;
        let mut start = 0;
        for piece in text.split_inclusive(char::is_whitespace) {
            let word = piece.trim_end();
            let end = start + word.len();
            if let Some((last_start, last)) = previous {
                let left = last_start > 0 || para.starts_paragraph();
                let right = end < text.len() || para.ends_paragraph();
                if left && right && word.chars().count() > 1 && word.eq_ignore_ascii_case(last) {
                    if findings.len() == 128 {
                        return Err(Error::new(ErrorCode::TooLarge, t!("doubled.shorten")));
                    }
                    let evidence = para.anchor(last_start..end)?;
                    let repeat = para.anchor(last_start + last.len()..end)?;
                    let fix = cx.fix(t!("doubled.fix"), |tx| {
                        tx.text()?.replace(repeat, text::Fragment::plain(""))
                    })?;
                    findings.push(TextFinding::new(evidence, "doubled-word", t!("doubled.message")).fix(fix));
                }
            }
            previous = (piece.ends_with(' ') && !word.is_empty() && word.chars().all(char::is_alphanumeric))
                .then_some((start, word));
            start += piece.len();
        }
        Ok(findings)
    }
}

fn plugin() -> Plugin {
    Plugin::new().text_checker("doubled-words", DoubledWords::default)
}
```

The split supplies whitespace inside the slice. At an exposed edge require an admitted
paragraph boundary. Selecting just “the the” in “the theater” or “breathe the” must give no fix.
Do not expand the read. For a complete “the the”, anchor both words as evidence. Delete only the separating
space and the repeat.
The narrow rule folds ASCII case, keeps UTF-8 byte offsets and skips punctuation, tabs and multiple
spaces. Test “été été” and “the — the”. Refuse a result beyond `fix.findings` (128 per page).
The host checks boundaries, revision, protected runs and evidence again on acceptance. Changing the first
word invalidates the fix even if the deletion range still matches. Recheck after accepting one of two
overlapping findings in “the the the”. Only the host can apply a fix.

A different checker correcting “teh cat” must preserve the bold noun and italic
article. With `Propose<text::RewriteRange>` and “teh cat” from `para.text()`, use the original byte
boundaries. The provider returns the fix on a finding anchored to the whole phrase.

```rust
let evidence = para.anchor(0..7)?;
let target = para.anchor(0..7)?;
let article = para.anchor(0..3)?;
let rest = para.anchor(3..7)?;
let fix = cx.fix(t!("article.fix"), |tx| {
    tx.text()?.rewrite(target, &[
        text::RewritePiece::Replace(article, "the".into()),
        text::RewritePiece::Keep(rest),
    ])
})?;
findings.push(TextFinding::new(evidence, "article", t!("article.message")).fix(fix));
```

Only the article changes under tracking. If “te” and “h” have different native
styles, refuse this proposal. Test an accent split across two styled runs and a
repeated word elsewhere. A stale finding must never relocate to the other word.
See [D145](document-api.md#preserving-mixed-formatting).

### (g) Distribute, a command with typed questions

Measure the selection or arrange it. Ask for the axis in the generated form. Use a core choice for the
mode. For the gap, accept a distance or the Even keyword to distribute free space. Require `prompts@1` for that route.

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

#[derive(Projection)]
struct Extent {
    #[prop(common::BOUNDS)]
    bounds: Rect,
}

fn interval(bounds: Rect, axis: Axis) -> (f64, f64) {
    match axis {
        Axis::Horizontal => (bounds.x0, bounds.x1),
        Axis::Vertical => (bounds.y0, bounds.y1),
    }
}

struct Distribute;

impl Entry for Distribute {
    type Params = DistributeArgs;
    type Access = (common::SelectedBounds, common::Translate);
    type Ext = (Req<Prompts>,);
}

impl Command for Distribute {
    fn run(&self, cx: &mut CommandCx<'_, Self>, args: &DistributeArgs) -> Result<()> {
        let modes = [
            ChoiceItem::new("measure", t!("distribute.measure")),
            ChoiceItem::new("arrange", t!("distribute.arrange")),
        ];
        let Answer::Given(mode) = cx.ask(AskChoice::new(t!("distribute.mode"), &modes))? else {
            return Ok(());
        };
        if mode == "measure" {
            let rows = cx.doc().selection()?.nodes().project::<Extent>()?.collect_all()?;
            let total: f64 = rows.into_iter().map(|row| {
                let (a, b) = interval(row.bounds, args.axis);
                b - a
            }).sum();
            cx.report(Report::info(t!("distribute.total", pixels = total)));
            return Ok(());
        }

        let options = [ChoiceItem::new("even", t!("distribute.even"))];
        let gap = match cx.ask(AskDistance::new(t!("distribute.gap")).keywords(&options))? {
            Answer::Given(length) => Some(length.px()),
            Answer::Keyword(_) => None,
            Answer::Cancelled => return Ok(()),
        };

        let doc = cx.doc();
        let mut page = doc.selection()?.nodes().page()?;
        let mut items = Vec::new();
        loop {
            for node in page.iter() {
                if items.len() == 1000 {
                    return Err(Error::new(ErrorCode::TooLarge, t!("distribute.limit")));
                }
                let (a, b) = interval(node.get(common::BOUNDS)?, args.axis);
                page.pin(node.id())?;
                items.push((node.id(), a, b));
            }
            match page.more()? {
                Some(next) => page = next,
                None => break,
            }
        }
        if items.len() < 3 {
            return Err(Error::user(t!("distribute.need-three")));
        }
        items.sort_by(|a, b| a.1.total_cmp(&b.1));
        let first = items[0].1;
        let gap = gap.unwrap_or_else(|| {
            let used: f64 = items.iter().map(|(_, a, b)| b - a).sum();
            (items[items.len() - 1].2 - first - used) / (items.len() - 1) as f64
        });
        doc.edit(t!("distribute.undo"), |tx| {
            let mut cursor = first;
            for (id, start, end) in items {
                let shift = cursor - start;
                let delta = match args.axis {
                    Axis::Horizontal => Vec2::new(shift, 0.0),
                    Axis::Vertical => Vec2::new(0.0, shift),
                };
                if shift != 0.0 {
                    tx.translate(id, delta)?;
                }
                cursor += end - start + gap;
            }
            Ok(())
        })
    }
}

fn plugin() -> Plugin {
    Plugin::new().command("distribute", Distribute).when(Selected::at_least(3))
}
```

Measure reports summed widths or heights from plain values without opening a transaction.
Past `query.collect_all` (4,096 rows), fail the measurement without reporting a partial total.
Arrange reads leased targets after the questions. Use a common space and stable selection order for ties.
Translation is a relative operation. Bounds are read-only. Use `tx.set_many` for a list of property values,
as in (j). This example admits at most `draft.steps` (1,000) objects before staging translations.
For widths 10, 20 and 10 spanning 80 px, Even leaves gaps of 20 px. Replay the recorded coordinate frame
and snap references. A stale snap, cancellation or a locked target must leave no partial move or undo item.

### (h) Stabilise with a checkpointed Job and source-keyed data

Analyse a short, forward, constant-cadence shot in units of 16 frames. Keep measured source ticks and
accumulated layer-pixel offsets in the cursor. This example admits up to 4,096 samples. Check the encoded
cursor against `job.cursor` (1 MiB) at each checkpoint. Longer solves need a paged design.
Only the final transaction replaces the placement value.

```rust
#[derive(Data, Clone)]
struct TrackSample {
    tick: i64,
    drift: [f32; 2],
}

#[derive(Data, Clone)]
#[data(id = "track", version = 1)]
struct TrackData {
    region: Rect,
    samples: Vec<TrackSample>,
}

#[derive(Params)]
struct StabiliseParams {
    #[param(handle = rect(Space::BoundLayer), static)]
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
        match cx.data_state() {
            DataState::Missing | DataState::Stale(_) => return g.output(src),
            DataState::Fresh => {}
        }
        let Some(track) = cx.data::<TrackData>() else { return Err(Error::invalid(t!("track.value"))); };
        let Some(time) = inputs.source.source_time() else { return Err(Error::user(t!("track.uncovered"))); };
        if track.region != cx.params().region {
            return Err(Error::user(t!("track.reanalyse")));
        }
        let index = track.samples.binary_search_by_key(&time.count, |s| s.tick);
        let Some(sample) = index.ok().and_then(|i| track.samples.get(i)) else {
            return Err(Error::user(t!("track.uncovered")));
        };
        let [dx, dy] = sample.drift;
        let amount = f64::from(cx.params().strength * cx.scale());
        let shift = Vec2::new(f64::from(-dx), f64::from(-dy)) * amount;
        g.output(g.transform(src, Transform2::translate(shift)))
    }
}

#[derive(Default)]
struct Track;

impl Entry for Track {
    type Params = ();
    type Access = (common::OwnFrames, common::OwnData);
    type Ext = ();
}

impl Job for Track {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, _args: &()) -> Result<JobEnd> {
        let mut saved = cx.cursor::<TrackData>()?;
        loop {
            let placement = cx.target().ok_or_else(|| Error::user(t!("track.no-layer")))?;
            let region = placement.params::<StabiliseParams>()?.region;
            let count = placement.frame_count();
            let step = placement.frame_duration();
            if !(2..=4096).contains(&count) || step.count <= 0 {
                return Err(Error::unsupported(t!("track.span")));
            }
            let track = saved.get_or_insert_with(|| TrackData { region, samples: Vec::new() });
            let next = track.samples.len() as u64;
            if region != track.region || next >= count {
                return Err(Error::new(ErrorCode::Conflict, t!("track.changed")));
            }
            let end = (next + 16).min(count);
            let mut previous = None;
            for index in next.saturating_sub(1)..end {
                let time = placement.span().start + step * index as i64;
                let read = cx.media().frame(&placement.input(), time, FrameSize::Longest(960))?;
                let frame = match read {
                    ReadState::Ready(frame) => frame,
                    ReadState::Pending => return Err(Error::new(ErrorCode::NotReady, t!("track.retry"))),
                    ReadState::Empty | ReadState::Missing => return Err(Error::user(t!("track.missing"))),
                };
                let tick = frame.source_time().count;
                if index < next {
                    if track.samples.last().map(|s| s.tick) != Some(tick) {
                        return Err(Error::new(ErrorCode::Conflict, t!("track.changed")));
                    }
                    previous = Some(frame);
                    continue;
                }
                let drift = match (previous.as_ref(), track.samples.last()) {
                    (None, None) => [0.0, 0.0],
                    (Some(last), Some(base)) if tick > base.tick => {
                        let delta = cx.services().flow(last, &frame)?.mean(region)?;
                        [base.drift[0] + delta[0], base.drift[1] + delta[1]]
                    }
                    _ => return Err(Error::unsupported(t!("track.order"))),
                };
                track.samples.push(TrackSample { tick, drift });
                previous = Some(frame);
            }
            drop(previous);
            cx.progress(end as f32 / count as f32, t!("track.progress"));
            if end == count {
                cx.doc().edit(t!("track.undo"), |tx| tx.set_placement_data(&placement, track))?;
                return Ok(JobEnd::Done);
            }
            cx.checkpoint(track)?;
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("stabilise", Stabilise)
        .data::<TrackData>()
        .source_keyed()
        .job("track", Track::default)
}
```

Press Analyse on a placement. The install line explains analysis of the bound input and writes to
this package's placement. Neither operation needs a consent sheet or general media read or edit access.
Check the original source stamp and target at checkpoint and final commit. Propagate `Paused` and
`Cancelled` with `?`. Resume requires a user action and a new instance. Reacquire the placement each unit.
Reread the boundary frame for the first pair. Never persist a frame or a leased handle. Cancel before the
final commit leaves the previous track intact.

Repeat the [film review](needs/checks/film.md) cases. Make frame 17 pending, then missing. Neither run
may append a repeated offset or report success. Resume a paused run after 16 good frames and compare
with uninterrupted analysis. On square pixels, a 2 px shift at 960 px across a 3,840 px layer means 8
layer pixels, so the half-scale correction is −4 px. Split or slip the clip and verify lookup by original
source tick. Missing placement data passes through. Stale data also passes through with a host badge.
Keep the validity in the rendition fingerprint. A supposedly fresh track without the requested sample
or with a changed region fails visibly. Relink during analysis must reject publication. Undo a completed
solve in one step.

For an admitted synthetic capture, select the second unit with `--from-unit`. In the uninterrupted
run, replay the first unit too. If the last frame request in that unit differs, report the divergence
before the second unit. For a recorded pause after frame 16, start the new segment at the saved cursor instead.
A malformed cursor must stop the run before any frame read or edit.

#### Using a motion model in a Job

For a two-frame test, declare `Req<Inference>` in the `type Ext` tuple of the tracking Job.
Replace the call to the flow service in the measurement branch with the call below. Keep the source
and transaction checks. Admit only full-frame synthetic pairs in their native 520 × 960 grid.
`FrameSize::Longest(n)` caps the longer edge at n pixels. It cannot guarantee this shape. Require the
fixture runner to reject smaller regions and wrong shapes.

```rust
let delta = displacement(cx, last, &frame)?;
```

```toml
[[asset]]
id = "flow"
kind = "asset.model"
file = "assets/shift-fixture.onnx"
name = "Point displacement fixture"
licence = "example-weights-1"

[[entry.track.models]]
asset = "flow"
required = true
inputs = ["previous", "current"]
outputs = ["translation"]
image = { axes = "NCHW", channels = "RGB", space = "linear-srgb", alpha = "preserve-straight", scale = 1, border = "zero" }
```

Use opset 13. Each input is f32 [1,3,520,960], opaque black with one unit red pixel.
Subtract previous from current. Gather channel zero on axis one and reshape to [1,499200].
Multiply with `MatMul` by a constant f32 [499200,2] matrix whose row i holds
`[i mod 960, floor(i/960)]`. Reshape the result to [2]. This computes the difference in
point positions exactly for these inputs. It cannot estimate motion in footage.

```rust
fn displacement(
    cx: &mut JobCx<'_, Track>,
    previous: &Frame,
    current: &Frame,
) -> Result<[f32; 2]> {
    let model = cx.require::<Inference>().model("flow")?;
    let inputs = [
        TensorInput::frame("previous", previous),
        TensorInput::frame("current", current),
    ];
    let result = cx.services().infer(&model, &inputs)?;
    let mut xy = [0.0_f32; 2];
    result.read("translation", 0, &mut xy)?;
    Ok(xy)
}
```

Move the point from (17,40) to (19,37). Expect [2,−3] in input pixels and [−2,3] in reverse.
Test a missing model, swapped ports and a changed source. Keep the prior track intact on failure.
For a real model, require a qualified translation output or a separately specified reduction of
dense flow. Convert to layer pixels using the actual scale before accumulation. Keep only validated
numbers and source identities in the cursor. A recurrent variant must replay its state after pause.

### (i) Ruler: a tool, an overlay and a panel with a canvas

A measuring tool. Dragging in the viewport draws a line with its length. A panel lists the measurements as bars;
clicking a bar removes it. The tool and the panel share a host-owned canvas record (D117). A drag stays
private until release. Both entries receive snapshots bound to the canvas where the measurement was taken.

```rust
const LINES: SessionRecord<Measurements> = SessionRecord::canvas("lines", 1);

#[derive(Data, Clone, Default)]
struct Measurements {
    last_id: u32,
    lines: Vec<Line>,
}

#[derive(Data, Clone)]
struct Line {
    id: u32,
    from: Point2,
    to: Point2,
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
                if self.live.take().is_some() && g.start() != g.latest() {
                    let snapshot = cx.record(LINES);
                    let revision = snapshot.revision();
                    let mut next = snapshot.value().clone();
                    next.last_id = next.last_id.checked_add(1)
                        .ok_or_else(|| Error::user(t!("ruler.limit")))?;
                    next.lines.push(Line { id: next.last_id, from: g.start(), to: g.latest() });
                    cx.update_record(LINES, revision, next);
                }
            }
        }
        Ok(())
    }

    fn overlay(&mut self, cx: &ToolCx<'_, Self>, _view: &Viewport, marks: &mut Marks<'_>) {
        marks.space(Space::Document);
        let snapshot = cx.record(LINES);
        let saved = snapshot.value().lines.iter().map(|line| (line.from, line.to));
        for (from, to) in saved.chain(self.live.iter().copied()) {
            marks.line(from, to).stroke(Stroke::hairline(Ink::Accent));
            marks.hud(to, |ui| {
                ui.label(t!("ruler.length", pixels = (to - from).length()));
            });
        }
    }
}

#[derive(Default)]
struct MeasurePanel {
    retry: bool,
}

impl Entry for MeasurePanel {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl View for MeasurePanel {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        cx.watch(Topic::Record(LINES.id()));
        if let Some(result) = cx.record_result(LINES) {
            self.retry = result.is_err();
        }
        if self.retry {
            ui.label(t!("ruler.retry"));
        }
        let snapshot = cx.record(LINES);
        let revision = snapshot.revision();
        let mut next = snapshot.value().clone();
        let lengths: Vec<f64> =
            next.lines.iter().map(|line| (line.to - line.from).length()).collect();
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
                c.text(Point2::new(6.0, top + 16.0), t!("ruler.length", pixels = *length), TextStyle::Caption);
                let target = Rect::new(0.0, top, c.width(), top + 24.0);
                c.hit(next.lines[row].id, HitShape::rect(target))
                    .cursor(Cursor::Pointer)
                    .click()
                    .role(Role::Button)
                    .name(t!("ruler.remove", pixels = *length, index = row + 1));
            }
        });
        for event in canvas.events() {
            if let CanvasEvent::Click { hit, .. } = event {
                if let Some(index) = next.lines.iter().position(|line| line.id == *hit) {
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

Require a document-pixel canvas and a panel bound to that same view. Use the release coordinate even
when the last move was coalesced. Reject oversize updates under `session.record` (64 KiB per record,
1 MiB retained per active installation). Clear preserves the ID counter. Give even a short bar a whole
row target. Begin its accessible name with the visible length and include the removal action and row.
Bind each hit to the displayed record revision. Discard a click from an older revision
before dispatch. A concurrent write fails the host comparison. Keep the winning snapshot and surface a retry
notice to the losing writer. Never apply a stale row number to a fresh list. Closing the canvas retires the record.
Open a second canvas for the same document. It must start empty and ignore the first canvas's events.

### (j) One package, four entries

One build shares the easing calculation between two independently bound kinds.

```rust
#[derive(Params)]
struct VignetteParams {
    #[param(handle = point(Space::BoundLayer), default = Point2::CENTRE)]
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
    type Ext = ();
}

impl Raster for Vignette {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        g.output(g.shader(shader!("vignette")).input(src, Sampling::Point).reach(Reach::None).run())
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
        let doc = cx.doc();
        let mut page = doc.selection()?.nodes().page()?;
        let mut changes = Vec::new();
        loop {
            for node in page.iter() {
                let name = node.get(common::NAME)?;
                page.pin(node.id())?;
                changes.push((node.id(), format!("{:03} {}", changes.len() + 1, name)));
            }
            match page.more()? {
                Some(next) => page = next,
                None => break,
            }
        }
        if changes.is_empty() {
            return Ok(());
        }
        doc.edit(t!("number.undo"), |tx| tx.set_many(common::NAME, &changes))
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("vignette", Vignette)
        .expr_function("ease-out-back", ease_out_back)
        .args(&["t", "overshoot"])
        .table_function("ease-back", ease_out_back)
        .args(&["t", "overshoot"])
        .command("number-items", NumberItems)
        .when(Selected::at_least(1))
}
```

The file `shaders/vignette.wgsl` uses the image interface from SDK §6.3. The host supplies the centre and
radii in the render grid. Equal radii give a hard edge. Tint darkens associated RGB without changing alpha.
An uncalibrated depth plane cannot serve as coverage.

```wgsl
fn craft_pixel(p: CraftPixel) -> vec4<f32> {
    let src = src_load(p.xy);
    let d = length(vec2<f32>(p.xy) + vec2<f32>(0.5) - params.centre);
    var edge = step(params.inner, d);
    if params.outer > params.inner {
        edge = smoothstep(params.inner, params.outer, d);
    }
    let tint = params.tint.rgb + vec3<f32>(1.0 - params.tint.a);
    return vec4<f32>(mix(src.rgb, src.rgb * tint, params.amount * edge), src.a);
}
```

| Entry | Required offer | Check |
|---|---|---|
| `vignette` | `raster.effect` with the image shader path | Compare EffectCraft and FilmCraft on an off-centre crop. Preserve alpha and HDR. |
| `ease-out-back` | `expr.function` | Check both endpoints exactly at overshoot 1. |
| `ease-back` | `table.function` | Compare a GridCraft formula with the same scalar inputs in an expression. |
| `number-items` | A command with selected names and a writable name field | Rename 513 short names across `query.page.handles` (512 per page). An expired lease or a locked last node leaves all names unchanged. |

A formula-only offer binds just `ease-back`. Keep its dispatch index 2 even there. No general node, rename or Edit menu support follows.
Nothing in the code names an app.

### (k) Diffusion filter with a placement-bound designer

Follow the [package walkthrough](research/author-workflow.md) for the complete build inputs,
manifest, binding and failure checks. This is entry version 2. Version 1 stored diameter.

Open Edit on a Diffusion placement. The host mounts the page with `Bind::Placement(id)`.
This is a placement editor, so it needs no command or `preview@1`. It uses one pending parameter
and four named factory presets. Each preset changes just the radius. The main preview follows the
pending value. Each thumbnail overrides that value for its own render only.

```rust
#[derive(Params)]
#[params(version = 2)]
struct DiffusionParams {
    #[param(default = 8.0, range = 0.0..=64.0, unit = Unit::Px)]
    radius: f32,
}

struct Diffusion;

impl Entry for Diffusion {
    type Params = DiffusionParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Diffusion {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        let radius = cx.px(cx.params().radius);
        if radius == 0.0 {
            return g.output(src);
        }
        g.output(g.mix(src, g.blur(src, radius), 0.5))
    }
}

#[derive(Default)]
struct Designer {
    retry: bool,
}

impl Entry for Designer {
    type Params = ();
    type Access = (common::OwnData,);
    type Ext = ();
}

impl View for Designer {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        if !matches!(cx.bound(), Bound::Placement(_)) {
            ui.label(t!("designer.no-target"));
            return;
        }
        let Some(mut placement) = cx.instance::<DiffusionParams>() else {
            ui.label(t!("designer.no-target"));
            return;
        };
        ui.bound(Bind::param_of(&placement, DiffusionParams::RADIUS));
        ui.preview(&Preview {
            source: PreviewSource::Placement(placement.id()),
            overrides: Overrides::none(),
            region: None,
            scale: 1.0,
        });

        let presets = [
            [("clear", t!("look.clear"), 0.0), ("soft", t!("look.soft"), 4.0)],
            [("haze", t!("look.haze"), 16.0), ("mist", t!("look.mist"), 48.0)],
        ];
        let mut picked = None;
        for (row_key, row) in ["subtle", "strong"].into_iter().zip(presets) {
            ui.row(|ui| {
                for (key, name, radius) in row {
                    ui.column(|ui| {
                        let mut overrides = Overrides::none();
                        overrides.set(DiffusionParams::RADIUS, radius);
                        ui.preview(&Preview {
                            source: PreviewSource::Placement(placement.id()),
                            overrides,
                            region: None,
                            scale: 0.125,
                        });
                        if ui.button(name).clicked() {
                            picked = Some(radius);
                        }
                    }).key(key);
                }
            }).key(row_key);
        }
        if let Some(radius) = picked {
            self.retry = placement.set(DiffusionParams::RADIUS, radius).is_err();
        }
        if self.retry {
            ui.label(t!("designer.retry"));
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("diffusion", Diffusion)
        .editor("diffusion-designer")
        .page("diffusion-designer", Designer::default)
        .slot(PageSlot::Dialog)
}
```

Keep the row and tile keys stable across turns. Use the named buttons for keyboard access.
Open the page without a placement, then on a command draft. For both `Bound::None` and
`Bound::Draft`, show the missing-target label and stage no change.
Lay out each thumbnail within `ui.preview.thumb` (256 lp on the longest side).
The scale is a render factor. The host owns sizing, scrolling and cancellation. No pixels reach the page.
The four buttons are local parameter presets. A saved multi-field preset goes through
`tx.apply_preset` in the pending edit (SDK §4.6).

Start at 8 px, choose Mist and drag to 12 px. The main preview, inspector and canvas must agree at 12 px.
The Mist thumbnail still shows 48 px. Autosave, peers and export must see 8 px. Cancel leaves no history.
OK consumes the displayed action once against the original transaction base, target and grants. Try a delayed OK after undo, redo and cancel have restored the same base. It makes no edit. A fresh OK commits once. Undo restores 8 px. Delete the
target or disable the editor during a render and drop both draft and late preview. A slot that lacks
the page still offers the effect with generated controls. See [UI §8](ui.md).

### (l) Bells, a streaming instrument with a preset bank

Build a monophonic pad for a [SoundCraft](apps/soundcraft.md) or [LoopCraft](apps/loopcraft.md) slot
offering `streaming@1`. Every key plays the selected recording at its original pitch. A new strike
replaces the sounding note. Use two stereo PCM WAV regions at the session rate. Index two programs
under stable preset IDs. The bank stores references, never a folder grant or the sample bytes.

```toml
[[asset]]
id = "bells-bank"
kind = "asset.bank"
file = "assets/bells.toml"
name = "Bells"
```

Write this [version 1 index](persistence.md#bank-index-version-1) to `assets/bells.toml`. The hashes
below are for deterministic **headless test signals**. For actual recordings replace both arrays
with the digests of the encoded files. Keep the same order even when the program changes.

```toml
version = 1
entry = "bells"

[[program]]
id = "glass"
[program.streams]
hits = [
  "27febcbe40c6eb78b3c9604cd78cde966eafe41083adb2f166b9aee5474e85f1",
  "fb93ce539f25c866a75046472c8ea6d432010bd35cafddf7d2817a0d9aa84c50",
]

[[program]]
id = "brass"
[program.streams]
hits = [
  "27febcbe40c6eb78b3c9604cd78cde966eafe41083adb2f166b9aee5474e85f1",
  "fb93ce539f25c866a75046472c8ea6d432010bd35cafddf7d2817a0d9aa84c50",
]
```

Build each test file with a 44-byte little-endian RIFF/WAVE header, only a 16-byte PCM format
chunk and a data chunk. Use 48 kHz, two signed 16-bit channels and 16,384 frames. At zero-based
frame i both channels contain 16,384 + i for Glass or 8,192 + i for Brass. Each file is 65,580 bytes.
Put these two presets in `presets/bells/glass.toml` and `presets/bells/brass.toml`, respectively.

```toml
name = "Glass"
[values]
region = 0
```

```toml
name = "Brass"
[values]
region = 1
```

**Bind off the audio thread.** Select Glass through the host bank browser and supply both recordings
in its picker. Cancel or a digest mismatch leaves the previous program intact. The following command
repairs an existing binding on a user-selected placement. File names locate candidates. The host
compares both verified identities with the saved program, even if the index has since disappeared.
The instrument cannot list the root.

```rust
struct BindBells;

impl Entry for BindBells {
    type Params = ();
    type Access = (common::OwnData, files::Folder);
    type Ext = ();
}

impl Command for BindBells {
    fn run(&self, cx: &mut CommandCx<'_, Self>, _args: &()) -> Result<()> {
        let placement = cx.target().ok_or_else(|| Error::user(t!("bells.target")))?;
        let Some(root) = cx.files().pick_folder()? else { return Ok(()); };
        let mut glass = None;
        let mut brass = None;
        for item in root.list(None)?.collect_all()? {
            if let FolderItem::File(file) = item {
                match file.name() {
                    "glass.wav" => glass = Some(file),
                    "brass.wav" => brass = Some(file),
                    _ => {}
                }
            }
        }
        let (Some(a), Some(b)) = (glass, brass) else {
            return Err(Error::user(t!("bells.missing")));
        };
        cx.doc().edit(t!("bells.bind"), |tx| tx.bind_streams(&placement, "hits", &[a, b]))
    }
}

#[derive(Params)]
struct Program {
    #[param(range = 0..=1, default = 0, structural)]
    region: u32,
}

struct Voice {
    note: NoteId,
    stream: Stream,
    remaining: u64,
    gain: f32,
    fade: Option<u32>,
}

#[derive(Default)]
struct Bells {
    slot: Option<StreamSlot>,
    voice: Option<Voice>,
    mix: Reserved<[[f32; 2]]>,
    overflow: bool,
}

const FADE: u32 = 64;

impl Entry for Bells {
    type Params = Program;
    type Access = ();
    type Ext = (Req<Streaming>,);
}

impl Bells {
    fn end(&mut self, block: &mut Block<'_, Self>, offset: u32) {
        if let Some(v) = self.voice.take() {
            if block.stop(v.stream).is_err() {
                self.voice = Some(v);
                self.overflow = true;
                return;
            }
            self.overflow = block.emit(offset, Event::NoteEnd { note: v.note }).is_err();
        }
    }

    fn render(&mut self, block: &mut Block<'_, Self>, start: u32, end: u32) {
        let Some(v) = &mut self.voice else { return; };
        let count = v.remaining.min(u64::from(end - start)) as u32;
        let StreamFrames { samples, advanced, pending } = block.read(v.stream, count);
        if pending && v.fade.is_none() {
            v.fade = Some(FADE);
        }
        let mut finished = None;
        for (index, pair) in samples.chunks_exact(2).take(advanced as usize).enumerate() {
            let at = start + index as u32;
            let mut gain = v.gain;
            if let Some(left) = &mut v.fade {
                *left -= 1;
                gain *= *left as f32 / FADE as f32;
            }
            self.mix[at as usize] = [pair[0] * gain, pair[1] * gain];
            v.remaining -= 1;
            if v.remaining == 0 || v.fade == Some(0) {
                finished = Some(at);
                break;
            }
        }
        if let Some(at) = finished {
            self.end(block, at);
        }
    }
}

impl Audio for Bells {
    type State = ();

    fn layout() -> AudioLayout {
        AudioLayout::instrument(Channels::Stereo)
            .streams("hits", StreamSpec { slots: 2, preload: 8192, fade: FADE })
    }

    fn prepare(&mut self, cx: &mut PrepareCx<'_, Self>) -> Result<Prepared> {
        self.reset();
        let n = cx.max_frames();
        let slots = cx.stream_slots("hits");
        if n > 256 || slots.len() != 2 || slots.iter().any(|s| {
            s.channels() != 2 || s.rate() != cx.sample_rate() || s.frames() < 8192
        }) {
            return Err(Error::unsupported(t!("bells.layout")));
        }
        let slot = slots.get(cx.params().region as usize).ok_or_else(|| Error::invalid(t!("bells.region")))?;
        self.slot = Some(*slot);
        self.mix = cx.reserve::<[f32; 2]>(n);
        Ok(Prepared { latency: 0, tail: Tail::None })
    }

    fn process(&mut self, block: &mut Block<'_, Self>) -> Status {
        let n = block.frames();
        self.mix[..n].fill([0.0; 2]);
        let mut cursor = 0u32;
        for index in 0..block.events().len() {
            if self.overflow {
                break;
            }
            let at = block.events()[index].offset;
            if cursor < at {
                self.render(block, cursor, at);
                if self.overflow {
                    break;
                }
                cursor = at;
            }
            match &block.events()[index].event {
                Event::NoteOff { note, .. } | Event::Choke { note }
                    if self.voice.as_ref().is_some_and(|v| v.note == *note) => {
                        self.end(block, at);
                    }
                Event::NoteOn { note, velocity, .. } => {
                    let (note, gain) = (*note, *velocity);
                    if block.stream_requests_left() < 2 + u32::from(self.voice.is_some()) {
                        block.report_stream_capacity();
                        self.overflow = block.emit(at, Event::NoteEnd { note }).is_err();
                        continue;
                    }
                    self.end(block, at);
                    if self.overflow {
                        break;
                    }
                    if let Some(slot) = self.slot {
                        let Ok(stream) = block.start(slot, 0, 1.0) else {
                            self.overflow = block.emit(at, Event::NoteEnd { note }).is_err();
                            continue;
                        };
                        self.voice = Some(Voice {
                            note,
                            stream,
                            remaining: slot.frames(),
                            gain,
                            fade: None,
                        });
                    }
                }
                _ => {}
            }
        }
        if cursor < n as u32 && !self.overflow {
            self.render(block, cursor, n as u32);
        }
        let mut out = block.output(Port::MAIN);
        for channel in 0..2 {
            for (dst, pair) in out.channel_mut(channel).iter_mut().zip(&self.mix[..n]) {
                *dst = pair[channel];
            }
        }
        Status::Continue
    }

    fn voices(&self) -> VoiceInfo {
        VoiceInfo { active: u16::from(self.voice.is_some()) }
    }

    fn reset(&mut self) {
        self.voice = None;
        self.overflow = false;
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .instrument("bells", Bells::default)
        .command("bind-bells", BindBells)
}
```

**Arm and play.** At unit rate each advanced output frame consumes one stereo pair. A deferred read
advances zero frames and leaves the voice intact. This fixture admits blocks up to 256 frames.
Two full blocks and the fade require 576 frames at rate 1. At `stream.preload` (8,192 frames by default), pin
2 × 8,192 × 2 × 4 = 131,072 bytes in the host pool before arm. Separately charge the instance for two
512-frame onset copies (8,192 bytes), one 256-frame stereo staging interval (2,048 bytes) and the stereo
mix (2,048 bytes). These are payload costs only. Check residency, read-ahead and fade reserves too.
Failure to admit the selected resources prevents arm. No page mapping, allocation or waiting in `process`.

- Strike at offset 17 in a 256-frame block. The first 17 frames stay silent. The next block starts at
  source frame 239. At unit gain Glass begins that block at 16,623 / 32,768 on both channels.
  Use the reserved onset copy immediately. A split render must reproduce the same samples.
  The host copies at most `stream.fill` (1 MiB per block per placement) into staging.
- Retrigger the same key under a new ID. The old release cannot stop the new note. Reserve a stop for the
  current voice plus a start and its future stop. With a carried voice, 31 pairs plus one stop cost
  63 of `stream.requests` (64 per graph block). From idle, 32 pairs fit exactly. Check remaining
  credits across splits. An excess strike reports capacity and ends with its own `NoteEnd` live,
  leaving the existing voice alone. Offline this report aborts the bounce. On output overflow the
  driver must report and reset affected notes before reuse.
  Reset retires host streams as well as clearing the local voice. Never send a block-end offset.
- Delay the loader. On `pending`, fade the protected tail once across calls, even if the split is 20 + 44
  frames. Stop at zero and show the disk miss. A normal end stops on the last source frame. An offline
  sequential render waits between blocks or fails. It never uses the live fade to conceal missing content.
- Change a recording while armed. Allow only the old reserved audio and fade, require rebind and fail
  offline output. Revoke the root and invalidate even the pinned audio immediately. Drop late fills.
  Apply Brass while stopped, save, remove the bank and reopen. Keep the applied program and sample
  identities. Playback requires fresh admitted content. Opening grants nothing and runs no guest.
