# Engineering plan for EffectCraft and FilmCraft plugins

[After Effects · 100](ae.tsv) · [Premiere Pro · 100](pr.tsv) · [Sapphire · 298](sapphire.tsv) · [33 requirements](capabilities.md) · [Selection limits](#why-these-products)

**First prove that one local file changes the exported picture in both editors.** Use the
proposed image processor and generated controls. Then test a host picker for an independent
image. It addresses the only identified gap in 40 Sapphire tasks. A shader alone cannot tell
the editor which clip to read after a trim.

This investigation started 13 December 2026 against [API 4](../README.md) at `fe0fa21`.
It is a feasibility assessment and an implementation plan. **No plugin or host is qualified.**
The [16 review results](reviews.md#results) cover scheduled research and isolated checks.
The [API 4 roadmap](../roadmap.md#first-dependency-graph) still governs delivery.

## First vertical slice

| Stage | Work and observable exit |
|---|---|
| [Base → E0, D-read and R](../../NEXT-WORK.md#first-proof) | Pin actual locks and native controls. In a private EffectCraft profile save, close and reopen. Fail wrong pixels and an old file independently. Trace both readers and every FilmCraft writer, including shortcuts and sidecars. Only after all three checks run a private Rust operation on a layer, clip and adjustment (A). Detect a skipped tile. |
| [Kit and EffectCraft](changes.md#effectcraft-first) · E1–E5 | After A and Kit, build identical bytes twice. Include a preset, CPU coverage graph, separate guarded SIMD Wasm kernel and unsupported history sibling. Inspect inertly. Prove preservation and trusted input before E2. Install off, enable only the preset and refuse its disabled target. Bring the runner before E3. Approve code separately, prove independent dispatch and require Draft before E5 placement edits. |
| [EffectCraft delivery](../roadmap.md#what-the-video-comparison-must-show) · E6–E8 | Join E4 rendering and E5 placement proofs. Key two instances, mask, reorder, undo, save, reopen missing and restore by digest. Compare warm and cold preview, CLI, still, queue and direct encode. Feed the writer the first successful plane instead of the second. It must refuse. Freeze archive, content and module digests, settings, denials and references at E8. |
| [FilmCraft reuse](changes.md#filmcraft-second) · F0–F5 | With its own runner, preservation and trust checks, install the frozen file off and repeat consent independently. Reopen flat and folder projects. Exercise reverse, holds, proxies, nested and multicam clips. Put two moving sources below an adjustment and an untouched sentinel above it. Preserve sound and duration. Decode both export branches. Repeat both apps on one kit revision without rebuilding the guest. |

Use the [coverage equations](../../redesign/pair/README.md#coverage-fixture-v1) on associated
linear Rec.709 D65 samples. With radius one, threshold 1 and strength ½, a red impulse of 10
produces 10.5 at its center. Its clear neighbor receives red and alpha ½. A black neighbor
starting at alpha ¼ reaches ⅝. Check the [second placement](changes.md#two-placements-at-a-tile-boundary)
before conversion, then compare each decoded file to its own codec and color reference.
The introductory SDK glow, a separate designer package and the Lumen port have different proofs.

## SDK changes to test

Use [typed Rust entries](authoring.md) and [host-owned controls](changes.md#what-artists-must-see).
Try each existing operation first. A failed fixture justifies a development experiment under
[the existing promotion process](../tooling.md#11-versioning-and-compatibility-for-authors).

| Next test | Shared kit | EffectCraft | FilmCraft |
|---|---|---|---|
| [SP232 cut](sapphire-cuts.md#four-clocks-and-real-handles) | Keep chronological `FromTo` distinct from reveal direction. | Bind adjacent layers over an overlap. Return to normal compositing afterward. | After F5 and the two-input driver, validate both handles and sample maps. Reject an unavailable frame before editing. |
| [SP109 map](changes.md#bind-an-image-without-pretending-every-document-has-layers) | Try an adapter projection. If it loses identity or meaning, propose `PictureRef<Role>`. Keep saved identity separate from read authority. | Resolve a layer occurrence and pre-effect stage. Reject a cycle. | Bind one clip or track through reorder and proxy changes. Refuse an ambiguous split. A preview grants no pixels. |
| [SP293 track](changes.md#analyze-one-side-of-a-cut) | Bind one side to the Job. Add a selector only if needed. Require side, stage, occurrence and presentation time. | Isolate the selected contribution from the surrounding stack. | Distinguish four moving presentations of a held source. Reject a changed Job stamp on resume or adoption. |
| [AE058](ae-automation.md#timing-and-layout) and [PR017](pr-editing.md#a-reviewable-ripple) | One validated private draft and one undo. A custom panel is optional. | Copy two eases to four keys, preserving values and exterior tangents. Reject three targets. | Review two dialogue cuts against one timeline. A newly locked linked cue prevents both. |

Keep the remaining proposals independent. Test a [strip cursor](changes.md#read-large-inputs-without-loosening-limits)
only when a 64 MiB page cannot hold the required detail, a [weighted capture](changes.md#capture-a-statistic)
when summaries fall short and [affine links](changes.md#build-a-designer-without-another-scripting-language)
when an artist needs editable child mappings. The [11 example bundles](crosswalk.md#minimum-bundles-in-proof-order)
show which tasks can reuse each proof. These trials do not delay the text pair after F5.

## Performance and safety

- **Measure only correct output.** Match quality, grids, device, workers and sink against native.
  Keep guards on. Run [A/A first](../compute.md#comparison-protocol), then three fresh warm batches
  with eight warm-up pairs and 32 measured pairs each, alternating order. Require each batch to
  meet its applicable target. Report failures and drops. Separate cold load from warm planning
  and validation (1 ms target, probes excluded). Require zero extra resident graph pixel copies.
  Count conversion, validation, waits and peak bytes [through the writer](performance.md).
- **Interrupt real work.** For 4K CPU on eight workers target p95 ≤10 ms from cancellation to
  worker release, at least 400 observations per batch. Record unwind and final cleanup separately.
  An [8K ten-frame sum](performance.md#ten-pictures-and-eight-bindings) with an extra partial read
  costs 364,953,600 visits before checks. Refuse that lowering above 268,435,456 visits.
- **Contain failures.** Isolate mutable state by entry, installation, document, placement and
  authority. Recheck on reads, cache hits, adoption and handoff. Keep guest networking closed.
  Cancelled drafts must stay out of autosave and export. [Revoke and restart](changes.md#what-survives-a-restart)
  on either side of broker handoff. Before it, preserve the old files. After it, only the broker
  may settle the admitted set. Record [evidence per route](../roadmap.md#evidence-required-to-advance).

## Find a workflow

| Source and target | Inventory | Fits the named task on paper | Loses a capability | Defining operation blocked |
|---|---|---:|---:|---:|
| [After Effects → EffectCraft](ae.md) | [AE001–100](ae.tsv) | 41 | 54 | 5 |
| [Premiere Pro → FilmCraft](pr.md) | [PR001–100](pr.tsv) | 41 | 44 | 15 |

Each row gives a defining workflow, proposed SDK route, change or loss, authority or limit,
distinguishing test and public evidence. A **full** grade applies only to the scoped task. A
**partial** grade means the workflow would lose a capability even if the proposed design shipped.
A **blocked** grade means an essential operation is outside the design. These are engineering
judgments. Read the workflow and test together. Compare the [20 shared families](crosswalk.md#product-crosswalk) by task and host.

- **[EffectCraft automation](ae-automation.md)** traces 50 tasks through selection, rigging,
  curve transfer, text layout, panel actions and versioned renders. It distinguishes the
  artist's accepted edit from later image capture and file delivery.
- **[FilmCraft editing](pr-editing.md)** traces 38 tasks through a private review and
  one undo. It checks which tracks move, which cue survives frame snapping and whether
  switching pictures changes the sound.
- **[Scene inputs](scene-inputs.md)** covers 30 cases involving particles, lights, titles,
  paths, tracking and keys. It separates what a plugin can keep privately from the
  information both editors must supply at the requested time.
- **[Media, inference and services](media.md)** checks 63 tasks including all 20 blocked
  workflows. Follow file bytes into decoder packets, model results into approved edits and
  actual picture and sound into a staged movie.
- **[Author and artist walkthrough](authoring.md)** follows a glow, a two-sided cut and
  a checkpointed solve through five Rust entries. Test the same edit by pointer and
  keyboard, including a release that differs from the last preview.
- **[Video performance](performance.md)** traces two host paths and five inventory cases.
  Check when one extra column breaks an 8K blur budget, when a cached sum changes
  the picture and how much work remains on an upload cache hit.
- **[Capability contracts](capabilities.md)** connect [all 498 cases](requirements.tsv) to SDK
  operations, work in each editor, access limits and refusal tests. Use [the lookup](capabilities.md#lookup)
  to start from a product ID or find every workflow that needs a specific capability.
- **[Implementation plan](changes.md)** covers author ergonomics, shared contracts, host modules,
  security, performance arithmetic and the order of proofs. Start with the last section for delivery.
- **[Sapphire census](sapphire.tsv)** covers 298 distinct entries in the
  [Adobe manual index](https://borisfx.com/documentation/sapphire/ae/name-index/). Every entry
  has a method, required or optional input labels, separate host assessments and a test.
  Read the [route analysis](sapphire.md) and [host exceptions](sapphire-hosts.md) for
  tracking, differing controls and playback behavior.
  [SP001–112](sapphire-optics.md), [SP113–199](sapphire-synthesis.md),
  [SP200–229](sapphire-time.md) and [SP230–298](sapphire-cuts.md) add a second check
  and failure control per manual.
- **[Original paired study](../../redesign/pair/README.md)** remains useful for baselines and
  failure cases. Its EC and FC identifiers describe a different selection. The 200 AE/PR rows,
  the 298 SP rows and the suite's earlier inventory totals must stay separate. Sapphire is one
  suite per host here. The 298 are a breakdown of that suite, never 298 additional products.

### Sapphire exceptions

The [recount](crosswalk.md#sapphire-recount) separates 241 shared tests, 40 missing only
the FilmCraft binding and 17 with further gaps. Three of the 17 also need that binding.
Those are SP077 (motion tied to a frame pair), SP112 (two registered depth pairs) and
SP216 (100 distinct times). The other 14 break down as follows.

- [Optics](sapphire-optics.md) requires ordered strokes (SP027, 030, 031, 034),
  cross-tile sorting or geometry (078, 083) and a pinned color configuration (101).
- [Synthesis](sapphire-synthesis.md) needs a live contour (161) and verified lunar and
  star data (197, 199).
- [Time](sapphire-time.md) needs duration-changing retime (212) and 64 simultaneous
  source times (217). [Builders and cuts](sapphire-cuts.md) need mapped links (230)
  and selected-side tracking (293).

## Why these products

The lists select major, representative and technically demanding add-ons. I found no comparable
cross-vendor install, sales or usage ranking. A top-100 market-share claim would be misleading.
I used public recommendations, studio use, host directories, product documentation and coverage
of distinct professional workflows. A specialist or historical product can be a useful stress case
with limited evidence of current prominence. The two study notes identify weaker evidence.
An opened source documents what someone offers or describes. The proposed implementation and
resource estimates are ours. No compatible plugin binary, copied underlying algorithm, vendor
asset pack, exact visual result or performance level is implied.

The [AE evidence ledger](ae-evidence.md) pairs every ID with its selection signal and a
documented operation. Studio choices, retailer positions, discussion frequency and directory
entries carry different weight. The [additional cases](ae-evidence.md#additional-cases)
stay outside the 100. The [Premiere ledger](pr-evidence.md) finds 15 repeated selections
across seven shortlists. Keep PR053, PR088 and PR094 as research controls. For examples
with Premiere host evidence, substitute [PX01–03](pr-evidence.md#additional-cases).
All 16 PX cases stay outside the grades. The [six initial changes](pr.md#six-changes-to-the-assessment),
[five editing revisions](pr.md#editing-revisions),
[crop correction](scene-inputs.md#crop-and-rolling-shutter) and [pack choice](media.md#four-grade-changes)
turn on the input, output or precision the named task requires.

### Same name, different question

The [crosswalk](crosswalk.md#product-crosswalk) pairs 20 families, including three aliases.
Eight pairs differ in grade. For example, AE095 tests one movie with stereo sound while
PR085 also requires named ranges and separate tracks. Use the [minimum capability bundles](crosswalk.md#minimum-bundles-in-proof-order)
to choose a test, then check the whole row. All 82 full product verdicts and the
[298 Sapphire results](crosswalk.md#sapphire-recount) were rechecked against the proposed API.

## Search and verify

Run from the `plugins-home` root. The first command recounts both product tables and all joint
Sapphire outcomes. The next commands look up an exact ID and search all three tables. Search
checks the entire corpus before returning any matches.

```sh
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video SP293
cargo run --offline --quiet --manifest-path tools/xtask/Cargo.toml -- video docs/system/video "Neat Video"
```

The Rust checker verifies schema, contiguous IDs, cell safety, names, distinct tests, grades and
source format, including each Sapphire manual slug. It cannot judge the evidence, prove speed,
verify network reachability, compare vendor output or grant an app capability.
