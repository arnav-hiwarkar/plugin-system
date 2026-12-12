# Illustrator and Figma needs review

## 1. Verdict on the research file

1. Trust the workflow list more than the feasibility ranking. This is a design review, with no implementation proof.
2. The draft limit is real. Count operations, including metadata writes, before predicting a failure.
3. A mode switch can hit one container. The example rename issues one write for every layer.
4. FigCraft specifies contrast evidence, network editing and public ballots. The shared interfaces lag those plans.
5. A vector effect gets paths and paint. Neither probes nor a permission turn the input into a rendered scene.
6. The full-page estimate is a useful stress case. It is neither a minimum nor a measured export.
7. Hover is missing even for collision tools. An anchor snap does not identify a selected anchor.
8. The network restriction is deliberate. A standing GET grant would change the owner's policy.
9. Several build sheets would fail binding or consent before reaching their reported losses.
10. Use the corrected verdicts in §4 and the ranked changes in §5. Keep the existing gate and inert open.

## 2. Product facts checked

Read on **12 December 2026** for every row. Numbers refer to lines in [the study](../vector-fig.md).
The links in the last column resolve to the vendor pages in §7. I used the page text, including the manuals'
descriptions of interactions. A claim marked unsupported needs more evidence. It may still be true.

| ID | Study lines and claim | Verdict | Evidence | Source |
|---|---|---|---|---|
| P01 | 107–111 PathScribe edits individual anchors and handles | Confirmed | Marquee selects points or handles. Shift changes membership. | [PathScribe][path] |
| P02 | 108–110 Dynamic Corners offers several shapes and converts native corners | Confirmed | Regular, negative and chamfered shapes exist. Conversion is restricted to regular corners. | [Corners][corner] |
| P03 | 138–140 Speed and stylus pressure drive width through a graph | Confirmed | The graph maps recorded input to a stroke weight between two limits. | [Dynamic Sketch][sketch] |
| P04 | 139–140 Joining happens at nearby ends and Shift switches it to manual | Wrong | Intelligent Joining trims intersections with one or two selected paths. Shift before dragging draws a trimming stroke. These are different actions. | [Panel §§5–6][sketch] |
| P05 | 160–162 Stipplism makes dots from symbols with seed and random rotation | Confirmed | The Symbol Stipple dialog has seed, overall rotation and variation. | [Symbol Stipple][symbol] |
| P06 | 161–162 Editing a symbol immediately updates every instance | Unsupported | Native symbol input is explicit. The manual does not promise that edit propagation or the identity of expanded copies. | [Overview][stips] and [dialog][symbol] |
| P07 | 164–176 Dot stipple can be treated as geometry scattering alone | Wrong | Tone must drive density, size or both. A colour mode also samples the source at each dot. | [Stipple §§3, 6][stip] |
| P08 | 165, 1195 Large outputs are plausible | Confirmed | The Stipple manual times 10,000 dots, displays the count in Preview and permits density up to 1,000%. It gives no page-wide minimum. | [Stipple §§1–2][stip] |
| P09 | 182–185 Sampled picks colour per dot | Confirmed | A single layer samples the source artwork. This does not establish access to unrelated layers behind the object. | [Halftone §1][half] |
| P10 | 183–184 Separations can have individual angles and offsets | Confirmed | The separation controls shift dots after composition to simulate misregistration. | [Halftone][half] |
| P11 | 187–188, 205 An undercoat needs spot ink | Wrong | The undercoat is an opaque colour, commonly white. Spot retention matters separately for overprint. | [Halftone §5 and Blend][half] |
| P12 | 203–204 A 60-per-inch grid is a plausible high-count setting | Confirmed | The product calls this DPI, accepts 0.01–600 and warns about hundreds of thousands of dots. See §3 for the calculation. | [Halftone §3][half] |
| P13 | 209–211 Collision spacing goes from 0.001 to 16,384 pt | Confirmed | This range applies with collision spacing enabled. Arrow keys adjust it mid-drag. | [Snap preferences][snap] |
| P14 | 211, 223–225 Collision markers appear during drag | Confirmed | The manual also keeps indicators on hovered paths after release and supports a second contact. | [Snap operations][snap] |
| P15 | 229–231 Texture Brush paints a 72 ppi mask by default | Confirmed | Resolution is configurable. The panel can reset, invert or remove the mask. | [Texture Brush][brush] |
| P16 | 251–253 InkScribe previews between clicks and shows ghost handles | Confirmed | The preview precedes the press. Hover changes point and handle feedback. Dragging a ghost creates a handle. | [InkScribe][ink] |
| P17 | 255, 268 A selected endpoint can resume drawing | Confirmed | A marquee can select points and segments. A sole open endpoint becomes active for continuation. | [InkScribe][ink] |
| P18 | 272–276 Unoutline matches installed glyphs | Confirmed | The first use scans installed fonts and builds a database. The operation can fail to match. | [VectorFirstAid][first] |
| P19 | 273, 288–289 Cleanup can cover a whole document | Confirmed | With nothing selected a check covers the document. Fix All can recheck. No minimum number of writes is given. | [Checkups][first] |
| P20 | 293–294 Autosaviour is free and saves, reminds and backs up | Confirmed | Backup copies require local saves. The panel shows elapsed and remaining time. | [Autosaviour][autos] |
| P21 | 312–314 CADtools dimensions follow artwork | Confirmed | The vendor also lists custom scales and paste between scales. I could not verify DXF associativity. | [CADtools][cad] |
| P22 | 341–342 Barcodes are protected vectors with bar width reduction | Confirmed | Editing goes through the palette. Reduction compensates for print spread. | [Esko][esko] |
| P23 | 372–373 Motif edits rebuild the pattern and swatches can be exported | Confirmed | The vendor lists linked motifs, swatch export and live swatch updates. | [Artlandia][sym] |
| P24 | 392–393 AxoTools projects art and draws on axes | Confirmed | The tutorial projects in place and draws constrained lines. It also shows extrusion. | [AxoTools][axo] |
| P25 | 411–413 Fontself makes OpenType and colour SVG fonts | Confirmed | The current requirement is CC 2025 or later. The page covers colour and opacity. | [Fontself][font] |
| P26 | 33, 432 Adobe removed the last Pantone books in October 2023 | Confirmed | Existing swatches keep working. New access to those books uses a licence through Connect. This does not cover all spot colours. | [Adobe][adobe] |
| P27 | 470–471 Datylon can refresh linked Google Sheets and OneDrive Excel | Confirmed | Refresh acts on a linked workbook. | [Datylon][datylon] |
| P28 | 88–90 A Figma plugin needs an iframe for network access | Outdated | Figma recommends its Fetch API and describes the iframe requirement as historical. | [Requests][fetch] |
| P29 | 90–91 The manifest limits domains | Confirmed | Domain patterns apply when configured. Wildcards and separate development entries exist. | [Manifest][manifest] |
| P30 | 88, 93 Plugins start only on user invocation | Wrong | Enabled text review starts automatically on text editing. The study itself later notes the exception. | [Text review][review] |
| P31 | 51, 93–94 Code generation updates Inspect on selection change | Confirmed | This applies after choosing that generator in Dev Mode. | [Codegen][codegen] |
| P32 | 51, 94 Its timeout is three seconds | Outdated | The callback reference specifies 15 seconds. | [Codegen][codegen] |
| P33 | 94–97 Multiple clients can act on one widget concurrently | Confirmed | Figma describes two users clicking the same counter at once. | [Multiplayer][multi] |
| P34 | 96–97 A whole-value increment can lose one vote | Confirmed | Both clients read the old count and store the same successor. | [Multiplayer][multi] |
| P35 | 96–97, 790–792 Map conflicts resolve per key | Confirmed | Different keys merge. A single key still uses last writer wins. The example keys votes by session. | [Map][map] and [multiplayer][multi] |
| P36 | 97 Each user has widget undo | Confirmed | Undo applies an inverse to the current mapping. | [Widget undo][undo] |
| P37 | 101–102, 789 Every collaborator can use a placed widget | Wrong | Everyone can see it. Interaction requires edit access, including open-session visitors. Organization approval may apply. | [Use widgets][use] and [overview][widget] |
| P38 | 509–511 Iconify offers over 200,000 editable vector icons | Confirmed | The page now advertises over 300,000 and SVG import by button or drag. No offline guarantee found. | [Iconify][icon] |
| P39 | 529 Random fill works for multiple shapes | Confirmed | The official plugin walkthrough selects one or several shapes before random insertion. | [Unsplash][photo] |
| P40 | 530 The API has attribution and hotlink requirements | Confirmed | The guidelines also cover a separate download notification. Integration-specific exceptions were not verified. | [Guidelines][terms] |
| P41 | 541–543 Eight shapes necessarily mean eight requests | Wrong | One random-photo query can return up to 30 records. Loading the images and reporting uses are separate. | [Random photo][random] and [guidelines][terms] |
| P42 | 589–590 Tokens Studio stores shared document and node data | Confirmed | Other tools can read document tokens and node decisions. Large values and themes use compressed chunks. | [Shared data][data] |
| P43 | 592–593, 606 Remapping can touch the whole file | Confirmed | Bulk remapping can span every page. The manual warns about large files but does not require 5,000 writes per theme change. | [Remap][remap] and [scope][scope] |
| P44 | 614–615 Stark offers contrast suggestions, simulation and annotations | Confirmed | The page lists colour suggestions, vision simulation, alt text, landmarks and focus order. | [Stark][stark] |
| P45 | 671–672 Visual Copilot maps design components to code | Confirmed | The announcement describes AI mapping and labels custom component support a private beta at launch. | [Builder][builder] |
| P46 | 714 Chart ships 21 chart types | Wrong | Its current product page lists 16 standard types. The older manual illustration advertises 13. | [Chart][chart] and [manual][chartdoc] |
| P47 | 714–715 Chart supports random, pasted, CSV, JSON and Sheets data | Confirmed | The vendor supports uploaded JSON and a linked HTTPS API as distinct paths. | [Chart][chart] |
| P48 | 747–748, 1185 The self-serve remove.bg key workflow is current | Outdated | Canva confirms the endpoint stopped accepting requests on 1 December 2026. Migration requires a different service. | [Canva][canva] |
| P49 | 768–769 Lokalise sends screenshots and can keep inline formatting | Confirmed | Both are settings. Screenshots highlight keys. Frames over the documented 16,000 × 16,000 limit are excluded. | [Lokalise][lok] |
| P50 | 790 FigJam hides other votes until the session ends | Confirmed | This is the built-in voting session. The participant still sees their own votes. | [Voting][voting] |
| P51 | 789–795 lil poll itself requires secret ballots | Unsupported | Neither the native voting guide nor the widget guide establishes this. A hidden results toggle alone offers no confidentiality. | [Voting][voting] and [multiplayer][multi] |
| P52 | 813–816 Artboard Studio places a frame design in a mock-up | Confirmed | Sign in, import the mock-up, populate its frame and explicitly render. A limited free plan exists. | [Artboard Studio][art] |
| P53 | 813–814 This Figma plugin offers 5,000+ mock-ups and animation | Unsupported | The cited plugin page describes categories and rendering. I found neither the stated count nor an animation guarantee there. | [Artboard Studio][art] |
| P54 | 832–834 Magician used text review for inline suggestions | Confirmed | Figma describes Magic Copy while typing, alongside Magic Icon and Magic Image. This is historical evidence. | [Figma][magic] |

I did not verify lil poll's implementation, Autoflow's closed-session behavior, the script collection's download
count, or a compatible matting model. No conclusion below depends on a market ranking or reverse engineering.

**Tally** · 54 checks. 41 confirmed, 7 wrong, 3 unsupported and 3 outdated. P07 and P51 test product
requirements inferred in the study. P48 refers to the workflow in T31. The closure flagged in §10 is confirmed.

## 3. Design citations checked

Paths below start at `docs/system/`. VC means `apps/vectorcraft.md`, FG means `apps/figcraft.md`.
Numbers after a file name are line numbers. D numbers refer to [decisions.md](../../decisions.md).
“Confirmed” means a written contract, “weak” a mention or conditional promise, “wrong” a wrong citation,
and “missed” a stronger route elsewhere. Each row counts once. The second table covers every original gap.

Lines 448–449 of the [spine](../../00-spine.md) close the extension vocabulary. In `kinds.md:21–22`
“the app chapter wins for that app” on slot differences. Line 1840 says “Offered by (first hosts)”.
Omission from that column is no evidence of a first offer. It is also no permanent ban. A kind outside the
“Applies to” column has a different problem. Its contract must change first. D27 and D31 govern actual binding.

### Claims that a capability exists

| ID | Study lines | Result | Chapter evidence and limit |
|---|---|---|---|
| A01 | 122 Numeric anchor edits | Confirmed | VC:136 “set_anchor(segment, anchor)” and “split(segment, t)”. |
| A02 | 123, 150, 197, 599 Panels use workspace | Wrong | ui.md:759 “Dock panel / task pane” takes `ui.panel`. Line 781 “A full-window page” takes `ui.page`. D35–36. |
| A03 | 125, 1023 Offset and boolean services | Confirmed | compute.md:1005 “boolean(a,b,op,tolerance)” and “offset(paths,d,join)”. This alone supplies no pixels. |
| A04 | 125, 919 Always stores result geometry | Weak | persistence.md:512 “Materialized geometry or original paths with appearance badge”. Delivery may block. |
| A05 | 127 Preview and Cancel | Confirmed | kinds.md:1871 “Cancel restores” and “OK commits once”. |
| A06 | 149, 153–154 Ordered pen stream | Confirmed | kinds.md:1503–1517 “240 samples per second processed without dropping End”. A conformance target only. |
| A07 | 153 One undo per gesture | Confirmed | sdk.md:1556–1557 “the last restated change becomes one undo step”. |
| A08 | 171, 1024 Seeded vector output | Confirmed | kinds.md:570 “same seed same geometry”. VC:192 stores the seed on the row. |
| A09 | 172 Symbol instance from a template | Weak | kinds.md:1835 “a symbol is an `asset.template`” classifies an asset. Line 1845 offers referenced paths, never a live instance output. |
| A10 | 194, 920 Per-piece paint | Confirmed | kinds.md:556–558 “each with its own fill and stroke paint”. sdk.md:949 “painted(paint)”. |
| A11 | 195, 201 Colour adjustments | Confirmed | kinds.md:527–530 “restricted to pointwise nodes”. VC:179 “list of colour values”. Limits the claim to pointwise work. |
| A12 | 196, 240 Painted raster effects | Confirmed | VC:178 “object surface at the raster-effect resolution plus outset”. |
| A13 | 197 Recolour edits | Confirmed | VC:139 “set_paint(node, row, paint)” and VC:167 “recolor.apply”. |
| A14 | 219 Spatial query | Confirmed | document-api.md:327 “intersects(self, rect: Rect)” with bounds and space checks at 349–350. |
| A15 | 223 Snap cache | Confirmed | kinds.md:1091–1093 “per view region and document revision” and “hit-tests every pointer sample itself”. |
| A16 | 224–225 Contact fits the time budget | Weak | kinds.md:1513 “an Update turn ≤ 8 ms” sets a deadline. Lines 1101–1103 cap cached candidates at 4,096. No contact benchmark. |
| A17 | 241, 244–247 Placement mask writes | Confirmed | persistence.md:189–193 “replace the blob in a transaction”. The entry needs edit scope on the placement. |
| A18 | 247 Shader-only always unavailable on CPU host | Wrong | VC:207–209 “wgpu device borrowed from eframe when one exists”. Unavailable without the device or another eligible path. |
| A19 | 262 HUD and handle drags | Confirmed | ui.md:686–688 “free(id)” delivers drags. Line 736 offers “ov.hud”. Passive overlays have no hits. |
| A20 | 283, 357, 603, 624, 646 Read-only findings and fixes | Wrong | kinds.md:1078 “`document.read` and `document.propose`”. permissions.md:125–130 requires reviewed fixes. Add propose on each checker. |
| A21 | 302 Timer | Confirmed | kinds.md:1603–1608 “minimum 1 s” and “background”. VC:59 offers it. |
| A22 | 324, 576 References, grips and plot | Confirmed | kinds.md:1676–1685 “Geometry tied to host anchors” and “host re-renders when they change”. See §6 for SDK differences. |
| A23 | 326 Namespaced attributes | Confirmed | VC:144 “Namespaced by entry”. This does not define an interoperable drawing scale. |
| A24 | 354 Box generator | Confirmed | kinds.md:578 “may read the frame bounds it fills”. VC:177 returns generated children. |
| A25 | 355 Fold preview geometry | Confirmed | ui.md:475 “meshes, paths and points in 3D” with picks. No texture binding there. |
| A26 | 383 Create a native pattern swatch | Weak | VC:167 names “swatch.new”. VC:76 names “pattern libraries”. Neither defines writing a live repeat from a seed. |
| A27 | 402–404 Transform and snap | Confirmed | VC:167 “object.transform”. kinds.md:1092 “lines and curves” support a plane grid. |
| A28 | 421–422 Read grant suffices to store glyph map | Wrong | persistence.md:902–904 “write requires scoped `document.edit`”. Keep the map in session or move writes into an authorized command. |
| A29 | 423, 425 OTF bytes | Confirmed | kinds.md:1194–1195 “bytes” to a “staged sink”. VC:359 explicitly names the font encoder. |
| A30 | 462–466 Host plan for layer and artboard export | Weak | kinds.md:1191 “as the slot defines”. VC:63 “Export for Screens” says nothing about a plan for isolated layers. |
| A31 | 480, 723 Stable chart data | Confirmed | kinds.md:1753–1757 “Stable series roles”, “Editable marks”, “Last-good data”. Both apps appear at 1751. |
| A32 | 481, 724 Local refresh | Confirmed | kinds.md:1150–1151 “a snapshot with a revision and row keys”. VC:66 and FG:67 both offer it. |
| A33 | 519, 522–524 Bundled library | Confirmed | kinds.md:1130–1141 “a typed drop” and “None for bundled content”. FG:66 supplies the browser. |
| A34 | 525 Package ceilings in permissions §6 | Wrong | permissions.md:605 “Files and private data”. engine.md:200–201 says “Members” ≤ 4,096 and “unpacked total ≤ 512 MiB”. |
| A35 | 561–562 Sign-in | Confirmed | permissions.md:891–897 “PKCE S256” for approved OAuth connectors only, after core. |
| A36 | 580–583 Deleted connector target | Confirmed | FG:206–210 “labeled broken-end fallback after deletion”. Reflow and remote changes use host geometry. |
| A37 | 599, 607 Variables and styles | Confirmed | FG:141–146 “style.apply”, “variable.bind” and “variable.setMode”. |
| A38 | 599, 1065 DataBag quota | Confirmed | persistence.md:895–897 “8 MiB combined per package ID” and “64 KiB per value”. |
| A39 | 625 Vision simulation | Confirmed | kinds.md:523–530 “vision simulation”. FG:57 “Effects and accessibility proof”. Full composited coverage needs testing. |
| A40 | 663 Ordered rename | Confirmed | document-api.md:340 “a host ordering”, 1407–1412 “tx.set(node.id(), common::NAME, name)”. |
| A41 | 701–704 Lottie import and export | Confirmed | kinds.md:1170–1172 “builds a staged draft” and 1195 “staged sink”. FG:396 says “local subset offline”. |
| A42 | 740–743 Editable native table children | Weak | FG:379 “Editable keyed grid” is a target. kinds.md:1693–1699 promises a rendition. document-api.md:823 specifies chart data. |
| A43 | 756, 844 Inference on a command | Wrong | kinds.md:1854 “Raster kinds, text providers, `job`”. An FG model asset at FG:51 does not grant a command this extension. |
| A44 | 778 Styled text | Confirmed | FG:108 “UTF-8 and styled runs” and 119 “run-safe text replacement”. |
| A45 | 801 Fallback picture | Confirmed | persistence.md:551 “interactions absent”. FG:198–200 adds native shape and text children. |

### Gap citations

| G-VEC | Study line | Result | Chapter evidence and actual boundary |
|---|---|---|---|
| 01 | 966 | Missed | FG:116 “approved composited region” and 335 “scoped pixel evidence”. document-api.md:1201,1219 “source or evaluated output” takes an asset. kinds.md:1191 allows “rendered frames”. Arbitrary nodes remain distinct. |
| 02 | 967 | Confirmed | permissions.md:852–853 “Every request, including a lookup” and “one-use action”. Core refuses even lookup at 832–838. |
| 03 | 968 | Confirmed | permissions.md:1047–1048 and document-api.md:1336–1338 “1,000 steps and 8 MiB per draft”. It counts steps. See below. |
| 04 | 969 | Missed | FG:201–202 “approved document-local actor identity”, 287–288 “apply changed keys in authoritative order”. kinds.md:1880 only says “Per-field merge”. |
| 05 | 970 | Confirmed | kinds.md:555–558 “bounded to 1,000,000 segments”. sdk.md:946–949 offers contours, copies and paint. No references in the output. |
| 06 | 971 | Confirmed | VC:176 “through their outlines”. sdk.md:915 “the whole input in, the whole output out”. kinds.md:1844 “Raster kinds” for layers. |
| 07 | 972 | Confirmed | sdk.md:1554–1555 “Begin”, “Update”, “Commit”, “Cancel”. ui.md:625 “hover” belongs to view canvases. |
| 08 | 973 | Confirmed | kinds.md:321 “stable path id”. document-api.md:738 “stable segment identities where offered”, 309–312 no anchor part. VC:112–113 rejects stale segments. |
| 09 | 974 | Missed | document-api.md:748–751 includes stroke. VC:138 specifies “Width profile knots by arc length” on that operation. The portable stroke schema remains incomplete. |
| 10 | 975 | Confirmed | document-api.md:610–628 lists the families. FG:110 “alias, collection and mode” is app-specific. research/requirements.md:770 calls W10 “PART”. |
| 11 | 976 | Confirmed | kinds.md:322 “spot with ink identity and tint”. VC:202 “spot channels are not passed to raster effects”. compute.md:70 allows an optional ink layout without a VC offer. |
| 12 | 977 | Confirmed | persistence.md:887–893 “package ID and entry ID” plus digest. Lines 904–905 “Other plugins cannot enumerate, read or write”. |
| 13 | 978 | Missed | kinds.md:1845 “glyph outlines with glyph ids” for bound or referenced layers. compute.md:1004 “clusters and advances”. Neither grants arbitrary installed outlines. |
| 14 | 979 | Weak | compute.md:1016–1024 “opset 17” and “128 MiB weights” constrain the model. No failed model or proof that every segmentation model fails. |
| 15 | 980 | Wrong | kinds.md:2172 reserves “Saving, autosave, undo history”. persistence.md:980 “Copy the last committed native revision”. VC:162 refuses plugin save. |
| 16 | 981 | Weak | kinds.md:1874 first hosts exclude VC. VC:293–298 “one plugin system and one automation surface” explicitly separates user scripts. O4 covers language. |
| 17 | 982 | Missed | FG:175–178 “typed network projection for editing junctions and winding”. Line 119 requires topology validation. Only portable contours lose these links. |
| 18 | 983 | Weak | compute.md:974 says “document space” explicitly. kinds.md:1740 says “interactions absent”. §6 separates actual conflicts from unspecified rules. |
| 19 | 984 | Weak | kinds.md:1840 “first hosts”, 1855 excludes vector from nesting, 1868–1872 covers the other cited questions and providers. §6 tests all six. |
| 20 | 985 | Confirmed | ui.md:475 “host orbit, lights and picking”. UV attributes at kinds.md:323 do not bind an image to the viewer. |
| 21 | 986 | Confirmed | sdk.md:1590 “tx.set_placement_data”, persistence.md:994 “whole-value rule”. document-api.md:723 offers “PixelPatch” for image layers. VC:105 excludes that family. |
| 22 | 987 | Missed | kinds.md:1422 “Selection change remounts with the new target”. FG:74 “Design and Inspect fields”. ui.md:383 includes “code(t)”. |
| 23 | 988 | Confirmed | VC:117 “units, colour mode, raster-effect resolution, profiles, artboards” and 188–189 lengths stored in points. No shared model-to-paper ratio. |

**Tally** · 68 citations. 45 confirmed, 7 wrong, 10 weak and 6 missed. The 23 gap rows assess the
underlying citation. §5 judges the suggested remedy separately.

### What the limits actually count

**Bulk edits.** A semantic edit is one typed operation. Its expanded effects, work and history still count
(document-api.md:618–622). The example rename at 1405–1415 uses one setter per object, also shown at sdk.md:1949.
With no other steps, 1,000 small writes can fit the step ceiling. Write 1,001 exceeds it. A failure discards the
draft (permissions.md:520–522). No automatic split follows. Neither sending chunks nor preview raises the ceiling.
A new invocation would create separate history. The `batch@1` row at kinds.md:1873 covers receipts and restart.
Document-api.md:1272–1275 says “One transaction per destination”. There is no promise of one undo per item.

Test two workloads on the same 5,000 layers. First switch an inherited mode once at the container (FG:146).
Then remap 5,000 distinct local bindings, with separate metadata where needed. Only the second necessarily
outgrows a loop of single-target setters. Paging at most 512 rows needs at least ten pages. A single
`collect_all` fails above 4,096 (document-api.md:385–393). Pre-project names and keys under the 128-call command
budget (permissions.md:1037). For Fix All require one commit or complete refusal (kinds.md:1083).
P19 and P43 justify large scopes. The 3,000 errors and 5,000 writes are hypothetical fixtures.

**Output size.** One fully populated square grid at 60 dots per inch on 595 × 842 pt gives
`595 × 842 × (60 / 72)² ≈ 347,910` positions. Four cubic segments per closed circle gives about 1,391,640
segments. One million segments fit 250,000 such dots before other geometry. At 50% occupancy that same grid
takes about 695,820 segments. Edge clipping, tone, separation count, symbol complexity and dot shape matter.
P12 supports the order of magnitude. It does not establish the number of cubic segments Astute emits.

P08's 10,000 plain dots would take 40,000 segments under that assumption. Flattening 10,000 symbols of 101
segments each takes 1,010,000. This is a hypothetical stress case. Test 250,000
and 250,001 circles, rich symbols, and an undercoat. Six f64 coordinates alone cost 48 bytes per anchor.
One million anchors need 48 MB before flags, offsets, paint or input. Check the 64 MiB span and 128 MiB
working budget too (permissions.md:1036). On overflow VC:190–191 requires a marked pass-through.
Splitting an effect into independent placements can introduce seams and still hits document limits.

**Pixels.** A processor cannot call the document (kinds.md:264–265). D8 probes reduce an admitted input.
The two 64 KiB rounds at kinds.md:268–275 create no new input. A path's paint reference, mask coverage,
a glyph outline and a source bitmap are distinct. A vector effect gets neither its fully rendered source
nor the composite below it. A painted effect gets the object's surface but returns a surface (VC:176–179).
A session command could sample a placed image and bake ordinary paths with scoped document read, edit
and `media.read` (VC:105).
That leaves no automatic dependency on later edits. Test a gradient under a prior effect, a placed photo
and a background-only change. The manuals establish source sampling. They do not require arbitrary backdrop access.

**Drawing.** UI §5.6 supplies raw and snapped positions during a gesture. Free handles permit a current-view
hit. A tool can hit-test its admitted contours itself, continue an endpoint in that revision and draw a marker.
It cannot publish native partial selection through `set_selection(nodes)` (VC:145). It cannot keep a dimension
attached after arbitrary topology edits by remembering an index. Stable path IDs and stale-segment refusal solve
different problems. Test no-button movement, an endpoint picked after release, insertion before that endpoint,
a split and deletion. Preserve an unambiguous attachment or report a broken one. Never silently pick the nearest.

**Voting.** For `element.widget` with `shared@1`, suppose A and B choose blue from the same base.
Updating a common count from zero to one twice is unsafe. Figma's distinct session keys give two entries.
A session is no proof of one human across devices. A key per option would still collide.
The proposed FG host can bind each accepted choice to a document actor,
order distinct keys and derive the count (FG:198–204,285–291). The common SDK returns replacement parameters
(sdk.md:1664–1673). It gives no portable ballot operation. D25 permits mergeable values and whole opaque state.
An encoded dictionary in one blob does not gain key-level merge. The host can reject conflicting writes
(document-api.md:1283–1285). Predicting a guaranteed lost vote overstates the failure.

Test two concurrent votes for one option, duplicate delivery, the same actor reconnecting, a changed vote and
undo by A preserving B. A viewer without the package sees the committed materialization. An editor without it
cannot invoke guest behavior either (D24, persistence.md:551,1137–1138). Figma documents a shared object that
eligible editors can use without separately launching a companion plugin. It does not promise unrestricted use
or document exactly how code is installed. Keep controls inert until the editor explicitly enables the entry.
Secret simultaneous reveal needs separate trusted storage and rules. A public tally needs neither.

**Asset libraries.** A bundled index or picked folder works today in the design. Grouping icons into indexed
members addresses the member count only. Measure decoded bytes, licensing metadata and thumbnails separately.
After core, the standing grant still does not pay for a request. A free-text term must be reviewed. The host
pins the route, payload and account. No arbitrary returned URLs, redirects, automatic retries or follow-up
fetches (permissions.md:846–879). Limits start at two in flight, ten per minute per entry, 256 KiB out and
2 MiB decoded per response (881–887). A page of metadata and embedded thumbnails could fit one reviewed
exchange. A returned photo URL is no authority to load it. P40 adds delivery and reporting obligations.
Even a user-approved search cannot implicitly authorize CDN loads. Count the actual exchanges.
Keep queries local over a licensed snapshot where possible. Search terms, IDs and timing can carry document data.

## 4. Verdicts retested

B means the named workflow fits a host contract. L keeps a useful workflow with an explicit loss. X means the
defining service, authority or execution model remains missing. I allow correcting a grant or slot in the sheet.
A different service, an independent application or an unverified model does not rescue the named product.
The verdicts cover the stated workflows, without implying parity with every feature the vendors sell.

| ID and product | Old | New | Attempt to break or rescue |
|---|---|---|---|
| T01 VectorScribe | L | L | Point selection and several handles at once (P01) do not survive a host tool switch through whole-node selection. Numeric changes still work. |
| T02 DynamicSketch | L | B | Could not break the described VC sketch after using VC:138. Capture the selected paths, fit knots, trim intersections and join on the draft. Test two selected paths and Cancel. An identical FG offer is outside this verdict. |
| T03 Stipplism | L | L | Tone-driven density over a photo already breaks plain dots (P07). A constant tone over a flat fill works. Flattened symbols lose live identity. |
| T04 Phantasm | L | L | Sampled vector dots on rendered art fail even below the cap. Solid undercoat survives. Separate overprint proof remains missing. |
| T05 ColliderScribe | B | L | After release, move over another contact without pressing (P14). Cached snaps do not call the tool. Keep drag-time contact code in the tool. |
| T06 Texturino | L | L | A full-size mask update can exceed the tool output limit. A short stroke list or small mask fits. Host sample batching need not copy a blob per sample. |
| T07 InkScribe | L | L | Before the next press there is no moving segment preview (P16). A revision-local endpoint hit alone is possible. |
| T08 VectorFirstAid | L | L | Installed-font matching (P18) exceeds the bound glyph surface. Local path cleanup survives. Whole-file Fix All must handle rejection. |
| T09 Autosaviour | X | X | Timer and status can remind. Neither an exporter nor an edit can save the current project in place. Recovery snapshots are a separate host operation. |
| T10 CADtools | L | L | Insert a point before a dimension's referenced point. A stale reference cannot guarantee the same attachment. VC:103 gives read-only native dimensions. |
| T11 DeskPack | L | L | Protected barcode content works. A textured fold, ink-separated proof and live server jobs do not follow from the viewer and exporter. |
| T12 SymmetryWorks | L | L | A motif containing text or an image cannot stay linked through path copies. A single pattern need not use all 17 symmetry groups. |
| T13 AxoTools | B | B | Could not break the selected projection and constrained line workflow in P24. Use transforms and the active tool. This excludes full extrusion and view navigation. |
| T14 Fontself | L | L | Curves can preview letters and a sink can write OTF. No session font for native layout. Give the map writer edit scope if storing it. |
| T15 Pantone Connect | X | X | User-supplied swatches preserve colours. They do not provide licensed live book access or account search. |
| T16 Batch exporter | B | L | Artboard enumeration and staged files work. No VC slot promises isolated layer renders at each requested scale. The page family at document-api.md:953–960 lacks this operation. |
| T17 Datylon | L | L | A file refresh and chart snapshot fit VC:66,75. Linked workbook refresh needs an approved online connector. |
| T18 creold scripts | X | X | VC user automation remains outside the kit. A manual command port loses unpackaged JSX execution. Neither Rhai nor a file suffix proves Illustrator object-model compatibility. |
| T19 Iconify | L | L | A small indexed pack works. One member per icon fails at 4,096 members. The live catalog and drag-time remote fetch remain unavailable. |
| T20 Unsplash | X | X | A local photo folder cannot reproduce live search. Search results alone cannot fulfill actual image delivery and reporting (P39–P41). |
| T21 Content Reel | L | L | Offline lists can fill selected layers. Private team collections require the account backend. Add scoped reads for selection discovery. |
| T22 Autoflow | B | B | Could not break the two-endpoint workflow using host anchors after layout. Absent clients can apply committed geometry. A custom obstacle solver on every peer is unproved. Drop the superiority claim. |
| T23 Tokens Studio | L | L | One mode change can fit. Rebinding independently styled nodes and sharing token marks across tools still fail at scale. A pull connector does not push a repository commit. |
| T24 Stark | L | L | Scoped contrast survives via FG:116. The sheet lacks grants for the checker, and paint transforms alone do not guarantee a complete frame simulation over images and blends. |
| T25 Design Lint | L | L | Style queries work. Selecting the results is different from writing 3,000 independent overrides. Fix All may refuse the latter. |
| T26 Rename and replace | L | L | A 1,001-name loop fails. A single typed colour replacement may fit (FG:371). The number of selected layers alone cannot settle both. |
| T27 Visual Copilot | X | X | A selection-driven inspector can show local code. The hosted component mapping and conversion service is absent. |
| T28 LottieFiles | L | L | Supported motion and vector subsets can export. A rendered-frame slot is possible. No complete mapping for interactive prototype state or hosted upload is promised. |
| T29 Chart | L | L | Embedded rows and local files work. Multiple charts may share a source snapshot. Remote refresh remains gated. |
| T30 Table Creator | B | L | A keyed drawing is possible. A rendition cannot itself expose editable native component overrides. Try frame creation and instance placement (FG:133,148–150) with explicit row and column edits. |
| T31 Remove BG | X | X | Old self-serve keys have expired as a route (P48). A qualified local job could replace the workflow. No matching model or FG inference offer is established. |
| T32 Lokalise | X | X | Local keys and translations round-trip. They cannot update an account project with contextual screenshots. |
| T33 lil poll | X | L | FG specifies public choices, authoritative ordering and undo. Limit participation to enabled editors. Missing-package editors only see results. Private reveal and a portable ballot type remain open. |
| T34 Artboard Studio | X | X | A bundled mock-up can warp supplied pixels. The defining signed-in library is unavailable. A live reference to another frame is also unproved. |
| T35 Magician | X | X | A local text checker can suggest alternatives. It does not reproduce the hosted generators. The operator list alone cannot disprove all local generation. |

**Transitions** · B → L 3 (T05, T16, T30), L → B 1 (T02), X → L 1 (T33).
B → X, L → X and X → B are all zero. Nineteen stay L.
Two stay B and nine stay X. The corrected totals are **3 B, 23 L, 9 X**.

## 5. Gaps confirmed, corrected, rejected and added

### Disposition of each original proposal

The citations are in §3. The numbers in the last column refer to the ranked list below. A new public API,
visible behavior, data limit or policy needs the owner under the research brief. A correction to match an
existing decision or a test of an existing promise needs no new decision. No proposal here requires a second
gate, in-process native code or execution on open.

| G-VEC | Assessment and smallest action | Decision or constraint | Owner | Rank |
|---|---|---|---|---|
| 01 | Narrow. Separate bounded audit evidence, user-exportable frame captures and live processor dependencies. Reuse a scoped target on the existing projection. An evidence-only image cannot also authorize an upload. | D15 and media scope cover every contributing layer. D21 governs export slots. | Yes | 4 |
| 02 | Keep the core refusal. Reject the standing GET exception. A query or asset ID can contain private text. First try explicit search with one reviewed page of results. | A silent lookup conflicts with permissions §9, O1's default and the owner rule if enabled in core. | Yes | 1 |
| 03 | Keep only independent multi-target writes. Start with typed ordered names and binding edits. Limit expanded targets, history, bytes and work. Reject invalid rows atomically. | Preview cannot lift limits. D30 keeps fixes reviewed. | Yes | 2 |
| 04 | Split. Give the host one public choice per document actor and widget. Derive totals after merge. Explicit approval remains necessary. Reserve private reveal for another decision. | D24 excludes document activation. D25 forbids merging opaque bytes. | Yes | 7 |
| 05 | Split repeated painted geometry from native symbol references. First add a bounded repeated path with transforms. Reject cycles, charge expansion and require a matching fallback. | D16 describes templates. D22 needs an optional output extension. | Yes | 6 |
| 06 | Keep source sampling only. Add an explicitly bound pre-effect grid with colour space, sample positions, resolution and revision. Include T03. | D8 probes cannot grant input. Changes to unrelated background layers must not trigger reads. | Yes | 5 |
| 07 | Keep. A coalesced pre-press and post-release move with overlay output is enough. Clear on leave, focus loss, tool switch and revocation. | No edit transaction or simulated trusted gesture. Use D51 names. | Yes | 3 |
| 08 | Split selection in one revision from durable attachment. Define remap, deletion and ambiguous split outcomes before adding optional IDs. | Keep D22's layout valid and reject stale parts. | Yes | 3 |
| 09 | Narrow to tested differences in stroke, paint and repeat semantics. Promoting four operations would not itself define pattern swatch creation. | D31 promotes semantics shared by a second host. | Yes | 11 |
| 10 | Defer a new family until a second app agrees on alias, mode and binding semantics. Qualify FG operations first. | D31. Do not duplicate app commands without a second consumer. | Yes | 11 |
| 11 | Real for print. Resolve the existing ink ID to an alternate and overprint flags. A read-only proof cannot set trapping or underprint intent. | D22 and host colour management. No mandatory spot undercoat. | Yes | 8 |
| 12 | Narrow. Keep bags private. Expose only reviewed typed roles or bindings as host properties. Schema publication alone cannot authorize another reader. | D15, D47 and persistence §10. The grant belongs to the invoking entry. | Yes | 11 |
| 13 | Narrow to glyph matching. Prefer a bounded host match over exporting a system font library. A private glyph canvas handles test typing. | Keep kinds §7 activation with the host. Session font parsing would need separate approval. | Yes | 12 |
| 14 | Reject an unmeasured list expansion. Start with one licensed model, legal shapes and a quality target. Put inference on a job and qualify FG. | No native shortcut. Cap or operator changes require separate approval. | Yes | 13 |
| 15 | Reject the missing-autosave premise. Keep reminders. Ask separately whether timed in-place saves or rotating user backups are wanted. | Host-only under kinds §7. D26 is about file publication. | Yes for new settings | — |
| 16 | Reject the two-plugin-systems claim. Keep manual automation separate. A new kit script interpreter cannot promise JSX compatibility. | O4 remains open. No change for a Wasm port. | Yes for a tier | — |
| 17 | Reject a second portable layout for now. Qualify FG's network projection and reject destructive contour round trips. | D22 and D31. Use app scope until a second host exists. | No | 10 |
| 18 | Correct the contradictions in §6. Add a distinct-key bag merge case and reject unresolved same-key writes. | D24, D25 and document-api §13. | No | 10 |
| 19 | Correct examples before extending any offers. Prefer a placement tool, whole-file checks, selected text and the layer's own surface. | D27, D31, D45 and D52. Adding first hosts needs qualification. | No for corrections | 10 |
| 20 | Narrow. Draw a static shaded projection in a panel using approved image input. Add a viewer texture only if interactive orbit and picking must stay native. | D6 requires a fallback for a canvas shader. | Yes for viewer change | 4 |
| 21 | Keep for large masks. First try a stroke log and final replacement. For larger cases stage changed tiles privately and publish one immutable asset reference. | D32 and D25. No concurrent byte merge. Charge the smaller invocation limit. | Yes | 9 |
| 22 | Reject the missing selection trigger. Use a mounted inspector and rich text. Syntax styling or specialized code copy would be an enhancement. | A clipboard write still needs its own grant. | No | — |
| 23 | Narrow. Test a VC ratio with unit, scope and precedence on paste. A common property across every app is premature. | D31. The host owns ruler behavior. | Yes | 14 |

### Missing cases and proposed checks

- **Binding and permissions.** Validate each row as a complete manifest against one host. Reject dock panels in
  workspace slots, a checker that returns fixes with read alone, and a panel that persists data using read alone.
  An edit-only action can accept a write-only target. Discovering selection or old values needs read access
  (permissions.md:104,136–140). Test T20, T21 and T32 across entries without borrowing a panel's grant.
- **Output failures.** Stage two files, revoke after the first publication and report each outcome. Contrast a
  group that really can be swapped atomically with unrelated destinations. Retry only unfinished work.
- **Model and mask accounting.** Test tool output at 2 MiB, draft size at 8 MiB and a stored 16 MiB asset
  (permissions.md:1040,1048, persistence.md:371). A legal stored blob can exceed the current write budget.
  A smaller logged stroke is a different representation from resending all pixels.
- **Editable children.** Try editing a table cell through the native text tool, inserting a column, then
  reordering a component instance. Reconcile keys after copy, peer edit, undo and reopen with the package off.
- **Catalog delivery.** Test one reviewed metadata request returning links, a stale selection before download,
  an expired review and a failed image response. Require an observable refusal before any unapproved follow-up.

### Ranked gaps retained

Rank reflects the number of affected workflows and whether their defining action fails. Sizes estimate changes
to the written contracts and their qualification cases. Each row names the blocked part of the listed products.

| Rank and ID | Missing capability | Affected products | Smallest proposed change | Owning chapter | Size | Owner |
|---|---|---|---|---|---|---|
| 1 · G-VEC-02 | Reviewed online asset delivery after core | T15, T19–21, T34 and online connectors | Qualify one explicit typed search with bounded results, then review each separate delivery. Keep offline packs. | permissions §9, kinds §2.6 | Large | Yes |
| 2 · G-VEC-03 | One undo for large independent edits | T08, T23, T25–26, T32 | Add bounded ordered multi-target writes with full validation and a single receipt. | document-api §§5, 7, 14 and permissions §13 | Medium | Yes |
| 3 · G-VEC-07/08 | Native drawing between clicks and durable part selection | T01, T05, T07, T10 | Add read-only hover, typed anchor parts and explicit remaps on topology change. | sdk §5.13, ui §5, document-api §§7.4, 9 | Medium | Yes |
| 4 · G-VEC-01/20 | Scoped frame evidence and delivery | T11, T16, T24, T28, T32, T34 | Define node, region, background policy, purpose and scale separately for evidence and export. Feed an approved texture to a preview. | document-api §10, kinds §2.6, ui §3.5 | Medium | Yes |
| 5 · G-VEC-06 | Pre-effect rendered source in vector work | T03, T04 | Offer a revision-bound sampled colour grid with no ambient reads. | kinds §§2.3, 3.2 and compute §8 | Medium | Yes |
| 6 · G-VEC-05 | Dense repeated paths and live symbol copies | T03, T04, T12 | Offer bounded repetitions, then typed symbol dependencies with expansion and fallback limits. | kinds §2.3 and persistence §4 | Large | Yes |
| 7 · G-VEC-04 | Public votes that survive concurrency | T33, FG093 | Bind choices to actors on the host, deduplicate intents, derive totals and guard inverses. Keep private reveal separate. | kinds §2.12, sdk §5.16, persistence §13 | Medium | Yes |
| 8 · G-VEC-11 | Print ink semantics | T04, T11, T15 | Resolve ink metadata, separate overprint proof from authorized paint edits. | kinds §2.1 and document-api §7.4 | Medium | Yes |
| 9 · G-VEC-21 | Large mask changes within a tool budget | T06 | Stage bounded tile changes and commit one versioned reference. | sdk §§5.13–14 and persistence §2 | Medium | Yes |
| 10 · G-VEC-24 | Build sheets diverge from host and SDK contracts | T01, T08, T11, T14, T16, T23–25, T28, T31 | Check slot, extensions, grants, signatures, fallback, merge and publication against fixtures. Includes 17–19. | kinds §§3–4, sdk, app offers | Medium | No |
| 11 · G-VEC-09/10/12 | Cross-entry paint, role and token data | T02, T11, T12, T23, T25 | Project selected typed properties, then promote demonstrated common operations. Keep bags isolated. | document-api §7 and persistence §10 | Medium | Yes |
| 12 · G-VEC-13 | Glyph matching outside selected layers | T08 | Offer host matching for an approved font set with bounded results. | compute §9 | Medium | Yes |
| 13 · G-VEC-14 | Qualified local inference in FG | T31, T35 alternatives | Test one model in a job before widening the offer or limits. | compute §9, kinds §3.2, FG §2 | Medium | Yes |
| 14 · G-VEC-23 | Shared scale and ruler behavior | T10 | Define document and layer ratio precedence and paste conversion in VC. | VC §3 | Small | Yes |
| 15 · G-VEC-25 | Native child edits in a generated grid | T30 | Specify frame and component ownership, stable cell keys and round trips through native edits. | FG §§3–4 and kinds §2.12 | Medium | Yes |

## 6. Confirmed contradictions between chapters

### Twelve checks of the study's concerns

The checked revision has no numbered list of twelve at the end. It ends with §10, “Unverified”.
Line 983 labels four items as contradictions and line 984 groups six extension claims. I tested those ten
and the script and undo conflicts argued at 505 and 1003–1004. The coordinate row checks both cited chapters.
Three concerns conflict directly with other text. Two examples lack evidence of a binding in the proposed app.

| # | Concern | Finding from the chapters |
|---|---|---|
| 1 | G18a Local and affine transforms versus document space | Refuted. document-api.md §7.4:737–739 lets a path own a local transform. compute.md §8:956 preserves it through edits, but 974 explicitly fixes document space for the buffer. D22, kinds.md §2.1:321 and VC §4:183–185 agree. Test conversion exactly once. |
| 2 | G18b Pure event replay without the plugin | Confirmed as written. kinds.md §2.12:1735–1736 attributes replay of accepted events to a pure guest update. FG §4:210 excludes guest execution on receipt. persistence.md §13:990–996 and 1137–1138 replicate accepted results with zero guest calls. document-api.md §13:1281–1282 agrees. Say the host applies the resulting edit. Purity cannot supply absent code. |
| 3 | G18c DataBag conflict policy | Refuted as a contradiction. persistence.md §13:990–994 includes bags but only specifies parameter and animation keys in detail. document-api.md §13:1283 rejects unsafe same-field races. Define the field as owner, namespace, digest and logical key. This is missing precision. |
| 4 | G18d Everyone can interact | Confirmed. kinds.md §2.12:1731 says “everyone who opens the document can use” the widget. Lines 1740,1745, persistence.md §4:551 and FG §4:200 limit absent users to inert content. D24 and spine §9:327–329 forbid document activation. Require editor rights and an enabled package. |
| 5 | G19 VC command points | Refuted. D45 and D52 supersede D18. kinds.md §3.2:1872 names CC, SO, ST. VC §2:54–55 offers tools and commands without geometric prompts. Use the tool. The question list itself is stale below. |
| 6 | G19 VC live checks | Conditional mismatch. kinds.md §4:1925 includes `live@1`. §3.2:1869 gives DC, FG, WC, GC. VC §2:60 and §7:286 support preflight without offering incremental checks. The generic composition names no app. Use whole or moment checks in VC. |
| 7 | G19 Vector nesting | Confirmed. kinds.md §2.3:562,580 includes `nest@1` for both vector kinds. §3.2:1855 applies it to raster, colour, material and audio only. Remove those two mentions pending a registry change. |
| 8 | G19 FG workspace | Conditional mismatch. kinds.md §4:1926 uses `workspace@1`. §3.2:1870 lists WC, CA, DC, GC. FG §2:64 offers findings. The composition can apply in another app. A single-file alias check needs no workspace. |
| 9 | G19 FG inline | Refuted. FG §2:63 offers selected text suggestions. kinds.md §3.2:1868 reserves first inline offers for WC, MA, CA. Selection and typing are separate triggers. |
| 10 | G19 FG layers | Refuted. FG §2:53 offers a layer effect. kinds.md §3.2:1844 adds other-layer inputs in EC, FC, AC, PC. FG §8:394 does not promise a second live frame. The invalid requirement is in T34. |
| 11 | G16 Two script systems | Refuted. VC §7:293–298 retains manual user automation while removing installed script filters and moving observers. O4 and kinds.md §3.2:1874 leave kit scripting separate and later. |
| 12 | G03 One undo versus the draft ceiling | Refuted. FG §8:369 promises one undo for ordered names. sdk.md §5.10:1338 permits at most one transaction. document-api.md §§5,14:515–526,1336–1338 allow rejection. Nothing promises unbounded acceptance or automatic splitting. |

Rows 2, 4 and 7 are the three direct conflicts, including the
within-chapter nesting conflict. Rows 6 and 8 are conditional. Seven others do not establish contradictions.

### Additional conflicts found while following the build sheets

| ID | Where the statements differ | Resolution |
|---|---|---|
| X1 | VC §10:384–385 schedules a snap provider on every move. kinds.md §2.6:1091–1103 forbids calls per sample in a cached region. | Measure host hit tests per move and provider rebuilds per revision or region. Keep dynamic contact in the tool. |
| X2 | kinds.md §2.9:1502–1505 and ui.md §5.4:698–710 give tools `options`, `End` and a different gesture signature. sdk.md §5.13:1545–1558 uses parameters, `ToolCx` and `Commit`. | D51 gives the SDK precedence. Keep coalescing and one undo. |
| X3 | kinds.md §2.3:559–561 gives vector authors a plan and associated inputs. sdk.md §5.4:915–920 fixes the plan and asks for `run`. | D51 controls the public trait. Define how a vector author gets any promised path kernels. |
| X4 | kinds.md §2.12:1643–1650 uses `Data`, explicit resolved references and mutable `event`. sdk.md §5.16:1664–1673,1703 uses `Params`, context resolution and `edit`. | Align with D51 and specify the host ballot operation separately. |
| X5 | kinds.md §2.12:1652–1655,1676–1678 separates screen and plot lists and allows plot-specific styles. sdk.md §5.16:1677 says the same list serves both. | State whether an optional plot override exists. D20 requires printable output. |
| X6 | kinds.md §§2.7,3.2:1320–1323,1872 and sdk.md §5.10:1351–1356 show four questions. D45 and D52 require four core plus three geometric questions. | Add text, number and angle. Gate point, distance and angle consistently. |
| X7 | kinds.md §1.6:196–199 and document-api.md §5:544 write via a placement method. sdk.md §5.14:1590 writes via the transaction. | D51 selects `tx.set_placement_data`. Preserve the distinct node bag operation. |
| X8 | kinds.md §2.6:1210 promises atomic group publication. permissions.md §6:651–656 publishes one file at a time. document-api.md §5:532–534 and D26 require individual outcomes. | Require a backend guarantee for one group swap or use per-file receipts. Distinguish a pure grouped export from a command with side effects. |
| X9 | kinds.md §2.12:1758 refreshes a chart over a transfer link. document-api.md §11:1239–1242,1252 and permissions.md §2:204–211 allow one reviewed immutable handoff. | A fresh transfer can replace a snapshot. Do not promise unattended cross-app refresh. |
| X10 | kinds.md §2.1:400–402 puts interaction in a separate session entry and denies processor session code. Spine Appendix A:441–442, D42 and kinds.md §3.2:1851 allow the processor's own interaction extension. | Keep the session-side exception. Compute remains pure. |
| X11 | kinds.md §5:1990 pairs a command with `geometry@1`. §3.2:1845 limits it to raster, vector and motion modifier processors. | Correct K39. An ordinary glyph command cannot acquire processor inputs that way. |

I did not count an unresolved API shape as another conflict. FG's actor-aware host can own keyed edits without
the guest seeing stable user IDs. D25 does not require widget choices to live in opaque state. Likewise,
the 16 MiB placement ceiling and smaller draft ceiling coexist explicitly in persistence.md:371.

## 7. Sources

All links used in §2 were read on 12 December 2026. I checked public manuals, help pages and vendor
descriptions. No product binaries or source were needed. Documentation of a use case does not establish
a proprietary implementation. Counts and plans here carry no benchmark or cross-host qualification claim.

The local review covers [the study](../vector-fig.md) at `70586c9` and the design through `5a8b6d1`.
The scope includes [decisions](../../decisions.md), [spine](../../00-spine.md), [kinds](../../kinds.md),
[SDK](../../sdk.md), [document API](../../document-api.md), [UI](../../ui.md), [compute](../../compute.md),
[permissions](../../permissions.md), [persistence](../../persistence.md), [engine](../../engine.md),
[VectorCraft](../../apps/vectorcraft.md), [FigCraft](../../apps/figcraft.md) and
[requirements](../../research/requirements.md). The tables above identify individual lines and sections.

[path]: https://docs.astutegraphics.com/vectorscribe/pathscribe-overview
[corner]: https://docs.astutegraphics.com/vectorscribe/dynamic-corners
[sketch]: https://docs.astutegraphics.com/dynamicsketch/dynamic-sketch-overview/dynamic-sketch-panel
[symbol]: https://docs.astutegraphics.com/stipplism/symbol-stipple-live-effect
[stips]: https://docs.astutegraphics.com/stipplism/stipplism-plugin-overview
[stip]: https://docs.astutegraphics.com/stipplism/stipple-live-effect
[half]: https://docs.astutegraphics.com/phantasm/halftone
[snap]: https://docs.astutegraphics.com/colliderscribe/snap-to-collisions-tool
[brush]: https://docs.astutegraphics.com/texturino/texture-brush-overview
[ink]: https://docs.astutegraphics.com/inkscribe/inkscribe-overview
[first]: https://docs.astutegraphics.com/vectorfirstaid/vectorfirstaid-panel
[autos]: https://docs.astutegraphics.com/autosaviour/autosaviour-overview
[cad]: https://www.hotdoor.com/cadtools
[esko]: https://www.esko.com/en/products/deskpack/dynamic-barcodes
[sym]: https://artlandia.com/products/SymmetryWorks/
[axo]: https://rj-graffix.com/documentation/axotools-docs/getting-started-with-axotools/
[font]: https://www.fontself.com/make-fonts-on-desktop
[adobe]: https://helpx.adobe.com/illustrator/kb/pantone-color-books-illustrator.html
[datylon]: https://www.datylon.com/blog/datylon-product-release-53
[fetch]: https://developers.figma.com/docs/plugins/making-network-requests/
[manifest]: https://developers.figma.com/docs/plugins/manifest/
[review]: https://developers.figma.com/docs/plugins/textreview-plugins/
[codegen]: https://developers.figma.com/docs/plugins/api/figma-codegen/
[multi]: https://developers.figma.com/docs/widgets/widget-state-and-multiplayer/
[map]: https://developers.figma.com/docs/widgets/api/properties/widget-usesyncedmap/
[undo]: https://developers.figma.com/docs/widgets/undo-redo/
[use]: https://help.figma.com/hc/en-us/articles/4410047809431-Use-widgets-in-files
[widget]: https://developers.figma.com/docs/widgets/
[icon]: https://iconify.design/docs/design/figma/
[photo]: https://unsplash.com/blog/unsplash-figma/
[terms]: https://help.unsplash.com/en/articles/2511245-unsplash-api-guidelines
[random]: https://unsplash.com/documentation#get-a-random-photo
[data]: https://docs.tokens.studio/open-source/shared-data
[remap]: https://docs.tokens.studio/debug/remap-tokens
[scope]: https://docs.tokens.studio/manage-tokens/token-names/edit
[stark]: https://www.getstark.co/figma/
[builder]: https://www.builder.io/blog/figma-to-code-visual-copilot
[chart]: https://www.chartplugin.com/
[chartdoc]: https://pavel-kuligin.gitbook.io/chart
[canva]: https://www.canva.com/help/removebg-migrated-to-canva/
[lok]: https://docs.lokalise.com/en/articles/3732824-figma
[voting]: https://help.figma.com/hc/en-us/articles/9359912208663-Run-voting-sessions-in-FigJam
[art]: https://artboard.studio/figma-mockup
[magic]: https://www.figma.com/blog/how-magician-uses-figmas-text-review-api/
