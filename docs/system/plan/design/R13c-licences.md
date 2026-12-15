# R13c · Licences and pack sizes read on primary pages

> **Integrator note (Fable, 15 December 2026).** Task RL1, Opus 5.5 Medium, last written about 07:13 UTC. A fact check
> on public pages, not legal advice. 39 rows were read in full, 20 in part, 3 were unreadable and 2 are unverified. It
> contradicts D13c on four models and D18 on two codec statements; those chapters are not yet corrected. The
> Blackmagic RAW SDK licence is not on a public page and was not fetched.

15 December 2026 · task RL1 · fact check on public pages, not legal advice. This report checks the licence and size
claims in D13c (plugins-home `e837f7e:docs/system/plan/design/D13c-model-jobs.md`) and in the GR1 draft D18 (sections
G2 formats and codecs, and L1 package size) against the publishers' own pages. Every page was read on 15 December
2026 with a page reader (HTTP fetch of the URL shown). Quotes are verbatim and short. No agreement was accepted, no
form was filled in, nobody signed in, and nothing was downloaded except one public PDF manual (the BRAW SDK manual,
a document, not the SDK). Nothing here says what a court or a licensor would decide.

## 0. Method and status words

- Reader check: https://www.apache.org/licenses/LICENSE-2.0 was read in full (HTTP 200, sections 1–9 and appendix).
- **read in full**: the page that carries the licence text or statement was read to the end.
- **read in part**: the page was read but truncated, rendered client-side, or the statement rests on a GitHub sidebar
  label or an HF licence tag rather than licence text.
- **excerpt only**: seen only in a search result excerpt; the primary page was not read.
- **unreadable**: the page returned 401, 403, 404 or 429, or sits behind a gate. A gate is recorded as the finding.
- A row without a primary URL is **unverified**.
- "Weights" below means the released checkpoint files. "Not stated" means the page names a code licence and says
  nothing about the weights; such weights are not shown to be covered.
- Sizes are as printed on the page (HF prints decimal GB/MB). 4 GiB = 4.295 GB; 512 MiB = 0.537 GB.

## 1. Models, weights and runtimes named in D13c

### 1.1 Licence rows

| # | Item | Licence as read (code / weights) | Primary URL | Status |
|---|---|---|---|---|
| M1 | LaMa (big-lama) | Code Apache-2.0 ("Copyright [2021] Samsung Research"); weights not stated in README; the README's weight host smartywu/big-lama carries HF tag apache-2.0 | https://github.com/advimman/lama/blob/main/LICENSE ; https://github.com/advimman/lama ; https://huggingface.co/smartywu/big-lama | code read in full; weights read in part (tag only, third-party account linked by the README) |
| M2 | SD 1.5 inpainting card | Tag creativeml-openrail-m; card: "The model is intended for research purposes only." | https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting | read in full |
| M3 | CreativeML Open RAIL-M text | "CreativeML Open RAIL-M", "dated August 22, 2022" | https://github.com/CompVis/stable-diffusion/blob/main/LICENSE | read in full |
| M3b | Same text, HF space D13c cites | pdf2htmlEX page, mostly fonts and CSS | https://huggingface.co/spaces/CompVis/stable-diffusion-license/raw/main/index.html | read in part |
| M4 | SD 2 inpainting | Not read: HTTP 401 (login gate). Stability-AI/stablediffusion GitHub and its LICENSE-MODEL returned 404 | https://huggingface.co/stabilityai/stable-diffusion-2-inpainting | unreadable |
| M5 | SDXL inpainting 0.1 | Tag openrail++; body "CreativeML Open RAIL++-M License"; "The model is intended for research purposes only." | https://huggingface.co/diffusers/stable-diffusion-xl-1.0-inpainting-0.1 | read in full |
| M6 | FLUX.1 Fill [dev] card | Gated: "You need to agree to share your Hugging Face information to access this model"; tag flux-1-dev-non-commercial-license | https://huggingface.co/black-forest-labs/FLUX.1-Fill-dev | read in part (public card; files gated) |
| M6b | FLUX.1 [dev] licence | "FLUX.1 [dev] Non-Commercial License v1.1.1" | https://huggingface.co/black-forest-labs/FLUX.1-dev/blob/main/LICENSE.md | read in full |
| M7 | SAM 2.1 | Code and checkpoints Apache-2.0; cc_torch component BSD-3-Clause (LICENSE_cctorch); demo fonts SIL OFL 1.1 | https://github.com/facebookresearch/sam2 ; https://github.com/facebookresearch/sam2/blob/main/LICENSE_cctorch | read in full |
| M8 | Robust Video Matting | Code GPL-3.0 ("Code is re-released under GPL-3.0 license"); weights not stated | https://github.com/PeterL1n/RobustVideoMatting | read in full |
| M9 | MatAnyone | "S-Lab License 1.0" (README: "NTU S-Lab License 1.0"), non-commercial; one licence for the repo, weights not separately stated | https://github.com/pq-yang/MatAnyone/blob/main/LICENSE | read in full |
| M10 | Real-ESRGAN x4plus | Code BSD-3-Clause (copyright 2021 Xintao Wang); weights not stated | https://github.com/xinntao/Real-ESRGAN/blob/master/LICENSE | read in full (licence); weights not stated |
| M11 | Practical-RIFE | MIT; models: "The content of these links is under the same MIT license as this project." | https://github.com/hzwer/Practical-RIFE | read in full |
| M12 | Whisper, large-v3-turbo | "Whisper's code and model weights are released under the MIT License."; card tag mit | https://github.com/openai/whisper ; https://huggingface.co/openai/whisper-large-v3-turbo | read in full |
| M13 | Depth Anything V2 | Code Apache-2.0; Small Apache-2.0; "Depth-Anything-V2-Base/Large/Giant models are under the CC-BY-NC-4.0 license." | https://github.com/DepthAnything/Depth-Anything-V2 | read in full |
| M14 | Open-Unmix UMX-L | Code MIT; UMX-L "the weights are only licensed for non-commercial use (CC BY-NC-SA 4.0)." | https://github.com/sigsep/open-unmix-pytorch | read in full |
| M15 | Cutie | MIT (sidebar); GUI's RITM code "follows RITM's license"; weights not stated | https://github.com/hkchengrex/Cutie | read in part (sidebar label) |
| M16 | RAFT | BSD-3-Clause (sidebar); weights not stated | https://github.com/princeton-vl/RAFT | read in part (sidebar label) |
| M17 | Kokoro-82M (FilmCraft TTS, E13) | Apache-2.0: "With Apache-licensed weights, Kokoro can be deployed anywhere from production environments to personal projects." | https://huggingface.co/hexgrad/Kokoro-82M | read in full |
| R1 | ONNX Runtime | MIT ("Copyright (c) Microsoft Corporation"); ThirdPartyNotices.txt not read | https://github.com/microsoft/onnxruntime/blob/main/LICENSE | read in full (licence); third-party notices unread |
| R2 | ort (Rust) | Apache-2.0 and MIT files (LICENSE-APACHE, LICENSE-MIT); default binary download not stated on repo page | https://github.com/pykeio/ort | read in part |
| R3 | candle | Apache-2.0 and MIT files; "optional MKL support for x86 and Accelerate for macs" | https://github.com/huggingface/candle | read in part (sidebar and README links) |
| R4 | Burn / CubeCL source | "either the MIT License or the Apache License, Version 2.0" | https://github.com/tracel-ai/burn | read in full |
| R5 | Wasmtime (wasi-nn backends) | Apache-2.0 with "LLVM Exceptions to the Apache 2.0 License" | https://github.com/bytecodealliance/wasmtime/blob/main/LICENSE | read in full |
| R6 | wasi-nn spec | No licence shown: no sidebar licence and no LICENSE file in the visible tree | https://github.com/WebAssembly/wasi-nn | read in full; licence not found |
| R7 | OpenVINO | "OpenVINO™ Toolkit is licensed under Apache License Version 2.0" | https://github.com/openvinotoolkit/openvino | read in full |
| R8 | wgpu | Apache-2.0 and MIT files | https://github.com/gfx-rs/wgpu | read in part (sidebar) |
| R9 | Apple Core ML Stable Diffusion | MIT (sidebar; LICENSE.md not read); page truncated at 39,947 of 69,788 chars | https://github.com/apple/ml-stable-diffusion | read in part |
| R10 | PyTorch, WinML (wasmtime backends) | Not read | — | unverified |

### 1.2 Clauses as read

- **OpenRAIL-M (M3).** Distribution: "Use-based restrictions as referenced in paragraph 5 MUST be included as an
  enforceable provision" (para 4). Para 5: "The restrictions set forth in Attachment A are considered Use-based
  restrictions." Outputs: "Licensor claims no rights in the Output You generate using the Model." (para 6).
  Commercial use: not named as allowed or barred; "commercial" appears only in para 10's damages wording.
  Attachment A is headed "Use Restrictions". Code and weights: one licence over the Model.
- **SD 1.5 card (M2).** Card says "research purposes only" and "not fit for product use without additional safety
  mechanisms". It calls itself "a mirror of the now deprecated" RunwayML repository.
- **SDXL card (M5).** Same "research purposes only" sentence. Card states "Model size 3B params", "Tensor type F32".
- **FLUX.1 [dev] (M6b).** §1(c): "Non-Commercial Purpose" applies "only so far as you do not receive any direct or
  indirect payment". §2(a): rights "solely for your Non-Commercial Purposes". §2(d): "You may use Output for any
  purpose (including for commercial purposes), except as expressly prohibited herein." and "We claim no ownership
  rights in and to the Outputs." §3(b): Attribution Notice must be displayed prominently. §4(a)(i) restricts using
  "any data produced by the FLUX.1 [dev] Model" for "any commercial or production purposes" in the context of that
  clause; read with §2(d) by counsel before any claim about commercial outputs. §2(e) requires filtering and an AI
  disclosure. Code may sit under a separate licence ("we may also make available certain elements").
- **SAM 2.1 (M7).** README: checkpoints, demo code and training code "licensed under Apache 2.0". BSD-3 covers only
  the adapted cc_torch component, not an optional SAM 2 part.
- **MatAnyone (M9).** "Redistribution and use for non-commercial purpose"; commercial: "please contact the
  contributor(s) of the work". The README adds "Redistribution and use should follow this license."
- **RVM (M8).** No weights licence; GPL-3.0 code. Speed row "RTX 3090 | FP16 | 172 FPS | 154 FPS" (HD | 4K).
- **Apache-2.0 attribution duty** (applies to M1, M7, M13 Small, M17, R5, R7): §4(d) "must include a readable copy of
  the attribution notices contained within such NOTICE file". MIT and BSD-3 require the copyright notice to be
  retained; BSD-3 also bars endorsement by the authors' names.

### 1.3 Sizes stated on the pages

| Item | Size as printed | vs 4 GiB pack | URL |
|---|---|---|---|
| big-lama.zip | 381 MB | fits | https://huggingface.co/smartywu/big-lama/tree/main |
| sd-v1-5-inpainting.ckpt | 4.27 GB (3.98 GiB) | fits, 0.3 GB spare | https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting/tree/main |
| SD 1.5 inpainting UNet fp16 (.safetensors) | 1.72 GB | fits | same, /tree/main/unet |
| SD 1.5 inpainting UNet f32 (.bin) | 3.44 GB | fits | same |
| SDXL inpainting UNet fp16 | 5.14 GB (4.79 GiB) | **exceeds** | https://huggingface.co/diffusers/stable-diffusion-xl-1.0-inpainting-0.1/tree/main/unet |
| SDXL inpainting UNet f32 | 10.3 GB | exceeds | same |
| FLUX.1 Fill [dev] | "12B params", BF16; files gated | exceeds (D13c's 24 GB not page-checked) | M6 |
| SAM 2.1 hiera large | 898 MB | fits | https://huggingface.co/facebook/sam2.1-hiera-large/tree/main |
| SAM 2.1 hiera tiny | 156 MB | fits | https://huggingface.co/facebook/sam2.1-hiera-tiny/tree/main |
| whisper-large-v3-turbo model.safetensors | 1.62 GB ("0.8B params", F16) | fits | https://huggingface.co/openai/whisper-large-v3-turbo/tree/main |
| Depth Anything V2 Small / Base / Large | 24.8M / 97.5M / 335.3M params | fits | M13 |
| Kokoro-82M kokoro-v1_0.pth | 327 MB (repo 363 MB) | fits | https://huggingface.co/hexgrad/Kokoro-82M/tree/main |
| Real-ESRGAN x4plus, RIFE, RVM, MatAnyone, Cutie, RAFT, UMX-L | not stated (release asset list failed to load for Real-ESRGAN) | unknown | — |

## 2. Further candidates for local inpainting, matting, upscaling and removal

| # | Model | Licence as read (code / weights) | Size stated | Commercial as read | Primary URL | Status |
|---|---|---|---|---|---|---|
| C1 | MI-GAN (inpainting) | Code MIT; weights MIT in a separate LICENSE-WEIGHTS ("Copyright (c) 2024 Picsart AI Research (PAIR)") | not stated | yes, weights explicit | https://github.com/Picsart-AI-Research/MI-GAN ; https://github.com/Picsart-AI-Research/MI-GAN/blob/main/LICENSE-WEIGHTS | read in full |
| C2 | MODNet (portrait matting) | Apache 2.0 over "The code, models, and demos in this repository (excluding GIF files...)" | published size not stated; "only **7M**" is the unpublished demo model | yes, models explicit | https://github.com/ZHKKKe/MODNet | read in full |
| C3 | U²-Net (salient object / background removal) | Apache-2.0 (sidebar); weights not stated | "u2net.pth (176.3 MB)", "u2netp.pth (4.7 MB)" | code yes; weights not stated | https://github.com/xuebinqin/U-2-Net | read in part (sidebar) |
| C4 | BiRefNet (matting, segmentation) | MIT (sidebar); weights not stated | not stated; "5.5G GPU memory is needed for inference in 1024x1024" | code yes; weights not stated | https://github.com/ZhengPeng7/BiRefNet | read in part (sidebar) |
| C5 | ViTMatte S/B (matting) | MIT (badge); weights not stated | not stated | code yes; weights not stated | https://github.com/hustvl/ViTMatte | read in part (badge) |
| C6 | SwinIR (upscaling) | "released under the Apache 2.0 license"; "Please also follow their licenses" for Swin/KAIR code | 11.9M params | code yes; weights not stated | https://github.com/JingyunLiang/SwinIR | read in full |
| C7 | Swin2SR x2 (upscaling) | HF tag apache-2.0, no licence body | 12.1M params, F32 | tag only | https://huggingface.co/caidas/swin2SR-classical-sr-x2-64 | read in part (tag) |
| C8 | Segment Anything (SAM 1) | "The model is licensed under the Apache 2.0 license."; SA-1B dataset under a separate research licence | not stated | yes, model explicit | https://github.com/facebookresearch/segment-anything | read in full |
| C9 | RMBG-2.0 (background removal) | "released under a CC BY-NC 4.0 license for non-commercial use"; weights behind a form and login | "0.2B params" | **no**: "Commercial use is subject to a commercial agreement with BRIA." | https://huggingface.co/briaai/RMBG-2.0 | read in part (card; weights gated) |
| C10 | RMBG-1.4 | "a Creative Commons license for non-commercial use" (no CC version named); tag bria-rmbg-1.4 | 44.1M params | **no** (same commercial-agreement sentence) | https://huggingface.co/briaai/RMBG-1.4 | read in full (card) |
| C11 | ProPainter (video object removal) | "S-Lab License 1.0"; "The code and models are licensed under NTU S-Lab License 1.0." | not stated | **no**: "strictly for non-commercial purposes" | https://github.com/sczhou/ProPainter/blob/main/LICENSE | read in full |

IOPaint (https://github.com/Sanster/IOPaint, Apache-2.0, archived 13 August 2025) lists LaMa, PowerPaint, BrushNet,
AnyText and several SD inpainting checkpoints; each keeps its upstream licence and none was read through it.

## 3. Usable for commercial redistribution, as read

Commercial redistribution of **weights** is stated on the publisher's page for: SAM 2.1 (M7), SAM 1 (C8), Whisper incl.
large-v3-turbo (M12), Practical-RIFE (M11), Depth Anything V2 Small (M13), Kokoro-82M (M17), MI-GAN (C1), MODNet (C2).
Each needs the licence and notices shipped with the pack.

Code licence permissive but weights **not stated** (licence review per pack before shipping): LaMa (host tag says
apache-2.0), Real-ESRGAN, U²-Net, BiRefNet, ViTMatte, SwinIR, Swin2SR (tag only), Cutie, RAFT.

Permitted with use restrictions passed on, but the card itself says research only: SD 1.5 inpainting (OpenRAIL-M),
SDXL inpainting 0.1 (Open RAIL++-M). Not shown usable: SD 2 inpainting (unreadable).

Not usable in a sold plugin as read: FLUX.1 Fill [dev], MatAnyone, ProPainter, RMBG-2.0, RMBG-1.4, Depth Anything V2
Base/Large/Giant, UMX-L, Robust Video Matting (GPL-3.0 code, weights unstated).

## 4. Formats and codecs

| # | Item | What the primary page states | Primary URL | Status |
|---|---|---|---|---|
| F1 | Blackmagic RAW SDK, product page | "freely available and includes a developer SDK so anyone can add support"; "there are no hidden licenses or ongoing fees"; "fully documented and publicly available for all developers on Mac OS, Windows and Linux" | https://www.blackmagicdesign.com/products/blackmagicraw | read in full |
| F2 | BRAW SDK developer page | No licence, EULA, redistribution or patent text; downloads via /support/latest-download/braw-sdk/{mac,windows,linux}, rendered client-side | https://www.blackmagicdesign.com/developer/products/braw/sdk-and-software | read in full (no terms on page) |
| F3 | BRAW SDK manual (September 2026) | No licence or redistribution text found in 7,540 extracted lines | https://documents.blackmagicdesign.com/DeveloperManuals/BlackmagicRAW-SDK.pdf | read in full (no terms) |
| F4 | BRAW SDK licence (redistribution of the runtime libraries, third-party use) | Not on any public page read; it ships inside the SDK download, which this task may not fetch | — | **unverified** |
| F5 | Daniel2 (Cinegy Cinecoder SDK) | "The Cinecoder SDK, or Daniel2 as a part of it, is not open source."; to publish, distribute or sell "you need to license it from us first"; "The SDK comes pre-licensed with a trial license key."; "CUDA, OpenCL or Metal based GPU acceleration and extremely fast CPU fallback mode"; no price listed | https://www.cinegy.com/products/daniel2/ | read in full |
| F6 | H.264 / AVC (Via LA) | PC codec units: "For the first 1 to 100,000 units" "$0.00*"; 100,001–5,000,000 "$ 0.20 ea."; 5,000,001+ "$ 0.10 ea."; "*Available to one legal entity in an affiliated group."; unit = "Decoder, encoder or product consisting of one decoder and one encoder"; cap "$9.75M per year in 2017 and after" | https://www.via-la.com/licensing-2/avc-h-264/ | read in part (first 40k of 66k chars) |
| F6b | URL D18 cites for AVC fees | HTTP 404 | https://www.via-la.com/licensing-2/avc-h-264/avc-h-264-license-fees | unreadable |
| F7 | HEVC (Via LA programme, now VCL Advance) | Acquired by Access Advance on 15 December 2025; "For the first 1 to 100,000 units" "$0.00*", "* available to one Legal Entity in an affiliated group"; then "$0.30 ea." (R1) and "$0.20 ea." (R2); cap "$30,000,000"; "no assurance is or can be made that the License includes every essential patent" | https://www.via-la.com/licensing-2/hevc-vvc/ | read in full |
| F7b | HEVC Advance (Access Advance) | Licenses "patents essential to the HEVC Standard" on FRAND terms; rates sit on subpages not read | https://accessadvance.com/licensing-programs/hevc-advance/ | read in full (no rates on page) |
| F8 | ProRes | "Apple also licenses and certifies ProRes and ProRes RAW for specific third-party products and workflows."; "Using any unauthorized implementation (such as the FFmpeg and derivative implementations) might lead to decoding errors…"; contact ProRes Program Office; no fees or patents stated | https://support.apple.com/118584 | read in full |
| F9 | DNxHR / DNxHD | avid.com codec page 404; avid.com home 403 | https://www.avid.com/products/avid-dnxhr-and-dnxhd | unreadable |
| F10 | AV1 | "Alliance for Open Media Patent License 1.0": "non-sublicensable, perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable"; terminates on patent action over an Implementation (§1.3) | https://aomedia.org/license/patent-license/ | read in full |
| F11 | JPEG XS | No patent, royalty or licensing statement on the JPEG XS page; terms page disclaims accuracy of patent information; patent-pool URL tried was 404 | https://jpeg.org/jpegxs/ | read in full (silent); royalty position **unverified** |
| F12 | OpenEXR | LICENSE.md opens "Copyright (c) Contributors to the OpenEXR Project. All rights reserved." then the three BSD conditions; the file does not print the name "BSD-3-Clause" | https://github.com/AcademySoftwareFoundation/openexr/blob/main/LICENSE.md | read in full |

Notes. The Via LA AVC page lists Blackmagic Design and Avid among licensees in good standing; that says nothing about
terms that would pass to a plugin. Apple's ProRes page lists Cinegy products but not Daniel2.

## 5. Pack and installer sizes

All read 15 December 2026. The kit limits are `package.archive` 512 MiB (0.537 GB) and `model.pack` 4 GiB (4.295 GB).

| # | Product | Publisher | Stated size (verbatim) | Kind of figure | URL | Status |
|---|---|---|---|---|---|---|
| P1 | Cinematic Film Luts Pack | Graphicsgol (Envato) | "File Size 973 KB" | download | https://elements.envato.com/cinematic-film-luts-pack-MXYQK57 | read in full |
| P2 | Epic Cinematic LUTs Pack | aaapresets (Envato) | "File Size 50 MB" | download | https://elements.envato.com/epic-cinematic-luts-pack-elevate-your-films-visual-3W6HJBS | read in full |
| P3 | Sapphire 10.1 for OFX hosts | Boris FX | "10.1 Windows installer (144 Mb)"; "10.1 Mac installer (208 Mb)"; Linux 207Mb | installer | https://borisfx.com/support/documentation/sapphire-v10-for-resolve-nuke-vegas-fusion-studio-scratch-and-other-ofx-products/ | read in full |
| P4 | Sapphire 11.04 for After Effects | Boris FX | "11.04 Windows installer (150 MB)"; "11.04 Mac installer for 10.8 and above (225 MB)" | installer | https://borisfx.com/support/documentation/sapphire-v11-for-after-effects-and-compatible-products/ | read in full |
| P5 | BBC Symphony Orchestra Discover | Spitfire Audio | "0.24 GB" | size row, unlabelled | https://www.spitfireaudio.com/pages/product-comparison | read in part (column order inferred) |
| P6 | BBC Symphony Orchestra Core | Spitfire Audio | "28.2 GB" | same | same | read in part |
| P7 | BBC Symphony Orchestra Professional | Spitfire Audio | "630.3 GB" | same | same | read in part |
| P8 | Topaz Video (model-backed) | Topaz Labs | "Available Internal Storage 45 GB"; varies "by how many models you choose to download" | disk requirement | https://docs.topazlabs.com/topaz-video/system-requirements | read in part (truncated tail) |
| P9 | Topaz Gigapixel (model-backed) | Topaz Labs | "Disk Space on C:/ 55 GB", about 48GB in "/ProgramData"; Mac 43 GB | disk requirement | https://docs.topazlabs.com/topaz-gigapixel/system-requirements | read in part |
| P10 | Topaz Photo (model-backed) | Topaz Labs | "Disk Space on C:/ 60 GB of space", 51GB in "/ProgramData"; Mac "88GB of space" | disk requirement | https://docs.topazlabs.com/topaz-photo/system-requirements | read in part |

Seen only as search excerpts, not counted: Gumroad "SPORT LUT PACK" 1.79 GB and "FILM MEGA PACK" 14.6 GB (pages
returned only titles); Motion Array Action VFX pack 1.48 GB (403); NI Session Strings Pro 2 "36,6 GB compressed" and
Session Strings 2 "11 GB komprimiert" (429). Spitfire Symphony Orchestra: Discover 5.68GB (429). Video Copilot
Element 3D and Red Giant pages state no size.

**Distribution against the limits (P1–P10).**

| Band | Count | Items |
|---|---|---|
| ≤ 512 MiB | 5 | P1, P2, P3, P4, P5 |
| 512 MiB – 4 GiB | 0 read (2 excerpt only: 1.48 GB, 1.79 GB) | — |
| > 4 GiB | 5 | P6, P7, P8, P9, P10 |

Reading: LUT packs and effect installers sit well under 512 MiB. Sample libraries and model-backed tools sit far above
4 GiB; their stated figures are whole installs, so a single content pack inside them is not shown by these pages. The
read sample says nothing reliable about the middle band that L1's proposed 4 GiB code-free pack is aimed at; the two
excerpt figures there (stock VFX footage, a LUT bundle with footage) are unverified.

## 6. Where D13c or D18 differ from the pages

1. **SD 1.5 inpainting "Ship: Yes"** — the card says "intended for research purposes only", the same conflict D13c
   flags only for SDXL. The licence text (M3) itself does not restrict commercial use.
2. **SD 1.5 licence status "excerpt"** — the CompVis LICENSE is now read in full; para 4 confirms the restrictions
   pass on.
3. **SD 2 inpainting** — still unreadable (401); "Likely" has no page behind it. The cited GitHub licence path is 404.
4. **SDXL U5 "[inf] f16 UNet alone likely exceeds one 4 GiB pack"** — the page shows 5.14 GB (4.79 GiB): confirmed,
   no longer an inference. The card states "3B params" in F32, not f16.
5. **FLUX.1 Fill** — licence is "FLUX.1 [dev] Non-Commercial License v1.1.1"; the card is gated. §2(d) allows
   commercial use of Output, but §4(a)(i) also restricts "data produced by" the model for commercial or production
   purposes; "card allows commercial outputs" needs that qualifier.
6. **SAM 2.1 "BSD-3 optional part"** — BSD-3 covers the adapted cc_torch component (LICENSE_cctorch).
7. **MatAnyone "(third-party summary)", unverified** — primary LICENSE read: S-Lab License 1.0, non-commercial.
8. **LaMa "weight mirrors tagged so"** — the README links the weights on HF smartywu/big-lama (apache-2.0 tag,
   381 MB); the publisher's repository states no weights licence.
9. **Real-ESRGAN "Probably"** — code BSD-3 read in full; weights licence not stated. Status → weights not stated.
10. **RIFE, Whisper, Depth Anything V2, UMX-L, RVM** — confirmed on the primary pages; statuses rise to read in full.
11. **Core ML speed "about 18 s per 512² image on an M1 Max (November 2022 table)"** — not on the current
    page as read (part): the only M1 Max row is SDXL 1024² "46" s (July 2023); the 512² table
    (SD 2.1, August 2023) has no M1 Max.
12. **wasi-nn** cited as a shape — the repository shows no licence; fine for a shape, not for copying text or code.
13. **D18 AVC "per legal entity"** — the free tier is "Available to one legal entity in an affiliated group"; the
    cited fees URL is 404.
14. **D18 Daniel2 "needs Windows NVIDIA hardware"** — Cinegy states CUDA, OpenCL or Metal plus a CPU fallback. The
    block is a licence: distribution needs a licence from Cinegy.
15. **D18 BRAW "free and documented"** — the product page supports "freely available" and "no hidden licenses or
    ongoing fees"; the SDK's redistribution terms are on no public page read (F4 unverified).
16. **D18 L1 "Actual pack sizes are unverified (R5)"** — ten sized products now in §5; none of the read ones falls
    in the 512 MiB–4 GiB band.

## 7. Corrections (chapter, place, current text → corrected text)

| Chapter | Line or section | Current text | Corrected text |
|---|---|---|---|
| D13c | §7 table, SD 1.5 row | "CreativeML OpenRAIL-M, restrictions pass on … excerpt … Yes" | "CreativeML Open RAIL-M (22 Aug 2022), use restrictions pass on (para 4) · card says research purposes only · read in full · Unclear" |
| D13c | §7 table, SD 2 row | "CreativeML Open RAIL++-M … unverified … Likely" | "Not read: HF page 401, GitHub licence 404 · unreadable · Unknown" |
| D13c | §7 table, SDXL row | "excerpt" | "read in full; UNet fp16 5.14 GB exceeds a 4 GiB pack" |
| D13c | §7 table, FLUX row | "Non-Commercial; card allows commercial outputs … excerpt" | "FLUX.1 [dev] Non-Commercial License v1.1.1; files gated; §2(d) Output for any purpose, but §4(a)(i) also limits data produced by the model · read in full" |
| D13c | §7 table, SAM 2.1 row | "BSD-3 optional part … excerpt" | "BSD-3 for the cc_torch component only · read in full" |
| D13c | §7 table, MatAnyone row | "NTU S-Lab 1.0, non-commercial (third-party summary) … unverified" | "S-Lab License 1.0, non-commercial · read in full" |
| D13c | §7 table, LaMa row | "Apache-2.0 (code; weight mirrors tagged so) … unverified" | "Code Apache-2.0 read in full; weights not stated by publisher; README host tagged apache-2.0; 381 MB" |
| D13c | §7 table, Real-ESRGAN row | "BSD-3-Clause … unverified … Probably" | "Code BSD-3 read in full; weights licence not stated · Review" |
| D13c | §7 table, RIFE, Whisper, DA V2 rows | "unverified" / "excerpt" | "read in full" (licences as written) |
| D13c | §7 table, RVM row | "excerpt / unverified" | "read in full: code GPL-3.0, weights not stated" |
| D13c | §7 status paragraph | "No page was read in full." | "Pages read in full on 15 Dec 2026 in R13c, except SD 2 (unreadable)." |
| D13c | §6 J1-U5 | "The f16 UNet alone likely exceeds one 4 GiB pack [inf]" | "The f16 UNet is 5.14 GB (4.79 GiB) on its card, above one 4 GiB pack" |
| D13c | §6 J1-U5 | "about 3 B parameters in f16" | "3B parameters (card states F32 tensors; fp16 files exist)" |
| D13c | §2.1 (b) Speed | "about 18 s per 512² image on an M1 Max (November 2022 table) … unverified" | "The current README shows no M1 Max 512² row; its M1 Max row is SDXL 1024², 46 s (July 2023)." |
| D18 | G2, AVC bullet | "after the first 100,000 units a year per legal entity" | "after the first 100,000 units a year, a free tier available to one legal entity in an affiliated group ($0.20, then $0.10 per unit)", link https://www.via-la.com/licensing-2/avc-h-264/ |
| D18 | G2, Daniel2 bullet | "It needs Windows NVIDIA hardware, which no guest can reach (D69)." | "Cinegy's SDK is closed and must be licensed before distribution; it runs on CUDA, OpenCL or Metal with a CPU fallback. Blocked on licence and on a native binary." |
| D18 | G2, BRAW bullet | "Its bundled redistribution terms were not read (R2)." | "Its redistribution terms are on no public page (product page, SDK page, Sept 2026 manual); they ship inside the SDK download. Still unverified." |
| D18 | G2, add | — | "HEVC: Via LA/VCL Advance free for the first 100,000 units per affiliated group, then $0.30/$0.20. AV1: AOM Patent License 1.0, royalty-free with defensive termination. JPEG XS: no public royalty statement found. DNxHR: Avid page unreadable." |
| D18 | L1 Effect | "Actual pack sizes are unverified (R5)." | "Read sizes (R13c §5): LUT packs and effect installers ≤ 225 MB; sample libraries and model-backed tools 28–630 GB installed; no read example in 512 MiB–4 GiB." |

## 8. What stayed unreadable or unverified

SD 2 inpainting card and its GitHub licence; FLUX.1 Fill files (gated); RMBG-2.0 weights (gated); BRAW SDK licence
(inside the SDK download); Avid DNxHR page (404, 403); JPEG XS royalty position (no statement); HEVC Advance rates
(subpages); Real-ESRGAN, RIFE, RVM, MatAnyone, Cutie, RAFT and UMX-L file sizes; ONNX Runtime third-party notices;
the default binary download behaviour of ort; PyTorch and WinML backends; NI, Motion Array and Gumroad pack sizes.
