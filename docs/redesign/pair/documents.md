# Beyond the effects pair · documents, data, geometry and local actions

Start **WordCraft suggestions** alongside FilmCraft after EffectCraft passes [E8](queue.md). Use the [SDK example](../SDK.md) unchanged across WordCraft and DesignCraft. The other nine hosts each get a small first operation, a falsifiable test and a boundary for later work. Treat every row as a design input, including cases whose full behavior remains unavailable.

## Allocation by dependency

| Start when | First consumer → second | Reuse from EffectCraft → FilmCraft and the smallest addition to prove |
|---|---|---|
| E8 includes revocation mid-job | WordCraft → [DesignCraft](../apps/designcraft.md) | Replace a tile's source lease with a lease on committed visible text. Keep per-entry grants, supersession, host UI and generation checks. Add `text.dirty@1.0` and `text.findings@1.0`. The host turns an accepted alternative into its own edit. |
| Both text adapters reject stale results | NoteCraft → MailCraft | Reuse findings with a projection that can shrink while the underlying bytes stay unchanged. Test locking a section and changing compose identity. Clear pending UI, derived indices and all old cursors. |
| The pair can page bounded inputs and cancel work | GridCraft → DeckCraft | Replace sample layout with column ID, value type, unit or date system, explicit empty/error values, stable row key and source revision. Refresh one imported table into a chart without granting a live link. WordCraft merge and SolidCraft parts lists can follow. |
| The pair can reserve output slots, stage privately and reconcile interrupted publication | PdfCraft → Craft Anything | Bind evidence to exact input and candidate digests, check version, scope and verdict including incomplete. Host policy decides release. Compare a verified PDF copy with a generated project artifact. A plugin's own claim cannot authorize either. |
| Pointer previews and coordinate mappings survive the pair's undo and cancellation tests | CADCraft → StencilCraft | Attach unit, source frame, transform, permitted error and revision to planar paths and picks. Test mirrored curves and cancellation. The host owns snaps and geometric validity. |
| Planar placement and staged publication pass independently | StencilCraft → SolidCraft | Exchange an ordered list of part IDs, quantities, material constraints, transforms and explicit unplaced items. Compare identical planar outlines. Keep exact solids, machining decisions and all device control outside this contract. |

Give text the first available implementation and review pair. Schedule later work as producers and independent verifiers become free. Share one interactive proof slot with the effects team. Keep proposals local until two actual hosts pass the same fixture from one installed module. Re-run the effects pair on any common boundary change. See [ADR 0002](../../decisions/0002-portable-plugin-kit.md) and [delivery gates](../DELIVERY.md). Proofs use Wasmtime on desktop, wasmi in a browser worker where offered and pinned wasmi for replay. No guest network, unqualified native fallback or marketplace.

## Reading the work packages

Each table begins with the first deliverable. Later rows describe expansion or explicit limits. Each test gives a positive observation and a refusal or failure injection. Capture the host-visible result, history delta and any output receipt. On a refused edit or publish, compare the original document and destination, including absence of an extra undo entry. For a successful undoable edit, also undo, redo, disable the plugin and reopen. Measure the first and incremental run against a built-in equivalent where available. Record projected bytes, peak retained bytes, cancelled work and host input latency. Reject a one-paragraph refresh that serializes the book, a single-cell refresh that scans the workbook without a dependency, or a show overlay that runs guest code on the display thread.

Method · Reviewed the ten linked reports and all 1,000 TSV rows at plugins-home `c3437947312d5ae13837ce10f7590c4c69a64649`. Grouping follows the host operation needed, independent of product labels. Short revisions below identify the reports’ snapshots. Confirmed local EffectCraft `c365cc90aa69966e73eee78e0e95263078dd5b40`, FilmCraft `05825bc05f5a007b2925fc7d830aa86eacabacdc`, WordCraft and DesignCraft refs. Checked the named integration symbols against local source in the adjacent main workspace. Seven of the ten app revisions matched the reports. CADCraft `3a0d1da22ca2`, SolidCraft `0e0826f7b78c` and MailCraft `14cad0f656b3` differed. The cited symbols remained present. MailCraft's session file changed, so repeat the compose and account-switch tests on the integration revision. WordCraft is read-only. Establish authorized writable targets and recheck the named seams before landing adapters. The linked public references motivate additional fixtures. Preserve the original studies’ evidence limits, especially the unchecked Craft Anything leads and adjacent workflows in StencilCraft. They do not establish compatibility, popularity, or successful app execution.

## WordCraft

[WordCraft study](../apps/wordcraft.md) · [inventory](../apps/wordcraft.tsv) · `286aa1442625`

Feed `proof_runs` in `crates/layout/src/para/proof.rs` through a story-local projection using `StoryRef` and `Pos` in `crates/doc/src/position.rs`. Treat `ProofRun::skip` as a break in the stream. Pin legal boundaries across adjacent authorized runs before slicing. [Unicode segmentation, GB11](https://www.unicode.org/reports/tr29/#GB11) makes splitting an emoji sequence at a page edge a useful failure case.

1. Install both example entries. Enable only the observer for a selected paragraph. Deliver “the the” across a paging seam with admitted context. The second word owns the finding, so exactly one must appear. At an authorization edge omit context and emit no cross-edge finding. Never inspect preedit text.
2. Offer deletion of the space and second word. Compare the exact expected span, story, protection, current grant and tracking mode under `Session::run` in `crates/engine/src/session/run.rs`. Accept once, preserve adjacent styles, and undo separately from typing. Reopen with tracking enabled and inspect the native change. No background acceptance.
3. Replay identical module bytes in DesignCraft `3352c3c78dcb` across two linked frames of one story. Use `ComposedStory` in `crates/compose/src/lib.rs` for visible ranges. Stage before `Session::execute` in `crates/engine/src/lib.rs`, whose failed commands may retain edits. Force failure on the second range and compare history as well as text. Exclude overset text outside the grant.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| WC001–WC015, WC018, WC020, WC053–WC054 | Proofing, dictionaries, repeated terms and batched fixes. Keep a personal lexicon separately scoped. | Jump to one occurrence in a table cell. Reject an identical offset in a header or a protected field. |
| WC016–WC017, WC019, WC061–WC074, WC092–WC093 | Structured fragments, styles, sections, bilingual segments and equations. Preserve dependencies and show pagination changes. | Insert a styled pair and remap numbering. Reject a dangling style or split control. |
| WC021–WC034, WC036 | Source and authority records, locators, field updates and evidence. | Refresh one citation cluster. Refuse an ambiguous source or stale page map. |
| WC037–WC041, WC043–WC050, WC060 | Native revision, role, comparison and thread actions. Defer shared writes until conflict handling passes. | Diff two chosen versions. Revoke review rights before applying the diff. |
| WC035, WC042, WC051–WC052, WC055–WC059, WC075–WC077 | Convert, scrub, merge and stage selected copies with independent receipts and local handoff. | Verify a clean copy. Block release if hidden parts remain or a bound table changed. |
| WC078–WC082, WC085–WC091, WC100 | Versioned objects with previews and semantic export streams. | Reopen an object without its module. Reject a format that would silently discard required structure. |
| WC083–WC084, WC094–WC099 | Accessibility checks, speech and view controls through host services. | Navigate a spoken sentence. On edit stop playback and discard its old caret target. |

## NoteCraft

[NoteCraft study](../apps/notecraft.md) · [inventory](../apps/notecraft.tsv) · `ca0ba582abab`

Reuse the text observer and bind every result to notebook, page, paragraph and backing-file identity. Resolve links within authorized roots using `resolve_in` in `crates/store/src/links.rs`, update paragraph anchors with `Anchors::follow` in `crates/model/src/anchors.rs` and commit through `save_body_checked` in `crates/store/src/page.rs`. [InkML trace fragments and time channels](https://www.w3.org/TR/InkML/) motivate retaining stroke continuity separately from timing availability.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| NC002–NC003, NC020, NC023, NC030, NC049–NC050, NC053, NC056–NC057, NC059–NC060, NC065–NC068, NC071, NC096, NC099 | Page text, styling, selections and snippets with format-specific loss checks. | Accept one replacement and preserve marks. External rewrite or section lock cancels acceptance and removes cached excerpts. |
| NC006–NC010, NC015–NC016, NC021, NC024–NC025, NC029, NC055, NC058, NC061, NC069–NC070, NC072–NC074, NC080, NC094–NC095, NC097, NC100 | Navigation, task and tag queries, backlinks and generated outlines. | Follow an ID after move. Reject ambiguous copied IDs and paired writes without a two-page commit. |
| NC001, NC004–NC005, NC012, NC027–NC028, NC032, NC042, NC044, NC062–NC063, NC081–NC084, NC087–NC089, NC098 | Tree operations, scheduled local jobs, backup and restore manifests. | Copy a subtree and remap links. Stop at a changed root and show per-item outcomes. |
| NC011, NC013–NC014, NC017–NC019, NC026, NC031, NC041, NC043, NC045, NC052, NC054, NC064, NC090–NC093 | Capture and reference data, typed tables and calculations. | Transpose a supported grid. Reject cyclic references or cells whose attachments would disappear. |
| NC022, NC033–NC040, NC046–NC048, NC051, NC075–NC079, NC085–NC086 | Attachment leases, page geometry, ink, media replay and export. | Join a split stroke once. With missing timestamps allow static display and refuse synchronized playback. |

## MailCraft

[MailCraft study](../apps/mailcraft.md) · [inventory](../apps/mailcraft.tsv) · `81be7e70b928`

Project only selected compose fields from `Compose` in `crates/engine/src/session.rs`. Preserve the restrictions of `classify` in `crates/engine/src/agent.rs` and keep `send_now` in `crates/engine/src/cmd/compose.rs` unreachable. [Calendar recurrence identity](https://www.rfc-editor.org/rfc/rfc5545.html#section-3.8.4.4) uses the original instance time even after rescheduling.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| MA052–MA064, MA078, MA086, MA096 | Draft suggestions, translations and signatures. Separate message, quote and recipient grants. | Accept a body change and undo. Switch accounts mid-review and invalidate it. Place unique canaries in Bcc and quoted text and check neither reaches a body-only guest. |
| MA001–MA010, MA016–MA021, MA034–MA044, MA097–MA098 | Local record links, aggregate views, task and flag proposals. | Create a reviewed task from headers. Deny body and original-message access from the same token. |
| MA022–MA032, MA082 | Calendar views, holds, imported invites and event proposals. No provider calls. | Move one recurring event twice with one identity. Reject stale series versions and implicit invite replies. |
| MA011–MA015, MA033, MA075–MA077, MA080–MA081, MA083–MA085, MA087–MA088, MA091, MA100 | Rule dry runs, warning lists, batch drafts and schedule suggestions. Keep delivery, scheduling activation and account policy in trusted UI. | Prepare two drafts. Reject queued sending from any nested action and retain host warnings after a guest timeout. |
| MA045–MA051, MA079, MA094–MA095 | Attachment replacement, print snapshots, archive streams and staged files. | Preview a picked replacement and preserve the original until acceptance. Deny an unpicked sibling. |
| MA065–MA074, MA089–MA090, MA092–MA093, MA099 | Inert report preparation, junk findings and status display. Keep cryptography, keys and transport host-only. | Show a local warning. Refuse an embedded fetch, destination override, unsubscribe request or forged trust banner. |

## GridCraft

[GridCraft study](../apps/gridcraft.md) · [inventory](../apps/gridcraft.tsv) · `a13d6261ae65`

Pass resolved values into bounded computations and send results back through `Calc` in `crates/calc/src/recalc.rs`. Resolve functions beside `Evaluator::builtin` in `crates/calc/src/eval/call.rs` with explicit precedence for existing names. [Spreadsheet date systems](https://support.microsoft.com/en-us/excel/date-systems-in-excel) differ by 1,462 days for the same modern date. Preserve the source convention in every exported table.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| GC001, GC003–GC004, GC011, GC013–GC014, GC017, GC021, GC031, GC033, GC037 | Profile selected rows and publish a typed report with source revision. Extend to local snapshot refresh and pivots. | Compare dates across two epoch conventions. Reject duplicate row keys or a stale destination. |
| GC007, GC012, GC024–GC025, GC032, GC034, GC062–GC064 | Declare deterministic functions, precedents, array extents and seeds. No arbitrary interpreter bridge. | Change a precedent and recalculate a spill. An occupied cell survives collision. A cyclic read stops with a visible error. |
| GC002, GC019, GC022–GC023, GC026–GC029 | Trial calculation on a fork with iteration and memory limits. Require review before adopting a solution. | Reproduce a seeded run. Cancel before adoption and compare the original workbook. |
| GC010, GC018, GC020, GC030, GC035–GC036, GC038, GC089–GC094, GC097, GC100 | Charts, diagrams, local maps and snapshot links with static fallbacks. | Refresh keyed series after a sort. Refuse unresolved links and remote geocoding. |
| GC039–GC060, GC098–GC099 | Offline data snapshots, stale indicators and proposed write-back diffs only. | Load a dated cache. Late results for an earlier query cannot overwrite a newer selection or claim remote success. |
| GC008–GC009, GC015–GC016, GC061, GC065–GC077, GC079, GC085 | Typed macro steps, formula editing, range actions and panels. Preserve file-origin trust. | Undo a multi-step change once. Reject a pasted privileged step and global window replacement. |
| GC005–GC006, GC078, GC080–GC084, GC086–GC088, GC095–GC096 | Dependency audits, comparison and anchored evidence. Opaque foreign code stays inert. | Trace a changed formula. Mark an unreadable calculation unknown and block its execution. |

## DeckCraft

[DeckCraft study](../apps/deckcraft.md) · [inventory](../apps/deckcraft.tsv) · `720c81d951b5`

Bind GridCraft rows to stable series and apply through `Session::edit` in `crates/engine/src/lib.rs` under a guarded command. For shows, isolate `Snapshot` in `crates/ui-egui/src/presenter.rs` from public frame resources. [Hidden slides can be shown deliberately](https://support.microsoft.com/en-us/powerpoint/hide-or-show-a-slide). Model hidden status separately from permission to reveal.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| DK041–DK061, DK063–DK065, DK077–DK078 | Import keyed tables, native marks and diagram objects. Relink only after checking fingerprints. | Sort source rows and preserve each series label and date. Reject duplicate keys before updating any slide. |
| DK001–DK020 | Grouped shape tools, property locks, language-aware edits and accessibility checks. | Resize a nested group in slide space. Reject a locked child without changing siblings. |
| DK021–DK040 | Library import and editable templates through `reuse` in `crates/engine/src/cmd/reuse.rs`. | Remap a master and connectors once. Refuse a replaced source or external image fetch. |
| DK062, DK066–DK076, DK079–DK080 | Slot expansion, agenda edits and reviewed artifact generation. | Regenerate an agenda after reorder. Reject an unresolved required slot before publication. |
| DK081–DK091, DK096, DK099–DK100 | Audience-safe interactions, reveal state and cached overlays keyed by show and visit. | Advance, return and replay the transition. Reject an old vote result, hidden-slide jump or private note in audience output. |
| DK092–DK095, DK097–DK098 | Host display routing, capture requests and per-session acknowledgements. | Resync a missed frame delta. Deny use of another show's camera or routing grant. |

## PdfCraft

[PdfCraft study](../apps/pdfcraft.md) · [inventory](../apps/pdfcraft.tsv) · `4ba163843b92`

Project page coordinates into findings. Host-only release uses `save_full_bytes` in `crates/engine/src/session/save.rs` and `Verdict` in `crates/redact/src/verify/mod.rs` against the staged bytes. [Decorative artifacts](https://www.w3.org/WAI/WCAG21/Techniques/pdf/PDF4) can sit outside assistive reading order. Include one in the cleanup fixture so a text-tree-only scan cannot pass.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| PD005, PD015, PD032–PD033, PD074, PD088–PD089 | Mark, preview, rewrite and independently verify a copy. Record verifier coverage and output digest. | Remove marked content and verify the reopened copy. With an overlay, retained artifact canary, changed bytes or incomplete verdict withhold release. |
| PD001, PD004, PD009–PD014, PD016–PD017, PD019–PD021, PD024, PD026–PD027, PD029–PD030, PD034, PD045, PD051, PD066–PD068, PD070, PD096 | Page transforms, outlines, structured searches, annotations and inspector actions. | Rotate and crop a linked page. Reject a stale target or disallowed flattening. |
| PD002–PD003, PD006, PD008, PD018, PD022, PD038, PD053–PD054, PD056–PD057, PD061–PD062, PD071–PD073, PD087, PD097–PD098 | Local conversion, merges, stamp sequences and repair recipes. Reserve each output separately. | Recover a partial batch from receipts. Prevent duplicate stamps after lost acknowledgement. |
| PD023, PD028, PD031, PD039, PD052, PD055, PD058–PD060, PD063–PD064, PD076, PD078–PD083, PD090–PD091, PD095 | Preflight profiles, tags, reading order and semantic generation. Keep human checkpoints visible. | Repair reading order and retain decorative status. Refuse a conformance claim based only on metadata. |
| PD035–PD037, PD040–PD044, PD046–PD050, PD069, PD077, PD085–PD086, PD094 | Sheet proofs, color channels, marks, traps and imposition. | Check front and back alignment. Reject missing profile or incompatible page boxes. |
| PD084, PD099 | Region tiles for OCR and confidence review. | Place text on a rotated scan. Reject results after region movement. |
| PD007, PD025, PD065, PD075, PD092–PD093, PD100 | Status projections for trust, encryption and signatures. Host retains prompts, secrets and signing. | Display the signed revision. Refuse reuse of approval after bytes change or execution of embedded actions. |

## Craft Anything

[Craft Anything study](../apps/craft-anything.md) · [inventory](../apps/craft-anything.tsv) · `46ed8278a5bf`

Carry caller and evidence identity through `Engine::call_inner` in `crates/engine/src/lib.rs` and `Session::record` in `crates/engine/src/session.rs`. Replace the competing paths in `crates/engine/src/{plugins,wasm_plugins}.rs` after behavior tests. [Provenance distinguishes quotation from derivation](https://www.w3.org/TR/prov-dm/). Preserve that distinction when an external report is cited twice.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| CA063–CA079, CA081–CA085 | Port the existing count and document checks as local fixtures. Import bounded traces, accessibility observations and results with evidence references. | Resolve a finding to exact source bytes. Two quotes of one report remain one source. Reject embedded tool requests and a result from a different revision. |
| CA001–CA008, CA017–CA019, CA023–CA026, CA030, CA032, CA049, CA055 | Format, validate and preview single-file semantic edits. | Apply a grouped fix once. Reject overlapping ranges or a schema requesting external references. |
| CA009–CA016, CA037–CA048, CA050–CA051, CA053–CA054, CA056 | Symbol and language projections, decorations and workspace navigation. | Map a template span back to its parent. Refuse ambiguous reverse maps and cross-root rename without atomic commit. |
| CA020–CA022, CA027–CA029, CA031, CA033–CA036, CA052, CA057–CA062, CA080 | History, sanitized previews, data exploration and bounded graphs. | Preview a selected revision with keyboard navigation. Deny script execution and attachment access outside scope. |
| CA086–CA095 | Scaffold from local schemas, versioned templates and token graphs. | Generate a deterministic file set. Reject alias cycles or collisions before publishing any file. |
| CA096–CA100 | Typed graph and geometry proposals, replayable recipes and cancellable batches. | Replay a reviewed transform on fixed inputs. A nested step cannot gain shell, inbound automation or external transport rights. |

## CADCraft

[CADCraft study](../apps/cadcraft.md) · [inventory](../apps/cadcraft.tsv) · `47d9d01f98f5`

Map the pair's preview reducer to `Interactive` in `crates/engine/src/prompt.rs`. Resolve picks before `Session::execute` in `crates/engine/src/session/execute.rs`. [Block insertion scale](https://help.autodesk.com/cloudhelp/2025/ENU/AutoCAD-Core/files/GUID-6C46049D-8636-442D-8BAC-CF4FD515FDC0.htm) combines unit conventions and placement factors. Record the unit conversion separately from the user's transform.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| CC009–CC013, CC015, CC020–CC021, CC024, CC040, CC043, CC050, CC057, CC067, CC074, CC078–CC079, CC098–CC099 | Pick, preview and place planar assets. Extend to curve edits, command sets, patterns and text. | Insert an inch-wide block at double scale and measure 50.8 mm. Refuse unknown unit policy or a pick from another drawing. |
| CC014, CC016, CC022, CC026, CC032, CC042, CC051, CC058–CC060, CC065, CC068–CC070, CC075–CC076, CC089, CC095 | Handle-keyed data, text conversion, schedules, symbol libraries and purge previews. | Round-trip attributes across two drawings with equal local handles. Reject a purge with live references. |
| CC018–CC019, CC023, CC037–CC038, CC044, CC052–CC056, CC062–CC063 | Associative entities, constraints, command observations and change tracking. Enforce locks centrally. | Move a curve and regenerate its label in one undo step. Refuse circular propagation and observer writes. |
| CC017, CC025, CC027–CC031, CC033–CC035, CC045–CC049, CC061, CC064, CC066, CC094, CC096–CC097 | Dependency-aware import, typed replay, per-file processing and plot staging. | Rebind a picked reference and publish one sheet. Reject unapproved autoload, scripts and device access. |
| CC005, CC007, CC039, CC041, CC071–CC073, CC082–CC084, CC093 | Offline spatial records, raster regions, survey frames and topology checks. | Align a georeferenced tile. Reject mismatched frames or missing coordinate transforms. |
| CC001–CC004, CC006, CC008, CC036, CC077, CC080–CC081, CC085–CC088, CC100 | Parametric entities, connectivity and proxy persistence using `EntityKind` in `crates/doc/src/entity.rs`. | Reopen with cached geometry and opaque payload. Refuse cross-format export if required state cannot survive. |
| CC090–CC092 | Page point sets by region and level of detail. Hold native processing for containment proof. | Fit a plane to selected samples. Reject excess residency and stale snaps after eviction. |

## StencilCraft

[StencilCraft study](../apps/stencilcraft.md) · [inventory](../apps/stencilcraft.tsv) · `de655a65dd66`

Convert shared planar inputs to document IDs at `Engine::run` in `crates/engine/src/lib.rs`. Check proposed placements with `layout_mats` in `crates/layout/src/mats.rs`. Keep the guest outside `build_job` in `crates/layout/src/job.rs`. [SVG distance calibration](https://www.w3.org/TR/SVG/paths.html) can change stroke appearance without changing physical geometry.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| ST042, ST044–ST046, ST058, ST064–ST067, ST080–ST081, ST086, ST099 | Nest immutable parts with exclusions, quantities, allowable rotations and an unplaced list. | Reconcile requested quantity against placed and unplaced totals. Reject an overlap, omitted part or change after review. |
| ST001, ST003–ST005, ST008, ST010–ST014, ST049–ST050, ST052, ST054, ST057, ST059, ST061–ST063, ST070, ST072–ST073, ST078, ST094, ST097 | Role-aware marks, repeated artwork, proof overlays, tiles and grouping. | Move linked print and contour layers together. Reject print-only marks in production geometry. |
| ST006, ST015–ST017, ST023–ST024, ST068–ST069, ST084–ST085 | Fold adjacency, panel builders and derived mesh proofs. | Fold matched edges in preview. Reject conflicting face orientation or broken seam IDs. |
| ST018–ST020, ST025–ST037, ST040–ST041, ST043, ST087–ST088, ST090–ST093, ST095–ST096 | Gesture editing, topology, offsets and interval proposals with explicit provenance. | Apply one drag and preserve holes. Cancel a gesture without history and reject stale interval IDs. |
| ST038–ST039, ST053, ST077, ST089, ST100 | Image crops, tracing and print-only tiles. | Trace an approved region. Reject reads beyond the crop or automatic promotion into an output role. |
| ST002, ST007, ST009, ST021–ST022, ST047–ST048, ST051, ST055–ST056, ST060, ST071, ST074–ST076, ST079, ST082–ST083, ST098 | Import, normalize and stage paired sheet artifacts with shared identifiers. No guest transmission. | Vary path calibration while keeping physical bounds constant. Withhold paired completion on a missing sheet or mismatched marks. |

## SolidCraft

[SolidCraft study](../apps/solidcraft.md) · [inventory](../apps/solidcraft.tsv) · `3c7e5fd00a85`

Carry the entry lease through `Session::compute_commands`, `ComputedCommands::is_current` and `Session::accept_computed` in `crates/engine/src/lib.rs`. Replace the existing `SolidCraftHost::run_command` route in `crates/engine/src/plugin.rs` with typed operations. [Assembly rollup rules](https://help.autodesk.com/cloudhelp/2025/ENU/Inventor-Help/files/GUID-A0A95805-CBF6-4524-8314-4AC8B53C19CF.htm) show why a hidden intermediate assembly may still multiply its children's quantities.

| Rows | Implementation and limits | Acceptance and refusal |
|---|---|---|
| SO003–SO007, SO027, SO037, SO045, SO049, SO060, SO065–SO066, SO078–SO079, SO083, SO097–SO098 | Produce a keyed parts list by occurrence and configuration. Pass approved planar stock to the placement fixture. | Two promoted groups of three yield six parts. Block a stale configuration or accidental deduplication by definition. |
| SO001–SO002, SO016–SO019, SO021–SO026, SO039–SO041, SO047–SO048, SO095, SO099 | Parameters, picks, catalogs and editable features. Resolve references with `resolve_placed` in `crates/doc/src/project.rs`. | Rebuild a feature and undo it. Reject ambiguous topology and a newly failing feature in scratch execution. |
| SO008, SO020, SO046, SO051–SO053, SO061, SO080–SO082, SO093–SO094 | Variant generation, dependency jobs and configuration-specific outputs. | Clone a configuration and remap references. Reject cycles or colliding target names. |
| SO009–SO015, SO042–SO044, SO062, SO075, SO084, SO100 | Stream exact shapes, curves, meshes and exchange records with fidelity reports. | Export a planar profile in the selected frame. Reject a mesh-only substitute for required exact geometry. |
| SO028–SO036, SO038, SO054–SO058, SO063–SO064, SO076 | Assembly, route and setup proposals with source links. Keep physical execution unavailable. | Review an ordered setup and its source IDs. Reject a changed fixture or direct equipment request. |
| SO050, SO059, SO067–SO074, SO077 | Inspection, scan alignment, solver jobs and revision-linked overlays. | Fit a bounded sample and report residuals. Refuse an old frame or omitted tolerance. |
| SO085–SO092, SO096 | Drawing views, labels and projection-aware annotations. | Recompute labels for a moved view. Reject ambiguous projected edges and stale list keys. |
