# After Effects add-ons in EffectCraft

**35 of the 100 selected workflows fit the proposed contract on paper. Another 60 lose a named capability and five require a refused operation.** The [100-row assessment](ae.tsv) uses the EffectCraft offer at `plugins-home` revision `fe0fa21` on 13 December 2026. Each row describes an independent implementation. No installed plugin, compatible project, vendor binary, model quality, rendering speed or operating system support has been demonstrated. The proposed tests have not run.

## What counts as a major product

I used appearance in public recommendations, inclusion in Adobe's directory and distinct professional workflows as proxies. No comparable, independently measured install or revenue figures surfaced. IDs group related jobs. They carry no rank. I selected the recognizable products in the earlier EffectCraft studies, checked public sources again, and broadened the set with named tools for work such as sound placement, chart numbers, subtitles, map animation and codec import. That favors English-language motion design and the aescripts marketplace. Specialist inclusions have weaker evidence of prominence.

The unit is a named add-on with its own user workflow. Sapphire counts once, including its builder. Continuum and Universe each count once. No enclosing Maxon, Trapcode, Magic Bullet or VFX bundle is counted alongside its individually listed effects. A named effect can require a subscription. Mocha Pro and Silhouette have their own AE products even though capabilities overlap other suites. Motion and Motion Studio count once. Templater includes its automation variants. The library rows concern actual panels for search, import and placement. No packs, built-ins, stand-alone renderers, command-line tools or catalogues count as add-ons. The public-facing form determines the type, so a script with a user interface may appear as a panel. These distinctions matter when comparing this set with the old inventory of 100 tasks, which split Sapphire into modules and included bundled and adjacent products.

### Evidence for selection

These are conservative matches by product family, including earlier editions. Each number is the numeric part of an AE ID. A suite mention alone does not support each component. Across the six lists **28** products have multiple matches, **41** have one and **31** have only their individual product or marketplace evidence in this comparison. The lists may influence each other. Adobe accepts listings and Maxon sells several recommended products. Repetition measures visibility.

| Public source | Matched AE IDs |
|---|---|
| [Maxon category comparison](https://www.maxon.net/en/article/best-after-effects-plugins) | 1, 2, 3, 4, 6, 7, 9, 10, 16, 17, 19, 20, 21, 25, 26, 27, 29, 30, 32, 33, 53, 54, 76, 77, 84, 85, 87 |
| [EditingCorp selection of 50](https://www.editingcorp.com/50-best-after-effects-plugins-scripts/) | 1, 3, 11, 12, 13, 14, 15, 19, 23, 25, 26, 35, 36, 37, 44, 45, 51, 52, 57, 60, 63, 65, 66, 75, 76, 79, 88, 89, 90, 91, 92, 96, 98 |
| [School of Motion recommendations](https://schoolofmotion.com/blog/best-after-effects-plugins-and-effect-packs-you-need-in-2026) | 19, 20, 21, 25, 26, 28, 53, 54, 76, 78, 84, 85, 88 |
| [Adobe third-party directory](https://helpx.adobe.com/after-effects/desktop/work-with-other-applications/work-with-third-party-plug-ins/plug-ins.html) | 1, 2, 3, 4, 6, 8, 10, 16, 17, 18, 19, 20, 26, 30, 32, 33, 37, 38, 39, 40, 41, 42, 43, 47, 48, 97 |
| [Bloop Animation course handout](https://www.bloopanimation.com/wp-content/uploads/2020/11/Recommended-Scripts.pdf#page=1) | 53, 58, 62, 63 |
| [Olaf Motion shortlist](https://olafmotion.com/best-after-effects-plugins/) | 1, 2, 29, 57, 78, 79 |

The weaker group is AE005, 022, 024, 031, 034, 046, 049, 050, 055, 056, 059, 061, 064, 067–074, 080–083, 086, 093–095 and 099–100. It includes specialist integration and administration tools for which sales comparisons would be especially unreliable.

Every row links to a product page, public manual or marketplace listing opened in this pass. `opened` means a relevant page was read in part. Coverage varies. For example, the [Element 3D page](https://www.videocopilot.net/products/element2/) is largely visual. The Maxon comparison also identifies the imported-model use case. The [Rubberhose guide](https://battleaxe.co/rubberhose/docs/power) specifically describes path baking. [Subtitle Pro](https://aescripts.com/subtitle-pro/) distinguishes local editing and online retrieval. Marketing claims, implied implementation details and third-party popularity numbers are unverified. Workflow combinations and numerical test fixtures are design questions. They need no assumption about proprietary algorithms.

## Reading the assessment

The [SDK](../sdk.md), [document API](../document-api.md), [permissions](../permissions.md), [compute](../compute.md) and [limits](../limits.md) chapters control the route. [EffectCraft §§2–5](../apps/effectcraft.md#2-kinds-hosted-and-slots) control the offer. D180 withholds inputs with no author call. A processor cannot use an editor snapshot as a fresh scene sample. The checks in `needs/checks/effectcraft-workflows.md`, `motion-contract.md` and the earlier AE studies informed the fixtures. This assessment has its own scope. For example, AE011 adds mesh export to the previously buildable local insertion task, and AE005 assesses the plugin workflow only.

| IDs | Scope | Full | Partial | Blocked |
|---|---|---:|---:|---:|
| AE001–015 | Suites, tracking, keys and analysis | 7 | 8 | 0 |
| AE016–025 | Simulation, rendering and physics | 1 | 9 | 0 |
| AE026–037 | Optics, color and cleanup | 7 | 5 | 0 |
| AE038–052 | Time, reconstruction and deformation | 7 | 8 | 0 |
| AE053–068 | Rigging, timing and project structure | 7 | 9 | 0 |
| AE069–075 | Typography and subtitles | 1 | 6 | 0 |
| AE076–087 | Authoring panels and libraries | 1 | 10 | 1 |
| AE088–100 | Integration, interchange and delivery | 4 | 5 | 4 |

**Full** requires a coherent route for the stated bounded task. It makes no claim about the rest of the package. **Partial** identifies the lost operation, forced bake, narrower range or unresolved binding. **Blocked** means a defining operation is excluded. A possible local substitute in the route column describes how far the design gets. The change column records either normal host work or the missing contract. A proof describes what an observer should check, including refusals.

In the access column R is `document.read`, E is `document.edit`, M is `media.read`, and F is `files` with the specified picker, output or folder scope. OF and OD are `common::OwnFrames` and `common::OwnData`. They apply only to the supplied binding, package digest and live generation. Bound processor inputs confer no session-wide access. People means `.derives(Derived::People)` plus the relevant purpose, retention and release checks. It grants no read authority. Output still needs trusted review or exact prior batch coverage. A new operation, target, input or recipient needs its own checks. O1–O18 remain provisional.

## Where scope changes the grade

Six bounded tasks move from partial to full. One moves the other way. These revisions affect
only this study. The [host plan](../apps/effectcraft.md) assesses some broader cases.

| ID | Decisive observation |
|---|---|
| AE010 | [Supercomp](https://www.maxon.net/en/product-detail/red-giant/vfx/supercomp) adjusts the layers below a node in its own stack. Order the explicitly bound inputs in one graph. Inserting a layer outside it must have no effect. |
| AE052 | A [bend and its followers](https://aescripts.com/bendio/) can evaluate the same function of rest position, controls and time. This avoids a pixel readback into the document. |
| AE055 | [Five poses](https://aescripts.com/joysticks-n-sliders/) on numeric fields need captured values and a bound controller. Restoring arbitrary edits after a topology change exceeds that operation. |
| AE061 | [Linked fills](https://aescripts.com/ray-dynamic-color/) need one project and typed swatch references. Cross-project synchronization remains outside the offer. |
| AE070 | [TypeMonkey](https://aescripts.com/typemonkey/) uses marker moves to retime camera motion. The [motion schema](../document-api.md#motion-schema) can store markers and keys separately. Require regeneration until an author can bind a live camera evaluator to those marker times. |
| AE085 | Applying one installed [Motion Bro](https://motionbro.com/) preset needs a local equivalent with known dependencies and paired inputs. Marketplace access is irrelevant to this test. |
| AE095 | The [AfterCodecs queue](https://www.autokroma.com/AfterCodecs/) case uses one software profile. The [exporter](../sdk.md#511-providers) takes `Streams`, declares a mux plan and supplies packets. Decode the published file to prove both streams reached it. |

For AE034 keep stock and grain together. [Halation needs a separate entitlement](https://www.filmconvert.com/help?Product=halation).
AE038 includes the learned mode explicitly. The motion estimate is the uncertainty there.
The native sound clock remains unchanged in the picture-only test.

## Difficult paths worth exercising

### Stacking and preview · AE001, AE010, AE032

[Sapphire](https://borisfx.com/products/sapphire/) motivates treating a graph as one effect. Give two occurrences of one child different published controls. Edit the second occurrence, reorder and reopen. Resolve the lane by its node identity and parameter, then render it in its new position. Enforce D129 at expansion, including depth four. One image result cannot carry an independent child stream or extra output. A parent may own a feedback stream but cannot pretend that every child did. For [Looks](https://www.maxon.net/en/product-detail/red-giant/color/magicbullet-looks), change the preview without accepting the edit. A scope computed on the committed frame would give a plausible but wrong answer. D119 requires a distinct host measurement route for a private preview.

### Camera, paths and simulation · AE016, AE018, AE024, AE026, AE028

[Optical Flares](https://www.videocopilot.net/products/opticalflares/) can follow scene lights. [Saber](https://www.videocopilot.net/blog/2016/03/new-plug-in-saber-now-available-100-free/) can follow text and masks. Both need an unambiguous source occurrence, stage, space and shutter sample. Duplicate a nested layer at a different speed and reverse one path without changing its silhouette. Require different sampled positions and opposite traversal. An alpha edge loses direction. A viewer pick cannot supply the missing time series. Require host checks for stale, empty and absent inputs before exposing the calls. For particles, seek backwards from a changed emitter. Replay only from a verified predecessor or origin, advance once per completed local step, and apply outer coverage after history under D130.

### Optical flow and denoising · AE037–039

[Twixtor](https://revisionfx.com/products/twixtor/) changes the source time. [ReelSmart Motion Blur](https://revisionfx.com/products/rsmb/) integrates motion around it. Apply the map once under D131 and check presentation timestamps, including an exact hit and an uneven interval. At one quarter of a sample interval a moving point should have one intermediate centre. A dissolve leaves two. A speed change must never silently move audio. For [Neat Video](https://www.neatvideo.com/features), a nine-frame UHD 8K test at one input visit per pixel costs 7680 × 4320 × 9 = 298,598,400 visits. This exceeds `device.texels` by 30,162,944 before comparison taps. Tiles reduce residency but cannot reset the per-step counter. This test concerns that GPU plan only.

### Model-mediated output · AE013–015, AE044–046

[Depth Scanner](https://aescripts.com/depth-scanner/) estimates a relative plane. [ScaleUp](https://aescripts.com/scaleup/) changes resolution. Verify the exact graph, pack digest, allowed operators and peak tensor storage before dispatch. A fitting pack can still demand an inadmissible tensor. Distinguish a missing model from a valid all-zero output. EffectCraft offers no `extent@1`. An enlarged output needs a staged RGBA32F pre-render and explicit asset adoption. Cancel between final tile and adoption and require no project mutation. For [Blace](https://aescripts.com/blace/), reject a checkpoint containing face-derived state and require new authorization before retaining or releasing such data.

### Editable curves and rig recovery · AE054, AE057, AE058, AE063

[EaseCopy](https://aescripts.com/easecopy/) separates timing from values. Capture key generations and local ticks. At 150 percent stretch a truncated conversion of local tick 3 to composition tick 4 and back yields 2. Keep 3. Apply only facing sides on manual single-channel cubics. Use full records for component or mode changes and value-only edits. Two copied keys can fill four targets, never three. Delete and recreate a key at the same time before commit and expect rejection. D127 extends that identity rule to undo and selection. A restored limb requires a matching bake record for every field. The Rubberhose manual describes removing all path keys. Selective restore is an additional Craft requirement. A copied rig must also preserve its internal sharing and reject ambiguous references by name.

### Programs and peers · AE080, AE082, AE083, AE088–091

For [KBar](https://aescripts.com/kbar/), represent a reviewed action as an ID, version and validated arguments. Recheck it on every press, including after toolbar import. [Automation Blocks](https://aescripts.com/automation-blocks-for-after-effects/) lets users define tools. Its [example library](https://docs.mamoworld.com/automation-blocks/tools-ae/overviewToolsAe/) includes batch replacement. A compiled replacement job can handle that one task. A user-defined program still needs an interpreter excluded by D94. [Overlord](https://battleaxe.co/overlord) requires direct application interaction. [Wander](https://mtmograph.com/products/wander) and [GEOlayers](https://aescripts.com/geolayers/) require external providers for the selected searches. D67 prevents these connections. Refuse before contacting a peer. A saved file path never establishes a trusted peer.

### Interchange versus frames · AE092–095

[Bodymovin](https://aescripts.com/bodymovin/) exports a supported subset of animation data. Compare two vector animations with the same sampled pictures but different editable easing. The queue's frame and sound streams cannot distinguish their authored curves. Use a separately granted timed document traversal for the supported subset. Reject an omitted operator with a precise layer reference. For [LottieFiles](https://lottiefiles.com/plugins/after-effects), additionally validate archive identity and dependencies. For [Influx](https://www.autokroma.com/Influx/), exercise demux, seek and delayed-frame drain. For [AfterCodecs](https://www.autokroma.com/AfterCodecs/), decode the accepted container and compare actual picture order and sound duration. Hardware encoder control remains outside the offer.

### Batch identity and last-mile failure · AE096–100

[Dataclay's batch guide](https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm) distinguishes render settings and output formats. Pin both classes separately under D188. [QueueMaster](https://aescripts.com/queuemaster/) also needs the composition’s label color and a scoped destination listing. Bind the next name to a create-new operation. If a competing writer wins, preserve its file. For each run compare the composition revision, row token, run stamp, output ID and file outcome, then decode the published pixels under D191. Revoke a destination before broker handoff and again after handoff but before the first move. Neither run may expose newly published output. [BG Renderer MAX](https://aescripts.com/bg-renderer/) additionally requires worker control. An observed queue status gives no such authority.
