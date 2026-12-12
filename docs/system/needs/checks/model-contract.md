# Which local models can an author actually use?

Pass 05, 12 December 2026. Reviewed the design at `f1e53b6` with three independent checks of the
graph inventory, host bindings and service boundaries. [D123](../../decisions.md) amends D114.
**No measured graph is qualified.** The [sixteen rows](../models.md#5-limits-check) are test targets.
A model name, a similar architecture and a package that passes size checks cannot establish a usable feature.

## What can be reproduced

The original [survey](../models.md#7-sources) describes byte-range parsing. Its export list has 42 URLs,
including directories with several precisions, one directory covering ten named examples and links to
alternative conversions. Only one URL in that list names a specific `.onnx` path. Branch names can move.
The files, pinned identities, raw histograms and complete per-graph sizes are absent. This pass used the
retained export observations for arithmetic and primary standards and user guides for external checks.
It did not fetch model files, inspect third-party code, clear licences or benchmark a runtime.

To reproduce the name check, take backticked operator names from the first paragraph of §4(a) and
the first column of (b) and (c), excluding the explicitly unmeasured `DeformConv`. Compare unique
names with the operator column of [compute §9](../../compute.md#tensor-rules-for-craft-nn-1). Split
`And` and `Or`, count `Conv` only once.

| Set | Recount | Limitation |
|---|---:|---|
| Listed at 9+ / 3–8 / 1–2 classes | 30 / 30 / 26 | 86 names. The original frequencies imply 29 at ten or more. The abbreviated class cells cannot verify frequencies. |
| Direct table matches | 83 | Names only. Even a match can fail on rank, dtype, attribute, count or bounds. |
| Conditional conversion | 1 | `Einsum` needs an equivalent lowering for each equation. |
| Refused | 2 | `If` and `STFT`. A rewritten pipeline is a different candidate. |
| Profile rows outside that list | 8 | `Exp`, `SpaceToDepth`, `GRU`, `QuantizeLinear`, `DequantizeLinear`, `DynamicQuantizeLinear`, `MatMulInteger`, `ConvInteger`. The last three also occur in the separate precision notes. |

For example §4(b) assigns `Identity` to speech and inpainting, while the §3 operator cells omit it.
Retain the discrepancy. Do not infer an exact histogram by expanding the common core into every row.
For a future fixture record source revision, graph path and hash, external member hashes and ranges,
rights review, IR and domain versions, each node's attributes and types, raw and converted counts,
shape constraints, preprocessing and output reference. Run on the intended host and record the target,
peak bytes, time, quality, restore and cancellation result. A replacement export gets its own record.

## Arithmetic

All estimates below use the shapes or rounded figures in [the original notes](../models.md#31-notes-per-class).
MiB is 2²⁰ bytes and GiB is 2³⁰. A calculated size for one tensor excludes other live buffers.
The [limits](../../limits.md#11-inference) apply independently.

| Case | Recalculation | Consequence |
|---|---|---|
| Raw node subtraction | BiRefNet 21,968 − 9,672 literals = 12,296. The reported 9,771 combined removals imply 99 identities and leave 12,197. Lite's 9,053 implies 7,347 unitemized removals. LaMa 17,480 − 7,054 literals = 10,426. | None is a converted count. At 216 contractions, 28 extra nodes each would bring LaMa to 16,474 before other changes. Count the emitted graph. |
| Membership | CLIP f16 168 + 121 = 289 MiB. Four 108 MiB stem graphs total 432 MiB. Two 256 MiB members leave zero expanded room for a manifest. | Count code, dictionaries and metadata too. The reported CLIP and SigLIP f16 files cannot price unreported f16 restoration exports. |
| Image | For batch one, x4 expansion × 64 channels × four bytes = 4,096 bytes per input pixel. 512² gives 1,073,741,824 bytes, 513² gives 1,077,940,224. A width-64 f32 map at 1× reaches equality at 4,194,304 pixels. | Equality passes the tensor check only. With two pixels of halo per side, the first example allows at most 508 square interior pixels per side, subject to model constraints. |
| Global flow | One f32 all-pairs volume at stride eight costs 4 × (65 × 120)² = 243,360,000 bytes. The hypothetical 1080p equivalent costs 4 × (135 × 240)² = 4,199,040,000. | The fixed export cannot accept the larger grid. Spatial tiling loses pairs even if the output shape looks right. |
| Speech | 51,866 × 1,280 × 4 = 265,553,920 bytes for one proposed embedding. 1,500² × 4 = 9,000,000 per head. 1,550 million f32 parameters alone would use 6,200,000,000 bytes. | A 2,323 MiB encoder exceeds the [protobuf message limit](https://protobuf.dev/programming-guides/proto-limits/) if stored inline. External data and aggregate pack verification are distinct. |
| Stems | Assuming f32, 4,100 × 1,151 × 4 = 18,876,400 bytes. Six masks of the same shape total 113,258,400. The separate 4 × 3,072 × 256 f32 case is 12 MiB. | Six masks exceed one default 64 MiB span. Retain locally or page. Budget inverse transforms, join tails and output staging as well. |
| Search | 1,152 f32 components × 4 = 4,608 bytes. 58,254 such rows leave 1,024 bytes in a 256 MiB index before keys and metadata. | Admit the entire index structure. Compare only compatible model spaces. |
| Fill | 1,640 + 235 + 160 = 2,035 MiB across reported f16 components. Doubling gives a hypothetical 4,070 MiB. Three billion f16 parameters would occupy 6,000,000,000 bytes. | The 26 MiB difference from 4 GiB cannot establish f32 fit. Check each graph's pack and the combined running set. |
| Attention | Assuming one batch and latent stride eight, 4,096² × 2 = 32 MiB per head at 512. At 768, 9,216² × 2 = 162 MiB. Eight together in one tensor would be 1,296 MiB. | Eight is illustrative. Check actual heads, batching, score dtype and exposed intermediates. A valid slice must preserve the [rounded probability](../../compute.md#tiling-and-agreement). |

The PP-OCRv5 mobile [detector](https://www.paddleocr.ai/latest/en/version3.x/module_usage/text_detection.html)
and [recognizer](https://www.paddleocr.ai/latest/en/version3.x/module_usage/text_recognition.html)
manuals report 4.7 and 16 **MB** of model storage. At decimal units those are about 4.48 and 15.26 MiB.
They cannot verify the survey's 4.6 and 15.8 MiB ONNX files. Both manuals identify a Tesla T4 and
Xeon Gold 6271C. Their normal-mode times omit a Craft pipeline and say nothing about a host deadline.

## Workflow checks

These targeted checks cover 69 distinct [inventory IDs](../../../redesign/apps/) against the proposed
[host plans](../../apps/README.md). Linked manuals verify only the stated user interaction. Other rows
use the recorded task as a requirement pending manual verification. An ID here does not close its full
app review. Product numbers are separate from inventory IDs. Each route needs its own slot and permission.
No desktop route implies web support. Every staged edit below needs a fresh target and one undoable adoption.
Keep accepted native results on reopen and mark unresolved live dependencies visibly.

| Workflow and inventory ID | Author and host test | Refusal or remaining loss |
|---|---|---|
| [EffectCraft](../../apps/effectcraft.md) EC011 Sapphire Retime, EC047 Twixtor | Map sampled frames through the time curve. Check a [backwards segment](https://borisfx.com/documentation/sapphire/ae/retime/) and separate guide tracking for EC047. | A single fixed flow pair cannot cover arbitrary cadence or guidance. EC058 Lenscare consumes a chosen depth map. It does not prove depth generation for product P21. |
| EC024 Mocha masking, [FilmCraft](../../apps/filmcraft.md) FC036 Auto Reframe | A Job follows an authorized subject across cuts. EC needs editable spline keys and mask order. FC needs a motion path on the derived sequence. | A click mask on one image cannot propagate. Invalidate tracking after a source slip. |
| EC050 DE:Noise, EC059 Neat Video, FC037 Neat Video, FC050 DE:Noise | Bind temporal neighbors. EC059 and FC037 additionally pin a sampled noise patch, FC050 needs matching motion data. | A still-image denoiser proves none of those dependencies. Invalidate after a patch or frame change. |
| FC026 FireCut, FC015 Captioneer, FC032 prEdit, FC033 Transcriptize, FC035 Text-Based Editing | For fresh speech bind selected dialogue, mel transform, encoder, decoder, vocabulary, token times and reviewed multi-track edits. Separately exercise timed-title creation, excerpt assembly, speaker export and text-to-cut review on existing transcripts. | An existing transcript is sufficient input for those four tasks. Refuse missing speaker labels or ambiguous source times. A merged decoder cannot qualify product P30. |
| [AniCraft](../../apps/anicraft.md) AC066 SmartMouth | Check looping dialogue, phoneme alignment, symbol labels and frame-rounded pose keys. | Partial until alignment is qualified. [A4](../../apps/anicraft.md#product-workflows) records the corresponding loss. |
| [PhotoCraft](../../apps/photocraft.md) PC001 Topaz Photo, PC002 Gigapixel, PC009 Resize, PC039 Magnifier | Test denoise and sharpen on PC001 separately from [size change](https://docs.topazlabs.com/topaz-photo/enhancements/upscale-and-resize). For each enlargement stage a derivative with coverage and working profile. Check print tiles on PC009. | An unchanged-grid filter cannot adopt another canvas. Cancel after the last tile, before resize. No double resampling. See [U18–23](../photo-ops.md). |
| PC006 PureRAW, [LightCraft](../../apps/lightcraft.md) LC084 PureRAW, LC085 Topaz, LC092 Dfine | For sensor requests verify [point, calibration and packing](../../compute.md#raw-stages) before demosaic. Check linear output, profile and DNG adoption separately. Test LC085 rendered TIFF and LC092 rendered input without any RAW dependency. | No raw graph was measured. LC092 gets the selected rendition only. A decoder has no inference call. |
| PC007 Luminar Neo, PC010 NoNoise, PC021 Heal | Test sky selection and relighting separately, a split denoise preview at identical zoom, and healing onto a new maskable layer. | A face crop restoration fixture cannot prove blemish removal. Keep D97 people features scoped. |
| PC097 ComfyUI, PC098 inpaint/outpaint bridge, PC099 OpenFill | Reject loopback for all three. Test any independent offline Job on a selected mask with an exact seed, complete local graph set and one layer adoption. | Expansion needs a canvas operation, and prompt-only generation has no source selection guarantee. A local fill cannot change the blocked bridge verdict. |
| [FigCraft](../../apps/figcraft.md) FG072 Remove BG | A desktop Job may propose a mask on the selected image. Keep the original resource and recheck its revision. | No vendor service or web model. Product T31 remains blocked. |
| LC072 Any Vision, LC081 Excire Search, LC086 Narrative | Test labels vs generated descriptions, then scoped similarity vs paired keyword lookup. For [catalog delivery](https://help.narrative.so/en/articles/17659677-using-the-narrative-plugin-for-lightroom-classic) check destination, existing photos and alternate edits. | No text decoder follows from an embedding. No write from a search grant. Importing decisions cannot qualify automated culling. |
| [SoundCraft](../../apps/soundcraft.md) SC027 Stem Splitter, [LoopCraft](../../apps/loopcraft.md) LP039 Stem Separation | Compare [editable subtracks](https://support.apple.com/en-mn/guide/logicpro/lgcp61bae908/mac) and [four or six playlist tracks](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/playlist_stemseparation.htm). Cancel during the last write. | The [missing operations](audio-contract.md#missing-operations) block atomic track creation. A successful mask or file export cannot stand in. |
| SC048 RX, PT016 dxRevive, PT017 Chameleon | A Job can analyze one bound clip. Check the requested versioned repair, quality choice and independent guide recording respectively. | A second recording requires a separate authorized projection. No implicit new clip writer. |
| SC053 Guitar Rig, PT015 DNS, PT018 dxSplit, PT019 SpectralBalance, PT020 DeRoom, PT066 Clarity | Exercise monitored amp response, continuous estimation, linked solo, tonal display, seek reset and latency-matched bypass respectively. | A model Job cannot serve an insert. Qualify compiled DSP independently under the [audio workloads](../audio-proof.md#5-the-proof-set). |
| EC030 CrumplePop, FC088 AudioDenoise, FC091 RustleRemover, FC092 WindRemover, FC093 TrafficRemover, FC094 Voice Enhance, FC095 Clear | Test assigned PCM, microphone channels, spectral history, reset, traffic suppression, deterministic export and independent component gains. | Refuse a service call in every block path. A dialogue cleanup Job cannot establish live monitoring. |
| [PdfCraft](../../apps/pdfcraft.md) PD099 Recognize Text, [NoteCraft](../../apps/notecraft.md) NC036–039 | [Page range, language and searchable text](https://helpx.adobe.com/acrobat/desktop/create-documents/scan-documents-to-pdfs/recognize-text.html) use D91 plus reviewed placement. NC036 needs recorded seek anchors. NC037 needs [stroke correction](https://support.microsoft.com/en-us/education/onenote/create-math-equations-using-ink-or-text-with-math-assistant-in-onenote), NC038 editable handwriting and NC039 connector geometry. | No general PDF model offer. Raster OCR alone qualifies none of the three ink recognizers. Never infer missing timestamps. |
| [WordCraft](../../apps/wordcraft.md) WC001 Grammarly, WC010 QuillBot, WC016 rewrite review, [MailCraft](../../apps/mailcraft.md) MA052 Grammarly, MA056 DeepL | Bind opted-in paragraph or draft slices. Test anchored suggestions, replacement of a selected paragraph, multi-step review and draft-only scope. Separate [reading a translation and composing mail](https://support.deepl.com/hc/en-us/articles/13451386442524-Get-started-DeepL-for-Microsoft-Outlook). | No language-generation model is proved by the CLIP text tower. Drop stale fixes. Keep received content separate from editable draft text. |
| [DesignCraft](../../apps/designcraft.md) DC095 Translation AIgent, DC096 Bauscribe, [DeckCraft](../../apps/deckcraft.md) DK019 SYSTRAN | Check overset per sentence, glossary-preserving story replacement and per-run slide styling respectively. | Local memory lookup is distinct from translating unseen text. No network. |
| [StencilCraft](../../apps/stencilcraft.md) ST089 LightBurn, ST100 Sure Cuts A Lot, [SolidCraft](../../apps/solidcraft.md) SO099 FeatureWorks | Test [bitmap to editable paths](https://docs.lightburnsoftware.com/latest/Reference/TraceImage/) and [contrast preview](https://www.craftedge.com/help/surecutsalot6/trace.php) on the scoped crop. Validate candidate solid features by exact rebuild. | A mask grants no path publication. A contour cannot prove a solid feature tree. The SO099 manual body was unavailable. |
| [MaterialCraft](../../apps/materialcraft.md) product M6, [TextureCraft](../../apps/texturecraft.md) TC006 Quick Bake, [Craft Anything](../../apps/craft-anything.md) CA100 Shortcuts | Separate photo reconstruction from refreshing maps for one set. For a recipe, check each intermediate's owner and cancel before handoff. | No material reconstruction graph in the study. A recipe cannot lend one step's input to another without authority. |

Eighteen app plans propose at least one inference route including the new AniCraft Job. VectorCraft,
CADCraft, GridCraft and PdfCraft have no generic offer. Installing inert assets, host OCR and matching
an extension are three different tests. Pass 05 counted 96 covered and 37 with loss across 141 kinds after
downgrading K24 and K75. The [geometry review](geometry-contract.md) revises six further grades. This changes neither the 332 product sample nor the 2,300 inventory denominator.

## Checks run

These calculations exercise the proposed rules independently of the importer and runtime.

- Enumerated all 256 masks on a 2 × 4 grid. Store [NonZero](https://onnx.ai/onnx/operators/onnx__NonZero.html)
  coordinates in row-major order as two rows of capacity eight with −1 padding. Reading N entries from
  each row recovered every coordinate. Taking the first 2N contiguous entries failed for all 254 partial masks.
- For N equal logits from 1 through 64 and values `[v, 0, …]` with integer v from 1 through 16, compare
  `f16(f16(1/N) × v)` with `f16(v/N)`. The results differed in 192 of 1,024 scalar cases.
  At N = 3 and v = 5 the respective results were 1.666015625 and 1.6669921875.
- Checked the [Soften example](../../sdk-examples.md) on two 509 × 255 images. Use a unit impulse at
  zero-based (253, 253), then `((31i + 7) mod 251) / 256` at row-major index i. Zero-extend the source.
  Run the 3 × 3 kernel on six 256-square tiles, keeping up to 254 × 254 interior samples each.
  Every one of the 129,795 positions per image was written once and matched the full-image separable
  reference with weights `[1, 2, 1] / 4` on each axis.
- Checked the [Track fixture](../../sdk-examples.md#using-a-motion-model-in-a-job) with all 81 ordered
  pairs from the four corners, (17,40), (19,37), (478,251), (479,252) and (480,253). Multiplying
  the red-plane difference by the 3,993,600-byte coordinate matrix with f32 accumulation gave the
  exact displacement for every pair.

## Acceptance tests

These are required future tests through check, install, offer matching and real app execution.

1. Reject a bad embedded graph before activation. Keep a valid consumer with a missing pack installed
   but unavailable. Swap in the same ID with changed digest, schema order or licence. Disable only the
   dependent feature. Never search disk, invoke a helper executable or contact a server to repair it.
2. At each of `package.member`, `package.archive`, `model.pack`, `nn.weights`, `nn.nodes` and `nn.tensor`
   test equality and one above, isolating the tested constraint. At `nn.graph` test one below and equality.
   Try a ZIP sentinel, excessive expanded sum, missing external length, alias, overlapping ranges,
   truncated literal and replaced installed bytes. Reject before allocation or dispatch as appropriate.
3. Compare source opsets 11 and 13 on identical logits. Split a top-k tie, send a dynamic k, scatter
   twice to equivalent signed indices and test zero, maximum and overflowing counts. Poison padding
   between coordinate rows. A valid read must never return a padding cell.
4. Compare full and sliced f16 attention across a masked tail and strict threshold. Expose the score
   matrix to another consumer to force a size refusal. Run [Soften](../../sdk-examples.md#local-model-variant)
   with insufficient halo, odd tails and every qualified execution path.
5. Retain an encoder output, borrow it in the declared decoder, then try a sibling, a stale grant and
   the wrong port with the same shape. Revoke during GPU work. No delivery, reuse or early free.
   Cancel after partial overlap-add. Resume from the last cursor on a fresh owner with no retained state.
6. Change an optional model, remove a required pack, clear a scoped vector index during a query, exhaust
   the CPU pool after device loss and reopen on a second target. No automatic downgrade or stale result.
   Confirm one undo for adoption and no generated output on a failed final check.
