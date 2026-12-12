# Per-app plugin-system plans

These 22 chapters apply one plugin system to each app in the Craft suite. Each chapter says which kinds the app hosts,
where they attach, what the app must change and which reference workflows become possible. Nothing in them is built.
The shared design is in [00-spine.md](../00-spine.md), [adapter.md](../adapter.md) and [decisions.md](../decisions.md).

Everything below is copied from the chapters. Where a chapter does not state a value, the cell says "not stated".
Levels L0 to L3 are the adapter levels from the spine.

## The apps

The kinds are the most important ones from each chapter's own kind table. Where a chapter shows no L3 workflow in its
counts but still offers L3 kinds, the last column says so.

| App | Reference product | Source checked | Main kinds hosted | Highest level planned |
|---|---|---|---|---|
| [AniCraft](anicraft.md) | Adobe Animate (from the suite brief; the chapter does not name it) | Design against `plugins-anicraft` at `3466648aa806`; whether it was read from source is not stated | `vector.effect`, `motion.modifier`, `paint.brush`, `raster.effect`, `audio.effect`, `io.exporter` | L3 |
| [CADCraft](cadcraft.md) | AutoCAD | from study, not verified (study snapshots `47d9d01f98f5` and `3a0d1da22ca2`; no local checkout) | `vector.effect`, `geometry.snap`, `doc.checker`, `command`, `io.exporter`, `element.object` | L3 |
| [Craft Anything](craft-anything.md) | not a single product: a reference set of developer tools, accessibility tools and automation workflows | from study, not verified (`46ed8278a5bfaaf09c818c95bcdfd01e856014b2`) | `doc.checker`, `hook.check`, `text.checker`, `command`, `ui.panel`, `job` | L3 |
| [DeckCraft](deckcraft.md) | PowerPoint (from the suite brief and the chapter's sample add-ins) | from study, not verified (`720c81d951b5e74f4c3d547334a27fc89d952405`) | `raster.effect`, `raster.transition`, `doc.checker`, `asset.source`, `command`, `element.chart` | L3 |
| [DesignCraft](designcraft.md) | InDesign | read from source (`3352c3c78dcbc194b4d59640c127bb1270b41b60`) | `raster.effect`, `text.checker`, `doc.checker`, `data.connector`, `io.exporter`, `element.object` | L3 |
| [EffectCraft](effectcraft.md) | After Effects (from the suite brief; the chapter does not name it) | Design against `plugins-effectcraft` at `c365cc90aa69`; whether it was read from source is not stated | `raster.effect`, `raster.generator`, `raster.blend`, `motion.modifier`, `audio.effect`, `io.exporter` | L3 |
| [FigCraft](figcraft.md) | Figma | read from source (clean snapshot `3edf3755897f43165a997b715e1c8bc99f77027e`) | `raster.effect`, `doc.checker`, `asset.source`, `data.connector`, `io.exporter`, `element.widget` | L3 |
| [FilmCraft](filmcraft.md) | Premiere Pro (from the suite brief; the chapter does not name it) | Design against `plugins-filmcraft` at `05825bc05f5a`; whether it was read from source is not stated | `raster.effect`, `raster.transition`, `color.transform`, `audio.effect`, `io.codec`, `element.object` | L3 |
| [GridCraft](gridcraft.md) | Excel | from study, not verified (`a13d6261ae6585032c7150415f3609950eda4cc7`) | `table.function`, `doc.checker`, `data.connector`, `job`, `ui.panel`, `element.chart` | L3 |
| [LightCraft](lightcraft.md) | Lightroom Classic | read from source (upstream `97d2fe48064c`, read on 12 December 2026; no build, run or benchmark) | `raster.effect`, `color.transform`, `io.exporter`, `hook.check`, `ui.panel`, `element.field` | L3 |
| [LoopCraft](loopcraft.md) | FL Studio | from study, not verified (`storytold/loopcraft` at `ecb7062f08eaf81a3342d738ec7a806f8eb5dfba`; no repository in the workspace) | `audio.instrument`, `audio.effect`, `note.effect`, `command`, `job`, `element.object` | L3 |
| [MailCraft](mailcraft.md) | Outlook | from study, not verified (UI study `14cad0f656b337fec30542f317d22f7d97bc59c1`, earlier domain study `81be7e70`) | `text.checker`, `doc.checker`, `hook.check`, `data.connector`, `command`, `ui.panel` | L3 (panel extensions and approved transfer; no element kinds) |
| [MaterialCraft](materialcraft.md) | Substance 3D Designer | Evidence at `plugins-materialcraft` revision `66008fcf601f`; whether it was read from source is not stated | `material.node`, `raster.effect`, `raster.generator`, `expr.function`, `mesh.effect`, `io.exporter` | L3 (`element.object`; no counted case needs it) |
| [NoteCraft](notecraft.md) | OneNote | from study, not verified (`ca0ba582abab56d5a94262c06da05a31db201fae`, version 0.0.34) | `text.checker`, `doc.checker`, `io.importer`, `command`, `job`, `element.field` | L3 |
| [PdfCraft](pdfcraft.md) | Acrobat | from study, not verified (`4ba163843b92d8d4f1c0dfa72b231317faa18e98`) | `doc.checker`, `text.checker`, `data.connector`, `job`, `io.exporter`, `element.object` | L3 |
| [PhotoCraft](photocraft.md) | Photoshop | read from source (upstream `6f2c920b2f23`, craft-libs `10b2df659eae`, read on 12 December 2026; no build, run or benchmark) | `raster.effect`, `color.transform`, `raster.generator`, `paint.brush`, `io.exporter`, `element.object` | L3 |
| [SolidCraft](solidcraft.md) | Fusion and SOLIDWORKS | from study, not verified (study `3c7e5fd00a85`, later geometry study `0e0826f7b78c`; no local repository) | `cad.feature`, `mesh.effect`, `vector.generator`, `expr.function`, `io.exporter`, `job` | L3 |
| [SoundCraft](soundcraft.md) | Logic Pro and Pro Tools | Paths start at `plugins-soundcraft` `6d26c3317e52`; whether it was read from source is not stated | `audio.effect`, `audio.instrument`, `note.effect`, `job`, `ui.lane`, `element.object` | L3 |
| [StencilCraft](stencilcraft.md) | not stated; the samples name Cricut, Silhouette, LightBurn and Inkscape workflows | from study, not verified (`de655a65dd660892592082ffdfcb5bb07fab2b07`) | `vector.effect`, `vector.generator`, `raster.effect`, `doc.checker`, `io.exporter`, `job` | L3 (contour body replacement and transfer; no counted case needs it) |
| [TextureCraft](texturecraft.md) | Substance 3D Painter | Source revision `plugins-texturecraft` at `9db7c11ba5a5`; whether it was read from source is not stated | `paint.brush`, `material.node`, `raster.effect`, `raster.blend`, `mesh.effect`, `job` | L3 (`element.object`; no counted case needs it) |
| [VectorCraft](vectorcraft.md) | Illustrator | read from source (upstream `98524ed58d7e`, craft-libs `6eb5aad6c738`, read on 12 December 2026; no build, run or benchmark) | `vector.effect`, `vector.generator`, `raster.effect`, `color.transform`, `tool.pointer`, `io.exporter` | L3 |
| [WordCraft](wordcraft.md) | Microsoft Word | read from source (upstream reference checkout `286aa1442625`; implementation needs a writable fork) | `text.checker`, `text.completion`, `doc.checker`, `cite.source`, `element.field`, `io.exporter` | L3 |

## Coverage of the 100 reference workflows

These counts are design estimates. No runtime proof exists for any of them. Each chapter counts in its own way, so the
last column keeps the chapter's own breakdown. "Cumulative" figures are the chapter's own running totals.

| App | Section | Breakdown as the chapter reports it |
|---|---|---|
| AniCraft | §8, All 100 cases | L1 1; L2 96; L3 1; Partial 1; Blocked 1. Cumulative complete 1, 97, 98 |
| CADCraft | §8, Coverage of all 100 cases | L0 3; L1 0; L2 56 (cumulative 59); L3 23 (cumulative 82); Partial 15; Blocked 3 |
| Craft Anything | §8, Coverage of all 100 inventory rows | L0 0; L1 0; L2 63; L3 1; Partial 31; Blocked 5 |
| DeckCraft | §8, All 100 rows | L0 3; L1 0; L2 29; L3 10; Partial 56; Blocked 2 |
| DesignCraft | §8, All 100 rows | L0 0; L1 1; L2 59; L3 5; Partial 34; Blocked 1 |
| EffectCraft | §8, All 100 cases | L1 39; L2 49; L3 1; Partial 10; Blocked 1. Cumulative complete 39, 88, 89. No L0 row is shown |
| FigCraft | §8, All 100 rows | L0 0; L1 3; L2 58; L3 14; Partial 24; Blocked 1 |
| FilmCraft | §8, All 100 cases | L1 41; L2 54; L3 2; Partial 3; Blocked 0. Cumulative complete 41, 95, 97. No L0 row is shown |
| GridCraft | §8, Coverage of all 100 inventory rows | L0 0; L1 2; L2 43; L3 11; Partial 33; Blocked 11 |
| LightCraft | §8, All 100 rows | Buildable at L0 2; at L1 8; at L2 79; at L3 5; partially buildable 4; not buildable 2 |
| LoopCraft | §9, Counts for all 100 rows | L0 1; L1 48; L2 27; L3 1; Blocked 12; Host 11 (host features, not plugins) |
| MailCraft | §8, Coverage of all 100 inventory rows | L0 0; L1 0; L2 17; L3 0; Partial 76; Blocked 7 |
| MaterialCraft | §8, Coverage of all 100 cases | L0 8; L1 27 (cumulative 35); L2 39 (cumulative 74); L3 0; Partial 23; Blocked 3 |
| NoteCraft | §8, Coverage of all 100 inventory rows | L0 2; L1 0; L2 78; L3 4; Partial 16; Blocked 0 |
| PdfCraft | §8, Coverage of all 100 inventory rows | L0 0; L1 0; L2 64; L3 7; Partial 26; Blocked 3 |
| PhotoCraft | §8, All 100 rows | Buildable at L0 6; at L1 30; at L2 53; at L3 1; partially buildable 3; not buildable 7 |
| SolidCraft | §8, Coverage of all 100 cases | L0 1; L1 1 (cumulative 2); L2 81 (cumulative 83); L3 11 (cumulative 94); Partial 5; Blocked 1 |
| SoundCraft | §9, Counts for every row (two inventories) | Logic, SC001 to SC100: L0 0; L1 67; L2 18; L3 3; Blocked 6; Host 6. Pro Tools, PT001 to PT100: L0 0; L1 80; L2 14; L3 2; Blocked 4; Host 0 |
| StencilCraft | §8, All 100 rows | L0 1; L1 7; L2 83; L3 0; Partial 9; Blocked 0 |
| TextureCraft | §8, Coverage of all 100 cases | L0 10; L1 12 (cumulative 22); L2 66 (cumulative 88); L3 0; Partial 11; Blocked 1 |
| VectorCraft | §8, All 100 rows | Buildable at L0 3; at L1 8; at L2 74; at L3 6; partially buildable 9; not buildable 0 |
| WordCraft | §8, Coverage of all 100 inventory rows | L0 0; L1 0; L2 47; L3 10; Partial 37; Blocked 6 |

## What must happen first

The second column is the prerequisite or blocker the chapter names. Where a chapter names an order, that order is used.
Otherwise the entry is the first change the chapter lists once in craft-libs, plus any removal of an old loader that the
chapter calls out. The third column counts the items in the chapter's "Required changes" section.

| App | Prerequisite or blocker the chapter names | Required changes stated | First plugin proposed |
|---|---|---|---|
| AniCraft | Remove the old plugin system (manifest discovery, ABI 1, install/run/reload commands, startup preview) only after the four replacements for commands, frame scripts, exporters and eases pass. Format version 7 header checks come first in craft-libs | 13 in the app, 4 once in craft-libs | Ease shelf, AC075 |
| CADCraft | Frame opaque data and refuse an unknown outer format before repair. Retire installed script loading and startup discovery after the supported workflows are ported to Rust entries | 17 in the app, 5 once in craft-libs | Hatch library, CC099 |
| Craft Anything | Retained records and version gating in craft-libs. Remove legacy package entry paths only after behaviour parity. A scoped multi-file writer is the one XL item | 6 in the app, 2 once in craft-libs | Local README check |
| DeckCraft | Re-audit a writable snapshot for registry counts, format version, legacy loader and sinks (all facts are from study). First in craft-libs: header inspection and opaque round trip | 8 in the app, 3 once in craft-libs | Shared glow, L1 |
| DesignCraft | Opaque record preservation and newer-reader refusal in craft-libs. In the app, detached transactions so a returned error cannot leave a partial change. Retire app-private executable extension dispatch | 13 in the app, 4 once in craft-libs | Standard object effect, L1 (the glow package) |
| EffectCraft | Schema 3 header inspection and opaque records in craft-libs. Delete ABI 1 and 2, WAT intake, Plug-in Library and installed JSX discovery together with their proved replacements, with no parallel loader | 22 in the app, 5 once in craft-libs | Float glow, EC006 |
| FigCraft | Opaque codec and header inspection in craft-libs. Retire the API 14 desktop loader, developer directory and old Plugins manager | 11 in the app, 4 once in craft-libs | Shared glow, L1 |
| FilmCraft | Project format migration 23 (the pin is schema 22) with header-only inspection | 20 in the app, 4 once in craft-libs | Float glow, FC064 |
| GridCraft | Record codec and version gate in craft-libs. In the app, the function registry, dependency graph and publication change (XL) | 12 in the app, 3 once in craft-libs | Vector statistics (an L1 array function) |
| LightCraft | Make `Op::Batch` atomic, because a failed batch can stay partly applied today and "that must change before plugins write". Also settle one craft-libs rev (today two) before any adapter work | 16 in the app, 4 once in craft-libs | Glow at the scene point (`lumen-glow`) |
| LoopCraft | Move to the suite egui fork, craft-ui, craft-behavior and the shared theme (A1, XL), because LoopCraft cannot show kit views until then. A16, the fingerprint guard, goes first | 16 in the app (A1 to A16), 2 once in craft-libs (C4, C6); also needs kit changes K1 to K9 and C4 from SoundCraft | Gain (same package bytes as SoundCraft) |
| MailCraft | No craft-libs or Craft UI link in the audited lockfile: qualify the shared UI pin (XL). Retained records and version gating in craft-libs | 8 in the app, 3 once in craft-libs | Offline compose proofing (reuses the WordCraft checker package) |
| MaterialCraft | Qualify both craft-libs pins and attach one session registry; reject a second egui identity. Replace the disabled plugin manager stub | 17 in the app, 6 once in craft-libs | Utility shelf, MC049 |
| NoteCraft | Record codec and version gate in craft-libs. In the app, a multi-file transaction that survives a separate sync client (XL) | 7 in the app, 3 once in craft-libs | Repeated words (reuses the WordCraft and DesignCraft checker bytes) |
| PdfCraft | Document records and version gate in craft-libs. In the app, trust at open: documents must not supply a grant or an external action (XL) | 11 in the app, 3 once in craft-libs | Heading bookmarks |
| PhotoCraft | Remove the legacy system (`crates/plugins`, 1,546 lines) only after the ported invert plugin matches legacy output (P19, gated by the second proof). `.pcraft` manifest v2 in craft-libs | 20 in the app (P1 to P20), 5 once in craft-libs | Glow (`lumen-glow`) |
| SolidCraft | Retire the old WIT worlds and parallel activation in `craft-plugin` and `craft-plugin-wasm` (XL), with no legacy execution bridge | 14 in the app, 4 once in craft-libs | SimpleBOM, SO005 |
| SoundCraft | S4, S2, S3 and S5 first: they fix today's audio-thread allocation and give sample-accurate, latency-safe processing. Session format version 4 in craft-libs (C1) so unknown data is no longer dropped on save | 20 in the app (S1 to S20), 5 once in craft-libs (C1 to C5), 9 in the kit (K1 to K9) | Gain |
| StencilCraft | Opaque record preservation and reader gate in craft-libs. In the app, verify the loader census and refuse arbitrary script execution | 7 in the app, 3 once in craft-libs | Offset variant, L1 |
| TextureCraft | Detect format v5 before recovery and carry opaque placement records (craft-libs). Implement v5 and empty-store recovery in the app | 19 in the app, 6 once in craft-libs | Crack stamps, TC044 |
| VectorCraft | Remove the legacy plugin system (about 24,000 lines) in V16, after V17 ports every example plugin to a kit package. Scripting stays | 17 in the app (V1 to V17), 3 once in craft-libs | Glow as a painted effect (`lumen-glow`) |
| WordCraft | Shared document and record codec in craft-libs. In the app, stable identity and native writers (XL). A format discriminator only after exercising the oldest supported reader | 15 in the app, 5 once in craft-libs | Repeated words |

## Shared first proof

Three chapters name the package `lumen-glow`. EffectCraft calls it "the migrated Lumen Glow package".

- EffectCraft: float glow (EC006).
- LightCraft: glow at the scene point, `lumen-glow`. It says the package is planned for FilmCraft and PhotoCraft.
- PhotoCraft: glow, `lumen-glow`. It says the package is "already proven in EffectCraft and the planned FilmCraft pair".
- VectorCraft: glow as a painted effect, `lumen-glow`. It says the package is planned for PhotoCraft, FilmCraft and
  LightCraft.

Four more chapters name the same glow package without the name `lumen-glow`.

- FilmCraft: float glow (FC064). It checks package and module digests against EffectCraft.
- FigCraft: shared glow. It says the package is the same as EffectCraft and FilmCraft.
- DeckCraft: shared glow. It says the package is the same as EffectCraft and FigCraft.
- DesignCraft: standard object effect. It uses the same glow package as EffectCraft and FilmCraft.

Other proofs that two or more chapters say share one package:

- Repeated-words checker: WordCraft and DesignCraft run the same `text.checker` bytes. MailCraft reuses the WordCraft
  checker package. NoteCraft reuses the WordCraft and DesignCraft checker bytes.
- Gain: SoundCraft and LoopCraft run the same package bytes. SoundCraft also lists FilmCraft clip audio.
- Offline icon picker: DeckCraft and FigCraft.
- Public poll core: DeckCraft shares it with FigCraft.
- Equation: DesignCraft reuses DeckCraft's proposed equation package, if both implement the same inline contract.
- Waterfall chart: DeckCraft uses the GridCraft chart package when its typed table and series contract qualifies.
- Geometry: StencilCraft reuses the VectorCraft geometry package if the path and tolerance contract matches. It shares
  the planar nesting package with SolidCraft after its projection proof.

## Decisions the chapters leave to the owner

- LoopCraft: whether the in-process CLAP and VST3 hosting later moves behind the kit helper ("a separate owner
  decision").
- SoundCraft: the same question for CLAP, VST3 and AU hosting ("a separate owner decision"). Foreign hosting is a
  non-goal.
- LightCraft: whether format 18 is written only when the catalogue holds plugin data. An old LightCraft refuses the
  whole catalogue once it is format 18.
- PhotoCraft: whether the host offers a reviewed RGB round trip with a warning for CMYK documents, if few first-wave
  entries declare CMYK.
- PhotoCraft: whether baked pixels alone are enough for Photoshop and other readers of PSD files, or a warning on PSD
  save is required when plugin smart filters exist.
- VectorCraft: whether V16 (removal of the legacy system, about 24,000 lines) lands in one release with V17 (the
  ported examples).
- VectorCraft: whether `script.run` later becomes a script-tier plugin, and whether scripts move inside the kit.
- WordCraft: continuous online proofing would need a new "owner-approved consent design". The chapter's design uses a
  fresh reviewed action for every send.

Some chapters also say "decide" without naming an owner. These are not listed above: FigCraft (whether private widget
choices belong in the collaboration server), GridCraft (whether reviewed single pulls suffice for remote refresh),
VectorCraft (the colour-value layout for `color.transform`), PhotoCraft (whether plugin handles follow the full
placement transform) and StencilCraft (vendor transport integration is "a separate host decision").
