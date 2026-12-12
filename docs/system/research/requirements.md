# Plugin system requirements · from 2,300 workflow cases

12 December 2026 · Research input for the system design · Read-only study, nothing built or run

This is the checklist the SDK design is tested against. It turns the 23 inventories in `docs/redesign/apps/*.tsv`
into plugin kinds, host capabilities, data types, hard cases and gaps. It points at the app studies; it does not redo them.

## How to read this

**Sources.** The 2,300 rows from `cargo run … -- plan docs/redesign` (joined with work packages). The design
drafts `SDK.md`, `contracts.md`, `performance.md`, `portability.md`, `coverage.md`, `pair/author-api.md`,
`pair/panels.md`, `pair/drawing.md`, `pair/author-challenge.md`, `pair/studio.md`, `pair/documents.md`, plus
`../AE-PLUGINS.md` and `../ROADMAP.md` for the EffectCraft capability codes.

**How rows were counted.** Each kind has a keyword rule over a row's name, workflow and needs columns, with an
app filter where a word means different things in different apps. A row counts for every kind it matches, so
counts overlap and do not sum to 2,300. 2,246 rows matched at least one kind. I read the other 54 by name; they
fit existing kinds. Treat every count as "about": the rules are text matches, not a human label per row.
Where a work package in `pair/studio.md` or `pair/documents.md` covers the same kind, its exact row count is
given as "pkg". Reference names not in the inventories are marked **added**.

**App codes.** EC EffectCraft · FC FilmCraft · PC PhotoCraft · VC VectorCraft · FG FigCraft · AC AniCraft ·
LC LightCraft · MC MaterialCraft · TC TextureCraft · SC SoundCraft (PT = its Pro Tools supplement) ·
LP LoopCraft · WC WordCraft · DC DesignCraft · GC GridCraft · DK DeckCraft · PD PdfCraft · CC CADCraft ·
SO SolidCraft · ST StencilCraft · MA MailCraft · NC NoteCraft · CA Craft Anything.
**Performance class.** `I` interactive (echo within one display frame, commit under about 100 ms) ·
`P` per-frame preview (inside the viewer's frame budget) · `O` offline job with progress and cancel ·
`RT` real-time audio block · `K` per-keystroke (runs while the user types) · `E` event time (runs inside a
save, export or change hook, with a deadline).
**Saved as.** `N` nothing saved · `B` baked change (plain host objects, plugin not needed afterwards) ·
`L` live instance in the document (params, state, pinned package) · `OO` owned object with a fallback picture
or value · `D` data only (no code).
**UI.** `G` generated parameter controls · `CP` custom panel · `VT` viewport tool · `OV` overlay ·
`DL` dialog, form or wizard · `—` none.
**Status of the earlier design** (Parts 2, 4, 6). `SPEC` a draft states the contract (still unproven) ·
`PART` a draft names it or sketches it, without a contract · `GAP` no draft covers it · `DEFER` a draft defers
it · `REFUSED` a draft rules it out, or keeps it host-only on purpose.

**Contract shapes.** `pair/author-api.md` lists twelve entry contracts. The kinds below lower onto them. This
is the main finding of Part 1: 141 kinds, 14 contract shapes. A kind is listed under its main shape; many
kinds also ship a panel, a tool or a preset pack beside it.

| Shape | Entry point (author-api) | Kinds that use it |
|---|---|---|
| Transform | `plan` + `run` | K01–K06, K08, K10–K15, K17 (stage), K29, K41, K42, K46 |
| Audio | `prepare` + `process` | K50–K52, K57–K59, K61 |
| Replay function | pure function under the pinned replay profile | K19, K22, K28, K77, K87 |
| Command | `invoke → Proposed<Edit>` | K16, K17 (recipe), K20, K21, K25–K27, K30, K32, K33, K35–K39, K45, K47, K48, K53, K62, K67, K68, K73, K74, K82–K84, K88, K91, K96, K97, K99–K101, K104, K105, K107, K108, K130 |
| Tool | `sample(Gesture) → ToolUpdate` | K31, K40, K44, K85, K112 |
| Surface | `reduce(Event) → SurfaceUpdate` | K09, K110, K111, K113, K114, K117, K120, K127 |
| Observer | `observe(Change) → Findings` | K63, K72, K81, K95, K129, K140 |
| Job | `run(JobInput) → JobResult` | K07, K18, K24, K43, K55, K56, K64, K69, K71, K75, K78, K80, K89, K94, K102, K106, K135 |
| Hook | `on_event` | K103, K109, K137 |
| Codec | `decode` / `encode` | K49, K121–K124 |
| Owned object | `update(OwnedEvent)` | K34, K65, K66, K70, K79, K86, K90, K92, K118, K119 |
| Data | `Data<S>` | K23, K98, K115, K116, K126, K128 |
| Attached or nested processor | **no shape yet** | K54 (clip-attached), K60 (holds child plugins) |
| Host-only bridge | **no plugin shape, by decision or by gap** | K76, K125, K131–K134, K136, K138, K139 |
| Not a shape | K93 is a bundle of other kinds; K141 is a requirement on the SDK | K93, K141 |

# Part 1 · Catalogue of plugin kinds

Each kind has: what it is · which apps host it · rows and named references · the contract · performance,
persistence, UI, rights · portability.

## A. Raster and video image computation

#### K01 · Pixel filter
- A function from one image to one image: blur, glow, sharpen, distort, stylise, grain, skin work. **Hosts** EC, FC, PC, LC, plus image objects in DK, DC, FG, VC and filter nodes in MC, TC. **Rows** 91 (PC 43, EC 28, FC 15, LC 4). **Refs** Sapphire Glow, Deep Glow 2, Halation, Nik Color Efex, Eye Candy, Beauty Box, Lenscare.
- **Contract** `plan(output region) → inputs + halo`, then `run(tiles)`. Pure in input, params, time, seed. Variant: geometry-changing filters (lens distortion, perspective, 360 reprojection, 8 rows) whose output extent differs from the input and whose footprint can be the whole image. **Perf** P and O. **Saved** L (B in PC when applied destructively). **UI** G, optional CP. **Rights** read the bound image only. **Portable** yes: the most portable kind. One module for EC, FC, PC, LC and every app with image objects.

#### K02 · Generator
- Makes an image from parameters, time and seed, with no source picture: flares, noise, lightning, gradients, backdrops. **Hosts** EC, FC (generator clip), PC (new layer or fill), FG, DK. **Rows** 33 (EC 12, PC 11, FC 6, FG 4). **Refs** Optical Flares, Saber, Knoll Light Factory, S_Aurora, S_UltraZap, LunarCell, Noise & Texture.
- **Contract** as K01 with zero image inputs. May read the layer's size, alpha and a tracked point. Must give a placeholder or bake when the plugin is missing (`contracts.md` §5). **Perf** P, O. **Saved** L, or B as a raster layer. **UI** G, often CP (flare designer). **Rights** none beyond params. **Portable** yes, same as K01.

#### K03 · Transition
- Mixes two pictures by a progress value. **Hosts** FC, EC, DK (slide transitions), AC and FG (prototype transitions). **Rows** 15 (FC 8, EC 6, FG 1); 10 rows carry the `transition` tag in `pair/ec.tsv` and `fc.tsv`. **Refs** S_Dissolve, Lens Flare Dissolve, Universe transitions, Film Impact, Multi Transitions.
- **Contract** two inputs A and B plus progress 0–1. The host owns duration, handles, direction and what A or B is when one side is missing. **Perf** P, O. **Saved** L. **UI** G. **Rights** read the two bound sides only. **Portable** FC, EC, DK. `coverage.md` names DK as the second consumer.

#### K04 · Temporal and feedback effect
- Reads the same layer at other times, or its own earlier output: echo, trails, deflicker, flicker match, frame hold, video feedback. **Hosts** EC, FC, AC, LC (timelapse deflicker). **Rows** 22 (EC 13, FC 7, LC 2); 2 rows carry the `history` tag. **Refs** Sapphire Feedback, S_FlickerRemove, S_GetFrame, Flicker Free, Twitch, Timelapse Support.
- **Contract** either a finite list of other-time samples declared in `plan`, or a causal step with host checkpoints and replay from the last checkpoint after a seek. **Perf** P, O. **Saved** L, plus a checkpoint cache. **UI** G. **Rights** read the bound layer at declared times. **Portable** time-based hosts only. A still-image host must report the missing operation and keep the spatial entry.

#### K05 · Retime, frame interpolation and motion blur
- Builds in-between frames or blur from estimated motion. **Hosts** EC, FC, AC. **Rows** 8 (EC 5, FC 3). **Refs** Twixtor, ReelSmart Motion Blur, Sapphire Retime, FieldsKit, Twixtor (Premiere).
- **Contract** output time maps to a source time through a keyed speed curve. Needs many source frames (more than four), an optical-flow cache, the comp shutter, and optional motion-vector planes. **Perf** O first, P with a cache. **Saved** L plus flow cache. **UI** G, tracking-point guides. **Rights** read the bound layer at other times and aux planes. **Portable** EC and FC. Clip-speed semantics differ and stay in the adapter.

#### K06 · Keyer, matte and roto tool
- Pulls a matte from colour or shape. **Hosts** EC, FC, PC, FG (background removal). **Rows** 19 (EC 9, FG 6, FC 3, PC 1). **Refs** Primatte Keyer, Keylight (**added**), Silhouette, Supercomp, Remove BG, AKVIS SmartMask.
- **Contract** a filter with named outputs (matte, despilled picture, status view). A viewer pick tool samples colours into parameters. The matte must be usable as a track matte or layer mask. Roto adds a tool and keyed mask shapes. **Perf** P, O. **Saved** L. **UI** G, VT (pick), OV. **Rights** read bound image; write own params; write a mask when asked. **Portable** EC, FC, PC.

#### K07 · Tracker, stabiliser and solve (analysis job)
- Reads a frame range, finds motion, then writes keys, masks or a camera. **Hosts** EC, FC, PC (video layers). **Rows** 15 (FC 7, EC 7, PC 1). **Refs** Mocha Pro, Lockdown, King Pin Tracker, Mercalli, SynthEyes, Auto Reframe, Motion Tracker.
- **Contract** a job over ordered frames with progress and cancel. Result is saved track data (up to 16 MiB per value in the EC row) and one proposal: set keys, set mask, create camera and nulls, one undo. **Perf** O. **Saved** B keys plus a saved analysis artifact. **UI** CP with a frame viewer, VT for shapes. **Rights** read frames of the chosen layer; write the chosen layer. **Portable** EC and FC for planar tracks.

#### K08 · Colour grade, LUT and film look
- Changes colour by rule or table. **Hosts** EC, FC, PC, LC, and image objects elsewhere. **Rows** 33 (FC 10, PC 9, LC 9, EC 5). **Refs** Magic Bullet Looks, FilmConvert Nitrate, Dehancer, CineMatch, Nik Silver Efex, 3D LUT Creator, Apply LUT, Negative Lab Pro.
- **Contract** pointwise transform with declared input and output colour space. LUT files are data assets with their own colour tags. LC also wants "export this look as a LUT" and must refuse spatial work in a LUT. **Perf** P. **Saved** L, or D for a LUT pack. **UI** G, CP (wheels, curves). **Rights** bound image. **Portable** yes, all raster hosts (`pair/studio.md` P2 → L3).

#### K09 · Scopes, monitors and proof views
- Shows a measurement of the picture: vectorscope, waveform, histogram, false colour, separations, soft proof. **Hosts** EC, FC, PC, LC, PD, VC, DC. **Rows** 10 (PD 3, EC 2, FC 1, DC 1). **Refs** Lumetri Scopes replacement (`author-challenge.md` A4), Acrobat Output Preview, Quite Revealing, Prinergy Trap Viewer, Scopes panels.
- **Contract** a drop-oldest tap on the viewer output, reduced to a small signal, drawn as a series or image mark. Never delays playback. **Perf** P. **Saved** N. **UI** CP. **Rights** read the viewer output (a data grant, shown at consent). **Portable** all hosts with a viewer.

#### K10 · Particles and simulation
- Steps a system through time: particles, physics, fluids, cloth. **Hosts** EC, FC, AC, PC (ParticleShop), TC. **Rows** 15 (EC 5, AC 5, FC 3). **Refs** Trapcode Particular, Stardust, Plexus, Particle Illusion, Newton 4, ParticleShop.
- **Contract** deterministic state per step from a seed. Checkpoints, replay after seek, and a cache that survives a session. Emitters from layers, masks and lights. GPU instancing for the draw. **Perf** P with cache, O. **Saved** L plus sim cache; Newton bakes keys (B). **UI** G, CP, OV. **Rights** bound image, scene lights and camera, named layers. **Portable** EC and FC.

#### K11 · 3D and camera-aware effect
- Renders or places things using the scene camera and lights. **Hosts** EC, FC, PC (Vanishing Point). **Rows** 35 (EC 17, FC 13, PC 5). **Refs** Element 3D, Cineware, FreeForm Pro, SkyBox Studio, Real Lens Flares, Redshift and Octane (adjacent).
- **Contract** reads camera, lights and layer transforms at each sample time. Loads model and texture assets. Outputs colour plus depth so the host can composite it with its own 3D layers. **Perf** P, O. **Saved** L with asset references. **UI** G, CP (scene setup), OV. **Rights** scene read, picked model files. **Portable** EC first. FC only for camera-free variants.

#### K12 · Deep, AOV and Cryptomatte reader
- Uses render passes: depth, motion, normals, object IDs with coverage. **Hosts** EC, FC, PC. **Rows** 9 real (EC 4, PC 3, FC 2). **Refs** ProEXR Cryptomatte, Exr-IO, ProEXR, Lenscare depth of field, RSMB vectors.
- **Contract** typed auxiliary planes that bypass colour management. Integer IDs use exact lookup. A viewer pick writes a selection parameter. **Perf** P. **Saved** L. **UI** G, VT (pick). **Rights** aux planes of the bound layer. **Portable** any host whose importer keeps the planes.

#### K13 · Restoration, denoise, upscale and inpaint
- Heavy clean-up, often with a model. **Hosts** PC, EC, FC, LC. **Rows** 31 (PC 15, FC 7, EC 6, LC 3). **Refs** Neat Video, Topaz Photo AI, Gigapixel, DE:Noise, RE:Fill, Mocha Remove, Retouch4me, DxO PureRAW.
- **Contract** tiled or whole-frame compute with overlap. Optional window of other frames. A saved analysis profile. Output size may differ from input (upscale makes a new layer or document size). Local model files. **Perf** O, sometimes P. **Saved** L, or B as a new layer or derivative. **UI** G, CP (analysis region). **Rights** bound pixels, model assets, create layer. **Portable** all raster hosts, if GPU or native speed is available.

#### K14 · Compound effect builder
- One effect that holds a graph or stack of smaller effects. **Hosts** EC, FC, PC, LC. **Rows** 23 (EC 10, FC 6, PC 5, LC 2). **Refs** Sapphire S_Effect and S_Transition builders, Magic Bullet Looks, Filter Forge, FxFactory Pro, Flare Designer.
- **Contract** the instance stores a sub-graph as state. Inner parameters can be exposed as outer rows. A designer window shows a node canvas and a live preview. Graph edits are one undo each. **Perf** P. **Saved** L (large state). **UI** CP with node graph, G. **Rights** bound image. **Portable** wherever K01 runs, if the designer surface exists.

#### K15 · Adjustment layer and smart filter (live stack)
- The same transform as K01 placed in the host's non-destructive stack. **Hosts** PC, LC, FC and EC (adjustment layers), DC and VC (object effects). **Rows** 16 (PC 12, LC 3, FC 1); pkg P1 25. **Refs** Smart Filters, Nik as a smart filter, Camera Raw-class filter stages, adjustment layers.
- **Contract** record of plugin, version and params blob. The host applies the stack mask once, blends, reorders and caches. With the plugin missing the host keeps the last raster and blocks a wrong final export. **Perf** P. **Saved** L with fallback. **UI** G. **Rights** bound image. **Portable** by placement: the entry is K01, the placement is the host's.

#### K16 · Selection and mask generator
- Makes selections, masks or channels from the picture. **Hosts** PC, LC, TC. **Rows** 7 (PC 7); pkg P2 17. **Refs** Lumenzia, TK9, Raya Pro, AKVIS SmartMask, AKVIS Coloriage.
- **Contract** read channels, compute, write a selection, mask or alpha channel as one edit. Can record an action step for replay. **Perf** I. **Saved** B. **UI** CP. **Rights** read channels, write masks and channels. **Portable** PC and LC.

#### K17 · RAW develop stage and develop recipe
- A stage in the develop pipeline, or a tool that edits develop settings. **Hosts** LC, PC. **Rows** 25 (LC 23, PC 2); pkg L3 15. **Refs** Negative Lab Pro, DxO PureRAW, Bulk Develop Settings, Relative Adjustments, The Fader, LRTimelapse.
- **Contract** (a) a stage at a declared point: mosaic, linear or rendered, tied to a process version. (b) A recipe edit: a typed patch of develop values per photo version, absolute or relative, in a batch with one undo. **Perf** P for stages, I for recipes. **Saved** L (stage) or B (settings). **UI** G, CP. **Rights** read the stage input; write develop settings of chosen photos. **Portable** LC and PC for stages.

#### K18 · Multi-image merge and sheet
- Combines several pictures into one: HDR, focus stack, panorama, contact sheet, storyboard. **Hosts** LC, PC, FC, AC. **Rows** 12 (LC 5, PC 4, FC 3). **Refs** LR/Enfuse, Helicon Focus, Photomatix, Storyboarder, Photo Montage.
- **Contract** a job over an ordered, bounded set of image leases. One new derivative asset or layer and a receipt. No change to the masters. **Perf** O. **Saved** B. **UI** DL. **Rights** read chosen images, write one derivative. **Portable** LC, PC, AC (`portability.md` §8).

## B. Time and motion

#### K19 · Expression function and expression library
- A pure function, or a set of snippets, that the host's expression or formula evaluator can call. **Hosts** EC, FC, AC, MC (function graphs), LP (formula controller). **Rows** 11 (EC 9, MC 2); 192 rows mention expressions, formulas or scripts. **Refs** iExpressions, Expressionist, Ease and Wizz, Duik expressions, sd-sex function graphs.
- **Contract** value in, value out, no clocks or outside state, under the pinned replay profile. Or data: named snippets applied by a command. **Perf** P (evaluated every frame). **Saved** L (the expression text names the function) or B. **UI** —, or CP for a library. **Rights** none; reads only what the host expression passes in. **Portable** EC, FC, AC where the evaluator exists.

#### K20 · Keyframe assistant
- Edits keys the user selected: ease, stagger, copy timing, loop, bounce. **Hosts** EC, FC, AC, FG, LP (automation). **Rows** 38 (AC 13, EC 10, FC 6, LP 5, FG 4). **Refs** Ease and Wizz, EaseCopy, Motion Tools Pro, Flow (**added**), Stagger Tween, EaseCaddy.
- **Contract** read selected key segments as relative time (order, spans, easing). Propose `SetEase`, `ShiftKeys`, `InsertKey`. One undo. Never supplies an absolute time. **Perf** I. **Saved** B. **UI** CP with a curve control. **Rights** read and edit selected keys. **Portable** EC, FC, AC, LP (`portability.md` §6).

#### K21 · Rig and controller
- Builds a control structure: bones, IK, sliders that drive many properties. **Hosts** AC, EC. **Rows** 35 (AC 31, EC 4); pkg A3 25. **Refs** Duik, Joysticks 'n Sliders, Rubberhose, Smart Magnet Rig, KineFlex, TransPoser.
- **Contract** a command creates layers, parent links, effects, expressions and controller params in one undo. Afterwards the rig runs through host expressions, a host-evaluated blend, or a replayable solver. **Perf** I to build, P to evaluate. **Saved** B plus expressions, or L for a solver. **UI** CP, VT (pose). **Rights** read and write the chosen comp or symbol. **Portable** per app; pose data can transfer.

#### K22 · Shape and text animator
- Animates each character, word or shape by index. **Hosts** EC, FC, AC, DK. **Rows** 7 (EC 4, AC 2, FC 1). **Refs** TypeMonkey, Motype, text animators, Mask & Layer Splitter, Break Text Into Lines.
- **Contract** a function of (index, count, time, params) to transform, colour and opacity per unit. Needs glyph and shape geometry. **Perf** P. **Saved** L, or B as keys. **UI** G. **Rights** read the bound text or shape layer. **Portable** EC, FC, AC.

#### K23 · Title and motion-graphics template
- A ready design with a few exposed slots. **Hosts** FC, EC, DK. **Rows** 9 (FC 8, EC 1). **Refs** Title Studio, NewBlue Titler Pro, Motype, MOGRT packs, Animation Composer items.
- **Contract** data: a template with typed slots (text, colour, media, choice). Instanced as a clip or comp. Optional generator code behind it. **Perf** P. **Saved** L or B. **UI** G. **Rights** none, or picked media. **Portable** FC and EC if both read the template schema.

#### K24 · Caption, subtitle and transcript tool
- Works on timed text. **Hosts** FC, EC, SC, NC, DK. **Rows** about 9 (FC 5, NC 2, CA 2). **Refs** Captioneer, EZTitles, Text-Based Editing, Transcriptize, Transcription and Ink.
- **Contract** import and export caption formats. Transcript rows map to timeline ranges. Deleting words proposes ripple cuts. Speech-to-text is a local model job. **Perf** O for transcription, I for edits. **Saved** B. **UI** CP with a long windowed list. **Rights** read chosen audio; edit chosen sequence. **Portable** FC, SC, NC.

#### K25 · Timeline edit tool
- Changes the cut: trims, ripples, moves, multicam switches, silence removal, beat cuts. **Hosts** FC, SC, LP (playlist), AC. **Rows** 17 (FC 17); 27 rows carry the `timeline` tag. **Refs** Excalibur, AutoPod, BeatEdit 2, Shifter 3, Grave Robber, Syncaila, AutoCut.
- **Contract** read ordered items with exact clocks. Propose edits with a collision preview and a ripple policy. One undo. **Perf** I, O for analysis. **Saved** B. **UI** CP, DL. **Rights** read and edit the selected clips and touched tracks. **Portable** FC first; SC and LP for clip moves.

#### K26 · Marker, cue and audio-driven timing
- Finds or places points in time: beats, cues, chapters, lip-sync poses. **Hosts** FC, EC, SC, LP, AC, DK, NC. **Rows** 26 (FC 7, AC 6, DK 4, PT 4, SC 2). **Refs** BeatEdit, Timeline to Clip Marker Converter, Sound Sync, SmartMouth, Lipper, Cue Pro Connect.
- **Contract** analyse chosen audio pages, return a cue set in source samples, let the host map cues to markers, keys or pattern steps on a chosen target. **Perf** O then I. **Saved** B. **UI** CP. **Rights** read selected audio, write markers or keys. **Portable** FC, AC, LP, SC (`portability.md` §7).

#### K27 · Frame, exposure and symbol tool
- Frame-by-frame work: holds, exposures, symbol swaps, library clean-up. **Hosts** AC, PC (frame animation). **Rows** 39 (AC 32, PC 7); pkgs A1 20, A2 23, P7 2. **Refs** Tween Manager, Convert To Keyframe Advanced, Frame Extender, Multi Swap, AnimDessin2, Animator's Toolbar Pro.
- **Contract** relative exposure edits on a discrete frame grid. Symbol and library remap by stable ID. One undo across layers. **Perf** I. **Saved** B. **UI** CP. **Rights** selected layers, frames and library items. **Portable** AC and PC (`pair/studio.md` A1 → P7).

#### K28 · Playback script and interaction
- Behaviour stored in the document and run at play time: frame actions, prototype links, click steps. **Hosts** AC, FG, DK. **Rows** 11 (FG 5, AC 4, DK 2); pkgs A6 13, G4 14. **Refs** Code Snippets, Actions code wizard, Prototyper, Interactive Input Fields, HTML5 Canvas publish.
- **Contract** a replayable function with a pinned profile, or a bake. Export must include it or block. **Perf** P. **Saved** L with a deterministic profile, or B. **UI** CP. **Rights** own instance only. **Portable** low; each player differs.

## C. Vector and layout

#### K29 · Vector live effect
- A non-destructive change to an object's appearance. **Hosts** VC, ST, DC, FG. **Rows** 10 (VC 7, ST 3); pkg V2 17. **Refs** Phantasm, Stylism, AG Offset, Texturino, Phantasm Halftone, Stipplism.
- **Contract** paths and paint in, geometry and paint out. Re-run when the source path changes. Seeded. Expandable to plain objects. Bounded piece count. **Perf** I and P. **Saved** L with expand as fallback. **UI** G, OV handles. **Rights** the object it is attached to. **Portable** VC, ST, DC, FG.

#### K30 · Path operation
- A one-shot geometry change: offset, boolean, simplify, join, flatten, clean. **Hosts** VC, ST, FG, AC, CC, SO (sketches), PD, DC. **Rows** 61 (ST 23, VC 15, CC 7, SO 5, FG 3, PD 3). **Refs** VectorFirstAid, Concatenate, Offset Shapes, Boolean Tools, Express FLATTEN and BURST, DXF Spline To Polyline.
- **Contract** selected paths in, new or edited paths out, keeping curve type, direction, fill rule and stable IDs. One undo. **Perf** I. **Saved** B. **UI** DL or none. **Rights** read and edit the selection. **Portable** yes across all 2D geometry hosts (`pair/studio.md` V1 → G1).

#### K31 · Vector drawing and editing tool
- A tool the user drags on the canvas to draw or reshape. **Hosts** VC, ST, AC, FG, CC, MC (curves). **Rows** 33 (VC 14, ST 11, AC 4, CC 2); pkg V1 19. **Refs** InkScribe, VectorScribe, DynamicSketch, Reform, WidthScribe, Xtream Path 2.
- **Contract** pointer and pen samples in order. Host-drawn echo. Queries for nearby paths, snaps and segment IDs. One commit on release, none on cancel. **Perf** I at pointer rate. **Saved** B. **UI** VT, OV, options bar. **Rights** read nearby visible paths, edit within the gesture. **Portable** VC, ST, AC, FG.

#### K32 · Pattern, symmetry, scatter and hatch
- Makes many copies by rule. **Hosts** VC, ST, FG, CC, SO, DC, PC. **Rows** 40 (VC 11, SO 8, ST 7, PC 7, CC 4). **Refs** SymmetryWorks, MirrorMe, Stipplism, SUPERHATCH, Voronoi Studio, CADpatterns, Randomino.
- **Contract** a live or baked generator of instances from a seed and a rule, with a hard instance cap. Mirror tools keep copies linked. **Perf** I. **Saved** L or B. **UI** G, OV (axes). **Rights** selection or region. **Portable** all 2D geometry hosts.

#### K33 · Object generator
- Fills in content: barcodes, QR codes, icons, placeholder text and pictures, calendars, box templates. **Hosts** FG, VC, ST, DC, WC, DK, GC, NC, PD, CC. **Rows** 54 (FG 11, ST 10, VC 8, GC 6, NC 5, DC 4). **Refs** Dynamic Barcodes, QR4Office, Iconify, Lorem Ipsum, Content Reel, Calendar Wizard, InkscapeLasercutBox.
- **Contract** a form to native objects in one insert, or an owned object re-made from its params. Bundled or picked local data only. **Perf** I. **Saved** B, or OO. **UI** DL or CP. **Rights** insert at the selection. **Portable** high. The same generator can target every host with shapes and text.

#### K34 · Guides, grids, dimensions and labels
- Layout aids and measurements that follow the geometry. **Hosts** VC, DC, FG, ST, CC, SO, DK, AC, PC. **Rows** 93 (VC 18, SO 11, ST 12, CC 11, DC 13, FG 8). **Refs** GuideGuide, Better Grids, CADtools, SmartBalloons, SimpleDim, Specs Classic.
- **Contract** create guides and grids as host objects. Dimensions and labels are owned annotations keyed to geometry IDs; they update when the geometry moves. **Perf** I. **Saved** B (guides), OO (associative dimensions). **UI** CP, VT. **Rights** read geometry, write guides and an annotation layer. **Portable** by family; units and frames come from the adapter.

#### K35 · Styles, variables, tokens and components
- Manages the design system inside a file. **Hosts** FG, DC, DK, VC, WC, CA. **Rows** 77 (FG 30, CA 22, DC 13, VC 8, DK 4); pkg G2 22. **Refs** Tokens Studio, Styler, Batch Styler, Design System Organizer, Power Styles, ShapeStyles.
- **Contract** read and write style and variable collections with modes and aliases. Swap instances and keep the right overrides. Import and export token files. Show a diff, then apply as one transaction. **Perf** I. **Saved** B. **UI** CP. **Rights** chosen pages and libraries. **Portable** token data ports as a typed handoff; edits are per app.

#### K36 · Packaging, dieline and fold
- Works on cut and crease art and shows it folded. **Hosts** VC, ST, DC, PD, SO (sheet metal). **Rows** about 30 (VC 18, ST 10, PD 2); pkg V7 9. **Refs** Esko Studio, Origami, AiVPack, FoldUP! 3D, box and cone makers.
- **Contract** paths carry roles (cut, crease, bleed). Fold adjacency gives a mesh for a 3D viewer. Builders make parametric templates. **Perf** I. **Saved** B plus roles as metadata. **UI** CP with a 3D view. **Rights** read selected art. **Portable** VC, ST, DC.

#### K37 · Trapping, separations and inks
- Prepress work on inks and overlaps. **Hosts** VC, PD, DC, PC, ST. **Rows** 30 (VC 15, PD 10, PC 4); pkg V5 14. **Refs** Esko Trapper, PowerTrapper, White Underprint, Prinect Trap Editor, Channel Mapping.
- **Contract** read real inks, overprint and the adjacency graph of colour areas. Write an owned trap layer. Show separations. Cannot certify from a process preview. **Perf** O for traps, P for preview. **Saved** OO or B. **UI** CP. **Rights** read print art and inks, write one layer. **Portable** VC and PD.

#### K38 · Map and GIS
- Georeferenced drawing. **Hosts** CC, VC, GC, DK, LC (geotags), FG. **Rows** about 25 (CC 10, VC 3, GC 3, DK 3, LC 2). **Refs** MAPublisher, ArcGIS Maps, Map 3D toolset, Spatial Manager, Plex-Earth, Geoencoding Support, Map Chart.
- **Contract** coordinate frames and projections, attribute records per object, thematic styling by value, local tile or vector imports. Remote map services are refused. **Perf** I, O. **Saved** B plus records. **UI** CP. **Rights** picked local data, chosen objects. **Portable** CC and VC.

#### K39 · Font and glyph tool
- Works with fonts, glyphs and text on a path. **Hosts** DC, FG, VC, CC, WC, FC. **Rows** 26 (DC 10, FG 8, CC 3, VC 2). **Refs** Fontself Maker, Font Replacer, Better Font Picker, Suitcase auto-activation, ARCTEXT, TL Text Along Curve.
- **Contract** list fonts and axes, read glyph outlines, replace fonts in a scope, keep text on a curve as an owned object. Font activation is a host-only provider. **Perf** I. **Saved** B or OO. **UI** CP. **Rights** read font metadata; edit chosen text. **Portable** by family.

#### K40 · Diagram and connector tool
- Boxes joined by connectors that stay attached, with automatic layout. **Hosts** FG, DK, WC, NC, DC, CA, SO (schematics). **Rows** about 40 real of 77 keyword hits (SO 10, CA 10, WC 9, FG 8, NC 6). **Refs** Autoflow, Lucidchart Diagrams for Word, Data Visualizer (Visio), Pons for MindManager, Mermaid-class text-to-diagram (**added**).
- **Contract** nodes and edges with stable IDs. Connectors re-route when a node moves. Layout is a pure function of the graph. A text source can regenerate the picture. **Perf** I. **Saved** B as shapes, or OO with source text and a picture fallback. **UI** VT, CP. **Rights** insert and edit chosen objects. **Portable** high across document and design hosts.

## D. 3D, material and paint

#### K41 · Material graph node
- A node in a procedural texture graph: pattern, filter, blend, warp, splatter. **Hosts** MC, TC (filters and generators), PC (Filter Forge class). **Rows** 37 (MC 37); pkg M2 21. **Refs** Dete Node Pack, MV Substance nodes II, FX-Map, Shape Splatter, Tile Generator node, Dilate Erode Distance.
- **Contract** typed inputs (colour, grey, vector maps, values) to typed outputs at the graph's resolution. Tiling-safe. Seeded. Either a sub-graph of host nodes (data) or code with `plan` + `run`. **Perf** P on edit, O on export. **Saved** L in the graph; baked into a published material. **UI** G, graph ports. **Rights** own inputs only. **Portable** MC, TC, and K01 hosts through an image adapter.

#### K42 · Texture, mask and smart-material generator
- Makes wear, dirt, edges or a whole layered material from baked mesh maps. **Hosts** TC, MC. **Rows** 22 (MC 13, TC 9). **Refs** STW Edge Wear 2, Kizzle Splatter, Dirt generator, Panel and Vent Maker, Smart Masks, Substance Painterly Pack.
- **Contract** reads typed mesh maps (curvature, occlusion, position, normal, ID) with provenance, plus params. Returns a mask or a layer group. Re-runs when the bake changes. **Perf** P. **Saved** L, or D for a smart-material pack. **UI** G. **Rights** read the texture set's baked maps. **Portable** TC and MC (`portability.md` §9).

#### K43 · Baker
- Computes maps from meshes: normal, occlusion, curvature, thickness, ID. **Hosts** TC, MC. **Rows** 28 (TC 22, MC 6); pkg T5 20. **Refs** sbsbaker, World Space Normal Baker, Bake Map Linker, AutoBaker Pro, SurF Export Mesh Maps.
- **Contract** a job with high and low meshes, cage, UV tiles and output size. Emits typed maps with provenance and a receipt. Ray casting comes from a host kernel or GPU compute. **Perf** O. **Saved** B (maps) plus the bake settings. **UI** DL, progress. **Rights** read meshes, write maps of one texture set. **Portable** TC and MC.

#### K44 · Brush, brush engine and paint tool
- A stroke maker: stamp brushes, bristle and particle engines, smudge, clone, projection and fill tools. **Hosts** PC, TC, VC, AC, NC (ink), PD (ink), FG. **Rows** 63 (TC 26, VC 13, PC 13, NC 5, PD 2); family `brush` 20. **Refs** Grutbrushes, ParticleShop, DynamicSketch, Dynamic Stitch Brush, InkFlow, Projection Tool, Warp Projection, PikoBrush.
- **Contract** three levels. (a) Data: tips, dynamics and textures as a preset (`.abr` subset import). (b) Dab or stamp program: sample (position, pressure, tilt, speed, time) to dabs, host composites. (c) Full engine: reads the canvas under the stroke and writes tiles (smudge, mixer, particles). One stroke is one undo. Must be replayable from the recorded samples. **Perf** I at pen rate (120–240 samples per second; latency under one frame). **Saved** B. **UI** VT, G options, brush cursor OV. **Rights** write the active layer or channel inside the stroke bounds; read below it for (c). **Portable** presets everywhere; engines PC, TC, AC, NC.

#### K45 · Mesh, UV and geometry operation
- Edits or checks 3D geometry: import fix-up, UV tiles, decimate, print checks, displacement. **Hosts** TC, MC, SO, EC, CC. **Rows** 44 (TC 27, MC 9, SO 5, EC 3). **Refs** Mesh Importer, UV Tiles, 3D Printing Essentials, OD Tools, FreeForm Pro, DezignWorks.
- **Contract** mesh handles with attributes (positions, normals, UV sets, IDs). Proposes a new mesh version or a report. Bounded vertex counts. **Perf** O or I. **Saved** B. **UI** DL, OV. **Rights** read and replace the chosen mesh. **Portable** TC, MC, SO.

#### K46 · Viewport shader and 3D preview
- Changes how the 3D view looks: shading models, turntables, environment sets, render previews. **Hosts** TC, MC, SO, VC (packaging), EC. **Rows** 28 (TC 8, MC 4). **Refs** MaterialX PBR shader, ASK_Turntable, Marmoset Toolbag link, AKVIS Sketch preview, Storybook Viewport (CA).
- **Contract** a surface shader with declared texture inputs, or a camera path and environment as data. Needs author shader code in the viewer. **Perf** P. **Saved** D or view state only. **UI** viewer menu, G. **Rights** read the displayed material channels. **Portable** TC and MC.

#### K47 · Graph authoring aid
- Helps the user edit a node graph: auto layout, link helpers, duplicate removal, snippets. **Hosts** MC, EC and FC (node views), SC and LP (patchers), CA. **Rows** 10 (MC 7, CA 2, TC 1); pkg M1 11. **Refs** GraphAutoLayout, Blender Node Wrangler, BW Layout Graph, Node Snippets, Remove Duplicates.
- **Contract** read the graph projection (nodes, ports, links, frames, positions). Propose moves, connects, inserts. One undo. **Perf** I. **Saved** B. **UI** menu, shortcuts, CP. **Rights** edit the open graph. **Portable** any host that publishes a graph projection (`portability.md` §2).

#### K48 · Texture-set and layer-stack operation
- Batch edits on paint layers, channels, texture sets and UV tiles. **Hosts** TC, PC. **Rows** 29 (TC 29); pkg T1 26. **Refs** VG Painter Utilities, Texture Set Settings tools, Null Importer, Substance Painter Commander, Folder Exporter.
- **Contract** read the stack as a tree. Create, reorder, mask and fill layers. Set channels and resolution. One undo. **Perf** I. **Saved** B. **UI** CP. **Rights** edit the chosen texture sets. **Portable** TC, and PC for plain layer work.

#### K49 · Material publish and export preset
- Packs a material or texture set for another program. **Hosts** MC, TC. **Rows** 35 (MC 24, TC 10); pkgs M6 20, T6 11. **Refs** Publishing SBSAR, sbsrender, NVIDIA Texture Tools Exporter, Substance mipmaps exporter, Vray UDIM Legacy preset, Universal exporter.
- **Contract** a channel-packing recipe as data (which channel in which file, bit depth, naming, padding), or an encoder. A published material keeps stable input IDs and can be re-rendered headless. **Perf** O. **Saved** D (preset) and a staged file group. **UI** DL. **Rights** read the set, write to a picked folder. **Portable** TC and MC.

## E. Audio and music

#### K50 · Audio effect
- Changes sound on a track, bus or clip: EQ, dynamics, delay, reverb, saturation, pitch correction. **Hosts** SC, LP, FC, EC, AC, DK. **Rows** 79 (PT 38, SC 33, LP 5, FC 3); pkgs S1 25 and 20. **Refs** FabFilter Saturn 2, Soundtoys EchoBoy, AutoTune Pro 11, Linear Phase EQ, McDSP FutzBox, EchoRemover.
- **Contract** `prepare(rate, max block, layouts)` then `process(block)`. Reports latency and tail. Sample-accurate parameter events. Side-chain buses. True bypass. State blob. **Perf** RT. **Saved** L. **UI** G, CP with meters. **Rights** its own buses only. **Portable** every host with an audio lane.

#### K51 · Instrument
- Turns notes into sound: synths, samplers, drum machines. **Hosts** SC, LP. **Rows** 65 (SC 34, LP 26, PT 5); pkgs S2, B2 18. **Refs** Serum 2, Kontakt, Omnisphere 2, Harmor, u-he Diva, Sculpture, Superior Drummer 3.
- **Contract** note and controller events in, audio out. Polyphony and per-note expression. Several output buses. Sample streaming from disk off the audio thread. Very large state. Preset and content browser. Tempo and transport for internal sequencers. **Perf** RT, with no added latency when played live. **Saved** L. **UI** CP (full editor), keyboard and drop targets. **Rights** picked content folders, MIDI in from the host. **Portable** SC and LP.

#### K52 · MIDI and note effect
- Changes or makes note events: arpeggiator, chord, scale, humanise, scripted processors, pattern generators. **Hosts** LP, SC. **Rows** 86 (LP 46, SC 29, PT 11); pkg B1 19. **Refs** Scripter, Note Repeater, Riff Machine, Thesys, Cthulhu (**added**), BlueARP, Captain Chords.
- **Contract** events in, events out, with exact sample offsets, tempo and bar position. No audio. User scripts run under a time cap. **Perf** RT. **Saved** L. **UI** G, CP. **Rights** none. **Portable** SC and LP.

#### K53 · Piano-roll and pattern tool
- Edits selected notes or steps: quantise, strum, flam, randomise, LFO, arpeggiate. **Hosts** LP, SC. **Rows** 27 (LP 25, SC 2); pkg B3 20. **Refs** Piano roll Arpeggiator, Flam tool, Randomize tool, Quantizer, Riff Machine, Playbeat 4.
- **Contract** selected notes in (pitch, start, length, velocity, per-note values). A previewed proposal out. One undo. Relative timing only. **Perf** I. **Saved** B. **UI** DL with live preview, VT. **Rights** selected notes of the open pattern. **Portable** LP and SC; shares curves with K20.

#### K54 · Clip-attached processor
- Works on whole audio clips with random access, outside the real-time stream: pitch and time editing, alignment, spectral repair. **Hosts** SC, LP, FC. **Rows** 31 (SC 16, PT 10, LP 5). **Refs** Melodyne, VocAlign 7, Revoice Pro Link, RX Connect, Flex Time, Auto-Align Post (**added**).
- **Contract** the host shares the clip's audio, position, tempo map and edits. The plugin analyses once, keeps a per-clip model in the project, and renders changed audio in step with playback. It follows splits, moves and copies. **Perf** O for analysis, RT for playback. **Saved** L (per-clip data) with a rendered fallback. **UI** CP inside the clip editor. **Rights** read chosen clips. **Portable** SC, LP, FC. **No contract shape exists for this kind.**

#### K55 · Offline audio process and restoration
- Renders a selection to new audio: noise reduction, de-reverb, normalise, reverse, stem split. **Hosts** SC, FC, LP, EC. **Rows** 39 (PT 16, FC 14, SC 6); pkg S5 17. **Refs** iZotope RX, Clear, dxRevive Pro, DeRoom Pro, CrumplePop removers, AudioSuite renders.
- **Contract** selected range plus handles in. New clip version out. Preview loop before commit. One undo. **Perf** O. **Saved** B. **UI** DL, CP (spectral view). **Rights** read and replace chosen clips. **Portable** every audio host.

#### K56 · Audio analysis
- Measures sound and returns data: tempo, key, beats, transients, loudness, similarity. **Hosts** SC, LP, FC, AC. **Rows** 45 (SC 19, LP 12, PT 8, FC 6). **Refs** Mixed In Key, BeatEdit 2, Match EQ, Dynameter, LM-Correct, XO similarity map.
- **Contract** a job over audio pages. Result is a typed artifact (tempo map, cue set, key tag, curve) that the host can map to markers, automation or metadata. **Perf** O. **Saved** analysis artifact, or B after mapping. **UI** CP. **Rights** read chosen audio. **Portable** all audio hosts (`portability.md` §7).

#### K57 · Meter and analyser
- Shows the signal live: level, loudness, spectrum, phase, surround view. **Hosts** SC, LP, FC, EC. **Rows** 51 (SC 21, PT 16, LP 12, FC 2); pkg S6 15. **Refs** Voxengo SPAN, NUGEN VisLM, Halo Vision, Loudness Meter, Pro-L 2 metering, iZotope Insight (**added**).
- **Contract** a tap that never changes or delays audio. Reduced data crosses to the UI at display rate. Loudness history is saved for reports. **Perf** RT tap, P display. **Saved** L (settings), optional report. **UI** CP (host meter and series components). **Rights** read its bus. **Portable** all audio hosts.

#### K58 · Spatial and surround processor
- Pans, upmixes or renders multichannel and object audio. **Hosts** SC, FC. **Rows** 32 (PT 23, FC 6, SC 3); pkg S7 23. **Refs** Dolby Atmos Music Panner, Spanner, Halo Upmix, 360pan suite, Waves Nx, MPEG-H renderer.
- **Contract** K50 plus channel layouts up to 9.1.6, object position metadata as an automation stream, and a monitoring stage. The renderer is a host stage. **Perf** RT. **Saved** L. **UI** CP with a puck overlay in the viewer. **Rights** its buses; viewer overlay. **Portable** SC and FC.

#### K59 · Modulator and automation source
- Makes a control signal that drives other parameters: LFO, envelope follower, formula, step shaper. **Hosts** LP, SC. **Rows** 32 (LP 17, SC 11, PT 4); pkg B4 14. **Refs** Fruity Formula Controller, Envelope Controller, LFOTool, MidiShaper, ShaperBox 3, Modulator MIDI FX.
- **Contract** outputs a control value per block or per sample. The user links it to targets. The host owns the links, applies depth and shows the modulated value. **Perf** RT. **Saved** L plus host links. **UI** G, CP (curve). **Rights** none itself; the link grants the target. **Portable** LP and SC; EC and AC could take the same source as a property driver.

#### K60 · Chain host, rack and modular
- A plugin that holds other plugins and wires them. **Hosts** LP, SC. **Rows** 18 (SC 9, LP 8, PT 1). **Refs** Patcher, PatchWork, StudioRack, Snap Heap, Reaktor, Phase Plant, Plug'n Script.
- **Contract** a typed graph (audio, event, control ports) of child entries. Children keep their own grants, state and windows. The parent reports summed latency. **Perf** RT. **Saved** L (graph plus child states). **UI** CP with node graph and nested child surfaces. **Rights** none beyond the children's. **Portable** LP and SC. **Blocked by the no-plugin-to-plugin rule.**

#### K61 · Routing, sync and external I/O utility
- Moves signals between places or locks to a clock: side-chain senders, multi-out drums, external instrument, hardware insert, timecode and click generators. **Hosts** SC, LP, FC. **Rows** 58 (LP 19, SC 24, PT 15). **Refs** External Instrument, I/O utility, MIDI Out, Dolby LTC Generator, rtpMIDI, FPC multi-out.
- **Contract** declares extra buses and their layouts. Reads transport, tempo and timecode. Hardware ports and round-trip latency belong to the host. **Perf** RT. **Saved** L. **UI** G. **Rights** named ports through a host device grant. **Portable** SC and LP.

#### K62 · Slicer and sample tool
- Cuts audio into pieces and maps them to notes, or browses samples by sound. **Hosts** LP, SC. **Rows** 11 (LP 8, SC 3); pkg B5 12. **Refs** Slicex, Edison, DirectWave, XO, Atlas 2, Quick Sampler.
- **Contract** read a clip, find slice points, create a zone map or pattern. Drag results onto tracks. A similarity map is a saved analysis artifact. **Perf** O then I. **Saved** B, or L inside an instrument. **UI** CP with waveform. **Rights** chosen audio, picked sample folders. **Portable** LP and SC.

## F. Text and documents

#### K63 · Text checker
- Finds problems in prose: spelling, grammar, style, terminology, legal citations. **Hosts** WC, MA, DK, NC, DC, FG, GC, PD, CA, FC (captions). **Rows** 55 (WC 16, FG 6, CA 6, MA 5). **Refs** Grammarly, LanguageTool, ProWritingAid, BriefCatch, Antidote (**added**), Code Spell Checker, Stilus.
- **Contract** the host sends changed paragraph ranges after each committed edit. The plugin returns findings with ranges, messages and replacement proposals bound to a revision. The host draws the marks and drops stale ones. **Perf** K: findings for visible text within about 300 ms, never blocking typing. O for a whole document. **Saved** N; user word list in storage. **UI** host underlines, context menu, findings panel. **Rights** read text of the open document. **Portable** every host with text. The strongest cross-app case after K01.

#### K64 · Rewrite, translate and generate provider
- Offers new text for a selection: tone change, summary, translation, draft. **Hosts** WC, MA, DK, NC, GC, PD, DC, FG, EC, SO. **Rows** 53 (WC 9, DK 7, EC 6, SO 5, MA 4). **Refs** Writefull, Translator for Outlook, Translation AIgent for InDesign, Copilot in Excel, Claude for PowerPoint, DeepL (**added**).
- **Contract** selection and bounded context in. One or more proposals out, shown as a diff. Language tags kept. Runs on a local model or a host-owned service. **Perf** O, streamed. **Saved** B. **UI** CP, DL. **Rights** read the selection; model asset. **Portable** every host with text.

#### K65 · Citation and reference manager
- Inserts citations and keeps a bibliography in step. **Hosts** WC, NC, DK, DC. **Rows** 23 (WC 17). **Refs** Zotero, EndNote Cite While You Write, Paperpile, Citavi, Litera Best Authority, Pandoc citeproc.
- **Contract** citation clusters are owned fields with stable IDs and locators. A refresh transaction renumbers every cluster and rebuilds the bibliography in one undo. Styles are data. The library is a picked local file. **Perf** I to insert, O to refresh. **Saved** OO with plain-text fallback. **UI** DL (search), CP. **Rights** read and write its own fields; picked library file. **Portable** WC, NC, DK, DC.

#### K66 · Field, live object, equation and form
- Content that recomputes or is edited in its own editor: date and property fields, equations, embedded diagrams, form fields. **Hosts** WC, DC, DK, GC, NC, PD, FG, CC, MA. **Rows** 66 (WC 13, FG 10, DC 8, CC 6, GC 6, NC 5). **Refs** MathType, MathTools, RTEXT, Lee Mac Areas to Field, DataPoint, Interactive Input Fields, FDFMerge.
- **Contract** an owned inline or floating object with typed source data, an update rule, a fallback picture or text, and a spoken alternative. Double-click opens the plugin's editor. Fields may read named document values. **Perf** I; E when refreshed on save or print. **Saved** OO. **UI** DL or CP editor. **Rights** own object; declared document values. **Portable** all document hosts.

#### K67 · Template, snippet and content library
- Ready-made content to insert: slides, pages, building blocks, signatures, brand assets. **Hosts** DK, MA, WC, DC, PD, GC, NC, FG. **Rows** 68 (DK 16, MA 14, WC 10, DC 7, PD 6). **Refs** empower Suite, Templafy, officeatwork Slide Chooser, CodeTwo Signatures, Brandfetch, Template Notebook.
- **Contract** data with typed slots. Insert maps styles and theme to the target. MA signatures insert on a compose event. **Perf** I. **Saved** B. **UI** CP browser. **Rights** insert at the selection; picked library folder. **Portable** by family. Shared libraries over a network are refused.

#### K68 · Structure builder
- Builds contents lists, indexes, numbering, cross-references and page links from the document's structure. **Hosts** WC, DC, NC, PD, DK. **Rows** 38 (NC 12, WC 9, DC 7, PD 5, DK 5). **Refs** IndexMatic, TOCBuilder, AutoBookmark, DocXtools Numbering, Create Index Page, Gem for OneNote.
- **Contract** read headings, styles and anchors. Generate an owned range or bookmarks. Refresh on demand or on save. **Perf** O for long documents. **Saved** OO or B. **UI** DL. **Rights** read structure, write its own range. **Portable** WC, DC, NC, PD.

#### K69 · Compare, diff and history
- Shows what changed between two versions and helps merge. **Hosts** WC, GC, DK, PD, DC, CC, CA. **Rows** about 30 real of 78 keyword hits. **Refs** Word Compare and Merge, Spreadsheet Compare, Slidewise, History (DTP Tools), Workshare (**added**), Spreadsheet Inquire.
- **Contract** two revisions or two documents in. A typed diff out. A review surface lists changes. Accepting one is an edit proposal. **Perf** O. **Saved** N, or a report. **UI** CP, OV. **Rights** read two chosen documents. **Portable** by family. Needs more than one read scope (`portability.md` §1).

#### K70 · Comment, review and approval provider
- Adds notes and review state bound to places in the work. **Hosts** every app; strongest in PD, FC, FG, WC, DK, CC. **Rows** 36. **Refs** Annotations (DTP Tools), Bluebeam for AutoCAD, Frame.io (snapshot import), DesignDoc, Asana for Outlook, ONLYOFFICE reviewing.
- **Contract** the host owns threads and anchors. A plugin creates, imports, exports and tags annotations, and upserts markers bound to a version. Sending to a service is refused; local review files are allowed. **Perf** I. **Saved** host annotations (B). **UI** CP, OV pins. **Rights** read anchors, write annotations. **Portable** all hosts through one annotation contract.

#### K71 · Redaction and sanitise
- Finds and permanently removes sensitive content. **Hosts** PD, WC, DK, GC, MA, CA, FC. **Rows** 21 (PD 7, CA 5, WC 4, DK 2). **Refs** AutoRedact, Redax, MaskIt, Acrobat Sanitize Document, Word Document Inspector, FrameScrub.
- **Contract** a job finds candidates (patterns, lists, model). The user reviews marks. The host applies the removal and proves the content is gone from text, images, metadata and hidden layers. A receipt lists what was removed. **Perf** O. **Saved** B, irreversible after save. **UI** CP list, OV marks. **Rights** read all content of one document; propose marks. **Portable** document hosts.

#### K72 · Accessibility checker, tagger and reading aid
- Checks and repairs structure for assistive technology, simulates low vision, reads text aloud. **Hosts** WC, PD, DC, DK, FG, CA, GC. **Rows** 85 (WC 12, CA 12, PD 11, FG 17, DC 8, DK 4). **Refs** MadeToTag, PAC, axe for Designers, Stark, ALT-Text for InDesign, Acrobat Accessibility Checker, WordTalk.
- **Contract** read the structure tree, reading order, alternative text, colours and contrast pairs. Findings with fix proposals. Vision simulation is a viewer filter. Reading aloud uses the host speech service. **Perf** K for live checks, O for full audits. **Saved** B (tags, alt text). **UI** CP, OV. **Rights** read document structure. **Portable** all document and design hosts.

#### K73 · Data merge and variable publishing
- Fills a layout from records: mail merge, catalogues, price lists, variable print, versioned video. **Hosts** DC, WC, MA, DK, FG, PD, LC, EC, SO. **Rows** 48 (DC 11, LC 9, FG 5, PD 5, SO 5). **Refs** EasyCatalog, DataLinker, Dataclay Templater, PPTools Merge, data.to.design, Prinect VDP Editor.
- **Contract** a picked record source, a template with bound fields, a preview of record N, then a bounded batch that makes pages, documents or renders. Linked fields keep a record key so they can be compared and updated later. One receipt per row. **Perf** I preview, O batch. **Saved** L links (field to record key), B output. **UI** CP grid, drag to canvas. **Rights** picked data file, edit chosen frames, write to a picked folder. **Portable** high. One of the eleven portability proofs.

#### K74 · Find and replace engine
- Rule-based search and change across text, styles, colours or objects. **Hosts** DC, NC, WC, AC, VC, FG, DK. **Rows** 23 (DC 8, NC 7, AC 3). **Refs** FindChangeByList, GREP Query Manager, ReplacePro, Find and Replace Colors, FindReplace (Astute), Kutools Batch Replace.
- **Contract** a saved query list as data. A scope. A windowed list of matches. Apply all as one undo. **Perf** O for big scopes. **Saved** B; queries D. **UI** CP. **Rights** read and edit the chosen scope. **Portable** by family.

#### K75 · Recognition: OCR and handwriting
- Turns pictures of text or ink into text with positions. **Hosts** PD, NC, WC, LC, VC, FC. **Rows** 13 (NC 6, PD 2, WC 2). **Refs** ABBYY FineReader PDF, Acrobat Recognize Text, MyScript Notes, Text Recognition (Esko), Onetastic Image Utilities.
- **Contract** image region or ink strokes in. Text runs with boxes and confidence out. The host adds a hidden text layer or replaces ink. Local model. **Perf** O. **Saved** B. **UI** DL. **Rights** read chosen pages; model asset. **Portable** all hosts with images or ink.

#### K76 · Signing, encryption and rights
- Digital signatures, message encryption, sensitivity labels. **Hosts** PD, MA, WC, GC. **Rows** 22 (MA 9, PD 6, WC 5). **Refs** Acrobat Sign, DocuSign for Outlook, Virtru, Purview sensitivity labels, SecuritySetter.
- **Contract** host-only by decision (`coverage.md`). A plugin may start the host's flow and read the result state. It never holds keys or sends data. **Perf** I. **Saved** host state. **UI** host dialog. **Rights** none for plugins. **Portable** not applicable.

## G. Data and spreadsheets

#### K77 · Formula function
- A named function usable in cell formulas. **Hosts** GC; also table formulas in NC, WC, DC and expressions in EC, FC. **Rows** 39 (GC 36, NC 2, DC 1). **Refs** Excel Labs, Bloomberg BDP, ModelRisk, PyXLL functions, Linked data types, Analysis ToolPak.
- **Contract** typed arguments (scalars, ranges, arrays) to a value, array or error. Pure by default. Flags for volatile, async (pending then value) and streaming. Argument help for the formula bar. Thousands of calls per recalculation. **Perf** recalculation; a keystroke can trigger it. **Saved** L (the formula names the function) with the last value as fallback. **UI** —. **Rights** only what the arguments pass. **Portable** GC, NC, WC, DC tables; EC expressions for the pure subset.

#### K78 · Data connector and query
- Brings outside data in as a table and keeps it refreshable. **Hosts** GC, DC, CC, DK, NC, FG, WC. **Rows** 80 (GC 22, DC 9, CC 9, DK 6, NC 6, FG 5). **Refs** Power Query, XL-Connector, Spreadsheet Server, CI HUB Connector, ArcGIS for AutoCAD, EasyCatalog Enterprise Data.
- **Contract** a source definition, a recorded step pipeline, a refresh job off the UI thread, and a bound table with a saved snapshot. Credentials are held by the host. Local files work. Network and ODBC sources are refused today, so the snapshot goes stale. **Perf** O. **Saved** L (query plus snapshot). **UI** DL or CP (step editor with preview grid). **Rights** picked files; network or native helper if ever allowed. **Portable** all hosts with tables.

#### K79 · Chart type
- A new kind of chart. **Hosts** GC, DK, WC, DC, FG, VC, CC. **Rows** 49 (GC 16, DK 15, CC 5, FG 4, VC 3). **Refs** think-cell, Mekko Graphics, Zebra BI, Peltier Tech Charts, Vizzlo, Datawrapper.
- **Contract** a dataset binding with stable series IDs in. A retained scene of marks, labels and handles out. The chart is an owned object with a picture fallback. Labels are editable in place. It can live in another Craft app and refresh from the source range. **Perf** I. **Saved** OO. **UI** in-place handles, G, CP. **Rights** read its bound data. **Portable** high. One of the eleven portability proofs.

#### K80 · Solver, simulation and statistics
- Runs a model over the workbook: optimisation, Monte Carlo, regression, forecasting. **Hosts** GC. **Rows** 21 (GC 21). **Refs** Solver, @RISK, Crystal Ball, Analytic Solver, OpenSolver, XLSTAT, StatTools.
- **Contract** reads a model definition, runs many trial recalculations on a forked copy of the calc engine, writes the chosen result as one edit, and adds report sheets. Distribution functions take a sampling context. **Perf** O. **Saved** B plus the model as project data. **UI** DL, CP, progress. **Rights** read and write chosen ranges. **Portable** GC only.

#### K81 · Audit and dependency trace
- Explains how values are produced. **Hosts** GC, MC (graph dependencies), FG, CA. **Rows** 27 (GC 12, CA 7, MC 5, FG 3). **Refs** Arixcel Explorer, PerfectXL, Spreadsheet Detective, RefTreeAnalyser, Spreadsheet Inquire.
- **Contract** read the dependency graph (precedents, dependents, formula text). Return findings and draw overlay arrows. **Perf** I, O for full audits. **Saved** N or a report. **UI** CP, OV. **Rights** read formulas of the workbook. **Portable** any host with a dependency graph.

#### K82 · Range and table utility
- Everyday bulk edits on cells and tables. **Hosts** GC, NC, WC, DK, DC. **Rows** 42 (GC 18, NC 11, WC 11, DK 2). **Refs** ASAP Utilities, XLTools, Kutools, Sort Table, Fuzzy Lookup, Active Tables.
- **Contract** selected range in, bounded batch of cell edits out, one undo, per-row receipts for large batches. **Perf** I. **Saved** B. **UI** menu, DL. **Rights** edit the selection. **Portable** all hosts with tables (`portability.md` §10).

#### K83 · Metadata, attribute and keyword tool
- Reads and writes descriptive data on files and objects. **Hosts** LC, CC, NC, DC, TC, SO, PD, FC, PC. **Rows** 131 (LC 21, CC 16, NC 10, DC 9, TC 8, SO 8). **Refs** Metadata Viewer, List View, AutoMetadata, Express Tools XDATA, BOM+, Any Tag.
- **Contract** typed metadata schemas (EXIF, IPTC, XMP, custom properties, object attributes). Batch edits with one undo. Plugin-private data per object with a size cap. **Perf** I, O for batches. **Saved** B. **UI** CP. **Rights** read and write metadata of chosen items. **Portable** by schema, wide.

## H. CAD and geometry

#### K84 · CAD command
- A named command run from the command line, with prompts. **Hosts** CC, SO, ST. **Rows** 30 (CC 27, SO 3). **Refs** AutoCAD Express Tools (BURST, FLATTEN, TXT2MTXT), Lee Mac Incremental Numbering, Layer Director, DotSoft ToolPac.
- **Contract** a registered name. Typed prompts in sequence: point, distance, entity, keyword, text. A transient preview while prompting. One transaction at the end. Replayable from a script file with the same answers. **Perf** I. **Saved** B. **UI** command line, VT prompts, OV preview. **Rights** read picked entities, edit the drawing. **Portable** CC, SO sketches, ST.

#### K85 · Object snap, pick filter and grip
- Adds snap points, selection filters or drag handles. **Hosts** CC, SO, ST, VC. **Rows** 32 (ST 11, SO 10, VC 7, CC 4). **Refs** dynamic block grips, Nifty Dogbone picks, VectorScribe handles, InkScribe, CloudWorx snap to points.
- **Contract** while the pointer moves, the host asks a provider for candidates inside a small region. The provider answers from pre-declared geometry, not by running guest code per pointer event where it can be avoided. Grips belong to owned entities. **Perf** I, inside one pointer sample. **Saved** N. **UI** OV markers. **Rights** read geometry near the cursor. **Portable** CC, SO, ST, VC.

#### K86 · Custom entity and object enabler
- A new kind of drawing object with its own data and behaviour: walls, doors, arc text, planting symbols, pipe runs. **Hosts** CC, SO, ST. **Rows** 14 (CC 13, SO 1). **Refs** AutoCAD Architecture objects, ARCTEXT, Smart Blocks, Land F/X Planting, CADWorx Plant, TL Text Along Curve.
- **Contract** an owned object with typed data, style tables, display representations per view direction and scale, snap points, grips, inspector rows and an explode-to-plain-geometry fallback. With the plugin missing, the host shows cached graphics and keeps the raw data. **Perf** I; regeneration must be fast for thousands of instances. **Saved** OO. **UI** VT, OV grips, G. **Rights** own objects; read the geometry they reference. **Portable** CC and SO; VC and DC could host the same model.

#### K87 · Constraint, parametric rule and reactor
- Keeps geometry or text correct when something else changes. **Hosts** SO, CC. **Rows** 21 (SO 12, CC 9). **Refs** block constraints, Lee Mac Associative Textbox, Bounding Box Reactor, Areas to Field, ParkCAD, Parameter I/O.
- **Contract** a rule declares what it watches. The host re-runs it inside the same transaction as the change, in a fixed order, with a loop guard. The result is a proposal the host applies. **Perf** E. **Saved** L (rule instance on the object). **UI** G. **Rights** read watched objects, write its own target. **Portable** CC and SO; the same idea as K29 in vector hosts.

#### K88 · Feature generator and standard parts
- Makes model features or whole parts from parameters: gears, dogbones, fasteners, moulds, sheet-metal features. **Hosts** SO, CC. **Rows** 35 (SO 31, CC 4). **Refs** FMGears, Helical Gear Generator, Nifty Dogbone, SolidParts, IMOLD, Logopress Flatten.
- **Contract** params and picked references in. A feature in the history tree out, built from host solid-modelling operations. It regenerates when inputs change and reports failure with a reason. Part libraries are data. **Perf** I to O. **Saved** L feature, or B geometry. **UI** DL, VT picks, OV preview. **Rights** read picked faces and edges; add features. **Portable** SO; CC for 2D parts.

#### K89 · Nesting and sheet layout
- Places many parts on sheets to save material. **Hosts** ST, SO, VC, PD, DC. **Rows** 23 (ST 12, SO 3, PD 3, VC 2). **Refs** Deepnest, SVGnest, ProNest, True Nest, i-cut Layout, CuttingOptimization.
- **Contract** part outlines, counts, sheet sizes, spacing and rotation limits in. Placements and a yield report out. The host applies them as a layout. Cancel returns the best result so far. **Perf** O. **Saved** B. **UI** DL, preview. **Rights** read chosen parts, write a layout. **Portable** ST, SO, VC (`portability.md` §11).

#### K90 · CAM, toolpath and cut plan
- Plans how a machine makes the part. **Hosts** SO, ST, CC, VC. **Rows** 31 (SO 15, ST 8, CC 4, VC 4). **Refs** SolidCAM, hyperMILL, BobCAM, SWOOD CAM, LightBurn, Cutting Master 5.
- **Contract** operations are owned objects tied to geometry, with setups, tools, stock and an out-of-date flag. A simulation view. A post-processor is an exporter that writes machine code to a picked file. Talking to the machine is refused. **Perf** O. **Saved** OO. **UI** CP tree, OV paths, viewer simulation. **Rights** read the model, write a picked file. **Portable** SO and ST.

#### K91 · BOM, schedule and data extraction
- Builds tables from the model: parts lists, door schedules, block counts. **Hosts** SO, CC, ST, VC. **Rows** 29 (SO 12, CC 12, ST 3). **Refs** AutoCAD Data Extraction, Lee Mac Block Counter, Bommer, OpenBOM, CustomWorks, SmartBalloons.
- **Contract** query objects and attributes. Produce a live table object keyed to object IDs, and an export. Balloons are owned annotations. **Perf** I to O. **Saved** OO table. **UI** DL, CP. **Rights** read attributes, write one table. **Portable** CC and SO; GC as a typed handoff target.

#### K92 · Point cloud and scan
- Very large measured data as an object. **Hosts** CC, SO. **Rows** 8 (CC 4, SO 4). **Refs** Leica CloudWorx, FARO As-Built, Undet, Geomagic, RevWorks, Raster Design.
- **Contract** an out-of-core entity with level-of-detail streaming from a picked file, slice planes, snaps to points and fitting tools that propose geometry. **Perf** P for display, O for fitting. **Saved** OO reference to the file. **UI** OV, CP. **Rights** read a picked file by range. **Portable** CC and SO.

#### K93 · Discipline toolset and engineering analysis
- A suite for one trade: architecture, electrical, piping, landscape, tolerance or flow analysis. **Hosts** CC, SO. **Rows** 35 (CC 20, SO 15). **Refs** AutoCAD Architecture, AutoCAD Electrical, Design Master HVAC, AutoTURN, CETOL 6σ, Advance Steel.
- **Contract** not a new contract. It is K84 + K86 + K87 + K91 + K127 in one package with shared project data and standards tables. Analysis is a job with a report. **Perf** mixed. **Saved** OO, L, B. **UI** CP, VT. **Rights** the union, shown per entry. **Portable** per app. Tests that one package can hold many entries that share saved data.

#### K94 · Design automation and configurator
- Makes variants from rules without a person. **Hosts** SO, CC, TC, DC, EC. **Rows** 20 (SO 14, TC 5, CC 1). **Refs** DriveWorks Pro, Tacton Design Automation, RESIZER360, SmartDrawings, Templater.
- **Contract** a rule set and template. A form collects inputs. A headless batch regenerates models and drawings and stages an artifact group with one receipt per variant. **Perf** O. **Saved** D rules, B outputs. **UI** DL form, CP rule editor. **Rights** read a template, write to a picked folder. **Portable** SO; the batch shape is shared with K73.

## I. Print and PDF

#### K95 · Preflight rule and profile
- Checks a file against print or archive rules and can fix it. **Hosts** PD, DC, VC, ST, DK. **Rows** 32 (PD 14, DC 9, ST 3). **Refs** PitStop Pro, FlightCheck, InPreflight, pdfaPilot, Prinect PDF Toolbox, Check PDF Standards.
- **Contract** rules run over an object projection (pages, fonts, images, inks, boxes, transparency). Findings carry locations. A fix is an explainable patch plan the user approves. Profiles are data. **Perf** O; K for live preflight in DC. **Saved** N plus a report; B for fixes. **UI** CP, OV. **Rights** read the whole document. **Portable** PD, DC, VC.

#### K96 · Imposition
- Arranges pages on press sheets. **Hosts** PD, DC. **Rows** 10 (PD 5, DC 5). **Refs** Quite Imposing Plus, IDImposer, Imposer11, Fiery Impose, PDF Snake, Print Booklet.
- **Contract** a sheet plan (page order, creep, bleed, marks, both sides). A per-side preview. A new document as output; the source is untouched. **Perf** O. **Saved** B in a new file; plan D. **UI** DL with preview. **Rights** read one document, write one new document. **Portable** PD and DC.

#### K97 · PDF page and document tool
- Page-level work: split, merge, bookmarks, links, stamps, flatten, resize, portfolios. **Hosts** PD. **Rows** 19 (PD 19). **Refs** AutoBookmark, AutoSplit, AutoPagex, Bookmarker, Flattener, MediaSizer, AutoPortfolio.
- **Contract** read pages, outlines, links and boxes. Propose page operations and annotation edits. Bounded batches with receipts. **Perf** I to O. **Saved** B. **UI** DL. **Rights** edit one document; write new files to a picked folder. **Portable** PD; DC for page tools.

#### K98 · Plot, print and RIP output
- Sends work to paper, plotters or cutters. **Hosts** CC, ST, DC, VC, MA, GC. **Rows** 21 (ST 6, DC 5, CC 4). **Refs** Output Factory, MadeToPrint, plot style tables, Plotter Configuration, PLT2DWG, MailCraft Print.
- **Contract** the device belongs to the host. A plugin supplies page setups, plot styles and job lists as data, and may start a host print job. **Perf** O. **Saved** D presets. **UI** DL. **Rights** none for the device. **Portable** by family.

#### K99 · Colour management and profile tool
- Works with profiles, conversions and ink mapping. **Hosts** PD, PC, VC, DC, LC, TC. **Rows** 9. **Refs** Color Engine (Esko), Prinect Color Editor, Quite A Box Of Tricks, Pantone Connect, Datacolor Spyder, Coolorus.
- **Contract** read document and object profiles and inks. Convert with a host transform. Swatch books are data. Measuring devices are host-only. **Perf** I to O. **Saved** B. **UI** CP. **Rights** read and edit colour definitions. **Portable** all colour-managed hosts.

## J. Workflow and automation

#### K100 · Command and action
- One named thing the user runs from a menu, button or key. **Hosts** every app. **Rows** 127 (family `action`: MA 28, LC 13, DK 8, PD 8). **Refs** Smart Layer Lock, PPT Productivity, XLTools, Any Preset, SecuritySetter, FX Console.
- **Contract** `invoke(selection, params) → proposal`. Enabled state comes from a host-evaluated rule. One undo. Repeatable. Usable as a macro step. **Perf** I. **Saved** B. **UI** menu, palette, optional DL. **Rights** selection scope by default. **Portable** per family; the base of every other editing kind.

#### K101 · Macro, recorder and script runner
- User-made automation: recorded steps, action lists, small scripts. **Hosts** every app; strongest in GC, CA, MC, PC, EC, CC. **Rows** 89 (GC 14, CA 9, MC 7). **Refs** Office Scripts, Automation Blocks, AutoMacro, Apple Shortcuts, Batch and droplets, Action Recorder, Python Editor.
- **Contract** two levels. (a) A step list of typed commands with saved params, replayed by the host. (b) A scripting language that calls typed host commands. A language runtime can be a Wasm guest, but it can only reach what its package was granted. **Perf** I to O. **Saved** D (the macro). **UI** CP editor, recorder. **Rights** the union of the steps, shown to the user. **Portable** steps port where the commands exist.

#### K102 · Batch and headless run
- Runs work over many files or items with no window. **Hosts** every app. **Rows** 192 keyword hits (not a class of its own; it is a way to run other kinds). **Refs** aerender, nexrender, sbsrender, PitStop Server, Output Factory Server, SAT Batch Tools, Redax Enterprise.
- **Contract** the same entries run from a job list or a command-line host. No prompts. Inputs and outputs are explicit folders. Every item has a receipt. Grants are given ahead of time. **Perf** O. **Saved** B outputs. **UI** — (progress only). **Rights** picked inbox and outbox. **Portable** all.

#### K103 · Event hook, reactor and scheduled task
- Runs when something happens: open, save, export, selection change, item added, a time. **Hosts** every app. **Rows** 113 (DC 13, MA 18, CC 11, MC 6, EC 5). **Refs** Snapshot on Export, Folder Watch, InCatalog triggers, TinyPNG on export, Boomerang, TPG LR Backup, MailCraft Snooze.
- **Contract** a declared event with a typed payload and a deadline. Before-events can add findings or block with a reason. After-events can propose edits or start a job. Timers and folder watching are host services. **Perf** E. **Saved** N. **UI** notification. **Rights** per event, shown at consent. **Portable** by event name.

#### K104 · Organiser: rename, clean, relink, package
- Tidies a project: rename by rule, purge unused, relink missing files, collect for hand-off. **Hosts** every app. **Rows** 120. **Refs** Auto Name Package, BatchPurge, Design System Organizer, Name Manager, Sort Sections, Cleanup Tool, Collect Files class tools.
- **Contract** read the project tree and asset references. Propose bulk renames, deletes and relinks with a preview list. Package writes a folder with a manifest. **Perf** I to O. **Saved** B. **UI** CP list. **Rights** read project structure, edit chosen items, write a picked folder. **Portable** by family.

#### K105 · Search, select-similar and duplicate finder
- Finds things by property, text or likeness, and selects them. **Hosts** every app. **Rows** 99 (LC 12, NC 12, DC 8, VC 6). **Refs** Search & Select, Any Tag, Extended Search, Find similar files, Teekesselchen, Excire Search, Select Text With Similar Formatting.
- **Contract** a query over a typed index the host exposes. Result is a selection or a windowed list. Similarity uses a saved analysis artifact. **Perf** I; O to build an index. **Saved** N; saved queries D. **UI** CP. **Rights** read properties in a scope; set the selection. **Portable** by family.

#### K106 · Report, statistics and inventory
- Produces a summary of the work: counts, usage, sizes, timings, coverage. **Hosts** every app. **Rows** 156 keyword hits. **Refs** Built-in Report button, Word statistics tools, Preview Cache Manager, Coverage Gutters, UpSlide checks, Nest&Cut yield report.
- **Contract** read structure and metadata. Write a report to a panel, a new document or a picked file. **Perf** O. **Saved** N or a new file. **UI** CP, DL. **Rights** read a scope; write one picked file. **Portable** all.

#### K107 · Catalogue and collection action
- Works on many photos or assets in a library: collections, stacks, ratings, virtual copies, publish sets. **Hosts** LC; asset browsers elsewhere. **Rows** 22; pkg L1 30. **Refs** Collection Publisher, Folder Publisher, Smart-Preview Support, Collection Mechanic, Locktastic, TPG Snapshotter.
- **Contract** read catalogue rows by query. Bounded batch edits of metadata, collections and versions. One undo. Never touches masters. **Perf** I to O. **Saved** B. **UI** CP, menu. **Rights** chosen photos. **Portable** LC; the same shape serves any asset library.

#### K108 · Message-context action
- Acts on the open mail message or draft: file it, make a task, insert content, check recipients. **Hosts** MA. **Rows** 59 (MA). **Refs** HubSpot Sales, Zendesk for Outlook, Todoist, Mailbutler, Phish Alert Button, Templafy signatures.
- **Contract** read declared parts of one message (headers, body text, attachment names). Propose a draft edit, a move, a flag or a local record. Sending and any remote call stay with the host. **Perf** I. **Saved** B. **UI** CP task pane, DL. **Rights** per message part, shown at consent. **Portable** MA only. Most rows lose their purpose without a network.

#### K109 · Mail rule, auto-reply and calendar tool
- Rules that sort mail, automatic replies, meeting and booking helpers. **Hosts** MA, NC. **Rows** 36 (MA 29, NC 7). **Refs** Sieve filtering, Sieve vacation, MailCraft Rules, Boomerang, Doodle, Webex Scheduler, OneCalendar.
- **Contract** rule conditions and actions as data the host evaluates. Calendar tools read free and busy times and propose events. Meeting-service links need a network. **Perf** E. **Saved** D rules, B events. **UI** DL. **Rights** read headers; propose moves and events. **Portable** MA and NC.

## K. UI and tools

#### K110 · Dock panel
- A persistent side window with the plugin's own controls. **Hosts** every app. **Rows** 169; family `panel` 234 (PC 35, GC 27, MA 21, EC 19, DC 17). **Refs** TK9, Motion Tools Pro, EasyCatalog panel, Flanimate Power Tools, Beauty Retouch panel, Excalibur.
- **Contract** a reducer: events in, a host-rendered surface description out. State restores with the workspace. Lists are windowed. It reaches the document only through commands and reads it declared. **Perf** I; one update per display frame at most. **Saved** N (panel state in storage). **UI** CP. **Rights** per entry it calls. **Portable** all. Layout tokens come from each app.

#### K111 · Inspector and property section
- Extra rows in the host's own properties area for an object. **Hosts** every app. **Rows** 11. **Refs** SmartProperties, Quite Revealing, Trap Viewer, TransPoser, Mackie Control display.
- **Contract** the host shows the section when the selection matches a rule. Rows bind to typed properties or plugin data on the object. **Perf** I. **Saved** B. **UI** G in a host slot. **Rights** the bound properties. **Portable** by family.

#### K112 · Viewport tool
- A tool the user picks and uses on the main canvas. **Hosts** every app with a canvas. **Rows** 130 (family `tool`: VC 19, CA 17, DK 12, ST 10, PD 10, SO 9). **Refs** InkScribe, Motion Tracker pick, Warp Projection, ImagePlacer, KineFlex, Nifty Dogbone.
- **Contract** ordered pointer, pen and key samples with modifiers. The host draws the echo from a retained description. Hit tests and snaps are host queries. Commit once at the end. Cancel leaves nothing. Options bar and cursor are declared. **Perf** I at input rate. **Saved** B. **UI** VT, OV. **Rights** edit within the gesture's target. **Portable** by family.

#### K113 · Overlay, decoration and HUD
- Draws extra information over the canvas without changing the document. **Hosts** every app with a canvas. **Rows** 78. **Refs** Error Lens, SimpleDim, Lumenzia previews, Quite Revealing, Arixcel arrows, Flare position guides.
- **Contract** a retained list of marks in document space with token colours. Updates when the watched data changes. Never part of a render or export. **Perf** P. **Saved** N. **UI** OV. **Rights** read what it shows. **Portable** all.

#### K114 · Dialog, wizard and form
- A modal or multi-step window that collects input, often with a preview. **Hosts** every app. **Rows** 34 (plus 127 rows that mention a dialog or form). **Refs** Calendar Wizard, Nik Collection window, ColorWasher, XLSTAT dialogs, AcroDialogs, Sound Sync.
- **Contract** a form with typed fields, validation by host rules, and an undoable live preview on the canvas. OK commits once. Cancel restores. **Perf** I. **Saved** N; last values in storage. **UI** DL. **Rights** as the command behind it. **Portable** all.

#### K115 · Toolbar, launcher, context menu and shortcut set
- Places where commands appear. **Hosts** every app. **Rows** 34. **Refs** FX Console, Keyboard Tamer, Spell Book, ASAP Utilities ribbon, DotSoft ToolPac menus.
- **Contract** manifest data: menu paths, context-menu rules, default keys, toolbar groups, a searchable launcher. The user can rebind. No code runs to build a menu. **Perf** I. **Saved** D. **UI** host menus. **Rights** none. **Portable** all.

#### K116 · Theme, workspace and preference set
- Changes the look or layout of the app. **Hosts** every app. **Rows** 21. **Refs** Peacock, Material Icon Theme, workspace presets, Tokens Studio themes, jAnimation layouts.
- **Contract** data only: colour tokens within host limits (contrast checked), icon sets, panel layouts, settings bundles. **Perf** —. **Saved** D. **UI** —. **Rights** none. **Portable** all.

#### K117 · Colour picker, palette and swatch tool
- Better ways to choose and manage colour. **Hosts** every app. **Rows** 26. **Refs** MagicPicker, Coolorus, Color Palettes, OfficeOne Color Picker, Pantone Connect, Symbol Palette Control.
- **Contract** a panel with a custom-drawn picker that sets the host's current colour. Reads and writes swatch groups. An eyedropper needs a host pixel sample. **Perf** I. **Saved** B swatches. **UI** CP with canvas. **Rights** set current colour; edit swatches. **Portable** all.

#### K118 · Document-owned collaborative widget
- A small interactive object placed in the file that every collaborator sees and can use: polls, timers, voting, tables. **Hosts** FG, DK, NC. **Rows** 8; pkg G7 11. **Refs** lil poll, Timeline widget, Jira widget, FigJenda, Rock Paper Scissors, Alignment Scale.
- **Contract** an owned object with synced state, a retained scene, and a pure `update(state, event)`. Each change is a small document edit, merged by the host. Fallback picture when the plugin is missing. **Perf** I. **Saved** OO. **UI** in-canvas. **Rights** own object only. **Portable** FG, DK, NC.

#### K119 · Show-time and presenter interaction
- Runs during a slide show or meeting: polls, quizzes, timers, laser tools, live results. **Hosts** DK, MA (meetings). **Rows** 15 to 20 (DK 081–100). **Refs** Mentimeter, Slido, Poll Everywhere, ClassPoint, Breaktime, OfficeOne Slide Show Control.
- **Contract** an owned object that is live in show mode, takes presenter input, and shows a result scene. Audience input from phones needs a network or a host-run local service. **Perf** P. **Saved** OO. **UI** show surface, presenter view slot. **Rights** own object; show events. **Portable** DK. Audience features are blocked by the no-network rule.

#### K120 · Alternate viewer, navigator and outline
- Another way to look at or move around the document: outline, thumbnails, mini-map, preview player, structure tree. **Hosts** every app. **Rows** 112 keyword hits (viewer 41, navigation 71). **Refs** OneMore Navigator, Navigate (Emin Sinani), Drag Zoom Pro, Photo Settings Viewer, Fruity Video Player, Kodak Preflight Locator.
- **Contract** a surface fed by a windowed read of structure, with thumbnails as host image references. Clicking sets the host's selection or view. It cannot replace the main canvas. **Perf** P. **Saved** N. **UI** CP. **Rights** read structure; set view. **Portable** by family.

## L. Import, export and codecs

#### K121 · Importer
- Reads a foreign file into the app's own objects. **Hosts** every app. **Rows** 146. **Refs** BRAW Studio, Mesh Importer, MIF Filter, Megascan Link, Obsidian Importer, SynthEyes import, Illustrator artboard import.
- **Contract** a byte stream from a picked file, read by range. Output is a staged group of host objects, or a typed media source (frames, audio, planes, metadata). Unknown content is listed in a report. Bounded memory. **Perf** O; P for media decode. **Saved** B, or a link to the source. **UI** DL options. **Rights** the picked file only. **Portable** by output family.

#### K122 · Exporter
- Writes the work in another format. **Hosts** every app. **Rows** 227. **Refs** GifGun 2, ProEXR, eXport+, Bodymovin (**added**), HTML5 Canvas publish, SurF, AutoPod Social Clip Creator.
- **Contract** reads a declared projection of the document, or rendered frames. Writes one staged file group that the host moves into place on success. Reports what could not be kept. **Perf** O. **Saved** files; export settings D. **UI** DL. **Rights** read a scope, write to a picked place. **Portable** by input family.

#### K123 · Codec and format
- Encodes or decodes media streams inside the host's own pipeline. **Hosts** FC, EC, PC, LC, SC, AC, TC. **Rows** 66; family `codec` 148. **Refs** MediaReactor, Exr-IO, BRAW, LR/Mogrify, TinyPNG, NVIDIA Texture Tools, 360monitor.
- **Contract** `decode(range) → frames, samples, planes` with seeking and colour tags. `encode(frames) → bytes` with rate control. Deterministic for the same input. Speed matters more than anywhere else. **Perf** P for playback decode, O for encode. **Saved** N. **UI** G options. **Rights** the stream only. **Portable** all media hosts. Camera and licensed codecs usually need native code.

#### K124 · Render-queue output and publish service
- A destination for finished output: an output module, a publish target, a post-render step. **Hosts** EC, FC, LC, DC, PD, SC. **Rows** 34 (LC 14, EC 7). **Refs** Collection Publisher, Export to Flickr, QueueMaster, Templater, Bannerify, Any Video Preset.
- **Contract** registers as an output target with settings. Receives finished artifacts and a manifest. May post-process them (rename, watermark, package). Uploading is refused; a local folder target works. **Perf** O. **Saved** D settings; publish state per item. **UI** DL. **Rights** read the artifacts, write a picked folder. **Portable** all hosts with a queue.

#### K125 · Live link, round trip and engine integration
- Keeps another program in step: send to a game engine, edit in an outside tool and come back. **Hosts** TC, MC, SO, FG, EC, LC, SC. **Rows** 90 (TC 19, MC 12, SO 7, FG 6). **Refs** Substance for Unreal and Unity, Live Link, Blender to Substance Painter, Cineware, Edit in outside editor, Anima.
- **Contract** across Craft apps: a typed, data-only handoff with stable IDs. To outside programs: a staged export with a manifest in a watched folder, and re-import by ID. Launching other programs and sockets are refused. **Perf** O. **Saved** link record. **UI** DL. **Rights** picked exchange folder. **Portable** defined per pair.

## M. Assets and presets

#### K126 · Preset pack
- Saved settings for a host feature or a plugin. **Hosts** every app. **Rows** 59 (218 rows mention presets). **Refs** Animation Composer packs, Universe presets, Nexus expansions, develop presets, Fix Presets, export presets.
- **Contract** data with a schema version and a target (host feature or plugin entry). Thumbnails. Applied through the normal edit path. Migrated when the target changes. **Perf** —. **Saved** D. **UI** host browser. **Rights** none. **Portable** where the target exists.

#### K127 · Asset library and browser
- A searchable shelf of things to drop into the work: stock media, icons, materials, blocks, sounds. **Hosts** every app. **Rows** 103. **Refs** Iconify, Brandfetch, Substance 3D Assets, Loopcloud, CADhatch library, Motion Array panel (**added**).
- **Contract** a windowed list with thumbnails, search and tags, fed by bundled or picked local content. Drag onto the canvas as a typed drop. Online catalogues are refused. **Perf** I. **Saved** B on use. **UI** CP. **Rights** picked folders. **Portable** all, by asset type.

#### K128 · Data-only content pack
- Files with no code: brushes, LUTs, materials, node packs, fonts, samples, shapes, templates. **Hosts** every app. **Rows** 63 (kind `asset` 48: MC 29, TC 6, PC 4; sample libraries 15). **Refs** Cyberpunk Substance Resources, True Grit Texture Supply, STW Utility Node Pack, Kontakt libraries, brush packs.
- **Contract** typed assets with licences and identity hashes, installed without consent prompts because nothing runs. Large packs (many GB of samples) must live outside the package and be found by identity. Fonts in packages are refused today. **Perf** —. **Saved** D. **UI** host browsers. **Rights** none. **Portable** by asset type.

## N. Analysis and review

#### K129 · Lint, check and findings provider
- Watches the work and reports problems in any domain: naming, links, overflows, clipping, missing fonts, policy. **Hosts** every app. **Rows** 123. **Refs** Preflight panel, Spell Book, Spreadsheet Detective, SARIF Viewer, iZotope RX Monitor, Proofpoint checks, Ruffle.
- **Contract** an observer gets change notices for a declared scope and returns findings with anchors, severity and optional fix proposals. The host shows them in one findings list and drops stale ones. **Perf** K or E, bounded per run. **Saved** N. **UI** host findings list, OV. **Rights** read the scope. **Portable** all. K63, K72, K81 and K95 are this kind with domain rules.

#### K130 · Measure and info readout
- Shows numbers about what is under the cursor or selected: sizes, distances, areas, pixel values, loudness. **Hosts** every app. **Rows** 30. **Refs** AutoCAD Count, Specs Classic, Show Image Size in Pixels, Lee Mac Bounding Box, Data Explorer, RevWorks.
- **Contract** reads selection geometry or a pixel sample in declared units. Shows a readout in a panel, overlay or status slot. May place the value as a label. **Perf** I. **Saved** N or B. **UI** OV, status, CP. **Rights** read the selection. **Portable** all.

## O. Devices and integration

#### K131 · Control surface and controller script
- Maps a hardware controller to the app: faders, pads, dials, key pads. **Hosts** LP, SC, PC, LC, FC, EC. **Rows** 23 (LP 8, PC 5, PT 4). **Refs** Mackie Control, FLkey 2 script, TourBox, Stream Deck, Loupedeck, Logic Remote, Eventide Emote.
- **Contract** a script receives controller messages from a granted port, queries typed host state, and calls typed host commands and parameter changes. It sends feedback (lights, displays) back. **Perf** I; RT for note data. **Saved** D mapping. **UI** DL mapping editor. **Rights** named device ports. **Portable** the mapping model ports; scripts are per app.

#### K132 · Hardware device I/O
- Talks to a device: audio interface, plotter, cutter, scanner, camera, colour meter, pen display. **Hosts** LP, SC, ST, CC, LC, PC. **Rows** 30 (LP 11, SC 7, PT 4). **Refs** MIDI Out, Plotter Configuration, Datacolor Spyder, Bome MIDI Translator, tethered capture (**added**), Prinect Screening Selector.
- **Contract** host-only today. A plugin can be a data source or sink behind a host-owned device port. No drivers in guests. **Perf** RT or O. **Saved** N. **UI** host device settings. **Rights** a device grant, if ever offered. **Portable** not applicable.

#### K133 · Companion and remote app
- A phone or tablet app that controls or mirrors the desktop app. **Hosts** LP, SC, PC, DK, LC. **Rows** 18. **Refs** Logic Remote, FL Studio Remote, Avid Control (**added**), FL Studio Mobile, presenter remotes.
- **Contract** a host-owned remote protocol exposing typed state and commands. Plugins add pages to it as data. No plugin sockets. **Perf** I. **Saved** N. **UI** remote surface. **Rights** none for plugins. **Portable** one protocol for the suite.

#### K134 · External service connector
- Links the app to an online service: CRM, cloud drive, tickets, stock sites, meetings, review sites. **Hosts** MA, DK, CC, GC, FG, WC, FC. **Rows** 66 (MA 22, DK 7, CC 7, GC 5). **Refs** HubSpot Sales, Box for Outlook, Jira and Asana widgets, Frame.io, CloudFiles, Salesforce integration.
- **Contract** none in the drafts. The need is a typed request to a named service through a host broker, with host-held credentials and a visible log. Today only local import and export of the service's files is possible. **Perf** O. **Saved** link records. **UI** CP. **Rights** network, which is an owner non-goal. **Portable** broker would be suite-wide.

#### K135 · AI and ML model runner
- Runs a trained model: denoise, upscale, segment, transcribe, stem split, generate. **Hosts** PC, EC, FC, SC, LC, GC, WC, MA. **Rows** 35 (PC 10, EC 7, FC 3, SC 3, GC 3). **Refs** Topaz Photo AI, Luminar Neo, ComfyUI bridge, Stem Splitter, Clarity Vx Pro, Voice Enhance, Copilot class assistants.
- **Contract** model files are imported assets with identity. The host inference broker runs them on the GPU with tiling, progress, cancel and a memory budget. Results are deterministic per device class, so they are baked or cached, not replayed. Interactive and real-time inference are not specified. **Perf** O; P and RT wanted. **Saved** B or cached. **UI** G, DL. **Rights** model asset; pixels or audio of the target. **Portable** all.

#### K136 · Agent, MCP and scripting bridge
- Lets an outside program or AI agent drive the app. **Hosts** every app; rows in MC, GC, LP, MA, EC. **Rows** 20. **Refs** MailCraft MCP server, Substance Painter MCP, xlwings, PyXLL, Automation API, aerender.
- **Contract** host-owned. The app exposes the same typed commands plugins use, behind the same grants and proposals. A plugin's commands appear there with their descriptors. **Perf** I to O. **Saved** N. **UI** approval prompts. **Rights** per command. **Portable** one bridge for the suite.

#### K137 · Pipeline, asset-management and vault integration
- Connects to studio or company systems: check-in and check-out, versions, naming rules, publish steps. **Hosts** MC, TC, SO, CC, DC, EC, LC. **Rows** 37 (pipeline 24, PDM 13). **Refs** AYON, Prism Pipeline, Autodesk Vault, SOLIDWORKS PDM tools, priint:suite, Reference Manager.
- **Contract** hooks on open, save and publish. Reads and writes project metadata. Stages files with a manifest for an outside tool to collect. Server calls need a network. **Perf** E, O. **Saved** metadata. **UI** CP. **Rights** project metadata; a picked exchange folder. **Portable** all, through K103 and K124.

#### K138 · Foreign plugin host and wrapper
- Runs plugins made for another system: VST, AU, CLAP, OFX, 8bf, LSP servers. **Hosts** SC, LP, EC, FC, PC, CA. **Rows** 13. **Refs** Audio Units hosting, Fruity Wrapper, CLAP, Script Runner, Plugin Manager, Material Maker.
- **Contract** refused. Compatibility with old plugin systems is an owner non-goal and it needs native code. Listed so the cost is visible: the whole existing audio and OFX catalogue. **Perf** RT. **Saved** L. **UI** foreign windows. **Rights** native. **Portable** none.

#### K139 · Network sync and co-authoring service
- Shares clocks or edits between machines: tempo sync, network MIDI, live co-editing. **Hosts** LP, SC, WC, FG. **Rows** 7. **Refs** Ableton Link, rtpMIDI, loopMIDI, Word Coauthoring, CryptPad.
- **Contract** host-only. Plugins see the result as host state: a synced tempo, a collaborator list, merged edits. **Perf** RT or I. **Saved** N. **UI** host. **Rights** none. **Portable** suite service.

#### K140 · Language tooling and code generation
- Editor intelligence for text formats: completion, diagnostics, formatting, rename, scaffolds. **Hosts** CA; formula bars in GC, expression editors in EC and FC, script editors in SC and CC. **Rows** 32 (CA 31). **Refs** rust-analyzer, Pylance, Prettier, YAML (Red Hat), Tailwind IntelliSense, OpenAPI Generator, cargo-generate.
- **Contract** an incremental service over a set of files: symbols, diagnostics, completions at a position, formatting edits, atomic multi-file edits. Long-lived state and background indexing. **Perf** K. **Saved** N plus an index cache. **UI** host editor features. **Rights** read a workspace folder; propose edits. **Portable** every host with a code or formula editor.

#### K141 · Plugin developer tooling
- Tools for people who write plugins: test surfaces, inspectors, recorders, validators. **Hosts** every app (developer mode). **Rows** 25 (CA 11, MC 5, TC 4). **Refs** Playwright Trace Viewer, Storybook addons, Vitest, Python Editor, Plugin Manager, Mask Builder.
- **Contract** not a plugin kind. It is a requirement on the SDK: a headless host, golden-image and golden-audio compare, a turn recorder and replayer, a surface inspector, a benchmark harness and a manifest validator. **Perf** —. **Saved** —. **UI** developer panel. **Rights** developer mode only. **Portable** all.

## Part 1 summary

| Group | Kinds | Largest kinds by rows |
|---|---|---|
| A Raster and video | K01–K18 | pixel filter 91, 3D-aware 35, generator 33, grade 33, restoration 31 |
| B Time and motion | K19–K28 | frame tools 39, keyframe assistant 38, rig 35, markers 26 |
| C Vector and layout | K29–K40 | guides and dimensions 93, styles and tokens 77, path operations 61, object generator 54 |
| D 3D, material, paint | K41–K49 | brush 63, mesh 44, material node 37, publish 35 |
| E Audio and music | K50–K62 | MIDI effect 86, audio effect 79, instrument 65, routing 58, meter 51 |
| F Text and documents | K63–K76 | accessibility 85, templates 68, fields 66, checker 55, rewrite 53 |
| G Data | K77–K83 | metadata 131, connector 80, chart 49, range utility 42, formula 39 |
| H CAD | K84–K94 | feature generator 35, discipline suite 35, snaps 32, CAM 31, command 30 |
| I Print and PDF | K95–K99 | preflight 32, plot 21, PDF tools 19 |
| J Workflow | K100–K109 | batch 192, report 156, command 127, organiser 120, hook 113 |
| K UI and tools | K110–K120 | panel 169 (family 234), tool 130, viewer and navigator 112, overlay 78 |
| L Import and export | K121–K125 | exporter 227, importer 146, live link 90, codec 66 (family 148) |
| M Assets | K126–K128 | asset browser 103, content pack 63, preset pack 59 |
| N Analysis | K129–K130 | lint 123, measure 30 |
| O Devices and integration | K131–K141 | service connector 66, pipeline 37, model runner 35, language tooling 32 |

1. **141 kinds, 14 contract shapes.** Most kinds differ in the domain objects they read and write, not in how
   they run. The SDK should ship few entry contracts and many typed domain operations.
2. **The row weight is in editing and UI, not in pixels.** Commands, panels, tools, importers, exporters and
   checks carry most rows. Image and audio computation carry the hardest single plugins.
3. **Four kinds have no workable contract today:** the clip-attached processor (K54), the chain host (K60), the
   service connector (K134) and the foreign plugin host (K138, refused on purpose). **Seven more are host-only**
   in whole or part (K76, K98, K119 audience part, K132, K133, K136, K139). Each needs a stated plugin-facing edge.
4. **Suites are packages of many entries** (Sapphire, Continuum, Universe, Express Tools, discipline toolsets,
   Kutools). 92 rows are suites. One package must hold hundreds of entries that share code, presets and data.

# Part 2 · Catalogue of host capabilities

One row per capability. "Kinds" lists the main users. "Rows" counts inventory rows whose needs, access or
source text mention it (keyword count, approximate). "Apps" names who must provide it; "all" is all 22 apps.
Status is against the eleven drafts named under Sources. I did not read `ui.md`, `isolation.md`,
`pair/interaction.md` or `pair/framework.md`. A GAP means "not found in the drafts read". Nothing marked SPEC
has been built or proven.

## 2.1 Reads

| ID | Capability | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| R01 | Pixels of the bound image, by region, with halo, in a stated colour space and bit depth | K01–K18, K41, K42 | EC FC PC LC MC TC + image objects in all | 141 | SPEC `performance.md` (PassGraph, 256² tiles, RGBA32F reference) |
| R02 | Pixels of another named layer or clip at the same time | K03, K06, K10, K11, K14 | EC FC PC | 13 | SPEC `performance.md` (`LayerAt`, footage ports) |
| R03 | The same layer at other times, a finite declared list | K04, K05, K13 | EC FC AC LC | 26 | SPEC `performance.md` (finite sampling) |
| R04 | More than four other-time frames resident on the GPU at once | K05, K13 | EC FC | 6 | GAP (AE-PLUGINS code SRC4; no bound stated) |
| R05 | Own earlier output: causal state with checkpoints and replay after seek | K04, K10 | EC FC | 22 | SPEC `performance.md` (HistoryStep) |
| R06 | Output of an earlier stage in the same stack | K14, K15 | EC FC PC LC | 16 | SPEC `performance.md` (`SelfBefore(stage)`) |
| R07 | Mask coverage as an image | K06, K15, K16 | EC FC PC LC TC | 79 | SPEC `performance.md` (mask coverage port) |
| R08 | Mask and shape paths as geometry at render time, own layer and other layers | K06, K10, K22, K29 | EC FC AC VC | 28 | GAP in the redesign drafts (AE-PLUGINS codes M1e, GEO) |
| R09 | Glyph outlines and per-character layout of a text layer | K11, K22, K39, K86 | EC FC AC DC CC | 15 | GAP (AE-PLUGINS code GLY) |
| R10 | Auxiliary planes: depth, motion, normals, object IDs with coverage | K05, K12 | EC FC PC | 26 | SPEC `performance.md` (aux planes, no colour transform) |
| R11 | Scene camera, lights and layer transforms at a sample time | K10, K11 | EC FC | 71 | GAP in the redesign drafts (old kit has `SceneHost`; AE-PLUGINS) |
| R12 | Mesh and model assets with attributes and UV sets | K11, K43, K45, K46 | EC TC MC SO | 44 | GAP (drawing.md has display meshes only) |
| R13 | Baked mesh maps with type and provenance | K42, K43 | TC MC | 28 | PART `portability.md` §9 names it as a first gap |
| R14 | RAW mosaic or linear data at a named develop stage | K17 | LC PC | 14 | PART `pair/studio.md` L3 |
| R15 | Viewer output tap, drop-oldest, for scopes | K09 | EC FC PC LC PD | 10 | SPEC `pair/author-challenge.md` A4, `drawing.md` (VideoScopes) |
| R16 | A single pixel or small region sample under the pointer | K06, K12, K117, K130 | all with a canvas | 30 | PART `pair/panels.md` (trusted input source); sample values not typed |
| R17 | Rendered evidence: a host render of an object or page for a plugin to inspect | K72, K95, K129 | PD DC FG DK | 20 | GAP `portability.md` §4 names it as a first gap |
| R18 | Audio block stream on a bus, with side-chain | K50, K57, K58 | SC LP FC EC | 78 | SPEC `contracts.md` (`audio.process`), `performance.md` |
| R19 | Whole-clip audio by random access, ahead of the playhead | K54, K55, K56, K62 | SC LP FC | 39 | PART for jobs (`performance.md` pages); GAP for clip-attached use |
| R20 | Note and controller events, sample-indexed | K51, K52 | SC LP | 86 | PART (`audio.process(block, events)`; event types not listed) |
| R21 | Notes of a pattern or region as editable data | K53 | LP SC | 27 | PART `pair/studio.md` B3 |
| R22 | Transport, tempo map, bar position, timecode | K26, K51, K52, K61 | SC LP FC EC AC | 81 | SPEC `contracts.md`, `performance.md` |
| R23 | Text by range, with paragraph and run boundaries | K63–K75 | WC MA DK NC DC FG GC PD CA FC | 164 | SPEC `contracts.md` (`text.slice`, `text.dirty`) |
| R24 | Text formatting, styles and language tags of a range | K63, K68, K72, K74 | same | 60 | PART `pair/documents.md` |
| R25 | Document structure: headings, sections, pages, fields, anchors | K65, K68, K72, K120 | WC DC DK NC PD | 647 | PART `contracts.md` (handles, anchors); no outline read |
| R26 | Cells, ranges, tables and formulas | K77–K83, K73 | GC NC WC DC DK | 345 | PART `pair/documents.md`; no family operation in `contracts.md` |
| R27 | Formula dependency graph | K80, K81 | GC | 27 | GAP |
| R28 | Vector geometry: paths, compound shapes, paint, stable IDs | K29–K40 | VC ST FG AC DC DK PD | 425 | SPEC `contracts.md` (vector family) |
| R29 | Path topology and metrics: segments, crossings, lengths, areas | K30, K31, K37, K130 | VC ST CC | 60 | PART `pair/studio.md` V1 |
| R30 | CAD entities, blocks, attributes, layers, extended data | K84–K94 | CC SO ST | 200 | PART `pair/documents.md` (row groups only) |
| R31 | Solid model: bodies, faces, edges, feature tree | K88, K90, K93 | SO | 60 | GAP |
| R32 | PDF object projection: pages, fonts, images, inks, boxes, transparency | K37, K95–K97 | PD | 60 | PART `pair/documents.md` |
| R33 | Inks, separations and overprint | K37, K95, K99 | VC PD DC PC | 30 | PART `pair/studio.md` V5 |
| R34 | Graph projection: nodes, ports, links, positions | K14, K41, K47, K60 | MC EC FC SC LP CA | 105 | PART `contracts.md` (`graph.connect`); `portability.md` §2 names the read as a first gap |
| R35 | Layer or track stack as a tree | K15, K25, K48, K104 | all layered apps | 300 | SPEC `contracts.md` (handles, scopes) |
| R36 | Current selection, typed, with a revision | K16–K100 (all commands) | all | 806 | SPEC `contracts.md` (`Handle`, `Local`, selection scope) |
| R37 | Keys and curves of selected properties, as relative time | K20, K21, K53 | EC FC AC FG LP | 229 | SPEC `contracts.md` (`motion.setKeys`), `author-challenge.md` S9 |
| R38 | Parameter values of another effect or layer | K10, K21, K59, K110 | EC FC SC LP | 40 | SPEC `pair/author-api.md` (`EntryRef`, `ReadParams`) for siblings; GAP for other packages |
| R39 | Project tree, assets and their references | K104–K107, K127 | all | 582 | PART `contracts.md` |
| R40 | Catalogue rows by query (photos, versions, collections) | K17, K107 | LC | 60 | PART `pair/studio.md` L1 |
| R41 | Metadata: EXIF, IPTC, XMP, custom properties | K83, K105, K107 | LC PC FC DC PD CC SO NC | 195 | PART |
| R42 | Fonts: list, axes, metrics; glyph outlines on request | K39, K63, K95 | all with text | 30 | PART; package fonts REFUSED (`pair/panels.md`) |
| R43 | Colour profiles and working space of document and objects | K08, K17, K95, K99 | all colour-managed | 68 | SPEC `performance.md` (render space); PART for document profiles and inks |
| R44 | Units, grids, rulers and document resolution | K30–K34, K84, K130 | all | 35 | PART |
| R45 | Mail message parts: headers, body text, attachment names | K108, K109 | MA | 59 | PART `pair/documents.md` |
| R46 | Calendar free and busy times, events | K109 | MA NC | 28 | PART |
| R47 | More than one document or revision in one invocation | K69, K73, K105 | WC GC DK PD DC | 40 | GAP `portability.md` §1 names it as a first gap |
| R48 | Files in a picked folder or a picked file, by range | K78, K121, K127, K128 | all | 196 | SPEC `SDK.md` (picker grants, staged reads) |
| R49 | Bundled package assets | K126–K128 | all | 218 | SPEC `SDK.md` (package format) |
| R50 | Symbol and file index of a workspace folder | K140 | CA | 23 | PART `pair/documents.md` |
| R51 | Locale, theme tokens, platform and host version | all with UI | all | 35 | SPEC `pair/author-api.md` (localisation), `pair/panels.md` (tokens) |
| R52 | Collaborators present and their selections | K70, K118 | FG DK WC NC | 8 | GAP (`contracts.md` covers peer deltas only) |

## 2.2 Writes

Every write is a typed proposal applied by the host in one transaction (`contracts.md`, publication point).

| ID | Operation family | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| W01 | Image result of a transform (tiles, planes) | K01–K18 | raster hosts | 209 | SPEC `performance.md`, `contracts.md` (`image.plan`, `image.run`) |
| W02 | Several named outputs from one effect (matte, depth, passes) | K06, K10, K11, K13 | EC FC PC | 20 | GAP (AE-PLUGINS code O1) |
| W03 | Output with a different size from the input | K01 (geometry), K13, K18 | PC LC EC | 12 | PART (`performance.md` output descriptor) |
| W04 | Create, delete, reorder, group layers, tracks, pages, slides, sheets | K21, K33, K48, K100, K104 | all | 400 | PART `contracts.md` (scoped structural edits); per-family lists incomplete |
| W05 | Set properties and parameters, with keys | K20, K21, K100 | all | 229 | SPEC `contracts.md` (`motion.setKeys`), `author-api.md` (`EditParam`) |
| W06 | Write expressions or formulas onto properties and cells | K19, K21, K77 | EC FC AC GC | 60 | GAP for expressions; PART for cells |
| W07 | Masks, selections, alpha channels | K06, K07, K16 | EC FC PC LC TC | 79 | PART `pair/studio.md` P2 |
| W08 | Paint tiles inside a stroke | K44 | PC TC AC NC | 63 | SPEC `contracts.md` (`paint.applyStroke`) |
| W09 | Text edits by range, bound to a revision | K63–K75 | text hosts | 164 | SPEC `contracts.md` (`text.replace`) |
| W10 | Styles, variables, tokens, swatches | K35, K116, K117 | FG DC DK VC WC | 77 | PART `pair/studio.md` G2 |
| W11 | Vector paths and objects | K29–K40 | 2D geometry hosts | 425 | SPEC `contracts.md` (`vector.*`) |
| W12 | Owned objects: create, update own state, replace self | K34, K65, K66, K79, K86, K118 | all document hosts | 140 | SPEC `contracts.md` (`widget.replaceSelf`), `author-api.md` |
| W13 | Fields that read named document values and refresh | K65, K66, K68 | WC DC DK CC PD | 64 | PART |
| W14 | Cells and ranges in bounded batches with per-row receipts | K78, K80, K82 | GC NC WC | 345 | GAP `portability.md` §10 names it as a first gap |
| W15 | Timeline edits: trim, ripple, move, split, multicam | K25, K24 | FC SC LP | 126 | SPEC `contracts.md` (`timeline.trim`); other operations PART |
| W16 | Markers, cues, captions, regions | K24, K26, K70 | FC EC SC LP AC DK | 40 | PART |
| W17 | Notes, patterns, automation points | K53, K59 | LP SC | 60 | PART `pair/studio.md` B3 |
| W18 | New clip version from offline audio render | K55, K54 | SC FC LP | 39 | PART `pair/studio.md` S5 |
| W19 | Graph edits: add node, connect, move, group | K14, K41, K47 | MC EC FC | 105 | SPEC `contracts.md` (`graph.connect`); others PART |
| W20 | Develop settings as a typed patch, absolute or relative | K17, K107 | LC PC | 25 | PART `pair/studio.md` L3 |
| W21 | Metadata and keywords in batches | K83, K107 | LC and others | 195 | PART |
| W22 | CAD entities, blocks, attributes, dimensions | K84–K91 | CC SO ST | 200 | PART `pair/documents.md` |
| W23 | Model features built from host solid operations | K88, K93 | SO | 35 | GAP |
| W24 | PDF page operations, bookmarks, links, annotations | K96, K97, K70 | PD | 60 | PART `pair/documents.md` |
| W25 | Irreversible removal with proof (redaction) | K71 | PD WC DK GC MA | 21 | PART `coverage.md` (host-applied) |
| W26 | Annotations and review notes bound to anchors and versions | K70 | all | 36 | PART `contracts.md` (`Anchor`) |
| W27 | Draft message edits, moves, flags, local records | K108, K109 | MA | 59 | PART `pair/documents.md` |
| W28 | Set the selection and the view (scroll, zoom, playhead) | K105, K120 | all | 72 | PART |
| W29 | Plugin-private data on an object or project, with a size cap | K07, K13, K54, K73, K83 | all | 55 | PART (`SavedInstance` state; AE-PLUGINS code B1 wants 16 MiB per value) |
| W30 | New document or derivative asset as output | K18, K96, K122 | all | 356 | SPEC `contracts.md`, `coverage.md` (staged output) |
| W31 | Typed data-only handoff to another Craft app | K79, K91, K125 | all | 10 | SPEC `contracts.md` (handoff); proofs owed in `portability.md` |

## 2.3 Services

| ID | Service | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| S01 | One undo step per user action, with a label | all editing kinds | all | 75 named, 1,037 edit rows | SPEC `contracts.md` |
| S02 | Proposal with preview, then accept or reject | K63, K64, K74, K95, K104 | all | 585 | SPEC `contracts.md`, `author-api.md` (`Proposed<Edit>`) |
| S03 | Undoable live preview on the canvas while a dialog is open | K01, K30, K53, K114 | all | 224 | PART (`author-api.md` private parameter layer covers params only) |
| S04 | Background job with progress, cancel and a terminal result | K07, K13, K43, K55, K78, K80 | all | 344 | SPEC `author-api.md` (Job) |
| S05 | Job that survives app restart or resumes from a checkpoint | K10, K43, K102 | EC TC FC SO PD | 20 | GAP |
| S06 | Bounded batch over many items with one receipt per item | K73, K82, K94, K102, K107 | all | 249 | GAP `portability.md` §10 |
| S07 | Render cache keyed by inputs | K01–K18 | raster hosts | 55 | SPEC `performance.md` (cache key rules) |
| S08 | Analysis and simulation cache that persists across sessions | K05, K07, K10, K13, K54, K56 | EC FC SC LP PC | 30 | PART `performance.md` (checkpoints, job artifacts); lifetime not stated |
| S09 | Per-plugin settings storage, namespaced | K63, K110, K114 | all | 87 | SPEC `author-api.md` (storage namespace) |
| S10 | Large shared content outside the package, found by identity | K51, K128, K135 | SC LP PC EC | 20 | PART (`performance.md` model assets by digest); sample libraries GAP |
| S11 | Streaming read of large files off the audio or render thread | K51, K92, K123 | SC LP CC FC | 15 | GAP |
| S12 | File and folder pickers that return scoped grants | K78, K121, K122, K127 | all | 196 | SPEC `SDK.md` |
| S13 | Staged output group moved into place on success, with a receipt | K49, K94, K122, K124 | all | 356 | SPEC `contracts.md`, `coverage.md` |
| S14 | Typed clipboard read and write | K33, K82, K100 | all | 51 | SPEC `author-challenge.md` S7 |
| S15 | Typed drag and drop between panel and canvas, both ways | K73, K127, K51 | all | 37 | SPEC `author-challenge.md` S7 |
| S16 | Localised strings, number and date formats | all with UI | all | 35 | SPEC `author-api.md` |
| S17 | Structured log and diagnostics visible to the user and author | all | all | — | SPEC `author-api.md` (error results); log viewer PART |
| S18 | Notifications and status-bar messages | K103, K129 | all | 37 | PART `pair/panels.md` |
| S19 | State migration when a plugin version changes | all saved kinds | all | — | SPEC `author-api.md` (pure state migration) |
| S20 | Missing-plugin behaviour: fallback picture, bake, or block | all L and OO kinds | all | — | SPEC `contracts.md` §5 |
| S21 | Licence check without a network (local licence file) | all commercial plugins | all | 30 | GAP (added; vendor activation is in the PC and SC rows as "unavailable") |
| S22 | Host speech: read aloud and speech to text | K24, K72 | WC FC NC DK | 26 | GAP |
| S23 | Host print job | K98 | all | 21 | REFUSED for plugins (`coverage.md`: device is host-only) |
| S24 | Outbound request to a named service through a host broker | K78, K119, K127, K134, K137 | MA GC DK CC FG FC | 246 | REFUSED (owner non-goal; `SDK.md`, `goals.md`) |
| S25 | Start another program or open a URL | K125, K134 | all | 30 | REFUSED except manifest-only links (`author-challenge.md` S7) |
| S26 | Device ports: MIDI, controller, serial | K61, K131, K132 | SC LP PC ST | 90 | REFUSED for plugins today (`coverage.md`) |
| S27 | Remote surface protocol for companion apps | K133 | SC LP PC DK | 18 | GAP (inventory says "host-owned protocol") |
| S28 | Typed command registry callable by macros, agents and controllers | K101, K131, K136 | all | 89 | PART; plugin-facing string dispatch REFUSED (`pair/panels.md`) |
| S29 | Headless host that runs the same entries from a job list | K102 | all | 192 | PART (`performance.md`, `coverage.md` mention batch) |
| S30 | Test host: fake clocks, fixtures, golden compare | K141 | all | 25 | SPEC `author-api.md` (fixture host tests) |

## 2.4 User interface

| ID | Capability | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| U01 | Generated controls for typed parameters in the host's inspector | K01–K62 | all | 229 | SPEC `author-api.md` (`#[derive(Params)]`) |
| U02 | Parameter groups, tabs, show and hide rules, enable rules | same | all | 100 | SPEC `author-challenge.md` S3 (host-evaluated rules) |
| U03 | Custom control inside a parameter row (curve, wheel, pad, gradient bar) | K08, K20, K59 | EC FC PC LC SC LP | 60 | PART `drawing.md` (Tier B scene in a slot) |
| U04 | Dock panel, host-rendered, with workspace restore | K110 | all | 162 named, 234 family | SPEC `pair/panels.md` |
| U05 | Windowed list and table for 10⁴–10⁶ rows | K24, K73, K105, K127 | all | 150 | SPEC `author-challenge.md` S4, `drawing.md` (Table) |
| U06 | Retained canvas in a panel: marks, hit regions, pointer capture | K59, K79, K117, K110 | all | 264 | SPEC `drawing.md` Tier B (`craft.scene/1`) |
| U07 | Image and thumbnail display in a panel from a host image reference | K110, K120, K127 | all | 100 | SPEC `drawing.md` Tier C |
| U08 | Preview pane showing a processed frame at display quality, including HDR | K08, K13, K14, K114 | EC FC PC LC | 40 | REFUSED until a GPU canvas surface exists (`drawing.md`) |
| U09 | Node-graph editor component | K14, K41, K60, K78 | EC FC PC MC SC LP GC | 30 | SPEC `drawing.md` Tier A (NodeGraph) |
| U10 | Curve and graph editor component | K08, K20, K59 | EC FC AC LP SC PC | 40 | SPEC `drawing.md` Tier A (GraphEditor) |
| U11 | Scopes and level meters | K09, K57 | EC FC PC SC LP | 61 | SPEC `drawing.md` Tier A (VideoScopes, LevelMeter) |
| U12 | Waveform, spectrogram and piano-roll components | K53–K56, K62 | SC LP FC | 60 | GAP (added; not in the Tier A list) |
| U13 | 3D viewport component for meshes and scenes | K11, K36, K43, K46, K90 | EC TC MC SO VC | 50 | GAP |
| U14 | Frame viewer with transport inside a plugin workspace | K07, K13 | EC FC | 10 | PART (panel plus host image refs; no playback surface) |
| U15 | Full-window plugin workspace (modal or docked editor) | K07, K13, K14, K51, K55 | EC FC PC SC LP | 40 | PART `pair/panels.md` (content area); no modal full-screen form |
| U16 | Viewport tool with host echo, options bar and cursor | K06, K12, K31, K44, K112 | all with a canvas | 130 | SPEC `author-challenge.md` S6, `author-api.md` |
| U17 | Overlay marks in document space | K34, K81, K113, K130 | all with a canvas | 120 | SPEC `drawing.md`, `author-api.md` |
| U18 | Viewer filter: change how the canvas is shown without changing the file | K09, K72 | FG DC PD PC | 14 | GAP |
| U19 | Dialogs, forms and wizards with validation | K114 | all | 127 | SPEC `pair/panels.md` |
| U20 | Menus, context menus, toolbars, shortcuts from the manifest | K100, K115 | all | 56 | SPEC `SDK.md`, `pair/panels.md` |
| U21 | Command line with typed prompts | K84 | CC SO ST | 30 | GAP |
| U22 | In-place editing handles on an owned object | K79, K86, K118 | DK GC CC FG | 40 | PART `author-api.md` (owned object); grips not specified |
| U23 | Host underline and margin marks for findings | K63, K72, K129 | text hosts | 123 | SPEC `contracts.md` (`text.findings`) |
| U24 | One findings list shared by all checkers | K63, K95, K129 | all | 123 | PART |
| U25 | Formula-bar help: argument hints and completion for plugin functions | K77, K140 | GC | 39 | GAP |
| U26 | Show-mode surface and presenter-view slot | K119 | DK | 20 | GAP |
| U27 | Slots in host UI (inspector section, export dialog section, status item) | K111, K124 | all | 30 | SPEC `pair/panels.md` (slots, replacement slots) |
| U28 | Replace a host panel with a plugin's version | K09, K117 | EC FC PC | 10 | SPEC `pair/panels.md` (replacement slots with obligations) |
| U29 | Package fonts and icon fonts in plugin UI | K110, K127 | all | 10 | REFUSED (`pair/panels.md`) |
| U30 | Animated UI driven by the guest each frame | K57, K119 | SC LP DK | 20 | REFUSED (no per-frame guest tick); host-run relative-time motion is SPEC (S9) |
| U31 | Guest-drawn UI toolkit, HTML or web view | — | — | — | REFUSED (`pair/panels.md`) |

## 2.5 Compute

| ID | Capability | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| C01 | Wasm guest on the CPU with fuel, memory and time limits | all code kinds | all | 2,000 | SPEC `SDK.md` |
| C02 | Host image kernels with SIMD and GPU variants (blur, convolve, warp, blend, resample) | K01–K18, K41 | raster hosts | 209 | SPEC `performance.md` |
| C03 | Small validated arithmetic and stencil graph lowered to CPU and GPU | K01, K02, K08 | raster hosts | 120 | SPEC `performance.md` |
| C04 | Named kernels the hard plugins need: FFT, optical flow, distance transform, connected components, median, bilateral, morphological, ray cast | K04, K05, K07, K13, K16, K43 | EC FC PC TC | 60 | PART (kernel list not fixed in `performance.md`) |
| C05 | Author fragment shaders | K01, K02, K11, K46 | EC FC PC MC TC | 42 | DEFER `performance.md` ("later author WGSL profile, gated") |
| C06 | Author GPU compute with storage buffers and instanced draws | K10, K11, K14 | EC FC | 12 | DEFER (same; AE-PLUGINS code GPUC) |
| C07 | Float textures above 8192 pixels and 3D textures | K08, K11, K13 | EC PC | 8 | GAP (AE-PLUGINS code TEXF) |
| C08 | Guest threads or data-parallel tiles | K13, K43, K80, K89, K123 | all | 60 | PART (host tiles in parallel; no guest threads) |
| C09 | Guest Wasm SIMD | K13, K50, K123 | all | 50 | GAP (drafts name host SIMD only) |
| C10 | Native code in a contained helper | K05, K13, K78, K123, K135, K138 | all | 90 | DEFER `performance.md` (needs per-platform containment proof; none proven); third-party native is an owner non-goal |
| C11 | Offline ML inference through a host broker with imported models | K06, K13, K24, K55, K75, K135 | all | 21 named, 35 kind rows | SPEC `performance.md` |
| C12 | Interactive or real-time ML inference | K06, K50, K63 | PC SC WC | 10 | GAP |
| C13 | Host DSP blocks usable inside the audio callback | K50, K57 | SC LP FC | 79 | SPEC `performance.md` |
| C14 | General guest DSP in the audio callback with no added latency | K50–K52, K59 | SC LP | 230 | DEFER (worker with rings adds lookahead; `performance.md`) |
| C15 | Host solid-modelling, path boolean and offset kernels | K30, K32, K88, K89 | VC ST CC SO | 100 | PART |
| C16 | Host calc engine fork for trial recalculation | K80 | GC | 21 | GAP |
| C17 | Host text shaping and layout queries | K22, K39, K68, K86 | text hosts | 30 | GAP |
| C18 | Deterministic guest scripting runtime under the replay profile | K28, K52, K101 | AC FG SC LP CC | 192 | PART `contracts.md` (pinned replay profile) |

## 2.6 Time and scheduling

| ID | Capability | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| T01 | Exact time as rational ticks with a named clock | all time kinds | EC FC AC SC LP | 81 | SPEC `performance.md`, `SDK.md` |
| T02 | Render context: time, seed, shutter, quality, working space | K01–K18 | EC FC | 109 | SPEC `performance.md` (`PlanRequest`) |
| T03 | Time remap: output time to source time for a clip or layer | K04, K05 | EC FC | 8 | SPEC `performance.md` (adapter converts clocks) |
| T04 | Relative time for motion edits, never an absolute playhead | K20, K27, K53 | EC FC AC LP | 77 | SPEC `author-challenge.md` S9 |
| T05 | Sample-accurate parameter automation inside a block | K50–K52 | SC LP | 230 | SPEC `performance.md` |
| T06 | Latency and tail reporting, with host compensation | K50, K58, K60 | SC LP FC | 111 | SPEC `performance.md`, `contracts.md` |
| T07 | Debounced idle run after typing stops | K63, K72, K129, K140 | text hosts | 123 | SPEC `contracts.md` (`text.dirty`) |
| T08 | Host timers and delayed tasks | K103, K109, K118, K119 | all | 24 | PART `contracts.md` (timers named in the publication rules) |
| T09 | Scheduled work while the document is closed | K103, K109 | MA LC | 32 | GAP |
| T10 | Deadlines for hooks, with a stated result when missed | K87, K103 | all | 81 | PART `author-api.md` |
| T11 | Priority classes: visible first, interactive before batch | all | all | — | SPEC `performance.md` |

## 2.7 Events and hooks

| ID | Event | Kinds | Apps | Rows | Status |
|---|---|---|---|---|---|
| E01 | Document opened, closed, saved, before save | K103, K137 | all | 143 | SPEC `author-api.md` (host event hook) |
| E02 | Before and after export, render and publish | K95, K103, K124 | all | 60 | PART |
| E03 | Selection changed | K110, K111, K130 | all | 100 | SPEC `pair/panels.md` (trusted input source) |
| E04 | Content changed in a declared scope, coalesced | K63, K81, K87, K129 | all | 123 | SPEC `contracts.md` (`text.dirty`); other families PART |
| E05 | Object changed that an owned object or rule watches | K29, K34, K86, K87 | VC DC CC SO | 60 | PART |
| E06 | Asset missing, font missing, link broken | K39, K104 | all | 20 | GAP |
| E07 | Item added to a folder, catalogue or mailbox | K103, K107, K109 | LC MA PD | 30 | GAP |
| E08 | Transport start, stop, seek, tempo change | K51, K52, K57 | SC LP FC | 50 | SPEC `performance.md` (seek reset) |
| E09 | Controller and MIDI input | K131 | SC LP PC | 23 | REFUSED for plugins today |
| E10 | Compose, send and receive in mail | K108, K109 | MA | 59 | PART `pair/documents.md`; send is host-only |
| E11 | Show started, slide changed, presenter action | K119 | DK | 20 | GAP |
| E12 | Recalculation finished, data refreshed | K78, K79, K81 | GC DK | 40 | GAP |
| E13 | Collaborator joined, remote edit applied | K70, K118 | FG DK WC | 8 | PART `contracts.md` (peer deltas) |
| E14 | Grant revoked, plugin disabled, host shutting down | all | all | — | SPEC `contracts.md` (revocation epoch) |

## 2.8 Packaging and trust (needed by every kind)

| ID | Capability | Status |
|---|---|---|
| P01 | One package with many entries that share code, presets and saved data (suites of 100–300 effects) | SPEC `SDK.md` (entries); shared saved data between entries PART |
| P02 | Per-entry rights and per-entry consent, shown in plain words | SPEC `SDK.md`, `contracts.md` |
| P03 | Data-only packages that install with no consent prompt | SPEC `author-api.md` (`Data<S>`) |
| P04 | Optional operations with graceful loss on hosts that lack them | SPEC `SDK.md` (`requires` / `optional`) |
| P05 | The same entry placed in several apps under each app's own placement | SPEC `author-api.md`; proofs owed in `portability.md` |
| P06 | A saved instance pinned to a package digest, with migration | SPEC `contracts.md` (`SavedInstance`) |
| P07 | One entry referring to a sibling entry in the same package | SPEC `author-api.md` (`EntryRef`) |
| P08 | One package using an entry from another package | REFUSED (`pair/panels.md`: no messages between packages) |
| P09 | User-written scripts and presets saved inside a plugin's state | PART |

# Part 3 · Parameter and data type vocabulary

The drafts show one worked parameter: a unit-interval float with `animate`, declared through `#[derive(Params)]`
(`pair/author-api.md`). They list no type vocabulary. This part is that list. "Keys": can it be keyframed or
automated. "Link": can an expression, formula or other parameter drive it. "Drafts": does any draft name it.

## 3.1 Scalars and choices

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Bool | on or off | yes, hold only | yes | checkbox, toggle | all | implied |
| Int | whole number with hard and soft range, step | yes | yes | slider, stepper, field | all | no (AE-PLUGINS code P1) |
| Float | real number with hard and soft range, step, optional log scale, display unit and precision | yes | yes | slider, drag field | all | yes (`UnitInterval`) |
| Percent and ratio | float shown as percent; may exceed 100 | yes | yes | slider | all | implied |
| Angle | turns and degrees, keeps whole revolutions | yes | yes | dial, field | K01–K32, K84 | named in `drawing.md` only |
| Choice | one of a fixed list with stable IDs, not positions | yes, hold | yes | menu, segmented buttons, icon grid | all | no (AE-PLUGINS code P1) |
| Dynamic choice | one of a list the host or plugin fills at run time (layers, fonts, devices, columns) | no | no | menu with search | K10, K73, K78 | no |
| Flags | several of a fixed list | yes, hold | no | check list | K16, K95 | no |
| Text | single line, multi-line or rich text, with language | yes, hold | yes | field, editor | K02, K22, K23, K33 | no |
| Trigger | a momentary action tied to the instance (analyse, reset, bake) | no | no | button | K05, K07, K13, K54 | no |
| Seed | integer that selects a random stream | yes, hold | yes | field with a new-seed button | K02, K10, K29, K32, K41 | yes (`PlanRequest` seed) |

## 3.2 Measures

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Length | number plus unit (px, pt, mm, in, percent of size) plus space (layer, composition, document, world) | yes | yes | field with unit menu, canvas handle | K01–K40, K84–K96 | PART (`SpaceDelta` in `contracts.md`) |
| Duration and time | exact ticks; shown as frames, seconds, timecode, bars and beats, or samples | yes | yes | field | K03–K05, K20–K28, K50–K62 | yes (rational ticks) |
| Tempo-synced rate | note value (1/4, 1/8 triplet) or free rate in Hz | yes | no | menu plus slider | K50–K52, K59 | no |
| Frequency | Hz, shown with note name where useful, log scale | yes | yes | knob, field | K50, K51 | no |
| Gain | decibels with −∞, or linear | yes | yes | fader, knob | K50, K51, K57 | no |
| Distance with precision | CAD length with units, precision and tolerance | no | yes (named variables) | field, pick two points | K84–K94 | no |
| Bearing and CAD angle | degrees, radians, grads, surveyor bearing | no | yes | field, pick | K84–K93 | no |
| Date and time of day | calendar value with zone | no | yes (formulas) | date picker | K66, K77, K109 | no |
| Number with format | value plus display format (currency, percent, custom) | no | yes | cell, field | K77–K83 | no |

## 3.3 Space

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Point 2D | position in a stated space; survives layer resize | yes, with spatial tangents | yes | two fields plus a draggable canvas handle | K01–K12, K29–K34 | PART (overlay handles in `author-api.md`) |
| Point 3D | position in composition or world space | yes | yes | three fields, 3D handle | K10, K11 | no |
| Size and vector | two or three numbers, optional lock ratio | yes | yes | linked fields | all spatial | no |
| Rectangle and region | box in a stated space | yes | yes | canvas box handle | K01, K13, K16 | PART (plan region) |
| Transform 2D | anchor, position, scale, rotation, skew | yes | yes | field group, canvas gizmo | K01, K22, K29, K32 | PART |
| Transform 3D and orientation | position, rotation order or quaternion, scale | yes | yes | field group, 3D gizmo | K10, K11, K45 | no |
| Matrix | 3×3 or 4×4 for corner pin and projection | yes | yes | corner handles | K01, K07, K11 | no |
| Camera reference | a host camera with lens, sensor, depth of field | follows host | read only | layer menu | K10, K11 | no |
| Light reference | a host light with type, colour, falloff | follows host | read only | layer menu | K10, K11 | no |
| Plane, axis, face, edge reference | a pick on a solid or sketch that survives regeneration | no | no | pick tool | K85–K90 | no |
| Anchor | a stable place in a document: text position, cell, object point, time on a clip | no | no | pick | K34, K63–K70, K86 | yes (`Anchor` in `contracts.md`) |

## 3.4 Colour

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Colour | components plus alpha in a stated space; values above 1 allowed | yes | yes | swatch, picker, eyedropper | all visual | PART (token inks in `drawing.md`) |
| Gradient | stops with colour, position, midpoint; interpolation space | yes, with stop matching | no | gradient bar | K02, K08, K29, K41 | named in `drawing.md` only |
| Curve set | master and per-channel tone curves | yes | no | curve editor | K08, K17 | PART (GraphEditor) |
| Colour wheel set | lift, gamma, gain or similar triples | yes | yes | wheels | K08 | no |
| LUT reference | a table asset with size, range and colour tags | no | no | asset menu | K08 | no |
| Swatch and palette reference | a named document colour that updates when the swatch changes | no | yes | swatch menu | K35, K117 | no |
| Ink and spot colour | named ink with tint and overprint | no | no | ink menu | K37, K95, K99 | no |

## 3.5 Curves, shapes and geometry

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Response curve | a 1D function with typed points (ease, falloff, width profile) | optional | no | curve editor | K20, K29, K31, K44 | PART (`portability.md` §6 curve interchange is a named gap) |
| Envelope | multi-segment time shape with loop and tempo sync | no | no | envelope editor | K51, K59 | no |
| Step sequence | fixed grid of values | no | no | step editor | K52, K59 | no |
| Wavetable and sample | audio data as a parameter, with drag-in | no | no | waveform display | K51 | no |
| Path value | Bézier shape, open or closed, with vertex correspondence for keys | yes | yes | canvas path tool | K06, K07, K29 | PART (vector family) |
| Mask and path reference | a mask or shape on this or another layer | follows source | no | menu | K06, K10, K22 | no (AE-PLUGINS codes M1e, GEO) |
| Region and selection reference | the current selection or a saved one | no | no | menu | K16, K105 | PART |
| Mesh reference | a model asset or host mesh | no | no | asset menu | K11, K43, K45 | no |

## 3.6 References

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Layer reference | another layer, with the choice of source, masks or effects applied | no | no | layer menu | K03, K06, K10, K11 | yes (`LayerAt`) |
| Footage and asset reference | a project asset by stable ID | no | no | asset well, drop target | K02, K10, K11 | yes (footage ports) |
| File reference | a picked file with a scoped grant and a content digest | no | no | file well | K08, K11, K73, K78 | PART (AE-PLUGINS code FILEP; the file hole in `goals.md` shows the risk) |
| Folder reference | a picked folder grant | no | no | folder well | K51, K102, K127 | PART |
| Font reference | family, style, variable axes | axes only | no | font menu | K02, K22, K33, K39 | no |
| Text style and object style | a named host style | no | no | style menu | K33, K35, K67 | no |
| Object reference | a document object by stable ID | no | no | pick | K34, K79, K86, K91 | yes (`Handle`) |
| Parameter reference | another parameter, on this or another instance | follows target | this is the link | pick whip, menu | K14, K21, K59 | PART (`EntryRef`, typed param keys) |
| Bus and track reference | a side-chain source, an output bus, a track | no | no | routing menu | K50, K58, K61 | PART (side-chain ports) |
| Cell range reference | A1, structured and 3D references; spills; survives row insert | no | yes | range picker | K73, K77–K82 | no |
| Named value and field reference | a document variable, property or bookmark | no | yes | menu | K65, K66, K68 | no |
| Page range and query | pages, slides, catalogue filters | no | no | field, builder | K96, K97, K107 | no |

## 3.7 Structure

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Group | named set of parameters, with an optional enable switch | per member | per member | disclosure, tab | all | PART |
| Repeating group | a list whose length the user changes (EQ bands, emitters, gradient layers) with stable item IDs | per member | per member | add, remove, reorder | K08, K10, K14, K50 | no |
| Arbitrary data | an opaque versioned blob with a size cap and a custom editor; optional interpolation by the plugin | optional | no | custom canvas | K07, K13, K14, K51, K54 | PART (`SavedInstance` state) |
| Table | rows of typed columns | no | yes | grid | K73, K78, K79, K91 | PART (Table component) |
| Map and record | typed key and value pairs | no | no | form | K83, K94 | no |
| Exposed parameter | an inner parameter of a sub-graph shown as an outer row | yes | yes | chosen by the user | K14, K23, K41, K60 | no |

## 3.8 Audio and music

| Type | Holds | Keys | Link | Control | Kinds | Drafts |
|---|---|---|---|---|---|---|
| Audio parameter | a normalised value with a display mapping, text conversion both ways, step count, smoothing time, and a flag for sample-accurate or per-block changes | automation lanes | modulation with depth, shown separately from the base value | knob, fader; gesture begin and end; controller learn | K50–K62 | PART (sample-indexed events) |
| Modulation source | a control signal offered to the host for linking | — | drives others | patch point | K59 | no |
| Note | pitch, velocity, channel, note ID, release velocity, start and length | — | — | piano roll | K51–K53 | PART |
| Per-note expression | pitch bend, pressure and timbre addressed by note ID | per note | — | piano-roll lanes | K51–K53 | no |
| Program and bank | a preset choice the host can automate and list | hold | no | preset menu | K51 | no |
| Channel layout | mono to 9.1.6, ambisonic orders, object beds | no | no | layout menu | K50, K58 | yes (`performance.md` layouts) |
| Tuning and scale | a pitch map | no | no | menu, editor | K51, K52 | no |

## 3.9 Rules every type must follow

1. **Stable IDs.** Parameters, choices and list items are addressed by ID, never by position or label.
2. **Units are part of the value.** No bare numbers for lengths, times, angles or gains.
3. **Animation.** A keyed type states its interpolation (linear, Bézier, hold, spatial) and what happens when
   two keys have different structure (gradient stop counts, path vertex counts).
4. **Linking.** A linkable type states what can drive it: a host expression, a formula, a modulation source or
   another parameter. The host owns the link. The plugin sees only the resolved value.
5. **Defaults, reset and presets.** Every type has a default, a reset, a preset form and a migration rule.
6. **Gestures.** A drag is one undo step and one automation write, with begin and end.
7. **Canvas handles.** Point, rectangle, transform, path and matrix types can show a handle in the viewer
   without a custom tool.
8. **Randomise and lock.** 30 or more rows (Universe, Riff Machine, Randomino) want "randomise within range"
   and "lock from randomise" on any parameter.
9. **Text form.** Every value converts to and from localised text, for fields, screen readers and scripts.
10. **Size caps.** Blobs, tables and text have a stated cap. The EffectCraft rows ask for 16 MiB per value.

# Part 4 · The 40 hardest reference plugins

Each entry lists what the plugin needs (capability IDs from Part 2) and what in the current drafts stops it.
Verdict words: **Fits** (expressible on the drafts as written; proof owed), **Fits with loss** (works, but a
named feature is missing), **Blocked** (a core function cannot be built).

#### H01 · Boris FX Sapphire (EC001, FC064–068) — about 270 effects in one package
- **Needs** K01–K05, K08, K10; R01–R03, R05, R10; T02 (seed, shutter, working space); W02 named outputs; R08 Bézier masks; C04 FFT; C05, C06 for glows, flares and warps at speed; choice and int parameters; preset browser with thumbnails (U05, U07); P01 one package with hundreds of entries.
- **Blocked by** author shaders deferred (C05, C06); the host kernel list is not fixed (C04); named outputs (W02) and mask geometry (R08) are not in the redesign drafts. **Verdict** Fits with loss: most effects lower to host kernels and the small graph; the 30 or so GPU-heavy ones (LensFlare, Zap, Aurora, Cutout) need C05.

#### H02 · Sapphire S_Effect and S_Transition builder (EC002)
- **Needs** K14; a node canvas in a plugin window (U09, U15); a sub-graph of other effects saved as instance state; exposed inner parameters (Part 3 §3.7); one undo per graph edit; live preview (U08).
- **Blocked by** no nested entries: a builder must run its own package's effects as nodes inside one instance, and the drafts give `EntryRef` as a reference, not a call target. Exposed parameters are not a type. HDR preview pane refused. **Verdict** Fits with loss if the host runs the sub-graph as its own PassGraph and the builder only edits it; Blocked if the guest must call siblings.

#### H03 · Boris FX Continuum (EC025)
- **Needs** everything in H01, plus K06, K07, K10 (particle simulation cache, S08), K23 (Title Studio: 3D text needs R09 glyph outlines, R11 camera, R12 models), integrated Mocha tracking (H08).
- **Blocked by** C05, C06, R09, R11, R12, S08 lifetime. **Verdict** Fits with loss for the 2D filters; Blocked for Title Studio and Particle Illusion at usable speed.

#### H04 · Trapcode Particular (EC031)
- **Needs** K10; millions of particles per frame; C06 GPU compute and instanced draws; R05 causal state with S08 cache across sessions; R11 camera and lights; R02 layers as emitters and sprites; W02 depth out; a designer window (U15) with live preview (U08); 16 MiB presets.
- **Blocked by** C06 deferred; R11 missing; S08 lifetime unstated; U08 refused. A CPU Wasm simulation with host sprite kernels would run 10 to 100 times slower (my estimate, unmeasured). **Verdict** Blocked at reference quality.

#### H05 · Video Copilot Element 3D (EC041)
- **Needs** K11; R12 model and texture files through file parameters; C05, C06 for a real-time renderer; C07 float textures; R09 glyph and R08 mask outlines for extrusion; R11 camera and lights; W02 depth and passes; depth-composite with host 3D layers; a scene-setup window with a 3D view (U13, U15).
- **Blocked by** C05, C06, C07, R09, R11, R12, U13. **Verdict** Blocked. It is the clearest case for author GPU programs.

#### H06 · Red Giant Universe (EC032, FC)
- **Needs** K01–K04; about 90 effects and transitions; seed; a preset dashboard with animated thumbnails (U05, U07); randomise (Part 3 rule 8).
- **Blocked by** C05 for the stylise set at speed. **Verdict** Fits with loss.

#### H07 · Twixtor and ReelSmart Motion Blur (EC047, EC048, FC053)
- **Needs** K05; T03 time remap; R03 and R04 many source frames; C04 optical flow as a host kernel, or C06 to write one; S08 flow cache; R10 motion-vector planes in; T02 shutter; tracking-point guides (U17).
- **Blocked by** no optical-flow kernel named; R04 bound unstated; native speed (C10) deferred. **Verdict** Fits if the host ships optical flow; quality then equals the host's, not the vendor's. Blocked for vendor-grade flow without C06 or C10.

#### H08 · Mocha Pro (EC026, FC)
- **Needs** K07; a full workspace window with frame viewer, transport and spline tools (U14, U15, U16 inside the window); a job reading many frames (S04); 16 MiB track data per instance (W29); results as keys, masks and corner pins in one undo (W05, W07); matte output (W02); lens and stabilise modules.
- **Blocked by** no playback surface inside a plugin workspace (U14); tools exist only for the host canvas; W29 cap unstated; W02. **Verdict** Fits with loss if Mocha's tools run on the host viewer as K112 tools and the panel holds the layer list. Blocked as a self-contained workspace.

#### H09 · Neat Video (EC059, FC, PC)
- **Needs** K13; a profile window sampling a picked region (R16, U15); profile saved with the instance (W29); R03 temporal window of 5 or more frames; C04 FFT or wavelet kernels; C06 or C10 for speed.
- **Blocked by** C06, C10 deferred. **Verdict** Fits with loss: correct output, several times slower (unmeasured).

#### H10 · Keylight (added) and Primatte Keyer (EC035)
- **Needs** K06; R01; a viewer pick tool that samples pixels into colour parameters (R16, U16); W02 matte, foreground and status views; edge and spill controls; works on 32-bit linear footage (R43).
- **Blocked by** W02; R16 sample values are not typed. **Verdict** Fits once named outputs exist. The maths is pointwise and fits the small graph.

#### H11 · Plexus and Newton (EC053, EC065)
- **Needs** K10, K22; R08 and R09 other layers' masks and text vertices at render time; R12 models; C06 instancing; Newton reads layer outlines, runs physics, writes keys on many layers in one undo (W05), with a simulation preview window.
- **Blocked by** R08, R09, R12, C06. **Verdict** Newton Fits (analysis job plus keys) once R08 exists. Plexus is Blocked without render-time geometry reads.

#### H12 · Duik (EC069, AC)
- **Needs** K21; one command that creates layers, parents, effects and expressions in one undo (W04, W05, W06); invoke with selection; a panel with many tools; expression text the host evaluates later; controller shapes.
- **Blocked by** W06: writing expressions is not an operation in the drafts, and the drafts refuse an expression language in UI rules without saying whether hosts keep one for properties. **Verdict** Fits where the host has an expression evaluator and W06 is added. Otherwise the rig must be a live solver entry (K21 as L), which changes how rigs are shared.

#### H13 · Animation Composer (EC099)
- **Needs** K126, K127; a browser panel with thousands of items and animated thumbnails (U05, U07); apply effect, keys and expressions in one undo; an online store.
- **Blocked by** the online library (S24 refused); W06. **Verdict** Fits with loss: local packs only.

#### H14 · Dataclay Templater (EC087)
- **Needs** K73, K94; a data file parameter; duplicate compositions and swap text and footage per row (W04); render-queue operations (K124); one receipt per row (S06); headless runs (S29); remote data sources.
- **Blocked by** S06 and render-queue operations are gaps; S24. **Verdict** Fits with loss: local CSV and JSON only.

#### H15 · Topaz Photo AI and Gigapixel (PC001, PC002, LC085)
- **Needs** K13, K135; C11 with large models (hundreds of MB to several GB, S10); tiles with overlap; W03 output larger than input; a new layer or document size; memory budget; progress and cancel; model download and licence activation.
- **Blocked by** model download and activation (S24, S21); vendor runtimes need C10. **Verdict** Fits with loss if the vendor ships models in a broker-supported format and the user imports them by hand.

#### H16 · Nik Collection (PC003, LC091)
- **Needs** K08, K15; a full-screen modal editor with before and after views, control points on the image and a preset rail (U15, U08); smart-filter record (plugin, version, params blob); colour profile in and out (R43); preview at screen scale.
- **Blocked by** U08 refused; U15 modal form not specified. **Verdict** Fits with loss if the editor becomes a host-canvas tool plus panel. The product's identity is its own window.

#### H17 · TK9 and Lumenzia luminosity masks (PC053)
- **Needs** K16, K110; channel arithmetic (R01 on channels); create alpha channels and masks (W07); record steps as an action (K101); mask preview overlays (U17).
- **Blocked by** channel operations are PART. **Verdict** Fits.

#### H18 · ComfyUI bridge (PC097)
- **Needs** K135; selection as a mask; new layers; a loopback connection to a local server; progress.
- **Blocked by** S24 (even loopback is a network) and C10. Needs an owner decision. **Verdict** Blocked. The offline broker (C11) covers fixed models, not a user's graph server.

#### H19 · LRTimelapse (LC083)
- **Needs** K17, K04; an ordered manifest of photos; versioned develop diffs across a sequence (W20); deflicker analysis from rendered previews (R17); frame export (K124).
- **Blocked by** R17; W20 is PART. **Verdict** Fits with loss.

#### H20 · Astute Graphics: VectorScribe, DynamicSketch, Phantasm (VC002, VC014)
- **Needs** K29, K30, K31, K85; pen samples with pressure and tilt (U16); curve fitting; R29 topology, crossings and metrics; dynamic shapes that stay editable (owned or live); on-canvas handles and readouts (U17, U22); live effects with expand.
- **Blocked by** R29 is PART; shape constraints on native paths have no model. **Verdict** Fits. The best test of the tool contract at pen rate.

#### H21 · Esko Trapper and Studio (VC070)
- **Needs** K36, K37; R33 inks and overprint; an ink-ordered edge graph (R29); an owned trap layer (W12); fold preview in 3D (U13).
- **Blocked by** R33 PART; U13 gap. **Verdict** Fits with loss (no 3D view).

#### H22 · Tokens Studio (FG021)
- **Needs** K35; typed tokens with aliases and modes (W10); diff then apply; JSON import and export; Git and cloud sync.
- **Blocked by** sync (S24). **Verdict** Fits with loss: local files.

#### H23 · Substance for Unreal and the bakers (MC036, TC bakers)
- **Needs** K49, K125, K43; a published material with stable input IDs that another program re-renders; headless render (S29); mesh maps with provenance (R13); ray casting (C04 or C06).
- **Blocked by** R12, R13; engine integrations are outside programs. **Verdict** Fits inside the suite (MC to TC handoff). Outside engines are an export.

#### H24 · Serum 2 (SC060, LP)
- **Needs** K51; C14 guest DSP with no added latency; wavetable import and editor; drag audio into the window (S15); large state; per-note expression; modulation matrix with drag-to-assign; a 60 fps animated editor (U30).
- **Blocked by** C14: guest DSP runs in a worker with lookahead, so live playing gains latency. U30 refused (host relative-time motion may cover the oscilloscope if fed by a tap). **Verdict** Fits with loss for playback and rendering. Blocked for live low-latency playing.

#### H25 · Kontakt (SC050)
- **Needs** K51, K128; S11 disk streaming of samples off the audio thread; S10 libraries of tens of GB outside the package; a nested script language for instruments (C18); multi-out (16 or more buses); library browser; licence activation.
- **Blocked by** C14, S11, S10, S21. **Verdict** Blocked until streaming and low-latency DSP exist.

#### H26 · Omnisphere 2 (SC054)
- **Needs** as H25, plus multitimbral parts on MIDI channels, an internal arpeggiator that follows transport (R22), hardware synth integration (K131).
- **Blocked by** C14, S11, S10, S26. **Verdict** Blocked for live use; Fits with loss for rendering if streaming exists.

#### H27 · iZotope RX (SC048, FC)
- **Needs** K55, K54; offline clip render with handles (W18); a spectral editor with brush and lasso selection on a spectrogram (U12, U15); round trip to a standalone editor (K125); C04 FFT; C11 for the learned modules.
- **Blocked by** U12 no spectrogram component; S25 no launch of outside programs. **Verdict** Fits with loss: modules as offline processes with parameters; the spectral editor needs U12.

#### H28 · Celemony Melodyne (SC064, LP087)
- **Needs** K54; R19 whole-clip audio by random access; per-clip note model saved in the project (W29); playback render locked to the host's clip position and tempo map; follows clip splits, moves and copies; an editor docked in the clip area (U12, U15).
- **Blocked by** there is no clip-attached contract at all. **Verdict** Blocked. This is the largest single audio gap after C14.

#### H29 · Patcher and Blue Cat PatchWork (LP019, SC087)
- **Needs** K60; a typed graph of child plugins; children keep their grants, state and windows; summed latency; a node canvas (U09).
- **Blocked by** P08 and the no-message-bus rule: a plugin cannot hold or call another package. **Verdict** Blocked as a plugin. Possible as a host feature that plugins extend with nodes.

#### H30 · Logic Scripter and controller scripts (SC021, LP030)
- **Needs** K52, K101, K131; a deterministic script runtime in the guest (C18); script-declared parameters at run time (dynamic parameter lists); a per-block time cap; for controllers: device ports (S26), typed host state queries and commands (S28).
- **Blocked by** dynamic parameter lists are not a type; S26 refused; S28 PART. **Verdict** Scripter Fits with loss (C14 latency). Controller scripts Blocked.

#### H31 · Grammarly (WC001, MA052, and every text host)
- **Needs** K63, K64; R23 dirty ranges after each edit (T07); findings bound to a revision with host underlines (U23); apply as a text edit (W09); a side panel; a user dictionary (S09); tone rewrite; the cloud model.
- **Blocked by** the cloud service (S24); C12 for a local model fast enough to feel live. **Verdict** Fits with loss: local rules and a local model. The contract itself is the best-specified document case.

#### H32 · Zotero and EndNote (WC021, WC023)
- **Needs** K65; citation clusters as owned fields with IDs and locators (W12, W13); a refresh transaction over the whole document in one undo; CSL styles as data; a picked local library file (R48); talks to the desktop reference app.
- **Blocked by** the link to the desktop app (S24, S25). **Verdict** Fits with loss: reads an exported or picked local library.

#### H33 · MathType (WC092, DK, DC)
- **Needs** K66; an owned equation object with source, a rendered fallback and a spoken alternative; its own editor window; math fonts (U29); baseline alignment inside a text line.
- **Blocked by** package fonts refused: equations need math fonts the host may not ship. Inline baseline metrics for owned objects are not specified. **Verdict** Fits with loss if the object draws glyphs as outlines.

#### H34 · Power Query (GC003)
- **Needs** K78; a connector interface; a recorded step pipeline with a preview grid (U05); a refresh job off the UI thread (S04); a bound table with a saved snapshot; credentials; folding to databases.
- **Blocked by** S24 and C10 for web, database and ODBC sources. **Verdict** Fits with loss: files and folders only, which is a small part of its use.

#### H35 · think-cell (GC090, DK041)
- **Needs** K79; a chart as an owned object edited in place with smart labels and handles (U22); a dataset binding with stable series IDs; a live link from a GridCraft range to a DeckCraft chart (W31, E12).
- **Blocked by** U22 grips not specified; cross-app refresh event (E12) is a gap. **Verdict** Fits inside the suite; this is a case where Craft can do better than the reference (Part 5).

#### H36 · Solver, @RISK and Bloomberg (GC002, GC019, GC039)
- **Needs** K77, K80; C16 forked calc for thousands of trial recalculations; distribution functions with a sampling context; progress and cancel; report sheets; async and streaming functions for market data.
- **Blocked by** C16 gap; async and streaming function results are not specified; S24 for market data. **Verdict** Solver and @RISK Fit once C16 exists. Bloomberg is Blocked.

#### H37 · PitStop Pro and Enfocus Switch (PD055, PD057)
- **Needs** K95, K102, K103; R32 object projection; an inspector for any object on the page (U16, U27); profiles and action lists as data; an explainable patch plan (S02); Switch needs typed routing rules, watched inbox and outbox folders (E07), recoverable job stages (S05).
- **Blocked by** E07 and S05 are gaps; remote routes refused. **Verdict** PitStop Fits. Switch Fits with loss as a local headless flow.

#### H38 · AutoLISP suites: Express Tools, Lee Mac (CC029 and about 25 rows)
- **Needs** K84, K87, K101; a command line with typed prompts (U21); a script language users write themselves (C18); reactors that re-run on change (E05); fields; replay from a script file.
- **Blocked by** U21 gap; E05 PART; user-written scripts mean a general interpreter inside the guest, which the drafts allow only under the pinned replay profile. **Verdict** Fits with loss: each tool as a typed command; the open-ended LISP console is Blocked unless a script-host entry kind exists.

#### H39 · AutoCAD Architecture objects and CloudWorx (CC001, CC036, CC090)
- **Needs** K86, K92; persistent custom entities with style tables, display representations per view, grips, snaps and an explode fallback; proxy graphics when the plugin is missing; an out-of-core point cloud with level-of-detail streaming (S11) and slices.
- **Blocked by** the owned-object contract is written for widgets: it has no display representations, grips, snaps or thousands-of-instances regeneration budget. S11 gap. **Verdict** Blocked until the owned-object contract grows a geometry form.

#### H40 · EasyCatalog (DC006)
- **Needs** K73; a panel with a large grid (U05); drag fields to the page to create linked items (S15); a record key stored on each item (W29); compare linked content with the source and update either way; pagination rules; database sources through ODBC.
- **Blocked by** ODBC (C10, S24). **Verdict** Fits with loss: file sources.

## Also hard, in one line each

| Plugin | Needs most | First blocker |
|---|---|---|
| Magic Bullet Looks (FC057) | K14 tool chain in a full-screen designer, scopes | U08, U15 |
| AutoPod (FC023) | per-channel audio analysis, multicam edit list | W15 multicam operations PART |
| Dolby Atmos renderer (SC034) | 9.1.6 beds, object metadata stream, binaural monitor | host stage by decision |
| DriveWorks Pro (SO051) | rule editor, headless variants, staged artifact groups | S06, W23 |
| SolidCAM (SO038) | owned operations on solid faces, simulation view, post-processors | R31, U13 |
| Deepnest (ST044) | long optimisation job with best-so-far result | S05; guest threads C08 |
| rust-analyzer (CA010) | long-lived index, incremental analysis, multi-file edits | R50 PART; memory and lifetime of a persistent guest |
| Mentimeter (DK), HubSpot Sales (MA) | audience devices vote live; CRM lookups and logging | S24 |
| Suitcase Fusion (DC053) | activate fonts on a missing-font event | E06, C10 |
| Stream Deck, TourBox (PC, LC); Ableton Link (LP) | device input mapped to commands; shared tempo over a network | S26, S28; host-only |

## What Part 4 shows

| Outcome (each entry once, by its worse half) | Count of the 40 | Which |
|---|---|---|
| Fits (proof owed) | 4 | H10, H17, H20, H35 |
| Fits with loss | 24 | H01–H03, H06–H09, H12–H16, H19, H21–H23, H27, H31–H34, H37, H38, H40 |
| Blocked | 12 | H04, H05, H11, H18, H24–H26, H28–H30, H36, H39 |

The losses fall into seven groups. An entry can sit in more than one.

| Cause | Entries | Which |
|---|---|---|
| No network, no activation, no outside program | 12 | H13–H15, H18, H22, H25, H31, H32, H34, H36, H37, H40 |
| No author GPU programs | 8 | H01, H03–H07, H09, H11 |
| No self-contained editor with a real preview, spectrogram or 3D view | 7 | H02, H04, H05, H08, H16, H21, H27 |
| Missing scene, mask, glyph and mesh reads | 6 | H01, H03–H05, H11, H23 |
| No low-latency guest audio | 4 | H24–H26, H30 |
| No nesting of plugins and no open user scripting | 4 | H02, H29, H30, H38 |
| No contract at all (clip-attached audio, geometric owned objects) | 2 | H28, H39 |

# Part 5 · Capabilities beyond the reference apps

The reference ecosystems are one app each, with native code and no shared model. The Craft suite has one
package format, one rights model and typed data across 22 apps. Every item here is **added**: it comes from
the design drafts and my own reasoning, not from an inventory row. Several rest on gaps.

| ID | Capability | Example plugin | What it requires | Status |
|---|---|---|---|---|
| B01 | One effect, every app | **Film Grain**: one K01 entry used on an EffectCraft layer, a FilmCraft clip, a PhotoCraft smart filter, a LightCraft develop stage and a picture in DeckCraft | P05 placement per app; R01 with the same colour contract everywhere; one preset schema | SPEC, proof owed (`portability.md`) |
| B02 | One checker, every text | **House Style**: one K63 entry with one word list checks WordCraft documents, MailCraft drafts, DeckCraft slides, FigCraft labels and FilmCraft captions | R23 and U23 in every text host; storage shared by a package across apps (S09 says per app today) | PART: suite-scoped storage is a gap |
| B03 | Looks and presets that travel | **Look Pack**: a grade made in LightCraft applies in FilmCraft and EffectCraft with the same result | Presets that target an entry, not an app; stated colour spaces; K08 on all raster hosts | PART (`pair/studio.md` P2 → L3) |
| B04 | Live typed handoff between apps | **Live Chart**: a GridCraft range drives a DeckCraft chart and an EffectCraft animated chart; all three update on recalculation | W31 handoff; stable series IDs; refresh event E12; missing-source fallback | SPEC for the handoff; GAP for refresh across apps |
| B05 | Composition by the host, across vendors | **Look Builder**: a host graph where every node is any installed K01 or K08 entry, from any package | The host runs the graph; entries declare typed ports; no plugin calls another plugin | PART: `performance.md` PassGraph can do it; no user-facing composer is specified |
| B06 | Suite-wide macros | **Publish Campaign**: export the DesignCraft PDF, update the DeckCraft slide, draft the MailCraft message, each step previewed | S28 typed command registry across apps; S06 receipts; consent per step | GAP |
| B07 | One model broker for the suite | **Auto Mask**: one segmentation model serves PhotoCraft selections, EffectCraft roto and FilmCraft keys. **Describe It**: alt text for pictures in PdfCraft, DeckCraft and WordCraft | C11, C12; models shared by identity (S10); results as masks, text or findings | SPEC offline; GAP interactive and shared storage |
| B08 | Agent-ready by construction | **Batch Rename**: the same command works from a menu, a macro, a controller button and an AI agent, with the same preview and undo | Typed command descriptors (S28); proposals (S02); K136 bridge owned by the host | PART |
| B09 | Collaboration-aware plugins | **Review Round**: assigns checker findings to collaborators and tracks them. **Live Poll**: a K118 widget every viewer can vote in | R52 presence; E13; pure `update` so peers without the plugin still see changes | PART (`contracts.md` peers apply deltas without running the plugin) |
| B10 | The same package headless | **Brand Lint**: runs on save in the app, and over 500 files in a headless check, with identical findings | S29, S06; grants given ahead of time; deterministic observers | PART |
| B11 | Provable re-render | **Deliverable Certificate**: an exporter writes every plugin digest, parameter hash and input version used, so a later render can be compared bit for bit | Pinned digests (P06); determinism classes (`contracts.md`); cache key as a public record | SPEC; no entry exposes the record yet |
| B12 | Zero-prompt content, plain-word rights | **Brush Pack**, **LUT Pack**: install with no prompt because nothing runs. **Font Finder**: gets font metadata and nothing else | P02, P03 | SPEC |
| B13 | Documents that survive a missing plugin | A deck with a custom chart opens anywhere with the picture, the data and the edit history intact | S20 fallback for every L and OO kind | SPEC |
| B14 | Shared analysis | **Beat Map**: tempo and beats analysed once in SoundCraft are reused by FilmCraft cuts, AniCraft lip-sync and EffectCraft keys | Analysis artifacts as typed, content-addressed assets visible across apps (S08, W31) | PART (`portability.md` §7) |
| B15 | One findings list for a whole project | **Preflight Everything**: fonts, links, contrast, loudness and colour range across the files of one campaign | U24 shared findings; a cross-app project scope | GAP |
| B16 | Every parameter drivable the same way | A hardware dial maps to grain amount in PhotoCraft. A K59 LFO drives glow radius in EffectCraft | Part 3 linking rule; host-owned links; S26 for the dial | GAP |
| B17 | Variants as a host service | **Try Five**: the host runs any seeded generator five times and shows the results side by side before commit | S02, S03 on forked preview states; seed as a type | PART |
| B18 | Plugins in the browser viewer | A review link shows the effect rendered by the same Wasm in the web player | The web and replay engine named in `SDK.md`; class A determinism | SPEC as an engine choice; no proof |

Requirements these add, beyond Parts 1 to 4: (1) a **suite scope** for storage, presets and model assets, with
its own consent; (2) analysis results as **typed shared assets**, not private blobs; (3) a **user-facing host
composer** for image graphs, audio chains and macros, so composition needs no plugin-to-plugin calls; (4)
**public, stable command descriptors**, used by macros, controllers and agents; (5) a **project scope across
apps** for findings, handoffs and batch runs.

# Part 6 · Final gap list

Every requirement from Parts 1 to 5 that the drafts do not cover, cover only in part, defer or refuse, ranked
by reach: plugin kinds held back, then inventory rows behind them. Row counts overlap between gaps.

## 6.1 Ranked gaps

| Rank | Gap | Draft status | Kinds held back | Rows (about) | Hard cases hit | What the design must decide |
|---|---|---|---|---|---|---|
| 1 | **Typed operation families for most domains.** `contracts.md` lists text, vector, widget, timeline, motion, image, graph, paint and audio. Missing or partial: cells and tables, CAD entities, solid features, PDF objects and pages, mail and calendar, catalogue and develop settings, notes, tokens and styles, markers and captions, texture sets, structure (headings, fields). W04, W10, W13, W14, W16, W17, W20–W24, W27; R24–R27, R30–R33, R39–R41, R45, R46 | PART | about 45 (K17, K24, K26, K35, K48, K65–K69, K73–K99, K104–K109) | 1,000 or more (the ten document hosts alone are 1,000 rows) | H32, H34–H40 | A complete operation list per family, each with scope, receipt and failure rules. This is the largest piece of work by far. |
| 2 | **Parameter and data type vocabulary** (Part 3). Only a float is shown | GAP | about 60 (every kind with parameters) | 229 named; most effect and audio rows in practice | H01–H11, H24–H30 | The type list, with keys, links, units and controls. Dynamic lists, repeating groups and exposed parameters need a decision. |
| 3 | **Network and outside services.** S24, S25, S21 | REFUSED (owner non-goal) | 14 (K64, K78, K108, K109, K119, K124, K125, K127, K134, K135, K137, plus licence checks for all paid plugins) | 246 mention it; 144 keep working offline; about 100 lose their purpose | H13–H15, H18, H22, H25, H31, H32, H34, H36, H37, H40 | Keep the refusal, or add a host broker with named services, host-held credentials and a visible log. Offline licence files need an answer either way. |
| 4 | **Bounded batch, receipts and headless runs.** S05, S06, S29 | GAP and PART | 10 (K73, K82, K94, K97, K102, K104, K106, K107, K124, K137) | 249 receipts; 192 batch | H14, H23, H37 | One batch contract: item list, per-item receipt, resume, no prompts, grants ahead of time. |
| 5 | **Guest audio in the callback with no added latency.** C14 | DEFER (worker with rings) | 9 (K50–K52, K57–K61) | 230 | H24–H26, H30 | Whether metered Wasm may run in the callback under a proven time bound. Without it, instruments and live monitoring are second-class. |
| 6 | **Editor surfaces.** Full plugin workspace, modal editor, real preview pane, playback surface, waveform, spectrogram, piano roll, 3D viewport. U03, U08, U12–U15 | REFUSED (HDR pane), GAP, PART | 16 (K07, K08, K11, K13, K14, K36, K43, K46, K51, K53–K56, K62, K90, K114) | about 200 | H02, H04, H05, H08, H16, H21, H27, H28 | Add Tier A components (spectrogram, waveform, piano roll, 3D view, frame viewer), and a GPU-backed preview surface. |
| 7 | **Expressions, formulas and user scripting.** Write expressions (W06); plugin functions callable from host expressions; async and streaming formula results; a script-host entry kind; dynamic parameter lists. C18, U25 | PART (replay profile only) | 9 (K19, K21, K28, K52, K77, K84, K87, K101, K131) | 192 | H12, H30, H36, H38 | Whether each host keeps an expression evaluator plugins can extend, and whether a package may host a user-facing language. |
| 8 | **Scene, geometry and asset reads at render time, and richer outputs.** R04, R08, R09, R11–R13, W02, W03 | GAP in the redesign drafts (present in AE-PLUGINS codes) | 10 (K05, K06, K10–K12, K22, K42, K43, K45, K46) | about 150 | H01, H03–H05, H07, H10, H11, H23 | Carry the old codes (C1, O1, M1e, GEO, GLY, SRC4, FILEP) into the new contracts as ports and outputs. |
| 9 | **Events.** Before and after export, watched-object change, missing asset or font, item added, show mode, recalculation, closed-document schedules. E02, E05–E07, E11, E12, T09 | GAP and PART | 8 (K29, K79, K87, K103, K109, K119, K124, K137) | 143 | H35, H37, H38 | A closed event list with payloads, deadlines and what a missed deadline does. |
| 10 | **Geometric owned objects.** Display representations, grips, snaps, inline text metrics, cached graphics, regeneration budget for thousands of instances. U22 | PART (widget-shaped) | 8 (K34, K66, K79, K86, K90–K92, K118) | 140 | H33, H35, H39 | Extend the owned-object contract beyond widgets. |
| 11 | **Author GPU programs.** Fragment shaders, compute, storage buffers, instancing, large float textures. C05–C07 | DEFER | 9 (K01, K02, K10, K11, K13, K14, K41, K43, K46) | 42 named; about 120 at reference speed | H01, H03–H07, H09, H11 | A date and a proof plan for the restricted shader profile. Until then, the host kernel list (C04) decides what is possible. |
| 12 | **Host kernel list.** FFT, optical flow, distance transform, morphology, median, bilateral, ray cast, path booleans, text shaping, solid operations. C04, C15, C17 | PART | 12 (K04–K07, K13, K16, K30, K32, K39, K43, K88, K89) | about 200 | H01, H07, H09, H23 | Publish the list. Each missing kernel sends a plugin to gap 11 or 13. |
| 13 | **Native code.** C10 | DEFER; third-party native is an owner non-goal | 7 (K05, K13, K39, K78, K123, K135, K138) | 90 | H07, H09, H15, H34, H40 | Keep it first-party only, or prove containment per platform. Camera codecs and ODBC have no other route. |
| 14 | **Device ports, controllers and remotes.** S26, S27, E09 | REFUSED for plugins; GAP for the host protocol | 5 (K61, K131–K133, K139) | 90 | H26, H30 | A host-owned device layer with a mapping model plugins can fill in as data. |
| 15 | **Calc engine services.** Forked recalculation, dependency graph, formula-bar help. C16, R27, U25 | GAP | 3 (K77, K80, K81) | 87 | H36 | Add to the GridCraft family. |
| 16 | **Reads across documents and of rendered output.** R17, R47 | GAP (named in `portability.md`) | 6 (K69, K72, K73, K95, K105, K129) | 60 | H19 | Multi-scope read sets and "render this for me to inspect". |
| 17 | **Guest speed.** Guest SIMD, parallel tiles. C08, C09 | GAP | 5 (K13, K50, K89, K123, K140) | 60 | H09, H15 | State whether Wasm SIMD and host-run parallel calls are in the first profile. |
| 18 | **Lasting caches and large private data.** S08, W29 | PART | 7 (K05, K07, K10, K13, K54, K56, K62) | 55 | H04, H07–H09, H28 | Cache lifetime, size caps (the rows ask for 16 MiB per value), and what is saved in the project. |
| 19 | **Large outside content and streaming.** S10, S11 | GAP and PART | 5 (K51, K92, K123, K128, K135) | 50 | H15, H25, H26, H39 | Content libraries found by identity; range reads off the real-time thread. |
| 20 | **Nesting and plugins that use other packages.** P08 | REFUSED | 3 (K14, K60, K93) | 49 | H02, H29 | Keep the refusal and make the host the composer (B05), or allow a typed child-entry port. |
| 21 | **Clip-attached audio processor.** K54, R19 | GAP | 1 | 31 | H27, H28 | A new entry contract. |
| 22 | **Fonts in packages and font providers.** U29, R42, E06 | REFUSED | 3 (K39, K66, K128) | 30 | H33 | Allow font assets as data with licence fields, or state the outline-only rule. |
| 23 | **Command line with typed prompts.** U21 | GAP | 1 (K84) | 30 | H38 | Add to the CAD family. |
| 24 | **Speech services.** S22 | GAP | 2 (K24, K72) | 26 | — | Host service. |
| 25 | **Interactive and real-time ML.** C12 | GAP | 4 (K06, K50, K63, K64) | 20 | H31 | Extend the broker with a latency class. |
| 26 | **Show-mode surface, viewer filter, shared findings list.** U18, U24, U26 | GAP and PART | 4 (K09, K72, K119, K129) | 34 | — | Three small host surfaces. |
| 27 | **Suite scope for storage, presets, models, analysis and projects** (Part 5) | GAP | cross-app use of any kind | — | B02, B06, B07, B14, B15 | Decide whether the suite, not the app, can be a consent and storage boundary. |
| 28 | **Collaboration presence.** R52 | GAP | 2 (K70, K118) | 8 | — | Read-only presence and selections. |
| 29 | **Curve interchange.** One curve type shared by easing, automation, falloff and width profiles | GAP (`portability.md` §6) | 5 (K20, K29, K44, K53, K59) | 77 | H20 | Part of gap 2. |

## 6.2 Refusals and deferrals in one place

The lines the drafts draw on purpose, with what each costs, so the owner can confirm or change each knowingly.

| Line drawn | Where | Rows that lose a core function (about) | Cheapest way to shrink the loss without crossing the line |
|---|---|---|---|
| No plugin network | `goals.md`, `SDK.md` | 100 | Local import and export of the service's own files; host-run services for a short named list (speech, licence check) |
| No third-party native code | `goals.md`, `performance.md` | 90 | A larger host kernel list; first-party codec and database helpers behind typed ports |
| No author shaders yet | `performance.md` | 42 named, about 120 at speed | The validated graph plus kernels; a dated plan for the restricted profile |
| No guest code in the audio callback | `performance.md` | 230 | Host DSP blocks for common cores; a "live" flag that tells the user about added latency |
| No plugin-to-plugin calls, no message bus | `pair/panels.md`, `contracts.md` | 49 | Host-owned composition (B05); sibling entries in one package |
| No guest toolkit, HTML or web view | `pair/panels.md` | 0 direct; raises cost for every custom editor | More Tier A components; the retained scene |
| No per-frame guest tick | `pair/panels.md` | 20 | Host-run motion; taps for meters |
| No HDR preview pane | `pair/drawing.md` | 40 | Preview on the host canvas through a tool or an undoable preview |
| No package fonts | `pair/panels.md` | 30 | Outlines as paths; a host font request list |
| No replacing the main canvas, viewer or timeline | `pair/panels.md` | 10 | Alternate viewers in panels (K120) |
| No string dispatch to app commands | `pair/panels.md` | 0 if typed commands exist; 89 if they do not | The typed command registry (S28) |
| No old-plugin compatibility | `goals.md` | 13 rows, and the existing VST, AU, OFX and 8bf catalogues | None. A porting guide per source system helps authors. |
| Send, sign, encrypt, print, device are host-only | `coverage.md` | 73 | A "request the host flow" operation with a result state |

## 6.3 What the drafts already cover well

So the list above is read in proportion. These have a stated contract (unproven): tiled image transforms with
other layers, other times, masks, aux planes, causal history and cache keys; text checking with revision-bound
findings; the one-publication-point transaction rule; saved instances pinned to a digest with migration and
fallback; host-rendered panels, windowed lists, retained canvas, tools with host echo, typed clipboard and
drops; jobs with progress and cancel; offline ML; per-entry rights and data-only packages; exact and relative
time, sample-accurate audio events and latency reporting.

## 6.4 Acceptance checklist for the SDK design

The design passes this document when each line is true and has a test.

1. Every kind K01–K141 maps to a named entry contract, or is stated as host-only with its plugin-facing edge.
2. Every capability in Part 2 is SPEC, or is refused with the cost from §6.2 written next to it.
3. Every type in Part 3 exists, with keys, links, units, control and migration stated.
4. Each of the 40 plugins in Part 4 has a written verdict the owner has seen, and the "Fits" ones have a
   sample package that builds.
5. Gap 1 is closed for at least one document host, one CAD host and GridCraft before the family list is
   called complete.
6. A suite package with 200 or more entries loads, lists and shares presets within a stated time and memory.
7. The same K01 entry and the same K63 entry each run in three apps from one package (B01, B02).
8. A K51 instrument states its live latency in milliseconds at 48 kHz and 128-sample blocks. The reference
   plugins add none.
9. A K10 simulation of one million particles states its frame time on the reference GPU and on the CPU path.
10. A document with every L and OO kind opens with all plugins removed and loses no user data.
11. A headless run of one package over 500 files gives the same receipts as the interactive run.

## Method notes and limits

- Row counts come from keyword rules, not from a person labelling each row. They overlap. Known noisy kinds:
  K38 (maps), K40 (diagrams), K69 (compare), K102, K104, K106, K121 and K122 (these count mentions).
- Exact figures: 2,300 rows; 23 inventories; kind column totals (plugin 1,065, builtin 278, module 234,
  adjacent 230, integration 188, script 165, suite 92, asset 48); family totals; work-package sizes.
- The speed estimates in Part 4 (H04, H09) are my judgement. Nothing was measured. Draft status comes from the
  eleven drafts read; four were not read. The web was not used.
- "Added" marks: Keylight, Flow, Cthulhu, Antidote, DeepL, Workshare, Bodymovin, Auto-Align Post, iZotope
  Insight, Avid Control, Motion Array, tethered capture, Mermaid-class diagrams, S21, U12, and all of Part 5.
