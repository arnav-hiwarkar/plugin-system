# Building plugins for the Craft suite

**API 4 is a proposal for 22 hosts.** An author should be able to write one Rust package, install the same
file in several apps and know which parts each app can run. The first test is one floating-point effect in
EffectCraft and FilmCraft. A text checker in WordCraft and DesignCraft tests whether the same approach
works for documents, edits and review. No host has passed those tests yet.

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
| Check a real workflow or challenge a coverage claim | [Studies](needs/README.md), [independent checks](needs/checks/README.md) | [Gaps](needs/GAPS.md), [original conflicts](needs/CONTRADICTIONS.md), [current design work](work-plan.md) |

For conflicts use the newest applicable decision, then the system outline, then the chapter that owns the
contract. Resource ceilings come from the limits table. Compute owns its named kernel domains and benchmark
targets. The SDK supplies public spellings. A disagreement between a host operation and the SDK blocks an
author claim until a complete supported call is shown. Examples and study verdicts cannot add permissions,
operations or slots. The older [pair study](../redesign/pair/README.md) remains evidence for fixtures and
source behavior. Use the current design for package syntax, runtime and grants.

## One package from source to screen

1. **Declare entries.** Register each contribution with the `Plugin` builder. Use typed parameters, stable IDs
   and the narrowest access an entry needs. A package may contain code-free assets only. Treat a preset, an
   effect and an editor as separately bindable entries. The editor being unavailable must leave an effect
   usable through generated controls if its own requirements are met.
2. **Build on the author's machine.** `craft-ext` compiles and validates the descriptor. Pack a deterministic
   `.craftplugin` with its generated `plugin.json`. Describe content with a digest. Keep host-specific paths,
   grants, caches and precompiled Wasm out of the package. Declared native libraries are separate
   variants and require a qualified helper and explicit authorization.
3. **Resolve per target.** Every adapter generates `offers/<app>.<target>.json`. Match kind and version, slot,
   extensions, operations, layouts, resource needs and eligible implementations per slot. Record
   why each rejected slot or implementation failed. Recheck dynamic requirements at use. A desktop match gives no browser capability.
4. **Install locally.** The host checks bytes without executing them, stores the package and leaves entries
   off. The Plugins window explains availability, grants and dependencies. Enable each entry separately.
   A pure effect needs no permission sheet. The host owns any future file download and feeds the same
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
first. After EffectCraft, FilmCraft and the custom designer can proceed independently.

**Offline writing assistance.** A `text.checker` receives admitted text and stable anchors. It returns findings
and suggested changes. The host owns presentation, target verification, tracked edits and acceptance. Test a
concurrent insertion, changed quoted text, a mixed-style run, a protected range and a stale fix. A suggestion
must never become an unrestricted write. [WordCraft](apps/wordcraft.md) owns tracked review and preserved
foreign parts. [DesignCraft](apps/designcraft.md) owns stories, reflow and overset. A cloud grammar service
does not fit this offline contract.

## What the evidence supports

- The [contract review](research/contract-review.md) follows the disputed calls through D189.
  It distinguishes permission markers from live grants, submission from file delivery, and
  offer compatibility from [local qualification](adapter.md#61-what-an-app-publishes). The bounded
  checks preserve the product grades below. The [owner defaults](decisions.md#left-for-the-owner)
  remain proposals.
- The [coverage audit](needs/checks/coverage.md) matches 332 product cases to 22 plans.
  Through D182, 72 are buildable on paper, 207 have a named loss and 53 are blocked.
  It [recounts editor operations](needs/checks/coverage.md#operation-recount) separately
  and lists the 266 audio inventory IDs still covered only in groups.
- The [API review](research/api-scope.md) compares two example requests and reviews all
  nine entry shapes. It traces user tasks through all twelve document families.
  Its [recount](research/api-scope.md#checks-run) separates kind requirements, host
  targets, workflow evidence and product verdicts.
- The [Diffusion walkthrough](research/author-workflow.md) follows an effect and its editor
  from Rust and TOML to a complete manifest, per-host bindings, debugging and a placement
  upgrade. Reproduce both archive identities with its inert module. The host tests require
  a real build.
- The [saved data review](research/persistence-review.md) compares archived and current readers,
  backup retention and two different results after a failed folder flush. Use its
  [acceptance matrix](research/persistence-review.md#acceptance-matrix) for old files, upgrades,
  shared undo, handoffs and interrupted writes. Only the isolated probes have run.
- The [platform review](research/platform-review.md) follows one package across desktop, browser
  and mobile deployments. It tests the design against unavailable runtimes, suspended workers,
  offline recovery and retired audio formats. Platform documentation identifies requirements.
  Each shipped host must still demonstrate them.

- The [isolation and consent review](research/authority-review.md) follows a two-page export
  from verified choice through delegation, cancellation, recovery and observation. It pairs
  host scenarios with ten bounded calculations. [Required tests](permissions.md#14-negative-relations-required-in-ci)
  still need observations outside each guest.
- The [inventory](../redesign/README.md) is 2,300 workflow samples, including historical extensions, modules,
  integrations, built-ins and adjacent tools. It cannot establish a popularity ranking or current compatibility.
- The [product assessments](apps/README.md) use a smaller, separately graded sample. The operation censuses
  ask a different question. Can an author construct every argument, identify a target and observe the result
  using the public surface? The [motion recount](needs/checks/motion-recount.md) and
  [worked motion examples](needs/checks/motion-contract.md) show why those distinctions matter.
  The [Figma and FigJam census](needs/figma-ops.md) separates 311 user tasks from the
  [100 FigCraft workflow checks](needs/checks/figcraft-workflows.md). The [design review](needs/checks/design-contract.md)
  records the independent recount, 47 product verdicts and transfer checks. Check the SDK before assuming
  that a native command can be invoked by a plugin. The [photo review](needs/checks/photo-contract.md)
  separates 361 Photoshop operations, 56 product decisions and 200 proposed workflow tests
  for PhotoCraft and LightCraft. The [Office review](needs/checks/office-contract.md)
  distinguishes native trials from workbook edits, formatting-preserving fixes from
  decisions on tracked changes, and linked text from recipient slots. It covers 243
  operations, 20 product cases and 200 proposed tests. The [publishing and local tools review](needs/checks/publishing-contract.md)
  checks six hosts, including shared booklet output, and adds 500 workflow tests. The
  [workflow join](needs/workflows.md) now identifies 2,000 individual checks, 34 direct
  audio tags and 266 grouped audio IDs across all 22 hosts.
- The [performance review](research/performance-review.md) rechecks the [pair probes](../redesign/pair/experiments.md)
  and [kernel study](research/engine-perf.md). It prices transfers, reservations and queue delays.
  Use the [comparison protocol](compute.md#comparison-protocol) to test equal results and resource
  lifetimes before timing guarded builds. No editor has qualified under this protocol.
- The [kit history](research/kit-audit.md) and [EffectCraft history](research/effectcraft-audit.md) explain
  which mechanisms to recover from the archived branches. API 4 starts at the recorded clean baselines.
  A port must demonstrate the original behavior and pass the new host proofs before retirement.
