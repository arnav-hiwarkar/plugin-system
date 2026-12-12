# Office and note plugins

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

## 1 Summary

- Nothing in the design is built. A verdict assesses the written contract and the stated app offer.
- 36 teardowns cover Word (10), Excel (10), Outlook (6) and notes (10). The named minima exceed the 25–30 target.
- 5 Buildable, 19 Buildable with a named loss, 12 Blocked.
- The five TSVs contain 500 workflow cases. 24 supply teardown examples and the remaining 476 are classified below.
- With the current gate, no guest can send document data to a network endpoint, including over a native helper.
- The drafted network phase permits one reviewed request to a fixed operation. Streams need a new contract.
- Checker fixes are proposals. The host checks exact evidence and applies accepted fixes as one undoable edit.
- Live citations keep identity and formatted text. Cells keep formula bindings and typed result states.
- Notes need an admitted metadata index, stable source anchors and an interpreter boundary for user code.
- The 16 gaps below include product decisions and missing typed host contracts. Section 8 names five local proofs.

## 2 Inventory check

The Word, Grid and Mail inventories cover the broad commercial classes. NoteCraft is primarily OneNote and
Onetastic. Craft Anything is primarily VS Code, browser evidence and developer tooling. Neither represents use
of an Obsidian vault or a Notion database. Craft Anything's plan describes a workbench with a read-only source
viewer. Its name alone supplies no note editor, canvas, indexed blocks or remote workspace.

Microsoft Marketplace listings establish availability for LanguageTool and Calendly. Desktop toolbars,
first-party features and institution-licensed feeds also matter. Kutools and ASAP publish large
feature catalogues, while university libraries document Bloomberg Excel access and Mendeley workflows. The
Obsidian directory showed 6.3 million downloads for Templater, 5.4 million for Dataview and 4.7 million for
Tasks when read. User reports also mention Excalidraw. The download totals can include updates and differ by
fork. Licensed seats, revenue and active installs lack comparable public figures.
[Templater listing](#s93) [Dataview listing](#s94) [Tasks listing](#s95)
[Marketplace](#s03) [Calendly listing](#s28) [Kutools](#s15) [ASAP](#s16) [Bloomberg institutional guide](#s20)
[Obsidian directory](#s35) [Community usage thread](#s36)

| Inventory | Add or split | Evidence |
|---|---|---|
| Word, WC001–WC100 | HotDocs interactive assembly, ChemType as the chemistry workflow of WC092, and a Copilot Word row showing file grounding separately from WC016 | [HotDocs](#s09) [Wiris](#s07) [Copilot for Word](#s12) |
| Excel, GC001–GC100 | Keep GC003 but split SQL/folding and cross-source privacy from local folder refresh. Split GC064 into synchronous, asynchronous, volatile and publisher-fed functions. Split Bloomberg real-time quotes from historical and bulk requests | [SQL Server](#s21) [Query folding](#s22) [PyXLL](#s25) [Bloomberg institutional guide](#s20) |
| Outlook, MA001–MA100 | Add modern event-based Send policy and retain Virtru as a user-started workflow. Split MA015 into local personalization, campaign dispatch and recipient tracking | [Microsoft migration guidance](#s49) [Mailmeteor](#s30) [Virtru](#s31) |
| Notes, NC001–NC100 and CA001–CA100 | Add all ten teardown workflows. Add separate rows for native Bases, shared Notion databases/views, Sync/Publish and theme tokens vs CSS. Keep NC031 OneNote capture and CA033–CA035 diagrams as adjacent comparisons | [Obsidian directory](#s35) [Bases](#s47) [Sync](#s48) [Notion views](#s85) [Notion clipper](#s51) [Notion AI](#s52) [Publish](#s86) [CSS](#s92) |

**Lifecycle and overlap.** The retired or retiring Grammarly Office add-in is a distinct entry point from the
desktop integration in WC001. Keep WC001 and tag the older Office surface historical. GC018 is retired and should
remain an adjacent format/history example. For MA025, prefer the modern Outlook web add-in as the representative
surface. Keep the legacy path separately labelled until GoTo's product-specific support status is confirmed.
Similarly, NC031 is still documented by Microsoft and should stay. For Kanban, track the current directory listing
and archived maintainer history separately, and inventory the native Bases Kanban view independently.
[Grammarly migration](#s01) [Visio Data Visualizer](#s50) [Outlook migration](#s49) [OneNote clipper](#s53)
[Kanban listing](#s41) [Kanban maintenance history](#s54) [Bases Kanban](#s47)

## 3 Teardowns

**Reading the build sheets.** Entry names include their version when shown as a full kind. App levels use
[spine §13](../00-spine.md#13-adapter-levels), and an explicit offer wins over a level label. Kernel means
bounded guest CPU logic. Some entries use ordinary Session code and native *host* operations. Neither is
third-party Native or a render Graph/Shader. [Compute §§7–9](../compute.md#7-cpu-kernels-and-simulation)
and [kinds §§2–3](../kinds.md#2-the-catalogue) define these lanes. Each design request below is scoped to its
declared entry, fields, lifetime and operation. A product's observed requests are described separately from any
authority the proposed entry can obtain.

**Shared outbound rule.** [Permissions §§2, 4, 8–9](../permissions.md#9-network-local-services-and-devices)
and decisions [O1 and D30](../decisions.md) govern every sheet. Initial `network` requests fail before
lookup. After the broker, standing permission alone does not send anything. Review binds exact data,
versioned fixed HTTPS operation, destination, account and generation to one use. A new account, retry or
changed data needs new review. The host holds credentials and rechecks on transport and publication.
An already dispatched write can have possible delivery after disconnect. Keep its receipt and reconcile.
A draft, cell, response, hyperlink, script or incoming note can never authorize egress, and native export,
host sign-in and app-owned sync do not extend a guest grant.

### W1 · Grammarly for Windows and Mac (WC001)
#### Anatomy

1. Enable the desktop integration and open an editable Word document. Type or revise a passage.
2. Inspect range marks and the suggestion card. Accept a correction or dismiss it. Ask for a rewrite separately.
3. Save ordinary document edits. Losing the service or desktop integration leaves the document and applied text.
   The current desktop path replaces the legacy Word-specific add-in. [Migration](#s01) [Offline help](#s02)

#### Needs

- The integrated editable text is input to server-side suggestions while writing. Internet is required for the
  branded checker. Account or plan affects features. Exact paragraph or document payload and batching cadence
  are unpublished in the cited material. A rewrite is a separate feature. No vendor keystroke SLO is established.
  [Offline help](#s02) [Grammarly privacy](#s04)
- Our local driver needs zero synchronous calls in typing and paint, committed paragraphs only, cancellation
  on revision/IME changes, visible first and no stale card. WordCraft §4 proposes 150 ms debounce and 50 ms
  foreground work, about 200 ms before queuing/painting overhead. Inline completion has a separate 150 ms
  first-token ceiling. These are design targets. No claim that vendor traffic is per keystroke.

#### Build sheet

- L2 `text.checker@1` and optional `text.completion@1` with `inline@1`, plus a Review `ui.panel@1`.
  Kernel rules or optional host inference with `inference@1` and `asset.model@1`.
- `document.read` only admitted projected windows, `document.propose` for proposed text changes, never edit
  authority for checker fixes. Keep dictionaries private or use `asset.dictionary@1`. No marks in saved files.
  [Kinds §2.6](../kinds.md#26-providers) [WordCraft §4](../apps/wordcraft.md#4-evaluation-integration)
  [Document API §6](../document-api.md#6-propose-a-fix)
  [UI §14.6](../ui.md#146-a-suggestions-side-panel-with-inline-cards)

#### Verdict

**Blocked.** Branded suggestions need G-OFN-01. Live cloud checking also needs G-OFN-03 and O1. Local house-style
rules can ship independently. A manual cloud submission cannot promise the original typing cadence.

### W2 · LanguageTool for Microsoft Word (WC003)
#### Anatomy

1. Install the Word add-in, open its proofing pane and ask it to check writing in a supported language.
2. Inspect individual spelling, style and grammar findings, then accept corrections in Word.
3. The corrections save as text. The public local-server instructions cover a separately installed rule engine
   and browser configuration. [Word install and listing](#s03) [Local server docs](#s05)

#### Needs

- Hosted checking needs editable text and language context sent to LanguageTool for proofing. A cloud request
  needs connectivity, and premium features depend on plan. Exact Word payload width, automatic cadence and
  tenant retention terms are unverified. Local basic rules can work with locally installed resources.
  [Privacy](#s06) [Local server docs](#s05)
- Rules need sentence context across punctuation, stable byte-to-range mapping, and a language-tagged dictionary.
  Detailed premium style and paraphrase parity with the local engine is unverified.

#### Build sheet

- L2 `text.checker@1` and optional Review `ui.panel@1`, Kernel for a reimplemented local rule bundle or
  host inference only when offered. `document.read` bounded windows and `document.propose` mapped fixes.
- Privately store rule preferences and user dictionary. Decline protected text and discard stale fixes. Branded
  remote checks require `network`. An existing local server would need separate `local-service` approval with
  operations pinned to that service. [WordCraft §4](../apps/wordcraft.md#text-input-and-scheduling)
  [Kinds §2.6](../kinds.md#26-providers) [Permissions §§2, 9](../permissions.md#local-services-and-devices)

#### Verdict

**Buildable with a named loss.** Reimplement local basic rules. Hosted premium behavior and existing service
connections remain unavailable in core (G-OFN-01, G-OFN-16). The local-server guide covers the browser integration.

### W3 · Zotero Word Plugin (WC021)
#### Anatomy

1. Select a style from document preferences. Open Add/Edit Citation, search the library, choose items and add
   locators, suffixes or prefixes. Insert the bibliography from the same ribbon.
2. Edit a cluster through its field, or refresh after library edits. Reformat the citation sequence and
   bibliography together. Unlinking leaves formatted text. Lost fields cannot be rediscovered from text alone.
   [Word usage](#s10) [Inactive citations](#s11)

#### Needs

- Inputs are local library metadata, ordered clusters and locators, document style and placement context.
  Writes are live citation fields and a generated bibliography, with formatted text visible without the plugin.
  Formatting cost follows cited item count and cluster ordering. The library can be entirely local. Optional Zotero sync
  sends library metadata and configured attachments on sync, outside the Word citation request.
  [Word usage](#s10) [Zotero sync](#s13)

#### Build sheet

- L2 `cite.source@1` searches picked RIS, BibTeX or CSL-JSON under `files`. L3 `element.field@1` retains
  clusters. A References dialog uses `ui.page@1`. The refresh/unlink `command@1` uses scoped
  `document.read` and `document.edit`. Kernel formatter or app-owned CSL rendering.
- Persist stable cluster/item identities, locators, order, style/locale and last formatted rendition. Insert and
  refresh once per reviewed operation, with no call in layout. Retain unknown imported field instructions inert.
  [Kinds §§2.6, 2.12](../kinds.md#212-elements) [WordCraft §§4, 6](../apps/wordcraft.md#fields-citations-and-merge)
  [Persistence §§4, 11](../persistence.md#4-fallbacks-by-kind)

#### Verdict

**Buildable with a named loss.** Picked local library and live native fields work. The plugin cannot reuse the
host's Zotero bridge or a desktop socket before a qualified local-service offer (G-OFN-16). Foreign field parity
depends on reviewed conversion and qualified DOCX round trips (G-OFN-04).

### W4 · Mendeley Cite (WC022)
#### Anatomy

1. Sign into Mendeley Cite in Word, search library records, select references, then insert citations from the pane.
2. Pick a style and insert a bibliography. Edit using the add-in so managed citations remain refreshable.
3. Reopen the document with the linked citations present. Formatted body text remains a useful fallback.
   [Mendeley workflow](#s14) [Bibliography](#s55)

#### Needs

- Elsevier’s offline FAQ says Cite requires connectivity, including first sign-in. The public answer dates
  to 2021. Newer caching, record payload, telemetry, document metadata and background cadence are unverified.
  The linked cloud library carries reference metadata. Avoid inferring a full
  document upload from a cloud reference library. [Offline FAQ](#s56) [Mendeley workflow](#s14)

#### Build sheet

- L2 References `cite.source@1` and search `ui.page@1`, L3 `element.field@1`. Kernel sorting/formatting
  on captured metadata. `files` picks an exported local library. A branded connector adds `network` for
  reviewed account/library operations, keeping identity and tokens host-owned.
- Save scope-bound source/item IDs, style, locators and rendition. The refresh `command@1` uses `document.read`
  and `document.edit` limited to named citation fields. An unchanged snapshot refreshes idempotently.
  [Kinds §2.6](../kinds.md#26-providers) [WordCraft §4](../apps/wordcraft.md#fields-citations-and-merge)
  [Permissions §9](../permissions.md#accounts-and-the-web)

#### Verdict

**Buildable with a named loss.** Offline imported references and live native fields, with no branded login or
library sync (G-OFN-01) and no promise to recognize proprietary historical field encodings (G-OFN-04).

### W5 · MathType with ChemType for Microsoft 365 (WC092)
#### Anatomy

1. Open MathType or ChemType from Word. Build an equation or chemical expression using structured palette controls.
2. Insert it inline, then select and reopen it in the editor. Distinguish Microsoft 365 add-in equations from
   legacy MathType or native Word equations. Edition and licence determine available activation.
3. Preserve the rendered equation when sharing. Editability depends on preserving recognized source.
   [Wiris Word workflow](#s07) [Wiris activation](#s57)

#### Needs

- Reads math or chemical source, font metrics, selection and existing equation data. Writes an inline semantic
  object with presentation. Chemistry support covers notation and formula layout.
- Local CPU parsing and box layout suffice for a local editor. Documented service activation requires connectivity.
  Offline start, periodic revalidation, formula-content transport in the Microsoft 365 edition and exact field
  encoding are unverified. Vendor source interchange and common MathML are distinct.
  [Wiris workflow](#s07) [Microsoft MathML](#s58)

#### Build sheet

- L3 `element.field@1` or `element.object@1` with `baseline@1`. L2 `command@1` and `ui.page@1`
  in dialog via the host's frame. Scoped `document.read` and `document.edit` for the selected equation.
- Kernel parser, CPU semantic layout and measured fallback with ascent, descent and accessible text. Persist
  structured source plus a frozen visible rendition. Outline glyphs can limit a branded font workflow.
  [Kinds §2.12 and §3.2](../kinds.md#32-additions-and-the-extension-list)
  [Compute §9](../compute.md#9-host-services) [WordCraft §4](../apps/wordcraft.md#fields-citations-and-merge)

#### Verdict

**Buildable with a named loss.** A math and chemistry authoring subset using qualified host fonts/outline
renditions works. Vendor activation and native equation round trips, extensible math fonts and fully accessible
math interoperability need G-OFN-01, G-OFN-04 and G-OFN-11 as applicable.

### W6 · Litera Contract Companion (WC053)
#### Anatomy

1. Open a contract in Word and run a check from the drafting integration.
2. Navigate defined terms, suspect references and other issues in a review surface. Review and fix in context.
3. Keep corrections as ordinary edits. An unavailable checker leaves the authored contract intact.
   [Litera Contract Companion sheet](#s08) [Litera supported versions](#s59)

#### Needs

- Whole authorized document spans, capitalization and definition occurrences, structure and cross-references.
  One selected paragraph cannot prove a term is undefined. Run a CPU scan over the admitted revision, preserve
  related anchors, and surface omitted/protected stories as incomplete coverage.
- Desktop installation and enterprise licensing are documented. Actual content egress, telemetry, online policy
  checkout or processing locality across releases are unverified. The local analogue can be strictly offline.
  [Litera product sheet](#s08) [Supported versions](#s59)

#### Build sheet

- L2 `doc.checker@1` with optional `live@1`, Review `ui.panel@1`, explicit whole-document
  `document.read` with named structures and `document.propose` for fixes. Use a Kernel glossary and
  cross-reference scan in the job lane for large inputs. Report anchored findings and exact coverage.
- Persist profiles as `asset.preset@1`, and accepted edits natively. Disabled entry drops marks. Formal
  comparison uses separately opened authorized snapshots via `workspace@1`.
  [Kinds §2.6](../kinds.md#26-providers) [Document API §§6, 7.5, 11](../document-api.md#6-propose-a-fix)

#### Verdict

**Buildable.** Local contract proofreading workflows described above fit. Comparing two complex tracked
documents adds the structure and interchange constraints in G-OFN-04.

### W7 · HotDocs Author and Advance (new Word row)
#### Anatomy

1. Author a DOCX template with named variables, repeated sections and conditional content in the Word ribbon.
2. Test the template through an interview. In service deployment, a user completes the interview before
   background assembly. Open the resulting document and optionally reuse permitted answers.
3. The output is an ordinary document. Reassembly still needs the templates, answer data and engine.
   [HotDocs assembly overview](#s09) [Desktop assembly guide](#s60)

#### Needs

- Template structure plus answer values, branching and repetition, native style/section relationship remapping
  and review before one or more files are staged. Potential inputs include names and sensitive matter facts.
- Local author testing or desktop assembly describes a local product variant. Hosted Advance necessarily
  receives interview answers during submission and has access to templates to assemble output. Autosave and
  telemetry cadence and tenant deployment details are unverified. [Assembly](#s09) [Desktop](#s60) [Native merge](#s91)

#### Build sheet

- L0 `asset.template@1` supplies inputs to an L2 `ui.page@1` interview. Use `job@1` and `command@1` with
  `preview@1` for native fill and `batch@1` for separately reviewed deliveries. Kernel evaluates
  bounded template logic. `files` for picked templates, answer files or outputs, `document.edit`
  if changing an existing document, and `document.read` for its exact template/selected fields.
- Keep answers private unless deliberately saved. Commit document changes and publish staged outputs with
  separate receipts. Materialized documents render without the template.
  [WordCraft §4](../apps/wordcraft.md#fields-citations-and-merge)
  [Document API §§5, 10](../document-api.md#5-edit-once) [Kinds §§2.10, 2.13](../kinds.md#210-job)

#### Verdict

**Buildable with a named loss.** Local typed mail merge and fixed interviews are within reach. A portable
branching interview and reusable answer format need G-OFN-12. Hosted assembly requires G-OFN-01.

### W8 · DeepL for Microsoft Word (WC015)
#### Anatomy

1. Open the add-in, select a language pair and translate a passage. Inspect the result, then insert or replace.
2. Use the separate whole-file translation workflow for a Word document. Plan and sign-in affect available paths.
3. Translated text or the delivered document is the result. The app remains able to open it without translation.
   [DeepL Word help](#s61) [DeepL privacy](#s62)

#### Needs

- Selection translation sends the selected text and target language on each request. Whole-file
  translation submits document bytes. Hosted inference needs an internet connection.
  Upload/retention terms vary by service and account. Selection-change triggers, exact split and ancillary
  metadata, including comments or revision marks, are unverified.
  [DeepL Word help](#s61) [DeepL privacy](#s62)

#### Build sheet

- L2 `text.completion@1` in Rewrite Selection, `ui.panel@1` for languages and diff. `document.read`
  and `document.propose` for the exact selection, `network` only for a reviewed translation. Cloud CPU/ML
  returns text, with ordinary Kernel orchestration. Full-file `job@1` and `io.importer@1` require separate
  capture and a checked output artifact. The current broker caps requests at 256 KiB and decoded replies at 2 MiB.
- Save accepted native text or the translated document. Pending results retire on scope/grant changes.
  [Kinds §2.6](../kinds.md#26-providers) [Permissions §9](../permissions.md#network-broker)
  [WordCraft §§4, 6](../apps/wordcraft.md#4-evaluation-integration)

#### Verdict

**Blocked.** G-OFN-01 blocks hosted translation. Whole-file payloads and returned document artifacts add
G-OFN-13. A model installed locally would be a distinct implementation.

### W9 · Docusign for Word (WC056)
#### Anatomy

1. Choose signing or sending from Word, authenticate, then review the document and recipients in the service flow.
2. Place signing fields or complete the sender/recipient instructions. Service manages the envelope and routes it.
3. Save the signed artifact or retain the service receipt. The envelope outlives the add-in. [Certification](#s63)
   [Sending](#s89)

#### Needs

- The service needs the document bytes for the envelope and recipient identity, roles and placement data
  for the chosen workflow. The service routes notifications and tracks progress. Local review and artifact
  preparation works offline. Envelope creation, signing and routing need the service. Which step uploads
  first, status polling, retention and default template metadata are unverified. [Certification](#s63)

#### Build sheet

- L2 `command@1`, `ui.page@1` in a host dialog, and `job@1` prepare an immutable, reviewable artifact.
  `document.read` for the chosen document, `files` for the reviewed artifact when explicitly picked,
  `network` for each typed action. Account and routing confirmation stay host-owned. Kernel for orchestration.
- Keep an envelope identifier and possible-delivery receipt outside document undo. A returned signed file is
  an imported artifact, separate from the editable source. No guessed status after transport failure.
  [Document API §§5, 10](../document-api.md#5-edit-once)
  [Permissions §§8–9](../permissions.md#8-revocation-and-publication)

#### Verdict

**Blocked.** G-OFN-01 plus G-OFN-13. A local preview or PDF covers artifact preparation only.

### W10 · Copilot in Word (new Word row)
#### Anatomy

1. Select a paragraph or invoke drafting from the document. Give instructions and optionally reference files
   offered by the licensed Microsoft 365 experience.
2. Read a rewrite, draft, summary or answer. Accept or insert the part wanted and edit independently.
3. Keep final content in the document. Microsoft describes service interaction history for enterprise variants.
   [Word workflow](#s12) [Microsoft 365 data handling](#s64)

#### Needs

- Connected inference sends the prompt and grounding data appropriate to the operation, such as selection,
  document or approved enterprise references. It runs on request and follow-up prompts can reuse history.
  No per-keystroke transmission claim. Requires eligible account/connected features. Exact retrieval payload,
  caching and phase timing are unverified. [Microsoft 365 data handling](#s64)

#### Build sheet

- L2 `text.completion@1`, `ui.panel@1` in Review and `job@1` for longer prompts. The Kernel prepares inputs.
  local host inference with `inference@1` can support a distinctly scoped prototype. `document.read`
  and `document.propose` on the native review path. Each hosted request needs `network`.
- Separate selected text, user instructions and each source pane in trusted review. Version partials and
  show the diff before insert. Save only accepted text by default. File names in replies are inert.
  [Kinds §2.6](../kinds.md#26-providers) [WordCraft §4](../apps/wordcraft.md#completion-and-protected-stories)
  [Compute §9](../compute.md#9-host-services)

#### Verdict

**Blocked.** G-OFN-01 for inference and G-OFN-14 for entitled multi-source grounding/retrieval. Local rewrite
is a separate proof with a narrower offer.

### G1 · Kutools for Excel (GC069)
#### Anatomy

1. Choose a range, open a Kutools ribbon action such as selecting or highlighting duplicates, and enter options.
2. Preview or apply the specific operation. Other tools reshape ranges, combine sheets or change workbook UI.
3. Save the native cells, styles, formula results or output workbook. [Kutools list](#s15) [Duplicates](#s65)

#### Needs

- Reads selections, cell types, formulas, formatting, visibility and settings as required by each tool.
  Structural changes can shift references, names, merged ranges and spills. CPU work grows with selected cells,
  or workbook size for cross-sheet tools. No accelerator needed for the representative local commands.
- Local transforms conceptually need no internet. The vendor distributes a desktop trial and licensed suite.
  Activation, update checks, any AI feature payload and present telemetry are unverified. Some commands need
  contents from other opened or selected workbooks, under separate authority. [Kutools list](#s15)

#### Build sheet

- L2 `command@1` with `preview@1`, workbook ribbon and `ui.page@1` dialog, Kernel for selection and transforms,
  host native edits for validated fill/format. `document.read` and `document.edit` limited to the operation.
- Use `workspace@1` for a separately approved workbook and `files` for picked input or output. Keep toolbar defaults
  privately and native workbook edits when missing. Bind each grant to its workbook operation.
  [Kinds §2.7](../kinds.md#27-command) [Document API §§5, 7.6, 11](../document-api.md#76-table)
  [GridCraft §§3, 5](../apps/gridcraft.md#3-document-api)

#### Verdict

**Buildable with a named loss.** Local range tools fit. Host sheet/window and structural operations must be
exposed individually before the entire toolbar ports (G-OFN-15). Arbitrary desktop automation has no authority.

### G2 · ASAP Utilities (GC071)
#### Anatomy

1. Install the workbook add-in, open a utility category or use a saved favorite. Select rows, cells or sheets.
2. Run cleanup, selection, filtering or workbook tools. For a file tool, choose the files and output explicitly.
3. Preserve the modified workbook or exported files. Favorites and shortcuts are local UI configuration.
   [ASAP features](#s16) [Getting started](#s66)

#### Needs

- Reads target ranges, visibility, text and layout where relevant. Writes values or workbook structure. Report
  tools may export files. Explicit invocation needs a deterministic batch plan, cancellation and readable errors.
- A local conversion has no external content dependency. Installer/licence flow is distinct from per-command
  run. Vendor renewal, updates, telemetry or offline activation details were not established. [ASAP start](#s66)

#### Build sheet

- L2 `command@1` with `preview@1` and optional `batch@1`, docked `ui.panel@1` plus dialog forms. Kernel
  runs rules and the host performs checked edits with scoped `document.read` and `document.edit`.
- Scope `files` per selected inputs and outputs. Review normalized changes and publish staged output with
  receipts. Retain native changes and a private shortcut list. [Kinds §§2.7–2.8](../kinds.md#27-command)
  [GridCraft §§3, 5](../apps/gridcraft.md#3-document-api) [Document API §5](../document-api.md#5-edit-once)

#### Verdict

**Buildable with a named loss.** The useful cleaning/fill subset fits. Commands requiring workbook-wide
structural operations and desktop shell manipulation exceed the initial offer (G-OFN-15).

### G3 · Microsoft Excel Solver (GC002)
#### Anatomy

1. Choose an objective cell, max/min/target and changing cells. Add constraints, including integer conditions
   where relevant, and choose a solve method.
2. Run Solve. Iterations recalculate formulas as changing cells vary. Inspect the resulting values and choose
   whether to keep the solution or restore prior values. Retain the model and reports where offered.
   [Microsoft Solver help](#s17)

#### Needs

- Admits objective, variables, constraints, worksheet formula and native dependency closure. Solver Help
  documents Simplex LP, GRG Nonlinear and Evolutionary methods and up to 200 variable cells on the basic path.
  Solving costs repeated workbook evaluation. It cannot write guesses to the visible sheet or fire live hooks.
- A local model with local formula inputs has no required service transfer. Externally linked formula sources
  need captured values or a pending diagnostic. Platform availability and advanced commercial limits differ.
  [Microsoft Solver help](#s17)

#### Build sheet

- L2 `job@1` and `ui.page@1` in Data/dialog. Kernel search, host-owned forked recalculation, typed
  `document.read` for inputs and selected dependencies, `document.edit` only for final retained values/report.
- Save a model as a typed preset or native settings. Fence each trial from network, edit, undo and live hooks.
  Keep only a revision-matching chosen solution. [GridCraft §4](../apps/gridcraft.md#connectors-solver-and-audit)
  [Kinds §§2.10, 3.2](../kinds.md#210-job) [Document API §7.6](../document-api.md#76-table)

#### Verdict

**Blocked.** G-OFN-02. The app plan names a trial seam and kinds §3.2 names a service. The public Table
chapter supplies live recalc, without a callable fork with trial inputs, quotas, outputs and close semantics.

### G4 · XLSTAT (GC031)
#### Anatomy

1. Open a statistical analysis such as PCA from the XLSTAT ribbon. Pick an input range, labels, analysis
   choices and desired output.
2. Run the calculation, inspect results and charts, and keep the output worksheet. Re-run when inputs change.
3. Output values and plots can be read after removing the menu. [XLSTAT PCA material](#s18)

#### Needs

- Rectangular data, headings, grouping or weights where offered, missing-value and scaling choices.
  PCA constructs and decomposes a matrix on CPU. Changing observations or variables changes the workload.
  No source-backed size or GPU requirement for the product path examined.
- Desktop statistical calculation needs the selected workbook data. No documented egress for this workflow
  was found. Entitlement, update traffic and server processing for other offerings remain unverified. [XLSTAT PCA](#s18)

#### Build sheet

- L2 `job@1` with `ui.page@1` in Data/analysis. Kernel for bounded matrix operations, typed table projection
  and `document.read` on chosen inputs. `document.edit` for a reviewed report/table insertion. Optional
  synchronous `table.function@1` L1 entries for reusable pure statistics with supplied arrays.
- Save native report data and typed parameters as a preset. Limit work by cells, matrix size, result bytes
  and cancellation. Preserve report if the entry is missing.
  [Kinds §§2.4, 2.10](../kinds.md#24-value-processors) [Document API §7.6](../document-api.md#76-table)

#### Verdict

**Buildable.** Static, local PCA and similar report workflows fit. Numeric conformance and output fidelity
need fixtures per procedure. No claim of parity with every XLSTAT procedure.

### G5 · Lumivero @RISK (GC019)
#### Anatomy

1. Put distribution formulas in uncertain input cells, identify outputs and select sampling configuration.
2. Simulate across many recalculations. Inspect histograms, summary statistics or sensitivity results.
3. Keep editable distributions and simulation configuration in the model and preserve saved reports.
   [Distribution settings](#s19) [Sampling settings](#s67) [Reproducibility](#s68)

#### Needs

- Reads workbook model, probability distributions, selected outputs, iteration count, seed and optional correlation
  data. Writes sampled reports and chart data, and ordinary model inputs when configured by the user.
- CPU cost is trial count multiplied by workbook recalc plus statistics. Reproducibility needs seed, sampling
  algorithm and model/settings snapshot. No network input is inherent to a local run. Account/licence checks,
  data transport and telemetry for a particular deployment are unverified. [Sampling](#s67) [Reproducibility](#s68)

#### Build sheet

- L1 `table.function@1` for distribution descriptions or explicitly seeded samples, L2 `job@1` for trial
  sequencing and `ui.panel@1` for model and report. A Core volatile call receives an explicit recalc instant
  and seed. Per-trial seed derivation and shared correlation inputs must be part of a host trial capture.
- `document.read` on approved workbook scope, `document.edit` only for final staged reports. Kernel for sampling
  and reductions. Keep bindings and stale display values with native reports.
  [Kinds §§2.4, 2.10](../kinds.md#24-value-processors)
  [GridCraft §4](../apps/gridcraft.md#connectors-solver-and-audit)
  [Persistence §§4, 7](../persistence.md#4-fallbacks-by-kind)

#### Verdict

**Blocked.** G-OFN-02. Sampling an input array is feasible. The essential product needs deterministic,
correlated, repeatedly recalculated formula trials within a private workbook capture.

### G6 · Bloomberg Excel Add-In (GC039)
#### Anatomy

1. Sign in with an entitled Terminal account. Pick securities and fields in Excel and insert formulas or use
   the data wizard. BDP requests a data point, BDH historical observations and BDS bulk data.
2. Refresh or observe eligible live data. Downstream formulas use returned values and resulting ranges.
3. A workbook can retain its formula text and shown data. New market data requires a connected, entitled source.
   [Institutional guide](#s20) [University formula guide](#s69)

#### Needs

- Service requests carry instrument identifiers, fields, date ranges or overrides and account entitlement.
  Formulas may expose holdings or strategy even when they only transmit tickers. Lookups and historical
  requests occur at calculation/refresh as supported. Live values arrive by subscription, in vendor-specific
  cadence. Exact throttling, asynchronous statuses and per-formula wire behavior are unverified.
- Host needs keyed histories, coherent updates, spill layout, entitlement and stale timestamps. Saved quotes
  may carry downstream display, export or redistribution restrictions. [Institutional guide](#s20)

#### Build sheet

- L2 Data `data.connector@1`, `ui.panel@1` for reviewed request and freshness. `network` only through a named
  broker action, and `files` for licensed picked snapshots. L1 `table.function@1` projects captured values.
- Kernel value transforms. Pure formula evaluation gets an explicit dataset generation, never a service
  handle. Save the binding and only distributable fallback under the provider contract. Capture complete
  revisions, coalesce then recalculate, reject old account/subscription results.
  [GridCraft §4](../apps/gridcraft.md#async-and-streaming) [Kinds §§2.4, 2.6](../kinds.md#24-value-processors)
  [Permissions §9](../permissions.md#network-broker)

#### Verdict

**Blocked.** G-OFN-01 for authorized network requests and G-OFN-06 for quote subscriptions with typed,
entitled snapshots. `async@1` completes once and cannot stream. A reviewed historical import is a smaller path.

### G7 · Power Query with SQL Server (GC003)
#### Anatomy

1. Choose a file or SQL connector, authenticate where required, select a table or query, and edit transform steps.
2. Preview the shaped data. Load to an Excel table or choose an output path offered by the edition.
3. Refresh the saved query. Some steps can be delegated to the source through folding.
   [SQL Server connector](#s21) [Query folding](#s22) [Refresh in Excel](#s70)

#### Needs

- Uses source identity, credentials, schemas, rows, filters and a transform plan. Reads files and sometimes
  multiple sources. A folded predicate or join can send values or structure from one source to another.
  Preview, metadata discovery and refresh can issue separate evaluations. There is no uniform request cadence.
- Files and deterministic local transforms can be offline. SQL needs access to its host, service or local
  database as configured. Privacy levels govern combination, beyond endpoint login.
  [Privacy levels](#s23) [Multiple evaluations](#s71)

#### Build sheet

- L2 `data.connector@1` with optional `batch@1` where scheduled local headless refresh is offered.
  Data `ui.page@1` for steps/preview. Kernel transform and host table commit. `files` for picked data, exact
  `document.read` and `document.edit` for a bound destination as needed. Future access uses `network`
  or `local-service` under their respective scopes.
- Store typed step list, row keys, provenance, source digest, counts and a last-good snapshot. Publish only
  a complete validated result. [Kinds §2.6](../kinds.md#26-providers)
  [GridCraft §4](../apps/gridcraft.md#connectors-solver-and-audit) [Permissions §9](../permissions.md#network-broker)

#### Verdict

**Buildable with a named loss.** Local picked-file query plus refresh fits. SQL, legacy driver routes and
cross-source folding need G-OFN-01 and G-OFN-10. A user's choice of one endpoint supplies no right to send a join key.

### G8 · think-cell Excel-linked charts (GC090)
#### Anatomy

1. Select a worksheet range and create or link a chart in a presentation using the Excel link controls.
2. Edit chart marks and labels in the presentation. Update from the matching workbook source manually
   or through auto-update where configured. Repair links if the source changes or is unavailable.
3. Keep a rendered chart and its data until an update. [think-cell link manual](#s24) [Link repair](#s72)

#### Needs

- Structured source ranges, category/series roles, labels, numerical formats, target chart IDs and recalc revision.
  Writes chart layout and a data-link record. One category reorder must preserve stable intended series identity.
- Local source and presentation need no service transfer for the chart update. A separately hosted workbook or
  shared presentation has app/service-level transport. Vendor activation and telemetry cadence are unverified.
  [think-cell link manual](#s24)

#### Build sheet

- L3 `element.chart@1` with `ui.inspector@1` for in-place marks and L2 `command@1` to insert.
  Kernel computes chart values and host lays out text/display lists. `document.read` for selected range and
  `document.edit` for placement. An explicit `transfer` admits a one-shot typed snapshot to DeckCraft.
- Keep last-good series, source lineage and a measured chart fallback. Revalidate source and target generation
  on every refresh. [Kinds §2.12](../kinds.md#212-elements)
  [GridCraft §4](../apps/gridcraft.md#charts-and-all-output-paths)
  [Document API §11](../document-api.md#11-a-second-document-and-another-app)

#### Verdict

**Buildable with a named loss.** Local authored charts and explicit snapshots work. Automatic cross-app
links require G-OFN-09. One-time transfer approval cannot act as an open-ended subscription.

### G9 · PerfectXL Risk Finder (GC082)
#### Anatomy

1. Scan an admitted workbook. Open the inspection task pane and drill into a suspicious formula or structure.
2. Inspect the cited cells and rule result, review any repair and preserve a report where useful.
3. Workbook modifications remain ordinary Excel edits. [PerfectXL product](#s73) [Risk Finder manual](#s74)

#### Needs

- Formula structures, constants, errors, defined names, dependency edges, links and workbook structure for
  the selected checks. Read only withheld/opaque edge status where precedents are outside permission.
  CPU analysis is proportional to formulas/edge traversal. Large analyses need cancellation and coverage.
- The sourced workflow is an Excel scanner. Egress, diagnostics telemetry and licence refresh are unverified.
  A local formula audit can run offline. [Risk Finder manual](#s74)

#### Build sheet

- L2 `doc.checker@1` with optional `live@1`, Audit `ui.panel@1` and `ui.overlay@1` for host-targeted
  trace drawing. Kernel scan and `document.read` on named formula/value and structure fields. Attach fixes
  via `document.propose` under D30. Scoped report export uses `io.exporter@1` and picked `files`.
- Native edits and materialized reports persist. Stale or declined rules retain truthful coverage labels.
  [GridCraft §§3–4](../apps/gridcraft.md#connectors-solver-and-audit)
  [Document API §§6, 7.6](../document-api.md#6-propose-a-fix) [Kinds §2.6](../kinds.md#26-providers)

#### Verdict

**Buildable with a named loss.** Scoped formula checks work. Complete auditing has to expose semantic edges
for names, external references and workbook structure with admitted read/diagnostic rules (G-OFN-15).

### G10 · PyXLL custom-function libraries (GC064)
#### Anatomy

1. Install the desktop add-in and Python environment. Register functions from modules. Enter their names
   and normal references/formula arguments in cells.
2. Recalculate. A synchronous function returns its result in the calculation. With an async function
   Excel can continue while a result is pending. An RTD source publishes successive values to the sheet.
3. Keep formulas in the workbook. Function code, environment and RTD services belong to the deployment.
   [PyXLL introduction](#s25) [Async](#s75) [RTD](#s76)

#### Needs

- Reads scalar/range arguments and declared types. Some libraries access databases or feeds. Local numerical
  functions with installed dependencies need no service. Remote egress and cadence are program-defined
  (arguments, queries or keys at invocation, plus source subscriptions). A recalculation can repeat calls.
- Excel dirty propagation follows dependencies. Volatile means re-evaluate on calculation even with the same
  arguments. The recalc cycle triggers invocation. Async finishes once. RTD values can arrive independently of typing.
  Array spills and missing functions have distinct results. [Excel recalc](#s26) [Volatility](#s77) [RTD](#s76)

#### Build sheet

- L1 `table.function@1`, optionally `async@1`. Kernel compiled modules with explicit inputs, no permissions.
  GridCraft function browser uses generated metadata. Host seals dependency graph, captures recalc instant and
  seed for volatility, drops replies from retired calc generations, and claims arrays and spill bounds atomically.
- L2 separate `data.connector@1` for externals, with `network` only by reviewed operation in its offer. Save
  qualified bindings, edited formulas and last committed values separately. Manual calculation stays manual.
  [Kinds §2.4](../kinds.md#24-value-processors) [GridCraft §4](../apps/gridcraft.md#recalculation-and-cache)
  [Document API §7.6](../document-api.md#76-table)

#### Verdict

**Buildable with a named loss.** Port pure libraries to Wasm, with synchronous, declared volatile or one-shot
async work. Arbitrary Python/native packages and macro side effects exceed the offer (G-OFN-08). Live provider-fed
functions need G-OFN-06 and, when remote, G-OFN-01.

### M1 · HubSpot Sales for Outlook (MA001)
#### Anatomy

1. Sign into HubSpot in Outlook. From compose or the sidebar, look up a contact and choose Track or Log.
2. Review the email and send it in Outlook. Logging creates a CRM activity. Tracking can record an open when
   the recipient's client loads the remote image. The CRM record outlives disabling the add-in. [HubSpot](#s27)

#### Needs

- CRM lookups require account/contact identifiers, on user lookup or supported sidebar activity. Logging can
  include recipients, subject and body. Attachments depend on workflow and settings. Track events depend on
  remote image requests and mail-client behavior. It cannot update the remote CRM offline. Exact context
  lookup cadence, Bcc handling and attachment rules for each client are unverified. [HubSpot](#s27)

#### Build sheet

- L2 `data.connector@1`, reader/compose `ui.panel@1`, and `command@1` for an explicit activity write.
  Kernel normalization. `document.read` on exact authorized fields, `network` after separate payload review.
  Keep Bcc and body out of a contact-only search, and store remote activity receipt separately.
  [MailCraft §§3–4](../apps/mailcraft.md#3-document-api) [Permissions §9](../permissions.md#network-broker)

#### Verdict

**Blocked.** G-OFN-01. Reviewed lookup/logging can follow the broker. Send-bound logging and recipient tracking
also need G-OFN-07. MailCraft's current offer excludes embedded tracking pixels.

### M2 · Calendly for Outlook (MA028)
#### Anatomy

1. Connect an Office 365/Outlook calendar. From compose choose an event type or booking invitation and insert
   the scheduling link. The recipient visits the booking page and chooses an available slot.
2. Calendly checks linked calendars and publishes the booking. A separate legacy calendar connector may
   supply access. Sent text and appointments remain. [Marketplace](#s28) [Calendar](#s29) [Legacy plug-in](#s88)

#### Needs

- Calendar integration needs an authorized service account, connected calendar, busy intervals and booking
  details. The service reads calendar events according to its connection and writes bookings. A scheduling
  link is reusable, but new availability and booking are online. Actual service sync cadence, fields per read
  and automatic identity transmission by the Outlook pane are unverified. [Calendly connection](#s29)

#### Build sheet

- L2 `command@1` inserts an inert chosen URL and a calendar `ui.panel@1` can show local free/busy.
  Kernel date/zone logic. `document.read` on chosen intervals, `document.edit` for the chosen draft range
  or local appointment, `network` for approved service visits/operations. Save no implicit calendar access.
  [MailCraft §4](../apps/mailcraft.md#calendar-rules-and-native-send)
  [Permissions §§2, 9](../permissions.md#2-permission-reference)

#### Verdict

**Blocked.** An existing link can be inserted offline. The live scheduling path needs G-OFN-01 and G-OFN-07.
The remote booking service's continuing calendar grant is separate from a one-use request in MailCraft.

### M3 · Mailmeteor for Outlook (MA015)
#### Anatomy

1. Supply recipients, usually a table with fields, and write a template. Preview personalized messages.
2. Send the campaign through the connected account. Optional tracking records recipient activity.
3. Save a campaign/history in the service. Already sent mail is a native or server artifact.
   [Outlook product](#s30) [Tracking](#s78)

#### Needs

- Recipient addresses, substitution fields, subject/body and attachments if chosen. Campaign delivery and
  analytics need connectivity. Each campaign transfers its delivery payload to the sending infrastructure,
  and tracking can call back on opens or clicks. Product-specific storage, throttle and retry details
  are unverified. Local template expansion itself requires no egress. [Outlook product](#s30) [Tracking](#s78)

#### Build sheet

- L0 `asset.template@1` or `asset.snippet@1`. L2 `command@1` with `preview@1` and `ui.page@1`
  on the compose path. Use `files` for a chosen recipient table, `document.read` and `document.edit`
  for prepared drafts only. Kernel expansion checks all recipients with a per-item outcome. Native
  drafts persist. [MailCraft §§2–4](../apps/mailcraft.md#3-document-api) [Kinds §2.7](../kinds.md#27-command)

#### Verdict

**Buildable with a named loss.** Generate personalized drafts. Bulk sending and tracking require G-OFN-07.
Service-side campaign operations need G-OFN-01. Each draft awaits native Send authorization.

### M4 · Virtru for Outlook 365 (MA073)
#### Anatomy

1. Activate the add-in with the relevant account, compose an email and enable protection.
2. Send protected content. Recipients use the supported client or reader flow. Available options include
   expiry or revocation. An already protected message remains protected when the add-in is absent.
   [Virtru Outlook 365 user guide](#s31)

#### Needs

- Reads draft, selected attachment data, recipients and policy. The vendor describes protected content and
  service-mediated access controls. Payload, key-service request and mail routing have separate scopes. Virtru
  documents an Outlook variant with client-side encryption disabled. Exact key and attachment metadata per
  deployment are unverified. Online authorization,
  recipient access checks and remote revoke need more than a local codec. [Virtru guide](#s31) [Deployment option](#s90)

#### Build sheet

- L2 compose `ui.panel@1`, `doc.checker@1` and advisory `hook.check@1` cover local classifications and advice.
  Scoped `document.read`, `document.propose` for repairs, and `network` only for separately approved operations.
  Kernel policy. Native send must own exact revision, recipients, policy result and protected MIME packaging
  to cover the real workflow. [MailCraft §4](../apps/mailcraft.md#calendar-rules-and-native-send)
  [Kinds §2.11](../kinds.md#211-hooks) [Permissions §9](../permissions.md#network-broker)

#### Verdict

**Blocked.** G-OFN-07 for host-owned protected delivery and G-OFN-01 for remote key/access operations.

### M5 · Zoom for Outlook (MA022)
#### Anatomy

1. Open a calendar event and choose Add a Zoom Meeting. Sign in as required and select meeting options.
2. The add-in places meeting details in the event. The host publishes invitations using native scheduling.
3. The event contains the join information even when the add-in is removed. [Zoom Outlook guide](#s32)

#### Needs

- Meeting creation is online and account-dependent. It uses calendar meeting details and options at invocation,
  and can update details on editing in supported paths. Attendee sharing, what is sent when panel opens,
  and automatic calendar integration sync cadence are unverified. An existing meeting URL works as local input.
  [Zoom Outlook guide](#s32)

#### Build sheet

- L2 calendar `command@1` and `ui.page@1` stage local appointment using `document.read` and
  `document.edit` for the named event. Kernel typed request mapping and approved `network` to create a meeting.
  Save the native event, inert join link and separate remote receipt. Invite delivery uses native confirmation.
  [MailCraft §§3–4](../apps/mailcraft.md#calendar-rules-and-native-send)
  [Permissions §§8–9](../permissions.md#8-revocation-and-publication)

#### Verdict

**Blocked.** G-OFN-01 prevents provisioning. Once one-use creation is supported, native invite handling can
complete the narrow workflow. Automatic online meeting replacement or attendee sync needs G-OFN-07.

### M6 · Copilot in Outlook (MA059)
#### Anatomy

1. Open a thread to request a summary or start a draft and ask Copilot to write or refine it.
2. In eligible Outlook deployments, turn on inbox prioritization to see Copilot's indications on new mail.
3. Review drafts and triage decisions. An inserted draft is normal mail content. [Outlook FAQ](#s33)
   [Inbox priority](#s34)

#### Needs

- On-demand prompts include draft/thread context for the requested operation. Automatic prioritization
  evaluates eligible incoming messages as they arrive, using the permitted mailbox context. Service inference
  needs connectivity and entitlement. Exact default context, exclusions, event batches and hidden-recipient
  treatment are unverified. [Outlook FAQ](#s33) [Microsoft 365 data handling](#s64) [Inbox priority](#s34)

#### Build sheet

- L2 `text.completion@1`, Review `ui.panel@1`, and `doc.checker@1` or `ui.decorations@1` for scoped
  local classification. `document.read` on exact draft/thread projection, `document.propose` on a draft.
  Kernel classification or admitted `inference@1` locally. Remote calls require `network`. Use `background`
  for a local unattended rule. Persist native edits only.
  [MailCraft §§3–4](../apps/mailcraft.md#3-document-api) [Kinds §2.6](../kinds.md#26-providers)

#### Verdict

**Blocked.** Cloud draft/triage needs G-OFN-01 and continuous review scope needs G-OFN-03 and G-OFN-14.
Local selected-mail classification and draft proposals are smaller proofs.

### N1 · Dataview for Obsidian (new NoteCraft row)
#### Anatomy

1. Put metadata in note frontmatter or inline fields. Add a query block selecting a folder, tag or relation.
2. Pick a list, table, task or calendar projection. The rendered result changes as the indexed notes change.
3. DataviewJS can construct results through script. Without the plugin the authored query text and notes remain.
   [Dataview query docs](#s37) [DataviewJS docs](#s38)

#### Needs

- Local note IDs, properties, tags, timestamps, tasks and links. Queries filter, sort and group admitted items.
  Declarative indexing and evaluation work offline with no transmitted content. JS may do more under the
  original host's environment. Its data, destination and cadence depend on the script and cannot be inferred
  from a query block. No verified index latency or size limit. [DataviewJS docs](#s38)

#### Build sheet

- L2 `job@1` plus `ui.panel@1` for manually scoped summaries. `files` or `document.read` for selected
  notebook/folder projections. Kernel parses a bounded query, using `hook.event@1` only for admitted
  invalidations, `background` if active without UI. Persist query as inert text.
- NoteCraft L3 `element.widget@1` can display a bounded materialized result. G-OFN-05 covers live dependencies
  and invalidation. Craft Anything can show a scoped project report in its `ui.panel`.
  [NoteCraft §§2–4](../apps/notecraft.md#2-kinds-hosted-and-slots) [Kinds §§2.10–2.12](../kinds.md#210-job)

#### Verdict

**Buildable with a named loss.** Explicit local summaries work. Indexed live inline queries and DataviewJS
need G-OFN-05 and G-OFN-08. Authored code blocks get no implicit execution grant.

### N2 · Templater for Obsidian (new NoteCraft row)
#### Anatomy

1. Choose a template file, select an insertion point or create a note. Template values can depend on dates,
   user input or other note metadata. Some settings trigger on newly created files.
2. Expand and keep the resulting Markdown. Optional user functions include JavaScript and system commands.
   [Templater settings](#s39) [System-command documentation](#s40)

#### Needs

- Local templates and simple variables work offline, using captured date and selected note content.
  A user function can depend on its own files, shell or service. Egress and cadence depend on the script
  and trigger. A template retrieved from a repository carries data and code, and conveys no authorization.
  [Templater settings](#s39) [System commands](#s40)

#### Build sheet

- L0 `asset.template@1` and `asset.snippet@1`. L2 `command@1` with `preview@1` and dialog
  `ui.page@1`. Kernel bounded substitution and `document.read`/`document.edit` on approved scope.
  Use `files` when the template or output is outside the document. Save the native materialized text.
- A script is a distinct `command@1` or `hook.event@1` with `scripts@1` in a post-core interpreter.
  Background date or file triggers need named admission.
  [Kinds §3.2](../kinds.md#32-additions-and-the-extension-list)
  [Document API §5](../document-api.md#5-edit-once) [Decision O4](../decisions.md#left-for-the-owner)

#### Verdict

**Buildable with a named loss.** Local variables, prompts and typed templates work. User JavaScript and
system commands exceed core (G-OFN-08). Complex shared branching templates need G-OFN-12.

### N3 · Tasks for Obsidian (new NoteCraft row)
#### Anatomy

1. Create Markdown checkbox tasks with dates, recurrence and optional status. Add a query to gather
   matching tasks from notes. Complete a result inline and see the source note update.
2. A repeating task can add the next occurrence. Without the plugin the authored task syntax remains.
   [Tasks manual](#s42) [Recurrence](#s79)

#### Needs

- Task anchors, source note identity, selected properties, dates, timezone, recurrence rules and index
  generations. A task click can rewrite the source line and add an occurrence. Local work needs no account
  traffic. A syncing vault has separate app-controlled transport. [Tasks manual](#s42)

#### Build sheet

- L2 `job@1`, `ui.panel@1` and `command@1` with admitted `document.read` and `document.edit`
  for an exact source task. Kernel recurrence over captured date context. Seek fresh expected anchors
  and apply status and successor together. Use `element.widget@1` only on the NoteCraft L3 offer.
  [NoteCraft §§3–4](../apps/notecraft.md#3-document-api)
  [Document API §§4–5](../document-api.md#4-watch-committed-changes)

#### Verdict

**Buildable with a named loss.** A scoped list and manual refresh/commit work. Live vault-wide queries and
edits through stable cross-page task anchors need G-OFN-05.

### N4 · Kanban for Obsidian (new NoteCraft row)
#### Anatomy

1. Create a board from a Markdown note. Add columns and cards, then move cards between ordered lists.
2. Use the board view to edit text and links. Underlying Markdown remains readable when the board view is
   unavailable. The native Bases Kanban view is a different, property-grouped workflow. [Kanban](#s41) [Bases](#s47)

#### Needs

- One board's source, card identities and order, labels and links. Drag reads destination list/index and writes a
  checked source edit. Board parsing and UI work are local, with no remote service required. Imported note links
  remain inert references unless opened by the host. [Kanban](#s41)

#### Build sheet

- L2 organizer `ui.panel@1` with host collection/drag widgets, `command@1` with `preview@1`.
  Kernel Markdown parser with `document.read` on the selected board and `document.edit` on its source.
  Persist the readable board source. The UI cache is transient. A concurrent move rechecks revision and targets.
  [UI §§3.4, 3.8](../ui.md#34-collections-and-the-paging-contract)
  [NoteCraft §§2–4](../apps/notecraft.md#2-kinds-hosted-and-slots)

#### Verdict

**Buildable.** A local board backed by one note fits. Live boards backed by a shared database additionally need
a typed index/view contract and app-owned sharing. The Craft Anything workbench can show a read-only project panel.

### N5 · Calendar for Obsidian (new NoteCraft row)
#### Anatomy

1. Open the monthly view and choose a day. It navigates to or creates that day's note using the configured
   dates, folder and template. Existing notes can show writing indicators.
2. The daily notes remain ordinary files. Week-note functionality has separate Periodic Notes migration
   guidance. [Calendar listing and documentation](#s43) [Daily Notes docs](#s80)

#### Needs

- Local date/zone, date format, scoped folder paths, existing note presence and optionally counts from
  authorized note content. Create a note only once for the resolved date. There is no necessary egress.
  No global calendar-account grant is needed for a periodic-note navigator. [Calendar](#s43)

#### Build sheet

- L2 `ui.panel@1` with accessible host controls and a `command@1` open/create, L0 `asset.template@1`.
  Kernel date mapping from explicit inputs, `document.read` for notebook index/selected note metadata
  under a picked scope and `document.edit` for native creation. Retain Markdown/typed notes.
  [NoteCraft §§2–4](../apps/notecraft.md#2-kinds-hosted-and-slots) [Document API §5](../document-api.md#5-edit-once)

#### Verdict

**Buildable.** Month navigation and local daily-note creation fit the scoped notebook model. Remote calendars,
arbitrary script templates or automatic guest timers are independent requirements.

### N6 · Excalidraw for Obsidian (new NoteCraft row)
#### Anatomy

1. Create a drawing note, lay out shapes, diagrams, freehand strokes and arrows on a full canvas.
2. Embed the drawing or link related notes and assets. Export a rendition for other readers.
3. The edit representation and exported images serve different needs. The diagram's note links and
   fallback need to remain usable after removing the plugin. [Excalidraw directory and user guide](#s44)

#### Needs

- Reads drawing object graph, pointer input, imported image bytes and chosen note refs. Writes editable drawing
  data and optional SVG/PNG renditions. Local diagramming needs no account. External image sources or
  collaboration can cause network traffic, with deployment/feature-specific content and cadence unverified.
  [Excalidraw user material](#s44)

#### Build sheet

- NoteCraft L3 `element.object@1` and L2 `ui.page@1` with host canvas and `tool.pointer@1` where offered.
  Kernel editing/layout, host rendering. Scoped `document.read`, `document.edit`, `files` per chosen
  image/output. Use `io.exporter@1` for explicit formats. Record source plus visible/accessibility fallback.
  [Kinds §2.12](../kinds.md#212-elements) [UI §§4–6](../ui.md#4-canvas)
  [NoteCraft §2](../apps/notecraft.md#2-kinds-hosted-and-slots)

#### Verdict

**Buildable with a named loss.** A bounded diagram with an embedded or static fallback fits. Full workspace editing,
cross-note embeds and externally shared drawing sessions need G-OFN-04, G-OFN-05 and G-OFN-09.

### N7 · Git for Obsidian (new NoteCraft row)
#### Anatomy

1. Connect an existing repository or initialize a vault for version history. Stage and commit edits.
2. Optionally pull, push and configure automatic backup/sync. Reconcile conflicts with other editors.
3. Markdown and committed history remain in the repository without the plugin. [Git plugin directory guide](#s45)

#### Needs

- Local repository, tracked note and attachment files, index, ancestry and branch state. Commit can be offline.
  Pull/push needs a remote and its credentials. Push transfers selected commits, reachable objects required by
  the remote plus ref metadata on request or configured schedule. [Git plugin](#s45)

#### Build sheet

- L2 `job@1`, `command@1`, `ui.panel@1` for reviewed diff, using `files` for the exact chosen root and
  `document.edit` only for app-owned transactions. Kernel parsing for local read-only history or staged snapshots.
  A full repository writer should be a qualified host service. No guest executable, SSH key or raw remote.
  [NoteCraft §4](../apps/notecraft.md#4-evaluation-integration)
  [Permissions §§6, 9](../permissions.md#6-files-and-private-data)

#### Verdict

**Buildable with a named loss.** Local inspected snapshots/history are feasible. Full local write and host
conflict mediation need G-OFN-09. Remote sync also needs G-OFN-01 and explicit subscription/transport decisions.

### N8 · Spaced Repetition for Obsidian (new NoteCraft row)
#### Anatomy

1. Encode flashcards or study notes in Markdown. Group decks by tag or folder, reveal answers and grade recall.
2. The plugin computes the next due date and persists scheduling state. Plain source notes remain readable.
   [Spaced Repetition directory and documentation](#s46)

#### Needs

- Selected deck, prompt/answer, current schedule and rating, effective day and algorithm parameters.
  Local scheduling needs no remote account or data transmission. External vault synchronization is separate.
  Stable card identity matters when an edit moves or duplicates a card. [Spaced Repetition](#s46)

#### Build sheet

- L2 `ui.panel@1` or `ui.page@1` for study and `command@1` for a rating, optional NoteCraft L3
  `element.widget@1` for a card. Kernel scheduling. Scope `document.read`/`document.edit` only to the
  selected deck. Persist review data with card ID and qualified source anchor or as its placement state.
  [NoteCraft §§2, 6](../apps/notecraft.md#6-persistence) [Kinds §§2.8, 2.12](../kinds.md#212-elements)

#### Verdict

**Buildable.** Selected-deck review with local persistent state fits. A vault-wide due list needs G-OFN-05.

### N9 · Obsidian Web Clipper (new NoteCraft row)
#### Anatomy

1. Open a page in the browser, select/highlight content, apply a clipping template and add the result to a vault.
2. Optional Interpreter sends the chosen context and all template prompts in one call per Interpret action.
3. The result is stored as a local note. The base clipper and separate AI path have distinct data flows.
   [Clipper docs](#s81) [Interpreter](#s82)

#### Needs

- A loaded browser page, selected HTML or text, URL, title, optional assets, template and chosen vault target.
  Base clipping saves locally according to Obsidian. Page loading and uncached assets need internet, but a
  captured artifact can be imported offline. With a cloud model, Interpreter submits page context (default
  full HTML) and prompts. A local model can keep that request on-device. [Clipper](#s81) [Interpreter](#s82)

#### Build sheet

- L2 `io.importer@1`, `command@1`, and clip library `ui.panel@1`. Kernel sanitization and conversion.
  `files` for picked capture, `document.edit` for one target page. Persist source/provenance as inert values
  and admitted content natively. `transfer` only where the host offers the exact source and recipient.
  [NoteCraft §4](../apps/notecraft.md#4-evaluation-integration) [Permissions §9](../permissions.md#accounts-and-the-web)

#### Verdict

**Buildable with a named loss.** Picked local capture works. Browser one-click capture needs G-OFN-13, and hosted
Interpreter needs G-OFN-01. Craft Anything may import a captured evidence file without giving guests DOM access.

### N10 · Copilot for Obsidian (new NoteCraft row)
#### Anatomy

1. Choose a model and input scope. Chat about an active note or select deeper vault-grounded search.
2. Review the answer or rewrite, optionally use supported tools, and retain explicit content in notes.
3. A model endpoint, local index and chat history are separate from the authored note. [Copilot docs](#s83)
   [Local models](#s84)

#### Needs

- Hosted chat sends prompt, admitted note passages and possibly conversation context per turn. Embedding can
  separately send indexed note chunks to a hosted embedding provider at index/update. The local-model path
  requires local model resources and endpoint. Exact defaults, data retention and index refresh cadence depend
  on configuration and are unverified. Offline inference needs all selected models/resources local. [Copilot docs](#s83)
  [Local models](#s84)

#### Build sheet

- L2 `text.completion@1` and `ui.panel@1`, with `inference@1` and `asset.model@1` for qualified
  local selection models. Respect distinct `document.read` and `document.propose` scopes, and `network`
  for each independently reviewed hosted embedding or chat. Kernel retrieval over authorized projections only.
  Compute §9 admits fixed tensors and a small operator set. General token generation and embeddings need
  separately qualified inference. [Compute §9](../compute.md#9-host-services) [Kinds §2.6](../kinds.md#26-providers)

#### Verdict

**Buildable with a named loss.** Local rule-based suggestions and reviewed text operations. Live indexing needs
G-OFN-05, model-server bridges G-OFN-16, useful multi-source retrieval and generation G-OFN-14, and
hosted endpoints G-OFN-01. Returned text has no tool authority.

## 4 The rest of the inventory

Ranges are inclusive. The 24 linked rows appear in §3. Each of the remaining 476 appears once below.
B = Buildable, L = Buildable with a named loss, X = Blocked. Verdicts apply to the workflow in the class
column and its target host. Native or adjacent cases classify the portable workflow, without promising binary
or service compatibility. A named loss limits the supported subset described in the class.

| Class and scope | Row IDs | Kinds and extensions | Verdict / gaps |
|---|---|---|---|
| Offline text checks / local rule subset of hosted proofing and translation | WC002, WC004–014, WC016–020 | `text.checker`, `text.completion`, `inference@1`, `ui.panel` | L · G-OFN-01, 03, 14 |
| Citation and authority from picked library, without live vendor services | WC023–036 | `cite.source`, `element.field`, `command` | L · G-OFN-01, 04, 16 |
| Review, tracked changes, collaboration or enterprise rights | WC037–048, WC050–052, WC054, WC058, WC060 | `doc.checker`, `workspace@1`, `command`, `ui.panel` | L · G-OFN-01, 04, 09, 14 |
| Selected text difference and local find/replace | WC049, WC059 | `command`, `preview@1`, `ui.panel` | B |
| Remote signatures | WC055, WC057 | `command`, `job`, `ui.page` | X · G-OFN-01, 13 |
| Templates and assembly with local typed fill | WC061–067, WC075–076 | `asset.template`, `asset.source`, `data.connector`, `command`, `batch@1` | L · G-OFN-01, 09, 12 |
| Local rich structure authoring or macros, partial format fidelity | WC068–074 | `command`, `preview@1`, `asset.macro` | L · G-OFN-04, 08 |
| Linked assets and diagrams, snapshot/import workflow | WC077–079, WC081 | `asset.source`, `element.object`, `command` | L · G-OFN-01, 04, 09 |
| Local QR image placement | WC082 | `command`, `element.object` | B |
| Accessible checking, export and reading. Partial format, TTS or assistive compatibility [Workflow](#s87) | WC080, WC083–091, WC093–100 | `doc.checker`, `document.propose` permission, `io.exporter`, `element.field`, `baseline@1`, `command` | L · G-OFN-04, 11, 14 |
| Local statistics, forecasts, charts and formula toolboxes with reduced limits | GC001, GC013–014, GC016–017, GC021, GC030, GC032–036, GC038 | `table.function`, `async@1`, `job`, `element.chart` | L · G-OFN-02, 10, 15 |
| Workbook data model, local snapshots with missing pivots/scene or retired graph service | GC004, GC010–011, GC018, GC037, GC100 | `data.connector`, `ui.page`, `element.chart` | L · G-OFN-01, 10, 15 |
| Workbook inspection and comparison with scoped formula graph | GC005–006, GC078–081, GC083–088 | `doc.checker`, `workspace@1`, `ui.panel` | L · G-OFN-04, 13, 15 |
| Native or hosted programming, deterministic portable steps only | GC007–009, GC062–063, GC065–068 | `command`, `asset.macro`, post-core `scripts@1` | L · G-OFN-08, 15 |
| Local currency conversion with fixed rates | GC012 | `table.function` | B |
| Hosted AI and automation | GC015, GC061, GC098–099 | `text.completion`, `command`, `job` | X · G-OFN-01, 06, 08, 14 |
| Workbook trial engines and model optimization | GC020, GC022–029 | `job`, `table.function`, `ui.page` | X · G-OFN-02 |
| Licensed data feeds | GC040–045 | `data.connector`, `table.function` | X · G-OFN-01, 06 |
| Database/enterprise integration, picked snapshots instead of live refresh/write-back | GC046–060 | `data.connector`, `batch@1`, `job` | L · G-OFN-01, 06, 10 |
| Local range utilities, workbook UI/export with reduced offer | GC070, GC072–077, GC095–097 | `command`, `preview@1`, `batch@1`, `io.exporter` | L · G-OFN-04, 08, 15 |
| Linked or hosted chart authoring, local renditions | GC089, GC091–094 | `element.chart`, `data.connector`, `ui.inspector` | L · G-OFN-01, 06, 09 |
| CRM, outreach and connected storage or workflow services | MA002–014, MA016–021, MA038–048 | `data.connector`, `command`, `ui.panel` | X · G-OFN-01, 07 |
| Online meetings and scheduling / time tracking services | MA023–027, MA029–032, MA034–037 | `command`, `job`, `data.connector` | X · G-OFN-01, 07 |
| Remote signature and artifact service. Local PDF/attachments only | MA049–051 | `io.exporter`, `command`, `job` | L · G-OFN-01, 13 |
| Writing and translation. Local proofing subset | MA052–057 | `text.checker`, `text.completion`, `inference@1` | L · G-OFN-01, 03, 14 |
| Polls/signatures. Local static template, without shared delivery or sync | MA058, MA060–064, MA096 | `asset.snippet`, `command`, `ui.panel` | L · G-OFN-01, 07 |
| Reporting, security protocols and transport policy. Local advisory only | MA065–072, MA074–076, MA080–083, MA089–093 | `doc.checker`, `hook.check`, `hook.event`, `command` | L · G-OFN-01, 07 |
| Native send timing or guest-controlled dispatch/gate | MA033, MA077, MA085, MA087–088, MA100 | `command`, `hook.event`, `job` | X · G-OFN-07, 08 |
| Local text, appointment proposals, safe import/print or scoped flags | MA078–079, MA084, MA086, MA094–095, MA097–099 | `asset.snippet`, `command`, `doc.checker`, `io.importer`, `io.exporter` | L · G-OFN-04, 07, 13 |
| Notebook macro suites and arbitrary script automation, native steps only | NC001–004, NC012, NC020, NC042, NC044–051, NC056–068, NC075–089 | `command`, `asset.macro`, `preview@1`, post-core `scripts@1` | L · G-OFN-05, 08 |
| Remote notebook batching, diagram/office links and document destinations | NC005, NC009–011, NC013–017, NC019, NC032–033 | `data.connector`, `command`, `job` | X · G-OFN-01, 05, 09, 13 |
| Scoped bookmark, search, calendars and navigator | NC006–007, NC021, NC024–025, NC029, NC041, NC043, NC097 | `ui.panel`, `command`, `asset.template` | B |
| Diagram, table, ink and recognition. Static or bounded local subset | NC008, NC018, NC022, NC026, NC035–040, NC090–095 | `job`, `command`, `element.object`, `inference@1` | L · G-OFN-04, 05, 14, 15 |
| Local styling, snippets and notebook generation | NC023, NC030, NC053, NC096, NC098–099 | `asset.theme`, `asset.snippet`, `asset.template`, `command` | B |
| File import and clipping. Picked supported subset | NC031, NC034, NC054, NC072 | `io.importer`, `command` | L · G-OFN-04, 13 |
| Note comparisons, reminders, links and summaries without live vault index | NC027–028, NC052, NC055, NC069–071, NC073–074, NC100 | `doc.checker`, `job`, `ui.panel`, `hook.event` | L · G-OFN-05, 09 |
| Code style, formatter and syntax diagnostics. Selected file subset | CA001–008, CA017–019, CA024–025, CA037, CA041–043, CA052–054 | `text.checker`, `doc.checker`, `command`, `document.propose` permission | L · G-OFN-05, 08, 14 |
| Language servers, completion and semantic edges. Local selected-file subset | CA009–016, CA046–051, CA056–057 | `text.completion`, `inline@1`, `doc.checker`, `workspace@1` | L · G-OFN-05, 08, 14 |
| Version history and Git interaction. Picked artifacts only | CA020–023 | `io.importer`, `ui.panel`, `doc.checker` | L · G-OFN-05, 09 |
| Document helpers, rendering, diagrams, bookmarks and project navigation. No live editor or workspace canvas | CA026–036, CA038–040 | `command`, `ui.panel`, `io.importer`, `io.exporter` | L · G-OFN-04, 05, 08, 13 |
| Themes and static templates/snippets | CA044–045, CA055 | `asset.theme`, `asset.snippet`, `asset.template` | L · G-OFN-04, 12 |
| Selected data and evidence viewers, imported reports | CA058–065, CA069, CA072–075, CA077–079, CA081, CA083 | `io.importer`, `doc.checker`, `ui.panel`, `ui.decorations` | L · G-OFN-05, 13, 14 |
| Runtime evidence collection, browser tooling, external runner. Import evidence only | CA066–068, CA070–071, CA076, CA080, CA082, CA084–085 | `job`, `doc.checker`, `io.importer` | L · G-OFN-08, 13, 14 |
| Generators and design automation. Reviewed local templates/macros only | CA086–100 | `asset.template`, `asset.macro`, `command`, `preview@1`, `job` | L · G-OFN-08, 09, 12 |

## 5 Capability matrix

| Distinct need | Products | Contract or gap |
|---|---|---|
| Committed text windows, locale, composition, grapheme anchors and latest-only revision | W1, W2, W6, W8, W10, M6, N10 | [WordCraft §4](../apps/wordcraft.md#text-input-and-scheduling), [Document API §§3–4, 7.5](../document-api.md#75-text) |
| Keystroke latency and a separate budget for inline first token | W1, W2, W10, M6 | [Kinds §§1.7, 2.6](../kinds.md#17-performance-classes-and-budgets), [WordCraft §4](../apps/wordcraft.md#text-input-and-scheduling) and G-OFN-03 for online |
| Findings, text or structural proposals, user review and one undo | W1, W2, W6, W8, W10, G9, M4, M6, N10 | [Document API §6](../document-api.md#6-propose-a-fix), D30 |
| Whole authorized story/structure, cross-doc and incomplete coverage | W6, W10, G9, M6, N1, N10 | [Kinds §2.6](../kinds.md#26-providers), [Permissions §2](../permissions.md#documentread) and G-OFN-04, 05, 14, 15 |
| Live cluster and field bindings, locator/style, bibliography | W3, W4 | [Kinds §§2.6, 2.12](../kinds.md#212-elements), [WordCraft §4](../apps/wordcraft.md#fields-citations-and-merge) |
| Foreign field and equation conversion, measured and readable fallback | W3, W4, W5, N6, N8 | [Persistence §§4, 11](../persistence.md#4-fallbacks-by-kind) and G-OFN-04, 11 |
| Exact named operations and account credentials | W1–2, W4–5, W7–10, G6–7, G10, M1–6, N7, N9–10 | [Permissions §§2, 4, 8–9](../permissions.md#9-network-local-services-and-devices) and G-OFN-01 |
| Background egress, current resource lease and visible cadence | W1, W2, G6, M1–2, M6, N7, N10 | O1, G-OFN-03, 06–07, 09 |
| Named local companion service with exact operation and typed projection | W2–3, N10 | [Permissions §9](../permissions.md#local-services-and-devices) and G-OFN-16 |
| Scoped notebook index, referential identity and provenance | N1, N3, N6, N8, N10 | G-OFN-05 |
| Math/chemistry syntax, baseline, alt text and math font trust | W5 | [Kinds §§2.12, 3.2](../kinds.md#32-additions-and-the-extension-list) and G-OFN-11 |
| Template interview, repeated/conditional logic, answers, preview and merge | W7, M3, N2, N5 | [Kinds §§2.7, 2.10, 2.13](../kinds.md#27-command), [WordCraft §4](../apps/wordcraft.md#fields-citations-and-merge) and G-OFN-12 |
| Explicit files, versioned jobs and separate staged artifact publication | W5, W7–9, G1–2, G7, M3–4, N2, N6–7, N9 | [Document API §§5, 10](../document-api.md#5-edit-once), D26 and G-OFN-13 for external handoff |
| Protected letters/artifacts, signing provider receipts and recipient key policy | W9, M1, M3–5 | [Permissions §§8–9](../permissions.md#8-revocation-and-publication) and G-OFN-07, 13 |
| Typed range values, input vs formula vs error, spill protection and scope | G1–7, G9–10, M3 | [Document API §7.6](../document-api.md#76-table), [GridCraft §§3–4](../apps/gridcraft.md#3-document-api) |
| Pure sync calc, batching, dependency edges and volatile context | G4–6, G10 | [Kinds §2.4](../kinds.md#24-value-processors), [GridCraft §4](../apps/gridcraft.md#recalculation-and-cache) |
| One completion with pending signaled, cancellation and stale generation handling | G6, G10 | [GridCraft §4](../apps/gridcraft.md#async-and-streaming), `async@1` and G-OFN-06 for repeated values |
| Repeatable private trials, ordered seeds, quotas and atomic final acceptance | G3, G5 | G-OFN-02 |
| Refreshable snapshot, preview, row keys, freshness and atomic load | G6–8, M1 | [Kinds §2.6](../kinds.md#26-providers), [GridCraft §4](../apps/gridcraft.md#connectors-solver-and-audit) |
| Native query connectors, source-specific credentials and no unauthorized folding | G7 | G-OFN-10 |
| Stable chart series, marks, accessible native fallback and link leases | G5, G8, N6 | [Kinds §2.12](../kinds.md#212-elements), [UI §5](../ui.md#5-viewport-integration), G-OFN-09 |
| Formula graph, scoped dependencies and structural workbook tools | G1–3, G5, G7, G9 | [Document API §7.6](../document-api.md#76-table) and G-OFN-02, 15 |
| Mail body/recipient split, calendar intervals and native Send confirmation | M1–6 | [MailCraft §§3–4](../apps/mailcraft.md#3-document-api), G-OFN-07 |
| Deterministic, bounded data transforms or separately authorized script | G7, G10, N1–2, N9 | [Kinds §3.2](../kinds.md#32-additions-and-the-extension-list), O4 and G-OFN-08 |
| Stable cross-note source action after a stale query | N1, N3, N6–8, N10 | [NoteCraft §4](../apps/notecraft.md#4-evaluation-integration), D25 and G-OFN-05, 09 |
| Notebook dates, drag/reorder, drawing and study UI | N3–6, N8 | [UI §§3–6](../ui.md#3-widget-and-layout-catalogue), [NoteCraft §2](../apps/notecraft.md#2-kinds-hosted-and-slots) and G-OFN-04, 05 for live embeds |
| Source-bounded model context and provenance, embeddings separate from chat | W1–2, W8, W10, M6, N9–10 | [Compute §9](../compute.md#9-host-services), G-OFN-03, 14 |
| Browser selection-to-app capture with no ambient credential | N9 | [NoteCraft §4](../apps/notecraft.md#4-evaluation-integration) for files and G-OFN-13 |
| Missing plugin, open without executing, retained native edits or stale fallback | All | [Persistence §§4–6](../persistence.md#4-fallbacks-by-kind), D24 |

## 6 Ranked gaps

Rank combines workflow impact, number of directly affected teardowns, and whether a later phase already exists.
IDs in the product and matrix rows name the same contracts. Product calls remain with the owner.

| Rank / gap | What breaks and principal products | Smallest change | Owns / size / owner decision |
|---|---|---|---|
| 1 · G-OFN-01 | Branded cloud operations blocked in W1, W8–10, G6, M1–2, M4–6. Hosted features lost in W2, W4–5, W7, G7, G10, M3, N7, N9–10 | Implement the qualified one-use broker with per-operation grants and receipts. Rejection before DNS, grant checks before send and publish, and no ambient authority. Prove that search/preview/health checks cannot bypass review | Permissions §§4, 8–9 and engine / large / yes |
| 2 · G-OFN-02 | G3/G5 cannot run a real workbook solve or simulation | Specify a host Table trial service for permitted `job` entries. Bind workbook generation, allowed variables and objective projections, deterministic recalc/time/seed, trial quotas, typed pending/errors, cancellation and final acceptance. Close before live publish | Document API §7.6 and GridCraft §4 / large / yes |
| 3 · G-OFN-03 | Live hosted W1/W2 and M6 workflows exceed one-use review and normal typing/arrival budgets | Keep O1 off. If approved later, add a separate session-specific live mode with explicit scope, excluded stories, rate/bytes, visible status and revoke. Qualify queue latency/age and stale-drop behavior from commit to displayed finding | Permissions §9 and text driver / large / yes |
| 4 · G-OFN-04 | W3/W4/W5 lack foreign-object equivalence and W6/N6 need durable structure and round trips | Centralize native/foreign field, shape and tracked structure adapters. Preserve opaque identity and rendition, stage recognized conversion, handle copy/undo/export. Test open/edit/save and related field sets with missing plugin | Document API §7.5 and Persistence §§4, 11, 14 / large / yes |
| 5 · G-OFN-05 | N1, N3, N6, N8 and N10 need stable admitted indices | Add a host notebook index with paged typed metadata, stable note/block/task IDs, dependency invalidation and guarded source actions. Scope before indexing, query and result projection | NoteCraft §§3–4 and Document API §§3–4 / large / yes |
| 6 · G-OFN-06 | G6 and externally fed G10 lose repeated quote/data updates after broker approval | Add a separately approved host subscription that publishes coalesced complete typed snapshots, with rate, stale policy, entitlement/export rule, replay capture and generation checks. Feed an existing `table.function` explicit inputs | GridCraft §4 and Permissions §9 / large / yes |
| 7 · G-OFN-07 | M1–6 lose send-bound logging, scheduling sync, campaign delivery, protected send or automatic workflow | Keep dispatch host-owned. If chosen, define exact reviewed native operations for a frozen payload and durable receipt, plus product-specific key operations or scheduling scope. Keep tracking off unless separately decided. A `hook.check` only advises | MailCraft §§3–4 and Permissions §8 / large / yes |
| 8 · G-OFN-08 | G10 and N1/N2 lose third-party user-code compatibility | Define a post-core interpreter allowlist for `scripts@1` and narrow host calls. Bind script origin and digest, scope, explicit execution/trigger, fuel, time and effects. Avoid arbitrary OS subprocess, Python packages and shell compatibility | Kinds §3.2 and decisions O4 / large / yes |
| 9 · G-OFN-09 | G8 loses live link. N6/N7 lose sharing/sync and consistent host writes | Design separately admitted native bindings/sync leases and durable conflict receipts. Use destination-typed snapshots. Define origin, publish bounds, conflicts and revocation, independent of one-time `transfer`. Git history, managed sync and public publishing have distinct publication scope | Document API §11, Persistence §13, NoteCraft §4 / large / yes |
| 10 · G-OFN-10 | G7 remote SQL and cross-source folding disappear | Use a qualified host database service with pinned shape and credentials and a typed step plan. Review source-to-destination fields for folding, fail closed when authority differs, keep old snapshot on error | GridCraft §4, Permissions §9 / large / yes |
| 11 · G-OFN-11 | W5 cannot port arbitrary licensed math fonts with accessible semantics | Define document-scoped vetted math font resources and semantic math renderer/accessible export and require pinned metrics and fallback. Do not activate system fonts | Compute §9, UI §11 and Persistence §4 / medium / yes |
| 12 · G-OFN-12 | W7/N2 cannot exchange reusable branching interview templates | Add bounded data-only prompt and condition/repeat schema, versioned answers and validation. Render with ordinary `ui.page` plus native template ops | Kinds §§2.7, 2.13 and WordCraft §4 / medium / yes |
| 13 · G-OFN-13 | W8/W9 lose whole-document transport and N9 loses direct capture | Add separately scoped host artifact handoffs. Browser publishes a user-picked sanitized snapshot to the native importer. Service sends bind one artifact digest, account/destination, explicit bounds and output validation. Ordinary broker metadata operations stay separate | Permissions §§6, 9 and Document API §10 / large / yes |
| 14 · G-OFN-14 | W10/M6/N10 lose entitled grounding, retrieval or usable local generation | Define a host-held scope-index/model input, output progress/limits and provenance, with separately admitted embeddings, retrieval and generation. Prove withholding at both indexing and retrieval and discard revoked results | Compute §9, Permissions §2 and host plans / large / yes |
| 15 · G-OFN-15 | G1/G2/G9 lose workbook-range and structural parity | Offer individual typed sheet operations and dependency/privacy relations. Model names, formula ownership, edges, affected spills, sheet order and ordinary native undo. Drive tests through registered commands | Document API §7.6 and GridCraft §§3–4 / medium / yes |
| 16 · G-OFN-16 | W2/W3/N10 cannot bind an installed language service, reference manager or model server in core | Qualify named local-service operations with exact worker lifetime, checked peer/service identity, explicit payload, and no inherited account or guest authority to initiate a subsequent send. Existing app-owned integrations retain their own policy | Permissions §9 and the host service catalog / medium / yes |

**Draft inconsistencies.** [Kinds §2.4](../kinds.md#24-value-processors) names NoteCraft as a `table.function`
host, while [NoteCraft §2](../apps/notecraft.md#2-kinds-hosted-and-slots) excludes it. Kinds §3.2 lists
`table.fork` and GridCraft §4 describes the candidate seam. Document API §7.6 lacks the callable contract
(G-OFN-02). Kinds §2.12 promises cross-app refresh via a transfer link. Permissions §2 grants one typed transfer.
[Requirements H33](../research/requirements.md#h33--mathtype-wc092-dk-dc) still calls inline
metrics missing. Kinds §3.2 registers `baseline@1`. Font and interoperability gaps remain. Kinds §3.1 omits
core text/number questions and angles under `prompts@1`. D45 specifies those inputs. The WordCraft online proof
uses the broker admission and cadence restrictions.
[WordCraft §8](../apps/wordcraft.md#online-proof-after-the-broker-ships)
[Permissions §9](../permissions.md#network-broker) [Decision O1](../decisions.md#left-for-the-owner)

## 7 Author experience

| Port | Straightforward | Main cost and release bar |
|---|---|---|
| Grammarly | Reuse a rule engine and host-provided card model | Rebuild data pathway and editor adaptation. They need measured typing latency, range compatibility, revocation tests and an explicitly opted-in service model before selling live parity |
| Zotero | Format captured bibliographic records and design search UI | Stable field round trips through DOCX, undo, cross-file copy and mixed citation styles. A vendor cannot support disappearing bibliographies or silently detached clusters |
| @RISK | Port sampling and statistical CPU routines | Private trial semantics, seed/scenario reproducibility, performance and reports at spreadsheet scale. A vendor cannot treat repeated live workbook edits or unversioned trial results as a compatible model |
| Bloomberg | Build a field picker and update statuses | Entitlement integration, publication/replay policy, synchronous vs stale/async distinctions and live subscriptions. Quote streaming needs an approved subscription contract and licence-aware cache distribution |
| Dataview | Port a bounded declarative query grammar and result controls | Typed index and live anchors first. Existing JS scripts are a migration burden. Vault parity requires indexed invalidations, guarded task actions and declared script rights |

## 8 What we should build first to prove this ecosystem

1. **Offline House Style.** Package one local checker and exercise edited/quoted/IME text in WordCraft and
   MailCraft. Prove zero egress, no stale card after change/revoke, and accepted fix/undo/print.
2. **Local Citation Refresh.** Pick CSL-JSON and add citations, reorder in a chapter, change style and refresh.
   Prove cluster IDs, native bibliography, copy, missing-provider reopen, explicit unlink and undo.
3. **Picked Table + Function Pack.** Refresh a CSV and run a pure spill, a seeded volatile call and a
   one-shot async call. Prove manual recalc, no side effects, late completion discard, and stale display on reopen.
4. **Draft-Only Merge.** Import a chosen recipient table, preview one draft per row and preserve local
   drafts and receipts through failure, revoke and reopen. Check that no plugin action dispatches a message.
5. **Notebook Tasks and Daily Notes.** Index only chosen scopes, update a task via its source anchor and
   insert its successor once. Rename or concurrently edit the source and prove conflict handling and no hidden counts.

## 9 Sources

Read on 12 December 2026. Product documentation, directory entries and user reports support observed workflows.
Vendor descriptions alone do not establish measured latency, traffic traces or audited privacy behavior.

- <a id="s01"></a>[Grammarly for Microsoft Office will be discontinued soon – Grammarly Support](https://support.grammarly.com/hc/en-us/articles/39983013416461-Grammarly-for-Microsoft-Office-will-be-discontinued-soon) · 12 December 2026
- <a id="s02"></a>[Can I use Grammarly offline? – Grammarly Support](https://support.grammarly.com/hc/en-us/articles/115000091011-Can-I-use-Grammarly-offline) · 12 December 2026
- <a id="s03"></a>[LanguageTool · Microsoft Marketplace](https://marketplace.microsoft.com/en-us/product/Office365/WA104381727) · 12 December 2026
- <a id="s04"></a>[How We Protect Your Privacy · Grammarly](https://www.grammarly.com/privacy) · 12 December 2026
- <a id="s05"></a>[LanguageTool Embedded HTTP Server · dev.languagetool.org](https://dev.languagetool.org/http-server.html) · 12 December 2026
- <a id="s06"></a>[Privacy Policy - LanguageTool](https://languagetool.org/legal/privacy) · 12 December 2026
- <a id="s07"></a>[Get started with MathType in Microsoft Word - Wiris](https://docs.wiris.com/mathtype-for-microsoft-365/get-started-with-mathtype-in-microsoft-word) · 12 December 2026
- <a id="s08"></a>[Litera Contract Companion product sheet](https://info.litera.com/rs/046-QLX-552/images/Contract_Companion.pdf#page=2) · 12 December 2026
- <a id="s09"></a>[Document Assembly Overview](https://help.hotdocs.com/author/current/Document_Assembly_Overview.htm) · 12 December 2026
- <a id="s10"></a>[Using the Zotero Word Plugin · Zotero Documentation](https://www.zotero.org/support/word_processor_plugin_usage?rev=1606884245) · 12 December 2026
- <a id="s11"></a>[Why isn’t Zotero detecting my existing citations? · Zotero Documentation](https://www.zotero.org/support/kb/existing_citations_not_detected) · 12 December 2026
- <a id="s12"></a>[Welcome to Copilot in Word · Microsoft Support](https://support.microsoft.com/en-us/word/welcome-to-copilot-in-word.) · 12 December 2026
- <a id="s13"></a>[Syncing · Zotero Documentation](https://www.zotero.org/support/sync?rev=1620334584) · 12 December 2026
- <a id="s14"></a>[Library Guides: Mendeley: To Microsoft Word](https://guides.lib.uw.edu/research/mendeley/bib/word) · 12 December 2026
- <a id="s15"></a>[Kutools for Excel all features list](https://www.extendoffice.com/product/kutools-for-excel/kutools-for-excel-all-features-list.html) · 12 December 2026
- <a id="s16"></a>[ASAP Utilities for Excel - Powerful Tools to Help Excel Users Save Time (English)](https://www.asap-utilities.com/features.php?lang=en_us) · 12 December 2026
- <a id="s17"></a>[Define and solve a problem by using Solver · Microsoft Support](https://support.microsoft.com/en-gb/excel/define-and-solve-a-problem-by-using-solver) · 12 December 2026
- <a id="s18"></a>[XLSTAT Zoom: How to become a PCA guru, with XLSTAT · Statistical Software for Excel](https://www.xlstat.com/news/xlstat-zoom-how-to-become-a-pca-guru-with-xlstat) · 12 December 2026
- <a id="s19"></a>[Configure Distribution](https://help-risk.lumivero.com/v8_3/en/%40RISK/1-Define/1-Distribution/Configure-Distribution.htm) · 12 December 2026
- <a id="s20"></a>[Bloomberg Excel Add-in - Bloomberg Professional Terminal - LibGuides at IMF Library](https://researchguides.worldbankimflib.org/BloombergProfessional/ExcelAddin) · 12 December 2026
- <a id="s21"></a>[Power Query SQL Server connector - Power Query · Microsoft Learn](https://learn.microsoft.com/en-us/power-query/connectors/sqlserver) · 12 December 2026
- <a id="s22"></a>[Understanding Query Evaluation and Query Folding in Power Query - Power Query · Microsoft Learn](https://learn.microsoft.com/en-us/power-query/power-query-folding) · 12 December 2026
- <a id="s23"></a>[Privacy Levels in Power Query - Power Query · Microsoft Learn](https://learn.microsoft.com/en-us/power-query/privacy-levels) · 12 December 2026
- <a id="s24"></a>[How to manage Excel links for thinkcell charts · thinkcell](https://www.think-cell.com/en/resources/manual/manage-data-links) · 12 December 2026
- <a id="s25"></a>[Introduction - PyXLL User Guide](https://www.pyxll.com/docs/userguide/udfs/introduction.html) · 12 December 2026
- <a id="s26"></a>[Excel Recalculation · Microsoft Learn](https://learn.microsoft.com/en-us/office/client-developer/excel/excel-recalculation) · 12 December 2026
- <a id="s27"></a>[Track and log emails with the HubSpot Sales Office 365 add-in · Knowledge Base](https://knowledge.hubspot.com/connected-email/track-and-log-emails-with-the-hubspot-sales-office-365-add-in) · 12 December 2026
- <a id="s28"></a>[Calendly for Outlook · Microsoft Marketplace](https://marketplace.microsoft.com/en-us/product/wa104381446) · 12 December 2026
- <a id="s29"></a>[How to connect your Office 365 or Outlook.com calendar · Calendly Help](https://calendly.com/help/how-to-connect-your-office-365-or-outlook-com-calendar) · 12 December 2026
- <a id="s30"></a>[Best Outlook Mail Merge - Mailmeteor for Outlook](https://mailmeteor.com/products/microsoft-outlook) · 12 December 2026
- <a id="s31"></a>[Getting Started with the Virtru for Outlook 365 Add-in (User Guide) – Virtru](https://support.virtru.com/hc/en-us/articles/25511184496791-Getting-Started-with-the-Virtru-for-Outlook-365-Add-in-User-Guide) · 12 December 2026
- <a id="s32"></a>[Scheduling meetings with the Outlook add-in](https://support.zoom.com/hc/en/article?id=zm_kb&sysparm_article=KB0062925) · 12 December 2026
- <a id="s33"></a>[Frequently asked questions about Copilot in Outlook · Microsoft Support](https://support.microsoft.com/en-gb/outlook/frequently-asked-questions-about-copilot-in-outlook?nochrome=true) · 12 December 2026
- <a id="s34"></a>[Prioritize my inbox · Microsoft Support](https://support.microsoft.com/en-us/outlook/copilot-outlook/prioritize-my-inbox) · 12 December 2026
- <a id="s35"></a>[Obsidian Community](https://community.obsidian.md/) · 12 December 2026
- <a id="s36"></a>[How many plugins do you use in Obsidian, and what’s the best plugin you've ever used in Obsidian !](https://www.reddit.com/r/ObsidianMD/comments/1hsrq71) · 12 December 2026
- <a id="s37"></a>[Structure of a Query - Dataview](https://blacksmithgu.github.io/obsidian-dataview/docs/query/queries/) · 12 December 2026
- <a id="s38"></a>[Overview - Dataview](https://blacksmithgu.github.io/obsidian-dataview/docs/api/intro/) · 12 December 2026
- <a id="s39"></a>[Settings - Templater](https://silentvoid13.github.io/Templater/settings.html) · 12 December 2026
- <a id="s40"></a>[System Commands - Templater](https://silentvoid13.github.io/Templater/user-functions/system-user-functions.html) · 12 December 2026
- <a id="s41"></a>[Kanban - Obsidian Plugin](https://community.obsidian.md/plugins/obsidian-kanban) · 12 December 2026
- <a id="s42"></a>[Introduction - Tasks User Guide - Obsidian Publish](https://publish.obsidian.md/tasks/) · 12 December 2026
- <a id="s43"></a>[Calendar - Obsidian Plugin](https://community.obsidian.md/plugins/calendar) · 12 December 2026
- <a id="s44"></a>[Excalidraw - Obsidian Plugin](https://community.obsidian.md/plugins/obsidian-excalidraw-plugin) · 12 December 2026
- <a id="s45"></a>[Git - Obsidian Plugin](https://community.obsidian.md/plugins/obsidian-git) · 12 December 2026
- <a id="s46"></a>[Spaced Repetition - Obsidian Plugin](https://community.obsidian.md/plugins/obsidian-spaced-repetition) · 12 December 2026
- <a id="s47"></a>[Kanban view - Obsidian Help](https://obsidian.md/help/bases/views/kanban) · 12 December 2026
- <a id="s48"></a>[Introduction to Obsidian Sync - Obsidian Help](https://obsidian.md/help/sync) · 12 December 2026
- <a id="s49"></a>[Migrate from COM add-ins to web add-ins · Microsoft Learn](https://learn.microsoft.com/microsoft-365-apps/outlook/get-started/migrate-com-to-web-addins) · 12 December 2026
- <a id="s50"></a>[About the Data Visualizer add-in for Excel · Microsoft Support](https://support.microsoft.com/en-gb/visio/about-the-data-visualizer-add-in-for-excel?nochrome=true) · 12 December 2026
- <a id="s51"></a>[Download Notion Web Clipper for desktop](https://www.notion.com/web-clipper) · 12 December 2026
- <a id="s52"></a>[Notion AI security & privacy practices · Notion Help](https://www.notion.com/help/notion-ai-security-practices?indexHtmlPath=index-web-en-US-111c3d8fe8de647f) · 12 December 2026
- <a id="s53"></a>[Getting Started with the OneNote Web Clipper · Microsoft Support](https://support.microsoft.com/en-gb/onenote/getting-started-with-the-onenote-web-clipper?nochrome=true) · 12 December 2026
- <a id="s54"></a>[obsidian-kanban/MAINTAINERS.md at main · community-archive/obsidian-kanban · GitHub](https://github.com/community-archive/obsidian-kanban/blob/main/MAINTAINERS.md) · 12 December 2026
- <a id="s55"></a>[How do I insert a bibliography in my document with Mendeley Cite? · Mendeley Support Center](https://www.elsevier.support/mendeley/answer/how-do-i-insert-a-bibliography-in-my-document-with-mendeley-cite) · 12 December 2026
- <a id="s56"></a>[Does Mendeley Cite work offline? · Mendeley Support Center](https://www.elsevier.support/mendeley/answer/does-mendeley-cite-work-offline) · 12 December 2026
- <a id="s57"></a>[Activate MathType for Microsoft 365 - Wiris](https://docs.wiris.com/mathtype-for-microsoft-365/activate-the-mathtype-add-in-for-microsoft-365) · 12 December 2026
- <a id="s58"></a>[MathML Support in Microsoft 365 · Microsoft Learn](https://learn.microsoft.com/en-us/office/math/mathml) · 12 December 2026
- <a id="s59"></a>[Litera supported versions](https://www.litera.com/public_dir/customer_center_policies/supported-versions.pdf#page=1) · 12 December 2026
- <a id="s60"></a>[Assembling Documents](https://help.hotdocs.com/user/desktop/user.pdf#page=84) · 12 December 2026
- <a id="s61"></a>[Get started: DeepL for Microsoft Word – DeepL Help Center · How Can We Help You?](https://support.deepl.com/hc/en-us/articles/9851524013468-Get-started-DeepL-for-Microsoft-Word) · 12 December 2026
- <a id="s62"></a>[DeepL Privacy Policy · Protecting Your Privacy Is Important To Us](https://www.deepl.com/en/privacy) · 12 December 2026
- <a id="s63"></a>[Application Information for Docusign for Word by DocuSign, Inc. - Microsoft 365 App Certification · Microsoft](https://learn.microsoft.com/en-us/microsoft-365-app-certification/word/docusign-inc-for-word) · 12 December 2026
- <a id="s64"></a>[Data, Privacy, and Security for Microsoft Copilot · Microsoft Learn](https://learn.microsoft.com/en-us/microsoft-365/copilot/microsoft-365-copilot-privacy) · 12 December 2026
- <a id="s65"></a>[Easily find duplicates in Excel: select, hide, identify, highlight](https://www.extendoffice.com/product/kutools-for-excel/excel-find-duplicates.html) · 12 December 2026
- <a id="s66"></a>[Getting Started with ASAP Utilities for Excel](https://www.asap-utilities.com/start-here.php) · 12 December 2026
- <a id="s67"></a>[Sampling Settings](https://help-risk.lumivero.com/v8_9/en/%40RISK/2-Simulation/1-Settings/Sampling-Settings.htm) · 12 December 2026
- <a id="s68"></a>[Reproducibility](https://help-risk.lumivero.com/v8/en/%40RISK/Simulation-Process/Reproducibility.htm) · 12 December 2026
- <a id="s69"></a>[What are the Bloomberg formulas that I can use in Excel spreadsheet? - LibFAQ](https://libfaq.smu.edu.sg/faq/134746) · 12 December 2026
- <a id="s70"></a>[Refresh an external data connection in Excel · Microsoft Support](https://support.microsoft.com/en-us/excel/refresh-an-external-data-connection-in-excel) · 12 December 2026
- <a id="s71"></a>[Why does my query run multiple times - Power Query · Microsoft Learn](https://learn.microsoft.com/en-us/power-query/multiple-queries?source=recommendations) · 12 December 2026
- <a id="s72"></a>[KB0163: Charts with Excel data links don't update after I copy and paste data · thinkcell](https://www.think-cell.com/en/resources/kb/0163) · 12 December 2026
- <a id="s73"></a>[PerfectXL Risk Finder - Improve Excel models. Make them risk free](https://www.perfectxl.com/products/perfectxl-risk-finder/) · 12 December 2026
- <a id="s74"></a>[PerfectXL Risk Finder user manual](https://www.perfectxl.com/wp-content/uploads/2024/07/PerfectXL-Risk-Finder-User-Manual-v1.1.pdf#page=4) · 12 December 2026
- <a id="s75"></a>[Asynchronous Functions - PyXLL User Guide](https://www.pyxll.com/docs/userguide/udfs/asyncfuncs.html) · 12 December 2026
- <a id="s76"></a>[Real Time Data - PyXLL User Guide](https://www.pyxll.com/docs/userguide/rtd.html) · 12 December 2026
- <a id="s77"></a>[Volatile values in functions - Office Add-ins · Microsoft Learn](https://learn.microsoft.com/en-us/office/dev/add-ins/excel/custom-functions-volatile) · 12 December 2026
- <a id="s78"></a>[Tracking - Mailmeteor Support & Help](https://mailmeteor.com/docs/campaigns/tracking) · 12 December 2026
- <a id="s79"></a>[Recurring Tasks and Custom Statuses - Tasks User Guide - Obsidian Publish](https://publish.obsidian.md/tasks/Getting%20Started/Statuses/Recurring%20Tasks%20and%20Custom%20Statuses) · 12 December 2026
- <a id="s80"></a>[Daily notes - Obsidian Help](https://obsidian.md/help/plugins/daily-notes) · 12 December 2026
- <a id="s81"></a>[Introduction to Obsidian Web Clipper - Obsidian Help](https://obsidian.md/help/web-clipper) · 12 December 2026
- <a id="s82"></a>[Interpreter - Obsidian Help](https://obsidian.md/help/web-clipper/interpreter) · 12 December 2026
- <a id="s83"></a>[Copilot for Obsidian V4 · Copilot for Obsidian](https://docs.obsidiancopilot.com/) · 12 December 2026
- <a id="s84"></a>[Copilot Settings · Copilot for Obsidian](https://docs.obsidiancopilot.com/settings/) · 12 December 2026
- <a id="s85"></a>[Database views, filters, sorts & groups · Notion Help](https://www.notion.com/help/views-filters-and-sorts) · 12 December 2026
- <a id="s86"></a>[Publish your content - Obsidian Help](https://obsidian.md/help/publish/publish) · 12 December 2026
- <a id="s87"></a>[Improve accessibility with the Accessibility Checker · Microsoft Support](https://support.microsoft.com/en-us/accessibility/office-accessibility/improve-accessibility-with-the-accessibility-checker) · 12 December 2026
- <a id="s88"></a>[Outlook plug-in overview · Calendly Help](https://calendly.com/help/outlook-plug-in-overview) · 12 December 2026
- <a id="s89"></a>[Send a Document With Docusign for Word](https://support.docusign.com/s/document-item?_LANG=enus&bundleId=uvt1617134092892&language=en_US&topicId=wjc1617134399151.html) · 12 December 2026
- <a id="s90"></a>[Disabling client-side scanning and encryption in Virtru Email for Microsoft Outlook – Virtru](https://support.virtru.com/hc/en-us/articles/26428470931735-Disabling-client-side-scanning-and-encryption-in-Virtru-Email-for-Microsoft-Outlook) · 12 December 2026
- <a id="s91"></a>[Use mail merge to personalize letters · Microsoft Support](https://support.microsoft.com/en-us/word/use-mail-merge-to-personalize-letters) · 12 December 2026
- <a id="s92"></a>[CSS snippets - Obsidian Help](https://obsidian.md/help/snippets) · 12 December 2026
- <a id="s93"></a>[Templater · Obsidian directory](https://community.obsidian.md/plugins/templater-obsidian) · 12 December 2026
- <a id="s94"></a>[Dataview · Obsidian directory](https://community.obsidian.md/plugins/dataview) · 12 December 2026
- <a id="s95"></a>[Tasks · Obsidian directory](https://community.obsidian.md/plugins/obsidian-tasks-plugin) · 12 December 2026

## 10 Unverified

- Market-wide use or sales totals, current total unique installs, go-to rankings, and GoTo legacy end-of-support date.
- W1–W2 exact Word payloads, debounce, retention, offline Word-pane behavior and service latency. W3 sync cadence
  when enabled. W4 newer offline behavior, current cache behavior, and proprietary citation field encodings.
- W5 equation payloads, offline start and renewal. W6 deployment-specific scanning and licence telemetry. W7
  hosted interviews' autosave. W8–W10 precise upload stages, context, pagination and retention across editions.
- G1–G5 and G8–G9 licence/telemetry paths and performance at scale. G6 request transport, entitlement and update
  rates. G7 refresh/folding cadence per source. G10 remote function behavior depends on user libraries and services.
- M1–M6 vendor-specific attachment/Bcc/policy payloads, calendar and mailbox sync frequency, retry and retention.
  In particular, Virtru client-side and server-side deployments require separate product validation.
- N1–N10 numeric latency, scale and account behavior across forks/deployments, third-party script/model egress,
  remote sharing/repository policies, and exact proprietary AI index/update defaults.
- App offers, worker budgets, formula/model performance and format round trips remain design assumptions until
  app-level fixtures demonstrate them. Public manuals supported product paths; no apps or add-ins were run.
