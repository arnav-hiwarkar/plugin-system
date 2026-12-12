# WordCraft

Revision 2 · 12 December 2026 · D24, D29, D56–D68, D76, D78, D88, D91, D95, D99, D102, D105, D138 and D145–146.

Design for Microsoft Word workflows. Nothing described in this chapter is built yet.
Source evidence comes from the read-only upstream checkout at
`/home/ash/Projects/artCraft/work/plugin-system/wordcraft/`, pinned at `286aa1442625`. Implementation needs a
writable fork. Source paths below are relative to the checkout.
The [spine](../00-spine.md) fixes the vocabulary. The [adapter contract](../adapter.md),
[text and common model](../document-api.md),
[permissions](../permissions.md), [UI](../ui.md) and [persistence](../persistence.md)
chapters govern the shared contracts.

## 1. Snapshot

WordCraft is a paginated word processor with a structured model and an editable DOCX round trip.
The desktop entry is `apps/wordcraft/src/main.rs:638`. The app depends on `wordcraft-engine`,
`wordcraft-doc`, `wordcraft-layout`, `wordcraft-render` and `wordcraft-ui-egui`.
The separate codec crates include `docx`, `formats` and `pdf`. `mcp` serves automation.
`zotero` hosts the app's reference-manager bridge.
The workspace crate list is in `Cargo.toml:1`.

| Boundary | Verified source and behavior |
|---|---|
| Craft UI | `Cargo.toml:51`, `Cargo.lock:2231`. Craft UI 0.1.0 in craft-libs `823197fcff9ec689f6e09abca9d6976f64f06f84`. |
| UI runtime | `Cargo.toml:189`, `Cargo.lock:2950`, `:8088`. egui 0.37.0 at `c4550042e06a4bb43b2c453464b21e247e295dff`, wgpu 30.0.1. |
| Web | `apps/wordcraft-web/src/web.rs:28`, `:53`. WebRunner opens the editor. `crates/render/src/lib.rs:374` uses zero raster workers on web. Test equivalent projected text and qualify pagination with platform fonts. |
| Model | `crates/doc/src/lib.rs:103` `Document` owns blocks, fields, styles, revisions, sources, settings and package data. `crates/doc/src/para.rs:28` stores UTF-8 and runs. `crates/doc/src/position.rs:6`, `:60` identify a story, nested path and byte offset. |
| Open instance | `crates/engine/src/session/documents.rs:21`, `:41`. Each tab has a `DocState` with a process-local identity. Series of edits and reopens require separate lifetimes. |
| Selection | `crates/engine/src/doc_state.rs:7`, `:54`. Text positions, column and table regions carry distinct selection semantics. |
| Commands | `crates/engine/src/lib.rs:104`, `:147`, `crates/engine/src/cmd.rs:65`. 683 distinct literal IDs by the seam audit's source scan. Registry generation must count reachable target-specific descriptors, including UI additions. |
| History | `crates/engine/src/session/history.rs:9`, `:59`, `:81`; `doc_state.rs:221` in engine. Snapshot undo with checkpoint and join, including pending character formatting and selection. `session/run.rs:242`, `:303`, `:348` guard dispatch and restore on error. |
| Layout | `crates/layout/src/lib.rs:351`, `crates/engine/src/session/layout.rs:59`, `:171`, `:212`. Shaping and pagination feed continuous, paged, preview and export views. |
| Layout cache | `crates/layout/src/cache.rs:9`, `:49`. Revision, width, list labels, exclusion regions, notes, table and pagination inputs affect reuse. |
| Render | `crates/render/src/lib.rs:312`, `:333`, `:504`. Page and single-line CPU paths draw in view units converted to premultiplied RGBA8. |
| Formats | `crates/engine/src/io.rs:31`, `:301`, `:513`. Typed depth-bounded `.wcraft.json`; DOCX-family packages carry Word structures. `crates/doc/src/kept.rs:16` bounds retained foreign paragraph markup. |

Paragraph `rev` is a cache counter omitted from serialization.
It supplies neither durable identity nor a monotonic publication revision.
Native position paths shift as blocks move and are private to the adapter.
Review metadata already represents comments and tracked changes.
Live coauthoring is a future host feature (`docs/gaps.md:142`). The local rollback
boundary is the first target.
[WordCraft seam audit](../research/app-seams.md#wordcraft--286aa1442625) ·
[WordCraft study](../../redesign/apps/wordcraft.md)

## 2. Kinds hosted and slots

WordCraft first runs plugin code at L2, which includes the headless runner (D29).
Generate `offers/wordcraft.desktop.json` from the desktop slots below, at version `1.0` for the listed contracts.
`offers/wordcraft.web.json` records zero plugin entries in this pass. Web execution needs worker, font and
pagination proofs.

| Kind | Slot in WordCraft | Native registration or seam | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Saved print, export and checker settings | `crates/ui-egui/src/print_page.rs:326` | L0 | S · map typed settings |
| `asset.palette` | Font, highlight and document color pickers | `crates/engine/src/cmd/format.rs:509` | L0 | S · copy color values |
| `asset.template` | New document and cover page gallery | `crates/ui-egui/src/backstage/home.rs:85`, `crates/engine/src/cmd/insert.rs:44` | L0 | M · remap styles and relationships |
| `asset.theme` | Appearance options and document theme chooser | `crates/ui-egui/src/theme.rs:12`, `crates/ui-egui/src/options.rs:1155` | L0 | M · distinguish app tokens and document styles |
| `asset.workspace` | Task pane arrangement | `crates/ui-egui/src/panes/host.rs:34` | L0 | M · validate pane placement |
| `asset.keymap` | Shortcut options | `crates/ui-egui/src/keys/shortcuts.rs:80` | L0 | S · keep editor priority |
| `asset.dictionary` | Proofing languages and dictionaries | `crates/ui-egui/src/language_packs.rs:624` | L0 | M · validate locale and resources |
| `asset.snippet` | Quick Parts | `crates/engine/src/cmd/insert.rs:128` | L0 | M · detached rich fragments |
| `asset.macro` | Macros library | `crates/engine/src/cmd/tools/specs.rs:28`, `:42` | L0 | M · import inert typed steps |
| `asset.model` | Local proofing and language resources | `crates/engine/src/packs/store.rs:65` | L0 | M · validate inert resources for host inference |
| `asset.locale` | Plugin labels in active app language | `crates/ui-egui/src/ribbon/references.rs:83` | L0 | S · shared lookup |
| `asset.font` | Package fonts for text and inline objects | `wordcraft_fonts::FontDb` | L0 | M · session registration |
| `text.checker` | Inline proofing and Review findings | `crates/layout/src/para/proof.rs:21`, `crates/engine/src/cmd/review.rs:83` | L2 | L · safe background ranges and accept |
| `text.completion` | At the caret and Rewrite Selection | `crates/ui-egui/src/canvas.rs:618`, `crates/engine/src/cmd/edit.rs:149` | L2 | L · separate caret lifecycle and preview |
| `doc.checker` | Accessibility, consistency and document inspection | `crates/engine/src/cmd/accessibility.rs:25`, `crates/engine/src/cmd/tools/specs.rs:69` | L2 | L · semantic projection and repairs |
| `cite.source` | References › Citations provider | `crates/ui-egui/src/ribbon/references.rs:182`, `crates/engine/src/cmd/citations.rs:43` | L2 | L · typed provenance and source reconciliation |
| `data.connector` | Mailings › Select Recipients | `crates/engine/src/cmd/mailings.rs:75` | L2 | L · snapshot and review per column |
| `asset.source` | Template and content browser | `crates/ui-egui/src/backstage/home.rs:85` | L2 | M · picked local catalogs and detached import |
| `io.importer` | Open and Insert Text from File | `crates/engine/src/io.rs:172`, `crates/engine/src/cmd/insert.rs:144` | L2 | L · bounded drafts and native validation |
| `io.exporter` | Export format chooser | `crates/engine/src/cmd/file.rs:106`, `crates/engine/src/io_ext.rs:82` | L2 | L · one snapshot and output preflight |
| `command` | Ribbon, search, context menu and shortcut | `crates/engine/src/lib.rs:147`, `crates/ui-egui/src/ribbon.rs:88` | L2 | L · typed guarded transactions |
| `ui.panel` | Review task pane and optional content pane | `crates/ui-egui/src/panes.rs:46`, `panes/host.rs:25` under the same UI root | L2 add, L3 extend/replace | L · open state, restore and recovery |
| `ui.inspector` | Selection summary | `crates/ui-egui/src/panes/inspector.rs:13` | L2 add, L3 extend | M · scope structure and styles |
| `ui.param` | Provider and field settings | `crates/ui-egui/src/dialogs.rs:19` | L2 | M · bounded settings and draft controls |
| `ui.page` | Export dialog and preferences pages | `crates/ui-egui/src/backstage/pages.rs:191`, `options.rs:1155` | L2 | M · use stable requests |
| `ui.status` | Proofing results in the status bar | `crates/ui-egui/src/chrome/status_bar.rs:29` | L2 | S · aggregate authorized counts |
| `ui.overlay` | Range marks and margin adornments | `crates/ui-egui/src/canvas.rs:595`, `:828` | L2 | M · clipped layout mapping |
| `ui.decorations` | Badges beside headings and scoped review items | `crates/ui-egui/src/panes/nav.rs:235` | L2 | M · host draws marks from admitted outline nodes |
| `tool.pointer` | A document canvas tool for review marking | `crates/ui-egui/src/ink.rs:110`, `canvas.rs:363` | L2 | L · caret, capture and selection arbitration |
| `job` | Compare, audit and assemble document batches | `crates/engine/src/cmd/tools/specs.rs:66`, `cmd/mailings.rs:202` | L2 | L · frozen input and cancellation |
| `hook.event` | Committed selection and content invalidations | `crates/engine/src/session/run.rs:348` | L2 | M · publish only accepted changes |
| `hook.check` | Advisories at Save and required checks at delivery | `crates/engine/src/cmd/file.rs:106`, `io.rs:1091` | L2 | M · admission for each output route |
| `element.field` | Inline citation, equation or calculated variable | `crates/engine/src/cmd/insert.rs:128`, `cmd/equation.rs:28`, `doc/src/para/inline_object.rs:111` | L3 | XL · codec, fallback, layout and edits |
| `element.object` | Inline or floating visual object | `crates/engine/src/cmd/insert.rs:46`, `:49` | L3 | L · resource and accessible fallback |
| `element.chart` | Editable chart and static chart fallback | `crates/engine/src/cmd/chart.rs:30`, `crates/engine/src/io_ext.rs:92` | L3 | L · capture data and native drawing |
| `element.widget` | Structured content control | `crates/doc/src/control.rs:227` | L3 | L · protection, static rendering and author actions |

### Extension offers

| Extension | Kind | Slot | Level |
|---|---|---|---|
| `inline@1` | `text.completion` | Caret | L2 |
| `baseline@1` | `element.object`, `element.field` | Inline story flow | L3 |
| `live@1` | `doc.checker` | Committed document and layout checks | L2 |
| `workspace@1` | `text.checker`, `text.completion`, `doc.checker`, `command`, `job` | Admitted chapters and picked documents | L2 |
| `inference@1` | `text.checker`, `text.completion`, `job` | Local proofing, selected rewrite and explicit scans | L2 |
| `preview@1` | `command` | Pending edit in a host dialog or page | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | Reviewed local batch and headless replay | L2 |

Asset fonts use the session resolver. Other unlisted kinds and extensions have no slot in this offer.

## 3. Document API

### Common model and families

Offer [`text`](../document-api.md#75-text), [`table`](../document-api.md#76-table)
for document tables, and [`page`](../document-api.md#710-page) for scoped layout facts.
Use `text` for ranges across WordCraft and DesignCraft. Advertise Word's tracked
insertion and deletion policy as a host behavior. Keep app commands for bibliography,
section policy, styles, merge and review actions.
A logical section owns properties and refers to boundary blocks and linked part stories.
Keep the source body story as the owner of the native block order.

| Node and ownership | Key public properties and references |
|---|---|
| Document root | Name, default language, section order, active protection summary, title and allowed semantic metadata |
| Story | Role, default language, direction; body, note, header, footer or text box; owner references where applicable |
| Section | Page size, margins, columns, break kind, end-of-section anchor, header/footer references |
| Paragraph and virtual text range | Named style, outline level, list role, language and resolved run flags; UTF-8 text only in scope |
| Table → row → cell | Header role and repeat flag, spans, direction, accessible label, cell blocks. Logical cells own nested paragraphs. |
| Object, control and field | Kind, native display result, bounds, alt text, field lock and update state, typed reference to source or placement |
| Comment thread and revision | Range anchor, admitted status and kind. Body or author only for precisely named fields. |
| Reference source | Citation key, typed bibliographic fields and provenance; no credential or file location |
| Style and list definition | Native shared name, resolved public properties, heading role, list level and numbering settings |
| Layout page | View intent, section, point bounds and scoped line or placement summaries. Layout generation expires on reflow. |

Introduce stored story and paragraph keys and remap copied subtrees with their internal links.
Retain useful native object IDs after qualifying their lifetime. Keep session handles separate
from saved references. Selections preserve direction and disjoint parts. A rectangular
selection grants only admitted cells or spans, including the native merged-cell owner rule.
The projection filters before measuring paragraph, revision and comment counts. L2 projects bulk facts through
`query.project::<T>()` and uses `query.page()` only
where live handles are needed. The next handle page releases the earlier lease unless pinned.

Project computed list labels from the native numbering counters in `crates/doc/src/numbering.rs` and folios from
`DocLayout` in `crates/engine/src/session/layout.rs`. `TextWindow` supplies the owning paragraph or page and layout
revision. Labels occupy no editable bytes. Checks bind their evidence to the same text and layout snapshot.
For a bounded local contract check, read admitted paragraphs, internal destinations
and computed labels under whole-document scope. Index definitions in `doc.checker`.
Attach a warning to the source paragraph with the definition node as related evidence.
Bind a proposed text repair to the exact offending bytes. Review navigates the
finding in the host. A checker reports only what it found in its projection. Only
the host can label the scan complete after checking coverage of every required
story and field at that revision. Withhold document-wide absence claims on partial
grants or exhausted budgets. An omitted appendix and an absent one must give the
same guest observations, including destinations, counts and diagnostic status.

### Typed operations to expose

| Operation | Native validation and expected result |
|---|---|
| Read stories, runs and visible ranges | Explicit role, language, style fields and grapheme boundaries; no skipped lengths |
| Replace a text range | Expected text, style affinity, preserved pieces and current tracking policy. Validate unchanged neighboring formatting |
| Decide tracked changes | `text::ReadChanges` and `text::Review` for a complete set of live change IDs with one explicit Accept or Reject choice |
| Apply character or paragraph style | Typed property and explicit style reference; resolved styles preview before publish |
| Splice rich fragment | Allowlisted nodes, resource and list remap, inherited protections; one insertion |
| Insert or split paragraph and section | Legal nested story position; retain section linkage and list continuations |
| Create table, update row, merge cells | Typed table coordinates and revisions; validate resulting spans and access |
| Insert note, bookmark or cross-reference | Host-owned reference and unique identity; validate references on candidate |
| Attach comment or resolve existing thread | Role-aware scope; do not widen the read to thread bodies |
| Set link, heading, language or object alt text | Typed data and prose-safe destination policy; apply one group |
| Insert or update field and sources | Verify source, field identity, result representation and protection |
| Preview page reflow | Frozen candidate, admitted paragraph/line facts, named view intent and layout limits |
| Review accepted finding | Only trusted host acceptance can lower proposal data to these operations |

### App commands

Use the shared registry's Query, Edit and Job classes and Normal, Management, Core
and Internal marks. Record native view actions and broker-mediated outcomes separately
from document operations. Start from explicitly allowed typed effects.
Existing `mutates`, protection state and enablement are additional evidence.
Selection changes need an admitted selection action. View commands cannot steal focus
from a trusted prompt. Scope follows actual targets and nested effects.
Count classifications in the offer from the registry and assert full classification coverage.
File, clipboard and print commands require their own host paths. Undo/redo, trust,
permissions, macro recording controls, passwords, launch and raw control stay closed.

| Priority | Existing command and registration | Planned use |
|---:|---|---|
| 1 | `edit.find` · `cmd/edit.rs:127` | Scoped query with no navigation side effects |
| 2 | `edit.replace` · `cmd/edit.rs:149` | Exact target edit through text family |
| 3 | `edit.replaceAll` · `cmd/edit.rs:166` | Reviewed finite batch |
| 4 | `insert.table` · `cmd/insert.rs:45` | Insert typed bounded table |
| 5 | `insert.picture` · `cmd/insert.rs:46` | Managed selected input; broker resolves bytes |
| 6 | `insert.link` · `cmd/insert.rs:58` | Insert inert link with normalized target |
| 7 | `insert.bookmark` · `cmd/insert.rs:68` | Add named native reference target |
| 8 | `insert.crossReference` · `cmd/citations.rs:92` | Use bound internal target |
| 9 | `references.footnote` · `cmd/references.rs:57` | Add note and story as one edit |
| 10 | `references.toc` · `cmd/references.rs:38` | Build native headings table |
| 11 | `references.citation` · `cmd/citations.rs:45` | Insert host-owned source reference |
| 12 | `references.bibliography` · `cmd/citations.rs:60` | Render native bibliography snapshot |
| 13 | `insert.equation` · `cmd/equation.rs:28` | Insert validated native math |
| 14 | `review.newComment` · `cmd/review.rs:28` | Add to admitted range |
| 15 | `review.wordCount` · `cmd/review.rs:77` | Counts over authorized projection |
| 16 | `table.repeatHeader` · `cmd/table.rs:171` | Semantic header repair |
| 17 | `table.altText` · `cmd/table.rs:181` | Typed accessibility edit |
| 18 | `mailings.insertField` · `cmd/mailings.rs:124` | Insert a keyed column slot. A row-specific linked range is a separate operation |
| 19 | `file.inspect` · `cmd/tools/specs.rs:69` | Authorized categories; sanitization is separate |
| 20 | `file.exportPdf` · `cmd/file.rs:106` | Host-owned delivery intent and sink |

Command paths in this table start at `crates/engine/src/`.
The listed IDs describe native entry points and the reusable engine operation.
Publish the plugin form only with typed parameters and explicit scope.
In particular a path, focus side effect or legacy mutation option from the native version
does not become part of the plugin binding.

## 4. Evaluation integration

### Text input and scheduling

1. Capture a committed document instance and proofing policy from the active editor.
   Use `proof_runs` in `crates/layout/src/para/proof.rs:21` to resolve document defaults,
   paragraph style, table style and direct character formatting. Take the resolved
   language tag before conversion to the native dictionary's `ProofLang`.
   Project canonical language tags and authorized heading, list, quote or body context.
   Supply declared run-level style properties only where the grant and checker require them.
2. Supply ordered, contiguous UTF-8 paragraph windows with run tables using
   the shared `TextWindow` core, context and boundary map.
   A window carries opaque input anchors, paragraph boundary roles and eligibility.
   Split on excluded text, protected fields and story boundaries.
   Empty intersections yield no input. Never transmit the native sentinel-bearing text
   from `proof_text` in `crates/layout/src/para/proof.rs:104`.
   It preserves offsets for native proofing, including excluded lengths.
3. Map projected byte boundaries privately to grapheme boundaries in native `Pos`.
   Resolve edges once on snapshot, even for emoji spanning two styled runs.
   Long paragraphs use bounded sentence windows and overlap on legal boundaries.
   The core containing the first marked grapheme owns the finding. The final core
   owns insertion at document end.
   Adjacent context is optional under the same scope. Compound rules can read a chosen
   chapter in a user-started job with a whole-document grant.
4. Use the outer commit notification under `crates/engine/src/session/run.rs:348`.
   Record dirty paragraph keys and affected style, language, field and protection inputs.
   Remove invalidated marks immediately. Coalesce per document and entry.
   Paint and keystroke handlers enqueue invalidations and perform zero guest calls.
5. Use the kit's per-keystroke driver. It coalesces committed changes to the latest revision, with visible windows
   first. The editor and layout never wait for proofing or completion.
6. Apply the [Provider, per keystroke](../limits.md#3-one-call-by-shape) row to foreground proofing and completion:
   `call.work` (20 ms) and `call.elapsed` (50 ms). Charge memory, replies and host calls to the same row.
   Slow models and whole-document scans run as explicit Jobs away from the typing path.
7. Use the kit's finding store, with cache keys by entry, digest, rule/configuration generation,
   scope, projection identity and text/run digest. Include language and dictionary
   generations. Geometry has a separate layout key. A reflow can remap the same
   valid anchor without a checker call. Cross-document text equality never authorizes reuse.
8. On disable, grant change, switch, close, trap or timeout, retire request leases and
   clear their decorations. Keep native proofing available and show the provider status.
   Derived data never survives beyond its grant and input lifetime.

### Anchors, proposal and acceptance

A live anchor is snapshot evidence with story, stable paragraph identity, endpoint
affinity and expected text under host control. The guest returns positions only within
that call's authorized window. The driver validates them and issues the finding ID.
Validate related anchors independently and reject fixes that overlap, cross a gap
or split a grapheme. Style alternatives inherit only the allowed explicit patch.
Version the paper-view revision independently of document content.

First ship exact document revision for edits. Then retain valid occurrences across
disjoint edits using a bounded edit map of committed native operations.
Insertion before the range shifts it. Insertion within or at an ambiguous boundary
invalidates it. A paragraph move preserves identity but requires recomputing the
authorized context and role. A split or join touching the window expires it.
History restores stored keys, while undo and redo advance the safety revision.
An unclassified native mutation invalidates the affected story.
Never search for a matching string after the mapping expires.
In the first release, unchanged findings can be recomputed cheaply from admitted cached
analysis on a fresh projection while the old acceptance expires.

The host maps one valid range to all current visual fragments, including bidi,
wrapped lines and page splits. Draw underlines after native page content.
Clip to visible content, keep hit regions out of native caret handling and order
overlapping issue affordances by severity, range and provider in a single popover.
Use color, underline style and accessible labels to distinguish issues.
Native spelling, tracked-change marks and plugin findings can share a range.

Do not route a reviewed batch through the editor's Replace All. At `286aa1442625`,
`crates/engine/src/cmd/edit.rs:853–923` scans shown stories, filters protected
matches, then uses selection and paste for tracking or one source character's properties
for untracked replacement. Instead apply only the enumerated [anchored pieces](../document-api.md#preserving-mixed-formatting).
Keep untouched runs native. Under tracking, record only changed slices as deletions
and insertions. Refuse if the native path would coalesce them with an earlier revision.

A click or keyboard command opens a host-owned card with exact offending text,
whitespace-aware diff, rule reason and provider name.
Proofing's provider section groups issues by severity, language and location.
Next or previous moves by semantic occurrence in the bound document.
The selection never changes merely because a reply arrives.
The card and pane consume the same finding ID and freshness check.
A false or stale press has no authority.

Accept captures the displayed alternative and tracking mode in trusted UI.
The session rechecks current tab, grant, mapped range, expected text, protection,
selection where required and effective tracking.
Build the private native edit and compare it with the reviewed diff.
The current tracking mode decides how the accepted replacement is recorded.
When enabled, use native tracked deletion and insertion, with the current author
and host attribution. Keep the old visible text and new visible text in the native
review model as WordCraft normally does.
Submit through the outer guarded edit boundary once, with a new undo step,
isolated from typing and composition joins.
A late failure discards all steps, selection and prepared history.
An accepted group emits one committed delta and dirties only affected layout.
Native Review can later accept or reject the resulting tracked changes.
Rejecting a proposed suggestion dismisses it with no document mutation and no undo step.
Undo of an accepted suggestion restores original text, marks and caret in one step.

Dismiss this occurrence by rule and host anchor. Ignore a rule by entry, rule version
and locale in the profile. Reset affected cache entries on either preference change.
A host action can add an explicit token to the personal dictionary via
`crates/engine/src/cmd/review.rs:89`. The native dictionary owns that write.
Supply only affected token membership through the approved projection.
A personal dictionary remains local and is outside document and broker payloads.

### Review existing changes

A reviewer can decide a [complete tracked change set](../document-api.md#deciding-tracked-changes)
independently of the proofing card. At the pinned source,
`crates/engine/src/cmd/review/changes.rs:977–990` compacts the revision array.
At lines 1046–1117 the current navigation target and selection can choose different
native changes. Bind each change by snapshot, story, affected fragments and native
kind. Keep both move ends and structural effects together. Resolve the entire group
against the frozen candidate before compaction. Refuse a kind lacking an exact native
resolver, a changed view or role, locked tracking or any omitted required member.
Never reuse the caret-based command for an ID list. The host can scroll to an issue
without granting a plugin a selection command.

Test two authors with neighboring insertions and a comment splitting one insertion.
Decide the split insertion once. Then replay the other ID after compaction. It must
expire even when the same integer is still valid. Verify surviving attribution,
comments, undo, reopen and native decisions without the plugin. Try one hidden end
of a move and verify that neither endpoint changes.

### Completion and protected stories

Inline completion receives a bounded caret-local prefix and, if in scope, its suffix.
Use the [selection request](../sdk.md#511-providers) for an explicit rewrite.
Require the current caret and selection epoch, language, direction and committed revision.
Render a short insertion as accessible ghost text, or render a rewrite as a diff
when replacing a nonempty range. Enter and Tab retain their native meaning
unless a visible, eligible completion takes the documented shortcut.
Escape, movement, selection change, a new keystroke, focus loss and permission change
remove the ghost. A separate key command or button authorizes acceptance.
An explicit Generate or Translate uses a selected range and shows a reviewed replacement.
A mixed-style passage needs a validated piece map. Unsupported structure yields no replacement.
All acceptance uses the same native transaction path as proofing.

| Case | Coverage and behavior |
|---|---|
| IME composition | No request from preedit text. Suspend affected marks and completions. Resume from the committed result and retain native composition grouping. |
| Tracked insertion | Project visible inserted text under the current final-view policy. Proofing cannot rewrite an unresolved insertion. |
| Tracked deletion | Exclude it and its byte length in every proofing view, including All Markup. Never use tracked old text for surrounding context. |
| Hidden, no-proof and linked runs | Hard gaps. Highlight or edit permissions do not authorize reading skipped runs. |
| Comments | Exclude from normal body proofing. An explicit comment editor binding uses a separate story and allowed content, without exposing thread authors or other replies. |
| Notes and linked headers/footers | Admit the exact story when selected or included in named scope. A repeated header runs once per source story and can paint on multiple pages. |
| Field instructions and results | Hide both by default. An accessible static view can expose an allowed result for read; checker edits cannot cross its bounds. |
| Tables | Each cell yields separate paragraph windows using its effective formatting. Preserve spans and nested paths privately. No cross-cell proposal. |
| Protected controls | Read only where scope and native policy allow. Remove write eligibility and exclude sensitive controls entirely. |
| Collaboration | A future native remote commit advances the same sequence and invalidates the same ranges. Share only accepted native operations. Keep presence and unpublished edits private. |

For future collaboration, verify versioned disjoint rebasing and author-scoped inverse edits
in a two-actor fixture before enabling remote accept and undo. A peer edit inside the
source window forces fresh review. A remote cursor never triggers a proof request.
Store no text findings in synchronizing document metadata.

### Fields, citations and merge

An `element.field` placement refers to a host-owned field identity and typed parameters.
The saved styled range or semantic math supplies a fallback. The guest returns bounded
input-to-result data. Only WordCraft can insert field structure or resolve pagination.
Use a host event or explicit Refresh to prepare results before layout. Layout consumes
a frozen result. A changed result with different metrics marks the relevant paragraph dirty.
Block circular field dependencies. Page references and page count retain native resolution.
A guest result never requests a synchronous callback from the layout pass.

Citation flow starts with a `cite.source` lookup from References. A local entry reads
a picked RIS, BibTeX or CSL-JSON file and returns typed source records with provenance.
Normalize IDs, bound strings and URLs as inert metadata, deduplicate with user review,
and capture locator, prefix, suffix and style in an explicit cluster.
WordCraft renders known native citations via `crates/engine/src/cmd/citations/render.rs:92`
and bibliography through `cmd/citations.rs:60` in the same engine.
Refresh related clusters and bibliography in one reviewed operation.
For the core phase keep sources as reproducible snapshots.
A hosted search after the broker needs `network` for the exact lookup.
A guest connection to a desktop reference library needs post-core `local-service`, even
when the built-in Zotero integration on the same machine remains available independently.

At `crates/ui-egui/src/ribbon/references.rs:182` merge the native, built-in Zotero
and eligible package choices in one Citations provider menu.
The current WordCraft-owned bridge in `crates/ui-egui/src/zotero.rs:36` and
`crates/zotero/src/bridge.rs:187` serves its app-controlled loopback flow.
The default listener is `127.0.0.1:23116` (`crates/ui-egui/src/zotero.rs:37`).
Keep that bridge's tab and consent policy, and route its accepted edits through
the same native field operations. `crates/ui-egui/src/zotero.rs:159` is the poll
boundary. Preserve the case where a displaced document refuses a late insert.
Expose typed citation data to guests.
Preserve foreign citation and equation fields as inert, atomic content with their saved results. A user-started
conversion reads admitted field data, maps a recognized citation key or equation to native structure and previews
omissions. Acceptance replaces the whole field and keeps the original for round trip, or requires review of the
loss. Undo restores the original. Unknown fields stay opaque. Opening runs no provider or conversion.

Equations use native semantic math on insert or a static accessible fallback on export.
A package can add a semantic editor through a pane and field parameters.
L2 exposes `cx.fonts()` through `wordcraft_fonts::FontDb`, including matched handles, metrics and outlines.
At L0 the font adapter registers `asset.font` for the session. Registration stays within the resolver's session
scope, with no persistent installation into the system font catalogue. WordCraft's native math layout still
serves native equations. A plugin lays out its own inline shape from the resolver's data. Word receives OMML
where the result is representable. L3 saves the inline object's ascent, descent and accessible result. Put image, speech
and plain-text
fallbacks behind the host's format policy.
Variables consume an explicitly named document value or pinned row, through the field's
declared inputs. Store the materialized value and its provenance. Avoid automatic changes
to stored values on open.

A `Connector { schema, pull }` replaces the chosen recipient input at
`crates/engine/src/cmd/mailings.rs:75`.
Page picked data with typed columns, stable row keys and a captured revision. Honor cancellation between pages.
Show mapping, duplicate headers, codepage, row errors and representative results before
commit. Do not interpret field values as instructions or formula code.
For **one editable value** use `tx.link_range` at L2 and [keyed refresh](../document-api.md#keyed-range-refresh).
A local correction stays attached to that occurrence. Under tracking, block refresh
while that occurrence contains unresolved changes. Recompute divergence after a
decision. If an incoming update would create a pending tracked edit, withhold that
update until the host can resolve its source base together with the tracked change.
Never suspend tracking to make refresh work. A sibling-document refresh stays with
the L3 host under both policies. Transfer supplies one snapshot.

### One letter per record

For a **template** use [the Mailings calls](../sdk.md#77-family-calls). Store slot
identity, expected schema, column key and format. The input row varies per letter.
In `crates/engine/src/cmd/mailings/merge.rs:63–75` a case-insensitive header can
choose the first match and missing data can become empty text. Lines 260–300 describe
native fields that skip or advance records. Reusing this path unchanged could mix
two people's information on one page.

1. Bind one approved, sealed pull. Validate unique typed column and row keys across
   pages. Map foreign names once in trusted UI. Reject ambiguous names, schema drift,
   missing cells, error values and nulls without a declared rendering. Preserve an
   actual empty string. Never execute source text as a field, formula or markup.
2. Freeze the template revision, every slot and its owning story, source identity and
   digest, formatting locale, font and layout inputs and the nonempty ordered list of
   distinct admitted row keys. Preview one selected key in all stories, including
   repeated headers. Display the final order and recipient count before approval.
   A preview never authorizes an altered recipient list.
3. Compose each record into a private section with independent header and footer
   content. Remap internal references per copy. Refuse links across recipients,
   next-record or skip instructions, unsupported conditional fields, unresolved
   revisions, unpreservable parts and unsafe page overflow. Recheck the entire result
   after pagination. A template, grant, data or layout change invalidates the proof.
4. Budget each host Job unit and all staged pages. Keep checkpoints private, including
   the next ordinal within the frozen key list. Explicit Resume rebinds the same
   inputs and revalidates staged sections or rebuilds privately. Cancel or fail on
   the last recipient with no new document. Adopt one reviewed editable document,
   with rendered values and no live recipient links. Preserve the original template.
   Print or file delivery requires a separate host action. No guest mail dispatch.

Keep recipient values outside logs, undo labels, cursor diagnostics and package
settings. A recovered adopted document contains the approved text. A saved template
carries no file access or recipient table by default.

### Macros and other checks

`asset.macro` carries inert step lists. L2 execution lowers admitted steps to a typed
command transaction or a reviewed job when it produces files.
`crates/engine/src/session/run.rs:360` and `crates/engine/src/cmd/tools/actions.rs:150`
record accepted actions. Record concrete replayable edits with checked target selectors.
Keep discovery, consent, guest previews and ephemeral finding IDs out of recordings.
Revalidate permission, target, tracking and expected content before replay.
Missing entries identify the missing step before any mutation. Deny recursion.
VBA from foreign files is preserved data when its supported container permits it.
A guest never invokes a shell, script editor, CLI subprocess or raw MCP endpoint.

Document checkers project outline, styles, reading order, table headers, alt text and
authorized semantic ranges. Use native accessibility findings and tag machinery in
`crates/engine/src/cmd/accessibility.rs`, `crates/ui-egui/src/a11y.rs` and
`crates/pdf/src/exporter.rs`. The host checks the exact output for conformance.
Compare uses separately picked inputs and produces a reviewed result.
Sanitization builds a separate derivative from approved content, removes original
revision payloads and all selected metadata, and re-inspects staged bytes.
Refuse release on unresolved coverage, including retained unknown parts.
Core can stage an immutable signature artifact for the user. Remote signature requests wait for the network
phase. Private signing keys and signing decisions stay with the host or user.

### Output and cache boundaries

| Path | Required binding or fallback |
|---|---|
| Native JSON, supported Word package save, templates and recovery | NativeCopy when exact placement and references fit. Preserve records and fallback with no live call. |
| DOCX/DOCM/DOTX/DOTM, Flat OPC and WordML export | Use native field results; report preserved versus flattened or incompatible metadata per writer. Keep macro-capable flavors distinct. |
| HTML/XHTML, Markdown, RTF, ODT and LaTeX | Export native rich content or materialized results through `io_ext.rs:92` and `crates/formats/src/lib.rs:156`. Inspect chart replacement, citations, accessible math and optional review markup. |
| Plain text | `io.rs:505`. Emit the admitted native reading stream, field text and selected markup behavior. |
| Encrypted document outputs | Apply ordinary representation preflight before engine encryption and host-password processing in `io.rs:523`. |
| PDF and PNG | `io_ext.rs:138`, `:169`; `cmd/file.rs:598`; `strict.rs:228`. Resolve the actual page set, layer of review markup, font metrics and scale before rendering. |
| Print preview, offline Print to File, physical print | `crates/ui-egui/src/print_page.rs:370`, `printing.rs:311`; `crates/engine/src/print.rs:204`, `:211`, `:252`. Preview is draft. Delivery checks page selection, imposition, copies and spooled PDF before publication. |
| Merge to documents and merge to print | Bind selected row set, mapping and outputs. Use the same native preflight for every derivative before publishing or spooling. |
| Headless save, export, direct byte preview and recovery | Classify by user intent at the writer. Require the same snapshot and receipt as desktop; report missing interactive approvals. |
| Native clipboard and drag; foreign clipboard and drag | Preserve native fragments when representable. Evaluate foreign flavor as Delivery and omit only the blocked flavor. |
| Plugin exporter | Hand out one scoped semantic/layout snapshot. Validate output bytes and publish with the separately picked destination. |

`io.rs`, `io_ext.rs`, `cmd/file.rs` and `strict.rs` refer to the engine root.
Plain paragraphs and accepted edits need no installed checker to export.
Advisory missing check results warn when requested. Required configured checks block
delivery. Static fields with valid fallback warn. Required live refresh or missing
required representation blocks. NativeCopy retains unresolved records.
Transient marks, cards, ghost text and local personal data stay out of every writer.
Layout, proofing, rendered field and archive caches use distinct keys.
Preview and delivery use the same resolved snapshot and explicit markup policy.
Check warnings and sink conditions again just before publication.
Use [shared output intents and fallback rules](../persistence.md#6-export-and-final-output).

## 5. UI integration

| Surface | Placement and native owner |
|---|---|
| Proofing task pane | `panes.rs:176` and `proofing_pane.rs:98`. Add provider list and issue section. Make the body independently openable without a native spelling form. |
| Replace Proofing body | L3, explicit user choice. Keep Review buttons, native form state and restore action in host chrome. On restore recheck the native issue. |
| Add standalone pane | Extend `panes/host.rs:25`, `:77` and pane state by registered key. Start in the native right task area. Preserve close, order and focus. |
| Inspector and Navigation | Append a selection summary at `panes/inspector.rs:13` and issue badges beside headings at `panes/nav.rs:235`. |
| Ribbon and quick actions | Use Review or References groups and `ribbon.rs:88`. Add explicit contextual mini-toolbar actions through `mini_toolbar.rs:111`. |
| Context menu and search | Use `canvas/context_menu.rs:52`, `chrome/search.rs:110` and `dialogs/search_commands.rs:60`. Commands share the same eligibility results. |
| Text overlays and popovers | `canvas.rs:595`, `:618`, `:828`. Resolve local screen rectangles after layout. Preserve hit order with comments, links and native selection. |
| Status | `chrome/status_bar.rs:29`. Show scoped issue count and provider state with keyboard access. |
| New and Export | Use `backstage/home.rs:85` and `backstage/pages.rs:191`. Surface template options and output readiness. |
| Options | `options.rs:1155`, `language_packs.rs:624`. Host settings and permissions remain available with the body closed. |

UI paths in this table start at `crates/ui-egui/src/`.
Support accessible range navigation and exact diff readout. Preserve RTL geometry,
native tab order and KeyTips (`keytips.rs:204`) with caret commands active
when the document holds focus. Cap displayed results through shared paging.
Keep Restrict Editing, consent, track toggles, release review, export confirmations and
recovery in native chrome. A closed or replaced panel has no authority to read a story.
Opening a plugin pane requests its registered scope; it never expands it.

## 6. Persistence

Opening and recovery show committed values and run no plugin code (D24). One `hook.event` entry binds to one
event. The host delivers Opened at the first admitted demand of the session (D99).

Use host-owned placements with stable IDs, exact digest, state, parameters and fallback.
Attach field and object placements to their owning story element.
Use a document-owned collection for a shared connector snapshot or document-owned data.
Saved sources, structured citation clusters, accepted changes and math remain native data.
Record schema, known type and resource references through the common record codec.
The profile owns grants, bindings, pane choice, personal dictionaries and general settings.
Autosave and recovery carry the last committed records together with the native model.
Keep text findings, remote results, credentials, job caches and inactive previews out of both.

Typed JSON currently ignores unmodeled data at the tree boundary. Use the
[versioned native envelope](../persistence.md) with stable node keys and lossless
retention. Verify refusal in the old reader. Keep explicit plain export for older editors.
Use recovery's engine routes in `crates/engine/src/recovery.rs:25`, `:64`, `:82`.
Keep the `.wcraft` ZIP free of Word package entry points, including root relationships
and `word/document.xml`. Put new snapshots in a separate versioned recovery root with
matching package and metadata. The [old desktop scan](../research/persistence-review.md#reader-examples)
can list an earlier JSON generation after rejecting a newer one. Import old recovery
into a new copy. Never adopt the old pruning slot for live records. Include placements,
anchors and retained parts in snapshot equality and history joins. Break a join at conversion.
Unknown well-framed records pass through with intact bytes and references.
General unknown DOCX paragraph XML is retained when the native fingerprint remains
unchanged, bounded by `crates/doc/src/kept.rs:16`. It can be lost on edit and is
skipped by .wcraft.json. Give plugin records a separate retention path and test
foreign edits without relying on unknown paragraph markup.

For Word packages store private placement bytes in a bounded Craft custom XML part
with a package-level relationship. Use stable native anchors for placement owners
and verify the owner, fallback and references on read. Relinking needs exact authored
identity. If Word or another writer removes the part or the anchor, keep the native
fallback and surface detached provenance when detected. Qualify preservation when
the target changes, moves only, or sits in a copied template.
Preserve foreign ADDIN and bibliography parts independently.
Do not generate a foreign reference-manager code unless a tested adapter owns that export.
DOCX must stay freely readable in Word when all Craft parts are removed.
Before qualification, treat Word formats as Delivery with an explicit loss report.
Flat OPC can retain Craft parts only after the same tests. WordML, RTF, PDF, text,
HTML/Markdown, PNG, LaTeX and ODT get native equivalents or a materialized fallback.
Signed and encrypted native flows retain host policy.

When the package is missing or off, show saved math, display text or drawing with
an unavailable reason. Refresh and editing the plugin parameters need the exact pin.
An explicit Freeze converts a static value to its native representation.
Reinstall or a reviewed upgrade retains a
clear version boundary. Tests compare missing, disabled, damaged and future versions.
[Placement and upgrade rules](../persistence.md)

## 7. Required changes to the app

Keep the kit-facing crate within `adapter.lines` (2,500 handwritten non-test Rust lines).

### Revision 2 host seams

Jobs use the shared unit budget `job.unit`, record progress with `cx.checkpoint(&cursor)` and load
`cx.cursor::<T>()` on explicit Resume. The host reacquires handles, validates native dependencies and can let the
user keep a checkpointed partial result. Reopen never resumes a Job.

When a session entry declares `common::OwnData` in `type Access`, the placement owner checks the package and
installation before allowing `tx.set_placement_data` or `tx.placement_blob`. Native save and undo retain sealed
blob references through the common codec.

| Level | Contract | WordCraft owner |
|---|---|---|
| L0 | Offline `.craftlicence`, validated `asset.model` and `.craftmodel` packs | Desktop bootstrap and Plugins window, with `crates/engine/src/packs/store.rs` for resource identity |
| L2 | Projection pages, ordered list edits, linked ranges, Job checkpoints and one undo group per run | `DocState`, `crates/engine/src/session/{run,history,layout}.rs`, `crates/engine/src/cmd/mailings.rs` and the Plugins task UI |
| L2 | Range reads, explicit snapshots, folder pages and saved locations | File picker and `crates/engine/src/{io,io_ext}.rs`; recipes save location names. The broker rechecks the file or root identity |
| L2 | Scoped cache and index, with sizes, sensitivity and Clear | Desktop profile and persistent document identity in `DocState`; the Plugins window owns storage controls |
| L2 | `inference@1` | Desktop bootstrap supplies the kit compute context with CPU fallback; proofing hooks schedule bounded calls and the Job path takes slower input |
| L2 | Draft-bound pages, host preview and publication | `session/layout.rs` renders the pending document in the host dialog or preview surface. The command opens the bound page last. `io_ext.rs`, Print to File and merge route file outputs to the publication broker |
| L3 | Placement-bound page, data and blobs, measured fallback and shared record codec | Story element owners in `crates/doc/src/{para,control}.rs`, managed storage and `docx` package writer. L3 fields and charts retain exact saved data and fallback without activation |

Keep the adapter crate focused on mapping, dispatch and slots. Domain work sits in
the native owner. The kit owns scheduling, validation, results, UI rendering, checks,
caches, macro validation, codecs for shared records and grants.

### Changes to make once in craft-libs

1. **L · Shared document and record codec.** Generic length-bounded unknown record retention
   plus version/read gate in craft-doc and the consuming format facade. Unlocks lossless save.
   Proof: old reader refuses a destructive rewrite and new reader preserves exact unknown bytes.
2. **M · Stable identity helpers.** Generic key allocation, copy remap and reference validation
   in craft-doc. Unlock durable family references. Proof: move, copy and undo with nested owners.
3. **M · Command metadata.** Registry exposure flags and typed effect/schema export support in
   shared command code. Unlock generated offers. Proof: missing effects prevent offer generation.
4. **L · Craft UI named slots and placeholders.** Place keys, add/append and restore behavior in
   ui-panels and shared theme/accessibility bindings. Proof: removed replacement returns native focus.
5. **M · Shared parameter bridge.** Use typed scalar, enum and resource settings with stable IDs.
   Unlock generated field/provider controls. Proof: schema upgrade retains a known value and rejects a bad type.

### Changes in WordCraft

1. **M · Install and binding.** Add `crates/plugin-adapter`, desktop bootstrap and Plugins action.
   Wire the desktop offer first. Test install/off/enable, wrong target and headless parity.
2. **L · Command dispatch.** `engine/src/lib.rs`, `cmd.rs`, `session/run.rs`; use the typed effect
   registry and one principal-aware ingress. Test UI, CLI and MCP yield the same admitted proofing edit.
3. **L · Guarded transaction.** `session/run.rs`, `session/history.rs`, `doc_state.rs`; add private
   proposal acceptance and draft mutation with a monotonic commit sequence.
   Test final-operation failure, undo/redo, saved history and pending formatting.
4. **XL · Identity and native writers.** `doc/src/{lib,para,position}.rs`, `engine/src/io.rs`,
   `docx/src/lib.rs`, `recovery.rs`; persist story/paragraph keys and parallel placement records.
   Test reorder, edit, DOCX round-trip, unknown parts, newer record and recovery with an empty store.
5. **L · Text and table projection.** `layout/src/para/proof.rs`, `doc/src/position.rs` and adapter.
   Expose admitted grapheme ranges, nested cells and typed edits. Test RTL, inherited language and
   sentinel, hidden and tracked canaries before any call.
6. **L · Checker and completion hooks.** `engine/src/cmd/review/proofing.rs`,
   `session/run.rs`, `ui-egui/src/canvas.rs` and the IME path. Reuse the kit scheduler.
   Test no preedit, stale result, partial form, saturating guest and paste bursts.
7. **L · Text UI.** `ui-egui/src/{panes,proofing_pane,canvas}.rs`, `ribbon/review.rs`,
   context menu and status. Test split-page bidi marks, keyboard diff review, restore and no print marks.
8. **M · Language resources.** `engine/src/packs.rs`, `packs/store.rs`, `ui-egui/src/language_packs.rs`.
   Offer installed typed dictionaries to the built-in consumer and package resources to bound entries.
   Retain verified host downloads and user control. Test offline proofing across pack install/remove,
   no inherited guest network, and independent personal dictionary settings.
9. **XL · Live fields and references.** `doc/src/para/inline_object.rs`, `cmd/citations.rs`,
   `cmd/equation.rs`, `layout/src`, `docx/src`, `ui-egui/src/ribbon/references.rs`, Zotero bridge.
   Test multi-field bibliography update, foreign ADDIN passthrough, math fallback, DOCX reopen
   and no layout callbacks into guests.
10. **L · Merge and selected data.** `engine/src/cmd/mailings.rs`, preview and writer.
    Test invalid row and revoked source abort an assembled output group before publication.
11. **L · Structured review.** `cmd/review/{comments,changes}.rs`, accessibility and inspector paths.
    Unlock typed repair and named protected reads. Test alternate stories, inaccessible parents, locked
    controls, and independent artifact tag validation.
12. **XL · Delivery and sanitization.** `engine/src/{io,io_ext,print,strict}.rs`, file, inspect, merge,
    PDF and UI printing. Enumerate sinks in conformance. Test every route with unresolved and independent
    placements, rollback on writer failure, and a clean derivative containing zero seeded private values.
13. **M · Macros, MCP and CLI.** `cmd/tools/{specs,actions}.rs`, `mcp/src/live.rs`, desktop control,
    CLI dispatch. Preserve public automation behavior and expose typed plugin invocation with its own
    principal. Test no approval by replay and no arbitrary initial command in a plugin call.
14. **L · Artifacts and equivalents.** Chart, control and object model, DOCX and format exporters.
    Unlock L3 chart and widget use. Test missing package across Word-native, PDF and static fallback.
15. **M · Future collaboration seam.** Native accepted remote adapter at the same publication boundary.
    Test two actors, rejected overlap and local inverse behavior in isolation before any live rollout.

Paths in the list start at `crates/` unless already qualified.
The same checker package proves compatibility only when both editors use portable
`text` types. WordCraft's tracking, document codecs and delivery remain app proofs.

## 8. Reference plugins

The workload is the behavior described by each inventory row. Buildability describes a
Craft implementation of that behavior. The package does not run the reference plugin.
L0 covers Assets, L1 Processors, L2 session work and L3 Elements or deeper UI/transfer.
Partial means a usable subworkflow exists in core. Blocked means the defining behavior
requires missing authority, infrastructure or semantics.
Use the [100 individual checks](../needs/checks/wordcraft-workflows.md) for the
[WordCraft inventory](../../redesign/apps/wordcraft.tsv). The [operation grades](../needs/checks/office-contract.md)
distinguish proposed seams from callable edits. A citation provider can supply source
records independently of the missing cluster and bibliography edit bindings.
In every row a text checker or completion also needs scoped `document.read` and
`document.propose` for its declared result. The table highlights additional requirements.

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| WC001 Grammarly for Windows and Mac | `text.checker`, `text.completion`, `ui.panel` | Family | `network` only in the later phase | Blocked · The local proof below exercises a separate house-style checker. |
| WC002 ProWritingAid Word Add-In | `text.checker`, `doc.checker`, `ui.panel` | Family | `document.propose`; `document.read` for chosen manuscript and named metrics; `network` for hosted reports | Partial · Local consistency and readability reports across chapters. |
| WC003 LanguageTool for Microsoft Word | `text.checker`, `ui.panel` | Family | `document.propose`; bundled grammar and dictionary locally; `network` for named cloud operation, or local-service for a reviewed local server | Partial · Pinned rules and visible diagnostics. |
| WC004 PerfectIt | `text.checker`, `doc.checker`, `ui.panel` | Family | `document.propose`; `document.read` for chosen chapters; `files` for a picked style sheet | L2 · Compare spelling, hyphenation and capitalization across selected chapters. |
| WC005 WordRake for Word | `text.checker`, `command` | Family | `document.propose`; no network for local concision rules | L2 · Show exact deletion and replacement diffs. |
| WC006 BriefCatch | `text.checker`, `ui.panel` | Family | `document.propose`; `document.read` for chosen text | L2 · Local legal style rules with a reviewed diff. |
| WC008 Writefull for Word | `text.completion`, `ui.panel` | Family | `document.propose`; `network` for selected scholarly text to a named provider | Partial · Local rewriting with a packaged model. |
| WC010 QuillBot Word Add-in | `text.completion`, `ui.panel` | Family | `document.propose`; `network` for remote paraphrase of reviewed text | Partial · Local rewriting with a bounded model. |
| WC015 DeepL for Word | `text.completion`, `ui.panel` | Family | `document.propose`; `network` for selected text and language pair | Blocked · D67 defers the hosted translation workflow. |
| WC016 Claude for Word | `text.completion`, `doc.checker`, `ui.panel` | Family | `document.propose`; `document.read` for chosen context; `network` for approved prompt and text | Partial · Local writing assistant with bounded context. |
| WC017 Wordfast Classic | `data.connector`, `text.completion`, `command` | Family | `files` for translation memory; `document.read` and `document.propose` for selected passages; `network` for remote memory lookup | Partial · Local segment alignment and a durable native document. |
| WC020 Microsoft Editor in Word for the web | `text.checker`, `text.completion` | Family | `document.propose`; `network` for reviewed cloud proofing | Partial · Native-quality offline spelling and grammar. |
| WC021 Zotero Word Plugin | `cite.source`, `element.field`, `ui.panel` | App command | `files` for picked local metadata. The host inserts citations. Live guest lookup needs an authenticated local service in the later phase | Partial · Core snapshot; L3 live field path. The independent built-in bridge remains. |
| WC022 Mendeley Cite | `cite.source`, `element.field`, `ui.panel` | App command | `network` for the account library in the later phase | Blocked · A picked export supports an independent citation source. |
| WC023 EndNote Cite While You Write | `cite.source`, `element.field`, `ui.panel` | App command | `files` for a picked export and `document.edit` on insert; local-service for a named local library if qualified; `network` for hosted sync or lookup | Partial · Preserve foreign field results independently. |
| WC025 Paperpile for Word | `cite.source`, `element.field`, `ui.panel` | Family | `files` for local metadata; `document.edit` for source insertion; `network` for library search | Partial · Snapshot and local references before broker. |
| WC029 Litera Best Authority | `doc.checker`, `element.field`, `ui.panel` | App command | `document.read` for authorities and page layout; `document.propose` and `document.edit` for reviewed marks and table insertion | Partial · Read folios. Generating a native authorities table still needs an insertion operation. |
| WC031 Lexis for Microsoft Office | `cite.source`, `doc.checker`, `ui.panel` | Family | `document.read` and `document.propose`; `network` for exact approved legal lookup | Partial · Local checks cannot replace licensed case search. |
| WC032 Thomson Reuters Drafting Assistant | `doc.checker`, `cite.source`, `ui.panel` | Family | `document.read` and `document.propose`; `network` for named licensed lookup | Partial · Offer local structure and citation hygiene first. |
| WC037 Word Coauthoring | `hook.event`, `ui.panel` | Common | `document.read` for future scoped committed deltas | Blocked · Requires native synchronized identities and inverse operations. |
| WC038 Word Track Changes | `text.checker`, `command` | App command | `document.read`, `document.propose` for suggestions and separate `text::Review` under `document.edit` | L2 · Track accepted suggestions. Decide existing changes separately under native rights. |
| WC042 Word Document Inspector | `doc.checker`, `job` | Common | `document.read` for selected metadata categories; `document.propose`; `files` for release copy | Partial · Check admitted categories only. Withhold a clean verdict without complete artifact inspection. |
| WC048 Draftable for Office | `job`, `ui.panel` | Family | `files` for a second document; `document.read` and `document.propose` for comparisons | L2 · Produce matched diffs and reviewed native operations. |
| WC051 RedactPro | `doc.checker`, `job`, `io.exporter` | Family | `document.read` and `document.propose`; `files` for derivative | Partial · Locate admitted matches. A sanitized native copy and independent verification remain open. |
| WC053 Contract Companion | `doc.checker`, `text.checker`, `ui.panel` | Family | `document.read` for the admitted document and `document.propose` for precise repairs | L2 · Local defined-term and cross-reference rule pack. |
| WC056 Docusign for Word | `job`, `io.exporter`, `ui.panel` | App command | `files` for chosen output; `document.read` for selected content; `network` for authorized signing request upload | Blocked · Local preparation can stage and hash a copy. The signature request waits for D67. |
| WC061 officeatwork — Template Chooser | `asset.template`, `asset.source`, `ui.panel` | Common | `files` for selected packs; `network` for hosted tenant template search; `document.edit` for native insert | Partial · Local gallery and detached templates in core. |
| WC067 SmartDocs | `asset.template`, `element.widget`, `command` | App command | `document.read` for selected schema; `document.edit` for assembly; `files` for optional local data | Partial · Use an approved template. Control creation and conditional assembly need typed bindings. |
| WC068 DocXtools Companion Numbering | `doc.checker`, `command` | App command | `document.read` and `document.propose` to preview list repairs; `document.edit` for explicitly invoked batch | L2 · Validate style and numbering remap in preview. |
| WC075 Word Mail Merge | `data.connector`, `command`, `job` | App command | `files` for picked data, `document.read` for template and approved fields, `document.edit` for slot insertion and new document | L2 · Produce local letters. No guest mail dispatch. |
| WC076 Excel-to-Word Document Automation | `data.connector`, `element.field`, `command` | Family | `files` for picked table; `document.edit` for bound fields; host-owned sibling link | Partial · Refresh existing keyed occurrences. No table resize or inherited file authority. |
| WC083 Word Accessibility Checker | `doc.checker`, `ui.panel` | Family | `document.read` for accessible nodes and `document.propose` for repairs | L2 · Check structure on the exact visual and semantic projection. |
| WC084 Grackle Office | `doc.checker`, `io.exporter`, `ui.panel` | Family | `document.read` and `document.propose`; `files` for staged delivery | L2 · Local semantic checker and independently verified export. |
| WC085 axesWord | `doc.checker`, `io.exporter` | Family | `document.read` for tagged structure and `files` for staged output | L2 · Verify required tag, order and alt-text relations. |
| WC087 Adobe Acrobat PDFMaker | `io.exporter`, `job` | Family | `document.read` for print snapshot and `files` for output | L2 · Native and separately checked PDF delivery. |
| WC088 WordToEPUB | `io.exporter`, `doc.checker` | Family | `document.read` for scoped semantic content and `files` for EPUB | L2 · Build and validate reading order and navigation. |
| WC092 MathType for Microsoft 365 | `element.field`, `ui.panel`, `command` | App command | `document.edit` for semantic math and `document.read` for chosen formulas | With loss · Offline math editing with OMML where representable and accessible fallback. |
| WC098 TAU Format | `doc.checker`, `ui.panel`, `job` | Family | `document.read` for structure and layout; `document.propose` for reviewed improvements | L2 · Conformance checker with bounded repagination preview. |

### Checked product coverage

**1 buildable · 4 buildable with a stated loss · 5 blocked** across 10 checked Word product rows.
The checked baseline is 0 / 5 / 5. See the [study](../needs/office-notes.md#3-teardowns) and its
[independent check](../needs/checks/office-notes.md#4-verdicts-retested). Verdicts are design assessments.

| Rows | Verdict | Basis after pass 12 |
|---|---|---|
| W6 Litera Contract Companion | Buildable for the local check | D88 and D145 let the checker compare admitted definitions, destinations, list labels and folios and propose anchored repairs. Use host navigation. Withhold document-wide conclusions on partial input. [Related documents and field repair](../needs/checks/office-contract.md#workflow-and-product-checks) exceed this single-document check. |
| W2 LanguageTool | With loss | Local basic rules. Hosted premium checks and local servers wait for D67. The local peer must also authenticate. |
| W3 Zotero | With loss | Picked sources, native fields and reviewed D88 conversion. D182 lookup cannot edit occurrence locators and refresh the bibliography together. Live library access waits for D67 and an authenticated peer. |
| W5 MathType and ChemType | With loss | D91 supplies declared fonts, metrics and outlines. The port still implements math layout, and vendor format and activation parity are outside the offer. |
| W7 HotDocs | With loss | Typed inputs and local merge. General branching interviews and shared answer formats lack a contract. Hosted assembly waits for D67. |
| W1 Grammarly, W4 Mendeley Cite, W8 DeepL, W9 Docusign, W10 Copilot in Word | Blocked | Branded cloud checks, library, translation, signing and file grounding wait for D67. O1 keeps continuous online proofing off. Local models, picked citations and prepared artifacts are separate workflows. |

### Recommended inventory additions

| Add | Change or flag |
|---|---|
| HotDocs interactive assembly, ChemType and a separate Copilot row for file grounding | Tag the retired Grammarly Office add-in as history and keep the desktop integration separate. |

### Grammarly-style proof in core

1. Pack a local `text.checker`, optional `text.completion` and inert dictionary/model
   entries together. Each binding declares its own authority. Use a license-compatible
   dictionary and deterministic rules for duplicated words, spelling, capitalization,
   agreed punctuation and term preferences. Add a small supported local model for
   rewrite ranking where resource budgets permit.
2. Install from file. The entries are off. The user enables proofing and grants
   `document.propose` and `document.read` for the chosen text. Continuous checking
   beyond the selection requires a separately declared and approved broader read.
   Hidden and private stories remain outside the projection.
3. Type a repeated word in a multilingual paragraph. With the selection-only example,
   expect no input at a collapsed caret. Select the complete paragraph with its boundary
   roles. Submit only the [admitted windows](../adapter.md#510-per-keystroke-providers). A trap or late reply has no effect on the caret.
   The issue shows a clipped underline, one card and one entry in Proofing.
4. Read the original and replacement aloud or inspect the whitespace diff.
   In a tracked file, accept with native Track Changes on. WordCraft records one
   attributed history step. Undo once restores the exact original. A rejected
   suggestion dismisses only its current occurrence. An explicit Add to Dictionary
   updates the current local user's dictionary through native UI.
5. Reopen, print and export with the package disabled. Native edits survive, screen
   adornments vanish, and unaccepted proposals appear nowhere in the document or output.
   Repeat the same package in DesignCraft on identical admitted text and language.
   Compare canonical findings independent of fonts and screen layout.

### Online proof after the broker ships

The D67 gate refuses online and local-service proofing in core. A later phase can offer a reviewed selection
check using the named host operation and scoped grant. Review binds the exact outgoing text or staged artifact to
the account and destination. Typing stays local under O1. Check that hidden stories, tracked deletions, comments
and dictionaries are absent from the reviewed payload, and that a changed grant or input retires the reply.

<a id="10-risks-and-open-questions"></a>

## Risks and open questions

| Risk | Measurement or decision |
|---|---|
| Typing cost and model cold start | Compare p95/p99 input-to-caret, frame stalls, copied bytes and queue depth with off/on and an over-budget provider. Record desktop and browser independently. |
| Cluster or Unicode boundary corruption | Generate multi-run grapheme, bidi, tables, fields and skip-gap fixtures. Compare projected spans, native round trip and impossible cross-gap edits. |
| Tracking and history divergence | Inspect native revisions, selection, last undo label and redo for accept, undo, failed grouped accept and revoke. |
| Old reader discards records | Establish a format discriminator only after exercising the oldest supported JSON reader, recovery, DOCX and the reference Word round trip. |
| Field pagination loops | Stress citations, notes, page fields and result width changes. Require bounded native layout convergence or an explicit unresolved result. |
| Sensitive offline or online leakage | Use canaries in hidden text, comments, tracked deletions and dictionaries. Inspect guest buffers, logs, cache, recovery and broker preview. |
| Print and export bypass | Trace every sink in §4 and assert one delivery preflight for native GUI, headless, merge, print and direct byte outputs. |
| Collaboration race | Run overlapping committed operations from two actors and verify current grants, exact target and author-local inverse before enabling sync. |

<a id="9-first-five-proof-plugins"></a>

## 9. First work packages and closing proofs

After FilmCraft F5, follow the [text comparison](../roadmap.md#the-text-pair).
Prove the checker independently of completion and the separate mixed-style rewrite.
Require fresh review on every document revision in the first release.

1. **L0 · Records and binding.** In a writable fork, reuse EffectCraft's local package lifecycle, target offers,
   version gate and recovery harness. Close with an installed-but-off package and exact unknown records through
   save and reopen. Prove an old writer refuses a document it cannot retain.
2. **L2 · Repeated words and local completion.** Reuse the shared admission and staged-edit path. Run identical
   checker bytes in WordCraft and DesignCraft over RTL, emoji, IME, a protected field and a moved cell. Close with
   matching findings, a stale completion discarded, one tracked edit corrected by one Undo and a clean PDF.
   Run the [mixed-style case](../sdk-examples.md#f-doubled-words-a-textchecker-with-a-fix) and decide an unrelated native revision separately.
3. **L2 · Selected-data assembly.** Wire the mailings source and linked ranges to the broker, bound dialog and
   native layout. Close with correct computed labels, a changed schema refused, one reviewed refresh and a
   failed or revoked all-or-none publication that leaves prior destination bytes intact.
4. **L3 · Citation, math and saved fallback.** Convert a recognized foreign field, undo it, keep an unknown
   field inert and reopen with the package absent. Close with saved baseline, exact supported Word round trip
   and independent inspection of PDF and a sanitized derivative.
