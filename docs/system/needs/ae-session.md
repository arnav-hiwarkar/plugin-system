# What After Effects' session-side tools need

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

This file tests the plugin-system design against the session-side half of the After Effects ecosystem: everything
EffectCraft must host besides rendering. That is scripts and script panels, extension panels, rigs, keyframe
assistants, expression tools, layout tools, organisers, render-queue tools, asset browsers, bridges to other apps,
exporters, text tools, review panels and automation. A sibling file covers render-side effects. It tears down 28
products, writes a build sheet for each on our kinds, classifies the other session-side rows of the EffectCraft
inventory and ranks what is missing. Nothing in the design is built: every "provides" below means "a chapter specifies
it", never "it works". Chapter references are to files in `docs/system/`; "D18" means row D18 of
[decisions.md](../decisions.md). Product facts come from public pages found on 12 December 2026 (section 9); what
could not be confirmed is in section 10.

## 1 Summary

- **Teardowns: 28 products.** 4 Buildable, 19 Buildable with a named loss, 5 Blocked.
- **Five of the 19 rest on one undefined type.** Duik, RubberHose, Joysticks 'n Sliders, Limber and Ray Dynamic
  Color write expressions as their output, and `ExpressionPlan` has a name but no definition, no read side and no
  error report (G-AES-01). The only written route is one EffectCraft app command. If that contract is not written,
  those five drop to Blocked.
- **The five Blocked share three roots.** No network or account (Frame.io panel, AI-assist panel), no link to an app
  outside the suite (Overlord), no way to start or run a render outside the window (BG Renderer MAX), and no read of
  an existing expression (Expressionist).
- **Inventory: 36 session-side rows** (EC044, EC065, EC066, EC068 to EC100). 4 buildable as written, 21 with a named
  loss, 11 blocked. The other 64 rows are render-side and belong to the sibling file.
- **24 gaps, G-AES-01 to G-AES-24.** The top five: the expression contract (01), network, accounts and licences as
  an owner decision (02), draft and call ceilings against bulk rig and bake runs (03), a non-rendering control group
  on a layer (04), and render-queue control (05).
- **What holds up well.** Typed keys with separate temporal ease and spatial tangents, one undo step per command,
  recorded command questions, `KeyframeGraph` and `CurveEditor` host widgets, `asset.source` paging, `data.connector`
  plus `batch@1`, and the exporter slot in the render queue cover the keyframe, sequencing, data-merge and export
  classes with little invention.
- **What does not.** The motion family has seven edit operations. Real tools need many more (shift keys, move
  markers, set spans, switches, shape contents, path-valued keys), and today those fall to EffectCraft app commands,
  so "portable to FilmCraft, FigCraft and AniCraft" is not true for this class yet.
- **Recommended inventory additions: 15 rows** (section 2), including Limber, Flow, AEUX, Explode Shape Layers,
  True Comp Duplicator, Rift, AfterCodecs, a frame-review panel and an AI-assist panel.
- **Contradictions found: 8** between chapters (end of section 6). The largest: `kinds.md` section 2.7 uses a
  `shift_keys` operation that `document-api.md` section 7.1 does not have, and `kinds.md` section 4 lists Duik as
  covered while the expression type it needs is undefined.
- **Author cost is high for the five largest products** (section 7): each is a rewrite in Rust from a scripting
  language, with every host call declared ahead, and three of the five lose their business model with the network.

## 2 Inventory check

The inventory ([redesign/apps/effectcraft.tsv](../../redesign/apps/effectcraft.tsv), EC001 to EC100) gives 36 rows
to session-side tools and 64 to effects. [AE-PLUGINS.md](../../AE-PLUGINS.md) lists 100 products with a different
split and names some classes the inventory lacks (rows 49, 86, 87, 90, 91, 97). I checked both against vendor pages,
shop pages and "best of" lists found on 12 December 2026. No public sales ranking for the main script shop was found,
so "matters most" below rests on how often a product appears in roundups and tutorials, which is a weak measure.

### Classes and products the inventory misses

| Missing | Class | Why it matters | Evidence | Proposed row |
|---|---|---|---|---|
| Limber 2 | Shape-layer limb rig | Third major limb rig beside Duik and RubberHose; limbs are drawn by expressions | aescripts.com/limber | EC101, script, rig |
| Flow | Easing curve panel | The reference curve-editor panel for key easing; preset libraries | aescripts.com/flow | EC102, panel, timeline |
| AEUX | Design-to-motion bridge | Figma and Sketch layers rebuilt as shape and text layers from a JSON file; repository archived 21 June 2025 but still the open reference for the class | google.github.io/AEUX, github.com/google/AEUX | EC103, panel, bridge |
| Explode Shape Layers 3 | Shape-content splitter and merger | Standard tool for vector art imported as one shape layer | aescripts.com/explode-shape-layers | EC104, panel, vector |
| True Comp Duplicator | Deep duplicate | Duplicates a composition hierarchy with naming rules | toolfarm.com/?p=21245 | EC105, script, project |
| Rift | Layer, key and marker sequencer | Shift, sequence, stagger and randomise; Adobe added a simpler built-in in 2025 | aescripts.com forum 286, Adobe community 15377310 | EC106, script, timeline |
| AfterCodecs | Exporter and encoder | ProRes, H.264, H.265 and HAP from the render queue on both desktop systems | aescripts.com/aftercodecs | EC107, native, codec |
| Font Manager, Font Styles Library | Font and text-style managers | Saved text styles and animated typeface packs | aescripts.com/font-manager | EC108, panel, text |
| Motion Graphics Template authoring | Built-in workflow | Templates with exposed controls for editors; a whole market of template sellers depends on it | helpx.adobe.com (creating-motion-graphics-templates) | EC109, builtin, template |
| Project cleaners and collectors | Project hygiene | Remove unused, consolidate, sort into folders, collect files | Adobe help and three third-party scripts | EC110, script, project |
| Frame.io V4 panel | Review and approval | Upload from the render queue, comments as markers | help.frame.io 15291379 | EC111, panel, review |
| AI-assist panels | Assistant | AE GPT and others write expressions and scripts and run them; Adobe's own assistant entered public beta in September 2026 | aescripts.com/ae-gpt, Adobe community 1635658 | EC112, panel, assistant |
| Subtitle import and export | Text and captions | SRT and WebVTT to text layers and back | aescripts.com/pt_importsubtitles | EC113, script, text |
| Ray Dynamic Color | Linked colour palettes | Palette swatches bound to colour properties by expressions | aescripts.com/ray-dynamic-color | EC114, script, colour |
| AEJuice Pack Manager | Asset hub | Free hub panel with paid packs; the second big asset browser beside Animation Composer | aejuice.com/download | EC115, panel, assets |

Two further names appeared in roundups and were not torn down: MoBar (a toolbar of more than 150 tools) and Kease (an
easing panel). Both fit classes already covered by Motion and Flow.

### Rows whose facts have moved

| Row | Inventory says | What I found | Action |
|---|---|---|---|
| EC069 Duik | Duik | The current product is Duik Ángela (version 17), free and under GPL version 3 | Rename; note the licence so nobody reads its source |
| EC070 Rubberhose | Rubberhose | RubberHose 3 is a rewrite with RubberPins and RubberRig for raster art | Update |
| EC075 Mt. Mograph Motion Studio | One product | Two products: Motion 4, an extension with a lifetime licence, and Motion Studio, a desktop app plus extension with monthly tools | Split into two rows |
| EC084 LottieFiles | Export panel | Now exports plain and optimised JSON, dotLottie and TGS; upload needs sign-in | Update |
| EC090 BG Renderer MAX | Background render | Still sold; the host's own multi-frame rendering removed part of its reason | Keep, mark as shrinking |
| EC098 aerender | Built-in | A command-line renderer shipped with the host, not a plugin | Keep as a host feature row |
| EC089, EC092, EC097 | Adjacent tools | Process-level servers and farm managers; none is a plugin inside the app | Keep as host or operations rows |

One platform fact affects every panel row. Adobe's newer plugin platform reached public beta in After Effects 27.1
in November 2026, with general release aimed at the second quarter of 2027. The older web-panel platform is to be
off by default from December 2028 and removed from new versions from December 2029. Standalone scripts and script
panels are expected to keep working. So most panel vendors face one rewrite in the next three years whatever we do.
Which products use which platform was not confirmed per product (section 10).

Rows I did not search individually and classify from the inventory's own description only: EC066, EC076, EC080,
EC082, EC085, EC091, EC093, EC094, EC095, EC096 and EC100.

## 3 Teardowns

Each teardown has four parts. **Anatomy** describes the product in my own words from public material: the user's
steps, what it reads and writes in the document, how many edits a typical run makes, what it needs from the UI and
from outside the app. **Needs** lists what a host must offer. **Build sheet** maps it to our kinds, extensions,
permissions, compute path, document API level, UI and saved state, with the chapter that provides each. **Verdict**
is one of Buildable, Buildable with a named loss, or Blocked.

Four notes apply to all 28.

- **Edit counts are estimates.** No vendor publishes them. I derived each from the documented behaviour (layers,
  effects, expressions and keys a run creates). Treat them as orders of magnitude (section 10).
- **Short sheets.** A sheet leaves out the Extensions row when the product needs none, and the Compute path row
  when the product runs only session code.
- **Levels.** Level 1 is the common node model, level 2 a family, level 3 an EffectCraft app command
  (`document-api.md` sections 2, 7 and 8).
- **The standing limits** the sheets test against are in `permissions.md` section 13 and `document-api.md` section
  14: a command gets 128 host calls, 1 s of work and 5 s elapsed; a draft holds at most 1,000 steps and 8 MiB; a job
  gets 4,096 host calls and one final transaction.

The 28, by class:

| Class | Products |
|---|---|
| Rigging and character animation | 3.1 Duik Ángela, 3.2 RubberHose 3, 3.3 Joysticks 'n Sliders, 3.4 Limber 2 |
| Keyframe and easing assistants | 3.5 Flow, 3.6 EaseCopy, 3.7 Rift |
| Tool suites and launchers | 3.8 Motion 4 and Motion Studio, 3.9 KBar 3 |
| Expression tools | 3.10 Expressionist and iExpressions, 3.11 Ray Dynamic Color |
| Shape, layout and project tools | 3.12 Explode Shape Layers 3, 3.13 True Comp Duplicator, 3.14 Project cleaners and collectors |
| Asset browsers and presets | 3.15 Animation Composer 3, 3.16 Font and text-style managers |
| Bridges to other apps | 3.17 Overlord 2, 3.18 AEUX |
| Exporters and codecs | 3.19 Bodymovin and LottieFiles, 3.20 AfterCodecs, 3.21 GifGun 2 |
| Data, templates and batch | 3.22 Templater and Templater Bot, 3.23 Motion Graphics Template authoring, 3.24 Automation Blocks |
| Render automation | 3.25 BG Renderer MAX and RenderGarden |
| Text | 3.26 Subtitle import and export |
| Review and assistants | 3.27 Frame.io V4 panel, 3.28 AI-assist panels |

### 3.1 Duik Ángela (RxLaboratory): full character rigging toolkit

**Anatomy.** A free dockable panel with several hundred functions in tabs. The core flow: the user creates bone
layers (or converts puppet pins to bones), selects them and presses Auto-rig. The tool recognises limb types from
predefined bone names, adds inverse-kinematics constraints for two-bone and three-bone chains and Bezier chains, and
creates controller layers (shape layers by default; nulls and raster controllers are offered because they evaluate
faster). It can add a root controller, an IK/FK switch, and constraints such as parent-across-time links, path
constraints and look-at. Other tabs add automations (wiggle, spring, walk cycle, motion trail, effector) and tools
(bake expressions to keys to speed up a rig, keyframe tools, a camera rig). It reads layers, parenting, transforms,
puppet pins, selected properties and keys. It writes layers, parent links, controller effects that hold the rig's
sliders and checkboxes, shape contents for controllers, and one or more expressions on each rigged property. A
two-leg, two-arm, spine and head rig makes about 25 new layers, 40 effects and 150 to 300 expressions, in one undo
step. A bake over 10 seconds at 30 frames per second on 20 properties writes about 6,000 keys. It needs a docked
panel with icon buttons, modifier-click variants, and small option dialogs. It needs no network, no account and no
licence check. Its source is GPL version 3 and was not read.

**Needs.** Create layers and shape contents · parent with compensation · add grouped controls to a layer · write
expressions that refer to other layers robustly · read back and remove expressions · sample a property over time and
write keys in bulk · hundreds of edits in one undo step · solver functions callable from expressions.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×30 to 60 (create bones, auto-rig, each constraint, bake); `expr.function` ×12 (two-bone and chain solvers, springs); `motion.modifier` for follow-through on text and shape copies only; `ui.panel`; `tool.pointer` to place bones in the viewer | `kinds.md` §2.7, §2.4, §2.8, §2.9; composition row 9 in §4 |
| Extensions | `preview@1` on the option commands. `prompts@1` is not offered by EffectCraft, so point picks use `tool.pointer` | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Compute path | Values: pure functions called by the host expression evaluator, at most 2 µs per call | `kinds.md` §2.4 |
| Document API | Level 2 for layers, parents, keys (`motion.layer`, `parent`, `put`, `evaluate`); level 3 for `effect.apply`, `layer.addShapeItem` and `prop.setExpression`; expressions through `motion.expression` once defined | `document-api.md` §7.1; `apps/effectcraft.md` §3 |
| UI | Dock panel with `TileGrid` of buttons; forms in the `dialog` slot | `ui.md` §3.4, §8 |
| Saved state and fallback | The rig is native layers, native control effects and expression text naming package functions. Without the plugin the expressions fail to evaluate; fallback is saved samples or the base value | `kinds.md` §2.4 (Saved) |

**Verdict: Buildable with a named loss.** Losses: the write path is one EffectCraft app command with "host grammar
and budget" and nothing more, because `ExpressionPlan` is undefined (G-AES-01); a rig's controls become many
single-value control effects, not one named group (G-AES-04); solvers must take every input as an explicit argument
because `expr.function` reads nothing (G-AES-09); a full auto-rig and a long bake sit close to or over the 1,000-step
draft (G-AES-03); tools that inspect or repair an existing rig cannot read expressions back. A rig also stops working
on a machine without the plugin, where the original keeps working anywhere because its expressions are
self-contained.

### 3.2 RubberHose 3 (Battle Axe): bendy limbs on shape layers

**Anatomy.** A small panel. The user picks a limb preset and presses a button; the tool makes a hose (one shape
layer whose path runs between two controller layers) with controls for hose length, bend radius, bend direction and
auto-flop. The path is drawn by expressions, which the vendor describes as drawing paths with maths; many hoses slow
a composition, so the panel offers a bake to keys and an unbake. Styles (stroke, taper, colour) are copied between
hoses from a style clipboard. RubberPins applies the same bend to puppet pins, and RubberRig to layered raster
limbs. A hose stops working if its layer is renamed outside the tool, so the panel has a rename button. It reads
selected layers and their names. It writes three layers per hose, 6 to 10 controls, shape contents, and 5 to 15
expressions, in one undo step; a character has 4 to 8 hoses. It needs a docked panel with a preset list and
drag-to-reorder styles. Licence: one-time purchase with a key; activation details were not confirmed.

**Needs.** A path computed live from two moving points and several numbers · controls on a layer that expressions
read · bake a path property to path-valued keys · references that survive renames.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `vector.generator` "hose" placed in shape contents, with point, length and bend parameters; `command` ×10 (make hose, bake, unbake, copy style, rename); `ui.panel`; `asset.preset` ×20 for limb styles | `kinds.md` §2.3, §2.7, §2.13 |
| Extensions | `interact@1` for on-canvas bend handles | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Compute path | Kernel over a `PathSet`; pure, re-run when a parameter changes | `kinds.md` §2.3 |
| Document API | Level 3 `layer.newShape`, `layer.addShapeItem`, `prop.setExpression` to bind the generator's two point parameters to the controller layers; level 2 `motion.parent` | `apps/effectcraft.md` §3 |
| UI | Dock panel; generated inspector for the hose; expression affordance on parameters where the slot offers `anim@1` | `ui.md` §2.6, §6.2 |
| Saved state and fallback | Live placement; fallback is materialised geometry or the original paths with a badge. Bake uses Expand | `kinds.md` §2.3; `persistence.md` §8 |

**Verdict: Buildable with a named loss.** This design is better than the original in one way: the hose is a live
generator, not expression text, and references are ids, so renaming cannot break it. Losses: binding the generator's
points to controller layers still needs an expression or a link, which is G-AES-01; whether EffectCraft's shape
contents accept a `vector.generator` placement and what the contents tree looks like is stated only as "EC shape
contents" (G-AES-06); bake to path-valued keys needs a path `Field` type, which is not stated (G-AES-06); RubberPins
needs puppet pin nodes, which no chapter lists.

### 3.3 Joysticks 'n Sliders: pose-based rigs

**Anatomy.** A script panel. For a joystick, the user sets five consecutive keyframes on any number of layers:
origin, right, left, top and bottom poses. They select the layers and press a button. The tool creates an on-stage
joystick controller (a small shape with a bounded handle) and writes an expression on every property that had those
five keys, blending the poses by the handle's position. Sliders work the same way with one pose per slider and live
in the effect stack of a slider null. Any property that interpolates can be bound; path shapes are bound by storing
baked pose data, and unbinding removes that data first. Version 1.7 sped up the path expressions. It reads keys on
every property of the selected layers. It writes two or three controller layers, one expression per bound property
(50 to 500 on a face rig), and baked pose data, in one undo step. It needs a docked panel and a controller the user
drags in the viewer. Sold through a script shop with its licence framework.

**Needs.** Read all keyed properties under a layer set · write one expression per property · store pose data with
the property or layer · a draggable on-stage controller with bounds · blend functions over numbers, vectors, colours
and paths.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×8 (make joystick, make slider, bind, unbind, switch template); `expr.function` ×4 (two-axis and one-axis pose blends over numbers and vectors); `ui.panel` | `kinds.md` §2.7, §2.4, §2.8 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Compute path | Values | `kinds.md` §2.4 |
| Document API | Level 1 `Query` for keyed properties (`Source::Animated`); level 2 `motion.keys`; pose data in plugin-owned data on the layer (64 KiB per value, 128 keys per owner); level 3 `prop.setExpression`, `effect.apply` for sliders | `document-api.md` §2, §3, §7.1; `persistence.md` §10 |
| UI | Dock panel; the joystick is a native shape layer whose position the host bounds only if expressions can clamp it | `ui.md` §6.2 |
| Saved state and fallback | Expressions naming package functions plus pose data that follows duplicate and paste; fallback is saved samples | `kinds.md` §2.4; `persistence.md` §10 |

**Verdict: Buildable with a named loss.** Losses: path-shape poses cannot be blended, because `expr.function` has no
path value and path-valued curves are unstated (G-AES-09, G-AES-06); the original keeps the five pose keys on the
property and the expression reads them, which needs the expression language to read the property's own keys
(G-AES-01); a 500-property face rig is 500 expression writes plus reads and passes the 128-call command budget
unless writes are staged locally (G-AES-03).

### 3.4 Limber 2 (Steve Kirby and Mike Overbeck): shape-layer IK limbs

**Anatomy.** A panel. The user draws a bendy path or picks a preset and presses a button; the tool builds a limb:
a shape layer drawn between a start and an end controller, with a Limber effect on the limb layer holding its
controls. Features named by the vendor: IK and FK blend, anti-pop near full extension, foreshortening, limb swapping,
a free-kinematics mode, styling of shape and colours, and bones for rigging existing artwork "based on a single
expression". A cheaper Lite edition exists. It reads the selected path or layers. It writes three or four layers per
limb, one control group with 15 to 30 values, shape contents and expressions, in one undo step. Whether the Limber
effect is compiled native code or a script-defined control group was not confirmed.

**Needs.** As RubberHose, plus one named control group with many typed values, and tapered strokes.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `vector.generator` "limb"; `command` ×12; `ui.panel`; `asset.preset` for limb styles | `kinds.md` §2.3, §2.7, §2.13 |
| Extensions | `interact@1`; `geometry@1` to read the user's drawn path as a limb profile | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Compute path | Kernel over paths | `kinds.md` §2.3 |
| Document API | Level 2 vector `contours`, `segments` to read the drawn path; level 3 for shape items and expression binding | `document-api.md` §7.4; `apps/effectcraft.md` §3 |
| UI | Dock panel; generated inspector for the 15 to 30 limb parameters, grouped | `ui.md` §2 |
| Saved state and fallback | Live placement; materialised geometry when the plugin is missing | `kinds.md` §2.3 |

**Verdict: Buildable with a named loss.** The generator's own parameter group replaces the Limber effect, which is
a gain. Losses: the same expression binding and shape-contents gaps as RubberHose (G-AES-01, G-AES-06); bones for
raster artwork need a control group on an arbitrary layer (G-AES-04).

### 3.5 Flow: easing curve panel

**Anatomy.** A panel with a square curve editor. The user selects keys, drags two handles to shape a cubic curve
and presses Apply; the tool sets the outgoing ease of each selected key and the incoming ease of the next so the
segment follows the curve. It ships 25 presets, reads and writes preset libraries as files, accepts cubic-bezier
numbers, can apply to many keys at once, and can write the curve as an expression. It reads selected keys with
their values, times and neighbours. It writes two ease values per segment: 2 to 400 writes per run, one undo step.
It needs a docked panel with a custom-drawn curve, drag handles, a preset grid and import and export of library
files. Sold through a script shop.

**Needs.** Selected keys with neighbours · typed temporal ease per side · conversion between a unit curve and the
host's ease model · a curve widget · preset files.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×3 (apply, read curve from selection, apply as function); `expr.function` ×1 (cubic ease); `ui.panel`; `asset.preset` ×25 | `kinds.md` §2.7, §2.4, §2.13 |
| Extensions | `preview@1` for live apply while dragging | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` with selection scope; `files` only for library import and export | `permissions.md` §2, §6 |
| Document API | Level 2 `motion.selected_keys`, `keys`, `ease_many(&[(key, side, ease)])`. Worked example B is this product's core | `document-api.md` §7.1, §16 B |
| UI | Dock panel with the `CurveEditor` host widget and a `TileGrid` of presets | `ui.md` §3.5, §3.4 |
| Saved state and fallback | Native eases; nothing to fall back from. Presets in private settings (1,024 keys, 1 MiB per value) | `permissions.md` §6 |

**Verdict: Buildable.** The ease patch "preserves all unmentioned fields", which is what the product needs. Two
points to watch, neither a blocker: the `Ease` type's units are not spelled out, so the conversion from a unit curve
on a property with physical units is the plugin's guess until they are; the expression mode waits on G-AES-01.

### 3.6 EaseCopy: copy eases without values

**Anatomy.** A tiny panel with one button. Click copies the eases of the selected keys. Alt-click pastes eases onto
other selected keys without changing values. Shift-click pastes values without changing eases. It works across
properties of different types and many keys at once, which means converting ease speed between properties with
different units and dimensions. It reads selected keys. It writes eases or values on 1 to 200 keys in one undo step.
It needs a compact dockable panel, modifier-clicks and a way to be driven from a launcher with an argument.

**Needs.** Selected keys · ease read and write per side · value write without touching ease · modifier state on a
click · a held clipboard between two runs.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×3 (copy, paste eases, paste values); `ui.panel` | `kinds.md` §2.7, §2.8 |
| Permissions | `document.read`, `document.edit` with selection scope | `permissions.md` §2 |
| Document API | Level 2 `motion.selected_keys`, `keys`, `ease`, `put` with `Upsert`; modifiers arrive in the invocation context | `document-api.md` §7.1, §9 |
| UI | Dock panel with three buttons, or one canvas-drawn button | `ui.md` §3.3, §4.7 |
| Saved state and fallback | Session state holds the copied eases; native result | `kinds.md` §2.7 (State) |

**Verdict: Buildable.** The one-button, three-modifier design needs a canvas-drawn button, because standard widget
activation carries no modifier state in `ui.md` (G-AES-19); three buttons work today. Launcher arguments are covered:
commands take typed `Args` and are exposed to macros.

### 3.7 Rift: shift, sequence, stagger and randomise

**Anatomy.** A panel with four modes. The user selects layers, keys or markers and chooses to shift them by a fixed
amount, sequence them over a span with an easing curve from linear to exponential, stagger them in sets, or
randomise between a minimum and a maximum. It reads the in and out points and start times of selected layers,
selected keys and layer markers. It writes one time change per layer, key or marker: 5 to 500 writes in one undo
step. It needs a docked panel with number fields and a curve choice. Adobe added a simpler drag-to-offset feature to
its beta in 2025 without easing or randomising.

**Needs.** Selection order · layer span read and write · key time shift · marker read and move · seeded random.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×4; `ui.panel` | `kinds.md` §2.7, §2.8 |
| Extensions | `preview@1` | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` with selection scope | `permissions.md` §2 |
| Document API | Level 1 `tx.set` on a layer's start, in and out properties; level 2 `motion.keys`, `remove` and `put` to move keys | `document-api.md` §5, §7.1; `apps/effectcraft.md` §3 (Layer node) |
| UI | Dock panel, generated form | `ui.md` §2, §3.3 |
| Saved state and fallback | Native | |

**Verdict: Buildable with a named loss.** The loss is markers: `motion.marker` creates one, but no operation reads,
moves or removes markers (G-AES-11). Keys can be moved only by remove and re-insert, which loses key identity and
selection; the `shift_keys` call used in the `kinds.md` command example does not exist in the motion family
(G-AES-11). Selection order ("the order I clicked") is not stated as part of `Selection`.

### 3.8 Motion 4 and Motion Studio (Mt. Mograph): tool suite

**Anatomy.** Motion is a large extension panel: the vendor's earlier version listed more than 35 tools, and version
4 adds an animation assistant with a keyframe library, small one-purpose panels, and a canvas for arranging tools.
Typical tools: easing sliders, anchor-point mover, clone keys, burst, orbit, null and parent helpers, text breakers,
colour rigs and renamers. Most tools read the selection and write keys, layers, effects or expressions, 1 to 200
edits per click, one undo step each. Version 4 has a lifetime licence. Motion Studio is a separate desktop app with
an extension, sold as a subscription with new tools each month, which implies an account and downloads. Exact tool
names and counts for version 4 were not confirmed.

**Needs.** Many small commands · a dense, restylable panel · a keyframe library applied to selected properties ·
tools that create expressions and controls · account, updates and tool downloads for the Studio edition.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×40 to 100; `ui.panel` ×1 to 5; `expr.function` ×10; `asset.preset` for key patterns; `asset.workspace` for panel layouts | `kinds.md` §2.7, §2.8, §2.4, §2.13 |
| Extensions | `preview@1` | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Compute path | Values | |
| Document API | Levels 1 and 2 for keys, layers and parents; level 3 for effects, shape items, text and expressions | `document-api.md` §7.1; `apps/effectcraft.md` §3 |
| UI | Dock panels; `TileGrid`, sliders, canvas for custom controls; floating panels | `ui.md` §3, §4, §8 |
| Saved state and fallback | Native results; private settings for user layouts | `permissions.md` §6 |

**Verdict: Buildable with a named loss.** The Motion 4 tool set is ordinary command work. Losses: monthly tool
delivery, account and subscription checks need the network (G-AES-02) and a licence contract (G-AES-12); new tools
cannot arrive as data, because every command and its operation set is fixed in the package at build time, so "new
tools every month" means a new package each month; the keyframe library needs a way to apply a saved fragment of
keys and effects to a selection (G-AES-07).

### 3.9 KBar 3 (Kraft): user-built toolbars

**Anatomy.** A panel of user-defined buttons. Each button runs one of: apply an effect, apply a preset, invoke a
host menu command, open another extension, set an expression, run a script file or an inline scriptlet, or run a
shell command. Buttons take icons or text labels, colours, spacers and modifier variants; toolbars export and import
as files. It needs the host preference that lets scripts write files and use the network. It reads nothing itself.
Each button makes whatever edits its target makes. It needs several docked toolbars, a settings dialog with an icon
picker and file pickers, and per-button keyboard shortcuts.

**Needs.** Enumerate effects, presets and commands · run any of them by an id chosen at run time · run user scripts
· launch programs · user-assigned shortcuts per button.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.panel` ×4; `command` ×3 (apply effect by catalogue item, apply preset, set expression text); `asset.macro` for step lists; `asset.snippet` for expression text | `kinds.md` §2.8, §2.7, §2.13 |
| Extensions | `scripts@1` would carry user scripts, but EffectCraft is not among its hosts | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit`; `files` for toolbar import and export | `permissions.md` §2, §6 |
| Document API | Level 1 `doc.catalogue(kinds)` lists effects, presets and commands; level 3 `effect.apply`. No operation runs a command chosen by id at run time: "No runtime string escape" | `document-api.md` §2, §8 |
| UI | Dock panels; `TileGrid`; menus may hold host command references through `m.command(cmd)` | `ui.md` §3.4, §3.7 |
| Saved state and fallback | Private settings; nothing in the document | `permissions.md` §6 |

**Verdict: Buildable with a named loss.** What survives is a toolbar for effects, presets, expressions and the
package's own commands. Losses: script and scriptlet buttons (script evaluation is marked `Core` and never offered to
guests, and EffectCraft removes installed scripts); shell commands (never); host menu commands and other packages'
commands as buttons (G-AES-08); user-assigned shortcuts per button, since shortcuts bind to manifest commands
(G-AES-19). For many users the script buttons are the product.

### 3.10 Expressionist and iExpressions: expression editor and library

**Anatomy.** Expressionist is a code editor in a panel: syntax colouring, line numbers, several cursors, inline
errors. The user selects properties and presses a key to apply the editor's text to all of them, loads the
expression from the first selected property, toggles expressions on or off, or clears them. A scripting mode runs
the text as a script. iExpressions is the library side: a browsable set of ready expressions with a generated form
for each one's inputs, applied to the selected property, with link fields that point at other layers. They read the
selected properties and their expression text, enabled state and error. They write expression text on 1 to 100
properties per run and toggle enabled flags, one undo step. They need a docked code editor, a list or tree browser,
and forms.

**Needs.** Read expression text, enabled state and error per property · write text to many properties · a code
editor with the host language's grammar, completion and diagnostics · a function and snippet library · node-pick
fields.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` ×5 (apply, load, toggle, clear, apply library item); `expr.function` ×50 to 100 for the library; `asset.snippet` ×100 for expression text | `kinds.md` §2.8, §2.7, §2.4, §2.13; traceability K19 in §5 |
| Permissions | `document.read`, `document.edit` with selection scope | `permissions.md` §2 |
| Compute path | Values | `kinds.md` §2.4 |
| Document API | Write: level 3 `prop.setExpression`. Read: nothing. The EffectCraft property node lists `expression` among its fields, but no operation or type returns the text, the enabled flag or an error | `apps/effectcraft.md` §3; `document-api.md` §7.1 |
| UI | `CodeEditor` widget with a host highlighter list, diagnostics and a completion request; `Tree`; node questions for link fields | `ui.md` §3.3, §3.4; `kinds.md` §2.7 (Questions) |
| Saved state and fallback | Expression text in the document; functions resolve by name | `kinds.md` §2.4 |

**Verdict: Blocked** for the editor, by G-AES-01: an editor that cannot load the expression it is editing, or show
its error, is not this product. The fix is small. The library half is Buildable today: functions as `expr.function`,
text as `asset.snippet`, listed in the host's function browser.

### 3.11 Ray Dynamic Color: linked palettes

**Anatomy.** A panel shows a palette of swatches. The user selects layers and clicks a swatch; the tool links each
fill, stroke or effect colour to that swatch with a plain host expression, so changing the swatch recolours every
linked property. Palettes live in the project (as a palette layer or composition), can be built from the colours in
the scene, renamed without breaking links, swapped, and switched on and off. Text and solid layers need a fill
effect first. Because the links are plain expressions, a project opens correctly on a machine without the tool. It
reads colours of selected layers and the palette. It writes one expression per linked property (10 to 300) and, for
text and solids, one effect each; one undo step.

**Needs.** Colour properties across shapes, effects and text · a palette stored in the document · links that
survive without the tool · find all properties linked to a swatch.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×8; `ui.panel`; `asset.palette` for starter palettes; `ui.decorations` to badge linked layers | `kinds.md` §2.7, §2.8, §2.13, §2.6 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Document API | Level 1 `Query` with `has` over colour properties; `tx.link` between properties, if a link can stand for a colour reference; level 3 `effect.apply` for colour controls and fills, `prop.setExpression` | `document-api.md` §3, §5; `apps/effectcraft.md` §3 |
| UI | Dock panel with colour swatches; colour drag payloads | `ui.md` §3.3, §3.8 |
| Saved state and fallback | Native colour control effects plus native expressions: works without the plugin, as the original does | `persistence.md` §4 |

**Verdict: Buildable with a named loss.** If the links are host expressions with no package function, the "opens
anywhere" property is kept. Losses: the expression contract (G-AES-01); "which properties link to this swatch" needs
reverse references or expression reads, and neither is specified (G-AES-01, G-AES-17); `tx.link` is declared but what
a link between two properties means in EffectCraft is not.

### 3.12 Explode Shape Layers 3 (Zack Lovatt): split and merge shape layers

**Anatomy.** A toolbar of icon buttons. Explode turns each group in a shape layer's contents into its own layer.
Merge combines several shape layers into one. Modifier keys change the action: one merges, one deletes the source,
one limits the action to selected groups. Options centre anchor points and split fills from strokes. A convert
button turns imported vector layers into shape layers and removes artboard rectangles. It reads the contents tree
of selected shape layers: groups, paths, fills, strokes, gradients, transforms. It writes one layer per group (an
icon set is 20 to 300 groups), each with copied contents and compensated transforms, in one undo step.

**Needs.** Read and copy shape-content subtrees between layers · keep visual position when re-parenting · delete
sources · gradients and stroke details preserved.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×5; `ui.panel` or toolbar placement | `kinds.md` §2.7, §2.8 |
| Permissions | `document.read`, `document.edit` with selection scope | `permissions.md` §2 |
| Document API | Level 1 `tx.duplicate(node, CopyMode)`, `move_to`, `delete` on shape children, which have stable ids; level 2 vector `contours`, `bounds`; level 3 `layer.newShape` | `document-api.md` §5, §7.1, §7.4 |
| UI | Toolbar slot or a narrow dock panel | `ui.md` §6.2 |
| Saved state and fallback | Native | |

**Verdict: Buildable with a named loss.** The common model's duplicate and move carry most of it. Losses: no chapter
says what the shape-contents tree is in EffectCraft (node types for group, fill, gradient, stroke, trim, repeat),
whether `move_to` across layers compensates transforms, or what `CopyMode` offers (G-AES-06); 300 groups at three to
four steps each crosses the 1,000-step draft (G-AES-03); modifier-click needs separate buttons (G-AES-19).

### 3.13 True Comp Duplicator: deep duplicate

**Anatomy.** A script dialog. The user selects compositions and runs it; the tool duplicates each one together with
every nested composition below it, so the copy shares nothing with the original, then renames the copies by suffix,
search and replace or number increment, and can group them in a new folder. Footage is shared, not copied, unless
asked. User reports mention expressions that still point at the original controllers. It reads the project tree
and each composition's layer sources. It writes N new compositions (5 to 200), relinks each copied layer's source,
renames, and creates folders, in one undo step.

**Needs.** Walk source references · duplicate compositions once each · rewire references inside the copy · retarget
expressions · rename and file into folders.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×1 with a generated form | `kinds.md` §2.7 |
| Extensions | `preview@1` to show the name plan | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Document API | Level 1 `Node::references` to walk sources, `tx.duplicate`, `tx.set` for names, `tx.create` and `move_to` for folders. The EffectCraft plan states the deep-duplicate rule: topological order, a shared child copied once, edges inside the copy rewritten, outside references kept by explicit choice | `document-api.md` §2, §5; `apps/effectcraft.md` §3 |
| UI | Host form in the `dialog` slot | `ui.md` §8 |
| Saved state and fallback | Native | |

**Verdict: Buildable.** The host does the hard part, which is the right place for it. Two holes to close in the
text: `CopyMode`'s variants are not listed anywhere, and "edges rewritten" covers expressions only if expressions
hold references and not names (G-AES-01).

### 3.14 Project cleaners and collectors (built-in commands and third-party scripts)

**Anatomy.** The host has four built-in actions: remove unused footage, reduce the project to selected
compositions, consolidate duplicate footage, and collect files (copy every source file into one folder with a
report). Third-party scripts add sorting items into folders by type, naming rules, colour labels and finding
missing or duplicated items. They read every project item, its type, its uses and its source file. They write
folder moves, renames and deletes (50 to 5,000 edits on a large project) and, for collect, copy files. They need a
dialog or a small panel.

**Needs.** List all items with type and use count · move, rename, delete · content identity for duplicates · copy
source files to a chosen folder · relink missing files from a folder.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×6; `doc.checker` for missing, unused and duplicate items; `ui.panel`; `asset.preset` for folder rules | `kinds.md` §2.7, §2.6, §2.13 |
| Extensions | `live@1` is not offered by EffectCraft; `batch@1` for headless runs | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit`; `files` for relink from a picked folder | `permissions.md` §2, §6 |
| Document API | Level 1 `doc.assets(folder)`, `tx.move_to`, `set`, `delete`, `create`; `tx.relink(asset, input, expected digest)` | `document-api.md` §5, §10 |
| UI | Dock panel with a `Tree`; host form | `ui.md` §3.4 |
| Saved state and fallback | Native | |

**Verdict: Buildable with a named loss.** Sorting, renaming and labelling are plain common-model edits. Losses:
"unused" needs reverse references or a use count, and `AssetInfo` returns "only approved fields" with no list
(G-AES-17); duplicate detection needs a content digest in `AssetInfo`; collect files cannot be a plugin at all,
because a plugin never sees a source path or original bytes without a pick per file, so it must stay a host action
(G-AES-17); a 5,000-edit clean-up exceeds one draft (G-AES-03).

### 3.15 Animation Composer 3 (Mister Horse): preset and asset library

**Anatomy.** A panel with a grid of animated previews. The library holds motion presets (in, out and both, with
adjustable speed and distance), precomposed effects, transitions, shapes and sounds; a roundup puts the paid
library above 6,000 items. The user selects layers and clicks or drags an item; the tool adds keys, effects and
expressions to each layer, or imports a composition or a sound into the project. An Edit tab adjusts the applied
preset afterwards through its controls. Users can save their own items. Packs are installed by a separate product
manager app; the panel signs in to an account, with activation on up to two devices, and there is a free plan and a
subscription. It reads the selected layers and their in and out points. It writes 5 to 50 keys, 0 to 3 effects and
0 to 10 expressions per layer per item, or imports one project fragment, in one undo step. Offline behaviour was
not confirmed.

**Needs.** A fast grid over thousands of items with moving previews and sound preview · drag onto layers ·
apply a stored fragment of keys, effects and expressions scaled to the layer · import stored compositions and audio
· find and edit an applied preset later · a library far larger than a package · account, store and downloads.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `asset.source` for compositions, sounds and shapes; `command` ×10 to apply and edit motion presets; `ui.panel`; `asset.template` for precomposed items; `asset.preset` for single-effect looks | `kinds.md` §2.6, §2.7, §2.8, §2.13 |
| Extensions | None on `asset.source` | |
| Permissions | `document.read`, `document.edit`; `files` for a library folder | `permissions.md` §2, §6 |
| Document API | Level 2 `motion.put`, `ease`; level 3 `effect.apply`, `prop.setExpression`; `tx.add_asset` for media; plugin-owned data on the layer to remember the applied preset | `document-api.md` §7.1, §10; `persistence.md` §10 |
| UI | Host browser panel for the source (virtual grid, search, drag); own panel with `TileGrid` and `Thumbnail`; conformance asks for 100,000 items paged | `kinds.md` §2.6; `ui.md` §3.4 |
| Saved state and fallback | Applied presets are native keys and effects | |

**Verdict: Buildable with a named loss.** A local library works: bundled or picked-folder content, a paged grid,
native results. Losses, all large: no store, sign-in, downloads or device limit (G-AES-02, G-AES-12); motion presets
must be rebuilt by code for each item, because `asset.preset` targets one entry or one host feature and nothing
applies a stored multi-property fragment (G-AES-07); drag from the plugin's own panel onto a layer has no contract,
only the host browser's typed drop (G-AES-14); the library folder grant lasts "until you close this document" and
lists at most 1,000 entries per enumeration, so a 6,000-item library is re-picked per document (G-AES-15); moving
thumbnails and sound preview are not in the `asset.source` contract (G-AES-15).

### 3.16 Font and text-style managers (Font Manager, Font Styles Library)

**Anatomy.** Two kinds of tool share the name. Font Manager is built around animated typefaces: the user types
text, and the tool assembles it from pre-animated letter compositions with controls for delay, colour and stroke.
Font Styles Library saves the character attributes of a text layer (font, size, tracking, fill, stroke) as named
styles and applies them to selected text layers. Related scripts collect the fonts a project uses. The host gained
script-level font listing in 2024. They read text layers' runs and attributes and the installed font list. They
write text attributes on 1 to 100 layers, or 1 composition per letter with offsets (10 to 200 layers), in one undo
step. They need a panel with a style list and text preview.

**Needs.** Read and patch run styles · list available fonts and detect missing ones · preview text in a font ·
place per-letter compositions with timing.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `command` ×6; `ui.panel`; `asset.preset` for text styles; `asset.template` for animated letters; `doc.checker` for missing fonts | `kinds.md` §2.7, §2.8, §2.13, §2.6 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Document API | Level 2 text `runs`, `style(anchor, patch)`, which patches only named fields; level 3 `layer.newText`, `layer.addItem` | `document-api.md` §7.5; `apps/effectcraft.md` §3 |
| UI | Dock panel; `Font` parameter type opens the host font picker; host `Text` widget for previews | `ui.md` §2.2, §3.2 |
| Saved state and fallback | Native text styles; styles in private settings or presets | `permissions.md` §6 |

**Verdict: Buildable with a named loss.** Style save and apply is covered by the text family. Losses: no read lists
installed fonts outside the host picker, and font activation is "a host request" with no contract (G-AES-22); fonts
cannot ship in packages (open item in `kinds.md`); animated typefaces as 200 template instances lean on the
fragment-apply gap (G-AES-07).

### 3.17 Overlord 2 (Battle Axe): live push between a vector app, a design app and the compositor

**Anatomy.** Two panels, one in the vector app and one in the compositor, both open. The user selects artwork in
the vector app and presses a push button; the shapes appear in the active composition as native shape layers, with
groups as layers in a parenting chain, text as text layers and gradients kept. It also pushes the other way, pulls
swatches, and since version 2 exchanges with Figma and passes artwork from the vector app to Figma. No file is
saved or imported by the user. It reads the active composition and selection. It writes 1 to 200 layers with
contents, transforms and parents per push, in one undo step. It does not need the internet to work but does to
activate; one licence covers two machines. How the two panels talk to each other was not confirmed.

**Needs.** A standing two-way link to a running app outside the suite · no dialog per push · build shape and text
layers from structured vector data · read shape layers back out.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` ×6; `io.importer` for the file route | `kinds.md` §2.8, §2.7, §2.6 |
| Permissions | `local-service` for a link to another program, `transfer` between Craft apps, `document.edit` | `permissions.md` §2, §9 |
| Document API | Level 2 vector `path`, `stroke`; text `replace`; motion `layer`, `parent`; `transfer.receive` with a Vector payload between Craft apps | `document-api.md` §7.4, §7.5, §7.1, §11 |
| UI | Dock panel | `ui.md` §6.2 |
| Saved state and fallback | Native layers | |

**Verdict: Blocked.** The product is the link. `local-service` ships after the core and the gate refuses it until
then, including loopback and local IPC, and the vector and design apps it links are outside the suite (G-AES-10). A
Craft-to-Craft version (VectorCraft or FigCraft to EffectCraft) is possible on `transfer`, but each transfer is
confirmed by the user in both apps, which is the opposite of one-click push. The file route is section 3.18.

### 3.18 AEUX (Google, archived): design layers to motion layers through a file

**Anatomy.** A converter in the design app writes a JSON description of the selected frames plus a folder or
archive of images. In the compositor, the user drops that JSON on the AEUX panel or opens it; the panel builds a
composition with shape layers for rectangles, ellipses and paths, text layers, image layers, groups as
precompositions or parented layers, and optional guide layers, with options for composition size multiplier and
parametric shapes. The repository was archived on 21 June 2025. It reads nothing from the document beyond the active
composition. It writes 10 to 1,000 layers with contents, masks, effects for shadows and blurs, and imports images,
in one undo step. It needs a panel, file drop and a few option switches.

**Needs.** Read a picked or dropped file and its sibling images · create many typed layers · import images as
project items · gradients, corner radii, shadows, masks.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `io.importer` (sniff the JSON, stage a draft); `ui.page` for import options; `ui.panel` as a drop target | `kinds.md` §2.6, §2.8 |
| Extensions | `batch@1` | `kinds.md` §3.2 |
| Permissions | `files` (the drop or the pick is the grant); `document.edit` | `permissions.md` §6; `ui.md` §3.8 |
| Compute path | None; image decode by the host service | `compute.md` §9 |
| Document API | Level 2 vector `path`, `stroke`; text; motion `layer`, `parent`; `tx.add_asset` for images; level 3 `layer.newShape`, `layer.addShapeItem`, `mask.new`, `effect.apply`, `layer.precompose` | `document-api.md` §7, §10; `apps/effectcraft.md` §3 |
| UI | Import page slot, which EffectCraft lacks today; panel file drop | `ui.md` §6.2, §3.8 |
| Saved state and fallback | Native layers | |

**Verdict: Buildable with a named loss.** Losses: EffectCraft's import page slot needs a new seam (G-AES-20); the
shape-contents contract (G-AES-06); a 1,000-layer screen at 4 to 8 steps per layer is far over one draft, and an
importer's draft has the same 1,000-step limit (G-AES-03); the design-app half lives outside the suite and is the
vendor's problem.

### 3.19 Bodymovin and LottieFiles: web animation export

**Anatomy.** Bodymovin is an extension panel that lists compositions; the user ticks some, sets a destination and
options and presses Render. It walks each composition and writes a JSON file (plus image files) describing layers,
shapes, masks, transforms, keys with easing, text and a small set of effects. It supports a subset of expressions
and, since version 5.7.0, bakes keys where an expression is unsupported. It needs the host preference that lets
scripts write files. The LottieFiles panel adds preview, optimised JSON, dotLottie and TGS output, an asset library,
and upload to a workspace after sign-in; the free plan caps file size and count. They read the whole composition
tree at every keyed property (1,000 to 50,000 values). They write nothing to the document. EffectCraft already has
a built-in Lottie export.

**Needs.** Read-only walk of compositions, layers, shape contents, masks, text, keys with eases and tangents ·
sample expressions per frame · write several files to a chosen place · preview the result · upload.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `io.exporter` with a document projection; `ui.page` in the export slot; `asset.preset` for settings; `doc.checker` to flag unsupported features before export | `kinds.md` §2.6, §2.13 |
| Extensions | `batch@1` for many compositions with receipts | `kinds.md` §3.2 |
| Permissions | None for the slot's projection; `document.read` beyond it | `kinds.md` §2.6 |
| Compute path | None; job lane | |
| Document API | Level 1 `Query` and `collect_all` (4,096 rows per drain); level 2 `motion.keys`, `evaluate` for baked samples; vector `contours`, `segments`; text `runs` | `document-api.md` §3, §7.1, §7.4, §7.5 |
| UI | Export page in the render queue slot; report of losses from the exporter | `ui.md` §6.2 |
| Saved state and fallback | None; settings as a preset; a missing exporter blocks that output and keeps its settings | `kinds.md` §2.6 |

**Verdict: Buildable with a named loss.** The exporter contract fits this product closely. Losses: upload, sign-in,
workspace and the online library (G-AES-02); the web preview needs an embedded web player, and views have no web
surface, so a preview must be drawn by the plugin on a canvas; reading shape operators and path-valued keys depends
on G-AES-06; a large composition needs more reads than a command's 128 calls, which is fine only because exporters
run in the job lane with 4,096.

### 3.20 AfterCodecs (Autokroma): native encoders in the render queue

**Anatomy.** A native exporter that adds a format to the render queue's output module. The user picks it, chooses
ProRes, H.264, H.265 or HAP, sets quality or bitrate and optional audio, and renders. It writes a movie file with
video and audio muxed into a container. Settings save with output templates. It is licensed per host app and per
machine, with a separate licence type for render-farm nodes, and a trial marks output after 500 frames. It reads
rendered frames and audio from the host. It writes nothing to the document.

**Needs.** Rendered frames and audio samples together · fast encoders (hardware or tuned native code) · a container
writer · settings in queue templates · per-machine licensing, including unattended render nodes.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `io.codec` encoders; `io.exporter` for the container; `asset.preset` for settings | `kinds.md` §2.6, §2.13 |
| Extensions | None; native code through the `native` path | `kinds.md` §2.6 |
| Permissions | `native` for vendor or hardware encoders | `permissions.md` §2 |
| Compute path | Kernel in Wasm for HAP and ProRes-class intra codecs; Native for H.264 and H.265 at useful speed | `compute.md` §9; `native.md` |
| Document API | None | |
| UI | Generated encoder options in the export page | `kinds.md` §2.6 |
| Saved state and fallback | None; a missing encoder blocks the output | `kinds.md` §2.6 |

**Verdict: Buildable with a named loss.** Losses: an exporter's input is "one of" frames or samples, never both,
and no chapter says who writes the container around an `io.codec` stream, so a movie with sound has no stated path
(G-AES-24); hardware encoders mean the `native` permission and the native helper, which is opt-in; per-machine and
render-node licensing has no contract (G-AES-12). H.265 support inside the compositor was not confirmed.

### 3.21 GifGun 2: one-click GIF

**Anatomy.** A panel with two buttons: Make GIF and settings. One click renders the active composition's work area
and writes a GIF next to the project or into a set folder, then opens the folder. Settings cover size, frame rate,
colours, looping, alpha, compression and render presets saved as files; version 2 adds MP4 and WebM output and
batch rendering. It reads the active composition and work area. It adds and removes a render-queue item, so the
document ends unchanged. It needs a tiny panel and no dialog on the main path. Which encoder it runs was not
confirmed.

**Needs.** Start a render of the active composition without the queue dialog · a remembered output folder · GIF
palette quantisation · progress and cancel · reveal the result.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `io.exporter` "gif" on rendered frames; `ui.panel`; `command` "make GIF"; `asset.preset` for settings | `kinds.md` §2.6, §2.7, §2.13 |
| Extensions | `batch@1` | `kinds.md` §3.2 |
| Permissions | None for the exporter; `document.edit` for the queue item | `kinds.md` §2.6 |
| Compute path | Kernel: quantise and encode in the job lane | `compute.md` |
| Document API | Level 3 `renderQueue.add`, which stages an item and starts nothing | `apps/effectcraft.md` §3 |
| UI | Dock panel; host job list for progress | `ui.md` §6.2; `kinds.md` §2.10 |
| Saved state and fallback | None | |

**Verdict: Buildable with a named loss.** The encoder is easy. The loss is the one click: "starting output is a
separate host action", the destination is "the user's pick in the host export dialog", and a queue item is a
"handle to staged settings, no output filename", so every GIF costs the host's export dialog and a destination pick
(G-AES-05). Revealing the file in the system file manager is not offered.

### 3.22 Templater and Templater Bot (Dataclay): data-driven versions

**Anatomy.** An effect plus a panel. The author rigs a template: layers that should change get a Templater
Settings effect whose parameters set how the layer responds (scale to fit, alignment, time behaviour) and are named
after columns in a data source. The data source is a spreadsheet file, a JSON file, a Google sheet or a URL feed.
Preview swaps the data of one row into the composition: text layers get new text, footage layers get new files by
path or URL, colours and numbers feed controls. The Pro edition replicates or renders one output per row in a
batch; Bot runs unattended, polling the data source and rendering new rows, with scripts before and after each job.
It reads layers by name and effect. It writes, per row, 5 to 50 property values and 0 to 10 footage replacements,
then queues a render: 1,000 rows is a 1,000-output batch. It needs a panel, file pickers, a sign-in for the sheet
service, and a host that renders without a window.

**Needs.** A refreshable table from files or the web · per-row edit, render and revert · footage replaced from a
folder · a marker effect with settings on layers · unattended runs with receipts · hooks around each job.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `data.connector` (EffectCraft's "template row source"); `job` for the batch; `command` ×5; `ui.panel`; `hook.timer` for polling a picked folder | `kinds.md` §2.6, §2.10, §2.7, §2.11; `apps/effectcraft.md` §2 |
| Extensions | `batch@1`: item list, per-item receipt, resume, no prompts, headless. It names this product as its reference user | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit`, `files` (data file and a media folder), `background` for the timer | `permissions.md` §2, §6 |
| Document API | Level 2 text `replace`; level 1 `tx.set`; `tx.relink` and `add_asset` with picker handles; level 3 `layer.replaceSource`, `renderQueue.add`; headless batch with one transaction per destination | `document-api.md` §7.5, §10, §12; `apps/effectcraft.md` §3 |
| UI | Dock panel; host step editor with a preview grid for the connector | `kinds.md` §2.6 |
| Saved state and fallback | Query plus snapshot in the document; rows marked offline when the connector is missing | `kinds.md` §2.6 |

**Verdict: Buildable with a named loss.** File-based versioning works and `batch@1` is a good fit. Losses: sheet
and URL sources and footage by URL (G-AES-02); the per-layer settings effect becomes plugin-owned data, which the
user cannot see or keyframe, or a no-op render effect (G-AES-04); each row's render must be started by the host, and
"saving output is a separate host action" leaves the batch unable to render its own versions (G-AES-05); the Bot's
unattended service outside the app is a host feature or nothing (G-AES-13); scripts around each job are dropped.

### 3.23 Motion Graphics Template authoring (built-in workflow)

**Anatomy.** The author opens the template panel, picks a composition and drags properties into it: text, colours,
sliders, checkboxes, positions, font controls, groups, comments, drop-down menus that drive expressions, media
replacement slots and controls bound to spreadsheet columns. Export writes a single template file with the project
and its media to a library or a folder. An editor's app then shows those controls and renders the template. Some
templates need the compositor installed on the editing machine; effects from third-party plugins are a known
problem in templates. It reads the composition and its property tree. It writes 5 to 60 exposed-control records
and one exported package.

**Needs.** Mark properties as exposed with a name, group, range and type · media slots · package a composition with
its dependencies · render it inside another app · declare which plugins the template needs.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | The output is an `asset.template` (motion template with typed slots: text, colour, media, choice). A helper is a `command` ×3 plus `doc.checker` for template problems | `kinds.md` §2.13, §2.7, §2.6 |
| Permissions | `document.read`, `document.edit` | `permissions.md` §2 |
| Document API | No family operation exposes a property as a template control. EffectCraft has essential properties in its own code, but none of the 20 priority app commands covers them | `apps/effectcraft.md` §2, §3 |
| UI | Host panel | |
| Saved state and fallback | A template that uses plugin placements carries pins; the consuming app needs the same packages or shows each fallback | `persistence.md` §4, §7 |

**Verdict: Buildable with a named loss.** Consuming templates is specified. Authoring is host UI only: a plugin can
neither add controls nor export a template (G-AES-16). `asset.template` slots are text, colour, media and choice,
with no number, point, checkbox or group, which is narrower than the source workflow. How FilmCraft renders an
EffectCraft template is not in any chapter I read.

### 3.24 Automation Blocks (Mathias Möhl): visual scripting

**Anatomy.** A panel with a block editor. The user snaps blocks together (loops over layers, conditions, property
reads and writes, text operations, file and spreadsheet reads, dialogs) into a program, runs it, and can save it as
a one-click tool or a launcher button. A community library ships hundreds of ready tools, among them one that makes
text layers from a subtitle file. An "execute code" block runs raw script. It reads and writes whatever the program
says: any layer, property, key, project item or file. A run makes 1 to 10,000 edits, usually one undo step.

**Needs.** A block canvas · an interpreter with access to the whole document model · user programs stored and
shared as files · file reads and writes · dialogs built by the program.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.page` in the `workspace` slot for the editor; `command` "run program"; `asset.snippet` with a language tag for programs; `asset.macro` for plain step lists | `kinds.md` §2.8, §2.7, §2.13 |
| Extensions | `scripts@1` (the entry is an interpreter, consent shows the script). Not offered by EffectCraft | `kinds.md` §3.2 |
| Permissions | `document.read`, `document.edit`, `files` | `permissions.md` §2 |
| Document API | Level 1 dynamic access by `PropPath` and `Node::value`; a fixed, declared set of level 2 and 3 operations | `document-api.md` §2, §8 |
| UI | `NodeGraph` widget or a canvas; host forms through `cx.form` for program dialogs | `ui.md` §3.5, §4, §8 |
| Saved state and fallback | Programs as files or snippets; nothing in the document | |

**Verdict: Buildable with a named loss.** An interpreter over the common model is possible and the dynamic
`PropPath` access helps. Losses: EffectCraft must offer `scripts@1` (G-AES-08); every app command a block can call
must be declared at build time, so blocks cannot reach commands added later; a program is one command with 128 host
calls and a 1,000-step draft (G-AES-03); no execute-code block; file access only through pickers.

### 3.25 BG Renderer MAX and RenderGarden: background rendering

**Anatomy.** BG Renderer adds a panel that starts the host's command-line renderer as separate background
processes on the saved project, so the user keeps working. It reports progress, sends notifications to chat, email
and automation services when a render ends, sets how many processes run, and can convert image sequences to movie
files afterwards. RenderGarden splits one composition into segments rendered by several background workers, locally
or across machines sharing a folder, and joins the result. The host's own multi-frame rendering removed part of the
need. They read the render queue. They save the project, launch processes, and write files.

**Needs.** Launch and watch programs · a renderer that runs without a window on a project file · read and write
queue items with destinations · outbound notifications · a post-render encode.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command`; `hook.event` after export; `job` | `kinds.md` §2.8, §2.7, §2.11, §2.10 |
| Extensions | `batch@1` | `kinds.md` §3.2 |
| Permissions | Would need process launch (never offered) and `network` (after the core) | `kinds.md` §7; `permissions.md` §9 |
| Document API | Queue item read; `renderQueue.add`. No start, no destination, no progress | `apps/effectcraft.md` §3 |
| UI | Dock panel | |
| Saved state and fallback | None | |

**Verdict: Blocked.** Launching programs is "deliberately not a kind", starting output belongs to the host, and
notifications need the network (G-AES-13, G-AES-05, G-AES-02). EffectCraft already has a command line, a watch
folder and offload in its own code, so the right answer is a host feature with a small plugin surface: a queue
panel and an after-export hook.

### 3.26 Subtitle import and export (pt_ImportSubtitles and export scripts)

**Anatomy.** The import script opens an SRT or WebVTT file and makes either one text layer per cue, or one text
layer with keyed source text, optionally with a layer marker per cue; a template text layer supplies the style. The
export scripts walk a text layer's source-text keys, or a set of text layers' spans, and write an SRT file. Import
reads one file and one template layer. It writes 1 to 800 layers or keys and markers, one undo step. Export writes
one file.

**Needs.** Read a picked text file · create styled text layers with spans · text-valued keys · markers with
comments · write a text file.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `io.importer` "srt, vtt"; `io.exporter` "srt, vtt" on a document projection; a `command` as the route until the import slot exists | `kinds.md` §2.6, §2.7 |
| Extensions | `batch@1` | `kinds.md` §3.2 |
| Permissions | `files` for the picked file; `document.edit` | `permissions.md` §6 |
| Document API | Level 3 `layer.newText`, `layer.setText`; level 2 `motion.marker`, text `style`; level 1 `tx.set` for spans | `apps/effectcraft.md` §3; `document-api.md` §7.1, §7.5 |
| UI | Host import and export pages; generated options | `ui.md` §6.2 |
| Saved state and fallback | Native | |

**Verdict: Buildable.** Through a command with a file pick today, and through `io.importer` once EffectCraft has
the import seam (G-AES-20). Two limits: an 800-cue file as one layer per cue at three steps each passes 1,000 steps
(G-AES-03), and the single-layer form needs text-valued keys, which the `Field` list does not confirm.

### 3.27 Frame.io V4 panel (Adobe): review and approval

**Anatomy.** A panel signed in to a review service. The user picks compositions and a project folder in the
service and presses upload; the panel renders through the render queue and uploads the result. Reviewers comment in
a browser on frames, with drawings. With a toggle on, comments appear on the composition's timeline as markers;
clicking a comment in the panel moves the time indicator to its frame, and replies and status sync both ways. Media
can come back through the service's virtual drive. It reads compositions and time. It writes markers (1 to 200 per
review round) and queue items. It needs an account, a constant connection, uploads of large files, and it runs in
the background while the user works.

**Needs.** Sign-in held by the host · upload of rendered files of hundreds of megabytes · background polling for
comments · markers with text and duration · set the current time · draw annotations over the viewer.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` ×5; `ui.overlay` for annotations; `hook.timer` for polling; `hook.event` after export | `kinds.md` §2.8, §2.7, §2.11 |
| Permissions | `network`, `background`, `document.edit` | `permissions.md` §2, §9 |
| Document API | Level 2 `motion.marker`; watch `Topic::Time`; no operation sets the current time | `document-api.md` §4, §7.1 |
| UI | Dock panel with `VirtualList`; viewer overlay | `ui.md` §3.4, §5.3 |
| Saved state and fallback | Native markers | |

**Verdict: Blocked.** "Plugins have no network access until the owner decides otherwise". The broker designed for
later does not fit either: one reviewed action per request, 256 KiB per request, 2 MiB per reply, 10 requests a
minute and "no unattended send" rule out a video upload and background comment sync (G-AES-02). Uploading is also
listed as host-only in `kinds.md` section 7. Smaller gaps under it: no seek (G-AES-18), no marker read or move
(G-AES-11).

### 3.28 AI-assist panels (AE GPT, Klutz GPT, Motionist; Adobe's own assistant)

**Anatomy.** A chat panel. The user types a request; the panel sends it with some project context to a language
model service and receives an expression or a script, which it shows, applies to selected properties, or runs. An
agent mode creates layers, effects and keys directly and iterates on errors. Third-party panels cost a one-time fee
or a monthly fee with daily limits. Adobe's own assistant, in public beta since September 2026, summarises and
reorganises projects and writes expression rigs, on a credit system. These panels read layer names, properties,
expressions and errors. They write anything, 1 to 500 edits per request. They need the network, an account or an
API key, streaming text, and the ability to run generated code.

**Needs.** Outbound requests with streamed replies · a secret held safely · a description of the document as text ·
run operations chosen at run time · read expression errors to retry · undo per request.

**Build sheet.**

| Item | On our design | Provided by |
|---|---|---|
| Entries | `ui.panel`; `command` "apply"; possibly `text.completion` for expression completion in the host editor, if EffectCraft offered it | `kinds.md` §2.8, §2.7, §2.6 |
| Extensions | `inference@1` covers small local models only: a fixed operator subset and at most 128 MiB of weights | `kinds.md` §3.2; `compute.md` §9 |
| Permissions | `network` | `permissions.md` §9 |
| Compute path | None locally | |
| Document API | Reads at level 1; writes limited to a declared operation set. The agent and automation bridge is host-owned and not a kind | `document-api.md` §8; `kinds.md` §7 |
| UI | Dock panel with `CodeEditor` and a message list | `ui.md` §3.3, §3.4 |
| Saved state and fallback | Native results | |

**Verdict: Blocked.** No network (G-AES-02), no local model of that class, and no way for a plugin to run
operations it did not declare at build time (G-AES-21). The design already has the better home: the host's own
automation bridge exposes every command with typed descriptors to an outside agent. An assistant belongs there, as
a host feature or a bridge client, and not as a plugin.

## 4 The rest of the inventory

Every session-side row, by class. Rows torn down above are included so the table is complete. "Loss" means Buildable
with a named loss. Rows EC001 to EC043, EC045 to EC064 and EC067 are render-side effects, and EC026, EC029, EC037
and EC040 are tracker and 3D integrations; all of them belong to the sibling file and are not classified here.

| Class | Row ids | Kinds and extensions | Verdict | Gap ids |
|---|---|---|---|---|
| Effect search popup with frame snapshots | EC044 FX Console | `command`, `ui.page` in `dialog`, `ui.panel`; `doc.catalogue`, `effect.apply`; `taps@1` for snapshots | Loss: no chord that overrides a host chord; snapshot gallery capped by the 64 MiB cache entry | 19 |
| Physics baked to keys | EC065 Newton 4 | `ui.page` in `workspace`, `job`, `command`; `preview@1` | Loss: outlines of shapes and masks, bulk key writes | 03, 06 |
| Character and limb rigs | EC069 Duik, EC070 Rubberhose, EC072 Joysticks 'n Sliders | `command`, `expr.function`, `vector.generator`, `tool.pointer`, `ui.panel`; `interact@1`, `preview@1` | Loss | 01, 03, 04, 06, 09 |
| Easing by expression | EC073 Ease and Wizz | `command`, `expr.function` | Loss: expression contract | 01 |
| Ease and key assistants | EC074 EaseCopy | `command`, `ui.panel` | Buildable | 19 (minor) |
| Tool suites | EC075 Motion, EC076 Motion Tools Pro | `command` ×40 to 100, `ui.panel`, `expr.function`, `asset.preset` | Loss: no script tools, no monthly tool delivery | 02, 07, 08, 12 |
| Launchers | EC077 KBar3 | `ui.panel`, `command`, `asset.macro`, `asset.snippet` | Loss: scripts, shell, host commands by id | 08, 19 |
| Expression editor | EC078 Expressionist | `ui.panel` with `CodeEditor`, `command` | Blocked | 01 |
| Expression library | EC079 iExpressions 3 | `expr.function`, `asset.snippet`, `command`, `ui.panel` | Buildable | 01 for link fields |
| Layout that follows bounds | EC080 Pins & Boxes | `command`, `expr.function`, `ui.panel` | Loss: bounds reads inside expressions, controls | 01, 04, 09 |
| Kinetic type | EC081 TypeMonkey | `command`, `motion.modifier`, `ui.panel`; text family per-word layers | Loss: marker reads for timing, layer count | 03, 11 |
| Shape and mask splitters | EC082 Mask & Layer Splitter | `command` | Loss: shape and mask tree contract | 06, 03 |
| Web animation export | EC083 Bodymovin | `io.exporter`, `ui.page`, `doc.checker`; `batch@1` | Buildable (EffectCraft also has a built-in exporter) | 06 for shape operators |
| Export with upload | EC084 LottieFiles | As EC083 plus `asset.source` | Loss: upload, sign-in, online library | 02 |
| Visual automation | EC085 Automation Toolkit, EC086 Automation Blocks | `ui.page`, `command`, `asset.snippet`, `asset.macro`; `scripts@1` | Loss: fixed operation set, no code blocks | 03, 08 |
| Data-driven versions | EC087 Templater | `data.connector`, `job`, `command`, `ui.panel`; `batch@1` | Loss: web sources, per-row render | 02, 04, 05 |
| Unattended render services | EC088 Templater Bot, EC089 nexrender, EC092 pt_OpenSesame Server, EC097 Deadline, EC098 aerender | Host features: command line, watch folder, offload. Plugin surface is `hook.event` and `job` with `batch@1` | Blocked as plugins | 13, 05, 02 |
| Background render | EC090 BG Renderer MAX | `ui.panel`, `hook.event` | Blocked | 13, 05, 02 |
| Render-queue managers | EC066 RenderQ, EC091 QueueMaster, EC093 RenderSmith | `command`, `ui.panel`, `asset.preset` | Blocked: no module, destination, start or progress | 05 |
| Variations to queue | EC094 LAYERQ | `command`, `ui.panel` | Loss: can stage items, cannot start them | 05 |
| One-click export | EC068 GifGun 2 | `io.exporter`, `command`, `ui.panel` | Loss: host dialog on every export | 05 |
| Preflight | EC095 PreFlight | `doc.checker`, `hook.check`, `asset.preset`, `ui.panel` | Buildable | none |
| Watch bins | EC096 Pro IO | `hook.timer`, `command`, `asset.preset`; `files`, `background` | Loss: folder grant ends with the document | 15 |
| Asset and preset browsers | EC099 Animation Composer, EC100 Motion Bro | `asset.source`, `command`, `ui.panel`, `asset.template`, `asset.preset` | Loss: store, accounts, fragment apply, drag | 02, 07, 12, 14, 15 |
| App bridges | EC071 Overlord | `ui.panel`, `command`, `io.importer` | Blocked | 10 |

Totals for the 36 rows: 4 Buildable (EC074, EC079, EC083, EC095), 21 with a named loss, and 11 Blocked (EC066,
EC071, EC078, EC088, EC089, EC090, EC091, EC092, EC093, EC097 and EC098). The 15 rows proposed in section 2 would
add 3 Buildable (Flow, True Comp Duplicator, subtitles), 10 with a named loss and 2 Blocked (the frame-review panel
and the AI-assist panel).

## 5 Capability matrix

One row per distinct need. "Provided" names the chapter and section, or the gap.

| Need | Products that need it | Provided by, or gap |
|---|---|---|
| Read selected keys with neighbours and interpolation | Flow, EaseCopy, Rift, Motion, Joysticks 'n Sliders | `document-api.md` §7.1 `selected_keys`, `KeyTarget` |
| Set temporal ease per key side without touching the value | Flow, EaseCopy, Motion | `document-api.md` §7.1 `ease`, worked example B |
| Write many keys at once | Duik bake, RubberHose bake, Newton, Animation Composer | `document-api.md` §7.1 `put` with `KeyMode`; step cost unstated: G-AES-03 |
| Shift keys in time keeping identity and selection | Rift, Motion, TypeMonkey | G-AES-11 |
| Sample a property over time, expressions included | Duik bake, Bodymovin | `document-api.md` §7.1 `evaluate`, §2 `Node::at` |
| Write an expression on a property | Duik, RubberHose, Joysticks 'n Sliders, Limber, Ray Dynamic Color, iExpressions, Ease and Wizz, Pins & Boxes, Motion, Animation Composer | Level 3 only: `apps/effectcraft.md` §3 `prop.setExpression`; type undefined: G-AES-01 |
| Read expression text, enabled state and error | Expressionist, Duik, Ray Dynamic Color, True Comp Duplicator, AI-assist, Bodymovin | G-AES-01 |
| Package functions callable from expressions | Duik, Joysticks 'n Sliders, Flow, iExpressions, Ease and Wizz | `kinds.md` §2.4 `expr.function` |
| Functions that take or return paths, matrices, or read layers | RubberHose, Limber, Joysticks 'n Sliders, Pins & Boxes | G-AES-09 |
| A live path computed from parameters | RubberHose, Limber | `kinds.md` §2.3 `vector.generator` in EffectCraft shape contents |
| Named group of animatable controls on any layer, no render cost | Duik, Joysticks 'n Sliders, Limber bones, Templater, Ray Dynamic Color, Pins & Boxes | Single controls through level 3 `effect.apply`; a custom group: G-AES-04 |
| Create layers, set parents with compensation | Duik, RubberHose, Overlord, AEUX, TypeMonkey | `document-api.md` §7.1 `layer`, `parent`; `apps/effectcraft.md` §3 |
| Shape contents: groups, fills, gradients, strokes, operators | Explode Shape Layers, Overlord, AEUX, Bodymovin, RubberHose, Limber | Paths and strokes: `document-api.md` §7.4. Tree and operators: G-AES-06 |
| Path-valued and text-valued keys | Joysticks 'n Sliders, RubberHose bake, Bodymovin, subtitles | G-AES-06 |
| Masks: create and edit vertices | AEUX, Mask & Layer Splitter | Level 3 `mask.new`, `mask.setVertex` (`apps/effectcraft.md` §3) |
| Text runs: read and patch style | Font styles, AEUX, Templater, subtitles, TypeMonkey | `document-api.md` §7.5 `runs`, `style`, `replace` |
| Markers: create | Frame.io panel, subtitles | `document-api.md` §7.1 `marker` |
| Markers: read, move, remove | Rift, TypeMonkey, Frame.io panel | G-AES-11 |
| Layer spans: read and set | Rift, subtitles, Animation Composer | Level 1 `tx.set` on the layer node (`apps/effectcraft.md` §3); no family operation: G-AES-11 |
| Deep duplicate of a composition tree | True Comp Duplicator, Templater replicate | `apps/effectcraft.md` §3 rule; `document-api.md` §5 `duplicate` (`CopyMode` unlisted) |
| Project items: list, move, rename, delete, folders | Cleaners, True Comp Duplicator, Animation Composer | `document-api.md` §5, §10 `assets` |
| Reverse references, use counts, content digest | Cleaners, Ray Dynamic Color | G-AES-17 |
| Collect source files into a folder | Collectors | Host action only: G-AES-17 |
| Relink or replace footage from picked files | Templater, cleaners | `document-api.md` §10 `relink`, `add_asset`; `permissions.md` §6 |
| Import a picked or dropped file into layers | AEUX, subtitles, Overlord file route | `kinds.md` §2.6 `io.importer`; `ui.md` §3.8; EffectCraft seam: G-AES-20 |
| Export from a read-only document projection | Bodymovin, subtitle export | `kinds.md` §2.6 `io.exporter` |
| Export rendered frames | GifGun, AfterCodecs | `kinds.md` §2.6 `io.exporter`, `io.codec` |
| Export frames and audio together into one container | AfterCodecs, GifGun MP4 | G-AES-24 |
| Add a queue item | GifGun, Templater, LAYERQ | Level 3 `renderQueue.add` (staged only) |
| Set output module and destination, start, watch progress | GifGun, RenderQ, QueueMaster, RenderSmith, Templater, Frame.io panel, BG Renderer | G-AES-05 |
| Render outside the window or launch a program | BG Renderer, RenderGarden, Templater Bot, nexrender, Deadline, KBar shell buttons | G-AES-13 |
| One undo step per run | All editing tools | `document-api.md` §5; `kinds.md` §2.7 |
| More than 1,000 steps or 128 host calls in one run | Duik, AEUX, Explode Shape Layers, cleaners, subtitles, Automation Blocks, Templater | G-AES-03 |
| Typed questions during a command, recorded for replay | True Comp Duplicator, iExpressions links, Duik | `kinds.md` §2.7 (choice, node; text and number by D45) |
| Point pick in the viewer during a command | Duik bones, RubberPins | `tool.pointer` instead (`ui.md` §5.4); `prompts@1` not in EffectCraft: G-AES-23 |
| Docked panel with standard widgets | All panels | `ui.md` §3, §6.2 |
| Curve editor and key graph widgets | Flow, Motion | `ui.md` §3.5 `CurveEditor`, `KeyframeGraph` |
| Code editor with highlighting, diagnostics, completion | Expressionist, AI-assist | `ui.md` §3.3 `CodeEditor` |
| Paged grid over thousands of items with thumbnails | Animation Composer, Motion Bro, AEJuice, KBar | `ui.md` §3.4 `TileGrid`; `kinds.md` §2.6 `asset.source` |
| Moving thumbnails and sound preview in a browser | Animation Composer, Motion Bro, AEJuice | G-AES-15 |
| Drag from a plugin panel onto a layer, the timeline or the viewer | Animation Composer, Motion Bro, AEJuice, font styles | Typed drops from the host browser only: G-AES-14 |
| Apply a stored fragment of keys, effects and expressions | Animation Composer, Motion keyframe library, Font Manager, AEJuice | G-AES-07 |
| Modifier state on a button click | EaseCopy, Explode Shape Layers, KBar, Motion | Canvas pointer events only (`ui.md` §4.7): G-AES-19 |
| User-assigned shortcut per user-made button | KBar, Motion Tools | G-AES-19 |
| Run a host or foreign command chosen at run time | KBar, FX Console, Automation Blocks, AI-assist | Menu references only (`ui.md` §3.7): G-AES-08, G-AES-21 |
| Run user scripts | KBar, Automation Blocks, Motion Tools, AI-assist | `scripts@1` exists, not offered by EffectCraft: G-AES-08 |
| Refreshable table from a file | Templater | `kinds.md` §2.6 `data.connector` |
| Batch with receipts, resume, headless | Templater, Bodymovin, subtitles | `kinds.md` §3.2 `batch@1`; `document-api.md` §12 |
| Periodic work with no view open | Templater folder polling, Pro IO, Frame.io sync | `kinds.md` §2.11 `hook.timer`; `permissions.md` §2 `background` |
| Plugin data stored on nodes, following copy and paste | Joysticks 'n Sliders poses, Animation Composer, Templater | `persistence.md` §10 |
| Preset and library files in and out | Flow, KBar, GifGun, Motion | `permissions.md` §6 pickers; private settings |
| A library folder that stays granted across documents | Animation Composer, AEJuice, Pro IO, Templater | G-AES-15 |
| Expose properties as template controls and export a template | Template authoring, RubberHose Cycle, Templater | G-AES-16 |
| List fonts, activate fonts, ship fonts | Font managers, AEUX, Overlord | Host picker only (`ui.md` §2.2): G-AES-22 |
| Set the current time, start a preview | Frame.io panel, subtitle editors, AI-assist | G-AES-18 |
| Network requests, sign-in, uploads, downloads | Frame.io, AI-assist, LottieFiles, Animation Composer, AEJuice, Motion Studio, Templater, BG Renderer | G-AES-02 |
| Link to a running app outside the suite | Overlord, AEUX live mode | G-AES-10 |
| Exchange with another Craft app | A Craft-to-Craft Overlord | `document-api.md` §11 `transfer` (confirmed per transfer in both apps) |
| Licence key, activation, device limit, render-node licence | Nearly every paid product | Named, no contract (`kinds.md` §7): G-AES-12 |
| Large local model inference | AI-assist | `compute.md` §9 serves small models only: G-AES-21 |

## 6 Ranked gaps

Ranked by how many torn-down products each one blocks or cuts, then by how central the cut is. "Owner" marks a
product call that the owner must make, as opposed to a contract someone can write.

| Id | Gap and what breaks | Products | Proposed smallest change | Owning chapter | Size | Owner |
|---|---|---|---|---|---|---|
| G-AES-01 | **The expression contract is missing.** `motion.expression(target, ExpressionPlan)` has an undefined argument. Nothing reads an expression's text, enabled flag or error. No watch topic reports an expression failing. The language is not named. It is unstated whether a reference inside an expression is an id or a name, which decides whether renames and duplicates break rigs | Duik, RubberHose, Joysticks 'n Sliders, Limber, Ray Dynamic Color, Expressionist (blocked), iExpressions, Flow, Motion, Animation Composer, True Comp Duplicator, AI-assist, EC073, EC080 | Define `ExpressionPlan` as host-language text plus a list of typed references the host binds to ids. Add `motion.expression_of(property)` returning text, references, enabled and last error, and `set_expression_enabled`. Add a watch topic for expression errors. State the language once in the EffectCraft plan | `document-api.md` §7.1 and §4; `apps/effectcraft.md` §3 | Medium | No |
| G-AES-02 | **No network, sign-in, upload or download**, by owner rule; the gate returns `Unavailable` even for loopback. The broker designed for later (one reviewed action per request, 256 KiB out, 2 MiB back, 10 a minute, no unattended send) cannot carry a video upload, a streamed model reply, a pack download or background sync | Frame.io panel and AI-assist (blocked); LottieFiles, Animation Composer, Motion Studio, Templater, BG Renderer, AEJuice | Owner decision. If yes: add two broker shapes beyond the request: a host-run transfer of a staged file to a fixed connector (upload and download with progress, user-started), and a host-held session for a fixed connector with a standing grant. Until then, say in the spine that review, assistant and store panels are host features or absent | `permissions.md` §9 | Large | Yes |
| G-AES-03 | **Draft and call ceilings are below real runs.** A draft holds 1,000 steps and 8 MiB; a command gets 128 host calls and 5 s. It is unstated whether one `put` of 6,000 keys is one step, and whether draft edits are host calls. A full auto-rig, a design import of 1,000 layers, an explode of 300 groups, an 800-cue subtitle file and a 5,000-item clean-up all exceed one draft | Duik, Joysticks 'n Sliders, AEUX, Explode Shape Layers, cleaners, subtitles, Automation Blocks, Templater, Newton | State that staged edits cost no host call and that a bulk operation is one step charged by bytes. Let a command hand off to a job whose final transaction may be up to 20,000 steps and 64 MiB, still one undo step. Keep 1,000 as the default for interactive commands | `document-api.md` §5, §14; `permissions.md` §13 | Small | Yes (caps) |
| G-AES-04 | **No non-rendering control group.** Rigs and data tools need a named set of animatable, typed controls on any layer, visible in the effect stack, readable from expressions, with no render cost. Today: single built-in control effects through `effect.apply`, a no-op `raster.effect` (render cost and a collapse barrier), or plugin-owned data (invisible, not animatable) | Duik, Joysticks 'n Sliders, Limber, Templater, Ray Dynamic Color, Pins & Boxes | A host feature, not a kind: `motion.controls(layer, ControlGroup)` creates a native control group from a declared schema (number, angle, point, colour, checkbox, choice, layer reference). It is native data, so it survives without the plugin | `document-api.md` §7.1; `apps/effectcraft.md` §3; `ui.md` §2 | Medium | No |
| G-AES-05 | **Render-queue control stops at "add a staged item".** No operation sets an item's exporter, preset or destination, starts output, or reports progress and completion. The destination is always a fresh pick in the host dialog. `batch@1` names Templater as its reference user, yet a batch cannot render its own rows | GifGun, Templater, Frame.io panel, BG Renderer, EC066, EC091, EC093, EC094 | Add to the queue item: exporter id, preset and a destination handle from a folder grant. Add a host request "start these items", allowed only from a user-activated command or a `batch@1` run with grants given ahead. Add `Event::OutputFinished` with per-file receipts to the closed event list | `apps/effectcraft.md` §3; `document-api.md` §8, §12; `kinds.md` §2.11 | Medium | Yes (unattended output) |
| G-AES-06 | **Shape contents and path values have no contract in EffectCraft.** The vector family has paths and strokes; EffectCraft "can expose shape paths". Unstated: node types for group, fill, gradient, stroke, trim, repeat and merge; whether `vector.generator` and `vector.effect` placements sit in that tree; whether `move_to` across layers compensates transforms; whether a path or a text string is a `Field` that can be keyed and sampled | Explode Shape Layers, RubberHose, Limber, Joysticks 'n Sliders, AEUX, Overlord, Bodymovin, EC082, Newton | Write the EffectCraft shape-contents schema in the app plan and offer it through the vector family; add `Path` and `Text` to the keyable `Field` list; state the compensation rule for `move_to` | `apps/effectcraft.md` §3; `document-api.md` §2, §7.4 | Medium | No |
| G-AES-07 | **No way to apply a stored fragment.** `asset.preset` targets one entry or one host feature. The source ecosystem's presets carry keys, several effects, expressions and animators across one layer's properties, scaled to the layer's span. The Craft fragment format exists for copy and paste but nothing applies one from a package | Animation Composer, Motion, Font Manager, AEJuice, Motion Bro | Let `asset.template` hold a layer-property fragment, and add `tx.apply_fragment(asset, targets, Fit)` with a loss report. The host maps references and time | `persistence.md` §9, §11; `document-api.md` §5; `kinds.md` §2.13 | Medium | No |
| G-AES-08 | **A launcher cannot launch.** Commands are called through generated typed bindings fixed at build time; plugin-to-plugin calls need explicit exposure; script evaluation is `Core`; `scripts@1` is not offered by EffectCraft, although `asset.snippet` admits "user scripts with a language tag" in all 22 apps | KBar, Motion Tools, Automation Blocks, Automation Toolkit, FX Console | A host widget: `CommandButton(catalogue item)` that the host draws and runs under the user's authority on click, with the plugin never calling it. Add EffectCraft to the `scripts@1` hosts or say plainly that it has no user scripts | `ui.md` §3.3, §3.7; `kinds.md` §3.2 | Small | Yes (scripts in EffectCraft) |
| G-AES-09 | **`expr.function` values are too narrow.** Arguments and results are numbers, 2 and 3 vectors, colours, booleans, strings and number arrays. No path, no matrix, no time-sampled input. Solvers must receive every layer position as an explicit argument from the expression text | RubberHose, Limber, Joysticks 'n Sliders, Duik, Pins & Boxes | Add `Path` (bounded contours) and `Matrix` value types. Keep functions pure; the expression language does the reads | `kinds.md` §2.4 | Small | No |
| G-AES-10 | **No link to an app outside the suite, and no standing link inside it.** `local-service` ships after the core. `transfer` asks the user in both apps for every payload | Overlord (blocked), AEUX live mode | Inside the suite: a user-approved pairing between two named entries for one session, after which transfers of the declared payload types need no sheet. Outside: owner decision on `local-service` | `permissions.md` §9; `document-api.md` §11 | Medium | Yes |
| G-AES-11 | **The motion family is seven edits wide.** Missing: shift keys keeping identity (the `kinds.md` command example uses it), read, move and remove markers, set a layer span, layer switches, selection order, key selection writes, and the variants of `CopyMode` | Rift, TypeMonkey, Frame.io panel, subtitles, Motion, EaseCopy | Add `shift(keys, delta)`, `markers(owner)`, `move_marker`, `remove_marker`, `span(layer, Span)`; list `CopyMode`; state selection order | `document-api.md` §7.1, §5, §3 | Small | No |
| G-AES-12 | **Licensing has one sentence.** "A `command` may start the host flow and read its result state." No chapter defines the flow, the state, offline use, device limits, trials or render-node licences | Every paid product; hardest for AfterCodecs, Animation Composer, Motion Studio | Write the host licence service: the package declares a verifier key; the host stores a signed licence file the user imports, checks it offline, and exposes `Licensed`, `Trial(remaining)` or `None` to the package. Online activation waits on G-AES-02 | `permissions.md` (new section); `tooling.md` | Medium | Yes |
| G-AES-13 | **No background render and no program launch.** Launching programs is deliberately not a kind. Rendering while the user works, or on other machines, is not specified as a host feature either | BG Renderer and RenderGarden (blocked), Templater Bot, EC089, EC092, EC097, EC098 | A host feature: a background render worker driven from the queue, reusing EffectCraft's command line and offload. Plugins see it through G-AES-05 events only | `apps/effectcraft.md` §7 | Large | Yes |
| G-AES-14 | **No drag from a plugin panel onto host targets.** `Payload::own` stays inside the package; `Payload::asset` exists but what the timeline or viewer does with it is unstated; only the host's `asset.source` browser has a drop contract | Animation Composer, Motion Bro, AEJuice, font styles | Add `Payload::command(command, args)`: the host highlights nodes the command's `when` predicate accepts, and a drop runs the command with the drop target as the clicked target | `ui.md` §3.8; `document-api.md` §9 | Small | No |
| G-AES-15 | **Libraries larger than a package.** A folder grant lasts until the document closes and lists 1,000 entries per enumeration. `asset.source` has still thumbnails only | Animation Composer, AEJuice, Motion Bro, Pro IO, Templater | A named library folder grant per package that persists until revoked, shown in the Plugins window. Add an optional `preview(item)` returning a short clip or audio the host plays | `permissions.md` §6; `kinds.md` §2.6; `ui.md` §9 | Small | Yes (standing grant) |
| G-AES-16 | **Template authoring is closed.** No operation exposes a property as a template control or exports a template. `asset.template` slots are text, colour, media and choice only | Template authoring, Templater, RubberHose Cycle | Admit EffectCraft's essential-property commands as `Normal` app commands; add number, point, checkbox and group slot types | `apps/effectcraft.md` §3; `kinds.md` §2.13 | Small | No |
| G-AES-17 | **Project hygiene reads are missing.** No reverse references or use count, no content digest in `AssetInfo`, and collect-files cannot be a plugin | Cleaners, Ray Dynamic Color | Add `uses` and `digest` to the approved `AssetInfo` fields and `Node::referrers(edge)`. Keep collect-files a host action and offer it as an app command that takes a folder grant | `document-api.md` §2, §10 | Small | No |
| G-AES-18 | **No view control.** Nothing sets the current time or starts a preview; `Topic::Time` is watch-only | Frame.io panel, subtitle tools | A host request `view.seek(time)` valid inside a user-activated turn; not a document edit, no undo | `document-api.md` §9; `ui.md` §5 | Small | No |
| G-AES-19 | **Modifier state and user shortcuts.** Standard widget activation carries no modifiers, so modifier-click tools need canvas-drawn buttons and lose host accessibility. Shortcuts bind to manifest commands, so a user-made button cannot have one | EaseCopy, Explode Shape Layers, KBar, Motion, FX Console | Add modifiers to the activation value of `Button` and `TileGrid` items. Let the keymap bind a command plus saved arguments | `ui.md` §3.3, §11; `kinds.md` §2.13 | Small | No |
| G-AES-20 | **EffectCraft has no import page slot.** `io.importer` and its `ui.page` need a new seam | AEUX, subtitles, Overlord file route | Build the shared import seam (`ui.md` §13.1) and wire EffectCraft | `ui.md` §6.2, §13; `apps/effectcraft.md` §7 | Small | No |
| G-AES-21 | **Assistants cannot be plugins.** No operation dispatch at run time, no model of that class locally | AI-assist panels | Say so in the spine and point to the host automation bridge; consider `text.completion` in EffectCraft's expression editor for local completion | `00-spine.md`; `kinds.md` §7 | Small | Yes |
| G-AES-22 | **Fonts.** No list of installed fonts outside the host picker, no activation contract, no fonts in packages | Font managers, AEUX, Overlord | A `fonts()` read returning family and style names of fonts the document may use; write the activation request | `document-api.md` §7.5; `kinds.md` §7 | Small | Yes (fonts in packages) |
| G-AES-23 | **Point picks in commands are not offered in EffectCraft.** `prompts@1` lists three CAD-class hosts | Duik, RubberPins, Limber | None needed if `tool.pointer` is the stated route; say so in the app plan | `apps/effectcraft.md` §2 | Small | No |
| G-AES-24 | **A movie exporter has no stated shape.** An exporter's input is one of frames or samples, and no chapter says who writes the container around `io.codec` streams | AfterCodecs, GifGun MP4 output | Let the render-queue export slot supply frames and samples together, and state that the host muxes `io.codec` output into its containers while an `io.exporter` owns its whole file | `kinds.md` §2.6; `persistence.md` §6 | Small | No |

### Contradictions and errors found in the design

1. **`shift_keys` does not exist.** `kinds.md` section 2.7 builds its `command` example on `motion::ShiftKeys` and
   `tx.motion()?.shift_keys(..)`. `document-api.md` section 7.1 lists seven edit operations and this is not one.
2. **Duik is called covered.** `kinds.md` section 4 row 9 and traceability row K21 in section 5 present the rigging
   toolkit as covered by `command`, `expr.function`, `motion.modifier` and `tool.pointer`. `document-api.md` section
   7.1 leaves `ExpressionPlan` undefined, and `apps/effectcraft.md` section 8 routes the same product through app
   commands, which is level 3 and not portable to the other hosts K21 names.
3. **`motion.modifier` in the Duik row.** The kind acts on units of text and shape copies (`kinds.md` section 2.4).
   Follow-through on ordinary layers, which is what the rig row uses it for, is outside its contract.
4. **Core question types.** `kinds.md` section 2.7 says two question types are core (choice, node). Decision D45
   says four (choice, node, text, number) and adds angle to `prompts@1`. `decisions.md` lists this as a pending fix.
5. **`anim@1`.** Decision D43 makes it a registry extension and `ui.md` section 2.6 relies on it. `kinds.md` section
   3.2 says its table is the single complete list, that it has 40 extensions, and that "an extension missing from it
   cannot be offered"; `anim@1` is not in it. Also listed as pending.
6. **Point questions and tools.** `ui.md` section 5.4 says a command that asks for a point "can drive a tool
   through `prompts@1`". `kinds.md` section 2.9 says a command's point question "uses the host's own pick, not a
   plugin tool".
7. **`batch@1` and its reference user.** `kinds.md` section 3.2 names Templater as the reference user of `batch@1`.
   `document-api.md` section 12 ends "Saving output is a separate host action" and `apps/effectcraft.md` section 3
   says "Starting output is a separate host action", so the reference user cannot render its batch.
8. **The brief's own pointer.** `needs/README.md` sends researchers to "requirements.md Part 5 (the 40 hardest
   plugins)". The 40 hardest are Part 4 of `research/requirements.md`; Part 5 is "Capabilities beyond the reference
   apps".

## 7 Author experience

What porting costs the vendors of the five most complex products. All five are written today in a scripting
language with full access to the host's object model, and three also ship a web-technology panel.

**Duik Ángela.** The whole tool is rewritten: several hundred functions become 30 to 60 Rust commands, each with a
declared operation set. The expressions it writes are its real product, tens of thousands of characters of
expression code tuned over ten years; under our design the solvers move into `expr.function` and the rest is
re-authored in whatever language EffectCraft's evaluator speaks, which no chapter names. The author gains typed keys,
one undo step for free, and functions that run at native speed where the original interprets text every frame. The
author loses the property that a rig works on a machine without the tool, and loses the scripting API that other
tools build on, unless each function is exposed as a plugin-to-plugin command by hand. It is free software kept by
a small cooperative; a rewrite of this size with no revenue is unlikely without help. Expect a subset, not a port.

**Animation Composer 3.** The panel is the easy part: `TileGrid`, `Thumbnail` and paging are what it needs. The
library is the hard part. Each of several thousand items is an authored fragment in the source project format. With
no fragment apply (G-AES-07), every preset becomes code or a data format the vendor invents and interprets through
typed operations. The business is a free panel that sells packs through an account; with no network there is no
store, no sign-in, no pack download, no device limit. Packs would ship as files the user fetches in a browser and
picks from disk, per document. That is a different and worse product, and the vendor has no reason to build it.

**Templater.** The data and batch model maps well, and the vendor would get receipts, resume and headless runs
without writing them. The costs: the settings effect that authors put on layers has no equivalent (G-AES-04), so
every existing template must be re-rigged with plugin-owned data the author cannot see in the timeline; web data
sources and footage by URL go; the Bot, which is the product enterprises pay for, cannot exist outside the host.
The vendor's event scripts, which customers use to post results to their own systems, have no replacement. A port
would cover the desktop edition only.

**Motion 4 and Motion Studio.** Forty to a hundred small tools port one by one with moderate effort each; most are
selection reads and key writes, and the family gives them typed, safe versions. The panel's custom look is
reachable on a canvas. What changes is the release model: tools are compiled entries, so adding a tool means a new
signed package, and the Studio edition's monthly tools, account and subscription have no path. Tools that work by
writing expressions wait on G-AES-01. The vendor must also keep two code bases, because nothing ports from the
source platform's scripting language to Rust mechanically.

**Overlord 2.** The compositor half is modest work: build shape and text layers from structured data, which the
vector and text families cover once shape contents are specified (G-AES-06). The other half does not exist: the
product is a live link to a vector app and a design app that are not in the suite, over a local connection the gate
refuses. The vendor could ship a file importer, which is what the archived AEUX already was, or a Craft-to-Craft
bridge that asks the user to confirm every push in both apps. Neither is Overlord. This port does not happen until
`local-service` ships and pairing is cheap.

Three costs apply to all five. First, the language: every vendor in this class writes script, and Rust plus a
declared operation set is a large step up; the script tier (decision O4) is after the core. Second, review of
limits: 128 host calls and 1,000 steps are numbers these authors will hit in the first week, because their tools
are loops over layers. Third, licensing: all four commercial vendors rely on a shop's licence framework or their
own accounts, and we offer one sentence.

## 8 What we should build first to prove this ecosystem

Five plugins that between them exercise every hard path in this scope. Each should be written by someone outside
the kit team, against the published contracts only.

1. **An easing panel (Flow class).** Selected keys, per-side ease patches, `CurveEditor`, `preview@1`, presets in
   private settings, library files through pickers. It is the smallest real product and proves that level 2 is
   enough for the keyframe class with no app command. It forces the `Ease` units to be written down.
2. **A limb rig (RubberHose class).** A `vector.generator` in shape contents bound to two controller layers, a
   control group, a bake to path keys and an unbake. It forces G-AES-01, G-AES-04, G-AES-06 and G-AES-09 to be
   closed, which unblocks the whole rigging class, and it shows whether a live generator beats expression-drawn
   paths on speed.
3. **An expression editor with a function library (Expressionist plus iExpressions class).** `CodeEditor`, read and
   write of expressions on many properties, error display, `expr.function` and `asset.snippet`. It is cheap and it
   is the acceptance test for the read half of G-AES-01.
4. **A data-driven versioning tool (Templater class).** `data.connector` over a spreadsheet file, per-row edits,
   footage from a granted folder, `batch@1` with receipts, headless run, and one rendered file per row. It forces
   G-AES-05 and G-AES-03 and tests the batch claims against the product the extension names.
5. **A local preset and asset browser (Animation Composer class, without the store).** `asset.source` with a
   10,000-item folder library, drag onto layers, fragment apply, an edit-after-apply command using plugin-owned
   data. It forces G-AES-07, G-AES-14 and G-AES-15 and gives a measured answer on paging and thumbnails.

Exporters are left out because EffectCraft's own first five (`apps/effectcraft.md` section 9) and the sibling file
cover the render queue. A one-click GIF command would be a useful sixth, as the acceptance test for G-AES-05.

## 9 Sources

All found on 12 December 2026 through web search. I read the search results and their page summaries; I did not
open and read every page in full, so facts from these pages are as reliable as those summaries (see section 10).

Rigging:
- https://duik.org/guide/Angela/guide/rigging.html
- https://duik.org/guide/Angela-pre/guide/bones/autorig/
- https://duik.org/guide/Angela/guide/controllers/
- https://duik.org/guide/Angela-pre/guide/constraints/kinematics.html
- https://duik.org/guide/Angela/advanced/api/duik-features.html
- https://rxlaboratorio.org/rx-tool/duik/
- https://rxlaboratorio.org/rx-tutorial/duik-17-user-guide/
- https://rainboxprod.coop/en/tools/duik/
- https://github.com/RxLaboratory/Duik (repository page only; no source read)
- https://battleaxe.co/rubberhose
- https://battleaxe.co/docs/rubberhose-power
- https://battleaxe.co/docs/rubberhose-styles
- https://help.battleaxe.co/rubberhose3
- https://www.schoolofmotion.com/tutorials/rubberhose-2-review
- https://motionarray.com/learn/after-effects/rubberhose-character-rigging-plug-in-review
- https://aescripts.com/joysticks-n-sliders/
- https://s3.amazonaws.com/appforest_uf/f1627806410631x811112555355082400/Joysticks_n_Sliders_instructions_v1.7.pdf
- https://www.schoolofmotion.com/blog/joysticks-n-sliders-in-after-effects
- https://aescripts.com/learn/joysticks-n-sliders-head-rig-tutorial/
- https://kashu.co/face-rig-with-joysticks-and-sliders-free-template/
- https://aescripts.com/limber/
- https://www.aescripts.com/limberlite
- https://alternativeto.net/software/limber-for-after-effects/about
- https://lesterbanks.com/?p=53441

Keyframes, easing and sequencing:
- https://aescripts.com/flow/
- https://www.toolfarm.com/?p=22477
- https://motionarray.com/learn/after-effects/flow-after-effects-extension-review/
- https://aescripts.com/kease/
- https://www.toolfarm.com/?p=21775
- https://aescripts.com/learn/easecopy-plus-kbar
- https://lesterbanks.com/?p=37577
- https://helpx.adobe.com/after-effects/using/speed.html
- https://aescripts.com/forums/discussion/286/rift
- https://aescripts.com/stratify/
- https://community.adobe.com/t5/after-effects-beta-discussions/feature-focus-quick-offset-stagger-your-layers-just-by-dragging-them/m-p/15377310

Tool suites and launchers:
- https://mtmograph.com/products/motion-4
- https://mtmograph.com/products/motion
- https://motion-studio.mtmograph.com/ae-extension
- https://www.toolfarm.com/?p=88197
- https://www.toolfarm.com/?p=83884
- https://www.toolfarm.com/?p=21405
- https://kraftyfx.github.io/kbar/integration
- https://www.schoolofmotion.com/blog/automate-after-effects-kbar
- https://www.toolfarm.com/?p=83765

Expressions and colour:
- https://aescripts.com/expressionist
- https://supa.supply/expressionist/manual
- https://helpx.adobe.com/after-effects/using/using-expressions-editor.html
- https://aescripts.com/ray-dynamic-color/
- https://www.toolfarm.com/?p=19749
- https://motionographer.com/2014/12/02/ray-dynamic-color/

Shapes, duplication and project tools:
- https://aescripts.com/explode-shape-layers/
- https://www.toolfarm.com/?p=34006
- https://aescripts.com/forums/discussion/964/explode-shape-layers-3/p2
- https://www.toolfarm.com/?p=21245
- https://www.provideocoalition.com/script_of_the_week_true_comp_duplicator/
- https://aescripts.com/forums/discussion/46/true-comp-duplicator
- https://helpx.adobe.com/after-effects/using/footage-items.html
- https://videohive.net/item/project-utility-after-effects-script/13110292
- https://www.provideocoalition.com/organize-project-assets-free-after-effects-script/
- https://photography.tutsplus.com/articles/top-project-management-scripts-for-after-effects--cms-41843

Asset browsers, fonts and text:
- https://aescripts.com/animation-composer/
- https://aescripts.com/animation-composer-pro/
- https://aescripts.com/knowledgebase/index/view/faq/mister-horse-animation-composer-faq
- https://aescripts.com/knowledgebase/index/view/faq/mister-horse-animation-composer-installing-products
- https://help.misterhorse.com/hc/en-us/articles/360003337817-License-key-has-been-transferred-to-a-Mister-Horse-account-error
- https://aejuice.com/download/
- https://www.freevisuals.net/post/aejuice-pack-manager-complete-guide
- https://www.toolfarm.com/?p=26163
- https://aescripts.com/font-manager/
- https://community.adobe.com/t5/after-effects-beta-discussions/scripting-new-and-updated-apis-for-font-management/m-p/14513922
- https://lesterbanks.com/?p=46279
- https://aescripts.com/pt_importsubtitles
- https://github.com/issity/jk_subtitleexport (repository page only; no source read)

Bridges:
- https://www.battleaxe.co/overlord/
- https://battleaxe.co/overlord/docs/figma
- https://lore.battleaxe.co/ai-to-figma/
- https://lore.battleaxe.co/figma-overlord/
- https://toolfarm.com/buy/battle_axe_overlord
- https://www.toolfarm.com/?p=67807
- https://google.github.io/AEUX/
- https://google.github.io/AEUX/install.html
- https://google.github.io/AEUX/options.html
- https://google.github.io/AEUX/changelog.html
- https://github.com/google/AEUX (repository page only; no source read)
- https://medium.com/google-design/aeux-f79e06e01594

Exporters and codecs:
- https://aescripts.com/bodymovin/
- https://npmjs.com/package/bodymovin
- https://docs.lottiefiles.com/en/integrations/after-effects
- https://docs.lottiefiles.com/en/integrations/after-effects/09_lottie-compatibility
- https://docs.lottiefiles.com/en/integrations/after-effects/06_export/exporting-compositions-as-lottie
- https://docs.lottiefiles.com/en/integrations/after-effects/01_quickstart/interface
- https://lottiefiles.com/plugins/after-effects
- https://aescripts.com/lottiefiles/
- https://aescripts.com/aftercodecs/
- https://www.toolfarm.com/?p=21165
- https://www.softpedia.com/progChangelog/AfterCodecs-Changelog-266180.html
- https://www.toolfarm.com/?p=21516
- https://www.toolfarm.com/?p=106957
- https://aescripts.com/forums/discussion/3316/gifgun-2
- https://schoolofmotion.com/blog/gif-in-after-effects

Data, templates, automation and rendering:
- https://support.dataclay.com/templater/content/introduction/welcome/getting_started_with_templater.htm
- https://dataclay.com/Templater
- https://aescripts.com/templater/
- https://aescripts.com/templater-bot/
- https://forums.dataclay.com/post/12
- https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm
- https://helpx.adobe.com/after-effects/using/creating-motion-graphics-templates.html
- https://helpx.adobe.com/after-effects/desktop/motion-graphics/work-with-motion-graphics-templates/replace-media-motion-graphics-templates.html
- https://blog.frame.io/2024/08/12/mogrt-guide-after-effects-2024-motion-graphics-workflow/
- https://community.adobe.com/t5/after-effects-discussions/automation-blocks-quick-tips/td-p/13323418
- https://community.adobe.com/t5/after-effects-discussions/automation-blocks-run-script/m-p/14878546
- https://aescripts.com/bg-renderer/
- https://www.schoolofmotion.com/blog/bg-renderer-max
- https://www.toolfarm.com/?p=19907
- https://helpx.adobe.com/after-effects/using/automated-rendering-network-rendering.html

Review and assistants:
- https://help.frame.io/en/articles/15291379-adobe-after-effects-frame-io-v4-panel-overview
- https://helpx.adobe.com/after-effects/desktop/collaboration-with-others/frame-io/collaborate-using-frame-io.html
- https://community.adobe.com/announcements-532/frame-io-v4-panel-now-in-after-effects-beta-1626103
- https://aescripts.com/ae-gpt/
- https://ae-gpt.com/
- https://aaeplugins.com/plugins/klutz-gpt/
- https://motionist.studio/aiassistantforae/
- https://community.adobe.com/announcements-532/new-in-after-effects-beta-after-effects-ai-assistant-1635658
- https://www.cined.com/adobe-after-effects-ai-assistant-enters-public-beta-whole-project-scope-expression-rigs-and-project-cleanup/
- https://www.cgchannel.com/2026/09/adobe-releases-after-effects-26-5-and-new-ai-assistant-in-beta/
- https://cameratimes.org/after-effects-ai-assistant-expressions-beta/
- https://www.awn.com/news/adobe-brings-ai-agents-after-effects-premiere-adobe-max-2026

Market and platform:
- https://www.maxon.net/en/article/best-after-effects-plugins-2026
- https://www.schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026
- https://www.premiumbeat.com/blog/top-paid-and-free-scripts-for-after-effects
- https://spotlightfx.com/blog/best-after-effects-plugins
- https://www.designity.com/blog/after-effects-plugins
- https://schoolofmotion.com/blog/15-paid-after-effects-tools-we-love
- https://developer.adobe.com/uxp/migration-center/
- https://blog.developer.adobe.com/en/publish/2026/09/investing-in-the-future-of-creative-cloud-extensibility-uxp-comes-to-our-flagship-applications
- https://blog.developer.adobe.com/en/publish/2026/11/uxp-plugin-support-comes-to-after-effects-public-beta-now-open
- https://community.adobe.com/announcements-532/after-effects-is-adding-uxp-plugin-support-public-beta-now-open-1656525

## 10 Unverified

Claims I could not confirm, or that rest on my own estimate.

- **Every edit count** in section 3 is my estimate from documented behaviour; no vendor publishes these numbers.
- **Search summaries, not pages.** Product facts come from search results and page summaries. A detail may be out
  of date or paraphrased wrongly. No public sales ranking was found; "most used" rests on roundup lists.
- **Duik.** The content of its meta-rig and interchange sections, and the exact number of functions ("several
  hundred" is my reading of the feature list).
- **RubberHose 3.** How its licence is activated; whether RubberPins uses puppet pins exactly as described.
- **Joysticks 'n Sliders.** How its expressions read the pose keys, and how path poses are stored.
- **Limber.** Whether the Limber effect is compiled native code or a script-defined control group; the number of
  controls (15 to 30 is an estimate).
- **Flow and EaseCopy.** That conversion between a unit curve and the host's speed and influence values is done in
  the tool; this follows from the host's ease model, not from a vendor statement.
- **Motion 4 and Motion Studio.** Exact tool names and counts; how Studio's monthly tools are delivered.
- **KBar and font tools.** How KBar buttons get shortcuts; whether Font Manager is still maintained; prices.
- **Expressionist.** The supported host versions; the manual's statement was seen in a summary only.
- **True Comp Duplicator.** Whether current versions retarget expressions; user reports say some break.
- **Animation Composer.** Offline behaviour, the 6,000-item figure (from one roundup), and current prices.
- **Overlord and AEUX.** How the panels in two apps talk to each other. I assume a local connection; no public
  page I found says so. Whether a maintained fork replaces the archived AEUX repository.
- **Bodymovin.** The exact list of supported effects and expressions today.
- **AfterCodecs.** H.265 availability inside the compositor as opposed to the editor; the current version number.
- **GifGun.** Which encoder it runs, and whether it launches a separate program.
- **Templater.** The parameter list of its settings effect; current supported host versions.
- **Motion Graphics Templates.** How another Craft app would render an EffectCraft template; this is our design
  question, not a product fact, and no chapter I read answers it.
- **Frame.io panel.** Whether the time indicator sync works in both directions; sources disagree.
- **AI assistants.** Whether Adobe's assistant has left beta; pricing of third-party panels today.
- **BG Renderer and RenderGarden.** How much of their use the host's multi-frame rendering has replaced.
- **Platform dates.** The 2027 to 2029 dates for the plugin platform change are vendor plans and may move. Which
  torn-down products use the older panel platform was not confirmed per product.
- **EffectCraft facts.** That EffectCraft's expression language can build a path from points, that its shape
  contents can host a `vector.generator`, and that its control effects cover every control type. I checked only
  that built-in slider and layer control effects exist in the app's importer map.
- **Rows not searched.** EC066, EC076, EC080, EC082, EC085, EC091, EC093, EC094, EC095, EC096 and EC100 are
  classified from the inventory's own one-line description.
- **Design reading.** I read the spine, decisions, the EffectCraft plan and the parts of `kinds.md`,
  `document-api.md`, `ui.md`, `permissions.md`, `persistence.md` and `compute.md` cited above. I did not read
  `adapter.md`, `engine.md`, `migration.md`, `native.md` or `tooling.md` in full; a gap may be answered there.
