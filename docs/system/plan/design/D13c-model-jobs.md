# D13c · Local model jobs and generative fill

> **Integrator note (Fable, 15 December 2026).** Task J1, Opus 5.5 High. Recorded as delivered. The author had web
> search but no page reader: **every licence row is from a search excerpt or is unverified**, and every performance
> figure is a third party's. Nothing was measured. A primary-page licence read is queued. Service-backed generation
> (PC097, PC098) stays blocked by the no-network policy. Limits are tracked in the [register](LIMITS.md).

**15 December 2026 · task J1 · draft, not reviewed.** Domain architect for local model jobs (D13c in the
[merge record](D03-merge.md)). Inputs: home `919f5175d62d` (RULES, design README, BRIEF, PARALLEL, D01, D03-astra,
D03-merge, D04-contract, cases.tsv; `docs/system/{sdk,compute,limits,decisions}.md` and
`docs/system/needs/{models.md,checks/model-contract.md}` at that commit). App pins read-only and verified as HEAD:
PhotoCraft `f488dbacd4bb`, EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`. Public web search on
15 December 2026. No builds, no execution, no model downloads. Nothing here is measured by us.

Labels: **[obs]** source observation at a pin · **[pub]** published figure (whose, which hardware) · **[inf]**
inference · **[prop]** proposal. This run had web search but no page reader. A licence read from a search excerpt
of the primary page is marked **excerpt**; one seen only on mirrors is **unverified**. Nothing here is legal advice
or a cleared right.

## 0. The answer in one paragraph

A plugin author ships generative fill as a **Job** whose Rust guest sequences a model pipeline it does not execute.
The kit's **host inference service** (`inference@1`, profile `craft-nn-1`, D66/D123) runs every graph on the
user's GPU or CPU, from **model packs** the user installs as local files into a host model folder, keyed by digest.
The guest returns **sealed candidates** through `offer_choices`. The host keeps them in a per-document **choice
tray** after the guest instance is torn down. The user adopts exactly one, which becomes one undoable raster layer
with an **independent coverage mask** and a provenance record. The document saves those pixels, so it reopens with
neither the plugin nor the model. Video model work (matting, removal, interpolation, speech) runs as Jobs that write
**generated media** owned by the placement, so playback and export read media, not models. What stays impossible:
driving any service, local or remote (PC097, PC098, PR098, PR099); models whose bytes or working set exceed the pack
and pool limits on a 16 GB machine (SDXL, FLUX.1 Fill); shipping non-commercial or GPL-tangled weights in a sold
plugin; bit-exact regeneration on another machine; per-frame diffusion in live preview.

## 1. What exists today

All [obs]. Paths are relative to the named repository; home paths are at `919f5175d62d`.

- **E1** Inference is already a host service in the design: `Inference::infer` as a raster plan node,
  `Services::infer` and `transform` for Jobs, tensor handles that cannot be `Data`, retained tensors bound to one
  owner. `docs/system/sdk.md:1044`, `:3467`–`:3496`.
- **E2** `craft-nn-1` is a partial ONNX import: opsets 7–19, no control flow, no `STFT`, no `DeformConv`; f32, f16,
  i8 and u8 only. `docs/system/compute.md:1137`, `:1184`, `:1371`.
- **E3** Limits: `model.pack` 4 GiB, `nn.tensor` 1 GiB, `nn.nodes` 16,384, `nn.time` = the caller's
  `call.elapsed` (60 s per Job unit), `job.elapsed` 10 min per unit, `memory.pool` one quarter of RAM for all
  plugin memory in one app. `docs/system/limits.md:102`, `:148`, `:200`–`:211`; `compute.md:1427`.
- **E4** `JobEnd` is `Done`, `DoneWith` or `Partial`; a checkpoint commits its unit into history.
  `docs/system/sdk.md:2835`, `:2865`.
- **E5** A `.craftmodel` pack is "installed beside the package". `docs/system/sdk.md:3240`.
- **E6** No measured graph is qualified; the sixteen model classes are test targets; diffusion is "an unproved
  Job target". `docs/system/needs/checks/model-contract.md` opening; `needs/models.md` §3.1 class 16.
- **E7** PhotoCraft content-aware fill snapshots the document, bounds a window and runs cancellable per row band on
  a worker. `plugins-photocraft/crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:273`, `:465`–`:474`.
- **E8** Its fill to a new layer **multiplies alpha by selection coverage** (`rgba[3] * c`) and inserts above the
  source in one `Session::edit`. Same file `:596`, `:608`, `:615`.
- **E9** PhotoCraft applies a job result only if the whole document is still the captured snapshot; any change
  discards it. `plugins-photocraft/crates/engine-core/src/jobs.rs:2369`, `:2404`–`:2406`.
- **E11** EffectCraft has a **native** model folder: install from file or download through the system `curl`,
  SHA-256 against a registry, licence notice kept, weights never bundled.
  `plugins-effectcraft/crates/engine/src/analysis/models.rs:1`–`:13`, `:179`.
- **E12** EffectCraft's Roto Brush runs a hand-ported SAM 2.1 on candle `=0.9.2` on the CPU plus its own wgpu
  kernels, because candle has no backend for AMD. `plugins-effectcraft/crates/sam2/Cargo.toml:19`;
  `src/lib.rs:1`–`:5`; `src/gpu.rs:1`–`:7`.
- **E13** FilmCraft text to speech uses candle `0.11.1` behind the optional feature `kokoro`, weights "downloaded on
  first use"; speech to text is `craft-asr` from craft-libs. `plugins-filmcraft/crates/tts/Cargo.toml:15`, `:24`;
  `crates/tts/src/kokoro.rs:6`; `plugins-filmcraft/Cargo.toml:103`.

E11–E13 are **native features**, not plugin capability, and nothing below credits them. They are evidence: two
editors already pin two candle versions, and one editor already needed its own GPU kernels.

## 2. Who runs inference

### 2.1 The three candidates

**(a) The guest does the tensor maths in Wasm.**
- Speed: CPU only, 128-bit Wasm SIMD. No published figure found. If D13b lands on an in-process interpreter the
  guest is documented at about ten times slower ([D03-merge](D03-merge.md) F1-O2). [inf]
- Memory: `memory_max` at most 4 GiB (`limits.md:101`). SD 1.5 f16 weights alone are 2,035 MiB
  (`model-contract.md`, Fill row), before activations.
- GPU sharing: none. Permission: strongest, the sandbox. Author effort: port a framework to Wasm, write kernels.
- Cannot run: anything near a gigabyte of weights, anything that needs a GPU to finish in time.

**(b) A host inference service the guest drives by declared graph and handle.**
- Speed [pub]: Apple's Core ML Stable Diffusion README reports about 18 s per 512² image on an M1 Max (November 2022
  table), seen only in search excerpts whose copies disagree across versions: **unverified**. No candle or wgpu
  SD figure found. Tom's Hardware, SD 1.5 at 512², tuned: Arc A770 16 GB 15.4 images/min, RX 7900 XTX 26,
  RTX 4090 75 (search excerpt of [the article][toms]; no RTX 4060 figure obtained). Robust Video Matting 172 FPS
  HD on an RTX 3090 at FP16 and RIFE 30+ FPS for 2× 720p on an RTX 2080 Ti, both repository claims recorded in
  `needs/models.md` §3.
- Memory and GPU: weights mapped read-only by the host; the host picks the device and admits against the editor's
  own budgets. Permission: strong; a graph is data and the profile refuses custom operators (`compute.md:1157`).
- Author effort: export a graph within `craft-nn-1` and write the loop. Cannot run: operators outside the profile
  (`If`, `STFT`, `DeformConv`, bf16, fp8) until requalified.

**(c) A native helper process the author ships.**
- Speed and memory: the ceiling of (b), unbounded unless the OS bounds it; no shared admission with the editor.
- Permission: **none enforceable.** A native binary can open sockets, which breaks rule 16.
- Author effort: write, sign and support a native app per platform. Cannot run: nothing technically.

### 2.2 Recommendation

**(b) the host inference service**, as D66 already decided. This chapter adds three things D66 left open. [prop]

1. **The executor is a kit detail behind `craft-nn-1`.** The wire is the converted graph, never a framework.
   Candidates for a kit crate (call it `ext-nn`): a wgpu GPU backend (the editors already render with wgpu, and E12
   shows hand kernels run on every vendor), Burn/CubeCL as a source of kernels ([burn-onnx][burn], excerpt), and
   candle on the CPU as the reference. ONNX Runtime through `ort` with the Core ML provider ([ORT Core ML][ortcml],
   excerpt) is a likely fast Apple route but links a C++ runtime: an owner decision, not a default. Do not pick
   candle because it is present: two pinned versions (E12, E13) and no AMD GPU path (E12).
2. **wasi-nn is a shape, not a dependency.** Its model is backend, graph, tensors, compute and outputs
   ([wasi-nn][wasinn], excerpt). Wasmtime gates ONNX, OpenVINO, PyTorch and WinML backends behind features and hands
   a backend whatever bytes it takes ([wasmtime-wasi-nn backends][wtnn], excerpt). That gives no profile, no
   admission, no tensor ownership and no consent. Keep our typed imports. A later wasi-nn shim could map `load` to
   "select a declared pack by local ID" and nothing else.
3. **Process placement.** Jobs run model work in the **one signed runner process** that D04 §4 option (b) already
   proposes, not in the editor. Cancel by kill is certain, two gigabytes of weights are not editor memory, and a
   model crash cannot take the document. Copy cost is small against seconds of diffusion: one 1024² RGBA f32 crop
   is 16 MiB [inf]. Live raster `Op::Infer` (per-frame matting, depth) may stay in the editor process to share the
   device. That is a separate qualification.

**Runner-up: (a) for small models only**, such as a 27 MB GAN inpainter or a matte refiner whose operators fall
outside the profile. It keeps authors unblocked while the profile grows. **What would flip it:** fewer than half of
the target pipelines in §7 qualify under `craft-nn-1` after two profile revisions, or the D13b measurement shows
compiled Wasm SIMD within 3× of host CPU kernels on the same graph. (c) stays rejected for third parties; a
first-party model worker is a deployment of (b).

## 3. Weights without a network or a store

### 3.1 Where the bytes come from

- **Inside the `.craftplugin`.** Fits graphs up to `package.member` (256 MiB). Every plugin that wants SD 1.5 would
  carry two gigabytes, with no sharing.
- **A pack "beside the package"** (today, E5). Up to 4 GiB per pack. It ties a pack to one package, so a second
  plugin needs a second copy.
- **A host model folder keyed by digest.** [prop] Same pack format. Many plugins and all three editors reference
  one file. It needs one install path in the kit; EffectCraft has a native precedent (E11).

**Proposal.** A user installs a `.craftmodel` by opening the file, exactly like a plugin. The kit copies it into one
per-user Craft model folder, verifies it (`compute.md:1384`, steps 1–4), stores it read-only under its content
digest and shows the licence. A manifest names packs by `{ id, digest }`, never by path. A missing pack makes the
dependent entry unavailable with "needs model X (digest …)". The host never searches the disk, downloads or
substitutes (acceptance test 1 in `model-contract.md`).

### 3.2 Size, integrity, mapping, sharing

- **Size.** Keep `model.pack` at 4 GiB for now; §6 shows what it excludes. A pipeline is several packs (text
  encoder, denoiser, decoder), each verified alone and budgeted together (`compute.md:1145`).
- **Integrity pin.** SHA-256 of the whole pack at install; the manifest digest must match. On each load the host
  rechecks file identity (size, modification time, read-only state) and the digest of the pack index, and rehashes
  fully when identity changed. A 2 GiB rehash at about 2 GB/s takes about a second, acceptable per Job. [inf]
- **Memory mapping.** Map weight ranges read-only from the verified file; never copy them into guest memory. GPU
  upload is a host copy charged to the device budget. A file changed after verification is the TOCTOU risk: the
  folder is host-owned and read-only, and a changed identity forces a rehash before the next mapping. [prop]
- **Sharing.** Within one editor: one resident copy per `(digest, backend, precision)`, reference-counted across
  plugins and Jobs, evicted when idle under pressure. Across editors the file is shared and memory is not. On
  unified memory two editors each holding SD 1.5 f16 cost about 4 GB [inf]; admission must see the system total.
- **Licence shown.** `model.json` carries a licence id **and** the full licence text with any use-restriction
  attachment. Install shows it. A use-restricted licence (OpenRAIL family) needs an explicit accept, stored
  locally. The Plugins window lists which entries depend on the pack. The host never decides whether a use is
  commercial.

### 3.3 Who carries the licence duty [inf]

The host distributes nothing (no store), so it is not a distributor. A **plugin author who bundles or hands out a
pack** is a distributor and carries the redistribution duties. For OpenRAIL-M that means passing on the use
restrictions of Attachment A and a copy of the licence ([CompVis licence text][sdlic], excerpt). A **user who
obtains a pack elsewhere** and installs it is the licensee for their own use. The kit shows the text, records the
acceptance and never moves weights between machines.

## 4. The job contract

### 4.1 Hand-offs from selection to saved document

- **H1 · Capture.** The user chooses *Edit ▸ Local fill* on a selection. PhotoCraft, on its UI thread, fixes the
  ticket: package digest, entry, grant generation, document id, target layer id, document snapshot and selection
  coverage. Checks: entry on, grant held, pixel layer unlocked (as `content_aware.rs:446`–`:462`).
- **H2 · Parameters.** A kit-painted dialog takes prompt, seed, count and steps into the `Params` value.
- **H3 · Admission.** The kit sums pack estimates from `model.json`, peak activations at the declared shape,
  retained tensors and candidate storage. Over budget: refuse with the number.
- **H4 · Context crop.** PhotoCraft, through the kit's `FillTarget`, produces crop pixels, a model-scale mask,
  origin and scale. Checks: crop inside the canvas, sides a multiple of 8.
- **H5 · Run.** In the runner, the guest loop drives the host service by handle; only latents (64 KiB) are read.
  `cx.check()` per step, `nn.time` per call.
- **H6 · Offer.** The guest calls `offer_choices` with N sealed `LayerCandidate`s made from host tensors by
  `to_raster`. Checks: extent, finiteness, coverage identical to H1.
- **H7 · Teardown.** The kit drops the guest instance and releases tensor handles; candidates stay in the tray.
  The tray opens only after the instance count is zero.
- **H8 · Review.** PhotoCraft draws candidate previews as a canvas overlay, never in the layer stack, prefix
  cache, autosave or export.
- **H9 · Adopt.** The user picks one in trusted UI. The tray must be `Offered`; the recheck of §4.4 runs.
- **H10 · Commit.** One `Session::edit` inserts a raster layer, its mask and a provenance record: one history entry.
- **H11 · Save** through `save_through`, atomically, as today. **H12 · Reopen:** a native layer; no plugin or pack
  is needed and no dependency state exists, because none was saved.

### 4.2 SDK additions [prop]

```rust
pub enum JobEnd { Done, DoneWith(Report), Partial(PartialResult), Choices(ChoiceSet) }

impl<E: Entry> JobCx<'_, E> {
    pub fn fill_target(&mut self) -> Result<FillTarget>;
    pub fn offer_choices(&mut self, t: &FillTarget, c: Vec<LayerCandidate>) -> Result<JobEnd>;
}
impl FillTarget {
    pub fn context(&self, spec: ContextSpec) -> Result<FillCrop>;
}
impl FillCrop {
    pub fn pixels(&self) -> &RasterSource;
    pub fn mask_at(&self, w: u32, h: u32) -> Result<RasterSource>;
    pub fn coverage(&self) -> CoverageSource;
}
impl TensorResults {
    pub fn to_raster(&self, port: &str, map: &ImageMap) -> Result<RasterSource>;
}
pub struct LayerCandidate {
    pub pixels: RasterSource,
    pub coverage: CoverageSource,
    pub record: GenerationRecord,
}
```

`offer_choices` is final: it is the only `JobEnd` such a Job may return, so no checkpoint precedes it and nothing
commits before adoption. That answers E4, where a checkpoint commits. It starts as a PhotoCraft slot extension
(`photo.selection-job`), as A1 proposed. `to_raster` is required: without it every 1024² f32 candidate is 16 MiB
copied into and out of guest memory [inf].

### 4.3 Each concern

- **Selection and coverage.** Coverage is captured at H1 at full resolution and never changes. The model sees a
  binarised, resized mask (H4). The adopted layer gets the generated pixels with their own alpha over the crop and
  the captured coverage as a separate layer mask, so coverage applies once. This replaces E8's `alpha × coverage`
  for this route; the native content-aware command may keep its behaviour.
- **Prompt and seed.** The seed is a `u64` parameter; candidate *i* uses `seed + i`. The prompt lives in the Job
  parameters and the tray. It is **not** saved unless the user ticks *Keep prompt with layer*. History shows
  "Local fill", never the prompt. Emptying the tray drops the prompt.
- **Tiles and context crops.** Diffusion attends across its whole latent, so the crop is one tile. Crop = selection
  bounds plus a 25 % margin, clipped to the canvas, scaled to the model side (512 for SD 1.5 and SD 2 inpainting)
  and snapped to 8. A larger selection is downscaled and its result upscaled into the mask: a visible quality loss,
  stated in the dialog. LaMa-class models (fixed 512 export, `models.md` §3.1) use the same rule.
- **Progress.** One step is one denoiser call, two with guidance. `cx.progress(step / total)`.
- **Cancel.** Checked between calls. Worst case is one denoiser call plus a GPU drain; after a grace period the
  runner is killed. Cancel leaves the tray empty and the document untouched.
- **Resource admission.** H3 charges weights, peak activations of the largest graph, retained tensors (text
  embeddings, latents) and N candidates at crop size. Three 1024² RGBA f32 candidates are 48 MiB.
- **Checkpoints.** None: one unit. `job.elapsed` bounds the run. At 25 steps × 2 calls × 3 candidates a GPU is far
  inside 10 minutes [inf]; a CPU fallback may not be (J1-U9).
- **Determinism.** Same packs, backend generation, seed and parameters on the same machine should reproduce within
  float tolerance. Nothing promises bit equality across devices. Accepted pixels are saved, so nothing regenerates.

### 4.4 Choice custody (M3, A1-O3) [prop]

The **tray** is a kit object owned by PhotoCraft's session, one per document.

```text
Offered --adopt--> Adopting --commit ok--> Adopted   (terminal, tray emptied)
   |                  `--recheck fails---> Retired   (terminal, zero edits)
   `--discard, close, target or selection changed, grant revoked, pack removed, expiry--> Retired
```

- Key: `(document id, target layer id, captured snapshot, coverage digest, grant generation, job id)`.
- Memory only. Never in the document, autosave, recovery or exports. A crash loses unadopted candidates.
- **Recheck at adopt**, on PhotoCraft's commit path: document open; grant generation unchanged; target layer
  present; coverage unchanged; document unchanged since capture. The last check is E9's whole-snapshot rule: safe,
  but any touch during review retires the candidates. A narrower rule (only the target layer's content revision and
  canvas geometry) needs a per-layer revision PhotoCraft may not have (requested investigation R3).
- Adoption is a host UI action. No guest code runs after H7; a guest cannot adopt, re-offer or read the tray.
- Exactly once: `Adopting` is entered by compare-and-swap; a second adopt sees a terminal state and is refused.
- Saved provenance, an unknown-record-preserving layer field: package digest, entry id, pack digests, backend
  generation, seed, sampler, steps, guidance, crop rectangle and scale, candidate index, time, and the prompt only if
  kept. It is information, not a dependency: a missing plugin never changes the layer.

### 4.5 Fixture F-J1 for A1-O3 [prop]

Pipeline: SD 1.5 inpainting at 512 as four f16 packs pinned by digest (text encoder, UNet, VAE encoder, VAE
decoder) plus the host's versioned BPE vocabulary. Document 2048 × 1536 RGBA f32, one pixel layer `L` holding an
asymmetric ramp and a one-pixel sentinel grid. Selection: a 16 px feathered ellipse inside (520, 388, 1024, 1024).

1. Run with count 3, seed 7, 25 steps, guidance 7.5. The Job ends with `Choices` holding three candidates.
2. Assert the guest instance count is 0 and no tensor handle is live before the tray is drawn.
3. **Unequal:** every pair of candidates differs by more than 1/255 on at least 1 % of covered pixels.
4. Negative controls, each a fresh run, each ending with **zero** document edits and an empty tray: cancel at step
   10; edit `L` during review; change the selection; revoke the grant; close the document; fail admission at H3;
   remove one pack during review.
5. Adopt candidate 2. History grows by exactly one. A new layer sits directly above `L`. Its pixels equal the tray
   pixels bit for bit over the crop and are zero outside it; its mask equals the captured coverage bit for bit; `L`
   is unchanged bit for bit. A second adopt is refused.
6. Save natively, quit, move the plugin package and all four packs out of their folders, relaunch, reopen. Layer,
   mask and composite equal the pre-save values bit for bit; the provenance record is present; the prompt is absent;
   no missing-plugin state is shown.
7. Undo removes the layer and restores the prior composite; redo restores it; the tray stays empty.
8. Export layered PSD and reopen it: one layer with a layer mask, differing only by 16-bit quantization.

**Proposed withdrawal condition for A1-O3:** steps 1–7 pass on one Mac and one discrete-GPU machine. Only Astra can
withdraw it.

## 5. Video

### 5.1 Three execution classes

- **V1 · Stateless per frame**: depth, upscale, single-frame denoise, per-frame style. Live raster `Op::Infer` in
  the plan; preview pending past 250 ms. The placement is saved; export runs the model (D04 driver).
- **V2 · Sequential state**: video matting with recurrence, tracking with memory (SAM 2 video, Cutie). A Job runs
  over the clip in source order with retained state per frame and writes **generated media** (a matte sequence)
  owned by the placement. Render reads it.
- **V3 · Whole-clip result**: object removal across frames, retiming to new frames, speech to text. A Job whose
  result is adopted as in §4: a new media item or text data, one undo step, saved without the model.

V2 cannot run inside a random-access render: a seek to frame 900 would replay frames 0–899 through the recurrent
state. So the model runs once, in order, and render becomes a read [inf]. V3 reuses the tray with one or a few
candidates.

### 5.2 Temporal consistency

- V1 models flicker when frames are processed independently (depth, style). An author can stabilise with D13a
  temporal reads (`Sample::SourceOrdinal(±1)`) and a blend, ordinary graph work. Identity flips remain: partial.
- V2 consistency is the model's recurrence. The host feeds frames in **decoded source order**, resets at cuts and
  records which decoded picture each result belongs to (A2-O2, D13e). Without decoded identity a cached matte can be
  applied to a substituted frame.
- V3 removal needs propagation from clean frames along flow, then image inpainting only where no frame saw the
  background. Per-frame inpainting alone flickers. The measured RAFT export is fixed at 520 × 960 and its all-pairs
  volume cannot tile (`model-contract.md`, Global flow row); RIFE-class flow is lighter. Partial until a
  flow-guided pipeline qualifies (J1-U14).
- Interpolation (RIFE) is V1 with two temporal inputs and a timestep. It belongs in the plan with D13a's
  `SourceOrdinal` bases; under reverse and holds the endpoints follow D13a.

### 5.3 Caching results as media [prop]

Generated media is a placement-owned, content-addressed asset. Key: decoded source identity per frame, pack
digests, backend generation, parameters and Job id. It is saved with the project or beside it, read by viewer,
thumbnails and every export route, and gives the effect the D04 disposition **frozen**. A changed source (slip,
extended trim, relink) marks the uncovered range stale and the placement shows "analysis needed". Export refuses
stale ranges rather than reuse neighbours. Size [inf]: a 4K 8-bit matte is 8,294,400 bytes per frame raw, so one
minute at 24 fps is 11.9 GB raw. The store must compress (lossless single channel) and admit disk use.

### 5.4 What EffectCraft and FilmCraft need natively

- **Generated media store** per placement, saved, read by every consumer in D04 §2. New in both. How the native
  Roto Brush keeps propagated masks was not traced; plugins cannot reach it. FC render previews key on content only.
- **Decoded source identity per frame** (D13e) and **an in-order Job lane** with reset at cuts and per-frame
  cancel. EC has native analysis lanes (E11) without a kit binding; FC's clip and sequence clocks differ (A1).
- **Adoption** of media (EC: new layer; FC: new clip version) and of text (FC: caption track), one undo each.
- **One model budget.** Both editors load native models outside any kit budget today (E11, E13).

Speech to text: a Job binds the clip's audio, uses host `transform` for mel features and BPE tokens, drives encoder
and **split** decoder graphs (the merged decoder's `If` is refused, `compute.md:1373`) and offers a timed
transcript. FilmCraft adopts it as a caption track. The transcript is data and reopens without the model.

## 6. What is unavailable and why

Each item is its own claim. Fields: first failing step · root cause class · remedy · phase (BRIEF increments;
"none" means no phase under current policy) · deciding test · remaining loss.

- **J1-U1 · PC097, fill a selection through a local generation server.** Fails: the guest needs a loopback socket;
  no socket import exists. Cause: policy (rule 16; README: no guest networking, local services included). Remedy:
  none; §4 offers an offline workflow, not this integration. Phase: none. Test: owner decision. Loss: existing
  server graphs, custom nodes and adapters.
- **J1-U2 · PC098, prompted inpaint and outpaint through a local web UI server.** As U1. Outpaint also needs a
  canvas-extend operation. Cause: policy. Phase: none. Test: owner decision. Loss: as U1.
- **J1-U3 · PR098, PR099, restyle or edit a clip through a cloud service.** Fails: outbound connection. Cause:
  policy and external dependency (accounts, terms, the service). Remedy: none. Phase: none. Loss: cloud models.
- **J1-U4 · FLUX.1 Fill [dev] as a local fill model.** Fails at pack check: 12 B parameters, about 24 GB in bf16
  ([discussion on the model page][fluxsize], excerpt), above the 4 GiB pack; bf16 and fp8 are not `craft-nn-1`
  types. Cause: licensing (non-commercial, §7), SDK limits and dtype, hardware. Remedy: a user installs it for
  permitted personal use; a pack format beyond 4 GiB; a bf16 or qualified i8 path; the budget rule of U5. Phase:
  specialized workloads. Test: a converted pipeline passes check and F-J1 on a 64 GB machine. Loss: commercial use
  and 16 GB machines.
- **J1-U5 · SDXL inpainting on a 16 GB machine.** Fails at admission: about 3 B parameters in f16 is 6.0 GB
  (`model-contract.md`, Fill row), above a 4 GiB `memory.pool` at 16 GB RAM (`limits.md:102`). The f16 UNet alone
  likely exceeds one 4 GiB pack [inf]. Cause: SDK limits, hardware. Remedy: a model budget on unified memory apart
  from the plugin pool (for example up to half of RAM for one admitted Job, shown to the user); multi-file packs; a
  qualified i8 path. Phase: specialized workloads. Test: SDXL F-J1 on a 16 GB Mac at peak resident ≤ 8 GiB with the
  editor responsive. Loss: native 1024 fill on small machines.
- **J1-U6 · Non-commercial weights in a sold plugin** (MatAnyone, Depth Anything V2 Base and Large, UMX-L). Fails:
  licence. Cause: licensing. Remedy: users install such packs themselves for permitted use; authors pick
  permissive models. Phase: any. Test: licence review per pack. Loss: some best-in-class matting and depth.
- **J1-U7 · Robust Video Matting as a shipped default.** Fails: code GPL-3.0, weights licence not stated, and the
  clean-room rule bars reading GPL code. Cause: licensing, policy. Remedy: SAM 2.1 video mode (Apache-2.0) or
  another permissive matting model, each qualified. Phase: advanced media. Test: independent review of the released
  weights' terms. Loss: RVM's speed (172 FPS HD on an RTX 3090, repository claim).
- **J1-U8 · LaMa as a pack.** Fails: the raw export has 17,480 nodes, above `nn.nodes` 16,384 before conversion,
  with 216 `Einsum` to lower (`models.md` §3.1). Cause: missing information (converted count unknown), SDK limit.
  Remedy: count the converted graph; a host FFT transform; or a higher node limit with a work bound. Phase:
  specialized workloads. Test: converted count ≤ 16,384 and a seam-free 512 fill. Loss: the best permissive
  non-diffusion remover until then.
- **J1-U9 · CPU-only diffusion in one Job unit.** Fails: 75 UNet calls must fit `job.elapsed` 10 min and each
  `nn.time` 60 s. Cause: hardware, SDK limits. Remedy: a final unit without checkpoint may run longer with the user's
  consent, or fewer candidates. Phase: specialized workloads. Test: SD 1.5, 25 steps, 3 candidates on the slowest
  supported CPU. Loss: fill on machines without a qualified GPU.
- **J1-U10 · Per-frame diffusion in live preview.** Fails: seconds per frame against a 250 ms preview. Cause:
  hardware. Remedy: a V3 Job with generated media. Phase: none for live use. Loss: interactive generative video.
- **J1-U11 · Bit-exact regeneration on another machine.** Fails: float order differs across devices. Cause:
  hardware. Remedy: accepted pixels are saved. Loss: identical re-rolls elsewhere.
- **J1-U12 · A guest running a large model itself.** Fails: `memory_max` 4 GiB, no GPU, possibly interpreted.
  Cause: SDK, hardware. Remedy: the host service.
- **J1-U13 · A third-party native model helper.** Fails: no network ban can be enforced. Cause: policy. Remedy:
  the host service. Phase: none. Test: owner decision. Loss: models needing unsupported operators.
- **J1-U14 · Cross-frame object removal.** Fails: no qualified flow-guided pipeline; the RAFT export is fixed and
  cannot tile. Cause: missing information, SDK. Remedy: qualify a flow pipeline at fixed sizes as a V3 Job. Phase:
  specialized workloads. Test: removal on a 1080p clip without flicker above a set threshold. Loss: until then,
  per-frame removal only.

**What a future network decision would have to cover.** This chapter proposes no exception. A decision would need
to state which principal opens connections (host only, or guest); allowed destinations (loopback only, named
hosts); what may leave the machine (pixels, masks, prompts, audio) and the consent per request; credential storage
and who sees tokens; how a saved document stays correct offline (accepted pixels only, as here); cancellation and
partial results; a log the user can inspect; revocation; responsibility for a service's terms; and whether a local
service counts as networking. Until then U1–U3 stay blocked.

## 7. Licences (accessed 15 December 2026)

Status **excerpt**: read from a search excerpt of the named primary page. **unverified**: mirrors only, or no text
seen. No page was read in full. "Ship" is an inference about a commercially sold plugin.

| Model | Licence | Primary page | Status | Ship |
|---|---|---|---|---|
| LaMa (big-lama) | Apache-2.0 (code; weight mirrors tagged so) | [LICENSE][lama] | unverified | Probably |
| SD 1.5 inpainting | CreativeML OpenRAIL-M, restrictions pass on | [card][sd15] [text][sdlic] | excerpt | Yes |
| SD 2 inpainting | CreativeML Open RAIL++-M | [repository][sd2] | unverified | Likely |
| SDXL inpainting 0.1 | openrail++; card also says "research purposes" | [card][sdxl] | excerpt | Unclear |
| FLUX.1 Fill [dev] | Non-Commercial; card allows commercial outputs | [card][fluxfill] [text][fluxlic] | excerpt | No |
| SAM 2.1 | Apache-2.0 checkpoints and code; BSD-3 optional part | [sam2][sam2] | excerpt | Yes |
| Robust Video Matting | Code GPL-3.0; weights not stated | [repository][rvm] | excerpt / unverified | No (U7) |
| MatAnyone | NTU S-Lab 1.0, non-commercial (third-party summary) | [project][matany] | unverified | No |
| Real-ESRGAN x4plus | BSD-3-Clause | [repository][esrgan] | unverified | Probably |
| RIFE (Practical-RIFE) | MIT, models under the same licence per README | [repository][rife] | unverified | Probably |
| Whisper incl. large-v3-turbo | MIT, code and weights | [repo][whisper], [card][turbo] | excerpt | Yes |
| Depth Anything V2 | Small Apache-2.0; Base, Large CC-BY-NC-4.0 | `models.md` §3 | unverified | Small only |

Notes: SDXL's "research purposes" wording conflicts with its licence and needs review. SD 2's repository is called
deprecated by a mirror. The LaMa and Real-ESRGAN rows rest on mirrors only; `models.md` cites the same files.

## 8. The smallest experiment

**Question.** Does a 1024 × 1024 local inpaint land in a PhotoCraft document as an editable layer that survives
save and reopen without the model?

**Setup.** One M-series Mac with 16 GB and one discrete-GPU machine. A private PhotoCraft build with the tray, the
`photo.selection-job` slot, layer-mask insert and the kit inference service, with SD 1.5 inpainting f16 packs. The
1024 × 1024 selection is downscaled to the 512 model side and the result upscaled into the mask (§4.3). Run F-J1
steps 1, 5 and 6 with count 1, then 3.

**It fails if any of these holds:**

- reopened layer pixels or mask differ from the tray pixels by **any** nonzero value (f32 document);
- history after adoption differs from **+1**, or any F-J1 step 4 control leaves a nonzero edit;
- peak resident memory of editor plus runner exceeds **6 GiB** on the 16 GB Mac;
- clearing the tray and the runner instance after cancel takes longer than **one denoiser call + 2 s**.

Wall time per candidate is recorded, not gated. A pass shows H1–H12 end to end. It says nothing about SDXL, video
or quality.

## 9. Author example

`Craft.toml`:

```toml
[package]
id = "example.local-fill"
version = "0.1.0"
api = 4

[[entry]]
id = "fill"
kind = "job"
name = "Local fill"
slot = "photo.selection-job"
requires = ["inference@1", "choices@1"]

asset = [
  { id = "text", kind = "asset.model", pack = { id = "sd15-inpaint-text-f16", digest = "sha256:<64 hex>" } },
  { id = "unet", kind = "asset.model", pack = { id = "sd15-inpaint-unet-f16", digest = "sha256:<64 hex>" } },
  { id = "vae-enc", kind = "asset.model", pack = { id = "sd15-vae-encoder-f16", digest = "sha256:<64 hex>" } },
  { id = "vae-dec", kind = "asset.model", pack = { id = "sd15-vae-decoder-f16", digest = "sha256:<64 hex>" } },
]

[[entry.fill.models]]
assets = ["text", "unet", "vae-enc", "vae-dec"]
required = true
helpers = ["clip-bpe@1"]
```

`src/lib.rs`:

```rust
use craft::job::{ContextSpec, FillCrop, GenerationRecord, Job, JobCx, JobEnd, LayerCandidate};
use craft::nn::{ImageMap, Inference, Model, RetainedTensor, TensorInput, TensorShape};
use craft::prelude::*;

const LATENT: usize = 4 * 64 * 64;
const SCALE: f32 = 0.18215;

#[derive(Params)]
pub struct Args {
    #[param(text, max_len = 300, label = "Describe the fill")]
    prompt: String,
    #[param(seed)]
    seed: u64,
    #[param(range = 1..=4, default = 3)]
    count: u8,
    #[param(range = 10..=50, default = 25)]
    steps: u16,
    #[param(range = 1.0..=12.0, default = 7.5)]
    guidance: f32,
}

#[derive(Default)]
pub struct LocalFill;

impl Job for LocalFill {
    type Params = Args;

    fn run(&mut self, cx: &mut JobCx<'_, Self>, a: &Args) -> Result<JobEnd> {
        let target = cx.fill_target()?;
        let crop = target.context(ContextSpec { side: 512, multiple: 8, margin_percent: 25 })?;
        let nn = cx.require::<Inference>();
        let (text, unet) = (nn.model("text")?, nn.model("unet")?);
        let (enc, dec) = (nn.model("vae-enc")?, nn.model("vae-dec")?);
        let cond = embed(cx, &text, &a.prompt)?;
        let uncond = embed(cx, &text, "")?;
        let masked = encode(cx, &enc, &crop)?;
        let mask = crop.mask_at(64, 64)?;
        let ts = timesteps(a.steps);
        let total = f32::from(a.count) * ts.len() as f32;
        let mut out = Vec::new();
        for i in 0..a.count {
            let seed = a.seed.wrapping_add(u64::from(i));
            let mut rng = cx.rng(seed);
            let mut x: Vec<f32> = (0..LATENT).map(|_| rng.normal()).collect();
            for (k, &t) in ts.iter().enumerate() {
                cx.check()?;
                cx.progress((f32::from(i) * ts.len() as f32 + k as f32) / total, "Generating")?;
                let e_c = denoise(cx, &unet, &x, &mask, &masked, &cond, t)?;
                let e_u = denoise(cx, &unet, &x, &mask, &masked, &uncond, t)?;
                let a_prev = ts.get(k + 1).map_or(1.0, |&p| alpha_bar(p));
                step(&mut x, &e_c, &e_u, a.guidance, alpha_bar(t), a_prev);
            }
            x.iter_mut().for_each(|v| *v /= SCALE);
            let decoded = cx.services().infer(&dec, &[TensorInput::slice("latent", shape4(), &x)])?;
            let pixels = decoded.to_raster("image", &ImageMap::rgb_signed_unit())?;
            let record = GenerationRecord::new(seed, "ddim", a.steps, a.guidance).with_prompt(&a.prompt);
            out.push(LayerCandidate { pixels, coverage: crop.coverage(), record });
        }
        cx.offer_choices(&target, out)
    }
}

fn embed(cx: &mut JobCx<'_, LocalFill>, text: &Model, prompt: &str) -> Result<RetainedTensor> {
    let mut s = cx.services();
    let mut ids = s.transform("clip-bpe@1", &[TensorInput::bytes("text", prompt.as_bytes())])?;
    let ids = ids.retain("ids")?;
    let mut h = s.infer(text, &[TensorInput::retained("input_ids", &ids)])?;
    h.retain("last_hidden_state")
}

fn encode(cx: &mut JobCx<'_, LocalFill>, enc: &Model, crop: &FillCrop) -> Result<RetainedTensor> {
    let input = TensorInput::raster("image", crop.pixels(), &ImageMap::rgb_signed_unit_masked());
    let mut r = cx.services().infer(enc, &[input])?;
    r.retain("latent_mean_scaled")
}

fn denoise(cx: &mut JobCx<'_, LocalFill>, unet: &Model, x: &[f32], mask: &RasterSource,
           masked: &RetainedTensor, text: &RetainedTensor, t: u32) -> Result<Vec<f32>> {
    let inputs = [
        TensorInput::slice("sample", shape4(), x),
        TensorInput::raster("mask", mask, &ImageMap::single_channel()),
        TensorInput::retained("masked_latent", masked),
        TensorInput::slice("timestep", TensorShape::scalar(), &[t as f32]),
        TensorInput::retained("encoder_hidden_states", text),
    ];
    let r = cx.services().infer(unet, &inputs)?;
    let mut eps = vec![0.0; LATENT];
    r.read("noise_pred", 0, &mut eps)?;
    Ok(eps)
}

fn step(x: &mut [f32], c: &[f32], u: &[f32], g: f32, a: f32, a_prev: f32) {
    for ((xi, ci), ui) in x.iter_mut().zip(c).zip(u) {
        let eps = ui + g * (ci - ui);
        let x0 = (*xi - (1.0 - a).sqrt() * eps) / a.sqrt();
        *xi = a_prev.sqrt() * x0 + (1.0 - a_prev).sqrt() * eps;
    }
}

fn alpha_bar(t: u32) -> f32 {
    let (b0, b1) = (0.00085_f64.sqrt(), 0.012_f64.sqrt());
    (0..=t).fold(1.0, |acc, i| {
        let b = b0 + (b1 - b0) * f64::from(i) / 999.0;
        acc * (1.0 - b * b)
    }) as f32
}

fn timesteps(n: u16) -> Vec<u32> {
    let stride = 1000 / u32::from(n.max(1));
    (0..u32::from(n)).rev().map(|i| i * stride + 1).collect()
}

fn shape4() -> TensorShape {
    TensorShape::new(&[1, 4, 64, 64])
}

craft::export_job!(LocalFill);
```

The author did not write a tokenizer, any tensor kernel, crop arithmetic, mask resizing, candidate storage, review
UI, adoption, undo, save or licence display. The author must know the pipeline's tensor ports, the scheduler maths
and the guidance loop. `with_prompt` puts the prompt into the candidate only; the host drops it at adoption unless
the user keeps it (§4.3). Every type above that is not in `sdk.md` today is part of the §4.2 proposal.

## 10. Checkpoint

- **Author can express (paper only):** selection-bound fill Jobs with sealed choices, clip Jobs writing generated
  media, live per-frame inference nodes. **Editors must change:** §4.4, §5.4 and the kit list in §2.2 and §4.2.
- **User sees:** prompt, progress, cancel, candidates over the canvas, one adoption, an ordinary masked layer, a
  licence at model install, refusals naming a missing pack or a memory shortfall.
- **Can still go wrong:** unverified licences; no executor measured; unified-memory contention between editor and
  runner; whole-snapshot recheck makes review fragile; cached video before D13e; pack and pool limits (U4, U5).

[toms]: https://www.tomshardware.com/pc-components/gpus/stable-diffusion-benchmarks
[burn]: https://docs.rs/crate/burn-onnx/latest
[ortcml]: https://onnxruntime.ai/docs/execution-providers/CoreML-ExecutionProvider.html
[wasinn]: https://github.com/WebAssembly/wasi-nn
[wtnn]: https://docs.wasmtime.dev/api/src/wasmtime_wasi_nn/backend/mod.rs.html
[sdlic]: https://huggingface.co/spaces/CompVis/stable-diffusion-license/raw/main/index.html
[fluxsize]: https://huggingface.co/black-forest-labs/FLUX.1-dev/discussions/1
[lama]: https://github.com/advimman/lama/blob/main/LICENSE
[sd15]: https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting
[sd2]: https://huggingface.co/stabilityai/stable-diffusion-2-inpainting
[sdxl]: https://huggingface.co/diffusers/stable-diffusion-xl-1.0-inpainting-0.1
[fluxfill]: https://huggingface.co/black-forest-labs/FLUX.1-Fill-dev
[fluxlic]: https://huggingface.co/black-forest-labs/FLUX.1-dev/blob/main/LICENSE.md
[sam2]: https://github.com/facebookresearch/sam2
[rvm]: https://github.com/PeterL1n/RobustVideoMatting
[matany]: https://pq-yang.github.io/projects/MatAnyone
[esrgan]: https://github.com/xinntao/Real-ESRGAN
[rife]: https://github.com/hzwer/Practical-RIFE
[whisper]: https://github.com/openai/whisper
[turbo]: https://huggingface.co/openai/whisper-large-v3-turbo
