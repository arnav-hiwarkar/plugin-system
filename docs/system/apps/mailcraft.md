# MailCraft

Revision 2 · 12 December 2026 · D19, D24, D56–D58, D63–D68, D76, D78, D95, D97, D99, D102 and D105.

Design for Outlook workflows. Nothing described in this chapter is built yet.
[Pass 13](../needs/checks/publishing-contract.md#pinned-source-checks) verifies selected source paths.
Other paths below are from the study.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) ·
[permissions](../permissions.md) ·
[UI](../ui.md) · [persistence](../persistence.md) · [Office Add-ins prior art](../research/prior-art.md#office-add-ins)

## 1. Snapshot

MailCraft is a desktop mail, contacts, task and calendar client. The UI study used
`14cad0f656b337fec30542f317d22f7d97bc59c1`; the earlier domain study used `81be7e70`.
`model`, `engine`, `html`, `spell`, `host`, `ui-egui` and `mcp` divide local
model, command processing, display, sync jobs and automation.
No web editor or target parity is established by the supplied study.

| Boundary | From study, not verified |
|---|---|
| Dependencies | No craft-libs or Craft UI link in the audited lockfile. egui/eframe 0.37.0 from crates.io, winit `UCSLabs/winit@1477b126`. |
| UI entry | `apps/mailcraft/src/main.rs:207`, `:211`, `:277`; `crates/ui-egui/src/lib.rs:1996` `MailApp`. Fixed reader, compose, folder and schedule panels. |
| Command registry | `crates/engine/src/lib.rs:159` `CommandSpec`; the older study counted 443 constructor sites across engine and UI. Sites and distinct active commands differ. |
| Model | `crates/engine/src/session.rs:1413` `Session`, local mailbox, compose state, selection and calendar/tasks. `crates/model/src/rich/body.rs:76` `RichBody`. |
| Format | Local mailbox and draft persistence plus server sync. Existing interchange includes PST import, calendar data and rendered print. Exact native mailbox codec and version gate require a fresh audit. |
| Undo | `crates/engine/src/session.rs:1567` snapshot history and `:5422` guarded execution. `crates/engine/src/undo.rs` accounts for server-touched values. Send and permanent deletion are irreversible. |
| Render and sync | HTML becomes native display blocks in `crates/html`. Compose renders `RichBody`. Native sync jobs own account I/O, with `sync.request` and `sync.apply` boundaries. |

[MailCraft domain study](../../redesign/apps/mailcraft.md) ·
[Workspace adapters](../../redesign/pair/adapters-workspace.md#mailcraft)

## 2. Kinds hosted and slots

Generate `offers/mailcraft.desktop.json` from the slots below, at version `1.0` for the listed contracts.
Desktop and its headless runner share the same entry and scope checks. A web build has no plugin offer in this pass.

| Kind | Slot | Built-in seam from study, not verified | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset`, `asset.template`, `asset.snippet` | Signature, draft template and Quick Text list | existing compose and signature actions | L0 | M · materialize safe rich blocks |
| `asset.dictionary`, `asset.model` | Compose proofing resources | `crates/spell/src/lib.rs:47`, UI `spelling.rs` | L0 | M · offline lexical/model resources |
| `asset.theme`, `asset.workspace`, `asset.keymap`, `asset.locale` | Appearance, task pane layout, shortcuts and labels | `crates/ui-egui/src/chrome.rs:358`, `:473` | L0 | L · first shared UI integration |
| `asset.macro` | Reviewed draft and categorization recipes | `crates/engine/src/lib.rs:159` registry | L0 | M · only typed local steps |
| `text.checker`, `text.completion` | Compose underlines and Rewrite | `crates/ui-egui/src/spelling.rs:119`, `:846`, `compose/editor.rs:866` | L2 | L · privacy, IME and undo |
| `doc.checker` | Reader analysis, draft advice and calendar conflicts | `crates/engine/src/send_warnings.rs`, `cmd/item_from_message.rs` | L2 | L · distinct reader and draft scope |
| `data.connector`, `asset.source` | CRM/reference sidebar and draft assets | `cmd/item_from_message.rs`, reader panes | L2 | L · chosen inputs and separate review |
| `io.importer`, `io.exporter` | Message/archive input, calendar or local report output | native PST, calendar and print flows | L2 | L · safe format and sink policy |
| `command` | Mail ribbon, compose tools and calendar actions | engine `CommandSpec`, `session.rs:5422` | L2 | L · exact target and no send path |
| `ui.panel`, `ui.inspector` | Reader and compose task panes, calendar and task details | `mail_view.rs:136`, `calendar_view.rs:1142`, `tasks_view.rs:57` under UI | L2 add, L3 extend/replace | XL · shared UI qualification |
| `ui.param`, `ui.page`, `ui.status` | Analysis options, export dialog and reader summary | `crates/ui-egui/src/chrome.rs:473` and compose settings | L2 | M · proof without extra reads |
| `ui.overlay` | Host-rendered draft underline and calendar preview | `crates/ui-egui/src/spelling.rs:846`, `calendar_view.rs:1142` | L2 | L · anchors and trusted chrome |
| `ui.decorations` | Scoped message and task row status | `crates/ui-egui/src/mail_view.rs:136`, `tasks_view.rs:57` | L2 | M · authorized visible targets only |
| `tool.pointer` | Calendar planning overlay | native week view in `calendar_view.rs` | L2 | L · collision, focus and timed recurrence |
| `job` | Analyze chosen mail, draft or free/busy and stage artifacts | `crates/host/src/jobs.rs` | L2 | L · immutable scope and no sync on trial |
| `hook.event` | Selection, draft and named committed rule events | selection, compose and sync apply paths | L2 | M · scoped event generation |
| `hook.check` | Local draft review and file delivery check | `crates/engine/src/send_warnings.rs` and output routes | L2 | L · exact revision, advisory draft result |

### Extension offers

| Extension | Kind | Slot | Level |
|---|---|---|---|
| `inline@1` | `text.completion` | Compose caret | L2 |
| `inference@1` | `text.checker`, `text.completion`, `job` | Local proofing, selected rewrite and explicit draft analysis | L2 |
| `preview@1` | `command` | Pending edit in a host dialog or page | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | Reviewed local batch and headless replay | L2 |

MailCraft starts running entries at L2, with the headless runner. Native draft, mail and calendar data stay
interoperable. MailCraft offers no Processor or Element slot. Unlisted kinds and extensions have no slot.

## 3. Document API

Offer `text` for selected rich draft spans and admitted mail display blocks.
Offer the common node model for the currently authorized account container,
message, draft, task, event and rule. Calendar recurrence uses app commands
and native projection. Keep scope at the selected message, draft or events.
An account handle qualifies item identity without exposing credentials
or enumerating mailbox content. No whole-account default or cross-account search.
A thread relationship is a separately approved read. The `Session` projects only admitted fields
through `query.project::<T>()`. Take leased handle pages only for admitted targets that need edits.
Apply ordered draft/item list edits in native undo, rechecking the account and field scopes.

| Node | Public shape when authorized |
|---|---|
| Folder or query result | Selected owner and display label; no implied mailbox traversal |
| Message | Subject, sender and visible header fields, received time, admitted display blocks, attachment descriptors, user-selected flags |
| Draft | Account-local identity, format, subject, admitted body ranges and separately approved visible recipient fields |
| Calendar event or occurrence | Local or UTC interval, time zone, busy status, recurrence scope, initially no attendee data |
| Task | Title, due time, chosen link, category and completion state |
| Rule | Named condition and reversible local action description |
| Attachment | Safe name, MIME type, size summary and picked payload authority when given |

Typed edits replace selected draft text, insert a signature fragment, set a local
label or follow-up, propose item-from-message fields, prepare a local appointment,
and edit an allowlisted reversible rule. Preserve protected quote boundaries.
Route native validation through an exact selected account, view and undo target.
A declared grant cannot invoke dispatch for an irreversible action.
Shared approval and existing agent policy are cumulative ceilings.
Server-published outcomes need native authority and cannot join a plugin transaction.

Classify the active registry with Query, Edit and Job classes and Normal, Management,
Core and Internal marks. Use `CommandSpec`, `agent::classify`, typed resolved effects,
account and selection as inputs. Count native CLI, UI and shared IDs
with ledgers. The study exposes one exact ID below and named workflow seams.
Resolve other IDs from the implementation registry to avoid assuming their spelling.

| Priority | Built-in workflow | Extension operation |
|---:|---|---|
| 1 | Select/read message | One authorized local view |
| 2 | Read body | Sanitized display blocks |
| 3 | List attachment descriptors | Declared selected summary |
| 4 | Open picked attachment | Host file picker/inspection route |
| 5 | Mark read | Typed local flag edit |
| 6 | Categorize | Native category with preconditions |
| 7 | Add follow-up | Local due time and status |
| 8 | Clear follow-up | Reversible checked edit |
| 9 | Search selected scope | Narrow local result, no mailbox authority |
| 10 | `mail.itemFromMessage` | Prepare task, event or contact proposal |
| 11 | New draft | Host-reviewed local draft |
| 12 | Replace body range | Typed rich text operation |
| 13 | Insert signature | Materialized native fragment |
| 14 | Set draft subject | Explicit local edit |
| 15 | Preview event | Local tentative plan, no invites |
| 16 | Inspect calendar availability | Approved busy intervals only |
| 17 | Complete task | Scoped transaction |
| 18 | Test a rule | Local preview with bounded inputs |
| 19 | Export calendar artifact | Picked explicit destination |
| 20 | Print chosen item | Admitted native preview and print |

`compose.send`, reschedule/send-later publication, permanent deletion, automatic
reply delivery, bulk forwarding, account settings, passwords, trust, unsubscribe and
external headers remain closed to plugin invocation. The user may use native commands
on the resulting draft as a separate action after native adoption.

## 4. Evaluation integration

### Read pane, compose and private recipients

The reader provides selected authorized message headers and sanitized native blocks.
Do not hydrate attachments, resolve embedded URLs, fetch pixels, execute HTML or
deliver a payload to external CRM when a pane opens. Links display as inert text.
The entry may prepare a local task or pick a destination file. A local `Connector { schema, pull }` reads
picked records in revision-stamped pages and honors cancellation between pages. Any later upload binds the reviewed
fields, recipient and account under the D67 broker. Hide Bcc, recipient suggestions, contact identities,
other folders, thread bodies, attachments and quoted remote content by default.
Bcc stays unavailable to guests in the first offer, including metadata and counts.
Project explicitly approved To/Cc values only for allowed preview with a bounded
selector. Selection and grant intersections apply before counting.
Show native warnings in trusted UI only. Even a warning category can depend on Bcc.

Compose proofing reuses the portable `text.checker` driver. Select committed
paragraph windows from `RichBody`, with language, style and quote boundaries.
Capture draft ID, account, revision, expected range and quote/edit scope.
Suppress during IME preedit at `compose/editor.rs:1332–1358` on the UI pin. Use an off-thread local
worker and one current foreground request. The host paints underline geometry in
`spelling.rs:846` and a suggestion card. Accept enters one reversible native
`RichBody` edit on the local copy. Apply D145 to the exact run slices, quote boundaries and expected text. A completion ghost also expires on
caret movement, compose closure or a switch to a different forwarded message.
Foreground proofing and completion use the [Provider, per keystroke](../limits.md#3-one-call-by-shape) row
with `call.work` (20 ms) and `call.elapsed` (50 ms). Use the kit's local inference for admitted content,
and send longer work to an explicit Job. Hosted writing and translation wait for the network phase (D67).

### Local drafts and sync

At L2 use a pure peek on the already selected local snapshot. Do not select, mark read,
download or generate a receipt to satisfy a query. A protected, partial or unloaded field
stays unavailable. Run the same query twice on an unread message with sync paused. Compare
the mailbox, outgoing operations, undo stack and eventual sync payload with a control that
never ran the query. Project only field-scoped opaque generations. A hidden-only change
neither triggers a guest event nor changes a guest-visible count, stamp, warning or cache
result. Revalidate the full envelope privately in native Send, even when guest advice is unchanged.

Separate the connected mailbox from the local working copy. Offer local labels and reminders
in an app-owned overlay. For text edits require an already detached local draft or the
user's explicit native creation of one from permitted fields. Never clone an undisclosed
recipient list into it. Keep working copies, tentative appointments, rules, undo and recovered records out of every
sync diff, queue, scheduled action, remote search, invitation and automatic reply path.
`local_only` on one provider is insufficient evidence. Withhold a mutation where exclusion
cannot be enforced. The user may later move visible reviewed content into native compose
through a distinct host action. Recheck account, current target and recipients there.

For MA015 use the [generated draft operations](../sdk.md#75-app-commands). Seal the current
account, permitted local subject and rich body template, typed slot-to-column map, one
address column, pull generation and ordered unique row keys. No template-supplied recipients,
header controls, remote images, active links, file expansion, signatures with external
references or attachments. Resolve one valid mailbox per key in the host. Reject missing or
ambiguous fields and duplicate destinations before staging. Substitute text as inert runs.
Review the resulting addresses, subject and body per key in native chrome, including any
identical display names. A different order, grant, source, account or template expires review.

Commit the bounded list to one local collection as a single undo step or keep none. Key
adoption by host review identity and row key. Replay reports existing outcomes without
recreating drafts, even after a crash or undo. No automatic resume. Keep only materialized
local content and host recovery identities. No saved table, live binding or recipient data
in package settings. Sending, campaign history and tracking are absent.

### Calendar, rules and native Send

A calendar panel receives local free/busy intervals in one captured time zone and
selected date range. Read titles, attendee data or attached content only when separately
granted and implemented. Preserve floating dates, all-day boundaries and recurrence
exceptions. Render a time-blocking ghost in native week geometry.
On accept, stage a host-native local appointment or `.ics` file to an approved
destination. Native event invites, RSVP publication and cross-account moves stay outside plugin dispatch.
An external scheduling lookup needs a reviewed post-core `network` operation.
A local planner uses only approved intervals and works offline.

Rule entries analyze a chosen message projection and return a typed classification.
Use a bounded local rule test with preview. In an approved native rule, map to
allowlisted reversible local actions such as categorize or set a follow-up.
Keep routing to a remote folder, deletion and external sends out of plugin rule
evaluation. Use `background` only for a named approved unattended trigger
alongside the right document read, and stop on revoke. Account sync and plugin
activation are separate. A rule result is neither a send nor an auto-reply.

At L2 the user can run local draft review. It consumes the scoped draft snapshot, and advice expires when
the draft or its authorized recipients change. Keep native Send and its warnings independent of plugin work.

A plugin-assisted host-owned Send workflow waits for the network phase (D67). In that phase, a check consumed
before Send uses `hook.check.each` (250 ms per check) and `hook.check.total` (2 s for the event).
The entry receives the admitted projection and returns its typed answer. It has no transaction, question or
confirmation route (D19 and [Spine Appendix A](../00-spine.md#appendix-a-kind-names-version-1) ). The host displays the
result
or timeout and binds the user's confirmation to the exact draft revision and actual recipients. Native warnings
and recipient protections still apply. Account sign-in and ordinary native Send give the entry no network grant.

| Boundary | Format and cache policy |
|---|---|
| Message reader | UTF-8 typed display blocks, scoped dates and headers, no live HTML or URLs. Cache by account/item identity, render policy and grant. |
| Draft | UTF-8 runs and semantic marks with private mapping. Keep overlays and suggestion cache out of serialized mail. |
| Calendar and rules | Typed intervals, time zones, event and rule values. Local preview and approved changes use different generations. |
| Native draft save, local mailbox backup and recovery | Preserve committed host data; no activation or guest state adopted from incoming mail. |
| EML/MIME, PST and calendar interchange | Import supported artifacts through native parsing and selected access. Native Send generates wire MIME; editable working copies keep local metadata separately. |
| Print, PDF and preview | Print via native renderer and captured message/draft geometry. Preserve native signatures and approved content; exclude pane, marks and hidden recipients. |
| Attachments, clipboard, reports and headless export | Broker output separately from reads. No upload, mailbox sync or remote change through an output command. Check actual native writer list at implementation. |

## 5. UI integration

Place task panes next to reading and compose views. Add a short attributed
reader banner beneath trusted sender chrome, with host-defined navigation.
Provide a ribbon group and message/context actions via native command eligibility.
Underlines and draft cards share the same quote and selection boundaries.
Passive calendar overlays draw the proposed block. Handles, capture and drags live in `tool.pointer`,
which maps native time to the visible week coordinates. Supply an equivalent keyboard action.

L3 permits Calendar Side and Task Details body replacement after pin qualification.
Keep the reading document renderer, compose, sender warnings, Send modal, native
account and permissions settings, folders and support surfaces host-owned.
Never auto-open a pane from a message or draw outside its clipping region.
Restore native focus and body on close, error or revocation.
Qualify KWin activation, Wayland drops and HTML/picture paste before changing the
winit stack. Keep headless previews usable where possible.

## 6. Persistence

Opening and recovery show committed values and run no plugin code (D24). One `hook.event` entry binds to one
event. The host delivers Opened at the first admitted demand of the session (D99).

Store local plugin placement/metadata only for accepted draft, calendar or mailbox
records in an app-owned versioned sidecar keyed by verified stable local identities.
Do not attach plugin state to incoming message bytes, Internet headers, HTML,
remote mailbox flags or calendar invitations by default.
Store accepted content and task/event data in the native model.
Track sync or draft replacement by local lineage and account. Avoid content hash alone
as identity for repeated messages or duplicates across accounts.
Keep grants, pane selection and connection settings in the user profile.
Clear transient advisory replies and raw recipients on close or revoke. Retire pending Job handles. Durable
checkpoints stay in the scoped store under the shared pause, Resume and revocation rules.

Gate unknown mailbox metadata before legacy migration, repair, auto-save and index rebuild. The new native backup/share
format must preserve unknown framed records and check the reader version before
editable open. If a portable native container cannot retain them, export static
standard MIME/calendar content and report omissions. Joining an old local backup
never promotes a provider. Outlook sees ordinary messages, appointments and locally
baked signature text. Do not depend on custom headers, hidden tracking pixels or
foreign add-in metadata. The native editor receives no unsupported remote sync effects.

## 7. Required changes to the app

Keep the kit-facing crate within `adapter.lines` (2,500 handwritten non-test Rust lines).

### Revision 2 host seams

Jobs use the shared unit budget `job.unit`, record progress with `cx.checkpoint(&cursor)` and load
`cx.cursor::<T>()` on explicit Resume. The host reacquires handles, validates native dependencies and can let the
user keep a checkpointed partial result. Reopen never resumes a Job.

| Level | Contract | MailCraft owner from the source study |
|---|---|---|
| L0 | Offline `.craftlicence`, `asset.model` and user-installed `.craftmodel` | Desktop bootstrap and Plugins window in native chrome |
| L2 | Paged local reads, ordered edits, Job units and undo grouping | `Session`, `RichBody`, `crates/engine/src/undo.rs` and `crates/host/src/jobs.rs`; keep progress, cancel and explicit Resume in the Jobs UI, separate from account sync |
| L2 | Range reads, saved locations, scoped store and publication | Attachment picker and native archive/calendar/report writers use the file broker. The profile and account-selected local scope supply stable keys. Mount store sizes, Clear and location removal in Plugins |
| L2 | `inference@1` | `MailApp` bootstrap supplies the compute context with CPU fallback. Compose proofing and explicit Jobs pass scoped inputs. A derived record about a person stays in scoped storage under D97 |
| L2 | Draft-bound pages and host-rendered preview | Compose and calendar views render the pending draft in host chrome. The command opens the page last. No draft is held by the entry while the page is open |

The kit owns shared registry, grants,
bounded workers, snapshots and view controls. MailCraft owns the account ceiling,
compose identity, sync state and native Send.

### Changes to make once in craft-libs

1. **L · Retained records and stable association.** Add sidecar support and version
   gating. Test copied drafts, unknown record and old-reader refusal.
2. **M · Command and identity bridge.** Shared effect metadata, reference remap and
   foreign caller stamps. Test unresolved effects and account mismatch.
3. **L · Pane and settings support.** Qualify shared Craft UI and typed pane records.
   Test close restore, missing placeholders and focus across window modes.

### Changes in MailCraft

1. **M · Bootstrap and gate.** `crates/plugin-adapter`, host/app and engine registry.
   Add the plugin principal before applying the existing agent policy. Test parity with CLI
   and headless, and no authority inherited from an agent server.
2. **L · Reader projection and compose.** HTML blocks, `compose/editor.rs`,
   `spelling.rs` and `model/src/rich/body.rs`. Test two identical drafts on different
   accounts, IME, denied quote and attachment and one accepted undo.
3. **XL · Recipient and effect boundaries.** `agent.rs`, `cmd/compose.rs`,
   `send_warnings.rs`, `undo.rs`. Test forged send approvals, no Bcc count,
   stale warning and no background outbound effect.
4. **L · Local calendar and tasks.** `cmd/item_from_message.rs`, event model and
   `calendar_view.rs`. Prove recurrence and DST, undo, and no invite or sync enqueue.
5. **L · Rule and sync isolation.** `model/src/rule.rs`, `sync_driver.rs`,
   host jobs and picked-boundary codecs. Test terminated event subscriptions and
   forbidden account/send actions.
6. **XL · Shared UI integration.** Chrome, reader, compose, calendar and task details.
   Qualify target pins; prove native sender affordances, keyboard navigation and restore.
7. **L · Local output and persistence.** Mailbox storage, draft save, local archives,
   print and calendar output. Test unavailable provider and export with no raw recipient leakage.
8. **Network phase · Connector and Send boundary.** Attach the host-owned operation to the exact draft
   and staged artifact. Prove stale selection or revoked grant refuses delivery. Exercise the pre-send check
   without any transaction or confirmation route.

## 8. Reference plugins

The inventory tests whether the same user workflow can be built. Native send, remote
folder publication and tracking remain separate from the plugin offer.
[100-case inventory](../../redesign/apps/mailcraft.tsv) · [Individual checks](../needs/checks/mailcraft-workflows.md)

All contacts require named scopes. Require scoped reads for every checker, completion,
panel projection and draft check, plus `document.propose` for findings and suggestions.
References to network or local services below identify excluded dependencies.

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| MA001 HubSpot Sales for Outlook | `data.connector`, `ui.panel` | Common | `document.read` for selected permitted sender; `files` for picked CRM export; `network` for reviewed company/contact lookup | Blocked · The local contact panel is a separate comparison. |
| MA002 Salesforce Outlook Integration | `data.connector`, `ui.panel`, `command` | Common | `document.read` and `document.propose` for selected message; `network` for approved CRM read or single write | Partial · Stage a record without automatic upload. |
| MA003 Dynamics 365 App for Outlook | `data.connector`, `ui.panel`, `command` | Common | `document.read` for chosen event or mail; `network` for selected fields to tenant service | Partial · Local record or appointment proposal. |
| MA007 Pipedrive Outlook add-in by Stehrway | `data.connector`, `ui.panel` | Common | `document.read` and `files` for selected cache; `network` for named pipeline query | Partial · Offline sidebar. |
| MA011 Yesware for Outlook | `doc.checker`, `ui.panel` | Family | `document.read` on chosen message; no tracking authority | Partial · Local copy readiness and tracking-free analytics. |
| MA012 Outreach Sales Engagement Outlook Add-In | `data.connector`, `job`, `ui.panel` | App command | `document.read` and `document.edit` for draft assembly; `network` only for reviewed service data | Partial · No outreach send or queue authority. |
| MA014 Mailbutler for Outlook | `text.checker`, `command`, `ui.panel` | Family | `document.propose` for selected drafts; `document.edit` for explicit draft edit; `network` for reviewed service requests | Partial · Local text, snippets and task preparation. |
| MA015 Mailmeteor for Outlook | `data.connector`, `command` | App command | Picked pull, scoped template and contact read, `document.edit` including contacts for local drafts | Partial · No bulk send or recipient leak. |
| MA016 Clio Outlook add-in | `data.connector`, `command` | Common | `document.read` for selected matter mail; `files` for chosen export; `network` for approved case upload | Partial · Offline staged case artifact. |
| MA019 Zendesk for Microsoft Outlook | `data.connector`, `command` | Common | `document.read` on selected headers/body; `network` for a reviewed ticket update | Partial · Local draft with selected fields. |
| MA022 Zoom for Outlook | `data.connector`, `command` | App command | `document.read` for busy intervals; `document.edit` for local event; `network` for approved meeting credential-free request | Blocked · Local slot proposals cannot provision the meeting. |
| MA027 Microsoft Teams Meeting add-in | `data.connector`, `command` | App command | `document.read`/`document.edit` for selected local event; `network` for approved meeting link | Partial · Native host handles invitation. |
| MA028 Calendly for Outlook | `ui.overlay`, `data.connector`, `ui.panel`, `command` | Family | `document.read` for allowed local intervals; `network` for hosted scheduling | Blocked · Local free/busy preview cannot schedule the service's booking. |
| MA029 Doodle for Outlook | `data.connector`, `ui.panel`, `command` | App command | `document.read` for allowed intervals, `files` for calendar artifact; `network` for approved scheduling query | Partial · Local candidates, no participant publication. |
| MA033 Boomerang for Outlook | `command`, `job`, `ui.panel` | App command | `document.read`/`document.edit` for local follow-up; `network` for hosted data where approved | Partial · No delayed send or background upload. |
| MA037 Viva Insights add-in | `doc.checker`, `ui.panel` | Common | `document.read` for approved aggregate intervals | L2 · Tracking-free local schedule metrics. |
| MA040 Outlook Add-in for Jira | `data.connector`, `ui.panel`, `command` | Common | `document.read` for selected facts; `network` for exact remote issue write | Partial · Draft local ticket. |
| MA044 Slack for Outlook | `data.connector`, `command` | Common | `document.read` on chosen excerpt and `network` for reviewed external export | Partial · No automatic forwarding. |
| MA045 Box for Outlook | `asset.source`, `data.connector`, `ui.panel` | Common | `files` for picked file or output and `network` for reviewed remote lookup/upload | Partial · Offline attachment choice. |
| MA049 Adobe Acrobat for Microsoft Outlook | `io.exporter`, `job` | Family | `document.read` for selected display snapshot and `files` for chosen PDF | L2 · No remote images or private recipient metadata. |
| MA050 Adobe Acrobat Sign for Outlook | `io.exporter`, `job`, `ui.panel` | App command | `files` for local signing artifact, `network` for exact reviewed upload | Partial · No key, trust or send authority. |
| MA051 DocuSign for Outlook | `io.exporter`, `job`, `ui.panel` | App command | `files` for staged copy, `network` for named signing service | Partial · Prepare immutable PDF. |
| MA052 Grammarly for Outlook | `text.checker`, `text.completion`, `ui.panel` | Family | `document.propose` for proposals; `document.read` for additional chosen context; `network` later per reviewed outgoing text | Partial · Offline text checker first. |
| MA055 LanguageTool desktop app with Outlook | `text.checker`, `ui.panel` | Family | `document.propose` for proposals; local-service for qualified local daemon or `network` for reviewed HTTPS service | Partial · Local packaged rules avoid broker. |
| MA056 DeepL for Outlook | `text.completion`, `ui.panel` | Family | `document.propose` for translation; `network` for reviewed chosen text and language | Partial · Offline model subset. |
| MA059 Copilot in Outlook | `text.completion`, `doc.checker`, `ui.panel` | Family | `document.read`/`document.propose` for chosen text; `network` for exact cloud prompt and content | Blocked · Local selected-message analysis is a separate workflow. |
| MA060 Exclaimer Outlook add-in | `asset.snippet`, `command`, `data.connector` | Family | `document.edit` on draft; `files` for picked signature library; `network` for approved organization lookup | Partial · Local signature fragment. |
| MA063 WiseStamp for Outlook | `asset.snippet`, `command` | Family | `document.edit` for draft; `network` for named hosted templates | Partial · Materialized offline signature. |
| MA065 KnowBe4 Phish Alert Button | `doc.checker`, `job` | Common | `document.read` for permitted evidence; `files` for staged report; `network` for exact reviewed upload | Partial · No auto-forward or deletion. |
| MA067 Microsoft Report Message add-in | `doc.checker`, `job` | Common | `document.read` for selected metadata; `network` for approved report upload | Partial · Produce a local inert report. |
| MA073 Virtru for Outlook | `doc.checker`, `io.exporter` | App command | `document.read` and `files` for chosen artifact; `network` for qualified external service | Blocked · Protected delivery and remote key operations wait for the network phase. |
| MA075 Proofpoint Adaptive Email DLP | `doc.checker`, `hook.check` | Family | `document.read` for local input and `document.propose` for checker findings | Partial · Local advisory cannot authorize sending. |
| MA077 Send Later for Thunderbird | `command`, `ui.panel` | App command | None for local UI | Blocked · Native user must schedule/deliver the draft. |
| MA078 Quicktext for Thunderbird | `asset.snippet`, `command` | Family | `document.edit` for draft insertion; `files` for optional requested template | L2 · Offline snippets. |
| MA080 Sieve mail filtering language | `doc.checker`, `hook.event`, `command` | App command | `document.read`/`document.edit` for local rules, `background` only for admitted unattended trigger | L2 · Categorization and safe conditions. |
| MA082 iTIP calendar scheduling | `io.importer`, `io.exporter`, `command` | App command | Picked importer bytes, `document.read`/`document.edit` for a separate local appointment and `files` for export | Partial · Interchange draft, no outbound invites. |
| MA084 MailCraft send warnings | `doc.checker`, `hook.check` | App command | `document.read` for local advice and `document.propose` for checker findings | L2 · Host warning remains authoritative. |
| MA092 MailCraft digital signature check | `doc.checker`, `ui.panel` | Common | `document.read` for signature status | L2 · Native verification, no trust-store access. |
| MA094 MailCraft PST import | `io.importer`, `job` | App command | Picked importer bytes and confirmed construction, separate grants for additional Job inputs and edits | L2 · Archive import with explicit scope. |
| MA100 MailCraft MCP server | `command` | App command | `document.read`/`document.edit` where approved for exact invocation | Partial · Typed CLI/MCP parity versus guest transport. |

### Checked product coverage

**0 buildable · 1 buildable with a stated loss · 5 blocked** across 6 checked Mail product rows.
The checked baseline has the same counts. See the [study](../needs/office-notes.md#3-teardowns) and its
[independent check](../needs/checks/office-notes.md#4-verdicts-retested).

| Rows | Verdict | Revision 2 basis |
|---|---|---|
| M3 Mailmeteor | With loss | D149 stages detached, recipient-bound local drafts from a picked table. Dispatch and tracking wait for the network phase and separately authorized host-owned delivery. |
| M1 HubSpot, M2 Calendly, M4 Virtru, M5 Zoom, M6 Copilot | Blocked | CRM logging, remote booking, key and access service, meeting provisioning and cloud triage wait for D67. Local contact views, draft review and inference are different workflows. Continuous triage and tracking need separate decisions. |

### Recommended inventory additions

| Add | Change or flag |
|---|---|
| Event-based Send policy as a later-phase row | Split MA015 into local personalization, campaign dispatch and tracking. Prefer the modern web add-in for MA025. |

<a id="10-risks-and-open-questions"></a>

## Risks and open questions

| Risk | Settlement |
|---|---|
| Cross-account replies and recipient leakage | Duplicate identities across accounts, deliver out of order and inspect guest buffers/logs for Bcc and hidden counts. |
| Native send bypass | Exercise every command front end and nested operation with forged approvals, stale draft and closed warning. |
| Protected content and active remote pixels | Inspect sanitized fixtures and networking stubs for zero implicit hydration. |
| Server sync consistency | Compare mailbox, history and server queue across canceled jobs, sync races and accepted local edits. |
| UI fork parity | Run native Wayland focus, drops, paste and keyboard/reading usability before selecting the pin. |
| Export scope | Check exact MIME, calendar and print outputs against selected fields and absent provider. |

<a id="9-first-five-proof-plugins"></a>

## 9. First work packages and closing proofs

EffectCraft closes the first adapter proofs for the suite. Reuse its qualified kit paths in the order below.

1. **L0 · Records and binding.** Reuse EffectCraft's local install, off/enable, revoke and retention harness.
   Close with exact local draft records across inert reopen and no provider authority inherited through CLI.
2. **L2 · Compose proofing and draft review.** Reuse WordCraft's checker bytes and the shared private-draft
   driver. Close on IME, cross-account identical content, stale replies, Bcc canaries, revoke and one native Undo.
   Prove every plugin dispatch route to Send is refused.
3. **L2 · Local contact and schedule.** Bind the picked-input Job and its page to the draft or local appointment.
   Close on recurrence, DST, a cancelled export that preserves old bytes, and no invite or sync enqueue.
4. **L2 · Local rule and report.** Close with an approved reversible category and a brokered local report.
   Attempt the native send route from the entry and verify that authority and queue state remain unchanged.
5. **L3 · Calendar pane.** Close with keyboard navigation, native focus restoration and warnings still visible
   if the replacement fails.
