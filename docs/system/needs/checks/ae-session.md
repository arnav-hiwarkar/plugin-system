# Independent check of After Effects session tools

12 December 2026 · Review of [the study](../ae-session.md) under [the spine](../../00-spine.md)

## 1 Verdict on the research file

Trust the inventory as a set of workflows. Nothing in this design is built.
The 28 sheets group products, editions and host workflows. They are not 28 independent market observations.
Of 65 product claims, 22 are wrong or unsupported and one is outdated. Most core workflows are recognizable.
The study's edit ranges are scenarios. They cannot set a production limit.
The biggest risk is creating a working property dependency. Registering a pure function solves only the arithmetic.
Two limb tools can still generate live paths. Neither has a proved controller binding or editable path bake.
A queue can hold settings and report status. The host still owns rendering and publication.
The study misses local staging, some marker reads, preset automation, command links and provider-specific grants.
Retain the proposed proofs, but test a copied rig, a failed export and a missing function before declaring coverage.
I downgraded nine sheets and retained 19 priorities for revision 2. See §§4–5.

## 2 Product facts checked

All sources were read on **12 December 2026**. The links use the source definitions in §7.
Locations are lines of `needs/ae-session.md`. A row tests one claim, including any necessary qualification.
Unsupported means the evidence I read does not establish that claim. It does not establish the opposite either.

| # | Lines | Claim tested | Verdict | What the page establishes | Source |
|---|---|---|---|---|---|
| 01 | 136–140 | Duik builds controls by auto-rigging an armature | Confirmed | Create bones, link art, auto-rig and adjust controllers. | [Rigging][s0] |
| 02 | 138 | Predefined bone names determine limb recognition | Unsupported | Bone structure guides rigging. Neither naming as the discriminator nor the matching rule is documented here. | [Rigging][s0] |
| 03 | 148 | Duik is GPL v3 | Confirmed | The product page lists that licence. | [Duik][s5] |
| 04 | 176–180 | RubberHose supports limb styles and a separate style clipboard | Confirmed | Styles include shape operators. Closing the panel clears the private clipboard. | [Styles][s11] |
| 05 | 178–179 | Bake and Unbake switch between live paths and frame keys | Confirmed | Bake disables live expressions. Unbake deletes path keys and restores live control. | [Power][s10] |
| 06 | 180 | RubberPins drives puppet pins | Confirmed | It binds pins on footage or precomps. Advanced pins also get rotation. | [Pins][s149] |
| 07 | 181, 201–202 | Renaming a layer outside the tool breaks the hose | Outdated | The vendor explicitly dates this restriction to older versions. Rename now organizes a group. | [Manage][s148] |
| 08 | 183–184 | Styles are reordered by dragging | Unsupported | The guide describes alphabetical order and renaming files and folders. | [Styles][s11] |
| 09 | 210–213 | Five consecutive poses drive a joystick | Confirmed | The center and four directions interpolate under a controller. | [Joysticks][s15] |
| 10 | 213–214 | Slider controls live on a null | Confirmed | Additional poses use expression sliders, which also allow negative weights. | [Manual pp. 6–7][s16] |
| 11 | 214 | All interpolatable properties bind | Wrong | The manual explicitly excepts custom property types. | [Manual p. 4][s16] |
| 12 | 214–215 | Bound paths store baked pose data | Unsupported | The manual gives a live mode from CC 2018 and an optional per-frame bake. It does not describe internal pose storage. | [Manual p. 5][s16] |
| 13 | 236–238 | Bound expressions necessarily read five original keys in place | Unsupported | Unbind restores extremes. That does not specify how live poses are stored or read. | [Manual pp. 4–5, 7][s16] |
| 14 | 243–246 | Limber builds limbs from drawn paths | Confirmed | Also supports raster art, puppet pins and tapered limbs. | [Limber][s20] |
| 15 | 245–246 | Limber has anti-pop, foreshortening and free kinematics | Confirmed | The listing separates IK, FK and FreeK. | [Limber][s20] |
| 16 | 271–274 | Flow ships 25 curves | Confirmed | The default library has 25 and accepts additions. | [Flow][s24] |
| 17 | 273–274 | Flow can apply curves as expressions | Confirmed | The listing also offers cubic Bézier copy and paste. | [Flow][s24] |
| 18 | 299–300 | The standalone EaseCopy UI is the single modifier button | Wrong | The product distinguishes its standalone controls from the one-button KBar integration. | [EaseCopy][s137], [KBar setup][s29] |
| 19 | 300–302 | EaseCopy transfers ease across types | Confirmed | It scales and can reverse velocity. Value paste requires matching types. Key counts must match or be a multiple. | [EaseCopy][s137] |
| 20 | 324–327 | Rift can independently shift keys, markers and layer endpoints | Confirmed | Source start is independently adjustable too. | [Rift][s138] |
| 21 | 353–360 | Motion Studio has reusable key patterns and linked colors | Confirmed | Re-Key saves patterns across projects. The suite advertises over 100 tools. | [Motion][s36] |
| 22 | 82, 355–356 | Two separately purchasable current products, including lifetime Motion 4 | Unsupported | The old product URL now leads to Studio. It cannot establish current separate sales or terms. | [Old listing][s35], [Studio][s36] |
| 23 | 382–384 | KBar buttons can target menus, extensions, scripts and shell commands | Confirmed | Effects, presets, expressions and scriptlets are also listed. | [KBar][s139] |
| 24 | 386–387 | Every user button has its own keyboard shortcut | Unsupported | Keyboard modifiers and button import/export do not prove arbitrary per-button global bindings. | [KBar][s139] |
| 25 | 411–414 | Expressionist loads, applies, toggles and clears expressions | Confirmed | Load uses the first property in list order, expressly different from click order. Toggle inverts each state. | [Editor][s45] |
| 26 | 411–414 | Expressionist offers inline errors and script execution | Confirmed | Execution is a separate scripting mode. | [Editor][s45] |
| 27 | 414–415 | iExpressions gives authors ready expressions with input UIs | Confirmed | Over 100 are advertised. The vendor also promises playback without an installed copy. | [Library][s143] |
| 28 | 441–445 | Ray can link or unlink fills and strokes to a palette | Confirmed | It also supports static coloring and extracting colors from a scene. | [Ray][s47] |
| 29 | 444–445 | Renames preserve links and every rig works without the panel | Unsupported | The feature list promises expression links but does not guarantee these cases. | [Ray][s47] |
| 30 | 469–472 | Explode separates shapes, merges layers and converts vector art | Confirmed | The listing offers all three. Selecting fills or strokes is a separate action. | [Explode][s50] |
| 31 | 496–501 | True Comp Duplicator copies nested comps | Confirmed | A repeated child is copied once. Version 3 explicitly offers expression updates, depth limits and footage duplication. | [Duplicate][s140] |
| 32 | 523–525 | Remove unused, consolidate and reduce are built in | Confirmed | Consolidation requires matching interpretation. Reduction can remove expressions to outside comps. | [Footage][s56] |
| 33 | 524–525 | Collect always copies every source | Wrong | The contents depend on selected collection options. The collected project can also include render control data. | [Collect][s114] |
| 34 | 552–556 | Animation Composer can preview and use compositions and sounds | Confirmed | The Pro listing covers project browsing, audio preview and video scrubbing. | [Composer Pro][s61] |
| 35 | 557 | Account activation permits two devices | Confirmed | This is the account-based licence on that listing. Do not generalize to every plan. | [Composer Pro §3.2][s61] |
| 36 | 554 | More than 6,000 paid items | Unsupported | The product material checked supplies no stable catalog count for this claim. | [Composer][s144], [Pro][s61] |
| 37 | 587–592 | Font Manager uses animated typeface packs | Confirmed | The vendor describes a library folder, registration and JSX-based typefaces. Ordinary font enumeration cannot substitute for those packs. | [FAQ][s150] |
| 38 | 591–592 | One composition per letter | Unsupported | A script-based glyph format is documented. The number of comps per character is not. | [FAQ][s150] |
| 39 | 615–619 | Overlord pushes Figma selections into native layers | Confirmed | Grouped shapes can become individual layers. Pull from the compositor is supported. | [Figma][s74] |
| 40 | 620–621 | The workstation must be online to activate | Wrong | The vendor offers offline unlocking with a mobile device. One user may use two machines. | [Overlord FAQ][s73] |
| 41 | 643–647 | AEUX rebuilds shape and text layers with optional precomps | Confirmed | The options also cover comp scaling and guide parents. | [AEUX][s79], [Options][s151] |
| 42 | 643–646 | JSON plus a local sibling image folder or archive is the file contract | Unsupported | The changelog documents a Figma route with image URLs and downloads. Local JSON is only a subset. | [AEUX history][s82] |
| 43 | 673–676 | Bodymovin exports JSON with images and a feature subset | Confirmed | PNGs as needed, gradients, partial trim paths and partial expression support. | [Bodymovin][s85] |
| 44 | 676 | Unsupported expressions have been automatically baked since 5.7.0 | Unsupported | The feature table says support is partial. It gives no blanket conversion guarantee. | [Bodymovin][s85] |
| 45 | 678–680 | Export makes no document edits | Unsupported | LottieFiles can save pending changes before reading the project from disk. The guide does not guarantee that neither exporter ever changes content. | [Export][s89] |
| 46 | 677–678 | LottieFiles supports local output and workspace upload | Confirmed | It supports multiple compositions and can also upload the source project. | [Export][s89] |
| 47 | 705–707 | AfterCodecs offers ProRes, H.264, H.265 and HAP | Confirmed | The listing includes After Effects. The vendor details x265 and container constraints. No speed or hardware guarantee follows. | [Listing][s93], [Formats][s145] |
| 48 | 708 | AfterCodecs marks output after frame 500 | Unsupported | The changelog describes a trial warning at the end of the queue. It does not establish a watermark after that frame. | [Changes][s93] |
| 49 | 733–736 | GifGun 2 supports batch, WebM, MP4 and preset files | Confirmed | The vendor also lists WebP and JSON presets. | [GifGun][s141] |
| 50 | 736–737 | GifGun adds then deletes a queue item | Unsupported | A one-click result does not establish private queue mutations or undo behavior. | [GifGun][s141] |
| 51 | 762–767 | Templater uses settings on dynamic layers and spreadsheet or JSON data | Confirmed | Scale, alignment, attachment and timing are documented. | [Setup][s100] |
| 52 | 766–769 | Templater renders a chosen data range | Confirmed | The user supplies footage and output folders, template settings and a row interval. | [Batch][s105] |
| 53 | 794–796 | Motion templates expose grouped properties, numbers and points | Confirmed | Source-linked controls, font options and comments are documented too. | [Templates][s106] |
| 54 | 822–825 | Automation Blocks supports loops, conditions, file and spreadsheet operations | Confirmed | It can also run menu actions and edit project items and layers. | [Blocks][s152] |
| 55 | 849–852 | BG Renderer renders while work continues and notifies other services | Confirmed | Background multiprocessing, progress and integrations are advertised. | [BG][s111] |
| 56 | 877–878 | pt_ImportSubtitles reads SRT and WebVTT and can add markers | Confirmed | The change history also describes timing fixes. | [Subtitles][s71] |
| 57 | 878–880 | The script must read a template layer | Wrong | It uses Character and Paragraph panel defaults. The sample layer may be deleted first. | [Subtitles][s71] |
| 58 | 877–880 | This script offers one layer per cue | Unsupported | Its instructions describe a single imported subtitle layer. They do not document the alternative mode. | [Subtitles][s71] |
| 59 | 903–908 | Frame.io V4 starts render and upload and maps comments to markers | Confirmed | Users configure and queue items in the host. Clicking a comment seeks. This does not prove reverse playhead sync. | [V4][s115] |
| 60 | 936–938 | Every assistant needs a remote model account or API key | Wrong | AE GPT supports a local Ollama service. Local IPC is still outside core authority. | [AE GPT][s118] |
| 61 | 68, 935–936 | Adobe first made the assistant beta public in September | Wrong | The product manager invited users to the beta on 6 August 2026. The later update announced credit charging from 6 November. | [Beta][s122] |
| 62 | 933–934 | Assistants can create layers and keys | Confirmed | AE GPT advertises both. Adobe separately describes action-by-action undo and script generation without execution. Request-level undo is a proposed improvement. | [AE GPT][s118], [Beta][s122] |
| 63 | 88–91 | UXP beta 27.1 and planned CEP changes | Confirmed | The November post gives December 2028 for default disablement and December 2029 for removal to begin. These are plans. | [Platform][s135] |
| 64 | 1076 | Expression controls can drive several properties from another layer | Confirmed | Adobe describes keyable controls on any layer and specialized controls saved with a preset. This establishes the use case, not a particular implementation cost. | [Controls][s153] |
| 65 | 1079 | One animation preset can capture multiple effects, keys and expressions | Confirmed | Adobe describes saving them together. Span fitting is a separate requirement. | [Presets][s146] |

**Tally** — 42 confirmed, 7 wrong, 15 unsupported and 1 outdated. This is a targeted sample.
It excludes edit counts, market rank, forecast dates beyond the named announcement and inferred costs of porting.
The verdict on LottieFiles concerns edits to content. An automatic save is still an important separate side effect.
I did not establish that a reduced feature set destroys a business, or that all five vendors use the same language.

### What can actually be counted

The public pages support relationships between inputs and outputs. None I read gives a trace of draft steps,
host calls, bytes, undo records or typical project sizes. I would keep the following as named test inputs only.

| Sheets | What is supported | What remains an estimate |
|---|---|---|
| 1–4 | Five poses for a joystick. The optional bake emits one key per path per work-area frame. RubberHose also bakes per frame. [Manual][s16], [Power][s10] | Duik's 25 layers, 40 effects and 150–300 expressions, hose and limb counts and 50–500 face bindings. A bake of 20 properties over 300 frames yields 6,000 samples only if every frame is kept. |
| 5–9 | Two facing ease sides per adjacent segment in the proposed implementation. EaseCopy requires compatible counts. Rift can act on several target classes. [EaseCopy][s137], [Rift][s138] | All run-size ranges. A single toolbar click can invoke anything its target allows. Tool count says nothing about edits. |
| 10–14 | Apply to a selection, split by shape, duplicate once per unique subcomp. [Editor][s45], [Explode][s50], [Duplicate][s140] | 100 properties, 300 links or groups, 200 comps and 5,000 moves are scenarios. Neither a shared child nor an expression rewrite is one call by definition. |
| 15–18 | Styles can contain several effects and keys. A converter can group or flatten. [Presets][s146], [Options][s151] | Per-preset operations, one comp per letter, 200 pushed layers, 1,000 imported layers and 4–8 steps each. |
| 19–21 | Output files, sometimes sidecars, and possibly a source save. [Bodymovin][s85], [Export][s89], [GifGun][s141] | 50,000 reads and temporary queue mutations. File count is independent of edit count. |
| 22–25 | A chosen range drives a batch. Blocks can iterate project items. [Batch][s105], [Blocks][s152] | Substitutions per row, 1,000 outputs, 60 exposed controls and 10,000 edits. Image sequences can produce many files per row. |
| 26–28 | Comments can appear as markers. Adobe describes separate undo for actions. [V4][s115], [Beta][s122] | Cues, comments and generated edits per run. Neither one key nor one layer per cue follows from the input format. |

## 3 Design citations checked

Line numbers use the reviewed design in `docs/system/`. The study is `R` below.
Each row rates one proposition, including negative claims. Quotes identify the relevant passage or signature.
Confirmed means a contract for that precise claim. Weak means narrower or incomplete. Wrong means wrong citation.
Missed means stronger or contrary evidence elsewhere. The rows also audit G-AES-01 through G-AES-24.

| # | R line or gap | Claim | Rating | Chapter and evidence |
|---|---|---|---|---|
| 01 | 158 | A command can make a rig in one transaction | Confirmed | `kinds.md:1311–1318` §2.7 “one undo step at most”. `document-api.md:515–525` §5 “An empty diff creates none.” |
| 02 | 162, 1016 | Layer and compensated parent edits | Confirmed | `document-api.md:647–659` §7.1 “LayerTarget”, including newly made targets. `apps/effectcraft.md:146–148` §3 “sets parents with compensation”. |
| 03 | 161, 1012 | Pure expression functions and 2 µs budget | Confirmed | `kinds.md:794–822` §2.4 “one call ≤ 2 µs”. A target, not a measurement. `sdk.md:1150–1152` §5.8 “no context, no host calls”. |
| 04 | 1010, 01 | Level 3 is the only write route | Wrong | `document-api.md:653,665–667` §7.1 “expression(&mut self, target: PropertyRef, expr: ExpressionPlan)” and “validated dependency plans”. A real declaration with an incomplete parameter. |
| 05 | 431, 01 | Level 3 expression write for rig bindings | Weak | `apps/effectcraft.md:192` §3 “host grammar and budget”. No grammar version, payload, target eligibility or binding construction. |
| 06 | 431, 1011, 01 | No specified text, status and diagnostic read | Confirmed | `apps/effectcraft.md:138` §3 “expression” is a field name. `document-api.md:159,179–183` §2 “only the allowed descriptor of a computation”. No diagnostic schema. |
| 07 | 1009, 01 | evaluate and at cover sampling with expressions | Weak | `document-api.md:643` §7.1 “evaluate” takes a curve. §2 lines 148–149,179–183 “at” samples a property. No explicit pre/post mode or error-bearing bake read. |
| 08 | 1073, 01 | Reference stability and evaluation dependencies | Missed | `persistence.md:428–430` §3 “stable placement and parameter IDs”. `apps/effectcraft.md:346–347,409` §§4,6 “declare all dependencies” and “Keep expression dependencies with the expression.” Native text rebinding remains open. |
| 09 | 1073, 01 | Expression error reporting beyond a guest read | Missed | `ui.md:254` §2.6 “row shows driven value and errors”. `persistence.md:614–617` §4 “errors travel through the dependency graph”. `document-api.md:406–408` §4 allows “App(TopicId)”. None is a guest read. |
| 10 | 1081, 09 | Vector 3 and the listed values form the author surface | Wrong | D51, `sdk.md:1145–1148` §5.8 “up to eight arguments” including “Point2”, “Time”, “Vec<f64>”. No Point3, path or matrix there. |
| 11 | 164, 233 | Saved samples or editable base on missing function | Confirmed | `persistence.md:519` §4 “Saved samples or a property evaluation error” for editing, “Rendition or block” for delivery. |
| 12 | 193, 204, 06 | Placement in Contents is speculative | Missed | `apps/effectcraft.md:73–74,341–342` §§2,4 “Contents, new path”, “insert vector generators into the live path arena”. Both kinds are explicitly hosted. |
| 13 | 196, 258 | Geometry inputs and bend handles | Confirmed | `kinds.md:577–580,1845,1851` §§2.3,3.2 “no path input” by default, “shape paths” by geometry extension and “overlay and drag code” by interact. |
| 14 | 199 | Generator falls back to original paths | Wrong | `kinds.md:564,582` §2.3 and `persistence.md:512–513` §4 distinguish effect from generator. Generator gets “bounds with a marker” if geometry is absent. |
| 15 | 199 | Expand gives reversible path-key bake | Weak | `persistence.md:812–820` §8 “Freeze retains the placement and its state for Thaw.” Bake replaces it. Neither specifies animated path keys. |
| 16 | 231 | Query directly filters on animated source | Weak | `document-api.md:149,159,321–333` §§2–3 “Animated(CurveId<T>)” is a source variant. “has” tests a named property. No projected keyed-property enumeration predicate. |
| 17 | 231, 1054 | Node data survives duplication | Confirmed | `persistence.md:895–909` §10 “64 KiB per value, 128 keys per namespace and owner”, “carry the bags”. No implicit function access to those bytes. |
| 18 | 262, 04 | Grouped generator parameters | Confirmed | `sdk.md:377,428` §4 “Nested groups by path” and “Collapsible group”. No independent placement on arbitrary layers. |
| 19 | 1015, 04 | Single native controls are guaranteed via effect.apply | Weak | `apps/effectcraft.md:189` §3 “resolve exact active binding” does not enumerate any control effect. Lines 137–138 describe groups, not creation of arbitrary schemas. |
| 20 | 289, 1005–6 | Selected keys, adjacency and facing ease patches | Confirmed | `document-api.md:663–665,1421–1436` §§7.1,16B “preserves all unmentioned fields” and “admitted adjacent key”. No authority over unselected neighbors. |
| 21 | 314 | Upsert alone preserves ease on a value edit | Weak | `document-api.md:649–650,664–665` §7.1 “Upsert” is distinct. Preservation is promised only for “An ease patch”. Read and resubmit the complete key if supported. |
| 22 | 290, 1041 | Curve and key graph widgets | Confirmed | `ui.md:460,465` §3.5 “keyed knots, handles” and “Edit(keys and tangents)”. Neither defines ease units. |
| 23 | 287 | preview@1 guarantees live panel drags | Weak | `kinds.md:1871` §3.2 “while its dialog is open”. `ui.md:896–897` §8 confirms commit or restore in a dialog. |
| 24 | 291 | Settings limits | Confirmed | `permissions.md:666–681` §6 “1,024 settings keys and 1 MiB per value”. Also 8 MiB per entry and no arbitrary document-derived bytes in general settings. |
| 25 | 319, 1047, 1091, 19 | Canvas loses host accessibility | Wrong | `ui.md:629,1021` §§4,11 “modifiers” and “every canvas hit has a unique AccessKit node”. Buttons list “activate” at line 398. Invocation modifiers exist in `document-api.md:1182` §9. |
| 26 | 340–347, 11 | Marker reads and family spans | Missed | `apps/effectcraft.md:149` §3 “reads layer spans and markers, trims, slips and precomposes”. `document-api.md:671,678–688` §7.2 maps spans and “trim”. Missing marker signature, slip and independent start edits. |
| 27 | 340 | Layer fields guarantee all span writes | Weak | `apps/effectcraft.md:136` §3 “start, in/out” plus `document-api.md:204–211` §2 “mode: Modes”. A field being listed does not guarantee writability. |
| 28 | 347, 1083 | Ordering beyond click chronology | Missed | `document-api.md:340` §3 “a host ordering”, §16B line 1421 “by curve then time”. Neither is click chronology. |
| 29 | 399 | Catalogue lists effects, presets and commands | Confirmed | `document-api.md:298–299` §2 “bound command, effect, transition and preset descriptors only”. Cannot “mint callable operations”. |
| 30 | 399, 08 | No runtime string dispatch | Confirmed | `document-api.md:1108–1117,1133–1135` §8 “Only Normal is eligible” and “No runtime string escape”. `permissions.md:974–985` §11 “declares the exact command” with intersected rights. |
| 31 | 400, 1049 | Menu is the only command affordance | Missed | `ui.md:401,507–508` §§3.3,3.7 “host destination: help page in package, entry, command” and “runs it through the host”. Link says open. `apps/effectcraft.md:594` §8 promises “trusted command buttons” without binding rules. |
| 32 | 397, 836, 08 | scripts@1 has no initial EC offer | Confirmed | `kinds.md:1874` §3.2 “GC, CA, CC, SC, LP”. `apps/effectcraft.md:509–510` §7 “Keep explicit user scripts separate from plugin authority”. Snippet insertion at line 116 is inert. |
| 33 | 432 | Code editor supports diagnostics and completion | Confirmed | `ui.md:424` §3.3 “diagnostics, folds” and “completion request”. No promise of host language diagnostics or multiple cursors. |
| 34 | 458, 465 | tx.link might bind color values | Wrong | `document-api.md:475` §5 requires “Prop<NodeId>” and “to: Target”. It assigns a node reference. `ui.md:222–223` §2.4 links paired controls by ratio or equality. Neither forwards a color across layers. |
| 35 | 485, 06 | Split can rely on cross-layer compensated moves | Weak | `document-api.md:470–473,636,737–751` §§5,7 “move_to”, “stable ids”, “fills and strokes”. No operator slots or preservation of appearance through a moved ancestor transform. |
| 36 | 513 | Copy one shared child and rewrite internal edges | Confirmed | `apps/effectcraft.md:156–159` §3 “Copy a shared child once”. `persistence.md:937–941` §11 “Rewrite typed references”. No proof about arbitrary names inside text. |
| 37 | 545, 17 | AssetInfo has no field list | Wrong | `document-api.md:1214–1217` §10 “name, media type, status, dimensions, clocks, duration and representations”. Neither use count nor digest is promised. |
| 38 | 547, 17 | Every source needs a separate pick | Wrong | `permissions.md:165–170,632–639` §§2,6 “list, read or create” through a filtered folder. No ambient access to unrelated originals. |
| 39 | 540 | Relink a picked asset | Confirmed | `document-api.md:1208–1210,1226–1229` §10 “expected: Digest”, “all affected uses at commit”. The old digest still needs a safe source. |
| 40 | 537–540, 689–691 | The listed permissions cover doc.checker | Wrong | `kinds.md:1078` §2.6 “document.read and document.propose”. `sdk.md:1424–1425` §5.11 “Propose<Op>”. Grants are entry-specific under D47. |
| 41 | 574, 15 | Host grid pages 100,000 items | Confirmed | `kinds.md:1130–1141` §2.6 “thumbnail(item, size)”, “typed drop” and a “100,000-item” conformance case. No guarantee about scanning an arbitrary folder. |
| 42 | 579, 07 | Preset automation already provided | Missed | `persistence.md:859–872` §9 “Automation is opt-in” and “destination selects the anchor time”. `permissions.md:508–510` §4 describes an apply-preset binding. No multi-target fit rule. |
| 43 | 1079, 07 | Package support for fragments | Missed | `kinds.md:1786` §2.13 “A document or fragment with typed slots”. `persistence.md:921–942` §11 “Translate times exactly” covers paste. Applying across existing layers still lacks a contract. |
| 44 | 580, 14 | Drag sources beyond the host browser | Missed | `ui.md:515–520` §3.8 “node.drag_source(Payload)” includes “asset(handle)”. Missing are admitted timeline and viewer targets, mapping and application. |
| 45 | 581, 15 | Folder grant expires and enumeration is capped | Confirmed | `permissions.md:575,633–636` §§5–6 “Current document session only”, “1,000 matching entries per enumeration”. Same aggregate cap if recursive. |
| 46 | 604, 22 | Styled text reads and edits | Confirmed | `document-api.md:763–769,776,784–785` §7.5 “map styled layer text”, “runs”, “style”. `apps/effectcraft.md:152,186` §3 “preserves untouched styles”. |
| 47 | 605, 1058, 22 | Picker is the whole font surface | Missed | `ui.md:203` §2.2 “Host font picker”. `kinds.md:2177,2260–2261` §7 and Open “asset.source may list fonts”, “outlines-only”. Neither enumerates installed faces. |
| 48 | 638, 10 | Each cross-app transfer needs confirmation | Confirmed | `document-api.md:1239–1253` §11 “Both apps confirm” and “Consume once”. Vector data is inert. No external or persistent channel. |
| 49 | 660, 892, 20 | Importer needs files and document.edit for the picked source and draft | Wrong | `kinds.md:1177–1181` §2.6 “Permissions. None” and “no reads outside the source”. `sdk.md:1394–1401` §5.11 supplies the reader and transaction. A separate panel drop or command has different grants. |
| 50 | 661 | Host can decode images | Confirmed | `compute.md:1001` §9 “decode_image(blob, page, rect)”. `sdk.md:1311` §5.10 “services()”. Neither gives access to adjacent files. |
| 51 | 663, 20 | Import page needs a new seam | Confirmed | `ui.md:773,785–790,1116` §§6,13 “+ needs a new seam”. `apps/effectcraft.md:84,495` §§2,7 already plan an importer. The page and provider are distinct. |
| 52 | 691, 1030 | Exporter receives a projection and staged sink | Confirmed | `kinds.md:1191–1208` §2.6 “a document projection”, “staged sink”, extra reads beyond projection require permission. The precise EC projection is unstated. |
| 53 | 700–701 | Job lane guarantees exporters 4,096 reads | Wrong | `engine.md:1176–1184` §10.2 “Provider” gets 64, “Job” 256 per unit. `sdk.md:1404–1410` §5.11 takes “ProviderCx”. Scheduling alone does not change shape. |
| 54 | 721, 728 | Native permission suffices for hardware encoders | Wrong | `native.md:31–35,560–563` §§1,6 “Direct driver access remains unavailable.” `sdk.md:1876` §6.6 lists host “encode_video” without a profile or speed guarantee. |
| 55 | 726, 24 | No combined A/V exporter source | Confirmed | `kinds.md:1191–1194,1226–1228` §2.6 “one of”, encoder “byte sink”. `adapter.md:426–436` §2.10 “rendered frames or samples”. No joint clock or track negotiation. |
| 56 | 726, 24 | Host side of mux handoff | Missed | `apps/effectcraft.md:327` §4 “refuse incomplete frames or sound before mux”. Missing is how plugin packets reach that mux. |
| 57 | 751, 05 | Queue add stages only | Confirmed | `apps/effectcraft.md:142,167,193` §3 “composition, range, module, status”, “Starting output is a separate host action”. Readable module does not imply a setter. |
| 58 | 1077, 05 | Existing completion and destination support | Missed | `apps/effectcraft.md:99,167` §§2–3 “queue notifications”, “binding to a broker resource”. `sdk.md:1624` §5.15 “Exported”. Missing progress, failure and receipt correlation. |
| 59 | 779, 1051 | File connector and offline snapshot | Confirmed | `kinds.md:1148–1158` §2.6 “EC template rows”, “revision and row keys”, “committed rows marked offline”. |
| 60 | 780, 1052 | Batches support headless runs with receipts | Confirmed | `kinds.md:1873` §3.2 “resume from checkpoint”, `document-api.md:1272–1275` §12 “One transaction per destination”. Not a render loop. |
| 61 | 815–818, 16 | Template consumption across apps | Weak | `apps/effectcraft.md:110,174–193,332` §§2–4 “composition templates” with no expose or publish command. `apps/filmcraft.md:91,610` names its own library, not a common renderer. |
| 62 | 839 | Block canvas and forms | Confirmed | `ui.md:466,898–902` §§3.5,8 “NodeGraph”, “cx.form”. Forms are typed. No interpreter or arbitrary new runtime form schema follows. |
| 63 | 1085, 13 | Background rendering unspecified even for the host | Missed | `apps/effectcraft.md:322–325,420,595–597` §§4,6,8 “watched and headless output”, “background offload”, “belong to the host”. No guest process management. |
| 64 | 920, 18 | Seek events outside the main viewer | Missed | `ui.md:387,463,467` §§3.2,3.5 “seek request” and “seek” events. No action moves the main viewer from a selected comment. |
| 65 | 924–927, 02 | Network, accounts and loopback off in core | Confirmed | `permissions.md:834–835,851–853,881–883,891–898,914–918` §9 “Unavailable”, “no unattended send”, “host owns sign-in”. Later limits include 256 KiB out, 2 MiB in and 15 s. |
| 66 | 948, 21 | Small inference models only through this service | Confirmed | `compute.md:1016–1023` §9 “128 MiB weights”. `kinds.md:1854` §3.2 “Raster kinds, text providers, job”. A panel needs an eligible sibling. |
| 67 | 947, 21 | EC offer for text.completion | Missed | `apps/effectcraft.md:79` §2 “text editing caret”. No expression-editor binding is given. |
| 68 | 1084, 12 | No specified entitlement state machine | Confirmed | `kinds.md:2174` §7 “start the host flow and read its result state”. No trial, offline or render-node semantics. |
| 69 | 1095, 23 | EC can use a standalone pointer tool | Confirmed | `apps/effectcraft.md:97` §2 “tool strip and options”. `kinds.md:1503–1508,1872` §§2.9,3.2 “host-snapped positions”, prompts first offered by “CC, SO, ST”. |
| 70 | 1075, 03 | Whether staging is local is unstated | Wrong | `document-api.md:501,1335–1338` §§5,14 “Stage edits locally and submit once.” `sdk.md:1966` §7.3 says the same. Chunks still use transport. |
| 71 | 1075, 03 | Command and draft caps | Confirmed | `permissions.md:1037–1051` §13 “1 s / 5 s”, “8 MiB draft / 128”, “1,000 steps”. `engine.md:1172–1174` §10.2 excludes user and app-queue waits. |
| 72 | 1075, 03 | Job handoff must be added | Missed | `sdk.md:1315,1577` §§5.10,5.14 “start_job” from a command or view. `kinds.md:1526–1530` §2.10 allows “one final transaction”. |
| 73 | 205, 1078, 06 | Animated path and string values already exist for parameters | Missed | `sdk.md:418,425,1933` §§4.2,7 “stepped”, “yes, by anchor id”, “Prop<String>”. `ui.md:202` §2.2 “hold”. A name property and an animated parameter do not promise a native timed geometry or source text edit. |
| 74 | 1153–4 | New compiled tools require a signed package | Wrong | `permissions.md:940–943` §10 “installs independently when supplied unsigned”. Identity and approval are separate. |
| 75 | 658 | The importer can sniff JSON for selection | Wrong | `kinds.md:1170–1173` §2.6 does say “sniff”. D51 makes `sdk.md:1394–1402,1460–1461` §5.11 authoritative. It says “without running it”. Parse after selection. |

**Tally** — 34 confirmed, 14 wrong citations, 10 weak and 17 missed provisions in 75 checks.

### A minimum expression round trip

These are proposed requirements. The current declaration at `document-api.md:653` does not define its plan.

1. Read each admitted property's authored source, grammar version, enabled state, input bindings and last diagnostic
   with its tick and revision. Distinguish never evaluated, unavailable and failed. Inspection alone runs nothing.
2. In a draft, bind a named input to a typed property, an authored curve or a new control. Declare clocks, offsets
   and allowed samples. Let a pose solver read its own underlying keys without a recursive read of its result.
   The host resolves bindings, checks scope, types, cycles and budgets, then applies the complete change once.
3. Use the host's saved link codec. A live NodeId “cannot be ... serialized into a placement”
   (`document-api.md:92–97` §2). Remap internal references on copy. Keep external ones explicit or unresolved.
4. The host evaluator gathers inputs. A registered function only computes on arguments. It cannot fetch the
   joystick's pose bag, look up a color by layer name or sample another time. Expose separate authored and
   evaluated range reads with per-sample errors. Define whether a missing function yielded fallback evidence.
5. Treat setting, clearing and enabling separately. Invalidate affected results after edits. Test a native palette
   reference without the panel, and a rig with a package solver missing. These cases have different dependencies.

### Cost and authority checks that change the findings

A write, a draft instruction, an undo record, a host call and a file are different units.

- `document-api.md:618–622` §7 says “A semantic edit encodes one typed DocOp”. Expanded effects, work and history
  still count. A call to `put` addresses one curve. Updating twenty curves through `put` needs twenty operations.
  Define whether the step meter counts lowered edits too. Never make arbitrarily large work cost one small step.
- `engine.md:1097–1101,1174` §§9.3,10.2 says “batch items counted one by one”. Eight batches of at most 64 scalar
  reads still cost 500 calls for 500 items. A projected query is different. At 128 rows per page, 500 admitted
  rows could take four calls if the bytes fit and the fields are projectable (`document-api.md:385–395` §3).
  An unprojected curve read per target breaks 128. A locally staged write per target does not establish that.
- For a 20 × 300 bake, 6,000 scalar time reads exceed even 4,096. The public signatures show no sampled range read.
  At 128 rows per page, 50,000 projected rows take at least 391 pages. Use continuation, not one 4,096-row drain.
  `permissions.md:1041–1050` §13 gives a Job 256 calls per unit, 4,096 total and ten minutes by default.
  Confirm what a long Provider gets before assigning any of those limits to it.
- 300 groups × 3–4 instructions is 900–1,200. Only the upper case necessarily crosses 1,000.
  25 layers + 40 effects + 300 expressions gives 365 nominal additions before parenting and shape details.
  Neither case proves a typical rig fails. At one step per operation, 800 × 3 cue edits, 1,000 × 4 layer edits
  and 5,000 moves fail. Chunking under one digest cannot bypass a total limit.
- Test the last accepted and first refused count, byte and call budgets separately. Inject a stale read, cancellation
  and a late failure. Expect the original selection, history and document on failure. A successful edit undoes once.
- `permissions.md:643–655` §6 caps reviewed writes at 100 files, 2 GiB each and 10 GiB per batch. A 1,000-file
  run needs at least ten such batches if admitted, more for sequences. A destination permits one publication.
  A folder grant cannot be reused as blanket overwrite authority. D26 keeps publication results separate from undo.
- Check authority per entry. A picked main file is no grant for siblings (`permissions.md:165–170` §2).
  Use a self-contained input or a separate reviewed import command. Even a selected layer does not admit every
  child or referenced property (`document-api.md:340–346,363` §3). A hidden use cannot be inferred from a zero count.
  Watchers need read coverage and, without UI, background approval (`permissions.md:118–120` §2).

## 4 Verdicts retested

B = Buildable, L = Buildable with a named loss, X = Blocked. Score the defining operation of each sheet.
L requires a useful working version of that operation. A mock panel, a static substitute for live linking or the
opposite side of a workflow does not qualify. I count each combined sheet once, preserving the study's denominator.
I score the local file route for AEUX and desktop row substitution for Templater, as the study does.
A specific edition can be blocked while another keeps the row at L. No grade claims runtime proof.

| §3 | Sheet | Was | Now | Counterexample or attempted rescue |
|---|---|---|---|---|
| 1 | Duik | L | X | Create a null and parent a bone, then move the controller on another frame. No plan binds its values to a live IK solve. Baked layers alone cannot auto-rig. |
| 2 | RubberHose | L | L | Drive two grouped, keyable point parameters with handles on a live generator. Separate controller layers, pin binding and reversible per-frame path keys are still missing. |
| 3 | Joysticks ’n Sliders | L | X | Drag one handle and update two unrelated existing properties in playback. A command can stamp values, but the function cannot read node data or install those live dependencies. |
| 4 | Limber | L | L | Compute a tapered limb from animated endpoints. A drawn path can seed it. Binding existing raster art and pins to the same rig fails. |
| 5 | Flow | B | L | Native side patches work. A custom speed curve on unequal-duration segments needs unit and influence conversion. Apply as Expression also fails. |
| 6 | EaseCopy | B | L | Copy native ease to a comparable segment. Reverse direction or change units and the velocity conversion is unspecified. Value-only paste must preserve all other key fields. |
| 7 | Rift | L | L | Rebuild a small key set or trim spans. Moving markers and retiming the same selected keys across collisions cannot be guaranteed. |
| 8 | Motion | L | L | Align, parent and edit keys locally. Reapply a linked color rig from a library or download a new Studio tool and the sheet fails. |
| 9 | KBar | L | L | Use a host menu reference and known effect commands. Bind a new foreign command plus arguments after install, then invoke it by button. No such general binding. |
| 10 | Expressionist and iExpressions | X | X | A snippet can be inserted and a pure function listed. Neither loads an existing property, inverts mixed enabled flags or reproduces its error. Library insertion alone is L at best. |
| 11 | Ray Dynamic Color | L | X | Extract and apply colors once. Change a swatch after disabling the panel. Neither a node edge nor a stored color creates a native reactive dependency. |
| 12 | Explode Shape Layers | L | L | Split simple paths into new layers. Move a nested gradient group under a different transform and preserve trim order. No appearance guarantee. |
| 13 | True Comp Duplicator | B | L | Shared child copying is specified. Duplicate to a depth limit and update a name-based expression without redirecting the original. No policy or reference map is exposed to do that. |
| 14 | Cleaners | L | L | Sort admitted items. Two identical byte streams with different interpretations must remain distinct. A filtered reference walk cannot prove safe deletion. |
| 15 | Animation Composer | L | L | Browse and drop local content or merge one preset. Stretch a saved multi-effect animation over two existing layers with different spans and reopen to edit it. Missing fit and binding rules. |
| 16 | Font tools | L | L | Patch styles on existing runs. A JSX typeface pack is not an installed font. It needs re-authored glyph assets and timing. |
| 17 | Overlord | X | X | A confirmed vector transfer between suite apps or a file import works. Neither reaches a running external editor with one push. |
| 18 | AEUX file route | L | L | Import a self-contained simple scene. A JSON reference to an adjacent or remote image is not a grant. Complex operators also lose fidelity. |
| 19 | Bodymovin and LottieFiles | L | L | Export simple keyed transforms and text without editing the project. Animated path operators, expression sampling, authenticated upload and reading the saved source file are separate losses. |
| 20 | AfterCodecs | L | L | Encode a bounded video-only stream in software. A synchronized audio track, a qualified hardware path and unattended licensing do not follow. |
| 21 | GifGun | L | L | A selected GIF exporter can produce a GIF. Repeat the last output from a panel without a new publication decision and the path stops at staging. |
| 22 | Templater and Bot | L | L | Local rows can drive text edits and replications. No bound row-to-render handoff restores the prior state. Unattended Bot remains X. |
| 23 | Template authoring | L | X | Install a finished template or inspect properties. Neither publishes a new editable template from the current selection. Consumption cannot rescue authoring. |
| 24 | Automation Blocks | L | X | A macro can replay a fixed list. Import an editable program with a condition and a loop over layers. The sheet requires an interpreter extension EC does not offer. |
| 25 | BG Renderer and RenderGarden | X | X | Prepare a local queue and observe export completion. No authority to schedule separate processes, partition the render or manage a farm. |
| 26 | Subtitles | B | L | Import a short file as separate styled layers and export admitted spans. A single source-text track with held changes and blank intervals lacks a timed text edit. |
| 27 | Frame.io | X | X | Import comments from a file as markers. This cannot upload queue results, continuously synchronize replies or seek from an arbitrary comment. |
| 28 | AI assistance | X | X | A local bounded model job or external automation client is useful. Neither provides the named services inside the panel. Ollama still needs a refused local-service connection. |

**Totals** — 4 B / 19 L / 5 X become **0 B / 18 L / 10 X**.
B → L 4, L → X 5, B → X 0, L → B 0, X → L 0, X → B 0. Nineteen rows are unchanged.

Keep these counts separate from the 36 inventory rows. EC074's pairwise ease task is narrower than the full product.
EC084 explicitly excludes upload. EC078 requires expression errors. EC087 requires rendering each row.
`apps/effectcraft.md:575–597` §8 estimates levels and partial substitutes. It cannot certify those workflows.
The proposed proofs at R1193–1194 skip the key output risk. The first five in `apps/effectcraft.md:599–615` exercise
output paths, but none installs an exporter or renders two distinct data rows through the same queue.

## 5 Gaps: confirmed, corrected, rejected, added

Numbers below abbreviate G-AES-01 through G-AES-24. Evidence is in §3, with extra citations where necessary.
Owner means a change to product behavior, author-facing capabilities, grants or caps, following
`needs/README.md:50`. Clarifying an existing rule or implementing an already specified seam needs no new decision.
Size is relative design and integration effort, not elapsed time. Do not promote a one-host operation prematurely
(D31). These dispositions assume one gate, no execution on open, no in-process native code and no network in core.

| Gap | Assessment and smallest useful correction | Boundary and owner |
|---|---|---|
| 01 | Real, incomplete. Define the existing plan, read result and dependency representation. Add clear and enable edits, qualified sampling and diagnostics. Reuse scoped invalidation before inventing a global topic. | D24 and D51. No execution to inspect. Yes for the public grammar and actions. |
| 02 | Real policy limit. Account handling is already designed. Bound streaming is mentioned at `permissions.md:877`, but no streamed guest transcript, large delivery or background sync is promised. | A standing send grant would conflict with §9. Keep disabled. Yes, later phase only. |
| 03 | Real for some inputs, overstated for others. Specify counters and projected reads, then test bounded range sampling and semantic bulk edits. Reject 20,000 steps and 64 MiB as unmeasured. | D48. No to clarifying accounting, yes to new operations or limits. |
| 04 | Real. Use a native, non-pixel-producing property group with stable field ids. Reuse parameter controls. Require no raster pass, not zero evaluation cost. | D43. No fake render effect or hidden executable payload. Yes. |
| 05 | Real but partial. Join existing queue status and export events to an immutable row, range, exporter, preset and host-approved destination. Host takes the start action and reports final receipts. | D19, D26. Reject a guest start right or raw path. Yes. |
| 06 | Real gap in the editable tree and timed geometry. Placement is already planned. Specify ordered child slots, local spaces, paint and operator semantics. Map existing parameter types to native tracks with reversible conversion. | D22, D54. Keep text and vector payloads in their families. Yes. |
| 07 | Narrow to applying one stored fragment across existing owners. Reuse template, preset lanes and paste remapping. Define fit, collision, merge and loss choices. | D24, D54. Preview is inert. No script in a preset. Yes. |
| 08 | Split launcher from script execution. Extend trusted command representations to buttons with stored validated arguments. A consented interpreter is independent. | `permissions.md:972–995` §11. Never recast guest dispatch as a human request. Yes. |
| 09 | Merge into 01 and 06. Keep pure functions. Explicit arguments are a useful restriction. Numeric arrays can carry matrix coefficients. No evidence requires a new matrix type. | D51. Specify safe geometry conversion before adding types. Yes for new types only. |
| 10 | Real. External pairing and internal transfer differ. Keep confirmed one-shot exchange and files. Even the future broker requires a named authenticated peer. | Removing either confirmation conflicts with spine §8. Yes for either expansion. |
| 11 | Mixed. Preserve identity on moves and define marker fields, edit modes, collision behavior and selected-key updates. Clarify ordering. Separate duplication policy from timing. | Use existing timeline mapping and typed edits. Yes for new operations. |
| 12 | Real for activation parity. Start with host entitlement status, expiry, offline behavior and render policy. An imported signature alone cannot count concurrent machines. | `kinds.md:2174` §7 reserves keys. Yes. No new verifier commitment yet. |
| 13 | Reject as a general new worker or launch kind. Host background paths already exist in the plan. Fold authorized submission and observation into 05. | Shell, service lifetime and farm orchestration stay host-only. Yes for new scheduling. |
| 14 | Merge with 07. Publish accepted asset targets and drop semantics. Reuse asset handles, preview and keyboard alternatives. No need for a generic command payload. | Revalidate scope at drop. No synthetic grant. Yes for new targets. |
| 15 | Real. Separate library discovery and media preview. Start with a picked bounded index and rechecked assets. A single index cannot authorize siblings. | Persistent folders exceed §6. Yes for grants, preview and quota changes. |
| 16 | Real. Define exposure of native properties, typed groups and slots, then validate dependencies and request a host template export. A Normal command alone cannot publish. | Raw export stays Core. Cross-host compatibility needs an explicit subset. Yes. |
| 17 | Partial. Expose scoped usage evidence and a relink revision token. Check interpretation and references in the host. Do not reveal hidden counts or raw source hashes by default. | `permissions.md:112–121` §2. Collection is a reviewed host action. Yes. |
| 18 | Real only for host transport. Specify an activated seek to a checked clock in the active view. Leave playback separate until a concrete caller requires it. | No time mutation from a watcher. Yes. |
| 19 | Partial. Reuse invocation modifiers and accessible alternate actions. Extend `kinds.md:1789` §2.13 “Shortcut sets by command id” with saved arguments. Host resolves conflicts. Merge with 08. | `ui.md:1036` §11 protects host chords. Yes for binding changes. |
| 20 | Existing work, not a new feature. Wire the planned import page and distinguish host import from panel file pick. | D36. No new decision. |
| 21 | Reject blanket exclusion. Local completion or a reviewed plan over declared commands fits. Named remote services and local model servers remain blocked. Fold into 02 and 10. | Keep host automation separate. No new decision for bounded local assistance. |
| 22 | Partial. Resolve scoped font availability and substitution before requesting installation or enumerating the entire system. Distinguish glyph libraries from font files. | Host activation only. Yes for enumeration, activation or bundled fonts. |
| 23 | Reject as a blocker. Use a standalone tool for placement. For a question within a running command, require the actual prompts offer. | D45 and D52. No new decision to document the existing split. |
| 24 | Real integration gap. Start with one host mux accepting compatible encoded tracks. Define time bases, channel mapping, drain, cancellation and partial failure. | D21 and D26. No direct hardware access or extra native privileges. Yes for a new source profile. |

### Additions the ranking missed

1. **Ease semantics.** R293–295 notices the units but omits them from the ranking. Specify speed dimensions,
   influence range, per-axis versus spatial velocity, hold keys, sign, zero displacement and local clock conversion.
   Try unequal durations and reversed direction. Preserve value and spatial tangents through an ease-only edit.
2. **Discover and bind targets inside one draft.** `document-api.md:501–507` §5 keeps reads on the original snapshot.
   Lines 647–653 accept a made layer as a parent, but a key needs a curve and an expression needs a property.
   Specify how to name a just-created control or curve through an earlier typed result without a second transaction.
   Include readable key and expression descriptors in the projection, with owner and scope checked for every input.
3. **Deformation pins.** The [pin manual][s149] distinguishes position and rotation and limits source types.
   `apps/effectcraft.md:134–142,174–193` §3 supplies masks and groups, no pin identity or deformation semantics.
   A path vertex is not a substitute. First expose existing pin targets only where the host can evaluate them.
4. **Output limits and identity.** Associate one captured composition and row with each job and destination.
   Otherwise a queued row can accidentally render the last edited state. Test cancel after file one, grant loss,
   stale edits and retry. Keep committed receipts and refuse a second write to consumed destinations.
5. **A permitted edit does not install a dependency.** A plain reference to a native property must remain useful
   with the authoring panel disabled. A package function requires its own binding and fallback. Report that difference
   at authoring, when copying a rig and at export. Never serialize a live handle inside expression text.

### Acceptance cases for the first host

- Build two controls and bind an IK expression in one draft. Reorder, rename, duplicate a nested comp and move
  one duplicate. Only its own driven path should change. Inspect text, input references, enabled state and diagnostics.
  Disable, clear and undo. Reject cycles, a missing target and undeclared samples before publishing.
- Compare an authored value and the evaluated result at the same tick. Bake a range containing a path topology change.
  Require an explicit discontinuity policy or refusal. Unbake must preserve unrelated keys. A missing function must
  show its saved evidence or error on reopen without any guest call. A stale fallback cannot silently ship.
- Apply a two-effect fragment to two spans, including one with existing keys and one locked. Show mapping and
  rounding, refuse the entire invalid change, unlock and retry. Check one undo, no overwritten unrelated fields and
  fresh identities after paste. No code should run merely because the asset was discovered.
- Use a trusted command button bound to a real exposed action. Change its signature or disable the target.
  Require an unavailable button. A generated click cannot invoke a privileged command, activate a grant or launch
  a process. A physical click still uses the host's normal review and confirmation path.

### Ranked gaps to keep

IDs below are review priorities. The original ids are included for reconciliation. Each row describes one missing
behavior. “Blocked” includes the named feature of a partially buildable product.

| Rank / original | Missing behavior | Products blocked | Smallest change | Owning chapter | Size | Owner |
|---|---|---|---|---|---|---|
| A01 · 01,09 | Author, inspect and sample a live expression safely | Duik, Joysticks, Ray, Expressionist, limb controllers, Flow | Finish ExpressionPlan, authored and evaluated reads, typed bindings, enable, clear, diagnostics and missing-function handling | document-api.md §7.1, sdk.md §5.8, apps/effectcraft.md §3 | Large | Yes |
| A02 · added,03 | Find and address existing and newly created keyed targets | Duik, Joysticks, Animation Composer, AEUX | Project sources and use typed draft-relative property and curve targets | document-api.md §§3,5,7 | Medium | Yes |
| A03 · 03 | Bound large reads and edits without losing one undo | Duik bake, Newton, subtitles, AEUX, cleaners, Bodymovin | Specify counters and Provider limits, add bounded sampled ranges and bulk edits where measured | document-api.md §§7,14, permissions.md §13, engine.md §10 | Medium | Yes |
| A04 · 06,09 | Preserve ordered shape contents and timed paths or text | RubberHose, Limber, Joysticks, Explode, Bodymovin, subtitles | Define child slots, transforms, animated path topology and held text changes | apps/effectcraft.md §3, document-api.md §§7.1,7.4,7.5 | Large | Yes |
| A05 · 04 | Key a reusable control group without a pixel pass | Duik, Joysticks, Limber, Templater, Ray | Add native property groups with stable fields and typed references | apps/effectcraft.md §§3,5, ui.md §2 | Medium | Yes |
| A06 · 05,13, added | Render the correct version and track every output | Templater, GifGun, queue managers, BG Renderer | Bind immutable rows, reviewed targets and presets to host jobs with correlated events and receipts | apps/effectcraft.md §§3–4, persistence.md §6, kinds.md §2.11 | Large | Yes |
| A07 · 11, added | Preserve key identity, velocity and marker timing | Flow, EaseCopy, Rift, Motion, TypeMonkey | Specify ease units and value patches, retime keys and markers with explicit collisions and selection | document-api.md §§7.1–7.2 | Medium | Yes |
| A08 · 07,14 | Apply a stored animation to existing layers | Animation Composer, Motion, RubberHose styles, AEJuice | Reuse template fragments with target, fit, merge, checked drops and loss report | persistence.md §§9,11, kinds.md §2.13, ui.md §3.8 | Medium | Yes |
| A09 · 08,19 | Bind a user button to a command and arguments | KBar, Motion Tools, EaseCopy integration | Extend trusted command destinations and keymap, validate identity and arguments on use | ui.md §§3,11, permissions.md §11 | Medium | Yes |
| A10 · 02,10,21 | Reach remote or paired external services | Frame.io, AE GPT, Overlord, Bot, online libraries | Keep off in core. Qualify narrowly reviewed host connectors separately for transfer, remote service and loopback | permissions.md §9, document-api.md §11 | Large | Yes |
| A11 · 08 | Execute user-authored branching programs | Automation Blocks, KBar scripts | Decide EC eligibility for scripts@1, preserve source review and gate checks | kinds.md §3.2, tooling.md §12, apps/effectcraft.md §7 | Large | Yes |
| A12 · 16 | Author a reusable template with typed exposed controls | Template authoring, RubberHose, Templater | Add exposure edits, dependency validation and host export | apps/effectcraft.md §3, kinds.md §2.13 | Medium | Yes |
| A13 · 24 | Write synchronized audio and video | AfterCodecs, GifGun video | Specify packet handoff and host mux profile with final drain | kinds.md §2.6, adapter.md §2.10 | Medium | Yes |
| A14 · 17,11 | Prove safe relink, deletion and graph copy | Cleaners, True Comp Duplicator, Ray | Add checked usage and relink evidence, copy policy and internal remap results | document-api.md §§2,5,10 | Medium | Yes |
| A15 · 15 | Browse large media libraries and preview clips | Animation Composer, Motion Bro, AEJuice | Page an approved index, add bounded audiovisual previews, decide durable access separately | permissions.md §6, kinds.md §2.6 | Medium | Yes |
| A16 · added | Drive existing deformation pins | RubberPins, Limber, Duik | Expose typed pin identity, space and properties where supported | apps/effectcraft.md §3 | Medium | Yes |
| A17 · 12 | Resolve offline and render-node entitlements | AfterCodecs, Studio, Composer | Define host-only entitlement results and missing, expired and offline policy | permissions.md, kinds.md §7 | Medium | Yes |
| A18 · 22 | Resolve available faces and missing fonts | Font styles, AEUX, Overlord | Add a scoped host resolver and explicit activation request | document-api.md §7.5, kinds.md §7 | Small | Yes |
| A19 · 18 | Seek the main viewer from a panel | Frame.io, subtitle editors | Add a scoped host seek on a real activation | ui.md §5, document-api.md §9 | Small | Yes |

## 6 Confirmed contradictions between chapters

### R1098–1121, in the reported order

| # | Finding | Evidence and resolution |
|---|---|---|
| 1 | Confirmed example/API conflict | `kinds.md:1332,1338` §2.7 requires “ShiftKeys” and “shift_keys”. `document-api.md:646–654` §7.1 has seven edits, no shift. Implement identity-preserving retime or change the example. |
| 2 | Coverage overclaim, not a direct contradiction | `kinds.md:1916,1972` §§4–5 calls K21 “Covered in hosts with an expression evaluator”. `apps/effectcraft.md:563` §8 names “app commands”. Those can coexist. `document-api.md:653,665–667` §7.1 lacks the plan shape. A solver is portable, a complete rig has no demonstrated portable route. |
| 3 | Not confirmed | `kinds.md:1916` §4 says only “follow-through”. It does not say ordinary layers. `kinds.md:775–779` §2.4, `sdk.md:1098–1108` §5.7 and `apps/effectcraft.md:343` §4 agree on units. Ordinary layer follow-through is outside this offer. |
| 4 | Confirmed, settled | `kinds.md:1320–1323,1872` §§2.7,3.2 says “Two question types are core”. `document-api.md:1079–1081` §8 and `sdk.md:1353–1356` §5.10 are incomplete. D45 and D52 require choice, node, text and number, plus point, distance and angle under prompts. `adapter.md:328–331` §2.7 agrees. |
| 5 | Confirmed, settled | D43 and `ui.md:253` §2.6 require “anim@1”. `kinds.md:1837–1881` §3.2 calls its 40 entries the “single complete list” but omits it. The expression action on UI line 254 has a different condition. |
| 6 | Confirmed wording conflict | `ui.md:693–695` §5.4, in the pointer-tool contract, says a command “can drive a tool”. `kinds.md:1507–1508` §2.9 says “not a plugin tool”. Resolve as a host pick per `adapter.md:328–334` §2.7. No EC prompts offer follows. |
| 7 | Missing handoff, not a contradiction | `kinds.md:1873` §3.2 names Templater. `apps/effectcraft.md:568` §8 explicitly says “host render per draft”. This fits “separate host action” in line 167 and `document-api.md:1274–1275` §12. A06 is the absent contract between those actions. |
| 8 | Already fixed, not a chapter conflict | `needs/README.md:42` points to Part 4. `research/requirements.md:1070,1271` really put the 40 in Part 4 and capabilities beyond the reference apps in Part 5. |

### Additional conflicts affecting these sheets

| # | Chapters | Consequence |
|---|---|---|
| 9 | `kinds.md:798–799` §2.4 includes “vector 2 and 3”. `sdk.md:1145–1146` §5.8 enumerates function types including Point2, no 3-vector. | D51 makes the SDK effective. Reconcile 3D solvers before promising typed 3D input. |
| 10 | `engine.md:922` §8.1 lists “f32 point pairs”. `kinds.md:554–555` §2.3 requires “f64 cubic contours”. | D22 and D54 require f64. Fix the transport before testing animated path equivalence. |
| 11 | `kinds.md:1560–1565,1584` §2.11 runs a hook “after open” and `sdk.md:1624` §5.15 names Opened. `persistence.md:623–625` §5 forbids a call “triggered by open”. `adapter.md:755` §4.1 explicitly includes hooks. | D24 and `00-spine.md:327–329` §9 win. Opening alone cannot schedule guest work, including delayed relinking. |
| 12 | `kinds.md:1210` §2.6 and `adapter.md:430–433` §2.10 require atomic group publication. `persistence.md:705–708` §6 permits partial manifest publication after a filesystem failure. | Define a required atomic backend or report individual outcomes. D26 separately forbids treating file publication and document undo as one commit. |
| 13 | `sdk.md:508–510` §4.6 says a preset “holds parameters only” and merges. `persistence.md:856–871` §9 also stores optional opaque state and supports Replace. `ui.md:261–263` §2.6 uses packaged JSON paths. | Reconcile payload and application modes. D54 fixes author TOML and packed .craftpreset, not merge behavior. |
| 14 | `document-api.md:298–299` §2 restricts the static catalog to four classes. `sdk.md:1466` §5.11 requests “CatalogueKind::Swatch”. | Agree on admitted classes. A palette query cannot infer document data from a static catalog. |
| 15 | `document-api.md:470–472` §5 takes CopyMode on duplicate and a parent and slot on move. `sdk.md:1957–1959` §7.3 lists “duplicate(id, place)” and “move_to(id, place)”. | D51 picks SDK spelling. Specify how the chosen placement conveys copy policy and destination, including shared children. |
| 16 | `sdk.md:2086` §7.8 offers clipboard “Text, image or a Data value”. `document-api.md:1253–1255` §11 initially allows only plain text. | Keep private style and ease clipboards in session memory. Gate other formats until offered. |
| 17 | `kinds.md:1792–1793` §2.13 makes macros typed recorded steps and snippets inert text. `tooling.md:1129–1134` §12 also treats a Rhai program as a macro. | Keep executable scripts distinct from recorded data. O4 defers the interpreter. No expansion of core authority. |
| 18 | `kinds.md:1226–1228,1259` §2.6 places codec and preview in compute. `sdk.md:1477–1491` §5.11 gives both ProviderCx, a session context under `sdk.md:1299–1305` §5.10. | Separate session setup from pure buffer work. Compute must have no host calls. |
| 19 | `sdk.md:656–657` §5 and `kinds.md:1852` §3.2 assume core compute passes. `00-spine.md:239–241` §5 and `native.md:552` §6 require the extension. | D39 wins. Check a fragment-only offer before relying on a compute shader. |
| 20 | `kinds.md:562,580` §2.3 offers nest@1 on both vector kinds. The exhaustive `kinds.md:1855` §3.2 row excludes them. | Internal registry conflict. Do not depend on nested vector processors for limb styles. |
| 21 | `kinds.md:1244,1261` §2.6 gives codec and preview no extensions. `kinds.md:1873` §3.2 offers batch@1 on “io.*”, while line 1816 names just importer and exporter among I/O kinds. | Internal registry conflict. Use explicit eligible kinds. |
| 22 | `kinds.md:1584` §2.11 registers two events on one hook. `sdk.md:1624–1626` §5.15 says “One entry listens to one event”. | D51 requires separate entries. Charge permissions to each. |
| 23 | `kinds.md:1170–1173` §2.6 requires an importer “sniff” method. `sdk.md:1394–1402,1459–1461` §5.11 uses manifest magic to choose “without running it”. | Follow D51. Allow an explicit file-type choice where several formats start with JSON. |
| 24 | `kinds.md:1149–1153` §2.6 requires connector “schema” and streamed “pull”. `sdk.md:184,560,1484` §§3.1,5,5.11 registers Library with “search” and “fetch” even for Rows. | D51 names the trait. Specify how authors deliver the typed row snapshot, revision and cancellation through it. |

Four of the eight reports are conflicts (1, 4, 5 and 6). Two additional conflicts are internal to the registry.
Do not count every omission as a conflict. In particular, an importer and its future options page can coexist.
An eight-span host-call ceiling can refine the 64-span outer call limit (`engine.md:1156` §10.1).
`sdk.md:2168–2169` §8.5 separates package storage from settings. `permissions.md:666–682` §6 specifies per-entry
settings and cache. Clarify storage scope and enforcement before persisting document-derived data.

## 7 Sources

Study last changed at `fa89e1f`. Design citations use paths relative to [the design](../../00-spine.md).
[Lead decisions](../../decisions.md) govern disagreements, especially D22, D24, D26, D43, D45 and D51–D54.
The [original brief](README.md) defines the checks. The [inventory](../../../redesign/apps/effectcraft.tsv)
describes narrower tasks than several vendor pages.

The linked sources in §2 are primary product pages, publisher listings, manuals and announcements.
All were read on 12 December 2026. No product code, installation or runtime test was used.
The Joysticks manual distinguishes versions. The AEUX history establishes a particular route, not its prevalence.
Where a separate vendor site was unavailable, I used the linked publisher listing or product guide.
I did not verify every edition, the archival date, exact host support, pricing or every announced release target.

[s0]: https://duik.org/guide/Angela/guide/rigging.html
[s5]: https://rxlaboratorio.org/rx-tool/duik/
[s11]: https://battleaxe.co/docs/rubberhose-styles
[s10]: https://battleaxe.co/docs/rubberhose-power
[s149]: https://battleaxe.co/rubberhose/docs/rubberpin
[s148]: https://battleaxe.co/rubberhose/docs/manage
[s15]: https://aescripts.com/joysticks-n-sliders/
[s16]: https://s3.amazonaws.com/appforest_uf/f1627806410631x811112555355082400/Joysticks_n_Sliders_instructions_v1.7.pdf
[s20]: https://aescripts.com/limber/
[s24]: https://aescripts.com/flow/
[s137]: https://aescripts.com/easecopy/
[s29]: https://aescripts.com/learn/easecopy-plus-kbar
[s138]: https://aescripts.com/rift/
[s36]: https://mtmograph.com/products/motion
[s35]: https://mtmograph.com/products/motion-4
[s139]: https://aescripts.com/kbar/
[s45]: https://supa.supply/expressionist/manual
[s143]: https://aescripts.com/iexpressions/
[s47]: https://aescripts.com/ray-dynamic-color/
[s50]: https://aescripts.com/explode-shape-layers/
[s140]: https://aescripts.com/true-comp-duplicator/
[s56]: https://helpx.adobe.com/after-effects/using/footage-items.html
[s114]: https://helpx.adobe.com/after-effects/using/automated-rendering-network-rendering.html
[s61]: https://aescripts.com/animation-composer-pro/
[s144]: https://misterhorse.com/animation-composer
[s150]: https://animography.net/pages/faq
[s74]: https://battleaxe.co/overlord/docs/figma
[s73]: https://www.battleaxe.co/overlord/
[s79]: https://google.github.io/AEUX/
[s151]: https://google.github.io/AEUX/ae-options.html
[s82]: https://google.github.io/AEUX/changelog.html
[s85]: https://aescripts.com/bodymovin/
[s89]: https://docs.lottiefiles.com/en/integrations/after-effects/06_export/exporting-compositions-as-lottie
[s93]: https://aescripts.com/aftercodecs/
[s145]: https://www.autokroma.com/AfterCodecs
[s141]: https://aescripts.com/gifgun/
[s100]: https://support.dataclay.com/templater/content/introduction/welcome/getting_started_with_templater.htm
[s105]: https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm
[s106]: https://helpx.adobe.com/after-effects/using/creating-motion-graphics-templates.html
[s152]: https://docs.mamoworld.com/automation-blocks/block-reference/overview/
[s111]: https://aescripts.com/bg-renderer/
[s71]: https://aescripts.com/pt_importsubtitles
[s115]: https://help.frame.io/en/articles/15291379-adobe-after-effects-frame-io-v4-panel-overview
[s118]: https://aescripts.com/ae-gpt/
[s122]: https://community.adobe.com/announcements-532/new-in-after-effects-beta-after-effects-ai-assistant-1635658
[s135]: https://blog.developer.adobe.com/en/publish/2026/11/uxp-plugin-support-comes-to-after-effects-public-beta-now-open
[s153]: https://helpx.adobe.com/after-effects/desktop/work-with-expressions/expression-controls/expression-controls.html
[s146]: https://helpx.adobe.com/after-effects/using/effects-animation-presets-overview.html
