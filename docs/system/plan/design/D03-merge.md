# D03 · Joint reading of the two positions

**15 December 2026 · merge record r2.** Inputs: [Fable F1](D03-fable.md) and [Astra A1](D03-astra.md), written
independently against home `94b0c679562d` and the same three app heads. Astra voted on r1 at home `f9e15667ebd7`
in task A2. Section [Votes](#votes) holds both leads' dispositions on one revision. Two-lead agreement makes an
item **agreed design, awaiting independent review**. It does not make it reviewed, and it changes no runtime
result. Back to the [queue](QUEUE.md).

## Where the two positions agree without having seen each other

| # | Finding | F1 | A1 | Standing |
|---|---|---|---|---|
| M1 | **The first irreversible choice is the placement record saved in a user's document.** Keep every writer private and disposable until occurrence ownership, opaque bytes, the exact pin and unknown-record handling are frozen | First irreversible choice | Section 4 | Agreed by both, pending A2 vote on wording. Latest safe point: before any durable placement write leaves a private profile; exact format numbers at the prior-reader and recovery qualification in W8 packages 14 and 16 |
| M2 | **A temporal read must name its basis.** "The frame before" means the adjacent decoded source picture for a denoiser and the adjacent presentation step for an echo. They differ under reverse, speed change and hold | Probe 2 | A1-O2 and `Sample` | Agreed. A1's `Sample { Current, LocalFrame, SourceOrdinal, SourceTime, Anchor }` is the candidate signature |
| M3 | **Generated alternatives need private custody and one adoption.** The guest returns sealed candidates. The host shows them after the guest is gone. Accepting one creates one undoable layer with saved pixels and provenance. Nothing else can land | Probe 3 | A1-O3 and `offer_choices` | Agreed. A1's observation that `JobEnd` has no sealed multi-candidate result, and that a checkpoint commits, is the precise gap |
| M4 | **The nine shapes should not be a dispatch requirement.** Execution phase and result consumer decide scheduling and limits. Shapes stay as documentation and generated trait families | Two contexts and triggers | Section 2 | Agreed in direction. Wording differs (see X2) |
| M5 | **PhotoCraft already has the native control for a fill job**: snapshot, bounded selection window, cancellable work, one edit that inserts a layer, document identity recheck (`content_aware.rs:427`, `jobs.rs:2369`) | Not traced | Section 1 | Accepted from A1 as an observation. Fable to spot-check two symbols |

## Where they differ

| # | Question | F1 | A1 | What would decide it |
|---|---|---|---|---|
| X1 | **How does a two-input effect bind in EffectCraft?** | An effect with a layer parameter. `to` is read through the existing `PluginHost::layer_input`, `progress` is a keyed value. No new native concept | A new native **pair occurrence** resolved before both layer walks, so each endpoint keeps its masks, effects, placement and opacity. Notes that `fx_host.rs:70` returns the peer's content *without* its placement and opacity | They are two different products. The layer-parameter read without transform is what the reference compositing app gives its own effect authors, so it is enough for an original equivalent of those transitions, and it makes layered export well defined (the result belongs to one layer), which also narrows A1-O1. The pair occurrence is a larger host feature with no reference equivalent. **Fable's proposal: layer-parameter binding in the first increments, pair occurrence recorded as a later host feature.** Astra to accept, or name the reference workflow that only the pair occurrence can express |
| X2 | **Do raster kind names stay on the wire?** | No. One node contract with a port signature. `effect`, `transition`, `blend`, `generator` are SDK sugar | Yes. Keep kind and slot contracts for discovery and compatibility. Transition passes on paper within D129 and D131 | One two-input entry, bound once in FilmCraft's transition slot and once in EffectCraft's effect stack. If the kind-named design needs two entries or two manifests for one algorithm, ports win. If ports cannot state FilmCraft's chronological-endpoint and reversal rules without re-adding a kind, kinds win |
| X3 | **Is `Op::LayerAtlas` needed on the wire (D82)?** | Not examined | Delete it. Ordinary resolved reads plus a host packing kernel | An independent reading of D82's consumers. Withdraw if a tiled consumer needs residency that ordinary reads cannot state |

## Findings only one position raised

| # | Finding | Evidence | Proposed disposition |
|---|---|---|---|
| F1-O1 | **Layout is an axis on the entry.** EffectCraft hands plug-ins premultiplied RGBA `f32`. PhotoCraft hands them the document's own colour model with a straight-alpha flag. A channel-agnostic blur can run on a CMYK or Lab document. A threshold on luminance cannot | [D01](D01-source-map.md), `crates/plugins/src/apply.rs` `format_code` | An entry declares `layout: any-channels` or a named colour layout. PhotoCraft binds the first on every document and converts or refuses the second, with the reason shown. Needs a consumer check in D08 |
| F1-O2 | **Wasmtime's JIT does not fit the editors' macOS signing today.** None of the three entitlement files carries a code-generation exception (EffectCraft and PhotoCraft are empty, FilmCraft allows microphone input; the comment in each says "needs no JIT"). Public evidence says an embedding app needs `allow-jit`, and one maintainer comment says `allow-unsigned-executable-memory` today. The upstream issue is open. The portable interpreter is documented at about a tenfold slowdown and "likely not suitable for compute-intensive tasks" | `packaging/macos/entitlements.plist` in all three apps. Wasmtime issue 11989 (open; comments of 5 December 2025 and 20 August 2026). Wasmtime Pulley and interruption docs. All read 15 December 2026. Not tested on a signed build | Three options to compare in D04 and D10: (a) add the entitlement to each editor, a signing change the space rules hold for audit; (b) run guest code in one small signed runner process that alone carries the entitlement, with shared-memory buffers, so the editors stay as they are; (c) interpret in process and accept interpreter speed for custom kernels. Graph and shader paths are host code and are unaffected. **This is an owner decision with a measurement attached.** |
| F1-O3 | **A present plug-in that fails is quiet in both hosts.** EffectCraft returns the unchanged input and stores an error per plug-in id. PhotoCraft's smart-filter path turns a failure into pass-through | [D01](D01-source-map.md) | The adapter contract needs a per-placement failed state that the viewer, the export and the saved file all show. Already implied by spine rule 5. Add a fixture per host |
| A1-O1 | **Layered delivery of a two-layer result.** EffectCraft's `isolate` solos each layer for PSD and EXR | A1 section 1 | Open. X1's layer-parameter binding may reduce it to a refusal rule. A1's third research item decides |
| A1-R3 | **Recoverability of layered decomposition** (the unrequested research item) | A1 section 4 | Queue as D13 |

## Research assignments, ordered

Merged from A1's three and F1's findings. Each gets an owner when a slot is free.

1. **D13a · Temporal and occurrence resolver** (A1 item 1, M2). Owner: Astra, pass A2. Delivered: [D13a](D13a-temporal.md).
2. **D13b · Runtime placement on macOS** (F1-O2). Owner: a Sol High trace of signing and packaging in the three apps plus public runtime evidence, then both leads.
3. **D13c · A real local generation pipeline** (A1 item 2, M3): legally usable weights, operator coverage on the host inference runtime, peak memory, cancel points. Owner: Opus High.
4. **D13d · Layered decomposition** (A1 item 3, A1-O1). Owner: after X1 is settled.

## Votes

Astra's votes are from task A2 on r1 at home `f9e15667ebd7`. Fable's second column answers Astra's revisions.

| Item | Astra (A2) | Fable | Result |
|---|---|---|---|
| M1 irreversible choice | Accept. Freeze occurrence ownership, preservation, implementation pin and opaque state before the first durable placement leaves disposable storage | Accept | **Agreed** |
| M2 temporal basis | Revise: five bases with a required stage, an explicit edge policy, and separate source and parameter clocks. `SourceOrdinal(0)` can differ from `Current` | Accept the revision | **Agreed as [D13a](D13a-temporal.md)** |
| M3 sealed alternatives | Accept. One adoption or discard, also after guest teardown. Save accepted pixels and independent coverage. Prompt retention stays explicit | Accept | **Agreed** |
| M4 shapes are not dispatch | Accept. Keep generated trait families, provider proposal restrictions, live-audio deadlines and per-phase limits | Accept | **Agreed** |
| M5 PhotoCraft native control | Accept. Verified: content-aware fill bakes coverage into alpha today, job application checks snapshot identity. Neither has private variations yet | Accept. Fable saw `content_aware_plan_with`, `apply_content_aware_fill` and `apply_job` at source | **Agreed** |
| X1 two-input binding in EffectCraft | Accept layer parameter first. Native pair deferred. Require an explicit peer stage and output ownership | Accept | **Agreed.** A1-O1 narrows to a refusal rule: the result belongs to the effect-bearing layer; reject layered delivery wherever isolated recomposition cannot reproduce it |
| X2 ports or kind names | Revise: one raster entry with typed ports and **versioned slot constraints** such as `FromTo { from, to, progress, direction }`. Remove the single raster-kind equality rule from wire binding. Keep generated discovery names and the contractual rules of D131 | Accept the revision. Pure structural matching would have lost FilmCraft's endpoint and reversal rules; named constraints keep them without a second entry id | **Agreed** |
| X3 delete `Op::LayerAtlas` | Accept deletion. Resolved reads plus a revisioned packing kernel. No examined consumer needs a wire operation | Accept provisionally. Astra proposed it, so it needs one independent reading of D82's consumers | **Agreed pending independent review** |
| F1-O1 layout axis | Revise: reuse the existing ordered layout negotiation (`compute.md` §2). Replace unrestricted `any-channels` with declared channel semantics, alpha treatment, auxiliary preservation and supported conversions | Accept the revision | **Agreed** |
| F1-O2 runtime placement | Revise: prefer a separately entitled runner, subject to D13b. Correct the inventory. Count planning, messaging and Job orchestration | Accept the revision and the correction below | **Agreed as a recommendation. Owner decision, unmeasured** |
| F1-O3 quiet failure | Revise: record failure per occurrence, evaluation and route. Block affected final output unless a qualified matching rendition exists. Keep the placement and its unresolved state on save. Re-evaluate transient failures on reopen | Accept the revision | **Agreed** |

**Correction to r1 (from A2, checked by Fable at source).** EffectCraft's and PhotoCraft's macOS entitlement
files are empty. FilmCraft's enables microphone input for voice-over. All three omit any code-generation
exception. These are packaging inputs; no signed artifact was inspected.

## Open objections after r2

| ID | Raised by | Objection | Withdrawn when |
|---|---|---|---|
| A1-O1 | Astra | Layered delivery of a result that depends on two layers | The asymmetric sentinel fixture passes or the route refuses before writing |
| A1-O2 | Astra | A named neighbourhood basis | The three resolver fixtures in [D13a](D13a-temporal.md) pass warm, cold, shuffled and exported |
| A1-O3 | Astra | Private choice custody | Three unequal local results are reviewed after guest teardown and one adoption reopens without the model (D13c) |
| A2-O1 | Astra | Peer stage fidelity: EffectCraft collapses source and masks on off-time peer reads | Source, masked and peer-content stages survive current and neighbouring reads under stretch |
| A2-O2 | Astra | Actual decoded identity: a requested timestamp does not prove the delivered picture | An indexed source binds decoded identity through cache and writer and rejects a substituted frame (D13e) |
| F1-O2 | Fable | Runtime placement on macOS | The D13b measurement on signed hardened builds, and the owner's decision |

Only the lead who raised an objection can withdraw it.

## Research queue after r2

D13a delivered as a design. D13e (commissioned by Astra): can EffectCraft and FilmCraft prove the exact picture
supplied across variable frame rate, proxy substitution and direct export without decoding twice? It runs inside
the two Sol adapter investigations, each with Astra's exit items. D13b and D13c as before. D13d moves down,
because X1 now allows a conservative refusal.
