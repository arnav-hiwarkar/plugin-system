# D48 · Offline model custody

> **Integrator note (Fable, 15 December 2026).** Task D48, returned by 08:27 UTC. Custody of model files with no
> network and no store: a separate local model file the user adds once, known only by its digest. By its own count it
> routes 2 of 39 offline-model rows; 35 stay gaps, mostly for want of a weights licence. Three owner questions. No
> reviewer is assigned yet. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch
> is in the [queue](QUEUE.md).

15 December 2026 · task D48 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`,
craft-libs `51a9d4eea55d`, kit `7c9c70be34e1`, design chapters at plugins-home `ed2af48` plus the working-tree drafts
named in the brief · Opus Medium design draft; source reading and arithmetic only; unreviewed. All five pins matched
HEAD before reading and every named input file was present. Nothing was built, run or downloaded. No web: model facts
come from R29 (and R13c where R29 is silent); anything beyond them is marked **unverified**. Numbers are marked
**(count)**, **(arith: inputs)** or **(cited: source)**. Nothing here is legal advice.

**Answer.** Custody is a separate local model file, `.craftmodel`, that the user opens once. The host checks it
and keeps it in one model folder, named by the SHA-256 of the file. Every plugin in all three editors that declares
that digest uses the same file (option b). A model's identity is its digest and nothing else. Only the host loads
model bytes, and only for entries whose manifest declares that digest. In the first release the host refuses any
weights licence outside a short permissive allowlist. A missing model is named, never replaced. The digest is part of
D40's `producer` and `resources` fields, so a result made with other weights is never served as current. D13c §3.1
already sketched this folder. This chapter settles it, makes it smaller and binds it to licences, D40 and the author
surface.

## 1. What the editors do today

Search terms (git grep over `*.rs` and `*.toml` in the three editors, craft-libs and the kit): `safetensors`,
`.onnx`, `.gguf`, `.pth`, `.tflite`, `hf_hub`, `huggingface`, `model_dir`, `models_dir`, `weights`, `sha256`,
`candle`, `craft-asr`, `craft-ai`, `include_bytes!`, `craftmodel`, `infer`, `licen`.

| Editor | Where weights live | Verified when | Licence handling | Source |
|---|---|---|---|---|
| EC | `<config dir>/models/<file>`, one file per registry entry | Install: size and SHA-256 against a compiled registry. Load: SHA-256 again (registry and SAM 2 paths) | Compiled allowlist of 7 SPDX ids; `<file>.NOTICE.txt` written beside the weights | see list below |
| FC | `<data dir>/models/<id>/` for Whisper (craft-asr) and Kokoro voices | Whisper: size and SHA-256 per file at download and at load. Kokoro: SHA-256 at download; no check seen in the load lines read | Consent object over a fingerprint of the manifest, licence and files; notice lists licences | see list below |
| PC | Compiled into the binary: one face-detector weight file | Not checked at run time: it is part of the build | `LICENSE-libfacedetection.txt` in the source tree | see list below |
| craft-libs `ai` | Downloaded GGUF LLMs | Hard-coded digest optional; `None` for all 3 entries, so the expected digest comes from an HTTP header | "permissive licenses only" curation rule | see list below |
| Kit | No model custody. Package limits only | — | — | see list below |

- EC: weights never bundled, file install or system `curl` download (`plugins-effectcraft/crates/engine/src/analysis/
  models.rs:1`–`:13`, `:655`); folder `plugins-effectcraft/crates/host/src/lib.rs:105`; "installed" means a file of
  the published size only (`analysis/models.rs:183`–`:186`); install checks size and SHA-256 and writes the notice
  (`:524`–`:533`); file install matches by digest (`:618`–`:629`); load reads the file and verifies
  (`:440`–`:447`, `plugins-effectcraft/crates/segment/src/lib.rs:283`–`:291`,
  `crates/sam2/src/mask.rs:144`–`:146`);
  allowlist `crates/segment/src/lib.rs:155`; registry of 6 models (count) with sizes and digests
  `crates/segment/src/lib.rs:157`–`:260`; candle `=0.9.2` `crates/sam2/Cargo.toml:19`.
- FC: folder `plugins-filmcraft/crates/engine/src/transcript.rs:39`–`:41`; speech folder and licence labels
  `crates/engine/src/speech_models.rs:1`–`:40`; download behind consent `:141`–`:157`; craft-asr pinned at a
  storytold craft-libs rev `plugins-filmcraft/Cargo.toml:103` (not the craft-libs pin above, so the craft-libs lines
  below may differ at FC's rev); Kokoro catalogue pinned by revision and SHA-256 `crates/tts/src/catalog.rs:1`–`:8`,
  `:29`, `:36`; Kokoro load `crates/tts/src/kokoro.rs:36`–`:44`.
- craft-libs: per-file size and SHA-256 at load `plugins-craft-libs/crates/asr/src/candle_backend/mod.rs:465`–`:475`;
  consent fingerprint `crates/asr/src/consent.rs:150`–`:175`; `verify_path` `crates/asr/src/manifest.rs:385`; LLM
  registry `crates/ai/src/registry.rs:1`–`:11`, `:45`, `:68`, `:83`, `:98`; header digest
  `crates/ai/src/fetch.rs:186`–`:191`. No editor manifest names `craft-ai` (count 0 matches in the three editors).
- PC: `plugins-photocraft/crates/algo/src/faces.rs:1`–`:13`; `crates/algo/src/faces/cnn.rs:8`
  (`include_bytes!("../../data/libfacedetection.bin")`, 106,643 B by file listing).
- Kit: `Kind::Plugin` allows 1 file up to 32 MiB; `Kind::Resource` 512 files, 64 MiB each, 256 MiB total
  (`plugins-craft-extensions/crates/ext-core/src/manifest.rs:38`–`:44`). Publisher is "a claim, never proof" (`:47`).
  No `craftmodel`, model pack or inference code (count 0 matches).

**Shipped inside an editor now:** one model. It is PhotoCraft's face detector, a CNN port of libfacedetection
under BSD-3, 106,643 B. EffectCraft and FilmCraft ship no weights and fetch or install them on request. **Precedent to
keep:** both EC and FC identify weights by SHA-256 and show a licence notice. EC also refuses licences outside an
allowlist. **Precedent to avoid:** EC treats a file as present on size alone (`:186`), and craft-libs takes its
expected digest from the network. Both are identity by stamp, the gap R40 §2 names.

## 2. Three custody options

Example inputs: SAM 2.1 L 897,897,416 B (cited: EC registry `segment/src/lib.rs:239`); MODNet 25,888,640 B
(cited: R29 row 3).

| | (a) Weights inside `.craftplugin` | (b) Separate `.craftmodel`, shared | (c) Host-shipped models only |
|---|---|---|---|
| User effort | One file to open | Two files, the model once per machine; a plugin with no model says which file is needed | None |
| Disk | One copy per plugin and per version: two plugins on SAM 2.1 L cost 1,795,794,832 B (arith: 2 × 897,897,416) | One copy per digest, whatever the number of plugins or editors | Every installer of every editor carries every model, used or not |
| Licence exposure | Plugin author redistributes weights; code and weights terms share one file and one consent | Whoever packs and hands out the `.craftmodel` redistributes; the user accepts per model, once | The editor vendor redistributes; EC states "Weights are never bundled" (`analysis/models.rs:9`) |
| Host can verify | Package digest covers weights. Today's format refuses it: `Plugin` = 1 file, 32 MiB (`manifest.rs:42`) | Whole-file SHA-256 at install and first load; licence id and text present; size; graph check | Compiled-in digest; nothing for any model the vendor did not choose |
| Breaks on another machine | Nothing extra, but anything over the package cap cannot exist; MODNet fits, SAM 2.1 L does not | The entry is unavailable, naming the model and digest; saved results still open (§6) | A different editor build may carry different weights; plugins cannot bring a model the vendor lacks |

**Recommendation for the first release: (b).** Four reasons:
- It is the only option where the weights' licence is shown and accepted on its own, apart from the plugin's code.
- It keeps the plugin format and its 32 MiB cap unchanged.
- One file serves all three editors.
- It matches what EC and FC already do natively: a per-user folder, SHA-256 and a licence notice.

(a) multiplies disk and licence duties per plugin. It also breaks the current package format. (c) cannot cover a
model the vendor did not choose, so it fails the owner's "full capability" order (`docs/goals.md`, trade-off 3).

**Withheld from the first release:**
- downloads of any kind;
- weights embedded in a `.craftplugin`;
- references by path;
- weights in guest memory;
- packs over 4 GiB, and more than 4 models per plugin;
- licences outside the allowlist (§5);
- a "collect models with project" command;
- in-place model updates;
- merging the EC and FC native model folders into this one.

## 3. The rule

1. A model is the exact bytes of one `.craftmodel` file, and its only identity is `sha256:<64 hex>` of that whole
   file. Name and version are display labels.
2. A model enters the machine only when the user opens a `.craftmodel`. The host then checks the format, size,
   graph profile and licence class, shows the licence, records acceptance, and copies the file unchanged and
   read-only into one per-user model folder as `<digest>.craftmodel`.
3. A plugin declares each model in its manifest as `name = digest`. `craft-ext pack` writes the digest, so the author
   never types it.
4. Only the host inference service loads a model, and only for an enabled entry of a plugin that declares that
   digest. It loads only from the model folder, after a full rehash on first load in each editor process. The guest
   receives tensors or images, never weight bytes, paths or other digests.
5. If a declared digest is absent or fails its rehash, the entries that need it are unavailable with "needs model
   <label> (sha256:<first 12>)". No guest call runs. The host never searches, downloads or uses a model with another
   digest, even one with the same name.
6. The declared digests are inside the package content root that D40's `producer` field pins. The host also folds
   each digest it actually loaded into D40's `resources` field.
7. So a cached or saved result made with other weights fails D40's equality. Under D40 rule 8 it is recomputed when
   the model is present, otherwise refused with its occurrence named. It is never served as current.
8. Changing weights means a new `.craftmodel` and a new plugin version that declares it. Old and new digests can sit
   side by side, and each document keeps the pin it was made with.

Why rehash on first load rather than trust a size and modification-time stamp: R40 §2 shows that stamps have no
issuer. EC's size-only check (`analysis/models.rs:186`) is that gap. Cost: SD 1.5's four packs total 2,035 MiB
(cited: D29 §6.1). At about 2 GB/s (D13c §3.2, inferred rate, unverified), that is about 1.07 s (arith:
2,133,852,160 B ÷ 2×10⁹ B/s) once per editor process. The three defaults cost much less.

## 4. Sizes

"not measured" means neither R29, R13c, D29 nor D13c gives the figure. Per-frame figures are third-party, on other
executors, and do not transfer to `craft-nn-1` (D29 §6.3).

| Model | File size | Memory at load | Per-frame or per-job cost |
|---|---|---|---|
| Depth Anything V2 Small | not measured as a file; 24.8M params (cited: R29 row 14) → f16 49.6 MB, f32 99.2 MB (arith: × 2 B, × 4 B) | weights as file; attention scores at 518² 22.5 MB all heads (cited: D29 §6.2 [a]); total peak not measured | 24.58 ms M3 Max, 32.80 ms M1 Max, Core ML f16 at 518² (cited: D29 §6.3) |
| MI-GAN | not measured (D29 "not read"; D13c §2 "27 MB GAN inpainter", unverified) | not measured | not measured |
| MODNet | 25,888,640 B fp32 ONNX (cited: R29 row 3) | weights as file; a 16-ch f16 UHD map is 253 MiB (cited: D29 §6.2, a figure on the MODNet/RVM row, its applicability to MODNet unverified) | not measured |
| SAM 2.1 L | 897,897,416 B (cited: EC `segment/src/lib.rs:239`; R13c "898 MB") | f16 weights 449 MB, activations below 1 GiB at 1024² (cited: D29 §6.2, estimate) | 39.5 FPS on an A100 (cited: D29 §6.3, not a laptop) |
| Whisper large-v3-turbo | 1.62 GB safetensors (cited: R13c §1.3); 808,878,080 params (cited: R29 row 34) | f16 weights 1,618 MB (cited: D29 §6.1) plus KV cache, not measured | 42.4 tokens/s M2 Pro WhisperKit, field meaning unclear (cited: D29 §6.3) |
| SD 1.5 inpainting | UNet fp16 1,719,154,104 B (cited: R29 row 29); pipeline 2,035 MiB f16 in 4 packs (cited: D29 §6.1) | about 3 GiB at 512² (cited: D29 §6.2, estimate) | not measured (R13c §7: the 18 s M1 Max row is not on the current page) |

**Limits recommended:**
- **One `.craftmodel` ≤ 4 GiB** (4,294,967,296 B), as `model.pack` in D13c §3.2. This is the pool at 16 GB RAM (D29
  §3: ¼ RAM). A larger file could never be admitted on the base machine anyway. It holds every model in the table,
  Whisper large f16 at 3,100 MB and Qwen2.5-1.5B at 3,080 MB (cited: D29 §6.1). It excludes SD 3.5 Medium and FLUX,
  which also fail the pool.
- **At most 4 models per plugin**: SD 1.5 needs 4 (count: D13c §4.5). Admission sums the declared models' load
  estimates against `memory.pool` when a job or effect starts, not at install.
- **`.craftplugin` stays at 32 MiB, one file** (`manifest.rs:42`), so code and weights never mix.
- **The model folder has no cap.** Settings lists each model with its size and the plugins that declare it.
  Removing a model another plugin still declares asks first.

## 5. Licence handling

A design rule for the owner to confirm, bound to R13c §1.2, §3 and R29 §5. It is not a legal judgement.

**The pack must carry:**
- `model.toml` with a label, a version label and one SPDX licence id for the weights;
- the full licence text;
- any NOTICE file, required for Apache-2.0 §4(d) (R13c §1.2);
- a source URL, stored as text only and never fetched.

A pack missing any of these is refused.

**The host shows at install:** the label, the size, the digest prefix, the licence id, the full licence text, the
source URL as text, and who packed it. The packer field is a claim, like `Publisher` (`manifest.rs:47`). Accepting is
one button.

**The host records**, in the model folder, never in documents:
- the digest;
- the licence id;
- the SHA-256 of the licence text;
- the time of acceptance;
- the editor that installed it.

**The host refuses in the first release:**

| Class | Examples as read (R29 §5, R13c §3) |
|---|---|
| Non-commercial | CC BY-NC(-SA) 4.0 (RMBG-2.0, DA-V2 B/L/G, VDA B/L, DA3 L/G, UMX-L, CorridorKey); NTU S-Lab 1.0 (MatAnyone); FLUX.1 [dev] NC; Moonshine legacy non-English |
| Research only | Apple ML Research Model licence (Depth Pro); Qwen Research (Qwen2.5-3B); InsightFace models |
| Use-restricted (OpenRAIL family) | SD 1.5 inpainting, SDXL inpainting (card also says "research purposes only") |
| Revenue-conditional | Stability Community licence (SD 3.5 Medium) |
| Copyleft over weights, or code-only grant with weights unstated | RVM (GPL-3.0 code, weights unstated); Real-ESRGAN, SwinIR, SCUNet, NAFNet, LaMa, RAFT, FILM, Cutie, BiRefNet, ViTMatte, DDColor (weights unstated or tag only) |

**Accepted:** EC's existing allowlist, `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib` and
`CC0-1.0` (`segment/src/lib.rs:155`). That is one list for the suite. `CC-BY-4.0` (Parakeet) is owner question 1.

**Who is responsible.** The host checks bytes, not rights, and never decides whether a use is commercial. The person
who packs and hands out a `.craftmodel` redistributes its weights and carries the notice duties (D13c §3.3). The user
who installs it accepts the terms for their own use. The licence id inside the pack is the packer's claim. The host
refuses on that id. It does not certify it. An accepted digest is not re-asked.

## 6. A document on a machine without the model

**Saved results.** Results are adopted as native layers or media, with provenance as information and not as a
dependency (D13c §4.4, D43 F2). They open, play and export bit-identically in all three editors. No model check runs
on them.

**Live model work** (a per-frame effect or a smart filter that runs a model) differs by editor:

| Editor | What the user sees | What exports |
|---|---|---|
| EC | The layer's effect shows a "needs model" badge naming the model and plugin. The comp viewer shows the effect's input with a warning strip, marked as not current (D40 rule 9) | Adopted mattes and generated media: yes. A comp with a live model effect: export refused, naming the layer and effect, until the model is installed or the effect is turned off |
| FC | The clip effect shows the same badge. Adopted generated media and transcripts play (D43 F2) | Adopted media: yes. A sequence with a live model effect: refused with the clip named, same choices |
| PC | Adopted layers are pixels and show normally. A model-backed smart filter keeps its last rendition marked "historical, needs model …" and cannot be edited | Flat and layered export of adopted layers: yes. A document whose current state needs the filter: refused, naming the layer, until the model is present or the filter is hidden |

**Fixing it without a network:**
1. Copy the `.craftmodel` named in the message from the original machine. "Show model folder" opens the folder, where
   the files sit unchanged under their digest names. Or copy it from wherever the author's package came from: a USB
   stick, a shared drive or an archive.
2. Open the file on the new machine. Install checks the digest. On a match the badge clears and work recomputes. A
   file with any other digest is refused with "this is not the model the document needs (expected sha256:…)".

## 7. Author view

The smallest model plugin, in the D38 style. The proposed syntax compiles nowhere.

```toml
# Craft.toml (source): a local file at build time; `craft-ext pack` writes its digest into the package
[models]
depth = "models/depth-anything-v2-small.craftmodel"
```

```rust
fn depth(source: Image<LinearRgb>, models: &Models) -> Result<Image<Gray>> {
    models.run("depth", &source)
}
```

**New concepts for the author (count): 2.** A named model file, and `models.run`. Two things the author never
handles:
- **Tensors and names.** The pack's `model.toml` carries the image-in, image-out recipe: input size and multiple,
  normalisation, layout and output resampling, from D29 §3's host transforms. Pipelines with explicit tensors, such
  as D13c's SD 1.5 Job, keep the expert path.
- **Where it runs.** The slot decides whether the call is a raster plan node in a live effect or a Job step
  (D13c §2).

`craft-ext inspect` adds (illustrative):

```text
models   depth   Depth Anything V2 Small 1.0   sha256:3f9c0d1e2a4b…   (size from the pack)   Apache-2.0
         in  Image<LinearRgb>, resized to 518, multiple of 14   out  Image<Gray> at source size
         here: installed, licence accepted        load estimate: weights + activations (computed, not measured)
         runs  EffectCraft live (preview cap 250 ms)   FilmCraft live   PhotoCraft filter and Job
```

`craft-ext pack` refuses when:
- a declared file is missing;
- its licence is outside the allowlist;
- it is over 4 GiB;
- the plugin declares more than 4 models;
- the graph fails the `craft-nn-1` check.

`craft-ext pack` on a folder holding a `model.toml` writes a `.craftmodel`. No new tool verb is needed (D38 keeps 5).

## 8. Coverage of the offline-inference rows

**Row set:** GAP1's package-5 recount rule. In XAE the first needs token is `local-models`; in XPR it is `models`;
in XPS the route is exactly `§9` and the owner is `kit`. That gives 9 EC, 9 FC and 24 PC rows (count). Leaving out
the 3 with status `unknown` (T-AE-028, T-PR-021, T-PR-022) leaves 8, 7 and 24 gap rows, 39 in all. This matches
GAP1's table. FC's PR055, PR075 and PR076 appear twice (ranked and case rows) and are counted per row, as GAP1 does.

**Rule, applied in order.** Custody is necessary but never enough on its own: every route below also assumes the
D13c inference service exists.

1. **Gap (deferred)** if any needs token is on GAP1's deferral list (`tracking-data`, `temporal-state`,
   `recurrence`, `transcript`, `speech`, `captions`, `warp` and the rest).
2. **Gap (licence)** if the row's D29 §9 task has no model with an explicit permissive weight grant in R29 §5. This
   covers upscale (T7), learned denoise (T8) and the named product CorridorKey.
3. **Gap (missing information)** if the task is D29 **U**: face and skin (T4, still pending conversion after R29),
   sky and astro.
4. **Route with a named native change** if the D29 task names a host or kit change.
5. Otherwise **route**.

| Row | Result | Reason |
|---|---|---|
| AE004, AE014, AE015 | gap | `tracking-data` deferred |
| AE013 | gap | `temporal-state` deferred |
| T-AE-001 | gap | CorridorKey licence-blocked (R29 §2) |
| AE044, AE045, AE046 | gap | upscale/enhance: no explicit weight grant |
| PR076 ×2, T-PR-014 | gap | `transcript`, `speech`, `captions` deferred |
| PR055 ×2 | gap | `recurrence` deferred |
| PR075 ×2 | native change | T17 SigLIP (Apache-2.0, explicit) needs host SentencePiece tokenisation and a scoped vector index (D29 §9) |
| T-PS-013 | route | segmentation (MODNet or SAM 2.1) plus inpaint (MI-GAN), all explicit grants |
| PC020 | route | depth (DA-V2 Small, explicit grant); flare and masking native |
| PC001 ×2, PC002 ×2, PC009 ×2, PC039 | gap | upscale or denoise: no explicit weight grant |
| T-PS-008, PC109 ×2 | gap | astro denoise and star removal: D29 U |
| PC007 ×2 | gap | sky part D29 U (depth alone would route) |
| PC011 ×2, PC015 ×2, PC117 ×2, PC021, PC022 | gap | skin and face masks: T4, conversion and people-data policy pending |
| PC018 ×2 | gap | `warp`, face mesh: deferred and no read landmark model |

**Totals (count): route 2 (PC) · native change 2 (FC) · gap 35 (EC 8, FC 5, PC 22).** That sums to 39.
**Sensitivity (count):** suppose the owner accepted code-licence-only weights, Real-ESRGAN (BSD-3), NAFNet (MIT)
and SCUNet (Apache-2.0), against R29's "weights need their own licence check". Then AE044, AE045, AE046, PC001 ×2,
PC002 ×2, PC009 ×2 and PC039 would move to route: 10 rows, for route 12, native change 2, gap 25.

## 9. Fixtures, owner questions, limits

**Falsifiers.** Any one of these failing sinks the design.
1. **Same file twice.** Install one `.craftmodel` twice, once renamed. Expect one folder entry, one acceptance and
   one digest.
2. **Changed bytes.** Make an installed pack writable in a test harness, flip one byte and start a new process.
   Expect "model file changed", dependent entries unavailable and zero guest calls.
3. **Same name, other digest.** The plugin declares digest A. Pack B has the same label and is installed. Expect the
   entry to stay "needs model" with no substitution.
4. **Repin.** Make a result under A, install plugin v2 that declares B and reopen. Expect the result under A not to be
   served as current. D40 D differs and the result recomputes under B, or is refused naming the occurrence.
5. **Move machine.** Do this in each editor. Expect adopted outputs to export bit-identically. Expect live model
   effects to refuse export naming the occurrence, with zero guest calls. Installing the file clears the state.
6. **Licence refusal.** Offer a pack declaring `CC-BY-NC-4.0`, and a pack with no licence text. Expect both refused
   at install, the class named and nothing written to the folder.
7. **No guest reach.** The guest names an undeclared digest or a path. Expect refusal. An instrumented host never
   copies weight bytes into guest memory.
8. **Shared model.** Two plugins declare one digest. Uninstall one plugin and the other still runs. Remove the model
   and only the dependent entries go unavailable.

**Owner questions:**
1. **Licence allowlist.** Use EC's 7 ids as the one suite list, add `CC-BY-4.0` (attribution only, Parakeet), and
   refuse code-only grants (§8 sensitivity: 10 rows). **Recommend:** yes to EC's list and to CC-BY-4.0. Keep refusing
   unstated weights until the publisher states a licence.
2. **Small weights inside a `.craftplugin`.** Should a plugin carry a whole `.craftmodel` as a member, installed into
   the same folder so the user opens one file? It would need the plugin format to allow more than 1 file and 32 MiB.
   **Recommend:** not in the first release. Revisit after the three defaults ship as two files each.
3. **Per-file cap.** Choose 4 GiB, which holds the SD 1.5 parts and Whisper large, or 1 GiB, which holds the three
   defaults, SAM 2.1 L and Whisper turbo f16. **Recommend:** 4 GiB, as D13c, since admission against the pool is
   the real bound.

**Could not verify:**
- MI-GAN's file size and every load-memory and per-frame figure on our executor. Nothing was run, and no
  `craft-nn-1` executor exists in code (kit count 0).
- Whether the three defaults pass `craft-nn-1` conversion. R29 calls them class A on paper.
- The 2 GB/s hashing rate.
- Kokoro beyond `kokoro.rs:36`–`:44`, and craft-asr at FilmCraft's pinned rev rather than craft-libs HEAD.
- Whether each licence id is legally sufficient. That is for the owner and counsel.
- Process note: one temporary list of case ids was written to the system temp folder and deleted. Otherwise the only
  write is this file.
