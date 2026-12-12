# AniCraft workflow checks

12 December 2026 · [Host plan](../../apps/anicraft.md) · [Source and calculations](video-contract.md) · [Inventory](../../../redesign/apps/anicraft.tsv)

Read alongside the [earlier product check](material-texture-ani.md) and [new grades](../../apps/anicraft.md#product-workflows).
Repeat edits with the same graphic in two parents, different offsets and a locked sibling. Compare
the authored timeline, evaluated frame, player trace and publication separately. A lane is a timeline
UI entry. A source browses local assets. An element owns persistent controller state. Player replies
carry only D133 step authority.

- AC017 and AC088 use the [graphic playback and Frame Picker controls](https://helpx.adobe.com/pl/animate/desktop/multimedia-and-video/symbol-instances.html)
  including key creation. The same manual's automatic lip sync supplies a twelve-viseme comparison
  for AC066. That comparison does not establish SmartMouth's exact algorithm.
- For A6 compare [camera attachment and depth](https://helpx.adobe.com/animate/desktop/multimedia-and-video/working-with-camera-in-animate.html)
  after a later camera edit. AC099 uses the [sprite sheet and texture atlas distinction](https://helpx.adobe.com/animate/desktop/exporting-and-publishing/create-sprite-sheet.html).
  A packed set of frames cannot demonstrate reconstruction of moving parts in an importer.
- AC098 uses [HTML5 Canvas Actions](https://helpx.adobe.com/animate/desktop/interactivity/creating-publishing-html5-canvas-document.html).
  A typed click template cannot express arbitrary authored JavaScript. AC100 uses the
  [SVG sequence export option](https://helpx.adobe.com/se/animate/desktop/exporting-and-publishing/exporting.html).
  Check actual paths separately. Naming an SVG output gives no assurance of path fidelity.

## Reading the checks

Use these as proposed adapter tests. Each row names the main entry or handoff and the smallest
discriminating check. Read it with host §§2–7 for placement, operations, resource limits and persistence.
An entry label names the required integration even where a binding is missing. An unbound operation
must stay unavailable. Do not expose a raw command dispatcher to satisfy the test.

R and E mean scoped document read and edit. M adds an authorized media window, F a picked file or
saved location beyond supplied streams and sinks. Check these per entry. A package cannot pool them.
Use the narrowest selection, expand only after review, recheck on delivery and run a revoked case.
On edits preview privately, fail the last change, assert zero mutation, then commit once and test undo,
redo and reopening without the package. Keep native edits usable and missing live bindings recoverable.
For delivery compare the decoded artifact, cancel at the last write and require no partial publication.
Historical product names identify tasks. Only the specific manual sections below were rechecked this pass.
Treat all other product details as inventory requirements awaiting confirmation.

## Cases

| Inventory task | Entry and access | Required result and control |
|---|---|---|
| AC001 Flanimate Power Tools · Install a unified cutout-animation workflow | panel tool RE | Install the suite with separate command and gesture grants. Denying pose edits must leave read-only hierarchy inspection usable. |
| AC002 Smart Magnet Rig panel · Build and inspect a character’s joint hierarchy | panel command RE | Bind joints to occurrences. Reject a parent cycle without losing the prior visible hierarchy. |
| AC003 SMR Helpers panel · Manage rig metadata and insert posing helpers | panel command RE | Insert a helper with an owner link. Deleting its owner must expose a broken binding before the next solve. |
| AC004 KineFlex · Pose a rig by dragging parts on stage | tool RE | Capture the selected limb in rig space. Cancel a drag after the parent transform changes. No sibling follows. |
| AC005 FreeStyle Rigging · Assemble an articulated rig from separately placed parts | command RE | Compute rest transforms from the selected parts. Reject a singular parent before creating any joint. |
| AC006 Smart Magnet Joint · Snap an attachment to a joint while posing | snap tool RE | Offer candidates in stage space and break equal distances by stable identity. A hidden joint cannot win. |
| AC007 Smart Transform · Transform a rig part from an appropriate pivot | tool RE | Rotate around the stored pivot under a reflected parent. Cancel without leaving temporary transform keys. |
| AC008 Create Magnet Target Or Center Marker · Add attachment or pivot markers to a part | command RE | Store the marker in part coordinates. Check its projected position after zoom and nesting. |
| AC009 Set Reg Point To Transform Point · Set registration to the chosen pivot | command RE | Compensate every affected placement when changing a definition pivot. Refuse an ungranted occurrence. |
| AC010 IK Clean Up · Prepare existing IK poses for a clean animation track | command RE | Sample solved poses before pruning redundant controls. Preserve the final pose. Refuse a truncated solve. |
| AC011 Create And Manage IK Objects · Set up IK controls and effectors | command RE | Create constrained bones with named effectors. Reject a repeated child or nonfinite limit. |
| AC012 Move / Solve · Move rigs and solve for their effectors | tool RE | Solve in rest space. Keep the last accepted pose on an unreachable constrained target and flag the residual. |
| AC013 SMRize Parented · Convert a layer-parented character into a magnet rig | command RE | Translate parent links to joints in source order. Check world matrices before replacing links. Reject cycles. |
| AC014 Layer Parenting Toggle · Toggle native parenting for rig layers | command RE | Toggle the explicit parent relation with compensation. Refuse an unintended jump on an animated parent. |
| AC015 Roll Over Rig Info · Carry rig metadata across adjacent keyframes | command RE | Map controls to matching parts on adjacent keys. Stop at a replacement symbol even with the same label. |
| AC016 Element Welder · Keep separate rig elements connected while posing | tool RE | Maintain the joint coincidence through a mirrored turn. Reject contradictory welds before mutation. |
| AC017 Smart Graphic Control · Pick displayed graphic poses with thumbnails | panel command RE | Select a thumbnail from a paged graphic. Split the holding span explicitly and check the later loop phase. |
| AC018 Symbol Palette Control · Select replacement symbols from a visual palette | panel command RE | Resolve a replacement by definition id. Reject a thumbnail from the previous library revision. |
| AC019 TransPoser · Control complex poses through authored sliders and transformers | panel command RE | Interpolate existing bindings and bake ordinary keys. Verify both extreme poses after package removal. |
| AC020 Create TransPoser Objects · Create objects for a pose control setup | element RE | Persist a live controller and typed targets. With its package absent preserve the record and show unavailable controls. |
| AC021 Create And Manage RC Sliders · Author slider controls for coordinated movement | panel command RE | Author named slider ranges and weights. Reject a zero range or a dependency cycle across sliders. |
| AC022 Sound Sync · Synchronize character poses to dialogue playback | lane command RME | Map the selected cue through trim and loop into mouth keys. Crossing a loop boundary must restart the cue map. |
| AC023 Tween Manager panel · Manage tweens across animation ranges | panel command RE | Apply only compatible tween changes across selected exposures. Reject the whole batch on a locked final span. |
| AC024 Create Frame Range · Mark a working interval on the timeline | command RE | Mark a nonempty half-open range on the active timeline. Changing owners invalidates the operation. |
| AC025 Smart Layer Lock · Lock or unlock layers while working on a rig | command RE | Change only the requested layer locks. Require an explicit unlock separate from drawing edits. |
| AC026 Create Motion Guide · Set up a guide for a moving instance | command RE | Fit a path in guide space and link the moving instance. Reject a guide under a different timeline owner. |
| AC027 Find And Replace Fills · Replace designated fill colors in animation artwork | command RE | Replace matching fills once per shared definition. Preserve separately styled strokes. Check alpha in the match. |
| AC028 Find And Replace Strokes · Swap strokes across animation artwork | command RE | Match stroke style and width in local units. Preserve fill and cap differences outside the selection. |
| AC029 Timeline Block To Symbol · Nest a multi-layer animation block into a reusable symbol | command RE | Nest selected layers and remap masks, sound and labels. Refuse a crossing dependency with no approved move. |
| AC030 Stagger Tween · Offset motion starts for a sequence of layers | command RE | Offset starts in original layer order. A collision at the last target must leave the first target unmoved. |
| AC031 Swap Multiple Symbols · Replace symbols across animation in a batch | command RE | Resolve all replacements against the initial graph. A→B and B→C must not cascade. |
| AC032 Effects Tween · Tween visual effect values between poses | command RE | Key interpolable filter fields only. A discrete mode cannot receive numeric tangents. |
| AC033 Frames To Movieclips · Turn frames into distinct reusable clips | command RE | Make separate clip definitions with local origins. Refuse an unrepresentable root action before replacing any exposure. |
| AC034 Duplicate Symbol Recursive · Copy a symbol and its nested symbol dependencies | command RE | Copy a diamond graph once per definition. Shared descendants stay shared inside the copy and independent of the source. |
| AC035 Clean Up (SMR) · Realign rig joints after editing a pose | command RE | Recompute attachment offsets from edited parts. A second cleanup must not drift the pose. |
| AC036 Convert To Keyframe Advanced · Insert keys across the working selection with rig behavior | command RE | Split several holding spans and rebind each rig by occurrence. Refuse an unsupported tween split. |
| AC037 Enter Or Punch Current Frame · Navigate into a symbol or key its current displayed pose | command RE | Separate entering the child from writing a pose key. A stale child clock cannot select frame zero by default. |
| AC038 Layer Outlines Or Guide Toggle · Toggle layer outline or guide state via shortcuts | keymap command RE | Toggle the chosen outline or guide flag once per layer. A shortcut in text entry cannot run the command. |
| AC039 LB Rename · Rename library items in a batch | command RE | Stage final library names before checking folder collisions. Preserve links by identity. |
| AC040 LB Enumeration · Number related library names consistently | command RE | Number a stable ordering across digit boundaries. Reject a collision with an item outside the range. |
| AC041 EDAPT Commands panel · Launch animation commands from a panel | panel | Run one exposed command under its own grants. The panel cannot elevate a denied command. |
| AC042 EDAPT Control Panel · Configure and enable tools in the suite | panel | Change package preferences only. A disabled entry stays disabled until enabled by the user. |
| AC043 Last EDAPT Command Quick Settings · Recall settings for the last animation command | panel | Recall the previous command's versioned settings. Reject obsolete fields and never reuse its selection authority. |
| AC044 Smart Magnet Rigs: Giskard · Start with a reusable multi-view character rig | template | Insert two views of the rig. Check distinct instance ids and shared internal definitions. No executable setup. |
| AC045 Timing Chart · Set inbetween spacing visually across equal-length tweens | lane command RE | Adjust intermediate spacing across equal lengths. Reject mismatched endpoints and out-of-order times. |
| AC046 Toggle Outline (Toonmonkey) · Toggle outlines for layers from the stage selection | command RE | Resolve stage selections to distinct layers. Multiple objects on one layer toggle its outline once. |
| AC047 Toggle Guide (Toonmonkey) · Toggle guide status on chosen layers | command RE | Set guide status and compare export visibility. Do not orphan an existing guided layer. |
| AC048 Layer Color (Toonmonkey) · Set a shared outline color for selected layers | command RE | Set only outline colors. Compare rendered artwork before and after and undo the entire selection. |
| AC049 New Anim Clip · Start editing a new registered nested animation clip | command RE | Create a registered nested clip, commit, then enter it. A failed insert cannot push an edit context. |
| AC050 Tween 2 Keys · Bake a tween to holds on twos while preserving the end key | command RE | Bake samples on twos from the original tween. Preserve the last authored key on an odd duration. |
| AC051 FrameEDIT · Open a nested symbol at its displayed frame | command R | Enter a graphic using its offset and playback mode. Require a player clock for an active movie clip. |
| AC052 FrameEXIT · Return to the parent at a corresponding edit frame | command R | Return through the stored parent and cycle. A replaced parent invalidates the return token. |
| AC053 Multi Swap · Swap draft parts for finished symbols across frames | command RE | Swap draft definitions while preserving per-key transforms. Reject incompatible frame offsets before any swap. |
| AC054 Merge Layers (Toonmonkey) · Combine unlocked layers within an authored span | command RE | Merge only unlocked spans in draw order. Refuse a mask crossing or a blend that cannot survive merging. |
| AC055 Draw Guide · Draw a guide from blocked instance poses | command RE | Fit a guide through blocked origins in timeline space. A stationary pair cannot define a direction. |
| AC056 Trace Sequence · Vectorize a series of bitmap cels | job command RME | Trace each authorized bitmap to editable contours. Preserve holes. A corrupt middle cel cancels insertion. |
| AC057 libAppend · Add prefixes or suffixes to library names | command RE | Decorate only the leaf name. Reject a prefix that would change folders. |
| AC058 Break Into Layers (Toonmonkey) · Expand a symbol back to named and colored layers | command RE | Expand a symbol with named layers and outline colors. Preserve relative transforms and refuse recursive expansion. |
| AC059 Magic Tween · Choose a shape or motion tween according to content | command RE | Choose motion for compatible placements and shape interpolation for compatible contours. Reject an unmatched contour. |
| AC060 Frame Extender · Lengthen keyframe exposures by a fixed amount | command RE | Extend each exposure and shift following keys once. Check sound and action anchors at the last boundary. |
| AC061 Search and Replace (Toonmonkey) · Rename matching library titles | command RE | Preview replacements within the chosen folder. A stale item name invalidates the entire preview. |
| AC062 Frame Jumper · Jump through and loop movie ranges in a test player | panel command R | Offer authoring range navigation. Gap in Test Movie transport and loop authority. A step reply cannot seek another player. |
| AC063 FrameScrub · Scrub the playhead using a stage gesture | tool R | Map pointer x through the visible ruler. Release capture on owner change without adding history. |
| AC064 FrameAim · Enter a symbol at the desired frame automatically | command R | Resolve the requested child frame and occurrence. Distinguish identical labels under different parents. |
| AC065 Convert to Ns · Convert a span to exposures at a chosen cadence | command RE | Bake at cadence N with a short final hold. Refuse zero and preserve the next authored key. |
| AC066 SmartMouth · Generate mouth animation from speech | job command RME | Align repeated dialogue against a checked vocabulary. Show unresolved visemes for review. No qualified full mapping yet. |
| AC067 Set Instance Name on Multiple Frames · Assign consistent instance names across keys | command RE | Name the same logical occurrence across keys. Reject a duplicate active name on a sibling. |
| AC068 LIBRARY - Replace Selected by Import · Replace library assets with a chosen local import | importer command FRE | Replace the chosen library item by id after decoding. A failed final frame preserves all previous references. |
| AC069 Swap Instance for Duplicate Symbol · Create a symbol variant for a selected instance | command RE | Clone once and rebind only the chosen placement. Its neighbor keeps the original definition. |
| AC070 Auto Name Package · Name instances and layers based on their contents | command RE | Derive distinct layer and instance names from a frozen item list. Check collisions before publishing either set. |
| AC071 Break Symbol Into Layers (Ajar) · Expand symbol contents into editable timeline layers | command RE | Expand editable contents into the parent at its local frame. Refuse incompatible child clocks or button behavior. |
| AC072 Switch Library Names · Exchange names of two library items | command RE | Swap two names in one final namespace. Verify both links by id after reopen. |
| AC073 Sync Symbols to Timeline (Ajar) · Align graphic instance frame offsets to timeline time | command RE | Compute first-frame offsets from the timeline anchor. Compare loop, once and single on both sides of a split. |
| AC074 MotionBlur (Ajar) · Key directional blur from animation velocity | command RE | Derive directional filter keys from adjacent positions and elapsed time. A hold gives zero blur. Never bridge a cut. |
| AC075 EaseCaddy · Keep and reapply frequently used custom eases | panel command RE | Reapply a saved sampled ease and compare all inbetweens offline. An optional function must pass D133 before storage. |
| AC076 MotionSketch · Draw motion in real time as a path for an instance | tool RE | Capture timed points, fit motion and preserve stationary intervals. Cancel on a reversed timestamp. |
| AC077 Roughen Edges (Ajar) · Roughen selected vector outlines | command RE | Perturb selected contours from a stored seed. Refuse a collapsed hole and leave unrelated paths identical. |
| AC078 Export as Motion Preset Preview · Export a preview of a motion preset | exporter R | Render a preset on the selected example across the requested span. Failed last frame leaves no preview receipt. |
| AC079 Combine Textfields · Consolidate multiple text fields into one | command RE | Join compatible text runs in reading order. Preserve formatting or refuse a conflicting text transform. |
| AC080 FrameSync · Key mouth poses from symbol labels or keys while checking audio | lane command RME | Bind mouth labels to stable pose keys while auditioning a cue. Repeated labels require explicit resolution. |
| AC081 Queasy Tools · Work with reusable easing in an authoring panel | panel command RE | Store and reuse sampled timing on another duration. Compare endpoints after reopen. No guarantee of editable control handles. |
| AC082 Break Text Into Lines · Split text into independently editable lines | command RE | Use shaped line boundaries to split text. Reject splitting a grapheme and preserve the original baselines. |
| AC083 Move Layers to New Folder · Group selected timeline layers into a folder | command RE | Group selected layers while preserving order and masks. Reject placing a folder inside itself. |
| AC084 AnimSlider Pro · Speed up repeated character pose and frame edits | panel command RE | Preview coordinated pose and exposure changes. One undo restores both. Cancel on a stale mouth definition. |
| AC085 Lipper · Browse mouth, hand and eye symbol packs | source command RE | Page installed local pose packs. Missing artwork blocks insertion. No remote browsing. |
| AC086 jAnimation Tools 2.0 · Use animator-focused tools within the Animate authoring workspace | panel command RE | Bind tools to native selections. A change from child to root must invalidate pending actions. |
| AC087 Unim / Canim · Publish game animation with sprite swaps, tint and tracking points | exporter R | Pack rendered sprites and supported metadata. Gap in preserving per-part swaps, tints and tracking points. Reject dropped bindings. |
| AC088 Keyframe Caddy Pro · Key graphic pose frames from visual thumbnails | panel command RE | Pick a key from a thumbnail page. Check start and interior holds separately. A stale page cannot change the displayed pose. |
| AC089 Snap.svg Animator · Publish authored shapes, images and tweens as animated SVG for browsers | exporter R | Write supported static paths and sampled transforms. Gap in animated vector hierarchy and playback. Reject unsupported filters. |
| AC090 Flash2Svg · Export Flash timelines as animated SVG | exporter R | Sample the native timeline only. No foreign movie execution or complete animated SVG binding. Flag unrepresented actions. |
| AC091 Google Swiffy Extension · Publish a Flash banner as HTML5 from the authoring menu | exporter R | Stage local banner assets and portable actions. Refuse arbitrary source scripts before producing an archive. |
| AC092 DragonBones DesignPanel · Convert Flash timeline animation to skeletal game animation and export textures | exporter R | Deliver a sheet for rendered states. Gap in game-specific skeleton, weights and reconstruction. Never describe flattened pixels as bones. |
| AC093 Ruffle · Check a legacy SWF in a modern browser player | blocked | Decline legacy SWF execution before parsing player actions. A preview image cannot establish playback. |
| AC094 Library Symbol Finder · Reveal the library definition of a selected stage symbol | command R | Reveal the exact selected definition in its folder. A deleted definition cannot resolve by matching display name. |
| AC095 Special Lines to Fills · Duplicate an animation layer and convert its strokes to filled shapes | command RE | Duplicate first, then expand strokes on the copy. Test closed joins and winding. Refuse an unsupported variable width. |
| AC096 Actions code wizard (Adobe Animate) · Author interactive playback actions from a form | panel command RE | Attach typed actions to a key start or button trigger. Reject an invalid target before native truncation. |
| AC097 Code Snippets (Adobe Animate) · Author a click or frame-triggered playback behavior from a template | snippet command RE | Instantiate a validated event template. Test two occurrences and reject a dangling link after paste. |
| AC098 HTML5 Canvas publish (Adobe Animate) · Publish a browser-playable animation with its assets | exporter R | Stage a local player, assets and portable actions. Check replay under input. No general JavaScript authoring or guest frame callbacks. |
| AC099 Generate Sprite Sheet (Adobe Animate) · Pack selected frames for use in a game | exporter R | Pack selected frames with pivots and durations. Check trimmed transparent frames and cancel during metadata write. |
| AC100 SVG Sequence (Adobe Animate) · Deliver one editable vector artifact per frame | exporter R | Emit editable paths for representable frames. Gap in complete per-frame vector evaluation. A raster embedded in SVG fails the test. |
