# Craft Anything

Revision 2 · 12 December 2026 · D24, D26, D56–D58, D63–D68, D76, D78, D94–D95, D99, D102 and D105.

Design for project analysis, local tooling and evidence review. The reference set
comes from developer tools, accessibility tools and automation workflows.
Nothing described in this chapter is built yet.
[Pass 13](../needs/checks/publishing-contract.md#pinned-source-checks) verifies selected paths.
Other observations below are from the study.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) ·
[permissions](../permissions.md) ·
[UI](../ui.md) · [persistence](../persistence.md)

## 1. Snapshot

Craft Anything is a workbench for project creation, analysis and evidence.
The study used `46ed8278a5bfaaf09c818c95bcdfd01e856014b2`.

| Boundary | From study, not verified |
|---|---|
| Crates | `engine`, `engines`, `evidence`, `ai`, `platform` and `ui-egui`; desktop, CLI and web entry points. |
| Pins | craft-libs `763a806` for Craft UI, craft-host and format crates. UI uses Craft UI for fonts. egui fork `399fc6e`, winit `3fd7ae6`, vendored egui-wgpu for WARP. |
| Current runtimes | Wasmtime 49.0.7 component API behind `wasm-plugins`; external MCP registrations use separate configured stdio/HTTP routes. |
| Web | `apps/craft-anything-web/src/viewer.rs` is a separate viewer. Keep its artifacts read-only and inert. Desktop and headless first. |
| Commands | `crates/engine/src/registry.rs` converts `RuntimeTool`; `Engine::call_inner` routes typed requests, policy and evidence. Count actual available static and runtime tools per modality. Study has no total. |
| Model and format | Project files, workspace `Manifest` and checks in `engine/src/workspace.rs`, ledger in `engine/src/session.rs` and `project.rs`, typed `Evidence` in `crates/evidence`. |
| Editing and undo | No in-app file editor in the study. `crates/platform/src/fs.rs::write_atomic` writes one file. Multi-file commit and undo must be implemented. |
| Layout/evaluation | `crates/ui-egui/src/workbench.rs:96`, `:651`, `:890`, `:1062` fixed workbench and read-only code. Check rounds in `crates/ai/src/rebuild/kinds/mod.rs`. |

[CA source study](../../redesign/apps/craft-anything.md) ·
[Workspace adapter study](../../redesign/pair/adapters-workspace.md#craft-anything)

## 2. Kinds hosted and slots

Generate `offers/craft-anything.desktop.json` from the desktop slots below, at version `1.0` for the listed contracts.
The CLI uses the checked headless path at L2. `offers/craft-anything.web.json` records zero plugin entries for
the web artifact viewer.

| Kind | Slot | Built-in seam from study, not verified | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset`, `asset.template`, `asset.snippet`, `asset.macro` | Analysis recipes, generators and local libraries | `engine/src/workspace.rs`, `registry.rs` under `crates/` | L0 | M · inert manifests and typed inputs |
| `asset.workspace`, `asset.keymap`, `asset.locale` | Panel layout and command labels | `crates/ui-egui/src/workbench.rs:96` | L0 | L · source-pin UI qualification |
| `asset.theme` | Workbench appearance: built-in Studio and Studio Light only | `crates/ui-egui/src/theme.rs:17` | Not at L0: no user theme library | L · source-pin UI qualification once the host links one |
| `asset.dictionary`, `asset.model`, `asset.palette` | Local spellcheck, analysis and token resources | read-only code viewer and native look controls | L0 | M · bounded resources and provenance |
| `text.checker`, `text.completion` | Review chosen prose/code and preview a replacement | `crates/ui-egui/src/workbench.rs:651` | L2 | L · consistent selected read-only range |
| `doc.checker`, `hook.check` | Project Checks and delivery evidence | `crates/ai/src/rebuild/kinds/mod.rs`, `plugin_check.rs:61` | L2 | XL · typed coverage and truthful outcomes |
| `command` | Tool palette and approved slash command | `crates/engine/src/registry.rs`, `Engine::call_inner` | L2 | L · immutable registry generations |
| `data.connector`, `asset.source` | Select local evidence or token/reference libraries | `crates/engine/src/project.rs`, project view | L2 | M · typed imported evidence |
| `io.importer`, `io.exporter` | Import report or export review artifact | workspace and evidence save routes | L2 | L · validated byte formats and delivery |
| `ui.panel`, `ui.inspector` | Inspector tabs and console | `crates/ui-egui/src/workbench.rs:890`, `:1062` | L2 add, L3 extend/replace | XL · shared renderer and DockArea |
| `ui.param`, `ui.page`, `ui.status` | Check options, artifact export dialog and progress | `crates/ui-egui/src/schema_form.rs`, `jobs.rs` | L2 | M · host-owned semantic controls |
| `ui.overlay` | Read-only code gutter and evidence highlights | `crates/ui-egui/src/workbench.rs:651` | L2 | M · file revision and geometry |
| `ui.decorations` | Scoped check and file markers | `crates/ui-egui/src/evidence_ui.rs:204` | L2 | M · host owns provenance and result status |
| `job`, `hook.event` | Authorized check round and project invalidations | `run_checks_within`, `Engine::call_inner` | L2 | L · bounded jobs and filtered events |

### Extension offers

| Extension | Kind | Slot | Level |
|---|---|---|---|
| `workspace@1` | `text.checker`, `text.completion`, `doc.checker`, `command`, `job` | Selected project files and evidence | L2 |
| `inference@1` | `text.checker`, `text.completion`, `job` | Explicit local text and evidence analysis | L2 |
| `preview@1` | `command` | Pending edit in a host dialog or page | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | Reviewed local batch and headless replay | L2 |

The source viewer is read-only. `inline@1` has no caret-editing slot, and `scripts@1` is deferred under D94
and O4. There are no Processor, Element or canvas tool slots. Other unlisted kinds and extensions have no slot.

## 3. Document API

Offer `text` for selected textual files and structured text evidence. Expose the common
tree for project → admitted folders and files, check round → result, and result →
authorized evidence reference. Project file nodes carry logical name, media or language
type, content digest and revision. A check result carries rule, outcome, coverage,
candidate digest and allowed evidence anchors. Screenshot, UI tree and trace are
separate authorized evidence nodes. Limit filesystem traversal to picked roots and
scoped files. Do not include prompts, account data, VCS credentials or hidden paths.
Never follow a symlink or reference out of the grant.

The common document transaction edits the project manifest, check recipes, provenance and scoped evidence.
File changes use the [patch operation](../sdk.md#75-app-commands). A text replacement carries an exact UTF-8 range and expected old digest.
A generated file carries a checked relative destination and expected absence. Require the exact picker authority
for every target. File renames and deletes stay in native project tools.

Stage every file on the destination volume, review the patch and commit any associated document transaction.
Then recheck authority and publish the file set as one `Publication` (D26 and D76). Use `Publish::AllOrNone`
for a coherent patch or generated project. Each file has a `Receipt`. Restore reviewed overwrites
only while the exact installed versions still match. Preserve third versions, fence unresolved
targets and report incomplete rollback. Keep any committed document change in history with
the file outcome visible alongside it.
Document Undo affects document state. A separate reviewed file restoration may use retained versions and
requires fresh target checks and publication. Retry reconciles the original receipts first.

At implementation, count initialized `ToolSpec` entries per modality and origin.
Use Query, Edit and Job classes and Normal, Management, Core and Internal marks.
Keep view actions and broker-mediated artifact operations separate. Verify exact names
at the pin. Ordered high-value workflows follow.

| Priority | Native workflows in order | Plugin form |
|---|---|---|
| 1–4 | Select project; Read manifest summary; List scoped files; Read selected text | Brokered scope and typed identity |
| 5–8 | Query project language; Show file; Open read-only artifact; Show source evidence | View versions without raw path authority |
| 9–12 | Run check; Stop check; Read result; Compare check rounds | Bounded checks and typed outcomes |
| 13–16 | View screenshot; Inspect accessibility tree; Import an evidence report; Export review | Scoped local evidence with manifest |
| 17–20 | Preview text replacement; Prepare template files; Publish reviewed changes; Restore file versions | Exact patch with native approval, publication journal and conflict handling |

Raw process, agent, model, browser-control, external MCP, approval and global
settings operations stay outside guest dispatch. Host commands can produce
authorized evidence through their own existing policy.

## 4. Evaluation integration

1. Freeze candidate and selection after a host action. Capture allowed file handles,
   complete content digests, available evidence fixtures, input schema and check policy.
   Project UTF-8 windows or typed text/raster/tree data. Keep file identities opaque.
2. Resolve the enabled entry from owned descriptors in the same registry generation used
   by desktop, CLI and inbound MCP. Preserve `Engine::availability`, modality and
   Clean Room policy. Gate admission, read, response and publication separately.
3. Use the same checked dispatch in `PluginJudge`. The pinned
   `plugin_check.rs:61` records a pass when evaluation could not run.
   Use existing outcome types where possible and represent failed, inconclusive,
   unavailable and canceled separately. Do not mark a failed execution or truncated
   input as passing. Preserve which required evidence was unavailable.
4. Validate schema, work, evidence anchors and completeness. Record evidence tied to
   the exact candidate and admitted files. Imported evidence remains attributed import.
   A package's result is an evaluation observation; the host stamps whether the
   check ran and whether independently collected evidence supports the claim.
5. A local `Connector { schema, pull }` pages selected evidence records with their source revision and
   honors cancellation between pages. A selected file change retires pending outputs and marks dependent evidence
   stale. Unrelated edits can retain a result only when the complete dependency set proves it is unaffected.
   Fixture observations and native accessibility data keep their own provenance. Re-run on an explicit new snapshot.
6. Show a host-rendered patch from the reviewed plan. If a command uses a draft-bound page, it opens the page
   as its last act. The host holds the draft until OK or Cancel. Commit and publish in the order in §3.
   Recover the broker journal before allowing another publication to the affected targets. A conflict with an
   out-of-band edit requires review. Preserve the identity of the file as well as its bytes.

| Boundary | Format and handling |
|---|---|
| Project analysis | Selected UTF-8 and typed manifests; evidence is a versioned typed observation with provenance, input/candidate digest and anchor. |
| Reports and previews | Bounded SARIF, coverage JSON, trace and captured UI tree projections. Never interpret imported HTML or instructions as controls. |
| Cache | Key by exact entry, schema, modality, granted projection, full inputs and candidate hash. Keep pending/failed outside success cache. |
| Native record and recovery | Save committed project state, exact evidence and journal. Read-only web viewer renders a selected native snapshot. |
| Artifact import/export and CLI | Host picks bytes/format and paths. Render reports, copied evidence, output directory or viewer bundle from one checked, admitted identity. |
| Clipboard, screenshots, print or PDF | Native copy versus Delivery for foreign forms; strip evidence outside the chosen projection. Print/export support in the current app is unverified. Apply the output gate when offered. |

No check can transform external tool output into new authority.
When two findings quote one report, both link to the same source observation. A
second quotation cannot turn that report into an independent check. A package reads
previously captured local evidence, selected files and owned settings. Remote report and hosted schema reads
wait for D67. Remote agent actions and external MCP servers remain outside the package API.

### Check coverage and reuse

Before resolving plugins, the host freezes each required rule, variant, version, settings,
target and evidence requirement from the selected policy. Preserve missing rules in the
roster. Optional diagnostics cannot replace them. An empty required roster means **no
checks requested**. Never display it as a successful evaluation.

- Capture only admitted dependencies. Exclude private requests, host records and hidden
  entries before collecting names, sizes, counts or hashes for the guest. An unreadable
  required directory, skipped depth, undecodable required file, partial capture or exhausted
  budget makes coverage incomplete. Keep the undisclosed reason host-side. A project
  opening at the application root must still omit the host manifest and private records.
- Bind every result to its unique required slot, package and module digests, entry, schema,
  execution policy, modality, source identity, admitted content digests, observation origins,
  field masks, grant epochs and candidate. A host stamp proves dispatch and completeness
  of the requested evidence. It cannot prove a guest's assertion is true. Keep a reported
  pass distinct from independent confirmation under the policy. Two references to one
  observation supply one witness. Missing, duplicate or unexpected required results prevent
  a pass. Preserve actual failures alongside incomplete coverage and cancellation.
- Check the same snapshot before accepting or reusing results. A change during evaluation
  makes the result stale. Never key it to a later scan. Cache only complete policy-satisfying
  results with a closed dependency set under current authority. For directory membership
  record ordered membership as well as contents. Handle generated outputs separately as
  verified products of that run. Require fresh execution when dependencies or attribution
  cannot be proved. Preserve the original round and show **reused** with its round number.
  A new rule under an old name, a replaced capture with the same size and time or an old
  boolean-only result cannot qualify. Check by digest once per frozen input, share immutable
  bytes and charge the scan to the Job. Never rescan the workspace per finding or repaint.

For a patch, stage edits against the frozen sources, including every ancestor setting that
contributed to formatting. Reject incomplete lookup, non-boundary offsets and collisions
before review. Show each exact old and new file in the native diff. A recipe may propose this
same operation but cannot preapprove it. Recheck at installation under conditional replacement
or exclusive writer coordination. Where neither is available offer a separate new folder.
Never rebuild, preview executable content or run a task as a side effect of publishing a patch.

## 5. UI integration

Use a DockArea for the existing workbench inspector and console. Add evidence
and findings sections; L3 allows one replaceable display body for a selected evidence
type. Keep provenance badges, ledger rows, approvals, Clean Room, model selection,
usage and chat in host controls. Put command contributions in the tool palette
and explicit context menu. Annotate the read-only code gutter with file/range anchors
and accessible display labels. Cards and console link to a scoped immutable evidence
row. Guest output cannot rewrite the prompt, synthesize focus actions on trusted controls
or cause capture. Qualify WARP filtering and a single compatible egui stack.

## 6. Persistence

Opening and recovery show committed values and run no plugin code (D24). One `hook.event` entry binds to one
event. The host delivers Opened at the first admitted demand of the session (D99).

Keep plugin placements for configured check recipes in the project manifest and
per-check evidence under the host store. Retain exact package/entry/digest, parameters,
reviewed source identity and bounded authored recipe data through the common codec.
Fallback is stored report text and structured evidence visibly marked by age, coverage
and provenance. No instruction in a saved artifact enables an entry.
Keep approved profile state local. The pinned manifest is v10. Reserve v11 for required recipe and evidence links on this baseline.
Recheck on-disk generation under the existing lock. Refuse unreadable or newer data. Verify
unknown nested bytes on same-version writes and gate old writers, including exportable
workspace/viewer bundles and recovery. Foreign SARIF, coverage, tokens and trace
formats carry accepted data and provenance when possible. Report any schema loss.
Unsupported editor extensions remain inactive data. Never serialize raw guest
handles, agent prompts, secrets or network credentials as metadata.

## 7. Required changes to the app

Keep the kit-facing crate within `adapter.lines` (2,500 handwritten non-test Rust lines).

### Revision 2 host seams

Jobs use the shared unit budget `job.unit`, record progress with `cx.checkpoint(&cursor)` and load
`cx.cursor::<T>()` on explicit Resume. The host reacquires handles, validates native dependencies and can let the
user keep a checkpointed partial result. Reopen never resumes a Job.

| Level | Contract | Craft Anything owner from the source study |
|---|---|---|
| L0 | Offline `.craftlicence`, `asset.model` and user-installed `.craftmodel` | Desktop bootstrap and Plugins window |
| L2 | Paged projections, native metadata edits, Job units and undo grouping | `crates/engine/src/{workspace,session,project}.rs`, the typed `Evidence` owner and workbench Jobs UI. Resume revalidates candidate and file generations |
| L2 | Picked files by range, saved locations, scoped store | `crates/platform/src/fs.rs` and workspace identity. The kit stores approved location names and cached or indexed analysis under the project/profile scope. Plugins shows use and Clear |
| L2 | File publication and receipts | Workbench output review and `platform/src/fs.rs` provide guarded staging and exact target checks to the kit. The evidence ledger displays document and file outcomes separately |
| L2 | Draft-bound pages and host preview | `crates/ui-egui/src/{schema_form,workbench}.rs` and the read-only patch view. OK or Cancel resolves the draft once |
| L2 | `inference@1` | Desktop bootstrap supplies the kit compute context with CPU fallback. The check runner projects only the explicitly selected input; existing agent services stay host-owned |

Kit owns runtime, gate, check drivers,
shared output policy and widgets. CA owns project selection, provenance and checks.

### Changes to make once in craft-libs

1. **L · Record retention and version gating.** Preserve unknown bytes and versioned
   artifact refs. Test a native project copy and refusal by an unsafe older reader.
2. **M · Command and surface metadata.** Shared typed operations, parameter binding
   and placeholder/restore. Test pinned registry and a missing pane across reopen.

### Changes in Craft Anything

1. **L · Shared plugin entry.** `crates/plugin-adapter`, `engine/src/{plugins,wasm_plugins,registry}.rs`;
   remove legacy package entry paths only after behavior parity. Port built-in word count
   and README check. Keep inbound MCP native. Test desktop, CLI and checked Clean Room policy.
2. **L · Evidence and check dispatch.** `ai/src/rebuild/kinds/{mod,plugin_check}.rs`,
   `engine/src/{lib,session,project}.rs`, evidence crate. Test absent runtime, incomplete
   fixture, stale candidate and independently failed check all stay out of Passed.
3. **XL · Guarded publication.** `platform/src/fs.rs`, workspace and adapter. Route the approved set through
   the kit publication journal. Prove restoration after a failed move, unchanged review identity, crash
   recovery and independent document undo.
4. **L · Project and evidence projection.** Workspace, file snapshots and artifact codecs.
   Test out-of-scope canaries, selected SARIF/coverage, malformed inputs and frozen review.
5. **L · UI and pins.** Workbench, theme, evidence UI, jobs and manifests.
   Test WARP, clipped gutter, missing pane fallback and host ledger provenance.
6. **M · Portable records and delivery.** Manifest, artifact store and native viewer.
   Test retained unknown data, source-missing evidence and no browser activation.

## 8. Reference plugins

[100-case inventory](../../redesign/apps/craft-anything.tsv).
All checker findings require scoped read and propose. Require `files::Save` with reviewed
targets for every patch below. A document edit covers only native project state. Mentions
of networks and services name excluded dependencies. Importers receive the picked input
and a confirmed construction draft. Later projections, related files and proposed repairs
need their own authority.

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| CA001 EditorConfig for VS Code | `doc.checker`, `command` | Family | Admitted files and ancestor settings, reviewed file patch | L2 · Scoped settings and exact formatting patch. |
| CA002 Prettier - Code formatter | `text.checker`, `command` | Family | Picked input and separate replacement approval | L2 · Pure bundled formatter with full diff. |
| CA003 ESLint - Microsoft | `doc.checker`, `command`, `ui.panel` | Family | `files` for owned source and `document.read`/`document.propose` for scoped diagnostics | L2 · Bundled static rules; no shell or config evaluation. |
| CA004 Stylelint | `doc.checker`, `text.checker` | Family | `files` for input and `document.propose` for findings | L2 · Local CSS linting. |
| CA005 Biome | `doc.checker`, `text.checker`, `command` | Family | Picked input, scoped analysis and reviewed file patch | L2 · Local formatting and proposed repair. |
| CA007 Ruff - Astral | `doc.checker`, `text.checker`, `command` | Family | Chosen files, scoped findings and reviewed file patch | L2 · Local analysis on original Rust port or implementation. |
| CA009 Pylance | `doc.checker`, `ui.panel` | Family | `files` and `document.read` for chosen source; local-service only if a separate broker supports a named LS protocol | Partial · Offline static subset without full live LSP. |
| CA010 rust-analyzer | `doc.checker`, `command`, `ui.panel` | Family | Scoped workspace, approved file set for rename | Partial · Require closed symbol references for a rename. No build daemon or live editor. |
| CA012 clangd | `doc.checker`, `ui.panel` | Family | `files` and `document.read` for scoped source and compile database | Partial · Read imported diagnostics or use packaged parser; native tool launch closed. |
| CA017 Even Better TOML | `doc.checker`, `command` | Family | `files` for picked TOML and `document.read`/`document.propose` for analysis | L2 · Schema-backed check and typed proposal. |
| CA019 XML - Red Hat | `doc.checker`, `ui.panel` | Family | `files` for picked XML and schema; `network` only for a reviewed hosted schema lookup | L2 · Local parsing with external resolution disabled. |
| CA020 GitLens - Git supercharged | `doc.checker`, `ui.panel` | Common | `files` for selected history artifact and `document.read` for approved project scope; `network` for named reviewed remote metadata if offered | Partial · Local provenance view only. |
| CA021 Git Graph - mhutchie | `ui.panel`, `command` | Common | `files` for a picked history report and `document.read` for authorized evidence | L2 · Display local commit graph without invoking VCS. |
| CA024 Code Spell Checker - Street Side Software | `text.checker`, `ui.panel` | Family | `files` for selected text and `document.propose` for findings | L2 · Shared offline dictionary checker. |
| CA027 Markdown Preview Enhanced | `doc.checker`, `ui.panel` | Family | `files` for selected document and assets; `network` only for explicitly reviewed remote fetch if supported | Partial · Local read-only rendering subset with no active page. |
| CA028 Markdown PDF - yzane | `io.exporter`, `job` | Family | `files` for chosen input/output and `document.read` for selected text | Partial · A byte exporter needs its own layout and verification. No native handout plan. |
| CA033 Markdown Preview Mermaid Support | `ui.panel`, `doc.checker` | Common | `files` for chosen Markdown and `document.read` for authorized text | L2 · Bounded offline diagram and findings. |
| CA035 Draw.io Integration - Henning Dieterichs | `io.importer`, `ui.panel` | Common | Bound importer bytes and scoped diagram read | Partial · Static parse and display. The foreign editor is outside the offer. |
| CA036 Graphviz Interactive Preview | `ui.panel`, `job` | Common | `files` for chosen graph description and `document.read` for admitted data | L2 · Bounded local graph. |
| CA038 Todo Tree - Gruntfuggly | `doc.checker`, `ui.panel` | Family | `files` and `document.read` for scoped files | L2 · Grouped tasks from committed revisions. |
| CA049 Auto Rename Tag - Jun Han | `command`, `text.checker` | Family | Scoped workspace read and reviewed file patch | L2 · Stage matching tag names in one journal. |
| CA055 ES7+ React/Redux/React-Native snippets | `asset.snippet`, `command` | Family | Reviewed file patch at a checked insertion point | L2 · Native snippet materialization. |
| CA058 Rainbow CSV - mechatroner | `doc.checker`, `ui.panel` | Family | `files` for local data and `document.read` for scoped projection | L2 · Colored columns and summaries without formulas. |
| CA060 JSON Crack - Aykut Sarac | `ui.panel` | Common | `files` for picked JSON and `document.read` for evidence; ui.replace for the chosen inspector | L3 · Controlled graph body keeps ledger native. |
| CA062 SQLite Viewer - Florian Klampfer | `io.importer`, `ui.panel` | Common | Bound database input and scoped read of selected cells | L2 · Bounded read-only view with external references disabled. |
| CA064 Coverage Gutters - Ryan Luker | `io.importer`, `ui.overlay`, `ui.panel` | Family | Bound coverage input, separate source grant and `document.read` for anchors | L2 · Exact source digests and gutter overlays. |
| CA065 SARIF Viewer - Microsoft | `io.importer`, `doc.checker`, `ui.panel` | Common | Bound report and scoped read and propose for matched facts | L2 · Imported provenance and current source matching. |
| CA066 Accessibility Insights for Web | `doc.checker`, `ui.panel` | Common | `files` for imported trees and `document.read` for scoped observations | L2 · Check focus, names and landmarks from selected fixtures. |
| CA070 Accessibility Insights for Windows | `doc.checker`, `ui.panel` | Common | `files` for captured UI tree and `document.read` for authorized evidence | L2 · Local accessibility findings without OS automation. |
| CA073 NVDA Speech Viewer | `io.importer`, `ui.panel` | Common | Bound transcript and scoped evidence read | Partial · Imported transcript without live assistive capture. |
| CA076 Chrome DevTools Recorder | `io.importer`, `ui.panel` | Common | Bound trace and scoped evidence read | Partial · Show attributed steps. Recording/replay stays with the host tool. |
| CA078 Storybook Accessibility addon | `doc.checker`, `ui.panel` | Common | `files` for captured components; `document.read` for selected tree fields | Partial · Offline fixture evidence, incomplete coverage flagged. |
| CA082 Playwright Test for VSCode | `io.importer`, `doc.checker`, `ui.panel` | Common | Bound reports and scoped readings, no launch grant | Partial · Review local evidence. Playwright execution is separate host work. |
| CA083 Playwright Trace Viewer | `io.importer`, `ui.panel` | Common | Bound trace, separate grants for additional files and `media.read` on screenshots | Partial · Read-only trace viewer without replay. |
| CA089 Cookiecutter | `asset.template`, `job`, `command` | Family | `files` for picked template/destination and `document.edit` for generated project changes | L2 · Deterministic staged artifact group. |
| CA091 Penpot Design Tokens | `data.connector`, `doc.checker`, `job` | Common | Chosen tokens and reviewed file output. No transfer slot | L2 · Local token export and alias checks. |
| CA094 GraphQL Code Generator | `data.connector`, `command`, `job` | Family | Approved schema and output root, reviewed file patch | L2 · Offline generated types and reviewed diffs. |
| CA100 Apple Shortcuts | `asset.macro`, `command` | App command | Inert assets need none. Recheck every active step. | Partial · Ordered local commands exist. Typed intermediate previews are missing. OS automation stays closed. |

### Checked product coverage

**0 buildable · 0 buildable with a stated loss · 0 blocked** among checked Craft Anything product rows.
The [office and notes study](../needs/office-notes.md#3-teardowns) and
[its check](../needs/checks/office-notes.md#4-verdicts-retested)
assign the note teardowns to NoteCraft. Craft Anything appears in inventory comparisons and has no separate checked
teardown. See the [100 individual checks](../needs/checks/craft-anything-workflows.md) and [two additional comparisons](../needs/checks/publishing-contract.md#project-tools).
They remain separate from the original study denominator. Hosted lookups and model-server
connections wait for D67. Browser control, devices and scripts remain outside the core.

### Recommended inventory additions

| Add | Change or flag |
|---|---|
| Source policy and task composition | Keep CA001 and CA100 as distinct comparisons. Test lookup beyond the admitted root and cancellation after a preview. Leave notebook studies with NoteCraft. |

<a id="10-risks-and-open-questions"></a>

## Risks and open questions

| Risk | Settlement |
|---|---|
| False verification | Independently measure evidence coverage and inject failure/timeout/truncation in every check modality. |
| Path or scope escape | Use moved files, symlinks, same bytes at different paths and hidden canaries. Verify broker and draft effects. |
| Lost or duplicate edits | Kill between staged and published writes and test safe recovery with a third-party edit. |
| UI patch drift | Qualify WARP renderer, accessibility and no duplicate egui types before pinning. |
| Evidence laundering | Import adversarial claims and missing observations. Verify the host shows true origin and cannot mint a pass. |

<a id="9-first-five-proof-plugins"></a>

## 9. First work packages and closing proofs

EffectCraft closes the first adapter proofs for the suite. Reuse its qualified kit paths in the order below.

1. **L0 · Retention and registry.** Reuse EffectCraft's local lifecycle and exact record codec. Close with
   inert project reopen, no legacy package authority carried forward and desktop/headless offer parity.
2. **L2 · README and evidence checks.** Reuse the shared guarded driver. Close with identical scoped outcomes
   in desktop, headless and the normal rebuild round. Failures and missing or truncated evidence stay out of Passed.
3. **L2 · SARIF and coverage.** Match selected report anchors to exact file revisions. Close with neighboring
   file canaries absent and stale evidence labeled in the inspector and exported review.
4. **L2 · Local template or patch.** Exercise a mixed manifest edit and file set. Close with no file publication
   after a failed draft, restored old bytes after a failed move, per-file receipts, crash recovery and independent
   document Undo.
5. **L3 · Evidence graph body.** Close on native focus and provenance after disable or failure. Reopen a static
   viewer bundle without executing the entry.
