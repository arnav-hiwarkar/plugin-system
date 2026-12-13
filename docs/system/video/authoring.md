# From a Rust entry to an artist edit

[Video study](README.md) · [SDK](../sdk.md) · [Examples](../sdk-examples.md) · [Artist checks](#where-the-editor-can-change-the-answer)

Use one teaching package to test the proposed API 4 surface. Keep the first
[coverage proof](../roadmap.md#what-the-video-comparison-must-show) separate.
These are design fixtures. The checks used isolated Rust substitutes. SDK generation and editor execution remain open.

## What the author ships

Start with the [Rust project layout](../tooling.md#2-project-layout), a matching locked
SDK and tool revision, and the prelude. Combine **only** the types and implementations
from examples (a) and (h) with Sweep and Review below. Use one registration and export.

```rust
pub fn plugin() -> Plugin {
    Plugin::new()
        .effect("glow", Glow)
        .transition("sweep", Sweep)
        .effect("stabilise", Stabilise)
        .data::<TrackData>()
        .source_keyed()
        .editor("review")
        .job("track", Track::default)
        .page("review", Review::default)
        .slot(PageSlot::Workspace)
}

craft_plugin::export!(plugin);
```

Use a public builder for [external tests](../tooling.md#example-an-effect).
The examples' private function works inside the crate. An external test importing it fails
with E0603. Expose the settings and fields too if tests construct them. Supply
`entry.<id>.name`, both `param.<id>.name` and `param.<id>.help` for defaulted labels,
and every message including errors. Delete just the radius help to exercise C0311.

| Expected descriptor order | Inputs and dependencies | Test before offering it |
|---|---|---|
| 0 · glow | `raster.effect`, Source, five fields, static layer count | Keep the radius lane through a label change. Without animation the controls remain constant. |
| 1 · sweep | `raster.transition`, FromTo, no parameters, both sides required | Removing the pair slot leaves row 0 usable. Keep dispatch indices unchanged. |
| 2 · stabilise | `raster.effect`, Source, source-keyed track v1, region, Analyse button and strength | Resolve action to 3 and editor to 4 after collecting IDs. Disable the unavailable action or editor individually. |
| 3 · track | `job`, unit arguments, `common.own_frames@1` and `common.own_data@1` | Refuse a different digest, occurrence or input generation. Neither operation admits a neighboring clip. |
| 4 · review | `ui.page`, workspace, `common.own_data@1` | Deny the page and keep generated controls and a valid saved solve. |

Run the proposed `craft-ext test`, `pack --twice` and `validate` flow in
[tooling](../tooling.md#1-the-authors-path-in-one-page). Compare both generated descriptors,
then the packed manifest and each app's actual offer. The host never reruns
`craft_descriptor`. Keep one code declaration per entry. No static duplicates, mirrored
parameter schema or app switch. In a separate negative fixture add a required
[`input::Source::PreEffect`](../sdk.md#517-declared-inputs-layouts-and-extra-outputs)
on two otherwise identical RGBA slots. Refuse only the slot lacking that point.
With an optional declaration, accept absence. The [binder](../engine.md#24-binding-capability-negotiation) needs to report
the missing point independently of layout. Its current refusal list leaves that detail open.

## Three exercises

**Glow on a layer and a clip (SP001).** Apply [example (a)](../sdk-examples.md#a-glow-as-a-graph)
with white tint, one level, threshold 1, radius 1 px and intensity ½. On a unit grid
place an opaque red 10 beside black at alpha ¼. For this fixture specify zero knee for
the two-argument highlights call. The [box and light rules](../compute.md#4-host-kernel-library)
give added red ½ at the neighbor and alpha ½. The coverage fixture gives alpha ⅝.
Turn intensity off, reopen and compare the writer with the unmodified input. Also try
radius zero. Example (a) bypasses there. The [vendor control](https://borisfx.com/documentation/sapphire/ae/glow/)
still brightens the core. Make that choice explicit in the label or help.

Two author traps remain. Specify the shorthand knee in generated documentation.
Use scalar `cx.px` and `g.blur` only for equal scales. On a 101×99 → 50×49 proxy,
10.101 local pixels give radii just above and below five. Tap six contributes on X only.
Require an explicit two-axis lowering or decline that preview. The host already has the
two radii. Keep one blur implementation.

**A two-sided cut (SP232).** The [manual](https://borisfx.com/documentation/sapphire/ae/dissolve/)
distinguishes automatic timing from a keyed mix. [Premiere](https://helpx.adobe.com/ca/premiere/desktop/add-video-effects/apply-video-transitions/change-transition-settings.html)
also lets editors reverse treatment. Use one host clock here and an asymmetric curve so
double reversal is visible. Keep the complete inputs together.

```rust
struct Sweep;

impl Entry for Sweep {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl Raster for Sweep {
    type Inputs = FromTo;

    fn plan(&self, _: &PlanCx<'_, Self>, inputs: &FromTo, g: &Graph<'_>) -> Result<()> {
        let p = inputs.progress;
        let (a, b, t) = match inputs.direction {
            TransitionDirection::Forward => (inputs.from, inputs.to, p),
            TransitionDirection::Reverse => {
                let q = if p == 0.0 { 1.0 } else { (1.0 - p).min(1.0_f32.next_down()) };
                (inputs.to, inputs.from, q)
            }
        };
        g.output(g.mix(g.read(a), g.read(b), t * t))
    }
}
```

Use [frames 22–25](sapphire-cuts.md#four-clocks-and-real-handles). Choose adjacent
ordinary Normal layers in EffectCraft or drop on the FilmCraft cut at 24. Show required
handles before confirmation. At 23, A=3 and B=7 give 3.25 forward and 4.75 reverse.
Swapping alone gives 6.75. Complement alone gives 5.25. Probe p=1 separately.
At frame 26 this transition has ended. Read the SDK's “to alone” endpoint in the context of a
[FilmCraft cut](../apps/filmcraft.md#transition-admission-and-dispatch).
[EffectCraft](../apps/effectcraft.md) resumes ordinary composition. Leave opaque red A
live behind half-alpha blue B over transparency. Expect (½,0,½,1) there versus
(0,0,½,½) on the isolated FilmCraft track. Check both saved projects and output frames.

**Track and review.** Use the [Job from (h)](../sdk-examples.md#h-stabilise-with-a-checkpointed-job-and-source-keyed-data)
on a forward 17-frame shot with a one-to-one source map. Use document media approved
for [persistent analysis](../permissions.md#job-units-pause-and-resume). Repeat with
only a one-time pick. Refuse a known retention conflict at launch or deny the
checkpoint before any unit edit. Releasing the input cannot make the cursor safe.
Set the rectangle with four fields or its generated handle.
Press Analyse on the committed placement. The button names the Job directly.
Use the host Jobs list for progress, Pause and Cancel. A direct action supplies no
`JobHandle` to an unrelated panel. No forwarding command or shared mutable state is needed.

Pause after 16 samples. Resume from an eligible cursor in a fresh instance, read frame
16 again as the left neighbor and compute only the missing pair. Reject a changed region
or boundary tick. A pending or missing frame 17 leaves the previous solve intact.
Commit the complete track once. On frame two, a two-pixel analysis shift at 960 across a 3840 px layer means
eight layer pixels. At half scale and full strength expect −4. The example's scalar
`cx.scale()` needs equal scales too. On the proxy above, drift (101,99) needs
(−50,−49) at full strength. Scale each axis independently or decline. After slip, use the mapped
source tick. Missing data passes through, while a Fresh value lacking that tick fails.
This example leaves open rolling-shutter correction and crop validity for PR044.

Open Edit **after** the solve. A Job commit against an open page would invalidate its base.
Use the [page pattern from (k)](../sdk-examples.md#k-diffusion-filter-with-a-placement-bound-designer)
with this body.

```rust
#[derive(Default)]
struct Review;

impl Entry for Review {
    type Params = ();
    type Access = (common::OwnData,);
    type Ext = ();
}

impl View for Review {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        if !matches!(cx.bound(), Bound::Placement(_)) {
            ui.label(t!("review.unbound"));
            return;
        }
        let Some(target) = cx.instance::<StabiliseParams>() else {
            ui.label(t!("review.unbound"));
            return;
        };
        ui.bound(Bind::param_of(&target, StabiliseParams::STRENGTH));
        ui.preview(&Preview {
            source: PreviewSource::Placement(target.id()),
            overrides: Overrides::none(),
            region: None,
            scale: 1.0,
        });
    }
}
```

Set strength to ½ on frame two. The inspector echoes ½. Expect −4 in the full-scale
page preview, −2 on the half-scale monitor and −8 in a full-scale export until Done.
Compare against the committed correction. A raw source comparison
needs a separate verified bypass. Done commits strength once. Undo that edit and the
solve separately. [Adobe's tracking workflow](https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/track-motion/tracking-stabilizing-motion-cs5.html)
permits stopping to correct drift before applying keys. The example writes a placement
solve. It cannot promise that workflow or silently add native keys.

## Which surface the artist opens

**An accompanying panel for PR017.** The [settings guide](https://knowledge.autocut.com/en/article/what-are-the-autocut-silences-settings-c1d975/)
shows level, margins and cuts. The [track guide](https://knowledge.autocut.com/en/article/how-to-ignore-an-audio-track-in-autocut-silences-11hmt3n/)
keeps background sound intact, while the [expert example](https://knowledge.autocut.com/en/article/how-to-become-an-autocut-silences-expert-190d8e6/)
excludes it from detection but still cuts it. Give each track two columns, **Listen** and
**Edit**. With loud music A3 unchecked under Listen, toggling Edit may change the ripple
review but must cause zero A3 sample reads and identical dialogue detections.

1. Register `.panel("pauses", Pauses::default).starts_jobs(&["measure"]).job("measure", Measure::default)`
   separately from the teaching entries. On Analyze, capture the sequence, interval and checked
   streams. Start `cx.start_job::<Measure>("measure", &args)` with matching parameters.
   Follow the [scoped handoff](pr-editing.md#from-analysis-to-one-undo). The panel needs
   the delegated read scope as well as its edit operations. Observe the admitted handle with
   `Topic::Job` and match the complete measurement set before enabling Preview.
2. Draw a clipped `ui.canvas` with a retained waveform keyed by measurements, visible range
   and scale. Overlay a labeled threshold, patterned padding and numbered removals. Use
   `c.hit` with stable interval keys. Focus or hover reports time, dB and disposition.
   Previous, Next and a time field replace dragging the cursor. Route explicit navigation
   through `cx.seek(time)`. Scrubbing writes no document history.
3. A threshold edit immediately invalidates Apply. Reuse only current, authorized levels.
   Watch `Topic::Pending`, replace the whole candidate via `cx.stage` and
   `tx.timeline()?.extract(sequence, &targets, &spans)`. For the [two-cut example](pr-editing.md#a-reviewable-ripple),
   show the cue end changing from 34 to 36 when restoring cut two. Refuse a crossing
   sync-only bed unless explicitly included. Apply calls `cx.commit_pending()` for the
   displayed revision. Cancel calls `cx.cancel_pending()`. A late click cannot apply a
   different cut list. One Undo recovers both cuts, links and cue.

**Designer mode for PR031.** Edit opens one bound workspace with the node list, connections,
monitor and published controls. Follow the [Builder guide](https://borisfx.com/documentation/sapphire/ae/general-info/)
for selection and intermediate inspection. Do not presume nested widgets. Duplicate glow,
choose **Connect from** by named node and port or drag the same edge. Keep a loose wire
local with `pending_error(Some(text))`. After validation stage the entire typed recipe with
`placement.set_data(&recipe)`, clear the error and require the matching plan before Done.
Keep zoom and selection out of the recipe. Delete a previewed node during rendering and
discard its late image. Cancel must restore keys, graph and output connection together.

- In [EffectCraft](../apps/effectcraft.md#5-ui-integration) use
  `PreviewSource::Child { placement: target.id(), node }` on the active bound page.
- [FilmCraft](../apps/filmcraft.md#5-ui-integration) lists Placement, Entry and Stack.
  For this fixed pair declare a static output enum with Final, FirstGlow and SecondGlow.
  Keep the two role-to-`ChildId` bindings in typed recipe data through reorder and remap.
  Resolve the selected active ID back to its role. Use `overrides.set(RecipeParams::OUTPUT, role)`
  on the Placement preview only. Never cast a child ID to a parameter or use row order.
  Make **Render output** a visible, static choice, default Final, without links or
  expressions. A [hidden field](../sdk.md#4-parameters) still persists. Inspect SecondGlow,
  save, reopen and require Final with the flare at the writer. Then deliberately load a
  [preset](../persistence.md#9-presets) naming SecondGlow. Both Merge and Replace can
  write the choice. Show that output in the host review and inspector, reject a missing
  role and verify Undo restores Final. If intermediate output must never be selectable
  for export, require the direct Child offer. A parameter cannot enforce that restriction.

**Replacement is a separate choice.** Keep both workflows usable beside native Info.
For a [name-only replacement](../ui.md#145-a-replacement-for-the-built-in-info-panel),
use `.replaces(slots::INFO_BODY)` and `common::SelectedNames`. From the tab header,
Panel content → Preview lists lost pixel, timing and key readouts in EffectCraft or
media and sequence details in FilmCraft. Review selection access separately from
Use in this workspace. Keep native content until the first current reply. Test zero,
one and two selections, restore by keyboard through Window while loading, then deliver
the old reply. Keep the original tab, focus and built-in body. Disable the native sampler while replaced.

## Where the editor can change the answer

Checked the [editor snapshots](../../redesign/BASELINES.md) and their [locked UI sources](../research/ui-audit.md#resolved-ui-dependencies).
Paths below start under `crates/`. E is EffectCraft `c365cc90aa69`, Craft UI `842aedc3b7fd`.
F is FilmCraft `05825bc05f5a`, Craft UI `51ae85bca957`. U means `ui-egui/src/`.
These checks target proposed adapters. Source inspection alone cannot certify platform input.

| Risk and pinned evidence | Artist test and expected result |
|---|---|
| E `render/src/eval.rs:294–310,434–444` uses identity for authored effects on an ordinary 2D shape with an effect group. U `panels/viewer.rs:2246`, `panels/viewer/geometry.rs:10–21` and `panels/effect_controls/viewer.rs:277–315` pass the layer transform through. | Translate by (+30,+10). A point (20,15) should align to rendered (20,15) on the shape, (50,25) on a sized solid. Check a real pixel, numeric pick and handle before and after bypass. Two mutually inverse but wrong maps pass a round trip. |
| E U `panels/effect_controls/rows.rs:356–376` and `widgets.rs:85–124,159–160` format then parse on focus transfer. `engine/src/cmd/prop.rs:566–594` can propagate a delta to selected keys. | Tab out of untouched X=12.34 shown as 12.3. Preserve 12.34, selected peer 20.34 and redo. Commit only an actual edit. If Y changed during X input, refuse stale pair writes. |
| F U `panels/monitor.rs:116–142,295–300,812–831` can show an earlier frame while the playhead advances. | At a hard cut with A still visible and B due, mark stale and inhibit image picks. Never replay that click on B. Cancel capture on monitor switch or changed target. |
| F U `panels/transform_handles.rs:281–300,357–406` can issue four independent Sets for a whole-box nudge. | One arrow on the whole box moves all four pins in one draft. Reject field four and observe no change. Focus one corner and Shift+arrow moves only that corner. Undo once restores all affected keys. |
| Both pins, `behavior/src/value.rs` E 394–414 and F 408–428 fold Begin through Commit into Set in one pass, or erase a cancelled gesture. | Capture action identity before folding. Consume Set or the terminal Commit value once, including a different release value. Inside a page it changes only the draft. Escape restores the pre-drag value without undoing a concurrent edit. |

Use the generated rectangle first. For a multi-field guide use `Handles` with
`(Opt<Interact>,)` and `.interact()`, symbolic marks for host drags and
`Handles::drag` with OwnData only for free grips. A passive overlay cannot edit.
The [SDK circle](../sdk.md#518-on-canvas-controls-interact1) assumes the centre in §4.1. Example (a) has no centre.
Avoid adding a saved point to a global glow just to draw a radius.

For a [correction point](https://borisfx.com/documentation/mocha/2026.5.0/) that leaves the
frame, lock it and create a successor. The old point stays selectable with its lock
announced. Key only the successor. At 2× zoom, moving two display pixels on a square
unit grid, entering +1 in the coordinate field and nudging one source pixel must agree.
A linked comparison follows the playhead. The Preview widget has no independent
reference time. Verify a separately authorized still before promising a frozen comparison.

Apply [A1–A18](../ui.md#11-accessibility-keyboard-localisation-right-to-left-scaling-theming).
F6 changes panes. Tab enters or exits a composite. Use arrows to select a point
and Enter to edit it. Arrows there nudge by one, Shift by ten. Provide numeric and click controls
for each drag. Expose name, unit, range, state and actions from the painted tree.
Escape unwinds composition, popup, drag, editor and page one level at a time.
Return focus to the surviving opener or header. At 200% text and in high contrast,
verify the focused row stays visible and a completion or error is announced once.

Check both implementations of `ui-contract/src/runtime/keys/route.rs`. E 839–874
routes increments by part or navigation intent. F 1243–1284 also checks the reported
text target and can route to the scalar row. Send an assistive increment while the
numeric editor owns the caret. Require exactly one step, no focus jump on scroll
and no write if the target was removed or a trusted sheet intervened.
