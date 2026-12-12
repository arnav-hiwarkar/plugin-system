# What Illustrator and Figma plugins need

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

This file tests the plugin-system design against two ecosystems: Illustrator plugins and scripts, which VectorCraft
(VC) must host, and Figma plugins and widgets, which FigCraft (FG) must host. Nothing in the design is built. Every
"provides" below means "a chapter specifies it", not "it works". Chapter references are to files in `docs/system/`;
"D" numbers are rows in [decisions.md](../decisions.md). Product facts come from public pages read on 12 December
2026 through search-result summaries; anything not confirmed is listed in section 10.

## 1. Summary

1. 35 teardowns (18 Illustrator, 17 Figma): **5 Buildable**, **20 Buildable with a named loss**, **10 Blocked**.
2. Blocked: 7 by the network rule, 1 by design (Autosaviour), 1 by the script tier (creold), 1 by widgets (lil poll).
3. Strong fits: live vector effects with expand, owned objects with grips and plot lists, staged checks and exports.
4. Biggest hole: no render of a node or region for checkers, exporters, commands (G-VEC-01; 5 teardowns, 7 rows).
5. The broker needs a reviewed action per request, even a lookup; 14 network-bound teardowns stay unusable (G-VEC-02).
6. Bulk design-system edits hit the 1,000-step draft cap and lose one undo per command (G-VEC-03; 5 teardowns).
7. Collaborative widgets lose concurrent votes: `shared@1` has no actor identity and no keyed merge (G-VEC-04).
8. Print halftones need instanced output and a tone input; a 60 lpi A4 page is ~1.4M segments (G-VEC-05, -06).
9. Astute-class tools need hover and anchor ids; VC and FG lack 6 extensions their products use (G-VEC-07, -08, -19).
10. 23 gaps, 9 owner decisions; the inventories miss 11 products or classes; 10 rows are obsolete, doubtful or built in.

## 2. Inventory check

### 2.1 Illustrator (VC inventory, 100 rows)

The VC inventory is strong on Astute Graphics, Esko DeskPack, cutters and technical drawing. It reflects the
Illustrator ecosystem well, with these misses:

| Missing product or class | Why it matters | Source |
|---|---|---|
| Pantone Connect | Adobe removed the Pantone colour books from Illustrator in the October 2023 release; spot-colour users now need the Pantone Connect extension and an account. It is now the default spot-colour path for packaging and print designers | Adobe Community answers and Pantone help (section 9) |
| Script collections (creold `illustrator-scripts`, Alexander Ladygin's scripts, John Wundes' scripts) | MIT-licensed JSX collections with dozens of scripts each (artboards, colour, drawing, layers, contrast checker, colour-blind simulator); widely used and a test for the script tier | GitHub and index pages (section 9) |
| Batch artboard and layer exporters (MultiExporter-class scripts) | Users report that Export for Screens cannot export layers or apply naming rules; scripts fill the gap | Adobe Community threads (section 9) |
| Hot Door Control | Tags artwork with attributes for counting and tracking materials; a test for shared object attributes | Creative Bloq list (section 9) |
| AI vectorisers and generative assistants | A growing class (image-to-vector, generative fills via services); all network-bound | General market knowledge; unverified per product |

Obsolete or doubtful rows: VC051 MultiPage (Hot Door) and VC095–VC097 (Graphicxtras volumes) are documented
workflows from older Illustrator eras; VC090 ArcGIS Maps for Adobe Creative Cloud may be
retired (unverified, section 10); VC099 is a built-in feature, not a plugin.

### 2.2 Figma (FG inventory, 100 rows)

The FG inventory covers content fillers, tokens, data, diagrams, accessibility and FigJam widgets well. Misses:

| Missing product or class | Why it matters | Source |
|---|---|---|
| Translation and localisation (Lokalise, Crowdin, Phrase, Transifex, Localizely) | The brief names translation; no row covers it. Lokalise pushes text layers as keys with screenshots and pulls translations back | Lokalise docs; Phrase, Transifex, Localizely integration pages (section 9) |
| AI design assistants (Magician, its successors and Figma AI-era plugins) | Generates icons, copy, images and layer names; Figma acquired its maker in 2023 | Figma blog and directory pages (section 9) |
| Dev Mode codegen plugins | A distinct host surface: runs on selection change in Dev Mode, 3-second callback limit, output in the Inspect panel | Figma developer docs (section 9) |
| Text review plugins | A distinct host surface: starts automatically when the user edits text, replaces or supplements spellcheck | Figma developer docs (section 9) |
| Locofy and other AI code exporters | Same class as Builder.io; network-bound | Market lists (section 9) |
| Perspective mock-up tools (Mockuper, Easy Mockup) | Four-point warp of a frame render onto a photo; tests render-of-node | Figma forum and vendor pages (section 9) |

Obsolete or doubtful rows: FG072 Remove BG (a vendor page claims the remove.bg self-serve API stopped; unverified),
FG006 UI Faces (status unverified), FG091 and FG092 partly overlap FigJam's native voting sessions. Iconify is the most
installed plugin in one 2026 count (4.71 million users, from a paid-partnership blog; treat as indicative).

### 2.3 Recommended rows to add

VC: Pantone Connect (colour, network, account) · creold script collection (scripts) · batch layer exporter (codec) ·
Hot Door Control (attributes). FG: Lokalise (localisation) · Magician-class AI assistant · a codegen plugin · a text
review plugin · Locofy · a perspective mock-up tool. Cross-ecosystem: an AI vectoriser.

## 3. Teardowns

Each teardown has four parts. **Build sheet** columns: entry (kind exactly as spine Appendix A, extensions exactly as
[kinds.md §3.2](../kinds.md)), permissions, compute path (G graph, S shader, K kernel, N native, V values or none),
document API level (common, family, app commands), UI slot, saved state and fallback. Permission letters: R
`document.read`, P `document.propose`, E `document.edit`, M `media.read`, F `files`, Net `network`.

Products: T01 VectorScribe · T02 DynamicSketch · T03 Stipplism · T04 Phantasm · T05 ColliderScribe · T06 Texturino ·
T07 InkScribe · T08 VectorFirstAid · T09 Autosaviour · T10 CADtools · T11 Esko DeskPack · T12 SymmetryWorks ·
T13 AxoTools · T14 Fontself Maker · T15 Pantone Connect · T16 batch layer exporter · T17 Datylon · T18 creold
scripts · T19 Iconify · T20 Unsplash · T21 Content Reel · T22 Autoflow · T23 Tokens Studio · T24 Stark · T25 Design
Lint · T26 Rename It and Find and Replace · T27 Builder.io Visual Copilot · T28 LottieFiles · T29 Chart ·
T30 Table Creator · T31 Remove BG · T32 Lokalise · T33 lil poll and voting widgets · T34 Artboard Studio Mockups ·
T35 Magician.

### 3.0 The two host models, briefly

**Illustrator** loads native plugins that register menu items, tools, live effects, annotators (overlay drawing),
notifiers, timers, file formats and panels. A live effect stores its parameters in the file; Astute Graphics says
only live effects leave a trace in a document, that a file opened without the plugin warns only when a live effect
is used, and that a live effect inside a symbol is recalculated and lost. Users recover by expanding the appearance.

**Figma** runs plugin code on demand only: the user invokes it, it works, it closes. Code runs on the main thread in
a sandbox with document access and no browser APIs; an optional UI runs in an iframe with browser APIs and is the
only place for network calls. The manifest lists `networkAccess.allowedDomains`; other domains fail with a
content-security error. Plugins store per-node data (`setPluginData`, private; `setSharedPluginData`, readable by
every plugin, 100 kB per entry), per-user data (`clientStorage`, 5 MB) and inspector buttons (`setRelaunchData`).
Special surfaces exist for text review (started when the user edits text) and Dev Mode codegen (runs on selection
change with a 3-second limit). **Widgets** are different: they live in the file, render for everyone and run code
only in response to a click or similar event on the clicking user's client. Their state is `useSyncedState` (one
value, last writer wins, so two simultaneous increments lose one) or `useSyncedMap` (per-key last writer wins, the
documented way to record one vote per user, keyed by session id). Each user has an undo stack over widget state.

Our design matches Figma's "plugin on demand" closely (Command, View, Job in a session) and goes further in three
places: processors run without a session, elements keep their own rendition, and a document cannot turn a plugin on
(D24). That last rule means a collaborator who has not installed a widget's package sees its picture and cannot use
it; in Figma every collaborator can use a widget placed in the file. That is a named product difference, raised as an
owner decision in G-VEC-04.

### T01 VectorScribe (Astute Graphics) · VC014

**Anatomy.** A precision path toolkit. The PathScribe tool and panel edit single anchors and handles by number;
Smart Remove Brush deletes anchors under a pressure-sized brush while keeping the shape; Dynamic Corners turns any
corner into a live rounded, chamfered or inverted corner that stays editable, and converts Illustrator's own live
corners; Dynamic Shapes keep shape parameters; Dynamic Measure and Protractor measure and annotate; Extend Path pulls
open ends along their tangent. Tools draw hover highlights and on-canvas annotations. Saved state is native paths
plus the dynamic-corner and dynamic-shape parameters; without the plugin the paths stay as drawn (unverified for
corner data).

**Needs.** Hover feedback before the press; anchor identity that survives edits so a corner keeps its radius;
anchor-level selection; numeric anchor edits; live corner parameters stored on the path.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| PathScribe tool | `tool.pointer` | R, E | V | family `path` (common), VC `set_anchor` | tool options bar, `ui.overlay` | native paths |
| PathScribe panel | `ui.panel` | R, E | V | VC `set_anchor` | `workspace` slot | none |
| Smart Remove Brush | `tool.pointer` | R, E | V | family `segments`, `path` | HUD (ui.md §5.6) | native paths |
| Dynamic Corners | `vector.effect` with `interact@1` | none | V | kernel `offset`, `boolean` (compute §9) | handles (ui.md §2.9) | params; fallback stored geometry (persistence §4) |
| Dynamic Measure | `element.object` | none | V | anchored geometry (D20) | grips | plot list fallback |
| Extend Path | `command` with `preview@1` | R, E | V | family `path` | dialog | native |

**Verdict.** Buildable with a named loss. A per-corner radius needs stable anchor ids; `path segments` carries
only a topology revision (kinds §2.1), so a corner effect loses its per-corner settings when the user adds a point
(G-VEC-08). There is no hover phase on `tool.pointer` (kinds §2.9, ui.md §5.4), so the highlight before the click
is lost (G-VEC-07). Anchor-level selection is missing from document-api §9 (G-VEC-08). Extend Path would ask for a
point, but `prompts@1` is offered only in CC, SO and ST (kinds §3.2), so VC commands cannot ask for a snapped point
(G-VEC-19).

### T02 DynamicSketch (Astute Graphics) · VC002

**Anatomy.** A sketching tool. Stroke width comes from speed or stylus pressure, recorded along the path as a width
profile shown in a graph and editable after drawing. New strokes auto-trim overshoots and auto-join to nearby ends;
Shift switches to manual. Output is native paths with variable-width strokes.

**Needs.** Pressure and velocity samples at pen rate; staged geometry each update; boolean trim against neighbours;
a width profile on the stroke.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Sketch tool | `tool.pointer` | R (near gesture), E | V + kernel `boolean`, `simplify` | family `path`, `combine`, `stroke`; VC width profile op | options bar | native paths |
| Width graph panel | `ui.panel` | R, E | V | VC app op | `workspace` | none |
| Sketch presets | `asset.preset` | none | none | none | none | package data |

**Verdict.** Buildable with a named loss. The tool contract (240 samples per second, staged transaction, one undo per
gesture, kinds §2.9) fits exactly; requirements H20 calls Astute "the best test of the tool contract at pen rate".
The loss: width profiles are not in the vector family's `stroke` edit (document-api §7.4), so the plugin is
VC-only through an app command and will not port to FG or DesignCraft (G-VEC-09).

### T03 Stipplism (Astute Graphics) · VC009

**Anatomy.** Live effects that fill a shape with dots (Stipple) or with copies of a symbol (Symbol Stipple). Density,
size range, seed and random rotation are parameters. Symbol Stipple places native symbol instances, so editing the
symbol updates every dot. Expand turns the effect into plain art.

**Needs.** Deterministic seeded generation; output that refers to a document symbol instead of copying its paths;
very large piece counts.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Stipple | `vector.effect` | none | V (seeded) | input PathSet | generated form | params; stored geometry |
| Symbol Stipple | `vector.effect` with `geometry@1` | none | V | input PathSet; symbol is `asset.template` (D16) | form with symbol picker | params; stored geometry |
| Presets | `asset.preset` | none | none | none | none | package data |

**Verdict.** Buildable with a named loss. Dot stipple fits `vector.effect@1` (kinds §2.3). Symbol Stipple cannot emit
instances: the effect returns a PathSet of replaced geometry or painted pieces, so it must flatten the symbol, which
loses symbols that hold text, images or effects and multiplies the segment count. Fix: instanced output (G-VEC-05).

### T04 Phantasm, including Halftone (Astute Graphics) · VC005, VC098

**Anatomy.** A suite of live effects and colour tools: Halftone, Hue/Saturation, Curves, Levels, Desaturate,
Recolour, Sketch, Ink and others, applied to vectors and embedded images. Halftone is at Effect > Phantasm > Halftone:
dot, line, cross or custom shapes, angle, frequency, Radial with spokes, an offset for misregistration, and
"Create Undercoat". The "Sampled" type takes each dot's colour from the artwork underneath. Expand Appearance makes
the result permanent. The suite is subscription-only.

**Needs.** The rendered tone of the source (vector and placed image) at each cell; output of hundreds of thousands
of repeated shapes; spot and CMYK colour values for print; a second piece for the undercoat in a spot ink.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Halftone | `vector.effect` | none | V | input PathSet only | form, `ui.param` angle dial | params; stored geometry |
| Colour adjustments (×9) | `color.transform` | none | V | paint values with space tag (D22) | form | params |
| Raster adjustments on images | `raster.effect` | none | G or S | painted path in VC | form | params; rendition |
| Recolour panel | `ui.panel` + `command` | R, E | V | VC `set_paint` | `workspace` | native |
| Presets | `asset.preset` | none | none | none | none | package data |

**Verdict.** Buildable with a named loss. kinds §4 #17 composes Phantasm as `vector.effect` ×12, and colour
adjustments map well to `color.transform@1` with colour values (D22). Two losses. First, the effect cannot read the
rendered tone under it: its only input is paths and paint references, so "Sampled" halftone and halftone on placed
images are impossible (G-VEC-06). Second, the 1,000,000-segment cap: an A4 page (595 × 842 pt) at 60 lpi has
about 348,000 cells; a four-segment dot gives about 1.4 million segments (G-VEC-05). The undercoat needs a spot ink
reference with an alternate definition (G-VEC-11).

### T05 ColliderScribe (Astute Graphics) · VC001

**Anatomy.** Snap to Collisions moves art until it touches other art, with a gap from 0.001 to 16,384 pt. Rotate at
Collision and Rotate to Collision turn art until it touches. Fit tools scale art to touch a container. The tools sit
in the Selection tool group and show live contact markers while dragging.

**Needs.** Geometric contact tests against nearby paths during a drag; snapped positions fed back to the drag.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Collision snap | `geometry.snap` | R | V | spatial query with bounds (document-api §7) | `ov.snap_targets` (ui.md §5.3) | none |
| Collide tools (×3) | `tool.pointer` | R, E | V + kernel `boolean` | transform edits | options bar, `ui.overlay` | native |
| Fit to collision | `command` with `preview@1` | R, E | V | transform edits | dialog | native |

**Verdict.** Buildable. `geometry.snap@1` returns candidates per view region and revision (kinds §2.6) and the host
hit-tests, which suits contact points computed once per drag start. The tool computes contact in its Update turn
within 8 ms for typical selections; very dense art may exceed it (unmeasured).

### T06 Texturino (Astute Graphics) · VC012

**Anatomy.** Applies raster textures to vector art as a live effect, with blend mode and opacity. The Texture Brush
paints a per-texture opacity mask (72 ppi by default); masks can be reset, inverted, copied and pasted. The texture
stays live when the shape changes.

**Needs.** A raster effect on vector art; a painted mask stored with the effect; a brush that paints into it at pen
rate.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Texture effect | `raster.effect` (painted path in VC) | none | S or G | painted pieces (apps/vectorcraft.md) | form | params + placement data (D32); rendition |
| Texture Brush | `tool.pointer` | R, E | V | placement data write | options bar | placement data ≤ 16 MiB |
| Texture library | `asset.pattern` | none | none | none | browser | package data |

**Verdict.** Buildable with a named loss. VC renders painted effects on its CPU path and does not host
`paint.brush` (apps/vectorcraft.md). A mask stroke must restage the whole placement-data blob in every Update turn,
which is not viable at 240 samples per second for a 16 MiB mask. Fix: let a tool stage tile patches of placement
data (G-VEC-21). Shader-only texture entries are unavailable in VC's CPU renderer.

### T07 InkScribe (Astute Graphics) · VC003

**Anatomy.** A pen tool that draws and edits in one tool. It shows a rubber-band preview of the next segment, ghost
handles, constrained lengths and angles, connector points, Smart Remove and Smart Smooth. Annotations (for example a
red "S" on a smooth point) can be toggled.

**Needs.** Pointer-move events with no button down; anchor-level hits and selection; annotations near the cursor;
precise snapping to anchors and guides.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| InkScribe tool | `tool.pointer` | R, E | V | family `path`; VC `set_anchor`, `split` | options bar, HUD, overlay | native paths |
| Annotation toggle | `command` | none | none | settings | menu | settings |

**Verdict.** Buildable with a named loss. A pen tool lives on the preview between clicks. `Tool` has `options`,
`overlay`, `gesture` and `key` only (ui.md §5.4); canvas hover and move opt-ins exist for view canvases, not tools
(ui.md §4.7). Without a hover phase the rubber band appears only while dragging (G-VEC-07). Clicking an existing
anchor to continue a path needs part selection and anchor ids (G-VEC-08).

### T08 VectorFirstAid (Astute Graphics) · VC013

**Anatomy.** A clean-up set: Super Smart Remove Points, Rejoin Paths, Combine Point Text, Replace Missing Fonts,
Unoutline Text (turns outlined glyphs back into live text), and Check Selection or Check Document reports.

**Needs.** Whole-document reads; bulk edits across many objects; glyph outlines of installed fonts for matching;
the font list.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Fix commands (×5) | `command` with `preview@1`, `batch@1` | R, E | V | family `path`, `combine`; text family | menu, `dialog` | native |
| Check Document | `doc.checker` | R | V | common reads | problems list | none |
| Unoutline Text | `command` with `preview@1` | R, E | V + `shape` service | text family | `dialog` | native |

**Verdict.** Buildable with a named loss. Checks and fixes map to `doc.checker` with staged fixes and `command`.
Unoutline needs outlines for arbitrary installed fonts to match shapes against; compute §9 offers `shape` and
`raster` for text, not glyph outlines by font and glyph id (G-VEC-13). A whole-document clean-up of a large map file
exceeds the 1,000-step draft (permissions §13) unless split by `batch@1`, which splits undo (G-VEC-03).

### T09 Autosaviour (Astute Graphics) · VC019

**Anatomy.** Free. Saves the document on a timer or reminds the user; keeps backup copies of locally saved
documents; shows the time of the last and next save.

**Needs.** A timer; the right to save the open document to its own path; writing backup files.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Timer | `hook.timer` | `background` | none | none | none | settings |
| Save | `command` calling `document.save` | refused | none | refused (apps/vectorcraft.md) | none | none |
| Status | `ui.status` | none | none | none | status bar | none |

**Verdict.** Blocked by design. VC refuses `document.save` to plugins, and transactions and file publication are
separate (D26). The right answer is not plugin power: autosave and backup copies belong to the host as settings
(G-VEC-15, owner decision).

### T10 CADtools 13 (Hot Door) · VC039

**Anatomy.** Technical drawing in Illustrator: linear, angular, radial and arc dimensions that stay associated with
the art and update when it moves; drawing scale per document or per layer with a scale calculator; construction and
axonometric tools; CADguides; labels and callouts. Version 13 added in-place dimension editing, automatic scale on
paste and ten more axonometric tools. A forum post says associativity is lost when exporting to DXF (unverified).

**Needs.** A dimension object that refers to anchors on other paths and re-measures when they move; a drawing scale
that other tools also read; snapping to anchors and midpoints; text in a shared style.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Dimension (×4) | `element.object` | none | V | references in data; anchored geometry (D20) | grips, snaps | data + plot list; measured fallback |
| Dimension tools | `tool.pointer` | R, E | V | family `path` reads | options bar, HUD | none |
| Scale panel | `ui.panel` + `command` | R, E | V | VC `set_attributes` (namespaced) | `workspace` | DataBag |
| Axonometric tools | `command` with `preview@1` | R, E | V | transform edits | dialog | native |
| Dimension styles | `asset.preset` | none | none | none | none | package data |

**Verdict.** Buildable with a named loss. `element.object@1` with references, grips, plot list and a measured fallback
(D20, kinds §2.12) is the right shape. Losses: a reference to "anchor 3 of path P" breaks when the user inserts a
point, since `path segments` has no anchor ids (G-VEC-08); the scale lives in the plugin's own namespace, so other
plugins and the host's rulers cannot read it (G-VEC-23); no hover while placing (G-VEC-07). Picking the two points
from a command needs `prompts@1`, which VC does not offer (G-VEC-19), so placement must be a tool. DXF export through
`io.exporter` writes plain geometry, which matches the reported Illustrator behaviour.

### T11 Esko DeskPack and Studio (Esko) · VC053–VC076, VC100

**Anatomy.** A packaging suite of about 25 modules. Studio Toolkit for Boxes assigns fold and cut roles to die lines,
cleans die drawings, makes a basic box from width, height and depth, folds the design into 3D and exports 3D PDF,
TIFF or ARD. Dynamic Barcodes makes 1D, 2D and GS1 barcodes as vectors "protected from unwanted edits", edited only
through the palette, with bar width reduction. Others: Trapper, Packaging Preflight, Viewer (separations, densities),
White Underprint, Dynamic Marks, Screening, Data Exchange, Channel Mapping, PowerLayout clients.

**Needs.** Line roles that other modules and exporters read; a protected object with its own editor; inks, spot
definitions, separations and overprint; a 3D fold preview textured with the artwork; checks with fixes; server
clients (PowerLayout, PowerTrapper).

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Die line roles | `command` | R, E | V | VC `set_attributes` | panel | DataBag |
| Box generator | `vector.generator` | none | V | frame bounds | form | params; stored geometry |
| Fold preview | `ui.panel` with Viewer3d | R | V | family reads | `workspace` | none |
| Barcode | `element.object` | none | V | data only | inspector, grips | data; plot list |
| Packaging Preflight | `doc.checker` with `live@1` | R | V | common reads | problems list | none |
| Trapper, Underprint | `command` with `preview@1` | R, E | V + kernel `offset`, `boolean` | family `path`; inks (missing) | dialog | native |
| Viewer (separations) | `ui.panel` | R | V | inks (missing) | `workspace` | none |
| ARD / 3D PDF export | `io.exporter` | R | V | family reads | export dialog | none |
| PowerLayout client | `job` | Net (after broker) | none | none | dialog | none |

**Verdict.** Buildable with a named loss. kinds §4 #18 composes this the same way and requirements H21 says "fits with
loss (no 3D view)". Losses found here: Viewer3d shows paths and meshes with no image texture, so the fold preview is
untextured (G-VEC-20); inks, separations, overprint and spot alternates have no family (R33 PART, G-VEC-11); die-line
roles stored in a private DataBag cannot be read by an exporter from another package (G-VEC-12). Server clients wait
for the network broker. Live preflight uses `live@1`, which kinds §3.2 offers in DC, FG, WC and GC but not VC, although
kinds §4 #18 composes Esko with it (G-VEC-19).

### T12 SymmetryWorks (Artlandia) · VC044

**Anatomy.** Live symmetric patterns. Replicas are hot-linked copies of a seed: edit the seed and every replica
follows. A control path sets the repeat size. Patterns save as native pattern swatches; LivePresets store setups.

**Needs.** Output that refers to the seed art (which may hold text, images and effects); a repeat tile; a native
pattern swatch.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Symmetry effect | `vector.effect` with `interact@1` | none | V | input PathSet | handles for repeat | params; stored geometry |
| Save as swatch | `command` | R, E | V | VC pattern op (app) | menu | native swatch |
| LivePresets | `asset.preset` | none | none | none | none | package data |

**Verdict.** Buildable with a named loss. Seeds that are plain paths work through `vector.effect` with replaced
geometry. Seeds holding text, images or other effects must be flattened, and a 17-group wallpaper of a detailed seed
hits the segment cap quickly (G-VEC-05). Pattern swatches are a VC app op, not a family edit (G-VEC-09).

### T13 AxoTools and IsoTool (isometric) · VC023, VC027

**Anatomy.** Project flat art onto isometric, dimetric or trimetric planes; move art along axes; draw on a plane.
Scripts such as Isometrify do the projection as a single action; Astute's DirectPrefs panel has projection buttons.

**Needs.** Affine transforms of selected objects; a choice of plane; a grid or guides; a tool that draws in plane
space.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Project to plane | `command` with `preview@1` | R, E | V | transform edits | menu, dialog | native |
| Plane draw tool | `tool.pointer` | R, E | V | family `path` | options bar | native |
| Isometric grid | `ui.overlay` + `geometry.snap` | R | V | spatial query | overlay | settings |

**Verdict.** Buildable. Everything is a transform, a snap source or a pen tool. The only caveat is that a stored
plane-per-object (to re-project later) needs a private attribute, which is fine in DataBag.

### T14 Fontself Maker · VC046

**Anatomy.** Drag letters drawn in Illustrator onto a panel to make an OpenType font, including OpenType-SVG colour
fonts with black fallback glyphs. Users test-type in the panel and export the font. It requires Creative Cloud 2025
or 2026 per the vendor page.

**Needs.** Read selected paths and colours; preview text set in the font being built; write an OTF file.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Glyph panel | `ui.panel` | R | V | family `contours`, paint values | `workspace` | DataBag (glyph map) |
| Kerning and metrics | `ui.page` | R | V | none | `dialog` | DataBag |
| Font export | `io.exporter` with `batch@1` | R | V | family reads | export dialog | none |

**Verdict.** Buildable with a named loss. Export as bytes to a staged sink fits `io.exporter@1` (D21). Test-typing
in the new font, and in the document, needs a session font the host can lay out; font activation is host-only and
fonts in packages are refused (kinds §7, kinds K39), so the preview must be the plugin drawing glyph paths itself
in a canvas (G-VEC-13).

### T15 Pantone Connect (Pantone) · not in the inventory

**Anatomy.** An extension that replaced Pantone books after Adobe removed them in October 2023. The user signs in,
searches 15,000+ colours, sees nearest RGB, CMYK, hex and Lab, and adds swatches. A free tier and paid tiers exist.

**Needs.** Network search as the user types; an account; spot swatches with ink identity and an alternate definition
in Lab or CMYK.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Colour search | `asset.source` | Net (after broker) | none | none | browser | none |
| Add swatches | `command` | E | V | VC swatch op (app); spot value (D22) | panel | native swatch |
| Palettes | `asset.palette` | none | none | none | none | package data |

**Verdict.** Blocked. Network ships after the core. Even then, every request needs a reviewed one-use action
(permissions §9), so a search box that queries per keystroke is not usable (G-VEC-02). The spot value has ink
identity and tint but no alternate Lab or CMYK definition (kinds §2.1), which a Pantone swatch carries (G-VEC-11).
Licensing of the colour data is the vendor's.

### T16 Batch artboard and layer exporter (class) · VC099 adjacent

**Anatomy.** No single third-party product dominates. Export for Screens is built in; scripts fill its gaps by
exporting each layer or artboard with naming templates, scales and formats.

**Needs.** Iterate artboards or layers; render each to PNG, SVG or PDF; name files by template; write many files.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Batch export | `io.exporter` with `batch@1` | R | host renders | family plan (D21) | export dialog | settings |
| Naming presets | `asset.preset` | none | none | none | none | package data |

**Verdict.** Buildable. A family plan (D21) lets the host write each part with staged, guarded publication; the host
renders, so the plugin needs no pixel access.

### T17 Datylon for Illustrator · VC091

**Anatomy.** Charts inside Illustrator. Data from xls, xlsx and csv, or linked Google Sheets and OneDrive files;
refresh on demand keeps styling; one data source can drive many charts; templates.

**Needs.** A chart object with its own data and editable marks; a data snapshot; refresh; network for linked
sheets.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Chart | `element.chart` | none | V | data in element | inspector, grips | data + last-good snapshot |
| Data link | `data.connector` | F (local file); Net later | none | none | dialog | query + snapshot |
| Templates | `asset.template` | none | none | none | none | package data |

**Verdict.** Buildable with a named loss. `element.chart` has series roles, editable marks and last-good data (D20),
and the connector keeps a query plus a snapshot. The loss is linked cloud sheets until the broker, and then the
per-request review (G-VEC-02).

### T18 creold illustrator-scripts · not in the inventory

**Anatomy.** An MIT-licensed collection of over a hundred ExtendScript scripts, grouped into Artboard, Color, Draw,
Item, Layer and more: ArtboardsFinder, BatchRenamer, ColorBlindSimulator, ContrastChecker and others. Downloaded
43,000+ times per the repository page. Users run them from File > Scripts.

**Needs.** A script tier with the document API, a dialog, and no packaging step.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Each script | `command` with `scripts@1` | R, E | V | family and VC ops | `dialog` | none |

**Verdict.** Blocked. VC does not offer `scripts@1` (apps/vectorcraft.md); the Rhai script tier comes after the core
(O4); VC keeps its own `.js`/`.jsx` engine (`crates/js`) outside the kit, and `script.run` is refused to plugins.
Each script could be ported by hand as a Wasm `command`, but the collection as a user-runnable library is blocked
(G-VEC-16). Two parallel script systems in one app contradict the one-system goal.

### T19 Iconify · FG001

**Anatomy.** Search 200,000+ icons from 150+ open sets and insert them as editable vectors. The plugin runs on demand;
icon data comes from the Iconify API. One 2026 roundup counts about 4.71 million users. Whether it works offline is
unverified.

**Needs.** Search as the user types; thumbnails; insert SVG as native vectors at the drop point; licence text per set.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Icon source | `asset.source` | none (bundled sets); Net later | none | typed drop of vectors | Assets panel (apps/figcraft.md) | none |
| Insert at selection | `command` | E | V | family vector | menu | native |

**Verdict.** Buildable with a named loss. With sets bundled in the package, `asset.source@1` (`list`, `thumbnail`,
`fetch`) needs no permission and inserts native vectors; the result is plain paths that need nothing at open. The
loss is the live catalogue: after the broker, each search is a reviewed one-use request (G-VEC-02). Package size
for 200,000 icons is unmeasured against package limits (permissions §6).

### T20 Unsplash · FG002

**Anatomy.** Select one or more shapes, search Unsplash or insert random photos, and each shape gets a photo fill.
The service has API terms (attribution, hot-linking rules); details per the plugin are unverified.

**Needs.** Network search and image download; fill several selected shapes; attribution text.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Photo source | `asset.source` | Net (after broker) | none | typed drop of images | Assets panel | none |
| Fill selection | `command` | E, M | V | FG fill op (app) | menu | native image fill |

**Verdict.** Blocked. The whole value is the online catalogue. After the broker ships, a "random photo for each of
eight shapes" is eight reviewed requests (permissions §9: "Every request, including a lookup, needs a reviewed
one-use action"). Fix: G-VEC-02.

### T21 Content Reel · FG003

**Anatomy.** Fills text layers, images, icons and avatars with sample content from collections. Users make custom
collections, private or published to a team, in a cloud account. A free tier has limits.

**Needs.** Fill many selected layers in one step; bundled lists; synced team collections.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Content panel | `ui.panel` | R, E | V | common text and image fill | `workspace` | none |
| Fill selection | `command` with `batch@1` | E | V | common | panel button | native |
| Local collections | `asset.source` + `asset.template` | F (picked folder) | none | typed drop | Assets panel | package data |

**Verdict.** Buildable with a named loss. Local and bundled collections work, as apps/figcraft.md also says. Team
collections need network and an account, then hit the per-request review (G-VEC-02). Accounts use the host OAuth
with PKCE (permissions §9), which is a good fit once it ships.

### T22 Autoflow · FG042

**Anatomy.** Select two objects to draw a flow connector between them. Similar plugins re-route connectors when
objects move only while the plugin is open; how Autoflow itself re-routes is unverified.

**Needs.** A connector that refers to two objects and re-routes when either moves, for every collaborator, with or
without the plugin open.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Connector | `element.object` | none | V | references in data; anchored geometry (D20) | grips for bends | data + plot list; broken-end fallback |
| Connect tool | `tool.pointer` | R, E | V | common | options bar | none |
| Connect selection | `command` | R, E | V | common | menu | native |

**Verdict.** Buildable, and better than the original. D20's anchored geometry re-renders the element when its
references change, with no session open, and apps/figcraft.md keeps a labelled broken-end fallback after deletion.
Two notes: after a remote edit the re-render is host-authored (document-api §13), and peers who do not have the
plugin see the last plot list, not a re-routed line (D24).

### T23 Tokens Studio for Figma · FG021

**Anatomy.** Design tokens as JSON sets (colours, spacing, typography, sizing, composite tokens) with references and
maths, themes made of sets, applied to layers and synced to Figma variables and styles. Storage: local document,
GitHub, GitLab, Azure DevOps, Bitbucket, JSONBin, a URL or Supernova; push and pull are manual. Token data and
applied-token marks live in shared plugin data in the file, readable by other tools.

**Needs.** A token store in the document; apply tokens to thousands of nodes; write variables and styles; read and
write a repository; a shared, documented place in the file for token data.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Tokens panel | `ui.panel` | R, E | V | FG variables and styles (app) | `workspace` | DataBag (≤ 8 MiB per package) |
| Apply tokens | `command` with `batch@1`, `preview@1` | R, E | V | common + app | panel | native values |
| Token files | `io.importer`, `io.exporter` | F | V | none | file dialog | files |
| Repo sync | `data.connector` | Net (after broker) | none | none | dialog | snapshot |
| Token checks | `doc.checker` with `workspace@1` | R | V | common | problems list | none |

**Verdict.** Buildable with a named loss. kinds §4 #19 composes it the same way, and requirements H22 says "fits with
loss (local files)". This study adds three losses. A theme switch over a 5,000-layer file is more than 1,000 steps,
so it must split into several undo steps (G-VEC-03). Variables and styles are FG app commands, not a family, so the
plugin does not port to DesignCraft or VC (G-VEC-10). Token data in a private DataBag cannot be read by other tools,
which in Figma read the shared plugin data (G-VEC-12). kinds §4 #19 gives the checker `workspace@1`, but kinds §3.2
offers it in WC, CA, DC and GC, not FG (G-VEC-19).

### T24 Stark · FG080

**Anatomy.** Accessibility suite: contrast checks with AA and AAA results and suggested colours; vision simulations
(the count varies by source); focus order; alt text and landmark annotations; reports. Sold as a product with tiers.

**Needs.** Foreground and background colours as rendered, including images and transparency; a rendered simulation
of a frame; annotation objects; fixes as staged edits.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Contrast checker | `doc.checker` with `live@1` | R | V | common reads; render of region (missing) | problems list | none |
| Simulation | `color.transform` | none | G or V | view filter | view menu | none |
| Annotations | `element.object` | none | V | references in data | grips | plot list |
| Stark panel | `ui.panel` | R, P | V | common | `workspace` | DataBag |
| Report | `io.exporter` | R | V | common | export dialog | none |

**Verdict.** Buildable with a named loss. kinds §4 #20 composes an accessibility checker the same way. The loss: real
contrast needs the colour behind text as rendered (gradients, images, blend modes); there is no API to read a
rendered composite of a node or region (document-api §10; requirements R17 "Rendered evidence" is a GAP), so the
checker falls back to declared fills and is wrong over images (G-VEC-01). Licensing is outside the kit.

### T25 Design Lint · FG015

**Anatomy.** Finds layers that do not use styles (fill, stroke, text, effects, radius), groups errors by layer, and
offers "Select All" to fix many at once, plus Ignore. Open source; teams fork it with custom rules.

**Needs.** Walk the whole page; read style links; select matching layers; bulk-apply a style.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Lint | `doc.checker` with `live@1` | R | V | common + FG style reads | problems list, `ui.overlay` | ignore list in DataBag |
| Fix all | `command` with `batch@1` | R, E | V | FG style op (app) | problems list | native |

**Verdict.** Buildable with a named loss. The checker and staged fixes fit kinds §2.6. Style links are FG app data,
not a family (G-VEC-10), and "fix all 3,000 errors" exceeds the draft (G-VEC-03).

### T26 Rename It and Find and Replace Colors · FG014, FG016

**Anatomy.** Rename It renames selected layers with patterns (`%N` sequence numbers, find and replace, case). Find and
Replace Colors swaps a colour everywhere it appears. Both act on large selections.

**Needs.** One undo step for a large batch; ordered selection.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Rename | `command` with `preview@1` | R, E | V | common `name` | `dialog` | native |
| Replace colour | `command` with `preview@1`, `batch@1` | R, E | V | colour values (D22); FG fill op | `ui.panel` | native |

**Verdict.** Buildable with a named loss. apps/figcraft.md promises "one undo for ordered names", but the draft cap of
1,000 steps (permissions §13) breaks that above 1,000 layers (G-VEC-03).

### T27 Builder.io Visual Copilot · FG054

**Anatomy.** Exports a Figma selection as React, Vue, Svelte, Angular, HTML and other targets through a compiler plus
a model on Builder's service; maps design components to the user's code components; needs a Builder account.
Vendor accuracy claims are marketing and not used here.

**Needs.** Read the node tree, auto layout and styles; send it to a service; show code; copy or push to a repo.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Export | `io.exporter` | R | V | common + FG layout reads | export dialog | none |
| Conversion | `job` | Net (after broker) | none | none | progress | none |
| Code view | `ui.inspector` | R | V | selection | inspector | none |

**Verdict.** Blocked. The product is the service. A local rule-based exporter is buildable (apps/figcraft.md has a
"static local equivalent"). Two further gaps: there is no code-text widget for an inspector (ui.md §3; RichText has
`code` spans only) and no "run on selection change in an inspect slot" surface like Figma's codegen (G-VEC-22).

### T28 LottieFiles · FG076

**Anatomy.** Exports Figma frames or prototype animations to Lottie or dotLottie (with state machines), GIF, MP4,
WebM and MOV; imports Lottie; uploads to a LottieFiles workspace. The vendor notes output can differ from the
original.

**Needs.** Read vectors, transforms and prototype transitions; write JSON and video; render frames for video.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Lottie export | `io.exporter` | R | V | family vector + FG prototype reads | export dialog | none |
| Lottie import | `io.importer` | none | V | staged draft | file dialog | native |
| Preview | `io.preview` | none | V | none | file browser | none |
| Video export | `io.exporter` | R, M | host renders | family plan | export dialog | none |
| Workspace upload | `job` | Net (after broker) | none | none | dialog | none |

**Verdict.** Buildable with a named loss. Lottie JSON and import fit D21. Video export needs host-rendered frames of
a frame node, which an exporter gets only if the host offers the render (G-VEC-01). Upload waits for the broker.
FG `VectorNetwork` shapes lose shared junctions in `path segments` (apps/figcraft.md; G-VEC-17), which Lottie
cannot hold either, so that loss is shared with the format.

### T29 Chart (Pavel Kuligin) · FG038

**Anatomy.** 21 chart types from random data, pasted data, CSV or JSON files, remote JSON, or live Google Sheets;
charts can be edited and updated later.

**Needs.** A chart object with data, styled marks and refresh; network for Sheets and remote JSON.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Chart | `element.chart` | none | V | data in element | `ui.inspector` | data + last-good snapshot |
| Data source | `data.connector` | F; Net later | none | none | dialog | query + snapshot |

**Verdict.** Buildable with a named loss: local files and pasted data work; Sheets and remote JSON need the broker and
then per-request review, so "refresh all charts" is one review per chart (G-VEC-02).

### T30 Table Creator (Gavin McFarland) · FG034

**Anatomy.** Makes tables from Figma frames and components with auto layout; rows and columns can be added, selected
and resized. Figma Design has no native table; FigJam does. Exact current features are unverified.

**Needs.** A keyed grid that keeps cell content editable; row and column commands.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Table | `element.object` | none | V | data in element; native children | `ui.inspector`, grips | data + plot list |
| Row and column ops | `command` | R, E | V | common | context menu | native |

**Verdict.** Buildable, as apps/figcraft.md also finds (L3, "editable keyed grid").

### T31 Remove BG · FG072

**Anatomy.** Select an image, run the plugin, and the background is removed by the remove.bg service; the user pastes
their own remove.bg API key. A vendor page claims the self-serve API was closed; that is unverified (section 10).

**Needs.** Image bytes of the fill; a segmentation model, remote or local; write the cut-out back as the fill.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Remove background | `command` | R, M, E | N or `infer` service | FG image fill op | menu | native image |
| Local model | `asset.model` | none | `infer` (compute §9) | none | none | package data |
| Remote call | `job` | Net (after broker) | none | none | progress | none |

**Verdict.** Blocked. The remote path waits for the broker. apps/figcraft.md offers a "local model offline", but the
inference service accepts ONNX opset 17 with a short list of operators (Conv, Add, Mul, Relu, Clip, Concat, Reshape,
Transpose, MaxPool, MatMul, bilinear Resize) and 128 MiB of weights (compute §9). No Sigmoid, Softmax, normalisation
or transposed convolution is listed. Whether any public matting model can be re-exported to fit is unverified
(G-VEC-14).

### T32 Lokalise · not in the inventory

**Anatomy.** Creates translation keys from text layers, uploads screenshots for context, pushes text to the Lokalise
project, pulls translations back, switches a frame's language and keeps inline formatting.

**Needs.** Read text with style runs; render screenshots of frames; network sync; write translated text to many
layers.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Panel | `ui.panel` | R, E | V | common text with runs | `workspace` | DataBag (key map) |
| Push and pull | `data.connector` + `job` | Net (after broker) | none | none | progress | snapshot |
| Switch language | `command` with `batch@1` | E | V | common text | panel | native |
| Offline files | `io.importer`, `io.exporter` | F | V | common text | file dialog | files |

**Verdict.** Blocked for the product as sold (it is a service client). A file-based round trip (export keys, import
translations) is buildable. Losses even then: screenshots need a host render of a frame (G-VEC-01); a language switch
over a large file exceeds the 1,000-step draft (G-VEC-03).

### T33 lil poll and voting widgets · FG092 (and FG091, FG093)

**Anatomy.** A FigJam widget placed on the board. Anyone can add options and vote; totals update live for everyone.
Figma's own voting sessions hide votes until the session ends. In Figma's widget API, `useSyncedMap` gives last
writer wins per key, and the documented way to count votes is one key per user or session id; `useSyncedState` is
last writer wins for the whole value, so two people incrementing at once lose a vote. Each user has their own undo.

**Needs.** The voter's identity in the event; per-voter keyed state that merges; totals derived from ballots; private
ballots until reveal; every collaborator able to vote.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Poll | `element.widget` with `shared@1` | none | V | widget state | on-board controls, `ui.inspector` | state tree; display list fallback (persistence §4) |

**Verdict.** Blocked. `element.widget@1` (kinds §2.12) has a pure `update(state, event) -> state` and `shared@1` is
"per-field merge of concurrent events from collaborators". The event carries no actor identity, so "one vote per
person" cannot be enforced; there is no keyed-map or counter merge, so two votes for the same option in the same
instant can become one; there is no private state, so hidden ballots and Rock Paper Scissors are impossible (FG091 is
already blocked in apps/figcraft.md). Under D24 a collaborator who has not installed the package sees a static
picture and cannot vote. apps/figcraft.md rates FG092 L3 with "approved document-local actor identity" and an
"authoritative ballot", but no chapter specifies either (G-VEC-04).

### T34 Artboard Studio Mockups · FG073 (and FG074)

**Anatomy.** Places a frame's design into one of 5,000+ device and print mock-ups, free and premium, and can animate
them. Whether placement uses a perspective warp is unverified; another vendor (Mockuper) claims homography warping.

**Needs.** A render of the chosen frame; a warp onto a photo; the online mock-up catalogue.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Mock-up catalogue | `asset.source` | Net (after broker); none if bundled | none | typed drop | Assets panel | none |
| Place design | `raster.effect` with `layers@1` | M | S or G (warp) | render of frame (missing) | form, handles | params; rendition |
| Export | `io.exporter` | R | host renders | family plan | export dialog | none |

**Verdict.** Blocked for the product, which is the catalogue. Bundled mock-ups are buildable with a loss: the warp
needs a live render of the source frame as its input. `layers@1` reads layers in a raster host, but FG has no
"render this frame as an image" input for a processor or a command (G-VEC-01).

### T35 Magician (Diagram) and AI design assistants · not in the inventory

**Anatomy.** Magician offered Magic Icon (text to icon), Magic Copy (text generation in text layers), Magic Image and
layer renaming, built on Figma's text review API for inline copy. Figma acquired Diagram in 2023; current
availability conflicts across sources.

**Needs.** A hosted model; text and image generation into the document; inline suggestions while typing.

**Build sheet.**

| Entry | Kind and extensions | Perms | Compute | Doc API | UI | Saved / fallback |
|---|---|---|---|---|---|---|
| Copy suggestions | `text.completion` with `inline@1` | Net (after broker) | none | text family | inline ghost text | none |
| Icon and image | `command` + `job` | Net, E | none or `infer` | family vector, image fill | `dialog` | native |
| Rename layers | `command` | R, E | `infer` | common `name` | menu | native |

**Verdict.** Blocked. All generation is remote; local inference cannot run generative models within the operator
list and the 128 MiB weight cap (compute §9; G-VEC-14). After the broker, inline completion that calls out per
keystroke is unusable under per-request review (G-VEC-02). `inline@1` is also listed only for WordCraft and two other
hosts, not FG (kinds §3.2).

## 4. The rest of the inventory

Every row of both inventories is listed once: either here or in a teardown (column "T"). Verdicts: B Buildable, L
Buildable with a named loss, X Blocked. Kinds use spine Appendix A names; extensions are only those kinds §3.2 offers
in that app, unless the gap column says otherwise.

### 4.1 VectorCraft (VC001–VC100)

| Class | Rows | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Torn down | VC001 (T05), VC002 (T02), VC003 (T07), VC005 and VC098 (T04), VC009 (T03), VC012 (T06), VC013 (T08), VC014 (T01), VC019 (T09), VC023 and VC027 (T13), VC039 (T10), VC044 (T12), VC046 (T14), VC053–VC076 and VC100 (T11), VC091 (T17), VC099 (T16) | see teardowns | see teardowns | see teardowns |
| Live symmetry and distortion effects | VC004 MirrorMe, VC022 AG Offset, VC034 FILTERiT, VC037 MeshTormentor | `vector.effect` with `interact@1`; `tool.pointer` for MirrorMe's axis | L (MeshTormentor: gradient mesh is not in `path segments`; FILTERiT large outputs) | G-VEC-05, G-VEC-09 |
| Symbol and pattern fills | VC095 SymbolPaint, VC096 SymbolTexture, VC097 PatternPrint | `vector.effect`, `tool.pointer` | L | G-VEC-05, G-VEC-06 |
| Astute path and width tools | VC008 Reform, VC011 SubScribe, VC015 WidthScribe, VC033 Xtream Path 2, VC040 BPT-Pro | `tool.pointer`, `geometry.snap`, `command` with `preview@1` | L | G-VEC-07, G-VEC-08, G-VEC-09 (width profiles) |
| Brushes on vector art | VC016 InkFlow | `tool.pointer` | L (row's product identity is unverified; a raster brush is not hosted in VC) | G-VEC-21 |
| Appearance and style panels | VC010 Stylism, VC020 DirectPrefs, VC021 AstuteBuddy | `ui.panel`, `ui.inspector`, `command` | L (appearance and preferences writes are VC app commands only) | G-VEC-09 |
| Randomise and select | VC006 Randomino, VC029 SelectMenu, VC045 Randomill | `command` with `preview@1` | B | none |
| Image tools in a vector app | VC007 Rasterino, VC048 ArtOptimizer | `command`, `job`, `raster.effect` (painted path) | L (image crop and resample are app ops) | G-VEC-09 |
| Small editing utilities | VC024 Cleanup Tool, VC025 Concatenate, VC026 Cutting Tools, VC028 Nudge Panel, VC030 Square Up, VC032 ToolShed, VC036 Clippers, VC038 Kimbo | `command`, `tool.pointer`, `ui.panel` | B (Cleanup and Cutting Tools L) | G-VEC-08 |
| Colour and ink checks | VC017 InkQuest, VC052 Fix 4-color black, VC079 RealPro Toolkit | `doc.checker`, `command`, `color.transform` | L | G-VEC-11 |
| Colour pickers and palettes | VC049 MagicPicker, VC050 DB Palette | `ui.panel`, `asset.palette`, `color.transform` | B | none |
| Find, replace and text | VC018 FindReplace, VC031 TextSync, VC047 CopyFlow Gold, VC094 Increment callouts | `command` with `batch@1`, `element.field`, `io.importer` | L (bulk runs split undo) | G-VEC-03 |
| Guides and layout | VC035 GuideGuide | `command`, `ui.panel` | B | none |
| Technical drawing assets and CAD files | VC041 EXDXF-Pro, VC042 CADpatterns, VC043 Code Zebra Symbols | `io.importer`, `io.exporter`, `asset.pattern`, `asset.template` | B | none |
| Multi-page and web export | VC051 MultiPage, VC089 MAP Web Author | `io.exporter` with `batch@1` | B | none |
| Barcodes | VC080 EAN13 Barcode Maker | `vector.generator` or `element.object` | B | none |
| 3D packaging and mock-ups | VC077 Origami, VC078 AiVPack, VC093 LiveSurface Context | `ui.panel` with Viewer3d, `io.exporter` | L (VC093 X: online catalogue) | G-VEC-20, G-VEC-01, G-VEC-02 |
| Cutting plotters | VC081 Cutting Master 5, VC082 CutStudio, VC083 FineCut/Coat9, VC084 GoSign, VC085 Sure Cuts A Lot Bridge, VC086 CoCut, VC087 AIPLOT-Pro | `io.exporter` with `batch@1`; device send needs `devices` | L (file output only until `devices` ships; cut-line role private) | G-VEC-12 |
| Maps and GIS | VC088 MAPublisher, VC090 ArcGIS Maps | `io.importer`, `data.connector`, `ui.panel`, `command` | VC088 L (attribute tables private, large imports split); VC090 X (online service) | G-VEC-12, G-VEC-03, G-VEC-02, G-VEC-23 |
| Hand-off to motion | VC092 Overlord | `command` with `transfer` permission (document-api §11) | L (one-shot transfer, no live link) | none new |

Check: 42 rows torn down and 58 classified, 100 in all, each listed once.

### 4.2 FigCraft (FG001–FG100)

| Class | Rows | Kinds and extensions | Verdict | Gaps |
|---|---|---|---|---|
| Torn down | FG001 (T19), FG002 (T20), FG003 (T21), FG014 and FG016 (T26), FG015 (T25), FG021 (T23), FG034 (T30), FG038 (T29), FG042 (T22), FG054 (T27), FG072 (T31), FG073 and FG074 (T34), FG076 (T28), FG080 (T24), FG091, FG092 and FG093 (T33) | see teardowns | see teardowns | see teardowns |
| Sample content | FG004 Lorem Ipsum, FG005 User Profile, FG006 UI Faces, FG007 Faker | `command`, `asset.source` (bundled) | B (FG006 X: online faces) | G-VEC-02 |
| Text and fonts | FG008 SPELLL, FG009 Font Replacer, FG010 Typescales, FG012 Better Font Picker, FG088 Text Resizer | `text.checker`, `command` with `preview@1`, `ui.panel` | B (FG012 L: no font preview service) | G-VEC-13 |
| Styles, variables and components | FG011 Text Styles Generator, FG013 Similayer, FG017 Styler, FG018 Batch Styler, FG019 Design System Organizer, FG020 Styles & Variables Organizer, FG022 Styles to Variables, FG023 Export/Import Variables, FG024 variables2css, FG025 Color Variables Style Guide, FG026 Kigen, FG027 Master, FG028 Instance Finder | `command` with `batch@1`, `ui.panel`, `io.importer`, `io.exporter` | L (FG013 B) | G-VEC-10, G-VEC-03 |
| Specs and hand-off notes | FG029 Specs Classic, FG056 DesignDoc, FG057 Inspect Styles | `element.object`, `ui.inspector` | B | none |
| Hosted hand-off and design-to-code | FG030 Storybook Connect, FG051 html.to.design, FG053 Anima, FG055 Zeplin | `io.exporter`, `io.importer`, `job` | X (services); local HTML import L | G-VEC-02 |
| Local code and asset export | FG052 Figma to Code, FG058 Figma Exporter, FG059 TinyImage Compressor, FG060 pdf.to.design | `io.exporter` with `batch@1`, `io.importer`, `job` | B (FG052 L: no code view) | G-VEC-22 |
| Data population | FG031 Google Sheets Sync, FG032 data.to.design, FG033 Data Lab, FG036 CSV Populate, FG037 JSON to Figma | `data.connector`, `command` with `batch@1` | L (FG031 network; large sets split undo) | G-VEC-02, G-VEC-03 |
| Tables and charts | FG035 Table Generator, FG039 FigmaCharts, FG040 Datavizer, FG041 Map Chart | `element.object`, `element.chart`, `data.connector` | B | none |
| Diagrams | FG043 Arrow Connector, FG044 Simpleflow, FG045 Mermaid in Figma, FG046 Visual Sitemap | `element.object`, `command` | B (FG046 L: site crawl needs network, unverified) | G-VEC-02 |
| Prototyping | FG047 ProtoPie, FG048 Axure, FG049 Prototyper, FG050 Interactive Input Fields | `io.exporter`, `element.field`, `element.widget` with `show@1` | L (FG047, FG048 hand-off to other apps) | none new |
| Vector generators and transforms | FG061 To Path, FG062 Blobs, FG063 Skew, FG064 Easing Gradients | `vector.generator`, `command` with `preview@1` | B (VectorNetwork shapes lose junctions) | G-VEC-17 |
| Texture | FG065 Noise & Texture | `raster.effect` on fills | L (FG raster effect hosting unverified) | none new |
| Palettes and brand assets | FG066 Color Palettes, FG067 Supa Palette, FG068 Brandfetch | `asset.palette`, `command`, `asset.source` | B (FG068 X: online catalogue) | G-VEC-02 |
| Icon and illustration sets | FG069 Phosphor Icons, FG070 Material Symbols, FG071 3dicons | `asset.source` (bundled) | B | none |
| Motion and video export | FG075 Figmotion, FG077 Jitter, FG078 Bannerify, FG079 Export to GIF/Video | `ui.page`, `io.exporter`, `job` | L (FG077 X: service); video needs host frame renders | G-VEC-01, G-VEC-02 |
| Accessibility checks | FG081 Contrast, FG083 Able, FG086 axe for Designers, FG089 Adee | `doc.checker` with `live@1`, `color.transform`, `ui.overlay` | L (rendered colour behind text) | G-VEC-01, G-VEC-02 (axe account) |
| Accessibility annotations | FG082 Focus Orderer, FG084 Color Blind, FG085 Include, FG087 SAP tools | `element.object`, `color.transform` | B | none |
| Board widgets, single writer | FG090 FigJenda, FG095 Timeline widget, FG096 RAG Status, FG097 Navigate | `element.widget`, `hook.timer` | L (FG090 needs a host-approved deadline; FG097 needs viewport navigation) | G-VEC-04 |
| Camera widget | FG094 Photo Booth | `element.widget`; camera needs `devices` | X (devices after the core) | none new |
| Service widgets | FG098 Jira widget, FG099 Asana widget, FG100 Coda widget | `element.widget`, `data.connector` | X (services) | G-VEC-02, G-VEC-04 |

Check: 19 rows torn down and 81 classified, 100 in all, each listed once.

## 5. Capability matrix

Status: **Yes** a chapter specifies it fully; **Part** a chapter gestures at it or it is app-only; **No** nothing
specifies it. "Needs" lists teardowns (T numbers) that depend on it.

| # | Capability | Where specified | Status | Needs |
|---|---|---|---|---|
| C1 | Live vector effect with expand and stored fallback | kinds §2.3, persistence §4, D22 | Yes | T01, T03, T04, T12 |
| C2 | Painted pieces (own fill and stroke per piece) | kinds §2.3, D22 | Yes | T03, T04 |
| C3 | Instanced or referenced output (symbols, seed copies) | none | No (G-VEC-05) | T03, T04, T12 |
| C4 | Rendered tone or pixels under a vector effect | none; `layers@1` is raster-only and not in VC or FG | No (G-VEC-06) | T04 |
| C5 | Colour as values: RGB, CMYK with profile, spot with tint | kinds §2.1, D22 | Yes | T04, T15, T26 |
| C6 | Spot alternates, inks, separations, overprint | requirements R33 | Part (G-VEC-11) | T04, T11, T15 |
| C7 | Tool gesture at pen rate, one undo per drag | kinds §2.9, ui.md §5.4–5.5 | Yes | T01, T02, T05, T06, T07, T10, T13, T22 |
| C8 | Tool hover before the press | ui.md §4.7 (view canvases only) | No (G-VEC-07) | T01, T07, T10 |
| C9 | Snap provider | kinds §2.6 `geometry.snap`, ui.md §5.3, §5.6 | Yes | T05, T10, T13 |
| C10 | On-canvas handles and annotations | ui.md §2.9, §5.3, kinds `interact@1` | Yes | T01, T04, T07, T12 |
| C11 | Stable anchor ids and anchor selection | kinds §2.1 (topology revision only), document-api §9 | No (G-VEC-08) | T01, T07, T10 |
| C12 | Vector family edits beyond `path`, `replace`, `combine`, `stroke` | document-api §7.4; VC app ops | Part (G-VEC-09) | T01, T02, T04, T12, T15 |
| C13 | Owned objects with grips, references, plot list | kinds §2.12, D20 | Yes | T10, T11, T22, T24, T30 |
| C14 | Charts with series, last-good data | kinds §2.12 `element.chart`, D20 | Yes | T17, T29 |
| C15 | Collaborative widget state with identity and merge | kinds §2.12 `shared@1` (one line) | Part (G-VEC-04) | T33 |
| C16 | Use of a document's widget by a collaborator without the package | D24 forbids | No (owner, G-VEC-04) | T33 |
| C17 | Render of a node or region for a session entry | document-api §10, R17 | No (G-VEC-01) | T11, T24, T28, T32, T34 |
| C18 | Checks with staged fixes | kinds §2.6 `doc.checker` | Yes | T08, T11, T24, T25 |
| C19 | Bulk edit as one undo step over thousands of nodes | permissions §13 (1,000 steps) | Part (G-VEC-03) | T08, T23, T25, T26, T32 |
| C20 | Styles, variables, tokens | FG app commands; requirements W10 PART | Part (G-VEC-10) | T23, T25 |
| C21 | Plugin data readable by other packages | persistence §10 (private only) | No (G-VEC-12) | T11, T23 |
| C22 | Exporters to bytes or many files | kinds §2.6, D21 | Yes | T11, T14, T16, T27, T28 |
| C23 | Local data connector with snapshot | kinds §2.6 `data.connector` | Yes | T17, T29 |
| C24 | Network lookups usable while typing | permissions §9 (per-request review) | No (owner, G-VEC-02) | T15, T19, T20, T21, T35 |
| C25 | Network at all | permissions (after the core) | No until the broker | T11, T15, T17, T19–T21, T23, T27–T29, T31, T32, T34, T35 |
| C26 | Local inference for segmentation or generation | compute §9 (small operator list) | Part (G-VEC-14) | T31, T35 |
| C27 | Font outlines for any installed font; session fonts | compute §9 (`shape`, `raster` only), kinds §7 | No (G-VEC-13) | T08, T14 |
| C28 | 3D preview with the design as texture | ui.md §3.5 Viewer3d (no textures) | Part (G-VEC-20) | T11 |
| C29 | Painting into a large plugin-owned mask | D32 (whole-value placement data) | Part (G-VEC-21) | T06 |
| C30 | User script tier in VC | O4, kinds §3.2 `scripts@1` (not VC) | No (G-VEC-16) | T18 |
| C31 | Save or back up the document from a plugin | refused (apps/vectorcraft.md), D26 | No, by design (G-VEC-15) | T09 |
| C32 | Command point questions in VC and FG | D18, kinds §3.2 `prompts@1` (CC, SO, ST) | No (G-VEC-19) | T01, T05, T10, T13 |
| C33 | Code view and on-selection generation in an inspect slot | ui.md (no code widget) | No (G-VEC-22) | T27 |
| C34 | Shared drawing scale | none | No (G-VEC-23) | T10 |
| C35 | FG vector networks | apps/figcraft.md (lossy) | No (G-VEC-17) | T28 |

Totals: 11 Yes, 8 Part, 16 No.

## 6. Ranked gaps

Ranked by how many products each gap blocks or degrades, then by how central the product class is to the app, then by
size. Ids follow rank. "Owner" marks a gap that needs an owner decision, because it changes what users or authors
see, a data cap, or a rule. Each change is the smallest one found, preferring an existing kind, a host service or a
host widget over new plugin power.

| Id | Gap | What breaks | Smallest change | Chapter | Size | Owner |
|---|---|---|---|---|---|---|
| G-VEC-01 | No render of a node or region for session entries | Contrast over images (T24, FG081, FG083, FG086, FG089), screenshots (T32), video export (T28, FG078, FG079), mock-up placement (T34), fold preview texture (T11) | A host read `render(target, rect, scale, space) -> Image` under `media.read`, for commands, checkers, jobs and exporters; the result is evidence, never written back | document-api §10 | M | no |
| G-VEC-02 | Every network request, even a lookup, needs a reviewed one-use action | All catalogue and service plugins: T15, T19, T20, T21, T29, T35 and, once network ships, T17, T23, T27, T28, T31, T32, T34 | A "lookup" class in a reviewed connector descriptor: GET only, declared host and route, small request, no user content in the body, allowed under the standing grant with a rate limit; sends of user content keep the one-use review | permissions §9 | M | yes |
| G-VEC-03 | A draft holds at most 1,000 steps and 8 MiB | One-undo bulk edits: T08, T23, T25, T26, T32, and data population rows | Count a typed bulk op (same op over a node list) as one step with its own size cap, or let the host raise the cap for `command` with `preview@1` after a preview the user accepted | permissions §13, document-api | S | yes |
| G-VEC-04 | Collaborative widgets lack identity, keyed merge, private state and use without install | T33 (lil poll, Rock Paper Scissors, Alignment Scale), FG090, FG098–FG100 | Specify `shared@1`: the event carries a host-attested actor id; state types `PerActor<T>`, keyed map with per-key last writer, and counter; derived totals; private per-actor fields revealed by a host action. Decide whether a placed widget may run for a collaborator who has not installed it (contrary to D24) | kinds §2.12, persistence §13, D24 | L | yes |
| G-VEC-05 | `vector.effect` cannot emit instances; 1,000,000-segment cap | Full-page halftone (T04), Symbol Stipple (T03), SymmetryWorks with rich seeds (T12), FILTERiT, SymbolPaint, SymbolTexture, PatternPrint | Add an output form "instances": a reference to the source subtree or a document symbol (`asset.template`, D16) plus a transform and optional paint override per instance; the cap counts instances separately; expand makes native instances | kinds §2.3, D22 | M | no |
| G-VEC-06 | A vector effect cannot read the rendered tone under it or placed-image pixels | Sampled halftone and halftone on images (T04), image-driven stipple, SymbolTexture | A vector-kind input extension that supplies a host-rendered, down-sampled luminance or colour grid of the object's own appearance (and what lies beneath, when asked), keyed by the same revision as the paths | kinds §2.3, §3.2 | M | no |
| G-VEC-07 | `tool.pointer` has no hover phase | Pen rubber band (T07), hover highlights (T01), placement previews (T10), several Astute tools | Add `Hover(sample)` to the gesture enum with no transaction, overlay only, at most one per frame, same 8 ms turn | kinds §2.9, ui.md §5.4 | S | no |
| G-VEC-08 | No stable anchor ids and no anchor selection | Per-corner effects (T01), continue-path (T07), associative dimensions (T10), cleanup tools | Add an optional anchor id per anchor in `path segments` that the host keeps through edits it performs; add a vector-family part selector for anchors and segments | kinds §2.1, document-api §7.4, §9 | M | no |
| G-VEC-09 | Vector family edits stop at `path`, `replace`, `combine`, `stroke` | Width profiles (T02), pattern swatches (T12), recolour (T04), swatch writes (T15), appearance panels; all portable only as VC app ops | Promote VC's `set_anchor`, `split`, `set_paint` and an appearance-stack edit into the vector family, since FG, DC and ST need the same | document-api §7.4 | M | no |
| G-VEC-10 | No styles, variables or tokens family | T23, T25 and 13 FG design-system rows; DesignCraft and DeckCraft equivalents | A family with named styles and variables, modes, aliases, and "bound to" reads on nodes; FG and DC implement it first | document-api (new family), requirements W10 | L | no |
| G-VEC-11 | Spot colour has no alternate definition; no inks or separations family | T04 undercoat, T11 (Trapper, Viewer, Underprint), T15, VC017, VC079 | Add an alternate (Lab or CMYK) to the spot value; add a read-only inks family (ink list, separation preview by ink, overprint flags) | kinds §2.1, document-api §7.4 | M | no |
| G-VEC-12 | Plugin data is private to its package | Die-line roles read by exporters (T11), shared token data (T23), cut-line roles (VC081–VC087), GIS attributes (VC088) | Add a declared public attribute namespace: a package publishes a schema; any package with `document.read` can read it; writes stay with the owner package | persistence §10 | M | yes |
| G-VEC-13 | No glyph outlines by font and glyph; no session fonts; fonts in packages refused | Unoutline Text (T08), test typing (T14), font pickers (FG012) | Add a host `glyphs(font, ids) -> PathSet` service; allow a session-only font registered by a running entry, never installed | compute §9, kinds §7 | M | yes |
| G-VEC-14 | Inference operator list too small for segmentation and generation | Local background removal (T31), local assistants (T35), translation models | Add Sigmoid, Softmax, LayerNorm, BatchNorm, InstanceNorm, ConvTranspose and Gemm, with a conformance model per operator; raise the weight cap only with a measured memory plan | compute §9 | M | yes |
| G-VEC-15 | Plugins cannot save; autosave is not a host feature | T09 | Host autosave and backup settings in VC (and every app); no plugin power | apps/vectorcraft.md, D26 | S | yes |
| G-VEC-16 | No script tier in VC; a parallel JS engine sits outside the kit | T18 and every batch-export script | Decide O4 for VC: offer `scripts@1` with the Rhai tier, or keep `crates/js` and say so; two script systems in one app is a design break | decisions O4, apps/vectorcraft.md | L | yes |
| G-VEC-17 | FG vector networks do not fit `path segments` | FG vector tools, Lottie export (T28), To Path (FG061) | Add a second geometry layout, `vector network` (vertices, segments, regions), offered by FG and readable by vector kinds that declare it | kinds §2.1, D22 | M | yes |
| G-VEC-18 | Four text contradictions | Authors and app adapters read different rules | (a) Coordinates: document-api §7.4 "local transform" and compute §8 "affine transform" against D22 and kinds §2.1 "document space"; pick document space and fix both. (b) kinds §2.12 `element.widget` says documents without the plugin can replay accepted events; persistence §13 and document-api §13 say peers apply host-authored edits and never run the plugin; keep the latter. (c) persistence §13 does not say how DataBag keys merge under concurrent edits; state it. (d) kinds §2.12 calls `element.widget` "an interactive object everyone who opens the document can use", but its own conformance line ("no plugin: picture shown") and D24 mean only users with the package can use it; reword the purpose | document-api, compute, kinds, persistence | S | no |
| G-VEC-19 | VC and FG are not hosts of extensions their products need | VC: `prompts@1` (T01, T05, T10, T13), `live@1` (T11, contradicting kinds §4 #18), `nest@1` (listed in kinds §2.3 for vector kinds but kinds §3.2 limits it to raster, colour, material and audio kinds). FG: `workspace@1` (T23, contradicting kinds §4 #19), `inline@1` (T35), `layers@1` (T34) | Add VC and FG to the host lists, or fix kinds §2.3 and §4 to match §3.2 | kinds §3.2 | S | no |
| G-VEC-20 | Viewer3d has no image textures | Fold preview (T11), VC077, VC078 | Let Viewer3d map a host-rendered image (from G-VEC-01) onto mesh faces with UVs | ui.md §3.5 | S | no |
| G-VEC-21 | Tools cannot patch placement data | Texture masks (T06), mask brushes | Let a tool stage tile patches to a placement-data blob, merged by the host on End | kinds §2.9, D32 | S | no |
| G-VEC-22 | No code view widget and no on-selection inspect generation | T27, FG052 | Add a read-only code text widget with syntax roles; let `ui.inspector` declare "refresh on selection" with a time budget | ui.md §3, kinds §2.8 | S | no |
| G-VEC-23 | No shared drawing scale | Dimensions (T10), MAPublisher (VC088), rulers | A document or layer property "drawing scale" in the common family, shown in host rulers | document-api, apps/vectorcraft.md | S | no |

Owner decisions: G-VEC-02, -03, -04, -12, -13, -14, -15, -16 and -17 (9 of 23).

### 6.1 Notes on the top eight

**G-VEC-01.** Nothing in the design lets a command or checker see the document as drawn. Every accessibility checker
then judges declared fills, which is wrong exactly where it matters: text over photos and gradients. The read should
return pixels only to the entry, at a bounded size, and never become a document write, so it does not widen what a
plugin can change.

**G-VEC-02.** The broker as written is safe and unusable for the most common Figma plugin class. Search boxes,
thumbnails and "random photo" fill all issue many small GETs. The proposed lookup class keeps the descriptor reviewed
and the host pinned, and keeps the one-use review for anything that sends user content.

**G-VEC-03.** Figma's design-system plugins are bulk editors. A 1,000-step limit forces `batch@1`, which splits undo
and breaks the promise of one undo per command that apps/figcraft.md makes for FG014.

**G-VEC-04.** The widget contract is one sentence. A poll is the simplest collaborative widget, and it fails on
identity and merge. Figma's own documentation tells authors to key votes by session id because whole-value state
loses concurrent increments; we should give the merge types instead of the warning.

**G-VEC-05 and G-VEC-06.** These two decide whether Phantasm-class products can be built at print quality. The
halftone is the single most cited vector effect in both inventories (VC005, VC098, kinds §2.3's own purpose line).

**G-VEC-07 and G-VEC-08.** These decide whether Astute-class tools feel native. Requirements H20 calls Astute "the
best test of the tool contract at pen rate"; the contract passes the pen-rate test and fails the hover and anchor
tests.

## 7. Author experience

The five most complex products, as an author porting them would meet the design today.

### 7.1 Phantasm (T04)

- **Easy.** A halftone is a `vector.effect` with a generated form, a seed and host path kernels. Expand, stored
  fallback and "same seed, same geometry" come from the host and its conformance suite. Colour adjustments as
  `color.transform` over colour values with a space tag are cleaner than per-plugin colour handling.
- **Awkward.** Nine colour tools and a halftone mean twelve entries and one preset asset. Painted pieces work, but
  every dot is a full path with its own paint record.
- **Refused.** "Sampled" mode: the effect cannot see what it covers. Print-size output: the segment cap stops a
  full page. Halftone on a placed photo: no pixels reach a vector kind. An author would ship a screen-only halftone
  and say so in the listing.

### 7.2 VectorScribe and InkScribe (T01, T07)

- **Easy.** Gestures with ordered samples, host snapping, a staged transaction restated each update and one undo per
  drag (kinds §2.9). Options bars and HUDs are declared, not drawn.
- **Awkward.** Every anchor-level operation goes through VC app commands, so the tool is VC-only by construction.
  Anchor identity must be re-derived from geometry after each edit.
- **Refused.** The rubber band before the click and hover highlights (no hover phase). Per-corner live corner radii
  that survive point insertion (no anchor ids). Asking for a point from a menu command in VC (`prompts@1` is not
  offered).

### 7.3 CADtools (T10)

- **Easy.** A dimension as `element.object` with references, grips, snaps and a plot list is the best fit in the
  design; documents open without the plugin and still print correctly (D20). Dimension styles are presets.
- **Awkward.** References are to paths, not anchors, so a dimension must store a geometric guess (nearest anchor to
  a remembered point) and re-resolve it on each render. Drawing scale lives in the plugin's own namespace.
- **Refused.** Placement previews while hovering; picking points from a command; making the scale visible to rulers
  or other plugins.

### 7.4 Esko DeskPack (T11)

- **Easy.** Barcodes as protected `element.object`s, the box generator as `vector.generator`, preflight as
  `doc.checker` with staged fixes, ARD and 3D PDF as exporters. The composition in kinds §4 #18 holds up.
- **Awkward.** About 25 modules become about 30 entries in one package. Die-line roles must be copied into each
  consumer because no other package can read them.
- **Refused.** Ink lists, separations and overprint reads; a textured 3D fold preview; live preflight in VC
  (`live@1` is not offered there); PowerLayout and PowerTrapper clients until the broker.

### 7.5 Tokens Studio (T23)

- **Easy.** A panel, local JSON import and export, a checker and a command with preview. Token maths and aliases are
  pure code.
- **Awkward.** Variables, styles and modes are FG app commands, so the same plugin cannot serve DesignCraft. Token
  data must sit in a private DataBag under 8 MiB per package. A theme switch over a large file becomes several undo
  steps.
- **Refused.** Repository sync until the broker, then one reviewed action per request. Other plugins reading the
  token data in the file. `workspace@1` in FG, although kinds §4 #19 uses it.

## 8. What to build first to prove this ecosystem

Five reference plugins, one per contract under the most strain. Each one closes or measures a ranked gap.

1. **A halftone `vector.effect` (Phantasm class).** Proves painted pieces, seeds, expand-equals-render and the
   fallback on a file opened without the plugin. Measure the segment cap on A4 at 60 lpi, then build G-VEC-05 and
   G-VEC-06 against it.
2. **A pen `tool.pointer` (InkScribe class).** Proves the gesture contract at 240 samples per second inside 8 ms, and
   forces the hover phase (G-VEC-07) and anchor ids (G-VEC-08), the two smallest high-value changes.
3. **A linear dimension `element.object` (CADtools class).** Proves references, re-render on change with no session,
   grips and the measured fallback across save and reopen, and on a peer without the plugin.
4. **A local tokens panel (Tokens Studio class) in FG.** Proves a large bulk command with preview, undo as one step
   (G-VEC-03), and is the first client of a styles and variables family (G-VEC-10).
5. **A poll `element.widget` with `shared@1` in FG.** Proves collaborative state under concurrent votes from two
   peers. It fails today by design (G-VEC-04), and that failing test is what the specification needs.

Not chosen: an `asset.source` icon catalogue (it proves little until the network decision) and an accessibility
checker (it waits on G-VEC-01, which should be built first as a host read and then proven with that checker).

## 9. Sources

All read on 12 December 2026, through search-result summaries of these pages (no page was fetched in full; see
section 10). Design chapters cited are in this repository and are not repeated here.

### 9.1 Illustrator

| Product | URL |
|---|---|
| VectorScribe | https://astutegraphics.com/plugins/vectorscribe |
| VectorScribe Dynamic Corners | https://docs.astutegraphics.com/vectorscribe/dynamic-corners |
| VectorScribe PathScribe | https://docs.astutegraphics.com/vectorscribe/pathscribe-overview |
| Phantasm Halftone | https://docs.astutegraphics.com/phantasm/halftone |
| Phantasm halftone tutorial | https://astutegraphics.com/learn/create-a-halftone-effect-in-adobe-illustrator |
| Stipplism | https://docs.astutegraphics.com/stipplism/stipple-live-effect |
| Stipplism symbol variants | https://docs.astutegraphics.com/stipplism/symbol-stipple-live-effect/symbol-variants |
| DynamicSketch panel | https://docs.astutegraphics.com/dynamicsketch/dynamic-sketch-overview/dynamic-sketch-panel |
| DynamicSketch trim | https://docs.astutegraphics.com/dynamicsketch/action-tags/trim-paths |
| ColliderScribe | https://docs.astutegraphics.com/colliderscribe/snap-to-collisions-tool |
| Texturino | https://docs.astutegraphics.com/texturino/texture-brush-overview |
| InkScribe | https://docs.astutegraphics.com/inkscribe/inkscribe-overview |
| VectorFirstAid | https://docs.astutegraphics.com/vectorfirstaid/getting-started-vectorfirstaid |
| Autosaviour | https://docs.astutegraphics.com/autosaviour/autosaviour-overview |
| Missing plugins | https://astutegraphics.com/learn/plugins-are-not-present |
| Astute isometric | https://astutegraphics.com/learn/how-to-draw-in-isometric-projection-in-adobe-illustrator |
| CADtools 13 | https://platform.softwareone.com/product/cadtools/PCP-7914-8401 |
| Esko Studio essentials | https://site.esko.com/en/products/studio/studio-essentials |
| Esko Dynamic Barcodes | https://www.esko.com/en/products/deskpack/dynamic-barcodes |
| Esko DeskPack Advanced guide | https://docs.esko.com/docs/en-us/deskpack-advanced/24.03/userguide/pdf/deskpack-advanced.pdf |
| Esko Studio Toolkit for Boxes guide | https://docs.esko.com/docs/en-us/studiotoolkitforboxes/12/userguide/pdf/StudioToolkit_Boxes.pdf |
| SymmetryWorks | https://www.artlandia.com/products/SymmetryWorks/ |
| Isometrify | https://www.samolevsky.com/blogs/adobe-illustrator-scripts/isometrify |
| Fontself Maker | https://www.fontself.com/maker |
| Fontself colour fonts | https://help.fontself.com/faqs/color-fonts-101 |
| Datylon release 5.3 | https://www.datylon.com/blog/datylon-product-release-53 |
| Datylon comparison | https://www.datylon.com/datylon-vs-deltagraph |
| creold scripts | https://github.com/creold/illustrator-scripts |
| Pantone Connect | https://intercom.help/pantone/en/articles/6197809-what-is-pantone-connect |
| Pantone books removal | https://helpx.adobe.com/sea/illustrator/kb/pantone-plus.html |
| Artboard export script | https://github.com/davenquinn/export-artboards |
| Market list | https://www.creativebloq.com/illustrator/best-plug-ins-5132695 |
| Adobe plug-in page | https://helpx.adobe.com/illustrator/plug-ins.html |

### 9.2 Figma

| Topic | URL |
|---|---|
| Widget state and multiplayer | https://developers.figma.com/docs/widgets/widget-state-and-multiplayer |
| `useSyncedMap` | https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedmap |
| Widget undo and redo | https://developers.figma.com/docs/widgets/undo-redo |
| How plugins run | https://developers.figma.com/docs/plugins/how-plugins-run |
| Network requests | https://developers.figma.com/docs/plugins/making-network-requests |
| Manifest | https://developers.figma.com/docs/plugins/manifest |
| Codegen | https://developers.figma.com/docs/plugins/api/figma-codegen |
| Text review | https://developers.figma.com/docs/plugins/textreview-plugins |
| Working with text | https://developers.figma.com/docs/plugins/working-with-text |
| Tokens Studio sync | https://docs.tokens.studio/sync/sync |
| Tokens Studio GitHub sync | https://docs.tokens.studio/sync/github |
| Tokens Studio shared data | https://docs.tokens.studio/open-source/shared-data |
| Autoflow | https://www.awwwards.com/inspiration/autoflow-figma-plugin |
| Stark | https://www.getstark.co/figma/ |
| Stark release notes | https://www.getstark.co/release-notes/ |
| Design Lint | https://github.com/destefanis/design-lint |
| Design Lint handbook | https://designcode.io/figma-handbook-design-lint |
| Iconify | https://docs.iconify.design/design/figma/ |
| Content Reel | https://www.smashingmagazine.com/2020/10/speed-up-workflow-figma-plugins |
| Plugin roundup | https://blog.logrocket.com/ux-design/34-figma-plugins/ |
| Unsplash | https://unsplash.com/blog/unsplash-figma/ |
| LottieFiles plugin | https://lottiefiles.com/plugins/figma |
| LottieFiles docs | https://docs.lottiefiles.com/en/integrations/figma |
| Remove BG | https://www.remove.bg/a/figma-remove-background-plugin |
| Lokalise docs | https://docs.lokalise.com/en/articles/3732824-figma |
| Lokalise product | https://lokalise.com/product/apps/design-tools/figma/ |
| Builder.io Visual Copilot | https://www.builder.io/blog/figma-to-code-visual-copilot |
| Builder.io Figma to code | https://www.builder.io/figma-to-code |
| Magician text review | https://www.figma.com/blog/how-magician-uses-figmas-text-review-api/ |
| Chart plugin docs | https://pavel-kuligin.gitbook.io/chart |
| Chart plugin source | https://github.com/pavelkuligin/chart |
| FigJam voting | https://help.figma.com/hc/en-us/articles/9359912208663 |
| FigJam tables | https://help.figma.com/hc/en-us/articles/12583849250199 |
| Artboard Studio | https://artboard.studio/figma-mockup |
| Plugin weekly (Week 50) | https://figmapluginweekly.substack.com/p/week-50-first-anniversary-edition |
| Iconify user count | https://www.lilachbullock.com/best-figma-plugins/ |

## 10. Unverified

- No page was fetched in full; every product fact comes from search-result summaries of the pages in section 9.
- Each URL in section 9 is one the search returned; whether each page still says what the summary said is unchecked.
- How Illustrator stores and redraws a live effect's result art when the plugin is missing; whether VectorScribe's
  dynamic corners survive without the plugin.
- CADtools: DXF export losing associativity (forum post only); the 13.1.1 release date (download site only).
- Esko: the exact module count of DeskPack; which modules are separately licensed.
- Phantasm price (one marketing listing) and the subscription-only claim (forum post).
- Whether Iconify works offline; its 4.71 million user count (one paid-partnership blog).
- Autoflow's re-routing behaviour; similar plugins re-route only while open.
- The number of Stark vision simulations (sources differ).
- That the remove.bg self-serve API closed, and the date given for it.
- Magician's current availability after Figma acquired Diagram in 2023.
- Whether Artboard Studio uses a perspective warp; Table Creator's current features; lil poll's exact data model.
- That Figma plugins run only on demand is from the plugin docs' description of the run model, not a direct
  statement.
- That ArcGIS Maps for Adobe Creative Cloud (VC090) is retired, and the status of UI Faces (FG006).
- The identity of VC016 InkFlow as an Illustrator brush plugin.
- Whether any public background-removal model fits the inference operator list and the 128 MiB weight cap.
- Whether FG hosts `raster.effect` on fills (FG065), and whether FG has a viewport navigation API for FG097.
- The 8 ms Update budget for collision tools (T05) on dense art: not measured.
- The halftone segment estimate in T04 is arithmetic (595 × 842 pt at 60 lpi, four segments per dot), not a
  measurement of Phantasm's output.
