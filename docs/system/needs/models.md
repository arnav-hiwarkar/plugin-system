# What an inference service must accept for real model-based products

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under
[the spine](../00-spine.md)

This file is research, not a plan of record: it measures what openly published models of each class need, so that
the `craft-nn-1` profile of D66 can be judged against them. Nothing in the design is built.

## 1 Summary

Theme T-10 in [GAPS.md](GAPS.md) lists products that need a trained model: depth, matting, segmentation, upscaling,
denoising, face tools, retiming, rotoscoping, transcription, stem separation, voice tools, text recognition,
tagging, culling and generative fill. The vendors' models are closed. This file studies the best open model of each
class from its model card, paper, repository and, above all, a published ONNX export of it.

For 57 published ONNX graphs across the 16 classes, the operator list, node count, opset, input shapes and weight
size were read straight from the files (section 2 says how). The main results:

- The 57 graphs use 86 distinct standard operators. Twenty-nine of them appear in ten or more classes. Twenty-six
  appear in only one or two classes.
- Opsets run from 7 (PP-OCRv5 mobile recogniser) to 19 (a RIFE export). No graph uses a fused attention operator;
  attention is always MatMul, Softmax and MatMul. Layer normalisation is fused in some exports and spelled out in
  others.
- Three published graphs break `nn.nodes` (16,384) as shipped: BiRefNet (21,968), LaMa (17,480) and BiRefNet lite
  (16,400). All three fall under the limit if `Constant` and `Identity` nodes are not counted.
- Weights: 40 of the 57 graphs carry at most 256 MiB of weights as published, so fit `package.member`. Face restoration,
  NAFNet and the CLIP and SigLIP image encoders sit just over it at f32; at f16 (published for CLIP and SigLIP,
  computed for the others) they fall under it. Large depth, BiRefNet, SAM 2.1 large, SAM 3, Whisper turbo, Parakeet,
  BS-RoFormer, the SigLIP-based aesthetic scorer and Stable Diffusion 1.5 at f16 need a model pack. SDXL inpainting
  does not fit 4 GiB even at f16.
- `nn.tensor` (1 GiB) is reached by activations, not weights: Real-ESRGAN past a 512 × 512 input tile, RAFT
  correlation at 1080p, and unfused attention in Stable Diffusion at 768 × 768. Tiling solves the image cases; the
  attention case needs a fused or sliced attention kernel.
- The awkward operators for a GPU backend are rare but sit in important classes: scatter (BiRefNet's deformable
  convolution, the SAM 2.1 mask decoder), `GridSample` (frame interpolation, optical flow), data-dependent shapes
  (`NonZero`, `TopK` in Grounding DINO and MI-GAN), `If` (Whisper's merged decoder, Silero VAD), `LSTM`
  (diarization, Parakeet, Open-Unmix) and `Einsum` (LaMa, SCUNet).
- Every audio class and every text class needs signal or text processing outside the graph: STFT and mel filter
  banks, tokenisers, beam search, CTC decoding, chunking with overlap-add. Several image classes need non-maximum
  suppression, contour tracing or face alignment.

Section 3 has one row per class. Sections 4 to 6 answer the three questions in the brief.

## 2 Method and terms

**How the graphs were measured.** Each export was read with a small read-only parser that fetched byte ranges of
the published `.onnx` file over HTTPS and decoded the protobuf: node list (including nodes inside `If` and `Loop`
subgraphs), operator histogram, opset imports, graph inputs and outputs with their symbolic dimensions, and the
dtype and size of every initializer. No model was run, converted or installed. Weight sizes below are the published
file sizes (from the repository file listings) unless marked as computed. Every export is linked in its class note
and in section 7. Exports are mostly third-party conversions; where an export changes the model (for example by
moving an STFT out of the graph), the note says so.

**Common core.** These operators occur in nine or more of the 16 classes and are treated as the core in the class
table: `Add`, `Sub`, `Mul`, `Div`, `Pow`, `Sqrt`, `Erf`, `MatMul`, `Conv`, `Softmax`, `ReduceMean`, `Relu`,
`Sigmoid`, `Reshape`, `Transpose`, `Concat`, `Slice`, `Split`, `Gather`, `Shape`, `Unsqueeze`, `Squeeze`, `Expand`,
`Cast`, `Where`, `Equal`, `Pad`, `Resize`, `Constant`, `ConstantOfShape`. The class table lists only operators
beyond this core.

**Computed** means arithmetic from published shapes (for example vocabulary size times hidden width times four
bytes). Such figures are marked "computed" and are not measurements.

**Limits** are those of [limits.md](../limits.md) sections 10 and 11: `package.member` 256 MiB per file,
`model.pack` 4 GiB per pack, `nn.tensor` 1 GiB per tensor, `nn.nodes` 16,384 operators per graph.

## 3 The sixteen classes

Weights are file sizes in MiB as f32 / f16 / i8 where an export at that precision is published; a dash means none
was found. "B, H, W" means batch, height and width are symbolic in the export.

| # | Class | Open models (licence) | Family | Operators beyond the core (measured) | Ranks, types, dynamic dims | Weights f32 / f16 / i8 (MiB) | Input; large inputs | State | Published speed |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Monocular depth | Depth Anything V2 Small (Apache-2.0); Base and Large (CC-BY-NC-4.0) | ViT (DINOv2) encoder, DPT conv decoder | `ConvTranspose` | in 4-D f32 B,H,W; out 3-D, H and W rounded to 14 | S 94.5 / 47.3 / 26.0; L 1,275 / 638 / 331 | 518 default, may be raised; tokens grow with the square of size | none | V1 sizes: 3, 6, 12 ms (S, B, L) on RTX 4090 with TensorRT; 12, 13, 20 ms on V100 |
| 2 | Matting, background removal | BiRefNet and lite (MIT); RMBG-1.4 (non-commercial), RMBG-2.0 (CC BY-NC 4.0) | Swin transformer encoder, conv decoder with deformable conv (BiRefNet); IS-Net conv U-Net (RMBG-1.4) | BiRefNet: `GatherND`, `ScatterND`, `Floor`, `Mod`, `Not`, `Clip`, `Sum`, `Identity`, `LayerNormalization`, `BatchNormalization`, `GlobalAveragePool`; native form needs `DeformConv` (opset 19); RMBG-1.4: `MaxPool` | 4-D f32, fixed 1 × 3 × 1024 × 1024 (BiRefNet); B only (RMBG-1.4) | BiRefNet 928 / 467 / –; lite 214 / 109 / –; RMBG-1.4 168 / 84 / 42 | 1024 × 1024; HR variant trained at 2048, dynamic variant 256 to 2304 | none | BiRefNet 17 FPS at 1024² on RTX 4090, FP16, 3.45 GB |
| 3 | Promptable segmentation | SAM 2.1 tiny to large (Apache-2.0); SAM 3 (SAM License); Grounding DINO tiny (Apache-2.0) for text boxes | Hiera ViT image encoder plus prompt encoder and two-way transformer mask decoder | encoder: `LayerNormalization`, `MaxPool` (SAM 3 adds `ConvTranspose`, `Mod`, `Neg`); decoder: `ScatterND`, `OneHot`, `Range`, `Tile`, `Sin`, `Cos`, `Clip`, `Not`, `GreaterOrEqual`, `LayerNormalization`, `ConvTranspose`; Grounding DINO: `GridSample`, `NonZero`, `TopK`, `CumSum`, `GatherElements`, `EyeLike`, `And`, `Or`, `Not`, `Greater`, `Less`, `Log`, `Sin`, `Cos`, `Range`, `Tile`, `Clip`, `Flatten`, `ReduceMax`, `ReduceSum`, `ScatterND`, `InstanceNormalization` | encoder 4-D f32 fixed 1024 (SAM 3: 1008); decoder points rank 4, labels i64 rank 3, masks out rank 5; points and boxes count dynamic | 2.1 tiny 128 + 20 / 64 + 10 / 50 + 8; 2.1 large 847 + 20 / 424 + 10 / 240 + 8; SAM 3 1,783 + 21 / 891 + 10.5; Grounding DINO tiny 686 / 344 / – | 1024 × 1024 image, resized | image mode none; video mode keeps a memory of 7 frames (`num_maskmem: 7`) | SAM 2.1 91.2 (tiny) to 39.5 (large) FPS on A100 |
| 4 | Super-resolution | Real-ESRGAN x4plus (BSD-3-Clause); SwinIR (Apache-2.0); HAT, SPAN exports | RRDB conv net; Swin or hybrid attention transformers | ESRGAN: `LeakyRelu` (and `Identity`); SPAN: `DepthToSpace`; HAT: `DepthToSpace`, `ScatterND`, `Range`, `Not`, `LeakyRelu`, `GlobalAveragePool` | 4-D f32; ESRGAN H,W dynamic in one export, fixed 64 in another; HAT fixed 256 | ESRGAN 63.9 / 32.2 / –; SPAN 1.6; HAT 153 | any size; tiling built into the reference tool (`--tile`) | none | SwinIR 0.539 s per 256² input on RTX 2080 Ti |
| 5 | Denoising, raw denoising | NAFNet (licence not confirmed); SCUNet (Apache-2.0); Learning to See in the Dark for raw (MIT) | conv U-Nets with gating (NAFNet); Swin-conv U-Net (SCUNet) | NAFNet: `DepthToSpace`, `GlobalAveragePool`, `Mod`; SCUNet: `Einsum`, `ScatterND`, `ScatterElements`, `LayerNormalization`, `ConvTranspose`, `Size`, `Range`, `Identity` | 4-D f32, B,H,W dynamic | NAFNet (GoPro, width 64) 259 / – / –; SCUNet 3.6 graph + 69.8 data | full image; memory grows with pixels, so tiles | none | none found |
| 6 | Face detection, landmarks | YuNet (MIT); RetinaFace, SCRFD (models non-commercial); 2DFAN4 landmarks; MediaPipe Face Landmarker, 478 points | small conv detectors with anchor heads; hourglass heatmap net | detectors: `MaxPool`, `AveragePool`; 2DFAN4: `ArgMax`, `AveragePool`, `BatchNormalization`, `ReduceMax`, `ReduceSum`, `Greater`, `Not`, `Mod`, `Clip`, `Tile` | 4-D f32; YuNet 2023mar fixed 640, 2026may dynamic H,W; RetinaFace and SCRFD H,W dynamic | YuNet 0.2; RetinaFace 16.1; SCRFD-2.5g 3.1; 2DFAN4 93.4 | detector at reduced size; landmarks on a 256 crop | none | YuNet 0.69 (unit not stated) on i7-12700K at 160 × 120 |
| 7 | Face restoration, retouching | GFPGAN 1.4 (Apache-2.0); GPEN; CodeFormer (S-Lab License 1.0); no mature open skin-retouching model found | StyleGAN2 prior with modulated conv; VQ codebook plus transformer (CodeFormer) | GFPGAN, GPEN: `Gemm`, `LeakyRelu`, `ReduceSum`, `Tile`, `Identity` (GPEN adds `ConvTranspose`), and convolutions whose weight comes from another node; CodeFormer: `TopK`, `ScatterElements`, `InstanceNormalization`, `Gemm`, `LeakyRelu`, `ReduceProd`, `Flatten`, `Tile` | 4-D f32 fixed 1 × 3 × 512 × 512; CodeFormer takes an f64 scalar | GFPGAN 324.5; GPEN-512 271.2; CodeFormer 359.5 (f32 only) | aligned 512 face crop | none | none found |
| 8 | Optical flow, frame interpolation | RAFT (BSD-3-Clause); RIFE (MIT); FILM (Apache-2.0, archived) | recurrent refinement with all-pairs correlation (RAFT); conv flow estimator plus warping (RIFE) | RAFT: `GridSample`, `Range`, `InstanceNormalization`, `Tanh`, `AveragePool`, `ReduceSum`, `Tile`; RIFE: `GridSample`, `DepthToSpace`, `ConvTranspose`, `LeakyRelu`, `Clip`, `Range`, `Tile` (4.9 adds `Neg`) | RAFT 4-D f32 fixed 520 × 960, 12 iterations unrolled; RIFE H,W dynamic plus f32 timestep | RAFT-large 20.4; RIFE 4.25 lite 21.6 | full frame; FILM splits big inputs into blocks | none inside one call | RIFE 30+ FPS for 2× 720p on RTX 2080 Ti; 16 ms at 640 × 480 on TITAN X (Pascal) |
| 9 | Video matting, rotoscoping | Robust Video Matting (GPL-3.0); Cutie (MIT); SAM 2 video mode | MobileNetV3 encoder with ConvGRU recurrence (RVM); memory-based object segmentation (Cutie) | RVM: `HardSigmoid`, `GlobalAveragePool`, `AveragePool`, `Clip`, `Tanh`; Cutie: `Gemm`, `LayerNormalization`, `MaxPool`, `ReduceMax`, `ReduceMin`, `ReduceSum`, `ReduceProd`, `Log`, `Greater`, `GreaterOrEqual`, `Not`, `Clip`, `Flatten` | RVM: 4-D f32 or f16, B,H,W dynamic, four state tensors in and out, f32 `downsample_ratio`; Cutie: rank 5 inputs, H,W dynamic | RVM 14.3 / 7.1 / –; Cutie 27.7 shared weights | HD or 4K frames; RVM downsamples inside the graph (0.25 HD, 0.125 4K) | yes: RVM recurrent tensors per frame; Cutie memory bank held by the caller | RVM 172 FPS HD, 154 FPS 4K on RTX 3090 FP16; 104 and 74 on GTX 1080 Ti FP32 |
| 10 | Speech recognition | Whisper base to large-v3 and turbo (MIT); Moonshine (MIT); Parakeet TDT 0.6B v3 (CC-BY-4.0) | transformer encoder-decoder (Whisper, Moonshine); FastConformer encoder with LSTM transducer (Parakeet) | Whisper encoder: none; merged decoder: `If`, `Range`, `Less`; Moonshine: `Sin`, `Cos`, `Neg`, `Tanh`, `Range`, `InstanceNormalization`; Parakeet encoder: `LayerNormalization`, `And`, `Not`, `Less`, `Floor`, `Range`, `Tile`; decoder: `LSTM`; mel graph: `STFT`, `Log`, `ReduceSum`, `ReduceSumSquare`, `Less`, `Range` | mel 3-D f32 (Whisper turbo fixed 128 × 3000); token ids i64; KV cache 4-D, past length dynamic; Moonshine takes raw samples, length dynamic | Whisper base 78.6 + 198.9 / 39.4 + 99.9 / 22.1 + 51.2; turbo 2,430 + 656 / 1,215 + 328 / 615 + 420; Parakeet 2,323 + 69 | 30 s windows (Whisper); Parakeet up to 24 min with full attention | yes: KV cache per token; transducer LSTM state | faster-whisper large-v2: 13 min of audio in 1 min 3 s (FP16) on RTX 3070 Ti; small: 2 min 37 s FP32 on i7-12700K, 8 threads |
| 11 | Music stem separation | HT Demucs (MIT, repository archived); BS-RoFormer exports (licence unknown); Open-Unmix UMX-L (weights CC BY-NC-SA 4.0); MDX-Net | hybrid waveform and spectrogram U-Net with transformer (HT Demucs); band-split RoFormer; BiLSTM mask net | BS-RoFormer: `Gemm`, `Tanh`, `Sin`, `Cos`, `Reciprocal`; UMX-L: `LSTM`, `Tanh`, `BatchNormalization`; MDX-Net: `ConvTranspose`, `BatchNormalization` | spectrogram in, masks out; BS-RoFormer fixed [4100, 1151], UMX-L frames dynamic, MDX-Net fixed 4 × 3072 × 256 | BS-RoFormer 676; UMX-L 108 per stem; MDX-Net 63.7 | chunks of seconds; HT Demucs at most 7.8 s per segment | none between chunks; overlap-add outside | HT Demucs on CPU about 1.5 × track length; GPU needs at least 3 GB, about 7 GB by default |
| 12 | Voice activity, speaker tools | Silero VAD (MIT); pyannote segmentation-3.0 (MIT, gated); WeSpeaker ResNet34 (weights CC-BY-4.0) | small conv plus recurrent cell; SincNet-style conv plus LSTM; ResNet embedding | Silero: `If`, `Gemm`, `Tanh`; pyannote: `LSTM`, `If`, `InstanceNormalization`, `LeakyRelu`, `MaxPool`, `LogSoftmax`, `Abs`; WeSpeaker: `Gemm`, `ReduceProd`, `Flatten` | Silero samples 2-D, state 3-D, i64 sample rate; pyannote samples 3-D dynamic; WeSpeaker fbank [B, T, 80] | Silero 2.1; pyannote 5.7 / 2.9 / 1.5; WeSpeaker 25.3 / 12.7 / – | Silero 512 samples at 16 kHz; pyannote 10 s chunks | yes: Silero state tensor per chunk | Silero under 1 ms per chunk on one CPU thread |
| 13 | Text recognition | PP-OCRv5 detection and recognition (Apache-2.0); docTR (Apache-2.0) | DB-style conv detector; conv-transformer recogniser with CTC output | `ConvTranspose`, `HardSigmoid`, `GlobalAveragePool`, `AveragePool`, `MaxPool`, `BatchNormalization`, `Identity` | det 4-D f32 N,H,W dynamic; rec 4-D height 48, N,W dynamic, 18,385 classes out | mobile det 4.6, rec 15.8; server det 84.0, rec 80.6 | detector side limit about 736 to 960; recogniser on line crops | none | mobile det 10.67 ms on Tesla T4, 57.77 ms on Xeon Gold 6271C |
| 14 | Image embedding, tagging | CLIP ViT-B/32 (MIT); SigLIP (Apache-2.0); DINOv2 (Apache-2.0) | ViT image towers; transformer text tower | CLIP image and DINOv2: none; CLIP text: `ArgMax`, `Range`, `Less`, `Flatten`; SigLIP image: `Gemm`, `Tanh`, `Mod`, `Tile` | image 4-D f32 (224, effectively fixed); text ids i64 2-D, length dynamic; DINOv2 H,W dynamic | CLIP image 335 / 168 / 84.5, text 242 / 121 / 61; SigLIP B/16 image 355 / 178 / 90; DINOv2-S 84.4 / 42.4 / 23.3 | 224 or 384 square; one vector per image | none | none gathered |
| 15 | Aesthetic, cull scoring | Aesthetic Predictor V2.5 (AGPL-3.0, SigLIP based); LAION improved aesthetic predictor (Apache-2.0, MLP on CLIP embeddings); MUSIQ | embedding tower plus small regression head; multi-scale patch transformer (MUSIQ) | `Gemm`, `Tanh`, `Mod`, `Tile`, `ReduceL2` | 4-D f32 fixed 384 | V2.5 1,639 (f32 only) | 384 square (V2.5); MUSIQ takes the native resolution plus 224 and 384 | none | none found |
| 16 | Inpainting, diffusion | LaMa (Apache-2.0); MI-GAN (MIT); Stable Diffusion 1.5 inpainting (CreativeML OpenRAIL-M); SDXL inpainting 0.1 (OpenRAIL++) | Fourier-convolution ResNet (LaMa); small GAN (MI-GAN); latent diffusion UNet, VAE, CLIP text | LaMa: `Einsum`, `Sin`, `Cos`, `Neg`, `Range`, `Clip`, `ConvTranspose`, `BatchNormalization`; MI-GAN pipeline: `NonZero`, `GatherND`, `ScatterND`, `Round`, `ReduceMax`, `ReduceMin`, `ReduceSum`, `Less`, `MaxPool`, `LeakyRelu`, `Clip`, `Range`; SD UNet: `InstanceNormalization`, `Gemm`, `Sin`, `Cos`; text encoder as CLIP text | LaMa fixed 512 × 512; MI-GAN u8 in and out, H,W dynamic; SD UNet f16 4-D, all dims dynamic | LaMa 198; MI-GAN 26.8; SD 1.5 inpainting f16 UNet 1,640 + text 235 + VAE 160 | LaMa 512 fixed in this export; SD 1.5 at 512, SDXL at 1024 | SD: latents carried across 20 to 50 steps by the caller | not confirmed |

### 3.1 Notes per class

**1 Depth.** Depth Anything V2 sizes are 24.8M, 97.5M and 335.3M parameters; only Small is Apache-2.0, the others
are CC-BY-NC-4.0, and the default input is 518 with a note that it can be raised
([repository](https://github.com/DepthAnything/Depth-Anything-V2)). The ONNX exports
([small](https://huggingface.co/onnx-community/depth-anything-v2-small/tree/main/onnx),
[large](https://huggingface.co/onnx-community/depth-anything-v2-large/tree/main/onnx)) have 823 and 1,471 nodes at
opset 14, symbolic height and width, and an output of `14*floor(height/14)`. GELU appears as `Erf`, and layer
normalisation as `ReduceMean`, `Sub`, `Pow`, `Sqrt`, `Div`. Published latency is for version 1 at the same three
sizes ([V1 repository](https://github.com/LiheYoung/Depth-Anything)); no V2 figure was found. Outside the graph:
resize to a multiple of 14, mean and standard deviation normalisation, resize the depth back, and scale or invert it
for display. The model returns relative depth; metric variants exist under separate cards.

**2 Matting.** BiRefNet is MIT, runs at 1024 × 1024, and has HR (2048) and dynamic (256 to 2304) variants
([repository](https://github.com/ZhengPeng7/BiRefNet)). Its deformable convolution does not export with the stock
PyTorch exporter; exporters replace it with `GridSample` taps, a third-party decomposition, or the native
`DeformConv` operator at opset 19 ([one export](https://huggingface.co/emrikol/birefnet-matting-onnx),
[another](https://huggingface.co/CoderViking/birefnet-lite-onnx), [upstream pull request](https://github.com/ZhengPeng7/BiRefNet/pull/167)).
The measured [onnx-community export](https://huggingface.co/onnx-community/BiRefNet-ONNX/tree/main/onnx) uses index
arithmetic (`Floor`, `Mod`, `GatherND`, 72 `ScatterND`) for it and has 21,968 nodes, 9,672 of them `Constant`.
RMBG-2.0 is BiRefNet retrained and CC BY-NC 4.0 ([card](https://huggingface.co/briaai/RMBG-2.0)); RMBG-1.4 is IS-Net,
44.1M parameters, non-commercial ([card](https://huggingface.co/briaai/RMBG-1.4)), and its export uses only 13
operator types. Outside the graph: resize to 1024, normalise, resize the alpha back, and colour decontamination of
edges if the product offers it.

**3 Segmentation.** SAM 2.1 checkpoints are 38.9M to 224.4M parameters, Apache-2.0, and run 91.2 to 39.5 FPS on an
A100 ([repository](https://github.com/facebookresearch/sam2)); the image size is 1024 and the video memory holds 7
frames ([config](https://huggingface.co/facebook/sam2.1-hiera-tiny/blob/main/sam2.1_hiera_t.yaml)). The published
export splits into an image encoder and a prompt-and-mask decoder
([tiny](https://huggingface.co/onnx-community/sam2.1-hiera-tiny-ONNX/tree/main/onnx),
[large](https://huggingface.co/onnx-community/sam2.1-hiera-large-ONNX/tree/main/onnx)); the encoder runs once per
image and the decoder once per click, so a product needs the embeddings to stay resident between calls. The video
memory modules are not in this export. SAM 3 adds text prompts, has 848M parameters and uses its own SAM License
([repository](https://github.com/facebookresearch/sam3)); its [encoder export](https://huggingface.co/onnx-community/sam3-tracker-ONNX/tree/main/onnx)
is 1.74 GiB at f32. Grounding DINO tiny turns a phrase into boxes and is the one image graph here with `NonZero`,
`TopK` and `CumSum` ([export](https://huggingface.co/onnx-community/grounding-dino-tiny-ONNX/tree/main/onnx),
[licence](https://github.com/IDEA-Research/GroundingDINO)). Outside the graph: map click coordinates into the
1024 frame, pick the best of three masks by IoU score, upsample and threshold, and turn masks into paths if the app
wants vectors; Grounding DINO also needs a BERT-style tokeniser and box filtering.

**4 Super-resolution.** Real-ESRGAN is BSD-3-Clause, defaults to FP16 and has a `--tile` option; its portable
build warns that tiles can show seams ([repository](https://github.com/xinntao/Real-ESRGAN)). The measured exports
([one](https://huggingface.co/imgdesignart/realesrgan-x4-onnx/tree/main/onnx),
[two](https://huggingface.co/facefusion/models-3.0.0/tree/main)) use seven or eight operator types: `Conv`,
`LeakyRelu`, `Concat`, `Add`, `Mul`, `Resize` (nearest) and constants. SwinIR (Apache-2.0, 11.9M parameters, window
8) suggests `--tile 400` when memory runs out and takes 0.539 s for a 256 × 256 input on an RTX 2080 Ti
([repository](https://github.com/JingyunLiang/SwinIR)). The HAT export is fixed at 256 × 256 and uses `ScatterND`
for its shifted-window mask. Outside the graph: tiling with overlap and blending, alpha handled separately, and
16-bit or HDR input scaled to the trained range.

**5 Denoising.** NAFNet reports 40.30 dB on SIDD and 33.69 dB on GoPro ([repository](https://github.com/megvii-research/NAFNet));
the repository licence was not readable on the page and the only export found is the GoPro deblur model
([export](https://huggingface.co/kurzemnieks/nafnet-gopro-onnx/tree/main), 259.4 MiB, MIT on the export card).
SCUNet is Apache-2.0 with colour, grey and real-noise models ([repository](https://github.com/cszn/SCUNet),
[export](https://huggingface.co/Heliosoph/scunet-onnx/tree/main)); its export has 56 `Einsum` nodes and scatter for
window masks. For raw, Learning to See in the Dark (MIT) packs the Bayer data after black-level subtraction and is
TensorFlow 1 code ([repository](https://github.com/cchen156/Learning-to-See-in-the-Dark)); no ONNX export of a raw
denoiser was measured, so its operator list is not given here. Outside the graph for raw: black and white levels,
packing the mosaic into four planes at half size, exposure ratio, and the rest of the raw pipeline after the model.

**6 Face detection.** YuNet is MIT, detects faces from about 10 to 300 pixels, and has a fixed-shape 2023 model and
a dynamic 2026 model ([model page](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)); the
measured 2023 graph has 106 nodes and eight operator types ([file](https://github.com/opencv/opencv_zoo/blob/main/models/face_detection_yunet/face_detection_yunet_2023mar.onnx)).
Its outputs are per-anchor scores, boxes and five landmarks at strides 8, 16 and 32 (6,400, 1,600 and 400 anchors at
640), so decoding and non-maximum suppression happen outside. Benchmark latency is in the
[benchmark table](https://github.com/opencv/opencv_zoo/blob/main/benchmark/README.md). RetinaFace and SCRFD come from
InsightFace, whose trained models are for non-commercial research only ([licence section](https://github.com/deepinsight/insightface)).
MediaPipe Face Landmarker gives 478 3D points and 52 blendshapes from a 128 detector and a 256 landmark model
([guide](https://developers.google.com/edge/mediapipe/solutions/vision/face_landmarker)); it ships as a `.task`
bundle, not ONNX. 2DFAN4 returns 68 landmarks and heatmaps, using `ArgMax` inside the graph.

**7 Face restoration.** GFPGAN is Apache-2.0 and uses a StyleGAN2 prior ([repository](https://github.com/TencentARC/GFPGAN));
CodeFormer is under the NTU S-Lab License 1.0 and works on aligned 512 × 512 crops ([repository](https://github.com/sczhou/CodeFormer)).
In the [measured exports](https://huggingface.co/facefusion/models-3.0.0/tree/main), 23 of 95 convolutions in GFPGAN
and 44 of 52 in GPEN take their weight from another node's output rather than straight from a stored weight; in
StyleGAN2's modulated convolution that node computes the kernel per image (some may be plain `Identity`
pass-throughs; the edges were not traced). A backend that prepares convolution weights only at load time cannot run
these. CodeFormer's codebook lookup uses `TopK` with k of 1 and `ScatterElements`. All three are fixed at 512. For
skin retouching, a search found research papers and one interactive retouching repository with a checkpoint and no
stated licence ([search lead](https://github.com/ZeldaM1/interactive_portrat_retouching)), but no maintained open
model; that class is unverified. Outside the graph: face detection, five-point similarity transform, warp to 512,
paste back with a feathered mask and the inverse transform.

**8 Flow and interpolation.** RAFT is BSD-3-Clause; its all-pairs correlation has a slower low-memory option
([repository](https://github.com/princeton-vl/RAFT)). The measured [RAFT-large export](https://huggingface.co/nev/raft-large-onnx/tree/main)
is fixed at 520 × 960, unrolls its refinement into 12 outputs, and uses 48 `GridSample` nodes. RIFE is MIT, supports
any timestep, runs 30+ FPS for 2× 720p on an RTX 2080 Ti ([repository](https://github.com/hzwer/ECCV2022-RIFE)) and
reports 9.8M parameters and 16 ms at 640 × 480 on a TITAN X (Pascal) ([paper](https://arxiv.org/html/2011.06294v12));
its exports ([4.25 lite](https://huggingface.co/t9749/rife-4.25-lite-onnx/tree/main),
[4.9](https://huggingface.co/yuvraj108c/rife-onnx/tree/main)) take two frames and a timestep with dynamic size. FILM
(Apache-2.0, archived October 2025) splits large inputs into blocks ([repository](https://github.com/google-research/frame-interpolation)).
Outside the graph: pad to a multiple of 32 or 64, scene-cut detection, and for retiming the choice of timesteps.

**9 Video matting.** RVM is GPL-3.0; its ONNX models are opset 12 in fp32 and fp16, take four recurrent state
tensors and a `downsample_ratio`, and start from zero states ([repository](https://github.com/PeterL1n/RobustVideoMatting),
[inference guide](https://cdn.jsdelivr.net/gh/peterl1n/robustvideomatting@master/documentation/inference.md)). The
guide notes that a naive GPU runtime copies the states to the CPU and back every frame, so the service should keep
state tensors on the device between calls. GPL-3.0 on code and weights makes RVM unusable for most closed plugins
(the weights' licence was not separately confirmed). Cutie (MIT) is the successor of XMem
([repository](https://github.com/hkchengrex/Cutie)); its [export](https://huggingface.co/hkchengrex/Cutie-onnx/tree/main)
is five graphs sharing one weight file, and the memory bank is a caller-held input (`sensory`, `obj_values`,
`last_mask`), so the plugin must manage a growing set of tensors across frames.

**10 Speech recognition.** Whisper code and weights are MIT; sizes run from 39M (tiny) to 1,550M (large) and 809M
(turbo), it reads 30 s windows and uses tiktoken ([repository](https://github.com/openai/whisper)); large-v3 uses 128
mel bins instead of 80 ([card](https://huggingface.co/openai/whisper-large-v3)). The measured exports
([base](https://huggingface.co/onnx-community/whisper-base/tree/main/onnx),
[turbo](https://huggingface.co/onnx-community/whisper-large-v3-turbo/tree/main/onnx)) take a mel spectrogram, not
audio. The merged decoder holds an `If` that switches between the first step and later steps; the same repositories
also ship the two branches as separate files, which removes the `If`. Each decoder step reads and writes a KV cache
of four tensors per layer whose length grows by one per token. Moonshine reads raw samples of any length
([export](https://huggingface.co/onnx-community/moonshine-base-ONNX/tree/main/onnx), MIT per
[repository](https://github.com/moonshine-ai/moonshine)). Parakeet TDT 0.6B v3 is CC-BY-4.0, 600M parameters, 25
European languages ([card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)); its
[export](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/tree/main) puts the mel front end in a separate
34-node graph that uses `STFT`, and its decoder is two `LSTM` nodes. Speeds are from faster-whisper (a CTranslate2
runtime, not ONNX) ([benchmark](https://github.com/SYSTRAN/faster-whisper)). Outside the graph: resampling to
16 kHz, log-mel features (Whisper), BPE tokeniser decode, greedy or beam search with five beams in the benchmark,
timestamp tokens, and voice activity gating to skip silence.

**11 Stem separation.** HT Demucs is MIT, the repository was archived on 1 January 2025, segments are at most 7.8 s,
CPU runs take about 1.5 times the track length and GPUs need 3 to 7 GB ([repository](https://github.com/facebookresearch/demucs)).
Its STFT and inverse STFT cannot be exported, so exporters move them outside the network
([demucs.onnx](https://github.com/sevagh/demucs.onnx), [issue](https://github.com/facebookresearch/demucs/issues/530)).
The measured [BS-RoFormer export](https://huggingface.co/koidn/bs-roformer-sw-onnx/tree/main) takes an STFT chunk of
4,100 × 1,151 (two channels, 1,025 bins, real and imaginary) and returns masks for six stems; its card names no
licence. Open-Unmix's UMX-L weights are non-commercial (CC BY-NC-SA 4.0) ([repository](https://github.com/sigsep/open-unmix-pytorch));
its [export](https://huggingface.co/nsosu/demucs-onnx/tree/main) is one 108 MiB graph per stem built on `LSTM`. The
MDX-Net vocal model takes a fixed 4 × 3,072 × 256 spectrogram ([file](https://huggingface.co/facefusion/models-3.0.0/tree/main)).
Outside the graph: STFT and inverse STFT, mask application, chunking with overlap-add, optional test-time shifts,
and resampling to 44.1 kHz.

**12 Voice tools.** Silero VAD is MIT ([licence](https://github.com/snakers4/silero-vad/blob/master/LICENSE)), takes
512-sample chunks at 16 kHz or 256 at 8 kHz ([wiki](https://github.com/snakers4/silero-vad/wiki/Examples-and-Dependencies)),
and takes under 1 ms per chunk on one CPU thread ([repository](https://github.com/snakers4/silero-vad)). Its
[export](https://huggingface.co/istupakov/silero-vad-onnx/tree/main) keeps a state tensor `[2, B, 128]` in and out,
holds its weights in `Constant` nodes rather than initializers, and branches on the sample rate with `If`; a 16 kHz-only
file without that branch is also published. pyannote segmentation-3.0 is MIT, reads 10 s at 16 kHz and outputs 7
powerset classes ([card](https://huggingface.co/pyannote/segmentation-3.0)); its [export](https://huggingface.co/onnx-community/pyannote-segmentation-3.0/tree/main/onnx)
has 68 nodes including four `LSTM` and one `If`. WeSpeaker ResNet34 takes 80-dimensional filter-bank features and
returns a 256-dimensional embedding ([export](https://huggingface.co/onnx-community/wespeaker-voxceleb-resnet34-LM/tree/main/onnx));
pretrained models follow their dataset's licence, CC-BY-4.0 for VoxCeleb ([docs](https://github.com/wenet-e2e/wespeaker/blob/master/docs/pretrained.md)).
Outside the graph: hysteresis on VAD probabilities, filter-bank features, joining 10 s chunks and clustering speaker
embeddings across a recording (the clustering method in pyannote's pipeline was not confirmed).

**13 Text recognition.** PP-OCRv5 is Apache-2.0; mobile detection is 4.7 MB at 10.67 ms on a Tesla T4 and 57.77 ms
on a Xeon Gold 6271C, server detection 84.3 MB at 89.55 ms and 383.15 ms
([detection docs](https://www.paddleocr.ai/latest/en/version3.x/module_usage/text_detection.html)); mobile
recognition is 16 MB at 5.43 ms GPU and 21.20 ms CPU ([recognition docs](https://www.paddleocr.ai/latest/en/version3.x/module_usage/text_recognition.html)).
The project has since moved to PP-OCRv6 ([repository](https://github.com/PaddlePaddle/PaddleOCR)). The official
exports ([mobile det](https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det_onnx/tree/main),
[mobile rec](https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_rec_onnx/tree/main),
[server det](https://huggingface.co/PaddlePaddle/PP-OCRv5_server_det_onnx/tree/main),
[server rec](https://huggingface.co/PaddlePaddle/PP-OCRv5_server_rec_onnx/tree/main)) are opsets 7 to 11, the oldest
here. The recogniser outputs per-column scores over 18,385 characters. Outside the graph: detector resize to a
multiple of 32, thresholding the probability map, contour tracing, polygon expansion ("unclip", Vatti clipping),
crop and perspective-correct each line to height 48, CTC greedy decode with the character dictionary, and reading
order. docTR (Apache-2.0) offers DBNet, LinkNet and FAST detectors and CRNN, PARSeq and other recognisers
([repository](https://github.com/mindee/doctr)).

**14 Embedding.** CLIP image and text towers ([export](https://huggingface.co/Xenova/clip-vit-base-patch32/tree/main/onnx)),
SigLIP ([export](https://huggingface.co/Xenova/siglip-base-patch16-224/tree/main/onnx); SigLIP so400m at 384 is
Apache-2.0 and 0.9B parameters per its [card](https://huggingface.co/google/siglip-so400m-patch14-384)) and DINOv2
(Apache-2.0, 21M to 1.1B parameters, [repository](https://github.com/facebookresearch/dinov2),
[export](https://huggingface.co/onnx-community/dinov2-small/tree/main/onnx)) are plain transformers using only core
operators plus `Gemm` and `Tanh`. The CLIP text tower finds the end token with `ArgMax`. The image towers declare
symbolic height and width, but position embeddings fix them at the trained size except in DINOv2, which resizes its
position embeddings in the graph. Outside the graph: BPE (CLIP) or SentencePiece (SigLIP) tokenisation for text
queries and tag lists, normalising vectors, and nearest-neighbour search over the library.

**15 Aesthetic and cull scoring.** Aesthetic Predictor V2.5 is a SigLIP-based scorer on a 1 to 10 scale under
AGPL-3.0 ([repository](https://github.com/discus0434/aesthetic-predictor-v2-5)); the
[export](https://huggingface.co/fsw/aesthetic-predictor-v2-5_onnx/tree/main) is 1.6 GiB at f32 and also returns the
1,152-wide embedding. The LAION improved predictor is a small MLP on CLIP embeddings under Apache-2.0
([repository](https://github.com/christophschuhmann/improved-aesthetic-predictor)), so it can share an embedding
model with class 14. MUSIQ scores at native resolution plus 224 and 384 ([repository](https://github.com/google-research/google-research/tree/master/musiq)),
which needs a variable token count. Culling in photo products also uses closed eyes, blur and duplicates; those come
from face landmarks (class 6), a sharpness measure and embeddings (class 14), not from one model.

**16 Inpainting and diffusion.** LaMa is Apache-2.0 ([licence](https://github.com/advimman/lama/blob/main/LICENSE))
and generalises from 256 training to about 2k ([repository](https://github.com/advimman/lama)). Its
[export](https://huggingface.co/Carve/LaMa-ONNX) is fixed at 512 × 512 because dynamic padding in its FFT code did
not export; the Fourier units are rewritten so that the FFT becomes 216 `Einsum` nodes against `Sin` and `Cos`
tables, and the graph has 17,480 nodes. MI-GAN is MIT for code and weights
([weights licence](https://github.com/Picsart-AI-Research/MI-GAN/blob/main/LICENSE-WEIGHTS)); its
[pipeline export](https://huggingface.co/anyisalin/migan-onnx/tree/main/onnx) takes and returns u8 images and crops to
the mask inside the graph with `NonZero`, `GatherND` and `ScatterND`. Stable Diffusion 1.5 inpainting is
CreativeML OpenRAIL-M, adds 5 input channels to the UNet and works at 512 ([card](https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting));
the [fp16 export](https://huggingface.co/RanaLLC/stable-diffusion-v1-5-inpainting-onnx-fp16/tree/main) has a 4,901
node UNet. SDXL inpainting is 3B parameters at 1024 under OpenRAIL++ ([card](https://huggingface.co/diffusers/stable-diffusion-xl-1.0-inpainting-0.1)).
Outside the graph: CLIP tokeniser, the scheduler loop of 20 to 50 UNet calls, classifier-free guidance, VAE
encode and decode, mask downsampling and blending the result back.

**Is diffusion realistic on this service?** For Stable Diffusion 1.5 at 512 × 512, yes, as a Job, on a GPU, at f16,
from a model pack: weights are about 2.0 GiB, every graph is under 5,000 nodes and uses only core operators plus
`InstanceNormalization`, `Gemm`, `Sin` and `Cos`, and the largest attention score tensor is 32 MiB per head at f16
(computed: 4,096 latent tokens squared, two bytes). It needs the service to keep latents and text embeddings on the
device across 20 to 50 calls, or each step pays a round trip. A CPU fallback would be very slow; no published CPU
figure was confirmed. At 768 and above, or for SDXL, it is not realistic within these limits: SDXL weights pass
4 GiB at f16 (computed: 3B parameters × 2 bytes) and unfused attention passes 1 GiB. LaMa and MI-GAN, which are not
diffusion models, are the realistic generative fill for previews.

## 4 Operator set

The union over 57 graphs is 86 standard ONNX operators. Counts below are classes (of 16) whose exports use the
operator.

**(a) Needed by nearly every class (nine or more classes).** `Add`, `Concat`, `Conv`, `Div`, `Mul`, `Reshape`,
`Shape`, `Slice`, `Sub`, `Transpose`, `Unsqueeze` (all 16); `Gather`, `MatMul` (15); `Constant`, `Expand`,
`Softmax` (14); `Cast`, `Pow`, `ReduceMean`, `Relu`, `Sigmoid`, `Sqrt` (13); `ConstantOfShape` (12); `Equal`,
`Resize`, `Where` (11); `Erf`, `Pad`, `Squeeze` (10); `Split` (9).

Two remarks. First, `Shape`, `Gather`, `Concat`, `Unsqueeze`, `ConstantOfShape` and `Expand` are mostly shape
arithmetic: an export with symbolic sizes computes its own reshape targets at run time. A service that accepts
"bounded dynamic sizes" has to evaluate these on the host when the input size is bound, then plan the device work
for that size. Second, the composed forms dominate: attention is `MatMul`, scale, `Softmax`, `MatMul` in every
transformer here; GELU is `Erf`; layer normalisation is either `LayerNormalization` (opset 17 and later exports) or
`ReduceMean`, `Sub`, `Pow`, `Sqrt`, `Div`; RMS normalisation in BS-RoFormer is `Pow`, `ReduceMean`, `Sqrt`,
`Reciprocal`. The ONNX `Attention` operator exists only in recent opsets ([spec](https://onnx.ai/onnx/operators/onnx__Attention.html))
and none of the 57 graphs uses it. A GPU backend that wants fused attention must find the pattern itself.

`Resize` needs the nearest, linear and cubic modes and several coordinate conventions, including `half_pixel`,
`pytorch_half_pixel`, `align_corners` and `asymmetric` ([spec](https://onnx.ai/onnx/operators/onnx__Resize.html));
which of these each export uses was not tallied.

**(b) Needed by several classes (three to eight).**

| Operator | Classes |
|---|---|
| `ConvTranspose` | 1 depth, 3 segmentation, 5 denoising, 7 face restoration, 8 interpolation, 11 stems, 13 OCR, 16 inpainting |
| `Gemm` | 7, 9, 11, 12, 14, 15, 16 |
| `Identity` | 2, 4, 5, 7, 10, 13, 16 |
| `MaxPool` | 2, 3, 6, 9, 12, 13, 16 |
| `Range` | 3, 4, 5, 8, 10, 14, 16 |
| `ReduceSum` | 3, 6, 7, 8, 9, 10, 16 |
| `Tanh` | 8, 9, 10, 11, 12, 14, 15 |
| `Tile` | 3, 6, 7, 8, 10, 14, 15 |
| `Clip` | 2, 3, 6, 8, 9, 16 |
| `Flatten` | 3, 7, 9, 12, 14, 16 |
| `InstanceNormalization` | 3, 7, 8, 10, 12, 16 |
| `Mod`, `Not` | `Mod` 2, 3, 5, 6, 14, 15; `Not` 2, 3, 4, 6, 9, 10 |
| `BatchNormalization` | 2, 6, 11, 13, 16 (not folded into the convolutions by these exporters) |
| `GlobalAveragePool` | 2, 4, 5, 9, 13 |
| `LayerNormalization` | 2, 3, 5, 9, 10 |
| `LeakyRelu` | 4, 7, 8, 12, 16 |
| `ScatterND` | 2 matting, 3 segmentation, 4 super-resolution (HAT), 5 denoising (SCUNet), 16 inpainting (MI-GAN) |
| `AveragePool`, `ReduceMax`, `Less`, `Neg`, `Sin`, `Cos` | four classes each |
| `ArgMax`, `DepthToSpace`, `Greater`, `LSTM`, `Log`, `ReduceProd` | three classes each; `LSTM` in 10 speech, 11 stems, 12 voice |

**(c) Needed by one or two classes.**

| Operator | Classes and models |
|---|---|
| `GridSample` | 8 flow and interpolation (RAFT, RIFE), 3 segmentation (Grounding DINO) |
| `Einsum` | 5 denoising (SCUNet), 16 inpainting (LaMa) |
| `If` | 10 speech (Whisper merged decoder), 12 voice (Silero, pyannote) |
| `TopK` | 3 segmentation (Grounding DINO), 7 face restoration (CodeFormer) |
| `NonZero` | 3 segmentation (Grounding DINO), 16 inpainting (MI-GAN pipeline) |
| `ScatterElements` | 5 denoising (SCUNet), 7 face restoration (CodeFormer) |
| `GatherND` | 2 matting (BiRefNet), 16 inpainting (MI-GAN) |
| `Floor`, `And`, `GreaterOrEqual`, `HardSigmoid`, `ReduceMin` | two classes each |
| `STFT`, `ReduceSumSquare` | 10 speech (Parakeet mel front end) |
| `CumSum`, `EyeLike`, `GatherElements`, `OneHot`, `Or` | 3 segmentation |
| `Reciprocal` | 11 stems (BS-RoFormer) |
| `LogSoftmax`, `Abs` | 12 voice (pyannote) |
| `ReduceL2` | 15 aesthetic |
| `Round` | 16 inpainting (MI-GAN) |
| `Size` | 5 denoising (SCUNet) |
| `Sum` | 2 matting (BiRefNet) |
| `DeformConv` | 2 matting, only in BiRefNet's native opset 19 export (not measured here) |

**Precision operators.** The i8 exports of Depth Anything and Whisper use dynamic quantisation: `DynamicQuantizeLinear`
(which computes a scale from the tensor's own minimum and maximum and outputs u8), `MatMulInteger` and `ConvInteger`
([depth i8](https://huggingface.co/onnx-community/depth-anything-v2-small/tree/main/onnx),
[Whisper i8](https://huggingface.co/onnx-community/whisper-base/tree/main/onnx)). The 4-bit exports use
`MatMulNBits` from the `com.microsoft` domain, which is not a standard ONNX operator. The f16 exports add `Cast`
nodes; some keep f32 inputs and convert inside. So "i8 tensors" in D66 means at least u8 activations, i8 weights and
those three operators, or a requirement that authors ship static `QuantizeLinear`/`DequantizeLinear` graphs instead.
Element types seen at graph inputs and outputs: f32, f16, i64 (token ids, labels, lengths, sample rate), i32
(Parakeet targets, the fp16 Stable Diffusion text input), u8 (MI-GAN) and one f64 scalar (CodeFormer's fidelity
weight). Ranks: up to 4 for almost everything; rank 5 in the SAM 2.1 mask output and Cutie's inputs. Internal ranks
were not measured.

**Opsets.** 7 (PP-OCRv5 mobile recogniser), 10 and 11 (PP-OCRv5, YuNet, RMBG-1.4, the CLIP image tower, one Real-ESRGAN
export), 12 (RVM), 13 and 14 (most transformer exports), 15 to 19 (the rest). A profile pinned to one opset forces
authors to convert; the operator semantics that changed between these versions (for example `Resize`) are the risk.

**Operators that are awkward on a GPU compute backend, and what each class loses without them.**

| Operator or feature | Why awkward | Classes that lose, and what |
|---|---|---|
| `If`, `Loop` (control flow) | branch chosen from data; subgraph per branch | 10: Whisper's merged decoder (no loss: the split decoder files avoid it); 12: Silero's sample-rate branch (no loss: a 16 kHz file exists), pyannote's `If` (cause not traced) |
| `NonZero`, data-dependent `TopK`, `NonMaxSuppression` | output size known only after the data is read, so later buffers cannot be planned ([NonZero](https://onnx.ai/onnx/operators/onnx__NonZero.html), [NMS](https://onnx.ai/onnx/operators/onnx__NonMaxSuppression.html)) | 3: Grounding DINO, so text-prompted segmentation; 16: MI-GAN's pipeline wrapper (the crop could move to plugin code); 6: none, because no measured detector does NMS in the graph |
| `TopK`, `ArgMax` (sorting) | reductions with index output; `TopK` with large k is a sort | 7: CodeFormer's codebook lookup (k is 1, so an `ArgMax`-style kernel suffices); 3: Grounding DINO's 900 queries |
| `ScatterND`, `ScatterElements` | writes to computed positions; conflicting writes need ordering rules ([spec](https://onnx.ai/onnx/operators/onnx__ScatterND.html)) | 2: BiRefNet's deformable conv in this export, so the best open matting model; 3: the SAM 2.1 mask decoder, so click-to-select; 4: HAT; 5: SCUNet; 16: MI-GAN paste-back |
| `GridSample` | gather at computed coordinates with bilinear weights; cheap on GPU texture units but must match ONNX padding and alignment modes ([spec](https://onnx.ai/onnx/operators/onnx__GridSample.html)) | 8: all flow and interpolation, so retiming and motion tools; 3: Grounding DINO's deformable attention |
| `DeformConv` | per-pixel offset sampling inside a convolution ([spec](https://onnx.ai/onnx/operators/onnx__DeformConv.html), opset 19) | 2: native BiRefNet exports; without it authors must ship the scatter or `GridSample` decomposition |
| `Einsum` | general contraction; must be lowered to `MatMul` and transposes per equation | 16: LaMa, so the main open inpainting model; 5: SCUNet |
| `LSTM` (recurrent cells) | sequential over time; poor GPU occupancy for short batches | 10: Parakeet's decoder; 11: Open-Unmix; 12: pyannote segmentation, so diarization |
| `STFT`, `DFT`, `MelWeightMatrix` | FFT kernels; output shape depends on input values ([STFT](https://onnx.ai/onnx/operators/onnx__STFT.html), [DFT](https://onnx.ai/onnx/operators/onnx__DFT.html)) | 10: Parakeet's mel graph only; all other audio exports already keep the STFT outside |
| Conv with computed weights | weight is an activation, so no load-time weight packing | 7: GFPGAN and GPEN, so face restoration |
| Symbolic shapes | shape arithmetic runs before every new size | every class with symbolic H, W or sequence length |

## 5 Limits check

Sizes are measured file sizes from section 3 unless marked computed. A class "fits in a package" when one
representative model's files are each at most 256 MiB at a published precision; "needs a pack" when the files fit
4 GiB in total; "does not fit" otherwise. `nn.nodes` counts every node, as the limits table states.

| # | Class | `package.member` 256 MiB | `model.pack` 4 GiB | `nn.tensor` 1 GiB | `nn.nodes` 16,384 | Verdict |
|---|---|---|---|---|---|---|
| 1 | Depth | Small 94.5 fits | Large 1,275 at f32 | small at 518; at 896 px a 4,096-token attention is 64 MiB per head at f32, so 16 heads reach 1 GiB (computed) | 823 / 1,471 | Package (Small); pack (Large, non-commercial) |
| 2 | Matting | lite 214, RMBG-1.4 168 fit | BiRefNet 928 | fine at 1024 | BiRefNet 21,968 and lite 16,400 fail; RMBG-1.4 967 | Pack for BiRefNet, and it fails `nn.nodes` as published |
| 3 | Segmentation | SAM 2.1 tiny 128 + 20 fits | 2.1 large 847, SAM 3 1,783, Grounding DINO 686 | at 1024 a 4,096-token attention is 64 MiB per head at f32 (computed) | max 3,310 (SAM 3 encoder), 5,008 (Grounding DINO) | Package (tiny); pack (large, SAM 3, text prompts) |
| 4 | Super-resolution | all fit (ESRGAN 63.9, HAT 153) | not needed | Real-ESRGAN's 64-channel map at 4× scale is 4,096 bytes per input pixel, so 1 GiB at a 512 × 512 input (computed): tile at most about 500 px | HAT 5,489 | Package; tiling required |
| 5 | Denoising | SCUNet 73 fits; NAFNet 259.4 just over at f32 | NAFNet if not f16 | NAFNet width 64 is 256 bytes per pixel per feature map: about 4 Mpx reaches 1 GiB (computed) | NAFNet 2,387 | Package (SCUNet; NAFNet at f16); tiling required for photos |
| 6 | Face detection | all fit (largest 2DFAN4 93.4) | not needed | small | max 800 | Package |
| 7 | Face restoration | GFPGAN 324.5, GPEN 271, CodeFormer 359.5 all over at f32; f16 would halve them (computed) | yes at f32 | small at 512 | max 2,734 | Pack at f32; package only if f16 exports are made |
| 8 | Flow, interpolation | RAFT 20.4, RIFE 21.6 fit | not needed | RAFT all-pairs correlation is (pixels/64)² × 4 bytes: 232 MiB at 520 × 960, about 3.9 GiB at 1920 × 1080 (computed) | 2,562 | Package; RAFT must run below about 1 Mpx or use a lower-memory correlation |
| 9 | Video matting | RVM 14.3, Cutie 27.7 fit | not needed | state tensors are small | 744 | Package; licence blocks RVM for most authors |
| 10 | Speech | Whisper base 78.6 + 198.9 fits; Moonshine base fits | turbo 3,086 at f32, 1,543 at f16; Parakeet 2,432 | the turbo token embedding is 253 MiB (computed: 51,866 × 1,280 × 4 bytes); attention over 1,500 frames is about 9 MiB per head | max 4,491 (Parakeet encoder) | Package (base, Moonshine); pack (turbo, Parakeet); large-v3 at f32 does not fit (computed 1,550M × 4 bytes = 5.8 GiB), fits at f16 |
| 11 | Stems | MDX-Net 63.7, UMX-L 108 per stem fit | BS-RoFormer 676 | fine per chunk | 5,337 (BS-RoFormer) | Package (MDX-Net); pack (BS-RoFormer) |
| 12 | Voice | all fit (largest 25.3) | not needed | tiny | max 163 | Package |
| 13 | OCR | all fit (largest 84.0) | not needed | detector at 960 side is small | max 1,019 | Package |
| 14 | Embedding | DINOv2-S 84.4 fits; CLIP image 335 and SigLIP image 355 over at f32, under at f16 | not needed at f16 | small | max 1,772 | Package at f16 |
| 15 | Aesthetic | LAION MLP head is small; V2.5 1,639 over | V2.5 fits | small | 2,940 | Pack (V2.5); package if the head shares a class 14 tower |
| 16 | Inpainting | LaMa 198, MI-GAN 26.8 fit | SD 1.5 inpainting about 2.0 GiB at f16; about 4.0 GiB at f32 (computed by doubling the f16 files), at the limit; SD 2 inpainting f32 4.8 GiB measured | SD 1.5 at 512 is 32 MiB per attention head at f16; at 768 it is 162 MiB per head, past 1 GiB for eight heads together (computed) | LaMa 17,480 fails; SD UNet 4,901 | Package (MI-GAN; LaMa if `nn.nodes` changes); pack (SD 1.5 at f16); SDXL does not fit (computed 3B × 2 bytes = 5.6 GiB) |

Findings from the table:

- **`nn.nodes` counts the wrong thing for real exports.** The three graphs that fail are padded with `Constant`
  and `Identity` nodes (BiRefNet 9,771 of 21,968; LaMa 7,054 `Constant`). Counting only compute nodes, or
  constant-folding at check time, brings all three under 16,384 (12,197, 9,053 and 10,426 remain). The limit should
  name which nodes count and whether the checker folds constants first.
- **`package.member` is just below many f32 image models.** NAFNet (259), GPEN (271), GFPGAN (324), CLIP image
  (335), SigLIP image (355) and CodeFormer (360) all sit within 1.5× of it. Either authors ship f16 (published for
  most) or they need a pack for a 300 MiB model.
- **Weights in `Constant` nodes.** Silero and the PP-OCRv5 mobile recogniser store weights in `Constant` nodes, so
  a weight-size check that reads only initializers reports zero.
- **`nn.tensor` is set by activations.** No single weight tensor measured is near 1 GiB; the largest computed one
  is Whisper turbo's token embedding at 253 MiB. The limit bites on image feature maps at full resolution, on
  RAFT's correlation volume and on unfused attention scores. All image cases are handled by D66's host tiling; the
  attention case needs the backend to fuse or slice attention, or the profile to cap sequence length. A related
  limit, `device.array` (64 MiB per storage array by default, raisable to 1 GiB), is far below these weights and
  activations if model tensors are admitted under it.
- **Externally stored weights.** Large exports keep weights in a separate `.onnx_data` file (SAM 2.1, SAM 3,
  Whisper turbo encoder, Parakeet encoder). A pack format has to carry a graph plus its data file, and the
  per-tensor check has to read the external-data table.

## 6 What stays outside the graph

Every step below appeared in at least one class note. "Helper" means the step is heavy, common or easy to get wrong
enough that a host service would save each author from writing it in sandboxed code.

| Step | Classes | Weight | Helper? |
|---|---|---|---|
| Decode, colour convert, normalise (mean and standard deviation), resize or letterbox to the model size, pad to a multiple of 8, 14, 32 or 64 | all image classes | light per pixel but full-image passes | Yes: a preprocessing descriptor in the call would let the host do it on the device |
| Tiling with overlap and blending; splitting at scene cuts for video | 4, 5, 8, 2 at high resolution | heavy on memory, simple logic | Yes: already in D66 ("host-managed overlap") |
| Non-maximum suppression and anchor or prior decoding | 6, 3 (box filtering) | light for hundreds of boxes | Optional: small, but every detector needs it |
| Face alignment: five-point similarity transform, warp to 512, paste back with a feathered mask and inverse warp | 7, 6 | moderate image work | Yes: an affine warp with mask already fits image kernels |
| Probability map to polygons: threshold, contour tracing, polygon expansion with Vatti clipping, perspective crop of each line | 13, 3 (mask to path) | moderate, fiddly geometry | Yes: contour tracing and polygon offsetting are shared with vector tools |
| CTC greedy decode with a character dictionary | 13, 10 (Parakeet-style) | light | No |
| Tokenisers: byte-level BPE (Whisper, CLIP), SentencePiece (SigLIP), WordPiece (Grounding DINO) | 10, 14, 3, 16 | light compute, large vocabulary files and exact rules | Yes: one host tokeniser service with versioned vocabularies avoids subtle mismatches |
| Autoregressive decode: greedy or beam search, KV-cache management, timestamp rules, stopping | 10 | heavy in call count: one graph call per token | Yes in the service: keep the KV cache on the device between calls; per-call overhead decides speed |
| Log-mel features (STFT, mel filter bank, log), filter banks for speaker embeddings | 10, 12 | moderate DSP | Yes: a host STFT and mel helper, or accept `STFT` in the profile |
| STFT and inverse STFT, mask application, chunking with overlap-add, resampling to 16 or 44.1 kHz | 11, 10, 12 | heavy DSP | Yes: STFT, inverse STFT and a resampler as host helpers |
| Recurrent state hand-off between frames or chunks, reset at cuts | 9, 12, 10 | light logic, heavy if copied each call | Yes in the service: device-resident state handles |
| Memory bank management (adding and pruning frames) | 9 (Cutie, SAM 2 video) | moderate | No: model-specific; needs state handles only |
| VAD hysteresis, joining 10 s chunks, clustering speaker embeddings | 12 | light to moderate | No |
| Nearest-neighbour search and top-k over library embeddings; tag scoring against label embeddings | 14, 15 | moderate for large libraries | Yes: a vector index per library would serve tagging, search and duplicate culling |
| Scheduler loop, classifier-free guidance, latent noise, VAE encode and decode order | 16 | 20 to 50 large calls per image | Yes in the service: device-resident latents across steps, and Job execution |
| Raw handling: black and white levels, Bayer packing, exposure ratio | 5 | light | No: belongs with the raw pipeline the app already has |

Heaviest and most shared, in order: tiling and preprocessing on the device, device-resident state across calls
(KV cache, recurrent states, latents, image embeddings for repeated prompts), STFT and resampling, tokenisers,
contour and polygon geometry, and a vector index.

## 7 Sources

All read on 12 December 2026. Exports were read as files with byte-range requests; model cards and repositories as
pages.

Model repositories and cards:
https://github.com/DepthAnything/Depth-Anything-V2 ·
https://github.com/LiheYoung/Depth-Anything ·
https://github.com/ZhengPeng7/BiRefNet ·
https://github.com/ZhengPeng7/BiRefNet/pull/167 ·
https://huggingface.co/briaai/RMBG-2.0 ·
https://huggingface.co/briaai/RMBG-1.4 ·
https://github.com/facebookresearch/sam2 ·
https://huggingface.co/facebook/sam2.1-hiera-tiny/blob/main/sam2.1_hiera_t.yaml ·
https://github.com/facebookresearch/sam3 ·
https://github.com/IDEA-Research/GroundingDINO ·
https://github.com/xinntao/Real-ESRGAN ·
https://github.com/JingyunLiang/SwinIR ·
https://github.com/megvii-research/NAFNet ·
https://github.com/cszn/SCUNet ·
https://github.com/cchen156/Learning-to-See-in-the-Dark ·
https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet ·
https://github.com/opencv/opencv_zoo/blob/main/benchmark/README.md ·
https://developers.google.com/edge/mediapipe/solutions/vision/face_landmarker ·
https://github.com/deepinsight/insightface ·
https://github.com/TencentARC/GFPGAN ·
https://github.com/sczhou/CodeFormer ·
https://github.com/ZeldaM1/interactive_portrat_retouching ·
https://github.com/princeton-vl/RAFT ·
https://arxiv.org/abs/2003.12039 ·
https://github.com/hzwer/ECCV2022-RIFE ·
https://github.com/hzwer/Practical-RIFE ·
https://arxiv.org/html/2011.06294v12 ·
https://github.com/google-research/frame-interpolation ·
https://github.com/PeterL1n/RobustVideoMatting ·
https://cdn.jsdelivr.net/gh/peterl1n/robustvideomatting@master/documentation/inference.md ·
https://github.com/hkchengrex/Cutie ·
https://github.com/openai/whisper ·
https://huggingface.co/openai/whisper-large-v3 ·
https://github.com/SYSTRAN/faster-whisper ·
https://github.com/moonshine-ai/moonshine ·
https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3 ·
https://github.com/facebookresearch/demucs ·
https://github.com/facebookresearch/demucs/issues/530 ·
https://github.com/sevagh/demucs.onnx ·
https://github.com/sigsep/open-unmix-pytorch ·
https://github.com/snakers4/silero-vad ·
https://github.com/snakers4/silero-vad/blob/master/LICENSE ·
https://github.com/snakers4/silero-vad/wiki/Examples-and-Dependencies ·
https://huggingface.co/pyannote/segmentation-3.0 ·
https://huggingface.co/pyannote/speaker-diarization-3.1 ·
https://github.com/wenet-e2e/wespeaker ·
https://github.com/wenet-e2e/wespeaker/blob/master/docs/pretrained.md ·
https://github.com/PaddlePaddle/PaddleOCR ·
https://www.paddleocr.ai/latest/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5.html ·
https://www.paddleocr.ai/latest/en/version3.x/module_usage/text_detection.html ·
https://www.paddleocr.ai/latest/en/version3.x/module_usage/text_recognition.html ·
https://github.com/mindee/doctr ·
https://github.com/mlfoundations/open_clip ·
https://huggingface.co/google/siglip-so400m-patch14-384 ·
https://huggingface.co/google/siglip2-base-patch16-224 ·
https://github.com/facebookresearch/dinov2 ·
https://github.com/christophschuhmann/improved-aesthetic-predictor ·
https://github.com/discus0434/aesthetic-predictor-v2-5 ·
https://github.com/google-research/google-research/tree/master/musiq ·
https://github.com/advimman/lama ·
https://github.com/advimman/lama/blob/main/LICENSE ·
https://arxiv.org/html/2109.07161v2 ·
https://github.com/Picsart-AI-Research/MI-GAN ·
https://github.com/Picsart-AI-Research/MI-GAN/blob/main/LICENSE-WEIGHTS ·
https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting ·
https://huggingface.co/diffusers/stable-diffusion-xl-1.0-inpainting-0.1

Exports measured (file listings and the `.onnx` files in them):
https://huggingface.co/onnx-community/depth-anything-v2-small/tree/main/onnx ·
https://huggingface.co/onnx-community/depth-anything-v2-large/tree/main/onnx ·
https://huggingface.co/onnx-community/BiRefNet-ONNX/tree/main/onnx ·
https://huggingface.co/onnx-community/BiRefNet_lite-ONNX/tree/main/onnx ·
https://huggingface.co/emrikol/birefnet-matting-onnx ·
https://huggingface.co/CoderViking/birefnet-lite-onnx ·
https://huggingface.co/briaai/RMBG-1.4/tree/main/onnx ·
https://huggingface.co/onnx-community/sam2.1-hiera-tiny-ONNX/tree/main/onnx ·
https://huggingface.co/onnx-community/sam2.1-hiera-large-ONNX/tree/main/onnx ·
https://huggingface.co/onnx-community/sam3-tracker-ONNX/tree/main/onnx ·
https://huggingface.co/onnx-community/grounding-dino-tiny-ONNX/tree/main/onnx ·
https://huggingface.co/imgdesignart/realesrgan-x4-onnx/tree/main/onnx ·
https://huggingface.co/facefusion/models-3.0.0/tree/main (Real-ESRGAN, SPAN, HAT, RetinaFace, SCRFD, 2DFAN4,
GFPGAN, GPEN, CodeFormer, MDX-Net) ·
https://huggingface.co/kurzemnieks/nafnet-gopro-onnx/tree/main ·
https://huggingface.co/Heliosoph/scunet-onnx/tree/main ·
https://github.com/opencv/opencv_zoo/blob/main/models/face_detection_yunet/face_detection_yunet_2023mar.onnx ·
https://huggingface.co/nev/raft-large-onnx/tree/main ·
https://huggingface.co/t9749/rife-4.25-lite-onnx/tree/main ·
https://huggingface.co/yuvraj108c/rife-onnx/tree/main ·
https://github.com/PeterL1n/RobustVideoMatting/releases/tag/v1.0.0 ·
https://huggingface.co/hkchengrex/Cutie-onnx/tree/main ·
https://huggingface.co/onnx-community/whisper-base/tree/main/onnx ·
https://huggingface.co/onnx-community/whisper-large-v3-turbo/tree/main/onnx ·
https://huggingface.co/onnx-community/moonshine-base-ONNX/tree/main/onnx ·
https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/tree/main ·
https://huggingface.co/nsosu/demucs-onnx/tree/main ·
https://huggingface.co/koidn/bs-roformer-sw-onnx/tree/main ·
https://huggingface.co/istupakov/silero-vad-onnx/tree/main ·
https://huggingface.co/onnx-community/pyannote-segmentation-3.0/tree/main/onnx ·
https://huggingface.co/onnx-community/wespeaker-voxceleb-resnet34-LM/tree/main/onnx ·
https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det_onnx/tree/main ·
https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_rec_onnx/tree/main ·
https://huggingface.co/PaddlePaddle/PP-OCRv5_server_det_onnx/tree/main ·
https://huggingface.co/PaddlePaddle/PP-OCRv5_server_rec_onnx/tree/main ·
https://huggingface.co/Xenova/clip-vit-base-patch32/tree/main/onnx ·
https://huggingface.co/Xenova/siglip-base-patch16-224/tree/main/onnx ·
https://huggingface.co/onnx-community/dinov2-small/tree/main/onnx ·
https://huggingface.co/fsw/aesthetic-predictor-v2-5_onnx/tree/main ·
https://huggingface.co/Carve/LaMa-ONNX ·
https://huggingface.co/anyisalin/migan-onnx/tree/main/onnx ·
https://huggingface.co/RanaLLC/stable-diffusion-v1-5-inpainting-onnx-fp16/tree/main ·
https://huggingface.co/jdp8/stable-diffusion-2-inpainting-onnx-fp32/tree/main

Operator specifications:
https://onnx.ai/onnx/operators/onnx__DFT.html ·
https://onnx.ai/onnx/operators/onnx__STFT.html ·
https://onnx.ai/onnx/operators/onnx__MelWeightMatrix.html ·
https://onnx.ai/onnx/operators/onnx__DeformConv.html ·
https://onnx.ai/onnx/operators/onnx__GridSample.html ·
https://onnx.ai/onnx/operators/onnx__NonMaxSuppression.html ·
https://onnx.ai/onnx/operators/onnx__NonZero.html ·
https://onnx.ai/onnx/operators/onnx__TopK.html ·
https://onnx.ai/onnx/operators/onnx__Loop.html ·
https://onnx.ai/onnx/operators/onnx__If.html ·
https://onnx.ai/onnx/operators/onnx__ScatterND.html ·
https://onnx.ai/onnx/operators/onnx__LSTM.html ·
https://onnx.ai/onnx/operators/onnx__LayerNormalization.html ·
https://onnx.ai/onnx/operators/onnx__GroupNormalization.html ·
https://onnx.ai/onnx/operators/onnx__Einsum.html ·
https://onnx.ai/onnx/operators/onnx__DepthToSpace.html ·
https://onnx.ai/onnx/operators/onnx__Resize.html ·
https://onnx.ai/onnx/operators/onnx__Attention.html ·
https://onnx.ai/onnx/operators/onnx__RMSNormalization.html ·
https://raw.githubusercontent.com/Microsoft/onnxruntime/refs/heads/main/docs/OperatorKernels.md

## 8 Unverified

- **NAFNet licence.** The repository's licence text was not readable on the fetched page; the export card says MIT.
- **RVM weights licence.** The code is GPL-3.0; whether the released weights carry the same licence was not
  confirmed.
- **SAM 3 licence terms.** The repository names a "SAM License"; the licence file was not opened.
- **BS-RoFormer weights.** The measured export names no licence; its base model's terms were not checked.
- **MediaPipe Face Landmarker licence and format.** The guide page states neither; Apache-2.0 and TFLite are
  assumptions, not facts.
- **2DFAN4 licence, Real-ESRGAN parameter count, RAFT parameter count.** Not found on the pages read. RAFT's 5.3M
  and LaMa's 51M parameters appear only in summaries of unread page sections.
- **YuNet benchmark unit.** The table gives 0.69 for an i7-12700K without stating the unit; milliseconds is likely
  but not stated.
- **PP-OCRv5 recognition timing hardware.** The recognition table's hardware was not in the part read verbatim; the
  detection table names a Tesla T4 and a Xeon Gold 6271C.
- **Stable Diffusion speed.** A search snippet credits about 75 SD 1.5 images per minute at 512 × 512 to an RTX 4090
  with TensorRT (Tom's Hardware), but the article body could not be read. No speed is claimed in the table.
- **CPU speeds for most image classes.** Only YuNet, PP-OCRv5, Silero VAD, Demucs and faster-whisper give CPU
  figures in the sources read.
- **Depth Anything V2 latency.** The figures quoted are for V1 at the same sizes; V2's own README gives none.
- **SAM 2 video memory.** `num_maskmem: 7` is from the config file; how much memory that is per frame was not
  measured, and no ONNX export of the video memory modules was found.
- **Attention head counts.** The `nn.tensor` checks give attention per head; head counts were not read from
  configs, except that "eight heads" for Stable Diffusion 1.5 is from general knowledge and not confirmed.
- **pyannote `If` and clustering.** Why the pyannote export contains an `If`, and which clustering the diarization
  pipeline uses, were not traced.
- **Internal tensor ranks.** Only graph inputs and outputs were read; Swin-style window partitions may use rank 6
  inside BiRefNet, SCUNet and HAT. Not measured.
- **ONNX Runtime CPU kernels.** A reading of the kernel table found CPU kernels for `DFT`, `STFT`, `DeformConv` and
  `GridSample` and none for `NonMaxSuppression`; the last is surprising and was not checked again.
- **Earliest opset of `Attention` and `Loop`.** The spec pages were only partly read; `Attention` showed version 25.
- **`Resize` modes per export.** Which interpolation mode and coordinate convention each export uses was not
  tallied.
- **Skin retouching.** No maintained open model was found; one research repository has a checkpoint without a stated
  licence.
