# R09a · First-plugin recount by stage

> **Integrator note (Fable, 15 December 2026).** Task DI0 (Sol 6.2 High, Archbox), written 07:35 UTC. Independent
> recount of the first-plugin task by stage, from documents only. [R03](R03-simplification.md)'s 14 concepts and 11
> actions hold; 11 of the 14 concepts fall in the edit stage. Checked on receipt: no private paths, line lengths,
> links. This is the baseline for task D38 and the author guide (D09). **Delivered, not accepted.** Findings are
> tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · Task DI0 · `572b6c35fb44c802a621b77c11a9080869d88677` · independent count from documents only.

I counted stages by the purpose of the work. Concepts are things the text makes the author understand or
encounter. Actions are operations the walkthrough gives the author. Commands are literal CLI invocations.
A choice counts where changing it would change the rendered output, control behavior, runtime authority,
saved meaning or cost. Supplied values still represent choices. A missing value or instruction is a gap.
Source line numbers below refer to the pinned blobs.

## Stage comparison

Cells give concepts / actions. A zero means none specified for that stage in the counted example.
A dash means the source provides a host trace with no author walkthrough to count.

| Stage | R03 colour | SDK Glow | D03 Fable Glow | D03 Astra transition |
|---|---:|---:|---:|---:|
| Setup | 0 / 2 | 1 / 1 | 1 / 1 | — |
| Edit | 11 / 2 | 10 / 3 | 4 / 2 | — |
| Preview | 1 / 1 | 1 / 0 | 1 / 1 | — |
| Test | 1 / 1 | 0 / 0 | 1 / 1 | — |
| Enablement and consent | 1 / 2 | 0 / 0 | 1 / 0 | — |
| Packaging and install | 0 / 3 | 1 / 2 | 1 / 2 | — |
| **Total** | **14 / 11** | **13 / 6** | **9 / 7** | **—** |

## R03 · ten-parameter colour effect

The counted task is “**(a) Ten-parameter colour effect.**” (line 43). The numbered inventory is in §1.1,
lines 47–60. §5 traces the first-plugin workflow in the editors.

| R03 row | Quoted concept cell | Assigned stage |
|---|---|---|
| 1 | “Package: `Craft.toml` id, name, description, licence, plus a default locale file” | Edit |
| 2 | “Entry id as the saved identity” | Edit |
| 3 | “`Entry` with three associated types, two of them `()`” | Edit |
| 4 | “Kind: `.effect` or `.color_transform`. Two kinds fit a colour effect” | Edit |
| 5 | “`Raster` with `type Inputs = Source`” | Edit |
| 6 | “`#[derive(Params)]`, ten fields, attributes, units” | Edit |
| 7 | “Plan: a graph built now and run later (`PlanCx`, `Graph`, `Image`)” | Edit |
| 8 | “Layout and alpha: `rgba32f` premultiplied by default, PhotoCraft may hold CMYK or Lab” | Edit |
| 9 | “Slot and offer, read through `craft-ext offers`” | Preview |
| 10 | “Extension set, present even when empty” | Edit |
| 11 | “Access set, present even when empty” | Edit |
| 12 | “`Plugin` builder and `export!`” | Edit |
| 13 | “Fixture and golden test” | Test |
| 14 | “Development profile, developer mode, turning the entry on” | Enablement and consent |

The action labels come from lines 62–63, “11 mandatory steps (install tool, new, edit, locale,
test, dev, enable, pack, validate, install from file, enable).”

| Order | Quoted action | Assigned stage |
|---|---|---|
| 1 | “install tool” | Setup |
| 2 | “new” | Setup |
| 3 | “edit” | Edit |
| 4 | “locale” | Edit |
| 5 | “test” | Test |
| 6 | “dev” | Preview |
| 7 | “enable” after “dev” | Enablement and consent |
| 8 | “pack” | Packaging and install |
| 9 | “validate” | Packaging and install |
| 10 | “install from file” | Packaging and install |
| 11 | “enable” after “install from file” | Enablement and consent |

The totals agree. I assign the bundled profile/mode/enable concept to enablement and the slot/offer concept
to preview. R03's action list contains neither a separate offer lookup nor a separately named consent action.
§5's “Write”, “Preview”, “Diagnose”, “Save”, “Disable”, “Upgrade” (lines 452–457) are workflow checks.
Their result is separately reported as “one host, three of six steps and part of a fourth, on paper” (line 480).

First guesses by host. PhotoCraft stops earliest, at edit, with “layout for a colour effect” (line 452).
FilmCraft stops at preview, “No guest runtime is linked and the developer switch is unwired” (line 471).
EffectCraft's first stated stop is save (line 459). Its earlier authoring caution is “does not know which to type”
(line 464), because the SDK graph read and the required read declarations do not line up.

## SDK §1.3 · Glow

Read earlier §1.2 for the Git dependency and prelude, and the §1.1 entries for package, entry, kind, shape,
slot, parameters, plan, context, access and extension as they occur in the example. The setup action and concept
are backed by line 51, `craft-plugin = { git = "<kit repository>", rev = "<kit revision>" }`. Its actual pin,
scaffold and install procedure are missing. First literal guess is which kit revision to put there. With a
configured project, the first code guess is which read signature and input profile a qualified host accepts.

The Rust block is 31 physical lines, 24 nonblank. Here are lines 83–113 in full.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct GlowParams {
    #[param(range = 0.0..=200.0, default = 24.0, unit = Unit::Px)]
    radius: f32,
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
        let src = g.read(inputs.source);
        let soft = g.blur(g.highlights(src, 0.8), cx.px(cx.params().radius));
        g.output(g.add_light(src, soft, 1.0))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow)
}

craft_plugin::export!(plugin);
```

Edit actions are supply that Rust source, “Set `[package]` in `Craft.toml`” (line 116) and “Include the default
locale” (line 117). Two files have author-specified contents, the Rust source and `Craft.toml`. A default locale
file is required, with authorship and line count unspecified. The Cargo dependency is a separate setup input
whose provenance is also unspecified. The total handwritten file and line count cannot be recovered.

Edit concepts from those lines are package/locale, saved entry ID, `Entry` wiring, kind/shape, source binding,
parameters, graph plan/context, access set, extension set and registration/export. Preview supplies one concept
in “a qualified `raster.effect@1` graph slot” (line 80). “The user sees Glow with one slider labelled in pixels”
(line 118) is a result. The preview action, test actions, enablement and install are unspecified. The descriptor
is the packaging concept. The two commands are “`craft-ext build` generates the descriptor and `craft-ext pack`
creates the package” (lines 117–118). §1.2 mentions a test dev-dependency but asks for no test in this walk.

The quoted source and manifest/dependency instructions expose 14 meaningful choice slots. Setup chooses the kit
pin. Edit chooses package ID, entry ID, kind, input binding, radius type, unit, range, default, operation
composition, highlight cutoff, gain, access set and extension set. Line 116 gives the package ID through
`id = "com.example.glow"`. Its name, description and licence are additional manifest content. This choice tally
uses image/control behavior and runtime authority, so display metadata and redistribution terms are outside it.

D04's author checkpoint says “a pure node with named inputs, a temporal basis, stage and edge rule per
read, a declared layout” (lines 165–166). Read that and the Declare row (line 26) to resolve what a plan owes.
They impose an input contract, but supply no Glow spelling or values for it. `g.read(inputs.source)` gives no
basis, stage or edge in the snippet. No other D04 workflow is needed to follow the author example.

## D03 Fable · proposed first hour

Fable claims “Six steps, five concepts (package, entry, parameters, plan, fixture)” (line 28).
Here is the staged recount from lines 31–41, with the final numbered instruction split at its second command.

| Stage | Quoted instructions |
|---|---|
| Setup | “`craft-ext new glow` writes `Craft.toml`, `src/lib.rs`, `tests/glow.rs` and one synthetic fixture.” |
| Edit | “The author edits one struct and one function.” Later “The author adds a parameter field” |
| Test | “`craft-ext test` runs the plan on the fake host against the fixture and a deliberately failing example.” |
| Preview | “`craft-ext dev --app effectcraft` loads the build into a private test profile with synthetic media.” |
| Enablement and consent | “No grant is implied” |
| Packaging and install | “`craft-ext pack` writes `glow.craftplugin`.” |
| Packaging and install | “`craft-ext offers glow.craftplugin` prints, per editor, hosted or not hosted and why.” |

One file is edited by hand, `src/lib.rs`. The quoted edit instructions identify the structures touched and give
no physical line count. The five quoted commands give seven actions with both edits and the separate offer
inspection. No install command is given. The visible keys, scrubbing and undo in lines 37–38 are the second edit's
expected preview result. There is no second launch command.

I count the package at setup, the entry, parameters and plan at edit, and the fixture at test. Four additional
concepts affect the flow. Edit requires a layout, given “an entry that names its layout” (line 21). Preview
requires the named private profile. Enablement has the no-implied-grant boundary. Packaging exposes the
per-editor offer check. The meaningful choices evidenced at this level of detail are the initial parameter
definition, the plan's operation composition, the added field and the preview host. The first literal guess is
how to obtain the command in the first instruction. With the kit present, the first edit guess is which layout
the template declares or where to declare it before following “no colour handling” (line 33).

## D03 Astra · first native trace

The first example is “EffectCraft: a transition between independently animated layers” (line 25). The opening
“resolves an effect, constructs a property group and appends it” (line 27) traces existing host code.
The actual proposal is lines 49–52.

> **Proposal.** Introduce a native pair occurrence before both layer walks and cache lookup. Resolve adjacent Normal
> 2D endpoints independently through masks, effects, placement and opacity on transparent black. Consume the pair
> once at the incoming position. Quantize once there. Reject unsupported backdrop dependencies. A layered export
> needs a declared combined baked layer or explicit refusal.

There are no specified handwritten plugin files, plugin lines or CLI commands for this example. The first author
guess would be where and how to register and bind the transition to those layers. The later “explicit
foreground/background bindings, parent-owned progress” (lines 203–204) identifies author concepts, while
“Illustrative Rust signatures” (line 108) introduces shared API shapes without a transition implementation.

Six meaningful host-design choices are evidenced in the quoted proposal. They are pair eligibility, endpoint
evaluation, placing the paired result, the quantization point, refusal of unsupported backdrops, and layered
delivery or refusal. Preview evidence describes existing “viewer frames” (line 36). The later test checkpoint
requires transformed translucent layers and an untouched upper layer to “survive viewer, queue and reopened
layered results” or an explicit refusal (lines 208–210). Neither passage gives an author action.

## QUALITY · literal Glow sketch

> effect Glow(source, radius = 24 px in 0..200 px)
>     bright = highlights(source, 0.8)
>     return add_light(source, blur(bright, radius), 1.0)

These are the three sketch lines (71–73). The intended workload is “one source file to edit after scaffolding,
one visible parameter, one calculation and one preview action” (lines 66–67). The first guess is which named
input profile gives `source` its meaning. The sketch is an intent specification, with no command or syntax to run.

| Required owner | What has to exist |
|---|---|
| Template | SDK pin, project, package/entry IDs, manifest, locale, registration and inspectable named input profile. |
| Template | Radius control and schema, plus synthetic and failing-case tests against the declared contract. |
| Kit | Lower sketch to a validated graph and build a descriptor/package; supply defined highlights, blur, add-light. |
| Kit | Validate reads, layout, extent and cost. Derive permissions from operations and report failures. |
| Editor | Qualify the graph slot, bind source at declared layout, stage and time, and show the radius and preview. |
| Editor | Honor scale, halo and origin in preview/export. Refuse incompatible documents before running. |
| User | Enable locally where required and approve any requested capability. The pure graph requests no extra grant. |

Ownership follows “template supply stable identity, registration, standard controls, test scaffolding and a
visible named input profile” and “No ambient access in development or installed use” (lines 76–78).
D04's editor resolves inputs after declarations and shows a placement state (lines 167–171).

| Unsaid image fact | Contract that prevents a silent change |
|---|---|
| Colour space | Must be explicit. Set primaries, transfer, working space, threshold metric and allowed conversions. |
| Alpha convention | Must be explicit. Name association, zero-alpha handling and whether glow can extend coverage. |
| Frame-border edge | Must be explicit. Set the border rule and read the true halo across internal tile boundaries. |
| Proxy radius | Must be explicit. Set the full-resolution pixel space and scale mapping. Mark proxy approximations. |
| Bounds growth | Must be explicit. Set support, rounding and origin. Require the radius halo or declared clipping. |
| Bit depth | Must be explicit. Fix working/output precision, rounding, HDR range and quantization points. |
| Time | Default to the declared current source sample and radius at request effect time. Refuse a missing mapping. |
| Source stage | Must be explicit. Identify the upstream input and any mask or selection behavior. |
| Operator math | Must be explicit in the profile. Set threshold curve, blur weights, and add-light math and clipping. |

## Minimum for edit and preview

Four concepts suffice on a configured, eligible host. “`source`” plus the “visible named input profile” supplies
the input contract. “`radius = 24 px in 0..200 px`” supplies the parameter contract. “`bright = highlights`”
and “`return add_light`” supply the image recipe. “one preview action on a configured host” supplies the preview
target. Keeping registration and fixture defaults in the template leaves those concepts outside this narrow loop.
A blocked preview must surface whether the slot is missing, the placement is off, or execution is denied.

## Five likely stalls and diagnostics

1. **Bootstrap** · “`<kit revision>`” (SDK 51). Show the required CLI and kit pin, detected versions and setup action.
2. **Graph read** · “does not know which to type” (R03 464). Show the supported signature, required profile fields
   and a current-frame call that compiles against the pin.
3. **Image mode** · “PhotoCraft may hold CMYK or Lab” (R03 54). Show actual and accepted layouts and alpha, with
   an explicit conversion option or refusal reason.
4. **Preview** · “Not hosted here, off, denied” (D04 25). Name editor, profile, slot and placement state. Show the
   applicable enable or consent action, or identify a qualified slot.
5. **Save or upgrade** · “developer cannot tell whether Save works” (R03 461). State whether storage is disposable,
   which digest is saved, and which upgrade action or missing migration applies.
