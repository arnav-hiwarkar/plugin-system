# R29 · Page check of the model coverage

> **Integrator note (Fable, 15 December 2026).** Task R29, returned by 08:12 UTC. Page check of
> [D29](D29-model-coverage.md): 39 model facts confirmed, 4 wrong, 2 changed. Two models are blocked by licence. The
> brief gave a checksum of an earlier copy of D29; the reviewer checked the recorded copy (process row P-011).
> **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task R29 · Opus Medium independent check; public pages read on 15 December 2026; nothing run.
This checks the public claims in D29 (`plugins-home/docs/system/plan/design/D29-model-coverage.md`, working tree)
against the publishers' own pages. It is a fact check, not legal advice. No weights were downloaded, nothing was built
or converted, and no form, gate or agreement was accepted.

## 0. Method and input note

- **Input hash differs.** The brief gives sha256 prefix `4e6faeab55d4`; the working-tree file read here hashes to
  `9904e59da595` (404 lines, untracked, modified after the brief's 07:54 UTC check). This check covers that file.
  Its 45 model rows (§4) match the brief's 16 / 16 / 5 / 8 split (§5.2).
- Pages were opened by plain HTTP GET: GitHub README and LICENSE files (raw), the GitHub repository API (licence id,
  archive flag), Hugging Face model cards (raw README) and the Hugging Face model API (licence tag, last-modified
  date, gate, safetensors parameter count, file sizes), plus Zenodo records, the xiph GitLab, Google developer pages
  and one arXiv abstract. "Read" below means that page was fetched and read; no claim rests on a search excerpt.
- Dates: HF cards show a last-modified date (given as "mod"); Google pages show "Last updated"; GitHub READMEs show
  none, so the repository's last push is given where it matters.
- Gated cards (RMBG-2.0, SD 3.5 Medium, FLUX.1 schnell, FLUX.1 Fill [dev]): the raw README needs a login. Their public
  HTML model page shows the card text and was read instead; licence files behind the gate were not opened.
- Results: **confirmed** (the claim holds on the page), **wrong** (the page says otherwise), **changed since** (the
  page now differs from what D29 or R13c recorded), **not opened**. New facts that fill a D29 "not read" go in the
  notes column.
- **Withdrawn figure.** §7, row "T13 live voice", still uses the withdrawn "≈10× slowdown" Wasm interpreter figure
  (D13b) to turn DeepFilterNet's 0.19 RTF into ≈1.9. That arithmetic rests on a withdrawn figure and should be struck
  or re-sourced. Performance was not re-derived here, and the 0.19 RTF was not seen on the arXiv abstract page.

## 1. One row per model (45)

| # | Model | Claim checked | Page opened (date shown) | Result | Note or correct value (≤20 words quoted) |
|---|---|---|---|---|---|
| 1 | BiRefNet | MIT; 221M params | github.com/ZhengPeng7/BiRefNet LICENSE; huggingface.co/ZhengPeng7/BiRefNet (mod 2026-02-04) | confirmed | MIT LICENSE file; HF tag mit; safetensors 220,700,242 params. Weights licence is the HF tag only. |
| 2 | RMBG-2.0 | CC BY-NC 4.0; commercial by agreement; as BiRefNet | huggingface.co/briaai/RMBG-2.0 HTML card (mod 2026-11-16) | confirmed | "released under a CC BY-NC 4.0 license for non-commercial use. Commercial use is subject to a commercial agreement with BRIA." Tag now `other`/`bria-rmbg-2.0`; 220.7M params. |
| 3 | MODNet | Apache-2.0; 25.9 MB fp32 ONNX | github.com/ZHKKKe/MODNet README + LICENSE; huggingface.co/Xenova/modnet tree | confirmed | "The code, models, and demos in this repository … are released under the Apache License 2.0". ONNX 25,888,640 B. |
| 4 | Robust Video Matting | GPL-3.0 code; weights not stated; ONNX opset 12; 3.74M | github.com/PeterL1n/RobustVideoMatting README; release v1.0.0 assets | confirmed | "Provided models use opset 12." fp32 ONNX 14,975,696 B fits 3.74M. OpenVINO page itself not opened. |
| 5 | SAM 2.1 | Apache-2.0 code and checkpoints; T/S/B+/L params | github.com/facebookresearch/sam2 README; HF facebook/sam2.1-hiera-* (mod 2025-08-15) | confirmed | Table: 38.9 / 46 / 80.8 / 224.4 M. HF safetensors agree. |
| 6 | ViTMatte | MIT badge / Apache card; NC training data | github.com/hustvl/ViTMatte LICENSE; huggingface.co/hustvl/vitmatte-small-composition-1k | confirmed | Publisher's two pages conflict (MIT file vs apache-2.0 tag). Small 25,816,417 params. Composition-1k terms not opened. |
| 7 | CorridorKey | "CC BY-NC-SA 4.0 or custom (reports conflict)" | github.com/nikopueringer/CorridorKey README + LICENSE (push 2026-05-28) | **wrong** | No conflict: "CORRIDOR KEY LICENCE Version 1.0" is CC BY-NC-SA 4.0 plus terms. "you must obtain a separate written agreement" for commercial software. |
| 8 | MatAnyone | NTU S-Lab 1.0, NC | github.com/pq-yang/MatAnyone LICENSE; project page (HTTP 200) | confirmed | "Redistribution and use for non-commercial purpose in source and binary forms … are permitted". |
| 9 | Cutie | MIT; RITM part separate | github.com/hkchengrex/Cutie README + LICENSE | confirmed | Weights licence not stated; fetched by a download script. |
| 10 | YuNet | MIT; 229,738 B; dynamic input (2026may) | github.com/opencv/opencv_zoo models/face_detection_yunet (README, LICENSE, LFS pointer) | confirmed | `face_detection_yunet_2026may.onnx` LFS size 229,738; "default model with dynamic input shape". MIT LICENSE. |
| 11 | BlazeFace short-range | Apache-2.0 (secondary); 128×128 | developers.google.com …/face_detector (updated 2026-12-14); huggingface.co/litert-community/MediaPipe-FaceDetector-BlazeFace-Short-Range (mod 2026-11-19) | confirmed | Now primary: Apache 2.0 "in the bundled upstream Google model-card PDF". 128×128 float16; tflite 229,746 B. |
| 12 | SCRFD / RetinaFace | Code MIT; models NC research only | github.com/deepinsight/insightface README | confirmed | "models trained with these data … are available for non-commercial research purposes only." Licensing by contact. |
| 13 | MediaPipe selfie multiclass | licence "not stated"; 256×256 f32 | developers.google.com …/image_segmenter (updated 2026-12-14); huggingface.co/litert-community/MediaPipe-ImageSegmenter-Selfie-Multiclass (mod 2026-11-19) | **wrong** | Apache-2.0, "Stated as Apache License, Version 2.0 in the bundled upstream Google model-card PDF". 256×256 float32; 16,371,837 B. |
| 14 | Depth Anything V2 | S Apache; B, L, G CC-BY-NC-4.0; 24.8 / 97.5 / 335.3 M | github.com/DepthAnything/Depth-Anything-V2 README | confirmed | Giant listed 1.3B, "Coming soon". |
| 15 | Depth Anything 3 | B 0.12B, L 0.35B, G 1.15B; S, B Apache; L, G NC | github.com/ByteDance-Seed/Depth-Anything-3 README; HF DA3-* cards (mod 2025-11-13 to 2025-12-11) | **changed since** | README: L-1.1 "CC BY-NC 4.0"; its HF card (mod 2025-12-11) says "License: Apache 2.0". DA3MONO/METRIC-LARGE Apache. Small 0.08B. |
| 16 | Video Depth Anything | S Apache; L NC; B not stated; S 24.8M | github.com/DepthAnything/Video-Depth-Anything README; HF VDA-* cards | **wrong** | "Video-Depth-Anything-Base/Large model is under the CC-BY-NC-4.0 license." Small is 28.4M params, not 24.8M. |
| 17 | Depth Pro | "LICENSE terms" unnamed; Depth Pro 2 research-only | github.com/apple/ml-depth-pro → apple-aiml-research (LICENSE, README); huggingface.co/apple/DepthPro LICENSE (mod 2025-02-28) | **wrong** | HF weights: Apple ML Research Model licence, "exclusively for Research Purposes"; excludes "use in any commercial product". GitHub code: Apple sample-code licence. |
| 18 | RAFT | BSD-3-Clause; 5.3M | github.com/princeton-vl/RAFT LICENSE + README | confirmed | Licence confirmed; weights on Google Drive, not stated. 5.3M not on the README (not confirmed). |
| 19 | SEA-RAFT | ≥2.3× faster; licence not read | github.com/princeton-vl/SEA-RAFT README + LICENSE | confirmed | "at least 2.3x faster". Licence now read: BSD 3-Clause (2024 Princeton). Weights on HF, not stated. |
| 20 | RIFE (Practical-RIFE) | MIT | github.com/hzwer/Practical-RIFE README + LICENSE | confirmed | "The content of these links is under the same MIT license as this project." |
| 21 | FILM | Apache-2.0; TF SavedModel | github.com/google-research/frame-interpolation LICENSE + README | confirmed | Repository is archived (read-only). Weights on Google Drive; their licence is not stated. |
| 22 | Real-ESRGAN x4plus | BSD-3; 16.7M; 64 MB | github.com/xinntao/Real-ESRGAN LICENSE; release v0.1.0 assets | confirmed | `RealESRGAN_x4plus.pth` 67,040,989 B (63.9 MiB). Weights licence not stated. |
| 23 | realesr-general-x4v3 | BSD-3; 1.2M; 4.6 MB | same; release v0.2.5.0 | confirmed | 4,885,111 B (4.66 MiB). Weights not stated. |
| 24 | SwinIR | Apache-2.0; M real x4 ONNX ≈61 MB | github.com/JingyunLiang/SwinIR README + LICENSE; release v0.0 | confirmed | Official `…SwinIR-M_x4_GAN.pth` 67,129,861 B; community ONNX not opened. README: "Please also follow their licenses" (Swin, KAIR). |
| 25 | NAFNet | MIT; 115.98M vs 67.9M | github.com/megvii-research/NAFNet LICENSE; huggingface.co/qualcomm/NAFNet-DeNoise (mod 2026-12-02) | confirmed | "Number of parameters: 115.98M" at 256×256. LICENSE also carries BasicSR's Apache-2.0. 67.9M source not opened. |
| 26 | SCUNet | Apache-2.0 (secondary) | github.com/cszn/SCUNet LICENSE; github.com/cszn/KAIR release v1.0 | confirmed | Now primary (LICENSE file). Weights ≈72 MB each; weights licence not stated. |
| 27 | LaMa (big-lama) | Apache-2.0 | github.com/advimman/lama LICENSE + README | confirmed | Code Apache-2.0. README links HF smartywu/big-lama (tag apache-2.0) and Google Drive; weights licence not stated by publisher. |
| 28 | MI-GAN | MIT | github.com/Picsart-AI-Research/MI-GAN LICENSE + LICENSE-WEIGHTS | confirmed | Both MIT, "Copyright (c) 2024 Picsart AI Research (PAIR)". |
| 29 | SD 1.5 inpainting | CreativeML OpenRAIL-M; 2,035 MiB f16 pipeline | huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting card + tree (mod 2024-09-06) | confirmed | Card still says "The model is intended for research purposes only." UNet fp16 1,719,154,104 B. |
| 30 | SD 3.5 Medium | Community licence, commercial below $1M; 2.5B | huggingface.co/stabilityai/stable-diffusion-3.5-medium HTML card (mod 2026-12-10) | confirmed | "Free for … commercial use for organizations or individuals with less than $1M in total annual revenue." 2,469,663,936 params BF16. |
| 31 | FLUX.1 [schnell] | Apache-2.0; 12B | huggingface.co/black-forest-labs/FLUX.1-schnell HTML card (mod 2026-11-19) | confirmed | "can be used for personal, scientific, and commercial purposes." 11,891,178,560 params BF16. Files behind a contact gate. |
| 32 | FLUX.1 Fill [dev] | non-commercial; 12B | huggingface.co/black-forest-labs/FLUX.1-Fill-dev API card data (mod 2026-11-19) | confirmed | Licence name `flux-1-dev-non-commercial-license`; 11,902,391,360 params. LICENSE.md behind gate (R13c read the [dev] text). |
| 33 | Wan2.1 T2V 1.3B | Apache-2.0; 8.19 GB VRAM; text encoder size not read | huggingface.co/Wan-AI/Wan2.1-T2V-1.3B card + tree (mod 2025-03-01) | confirmed | "requires only 8.19 GB VRAM". Filled: T5 encoder `…umt5-xxl-enc-bf16.pth` 11,361,920,418 B; DiT 1.419B params f32 (5.68 GB). |
| 34 | Whisper | MIT; tiny 39M … large 1550M, turbo 809M (card 798M) | github.com/openai/whisper README; huggingface.co/openai/whisper-large-v3-turbo | confirmed | "Whisper's code and model weights are released under the MIT License." Turbo safetensors 808,878,080 params; "798M" not found. |
| 35 | Moonshine | MIT; tiny 27M, base 61M | huggingface.co/UsefulSensors/moonshine-tiny → moonshine-ai/moonshine-tiny (mod 2025-01-30); github.com/moonshine-ai/moonshine LICENSE | **changed since** | Publisher moved to moonshine-ai (URLs redirect). MIT holds, except "legacy non-streaming models for languages other than English" (non-commercial). 27.1M / 61.5M. |
| 36 | Parakeet TDT 0.6B v2 | CC-BY-4.0; "NVIDIA pages name other licences"; 600M | huggingface.co/nvidia/parakeet-tdt-0.6b-v2 card (mod 2026-11-19) | confirmed | Only CC-BY-4.0 found: "ready for commercial/non-commercial use". `.nemo` 2,472,222,720 B. A v3 exists (mod 2026-08-05). |
| 37 | DeepFilterNet3 | MIT or Apache-2.0; ≈2.1M | github.com/Rikorose/DeepFilterNet README | confirmed | "All code and model weights in this repository are dual-licensed". 2.1M and 0.19 RTF not on pages read. |
| 38 | HT-Demucs v4 | MIT; 42M (GGUF page) | github.com/facebookresearch/demucs README + LICENSE; huggingface.co/cstr/htdemucs-GGUF | confirmed | MIT. Repo archived: "this repository is not maintained anymore", fork at adefossez/demucs. 42M on third-party card. |
| 39 | RNNoise | BSD-3-Clause | gitlab.xiph.org/xiph/rnnoise COPYING; GitHub mirror README | confirmed | BSD-style COPYING (Xiph, Mozilla, Amazon). Models fetched by autogen.sh, "trained using only the publicly available datasets". |
| 40 | Open-Unmix | Code MIT; UMX-L CC BY-NC-SA 4.0; UMX-HQ MIT (third party) | github.com/sigsep/open-unmix-pytorch README; zenodo.org records 3370489 and 5069601 | confirmed | UMX-HQ MIT is on the publisher's own Zenodo record (2019-08-14), not third party. UMX-L record cc-by-nc-sa-4.0. |
| 41 | Beat This! | MIT; 20.3M, small 2.1M | github.com/CPJKU/beat_this README + LICENSE | confirmed | "The code and the published model weights are released under the MIT license." 78 MB / 8.1 MB per model. |
| 42 | DDColor | Apache-2.0 (official card) | github.com/piddnad/DDColor LICENSE; huggingface.co/piddnad/DDColor-models (mod 2024-01-22) | confirmed | Filled: full `.pth` 911,950,059 B; tiny 220,393,145 B. |
| 43 | DeOldify | MIT (mirrors) | github.com/jantic/DeOldify README + LICENSE | confirmed | Primary page: weights "are trained by ourselves and are released under the MIT license." Repo archived. |
| 44 | SigLIP base p16-224 | Apache-2.0; ≈0.2B | huggingface.co/google/siglip-base-patch16-224 (mod 2024-09-26) | confirmed | 203,155,970 params. |
| 45 | Qwen2.5-1.5B-Instruct | Apache-2.0; 1.54B; vocab 151,936; 3B research | huggingface.co/Qwen/Qwen2.5-1.5B-Instruct card + config; Qwen2.5-3B-Instruct LICENSE | confirmed | 1,543,714,304 params; hidden 1,536 (D29's recollection holds); embeddings tied. 3B: "Qwen RESEARCH LICENSE AGREEMENT". |

**Counts:** confirmed 39 · wrong 4 (CorridorKey, MediaPipe selfie multiclass, Video Depth Anything, Depth Pro) ·
changed since 2 (Depth Anything 3, Moonshine) · not opened 0. Every row's main page opened. Sub-claims not opened
are listed in §6.

## 2. Class changes

D29's class is an operator class (A fit, B substitution, X blocked, ? unknown). Page facts change one of them; the
rest are licence or size overlays that D29's §1 and §9 rely on.

| Model | D29 class | New class | Reason |
|---|---|---|---|
| MediaPipe selfie multiclass | ? | **B** (on paper) | Licence settled (Apache-2.0), input 256×256 f32, TFLite 16.4 MB: the same TFLite → ONNX conversion D29 accepts for BlazeFace. Needs `craft-ext check`. |
| Depth Pro | ? | ? ops; **licence-blocked** for shipping | HF weights are research-only (Apple ML Research Model licence). Ops are irrelevant until Apple grants a commercial licence. |
| CorridorKey | ? | ? ops; **licence-blocked** without agreement | Licence bars redistribution in a product and requires a written agreement for commercial software. |
| Wan2.1 1.3B | X | X, and **size-blocked** confirmed | T5 encoder 11.36 GB bf16 alone is 2.6× the 4 GiB pack; DiT f32 5.68 GB. |

Effects on D29's text:
- §1 "Commercial alternatives exist for every task except face parsing/skin" is wrong: MediaPipe selfie multiclass
  (face-skin and body-skin classes) is Apache-2.0. §9 T4 can move from **U** to **H on paper**, pending conversion.
  Its card puts "surveillance or identity recognition" out of scope; a skin mask is neither.
- §1 lists "Depth Anything V2/V3 Large … non-commercial": partly changed. DA3MONO-LARGE and DA3METRIC-LARGE (0.35B)
  are Apache-2.0 on both README and card, so a commercial Large-class monocular depth model exists. DA3-LARGE-1.1 is
  disputed between README (NC) and card (Apache); treat it as NC until the publisher resolves it.
- §9 T5 "VDA Small (Apache-2.0)" holds; VDA's 24.8M in §4 and the §6.2 sizing use the wrong count (28.4M).

## 3. Disagreements with R13c

No licence finding in R13c is contradicted. Refinements:
- **ViTMatte (R13c C5, "weights not stated")**: the publisher's HF card for the Composition-1k weights carries
  `apache-2.0`, while GitHub says MIT. A tag, not licence text, but it is the publisher's account.
- **BiRefNet (C4, "weights not stated")**: the author's HF weights repo carries `mit` (tag only), matching GitHub.
- **RMBG-2.0 (C9)**: same substance; the HF tag changed from a CC tag to `other` / `bria-rmbg-2.0`, linking the CC
  BY-NC 4.0 deed, and the card now offers a paid self-hosted licence.
- **LaMa (M1)**: the README now also points to a Google Drive folder ("All yandex dist links went bad"); the HF link
  R13c cites is still there.
- R13c did not read Open-Unmix UMX-HQ, DeepFilterNet, Beat This!, DeOldify, MediaPipe, Depth Pro, DA3 or VDA; their
  licences above are new.

## 4. The 8 unknown rows

| Model | Public pages settle | Only the rights holder or owner can settle |
|---|---|---|
| CorridorKey | Licence: CC BY-NC-SA 4.0 + Corridor terms; no repackaging or resale; commercial integration needs written agreement; optional GVM (BSD-2) and VideoMaMa (CC BY-NC, SAI checkpoints) modules. | Whether Corridor Digital would license integration in a plugin, at what cost. Owner: whether to ask. Ops still unread. |
| MatAnyone | S-Lab 1.0, non-commercial; commercial "contact the contributor(s)". | A commercial licence from NTU S-Lab. Ops (memory propagation) unread. |
| Cutie | Code MIT; RITM GUI code separate; weights by script, licence not stated. | Weights licence: the author. Ops: a graph read. |
| MediaPipe selfie multiclass | Apache-2.0 via Google card; 256×256 f32 TFLite, 16.4 MB; six classes incl. face-skin. | Conversion fit (`craft-ext check`). Owner: people-data policy for skin masks. |
| Depth Anything 3 | S (0.08B), B (0.12B), MONO/METRIC-LARGE Apache-2.0; G, NESTED NC; L-1.1 disputed. | ByteDance: which licence governs DA3-LARGE-1.1. Input size and ops: a graph read. |
| Depth Pro | HF weights research-only; GitHub code Apple sample-code licence; checkpoint 1.90 GB. | A commercial licence from Apple. "Depth Pro 2 research-only" was not found on pages read. |
| FILM | Code Apache-2.0; repository archived; weights on Google Drive, licence not stated; TF SavedModel. | Weights licence: Google. Ops: a converted graph. |
| RNNoise | BSD-style COPYING; models trained only on public datasets, fetched by autogen.sh. | Owner: whether a guest-code DSP model counts as a plugin model; no licence question left. |

## 5. For the owner

**Terms that forbid commercial use or redistribution (as read):**
- RMBG-2.0 (CC BY-NC 4.0; BRIA agreement or paid licence).
- MatAnyone (S-Lab 1.0, non-commercial).
- CorridorKey (CC BY-NC-SA 4.0 + no repackaging; written agreement for commercial software).
- InsightFace SCRFD / RetinaFace models (non-commercial research only).
- Depth Anything V2 Base / Large / Giant; Video Depth Anything Base / Large; DA3 Large / Giant / Nested (CC BY-NC 4.0).
- Depth Pro weights on HF (Apple ML Research Model licence, research only).
- FLUX.1 Fill [dev] (FLUX.1 [dev] Non-Commercial License).
- Open-Unmix UMX-L weights (CC BY-NC-SA 4.0).
- Qwen2.5-3B (Qwen Research License); Moonshine legacy non-English models (Moonshine Community License, non-commercial).
- Conditional: SD 3.5 Medium (free below $1M annual revenue, enterprise licence above; whose revenue counts when a
  user runs a plugin is a question for counsel). SD 1.5 inpainting: OpenRAIL-M use restrictions must pass on, and the
  card says "research purposes only". Robust Video Matting: GPL-3.0 code, weights unstated.

**Weights need their own licence check (publisher states none, or only a tag):** RVM, Real-ESRGAN (both rows), RAFT,
SEA-RAFT, SwinIR, SCUNet, NAFNet, LaMa (third-party host tag), FILM, Cutie, BiRefNet (tag), ViTMatte (tag conflicts
with MIT file), DDColor (tag).

**Explicit weight grants from the publisher:** MI-GAN, MODNet, SAM 2.1, Whisper, Practical-RIFE, Depth Anything V2
Small, VDA Small, DA3 Small / Base / MONO-LARGE / METRIC-LARGE, DeepFilterNet, Beat This!, DeOldify, Open-Unmix
UMX-HQ, Moonshine (English), YuNet, MediaPipe BlazeFace and selfie multiclass, Parakeet (CC-BY-4.0: attribution),
FLUX.1 [schnell], SigLIP, Qwen2.5-1.5B, Wan2.1.

**Three safest defaults for a first shipped model plugin** (explicit publisher weight licence, permissive, small,
class A, no people-data question):
1. **Depth Anything V2 Small**: Apache-2.0 weights stated in the README; 24.8M params; class A at 518².
2. **MI-GAN**: MIT code and a separate MIT LICENSE-WEIGHTS; official ONNX pipeline; class A.
3. **MODNet**: Apache-2.0 over "code, models, and demos"; 25.9 MB ONNX; class A. Portrait matting raises the
   people-data policy question; if that is unwelcome, Beat This! (MIT code and weights, 8.1 MB small, class B) is
   the next choice.

## 6. Not opened or not confirmed

- Gated files: RMBG-2.0, SD 3.5 Medium, FLUX.1 [schnell] and Fill [dev] licence files (the public card pages were
  read).
- Sub-claims not checked: OpenVINO RVM card (3.74M), SwinIR community ONNX size, NAFNet 67.9M source, RAFT 5.3M,
  DeepFilterNet3 2.1M and 0.19 RTF (abstract page only), Composition-1k dataset terms, WhisperKit timing dataset,
  Apple Core ML DA-V2 timing page (card metadata only), the BiRefNet ONNX and LaMa ONNX community exports in §5.1.
- Not tried: the ONNX operator pages (operators, not model claims).
- No page failed to open. Three GitHub URLs redirect: apple/ml-depth-pro → apple-aiml-research/ml-depth-pro,
  usefulsensors/moonshine → moonshine-ai/moonshine, QwenLM/Qwen2.5 → QwenLM/Qwen3.
