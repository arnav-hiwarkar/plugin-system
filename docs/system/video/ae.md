# After Effects add-ons in EffectCraft

**41 of the 100 selected workflows fit the proposed contract on paper. Another 54 lose a named capability and five require a refused operation.** The [100-row assessment](ae.tsv) uses the EffectCraft offer at `plugins-home` revision `fe0fa21` on 13 December 2026. Each row describes an independent implementation. The [automation review](ae-automation.md) includes bounded checks against native timing and keyframe code. No complete product test or host qualification ran.

## What counts as a major product

The [ID ledger](ae-evidence.md) separates selection evidence from documented behavior for all
100 rows. **29** have a named studio signal in the three checked sources. **13** have limited
support, including specialist tests for splitting masks, queue naming and preflight. Keep those
tests, but give repeated selections such as Deep Glow, Optical Flares, Flow and KBar more weight
when choosing examples for authors. There is no comparable cross-vendor install ranking.
The [16 additions](ae-evidence.md#additional-cases) cover omissions without changing the
original IDs, denominators or Sapphire count.

Count a named add-on with a distinct workflow once. Keep one Sapphire suite including its builder,
one Continuum and one Universe. Count individually assessed Red Giant tools without adding their
enclosing bundles. A [host listing](https://helpx.adobe.com/after-effects/desktop/work-with-other-applications/work-with-third-party-plug-ins/plug-ins.html)
records a listing. Maxon’s [comparison](https://www.maxon.net/en/article/best-after-effects-plugins)
includes its own products and explicitly identifies the AEJuice panel. Neither source is an
independent recommendation for every component. The test may combine behaviors, as with a
tracked particle contour in AE002 or a moving camera in AE023. Use the ledger’s last column to distinguish
documented behavior from our proposed stress tests. `opened` records a partial page read.

### Name and edition checks

- [Motion Studio](https://motion-studio.mtmograph.com/general/upgrading-from-motion-4) succeeds
  Motion 4 and bundles a desktop app and extensions. AE076 covers its AE panel. Motion Tools Pro
  (AE077) is separate. The [Boombox versions](https://mtmograph.com/pages/downloads) also
  coexist. An earlier Boombox pick gives weak support for Boombox Studio (AE090).
- [Overlord 2](https://battleaxe.co/overlord/docs) uses a desktop app and host panels.
  AE088 assesses the live handoff. [Bodymovin and LottieFiles](https://ics.media/en/entry/230928/)
  are separately usable. AE094 tests a Lottie import and dotLottie export. [Multi-animation archive](https://docs.lottiefiles.com/en/integrations/after-effects/03_import)
  import is documented. Playback of the delivered archive remains unverified.
- [REZup](https://revisionfx.com/news/2022/10/04/rezup-a-new-way-to-increase-image-quality-2/)
  includes Enhance and Resize. AE044 counts the pair once. AE082 uses
  [Automation Toolkit Free](https://aescripts.com/automation-toolkit/) and excludes Pro capacity.

## Reading the assessment

The [SDK](../sdk.md), [document API](../document-api.md), [permissions](../permissions.md), [compute](../compute.md) and [limits](../limits.md) chapters control the route. [EffectCraft §§2–5](../apps/effectcraft.md#2-kinds-hosted-and-slots) control the offer. D180 withholds inputs with no author call. A processor cannot use an editor snapshot as a fresh scene sample. The [EffectCraft tests](../needs/checks/effectcraft-workflows.md) and [motion review](../needs/checks/motion-contract.md) informed the fixtures. This assessment has its own scope. For example, AE011 adds mesh export to the previously buildable local insertion task, and AE005 assesses the plugin workflow only.

| IDs | Scope | Full | Partial | Blocked |
|---|---|---:|---:|---:|
| AE001–015 | Suites, tracking, keys and analysis | 9 | 6 | 0 |
| AE016–025 | Simulation, rendering and physics | 1 | 9 | 0 |
| AE026–037 | Optics, color and cleanup | 7 | 5 | 0 |
| AE038–052 | Time, reconstruction and deformation | 7 | 8 | 0 |
| AE053–068 | Rigging, timing and project structure | 9 | 7 | 0 |
| AE069–075 | Typography and subtitles | 3 | 4 | 0 |
| AE076–087 | Authoring panels and libraries | 2 | 9 | 1 |
| AE088–100 | Integration, interchange and delivery | 3 | 6 | 4 |

**Full** requires a coherent route for the stated bounded task. It makes no claim about the rest of the package. **Partial** identifies the lost operation, forced bake, narrower range or unresolved binding. **Blocked** means a defining operation is excluded. A possible local substitute in the route column describes how far the design gets. The change column records either normal host work or the missing contract. A proof describes what an observer should check, including refusals.

In the access column R is `document.read`, E is `document.edit`, M is `media.read`, and F is `files` with the specified picker, output or folder scope. OF and OD are `common::OwnFrames` and `common::OwnData`. They apply only to the supplied binding, package digest and live generation. Bound processor inputs confer no session-wide access. People means `.derives(Derived::People)` plus the relevant purpose, retention and release checks. It grants no read authority. Output still needs trusted review or exact prior batch coverage. A new operation, target, input or recipient needs its own checks. O1–O18 remain provisional.

## Where scope changes the grade

Review 01 moved six tasks to full and one to partial. [Review 07](ae-automation.md)
rechecked 50 workflows including all 15 earlier full grades in that set. Five gained
a complete route and two lost one. [Review 09](scene-inputs.md#three-changes-to-the-assessment)
adds AE005 and AE011. Private paint history and sampled mesh export both fit
without native brush or queue access. The [host plan](../apps/effectcraft.md)
assesses some broader cases. [Review 10](media.md#four-grade-changes) credits AE087
and AE093 and identifies the missing packet handoff in AE092.

| ID | Decisive observation |
|---|---|
| AE010 | [Supercomp](https://help.maxon.net/rg/en-us/Content/html/03-Supercomp_layers.html) adjusts the layers below a node in its own stack. Order the explicitly bound inputs in one graph. Inserting a layer outside it must have no effect. |
| AE052 | A [bend and its followers](https://aescripts.com/bendio/) can evaluate the same function of rest position, controls and time. This avoids a pixel readback into the document. |
| AE055 | [Five poses](https://aescripts.com/joysticks-n-sliders/) on numeric fields need captured values and a bound controller. Restoring arbitrary edits after a topology change exceeds that operation. |
| AE061 | [Linked fills](https://aescripts.com/ray-dynamic-color/) require reachable controller paths. Nest one shared palette under each owner. An occurrence in another root cannot be used directly. |
| AE063, AE068 | [Shared subcompositions and linked adjustments](ae-automation.md#timing-and-layout) fit typed remapping and member effects. Exclude name repair and post-composite adjustment. |
| AE070, AE071 | Bind [TypeMonkey](https://aescripts.com/typemonkey/) cues as authored marker fields. Use imported kerning pairs for animated glyphs. Neither requires a live painted-bounds query. |
| AE079 | A [gallery of authorized captures](ae-automation.md#fx-console-and-capture-authority) can use a normal host shortcut, retained project index and a separate file action. |
| AE085 | A [Motion Bro](https://motionbro.com/) panel needs an edit to create the pair. The rendering slot and preset edit describe an existing placement. |
| AE095 | The [AfterCodecs queue](https://www.autokroma.com/AfterCodecs/) case uses one software profile. The [exporter](../sdk.md#511-providers) takes `Streams`, declares a mux plan and supplies packets. Decode the published file to prove both streams reached it. |
| AE099 | A [bin label](https://aescripts.com/queuemaster/) needs an identity separate from its editable display color to distinguish preset assignments reliably. |

For AE034 keep stock and grain together. [Halation needs a separate entitlement](https://www.filmconvert.com/help?Product=halation).
AE038 includes the learned mode explicitly. The motion estimate is the uncertainty there.
The native sound clock remains unchanged in the picture-only test.

### Three numerical checks

These calculations check our proposed mappings. Vendor output remains unmeasured.

- **AE052.** For a strip of length 10, clamp the rest coordinate `x` to `s` in [0, 10].
  With curvature `k` and angle `a = ks`, use centerline
  `(sin(a), 2 sin²(a/2)) / k`, or `(s, 0)` at zero. Rotate the offset `(x − s, y)` by
  `a` and add it to the centerline. At `k = 0, ±10⁻¹⁰, ±π/20` the marks (−3, 4) and
  (13, 4) each stayed five units from their respective ends. Use the same map for attached
  nulls. Check the inverse sampling domain separately and reject a fold where `1 − ky ≤ 0`.
- **AE055.** Split each joystick axis into positive and negative magnitudes. Divide the four
  weights by the larger of one and their sum. Give the remainder to the center. All 81 inputs
  on a quarter-step grid over [−1, 1]² had nonnegative weights summing to one within 10⁻¹⁴.
  Half-right blends center and right equally. The upper right corner splits right and up.
- **AE070.** Move a camera linearly through positions 0, 10 and 20 at ticks 0, 10 and 20.
  Slide the middle cue to tick 15. At tick 10 the old keys still return 10 while the retimed
  path requires 20/3. Comparing only the first and last frames misses the failure.

## Difficult paths worth exercising

### Stacking and preview · AE001, AE010, AE032

[Sapphire](https://borisfx.com/products/sapphire/) motivates treating a graph as one effect. Give two occurrences of one child different published controls. Edit the second occurrence, reorder and reopen. Resolve the lane by its node identity and parameter, then render it in its new position. Enforce D129 at expansion, including depth four. One image result cannot carry an independent child stream or extra output. A parent may own a feedback stream but cannot pretend that every child did. For [Looks](https://www.maxon.net/en/product-detail/red-giant/color/magicbullet-looks), change the preview without accepting the edit. A scope computed on the committed frame would give a plausible but wrong answer. D119 requires a distinct host measurement route for a private preview.

### Camera, paths and simulation · AE016, AE018, AE024, AE026, AE028

[Optical Flares](https://www.videocopilot.net/products/opticalflares/) can follow scene lights. [Saber](https://www.videocopilot.net/blog/2016/03/new-plug-in-saber-now-available-100-free/) can follow text and masks. Both need an unambiguous source occurrence, stage, space and shutter sample. Duplicate a nested layer at a different speed and reverse one path without changing its silhouette. Require different sampled positions and opposite traversal. An alpha edge loses direction. A viewer pick cannot supply the missing time series. Require host checks for stale, empty and absent inputs before exposing the calls. For particles, seek backwards from a changed emitter. Replay only from a verified predecessor or origin, advance once per completed local step, and apply outer coverage after history under D130.

### Optical flow and denoising · AE037–039

[Twixtor](https://revisionfx.com/products/twixtor/) changes the source time. [ReelSmart Motion Blur](https://revisionfx.com/products/rsmb/) integrates motion around it. Apply the map once under D131 and check presentation timestamps, including an exact hit and an uneven interval. At one quarter of a sample interval a moving point should have one intermediate centre. A dissolve leaves two. A speed change must never silently move audio. For [Neat Video](https://www.neatvideo.com/features), a nine-frame UHD 8K test at one input visit per pixel costs 7680 × 4320 × 9 = 298,598,400 visits. This exceeds `device.texels` by 30,162,944 before comparison taps. Tiles reduce residency but cannot reset the per-step counter. This test concerns that GPU plan only.

### Model-mediated output · AE013–015, AE044–046

[Depth Scanner](https://aescripts.com/depth-scanner/) estimates a relative plane. [ScaleUp](https://aescripts.com/scaleup/) changes resolution. Verify the exact graph, pack digest, allowed operators and peak tensor storage before dispatch. A fitting pack can still demand an inadmissible tensor. Distinguish a missing model from a valid all-zero output. EffectCraft offers no `extent@1`. An enlarged output needs [separate publication and adoption](media.md#models-and-local-assets). Cancel after publication and require no project mutation. For [Blace](https://aescripts.com/blace/), reject a checkpoint containing face-derived state and require new authorization before retaining or releasing such data.

### Editable curves and rig recovery · AE054, AE057, AE058, AE063

[EaseCopy](https://aescripts.com/easecopy/) separates timing from values. Capture key generations and local ticks. At 150 percent stretch a truncated conversion of local tick 3 to composition tick 4 and back yields 2. Keep 3. Apply only facing sides on manual single-channel cubics. Use full records for component or mode changes and value-only edits. Two copied keys can fill four targets, never three. Delete and recreate a key at the same time before commit and expect rejection. D127 extends that identity rule to undo and selection. A restored limb requires a matching bake record for every field. The Rubberhose manual describes removing all path keys. Selective restore is an additional Craft requirement. A copied rig must also preserve its internal sharing and reject ambiguous references by name.

### Programs and peers · AE080, AE082, AE083, AE088–091

For [KBar](https://aescripts.com/kbar/), represent a reviewed action as an ID, version and validated arguments. Recheck it on every press, including after toolbar import. [Automation Blocks](https://docs.mamoworld.com/automation-blocks/block-reference/loops/) lets users define tools. Its [example library](https://docs.mamoworld.com/automation-blocks/tools-ae/overviewToolsAe/) includes batch replacement. A compiled replacement job can handle that one task. A user-defined program still needs an interpreter excluded by D94. [Overlord](https://battleaxe.co/overlord) requires direct application interaction. [Wander](https://mtmograph.com/products/wander) and [GEOlayers](https://aescripts.com/geolayers/) require external providers for the selected searches. D67 prevents these connections. Refuse before contacting a peer. A saved file path never establishes a trusted peer.

### Interchange versus frames · AE092–095

[Bodymovin](https://aescripts.com/bodymovin/) exports a supported subset of animation data. Compare two vector animations with the same sampled pictures but different editable easing. The queue's frame and sound streams cannot distinguish their authored curves. Use a separately granted timed document traversal for the supported subset. Reject an omitted operator with a precise layer reference. For [LottieFiles](https://lottiefiles.com/plugins/after-effects), additionally validate archive identity and dependencies. For [Influx](https://www.autokroma.com/Influx/), test the [missing demux handoff](media.md#from-bytes-to-pictures) separately from seek and delayed-frame drain. For [AfterCodecs](https://www.autokroma.com/AfterCodecs/), decode the accepted container and compare actual picture order and sound duration. Hardware encoder control remains outside the offer.

### Batch identity and last-mile failure · AE096–100

[Dataclay's batch guide](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm) distinguishes render settings and output formats. Pin both classes separately under D188. [QueueMaster](https://aescripts.com/queuemaster/) needs a stable label identity and a scoped destination listing. Display color alone can collide. Bind the next name to a create-new operation. If a competing writer wins, preserve its file. For each run compare the composition revision, row token, run stamp, output ID and file outcome, then decode the published pixels under D191. Revoke a destination before broker handoff and again after handoff but before the first move. Neither run may expose newly published output. [BG Renderer MAX](https://aescripts.com/bg-renderer/) additionally requires worker control. An observed queue status gives no such authority.
