# Architecture review programme

**24 of 24 design passes recorded.** The review window was set for 12 December 2026 at
12:48 UTC through 13 December at 00:48 UTC. Start with the [API 4 proposal](README.md)
and [host index](apps/README.md). The [delivery roadmap](roadmap.md#first-dependency-graph)
begins with Base. **No API 4 implementation gate has passed.**

## Final integration

- **History.** Matched the first 23 records and their cited revisions to local history.
  The range from `436f928` (exclusive) through `4f0a621` contains 139 Markdown-only
  commits. [Decisions](decisions.md) advanced from D114 to D196. The
  [18 recommendations](decisions.md#left-for-the-owner) remain provisional.
- **Coverage.** Rejoined the [332 product grades](needs/checks/coverage.md#product-join)
  and the four [operation counts](needs/checks/coverage.md#operation-recount) totalling
  1,149. Checked the separate [141 requirements](research/api-scope.md#checks-run).
  The product verdicts stand at 72 buildable on paper, 207 with loss and 53 blocked.
  Matched 2,300 unique IDs and names from 23 inventories to individual proposed checks
  in 18 files. Of these, 1,600 include the original task verbatim. The
  [audio source limits](needs/checks/coverage.md#inventory-join) still apply.
- **Host contracts.** Recounted 65 kinds and 45 extensions across 22 hosts, with
  852 proposed kind bindings and 184 extension targets. Rechecked the local baseline
  references, 24 lockfiles and 16 recovered UI blobs. Enumerated 12 SDK examples,
  17 reference packages and 24 persistence cases. Checked the 40 migration steps
  and 25 roadmap gates, including 100 dependency mutations.
- **Documents.** Across 130 Markdown files, checked 4,223 inline local links
  including 2,295 fragments, 2,403 reference uses, 28 local definitions and
  22,230 table lines. These checks establish local consistency. Only selected
  external sources were revisited.

The [next work](../NEXT-WORK.md) needs actual SDK generation, reader protection,
trusted input, live output and recovery checks, then measurements on each claimed
target. Keep [pre-install preview parity](research/delivery-review.md#which-old-behavior-needs-a-new-test)
open. LoopCraft lacks source verification, WordCraft needs a writable target and
Craft Anything lacks a graded product study.

## Record of completed work

Each row preserves the evidence and open questions at that pass. Later reviews
supersede earlier totals and next steps. For example, pass 22 recovered selected UI
sources and pass 24 supplied individual audio checks without changing source coverage.

| Pass | Evidence and outcome | Remaining work at that pass |
|---|---|---|
| 01 | `d355c88` through `1c1d44c` recovered nine revised chapters and two operation studies. [Host index](apps/README.md), [source checks](apps/provenance.md), [motion recount](needs/checks/motion-recount.md), [interruption review](research/interrupt-audit.md). Verified 604 operation IDs and verdict totals. Adopted D115–117, including [entry isolation](research/entry-isolation.md) and scoped Ruler measurements. | Check SDK examples first. Reassess motion identity and the ten AniCraft rows. Test all proposed contracts in real hosts during implementation. |
| 02 | `19eac49` reviewed [all twelve examples](sdk-examples.md) against [SDK §11](sdk.md#11-twelve-examples) and applied [D118](decisions.md). Three independent reviews covered raster, session and audio calls. Checked 17 Rust registrations, names and links. Parsed 11 Rust blocks with rustfmt and four TOML fragments. Checked both shader parameter lists, checkpoint arithmetic for nine lengths and all 65 splits of the 64-frame fade. | Pass 03 should check the remaining UI examples and staged panel methods. Passes 04 and 18 should settle the bank index keys and verify loader refusals. Rust type checking, shader validation and live host proofs remain open. |
| 03 | `ae80014` rechecked [12 lockfiles and 40 source references](research/ui-audit.md#settled-input-and-saved-places) at ten available Craft UI revisions. `a9adf12` applied D119 to [UI](ui.md), [SDK §5.12](sdk.md#512-views), examples and host gates. `e95f2c8` aligned 16 [app plans](apps/README.md). Checked [revision 2 §8](revision-2.md#8-alignment-pass) for bindings, tool registration, preview types, audio meters and activity retention. Added missing panel staging, timers, projections, tap and image calls to the SDK. Matched all 32 `cx` names, checked links and 32 UI tables, parsed 14 UI and 11 SDK example blocks with rustfmt. [Bounded checks](research/ui-audit.md#bounded-checks-of-the-ui-proposal) covered 126 click sequences, 360 review orders, paging and fallback bins. | LightCraft’s `cbb530cb7a` was unavailable. Verify resolved features and type-check examples. Prove input provenance from L0, assistive traversal, GPU fallback, docking, recovery, budgets and [T1–48, A1–18 and P1](ui.md#15-conformance) in consuming hosts. |
| 04 | `12e748d`, `0fa3918`, `87dd89b` applied D120–122. Three independent checks challenged clocks and retirement, event layout and streaming. The [audio review](needs/checks/audio-contract.md) covers 30 products, 34 direct and 266 grouped inventory IDs, source pins, manuals and API gaps. Verified 375 clock pairs, 80 retirement orders, all 257 ramp splits, 72,864 rate splits, 48 copy reservations, four TOML fragments, two fixture hashes and 13 invalid cases. Recounted both host plans and checked all [21 workload definitions](needs/audio-proof.md#5-the-proof-set). The [suite join](needs/workflows.md) accounts for 2,300 IDs. | Run real guarded audio, cancellation and loader tests during implementation. LoopCraft remains unverified. Joint clip editing, grouped sample readiness and editable stems are open. Review model-dependent outcomes in pass 05, loader validation in 18 and the remaining individual workflows across the app reviews. |
| 05 | `97f78c5`, `818fae8`, `03603fa`, `f794672`, `d0ec979` applied D123. Three independent reviews covered graph evidence, host bindings and runtime boundaries. The [model audit](needs/checks/model-contract.md) traces 69 workflow IDs, 16 classes, 42 export links and 86 operator names. The reported 57 graphs and 40 package fits remain unverified. Recounted 141 kinds and 100 AniCraft IDs. Checked 32 calculations, 256 counted masks, 1,024 rounding cases, two six-tile images and 81 point pairs. Parsed 13 Rust examples, nine TOML fragments and one manifest excerpt. | Require pinned graphs, rights, raw inventories, typed examples and guarded CPU and device proofs. No model is qualified. Recheck full workflows during app passes, pack verification in 18 and remaining author calls in 19. Product totals unchanged. |
| 06 | `239261b`, `43c25e7`, `26ef344`, `6c09ffe` applied D124–126 after independent vector, fabrication and material reviews. The [geometry review](needs/checks/geometry-contract.md) reconciles 68 product rows, 141 kinds and 600 individual workflow checks. Two SolidCraft rows move to partial. Checked span limits, shell incidence and split fans, 64 stroke partitions and 16,384 label comparisons. Parsed eight Rust examples and checked nine C layout assertions on x86_64 Linux. | Require source and authority invalidation tests, kernel and translator qualification, editable checkpoint adoption, global material passes and painted mesh reprojection. No host or file decoder is qualified. Revisit missing calls in 19 and separate inventory checks from product grades in 20. |
| 07 | `243f4a2`, `eb064c6`, `b8b020a` applied D127–130. Independent reviews challenged key identity, builder history and inventory coverage. The [motion review](needs/checks/motion-contract.md) reconciles 234 IDs with 226 proposed routes, one partial and seven exclusions. Checked 39,878 page splits, 750 moves, 70 retry orders, 2,880 graphs, 144 transition samples, 2,304 preset remaps and 1,032,192 history states. Parsed 16 Rust snippets. Joined [100 individual checks](needs/checks/effectcraft-workflows.md) to both inventories and recounted all 56 [product verdicts](apps/effectcraft.md#checked-product-rows-after-revision-2). Nine move to Loss. | Manual sections rechecked for 25 IDs. The other 75 rely on earlier evidence. Verify generated types, host projections, preset rollback, native curves, seek and export during implementation. Carry transition and timing tests to 08. Revisit missing scene and geometry calls, private scopes and exporter projections in 19. Recount separately in 20. |
| 08 | `77fbe8f`, `6ff9b85`, `b988ede` and `e20b806` applied D131–133. Three independent source reviews checked EC, FC and AC at their exact pins. [Pair and clock checks](needs/checks/video-contract.md) cover 126 timing triples, 180 glow cases, 2,448 transition evaluations, 320 retime requests, 6,084 extraction pairs, 28,080 split comparisons and 120 player orders. Parsed five Rust examples. `f37b705` and `d14bcef` match [100 FilmCraft](needs/checks/filmcraft-workflows.md) and [100 AniCraft](needs/checks/anicraft-workflows.md) IDs and tasks to the inventories. Recounted 30 and 10 product rows. Checked relative links, heading targets and table widths across 26 Markdown files through the `dd035ec` follow-up and handoff. [All 332](apps/README.md#checked-product-workflows) now have design verdicts. | Manual checks cover selected behaviors only. Three egui manifest blobs unavailable offline. Run the paired coverage graph, media, timeline, expression and player fixtures on real hosts before qualification. Retain the AniCraft loader gate until missing player behaviors have scoped replacements. Revisit audio edges and vector export in 19. Recount in 20. |
| 09 | `e599e67` added [311 Figma and FigJam operations](needs/figma-ops.md) against `2cb56b0` through D133. Three parallel research passes covered collaboration, authoring and design systems. Checked 92 distinct manual references, consecutive IDs, unique task text and grade totals. First reading gives 72 complete routes on paper, 110 partial, 75 missing and 54 excluded. Inspected FigCraft `3edf375`. [Bounded checks](needs/figma-ops.md#what-to-challenge-first) cover 96 vote deliveries with retries, 480 orders including undo, encoded record capacity and 336 variant requests. `be9de79` ties [100 workflow checks](needs/checks/figcraft-workflows.md) to exact inventory IDs, names and tasks with 195 links to 100 distinct operations. Verified 318 relative links, 80 heading targets and 38 tables across ten documents. | Pass 10 independently checks operation grades and T19–35 alongside VectorCraft and DesignCraft. Resolve disconnected edits, widget fallback freshness and ownership across transfers. Check native edit exposure, especially layout, variants and prototype links. The historical 5/6/6 FigCraft product split is unchanged. Manual checks cover selected plugin behaviors only. No live host proof. |
| 10 | D134–139 in `421624b`, `5667a3c`, `19d38f0`, `ea154d4`, `3904886` and `aee834f`. Three independent reviews informed the [design checks](needs/checks/design-contract.md). Recounted 311 operations with 92 distinct guide IDs. Four overclaims brought D133 to 68/114/75/54. Through D139 the split is 109 complete on paper, 84 partial, 64 missing and 54 excluded. Matched 300 inventory IDs and names including [100 DesignCraft checks](needs/checks/designcraft-workflows.md). Regraded 47 products, moving six to loss. [Suite count](apps/README.md#checked-product-workflows) is 97/182/53. Checked 480 delivery orders with undo, 336 variant requests, 576 player cases, 7,200 transforms, 120 transfer orders and 16,036 row moves. Verified 1,131 relative links, 442 heading targets and 407 tables across 31 documents. | Selected manual checks only. Three earlier DesignCraft sources could not be reopened. Four Rust snippets parsed. No generated type, host, player or renderer qualification. Pass 11 checks photo and RAW workflows. |
| 11 | D140–143 in `c86dda7`, `672ba39`, `87257bc` and `c86ec1b`. Three independent checks informed the [photo review](needs/checks/photo-contract.md). Reconstructed 361 operation grades, 399 required class links and 38 overclaims. Before the changes 106/163/76/16, now 196 complete on paper, 88 partial, 61 missing and 16 excluded. Matched 100 [PhotoCraft](needs/checks/photocraft-workflows.md) and 100 [LightCraft](needs/checks/lightcraft-workflows.md) IDs, names and tasks. Of 56 product rows, 16 move to loss. [Suite count](apps/README.md#checked-product-workflows) is 81/198/53. Checked 289 coverage pairs, 3,444 trim samples, 2,048 timing partitions, 51,840 sensor indices, 680 codec drain cases, 600 version lookups and 256 adoption cases. S19 passed 12,960 integer and half-pixel horizontal translation samples and 1,296 half-turn samples on grids from 1×1 to 8×8 with zero outside. Verified 1,101 relative links, 467 heading targets and 352 table widths across 25 documents. Five changed Rust blocks parsed with rustfmt. | Eleven primary guides sampled. 109 rows cite only historical developer references. No type check or runtime qualification. Recheck private copies, native stack masks, phase and balance, model packing, delayed output and recovery after publication on real hosts. Pass 12 reviews Office. |
| 12 | D144–146 in `c1ffd92`, `7dfdf7f` and `ff0f705`. Independent host audits and an inventory check informed the [Office review](needs/checks/office-contract.md). Recounted 243 operations and 856 required class memberships. Corrected 64 grades to 77/113/42/11 at D143. After 22 changes the split is 98 complete on paper, 94 partial, 40 missing and 11 excluded. Matched 200 IDs, names and tasks in [GridCraft](needs/checks/gridcraft-workflows.md) and [WordCraft](needs/checks/wordcraft-workflows.md). G4 moves to loss among 20 products. [Suite count](apps/README.md#checked-product-workflows) is 80/199/53. Checked 2,916 trial batches, 2,304 adoptions, 46,656 pending histories, 224,694 styled partitions, 1,440 review cases and 34,560 recipient runs. Verified 1,027 relative links, 443 heading targets, 294 table widths and 809 Office citation uses across 25 documents. Five Rust blocks parsed with rustfmt. | Sampled 31 public guides and standards for parts of 70 IDs. XLSTAT and two Litera product checks used indexed excerpts. Inspected selected sources at GridCraft `a13d6261ae65` and WordCraft `286aa1442625`. No type check or host execution. Test native graph isolation, mixed graphemes, move pairs and per-recipient headers on real documents. Pass 13 reviews remaining hosts. |
| 13 | D147–151 in `69b14a3`, `7aff2e6`, `cc6cf7f`, `3c53672` and `1a229d7`. Three independent reviews informed [six pinned host checks](needs/checks/publishing-contract.md) and `7514ee0` adds 500 exact ID, name and task matches. `65a9ae9` and `3508776` reconcile 45 product verdicts and the [22-host join](needs/workflows.md). K2 moves to loss, giving 79/200/53 across 332. Checked 33,280 booklet slots, 1,536 face selections, 15,504 coordinate round trips, 131,072 projection pairs, 42 event orders, 256 mail pairs, 1,260 writer orders, 2,048 recovery states and 331,776 check combinations. Two changed Rust blocks parsed with rustfmt. Checked 1,134 relative links, 462 heading targets and 341 table widths across 30 documents. | Sampled 16 user guides and standards. Confirmed 41 pinned source paths and seven lockfiles offline. Two locked PdfCraft UI blobs unavailable. Of 2,300 IDs, 2,000 have individual tests on paper, 34 direct audio tags and 266 grouped audio evidence. A dedicated Craft Anything product study remains open. No type check, host execution or publication. Pass 14 challenges authority and isolation. |
| 14 | D152–158 in `27aec52`, `9b343f9`, `c5a735c`, `e4b46f0`, `3e40153`, `d1b9042` and `f8713df`. `7108fa5` and `060caeb` align delivery and observation. Three independent reviews informed the [isolation review](research/authority-review.md) and [cases 120–130](permissions.md#14-negative-relations-required-in-ci) in `9a641ff`. Matched ten workflow IDs across seven hosts. Checked 131,072 nested scopes, 1,440 destination orders, 26,244 page projections, 7,680 recovery cases, 20,736 updates, 189 helper orders, 96 profile replies, 1,536 diagnostic pairs, 720 store orders and 1,080 capacity pairs. One changed Rust block parsed with rustfmt. Verified 1,281 relative links, 625 heading targets and 477 table widths across 24 documents. | Checked NIST SP 800-53 Rev. 5 and W3C WebAssembly Core 1. In 330 capacity pairs the outcome itself disclosed pressure. No type check, host execution or isolation proof. Pass 15 checks platform enforcement, first exposure, retirement, offline alternatives and unavailable routes. |
| 15 | D159–164 in `539d065`, `886b2f7`, `adf58c5`, `03fc010` and `a4d6a43`. Three independent readings informed the [platform review](research/platform-review.md). Checked 64 slot pairs, 128 package shapes, 4,096 web offers, 768 reservations, 60 reply orders, 256 recovery cases, 96 native choices, 630 replacements, 14,641 CPU allocations, 7,680 stop observations, 1,024 preservation cases and 480 freeze requests. Rejoined 2,300 IDs and 332 grades. Parsed the revised binding example with rustfmt. Verified 1,642 relative links, 696 heading targets and 551 table widths in 33 documents. | Reviewed primary platform documentation and pinned FilmCraft, SoundCraft and library sources. Nine excluded audio workflows and one mobile exchange case retain their limits. LoopCraft lacks a checkout. No host, helper or worklet qualification. Pass 16 compares earlier probes with the revised cost model. |
| 16 | D165–167 in `ef6a424`, `24f994d`, `aedb761`, `0f79a67` and `85eaf5a`. Three independent readings informed the [performance review](research/performance-review.md). Verified the retained scalar inputs, rejoined 378 timing rows and reproduced both gather digests with 17,044 differing RGB values. Checked 3,600 tile layouts, 1,728 pool reservations, 2,304 span combinations, 7,800 deadline splits, 6,528 UI schedules and 256 regression classifications. Rejoined 2,300 IDs and 332 product grades. Parsed the dispatch example with rustfmt. Checked 1,295 relative links, 611 heading targets and 468 table widths in 23 documents. | Checked W3C WebGPU and High Resolution Time. The earlier tile loop cannot establish a frame speedup. The [guarded comparisons](compute.md#comparison-protocol) still need real runners, devices and host delivery. No new timings, type check or host qualification. Pass 17 tests saved data and migration. |
| 17 | D168–172 in `ab16909`, `ef57cb1`, `38dbecc` and `5e524bf`. Three independent reviews informed the [saved data review](research/persistence-review.md). Ran four pinned EC and FC format libraries, six isolated folder-flush tests and 50 MaterialCraft retention settings. The two atomic writer pins returned different results after replacing the file. Checked 2,448 curve samples, 256 stale-writer combinations, 180 key moves, 24 reconnect histories, 512 transfer and 1,024 save assignments, and 1,458 frame positions. Four Rust snippets parsed with rustfmt and both TOML examples passed focused assertions. Rejoined 2,300 IDs and recounted 332 product grades at 79/200/53. Verified 1,519 relative links, 711 heading targets and 506 table widths in 27 Markdown files. | The [24 acceptance cases](research/persistence-review.md#acceptance-matrix) require public app routes, independent old readers and recovery tests. No product type check, app execution, actual power failure or cooperating-host proof. Pass 18 should test descriptor generation, direct migration rows, prior fixtures and reload against one multi-entry package. |
| 18 | D173–177 in `ac60acf`, `1f13dff`, `4175582` and `bae2e5f`. Three independent reviews informed the [Diffusion walkthrough](research/author-workflow.md). Reproduced two missed edits in the archived watcher and a TOML table collision. Reopened two archive fixtures, checked 16 CLI invocations against the reference, six ABI sizes, ten offsets, 5,120 reply combinations, six reload schedules, 5,760 grant comparisons, 129 diameter values, 512 two-channel upgrades and eight image cuts. Parsed 17 TOML, five JSON and 17 Rust examples. Verified 1,261 relative links, 666 heading targets and 385 table widths across 19 documents. | The inert module tests packaging only. Rust syntax passed without type checking. Generated descriptors, actual commands, saved frames, symbol lookup, replay and both host runs remain open. Pass 19 checks the public API against user workflows. |
| 19 | D178–182 in `461b90e`, `d8801f7`, `38005cc` and `340d836`. Three independent reviews informed the [API review](research/api-scope.md) and [author request](sdk.md#requesting-a-capability). Matched 65 kinds, 45 extensions and twelve document families. Compared 1,430 kind and 990 extension cells across 22 plans. Rejoined 2,300 inventory IDs and recounted 141 requirements. Ran 327,680 binding comparisons, 9,216 sample requests, 10,000 resampling grids and 8,191 frame partitions. Parsed 14 changed Rust examples (two wrapped as function bodies) and one JSON example. Checked 1,811 inline relative links, 906 heading targets and 622 table widths across 38 Markdown files. | Name matches leave actual slots and phases unproven. Rust syntax only. Require generated bindings, compile failures and real adapter tests. Keep 266 grouped audio IDs visible. Pass 20 independently recounts product rows and operation censuses. |
| 20 | `0716df0`, `ebe7d2b`, `d762e35` and `d8c8d8f`. Three independent reviews informed the [audit](needs/checks/coverage.md). Matched all 332 study keys to the [22 plans](apps/README.md). Seven move to loss, giving 72/207/53. Checked 24 tile and window combinations. Rebuilt 1,149 operation grades and 1,822 class memberships. Corrected T03 and A51–52. Rejoined 2,300 earlier IDs. Tested duplicates, omissions and grade swaps. Verified 12 checkout pins and [55 file comparisons](apps/provenance.md#pass-20-source-comparison) for nine more hosts. Qualified export claims in 15 plans. Checked 1,151 relative links, 448 targets and 5,450 table rows in 40 evidence and design files. | Manual checks were selective. LoopCraft lacks a local checkout. Craft Anything has no graded product study. Of 300 audio inventory entries, 34 have direct tags and 266 only grouped evidence. No generated binding or runtime proof. Pass 21 checks cross-chapter conflicts against D182 and the owning contracts. |
| 21 | D183–189 in `71e791b`, `5828c68`, `348b01c`, `9f2dad4`, `93b4617`, `239ccfb` and `7143cc5`. Three independent reviews informed [contract reconciliation](research/contract-review.md). Checked marker inference and refusals in isolated Rust, parsed ten changed examples, exercised 1,105 read budgets, 648 schedules, 288 offline budgets, 1,053 envelope lengths, 1,250 publication cases and 64 qualification cases. Rejoined 2,300 inventory IDs and compared product sections in 22 plans. No grade changed. Checked 3,827 inline relative links, 2,034 heading targets and 21,732 table rows in 125 Markdown files. | No API 4 runtime proof. Keep the 18 owner choices provisional and 266 grouped audio IDs visible. Pass 22 assigns delivery dependencies and proof owners. |
| 22 | `4d50ab4`, `8be9502` and `0ddebdc`. Three independent reviews informed the [archive and lock checks](research/delivery-review.md) and [rollout](roadmap.md). Matched 14 mirror baselines, WordCraft and 24 host locks across 21 apps. Exercised 14 archived pin checks, seven offline Cargo resolutions and 146 repeated-word scan cases. Joined 25 gates to 40 steps, 17 ports and 22 plans. All 100 graph mutations blocked completion. Rejoined 2,300 inventory IDs, counted 1,149 operation IDs and compared product sections in all 22 plans. At `0ddebdc` checked 3,858 inline relative links, 2,070 heading targets and 21,835 table rows in 126 files. | No host ran. WordCraft needs a writable target, LoopCraft needs a source check and pre-install preview parity remains open. Pass 23 challenges the contracts and the 18 provisional defaults. |
| 23 | D190–196 in `127aa1c`, `cd54764`, `f7db996`, `631350e`, `993d596`, `a01febc` and `65a985b`. Three independent reviews informed the [challenge](research/final-challenge.md) in `7ff9032`. Audited 18 defaults in `b7ee10d` and five source references in `d845469`. Checked 581 text slices, 320 suggestion traces, 160,000 writer sequences, 60 publication orders, 40 panel orders, 4,097 replay starts, 64 trial pairs and 256 host offers. Rejoined 2,300 IDs, 332 product grades, 1,149 operations and 141 requirements. At `7ff9032` checked 4,034 inline relative links, 2,223 fragments and 21,854 table lines across 127 files. | Six Rust snippets parsed. No SDK type check, live host, licence verifier or crash recovery test. Grades unchanged. Keep the 266 grouped audio IDs and pre-install preview gap visible. Pass 24 integrates and hands off the design. |
| 24 | `91b5adb`, `50d14c3` and `420a76d` reconcile the [first pair](roadmap.md#what-the-video-comparison-must-show), code-free L0, broker custody and saved implementations. Added [300 proposed audio tests](needs/checks/audio-workflows.md) across three inventories. Checked 31,744 impulse alignments, 465 detector partitions and 18 object assignments. In the [boundary checks](research/final-challenge.md#two-boundary-checks-from-pass-24), the first move misclassifies 18 of 60 orders. Only the other implementation qualifies in 30 of 512 pinned requests. | Bounded calculations only. The audio study still groups 266 IDs. No generated SDK type check, live app qualification, crash recovery trial or new performance measurement. |

## Design and review assignments

These are the original briefs and target start times. The record above describes the
work completed. There are no remaining review passes in this programme.

The review brief required a [per-plugin workflow check](needs/workflows.md) for every
inventory entry and separate treatment of additional products in the studies. For a
changed contract, trace the author operation to the host binding, refusal, persistence
and performance impact. Include a failing example for the old design. Preserve
objections and distinguish observations, proposed tests and measured results.

### 01 · Recovery and runtime review · 12:48 UTC

Preserve interrupted work. Reconstruct the strongest claims independently. Check scope, evidence, failure
contracts and the order of the first proofs. Build an entry point across the design, evidence and delivery plan.

### 02 · Author examples · 13:18 UTC

Review every example against [revision 2 §8](revision-2.md#8-alignment-pass) and the SDK.
Exercise a [placement designer](sdk-examples.md#k-diffusion-filter-with-a-placement-bound-designer)
and a [streaming instrument](sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank).

### 03 · Craft UI · 13:48 UTC

Reconcile ui.md with all current decisions including D115–117, SDK examples and the Craft UI framework at real pins, with focus, custom drawing, menu, gesture, dock/augment/replace, accessibility and fail-closed trusted prompts. Verify section 8 of revision-2.

### 04 · Audio timing and streaming · 14:18 UTC

Close live and offline audio contracts across engine, compute, SDK, adapters and SoundCraft/LoopCraft plans. Independently challenge deadlines, event layouts, late-block retirement, streaming bank admission and cancellation using needs/audio-proof.

### 05 · Models and inference · 14:48 UTC

Audit inference D114 against the graphs actually cited in needs/models. Correct claims and align model import, byte limits, runtime, kinds, author examples, tooling, offline operations, feature refusals and tests. Check arithmetic with original published evidence.

### 06 · Geometry and fabrication · 15:18 UTC

Reconcile vector, CAD, material and geometry contracts D111–113 across document-api, kinds, SDK, VectorCraft, CADCraft, SolidCraft, StencilCraft, MaterialCraft and TextureCraft. Audit claimed product outcomes, merge duplicate APIs and specify refusals with examples.

### 07 · EffectCraft and motion · 15:48 UTC

Finish motion API alignment in SDK, kinds and EffectCraft using independent AE recount. Test the design with an actual end-to-end Sapphire-class builder, temporal history and keyframe editing walkthrough. Close unanswered cases or record exact exclusions.

### 08 · FilmCraft and AniCraft · 16:18 UTC

Finish FilmCraft and AniCraft source-to-output plans. Independently review EC/FC/AC references, cover transitions, retime, ripple edits, timeline, player and expression semantics. Align roadmap with the measured earlier pair studies. Check exact source pins.

### 09 · Figma operations · 16:48 UTC

Research and write the missing Figma operation census comparable to needs/ae-ops with 200+ distinct meaningful sourced user-level operations and explicit coverage against the current design. Focus FigCraft shared objects, offline collaboration, ownership, widgets and digital product authoring. Avoid duplicating an existing census if recovered.

### 10 · Collaborative design · 17:18 UTC

Independently check the Figma operation census and real design-suite product rows. Resolve top gaps in FigCraft, VectorCraft and DesignCraft and corresponding profiles. Reconcile local collaboration, cross-app transfer and explicit exclusions. Add concrete proofs.

### 11 · Photo and RAW · 17:48 UTC

Independently review recovered Photoshop operation census, sample primary sources and trace each grade to a real operation. Reconcile PhotoCraft and LightCraft plans, close high-value gaps in projections, masks, tools, RAW, file flows, private conversions, codecs and local inference.

### 12 · Word and spreadsheets · 18:18 UTC

Independently review recovered Office operation census against primary sources. Reconcile GridCraft and WordCraft adapter, SDK and document API. Cover native formula trials, formatting-preserving anchored edits, tracked review and data bindings. Audit honest coverage.

### 13 · Other hosts · 18:48 UTC

Audit remaining host plans DeckCraft, PdfCraft, MailCraft, NoteCraft, Craft Anything and publishing tools against their studies and actual pinned sources. Resolve privacy, preservation, UI and special domain gaps. Ensure all 22 hosts are reflected.

### 14 · Authority and isolation · 19:18 UTC

Challenge the design for isolation and consent using benign conformance examples only. Reconcile permissions, persistence, delegated resources, nested scope, cancellation, helper authority, lifecycle, profile separation, denial and redaction. Verify primary defensive documentation.

### 15 · Platform qualification · 19:48 UTC

Cross-platform and native design review. Prove coherent choices on Linux, macOS, Windows, web workers, mobile constraints, native worker and foreign-format retirement, offline support and fallbacks. Verify primary platform documentation. Resolve unsupported cases.

### 16 · Performance · 20:18 UTC

Performance and compute architecture audit. Reconcile execution, limits and scheduling with actual earlier probes. Analyze costs of high-res, mixed GPU/CPU, memory pressure, UI and realtime. Design reproducible comparison fixtures and realistic regression criteria. No blanket performance claims.

### 17 · Saved data and migration · 20:48 UTC

Reconcile persisted state, versioning, undo, migration, collaboration, multi-host transfers and partial failures across SDK, runtime, format crates, app plans and old fork history. Add old/new reader examples and exact acceptance matrix.

### 18 · Author workflow · 21:18 UTC

Follow a plugin author's complete workflow against sdk.md, sdk-examples, tooling, plugin.json and permissions. Fix contradictions in descriptors, ABI, failures, CLI, hot reload, migration and debugging. Include a checked end-to-end multi-entry package example in the design.

### 19 · API scope · 21:48 UTC

Evaluate public API minimality and extension process. Reconcile kinds, SDK and document-api for all families. Consolidate duplicate operations and document how authors request a genuinely new capability, plus difficult plugin classes current design still cannot support. Verify choices against user needs.

### 20 · Evidence recount · 22:18 UTC

Conduct an independent evidence and coverage audit of all 22 app plans vs 332 product checks and separate operation censuses. Recalculate counts deterministically, report sources and limitations, correct stale or unsupported verdicts, and update the app index. Do not conflate product rows, operations or earlier inventory cases.

### 21 · Contract reconciliation · 22:48 UTC

Cross-chapter contradictions review using Codex reviewers with distinct scopes. Resolve outstanding decisions and limits conflicts, remove stale names or aliases, ensure a single source of truth. Check independent blocker findings against evidence. Update status and unresolved questions.

### 22 · Delivery plan · 23:18 UTC

Finish the implementation roadmap and architecture index against revised contracts. Detail dependencies, repository ownership, first usable EffectCraft and FilmCraft then WordCraft and DesignCraft and all remaining hosts, gates, reviewers, proof receipts, work allocation, risk and deferrals. Review archive behavior and actual pins.

### 23 · Independent challenge · 23:48 UTC

Independent final design challenge with Codex agents. Try to break author workflows, host UI, rendering, failure handling, permissions and adapter promises. Close high-impact gaps, audit unresolved owner topics with recommended defaults and verify links, counts, source records and evidence boundaries.

### 24 · Integration and handoff · 13 December at 00:18 UTC

Final integration before deadline. Check the entire recorded work programme and resolve omissions or stale references. Finalize docs/system/README.md, roadmap.md, STATUS, NEXT-WORK, app index, project notes. Run relevant deterministic checks, inspect clean state, give the user a concise linked report of actual work, pending proof and limitations. No future scheduling.
