# Building plugins for the Craft suite

**API 4 is a proposal for 22 hosts.** An author writes one Rust package. A user installs
the same file in several apps, sees which entries each can run and enables them separately.
The kit owns the common contracts. Each app owns its native edits, output and recovery.

The [24 design reviews](work-plan.md#record-of-completed-work) concluded on 13 December 2026
through D196. **No API 4 host has passed a delivery gate.** The
[18 product recommendations](decisions.md#left-for-the-owner) remain provisional.

The [product guide](products/README.md) selects 100 cases in each of 24 source studies for
the 22 hosts. Use the [adapter tests](products/proofs.md) for the first demanding case in each
study and [combined entry tests](products/composition.md) for what happens when a user turns
off one part of a package during a job. The sample keeps programmable graphs, editor references
and historical extensions visible. It does not establish a usage ranking or change earlier grades.

For the first two hosts, use the [video implementation plan and inventory](video/README.md).
It maps 100 After Effects and 100 Premiere Pro workflows to author operations, host changes
and tests. The [Premiere ledger](video/pr-evidence.md) flags a disputed listing and a bundled
plugin. The [Sapphire study](video/sapphire.md) covers 298 manual entries separately.
The [capability map](video/capabilities.md) shows what the SDK and each editor must supply
for any of those workflows, including requirements that remain unsupported.
These follow-up assessments do not change the suite-wide denominators or qualify an adapter.

1. **Establish the baseline.** At [Base](roadmap.md#first-dependency-graph) identify the
   actual source, dependency graph and working native output. At E0 make the EffectCraft
   driver fail on a wrong frame and a stale file. Inspect readers and FilmCraft writers alongside it.
2. **Prove two kinds of reuse.** Take one [coverage effect](roadmap.md#what-the-video-comparison-must-show)
   unchanged from EffectCraft to FilmCraft. Then run one [offline checker](roadmap.md#the-text-pair)
   in WordCraft and DesignCraft. Compare what reached the writer and what the user could safely accept.
3. **Expand by demonstrated behavior.** Each of the [other 18 hosts](roadmap.md#expand-by-reusable-behavior)
   has its own first proof. The [roadmap](roadmap.md) orders the work. The
   [migration ledger](migration.md#10-ordered-migration-steps) identifies 40 steps and their owners.

## Find the right contract

| If you need to… | Start here | Check against |
|---|---|---|
| Understand the architecture | [System outline](00-spine.md), [decisions](decisions.md) | [Limits](limits.md), [kind contracts](kinds.md) |
| Request a missing capability | [Author request](sdk.md#requesting-a-capability), [smallest change](kinds.md#18-adding-a-kind-or-an-extension) | [Equivalent operations](document-api.md#one-operation-per-effect), [proposal checks](tooling.md#11-versioning-and-compatibility-for-authors) |
| Author, debug and package a plugin | [SDK](sdk.md), [worked examples](sdk-examples.md), [tools and diagnostics](tooling.md) | [Build and install protocol](engine.md), app offer in the [host index](apps/README.md) |
| Add a panel, augment a built-in inspector or supply a replacement | [UI §§1–8](ui.md), [locked Craft UI sources](research/ui-audit.md#settled-input-and-saved-places) | [Trusted prompts](ui.md#10-consent-sheets-and-trusted-ui), [adapter](adapter.md), [consent](permissions.md), the host's §5 |
| Read a selection or change a project | [Document API](document-api.md), [SDK §7](sdk.md) | [Permissions](permissions.md), [save, recovery and interchange](persistence.md) |
| Extend a render, audio, geometry or inference pipeline | [Compute](compute.md), [engine](engine.md), [native helper](native.md) | [Performance review](research/performance-review.md), [interruption review](research/interrupt-audit.md), [audio cases](needs/audio-proof.md), [models](needs/models.md), [qualification checks](needs/checks/model-contract.md), [geometry review](needs/checks/geometry-contract.md) |
| Implement or review an app binding | [Host plans](apps/README.md), [source audit](apps/provenance.md) | [Rollout and proof dependencies](roadmap.md), [migration steps](migration.md), [pinned baselines](../redesign/BASELINES.md) |
| Resolve a build or review a port | [Owners and allocation](roadmap.md#who-owns-each-change), [archive and actual pins](research/delivery-review.md) | [Per-consumer checks](tooling.md#pin), [reference ports](migration.md#6-port-the-17-reference-packages), [retirement](roadmap.md#retirement-and-deferrals) |
| Decide whether to expose a slot | [Effective offer](adapter.md#61-what-an-app-publishes), [host conformance](adapter.md#7-conformance) | [Proof record](roadmap.md#evidence-required-to-advance), [caller tests](roadmap.md#cases-the-caller-must-exercise), [platform limits](research/platform-review.md) |
| Check a real workflow or challenge a coverage claim | [Workflow tests](needs/workflows.md), [studies](needs/README.md), [independent checks](needs/checks/README.md) | [Coverage audit](needs/checks/coverage.md), [original gaps](needs/GAPS.md), [original conflicts](needs/CONTRADICTIONS.md) |

For conflicts use the newest applicable decision, then the system outline, then the chapter that owns the
contract. Resource ceilings come from the limits table. Compute owns its named kernel domains and benchmark
targets. The SDK supplies public spellings. A disagreement between a host operation and the SDK blocks an
author claim until a complete supported call is shown. Examples and study verdicts cannot add permissions,
operations or slots. The older [pair study](../redesign/pair/README.md) remains evidence for fixtures and
source behavior. Use the current design for package syntax, runtime and grants.

### Where the boundaries are

The [six architecture layers](00-spine.md#2-layers) describe dependencies. The
[four adapter levels](00-spine.md#13-adapter-levels) describe what a qualified host
can do. L0 in a layer diagram means wire types. L0 in the Plugins window means
verified local install and code-free assets after reader protection and trusted input.
Five hosts skip the Processor level and first run code at L2.

- The **kit** generates schemas and bindings from [one registry](engine.md#21-one-registry).
  The engine admits bounded calls. Kind drivers apply the contract, authority and
  output rules. A shared mailbox can schedule [isolated instances](engine.md#62-authority-contexts).
  Revocation closes new delivery and retires mutable guest state in that scope.
  The broker retains custody of any [set already handed off](permissions.md#output).
- **Craft libraries** own generic format protection and UI primitives. The kit provides
  the Plugins window, permissions and plugin views. The app supplies document meaning,
  native transactions, clocks, output routes and recovery. The [dependency rules](adapter.md#9-shared-changes-made-once-in-craft-libs)
  keep plugin types out of the libraries.
- The **app** publishes a target ceiling. Local evidence can narrow it. Binding selects
  eligible implementations per slot. One candidate must cover all required routes on a
  compatible profile. Each use still requires live authority and resource
  admission. A queue event, a brokered file outcome and adoption by a document each have
  [different evidence](research/contract-review.md#findings-and-dispositions).

## One package from source to screen

1. **Declare entries.** Register Rust entries with the `Plugin` builder. List code-free assets in `Craft.toml`. Editable graph definitions belong to host-native assets and lower to a per-request plan. Reserve `[[static_entry]]` for descriptor-free Wasm and native-only entries.
   Use typed parameters, stable IDs and the narrowest access each needs. Treat a preset, an
   effect and an editor as separately bindable entries. The editor being unavailable must leave an effect
   usable through generated controls if its own requirements are met.
2. **Build on the author's machine.** `craft-ext` compiles and validates the descriptor. Pack a deterministic
   `.craftplugin` with its generated `plugin.json`. Describe content with a digest. Keep host-specific paths,
   grants, caches and precompiled Wasm out of the package. Declared native libraries are separate
   variants and require a qualified helper and explicit authorization.
3. **Resolve per target.** Every adapter generates `offers/<app>.<target>.json`. This gives a static
   comparison. Narrow it to the locally proved routes in the app. Match kind and version, slot,
   extensions, operations, layouts, resource needs and eligible implementations per slot. Record
   why each rejected slot or implementation failed. Recheck dynamic requirements at use. Losing
   a mandatory output disqualifies that implementation. Withdraw the slot only when
   no complete candidate remains. A saved placement cannot silently change implementation.
4. **Install locally.** The host checks bytes without executing them, stores the package and leaves entries
   off. The Plugins window explains availability, grants and dependencies. Enable each entry separately.
   An effect using only supplied inputs and ordinary resources needs no permission sheet.
   The host owns any future file download and feeds the same
   verifier. Guest networking, local services, device access and a marketplace are outside this core.
5. **Run by kind.** A processor receives explicit inputs and produces a plan or bounded outputs. A session
   entry can ask for typed snapshots and propose a draft. A long Job checkpoints work in units. A view
   returns data to the host UI. The app interprets clocks, selection, layout, undo and final output. Each
   successful path needs a negative test that would expose an omitted driver.
6. **Recover.** Save a stable placement identity, version, digest, typed parameters, opaque state and a usable
   fallback where the kind allows it. A missing or disabled placement remains visible and recoverable.
   Opening never runs guest code. An unresolved dependency must never silently change final output. Keep
   permission continuity, selecting an update for new uses and migrating existing placements separate.

## Two author journeys that test different promises

**A glow and its custom designer.** Target `raster.effect` in both [EffectCraft](apps/effectcraft.md)
and [FilmCraft](apps/filmcraft.md). Give the effect a threshold, radius and strength. The common inspector
supports automation immediately. Bind a designer page to the placement. While the page is open, the host
renders a draft for preview. Autosave, export and other observers see the committed revision. Cancel produces
no edit. OK revalidates the target and commits one undo item. A page that cannot bind leaves the built-in
inspector in place. Check the same digest, expected changed pixels, source space, mask order, cache identity,
reopen behavior and output failures independently in each app. The [paired checks](needs/checks/video-contract.md#first-effect)
separate the measured emission benchmark from the proposed coverage graph. Use partial alpha to
distinguish them. The [roadmap](roadmap.md#first-dependency-graph) requires the common inspector
first. After E8, FilmCraft and the custom designer can proceed independently. Keep the
paired file unchanged through F5. Exercise the designer in a second package build
containing both effect and page under one new digest. The multiscale Lumen Glow port has its own oracle.

**Offline writing assistance.** After F5, run the [same checker](roadmap.md#the-text-pair)
in both editors. A `text.checker` receives admitted text and stable anchors. It returns findings
and suggested changes. The host owns presentation, target verification, tracked edits and acceptance. Test a
concurrent insertion, changed quoted text, a mixed-style run, a protected range and a stale fix. A suggestion
must never become an unrestricted write. [WordCraft](apps/wordcraft.md) owns tracked review and preserved
foreign parts. [DesignCraft](apps/designcraft.md) owns stories, reflow and overset. A cloud grammar service
does not fit this offline contract.

## What the evidence supports

The following counts answer different questions. A task can involve several requirements.
One operation can appear in many tasks. Do not add the rows or infer a compatibility rate.

| Question | Evidence at the end of the review | What remains open |
|---|---|---|
| Can the design recreate the studied product workflows? | [332 distinct cases](apps/README.md#checked-product-workflows) across eleven studies. **72 buildable on paper, 207 with a named loss, 53 blocked.** | The [audit](needs/checks/coverage.md#product-join) checks IDs and grades. Compatibility needs an actual host run. Craft Anything lacks a graded product study. |
| Can an author express specific editor operations? | [1,149 operations](apps/README.md#editor-operations-and-inventory-evidence) across motion, collaborative design, image editing and Office. | Check the public arguments, required authority and observable result. A native command alone cannot establish plugin access. Manual checks were selective. |
| Does the shared API cover the requirements? | [141 requirements](research/api-scope.md#checks-run). 74 covered on paper, 59 with loss, one after core, six unsupported and one outside the kind list. | Generate and type-check the SDK and offers. Test the actual slot, phase and rejection path for every proposed binding. |
| Is every inventory task addressed? | [2,300 individual proposed tests](needs/workflows.md) in 23 lists, including [300 audio tasks](needs/checks/audio-workflows.md). | The [audio study](needs/checks/coverage.md#inventory-join) directly tags 34 and groups 266. Individual test designs do not turn those group references into independent source checks. |
| What has been demonstrated in the apps? | [22 host plans](apps/README.md) and [24 lockfiles across 21 hosts](research/delivery-review.md#host-lock-inventory). **Zero qualified hosts.** | LoopCraft lacks a source check. WordCraft is read-only here. Every target needs [installed evidence](roadmap.md#evidence-required-to-advance). |

### Evidence to use at the first gates

- **Source and build.** Start from the [clean baselines](../redesign/BASELINES.md).
  The [kit](research/kit-audit.md) and [EffectCraft](research/effectcraft-audit.md)
  histories identify mechanisms to recover. The [delivery review](research/delivery-review.md)
  found false positives in the archived pin checker and recovered selected LightCraft and
  PdfCraft UI sources. Verify actual resolution for each consumer.
- **Author and host.** The [Diffusion walkthrough](research/author-workflow.md)
  traces a two-entry package through its manifest, bindings, debugging and upgrade.
  Its inert archives test identity. A real build still has to execute. Use the
  [contract review](research/contract-review.md) and [seven counterexamples](research/final-challenge.md)
  to reject stale suggestions, wrong buffers, interrupted output, stale panel actions,
  incomplete replay, invalid feature sets and mismatched proofs.
- **Safety and recovery.** Exercise the [isolation cases](research/authority-review.md),
  [negative tests](permissions.md#14-negative-relations-required-in-ci) and
  [24 persistence cases](research/persistence-review.md#acceptance-matrix) in the consuming
  apps. A broker can already own an output set before the first file moves. Test revocation
  on both sides of [that handoff](permissions.md#output).
- **Performance and platforms.** The [performance review](research/performance-review.md)
  revisits [pair measurements](../redesign/pair/experiments.md) and [kernel timings](research/engine-perf.md).
  Check equal output before timing [guarded builds](compute.md#comparison-protocol).
  [Platform qualification](research/platform-review.md) is specific to each deployment.
  Browser workers, live audio, native helpers, models and GPU paths need separate proof.
- **Retirement.** An enabled designer or an inert thumbnail cannot reproduce EffectCraft's
  [pre-install preview](research/delivery-review.md#which-old-behavior-needs-a-new-test).
  Keep [cutover](roadmap.md#retirement-and-deferrals) open until each replacement
  demonstrates equivalent behavior and recovery.
