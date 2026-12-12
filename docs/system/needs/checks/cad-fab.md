# Independent check of the CAD and fabrication needs research

12 December 2026 · Review of the design as written, not a plan of record · [Research under review](../cad-fab.md)

Nothing in the design is built. This check reads text against text and vendor pages. No app or product was run.
"L" numbers are line numbers in the research file. Other `file:line` references are in `docs/system/`.

## 1 Verdict on the research file

1. The product research is sound. Of 36 product claims checked, 29 hold, and no error changes a verdict.
2. The design citations are weaker. Of 39 checked, 11 are weak and 4 are wrong. Most lean on app-plan wish lists.
3. The file reads the app chapters' proposed bindings as contracts. Each app chapter says they are "not verified".
4. It is too harsh on four teardowns. A07, A09, S01 and S02 have a coherent shorter workflow under the design.
5. It is too kind to the native helper. No helper runs a vendor solver: one CPU, 512 MiB, no licence server.
6. It misses the job total budget (10 minutes, 256 MiB, 4,096 host calls). That limits every solver more than G-CAD-05.
7. Two of its ten gaps (G-CAD-03, G-CAD-04) restate decided deferrals. They are boundaries, not gaps to close now.
8. G-CAD-01 is half answered by D21. What is missing is small and named in §5. G-CAD-09 misses `workspace@1`.
9. All five chapter conflicts I could check are real. I found twelve more in the cited scope. One I did not check.
10. Trust the teardown anatomy and the test fixtures. Recheck every "Native", "files" and "CAD family" claim.

## 2 Product facts checked

Each row is one claim checked against a vendor page, manual or project manual. All pages were read on
12 December 2026. Source ids resolve in [§7](#7-sources). No query or URL carried a project name.

| ID | Claim and location | Verdict and finding | Source |
|---|---|---|---|
| F01 | A01, L112. The numbering suite is at v4.2. | Confirmed. | [W01](#w01) |
| F02 | A01, L110. Content Builder has separate increment and reset frequencies. | Confirmed. The page names an "increment frequency" and a "reset frequency". | [W01](#w01) |
| F03 | A01, L112. Dynamic and standard modes differ in snap behaviour. | Confirmed. Dynamic Mode "restricts the use of standard AutoCAD functionality such as Object Snap, Orthomode, Tracking". | [W01](#w01) |
| F04 | A01, L110–112. During placement the user can change offset or rotation, pause increments, pick a curve or enter replacement mode. | Confirmed. The key table lists rotate, object offset, toggle increment, align to curve and replace. A click places and a key acts at the same step. Enter exits. | [W01](#w01) |
| F05 | A01, L136 and G-CAD-06. The workflow needs "undo-last during repeat". | Unsupported. The page has no undo-last key. The need may be real for other tools. This product does not show it. | [W01](#w01) |
| F06 | A02, L143–146. Define new registers a symbol from picked elements or imported DWG files, with "per-user-data folders". | Confirmed, with one wrong detail. The guide names one machine-wide folder under `C:\ProgramData`, not a per-user folder. | [W02](#w02) |
| F07 | A03, L176–178. Publishes sheet sets to PDF, DWF and raster, on AutoCAD verticals. | Confirmed. The page also lists DSD files, folders, a naming formula, printers and BricsCAD. | [W03](#w03) |
| F08 | A03, L184. Vendor entitlement is unverified. | Outdated. The page states it: perpetual licence, activation key, free network licence manager, 30-day trial. | [W03](#w03) |
| F09 | A04, L207–209. Quick mode, a docked Advanced palette, layer filters, counts, lengths and areas. | Confirmed. The listing names Quick Mode, a dockable palette, layer filters, annotation scaling and a results grid. | [W04](#w04) |
| F10 | A05, L238–239. Autodesk documents standards for layers, text styles, linetypes, dimension styles and multileader styles. | Wrong. The cited pages name four plug-ins: layers, dimension styles, linetypes and text styles. Multileader styles are not there. | [W05](#w05), [W06](#w06) |
| F11 | A05, L237 and §9 source A05. The "defining standards" link. | Outdated. The cited `/ENG/` address returns 404. The `/ENU/` address works. | [W07](#w07) |
| F12 | A05, L237–239. Several DWS files, review, fix or ignore, a batch variant. | Confirmed. The first associated file wins a conflict. The batch tool writes an XML report and can override the standards. | [W06](#w06), [W07](#w07) |
| F13 | A06, L270–272. A raw-data editor with traverse adjustment and field-to-finish. | Confirmed. The product also runs on IntelliCAD and an embedded AutoCAD engine, which the row title hides. | [W08](#w08) |
| F14 | A07, L303. Wall-specific grips change location, shape or dimensions. | Confirmed. Grips cover length, base height, width, curve radius, end angle and direction. The proxy page was not read. | [W09](#w09) |
| F15 | A08, L339–340. QuickSlice and automated 2D linework; Leica point-cloud sources. | Confirmed on the product page. Sources are LGS, Cyclone and ReCap. The data sheet was not read. | [W10](#w10) |
| F16 | S01, L440–442. Integrated in SOLIDWORKS; a CAD change marks operations out of date. | Confirmed. "SolidCAM identifies the affected operations and flags only those toolpaths for regeneration." | [W11](#w11) |
| F17 | S02, L475–477. Draft and high quality elements can mix in linear static, frequency and buckling studies. Multicore meshing depends on tier. | Confirmed. Multicore meshing is for the Professional and Premium licences. Buckling offers FFEPlus and Intel Direct Sparse. | [W12](#w12), [W13](#w13) |
| F18 | S03, L509–512. Toolbar command, assembly structure, part colours, update, BIP export, LiveLinking. | Confirmed. The plug-in needs the renderer installed. | [W14](#w14) |
| F19 | S03, L512 and L57. The SOLIDWORKS plug-in is discontinued. | Confirmed. The notice gives the partner programme as the reason and prescribes direct import. | [W15](#w15) |
| F20 | S04, L544–546. Fasteners follow a hole or pattern, as configurations or copied parts. | Confirmed. "Hole, hole series, or pattern of holes"; "a configuration of an existing part or as a copy". | [W16](#w16) |
| F21 | S05, L577–579. Capture, rules, forms, generated parts, assemblies, drawings and BOMs, with an audit trail. | Confirmed except the audit trail, which the cited page does not mention. | [W17](#w17) |
| F22 | S06, L611–613. The tree refreshes when other users change vault files. | Confirmed. The claim about caching latest files at checkout was not found on the two pages read. | [W18](#w18) |
| F23 | S07, L644–647. Job quantities, automatic nest management, DXF or a manufacturing model. | Confirmed. The page also settles L654: the feature is part of the Manufacturing Extension. | [W19](#w19) |
| F24 | S09, L712–715. Standard, advanced or licensed feature import, filters, sewing tolerance, report, B-rep fallback. | Confirmed. | [W20](#w20) |
| F25 | S10, L746–747. Spur, internal and rack gears. | Confirmed. The file omits that the add-in is Windows-only and needs a .NET 6 runtime. | [W21](#w21) |
| F26 | S11, L781–784. Setup automation, templates, Windows-only Netfabb link. | Confirmed. One automation needs the Manufacturing Extension. The "extra setups" claim was not checked. | [W22](#w22) |
| F27 | T01, L816–819. Container rectangle, padding, edge clearance, rotations, inner objects; Pro edition; local. | Confirmed. The file omits "Stop Nesting at any time to stop and accept the current layout", which bears on G-CAD-05. | [W23](#w23) |
| F28 | T02, L849–851. Burn correction, a burn test and several output formats. | Confirmed. A larger burn value gives a tighter fit, which matters for the "kerf sign" fixture. | [W24](#w24) |
| F29 | T03, L881–883. Brightness range, Optimize, vector overlay. | Confirmed. | [W25](#w25) |
| F30 | T05, L944–946. Kerf changes the output path, needs a closed contour, shows in Preview. | Confirmed. "Only applied to the code that gets sent to the machine and shown in the Preview window." | [W26](#w26) |
| F31 | T06, L978–979. Save GCode for GRBL, Smoothieware or Marlin; other file forms for other controllers. | Confirmed. The menu also saves RD, OUT and UD5 files. | [W27](#w27) |
| F32 | T07, L1012. DSP and Galvo devices have separate licensing. | Confirmed. Both need the Pro edition. | [W28](#w28) |
| F33 | T07, L1011. Vendor bundles can include profiles, material libraries and macros. | Unsupported. The page lists devices, material libraries, a banner, an icon and a vendor header. It does not mention macros. | [W29](#w29) |
| F34 | T09, L1079–1080. Four-point registration on newer models needs export and Silhouette Studio. | Confirmed. The article names the Cameo 5α and Cameo Pro MK-II. | [W30](#w30) |
| F35 | §2, L47–48. The CAD plug-in is edition-dependent; the PDF printer works without it. | Confirmed. | [W31](#w31) |
| F36 | §2, L61–62. CircuitWorks and CircuitWorks Lite are documented separately. | Confirmed. | [W32](#w32) |

Result: 36 checked. 29 confirmed, 2 wrong (F10, and F06 in one detail), 3 unsupported (F05, F33, and F21 in
part) and 2 outdated (F08, F11). So 5 of 36 are wrong or unsupported. F23 also settles an open question at L654.

Not checked, and why:

- T08 Cricut Print Then Cut (L1044–1047). The help site refused the request with HTTP 403.
- S08 CETOL sensitivity and contribution claims (L680). The page text is loaded by script. Nothing was readable.
- T04 Silhouette rhinestone edition (L922). The sources are a PDF e-book and a tutorial. Neither was read.
  The tutorial's own address says "designer edition", so the edition question at L1360 has a likely answer.
- A07 proxy objects, A09 nXtRender, A10 Design Master, the data sheets and the two press sources (M4).

## 3 Design citations checked

"Confirmed" means the cited section says it. "Weak" means the section only gestures at it or another chapter
disagrees. "Wrong" means the section says something else. Every row quotes the line I relied on.

| ID | Claim in the research file | Verdict | Evidence |
|---|---|---|---|
| D01 | A01, L124. CADCraft hosts `command` with `prompts@1`. | Confirmed | kinds.md:1872 lists hosts "CC, SO, ST". The row still names only point and distance (see §6). |
| D02 | A01, L124. `preview@1` on `command`. | Confirmed | kinds.md:1871: "Staged live preview while its dialog is open; Cancel restores; OK commits once". |
| D03 | A01, L126. Replay gets typed answers through `asset.macro`. | Confirmed | decisions.md:26 (D18): "Answers are recorded for replay by macros and tests". cadcraft.md:47. |
| D04 | A02, L158. `io.preview` is for file thumbnails only. | Confirmed | kinds.md §2.6 `io.preview`: a bounded thumbnail. CADCraft slot: "Block or sheet thumbnail". |
| D05 | A02, L157. `asset.source` holds the block library. | Confirmed | cadcraft.md §2: "`asset.source` · Block and detail library · L2". |
| D06 | A03, L189. `job` and `io.exporter` take `batch@1`. | Confirmed | kinds.md:1873: `batch@1` applies to "`job`, `command`, `io.*`, `doc.checker`, `data.connector`, `hook.*`". |
| D07 | A03, L192. "Give the writer resolved sheet lists." | Weak | D21 allows it. cadcraft.md:265 still says "`io.exporter` returns staged bytes and page metadata". |
| D08 | A04, L222. "Query CAD measurements." | Weak | document-api.md §7.11 has three reads and none measures. cadcraft.md:144 lists `curves.measure` under "from study, not verified" (cadcraft.md:130). |
| D09 | A04, L222. Typed rows go through the table family. | Confirmed | cadcraft.md §3: "`table` exposes schedules and typed cells". |
| D10 | A05, L250. `doc.checker` with `batch@1`, `ui.decorations` for layer badges. | Confirmed | kinds.md:1873. cadcraft.md §2: "`ui.decorations` · Layer standards badges". |
| D11 | A05, L252–253. Read named CAD tables and edit styles through the CAD family. | Weak | §7.11 has no table or style read. CADCraft's first 20 bindings have `layers.list` and `layers.apply` and no style binding. |
| D12 | A06, L288. "App geodata services." | Weak | cadcraft.md:95 lists "geodata" as one property of the Drawing node. No transform or service is defined. |
| D13 | A07, L318. `element.object` uses `entity@1`. | Weak | kinds.md:1878 is one registry row. No chapter gives `entity@1` a trait, a type or a conformance case. |
| D14 | A07, L323. "Save both plot and view forms." | Weak | kinds.md §2.12 `Rendition` has `screen` and `plot`. sdk.md:1677: "a display list, the same on screen, in print and in a plot". |
| D15 | A07, L324. Without the package the host allows move, copy or delete. | Confirmed | persistence.md:612: "select, move, delete and copy through host-owned bounds. Guest interactions, … require the entry." |
| D16 | A08, L355. "`files` for picked scan or folder." | Wrong | permissions.md:625: "Copy into a bounded private snapshot". permissions.md:632: "512 MiB cap per file and 1 GiB per action". A real scan does not fit. |
| D17 | A09, L385–389. D21 scene input exists; CADCraft closes the raster generator. | Confirmed | decisions.md:29. cadcraft.md:83 lists `raster.generator` as closed. cadcraft.md:63: the exporter slot is "Plot writer and quantity file". |
| D18 | A10, L419–423. `element.field` and the graph family. | Confirmed | cadcraft.md:125: "`graph` exposes declared connectivity, terminals and flow direction for discipline objects". |
| D19 | S01, L457. "D21 `io.exporter` receives the reviewed operations." | Weak | The input exists (kinds.md:1193). The two chapters disagree on who is the post (see §6, X05). |
| D20 | S01 L458, S02 L493, S08 L696, S09 L729. Native is the route for a vendor engine or multicore compute. | Wrong | native.md:33: a dependency that "calls a licence server … creates a thread pool" fails. native.md:892, 895: "512 MiB", "One logical CPU equivalent". |
| D21 | S02, L490. Host `Viewer3d` or an overlay shows the field. | Confirmed | ui.md:475 defines `Viewer3d`. SolidCraft's `ui.overlay` slot is "Pitch and stress overlays". |
| D22 | S03, L530. `transfer` has a fixed payload and no external peer. | Confirmed | permissions.md:83: "exact source and recipient apps". permissions.md:209: "Cap each transfer at 64 MiB". |
| D23 | S04, L558 and L571. `cad.feature` at L1; a split name is refused. | Confirmed | kinds.md:629: "never picks the closest face". solidcraft.md:185 says the same. |
| D24 | S05, L591. "`ui.page` in `workspace`." | Wrong | solidcraft.md:67 offers `ui.page` only as "Exchange options". solidcraft.md:80 keeps "arbitrary screens outside the offer". |
| D25 | S07, L659–662. A nesting `job` in SolidCraft. | Confirmed | solidcraft.md:195: "Report yield, reusable offcuts and explicitly unplaced parts". |
| D26 | S10, L763–765. Kernel computes a curve profile, then native sketch, extrude, pattern and boolean. | Weak | kinds.md §2.3 has the curve step. sdk.md:927 and :969 have `plan(cx, picks, model)` with extrude, fillet and boolean only. D51 makes sdk.md win. |
| D27 | S11, L796. `mesh.effect` at L1 in SolidCraft. | Confirmed | solidcraft.md §2: "`mesh.effect` · Feature tree mesh modifier · L1". |
| D28 | T01, L830–835. A nest `job` with explicit leftovers. | Confirmed | stencilcraft.md:111: "Return transforms plus explicit unplaced counts". |
| D29 | T03, L896. `media.read` for the bounded crop. | Confirmed | permissions.md:77: "Selected or explicitly bound media, channels and range". |
| D30 | T04, L926–928. `vector.generator` fed with the selected shape. | Wrong | sdk.md:932: "A generator receives an empty input." The kind for a shape in and dots out is `vector.effect`, or the command. |
| D31 | T06, L991. "D21 typed plan travels to an approved host writer." | Weak | No toolpath plan type exists (kinds.md:1201 names only `page::Imposition`). stencilcraft.md:99 keeps "device-specific generation closed". |
| D32 | T07, L1028 and L1234–1238. `devices` is unavailable; the first offer is MIDI. | Confirmed | permissions.md:833: "exclude `network`, `local-service` and `devices`". permissions.md:923. |
| D33 | T08, L1062. "D21 host writer owns the atomic paired file group." | Weak | stencilcraft.md:132: "Withhold paired success if either fails". decisions.md:34 (D26): "No atomic claim across both". The word atomic is not in the contract. |
| D34 | §6, L1227–1228. Job limits are 256 MiB, 30 s and 60 s per unit. | Weak | True per unit. permissions.md:1049 adds the totals: "10 minutes elapsed, 10 GiB cumulative output and 4,096 total host calls". |
| D35 | §3, L98. D45 adds text, number and angle. | Confirmed | decisions.md:53. The file misses D52 (decisions.md:60), which already orders sdk.md to follow. |
| D36 | §5, L1197. Jobs cancel and report progress. | Confirmed | kinds.md:1553: "Cancel within 100 ms". |
| D37 | §1, L13 and §4. 300 rows, 17 in teardowns, 283 classified. | Confirmed | I counted the row ids in the three §4 tables: 93, 94 and 96, with no duplicate and no missing id. |
| D38 | §6, L1261. kinds §3.2 lists StencilCraft under `entity@1`. | Confirmed | kinds.md:1878 and kinds.md:1692. stencilcraft.md:119: "There is no Element evaluation lane in this offer." |
| D39 | §6, L1259–1260. Persistence §4 has both fallback rows. | Confirmed | persistence.md:515 (`cad.feature`) and persistence.md:535 (`ui.decorations`). |

Result: 24 confirmed, 11 weak, 4 wrong.

### What the file missed

| ID | Need the file marks as a gap | Section that already provides it |
|---|---|---|
| M01 | G-CAD-09: several linked drawings as one scope. | kinds.md:1870 `workspace@1`: "Several documents or a folder as one scope, with multi-document edits". It is not offered in CADCraft or SolidCraft. |
| M02 | G-CAD-09: missing and stale linked files. | cadcraft.md §3 node "Reference": "External resource digest, transform, stale status and replacement policy". |
| M03 | S01, S02: setup and study records. | solidcraft.md:99 node "Setup or study" and solidcraft.md:136 `setup.snapshot`. |
| M04 | G-CAD-10: a render scene handoff in SolidCraft. | solidcraft.md:204 "Rendering bridge": "Hand off a file group. No foreign application launch, live socket". |
| M05 | G-CAD-01: one sheet result behind print and cut. | stencilcraft.md §4 item 4: the host "feeds the same transforms into the digital contour projection, preview and printing". |

### The three questions the lead asked

**Does D21 already answer G-CAD-01?** Half. D21 (decisions.md:29) gives the route: an exporter "returns a typed
family plan the host's own writer executes (imposition, CAM post, planar placement)". kinds.md §2.6 adds that
"The host validates a plan before its writer runs; the entry never holds the destination", and conformance
that "an invalid family plan is refused before the writer runs" (kinds.md:1212–1213). adapter.md:421 gives the host
trait. Four things are still missing:

1. Plan types. Only `page::Imposition` is named (kinds.md:1201). No toolpath or planar-placement type exists.
2. The author surface. sdk.md has `Staged` only (sdk.md:1409). Under D51 an author cannot write a plan today.
3. The slot binding. CADCraft says staged bytes (cadcraft.md:265). SolidCraft says the plugin is the post
   (solidcraft.md:202). StencilCraft says a neutral plan and no device text (stencilcraft.md:99, 116).
4. The reviewed-operation list. Nothing says where operations live, who marks them reviewed or when the mark
   goes stale. kinds.md:2041 says they are `element.object` records. No chapter says more.

Nest results do not need a plan. A job commits placements to the document. So T01 and S07 are outside this gap.

**Do `cad.feature`, the `cad` family and `entity@1` answer G-CAD-02?** One of three does. `cad.feature` is a
real contract for generation: named topology in, exact host operations out, split and lost names refused
(kinds.md §2.3). The `cad` family is six methods (document-api.md §7.11): `entities`, `geometry`,
`constraints`, `insert`, `transform`, `constrain`. It has no occurrence, PMI, tolerance, tool, setup or study
read, and `Buffer<Geometry>` has no layout. Both app chapters describe far more under the same family name
(cadcraft.md:118, solidcraft.md:101) and mark it unverified. `entity@1` is one table row. So G-CAD-02 is real.
It is also four different gaps in one row. §5 splits it.

**Does `job` give durable, cancellable results?** Cancellable, yes: kinds.md:1553. Durable in three small
ways: one final transaction, staged files published after it, and per-item receipts under `batch@1`. Placement
data holds 16 MiB (D32). A plugin's data bag holds 8 MiB per document (persistence.md:896). Nothing holds a
large result such as a stress field. Nothing defines a best-so-far result: kinds.md:2040 claims "`job`
returning best-so-far on cancel" and §2.10 does not say it. `JobOutcome::Partial(Text)` exists (sdk.md:1574)
with no stated meaning. After recovery "Pending Jobs are cancelled" (persistence.md:988). The bigger limit is
the budget in D34 above, which the file does not name.

## 4 Verdicts retested

I tried to break every Buildable and Buildable-with-loss verdict and to rescue every Blocked one. The test is
the file's own (L87–89): Blocked means "a defining result cannot be delivered under the design".

| ID | Research | After retest | Reason |
|---|---|---|---|
| A01 | With loss | With loss | Holds. The loss is real: `Answer` is `Given` or `Cancelled`, with no key-or-pick at one step. |
| A02 | With loss | With loss | Holds. |
| A03 | With loss | With loss | Holds. `sheets.publish` is a proposed app command. `workspace@1` is not offered in CADCraft. |
| A04 | Buildable | Buildable | Holds. It rests on the unverified `curves.measure`. Arc areas are approximate until G-CAD-11 is fixed. |
| A05 | With loss | With loss | Holds. Style reads are app commands not yet listed (D11). |
| A06 | With loss | With loss | Holds. |
| A07 | Blocked | **With loss** | The file says "A standalone wall-shaped object works" (L330). A10 has the same two gaps and is rated with loss. cadcraft.md:399 rates CC001 at L3. The loss is mutual joins and snaps on a stale proxy. |
| A08 | Blocked | Blocked | Holds for a different reason: the 512 MiB snapshot cap (D16), not the missing host reader. |
| A09 | Blocked | **With loss** | A `job` can read the `scene` family CADCraft offers, render within budget and stage an image. Lost: host materials, lights, camera and viewport preview. Conditional on CADCraft's `scene` read carrying meshes. |
| A10 | With loss | With loss | Holds. |
| S01 | Blocked | **With loss** | solidcraft.md:99, 136 and 202 give setup, stock and a post exporter. kinds.md:2041 rates CAM "Loss". solidcraft.md:334 rates SO038 at L3. Lost: scale beyond the job budget, vendor engine, seat licence. |
| S02 | Blocked | **With loss** | A small linear study fits a job. SolidCraft lists a Simulation job and a study node. Lost: scale, multicore, large result fields, floating seats. Seat parity is not a defining result. |
| S03 | With loss | With loss | Holds. solidcraft.md:204 already plans the file handoff. |
| S04 | With loss | With loss | Holds. |
| S05 | With loss | With loss | Holds, with the form in a `ui.panel`. The workspace page is not offered (D24). |
| S06 | Blocked | Blocked | Holds. Check-out needs the network. That is a decided deferral. |
| S07 | With loss | With loss | Holds. |
| S08 | Blocked | Blocked | Holds. SolidCraft §3 has no tolerance, datum or PMI node. solidcraft.md:351 rates SO077 at L2 and is the weaker claim. |
| S09 | Blocked | Blocked | Holds. solidcraft.md:339 agrees: "B qualified translator". |
| S10 | Buildable | Buildable | Holds on kinds.md. It is the weakest Buildable: sdk.md has no curve or sketch step (D26). |
| S11 | With loss | With loss | Holds. |
| T01 | With loss | With loss | Holds. Stop-and-accept (F27) is the real missing piece. |
| T02 | Buildable | Buildable | Holds. Exact arcs wait on G-CAD-11. |
| T03 | Buildable | Buildable | Holds. stencilcraft.md §4 item 2 specifies the trace job. |
| T04 | Buildable | Buildable | Holds through the command or `vector.effect`. The cited kind is wrong (D30). |
| T05 | With loss | With loss | Holds. |
| T06 | Blocked | Blocked | Holds, but not for the stated reason. A bytes exporter can write G-code text today. StencilCraft policy closes it (stencilcraft.md:99). One owner call changes this verdict. |
| T07 | Blocked | Blocked | Holds by design. kinds.md:2175: device output is "platform code", never a kind. |
| T08 | Blocked | Blocked | Holds. The registered cut is the defining result. stencilcraft.md:236 rates the virtual half at L2. |
| T09 | Blocked | Blocked | Holds. The product exists to send to the cutter. |

| | Buildable | With loss | Blocked |
|---|---|---|---|
| Research file | 5 | 13 | 12 |
| After retest | 5 | 17 | 8 |

Verdicts changed: 4, all from Blocked to Buildable with a named loss (A07, A09, S01, S02). None was
downgraded. Two Blocked verdicts keep their rating with a corrected reason (A08 and T06).

Of the 8 that stay Blocked, 5 rest on a decision, not a gap: S06 (network), T07, T08 and T09 (devices) and T06
(app policy). Three rest on a real gap: A08, S08 and S09.

I did not retest the 283 grouped rows in §4 one by one. Two class verdicts look too harsh by the same test as
S01: "CAM engines, posts" (L1151) and "Optical rendering" (L1156, which solidcraft.md:345 rates L2).

## 5 Gaps: confirmed, corrected, rejected, added

### The ten proposed gaps

**G-CAD-01, typed plans. Corrected: real, but half answered and Medium, not Large.** See §3 for what D21 gives
and the four missing pieces. The file's product list is too long: True Nest, Fusion Nest and Kerf Offset
commit to the document and need no plan. Smallest change: add `FamilyPlan` to sdk.md, register two plan types
(planar placement, toolpath), and have each app chapter state per slot whether it takes bytes or a plan. No
conflict with the spine. Owner decision: yes, on who is the post and whether a plugin may write device-dialect
text to a file.

**G-CAD-02, typed CAD data. Confirmed, too broad.** It names eleven products and five kinds of data. Split it:
the family operation list (stays G-CAD-02), the exact geometry buffer (new G-CAD-11) and the `entity@1`
contract (folded into G-CAD-07). Smallest change for the remainder: write §7.11 to cover what both app chapters
already name (measure, section, resolve a name, flat pattern, occurrence) and add tolerance and datum nodes to
SolidCraft §3. No conflict. Owner decision: yes, on how much of the kernel a plugin may read.

**G-CAD-03, devices. Rejected as a gap.** It restates three decisions: permissions.md:833, kinds.md:2175 and
stencilcraft.md:99. Its "smallest change" is to keep things as they are. Acting on it now would break the
spine rule that devices wait for a later phase. Keep the file's correctness findings (L1232–1242) as a test
list. The one live question, whether a G-code file counts as device output, moves to G-CAD-01.

**G-CAD-04, network, accounts and licences. Rejected as a gap.** Same reason. The proposed host-owned
entitlement check is new scope and collides with the standing non-goal "Plugin network access". native.md:33
already refuses a licence server. Record it as a boundary: nine teardowns lose their connected half by decision.

**G-CAD-05, job results. Confirmed, narrowed.** Real parts: no home for a large result, and no defined
best-so-far outcome (F27 shows a product that needs it). Smallest change: define `Partial` as "commit the best
result so far when the entry opted in", which makes kinds.md:2040 true, and let a job write one host-held
result blob with a digest, source pins and a slot cap. Solver checkpoints are not needed for that. No
conflict. Owner decision: yes, data caps are owner calls.

**G-CAD-06, mixed prompts. Confirmed, smaller than proposed.** F04 proves the need: a click or a key at one
step, Enter to finish. D45 makes keywords a separate choice question. Smallest change: a geometric question
may carry a keyword list, and the answer is `Given`, `Keyword`, `Finished` or `Cancelled`. Undo-last can stay
in the plugin as a keyword (and F05 shows no product evidence for more). Replay is already in D18. Size Small.
No conflict. Owner decision: yes, it amends D45.

**G-CAD-07, stale proxies. Confirmed, overstated.** The fallback already limits a missing entry to bounds
operations (D15), and "A stale representation cannot authorize final plots" (cadcraft.md:319). What is missing
is one rule: may a saved snap point be used when the rendition is stale or the code is absent? Add that
sentence to persistence §4, write the `entity@1` contract, and settle joins: cadcraft.md:250 rejects cycles,
so two walls that trim each other need a named host solve. The CloudWorx anchors do not belong here. Size
Medium. Owner decision: yes, for joins only.

**G-CAD-08, point clouds. Confirmed, wrong fix.** The proposed host point-cloud reader contradicts the design's
own answer: kinds.md:2043 says "level-of-detail streaming runs in the plugin; no host point-cloud engine".
The real blocker is D16: a picked file is copied whole and capped at 512 MiB. Smallest change: a read-only
large-input grant with identity-pinned range reads and no copy, or an honest note in kinds.md that scans stay
bounded subsets (cadcraft.md:460 already says so). Size Medium. Owner decision: yes, a data cap.

**G-CAD-09, linked files. Corrected.** The file missed `workspace@1` and the Reference node (M01, M02). The
smallest change is to offer `workspace@1` read-only in CADCraft and SolidCraft, not a new manifest contract.
Vault locks are network work and stay deferred. Size Medium. Owner decision: no, it is an offer change.

**G-CAD-10, render scene. Confirmed, narrowed.** SolidCraft already plans the handoff (M04). Two things remain:
§7.9 names `light` and `material` nodes and gives no read for either (document-api.md §7.9), and CADCraft has
no render export slot. The revisioned delta in the proposal serves a live link, which is `local-service` and
deferred. Size Small. Owner decision: yes, for the CADCraft offer only.

### Gaps the file missed

**G-CAD-11, exact geometry buffer.** `geometry(entity, detail)` returns `Buffer<Geometry>` with no layout
(document-api.md §7.11). The one path layout is cubic anchors (D22, compute.md:974). A cubic cannot hold an
arc, a conic or a rational spline exactly, yet cadcraft.md §3 promises "Exact line, arc, bulge, spline or
polyline data". engine.md:922 still says `f32`. This sits under A04, T02, T05, S10 and every CAM or import
case. It was hidden inside G-CAD-02.

**G-CAD-12, solver budgets.** A job has 10 minutes, 256 MiB and 4,096 host calls in total (permissions.md:1049).
"Larger offline" doubles time, not memory. A native helper has one CPU and 512 MiB (native.md:892, 895). The
file cites only the per-unit numbers (L1227) and then proposes Native for vendor engines (D20). Until an owner
sets a long-job class, every CAM, FEA, nesting and render port is a small-model tool. This is the main reason
S01 and S02 are "with loss".

**G-CAD-14, `cad.feature` author surface.** kinds.md §2.3 and sdk.md §5.4 give two different traits (D26).
D51 makes sdk.md the author API, and its trait has no profile curve, sketch or pattern operation. A gear
needs all three. This is an alignment fix. It is Small and needs no owner decision.

No duplicates remain after the split. G-CAD-13 is unused: the file-size finding became the corrected G-CAD-08.

### The gap list I stand behind

| Rank | ID | Statement | Products blocked or limited | Proposed change | Owning chapter | Size | Owner decision |
|---|---|---|---|---|---|---|---|
| 1 | G-CAD-02 | The `cad` family is six methods; app chapters promise far more under the same name. No tolerance or PMI node. | A05, A10, S04, S08, S09, S11 | Write §7.11 to the operations both apps name; add tolerance and datum nodes. | document-api.md §7.11, solidcraft.md §3, cadcraft.md §3 | Large | Yes |
| 2 | G-CAD-11 | No buffer layout carries an exact arc, conic or spline. `Buffer<Geometry>` is undefined. | A04, S01, S09, S10, T02, T05 | Add an exact-curve layout (line, arc, conic, rational spline, f64) to the D22 registry. State that B-rep stays behind host operations. | compute.md §8, engine.md §8.1 | Medium | Yes |
| 3 | G-CAD-12 | Job and native budgets fit small models only: 10 minutes, 256 MiB, one CPU. | S01, S02, S07, S08, T01, A09 | Define a long-job class with its own consent and caps, or say plainly that solver ports are small-model tools. | engine.md §10, permissions.md §13, native.md §9 | Medium | Yes |
| 4 | G-CAD-05 | A job has no home for a large result and no defined best-so-far outcome. | S01, S02, S08, S11, T01 | Define `Partial`; add one host-held result blob with digest, source pins and a slot cap. | kinds.md §2.10, persistence.md §6 | Medium | Yes |
| 5 | G-CAD-01 | D21's plan route has one plan type, no SDK type and three different readings in the app chapters. | S01, T06, A03 | Add `FamilyPlan` to sdk.md; register placement and toolpath plans; each slot states bytes or plan; name the post. | kinds.md §2.6, sdk.md §5.11, three app chapters | Medium | Yes |
| 6 | G-CAD-06 | A geometric question cannot also accept a keyword or an explicit finish. | A01, A06, S04 | Keyword list on geometric questions; answer `Given`, `Keyword`, `Finished`, `Cancelled`. | kinds.md §2.7, sdk.md §5.10 | Small | Yes (amends D45) |
| 7 | G-CAD-08 | A picked scan is copied whole and capped at 512 MiB; no range-read handle. | A08, A06 | Read-only large-input grant with range reads, or state the bounded-subset limit in kinds.md. | permissions.md §6, kinds.md §2.13 | Medium | Yes |
| 8 | G-CAD-07 | `entity@1` has no contract; no rule for saved snaps on a stale rendition; mutual joins hit the cycle rule. | A07, A10 | Write the `entity@1` contract; one validity sentence in persistence §4; name the host join solve. | kinds.md §2.12 and §3.2, persistence.md §4, cadcraft.md §4 | Medium | Yes (joins) |
| 9 | G-CAD-09 | Linked drawings and parts cannot be read as one scope in the two CAD apps. | A03, A05, S05, S09 | Offer `workspace@1` read-only in CADCraft and SolidCraft; reuse the Reference node. | kinds.md §3.2, cadcraft.md §2, solidcraft.md §2 | Medium | No |
| 10 | G-CAD-14 | `cad.feature` has two author traits; the winning one has no curve, sketch or pattern step. | S10, S04 | Align sdk.md §5.4 with kinds.md §2.3 and list the operation vocabulary. | sdk.md §5.4, kinds.md §2.3 | Small | No |
| 11 | G-CAD-10 | The scene family has no light or material read; CADCraft has no render export slot. | A09, S03 | Add the two reads to §7.9; decide the CADCraft slot. | document-api.md §7.9, cadcraft.md §2 | Small | Yes (offer) |

Recorded as boundaries, not gaps: devices (was G-CAD-03) and network, accounts and licences (was G-CAD-04).

## 6 Confirmed contradictions between chapters

### Reported by the researcher

| ID | Files and sections | What each says | Status |
|---|---|---|---|
| R1 | kinds.md §2.7 and :1872; sdk.md:1345, 1355; permissions.md §4; decisions.md:53, 60 | kinds, sdk and permissions show four question types. D45 has seven and puts point, distance and angle under `prompts@1`. sdk's `ask<Q: Question>` has no extension bound. adapter.md §2.7 already follows D45. | Confirmed. Already decided by D45 and D52; listed as a pending fix (decisions.md:72). |
| R2 | cadcraft.md:265 and :487; kinds.md §2.6 | CADCraft says the exporter "returns staged bytes" and still requests "a resolved sheet display-list input". kinds.md already has both the input and the plan. | Confirmed. |
| R3 | kinds.md:1878; persistence.md:549, 612 | kinds maps saved grips and snap points through an insert. Persistence gives no rule for when saved snaps are valid. | Confirmed as a missing rule (G-CAD-07). |
| R4 | kinds.md:222–224, 612, 2241; decisions.md:54; persistence.md:515, 535 | kinds asks for two hosts and for fallback rows. D46 accepts one host for now, and both rows exist. | Confirmed. The kinds requests are stale. |
| R5 | kinds.md:1692, 1878; stencilcraft.md:53, 119, 236 | kinds lists StencilCraft as an Element host and under `entity@1`. StencilCraft omits every Element kind. StencilCraft also uses `io.preview` as a live proof viewer; kinds defines a bounded thumbnail. | Confirmed, both halves. |
| R6 | requirements.md Part 4, H38 and H39 | The file says these worked readings predate D18 and D20. | Not checked. I did not read requirements.md. |

### Found in this check

| ID | Files and sections | What each says |
|---|---|---|
| X01 | engine.md:922; decisions.md:30, 62; compute.md:974 | engine: "Path: verb bytes, then `f32` point pairs". D22 and D54: path buffers are f64 cubic anchors, "in engine.md too". The pending-fix table calls engine.md done. |
| X02 | kinds.md §2.12; sdk.md:1677; decisions.md:28 | kinds: a `Rendition` has separate `screen` and `plot` lists, hits, grips and snaps. sdk: one display list, "the same on screen, in print and in a plot". D20's wording allows either reading. |
| X03 | kinds.md §2.3; sdk.md:927, 969 | Two author traits for `cad.feature`. kinds has a bounded kernel curve step. sdk has `picks` and `model` with three named operations. |
| X04 | kinds.md:1201; adapter.md:421; sdk.md:1409 | kinds and the adapter have `FamilyPlan<F>`. sdk, the single author API under D51, has only `Staged`. |
| X05 | kinds.md:2041; solidcraft.md:202 | kinds: the exporter returns "a toolpath plan the host post executes". SolidCraft: "A post processor is an `io.exporter`", so the plugin writes the file. |
| X06 | kinds.md:1875; cadcraft.md:253 | kinds offers `reactor@1` in CADCraft: runs "inside the triggering transaction". CADCraft: "Give observers no synchronous write path into the triggering command." |
| X07 | kinds.md:1797, 1864, 2043; permissions.md:625, 632 | kinds: scans use "`files` range reads". Permissions: a picked file is copied to a snapshot, 512 MiB at most. `streaming@1` serves `audio.instrument` only. |
| X08 | kinds.md:2040; kinds.md §2.10; sdk.md:1574 | The coverage table says a job returns "best-so-far on cancel". The job contract and the SDK define no such outcome. |
| X09 | ui.md:695; kinds.md:1507 | ui: a point question "can drive a tool through `prompts@1`". kinds: "A command's point question uses the host's own pick, not a plugin tool". |
| X10 | document-api.md §7.11; cadcraft.md:118–119; solidcraft.md:101 | The family defines three reads and three edits. Both app chapters describe intersections, offsets, sections, sketches and features as `cad` family operations. |
| X11 | solidcraft.md:179; native.md:33, 892, 895 | SolidCraft: a native helper is for "expensive solvers or translators". Native: one CPU, 512 MiB, no thread pool, no licence server. |
| X12 | solidcraft.md "Spine change requests"; stencilcraft.md:281; cadcraft.md:487 | Three app chapters still request exporter inputs and plans that D21 and kinds.md §2.6 already grant. StencilCraft's request for a typed plan out of `job` is the one part still open. |

Also stale: the `ui.md#54-tools-toolviewport1-…` links at kinds.md:240 and :1502. This is already a pending fix.

## 7 Sources

All read on 12 December 2026 with a plain HTTP client. Public pages only. No SDK header, sample code or GPL
source was opened.

| ID | Page | Address |
|---|---|---|
| <a id="w01"></a>W01 | Lee Mac, Incremental Numbering Suite | https://www.lee-mac.com/numinc.html |
| <a id="w02"></a>W02 | CADprofi online help, defining user blocks | https://cadprofi.com/online-help/en/sys_tn_pro.htm |
| <a id="w03"></a>W03 | JTB World, Sheet Set Publish | https://jtbworld.com/jtb-sheet-set-publish |
| <a id="w04"></a>W04 | Autodesk Marketplace, 2D Quantity Takeoff listing | https://marketplace.autodesk.com/apps/fd69728a-5471-4be4-8f5a-ce3d8d696eb7 |
| <a id="w05"></a>W05 | Autodesk help, Batch Standards Checker window reference | https://help.autodesk.com/cloudhelp/2023/ENG/AutoCAD-Core/files/GUID-01286436-1B18-4E0A-8E94-B809A2418B22.htm |
| <a id="w06"></a>W06 | Autodesk help, checking drawings for standards violations | https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-F8B47FBB-1276-4D74-BA89-0440CB4E4866.htm |
| <a id="w07"></a>W07 | Autodesk help, defining standards (working address) | https://help.autodesk.com/cloudhelp/2025/ENU/AutoCAD-Core/files/GUID-288AF353-1AAF-4365-A6AC-79BB373D3151.htm |
| <a id="w08"></a>W08 | Carlson Software, Carlson Survey | https://www.carlson-us.com/product/carlson-survey/ |
| <a id="w09"></a>W09 | Autodesk help, using grips to edit walls | https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Architecture/files/GUID-07A14579-2FB5-41E1-B646-E19EEFBB2F4D.htm |
| <a id="w10"></a>W10 | Leica Geosystems, CloudWorx for AutoCAD | https://leica-geosystems.com/en-us/products/laser-scanners/software/leica-cloudworx/leica-cloudworx-autocad |
| <a id="w11"></a>W11 | SolidCAM, SOLIDWORKS integration | https://us.solidcam.com/cad-integration/solidworks/ |
| <a id="w12"></a>W12 | SOLIDWORKS help 2026, meshing options | https://help.solidworks.com/2026/English/SolidWorks/cworks/c_meshing_options.htm |
| <a id="w13"></a>W13 | SOLIDWORKS help 2026, buckling options | https://help.solidworks.com/2026/English/SolidWorks/cworks/IDC_HELP_PREBUCK_OPTIONS.htm |
| <a id="w14"></a>W14 | KeyShot manual, Fusion plug-in | https://manuals.keyshot.com/plugins/Fusion.htm |
| <a id="w15"></a>W15 | KeyShot support, SOLIDWORKS plug-in support discontinued | https://support.keyshot.com/en/knowledge-base/keyshot-studio-solidworks-plug-in-support-discontinued |
| <a id="w16"></a>W16 | SOLIDWORKS help 2023, Smart Fasteners overview | https://help.solidworks.com/2023/english/Solidworks/sldworks/c_Smart_Fasteners_Overview.htm |
| <a id="w17"></a>W17 | DriveWorks, design automation | https://www.driveworks.co.uk/solutions/design-automation/ |
| <a id="w18"></a>W18 | SOLIDWORKS PDM help 2024, add-in toolbar and add-in options | https://help.solidworks.com/2024/English/EnterprisePDM/FileExplorer/r_EPDM_Add_in_Toolbar.htm and https://help.solidworks.com/2024/english/EnterprisePDM/FileExplorer/SOLIDWORKS_Add-in_Options.htm |
| <a id="w19"></a>W19 | Autodesk help, create a nest study | https://help.autodesk.com/cloudhelp/ENU/Fusion-CAM/files/NST-CREATE-STUDY.htm |
| <a id="w20"></a>W20 | Datakit, CATIA V5 to SOLIDWORKS import options | https://www.datakit.com/crosscad/plg/docs/CatiaV5_3dToSw/options.html |
| <a id="w21"></a>W21 | Forest Moon, FMGears | https://www.forestmoon.com/software/FMGears/ |
| <a id="w22"></a>W22 | Autodesk app store, 3D Printing Essentials help document | https://apps.autodesk.com/FUSION/en/Detail/HelpDoc?appId=1864820821708132049&appLang=en&os=Mac |
| <a id="w23"></a>W23 | LightBurn documentation, True Nest | https://docs.lightburnsoftware.com/latest/Reference/Nesting/TrueNest/ |
| <a id="w24"></a>W24 | Boxes.py user manual | https://florianfesti.github.io/boxes/html/usermanual.html |
| <a id="w25"></a>W25 | LightBurn documentation, Trace Image | https://docs.lightburnsoftware.com/latest/Reference/TraceImage/ |
| <a id="w26"></a>W26 | LightBurn documentation, kerf offset test | https://docs.lightburnsoftware.com/latest/Guides/Test-KerfOffset/ |
| <a id="w27"></a>W27 | LightBurn documentation 2.2, File menu | https://docs.lightburnsoftware.com/2.2/Reference/UI/FileMenu/ |
| <a id="w28"></a>W28 | LightBurn documentation, Devices | https://docs.lightburnsoftware.com/latest/Reference/Devices/ |
| <a id="w29"></a>W29 | LightBurn documentation, Vendor Bundles | https://docs.lightburnsoftware.com/latest/Reference/Hidden/VendorBundles/ |
| <a id="w30"></a>W30 | Silhouette America support, Silhouette Connect overview | https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000206201 |
| <a id="w31"></a>W31 | Bluebeam support, convert DWG files to PDFs | https://support.bluebeam.com/revu/how-to/convert-dwg-files-to-pdfs.html |
| <a id="w32"></a>W32 | SOLIDWORKS help 2025, CircuitWorks overview | https://help.solidworks.com/2025/english/SolidWorks/circuitworks/c_CircuitWorks_overview.htm |

Tried and not readable: the Cricut Print Then Cut help article (HTTP 403) and the Sigmetrix CETOL page (text
loaded by script). The Boxes.py manual is project documentation, not source code.

Design files read: `decisions.md`, `00-spine.md`, `apps/cadcraft.md`, `apps/solidcraft.md` and
`apps/stencilcraft.md` in full, and the cited sections of `kinds.md`, `document-api.md`, `permissions.md`,
`persistence.md`, `engine.md`, `native.md`, `sdk.md`, `adapter.md`, `ui.md` and `compute.md`. Not read:
`requirements.md`, `tooling.md`, compute §§3–7 and §§9–10, ui §2 and §10, and the three inventory TSV files.
