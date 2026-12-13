# Painter and Designer extension boundaries

The first search produced 42 Painter leads and 25 Designer leads in
[the source ledger](additions.tsv). Those rows are excerpt-based. The
[separate exclusions](exclusions.tsv) preserve these examples as failure cases.
Downstream consumers MC111–125 test format portability and receive no credit as
Designer extensions. TC124–140 and TC142 include workflows initiated by a different
application or lacking evidence of a Painter-side extension. Treat descriptions of
TQ SubstanceLink, Bl2Sp2Bl and Ultimate Bridge as title-level leads only.

The [Trim Importer guide](https://propgon.com/en/propgon-uv-trim-addon-blender-trim-sheets-free/) names two hosts, so MC011 gives way to the documented Designer plug-in [SDScatter](https://xymos.artstation.com/store/pvjL/sdscatter-no-overlap-tiling-in-substance-designer) at MC126. After these checks, 27 Designer and 50 Painter tools remain before the separate graph
studies. A functional graph has different permissions and resource limits from a code
module. Adobe's [library guidance](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/content/importing-assets/adding-content-on-the-hard-drive)
distinguishes materials, filters and generators. Test each by what it evaluates.
A preset alone receives no credit as a programmable tool.

## Public sources and prominence signals

Directories and storefronts:
- ArtStation Marketplace
- Gumroad
- Superhive (formerly Blender Market)
- itch.io
- Nexus Mods
- BOOTH
- RenderHub
- Orbolt
- ScriptSpot
- Flipped Normals
- extensions.blender.org
- PyPI
- Glama MCP directory
- relatedrepos (for the AllegorithmicSAS repositories)

Documentation hosts:
- Adobe helpx and Experience League integration pages (Modo, Photoshop, After Effects, Thea, Lumberyard, Dimension)
- Adobe product pages for Marvelous Designer and CLO
- Vendor docs:
  - Marvelous Designer support
  - Browzwear help
  - Rhino
  - Autodesk VRED
  - Epic Twinmotion
  - NVIDIA Omniverse
  - Reallusion manuals

Press and coverage:
- 80.lv (Node Wrangler, EasyNode, Hotkey Tool, breakdown tool, spGhost, PBR Bridge, TM Channel Manager, TexBridge)
- CGChannel (export_masks, February 2023)
- CGWORLD (SP Layer Exporter, October 2026)
- CGPress (Ultimate Bridge)
- Adobe blog (Creative Cloud random-seed plugin, 18 November 2025)

Selection and prominence signals seen in excerpts:

| Product | Signal |
|---|---|
| Stack N Pack | 5.0 from 6 ratings, 5 reviews |
| Milad Kambari Batch Rendering | Needs Painter 11+, Iray and Windows 10 or 11 |
| MCP Pro for Painter | 179 tools, about $15 one-off |
| SubstancePainterMCP (elliezu) | 79 tools, the best-documented free MCP option |
| TexBridge | $17 personal |
| Xolotl GIF Maker | $18+, also listed on Flipped Normals |
| Parameter Viewer | $5+, tested on 13.1.2, 14.0.2 and 2020.1.2 |
| Node Lister | Free, tested only on 2020.1.2 |
| Environment Switcher | $5+, 0 ratings on Flipped Normals |
| painter-plugin-console | About 20 stars |
| SP Layer Exporter | Free, MIT, tested on Painter 12.1.5 |
| BakeBridge-SP | Blender 4.2, 4.5 and 5.1 with Painter 10 to 12 |

Browzwear, Marvelous Designer, CLO, VRED, Twinmotion, Rhino and Omniverse each publish their own SBSAR documentation.
That is the strongest prominence signal in the MaterialCraft list.

## Excluded candidates (not counted)

Duplicates of existing rows:

| Candidate | Same as |
|---|---|
| SP TOOLKIT (ArtStation Kbbed) | TC027 |
| Universal DDS Exporter (Nexus site 1044) | TC022 |
| Substance to XIV (XIVModArchive 155721) | TC025 |
| AutoMap (ArtStation a/54645682) | TC017 |
| Milad Kambari Blender to Substance Painter Live Link (ArtStation eR8NA3) | TC037 (same name; see corrections) |
| Hedgehog Labs Substance Painter Live Link (2017, Gumroad fTRFN) | Earlier name of TC036 Xolotl Live Link |
| "Complete Substance Painter Live Link" (80.lv) | TC036 |
| OD Tools Substance Painter Bridge (Notion page) | TC040 |
| painter-plugin-auto-save | TC098 |
| painter-plugin-resources-updater | TC031 |
| OpenPype Substance Painter | Predecessor of TC035 AYON |
| ASK_Launcher | Companion module of TC029 |
| z-fighting SubstanceAutoLayout (Gumroad) | MC001 GraphAutoLayout |
| olif GlobalSearch | MC004 Search Plugin |
| SideFX Labs Substance plugin | MC039 (Adobe says SideFX Labs maintains it) |
| Adobe Creative Cloud Designer graph-saving plugin (November 2025) | MC003 Node Snippets |
| Xolotl Substance Designer Mesh Importer | MC006 |
| Xolotl Substance Designer Live Link | MC007 |
| Xolotl "Substance Plugin for Blender" (Gumroad stxJi) | Earlier listing of the SBSAR Link row added here |

Versions, bundles and rewrites of one product:
- **New tk-substancepainter engine (ShotGrid forum 20514):** a rewrite on the Painter Python API. It is folded into
  the tk-substancepainter row.
- **Tachyon Bridges Bundle:** a bundle that contains the Tachyon bridge row.
- **BL2SP v1:** the predecessor of Bl2Sp2Bl.

Assets, presets, filters and node packs:
- Pixel8r 2: a Substance filter that runs only in hosts that support Substance filters.
- Advanced Tools for Adobe Substance 3D Painter (Marco Biols): an advanced fill-layer base material and a grayscale
  tweak filter.
- Very Normal Paint
- Color Palette Generator
- Stylized Texture Generator
- Smudge Noise Blender (BOOTH brush)
- Dete Trim Toolkit
- iClone Substance Super Tools
- Painter output presets and import pages for renderers and platforms:
  - Maxwell, Maverick Painter, V-Ray, Arnold, Corona, KeyShot and Redshift
  - X-Plane and Roblox (Roblox support is templates and export presets, not an engine plugin)
  - The Sketchfab exporter (a builtin output template)

Adjacent, or not Painter or Designer:
- Material Smith and SubPainter (Fab)
- submerger (a Photoshop script)
- DRP Creative (Discord presence)
- Marmoset Bake Support for 3ds Max
- Maxon Substance Connector (Sampler to Cinema 4D)
- Substance 3D Stager SBSAR (a first-party Substance app)
- Redshift Substance 3D Material node: likely the same Maxon integration as MC042, so not counted
- Octane per-host SBSAR conversion: a module of host plugins

Stale or retired, so not counted:
- Adobe UE4 Live Link (retired; a module of MC036)
- Unity DCC Live Link (a module of MC037)
- Marmoset Toolbag SBSAR (dropped in Toolbag 4)

Keep the Omniverse Painter Connector (TC117) as a historical Painter 8.3–9.1 case.
PBR Bridge (TC131), H2SP (TC140) and Lumberyard Substance Gem (MC125) remain in
the source ledger for interoperability checks. All three are excluded from the sample.

Unverified, so not counted:
- **KP Python Plugin Suite (ArtStation o9jA2):** $6 or $30. The excerpts don't say what is in the suite.
- **KeyShot SBSAR plugin:** claimed only by a Novedge blog post. The KeyShot manual's importer list has no SBSAR.
- **GitHub Substance-painter-live-link-pro/Menu:** a dubious repository.
- **Polycount 3ds Max send-to-Painter script:** no product name.
- **"Substance Painter to Maya Arnold 5 script" (80.lv):** may be the same lineage as the sharktacos script.

## Corrections to the existing tables

- **TC036 Xolotl Live Link:** the same product was sold in 2017 as the Hedgehog Labs Live Link. Merge any future
  rows under TC036.
- **TC037:** "Blender to Substance Painter Live Link Plugin" exists on Superhive and as Milad Kambari's ArtStation
  project eR8NA3. Record the author so the Tyler Dobson "Blender To Substance App Link" (added here) is not merged
  into it.
- **TC022:** the source is Nexus Mods site mod 1044. The DDS exporter and importer rows added here use the same
  `io.codec` DDS need, so the kit needs one DDS codec, not three.
- **MC001 GraphAutoLayout:** the README lists only Designer 2018.2, 2018.3 and 2019. Mark it stale or note version
  drift.
- **MC004:** the publisher's name for the product is GlobalSearch (Olivier Lau). Add it as an alias.
- **MC007 Xolotl Designer Live Link:** the listing says the plugin needs an internet connection. A licence check that
  phones home is refused under D67, so this row cannot be met as sold. Its access cell should say so.
- **MC038:** Adobe's Blender add-on 2.0 added Substance Connector and USD support. The row's needs should name USD
  material exchange too.
- **MC039:** Adobe says SideFX Labs maintains the Houdini plugin. Correct the publisher.
- **MC042:** Maxon's Redshift Substance 3D Material node assumes DirectX normals while Redshift expects OpenGL. Every
  published-material row should carry a per-output normal convention, not only a usage tag.

## Adapter and SDK corrections the new rows expose

1. **No guest listeners.** These products all open a local socket or HTTP port:
   - dcc-mcp (127.0.0.1:8765)
   - jwang47 (127.0.0.1:60043)
   - elliezu and MCP Pro (Painter remote scripting)
   - painter-megascan-link (port 24981)
   - painter-plugin-dcc-live-link
   - TexBridge (UE Python remote execution)

   Under D67 all of them must become host-owned automation transports. The transport routes typed Query, Edit and
   Job commands with the caller origin kept. The guest declares commands only and never binds a port. The plans
   already state this rule. The new rows show it covers at least 7 real products, not one.
2. **No synthetic input.** spGhost, EasyNode (an external Windows app) and the Designer Hotkey Tool all inject
   keystrokes or overlay the UI. The kit replacement is declared commands with host-owned keybindings and a command
   palette. "Drive the UI" is refused outright, not partly supported.
3. **Batch lifecycle.** The Milad Batch Rendering plugin and the Layers Animation Tool render many states in one run.
   - `batch@1` must reuse one draft (`cx.open_page(page, Bind::Draft)`) and reset it between items, because G-MTA-14
     forbids a private project per item.
   - `job@1` checkpoints must be per item, so a resume never re-renders finished items.
4. **Cross-set bulk edits.** TM Channel Manager and the Creative Cloud random-seed plugin need `tx.set_many` across
   texture sets, as one undo step with a conflict preview. Today's single-target edit shape is not enough.
5. **Texture-set merge.** Painter has no texture-set merge at export: Adobe has an open feature request, "merge
   texture sets at export". Stack N Pack fills that gap. The kit needs a staged `Publication` that reads several sets
   and publishes one atlas with `Publish::AllOrNone`. A reader must never observe a half-merged atlas.
6. **Mask export with UDIMs.** Adobe's open request "support export mask to file … for scenes with UDIMs" shows that
   `export_masks` breaks on tiles. `canvas-read@1` must address masks per layer and per tile.
7. **Brush colour.** Adobe has an open request to set a paint layer's brush colour through the Python API. Plugins
   such as palette and colour managers need a typed brush-state edit in the tool session. It should be scoped to the
   active stroke tool, not a global setter.
8. **Viewport environment.** Adobe has an open community question about toggling environments through scripting, and
   the Xolotl Environment Switcher sells that feature. `view3d@1` should expose an environment-selection command
   classified as Edit on view state, outside document undo.
9. **Layered PSD export.** SP Layer Exporter and TC021 both need a layered image encoder that keeps names, blend modes
   and masks. Adobe has an open question about exporting several layers to PSD with UDIMs. The encoder should be one
   `io.codec` contribution with a per-tile plan.
10. **Engine format version.**
    - Browzwear documents that VStitcher 2024.1 embeds Substance Engine 8. Adobe staff traced a failed custom input to
      a package built with Engine 9.
    - VRED 2025.2 accepts only newer workflows, such as Metallic Roughness Coated.
    - So the MaterialCraft publish format must record a format version and the material model on the package.
      Exporters should warn when a chosen target cannot read them.
11. **Packages without baked maps.** VRED's Inline Textures option, and Browzwear's refusal of packages without a
    diffuse map, show that consumers differ on whether textures are embedded. Publish must declare this, and the
    diffuse output must be a validated requirement when a target needs it.
12. **Installers and dependencies.** The Layers Animation Tool ships a batch file that installs Python dependencies as
    administrator. The kit refuses bundles that carry executable scripts, so such plugins must vendor pure data or
    declare kit capabilities.
13. **Network licensing.** The Xolotl Designer Live Link (MC007) phones home for its licence. It cannot be ported
    without a host-owned offline licence receipt. Record that as a refusal, not a gap.

## Performance and permission failure proofs

Each proof is a test that must fail closed. Write it before the matching slot ships.

| # | Case | Setup | Must hold |
|---|---|---|---|
| P1 | Export-on-change storm (Omniverse connector, Texture Refresh, 3ds Max Live Link) | 200 strokes in 10 s with a subscriber attached | At most one publication per coalescing window. Each is `Publish::AllOrNone`. The subscriber never reads a partial set. Measure that stroke latency does not regress against no subscriber. |
| P2 | Batch render resume (Milad Batch Rendering) | 500 materials, cancel at item 250, resume | Exactly 500 outputs, no duplicates, and one draft reused throughout. A request to create a private project per item is refused (G-MTA-14). Peak memory stays within `memory.declared` (max 4 GiB). |
| P3 | Atlas merge at size (Stack N Pack) | 40 sets at 4K | A single `device.step.alloc` above 256 MiB without a declared raise fails at declaration, not mid-job. A request above 2 GiB is refused. The merge tiles and still produces an identical atlas. |
| P4 | Listener refusal (dcc-mcp, jwang47, megascan-link) | The guest tries to bind 127.0.0.1:8765, :60043 or :24981 | Bind fails. The same commands reached through the host automation transport keep the caller origin and need per-call grants. |
| P5 | MCP fan-out (MCP Pro, 179 tools) | A client issues 179 distinct commands | Each call is checked against its own grant. One grant never unlocks the catalogue. A burst is rate-limited by the host, not the guest. |
| P6 | Synthetic input (spGhost, EasyNode, Hotkey Tool) | A plugin calls any key or mouse synthesis or arbitrary dispatch | Refused. Declared commands bound to host shortcuts still run. |
| P7 | Write-only grant | A DDS Importer-like plugin with only a write grant for its export folder | It cannot read arbitrary files. The archived kit mapped read commands to write access. Retain this negative test for the proposed runtime. |
| P8 | Dev-path consent | A plugin loaded through `Lifecycle::load_for_session` | It still has no file or automation grant the user did not approve. The archived developer path auto-approved requests. The proposed path needs the same approval gate as an installed file. |
| P9 | Executable payload (Layers Animation Tool installer) | A bundle containing `.bat`, `.cmd`, `.sh` or `.exe` | Rejected at install with a named reason. |
| P10 | Offline licence (MC007 Xolotl Live Link) | A plugin that needs network to start | Fails with a typed "network refused" diagnostic, not a hang. |
| P11 | Large-graph panels (Node Lister, Parameter Viewer) | A 10,000-node graph | `GraphQuery` pages results. Panel refresh on selection change is coalesced to one query per frame. No full-graph walk per keystroke. |
| P12 | Format version gate (Browzwear, VRED) | A package published with a newer material model and exported to a target that declares an older engine | The export warns before writing. A consumer probe rejects it with the version in the message. |
