# What to borrow from other extension systems

Design research for the Craft host kit • 12 December 2026

**Make the portable unit a job with testable semantics.** For example, share the definition of an image tile, a note event or an anchored finding.
Let applications choose where those jobs appear. Require the same result on an agreed input before calling two hosts compatible.
The strongest counterexample is one effect API with different preview schedules in two editors. [Adobe's host differences](https://ae-plugins.docsforadobe.dev/ppro/basic-host-differences/)
The strongest positive example is a client that can use a language service without sharing the server's editor model. [LSP overview](https://microsoft.github.io/language-server-protocol/)

Read alongside [the decision record](../../decisions/0002-portable-plugin-kit.md), [the package proposal](../../redesign/SDK.md) and [the first paired studies](../../redesign/pair/precedents.md).
This study concentrates on decisions those documents leave to individual families. It does not change the approved scope.
Use [A](#a-25-patterns-to-adopt) for design review, [B](#b-12-failures-to-design-out) for regressions, [C](#c-twelve-design-decisions) for policy and [D](#d-completeness-checklist) for acceptance.
Distribution, marketplace policy and running foreign binaries as Craft plugins are outside this study.

## Reading the evidence

Links beside a statement identify its evidence. A paragraph or bullet about one product uses all the links on that line.
A vendor manual establishes supported behavior. An author report establishes one experience. Neither establishes prevalence.
**Trade** gives my assessment of the author's benefit and cost where direct feedback is scarce. It is not a survey or attributed sentiment.
**Report** identifies firsthand commentary or a specific reported problem. Unverified means the cited material did not settle the question.
No general isolation, backward compatibility, preset portability or speed guarantee should be inferred where one is absent.
For protocols and runtimes, configuration, wire data and instance lifetime take the place of effect parameters and presets.
Craft lines, decisions, invented fixtures and checklist items are recommendations. Links there give the motivation. No Craft measurement is implied.

## Moving images, graphics and editor engines

### OpenFX

- A binary supplies effects. A host supplies named, versioned function suites. Dispatch uses actions, handles and properties. [Core concepts](https://openfx.readthedocs.io/en/latest/Guide/ofxExample1_Basics.html) [Suite lookup](https://openfx.readthedocs.io/en/main/Reference/ofxHostStruct.html)
- Negotiate input and output clip formats before requesting pixels. Depth, components and frame behavior can depend on the connected clips. [Clip preferences](https://openfx.readthedocs.io/en/main/Reference/ofxClipPreferences.html)
- The region of definition describes where an output exists. Intersect it with demand. Ask separately for each input's region of interest. [Render sequence](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html)
- Tile support is a contract about partial images. The render window bounds writes. An input can be larger or clipped at its own edge. [Rendering](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html)
- Treat access order as its own constraint. Even a sequential effect can see out-of-order interactive requests when a user scrubs. [Sequential rendering](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html)
- GPU support has distinct APIs and backing types. The 1.5 notes name CUDA, Metal and OpenCL buffers and images. OpenGL has its own context rules. [Changes](https://openfx.readthedocs.io/en/latest/ReleaseNotes/relnotes-1.5.html) [GPU paths](https://openfx.readthedocs.io/en/latest/Reference/ofxRendering.html)
- Typed parameters support animation. Custom interpolation and editor interaction depend on host support. Optional drawing support reduces dependence on GL. [Parameters](https://openfx.readthedocs.io/en/main/Reference/ofxParameter.html) [Interacts](https://openfx.readthedocs.io/en/main/Reference/ofxInteracts.html)
- Trade. One effect can reach different renderers. A loaded native library and optional suites leave isolation and feature parity unproved. A universal preset exchange is unverified. [Binary](https://openfx.readthedocs.io/en/latest/Guide/ofxExample1_Basics.html) [Host variation](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html)
- Craft should offer separate spatial, temporal and device profiles. Test a cropped blur against full-frame output on a nonzero origin. Reject out-of-window writes.

### After Effects

- A native effect receives command selectors for setup, parameter definition, rendering and cleanup. Sequence data can require flattening and reconstruction. [Selectors](https://ae-plugins.docsforadobe.dev/effect-basics/command-selectors/) [State](https://ae-plugins.docsforadobe.dev/effect-basics/PF_OutData/)
- Smart pre-render describes needed layers and time samples. It can be used only to discover bounds. A subsequent render is not guaranteed. [Smart rendering](https://ae-plugins.docsforadobe.dev/smartfx/smartfx/)
- A custom parameter can draw in the controls window. Persistent disk IDs let authors change display order without repurposing saved values. [Effect UI](https://ae-plugins.docsforadobe.dev/effect-ui-events/effect-ui-events/) [ID guidance](https://ae-plugins.docsforadobe.dev/effect-details/changing-parameter-orders/)
- Report. Adobe recalls a legacy heuristic where zero as the first ID triggered automatic numbering. Reserve invalid sentinels at schema definition time. [Historical explanation](https://ae-plugins.docsforadobe.dev/effect-details/changing-parameter-orders/)
- App extensions register command hooks using suites. Scripts perform actions. Expressions compute property values, including links to other properties. [Hooks](https://ae-plugins.docsforadobe.dev/aegps/implementation/) [Expression semantics](https://helpx.adobe.com/after-effects/desktop/work-with-expressions/expression-basics/expression-basics.html)
- UI work can coincide with several frame requests. Native command dispatch alone offers no verified fault containment. [Concurrency](https://ae-plugins.docsforadobe.dev/effect-details/multi-frame-rendering-in-ae/)
- Trade. Authors gain direct manipulation and parallel evaluation. Mutable sequence caches and guessed rectangles become correctness risks. [Thread changes](https://ae-plugins.docsforadobe.dev/effect-details/multi-frame-rendering-in-ae/) [Edge cases](https://ae-plugins.docsforadobe.dev/smartfx/smartfx/)
- Craft should let planning end without execution. Allow repeated equal plans. A viewer gesture, timeline and expression should refer to one saved property ID.

### Premiere Pro

- Importers, exporters, effects and transitions have different entry contracts. A transition combines sources over time. [Plugin types](https://ppro-plugins.docsforadobe.dev/intro/premiere-pro-plugin-types/)
- GPU processing has its own path. A common effect API still encounters host-specific selectors and rendering behavior. [GPU effects](https://ppro-plugins.docsforadobe.dev/gpu-effects-transitions/gpu-effects-transitions/) [Differences](https://ae-plugins.docsforadobe.dev/ppro/basic-host-differences/)
- During a scrub the editor can ask first for low quality and then high quality. Parameter edits can trigger this sequence. [Scrubbing](https://ae-plugins.docsforadobe.dev/ppro/basic-host-differences/)
- Report. One developer found the effect setup model clearer in After Effects and asked which bundle and source-media rules transfer to Premiere. [Author question](https://community.adobe.com/questions-729/can-you-build-premiere-pro-plugins-using-the-after-effects-sdk-1424708)
- UXP manifests declare host versions and panel dimensions. These describe a control surface. The native transition contract describes frames. [Manifest](https://developer.adobe.com/premiere-pro/uxp/plugins/concepts/manifest/) [Types](https://ppro-plugins.docsforadobe.dev/intro/premiere-pro-plugin-types/)
- Trade. Sharing effect code is useful. Shared preset equivalence and isolation across both paths are unverified. [Compatibility limits](https://ae-plugins.docsforadobe.dev/ppro/basic-host-differences/)
- Craft should mark draft results and key caches by quality. Finish an old preview after a new final request and prove it cannot overwrite the final.

### DaVinci Resolve and Fusion

- Resolve accepts third-party OpenFX effects. The inspector can reset individual values, reset the effect and bypass the instance. [Blackmagic training](https://documents.blackmagicdesign.com/UserManuals/DaVinci-Resolve-15-Definitive-Guide.pdf#page=150)
- A Fusion Fuse uses Lua to register a tool. Controls and image inputs live alongside processing. The guide also describes internal image operations. [Language](https://documents.blackmagicdesign.com/UserManuals/Fusion_Fuse_SDK.pdf?_v=1657782010000#page=9) [Registration](https://documents.blackmagicdesign.com/UserManuals/Fusion_Fuse_SDK.pdf?_v=1657782010000#page=11) [Controls](https://documents.blackmagicdesign.com/UserManuals/Fusion_Fuse_SDK.pdf?_v=1687158010000#page=3)
- Craft should test bypass, restore and reset against a recorded color swatch to verify that control changes reach the algorithm. [Inspector actions](https://documents.blackmagicdesign.com/UserManuals/DaVinci-Resolve-15-Definitive-Guide.pdf#page=150)
- DCTL authors can publish color-transform controls directly to colorists. Cullen Kelly describes refining their ranges and interaction. [Author walkthrough](https://mixinglight.com/color-grading-tutorials/dctl-part-8-refining-ui/) [Series](https://mixinglight.com/tutorial-series/creative-coding-with-dctl/)
- Trade. The three surfaces fit different author skills. OFX suite support cannot establish Fuse or DCTL compatibility. Cross-version preset, sandbox and driver guarantees are unverified. [OFX](https://documents.blackmagicdesign.com/UserManuals/DaVinci-Resolve-15-Definitive-Guide.pdf#page=150) [Fuse guide](https://documents.blackmagicdesign.com/UserManuals/Fusion_Fuse_SDK.pdf?_v=1687158010000#page=3) [Controls](https://mixinglight.com/color-grading-tutorials/dctl-part-8-refining-ui/)
- Craft should expose a color transform as a narrow job. Require declared domain, transfer function, ranges and highlight policy. A picker or curve editor can be separate.

### Nuke BlinkScript

- An author edits a kernel inside a node. The kernel runs over output pixels. The properties panel exposes kernel parameters. [Node](https://learn.foundry.com/nuke/content/reference_guide/other_nodes/blinkscript.html?Highlight=blinkscript) [Controls](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/setting_parameters.html)
- Blink can target CPU code, SIMD or OpenCL. Foundry documents vectorization limits and directs authors to version-specific GPU support. [Translation](https://learn.foundry.com/nuke/content/reference_guide/other_nodes/blinkscript.html?Highlight=blinkscript) [Limits](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/limitations_issues.html)
- Safety Rails and compiler messages help diagnose kernels. An editor check is insufficient evidence for a hostile-code sandbox. [Debug controls](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/setting_parameters.html) [Diagnostics](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/limitations_issues.html)
- Authors can load a kernel from a file. Treat external source as a build input and preserve its digest alongside compiler diagnostics. [Kernel workflow](https://learn.foundry.com/nuke/17.0/content/comp_environment/blinkscript/use_write.html)
- Trade. Interactive kernel edits shorten the path to an image. Recompilation and target differences complicate repeatability. Preset and binary compatibility remain unverified. [Limitations](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/limitations_issues.html)
- Craft should keep a CPU reference and map compile errors to source spans. Preserve the last good preview with a stale label after an edit fails.

### Natron

- Natron combines OFX nodes with a demand-driven, threaded tile renderer and RAM and disk caching. [Architecture](https://natron.readthedocs.io/en/rb-2.6/maintainers/overview.html)
- Exporting a group as a PyPlug creates a Python recipe that reconstructs nodes. The author supplies an identifier, label and version. [Author guide](https://natron.readthedocs.io/en/rb-2.6/devel/pyplug-writing.html)
- A preset on a group restores the group's exposed parameters. It does not reconstruct the internal nodes. [Preset limits](https://natron.readthedocs.io/en/rb-2.6/guide/getstarted-environment-presets.html)
- Report. A community discussion describes stalled renders and the use of disk caching. Cache pressure belongs in the author profiler. Root cause unverified. [User discussion](https://discuss.pixls.us/t/natron-render-stalls-viewer-frozen-use-diskcache/8100)
- Trade. Authors can turn a working composition into a reusable tool. Presets and recipes have different dependency needs. Script isolation and universal OFX coverage are unverified. [Group export](https://natron.readthedocs.io/en/rb-2.6/guide/getstarted-environment-presets.html) [Host](https://natron.readthedocs.io/en/rb-2.6/maintainers/overview.html)
- Craft should give a graph definition, instance and preset distinct types. Deleting one referenced child must invalidate the graph before scheduling any tiles.

### Blender

- Python operators can poll context, invoke modal interaction, execute and participate in undo. Panels draw controls against editor properties. [Operator](https://docs.blender.org/api/current/bpy.types.Operator.html?highlight=bl_options) [Panel](https://docs.blender.org/api/current/bpy.types.Panel.html?highlight=bl_parent_id)
- Geometry Nodes turns a node group into modifier controls. Interface sockets carry defaults, ranges and visibility. [Modifier](https://docs.blender.org/manual/en/5.3/modeling/modifiers/geometry_nodes.html) [Group interface](https://docs.blender.org/manual/en/5.3/interface/controls/nodes/groups.html)
- The extensions manifest declares versions and permissions. Declaration alone does not prove enforcement against arbitrary Python. [Packaging](https://docs.blender.org/manual/de/4.5/advanced/extensions/getting_started.html)
- Report. Blender documents crashes when background Python threads survive into rendering. Authors gain quick access to editor state at the cost of a strict lifetime constraint. [Thread warning](https://docs.blender.org/api/main/info_gotchas_threading.html)
- Craft should encode context availability before invocation. On cancellation, retire the modal session and its work together. Bind modifier controls to typed graph sockets.

### Houdini digital assets

- Authors promote internal node parameters into an asset interface. A nested asset can supply several controls at once. [Interface editor](https://www.sidefx.com/docs/houdini/assets/asset_ui.html)
- Namespaces and numbered node types distinguish definitions. An ambiguous reference can resolve according to a local preference. [Resolution](https://www.sidefx.com/docs/houdini/assets/namespaces.html)
- Asset libraries can contain nested dependencies. The processor supports in-process cooking and instance cleanup choices. These do not establish untrusted execution safety. [Installation](https://www.sidefx.com/docs/houdini/assets/install.html) [Cooking](https://www.sidefx.com/docs/houdini/nodes/top/hdaprocessor.html)
- Trade. Promotion saves repetitive UI work. A missing library can break a parent whose visible controls still look valid. [Promotion](https://www.sidefx.com/docs/houdini/assets/asset_ui.html) [Nesting](https://www.sidefx.com/docs/houdini/assets/install.html)
- Craft should validate exposed-to-internal mappings at pack time. Report the full missing socket chain. Test two instances with different promoted values in the same batch.

### Unity editor packages

- A C# editor window builds a UI Toolkit tree and handles editor events. Recompilation can reload the scripting domain. [Window guide](https://docs.unity3d.com/2022.1/Documentation/Manual/UIE-HowTo-CreateEditorWindow.html)
- View data lets UI preferences survive tree reconstruction. Package versions and declared dependencies describe compatibility separately. [View state](https://docs.unity3d.com/es/2018.4/Manual/UIE-ViewData.html) [Versioning](https://docs.unity3d.com/ru/current/Manual/upm-semver.html) [Dependencies](https://docs.unity3d.com/es/current/Manual/upm-dependencies.html)
- Report. Skipping domain reload saves startup work but leaves static event subscriptions registered. Repeated play sessions can accumulate callbacks. [Quicker entry](https://docs.unity3d.com/kr/6000.0/ScriptReference/EnterPlayModeOptions.DisableDomainReload.html) [Example](https://docs.unity3d.com/2019.4/Documentation/Manual/DomainReloading.html)
- Trade. Serializable selections are convenient. A live object reference is a poor persisted selection after reload. No independent editor sandbox was verified. [Reload handling](https://docs.unity3d.com/2022.1/Documentation/Manual/UIE-HowTo-CreateEditorWindow.html)
- Craft should keep semantic selection IDs and rebuild controls. After twenty reloads, one click must produce one action. Count callbacks by release generation.

### Unreal Engine editor plugins

- Plugin descriptors can separate editor-only and runtime modules. Plugins can provide content as well as compiled code. [Plugin structure](https://dev.epicgames.com/documentation/en-us/unreal-engine/plugins-in-unreal-engine)
- Editor Utility Widgets use UMG and Blueprints. The details panel reflects selected properties. These surfaces need different state lifetimes. [Widget guide, 4.27](https://dev.epicgames.com/documentation/en-us/unreal-engine/editor-utility-widgets?application_version=4.27) [Properties](https://dev.epicgames.com/documentation/en-us/unreal-engine/details-panel-in-the-blueprints-visual-scriting-editor-for-unreal-engine)
- Developers can customize the reflected property layout. Keep custom presentation separate from serialized values. [Details customization](https://dev.epicgames.com/documentation/en-us/unreal-engine/details-panel-customizations-in-unreal-engine)
- Report. Authors describe difficulties sharing content across engine versions and loading the same plugin in another project. [Author discussion](https://forums.unrealengine.com/t/making-content-compatible-with-multiple-engine-versions/1925392) [Load error](https://forums.unrealengine.com/t/how-do-i-suppress-the-different-engine-version-error-for-my-plugin-how-do-i-deal-with-engine-versions/658565)
- Trade. A visual tool and a native algorithm can ship together. Native fault isolation, asset downgrade and a general preset ABI are unverified. [Modules](https://dev.epicgames.com/documentation/en-us/unreal-engine/plugins-in-unreal-engine)
- Craft should split designer tools from evaluation. A batch renderer must resolve the runtime closure without initializing editor modules or loading their assets.

### Godot and GDExtension

- GDExtension connects native shared libraries at runtime without rebuilding the engine. Editor inspector plugins supply custom property widgets. [Native boundary](https://docs.godotengine.org/en/stable/engine_details/engine_api/gdextension/what_is_gdextension.html) [Inspector](https://docs.godotengine.org/en/4.6/tutorials/plugins/editor/inspector_plugins.html)
- A descriptor can select libraries and declare minimum, maximum and reload support. Verify the target release because the cited file reference tracks development. [Descriptor](https://docs.godotengine.org/en/latest/engine_details/engine_api/gdextension/gdextension_file.html)
- Report. A developer pursuing an inspector plugin solved the task with a node script. The editor also supports persistent docks. Publish a guide to choosing the smallest surface. [Discussion](https://forum.godotengine.org/t/retrieving-object-and-property-path-from-inspector/130303) [Editor tools](https://docs.godotengine.org/en/stable/tutorials/plugins/editor/making_plugins.html)
- Report. The 4.0 to 4.1 guide explicitly excludes GDExtension from its compatibility table because the API broke completely. [Upgrade guide](https://docs.godotengine.org/en/4.5/tutorials/migrating/upgrading_to_godot_4.1.html)
- Trade. Properties integrate with an existing inspector. Neither a native loading ABI nor a reload flag proves containment or migration of live values. [Architecture](https://docs.godotengine.org/en/stable/engine_details/engine_api/gdextension/what_is_gdextension.html) [Lifecycle](https://docs.godotengine.org/en/latest/engine_details/engine_api/gdextension/gdextension_file.html)
- Craft should distinguish reloading a module from restoring its instances. Test an incompatible property type while the editor has an uncommitted draft.

### OBS Studio

- Native modules register sources, filters, outputs, encoders and services. A source supplies settings, defaults, properties and processing callbacks. [Plugins](https://docs.obsproject.com/plugins) [Source API](https://docs.obsproject.com/reference-sources)
- Graphics work requires the correct context. Source versions can preserve old implementations while deprecating them for new use. [Graphics access](https://docs.obsproject.com/graphics) [Version field](https://docs.obsproject.com/reference-sources)
- Report. OBS 28 upgraded Qt. Plugins tied to Qt 5 stopped working until updated. This affected editor integration independently of source algorithms. [Release notes](https://obsproject.com/blog/obs-studio-28-release-notes)
- Trade. A host property sheet makes simple source configuration cheap. Sharing the UI runtime binds compatibility to another dependency. A per-module sandbox is unverified. [Compatibility table](https://obsproject.com/kb/obs-studio-28-plugin-compatibility) [Properties](https://docs.obsproject.com/reference-sources)
- Craft should schedule graphics work through the renderer. Keep a versioned semantic property sheet usable when a designer panel fails.

### Additional evidence for cross-host effects

- One OFX author documents using standard properties and suites across hosts without a Nuke branch in the render loop. Treat that as one implementation report. [Support matrix](https://github.com/alexandremendoncaalvaro/CorridorKey-Runtime/blob/main/help/SUPPORT_MATRIX.md)
- A Fuse can pass UI values to a GPU compute kernel. Resolve also publishes changes to DCTL separately from the OFX interface. [Compute phase](https://documents.blackmagicdesign.com/UserManuals/Fusion_Fuse_SDK.pdf#page=137) [19.1 changes](https://documents.blackmagicdesign.com/SupportNotes/DaVinci_Resolve_19_1_New_Features_Guide.pdf?_v=1731398410000#page=5)
- An After Effects author asks how an app extension can participate in multi-frame rendering. This illustrates the discoverability cost of adjacent extension models. [Author question](https://community.adobe.com/questions-529/aepg-built-using-c-sdk-enable-multi-frame-rendering-49250)
- Craft should show which entry receives which call, on which queue, in the inspector. Compiler errors should name the correct entry kind.

## Images, creative tools and design

### Photoshop UXP

- UXP combines a JavaScript object API with manifest-declared commands and panels. Manifest v5 declares permissions, host minimums and webview access. [API](https://developer.adobe.com/photoshop/uxp/ps_reference) [Migration](https://developer.adobe.com/uxp/migration-center/uxp-for-cep-devs/technical-migration-guide/) [Manifest](https://developer.adobe.com/photoshop/uxp/2022/guides/uxp_guide/uxp-misc/manifest-v5/)
- Authors can submit several action descriptors together. Modal execution coordinates mutations and exposes user cancellation. [Batch operations](https://developer.adobe.com/photoshop/uxp/ps_reference/media/batchplay/) [Modal behavior](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/executeasmodal)
- Report. Adobe documents event suppression during noninteractive modal work and exceptions after cancellation. A listener alone cannot reconstruct every edit. [Interaction rules](https://developer.adobe.com/photoshop/uxp/2022/ps-reference/media/executeasmodal)
- Trade. Recorded operations accelerate automation. Broad descriptors complicate argument-level permission checks. A general portable action-state schema is unverified. [Recording](https://developer.adobe.com/photoshop/uxp/2022/ps_reference/media/batchplay/) [Permissions](https://developer.adobe.com/photoshop/uxp/2022/guides/uxp_guide/uxp-misc/manifest-v5/)
- Craft should generate a typed edit plan from recorded actions. Resolve object references at playback and show every grant change before running.

### Photoshop filters and native extensions

- File-based plugins include filters and specialist tools. Smart Filters can retain editable settings on a Smart Object where supported. [Entry types](https://helpx.adobe.com/photoshop/desktop/app-integrations/supported-plugins-and-extensions.html) [Smart Filters](https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/apply-and-manage-smart-filters.html)
- Hybrid UXP plugins can include C++ libraries for native computation. This is a distinct trust and deployment question from retaining a filter instance. [Hybrid model](https://developer.adobe.com/photoshop/uxp/guides/hybrid-plugins/)
- Report. Adobe documents plugin-related crashes, blank dialogs and startup trouble. Its troubleshooting process isolates offending installations. [Support guide](https://helpx.adobe.com/photoshop/desktop/troubleshoot/tool-feature-issues/troubleshoot-plug-in-issues-in-photoshop.html)
- Trade. Native processing and revisitable effects are valuable separately. Tile protocol, automatic binary compatibility and OS isolation are unverified here. [Upgrade trouble](https://helpx.adobe.com/photoshop/desktop/troubleshoot/troubleshoot-tools-resources/interpret-crash-reports.html) [Support limits](https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/apply-and-manage-smart-filters.html)
- Craft should keep filter state independent of whether the worker starts. Offer a host-rendered bypass and allow copying settings from an unavailable instance.

### GIMP 3

- Procedures can expose import, export, effects or scripting. GIMP distinguishes separate plugin processes from GEGL operations used in image processing. [Architecture comparison](https://developer.gimp.org/resource/about-plugins/)
- Procedure arguments can drive generated dialogs. The procedure model also supports noninteractive calls and reusing settings. [Run modes](https://developer.gimp.org/resource/about-plugins/) [Dialog guide](https://developer.gimp.org/resource/writing-a-plug-in/tutorial-c-gui/)
- Report. Script-Fu 3 deliberately allows breaking changes. The project publishes mappings for old procedural calls. [Migration](https://developer.gimp.org/resource/script-fu/script-fu-changes-v3/) [Procedure equivalents](https://developer.gimp.org/resource/gimp3-plug-in-porting-guide/pdb-calls/)
- Trade. Process separation helps contain crashes. It does not establish filesystem restrictions. Repeated pixel traffic across that boundary needs a different strategy. [Boundaries](https://developer.gimp.org/resource/about-plugins/)
- Craft should share one parameter schema between UI and CLI. Submit image operations as plans or bounded bulk work. Make unsupported noninteractive arguments explicit.

### Krita

- Python extensions can add actions and dockers. Authors register plugins and users enable them in a manager. [Author guide](https://docs.krita.org/en/user_manual/python_scripting/krita_python_plugin_howto.html) [Manager](https://docs.krita.org/en/reference_manual/preferences/python_plugin_manager.html)
- The guide exposes window-specific integration and Qt widgets. It does not establish portable preset schemas, sandboxing or cross-release compatibility. [Window lifecycle](https://docs.krita.org/en/user_manual/python_scripting/krita_python_plugin_howto.html)
- Report. A plugin developer points to missing canvas interaction and the performance risk of Python in the drawing path. No timing evidence accompanied that concern. [Developer response](https://krita-artists.org/t/what-plugins-would-you-like-to-see/29075/19)
- Trade. Dockers make workflow tools accessible. A useful painting API also needs bounded stroke events and fast brush evaluation. [Dockers](https://docs.krita.org/en/user_manual/python_scripting/krita_python_plugin_howto.html) [Canvas feedback](https://krita-artists.org/t/what-plugins-would-you-like-to-see/29075/19)
- Craft should expose a pressure and tilt stroke stream separately from dock UI. Replay a stroke with the panel closed and verify identical brush inputs.

### Affinity

- The current desktop settings distinguish Photoshop-compatible plugins from scripts. Script defaults include filesystem and network choices. [Settings](https://www.affinity.studio/help/workspace-settings/)
- Filter Forge lists specific Photoshop and Affinity versions for one product. This is evidence of support testing by host version. It does not prove identical binary bytes. [Vendor matrix](https://filterforge.com/more/help/Support/SystemRequirements.html)
- A historical Photo tutorial describes enabling unknown plugins, duplicating layers for safety and testing bit depth when filters fail. [Practitioner notes](https://forum.affinity.serif.com/applications/core/interface/file/attachment.php?id=27590#page=82)
- Trade. Reusing a familiar filter is attractive. Recognition does not establish equivalent layer behavior. The historical workaround is not a claim about current builds. [Current controls](https://www.affinity.studio/help/workspace-settings/) [Older workflow](https://forum.affinity.serif.com/applications/core/interface/file/attachment.php?id=27590#page=82)
- The filter ABI subset, preset restoration, isolation, throughput and current version guarantees were unverified. [Published settings](https://www.affinity.studio/help/workspace-settings/)
- Craft should report compatibility by operation and format. Never silently drop bit depth or flatten a layer to make an effect eligible.

### Figma plugins and the QuickJS migration

- A manifest names the plugin API, main logic, UI HTML and document access. An iframe presents custom UI. Local storage is separate from document data. [Manifest](https://developers.figma.com/docs/plugins/manifest/) [Storage](https://developers.figma.com/docs/plugins/api/figma-clientStorage/)
- Dynamic loading changed access to pages. Authors must explicitly fetch data beyond the loaded subset. [Migration](https://developers.figma.com/docs/plugins/migrating-to-dynamic-loading/)
- Figma first used a JavaScript Realms shim. Its engineers valued performance and debugging. Potential escapes led to QuickJS compiled to Wasm. [Original design](https://www.figma.com/blog/how-we-built-the-figma-plugin-system/) [Security update](https://www.figma.com/blog/an-update-on-plugin-security/)
- Report. An author describes slower work after moving to dynamic access. That report alone cannot separate traversal cost, image loading and host changes. [Developer question](https://forum.figma.com/ask-the-community-7/does-documentaccess-dynamicpage-cause-performance-drop-53969)
- Trade. An isolated interpreter can preserve familiar syntax. It introduces a second debugger and API bridge to maintain. [Engineering account](https://www.figma.com/blog/an-update-on-plugin-security/)
- Craft should page explicitly at snapshot boundaries. Count fetches, copied bytes and guest time separately. Do not add a scripting VM just to offer one-click execution.

### Figma widgets

- Widgets render from synchronized state. The host coordinates replicated values. The widget API has its own version in the manifest. [State](https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedstate/) [Render rules](https://developers.figma.com/docs/widgets/working-with-widgets/) [Versioning](https://developers.figma.com/docs/widgets/stability-and-updates/)
- The developer guide calls for rendering to depend on synchronized inputs. That limits the use of local UI state as authoritative shared content. [Working with widgets](https://developers.figma.com/docs/widgets/working-with-widgets/)
- Report. A widget author encountered repeated rendering while combining asynchronous work and synced state. Detect self-triggered updates and bound repeated invalidation. [Question](https://forum.figma.com/report-a-problem-6/waitfortask-usesyncedstate-loop-12930)
- Trade. Authors can embed live objects in a collaborative file. A render function cannot settle concurrent edits by itself. Persistence after API removal and separate process isolation are unverified. [Stability](https://developers.figma.com/docs/widgets/stability-and-updates/) [State](https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedstate/)
- Craft should replicate validated object changes and a fallback representation. Keep cursors, hover and pending form drafts out of shared data.
- Test simultaneous edits to different fields, conflicting edits to one field and a peer without the package. Preserve the conflict in the last two cases where applicable.

### Sketch

- A bundle manifest registers JavaScript commands. The Actions API observes editor activity. Custom web interfaces have a separate debugging path. [Manifest](https://developer.sketch.com/plugins/plugin-manifest) [Actions](https://developer.sketch.com/plugins/actions) [Debugging](https://developer.sketch.com/plugins/debugging)
- The maintained API wraps native model objects. Settings can live on a layer, document or user profile. [API overview](https://developer.sketch.com/plugins/javascript-api) [Model](https://developer.sketch.com/reference/api/)
- Report. Sketch says its compatibility field is informational. Its document change API was explicitly released early for feedback. [Field notes](https://developer.sketch.com/plugins/plugin-manifest) [Change API](https://developer.sketch.com/plugins/document-changes)
- Trade. Fine-grained events simplify automation. Expensive traversal after every event and native-object access need explicit bounds. Isolation is unverified. [Events](https://developer.sketch.com/plugins/actions) [Wrappers](https://developer.sketch.com/reference/api/)
- Craft should merge redundant invalidations by revision and scope. The runtime should reject impossible minimums before activation.

### Illustrator

- C++ plugins add filters, effects and tools. HTML panels, scripts and actions provide distinct automation surfaces. [Adobe overview](https://developer.adobe.com/illustrator/)
- Adobe highlights point processing, layer organization and event-driven automation. These suggest batch geometry operations and contextual UI. [Use cases](https://developer.adobe.com/illustrator/)
- Report. One developer saw the same plugin and app version load on some Windows machines and fail on others. The cause was not established in the question. [Load report](https://community.adobe.com/questions-652/how-to-identify-plugin-loading-issue-in-illustrator-814504)
- Trade. Native access suits dense paths. Binary loading creates platform support work. Isolation, saved effect migration and portable presets are unverified. [Platforms](https://developer.adobe.com/illustrator/) [Report](https://community.adobe.com/questions-652/how-to-identify-plugin-loading-issue-in-illustrator-814504)
- Craft should expose path arrays with units, fill rule and winding. Include target, dependency and worker startup detail in a redacted local diagnostic.

### Inkscape

- An INX descriptor declares extension type, interpreter and parameters. The host can generate a UI and show a preview before applying SVG changes. [Descriptor](https://inkscape.gitlab.io/extensions/documentation/authors/inx-overview.html) [Interpreters](https://inkscape.gitlab.io/extensions/documentation/authors/interpreters.html)
- The extension interface operates on document input and output. A whole-document transformation warrants a size budget. An external interpreter alone offers no verified capability boundary. [Tutorial](https://inkscape.gitlab.io/extensions/documentation/tutorial/index.html) [Interpreter choices](https://inkscape.gitlab.io/extensions/documentation/authors/interpreters.html)
- Report. The 1.0 release notes explicitly discuss third-party extensions needing porting. Reusing a descriptor cannot guarantee interpreter compatibility. [Release notes](https://wiki.inkscape.org/wiki/Release_notes/1.0)
- Trade. A generated form makes simple effects cheap to author. A preview and committed transformation must see consistent parameter values. General preset migration is unverified. [Preview](https://inkscape.gitlab.io/extensions/documentation/authors/inx-overview.html)
- Craft should preview a candidate change against a revision. Reject Apply on a changed selection and preserve the user's control values.

### Substance 3D Designer

- Python plugins can extend the editor through Qt. Packaging metadata identifies the module and minimum Designer version. [UI creation](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/scripting/creating-user-interface-elements) [Packaging](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/scripting/packaging-plugins)
- Report. Adobe documents Qt for Python dependency conflicts. A minimum application version cannot resolve every environment conflict. [Python issues](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/technical-issues/python-issues)
- Trade. Native-feeling author tools are useful. Shared framework dependencies raise maintenance costs. Plugin isolation and general preset migration are unverified. [Widgets](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/scripting/creating-user-interface-elements) [Conflicts](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/technical-issues/python-issues)
- Craft should keep graph authoring edits undoable and separate from execution. Closing a graph editor should release previews while preserving the asset.

### Substance 3D Painter

- Python modules can change texture sets, customize the UI and export textures using a configuration dictionary. [Modules](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/api/module-index) [Export contract](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/api/substancepainter-package/export)
- An export configuration is a useful batch boundary. The cited API does not establish process isolation or transactional publication across every output. [Export results](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/api/substancepainter-package/export)
- Report. Painter 10.1 moved from Qt 5 to Qt 6 and broke Python integrations. Adobe supplies migration guidance. [Porting](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/tutorials/qt6-migration)
- Trade. One script can coordinate a project-wide export. A UI toolkit upgrade can require work unrelated to export settings. [Integration](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/api/module-index) [Migration](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/tutorials/qt6-migration)
- Craft should keep per-channel and per-tile export settings in a data schema. Report individual staged, skipped and failed outputs to UI and CLI.

### SBSAR as the reusable material

- Designer publishes graphs to an asset consumed within and outside the Substance ecosystem. Player loads assets and exposes values for editing and output. [Publishing](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/publishing-substance-3d-asset-files-sbsar) [Player](https://helpx.adobe.com/substance-3d-player/desktop/how-to-use-substance-player.html)
- Publication and evaluation are separate operations. Player exposes loading and compatibility options. The artifact alone does not prove engine equivalence. [Options](https://helpx.adobe.com/substance-3d-player/desktop/options.html) [Publisher](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/publishing-substance-3d-asset-files-sbsar)
- Trade. A consumer can use a material without the authoring UI. Preset fidelity across arbitrary engines, execution containment and relative speed remain unverified. [Player scope](https://helpx.adobe.com/substance-3d-player/desktop/substance-3d-player.html)
- Craft should publish a dependency-closed graph with named outputs, parameter schema, seed, size policy and reference thumbnails. Verify selected outputs against recorded tolerances.
- Request only roughness at a smaller resolution. Confirm the scheduler can omit independent color work and refuses an unsupported required operation.

### Lightroom Classic

- Lua extensions add metadata views, export services, postprocessing and publishing hooks. The host supplies dialogs and rendered images. [Adobe overview](https://developer.adobe.com/lightroom-classic/)
- A plugin bundle includes an information file. The manager shows version and status and includes a developer reload command. [Programmer guide](https://ioconsolerykerprodcdn.azureedge.net/static/installers/lr/sdk/2022/cross_platform/v13/doc/Lightroom%20Classic%20SDK%20Guide_1655133965.pdf#page=29)
- Report. An author asks how to apply a develop preset automatically on import. Another reports unexpected TIFF color handling. Treat the latter as unconfirmed behavior. [Preset question](https://community.adobe.com/questions-675/lightroom-sdk-applying-presets-943017) [Export report](https://community.adobe.com/questions-675/lightroom-classic-14-5-windows-sdk-ignores-tiff-color-profile-always-srgb-and-can-t-access-exp-983782)
- Trade. Working on renditions avoids writing a raw engine. A broad workflow API does not imply control of every pipeline stage. Process isolation and version guarantees are unverified. [Scope](https://developer.adobe.com/lightroom-classic/)
- Craft should distinguish a raw adjustment recipe, a rendered-image operation and an export destination. Require a color-profile fixture for each stage.

## Audio and live processing

### CLAP

- A small plugin contract grows through optional extensions. Stable and draft identifiers can differ even when functionality is promoted. [Adoption review](https://librearts.org/2024/11/clap-api-two-years-later/) [Change record](https://github.com/free-audio/clap/blob/main/ChangeLog.md)
- The Rust Clack host model separates main-thread, audio-thread and thread-safe work. The plugin side similarly distinguishes active processing from its main state. [Host roles](https://docs.rs/clack-host/latest/clack_host/host/index.html) [Plugin roles](https://docs.rs/clack-plugin/latest/clack_plugin/plugin/index.html)
- Host coordination of parallel work is a design goal. Temporary parameter offsets can target individual notes and disappear without rewriting the underlying automation. [Bitwig and u-he](https://www.bitwig.com/stories/201/) [ADC 2024 presentation](https://www.youtube.com/watch?v=TYeKY0LMyYY)
- The GUI extension supports editor embedding. An implementer describes negotiating size with the host and flushing changes while processing is inactive. [Port diary](https://github.com/DISTRHO/DPF/issues/383) [Inline editor proposal](https://github.com/free-audio/clap/issues/517)
- Preset discovery, loading and state reproducibility have distinct validation checks. A native interface alone does not dictate process topology. [Validator](https://github.com/free-audio/clap-validator/) [Preset tests](https://github.com/free-audio/clap-validator/releases) [Host choices](https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options/)
- Report. Developers value per-note modulation. A framework author flags missing documentation and subtle resizing and event delivery rules. [Interviews](https://librearts.org/2024/11/clap-api-two-years-later/) [Integration notes](https://github.com/DISTRHO/DPF/issues/383)
- Craft should use thread-specific Rust contexts and absolute sample positions. Close the editor mid-gesture and confirm the last value reaches an inactive processor exactly once.
- Keep note identity through repeated pitches. Release one of two equal notes and verify that only its offsets vanish. Do not write offsets into the preset.

### VST3

- The processor and edit controller share a parameter model. A host can encounter a plugin without an editor. [Automation model](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical%2BDocumentation/Parameters%2BAutomation/Index.html) [Host questions](https://steinbergmedia.github.io/vst3_dev_portal/pages/FAQ/Hosting.html)
- The host sends parameter changes during processing. The plugin handles playback within the block. State restoration includes bypass where provided. [Communication](https://steinbergmedia.github.io/vst3_dev_portal/pages/FAQ/Communication.html?highlight=outputParameterChanges) [State](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical%2BDocumentation/Parameters%2BAutomation/Index.html)
- Replacement of a VST2 plugin can require explicit identity and parameter mapping. Editor separation alone is insufficient evidence of OS isolation. [Migration](https://steinbergmedia.github.io/vst3_dev_portal/pages/Tutorials/Guideline%2Bfor%2BVST3%2Breplacing%2BVST2.html) [Host model](https://steinbergmedia.github.io/vst3_dev_portal/pages/FAQ/Hosting.html)
- Report. A developer could version a saved chunk but worried about existing host automation when adding items to a stepped list. [Developer question](https://forums.steinberg.net/t/updating-parameter-ranges-and-automation-issue/201754)
- Trade. Normalized curves simplify generic editors while coupling saved automation to a mapping. [Representation](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical%2BDocumentation/Parameters%2BAutomation/Index.html) [Range problem](https://forums.steinberg.net/t/updating-parameter-ranges-and-automation-issue/201754)
- Craft should version the value mapping. Migrate knots, step labels and tangents together with instance values. Refuse an ambiguous old choice instead of choosing the nearest new step.

### Audio Units v3

- AUv3 exposes effects and instruments through extensions. Out-of-process loading is the default described by Apple. The view controller arrives asynchronously. [Host migration](https://developer.apple.com/documentation/audiotoolbox/migrating-your-audio-unit-host-to-the-auv3-api?language=objc) [iOS hosting](https://developer.apple.com/documentation/audiotoolbox/incorporating-audio-effects-and-instruments)
- The host sets maximum render frames and can schedule parameter changes. A parameter tree, full state and presets have different purposes. [Render setup](https://developer.apple.com/documentation/audiotoolbox/migrating-your-audio-unit-host-to-the-auv3-api?language=objc) [Unit API](https://developer.apple.com/documentation/audiotoolbox/auaudiounit) [State](https://developer.apple.com/documentation/audiotoolbox/auaudiounit/fullstate)
- Apple's migration guide distinguishes v2 and v3 loading. The original conference session explains the extension model. [Comparison](https://developer.apple.com/documentation/audiotoolbox/migrating-your-audio-unit-host-to-the-auv3-api?language=objc) [WWDC 2015 transcript](https://nonstrict.eu/wwdcindex/wwdc2015/508/)
- Report. A JUCE developer reports a crash when restoring an AUv3 project after changing parameter count. Responsibility between host, framework and plugin remains unclear. [Developer report](https://forum.juce.com/t/ios-auv3-crash-in-juceaudiounitv3-setfullstate/55394)
- Trade. Process separation helps contain a faulty unit. Waiting on UI or instantiation can block the host. Apple specifically warns against blocking main-thread setup. [Host guidance](https://developer.apple.com/documentation/audiotoolbox/incorporating-audio-effects-and-instruments)
- Craft should start workers asynchronously. Negotiate frame ceilings and reserve buffers before activation. Test closing and reopening the editor while processing continues.

### LV2

- Plugins and features have URI identities. Metadata describes audio, control and control-voltage ports. Persist port symbols even when runtime access uses indices. [Core](https://lv2plug.in/ns/lv2core)
- UIs advertise required and optional features separately and follow UI thread rules. State can be described as data and used by presets. [UI](https://lv2plug.in/ns/extensions/ui) [State](https://lv2plug.in/ns/ext/state)
- Resource versions distinguish compatible changes. A thread-safe state restore capability is separately identifiable. [Version rules](https://lv2plug.in/ns/lv2core) [Restore](https://lv2plug.in/c/html/group__state.html)
- Report. An Ardour user could open some LV2 editors once and then failed to reopen them. Exercise attach, detach and reattach in the same live processor. [Report](https://discourse.ardour.org/t/solved-ardour-9-some-lv2-plugins-gui-fail-to-be-opened-again-once-closed/113182)
- Trade. Metadata makes discovery cheap in principle. The project's host matrix shows uneven extension support, including state restore. It is not a current benchmark or an isolation promise. [Matrix](https://lv2plug.in/pages/host-compatibility.html)
- Craft should publish a tested matrix per host build. A listed control must still work through the generic inspector when the optional visual editor cannot bind.

### AAX

- Avid separates GUI, data model and processing algorithm. Native runs on the CPU, DSP targets dedicated processing and AudioSuite supports offline processing. [Architecture](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00240.html) [Processing choices](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00274.html)
- Registered parameters participate in automation. Avid describes preset files and host-specific automation behavior. [Automation](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00063.html) [Presets](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00274.html)
- Model updates have a documented synchronization sequence. Sharing an algorithm across targets imposes constraints even with a common code base. [Updates](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00267.html) [Portability](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00240.html)
- Trade. Different execution targets can share one user model. DSP deployment, sandbox guarantees, version policy beyond cited host changes and author sentiment remain unverified. [Host behavior](https://learn-cdn.avid.com/AAX_SDK_2p1p1/Documentation/Doxygen/output/html/a00274.html)
- Craft should expose an algorithm's required precision, latency and memory independently of its editing model. Require offline and live output checks when both are claimed.

### Bitwig native devices

- Grid devices let users build note, instrument and effect patches. Voice stacking and polyphonic processing can change the number of active signal paths. [Grid](https://www.bitwig.com/userguide/latest/the_grid_devices/)
- Modulators control parameters. Presets can include mapped remote controls. Hosting modes for external plugins separately control process isolation. [Modulators](https://www.bitwig.com/userguide/latest/on_grid_signals/) [Remotes](https://www.bitwig.com/sound-content/fx-expansions-grid-alchemy-188/) [Hosting](https://www.bitwig.com/userguide/latest/vst_plug-in_handling_and_options/)
- Trade. One patch exposes high-level controls while retaining internal detail. Native device implementation, patch migration and third-party access to the same internals are unverified. [Devices](https://www.bitwig.com/userguide/latest/the_grid_devices/)
- Authors should be able to see which voices consume work. Count prepared voices and tail work independently of visible controls. [Voicing](https://www.bitwig.com/userguide/latest/the_grid_devices/)
- Craft should give each macro a typed mapping, polarity and depth. Preview the base and effective values together without overwriting the base during modulation.

### FL Studio native devices

- Image-Line distinguishes its proprietary native integration from wrapped plugins. Native controls support direct links and automation. [Format overview](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/plugins_supported.htm)
- Patcher routes signals between devices. A Control Surface provides reusable knobs and other controls. Some parameters require explicit activation. [Routing](https://cluster.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Patcher.htm) [Controls](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/plugins/Control%20Surface.htm)
- Report. A patch author warns about linear-phase latency and CPU cost and recommends using the patch during mastering or bouncing the result. [Author note](https://forum.image-line.com/viewtopic.php?t=342996)
- Trade. A saved patch can act like a new instrument or effect. Native isolation, compatibility across releases and access to proprietary implementation details remain unverified. [Patcher](https://cluster.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/Patcher.htm) [Formats](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/plugins_supported.htm)
- Craft should preflight a patch's latency and dependencies before enabling it live. Let a costly but valid patch remain available for offline processing.

### Web Audio worklets

- A main-thread node is paired with a processor on an audio rendering thread. Parameter descriptors produce automation inputs. Messaging connects the two sides. [Processor API](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletProcessor)
- The processing method receives blocks. A parameter can have one value or a varying array. MDN cautions authors against assuming a perpetual fixed block length. [Process](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletProcessor/process)
- The host can inspect the parameter map on the node. Use a similar read-only enumeration in automation editors. [Parameter map](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletNode/parameters)
- Chrome engineers describe Wasm kernels and ring buffers for mismatched block sizes. Buffering does not give the processor more time for each deadline. [Design patterns](https://developer.chrome.com/blog/audio-worklet-design-pattern)
- Report. An uncaught processor error causes the node to emit silence for the rest of its lifetime. A separate thread does not provide arbitrary plugin permission control. [Error semantics](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletNode/processorerror_event)
- Trade. Browser-native scheduling is useful. Preset format and state recovery belong to a higher layer. Cross-browser timing equivalence was unverified. [Processing](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletProcessor/process) [Failure](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletNode/processorerror_event)
- Craft should declare a failed unit, replace it at a safe boundary and surface the lost interval. Test zero inputs, variable blocks and a failed final block.

### Web Audio Modules

- WAM 2 adds module discovery and instantiation, parameter handling and state to Web Audio. A host can provide patch selection and embed an editor. [API overview](https://github.com/webaudiomodules/api) [Host requirements](https://github.com/webaudiomodules/wam-examples/wiki/host-requirements)
- Its event design permits communication between processors without round-tripping through the GUI. WAM parameters differ from the browser's built-in audio parameters. [Design](https://www.webaudiomodules.com/docs/intro/) [API](https://github.com/webaudiomodules/api)
- Authors describe extensions for modulation, video and shaders in a conference paper. A versioned framework need not give each module additional isolation. [WAC 2024](https://zenodo.org/records/10825647)
- Trade. Higher-level events enable modular instruments. A second parameter system can diverge from a host's automation model. Backward compatibility outside v2 remains unverified. [Design rationale](https://www.webaudiomodules.com/docs/intro/)
- Craft should serialize one event vocabulary for playback and UI monitoring. Expose a bounded, decimated meter stream and verify that closing it cannot stop event delivery.

## Documents, data and engineering tools

### Office Add-ins

- Manifests declare commands, task panes and activation. Content add-ins can occupy document space. The runtime uses web technology, including embedded browsers on desktop. [Overview](https://learn.microsoft.com/en-us/office/dev/add-ins/overview/office-add-ins) [Browsers](https://learn.microsoft.com/en-us/office/dev/add-ins/concepts/browsers-used-by-office-web-add-ins)
- Support varies by client and API requirement set. Features can run in separate runtimes. Persisted document settings have a different lifetime from JavaScript variables. [Client matrix](https://learn.microsoft.com/en-us/office/dev/add-ins/overview/office-add-in-availability) [Runtimes](https://learn.microsoft.com/en-us/office/dev/add-ins/testing/runtimes) [Persistence](https://learn.microsoft.com/en-us/office/dev/add-ins/develop/persisting-add-in-state-and-settings)
- Excel handlers run in response to registered events. Bulk changes can temporarily disable events. A service must resynchronize after missed notifications. [Event handling](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/excel-add-ins-events)
- Report. Microsoft's Word web example with 2,000 matches took 80 seconds synchronizing inside the loop and 4 seconds after batching. No Craft speedup follows from those numbers. [Measured example](https://learn.microsoft.com/en-us/office/dev/add-ins/concepts/correlated-objects-pattern)
- Trade. Web UI travels between clients. Round trips and separate runtime state complicate synchronous-looking edits. Webview hosting alone does not establish complete isolation. [Host variation](https://learn.microsoft.com/en-us/office/dev/add-ins/concepts/browsers-used-by-office-web-add-ins) [Execution](https://learn.microsoft.com/en-us/office/dev/add-ins/testing/runtimes)
- Craft should expose projections with requested fields, page sizes and byte totals. Time crossing, host computation, serialization and UI update separately.

### Excel custom functions

- Metadata distinguishes stable function ID from localized names and describes inputs. Shared runtimes can join function and pane code. [Naming](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-naming) [Metadata](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-json-autogeneration) [Setup](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-overview)
- Excel supports asynchronous values and streams. Identical calls may share a stream. Cancellation of an old request can race a replacement. [Cancellation and reuse](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-web-reqs)
- Microsoft warns against calls with recalculation side effects. Function arguments, workbook state and add-in settings are separate data sources. [API limits](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/call-excel-apis-from-custom-function) [Settings](https://learn.microsoft.com/en-us/office/dev/add-ins/develop/persisting-add-in-state-and-settings)
- Trade. A formula is a powerful native UI. A stream needs subscription ownership beyond one cell. Cross-client feature availability depends on support. [Client availability](https://learn.microsoft.com/en-us/office/dev/add-ins/overview/office-add-in-availability) [Streams](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-web-reqs)
- Craft should label functions pure, volatile or streaming. Only pure calls with identical resolved dependencies can share a cached answer.
- Cancel one of two subscribers, then replace the other. A late result from the first generation must not replace the new spill range.

### Google Workspace add-ons

- A common homepage or host-specific trigger returns cards. Event objects identify host context. Apps Script and service-specific scopes control available data. [Homepages](https://developers.google.com/workspace/add-ons/concepts/homepages) [Events](https://developers.google.com/workspace/add-ons/concepts/event-objects) [Scopes](https://developers.google.com/workspace/add-ons/concepts/workspace-scopes)
- Apps Script can persist key-value settings at different scopes. A saved version is immutable and can back a deployment. [Properties](https://developers.google.com/apps-script/guides/properties?hl=en) [Versions](https://developers.google.com/apps-script/guides/versions)
- Card-based add-ons have trigger and interface restrictions. Google distinguishes them from editor add-ons. Host-rendered controls are a portability trade. [Restrictions](https://developers.google.com/workspace/add-ons/guides/workspace-restrictions)
- Report. One maintainer updated source to V8 but left an older deployed add-on running. Inspect the actual activated bytes when diagnosing a version failure. [Developer account](https://discuss.google.dev/t/check-that-your-add-ons-arent-failing-with-rhino-errors/368287)
- Trade. One card model reduces per-host UI work. It cannot represent every editor. General latency, process isolation and cross-host state equivalence are unverified. [Limits](https://developers.google.com/workspace/add-ons/guides/workspace-restrictions)
- Craft should share cards for search, review and actions, then let each adapter expose richer slots. Trigger delivery must contain only the approved projection.

### Grammarly-style inline writing support

- The historical Text Editor SDK brought corrections, tone and rewriting suggestions into other editors. Suggestions appeared within editable text. [Product account](https://www.grammarly.com/blog/company/general-availability-grammarly-text-editor-sdk/)
- Report. Grammarly quotes customers valuing rapid integration. The same page announces SDK deprecation on January 10, 2024. These are selected testimonials. [Author accounts and update](https://www.grammarly.com/blog/company/general-availability-grammarly-text-editor-sdk/)
- Trade. Inline corrections reduce context switching. An integration tied to one provider has a lifecycle outside the editor's control. [Contemporaneous reporting](https://techcrunch.com/2023/07/13/grammarly-to-shut-down-the-text-editor-sdk-in-january/)
- Model execution, retention, timing, editor offset conventions and persistent ignore semantics were unverified. Do not infer them from the marketing description. [Scope](https://www.grammarly.com/blog/company/general-availability-grammarly-text-editor-sdk/)
- Craft should own highlighting, review, acceptance, dismissal and accessible navigation. Provider removal should leave normal text, saved choices and a usable editor.

### LanguageTool

- The HTTP checker accepts text and language and returns matches with offsets, rule data and possible replacements. A local server option also exists. [Response model](https://languagetool.org/http-api/swagger-ui/) [Local mode](https://dev.languagetool.org/http-server.html)
- The public endpoint forbids automated use, imposes limits and can change engine version. An API revision alone cannot reproduce the same suggestions. [Policy](https://dev.languagetool.org/public-http-api)
- Trade. Plain match records suit many UIs. Text disclosure, offset units and engine drift remain client responsibilities. A service endpoint does not supply editor undo or saved preferences. [Fields](https://languagetool.org/http-api/swagger-ui/) [Limits](https://dev.languagetool.org/public-http-api)
- Report. A user asks about missing first-word and spelling results. Use this as a regression candidate. The cause remains unverified. [Discussion](https://forum.languagetool.org/t/unable-to-check-first-word-and-grammar-and-misspell-word-together-of-sentence-using-java-api/7587)
- Craft should run the observer locally. Bind every finding to rule revision, language, exact source projection and context. Keep ignored occurrences separate from disabled rules.

### Language Server Protocol

- LSP separates editor UI from a service through typed JSON-RPC messages. Initialization negotiates client and server capabilities. [Overview](https://microsoft.github.io/language-server-protocol/) [Initialization](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/general/initialize.md)
- Both pushed and pulled diagnostics exist. Code actions can offer edits, commands and deferred details. [Push](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/publishDiagnostics.md) [Pull](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/pullDiagnostics.md) [Actions](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/codeAction.md)
- Positions depend on negotiated encoding. Workspace edits can describe versioned document changes. Incremental synchronization avoids retransmitting every document. [Positions](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/types/position.md) [Edits](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/types/workspaceEdit.md) [Client guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- Report. Implementers asked how to associate a diagnostic notification with a later range-based action request. The messages run in opposite directions. [Protocol discussion](https://github.com/microsoft/language-server-protocol/issues/821)
- Trade. A protocol crosses languages and editor implementations. It supplies neither a permission sandbox nor a universal way to persist fixes. [Protocol scope](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/)
- Craft should join a finding and a lazy action by opaque ID, document revision and evidence hash. Recheck the proposed delta. Reject arbitrary command strings.
- Test a surrogate pair, decomposed accent, paragraph break and hidden revision before a match. Round-trip through the app's native text coordinates.

### Acrobat plugins and JavaScript

- Native extensions can integrate with viewer menus. Host function tables have version checks. A client requesting a newer table can fail at load. [Menus](https://opensource.adobe.com/dc-acrobat-sdk-docs/acrobatsdk/apireference/AV_Layer/AVMenu.html) [Version check](https://opensource.adobe.com/dc-acrobat-sdk-docs/acrobatsdk/apireference/AS_Layer/General.html)
- JavaScript privileges depend on execution context, document trust and the method. Batch or console contexts can differ from ordinary document events. [Security rules](https://opensource.adobe.com/dc-acrobat-sdk-docs/library/jsapiref/)
- Report. A forms author saw recalculation after unrelated field edits. A responder describes the difficulty of tracking dependencies manually. [Author exchange](https://community.adobe.com/questions-9/every-field-entry-including-non-calculated-fields-causes-a-recalculation-1289047)
- Trade. Event-driven automation fits forms and batch jobs. Context-dependent access makes a reused helper harder to audit. Speed, cross-version script behavior and native isolation remain unverified. [Privilege model](https://opensource.adobe.com/dc-acrobat-sdk-docs/library/jsapiref/) [Load conditions](https://opensource.adobe.com/dc-acrobat-sdk-docs/acrobatsdk/apireference/AS_Layer/General.html)
- Craft should carry the original principal across nested calls. A file opening, preview event or batch command cannot manufacture user intent.
- Preserve form values as data. Require a trusted review surface for publication. Preview a proposed redaction separately from irreversible removal.

### AutoCAD ObjectARX

- ObjectARX libraries interoperate with other AutoCAD APIs. An extension can create custom objects that need specialized behavior when reopened. [Integration](https://help.autodesk.com/cloudhelp/2025/ENU/AutoCAD-Customization/files/GUID-3FF72BD0-9863-4739-8A45-B14AF1B67B06.htm) [Custom objects](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html)
- AutoCAD can substitute proxy objects when the creating application is absent. Saved graphics give the host a representation of an entity. [Proxy model](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html) [Saved graphics](https://help.autodesk.com/cloudhelp/2026/ENU/OARX-ManagedRefGuide/files/OARX-ManagedRefGuide-Autodesk_AutoCAD_DatabaseServices_Entity_SaveAs_WorldDraw_SaveType.html)
- Autodesk maps host releases to supported ObjectARX versions. Model worker, architecture and runtime requirements separately from drawing data. [Version table](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Customization/files/GUID-C21B8F00-C7DE-4E44-8006-D5DC99199F31.htm)
- Trade. Native custom entities enable domain-specific geometry and interaction. A proxy cannot promise all original operations. Native containment and performance guarantees are unverified. [Enablers](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html)
- Craft should give an owned object geometry for display and explicit allowed operations while unavailable. Preserve opaque state on save. Reject unsupported geometric edits.

### AutoCAD managed extensions

- The .NET API provides dialogs, forms and tool palettes. Some UI geometry can persist automatically. [UI integration](https://help.autodesk.com/cloudhelp/2022/ENU/OARX-DevGuide-Managed/files/GUID-7AE1E920-2F7F-497B-A6C3-FB22987974B6.htm)
- Autodesk describes document locking and transactions. Modifying another document or working from modeless UI requires attention to the current execution context. [Locking](https://help.autodesk.com/cloudhelp/2027/ESP/OARX-DevGuide-Managed/files/GUID-A2CD7540-69C5-4085-BCE8-2A8ACE16BFDD.htm)
- Managed compatibility depends on host and runtime releases. Serialization of an arbitrary palette's state and per-plugin isolation are unverified. [Compatibility](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Customization/files/GUID-A6C680F2-DE2E-418A-A182-E4884073338A.htm)
- Trade. A modeless workflow is convenient. Its target can change before the user confirms. Keeping a write lock throughout a dialog would limit concurrency. [Context rules](https://help.autodesk.com/cloudhelp/2027/ESP/OARX-DevGuide-Managed/files/GUID-A2CD7540-69C5-4085-BCE8-2A8ACE16BFDD.htm)
- Craft should capture destination identity and revision before opening the panel. Acquire exclusive write access only to validate and commit.

### AutoLISP

- Authors load routines and use DCL dialogs. Extended entity data provides drawing-local persistence. Trusted-location settings affect executable loading. [Loading](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-LT-WhatsNew/files/GUID-5FB57480-C9BE-4E3D-BEDF-D86035928FFA.htm) [Dialogs](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-AutoLISP-Reference/files/GUID-A96C28B5-4B9A-4EE8-8C46-808F14217777.htm) [Data](https://help.autodesk.com/cloudhelp/2022/HUN/AutoCAD-AutoLISP/files/GUID-FA8BBFB8-5C3E-4742-A3A2-CBCDB168FB08.htm)
- This is a scripting and automation surface. File provenance checks do not establish per-operation authority. Platform parity and throughput are unverified. [Load policy](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-LT/files/GUID-541566C6-2738-49DD-87C3-C1490E924A02.htm)
- Trade. A small routine can package a repeatable edit. Stored data and executable behavior need separate version policies. [Entity records](https://help.autodesk.com/cloudhelp/2022/HUN/AutoCAD-AutoLISP/files/GUID-FA8BBFB8-5C3E-4742-A3A2-CBCDB168FB08.htm) [Security settings](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-LT-WhatsNew/files/GUID-5FB57480-C9BE-4E3D-BEDF-D86035928FFA.htm)
- Craft should offer a recorded command recipe and a generated Rust entry for custom logic. Do not run document text or a file from a trusted directory as a plugin.

### Autodesk Fusion

- A script and a persistent add-in have different lifetimes. A manifest describes the extension. An add-in can register commands at startup. [Lifecycle](https://help.autodesk.com/view/fusion360/ENU/?guid=GUID-9701BBA7-EC0E-4016-A9C8-964AA4838954)
- Commands group edits for undo. Changing command inputs can regenerate preview. A palette's HTML reaches the application API through the add-in. [Transactions](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/Commands_UM.htm) [Palette bridge](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/Palettes_UM.htm)
- Report. A developer could preview but could not execute a command. Exercise both callbacks and compare the resulting model. [Resolved thread](https://forums.autodesk.com/t5/fusion-api-and-scripts-forum/can-preview-but-cannot-execute-in-add-in/td-p/12528740)
- Custom features can retain parameters. Autodesk marks specific preview operations as subject to breaking change. [Features](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/CustomFeatures_UM.htm) [Preview caveat](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/fusion_CustomFeatureParameter_isValid.htm)
- Trade. Interactive previews make procedural work understandable. An expensive preview can dominate every input change. A UI bridge alone cannot establish plugin isolation. [Preview cost](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/Commands_UM.htm)
- Craft should cancel superseded preview work and reuse only a result whose input digest still matches. Never persist a proposed-only operation in an ordinary project.

### Zotero and Word

- The word processor plugin inserts or edits citations and bibliographies. Refresh and document preferences participate in formatting. Word fields retain citation data. [Commands](https://www.zotero.org/support/word_processor_plugin_usage) [Field codes](https://www.zotero.org/support/kb/word_field_codes)
- Moving documents between editors can require an explicit conversion. Linked fields and their visible text have different lifetimes. [Transfer](https://www.zotero.org/support/kb/moving_documents_between_word_processors)
- Report. Zotero documents cases where citations remain visible yet become undetectable. Troubleshooting isolates damaged content and Word integration issues. [Lost links](https://www.zotero.org/support/kb/existing_citations_not_detected) [Diagnosis](https://www.zotero.org/support/kb/debugging_broken_documents)
- Trade. A field preserves live semantics without making every paragraph an embedded app. Refresh speed, isolation and a universal field compatibility contract are unverified. [Workflow](https://www.zotero.org/support/word_processor_plugin_usage)
- Craft should track field identity separately from formatted output. Verify clipboard, round-trip, style changes, tracked edits and explicit unlink. Show partial refresh failures.

### Obsidian

- Plugins declare minimum application version and desktop requirements. Lifecycle registration tracks events. Settings helpers save plugin data. [Manifest](https://docs.obsidian.md/Reference/Manifest) [Cleanup](https://docs.obsidian.md/plugins/guides/lifecycle-management) [Storage](https://docs.obsidian.md/plugins/ui/settings)
- Custom views and eager constructors affect startup. Obsidian recommends deferral and documents limits on restricting community plugins. [Performance](https://docs.obsidian.md/plugins/guides/load-time) [Trust](https://obsidian.md/help/Extending%2BObsidian/Plugin%2Bsecurity)
- Trade. Broad editor access makes personal workflows easy to build. Restricted mode is an all-or-nothing substitute for fine-grained isolation. [Security guidance](https://obsidian.md/help/Extending%2BObsidian/Plugin%2Bsecurity)
- Craft should offer an inert open mode and a per-entry activation trace. Persist settings by app, user and package. Limit each projection to its own approved documents.

### Notion

- A connection can act on service objects subject to capabilities. Webhooks signal changes. Link previews render host-defined external content. [View creation](https://developers.notion.com/reference/create-view) [Webhooks](https://developers.notion.com/reference/webhooks) [Previews](https://developers.notion.com/docs/link-previews)
- Request limits require bounded queues. The September 2025 upgrade distinguishes databases and data sources, changing which identifiers operations need. [Throttling](https://developers.notion.com/reference/request-limits) [Upgrade](https://developers.notion.com/docs/upgrade-guide-2025-09-03)
- Trade. Structured objects support integrations without shipping an editor runtime. Resource identity changes make old saved queries ambiguous. Native plugin execution and offline support are unverified. [Migration](https://developers.notion.com/docs/upgrade-guide-2025-09-03)
- Craft should distinguish container, table, view and row identity. A notification is a reason to refresh an authorized view. It cannot convey the right to read a new source.

### Further evidence about authoring and state

- Houdini forum advice distinguishes editing an instance interface from editing the asset type. Make the target of a control edit visible before saving it. [Author exchange](https://www.sidefx.com/forum/topic/48942/?page=1)
- A Nuke user reports different control counts in GUI and terminal sessions for a custom node. Cause unverified. Compare resolved schemas in both modes. [Question](https://community.foundry.com/discuss/topic/156258/knobs-missing-in-nuke-non-gui)
- A Figma synchronized map updates keys independently. The plugin team's type stability policy differs from runtime compatibility. Test both generated bindings and saved data. [Concurrent work](https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedmap/) [Stability](https://developers.figma.com/docs/plugins/stability-updates/)
- Illustrator's appearance panel lets users revisit effects. Require a generic inspector for stored values even when a custom editor cannot load. [Effect editing](https://helpx.adobe.com/illustrator/desktop/special-effects-styles/apply-filter-effects/apply-and-modify-effects.html)
- Designer offers Python access to application data. Keep that authoring surface separate from the material artifact. [Scripting](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/scripting/scripting) [Publication](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/publishing-substance-3d-asset-files-sbsar)
- A PDF can attach scripts at multiple levels and compute field values. Require separate execution and authority rules for an explicit action and a calculation. [Script attachment](https://helpx.adobe.com/acrobat/desktop/edit-documents/apply-pdf-actions/add-debug-javascript.html) [Calculations](https://helpx.adobe.com/acrobat/desktop/work-with-pdf-forms/customize-form-fields/set-calculation-fields.html)
- Obsidian users have explicitly asked plugin authors to cut startup work. Profile first document open with many installed but inactive entries. [Community report](https://forum.obsidian.md/t/call-for-plugin-performance-optimization-especially-for-plugin-startup/32321)

## General extension hosts and execution substrates

### Visual Studio Code

- Declarative contribution points populate commands, views, menus, configuration and more. Activation events decide when implementation code is needed. [Contributions](https://code.visualstudio.com/api/references/contribution-points) [Activation](https://code.visualstudio.com/api/references/activation-events)
- Version 1.74 started deriving several activation events from contributions. Extension manifests can specify engine compatibility and dependencies. [Change notes](https://code.visualstudio.com/updates/v1_74) [Manifest](https://code.visualstudio.com/api/references/extension-manifest)
- Local, web and remote extension hosts have distinct placement rules. A provider's exported API has constraints when the consumer runs elsewhere. [Placement](https://code.visualstudio.com/api/advanced-topics/extension-host) [Remote dependencies](https://code.visualstudio.com/api/advanced-topics/remote-extensions)
- Webviews use messages and can serialize panel state. Retaining hidden content has a memory cost. Resource access and content security require deliberate restrictions. [Webviews](https://code.visualstudio.com/api/extension-guides/webview)
- Proposed APIs are unstable. Workspace Trust has explicit limits against malicious extensions. An extension host can still create contention. [Proposals](https://code.visualstudio.com/api/advanced-topics/using-proposed-api) [Trust limits](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust) [Profiling](https://code.visualstudio.com/updates/v1_28)
- Trade. Authors get many entry points without initializing everything. Duplicate activation metadata and isolated webview lifecycles introduce mistakes. [Derivation](https://code.visualstudio.com/updates/v1_74) [Panel lifetime](https://code.visualstudio.com/api/extension-guides/webview)
- Craft should derive triggers and required operations. In the Plugins window show the effective contributions, activation cause, queue and failure per entry.

### Zed

- A manifest can supply data alone. Language servers, context servers and debuggers are examples requiring executable extension logic. [Development](https://zed.dev/docs/extensions/developing-extensions?highlight=extens)
- Zed engineers describe Rust compiled to Wasm and interfaces expressed in WIT. The editor can supply the UI while an extension connects a language service. [Engineering account](https://zed.dev/blog/zed-decoded-extensions)
- Process execution is an explicit capability with error behavior when denied. Wasm isolation does not automatically apply to a started external program. [Capabilities](https://zed.dev/docs/extensions/capabilities)
- Report. Zed's preview notes describe fixing ignored project language-server settings for extensions built against older API versions. [Release notes](https://zed.dev/releases/preview?page=4)
- Trade. The model avoids an editor toolkit ABI. Arbitrary panel state, hot-path bulk cost and indefinite binding compatibility were unverified. [Extension scope](https://zed.dev/docs/extensions/developing-extensions?highlight=extens)
- Craft should generate bindings and a versioned host emulator together. Run old binaries against new settings and refusal paths. Exclude generic process launch.

### JetBrains IDEs

- A descriptor registers actions and extension points, dependencies, optional integration files and build ranges. Tool windows occupy host-managed locations. [Descriptor](https://plugins.jetbrains.com/docs/intellij/plugin-configuration-file.html) [Tool windows](https://plugins.jetbrains.com/docs/intellij/tool-windows.html)
- Persistent components define settings state. The platform separates UI dispatch, reads and writes. Blocking the event thread freezes other queued work. [Persistence](https://plugins.jetbrains.com/docs/intellij/persisting-state-of-components.html) [Threading](https://plugins.jetbrains.com/docs/intellij/threading-model.html)
- Report. JetBrains documents how to trace freezes. A failed dynamic unload can require restarting the IDE. Retained references are a specific concern. [Engineering analysis](https://blog.jetbrains.com/platform/2025/09/investigating-intellij-platform-ui-freezes/) [Unload rules](https://plugins.jetbrains.com/docs/intellij/dynamic-plugins.html)
- Trade. Native editor integration offers rich tools. Object lifetime reaches across plugin boundaries. A security sandbox is unverified. [Tool integration](https://plugins.jetbrains.com/docs/intellij/tool-windows.html) [Lifetimes](https://plugins.jetbrains.com/docs/intellij/dynamic-plugins.html)
- Craft should make panel registrations and subscriptions owned resources. Refuse to call retired callbacks. Expose remaining resource counts after unload.

### Lapce

- Lapce advertises plugins written in languages targeting WASI. Its published plugin server protocol derives from LSP and describes JSON-RPC messaging. [Editor](https://lap.dev/lapce/) [Protocol](https://lapce.dev/plugin-server-protocol/)
- Report. A contributor asks for manifest-defined buttons inside native panels because commands alone make a visual tool hard to discover. This is a request, with no assumption it shipped. [Feature request](https://github.com/lapce/lapce/issues/3956)
- Themes can be exported from settings. Language support and themes illustrate data and behavior at different costs. [Theme editing](https://docs.lapce.dev/development/theme) [Examples](https://plugins.lapce.dev/)
- Trade. Language-neutral guests lower a compiler constraint. The public descriptions alone do not establish which protocol features every current host implements. [Scope](https://lapce.dev/plugin-server-protocol/)
- Fine-grained grants, preset migration, runtime limits, and current ABI compatibility remain unverified. [Advertised capabilities](https://lap.dev/lapce/)
- Craft should publish a machine-readable host offer beside a runnable probe. Every advertised capability should name an executable example and an expected refusal.

### Helix proposals

- The project FAQ describes plans for plugins. Its design discussion considers options including Steel and native libraries. Treat these as proposals. [Project FAQ](https://helix-editor.com/) [Discussion](https://github.com/helix-editor/helix/discussions/3806)
- Helix already lists language services and syntax support. Extending through a protocol can meet a class of needs before general scripting is settled. [Language matrix](https://docs.helix-editor.com/master/lang-support.html)
- Trade. A scripting language can simplify customization. Native loading changes the trust model. No shipped general plugin UI, sandbox, performance, state or compatibility claim is inferred. [Alternatives](https://github.com/helix-editor/helix/discussions/3806)
- Craft should collect jobs that cannot be expressed by data or a Rust template before committing to another language.

### Extism

- Host and plugin kits hide a Wasm call boundary. The host can provide functions and config. A manifest can restrict network destinations and file paths. [Kits](https://extism.org/docs/concepts/pdk/) [Imports](https://extism.org/docs/concepts/host-functions/) [Configuration](https://extism.org/docs/concepts/configuration/)
- The host-side call allocates and copies input. A different memory API applies within host functions. Count the boundary cost even for a simple algorithm. [Memory](https://extism.org/docs/concepts/memory/)
- Extism describes persistent module variables and runtime limits. Treat these variables as session state and explicitly separate persistence across replacement. [Project overview](https://github.com/extism/extism)
- Trade. Straightforward calls make a small transform approachable. Data shape, settings migration and UI remain application contracts. Version interoperability outside documented kits is unverified. [Workflow](https://extism.org/docs/quickstart/plugin-quickstart/)
- Craft should offer a small typed function as the author experience. Keep explicit span layouts and allocation accounting for large payloads. Return no arbitrary host callbacks to render code.

### Wasmtime, the Component Model and WIT

- WIT describes types, interfaces, worlds, packages and resources. Owned and borrowed resources can express lifetime constraints. [WIT reference](https://component-model.bytecodealliance.org/design/wit.html) [Resources](https://component-model.bytecodealliance.org/using-wit-resources.html)
- The Canonical ABI standardizes representations at language boundaries. It does not guarantee zero-copy string or list delivery. [Lowering and lifting](https://component-model.bytecodealliance.org/advanced/canonical-abi.html)
- Wasmtime compiles components and instantiates them through a linker. The import set determines what a guest can request from the host. [Components](https://docs.wasmtime.dev/api/wasmtime/component/struct.Component.html) [Security](https://docs.wasmtime.dev/security.html)
- Pre-instantiation and pooling address repeated setup. Fuel and epochs address guest execution. A store resource limiter does not bound all process memory. [Instantiation](https://docs.wasmtime.dev/examples-fast-instantiation.html) [Interrupts](https://docs.wasmtime.dev/examples-interrupting-wasm.html) [Limits](https://docs.wasmtime.dev/api/wasmtime/runtime/limits/trait.ResourceLimiter.html)
- Trade. Generated bindings reduce manual translation. Resource typing alone cannot determine whether a document is still authorized. Instance state is not a portable preset or UI contract. [Resources](https://component-model.bytecodealliance.org/using-wit-resources.html) [Boundary](https://docs.wasmtime.dev/security.html)
- Craft should model owned values and borrowed, expiring handles now. Keep the proposed portable transport pending measured desktop, browser and deterministic replay parity.
- Benchmark cold compilation, warm instantiation, input marshaling, actual work and teardown separately. Include a denied host request and an over-budget operation.

### WASI 0.2 and 0.3

- The 0.2 generation uses component interfaces and explicit I/O abstractions. The 0.3 release was ratified in June 2026 and adds native async, streams and futures. [FAQ](https://component-model.bytecodealliance.org/reference/faq.html) [Launch](https://bytecodealliance.org/articles/WASI-0.3)
- The move changes how interfaces describe waiting and streaming. Existing worlds require an explicit migration decision. Async support does not confer filesystem or network rights. [Migration](https://component-model.bytecodealliance.org/reference/faq.html) [Imports](https://docs.wasmtime.dev/security.html)
- Trade. Typed asynchronous interfaces can remove bespoke waiting machinery. They also change runtime and binding requirements. Cross-engine parity for Craft remains unverified. [Toolchain status](https://bytecodealliance.org/articles/WASI-0.3)
- Neither version defines document permissions, UI, saved job state or a real-time guarantee. Keep those in the domain contracts. [Scope](https://component-model.bytecodealliance.org/reference/faq.html)
- Craft should accept no ambient WASI world. Reassess component async with cancellation during a pending read, resource drop after revocation and identical browser results.

### wasi-gfx and wasi-webgpu

- The inspected wasi-gfx URL redirects to wasi-webgpu. Its README describes a Phase 2 proposal and excludes display and windowing from scope. [Redirect](https://github.com/WebAssembly/wasi-gfx) [Proposal](https://github.com/WebAssembly/wasi-webgpu)
- A portable GPU interface and a portable panel window are different deliverables. The proposal does not establish stable bindings or a usable device on each target. [Goals](https://github.com/WebAssembly/wasi-webgpu)
- WebGPU's specification discusses denial of service involving shared resources. Valid shaders can still compete with other work. [Security considerations](https://www.w3.org/TR/webgpu/)
- Trade. Common GPU types could reduce backend-specific glue. Portable output state, deterministic replay, performance and independent device recovery remain unverified. [Proposal](https://github.com/WebAssembly/wasi-webgpu) [WebGPU](https://www.w3.org/TR/webgpu/)
- Craft should offer typed graph nodes first. Keep guest code away from queues, surfaces, device selection and presentation.

### Shopify Functions

- A target has a versioned schema. A GraphQL query selects input, the platform supplies JSON and a Wasm function returns structured output. [Execution](https://shopify.dev/docs/api/functions/latest)
- Metafields can parameterize input queries. A separate settings surface can configure a function. Tooling measures instructions. [Query data](https://shopify.dev/docs/apps/build/functions/input-queries/metafields-for-input-queries) [Settings](https://shopify.dev/docs/api/admin-extensions/latest/targets/function-settings) [Optimization](https://shopify.dev/docs/apps/build/functions/optimize-instruction-counts)
- Report. A developer describes a timeout investigation after changing implementation. Shopify distinguishes invalid modules, bad queries and runtime limits. [Discussion](https://community.shopify.dev/t/timeouterror-on-very-quick-cart-validation/16356) [Error taxonomy](https://shopify.dev/docs/apps/build/functions/monitoring-and-errors)
- Trade. Declared inputs support inspection and reproducible tests. Query size and instruction ceilings matter separately. Service containment details beyond the public contract are unverified. [Limits](https://shopify.dev/docs/apps/build/functions/monitoring-and-errors)
- Craft should include input projection and output validation in each fixture. Report a schema error before launching the guest. Attribute bytes to the field that requested them.

### Envoy and Proxy-Wasm

- Proxy-Wasm defines a versioned low-level ABI for event-driven stream processing. Envoy binds extensions to contexts and Wasm instances. [ABI overview](https://github.com/proxy-wasm/spec) [Execution](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/wasm)
- A root context holds configuration. A request gets a distinct context. Sharing a VM can save overhead while also sharing memory. [Instance model](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/wasm)
- Envoy describes capability restrictions and failure policies. Configuration and the selected failure behavior are runtime inputs. No editor UI or preset contract is implied. [Configuration](https://www.envoyproxy.io/docs/envoy/latest/api-v3/extensions/wasm/v3/wasm.proto.html)
- Trade. Callback routing fits streams. A context ID is insufficient separation between mutually untrusted principals sharing one memory. [Sharing](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/wasm)
- Craft should share compiled code only across trust domains. Give every job a defined abort, bypass or silence policy. Final export must refuse an unapproved degradation.

### Fermyon Spin

- A versioned application manifest binds named components to triggers. Component names identify the target in logs and errors. [Application model](https://spinframework.dev/v4/writing-apps) [Manifest](https://spinframework.dev/v3/manifest-reference)
- Variables are separate from code. Components can declare allowed outbound destinations. UI and persistent data beyond configured services belong to the application. [Variables](https://spinframework.dev/v3/variables) [HTTP permissions](https://spinframework.dev/v2/http-outbound)
- Trade. Per-component configuration supports narrow grants. Configuration mistakes can still expose services. Latency, preset compatibility and deployment-specific isolation were unverified. [Fields](https://spinframework.dev/v3/manifest-reference)
- Craft should display grants by entry with the triggering event. Map configuration into ordinary typed values. Keep network unavailable even if an imported template requests it.

### Bevy

- Assets such as textures, meshes and scenes can reload in a running application. Bevy 0.17 introduced opt-in Rust hot patching with Dioxus Subsecond. [Assets](https://bevy.org/) [Release](https://bevy.org/news/bevy-0-17/)
- Scene and UI data can change separately from systems. A running development process is an optimization, with no verified untrusted-code boundary or stable saved-state migration. [Scenes](https://bevy.org/) [Patching](https://bevy.org/news/bevy-0-17/)
- Trade. Fast feedback is valuable for visual tuning. A successful code patch cannot prove a cold start from a user's project. [Development flow](https://bevy.org/news/bevy-0-17/)
- Craft should allow an asset-only preview refresh in an isolated profile. Reopen from scratch before recording proof. Asset changes still create a distinct package digest.

### Dioxus

- The development tool can hot-reload RSX edits. Other changes require rebuilding. The engine and framework version affect which changes are accepted. [Reference](https://dioxuslabs.com/learn/0.7/essentials/ui/hotreload/) [Earlier release](https://dioxuslabs.com/blog/release-030/)
- The template design separates stable structure from dynamic work. It is a UI iteration pattern, with no verified plugin sandbox or portable saved state. [Template design](https://dioxuslabs.com/blog/templates-diffing/)
- Trade. Retaining live context reduces repeated navigation. A structure change may invalidate state keyed by the old tree. [Reload boundaries](https://dioxuslabs.com/learn/0.7/essentials/ui/hotreload/)
- Craft should report whether it refreshed presentation, reopened a projection, restarted a worker or refused migration. Never silently reuse a draft against a new control type.

### Lua, Luau and Roblox Studio

- Luau describes restrictions on libraries, globals and environments. It provides VM interrupts, with limitations when a host function runs for a long time. [Sandbox design](https://luau.org/sandbox/)
- Luau documents differences from Lua, including omitted file-loading functions. Advertising a language name alone leaves the callable library ambiguous. [Compatibility](https://luau.org/compatibility/)
- Roblox Studio plugins can add toolbar controls and dock widgets and keep settings. Script capabilities describe restrictions for sandboxed containers. Do not assume every plugin runs inside one. [Plugin API](https://create.roblox.com/docs/reference/engine/classes/Plugin) [Widgets](https://create.roblox.com/docs/studio/build-studio-widgets) [Capabilities](https://create.roblox.com/docs/scripting/capabilities)
- Trade. A compact language supports rapid customization. Every exposed host operation still needs independent budgeting. Automatic script compatibility and authoritative preset storage are unverified. [Embedding](https://luau.org/sandbox/) [Settings](https://create.roblox.com/docs/reference/engine/classes/Plugin)
- Craft should keep the same permission model even for a future small language. Reject a second host API with broader file, command or object access.

### Browser extensions under Manifest V3

- Required, optional and host permissions have separate declarations. Runtime requests can explain a need at the time of use. [Manifest](https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions) [Permission API](https://developer.chrome.com/docs/extensions/reference/api/permissions?hl=en)
- Service workers replace persistent background pages. Worker globals can disappear. UI needing a DOM must use another context. [Migration](https://developer.chrome.com/docs/extensions/develop/migrate/to-service-workers) [Lifetime](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle/)
- Remotely hosted executable code is restricted. Chrome documents migration gaps and version-specific fixes to worker lifetime behavior. [Code policy](https://developer.chrome.com/docs/extensions/develop/migrate/what-is-mv3) [Changes](https://developer.chrome.com/docs/extensions/develop/migrate/known-issues)
- Trade. Suspending idle workers releases resources. Authors must recover state on wake and tolerate losing ephemeral values. [Background model](https://developer.chrome.com/docs/extensions/develop/migrate/what-is-mv3) [Persistence](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle/)
- Craft should persist only necessary job checkpoints. On resume check version, authority, inputs and remaining budget. A stored setting is never a new grant.

## A. 25 patterns to adopt

Each item names an implementation feature and the behavior that justifies it.

1. **Static contributions.** Generate the Plugins window, menu placements and supported hosts from one descriptor. Inspect with no guest store. [VS Code](https://code.visualstudio.com/api/references/contribution-points)
2. **Derived activation.** Installing a command implies an invocation trigger. Opening an unrelated document initializes nothing. [Activation changes](https://code.visualstudio.com/updates/v1_74)
3. **Independent entries.** Split a material editor, evaluator and preview. Batch execution loads only the evaluator. [Unreal modules](https://dev.epicgames.com/documentation/en-us/unreal-engine/plugins-in-unreal-engine)
4. **Negotiated features.** Keep mandatory job semantics separate from optional editor affordances. Report missing versions before enabling. [LV2 UI](https://lv2plug.in/ns/extensions/ui)
5. **Small input projections.** Generate a typed request for only the fields a job consumes. Expose the largest field in a trace. [Functions](https://shopify.dev/docs/api/functions/latest)
6. **Bulk access.** Fetch a page of spans or path coordinates in one call. Count calls as selection size grows. [Office study](https://learn.microsoft.com/en-us/office/dev/add-ins/concepts/correlated-objects-pattern)
7. **Plan before pixels.** Let a host ask only for dependencies. A bounds query must leave no state behind. [Smart rendering](https://ae-plugins.docsforadobe.dev/smartfx/smartfx/)
8. **Independent footprints.** Give each source its own time mapping, halo, region and format negotiation. Test uneven tiles. [OFX rendering](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html) [Clips](https://openfx.readthedocs.io/en/main/Reference/ofxClipPreferences.html)
9. **Accessible default controls.** Derive an inspector and noninteractive input parser from the same argument types. [GIMP procedures](https://developer.gimp.org/resource/about-plugins/)
10. **Promoted graph sockets.** Expose a stable transform or macro while retaining implementation detail inside the graph. [Houdini](https://www.sidefx.com/docs/houdini/assets/asset_ui.html) [Blender](https://docs.blender.org/manual/en/5.3/interface/controls/nodes/groups.html)
11. **Stable saved IDs.** Compile a runtime index table from persistent keys. Reordering controls must preserve old automation. [Effect IDs](https://ae-plugins.docsforadobe.dev/effect-details/changing-parameter-orders/) [Port symbols](https://lv2plug.in/ns/lv2core)
12. **Published value mappings.** Version conversion between displayed units, internal units and normalized automation. [VST3 question](https://forums.steinberg.net/t/updating-parameter-ranges-and-automation-issue/201754)
13. **Transient modulation.** Store the base lane and routing separately. Deliver voice-scoped offsets at sample positions. [CLAP](https://www.bitwig.com/stories/201/)
14. **Thread-specific APIs.** Only a preparation context can allocate resources. A block context sees prepared spans and events. [Clack](https://docs.rs/clack-host/latest/clack_host/host/index.html)
15. **One scheduling authority.** The host owns worker admission and dependency ordering. Prevent nested pools from consuming the same capacity. [u-he](https://u-he.com/community/clap/)
16. **Draft and commit.** Render isolated previews and turn the accepted inputs into a single ordinary undo operation. [Fusion](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/Commands_UM.htm)
17. **Revision-bound findings.** Join a diagnostic to a lazy proposal by identity. Revalidate the full range and surrounding evidence. [LSP discussion](https://github.com/microsoft/language-server-protocol/issues/821)
18. **Shared subscription ownership.** Track consumers independently of a computation. Releasing one listener must preserve remaining listeners. [Excel](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-web-reqs)
19. **Structured shared changes.** Replicate validated field operations. Make concurrent edits to neighboring fields independent. [Figma widgets](https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedmap/)
20. **Unavailable object projections.** Retain inert state with a visible proxy, operation limits and recovery key. [AutoCAD](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html)
21. **Scope-specific settings.** Give personal choices, per-document values and view drafts different storage APIs. [Sketch](https://developer.sketch.com/plugins/javascript-api) [Apps Script](https://developers.google.com/apps-script/guides/properties?hl=en)
22. **Contextual permission requests.** Show the exact target and effect when needed. Cancel cleanly and preserve the rest of the package. [Chrome](https://developer.chrome.com/docs/extensions/reference/api/permissions?hl=en)
23. **Disposable registrations.** The host tracks all callbacks, views and jobs by generation. Prove their revocation after unload. [IntelliJ](https://plugins.jetbrains.com/docs/intellij/dynamic-plugins.html)
24. **Measured reload paths.** Distinguish asset edits, compatible presentation, new code and state conversion. Keep a cold-start control run. [Dioxus](https://dioxuslabs.com/learn/0.7/essentials/ui/hotreload/) [Bevy](https://bevy.org/news/bevy-0-17/)
25. **Independent artifact validation.** Run state, preset and output checks against packed bytes. Include a known-bad oracle and teardown. [clap-validator](https://github.com/free-audio/clap-validator/releases) [pluginval](https://github.com/Tracktion/pluginval/releases)

## B. 12 failures to design out

These incidents, documented regressions and reproducible failure cases do not imply a frequency estimate. The second sentence of each item is a Craft regression test.

1. **Trusting a same-engine language shim.** Figma retired a Realms-based design after sandbox vulnerabilities. [Incident account](https://www.figma.com/blog/an-update-on-plugin-security/)
   Attempt a denied host operation through every entry type, including UI and automation, and assert that no ambient authority appears.
2. **Coupling editor and plugin toolkit releases.** OBS 28 left Qt 5-dependent plugins unable to run. [Release notes](https://obsproject.com/blog/obs-studio-28-release-notes)
   Change the host UI toolkit build and exercise an old semantic panel, including focus, theme and typography.
3. **Assuming a native ABI survives minor releases.** Godot explicitly reports complete GDExtension incompatibility between 4.0 and 4.1. [Migration](https://docs.godotengine.org/en/4.5/tutorials/migrating/upgrading_to_godot_4.1.html)
   Give a worker a compatible package version and incompatible execution ABI and verify that the host refuses it before loading.
4. **Leaving listeners behind to accelerate reload.** Unity documents duplicate event calls after entering play repeatedly with domain reload disabled. [Reproduction](https://docs.unity3d.com/2019.4/Documentation/Manual/DomainReloading.html)
   Restart a development build repeatedly, emit one document event and count every delivery, including retired generations.
5. **Letting background work outlive editor state.** Blender documents rendering crashes when Python threads remain active. [Examples](https://docs.blender.org/api/main/info_gotchas_threading.html)
   Close a document during background computation and prove that no stale completion observes a recycled document handle.
6. **Synchronizing once per object.** Microsoft's Word experiment spent 80 seconds on work completed in 4 seconds after batching. [Experiment](https://learn.microsoft.com/en-us/office/dev/add-ins/concepts/correlated-objects-pattern)
   Increase a fixed-size-per-item fixture from one page to many and bound synchronization count by pages plus one commit.
7. **Assuming a database always identifies one table.** Notion documents validation failures for older clients after a second source is added. [Upgrade consequences](https://developers.notion.com/docs/upgrade-guide-2025-09-03)
   Add a second source under the saved container and verify that ambiguous legacy references require resolution.
8. **Equating visible text with a live citation.** Zotero documents references that remain readable after field metadata is lost. [Support cases](https://www.zotero.org/support/kb/existing_citations_not_detected)
   Copy fields through plain text and rich text and ensure the host reports precisely which links survived.
9. **Letting a provider own the editor feature.** Grammarly deprecated its embedded editor SDK after adoption by third-party teams. [Provider notice](https://www.grammarly.com/blog/company/general-availability-grammarly-text-editor-sdk/)
   Remove the provider and reopen with no network, then edit normally and inspect any remaining stored review data.
10. **Testing only the newest API.** Zed fixed project-level settings ignored by older extensions. [Regression](https://zed.dev/releases/preview?page=4)
    Run the oldest supported package against conflicting global and project settings and verify effective values in the guest.
11. **Assuming the process environment is clean.** Designer documents conflicts between its Qt for Python installation and dependencies. [Troubleshooting](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/technical-issues/python-issues)
    Run a native worker with conflicting ambient library locations and verify its controlled dependency set or an explicit startup refusal.
12. **Sharing mutable state between validator cases.** The pluginval release history records false restoration failures caused by a previous test's parameter value. [Fix](https://github.com/Tracktion/pluginval/releases)
    Shuffle tests, isolate fixtures and compare results with a fresh worker per case, including a deliberately broken restoration implementation.

## C. Twelve design decisions

### 1. Generate the manifest and derive activation

Use a closed list of contribution kinds. Derive activation from each kind. Explicit subscriptions require declared event types, scopes and coalescing rules. [Derivation](https://code.visualstudio.com/updates/v1_74) [Registration](https://code.visualstudio.com/api/references/contribution-points)
A command activates on invocation. A panel activates on first visible attachment. A live transform activates only on admitted demand.
An observer subscribes after consent and receives a bounded initial projection followed by revisioned changes. Coalesce invalidations, never ordered edits or sample events.
Document open may display inert contributions. It cannot authorize execution. A startup hook with unrestricted context has no place in the first model. [Trust limits](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust)
Give the user an app-by-entry matrix with required features, supported documents, permissions, enabled state, last activation reason and a reversible Disable action.
Test a missing optional editor, a denied required input and two simultaneous first requests. One binding should initialize once and deliver both valid requests.

### 2. Make parameters part of the saved domain model

Use one typed schema per entry. A parameter has a permanent ID, semantic type, unit, default, legal domain, display mapping and named capabilities. [OFX types](https://openfx.readthedocs.io/en/main/Reference/ofxParameter.html) [Symbols](https://lv2plug.in/ns/lv2core)
Use booleans, bounded integers, finite quantities, stable enum tokens, text, points, vectors, colors with space and alpha, rational time, transforms and typed asset slots.
Add curves, gradients and ordered collections only with stable element IDs and canonical serialization. Never infer persistent identity from a label, array index or display order. [Disk IDs](https://ae-plugins.docsforadobe.dev/effect-details/changing-parameter-orders/)
Groups, tabs, order, soft slider range, precision and visibility are presentation metadata. Visibility is a pure predicate over resolved values and host capabilities.
Compile predicate dependencies. Reject cycles. Hidden values stay serialized and retain automation. A disabled input must say whether it is ignored or blocks evaluation.
Define a base lane as a literal or a keyed curve. Continuous values support declared interpolation. Discrete values hold. Reject unsupported animation at author time.
Evaluate an optional pure expression over the sampled base and declared dependencies. Reject cycles, implicit wall time and document mutation. [Expressions](https://helpx.adobe.com/after-effects/desktop/work-with-expressions/expression-basics/expression-basics.html)
Apply modulation routes in a specified unit and order at the target clock. Accumulate offsets, enforce the type's final domain once and report invalid numeric results. [Modulation](https://www.bitwig.com/stories/201/)
Record gestures against the chosen base lane only. An expression-controlled knob shows both input and resolved output. Offer an explicit undoable bake.
Example test. Animate gain in dB, add a per-note source, hide the group, restore the preset and release the note. The original curve must remain unchanged.

### 3. Save four different things separately

Keep a reusable preset, a project instance, a local preference and a disposable evaluation checkpoint distinct. A graph definition is a separate asset. [Group presets](https://natron.readthedocs.io/en/rb-2.6/guide/getstarted-environment-presets.html) [Settings](https://developer.sketch.com/plugins/javascript-api)
A preset holds typed values and optional explicitly included automation or routing. Offer Replace and Merge with a diff. Omitted fields retain values only under Merge.
An instance adds package digest, entry, schema, clock, dependency identities, automation and validated opaque bytes where necessary. Preserve an inert fallback independent of those bytes.
Preferences carry no document authority. A checkpoint is discardable and keyed by all inputs, implementation identity and coverage. Never put active leases into any record.
Make migrations pure and bounded. Dry-run all dependent tracks, expression links, macros and assets. Commit once or leave the source intact. [Identity mapping](https://steinbergmedia.github.io/vst3_dev_portal/pages/Tutorials/Guideline%2Bfor%2BVST3%2Breplacing%2BVST2.html)
Reject duplicated or colliding aliases. Round-trip unknown future state unopened. Verify old and new instances can coexist before permitting a destructive conversion.

### 4. Use semantic UI with a custom drawing surface

Choose host-rendered trees first. Let authors implement imperative interaction through bounded events and drawing commands inside named regions. Do not ship a general webview tier. [Cards](https://developers.google.com/workspace/add-ons/concepts/homepages) [Webview costs](https://code.visualstudio.com/api/extension-guides/webview)
Offer forms, trees, virtual lists, menus, split panes, canvases, inspectors, timeline and viewport overlays. Preserve native shortcuts, focus, IME, accessibility and paste policy.
Allow user-selected panel body replacement per workspace. Keep title, trust indicator, permission prompts, recovery and Restore Original with the host.
A custom surface declares hit regions, accessible roles and keyboard equivalents. Charge layout, drawing, text shaping and image resources separately. Reject unbounded paths and recursive layout.
Send logical coordinates plus scale and transform generation. Cancel captured gestures when a view closes or a mapping changes. No guest call on the paint thread. [UI responsiveness](https://plugins.jetbrains.com/docs/intellij/threading-model.html)
Fallback to a generic control when a designer fails. Test two views into one instance with independent scroll and draft state, including high zoom and keyboard-only use.

### 5. Permit custom shaders only after qualification

Ship graph kernels first. Reserve a later opt-in restricted compute profile for author-supplied shaders. Do not accept native GPU binaries, unrestricted shader source or a raw device. [Proposal](https://github.com/WebAssembly/wasi-webgpu) [Resource risk](https://www.w3.org/TR/webgpu/)
Use a portable source subset lowered by the host. Restrict bindings, dimensions, formats, workgroup size, access modes, control flow and scratch requirements. Prove or reject bounds.
Limit compiler resources and submitted work independently. Keep providers off the presentation queue. Treat device loss as a failed job with an invalidated cache.
Require a CPU reference and an explicit comparison policy for each admitted kernel. Check HDR, negative channels, alpha, borders, precision, scale, tiling and device recovery. [Backend variation](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/limitations_issues.html)
Do not offer custom GPU execution where a hung compilation or lost device cannot be recovered safely. Record target and tolerance in each result. Never substitute a different final silently.

### 6. Publish stable operations and quarantine proposals

Version the package grammar, wire ABI, family operation, numerical semantics and stored schema independently. Freeze stable behavior with fixtures. [Proposals](https://code.visualstudio.com/api/advanced-topics/using-proposed-api) [Extension changes](https://github.com/free-audio/clap/blob/main/ChangeLog.md)
Resolve each required operation against a tested compatible range. Negotiate optional features explicitly. Save the resolved semantic profile when a choice affects output.
Proposals require a development profile and exact revision. Block ordinary document saves that require a proposal. Promote only after two adapters pass the same family fixture.
Deprecate by shipping diagnostics, a migration preview and replacement fixtures. Remove execution only at an announced breaking boundary or a documented safety withdrawal.
Continue inert open and data preservation after execution support ends. Report the last qualified profile and affected instances. [Proxy behavior](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html)

### 7. Compose data and typed jobs through the host

Forbid direct plugin object access, dynamic imports from installed packages and discovery by display name. Prefer portable data interchange. [Remote boundary](https://code.visualstudio.com/api/advanced-topics/remote-extensions) [Nested dependencies](https://www.sidefx.com/docs/houdini/assets/install.html)
Where composition is necessary, bind an explicit typed input to a separately enabled producer. Record digest, schema, scope, consumer and allowed output. Never install dependencies automatically.
Require authorization for the flow itself. A producer's right to read private text cannot grant the consumer that right. Filter and validate the handoff at the host.
Resolve a bounded acyclic graph before execution. Reject hidden callbacks, re-entry, grant forwarding, cycles and unbounded fan-out. Cancel downstream jobs when an input is revoked.
Test a missing optional thumbnail provider and a mandatory mask provider separately. Only the latter blocks final output when the schema declares thumbnails irrelevant.

### 8. Keep one execution tier for quick and compiled Wasm plugins

Do not embed another scripting language now. Supply a one-file Rust template, cached build, recorded action recipes and data-only presets. [Recipes](https://natron.readthedocs.io/en/rb-2.6/devel/pyplug-writing.html) [Interpreter cost and rationale](https://www.figma.com/blog/an-update-on-plugin-security/)
Let a beginner select an operation, set typed inputs, preview it and export a reproducible recipe. Use an expression subset with bounded evaluation for formulas.
Promote a recipe to Rust when it needs iteration or custom computation. Preserve parameter IDs, tests and permission declarations.
A future language must compile to the same portable guest profile with the same refusal paths and debugger. Require evidence of recurring author tasks the simpler route cannot serve. [Embedding obligations](https://luau.org/sandbox/)
Native is a distinct, explicit, contained execution choice. Never use it as an automatic workaround for a slow build or unsupported Wasm operation.

### 9. Treat graphs as data with a scheduler

Use typed input and output sockets, stable node identities, promoted controls, optional subgraphs and declared purity. A node advertises formats, costs and demand rules. [Sockets](https://docs.blender.org/manual/en/5.3/interface/controls/nodes/groups.html) [Promotion](https://www.sidefx.com/docs/houdini/assets/asset_ui.html)
Topologically plan requested outputs. Resolve dimensions, units, colors and clocks before execution. Require visible conversion nodes for lossy changes.
Reject combinational cycles. Permit feedback only through a declared delay with initialization, bounded history, seek/reset semantics and a family-specific replay rule.
Key caches by graph identity, inputs, resolved parameters, target semantics and requested coverage. Track shared intermediates and release them after the final consumer. [Demand-driven processing](https://natron.readthedocs.io/en/rb-2.6/maintainers/overview.html)
Measure a diamond graph with two requested outputs. Verify shared computation, partial invalidation, an unreachable failed branch and a cycle hidden inside a nested asset.

### 10. Make batch execution a first-class host

Run the same resolver, profile, projection, scheduler, validation and publication route headlessly. Require explicit input bindings, consent profile, output slots and noninteractive defaults. [Procedure modes](https://developer.gimp.org/resource/about-plugins/) [GUI discrepancy](https://community.foundry.com/discuss/topic/156258/knobs-missing-in-nuke-non-gui)
A prompt in a headless job returns a structured missing-input refusal. A local development profile grants no additional access. Never invoke a panel to discover defaults.
Support inspect, dry-run, execute, cancel, resume where safe and machine-readable receipts. Separate validation, execution and publication failure. List every partial output.
For a batch, isolate input documents and independent destinations. Refuse unresolved final dependencies before publishing. Never retry an uncertain publication blindly.
Use the exact packed artifact in both modes. Compare normalized settings, resolved dependency graph and output, including a preset created in a closed panel.

### 11. Share a bounded common job across hosts

The useful common denominator is domain semantics. A package may expose several independently negotiated jobs. Do not claim complete parity based on successful loading.
- OFX shares clip, region and rendering vocabulary. Hosts can optimize spatial work differently. Test the same image with different request boundaries. [Regions](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html) [Implementation report](https://github.com/alexandremendoncaalvaro/CorridorKey-Runtime/blob/main/help/SUPPORT_MATRIX.md)
- CLAP shares event timing and processing roles while allowing optional editors and modulation. Test notes and automation with unequal block divisions. [CLAP](https://www.bitwig.com/stories/201/) [Host integration](https://github.com/DISTRHO/DPF/issues/383)
- LSP shares text positions, diagnostics and actions. Editors can present the same result differently. Test edits with different native position conventions. [Encoding](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/types/position.md) [Actions](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/codeAction.md)
These interfaces reduce what two hosts must agree on. That is a design explanation for portability. The sources do not establish market causality.
Prove a spatial effect in EffectCraft and FilmCraft, a text observer in WordCraft and DesignCraft, and a prepared audio processor in SoundCraft and LoopCraft.
Run one package digest per pair with no host-name switch. Compare normalized inputs, outputs and failure reasons. List every host-specific enhancement separately.

### 12. Put the validator before the polish tools

First ship a standalone validator, a fake host with deterministic inputs and an actual-host runner. Then add inspector, profiler and transactional reload. [Validation](https://github.com/free-audio/clap-validator/) [Acceptance tests](https://github.com/Tracktion/pluginval/releases)
The validator reopens the archive, resolves target offers, checks previous state, fuzzes lifecycle ordering and runs reference jobs. Fail on leaked resources after teardown.
Every fixture includes a broken implementation that must fail. A validator that accepts both is itself broken. Keep the oracle independent of the guest.
The inspector shows binding, missing feature, effective authority, input size, phase, trigger, last result and source span. Redact content and paths by default. [Profiling](https://code.visualstudio.com/updates/v1_28)
The profiler separates cold and warm costs, queue delay, host copies, guest work, device transfers, preview discards, peak memory, audio deadlines and UI stalls.
Reload only at a safe point after a checked migration. Preserve the last viable release. Test one new launch and one in-flight old job after every swap. [Unload constraints](https://plugins.jetbrains.com/docs/intellij/dynamic-plugins.html)

## D. Completeness checklist

Each box asks for an observable proof. A missing family may be explicitly unsupported. The Plugins window and CLI must agree on that result.

### Package, discovery and lifecycle

- [ ] The Rust toolkit builds a code-free recipe, a Wasm transform and a multi-entry package in clean environments. [Data and code](https://zed.dev/docs/extensions/developing-extensions?highlight=extens)
- [ ] Rebuild reproducibly. Inspect without guest execution. Reject duplicate members, traversal, oversized expansions, ambiguous keys and inconsistent exports. [Static metadata](https://code.visualstudio.com/api/references/extension-manifest)
- [ ] Explain support per entry, app, target and profile. A broken optional editor leaves a compatible evaluator usable. [Feature negotiation](https://lv2plug.in/ns/extensions/ui)
- [ ] Activate lazily. Deduplicate simultaneous starts. Exercise disable, re-enable, reload, uninstall, crash quarantine and safe open. [Triggers](https://code.visualstudio.com/api/references/activation-events) [Unload](https://plugins.jetbrains.com/docs/intellij/dynamic-plugins.html)
- [ ] Show effective grants, new requests, active jobs, dependencies, replacement panels, startup cost and repair choices in the Plugins window. [Trust](https://obsidian.md/help/Extending%2BObsidian/Plugin%2Bsecurity) [Cost](https://code.visualstudio.com/updates/v1_28)
- [ ] One user action restores original panels and disables failing entries without discarding inaccessible settings or instances. [Recovery](https://helpx.adobe.com/photoshop/desktop/troubleshoot/tool-feature-issues/troubleshoot-plug-in-issues-in-photoshop.html)

### Permission, isolation and resource accounting

- [ ] Classify reads, proposed edits, writes, file slots and crossings between documents separately. Deny undeclared calls and changed arguments. [Scoped requests](https://developer.chrome.com/docs/extensions/reference/api/permissions?hl=en)
- [ ] Verify no ambient filesystem, network, environment, shell, foreign UI, device or arbitrary host-command access. Test indirect calls too. [Imports](https://docs.wasmtime.dev/security.html)
- [ ] Bind authority to concrete app, entry, digest, invocation, projection and generation. Revoke during wait, preview, transfer and commit. [Capabilities](https://zed.dev/docs/extensions/capabilities)
- [ ] Reject malformed spans, stale handles, unauthorized data combinations, oversized replies and invalid numeric values before publication. [Memory boundary](https://extism.org/docs/concepts/memory/)
- [ ] Charge memory, CPU, wall time, copies, nested jobs, device resources, logs and pending requests separately. Cancel hung host-side operations. [Limit coverage](https://docs.wasmtime.dev/api/wasmtime/runtime/limits/trait.ResourceLimiter.html) [Interrupts](https://luau.org/sandbox/)
- [ ] Prove native worker containment per OS with denied ambient operations and forced loss. No automatic native escalation. [Process model](https://developer.apple.com/documentation/audiotoolbox/migrating-your-audio-unit-host-to-the-auv3-api?language=objc) [Authority](https://docs.wasmtime.dev/security.html)
- [ ] Validate saved configuration as untrusted input. A restored setting cannot reactivate a previously revoked grant. [Durable data](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle/)

### Editing, persistence and collaboration

- [ ] Reject stale selections and restore a cancelled preview. One accepted gesture creates one undo step, including nested edits. [Command grouping](https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/Commands_UM.htm)
- [ ] Save and restore stable parameter IDs, display mappings, expressions, curves, graph links, macros, opaque settings and resource references. [Automation](https://forums.steinberg.net/t/updating-parameter-ranges-and-automation-issue/201754)
- [ ] Distinguish preset Merge and Replace, an instance snapshot, document preferences, personal settings, private view state and cache. [Storage](https://developer.sketch.com/plugins/javascript-api) [Group state](https://natron.readthedocs.io/en/rb-2.6/guide/getstarted-environment-presets.html)
- [ ] Rename and reorder parameters. Migrate multiple old instances simultaneously. Refuse collisions and preserve unsupported data byte-for-byte. [IDs](https://ae-plugins.docsforadobe.dev/effect-details/changing-parameter-orders/)
- [ ] Save, reopen, duplicate, copy, move, relink and explicitly detach objects while a dependency is missing. Verify proxy limits. [Proxies](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html) [Transfer](https://www.zotero.org/support/kb/moving_documents_between_word_processors)
- [ ] Merge independent edits and surface same-field conflicts. Test offline collaboration with a peer lacking code or permission. [Shared state](https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedmap/)
- [ ] Record exact inputs, coverage and provenance for materialized output. Distinguish a valid bake from stale cached previews. [Editable filters](https://helpx.adobe.com/photoshop/desktop/effects-filters/smart-filters/apply-and-manage-smart-filters.html)

### User interface and accessibility

- [ ] Generate controls, groups, contextual menus, shortcuts and visibility rules from the saved schema. Detect cycles. [Interface](https://docs.blender.org/manual/en/5.3/interface/controls/nodes/groups.html)
- [ ] Exercise panel addition, user-selected replacement, detaching, multiple projections and restoring a layout with the plugin disabled. [Tool windows](https://plugins.jetbrains.com/docs/intellij/tool-windows.html)
- [ ] Preserve focus, scroll and drafts across resizing and valid reload. Verify keyboard, assistive technology, text composition, localization, theme and scaling. [View state](https://docs.unity3d.com/es/2018.4/Manual/UIE-ViewData.html)
- [ ] Validate custom drawings, hit regions and coordinate transforms. Cancel a drag after target deletion or capture loss. [Interacts](https://openfx.readthedocs.io/en/main/Reference/ofxInteracts.html)
- [ ] Bound large lists and redraw work. Ensure hidden panels, failed widgets and stalled guests cannot block host input. [Memory](https://code.visualstudio.com/api/extension-guides/webview) [Dispatch](https://plugins.jetbrains.com/docs/intellij/threading-model.html)
- [ ] Keep consent prompts, identity, publication decisions and recovery affordances outside replaceable content. [Permission UX](https://developer.chrome.com/docs/extensions/reference/api/permissions?hl=en)

### Images, video, geometry and graphs

- [ ] Negotiate clips, ports, channels, planes, color space, transfer, alpha, precision, resolution, aspect ratio, origin and stride. [Clip model](https://openfx.readthedocs.io/en/main/Reference/ofxClipPreferences.html)
- [ ] Compare full-frame and shuffled tiles with asymmetric halos, empty bounds, cropped sources, edge policy, transforms and masks. [Regions](https://openfx.readthedocs.io/en/main/Reference/ofxRendering.html)
- [ ] Plan temporal reads, transitions, frame rates, time remaps, seeks, preroll, missing handles and out-of-order preview completion. [Transitions](https://ppro-plugins.docsforadobe.dev/gpu-effects-transitions/gpu-effects-transitions/) [Planning](https://ae-plugins.docsforadobe.dev/smartfx/smartfx/)
- [ ] Verify final quality separately from adaptive preview. Run simultaneous frames and retire a failed sequence without leaking caches. [Preview](https://ae-plugins.docsforadobe.dev/ppro/basic-host-differences/) [Threads](https://ae-plugins.docsforadobe.dev/effect-details/multi-frame-rendering-in-ae/)
- [ ] Measure copies and GPU residency. Validate CPU parity, precision limits, compilation refusal, device loss, cancellation and recovery. [Backend limits](https://learn.foundry.com/nuke/content/comp_environment/blinkscript/limitations_issues.html)
- [ ] Test pressure strokes, path winding, geometry units, selection identity and proxy editing limits in their respective adapters. [Canvas](https://krita-artists.org/t/what-plugins-would-you-like-to-see/29075/19) [Entities](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html)
- [ ] Validate graph nesting, exposed controls, losses, fan-out, delayed feedback, cost bounds, intermediate sharing and dependency invalidation. [Promotion](https://www.sidefx.com/docs/houdini/assets/asset_ui.html) [Caching](https://natron.readthedocs.io/en/rb-2.6/maintainers/overview.html)
- [ ] Render a material subset and a multi-channel export without opening a designer. Verify output roles and partial errors. [Assets](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-graphs/publishing-substance-3d-asset-files-sbsar) [Export](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/api/substancepainter-package/export)

### Audio and deadlines

- [ ] Prepare rates, maximum frames, buses, layouts, sample format, sidechains, latency, tails and voice capacity before live execution. [Preparation](https://developer.apple.com/documentation/audiotoolbox/migrating-your-audio-unit-host-to-the-auv3-api?language=objc) [Voices](https://www.bitwig.com/userguide/latest/the_grid_devices/)
- [ ] Reblock the same timeline unevenly. Compare note events, tempo changes, transport jumps, automation and overlapping per-note modulation. [Note control](https://www.bitwig.com/stories/201/) [Blocks](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletProcessor/process)
- [ ] The device callback cannot wait on a guest, allocate, take a contended lock or call UI. Trace underruns and queue depth. [Roles](https://docs.rs/clack-host/latest/clack_host/host/index.html) [Deadlines](https://developer.chrome.com/blog/audio-worklet-design-pattern)
- [ ] Align dry and processed impulses. Test bypass, missing input, failed processor, silence for instruments, monitoring and offline tails. [Failure](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletNode/processorerror_event)
- [ ] Reload a preset during playback through an admitted safe transition. Verify no stale editor callback can update a retired unit. [Restore](https://lv2plug.in/c/html/group__state.html) [Flushing](https://github.com/DISTRHO/DPF/issues/383)

### Text, tables and document objects

- [ ] Map source positions through Unicode, multiple stories, revision markup, excluded spans and changed layout. Recheck evidence on acceptance. [Positions](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/types/position.md)
- [ ] Support diagnostics, lazy explanations, alternatives, dismissals, ignore scopes, fixes, batch review and conflicts without observer write authority. [Actions](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/codeAction.md)
- [ ] Preserve field identity and visible fallback through refresh, detach, copy, save and missing-provider reopen. [Citations](https://www.zotero.org/support/kb/existing_citations_not_detected)
- [ ] Bind formula IDs, typed arrays, blank and error distinctions, spills, dependency invalidation, pure caching, volatility and streaming cancellation. [Naming](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-naming) [Streams](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-web-reqs)
- [ ] Verify an old stream cannot deliver into its replacement. Never use the selected sheet as the implicit destination of a delayed write. [Races](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-web-reqs) [Targets](https://help.autodesk.com/cloudhelp/2027/ESP/OARX-DevGuide-Managed/files/GUID-A2CD7540-69C5-4085-BCE8-2A8ACE16BFDD.htm)

### Compatibility, execution and developer tools

- [ ] Test stable, deprecated, unknown optional and refused experimental interfaces against oldest and current hosts. Include downgraded readers. [Proposals](https://code.visualstudio.com/api/advanced-topics/using-proposed-api) [Settings](https://zed.dev/releases/preview?page=4)
- [ ] Bind typed dependencies locally. Detect cycles, missing children, conflicting requirements and producer revocation. Prevent authority transfer. [Dependencies](https://www.sidefx.com/docs/houdini/assets/install.html)
- [ ] Compare one artifact across two real hosts per shared family. Record host-specific omissions, tolerances and denied cases. [Host differences](https://ae-plugins.docsforadobe.dev/ppro/basic-host-differences/)
- [ ] Verify interactive and headless equivalence, cancellation and resumable checkpoints. Refuse missing required prompts in unattended jobs. [Headless case](https://community.foundry.com/discuss/topic/156258/knobs-missing-in-nuke-non-gui)
- [ ] Dry-run output scope, stage publication, report partial failures and reconcile an uncertain result without blind retry. [Export outcomes](https://experienceleague.adobe.com/en/docs/substance-3d-dev/painter-python/api/substancepainter-package/export)
- [ ] Provide examples, generated API docs, operation search, offer comparison, isolated development, source diagnostics and a compatibility diff. [Developer guide](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide)
- [ ] Benchmark direct host baseline, planned kernels, guest bulk work and contained native work on identical inputs. Include cold starts, peak memory and tail latency. [Setup](https://docs.wasmtime.dev/examples-fast-instantiation.html) [Measurement](https://shopify.dev/docs/apps/build/functions/optimize-instruction-counts)
- [ ] Expose redacted traces and a reproducible minimal fixture. Independently validate malformed packages, old presets, scheduling variations and shutdown. [Checks](https://github.com/free-audio/clap-validator/) [Regression tests](https://github.com/Tracktion/pluginval/releases)
- [ ] Require each output test to accept the reference and reject a deliberately broken result. Keep a release-specific report with exact input and artifact hashes. [Reference renders](https://github.com/Tracktion/pluginval/releases)
