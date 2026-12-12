# After Effects scripts and panels, operation by operation

12 December 2026

This is research for the design, not a plan of record. Nothing in the design is built.
See [the spine](../00-spine.md).

To edit a key safely, a panel must find its layer, walk its properties and recognise the value type.
Those are the widest gaps in the four [decisions][dec]. The [motion draft][draft] already goes further.
A miss means the four rows alone do not specify the operation.
The ranking measures how many of twelve example workflows would lose a required operation.

## 1. Operation census

I used the [session study](ae-session.md) for leads. Its [check](checks/ae-session.md) found seven wrong and
fifteen unsupported claims among 65. I checked public guides and tool descriptions again. The decisions address
[expressions](GAPS.md#t-15--expressions--l--large), [motion](GAPS.md#t-16--motion-document-family--l--large)
and [rendering](GAPS.md#t-17--render-queue-and-joined-picture-and-sound-output--l--large).
I also included the button, library and seek cases from [T-43](GAPS.md). All public links were read on 12 December 2026.

Each source link supports the adjacent operation or the workflow behind it.
The [scripting][community] and [expression][language] references are community documentation.
Adobe help describes editor behaviour too. A product feature establishes a user outcome.
It cannot establish which private calls the author made. Open-source evidence includes the public
instructions for [Project Organizer][org], [AEUX][aeuxgit], [Bodymovin][bodygit] and [nexrender][nex].
I used descriptions and operating instructions only.

- **Classes** use the letters below. Capitals mark requirements for the scenarios in §2. Lowercase marks other uses.
  One class may need only the read side. These mappings, frequencies, identity needs and failure cases are my analysis.
- **Rate** is logical work per user action. Item includes a file, a composition, a queue row or its output.
  Layer includes its properties and groups. Frame includes a requested time sample. Batching can reduce calls.
- **Access** describes what the caller does. Write includes requesting an action. Read includes receiving an event.
- **ID** means the target must be recognisable across undo and reload for a saved link, revisit or reconciliation.
  No means a fresh snapshot or a value suffices. Neither answer promises that the reference product supplies an ID.
  For example, [items][item] and [layers][layer] survive reopen but acquire new identities on project import.
- **Expr** means a runtime expression operation. **Host** means an editor or service workflow.
  **Derived** means a sequence of documented operations. **Need** marks an inferred contract.
  Direct access remains unverified wherever the evidence shows only a host workflow.
- **Decision** checks [D57 and D70–D72][dec] only. A number names the supporting row. Part names what remains open.
  A generic list write does not establish a particular writable field. A key field alone does not establish selection,
  validation or a query. The full comparison and ranking are in §4.

| R | E | S | T | L | P | D | Q | I | H | B | C |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Rig | Ease | Shape | Type | Layers | Project | Data | Render | Interchange | Tracking | Library | Colour |

Of 234 operations, the four decisions cover 26, cover 37 in part and miss 171.
See [the ranking](#full-misses-by-class-count).

| ID | Capability and evidence | Classes | Per action | Access | Stable ID | [Decision][dec] |
|---|---|---|---|---|---|---|
| P01 | **Project and items** · Find the active project, item and project selection. [project][proj] | L P D Q I B C r e s t h | Once | Read | No | Miss |
| P02 | Enumerate the project tree with item kinds, parent folders and persistent item identities. [project][proj] [item][item] [folder][folder] | L P D Q I B C r s t h | Per item | Read | Yes | Miss |
| P03 | Create a folder under a chosen parent. [creation][new] [item][item] | P d i b | Per item | Write | Yes | Miss |
| P04 | Move an item into a folder. [item][item] | P d i b | Per item | Both | Yes | Miss |
| P05 | Read or change item names, comments and label colours. [item][item] | P l d i b c | Per item | Both | No | Miss |
| P06 | Select or deselect project items. [item][item] | l p b | Per item | Both | No | Miss |
| P07 | Inspect the media path and detect missing media. [media][av] [footage][foot] | P I B d | Per item | Read | Yes | Miss |
| P08 | Inspect dimensions, pixel aspect, frame rate, duration and available streams. [media][av] | P I B d q | Per item | Read | No | Miss |
| P09 | Import a file or numbered sequence with chosen import options. [project][proj] [imports][imports] | P D I B | Per item | Write | Yes | Miss |
| P10 | Bring a project in as a source of reusable items. [project][proj] [imports][imports] [Composer][pro] | B d i | Per item | Write | Yes | Miss |
| P11 | Create a placeholder with dimensions, frame rate and length. [project][proj] | p b | Per item | Write | Yes | Miss |
| P12 | Inspect, set or clear a file or sequence proxy. [media][av] | P d b | Per item | Both | Yes | Miss |
| P13 | Read or change whether a proxy is in use. [media][av] | P d q b | Per item | Both | Yes | Miss |
| P14 | Relink a media item to another file. [footage][foot] | P D b | Per item | Write | Yes | Covered D71 |
| P15 | Replace a sequence and specify its ordering. [footage][foot] | P d b | Per item | Write | Yes | Part D71 · sequence options |
| P16 | Inspect or change alpha handling, inversion and premultiplication colour. [source][src] | P d i b | Per item | Both | No | Miss |
| P17 | Read native rate and set a conformed playback rate. [source][src] | P d i b | Per item | Both | No | Miss |
| P18 | Interpret fields, pulldown and loop count where supported. [source][src] | P i b | Per item | Both | No | Miss |
| P19 | Find which compositions use a source. [media][av] | P l d i | Per item | Read | Yes | Miss |
| P20 | Remove an item or a folder and its contents. [item][item] | P | Per item | Write | Yes | Miss |
| P21 | Remove unused footage. [project][proj] [cleanup][cleanup] | P | Once | Write | No | Miss |
| P22 | Consolidate equivalent footage subject to interpretation. [project][proj] [cleanup][cleanup] | P | Once | Write | No | Miss |
| P23 | Reduce a copy to chosen compositions and their dependencies. [project][proj] [cleanup][cleanup] | P | Once | Write | No | Miss |
| P24 | Host • Collect chosen sources, proxies and a project copy in a folder. [collection][deliver] | P q | Once | Write | No | Miss |
| P25 | Save a project to a selected file. [project][proj] | P D Q i b | Per item | Write | No | Miss |
| P26 | Open or close a project with a save policy. [application][app] [project][proj] | D Q p b | Per item | Write | No | Miss |
| P27 | Inspect or set working colour space, depth and linear blending. [project][proj] | I C d q | Once | Both | No | Miss |
| P28 | Read the project revision before acting on a previous scan. [project][proj] | p d i | Once | Read | No | Miss |
| P29 | Need • Page through many project items as plain values. [project][proj] | p d q i b c | Per item | Read | No | Covered D57 |
| C01 | **Compositions** · Create a composition with specified dimensions, duration and clock. [creation][new] | T D I s b | Per item | Write | Yes | Miss |
| C02 | Read or set size, pixel aspect, duration and frame rate. [media][av] [composition][comp] | T D Q I s h b | Per item | Both | No | Miss |
| C03 | Map display start to frame or time and inspect drop-frame display. [composition][comp] | D Q I e t h | Per item | Both | No | Miss |
| C04 | Inspect or set work area start and duration. [composition][comp] | Q e t d i h | Per item | Both | No | Miss |
| C05 | Choose a renderer and resolution factor. [composition][comp] | q i | Per item | Both | No | Miss |
| C06 | Read or set the background colour. [composition][comp] | q i c | Per item | Both | No | Miss |
| C07 | Configure motion blur, shutter angle and phase, sampling and frame blending. [composition][comp] | q i h | Per item | Both | No | Miss |
| C08 | Control whether nested compositions retain frame rate and resolution. [composition][comp] | I d q h | Per item | Both | No | Miss |
| C09 | Insert a composition as a layer of another. [stack][stack] [media layer][video] | D I H B r l | Per layer | Write | Yes | Miss |
| C10 | Collapse selected layers into a nested composition with an attribute placement policy. [stack][stack] | H s t l i b | Once | Write | Yes | Miss |
| C11 | Duplicate just one composition with the same layers. [composition][comp] | l d i b | Per item | Write | Yes | Miss |
| C12 | Need • Deep-copy a hierarchy and return the old-to-new identity map. [copies][dup] | D r l p b | Per item | Write | Yes | Covered D71 |
| C13 | Preserve repeated child references and optionally redirect expressions in copies. [copies][dup] | D r l p b | Per item | Write | Yes | Part D71 · sharing and expression policy |
| C14 | Read composition and layer markers by time, including comments and duration. [composition][comp] [layer][layer] [markers][mark] [values][prop] | E T Q I d h | Per key | Read | Yes | Part D71 · owner and fields |
| C15 | Insert or update a timed marker with label, comment and cue metadata. [markers][mark] [values][prop] | I e t d q | Per key | Write | Yes | Part D71 · fields and edit modes |
| C16 | Move or delete a marker while preserving other markers. Derived • Rebuild from timed values. [markers][mark] [values][prop] [Rift][rift] | E t q i | Per key | Write | Yes | Part D71 · move and collision rules |
| C17 | Mark a duration as protected on a composition. [markers][mark] | t d | Per key | Both | Yes | Part D71 · protected range |
| C18 | List, add, reposition and remove layout guides by axis and position. [item][item] [layer][layer] | s t l h | Per item | Both | No | Miss |
| C19 | Read or seek the current time in a composition. [media][av] | R E S T H B l d i | Once | Both | No | Miss |
| C20 | Open a composition in a viewer. [composition][comp] | r t l h b | Once | Write | No | Miss |
| L01 | **Layers** · Walk a composition in stack order, distinguishing layer kinds and identities. [composition][comp] [layer][layer] [media layer][video] [stack][stack] | R E S T L P D I H B C q | Per layer | Read | Yes | Miss |
| L02 | Follow a layer to its source item, including a nested composition. [media layer][video] | P D I H B r s l | Per layer | Read | Yes | Miss |
| L03 | Replace the source of one layer and choose whether to repair expressions. [media layer][video] | D H B l p i | Per layer | Write | Yes | Miss |
| L04 | Insert a footage layer. [stack][stack] | D I B l p h | Per layer | Write | Yes | Miss |
| L05 | Create a non-rendering transform parent. [stack][stack] | R s t i h b | Per layer | Write | Yes | Miss |
| L06 | Create a solid of a specified colour and size. [stack][stack] | t i b c | Per layer | Write | Yes | Miss |
| L07 | Set a layer to process the stack beneath it or act as a guide. [media layer][video] | I B s t h c | Per layer | Both | No | Miss |
| L08 | Duplicate a layer or copy it into a different composition. [layer][layer] | S L I r t b | Per layer | Write | Yes | Miss |
| L09 | Delete a layer. [layer][layer] | S L r t b | Per layer | Write | Yes | Miss |
| L10 | Place a layer before or after another or at a stack end. [layer][layer] | S L I B r t h | Per layer | Write | Yes | Miss |
| L11 | Read or change layer names, comments and label colours. [layer][layer] [properties][base] | R S T L D I B p h c | Per layer | Both | Yes | Miss |
| L12 | Read, assign or clear a parent while compensating transforms to keep the pose. [layer][layer] | R S T L I H B d | Per layer | Both | Yes | Miss |
| L13 | Assign a parent while retaining local transform values. [layer][layer] | R i h | Per layer | Write | Yes | Miss |
| L14 | Read or set anchor, position, scale, orientation, rotation and opacity. [channels][avtree] [values][prop] | R S T L D I H B e c | Per layer | Both | Yes | Miss |
| L15 | Convert a point between layer and composition coordinates. [media layer][video] | R S T L I H d b | Per frame | Read | No | Miss |
| L16 | Expr • Transform points and direction vectors through world space at a time. [space][space] | R H s t i | Per frame | Read | No | Miss |
| L17 | Measure text or shape bounds at a time, optionally including shape extents. [media layer][video] | S T D I r h | Per frame | Read | No | Miss |
| L18 | Inspect or change visibility, solo, lock and timeline hiding switches. [layer][layer] [properties][base] [composition][comp] | L I r s t h b | Per layer | Both | No | Miss |
| L19 | Set motion blur, frame blending, quality and continuous transformation switches. [media layer][video] | q i h b | Per layer | Both | No | Miss |
| L20 | Read or trim layer in and out times. [layer][layer] | R E T L D I H B q | Per layer | Both | No | Miss |
| L21 | Read or move the source start independently of trims. [layer][layer] [Rift][rift] | E T L D I H B r | Per layer | Both | No | Miss |
| L22 | Read or set playback stretch including reverse playback. [layer][layer] [timing][remap] | D I e t h b | Per layer | Both | No | Miss |
| L23 | Check and enable time remapping, then address the source-time curve. [media layer][video] [channels][avtree] [timing][remap] | D I e h b | Per layer | Both | Yes | Miss |
| L24 | Find both sides of a matte relationship. Assign, change type or detach it independently of order. [media layer][video] | L I B r s h | Per layer | Both | Yes | Miss |
| L25 | Read or set a blending mode and transparency preservation. [media layer][video] | S I h b c | Per layer | Both | No | Miss |
| L26 | Access existing style groups and edit such values as shadow colour and opacity. [media layer][video] [styles][styles] [values][prop] | C s i b | Per layer | Both | Yes | Miss |
| L27 | Host • Add or remove a layer style. Direct creation by script unverified. [style][style] | s i b c | Per layer | Write | Yes | Miss |
| L28 | Apply a saved animation fragment to explicit existing targets with remapping. Need • Avoid ambient selection. [layer][layer] [presets][fx] | B r t i | Per layer | Write | Yes | Covered D71 |
| L29 | Host • Save selected animated properties as a reusable preset. [presets][fx] | e t b | Once | Write | No | Miss |
| L30 | Choose whether a layer orients itself along motion or toward the camera. [layer][layer] | R l i h | Per layer | Both | No | Miss |
| V01 | **Properties** · Walk fixed groups and ordered children, including parents, depth and position. [properties][base] [group][group] | R E S T L D I H B C p | Per layer | Read | Yes | Miss |
| V02 | Look up by stable, language-independent property kind separately from the editable display name. [properties][base] [group][group] | R E S T D I H B C l p | Per layer | Read | Yes | Miss |
| V03 | Test whether a group accepts a given new child. [group][group] | R S T D I H B C | Per layer | Read | No | Miss |
| V04 | Insert a supported child and obtain the new child's identity. [group][group] [properties][base] | R S T D I H B C | Per layer | Write | Yes | Miss |
| V05 | Duplicate, reorder or remove children of an editable group. [properties][base] | S I B C r t h | Per layer | Write | Yes | Miss |
| V06 | Rename an eligible child without changing its kind. [properties][base] | R B C s t i h | Per layer | Both | Yes | Miss |
| V07 | Read value type, dimensionality, units, limits and animation eligibility. [values][prop] | R E S T D I H B C | Per layer | Read | No | Miss |
| V08 | Read and set a typed static value. Detect a keyed target first. [values][prop] | R E S T D I H B C | Per layer | Both | Yes | Miss |
| V09 | Test activation and switch an eligible property group on or off. [properties][base] | R S I B C t h | Per layer | Both | No | Miss |
| V10 | Capture selected layers and properties. Need • Specify the returned order. [composition][comp] [layer][layer] [editor][editor] | R E S T L H B C d i | Once | Read | No | Miss |
| V11 | Select or deselect a layer or property. [properties][base] [layer][layer] | E S L C r t h b | Per layer | Write | No | Miss |
| V12 | Separate dimensions or rejoin them and locate the individual curves. [values][prop] | R E I H s t | Per layer | Both | Yes | Miss |
| V13 | Resolve a layer or mask reference stored as a property value. [values][prop] | R H C e d i b | Per layer | Both | Yes | Miss |
| V14 | Set a list of values in one edit. Need • Batch a repeated change. [values][prop] [ColorSwap][grade] | r e s t d i h b c | Once | Write | No | Covered D57 |
| V15 | Bind an expression to a property just made in the same edit. Need • Construct a live control. [controls][ctrl] [scripts][extra] | R D H B C e t | Per layer | Write | Yes | Covered D70 |
| V16 | Key a child just created by a switch or group insertion in the same edit. [group][group] [timing][remap] [values][prop] | R S T D I H B | Per layer | Write | Yes | Part D70/D71 · new key targets |
| V17 | Need • Reacquire a pre-existing child after a sibling is added, moved or removed. [properties][base] [group][group] | R S T D I H B C e | Per layer | Read | Yes | Miss |
| K01 | **Keys** · Enumerate keys on a curve and read each time and value. [values][prop] | R E S T L D I H B C | Per key | Read | Yes | Part D71 · enumeration |
| K02 | Locate the closest key to a time and inspect its neighbours. [values][prop] | E r i h | Per key | Read | No | Miss |
| K03 | Read which keys are selected. [values][prop] | E r s t i b | Per key | Read | No | Miss |
| K04 | Set or clear individual key selection. [values][prop] | E r i | Per key | Write | No | Miss |
| K05 | Insert or set timed values in a list. [values][prop] | R E S T D I H B C | Per key | Write | Yes | Covered D57/D71 |
| K06 | Change a key value in place without replacing its other attributes. [values][prop] | R E I H B C s t | Per key | Write | Yes | Part D71 · overwrite rules |
| K07 | Shift key times in a batch. Derived • Retain complete key records. [Rift][rift] [values][prop] | E r t i h b | Per key | Write | Yes | Covered D57/D71 |
| K08 | Scale key times in a batch. Derived • Recompute times about a pivot. [values][prop] | E t d i b | Per key | Write | Yes | Covered D71 |
| K09 | Delete specific keys. [values][prop] [baking][hose] | R E H s t i b | Per key | Write | Yes | Covered D71 |
| K10 | Test and set incoming and outgoing interpolation separately, including linear, curved and hold. [values][prop] | E T I B r s h | Per key | Both | Yes | Part D71 · two sides and validity |
| K11 | Read and set incoming and outgoing temporal ease with speed and influence. [values][prop] [ease][ease] | E I B r t | Per key | Both | Yes | Part D71 · speed and influence by dimension |
| K12 | Read or change automatic temporal smoothing and continuity independently. [values][prop] | E I b | Per key | Both | Yes | Miss |
| K13 | Read or set incoming and outgoing spatial tangent vectors. [values][prop] | R E I s h b | Per key | Both | Yes | Miss |
| K14 | Read or toggle automatic spatial tangents and spatial continuity. [values][prop] | E I r s h | Per key | Both | Yes | Miss |
| K15 | Read or set roving time for an eligible interior spatial key. [values][prop] | E I r b | Per key | Both | Yes | Part D71 · eligibility and endpoints |
| K16 | Carry a colour label with the key. [values][prop] | e l i b | Per key | Both | Yes | Covered D71 |
| K17 | Store path geometry at a key. [values][prop] [geometry][shape] | R S I H t b | Per key | Both | Yes | Covered D71 |
| K18 | Store a text document at a key. [values][prop] [text][txt] | T D I b | Per key | Both | Yes | Covered D71 |
| K19 | Need • Retime without losing identity and resolve collisions with stationary keys. [values][prop] [Rift][rift] | R E I H s t b | Per key | Write | Yes | Part D71 · time collision policy |
| X01 | **Expressions** · Check whether a target accepts expressions. [values][prop] | R E D H B C i | Per layer | Read | No | Miss |
| X02 | Read authored expression text separately from its result. [values][prop] | R E D I H B C | Per layer | Read | Yes | Covered D70 |
| X03 | Set an expression with its target bindings. [values][prop] [controls][ctrl] | R E D H B C | Per layer | Write | Yes | Covered D70 |
| X04 | Clear an expression. [values][prop] [editor][editor] | R E B C d h | Per layer | Write | Yes | Covered D70 |
| X05 | Read and change whether the expression runs without losing its text. [values][prop] [editor][editor] | R E I B C d h | Per layer | Both | Yes | Covered D70 |
| X06 | Inspect evaluation diagnostics. [values][prop] [editor][editor] | R E D I H B C | Per layer | Read | No | Covered D70 |
| X07 | Sample a curve at a time with its expression bypassed. [values][prop] | R E D I H C b | Per frame | Read | No | Part D70 · base sample |
| X08 | Sample evaluated values at one or many times. [values][prop] | R E D I H C t b | Per frame | Read | No | Covered D70 |
| X09 | Derived • Bake evaluated values to keys over a range, then disable the live expression. [conversion][audio] [baking][hose] [values][prop] | R e i h b | Per frame | Both | Yes | Part D57/D70/D71 · bake policy |
| X10 | Restore live evaluation and remove just the keys made by a bake. [baking][hose] | R e i h b | Per layer | Write | Yes | Part D70/D71 · ownership of baked keys |
| X11 | Identify or choose the project's expression engine. [project][proj] [engines][eng] | R I e d h b c | Once | Both | No | Miss |
| X12 | Expr • Read another bound property at an offset time and query velocity or nearest key. [curves][eval] [controls][ctrl] | R H e t i b | Per frame | Read | Yes | Part D70 · runtime lookup semantics |
| X13 | Expr • Sample a layer's colour and alpha over a region at a time. [sampling][expr] | r i h c | Per frame | Read | No | Miss |
| X14 | Expr • Read vertices and tangents, sample along a path or return new path geometry. [path][path] | R s i h | Per frame | Both | No | Miss |
| X15 | Need • Resolve dependencies again after rename, reorder and duplication. [copies][dup] [controls][ctrl] | R D H B C l i | Per layer | Read | Yes | Part D70/D71 · reference survival |
| S01 | **Shape contents** · Create a shape layer. [stack][stack] | R S I B t h | Per layer | Write | Yes | Miss |
| S02 | Represent nested shape contents as ordered children. [shapes][shapes] [paint][paint] | R S I B C t | Per layer | Both | Yes | Covered D71 |
| S03 | Add a group and edit its local transform. [shapes][shapes] [group][group] [values][prop] | R S I B t | Per layer | Both | Yes | Part D71 · group transforms |
| S04 | Add and edit rectangles, ellipses and stars as parametric shapes. [shapes][shapes] [group][group] | S I B r | Per layer | Both | Yes | Part D71 · primitive parameters |
| S05 | Add a free path and read or write vertices, closure and relative handles. [shapes][shapes] [geometry][shape] [values][prop] | R S I B h | Per layer | Both | Yes | Part D71 · path schema |
| S06 | Add or change fills with colour, opacity and fill rule. [shapes][shapes] [paint][paint] | R S I B C | Per layer | Both | Yes | Part D71 · paint fields |
| S07 | Add or change strokes with colour, width, caps, joins and dashes. [shapes][shapes] [paint][paint] | R S I B C | Per layer | Both | Yes | Part D71 · stroke fields |
| S08 | Trim paths by start, end and offset with a grouping mode. [shapes][shapes] [paint][paint] | S I B r | Per layer | Both | Yes | Part D71 · trim scope |
| S09 | Repeat preceding content with copy count, offset and per-copy transform. [shapes][shapes] [paint][paint] | S I B r | Per layer | Both | Yes | Part D71 · copy transform |
| S10 | Merge preceding paths using a chosen combination rule. [shapes][shapes] [paint][paint] | S I B | Per layer | Both | Yes | Part D71 · boolean rule |
| S11 | Move a path, paint or operator within a group and preserve its scope. [properties][base] [paint][paint] | S I B r | Per layer | Write | Yes | Part D71 · order edits |
| S12 | Host • Select individual vertices and change the first vertex. Script access unverified. [paths][paths] [Penpal][path2] | s i | Per layer | Both | No | Miss |
| S13 | Host • Convert imported vector art to editable shapes. Direct call unverified. [explode][explode] | s b | Per layer | Write | Yes | Miss |
| S14 | Add a gradient fill or stroke and set endpoints. Arbitrary stop editing unverified. [shapes][shapes] [paint][paint] | S I b c | Per layer | Both | Yes | Part D71 · gradient geometry |
| T01 | **Text** · Create point text or a constrained text box, including vertical variants. [stack][stack] | T D I B | Per layer | Write | Yes | Miss |
| T02 | Read or replace source text while retaining a styled document. [text][txt] [values][prop] | T D I B C | Per layer | Both | Yes | Miss |
| T03 | Inspect and edit a character range including mixed colours, stroke and kerning. [ranges][runs] [text][txt] | T D I C b | Per layer | Both | Yes | Miss |
| T04 | Read or set family, style, size, tracking, leading and paragraph alignment. [text][txt] [fonts][fonts] | T D I B | Per layer | Both | No | Miss |
| T05 | Inspect line ranges, baselines and box overflow after layout. [text][txt] | T D i b | Per layer | Read | No | Miss |
| T06 | Resolve installed faces and detect missing or substituted fonts. [fonts][fonts] [project][proj] | T D I B | Once | Read | No | Miss |
| T07 | Replace a font across a project. [project][proj] | t d i | Once | Write | No | Miss |
| T08 | Add text animators and editable channels such as position, scale, opacity and fill. [text fields][type] [group][group] [animation][textAnim] | T i b | Per layer | Both | Yes | Miss |
| T09 | Add and edit range, varying or expression selectors with appropriate controls. [text fields][type] [group][group] [animation][textAnim] | T i b | Per layer | Both | Yes | Miss |
| T10 | Bind text to a mask path and change alignment along it. [text fields][type] [animation][textAnim] | t i b | Per layer | Both | Yes | Miss |
| T11 | Enable three-dimensional character animation. [media layer][video] [animation][textAnim] | t i b | Per layer | Both | No | Miss |
| M01 | **Masks and tracking** · Find, add, reorder, duplicate and remove masks. [group][group] [properties][base] [mask][mask] | S I H r b | Per layer | Both | Yes | Miss |
| M02 | Read or replace a mask path with timed vertices and relative tangents. [geometry][shape] [values][prop] [mask][mask] | S I H r b | Per key | Both | Yes | Part D71 · mask geometry |
| M03 | Set mask combination mode, inversion, lock and automatic curve handling. [mask][mask] | S I H r b | Per layer | Both | No | Miss |
| M04 | Read or set feather falloff, opacity, expansion and feather distance. [mask][mask] [tracking][track] [group][group] | r s i h b | Per layer | Both | No | Miss |
| M05 | Edit variable feather radii and positions along segments of a closed mask. [geometry][shape] | s i h b | Per key | Both | No | Miss |
| M06 | Host • Run mask analysis over a span. Direct script invocation unverified. [tracking][track] | h | Per layer | Write | Yes | Miss |
| M07 | Consume tracked mask geometry per frame. [tracking][track] [MaskTracker+][masktrack] | H r i | Per frame | Read | Yes | Part D71 · read tracked keys |
| M08 | Read existing track point motion for transfer to masks. Exact access route unverified. [stab][stab] [group][group] | H r i | Per frame | Read | Yes | Miss |
| M09 | Address deformation pins and drive their position or supported rotation. [pins][pin] [scripts][extra] | R h | Per layer | Both | Yes | Part D71 · pin fields and source eligibility |
| F01 | **Effects and controls** · List installed effects with stable type, category and display title. [application][app] | B r d i h c | Once | Read | No | Miss |
| F02 | Add an effect to a layer by type after checking availability. [group][group] [application][app] | D H B C r t i | Per layer | Write | Yes | Miss |
| F03 | Enumerate, enable, reorder, duplicate and remove effects. [properties][base] [group][group] [media layer][video] | B r d i h c | Per layer | Both | Yes | Miss |
| F04 | Read or set typed effect parameters, including keyed and linked values. [values][prop] [group][group] [controls][ctrl] | R D H B C t i | Per layer | Both | Yes | Miss |
| F05 | Detect a custom value and distinguish it from a number or colour. [values][prop] | I b c | Per layer | Read | No | Miss |
| F06 | Need • Preserve or replace opaque effect data. Generic read and write unverified. [values][prop] | i b c | Per layer | Both | Yes | Miss |
| F07 | Need • Add a parameter group with no image processing. [controls][ctrl] | R H C e t d b | Per layer | Write | Yes | Covered D71 |
| F08 | Read or replace the options of an editable menu control. [values][prop] | r d b | Per layer | Both | Yes | Miss |
| F09 | Host • Restrict an effect to a mask. Direct assignment unverified. [mask reference][maskref] | h b c | Per layer | Write | Yes | Miss |
| G01 | **Templates and instance overrides** · Name a template and enumerate or rename published controls. [composition][comp] | D b | Once | Both | Yes | Miss |
| G02 | Test eligibility and publish a named property on a composition. [guide][guide] [values][prop] | D b | Per layer | Both | Yes | Miss |
| G03 | Test eligibility and publish a replaceable media layer. [media layer][video] | D b | Per layer | Both | Yes | Miss |
| G04 | Trace an instance override to its original property or source layer. [values][prop] | D r i b | Per layer | Read | Yes | Miss |
| G05 | Override a nested instance value without changing the master. [overrides][essential] [values][prop] | D r b | Per layer | Both | Yes | Miss |
| G06 | Check media compatibility and substitute a source for one instance. [media][av] [values][prop] | D b | Per layer | Both | Yes | Miss |
| G07 | Host • Restore from the master or push an override back. Direct calls unverified. [overrides][essential] | d b | Per layer | Write | Yes | Miss |
| G08 | Host • Group controls, add instructions and expose font choices. Direct calls unverified. [templates][templates] | d b | Per layer | Write | Yes | Miss |
| G09 | Export the chosen composition as a reusable graphics template. [composition][comp] [guide][guide] | D b | Once | Write | No | Miss |
| Z01 | **3D scenes** · Enable a third dimension and address the added transform axes. [media layer][video] [3D][dimension] | R s t i h b | Per layer | Both | Yes | Miss |
| Z02 | Add a camera at a chosen centre. [stack][stack] [camera][cam] | r t i h | Per layer | Write | Yes | Miss |
| Z03 | Identify the active camera for a composition view. [composition][comp] [space][space] | r s t i h | Per frame | Read | Yes | Miss |
| Z04 | Edit camera aim, zoom, aperture, focus and depth of field. [camera][cam] [optics][ctree] [values][prop] | r t i h | Per layer | Both | Yes | Miss |
| Z05 | Create a light and select its type. [stack][stack] [light][light] | r t i b | Per layer | Write | Yes | Miss |
| Z06 | Edit intensity, colour, cone, falloff and shadow settings. [light][light] [lights][ltree] [values][prop] | r t i b | Per layer | Both | Yes | Miss |
| Z07 | Set shadow casting, light reception and material response. [media layer][video] [3D fields][three] [values][prop] | i b c | Per layer | Both | Yes | Miss |
| Z08 | Set supported bevel, extrusion and geometry options. [3D fields][three] [values][prop] | s t i | Per layer | Both | Yes | Miss |
| A01 | **Audio** · Inspect stream presence, switch layer sound and check audibility at a time. [media layer][video] [media][av] | B e t d q i | Per layer | Both | No | Miss |
| A02 | Read and animate channel levels. [channels][avtree] [values][prop] | e t q i b | Per key | Both | Yes | Miss |
| A03 | Need • Read bounded waveform peaks or samples. A display effect exists. Session access unverified. [display][wave] [conversion][audio] | e t q i b | Per frame | Read | No | Miss |
| A04 | Host • Convert work area amplitudes into control keys. Direct analysis call unverified. [conversion][audio] | r e t i | Per frame | Write | Yes | Miss |
| Q01 | **Render queue and outputs** · Enumerate queue snapshots. [queue][queue] | D Q | Once | Read | Yes | Covered D72 |
| Q02 | Queue a composition with a time range, preset and destination. [enqueue][add] [row][job] [output][out] | D Q | Per item | Write | Yes | Covered D72 |
| Q03 | Inspect and change an existing row's start, duration and frame skipping. [row][job] | Q d | Per item | Both | Yes | Part D72 · after enqueue |
| Q04 | Enable or disable a row for the next run. [row][job] | Q d | Per item | Both | Yes | Miss |
| Q05 | Duplicate or remove a row. [row][job] | Q d | Per item | Write | Yes | Miss |
| Q06 | Discover available render and output templates separately. [row][job] [output][out] [batch][batch] | D Q | Once | Read | No | Miss |
| Q07 | Apply a render template and a separate output template. [row][job] [output][out] [batch][batch] | D Q | Per item | Write | No | Part D72 · two template levels |
| Q08 | Inspect settings and change only writable render or encoding fields. [row][job] [output][out] | Q d | Per item | Both | No | Part D72 · editable fields |
| Q09 | Save settings under a new template name. [row][job] [output][out] | d q | Per item | Write | No | Miss |
| Q10 | List, attach or remove multiple outputs on one row. [row][job] [modules][modules] [output][out] | Q d | Per item | Both | Yes | Miss |
| Q11 | Inspect or redirect an existing output file. [output][out] | D Q | Per item | Both | Yes | Part D72 · readback and retarget |
| Q12 | Choose a post-render action such as reimport. [output][out] | d q | Per item | Both | No | Miss |
| Q13 | Request a render start, subject to host approval. [queue][queue] [batch][batch] | D Q | Once | Write | No | Covered D72 |
| Q14 | Pause or resume rendering. [queue][queue] | Q d | Once | Write | No | Miss |
| Q15 | Stop a render in progress. [queue][queue] | Q d | Once | Write | No | Miss |
| Q16 | Read elapsed time and distinguish missing output, waiting, running, stopped, failed and complete. [row][job] | D Q | Per item | Read | Yes | Part D72 · state taxonomy |
| Q17 | Need • Observe start, progress, success and failure beyond simple status changes. [row][job] [monitor][bg] | D Q | Per item | Read | Yes | Covered D72 |
| Q18 | Hand queued work to an external encoder with an optional immediate start. [queue][queue] | d q | Per item | Write | No | Miss |
| Q19 | Need • Match each completion and file to the exact composition version and data row rendered. [batch][batch] [scripts][extra] | D Q | Per item | Read | Yes | Part D72 · version and output correlation |
| O01 | **Application and files** · Group one user edit into a single undo action. [application][app] | R E S T L P D I H B C | Once | Write | No | Covered D57 |
| O02 | Read or save a typed application preference. [preferences][prefs] | r e l b c | Once | Both | No | Miss |
| O03 | Resolve a menu action and run it by command number. [application][app] [KBar][kbar] | s l q b | Once | Both | No | Miss |
| O04 | Ask for input files, an output path or a folder and handle cancellation. [file][file] [folders][folderpick] | P D Q I H B t c | Once | Read | No | Miss |
| O05 | Read and write files such as data tables, animation records or manifests. [file][file] [nexrender][nex] [export][bodygit] | P D Q I H B t c | Per item | Both | No | Miss |
| O06 | Browse a directory or filter a listing for media. [folders][folderpick] [browser][doctor] | P B d q | Per item | Read | No | Miss |
| O07 | Copy files and create output directories. [file][file] [folders][folderpick] [collection][deliver] | P d q b | Per item | Write | No | Miss |
| O08 | Run a system command and collect its output. [system][os] [KBar][kbar] | q b | Once | Write | No | Miss |
| O09 | Connect or listen on a socket and exchange data. [socket][socket] [guide][guide] | d q b | Once | Both | No | Miss |
| O10 | Execute another script file. [script][script] [KBar][kbar] | d q b | Once | Write | No | Miss |
| O11 | Schedule and cancel a deferred script task. [application][app] | q b | Once | Write | No | Miss |
| O12 | Read a colour swatch file with its colour models. [application][app] | c | Once | Read | No | Miss |
| U01 | **Interface** · Mount a panel that docks in the host. [guide][guide] [overview][overview] | B r e s t l d q h c | Once | Write | No | Miss |
| U02 | Populate controls and respond to choices, edits and button activation. [widgets][widgets] [overview][overview] | E S B C r t l p d q h | Once | Both | No | Miss |
| U03 | Draw a curve, path or custom control on a panel surface. [draw][draw] [Penpal][path2] [Flow][flow] | E S r t b c | Once | Write | No | Miss |
| U04 | Handle pointer gestures and modifier keys for a custom control. [Penpal][path2] [widgets][widgets] | S r e b | Once | Read | No | Miss |
| U05 | Show a modal dialog and distinguish accept from cancel. [window][window] [widgets][widgets] | e p d q b | Once | Both | No | Miss |
| U06 | Handle a control shortcut where supported. The guide limits this callback to Windows. [widgets][widgets] | e s l b | Once | Read | No | Miss |
| U07 | Host • Bind a script through an external keyboard utility. Arbitrary global registration by a panel unverified. [guide][guide] | e l b | Once | Write | No | Miss |
| U08 | Need • Save a user button with a chosen operation and arguments between sessions. [KBar][kbar] | B e l c | Once | Both | Yes | Miss |
| U09 | Browse a media index and audition audio or scrub a preview before insertion. [Composer][pro] | B | Per item | Read | No | Miss |

## 2. Twelve script classes

Each test below combines tasks from its class. The last column gives the operations needed for that whole test.
A smaller tool can use a subset. Ranges include both ends. The tests include host workflows where stated.
No single product is assumed to implement the entire test or to use this particular decomposition.

| Class | Three documented examples | Test used to count blockers | Required census rows |
|---|---|---|---|
| **R** · Character rigging | [Duik][duik] builds controllers from bones. [RubberHose][hose] bakes and restores paths and [links pins][pin]. [Limber][limber] builds limbs from art or pins. | Build a parented 3D control rig for keyed art, painted paths and pins. Bind the controls, then bake and restore the result. | C19, L01, L05, L11–L16, L20, L30, V01–V04, V06–V10, V12, V13, V15–V17, K01, K05, K06, K09, K13, K17, K19, X01–X12, X14, X15, S01–S03, S05–S07, M09, F04, F07, Z01, O01 |
| **E** · Easing and key tools | [Flow][flow] applies curves or expressions. [EaseCopy][copy] adapts velocity. [Rift][rift] moves keys, markers and layer bounds independently. | Inspect selected curves, draw and transfer ease across unlike spans, apply a live expression and stagger around the playhead. | C14, C16, C19, L01, L20, L21, V01, V02, V07, V08, V10–V12, K01–K15, K19, X01–X08, O01, U02, U03 |
| **S** · Shape and path tools | [Penpal][path2] edits points and handles. [Explode Shape Layers][explode] splits and merges. [drAEw][drawtool] produces editable drawing layers. | Split an animated drawing, edit paths in a canvas and recombine its groups, masks and paint without changing their appearance. | C19, L01, L08–L12, L14, L15, L17, L25, V01–V05, V07–V11, V16, V17, K01, K05, K17, S01–S11, S14, M01–M03, O01, U02–U04 |
| **T** · Text and typography animators | [TypeMonkey][typeMonkey] lays out animated type. [Text Split and Animate][split] splits and times text. [Font Manager][fm] uses animated typeface packs. | Fit styled words to measured bounds, sequence them to markers and animate native characters as well as separate layers. | C01, C02, C14, C19, L01, L11, L12, L14, L15, L17, L20, L21, V01–V04, V07, V08, V10, V16, V17, K01, K05, K10, K18, T01–T06, T08, T09, O01 |
| **L** · Layer management and organisation | [Sortie][sort] sorts the stack. [Trim To Keys][extra] trims to animation. [Delete If No Children Or Matte][extra] checks dependants before deleting. | Find, rename, duplicate, group, order and trim a selection across compositions. Refuse deletion of a parent or matte still in use. | P01, P02, L01, L08–L12, L14, L15, L18, L20, L21, L24, V01, V10, V11, K01, O01 |
| **P** · Project clean-up and collection | [Project Doctor][doctor] locates missing files. [Declutter][declutter] applies folder rules. [Project Organizer][org] sorts by type. | Repair files and sequences, organise and reduce a copy, then [collect][deliver] selected dependencies with proxy and interpretation checks. | P01–P05, P07–P09, P12–P25, L01, L02, O01, O04–O07 |
| **D** · Template and data-driven versioning | [Templater][data] retimes dynamic layers and [renders rows][batch]. [Motion Flow][sync] connects spreadsheet values. [nexrender][nex] substitutes assets by layer. | Publish a reusable [template][templates], make independent nested versions, fit new media and styled data, and render a chosen row range. | P01, P02, P09, P14, P25, P26, C01–C03, C09, C12, C13, L01–L04, L11, L14, L17, L20–L23, V01–V04, V07, V08, V15–V17, K01, K05, K18, X01–X03, X06–X08, X15, T01–T06, F02, F04, G01–G06, G09, Q01, Q02, Q06, Q07, Q11, Q13, Q16, Q17, Q19, O01, O04, O05 |
| **Q** · Render automation | [Marker Batch Render][extra] queues named marker spans. [BG Renderer MAX][bg] monitors background work. [GifGun][gif] offers batch output and presets. | Open projects, queue marked or work area ranges, manage multiple outputs, pause, resume, stop and reconcile results. | P01, P02, P25, P26, C02–C04, C14, Q01–Q08, Q10, Q11, Q13–Q17, Q19, O04, O05 |
| **I** · Interchange | [AEUX][aeuxgit] transfers artwork with [optional nesting][aeux]. [Bodymovin][body] exports animation with [assets][bodygit]. [pt_ImportSubtitles][sub] reads captions and can add markers. | Rebuild editable art, write timed caption text, export supported paths and curves and flag unsupported features. | P01, P02, P07–P09, P27, C01–C03, C08, C09, C14, C15, L01, L02, L04, L07, L08, L10–L12, L14, L15, L17, L18, L20–L25, V01–V05, V07–V09, V12, V16, V17, K01, K05, K06, K10–K15, K17–K19, X02, X05–X08, X11, S01–S11, S14, T01–T04, T06, M01–M03, F05, O01, O04, O05 |
| **H** · Tracking and stabilising helpers | [MaskTracker+][masktrack] stabilises from masks. [MochaImport+][mocha] transfers tracks to layers and effects. [Tracker2Mask][stab] moves masks from point tracks. | Read existing tracks or import them. Transfer motion through a nested view to a mask, layer or effect and retain a live adjustment. | C09, C10, C19, L01–L03, L12, L14–L16, L20, L21, V01–V04, V07, V08, V10, V12, V13, V15–V17, K01, K05, K06, K09, K17, K19, X01–X03, X06–X08, X12, X15, M01–M03, M07, M08, F02, F04, F07, O01, O04, O05 |
| **B** · Asset and preset libraries | [Animation Composer Pro][pro] previews compositions, sound and video. [MotionSpice][motionSpice] previews and applies presets. [KBar][kbar] places presets on buttons. | Browse a docked library, audition assets, import them and fit a linked multi-layer preset to the selection from a saved button. | P01, P02, P07–P10, C09, C19, L01–L04, L07, L10–L12, L14, L20, L21, L24, L28, V01–V10, V15–V17, K01, K05, K06, K10, K11, X01–X06, X15, S01–S11, T01, T02, T04, T06, F01–F04, A01, O01, O04–O06, U01, U02, U08, U09 |
| **C** · Colour and style managers | [Ray Dynamic Color][ray] links and unlinks swatches. [ColorSwap][grade] replaces keyed colours. [Motion Studio][motion] manages linked palettes. | Find static and animated colour uses across the project, including styles and mixed text. Apply or detach live palette links. | P01, P02, P27, L01, L26, V01–V11, V13, V15, V17, K01, K05, K06, X01–X08, X15, S02, S06, S07, T02, T03, F02, F04, F07, O01, U02 |

## 3. Twenty hard operations

The links establish the behaviour at risk. The failure cases describe what to test in a different host.

| # | Rows | Operation | Failure if the contract differs |
|---|---|---|---|
| 1 | V01–V05, V17 | Traverse fixed and extensible groups | An indexed count can omit named children. Insertion can invalidate existing references. Insert a second effect and edit the first by its saved identity. [group][group] [properties][base] |
| 2 | V02, L01, C12 | Distinguish kind, label and instance | A stable kind survives localisation. Two effects can share that kind. Reopening preserves layer identities while project import assigns fresh ones. A label lookup may edit the wrong twin. [properties][base] [layer][layer] [item][item] |
| 3 | V10, K03, L28 | Freeze selection and define its order | The expression editor takes the first listed property, which may differ from the first clicked. Preset application follows current selection. A focus change can redirect an entire edit. [editor][editor] [layer][layer] |
| 4 | V16, L23, Z01 | Resolve children created by a switch | Enabling time remapping inserts endpoint keys. Switching to 3D adds axes. A stale property list can miss the target or double its endpoints. [timing][remap] [3D][dimension] |
| 5 | C03, L20–L23, K19 | Convert clocks once before checking collisions | Frame reciprocals can lose precision. Start, trims and stretch differ. Two keys can land on one tick. A timed write may replace a value that should survive. [composition][comp] [media][av] [layer][layer] [values][prop] |
| 6 | L12–L16, Z03 | Choose a parenting policy and coordinate space | Preserving local numbers can move the image. A point and a direction transform differently. Camera-relative composition space differs from world space in 3D. Test a rotated parent. [layer][layer] [space][space] |
| 7 | L24, L09 | Resolve the matte by its link | Modern matte binding is independent of stack order. Sorting by name and deleting an apparently unused layer can remove a live matte. [media layer][video] [scripts][extra] |
| 8 | K10–K12, V07 | Transfer speed and influence on each side | Speed units depend on the property. Influence runs from 0.1 to 100 in the reference guide. Ordinary vectors take ease per axis, spatial paths one per side. Reversing or stretching a span can change velocity. Copying bare numbers distorts motion. [ease][ease] [values][prop] [EaseCopy][copy] |
| 9 | K13–K15 | Keep path direction separate from timing | A spatial tangent is a vector. Endpoints cannot float in time. Changing ease must preserve spatial handles, continuity and automatic flags or a straight timing edit can bend a path. [values][prop] |
| 10 | K06, K10, K18 | Preserve both interpolation sides and hold | The property guide distinguishes incoming and outgoing interpolation. Treating a held cue as a ramp can introduce intermediate values. Test an outgoing hold after an incoming curve on a compatible channel. [values][prop] [captions][sub] |
| 11 | X01–X08, X11 | Distinguish authored, disabled, invalid and evaluated expressions | Syntax differs across engines. Invalid text can disable evaluation. Reading only the visible value loses the original expression and hides the failure. [engines][eng] [values][prop] [editor][editor] |
| 12 | X09–X10, X15 | Bake and restore a live dependency | The hose workflow disables expressions and later removes path keys. A bake that overwrites old keys or records a fallback as a valid sample cannot restore the original rig. [baking][hose] [values][prop] |
| 13 | S02–S11 | Respect the scope of an ordered operator | A merge consumes earlier paths in the group. A repeater includes preceding paint. Moving either across a group boundary can change the result even with identical vertices. [paint][paint] |
| 14 | S05, M02, M05 | Match vertices and preserve tangent conventions | Mask interpolation by number can fail with unequal counts. A different first vertex can twist the morph. Handles are offsets. Automatic masks recalculate them. Reindex feather points with their segments. [paths][paths] [geometry][shape] |
| 15 | T02–T06 | Preserve mixed styles and resolve fonts | Some whole-text reads reflect only the first character. A range can have mixed attributes. Duplicate font names and substitutions complicate layout. A blanket write can erase emphasis or change wrapping. [text][txt] [ranges][runs] [fonts][fonts] |
| 16 | M07–M09 | Distinguish a tracked outline from a deformation target | A tracked mask yields path keys. A pin can carry rotation as well as position and expects suitable source coordinates. Treating every vertex as a pin cannot reproduce the deformation. [tracking][track] [pins][pin] |
| 17 | G04–G07, C12–C13 | Copy shared children and scope overrides | A repeated child may need a single copy. Promoting an override can change every linked instance. Test two copies with different media and a shared source. [copies][dup] [overrides][essential] [values][prop] |
| 18 | P12–P24 | Retain interpretation on relink and collection | File replacement preserves interpretation settings with an alpha caveat. Proxy assignment uses preferences. Consolidating by pathname alone can merge distinct reads. A reduced copy can break outside expressions. [footage][foot] [media][av] [cleanup][cleanup] [collection][deliver] |
| 19 | F05–F06, X14 | Identify values that cannot be round-tripped | A custom value has its own category. The reference does not establish a universal conversion to numbers. Flattening an unknown payload or confusing an expression path with a script value risks data loss. [values][prop] [path][path] [geometry][shape] |
| 20 | Q02–Q19 | Keep job, version and outputs separate | A running row limits mutation. Changing output settings can invalidate a reference. With many data rows, a late completion must identify its input version and individual destinations or a receipt may be attached to the wrong result. [row][job] [output][out] [batch][batch] |

## 4. Decision check and ranked misses

The Decision column in §1 is the row-by-row check. These are the boundaries I used.
I count a named field as coverage for carrying that value. I require explicit semantics for constraints on it.
For example, K16 needs storage for a label. K15 also needs rules for which keys can rove.

| Decision | Credit given | Limit in the wording |
|---|---|---|
| [D57][dec] | Plain paged projections, list edits and one undo group per action, including job chunks. | No list of available fields, writable value types, ordering of selections or file authority. |
| [D70][dec] | Source, bindings, enabled state, draft targets, diagnostics and sampling. A missing function keeps the last bake with a diagnostic. | Reading an authored plan alone cannot promise a sampled base curve at a time. There is no language version, spatial vocabulary, reversible bake or policy for an absent bake in this row. |
| [D71][dec] | Ordered contents, keyed path and text values, key fields and list edits, markers, pins, controls, fragments, relink and a copy map. | Naming a group does not describe its fields. A single interpolation field leaves side semantics open. Applying a fragment says little about authoring it. |
| [D72][dec] | Snapshot reads, a new request with range, settings and destination, confirmed start, events and receipt. Joined output and stream metadata serve media work. | No general edit of existing rows, multiple outputs, cancellation or explicit version-to-receipt mapping. The audio buffer is for pixel processing. It does not promise waveform access to a session panel. |

The [draft chapter][draft] separately describes typed property identity, clocks, layer relationships, expressions,
fragments, duplication and revision-bound output. Those details can resolve some misses in a wider review.
The [independent check](checks/ae-session.md) also distinguishes a user command from delegated script execution.
O08–O10 describe source-environment powers. Counting them gives no reason to grant them to a document extension.
[Adobe's scripting guide][guide] describes separate permission for file writes and network communication.

### Full misses by class count

Count each capital class once per missing row. Ties follow census order. Zero means that all listed uses are optional
in these twelve scenarios. The complete ID list is kept even for single-class operations. Partial rows remain separate
because their existing pieces matter. A shorter task such as applying one stored curve can require far fewer rows.

| Classes blocked | Misses | Census rows |
|---:|---:|---|
| 11 | 1 | L01 |
| 10 | 1 | V01 |
| 9 | 3 | V02, V07, V08 |
| 8 | 6 | L14, L20, V03, V04, V10, V17 |
| 7 | 5 | P01, P02, L11, L12, L21 |
| 6 | 5 | C19, L15, X01, O04, O05 |
| 5 | 4 | L02, V09, T02, F04 |
| 4 | 15 | P09, C02, C09, L10, L17, V05, V11, V12, S01, T01, T03, T04, T06, F02, U02 |
| 3 | 14 | P07, P08, P25, C01, C03, L03, L04, L08, L24, V06, V13, K13, M01, M03 |
| 2 | 16 | P26, P27, L07, L09, L16, L18, L22, L23, L25, K12, K14, X11, T05, Q06, O06, U03 |
| 1 | 51 | P03, P04, P05, P10, P12, P13, P16, P17, P18, P19, P20, P21, P22, P23, P24, C04, C08, C10, L05, L13, L26, L30, K02, K03, K04, X14, T08, T09, M08, F01, F03, F05, G01, G02, G03, G04, G05, G06, G09, Z01, A01, Q04, Q05, Q10, Q14, Q15, O07, U01, U04, U08, U09 |
| 0 | 50 | P06, P11, P28, C05, C06, C07, C11, C18, C20, L06, L19, L27, L29, X13, S12, S13, T07, T10, T11, M04, M05, M06, F06, F08, F09, G07, G08, Z02, Z03, Z04, Z05, Z06, Z07, Z08, A02, A03, A04, Q09, Q12, Q18, O02, O03, O08, O09, O10, O11, O12, U05, U06, U07 |

### What the count can hide

- **Ease transfer** needs K10–K15 together. Two ease fields cannot preserve a spatial curve on their own.
  See [key behaviour][prop] and [velocity units][ease].
- **A live limb** needs a draft target, host pin and path behaviour, diagnostics and a reversible bake.
  See V15–V16, M09, S05 and X07–X10 against [the pin][pin] and [bake][hose] workflows.
- **A version render** can fail after a valid enqueue. Compare G04–G07 and Q06–Q19 with
  [per-instance overrides][essential] and [batch rendering][batch]. A receipt must identify the rendered version.

### Unverified boundaries

I could not establish direct script calls for individual native vertex selection or changing the first vertex,
vector conversion, creating a layer style, running mask analysis, assigning an effect mask, or grouping and
synchronising published controls. The corresponding host evidence is in S12–S13, L27, M06, F09 and G07–G08.
I could not confirm a universal custom-value reader or writer, arbitrary gradient stop editing, raw session waveform
access, a native track-point extraction contract or global shortcut registration by a panel. See F06, S14, A03,
M08 and U07. A rendered waveform alone does not establish access to the underlying samples.

I did not measure call counts or test undo, reload, render timing or private product implementations.
[Bodymovin][body] reports partial expression support. I found no general promise to bake every unsupported expression.
[The subtitle importer][sub] documents a subtitle layer and marker options. I do not assume a layer per cue.
[GifGun][gif] documents batch output. Its private queue mutations remain unverified.

[add]: https://ae-scripting.docsforadobe.dev/renderqueue/rqitemcollection/
[aeux]: https://google.github.io/AEUX/ae-options.html
[aeuxgit]: https://github.com/google/AEUX
[app]: https://ae-scripting.docsforadobe.dev/general/application/
[audio]: https://helpx.adobe.com/uk/after-effects/desktop/animate-in-after-effects/animation-keyframes/setting-selecting-deleting-keyframes.html
[av]: https://ae-scripting.docsforadobe.dev/item/avitem/
[avtree]: https://ae-scripting.docsforadobe.dev/matchnames/layer/avlayer/
[base]: https://ae-scripting.docsforadobe.dev/property/propertybase/
[batch]: https://support.dataclay.com/templater/content/how_to/output/rendering_versioned_video_in_a_batch_process.htm
[bg]: https://aescripts.com/bg-renderer/
[body]: https://aescripts.com/bodymovin/
[bodygit]: https://github.com/airbnb/lottie-web
[cam]: https://ae-scripting.docsforadobe.dev/layer/cameralayer/
[cleanup]: https://helpx.adobe.com/after-effects/using/footage-items.html
[community]: https://ae-scripting.docsforadobe.dev/
[comp]: https://ae-scripting.docsforadobe.dev/item/compitem/
[copy]: https://aescripts.com/easecopy/
[ctree]: https://ae-scripting.docsforadobe.dev/matchnames/layer/cameralayer/
[ctrl]: https://helpx.adobe.com/after-effects/desktop/work-with-expressions/expression-controls/expression-controls.html
[data]: https://support.dataclay.com/templater/content/introduction/welcome/getting_started_with_templater.htm
[dec]: ../decisions.md#decisions-from-the-checked-needs-research
[declutter]: https://aescripts.com/declutter/
[deliver]: https://helpx.adobe.com/after-effects/desktop/render-and-export/basics-of-rendering-and-exporting/basics-rendering-exporting.html
[dimension]: https://helpx.adobe.com/after-effects/desktop/work-with-layers/3d-layers/3d-layers.html
[doctor]: https://aescripts.com/project-doctor/
[draft]: ../document-api.md#71-motion
[draw]: https://extendscript.docsforadobe.dev/user-interface-tools/drawing-objects/
[drawtool]: https://aescripts.com/draew/
[duik]: https://duik.org/guide/Angela/guide/rigging.html
[dup]: https://aescripts.com/true-comp-duplicator/
[ease]: https://ae-scripting.docsforadobe.dev/other/keyframeease/
[editor]: https://supa.supply/expressionist/manual
[eng]: https://helpx.adobe.com/after-effects/desktop/work-with-expressions/expression-basics/legacy-and-extend-script-engine.html
[essential]: https://helpx.adobe.com/after-effects/desktop/motion-graphics/essential-properties/essential-properties.html
[eval]: https://ae-expressions.docsforadobe.dev/objects/property/
[explode]: https://aescripts.com/explode-shape-layers/
[expr]: https://ae-expressions.docsforadobe.dev/layer/general/
[extra]: https://github.com/Zenzuke-Animation/adobe-scripts
[file]: https://extendscript.docsforadobe.dev/file-system-access/file-object/
[flow]: https://aescripts.com/flow/
[fm]: https://animography.net/pages/faq
[folder]: https://ae-scripting.docsforadobe.dev/item/folderitem/
[folderpick]: https://extendscript.docsforadobe.dev/file-system-access/folder-object/
[fonts]: https://ae-scripting.docsforadobe.dev/text/fontsobject/
[foot]: https://ae-scripting.docsforadobe.dev/item/footageitem/
[fx]: https://helpx.adobe.com/after-effects/using/effects-animation-presets-overview.html
[gif]: https://aescripts.com/gifgun/
[grade]: https://aescripts.com/colorswap/
[group]: https://ae-scripting.docsforadobe.dev/property/propertygroup/
[guide]: https://helpx.adobe.com/after-effects/desktop/automate-in-after-effects/automate-animation/scripts.html
[hose]: https://battleaxe.co/docs/rubberhose-power
[imports]: https://ae-scripting.docsforadobe.dev/other/importoptions/
[item]: https://ae-scripting.docsforadobe.dev/item/item/
[job]: https://ae-scripting.docsforadobe.dev/renderqueue/renderqueueitem/
[kbar]: https://aescripts.com/kbar/
[language]: https://ae-expressions.docsforadobe.dev/
[layer]: https://ae-scripting.docsforadobe.dev/layer/layer/
[light]: https://ae-scripting.docsforadobe.dev/layer/lightlayer/
[limber]: https://aescripts.com/limber/
[ltree]: https://ae-scripting.docsforadobe.dev/matchnames/layer/lightlayer/
[mark]: https://ae-scripting.docsforadobe.dev/other/markervalue/
[mask]: https://ae-scripting.docsforadobe.dev/property/maskpropertygroup/
[maskref]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/track-mask/mask-reference.html
[masktrack]: https://aescripts.com/masktracker-plus/
[mocha]: https://aescripts.com/mochaimport/
[modules]: https://ae-scripting.docsforadobe.dev/renderqueue/omcollection/
[motion]: https://mtmograph.com/products/motion
[motionSpice]: https://aescripts.com/motionspice/
[new]: https://ae-scripting.docsforadobe.dev/item/itemcollection/
[nex]: https://github.com/inlife/nexrender
[org]: https://github.com/jakkimcfly/project-organizer
[os]: https://ae-scripting.docsforadobe.dev/general/system/
[out]: https://ae-scripting.docsforadobe.dev/renderqueue/outputmodule/
[overview]: https://ae-scripting.docsforadobe.dev/introduction/overview/
[paint]: https://helpx.adobe.com/after-effects/desktop/drawing-painting-and-paths/shapes-and-shape-attributes/shape-attributes-paint-operations-path.html
[path]: https://ae-expressions.docsforadobe.dev/objects/path-property/
[path2]: https://aescripts.com/penpal/
[paths]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/animate-shape-paths-and-masks/animating-shape-paths-masks.html
[pin]: https://battleaxe.co/rubberhose/docs/rubberpin
[prefs]: https://ae-scripting.docsforadobe.dev/other/preferences/
[pro]: https://aescripts.com/animation-composer-pro/
[proj]: https://ae-scripting.docsforadobe.dev/general/project/
[prop]: https://ae-scripting.docsforadobe.dev/property/property/
[queue]: https://ae-scripting.docsforadobe.dev/renderqueue/renderqueue/
[ray]: https://aescripts.com/ray-dynamic-color/
[remap]: https://helpx.adobe.com/after-effects/desktop/animate-in-after-effects/time-stretching-and-time-remapping/time-stretching-time-remapping.html
[rift]: https://aescripts.com/rift/
[runs]: https://ae-scripting.docsforadobe.dev/text/characterrange/
[script]: https://extendscript.docsforadobe.dev/extendscript-tools-features/dollar-object/
[shape]: https://ae-scripting.docsforadobe.dev/other/shape/
[shapes]: https://ae-scripting.docsforadobe.dev/matchnames/layer/shapelayer/
[socket]: https://extendscript.docsforadobe.dev/external-communication/socket-object-reference/
[sort]: https://aescripts.com/sortie/
[space]: https://ae-expressions.docsforadobe.dev/layer/layer-space-transforms/
[split]: https://aescripts.com/text-split-and-animate/
[src]: https://ae-scripting.docsforadobe.dev/sources/footagesource/
[stab]: https://aescripts.com/tracker2mask/
[stack]: https://ae-scripting.docsforadobe.dev/layer/layercollection/
[style]: https://helpx.adobe.com/after-effects/desktop/work-with-layers/work-with-layer-blending-modes/blending-modes-layer-styles.html
[styles]: https://ae-scripting.docsforadobe.dev/matchnames/layer/layerstyles/
[sub]: https://aescripts.com/pt_importsubtitles
[sync]: https://aescripts.com/motion-flow/
[templates]: https://helpx.adobe.com/after-effects/using/creating-motion-graphics-templates.html
[textAnim]: https://helpx.adobe.com/after-effects/desktop/animating-text/text-animation/animating-text.html
[three]: https://ae-scripting.docsforadobe.dev/matchnames/layer/3dlayer/
[track]: https://helpx.adobe.com/after-effects/using/rigid-mask-tracking.html
[txt]: https://ae-scripting.docsforadobe.dev/text/textdocument/
[type]: https://ae-scripting.docsforadobe.dev/matchnames/layer/textlayer/
[typeMonkey]: https://aescripts.com/typemonkey/
[video]: https://ae-scripting.docsforadobe.dev/layer/avlayer/
[wave]: https://helpx.adobe.com/my_en/after-effects/desktop/apply-effects-and-animation-presets/list-of-effects/generate-effects.html
[widgets]: https://extendscript.docsforadobe.dev/user-interface-tools/control-objects/
[window]: https://extendscript.docsforadobe.dev/user-interface-tools/window-object/
