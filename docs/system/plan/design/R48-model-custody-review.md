# R48 · Review of offline model custody

> **Integrator note (Fable, 15 December 2026).** Task R48, file written 08:36 UTC. Review of
> [D48](D48-model-custody.md): sections 3, 5 and 9 block; a licence label can be false. **Delivered, not accepted.**
> Findings are tracked in the [register](LIMITS.md); dispatch is in the [queue](QUEUE.md).

15 December 2026 · task R48 · EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`,
PhotoCraft `f488dbacd4bb`, craft-libs `51a9d4eea55d`, kit `7c9c70be34e1`,
committed design `ed2af48d7617`. Sol Medium independent review; source reading and arithmetic only.
The required pins and inputs were present. No runtime behavior or performance was measured.

## 1. Source adjudication

| D48 citation | Finding at the pinned source |
|---|---|
| plugins-effectcraft/crates/engine/src/analysis/models.rs:1–13, :655 | Exact. Native documented non-bundling, local install and on-request downloads. The download invokes system curl. Some registry entries are file-install only. |
| plugins-effectcraft/crates/host/src/lib.rs:105 | Exact. Shared native session config directory joined with `models`. |
| plugins-effectcraft/crates/engine/src/analysis/models.rs:183–186 | Exact. The registry path passes if metadata is readable and length equals the published size. It checks neither digest nor regular-file type. A same-size wrong file can be reported installed. |
| plugins-effectcraft/crates/engine/src/analysis/models.rs:524–533, :618–629 | Exact. Install compares size and hash, writes weights then notice, and resolves an unnamed install by digest. The install helper does not check the licence ID. |
| plugins-effectcraft/crates/engine/src/analysis/models.rs:440–447; plugins-effectcraft/crates/segment/src/lib.rs:283–291; plugins-effectcraft/crates/sam2/src/mask.rs:144–146 | Exact. The segment loader checks its entry's licence and digest. SAM 2 checks bytes against any of its published hashes. Describe that as a family digest check, not an exact comparison to the selected registry ID at that call. |
| plugins-effectcraft/crates/segment/src/lib.rs:155, :157–260; plugins-effectcraft/crates/sam2/Cargo.toml:19 | Exact. Seven allowed IDs, six registry entries and the SAM 2 L size at :239. Candle core is pinned to 0.9.2. The allowlist applies at generic load and in a registry test (:377), while SAM 2 uses the compiled checkpoint table. |
| plugins-filmcraft/crates/engine/src/transcript.rs:39–41; plugins-filmcraft/crates/engine/src/speech_models.rs:1–40, :141–157; plugins-filmcraft/Cargo.toml:103 | Exact. Native Whisper folder, disclosure, consent over the manifest and download delegate. At FilmCraft's actual `9ed0b22e4e41` dependency there are three Whisper choices, not one checkpoint. See plugins-craft-libs/crates/asr/src/transcribe/models.rs:89, :131, :173, :228 at that rev. |
| plugins-filmcraft/crates/tts/src/catalog.rs:1–8, :29, :36 | Exact. Kokoro catalogue documents consent and download-time hashing. Revision is at :36 and the hash field at :37. Download checks size and hash at plugins-filmcraft/crates/tts/src/download.rs:76–81. Desktop confirmation is at plugins-filmcraft/crates/ui-egui/src/panels/tts.rs:305–312. Count two download families, Whisper and Kokoro. |
| plugins-filmcraft/crates/tts/src/kokoro.rs:36–44 | Incomplete range and wrong if read as no checkpoint load check. Extend through :46 and follow plugins-filmcraft/crates/tts/src/kokoro/weights.rs:85–96, :131–155. Size and hash precede checkpoint decoding, which reopens the path. Config, voice packs and dictionary have no comparable load hash on the examined paths (:48 and :164 of weights.rs and plugins-filmcraft/crates/tts/src/neural.rs:43–61). Kokoro's installed indicator is length-only at plugins-filmcraft/crates/tts/src/catalog.rs:116–120. |
| plugins-craft-libs/crates/asr/src/candle_backend/mod.rs:465–475; plugins-craft-libs/crates/asr/src/consent.rs:150–175; plugins-craft-libs/crates/asr/src/manifest.rs:385 | Exact. Same file blobs at FilmCraft's dependency rev, so its caveat can be resolved. Whisper parses the verified bytes via plugins-craft-libs/crates/asr/src/transcribe/whisper.rs:82–84. Download verifies the temp file before publication via plugins-craft-libs/crates/asr/src/download.rs:205–248 at that rev. |
| plugins-craft-libs/crates/ai/src/registry.rs:1–11, :45, :68, :83, :98; plugins-craft-libs/crates/ai/src/fetch.rs:186–191 | Exact registry. Citation truncates header handling. Expand fetch to :187–217. All three pins are `None`; a HEAD response can supply a 64-hex `x-linked-etag` or `etag`. With neither, or on HEAD error, it can reuse or publish unverified bytes (:75–87, :167–182). Zero `craft-ai` matches in editor Cargo manifests. This is library behavior, with no demonstrated editor caller. |
| plugins-photocraft/crates/algo/src/faces.rs:1–13; plugins-photocraft/crates/algo/src/faces/cnn.rs:8 | Exact. Native-only embedded weights, 106,643 B from the pinned blob. No runtime digest check. Structural parsing starts at :57; qualify “not checked” accordingly. BSD notice at plugins-photocraft/crates/algo/data/LICENSE-libfacedetection.txt:1. |
| plugins-craft-extensions/crates/ext-core/src/manifest.rs:38–44, :47; repeated :42 | Size range is exact. Single 32 MiB plug-in payload is at :43; :42 is Theme. Publisher claim text moved to :49. Resource limits are at :44. No kit Rust matches for `craftmodel` or `craft-nn-1`. |

The cited paths support one embedded model in the inspected native paths. They do not prove a complete shipped
artifact inventory. The in-tree native models also provide no evidence that the proposed guest routes work.

## 2. Arithmetic and evidence

Use decimal MB/GB and binary MiB/GiB. Capacity and peak resident memory are separate quantities.

| D48 figure | Inputs, recomputation and result |
|---|---|
| Package caps | Plugin: 1 × 32 × 2²⁰ = 33,554,432 B. Resource: 512 members, each ≤64 × 2²⁰ = 67,108,864 B, aggregate ≤256 × 2²⁰ = 268,435,456 B. Two separate ceilings. |
| PC face weight and disk examples | 106,643 B = 104.144 KiB. SAM 2.1 L 897,897,416 B = 856.302 MiB; duplicate = 1,795,794,832 B, correct. MODNet 25,888,640 B = 24.689 MiB. Its raw ONNX fits the byte cap and the existing plugin has no weight member. |
| DA-V2 Small | R29 #14: 24.8M × 2 or 4 B = 49.6 or 99.2 MB of parameters. Assuming six heads as implied by D29, 518/14 = 37 patches per side; 6 × (37²)² × 2 = 22,489,932 B = 22.49 MB of scores per layer before any extra tokens, working buffers or scheduling. File length and total peak are unverified. |
| DA-V2 timing | D29's 24.58 and 32.80 ms imply about 40.68 and 30.49 frames/s if those times repeat serially. External observations, unverified from R29 and unusable as kit performance figures. |
| MI-GAN | R29 #28 verifies the licence evidence. File length (including the 27 MB claim), load peak and runtime are unverified. |
| MODNet/RVM UHD | 3840 × 2160 × 16 × 2 = 265,420,800 B = 253.125 MiB. D29 §6.2's example belongs to RVM; it establishes no MODNet peak. MODNet peak and timing unverified. |
| SAM 2.1 L | R29 #5: 224.4M × 2 = 448.8 MB of f16 parameter payload, consistent with 449 MB rounded and distinct from the 897.897 MB native file. Activation estimate <1 GiB is unverified. D29's external 39.5 FPS implies 25.32 ms/frame, unverified from R29 and measured on a different executor if accurate. |
| Whisper turbo | R29 #34: 808,878,080 × 2 = 1,617,756,160 B (1,617.756 MB, 1.507 GiB) raw f16, before file overhead and KV/working buffers. 1.62 GB is numerically plausible; exact file length and peak remain unverified. D29's 42.4 tokens/s implies 23.58 ms/token, with field meaning unverified. Turbo f16 exceeds the proposed 1 GiB alternative by 544,014,336 B even before overhead. |
| SD 1.5 | R29 #29 UNet 1,719,154,104 B = 1,639.513 MiB. D29 total 2,035 MiB × 2²⁰ = 2,133,852,160 B. Conditional on that same mix, difference is 414,698,056 B for the other packs. D13c §4.5 lists four components; full pack byte total and ≈3 GiB peak at 512² are unverified. 18 s M1 Max is unverified. The four-pack case is excluded by §5 anyway. |
| Other f16 bounds | R29 #34: 1.55B × 2 ≈ 3,100 MB Whisper large. R29 #45: 1,543,714,304 × 2 = 3,087,428,608 B for Qwen, or 3,087.43 MB versus D29's 3,080 MB rounded input. Both fit the file ceiling as raw weights. |
| SD 3.5 and FLUX | R29 #30–32: 2,469,663,936; 11,891,178,560; 11,902,391,360 parameters × 2 B = 4.939 GB; 23.782 GB; 23.805 GB, respectively. Each raw 16-bit payload exceeds 4 GiB before extra components. This is no proof that every conversion or separate pack exceeds the cap. |
| File vs RAM pools | 4 × 2³⁰ = 4,294,967,296 B exactly. 16 GB/4 = 4,000,000,000 B (3.725 GiB), whereas 16 GiB/4 = 4 GiB. 8 GB/4 = 2,000,000,000 B (1.863 GiB), or 2 GiB for 8 GiB RAM. Use units explicitly. Pack bytes alone do not prove runtime fit or impossibility. Apply D14's reservations, simultaneous backing and distinct device charges. |
| Other limits | Four declarations is policy, not a sizing result. Four maximum-sized packs total 16 GiB. No model-folder quota is a separate choice. A 12-hex label is 48 displayed bits; retain the complete 256-bit key. The 250 ms threshold in D13c §5.1 switches the preview to pending. It is not a worst-case runtime. |

**Hashing calculation.** Assume effective read-and-hash throughput of 2,000,000,000 B/s, unverified. The D13c
2 GiB example gives 1.074 s and D48's 2,035 MiB gives 1.067 s per pass. One 4 GiB pack takes 2.147 s per
process. EC, FC and PC each first-loading it consume 12,884,901,888 B of logical input and 6.442 s total
at that rate serially, excluding install, staging, decode and scheduling. Three simultaneous processes can take
about 2.147 s elapsed only if aggregate effective throughput reaches 6 GB/s. At a shared 2 GB/s bottleneck,
all three together still need at least 6.442 s. A separate signed runner doing its own first load adds another
full pass unless it consumes a verified immutable backing. D13c §§2–3 put Jobs in that runner. D48 must specify
the scope of the first load accordingly. The three default hashes cannot be totalled from R29's pack sizes.

## 3. Ten sequences

| Sequence | Steps and outcome under D48, with required behavior where undefined |
|---|---|
| 1. Swap after install | Install A, then replace the stored path with same-length B. A cold load rejects B by full SHA-256. Swap after the first successful hash, or between hash and mapping, and D48 has no binding to the verified immutable bytes. A reopened or mutable mapping can defeat the pin. Hash the same private snapshot that is parsed and leased; future acquisitions must validate the backing or resolve again. |
| 2. Same name, different digests | P declares `depth=A`; Q declares `depth=B`. Resolve the name in the calling package/entry's declarations. Install A only and P can run while Q names B as missing; install B and both can run. A global name map is incorrect. Specify namespace and reject duplicate keys within it. |
| 3. Same digest, two names | P declares `depth=A`; Q or P also declares `foreground=A`. Validate each binding's interface, resolve both to A and record one consent and object. Charge one shared resident backing for the same executor/representation, with separate invocation resources and work. D48 leaves alias accounting and scope implicit; count manifest declarations for the four-entry limit and actual backings for memory. |
| 4. Different runtime version | Open digest-correct pack built for profile 2 in a profile 1 editor; or install in a newer editor first, then use an older editor sharing the folder. Install-time graph checks alone cannot resolve the shared-folder case. Declare pack schema, graph/profile and I/O contract; reject as incompatible at acquisition, before guest invocation. Include the qualified implementation in D40. |
| 5. Removable disk | Install A; mount disappears; request A again. A cold read fails, while a previously mapped file can lose backing mid-job. D48 leaves these transitions open and does not offer a removable-store setting. Treat an unavailable managed root distinctly from an absent digest; use only independent, stable acquired bytes, or fail the run without publishing output. Revalidate on remount; never create a shadow store at the vacant mount point. |
| 6. Move to newer weights | Save a live occurrence under package/version P with A, plus adopted pixels; move to a machine with B. Adopted content is independent of the model. The live occurrence names the missing original dependency and refuses current export. B alone cannot heal it. Restore the exact package and A with fresh authorization, or explicitly upgrade and recompute under a new pin; an auto-repin on reopen would violate the old pin. |
| 7. Delete while running | Acquire A, start a job, delete A from Settings, then finish or adopt. D48 specifies a prompt and dependent unavailability but gives no ordering. On managed removal, advance authority generation and block new acquisitions; any existing lease keeps bytes stable for safe drain. A stale generation loses at publish/adopt. A physical I/O failure aborts the unit; prior native commits survive. D40 r2 live scope and R13e §4 require the authority check at the transaction guard. |
| 8. 4 GiB on 8 GB | Open the pack at the inclusive size limit; it can pass bounded install validation. Start inference and reserve actual weights, transient allocations and device backing. If it needs 4 GiB resident it is over either 8 GB interpretation of the quarter-RAM pool before activations. A 4 GiB envelope alone cannot tell whether the executor has a smaller qualified working set. Reject impossible admission without allocating it; refuse any install path that needs to materialize all 4 GiB in RAM. |
| 9. Four declared, one used | Install and enable a plugin declaring A–D. Invoke an entry that needs only A and withhold B–D or make their estimates large. D48 §3 suggests A can run while §4 sums all four and can falsely refuse. Resolve and reserve exactly the entry/plan's independently known required bindings, including all simultaneous stages. Give optional branches separate resolved recipes or dynamic, separately admitted runs. |
| 10. Licence text changes, digest stays | Accept A, then change the licence text inside the pack. A different whole pack has a different SHA-256 for this design; the old binding rejects it and the new one requires consent. If external terms or current owner policy change while A's bytes stay fixed, A and its old acceptance still agree. D48 has no review-policy version or retirement decision. An offline policy update can retire the digest or require renewed approval; editing a sidecar never replaces the pack's terms. |

## 4. Licence gate

The packer classifies in `model.toml` with one SPDX ID. Full licence text, applicable NOTICE and source URL
are separate evidence fields. The host tests the claimed ID against the list. A mislabelled file with an allowed
ID and plausible text passes the stated gate. SHA-256 authenticates bytes relative to a known digest. It supplies
no evidence of who granted rights or which weights the grant covers. Copying a stock licence text is sufficient
to defeat ID/text consistency alone.

For the first-release gate, require an independently owner-approved local record for the exact pack digest,
weight source/revision, SPDX ID, licence-text digest and applicable NOTICE digest. Obtain approval from evidence
that explicitly covers the weight revision and the packaged conversion; fail closed on missing or conflicting
evidence. The installer verifies that record and the actual bytes. An offline repack requires a fresh record and
acceptance. Resolve the schema gaps: define and mark claimed packer identity, allow NOTICE omission when
inapplicable, and refuse mixed grants under the one-ID format. Treat DA3 variants separately per R29 #15.
The owner confirms the allowed classes and CC-BY-4.0 decision.

D48 shows label, size, digest prefix, SPDX ID, full text, source URL and claimed packer, with one accept action.
It records digest, ID, text hash, time and installing editor locally. Also show any applicable NOTICE and audited
weight provenance; record approval/policy revision and bind it to the immutable pack. Reuse acceptance across
editors subject to current policy and authority. D13c §4.5's SD 1.5 fixture needs a policy-compatible replacement
as a release proof. Keep its four-stage accounting check separately as a synthetic resource test.

## 5. Coverage and default set

Recount TSV records. EC first needs token `local-models`; FC first token `models`; PC exact route `§9` and owner
`kit`. Keep ranked and case rows independently. Counts before exclusion are 9/9/24 = 42. Drop unknown
T-AE-028, T-PR-021 and T-PR-022. The input set is 8/7/24 = 39 existing gap rows, 27 distinct IDs.

Apply literal GAP1 deferral tokens first, then D48's licence, missing-information and route tests. GAP1 includes
`print` and omits `warp`. D48 names `warp` as an additional deferral but one PC018 row uses `mesh` instead.
Both PC018 rows remain gaps. Use GAP1's literal rule for the primary tally below.

| Result | EC | FC | PC | Total | Row audit |
|---|---:|---:|---:|---:|---|
| Deferred | 4 | 5 | 3 | 12 | AE004/013/014/015; PR055 ×2, PR076 ×2, T-PR-014; ranked PC002 and both PC009 rows (`print`). Add one PC018 here if D48 explicitly adds `warp`. |
| Licence policy/evidence | 4 | 0 | 4 | 8 | T-AE-001, AE044–046; PC001 ×2, unflagged PC002, PC039. One read restrictive licence; seven lack explicit acceptable grants for their required candidate weights. |
| Missing information/qualification | 0 | 0 | 15 | 15 | T-PS-008, PC109 ×2, PC007 ×2, PC011 ×2, PC015 ×2, PC117 ×2, PC021/022, PC018 ×2. R29 confirms a selfie skin model grant, so retain the T4 gaps for conversion, fitness and people policy. |
| Conditional native/kit addition | 0 | 2 | 0 | 2 | PR075 ×2. SigLIP needs qualified tokenisation and a scoped native index, with relink invalidation. Credit image/text retrieval only as the row checks require. |
| Conditional paper route | 0 | 0 | 2 | 2 | T-PS-013 and PC020. Require successful graph conversion, adapter and row-specific output checks. |

35 of 39 stay gaps under the paper assumptions. Of those, 27 are deferred or unqualified, seven have
licence-evidence gaps and one is blocked by a read restrictive term. This is a coverage and sequencing result,
with concrete implementation gaps. D48 can fix custody without closing them. Its licence-only sensitivity is at
most seven eligible moves with literal GAP1 precedence, giving at best 9 paper routes, 2 conditional additions
and 28 gaps. A grant alone does not establish graph fit, tiling equivalence or full chained output.

If already qualified and present, the R29 trio (DA-V2 Small, MODNet and MI-GAN) removes first-install friction
for the same two rows already credited conditionally. T-PS-013 needs a mask that preserves wispy hair plus
backdrop inpainting. PC020 needs an offline subject mask as well as depth and the native flare/occlusion
pipeline. MODNet is described for portraits; neither row has proof of fixture fitness, and PC020's other flare
row is explicitly routed with a native change (XPS.tsv:120). Confirm availability of that native path before
crediting the offline row fully. Zero additional full rows result from carrying those same three digests.
PC007 gains a depth component only. Sky, tracking, speech, indexing and restoration gaps remain subject to
their recorded predicates. No new model supply is assumed.

## 6. Small embedded model and first picture

A 2 MB decimal model is 1.907 MiB. On a 32 MiB total budget it leaves 31,554,432 B for the other counted
payload bytes. The strongest design has one file to open, the embedded member retained as a complete
`.craftmodel`, and separate licence approval. The host extracts it to the same digest cache, so runtime identity,
deduplication, portability and independent consent survive. The current format would need a second member
and enforcement of the existing total ceiling; it does not need a higher ceiling merely for 2 MB. D13c's
256 MiB proposed member limit is a separate design limit. Keep the exclusion in release one to qualify one
installer/custody path before adding an extraction path and its failure cases. The byte cap alone is no reason.

Consumer author with a ready pack: **2 new SDK concepts** (named binding, typed model invocation). The
same author preparing a pack needs at least **3 more** (versioned graph profile/I/O recipe, weight provenance
and terms, pack validation). If an entry selects only a subset, express the binding through the existing entry
or plan API so the simple author still has the same two concepts.

User with a source already open, assuming plugin install enables it: **4 actions** (open plugin, open model,
accept model terms, apply effect or run). **5** from an empty editor if opening source is counted. Add an
enable/permission action if required and one adopt action for a Job's first native picture. D48 does not
specify plugin activation or whether the chooser returns to the blocked entry, so four is a lower bound.
Show the exact needed digest and return to the requesting entry after acceptance.

## 7. Section verdicts and release requirements

| D48 section | Verdict | Exact change or missing evidence |
|---|---|---|
| §1 Today | Revise | Fix kit references, record Kokoro's checkpoint load verification and partial ancillary-file coverage, narrow EC licence/presence wording, include header failure behavior and cite the actual FC dependency. |
| §2 Options | Accept | Retain separate files for the first release. Qualify the single-file 2 MB case and correct the ceiling rationale. |
| §3 Rule | Block | Specify atomic bounded staging and an immutable verified backing with acquisition/adoption rules, process boundaries, compatibility checks and independent D40 expectations. |
| §4 Sizes | Revise | Fix GB/GiB and turbo claims, qualify estimates, and charge actual entry working sets and simultaneous host/device reservations. |
| §5 Licence | Block | Require independent evidence bound to the exact weight revision and pack, including policy version and refusal for conflicts. |
| §6 Moving | Revise | Specify restoration of the exact package/profile as well as weights, and explicit repinning. Limit bit identity to adopted backing values; export output still depends on the qualified sink and settings. A wrong file is refused in a targeted repair flow; a general install may validly add another digest. |
| §7 Author | Revise | Define scoped bindings, entry-specific resource demand and profile/interface errors, report the two author roles, and show the first-use activation path. |
| §8 Coverage | Revise | Apply `print`, state whether `warp` is added, correct the sensitivity to ≤7 moves and mark both paper routes pending row qualification. |
| §9 Fixtures | Block | Add same-process and hash/use swap, removal/publication, schema mismatch, remount, low-RAM and mislabel tests. Use a release-eligible end-to-end fixture. Assert zero current outputs on failed guards. |

1. **Bind custody to execution and publication.** Verify staged bytes, publish the immutable object atomically
   with accepted metadata, lease it through use, scope names per package and entry, and check current authority
   through the transaction guard. Pin independently expected and actually observed bindings plus executor profile.
2. **Make licence admission evidentiary.** Require exact-digest owner approval based on a documented weight grant,
   show applicable disclosures, and version consent/retirement policy across all editors.
3. **Gate release on a qualified first picture.** Budget required resources per entry across editors and runner,
   correct the crosswalk and figures, and demonstrate a permissive fixture through every intended adapter,
   including the failure sequences above.
