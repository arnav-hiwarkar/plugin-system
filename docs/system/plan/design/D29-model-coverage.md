# D29 · Learned models: what the inference contract can host

> **Integrator note (Fable, 15 December 2026).** Task D29 (Opus 5.5 High, Mac), written 07:24 UTC. 45 models against
> the inference contract. **The author could not open pages**: every public claim is "excerpt only", and licence
> statements defer to [R13c](R13c-licences.md). Operator needs are inferred from architectures, not read from graphs.
> Checked on receipt: no private paths, line lengths, links. One table row exceeds 120 characters. A primary-page
> check (R29) is queued before any row here is used for a decision. **Delivered, not accepted.** Findings are tracked
> in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task D29 · research draft, not reviewed; public pages, source reading and arithmetic only.
Model and inference researcher for the EC/FC/PC plugin SDK. Nothing was built, downloaded, converted or run. "Hostable
on paper" below means a design-level fit to `craft-nn-1`; it is never plugin capability, and no native editor
feature (EffectCraft Roto Brush, FilmCraft speech, PhotoCraft content-aware fill) is credited.

## 0. Access, inputs and labels

**Page access: this run could not open web pages.** It had web search only; the page reader exists only as a child
agent, which the brief forbids. The first-step ONNX operator page (https://onnx.ai/onnx/operators/) was seen as a
search excerpt. **Every public claim below is "excerpt only"**: read on 15 December 2026 from a search excerpt of the
URL given in the same row or line. Licence statements are **as read by D29, see R13c**; none is a cleared right.

Inputs confirmed by command at plugins-home `946c1c9`: D13c (636 lines), D04 r2 (184), D14 (501), D16 (541), LIMITS
rows L-010, L-018, L-019, the three pass-1 lists (100 products each), the audit D05a and the check R10.
**One input differs:** the frozen case sample is at `docs/system/plan/design/cases.tsv` (300 cases), not
`docs/system/plan/cases.tsv`. Same commit, same name, one directory down; I treated it as the intended file.
D13c defers the exact operator set to `docs/system/compute.md` ("Tensor rules for craft-nn-1"), read at the same
commit; §3 extracts it. `docs/system/limits.md` at the same commit gives the numeric limits.

Number labels: **[c]** cited (URL in the row, excerpt read 15 Dec 2026) · **[a]** arithmetic shown or reproducible
from cited inputs · **[e]** estimate (method stated) · **[d]** from the design docs at `946c1c9`.
GiB = 2³⁰ bytes, GB = 10⁹. Parameter counts → bytes: f16 = 2 B, f32 = 4 B, i8 = 1 B per weight [a].

## 1. The answer

- **Operators are not the main blocker.** `craft-nn-1` admits `GridSample`, `LSTM`, `GRU`, `TopK`, `NonZero`,
  `ScatterND`, bounded dynamic shapes and retained tensors, and the host supplies short-time transforms, mel bands,
  tokenisation and box suppression [d]. Of 45 models examined, 16 fit as is, 16 fit with a named substitution,
  5 need an excluded operator or a missing host transform, and 8 are unknown (§5.2).
- **BiRefNet is not operator-blocked.** `DeformConv` is excluded, but compute.md itself names a decomposition into
  admitted sampling and convolution, and public exports replace it with per-tap `GridSample` [c]. Cost: about 9×
  feature memory at each deformable layer [a]. Its blocker is resolution and people-data policy, not the operator.
- **Strict operator blockers are audio and FFT.** Inverse STFT (no host transform is named) blocks the offline voice
  clean-up models; in-graph DFT blocks LaMa; a 3-D convolution blocks local video generation.
- **The binding limits at UHD are allocation caps, not RAM.** `device.step.alloc` is 256 MiB by default and at most
  2 GiB per inference request [d]. One 64-channel f16 feature map at UHD is 1,012.5 MiB [a]; two live is 2,025 MiB.
  Every full-resolution convnet must tile at UHD on every machine; global models (depth, saliency, ViTs) must run at
  model resolution and upsample.
- **Licences block the quality tiers**: Depth Anything V2/V3 Large, Video Depth Anything Large, RMBG-2.0, MatAnyone,
  CorridorKey, InsightFace detectors, FLUX.1 Fill [dev], Open-Unmix UMX-L (all non-commercial as read).
  Commercial alternatives exist for every task except face parsing/skin and astro-specific removal, where none was read.
- **Size blocks generative models**: SD 3.5 Medium (5.0 GB f16 > 4 GiB pack), FLUX.1 (24 GB f16), Wan2.1's text
  encoder; SD 1.5 inpainting is the only generative fill model that fits pack and pool on paper at 16 GB [a].
- **Temporal work needs host changes**: the generated-media store (L-019), decoded-frame identity and an in-order Job
  lane. Live audio needs inference inside processors, which the contract forbids.

## 2. Product demand

Source: `cases.tsv` (300 cases) and pass-1 `ae.tsv`, `pr.tsv`, `ps.tsv` (T- ids are pass-1 only). A product is
listed when its main function, as described in the case or list row, needs a learned model. Cadence: **F** per frame,
**W** window of frames or clip-sequential, **C** once per clip, **I** once per image, **L** live audio stream.

| # | Task | Products (ids) | Cadence | Notes |
|---|---|---|---|---|
| T1 | Video matting, rotoscoping, neural keying | AE013 Goodbye Greenscreen, PR055 FxFactory Background Remover, T-AE-001 CorridorKey; AE005 Silhouette (ML tools secondary) | F or W | AE013 names BiRefNet (audit). CorridorKey is a learned green-screen keyer. |
| T2 | Subject, sky and cutout selection | PC007 Luminar Neo (sky), PC059 Beauty Retouch (host auto-selections), PC107 PiXimperfect Compositing (cutout model), T-PS-012 remove.bg (cloud service), PC036 AKVIS SmartMask (learned mode unverified) | I | remove.bg is a service: policy-blocked as an integration, task still has a local route. |
| T3 | Face detection and tracking | AE014 Blace, PR056 FxFactory Face Blur | F + W (tracks) | Exclusions must hold through a crossing (audit). |
| T4 | Face landmarks, skin mask, neural retouch | AE035/PR042 Beauty Box Video, PC117 Beauty Box Photo, PC011 ON1 Portrait AI, PC015 Portraiture, PC018 PortraitPro, PC019 Perfectly Clear, PC021 Retouch4me Heal, PC022 Retouch4me Dodge & Burn, PC023 Retouch4me Frequency Separation | F (video) / I | 9 products, 10 ids. Learned-ness of Beauty Box and Portraiture skin masks is not verified. |
| T5 | Depth and relighting | AE015 Depth Scanner 2, T-AE-082 AI Relight, PC007 Luminar Neo (relight) | F + W (stability) | AE015's full version adds a temporal stability model (audit). |
| T6 | Optical flow, interpolation, retime | AE038/PR046 Twixtor | F (2-frame) | "Learned motion estimation" option. RSMB (AE039/PR047), Mercalli (PR044) are classical: excluded. |
| T7 | Upscaling and super-resolution | AE044 REZup, AE045 ScaleUp, AE046 Neural Enhancement Suite, PC001 Topaz Photo AI, PC002 Gigapixel, PC009 ON1 Resize AI, PC039 AKVIS Magnifier, T-PS-006 Magnific (cloud, generative), PR100 Topaz for Premiere (cloud) | F / I | 9 products. Two are service integrations. |
| T8 | Denoise, deblur, restoration | PC001 Topaz Photo AI, PC010 ON1 NoNoise AI, PC040 AKVIS Noise Buster, T-PS-008 NoiseXTerminator, AE046 Neural Enhancement Suite, PC109 StarXTerminator, T-PS-013 Retouch4me Clean Backdrop | I / F | 7 products. PC010 also needs a pre-demosaic raw point (audit: host change). Neat Video, Noiseware, Neat Image are classical: excluded. |
| T9 | Object removal and inpainting | PC109 StarXTerminator (star removal), PC021 Retouch4me Heal (blemish), T-PS-013 Retouch4me Clean Backdrop | I | Classical fill (PR051 RE:Fill, PC035, AE004/PR033 Mocha clean plates) excluded. |
| T10 | Generative fill and expand | PC097 ComfyUI, PC098 Auto-Photoshop-StableDiffusion; T-PS-006 Magnific (generative detail) | I | PC097/PC098 drive a local server: policy-blocked (D13c U1, U2) as integrations. |
| T11 | Text or sketch to video, restyle | PR098 Runway, PR099 Higgsfield | C | Cloud services: policy (D13c U3). |
| T12 | Speech to text, phonemes | PR076 PrimCut, T-AE-028 Captioneer, T-AE-046 AutoCaption, PR016 FireCut, T-AE-083 Auto Lip-Sync, PR075 Jumper (speech index) | C | 6 products. Lip-sync needs phoneme timing. |
| T13 | Voice isolation and audio clean-up | PR077 CrumplePop, PR078 Clear, PR079 dxRevive, PR080 DialogueEnhance, PR081 DeRoom, T-PR-002 iZotope RX Dialogue Isolate, T-PR-003 Waves Clarity Vx | L or C | 7 products; PR077, PR078, PR081, T-PR-003 are live inserts in the case or list text. |
| T14 | Music and beat analysis | PR011 BeatEdit | C | Learned-ness unverified; classical onset detection could also serve. |
| T15 | Colour match | none model-backed (PR037, PR049, PR072, PC107 are classical or manual) | — | No row. |
| T16 | Style transfer, colourisation | PC034 AKVIS Coloriage (AI colourise, unverified) | I | Restyle in PR098 counts under T11. |
| T17 | Semantic search (image and phrase) | PR075 Jumper | C (index) | Embedding model plus vector index. |
| T18 | Language-model assistants | T-AE-033 Klutz GPT, T-AE-069 AE GPT, T-AE-059 Linkup Pro | per request | Cloud chat that writes and runs scripts. |

Counts [a]: T1 3 (+1 secondary), T2 5, T3 2, T4 9, T5 3, T6 1, T7 9, T8 7, T9 3, T10 2 (+1), T11 2, T12 6, T13 7,
T14 1, T15 0, T16 1, T17 1, T18 3. **Distinct model-backed products: 59**, AE005 included (PC001, PC007,
PC109, AE046, T-PS-006, T-PS-013, PC021, PR075 appear in two tasks). Excluded as unverified-learned: T-PS-009 GradientXTerminator,
PC110 BackscatterXTerminator, T-PS-016 RetouchLab, PC058 Infinite Unify, T-AE-074 Normal Mapper.

## 3. What `craft-nn-1` allows (from compute.md, limits.md, D13c, D04 r2 at `946c1c9`) [d]

**Import.** Partial ONNX IR; one standard default-domain opset in **7–19**; no local functions, custom imports,
overridable initializers or control flow, refused "before folding, even on a dead branch". Graph `< 2 GiB`
serialized; external tensors only as indexed sibling ranges in the same pack.

**Types.** `F` = f32 or f16; `Q` = i8 or u8; `I` = i32 or i64; `P` = bool. Dense row-major, fixed rank. f16 rounded
once per logical node; accumulation in f32. Refused: f64 inputs, bf16, fp8, nonstandard 4-bit kernels.

**Shapes.** Each dynamic dimension is a shared symbol with inclusive min, max and step. Channels, heads, features,
weights, kernels and ranks are fixed. Shape arguments derive only from constants and bound inputs. A data-dependent
axis needs a declared maximum and returns a count; a counted value may not size an allocation, a crop or a dynamic k.
Convolution `X` is batch, channels, then **one signal axis or two image axes**: there is no 3-D convolution.

**Admitted operators (91 table rows).** `Conv` (incl. computed weights, grouped, depthwise), `ConvTranspose`, `MaxPool`,
`AveragePool`, `GlobalAveragePool`, `BatchNormalization`, `InstanceNormalization`, `LayerNormalization`, `Resize`
(nearest, linear, cubic), `GridSample` (4-D only), `DepthToSpace`, `SpaceToDepth`, `Pad`, `MatMul`, `Gemm`, `Softmax`,
`LogSoftmax`, `Add`, `Sub`, `Mul`, `Sum`, `Div`, `Pow`, `Mod`, `Equal`, `Less`, `Greater`, `GreaterOrEqual`, `And`,
`Or`, `Not`, `Where`, `Relu`, `LeakyRelu`, `Sigmoid`, `HardSigmoid`, `Tanh`, `Erf`, `Exp`, `Log`, `Sqrt`, `Neg`, `Abs`,
`Floor`, `Round`, `Reciprocal`, `Sin`, `Cos`, `Clip`, `ReduceMean/Sum/Max/Min/Prod/L2/SumSquare`, `Constant`,
`ConstantOfShape`, `Identity`, `Shape`, `Size`, `Range`, `Reshape`, `Expand`, `Tile`, `Transpose`, `Flatten`,
`Unsqueeze`, `Squeeze`, `Concat`, `Split`, `Slice`, `Gather`, `GatherND`, `GatherElements`, `ScatterND`,
`ScatterElements`, `TopK` (fixed k), `NonZero` (counted), `CumSum`, `EyeLike`, `OneHot`, `Cast`, `QuantizeLinear`,
`DequantizeLinear`, `DynamicQuantizeLinear`, `MatMulInteger`, `ConvInteger`, `ArgMax`, `LSTM`, `GRU`.
`Einsum` is lowered to `MatMul` and reductions; attention is recognised as its primitives and counted as such.

**Excluded by name.** `If`, `STFT`, `DeformConv`, `Loop`, `DFT`, `MelWeightMatrix`; also "subgraphs, graph branches
and loops, nonstandard domains, training records and in-graph signal transforms" (so `Scan` and Microsoft-domain
`Attention`/`MultiHeadAttention` are out).

**Absent from the table (by diff against the standard set, D29).** Elementwise `Max`/`Min`/`Mean`, `PRelu`,
`HardSwish`, `Elu`, `Selu`, `Softplus`, `Gelu` (opset 20, outside 7–19), `GroupNormalization` (opset 18), `Ceil`,
`Sign`, `Atan`, `Trilu`, `GlobalMaxPool`, `NonMaxSuppression`, `RoiAlign`, `Unique`, random generators. Each has an
exact or near-exact rewrite in admitted operators except `RoiAlign` and `Unique` (§5.1).

**Host transforms (D114).** Resize, pad to a multiple, normalise and layout; "short-time transforms, mel bands,
resampling, tokenisation with package vocabularies, box suppression and mask-to-contour conversion", all pinned.
**Not named:** inverse short-time transform, guided upsampling, SentencePiece/unigram tokenisers by name.

**State.** Session and Job services can retain attention caches, recurrent state, latents and embeddings as opaque
host tensor handles, reused only at a declared edge including self-recurrence; a resumed Job "starts with a fresh
owner and must reconstruct its state from saved data or from an authorized replay".

**Limits.** `model.pack` 4 GiB; `nn.weights` per graph ≤ pack; `nn.tensor` 1 GiB per tensor; `nn.nodes` 16,384 after
conversion; `nn.time` = caller's `call.elapsed` (250 ms preview, 15 s offline Processor, 60 s per Job unit);
`job.elapsed` 10 min per unit; `memory.pool` = ¼ RAM, 1–16 GiB; `device.step.alloc` 256 MiB per step or inference
request, declared up to 2 GiB (against half the adapter budget); `device.texels` 268,435,456 visits per step.
**No inference in audio processors**, including offline blocks; clip analysis is a Job.

Pools [a]: 16 GB RAM → 4 GiB; 32 GB → 8 GiB; 64 GB → 16 GiB (the cap).

## 4. Model supply

Columns: params and size as stated [c] or derived [a]; "in" = native input and tiling; fmt = runtime format on offer
as read; licence as read by D29, see R13c. NC = non-commercial. Ops class from §5.2: **A** fits as is, **B** fits
with named substitution, **X** needs an excluded operator or a missing host transform, **?** unknown.

| Task | Model · publisher | Primary URL | Family | Params · size | In · tiling | Fmt | Licence as read | Ops |
|---|---|---|---|---|---|---|---|---|
| T1/T2 | BiRefNet · ZhengPeng7 | https://github.com/ZhengPeng7/BiRefNet | Swin-L encoder, bilateral decoder with deformable convs | 221M [c, sibling card]; f16 442 MB [a] | 1024² trained; global, tiling changes meaning | ONNX (community, decomposed DCN) | MIT (card tag) | B |
| T1/T2 | RMBG-2.0 · BRIA | https://huggingface.co/briaai/RMBG-2.0 | BiRefNet architecture | as BiRefNet | 1024² | PyTorch, ONNX community | CC BY-NC 4.0; commercial by agreement | B |
| T1 | MODNet · ZHKKKe | https://github.com/ZHKKKe/MODNet | MobileNetV2 + 3 branches, portrait | 6.5M [a from 25.9 MB fp32 ONNX, c] | 512 short side; whole frame | ONNX (third party) | Apache-2.0 (current README excerpt; earlier CC BY-NC-SA) | A |
| T1 | Robust Video Matting · PeterL1n | https://github.com/PeterL1n/RobustVideoMatting | MobileNetV3 + recurrent decoder + guided refiner | 3.74M [c, OpenVINO card] | any; `downsample_ratio`; recurrent | ONNX opset 12 official | Code GPL-3.0; weights not stated | A |
| T1/T2 | SAM 2.1 · Meta | https://github.com/facebookresearch/sam2 | Hiera + prompt/mask decoder + memory attention | T 38.9M, S 46M, B+ 80.8M, L 224.4M [c] | 1024²; prompted; video memory bank | PyTorch; Core ML (Apple), ONNX community | Apache-2.0 (code and checkpoints) | B |
| T1 | ViTMatte · hustvl | https://github.com/hustvl/ViTMatte | ViT + detail capture, needs trimap | not read | any (trimap) | PyTorch, ONNX community | MIT badge / Apache-2.0 card; trained on Composition-1k (NC dataset terms per a third party) | A |
| T1 | CorridorKey · Corridor Digital | https://github.com/nikopueringer/CorridorKey | learned keyer (colour + alpha) | not read | not read | not read | CC BY-NC-SA 4.0 or custom (reports conflict) | ? |
| T1 | MatAnyone · NTU S-Lab | https://pq-yang.github.io/projects/MatAnyone | memory-propagation video matting | not read | video | PyTorch | NTU S-Lab 1.0, NC (D13c, unverified) | ? |
| T1 | Cutie · hkchengrex | https://github.com/hkchengrex/Cutie | object-level memory VOS | not read | video | PyTorch | MIT (index metadata); bundled RITM part separate | ? |
| T3 | YuNet · OpenCV Zoo | https://huggingface.co/opencv/face_detection_yunet | tiny CNN detector | file 229,738 B [c, secondary] | dynamic input (2026may) | ONNX, int8 variant | MIT (model directory) | A |
| T3 | BlazeFace short-range · Google MediaPipe | https://developers.google.com/edge/mediapipe/solutions/vision/face_detector | SSD-style mobile detector | not read | 128×128; near faces only | TFLite | Apache-2.0 (secondary sources only) | B |
| T3 | SCRFD / RetinaFace · InsightFace | https://github.com/deepinsight/insightface | CNN detectors | not read | any | ONNX | Code MIT; all models non-commercial research only | A |
| T4 | Selfie multiclass segmenter · Google MediaPipe | https://developers.google.com/edge/mediapipe/solutions/vision/image_segmenter | mobile segmenter: hair, body-skin, face-skin, clothes | not read | 256×256 f32 | TFLite | not stated in excerpt | ? |
| T5 | Depth Anything V2 · DepthAnything | https://github.com/DepthAnything/Depth-Anything-V2 | DINOv2 ViT + DPT | S 24.8M, B 97.5M, L 335.3M [c] | 518² (multiple of 14); global | PyTorch; Core ML (Apple) | S Apache-2.0; B, L, G CC-BY-NC-4.0 | A |
| T5 | Depth Anything 3 · ByteDance Seed | https://huggingface.co/depth-anything/da3-small | ViT any-view depth | B 0.12B, L 0.35B, G 1.15B [c] | not read | PyTorch; ONNX community | S, B Apache-2.0; L, G CC BY-NC 4.0 | ? |
| T5 | Video Depth Anything · DepthAnything | https://huggingface.co/depth-anything/Video-Depth-Anything-Small | DA-V2 + spatio-temporal head (4 temporal attention layers) | S 24.8M [c, mirror] | frame window; size not read | PyTorch | S Apache-2.0; L CC-BY-NC-4.0; B not stated officially | B |
| T5 | Depth Pro · Apple | https://github.com/apple/ml-depth-pro | multi-scale ViT metric depth | not read | not read | PyTorch | "LICENSE terms" unnamed; Depth Pro 2 is research-only | ? |
| T6 | RAFT · princeton-vl | https://github.com/princeton-vl/RAFT | all-pairs correlation + recurrent update | 5.3M (widely quoted, not confirmed) | 1/8-res all-pairs volume; cannot tile | ONNX (PINTO, OpenCV Zoo) | BSD-3-Clause | A |
| T6 | SEA-RAFT · princeton-vl | https://github.com/princeton-vl/SEA-RAFT | RAFT variant, ≥2.3× faster [c] | not read | as RAFT | PyTorch | not read | A |
| T6 | RIFE (Practical-RIFE) · hzwer | https://github.com/hzwer/Practical-RIFE | IFNet flow + `grid_sample` warp | not read | any; scale 0.5 for 4K usual | PyTorch; community ONNX | MIT (D13c, unverified) | B |
| T6 | FILM · Google Research | https://github.com/google-research/frame-interpolation | feature pyramid + warp + fusion | not read | any | TF SavedModel | Apache-2.0 (index) | ? |
| T7 | Real-ESRGAN x4plus · xinntao | https://github.com/xinntao/Real-ESRGAN | RRDBNet GAN | 16.7M; 64 MB [c, third party] | local; tiles with halo | PyTorch, ONNX community, ncnn | BSD-3-Clause (third-party page) | A |
| T7 | realesr-general-x4v3 · xinntao | https://github.com/xinntao/Real-ESRGAN/blob/master/docs/model_zoo.md | SRVGGNetCompact (PReLU, pixel shuffle) | 1.2M; 4.6 MB [c, third party] | local; tiles | PyTorch, ONNX | BSD-3-Clause (as above) | B |
| T7 | SwinIR · JingyunLiang | https://github.com/JingyunLiang/SwinIR | shifted-window transformer | M real x4 ONNX ≈61 MB [c] | windows of 8; fixed-size exports common | ONNX community (opset 11–12) | Apache-2.0 | B |
| T8 | NAFNet · megvii-research | https://github.com/megvii-research/NAFNet | activation-free U-Net | SIDD w64 115.98M (Qualcomm) vs 67.9M quoted: conflict | local; tiles | PyTorch; Qualcomm export | MIT | A |
| T8 | SCUNet · cszn | https://github.com/cszn/SCUNet | Swin-Conv U-Net, blind real denoise | not read | 256 trained; windows | PyTorch; ONNX community | Apache-2.0 (secondary) | B |
| T9 | LaMa (big-lama) · advimman | https://github.com/advimman/lama | Fast Fourier convolutions | not read; 17,480 raw nodes [d] | 512 export | ONNX community (matrix-FFT rewrite, opset 17/18) | Apache-2.0 (D13c, unverified) | X |
| T9 | MI-GAN · Picsart AI Research | https://github.com/Picsart-AI-Research/MI-GAN | mobile GAN inpainter | not read | 256 / 512; u8 image and mask | ONNX pipeline official | MIT (index) | A |
| T10 | SD 1.5 inpainting · RunwayML lineage | https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting | latent diffusion U-Net | f16 2,035 MiB pipeline [d] | 512; one tile | PyTorch, ONNX | CreativeML OpenRAIL-M (D13c excerpt) | A |
| T10 | SD 3.5 Medium · Stability AI | https://huggingface.co/stabilityai/stable-diffusion-3.5-medium | MMDiT + 3 text encoders | 2.5B [c]; f16 5.0 GB [a] | 1024 | PyTorch | Community licence: commercial below $1M revenue | A |
| T10 | FLUX.1 [schnell] · Black Forest Labs | https://huggingface.co/black-forest-labs/FLUX.1-schnell | rectified-flow transformer | 12B [c]; f16 24 GB [a] | 1024 | PyTorch bf16 | Apache-2.0 | B |
| T10 | FLUX.1 Fill [dev] · Black Forest Labs | https://huggingface.co/black-forest-labs/FLUX.1-Fill-dev | as above, inpainting | 12B (D13c) | 1024 | PyTorch bf16 | Non-commercial (D13c excerpt) | B |
| T11 | Wan2.1 T2V 1.3B · Wan-AI | https://huggingface.co/Wan-AI/Wan2.1-T2V-1.3B | video DiT + causal 3-D VAE + T5 text encoder | 1.3B DiT; 8.19 GB VRAM stated [c] | 480p clips | PyTorch | Apache-2.0 | X |
| T12 | Whisper · OpenAI | https://github.com/openai/whisper | encoder-decoder transformer | tiny 39M … large 1550M, turbo 809M (card 798M) [c] | 30 s log-mel windows | PyTorch; Core ML (WhisperKit), ONNX | MIT (D13c excerpt) | B |
| T12 | Moonshine · Useful Sensors | https://huggingface.co/UsefulSensors/moonshine-tiny | raw-audio encoder-decoder, RoPE | tiny 27M, base 61M [c] | variable length | Keras, ONNX tag | MIT (tiny card) | B |
| T12 | Parakeet TDT 0.6B v2 · NVIDIA | https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2 | FastConformer + TDT (LSTM predictor) | 600M [c] | mel frames | NeMo; Core ML, MLX community | CC-BY-4.0 on HF; NVIDIA pages name other licences | B |
| T13 | DeepFilterNet3 · Rikorose | https://github.com/Rikorose/DeepFilterNet | ERB + deep filtering, GRUs, 48 kHz | ≈2.1M [c] | 20 ms frames, 10 ms hop; streaming | Rust/LADSPA, ONNX partial | MIT or Apache-2.0 | X |
| T13 | HT-Demucs v4 · Meta | https://github.com/facebookresearch/demucs | hybrid time + spectrogram transformer | 42M [c, GGUF page]; f16 84 MB [a] | 7.8 s segments | PyTorch; ONNX community ≈316 MB | MIT | X |
| T13 | RNNoise · Xiph | https://gitlab.xiph.org/xiph/rnnoise | DSP features + 3 GRU layers | not read | 10 ms frames, streaming | C library | BSD-3-Clause | ? |
| T13 | Open-Unmix · sigsep | https://github.com/sigsep/open-unmix-pytorch | spectrogram BiLSTM | not read | STFT frames | PyTorch, ONNX community | Code MIT; UMX-L weights CC BY-NC-SA 4.0; UMX-HQ MIT (third party) | X |
| T14 | Beat This! · CPJKU | https://github.com/CPJKU/beat_this | spectrogram transformer | 20.3M; small 2.1M [c] | T×128 mel, 1,500 frames per 30 s | PyTorch; ONNX community | MIT | B |
| T16 | DDColor · piddnad | https://github.com/piddnad/DDColor | ConvNeXt + dual decoder colouriser | not read | 512 | PyTorch; ONNX tiny fp16 community | Apache-2.0 (official card) | A |
| T16 | DeOldify · jantic | https://github.com/jantic/DeOldify | U-Net + self-attention GAN | not read | render factor | PyTorch | MIT (mirrors) | A |
| T17 | SigLIP base p16-224 · Google | https://huggingface.co/google/siglip-base-patch16-224 | dual ViT image/text | ≈0.2B (mirror) | 224² | PyTorch, ONNX community | Apache-2.0 | A |
| T18 | Qwen2.5-1.5B-Instruct · Qwen | https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct | decoder-only transformer | 1.54B [c]; vocab 151,936 [c] | context tokens | PyTorch, ONNX community | Apache-2.0 (3B is research licence) | B |

45 models, each with a primary URL. No sky-specific, face-parsing or astro star-removal model was read: rows T2 (sky),
T4 (skin) and T8/T9 (astro) rely on general models above and are marked unknown where that matters.

## 5. Operator coverage

### 5.1 The nine named features

| Feature | `craft-nn-1` today [d] | Who needs it | Answer |
|---|---|---|---|
| Deformable convolution | `DeformConv` excluded by name | BiRefNet, RMBG-2.0 | **Fits with substitution.** Per-tap decomposition: k² `GridSample` (bilinear, zero padding) on offset-shifted grids, multiply by modulation mask, `Concat`, one `Conv`. Public exports do exactly this at opset 16–17 because ONNX Runtime lacks a `DeformConv(19)` kernel [c: huggingface.co/moonbox-dev/BiRefNet-ONNX, ZhengPeng7/BiRefNet PR 167 thread]. Cost: k²=9 sampled copies of the input feature: at 256²×256 ch f16 that is 302 MB per layer [a]; node count ≈ +40–60 per layer [e]. Blocks 0 models; slows 2. |
| Grid sample | `GridSample` admitted for 4-D `[N,C,H,W]` with source-opset modes | RIFE, RAFT lookups, DCN rewrite, FILM-style warps | **Admitted.** ONNX lists GridSample at opsets 16, 20, 22 [c: onnx.ai/onnx/operators]; the 5-D (volumetric) form arrives at 20, outside 7–19. Authors must set `align_corners` explicitly: PyTorch warps often use `True`, ONNX defaults to 0 [c: onnx.ai GridSample page]. Blocks 0. |
| Attention variants | No fused op; decomposition recognised, counted as primitives; host slices scores above `nn.tensor` | every ViT, Swin, diffusion, speech and LLM model | **Fits with substitution.** Scaled dot-product, windowed/shifted (`Slice`+`Concat` for roll), relative bias (`Gather` from table), RoPE (`Sin`, `Cos`, `Mul`, `Slice`, `Concat`), cross-attention all decompose. Microsoft-domain `MultiHeadAttention` is refused (nonstandard domain). `Trilu` is absent, so causal masks must be a constant or an input (bytes N² per mask). Score size is the real limit: DA-V2 Small at native UHD would need 3.32 GiB of f16 scores per head per layer [a]; at 518² it is 22.5 MB for all heads [a]. Blocks 0 at model resolution. |
| Dynamic shapes | Bounded symbols (min, max, step); counted outputs with declared maxima; no dynamic k | variable-length speech, detection outputs, any-size convnets | **Fits when bounded.** Whisper and Moonshine need a token-length symbol; detectors need a declared maximum box count. A model whose export uses `Shape`-dependent `Range`/`Reshape` chains fits if the chain is provable. Unbounded autoregressive growth must be guest-driven calls. Blocks 0 of the 45. |
| Control flow | `If`, `Loop`, `Scan`, subgraphs refused | merged Whisper decoders (`If`), unrolled-vs-looped RAFT, diffusion loops, beam search | **Fits with substitution:** split decoder graphs (D13c §5.4), unroll fixed iteration counts into the graph (counts against `nn.nodes`), or let the guest loop over host calls. Cost: per-call overhead and `nn.time` per call. Blocks 0. |
| Recurrent state across frames | Retained tensor handles in a session or Job, self-recurrence allowed; `LSTM`/`GRU` admitted; none in the render plan | RVM (ConvGRU), SAM 2.1 video, Cutie, MatAnyone, DeepFilterNet, streaming ASR | **Job only.** `Op::Infer` in a render plan has no cross-frame state; random-access render cannot replay recurrence (D13c §5.1). V2 Jobs can carry state but need the generated-media store (L-019) to publish results. Resume rebuilds state by replay. |
| Non-maximum suppression | `NonMaxSuppression` absent; host "box suppression" transform with pinned tie order | YuNet, BlazeFace, SCRFD, any detector | **Fits with host transform.** Export without NMS (OpenCV's YuNet demo appears to suppress outside the graph: not read, [e]). One extra service call; deterministic by pinned tie order. Blocks 0. |
| Complex FFT for audio | `STFT`, `DFT`, `MelWeightMatrix` refused; host short-time transforms and mel bands; no complex dtype | Whisper, Parakeet, Beat This! (forward only); DeepFilterNet, Demucs, Open-Unmix (forward **and inverse**); LaMa (FFT inside the network) | **Forward: fits via host.** **Inverse: missing** — no host inverse STFT is named, so spectral-mask enhancement and separation cannot return audio. Complex values travel as two real channels. LaMa's 36 Fourier units sit mid-network [c: othytenk/lama-int4-int8 card]; a host transform cannot serve them without splitting the graph 37 ways. Blocks 4 (3 audio + LaMa). |
| Large embedding tables | `Gather` admitted; `nn.tensor` 1 GiB; `nn.weights` ≤ pack | Whisper, Qwen, SigLIP text tower | **Fits.** Whisper large table 51,865×1,280 f16 = 132.8 MB; Qwen2.5-1.5B 151,936×1,536 f16 = 466.7 MB (hidden size 1,536 is my recollection, not read); even a 128k×4,096 table is 1,050.7 MB, under 1 GiB [a]. The pack cap binds long before the table does. Nearest-neighbour search goes to the scoped vector index [d]. Blocks 0. |

**Other gaps found by diff (§3).** `PRelu` (RIFE, SRVGGNetCompact) → `Relu(x) − α·Relu(−x)`: 3 nodes, exact.
`HardSwish` (MobileNetV3, opset ≥14 exports) → `x·HardSigmoid(x; 1/6, 0.5)`: exact; opset-12 exports already emit
this. Elementwise `Max`/`Min` → `Where(Greater(a,b),a,b)`. `GroupNormalization` → `Reshape`+`InstanceNormalization`
+`Reshape`+affine (exporters at opset ≤17 already do this). `Gelu` → `Erf` form. `GlobalMaxPool` → `ReduceMax`.
`Ceil(x)` → `Neg(Floor(Neg(x)))`. `Softplus` → `Log(1+Exp(x))` (overflow guard needed). **Three-axis convolution**
has no rewrite short of slicing depth into 2-D convs and summing (k_d × more nodes); it is effectively excluded.

### 5.2 Coverage by model [inferred from architecture unless the row cites an export]

- **A, fits as is (16):** MODNet, RVM (opset-12 export), ViTMatte, YuNet, SCRFD/RetinaFace, DA-V2 Small, RAFT,
  SEA-RAFT, Real-ESRGAN x4plus, NAFNet, MI-GAN, SD 1.5 inpainting, SD 3.5 Medium, DDColor, DeOldify, SigLIP.
- **B, fits with named substitution (16):** BiRefNet, RMBG-2.0 (DCN → GridSample); SAM 2.1 (complex RoPE → real
  Sin/Cos; video memory via retained tensors); Video Depth Anything Small (frame window fed by a Job); RIFE,
  realesr-general-x4v3 (PRelu rewrite); SwinIR, SCUNet (roll → Slice/Concat); Whisper, Parakeet, Beat This! (host
  mel; Whisper split decoder); Moonshine, Qwen2.5 (guest decode loop, KV retained, mask as input); BlazeFace (TFLite
  → ONNX conversion); FLUX.1 schnell and Fill (bf16 → f16 cast; f16 numerics unverified).
- **X, needs an excluded operator or missing host transform (5):** LaMa (DFT, or 17,480 > 16,384 nodes in the matrix
  form); Wan2.1 (3-D conv in the causal VAE); HT-Demucs (in-graph STFT/iSTFT; host inverse missing); DeepFilterNet3
  and Open-Unmix UMX-HQ (host inverse STFT missing).
- **?, unknown (8):** CorridorKey, MatAnyone, Cutie, MediaPipe selfie multiclass, Depth Anything 3, Depth Pro, FILM
  (TF graph not read), RNNoise (its pitch and band features are DSP the host does not offer; it can run as guest
  code instead).

### 5.3 Models blocked per missing operator, ranked by products unblocked

| Rank | Missing operator or transform | Models strictly blocked | Products unblocked (task) | Note |
|---|---|---|---|---|
| 1 | Inverse short-time transform (host) | DeepFilterNet3, HT-Demucs, UMX-HQ | 7 (T13) as offline Jobs; the 4 live inserts stay blocked by the audio rule | Forward STFT already exists. |
| 2 | `DFT` in graph, or `nn.nodes` measured by work | LaMa | 0 strict (MI-GAN covers T9 on paper); quality tier for 3 (T9) | D13c J1-U8. |
| 3 | Three-axis `Conv`/`ConvTranspose` | Wan2.1 (and other video VAEs) | 0 strict: T11's 2 products are cloud services (policy) | Also size-blocked (text encoder). |
| 4 | `DeformConv` | none strictly | 0 strict; speed for T1 (3) and T2 (5) | Decomposition costs ≈9× memory at DCN layers. |
| 5 | `PRelu`, `HardSwish`, elementwise `Max`/`Min`, `Trilu`, `GroupNormalization` | none strictly | 0 strict; conversion friction for T6 (1), T7 (9), mobile T1 models | Exact rewrites exist. |
| — | `If`, `Loop`, `NonMaxSuppression`, complex dtype | none | 0 | Guest loop, split graphs, host suppression. |

## 6. Fit

### 6.1 Pack size against 4 GiB (4,294,967,296 B) [a from §4 params]

Fit as f16 unless noted: all image models in T1–T9, T14, T16, T17 are under 700 MB (largest: DA-V2 Large 671 MB,
SAM 2.1 L 449 MB, BiRefNet 442 MB). Speech: Whisper large f16 3,100 MB fits (f32 6,200 MB does not); turbo 1,618 MB;
Parakeet 1,200 MB. SD 1.5 pipeline 2,035 MiB across four packs [d]. Qwen2.5-1.5B 3,080 MB fits.
**Over the cap:** SD 3.5 Medium MMDiT 5,000 MB f16 (i8 2,500 MB would fit); FLUX.1 24,000 MB f16, 12,000 MB i8
(needs ≥3 layer-split graphs even at i8); Wan2.1's DiT fits (2,600 MB) but its T5 encoder size was not read.

### 6.2 Peak memory at UHD

Rules that bind first [d]: `nn.tensor` 1 GiB per tensor; `device.step.alloc` ≤ 2 GiB of new allocations per request
on any machine; pool 4 / 8 / 16 GiB. Weights are charged to the pool (or device budget) separately.
Per-tensor anchors [a]: UHD = 8,294,400 px. RGB f32 frame 94.9 MiB; 16-ch f16 253.1 MiB; 32-ch f16 506.2 MiB;
64-ch f16 1,012.5 MiB (just under 1 GiB); 64-ch f32 2,025 MiB (refused); 192-ch f16 3,037.5 MiB (refused).

| Model class | Whole UHD frame | Tiled or model-resolution route | Pool fit 16 / 32 / 64 GB |
|---|---|---|---|
| Real-ESRGAN x4plus, UHD output from 960×540 | last stages hold two 64-ch f16 UHD maps: 2,025 MiB [a] + weights 33 MB → at or over the 2 GiB request cap: **refused** | 512² output tiles: 33.5 MB per 64-ch map, body 8.4 MB per 148² 192-ch map [a]; ≈100 MB per tile [e] | yes / yes / yes |
| Real-ESRGAN on a UHD input (×4 to 15360×8640) | one 64-ch f16 output map 15.8 GiB [a]: **refused** | tiles only; output itself 15360×8640 RGB f32 = 1.48 GiB [a] must stream to media | tiles yes |
| NAFNet, SCUNet, SwinIR at UHD | widest stage 32–64 ch at full res: 0.5–1.0 GiB per map [a], peak ≥2 maps: **at or over cap** | 512² tiles with receptive-field halo [d rule]; ≈50–300 MB [e] | yes / yes / yes |
| BiRefNet (1024²) on UHD | native UHD inference 4–16× the 1024² activations [e]: **refused**; global context, so tiles alter the result | run at 1024², ≈1–1.5 GiB peak incl. DCN expansion [e]; matte upsampled with a guided filter in a second, tiled graph | yes (declared step alloc ≤2 GiB) / yes / yes |
| SAM 2.1 L (1024²) | as BiRefNet | 1024²; weights 449 MB; activations <1 GiB [e] | yes / yes / yes |
| MODNet, RVM | RVM's refiner at UHD is few-channel; 16-ch f16 map 253 MiB [a]; RVM with `downsample_ratio` 0.125 fits [e] | whole frame | yes / yes / yes |
| DA-V2 S, VDA S, DA3 S/B | native UHD: 42,196 tokens, 3.32 GiB scores per head per layer [a]: **refused** | 518² (DA-V2 S scores 22.5 MB all heads [a]); window of 32 frames at 518² f16 RGB is 51.5 MB [a] vs 2,025 MiB for 32 UHD RGBA16F frames [a] | yes / yes / yes |
| RAFT | all-pairs volume at 1/8: UHD 62.6 GiB f32, 1080p 3.91 GiB f32 / 1.96 GiB f16 [a]: **refused** | ≤1.05 MP (f32) or ≤1.48 MP (f16) per pair under `nn.tensor` [a]; 960×520 → 0.23 GiB [a] | only below ≈1 MP |
| RIFE | two RGB f32 UHD frames 199 MB [a] + 1/4-res features [e]; ≈1 GiB [e] | scale 0.5 for UHD; tiles with large halo alter flow | yes (declared) / yes / yes |
| SD 1.5 inpainting (512) | n/a (crop, D13c) | weights 2,035 MiB [d] + 512² attention 268 MB per layer, 8 heads [a] → ≈3 GiB [e]; at 1024² scores 4.3 GB per layer [a] | tight / yes / yes |
| SD 3.5 Medium | n/a | 5.0 GB f16 weights alone exceed the 4 GiB pool [a] | no / f16 tight, T5 no / yes with i8, T5 doubtful |
| FLUX.1 | n/a | i8 12 GB + T5 4.76 GB i8 (T5 size from my recollection, not read) | no / no / only sequential stages, i8, layer-split |
| Whisper large f16, Parakeet | audio, not UHD | weights 2.89 GiB / 1.12 GiB [a] + KV cache | large tight / yes / yes |
| Qwen2.5-1.5B | n/a | weights 2.87 GiB [a] + KV ≈0.1 GB at 4k tokens [e] | tight / yes / yes |

### 6.3 Time on an Apple-silicon laptop (public figures only)

- DA-V2 Small, Core ML f16 at 518²: **24.58 ms** MacBook Pro M3 Max, **32.80 ms** M1 Max, Neural Engine dominant
  [c: https://huggingface.co/apple/coreml-depth-anything-v2-small]. Not transferable to a wgpu or CPU executor.
- Whisper large-v3 turbo, WhisperKit Core ML: **42.4 tokens/s** on an M2 Pro (one run; others 12.8) [c:
  https://huggingface.co/datasets/argmaxinc/whisperkit-evals-dataset, excerpt; variant and field meaning unclear].
- SD 1.5 at 512²: about 18 s per image on M1 Max, Core ML README, **unverified** [d: D13c §2.1].
- Every other model: **no public figure** for Apple-silicon laptops found. Non-Apple figures seen: SAM 2.1 tiny
  91.2 FPS, large 39.5 FPS on an A100 [c: sam2 README]; DeepFilterNet3 real-time factor 0.19 single-threaded on an
  i5-8250U [c: arxiv.org/pdf/2305.08227]; RVM 172 FPS HD RTX 3090 and RIFE 30+ FPS 720p RTX 2080 Ti [d].

### 6.4 Realistic per frame or offline only [e unless cited]

- **Per frame (V1, live preview ≤250 ms plausible):** face detection (YuNet), depth at 518 (DA-V2 S: 25–33 ms on a
  Neural Engine [c]), portrait matting (MODNet), selfie/skin segmentation, two-frame interpolation at reduced scale.
- **Per frame at export only (tiles, seconds per UHD frame likely):** upscaling, denoise and restoration, BiRefNet
  matting at 1024 plus guided upsample.
- **Offline Job only:** recurrent and memory matting (RVM, SAM 2.1 video), temporal depth, face tracking with
  exclusions, transcription, beat analysis, voice clean-up (until live inference exists), generative fill, search
  indexing. **Not realistic locally:** text-to-video, FLUX-class fill, cloud-grade generative upscaling.

## 7. Temporal models

| Task | Temporal need | Contract route [d] | Gap |
|---|---|---|---|
| T1 video matting | recurrent state (RVM ConvGRU), memory bank (SAM 2.1 ≈7 frames + pointers), MatAnyone memory | V2 Job in decoded source order; retained tensors per frame; result as generated media | Generated-media store missing in EC and FC (L-019); decoded-frame identity (D13e); resume needs replay: RVM warms up from a few frames [e], SAM 2.1 can be re-seeded from a saved mask. |
| T3 face blur | detections per frame plus a track and per-track exclusions | V1 detection is fine; tracking state is a Job | Exclusions held through a crossing need per-run state (audit AE014); people-data policy limits saving tracks. |
| T5 depth | temporal stability: VDA's temporal attention over a frame window | Job feeding a window; D13a `SourceOrdinal(±k)` reads for V1 | A 32-frame window is fine at 518² (51.5 MB [a]) but window reads at UHD cost 2,025 MiB at RGBA16F [a] before resize; the host resize descriptor applies to inputs already decoded. Window size for VDA not read. |
| T6 interpolation | two frames (+ timestep) | V1 with `SourceOrdinal` bases (D13c §5.2) | None for RIFE; RAFT size-blocked above ≈1 MP. |
| T8 video denoise | multi-frame windows (none of the learned products in the sample is video-only) | V1 window reads | D04 r2: a five-frame UHD route exceeds the 256 MiB default and `device.texels` (373,248,000 > 268,435,456 visits) [d]. |
| T12 speech | 30 s windows with overlap; decoder KV state | Job; host mel; retained KV | None on paper beyond split decoders. |
| T13 live voice | streaming GRU state at 10 ms hops | none: no inference in audio processors | Needs a live inference path or an in-guest model; a Wasm interpreter at ≈10× slowdown (D13b) would turn DeepFilterNet's 0.19 RTF into ≈1.9 [a from cited figures]: not real time. |
| T14 beat | 30 s chunks (1,500 frames) | Job; host mel | None. |

**Answers.** Window reads: yes for small windows at model resolution; UHD multi-frame windows hit allocation caps.
Recurrent state: yes inside a Job, never in a render plan. Feature cache: retained handles live for the Job or
session only; across renders only generated media persists. Cancel and resume: cancel between frames works; resume
starts with a fresh owner, so recurrent models need replay or a model that accepts a mask re-prompt.

## 8. Contract changes

Ranked by products unblocked per unit of host cost. Products counted from §2.

| Rank | Addition | Unblocks | Host cost | Sandbox argument | Determinism across GPUs |
|---|---|---|---|---|---|
| 1 | **Generated-media store, decoded-frame identity and an in-order Job lane** (L-019, D13e) — a host change, not an operator | T1 3, T3 2, T5 1, T6 1 = 7 video products for temporal or cached results | Per-editor store, save/relink rules, compression (a 4K 8-bit matte is 11.9 GB raw per minute at 24 fps [a, D13c]) | Data only; no new guest capability | Results are saved, so playback is deterministic after the Job |
| 2 | **Host inverse STFT** (overlap-add, pinned window and hop) beside the existing forward transform, plus a stated complex-as-two-channels convention | T13 7 as offline Jobs; also music separation | Small: one transform, fixtures against the forward one | Pure function on admitted data | Fixed summation order makes it reproducible within float tolerance |
| 3 | **Live audio inference path**: a bounded per-block call from audio processors to small qualified graphs (≤ a few M params, fixed hop), or a qualified in-instance model | T13 live inserts: PR077, PR078, PR081, T-PR-003 | Large: real-time scheduling, priority inversion, glitch handling; R10 has no latency ceiling yet | Same graph rules; no I/O | GPU unsuitable at 10 ms hops; CPU kernels with fixed order |
| 4 | **Convenience operators**: `PRelu`, `HardSwish`, elementwise `Max`/`Min`, `GroupNormalization`, `Trilu`, `GlobalMaxPool` | 0 strict; removes rewrites for T6, T7, mobile T1 | Trivial elementwise kernels and fixtures | None | Exact or single rounding |
| 5 | **`DFT` (opset 17, real/complex as trailing axis 2) with a size bound**, or count `nn.nodes` by work | LaMa quality tier for T9's 3 products | Medium: FFT kernels per backend | Bounded by shape proofs | Float order differs by backend; tolerance fixtures |
| 6 | **Sharded packs and a unified-memory model budget** (D13c U5), plus weight-only i8 for matmuls (`MatMulInteger` exists) | SD 3.5 Medium, SDXL; better T10 quality; T18 3B models | Medium: multi-pack graphs, admission across editors | Unchanged | Unchanged |
| 7 | **`DeformConv` native** | 0 strict; ≈9× less memory at DCN layers for T1/T2 | Medium kernel, bilinear edge cases | None | Same as `GridSample` |
| 8 | **Three-axis convolution** | 0 in this sample (T11 is policy-blocked) | Medium; volumetric memory bounds | None | As `Conv` |

Not needed: a native NMS operator (host suppression exists), control flow (guest loops), larger `nn.tensor` (host
slicing covers attention; convnets tile), a guided-upsample transform (a box-filter guided filter is admitted
`AveragePool`/`Mul`/`Add` and tiles).

**Must stay excluded, and why.** `If`, `Loop`, `Scan` and subgraphs: unbounded or data-dependent work defeats static
admission and shape proofs; the guest already drives iteration. Custom domains and operators: arbitrary native code.
Random-number operators: hidden nondeterminism; the guest supplies seeded noise (D13c §9). String, tokeniser and
sequence types in graph: one pinned host tokeniser instead. f64, fp8, 4-bit until qualified: kernel surface and
unproven numerics. External data by path or URL: the pack is the only source; nothing may download.

## 9. Honest result per task

Classes: **H** hostable on paper with a named licensed model · **HC** hostable only with a contract change · **BL**
blocked by licence · **BS** blocked by size or speed · **U** unknown. Cause classes as the brief.

| Task | Result | Named model (as read) | Blocked part · cause class · owner · deciding test |
|---|---|---|---|
| T1 matting | **H** per frame; **HC** temporal | BiRefNet (MIT) with DCN rewrite; MODNet (Apache-2.0) portraits; SAM 2.1 (Apache-2.0) prompted | Temporal matte and live comp matte · host change (L-019) and policy (people data, audit AE013) · model jobs + gap resolver · hair-band alpha error under a set bound on held-out footage, frame-to-frame flicker bound on a static subject. Neural green-screen (CorridorKey) and RVM · licensing · RL1/R13c · primary licence read. |
| T2 selection | **H** general subject; **U** sky | BiRefNet, SAM 2.1 | Sky-specific quality · missing information · model jobs · IoU against reference sky masks on held-out landscapes. |
| T3 face | **H** detection; **HC** tracks with exclusions | YuNet (MIT) + host suppression | Small/profile recall · missing information · model jobs · missed-face rate under a bound on profiles and small faces. Track state · host change · runtime · exclusion held through a crossing. SCRFD/RetinaFace · licensing. |
| T4 face and skin | **U** | none read with a commercial licence for face parsing or skin; MediaPipe licence not stated in excerpt | Missing information · RL1/R13c then model jobs · a skin mask model with a read commercial licence beats a hue threshold on a held-out set (audit PC015 catch). |
| T5 depth | **H** per frame at 518; **HC** temporal | DA-V2 Small, DA3 Small/Base, VDA Small (Apache-2.0) | Quality tiers (Large, Giant) · licensing · RL1 · ordinal depth and flicker on a held-out moving shot, no supplied depth. Temporal store · host change (L-019). |
| T6 retime | **H** | RIFE (MIT, unverified) with `PRelu` rewrite | RAFT-class at HD+ · size (`nn.tensor`) · kit · interpolated-frame PSNR against held-out real frames at 1080p. |
| T7 upscale | **H** tiled | Real-ESRGAN x4plus (BSD-3), SwinIR (Apache-2.0) | Generative upscalers (Magnific, Topaz Redefine) · policy (cloud) and size · none · detail-band error after 6× down/up (audit PC002 catch). |
| T8 denoise | **H**; **U** astro | NAFNet (MIT), SCUNet (Apache-2.0) | Pre-demosaic denoise · host change (audit PC010). Star removal · missing information (no open model read) · model jobs. |
| T9 inpaint | **H** at 512 | MI-GAN (MIT) | LaMa tier · SDK operation (`DFT`) or limit (`nn.nodes`) · kit · converted count ≤16,384 and seam-free 512 fill (D13c U8). |
| T10 gen. fill | **H** at 512 (local fill as a Job); integrations **policy** | SD 1.5 inpainting (OpenRAIL-M) | PC097/PC098 server integrations · policy · owner decision. SD 3.5 M, SDXL, FLUX · size · kit (sharded packs, model budget) · F-J1 on a 16 GB Mac at ≤8 GiB resident. FLUX Fill dev · licensing. |
| T11 gen. video | **BS** and policy | Wan2.1 1.3B (Apache-2.0) | Cloud products · policy. Local · SDK operation (3-D conv) and size (text encoder) · kit · a 480p 2 s clip inside pack and pool limits. |
| T12 speech | **H** as Job | Whisper (MIT), Moonshine (MIT), Parakeet (CC-BY-4.0 on HF) | Phoneme timing for lip-sync · missing information · model jobs · phoneme boundary error on a labelled set. |
| T13 voice | **HC** offline; **BL** none; live **blocked** | DeepFilterNet3 (MIT/Apache), HT-Demucs (MIT), UMX-HQ (MIT) | Inverse STFT · host change · kit · SI-SDR gain on held-out noisy speech vs a high-pass null (audit PR077 catch). Live inserts · SDK operation · runtime · 10 ms hop with no underrun at a stated buffer on the slowest Mac. |
| T14 beat | **H** as Job | Beat This! (MIT) | Learned-ness of BeatEdit unverified · missing information. |
| T15 colour match | n/a | — | No model-backed product in the sample. |
| T16 colourise | **H** | DDColor (Apache-2.0) | Fit unverified (architecture only) · missing information · model jobs · conversion passes `craft-ext check`. |
| T17 search | **H** with a tokeniser question | SigLIP base (Apache-2.0) + scoped vector index | SentencePiece support in host tokenisation · missing information · kit · same embeddings as reference for a fixed phrase set. |
| T18 assistants | **policy** | Qwen2.5-1.5B (Apache-2.0) fits pack | Product runs generated scripts and uses cloud chat · policy · owner decision. |

Tally [a]: **H** (at least in part) in 13 tasks: T1 per frame, T2 subject, T3 detection, T5, T6, T7, T8, T9,
T10 local fill, T12, T14, T16, T17. **HC** for temporal T1, T3, T5 and offline T13. **BL** only for quality tiers
and named products (CorridorKey, RVM, InsightFace, Large depth, FLUX Fill). **BS** for T11 and large T10 models.
**U** for T4 and the sky and astro parts of T2, T8. **Policy** for T10 integrations, T11, T18 and remove.bg.

## 10. Limits of this draft

- No page was opened; every public number and licence is a search excerpt, several from mirrors. RL1/R13c governs.
- Operator needs are inferred from architectures and public export notes, never from reading a graph. A real export
  can carry surprises (`Shape` chains, unproven dynamic axes, opset 18+ nodes). Each **A** and **B** row needs
  `craft-ext check` on the actual bytes.
- Peak memory rows marked [e] are back-of-envelope (largest live maps × 2–3); none is a scheduled peak (§3.4 rule).
- The 2 GiB request cap and the 1 GiB tensor cap are read from limits.md; whether `device.texels` applies to
  `Op::Infer` work is not stated.
- Not examined: Restormer, HAT, MiDaS, Marigold, IC-Light, OpenCLIP (licence not confirmed), MediaPipe landmarker.

## Sources (search excerpts, read 15 December 2026)

- ONNX operators and versions: https://onnx.ai/onnx/operators/ · https://onnx.ai/onnx/operators/onnx__DeformConv.html
  · https://onnx.ai/onnx/operators/onnx__GridSample.html
- BiRefNet DCN exports and ORT gap: https://huggingface.co/moonbox-dev/BiRefNet-ONNX ·
  https://huggingface.co/spaces/onnx/export/discussions/11
- LaMa exports: https://huggingface.co/Carve/LaMa-ONNX · https://huggingface.co/othytenk/lama-int4-int8
- Depth Anything V2 Core ML timings: https://huggingface.co/apple/coreml-depth-anything-v2-small
- DA3 licences: https://huggingface.co/depth-anything/da3-small · https://huggingface.co/depth-anything/DA3-LARGE-1.1
- RVM parameters: https://docs.openvino.ai/2024/omz_models_model_robust_video_matting_mobilenetv3.html
- Real-ESRGAN sizes (third party): https://huggingface.co/fastforks/compact
- NAFNet parameter conflict: https://huggingface.co/qualcomm/NAFNet-DeNoise
- MODNet ONNX size: https://huggingface.co/Xenova/modnet
- CorridorKey licence reports: https://nofilmschool.com/corridorkey-ai-chroma-keyer
- WhisperKit benchmark data: https://huggingface.co/datasets/argmaxinc/whisperkit-evals-dataset
- DeepFilterNet3 paper: https://arxiv.org/pdf/2305.08227.pdf
- Demucs sizes: https://huggingface.co/cstr/htdemucs-GGUF · https://huggingface.co/StemSplitio/htdemucs-onnx
- SD 3.5 licence: https://huggingface.co/stabilityai/stable-diffusion-3.5-medium · https://stability.ai/license
- Model primary pages: the URL column of §4.
