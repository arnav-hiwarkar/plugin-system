# Independent check of the Photoshop needs research

12 December 2026 · Review of the design as written · [Research under review](../photo.md)

## 1 Verdict on the research file

1. The dossier is a good map of workflows. Use its build sheets to choose fixtures, and verify each advertised slot.
2. A bounded control draft can name edits. The portable API still lacks a bulk producer-to-edit handoff.
3. PhotoCraft already names staged surfaces and useful recipes. Those are leads for closing the shared contract.
4. The draft overstates the memory penalty of a full document. Only certain routes put whole planes in guest memory.
5. The inference limits are real. The dossier has too little public model evidence to establish fourteen model failures.
6. The designer, active selection and mask-panel preview need separate fixes with different lifetimes.
7. Some product claims are stale or stretch a vendor statement across versions, products or editions.
8. Six teardown rows lose capability on review, and one grouped row has a usable local substitute.
9. Seven reported chapter mismatches survive with the qualifications in §6. The unspecified pixel cap is a gap.
10. These are contract findings from text. App, hardware and image-parity proofs are still due.

## 2 Product facts checked

Each row is one check against a public product page, manual, release note or tutorial. All dates in the last
column are dates read.

| ID | Claim and location in the dossier | Verdict and finding | Primary source and date read |
|---|---|---|---|
| F01 | §2, L62. Nik Collection is currently at version 8. | Outdated. DxO now presents version 9. The teardown can still use version 8 as a reference target. | [DxO release comparison](https://www.dxo.com/en/nik-collection/whats-new/), 2026-12-12 |
| F02 | §3.1, L90–96. Nik has seven tools and supports importing Photoshop masks. | Confirmed. DxO lists the seven tools and shows host mask access. The comparison also confirms polygonal control points and gives several Photoshop return options. | [DxO release comparison](https://www.dxo.com/en/nik-collection/whats-new/), 2026-12-12 |
| F03 | §3.2, L124–126. Filter keeps size, while Automate resizes or crops and creates a layer. | Confirmed. Automate is Photoshop CC only, and the Filter route does not create a new layer automatically. | [Topaz Photoshop guide](https://docs.topazlabs.com/topaz-photo/plugins/photoshop-and-photoshop-elements), 2026-12-12 |
| F04 | §3.2, L126–127. Topaz Photo supports 8- and 16-bit RGB, excluding 32-bit and CMYK. | Confirmed. Topaz gives those general limits and explicitly requires RGB for its Photoshop PSD workflow. | [Topaz supported files](https://docs.topazlabs.com/topaz-photo/supported-cameras), 2026-12-12 |
| F05 | §3.2, L127–128. 6 GB VRAM is a minimum for a discrete GPU. | Confirmed for the listed x86 Windows discrete GPU configurations. Integrated and Mac requirements differ. | [Topaz system requirements](https://docs.topazlabs.com/topaz-photo/system-requirements), 2026-12-12 |
| F06 | §3.2, L128. Local Wonder requires NVIDIA with at least 8 GB VRAM. | Wrong. The current Wonder guide lists AMD as well as NVIDIA for versions 2 through 3.5 on Windows, and Apple silicon with a RAM threshold on Mac. | [Topaz Wonder guide](https://docs.topazlabs.com/topaz-photo/enhancements/wonder), 2026-12-12 |
| F07 | §3.2, L129–130 and §10, L1297–1298. The usable comparison is 32,000 px or 600%, with no confirmed Topaz Photo limit. | Outdated. Topaz publishes 30,000 px for the Photoshop plugin and 32,000 px for the app's general file support. Its Wonder guide scopes the 6× figure to an export route. | [Photoshop plugin limits](https://docs.topazlabs.com/topaz-photo/plugins/photoshop-and-photoshop-elements), [general file limits](https://docs.topazlabs.com/topaz-photo/supported-cameras), [Wonder limits](https://docs.topazlabs.com/topaz-photo/enhancements/wonder), 2026-12-12 |
| F08 | §3.2, L127 and §7, L1158–1159. Topaz's individual models are gigabytes, inferred from a 9 GB folder. | Unsupported. The vendor publishes disk and device requirements. Neither supplies individual ONNX weight size, operator mix or a minimum model working set. The original folder report describes one install. | [Topaz system requirements](https://docs.topazlabs.com/topaz-photo/system-requirements), 2026-12-12 |
| F09 | §3.3, L154–158. Luminar can reopen Smart Filter edits and omits Crop AI in Photoshop. | Confirmed. Skylum describes editable Smart Filter state and explains the unchanged shape and pixel count. | [Skylum Photoshop guide](https://support.skylum.com/about-luminar-for-desktop/luminar-for-desktop-with-other-software/luminar-for-desktop-with-adobe-photoshop), 2026-12-12 |
| F10 | §3.4, L182–184. Portraiture emits a new layer with a separate skin layer mask as a current option. | Unsupported. Imagenomic documents a new layer and a transparency-mask option in the v2 manual. It does not establish the latest version's native layer-mask object. | [Imagenomic Portraiture 2 manual, p. 27](https://www.imagenomic.com/StaticFiles/Portraiture2PluginUsersGuide.pdf#page=27), 2026-12-12 |
| F11 | §3.5, L209–213. Heal fixes blemishes, Dodge & Burn evens highlights and shadows, and 6 GB RAM and 4 GB GPU or an OpenCL CPU are stated. | Confirmed as claims on the vendor's product and requirements page. The 4 GB or Intel CPU condition is for PC. The page gives no graph or weight measurements. | [Retouch4me product and requirements](https://retouch4.me/retouchplugins), 2026-12-12 |
| F12 | §3.6, L232–238. TK9 Multi-Mask can output a channel, selection, adjustment-layer mask or Blend If. | Confirmed. The manual shows saved channel masks and masked adjustment/Blend If output. Update cadence varies by control. | [TK9 manual, output](https://goodlight.us/writing/tk9/TK9-Instructions-Manual.pdf#page=68), [v4 Blend If](https://goodlight.us/writing/tk9/Instructions-Manual-TK9-v4.pdf#page=117), 2026-12-12 |
| F13 | §3.7, L267–269. Lumenzia v11 optimised nearly all major features for 32-bit. | Confirmed. The author calls out alternatives where Photoshop's 32-bit mode behaves differently. | [Greg Benz v11 release tutorial](https://gregbenzphotography.com/luminosity-masking/32-bit-hdr-with-lumenzia-v11/), 2026-12-12 |
| F14 | §3.9, L309–310. ON1 Effects 2026 has AI masks. | Confirmed. The 2026 announcement names depth masks and Super Select AI, and the current product page lists one-click subject/background masks. | [ON1 2026 announcement](https://www.on1.com/press/2265499/), [ON1 Effects FAQ](https://www.on1.com/products/effects/?lang=en), 2026-12-12 |
| F15 | §2, L63 and §3.9, L310–311. Photoshop plugin access always needs MAX. | Wrong as a blanket claim. The FAQ specifies MAX within the Photo RAW editions. ON1 also sells the separate Effects product and describes its Photoshop plugin workflow. | [ON1 Effects FAQ](https://www.on1.com/products/effects/?lang=en), 2026-12-12 |
| F16 | §3.11, L346–350. Beauty Retouch is v5.1 with Photoshop 25.3 as its current floor. | Outdated. The product page sells 6.0 for Photoshop 27.9+. Its overview confirms both Gaussian and median separation and lists AI-assisted tools. | [Beauty Retouch product](https://retouchingacademylab.com/br-uxp/), [6.0 interface guide](https://retouchingacademylab.com/beauty-retouch-overview/), 2026-12-12 |
| F17 | §3.12, L373–376. Shape layers can be vector glyphs, and pixel layers can be colour bitmap glyphs. | Confirmed. The vendor describes separate outputs and says the two glyph types cannot be mixed in one font. Vector shape colour is discarded in Photoshop. | [Fontself shape tutorial](https://help.fontself.com/en/articles/1171871-create-a-vector-font-in-photoshop-step-by-step), [bitmap tutorial](https://help.fontself.com/en/articles/888567-create-a-color-bitmap-font-step-by-step), 2026-12-12 |
| F18 | §3.12, L375–379 and G-PHO-17. Photoshop can use the Fontself font once installed, with session registration suggested for parity. | Confirmed for user installation. The bitmap tutorial instructs system installation and a Photoshop restart when updating an existing font. Session registration is an enhancement. | [Fontself bitmap tutorial](https://help.fontself.com/en/articles/888567-create-a-color-bitmap-font-step-by-step), 2026-12-12 |
| F19 | §3.13, L397–400. Lazy Nezumi offers pulled-string smoothing, pressure curves, and editable perspective rulers. | Confirmed. Its smoothing guide also documents optional catch-up after stopping. The documentation describes host and tablet-mode differences, so avoid inferring universal coverage. | [Lazy Nezumi features](https://lazynezumi.com/home), [rulers](https://lazynezumi.com/rulers), 2026-12-12 |
| F20 | §2, L67 and §3.14, L425–426. ParticleShop is known at 1.2.0 and takes only 8-bit RGB. | Confirmed for colour mode. Corel documents a later 1.5 release, superseding the old listing as a version reference. | [Corel ParticleShop help](https://product.corel.com/help/ParticleShop/540244958/Main/EN/Documentation/ParticleShop-faq.html), 2026-12-12 |
| F21 | §3.14, L424–425. ParticleShop keeps emitting while the pen is held motionless. | Unsupported. Corel describes particle spin, dynamic brush strokes and pressure but gives no stationary scheduling guarantee. | [Corel ParticleShop help](https://product.corel.com/help/ParticleShop/540244958/Main/EN/Documentation/ParticleShop-faq.html), 2026-12-12 |
| F22 | §3.16, L472–474. GuideGuide uses selection bounds, handles midpoints and saves grid templates. | Confirmed. The vendor also documents baseline grids and clearing guides based on selection. | [GuideGuide features](https://guideguide.me/), 2026-12-12 |
| F23 | §2, L51–52 and §3.19, L539–541. Photoshop supports AVIF and JPEG XL natively. | Confirmed for current support. Adobe's current format pages support the capability. The original 26.8 release link redirects, so this check does not certify the exact introduction date or every reported mode restriction. | [Adobe format list](https://helpx.adobe.com/in/photoshop/desktop/save-and-export/export-files-to-different-formats/supported-file-formats-in-photoshop.html), [format overview](https://helpx.adobe.com/photoshop/desktop/save-and-export/export-files-to-different-formats/photoshop-file-formats-overview.html), 2026-12-12 |
| F24 | §3.20, L563–565. Exr-IO reads channels as layers or groups and supplies Cryptomatte masks. | Confirmed. Generated selection-mask layers are an import option, and raw layers may be retained. | [Exr-IO technical capabilities](https://www.exr-io.com/features/), 2026-12-12 |
| F25 | §3.20, L564 and L567–568. Exr-IO itself needs a pointer tool that picks an object ID from the source pixels. | Wrong as the required mapping for Exr-IO. The vendor's documented path generates mask layers during import. Auto Layer Mask is a separate helper that uses those layers. | [Exr-IO features](https://www.exr-io.com/features/), [vendor update and companion script](https://www.exr-io.com/exr-io-2-06-update/), 2026-12-12 |
| F26 | §3.21, L587–593. Higgsfield uses a signed-in account and credits, runs on its cloud GPUs and returns editable layers. | Confirmed. The FAQ covers all three. It gives no minimum upload size or guaranteed response time. | [Higgsfield Photoshop FAQ](https://higgsfield.ai/plugins/photoshop), 2026-12-12 |
| F27 | §2, L68 and §3.23, L631–634. remove.bg's sunset is only a competitor's claim, so treat the old panel as a current service. | Outdated for the service. The vendor announces the migration and 1 December date. Its indexed FAQ identifies Photoshop and API as affected, but the answer body did not open in this check. Secondary reporting quotes the Photoshop and self-service API cutoff and says enterprise API contracts continue. | [remove.bg migration FAQ](https://www.remove.bg/faq.md), [secondary account quoting the FAQ](https://listingrvaai.com/blog/remove-bg-alternatives-marketplace-white-background), 2026-12-12 |
| F28 | §3.24, L655–657. Photoshop Actions can pause for settings and choose other actions by condition. | Confirmed for Photoshop's action feature. This does not establish which individual MCP Actions packs use it. | [Adobe modal controls](https://helpx.adobe.com/photoshop/desktop/automate-tasks/create-record-actions/change-settings-when-playing-an-action.html), [Adobe conditional actions](https://helpx.adobe.com/photoshop/using/conditional-actions-creative-cloud.html), 2026-12-12 |
| F29 | §3.25, L677–680. Filter Forge has an editable node graph, about 14,000 filters, and seamless PBR textures. | Confirmed. The vendor lists 14,186 entries at the time of reading and names albedo, roughness and normal among its outputs. | [Filter Forge product page](https://www.filterforge.com/), 2026-12-12 |
| F30 | §3.26, L704. Dehancer on Windows requires a GPU. | Confirmed. The vendor lists NVIDIA or AMD and requires OpenCL compatibility on Windows. Its Windows page does not settle the Mac or CUDA claims. | [Dehancer Windows requirements](https://blog.dehancer.com/system-requirements/adobe-photoshop-lightroom-classic-capture-one-affinity-plugin-for-windows/), 2026-12-12 |
| F31 | §3.27, L725–727. Helicon Focus takes Photoshop layer stacks and returns a new Photoshop document or layer. | Unsupported as a direct Photoshop round trip. The manual documents aligned PNG or TIFF exports for Photoshop and a Lightroom Classic round trip. It confirms an optional depth-map export. | [Helicon Focus 9 manual, p. 19](https://www.heliconsoft.com/focus/help9/english/HeliconFocus.pdf#page=19), [integration manual](https://www.heliconsoft.com/focus/help9/english/HeliconFocus.html), 2026-12-12 |
| F32 | §3.28, L748–751. DxO ViewPoint launches from Filter and corrects perspective and geometry. | Confirmed. The current product page gives the Photoshop path and geometry features. It does not establish that the plugin receives all lens EXIF through that path. | [DxO ViewPoint 6](https://www.dxo.com/en/dxo-viewpoint/), 2026-12-12 |
| F33 | §2, L56–57. Adobe's on-device Remove model is about 5 GB. | Unsupported for the size. Adobe documents a downloadable device model and lists device requirements. The cited release and hardware pages give no 5 GB package size. | [Adobe release notes](https://helpx.adobe.com/sk/photoshop/desktop/whats-new/photoshop-on-desktop-release-notes.html), [Adobe Remove requirements](https://helpx.adobe.com/photoshop/desktop/repair-retouch/remove-objects-fill-space/remove-tool-minimum-and-recommended-hardware-requirements.html), 2026-12-12 |
| F34 | §4, L800. Retouch4me Frequency Separation is local AI covered by the Heal and Dodge & Burn teardown. | Wrong as a workflow classification. Retouch4me documents a separate manual frequency tool with five blur algorithms and editable two- or three-band output. There is no basis for requiring the inference service for the documented workflow. | [Retouch4me Frequency Separation](https://retouch4.me/frequencyseparation), [plugin product page](https://retouch4.me/products/retouch-plugins/116), 2026-12-12 |
| F35 | §3.5, L209–213. The Retouch4me panel can launch retouching and saves results as separate layers. | Confirmed for the panel workflow. The vendor says the panel has both local and cloud options. It explicitly excludes Frequency Separation from that panel. | [Retouch4me Photoshop Panel](https://retouch4.me/products/retouch-plugins/300?lng=en), 2026-12-12 |

Totals are 22 confirmed, 4 wrong, 5 unsupported and 4 outdated. F20 counts under confirmed for the mode
claim. The later version is a correction to the dossier's source coverage.

## 3 Design citations checked

Line numbers refer to `docs/system/`. Each row records the text that supports its rating. A confirmed
contract can still need a specific app offer. §5 gives a line-cited check for every ranked gap.

| ID | Capability claimed and location in the dossier | Rating | Chapter evidence and scope |
|---|---|---|---|
| D01 | §3.1, L107. Destructive and smart filters use `raster.effect`. | Confirmed | `kinds.md` §2.2 L412–419, “PC Filter menu, Smart Filters, plugin adjustment layer” and “requested pixel grid.” |
| D02 | §3.1, L108 and §3.9, L315. Stack other entries with `nest@1`. | Confirmed | `kinds.md` §3.2 L1855, “depth ≤ 4” and “children keep their own parameters, state and fallback.” This does not attach a mask raster to each child. |
| D03 | §3.1, L108, §3.28, L760. Canvas control points and lines. | Confirmed | `kinds.md` §3.2 L1851, “Session-side overlay and drag code for the placement,” with PC as a host. This is the main canvas contract. |
| D04 | §3.1, L109. CBOR point-list parameter at 256 KiB. | Confirmed | `ui.md` §2.2 L208, “CBOR ≤ 256 KiB.” That parameter needs its own editor and has other record limits. |
| D05 | §3.1, L109–110. Host nodes for colour and spatial weighting. | Confirmed | `compute.md` §4 L353, L377, L382, “hue arc,” “equal grids or scalar broadcast” and “local linear prediction.” Vendor U Point equivalence remains an author job. |
| D06 | §3.1, L113. Placement preview with compare split and preview-scoped point tools. | Confirmed | `ui.md` §3.5 L473 gives “before/after split”; `kinds.md` §2.8 L1448–1449 extends “canvas tools scoped to those widgets” to `Preview` in a workspace. The missing contract is binding to the filter editor's draft. |
| D07 | §3.1, L114. Saved filter raster and final-output gate. | Confirmed | `persistence.md` §4 L502–507, “Matching saved raster if present, else input, with effect badge” and “Rendition or block.” |
| D08 | §3.2, L139–142. Session host inference with packaged model, or native. | Weak | `kinds.md` §3.2 L1854 names raster kinds, text providers and jobs. `native.md` §6 L548–563 says “helper receives no adapter handle” and direct GPU is off. A job may infer and a native entry may describe host work. Native vendor GPU code and direct command inference have no offer. |
| D09 | §3.2, L143. Upscale to a new layer/document geometry. | Weak | `document-api.md` §7.3 L720 gives “`init: ImageLayerInit`”; `apps/photocraft.md` §3 L139 and L195 give `image.imageSize` and `resize`. Neither defines inserting the full inference output via its result handle. |
| D10 | §3.3, L170 and §3.8, L300. User overlays use `FileRef`. | Confirmed | `ui.md` §2.2 L205, “broker handle record, never a path”; `compute.md` §9 L1001 and L1011, “`decode_image(blob, page, rect)`” and “authorized immutable sources or package assets.” Still requires a valid grant at evaluation. |
| D11 | §3.3, L169 and §3.4, L194. Raster coverage output beside or instead of colour. | Confirmed | `kinds.md` §2.2 L416–419, “may make `coverage` its only output”; D11 and D46 in `decisions.md` L19 and L54. This is routing to another placement, with no edit sink in that contract. |
| D12 | §3.4, L196. Generated colour eyedropper on the preview. | Weak | `ui.md` §2.2 L197 promises “host colour picker, alpha, eyedropper.” The `Preview` row at L473 does not expose that image as the picker source. |
| D13 | §3.4, L198. Apply the coverage result as `image.mask`. | Wrong citation | `document-api.md` §7.3 L721 and L726 give “`mask: MaskInit`” and “`MaskInit::from_selection(selection)`.” They give no portable `outputs@1` result-to-mask conversion. |
| D14 | §3.5, L225. Blend and opacity for a staged layer. | Confirmed | `apps/photocraft.md` §3 L131 and L137, “blend and opacity in the same op” and “`layer.setProps`.” This is an app route and depends on the source surface. |
| D15 | §3.6, L249–251. Host channel arithmetic and application in one edit. | Confirmed | `apps/photocraft.md` §3 L185–192 lists “`select.loadLuminosity`” and “`image.applyImage`, `image.calculations`.” `document-api.md` §5 L487–491 says “Nested app edits join it.” |
| D16 | §3.6, L252. Drawing a strip in a panel supplies a candidate preview on the main canvas. | Weak | `kinds.md` §2.8 L1403–1408 offers “Full widget set, canvas, host specialist widgets.” `document-api.md` §5 L553–557 provides a preview token and a gesture path. The panel-wide lifetime and apply binding are unspecified. |
| D17 | §3.7, L274–276. Float mask layout and brush preset selection. | Confirmed | `compute.md` §2 L65 defines “`coverage32f` or negotiated `coverage8`”; `apps/photocraft.md` §3 L166 names “`brush.presets.setCurrent`.” Layout support does not itself give a mask operation. |
| D18 | §3.8, L299. Host LUT, convolution and stable grain inputs. | Confirmed | `compute.md` §4 L388 and L402 define “cube edge 2–65” and “linear or circular mode”; §9 L1009 has “Pure counter sampling.” |
| D19 | §3.8, L301. Store painted masks as placement data. | Weak | `kinds.md` §1.6 L196–200 gives “at most 16 MiB”; `persistence.md` §2 L369–378 also charges “smaller transaction and invocation limits” and a 64 MiB aggregate. Small data fits. |
| D20 | §3.10, L337–341. Full editable grading stack via app commands. | Weak | `apps/photocraft.md` §3 L132 and L177–182 gives five typed adjustment families and grouping; “(and siblings)” is open-ended. Exact adjustment variants and required fields must appear in the offer. |
| D21 | §3.11, L360–369. Gaussian and median, with depth-correct built-in channel arithmetic. | Weak | `compute.md` §4 L335 and L381 supply “independent radii 0–512” and “radius 1–4”; `apps/photocraft.md` §3 L192 names `image.applyImage`. No contract there proves depth-correct values or exposure of every filter the recipe needs. |
| D22 | §3.12, L386. Common path nodes expose reusable shape outlines. | Wrong citation | `apps/photocraft.md` §3 L102–105 offers “`image`” and L121 lists paths “as their panels show them.” `document-api.md` §7.4 L742–745 defines “`segments`” on the vector family, absent from the app's offer. |
| D23 | §3.13, L409–414. Ordered stroke state and a separate guide editing tool. | Confirmed | `kinds.md` §2.3 L716–723 gives “Ordered stroke state” and bit-exact replay; `ui.md` §5.3–5.4 L685–710 sends drags to “the tool's `gesture`.” |
| D24 | §3.14, L435–437. Host stamping, brush canvas reads and a data-only procedural tip. | Weak | `kinds.md` §2.3 L711–720 gives “host stamps, blends and composites”; §3.2 L1866 gives “Read canvas tiles.” §2.13 L1790 derives raster effects and generators, not a brush-tip output. The tip is an app-plan proposal at `apps/photocraft.md` L291–293. |
| D25 | §3.15, L462–463. Colour state access and profile conversion. | Weak | `apps/photocraft.md` §3 L166 lists “Tool, color, brush and view state” with brush/tool examples. `compute.md` §9 L1000 confirms “Tagged images or colour values.” The state class does not fix the fg/bg query and setter signatures. |
| D26 | §3.16, L483. Guide nodes, selection bounds and one undo step. | Weak | `apps/photocraft.md` §3 L115–121 lists “selection bounds” and “`guide`” but no slot or properties for guide insertion. `document-api.md` §5 L468–473 requires a `SlotId`; guide parity needs its mutable collection and axis/position fields. |
| D27 | §3.17, L506 and L509. Batch receipts, resume and publish after commit. | Confirmed | `kinds.md` §3.2 L1873 gives “per-item receipt, resume from checkpoint”; `document-api.md` §5 L529–534 says “After the document commits, recheck authority and publish each file.” |
| D28 | §3.17, L507. A smart object's contents can be replaced programmatically from a picked file. | Weak | `apps/photocraft.md` §3 L169 and L183–184 refuses “a `path` parameter” and gives conversion and parameter changes; §7 L375 says “Replace Contents works on it” for a proposed element. A guest-facing replace operation with a broker input is absent. |
| D29 | §3.18, L530–535. Layer/group isolation, trim, sizes and bounded reads. | Weak | `document-api.md` §7.3 L715–717 accepts `TileRequest`; §10 L1219–1224 promises “source or evaluated output” with region/scale and “Default session chunks to 4 MiB.” No group-isolation or style/support bounds rule. |
| D30 | §3.19, L552–554. Streaming codec, options and no additional file picker grant. | Confirmed | `kinds.md` §2.6 L1220–1227 gives “bounded streaming buffers,” and L1247–1248 gives “None; `native` for vendor SDKs” and “Generated encoder options.” Custom export pages belong to the exporter at L1208. |
| D31 | §3.20, L576 and L579–581. Import needs a command/job create-document API. | Missed | `kinds.md` §2.6 L1169–1172 offers “open, place, import” and a “staged draft … or … a media source served by an `io.codec`.” File › Open hosts the destination lifecycle. This does not solve editable bulk layered assembly. |
| D32 | §3.20, L581–583. PhotoCraft can read existing Cryptomatte IDs once the source supplies them. | Confirmed | `kinds.md` §3.2 L1846 names “object id, Cryptomatte with coverage” and PC; `compute.md` §2 L69 says “Retain manifest identity and all bits.” Import is a different operation. |
| D33 | §3.21, L601–602. Later network permission and broker limits. | Confirmed | `permissions.md` §9 L832–853 and L881–887, “post-core phase,” “reviewed one-use action,” “256 KiB,” “2 MiB” and “15 seconds.” The broker uses a typed route descriptor; one hostname alone is insufficient. |
| D34 | §3.21, L607. Sign-in needs plugin token storage. | Wrong citation | `permissions.md` §9 L891–901 says “The host owns sign-in and token refresh” and “Tokens … never enter guest memory.” It defines a later account flow separate from offline product entitlements. |
| D35 | §3.23, L644–647. Re-editable PhotoCraft `raster.matte` slot. | Wrong citation | `kinds.md` §2.2 L416–419 uses “`coverage` its only output” under `raster.effect` + `outputs@1`. The spine Appendix A names `raster.effect` and has no `raster.matte`. |
| D36 | §3.24, L669–672. Saved macro arguments and replay of command questions. | Confirmed | `kinds.md` §2.13 L1793, “typed list of command steps”; `document-api.md` §8 L1100–1105, “Record the question identity, schema and typed answer.” Interactive stops and condition steps remain absent. |
| D37 | §3.25, L690. A node graph widget is available. | Confirmed | `ui.md` §3.5 L466 provides “nodes, typed ports, edges, positions, viewport, allowed connections.” A widget gives no render or serialization semantics to the graph. |
| D38 | §3.25, L691. In-document typed outputs can carry the whole PBR set. | Weak | `kinds.md` §3.2 L1848 offers “coverage, ids, depth, motion”; compute §2 L68 names normal, height and roughness layouts. Those layouts do not alone negotiate arbitrary multi-map output, though separate exports can render each map. |
| D39 | §3.27, L738. Alignment and fusion primitives. | Confirmed | `compute.md` §4 L355 and L384 gives bounded flow and “inverse 3×3” resampling. L427–431 explicitly says “Vendor flow quality is not implied.” Ghost handling and alignment solve are recipe work. |
| D40 | §3.28, L765–767. Transform uses regional demand when bounded. | Confirmed | `compute.md` §2 L131–139, “Map the outer edges … to the source grid,” then “require the whole eligible input or refuse” at a pole or for unbounded displacement. |
| D41 | §5, L901. Plugin adjustment layers are limited to pointwise `color.transform`. | Wrong citation | `apps/photocraft.md` §2 L57 gives live “`raster.effect`” on the Plugin adjustment slot, as well as `color.transform` at L58. |
| D42 | §5, L935. Viewer taps for scopes. | Confirmed | `kinds.md` §3.2 L1876 gives “viewer output and audio buses at a reduced rate; needs `media.read`” and names PC. |

Totals are 23 confirmed, 13 weak, 5 wrong citations and 1 missed, for 18 wrong or weak. Gap citation statuses
are recorded separately in §5. D31 is a partial rescue for one entry point.

### The three important boundary checks

**Inference.** [Compute §9](../../compute.md#9-host-services) L1008 and L1016–1027 is a host CPU SIMD or wgpu
executor. It takes a package `asset.model`, one self-contained ONNX file, IR 8 and default opset 17, static dense
f32 to rank four and constant integer shapes. Eleven allowed op types are Conv, Add, Mul, Relu, Clip, Concat,
Reshape, Transpose, MaxPool, MatMul and constrained bilinear Resize. The limits are 128 MiB weights, 512
operators, 64 MiB per tensor, 256 MiB live and 8 billion multiply-adds per invocation. The parent can be
stricter. Tilings need proved halo and stride alignment. GPU requires a qualified offer and whole-model
fidelity. A named GPU path exists. Native GPU code is separately refused under the default helper profile.
[Engine §3.1](../../engine.md) L200–201 also caps a single member at 256 MiB and unpacked package and archive
at 512 MiB apiece. Disk footprint, recommended GPU VRAM and ONNX weights measure different things.

Use two fixtures before proposing new operators: a locally picked, redistributable photo model with public
requirements, and the best model admitted by v1. Compare exact grid and seams, useful quality, peak tensor and
device bytes, work and elapsed time on the same request, including cancellation. A finite elapsed deadline
limits actual runs. Static checked work still protects admission, replay and shared scheduling. A larger model
could be staged locally by the user, digest-pinned and installed as inert data, after an explicit profile change.
A model fetch specified by package authors would broaden the existing install transport and needs an owner call.

**Memory.** A tightly packed UHD 3840×2160 `rgba32f` plane is 132,710,400 B, or 126.56 MiB, already over the
64 MiB-per-span cap. A single tight span holds at most 4,194,304 pixels before padding. Two such spans use
128 MiB before module, state, stack or scratch. Raising instance memory alone keeps the span cap. A 24 MP
RGBA plane is 384 MB or 366.21 MiB. Its 8-bit coverage is 24 MB and its 16-bit coverage is 48 MB. Five
45 MP RGBA planes are 3.6 GB if held at once. A single lease, two loans, an entire job's live set and the host
device pool each have distinct accounting. [Compute §7](../../compute.md#7-cpu-kernels-and-simulation) L846–860
and [permissions §13](../../permissions.md#13-resource-limits) L1034–1072 supply the relevant limits.

The engine aggregate is the smaller of 1 GiB and one eighth of available desktop RAM, with lower constrained-host
offers. Planned work reserves peak allocations, scratch, transfers and output before pixels arrive
([compute §3](../../compute.md#3-the-plan) L284–304). Host graphs can walk output demand back to bounded source
regions. Jobs may page, reduce or spill to admitted staged storage. Those routes change peak needs. A transform
near a pole or an indivisible frame kernel still needs whole input or refusal. Prefer a per-route allocation
test with format, stride, plane count, GPU crossings, scratch and concurrency before changing caps.

**Writes.** [Document API §14](../../document-api.md#14-wire-and-negotiation) L1337–1338 caps the draft at
8 MiB and 1,000 steps, and §10 L1219–1224 defaults *reads* to 4 MiB chunks. §7.3 L720–731 stages
copy-on-write patches and shows mask-from-selection. It leaves `PixelPatch` transport and initializer source
types unspecified. Compute §9 L990–1001 supplies immutable handles to host service results. PhotoCraft §3
L130–131 names `write_region(..., staged)` and “Pixels from a staged surface.” Those are strong anchors.
They supply neither an author-visible handoff from an arbitrary plan, importer or ML service nor its
reservation, ownership, target validation and commit rules. A little semantic operation may already do large host
work. Examples are load-luminosity and reveal-selection. Keep those routes and add one revision-bound,
typed raster source to approved image edits. Admit and charge tiles independently of the control bytes.
One gate checks source, target, intent and revision, then publishes all edits as one undo step. Abort on revoke,
cancel, stale source or failed tile, and use a receipt to resolve retry after a lost acknowledgement.

## 4 Verdicts retested

B means Buildable. L means Buildable with a named loss and a viable part of the workflow. X means Blocked
for the central workflow. A row covering a family can retain a named, usable subset. Exact commercial algorithms,
activation and runtime measurements remain outside functional coverage unless a named route depends on them.

| Dossier section | Product | Original → checked | Attempt to break or rescue the workflow |
|---|---|---|---|
| 3.1 | Nik Collection 8 | L → L | Sliders and main-canvas handles can run a local recipe. Importing the host mask into the designer's draft and applying to a new layer with mask have no complete route. |
| 3.2 | Topaz Photo | X → X | Try qualification under v1 for one model or route a plan through host wgpu. Public data leaves compatibility unproven, the default native helper cannot run the vendor GPU path, and Automate still needs a size-changing raster handoff. Smaller conventional filters are a different functional tier. |
| 3.3 | Luminar Neo | X → X | User-picked skies and deterministic grades can ship. A manually masked replacement loses automatic sky and semantic relight, and a smart-object double-click has no complete designer-draft path. No vendor model fit is documented. |
| 3.4 | Imagenomic Portraiture | L → L | A colour-range and multiscale filter fits. Run on an explicitly duplicated layer for a useful subset. Outputting the computed matte and retouched layer in one full-size transaction remains uncontracted. |
| 3.5 | Retouch4me Heal and Dodge & Burn | X → X | The CPU option makes a qualified native CPU or small ONNX route worth testing. Neither model admission nor a licensed CPU build and its latency are evidenced. Full-scale new-layer output independently lacks a portable contract. |
| 3.6 | TK9 | L → L | App-specific channel calculations and reveal-selection preserve a core workflow. Continuous private docked preview and exact Blend If fields still need an offer. |
| 3.7 | Lumenzia | L → L | Confirm-and-apply masking survives through named commands. Replicating real preview layers as normal edits would affect history and autosave. A panel can draw a preview image, while a staged canvas preview session is unspecified. |
| 3.8 | Exposure X7 | L → L | LUTs, overlays, look controls and bokeh can run on an effect. Independent painted masks in its stack and one workspace editor still fail. |
| 3.9 | ON1 Effects 2026 | L → L | A reduced stack with analytic masks works. The 2026 subject/background masking, high-resolution per-filter painted masks and one bound editor remain losses. |
| 3.10 | Infinite Color | B → L | A curves, levels and gradient-map group is viable. A grade requesting an adjustment absent from the typed offer cannot materialize the same editable native layers. |
| 3.11 | Beauty Retouch | B → L | The app commands cover a useful retouch setup. The build sheet fails to prove a wider median or an exposed host filter route for it, and v6's AI-assisted skin workflow adds another functional loss. |
| 3.12 | Fontself Maker | L → L | Bitmap export and a panel preview are viable. Shape contours for vector glyphs are missing from the PhotoCraft session offer. Normal font installation matches the documented workflow. |
| 3.13 | Lazy Nezumi Pro | L → L | Stabilise supported stroke tools, and use a separate tool to position ruler handles. Stabilised lassos and same-tool guide editing remain unavailable. |
| 3.14 | ParticleShop | L → L | Pen-driven dabs can run. The vendor documents a separate brush workspace and brushes-only output to a distinct layer. The build sheet supplies neither the workspace workflow nor a corresponding bulk write. Stationary emission remains unverified. |
| 3.15 | Coolorus and MagicPicker | L → L | A docked picker with offered colour state is viable. A shortcut-opened interactive pointer HUD and live fg/bg updates have no complete contract. |
| 3.16 | GuideGuide | B → B | Could not break the grid math, template or undo path. B assumes PhotoCraft's full common-model offer exposes a mutable guide collection with document-space fields. The published schema and a create/delete fixture must verify it. |
| 3.17 | Mock-up batchers and perspective placement | L → X | Can render and encode a template after manual replacement. The key batch operation, substituting content into an existing transformed smart object while retaining its geometry, has no eligible command. Converting a layer to a smart object does not replace the template's contents. |
| 3.18 | Layer and web-asset exporters | B → L | Bounded layer exports and naming work. Isolating a styled group with its clipping and adjustment dependencies, then trimming effects at several scales, has no result contract. A manual solo-layer workflow is a loss. |
| 3.19 | AVIF, JPEG XL and WebP codec plugins | L → L | Basic colour decode/encode using bounded buffers works. Preserve a profile plus XMP and a gain map or assemble animation frames into native layers, and the sheet hits absent parts of the still-media profile. |
| 3.20 | Exr-IO | L → L | File › Open via importer/codec admits a basic media representation. Vendor masks can be generated on import. A 20-pass editable import and exact raw IDs through save/reopen still lack staged multi-layer and lossless channel contracts. |
| 3.21 | Higgsfield | X → X | Export and reimport are possible user actions. In-panel cloud generation still requires reviewed connector transport, media response placement and account binding in a later phase. |
| 3.22 | Local diffusion server bridges | X → X | A user can manually export inputs and pick outputs. Integrated discovery, submission and progress cannot run in core. A future exact peer descriptor and separate staged result are needed. |
| 3.23 | remove.bg and local background removal | X → L | The old online panel is a historical target. The app's listed `select.subject` plus `layer.layerMask.revealSelection` can produce an editable cut-out if that host command is offered locally. Subject fidelity and service parity remain losses. Custom model admission stays open. |
| 3.24 | Photoshop action bundles | L → L | A flat sequence with saved arguments is viable. A step that makes the user alter settings mid-run or branches into a named action has no equivalent portable macro step. |
| 3.25 | Filter Forge | L → L | A local graph editor and a bounded library subset are feasible. A multi-map PBR result with live consumers, large graphs or remote in-app library browsing exceed the offered capabilities. |
| 3.26 | Dehancer Photo | B → L | Film LUT, grain and spatial processing can be authored. The product's integrated editor with combined parameter and preview workflow lacks a placement-draft contract, a loss acknowledged by the dossier itself. |
| 3.27 | Photomatix, Helicon Focus and Raya Pro | L → L | Tone mapping and host mask workflows remain useful. The standalone Helicon workflow can deliver files. An in-document, full-resolution align/merge with a depth map still needs staged raster output, and new document creation is a separate capability. |
| 3.28 | DxO ViewPoint | B → L | Same-grid regional warps and main-canvas handles can ship. An integrated crop-and-correct editor with per-placement draft and declared lens metadata does not follow from a separate resize command and a transform kernel. |

| From → to | Changed rows |
|---|---:|
| B → L | 5 |
| B → X | 0 |
| L → B | 0 |
| L → X | 1 |
| X → B | 0 |
| X → L | 1 |

The corrected teardown totals are 1 B, 21 L and 6 X. Twenty-one rows retain their original label.
I used the dossier's 28 row groups as the unit. I recounted the separate inventory at 40 B, 36 L and 24 X.
Its rows were outside the individual retest. The app plan's three partial cases and level-based counting make
the inventory headlines non-comparable as written. The dossier also mislabels PC082 in its remove.bg update.
PC082 is TinyPNG. The proposed remove.bg row is PC104. PC023 is a manual separation workflow, with its own
preview and multiple editable output layers. Its direct dependencies are the designer and raster writes, plus
any host filters the author chooses. Remove its inference-only classification. PC024 has both local and later
cloud launch paths for the tools it supports.

## 5 Gaps confirmed, corrected, rejected and added

The proof order below starts with editor operations shared by many products. It defers policy changes and fixes that
depend on a real fixture. Sizes use the dossier's S, M and L scale. A named decision is required where the solution
creates new authority, changes a product policy or raises approved caps. The four spine rules checked here are one
gate (L28–39), contained native (L152–165), deferred plugin networking (L313–318) and inert opening (L327–329).

### Review of all 18 proposed gaps

**G-PHO-01 · Real profile limit, unproved product count.** Compute §9 L1016–1027 says “one self-contained” ONNX
file and “8 billion multiply-adds per invocation.” Kinds §3.2 L1854 binds the package model to particular kinds.
Native §6 L548–563 keeps the device in the host. This confirms the limit, without proving any proprietary model's
shape, size or ops from disk and VRAM recommendations. The 14-row estimate also mixes neural features in products
that have viable non-neural routes. Require representative model evidence first. Add only the necessary validated
operators and a pinned local model intake if the fixture needs it. Maintain static work checks alongside time limits.
An overlap-blend scheme may change results and needs an explicit fidelity contract. Larger offline or local model
caps and any host download are owner decisions. Any remote model acquisition needs explicit policy and its own
reviewed host action. Nothing may fetch or run because a file opened.

**G-PHO-02 · Real, with an app-plan precursor.** Document API §7.3 L720–730 has “`PixelPatch`” and
“Stage copy-on-write tiles.” PhotoCraft §3 L130–131 has “`write_region(target, region, staged)`” and
“Pixels from a staged surface.” Compute §9 L990–993 gives “immutable result handles.” Reuse those pieces and
specify the one missing handshake. Gate-approved session operations can consume a scoped source from a qualified
render, service, or incremental decoder into a private draft with exact role, layout, bounds, revision and
cancellation. Give the handle no authority over other sources or targets. Keep independent staging and undo charges.
D26 governs any accompanying file publication. The mechanism uses the same gate, no native exception and no
open-time invocation. An increase over the existing resource profile is a separate owner call.

**G-PHO-03 · Real, narrower.** Kinds §2.2 L449–450 already says “a designer by a sibling `ui.page`”; §2.8
L1443–1449 supplies frames and scoped tools; SDK §5.12 L1533–1537 says “the placement it was opened for.”
UI §2.7 L268–276 has a private parameter draft and §8 L898–901 has workspace Cancel. PhotoCraft §5 L302 and
L318–319 states its generated dialog preview and commit. The small missing contract is choosing the sibling on new
filter and re-edit, then letting the host's page and preview operate on the same multi-field edit through OK.
D35/D36 support it. Use the existing draft/gate, and open only on a qualified user action.

**G-PHO-04 · Real.** PhotoCraft §4 L236–250 says “declares a `selection` input plane.” Kinds §2.2
L416–419 and L441–445 declare `source` and a finite set of extensions. Kinds §3.2 L1844–1845 can supply a
layer's own masks/coverage through `layers@1` or `geometry@1`; neither names the editor's active selection.
Compute §2 L65 specifies its representation. Use an app-scoped D31 input offer first, with absent/empty semantics,
coordinate and coverage precision rules and selection-epoch keying. Keep the single host blend. Reuse separately
declared layer and mask inputs for named sources. No generic processor call or session media grant is needed.

**G-PHO-05 · Real, narrower.** Kinds §3.2 L1871 says `preview@1` “applies to `command`.” Document API §5
L553–557 specifies an isolated preview token for a draft and its gesture lifecycle. UI §2.7 L268–276 supports
host-bound controls, even on views. A command/dialog preview or a display rendered inside the docked panel can
serve reduced workflows. The uncovered contract is a docked panel holding a private canvas preview across turns,
with replace, apply and cancel, and cleanup on target change, unmount and revoke. Reuse draft validation and its
generation rules. Preview state must remain outside history and persistence.

**G-PHO-06 · Narrow policy gap.** Kinds §7 L2174 says “Keys never enter a guest” and a command can start “the host
flow and read its result state.” Permissions §6 L666–672 does supply private settings. Permissions §9 L891–901
already owns connector account login and storage. A product entitlement protocol is still absent. If an owner opts
in, start with host verification of a locally supplied signed entitlement and expose its status only. No install
identity or brokered activation is needed before a vendor fixture justifies it. The dossier's guest-held licence
key or connector token conflicts with the host custody rule. Keep entitlement outside function verdicts.

**G-PHO-07 · Real post-core.** Permissions §9 L832–838 includes loopback and IPC in the core refusal. L881–884
says “256 KiB,” “2 MiB” and “15 seconds”; L914–920 applies the defaults to authenticated local peers. Raw PNG size
varies with content. Evidence for a media profile is a real request and result above these limits, or a service
operation exceeding the exchange deadline. A minimal later path uses a reviewed upload with a specific immutable
source, one job ticket, and bounded result transfer. Any polling, retry or completion policy must retain the
reviewed recipient, cancellation and authorization. No connector keys in the guest. Requires owner approval.
The old remove.bg panel is a historical comparison. Use an active cloud case for the acceptance fixture.

**G-PHO-08 · Real admission gap, weak size claim.** Compute §7 L855–858 says “A 4K plane … exceeds the
64 MiB span cap.” Permissions §13 L1068–1072 already offers “Larger offline.” Engine §10.2 L1188–1193 leaves
memory raising unclear, while the aggregate and framing ceilings remain. Declare byte admission by path, and
report the limiting span, live set or unbounded footprint. Use regional access where the footprint permits it.
Avoid promising a universal 4 MP limit or charging a resident host image as a guest loan. No owner decision for
publishing byte accounting and refusal. A new whole-frame memory profile would still require one.

**G-PHO-09 · Real for raster authoring.** D32 at `decisions.md` L40 caps the typed blob. Persistence §2 L371
and L378 adds the write and record aggregate constraints. A 24 MP one-byte mask is beyond a dense blob, and
smaller but complex masks can run out on updates. A bounded brush-stroke or vector record can serve many edits.
For genuinely large painted state, bind an existing native mask/asset by a revisioned reference when possible.
Only add a placement-owned plane for masks whose lifecycle is actually private to a placement. Define save,
copy, undo, retirement and cache dependence. Leave D32 intact and use one gated write surface.

**G-PHO-10 · Real portable semantic gap.** Document API §7.3 L714–731 lists `layers`, `masks`, `pixels`,
`insert`, `mask`, `filter` and `paint` plus “`MaskInit::from_selection`.” PhotoCraft §3 L132–136 gives the
additional app operations, and L185–192 already offers composable app equivalents for many workflows. Start with
typed selection/alpha reads and replacement/writes that have a second host. Keep PhotoCraft-only adjustment specs
and Blend If in its app offer until there is a portable meaning. Use the G-PHO-02 source for any large coverage
or channel result. No second gate or new raw mutation route.

**G-PHO-11 · Real tool scope, partly overstated.** Kinds §2.3 L709 names five PhotoCraft tools and L718–720
already says “or a fixed time step.” It does not say that fixed time is advanced while no new sample arrives,
or how idle ticks appear in replay. Lazy Nezumi's vendor documents catch-up after stopping, independently of
ParticleShop's unverified stationary emission. Use a named stage offer on the concrete unsupported tools, and a
bounded explicit clock/replay contract for stationary feedback where proven. The active guide tool already exists
(UI §5.4 L691–710). Keep persistent guide editing as a scoped tool/brush composition problem. No global pointer
hook or native OS authority is needed for in-app use.

**G-PHO-12 · Real structured still-media gap.** Kinds §2.6 L1220–1227 has “colour tags, planes” and time-indexed
streaming. Compute §9 L1001 already gives “orientation, profile and alpha facts” plus a page/rect argument.
The decoder route can carry pages and colour facts. What is missing is still-container semantics and bounded
retention of exact ICC bytes, safe metadata, gain maps, item relations, animation frames and roles where the
fixture needs them. Start with ICC and one real paired metadata or multichannel case. Require byte and parse
limits and keep metadata and format data inert on document open. Avoid a generic arbitrary-metadata authority.

**G-PHO-13 · Real negotiation gap.** Kinds §2.1 L297–303 requires `rgba32f`. Compute §2 L70 and L101–104 already
defines native layouts and refuses silent RGB round-trips, so the work is in binding and offer reach. Add a
negotiated layout profile beginning with PhotoCraft under D31. Let binding refuse any unsupported mode before
evaluation. Preserve role, white, ink polarity, channel order, association and alpha. Use one conversion path.

**G-PHO-14 · Two small independent gaps.** Document API §4 L405–409 includes “`App(TopicId)`,” and PhotoCraft
§3 L149–167 lists its topics and colour state class. Define a PhotoCraft state query/setter and typed topic before
promoting anything to the common schema. UI §5.6 L736 labels `ov.hud` “display widgets and bound readouts.”
UI §6.1 and §8 already have host-framed interactive UI and menu/popover building blocks. For pointer parity,
add a host-anchored page placement, scoped focus, attribution, Escape and capture cleanup. Keep the passive overlay.
No new data authority; ordinary trusted-input and state edit checks apply.

**G-PHO-15 · Real for commands and jobs, missed for File › Open.** Document API §11 L1233–1237 accepts
“a separately approved open document” and one write destination. Kinds §2.6 L1169–1177 already offers an importer
in Open, Place and Import. Kinds §5 L2047 calls out new-document jobs without a callable operation. Specify a
host-created result document with one explicit approved destination and one checked publication. Start with
a stack output case. Do not create a second ambient document lease, or treat creating/opening a document as an
invocation trigger.

**G-PHO-16 · Real, narrower.** Kinds §2.13 L1793 is “A typed list of command steps.” Document API §8 L1100–1105
supports recorded replies and fails headless replay with `AnswerMissing`. D45 defines the question split.
Add bounded, typed stops and condition/action references with a cycle limit only for demonstrated conversion
fixtures. Interactive steps need real user action or recorded answers. Headless fails cleanly on a required stop.
Every invoked operation retains the replaying principal's grant and authority.

**G-PHO-17 · Reject as a product blocker.** The Fontself tutorial tells the user to install the resulting font
and can require a restart. Kinds §7 L2177 calls font activation a “System-wide side effect” and a host request.
A custom, contained preview of a draft font can use a panel canvas without system activation. Retain local export.
Consider any future request for OS font activation as a separate owner policy feature.

**G-PHO-18 · Real, split session and compute contracts.** PhotoCraft §3 L121 mentions common path nodes, which do
not expose contours. Document API §7.4 L742–745 has “`segments`” on `vector::Read`. Kinds §3.2 L1845 has
`geometry@1` for Processors, with PC absent from the first host list. For Fontself start with read-only segments,
transforms and stable contour identity on the selected shape. Offer Processor geometry only for a second fixture
that actually renders from an outline. Existing document/media grants and binding can bound it.

### Additional gaps

**G-PHO-19 · Replace smart-object content in place.** PhotoCraft §3 L183–185 exposes conversion to a smart object
and changing filter parameters. §8 L434–435 treats conversion as enough for replacement. The batch target needs
a broker-file input, change of the smart content identity and preservation of instance transforms, masks and
placement links. Use one app command staged under the existing transaction and file broker. Owner approval is needed
only if broadening file authority beyond the existing scoped picker, which this proposal does not require.

**G-PHO-20 · Contract for isolated evaluated exports.** Document API §10 L1219–1224 defines source and evaluated
output, region and scale. Kinds §2.6 L1191–1197 offers a projection, rendered frames or bytes to a staged sink.
Define one explicit layer/group projection with clipping context, visible effects, support bounds and scale, and
prove it with a named layer-export fixture. Use one host-owned sink where possible to avoid paging a large raster
through guest memory. Keep preflight and export through the guarded writer.

**G-PHO-21 · Typed PBR outputs.** Compute §2 L68–70 defines normal, height and roughness layouts. Kinds §3.2 L1848
names coverage, IDs, depth and motion. Filter Forge's file-per-map export is a reduced route. A live material
consumer needs per-port type matching, dependency and persistence semantics. Prefer the existing material graph
port types or an offered typed-output profile for the second real host. Preserve correct colour/data roles.

### Ranked gaps after review

“Products blocked” includes a named operation missing from an otherwise viable product. IDs remain traceable to §6
of the dossier. No entry grants network in core, adds a second gate, admits in-process native, or runs on document open.

| Rank | ID | Gap | Products blocked | Smallest proposed change | Owning chapter | Size | Owner decision |
|---:|---|---|---|---|---|---|---|
| 1 | G-PHO-02 | Bulk raster producers cannot target a draft safely. | TK9, Lumenzia, Portraiture, Topaz Automate, EXR, stackers | Consume one revision-scoped tiled raster source in existing image edits. | document-api §5/§7.3, compute §9 | M | No, within approved caps |
| 2 | G-PHO-03 | Filter invocation and re-edit lack a shared designer draft. | Nik, ON1, Exposure, Dehancer, ViewPoint, Luminar | Bind an opted-in sibling page and its preview to the existing draft and commit once. | kinds §2.2/§2.8, ui §8, SDK | M | No |
| 3 | G-PHO-04 | An active selection cannot bind as a raster Processor input. | Nik, AKVIS retouch, selection-aware filters | Declare a PhotoCraft coverage input with selection epoch and single host blend. | kinds §3.2, apps/photocraft §4 | S | No |
| 4 | G-PHO-05 | A docked panel cannot own a staged canvas preview across turns. | TK9, Lumenzia, Raya Pro | Reuse preview tokens with panel lifetime, replacement and explicit apply. | document-api §5, kinds §3.2 | M | No |
| 5 | G-PHO-01 | The local profile cannot admit models outside its proven budget and op subset. | Topaz, Luminar, Retouch4me, local segmentation class | Qualify public fixtures; grow ops, budget and local model assets only as measured. | compute §9, kinds §3.2, engine §3.1 | L | Yes, new caps and model intake |
| 6 | G-PHO-08 | Whole-input admission lacks actionable byte-level limits by route. | Flexify, large warps, alignment, deconvolution | Publish allocation-based admission and refusal. Qualify tiled paths first. | compute §3/§7, permissions §13, engine §10 | M | No, within approved caps |
| 7 | G-PHO-10 | Image-family selection and channel edits are incomplete. | Portable TK9, Lumenzia, cut-out and EXR | Add minimal shared read/write semantics using the existing staged source. | document-api §7.3 | M | No |
| 8 | G-PHO-09 | Native-resolution painted placement masks exceed inline state. | Exposure, ON1, Luminar, Optics | Start from existing native mask references and use a placement plane only when private ownership is required. | persistence §2, kinds §1.6 | M | No, within approved caps |
| 9 | G-PHO-19 | No scoped Replace Contents action. | Mock-up batchers | Expose one broker-handle input operation preserving instance transforms. | apps/photocraft §3 | S | No |
| 10 | G-PHO-20 | Evaluated group extraction leaves isolation and visual bounds undefined. | Layer exporters, Cutterman, LayerWebP | Offer one evaluated layer/group projection with dependency and trim semantics. | document-api §10, apps/photocraft §4 | M | No |
| 11 | G-PHO-12 | Still-image streams omit needed metadata and auxiliary item semantics. | AVIF, JXL, WebP, EXR, HDR exporters | Start with bounded ICC and one auxiliary-role profile, using the existing decoder routes. | kinds §2.6, compute §9 | M | No, within approved caps |
| 12 | G-PHO-13 | Native ink and Lab buffers lack kind-level negotiation. | Prepress filters, spot tools | Offer explicit ink/Lab layout matching and safe refusal. | kinds §2.1/§3.2, compute §2 | S | No |
| 13 | G-PHO-11 | Stroke scope and stationary scheduling are incomplete. | Lazy Nezumi, procedural brush class | Declare named tool coverage and replayable fixed-time ticks backed by fixtures. | kinds §2.3, apps/photocraft §4 | M | No |
| 14 | G-PHO-15 | A command/job has no approved new-document destination. | Stackers, Variables, print tiling | Define one explicit host-owned creation and publication operation. | document-api §11 | M | No |
| 15 | G-PHO-16 | Macro lists lack stops and condition/action steps. | Commercial action packs | Add typed bounded steps after testing actual converter output. | kinds §2.13, document-api §8 | M | No |
| 16 | G-PHO-14 | Foreground/background state and interactive anchored picker scope are missing. | MagicPicker, Coolorus, Mixer Bars | Offer a typed app state topic and host-anchored page placement. | document-api §4, ui §6/§8, apps/photocraft §3 | M | No |
| 17 | G-PHO-18 | Shape outlines are unavailable to session authors. | Fontself vector glyphs | Offer read-only typed path segments for selected shapes. | apps/photocraft §3, document-api §7.4 | S | No |
| 18 | G-PHO-21 | Live raster outputs do not cover a typed PBR map set. | Filter Forge map consumers | Reuse typed material ports or qualify a typed-output profile. | kinds §3.2, compute §2 | M | No |
| 19 | G-PHO-07 | Core refuses media services, and the later limits are small. | Higgsfield, local diffusion bridges, active cloud cut-out panels | After approval, qualify a reviewed, bounded media/job connector. | permissions §9 | L | Yes |
| 20 | G-PHO-06 | An offline purchased entitlement has no host contract. | Paid port activation | Offer host-verified local signed entitlement status if an owner approves. | permissions §6/§9, kinds §7 | M | Yes |

## 6 Confirmed contradictions between chapters

### The eight reported by the researcher

1. **Stroke stage runs in different contexts · confirmed.** PhotoCraft §4 L288–290 says it “Runs in the session
   context.” [Kinds §2.3](../../kinds.md#23-vector-mesh-cad-material-and-paint-processors) L705–722 defines both
   stages under the Processor section. Its shared Processor rule at L259–265 prohibits host calls. Compute §8
   L960 gives both stages in the stroke compute row. Spine §4 L194–197 puts Processors in compute. D17 adds both
   stages in the one kind. Use compute with ordered private stroke state. Bind guide interaction separately.
2. **CMYK/Lab and multichannel buffer negotiation · confirmed.**
   [Kinds §2.1](../../kinds.md#21-shared-processor-contract) L297–303 says the raster format is `rgba32f`.
   [Compute §2](../../compute.md#2-images-at-the-boundary) L70 and
   L101–104 require explicit document channel layouts. [PhotoCraft §4](../../apps/photocraft.md#4-compute-integration)
   L230–233 offers them to entries “that list them,” and the extension registry has no such declaration. D22's
   tagged colour values are a different input type. Require RGB/Gray matching pending a negotiated ink layout.
3. **Active selection as Processor input · confirmed.** PhotoCraft §4 L236–250 promises `selection` as coverage.
   Kinds §2.2 L416–419 gives `source` and §3.2 L1844–1846 offers peer-layer masks, geometry and aux planes.
   Compute §2 L65 defines the layout. None binds the live editor selection to that entry. It remains a host blend
   until an authorized, versioned input and cache dependency are defined.
4. **Typed image ops missing from the shared API · confirmed as an interface mismatch.** PhotoCraft §3 L102–105
   points to the shared image family and L132–136 lists typed `create_adjustment`, `replace_selection`,
   `write_mask` and `create_channel`. [Document API §7.3](../../document-api.md#73-image) L713–731 has none of
   those names. `mask` and mask-from-selection cover part of `write_mask`. If an operation is app-specific,
   publish it as such instead of advertising the shared family as its author surface.
5. **Overlay used for interactive work · confirmed in part.**
   The earlier [PhotoCraft reference table](../../apps/photocraft.md#81-reference-plugins) at L401 mapped ON1's mask brush to `ui.overlay`
   and L429 used it for MagicPicker's HUD. Kinds §2.8 L1467–1478
   defines passive marks and tooltip hits only. UI §5.3 L683–689 says “no hits, no capture and no keys.”
   Lazy Nezumi's guides at app L413 and Lumenzia's display at L407 can use passive marks for display. Direct
   guide adjustment needs a tool, and an overlay alone does not implement Lumenzia's private canvas preview.
6. **Dialog slots · confirmed.** PhotoCraft's change request 2 at L493–495 explicitly says “a dialog slot for
   `ui.panel` and `ui.param`.” §5 L302 separately describes a generated filter dialog. [D36](../../decisions.md)
   L44, kinds §2.8 L1443–1449 and UI §8 L891–897 settle contributed dialogs as `ui.page`. The generated
   dialog can still contain a `ui.param` editor cell. The spine Shape table now lists `ui.page`.
7. **Whole-footprint pixel cap · refuted as a contradiction.** PhotoCraft §4 L239–241 permits a whole footprint
   “with a pixel cap.” Permissions §13 L1036 and L1051–1055 bounds memory and spans, and compute §7
   L855–860 explicitly refuses a 4K whole-frame kernel under the default. Those rules coexist. The missing app offer
   must derive concrete admission by path and layout. Separately, the two larger-offline descriptions disagree below.
8. **Buildable counts and inference · confirmed as an unsupported coverage claim.** PhotoCraft §8 L439–449
   counts 90 B and 7 unavailable, with 3 partial, and says six native helper rows are buildable by inference first.
   Compute §9 L1016–1027 supplies a narrowly admitted inference contract. Native §6 L548–563 supplies a CPU
   helper with host plans, and no direct GPU. No named port supplies an admissible model in the chapter.
   The source contracts do not justify either the app's blanket green claim or the dossier's exact 14 model failures.
   Mark those ML rows conditional until model, quality and operation fit are evidenced. PC099 is already partial in
   the app's own table. Its table lists a native packaged model, without proof of a compliant inference route.

### Additional chapter checks

9. **Open hooks vs inert opening.** Kinds §2.11 L1560–1566 promises “after open” and L1584 names an Opened
   hook. SDK §5.15 L1624 lists `Opened`. PhotoCraft §2 L75 and §3 L151 name the event. D24 at L32, spine §9
   L327–329, adapter lifecycle L755 and persistence §5 L621–625 explicitly prohibit guest dispatch triggered by
   opening, even after open finishes. D24 wins. Remove the guest open trigger or bind the desired action to a
   distinct, independently admitted demand.
10. **Core shader compute.** Kinds §2.1 L291 still makes compute passes core, and §3.2 L1852 refers to “Beyond
    the core compute passes.” Spine §5 L239–242, compute §5 L452–455 and native §6 L551–553 require
    `gpu-compute@1` for compute passes. D39 supersedes D34. The kinds row should describe the current offer.
11. **Who can hold `preview@1` · clarify wording.** The SDK marker row at L325 says “while a command or page is open.”
    Kinds §3.2 L1871 and UI §8 L895–897 assign the extension to commands. They agree when the page merely
    hosts the command's preview. The SDK wording can also be read as independent page authority and should
    specify the owner and lifetime. A page independently holding the extension is unconfirmed.
12. **Larger offline memory.** Permissions §13 L1068–1070 describes larger offline Jobs and Processors “with the
    256 MiB instance cap,” while engine §10.2 L1188–1192 allows the app to raise work and elapsed only and lists
    the user's ability to lower memory. Processor default is 128 MiB. Engine points to permissions as owner.
    Fix one authoritative profile, including whether an offline Processor can use 256 MiB. Preserve independent
    span and aggregate limits.
13. **Exact command questions.** D45 at L53 sets core choice, node, text and number, and extension point, distance
    and angle. Kinds §2.7 L1319–1326 and document API §8 L1079–1081 still give two core types and two geometry
    types. Fix the stale chapters alongside macro work. The gate and recorded-answer semantics already apply.
14. **Final raster rendition.** PhotoCraft §4 L216 requires blocking on a missing/failed stage even though
    §6 L333 retains a full-resolution tile fallback. Kinds §2.2 L447 and persistence §4 L502–507 specify
    exact-request “Rendition or block.” The shared rule permits a matching qualified rendition with a warning.
    The app can block when it cannot supply one. Its blanket output-path wording should reflect that distinction.
15. **Job actor ownership.** Spine §4 L194–196 lists jobs under the one serialized session actor, and D47
    at L55 speaks of one shared session instance. Kinds §2.10 L1526–1528 and engine §6.3 L575–576 give a job
    its own instance and lane. Engine §11.3 L1338 describes a session-context call that posts completion back to
    the actor. Carry that explicit job exception into the shared context table. Per-entry gate checks still apply.

Thirteen items are confirmed conflicts or provision mismatches, with the limitations in items 5 and 8.
Item 7 is a missing contract. Item 11 is ambiguous wording. These are findings about the chapters as read.

## 7 Sources

The product fact table in §2 gives the exact URLs and read dates.

- [Topaz Photoshop guide](https://docs.topazlabs.com/topaz-photo/plugins/photoshop-and-photoshop-elements)
- [Topaz Wonder model guide](https://docs.topazlabs.com/topaz-photo/enhancements/wonder)
- [Retouch4me Frequency Separation](https://retouch4.me/frequencyseparation)
- [Exr-IO features](https://www.exr-io.com/features/)
- [Helicon manual](https://www.heliconsoft.com/focus/help9/english/HeliconFocus.pdf#page=19)

The indexed [remove.bg notice](https://www.remove.bg/faq.md) establishes the transition. Confidence in the
per-integration terms is lower because the primary answer body could not be opened.

Local references are [decisions](../../decisions.md), [spine](../../00-spine.md), [kinds](../../kinds.md),
[compute](../../compute.md), [UI](../../ui.md), [document API](../../document-api.md),
[permissions](../../permissions.md),
[persistence](../../persistence.md), [engine](../../engine.md), [native](../../native.md), [SDK](../../sdk.md),
[adapter](../../adapter.md) and [PhotoCraft](../../apps/photocraft.md). Line numbers describe this review's
working tree on 12 December 2026. The local design text was read as a proposal, with lead decisions controlling.

The review could not determine vendor ONNX models, real execution latency, precise private host formats,
all smart-filter persistence behavior, whether every Photoshop source cited in the dossier remains current,
or actual PhotoCraft slot behavior. It used public docs and chapter text, with no product SDK source or app runs.
