# AU1 · An unfamiliar author's walk

> **Integrator note (Fable, 15 December 2026).** Task AU1 (Opus 5.5 Medium, Mac), returned 08:01 UTC. An unfamiliar
> author read only [D38](D38-simple-base.md) and one section of [QUALITY](QUALITY.md). They could write the Glow but
> counted 16 concepts against the claimed 8, edited 2 files, not 1, and had to guess eight result-affecting facts. The
> biggest obstacle: the host operations are specified nowhere. The catalogue is task HOPS1. Checked on receipt: no
> private paths, line lengths, links. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md);
> dispatch is in the [queue](QUEUE.md).

15 December 2026 · task AU1 · Opus Medium, read only the simple-base draft; nothing run. Inputs: the D38 draft
(sections 4 to 7 are its guide and the base an author meets) and the QUALITY section "Keep the first plugin
small". I play a Rust programmer who knows image processing and has never seen this SDK. Every API name below
that the draft does not show is marked **(guess)**. Where the draft points to sdk.md, D13a, D15 or other
chapters for something I needed, I record a gap and go on.

Counting rules: a **concept** is something I had to understand to choose correctly; a **step** is a hand action
(command, file created or edited, click); a **choice** is meaningful when a wrong pick changes the result, the
permissions or the cost.

## 1. Plugin one: Glow

### 1.1 The source I would write

`src/glow.rs`, from the guide (section 4.1) with my own values. Four lines typed, as claimed.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Glow {
    #[param(default = 24.0, range = 0.0..=200.0)]
    radius: Px,
}

fn glow(source: Image<LinearRgb>, p: &Glow) -> Result<Image<LinearRgb>> {
    let bright = source.highlights(0.8);
    Ok(source.add_light(bright.blur(p.radius), 1.0))
}

craft_plugin::plugin! {
    effect "glow" => glow;
}
```

`Craft.toml`, a second file I must edit before I could ship (the guide says "you edit one of them"):

```toml
# (guess at keys; the draft names id, name, description, licence but shows no file)
id = "com.myname.glow"          # template wrote com.example.glow
name = "Glow"
description = "Adds a soft glow around bright areas."
licence = "MIT"
```

I believe the Rust is correct as far as the draft goes. I could not check that `highlights`, `blur` and
`add_light` exist with these signatures beyond this one example: the draft lists no host-operation catalogue.

### 1.2 What I met, by stage

**Set-up.**
- Steps: install the tool (how is not stated: `cargo install craft-ext`? a download?) · `craft-ext new glow` ·
  edit `Craft.toml` to replace `com.example.glow` with an id I own.
- Concepts: package (`Craft.toml`); package id as saved identity (the draft's A02 says it "never changes", so a
  placeholder shipped by accident is permanent); entry name `"glow"` in `plugin!` as the second half of the
  saved identity (`com.example.glow/glow` in `inspect`).
- Choices: the id (wrong pick: collides with every other author who left `com.example`).
- Silent: whether `new` takes an id flag; whether `rust-toolchain.toml` pulls a Wasm target or a toolchain on the
  first build; what the template's `glow.rs` looks like before my edit (I assume `Ok(source)` and an empty struct).

**Edit and preview loop.**
- Steps: `craft-ext dev --app effectcraft` · click to turn the package on (first time) · edit and save.
- Concepts: `#[derive(Params)]` and the `#[param(default, range)]` attribute; unit types (`Px` scales with preview,
  a plain `f32` would not); the input profile `Image<LinearRgb>` (linear light, premultiplied, float); the body as
  host operations (`highlights`, `blur`, `add_light`); the `Result` error type and what an `Err` shows; purity
  (no clock, file or random call, mistake 7 in section 6); the development build pin and badge, with documents
  that "no release profile will run".
- Choices: threshold 0.8; radius default and range; light strength 1.0; keeping `LinearRgb`.

**Tests.**
- Steps: none listed. I count one: the template's golden tests were written for the template body, so after my
  edit the golden test should fail and I must regenerate it (guess: `craft-ext test --bless`). Not in the draft.
- Concepts: fixtures and golden images at two scales; tile invariance (what it means for host operations).
- Choice: accepting a golden as correct. A wrong look blessed is a passing test.
- Silent: whether a failing test on save blocks the preview update ("runs the template tests" in step 1).

**Enabling in the editor.**
- Steps: one click per editor. To check all three editors as the guide's `inspect` promises, I run `dev` twice
  more (`--app filmcraft`, `--app photocraft`, guessed names) and enable twice more: 4 more steps.
- Concept: Enable, and that no permission sheet appears because the signature asks for nothing.

**Packaging.**
- Step: `craft-ext pack`.
- Concepts: `inspect` contract and "where it runs", including per-editor differences (PhotoCraft keys are
  constant, so an animated radius does not animate there); the version (`0.1.0` comes from somewhere: `Cargo.toml`
  or `Craft.toml`? both exist, and the draft names neither).

**Installed use.**
- Steps: install the file (how: menu, drag, launcher?), turn Glow on.
- Concepts: the user's PhotoCraft choice of filter (pixels baked, no plugin later) or smart filter (needs the
  plugin); the badge if the package is later missing.

### 1.3 Assumptions the draft forced on me

1. **Threshold colour space.** The profile is linear light, so 0.8 is linear (about 0.91 in sRGB display terms).
   Silent: luminance with which weights, maximum channel, or per channel; hard cut or soft knee; measured on
   premultiplied or straight colour. Each gives a visibly different glow. I assume Rec. 709 luminance on
   straight colour with a hard cut.
2. **Edge behaviour.** Silent. `inspect` says the input has "reach up to 3 × radius", so I assume a Gaussian with
   σ ≈ radius / 3 (or σ = radius?) and transparent black outside the layer. Silent too: whether the glow may
   spill past the layer's bounds in EffectCraft or past the clip frame in FilmCraft. A glow that is cropped at
   the layer edge is the classic first bug of this effect.
3. **Alpha.** Silent whether `add_light` adds to alpha. If it adds only colour over a transparent pixel, a
   premultiplied pixel ends up with colour above alpha. I assume it adds light with alpha `max(a, light)`.
4. **Half-resolution preview.** Stated for `Px`: the radius halves. Not stated: whether the threshold result
   differs once the source is downsampled first (small highlights fall under 0.8 after averaging). I assume a
   small, accepted difference; the "golden at two scales" test may or may not tolerate it.
5. **All three editors unchanged.** `inspect` says yes, with PhotoCraft converting to linear and back. I assume
   8-bit PhotoCraft documents clip anything over 1.0 and band in dark gradients, and that FilmCraft applies it as
   a clip effect only (not on an adjustment track).
6. **Values above 1.0.** In EffectCraft's float pipeline a 1.0 strength over a bright source goes above 1.0. I
   assume that is passed downstream, not clamped.

## 2. Plugin two: a temporal Glow (current frame plus the two before)

### 2.1 What changes in the source

I model this on the draft's `Smooth` (section 5.1). The first question is the body form: `Smooth` reads frames
only inside a kernel over a `Tile`. Nothing says a host-operation body can take a `Frames` port. If it can
(version A, guessed), the change is small. If it cannot, I must write the threshold, the blur and the add in a
kernel myself, with reach and tiling, and lose the shader route (version B, a different project).

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Trail {
    #[param(default = 24.0, range = 0.0..=200.0)]
    radius: Px,
    #[param(default = 0.5, range = 0.0..=1.0)]
    decay: f32,                                   // weight of each older frame
}

#[derive(Ports)]
struct Recent {
    #[port(clock = Local, frames = -2..=0, edge = Repeat)]
    frames: Frames<LinearRgb>,
}

// (guess) a host-operation body may take ports; at(k) is an offset from the current frame
fn trail(i: &Recent, p: &Trail) -> Result<Image<LinearRgb>> {
    let now = i.frames.at(0);
    let w1 = p.decay;
    let w2 = p.decay * p.decay;
    let bright = now.highlights(0.8)
        .mix_add(i.frames.at(-1).highlights(0.8), w1)      // (guess) weighted add operation
        .mix_add(i.frames.at(-2).highlights(0.8), w2)
        .scale(1.0 / (1.0 + w1 + w2));                     // (guess)
    Ok(now.add_light(bright.blur(p.radius), 1.0))
}

craft_plugin::plugin! {
    effect "glow" => glow;
    effect "trail" => trail;      // a new entry, not a change to "glow" (see 2.3)
}
```

Changes: a `Ports` struct replaces the `source` argument; one new parameter; two more reads; one new `plugin!`
line. One blur on the sum, not three blurs, to keep cost near Glow's.

### 2.2 New concepts

`#[derive(Ports)]`; `Frames<P>` and its indexing; the window `frames = -2..=0`; the clock (`Source` or `Local`);
the edge rule (`Repeat`, `Transparent`, `Require`); the body form question (host operations against kernel and
`Tile`); reach if I fall to a kernel; the memory default and `needs`; per-editor offering (PhotoCraft has no
frames; FilmCraft speed ramps are "Unavailable" and export stops); evolving the package (new entry or a changed
"glow" with `was` and a state version). Eleven, against the draft's four (window, clock, edge, tile) for Smooth.

### 2.3 What I could not determine

- **`at(k)`.** In `Smooth`, `i.frames.at(0)` is used as the current frame with a window of `-2..=2`. That reads as
  an offset. It could equally be an index, in which case `at(0)` is the oldest frame. `iter()` order is unstated.
  A wrong reading gives a plausible picture, not an error.
- **"Two frames before" on a retimed clip.** The draft gives one sentence: Source and Local differ on a reversed
  clip. Unstated: at which rate a frame step is measured (source footage rate or sequence/composition rate); what
  a hold or freeze frame gives (`Source` returns the same picture three times, so no trail); what a 50% slowdown
  gives (repeated source frames?); how EffectCraft precomps and time-stretched layers count. Speed ramps are
  refused in FilmCraft. I picked `Local` because a trail should follow what the viewer saw; I am not sure.
- **Edge.** `Repeat` makes the first two frames a plain glow, which is right for a trail. `Transparent` would
  dim them; `Require` refuses, and I cannot tell if that stops export or just blanks two frames.
- **Cost.** By analogy with Smooth: 3 inputs, N + 2 decodes in sequence, 3 × 126.5625 MiB at UHD RGBA32F, which is
  above the "128 MiB default" that mistake 10 mentions. Does that default apply to host-operation bodies, or only
  to kernel calls? Scrubbing backwards decodes up to 3 per frame unless the host caches: unstated.
- **What the host refuses.** PhotoCraft (not offered), FilmCraft speed ramps, and the inventory's limits (32
  samples, ±10 s) whose diagnostic text is not given. Whether `Edge::Require` counts as a refusal.
- **Changing "glow" in place.** Adding a port to an existing entry: do saved Glow placements keep working? The
  draft covers renamed parameters (`was`), not changed inputs. I made a new entry to avoid finding out.
- **Tests.** The template wrote tests for an image body. How do I build a frame sequence in the fake host? Is
  there a temporal fixture? Unstated.
- **Carried state.** A recursive trail (blend with the last output) would read one frame, not three. The draft
  names carried state as an opt-in but shows no syntax, and says it makes scrub and export differ unless handled.

## 3. Plugin three: rename the selected layers or clips as one undoable edit

### 3.1 Source

Modelled on `Shift` (section 5.2). Every call past `selection()`, `layers.change()` and `Change` is a guess.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct Rename {
    #[param(default = "Shot {n}")]        // (guess) text parameters exist
    pattern: Text,                         // (guess) type name
    #[param(default = 1, range = 0..=9999)]
    start: u32,
}

fn rename(doc: &Snapshot, layers: Edit<Layers>, p: &Rename) -> Result<Change> {
    let targets = doc.selection().all::<Layer>()?;          // (guess) `one` is the only form shown
    if targets.is_empty() {
        return Err(Error::user("Select at least one layer"));  // (guess) user-facing error
    }
    let mut change = layers.change();
    for (n, layer) in targets.iter().enumerate() {
        let name = p.pattern.replace("{n}", &(p.start as usize + n).to_string());
        change.rename(*layer, name)?;                        // (guess) rename operation
    }
    Ok(change)
}

craft_plugin::plugin! {
    effect "glow" => glow;
    command "rename" => rename, reason = "Renames the selected layers";
}
```

**Access denied.** My code does nothing. Per the draft, a declined grant shows the command disabled and never
calls it; a grant revoked during the run makes the commit fail as `Denied`. Nothing changes and no undo entry is
added.

**Selection changed between read and write.** My code does nothing. The `Change` carries the snapshot revision of
each target; at commit the host returns `Conflict`, commits nothing and tells the user. A failed operation inside
the `Change` aborts all of it.

### 3.2 Concepts

Command entry and `reason`; `Snapshot` and selection; the capability parameter `Edit<Layers>`; `Change` as the
return; consent at Enable and its sheet text; `Denied`; `Conflict`; all-or-nothing validation; the undo label
(where does it come from: the command name, the reason?); text parameters and how a user types them before a
command runs (a dialog? the draft shows none); which editors host it (FilmCraft: "not hosted: this document has
clips, not layers"); fixture asserting zero history entries. Twelve new, against the draft's ten in total for
Shift (it counts package, id, parameters and so on inside its ten).

### 3.3 Forced by types, or left to my care?

Forced, and well: I cannot edit without `Edit<Layers>` (build error); I cannot commit part of a rename (one
`Change`); I write no conflict path because the host owns it. Left to my care: what counts as "the selection"
(order: selection order, stack order, timeline order?); the empty selection; name validity (empty, duplicates,
length limits: does `Change` validation reject them, and with what message?). Not reachable from my code: I cannot
see `Denied` or `Conflict`, so I cannot offer "retry" or a better message. Unclear: does an unrelated change to a
selected layer (it moved) make my rename conflict, or only a change to its name? Too coarse means spurious
refusals in a collaborative or scripted session.

**Layers or clips.** The task asks for both. `Edit<Layers>` does not cover FilmCraft clips. Is there
`Edit<Clips>`, or `Edit<Items>`? The six permission families are named in the draft only as "six, derived". I
would write two commands and still not know if the second compiles.

## 4. Mistakes I would most likely make

| Plugin | Mistake | Caught? |
|---|---|---|
| Glow | Ship with `com.example.glow` as the id | Not at all (nothing says `pack` refuses a placeholder) |
| Glow | Choose 0.8 thinking display-referred, get too little glow | Not at all; a plausible picture |
| Glow | Bless a golden that crops the glow at the layer edge | Not at all; the test then guards the bug |
| Glow | Write `radius: f32` | Compile time, clear (mistake 2) |
| Trail | Read `at(0)` as the oldest frame, or `iter()` in the wrong order | Not at all; plausible output |
| Trail | Pick `Source` clock; trail vanishes on holds and slow motion | Not at all; the diagnostic only describes |
| Trail | Exceed the memory default at UHD 32F with three frames | `inspect` and maybe at run; route unclear |
| Rename | Assume selection order is stack order | Not at all |
| Rename | Expect one `Edit<Layers>` command to rename FilmCraft clips | At load, clear ("not hosted") |
| Rename | Produce duplicate or empty names | Unknown: depends on `Change` validation |

Of nine I count as likely (the `f32` slip is the tenth), only three are caught with a clear message. The draft's
own ten likely mistakes (section 6) are all API-shape mistakes; none is a wrong-look or wrong-frame mistake, and
those are the ones a competent author makes.

## 5. Counts against the draft

Plugin one, one editor (EffectCraft). Three editors adds 4 steps (two `dev` runs, two enables).

| Stage | Draft steps | My steps | Draft concepts | My concepts | My choices |
|---|---|---|---|---|---|
| Setup | 2 | 3 (+ id edit) | 2 | 3 (+ entry name) | 1 (id) |
| Edit and preview | 2 | 3 (+ enable click moved here) | 3 | 7 | 4 (threshold, radius, strength, profile) |
| Tests | 0 | 1 (bless goldens, guessed) | 1 | 2 (+ tile invariance) | 1 (accept golden) |
| Enablement | 1 | 0 (counted above) | 1 | 1 | 0 |
| Packaging | 1 | 1 | 1 | 2 (+ version) | 0 |
| Installed use | 2 | 2 | 0 | 1 (filter or smart filter) | 1 (the user's) |
| **Total** | **8** | **10** (14 in three editors) | **8** | **16** | **7** |

Lines: 13 non-blank, 4 typed, as claimed. Files edited: 2, not 1 (`Craft.toml` for the id).

| Plugin | Draft claim | My concepts | My steps | My choices |
|---|---|---|---|---|
| Glow | 8 concepts, 8 steps, 0 choices typed, 1 file | 16 | 10 (14) | 7 |
| Trail | Smooth: 12 concepts; "one line and one file" | 16 + 11 = 27 | +5: `plugin!` line, source, temporal fixture, re-bless, `dev --app filmcraft` | 6: window, clock, edge, weights, body form, new entry |
| Rename | Shift: 10 concepts; "one line and one file" | 16 + 12 = 28 | +6: `plugin!` line, source, reason, fixture, `dev` twice, consent click | 6: capability, reason, order, empty case, pattern, one or many |

What the draft's counts leave out:
- **Choices.** "None typed" counts API choices only. The four typed lines are four look choices (threshold,
  radius default and range, strength); a wrong value changes the result, which is the brief's definition.
- **Concepts hidden in the guide's own prose.** Unit types, purity, the development pin and disposable documents,
  the per-editor key difference and PhotoCraft's filter or smart filter all appear in section 4 text and are
  needed to choose correctly, but sit outside the eight.
- **Semantics of the body.** "Body" counts as one concept, but each host operation has semantics an author must
  learn (threshold measure, blur kernel, edge, alpha). That is the real learning cost and it is undocumented.
- **Steps the template forces.** Replacing the placeholder id and regenerating goldens after the first edit.
- **The three-editor promise.** The guide runs one editor; checking the others is four more steps.
- **Plugins two and three.** The draft counts cumulative concepts for its own examples and only for Glow
  checks steps. My tasks differ from Smooth and Shift (an image-operation body with frames; many targets; layers
  and clips), and the difference lands exactly on concepts the draft does not show.

## 6. Questions and sentences

### 6.1 Ten questions for the SDK authors, ranked

1. Where is the catalogue of host operations, and what exactly do `highlights`, `blur` and `add_light` compute
   (luminance weights, knee, straight or premultiplied, kernel shape and σ, edge, alpha, output extent)?
2. Can a host-operation body take a `Frames` port, or does any temporal read force a hand-written kernel?
3. Is `Frames::at(k)` an offset from the current frame or an index into the window, and in what order does
   `iter()` yield frames?
4. How do I set my own id: a flag on `new`, or an edit to `Craft.toml`, and does `pack` refuse `com.example`?
5. How are goldens made and updated after I change the look, and does a failing test stop the preview?
6. May an effect's output be larger than its input (a glow past the layer bounds), and how is that declared?
7. Which capability renames FilmCraft clips, and can one command serve layers and clips?
8. What makes a target stale: any change to the layer, or a change to the fields my `Change` touches?
9. How does a user supply a command's parameters (text especially) before it runs, and where does the undo
   label come from?
10. For a frame read, which rate defines one frame step, and what do holds, slow motion and precomps return?

### 6.2 Five sentences I most wanted the guide to contain

1. "`highlights(t)` keeps light whose Rec. 709 luminance, on straight colour in linear light, is above `t`, with
   no knee; `blur(r)` is a Gaussian with σ = r / 3, transparent outside the input, and its output may grow the
   layer bounds by 3 × r."
2. "Before you share a package, give it your own id (`craft-ext new glow --id com.you.glow`); `pack` refuses
   `com.example`, and an id can never change after documents use it."
3. "When you change the look, run `craft-ext test --bless` and look at the new images in `tests/golden/`; the
   preview keeps updating while a test fails, and `pack` refuses until they pass."
4. "Any body can take ports: `i.frames.at(-1)` is the frame one step before, in the clock you declared, and
   host operations work on it as on `source`."
5. "A command may return many operations in one `Change`; the host commits them together or not at all, and it
   rejects a target only if a field you change was changed by someone else."

## 7. Verdict

**Plugin one in an afternoon?** Yes, on the happy path, if the SDK exists as the guide shows: four lines, one
`dev` command, one click. The risk is not the API; it is shipping a glow whose look I could not predict (threshold
measure, blur width, cropping at the layer edge) and a placeholder id, and neither is caught.

**Plugin two in a day?** Only if a host-operation body may read a frames window. If temporal reads require a
kernel, I must write a threshold, a separable blur with reach and an additive blend by hand over three UHD float
planes, against an interpreted-on-macOS speed tier, with no temporal fixture: two to three days and a slower
effect. Even on the good path, the clock choice and the `at(k)` meaning are guesses that tests would not catch.

**Plugin three?** About a day, mostly blocked on clips: the layer half is clear and its failure handling is the
best part of the design, because the types and the host make the denied and stale cases safe without my code.

**The single biggest thing in my way:** the host-operation vocabulary is undefined. The guide's brevity rests on
three operations whose exact maths, edge, alpha and extent are unstated, and whose reach (can they take frames?)
decides whether the second plugin is a one-line change or a rewrite. The counts in the draft are credible for
the API shape; they do not count the semantics an author must learn to get a correct picture.
