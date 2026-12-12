# Check: materials, surface painting and animation

12 December 2026 · Second reviewer's check of [material-texture-ani.md](../material-texture-ani.md) · Review of
research, not a plan of record · Part of `docs/system/needs/`, under [the spine](../../00-spine.md)

Nothing in the design is built. Line numbers below are for the files as they stood on 12 December 2026. "File"
means the research file under check. Chapter keys follow the file: K kinds, C compute, E engine, P permissions,
Save persistence, Doc document API, SDK sdk, M/T/A the MaterialCraft, TextureCraft and AniCraft chapters.

## 1 Verdict on the research file

1. Trust the arithmetic. Every memory figure, texel count, tile number and frame example I recomputed is right.
2. Trust the design reading in most places. 31 of 38 cited provisions I opened say what the file says they say.
3. Trust the inventory bookkeeping. §4 assigns each of MC, TC and AC 001–100 exactly once (checked by script).
4. Product facts are mostly sound: 17 of 22 checked are confirmed. Four are unsupported, one is outdated in wording.
5. Two Blocked verdicts are too harsh. T3 (particle brush) and A9 (HTML5 Canvas) have a build route with loss.
6. The file misses that T §4 already lists surface hit fields in a brush sample. G-04 is half alignment, not new work.
7. The file misses that the `surface` shader stage is tied to `draw@1`, which TextureCraft does not offer.
8. The file misses that `asset.model` means "inference model" in K but "mesh" in the M and T slot tables.
9. G-01 and G-06 are not design gaps today. One is a loss report K §2.6 already requires; the other is the P §9 rule.
10. Use the file as a strong first pass. Act on the corrected gap list in §5, not the original ranking.

## 2 Product facts checked

All dates read: 12 December 2026. Verdicts: confirmed, wrong, unsupported (no primary source found), outdated.
Search-result excerpts of vendor pages were the evidence; I fetched no page bodies beyond those excerpts.

| # | Claim (file line) | Verdict | Source |
|---|---|---|---|
| F1 | Dete Node Pack: ten published nodes plus an SBS example, redistribution restricted (L83–86) | Confirmed. "10 .sbsar files + one example graph (.sbs)"; redistribution "strictly prohibited" | [S02](https://dete.gumroad.com/l/nodepack) |
| F2 | Dete lists personal, business and studio or educational licences (L85) | Unsupported. Excerpt shows "From $5" tiers but not the tier names | [S02](https://dete.gumroad.com/l/nodepack) |
| F3 | Flood Fill package supports up to four custom colour ranges (L114) | Confirmed. "Four or fewer color ranges" in the custom scheme | [S03](https://nickbeaufait.gumroad.com/l/LkHOd) |
| F4 | Pixel Processor samples a selected input at a computed position (L167) | Confirmed for the sampler nodes: Float2 position, 0–1 from top left, nearest or bilinear | [Sampler nodes](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-function-graphs/nodes-reference-for-substance-function-graphs/atomic-function-nodes/sampler-nodes) |
| F5 | Painter Assets dock with download queue, absent on Steam (L195–197) | Confirmed for "absent on Steam". Queue not seen in excerpt | [S23](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/interface/substance-3d-assets) |
| F6 | Sampler Image to Material: learned route gives normal, height, roughness; procedural route also gives metallic and occlusion (L221–223) | Confirmed. Two algorithms, "AI Powered" and "B2M"; B2M lists metallic and AO. Delighting not checked | [S13](https://experienceleague.adobe.com/en/docs/substance-3d-sampler/using/filters/tools/image-to-material) |
| F7 | Designer can select a custom tangent calculation in project preferences (L250) | Confirmed, and more: the custom tangent space is a native DLL built against `tangentspaceplugin.h` | [S14](https://experienceleague.adobe.com/en/docs/substance-3d/bakers/features/tangent-space) |
| F8 | Painter uses supplied tangents or recomputes with its supported convention (L251) | Confirmed. Painter "will always be MikkTSpace", with a compatibility parameter | [S14](https://experienceleague.adobe.com/en/docs/substance-3d/bakers/features/tangent-space) |
| F9 | MDL graphs and Iray retired in Designer 16.0; MaterialX is the direction (L43, L305–306) | Confirmed. Removed in 16.0.0; 15.1.3 last with support | [S17](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/technical-issues/mdl-graph-iray-eol) |
| F10 | MaterialX export: enabled outputs with compatible usages participate; XML plus textures (L304–305) | Confirmed. Output Usages attribute drives connection; .mtlx plus textures; OpenPBR only | [S49](https://experienceleague.adobe.com/it/docs/substance-3d-designer/using/substance-graphs/export-materialx) |
| F11 | Designer recommends batch export at 8192 to avoid recomputation (L1088) | Confirmed via the localized guideline excerpt (Batch tab at 8192) | [S15](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/best-practices/performance-optimization-guidelines) |
| F12 | Painter particle brushes store emitter and receiver together using PKFX (L417–418) | Confirmed. Emitter and Receiver in one preset, PopcornFX `.pkfx`, collision events emit the Receiver | [S19](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/presets/creating-particles-presets/creating-particles-presets) |
| F13 | World Space Normal shader: chosen in Shader Settings, needs an RGB16 user channel, no height detail (L561–563) | Confirmed. User channel set to RGB16; "does not currently support any Height based effects" | [S24](https://www.artstation.com/marketplace/p/nzx3W/world-space-normal-substance-painter-shader) |
| F14 | Painter lists Unreal packed and Unity metallic export presets (L592) | Outdated wording. "Unreal Engine (Packed)" confirmed; Unity presets are URP and HDRP Standard/Specular | [S65](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/export/output-templates/default-output-templates/default-presets) |
| F15 | AutoBaker scans folders recursively, recognizes naming conventions, exports beside inputs (L532–533) | Confirmed as vendor claims | [S25](https://www.artstation.com/marketplace/p/WjjrB/autobaker-pro-substance-painter-plugin) |
| F16 | AutoBaker creates temporary projects per pair (L554, G-14) | Unsupported. Not in any excerpt; plausible from "bakes them all one by one" | [S25](https://www.artstation.com/marketplace/p/WjjrB/autobaker-pro-substance-painter-plugin) |
| F17 | Toolbag stores per-group offset and skew corrections (L534) | Unsupported from primary source. Secondary guides and 5.02 notes mention painted skew and offset | [S26](https://docs.marmoset.co/docs/projection-tools/) |
| F18 | NVIDIA Painter connector: usual port 8111 (L620) | Confirmed | [S21](https://docs.omniverse.nvidia.com/connect/latest/substance-3d-painter/manual.html) |
| F19 | The NVIDIA manual "explicitly deprecates live sync" (L620) | Unsupported. Excerpts show the connector limited to Painter 8.3–9.1 and a staff forum note; no deprecation text seen | [S21](https://docs.omniverse.nvidia.com/connect/latest/substance-3d-painter/manual.html), [forum](https://forums.developer.nvidia.com/t/omni-live-functionality/341005) |
| F20 | Animate lip-sync: map twelve visemes to frames, pick the audio layer, correct with Frame Picker (L732–733) | Confirmed. "12 basic types of visemes"; Sensei; Frame Picker for refinement | [S69](https://blog.adobe.com/en/publish/2019/04/02/setting-up-mouth-shapes-using-auto-lip-sync) |
| F21 | Animate camera: layer depth, attach a layer to the camera for a HUD (L789–791) | Confirmed. Also missed: a VirtualCamera API controls the camera at runtime in HTML canvas | [S30](https://helpx.adobe.com/animate/desktop/multimedia-and-video/working-with-camera-in-animate.html) |
| F22 | Texture atlas writes Animation.json, spritemap.json and spritemap.png; separate Unity importer and shader (L845–846) | Confirmed. Importer ships `Effect.shader` | [S31](https://helpx.adobe.com/animate/desktop/exporting-and-publishing/create-sprite-sheet.html) |
| F23 | HTML5 Canvas publishes HTML and JavaScript using CreateJS; JavaScript in Actions (L873–874) | Confirmed | [S33](https://helpx.adobe.com/animate/desktop/platforms/creating-publishing-html5-canvas-document.html) |
| F24 | Animate in maintenance, still available (L33, S09) | Confirmed. Security and bug fixes, no new features, no removal date | [S09](https://helpx.adobe.com/animate/desktop/kb/maintenance-mode.html) |
| F25 | SmartMouth discontinued (L734, S34) | Unsupported. Product history confirmed; no current status page found by search | [Tuts+ review](https://code.tutsplus.com/review-smartmouth-for-flash-makes-lip-syncing-simple--active-9323a) |
| F26 | Swiffy retired (L45, S35) | Confirmed. Shut down 1 July 2016 | [Wikipedia summary](https://en.wikipedia.org/wiki/Google_Swiffy) |

Count: 26 checked. Confirmed 20, unsupported 5 (F2, F16, F17, F19, F25), outdated wording 1 (F14), wrong 0.
None of the unsupported claims carries a verdict alone. F19 changes nothing because T10 is blocked anyway. F16 is
the only evidence for G-14; it stays plausible but should be marked unverified.

Two facts the file missed matter for design:

- F7: Designer's custom tangent space is in-process native code (a DLL). M7's "rewrite" assumption covers it, but
  the file should say the original mechanism is exactly what the spine forbids (no in-process native code).
- F21: Animate's camera is scriptable at runtime in HTML canvas. A6 and A9 interact: a published canvas movie that
  moves the camera by script needs the runtime behaviour of G-08, not only authored keys.

## 3 Design citations checked

### Gaps

| Gap | File cites | Verdict | Evidence |
|---|---|---|---|
| G-01 | Doc §11, M/T/A §4 | Weak as a gap. K §2.6 already requires "a report of losses" (kinds.md:1198). Foreign recompute is outside every chapter by intent | kinds.md:1191–1198; Doc §11 document-api.md:1239–1255 |
| G-02 | E §8.1, K §2.3, SDK §5.5 | Confirmed. E has no `r32uint` raster code and a f32 path; SDK has `Vector` and no `Value`, and infers dependencies | engine.md:914–925; sdk.md:1024; kinds.md:686–690 |
| G-03 | P §6, K §2.6 | Confirmed. K promises atomic group publish; P says "The unit is one file" and caps 100 files | kinds.md:1195,1210; permissions.md:643–652 |
| G-04 | K §2.3, SDK §5.6, T §4 | Partly missed. T §4 already gives the brush sample "UV, world position, normal, tangent frame, triangle" | apps/texturecraft.md:212; kinds.md:714,742–749 |
| G-05 | M/A §2, C §9, K §3.2 | Confirmed and stronger. `inference@1` first hosts are EC, FC, PC, LC, WC; MC and TC list none | kinds.md:1854; compute.md:1020–1023 |
| G-06 | P §9 | Confirmed as the rule, so not a gap in this phase | permissions.md:833 |
| G-07 | C §§5–6, K §2.13, Save §4 | Confirmed. `CraftSurface` has world, normal, UV, tint, instance only; Save row covers raster derivation only | compute.md:601; persistence.md:563 |
| G-08 | A §4, K §§2.6, 2.11, Save §6 | Weak. A §4 already plans portable action export; nothing forbids an exporter writing JavaScript bytes | apps/anicraft.md:240–244; kinds.md:1195 |
| G-09 | C §3, K §§2.3, 3.2 | Confirmed for nesting: the plan `Op` is `Host`, `Shader` or `Kernel` only, so `nest@1` has no wire form | compute.md:239; kinds.md:1855 |
| G-10 | C §§3–5, 10 | Confirmed. 256 MiB per placement step and a 256 MiB MC graph cache; one 8K u32 label plane is 256 MiB | compute.md:619,1063; apps/materialcraft.md:269 |
| G-11 | Doc §7.9, M/T §4 | Confirmed. Doc §7.9 has mesh reads and instance edits, no basis or correction-plane edit | document-api.md:927–935 |
| G-12 | A §§3–4, Doc §7.9 | Confirmed. A §3: "scene exposes the 2D camera and transforms only" | apps/anicraft.md:123 |
| G-13 | A §§3, 6 | Confirmed. A §4 saves `SampledEase` only | apps/anicraft.md:185–186 |
| G-14 | Doc §12, P §§4, 6 | Confirmed. Doc §12 batches run against captured documents; no create-and-dispose of a project | document-api.md:1272–1275 |
| G-15 | K §2.6, A §4 | Confirmed and sharper: an exporter's input "is one of" frames, samples, projection or snapshot | kinds.md:1191 |
| G-16 | P §4, U §§6, 9 | Confirmed as refusals | permissions.md:363 onwards |

### "Our design provides this" claims

| # | File claim (line) | Cited | Verdict | What the chapter says (file:line) |
|---|---|---|---|---|
| P1 | Multiple material outputs are core (L96–97) | K §2.3 | Confirmed | "`outputs@1` is core here" kinds.md:695 |
| P2 | Graph components merges borders, reserves zero, minimum global index plus one (L123–124) | C §4 | Confirmed | `components` with XY wrap and ordered border merge, "Reserve label zero … one plus its root index" compute.md:405,422 |
| P3 | `nest@1` on `material.node`, depth four (L155) | K §3.2 | Confirmed as an extension; weak as execution | depth ≤ 4 kinds.md:1855; no plan op compute.md:239 |
| P4 | A fixed `material.node` can apply a packaged Shader or tiled Kernel with bounded offsets (L179–180) | C §§3, 5 | Confirmed | footprints checked per invocation compute.md:577–583 |
| P5 | Reject undeclared reads even if the texel is resident (L183–184) | C §§3, 5 | Confirmed | "A larger resident tile must never mask an undeclared sample" compute.md:580 |
| P6 | P §9 refuses accounts and network now; broker defaults to 2 MiB decoded replies (L210–211) | P §9 | Confirmed | permissions.md:833, 881–883 |
| P7 | Learned mode needs `inference@1` on the job and a licensed `asset.model` (L236) | K §§2.10, 2.13 | Confirmed, but MC is not a listed host | job extension list kinds.md:1544; first hosts kinds.md:1854 |
| P8 | Graph ray queries and host acceleration for a bake job (L262) | C §§4, 9 | Confirmed | `ray_cast` (CPU only) compute.md:413; `bvh`, `raycast` session services compute.md:1006 |
| P9 | `batch@1` on `job` for headless runs (L288) | K §3.2 | Confirmed | kinds.md:1873 row for `batch@1` |
| P10 | M §4 limits portable material v3 to representable graphs (L293) | M §4 | Confirmed | apps/materialcraft.md:298 |
| P11 | MaterialX export through `io.exporter` and `ui.page` in Export Outputs (L315) | M §2 | Confirmed | "Export Outputs profile" apps/materialcraft.md:67 |
| P12 | A paired service needs `local-service`; licence traffic needs `network`; both prohibited (L349–350) | P §§2, 9 | Confirmed | permissions.md:187–192, 833 |
| P13 | `asset.brush` and `asset.pattern` for tips; host handles size, pressure and compositing (L372–374) | K §2.13, T §4 | Confirmed | kinds.md:1783–1784; apps/texturecraft.md:203–204 |
| P14 | `paint.brush` with built-in stroke stage and Kernel dab stage; pitch residual across batches (L399–400) | D17, K §2.3 | Confirmed | kinds.md:711–722 |
| P15 | `tool.pointer` with `view3d@1` edits a path, needs R/W (L400–401) | K §§2.9, 3.2 | Confirmed | kinds.md:1504–1510, 1877 |
| P16 | `canvas-read@1` grants private tiles and supplies no geometric collision queries (L430–431) | K §3.2 | Confirmed | kinds.md:1866 |
| P17 | Host keeps ordered scratch and particle caps (L433) | T §4 | Confirmed | "Keep the particle state in host-owned stroke scratch" apps/texturecraft.md:229–230 |
| P18 | `asset.preset` on the smart material or mask shelf, `asset.snippet` for subtrees (L458–459) | T §2 | Confirmed | apps/texturecraft.md:41, 49 |
| P19 | `mesh-maps@1` for bake inputs on `material.node` (L487) | K §3.2 | Confirmed | kinds.md:1865 |
| P20 | A shader reading ten images exceeds the default eight sampled views (L482–483) | C §5 | Confirmed | compute.md:617 |
| P21 | P §6 folder grant: depth zero, recursion to eight, 1,000 entries (L549–550) | P §6 | Confirmed | permissions.md:633–636 |
| P22 | C §5 gives world point, normal, UV, tint and instance; specifies inverse transpose (L574–575) | C §5 | Confirmed, and missed that it is a `draw@1` stage | compute.md:478, 601–602 |
| P23 | 105-file request exceeds P §6 (L607) | P §6 | Confirmed | "at most 100 files" permissions.md:644 |
| P24 | `transfer` carries one typed value between Craft apps only (L634) | P §2, Doc §11 | Confirmed | permissions.md:202–212; document-api.md:1239 |
| P25 | Hook reply: bounded ordered go-to, play, stop, variable; drop after seek (L885–886) | D19, K §2.11 | Confirmed | kinds.md:1566–1571 |
| P26 | A §4 forbids embedding installed modules (L889) | A §4 | Confirmed | apps/anicraft.md:244 |
| P27 | A §2 lists bitmap and sound `io.codec` slots only (L913–914) | A §2 | Confirmed | apps/anicraft.md:57 |
| P28 | Host lip-sync and analysis commands (L744) | A §3 | Confirmed | `sound.lip_sync`, `sound.analyse` apps/anicraft.md:150–151 |
| P29 | A §4 example: frames 1 and 2 at parent frame 9 (L1114–1115) | A §4 | Confirmed | apps/anicraft.md:175–176 |
| P30 | T §4 maps UV (1.5, −0.5) to 1012; 64² sparse blocks (L1112–1113) | T §4 | Confirmed | apps/texturecraft.md:173,178 |
| P31 | 64 MiB span and 128 MiB Processor instance (L1097) | E §§8, 10, P §13 | Confirmed | engine.md:967,1180 |
| P32 | 268,435,456 requested input texels per step (L1103) | C §3 | Confirmed | compute.md:303 |
| P33 | P §2 caps one decoded transfer at 64 MiB (L1079) | P §2 | Confirmed | permissions.md:209 |
| P34 | P §9 ten requests per minute per entry (L1082) | P §9 | Confirmed | permissions.md:881 |
| P35 | M6 model limits: rank 4, 128 MiB weights, 64 MiB per tensor, 256 MiB live (L1074–1075) | C §9 | Confirmed | compute.md:1020–1023 |
| P36 | M8 and T7 progress every 500 ms (L1077) | P §13 | Wrong citation, right number | The 500 ms is K §1.7 class O, kinds.md:213, not P §13 |
| P37 | "D23, D54 versus T §8 and Save §4" (L1155) | T §8 | Wrong citation | T §8 is reference plugins; T has no surface section. The real tension is K §2.13 vs Save §4 |
| P38 | Learned mode: "M §2 offers a mesh chooser" (L237) | M §2 | Confirmed, and a missed contradiction | `asset.model` bound to "3D model chooser" apps/materialcraft.md:49 |

Count: 38 provisions opened (16 gaps, 38 claims; G and P rows overlap in five places). Wrong citations: 2 (P36,
P37). Weak: 3 (G-01, G-08, P3). Missed provisions that change a reading: 4 (G-04 via T §4, P7 hosts, P22
`draw@1`, P38 `asset.model`).

## 4 Verdicts retested

### Attempts to break Buildable and Buildable-with-loss verdicts

| Case | File verdict | Attempt | Result |
|---|---|---|---|
| M1 Dete | Buildable | Eight-input mix plus mask in one shader exceeds eight views (C §5) | Not broken: Graph blends are host kernels without the view cap; the file already splits passes |
| M2 Flood Fill | With loss | Chain of five nodes passing labels between plugin nodes; M §4 withholds Label sockets | Holds as with loss. An f32 data plane carries exact IDs below 2²⁴ only, so 4K works, 8K does not |
| M3 Instances | Buildable | Plugin child inside a plan via `nest@1` has no plan op (C §3) | Holds for native instances, which is the defining workflow; the plugin-child variant is uncontracted |
| M4 Pixel Processor | With loss | — | Holds. C §3 bans arbitrary shader source in a plan (compute.md:224) |
| M6 Sampler | With loss | Is the learned route the defining outcome? | Holds. B2M is a real second algorithm in the product (F6) |
| M7 Tangent baker | With loss | The original is an in-process DLL (F7) | Holds as a rewrite; note the mechanism |
| M8 Automation | With loss | — | Holds |
| M9 MaterialX | Buildable | Loose `.mtlx` plus textures is a group; P §6 publishes per file | Holds. A few files fit under 100 and the file offers an archive |
| T1 Stamps | Buildable | — | Not broken |
| T2 Stitch | With loss | — | Holds; the loss is smaller than stated because T §4 already carries surface hits |
| T4 Smart materials | Buildable | — | Not broken |
| T5 Aren | Buildable | Tri-planar needs position and normal maps | Not broken: `mesh-maps@1` lists both |
| T6 Painterly | Buildable | — | Not broken |
| T7 AutoBaker | With loss | — | Holds |
| T9 Folder Exporter | With loss | — | Holds |
| A1 Rigs | Buildable | KineFlex works through modifier gestures on the native selection drag; ours is a separate tool | Not broken: a named tool is an acceptable equivalent for author-time posing |
| A2 Tween Manager | With loss | — | Holds |
| A3 Commands | Buildable | — | Not broken |
| A4 Lip-sync | Buildable | Relies on host commands, not plugin inference | Not broken; it is a host feature wrapped by a job |
| A5 Library | Buildable | — | Not broken (Doc §11 single write destination is enough) |
| A6 Camera | With loss | Runtime VirtualCamera scripting (F21) | Holds; the runtime part belongs with A9 |
| A7 Sprite sheet | Buildable | — | Not broken |
| A8 Atlas | With loss | — | Holds |
| A10 Video | With loss | `io.exporter` takes frames or samples, not both (kinds.md:1191) | Holds; this strengthens G-15 |

I could not break any Buildable verdict.

### Attempts to rescue Blocked verdicts

| Case | Rescue route | Result |
|---|---|---|
| M5 Assets service | None without `network` and accounts (P §9) | Stays Blocked |
| M10 Unreal and live link | Runtime regeneration needs a foreign runtime; live link needs `local-service` | Stays Blocked |
| T3 Particle brush | A `tool.pointer` with `view3d@1` (TC offers it, kinds.md:1877) reads the mesh through Doc §7.9 (document-api.md:929), builds a BVH and casts rays through session `cx.services()` (compute.md:990, 1006), simulates particles at a fixed step in session code and writes hits with `tx.image().paint` (document-api.md:723) as one drag, one undo | Rescued to **Buildable with loss**. Loss: not a brush preset on the brush shelf, Tool budgets (64 MiB, 100 ms per turn), no host dab replay, live preview only through staged edits |
| T8 World Space Normal shader | `surface` has no painted-channel input and no lights; a data-only shader takes "no external media" (compute.md:817) | Stays Blocked |
| T10 NVIDIA live sync | Same as M10 | Stays Blocked |
| A9 HTML5 Canvas | An `io.exporter` writes bytes (kinds.md:1195); A §4 already plans export of portable actions after validation (apps/anicraft.md:242–243); A §8 counts AC098 at L2 (apps/anicraft.md:389). An exporter can emit HTML, a player script and the typed action list. "A linear movie cannot implement a click" (file L895) does not apply: the output is not a linear movie | Rescued to **Buildable with loss**. Loss: arbitrary user JavaScript cannot be authored through `actions.set` (typed targets only, apps/anicraft.md:145) or run in Test Movie; event parity is untested |

### Corrected verdict table

| App | Buildable | With loss | Blocked | Changed |
|---|---:|---:|---:|---|
| MaterialCraft (M1–M10) | 3 | 5 | 2 | none |
| TextureCraft (T1–T10) | 4 | 4 | 2 | T3 Blocked → With loss |
| AniCraft (A1–A10) | 5 | 5 | 0 | A9 Blocked → With loss |
| Total | 12 | 14 | 4 | 2 changed |

Changes by direction: Blocked → With loss 2. With loss → Buildable 0. Buildable → With loss 0. Any → Blocked 0.

In §4 of the file, the AC098 row ("A9 interactive publication", Blocked) moves to With loss with gaps 08 and 15.
TC072–073 and TC076–078 rows stay as rated.

## 5 Gaps: confirmed, corrected, rejected, added

### Review of each ranked gap

| Gap | Real? | Precise? | Smallest change? | Conflict with a decision or spine rule | Owner decision | Outcome |
|---|---|---|---|---|---|---|
| G-01 artifact profiles | Partly. Foreign recompute is out of scope; the loss report exists | No: bundles four products' runtimes into one item | No: K §2.6 "report of losses" plus a named receiver profile in that report is enough | None | No | Rejected as a design gap; keep as a declared loss |
| G-03 group publication | Yes | Yes | Yes, with one correction: the conflict is K §2.6 vs P §6, not D21 and D26 | D26 is about document vs files and does not decide group atomicity | Yes (file cap) | Confirmed, re-ranked first |
| G-06 accounts, live sessions | Real need, deliberate refusal | Yes | n/a | Rule 16 and P §9: "no network until a later phase" | Yes, later phase | Rejected for this phase; park in the network-phase list |
| G-15 export snapshot | Yes | Sharpened: K §2.6 input is "one of" | Yes: allow frames plus samples at one revision; add an evaluated 2D hierarchy stream as a separate item | Extends D21's input list | Yes | Confirmed, split |
| G-04 brush | Yes | Partly: misses T §4 | No: half of it is alignment | D17 is the authority; SDK §5.6 departs from it | Split | Corrected, split into alignment and collision |
| G-02 typed sockets | Yes | Yes | Yes | D22 and D54 already decide it | No: alignment only | Confirmed; owner flag removed |
| G-10 whole-image at 8K | Yes | Yes | Partly: C §4 already requires per-operation byte bounds (compute.md:319) | None | Yes (8K whole-image budgets are a product call) | Confirmed, narrowed |
| G-08 interactive export | Real need | No: assumes a rule against executable output that no chapter states | No | Spine "opening runs nothing" binds our app, not a browser that opens the export | Yes | Corrected |
| G-11 tangent basis | Yes | Yes | Yes | None | No, low priority | Confirmed |
| G-14 per-item projects | Plausible (F16 unsupported) | Yes | Yes | None | Yes | Confirmed, mark evidence unverified |
| G-07 surface shading | Yes | Partly: misses the `draw@1` tie and D54's omission | Yes once those are added | D23 decided the interface; D54 omits it | No | Corrected |
| G-09 nested and editable pixel graphs | Yes for nesting; niche for editable functions | Mixed two things | Split | None | Nesting no; editable functions yes | Split |
| G-05 learned models | Yes | Misses that MC and TC are not `inference@1` hosts and the `asset.model` name clash | Yes | K §2.13 meaning vs M §2, T §2 slots | Yes | Corrected |
| G-12 camera attachment | Yes | Yes | Yes | None | No | Confirmed |
| G-13 curve sources | Yes | Yes | Yes | None | No | Confirmed |
| G-16 refusals | Not a gap | — | — | — | No | Rejected as a gap |

### Gaps the file missed

- **X1 · `asset.model` means two things.** K §2.13 defines it as "A model file for the host inference service"
  (kinds.md:1794). M §2 binds it to "3D model chooser" (apps/materialcraft.md:49) and T §2 to "Project mesh selector"
  (apps/texturecraft.md:48). A mesh asset installed as `asset.model` would fail K's tensor-schema validation, or a
  weights file would land in a mesh chooser. This blocks any mesh pack for MC and TC and confuses M6.
- **X2 · The `surface` stage needs `draw@1`, which TC does not offer.** C §5 lists `craft_surface` as "Mesh fragment
  in a planned draw · `draw@1`" (compute.md:478). K §3.2 gives `draw@1` to `raster.effect` and `raster.generator`
  with EC as first host (kinds.md:1853). C §6 says the viewport "supplies its own draw" (compute.md:809). A binder
  following C §5 literally would refuse every `surface` asset in TC's viewport (apps/texturecraft.md:47).
- **X3 · A Processor brush cannot reach the mesh.** `paint.brush` has no plan and no host calls (kinds.md:264–265),
  and `ray_cast` is a plan node. So secondary particle hits cannot be computed inside the brush even with T §4's
  first-hit data. This is the real core of the T3 block, and the reason the rescue goes through a tool.
- **X4 · `nest@1` has no wire form.** The plan `Op` enum is `Host | Shader | Kernel` (compute.md:239). Every
  `nest@1` host (EC, FC, PC, SC, LP, MC) is affected, not only M3.
- **X5 · A §5 still uses the `overlay` wording.** "Run an attached processor's `overlay` in the session"
  (apps/anicraft.md:257) versus D42's `interact@1`. The file noted this in passing; it is an alignment item.

### The gap list I stand behind

| Rank · id | Statement | Products blocked or reduced | Proposed change | Owning chapter | Size | Owner |
|---|---|---|---|---|---|---|
| 1 · G-MTA-03 | Exporter group publication is promised atomic in K §2.6 but P §6 publishes one file at a time and caps at 100 | M8, M9, T7, T9, A7, A8, A10 | P §6: an `io.exporter` sink publishes a group by fresh-directory promotion or one archive, with one receipt; a per-file outcome only where the slot says so. Decide the file cap for a group | permissions.md §6, kinds.md §2.6 | M | Yes |
| 2 · G-MTA-02 | Label, spline, mesh and typed value sockets differ across K §2.3, SDK §5.5, E §8.1, M §4 and T §4 | M2, M7, MC006–010, MC058, MC065–066, TC099 | E §8.1: add `r32uint` and the f64 path layout of D22/D54. SDK §5.5: `Vector2`, `Vector3`, `Value` and declared per-output dependency sets. Then drop "withhold" in M §4 and T §4 | engine.md §8.1, sdk.md §5.5 | M | No |
| 3 · G-MTA-04a | The SDK brush departs from D17 and K §2.3, and K's sample lacks T §4's surface fields | T2, TC071, TC076–078 | SDK §5.6: optional pressure, rotation, per-stage state, fixed steps, End and Cancel, barrier per step, no meaning for an empty dab batch. K §2.3: add UV, world point, normal, tangent frame, triangle and miss flags from T §4 | sdk.md §5.6, kinds.md §2.3 | S | No |
| 4 · G-MTA-15 | An exporter takes frames or samples, never both at one revision, and has no evaluated 2D hierarchy stream | A8, A10, AC087, AC092 | K §2.6: allow rendered frames plus rendered samples from one frozen revision with explicit flush order. A §4: offer an evaluated part stream (transform, clip, mask, tint per frame) | kinds.md §2.6, apps/anicraft.md §4 | M | Yes |
| 5 · G-MTA-07 | The `surface` interface has no painted-channel or light inputs, is tied to `draw@1`, is absent from D54 and has no fallback row | T8, TC029, TC097 | C §5: make `craft_surface` the core stage of a viewport slot that supplies its own draw; add typed material-channel samplers, a light list and view. D54: add `surface`. Save §4: a `surface` row (stock shading, badge, block final viewport captures) | compute.md §5, persistence.md §4, decisions.md D54 | M | No |
| 6 · G-MTA-10 | Whole-image label and gather operations at 8K exceed the 256 MiB per-step and graph-cache budgets | M2, M4 at 8K | Owner sets whether 8K whole-image operations are required. If yes, C §4: banded `components` with an external equivalence table and a measured peak; otherwise refuse at admission with a named reason | compute.md §§4, 10 | L | Yes |
| 7 · G-MTA-08 | Whether an exporter may publish executable web content is undecided, and portable actions lack parity tests | A9, AC089–091, AC062 | Owner decides if an `io.exporter` may write script bytes. If yes, A §4: a closed action vocabulary with an ordered event-trace test against a reference player. Arbitrary JavaScript stays inert | apps/anicraft.md §4, kinds.md §2.6 | M | Yes |
| 8 · X1 | `asset.model` names both an inference model and a mesh | M6, MC and TC mesh packs | Keep `asset.model` for inference. Move M §2 and T §2 mesh choosers to `io.importer` or a mesh profile of `asset.template` | apps/materialcraft.md §2, apps/texturecraft.md §2, kinds.md §2.13 | S | No |
| 9 · G-MTA-09a | `nest@1` has no plan op, so no host can run a nested entry | M3 plugin children; nest users in EC, FC, PC, SC, LP | C §3: add `Op::Entry(placement, pin)` expanded before admission, charged per occurrence, depth ≤ 4 | compute.md §3 | S | No |
| 10 · G-MTA-04b | A brush cannot query the mesh between steps, so secondary hits are impossible inside a brush | T3, TC072–073 | K §2.3: an optional `surface-query@1` on `paint.brush` where the host answers bounded ray requests between fixed steps. Until then the tool route of §4 applies | kinds.md §§2.3, 3.2 | L | Yes |
| 11 · G-MTA-05 | MC and TC are not `inference@1` hosts; C §9's tensor limits exclude full-resolution 4K images | M6 learned mode, optional A4 | Add MC to `inference@1` hosts on `job`; state tiling halos; test a small licensed fixture | kinds.md §3.2, apps/materialcraft.md §2 | M | Yes |
| 12 · G-MTA-14 | A batch cannot create and dispose a private project per item | M8, T7, TC009 | Doc §12: a host-made disposable item snapshot from reviewed handles, returning maps and a receipt | document-api.md §12 | M | Yes |
| 13 · G-MTA-11 | No typed edit to replace a tangent basis or adopt painted ray corrections | M7, T7 | Doc §7.9: versioned corner bases and correction planes keyed by topology and UV revision | document-api.md §7.9 | M | No |
| 14 · G-MTA-12 | No camera-relative attachment or depth-track edit | A6 | A §3: typed attach and depth edits with defined evaluation order | apps/anicraft.md §3 | M | No |
| 15 · G-MTA-13 | Sampled eases lose editable handles after native timing edits | A2, AC045, AC075, AC081 | A §6: optional typed control points with the source span; invalidate on conflict | apps/anicraft.md §6 | S | No |
| 16 · G-MTA-09b | A plugin node cannot host a user-editable per-pixel function | M4 custom variant | Defer; the host's own Pixel Processor (M §4) covers the workflow | apps/materialcraft.md §4 | L | Yes, low priority |

Rejected: G-01 (covered by K §2.6 loss reports), G-06 (the P §9 rule, park for the network phase), G-16 (refusals,
not gaps). Merged: G-04 split into 04a and 04b; G-09 split into 09a and 09b; X2 merged into G-07; X3 merged into
G-04b; X4 is G-09a; X5 goes to the alignment list in §6.

## 6 Confirmed contradictions between chapters

| # | Files and sections | One says | The other says | Reported by the file |
|---|---|---|---|---|
| C1 | sdk.md §5.5 vs kinds.md §2.3 and D22 | `Socket` is `Grey, Colour, Vector, Label, Spline, Mesh`; "The host works out which inputs each output depends on" (sdk.md:1024) | Vector2, Vector3 and Value sockets; "Each output declares its dependency set" (kinds.md:686–690) | Yes |
| C2 | sdk.md §5.6 vs kinds.md §2.3 and D17 | `pressure: f32`; one shared `Stroke` state; `dabs` takes samples; empty dabs mean the host engine; `TooLarge` ends the stroke; canvas seen "before the current batch" (sdk.md:1047, 1056, 1091–1093) | `pressure: Option<f32>`, rotation; a state per stage; `FixedSteps`; End or Cancel; read after a barrier each step (kinds.md:714–749) | Yes |
| C3 | engine.md §8.1 vs D22 and D54 | Path is "verb bytes, then f32 point pairs"; no `r32uint` raster code (engine.md:914–922) | f64 cubic path segments (D22, D54, kinds.md:321); `r32uint` labels (compute.md:69, kinds.md:688). decisions.md marks engine.md "Done in the engine alignment pass" | Yes |
| C4 | kinds.md §2.1 and §3.2 vs D39 | "Core profile (D34): full-screen fragment and compute passes" (kinds.md:291); `gpu-compute@1` adds storage "beyond the core compute passes" (kinds.md:1852) | D39: core is fragment only; compute is `gpu-compute@1`; compute.md:452 agrees with D39 | Yes |
| C5 | kinds.md §4 row 33 vs kinds.md §3.2 | A baker of `job`, `ui.page` and `io.exporter` uses `gpu-compute@1` (kinds.md:1940) | `gpu-compute@1` applies to raster kinds, `mesh.effect` and `material.node` only (kinds.md:1852) | Yes |
| C6 | kinds.md §2.6 vs permissions.md §6 | "a file group the host moves into place on success"; "Host: atomic publish of the group" (kinds.md:1195, 1210) | "The unit is one file"; at most 100 files per batch (permissions.md:643–652). M §4 (apps/materialcraft.md:296) and T §4 (apps/texturecraft.md:349) add atomic promotion or a journal | Yes, but labelled "D21 and D26 versus K §2.6"; D26 does not decide group atomicity |
| C7 | apps/materialcraft.md §4 and apps/texturecraft.md §4 vs kinds.md §2.3 and D22 | "Keep exact labels inside a host graph … Withhold entries needing direct typed sockets" (apps/materialcraft.md:199); "Use grey or RGBA f32 for `material.node`" (apps/texturecraft.md:198) | Label, Spline and Mesh sockets are part of `material.node@1` (kinds.md:686–690) | Yes |
| C8 | kinds.md §2.13 vs apps/materialcraft.md §2 and apps/texturecraft.md §2 | `asset.model` is "A model file for the host inference service" (kinds.md:1794) | "3D model chooser" (apps/materialcraft.md:49); "Project mesh selector" (apps/texturecraft.md:48) | No |
| C9 | persistence.md §4 vs kinds.md §2.13 | `asset.shader` "Uses its derived raster kind and that kind's fallback" (persistence.md:563) | A `surface` shader derives no raster kind and is saved as data (kinds.md:1790) | Yes |
| C10 | compute.md §5 vs compute.md §6, kinds.md §2.13 and apps/texturecraft.md §2 | `craft_surface` is a `draw@1` stage (compute.md:478); `draw@1` first host EC (kinds.md:1853) | A viewport "supplies its own draw and binds only `craft_surface`" (compute.md:809); TC offers a viewport material slot (apps/texturecraft.md:47) | No |
| C11 | decisions.md D54 vs D23 and kinds.md §2.13 | `asset.shader` functions are `effect`, `generate`, `transition` | D23 and K §2.13 give `asset.shader` a `surface` interface | Yes |
| C12 | apps/anicraft.md §5 vs D42 | "Run an attached processor's `overlay` in the session" (apps/anicraft.md:257) | D42: processor on-canvas code is `interact@1` | Yes, in passing |
| C13 | kinds.md §2.3 vs compute.md §8 | Conformance: "Wrap seam test (opposite edges match)" (kinds.md:702) | "Test a seam against an unclipped repeated evaluation. First and last pixel centres are one sample apart" (compute.md:967–968) | Yes |
| C14 | kinds.md §2.3 vs apps/texturecraft.md §4 | `Sample` has time, position, pressure, tilt, rotation, speed only (kinds.md:742–749) | The brush sample includes UV, world position, normal, tangent frame, triangle and symmetry lineage (apps/texturecraft.md:212) | No |

Not confirmed: "A §8 versus A §4" (file L1166). A §8 counting AC098 at L2 with a portable action bundle is an
optimistic count, not a contradiction; A §4 plans that export. "K §2.11 records no saved hook state while A §6 saves
player bindings" is not a contradiction: a binding record on an exposure is document data, not hook state.

## 7 Sources

All read on 12 December 2026 through search-result excerpts of the pages named. No page was installed, downloaded
or tested. No SDK header, sample code or GPL source was opened.

| Key | Page |
|---|---|
| S02 | [Dete Node Pack](https://dete.gumroad.com/l/nodepack) |
| S03 | [Flood Fill Node Package](https://nickbeaufait.gumroad.com/l/LkHOd) |
| S09 | [Animate maintenance mode FAQ](https://helpx.adobe.com/animate/desktop/kb/maintenance-mode.html) |
| S13 | [Sampler Image to Material](https://experienceleague.adobe.com/en/docs/substance-3d-sampler/using/filters/tools/image-to-material) |
| S14 | [Substance bakers: tangent space](https://experienceleague.adobe.com/en/docs/substance-3d/bakers/features/tangent-space) |
| S15 | [Designer performance optimization guidelines](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/best-practices/performance-optimization-guidelines) |
| S17 | [Designer MDL and Iray end of life](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/technical-issues/mdl-graph-iray-eol) |
| S19 | [Painter particle presets](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/presets/creating-particles-presets/creating-particles-presets) |
| S21 | [NVIDIA Painter connector manual](https://docs.omniverse.nvidia.com/connect/latest/substance-3d-painter/manual.html) |
| S21b | [NVIDIA forum: live functionality](https://forums.developer.nvidia.com/t/omni-live-functionality/341005) |
| S23 | [Painter Substance 3D Assets window](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/interface/substance-3d-assets) |
| S24 | [World Space Normal shader listing](https://www.artstation.com/marketplace/p/nzx3W/world-space-normal-substance-painter-shader) |
| S25 | [AutoBaker Pro listing](https://www.artstation.com/marketplace/p/WjjrB/autobaker-pro-substance-painter-plugin) |
| S26 | [Toolbag projection tools](https://docs.marmoset.co/docs/projection-tools/) |
| S30 | [Animate camera](https://helpx.adobe.com/animate/desktop/multimedia-and-video/working-with-camera-in-animate.html) |
| S31 | [Animate sprite sheets and atlases](https://helpx.adobe.com/animate/desktop/exporting-and-publishing/create-sprite-sheet.html) |
| S33 | [Animate HTML5 Canvas documents](https://helpx.adobe.com/animate/desktop/platforms/creating-publishing-html5-canvas-document.html) |
| S49 | [Designer MaterialX export](https://experienceleague.adobe.com/it/docs/substance-3d-designer/using/substance-graphs/export-materialx) |
| S61 | [Painter custom shaders](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/features/custom-shaders) |
| S65 | [Painter default output templates](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/export/output-templates/default-output-templates/default-presets) |
| S69 | [Animate auto lip-sync blog post](https://blog.adobe.com/en/publish/2019/04/02/setting-up-mouth-shapes-using-auto-lip-sync) |
| — | [Designer sampler nodes](https://experienceleague.adobe.com/en/docs/substance-3d-designer/using/substance-function-graphs/nodes-reference-for-substance-function-graphs/atomic-function-nodes/sampler-nodes) |
| — | [SmartMouth review](https://code.tutsplus.com/review-smartmouth-for-flash-makes-lip-syncing-simple--active-9323a) |
| — | [Google Swiffy summary](https://en.wikipedia.org/wiki/Google_Swiffy) |

Not checked: S01, S04 and S07 (rankings and recommendation threads), S08 and S37–S41 and S67–S68 (EDAPT pages;
search did not surface them), S10–S12, S16, S18, S20, S22, S27–S29, S32, S36, S42–S48, S50–S60, S62–S64, S66, S70–S71.
