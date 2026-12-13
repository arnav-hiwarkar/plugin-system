# API 4 no-code content packs

**Decision.** API 4 can carry bounded, inert data for brushes, LUTs, presets, templates, fonts, palettes, inference models, 3D meshes, materials and small audio resources only where a host already offers a typed data slot. It cannot promise a portable install-time activation workflow, network fetch, model conversion, arbitrary sample-library mount or OS-wide font activation. Those cases need a later host kind/operation. Large sample libraries belong in a separately governed content root; `asset.bank` is only an inert preset index. “Supported” below is a design proposal from `kinds.md`, not a shipped capability: clean kit pin `7c9c70be34e1` contains only `ext-core` and `ext-store`, no `craft-ext` CLI or SDK.

Evidence labels follow `docs/system/products/`: source-table rows tagged `opened`, `excerpt` or `prior`; URLs are public examples. Lookups were run 2026-12-13. I did not independently reopen every product page. All validation additions below are **new vs clean pin 7c9c70be34e1**. Shared baseline checks are strict bounded reads, safe relative paths, no active content, member hashes, duplicate-ID rejection, package limits (`package.member` 256 MiB), and refusal before install on malformed content (`kinds.md` §2.13; `tooling.md` §4.6). No type may gain permission from installation. App paths in the TSV are proposed seams from the app plans; they are not verified API 4 implementation symbols. LoopCraft has no local code checkout. Host operation and preservation tests remain falsifiable proposals.

## Brush packs

- **Kind / hosts:** `asset.brush`; PhotoCraft, VectorCraft, AniCraft, TextureCraft. Keep a `paint.brush` engine separate: a pack alone is not an engine.
- **New check:** parse the declared brush schema; accept only the documented `.abr` subset or canonical tip/dynamics/texture form; bound raster dimensions, frame/curve counts and aggregate decoded bytes; reject scripts, external URLs and unknown active fields. Check stable brush IDs and all internal texture references.
- **Identity and update:** package ID + asset ID + content digest; display name is not identity. A changed digest is a new revision. Update changes future library use only; existing strokes keep their baked paint and native resource reference.
- **Licence:** package SPDX expression plus per-asset attribution, source, redistribution and modification terms; require rights for tip images and bundled textures. No implied right to redistribute source brush files.
- **Preview:** host-rendered sample stroke from a bounded synthetic canvas, labeled with revision; no guest calls.
- **Removal:** leave committed paint. Mark referenced brush unavailable; retain its ID and fallback. Future strokes cannot select it until restored. Do not erase document resources on uninstall.
- **Falsifiable:** in PhotoCraft, remove a brush pack after a saved stroke references its brush. Pass iff reopen preserves pixel-identical committed paint and shows an unavailable brush marker for new edits; fail if paint changes or the reference is silently rebound.

## LUT packs

- **Kind / hosts:** `asset.lut`; EffectCraft, FilmCraft, PhotoCraft, FigCraft, LightCraft, MaterialCraft, TextureCraft and DesignCraft.
- **New check:** safely parse `.cube`, `.3dl` and `.csp`; validate finite values, domain, grid size, dimensions, input/output colour tags and interpolation support; enforce sample-count and decoded-memory caps. Reject non-finite values and ambiguous colour spaces.
- **Identity and update:** package/asset ID + digest + colour-space contract. A changed digest cannot mutate an existing use: embed the selected LUT or pin its digest in the document dependency. Updates affect new uses only.
- **Licence:** package SPDX plus source/attribution and per-LUT redistribution, modification and commercial-use terms; record any share-alike or non-commercial restriction.
- **Preview:** checker/ramp and representative image through the host colour pipeline; label input/output spaces and exact digest.
- **Removal:** embedded LUT remains. An unresolved live link previews identity and marks the placement missing; final render/export must use embedded bytes or block affected output.
- **Falsifiable:** in FilmCraft, grade a clip, save, update the pack with a different LUT under the same display name, then reopen. Pass iff the saved grade is byte-identical or visibly pinned to the old digest; fail if colour silently changes.

## Effect and workflow presets

- **Kind / hosts:** `asset.preset`; all 22 hosts. Includes effect, develop, export, plot, mail and preflight settings when the host publishes the corresponding target schema.
- **New check:** parse canonical `.craftpreset`; bind full target kind, entry ID, package pin/digest, state version, semantic profile and schema. Validate values, keys, typed state, stages and references; reject a loose preset with an absent target or null package digest. Preset pack with no owned target must carry a statically readable target descriptor, not run the target.
- **Identity and update:** preset ID stable within package; target pin and digest are separate from preset revision. Updated preset is opt-in. Never silently retarget to a same-named effect or revised schema.
- **Licence:** package SPDX and per-preset origin, attribution, reuse/modification rights; separate rights for embedded state or third-party graph resources.
- **Preview:** host evaluates a private native draft, shows changed values/stages and a render preview; no placement change until explicit apply.
- **Removal:** applied values are copied into the document and remain. Keep unavailable preset metadata in the library. A live placement follows its own kind fallback.
- **Falsifiable:** in EffectCraft, uninstall the preset's target effect and select the preset. Pass iff apply is refused with the exact missing target and existing document values remain unchanged; fail if a different effect is selected or values are dropped.

## Templates, fragments and graph recipes

- **Kind / hosts:** `asset.template` for document, motion and material graph templates; all 22. Use `asset.snippet` for inserted text/graph fragments only where offered.
- **New check:** validate typed slots, protected ranges, parent/child topology, links, embedded resources, graph node schemas and remapping rules. Reject executable payloads, dangling edges, path traversal, unsupported graph nodes and unbounded nested structures. A host-native graph is preserved in its stored form; do not interpret arbitrary project code.
- **Identity and update:** template ID + revision digest; each instantiation gets fresh native IDs and independent ownership. Update only the library recipe; never rewrite existing instantiated documents.
- **Licence:** SPDX plus template author/attribution, embedded font/media rights, derivative and redistribution terms, and any restrictions on generated output.
- **Preview:** instantiate into a private host draft with representative sample values and show missing links and protected ranges.
- **Removal:** copied native nodes remain. Mark source template unavailable. Evaluate live dependencies under their own kind rules.
- **Falsifiable:** in DesignCraft, instantiate a template, remove its pack, reopen and edit the document. Pass iff the copied nodes and links survive and the template source is marked unavailable; fail if the document loses or substitutes nodes.

## Font packs

- **Kind / hosts:** `asset.font`; EffectCraft, FilmCraft, PhotoCraft, VectorCraft, FigCraft, WordCraft, DesignCraft, GridCraft, DeckCraft, PdfCraft and NoteCraft. Limit no-code support to session registration through the host font resolver (`cx.fonts()`); OS-wide activation is later work.
- **New check:** bounded static font parser; validate face count, naming tables, axes, cmap/glyph bounds, checksums and supported outlines; reject malformed tables, embedded programs and unexpected members. Check font licence metadata is present, but do not infer legal rights from metadata.
- **Identity and update:** package/asset ID + digest + face index + variation coordinates. Update changes the session catalogue only; saved text retains the requested family and prior measured fallback until explicit reflow.
- **Licence:** SPDX where applicable plus explicit embedding, subset, modification, redistribution and commercial-use rights. Store PDF-embedding permission as a separate machine-readable field; unknown means do not embed.
- **Preview:** host shaping sample with glyph coverage, metrics and substitution status; do not activate system-wide.
- **Removal:** embedded bytes remain where native format permits. Otherwise preserve saved font name, measured fallback and existing rendition; substitute with warning. Block output when exact font is required but absent or embedding is prohibited.
- **Falsifiable:** in DesignCraft, export to PDF with a font whose licence forbids embedding. Pass iff PDF preflight reports non-embedding and output uses an explicitly accepted outline/substitute path or blocks; fail if the font bytes are embedded.

## Palettes and swatch libraries

- **Kind / hosts:** `asset.palette`; EffectCraft, FilmCraft, PhotoCraft, VectorCraft, FigCraft, AniCraft, MaterialCraft, TextureCraft, WordCraft, DesignCraft, GridCraft, DeckCraft, PdfCraft, CADCraft, SolidCraft, StencilCraft, NoteCraft and Craft Anything.
- **New check:** validate colour values, colour-space/profile references, spot/ink identity, aliases and ordered groups; reject non-finite channels, unknown profiles and duplicate asset IDs. Do not key identity by display name.
- **Identity and update:** each swatch has stable scoped ID; normalized name is a lookup label only. Same-name collision retains both IDs and asks user to choose/merge. Update is a reviewed merge; existing document swatches preserve native IDs and values.
- **Licence:** palette source, attribution, redistribution and commercial-use rights; identify licensed spot-color data separately from numeric conversions.
- **Preview:** chips plus names, process/spot marker and profile; show same-name conflicts distinctly.
- **Removal:** materialized document swatches and assigned colors remain; source library is marked unavailable. Removing a swatch from a document is a separate confirmed edit.
- **Falsifiable:** in VectorCraft, install two packs with the same palette and swatch names but distinct IDs. Pass iff both remain selectable and each retains its colour/ink identity after merge and reopen; fail if one silently overwrites the other.

## Inference model packs

- **Kind / hosts:** `asset.model` only for `inference@1` in `craft-nn-1`; host list is `kinds.md` §2.13, with PhotoCraft at L1. A package member may be at most 256 MiB; larger weights require separate `.craftmodel` pack capped at 4 GiB (`needs/models.md`, D114). No install-time conversion.
- **New check:** static profile reader validates operators, graph, tensor names/order/types/fixed and bounded dynamic dimensions, layouts, memory, digest, licence identity and declared conversion profile. Refuse unsupported operators, unbounded tensors, missing licence, missing separate pack or digest mismatch. Check must not evaluate weights or fetch a converter.
- **Identity and update:** model ID + profile + digest + tensor schema + licence identity. Consumer stores exact model digest; updates never swap weights under an existing document/model reference. Explicit rebind and rerun required.
- **Licence:** model licence ID/URL, attribution, commercial/training/output terms, redistribution and modification rights; content record must carry the model’s applicable conditions.
- **Preview:** host runs an approved local fixture through the isolated inference service and reports profile/shape; no automatic evaluation during install/check.
- **Removal:** materialized result remains. Missing model is shown at consumer; block evaluation that requires it, preserve prior output/fallback.
- **Falsifiable:** in EffectCraft, save a denoised result, uninstall the exact model pack, reopen and request recompute. Pass iff prior result remains and recompute fails with missing pinned digest; fail if weights are substituted or saved output disappears.

## 3D model packs

- **Kind / hosts:** `asset.mesh` for the shared mesh layout; EffectCraft, MaterialCraft, TextureCraft and SolidCraft. OBJ/glTF import is a separate `io.importer`/picked-file path, not an install action.
- **New check:** validate finite positions/normals, indices, topology, UV sets (≤8), typed attributes, stable vertex IDs, optional sequence times and aggregate mesh bounds. Reject external texture references and unsafe archive paths.
- **Identity and update:** asset ID + digest + mesh layout/version + units and origin. Update cannot alter referenced geometry; consumer must explicitly rebind. Copied geometry becomes native document content with fresh occurrence IDs.
- **Licence:** geometry source, attribution, redistribution, derivative and commercial-use conditions; distinguish mesh rights from texture rights.
- **Preview:** isolated bounded static viewport with saved bounds; no scene or camera access.
- **Removal:** copied geometry remains. Live reference retains bounds and a missing marker; downstream render follows consumer fallback or blocks.
- **Falsifiable:** in EffectCraft, save a composition referencing a mesh, remove pack, reopen. Pass iff bounds and missing marker persist and render reports missing mesh; fail if a different mesh is substituted or reference vanishes.

## Materials and material graphs

- **Kind / hosts:** no dedicated `asset.material`; use `asset.template` for inert graph/material templates, `asset.snippet` for graph fragments, and `asset.shader` only for the constrained WGSL interface. MaterialCraft and TextureCraft consume these; `material.node` is executable graph code and is not itself a no-code pack.
- **New check:** canonical template checks as above; for shader packs also compile/validate bounded WGSL, entry interface, parameter schema, resource and instruction limits, and reject imports/host calls. Never install a graph that contains unreviewed executable nodes as data.
- **Identity and update:** template or shader asset ID + digest + graph/interface version. Existing graph instances and baked outputs stay pinned; update is explicit and creates a reviewed draft.
- **Licence:** graph/texture source, attribution, modification and redistribution rights per member; state rights to baked/generated outputs separately.
- **Preview:** host cook in private graph context with named outputs and missing input badges; do not modify the active material.
- **Removal:** copied graph nodes remain; missing source template is marked unavailable. Baked maps remain; live consumers use flat fallback or block final export as specified by the consuming kind.
- **Falsifiable:** in MaterialCraft, remove a template pack after a graph has been copied into a document. Pass iff graph topology and cooked output remain and library source shows unavailable; fail if removal deletes nodes or silently changes output.

## Sound samples and large sample libraries

- **Kind / hosts:** no sample-content asset kind. `asset.bank` on SoundCraft and LoopCraft is only a versioned preset index; `asset.source` can represent a local source provider but does not make a large library package data. Multi-GB libraries require a later content-root/sound-pack contract.
- **New check:** for bank indexes, validate unique program IDs, local target presets, digest arrays, cardinality and bounds; reject path fields, network URIs, external search and unresolved samples as a valid playable binding. Sample decoding/conversion at install is out of scope.
- **Identity and update:** bank/program ID + index digest, each sample by content digest and slot role. User file bindings remain document-local. Update bank metadata only; never replace resolved sample bytes automatically.
- **Licence:** bank and sample source, recording/performance rights, redistribution and commercial use; per-sample terms and territory/expiry where supplied.
- **Preview:** bounded offline waveform/metadata preview from already admitted local bytes; live playback is a host audio operation and separate permission.
- **Removal:** applied instrument parameters and saved selection stay; bank is marked unavailable. Keep the sample reference and require a user-selected matching file to repair it.
- **Falsifiable:** in SoundCraft, remove a bank whose program refers to a sample digest. Pass iff existing placement remains, unavailable program/digest is shown and no different file plays; fail if a same-named sample silently replaces it.

## Impulse responses

- **Kind / hosts:** no dedicated `asset.ir` or `asset.sample`; small IR file can be a bounded inert package member referenced by a future audio asset contract, but current `asset.bank` only indexes presets. Existing product case is SoundCraft's IR import workflow.
- **New check:** absent until the SDK defines sample encoding, channel count, rate, duration, normalization and resampling rules. A generic file member is not a certified playable IR.
- **Identity and update:** future ID + digest + channel/rate/length metadata; exact digest pinned to the audio placement. No replacement on update.
- **Licence:** recording source and redistribution/use rights; IR capture may include venue or performer restrictions.
- **Preview:** host waveform/length display; audition only in a user-triggered private audio preview.
- **Removal:** already rendered/frozen audio remains; unresolved live insert retains IR identity and is unavailable until explicitly rebound.
- **Falsifiable:** in SoundCraft, remove an IR pack after saving a guitar insert. Pass iff saved render remains unchanged and live playback refuses the missing digest; fail if a substitute IR is selected.

## Document templates

- **Kind / hosts:** `asset.template` with typed document slots; all 22. `asset.snippet` covers inserted blocks where offered. A template is copied native structure, not an executable macro.
- **New check:** validate schema version, section/style graph, placeholders, field types, protected regions, resource closure and ID remap. Reject macros/scripts, remote links, missing mandatory styles/fonts and ambiguous parent ownership.
- **Identity and update:** template ID + revision digest; every new document gets fresh native IDs. Existing documents never track library updates implicitly.
- **Licence:** template author and source, redistribution/modification rights, embedded-font and media licences, and document/generated-output rights.
- **Preview:** instantiate into a private new-document draft with sample field values; show missing fonts/links and page-flow warnings.
- **Removal:** existing document structure and values remain. Source template becomes unavailable; explicit update/replace action is required.
- **Falsifiable:** in WordCraft, create from a template, remove its pack, save/reopen and edit a field. Pass iff text, styles and field values persist and source is unavailable; fail if removal changes the document.

## Evidence and limits

The API 4 kind definitions and host lists are proposals in `kinds.md` §2.13 (12 Dec 2026), while the author study is dated 13 Dec 2026. Static validation promises come from `tooling.md` §4.6; exact preset pinning and target-schema gap from `G3-author-loop.md`; first-kit scope from `D1-core.md`; native-template stored form from `G1-authoring-ways.md`; removal fallbacks from `persistence.md` §4 and Q16 in `Q1A-preservation.md`; model profile and 4 GiB cap from `needs/models.md` D114. Public product examples, host workflows and access tags are recorded row-by-row in `CP2-content-packs.tsv`. No host execution or API 4 implementation was verified.
