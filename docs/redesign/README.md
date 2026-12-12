# Craft plugin system · design and research

12 December 2026 · Earlier proposal · 22 apps · 23 studies · 2,300 workflow cases

**Use the [current API 4 design](../system/README.md) for decisions and implementation order.**
The advice below applies to this earlier study. Keep the research, pinned baselines and experimental
results as evidence. In particular, the repository, permission and runtime proposals below have changed.

**Build a single Rust SDK and host kit in a dedicated repository, provisionally `craft-plugin-kit`.** Give authors one `.craftplugin` file. Each app advertises typed operations and admits the entries it supports. A glow can work across still images and video. A feedback effect in the same package can require prior frames. The user sees which parts work and what each one can access before enabling anything.

Read the [architecture decision](../decisions/0002-portable-plugin-kit.md) first. The [SDK and file format](SDK.md) define the public proposal. These take precedence over alternatives, draft names, limits and open questions in the research notes. The [implementation plan](DELIVERY.md) spells out the changes and acceptance tests. The kit, adapters and window are designs awaiting implementation.

**Start implementation planning with [one plugin in two editors](pair/README.md).** The second study adds [author APIs](pair/author-api.md), [panel replacement and drawing](pair/panels.md), [specific host changes](pair/README.md#all-22-host-plans), [ordered proofs](pair/queue.md) and [CPU measurements](pair/cost.md). Search the joined implementation map from plugins-home with `cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- plan docs/redesign EC008`. Omit the ID for all 2,300 rows.

## What the host should guarantee

- **Fast computation.** Start with Wasmtime on desktop and a wasmi worker on web. Plan dependencies up front, then process tiles and blocks without host calls. Use host-owned GPU operations. Keep a pinned replay profile for values that must be recomputed. Enable an optional native helper only where containment and resource enforcement pass platform tests.
- **Small permission requests.** Grant an entry access to specific data in a particular app. A writing assistant can suggest edits without receiving write permission. A user-approved replacement goes through the editor's history and collaboration model. Serialize revocation with publication.
- **A consistent experience.** Share the Plugins window, controls, panels, tools and accessibility behavior. Support local file installation and a user-initiated host download through the same verifier. Keep execution disabled until consent. Plugins themselves have no network, shell or raw filesystem access. Marketplace, signing and distribution services remain separate.
- **Recoverable projects.** The app owns editing, scheduling, persistence and undo. Keep opaque versioned state and a faithful fallback when possible. Explain missing output and block incorrect final exports. No document may silently enable code.

## Where to go next

| Question | Read |
|---|---|
| How would someone build and debug a plugin? | [Author examples, manifest, ABI, CLI and permissions](SDK.md) |
| How far can the same package travel? | [Eleven cross-app designs](portability.md) and [contracts, handles and failure cases](contracts.md) |
| What can users install, inspect, disable and recover? | [Plugins window and interaction model](ui.md) and [isolation, grants and native workers](isolation.md) |
| What changes on the render and audio paths? | [Memory, timing, GPU and benchmark design](performance.md) |
| What did the existing kit and past work get right or miss? | [Implementation history](history.md), [PR trail](PR-TRAIL.md), [independent challenge](challenge.md) and [archived refs](BASELINES.md) |
| How do we choose and check implementation work? | [Two detailed plugin walkthroughs and host proofs](DELIVERY.md), [coverage review](coverage.md), [research charter](RUN.md) and [team and proof scheduling](factory.md) |
| What has actually run? | [Two-engine Rust guest experiment](PROBE.md) and the inventory checker below. No in-app, browser, native containment or performance proof has passed as part of this design. |

**First implementation test.** Establish a real app driver that detects a deliberately broken result. Install a local glow in EffectCraft, adjust and animate it, save and reopen it, render, then revoke mid-render. Run the identical package and module in FilmCraft. In parallel with that second host, prove a local suggestion rule in WordCraft, reject stale replacements, and reuse the rule in DesignCraft. A successful filter alone tells us too little about permissions and document edits.

## Browse by app

Each host link opens an engineering study with current code observations, missing operations and proposed acceptance scenarios. Each inventory includes the workflow, proposed API needs, access and source for each row.

| Host study | Reference ecosystem | Inventory | Design pressure |
|---|---|---|---|
| [EffectCraft](apps/effectcraft.md) | After Effects | [100 cases](apps/effectcraft.tsv) | Sapphire builders, parameter sampling and temporal feedback |
| [FilmCraft](apps/filmcraft.md) | Premiere Pro | [100 cases](apps/filmcraft.tsv) | Transitions, trims, ripple edits and multicam |
| [PhotoCraft](apps/photocraft.md) | Photoshop | [100 cases](apps/photocraft.tsv) | Smart filters, masks, brushes and color-managed tiles |
| [VectorCraft](apps/vectorcraft.md) | Illustrator | [100 cases](apps/vectorcraft.tsv) | Interactive precision geometry and live appearance |
| [FigCraft](apps/figcraft.md) | Figma | [100 cases](apps/figcraft.tsv) | Collaborative widgets and typed scene edits |
| [AniCraft](apps/anicraft.md) | Animate | [100 cases](apps/anicraft.tsv) | Symbols, exposures and published playback |
| [LightCraft](apps/lightcraft.md) | Lightroom Classic | [100 cases](apps/lightcraft.tsv) | Catalog edits, RAW stages and XMP batch safety |
| [MaterialCraft](apps/materialcraft.md) | Substance 3D Designer | [100 cases](apps/materialcraft.tsv) | Node scheduling, graph edits and deterministic cooking |
| [TextureCraft](apps/texturecraft.md) | Substance 3D Painter | [100 cases](apps/texturecraft.tsv) | Brush strokes, UDIM seams, baking and export |
| [SoundCraft](apps/soundcraft.md) | Logic Pro | [100 cases](apps/soundcraft.tsv) | Instruments, event deadlines, automation and latency |
| [SoundCraft supplement](apps/soundcraft-protools.md) | Pro Tools | [100 cases](apps/soundcraft-protools.tsv) | Dialogue editing, offline rendering and post-production |
| [LoopCraft](apps/loopcraft.md) | FL Studio | [100 cases](apps/loopcraft.tsv) | Patterns, piano roll, per-note transforms and routing |
| [WordCraft](apps/wordcraft.md) | Microsoft Word | [100 cases](apps/wordcraft.tsv) | Grammarly-style review, citations and tracked edits |
| [DesignCraft](apps/designcraft.md) | InDesign | [100 cases](apps/designcraft.tsv) | Reflow, preflight, data merge and imposition |
| [GridCraft](apps/gridcraft.md) | Excel | [100 cases](apps/gridcraft.tsv) | Formula dependencies, spill behavior and connectors |
| [DeckCraft](apps/deckcraft.md) | PowerPoint | [100 cases](apps/deckcraft.tsv) | Charts, animation triggers and presenter privacy |
| [PdfCraft](apps/pdfcraft.md) | Acrobat | [100 cases](apps/pdfcraft.tsv) | Annotations, accessible reading order and redaction |
| [CADCraft](apps/cadcraft.md) | AutoCAD | [100 cases](apps/cadcraft.tsv) | Object identity, snapping, coordinate frames and plotting |
| [StencilCraft](apps/stencilcraft.md) | Cutting and prepress tools | [100 cases](apps/stencilcraft.tsv) | Nesting, proof sheets and output plans |
| [Craft Anything](apps/craft-anything.md) | Adjacent editor and build tools | [100 cases](apps/craft-anything.tsv) | Scoped project analysis and evidence provenance |
| [SolidCraft¹](apps/solidcraft.md) | Fusion and SOLIDWORKS | [100 cases](apps/solidcraft.tsv) | Parametric rebuilds and persistent geometry references |
| [MailCraft¹](apps/mailcraft.md) | Outlook | [100 cases](apps/mailcraft.tsv) | Drafts, calendars, review and private recipients |
| [NoteCraft¹](apps/notecraft.md) | OneNote | [100 cases](apps/notecraft.tsv) | Ink, notebook edits and offline synchronization |

¹ Community hosts inform the design. Their owners retain control over adoption. [Scope and sources](coverage.md) explain the launcher-based boundary. Some studies inspected different source revisions. Use [the captured baselines](BASELINES.md) for the refreshed forks.

## Interpreting the sample

The primary studies cover 2,200 cases. Those include 965 rows classified as plugins, 92 suites, 234 modules, 165 scripts, 188 integrations, 48 assets, 278 built-ins and 230 adjacent examples. SoundCraft also has a 100-case Pro Tools supplement because its own parity work targets that ecosystem. The supplement adds 100 plugin rows, bringing the combined total to 1,065 rows classified as plugins and 1,715 distinct source URLs across all kinds. The two audio inventories can overlap. The same product can appear in several apps.

Comparable install or revenue data was unavailable across these ecosystems. These are **workflow samples**, with named products, influential suites and technically difficult cases prioritized where evidence allows. IDs identify cases, never popularity. Some listings are historical. A module can be part of a suite. All Craft Anything rows are adjacent examples. A service-dependent workflow may yield only a local proposal or a documented refusal. No product compatibility, feature parity, algorithm quality or licensed assets are implied.

See the [evidence audit](evidence.md) for the primary sample, page checks and corrections. Some references rely on search excerpts or directories. Product names and documented behavior are evidence. The API and access columns are design judgments. The checker verifies data structure and URL syntax, and does no network verification.

## Check or search the inventories

From `plugins-home` with a Rust 2024 toolchain, run the following. The first command reports counts and distinct source strings. An optional case-insensitive search returns complete matching rows. Even a filtered query checks every study first.

```sh
cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- inventory docs/redesign/apps
cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- inventory docs/redesign/apps Sapphire
cargo run --quiet --locked --manifest-path tools/xtask/Cargo.toml -- inventory docs/redesign/apps WC001
cargo test --locked --manifest-path tools/xtask/Cargo.toml --test inventory
```

The TSVs are the source of truth. Preserve IDs during corrections. For new studies add the slug and prefix to the [roster](../../tools/xtask/src/lib.rs), a matching study and table, then update this index and regenerate any workbook exports.
